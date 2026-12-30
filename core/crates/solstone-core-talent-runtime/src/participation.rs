// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Participation post-hook.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use serde_json::{Map, Value, json};
use solstone_core_format::content::{VISUAL_INPUT, VISUAL_ORIGIN, visual_input};
use solstone_core_system_health::find_segment_dir;
use solstone_core_time::Precision;

use crate::contract::{CommitPlan, ParsedOutput, PrePostState};
use crate::writers::WriteIntent;
use crate::{PreparedTalent, StageError, stage_error};

/// Opt in only when thinking first publishes an activity. Enriching a row
/// already on disk never opts it in, even when its inputs still exist.
pub fn mark_visual_input(journal: &std::path::Path, day: &str, record: &mut Map<String, Value>) {
    solstone_core_format::content::strip_visual_origins(record);
    let Some(stream) = record
        .get("stream")
        .and_then(Value::as_str)
        .filter(|s| solstone_core_segment::is_safe_stream_component(s))
    else {
        return;
    };
    let Some(keys) = record.get("segments").and_then(Value::as_array) else {
        return;
    };
    if keys.is_empty()
        || !keys.iter().all(|key| {
            key.as_str()
                .is_some_and(|s| !s.trim().is_empty() && s.trim() == s)
        })
    {
        return;
    }
    let kind = if solstone_core_segment::activity_images::is_real_photo_record(
        journal,
        day,
        record,
        &mut BTreeMap::new(),
    ) {
        "photo"
    } else if keys.iter().filter_map(Value::as_str).all(|key| {
        find_segment_dir(journal, day, key, Some(stream))
            .is_some_and(|dir| dir.join("glow.json").is_file())
    }) {
        "glow"
    } else {
        return;
    };
    let input = json!({"stream":stream,"segments":keys,"kind":kind});
    record.insert(VISUAL_INPUT.into(), input);
    // Historical imports already have their participation at publication.
    if kind == "photo"
        && let Some(Value::Array(entries)) = record.get_mut("participation")
    {
        for entry in entries.iter_mut().filter_map(Value::as_object_mut) {
            mark_photo(entry);
        }
    }
}

fn mark_photo(entry: &mut Map<String, Value>) {
    if entry.get("role").and_then(Value::as_str) == Some("visible") {
        entry.insert(VISUAL_ORIGIN.into(), json!("photo"));
    }
}

/// Matched lines that show a voice was heard in an activity.
const HEARD_LINES: usize = 2;

pub fn parse(
    output: &str,
    _prepared: &PreparedTalent,
    _state: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    Ok(ParsedOutput::Text(output.to_owned()))
}

pub fn commit(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    _state: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Text(output) = parsed else {
        return Err(stage_error(
            "commit",
            "participation",
            prepared,
            "expected text output",
        ));
    };
    let Some(activity) = prepared.config.get("activity").and_then(Value::as_object) else {
        return Ok(CommitPlan::NoOutput);
    };
    let Some(facet) = prepared.config.get("facet").and_then(Value::as_str) else {
        return Ok(CommitPlan::NoOutput);
    };
    let Some(day) = prepared.config.get("day").and_then(Value::as_str) else {
        return Ok(CommitPlan::NoOutput);
    };
    let destination_id = prepared
        .config
        .get("destination_id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| {
            stage_error(
                "commit",
                "participation",
                prepared,
                "activity destination identity is missing",
            )
        })?;
    Ok(CommitPlan::Write(WriteIntent::Participation {
        destination_id: destination_id.to_owned(),
        output,
        facet: facet.to_owned(),
        day: day.to_owned(),
        activity: activity.clone(),
    }))
}

pub fn apply_result(
    journal: &std::path::Path,
    output: &str,
    facet: &str,
    destination_id: &str,
    day: &str,
    activity: &Map<String, Value>,
) -> Result<(), String> {
    apply_result_cancellable(
        journal,
        output,
        facet,
        destination_id,
        day,
        activity,
        &solstone_core_generate::Cancellation::never(),
    )
}

pub(crate) fn apply_result_cancellable(
    journal: &std::path::Path,
    output: &str,
    facet: &str,
    destination_id: &str,
    day: &str,
    activity: &Map<String, Value>,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), String> {
    let _guard = solstone_core_facets::hold_activity_enrichment(journal, facet, destination_id)
        .map_err(|error| error.to_string())?;
    crate::writers::check_cancellation(cancellation)?;
    // Preserve solstone/talent/participation.py:76-105: malformed model output is ignored.
    let Ok(Value::Object(data)) = serde_json::from_str(output.trim()) else {
        return Ok(());
    };
    let Some(record_id) = activity
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
    else {
        return Ok(());
    };
    let Some(entries) = data.get("participation").and_then(Value::as_array) else {
        return Ok(());
    };
    let Some(stored) = solstone_core_facets::get_activity_record(journal, facet, day, record_id)
        .map_err(|error| error.to_string())?
    else {
        return Err("activity no longer exists".to_owned());
    };
    if crate::segments_changed(&stored, activity.get("segments")) {
        // Made from segments the record no longer names: not applied, and
        // nothing failed (see `crate::segments_changed`).
        return Ok(());
    }
    // Read as it stands under the write lock, so a correction made while the
    // talent ran still counts. A recording that played through only part of
    // this activity's time leaves the people of the rest as they were.
    let playback = stored.get("playback") == Some(&Value::Bool(true))
        && solstone_core_facets::stretch::correction_segments(&stored, "playback").is_none();
    let passive_playback = playback || is_passive_media_activity(&stored);
    let journal_entities = solstone_core_entity::load_all_journal_entities(journal)
        .map_err(|error| error.to_string())?;
    let owner = crate::JournalOwner::from_entities(journal, &journal_entities);
    let (people, people_meta): (Vec<_>, Vec<_>) = journal_entities
        .iter()
        .filter(|entity| solstone_core_entity::is_admissible_person(entity))
        .map(|entity| {
            (
                entity.resolution_entity(),
                solstone_core_entity_matching::PoliteCandidateMeta::person(entity.is_principal()),
            )
        })
        .unzip();
    let admitted_people_by_id = admitted_non_owner_people_map(&people, owner.id.as_deref());
    let hidden_ids = solstone_core_entity::hidden_participation_entity_ids(journal);
    let live = solstone_core_entity::LiveTypes::of(&journal_entities);
    let detected_day_people =
        detected_day_person_entities(journal, facet, day, &owner, &live, &hidden_ids)?;
    let mut polite_guards = solstone_core_entity::polite_guards_from_entities(
        &journal_entities,
        owner.forms.iter().map(String::as_str),
    );
    for person in &detected_day_people {
        if !person.name.is_empty() {
            polite_guards.record_blocked_person_forms(
                std::iter::once(person.name.as_str()).chain(person.aka.iter().map(String::as_str)),
            );
        }
    }
    let origin = |field: &str| json!({"lane":"talent.participation","facet":facet,"day":day,"record_id":record_id,"field":field});
    let mut resolved = Vec::new();
    // Names the owner has said who they are: a voice that answers to one of
    // them doesn't say otherwise.
    let mut answered = BTreeSet::new();
    for entry in entries.iter().filter_map(Value::as_object) {
        let mut entry = entry.clone();
        entry.remove(VISUAL_ORIGIN);
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        // Participation lists the people around the owner, never the owner or
        // a misheard form of the owner's own name.
        if owner.actor(name) == crate::NamedActor::Owner
            || (owner.sounds_like(name) && live.possible_people(name).is_empty())
        {
            continue;
        }
        if solstone_core_speaker_resolve::activity_reresolution::speaker_number(name).is_some() {
            entry.insert("entity_id".to_owned(), Value::Null);
            resolved.push(entry);
            continue;
        }
        let person = resolve_participation_person(
            journal,
            &live,
            name,
            &detected_day_people,
            &people,
            &people_meta,
            &polite_guards,
            &admitted_people_by_id,
            &hidden_ids,
            owner.id.as_deref(),
            facet,
            origin("participation.name"),
        )?;
        if person.answered {
            answered.insert(name.to_owned());
        }
        let entity_id = person.entity_id.map_or(Value::Null, Value::String);
        if owner.id.is_some() && entity_id.as_str() == owner.id.as_deref() {
            continue;
        }
        entry.insert("entity_id".to_owned(), entity_id);
        resolved.push(entry);
    }
    // The record's own stream, when it names one: another stream can hold a
    // segment with the same key.
    let stream = activity.get("stream").and_then(Value::as_str);
    let segments = activity
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    let any_meeting = segments
        .iter()
        .any(|segment| meeting_detected(journal, day, segment, stream));
    let has_numbered = resolved.iter().any(|entry| {
        entry
            .get("name")
            .and_then(Value::as_str)
            .and_then(solstone_core_speaker_resolve::activity_reresolution::speaker_number)
            .is_some()
    });
    let numbered = if has_numbered {
        collect_numbered_lines(
            journal,
            day,
            &segments,
            stream,
            crate::transcript::voice_names_from_entities(journal, &owner, &journal_entities),
        )?
    } else {
        NumberedVoices::default()
    };
    // A numbered voice whose every line here the owner answered alike is who
    // they said: the owner, whom Participation never lists, or the one person
    // they named, unless that person is already listed.
    let listed = resolved
        .iter()
        .filter_map(|entry| entry.get("entity_id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    resolved.retain_mut(|entry| {
        let Some(speaker) = entry
            .get("name")
            .and_then(Value::as_str)
            .and_then(solstone_core_speaker_resolve::activity_reresolution::speaker_number)
            .and_then(|number| numbered.sole_answer(number))
        else {
            return true;
        };
        if owner.id.as_deref() == Some(speaker) || listed.contains(speaker) {
            return false;
        }
        if let Some(person) = people
            .iter()
            .find(|person| person.id.as_deref() == Some(speaker))
        {
            entry.insert("name".to_owned(), Value::String(person.name.clone()));
            entry.insert("entity_id".to_owned(), Value::String(speaker.to_owned()));
        }
        true
    });
    if !segments.is_empty() && !any_meeting {
        for entry in &mut resolved {
            if entry.get("role").and_then(Value::as_str) == Some("attendee") {
                entry.insert("role".to_owned(), Value::String("mentioned".to_owned()));
            }
        }
    }
    // A voice is heard on the evidence the talent's transcripts name it by:
    // an acoustic match or the owner's own assignment, never a name inferred
    // from what was said.
    let voices = solstone_core_transcripts::VoiceNames {
        principal: owner.id.clone().unwrap_or_default(),
        owner_voice_confirmed: false,
        people: people
            .iter()
            .filter_map(|person| Some((person.id.clone()?, person.name.clone())))
            .filter(|(id, _)| owner.id.as_ref() != Some(id))
            .collect(),
        owner_name: None,
    };
    let spoken = spoken_in(journal, day, &segments, stream, &voices, &people);
    let roster = meeting_roster(journal, day, &segments, stream, &stored);
    let Spoken {
        attributed,
        heard,
        sentences,
        ..
    } = &spoken;
    for entry in &mut resolved {
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if let Some(number) =
            solstone_core_speaker_resolve::activity_reresolution::speaker_number(&name)
        {
            // The count is across the whole activity anyway. One activity that
            // spans two recordings can put two different voices under one number,
            // because a run restarts after RUN_GAP_S or on another stream.
            // One segment with two separately numbered audio sources can do the
            // same, because run numbers are per audio stem and only the labelled
            // audio source is named.
            if entry.get("role").and_then(Value::as_str) == Some("attendee") {
                let count = numbered
                    .lines
                    .iter()
                    .filter(|line| line.number == number && !line.owner)
                    .count();
                if !any_meeting || count < HEARD_LINES {
                    entry.insert("role".to_owned(), Value::String("mentioned".to_owned()));
                }
            }
            continue;
        }

        if entry.get("role").and_then(Value::as_str) != Some("attendee") {
            continue;
        }
        let source = entry
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        match source.as_str() {
            "voice" | "speaker_label" => {
                // A name the day's text never named resolves to the one heard voice
                // that answers to it: someone only heard is never detected.
                if entry.get("entity_id").is_none_or(Value::is_null)
                    && !answered.contains(name.as_str())
                    && let Some(id) = only_person_answering(heard, &name)
                {
                    entry.insert("entity_id".to_owned(), Value::String(id.to_owned()));
                }
                let entity_id = entry.get("entity_id").and_then(Value::as_str);
                let corroborated = !(entity_id.is_none()
                    && is_known_non_person_name(&journal_entities, &people, &name))
                    && (spoken.corroborates(
                        journal,
                        &people,
                        &people_meta,
                        &polite_guards,
                        facet,
                        day,
                        record_id,
                        &name,
                        entity_id,
                    )? || roster.corroborates(&name, entity_id, &people));
                if !corroborated {
                    entry.insert("role".to_owned(), Value::String("mentioned".to_owned()));
                }
            }
            "transcript" => {
                let entity_id = entry.get("entity_id").and_then(Value::as_str);
                let corroborated = !(entity_id.is_none()
                    && is_known_non_person_name(&journal_entities, &people, &name))
                    && (spoken.corroborates(
                        journal,
                        &people,
                        &people_meta,
                        &polite_guards,
                        facet,
                        day,
                        record_id,
                        &name,
                        entity_id,
                    )? || roster.corroborates(&name, entity_id, &people));
                if !corroborated {
                    entry.insert("role".to_owned(), Value::String("mentioned".to_owned()));
                }
            }
            "screen" => {
                // Screen attendees on video calls come from participant tiles
                // (`content.meeting.participants`), not voice. When meeting
                // frames exist, corroborate against call tiles or calendar
                // invitees and demote off-roster screen names to `visible`.
                let entity_id = entry.get("entity_id").and_then(Value::as_str);
                let demote = (entity_id.is_none()
                    && is_known_non_person_name(&journal_entities, &people, &name))
                    || (roster.has_meeting_frames
                        && !roster.corroborates(&name, entity_id, &people));
                if demote {
                    entry.insert("role".to_owned(), Value::String("visible".to_owned()));
                }
            }
            _ => {}
        }
    }
    let shown = segments
        .iter()
        .any(|segment| has_visual_files(journal, day, segment, stream));
    // A glow's camera showed the owner something too, but its speech never
    // reaches `sentences`, so only Sense's own rows can say a name was seen.
    let glow_shown = segments
        .iter()
        .any(|segment| has_glow_frames(journal, day, segment, stream));
    // With no speech in the activity and a screen in it, nobody was heard: an
    // attendee's name came from the screen, like the tiles of a call recorded
    // without its audio. The role stands; only the source says so.
    if sentences.is_empty() && shown {
        for entry in &mut resolved {
            if matches!(
                entry.get("source").and_then(Value::as_str),
                Some("voice" | "speaker_label" | "transcript")
            ) {
                entry.insert("source".to_owned(), Value::String("screen".to_owned()));
            }
        }
    }
    if !any_meeting {
        let conversation_segments: Vec<&str> = segments
            .iter()
            .copied()
            .filter(|&segment| is_conversation_segment(journal, day, segment, stream))
            .collect();
        if !conversation_segments.is_empty() {
            let mut convo_voice_lines = BTreeMap::<String, usize>::new();
            let mut convo_assigned = BTreeSet::new();
            for &segment in &conversation_segments {
                for (speaker, by_owner) in voice_labels(journal, day, segment, stream, &voices) {
                    if by_owner {
                        convo_assigned.insert(speaker.clone());
                    }
                    *convo_voice_lines.entry(speaker).or_default() += 1;
                }
            }
            let convo_attributed = convo_voice_lines
                .into_iter()
                .filter(|(speaker, lines)| {
                    *lines >= HEARD_LINES || convo_assigned.contains(speaker)
                })
                .map(|(speaker, _)| speaker)
                .collect::<BTreeSet<_>>();
            let convo_heard = people
                .iter()
                .filter(|person| {
                    person
                        .id
                        .as_ref()
                        .is_some_and(|id| convo_attributed.contains(id))
                })
                .cloned()
                .collect::<Vec<_>>();
            for entry in &mut resolved {
                if entry
                    .get("name")
                    .and_then(Value::as_str)
                    .and_then(solstone_core_speaker_resolve::activity_reresolution::speaker_number)
                    .is_some()
                {
                    continue;
                }
                if let Some(id) = entry
                    .get("entity_id")
                    .and_then(Value::as_str)
                    .filter(|id| !id.is_empty())
                {
                    if convo_attributed.contains(id) {
                        entry.insert("role".to_owned(), Value::String("heard".to_owned()));
                        entry.insert("source".to_owned(), Value::String("voice".to_owned()));
                    }
                } else if let Some(name) = entry.get("name").and_then(Value::as_str)
                    && !answered.contains(name)
                    && let Some(id) = only_person_answering(&convo_heard, name)
                {
                    entry.insert("entity_id".to_owned(), Value::String(id.to_owned()));
                    entry.insert("role".to_owned(), Value::String("heard".to_owned()));
                    entry.insert("source".to_owned(), Value::String("voice".to_owned()));
                }
            }
        }
    }
    // A numbered voice stands for someone heard here whom the journal has not
    // named yet, so the only role it can hold is attendee. One the rules above
    // did not keep as an attendee is a number no two lines of the activity carry
    // (most are numbers no line carries at all): no role fits it, so it leaves
    // the list rather than reading as a person mentioned.
    resolved.retain(|entry| {
        entry
            .get("name")
            .and_then(Value::as_str)
            .and_then(solstone_core_speaker_resolve::activity_reresolution::speaker_number)
            .is_none()
            || entry.get("role").and_then(Value::as_str) == Some("attendee")
    });
    // A `mentioned` name the activity only showed on screen is `visible`,
    // decided from what the activity holds, not the model's pick.
    let spoken = crate::sense_grounding::Heard::new(&sentences.join("\n"));
    let sense_rows = segments
        .iter()
        .flat_map(|segment| sense_entity_rows(journal, day, segment, stream))
        .collect::<Vec<_>>();
    for entry in &mut resolved {
        if !(shown || glow_shown) || entry.get("role").and_then(Value::as_str) != Some("mentioned")
        {
            continue;
        }
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let voiced = entry
            .get("entity_id")
            .and_then(Value::as_str)
            .is_some_and(|id| attributed.contains(id));
        // With no speech in the activity nothing was heard, whatever older
        // Sense called it. With speech, Sense must have seen it and nobody said it.
        let only_seen = (shown && sentences.is_empty())
            || (!voiced
                && !spoken.said(name)
                && !sense_rows
                    .iter()
                    .any(|(row, heard)| *heard && same_name(row, name))
                && sense_rows
                    .iter()
                    .any(|(row, heard)| !*heard && same_name(row, name)));
        if only_seen {
            entry.insert("role".to_owned(), Value::String("visible".to_owned()));
            entry.insert("source".to_owned(), Value::String("screen".to_owned()));
        }
    }
    // A recording, video, or music activity (whether marked playback by the
    // owner or classified as passive media) had no one present with the owner,
    // whatever its voices and screens showed. This is the last word on roles:
    // no one attended or was heard, and a numbered voice names no one at all.
    if passive_playback {
        resolved.retain(|entry| {
            entry
                .get("name")
                .and_then(Value::as_str)
                .and_then(solstone_core_speaker_resolve::activity_reresolution::speaker_number)
                .is_none()
        });
        for entry in &mut resolved {
            if matches!(
                entry.get("role").and_then(Value::as_str),
                Some("organizer" | "attendee" | "heard")
            ) {
                entry.insert("role".to_owned(), Value::String("mentioned".to_owned()));
            }
        }
    }
    // Who wrote to whom is a fact of the exchange, read from its own record,
    // so a result that leaves a correspondent out or calls them `mentioned`
    // does not unsay it. Any other `corresponded` row is the talent's to keep
    // or drop.
    for prior in stored
        .get("participation")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
        .filter(|prior| read_from_exchange(prior))
    {
        let Some(prior_name) = prior
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
        else {
            continue;
        };
        let prior_eid = entry_entity_id(prior);
        // Two rows the journal resolved to different people are two people,
        // however alike their names.
        let Some(existing) =
            resolved
                .iter_mut()
                .find(|row| match (prior_eid, entry_entity_id(row)) {
                    (Some(prior_eid), Some(row_eid)) => prior_eid == row_eid,
                    _ => row
                        .get("name")
                        .and_then(Value::as_str)
                        .is_some_and(|name| same_correspondent(prior_name, name)),
                })
        else {
            let mut kept = prior.clone();
            // A person the owner has since hidden stays unlinked, as in any
            // row the talent gives.
            if prior_eid.is_some_and(|id| hidden_ids.contains(id)) {
                kept.insert("entity_id".to_owned(), Value::Null);
            }
            resolved.push(kept);
            continue;
        };
        // One row for the person, under the name the talent gave, still
        // marked as read from the exchange.
        if participation_role_rank(existing.get("role").and_then(Value::as_str))
            <= participation_role_rank(Some("corresponded"))
        {
            for field in ["role", "source", "confidence", "context"] {
                if let Some(value) = prior.get(field) {
                    existing.insert(field.to_owned(), value.clone());
                }
            }
        }
    }
    let mut resolved = dedupe_participation(resolved);
    match visual_input(&stored) {
        Some("photo") => resolved.iter_mut().for_each(mark_photo),
        Some("glow")
            if !shown
                && glow_shown
                && stored.get("stream") == activity.get("stream")
                && resolved
                    .iter()
                    .any(|e| e.get("role").and_then(Value::as_str) == Some("visible"))
                && let Some(evidence) =
                    CameraEvidence::read(journal, day, &segments, stream, sentences) =>
        {
            for entry in &mut resolved {
                if entry.get("role").and_then(Value::as_str) != Some("visible") {
                    continue;
                }
                let id = entry_entity_id(entry);
                if id.is_some_and(|id| attributed.contains(id)) {
                    continue;
                }
                let person = id.and_then(|id| admitted_people_by_id.get(id));
                let Some(name) = entry.get("name").and_then(Value::as_str) else {
                    continue;
                };
                if evidence.only_in_frame(name, person) {
                    entry.insert(VISUAL_ORIGIN.into(), json!("camera"));
                }
            }
        }
        _ => {}
    }
    let mut patch = Map::from_iter([(
        "participation".to_owned(),
        Value::Array(resolved.into_iter().map(Value::Object).collect()),
    )]);
    if let Some(confidence) = data.get("participation_confidence") {
        patch.insert("participation_confidence".to_owned(), confidence.clone());
    }
    // Kept as the talent gave it: a role the checks above lower is otherwise
    // gone from the record, and with it any way to judge the name again.
    patch.insert(SAID.to_owned(), Value::Array(entries.clone()));
    patch.insert(
        "participation_partial_input".into(),
        data.get("partial_input")
            .filter(|v| v.is_object())
            .cloned()
            .unwrap_or(Value::Null),
    );
    let timestamp = solstone_core_time::utc_z(jiff::Timestamp::now(), Precision::Micros);
    solstone_core_facets::update_activity_record_checked(
        journal,
        facet,
        day,
        record_id,
        &patch,
        "participation",
        "updated participation",
        &timestamp,
        || crate::writers::check_cancellation(cancellation),
    )
    .map_err(|error| error.to_string())?
    .ok_or("activity no longer exists")?;
    Ok(())
}

/// Named speakers extracted for one segment together with entity IDs whose
/// usable voiceprint was acoustically compared on that segment with no
/// positive or tentative match.
struct SegmentNamedSpeakers {
    names: Vec<String>,
    negatively_tested: BTreeSet<String>,
}

/// What an activity's recordings show of who spoke in it.
struct Spoken {
    /// People whose voice was heard: two or more matched lines, or one the
    /// owner assigned. A single stray match is noise.
    attributed: BTreeSet<String>,
    heard: Vec<solstone_core_entity::EntityResolutionEntity>,
    sentences: Vec<String>,
    named_speakers: Vec<SegmentNamedSpeakers>,
}

fn spoken_in(
    journal: &std::path::Path,
    day: &str,
    segments: &[&str],
    stream: Option<&str>,
    voices: &solstone_core_transcripts::VoiceNames,
    people: &[solstone_core_entity::EntityResolutionEntity],
) -> Spoken {
    let mut voice_lines = BTreeMap::<String, usize>::new();
    let mut assigned = BTreeSet::new();
    let mut named_speakers = Vec::new();
    let mut sentences = Vec::new();
    for segment in segments {
        sentences.extend(transcript_sentences(journal, day, segment, stream));
    }
    for &segment in segments {
        for (speaker, by_owner) in voice_labels(journal, day, segment, stream, voices) {
            if by_owner {
                assigned.insert(speaker.clone());
            }
            *voice_lines.entry(speaker).or_default() += 1;
        }
        let names = named_speakers_for_segment(journal, day, segment, stream);
        if !names.is_empty() {
            named_speakers.push(SegmentNamedSpeakers {
                names,
                negatively_tested: negatively_tested_voiceprints_for_segment(
                    journal, day, segment, stream,
                ),
            });
        }
    }
    let attributed = voice_lines
        .into_iter()
        .filter(|(speaker, lines)| *lines >= HEARD_LINES || assigned.contains(speaker))
        .map(|(speaker, _)| speaker)
        .collect::<BTreeSet<_>>();
    let heard = people
        .iter()
        .filter(|person| person.id.as_ref().is_some_and(|id| attributed.contains(id)))
        .cloned()
        .collect::<Vec<_>>();
    Spoken {
        attributed,
        heard,
        sentences,
        named_speakers,
    }
}

impl Spoken {
    /// Whether the recordings bear out a voice-sourced attendee: their voice
    /// was heard, they introduced themselves, or a named speaker is them
    /// (unless acoustic matching already tested their usable voiceprint on
    /// that segment without matching or proposing them as a candidate).
    #[allow(
        clippy::too_many_arguments,
        reason = "the entry, and where the question about its name is recorded"
    )]
    fn corroborates(
        &self,
        journal: &std::path::Path,
        people: &[solstone_core_entity::EntityResolutionEntity],
        people_meta: &[solstone_core_entity_matching::PoliteCandidateMeta],
        polite_guards: &solstone_core_entity_matching::PoliteGuards,
        facet: &str,
        day: &str,
        record_id: &str,
        name: &str,
        entity_id: Option<&str>,
    ) -> Result<bool, String> {
        if entity_id.is_some_and(|id| self.attributed.contains(id))
            || introduced(&self.sentences, name).is_some_and(|spoken| {
                entity_id.is_none_or(|id| only_person_answering(people, &spoken) == Some(id))
            })
        {
            return Ok(true);
        }
        let eligible_names = self
            .named_speakers
            .iter()
            .filter(|segment| entity_id.is_none_or(|id| !segment.negatively_tested.contains(id)))
            .flat_map(|segment| segment.names.iter().cloned())
            .collect::<Vec<_>>();
        if eligible_names.is_empty() {
            return Ok(false);
        }
        name_resolves_to(
            &SpeakerEvidence {
                journal,
                people,
                people_meta,
                polite_guards,
                facet,
                day,
                record_id,
                names: &eligible_names,
            },
            entity_id,
        )
    }
}

