// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Frozen, typed input to supported daily hook stages. Workers never rebuild it.

use crate::morning_briefing::{BriefingInput, MorningBriefingPreState};
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError,
    contract::{self, GateDecision, PrePostState, StageSpec},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

#[derive(Serialize, Deserialize)]
enum FrozenState {
    None,
    MorningBriefing(crate::morning_briefing::MorningBriefingPreState),
    EntitiesReview(crate::entities::review::ReviewState),
    EntitySuggest(crate::entities::suggest::SuggestState),
    EntityObserver(crate::entities::observer::ObserverState),
    ExperiencesDetectFacet(Box<crate::experiences::Stage1APreState>),
    ExperiencesDetect(Box<crate::experiences::Stage1BPreState>),
}

fn no_output_reason(reason: &str) -> bool {
    matches!(
        reason,
        "disabled" | "no_input" | "no_candidates" | "no substantive facet/day sources"
    ) || reason.starts_with("missing_required_")
}

pub fn freeze(
    mut prepared: PreparedTalent,
    context: &ExecutionContext,
) -> Result<Value, RuntimeOutcome> {
    let hook = solstone_core_system::daily_evidence::daily_hook(&prepared.name, &prepared.config)
        .map_err(|error| failure(&prepared, error))?;
    let stage = contract::resolve_hook(&hook)
        .ok_or_else(|| failure(&prepared, format!("unsupported daily hook {hook}")))?;
    capture_owner_expectations(&mut prepared, context, &hook)?;
    let mut state = PrePostState::None;
    if !prepared.config.contains_key("skip_reason") {
        if let Some(gate) = stage.gate {
            match gate(&prepared, context).map_err(RuntimeOutcome::StageFailed)? {
                GateDecision::Proceed => {}
                GateDecision::Skip(reason) => {
                    prepared
                        .config
                        .insert("skip_reason".to_owned(), json!(reason));
                }
            }
        }
        if !prepared.config.contains_key("skip_reason") {
            if let Some(build) = stage.build {
                match build(
                    &mut prepared,
                    context,
                    &solstone_core_generate::Cancellation::never(),
                ) {
                    Ok(value) => state = value,
                    Err(RuntimeOutcome::Skipped { reason, .. }) if no_output_reason(&reason) => {
                        prepared
                            .config
                            .insert("skip_reason".to_owned(), json!(reason));
                    }
                    Err(error) => return Err(error),
                }
            }
            if !prepared.config.contains_key("skip_reason")
                && let Some(apply) = stage.prompt_override
            {
                apply(&mut prepared, &state).map_err(RuntimeOutcome::StageFailed)?;
            }
        }
    }
    if let Some(reason) = prepared.config.get("skip_reason").and_then(Value::as_str)
        && !no_output_reason(reason)
    {
        return Err(failure(
            &prepared,
            format!("daily preparation refused: {reason}"),
        ));
    }
    let mut state = match state {
        PrePostState::None => FrozenState::None,
        PrePostState::MorningBriefing(v) => FrozenState::MorningBriefing(v),
        PrePostState::EntitiesReview(v) => FrozenState::EntitiesReview(v),
        PrePostState::EntitySuggest(v) => FrozenState::EntitySuggest(v),
        PrePostState::EntityObserver(v) => {
            prepared.config.insert(
                "_daily_observation_before".to_owned(),
                Value::Object(v.observation_before.clone()),
            );
            FrozenState::EntityObserver(v)
        }
        PrePostState::ExperiencesDetectFacet(v) => FrozenState::ExperiencesDetectFacet(v),
        PrePostState::ExperiencesDetect(v) => FrozenState::ExperiencesDetect(v),
        _ => {
            return Err(failure(
                &prepared,
                "unsupported frozen daily stage state".to_owned(),
            ));
        }
    };
    attach_daily_location(&mut prepared, &mut state, context, &hook)?;
    if let FrozenState::MorningBriefing(briefing) = &mut state
        && let Some(input) = prepared.briefing.take()
    {
        let (read_activities, read_stories) = input.read_counts(briefing);
        briefing.gap_reasons = Some(input.gaps);
        briefing.read_activities = Some(read_activities);
        briefing.read_stories = Some(read_stories);
    }
    Ok(
        json!({"version":1,"prepared":{"name":prepared.name,"config":prepared.config},"hook":hook,"state":state}),
    )
}

#[cfg(test)]
thread_local! {
    static CAPTURE_BARRIER: std::cell::RefCell<Option<Box<dyn FnOnce()>>> = const { std::cell::RefCell::new(None) };
}

const LOCATION_PART_BYTE_CAP: usize = 16384;
const LOCATION_CAVEAT: &str = "These words do not establish someone else's presence and do not establish a future commitment.";

fn attach_daily_location(
    prepared: &mut PreparedTalent,
    state: &mut FrozenState,
    context: &ExecutionContext,
    hook: &str,
) -> Result<(), RuntimeOutcome> {
    use solstone_core_location::daily_location_fingerprint;
    let Some(day) = prepared
        .config
        .get("day")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return Ok(());
    };
    if !crate::daily_location::location_applies(&context.journal, hook, &day)
        .map_err(|error| failure(prepared, error))?
    {
        return Ok(());
    }
    // Source mutation cannot pass through capture, including an ABA returning
    // to the same bytes after rendering transient words.
    let _admission = solstone_core_journal_io::hold_daily_location_admission(&context.journal)
        .map_err(|error| failure(prepared, error.to_string()))?;
    let first = daily_location_fingerprint(&context.journal, &day)
        .map_err(|error| failure(prepared, error.to_string()))?;
    #[cfg(test)]
    CAPTURE_BARRIER.with(|slot| {
        if let Some(barrier) = slot.borrow_mut().take() {
            barrier();
        }
    });
    let rendered =
        render_location_part(&context.journal, &day).map_err(|error| failure(prepared, error))?;
    let label = location_label(&day);
    let has_text = !crate::ordinary_text_parts(&prepared.config).is_empty();
    let mut briefing = match state {
        FrozenState::MorningBriefing(briefing) => {
            let input = prepared.briefing.take().ok_or_else(|| {
                failure(prepared, "the briefing's day was never written".to_owned())
            })?;
            Some((briefing, input))
        }
        _ => None,
    };
    let (part, omitted) = match &mut briefing {
        Some((briefing, input)) => {
            fit_briefing_location(prepared, briefing, input, &label, &rendered)?
        }
        None => fit_location_part(prepared, &label, &rendered),
    };
    let second = daily_location_fingerprint(&context.journal, &day)
        .map_err(|error| failure(prepared, error.to_string()))?;
    if first != second {
        return Err(failure(
            prepared,
            "daily location changed while it was read".to_owned(),
        ));
    }
    prepared.config.insert(
        "_daily_location_fingerprint".to_owned(),
        Value::String(second),
    );
    if has_text && let Some(text) = part {
        prepared
            .config
            .insert("_daily_location_text".to_owned(), Value::String(text));
    }
    if omitted > 0 {
        prepared.config.insert(
            "_daily_location_omitted".to_owned(),
            Value::Number(omitted.into()),
        );
    }
    if let Some((briefing, mut input)) = briefing {
        input.write(&mut prepared.config, briefing, omitted);
        prepared.briefing = Some(input);
        let text_tokens = count_tokens(&crate::model_text_parts(&prepared.config));
        if text_tokens + schema_tokens(prepared) > floor_budget(prepared) {
            return Err(briefing_does_not_fit(prepared));
        }
    }
    Ok(())
}

fn briefing_does_not_fit(prepared: &PreparedTalent) -> RuntimeOutcome {
    failure(
        prepared,
        "prepared request does not fit the floor input budget".to_owned(),
    )
}

fn count_tokens(parts: &[String]) -> u32 {
    parts.iter().fold(0u32, |total, text| {
        total.saturating_add(solstone_core_tokens::count(text))
    })
}

