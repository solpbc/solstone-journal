// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-segment entity detection hook.

use crate::contract::{CommitPlan, GateDecision, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{
    ExecutionContext, PreparedTalent, RuntimeOutcome, StageError, apply_template_vars, stage_error,
};
use serde_json::{Map, Value};
use solstone_core_system_health::find_segment_dir;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

pub const NOTABILITY_LABELS: [(&str, &str); 3] = [
    ("high", "This was a main focus"),
    ("medium", "This came up clearly"),
    ("low", "This came up in passing"),
];
pub const CENTRALITY_LABELS: [(&str, &str); 3] = [
    ("high", "central to this moment"),
    ("medium", "meaningfully involved"),
    ("low", "a peripheral mention"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct DetectionState {
    packet: String,
    inline_output: Option<String>,
}
fn segment(prepared: &PreparedTalent, journal: &std::path::Path) -> Option<std::path::PathBuf> {
    find_segment_dir(
        journal,
        prepared.config.get("day")?.as_str()?,
        prepared.config.get("segment")?.as_str()?,
        prepared.config.get("stream").and_then(Value::as_str),
    )
}
fn read_sense(path: &std::path::Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(path.join("talents/sense.json")).ok()?)
        .ok()
        .filter(Value::is_object)
}
fn segment_facets(sense: &Value) -> Vec<Map<String, Value>> {
    sense
        .get("facets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter(|row| {
            row.get("facet")
                .and_then(Value::as_str)
                .is_some_and(|facet| !facet.is_empty())
        })
        .cloned()
        .collect()
}
fn candidate_rows(sense: &Value) -> Vec<Map<String, Value>> {
    sense
        .get("entities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .cloned()
        .collect()
}
pub fn known_lines_for_active_facets(
    journal: &std::path::Path,
    name: &str,
    facets: &[Map<String, Value>],
) -> Vec<String> {
    let mut lookup = ActiveFacetLookup::load(journal, facets, None);
    lookup.known_lines(
        journal,
        name,
        solstone_core_entity_matching::NameOf::UNKNOWN,
        facets,
    )
}

/// Preloaded per-facet entity candidates and lazily cached facet relationships
/// shared across every candidate in [`build_packet`] so the journal entity
/// store is scanned at most once per packet rather than once per
/// `(candidate, facet)` pair.
type FacetCandidatesWithMeta = (
    Vec<solstone_core_entity_matching::EntityNameCandidate>,
    Vec<solstone_core_entity_matching::PoliteCandidateMeta>,
);

struct ActiveFacetLookup {
    candidates_by_facet: BTreeMap<String, Option<FacetCandidatesWithMeta>>,
    relationships_by_facet: BTreeMap<String, Option<BTreeMap<String, Value>>>,
    polite_guards: solstone_core_entity_matching::PoliteGuards,
}

impl ActiveFacetLookup {
    fn load(
        journal: &std::path::Path,
        facets: &[Map<String, Value>],
        preloaded_identities: Option<&solstone_core_entity::ResolvedEntityIdentities>,
    ) -> Self {
        let mut candidates_by_facet = BTreeMap::new();
        let active_facets: BTreeSet<&str> = facets
            .iter()
            .filter_map(|row| row.get("facet").and_then(Value::as_str))
            .collect();
        if active_facets.is_empty() {
            return Self {
                candidates_by_facet,
                relationships_by_facet: BTreeMap::new(),
                polite_guards: solstone_core_entity_matching::PoliteGuards::new(),
            };
        }
        let owned_identities;
        let resolved = match preloaded_identities {
            Some(resolved) => Some(resolved),
            None => {
                owned_identities =
                    solstone_core_entity::every_journal_entity_with_resolved_identities(journal)
                        .ok()
                        .map(|(_, resolved)| resolved);
                owned_identities.as_ref()
            }
        };
        let polite_guards = match resolved {
            Some(resolved) => {
                let owner_names = solstone_core_entity::journal_identity_names(journal);
                solstone_core_entity::polite_guards_from_resolved(
                    resolved,
                    owner_names.iter().map(String::as_str),
                )
            }
            None => solstone_core_entity_matching::PoliteGuards::new(),
        };
        if let Some(resolved) = resolved {
            for facet in active_facets {
                let candidates = solstone_core_facets::list_scoped_facet_entities_with_identities(
                    journal, facet, false, false, resolved,
                )
                .ok()
                .map(|scoped| {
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
                                aka: Vec::new(),
                                emails: Vec::new(),
                            },
                        )
                        .collect::<Vec<_>>();
                    let meta = scoped
                        .iter()
                        .map(|entity| {
                            solstone_core_entity_matching::PoliteCandidateMeta::typed(
                                entity.identity.get("type").and_then(Value::as_str),
                                entity.identity.get("is_principal").and_then(Value::as_bool)
                                    == Some(true),
                            )
                        })
                        .collect::<Vec<_>>();
                    (candidates, meta)
                });
                candidates_by_facet.insert(facet.to_owned(), candidates);
            }
        }
        Self {
            candidates_by_facet,
            relationships_by_facet: BTreeMap::new(),
            polite_guards,
        }
    }

    fn known_lines(
        &mut self,
        journal: &std::path::Path,
        name: &str,
        asked: solstone_core_entity_matching::NameOf,
        facets: &[Map<String, Value>],
    ) -> Vec<String> {
        let mut lines = Vec::new();
        for row in facets {
            let Some(facet) = row.get("facet").and_then(Value::as_str) else {
                continue;
            };
            let Some(Some((candidates, meta))) = self.candidates_by_facet.get(facet) else {
                continue;
            };
            let solstone_core_entity_matching::EntityNameMatchOutcome::Matched {
                candidate_index,
                ..
            } = solstone_core_entity_matching::NameMatcher::with_explicit_polite_guards(
                candidates,
                meta,
                self.polite_guards.clone(),
            )
            .find_detailed_for(name, 90.0, asked)
            else {
                continue;
            };
            let entity_id = candidates[candidate_index]
                .id
                .as_deref()
                .unwrap_or_default();
            let relationships = self
                .relationships_by_facet
                .entry(facet.to_owned())
                .or_insert_with(|| {
                    solstone_core_facets::load_all_facet_relationships(journal, facet).ok()
                });
            let Some(description) = relationships
                .as_ref()
                .and_then(|rels| rels.get(entity_id))
                .and_then(|value| value.get("description"))
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            else {
                continue;
            };
            lines.push(format!("- In {facet}: {description}"));
        }
        if lines.is_empty() {
            vec!["- No saved notes for the active facets.".to_owned()]
        } else {
            lines
        }
    }
}
pub fn daily_summary_lines(
    journal: &std::path::Path,
    day: &str,
    name: &str,
    entity_type: Option<&str>,
    facets: &[Map<String, Value>],
) -> Vec<String> {
    let slug = solstone_core_entity_matching::entity_slug(name);
    let key = solstone_core_entity_matching::normalize_resolution_query(name);
    let spelling = solstone_core_entity_matching::NameSpelling::new(name);
    let mut lines = Vec::new();
    for row in facets {
        let Some(facet) = row.get("facet").and_then(Value::as_str) else {
            continue;
        };
        let Ok(entities) = solstone_core_facets::read_detected_entities(journal, facet, day) else {
            continue;
        };
        let row_name = |entity: &Value| {
            solstone_core_entity_matching::normalize_resolution_query(
                entity
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            )
        };
        // The row for this name as written, else a row that shares its slug.
        // Never a person's for a place, nor a place's for a person, nor one
        // person's for another whose name only reads the same.
        let row_where = |matches: &dyn Fn(&Value) -> bool| {
            solstone_core_facets::detected_row_for(
                entities.iter().enumerate(),
                entity_type,
                matches,
            )
        };
        let entity = row_where(&|entity| row_name(entity) == key)
            .or_else(|| {
                row_where(&|entity| {
                    entity.get("id").and_then(Value::as_str) == Some(slug.as_str())
                        && (!solstone_core_entity::entity_type_is_person(entity["type"].as_str())
                            || spelling.to_id_holder(entity["name"].as_str())
                                == solstone_core_entity_matching::SpellingRelation::Same)
                })
            })
            .and_then(|index| entities.get(index));
        if let Some(description) = entity
            .and_then(|entity| entity.get("description"))
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
        {
            lines.push(format!("Summary so far today in {facet}: {description}"));
        }
    }
    if lines.is_empty() {
        vec!["Summary so far today: Nothing saved yet in the active facets.".to_owned()]
    } else {
        lines
    }
}
pub fn build_packet(
    journal: &std::path::Path,
    day: &str,
    facets: &[Map<String, Value>],
    candidates: &[Map<String, Value>],
) -> String {
    build_packet_with_resolved_identities(journal, day, facets, candidates, None)
}

