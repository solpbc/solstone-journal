// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_entity::normalize_embedding;
use solstone_core_format::content::ConsumedOriginal;
use solstone_core_journal_io::SegmentLayout;
use solstone_core_speaker_id::embeddings::load_embeddings_file;
use solstone_core_speaker_resolve::owner_centroid::load_owner_centroid;
use solstone_core_speaker_resolve::resolve::{ResolveOutcome, resolve};
use solstone_core_speaker_resolve::segment_catalog::resolve_exact_dir;
use solstone_core_talent_config::{get_output_name, get_talent_filter, source_is_enabled};
use solstone_core_transcripts::{
    EntrySource, MemoryContext, ScreenCut, SourceCounts, Sources, TalentSource, TranscriptLayout,
    VoiceNames, cluster_for_screen_talent_with_memory,
    cluster_period_for_screen_talent_with_memory, cluster_period_with_memory,
    cluster_span_with_memory, cluster_with_memory,
};

pub(crate) struct LoadedTranscript {
    pub text: String,
    pub counts: SourceCounts,
    pub screen_cuts: Vec<ScreenCut>,
    pub memory_sources: Vec<ConsumedOriginal>,
    pub memory_incomplete: bool,
    pub sources: Vec<Option<EntrySource>>,
    pub layout: TranscriptLayout,
    pub glow_channels: BTreeSet<&'static str>,
    pub input_kinds: Option<BTreeSet<solstone_core_format::content::AdmittedCategory>>,
}

pub(crate) fn sources_from_config(config: &Map<String, Value>) -> Sources {
    Sources {
        transcripts: config.get("transcripts").is_some_and(source_is_enabled),
        percepts: config.get("percepts").is_some_and(source_is_enabled),
        talents: talent_source(config.get("talents")),
        voices: None,
        heard_owner: None,
        // A talent never reads a workout: it is body data.
        candidate_labels: None,
        strava_tiles: false,
    }
}

/// The owner and every other admitted person, as transcript lines name them
/// by voice. `None` without a single admitted principal.
pub fn voice_names(journal: &Path) -> Option<VoiceNames> {
    voice_names_in(journal, solstone_core_cli_copy::ENGLISH)
}

pub fn voice_names_in(journal: &Path, diagnostic_locale: &str) -> Option<VoiceNames> {
    let entities =
        solstone_core_entity::load_all_journal_entities_in(journal, diagnostic_locale).ok()?;
    let owner = crate::JournalOwner::from_entities(journal, &entities);
    voice_names_from_entities(journal, &owner, &entities)
}

/// [`voice_names`] for a reading that must tell names it could not read from
/// names that are not there: an error when the entities or the owner's saved
/// voice can't be read. Without a single admitted principal it names no one.
pub fn voice_names_checked(journal: &Path) -> Result<VoiceNames, String> {
    let entities = solstone_core_entity::load_all_journal_entities_in(
        journal,
        solstone_core_cli_copy::ENGLISH,
    )
    .map_err(|error| error.to_string())?;
    let owner = crate::JournalOwner::from_entities(journal, &entities);
    if let Some(principal) = owner.id.as_deref()
        && let Err(
            error @ solstone_core_speaker_resolve::owner_centroid::OwnerCentroidError::Io { .. },
        ) = solstone_core_speaker_resolve::owner_centroid::load_centroid_of_admitted_owner(
            journal, principal,
        )
    {
        return Err(error.to_string());
    }
    Ok(voice_names_from_entities(journal, &owner, &entities).unwrap_or_default())
}

pub(crate) fn voice_names_from_entities(
    journal: &Path,
    owner: &crate::JournalOwner,
    entities: &[solstone_core_entity::JournalEntity],
) -> Option<VoiceNames> {
    let principal = owner.id.clone()?;
    let owner_voice_confirmed = matches!(
        // `owner` admitted this principal from these entities.
        solstone_core_speaker_resolve::owner_centroid::load_centroid_of_admitted_owner(
            journal, &principal,
        ),
        Ok(Some(_))
    );
    let people = entities
        .iter()
        .filter(|entity| {
            solstone_core_entity::is_admissible_person(entity) && entity.id != principal
        })
        .filter_map(|entity| {
            let name = entity.value.get("name")?.as_str()?.trim().to_owned();
            (!name.is_empty()).then_some((entity.id.clone(), name))
        })
        .collect();
    Some(VoiceNames {
        principal,
        owner_voice_confirmed,
        people,
        owner_name: None,
    })
}

/// Who an agent's transcript read names: [`voice_names`], with the owner's own
/// recognized lines named "<owner name> (owner)" so an agent can tell them from
/// everyone else's. The same names read in `voices`. `None` without a single
/// admitted principal.
pub fn agent_speakers(journal: &Path) -> Option<solstone_core_transcripts::AgentSpeakers> {
    let entities = solstone_core_entity::load_all_journal_entities(journal).ok()?;
    let owner = crate::JournalOwner::from_entities(journal, &entities);
    let mut voices = voice_names_from_entities(journal, &owner, &entities)?;
    let name = entities
        .into_iter()
        .find(|entity| entity.id == voices.principal)
        .and_then(|entity| Some(entity.value.get("name")?.as_str()?.trim().to_owned()))
        .filter(|name| !name.is_empty());
    let owner = name.map_or_else(|| "The owner".to_owned(), |name| format!("{name} (owner)"));
    voices.owner_name = Some(owner.clone());
    Some(solstone_core_transcripts::AgentSpeakers { owner, voices })
}

pub(crate) fn sources_are_enabled(config: &Map<String, Value>) -> bool {
    config.values().any(source_is_enabled)
}

/// How closely a line of an imported recording must match the owner's voiceprint
/// to read You. Live capture names the owner from 0.43, but a recording can be
/// anyone's: strangers' lines scored up to 0.47 against one owner's voiceprint,
/// and that owner's own matched lines a median of 0.69.
const IMPORTED_OWNER_SCORE_MIN: f32 = 0.5;