/// The record field that keeps the talent's own list, before any judgment.
///
/// A role the attendance check lowers is otherwise gone from the record, and
/// the run's log is pruned after a month. With this, a name in a meeting of
/// any age can be judged again without asking a model.
pub const SAID: &str = "participation_said";

/// What became of one activity when a name in it was judged again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejudged {
    /// An entry for the name changed.
    Changed,
    /// Judged again, and the list is as it was. Nothing was written.
    Same,
    /// The owner edited the list, so it is theirs and stays as they left it.
    OwnersOwn,
    /// The activity doesn't list the name, no longer exists, or has lost a
    /// recording the judgment would read.
    Nothing,
}

/// The roles Participation gave each name, read from run logs still on disk:
/// the newest run for each activity. ⚠ Logs are pruned (30 days by default),
/// so this only helps a record written before it kept [`SAID`].
/// By (facet, day, activity): the run it came from, and its list.
type LoggedRuns = BTreeMap<(String, String, String), (String, Vec<Value>)>;

#[derive(Debug)]
pub struct LoggedOutputs {
    journal: std::path::PathBuf,
    /// Read the first time a record needs one, and not at all if none does.
    runs: std::cell::OnceCell<LoggedRuns>,
}

impl LoggedOutputs {
    pub fn read(journal: &std::path::Path) -> Self {
        Self {
            journal: journal.to_owned(),
            runs: std::cell::OnceCell::new(),
        }
    }

    fn runs(journal: &std::path::Path) -> LoggedRuns {
        let mut outputs = BTreeMap::new();
        let Ok(entries) = fs::read_dir(journal.join("talents/participation")) else {
            return outputs;
        };
        for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
            let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            // A run still going has written no output.
            if path
                .extension()
                .is_none_or(|extension| extension != "jsonl")
                || stem.ends_with("_active")
            {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let mut rows = text
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok());
            let Some(request) = rows.next() else {
                continue;
            };
            let Some(said) = rows
                .filter(|row| row.get("event").and_then(Value::as_str) == Some("finish"))
                .filter_map(|row| {
                    let output = row.get("output")?.as_str()?;
                    serde_json::from_str::<Value>(output.trim())
                        .ok()?
                        .get("participation")?
                        .as_array()
                        .cloned()
                })
                .next_back()
            else {
                continue;
            };
            let field = |name: &str| request.get(name).and_then(Value::as_str);
            let (Some(facet), Some(day), Some(id)) = (
                field("facet"),
                field("day"),
                request
                    .get("activity")
                    .and_then(|activity| activity.get("id"))
                    .and_then(Value::as_str),
            ) else {
                continue;
            };
            let key = (facet.to_owned(), day.to_owned(), id.to_owned());
            // A run's id is when it began, so the greater id is the later run.
            if outputs
                .get(&key)
                .is_none_or(|(known, _)| known.as_str() < stem)
            {
                outputs.insert(key, (stem.to_owned(), said));
            }
        }
        outputs
    }

    fn of(&self, facet: &str, day: &str, record_id: &str) -> Option<&[Value]> {
        self.runs
            .get_or_init(|| Self::runs(&self.journal))
            .get(&(facet.to_owned(), day.to_owned(), record_id.to_owned()))
            .map(|(_, said)| said.as_slice())
    }
}

/// Whether an entry's source is the recording: someone's voice, or what was said.
fn from_the_recording(entry: &Map<String, Value>) -> bool {
    matches!(
        entry.get("source").and_then(Value::as_str),
        Some("voice" | "speaker_label" | "transcript")
    )
}

/// Whether the talent listed `name` as an attendee it knew from the recording:
/// the only entries an answer can restore once the attendance check lowers them.
fn said_attending(said: &[Value], name: &str) -> bool {
    said.iter().filter_map(Value::as_object).any(|entry| {
        entry
            .get("name")
            .and_then(Value::as_str)
            .is_some_and(|listed| same_asked_name(listed, name))
            && entry.get("role").and_then(Value::as_str) == Some("attendee")
            && from_the_recording(entry)
    })
}

/// Whether an entry is one an answer bears on: listed under the asked-about
/// name, or linked to an entity the answer names or named.
pub fn holds_asked(entry: &Value, name: &str, entities: &[&str]) -> bool {
    entry
        .get("name")
        .and_then(Value::as_str)
        .is_some_and(|listed| same_asked_name(listed, name))
        || entry
            .get("entity_id")
            .and_then(Value::as_str)
            .is_some_and(|id| entities.contains(&id))
}

/// Whether a listed name is the one a question was asked about. `name` is the
/// question's own normalized form.
pub fn same_asked_name(listed: &str, name: &str) -> bool {
    solstone_core_entity_matching::normalize_resolution_query(listed) == name
}