fn build_packet_with_resolved_identities(
    journal: &std::path::Path,
    day: &str,
    facets: &[Map<String, Value>],
    candidates: &[Map<String, Value>],
    preloaded_identities: Option<&solstone_core_entity::ResolvedEntityIdentities>,
) -> String {
    let mut lines = vec![
        "This is a moment from today. You keep a running daily log of who and what mattered, organized by facet.".to_owned(),
        String::new(),
        "## Facets active in this moment".to_owned(),
        String::new(),
    ];
    for row in facets {
        let facet = row.get("facet").and_then(Value::as_str).unwrap_or_default();
        let description = solstone_core_facets::read_facet_declaration(journal, facet)
            .ok()
            .flatten()
            .map(|value| value.description)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "No description saved.".to_owned());
        let activity = row
            .get("activity")
            .and_then(Value::as_str)
            .unwrap_or_default();
        lines.extend([
            format!("### {facet}"),
            format!("Facet: {description}"),
            format!("What happened here: {activity}"),
            format!(
                "Why it matters: {}.",
                notability_label(row.get("level").unwrap_or(&Value::Null))
            ),
            String::new(),
        ]);
    }
    lines.extend(["## People and things noticed".to_owned(), String::new()]);
    let has_named_candidate = candidates.iter().any(|candidate| {
        candidate
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|name| !name.trim().is_empty())
    });
    let mut facet_lookup = if has_named_candidate {
        Some(ActiveFacetLookup::load(
            journal,
            facets,
            preloaded_identities,
        ))
    } else {
        None
    };
    let both = names_of_both(candidates);
    for candidate in candidates {
        let name = candidate
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        if name.is_empty() {
            continue;
        }
        let context = candidate
            .get("context")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let entity_type = candidate.get("type").and_then(Value::as_str);
        let is_place = solstone_core_entity::entity_type_is_place(entity_type);
        let ending = if is_place
            && both.contains(&solstone_core_entity_matching::normalize_resolution_query(
                name,
            )) {
            PLACE_HEADING_ENDING
        } else {
            ""
        };
        lines.extend([format!("### {name}{ending}"), "What's known:".to_owned()]);
        if let Some(lookup) = facet_lookup.as_mut() {
            lines.extend(lookup.known_lines(
                journal,
                name,
                solstone_core_entity_matching::NameOf::typed(entity_type),
                facets,
            ));
        }
        lines.extend(daily_summary_lines(journal, day, name, entity_type, facets));
        // Told only the name, the step leaves out most places that mattered.
        lines.push(format!(
            "In this moment: {}{}",
            if is_place { "This is a place. " } else { "" },
            if context.is_empty() {
                "No one-line activity was provided."
            } else {
                context
            }
        ));
        if let Some(cue) = centrality_cue(candidate.get("level").unwrap_or(&Value::Null)) {
            lines.push(format!("How central it was: {cue}."));
        }
        lines.push(String::new());
    }
    lines.join("\n").trim().to_owned() + "\n"
}
pub fn notability_label(raw_level: &Value) -> &'static str {
    NOTABILITY_LABELS
        .iter()
        .find_map(|(level, label)| {
            (raw_level.to_string().trim_matches('"') == *level).then_some(*label)
        })
        .unwrap_or("This came up")
}
pub fn centrality_cue(raw_level: &Value) -> Option<&'static str> {
    CENTRALITY_LABELS.iter().find_map(|(level, cue)| {
        (raw_level.to_string().trim_matches('"') == *level).then_some(*cue)
    })
}
pub fn gate(
    prepared: &PreparedTalent,
    context: &ExecutionContext,
) -> Result<GateDecision, StageError> {
    let Some(path) = segment(prepared, &context.journal) else {
        return Ok(GateDecision::Skip("no_sense".to_owned()));
    };
    let Some(sense) = read_sense(&path) else {
        return Ok(GateDecision::Skip("no_sense".to_owned()));
    };
    if segment_facets(&sense).is_empty() {
        return Ok(GateDecision::Skip("no_facets".to_owned()));
    }
    if candidate_rows(&sense).is_empty() {
        return Ok(GateDecision::Skip("no_candidates".to_owned()));
    }
    Ok(GateDecision::Proceed)
}

/// Recovery accepts only an explicit, current empty-facet or empty-candidate
/// decision. The ordinary gate's permissive parsing is not proof for malformed
/// Sense.
pub(crate) fn empty_skip_input_binding(
    prepared: &PreparedTalent,
    context: &ExecutionContext,
) -> Result<Option<(&'static str, String)>, String> {
    use sha2::{Digest, Sha256};
    use solstone_core_journal_io::{JournalRoot, paths::Segment, read_relative_file_bounded};
    let coordinate = |name| {
        prepared
            .config
            .get(name)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("empty detection lacks {name}"))
    };
    let segment = Segment::resolve_exact(
        &context.journal,
        coordinate("day")?,
        prepared
            .config
            .get("stream")
            .and_then(Value::as_str)
            .unwrap_or(solstone_core_journal_io::DEFAULT_STREAM),
        coordinate("segment")?,
    )
    .map_err(|e| e.to_string())?
    .ok_or("empty detection segment disappeared")?;
    let root = JournalRoot::open(&context.journal).map_err(|e| e.to_string())?;
    let relative = segment
        .path()
        .strip_prefix(&context.journal)
        .map_err(|e| e.to_string())?
        .join("talents/sense.json");
    let Some(observed) =
        read_relative_file_bounded(&root, &relative, 4 * 1024 * 1024).map_err(|e| e.to_string())?
    else {
        return Ok(None);
    };
    let sense: Value = serde_json::from_slice(&observed.bytes).map_err(|e| e.to_string())?;
    let facets_array = sense.get("facets").and_then(Value::as_array);
    let reason = if facets_array.is_some_and(Vec::is_empty) {
        "no_facets"
    } else {
        let empty = sense
            .get("entities")
            .and_then(Value::as_array)
            .is_some_and(Vec::is_empty);
        let facets = facets_array.is_some_and(|rows| {
            !rows.is_empty()
                && rows.iter().all(|row| {
                    row.as_object().is_some_and(|row| {
                        row.get("facet")
                            .and_then(Value::as_str)
                            .is_some_and(|facet| !facet.trim().is_empty())
                    })
                })
        });
        if empty && facets {
            "no_candidates"
        } else {
            return Ok(None);
        }
    };
    let source = solstone_core_system::catchup::read_segment_input_fingerprint(
        &context.journal,
        coordinate("day")?,
        segment.path(),
    )
    .map_err(|e| e.to_string())?;
    if read_relative_file_bounded(&root, &relative, 4 * 1024 * 1024)
        .map_err(|e| e.to_string())?
        .as_ref()
        != Some(&observed)
    {
        return Err("empty detection Sense changed".into());
    }
    root.revalidate().map_err(|e| e.to_string())?;
    let mut binding = serde_json::json!({
        "root":root.identity().observation_id(),
        "day":coordinate("day")?,
        "stream":prepared.config.get("stream").and_then(Value::as_str).unwrap_or(solstone_core_journal_io::DEFAULT_STREAM),
        "segment":coordinate("segment")?,
        "sense":{"sha256":format!("{:x}",Sha256::digest(&observed.bytes)),"device":observed.entry.device,"inode":observed.entry.inode,"size":observed.entry.size,"mtime_seconds":observed.entry.mtime.seconds,"mtime_nanoseconds":observed.entry.mtime.nanoseconds},
        "source":source,
    });
    // Preserve exact pre-existing hash shape for `no_candidates` receipts while
    // domain-separating `no_facets` bindings so the two skip reasons can never
    // certify each other.
    if reason != "no_candidates" {
        binding["reason"] = Value::String(reason.to_owned());
    }
    Ok(Some((
        reason,
        format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&binding).map_err(|e| e.to_string())?)
        ),
    )))
}
/// How a place's heading ends when a person in the same moment has its name.
/// The model's answer names an entry by its heading and carries no type.
const PLACE_HEADING_ENDING: &str = " (place)";

/// The names, in resolution form, that this moment gives both a person and a
/// place.
fn names_of_both(candidates: &[Map<String, Value>]) -> BTreeSet<String> {
    let named = |wanted: fn(Option<&str>) -> bool| -> BTreeSet<String> {
        candidates
            .iter()
            .filter(|candidate| wanted(candidate.get("type").and_then(Value::as_str)))
            .filter_map(|candidate| candidate.get("name").and_then(Value::as_str))
            .map(solstone_core_entity_matching::normalize_resolution_query)
            .collect()
    };
    let places = named(solstone_core_entity::entity_type_is_place);
    named(solstone_core_entity::entity_type_is_person)
        .intersection(&places)
        .cloned()
        .collect()
}

/// The name in a place's heading, for an answer that repeats the heading.
fn place_heading_name(text: &str) -> Option<&str> {
    let (name, ending) =
        text.split_at_checked(text.len().checked_sub(PLACE_HEADING_ENDING.len())?)?;
    ending
        .eq_ignore_ascii_case(PLACE_HEADING_ENDING)
        .then(|| name.trim())
        .filter(|name| !name.is_empty())
}

fn build_inline_detection_output(
    facets: &[Map<String, Value>],
    candidates: &[Map<String, Value>],
) -> Option<String> {
    if candidates.is_empty() || !candidates.iter().any(|c| c.contains_key("facet")) {
        return None;
    }
    let active_facets: BTreeSet<&str> = facets
        .iter()
        .filter_map(|row| row.get("facet").and_then(Value::as_str))
        .filter(|f| !f.is_empty())
        .collect();
    let both = names_of_both(candidates);
    let mut detections = Vec::new();
    let mut valid_count = 0_usize;
    for candidate in candidates {
        let Some(facet) = candidate
            .get("facet")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|f| !f.is_empty())
        else {
            continue;
        };
        let Some(name) = candidate
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|n| !n.is_empty())
        else {
            continue;
        };
        if active_facets.contains(facet) {
            valid_count += 1;
        }
        let context = candidate
            .get("context")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .unwrap_or("Involved in this segment.");
        let centrality = candidate
            .get("level")
            .and_then(Value::as_str)
            .filter(|l| matches!(*l, "high" | "medium" | "low"))
            .unwrap_or("medium");
        let mut detection = serde_json::json!({
            "name": name,
            "facet": facet,
            "description": context,
            "centrality": centrality,
        });
        if both.contains(&solstone_core_entity_matching::normalize_resolution_query(
            name,
        )) {
            detection["type"] = candidate.get("type").cloned().unwrap_or_default();
        }
        detections.push(detection);
    }
    let any_high_med = candidates.iter().any(|c| {
        matches!(
            c.get("level").and_then(Value::as_str),
            Some("high" | "medium")
        )
    });
    if valid_count > 0 || !any_high_med {
        Some(serde_json::json!({ "detections": detections }).to_string())
    } else {
        None
    }
}

/// Tells the owner's own names from other people's. What the model is asked about,
/// what is answered without it and what is saved all leave out the same names.
struct Census<'a> {
    owner: crate::JournalOwner,
    live: solstone_core_entity::LiveTypes<'a>,
}

impl<'a> Census<'a> {
    fn of(journal: &std::path::Path, people: &'a [solstone_core_entity::JournalEntity]) -> Self {
        Self {
            owner: crate::JournalOwner::from_entities(journal, people),
            live: solstone_core_entity::LiveTypes::of(people),
        }
    }

    /// A name that only sounds like the owner's may be a saved person's.
    fn is_owner(&self, name: &str) -> bool {
        self.owner.actor(name) == crate::NamedActor::Owner
            || (self.owner.sounds_like(name) && self.live.possible_people(name).is_empty())
    }
}

/// What a moment gives to detect.
struct ToDetect {
    /// Who and what Sense named, less the owner.
    candidates: Vec<Map<String, Value>>,
    /// The answer, when Sense already gave it or there is nobody to ask about.
    inline_output: Option<String>,
    /// The saved entities, when they had to be read.
    identities: Option<solstone_core_entity::ResolvedEntityIdentities>,
}