/// The lines of an imported recording heard as the owner's voice: the owner
/// voiceprint's own match, never one its margin declined, at the import bar.
/// Read-only. `None` outside an `import.*` segment with voice embeddings, or
/// when none are heard.
fn imported_owner_lines(journal: &Path, composed: &Map<String, Value>) -> Option<BTreeSet<i64>> {
    let stream = composed
        .get("stream")
        .and_then(Value::as_str)
        .filter(|stream| stream.starts_with("import."))?;
    let day = composed.get("day").and_then(Value::as_str)?;
    let segment = composed.get("segment").and_then(Value::as_str)?;
    if day.is_empty() || segment.is_empty() {
        return None;
    }
    let layout = match composed.get("stream_layout").and_then(Value::as_str) {
        Some("direct") => SegmentLayout::Direct,
        _ => SegmentLayout::Named,
    };
    let ResolveOutcome::Resolved(resolved) = resolve(
        journal,
        day,
        stream,
        segment,
        layout,
        true,
        jiff::Timestamp::now().as_millisecond(),
    )
    .ok()?
    else {
        return None;
    };
    let matched = resolved
        .labels
        .iter()
        .filter(|label| {
            label.method.as_deref() == Some("owner_centroid")
                && label.confidence.as_deref() == Some("high")
                && label.owner_margin_declined != Some(true)
        })
        .filter_map(|label| Some((label.sentence_id, label.speaker.as_deref()?)))
        .collect::<Vec<_>>();
    let owner_id = matched.first()?.1;
    let owner = load_owner_centroid(journal, owner_id).ok()??;
    let source = resolved.source.as_deref()?;
    let dir = resolve_exact_dir(journal, day, stream, segment, layout).ok()?;
    let embeddings = load_embeddings_file(&dir.join(format!("{source}.npz"))).ok()??;
    let score = |sentence_id: i64| {
        embeddings
            .statements
            .iter()
            .find(|(id, _)| *id == sentence_id)
            .and_then(|(_, embedding)| normalize_embedding(embedding))
            .map(|embedding| {
                embedding
                    .iter()
                    .zip(&owner.centroid)
                    .map(|(left, right)| left * right)
                    .sum::<f32>()
            })
    };
    let heard = matched
        .iter()
        .filter(|(sentence_id, _)| score(*sentence_id) >= Some(IMPORTED_OWNER_SCORE_MIN))
        .map(|(sentence_id, _)| *sentence_id)
        .collect::<BTreeSet<_>>();
    // A recording with one voice is the owner's or it isn't. A stranger's voice
    // can match a few of its lines, so the owner is heard there only when most
    // of them match. Several voices keep the per-line match.
    let one_voice = speaker_evidence(&dir, source).as_deref() != Some("multi");
    if heard.is_empty() || (one_voice && heard.len() * 2 < resolved.labels.len()) {
        return None;
    }
    Some(heard)
}

/// The `speaker_evidence` an audio transcript's header records.
fn speaker_evidence(dir: &Path, source: &str) -> Option<String> {
    let text = std::fs::read_to_string(dir.join(format!("{source}.jsonl"))).ok()?;
    let header = serde_json::from_str::<Value>(text.lines().next()?).ok()?;
    Some(header.get("speaker_evidence")?.as_str()?.to_owned())
}

#[cfg(test)]
pub(crate) fn load_transcript(
    journal: &Path,
    composed: &Map<String, Value>,
) -> Result<LoadedTranscript, String> {
    load_transcript_in(None, journal, composed)
}

fn effective_stream(composed: &Map<String, Value>) -> Option<&str> {
    composed
        .get("stream")
        .and_then(Value::as_str)
        .filter(|stream| !stream.is_empty())
        .or_else(|| {
            composed
                .get("activity")
                .and_then(|activity| activity.get("stream"))
                .and_then(Value::as_str)
                .filter(|stream| !stream.is_empty())
        })
}

fn is_meeting_activity(composed: &Map<String, Value>) -> bool {
    composed
        .get("activity")
        .and_then(Value::as_object)
        .and_then(|activity| activity.get("activity"))
        .and_then(Value::as_str)
        == Some("meeting")
}