fn schema_tokens(prepared: &PreparedTalent) -> u32 {
    prepared
        .config
        .get("json_schema")
        .map_or(0, |schema| solstone_core_tokens::count(&schema.to_string()))
}

/// What a request may hold at the journal's smallest window, so every thinking
/// backend gets the same one.
pub(crate) fn floor_budget(prepared: &PreparedTalent) -> u32 {
    let max_output_tokens = prepared
        .config
        .get("max_output_tokens")
        .and_then(Value::as_u64)
        .and_then(|tokens| u32::try_from(tokens).ok())
        .unwrap_or(0);
    solstone_core_local::generate::compute_input_budget(
        max_output_tokens,
        solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
    )
}

fn render_location_part(journal: &std::path::Path, day: &str) -> Result<String, String> {
    let store = solstone_core_location::places::PlaceStore::read_strict(journal)
        .map_err(|error| error.to_string())?;
    let view = solstone_core_location::read_journal_day(journal, day, &store)
        .map_err(|error| error.to_string())?;
    Ok(solstone_core_location::projection::render_day_document(
        &view, &store,
    ))
}

fn location_label(day: &str) -> String {
    format!("Location words for {day}, the analysis day.")
}

/// Location fills the room left beside the talent's own input.
fn fit_location_part(
    prepared: &PreparedTalent,
    label: &str,
    rendered: &str,
) -> (Option<String>, u32) {
    let ordinary_tokens = count_tokens(&crate::ordinary_text_parts(&prepared.config));
    let room = floor_budget(prepared).saturating_sub(ordinary_tokens);
    if room == 0 {
        return (None, clip_location_part(label, rendered, 0).1);
    }
    let (part, omitted) = clip_location_to_room(label, rendered, room);
    debug_assert!(
        part.as_ref()
            .is_none_or(|text| solstone_core_tokens::count(text) <= room)
    );
    (part, omitted)
}

/// Location fills the room left beside the daily summary, cutting the summary
/// only if its own ordinary text + schema does not fit the floor budget.
fn fit_briefing_location(
    prepared: &mut PreparedTalent,
    briefing: &MorningBriefingPreState,
    input: &mut BriefingInput,
    label: &str,
    rendered: &str,
) -> Result<(Option<String>, u32), RuntimeOutcome> {
    let budget = floor_budget(prepared).saturating_sub(schema_tokens(prepared));
    let room = loop {
        input.write(&mut prepared.config, briefing, 0);
        let used = count_tokens(&crate::ordinary_text_parts(&prepared.config));
        if let Some(room) = budget.checked_sub(used) {
            break room;
        }
        if !input.cut(briefing) {
            return Err(briefing_does_not_fit(prepared));
        }
    };
    if room == 0 {
        return Ok((None, clip_location_part(label, rendered, 0).1));
    }
    Ok(clip_location_to_room(label, rendered, room))
}