/// Fails when a person is named and the saved entities can't be read: the owner
/// would be taken for someone else.
fn to_detect(journal: &std::path::Path, sense: &Value) -> Result<ToDetect, String> {
    let is_person = |row: &Map<String, Value>| {
        row.get("type")
            .and_then(Value::as_str)
            .is_some_and(|kind| kind.eq_ignore_ascii_case("person"))
    };
    let mut candidates = candidate_rows(sense);
    let mut identities = None;
    if candidates.iter().any(is_person) {
        let (_, resolved) =
            solstone_core_entity::every_journal_entity_with_resolved_identities(journal)
                .map_err(|error| error.to_string())?;
        let people = resolved
            .iter()
            .map(|(id, (_, value))| solstone_core_entity::JournalEntity {
                id: id.clone(),
                value: value.clone(),
            })
            .collect::<Vec<_>>();
        let census = Census::of(journal, &people);
        candidates.retain(|row| {
            !is_person(row)
                || !census.is_owner(row.get("name").and_then(Value::as_str).unwrap_or_default())
        });
        identities = Some(resolved);
    }
    let inline_output = if candidates.is_empty() {
        Some(serde_json::json!({ "detections": [] }).to_string())
    } else {
        build_inline_detection_output(&segment_facets(sense), &candidates)
    };
    Ok(ToDetect {
        candidates,
        inline_output,
        identities,
    })
}

pub fn unavailable_before_generate(state: &PrePostState) -> Option<&'static str> {
    match state {
        PrePostState::EntityDetection(state) if state.inline_output.is_some() => {
            Some("inline_sense_detection")
        }
        _ => None,
    }
}

pub fn unavailable_commit(
    _: &str,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let PrePostState::EntityDetection(state) = state else {
        return Err(stage_error(
            "unavailable_commit",
            "entities:detection",
            prepared,
            "missing detection state",
        ));
    };
    let Some(output) = state.inline_output.clone() else {
        return Ok(CommitPlan::NoOutput);
    };
    commit(ParsedOutput::Text(output), prepared, &PrePostState::None)
}

const PRE_GENERATE_TRUST_PROBE_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