/// Judge one name in an activity again as the journal stands now, with no
/// model call. `name` is the asked-about name in its normalized form, and
/// `entities` who the answer names now and named before, with the `survivors`
/// among them it only names through a merge.
///
/// Only the entries for that name are touched. Each is linked the way a new
/// write would link it, which honours the owner's answer. One the talent
/// listed as attending from the recording is attending when the recordings bear
/// that out for who the name now is, and mentioned when they don't.
///
/// ⛔ Nothing else on the record is judged: every other person keeps the
/// link and role they have, whoever gave it to them. ⛔ A list the owner
/// edited is never touched.
#[allow(
    clippy::too_many_arguments,
    reason = "the activity, and what the owner's answer says of the name"
)]
pub fn judge_again(
    journal: &std::path::Path,
    facet: &str,
    day: &str,
    record_id: &str,
    name: &str,
    entities: &[&str],
    survivors: &[&str],
    logged: &LoggedOutputs,
) -> Result<Rejudged, String> {
    // Held before the record is read, so a write that lands meanwhile is the
    // one judged, not written over.
    let destination_id = solstone_core_facets::observe_facet_write_identity(journal, facet)
        .map_err(|error| error.to_string())?;
    let _guard = solstone_core_facets::hold_activity_enrichment(journal, facet, &destination_id)
        .map_err(|error| error.to_string())?;
    let Some(stored) = solstone_core_facets::get_activity_record(journal, facet, day, record_id)
        .map_err(|error| error.to_string())?
    else {
        return Ok(Rejudged::Nothing);
    };
    let Some(listed) = stored.get("participation").and_then(Value::as_array) else {
        return Ok(Rejudged::Nothing);
    };
    // The entries listed under the asked-about name, and those already
    // linked to someone an answer names: a fuller name for the same person
    // may be attending now that the short one is known to be them.
    let asked = |entry: &Value| holds_asked(entry, name, entities);
    if !listed.iter().any(asked) {
        return Ok(Rejudged::Nothing);
    }
    if solstone_core_facets::activity_field_held(&stored, "participation") {
        return Ok(Rejudged::OwnersOwn);
    }
    let stream = stored.get("stream").and_then(Value::as_str);
    let segments = stored
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>();
    // The judgment reads each segment's own files. One that is gone, or that
    // the owner deleted, would read as a meeting nobody spoke in, so such an
    // activity keeps the list it has.
    if segments.iter().any(|segment| {
        find_segment_dir(journal, day, segment, stream)
            .is_none_or(|directory| directory.join("tombstone.json").exists())
    }) {
        return Ok(Rejudged::Nothing);
    }
    let journal_entities = solstone_core_entity::load_all_journal_entities(journal)
        .map_err(|error| error.to_string())?;
    let owner = crate::JournalOwner::from_entities(journal, &journal_entities);
    let (people, people_meta): (Vec<_>, Vec<_>) = journal_entities
        .iter()
        .filter(|entity| solstone_core_entity::is_admissible_person(entity))
        .map(|entity| {
            (
                entity.resolution_entity(),
                solstone_core_entity_matching::PoliteCandidateMeta::person(entity.is_principal()),
            )
        })
        .unzip();
    let admitted_people_by_id = admitted_non_owner_people_map(&people, owner.id.as_deref());
    let hidden_ids = solstone_core_entity::hidden_participation_entity_ids(journal);
    let live = solstone_core_entity::LiveTypes::of(&journal_entities);
    let detected_day_people =
        detected_day_person_entities(journal, facet, day, &owner, &live, &hidden_ids)?;
    let mut polite_guards = solstone_core_entity::polite_guards_from_entities(
        &journal_entities,
        owner.forms.iter().map(String::as_str),
    );
    for person in &detected_day_people {
        if !person.name.is_empty() {
            polite_guards.record_blocked_person_forms(
                std::iter::once(person.name.as_str()).chain(person.aka.iter().map(String::as_str)),
            );
        }
    }
    let voices = solstone_core_transcripts::VoiceNames {
        principal: owner.id.clone().unwrap_or_default(),
        owner_voice_confirmed: false,
        people: people
            .iter()
            .filter_map(|person| Some((person.id.clone()?, person.name.clone())))
            .filter(|(id, _)| owner.id.as_ref() != Some(id))
            .collect(),
        owner_name: None,
    };
    let spoken = spoken_in(journal, day, &segments, stream, &voices, &people);
    let roster = std::cell::OnceCell::new();
    // A meeting someone could attend: one was detected, and it was not a
    // recording the owner says was playing or passive media.
    let attendable = segments
        .iter()
        .any(|segment| meeting_detected(journal, day, segment, stream))
        && !is_passive_media_activity(&stored)
        && !(stored.get("playback") == Some(&Value::Bool(true))
            && solstone_core_facets::stretch::correction_segments(&stored, "playback").is_none());
    let said = stored
        .get(SAID)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .or_else(|| logged.of(facet, day, record_id));
    let mut judged = listed.clone();
    for entry in judged.iter_mut().filter(|entry| asked(entry)) {
        let Some(entry) = entry.as_object_mut() else {
            continue;
        };
        let listed_name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let role = entry
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let linked = entry
            .get("entity_id")
            .and_then(Value::as_str)
            .map(str::to_owned);
        // A link is moved only when it came from the name: the entry is
        // listed under the asked-about name, and it is linked to no one, to a
        // bare name the day detected, or to someone an answer named. ⛔ A link
        // to anyone else came from a voice (a match, or the owner's own
        // assignment) and is never rederived from a name. Nor is a `heard`
        // entry, which says whose voice it was.
        let from_the_name = same_asked_name(&listed_name, name)
            && role != "heard"
            && linked.as_deref().is_none_or(|id| {
                (entities.contains(&id)
                    // No answer named a survivor, so one whose voice was heard
                    // here can be linked by that voice.
                    && !(survivors.contains(&id) && spoken.attributed.contains(id)))
                    || !people.iter().any(|person| person.id.as_deref() == Some(id))
            });
        let mut answered = false;
        let mut entity_id = if from_the_name {
            let person = resolve_participation_person(
                journal,
                &live,
                &listed_name,
                &detected_day_people,
                &people,
                &people_meta,
                &polite_guards,
                &admitted_people_by_id,
                &hidden_ids,
                owner.id.as_deref(),
                facet,
                json!({"lane":"talent.participation","facet":facet,"day":day,"record_id":record_id,"field":"participation.name"}),
            )?;
            answered = person.answered;
            person.entity_id
        } else {
            linked.clone()
        };
        // The owner is never listed, so a name that is now theirs keeps the
        // entry it has.
        if owner.id.is_some() && entity_id == owner.id {
            continue;
        }
        let said_attending = said.is_some_and(|said| {
            said_attending(
                said,
                &solstone_core_entity_matching::normalize_resolution_query(&listed_name),
            )
        });
        let by_voice = matches!(
            entry.get("source").and_then(Value::as_str),
            Some("voice" | "speaker_label")
        );
        // Taken off someone an answer named: what bore that person out says
        // nothing of who the name is now.
        let taken_back =
            entity_id != linked && linked.as_deref().is_some_and(|id| entities.contains(&id));
        // Only the two roles the attendance check moves between, and only for an
        // entry the talent itself called an attendee from the recording.
        let role = if said_attending
            && from_the_recording(entry)
            && matches!(role.as_str(), "attendee" | "mentioned")
        {
            if from_the_name
                && by_voice
                && entity_id.is_none()
                && !answered
                && let Some(id) = only_person_answering(&spoken.heard, &listed_name)
            {
                entity_id = Some(id.to_owned());
            }
            let borne_out = attendable
                && !(entity_id.is_none()
                    && is_known_non_person_name(&journal_entities, &people, &listed_name))
                && (spoken.corroborates(
                    journal,
                    &people,
                    &people_meta,
                    &polite_guards,
                    facet,
                    day,
                    record_id,
                    &listed_name,
                    entity_id.as_deref(),
                )? || roster
                    .get_or_init(|| meeting_roster(journal, day, &segments, stream, &stored))
                    .corroborates(&listed_name, entity_id.as_deref(), &people));
            if borne_out {
                "attendee".to_owned()
            } else if taken_back {
                "mentioned".to_owned()
            } else {
                // An answer never lowers an attendee: the owner said who the
                // name is, not that they weren't there.
                role
            }
        } else {
            role
        };
        if entity_id != linked {
            entry.insert(
                "entity_id".to_owned(),
                entity_id.map_or(Value::Null, Value::String),
            );
        }
        entry.insert("role".to_owned(), Value::String(role));
    }
    if &judged == listed {
        return Ok(Rejudged::Same);
    }
    let patch = Map::from_iter([("participation".to_owned(), Value::Array(judged))]);
    let timestamp = solstone_core_time::utc_z(jiff::Timestamp::now(), Precision::Micros);
    solstone_core_facets::update_activity_record_checked(
        journal,
        facet,
        day,
        record_id,
        &patch,
        "participation",
        "judged a name again after the owner said who it is",
        &timestamp,
        || Ok(()),
    )
    .map_err(|error| error.to_string())?
    .ok_or("activity no longer exists")?;
    Ok(Rejudged::Changed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NumericLine {
    number: i64,
    owner: bool,
    /// The owner answered who said it, naming someone the transcript could
    /// not show by name.
    answered: bool,
}

/// The activity's numbered voices as its transcript reads them.
#[derive(Debug, Default)]
struct NumberedVoices {
    /// Every line the transcript still shows under a number.
    lines: Vec<NumericLine>,
    /// Each line the owner answered with a person or themselves, by the
    /// number the transcript would show for it and the entity they named.
    answered: Vec<(i64, String)>,
}

impl NumberedVoices {
    /// The one entity the owner named for every line of `number`, when they
    /// answered all of them alike.
    fn sole_answer(&self, number: i64) -> Option<&str> {
        if self
            .lines
            .iter()
            .any(|line| line.number == number && !line.owner && !line.answered)
        {
            return None;
        }
        let mut answers = self
            .answered
            .iter()
            .filter(|(answered, _)| *answered == number)
            .map(|(_, speaker)| speaker.as_str());
        let first = answers.next()?;
        answers.all(|speaker| speaker == first).then_some(first)
    }
}

/// Who the owner said spoke each line of a segment's labelled source, for the
/// lines they named a person or themselves on.
fn owner_answers(who: &solstone_core_transcripts::WhoSpoke) -> BTreeMap<i64, String> {
    who.owner_set
        .iter()
        .filter_map(|(line, answer)| Some((*line, answer.speaker.clone()?)))
        .collect()
}

/// The number the activity read shows for each answered line of `stem`: its
/// diarization number, renumbered across the run where the segment has
/// embeddings, exactly as the transcript renumbers it.
fn answered_numbers(
    segment_dir: &std::path::Path,
    path: &std::path::Path,
    stem: &str,
    answers: &BTreeMap<i64, String>,
) -> Result<Vec<(i64, String)>, String> {
    let text = std::fs::read_to_string(path).map_err(|error| {
        format!(
            "unable to read answered speech source {}: {error}",
            path.display()
        )
    })?;
    let runs = if segment_dir.join(format!("{stem}.npz")).is_file() {
        solstone_core_speaker_id::run_numbers::run_speaker_numbers(segment_dir, stem)
    } else {
        BTreeMap::new()
    };
    let mut ordinal = 0;
    let mut answered = Vec::new();
    for line in text.lines() {
        let Ok(Value::Object(record)) = serde_json::from_str::<Value>(line.trim()) else {
            continue;
        };
        let Some(id) = solstone_core_transcripts::next_line_coordinate(&record, &mut ordinal)
        else {
            continue;
        };
        if let (Some(speaker), Some(diarized)) = (
            answers.get(&id),
            record.get("speaker").and_then(Value::as_i64),
        ) {
            let number = runs.get(&diarized).copied().unwrap_or(diarized);
            answered.push((number, speaker.clone()));
        }
    }
    Ok(answered)
}

struct SegmentWho {
    labelled: Option<String>,
    owner_ids: BTreeSet<i64>,
    answers: BTreeMap<i64, String>,
}

fn collect_numbered_lines(
    journal: &std::path::Path,
    day: &str,
    segments: &[&str],
    stream: Option<&str>,
    voices: Option<solstone_core_transcripts::VoiceNames>,
) -> Result<NumberedVoices, String> {
    let owner = voices
        .as_ref()
        .map(|v| (v.principal.clone(), v.owner_voice_confirmed));
    let speech_sources = solstone_core_transcripts::speech_evidence_for_span(
        journal, day, segments, voices, stream,
    )?;

    let mut segment_labels = BTreeMap::<std::path::PathBuf, SegmentWho>::new();
    let mut numbered = NumberedVoices::default();

    for entry_source in speech_sources {
        let Some(segment_dir) = entry_source.path.parent() else {
            continue;
        };
        let labels = segment_labels
            .entry(segment_dir.to_path_buf())
            .or_insert_with(|| {
                let labelled = solstone_core_transcripts::labelled_audio_source(segment_dir);
                // Who spoke, with the owner's own answers applied.
                let who = solstone_core_transcripts::load_who_spoke(
                    segment_dir,
                    labelled.as_deref(),
                    None,
                );
                let mut owner_ids = BTreeSet::new();
                if let Some((principal_id, confirmed)) = &owner {
                    for label in &who.rows {
                        if solstone_core_speaker_id::attribution::matched_fields(label)
                            == Some(principal_id.as_str())
                            && label
                                .get("method")
                                .and_then(Value::as_str)
                                .is_some_and(|m| {
                                    m.starts_with("user_") || (m == "owner_centroid" && *confirmed)
                                })
                            && let Some(sid) = label.get("sentence_id").and_then(Value::as_i64)
                        {
                            owner_ids.insert(sid);
                        }
                    }
                }
                SegmentWho {
                    labelled,
                    owner_ids,
                    answers: owner_answers(&who),
                }
            });

        let file_stem = entry_source.path.file_stem().and_then(|s| s.to_str());
        let labelled_stem = file_stem.filter(|stem| Some(*stem) == labels.labelled.as_deref());
        if let Some(stem) = labelled_stem
            && !labels.answers.is_empty()
        {
            numbered.answered.extend(answered_numbers(
                segment_dir,
                &entry_source.path,
                stem,
                &labels.answers,
            )?);
        }

        for observation in entry_source.lines {
            let line = observation.coordinate.filter(|_| labelled_stem.is_some());
            numbered.lines.push(NumericLine {
                number: observation.number,
                owner: line.is_some_and(|sid| labels.owner_ids.contains(&sid)),
                answered: line.is_some_and(|sid| labels.answers.contains_key(&sid)),
            });
        }
    }
    Ok(numbered)
}

/// A full name the day's detected entities leave unlinked, linked to the one
/// known person it names outright: their name or an alias, ignoring case, an
/// email or their id. A single word stays unlinked, as Sense lists a first name
/// only when the moment shows who it is; two people answering to the name
/// leave it unlinked too.
fn known_person(
    people: &[solstone_core_entity::EntityResolutionEntity],
    people_meta: &[solstone_core_entity_matching::PoliteCandidateMeta],
    polite_guards: &solstone_core_entity_matching::PoliteGuards,
    name: &str,
) -> Option<String> {
    if name.split_whitespace().count() < 2 {
        return None;
    }
    let candidates = people
        .iter()
        .map(
            |person| solstone_core_entity_matching::EntityNameCandidate {
                id: person.id.clone(),
                name: person.name.clone(),
                aka: person.aka.clone(),
                emails: person.emails.clone(),
            },
        )
        .collect::<Vec<_>>();
    match solstone_core_entity_matching::NameMatcher::with_explicit_polite_guards(
        &candidates,
        people_meta,
        polite_guards.clone(),
    )
    .find_detailed(name, 90.0)
    {
        solstone_core_entity_matching::EntityNameMatchOutcome::Matched {
            candidate_index,
            tier,
        } if tier.is_high_confidence() => people[candidate_index].id.clone(),
        _ => None,
    }
}

fn resolved_id(
    result: &solstone_core_entity::EntityResolution,
    entities: &[solstone_core_entity::EntityResolutionEntity],
) -> Value {
    if result.outcome == solstone_core_entity::EntityResolutionOutcome::Resolved {
        return result
            .entity_index
            .and_then(|index| entities[index].id.clone())
            .map_or(Value::Null, Value::String);
    }
    Value::Null
}

/// A segment's named speakers, resolved against every admitted person in the
/// journal rather than the day's detected entities, so a name that two people
/// answer to stays ambiguous even when only one of them was detected.
struct SpeakerEvidence<'a> {
    journal: &'a std::path::Path,
    people: &'a [solstone_core_entity::EntityResolutionEntity],
    people_meta: &'a [solstone_core_entity_matching::PoliteCandidateMeta],
    polite_guards: &'a solstone_core_entity_matching::PoliteGuards,
    facet: &'a str,
    day: &'a str,
    record_id: &'a str,
    names: &'a [String],
}

fn name_resolves_to(
    evidence: &SpeakerEvidence<'_>,
    entity_id: Option<&str>,
) -> Result<bool, String> {
    for name in evidence.names {
        let result = solstone_core_entity::record_entity_resolution_with_polite_meta(
            evidence.journal,
            name,
            evidence.people,
            evidence.people_meta,
            Some(evidence.polite_guards),
            solstone_core_entity_matching::NameOf::PERSON,
            json!({"kind":"facet","facet":evidence.facet}),
            json!({"lane":"talent.participation","facet":evidence.facet,"day":evidence.day,"record_id":evidence.record_id,"field":"speaker.name"}),
            90.0,
            false,
        );
        let result = match result {
            Ok(result) => result,
            // The owner said who this speaker is, and it is nobody here: hidden,
            // gone, or not a person. That bears no one out.
            Err(
                solstone_core_entity::EntityResolutionError::ResolvedChoiceEntityAbsent { .. }
                | solstone_core_entity::EntityResolutionError::ResolvedChoiceEntityBlocked { .. },
            ) => continue,
            Err(error) => return Err(error.to_string()),
        };
        if result.outcome == solstone_core_entity::EntityResolutionOutcome::Ambiguous {
            continue;
        }
        let resolved_id = resolved_id(&result, evidence.people);
        if entity_id.is_some_and(|id| resolved_id.as_str() == Some(id)) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn meeting_detected(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> bool {
    segment_talent_json(journal, day, segment, stream, "sense.json")
        .and_then(|value| value.get("meeting_detected").and_then(Value::as_bool))
        .unwrap_or(false)
}

/// Whether a segment holds something the owner saw: a screen or terminal
/// recording, browser pages, desktop activity or protected video.
fn has_visual_files(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> bool {
    find_segment_dir(journal, day, segment, stream)
        .and_then(|directory| fs::read_dir(directory).ok())
        .is_some_and(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| entry.file_name().into_string().ok())
                .any(|name| solstone_core_transcripts::is_seen_input(&name))
        })
}

/// Keep each description separate. Neither a lens prefix nor the end of
/// one frame followed by the start of another can supply a person's name.
struct CameraEvidence {
    frames: Vec<Vec<String>>,
    other: crate::sense_grounding::Heard,
}

impl CameraEvidence {
    fn read(
        journal: &std::path::Path,
        day: &str,
        segments: &[&str],
        stream: Option<&str>,
        sentences: &[String],
    ) -> Option<Self> {
        let mut frames = Vec::new();
        let mut other = sentences.join("\n");
        for key in segments {
            let dir = find_segment_dir(journal, day, key, Some(stream?))?;
            for line in solstone_core_segment::glow::complete_lines(&dir)? {
                if line.frame.is_some() {
                    frames.push(crate::sense_grounding::words(&line.text));
                } else {
                    other.push('\n');
                    other.push_str(&line.text);
                }
            }
        }
        Some(Self {
            frames,
            other: crate::sense_grounding::Heard::new(&other),
        })
    }

    fn only_in_frame(
        &self,
        name: &str,
        person: Option<&solstone_core_entity::EntityResolutionEntity>,
    ) -> bool {
        if crate::sense_grounding::unnamed_person(name) || self.other.said(name) {
            return false;
        }
        if let Some(person) = person
            && std::iter::once(&person.name)
                .chain(&person.aka)
                .any(|alias| !alias.trim().is_empty() && self.other.said(alias))
        {
            return false;
        }
        let words = crate::sense_grounding::words(name);
        !words.is_empty()
            && self
                .frames
                .iter()
                .any(|frame| frame.windows(words.len()).any(|run| run == words))
    }
}

/// Whether a segment holds glow camera frames: the frame itself, or the
/// description written from it, which outlives the frame.
fn has_glow_frames(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> bool {
    let Some(directory) = find_segment_dir(journal, day, segment, stream) else {
        return false;
    };
    fs::read_dir(&directory).ok().is_some_and(|entries| {
        entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .any(|name| {
                name.ends_with(".gframe")
                    || (name.ends_with(".gtext") && describes_a_frame(&directory.join(&name)))
            })
    })
}

fn describes_a_frame(path: &std::path::Path) -> bool {
    use std::io::BufRead;
    let Ok(file) = fs::File::open(path) else {
        return false;
    };
    let mut header = String::new();
    std::io::BufReader::new(file).read_line(&mut header).is_ok()
        && serde_json::from_str::<Value>(&header).is_ok_and(|header| {
            header
                .get("raw")
                .and_then(Value::as_str)
                .is_some_and(|raw| raw.ends_with(".gframe"))
        })
}

fn is_conversation_segment(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> bool {
    let Some(sense) = segment_talent_json(journal, day, segment, stream, "sense.json") else {
        return false;
    };
    if sense.get("content_type").and_then(Value::as_str) != Some("social") {
        return false;
    }
    if transcript_sentences(journal, day, segment, stream).is_empty() {
        return false;
    }
    if has_visual_files(journal, day, segment, stream) {
        return false;
    }
    true
}

/// A segment's Sense entity names, each with whether it was heard. A row is
/// seen when Sense called it `visible`, or, in Sense written before `visible`
/// existed, `mentioned` from the screen.
fn sense_entity_rows(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> Vec<(String, bool)> {
    segment_talent_json(journal, day, segment, stream, "sense.json")
        .and_then(|sense| sense.get("entities").and_then(Value::as_array).cloned())
        .into_iter()
        .flatten()
        // A city Sense heard is not a friend of the same name it heard.
        .filter(|row| row.get("type").and_then(Value::as_str) != Some("Place"))
        .filter_map(|row| {
            let name = row.get("name").and_then(Value::as_str)?.trim().to_owned();
            let role = row.get("role").and_then(Value::as_str).unwrap_or_default();
            let source = row
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let seen = role == "visible" || (role == "mentioned" && source == "screen");
            (!name.is_empty()).then_some((name, !seen))
        })
        .collect()
}

fn same_name(left: &str, right: &str) -> bool {
    let fold = |name: &str| crate::fold_name(name);
    fold(left) == fold(right)
}

/// The voice of each line in a segment that a voice match or the owner's own
/// assignment or answer names, and whether the owner set it.
fn voice_labels(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
    voices: &solstone_core_transcripts::VoiceNames,
) -> Vec<(String, bool)> {
    let Some(directory) = find_segment_dir(journal, day, segment, stream) else {
        return Vec::new();
    };
    let source = solstone_core_transcripts::labelled_audio_source(&directory);
    solstone_core_transcripts::load_who_spoke(&directory, source.as_deref(), None)
        .rows
        .iter()
        .filter(|label| voices.name_for(label).is_some())
        .filter_map(|label| {
            let speaker = label.get("speaker").and_then(Value::as_str)?;
            let by_owner = label
                .get("method")
                .and_then(Value::as_str)
                .is_some_and(|method| method.starts_with("user_"));
            voices
                .people
                .contains_key(speaker)
                .then(|| (speaker.to_owned(), by_owner))
        })
        .collect()
}

fn named_speakers_for_segment(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> Vec<String> {
    segment_talent_json(journal, day, segment, stream, "speakers.json")
        .and_then(|value| value.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .filter(|speaker| !speaker.trim().is_empty())
        .map(str::to_owned)
        .collect()
}

/// Entity IDs whose usable voiceprint was compared on `segment` without either
/// a confirmed `speaker` match or a tentative acoustic `candidate` proposal.
///
/// Mirrors `load_who_spoke`'s source-binding, policy, and retired-model guards
/// so stale, unbound, skipped, or retired `speaker_labels.json` files are never
/// treated as negative acoustic proof ("unknown is not no").
fn negatively_tested_voiceprints_for_segment(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> BTreeSet<String> {
    let Some(directory) = find_segment_dir(journal, day, segment, stream) else {
        return BTreeSet::new();
    };
    let Some(labels_doc) =
        segment_talent_json(journal, day, segment, stream, "speaker_labels.json")
    else {
        return BTreeSet::new();
    };
    if labels_doc.get("skipped") == Some(&Value::Bool(true))
        || !labels_doc
            .get("attribution_policy")
            .is_none_or(|value| value.as_u64() == Some(2))
    {
        return BTreeSet::new();
    }
    let source = solstone_core_transcripts::labelled_audio_source(&directory);
    if !solstone_core_transcripts::label_source_matches(&labels_doc, source.as_deref(), &directory)
        || solstone_core_transcripts::retired_machine_source(&directory, source.as_deref())
    {
        return BTreeSet::new();
    }
    let mut tested = labels_doc
        .get("tested_voiceprints")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|id| !id.trim().is_empty())
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    if tested.is_empty() {
        return tested;
    }
    let Some(rows) = labels_doc.get("labels").and_then(Value::as_array) else {
        return BTreeSet::new();
    };
    for row in rows {
        if let Some(speaker) = row.get("speaker").and_then(Value::as_str) {
            tested.remove(speaker);
        }
        if let Some(candidate) = row.get("candidate").and_then(Value::as_str) {
            tested.remove(candidate);
        }
    }
    tested
}

/// The name as a sentence introduces it explicitly: "I'm Dana", "I am Dana",
/// "my name is Dana", "this is Dana" or "Dana here". The full name when a
/// sentence says it, otherwise the first name. Someone who introduces
/// themselves in the activity was there, which is what a speaker label would
/// otherwise have to show.
fn introduced(sentences: &[String], name: &str) -> Option<String> {
    let words = name
        .split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    let first = *words.first().filter(|word| word.chars().count() >= 2)?;
    let full = words.join(" ");
    [full.as_str(), first]
        .into_iter()
        .find(|spoken| {
            let spoken = spoken
                .split(' ')
                .map(regex::escape)
                .collect::<Vec<_>>()
                .join(r"\s+");
            regex::Regex::new(&format!(
                r"(?i)\b(?:i'?m|i am|my name is|my name's|this is)\s+{spoken}\b|\b{spoken}\s+here\b"
            ))
            .is_ok_and(|pattern| sentences.iter().any(|sentence| pattern.is_match(sentence)))
        })
        .map(str::to_owned)
}

/// The one admitted person who answers to a spoken name, if only one does. A
/// person answers to their name and aliases, and to the first word of each.
fn only_person_answering<'a>(
    people: &'a [solstone_core_entity::EntityResolutionEntity],
    spoken: &str,
) -> Option<&'a str> {
    let spoken = spoken.to_lowercase();
    let mut answering = people.iter().filter(|person| {
        std::iter::once(&person.name)
            .chain(&person.aka)
            .map(|known| known.trim().to_lowercase())
            .any(|known| {
                known == spoken
                    || known.split_whitespace().next().is_some_and(|word| {
                        word.trim_matches(|c: char| !c.is_alphanumeric()) == spoken
                    })
            })
    });
    let person = answering.next()?;
    answering
        .next()
        .is_none()
        .then_some(person.id.as_deref())
        .flatten()
}

/// The spoken sentences of a segment's audio transcripts.
fn transcript_sentences(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
) -> Vec<String> {
    let Some(directory) = find_segment_dir(journal, day, segment, stream) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&directory) else {
        return Vec::new();
    };
    let mut names = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            name.strip_suffix(".jsonl").is_some_and(|stem| {
                stem == "audio"
                    || stem.ends_with("_audio")
                    || solstone_core_format::audio_archive::is_audio_archive_part_stem(stem)
            })
        })
        .collect::<Vec<_>>();
    names.sort();
    names
        .iter()
        .filter_map(|name| fs::read_to_string(directory.join(name)).ok())
        .flat_map(|text| {
            text.lines()
                .skip(1)
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|row| row.get("text").and_then(Value::as_str).map(str::to_owned))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn segment_talent_json(
    journal: &std::path::Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
    name: &str,
) -> Option<Value> {
    let directory = find_segment_dir(journal, day, segment, stream)?;
    serde_json::from_str(&fs::read_to_string(directory.join("talents").join(name)).ok()?).ok()
}

fn is_passive_media_activity(stored: &Map<String, Value>) -> bool {
    matches!(
        stored.get("activity").and_then(Value::as_str),
        Some("media" | "video" | "music")
    )
}

fn admitted_non_owner_people_map(
    people: &[solstone_core_entity::EntityResolutionEntity],
    owner_id: Option<&str>,
) -> BTreeMap<String, solstone_core_entity::EntityResolutionEntity> {
    let mut map = BTreeMap::new();
    for person in people {
        let Some(id) = person.id.as_deref().filter(|id| !id.is_empty()) else {
            continue;
        };
        if owner_id == Some(id) {
            continue;
        }
        map.entry(id.to_owned()).or_insert_with(|| person.clone());
    }
    map
}

/// Day-detected `Person` rows on `(facet, day)` that are not blocked, retired,
/// non-`Person` in `entities/`, short initials, or the journal owner.
fn detected_day_person_entities(
    journal: &std::path::Path,
    facet: &str,
    day: &str,
    owner: &crate::JournalOwner,
    live: &solstone_core_entity::LiveTypes<'_>,
    hidden_ids: &BTreeSet<String>,
) -> Result<Vec<solstone_core_entity::EntityResolutionEntity>, String> {
    let rows = solstone_core_facets::read_detected_entities(journal, facet, day)
        .map_err(|error| error.to_string())?;
    let mut out = Vec::new();
    for item in rows.into_iter().filter_map(|v| v.as_object().cloned()) {
        let is_person = item
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("person"));
        if !is_person {
            continue;
        }
        let blocked = item
            .get("blocked")
            .is_some_and(solstone_core_facets::activity_value_truthy);
        if blocked {
            continue;
        }
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_owned();
        if crate::possible_names::retrieval::compact(&name)
            .chars()
            .count()
            <= 2
            || owner.actor(&name) == crate::NamedActor::Owner
            || owner.sounds_like(&name)
        {
            continue;
        }
        let id = live.row_entity_id(
            item.get("id").and_then(Value::as_str).map(str::trim),
            &name,
            Some("Person"),
        );
        if id
            .as_deref()
            .is_some_and(|id| hidden_ids.contains(id) || owner.id.as_deref() == Some(id))
        {
            continue;
        }
        out.push(solstone_core_entity::EntityResolutionEntity {
            id,
            name,
            aka: crate::string_values(&item, "aka"),
            emails: crate::string_values(&item, "emails"),
            blocked: false,
        });
    }
    Ok(out)
}

/// Resolve a participation entry's name strictly to an unblocked, unretired
/// non-owner `Person` entity (either answered/day-detected `Person` or live
/// `entities/` `Person`), rejecting `<= 2`-char tokens and non-`Person` ids. A
/// name the owner has answered is who they said, or nobody.
#[allow(clippy::too_many_arguments)]
fn resolve_participation_person(
    journal: &std::path::Path,
    live: &solstone_core_entity::LiveTypes<'_>,
    name: &str,
    detected_day_people: &[solstone_core_entity::EntityResolutionEntity],
    people: &[solstone_core_entity::EntityResolutionEntity],
    people_meta: &[solstone_core_entity_matching::PoliteCandidateMeta],
    polite_guards: &solstone_core_entity_matching::PoliteGuards,
    admitted_by_id: &BTreeMap<String, solstone_core_entity::EntityResolutionEntity>,
    hidden_ids: &BTreeSet<String>,
    owner_id: Option<&str>,
    facet: &str,
    origin: Value,
) -> Result<solstone_core_entity::ActivityName, String> {
    // The day's row can have the right spelling and the wrong generated id.
    if let Some(mut held) = possible_person(journal, live, facet, name, &origin)? {
        held.entity_id = held.entity_id.filter(|id| {
            live.is_named_person(id) && !hidden_ids.contains(id) && owner_id != Some(id.as_str())
        });
        return Ok(held);
    }
    if crate::possible_names::retrieval::compact(name)
        .chars()
        .count()
        <= 2
    {
        return Ok(solstone_core_entity::ActivityName::default());
    }
    let detected_meta = vec![
        solstone_core_entity_matching::PoliteCandidateMeta::person(false);
        detected_day_people.len()
    ];
    let mut resolved = solstone_core_entity::activity_name_with_polite_meta(
        journal,
        name,
        detected_day_people,
        &detected_meta,
        Some(polite_guards),
        solstone_core_entity_matching::NameOf::PERSON,
        facet,
        origin,
        90.0,
    )
    .map_err(|error| error.to_string())?;
    resolved.entity_id = resolved
        .entity_id
        .filter(|id| !hidden_ids.contains(id) && owner_id != Some(id.as_str()));
    if resolved.entity_id.is_none() && !resolved.answered {
        resolved.entity_id = known_person(people, people_meta, polite_guards, name)
            .filter(|id| admitted_by_id.contains_key(id));
    }
    Ok(resolved)
}

/// Keep the spelling on the day and ask about saved names, never about
/// a person inferred from the day row itself. Only attached people are
/// available choices in a facet question.
///
/// An answer holds when its person is no longer one of the choices: renamed, it is
/// the same person, and merged, who they were merged into. Hidden or deleted, the
/// name is nobody's.
pub(crate) fn possible_person(
    journal: &std::path::Path,
    live: &solstone_core_entity::LiveTypes<'_>,
    facet: &str,
    name: &str,
    origin: &Value,
) -> Result<Option<solstone_core_entity::ActivityName>, String> {
    use solstone_core_entity as entity;
    let people = live.review_people(name);
    let key = solstone_core_entity_matching::normalize_resolution_query(name);
    let previous = entity::read_ambiguities(journal, entity::MalformedPolicy::Raise)
        .map_err(|e| e.to_string())?;
    // A change to facet membership must not move an owner's decision.
    let mut scope = None;
    let mut answer = None;
    for row in previous.iter().filter(|row| row["normalized_query"] == key) {
        let kind = &row["scope"]["kind"];
        if kind == "facet" && row["scope"]["facet"] == facet {
            scope = Some(false);
            answer = None;
            break;
        }
        if kind == "journal"
            && row["origins"].as_array().is_some_and(|origins| {
                origins
                    .iter()
                    .any(|o| o["name_evidence"] == "possible_person")
            })
        {
            scope = Some(true);
            if row["status"] == "resolved" {
                answer = row["resolved_entity_id"]
                    .as_str()
                    .filter(|id| !id.is_empty())
                    .map(|id| (id, &row["origins"]));
            }
        }
    }
    let answered = |id: &str| entity::ActivityName {
        entity_id: standing_for(journal, id).filter(|id| live.is_named_person(id)),
        answered: true,
    };
    if people.is_empty() {
        let Some((id, origins)) = answer else {
            return Ok(None);
        };
        // An answer that this name is a place says nothing of a person.
        if standing_for(journal, id).is_some_and(|id| live.is_place(&id)) {
            return Ok(None);
        }
        // An answer is about the activities that asked. Someone else saved since
        // under exactly this name is who later ones mean.
        let mut asking = origin.clone();
        asking["name_evidence"] = json!("possible_person");
        let asked_here = origins
            .as_array()
            .is_some_and(|origins| origins.contains(&asking));
        let holds = asked_here
            || !entity::load_all_journal_entities(journal)
                .map_err(|error| error.to_string())?
                .iter()
                .filter(|other| other.id != id && live.is_named_person(&other.id))
                .map(entity::JournalEntity::resolution_entity)
                .any(|other| {
                    std::iter::once(&other.name)
                        .chain(&other.aka)
                        .any(|written| {
                            solstone_core_entity_matching::normalize_resolution_query(written)
                                == key
                        })
                });
        return Ok(holds.then(|| answered(id)));
    }
    let meta = people
        .iter()
        .map(|_| solstone_core_entity_matching::PoliteCandidateMeta::person(false))
        .collect::<Vec<_>>();
    // An answer that this name is a place says nothing of a person.
    let asked = solstone_core_entity_matching::NameOf::PERSON.as_written();
    let journal_question = if let Some(chosen) = scope {
        chosen
    } else {
        let links = entity::facet_links::LinkDirs::for_facet(journal, facet);
        let mut outside = false;
        for id in people.iter().filter_map(|p| p.id.as_deref()) {
            if !links
                .find(id)
                .map_err(|e| e.to_string())?
                .is_some_and(|link| !link.detached())
            {
                outside = true;
                break;
            }
        }
        outside
    };
    if journal_question {
        let result = match entity::record_entity_resolution_with_polite_meta(
            journal,
            name,
            &people,
            &meta,
            None,
            asked,
            json!({"kind":"journal"}),
            origin.clone(),
            90.,
            false,
        ) {
            Err(
                entity::EntityResolutionError::ResolvedChoiceEntityAbsent { entity_id, .. }
                | entity::EntityResolutionError::ResolvedChoiceEntityBlocked { entity_id, .. },
            ) => return Ok(Some(answered(&entity_id))),
            result => result.map_err(|e| e.to_string())?,
        };
        return Ok(Some(entity::ActivityName {
            entity_id: result.entity_index.and_then(|i| people[i].id.clone()),
            answered: result.outcome == entity::EntityResolutionOutcome::Resolved
                && result.tier.is_none(),
        }));
    }
    entity::activity_name_with_polite_meta(
        journal,
        name,
        &people,
        &meta,
        None,
        asked,
        facet,
        origin.clone(),
        90.,
    )
    .map(Some)
    .map_err(|e| e.to_string())
}

/// Who an answer's entity is now: itself, or who it was merged into. `None` when it
/// was deleted, or when that can't be read.
fn standing_for(journal: &std::path::Path, answer: &str) -> Option<String> {
    let mut current = answer.to_owned();
    for _ in 0..16 {
        match solstone_core_entity::retired_state(journal, &current) {
            Ok(None) => return Some(current),
            Ok(Some(solstone_core_entity::RetiredState::Merged { successor })) => {
                current = successor;
            }
            Ok(Some(solstone_core_entity::RetiredState::Deleted)) | Err(_) => return None,
        }
    }
    None
}

#[derive(Default)]
struct MeetingRoster {
    has_meeting_frames: bool,
    participants: Vec<String>,
    calendar: Vec<solstone_core_facets::InvitedPerson>,
}

fn meeting_roster(
    journal: &std::path::Path,
    day: &str,
    segments: &[&str],
    stream: Option<&str>,
    stored: &Map<String, Value>,
) -> MeetingRoster {
    use solstone_core_format::content::{
        FileFormat, RawPerceptFamily, SegmentReader, segment_file_offers,
    };

    let mut roster = MeetingRoster::default();
    for segment in segments {
        let Some(directory) = find_segment_dir(journal, day, segment, stream) else {
            continue;
        };
        let Ok(entries) = fs::read_dir(&directory) else {
            continue;
        };
        let mut screen_files = entries
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| {
                segment_file_offers(name, SegmentReader::Talents, Default::default())
                    .iter()
                    .any(|offer| offer.format == FileFormat::Raw(RawPerceptFamily::RawScreen))
            })
            .collect::<Vec<_>>();
        screen_files.sort();
        for file_name in screen_files {
            let Ok(text) = fs::read_to_string(directory.join(file_name)) else {
                continue;
            };
            for line in text.lines() {
                let Ok(row) = serde_json::from_str::<Value>(line.trim()) else {
                    continue;
                };
                let Some(meeting) = row.pointer("/content/meeting").and_then(Value::as_object)
                else {
                    continue;
                };
                roster.has_meeting_frames = true;
                if let Some(participants) = meeting.get("participants").and_then(Value::as_array) {
                    for participant in participants {
                        let maybe_name = participant.as_str().or_else(|| {
                            participant
                                .as_object()
                                .and_then(|obj| obj.get("name"))
                                .and_then(Value::as_str)
                        });
                        if let Some(name) = maybe_name.map(str::trim).filter(|s| !s.is_empty()) {
                            roster.participants.push(name.to_owned());
                        }
                    }
                }
                if let Some(presenter) = meeting
                    .get("screen_share")
                    .and_then(Value::as_object)
                    .and_then(|share| share.get("presenter"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    roster.participants.push(presenter.to_owned());
                }
            }
        }
    }
    if let Some(span) = solstone_core_facets::activity_span(stored) {
        let calendar = solstone_core_facets::calendar_on_day(journal, day);
        for event in calendar
            .into_iter()
            .filter(|event| event.scheduled_during(day, span))
        {
            roster.calendar.extend(event.people);
        }
    }
    roster
}

impl MeetingRoster {
    fn corroborates(
        &self,
        name: &str,
        entity_id: Option<&str>,
        people: &[solstone_core_entity::EntityResolutionEntity],
    ) -> bool {
        let resolved_person =
            entity_id.and_then(|id| people.iter().find(|p| p.id.as_deref() == Some(id)));
        // When the entry is already resolved to a known live person, match calendar
        // invitees strictly by entity_id so a same-first-name off-roster person
        // (e.g. Alex Rivera) cannot inherit corroboration from an invited Alex Chen.
        if self.calendar.iter().any(|invited| {
            if let Some(id) = entity_id
                && resolved_person.is_some()
            {
                id == invited.entity_id.as_str()
            } else {
                entity_id == Some(invited.entity_id.as_str())
                    || roster_name_matches(&invited.name, name)
            }
        }) {
            return true;
        }
        let mut candidates: Vec<&str> = Vec::new();
        if let Some(person) = resolved_person {
            // Avoid matching bare first-name labels against another person's full call
            // tile when the resolved person already carries a fuller multi-word name.
            let raw_is_single_word = name.split_whitespace().count() <= 1;
            let person_is_multi_word = person.name.split_whitespace().count() >= 2;
            if !(raw_is_single_word && person_is_multi_word) && !name.trim().is_empty() {
                candidates.push(name);
            }
            if !person.name.is_empty() {
                candidates.push(&person.name);
            }
            for aka in &person.aka {
                if !aka.is_empty() {
                    candidates.push(aka);
                }
            }
            for email in &person.emails {
                if !email.is_empty() {
                    candidates.push(email);
                }
            }
        } else {
            candidates.push(name);
        }
        self.participants.iter().any(|tile| {
            let base = strip_tile_qualifier(tile);
            candidates.iter().any(|candidate| {
                roster_name_matches(tile, candidate)
                    || (!base.is_empty() && roster_name_matches(base, candidate))
            })
        })
    }
}

fn is_known_non_person_name(
    journal_entities: &[solstone_core_entity::JournalEntity],
    people: &[solstone_core_entity::EntityResolutionEntity],
    name: &str,
) -> bool {
    let folded = crate::fold_name(name);
    if folded.is_empty() {
        return false;
    }
    let matches_person = people.iter().any(|person| {
        crate::fold_name(&person.name) == folded
            || person.aka.iter().any(|aka| crate::fold_name(aka) == folded)
    });
    if matches_person {
        return false;
    }
    journal_entities.iter().any(|entity| {
        if solstone_core_entity::is_admissible_person(entity) {
            return false;
        }
        let Some(obj) = entity.value.as_object() else {
            return false;
        };
        obj.get("name")
            .and_then(Value::as_str)
            .is_some_and(|n| crate::fold_name(n) == folded)
            || obj
                .get("aka")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|aka| crate::fold_name(aka) == folded)
    })
}

fn strip_tile_qualifier(tile: &str) -> &str {
    let tile = tile.trim();
    let end = tile
        .find(['(', '['])
        .into_iter()
        .chain(tile.find(" - "))
        .chain(tile.find(" | "))
        .chain(tile.find(" · "))
        .min()
        .unwrap_or(tile.len());
    tile[..end].trim()
}

fn cleaned_words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|word| {
            word.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|word| !word.is_empty())
        .collect()
}

fn roster_name_matches(roster_name: &str, candidate: &str) -> bool {
    same_person_as_written(roster_name, candidate)
        || crate::possible_names::retrieval::near_spelling(roster_name, candidate)
}

/// Whether two names are one person's by their words alone: the same name, a
/// first name standing for the full one, or the last name cut to an initial.
fn same_person_as_written(roster_name: &str, candidate: &str) -> bool {
    if same_name(roster_name, candidate) {
        return true;
    }
    let left = cleaned_words(roster_name);
    let right = cleaned_words(candidate);
    if left.is_empty() || right.is_empty() {
        return false;
    }
    if left == right {
        return true;
    }
    if left.len() == 1 && right.len() >= 2 {
        return left[0].chars().count() >= 3 && left[0] == right[0];
    }
    if right.len() == 1 && left.len() >= 2 {
        return right[0].chars().count() >= 3 && right[0] == left[0];
    }
    if left.len() >= 2 && right.len() >= 2 && left[0] == right[0] {
        let left_tail = left.last().expect("len >= 2");
        let right_tail = right.last().expect("len >= 2");
        if left_tail == right_tail
            || (left_tail.chars().count() == 1 && right_tail.starts_with(left_tail.as_str()))
            || (right_tail.chars().count() == 1 && left_tail.starts_with(right_tail.as_str()))
        {
            return true;
        }
    }
    false
}

use solstone_core_format::content::read_from_exchange;
/// What the history fill-in writes as the context of a correspondent it read
/// from an exchange's own record of who wrote to whom. A `corresponded` row
/// carrying one of these is that reading, and no talent's judgement.
pub use solstone_core_format::content::{
    EXCHANGE_ANSWERED_CONTEXT, EXCHANGE_RECIPIENT_CONTEXT, EXCHANGE_SENDER_CONTEXT,
};

/// Whether a correspondent an exchange names and a name the talent gave are
/// one person: the same name however it is written, or the short and long
/// form of one first name before the same last name.
///
/// A short form is a first name cut by three letters or more (Chris for
/// Christopher, Sam for Samuel). A name one or two letters longer is far more
/// often another name (Dan and Dana, Paul and Paula) than a longer form, and
/// for the same reason a near spelling is no match here: both names were
/// read from text, not heard.
pub fn same_correspondent(exchange_name: &str, given_name: &str) -> bool {
    if same_person_as_written(exchange_name, given_name) {
        return true;
    }
    let (left, right) = (cleaned_words(exchange_name), cleaned_words(given_name));
    let short_for = |short: &str, long: &str| {
        let cut = long.chars().count().saturating_sub(short.chars().count());
        short.chars().count() >= 3 && cut >= 3 && long.starts_with(short)
    };
    left.len() >= 2
        && right.len() >= 2
        && left.last() == right.last()
        && (short_for(&left[0], &right[0]) || short_for(&right[0], &left[0]))
}

fn participation_role_rank(role: Option<&str>) -> u8 {
    match role {
        Some("organizer" | "attendee") => 5,
        Some("heard") => 4,
        Some("corresponded") => 3,
        Some("visible") => 2,
        Some("mentioned") => 1,
        _ => 0,
    }
}

fn entry_entity_id(entry: &Map<String, Value>) -> Option<&str> {
    entry
        .get("entity_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
}

fn merge_participation_entry(surviving: &mut Map<String, Value>, incoming: &Map<String, Value>) {
    let surviving_name = surviving
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    let incoming_name = incoming
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    let surviving_words = surviving_name.split_whitespace().count();
    let incoming_words = incoming_name.split_whitespace().count();
    if incoming_words > surviving_words
        || (incoming_words == surviving_words && incoming_name.len() > surviving_name.len())
    {
        surviving.insert("name".to_owned(), Value::String(incoming_name.to_owned()));
    }
    if entry_entity_id(surviving).is_none()
        && let Some(id) = entry_entity_id(incoming)
    {
        surviving.insert("entity_id".to_owned(), Value::String(id.to_owned()));
    }
    let surviving_rank = participation_role_rank(surviving.get("role").and_then(Value::as_str));
    let incoming_rank = participation_role_rank(incoming.get("role").and_then(Value::as_str));
    if incoming_rank > surviving_rank {
        if let Some(role) = incoming.get("role").cloned() {
            surviving.insert("role".to_owned(), role);
        }
        if let Some(source) = incoming
            .get("source")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            surviving.insert("source".to_owned(), Value::String(source.to_owned()));
        }
    }
    let surviving_context_empty = surviving
        .get("context")
        .and_then(Value::as_str)
        .is_none_or(|s| s.trim().is_empty());
    if surviving_context_empty
        && let Some(context) = incoming
            .get("context")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
    {
        surviving.insert("context".to_owned(), Value::String(context.to_owned()));
    }
    if let Some(in_conf) = incoming
        .get("confidence")
        .and_then(Value::as_f64)
        .filter(|c| c.is_finite())
    {
        let keep_in = surviving
            .get("confidence")
            .and_then(Value::as_f64)
            .filter(|c| c.is_finite())
            .is_none_or(|cur| in_conf > cur);
        if keep_in && let Some(num) = incoming.get("confidence").cloned() {
            surviving.insert("confidence".to_owned(), num);
        }
    }
}

/// Deduplicate an activity's participation list by `entity_id`, exact folded
/// name (without conflicting ids), and unambiguous `first_name -> full_name`
/// prefix, keeping the highest role rank and non-empty `context`.
fn dedupe_participation(entries: Vec<Map<String, Value>>) -> Vec<Map<String, Value>> {
    let mut pass1: Vec<Map<String, Value>> = Vec::with_capacity(entries.len());
    for entry in entries {
        let incoming_id = entry_entity_id(&entry).map(str::to_owned);
        let incoming_name = crate::fold_name(
            entry
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        );
        let existing_idx = if let Some(ref id) = incoming_id {
            pass1
                .iter()
                .position(|cur| entry_entity_id(cur) == Some(id.as_str()))
        } else {
            None
        }
        .or_else(|| {
            if incoming_name.is_empty() {
                return None;
            }
            pass1.iter().position(|cur| {
                let cur_name =
                    crate::fold_name(cur.get("name").and_then(Value::as_str).unwrap_or_default());
                if cur_name != incoming_name {
                    return false;
                }
                match (entry_entity_id(cur), incoming_id.as_deref()) {
                    (Some(a), Some(b)) => a == b,
                    _ => true,
                }
            })
        });
        if let Some(idx) = existing_idx {
            merge_participation_entry(&mut pass1[idx], &entry);
        } else {
            pass1.push(entry);
        }
    }

    // Pass 2: collapse unambiguous single-word first-name rows into the sole
    // matching multi-word entry when neither side is ambiguous and their
    // entity_ids do not conflict.
    let mut multi_by_first: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut single_by_first: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (idx, entry) in pass1.iter().enumerate() {
        let name = entry
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if solstone_core_speaker_resolve::activity_reresolution::speaker_number(name).is_some() {
            continue;
        }
        let words = cleaned_words(name);
        if words.len() >= 2 && words[0].chars().count() >= 2 {
            multi_by_first
                .entry(words[0].clone())
                .or_default()
                .push(idx);
        } else if words.len() == 1 && words[0].chars().count() >= 2 {
            single_by_first
                .entry(words[0].clone())
                .or_default()
                .push(idx);
        }
    }
    let mut dropped = vec![false; pass1.len()];
    let mut merges: Vec<(usize, usize)> = Vec::new();
    for (first, sources) in single_by_first {
        if sources.len() != 1 {
            continue;
        }
        let Some(targets) = multi_by_first.get(&first) else {
            continue;
        };
        if targets.len() != 1 {
            continue;
        }
        let idx = sources[0];
        let target_idx = targets[0];
        let compatible_ids = match (
            entry_entity_id(&pass1[target_idx]),
            entry_entity_id(&pass1[idx]),
        ) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        };
        if compatible_ids {
            merges.push((target_idx, idx));
            dropped[idx] = true;
        }
    }
    for (target_idx, src_idx) in merges {
        let incoming = pass1[src_idx].clone();
        merge_participation_entry(&mut pass1[target_idx], &incoming);
    }
    pass1
        .into_iter()
        .enumerate()
        .filter_map(|(idx, entry)| (!dropped[idx]).then_some(entry))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use serde_json::json;

    use super::*;

    const DAY: &str = "20260101";
    const FACET: &str = "work";
    const SEGMENT: &str = "090000_60";

    fn activity() -> Map<String, Value> {
        json!({"id":"activity","segments":[SEGMENT]})
            .as_object()
            .expect("activity is an object")
            .clone()
    }

    fn write_json(path: &Path, value: Value) {
        fs::create_dir_all(path.parent().expect("fixture path has a parent"))
            .expect("fixture parent");
        fs::write(path, value.to_string()).expect("fixture JSON");
    }

    fn write_entity(root: &Path, id: &str, name: &str, entity_type: &str) {
        write_json(
            &root.join(format!("entities/{id}/entity.json")),
            json!({"id":id,"name":name,"type":entity_type}),
        );
    }

    fn write_participation_fixture(root: &Path, labels: Value, speakers: Value) {
        solstone_core_facets::create_facet(root, FACET, "Work", "", "", "", None).unwrap();
        write_entity(root, "person", "Ada Lovelace", "Person");
        write_entity(root, "tool", "Deploy Bot", "Tool");
        write_entity(root, "project", "Atlas", "Project");
        let detected = [
            json!({"id":"person","name":"Ada Lovelace","type":"Person"}),
            json!({"id":"tool","name":"Deploy Bot","type":"Tool"}),
            json!({"id":"project","name":"Atlas","type":"Project"}),
        ]
        .into_iter()
        .map(|entry| entry.to_string())
        .collect::<Vec<_>>()
        .join("\n");
        let detected_path = root.join(format!("facets/{FACET}/entities/{DAY}.jsonl"));
        fs::create_dir_all(detected_path.parent().expect("detected parent"))
            .expect("detected directory");
        fs::write(detected_path, format!("{detected}\n")).expect("detected entities");
        let activity_path = root.join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        fs::create_dir_all(activity_path.parent().expect("activity parent"))
            .expect("activity directory");
        let activity_line = json!({"id":"activity","segments":[SEGMENT]}).to_string();
        fs::write(activity_path, format!("{activity_line}\n")).expect("activity");
        let talents = root.join(format!("chronicle/{DAY}/{SEGMENT}/talents"));
        fs::create_dir_all(&talents).expect("talents directory");
        write_json(
            talents.join("sense.json").as_path(),
            json!({"meeting_detected":true}),
        );
        write_json(talents.join("speaker_labels.json").as_path(), labels);
        write_json(talents.join("speakers.json").as_path(), speakers);
    }

    fn apply(root: &Path, entry: Value) -> Value {
        apply_result(
            root,
            &json!({"participation":[entry]}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root, FACET).unwrap(),
            DAY,
            &activity(),
        )
        .expect("participation applies");
        let activity_path = root.join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let activity: Value = serde_json::from_str(
            fs::read_to_string(activity_path)
                .expect("activity reads")
                .lines()
                .next()
                .expect("activity row"),
        )
        .expect("activity parses");
        activity["participation"][0].clone()
    }

    #[test]
    fn partial_participation_replacement_preserves_independent_story_marker() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!({}));
        let path = root
            .path()
            .join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let mut row = activity();
        row.insert(
            "story".into(),
            json!({"body":"Saved story","partial_input":{"dropped_entries":8}}),
        );
        fs::write(&path, format!("{}\n", Value::Object(row.clone()))).unwrap();
        let original = row.clone();
        for clipped in [true, false, true] {
            let mut output = json!({"participation":[]});
            if clipped {
                output["partial_input"] = json!({"dropped_entries":2});
            }
            apply_result(
                root.path(),
                &output.to_string(),
                FACET,
                &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
                DAY,
                &original,
            )
            .unwrap();
            row = serde_json::from_str(fs::read_to_string(&path).unwrap().lines().next().unwrap())
                .unwrap();
            assert_eq!(row["story"]["partial_input"]["dropped_entries"], 8);
            assert_eq!(
                row.get("participation_partial_input")
                    .is_some_and(Value::is_object),
                clipped
            );
        }
    }

    #[test]
    fn participation_never_lists_the_owner() {
        let root = tempfile::tempdir().expect("tempdir");
        write_participation_fixture(root.path(), json!({}), json!({}));
        write_json(
            &root.path().join("config/journal.json"),
            json!({"identity":{"name":"Jordan Rivers","preferred":"Jordan"}}),
        );
        write_json(
            &root.path().join("entities/jordan/entity.json"),
            json!({"id":"jordan","name":"Jordan Rivers","aka":["J. Rivers"],"type":"Person","is_principal":true}),
        );
        let detected = root
            .path()
            .join(format!("facets/{FACET}/entities/{DAY}.jsonl"));
        let mut rows = fs::read_to_string(&detected).expect("detected entities");
        rows.push_str(&format!(
            "{}\n",
            json!({"id":"jordan","name":"Jordan Rivers","type":"Person"})
        ));
        fs::write(&detected, rows).expect("detected entities");
        let entry = |name: &str| json!({"name":name,"role":"mentioned","source":"screen","confidence":0.5,"context":"","entity_id":null});
        apply_result(
            root.path(),
            &json!({"participation":[entry("you"), entry("Jordan"), entry("Jordan Rivers"), entry("Ada Lovelace")]})
                .to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
            DAY,
            &activity(),
        )
        .expect("participation applies");
        let activity_path = root
            .path()
            .join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let activity: Value = serde_json::from_str(
            fs::read_to_string(activity_path)
                .expect("activity reads")
                .lines()
                .next()
                .expect("activity row"),
        )
        .expect("activity parses");
        let names = activity["participation"]
            .as_array()
            .expect("participation")
            .iter()
            .map(|entry| entry["name"].as_str().unwrap_or_default())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Ada Lovelace"]);
    }

    /// Grace Hopper is a known person the day's text never detected; Grace
    /// Kelly and Grace Jones are two known people one first name fits.
    fn write_known_people(root: &Path) {
        write_participation_fixture(root, json!({}), json!({}));
        write_json(
            &root.join("entities/grace_hopper/entity.json"),
            json!({"id":"grace_hopper","name":"Grace Hopper","aka":["Amazing Grace Hopper"],"type":"Person"}),
        );
        write_entity(root, "grace_kelly", "Grace Kelly", "Person");
        write_entity(root, "grace", "Grace", "Person");
    }

    fn mentioned(name: &str) -> Value {
        json!({"name":name,"role":"mentioned","source":"transcript","confidence":0.5,"context":"","entity_id":null})
    }

    #[test]
    fn a_detected_spelling_needs_confirmation_before_it_joins_a_person() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        write_participation_fixture(root, json!({}), json!({}));
        let save = |id: &str, name: &str| {
            write_entity(root, id, name, "Person");
            solstone_core_facets::save_facet_entity_link(root, FACET, id, id, &Map::new()).unwrap();
        };
        save("ngo_hanh", "Ngô Hạnh");
        // A saved person from before the type field existed can be
        // confirmed by name without admitting them as a voice match.
        write_json(
            &root.join("entities/ngo_hanh/entity.json"),
            json!({"id":"ngo_hanh","name":"Ngô Hạnh"}),
        );
        let name = "Ngô Hanh";
        solstone_core_facets::upsert_detection_segment(
            root,
            FACET,
            DAY,
            SEGMENT,
            &[solstone_core_facets::DetectedEntityInput {
                entity_type: "Person".into(),
                name: name.into(),
                description: "On the list".into(),
            }],
        )
        .unwrap();
        let first = apply(root, mentioned(name));
        assert_eq!(first["name"], name);
        assert_eq!(first["entity_id"], Value::Null);
        use solstone_core_entity as entity;
        let rows = entity::read_ambiguities(root, entity::MalformedPolicy::Raise).unwrap();
        let question = rows.iter().find(|r| r["original_query"] == name).unwrap();
        assert_eq!(question["status"], "open");
        assert!(question["review"]["suppression"].is_null());
        assert_eq!(question["ranked_candidates"][0]["id"], "ngo_hanh");
        entity::record_ambiguity_choice(
            root,
            &entity::AmbiguityChoiceRequest {
                scope: question["scope"].clone(),
                query: name.into(),
                entity_id: "ngo_hanh".into(),
                origin: None,
            },
            &[entity::AmbiguityChoiceEntity {
                id: "ngo_hanh".into(),
                blocked: false,
            }],
        )
        .unwrap();
        judge_again(
            root,
            FACET,
            DAY,
            "activity",
            "ngô hanh",
            &["ngo_hanh"],
            &[],
            &LoggedOutputs::read(root),
        )
        .unwrap();
        assert_eq!(
            stored_record(root)["participation"][0]["entity_id"],
            "ngo_hanh"
        );
        save("ngo_hanh_2", name);
        assert_eq!(apply(root, mentioned(name))["entity_id"], "ngo_hanh");
        // Manual activities and story relations pass only the current
        // day's detections, sometimes none. Never reuse the stale answer.
        for lane in ["apps.activities.create", "talent.story"] {
            let hit = entity::activity_name_with_polite_meta(
                root,
                name,
                &[],
                &[],
                None,
                solstone_core_entity_matching::NameOf::PERSON,
                FACET,
                json!({"lane":lane,"facet":FACET,"record_id":"later"}),
                90.,
            )
            .unwrap();
            assert_eq!(hit, entity::ActivityName::default());
            let old = entity::load_all_journal_entities(root)
                .unwrap()
                .into_iter()
                .find(|p| p.id == "ngo_hanh")
                .unwrap()
                .resolution_entity();
            for _ in 0..2 {
                let hit = entity::activity_name_with_polite_meta(
                    root,
                    name,
                    std::slice::from_ref(&old),
                    &[solstone_core_entity_matching::PoliteCandidateMeta::person(
                        false,
                    )],
                    None,
                    solstone_core_entity_matching::NameOf::PERSON,
                    FACET,
                    json!({"lane":lane,"facet":FACET,"record_id":"later"}),
                    90.,
                )
                .unwrap();
                assert_eq!(hit, entity::ActivityName::default());
            }
        }
        let next = "20260202";
        fs::write(
            root.join(format!("facets/{FACET}/activities/{next}.jsonl")),
            format!("{}\n", json!({"id":"activity","segments":[SEGMENT]})),
        )
        .unwrap();
        apply_result(
            root,
            &json!({"participation":[mentioned(name)]}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root, FACET).unwrap(),
            next,
            &activity(),
        )
        .unwrap();
        let new_record = solstone_core_facets::get_activity_record(root, FACET, next, "activity")
            .unwrap()
            .unwrap();
        assert_eq!(new_record["participation"][0]["entity_id"], "ngo_hanh_2");
    }

    #[test]
    fn a_known_full_name_the_day_never_detected_links_to_that_person() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_known_people(root.path());

        assert_eq!(
            apply(root.path(), mentioned("grace hopper"))["entity_id"],
            "grace_hopper"
        );
        assert_eq!(
            apply(root.path(), mentioned("Amazing Grace Hopper"))["entity_id"],
            "grace_hopper"
        );
    }

    #[test]
    fn a_first_name_alone_or_a_near_spelling_never_links_to_a_known_person() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_known_people(root.path());

        // One known person is named exactly "Grace", and still a first name
        // alone names no one.
        assert_eq!(
            apply(root.path(), mentioned("Grace"))["entity_id"],
            Value::Null
        );
        assert_eq!(
            apply(root.path(), mentioned("Grace Hoppper"))["entity_id"],
            Value::Null
        );
        assert_eq!(
            apply(root.path(), mentioned("Grace K"))["entity_id"],
            Value::Null
        );
    }

    #[test]
    fn a_full_name_two_known_people_answer_to_links_to_neither() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_known_people(root.path());
        write_json(
            &root.path().join("entities/grace_hopper_2/entity.json"),
            json!({"id":"grace_hopper_2","name":"Rear Admiral Hopper","aka":["Grace Hopper"],"type":"Person"}),
        );

        assert_eq!(
            apply(root.path(), mentioned("Grace Hopper"))["entity_id"],
            Value::Null
        );
    }

    #[test]
    fn a_misheard_form_of_the_owners_name_is_the_owner_and_never_listed() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({}), json!({}));
        write_principal(root.path(), "owner", "Mara Vandusen");
        write_entity(root.path(), "dana_vandenberg", "Dana Vandenberg", "Person");
        let entries = [
            "Van Doosen",
            "Mara Vanduson",
            "Vandusen",
            "Dana Vandenberg",
            "Vandersloot",
        ]
        .into_iter()
        .map(mentioned)
        .collect::<Vec<_>>();
        apply_result(
            root.path(),
            &json!({"participation":entries}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
            DAY,
            &activity(),
        )
        .expect("participation applies");
        let activity: Value = serde_json::from_str(
            fs::read_to_string(
                root.path()
                    .join(format!("facets/{FACET}/activities/{DAY}.jsonl")),
            )
            .expect("activity reads")
            .lines()
            .next()
            .expect("activity row"),
        )
        .expect("activity parses");
        let names = activity["participation"]
            .as_array()
            .expect("participation")
            .iter()
            .map(|entry| entry["name"].as_str().unwrap_or_default())
            .collect::<Vec<_>>();
        assert_eq!(names, ["Dana Vandenberg", "Vandersloot"]);
    }

    #[test]
    fn a_common_surname_or_a_one_word_near_name_is_never_taken_for_the_owner() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({}), json!({}));
        write_json(
            &root.path().join("config/journal.json"),
            json!({"identity":{"name":"Mattias Miller","preferred":"Matt","aliases":["Mattias"]}}),
        );
        write_json(
            &root.path().join("entities/owner/entity.json"),
            json!({"id":"owner","name":"Mattias Miller","type":"Person","is_principal":true}),
        );
        for name in ["Miller", "Matthias", "Matthias Ashby"] {
            assert_eq!(apply(root.path(), mentioned(name))["name"], name);
        }
        let entries = ["Matthias Miller", "Ada Lovelace"].map(mentioned);
        apply_result(
            root.path(),
            &json!({"participation":entries}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
            DAY,
            &activity(),
        )
        .expect("participation applies");
        let activity: Value = serde_json::from_str(
            fs::read_to_string(
                root.path()
                    .join(format!("facets/{FACET}/activities/{DAY}.jsonl")),
            )
            .expect("activity reads")
            .lines()
            .next()
            .expect("activity row"),
        )
        .expect("activity parses");
        assert_eq!(activity["participation"].as_array().map(Vec::len), Some(1));
        assert_eq!(activity["participation"][0]["name"], "Ada Lovelace");
    }

    #[test]
    fn missing_segment_resolution_is_non_creating() {
        // Derived from solstone/talent/participation.py:24-30 and
        // solstone/think/cluster.py:749-764; Python is not runnable here.
        let root = tempfile::tempdir().unwrap();
        assert!(find_segment_dir(root.path(), "20260101", "090000_60", None).is_none());
        assert!(!root.path().join("chronicle/20260101").exists());
    }

    fn write_transcript(root: &Path, sentences: &[&str]) {
        let mut text = json!({"raw":"fixture"}).to_string() + "\n";
        for sentence in sentences {
            text += &(json!({"start":"00:00:01","text":sentence}).to_string() + "\n");
        }
        fs::write(
            root.join(format!("chronicle/{DAY}/{SEGMENT}/audio.jsonl")),
            text,
        )
        .expect("transcript");
    }

    #[test]
    fn a_person_who_introduces_themselves_stays_an_attendee_without_a_label() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_transcript(
            root.path(),
            &["Hi everyone.", "My name is Ada, I run the lab."],
        );

        let entry = apply(
            root.path(),
            json!({"name":"Ada Lovelace","role":"attendee","source":"voice"}),
        );

        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["role"], "attendee");
    }

    #[test]
    fn without_an_introduction_or_a_label_a_voice_attendee_is_still_demoted() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_transcript(
            root.path(),
            &["Ada said she would send it.", "This is Atlas."],
        );

        let person = apply(
            root.path(),
            json!({"name":"Ada Lovelace","role":"attendee","source":"voice"}),
        );
        assert_eq!(person["role"], "mentioned");
        // Only a person is kept by an introduction, never a project.
        let project = apply(
            root.path(),
            json!({"name":"Atlas","role":"attendee","source":"voice"}),
        );
        assert_eq!(project["role"], "mentioned");
    }

    /// Two admitted people answer to "Alex"; only `detected` reached the day's
    /// detected entities.
    fn write_alex_fixture(root: &Path, detected: &[&str], labels: Value, speakers: Value) {
        write_participation_fixture(root, labels, speakers);
        let people = [
            json!({"id":"alex-stone","name":"Alex Stone","aka":["Alex"],"type":"Person"}),
            json!({"id":"alex-reed","name":"Alex Reed","aka":["Alex"],"type":"Person"}),
        ];
        let detected_path = root.join(format!("facets/{FACET}/entities/{DAY}.jsonl"));
        let mut rows = fs::read_to_string(&detected_path).expect("detected entities");
        for person in people {
            let id = person["id"].as_str().expect("fixture id");
            write_json(
                &root.join(format!("entities/{id}/entity.json")),
                person.clone(),
            );
            if detected.contains(&id) {
                rows.push_str(&format!("{person}\n"));
            }
        }
        fs::write(detected_path, rows).expect("detected entities");
    }

    fn alex_stone() -> Value {
        json!({"name":"Alex Stone","role":"attendee","source":"voice"})
    }

    #[test]
    fn a_first_name_two_people_share_does_not_make_either_an_attendee() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            root.path(),
            &["alex-stone", "alex-reed"],
            json!({"labels":[]}),
            json!(["Alex"]),
        );
        write_transcript(
            root.path(),
            &["I am Alex. My surname is not stated in this recording."],
        );

        let entry = apply(root.path(), alex_stone());

        assert_eq!(entry["entity_id"], "alex-stone");
        assert_eq!(entry["role"], "mentioned");
    }

    /// The case an owner meets in their first weeks: a meeting hears "Ada",
    /// the journal asks whether that is Ada Lovelace, and the owner says yes.
    #[test]
    fn an_owners_answer_puts_the_heard_name_on_the_person_and_keeps_them_attending() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!(["Ada"]));
        // The day's text named only "Ada", so that is all it detected.
        fs::write(
            root.path()
                .join(format!("facets/{FACET}/entities/{DAY}.jsonl")),
            format!("{}\n", json!({"id":"ada","name":"Ada","type":"Person"})),
        )
        .expect("detected entities");
        let heard = json!({"name":"Ada","role":"attendee","source":"voice"});

        let before = apply(root.path(), heard.clone());
        assert_eq!(before["entity_id"], "ada");
        assert_eq!(before["role"], "mentioned");

        solstone_core_entity::record_ambiguity_choice(
            root.path(),
            &solstone_core_entity::AmbiguityChoiceRequest {
                scope: json!({"kind":"facet","facet":FACET}),
                query: "Ada".to_owned(),
                entity_id: "person".to_owned(),
                origin: None,
            },
            &[solstone_core_entity::AmbiguityChoiceEntity {
                id: "person".to_owned(),
                blocked: false,
            }],
        )
        .expect("the journal asked, so the owner can answer");

        let after = apply(root.path(), heard);
        assert_eq!(after["entity_id"], "person");
        assert_eq!(after["role"], "attendee");
    }

    /// A meeting that heard "Ada" on a day whose text detected only that, as
    /// it stands once Participation has run: Ada is listed, not attending.
    fn heard_ada(root: &Path) {
        write_participation_fixture(root, json!({"labels":[]}), json!(["Ada"]));
        fs::write(
            root.join(format!("facets/{FACET}/entities/{DAY}.jsonl")),
            format!("{}\n", json!({"id":"ada","name":"Ada","type":"Person"})),
        )
        .expect("detected entities");
        let entry = apply(
            root,
            json!({"name":"Ada","role":"attendee","source":"voice"}),
        );
        assert_eq!(entry["entity_id"], "ada");
        assert_eq!(entry["role"], "mentioned");
    }

    fn answer_ada(root: &Path, entity: &str) {
        solstone_core_entity::record_ambiguity_choice(
            root,
            &solstone_core_entity::AmbiguityChoiceRequest {
                scope: json!({"kind":"facet","facet":FACET}),
                query: "Ada".to_owned(),
                entity_id: entity.to_owned(),
                origin: None,
            },
            &[solstone_core_entity::AmbiguityChoiceEntity {
                id: entity.to_owned(),
                blocked: false,
            }],
        )
        .expect("the journal asked, so the owner can answer");
    }

    fn stored_record(root: &Path) -> Map<String, Value> {
        solstone_core_facets::get_activity_record(root, FACET, DAY, "activity")
            .expect("record reads")
            .expect("record exists")
    }

    /// Rewrite the one stored record, as an older journal, another writer or
    /// the owner left it.
    fn rewrite_record(root: &Path, change: impl FnOnce(&mut Map<String, Value>)) {
        let path = root.join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let mut record: Map<String, Value> =
            serde_json::from_str(fs::read_to_string(&path).unwrap().lines().next().unwrap())
                .unwrap();
        change(&mut record);
        fs::write(path, format!("{}\n", Value::Object(record))).unwrap();
    }

    fn judged(root: &Path) -> Rejudged {
        judge_again(
            root,
            FACET,
            DAY,
            "activity",
            "ada",
            &["person", "other"],
            &[],
            &LoggedOutputs::read(root),
        )
        .expect("judged again")
    }

    fn edits(root: &Path) -> usize {
        stored_record(root)["edits"].as_array().map_or(0, Vec::len)
    }

    #[test]
    fn a_past_meeting_follows_the_owners_answer_and_follows_it_back() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        write_entity(root, "other", "Ada Byron", "Person");
        // Nothing has changed yet, so judging again writes nothing.
        let before = edits(root);
        assert_eq!(judged(root), Rejudged::Same);
        assert_eq!(edits(root), before);

        answer_ada(root, "person");
        assert_eq!(judged(root), Rejudged::Changed);
        let entry = stored_record(root)["participation"][0].clone();
        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["role"], "attendee");
        assert_eq!(edits(root), before + 1);
        assert_eq!(judged(root), Rejudged::Same);
        assert_eq!(edits(root), before + 1);

        // The owner says it was someone else after all. The meeting moves to
        // them, with no run log to read: the record kept what the talent said.
        answer_ada(root, "other");
        assert_eq!(judged(root), Rejudged::Changed);
        let entry = stored_record(root)["participation"][0].clone();
        assert_eq!(entry["entity_id"], "other");
        assert_eq!(entry["role"], "attendee");
    }

    /// `id` was merged into `into` after the owner's answer named it.
    fn merge_away(root: &Path, id: &str, into: &str) {
        fs::remove_dir_all(root.join("entities").join(id)).unwrap();
        write_json(
            &root.join("entities/retired.json"),
            json!({"ids":{id:{"state":"merged","dir":id,"successor":into}}}),
        );
    }

    fn hear(root: &Path, id: &str) {
        let line =
            json!({"speaker":id,"method":"acoustic","attribution_policy":2,"confidence":"high"});
        write_json(
            &root.join(format!(
                "chronicle/{DAY}/{SEGMENT}/talents/speaker_labels.json"
            )),
            json!({"labels":[line, line]}),
        );
    }

    #[test]
    fn a_new_meeting_links_an_answered_name_to_who_the_person_was_merged_into() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        write_entity(root, "other", "Ada Byron", "Person");
        write_entity(root, "grace", "Grace Hopper", "Person");
        answer_ada(root, "other");
        merge_away(root, "other", "grace");
        let entry = apply(
            root,
            json!({"name":"Ada","role":"attendee","source":"voice"}),
        );
        assert_eq!(entry["entity_id"], "grace");
        assert_eq!(entry["role"], "attendee");
    }

    /// The owner said Ada is someone they have since hidden. Another Ada was
    /// heard, and the recording names an Ada who is speaking.
    #[test]
    fn a_name_answered_as_someone_hidden_is_nobody_else() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        write_entity(root, "other", "Ada Byron", "Person");
        answer_ada(root, "other");
        write_json(
            &root.join("entities/other/entity.json"),
            json!({"id":"other","name":"Ada Byron","type":"Person","blocked":true}),
        );
        hear(root, "person");
        let entry = apply(
            root,
            json!({"name":"Ada","role":"attendee","source":"voice"}),
        );
        assert_eq!(entry["name"], "Ada");
        assert_eq!(entry["entity_id"], Value::Null);
        // Judged again, it is still nobody else.
        judged(root);
        assert_eq!(
            stored_record(root)["participation"][0]["entity_id"],
            Value::Null
        );
        // Nor in a conversation that is no meeting, where the other Ada spoke.
        let line = json!({"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"});
        setup_segment(
            root,
            SEGMENT,
            false,
            Some("social"),
            json!([line, line]),
            &["Hello.", "Good to hear from you."],
            None,
        );
        let entry = apply(
            root,
            json!({"name":"Ada","role":"mentioned","source":"transcript"}),
        );
        assert_eq!(entry["entity_id"], Value::Null);
        assert_ne!(entry["role"], "heard");
    }

    /// The whole name is somebody's, and the owner said it isn't theirs.
    #[test]
    fn a_whole_name_answered_as_someone_hidden_is_not_its_namesake() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        write_participation_fixture(root, json!({"labels":[]}), json!([]));
        write_json(
            &root.join("entities/other/entity.json"),
            json!({"id":"other","name":"Ada King Lovelace","type":"Person","blocked":true}),
        );
        let scope = json!({"kind":"facet","facet":FACET});
        solstone_core_entity::record_entity_resolution(
            root,
            "Ada Lovelace",
            &[solstone_core_entity::EntityResolutionEntity {
                id: Some("other".to_owned()),
                name: "Ada King Lovelace".to_owned(),
                aka: Vec::new(),
                emails: Vec::new(),
                blocked: false,
            }],
            scope.clone(),
            json!({"lane":"talent.participation","facet":FACET,"day":DAY,"record_id":"activity","field":"participation.name"}),
            90.0,
            false,
        )
        .unwrap();
        solstone_core_entity::record_ambiguity_choice(
            root,
            &solstone_core_entity::AmbiguityChoiceRequest {
                scope,
                query: "Ada Lovelace".to_owned(),
                entity_id: "other".to_owned(),
                origin: None,
            },
            &[solstone_core_entity::AmbiguityChoiceEntity {
                id: "other".to_owned(),
                blocked: false,
            }],
        )
        .expect("the journal asked, so the owner can answer");
        let entry = apply(
            root,
            json!({"name":"Ada Lovelace","role":"mentioned","source":"transcript"}),
        );
        assert_eq!(entry["entity_id"], Value::Null);
    }

    /// The owner said Ada was someone, who was merged into Ada Lovelace, and
    /// now says she is Grace. A meeting linked by the name moves. One where
    /// Ada Lovelace was heard doesn't.
    #[test]
    fn a_changed_answer_moves_a_survivor_only_where_the_name_linked_them() {
        for heard in [false, true] {
            let root = tempfile::tempdir().expect("temporary journal");
            let root = root.path();
            heard_ada(root);
            write_entity(root, "grace", "Grace Hopper", "Person");
            answer_ada(root, "grace");
            rewrite_record(root, |record| {
                record["participation"][0]["entity_id"] = json!("person");
                record["participation"][0]["role"] = json!("attendee");
            });
            if heard {
                hear(root, "person");
            }
            judge_again(
                root,
                FACET,
                DAY,
                "activity",
                "ada",
                &["grace", "other", "person"],
                &["person"],
                &LoggedOutputs::read(root),
            )
            .unwrap();
            assert_eq!(
                stored_record(root)["participation"][0]["entity_id"],
                if heard { "person" } else { "grace" }
            );
        }
    }

    /// The record was improved after Participation ran: a voice the talent
    /// only knew as a number was named, and a mention was linked. Judging
    /// "Ada" again must leave both exactly as they are.
    #[test]
    fn judging_one_name_leaves_everyone_else_on_the_record_alone() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        let others = json!([
            {"name":"Bob Stone","role":"attendee","source":"voice","entity_id":"bob"},
            {"name":"Cy","role":"mentioned","source":"transcript","entity_id":"cy"},
            {"name":"Speaker 2","role":"attendee","source":"speaker_label","entity_id":null},
        ]);
        rewrite_record(root, |record| {
            let list = record["participation"].as_array_mut().unwrap();
            list.extend(others.as_array().unwrap().iter().cloned());
            // What the talent said back then: Bob was still a number.
            record.insert(
                SAID.to_owned(),
                json!([
                    {"name":"Ada","role":"attendee","source":"voice"},
                    {"name":"Speaker 2","role":"attendee","source":"speaker_label"},
                ]),
            );
        });
        answer_ada(root, "person");

        assert_eq!(judged(root), Rejudged::Changed);
        let record = stored_record(root);
        assert_eq!(record["participation"][0]["entity_id"], "person");
        assert_eq!(record["participation"][0]["role"], "attendee");
        assert_eq!(
            Value::Array(record["participation"].as_array().unwrap()[1..].to_vec()),
            others
        );
    }

    /// Links that came from a voice, not from the name: a person heard in a
    /// conversation, and a numbered voice the owner said was someone. An
    /// answer about the name must not move either.
    #[test]
    fn an_answer_never_moves_a_link_that_came_from_a_voice() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        write_entity(root, "other", "Ada Byron", "Person");
        let by_voice = json!([
            {"name":"Ada","role":"heard","source":"voice","entity_id":"other"},
            {"name":"Ada","role":"attendee","source":"speaker_label","entity_id":"other"},
        ]);
        rewrite_record(root, |record| {
            record.insert("participation".to_owned(), by_voice.clone());
            record.insert(
                SAID.to_owned(),
                json!([{"name":"Speaker 2","role":"attendee","source":"speaker_label"}]),
            );
        });
        answer_ada(root, "person");
        let before = stored_record(root);

        assert_eq!(
            judge_again(
                root,
                FACET,
                DAY,
                "activity",
                "ada",
                &["person"],
                &[],
                &LoggedOutputs::read(root)
            )
            .unwrap(),
            Rejudged::Same
        );
        assert_eq!(stored_record(root), before);
    }

    /// "I'm Ada" kept an unlinked Ada attending. Once the owner says which
    /// Ada, the introduction no longer tells two Adas apart, and the answer
    /// must not be what lowers her.
    #[test]
    fn an_answer_never_lowers_someone_who_was_attending() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        write_entity(root, "other", "Ada Byron", "Person");
        write_json(
            &root.join(format!("chronicle/{DAY}/{SEGMENT}/talents/speakers.json")),
            json!([]),
        );
        rewrite_record(root, |record| {
            record.insert(
                "participation".to_owned(),
                json!([{"name":"Ada","role":"attendee","source":"voice","entity_id":null}]),
            );
        });
        answer_ada(root, "person");

        assert_eq!(judged(root), Rejudged::Changed);
        let entry = stored_record(root)["participation"][0].clone();
        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["role"], "attendee");
    }

    #[test]
    fn an_older_record_is_judged_from_its_run_log_or_keeps_its_role() {
        for logged in [true, false] {
            let root = tempfile::tempdir().expect("temporary journal");
            let root = root.path();
            heard_ada(root);
            // A record written before the journal kept what the talent said.
            rewrite_record(root, |record| {
                record.remove(SAID);
            });
            if logged {
                let rows = [
                    json!({"use_id":"1794436971417","name":"participation","facet":FACET,"day":DAY,
                        "activity":{"id":"activity","segments":[SEGMENT]}}),
                    json!({"event":"finish","output":json!({"participation":[
                        {"name":"Ada","role":"attendee","source":"voice"}]}).to_string()}),
                ];
                let log = root.join("talents/participation/1794436971417.jsonl");
                fs::create_dir_all(log.parent().unwrap()).unwrap();
                fs::write(log, rows.map(|row| row.to_string()).join("\n")).unwrap();
                // The log alone changes nothing, and writes nothing.
                let before = edits(root);
                assert_eq!(judged(root), Rejudged::Same);
                assert_eq!(edits(root), before);
            }
            answer_ada(root, "person");

            assert_eq!(judged(root), Rejudged::Changed, "logged={logged}");
            let record = stored_record(root);
            assert_eq!(record["participation"][0]["entity_id"], "person");
            // With the log, the talent's "attendee" is known and holds. Without
            // it, the role the talent gave is gone, so the role stays.
            assert_eq!(
                record["participation"][0]["role"],
                if logged { "attendee" } else { "mentioned" }
            );
        }
    }

    #[test]
    fn a_list_the_owner_edited_is_left_as_they_left_it() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        rewrite_record(root, |record| {
            record.insert(
                "edits".to_owned(),
                json!([{"actor":"owner:update","fields":["participation"],"note":"fixed"}]),
            );
        });
        let before = stored_record(root);
        answer_ada(root, "person");

        assert_eq!(judged(root), Rejudged::OwnersOwn);
        assert_eq!(stored_record(root), before);
    }

    #[test]
    fn a_meeting_whose_recording_is_gone_or_deleted_keeps_the_people_it_has() {
        for deleted_by_owner in [false, true] {
            let root = tempfile::tempdir().expect("temporary journal");
            let root = root.path();
            heard_ada(root);
            answer_ada(root, "person");
            let segment = root.join(format!("chronicle/{DAY}/{SEGMENT}"));
            if deleted_by_owner {
                fs::remove_dir_all(segment.join("talents")).unwrap();
                fs::write(segment.join("tombstone.json"), "{}").unwrap();
            } else {
                fs::remove_dir_all(segment).unwrap();
            }
            let before = stored_record(root);

            assert_eq!(judged(root), Rejudged::Nothing);
            assert_eq!(stored_record(root), before);
        }
    }

    /// Who `name` is in the activity `record`.
    fn who(root: &Path, name: &str, record: &str) -> solstone_core_entity::ActivityName {
        let entities = solstone_core_entity::load_all_journal_entities(root).unwrap();
        possible_person(
            root,
            &solstone_core_entity::LiveTypes::of(&entities),
            FACET,
            name,
            &json!({"lane":"talent.participation","facet":FACET,"day":DAY,
                "record_id":record,"field":"participation.name"}),
        )
        .unwrap()
        .unwrap_or_default()
    }

    /// The activity `asked` wrote "Jose", nobody in the facet has that name, and the
    /// owner said it is José.
    fn answer_jose(root: &Path) {
        solstone_core_facets::create_facet(root, FACET, "Work", "", "", "", None).unwrap();
        write_entity(root, "jose", "José", "Person");
        assert_eq!(who(root, "Jose", "asked"), Default::default());
        choose(root, "Jose", "jose");
    }

    fn choose(root: &Path, query: &str, entity: &str) {
        solstone_core_entity::record_ambiguity_choice(
            root,
            &solstone_core_entity::AmbiguityChoiceRequest {
                scope: json!({"kind":"journal"}),
                query: query.to_owned(),
                entity_id: entity.to_owned(),
                origin: None,
            },
            &[solstone_core_entity::AmbiguityChoiceEntity {
                id: entity.to_owned(),
                blocked: false,
            }],
        )
        .expect("the journal asked, so the owner can answer");
    }

    #[test]
    fn a_spelling_answer_follows_its_person_when_they_are_renamed_merged_hidden_or_deleted() {
        let is = |id: Option<&str>| solstone_core_entity::ActivityName {
            entity_id: id.map(str::to_owned),
            answered: true,
        };
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        answer_jose(root);
        assert_eq!(who(root, "Jose", "asked"), is(Some("jose")));

        // A new name is the same person.
        write_entity(root, "jose", "Pepe García", "Person");
        assert_eq!(who(root, "Jose", "asked"), is(Some("jose")));
        assert_eq!(who(root, "Jose", "later"), is(Some("jose")));

        // With another person the spelling could be, it is still who the owner said.
        write_entity(root, "other", "Jósé", "Person");
        assert_eq!(who(root, "Jose", "later"), is(Some("jose")));
        fs::remove_dir_all(root.join("entities/other")).unwrap();

        // Someone saved since under exactly this name is who later activities mean.
        // The one that asked keeps the owner's answer.
        write_entity(root, "exact", "Jose", "Person");
        assert_eq!(who(root, "Jose", "asked"), is(Some("jose")));
        assert_eq!(who(root, "Jose", "later"), Default::default());
        fs::remove_dir_all(root.join("entities/exact")).unwrap();

        // Hidden, the name is nobody's.
        write_json(
            &root.join("entities/jose/entity.json"),
            json!({"id":"jose","name":"Pepe García","type":"Person","blocked":true}),
        );
        assert_eq!(who(root, "Jose", "asked"), is(None));

        // Merged, it is who they were merged into.
        write_entity(root, "grace", "Grace Hopper", "Person");
        merge_away(root, "jose", "grace");
        assert_eq!(who(root, "Jose", "asked"), is(Some("grace")));

        // Deleted, or when that can't be read, nobody's.
        let retired = root.join("entities/retired.json");
        write_json(
            &retired,
            json!({"ids":{"jose":{"state":"deleted","dir":"jose"}}}),
        );
        assert_eq!(who(root, "Jose", "asked"), is(None));
        fs::write(&retired, "{not json").unwrap();
        assert_eq!(who(root, "Jose", "asked"), is(None));
    }

    /// The owner said the name is a place's. That says nothing of a person with it.
    #[test]
    fn a_name_answered_as_a_place_is_still_asked_about_for_a_person() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        solstone_core_facets::create_facet(root, FACET, "Work", "", "", "", None).unwrap();
        write_entity(root, "jose", "José", "Person");
        write_entity(root, "cafe", "Jose", "Place");
        assert!(!who(root, "Jose", "asked").answered);
        choose(root, "Jose", "cafe");
        assert_eq!(who(root, "Jose", "asked"), Default::default());
        // Nor when no saved person is close to the name any more.
        write_entity(root, "jose", "Pepe García", "Person");
        assert_eq!(who(root, "Jose", "asked"), Default::default());
    }

    /// The talent knew Ada was there from what was said, not from her voice.
    #[test]
    fn an_answer_restores_an_attendee_known_from_what_was_said() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        let entry = apply(
            root,
            json!({"name":"Ada","role":"attendee","source":"transcript"}),
        );
        assert_eq!(entry["role"], "mentioned");
        answer_ada(root, "person");
        assert_eq!(judged(root), Rejudged::Changed);
        let entry = stored_record(root)["participation"][0].clone();
        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["role"], "attendee");
        // What was only seen on screen is still never an attendee.
        apply(
            root,
            json!({"name":"Ada","role":"attendee","source":"screen"}),
        );
        rewrite_record(root, |record| {
            record["participation"][0]["role"] = json!("mentioned");
        });
        judged(root);
        assert_eq!(stored_record(root)["participation"][0]["role"], "mentioned");
    }

    /// A tool heard by name is not a person who attended, when it is written or
    /// judged again.
    #[test]
    fn judging_again_never_makes_an_attendee_of_a_known_tool() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        write_participation_fixture(root, json!({"labels":[]}), json!(["Deploy Bot"]));
        write_transcript(root, &["Hi, I'm Deploy Bot and the release is out."]);
        let entry = apply(
            root,
            json!({"name":"Deploy Bot","role":"attendee","source":"voice"}),
        );
        assert_eq!(entry["role"], "mentioned");
        let judged = judge_again(
            root,
            FACET,
            DAY,
            "activity",
            "deploy bot",
            &["person"],
            &[],
            &LoggedOutputs::read(root),
        );
        assert_eq!(judged, Ok(Rejudged::Same));
        assert_eq!(stored_record(root)["participation"][0]["role"], "mentioned");
    }

    #[test]
    fn an_answer_cant_make_an_attendee_of_someone_the_recording_doesnt_show() {
        let root = tempfile::tempdir().expect("temporary journal");
        let root = root.path();
        heard_ada(root);
        // No named speaker now bears the name out.
        write_json(
            &root.join(format!("chronicle/{DAY}/{SEGMENT}/talents/speakers.json")),
            json!([]),
        );
        answer_ada(root, "person");

        assert_eq!(judged(root), Rejudged::Changed);
        let entry = stored_record(root)["participation"][0].clone();
        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["role"], "mentioned");
    }

    #[test]
    fn a_shared_speaker_name_stays_ambiguous_when_only_one_was_detected() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            root.path(),
            &["alex-stone"],
            json!({"labels":[]}),
            json!(["Alex"]),
        );

        let entry = apply(root.path(), alex_stone());

        assert_eq!(entry["entity_id"], "alex-stone");
        assert_eq!(entry["role"], "mentioned");
    }

    #[test]
    fn evidence_that_tells_the_two_apart_keeps_the_attendee() {
        let cases = [
            // The full name, introduced.
            (json!([]), json!([]), "Hi, I'm Alex Stone from the lab."),
            // A voice bound to one of them.
            (
                json!([{"speaker":"alex-stone","method":"acoustic","attribution_policy":2,"confidence":"high"},{"speaker":"alex-stone","method":"acoustic","attribution_policy":2,"confidence":"high"}]),
                json!(["Alex"]),
                "I am Alex.",
            ),
            // A named speaker only one of them answers to.
            (json!([]), json!(["Alex Stone"]), "I am Alex."),
        ];
        for (labels, speakers, sentence) in cases {
            let root = tempfile::tempdir().expect("temporary journal");
            write_alex_fixture(
                root.path(),
                &["alex-stone", "alex-reed"],
                json!({"labels":labels}),
                speakers,
            );
            write_transcript(root.path(), &[sentence]);

            let entry = apply(root.path(), alex_stone());

            assert_eq!(entry["entity_id"], "alex-stone", "{sentence}");
            assert_eq!(entry["role"], "attendee", "{sentence}");
        }
    }

    #[test]
    fn an_unresolved_shared_name_keeps_its_introduction_and_names_no_one() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            root.path(),
            &["alex-stone", "alex-reed"],
            json!({"labels":[]}),
            json!([]),
        );
        write_transcript(root.path(), &["I am Alex."]);

        let entry = apply(
            root.path(),
            json!({"name":"Alex","role":"attendee","source":"voice"}),
        );

        assert_eq!(entry["entity_id"], Value::Null);
        assert_eq!(entry["role"], "attendee");
    }

    #[test]
    fn a_person_only_talked_about_is_mentioned() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_transcript(
            root.path(),
            &["Ada Lovelace was only mentioned. Ada is absent and did not join this call."],
        );

        let entry = apply(
            root.path(),
            json!({"name":"Ada Lovelace","role":"attendee","source":"voice"}),
        );

        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["role"], "mentioned");
    }

    #[test]
    fn a_person_named_in_an_imported_conversation_is_mentioned_and_you_is_dropped() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_json(
            &root.path().join("config/journal.json"),
            json!({"identity":{"name":"Jordan Rivers","preferred":"Jordan"}}),
        );
        write_json(
            &root
                .path()
                .join(format!("chronicle/{DAY}/{SEGMENT}/talents/sense.json")),
            json!({"meeting_detected":false}),
        );
        write_transcript(
            root.path(),
            &[
                "Please draft the patch.",
                "I drafted it. Ada was only mentioned and did not join.",
            ],
        );

        apply_result(
            root.path(),
            &json!({"participation":[
                {"name":"You","role":"attendee","source":"voice"},
                {"name":"Ada Lovelace","role":"attendee","source":"voice"},
            ]})
            .to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
            DAY,
            &activity(),
        )
        .expect("participation applies");
        let activity_path = root
            .path()
            .join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let activity: Value = serde_json::from_str(
            fs::read_to_string(activity_path)
                .expect("activity reads")
                .lines()
                .next()
                .expect("activity row"),
        )
        .expect("activity parses");

        assert_eq!(
            activity["participation"],
            json!([{"name":"Ada Lovelace","role":"mentioned","source":"voice","entity_id":"person"}])
        );
    }

    #[test]
    fn speaker_labeled_tool_demotes_to_mentioned() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(
            root.path(),
            json!({"labels":[{"speaker":"tool","method":"acoustic","attribution_policy":2,"confidence":"high"},{"speaker":"tool","method":"acoustic","attribution_policy":2,"confidence":"high"}]}),
            json!([]),
        );

        let entry = apply(
            root.path(),
            json!({"name":"Deploy Bot","role":"attendee","source":"speaker_label"}),
        );

        assert_eq!(entry["entity_id"], Value::Null);
        assert_eq!(entry["role"], "mentioned");
    }

    #[test]
    fn raw_named_project_demotes_to_mentioned() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!(["Atlas"]));

        let entry = apply(
            root.path(),
            json!({"name":"Atlas","role":"attendee","source":"voice"}),
        );

        assert_eq!(entry["entity_id"], Value::Null);
        assert_eq!(entry["role"], "mentioned");
    }

    #[test]
    fn speaker_labeled_person_remains_corroborated() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(
            root.path(),
            json!({"labels":[{"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"},{"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"}]}),
            json!([]),
        );

        let entry = apply(
            root.path(),
            json!({"name":"Ada Lovelace","role":"attendee","source":"speaker_label"}),
        );

        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["role"], "attendee");
    }

    /// Grace is admitted but never named in the day's text, so she is not
    /// among the day's detected entities.
    fn write_heard_fixture(root: &Path, labels: Value) {
        write_participation_fixture(root, json!({ "labels": labels }), json!([]));
        write_entity(root, "grace", "Grace Hopper", "Person");
    }

    #[test]
    fn a_heard_voice_the_day_never_named_stays_an_attendee() {
        for name in ["Grace Hopper", "Grace"] {
            let root = tempfile::tempdir().expect("temporary journal");
            write_heard_fixture(root.path(), grace_heard_twice());

            let entry = apply(
                root.path(),
                json!({"name":name,"role":"attendee","source":"voice"}),
            );

            assert_eq!(entry["entity_id"], "grace", "{name}");
            assert_eq!(entry["role"], "attendee", "{name}");
        }
    }

    #[test]
    fn a_name_two_heard_voices_answer_to_names_no_one() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_heard_fixture(
            root.path(),
            json!([
                {"speaker":"grace","method":"acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker":"grace","method":"acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker":"grace-brewster","method":"acoustic_cluster","attribution_policy":2,"confidence":"high"},
                {"speaker":"grace-brewster","method":"acoustic_cluster","attribution_policy":2,"confidence":"high"},
            ]),
        );
        write_entity(root.path(), "grace-brewster", "Grace Brewster", "Person");

        let entry = apply(
            root.path(),
            json!({"name":"Grace","role":"attendee","source":"voice"}),
        );

        assert_eq!(entry["entity_id"], Value::Null);
        assert_eq!(entry["role"], "mentioned");
    }

    #[test]
    fn a_name_inferred_from_what_was_said_is_not_a_heard_voice() {
        for (speaker, name) in [("grace", "Grace Hopper"), ("person", "Ada Lovelace")] {
            let root = tempfile::tempdir().expect("temporary journal");
            write_heard_fixture(
                root.path(),
                json!([
                    {"speaker":speaker,"method":"contextual"},
                    {"speaker":speaker,"method":"contextual"},
                ]),
            );

            let entry = apply(
                root.path(),
                json!({"name":name,"role":"attendee","source":"voice"}),
            );

            assert_eq!(entry["role"], "mentioned", "{name}");
        }
    }

    fn grace_heard_twice() -> Value {
        json!([
            {"speaker":"grace","method":"acoustic","attribution_policy":2,"confidence":"high"},
            {"speaker":"grace","method":"acoustic_cluster","attribution_policy":2,"confidence":"high"},
        ])
    }

    #[test]
    fn one_stray_voice_match_is_not_attending() {
        for name in ["Grace Hopper", "Ada Lovelace"] {
            let root = tempfile::tempdir().expect("temporary journal");
            write_heard_fixture(
                root.path(),
                json!([
                    {"speaker":"grace","method":"acoustic","attribution_policy":2,"confidence":"high"},
                    {"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"},
                ]),
            );

            let entry = apply(
                root.path(),
                json!({"name":name,"role":"attendee","source":"voice"}),
            );

            assert_eq!(entry["role"], "mentioned", "{name}");
        }
    }

    #[test]
    fn one_line_the_owner_assigned_is_attending() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_heard_fixture(
            root.path(),
            json!([{"speaker":"grace","method":"user_assigned"}]),
        );

        let entry = apply(
            root.path(),
            json!({"name":"Grace Hopper","role":"attendee","source":"voice"}),
        );

        assert_eq!(entry["entity_id"], "grace");
        assert_eq!(entry["role"], "attendee");
    }

    fn voice(axis: usize, noise: f32) -> Vec<f32> {
        let mut row = vec![0.0; 256];
        row[..4].fill(noise);
        row[axis] = 1.0;
        row
    }

    fn write_embedded_segment(dir: &Path, lines: &[(i64, Vec<f32>)]) {
        use solstone_core_npy::write_npy;
        use std::io::Write;
        use zip::write::SimpleFileOptions;
        use zip::{CompressionMethod, ZipWriter};

        fs::create_dir_all(dir).unwrap();
        let mut jsonl = String::from("{\"raw\":\"audio.m4a\"}\n");
        for (index, (speaker, _)) in lines.iter().enumerate() {
            jsonl.push_str(&format!(
                "{{\"start\":\"00:00:{index:02}\",\"speaker\":{speaker},\"sentence_id\":{},\"text\":\"line\"}}\n",
                index + 1
            ));
        }
        fs::write(dir.join("audio.jsonl"), jsonl).unwrap();

        let mut payload = Vec::new();
        let mut ids = Vec::new();
        for (index, (_, embedding)) in lines.iter().enumerate() {
            for value in embedding {
                payload.extend_from_slice(&value.to_le_bytes());
            }
            ids.extend_from_slice(&(index as i32 + 1).to_le_bytes());
        }
        let mut zip = ZipWriter::new(fs::File::create(dir.join("audio.npz")).unwrap());
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file("embeddings.npy", options).unwrap();
        zip.write_all(&write_npy(
            "<f4",
            &format!("({}, 256)", lines.len()),
            &payload,
        ))
        .unwrap();
        zip.start_file("statement_ids.npy", options).unwrap();
        zip.write_all(&write_npy("<i4", &format!("({},)", lines.len()), &ids))
            .unwrap();
        zip.start_file("encoder.npy", options).unwrap();
        zip.write_all(&write_npy(
            "<U22",
            "()",
            &"wespeaker-resnet34-256"
                .chars()
                .flat_map(|c| u32::from(c).to_le_bytes())
                .collect::<Vec<_>>(),
        ))
        .unwrap();
        zip.finish().unwrap();
    }

    fn write_unembedded_segment(dir: &Path, speakers: &[i64]) {
        fs::create_dir_all(dir).unwrap();
        let mut jsonl = String::from("{\"raw\":\"audio.m4a\"}\n");
        for (index, speaker) in speakers.iter().enumerate() {
            jsonl.push_str(&format!(
                "{{\"start\":\"00:00:{index:02}\",\"speaker\":{speaker},\"sentence_id\":{},\"text\":\"line\"}}\n",
                index + 1
            ));
        }
        fs::write(dir.join("audio.jsonl"), jsonl).unwrap();
    }

    fn pad_speech(path: &Path, padding: usize) {
        let text = fs::read_to_string(path).unwrap();
        let (header, body) = text.split_once('\n').unwrap();
        let mut header: Value = serde_json::from_str(header).unwrap();
        header["ignored"] = Value::String("x".repeat(padding));
        fs::write(path, format!("{header}\n{body}")).unwrap();
    }

    fn write_principal(root: &Path, id: &str, name: &str) {
        write_json(
            &root.join("config/journal.json"),
            json!({"identity":{"name":name,"preferred":name}}),
        );
        write_json(
            &root.join(format!("entities/{id}/entity.json")),
            json!({"id":id,"name":name,"type":"Person","is_principal":true}),
        );
    }

    #[test]
    fn numbered_voice_attendance_threshold_from_activity_read() {
        let cases = [
            (vec![3, 3, 3], Some("attendee")),
            (vec![3], None),
            (vec![3, 3], Some("attendee")),
        ];
        for (speakers, role) in cases {
            let root = tempfile::tempdir().expect("temporary journal");
            write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
            write_unembedded_segment(
                &root.path().join(format!("chronicle/{DAY}/{SEGMENT}")),
                &speakers,
            );
            let entry = apply(
                root.path(),
                json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
            );
            match role {
                Some(role) => {
                    assert_eq!(entry["role"], role);
                    assert_eq!(entry["entity_id"], Value::Null);
                }
                None => assert!(entry.is_null(), "{entry}"),
            }
        }
    }

    #[test]
    fn numbered_voice_source_transcript_without_lines_is_dropped() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_unembedded_segment(
            &root.path().join(format!("chronicle/{DAY}/{SEGMENT}")),
            &[1, 1],
        );
        let entry = apply(
            root.path(),
            json!({"name":"Speaker 3","role":"attendee","source":"transcript"}),
        );
        assert!(entry.is_null(), "{entry}");
    }

    #[test]
    fn numbered_voice_dropped_when_diarization_renumbered_to_other_voice() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_principal(root.path(), "jordan", "Jordan Rivers");
        solstone_core_facets::create_facet(root.path(), FACET, "Work", "", "", "", None).unwrap();
        let chronicle = root.path().join(format!("chronicle/{DAY}"));
        // First segment establishes voice(0, 0.1) as run 1.
        write_embedded_segment(
            &chronicle.join("100000_300"),
            &[(2, voice(0, 0.1)), (1, voice(1, 0.1))],
        );
        let talents1 = chronicle.join("100000_300/talents");
        write_json(
            &talents1.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(&talents1.join("speaker_labels.json"), json!({"labels":[]}));
        write_json(&talents1.join("speakers.json"), json!([]));

        // Later segment in the same run: diarization 3 with voice(0, 0.1) -> renumbered to run 1.
        write_embedded_segment(
            &chronicle.join("100500_300"),
            &[(3, voice(0, 0.1)), (3, voice(0, 0.1)), (3, voice(0, 0.1))],
        );
        let talents2 = chronicle.join("100500_300/talents");
        write_json(
            &talents2.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(&talents2.join("speaker_labels.json"), json!({"labels":[]}));
        write_json(&talents2.join("speakers.json"), json!([]));

        let act = setup_activity(root.path(), &["100500_300"]);
        let entries = apply_for_activity(
            root.path(),
            &act,
            &[json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"})],
        );
        assert!(entries.is_empty(), "{entries:?}");
    }

    #[test]
    fn numbered_voice_dropped_when_run_named_to_person() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_principal(root.path(), "jordan", "Jordan Rivers");
        solstone_core_facets::create_facet(root.path(), FACET, "Work", "", "", "", None).unwrap();
        write_entity(root.path(), "ada", "Ada Lovelace", "Person");

        let chronicle = root.path().join(format!("chronicle/{DAY}"));
        // First segment: establishes run 1 and run 2
        write_embedded_segment(
            &chronicle.join("100000_300"),
            &[(2, voice(0, 0.1)), (1, voice(1, 0.1))],
        );
        let talents1 = chronicle.join("100000_300/talents");
        write_json(
            &talents1.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(&talents1.join("speaker_labels.json"), json!({"labels":[]}));
        write_json(&talents1.join("speakers.json"), json!([]));

        // Second segment: maintains run 1 and run 2
        write_embedded_segment(
            &chronicle.join("100500_300"),
            &[(1, voice(0, 0.2)), (2, voice(1, 0.0))],
        );
        let talents2 = chronicle.join("100500_300/talents");
        write_json(
            &talents2.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(&talents2.join("speaker_labels.json"), json!({"labels":[]}));
        write_json(&talents2.join("speakers.json"), json!([]));

        // Third segment: new voice(2, 0.0) becomes run 3
        write_embedded_segment(
            &chronicle.join("101000_300"),
            &[(3, voice(2, 0.0)), (3, voice(2, 0.0)), (3, voice(2, 0.0))],
        );
        let talents3 = chronicle.join("101000_300/talents");
        write_json(
            &talents3.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(
            &talents3.join("speaker_labels.json"),
            json!({"labels":[
                {"sentence_id":1,"speaker":"ada","method":"acoustic","attribution_policy":2,"confidence":"high"},
                {"sentence_id":2,"speaker":"ada","method":"acoustic_cluster","attribution_policy":2,"confidence":"high"},
                {"sentence_id":3,"speaker":"ada","method":"acoustic","attribution_policy":2,"confidence":"high"},
            ]}),
        );
        write_json(&talents3.join("speakers.json"), json!([]));

        let act = setup_activity(root.path(), &["101000_300"]);
        let entries = apply_for_activity(
            root.path(),
            &act,
            &[json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"})],
        );
        assert!(entries.is_empty(), "{entries:?}");
    }

    #[test]
    fn numbered_voice_labelled_to_owner_is_dropped() {
        for method in ["user_assigned", "contextual"] {
            let root = tempfile::tempdir().expect("temporary journal");
            write_principal(root.path(), "jordan", "Jordan Rivers");
            write_participation_fixture(
                root.path(),
                json!({"labels":[
                    {"sentence_id":1,"speaker":"jordan","method":method},
                    {"sentence_id":2,"speaker":"jordan","method":method},
                    {"sentence_id":3,"speaker":"jordan","method":method},
                ]}),
                json!([]),
            );
            write_unembedded_segment(
                &root.path().join(format!("chronicle/{DAY}/{SEGMENT}")),
                &[3, 3, 3],
            );
            let entry = apply(
                root.path(),
                json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
            );
            assert_eq!(
                entry.is_null(),
                method == "user_assigned",
                "method {method}: {entry}"
            );
        }
    }

    #[test]
    fn numbered_voice_labelled_to_owner_is_dropped_on_lines_that_store_no_sentence_id() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_principal(root.path(), "jordan", "Jordan Rivers");
        write_participation_fixture(
            root.path(),
            json!({"labels":[
                {"sentence_id":1,"speaker":"jordan","method":"user_assigned"},
                {"sentence_id":2,"speaker":"jordan","method":"user_assigned"},
                {"sentence_id":3,"speaker":"jordan","method":"user_assigned"},
            ]}),
            json!([]),
        );
        let dir = root.path().join(format!("chronicle/{DAY}/{SEGMENT}"));
        write_unembedded_segment(&dir, &[3, 3, 3]);
        let jsonl = fs::read_to_string(dir.join("audio.jsonl")).unwrap();
        let unnumbered = (1..=3).fold(jsonl, |text, id| {
            text.replace(&format!(",\"sentence_id\":{id}"), "")
        });
        assert!(!unnumbered.contains("sentence_id"));
        fs::write(dir.join("audio.jsonl"), unnumbered).unwrap();
        let entry = apply(
            root.path(),
            json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
        );
        assert!(entry.is_null(), "{entry}");
    }

    /// A meeting whose three lines are all Speaker 3, every one answered by
    /// the owner as `speaker`.
    fn write_line_answers(dir: &Path, answers: &[(i64, &str)]) {
        use solstone_core_speaker_id::owner_line_labels::{
            LineFingerprint, OwnerLineEntry, encode_owner_line_labels, owner_line_labels_path,
        };
        let entries = answers
            .iter()
            .map(|&(line, speaker)| OwnerLineEntry {
                source: "audio".to_owned(),
                sentence_id: line,
                fingerprint: LineFingerprint::of_record(
                    json!({"start": format!("00:00:{:02}", line - 1), "text": "line"})
                        .as_object()
                        .unwrap(),
                ),
                speaker: Some(speaker.to_owned()),
                set_at: "2026-10-31T12:00:00Z".to_owned(),
            })
            .collect::<Vec<_>>();
        fs::write(
            owner_line_labels_path(dir),
            encode_owner_line_labels(&entries),
        )
        .unwrap();
    }

    fn answered_numbered_voice(root: &Path, speaker: &str, padding: usize) -> Value {
        write_principal(root, "jordan", "Jordan Rivers");
        write_participation_fixture(root, json!({"labels":[]}), json!([]));
        let dir = root.join(format!("chronicle/{DAY}/{SEGMENT}"));
        write_unembedded_segment(&dir, &[3, 3, 3]);
        write_line_answers(&dir, &[(1, speaker), (2, speaker), (3, speaker)]);
        pad_speech(&dir.join("audio.jsonl"), padding);
        let sources = solstone_core_transcripts::speech_evidence_for_span(
            root,
            DAY,
            &[SEGMENT],
            crate::transcript::voice_names(root),
            None,
        )
        .unwrap();
        assert_eq!(sources.len(), 1);
        assert!(
            sources[0].lines.is_empty(),
            "every line is named, but the source remains"
        );
        apply(
            root,
            json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
        )
    }

    #[test]
    fn a_numbered_voice_whose_every_line_the_owner_says_is_theirs_is_not_listed() {
        for padding in [0, solstone_core_transcripts::ENTRY_SOURCE_MAX_BYTES + 1] {
            let root = tempfile::tempdir().expect("temporary journal");
            let entry = answered_numbered_voice(root.path(), "jordan", padding);
            assert!(entry.is_null(), "{entry}");
        }
    }

    #[test]
    fn a_numbered_voice_whose_every_line_the_owner_gives_one_person_is_that_person() {
        for padding in [0, solstone_core_transcripts::ENTRY_SOURCE_MAX_BYTES + 1] {
            let root = tempfile::tempdir().expect("temporary journal");
            let entry = answered_numbered_voice(root.path(), "person", padding);
            assert_eq!(entry["name"], "Ada Lovelace", "{entry}");
            assert_eq!(entry["entity_id"], "person");
            assert_eq!(entry["role"], "attendee");
        }
    }

    #[test]
    fn large_numbered_speech_keeps_corroboration() {
        for padding in [0, solstone_core_transcripts::ENTRY_SOURCE_MAX_BYTES + 1] {
            let root = tempfile::tempdir().unwrap();
            write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
            let dir = root.path().join(format!("chronicle/{DAY}/{SEGMENT}"));
            write_unembedded_segment(&dir, &[3, 3]);
            pad_speech(&dir.join("audio.jsonl"), padding);
            let entry = apply(
                root.path(),
                json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
            );
            assert_eq!(entry["name"], "Speaker 3");
            assert_eq!(entry["role"], "attendee");
            assert_eq!(entry["entity_id"], Value::Null);
        }
    }

    #[test]
    fn a_large_independent_unanswered_source_defeats_unanimity() {
        for speaker in ["jordan", "person"] {
            for padding in [0, solstone_core_transcripts::ENTRY_SOURCE_MAX_BYTES + 1] {
                let root = tempfile::tempdir().unwrap();
                write_principal(root.path(), "jordan", "Jordan Rivers");
                write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
                let first = root.path().join(format!("chronicle/{DAY}/{SEGMENT}"));
                write_unembedded_segment(&first, &[3, 3]);
                write_line_answers(&first, &[(1, speaker), (2, speaker)]);
                let second = root.path().join(format!("chronicle/{DAY}/101000_300"));
                write_unembedded_segment(&second, &[3, 3]);
                pad_speech(&second.join("audio.jsonl"), padding);
                let mut act = activity();
                act.insert("segments".into(), json!([SEGMENT, "101000_300"]));
                // The stored record names the segments the run read.
                fs::write(
                    root.path()
                        .join(format!("facets/{FACET}/activities/{DAY}.jsonl")),
                    format!(
                        "{}\n",
                        json!({"id":"activity","segments":[SEGMENT, "101000_300"]})
                    ),
                )
                .unwrap();
                let rows = apply_for_activity(
                    root.path(),
                    &act,
                    &[json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"})],
                );
                assert_eq!(rows.len(), 1);
                assert_eq!(rows[0]["name"], "Speaker 3");
                assert_eq!(rows[0]["entity_id"], Value::Null);
                assert_eq!(rows[0]["role"], "attendee");
            }
        }
    }

    #[test]
    fn the_unanswered_or_conflicting_tail_is_never_sampled_out() {
        for conflicting in [false, true] {
            for padding in [0, solstone_core_transcripts::ENTRY_SOURCE_MAX_BYTES + 1] {
                let root = tempfile::tempdir().unwrap();
                write_principal(root.path(), "jordan", "Jordan Rivers");
                write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
                let dir = root.path().join(format!("chronicle/{DAY}/{SEGMENT}"));
                write_unembedded_segment(&dir, &[3; 64]);
                let mut answers = (1..64).map(|line| (line, "person")).collect::<Vec<_>>();
                if conflicting {
                    answers.push((64, "jordan"));
                }
                write_line_answers(&dir, &answers);
                pad_speech(&dir.join("audio.jsonl"), padding);
                let numbered = collect_numbered_lines(
                    root.path(),
                    DAY,
                    &[SEGMENT],
                    None,
                    crate::transcript::voice_names(root.path()),
                )
                .unwrap();
                assert_eq!(numbered.sole_answer(3), None);
                assert_eq!(numbered.lines.len(), if conflicting { 0 } else { 1 });
                let entry = apply(
                    root.path(),
                    json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
                );
                assert!(
                    entry.is_null(),
                    "no unanimous identity and fewer than two unnamed lines: {entry}"
                );
            }
        }
    }

    #[test]
    fn unreadable_answer_source_is_not_an_empty_answer_set() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("audio.jsonl");
        assert!(answered_numbers(root.path(), &path, "audio", &BTreeMap::new()).is_err());
        fs::write(&path, "").unwrap();
        assert!(
            answered_numbers(root.path(), &path, "audio", &BTreeMap::new())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn numbered_voice_ignores_speaker_placeholder_person_entity() {
        let cases = [(vec![3], None), (vec![3, 3, 3], Some("attendee"))];
        for (speakers, expected_role) in cases {
            let root = tempfile::tempdir().expect("temporary journal");
            write_participation_fixture(
                root.path(),
                json!({"labels":[
                    {"sentence_id":1,"speaker":"speaker_3","method":"acoustic_cluster","attribution_policy":2,"confidence":"high"},
                    {"sentence_id":2,"speaker":"speaker_3","method":"acoustic_cluster","attribution_policy":2,"confidence":"high"},
                ]}),
                json!([]),
            );
            write_entity(root.path(), "speaker_3", "Speaker 3", "Person");
            let detected_path = root
                .path()
                .join(format!("facets/{FACET}/entities/{DAY}.jsonl"));
            let mut detected = fs::read_to_string(&detected_path).unwrap_or_default();
            detected.push_str(&format!(
                "{}\n",
                json!({"id":"speaker_3","name":"Speaker 3","type":"Person"})
            ));
            fs::write(&detected_path, detected).unwrap();

            write_unembedded_segment(
                &root.path().join(format!("chronicle/{DAY}/{SEGMENT}")),
                &speakers,
            );
            let entry = apply(
                root.path(),
                json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
            );
            match expected_role {
                Some(role) => {
                    assert_eq!(entry["role"], role);
                    assert_eq!(entry["entity_id"], Value::Null);
                }
                None => assert!(entry.is_null(), "{entry}"),
            }
        }
    }

    #[test]
    fn numbered_lines_parity_with_rendered_transcript() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_principal(root.path(), "jordan", "Jordan Rivers");
        solstone_core_facets::create_facet(root.path(), FACET, "Work", "", "", "", None).unwrap();
        write_entity(root.path(), "ada", "Ada Lovelace", "Person");

        let chronicle = root.path().join(format!("chronicle/{DAY}"));
        // Segment 1: embedded run 1 and run 2
        write_embedded_segment(
            &chronicle.join("100000_300"),
            &[(2, voice(0, 0.1)), (1, voice(1, 0.1))],
        );
        let talents1 = chronicle.join("100000_300/talents");
        write_json(
            &talents1.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(&talents1.join("speaker_labels.json"), json!({"labels":[]}));
        write_json(&talents1.join("speakers.json"), json!([]));

        // Segment 2: embedded run 1 (rewritten from 3) and acoustic label to Ada
        write_embedded_segment(
            &chronicle.join("100500_300"),
            &[(3, voice(0, 0.1)), (2, voice(1, 0.0))],
        );
        let talents2 = chronicle.join("100500_300/talents");
        write_json(
            &talents2.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(
            &talents2.join("speaker_labels.json"),
            json!({"labels":[{"sentence_id":2,"speaker":"ada","method":"acoustic","attribution_policy":2,"confidence":"high"}]}),
        );
        write_json(&talents2.join("speakers.json"), json!([]));

        // Segment 3: unembedded segment whose diarization number 4 is kept
        write_unembedded_segment(&chronicle.join("101000_300"), &[4, 4]);
        let talents3 = chronicle.join("101000_300/talents");
        write_json(
            &talents3.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(&talents3.join("speaker_labels.json"), json!({"labels":[]}));
        write_json(&talents3.join("speakers.json"), json!([]));

        let span = ["100000_300", "100500_300", "101000_300"];
        let evidence = solstone_core_transcripts::speech_evidence_for_span(
            root.path(),
            DAY,
            &span,
            crate::transcript::voice_names(root.path()),
            None,
        )
        .unwrap();
        let occurrences = evidence
            .iter()
            .flat_map(|source| {
                source.lines.iter().map(|line| {
                    (
                        source.path.strip_prefix(&chronicle).unwrap().to_path_buf(),
                        line.number,
                        line.coordinate,
                    )
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            occurrences,
            vec![
                (
                    Path::new("100000_300/audio.jsonl").to_path_buf(),
                    1,
                    Some(1)
                ),
                (
                    Path::new("100000_300/audio.jsonl").to_path_buf(),
                    2,
                    Some(2)
                ),
                (
                    Path::new("100500_300/audio.jsonl").to_path_buf(),
                    1,
                    Some(1)
                ),
                (
                    Path::new("101000_300/audio.jsonl").to_path_buf(),
                    4,
                    Some(1)
                ),
                (
                    Path::new("101000_300/audio.jsonl").to_path_buf(),
                    4,
                    Some(2)
                ),
            ]
        );
        let lines = collect_numbered_lines(
            root.path(),
            DAY,
            &span,
            None,
            crate::transcript::voice_names(root.path()),
        )
        .unwrap()
        .lines;
        let gate_numbers: BTreeSet<i64> = lines.iter().map(|line| line.number).collect();

        let sources = solstone_core_transcripts::Sources {
            transcripts: true,
            percepts: false,
            talents: solstone_core_transcripts::TalentSource::Disabled,
            voices: crate::transcript::voice_names(root.path()),
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        let (screen_transcript, _counts, _memory) =
            solstone_core_transcripts::cluster_span_with_memory(
                root.path(),
                DAY,
                &span,
                &sources,
                None,
            )
            .unwrap();

        let mut rendered_numbers = BTreeSet::new();
        for line in screen_transcript.text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            for window in parts.windows(2) {
                if window[0] == "Speaker"
                    && window[1].ends_with(':')
                    && let Ok(n) = window[1].trim_end_matches(':').parse::<i64>()
                {
                    rendered_numbers.insert(n);
                }
            }
        }

        assert_eq!(gate_numbers, rendered_numbers);
        assert!(!gate_numbers.contains(&3));
    }

    #[test]
    fn numbered_attendee_reresolved_when_voice_named() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_principal(root.path(), "jordan", "Jordan Rivers");
        solstone_core_facets::create_facet(root.path(), FACET, "Work", "", "", "", None).unwrap();
        write_entity(root.path(), "bob", "Bob Smith", "Person");

        let act_line = json!({"id":"activity","stream":"_default","segments":[SEGMENT]});
        let act_path = root
            .path()
            .join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        fs::create_dir_all(act_path.parent().unwrap()).unwrap();
        fs::write(&act_path, format!("{act_line}\n")).unwrap();

        let seg_dir = root.path().join(format!("chronicle/{DAY}/{SEGMENT}"));
        let talents = seg_dir.join("talents");
        fs::create_dir_all(&talents).unwrap();
        write_json(
            &talents.join("sense.json"),
            json!({"meeting_detected":true}),
        );
        write_json(&talents.join("speaker_labels.json"), json!({"labels":[]}));
        write_json(&talents.join("speakers.json"), json!([]));
        write_unembedded_segment(&seg_dir, &[3, 3, 3]);

        apply_result(
            root.path(),
            &json!({"participation":[{"name":"Speaker 3","role":"attendee","source":"speaker_label"}]}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
            DAY,
            act_line.as_object().unwrap(),
        )
        .unwrap();

        let initial_row: Value = serde_json::from_str(
            fs::read_to_string(&act_path)
                .unwrap()
                .lines()
                .next()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(initial_row["participation"][0]["name"], "Speaker 3");
        assert_eq!(initial_row["participation"][0]["role"], "attendee");
        assert_eq!(initial_row["participation"][0]["entity_id"], Value::Null);

        fs::write(seg_dir.join("audio.npz"), b"").unwrap();
        write_json(
            &talents.join("speaker_labels.json"),
            json!({"labels":[
                {"sentence_id":1,"speaker":"bob","method":"acoustic","attribution_policy":2,"confidence":"high"},
                {"sentence_id":2,"speaker":"bob","method":"acoustic","attribution_policy":2,"confidence":"high"},
                {"sentence_id":3,"speaker":"bob","method":"acoustic","attribution_policy":2,"confidence":"high"},
            ]}),
        );

        let count =
            solstone_core_speaker_resolve::activity_reresolution::reresolve_changed_segments(
                root.path(),
                &[
                    solstone_core_speaker_resolve::activity_reresolution::ChangedSegment {
                        day: DAY.to_owned(),
                        stream: "_default".to_owned(),
                        segment_key: SEGMENT.to_owned(),
                    },
                ],
                &["bob".to_owned()],
            )
            .unwrap();
        assert_eq!(count, 1);

        let updated_row: Value = serde_json::from_str(
            fs::read_to_string(&act_path)
                .unwrap()
                .lines()
                .next()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(updated_row["participation"][0]["name"], "Bob Smith");
        assert_eq!(updated_row["participation"][0]["entity_id"], "bob");
        assert_eq!(updated_row["participation"][0]["role"], "attendee");
    }

    #[test]
    fn numbered_voice_in_conversation_or_non_meeting_is_never_heard_or_attending() {
        // Arm A: Conversation
        {
            let root = tempfile::tempdir().unwrap();
            write_participation_fixture(root.path(), json!({}), json!([]));
            setup_segment(
                root.path(),
                SEGMENT,
                false,
                Some("social"),
                json!([
                    {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                    {"speaker": "person", "method": "acoustic_cluster","attribution_policy":2,"confidence":"high"},
                ]),
                &["Good morning, how are things going?", "Working on roadmap."],
                None,
            );
            write_unembedded_segment(
                &root.path().join(format!("chronicle/{DAY}/{SEGMENT}")),
                &[3, 3, 3],
            );
            let entries = apply_for_activity(
                root.path(),
                &activity(),
                &[
                    json!({"name":"Ada Lovelace","role":"mentioned","source":"transcript"}),
                    json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
                ],
            );
            assert_eq!(entries[0]["name"], "Ada Lovelace");
            assert_eq!(entries[0]["role"], "heard");
            assert_eq!(entries[0]["entity_id"], "person");

            assert_eq!(entries.len(), 1, "{entries:?}");
        }

        // Arm B: Non-meeting, not conversation
        {
            let root = tempfile::tempdir().unwrap();
            write_participation_fixture(root.path(), json!({}), json!([]));
            setup_segment(
                root.path(),
                SEGMENT,
                false,
                Some("coding"),
                json!([]),
                &["fn main() {}"],
                None,
            );
            write_unembedded_segment(
                &root.path().join(format!("chronicle/{DAY}/{SEGMENT}")),
                &[3, 3, 3],
            );
            let entry = apply(
                root.path(),
                json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
            );
            assert!(entry.is_null(), "{entry}");
        }
    }

    #[test]
    fn a_heard_voice_never_names_a_screen_or_mentioned_entry() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_heard_fixture(root.path(), grace_heard_twice());

        for entry in [
            json!({"name":"Grace","role":"mentioned","source":"voice"}),
            json!({"name":"Grace","role":"attendee","source":"screen"}),
        ] {
            let entry = apply(root.path(), entry);
            assert_eq!(entry["entity_id"], Value::Null);
        }
    }

    #[test]
    fn non_speaker_tool_reference_is_not_linked_as_person_while_generic_resolution_stays_intact() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));

        let entry = apply(
            root.path(),
            json!({"name":"Deploy Bot","role":"attendee","source":"manual"}),
        );

        assert_eq!(entry["entity_id"], Value::Null);
        assert_eq!(entry["role"], "attendee");
        // Generic resolution used by story relations still resolves Tool entities.
        let detected = crate::detected_resolution_entities(root.path(), FACET, DAY).unwrap();
        let resolved = solstone_core_entity::resolve_activity_name(
            root.path(),
            "Deploy Bot",
            &detected,
            FACET,
            json!({"lane":"talent.story","facet":FACET,"day":DAY,"record_id":"activity","field":"relations"}),
            90.0,
        )
        .unwrap();
        assert_eq!(resolved.as_deref(), Some("tool"));
    }
    fn apply_all(root: &Path, entries: Value) -> Vec<(String, String, String)> {
        apply_result(
            root,
            &json!({"participation":entries}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root, FACET).unwrap(),
            DAY,
            &activity(),
        )
        .expect("participation applies");
        let activity_path = root.join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let activity: Value = serde_json::from_str(
            fs::read_to_string(activity_path)
                .unwrap()
                .lines()
                .next()
                .unwrap(),
        )
        .unwrap();
        activity["participation"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["name"].as_str().unwrap().to_owned(),
                    e["role"].as_str().unwrap().to_owned(),
                    e["source"].as_str().unwrap().to_owned(),
                )
            })
            .collect()
    }

    fn write_sense_entities(root: &Path, meeting: bool, entities: Value) {
        write_json(
            &root.join(format!("chronicle/{DAY}/{SEGMENT}/talents/sense.json")),
            json!({"meeting_detected":meeting,"entities":entities}),
        );
    }

    fn write_screen(root: &Path) {
        fs::write(
            root.join(format!("chronicle/{DAY}/{SEGMENT}/tmux_1_screen.jsonl")),
            "{}\n",
        )
        .unwrap();
    }

    fn row(name: &str, role: &str, source: &str) -> Value {
        json!({"name":name,"role":role,"source":source,"confidence":0.7,"context":"","entity_id":null})
    }

    fn owned(rows: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
        rows.iter()
            .map(|(a, b, c)| ((*a).to_owned(), (*b).to_owned(), (*c).to_owned()))
            .collect()
    }

    #[test]
    fn a_call_recorded_without_audio_lists_its_tiles_as_seen_attendees() {
        // A phone screen recording of a video call with no audio: the call's
        // tiles name Ada, so she attended, but nothing was heard.
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!(["Ada Lovelace"]));
        write_screen(root.path());
        let entry = apply(
            root.path(),
            json!({"name":"Ada Lovelace","role":"attendee","source":"speaker_label"}),
        );
        assert_eq!(entry["role"], "attendee");
        assert_eq!(entry["source"], "screen");

        // The same call with its audio keeps the label.
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!(["Ada Lovelace"]));
        write_screen(root.path());
        write_transcript(root.path(), &["Let's start with the roadmap."]);
        let entry = apply(
            root.path(),
            json!({"name":"Ada Lovelace","role":"attendee","source":"speaker_label"}),
        );
        assert_eq!(entry["role"], "attendee");
        assert_eq!(entry["source"], "speaker_label");
    }

    #[test]
    fn names_an_activity_only_showed_on_screen_are_visible() {
        // #404 case 2: authors from an on-screen literature search, listed as mentioned.
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!({}));
        write_screen(root.path());
        // Sense written before `visible` existed, a screen name mislabelled as heard.
        write_sense_entities(
            root.path(),
            false,
            json!([
                {"name":"Cifka","role":"mentioned","source":"voice"},
                {"name":"Suda","role":"visible","source":"screen"}
            ]),
        );
        assert_eq!(
            apply_all(
                root.path(),
                json!([
                    row("Cifka", "mentioned", "voice"),
                    row("Suda", "mentioned", "screen")
                ])
            ),
            owned(&[
                ("Cifka", "visible", "screen"),
                ("Suda", "visible", "screen")
            ])
        );
    }

    #[test]
    fn names_a_browser_only_activity_showed_are_visible() {
        // #404, 10-31 follow-up: a person a shop is named after, listed as mentioned
        // on an activity whose only input was the browser.
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!({}));
        fs::write(
            root.path()
                .join(format!("chronicle/{DAY}/{SEGMENT}/browser_pages.jsonl")),
            "{}\n",
        )
        .unwrap();
        write_sense_entities(root.path(), false, json!([]));
        assert_eq!(
            apply_all(
                root.path(),
                json!([row("Mara Quinn", "mentioned", "screen")])
            ),
            owned(&[("Mara Quinn", "visible", "screen")])
        );
    }

    #[test]
    fn a_name_that_was_said_stays_mentioned_beside_a_screen() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!({}));
        write_transcript(root.path(), &["Ada said the draft is ready."]);
        write_screen(root.path());
        write_sense_entities(
            root.path(),
            false,
            json!([
                {"name":"Ada Lovelace","role":"mentioned","source":"voice"},
                {"name":"Cifka","role":"visible","source":"screen"}
            ]),
        );
        assert_eq!(
            apply_all(
                root.path(),
                json!([
                    row("Ada Lovelace", "mentioned", "voice"),
                    row("Cifka", "mentioned", "transcript"),
                    row("Grace Hopper", "mentioned", "transcript")
                ])
            ),
            owned(&[
                ("Ada Lovelace", "mentioned", "voice"),
                ("Cifka", "visible", "screen"),
                // Neither said nor seen by Sense: the model's call stands.
                ("Grace Hopper", "mentioned", "transcript"),
            ])
        );
    }

    #[test]
    fn a_glow_camera_shows_only_what_sense_saw_and_nobody_said() {
        // A glow: spoken text and camera frames, no audio transcript the hook reads.
        enum Frames {
            Raw,
            Described,
            None,
        }
        let glow = |frames: Frames| {
            let root = tempfile::tempdir().unwrap();
            write_participation_fixture(root.path(), json!({}), json!({}));
            let segment = root.path().join(format!("chronicle/{DAY}/{SEGMENT}"));
            fs::write(segment.join("glow-0.gtext"), "{}\n").unwrap();
            match frames {
                Frames::Raw => fs::write(segment.join("glow-1.gframe"), "").unwrap(),
                Frames::Described => fs::write(
                    segment.join("glow-1.gtext"),
                    "{\"raw\":\"glow-1.gframe\"}\n",
                )
                .unwrap(),
                Frames::None => {}
            }
            write_sense_entities(
                root.path(),
                false,
                json!([
                    {"name":"Suda","role":"visible","source":"screen"},
                    // A town of the same name was said. That says nothing of him.
                    {"name":"Suda","type":"Place","role":"mentioned","source":"transcript"},
                    {"name":"Ada Lovelace","role":"mentioned","source":"voice"},
                    {"name":"Mara Quinn","role":"mentioned","source":"transcript"}
                ]),
            );
            apply_all(
                root.path(),
                json!([
                    row("Suda", "mentioned", "transcript"),
                    row("Ada Lovelace", "mentioned", "voice"),
                    row("Mara Quinn", "mentioned", "transcript")
                ]),
            )
        };
        // After its frame file is released, the description still counts.
        assert_eq!(
            glow(Frames::Described),
            owned(&[
                ("Suda", "visible", "screen"),
                ("Ada Lovelace", "mentioned", "voice"),
                ("Mara Quinn", "mentioned", "transcript"),
            ])
        );
        assert_eq!(
            glow(Frames::Raw),
            owned(&[
                ("Suda", "visible", "screen"),
                ("Ada Lovelace", "mentioned", "voice"),
                ("Mara Quinn", "mentioned", "transcript"),
            ])
        );
        assert_eq!(
            glow(Frames::None),
            owned(&[
                ("Suda", "mentioned", "transcript"),
                ("Ada Lovelace", "mentioned", "voice"),
                ("Mara Quinn", "mentioned", "transcript"),
            ])
        );
    }

    #[test]
    fn without_a_screen_nothing_is_visible() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!({}));
        write_transcript(root.path(), &["Ada called about the orchard."]);
        write_sense_entities(
            root.path(),
            false,
            json!([{"name":"Atlas","role":"mentioned","source":"screen"}]),
        );
        assert_eq!(
            apply_all(root.path(), json!([row("Atlas", "mentioned", "screen")])),
            owned(&[("Atlas", "mentioned", "screen")])
        );
    }

    fn setup_segment(
        root: &Path,
        segment: &str,
        meeting: bool,
        content_type: Option<&str>,
        labels: Value,
        sentences: &[&str],
        visual_file: Option<&str>,
    ) {
        let talents = root.join(format!("chronicle/{DAY}/{segment}/talents"));
        fs::create_dir_all(&talents).unwrap();
        let mut sense = json!({"meeting_detected": meeting});
        if let Some(ct) = content_type {
            sense["content_type"] = json!(ct);
        }
        write_json(&talents.join("sense.json"), sense);
        write_json(
            &talents.join("speaker_labels.json"),
            json!({"labels": labels}),
        );
        write_json(&talents.join("speakers.json"), json!([]));
        if !sentences.is_empty() {
            let mut text = json!({"raw":"fixture"}).to_string() + "\n";
            for sentence in sentences {
                text += &(json!({"start":"00:00:01","text":sentence}).to_string() + "\n");
            }
            fs::write(
                root.join(format!("chronicle/{DAY}/{segment}/audio.jsonl")),
                text,
            )
            .unwrap();
        }
        if let Some(vf) = visual_file {
            fs::write(root.join(format!("chronicle/{DAY}/{segment}/{vf}")), "{}\n").unwrap();
        }
    }

    fn setup_activity(root: &Path, segments: &[&str]) -> Map<String, Value> {
        let activity_path = root.join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        let act = json!({"id":"activity","segments": segments});
        fs::write(activity_path, format!("{act}\n")).unwrap();
        act.as_object().unwrap().clone()
    }

    fn apply_for_activity(root: &Path, act: &Map<String, Value>, entries: &[Value]) -> Vec<Value> {
        apply_result(
            root,
            &json!({"participation": entries}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root, FACET).unwrap(),
            DAY,
            act,
        )
        .expect("participation applies");
        let act_id = act.get("id").and_then(Value::as_str).unwrap();
        let activity_path = root.join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let row: Value = fs::read_to_string(activity_path)
            .expect("activity reads")
            .lines()
            .find_map(|line| {
                let v: Value = serde_json::from_str(line).ok()?;
                (v.get("id").and_then(Value::as_str) == Some(act_id)).then_some(v)
            })
            .expect("activity found");
        row["participation"].as_array().cloned().unwrap_or_default()
    }

    #[test]
    fn conversation_segment_acoustic_matches_become_heard() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        setup_segment(
            root.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic_cluster","attribution_policy":2,"confidence":"high"},
            ]),
            &["Good morning, how are things going?", "Working on roadmap."],
            None,
        );
        let entry = apply(
            root.path(),
            json!({
                "name": "Ada Lovelace",
                "role": "mentioned",
                "source": "transcript",
                "confidence": 0.85,
                "context": "Discussed roadmap",
            }),
        );
        assert_eq!(entry["role"], "heard");
        assert_eq!(entry["source"], "voice");
        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["confidence"], 0.85);
        assert_eq!(entry["context"], "Discussed roadmap");
    }

    /// Mark the stored activity a recording, or not, as the owner said.
    fn set_playback(root: &Path, playback: bool) {
        let path = root.join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let mut row: Value =
            serde_json::from_str(fs::read_to_string(&path).unwrap().lines().next().unwrap())
                .unwrap();
        row["playback"] = Value::Bool(playback);
        fs::write(path, format!("{row}\n")).unwrap();
    }

    fn roles(entries: &[Value]) -> Vec<(String, String)> {
        entries
            .iter()
            .map(|entry| {
                (
                    entry["name"].as_str().unwrap_or_default().to_owned(),
                    entry["role"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect()
    }

    #[test]
    fn a_recording_has_no_one_present_even_a_voice_the_conversation_heard() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        setup_segment(
            root.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic_cluster","attribution_policy":2,"confidence":"high"},
            ]),
            &["Good morning, how are things going?", "Working on roadmap."],
            None,
        );
        set_playback(root.path(), true);
        let entries = apply_for_activity(
            root.path(),
            &activity(),
            &[
                json!({"name":"Ada Lovelace","role":"mentioned","source":"transcript"}),
                json!({"name":"Speaker 1","role":"attendee","source":"voice"}),
            ],
        );
        assert_eq!(
            roles(&entries),
            [("Ada Lovelace".to_owned(), "mentioned".to_owned())]
        );
    }

    #[test]
    fn a_recording_turns_a_corroborated_attendee_into_a_mention() {
        for playback in [false, true] {
            let root = tempfile::tempdir().unwrap();
            write_heard_fixture(root.path(), grace_heard_twice());
            write_unembedded_segment(
                &root.path().join(format!("chronicle/{DAY}/{SEGMENT}")),
                &[3, 3],
            );
            set_playback(root.path(), playback);
            let entries = apply_for_activity(
                root.path(),
                &activity(),
                &[
                    json!({"name":"Grace Hopper","role":"attendee","source":"voice"}),
                    json!({"name":"Speaker 3","role":"attendee","source":"speaker_label"}),
                ],
            );
            let expected: &[(&str, &str)] = if playback {
                &[("Grace Hopper", "mentioned")]
            } else {
                &[("Grace Hopper", "attendee"), ("Speaker 3", "attendee")]
            };
            assert_eq!(
                roles(&entries),
                expected
                    .iter()
                    .map(|(name, role)| ((*name).to_owned(), (*role).to_owned()))
                    .collect::<Vec<_>>(),
                "{playback}"
            );
            assert_eq!(entries[0]["entity_id"], "grace", "{playback}");
        }
    }

    #[test]
    fn conversation_segment_user_assigned_line_becomes_heard() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        setup_segment(
            root.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([{"speaker": "person", "method": "user_assigned"}]),
            &["Working on roadmap."],
            None,
        );
        let entry = apply(
            root.path(),
            json!({
                "name": "Ada Lovelace",
                "role": "mentioned",
                "source": "transcript",
                "confidence": 0.85,
                "context": "Discussed roadmap",
            }),
        );
        assert_eq!(entry["role"], "heard");
        assert_eq!(entry["source"], "voice");
        assert_eq!(entry["entity_id"], "person");
        assert_eq!(entry["confidence"], 0.85);
        assert_eq!(entry["context"], "Discussed roadmap");
    }

    #[test]
    fn unresolved_name_resolution_and_ambiguity_in_conversation() {
        // 3a: Answering to exactly one conversation-segment voice
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        write_entity(root.path(), "grace", "Grace Hopper", "Person");
        setup_segment(
            root.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Hello.", "Good to hear from you."],
            None,
        );
        let entry = apply(
            root.path(),
            json!({
                "name": "Grace Hopper",
                "role": "mentioned",
                "source": "transcript",
                "confidence": 0.8,
                "context": "Spoke in convo",
            }),
        );
        assert_eq!(entry["entity_id"], "grace");
        assert_eq!(entry["role"], "heard");
        assert_eq!(entry["source"], "voice");

        // 3b: Name answering only to a voice heard outside conversation segments
        let root2 = tempfile::tempdir().unwrap();
        write_participation_fixture(root2.path(), json!({}), json!([]));
        write_entity(root2.path(), "grace", "Grace Hopper", "Person");
        let act2 = setup_activity(root2.path(), &[SEGMENT, "100000_60"]);
        setup_segment(
            root2.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([]),
            &["Chatting in hallway."],
            None,
        );
        setup_segment(
            root2.path(),
            "100000_60",
            false,
            Some("coding"),
            json!([
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Coding quietly."],
            None,
        );
        let entries2 = apply_for_activity(
            root2.path(),
            &act2,
            &[json!({
                "name": "Grace Hopper",
                "role": "mentioned",
                "source": "transcript",
            })],
        );
        // A known person's full name links to them; a voice heard outside the
        // conversation still does not make them heard.
        assert_eq!(entries2[0]["entity_id"], "grace");
        assert_eq!(entries2[0]["role"], "mentioned");

        // 3c: Two conversation-segment voices answer to the name
        let root3 = tempfile::tempdir().unwrap();
        write_participation_fixture(root3.path(), json!({}), json!([]));
        write_entity(root3.path(), "grace", "Grace Hopper", "Person");
        write_entity(root3.path(), "grace-brewster", "Grace Brewster", "Person");
        setup_segment(
            root3.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "grace-brewster", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "grace-brewster", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Hello.", "Good to hear from you."],
            None,
        );
        let entry3 = apply(
            root3.path(),
            json!({
                "name": "Grace",
                "role": "mentioned",
                "source": "transcript",
            }),
        );
        assert_eq!(entry3["entity_id"], Value::Null);
        assert_ne!(entry3["role"], "heard");
    }

    #[test]
    fn conversation_segment_voice_wins_over_screen_in_another_segment() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        let act = setup_activity(root.path(), &[SEGMENT, "100000_60"]);
        setup_segment(
            root.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Let us chat about the system.", "Sounds good."],
            None,
        );
        setup_segment(
            root.path(),
            "100000_60",
            false,
            Some("coding"),
            json!([]),
            &[],
            Some("screen.jsonl"),
        );
        let sense2_path = root
            .path()
            .join("chronicle")
            .join(DAY)
            .join("100000_60")
            .join("talents/sense.json");
        write_json(
            &sense2_path,
            json!({
                "meeting_detected": false,
                "content_type": "coding",
                "entities": [
                    {"name": "Ada Lovelace", "role": "visible", "source": "screen"}
                ]
            }),
        );
        let entries = apply_for_activity(
            root.path(),
            &act,
            &[json!({
                "name": "Ada Lovelace",
                "role": "mentioned",
                "source": "screen",
            })],
        );
        assert_eq!(entries[0]["role"], "heard");
        assert_eq!(entries[0]["source"], "voice");
        assert_eq!(entries[0]["entity_id"], "person");
    }

    #[test]
    fn non_meeting_conversation_voice_line_thresholds() {
        // 5a: Zero matched lines -> becomes mentioned
        let root1 = tempfile::tempdir().unwrap();
        write_participation_fixture(root1.path(), json!({}), json!([]));
        setup_segment(
            root1.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([]),
            &["Chatting."],
            None,
        );
        let entry1 = apply(
            root1.path(),
            json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"}),
        );
        assert_eq!(entry1["role"], "mentioned");

        // 5b: One acoustic line -> not heard, becomes mentioned
        let root2 = tempfile::tempdir().unwrap();
        write_participation_fixture(root2.path(), json!({}), json!([]));
        setup_segment(
            root2.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([{"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"}]),
            &["Chatting."],
            None,
        );
        let entry2 = apply(
            root2.path(),
            json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"}),
        );
        assert_eq!(entry2["role"], "mentioned");

        // 5c: 1 line in conversation segment + 1 line in non-conversation segment -> not heard
        let root3 = tempfile::tempdir().unwrap();
        write_participation_fixture(root3.path(), json!({}), json!([]));
        let act3 = setup_activity(root3.path(), &[SEGMENT, "100000_60"]);
        setup_segment(
            root3.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([{"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"}]),
            &["Convo line."],
            None,
        );
        setup_segment(
            root3.path(),
            "100000_60",
            false,
            Some("coding"),
            json!([{"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"}]),
            &["Coding line."],
            None,
        );
        let entries3 = apply_for_activity(
            root3.path(),
            &act3,
            &[json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"})],
        );
        assert_eq!(entries3[0]["role"], "mentioned");
    }

    #[test]
    fn conversation_segment_disqualified_by_visual_files_or_empty_speech() {
        // 6a: social with screen.jsonl
        let root1 = tempfile::tempdir().unwrap();
        write_participation_fixture(root1.path(), json!({}), json!([]));
        setup_segment(
            root1.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Speaking."],
            Some("screen.jsonl"),
        );
        let entry1 = apply(
            root1.path(),
            json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"}),
        );
        assert_eq!(entry1["role"], "mentioned");

        // 6b: social with browser_pages.jsonl
        let root2 = tempfile::tempdir().unwrap();
        write_participation_fixture(root2.path(), json!({}), json!([]));
        setup_segment(
            root2.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Speaking."],
            Some("browser_pages.jsonl"),
        );
        let entry2 = apply(
            root2.path(),
            json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"}),
        );
        assert_eq!(entry2["role"], "mentioned");

        // 6c: social with empty speech (no transcript rows)
        let root3 = tempfile::tempdir().unwrap();
        write_participation_fixture(root3.path(), json!({}), json!([]));
        setup_segment(
            root3.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &[],
            None,
        );
        let entry3 = apply(
            root3.path(),
            json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"}),
        );
        assert_eq!(entry3["role"], "mentioned");
    }

    #[test]
    fn voices_matched_only_in_non_conversation_segment_are_not_heard() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        let act = setup_activity(root.path(), &[SEGMENT, "100000_60"]);
        setup_segment(
            root.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([]),
            &["Speaking in conversation."],
            None,
        );
        setup_segment(
            root.path(),
            "100000_60",
            false,
            Some("coding"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Speaking in coding."],
            None,
        );
        let entries = apply_for_activity(
            root.path(),
            &act,
            &[json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"})],
        );
        assert_eq!(entries[0]["role"], "mentioned");
    }

    #[test]
    fn meeting_segment_in_activity_disables_heard_gate_and_applies_meeting_rules() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        let act = setup_activity(root.path(), &[SEGMENT, "100000_60"]);
        setup_segment(
            root.path(),
            SEGMENT,
            true,
            Some("meeting"),
            json!([]),
            &["Meeting speech."],
            None,
        );
        setup_segment(
            root.path(),
            "100000_60",
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Convo speech."],
            None,
        );
        let entries1 = apply_for_activity(
            root.path(),
            &act,
            &[json!({"name": "Ada Lovelace", "role": "attendee", "source": "voice"})],
        );
        assert_eq!(entries1[0]["role"], "attendee");

        let entries2 = apply_for_activity(
            root.path(),
            &act,
            &[json!({"name": "Ada Lovelace", "role": "mentioned", "source": "transcript"})],
        );
        assert_eq!(entries2[0]["role"], "mentioned");
    }

    #[test]
    fn model_omitted_person_is_not_appended() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!([]));
        write_entity(root.path(), "grace", "Grace Hopper", "Person");
        setup_segment(
            root.path(),
            SEGMENT,
            false,
            Some("social"),
            json!([
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "person", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
                {"speaker": "grace", "method": "acoustic","attribution_policy":2,"confidence":"high"},
            ]),
            &["Ada and Grace talking."],
            None,
        );
        let entries = apply_for_activity(
            root.path(),
            &activity(),
            &[json!({
                "name": "Ada Lovelace",
                "role": "mentioned",
                "source": "transcript",
            })],
        );
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["entity_id"], "person");
        assert_eq!(entries[0]["role"], "heard");
    }

    mod who_spoke {
        use solstone_core_speaker_id::owner_line_labels::{
            LineFingerprint, OwnerLineEntry, encode_owner_line_labels, owner_line_labels_path,
        };

        use super::*;

        const LINES: [&str; 3] = [
            r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"Let us begin"}"#,
            r#"{"start":"00:00:02","speaker":2,"sentence_id":2,"text":"I will send it"}"#,
            r#"{"start":"00:00:03","speaker":1,"sentence_id":3,"text":"Sounds good"}"#,
        ];

        /// Quinn heard by voice on lines 1 and 3, the owner matched on line 2.
        fn attributed(root: &Path) -> std::path::PathBuf {
            write_principal(root, "owner", "Olive Owner");
            write_entity(root, "quinn", "Quinn", "Person");
            write_entity(root, "pat", "Pat", "Person");
            let dir = root.join(format!("chronicle/{DAY}/{SEGMENT}"));
            fs::create_dir_all(dir.join("talents")).unwrap();
            let mut jsonl = String::from("{\"raw\":\"audio.m4a\"}\n");
            for line in LINES {
                jsonl.push_str(line);
                jsonl.push('\n');
            }
            fs::write(dir.join("audio.jsonl"), jsonl).unwrap();
            write_json(
                &dir.join("talents/speaker_labels.json"),
                json!({"labels": [
                    {"sentence_id": 1, "speaker": "quinn", "method": "acoustic", "confidence": "high","attribution_policy":2},
                    {"sentence_id": 2, "speaker": "owner", "method": "owner_centroid", "confidence": "high","attribution_policy":2},
                    {"sentence_id": 3, "speaker": "quinn", "method": "acoustic", "confidence": "high","attribution_policy":2}
                ]}),
            );
            dir
        }

        fn entry(line: usize, speaker: Option<&str>) -> OwnerLineEntry {
            let Value::Object(record) = serde_json::from_str(LINES[line - 1]).unwrap() else {
                unreachable!()
            };
            OwnerLineEntry {
                source: "audio".to_owned(),
                sentence_id: line as i64,
                fingerprint: LineFingerprint::of_record(&record),
                speaker: speaker.map(str::to_owned),
                set_at: "2026-10-31T12:00:00Z".to_owned(),
            }
        }

        fn answer(dir: &Path, entries: &[OwnerLineEntry]) {
            fs::write(
                owner_line_labels_path(dir),
                encode_owner_line_labels(entries),
            )
            .unwrap();
        }

        fn people() -> solstone_core_transcripts::VoiceNames {
            solstone_core_transcripts::VoiceNames {
                principal: "owner".to_owned(),
                owner_voice_confirmed: false,
                people: [
                    ("quinn".to_owned(), "Quinn".to_owned()),
                    ("pat".to_owned(), "Pat".to_owned()),
                ]
                .into(),
                owner_name: None,
            }
        }

        fn readers(root: &Path) -> (Vec<NumericLine>, Vec<(String, bool)>) {
            (
                collect_numbered_lines(
                    root,
                    DAY,
                    &[SEGMENT],
                    None,
                    crate::transcript::voice_names(root),
                )
                .unwrap()
                .lines,
                voice_labels(root, DAY, SEGMENT, None, &people()),
            )
        }

        fn line(number: i64, owner: bool) -> NumericLine {
            NumericLine {
                number,
                owner,
                answered: false,
            }
        }

        #[test]
        fn participation_follows_the_owners_answers() {
            let root = tempfile::tempdir().unwrap();
            let dir = attributed(root.path());
            let before = (
                vec![line(2, false)],
                vec![("quinn".to_owned(), false), ("quinn".to_owned(), false)],
            );
            assert_eq!(readers(root.path()), before);

            // Quinn's first line was the owner's, the owner's line was Pat's,
            // and Quinn's second line was someone the owner doesn't know.
            answer(
                &dir,
                &[
                    entry(1, Some("owner")),
                    entry(2, Some("pat")),
                    entry(3, None),
                ],
            );
            let (numbered, voices) = readers(root.path());
            assert_eq!(voices, vec![("pat".to_owned(), true)]);
            assert_eq!(numbered, vec![line(1, false)]);

            // The owner's line marked unknown counts toward its Speaker N; the
            // line the owner claimed does not.
            answer(&dir, &[entry(1, Some("owner")), entry(2, None)]);
            let (numbered, voices) = readers(root.path());
            assert_eq!(numbered, vec![line(2, false)]);
            assert_eq!(voices, vec![("quinn".to_owned(), false)]);

            fs::remove_file(owner_line_labels_path(&dir)).unwrap();
            assert_eq!(readers(root.path()), before);
        }

        #[test]
        fn participation_hears_an_answer_on_a_segment_without_labels() {
            let root = tempfile::tempdir().unwrap();
            let dir = attributed(root.path());
            fs::remove_file(dir.join("talents/speaker_labels.json")).unwrap();
            let before = (vec![line(1, false), line(2, false), line(1, false)], vec![]);
            assert_eq!(readers(root.path()), before);

            answer(&dir, &[entry(1, Some("pat"))]);
            assert_eq!(
                readers(root.path()),
                (
                    vec![line(2, false), line(1, false)],
                    vec![("pat".to_owned(), true)]
                )
            );
        }

        #[test]
        fn unreadable_or_inert_answers_in_participation() {
            let root = tempfile::tempdir().unwrap();
            let dir = attributed(root.path());
            fs::write(owner_line_labels_path(&dir), "not a record").unwrap();
            assert_eq!(
                readers(root.path()),
                (vec![line(1, false), line(2, false), line(1, false)], vec![])
            );

            let mut changed = entry(2, Some("pat"));
            changed.fingerprint.text_sha256 = "0".repeat(64);
            answer(&dir, &[changed]);
            assert_eq!(
                readers(root.path()),
                (
                    vec![line(2, false)],
                    vec![("quinn".to_owned(), false), ("quinn".to_owned(), false)]
                )
            );
        }
    }

    #[test]
    fn multi_word_owner_given_name_and_short_sounds_like_dropped_unless_contact_collides() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_json(
            &root.path().join("config/journal.json"),
            json!({"identity":{"name":"Will Sterling"}}),
        );
        // Dangling detected slug for the owner's given name must not intercept the pre-resolution filter.
        fs::write(
            root.path()
                .join(format!("facets/{FACET}/entities/{DAY}.jsonl")),
            format!("{}\n", json!({"id":"will","name":"Will","type":"Person"})),
        )
        .unwrap();

        let _ = apply_all(
            root.path(),
            json!([
                {"name":"Will","role":"mentioned","source":"transcript"},
                {"name":"Willy","role":"mentioned","source":"transcript"},
                {"name":"Will S","role":"mentioned","source":"screen"},
                {"name":"Will Sterling","role":"mentioned","source":"transcript"},
                {"name":"Ada Lovelace","role":"mentioned","source":"transcript"},
            ]),
        );
        let stored_rows: Vec<(String, String, String)> =
            stored_record(root.path())["participation"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    (
                        e["name"].as_str().unwrap().to_owned(),
                        e["role"].as_str().unwrap().to_owned(),
                        e["entity_id"].as_str().unwrap_or_default().to_owned(),
                    )
                })
                .collect();
        assert_eq!(
            stored_rows,
            vec![("Ada Lovelace".into(), "mentioned".into(), "person".into())]
        );

        // Adding an admitted non-principal Person named "Will Adams" protects
        // "Will" and "Willy" from being swallowed as the owner, while "Will Sterling" stays excluded.
        write_entity(root.path(), "will_adams", "Will Adams", "Person");
        let _ = apply_all(
            root.path(),
            json!([
                {"name":"Will","role":"mentioned","source":"transcript"},
                {"name":"Willy","role":"mentioned","source":"transcript"},
                {"name":"Will Sterling","role":"mentioned","source":"transcript"},
                {"name":"Ada Lovelace","role":"mentioned","source":"transcript"},
            ]),
        );
        let rows_with_contact: Vec<(String, String, String)> =
            stored_record(root.path())["participation"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    (
                        e["name"].as_str().unwrap().to_owned(),
                        e["role"].as_str().unwrap().to_owned(),
                        e["entity_id"].as_str().unwrap_or_default().to_owned(),
                    )
                })
                .collect();
        assert!(rows_with_contact.iter().any(|(n, _, _)| n == "Will"));
        assert!(rows_with_contact.iter().any(|(n, _, _)| n == "Willy"));
        assert!(
            !rows_with_contact
                .iter()
                .any(|(n, _, _)| n == "Will Sterling")
        );
        assert!(
            rows_with_contact
                .iter()
                .any(|(n, _, id)| n == "Ada Lovelace" && id == "person")
        );
    }

    #[test]
    fn participation_links_only_unblocked_unretired_person_entities() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_json(
            &root.path().join("entities/blocked_p/entity.json"),
            json!({"id":"blocked_p","name":"Blocked Sam","type":"Person","blocked":true}),
        );
        write_json(
            &root.path().join("entities/al/entity.json"),
            json!({"id":"al","name":"Al","type":"Person"}),
        );
        write_json(
            &root.path().join("entities/retired.json"),
            json!({"ids":{"trashed_pat":{"state":"deleted","dir":"trashed_pat","name":"Pat Rivera"}}}),
        );
        let det_path = root
            .path()
            .join(format!("facets/{FACET}/entities/{DAY}.jsonl"));
        let mut det = fs::read_to_string(&det_path).unwrap();
        det.push_str(&format!(
            "{}\n{}\n",
            json!({"id":"trashed_pat","name":"Pat Rivera","type":"Person"}),
            json!({"id":"acme_cloud","name":"Acme Cloud","type":"Company"}),
        ));
        fs::write(&det_path, det).unwrap();

        let _ = apply_all(
            root.path(),
            json!([
                {"name":"Ada Lovelace","role":"mentioned","source":"transcript"},
                {"name":"Pat Rivera","role":"mentioned","source":"transcript"},
                {"name":"Unlisted Stranger","role":"mentioned","source":"transcript"},
                {"name":"Blocked Sam","role":"mentioned","source":"transcript"},
                {"name":"Deploy Bot","role":"mentioned","source":"transcript"},
                {"name":"Atlas","role":"mentioned","source":"transcript"},
                {"name":"Acme Cloud","role":"mentioned","source":"transcript"},
                {"name":"Al","role":"mentioned","source":"transcript"},
            ]),
        );
        let rows: Vec<(String, String, String)> = stored_record(root.path())["participation"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["name"].as_str().unwrap().to_owned(),
                    e["role"].as_str().unwrap().to_owned(),
                    e["entity_id"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            vec![
                ("Ada Lovelace".into(), "mentioned".into(), "person".into()),
                ("Pat Rivera".into(), "mentioned".into(), String::new()),
                (
                    "Unlisted Stranger".into(),
                    "mentioned".into(),
                    String::new()
                ),
                ("Blocked Sam".into(), "mentioned".into(), String::new()),
                ("Deploy Bot".into(), "mentioned".into(), String::new()),
                ("Atlas".into(), "mentioned".into(), String::new()),
                ("Acme Cloud".into(), "mentioned".into(), String::new()),
                ("Al".into(), "mentioned".into(), String::new()),
            ]
        );
    }

    /// Someone called Austin took part. Whatever the city of that name is saved
    /// as, they're the friend, saved or not, and never the city.
    #[test]
    fn someone_taking_part_is_never_a_place() {
        for (saved, expected) in [
            (vec![("austin__place", "Place")], "austin"),
            (
                vec![("austin__place", "Place"), ("austin", "Person")],
                "austin",
            ),
            // The owner made the entity a place, so it holds the plain id.
            (
                vec![("austin", "Place"), ("austin__person", "Person")],
                "austin__person",
            ),
            (vec![("austin", "Place")], ""),
        ] {
            let root = tempfile::tempdir().expect("temporary journal");
            write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
            for (id, kind) in &saved {
                write_entity(root.path(), id, "Austin", kind);
            }
            let rows = root
                .path()
                .join(format!("facets/{FACET}/entities/{DAY}.jsonl"));
            let mut day = fs::read_to_string(&rows).unwrap();
            for kind in ["Place", "Person"] {
                day += &format!("{}\n", json!({"id":"austin","name":"Austin","type":kind}));
            }
            fs::write(&rows, day).unwrap();
            let entry = apply(
                root.path(),
                json!({"name":"Austin","role":"mentioned","source":"transcript"}),
            );
            assert_eq!(
                entry["entity_id"].as_str().unwrap_or_default(),
                expected,
                "{saved:?}"
            );
        }
    }

    #[test]
    fn intra_activity_dedup_merges_by_entity_id_and_unambiguous_prefix_keeping_highest_role() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(
            root.path(),
            json!({"labels":[{"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"},{"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"}]}),
            json!([]),
        );
        write_entity(root.path(), "alex_stone", "Alex Stone", "Person");
        write_entity(root.path(), "alex_reed", "Alex Reed", "Person");

        apply_result(
            root.path(),
            &json!({
                "participation": [
                    {"name":"Ada Lovelace","role":"mentioned","source":"transcript","context":"shared draft"},
                    {"name":"Ada Lovelace","role":"attendee","source":"voice","context":""},
                    {"name":"Priya","role":"mentioned","source":"transcript","context":"asked a question"},
                    {"name":"Priya Patel","role":"visible","source":"screen","context":""},
                    {"name":"Alex","role":"mentioned","source":"transcript"},
                    {"name":"Alex Stone","role":"mentioned","source":"transcript"},
                    {"name":"Alex Reed","role":"mentioned","source":"transcript"}
                ]
            })
            .to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
            DAY,
            &activity(),
        )
        .expect("participation applies");

        let record = stored_record(root.path());
        let list = record["participation"].as_array().unwrap();
        // Ada Lovelace collapsed by entity_id to highest role ("attendee") with preserved context.
        let ada_rows: Vec<&Value> = list.iter().filter(|e| e["entity_id"] == "person").collect();
        assert_eq!(ada_rows.len(), 1);
        assert_eq!(ada_rows[0]["role"], "attendee");
        assert_eq!(ada_rows[0]["context"], "shared draft");

        // Unambiguous "Priya" -> "Priya Patel" collapsed keeping fuller name, higher role ("visible"), and context.
        let priya_rows: Vec<&Value> = list
            .iter()
            .filter(|e| e["name"].as_str().is_some_and(|n| n.starts_with("Priya")))
            .collect();
        assert_eq!(priya_rows.len(), 1);
        assert_eq!(priya_rows[0]["name"], "Priya Patel");
        assert_eq!(priya_rows[0]["role"], "visible");
        assert_eq!(priya_rows[0]["context"], "asked a question");

        // Ambiguous "Alex" with both "Alex Stone" and "Alex Reed" is NOT collapsed.
        let alex_names: Vec<&str> = list
            .iter()
            .filter_map(|e| e["name"].as_str())
            .filter(|n| n.starts_with("Alex"))
            .collect();
        assert_eq!(alex_names, vec!["Alex", "Alex Stone", "Alex Reed"]);
    }

    #[test]
    fn screen_and_transcript_attendees_corroborate_against_meeting_roster_and_calendar() {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_entity(root.path(), "grace", "Grace Hopper", "Person");
        write_entity(root.path(), "maya", "Maya Lin", "Person");
        write_entity(root.path(), "sam", "Sam Park", "Person");
        write_transcript(root.path(), &["Let's review the release checklist."]);
        // Video call screen frames list Ada Lovelace (tile) and Grace Hopper (presenter),
        // while Maya Lin and Sam Park are off-roster.
        fs::write(
            root.path()
                .join(format!("chronicle/{DAY}/{SEGMENT}/screen.jsonl")),
            format!(
                "{}\n",
                json!({
                    "timestamp": 1,
                    "content": {
                        "meeting": {
                            "participants": [{"name": "Ada Lovelace (You're presenting)"}],
                            "screen_share": {"presenter": "Grace Hopper"}
                        }
                    }
                })
            ),
        )
        .unwrap();

        let _ = apply_all(
            root.path(),
            json!([
                {"name":"Ada Lovelace","role":"attendee","source":"screen"},
                {"name":"Maya Lin","role":"attendee","source":"screen"},
                {"name":"Grace Hopper","role":"attendee","source":"transcript"},
                {"name":"Sam Park","role":"attendee","source":"transcript"},
            ]),
        );
        let rows: Vec<(String, String, String)> = stored_record(root.path())["participation"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["name"].as_str().unwrap().to_owned(),
                    e["role"].as_str().unwrap().to_owned(),
                    e["entity_id"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            vec![
                // On-tile screen attendee stays attendee even with 0 local voice turns.
                ("Ada Lovelace".into(), "attendee".into(), "person".into()),
                // Off-roster screen name demotes to visible.
                ("Maya Lin".into(), "visible".into(), "maya".into()),
                // Transcript attendee corroborated by meeting screen_share presenter stays attendee.
                ("Grace Hopper".into(), "attendee".into(), "grace".into()),
                // Uncorroborated transcript attendee demotes to mentioned.
                ("Sam Park".into(), "mentioned".into(), "sam".into()),
            ]
        );
    }

    #[test]
    fn passive_media_video_and_music_activities_demote_attendees_and_drop_numbered_speakers() {
        for kind in ["media", "video", "music"] {
            let root = tempfile::tempdir().expect("temporary journal");
            write_participation_fixture(
                root.path(),
                json!({"labels":[{"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"},{"speaker":"person","method":"acoustic","attribution_policy":2,"confidence":"high"}]}),
                json!([]),
            );
            rewrite_record(root.path(), |record| {
                record.insert("activity".to_owned(), json!(kind));
            });
            let mut act = activity();
            act.insert("activity".to_owned(), json!(kind));
            apply_result(
                root.path(),
                &json!({
                    "participation": [
                        {"name":"Ada Lovelace","role":"attendee","source":"voice"},
                        {"name":"Grace Hopper","role":"heard","source":"voice"},
                        {"name":"Speaker 1","role":"attendee","source":"speaker_label"}
                    ]
                })
                .to_string(),
                FACET,
                &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
                DAY,
                &act,
            )
            .expect("participation applies");

            let record = stored_record(root.path());
            let list = record["participation"].as_array().unwrap();
            let summary: Vec<(&str, &str)> = list
                .iter()
                .map(|e| (e["name"].as_str().unwrap(), e["role"].as_str().unwrap()))
                .collect();
            assert_eq!(
                summary,
                vec![("Ada Lovelace", "mentioned"), ("Grace Hopper", "mentioned")],
                "activity={kind}"
            );
        }
    }
    #[test]
    fn only_a_correspondent_read_from_the_exchange_outlives_a_result_that_omits_them() {
        let root = tempfile::tempdir().unwrap();
        write_participation_fixture(root.path(), json!({}), json!({}));
        let activity_path = root
            .path()
            .join(format!("facets/{FACET}/activities/{DAY}.jsonl"));
        let corresponded = |name: &str, context: &str| json!({"name":name,"role":"corresponded","source":"transcript","confidence":1.0,"context":context,"entity_id":null});
        let run = |held: Value, entries: Value| -> Vec<(String, String)> {
            let line = json!({"id":"activity","segments":[SEGMENT],"participation":held});
            fs::write(&activity_path, format!("{line}\n")).unwrap();
            apply_result(
                root.path(),
                &json!({"participation":entries}).to_string(),
                FACET,
                &solstone_core_facets::observe_facet_write_identity(root.path(), FACET).unwrap(),
                DAY,
                &activity(),
            )
            .unwrap();
            let text = fs::read_to_string(&activity_path).unwrap();
            let row: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
            let mut rows = row["participation"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    (
                        p["name"].as_str().unwrap().to_owned(),
                        p["role"].as_str().unwrap().to_owned(),
                    )
                })
                .collect::<Vec<_>>();
            rows.sort();
            rows
        };
        let pair = |name: &str, role: &str| (name.to_owned(), role.to_owned());
        let read = corresponded("Christopher Adams", EXCHANGE_RECIPIENT_CONTEXT);
        // The exchange says who it was written to; a result naming nobody
        // does not unsay it.
        assert_eq!(
            run(json!([read.clone()]), json!([])),
            [pair("Christopher Adams", "corresponded")]
        );
        // A `corresponded` row that came any other way is the talent's to drop.
        assert!(
            run(
                json!([corresponded("Christopher Adams", "They traded mail.")]),
                json!([])
            )
            .is_empty()
        );
        // The same person under a shorter name is one row, under the name the
        // talent gave, and it is still the exchange's reading the next time.
        let once = run(json!([read.clone()]), json!([mentioned("Chris Adams")]));
        assert_eq!(once, [pair("Chris Adams", "corresponded")]);
        let text = fs::read_to_string(&activity_path).unwrap();
        let row: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
        assert_eq!(run(row["participation"].clone(), json!([])), once);
        // A name a letter longer is someone else: each keeps their own row.
        let dan = corresponded("Dan Smith", EXCHANGE_SENDER_CONTEXT);
        assert_eq!(
            run(json!([dan]), json!([mentioned("Dana Smith")])),
            [
                pair("Dan Smith", "corresponded"),
                pair("Dana Smith", "mentioned")
            ]
        );
        // So are two rows the journal resolved to different people, even
        // under one name.
        let mut another = corresponded("Ada Lovelace", EXCHANGE_RECIPIENT_CONTEXT);
        another["entity_id"] = json!("another_ada");
        assert_eq!(
            run(json!([another]), json!([mentioned("Ada Lovelace")])).len(),
            2
        );
        // And two rows resolved to one person are one row, however the
        // exchange wrote the name.
        let mut initialed = corresponded("A. Lovelace", EXCHANGE_RECIPIENT_CONTEXT);
        initialed["entity_id"] = json!("person");
        assert_eq!(
            run(json!([initialed]), json!([mentioned("Ada Lovelace")])),
            [pair("Ada Lovelace", "corresponded")]
        );
    }

    #[test]
    fn a_short_form_is_a_first_name_cut_by_three_letters_or_more() {
        assert!(same_correspondent("Christopher Adams", "Chris Adams"));
        assert!(same_correspondent("Sam Reyes", "Samuel Reyes"));
        assert!(same_correspondent("Christopher Adams", "Christopher"));
        assert!(!same_correspondent("Dan Smith", "Dana Smith"));
        assert!(!same_correspondent("Paula Jones", "Paul Jones"));
        assert!(!same_correspondent("Chris Adams", "Chris Baker"));
    }

    #[test]
    fn voice_and_speaker_label_attendees_corroborate_against_meeting_roster_and_reject_off_roster()
    {
        let root = tempfile::tempdir().expect("temporary journal");
        write_participation_fixture(root.path(), json!({"labels":[]}), json!([]));
        write_entity(root.path(), "grace", "Grace Hopper", "Person");
        write_entity(root.path(), "maya", "Maya Lin", "Person");
        write_transcript(root.path(), &["Let's review the release checklist."]);
        fs::write(
            root.path()
                .join(format!("chronicle/{DAY}/{SEGMENT}/screen.jsonl")),
            format!(
                "{}\n",
                json!({
                    "timestamp": 1,
                    "content": {
                        "meeting": {
                            "participants": [{"name": "Ada Lovelace"}],
                            "screen_share": {"presenter": "Grace Hopper"}
                        }
                    }
                })
            ),
        )
        .unwrap();

        let _ = apply_all(
            root.path(),
            json!([
                {"name":"Ada Lovelace","role":"attendee","source":"voice"},
                {"name":"Grace Hopper","role":"attendee","source":"speaker_label"},
                {"name":"Maya Lin","role":"attendee","source":"voice"},
            ]),
        );
        let rows: Vec<(String, String, String)> = stored_record(root.path())["participation"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["name"].as_str().unwrap().to_owned(),
                    e["role"].as_str().unwrap().to_owned(),
                    e["entity_id"].as_str().unwrap_or_default().to_owned(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            vec![
                ("Ada Lovelace".into(), "attendee".into(), "person".into()),
                ("Grace Hopper".into(), "attendee".into(), "grace".into()),
                // Off-roster voice attendee with no voiceprint or intro still demotes to mentioned.
                ("Maya Lin".into(), "mentioned".into(), "maya".into()),
            ]
        );
    }

    #[test]
    fn roster_corroborates_rejects_same_first_name_off_roster_person() {
        let people = vec![
            solstone_core_entity::EntityResolutionEntity {
                id: Some("alex_chen".into()),
                name: "Alex Chen".into(),
                aka: vec![],
                emails: vec![],
                blocked: false,
            },
            solstone_core_entity::EntityResolutionEntity {
                id: Some("alex_rivera".into()),
                name: "Alex Rivera".into(),
                aka: vec![],
                emails: vec![],
                blocked: false,
            },
        ];
        let roster = MeetingRoster {
            has_meeting_frames: true,
            calendar: vec![solstone_core_facets::InvitedPerson {
                entity_id: "alex_chen".into(),
                name: "Alex Chen".into(),
            }],
            participants: vec!["Alex Chen (Host)".into()],
        };
        assert!(roster.corroborates("Alex", Some("alex_chen"), &people));
        assert!(!roster.corroborates("Alex", Some("alex_rivera"), &people));
        assert!(!roster.corroborates("Alex Rivera", Some("alex_rivera"), &people));
    }

    #[test]
    fn negatively_tested_voiceprint_blocks_speakers_json_override_in_apply_and_judge_again() {
        // Enrolled contact listed in speakers.json whose usable voiceprint was
        // tested with zero matches is demoted from attendee to mentioned.
        let root = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            root.path(),
            &["alex-stone"],
            json!({"labels": [], "tested_voiceprints": ["alex-stone"]}),
            json!(["Alex Stone"]),
        );
        let entry = apply(root.path(), alex_stone());
        assert_eq!(entry["entity_id"], "alex-stone");
        assert_eq!(entry["role"], "mentioned");

        // Same negative proof blocks judge_again from promoting an answered
        // ambiguity to attendee via speakers.json.
        let judge_root = tempfile::tempdir().expect("temporary journal");
        let jr = judge_root.path();
        heard_ada(jr);
        write_json(
            &jr.join(format!(
                "chronicle/{DAY}/{SEGMENT}/talents/speaker_labels.json"
            )),
            json!({"labels": [], "tested_voiceprints": ["person"]}),
        );
        answer_ada(jr, "person");
        assert_eq!(judged(jr), Rejudged::Changed);
        let rejudged = stored_record(jr)["participation"][0].clone();
        assert_eq!(rejudged["entity_id"], "person");
        assert_eq!(rejudged["role"], "mentioned");
    }

    #[test]
    fn tentative_candidate_or_positive_second_segment_or_absent_tested_keeps_attendee() {
        // 1. Tentative acoustic candidate (speaker: null, candidate: "alex-stone")
        // is NOT negative acoustic proof, so speakers.json still corroborates.
        let tentative = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            tentative.path(),
            &["alex-stone"],
            json!({
                "labels": [{"sentence_id": 1, "speaker": null, "candidate": "alex-stone", "method": "acoustic", "confidence": "medium", "attribution_policy": 2}],
                "tested_voiceprints": ["alex-stone"]
            }),
            json!(["Alex Stone"]),
        );
        let entry = apply(tentative.path(), alex_stone());
        assert_eq!(entry["role"], "attendee");

        // 2. Older speaker_labels.json without tested_voiceprints (or empty)
        // preserves speakers.json corroboration ("unknown is not no").
        let older = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            older.path(),
            &["alex-stone"],
            json!({"labels": [], "voiceprint_versions": {"alex-stone": 4}}),
            json!(["Alex Stone"]),
        );
        let entry = apply(older.path(), alex_stone());
        assert_eq!(entry["role"], "attendee");

        // 3. Negative proof on segment 1 combined with >= HEARD_LINES acoustic
        // matches on segment 2 still corroborates via Branch 1.
        let multi = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            multi.path(),
            &["alex-stone"],
            json!({"labels": [], "tested_voiceprints": ["alex-stone"]}),
            json!(["Alex Stone"]),
        );
        let seg2 = "090500_300";
        let seg2_talents = multi.path().join(format!("chronicle/{DAY}/{seg2}/talents"));
        fs::create_dir_all(&seg2_talents).unwrap();
        write_json(
            &seg2_talents.join("speaker_labels.json"),
            json!({
                "labels": [
                    {"sentence_id": 1, "speaker": "alex-stone", "method": "acoustic", "confidence": "high", "attribution_policy": 2},
                    {"sentence_id": 2, "speaker": "alex-stone", "method": "acoustic", "confidence": "high", "attribution_policy": 2}
                ],
                "tested_voiceprints": ["alex-stone"]
            }),
        );
        write_json(&seg2_talents.join("speakers.json"), json!([]));
        let mut record = stored_record(multi.path());
        record.insert("segments".into(), json!([SEGMENT, seg2]));
        fs::write(
            multi
                .path()
                .join(format!("facets/{FACET}/activities/{DAY}.jsonl")),
            format!("{}\n", Value::Object(record.clone())),
        )
        .unwrap();
        apply_result(
            multi.path(),
            &json!({"participation": [alex_stone()]}).to_string(),
            FACET,
            &solstone_core_facets::observe_facet_write_identity(multi.path(), FACET).unwrap(),
            DAY,
            &record,
        )
        .unwrap();
        let entry = stored_record(multi.path())["participation"][0].clone();
        assert_eq!(entry["role"], "attendee");

        // 4. A single confirmed acoustic speaker line (< HEARD_LINES) is positive
        // acoustic evidence, NOT negative proof, so speakers.json still corroborates.
        let one_line = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            one_line.path(),
            &["alex-stone"],
            json!({
                "labels": [{"sentence_id": 1, "speaker": "alex-stone", "method": "acoustic", "confidence": "high", "attribution_policy": 2}],
                "tested_voiceprints": ["alex-stone"]
            }),
            json!(["Alex Stone"]),
        );
        let entry = apply(one_line.path(), alex_stone());
        assert_eq!(entry["role"], "attendee");

        // 5. Stale speaker_labels.json whose source_sha256 does not match the
        // current transcript bytes is ignored rather than treated as negative proof.
        let stale = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            stale.path(),
            &["alex-stone"],
            json!({
                "source": "audio",
                "source_sha256": "0".repeat(64),
                "attribution_policy": 2,
                "labels": [],
                "tested_voiceprints": ["alex-stone"]
            }),
            json!(["Alex Stone"]),
        );
        fs::write(
            stale
                .path()
                .join(format!("chronicle/{DAY}/{SEGMENT}/audio.jsonl")),
            "{\"sentence_id\":1,\"text\":\"Hello from Alex Stone\"}\n",
        )
        .unwrap();
        let entry = apply(stale.path(), alex_stone());
        assert_eq!(entry["role"], "attendee");

        // 6. Damaged speaker_labels.json missing `"labels"` fails closed
        // (never treated as negative acoustic proof).
        let damaged = tempfile::tempdir().expect("temporary journal");
        write_alex_fixture(
            damaged.path(),
            &["alex-stone"],
            json!({
                "attribution_policy": 2,
                "tested_voiceprints": ["alex-stone"]
            }),
            json!(["Alex Stone"]),
        );
        let entry = apply(damaged.path(), alex_stone());
        assert_eq!(entry["role"], "attendee");
    }
}