/// Keep the longest prefix of whole observation lines that fits `room` tokens
/// and the part's byte cap.
fn clip_location_to_room(label: &str, rendered: &str, room: u32) -> (Option<String>, u32) {
    let (part, omitted) = clip_location_part(label, rendered, LOCATION_PART_BYTE_CAP);
    let Some(text) = part else {
        return (None, omitted);
    };
    if solstone_core_tokens::count(&text) <= room {
        return (Some(text), omitted);
    }
    // The byte end of each kept observation line, in order.
    let mut ends = Vec::new();
    let mut end = 0;
    for line in text.split_inclusive('\n') {
        end += line.len();
        if line.starts_with("- ") {
            ends.push(end);
        }
    }
    let total = omitted + u32::try_from(ends.len()).unwrap_or(u32::MAX);
    // The most lines that fit: fits(0) holds and fits(ends.len()) does not.
    let fits =
        |lines: usize| lines == 0 || solstone_core_tokens::count(&text[..ends[lines - 1]]) <= room;
    let (mut low, mut high) = (0, ends.len());
    while high - low > 1 {
        let middle = (low + high) / 2;
        if fits(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    if low == 0 {
        return (None, total);
    }
    let kept = u32::try_from(low).unwrap_or(u32::MAX);
    (Some(text[..ends[low - 1]].to_owned()), total - kept)
}

/// Keep a prefix of whole observation lines that fits in `max_bytes`.
pub(crate) fn clip_location_part(
    label: &str,
    rendered: &str,
    max_bytes: usize,
) -> (Option<String>, u32) {
    let mut heading = String::new();
    let mut observations = Vec::new();
    for line in rendered.split_inclusive('\n') {
        if line.starts_with("- ") {
            observations.push(line);
        } else if observations.is_empty() {
            heading.push_str(line);
        }
    }
    let total = u32::try_from(observations.len()).unwrap_or(u32::MAX);
    let prefix = format!("{label}\n{LOCATION_CAVEAT}\n{heading}");
    if max_bytes == 0 || prefix.len() > max_bytes || observations.is_empty() {
        return (None, total);
    }
    let mut kept = prefix;
    let mut kept_count = 0u32;
    for line in observations {
        if kept.len() + line.len() > max_bytes {
            break;
        }
        kept.push_str(line);
        kept_count += 1;
    }
    if kept_count == 0 {
        return (None, total);
    }
    (Some(kept), total - kept_count)
}

fn failure(prepared: &PreparedTalent, detail: String) -> RuntimeOutcome {
    RuntimeOutcome::StageFailed(StageError::new(
        "prepare",
        "daily",
        prepared.name.clone(),
        detail,
    ))
}

pub type ThawedStage = (PreparedTalent, Option<(&'static StageSpec, PrePostState)>);

pub fn thaw(packet: &Value) -> Result<ThawedStage, String> {
    if packet.get("version").and_then(Value::as_u64) != Some(1) {
        return Err("unsupported frozen daily packet version".to_owned());
    }
    let value = packet
        .get("prepared")
        .ok_or("frozen daily packet has no prepared input")?;
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .ok_or("frozen daily packet has no talent")?
        .to_owned();
    let config: Map<String, Value> = value
        .get("config")
        .and_then(Value::as_object)
        .cloned()
        .ok_or("frozen daily packet has no config")?;
    let hook = solstone_core_system::daily_evidence::daily_hook(&name, &config)?;
    if packet.get("hook").and_then(Value::as_str) != Some(&hook) {
        return Err("frozen daily packet hook mismatch".to_owned());
    }
    let stage = contract::resolve_hook(&hook).ok_or("unsupported frozen daily hook")?;
    let frozen: FrozenState = serde_json::from_value(
        packet
            .get("state")
            .cloned()
            .ok_or("frozen daily packet has no state")?,
    )
    .map_err(|e| e.to_string())?;
    let (state, expected) = match frozen {
        // Every current daily hook freezes its own pre-state.
        FrozenState::None => (PrePostState::None, ""),
        FrozenState::MorningBriefing(v) => (PrePostState::MorningBriefing(v), "morning_briefing"),
        FrozenState::EntitiesReview(v) => {
            (PrePostState::EntitiesReview(v), "entities:entities_review")
        }
        FrozenState::EntitySuggest(v) => {
            (PrePostState::EntitySuggest(v), "entities:entity_suggest")
        }
        FrozenState::EntityObserver(v) => {
            (PrePostState::EntityObserver(v), "entities:entity_observer")
        }
        FrozenState::ExperiencesDetectFacet(v) => (
            PrePostState::ExperiencesDetectFacet(v),
            "experiences_detect_facet",
        ),
        FrozenState::ExperiencesDetect(v) => {
            (PrePostState::ExperiencesDetect(v), "experiences_detect")
        }
    };
    if let Some(reason) = config.get("skip_reason").and_then(Value::as_str) {
        if !no_output_reason(reason) {
            return Err("invalid frozen daily skip reason".to_owned());
        }
    } else if hook != expected {
        return Err("frozen daily packet state mismatch".to_owned());
    }
    Ok((
        PreparedTalent::new(name.to_owned(), config),
        Some((stage, state)),
    ))
}

pub fn packet_digest(packet: &Value) -> String {
    solstone_core_system::daily_evidence::digest(packet)
}

fn review_identity_stage_failed(
    prepared: &PreparedTalent,
    error: solstone_core_facets::FacetIdentityError,
) -> RuntimeOutcome {
    review_owner_stage_failed(prepared, error.into())
}

fn review_owner_stage_failed(
    prepared: &PreparedTalent,
    error: solstone_core_entity::ReviewOwnerError,
) -> RuntimeOutcome {
    let identity = solstone_core_journal_io::DailyUnitIdentity::new(
        prepared
            .config
            .get("day")
            .and_then(Value::as_str)
            .unwrap_or_default(),
        prepared.name.clone(),
        prepared
            .config
            .get("facet")
            .and_then(Value::as_str)
            .map(str::to_owned),
    );
    RuntimeOutcome::StageFailed(crate::writers::daily::review_owner_error(&identity, error))
}

fn capture_owner_expectations(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
    hook: &str,
) -> Result<(), RuntimeOutcome> {
    if prepared.config.contains_key("skip_reason") {
        return Ok(());
    }
    let observe_review = hook == "entities:entities_review";
    let facet_ids = {
        let _guard = solstone_core_facets::hold_facet_trust_lock(&context.journal)
            .map_err(|e| failure(prepared, e.to_string()))?;
        let names = if matches!(
            hook,
            "entities:entities_review" | "entities:entity_suggest" | "entities:entity_observer"
        ) {
            prepared
                .config
                .get("facet")
                .and_then(Value::as_str)
                .map(|facet| vec![facet.to_owned()])
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let mut identities = Map::new();
        for facet in names {
            let id = if observe_review {
                solstone_core_facets::observe_facet_write_identity(&context.journal, &facet)
                    .map_err(|error| review_identity_stage_failed(prepared, error))?
            } else {
                solstone_core_facets::facet_write_identity(&context.journal, &facet)
                    .map_err(|error| failure(prepared, error.to_string()))?
            };
            identities.insert(facet, json!(id));
        }
        identities
    };
    prepared
        .config
        .insert("_daily_facet_ids".to_owned(), Value::Object(facet_ids));
    let mut paths = std::collections::BTreeSet::new();
    if let Some(path) = prepared.config.get("output_path").and_then(Value::as_str) {
        paths.insert(std::path::PathBuf::from(path));
    }
    if let (Some(facet), Some(day)) = (
        prepared.config.get("facet").and_then(Value::as_str),
        prepared.config.get("day").and_then(Value::as_str),
    ) {
        let relative = match hook {
            "entities:entity_suggest" => Some(format!(
                "facets/{facet}/entities/{day}_observer_suggestions.json"
            )),
            "entities:entity_observer" => Some(format!(
                "facets/{facet}/entities/{day}_observer_outcome.json"
            )),
            "entities:entities_review" => {
                Some(format!("facets/{facet}/entities/{day}_review_outcome.json"))
            }
            "experiences_detect_facet" => Some(format!(
                "chronicle/{day}/health/experience-candidates/{facet}.json"
            )),
            _ => None,
        };
        if let Some(relative) = relative {
            paths.insert(context.journal.join(relative));
        }
    }
    let mut artifacts = Map::new();
    for path in paths {
        let action =
            crate::writers::bind_output_action(&context.journal, &path, Vec::new(), observe_review)
                .map_err(|error| {
                    if observe_review {
                        review_owner_stage_failed(prepared, error)
                    } else {
                        failure(prepared, error.to_string())
                    }
                })?;
        let crate::writers::PreparedDailyAction::Output { path, before, .. } = action else {
            return Err(failure(prepared, "invalid artifact preparation".to_owned()));
        };
        artifacts.insert(path, json!(before));
    }
    prepared.config.insert(
        "_daily_artifact_before".to_owned(),
        Value::Object(artifacts),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::morning_briefing::Gap;
    fn write(root: &std::path::Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    #[test]
    fn review_admission_snapshot_observes_malformed_facet_without_repair() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let path = root.path().join("facets/work/facet.json");
        std::fs::write(&path, b"{").unwrap();
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "type":"generate","max_output_tokens":1024,
                "day":"20260910",
                "facet":"work",
                "prompt":"review",
                "hook":{"pre":"entities:entities_review","post":"entities:entities_review"}
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let outcome = freeze(
            prepared,
            &ExecutionContext {
                journal: root.path().to_owned(),
            },
        )
        .unwrap_err();
        let RuntimeOutcome::StageFailed(error) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(error.phase, "publication");
        assert_eq!(error.reason_code(), "talent_stage_failed");
        assert_eq!(error.owner_conflict_kind(), None);
        assert_eq!(std::fs::read(&path).unwrap(), b"{");
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap())
                .unwrap()
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().contains("wedged"))
                .count(),
            0
        );
    }

    #[test]
    fn review_admission_snapshot_types_missing_facet_as_owning_facet_changed() {
        let root = tempfile::tempdir().unwrap();
        let prepared = PreparedTalent::new(
            "entities:entities_review".to_owned(),
            json!({
                "type":"generate","max_output_tokens":1024,
                "day":"20260910",
                "facet":"missing",
                "prompt":"review",
                "hook":{"pre":"entities:entities_review","post":"entities:entities_review"}
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        let outcome = freeze(
            prepared,
            &ExecutionContext {
                journal: root.path().to_owned(),
            },
        )
        .unwrap_err();
        let RuntimeOutcome::StageFailed(error) = outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(error.phase, "conflict");
        assert_eq!(error.reason_code(), "daily_owner_conflict");
        assert_eq!(error.owner_conflict_kind(), Some("owning_facet_changed"));
        assert_eq!(error.day(), "20260910");
        assert_eq!(error.facet(), Some("missing"));
    }

    #[test]
    fn frozen_packet_rejects_hook_state_mismatch_and_retains_legitimate_no_output() {
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let config = Map::from_iter([
            (
                "hook".to_owned(),
                json!({"pre":"entities:entities_review","post":"entities:entities_review"}),
            ),
            ("skip_reason".to_owned(), json!("no_input")),
        ]);
        let packet = freeze(
            PreparedTalent::new("entities:entities_review".to_owned(), config),
            &context,
        )
        .unwrap();
        assert_eq!(thaw(&packet).unwrap().0.config["skip_reason"], "no_input");
        let mut corrupt = packet;
        corrupt["prepared"]["config"]
            .as_object_mut()
            .unwrap()
            .remove("skip_reason");
        corrupt["prepared"]["config"]["hook"] = json!({"pre":"morning_briefing"});
        corrupt["hook"] = json!("morning_briefing");
        corrupt["prepared"]["name"] = json!("morning_briefing");
        assert!(thaw(&corrupt).err().unwrap().contains("state mismatch"));
    }

    const LOCATION_DAY: &str = "20261001";

    fn write_bytes(root: &std::path::Path, rel: &str, bytes: &[u8]) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    const LANGUAGES: [Option<&str>; 2] = [None, Some("de")];

    /// Set the language the journal's model writes in.
    fn write_in(root: &std::path::Path, language: Option<&str>) {
        let path = root.join("config/journal.json");
        let mut config: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        if let Some(language) = language {
            config["identity"]["language"] = json!(language);
        }
        std::fs::write(path, config.to_string()).unwrap();
    }

    fn location_journal(root: &std::path::Path, cutoff: &str) {
        write(
            root,
            "config/journal.json",
            &format!(
                r#"{{"identity":{{"timezone":"America/Denver"}},"daily_inputs":{{"location":{{"location-words-1":"{cutoff}"}}}}}}"#
            ),
        );
        let header = r#"{"accuracy":"full","fix_count":0,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#;
        let body = format!(
            "{header}\n{}\n{}\n{}\n",
            r#"{"alt":null,"course":null,"h_acc":10.0,"lat":39.7555,"lon":-105.2211,"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"2026-10-01T20:00:10Z","v_acc":null}"#,
            r#"{"alt":null,"course":null,"h_acc":10.0,"lat":39.7556,"lon":-105.2212,"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"2026-10-01T20:04:10Z","v_acc":null}"#,
            r#"{"arrival":"2026-10-01T21:02:00Z","departure":"2026-10-01T22:40:00Z","h_acc":40,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#
        );
        write_bytes(
            root,
            &format!("chronicle/{LOCATION_DAY}/phone/140000_300/location.jsonl"),
            body.as_bytes(),
        );
        let store = solstone_core_location::places::PlaceStore {
            version: 1,
            places: vec![solstone_core_location::places::Place {
                id: "named".to_owned(),
                latitude: 39.7527,
                longitude: -105.0001,
                name: Some("$source_packet".to_owned()),
                alias: None,
                hidden: false,
                days: Vec::new(),
                dormant: false,
            }],
        };
        store.write(root).unwrap();
    }

    fn prepared(name: &str, day: &str, extra: Value) -> PreparedTalent {
        let mut config = Map::from_iter([
            ("type".to_owned(), json!("generate")),
            ("max_output_tokens".to_owned(), json!(1024)),
            ("day".to_owned(), json!(day)),
            ("prompt".to_owned(), json!(format!("{name} ordinary"))),
        ]);
        if let Some(object) = extra.as_object() {
            for (key, value) in object {
                config.insert(key.clone(), value.clone());
            }
        }
        PreparedTalent::new(name.to_owned(), config)
    }

    fn text_parts(prepared: &PreparedTalent) -> Vec<String> {
        crate::model_text_parts(&prepared.config)
    }

    fn rendered_observations(root: &std::path::Path) -> Vec<String> {
        let store = solstone_core_location::places::PlaceStore::read_strict(root).unwrap();
        let view = solstone_core_location::read_journal_day(root, LOCATION_DAY, &store).unwrap();
        solstone_core_location::projection::render_day_document(&view, &store)
            .lines()
            .filter(|line| line.starts_with("- "))
            .map(|line| format!("{line}\n"))
            .collect()
    }

    #[test]
    fn freeze_appends_location_for_its_recipients_only() {
        let root = tempfile::tempdir().unwrap();
        location_journal(root.path(), LOCATION_DAY);
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let observations = rendered_observations(root.path());
        assert!(observations.len() >= 2, "{observations:?}");
        assert!(
            observations
                .iter()
                .any(|line| line.contains("$source_packet")),
            "{observations:?}"
        );

        let hook = "morning_briefing";
        let talent = prepared(
            hook,
            LOCATION_DAY,
            json!({
                "hook":{"pre":"morning_briefing"},
                "skip_reason":"no_input",
                "messages":[{"role":"user","content":"briefing ordinary"}]
            }),
        );
        {
            let ordinary = crate::ordinary_text_parts(&talent.config);
            assert!(!ordinary.is_empty(), "{hook}");
            let packet = freeze(talent, &context).unwrap();
            let config = packet["prepared"]["config"].as_object().unwrap();
            let fingerprint = config
                .get("_daily_location_fingerprint")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{hook} missing fingerprint"));
            assert_eq!(fingerprint.len(), 64);
            assert!(config.get("_daily_location_omitted").is_none(), "{hook}");
            let text = config
                .get("_daily_location_text")
                .and_then(Value::as_str)
                .unwrap_or_else(|| panic!("{hook} missing location text"));
            assert!(text.contains(LOCATION_DAY), "{hook}");
            for line in &observations {
                assert!(text.contains(line.trim_end()), "{hook} lost {line}");
            }
            for coordinate in ["39.75", "105.2", "105.0"] {
                assert!(!text.contains(coordinate), "{hook} {coordinate}");
            }
            let thawed = thaw(&packet).unwrap().0;
            let parts = text_parts(&thawed);
            assert!(parts.len() > ordinary.len(), "{hook}");
            assert_eq!(&parts[..ordinary.len()], ordinary.as_slice(), "{hook}");
            assert_eq!(parts.last().map(String::as_str), Some(text), "{hook}");
            for part in &parts {
                for coordinate in ["39.75", "105.2", "105.0"] {
                    assert!(!part.contains(coordinate), "{hook}");
                }
            }
        }

        let fact = "Prefers concise updates";
        solstone_core_facets::attach_or_reactivate_entity(
            root.path(),
            "work",
            "Person",
            "Ada",
            "Engineer",
        )
        .unwrap();
        solstone_core_facets::save_detected_entity(
            root.path(),
            "work",
            LOCATION_DAY,
            "Person",
            "Ada",
            fact,
        )
        .unwrap();
        write(
            root.path(),
            &format!("facets/work/entities/{LOCATION_DAY}_observer_suggestions.json"),
            &json!({"day":LOCATION_DAY,"facet":"work","entities":[
                {"entity_id":"ada","suggestions":[{"content":fact}]}
            ]})
            .to_string(),
        );
        for (name, prompt) in [
            ("entities:entity_suggest", "$suggest_context"),
            ("entities:entity_observer", "$observer_context"),
        ] {
            let talent = prepared(
                name,
                LOCATION_DAY,
                json!({
                    "facet":"work","hook":{"pre":name,"post":name},"prompt":prompt,
                }),
            );
            let packet = freeze(talent, &context).unwrap();
            let parts = text_parts(&thaw(&packet).unwrap().0);
            assert!(
                parts.iter().any(|part| part.contains(fact)),
                "{name}: {parts:?}"
            );
            assert!(
                !parts.iter().any(|part| observations
                    .iter()
                    .any(|line| part.contains(line.trim_end()))),
                "{name}"
            );
            let config = &packet["prepared"]["config"];
            assert!(config.get("_daily_location_text").is_none(), "{name}");
            assert!(
                config.get("_daily_location_fingerprint").is_none(),
                "{name}"
            );
        }

        let excluded = [
            prepared(
                "entities:entities_review",
                LOCATION_DAY,
                json!({
                    "facet":"work",
                    "hook":{"pre":"entities:entities_review","post":"entities:entities_review"},
                    "skip_reason":"no_input"
                }),
            ),
            prepared(
                "morning_briefing",
                "20260901",
                json!({"hook":{"pre":"morning_briefing"},"skip_reason":"no_input"}),
            ),
        ];
        for talent in excluded {
            let name = talent.name.clone();
            let packet = freeze(talent, &context).unwrap();
            let config = packet["prepared"]["config"].as_object().unwrap();
            assert!(
                config.get("_daily_location_fingerprint").is_none(),
                "{name}"
            );
            assert!(config.get("_daily_location_text").is_none(), "{name}");
            assert!(config.get("_daily_location_omitted").is_none(), "{name}");
        }

        let empty = prepared(
            "morning_briefing",
            LOCATION_DAY,
            json!({"hook":{"pre":"morning_briefing"},"skip_reason":"no_input","prompt":""}),
        );
        let packet = freeze(empty, &context).unwrap();
        let config = packet["prepared"]["config"].as_object().unwrap();
        assert_eq!(
            config
                .get("_daily_location_fingerprint")
                .and_then(Value::as_str)
                .map(str::len),
            Some(64)
        );
        assert!(config.get("_daily_location_text").is_none());
        let parts = text_parts(&thaw(&packet).unwrap().0);
        assert!(parts.is_empty());

        write(
            root.path(),
            "config/journal.json",
            r#"{"identity":{"timezone":"America/Denver"},"daily_inputs":{"location":{"location-words-1":"not-a-day"}}}"#,
        );
        let malformed = freeze(
            prepared(
                "morning_briefing",
                LOCATION_DAY,
                json!({"hook":{"pre":"morning_briefing"},"skip_reason":"no_input"}),
            ),
            &context,
        );
        assert!(malformed.is_err());
        let excluded_malformed = freeze(
            prepared(
                "entities:entities_review",
                LOCATION_DAY,
                json!({"facet":"work","hook":{"pre":"entities:entities_review","post":"entities:entities_review"},"skip_reason":"no_input"}),
            ),
            &context,
        )
        .unwrap();
        assert!(
            excluded_malformed["prepared"]["config"]
                .get("_daily_location_fingerprint")
                .is_none()
        );
    }

    #[test]
    fn frozen_morning_briefing_with_location_fits_the_floor_budget() {
        for language in LANGUAGES {
            check_frozen_morning_briefing_with_location_fits_the_floor_budget(language);
        }
    }

    fn check_frozen_morning_briefing_with_location_fits_the_floor_budget(language: Option<&str>) {
        let root = tempfile::tempdir().unwrap();
        location_journal(root.path(), LOCATION_DAY);
        write_in(root.path(), language);

        let loc_path = root.path().join(format!(
            "chronicle/{LOCATION_DAY}/phone/140000_300/location.jsonl"
        ));
        let mut loc_content = std::fs::read_to_string(&loc_path).unwrap();
        for i in 0..70 {
            let hour = i / 60;
            let min = i % 60;
            loc_content.push_str(&format!(
                "{{\"arrival\":\"2026-10-01T{hour:02}:{min:02}:00Z\",\"departure\":\"2026-10-01T{hour:02}:{min:02}:30Z\",\"h_acc\":40,\"lat\":39.7527,\"lon\":-105.0001,\"schema\":\"solstone.location.visit/1\"}}\n"
            ));
        }
        std::fs::write(&loc_path, loc_content).unwrap();

        let observations = rendered_observations(root.path());
        let observation_bytes: usize = observations.iter().map(|s| s.len()).sum();
        assert!(
            observation_bytes > 8000,
            "rendered observations must total more than 8000 bytes, got {observation_bytes}"
        );

        write(
            root.path(),
            "health/local.ctx",
            &format!(
                "{}\n",
                solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS * 4
            ),
        );

        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let story_body = "S".repeat(1500);
        let story_tokens = solstone_core_tokens::count(&story_body);
        let record = json!({
            "id": "act-1",
            "title": "Short Activity",
            "segments": ["090000_300"],
            "story": {"body": story_body},
        });
        write(
            root.path(),
            &format!("facets/work/activities/{LOCATION_DAY}.jsonl"),
            &format!("{record}\n"),
        );

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let max_output_tokens = 1024u32;
        let floor_budget = solstone_core_local::generate::compute_input_budget(
            max_output_tokens,
            solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
        );

        let unpadded_talent = prepared(
            "morning_briefing",
            LOCATION_DAY,
            json!({
                "hook": {"pre": "morning_briefing"},
                "prompt": "Prompt with $activity_digest",
                "json_schema": {"type": "object"},
                "max_output_tokens": max_output_tokens,
            }),
        );
        let unpadded_packet = freeze(unpadded_talent, &context).unwrap();
        let (thawed_unpadded, _) = thaw(&unpadded_packet).unwrap();
        let unpadded_schema_tokens = match thawed_unpadded.config.get("json_schema") {
            Some(Value::String(s)) => solstone_core_tokens::count(s),
            Some(val) => solstone_core_tokens::count(&val.to_string()),
            None => 0,
        };
        let unpadded_text_tokens: u32 = crate::model_text_parts(&thawed_unpadded.config)
            .into_iter()
            .filter(|part| {
                thawed_unpadded
                    .config
                    .get("_daily_location_text")
                    .and_then(Value::as_str)
                    .is_none_or(|loc| part != loc)
            })
            .map(|part| solstone_core_tokens::count(&part))
            .sum();
        let unpadded_tokens = unpadded_text_tokens + unpadded_schema_tokens;

        let target_leftover = 400u32;
        let pad_tokens = floor_budget
            .saturating_sub(unpadded_tokens)
            .saturating_add(story_tokens)
            .saturating_sub(target_leftover);
        let user_instruction = " a".repeat(pad_tokens as usize);

        let talent = prepared(
            "morning_briefing",
            LOCATION_DAY,
            json!({
                "hook": {"pre": "morning_briefing"},
                "prompt": "Prompt with $activity_digest",
                "json_schema": {"type": "object"},
                "user_instruction": user_instruction,
                "max_output_tokens": max_output_tokens,
            }),
        );
        let packet = freeze(talent, &context).unwrap();
        let (thawed, _) = thaw(&packet).unwrap();

        let schema_tokens = match thawed.config.get("json_schema") {
            Some(Value::String(s)) => solstone_core_tokens::count(s),
            Some(val) => solstone_core_tokens::count(&val.to_string()),
            None => 0,
        };
        let total_text_tokens: u32 = crate::model_text_parts(&thawed.config)
            .iter()
            .map(|part| solstone_core_tokens::count(part))
            .sum();
        assert!(total_text_tokens + schema_tokens <= floor_budget);
        assert!(thawed.config.get("_daily_location_fingerprint").is_some());
        let omitted = thawed
            .config
            .get("_daily_location_omitted")
            .and_then(Value::as_u64)
            .expect("_daily_location_omitted must be present");
        assert!(omitted >= 1);

        let model_parts = crate::model_text_parts(&thawed.config);
        for part in &model_parts {
            assert!(
                !part.contains("location entries omitted:"),
                "no omission gap prose in model prompt: {part}"
            );
        }
        let state = &packet["state"]["MorningBriefing"];
        assert_eq!(state.get("language").and_then(Value::as_str), language);
        let gaps: Vec<Gap> = serde_json::from_value(state["gap_reasons"].clone()).unwrap();
        assert!(
            gaps.iter()
                .any(|gap| matches!(gap, Gap::Location { count } if u64::from(*count) == omitted)),
            "Gap::Location must be recorded in state for how-this-was-written: {gaps:?}"
        );
        assert!(
            gaps.iter()
                .any(|gap| matches!(gap, Gap::Stories { .. } | Gap::Activities { .. })),
            "story or activity omission must be recorded in state: {gaps:?}"
        );
    }

    #[test]
    fn morning_briefing_total_location_omission_fits_floor_budget() {
        let root = tempfile::tempdir().unwrap();
        location_journal(root.path(), LOCATION_DAY);
        let observations = rendered_observations(root.path());
        assert!(!observations.is_empty());
        let total = observations.len();

        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let record = json!({
            "id": "act-1",
            "title": "Short Activity",
            "segments": ["090000_300"],
            "story": {"body": "S".repeat(1500)},
        });
        write(
            root.path(),
            &format!("facets/work/activities/{LOCATION_DAY}.jsonl"),
            &format!("{record}\n"),
        );

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let max_output_tokens = 1024u32;
        let floor_budget = solstone_core_local::generate::compute_input_budget(
            max_output_tokens,
            solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
        );

        let unpadded = freeze(
            prepared(
                "morning_briefing",
                LOCATION_DAY,
                json!({
                    "hook": {"pre": "morning_briefing"},
                    "prompt": "Prompt with $activity_digest",
                    "json_schema": {"type": "object"},
                    "max_output_tokens": max_output_tokens,
                }),
            ),
            &context,
        )
        .unwrap();
        let (thawed_unpadded, _) = thaw(&unpadded).unwrap();
        let base_prompt = thawed_unpadded.config["prompt"].as_str().unwrap();
        let schema_tokens = solstone_core_tokens::count(&json!({"type": "object"}).to_string());
        let pad_tokens = floor_budget
            .saturating_sub(solstone_core_tokens::count(base_prompt))
            .saturating_sub(schema_tokens);

        let packet = freeze(
            prepared(
                "morning_briefing",
                LOCATION_DAY,
                json!({
                    "hook": {"pre": "morning_briefing"},
                    "prompt": "Prompt with $activity_digest",
                    "json_schema": {"type": "object"},
                    "user_instruction": " a".repeat(pad_tokens as usize),
                    "max_output_tokens": max_output_tokens,
                }),
            ),
            &context,
        )
        .unwrap();
        let (thawed, _) = thaw(&packet).unwrap();
        let total_tokens = count_tokens(&crate::model_text_parts(&thawed.config)) + schema_tokens;
        assert!(total_tokens <= floor_budget);
        assert!(thawed.config.get("_daily_location_text").is_none());
        assert_eq!(
            thawed
                .config
                .get("_daily_location_omitted")
                .and_then(Value::as_u64),
            Some(total as u64)
        );
        let gaps: Vec<Gap> =
            serde_json::from_value(packet["state"]["MorningBriefing"]["gap_reasons"].clone())
                .unwrap();
        assert!(gaps.contains(&Gap::Location {
            count: u32::try_from(total).unwrap(),
        }));
    }

    #[test]
    fn morning_briefing_records_exact_read_activities_and_stories_under_non_tail_cutting() {
        let root = tempfile::tempdir().unwrap();
        location_journal(root.path(), "20270101");
        solstone_core_facets::create_facet(root.path(), "a", "A", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(root.path(), "b", "B", "", "", "", None).unwrap();

        // Activity 1: short story (dropped first under smart cutting).
        // Activity 2: story-less activity (remains Whole, must NOT count in read_stories).
        // Activity 3: long duration story (kept Whole, counts in read_stories).
        let huge_short = " word".repeat(35_000);
        write(
            root.path(),
            &format!("facets/a/activities/{LOCATION_DAY}.jsonl"),
            &format!(
                "{}\n{}\n",
                json!({"id":"short_with_story","title":"Short","segments":["090000_60"],"story":{"body":huge_short}}),
                json!({"id":"no_story","title":"Plain note","segments":["100000_1800"]}),
            ),
        );
        write(
            root.path(),
            &format!("facets/b/activities/{LOCATION_DAY}.jsonl"),
            &format!(
                "{}\n",
                json!({"id":"long_with_story","title":"Deep session","segments":["110000_7200"],"story":{"body":"You spent two hours on design."}}),
            ),
        );

        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let packet = freeze(
            prepared(
                "morning_briefing",
                LOCATION_DAY,
                json!({
                    "hook": {"pre": "morning_briefing"},
                    "prompt": "Prompt with $activity_digest",
                    "json_schema": {"type": "object"},
                    "max_output_tokens": 1024,
                }),
            ),
            &context,
        )
        .unwrap();
        let state = &packet["state"]["MorningBriefing"];
        assert_eq!(state["read_activities"], json!(3));
        assert_eq!(state["read_stories"], json!(1));
        let (thawed, _) = thaw(&packet).unwrap();
        let prompt = thawed.config["prompt"].as_str().unwrap();
        assert!(
            prompt.contains("You spent two hours on design."),
            "{prompt}"
        );
        assert!(prompt.contains("Plain note"), "{prompt}");
        assert!(!prompt.contains(&huge_short[..100]));
    }

    #[test]
    fn pre_upgrade_frozen_morning_briefing_packet_thaws_and_replaces_legacy_model() {
        let legacy_packet = json!({
            "version": 1,
            "hook": "morning_briefing",
            "prepared": {
                "name": "morning_briefing",
                "config": {
                    "day": "20261001",
                    "output": "json",
                    "model": "local/qwen3.5-4b",
                    "hook": {"pre": "morning_briefing"},
                    "briefing_metadata": "{\"generated\":\"2026-10-02T07:00:00\",\"model\":\"solstone\",\"sources\":{\"segments\":0},\"gaps\":[],\"coverage_preamble\":\"\"}",
                    "prompt": "Legacy frozen prompt"
                }
            },
            "state": {
                "MorningBriefing": {
                    "values": {"briefing_analysis_day": "20261001"},
                    "activities": [{
                        "facet": "work",
                        "day": "20261001",
                        "id": "legacy_1",
                        "start": "09:00",
                        "end": "10:00",
                        "target_date": "20261001",
                        "duration": 60,
                        "title": "Legacy title",
                        "description": null,
                        "details": null,
                        "participants": ["Alice"],
                        "entities": ["OldEntity"],
                        "source_limitation": false,
                        "story_body": "Legacy story.",
                        "scheduled": [],
                        "playback": false,
                        "playback_part": false
                    }],
                    "initial_gaps": ["the latest pulse"],
                    "gap_reasons": [{"kind": "pulse"}, {"kind": "stories", "count": 1}],
                    "counts": {"segments": 0},
                    "generated": "2026-10-02T07:00:00",
                    "model": "local/qwen3.5-4b"
                }
            }
        });
        let (thawed, stage) = thaw(&legacy_packet).expect("pre-upgrade frozen packet must thaw");
        let (_, PrePostState::MorningBriefing(state)) = stage.unwrap() else {
            panic!("expected MorningBriefing state");
        };
        assert_eq!(state.activities.len(), 1);
        assert_eq!(state.activities[0].participants, vec!["Alice"]);
        assert_eq!(state.gap_reasons, Some(vec![Gap::Stories { count: 1 }]));
        let reply = r#"{"metadata":{"generated":"2026-10-02T07:00:00","model":"solstone"},"yesterday":["Kept"]}"#;
        let out = crate::partial_input::output(reply, &thawed);
        let parsed: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(parsed["metadata"]["model"], "local/qwen3.5-4b");
    }

    #[test]
    fn morning_briefing_freeze_succeeds_without_prompt() {
        let root = tempfile::tempdir().unwrap();
        location_journal(root.path(), LOCATION_DAY);

        let cfg_path = root.path().join("config/journal.json");
        let mut cfg: Value =
            serde_json::from_str(&std::fs::read_to_string(&cfg_path).unwrap()).unwrap();
        cfg["providers"] = json!({
            "active": {
                "provider": "test",
                "model": "test-model"
            }
        });
        std::fs::write(&cfg_path, serde_json::to_string(&cfg).unwrap()).unwrap();

        solstone_core_facets::create_facet(root.path(), "fictional", "Fictional", "", "", "", None)
            .unwrap();

        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        for p in [&talent_root, &apps_root, &templates_dir] {
            std::fs::create_dir_all(p).unwrap();
        }
        let src_talent =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone/talent");
        std::fs::copy(
            src_talent.join("morning_briefing.md"),
            talent_root.join("morning_briefing.md"),
        )
        .unwrap();
        std::fs::copy(
            src_talent.join("morning_briefing.schema.json"),
            talent_root.join("morning_briefing.schema.json"),
        )
        .unwrap();

        let paths = crate::prepare::RuntimePaths {
            talent_root,
            apps_root,
            templates_dir,
        };
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };

        let request = json!({
            "name": "morning_briefing",
            "day": LOCATION_DAY,
        })
        .as_object()
        .unwrap()
        .clone();
        let prepared_talent = crate::prepare::prepare(
            request,
            &paths,
            &context,
            crate::prepare::PrepareMode::Execute,
        )
        .expect("prepare must succeed");

        assert!(
            prepared_talent.config.get("prompt").is_none(),
            "prompt must be absent before freeze"
        );
        let pre_ui = prepared_talent
            .config
            .get("user_instruction")
            .and_then(Value::as_str)
            .expect("user_instruction must be present");
        assert!(
            pre_ui.contains("$activity_digest"),
            "user_instruction must contain literal $activity_digest before freeze"
        );

        let packet = freeze(prepared_talent, &context).expect("freeze must succeed");
        let (thawed, _) = thaw(&packet).unwrap();

        assert!(
            thawed
                .config
                .get("_briefing_generated")
                .and_then(Value::as_str)
                .is_some(),
            "_briefing_generated must be stamped on config"
        );
        let post_ui = thawed
            .config
            .get("user_instruction")
            .and_then(Value::as_str)
            .expect("user_instruction must be present");
        assert!(post_ui.contains("Thursday, October 1, 2026"), "{post_ui}");
        assert!(!post_ui.contains("$activity_digest"), "{post_ui}");
        assert!(!post_ui.contains("$briefing_day_label"), "{post_ui}");

        let model_parts = crate::model_text_parts(&thawed.config);
        let max_output_tokens = thawed
            .config
            .get("max_output_tokens")
            .and_then(Value::as_u64)
            .and_then(|t| u32::try_from(t).ok())
            .expect("max_output_tokens must be set on prepared talent");
        let floor_budget = solstone_core_local::generate::compute_input_budget(
            max_output_tokens,
            solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS,
        );
        let total_text_tokens: u32 = model_parts
            .iter()
            .map(|part| solstone_core_tokens::count(part))
            .sum();
        let schema_tokens = match thawed.config.get("json_schema") {
            Some(Value::String(s)) => solstone_core_tokens::count(s),
            Some(val) => solstone_core_tokens::count(&val.to_string()),
            None => 0,
        };
        assert!(total_text_tokens + schema_tokens <= floor_budget);

        let loc_text = thawed
            .config
            .get("_daily_location_text")
            .and_then(Value::as_str)
            .expect("_daily_location_text must be present");
        assert!(loc_text.lines().any(|l| l.starts_with("- ")));
    }

    fn briefing_request(root: &std::path::Path) -> (Vec<String>, serde_json::Map<String, Value>) {
        let cfg_path = root.join("config/journal.json");
        let mut cfg: Value =
            serde_json::from_str(&std::fs::read_to_string(&cfg_path).unwrap()).unwrap();
        cfg["providers"] = json!({"active": {"provider": "test", "model": "test-model"}});
        std::fs::write(&cfg_path, serde_json::to_string(&cfg).unwrap()).unwrap();
        let talent_root = root.join("talent");
        let apps_root = root.join("apps");
        let templates_dir = root.join("templates");
        for p in [&talent_root, &apps_root, &templates_dir] {
            std::fs::create_dir_all(p).unwrap();
        }
        let src_talent =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone/talent");
        for file in ["morning_briefing.md", "morning_briefing.schema.json"] {
            std::fs::copy(src_talent.join(file), talent_root.join(file)).unwrap();
        }
        let paths = crate::prepare::RuntimePaths {
            talent_root,
            apps_root,
            templates_dir,
        };
        let context = ExecutionContext {
            journal: root.to_owned(),
        };
        let request = json!({"name": "morning_briefing", "day": LOCATION_DAY})
            .as_object()
            .unwrap()
            .clone();
        let prepared = crate::prepare::prepare(
            request,
            &paths,
            &context,
            crate::prepare::PrepareMode::Execute,
        )
        .unwrap();
        let packet = freeze(prepared, &context).unwrap();
        let (thawed, _) = thaw(&packet).unwrap();
        (crate::model_text_parts(&thawed.config), thawed.config)
    }

    #[test]
    fn a_briefing_at_the_limit_is_the_same_request_for_every_model() {
        let long = "a-long-model-name/".repeat(17);
        for places in [false, true] {
            let root = tempfile::tempdir().unwrap();
            // Places count from this day on.
            location_journal(root.path(), if places { LOCATION_DAY } else { "20270101" });
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            let activity = json!({"id":"a","title":"Activity","start":"09:00","story":{"body":" b".repeat(400)}});
            write(
                root.path(),
                &format!("facets/work/activities/{LOCATION_DAY}.jsonl"),
                &format!("{activity}\n"),
            );
            let context = ExecutionContext {
                journal: root.path().to_owned(),
            };
            let ask = |model: &str, filler: usize| {
                let mut talent = prepared(
                    "morning_briefing",
                    LOCATION_DAY,
                    json!({
                        "model": model,
                        "user_instruction": " a".repeat(filler),
                        "prompt": "$activity_digest",
                    }),
                );
                let PrePostState::MorningBriefing(mut state) =
                    crate::morning_briefing::build(&mut talent, &context).unwrap()
                else {
                    panic!("not a briefing")
                };
                state.generated = "2026-10-02T02:00:00".to_owned();
                let state = PrePostState::MorningBriefing(state);
                crate::morning_briefing::apply_prompt_override(&mut talent, &state).unwrap();
                let PrePostState::MorningBriefing(state) = state else {
                    unreachable!()
                };
                attach_daily_location(
                    &mut talent,
                    &mut FrozenState::MorningBriefing(state),
                    &context,
                    "morning_briefing",
                )
                .unwrap();
                let left_out = talent
                    .briefing
                    .unwrap()
                    .gaps
                    .iter()
                    .any(|gap| matches!(gap, Gap::Stories { .. } | Gap::Location { .. }));
                (left_out, crate::model_text_parts(&talent.config))
            };
            // The fullest request that still holds everything (bounded below the
            // 31,488-token floor so filler alone never exceeds the budget).
            let (mut fits, mut over) = (0, 31_400);
            while over - fits > 1 {
                let middle = (fits + over) / 2;
                if ask("m", middle).0 {
                    over = middle;
                } else {
                    fits = middle;
                }
            }
            for filler in [fits, over] {
                let (left_out, text) = ask("m", filler);
                assert_eq!(left_out, filler == over);
                assert_eq!(ask(&long, filler), (left_out, text.clone()));
                let text = text.concat();
                assert!(!text.contains(&long));
            }
        }
    }

    #[test]
    fn the_model_is_sent_no_body_fact_even_on_a_day_that_has_them() {
        use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows};
        let plain = tempfile::tempdir().unwrap();
        location_journal(plain.path(), LOCATION_DAY);
        solstone_core_facets::create_facet(plain.path(), "body", "Body", "", "", "", None).unwrap();
        let with_body = tempfile::tempdir().unwrap();
        location_journal(with_body.path(), LOCATION_DAY);
        // A workout on the very day the briefing is for.
        let root = with_body.path();
        std::fs::create_dir_all(root.join("imports")).unwrap();
        std::fs::write(
            root.join("imports/.apple_health-zone.json"),
            r#"{"zone":"America/Denver"}"#,
        )
        .unwrap();
        let date = solstone_core_time::parse_day(LOCATION_DAY).unwrap();
        let mut row = BodyRow::new(
            RowKind::Experience,
            "w1".to_owned(),
            "apple_health",
            "HKWorkoutActivityTypeRunning",
            "Running".to_owned(),
        );
        row.experience = Some("workout".to_owned());
        row.start = Some(format!("{} 07:00:00 -0600", date.strftime("%Y-%m-%d")));
        row.end = Some(format!("{} 07:40:00 -0600", date.strftime("%Y-%m-%d")));
        row.by = Some("Synthetic Watch".to_owned());
        row.values
            .insert("distance".to_owned(), "5.0 km".to_owned());
        let window = root.join(format!(
            "chronicle/{LOCATION_DAY}/import.apple_health/070000_3600"
        ));
        std::fs::create_dir_all(window.join("talents")).unwrap();
        std::fs::write(
            window.join("body.jsonl"),
            encode_rows(std::slice::from_ref(&row)),
        )
        .unwrap();
        solstone_core_facets::create_facet(root, "body", "Body", "", "", "", None).unwrap();
        let record = json!({"id":"body_w1","source":"body","activity":"workout",
            "account":{"key":"import.apple_health\u{1f}w1","start":row.start,"end":row.end,
                "recorder":"x","type":"running","arrived":LOCATION_DAY}});
        let _ = solstone_core_facets::append_activity_record(
            root,
            "body",
            LOCATION_DAY,
            record.as_object().unwrap().clone(),
        )
        .unwrap();
        // The day does have a body line to show.
        assert!(
            !solstone_core_location::body_records::day_lines(root, LOCATION_DAY)
                .unwrap()
                .is_empty()
        );

        let (plain_parts, _) = briefing_request(plain.path());
        let (body_parts, body_config) = briefing_request(root);
        // The one thing that may differ is the minute each was generated in.
        let unclocked = |parts: Vec<String>| {
            parts
                .into_iter()
                .map(|part| {
                    part.split('\n')
                        .filter(|line| !line.trim_start().starts_with("\"generated\""))
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            unclocked(plain_parts),
            unclocked(body_parts.clone()),
            "the model request differs"
        );
        let sent = body_parts.join("\n");
        for fact in ["Synthetic Watch", "5.0 km", "07:40", "body_w1"] {
            assert!(!sent.contains(fact), "{fact} reached the model");
        }
        assert!(
            !body_config.keys().any(|key| key.starts_with("_daily_body")),
            "{body_config:?}"
        );
    }

    #[test]
    fn clip_location_part_drops_whole_observations_under_the_byte_cap() {
        let rendered = "# location\n\n- one\n- two\n- three\n";
        let (full, omitted) = clip_location_part("Label.", rendered, 10_000);
        assert_eq!(omitted, 0);
        let full = full.expect("all three lines fit");
        assert!(full.contains("- one\n") && full.contains("- three\n"));
        let (shrunk, omitted) = clip_location_part("Label.", rendered, full.len() - 1);
        assert_eq!(omitted, 1);
        let shrunk = shrunk.expect("two lines fit");
        assert!(shrunk.contains("- two\n"));
        assert!(!shrunk.contains("- three\n"));
        let (none, count) = clip_location_part("Label.", rendered, 1);
        assert!(none.is_none());
        assert_eq!(count, 3);
        let (none, count) = clip_location_part("Label.", "# heading only\n", 10_000);
        assert!(none.is_none());
        assert_eq!(count, 0);
    }

    #[test]
    fn location_is_sized_the_same_whatever_the_local_engine_launched() {
        let root = tempfile::tempdir().unwrap();
        location_journal(root.path(), LOCATION_DAY);
        let observations = rendered_observations(root.path());
        assert!(!observations.is_empty());
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let freeze_with = |prompt: &str| {
            freeze(
                prepared(
                    "morning_briefing",
                    LOCATION_DAY,
                    json!({"hook":{"pre":"morning_briefing"},"skip_reason":"no_input","prompt":prompt}),
                ),
                &context,
            )
            .unwrap()
        };

        // Whatever window the local engine was launched with, the request is the same.
        let unlaunched = freeze_with("keep me");
        for launched in [b"300".as_slice(), b"16384", b"262144"] {
            write_bytes(root.path(), "health/local.ctx", launched);
            assert_eq!(freeze_with("keep me"), unlaunched);
        }
        let config = unlaunched["prepared"]["config"].as_object().unwrap();
        assert!(config.get("_daily_location_omitted").is_none());
        let parts = text_parts(&thaw(&unlaunched).unwrap().0);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0], "keep me");
        for observation in &observations {
            assert!(parts[1].contains(observation.trim_end()));
        }

        // Input that already fills the floor budget leaves no room for location.
        let large = " a".repeat(solstone_core_local::plan::LOCAL_MIN_CONTEXT_TOKENS as usize);
        let packet = freeze_with(&large);
        let config = packet["prepared"]["config"].as_object().unwrap();
        assert_eq!(
            config.get("prompt").and_then(Value::as_str),
            Some(large.as_str())
        );
        assert!(config.get("_daily_location_fingerprint").is_some());
        assert!(config.get("_daily_location_text").is_none());
        assert_eq!(
            config
                .get("_daily_location_omitted")
                .and_then(Value::as_u64),
            Some(u64::try_from(observations.len()).unwrap())
        );
        let parts = text_parts(&thaw(&packet).unwrap().0);
        assert_eq!(parts, vec![large]);
        for coordinate in ["39.75", "105.2", "105.0"] {
            assert!(!parts[0].contains(coordinate));
        }
    }
    #[cfg(feature = "full-tests")]
    #[test]
    fn capture_excludes_a_supported_place_name_aba() {
        let root = tempfile::tempdir().unwrap();
        location_journal(root.path(), LOCATION_DAY);
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let before =
            solstone_core_location::daily_location_fingerprint(root.path(), LOCATION_DAY).unwrap();
        let journal = root.path().to_path_buf();
        let worker = std::rc::Rc::new(std::cell::RefCell::new(None));
        let saved_worker = worker.clone();
        CAPTURE_BARRIER.with(|slot| {
            *slot.borrow_mut() = Some(Box::new(move || {
                let (sent, received) = std::sync::mpsc::channel();
                let handle = std::thread::spawn(move || {
                    let original =
                        solstone_core_location::places::PlaceStore::update(&journal, |store| {
                            store.places[0].name.replace("Transient name".into())
                        })
                        .unwrap();
                    solstone_core_location::places::PlaceStore::update(&journal, |store| {
                        store.places[0].name = original;
                    })
                    .unwrap();
                    // The probe receiver ends before capture releases admission.
                    let _ = sent.send(());
                });
                *saved_worker.borrow_mut() = Some(handle);
                assert!(
                    matches!(
                        received.recv_timeout(std::time::Duration::from_millis(100)),
                        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
                    ),
                    "supported ABA passed through capture"
                );
            }))
        });
        let mut talent = prepared("morning_briefing", LOCATION_DAY, json!({}));
        attach_daily_location(
            &mut talent,
            &mut FrozenState::None,
            &context,
            "morning_briefing",
        )
        .unwrap();
        worker.borrow_mut().take().unwrap().join().unwrap();
        assert_eq!(
            solstone_core_location::daily_location_fingerprint(root.path(), LOCATION_DAY).unwrap(),
            before
        );
        assert_eq!(talent.config["_daily_location_fingerprint"], before);
        assert!(
            !talent.config["_daily_location_text"]
                .as_str()
                .unwrap()
                .contains("Transient name")
        );
    }
    #[test]
    fn dense_location_lines_are_clipped_to_their_counted_room() {
        // Every digit is its own token, so these lines run under 3 bytes a token.
        let rendered: String = std::iter::once("# location\n\n".to_owned())
            .chain((0..200).map(|i| {
                format!("- a visit your phone reported at Home: arrived 07:{i:02}, left 18:03.\n")
            }))
            .collect();
        let label = location_label(LOCATION_DAY);
        for room in [200, 600, 1_500] {
            let (part, omitted) = clip_location_to_room(&label, &rendered, room);
            let part = part.expect("some lines fit");
            assert!(solstone_core_tokens::count(&part) <= room, "room {room}");
            let kept = 200 - omitted as usize;
            let (one_more, _) = clip_location_part(&label, &rendered, part.len() + 80);
            assert!(
                solstone_core_tokens::count(&one_more.unwrap()) > room,
                "room {room} keeps {kept} lines and could keep one more"
            );
        }
    }

    #[test]
    fn a_large_whole_first_observation_that_fits_is_not_discarded() {
        let talent = prepared("morning_briefing", LOCATION_DAY, json!({}));
        let rendered = format!("# location\n\n- {}\n", "長".repeat(3500));
        let label = location_label(LOCATION_DAY);
        let (part, omitted) = fit_location_part(&talent, &label, &rendered);
        let part = part.expect("a complete observation fits the 16 KiB and request budgets");
        assert!(part.len() <= LOCATION_PART_BYTE_CAP);
        assert!(part.ends_with(&format!("- {}\n", "長".repeat(3500))));
        assert_eq!(omitted, 0);
    }
}