/// Whether off-call percept scoping applies to this meeting activity, evaluated
/// across the whole `activity.segments` span (falling back to `fallback_span`
/// only when `activity.segments` is absent or empty) so a single silent segment
/// inside an active call never fails open to side terminal or browser text.
pub(crate) fn meeting_scope_active(
    journal: &Path,
    composed: &Map<String, Value>,
    fallback_span: &[&str],
) -> bool {
    if !is_meeting_activity(composed) {
        return false;
    }
    let day = composed
        .get("day")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if day.is_empty() {
        return false;
    }
    let stream = effective_stream(composed);
    let activity_segments = composed
        .get("activity")
        .and_then(|activity| activity.get("segments"))
        .and_then(Value::as_array)
        .map(|segments| {
            segments
                .iter()
                .filter_map(Value::as_str)
                .filter(|key| !key.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|segments| !segments.is_empty());
    let scope_span = activity_segments.as_deref().unwrap_or(fallback_span);
    let include_speech = composed
        .get("sources")
        .and_then(Value::as_object)
        .and_then(|sources| sources.get("transcripts"))
        .is_some_and(source_is_enabled);
    solstone_core_transcripts::span_has_meeting_evidence(
        journal,
        day,
        scope_span,
        stream,
        include_speech,
    )
}

pub(crate) fn load_transcript_in(
    display_locale: Option<&str>,
    journal: &Path,
    composed: &Map<String, Value>,
) -> Result<LoadedTranscript, String> {
    load_transcript_in_with_meeting_scope(display_locale, journal, composed, None)
}

pub(crate) fn load_transcript_in_with_meeting_scope(
    display_locale: Option<&str>,
    journal: &Path,
    composed: &Map<String, Value>,
    meeting_scope_override: Option<bool>,
) -> Result<LoadedTranscript, String> {
    let day = composed
        .get("day")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut sources = composed
        .get("sources")
        .and_then(Value::as_object)
        .map(sources_from_config)
        .unwrap_or_else(|| sources_from_config(&Map::new()));
    // An activity's talents read who spoke by voice; segment talents, which
    // produce the labels, keep the anonymous diarization speakers.
    if composed
        .get("activity")
        .and_then(Value::as_object)
        .is_some_and(|activity| !activity.is_empty())
    {
        sources.voices = voice_names(journal);
    }
    // Sense reads an imported recording before its speakers are labelled, and
    // its import rule gives the owner only the lines labelled You. Hearing the
    // owner's voice needs no model, so those lines read You here. Live capture
    // keeps the anonymous numbers it labels from.
    if composed.get("name").and_then(Value::as_str) == Some("sense") {
        sources.heard_owner = imported_owner_lines(journal, composed);
    }
    // An activity's segments are read from the stream its record names, when
    // the request names none: another stream can hold the same segment key.
    let stream = effective_stream(composed);
    let has_activity = composed
        .get("activity")
        .is_some_and(|value| !value.is_null());
    let screen_projection = composed.get("name").and_then(Value::as_str) == Some("screen");
    let span = composed
        .get("span")
        .and_then(Value::as_array)
        .map(|span| span.iter().filter_map(Value::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let segment_key = composed.get("segment").and_then(Value::as_str);
    let use_meeting_scope = match meeting_scope_override {
        Some(active) => active,
        None if sources.percepts && is_meeting_activity(composed) => {
            if !span.is_empty() {
                meeting_scope_active(journal, composed, &span)
            } else if let Some(segment) = segment_key {
                meeting_scope_active(journal, composed, &[segment])
            } else {
                false
            }
        }
        None => false,
    };
    // A work story reads each screen line marked by how long it has been
    // showing, so a line that stays put is not told as happening again. Only
    // over the activity's whole span: one of its segments read alone would
    // count the activity's own earlier segment as before it began.
    let screen_age = composed.get("name").and_then(Value::as_str) == Some("work")
        && composed
            .get("activity")
            .and_then(|activity| activity.get("segments"))
            .and_then(Value::as_array)
            .is_some_and(|segments| {
                segments
                    .iter()
                    .filter_map(Value::as_str)
                    .eq(span.iter().copied())
            });
    let (transcript, counts, memory) = if !span.is_empty() {
        use solstone_core_transcripts::{
            PerceptProjection, cluster_span_with_projection_and_memory,
        };
        let projection = if screen_projection {
            PerceptProjection::ScreenTalent
        } else if use_meeting_scope {
            PerceptProjection::MeetingSpan
        } else if screen_age {
            PerceptProjection::StoryScreenAge
        } else if has_activity {
            PerceptProjection::ActivitySpan
        } else {
            PerceptProjection::Generic
        };
        cluster_span_with_projection_and_memory(journal, day, &span, &sources, stream, projection)
            .map_err(|error| match display_locale {
            Some(locale) => {
                let count = error.0.len();
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.talent.prepare.segment.missing",
                    &[
                        (
                            "count",
                            solstone_core_cli_copy::Value::Cardinal(count as i64),
                        ),
                        (
                            "segments",
                            solstone_core_cli_copy::Value::String(&error.0.join(", ")),
                        ),
                    ],
                )
            }
            None => error.to_string(),
        })?
    } else if let Some(segment) = segment_key {
        if screen_projection {
            cluster_period_for_screen_talent_with_memory(journal, day, segment, &sources, stream)
        } else if composed.get("name").and_then(Value::as_str) == Some("sense") {
            solstone_core_transcripts::cluster_period_for_terminal_sense_with_memory(
                journal, day, segment, &sources, stream,
            )
        } else if has_activity {
            use solstone_core_transcripts::{
                PerceptProjection, cluster_period_with_projection_and_memory,
            };
            let projection = if use_meeting_scope {
                PerceptProjection::MeetingSpan
            } else {
                PerceptProjection::ActivitySpan
            };
            cluster_period_with_projection_and_memory(
                journal, day, segment, &sources, stream, projection,
            )
        } else {
            cluster_period_with_memory(journal, day, segment, &sources, stream)
        }
    } else if screen_projection {
        cluster_for_screen_talent_with_memory(journal, day, &sources)
    } else {
        cluster_with_memory(journal, day, &sources)
    };
    let MemoryContext {
        sources: memory_sources,
        incomplete: memory_incomplete,
    } = memory;
    Ok(LoadedTranscript {
        text: transcript.text,
        counts,
        screen_cuts: transcript.cuts,
        memory_sources,
        memory_incomplete,
        sources: transcript.sources,
        layout: transcript.layout,
        glow_channels: transcript.glow_channels,
        input_kinds: transcript.input_kinds,
    })
}

pub(crate) fn load_segment_transcript(
    journal: &Path,
    day: &str,
    segment: &str,
    stream: Option<&str>,
    config: &Map<String, Value>,
) -> (String, SourceCounts, MemoryContext) {
    let sources = sources_from_config(config);
    let (transcript, counts, memory) =
        cluster_period_with_memory(journal, day, segment, &sources, stream);
    (transcript.text, counts, memory)
}

/// Render verbatim transcript text for an activity's segments without LLM generation.
pub fn activity_span_transcript(
    journal: &Path,
    day: &str,
    span: &[&str],
    stream: Option<&str>,
) -> Result<String, String> {
    let sources = Sources {
        transcripts: true,
        percepts: false,
        talents: TalentSource::Disabled,
        voices: None,
        heard_owner: None,
        candidate_labels: None,
        strava_tiles: false,
    };
    let (transcript, _counts, _memory) =
        cluster_span_with_memory(journal, day, span, &sources, stream)?;
    Ok(transcript.text)
}

fn talent_source(value: Option<&Value>) -> TalentSource {
    let Some(value) = value else {
        return TalentSource::Disabled;
    };
    match get_talent_filter(value) {
        None if source_is_enabled(value) => TalentSource::All,
        None => TalentSource::Disabled,
        Some(filter) if filter.is_empty() => TalentSource::Disabled,
        Some(filter) => {
            let stems = filter
                .iter()
                .filter(|(_, value)| {
                    matches!(value, Value::Bool(true)) || value.as_str() == Some("required")
                })
                .map(|(key, _)| get_output_name(key))
                .collect::<BTreeSet<_>>();
            if stems.is_empty() {
                TalentSource::Disabled
            } else {
                TalentSource::Only(stems)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    use tempfile::TempDir;

    use super::*;

    fn person(journal: &Path, id: &str, value: serde_json::Value) {
        let dir = journal.join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("entity.json"), value.to_string()).unwrap();
    }

    #[test]
    fn agent_speakers_mark_the_owner_by_name_and_need_one_principal() {
        let journal = TempDir::new().unwrap();
        assert!(agent_speakers(journal.path()).is_none());
        person(
            journal.path(),
            "mina",
            json!({"id": "mina", "name": "Mina", "type": "Person"}),
        );
        assert!(agent_speakers(journal.path()).is_none());
        person(
            journal.path(),
            "olu",
            json!({"id": "olu", "name": "Olu", "type": "Person", "is_principal": true}),
        );
        let speakers = agent_speakers(journal.path()).unwrap();
        assert_eq!(speakers.owner, "Olu (owner)");
        assert_eq!(speakers.voices.owner_label(), "Olu (owner)");
        assert_eq!(speakers.voices.principal, "olu");
        assert_eq!(
            speakers.voices.people.get("mina").map(String::as_str),
            Some("Mina")
        );
        // Two principals is a damaged identity: no one is named.
        person(
            journal.path(),
            "ada",
            json!({"id": "ada", "name": "Ada", "type": "Person", "is_principal": true}),
        );
        assert!(agent_speakers(journal.path()).is_none());
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn glow_feeds_its_segment_activity_and_day_with_owner_attribution() {
        use sha2::{Digest, Sha256};
        let journal = TempDir::new().unwrap();
        let root = journal.path();
        let day = root.join("chronicle/20260903");
        let dir = day.join("device_glow/090000_300");
        let other = day.join("other/090000_300");
        let receipts = root.join("config/glow/received");
        for path in [&dir, &receipts, &other] {
            fs::create_dir_all(path).unwrap();
        }
        let id = "12345678-abcd-4abc-8def-113456789012";
        let mut event = json!({"day":"20260903","key":"090000_300","segment":"090000_300","stream":"device_glow","done":true,"cid":"cid","source":"glow","record_type":"device_ingest"});
        fs::write(receipts.join(id), event.to_string()).unwrap();
        let manifest = json!({"id":id,"source":"glow","owner":true,"opened_at":"2026-09-03T09:00:00Z","duration_ms":4000,"text":"moonroad","text_at_ms":3000,"typing_ms":[[2000,3000]],"media":[{"kind":"voice","file":"glow-0.gwav","at_ms":0},{"kind":"rear","file":"glow-1.gframe","at_ms":1200}]}).to_string();
        fs::write(dir.join("glow.json"), &manifest).unwrap();
        event["files"] = json!([{"written":"glow.json","size":manifest.len(),"sha256":format!("{:x}",Sha256::digest(manifest.as_bytes()))}]);
        fs::write(dir.join("events.jsonl"), event.to_string()).unwrap();
        fs::write(
            other.join("audio.jsonl"),
            r#"{"start":"00:00:01","text":"otherstream"}"#,
        )
        .unwrap();
        let sources = json!({"transcripts":true,"percepts":true});
        let load = || {
            load_segment_transcript(
                root,
                "20260903",
                "090000_300",
                Some("device_glow"),
                sources.as_object().unwrap(),
            )
            .0
        };
        assert!(load().contains("owner typed] You: moonroad"));
        let write = |raw: &str, handler: &str, state: &str, text: &str| {
            let h = json!({"raw":raw,"_solstone_processing":{"state":state,"handler":handler}});
            fs::write(
                dir.join(raw).with_extension("gtext"),
                format!("{h}\n{}\n", json!({"text":text})),
            )
            .unwrap();
        };
        write("glow-0.gwav", "transcribe", "analyzed", "shadowfjord");
        write("glow-1.gframe", "depict", "failed_final", "badframe");
        let partial = load();
        assert!(
            partial.contains("shadowfjord")
                && partial.contains("moonroad")
                && !partial.contains("badframe")
        );
        write("glow-1.gframe", "depict", "analyzed", "rosewood");
        let daily = load_transcript(
            root,
            json!({"day":"20260903","sources":sources})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        let span = load_transcript(root,json!({"day":"20260903","span":["090000_300"],"activity":{"stream":"device_glow"},"sources":sources}).as_object().unwrap()).unwrap();
        let frame = daily
            .sources
            .iter()
            .flatten()
            .find(|source| source.file == "glow-1.gtext")
            .unwrap();
        assert!(daily.text[frame.rendered_range.clone()].contains("rosewood"));
        assert_eq!(frame.records[0]["raw"], "glow-1.gframe");
        assert!(daily.text.contains("otherstream"));
        assert!(!span.text.contains("otherstream"));
        for text in [daily.text, span.text, load()] {
            let voice = text.find("owner spoke] You: shadowfjord").unwrap();
            let frame = text.find("rear] rosewood").unwrap();
            let writing = text.find("owner typed] You: moonroad").unwrap();
            assert!(voice < frame && frame < writing);
        }

        let mut repeated: Value = serde_json::from_str(&manifest).unwrap();
        repeated["duration_ms"] = json!(130000);
        for i in 2..=116 {
            let name = format!("glow-{i}.gframe");
            let text = if i == 60 { "tulip" } else { "rosewood" };
            repeated["media"]
                .as_array_mut()
                .unwrap()
                .push(json!({"file":name,"kind":"rear","at_ms":i*1000+200}));
            write(&name, "depict", "analyzed", text);
        }
        let bytes = serde_json::to_vec(&repeated).unwrap();
        event["files"][0]["size"] = json!(bytes.len());
        event["files"][0]["sha256"] = json!(format!("{:x}", Sha256::digest(&bytes)));
        fs::write(dir.join("glow.json"), &bytes).unwrap();
        fs::write(dir.join("events.jsonl"), event.to_string()).unwrap();
        let sense=load_transcript(root,json!({"name":"sense","day":"20260903","segment":"090000_300","stream":"device_glow","sources":sources}).as_object().unwrap()).unwrap();
        assert_eq!(load().matches("rear] rosewood").count(), 115);
        assert_eq!(sense.text.matches("rear] rosewood").count(), 4);
        for fact in [
            "owner typed] You: moonroad",
            "owner spoke] You: shadowfjord",
            "rear] tulip",
        ] {
            assert_eq!(sense.text.matches(fact).count(), 1);
        }
    }

    #[test]
    fn unverified_glow_absent_from_shared_day_and_segment_inputs() {
        let journal = TempDir::new().unwrap();
        let day = journal.path().join("chronicle/20260903");
        for (stream, word) in [
            ("device_glow", "shadowfjord"),
            ("default", "garden planning"),
        ] {
            let dir = day.join(stream).join("090000_300");
            fs::create_dir_all(&dir).unwrap();
            let row = json!({"start":"00:00:01","text":word}).to_string();
            fs::write(dir.join("audio.jsonl"), &row).unwrap();
            if stream == "device_glow" {
                fs::write(
                    dir.join("glow.json"),
                    json!({"text":"moonroad"}).to_string(),
                )
                .unwrap();
                fs::write(dir.join("glow-0.gtext"), row).unwrap();
            }
        }
        let sources = json!({"transcripts":true,"percepts":true,"talents":true});
        let loaded = load_transcript(
            journal.path(),
            json!({"day":"20260903","sources":sources})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        assert!(loaded.text.contains("garden planning"), "{}", loaded.text);
        let (segment, _, _) = load_segment_transcript(
            journal.path(),
            "20260903",
            "090000_300",
            Some("device_glow"),
            sources.as_object().unwrap(),
        );
        for text in [&loaded.text, &segment] {
            assert!(
                !text.contains("moonroad") && !text.contains("shadowfjord"),
                "{text}"
            );
        }
    }

    /// A day talent's load, and a segment load such as the entity suggestion's,
    /// hold no Strava workout: it is body data. A capture beside it still reads.
    #[test]
    fn a_talent_day_load_holds_no_strava_workout_text() {
        let journal = TempDir::new().unwrap();
        let day = journal.path().join("chronicle/20260903");
        let tile = day.join("import.strava/070000_300");
        fs::create_dir_all(&tile).unwrap();
        fs::write(
            tile.join("workout.json"),
            json!({
                "schema": "solstone.import.strava.tile.v1",
                "activity_id": 9,
                "tile": {"index": 0, "count": 1},
                "workout": {"name": "Morning Run", "type": "Run", "distance_m": 10200.0,
                    "strava_fields": {"Activity Gear": "Trek Domane SL6 (Blue Thunder)"}}
            })
            .to_string(),
        )
        .unwrap();
        let capture = day.join("default/090000_300");
        fs::create_dir_all(&capture).unwrap();
        fs::write(
            capture.join("audio.jsonl"),
            r#"{"start":"00:00:01","text":"garden planning"}"#,
        )
        .unwrap();
        let sources = json!({"transcripts": true, "percepts": true, "talents": true});
        let loaded = load_transcript(
            journal.path(),
            json!({"day": "20260903", "sources": sources})
                .as_object()
                .unwrap(),
        )
        .unwrap();
        assert!(loaded.text.contains("garden planning"), "{}", loaded.text);
        assert!(!loaded.text.contains("Trek"), "{}", loaded.text);
        assert!(!loaded.text.contains("Morning Run"), "{}", loaded.text);
        let (segment, _, _) = load_segment_transcript(
            journal.path(),
            "20260903",
            "070000_300",
            Some("import.strava"),
            sources.as_object().unwrap(),
        );
        assert!(!segment.contains("Morning Run"), "{segment}");
        // The same tile read the way the owner's own page reads it shows its
        // gear, so the absence above is the talent's load leaving it out.
        let owner = Sources {
            strava_tiles: true,
            ..sources_from_config(sources.as_object().unwrap())
        };
        let (page, _) = solstone_core_transcripts::cluster(journal.path(), "20260903", &owner);
        assert!(page.contains("Trek"), "{page}");
        assert!(page.contains("Morning Run"), "{page}");
    }

    #[test]
    fn an_activity_reads_its_own_streams_segment_when_another_stream_shares_the_key() {
        let journal = TempDir::new().unwrap();
        let day = journal.path().join("chronicle/20260903");
        let own = day.join("tmux/102159_300");
        fs::create_dir_all(&own).unwrap();
        fs::write(
            own.join("tmux_0_screen.jsonl"),
            include_str!(
                "../../solstone-core-format/tests/data/golden/tmux-observer-envelope-main.jsonl"
            ),
        )
        .unwrap();
        // Sorts first, so a lookup by key alone lands here.
        fs::create_dir_all(day.join("desktop/102159_300")).unwrap();
        let request = json!({
            "name": "participation",
            "day": "20260903",
            "span": ["102159_300"],
            "activity": {"id": "terminal_102159_300", "stream": "tmux"},
            "sources": {"percepts": true}
        });

        let loaded = load_transcript(journal.path(), request.as_object().unwrap()).unwrap();

        assert!(
            loaded.text.contains("Terminal session 'main'"),
            "{}",
            loaded.text
        );
    }

    #[test]
    fn only_a_work_story_over_its_whole_activity_reads_screen_lines_marked_by_age() {
        let journal = TempDir::new().unwrap();
        for (segment, seconds) in [
            ("095500_300", 30.0),
            ("100000_300", 30.0),
            ("100500_300", 30.0),
        ] {
            let dir = journal
                .path()
                .join("chronicle/20260101/laptop")
                .join(segment);
            fs::create_dir_all(&dir).unwrap();
            let frame = json!({"frame_id": 1, "timestamp": seconds, "requests": [],
                "analysis": {"visual_description": "A terminal", "primary": "terminal", "secondary": "none", "overlap": false},
                "content": {"terminal": "$ chmod 000 notes"}});
            fs::write(dir.join("center_DP-1_screen.jsonl"), format!("{frame}\n")).unwrap();
        }
        let activity = json!({"id": "terminal_100000", "segments": ["100000_300", "100500_300"], "stream": "laptop"});
        let load = |name: &str, span: Value| {
            let config = json!({"name": name, "day": "20260101", "span": span, "activity": activity, "sources": {"percepts": true}});
            load_transcript(journal.path(), config.as_object().unwrap())
                .unwrap()
                .text
        };
        let whole = load("work", json!(["100000_300", "100500_300"]));
        assert_eq!(
            whole
                .matches("(already on screen before this activity began) $ chmod")
                .count(),
            2,
            "{whole}"
        );
        // One of the activity's segments read alone has no before to speak of.
        let part = load("work", json!(["100500_300"]));
        assert!(
            !part.contains("already on screen") && !part.contains("unchanged since"),
            "{part}"
        );
        let other = load("participation", json!(["100000_300", "100500_300"]));
        assert!(
            !other.contains("already on screen") && !other.contains("unchanged since"),
            "{other}"
        );
    }

    #[test]
    fn only_screen_selects_the_tmux_talent_projection() {
        let journal = TempDir::new().unwrap();
        let segment = journal.path().join("chronicle/20260903/device/102159_300");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("tmux_0_screen.jsonl"),
            include_str!(
                "../../solstone-core-format/tests/data/golden/tmux-observer-envelope-main.jsonl"
            ),
        )
        .unwrap();
        let config = |name| {
            json!({
                "name": name,
                "day": "20260903",
                "segment": "102159_300",
                "stream": "device",
                "sources": {"percepts": true}
            })
            .as_object()
            .unwrap()
            .clone()
        };

        let screen = load_transcript(journal.path(), &config("screen")).unwrap();
        let participation = load_transcript(journal.path(), &config("participation")).unwrap();

        assert!(screen.text.contains("**Tmux window:**"));
        assert!(screen.text.contains("## Tmux change encoding"));
        assert!(screen.text.contains("zero-based `start_line`"));
        assert!(!screen.text.contains("Terminal session 'main'"));
        assert_eq!(screen.screen_cuts.len(), 1);
        let cut = screen.screen_cuts[0];
        assert!(cut.reset_carry);
        assert!(screen.text.is_char_boundary(cut.byte_offset));
        assert!(screen.text.is_char_boundary(cut.observation_byte_offset));
        assert!(screen.text[cut.byte_offset..].starts_with("### Screen Activity"));
        assert!(screen.text[cut.observation_byte_offset..].starts_with("### 10:21:59"));

        assert!(participation.text.contains("Terminal session 'main'"));
        assert!(!participation.text.contains("**Tmux window:**"));
        assert!(!participation.text.contains("## Tmux change encoding"));
        assert!(participation.screen_cuts.is_empty());
    }

    #[test]
    fn participation_transcript_assembly_reads_sense_markdown_and_ignores_siblings() {
        let journal = TempDir::new().unwrap();
        let segment = journal.path().join("chronicle/20260903/device/102159_300");
        let talents_dir = segment.join("talents");
        fs::create_dir_all(&talents_dir).unwrap();

        let sense_md_path = talents_dir.join("sense.md");
        fs::write(
            &sense_md_path,
            "# Sense Entities\n\n- Person — Alice (role=attendee, source=transcript) — Original discussion context.\n",
        )
        .unwrap();
        fs::write(
            talents_dir.join("activity.md"),
            "Activity summary companion.",
        )
        .unwrap();

        let sense_base = json!({
            "density": "steady",
            "content_type": "meeting",
            "activity_summary": "Original discussion summary.",
            "entities": [],
            "facets": [{"facet": "work", "activity": "Discussion", "level": "high"}],
            "speculative_facet": null,
            "meeting_detected": false,
            "speakers": [],
            "recommend": {"screen_record": false, "speaker_attribution": false}
        });
        fs::write(
            talents_dir.join("sense.json"),
            serde_json::to_string_pretty(&sense_base).unwrap(),
        )
        .unwrap();

        let request = json!({
            "name": "participation",
            "day": "20260903",
            "segment": "102159_300",
            "span": ["102159_300"],
            "stream": "device",
            "activity": {},
            "sources": {
                "talents": {
                    "sense": true
                }
            }
        });

        let loaded_base = load_transcript(journal.path(), request.as_object().unwrap()).unwrap();
        assert!(
            loaded_base.text.contains("Original discussion context.")
                && loaded_base
                    .text
                    .contains("(role=attendee, source=transcript)"),
            "base transcript should carry sense.md with role and source: {}",
            loaded_base.text
        );
        assert!(
            !loaded_base.text.contains("Activity summary companion."),
            "sense-only filter must exclude activity.md: {}",
            loaded_base.text
        );
        assert!(
            !loaded_base.text.contains("Original discussion summary."),
            "sense.json must not replace sense.md: {}",
            loaded_base.text
        );

        // 1. Adding talents/topics.md does not alter participation transcript text
        fs::write(
            talents_dir.join("topics.md"),
            "## Topics\n- budget review\n\n## Quotes\n- \"budget numbers\"\n",
        )
        .unwrap();
        let loaded_with_topics_md =
            load_transcript(journal.path(), request.as_object().unwrap()).unwrap();
        assert_eq!(
            loaded_base.text, loaded_with_topics_md.text,
            "topics.md must not affect participation transcript assembly"
        );

        // 2. Editing sense.json (topics, quotes, activity_summary) does not alter participation transcript text
        let mut sense_with_keys = sense_base.clone();
        sense_with_keys["activity_summary"] = json!("Updated discussion summary.");
        sense_with_keys["topics"] = json!(["budget review"]);
        sense_with_keys["quotes"] = json!([{"speaker": "Alice", "text": "budget numbers"}]);
        fs::write(
            talents_dir.join("sense.json"),
            serde_json::to_string_pretty(&sense_with_keys).unwrap(),
        )
        .unwrap();
        let loaded_with_keys =
            load_transcript(journal.path(), request.as_object().unwrap()).unwrap();
        assert_eq!(
            loaded_base.text, loaded_with_keys.text,
            "sense.json edits must not affect participation transcript assembly"
        );

        // Positive control: updating talents/sense.md does alter transcript text
        fs::write(
            &sense_md_path,
            "# Sense Entities\n\n- Person — Alice (role=attendee, source=transcript) — Updated discussion context.\n",
        )
        .unwrap();
        let loaded_changed = load_transcript(journal.path(), request.as_object().unwrap()).unwrap();
        assert_ne!(
            loaded_base.text, loaded_changed.text,
            "sense.md modification should change transcript text"
        );
        assert!(
            loaded_changed.text.contains("Updated discussion context."),
            "changed transcript should reflect updated sense.md: {}",
            loaded_changed.text
        );
    }

    fn heard_owner_journal(stream: &str, evidence: &str, owner_lines: usize) -> TempDir {
        heard_owner_journal_at(stream, evidence, owner_lines, 1.0)
    }

    /// Four lines: the first `owner_lines` score `owner_score` against the
    /// owner's voiceprint, the rest are a voice orthogonal to it.
    fn heard_owner_journal_at(
        stream: &str,
        evidence: &str,
        owner_lines: usize,
        owner_score: f32,
    ) -> TempDir {
        let journal = TempDir::new().unwrap();
        person(
            journal.path(),
            "owner",
            json!({"id": "owner", "name": "Owner", "type": "Person", "is_principal": true}),
        );
        let mut owner = vec![0.0; 256];
        owner[0] = 1.0;
        solstone_core_speaker_resolve::owner_centroid::write_owner_centroid(
            journal.path(),
            "owner",
            &solstone_core_speaker_resolve::owner_centroid::OwnerCentroidWriteInput {
                centroid: owner.clone(),
                cluster_size: 10,
                timestamp: "2026-08-08T12:00:00Z".to_owned(),
                evidence_tier: "high".to_owned(),
            },
        )
        .unwrap();
        let mut stranger = vec![0.0; 256];
        stranger[1] = 1.0;
        let segment = journal
            .path()
            .join("chronicle/20260808")
            .join(stream)
            .join("120000_300");
        fs::create_dir_all(&segment).unwrap();
        let ids = [1, 2, 3, 4];
        let values = (0..4)
            .map(|index| {
                if index < owner_lines {
                    let mut line = vec![0.0; 256];
                    line[0] = owner_score;
                    line[2] = (1.0 - owner_score * owner_score).sqrt();
                    line
                } else {
                    stranger.clone()
                }
            })
            .collect::<Vec<_>>();
        crate::speaker_attribution::tests::write_statement_embeddings(
            &segment.join("imported_audio.npz"),
            &ids,
            &values,
        );
        let mut lines =
            vec![json!({"raw": "imported_audio.m4a", "speaker_evidence": evidence}).to_string()];
        lines.extend(ids.iter().map(|id| {
            json!({"start": "12:00:0{id}", "sentence_id": id, "text": "words"}).to_string()
        }));
        fs::write(segment.join("imported_audio.jsonl"), lines.join("\n")).unwrap();
        journal
    }

    fn heard(journal: &TempDir, stream: &str) -> Option<BTreeSet<i64>> {
        let composed =
            json!({"name": "sense", "day": "20260808", "segment": "120000_300", "stream": stream});
        imported_owner_lines(journal.path(), composed.as_object().unwrap())
    }

    #[test]
    fn an_imported_recording_hears_the_owner_only_where_one_voice_is_mostly_theirs() {
        // One voice: most lines the owner's is the owner's recording.
        let journal = heard_owner_journal("import.audio", "single", 3);
        assert_eq!(heard(&journal, "import.audio"), Some([1, 2, 3].into()));
        // One voice with a few owner-like lines is someone else's.
        let journal = heard_owner_journal("import.audio", "single", 1);
        assert_eq!(heard(&journal, "import.audio"), None);
        // Several voices keep the per-line match.
        let journal = heard_owner_journal("import.audio", "multi", 1);
        assert_eq!(heard(&journal, "import.audio"), Some([1].into()));
        // A line that clears the live bar but not the import bar is not heard.
        let journal = heard_owner_journal_at("import.audio", "multi", 1, 0.46);
        assert_eq!(heard(&journal, "import.audio"), None);
        // Live capture keeps its anonymous numbers.
        let journal = heard_owner_journal("mic", "single", 4);
        assert_eq!(heard(&journal, "mic"), None);
    }

    #[test]
    fn activity_loads_filter_unfocused_browser_tabs_including_single_segment_fallbacks() {
        let journal = TempDir::new().unwrap();
        for seg in ["100000_300", "100500_300"] {
            let dir = journal.path().join("chronicle/20260903/laptop").join(seg);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("browser_events.jsonl"),
                concat!(
                    r#"{"t":"segment_start","ts":1,"title":"Spec","tab":{"front":true,"focused":true},"blocks":[{"type":"text","text":"Active tab body"}]}"#,
                    "\n",
                    r#"{"t":"segment_start","ts":2,"title":"Social","tab":{"front":false,"focused":true},"blocks":[{"type":"text","text":"Background tab noise"}]}"#,
                    "\n",
                ),
            )
            .unwrap();
        }
        let activity = json!({
            "id": "coding_100000",
            "activity": "coding",
            "stream": "laptop",
            "segments": ["100000_300", "100500_300"]
        });
        let sources = json!({"transcripts": false, "percepts": true, "talents": false});

        // Whole-span `work` (`StoryScreenAge`), 1-segment `work` fallback (`ActivitySpan`),
        // `conversation` (`ActivitySpan`), and `participation` (`ActivitySpan`) all filter
        // unfocused background tabs.
        for (name, span) in [
            ("work", json!(["100000_300", "100500_300"])),
            ("work", json!(["100500_300"])),
            ("conversation", json!(["100000_300", "100500_300"])),
            ("participation", json!(["100000_300", "100500_300"])),
        ] {
            let config = json!({
                "name": name,
                "day": "20260903",
                "span": span,
                "activity": activity,
                "sources": sources
            });
            let loaded = load_transcript(journal.path(), config.as_object().unwrap()).unwrap();
            assert!(
                loaded.text.contains("Active tab body"),
                "{name}: {}",
                loaded.text
            );
            assert!(
                !loaded.text.contains("Background tab noise"),
                "{name}: {}",
                loaded.text
            );
            assert!(
                loaded.text.contains("- Social · background tab"),
                "{name}: {}",
                loaded.text
            );
        }

        // A non-activity Generic span read keeps unfocused tabs intact.
        let generic = load_transcript(
            journal.path(),
            json!({
                "name": "other",
                "day": "20260903",
                "span": ["100000_300"],
                "stream": "laptop",
                "sources": sources
            })
            .as_object()
            .unwrap(),
        )
        .unwrap();
        assert!(generic.text.contains("Active tab body"), "{}", generic.text);
        assert!(
            generic.text.contains("Background tab noise"),
            "{}",
            generic.text
        );
    }

    #[test]
    fn meeting_activity_scopes_percepts_and_fails_open_only_when_whole_span_has_no_evidence() {
        let journal = TempDir::new().unwrap();
        let seg1 = journal.path().join("chronicle/20260903/laptop/090000_300");
        let seg2 = journal.path().join("chronicle/20260903/laptop/090500_300");
        fs::create_dir_all(seg1.join("talents")).unwrap();
        fs::create_dir_all(seg2.join("talents")).unwrap();

        fs::write(
            seg1.join("audio.jsonl"),
            r#"{"start":"09:00:05","text":"Let us review the launch plan."}"#,
        )
        .unwrap();
        fs::write(
            seg1.join("center_DP-1_screen.jsonl"),
            [
                json!({"timestamp": 10.0, "analysis": {"primary": "meeting"}, "content": {"meeting": {"platform": "Zoom", "participants": [{"name": "Sam", "status": "speaking", "video": true}]}}}),
                json!({"timestamp": 20.0, "analysis": {"primary": "terminal"}, "content": {"terminal": "$ side-shell-one"}}),
            ]
            .map(|r| r.to_string())
            .join("\n"),
        )
        .unwrap();
        fs::write(
            seg1.join("browser_events.jsonl"),
            r#"{"t":"segment_start","ts":1,"title":"Side Tab","tab":{"front":true,"focused":true},"blocks":[{"type":"text","text":"Side browser one"}]}"#,
        )
        .unwrap();
        fs::write(
            seg1.join("090000_300_desktop_activity.jsonl"),
            r#"{"v":1,"t":"desktop_activity","kind":"foreground","method":"nsworkspace","ts":1000,"end_ts":2000,"app":"Terminal","title":"Side term"}"#,
        )
        .unwrap();

        // Segment 2 is a silent mid-call segment: header-only audio stub and only off-call percepts.
        fs::write(seg2.join("audio.jsonl"), r#"{"raw":"audio.flac"}"#).unwrap();
        fs::write(
            seg2.join("center_DP-1_screen.jsonl"),
            [
                json!({"raw": "seg2.mp4", "platform": "ios", "sources": ["screen"]}),
                json!({"timestamp": 10.0, "analysis": {"primary": "terminal"}, "content": {"terminal": "$ muted-side-shell"}}),
            ]
            .map(|r| r.to_string())
            .join("\n"),
        )
        .unwrap();
        fs::write(
            seg2.join("tmux_0_screen.jsonl"),
            include_str!(
                "../../solstone-core-format/tests/data/golden/tmux-observer-envelope-main.jsonl"
            ),
        )
        .unwrap();
        fs::write(
            seg2.join("browser_events.jsonl"),
            r#"{"t":"segment_start","ts":1,"title":"Docs","tab":{"front":true,"focused":true},"blocks":[{"type":"text","text":"Muted browser text"}]}"#,
        )
        .unwrap();

        let activity = json!({
            "id": "meeting_090000",
            "activity": "meeting",
            "stream": "laptop",
            "segments": ["090000_300", "090500_300"]
        });

        for name in ["conversation", "participation"] {
            let loaded = load_transcript(
                journal.path(),
                json!({
                    "name": name,
                    "day": "20260903",
                    "span": ["090000_300", "090500_300"],
                    "activity": activity,
                    "sources": {"transcripts": true, "percepts": true, "talents": false}
                })
                .as_object()
                .unwrap(),
            )
            .unwrap();
            assert!(
                loaded.text.contains("Let us review the launch plan."),
                "{name}: {}",
                loaded.text
            );
            assert!(loaded.text.contains("Sam"), "{name}: {}", loaded.text);
            assert_eq!(loaded.counts.percepts, 1, "{name}: {}", loaded.text);
            assert_eq!(loaded.text.matches("### Screen Activity").count(), 1);
            for hidden in [
                "side-shell-one",
                "Side browser one",
                "Side term",
                "muted-side-shell",
                "Terminal session 'main'",
                "Muted browser text",
            ] {
                assert!(!loaded.text.contains(hidden), "{name} leaked {hidden}");
            }
        }

        // Loading the silent mid-call segment alone (as `story_input` does) evaluates fail-open
        // over `activity.segments`, so it stays scoped and emits no bare `### Screen Activity`.
        let silent_seg = load_transcript(
            journal.path(),
            json!({
                "name": "conversation",
                "day": "20260903",
                "span": ["090500_300"],
                "activity": activity,
                "sources": {"transcripts": true, "percepts": true, "talents": false}
            })
            .as_object()
            .unwrap(),
        )
        .unwrap();
        assert_eq!(silent_seg.counts.percepts, 0, "{}", silent_seg.text);
        assert!(
            !silent_seg.text.contains("### Screen Activity"),
            "{}",
            silent_seg.text
        );
        assert!(
            !silent_seg.text.contains("muted-side-shell"),
            "{}",
            silent_seg.text
        );
        assert!(
            !silent_seg.text.contains("Muted browser text"),
            "{}",
            silent_seg.text
        );

        // Fail-open control: a 2-segment meeting with ZERO speech lines and ZERO meeting/calendar
        // frames across all segments falls back to full `ActivitySpan` attended percepts.
        let fo1 = journal.path().join("chronicle/20260903/laptop/100000_300");
        let fo2 = journal.path().join("chronicle/20260903/laptop/100500_300");
        fs::create_dir_all(&fo1).unwrap();
        fs::create_dir_all(&fo2).unwrap();
        fs::write(fo1.join("audio.jsonl"), r#"{"raw":"audio.flac"}"#).unwrap();
        fs::write(
            fo1.join("screen.jsonl"),
            json!({"timestamp": 10.0, "analysis": {"primary": "browsing"}, "content": {"browsing": "Shared slide deck"}})
                .to_string(),
        )
        .unwrap();
        fs::write(
            fo2.join("browser_events.jsonl"),
            concat!(
                r#"{"t":"segment_start","ts":1,"title":"Agenda","tab":{"front":true,"focused":true},"blocks":[{"type":"text","text":"Attended agenda notes"}]}"#,
                "\n",
                r#"{"t":"segment_start","ts":2,"title":"Mail","tab":{"front":false,"focused":true},"blocks":[{"type":"text","text":"Unfocused mail text"}]}"#,
                "\n",
            ),
        )
        .unwrap();
        let fail_open = load_transcript(
            journal.path(),
            json!({
                "name": "conversation",
                "day": "20260903",
                "span": ["100000_300", "100500_300"],
                "activity": {
                    "id": "meeting_100000",
                    "activity": "meeting",
                    "stream": "laptop",
                    "segments": ["100000_300", "100500_300"]
                },
                "sources": {"transcripts": true, "percepts": true, "talents": false}
            })
            .as_object()
            .unwrap(),
        )
        .unwrap();
        assert!(
            fail_open.text.contains("Shared slide deck"),
            "{}",
            fail_open.text
        );
        assert!(
            fail_open.text.contains("Attended agenda notes"),
            "{}",
            fail_open.text
        );
        assert!(
            !fail_open.text.contains("Unfocused mail text"),
            "{}",
            fail_open.text
        );
        assert!(
            fail_open.text.contains("- Mail · background tab"),
            "{}",
            fail_open.text
        );
    }
}