#[cfg(test)]
std::thread_local! {
    static TEST_PROBE_WAIT: std::cell::Cell<Option<std::time::Duration>> = const { std::cell::Cell::new(None) };
    static TEST_AFTER_PROBE_HOOK: std::cell::RefCell<Option<Box<dyn Fn()>>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn with_test_probe_wait<T>(wait: std::time::Duration, f: impl FnOnce() -> T) -> T {
    struct Reset(Option<std::time::Duration>);
    impl Drop for Reset {
        fn drop(&mut self) {
            TEST_PROBE_WAIT.with(|slot| slot.set(self.0));
        }
    }
    let previous = TEST_PROBE_WAIT.with(|slot| slot.replace(Some(wait)));
    let _reset = Reset(previous);
    f()
}

#[cfg(test)]
pub(crate) fn with_test_after_probe_hook<T>(hook: impl Fn() + 'static, f: impl FnOnce() -> T) -> T {
    struct Reset(Option<Box<dyn Fn()>>);
    impl Drop for Reset {
        fn drop(&mut self) {
            TEST_AFTER_PROBE_HOOK.with(|slot| *slot.borrow_mut() = self.0.take());
        }
    }
    let previous = TEST_AFTER_PROBE_HOOK.with(|slot| slot.borrow_mut().replace(Box::new(hook)));
    let _reset = Reset(previous);
    f()
}

fn pre_generate_probe_wait() -> std::time::Duration {
    #[cfg(test)]
    if let Some(wait) = TEST_PROBE_WAIT.with(|slot| slot.get()) {
        return wait;
    }
    PRE_GENERATE_TRUST_PROBE_WAIT
}

pub fn build(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
) -> Result<PrePostState, RuntimeOutcome> {
    build_cancellable(
        prepared,
        context,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn build_cancellable(
    prepared: &mut PreparedTalent,
    context: &ExecutionContext,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<PrePostState, RuntimeOutcome> {
    if cancellation.is_cancelled() {
        return Err(RuntimeOutcome::Cancelled);
    }
    let path = segment(prepared, &context.journal).ok_or_else(|| RuntimeOutcome::Skipped {
        stage: "entities:detection".to_owned(),
        talent: prepared.name.clone(),
        reason: "no_sense".to_owned(),
    })?;
    let value = read_sense(&path).unwrap_or(Value::Null);
    let facets = segment_facets(&value);
    let ToDetect {
        candidates,
        inline_output,
        identities,
    } = to_detect(&context.journal, &value).map_err(|detail| {
        RuntimeOutcome::StageFailed(stage_error("build", "entities:detection", prepared, detail))
    })?;
    let is_dry_run = prepared
        .config
        .get(crate::DRY_RUN_KEY)
        .and_then(Value::as_bool)
        == Some(true);
    if inline_output.is_none() && !is_dry_run {
        if cancellation.is_cancelled() {
            return Err(RuntimeOutcome::Cancelled);
        }
        let probe = solstone_core_entity::try_hold_entity_trust_lock(
            &context.journal,
            pre_generate_probe_wait(),
        );
        // Drop any acquired guard immediately so entity-trust is never held during inference.
        let probe_result = probe.map(drop);
        #[cfg(test)]
        TEST_AFTER_PROBE_HOOK.with(|slot| {
            if let Some(hook) = slot.borrow().as_ref() {
                hook();
            }
        });
        if cancellation.is_cancelled() {
            return Err(RuntimeOutcome::Cancelled);
        }
        match probe_result {
            Ok(()) => {}
            Err(solstone_core_entity::TrustLockError::Busy) => {
                return Err(RuntimeOutcome::StageFailed(StageError::trust_lock_busy(
                    "build",
                    "entities:detection",
                    prepared.name.clone(),
                    "entity trust lock is busy",
                )));
            }
            Err(solstone_core_entity::TrustLockError::Failed(detail)) => {
                return Err(RuntimeOutcome::StageFailed(stage_error(
                    "build",
                    "entities:detection",
                    prepared,
                    detail,
                )));
            }
        }
    }
    let packet = if inline_output.is_some() {
        String::new()
    } else {
        build_packet_with_resolved_identities(
            &context.journal,
            prepared
                .config
                .get("day")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            &facets,
            &candidates,
            identities.as_ref(),
        )
    };
    Ok(PrePostState::EntityDetection(DetectionState {
        packet,
        inline_output,
    }))
}
pub fn apply_prompt_override(
    prepared: &mut PreparedTalent,
    state: &PrePostState,
) -> Result<(), StageError> {
    let PrePostState::EntityDetection(state) = state else {
        return Err(stage_error(
            "prompt_override",
            "entities:detection",
            prepared,
            "missing detection state",
        ));
    };
    apply_template_vars(
        &mut prepared.config,
        &Map::from_iter([(
            "detection_packet".to_owned(),
            Value::String(state.packet.clone()),
        )]),
    );
    Ok(())
}
pub fn parse(
    output: &str,
    _: &PreparedTalent,
    _: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    Ok(ParsedOutput::Text(output.to_owned()))
}
pub fn commit(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    _: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Text(output) = parsed else {
        return Err(stage_error(
            "commit",
            "entities:detection",
            prepared,
            "expected text output",
        ));
    };
    let (Some(day), Some(segment)) = (
        prepared.config.get("day").and_then(Value::as_str),
        prepared.config.get("segment").and_then(Value::as_str),
    ) else {
        return Ok(CommitPlan::NoOutput);
    };
    Ok(CommitPlan::Write(WriteIntent::EntityDetection {
        output,
        day: day.to_owned(),
        segment: segment.to_owned(),
        stream: prepared
            .config
            .get("stream")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }))
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DetectionApplyError {
    TrustLockBusy(String),
    Failed(String),
}

impl std::fmt::Display for DetectionApplyError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TrustLockBusy(detail) | Self::Failed(detail) => formatter.write_str(detail),
        }
    }
}

pub fn apply_result(
    journal: &std::path::Path,
    output: &str,
    day: &str,
    segment_name: &str,
    stream: Option<&str>,
) -> Result<(), String> {
    apply_result_cancellable_typed(
        journal,
        output,
        day,
        segment_name,
        stream,
        &solstone_core_generate::Cancellation::never(),
    )
    .map_err(|error| error.to_string())
}

pub(crate) fn apply_result_cancellable_typed(
    journal: &std::path::Path,
    output: &str,
    day: &str,
    segment_name: &str,
    stream: Option<&str>,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), DetectionApplyError> {
    let Some(path) = find_segment_dir(journal, day, segment_name, stream) else {
        return Ok(());
    };
    // Sync takes this same claim before replacing a bucket or invalidating
    // its derivatives. Only commit a still-current inline detection.
    let claims = stream
        .filter(|name| name.starts_with("lunchmoney."))
        .map(|_| {
            solstone_core_segment::output_attempt::OutputClaims::acquire(
                [path.join("transaction_rows.jsonl")],
                solstone_core_journal_io::LockOptions::default(),
            )
        })
        .transpose()
        .map_err(|e| DetectionApplyError::Failed(e.to_string()))?;
    let _commit = claims
        .as_ref()
        .map(|claim| claim.commit(&path))
        .transpose()
        .map_err(|e| DetectionApplyError::Failed(e.to_string()))?;
    if claims.is_some() {
        let current = read_sense(&path)
            .map(|sense| to_detect(journal, &sense))
            .transpose()
            .map_err(DetectionApplyError::Failed)?
            .and_then(|detect| detect.inline_output);
        if !path.join("transaction_rows.jsonl").is_file()
            || !path.join("transaction_summary.md").is_file()
            || current.as_deref() != Some(output)
        {
            return Err(DetectionApplyError::Failed(
                "Transaction evidence changed before entity detection.".into(),
            ));
        }
    }
    let _trust =
        solstone_core_facets::hold_facet_trust_lock(journal).map_err(|error| match error {
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_journal_io::LockError::Timeout(timeout),
            ) => DetectionApplyError::TrustLockBusy(timeout.to_string()),
            other => DetectionApplyError::Failed(other.to_string()),
        })?;
    crate::writers::check_cancellation(cancellation).map_err(DetectionApplyError::Failed)?;

    let outcome = path.join("talents/detection_outcome.json");
    let (counts, error) = apply_detections(journal, output, day, &path, cancellation);
    let mut payload = serde_json::json!({
        "wrote": counts.wrote,
        "skipped": counts.skipped,
        "dropped": counts.dropped,
        "dropped_by": counts.dropped_by,
        "errored": counts.errored,
        "error": error,
        "ts": jiff::Timestamp::now().as_millisecond(),
    });
    crate::writers::check_cancellation(cancellation).map_err(DetectionApplyError::Failed)?;
    crate::partial_input::copy_marker(output, payload.as_object_mut().expect("outcome object"));
    fs::create_dir_all(outcome.parent().expect("outcome parent"))
        .map_err(|e| DetectionApplyError::Failed(e.to_string()))?;
    fs::write(outcome, format!("{payload}\n"))
        .map_err(|e| DetectionApplyError::Failed(e.to_string()))?;
    if counts.errored > 0 {
        return Err(DetectionApplyError::Failed(error.unwrap_or_else(|| {
            format!("{} entity detection write(s) failed", counts.errored)
        })));
    }
    Ok(())
}

#[derive(Default)]
struct DetectionCounts {
    wrote: usize,
    skipped: usize,
    dropped: usize,
    /// Why each dropped row went, so a zero-write outcome can be read.
    dropped_by: BTreeMap<&'static str, usize>,
    errored: usize,
}

impl DetectionCounts {
    fn drop(&mut self, reason: &'static str) {
        self.dropped += 1;
        *self.dropped_by.entry(reason).or_default() += 1;
    }
}

fn apply_detections(
    journal: &std::path::Path,
    output: &str,
    day: &str,
    path: &std::path::Path,
    cancellation: &solstone_core_generate::Cancellation,
) -> (DetectionCounts, Option<String>) {
    let mut counts = DetectionCounts::default();
    let mut error = None;
    let origin = solstone_core_journal_io::segment_origin(path);
    let sense = read_sense(path).unwrap_or(Value::Null);
    let facets = sense
        .get("facets")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| row.get("facet").and_then(Value::as_str).map(str::to_owned))
        .collect::<BTreeSet<_>>();
    // A detection takes the type sense gave that name as written, or failing
    // that, the type of a name sharing its slug: the model may respell a name.
    // A name sense gave as both a person's and a place's is told apart by the
    // detection's own type or by the place's heading. Failing both it's the
    // person's, and the place's the second time.
    let mut written_types = BTreeMap::<String, Vec<String>>::new();
    let mut slug_types = BTreeMap::<String, Vec<String>>::new();
    let add = |types: &mut Vec<String>, entity_type: &str| {
        let same = types.iter_mut().find(|other| {
            !solstone_core_entity_matching::types_apart(Some(entity_type), Some(other))
        });
        match same {
            Some(other) => *other = entity_type.to_owned(),
            None => types.push(entity_type.to_owned()),
        }
    };
    for row in sense
        .get("entities")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(name) = row.get("name").and_then(Value::as_str).map(str::trim) else {
            continue;
        };
        if name.is_empty() {
            continue;
        }
        let entity_type = row.get("type").and_then(Value::as_str).unwrap_or_default();
        add(
            written_types
                .entry(solstone_core_entity_matching::normalize_resolution_query(
                    name,
                ))
                .or_default(),
            entity_type,
        );
        add(
            slug_types
                .entry(solstone_core_entity_matching::entity_slug(name))
                .or_default(),
            entity_type,
        );
    }
    for types in written_types.values_mut().chain(slug_types.values_mut()) {
        types.sort_by_key(|kind| solstone_core_entity::entity_type_is_place(Some(kind)));
    }
    let types_of = |name: &str| {
        written_types
            .get(&solstone_core_entity_matching::normalize_resolution_query(
                name,
            ))
            .or_else(|| slug_types.get(&solstone_core_entity_matching::entity_slug(name)))
    };
    let Ok(Value::Object(value)) = serde_json::from_str(output) else {
        return (counts, error);
    };
    let Some(rows) = value.get("detections").and_then(Value::as_array) else {
        return (counts, error);
    };
    let mut kept_by_facet =
        BTreeMap::<String, Vec<solstone_core_facets::DetectedEntityInput>>::new();
    let saved = std::cell::OnceCell::new();
    let mut census = None;
    let mut times_named = BTreeMap::<(String, String), usize>::new();
    for row in rows {
        let Some(row) = row.as_object() else {
            counts.drop("malformed");
            continue;
        };
        let (Some(name), Some(facet), Some(description)) = (
            row.get("name").and_then(Value::as_str),
            row.get("facet").and_then(Value::as_str),
            row.get("description").and_then(Value::as_str),
        ) else {
            counts.drop("malformed");
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            counts.drop("malformed");
            continue;
        }
        if !facets.contains(facet) {
            counts.drop("facet_not_in_sense");
            continue;
        }
        let mut name = name;
        let mut told = row.get("type").and_then(Value::as_str);
        if let Some(place) = place_heading_name(name)
            && types_of(place).is_some_and(|types| types.len() > 1)
        {
            name = place;
            told = Some(solstone_core_entity_matching::PLACE_TYPE);
        }
        let entity_type = types_of(name).and_then(|types| {
            if let Some(told) = told {
                return types
                    .iter()
                    .find(|kind| {
                        !solstone_core_entity_matching::types_apart(Some(told), Some(kind))
                    })
                    .cloned();
            }
            let query = solstone_core_entity_matching::normalize_resolution_query(name);
            let named = times_named.entry((facet.to_owned(), query)).or_default();
            let entity_type = types.get(*named).or(types.last()).cloned();
            *named += 1;
            entity_type
        });
        let Some(entity_type) = entity_type else {
            counts.drop("name_not_in_sense");
            continue;
        };
        if entity_type.eq_ignore_ascii_case("person") {
            let people = match saved
                .get_or_init(|| solstone_core_entity::load_all_journal_entities(journal))
            {
                Ok(people) => people,
                Err(error) => {
                    counts.errored += 1;
                    return (
                        counts,
                        Some(super::outcome_error(
                            "journal.cli.talent.outcome.facet.write",
                            [("error", error)],
                        )),
                    );
                }
            };
            if census
                .get_or_insert_with(|| Census::of(journal, people))
                .is_owner(name)
            {
                counts.drop("owner");
                continue;
            }
        }
        kept_by_facet.entry(facet.to_owned()).or_default().push(
            solstone_core_facets::DetectedEntityInput {
                entity_type,
                name: name.to_owned(),
                description: description.to_owned(),
            },
        );
    }
    for (facet, detections) in kept_by_facet {
        if let Err(detail) = crate::writers::check_cancellation(cancellation) {
            return (counts, Some(detail));
        }
        match solstone_core_facets::upsert_detection_segment(
            journal,
            &facet,
            day,
            &origin,
            &detections,
        ) {
            Ok(report) => {
                counts.wrote += report.wrote;
                // The recording may have been trashed while detection ran.
                if report.wrote == 0 {
                    continue;
                }
                let Some(Census { live, .. }) = &census else {
                    continue;
                };
                for row in detections
                    .iter()
                    .filter(|row| row.entity_type.eq_ignore_ascii_case("person"))
                {
                    if !matches!(
                        solstone_core_segment::owner_deletion_state(path),
                        Ok(solstone_core_segment::OwnerDeletionState::Live)
                    ) {
                        break;
                    }
                    if let Err(detail) = crate::participation::possible_person(
                        journal,
                        live,
                        &facet,
                        &row.name,
                        &serde_json::json!({"lane":"talent.detection","facet":facet,"day":day,"segment":origin}),
                    ) {
                        counts.errored += 1;
                        error = Some(super::outcome_error(
                            "journal.cli.talent.outcome.facet.write",
                            [("error", &detail)],
                        ));
                    }
                }
            }
            Err(upsert_error) => {
                counts.errored += 1;
                error = Some(super::outcome_error(
                    "journal.cli.talent.outcome.facet.write",
                    [("error", &upsert_error)],
                ));
            }
        }
    }
    (counts, error)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_crowded_segment_keeps_its_first_sixteen_detections_and_validates() {
        // A segment with 21 entities ran past the talent's output budget on every
        // retry; the list bound lets an engine close the answer, and a provider
        // that cannot hold it while generating keeps the first items.
        let schema_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../payload/solstone/apps/entities/talent/detection.schema.json");
        let schema_text = fs::read_to_string(&schema_path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", schema_path.display()))
            .replace("\"__RUNTIME_FACETS__\"", "\"work\"");
        let schema: Value = serde_json::from_str(&schema_text).unwrap();
        let detections: Vec<Value> = (0..21)
            .map(|i| {
                serde_json::json!({
                    "name": format!("entity {i}"),
                    "facet": "work",
                    "description": "Ran in the terminal while the work happened."
                })
            })
            .collect();
        let body = serde_json::json!({ "detections": detections }).to_string();
        let result = solstone_core_generate_wire::validate_schema_with_annotations(&body, &schema);
        assert_eq!(
            result.validation["valid"],
            Value::Bool(true),
            "{}",
            result.validation
        );
        assert_eq!(
            result.validation["truncated"],
            serde_json::json!(["/detections"])
        );
        let kept: Value = serde_json::from_str(&result.text).unwrap();
        let kept = kept["detections"].as_array().unwrap();
        assert_eq!(kept.len(), 16);
        assert_eq!(kept[0]["name"], "entity 0");
        assert_eq!(kept[15]["name"], "entity 15");
    }
    #[test]
    fn missing_segment_is_non_creating() {
        // Derived from solstone/apps/entities/talent/detection.py:52-58 and solstone/think/cluster.py:749-764.
        let root = tempfile::tempdir().unwrap();
        assert!(find_segment_dir(root.path(), "20260101", "090000_60", None).is_none());
        assert!(!root.path().join("chronicle").exists());
    }
    #[test]
    fn maps_notability_and_centrality_levels() {
        // Derived from solstone/apps/entities/talent/detection.py:79-85.
        for (level, label, cue) in [
            ("high", "This was a main focus", "central to this moment"),
            ("medium", "This came up clearly", "meaningfully involved"),
            ("low", "This came up in passing", "a peripheral mention"),
        ] {
            assert_eq!(notability_label(&Value::String(level.to_owned())), label);
            assert_eq!(centrality_cue(&Value::String(level.to_owned())), Some(cue));
        }
        assert_eq!(
            notability_label(&Value::String("other".to_owned())),
            "This came up"
        );
        assert_eq!(centrality_cue(&Value::String("other".to_owned())), None);
    }
    /// A journal whose one moment on 2026-01-01 holds `entities`, with what the
    /// moment gives each of them.
    fn moment(entities: Value) -> (tempfile::TempDir, std::path::PathBuf) {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let segment = root.path().join("chronicle/20260101/default/090000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        let sense = serde_json::json!({"facets": [{"facet": "work"}], "entities": entities});
        fs::write(segment.join("talents/sense.json"), sense.to_string()).unwrap();
        (root, segment)
    }

    /// The day's `(type, name, description)` rows after `output` is applied.
    fn rows_after(
        root: &std::path::Path,
        segment: &std::path::Path,
        output: &str,
    ) -> Vec<(String, String, String)> {
        let never = solstone_core_generate::Cancellation::never();
        let (_, error) = apply_detections(root, output, "20260101", segment, &never);
        assert_eq!(error, None);
        solstone_core_facets::read_detected_entities(root, "work", "20260101")
            .unwrap()
            .iter()
            .map(|row| {
                let text = |key: &str| row[key].as_str().unwrap().to_owned();
                (text("type"), text("name"), text("description"))
            })
            .collect()
    }

    fn of(kind: &str, name: &str, description: &str) -> (String, String, String) {
        (kind.to_owned(), name.to_owned(), description.to_owned())
    }

    #[test]
    fn an_inline_answer_keeps_a_friend_and_a_city_of_one_name_apart() {
        // Each one's facet, in either order: a row with none is left out of the
        // answer, and the one that's left keeps its own type.
        for (friend, city) in [
            (Some("work"), Some("work")),
            (None, Some("work")),
            (Some("work"), None),
        ] {
            for city_first in [false, true] {
                let mut entities = vec![
                    serde_json::json!({"name": "Austin", "type": "Person", "facet": friend,
                        "level": "high", "context": "had lunch"}),
                    serde_json::json!({"name": "Austin", "type": "Place", "facet": city,
                        "level": "high", "context": "came up"}),
                ];
                if city_first {
                    entities.reverse();
                }
                let (root, segment) = moment(Value::Array(entities));
                let sense = read_sense(&segment).unwrap();
                let output =
                    build_inline_detection_output(&segment_facets(&sense), &candidate_rows(&sense))
                        .unwrap();
                let mut rows = rows_after(root.path(), &segment, &output);
                rows.sort();
                let mut expected = Vec::new();
                if friend.is_some() {
                    expected.push(of("Person", "Austin", "had lunch"));
                }
                if city.is_some() {
                    expected.push(of("Place", "Austin", "came up"));
                }
                assert_eq!(rows, expected, "{friend:?} {city:?} {city_first}");
            }
        }
    }

    #[test]
    fn the_models_answer_can_name_the_city_and_not_the_friend() {
        for city_first in [false, true] {
            let mut entities = vec![
                serde_json::json!({"name": "Austin", "type": "Person"}),
                serde_json::json!({"name": "Austin", "type": "Place"}),
            ];
            if city_first {
                entities.reverse();
            }
            // The packet has a heading for each, and no two the same.
            let (root, segment) = moment(Value::Array(entities.clone()));
            let sense = read_sense(&segment).unwrap();
            let packet = build_packet(
                root.path(),
                "20260101",
                &segment_facets(&sense),
                &candidate_rows(&sense),
            );
            let mut headings: Vec<_> = packet
                .lines()
                .filter_map(|line| line.strip_prefix("### "))
                .filter(|heading| *heading != "work")
                .collect();
            headings.sort_unstable();
            assert_eq!(headings.len(), 2);
            let (friend, city) = (headings[0], headings[1]);
            assert_eq!(friend, "Austin");
            assert_ne!(friend, city);

            let person = of("Person", "Austin", "x");
            let place = of("Place", "Austin", "x");
            for (named, expected) in [
                (vec![city], vec![place.clone()]),
                (vec![friend], vec![person.clone()]),
                (vec![city, friend], vec![person.clone(), place.clone()]),
                // The heading's ending left out both times.
                (vec![friend, friend], vec![person.clone(), place.clone()]),
            ] {
                let (root, segment) = moment(Value::Array(entities.clone()));
                let detections: Vec<_> = named
                    .iter()
                    .map(|name| {
                        serde_json::json!({"name": name, "facet": "work", "description": "x"})
                    })
                    .collect();
                let output = serde_json::json!({ "detections": detections }).to_string();
                let mut rows = rows_after(root.path(), &segment, &output);
                rows.sort();
                assert_eq!(rows, expected, "{named:?}");
            }
        }
        // With no friend of its name the city's heading is only its name.
        let alone = [serde_json::json!({"name": "Austin", "type": "Place"})
            .as_object()
            .unwrap()
            .clone()];
        let root = tempfile::tempdir().unwrap();
        assert!(build_packet(root.path(), "20260101", &[], &alone).contains("### Austin\n"));
    }

    #[test]
    fn only_a_places_moment_says_it_is_one() {
        let candidates = ["Place", "Company", "Person", "Project", "Tool"].map(|kind| {
            serde_json::json!({"name": format!("The {kind}"), "type": kind, "context": "came up"})
                .as_object()
                .unwrap()
                .clone()
        });
        let root = tempfile::tempdir().unwrap();
        let packet = build_packet(root.path(), "20260101", &[], &candidates);
        let told_more: Vec<_> = packet
            .split("### ")
            .skip(1)
            .filter(|part| !part.lines().any(|line| line.ends_with(": came up")))
            .map(|part| part.lines().next().unwrap())
            .collect();
        assert_eq!(told_more, ["The Place"], "{packet}");
        assert_eq!(packet.matches("came up").count(), candidates.len());
    }

    #[test]
    fn a_dropped_mark_is_kept_on_the_day_and_offered_for_review_across_facets() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "jose",
            &serde_json::json!({"id":"jose","name":"José","type":"Person"}),
            None,
        )
        .unwrap();
        let segment = root.join("chronicle/20260101/default/090000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(
            segment.join("talents/sense.json"),
            r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Jose","type":"Person"}]}"#,
        )
        .unwrap();
        // An older saved person can omit the type, while a day uses lowercase.
        fs::write(
            root.join("entities/jose/entity.json"),
            r#"{"id":"jose","name":"José"}"#,
        )
        .unwrap();
        let saved = solstone_core_entity::load_all_journal_entities(root).unwrap();
        assert_eq!(
            solstone_core_entity::LiveTypes::of(&saved).row_entity_id(
                Some("jose"),
                "Jose",
                Some("person")
            ),
            None
        );
        let output =
            r#"{"detections":[{"name":"Jose","facet":"work","description":"On the call"}]}"#;
        let (counts, error) = apply_detections(
            root,
            output,
            "20260101",
            &segment,
            &solstone_core_generate::Cancellation::never(),
        );
        assert_eq!(error, None);
        assert_eq!(counts.wrote, 1);
        let rows = solstone_core_facets::read_detected_entities(root, "work", "20260101").unwrap();
        assert_eq!(rows[0]["name"], "Jose");
        let facets = [Map::from_iter([(
            "facet".to_owned(),
            Value::String("work".to_owned()),
        )])];
        let summary =
            |name| daily_summary_lines(root, "20260101", name, Some("Person"), &facets).join(" ");
        assert!(summary("Jose").contains("On the call"));
        assert!(!summary("José").contains("On the call"));
        let questions = solstone_core_entity::read_ambiguities(
            root,
            solstone_core_entity::MalformedPolicy::Raise,
        )
        .unwrap();
        assert_eq!(questions.len(), 1);
        assert_eq!(questions[0]["scope"]["kind"], "journal");
        assert_eq!(questions[0]["original_query"], "Jose");
        assert_eq!(questions[0]["ranked_candidates"][0]["id"], "jose");
        assert!(questions[0]["review"]["suppression"].is_null());
        let id = questions[0]["ambiguity_id"].as_str().unwrap();
        solstone_core_entity::dismiss_ambiguity(root, id).unwrap();
        solstone_core_facets::save_facet_entity_link(root, "work", "jose", "jose", &Map::new())
            .unwrap();
        let later = root.join("chronicle/20260102/default/090000_300");
        fs::create_dir_all(later.join("talents")).unwrap();
        fs::copy(
            segment.join("talents/sense.json"),
            later.join("talents/sense.json"),
        )
        .unwrap();
        let (_, error) = apply_detections(
            root,
            output,
            "20260102",
            &later,
            &solstone_core_generate::Cancellation::never(),
        );
        assert_eq!(error, None);
        let after = solstone_core_entity::read_ambiguities(
            root,
            solstone_core_entity::MalformedPolicy::Raise,
        )
        .unwrap();
        assert_eq!(after.len(), 1);
        assert_eq!(after[0]["status"], "dismissed");
    }

    #[test]
    fn a_removed_detection_or_failed_roster_creates_no_question() {
        for removed in [true, false] {
            let root = tempfile::tempdir().unwrap();
            let root = root.path();
            solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
            let segment = root.join("chronicle/20260101/default/090000_300");
            fs::create_dir_all(segment.join("talents")).unwrap();
            fs::write(
                segment.join("talents/sense.json"),
                r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Jose","type":"Person"}]}"#,
            )
            .unwrap();
            if removed {
                solstone_core_entity::save_entity_identity(
                    root,
                    "jose",
                    &serde_json::json!({"id":"jose","name":"José","type":"Person"}),
                    None,
                )
                .unwrap();
                fs::write(segment.join("tombstone.json"), "{}").unwrap();
            }
            // An invalid path fails the roster read on every platform.
            let invalid = root.join("bad\0journal");
            let journal = if removed {
                root
            } else {
                assert!(solstone_core_entity::load_all_journal_entities(&invalid).is_err());
                &invalid
            };
            let (counts, error) = apply_detections(
                journal,
                r#"{"detections":[{"name":"Jose","facet":"work","description":"On the call"}]}"#,
                "20260101",
                &segment,
                &solstone_core_generate::Cancellation::never(),
            );
            assert_eq!(error.is_some(), !removed);
            assert_eq!(counts.wrote, 0);
            assert!(
                solstone_core_facets::read_detected_entities(root, "work", "20260101")
                    .unwrap()
                    .is_empty()
            );
            assert!(!root.join("entities/ambiguities.jsonl").exists());
        }
    }

    #[test]
    fn a_person_is_never_given_the_notes_of_one_who_shares_their_slug() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::upsert_detection_segment(
            root.path(),
            "work",
            "20260101",
            "090000_300",
            &[solstone_core_facets::DetectedEntityInput {
                entity_type: "Person".to_owned(),
                name: "张三".to_owned(),
                description: "on the call".to_owned(),
            }],
        )
        .unwrap();
        let facets = [Map::from_iter([(
            "facet".to_owned(),
            Value::String("work".to_owned()),
        )])];
        let found = |name| {
            daily_summary_lines(root.path(), "20260101", name, Some("Person"), &facets)
                .iter()
                .any(|line| line.contains("on the call"))
        };
        assert!(found("张三") && found("张 三"));
        assert!(!found("章三") && !found("Zhang San"));
    }

    #[test]
    fn a_name_reads_its_own_row_and_type_where_two_share_a_slug() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let segment = root.path().join("chronicle/20260101/default/090000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(
            segment.join("talents/sense.json"),
            r#"{"facets":[{"facet":"work"}],"entities":[{"name":"张三","type":"Person"},{"name":"章三","type":"Company"}]}"#,
        )
        .unwrap();
        let output = r#"{"detections":[
            {"name":"张三","facet":"work","description":"the person"},
            {"name":"章三","facet":"work","description":"the company"}]}"#;
        let (counts, error) = apply_detections(
            root.path(),
            output,
            "20260101",
            &segment,
            &solstone_core_generate::Cancellation::never(),
        );
        assert_eq!(error, None);
        assert_eq!(counts.wrote, 2);
        let rows =
            solstone_core_facets::read_detected_entities(root.path(), "work", "20260101").unwrap();
        let row = |name: &str| rows.iter().find(|row| row["name"] == name).unwrap();
        assert_eq!(row("张三")["type"], "Person");
        assert_eq!(row("章三")["type"], "Company");
        let facets = [Map::from_iter([(
            "facet".to_owned(),
            Value::String("work".to_owned()),
        )])];
        assert_eq!(
            daily_summary_lines(root.path(), "20260101", "章三", Some("Company"), &facets),
            ["Summary so far today in work: the company"]
        );
        // A spelling with no row of its own still reads the row sharing its slug.
        assert_eq!(
            daily_summary_lines(
                root.path(),
                "20260101",
                "Zhang San",
                Some("Company"),
                &facets
            ),
            ["Summary so far today in work: the company"]
        );
    }

    #[test]
    fn reads_sense_and_selects_reference_rows() {
        // Derived from solstone/apps/entities/talent/detection.py:44-78.
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("segment");
        fs::create_dir_all(path.join("talents")).unwrap();
        fs::write(
            path.join("talents/sense.json"),
            r#"{"facets":[{"facet":"work"},{"facet":""},"bad"],"entities":[{"name":"Ada"},"bad"]}"#,
        )
        .unwrap();
        let sense = read_sense(&path).unwrap();
        assert_eq!(segment_facets(&sense).len(), 1);
        assert_eq!(candidate_rows(&sense).len(), 1);
        assert!(segment_facets(&Value::Object(Map::new())).is_empty());
        assert!(candidate_rows(&Value::Object(Map::new())).is_empty());
        assert!(read_sense(root.path()).is_none());
    }
    #[test]
    fn entity_lookup_lines_keep_reference_fallbacks() {
        // Derived from solstone/apps/entities/talent/detection.py:87-132.
        let root = tempfile::tempdir().unwrap();
        let facets = vec![Map::from_iter([(
            "facet".to_owned(),
            Value::String("work".to_owned()),
        )])];
        assert_eq!(
            known_lines_for_active_facets(root.path(), "Ada", &facets),
            vec!["- No saved notes for the active facets."]
        );
        assert_eq!(
            daily_summary_lines(root.path(), "20260101", "Ada", Some("Person"), &facets),
            vec!["Summary so far today: Nothing saved yet in the active facets."]
        );
    }
    #[test]
    fn packet_has_reference_sections() {
        // Derived from solstone/apps/entities/talent/detection.py:133-186.
        let root = tempfile::tempdir().unwrap();
        let facets = vec![Map::from_iter([
            ("facet".to_owned(), Value::String("work".to_owned())),
            ("activity".to_owned(), Value::String("reviewed".to_owned())),
            ("level".to_owned(), Value::String("high".to_owned())),
        ])];
        let candidates = vec![Map::from_iter([
            ("name".to_owned(), Value::String("Ada".to_owned())),
            ("context".to_owned(), Value::String("planned".to_owned())),
        ])];
        let packet = build_packet(root.path(), "20260101", &facets, &candidates);
        assert!(
            packet.contains(
                "## Facets active in this moment\n\n### work\nFacet: No description saved."
            )
        );
        assert!(packet.contains("## People and things noticed\n\n### Ada\nWhat's known:"));
    }

    #[test]
    fn post_upserts_detected_entities_and_writes_outcome() {
        // Derived from solstone/apps/entities/talent/detection.py:222-310.
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("chronicle/20260101/090000_300");
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::create_dir_all(root.path().join("entities/ada")).unwrap();
        fs::write(
            root.path().join("entities/ada/entity.json"),
            r#"{"id":"ada","name":"Ada","type":"Person"}"#,
        )
        .unwrap();
        fs::write(segment.join("talents/sense.json"), r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Ada","type":"Person"},{"name":"Unmatched","type":"Tool"}]}"#).unwrap();
        apply_result(root.path(), r#"{"detections":[{"name":"Ada","facet":"work","description":"Known person."},{"name":"Unmatched","facet":"work","description":"Known tool."}]}"#, "20260101", "090000_300", None).unwrap();
        let rows =
            solstone_core_facets::read_detected_entities(root.path(), "work", "20260101").unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|row| row["id"] == "ada"));
        assert!(segment.join("talents/detection_outcome.json").is_file());
    }

    #[test]
    fn post_uses_slug_identity_and_records_dropped_rows() {
        // Derived from solstone/apps/entities/talent/detection.py:235-306.
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("chronicle/20260101/090000_300/talents");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("sense.json"),
            r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Müller & Co.","type":"Company"}]}"#,
        )
        .unwrap();
        apply_result(
            root.path(),
            r#"{"detections":[{"name":"Müller & Co.","facet":"work","description":"Reviewed terms."},{"name":"","facet":"work","description":"Invalid."},"invalid"]}"#,
            "20260101",
            "090000_300",
            None,
        )
        .unwrap();
        let rows =
            solstone_core_facets::read_detected_entities(root.path(), "work", "20260101").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["name"], "Müller & Co.");
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(segment.join("detection_outcome.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(outcome["wrote"], 1);
        assert_eq!(outcome["dropped"], 2);
        assert_eq!(outcome["dropped_by"], serde_json::json!({"malformed": 2}));
        assert_eq!(outcome["errored"], 0);
    }

    #[test]
    fn a_detection_dropped_for_what_sense_did_not_say_records_why() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("chronicle/20260101/090000_300/talents");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("sense.json"),
            r#"{"facets":[{"facet":"qa"}],"entities":[{"name":"Mara Quill","type":"Person"}]}"#,
        )
        .unwrap();
        apply_result(
            root.path(),
            r#"{"detections":[{"name":"Mara Quill","facet":"work","description":"Wrong facet."},{"name":"Tobin","facet":"qa","description":"Not in sense."},{"name":"Mara Quill","facet":"qa","description":"Kept."}]}"#,
            "20260101",
            "090000_300",
            None,
        )
        .unwrap();
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(segment.join("detection_outcome.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(outcome["wrote"], 1);
        assert_eq!(outcome["dropped"], 2);
        assert_eq!(
            outcome["dropped_by"],
            serde_json::json!({"facet_not_in_sense": 1, "name_not_in_sense": 1})
        );
    }

    #[test]
    fn reconcile_errors_write_an_outcome_and_fail_the_stage() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("chronicle/20260101/090000_300/talents");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("sense.json"),
            r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Ada","type":"Person"}]}"#,
        )
        .unwrap();
        fs::create_dir_all(root.path().join("facets/work/entities/20260101.jsonl")).unwrap();
        let err = apply_result(
            root.path(),
            r#"{"detections":[{"name":"Ada","facet":"work","description":"Discussed plans."}]}"#,
            "20260101",
            "090000_300",
            None,
        )
        .expect_err("detection upsert write errors must fail the stage");
        assert!(!err.is_empty());
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(segment.join("detection_outcome.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(outcome["errored"], 1);
        assert!(
            outcome["error"]
                .as_str()
                .is_some_and(|error| !error.is_empty())
        );
    }

    #[test]
    fn gate_reports_each_reference_skip_path() {
        // Derived from solstone/apps/entities/talent/detection.py:189-214.
        let root = tempfile::tempdir().unwrap();
        let context = ExecutionContext {
            journal: root.path().to_owned(),
        };
        let prepared = |config| PreparedTalent::new("entities:detection".to_owned(), config);
        assert!(
            matches!(gate(&prepared(Map::new()), &context).unwrap(), GateDecision::Skip(reason) if reason == "no_sense")
        );
        let segment = root.path().join("chronicle/20260101/090000_300/talents");
        fs::create_dir_all(&segment).unwrap();
        let config = Map::from_iter([
            ("day".to_owned(), Value::String("20260101".to_owned())),
            ("segment".to_owned(), Value::String("090000_300".to_owned())),
        ]);
        fs::write(segment.join("sense.json"), r#"{"facets":[],"entities":[]}"#).unwrap();
        assert!(
            matches!(gate(&prepared(config.clone()), &context).unwrap(), GateDecision::Skip(reason) if reason == "no_facets")
        );
        fs::write(
            segment.join("sense.json"),
            r#"{"facets":[{"facet":"work"}],"entities":[]}"#,
        )
        .unwrap();
        assert!(
            matches!(gate(&prepared(config), &context).unwrap(), GateDecision::Skip(reason) if reason == "no_candidates")
        );
    }

    #[test]
    fn transaction_detects_only_the_current_grounded_merchant() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        let path = journal.join("chronicle/20260101/lunchmoney.123/120000_300");
        fs::create_dir_all(path.join("talents")).unwrap();
        fs::write(
            path.join("transaction_rows.jsonl"),
            r#"{"payee":"FOX"}
{"payee":"Maya Reed"}"#,
        )
        .unwrap();
        fs::write(path.join("transaction_summary.md"), "Fox, Maya Reed").unwrap();
        let sense = serde_json::json!({"facets":[{"facet":"work"}],"entities":[
            {"type":"Company","name":"Fox","role":"mentioned","level":"medium","facet":"work","context":"Listed as a transaction payee."},
            {"type":"Person","name":"Maya Reed","role":"mentioned","level":"medium","facet":"work","context":"Listed as a transaction payee."}
        ]});
        fs::write(path.join("talents/sense.json"), sense.to_string()).unwrap();
        let inline =
            build_inline_detection_output(&segment_facets(&sense), &candidate_rows(&sense))
                .unwrap();
        let apply = || {
            apply_result(
                journal,
                &inline,
                "20260101",
                "120000_300",
                Some("lunchmoney.123"),
            )
        };
        apply().unwrap();
        let outcome: Value =
            serde_json::from_slice(&fs::read(path.join("talents/detection_outcome.json")).unwrap())
                .unwrap();
        assert_eq!(outcome["wrote"], 2);
        let rows =
            solstone_core_facets::read_detected_entities(journal, "work", "20260101").unwrap();
        for (name, kind) in [("Fox", "Company"), ("Maya Reed", "Person")] {
            assert!(rows.iter().any(|r| r["name"] == name && r["type"] == kind));
        }
        fs::remove_file(path.join("transaction_summary.md")).unwrap();
        assert!(apply().is_err());
    }

    /// The owner is Jordan Rivera.
    fn save_owner(root: &std::path::Path) {
        save_person(
            root,
            "jordan",
            serde_json::json!({"name": "Jordan Rivera", "is_principal": true}),
        );
    }

    fn save_person(root: &std::path::Path, id: &str, extra: Value) {
        let mut identity = serde_json::json!({"id": id, "type": "Person"});
        identity
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let dir = root.join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("entity.json"), identity.to_string()).unwrap();
    }

    fn built(
        root: &std::path::Path,
        stream: Option<&str>,
        segment: &str,
    ) -> Result<DetectionState, RuntimeOutcome> {
        let mut config = Map::from_iter([
            ("day".to_owned(), Value::String("20260101".to_owned())),
            ("segment".to_owned(), Value::String(segment.to_owned())),
        ]);
        if let Some(stream) = stream {
            config.insert("stream".to_owned(), Value::String(stream.to_owned()));
        }
        let context = ExecutionContext {
            journal: root.to_path_buf(),
        };
        let mut prepared = PreparedTalent::new("entities:detection".to_owned(), config);
        build(&mut prepared, &context).map(|state| match state {
            PrePostState::EntityDetection(state) => state,
            _ => panic!("detection state"),
        })
    }

    /// The owner sent themselves money, so their own name is one of the payees, or the
    /// only one. The rest of the bucket is still filed, with no model asked.
    #[test]
    fn a_transaction_to_the_owner_does_not_hold_the_rest_of_the_bucket() {
        let owner = serde_json::json!({"type":"Person","name":"Jordan Rivera","role":"mentioned",
            "level":"medium","facet":"work","context":"Listed as a transaction payee."});
        let shop = serde_json::json!({"type":"Company","name":"Fox","role":"mentioned",
            "level":"medium","facet":"work","context":"Listed as a transaction payee."});
        for (entities, wrote) in [(vec![owner.clone(), shop], 1), (vec![owner], 0)] {
            let root = tempfile::tempdir().unwrap();
            let journal = root.path();
            solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
            save_owner(journal);
            let path = journal
                .join("chronicle")
                .join("20260101")
                .join("lunchmoney.123")
                .join("120000_300");
            fs::create_dir_all(path.join("talents")).unwrap();
            fs::write(path.join("transaction_rows.jsonl"), "{}").unwrap();
            fs::write(path.join("transaction_summary.md"), "Fox").unwrap();
            fs::write(
                path.join("talents/sense.json"),
                serde_json::json!({"facets":[{"facet":"work"}],"entities":entities}).to_string(),
            )
            .unwrap();
            let output = built(journal, Some("lunchmoney.123"), "120000_300")
                .unwrap()
                .inline_output
                .expect("no model is asked");
            apply_result(
                journal,
                &output,
                "20260101",
                "120000_300",
                Some("lunchmoney.123"),
            )
            .unwrap();
            let rows =
                solstone_core_facets::read_detected_entities(journal, "work", "20260101").unwrap();
            assert_eq!(rows.len(), wrote, "{rows:?}");
            assert!(rows.iter().all(|row| row["name"] == "Fox"));
        }
    }

    /// "Jordan Winterborne" is close to the owner's name. While a saved person could be who
    /// is meant, the model is asked about them. When nobody could, there is nobody to ask
    /// about.
    #[test]
    fn a_name_that_only_sounds_like_the_owner_is_asked_about_when_it_may_be_someone_saved() {
        let named = |name: &str| serde_json::json!([{"name": name, "type": "Person", "level": "high", "facet": null}]);
        for (saved, asked) in [(true, true), (false, false)] {
            let (root, _) = moment(named("Jordan Winterborne"));
            let owner = serde_json::json!({"name": "Jordan Winterbourne", "is_principal": true});
            save_person(root.path(), "jordan", owner);
            if saved {
                let name = serde_json::json!({"name": "Jordán Winterborne"});
                save_person(root.path(), "other", name);
            }
            let state = built(root.path(), Some("default"), "090000_300").unwrap();
            assert_eq!(state.inline_output.is_none(), asked, "{state:?}");
            assert_eq!(
                state.packet.contains("### Jordan Winterborne"),
                asked,
                "{state:?}"
            );
            if !asked {
                assert_eq!(state.inline_output.as_deref(), Some(r#"{"detections":[]}"#));
            }
        }
    }

    /// When the saved people can't be read, the owner can't be told from anyone else.
    #[cfg(unix)]
    #[test]
    fn nobody_is_asked_about_while_the_saved_people_cant_be_read() {
        let (root, _) = moment(serde_json::json!([
            {"name": "Jordan Rivera", "type": "Person", "level": "high", "facet": null}
        ]));
        let _ = fs::remove_dir_all(root.path().join("entities"));
        // A link out of the journal is never followed.
        let outside = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("entities")).unwrap();
        assert!(matches!(
            built(root.path(), Some("default"), "090000_300"),
            Err(RuntimeOutcome::StageFailed(_))
        ));
    }

    #[test]
    fn inline_sense_detection_projects_involved_entities_and_falls_back_on_all_null_high_med() {
        let facets = vec![Map::from_iter([(
            "facet".to_owned(),
            Value::String("work".to_owned()),
        )])];
        // Case 1: active inline facet + passive null scenery -> projects at 0 LLM calls.
        let candidates = vec![
            serde_json::json!({
                "name": "Samira Patel",
                "type": "Person",
                "role": "mentioned",
                "context": "Replied about Q3 storage roadmap.",
                "level": "high",
                "facet": "work"
            })
            .as_object()
            .unwrap()
            .clone(),
            serde_json::json!({
                "name": "Substack",
                "type": "Company",
                "role": "mentioned",
                "context": "Newsletter footer.",
                "level": "low",
                "facet": null
            })
            .as_object()
            .unwrap()
            .clone(),
        ];
        let inline = build_inline_detection_output(&facets, &candidates).expect("inline output");
        let parsed: Value = serde_json::from_str(&inline).unwrap();
        assert_eq!(parsed["detections"].as_array().unwrap().len(), 1);
        assert_eq!(parsed["detections"][0]["name"], "Samira Patel");
        assert_eq!(parsed["detections"][0]["facet"], "work");

        // Case 2: all inline facets null despite high-level candidate -> fallback None (runs LLM).
        let fallback_candidates = vec![
            serde_json::json!({
                "name": "Samira Patel",
                "type": "Person",
                "role": "mentioned",
                "context": "Replied about Q3 storage roadmap.",
                "level": "high",
                "facet": null
            })
            .as_object()
            .unwrap()
            .clone(),
        ];
        assert!(build_inline_detection_output(&facets, &fallback_candidates).is_none());

        // Case 3: all inline facets null and only low-level scenery -> empty detections at 0 LLM calls.
        let low_only = vec![
            serde_json::json!({
                "name": "Substack",
                "type": "Company",
                "role": "mentioned",
                "context": "Newsletter footer.",
                "level": "low",
                "facet": null
            })
            .as_object()
            .unwrap()
            .clone(),
        ];
        let empty_inline = build_inline_detection_output(&facets, &low_only).expect("low inline");
        let empty_parsed: Value = serde_json::from_str(&empty_inline).unwrap();
        assert!(empty_parsed["detections"].as_array().unwrap().is_empty());

        // Case 4: high-level candidate with an unmatched facet still falls back to the LLM.
        let unmatched_high = vec![
            serde_json::json!({
                "name": "Samira Patel",
                "type": "Person",
                "role": "mentioned",
                "context": "Replied about Q3 storage roadmap.",
                "level": "high",
                "facet": "personal"
            })
            .as_object()
            .unwrap()
            .clone(),
        ];
        assert!(build_inline_detection_output(&facets, &unmatched_high).is_none());

        // Case 5: unmatched-facet rows alongside a valid match (or low-only) reach
        // `apply_detections` so `detection_outcome.json` records `facet_not_in_sense`.
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("chronicle/20260101/090000_300/talents");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("sense.json"),
            r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Samira Patel","type":"Person","level":"high","facet":"work"},{"name":"Side Note","type":"Project","level":"low","facet":"personal"}]}"#,
        )
        .unwrap();
        let mixed = vec![
            serde_json::json!({
                "name": "Samira Patel",
                "type": "Person",
                "context": "Replied about Q3 storage roadmap.",
                "level": "high",
                "facet": "work"
            })
            .as_object()
            .unwrap()
            .clone(),
            serde_json::json!({
                "name": "Side Note",
                "type": "Project",
                "context": "Mentioned briefly.",
                "level": "low",
                "facet": "personal"
            })
            .as_object()
            .unwrap()
            .clone(),
        ];
        let inline_mixed =
            build_inline_detection_output(&facets, &mixed).expect("mixed inline output");
        apply_result(root.path(), &inline_mixed, "20260101", "090000_300", None).unwrap();
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(segment.join("detection_outcome.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(outcome["wrote"], 1);
        assert_eq!(outcome["dropped"], 1);
        assert_eq!(
            outcome["dropped_by"],
            serde_json::json!({"facet_not_in_sense": 1})
        );
    }

    #[test]
    fn owner_person_self_entries_are_excluded_from_detection_unless_contact_collides() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"name":"Will Sterling"}}"#,
        )
        .unwrap();
        let segment = root.path().join("chronicle/20260101/090000_300/talents");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("sense.json"),
            r#"{"facets":[{"facet":"work"}],"entities":[{"name":"Will","type":"Person"},{"name":"Willy","type":"Person"},{"name":"Will Sterling","type":"Person"},{"name":"Priya Patel","type":"Person"}]}"#,
        )
        .unwrap();
        apply_result(
            root.path(),
            r#"{"detections":[{"name":"Will","facet":"work","description":"Owner"},{"name":"Willy","facet":"work","description":"Misheard owner"},{"name":"Will Sterling","facet":"work","description":"Full owner"},{"name":"Priya Patel","facet":"work","description":"Colleague"}]}"#,
            "20260101",
            "090000_300",
            None,
        )
        .unwrap();
        let rows =
            solstone_core_facets::read_detected_entities(root.path(), "work", "20260101").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["name"], "Priya Patel");
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(segment.join("detection_outcome.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(outcome["wrote"], 1);
        assert_eq!(outcome["dropped"], 3);
        assert_eq!(outcome["dropped_by"], serde_json::json!({"owner": 3}));
    }

    #[test]
    fn detection_build_packet_and_apply_bound_entity_scans_while_filtering_owner() {
        use solstone_core_entity::test_instrumentation as counters;

        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(journal, "personal", "Personal", "", "", "", None)
            .unwrap();
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Will Sterling"}}"#,
        )
        .unwrap();
        solstone_core_entity::save_entity_identity(
            journal,
            "owner",
            &serde_json::json!({"id": "owner", "name": "Will Sterling", "type": "Person", "is_principal": true}),
            None,
        )
        .unwrap();
        for (id, name, desc) in [
            ("ada", "Ada Lovelace", "Architecture partner."),
            ("grace", "Grace Hopper", "Compiler reviewer."),
        ] {
            solstone_core_entity::save_entity_identity(
                journal,
                id,
                &serde_json::json!({"id": id, "name": name, "type": "Person"}),
                None,
            )
            .unwrap();
            for facet in ["work", "personal"] {
                solstone_core_facets::save_facet_entity_link(
                    journal,
                    facet,
                    id,
                    id,
                    serde_json::json!({
                        "description": format!("{facet}: {desc}"),
                    })
                    .as_object()
                    .unwrap(),
                )
                .unwrap();
            }
        }
        for i in 0..12 {
            let id = format!("extra_{i:02}");
            solstone_core_entity::save_entity_identity(
                journal,
                &id,
                &serde_json::json!({"id": id, "name": format!("Extra {i}"), "type": "Organization"}),
                None,
            )
            .unwrap();
        }
        let total_entities = 15;

        let make_prepared = |seg_key: &str| {
            PreparedTalent::new(
                "entities:detection".to_owned(),
                Map::from_iter([
                    ("day".to_owned(), Value::String("20260101".to_owned())),
                    ("segment".to_owned(), Value::String(seg_key.to_owned())),
                ]),
            )
        };
        let context = ExecutionContext {
            journal: journal.to_path_buf(),
        };

        // 1. Inline non-Person segment -> 0 entity scans.
        let seg_inline = journal.join("chronicle/20260101/090000_300/talents");
        fs::create_dir_all(&seg_inline).unwrap();
        fs::write(
            seg_inline.join("sense.json"),
            r#"{"facets":[{"facet":"work","activity":"coding","level":"high"}],"entities":[{"name":"Acme","type":"Organization","level":"high","facet":"work","context":"Reviewed docs."}]}"#,
        )
        .unwrap();
        counters::reset_test_counters();
        let state = build(&mut make_prepared("090000_300"), &context).unwrap();
        assert_eq!(counters::entities_dir_listing_count(), 0);
        assert_eq!(counters::identity_read_count(), 0);
        assert!(matches!(
            state,
            PrePostState::EntityDetection(DetectionState {
                inline_output: Some(_),
                ..
            })
        ));

        // 2. Non-inline non-Person segment -> 1 entity scan (for build_packet), not 2.
        let seg_non_inline = journal.join("chronicle/20260101/090500_300/talents");
        fs::create_dir_all(&seg_non_inline).unwrap();
        fs::write(
            seg_non_inline.join("sense.json"),
            r#"{"facets":[{"facet":"work","activity":"coding","level":"high"},{"facet":"personal","activity":"reading","level":"medium"}],"entities":[{"name":"Acme","type":"Organization","level":"high","facet":null,"context":"Mentioned."}]}"#,
        )
        .unwrap();
        counters::reset_test_counters();
        let state = build(&mut make_prepared("090500_300"), &context).unwrap();
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert!(counters::identity_read_count() <= total_entities);
        assert!(matches!(
            state,
            PrePostState::EntityDetection(DetectionState {
                inline_output: None,
                ..
            })
        ));

        // 3. Non-inline Person segment (including owner + sound-alike) -> 1 shared scan, owner excluded.
        let seg_person = journal.join("chronicle/20260101/091000_300/talents");
        fs::create_dir_all(&seg_person).unwrap();
        fs::write(
            seg_person.join("sense.json"),
            r#"{"facets":[{"facet":"work","activity":"meeting","level":"high"},{"facet":"personal","activity":"chat","level":"medium"}],"entities":[{"name":"Will","type":"Person","level":"high","facet":null},{"name":"Willy","type":"Person","level":"high","facet":null},{"name":"Ada Lovelace","type":"Person","level":"high","facet":null}]}"#,
        )
        .unwrap();
        counters::reset_test_counters();
        let state = build(&mut make_prepared("091000_300"), &context).unwrap();
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert!(counters::identity_read_count() <= total_entities);
        let PrePostState::EntityDetection(DetectionState {
            packet,
            inline_output: None,
        }) = state
        else {
            panic!("expected non-inline detection state");
        };
        assert!(packet.contains("### Ada Lovelace"));
        assert!(packet.contains("- In work: work: Architecture partner."));
        assert!(!packet.contains("### Will"));
        assert!(!packet.contains("### Willy"));

        // 4. `build_packet` with 5 candidates across 2 facets -> 1 listing total; whitespace-only -> 0.
        let facets: Vec<Map<String, Value>> = vec![
            serde_json::json!({"facet": "work", "activity": "meeting", "level": "high"})
                .as_object()
                .unwrap()
                .clone(),
            serde_json::json!({"facet": "personal", "activity": "chat", "level": "medium"})
                .as_object()
                .unwrap()
                .clone(),
        ];
        let five_candidates: Vec<Map<String, Value>> = [
            "Ada Lovelace",
            "Grace Hopper",
            "Unknown One",
            "Unknown Two",
            "Unknown Three",
        ]
        .into_iter()
        .map(|name| {
            serde_json::json!({"name": name, "context": "Came up.", "level": "high"})
                .as_object()
                .unwrap()
                .clone()
        })
        .collect();
        counters::reset_test_counters();
        let multi_packet = build_packet(journal, "20260101", &facets, &five_candidates);
        assert_eq!(counters::entities_dir_listing_count(), 1);
        assert!(counters::identity_read_count() <= total_entities);
        assert!(multi_packet.contains("- In work: work: Architecture partner."));
        assert!(multi_packet.contains("- In personal: personal: Compiler reviewer."));

        let blank_candidates = vec![
            serde_json::json!({"name": "   ", "context": ""})
                .as_object()
                .unwrap()
                .clone(),
        ];
        counters::reset_test_counters();
        let _ = build_packet(journal, "20260101", &facets, &blank_candidates);
        assert_eq!(counters::entities_dir_listing_count(), 0);
        assert_eq!(counters::identity_read_count(), 0);

        // 5. `apply_detections` skips owner scan on non-Person detections and filters owner on Person.
        counters::reset_test_counters();
        apply_result(
            journal,
            r#"{"detections":[{"name":"Acme","facet":"work","description":"Org note"}]}"#,
            "20260101",
            "090000_300",
            None,
        )
        .unwrap();
        assert_eq!(counters::entities_dir_listing_count(), 0);
        assert_eq!(counters::identity_read_count(), 0);

        counters::reset_test_counters();
        apply_result(
            journal,
            r#"{"detections":[{"name":"Will","facet":"work","description":"Owner"},{"name":"Ada Lovelace","facet":"work","description":"Partner"}]}"#,
            "20260101",
            "091000_300",
            None,
        )
        .unwrap();
        assert_eq!(counters::entities_dir_listing_count(), 1);
        let outcome: Value = serde_json::from_str(
            &fs::read_to_string(seg_person.join("detection_outcome.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(outcome["wrote"], 1);
        assert_eq!(outcome["dropped_by"], serde_json::json!({"owner": 1}));
    }

    #[test]
    fn detection_drops_me_myself_i_under_owner_while_keeping_non_owner_people() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::create_facet(journal, "personal", "Personal", "", "", "", None)
            .unwrap();
        let seg = journal.join("chronicle/20260102/090000_300/talents");
        fs::create_dir_all(&seg).unwrap();
        fs::write(
            seg.join("sense.json"),
            r#"{"facets":[{"facet":"work","activity":"chat","level":"high"},{"facet":"personal","activity":"chat","level":"medium"}],"entities":[{"name":"Me","type":"Person","level":"high","facet":null},{"name":"Myself","type":"Person","level":"high","facet":null},{"name":"I","type":"Person","level":"high","facet":null},{"name":"May","type":"Person","level":"high","facet":null},{"name":"Don","type":"Person","level":"high","facet":null}]}"#,
        )
        .unwrap();
        let mut prepared = PreparedTalent::new(
            "entity_detection".into(),
            serde_json::json!({"day": "20260102", "segment": "090000_300"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let context = ExecutionContext {
            journal: journal.to_path_buf(),
        };
        let state = build(&mut prepared, &context).unwrap();
        let PrePostState::EntityDetection(DetectionState {
            packet,
            inline_output: None,
        }) = state
        else {
            panic!("expected non-inline detection state");
        };
        assert!(packet.contains("### May"), "{packet}");
        assert!(packet.contains("### Don"), "{packet}");
        assert!(!packet.contains("### Me"), "{packet}");
        assert!(!packet.contains("### Myself"), "{packet}");
        assert!(!packet.contains("### I\n"), "{packet}");

        apply_result(
            journal,
            r#"{"detections":[{"name":"Me","facet":"work","description":"Self"},{"name":"Myself","facet":"work","description":"Self"},{"name":"I","facet":"work","description":"Self"},{"name":"May","facet":"work","description":"Colleague"},{"name":"Don","facet":"work","description":"Neighbor"}]}"#,
            "20260102",
            "090000_300",
            None,
        )
        .unwrap();
        let outcome: Value =
            serde_json::from_str(&fs::read_to_string(seg.join("detection_outcome.json")).unwrap())
                .unwrap();
        assert_eq!(outcome["wrote"], 2);
        assert_eq!(outcome["dropped_by"], serde_json::json!({"owner": 3}));
    }

    #[test]
    fn detection_packet_does_not_leak_person_polite_notes_into_non_person_candidate() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        solstone_core_facets::create_facet(journal, "work", "Work", "", "", "", None).unwrap();
        solstone_core_facets::attach_or_reactivate_entity(
            journal,
            "work",
            "Person",
            "鈴木さん",
            "Design lead on the team",
        )
        .unwrap();
        let facets = vec![
            serde_json::json!({"facet":"work","activity":"meeting","level":"high"})
                .as_object()
                .unwrap()
                .clone(),
        ];
        let company_candidate = vec![
            serde_json::json!({"name":"鈴木","type":"Company","level":"high","context":"Vendor review"})
                .as_object()
                .unwrap()
                .clone(),
        ];
        let person_candidate = vec![
            serde_json::json!({"name":"鈴木","type":"Person","level":"high","context":"Design sync"})
                .as_object()
                .unwrap()
                .clone(),
        ];

        let company_packet = build_packet(journal, "20260102", &facets, &company_candidate);
        assert!(
            !company_packet.contains("Design lead on the team"),
            "Company(鈴木) must not inherit Person(鈴木さん) notes: {company_packet}"
        );

        let person_packet = build_packet(journal, "20260102", &facets, &person_candidate);
        assert!(
            person_packet.contains("Design lead on the team"),
            "Person(鈴木) should receive Person(鈴木さん) notes: {person_packet}"
        );
    }
}
