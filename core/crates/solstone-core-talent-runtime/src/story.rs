// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value, json};
use solstone_core_format::{stored_markdown::Document, talent_display::Copy, unspaced};
use solstone_core_transcripts::{EntrySource, OWNER_VOICE, VoiceNames};

use crate::contract::{CommitPlan, ParsedOutput, PrePostState};
use crate::{AGENT_ACTOR, NamedActor, PreparedTalent, StageError, UNKNOWN_ACTOR, stage_error};

pub(crate) const RELATIONS: &[&str] = &[
    "works-with",
    "works-at",
    "reports-to",
    "family-of",
    "knows",
    "uses",
    "created",
    "other",
];

/// Runtime-owned config key: a Story body made of the activity's own source
/// words, set at preparation when [`source_document`] admits its source.
pub(crate) const SOURCE_BODY_KEY: &str = "_source_body";
/// Runtime-owned config key: the response says its request reached the model
/// whole, with nothing fitted away.
pub(crate) const INPUT_WHOLE_KEY: &str = "_input_whole";

/// The built-in Story talents whose source-word body was measured.
const SOURCE_BODY_TALENTS: &[&str] = &["work", "conversation"];
const MAX_QUOTE_CHARS: usize = 400;
/// The working field a story talent fills first while an owner's account stands.
pub(crate) const REPEATED_ACCOUNT: &str = "correction";
/// A longer account is not copied: story talents get 1280 to 1536 output tokens,
/// and a copy that used them up would cut off the JSON and lose the whole run.
pub(crate) const REPEATED_ACCOUNT_MAX_BYTES: usize = 1200;
/// The body is kept whole for readers of the activity record, including the
/// morning briefing: clipping its last words can hide a cancellation or correction
/// of an earlier claim.
pub(crate) const MAX_STORY_BODY_CHARS: usize = 1_800;

/// A Story body that quotes every word of a short activity source, framed by
/// who the producer says wrote or said it: one imported conversation, or
/// recorded speech whose speakers are framed by the journal's voice gate.
/// `None` for any other talent, source or request, which keeps the model's
/// own body.
#[cfg(test)]
pub(crate) fn source_body(
    name: &str,
    config: &Map<String, Value>,
    sources: &[Option<EntrySource>],
) -> Option<String> {
    source_document(name, config, sources).map(Document::into_text)
}

pub(crate) fn source_document(
    name: &str,
    config: &Map<String, Value>,
    sources: &[Option<EntrySource>],
) -> Option<Document> {
    if !SOURCE_BODY_TALENTS.contains(&name) || config.contains_key("messages") {
        return None;
    }
    let hook = config.get("hook")?.as_object()?;
    if hook.len() != 1 || hook.get("post")?.as_str()? != "story" {
        return None;
    }
    let transcript = config.get("transcript")?.as_str()?;
    // The model read only the measured task: this transcript and the talent's
    // own instruction. Words a request adds can ask for a body that the
    // source's words are not.
    let instruction = config.get("user_instruction")?.as_str()?;
    if crate::model_text_parts(config) != [transcript, instruction] {
        return None;
    }
    let sources = sources
        .iter()
        .map(Option::as_ref)
        .collect::<Option<Vec<_>>>()?;
    // Every line of every file is one the model reads.
    if sources.is_empty()
        || sources.iter().any(|source| {
            source.unparsed_lines != 0
                || !source
                    .chunks
                    .iter()
                    .all(|(rendered, _)| transcript.contains(rendered.as_str()))
        })
    {
        return None;
    }
    let quotes = match sources.as_slice() {
        [source] => quoted_lines(source)?,
        // Several files quote together only as recorded speech, one file per
        // segment: two files of one segment would lose their turn order. Each
        // file numbers its speakers on its own, so numbers are not carried.
        [first, rest @ ..] if rest.iter().all(|source| source.file == first.file) => sources
            .iter()
            .map(|source| spoken_lines(source, false, false))
            .collect::<Option<Vec<_>>>()?
            .concat(),
        _ => return None,
    };
    quoting_document(quotes)
}

/// The words in `quotes`, in order, each introduced by who said them. People the
/// journal can't place are introduced once for all they say in a row.
fn quoting_document(quotes: Vec<(Framing, &str)>) -> Option<Document> {
    let mut said: Vec<Copy> = Vec::new();
    let mut length = 0;
    for (framing, text) in quotes {
        let text = text.trim();
        if text.is_empty()
            || text.chars().count() > MAX_QUOTE_CHARS
            || text
                .chars()
                .any(|c| matches!(c, '"' | '“' | '”') || (c.is_control() && c != '\n'))
        {
            return None;
        }
        let quotation = framing.quotation(text);
        // Measured with every line introduced on its own, so that introducing a
        // run once doesn't let a longer source in.
        length += usize::from(length > 0) + quotation.render("en-US").chars().count();
        match (quotation, said.last_mut()) {
            (Copy::UnknownSpeech { quote }, Some(Copy::SomeoneSaid { quotes })) => {
                quotes.push(quote);
            }
            (Copy::UnknownSpeech { quote }, _) => said.push(Copy::SomeoneSaid {
                quotes: vec![quote],
            }),
            (quotation, _) => said.push(quotation),
        }
    }
    let mut body = Document::default();
    for quotation in said {
        if !body.is_empty() {
            body.push_str(" ");
        }
        body.push_talent(quotation);
    }
    (length <= MAX_STORY_BODY_CHARS).then_some(body)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Framing {
    OwnerMessage(String),
    AgentMessage(String),
    Owner,
    Named(String),
    Unknown,
    Numbered(String),
}

impl Framing {
    fn quotation(&self, text: &str) -> Copy {
        let quote = text.into();
        match self {
            Self::OwnerMessage(date) => Copy::OwnerMessage {
                date: date.clone(),
                quote,
            },
            Self::AgentMessage(date) => Copy::AgentMessage {
                date: date.clone(),
                quote,
            },
            Self::Owner => Copy::OwnerSpeech { quote },
            Self::Named(name) => Copy::NamedSpeech {
                name: name.clone(),
                quote,
            },
            Self::Unknown => Copy::UnknownSpeech { quote },
            Self::Numbered(speaker) => Copy::NumberedSpeech {
                speaker: speaker.clone(),
                quote,
            },
        }
    }
}

/// Each rendered line's framing and source words, or `None` when the file is
/// not exactly one of the measured shapes. Beside those words the model may
/// read only fixed headings and producer-written ids, never other text that
/// could set the words' context: a screen frame's session and window names
/// and its description can, so screen sources keep the model's body.
fn quoted_lines(source: &EntrySource) -> Option<Vec<(Framing, &str)>> {
    let stream = source.stream.as_deref().unwrap_or_default();
    // The line rendered from this record, at this position.
    let rendered = |index: usize, record: &Map<String, Value>| -> Option<&str> {
        let (text, from) = source.chunks.get(index)?;
        (from == record).then_some(text.as_str())
    };
    if stream.starts_with("import.") {
        // The native import names each participant role explicitly.
        if source.conversation_medium
            != Some(solstone_core_format::content::conversation::ConversationMedium::Written)
            || !matches!(stream, "import.chatgpt" | "import.claude" | "import.gemini")
            || source.file != "conversation_transcript.jsonl"
        {
            return None;
        }
        let (header, messages) = source.records.split_first()?;
        let imported = header.get("imported").and_then(Value::as_object);
        if !imported.is_some_and(|imported| imported.keys().eq(["id"]))
            || header.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "imported" | "model" | "first_sent_at" | "last_sent_at"
                )
            })
            || !match (header.get("first_sent_at"), header.get("last_sent_at")) {
                (None, None) => true,
                (Some(first), Some(last)) => {
                    let bounds =
                        |v: &Value| v.as_str().and_then(|s| s.parse::<jiff::Timestamp>().ok());
                    let dates = messages
                        .iter()
                        .filter_map(|r| r.get("sent_at").and_then(bounds));
                    bounds(first).is_some_and(|t| Some(t) == dates.clone().min())
                        && bounds(last).is_some_and(|t| Some(t) == dates.max())
                }
                _ => false,
            }
            || !header.get("model").is_none_or(Value::is_string)
            || messages.is_empty()
            || messages.len() != source.chunks.len()
        {
            return None;
        }
        messages
            .iter()
            .enumerate()
            .map(|(index, record)| {
                let fields = solstone_core_format::content::conversation::message_fields(
                    stream,
                    &source.file,
                    index + 1,
                    record,
                    false,
                )?;
                let framing = match fields["is_owner"].as_bool()? {
                    true => Framing::OwnerMessage,
                    false if record.get("speaker").and_then(Value::as_str) == Some("Assistant") => {
                        Framing::AgentMessage
                    }
                    false => return None,
                };
                let text = shown_text(record)?;
                if record.get("source")?.as_str()? != "import"
                    || record.get("start")?.as_str()?.is_empty()
                    || record.get("text")?.as_str()? != text
                    || record.get("truncated") == Some(&Value::Bool(true))
                    || solstone_core_format::content::has_partial_input(record)
                    || fields.get("to").is_some()
                    || fields.get("cc").is_some()
                    || fields.get("subject").is_some()
                    || fields.get("reply_to").is_some()
                    || fields.get("forwarded").is_some()
                    || fields.get("attachments").is_some()
                    || rendered(index, record)?
                        != solstone_core_transcripts::talent_message_turn(
                            stream,
                            &source.file,
                            index + 1,
                            record,
                            false,
                        )?
                {
                    return None;
                }
                let sent = fields["sent_at"]
                    .as_str()?
                    .parse::<jiff::Timestamp>()
                    .ok()?;
                let sent = solstone_core_time::utc_z(sent, solstone_core_time::Precision::Millis);
                Some((framing(sent), text))
            })
            .collect()
    } else {
        spoken_lines(source, true, true)
    }
}

/// Recorded speech, framed only as the voice gate named it: "You" for a line
/// in the owner's recognized voice, a person named by their voice, and
/// otherwise a speaker the journal has not identified. A name the file itself
/// carries is not voice evidence, and imported recordings keep the model body.
fn spoken_lines(source: &EntrySource, alone: bool, numbered: bool) -> Option<Vec<(Framing, &str)>> {
    let stream = source.stream.as_deref().unwrap_or_default();
    // A header record (the recording's file name) renders nothing; every other
    // record is a statement the model read.
    let statements = source
        .records
        .iter()
        .filter(|record| record.contains_key("start") || record.contains_key("text"))
        .collect::<Vec<_>>();
    if !source.is_speech_transcript()
        || stream.starts_with("import.")
        || statements.is_empty()
        || statements.len() != source.chunks.len()
    {
        return None;
    }
    let single = alone && statements.len() == 1;
    let mut ordinal = 0_i64;
    statements
        .into_iter()
        .enumerate()
        .map(|(index, record)| {
            let (text_from, from) = source.chunks.get(index)?;
            if from != record
                // One sentence may hold two speakers' words.
                || record.get("turn_boundary_suspect") == Some(&Value::Bool(true))
            {
                return None;
            }
            let start = record.get("start")?.as_str()?;
            ordinal += 1;
            let text = shown_text(record)?;
            let voiced = match solstone_core_transcripts::line_coordinate(record, Some(ordinal)) {
                Some(id) if source.voice_named.contains(&id) => {
                    // Agent reads apply labels by statement position; frame a
                    // voice only where both readings name the same line.
                    if id != ordinal {
                        return None;
                    }
                    true
                }
                _ => false,
            };
            let (label, framing) = match record.get("speaker") {
                Some(Value::String(name)) if voiced && name == OWNER_VOICE => {
                    (format!("{name}:"), Framing::Owner)
                }
                Some(Value::String(name)) if voiced => {
                    (format!("{name}:"), Framing::Named(name.clone()))
                }
                Some(Value::Number(speaker)) if single => {
                    (format!("Speaker {speaker}:"), Framing::Unknown)
                }
                Some(Value::Number(speaker)) if numbered => (
                    format!("Speaker {speaker}:"),
                    Framing::Numbered(speaker.to_string()),
                ),
                Some(Value::Number(speaker)) => (format!("Speaker {speaker}:"), Framing::Unknown),
                None if !single => (String::new(), Framing::Unknown),
                _ => return None,
            };
            let shown = if label.is_empty() {
                format!("[{start}] {text}")
            } else {
                format!("[{start}] {label} {text}")
            };
            (*text_from == shown).then_some((framing, text))
        })
        .collect()
}

/// The words a transcript line shows: its correction, else its text.
fn shown_text(record: &Map<String, Value>) -> Option<&str> {
    match record.get("corrected") {
        None | Some(Value::Null) => record.get("text")?.as_str(),
        Some(Value::String(corrected)) if corrected.is_empty() => record.get("text")?.as_str(),
        Some(Value::String(corrected)) => Some(corrected),
        Some(_) => None,
    }
}

/// The source-word body this run's Story carries: only when preparation
/// admitted one and the model read the whole request it was made from.
fn admitted_source_body(prepared: &PreparedTalent) -> Option<&str> {
    (!prepared.story_input_used && prepared.config.get(INPUT_WHOLE_KEY) == Some(&Value::Bool(true)))
        .then(|| prepared.config.get(SOURCE_BODY_KEY)?.as_str())
        .flatten()
}

/// What a Story run returns: the stored Story when its body quotes the source,
/// else the model's response unchanged.
pub fn output(
    response: &str,
    prepared: &PreparedTalent,
    state: &PrePostState,
) -> Result<String, StageError> {
    if admitted_source_body(prepared).is_none() && prepared.story_messages.is_none() {
        return Ok(response.to_owned());
    }
    match parse(response, prepared, state)? {
        ParsedOutput::Json(mut value) => {
            // Source-note provenance is runtime-owned journal metadata, never
            // another model-facing Story field.
            let object = value.as_object_mut().expect("parsed Story object");
            object.remove("_source_notes");
            object.remove("_body_display");
            Ok(value.to_string())
        }
        _ => Err(error(prepared, "story output is not JSON")),
    }
}

/// Asks a story talent to repeat the owner's account as the first thing it
/// writes: on a small model, its own copy of their words pulls what follows
/// toward them. `parse` drops the field, so it never reaches the record.
/// After the copied account, who it says did what, one row per person, before
/// the body: the small model writes the swap down the right way round once
/// more, right before the words that need it.
pub(crate) const ACCOUNT_ROLES: &str = "who_did_what";

pub(crate) fn repeat_account_first(schema: &mut Map<String, Value>) {
    let mut properties = Map::new();
    properties.insert(REPEATED_ACCOUNT.to_owned(), json!({"type": "string"}));
    properties.insert(
        ACCOUNT_ROLES.to_owned(),
        json!({"type": "array", "maxItems": 6, "items": {"type": "object", "additionalProperties": false,
            "required": ["who", "did"],
            "properties": {"who": {"type": "string"}, "did": {"type": "string"}}}}),
    );
    if let Some(rest) = schema.get("properties").and_then(Value::as_object) {
        properties.extend(rest.clone());
    }
    schema.insert("properties".to_owned(), Value::Object(properties));
    let mut required = vec![json!(REPEATED_ACCOUNT), json!(ACCOUNT_ROLES)];
    if let Some(rest) = schema.get("required").and_then(Value::as_array) {
        required.extend(rest.iter().cloned());
    }
    schema.insert("required".to_owned(), Value::Array(required));
}

/// An empty body is a parse error, not a silent merge. No topics is a valid
/// story: the talents are told to return `[]` when nothing is worth keeping.
/// `generate_and_write` turns a Story parse error into
/// `Finished`/`RejectedNoMutation` rather than `StageFailed`.
pub fn parse(
    output: &str,
    prepared: &PreparedTalent,
    _: &PrePostState,
) -> Result<ParsedOutput, StageError> {
    let mut value: Value = serde_json::from_str(output.trim())
        .map_err(|_| error(prepared, "story output is not JSON"))?;
    let object = value
        .as_object_mut()
        .ok_or_else(|| error(prepared, "story output is not an object"))?;
    let repeated_account_asked = prepared
        .config
        .get("json_schema")
        .and_then(|schema| schema.get("properties"))
        .is_some_and(|properties| properties.get(REPEATED_ACCOUNT).is_some());
    if repeated_account_asked {
        object.remove(REPEATED_ACCOUNT);
        object.remove(ACCOUNT_ROLES);
    }
    for key in object.keys() {
        if !matches!(key.as_str(), "body" | "topics" | "confidence" | "relations") {
            return Err(error(
                prepared,
                &format!("story output has unexpected field: {key}"),
            ));
        }
    }
    let body = object
        .get("body")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| error(prepared, "story output has invalid body"))?
        .to_owned();
    let topics = object
        .get("topics")
        .and_then(Value::as_array)
        .ok_or_else(|| error(prepared, "story output has invalid topics"))?;
    let mut clean_topics = Vec::new();
    for topic in topics {
        let topic = topic
            .as_str()
            .ok_or_else(|| error(prepared, "story output has invalid topics"))?
            .trim()
            .to_lowercase();
        if !topic.is_empty() && !clean_topics.contains(&topic) && clean_topics.len() < 10 {
            clean_topics.push(topic);
        }
    }
    let confidence = object
        .get("confidence")
        .and_then(Value::as_f64)
        .filter(|number| !number.is_nan())
        .ok_or_else(|| error(prepared, "story output has invalid confidence"))?;
    let clamped = confidence.clamp(0.0, 1.0);
    if clamped != confidence {
        log::warn!("story hook: clamped confidence {confidence} to {clamped}");
    }
    if !object.get("relations").is_some_and(Value::is_array) {
        return Err(error(prepared, "story output has invalid relations"));
    }
    // A valid Story over a short source carries the source's own words; its
    // topics, confidence and relations stay the model's.
    let source = admitted_source_body(prepared);
    let mut document = source
        .and(prepared.story_document.as_ref())
        .cloned()
        .unwrap_or_else(|| Document::plain(source.map_or(body, str::to_owned)));
    object.insert("body".into(), Value::String(document.to_string()));
    object.insert("topics".into(), json!(&clean_topics));
    object.insert("confidence".into(), json!(clamped));
    if let Some(supplement) = prepared.story_messages.as_ref().and_then(|candidate| {
        candidate.supplement(object["body"].as_str().expect("Story body"), &clean_topics)
    }) {
        let mut proposed = object.clone();
        proposed.insert("body".into(), Value::String(supplement.body));
        // An owner's schema may impose a smaller bound or a body pattern.
        // Optional notes cannot bypass the contract served to the model.
        let valid = prepared.config.get("json_schema").is_none_or(|schema| {
            jsonschema::validator_for(schema)
                .is_ok_and(|validator| validator.is_valid(&Value::Object(proposed.clone())))
        });
        if valid {
            document.append(&supplement.footer);
            *object = proposed;
            object.insert("_source_notes".into(), supplement.provenance);
        } else {
            log::debug!(
                "story message details omitted: enriched body does not satisfy the Story schema"
            );
        }
    }
    if let Some(receipt) = document.talent_receipt() {
        object.insert("_body_display".into(), receipt);
    }
    Ok(ParsedOutput::Json(value))
}

pub fn commit(
    parsed: ParsedOutput,
    prepared: &PreparedTalent,
    _: &PrePostState,
) -> Result<CommitPlan, StageError> {
    let ParsedOutput::Json(mut value) = parsed else {
        return Err(error(prepared, "story output is not JSON"));
    };
    let product_owner_quotes = crate::product_names::owner_quotes(&prepared.config, &value);
    // Only the runtime says a story's input was partial; never the model.
    let object = value
        .as_object_mut()
        .ok_or_else(|| error(prepared, "story output is not an object"))?;
    object.remove("partial_input");
    if !product_owner_quotes.is_empty() {
        object.insert("_product_owner_quotes".into(), json!(product_owner_quotes));
    }
    if let Some(budget) = prepared.config.get(crate::INPUT_BUDGET_KEY) {
        object.insert(
            "partial_input".into(),
            json!({
                "dropped_entries": budget.get("dropped_entries").cloned().unwrap_or(Value::Null),
                "dropped_chars": budget.get("dropped_chars").cloned().unwrap_or(Value::Null),
            }),
        );
    }
    if prepared.story_input_used
        && let Some(candidate) = &prepared.story_input
    {
        object.insert("_input_projection".into(), candidate.metadata.clone());
    }
    let facet = required(prepared, "facet")?;
    let day = required(prepared, "day")?;
    let record_id = prepared
        .config
        .get("activity")
        .and_then(Value::as_object)
        .and_then(|item| item.get("id"))
        .and_then(Value::as_str)
        .ok_or_else(|| error(prepared, "story is missing activity record id"))?;
    // What it read, so a story written over segments that changed while it
    // ran is never applied (see `crate::segments_changed`).
    let mut value = value;
    if let (Some(object), Some(read)) = (
        value.as_object_mut(),
        prepared
            .config
            .get("activity")
            .and_then(Value::as_object)
            .and_then(|item| item.get("segments")),
    ) {
        object.insert(crate::READ_SEGMENTS.into(), read.clone());
    }
    // Python returns "" after the mutation; CommittedNoOutput is explicit.
    Ok(CommitPlan::Write(crate::writers::WriteIntent::Story {
        destination_id: required(prepared, "destination_id")?.to_owned(),
        talent: prepared.name.clone(),
        facet: facet.to_owned(),
        day: day.to_owned(),
        record_id: record_id.to_owned(),
        value,
    }))
}

pub fn apply_story(
    root: &std::path::Path,
    talent: &str,
    facet: &str,
    destination_id: &str,
    day: &str,
    record_id: &str,
    value: &Value,
) -> Result<(), String> {
    apply_story_cancellable(
        root,
        talent,
        facet,
        destination_id,
        day,
        record_id,
        value,
        &solstone_core_generate::Cancellation::never(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_story_cancellable(
    root: &std::path::Path,
    talent: &str,
    facet: &str,
    destination_id: &str,
    day: &str,
    record_id: &str,
    value: &Value,
    cancellation: &solstone_core_generate::Cancellation,
) -> Result<(), String> {
    let _guard = solstone_core_facets::hold_activity_enrichment(root, facet, destination_id)
        .map_err(|error| error.to_string())?;
    crate::writers::check_cancellation(cancellation)?;
    let Some(record) = solstone_core_facets::get_activity_record(root, facet, day, record_id)
        .map_err(|error| error.to_string())?
    else {
        return Err("activity no longer exists".to_owned());
    };
    if crate::segments_changed(&record, value.get(crate::READ_SEGMENTS)) {
        // Made from segments the record no longer names (one went to the
        // trash while it ran): not applied, and nothing failed. The record is
        // asked to be written again from what it holds now.
        return Ok(());
    }
    // A reaction or article records what one account did. A later Story must
    // preserve that action and its byline when it publishes the activity.
    let observed = record
        .get("stream")
        .and_then(Value::as_str)
        .and_then(|stream| {
            let [segment] = record.get("segments")?.as_array()?.as_slice() else {
                return None;
            };
            crate::sense_grounding::observed_social_action(root, day, segment.as_str()?, stream)
                .map(|(_, summary)| summary)
        });
    let grounded = observed.as_ref().map(|body| {
        json!({
            "body": body, "topics": [], "confidence": 1.0, "relations": []
        })
    });
    let value = grounded.as_ref().unwrap_or(value);
    let journal_entities =
        solstone_core_entity::load_all_journal_entities(root).map_err(|error| error.to_string())?;
    let live = solstone_core_entity::LiveTypes::of(&journal_entities);
    let (entities, mut entity_polite_meta) =
        crate::detected_resolution_entities_with_polite_meta(root, facet, day, &live)?;
    let owner = crate::JournalOwner::from_entities(root, &journal_entities);
    for (entity, meta) in entities.iter().zip(entity_polite_meta.iter_mut()) {
        if (owner.id.is_some() && entity.id.as_deref() == owner.id.as_deref())
            || (meta.is_person && owner.actor(&entity.name) == NamedActor::Owner)
        {
            meta.is_principal = true;
        }
    }
    let mut polite_guards = solstone_core_entity::polite_guards_from_entities(
        &journal_entities,
        owner.forms.iter().map(String::as_str),
    );
    // Raw day detections are unpromoted mentions (and may include polite forms
    // of the owner, e.g. `"田中さん"` with slug `"tian_zhong_san"`): feed only
    // `conflicting_titles` so they never poison `other_person_guard_bases`.
    for (entity, meta) in entities.iter().zip(entity_polite_meta.iter()) {
        if !meta.is_person || entity.name.is_empty() {
            continue;
        }
        let forms =
            std::iter::once(entity.name.as_str()).chain(entity.aka.iter().map(String::as_str));
        polite_guards.record_blocked_person_forms(forms);
    }
    // In a spoken conversation, "you" rests on the owner's recognized voice.
    let heard = (talent == "conversation"
        && record.get("activity").and_then(Value::as_str) == Some("meeting"))
    .then(|| {
        owner_heard(
            root,
            day,
            &record,
            crate::transcript::voice_names(root).as_ref(),
        )
    })
    .flatten();
    let said = heard.as_deref().map(normalize_words).unwrap_or_default();
    let linkable = crate::entities::Linkable::in_facet(root, facet);
    // The owner's own references always resolve to the owner; "your agent" and
    // "unknown" never resolve, so neither can be matched to the owner by name.
    let resolve = |name: &str,
                   field: &str,
                   asked: solstone_core_entity_matching::NameOf|
     -> Result<Value, String> {
        match owner.actor_with_polite(name, asked.allows_polite()) {
            NamedActor::Owner => return Ok(owner.id.clone().map_or(Value::Null, Value::String)),
            NamedActor::Agent | NamedActor::Unknown => return Ok(Value::Null),
            NamedActor::Other => {}
        }
        Ok(solstone_core_entity::activity_name_with_polite_meta(
            root,
            name,
            &entities,
            &entity_polite_meta,
            Some(&polite_guards),
            asked,
            facet,
            json!({"lane":"talent.story","facet":facet,"day":day,"record_id":record_id,"field":field}),
            90.0,
        )
        .map_err(|error| error.to_string())?
        .entity_id
        .filter(|id| linkable.named(id, name))
        .map_or(Value::Null, Value::String))
    };
    let mut relations = Vec::new();
    for item in value["relations"].as_array().unwrap() {
        let Some(source) = item.as_object() else {
            log::warn!("story hook: skipping relation: expected object");
            continue;
        };
        if ["from", "to", "kind", "note"]
            .iter()
            .any(|field| !source.get(*field).is_some_and(Value::is_string))
        {
            log::warn!("story hook: skipping relation: missing required string field");
            continue;
        }
        let kind = source["kind"].as_str().unwrap();
        if !RELATIONS.contains(&kind)
            || (kind == "other" && source["note"].as_str().is_none_or(str::is_empty))
        {
            log::warn!("story hook: skipping relation: invalid kind");
            continue;
        }
        if source.get("quote").is_some_and(|item| !item.is_string()) {
            log::warn!("story hook: skipping relation: invalid quote");
            continue;
        }
        let mut row = source.clone();
        for (actor_field, id_field) in [("from", "from_entity_id"), ("to", "to_entity_id")] {
            if let Some(name) = row
                .get(actor_field)
                .and_then(Value::as_str)
                .map(str::to_owned)
            {
                let asked = if actor_field == "from" {
                    solstone_core_entity_matching::NameOf::PERSON
                } else {
                    crate::relation_target_name_of(kind)
                };
                let allow_polite = asked.allows_polite();
                let mut name = name.as_str();
                if owner.actor_with_polite(name, allow_polite) == NamedActor::Agent {
                    row.insert(actor_field.into(), Value::String(AGENT_ACTOR.to_owned()));
                }
                if owner.actor_with_polite(name, allow_polite) == NamedActor::Owner
                    && heard.is_some()
                {
                    if row
                        .get("quote")
                        .and_then(Value::as_str)
                        .is_some_and(|quote| {
                            quoted_from(quote, &said)
                                || (value
                                    .get("_product_owner_quotes")
                                    .and_then(Value::as_array)
                                    .is_some_and(|quotes| {
                                        quotes.iter().any(|q| q.as_str() == Some(quote))
                                    })
                                    && heard.as_ref().is_some_and(|lines| {
                                        crate::product_names::canonical_owner_quote(quote, lines)
                                    }))
                        })
                    {
                        row.insert("owner_evidence".into(), Value::String("voice".to_owned()));
                    } else {
                        row.insert(actor_field.into(), Value::String(UNKNOWN_ACTOR.to_owned()));
                        name = UNKNOWN_ACTOR;
                    }
                }
                let resolved = resolve(name, &format!("relations.{actor_field}"), asked)?;
                row.insert(id_field.into(), resolved);
            }
        }
        relations.push(Value::Object(row));
    }
    let mut patch = Map::new();
    let mut story = json!({"talent":talent,"body":value["body"],"topics":value["topics"],"confidence":value["confidence"]});
    // A story written from a fitted, clipped request says so on the record.
    if let Some(partial) = value.get("partial_input").filter(|item| item.is_object()) {
        story["partial_input"] = partial.clone();
    }
    // Rebuild the whole Story, including optional provenance, on every run.
    // Suppression therefore cannot leave notes describing an older body, and
    // the checked activity writer holds owner edits over both fields together.
    if let Some(notes) = value.get("_source_notes").filter(|item| item.is_object()) {
        story["source_notes"] = notes.clone();
    }
    if let Some(projection) = value
        .get("_input_projection")
        .filter(|item| item.is_object())
    {
        story["input_projection"] = projection.clone();
    }
    // The story is the one step that reads every segment of the activity, and
    // its opening sentence is already the line the morning briefing shows. So
    // it becomes the activity's line too, where each segment's own line could
    // only say what that segment held: an activity's last segment can miss a
    // show an earlier one recognized, or belong to what came next. A line the
    // owner wrote or edited stays theirs.
    let body_line = value["body"]
        .as_str()
        .map(|body| match value.get("_body_display") {
            Some(receipt) => Document::activity_line_source(body, receipt),
            None => body,
        });
    if record.get("source").and_then(Value::as_str) != Some("user")
        && let Some(line) = observed.or_else(|| body_line.and_then(activity_line))
    {
        for field in ["title", "description"] {
            if !solstone_core_facets::activity_field_held(&record, field) {
                patch.insert(field.into(), Value::String(line.clone()));
            }
        }
    }
    patch.insert("story".into(), story);
    patch.insert("relations".into(), Value::Array(relations));
    // The outer enrichment guard still owns the exclusive facet trust lock.
    // Retire the old attribution before an equal-worded model Story can replace it.
    let path = solstone_core_format::talent_display::activity_path(root, facet, day);
    let retired = std::cell::Cell::new(false);
    let published = solstone_core_facets::update_activity_record_checked(
        root,
        facet,
        day,
        record_id,
        &patch,
        "story",
        "",
        &solstone_core_time::utc_rfc3339(jiff::Timestamp::now()),
        || {
            crate::writers::check_cancellation(cancellation)?;
            if !retired.get() {
                solstone_core_format::talent_display::publish(root, &path, record_id, None)
                    .map_err(|error| error.to_string())?;
                retired.set(true);
            }
            Ok(())
        },
    )
    .map_err(|error| error.to_string())?
    .ok_or("activity no longer exists")?;
    let _ = solstone_core_segment::visual_still::mark_day_media_pending(
        root,
        day,
        jiff::Timestamp::now().as_millisecond(),
        false,
        "story_published",
    );
    let receipt = value.get("_body_display").and_then(|body| {
        let end = body_line.and_then(first_sentence).map(str::len);
        solstone_core_format::talent_display::story_receipt(&published, body, end)
    });
    if let Some(receipt) = receipt {
        match solstone_core_format::talent_display::publish(root, &path, record_id, Some(receipt)) {
            Err(error) => log::warn!("could not publish Story display metadata: {error}"),
            Ok(()) => {
                // The activity store queues before its caller can publish display metadata.
                if let Err(error) = solstone_core_indexer_store::todo::enqueue_path(root, &path) {
                    crate::writers::index_warning(&format!(
                        "Story search update could not be queued: {error}"
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Words a period follows inside a sentence: titles, initials' companions and
/// the like. "Dr. Achebe explained…" is one sentence, not "Dr."
const ABBREVIATIONS: [&str; 12] = [
    "Dr", "Mr", "Mrs", "Ms", "Prof", "St", "Jr", "Sr", "vs", "etc", "e.g", "i.e",
];

/// Longer than this, an opening sentence is a run-on, not a line: the activity
/// keeps the line it had.
const ACTIVITY_LINE_MAX_CHARS: usize = 320;

/// The activity's line from its story: the first sentence, in the shape every
/// segment's line has ("Met with Mina…", not "You met with Mina…"). A sentence
/// whose subject is more than the owner ("You and Mina…") keeps it, and
/// non-owner subjects such as "Your agent…" pass through untouched.
pub(crate) fn activity_line(body: &str) -> Option<String> {
    let first = first_sentence(body.trim())?;
    let line = if is_you_and_opener(first) {
        first.to_owned()
    } else {
        solstone_core_system::activity_state::normalize_activity_description(first)
    };
    (!line.is_empty() && line.chars().count() <= ACTIVITY_LINE_MAX_CHARS).then_some(line)
}

fn is_you_and_opener(sentence: &str) -> bool {
    let mut words = sentence.split_whitespace();
    matches!(
        (words.next(), words.next()),
        (Some(first), Some(second))
            if first.eq_ignore_ascii_case("you") && second.eq_ignore_ascii_case("and")
    )
}

/// The part of `text` before its first Markdown heading.
fn before_heading(text: &str) -> &str {
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
        if (1..=6).contains(&hashes) && line[hashes..].starts_with([' ', '\t']) {
            return text[..start].trim_end();
        }
        start += line.len();
    }
    text
}

fn first_sentence(text: &str) -> Option<&str> {
    // Notes under a heading are not part of what the opening says.
    let text = before_heading(text);
    if text.is_empty() {
        return None;
    }
    for (index, mark) in text.char_indices() {
        if !matches!(mark, '.' | '!' | '?') {
            continue;
        }
        let end = index + mark.len_utf8();
        let after = &text[end..];
        let next = after.trim_start().chars().next();
        if !(after.is_empty()
            || (after.starts_with(char::is_whitespace)
                && next.is_some_and(|next| next.is_uppercase() || next == '"')))
        {
            continue;
        }
        let word = text[..index]
            .rsplit(char::is_whitespace)
            .next()
            .unwrap_or("");
        let initial = word.chars().count() == 1 && word.chars().all(char::is_uppercase);
        if mark == '.' && (ABBREVIATIONS.contains(&word) || initial) {
            continue;
        }
        return Some(text[..end].trim());
    }
    Some(text)
}

/// What the owner said in the activity's audio, by recognized voice: `None`
/// when it has no audio transcript, empty when no line is the owner's.
/// `voices` is the journal's `voice_names`, loaded once by the caller: it reads
/// every entity, so a caller walking many records must not reload it per record.
pub(crate) fn owner_heard(
    root: &std::path::Path,
    day: &str,
    record: &Map<String, Value>,
    voices: Option<&VoiceNames>,
) -> Option<Vec<String>> {
    owner_heard_sentences(root, day, record, voices).map(|sentences| {
        sentences
            .into_iter()
            .map(|sentence| sentence.text)
            .collect()
    })
}

pub(crate) fn owner_heard_sentences(
    root: &std::path::Path,
    day: &str,
    record: &Map<String, Value>,
    voices: Option<&VoiceNames>,
) -> Option<Vec<solstone_core_transcripts::OwnerVoiceSentence>> {
    let day_dir = root.join("chronicle").join(day);
    // A record that names its stream reads only that stream's audio: another
    // stream can hold a segment with the same key.
    let stream = record.get("stream").and_then(Value::as_str);
    let mut audio = false;
    let mut said = Vec::new();
    for segment in record
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let mut dirs = std::fs::read_dir(&day_dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| stream.is_none_or(|stream| entry.file_name() == stream))
            .map(|entry| entry.path().join(segment))
            .collect::<Vec<_>>();
        if stream.is_none() {
            dirs.push(day_dir.join(segment));
        }
        for dir in dirs.into_iter().filter(|dir| dir.is_dir()) {
            let has_audio = std::fs::read_dir(&dir)
                .into_iter()
                .flatten()
                .flatten()
                .any(|entry| {
                    entry.file_name().to_str().is_some_and(|name| {
                        name.ends_with("audio.jsonl")
                            || solstone_core_format::audio_archive::is_audio_archive_transcript_name(
                                name,
                            )
                    }) || solstone_core_transcripts::is_transcribe_output(&entry.path())
                });
            if !has_audio {
                continue;
            }
            audio = true;
            if !matches!(solstone_core_segment::owner_deleted(&dir), Ok(false)) {
                continue;
            }
            if let Some(voices) = voices {
                said.extend(solstone_core_transcripts::owner_voice_sentences(
                    &dir, voices,
                ));
            }
        }
    }
    audio.then_some(said)
}

/// Lowercase words with punctuation dropped, one space apart. A letter of
/// writing without spaces is a word of its own, with its marks.
fn normalize_words(lines: &[String]) -> String {
    let lowered = lines.join(" ").to_lowercase();
    let mut spaced = String::with_capacity(lowered.len());
    for word in unspaced::words(&lowered) {
        spaced.push(' ');
        spaced.extend(word.text.chars().map(|c| {
            let kept = c.is_alphanumeric() || (word.in_unspaced_run && unspaced::is_mark(c));
            if kept { c } else { ' ' }
        }));
    }
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A quote of at least three words that appears, word for word, in what the owner said.
fn quoted_from(quote: &str, said: &str) -> bool {
    let quote = normalize_words(&[quote.to_owned()]);
    unspaced::has_three_words(&quote) && format!(" {said} ").contains(&format!(" {quote} "))
}

fn required<'a>(prepared: &'a PreparedTalent, field: &str) -> Result<&'a str, StageError> {
    prepared
        .config
        .get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| error(prepared, &format!("story is missing {field}")))
}
fn error(prepared: &PreparedTalent, detail: &str) -> StageError {
    stage_error("post-parse", "story", prepared, detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ExecutionContext;
    #[cfg(all(test, unix, feature = "full-tests"))]
    use crate::contract::{CommitDisposition, STORY};
    #[cfg(all(test, unix, feature = "full-tests"))]
    use crate::generate_and_write;
    use std::fs;

    #[test]
    fn a_body_window_is_never_an_activitys_audio() {
        use solstone_core_segment::body_twins::{Beside, lay};
        for beside in [
            Beside::Nothing,
            Beside::BodyWindow,
            Beside::DeletedBodyWindow,
            Beside::RetiredCard,
        ] {
            let root = tempfile::tempdir().unwrap();
            let twins = lay(root.path(), "20261010", "090000_300", &[], beside);
            let record = serde_json::json!({"segments": ["090000_300"]});
            let record = record.as_object().unwrap();
            // No audio in the capture: a body window doesn't supply any.
            assert_eq!(
                owner_heard(root.path(), "20261010", record, None),
                None,
                "{beside:?}"
            );
            fs::write(
                twins.capture.join("audio.jsonl"),
                "{}\n{\"start\":\"00:00:01\",\"text\":\"hello there friend\"}\n",
            )
            .unwrap();
            assert_eq!(
                owner_heard(root.path(), "20261010", record, None),
                Some(Vec::new()),
                "{beside:?}"
            );
        }
    }

    #[test]
    fn a_quote_in_unspaced_writing_is_found_in_what_the_owner_said() {
        let said = normalize_words(&[
            "好的,那我星期五把合同寄给你。".to_owned(),
            "ผมจะส่งงานใหม่วันศุกร์ครับ".to_owned(),
        ]);
        for quote in [
            "我星期五把合同寄给你",
            "“我 星期五 把合同寄给你。”",
            "จะส่งงานใหม่วันศุกร์",
        ] {
            assert!(quoted_from(quote, &said), "{quote}");
        }
        // The last is said, but too short to say who made a commitment.
        for quote in ["合同", "我星期四把合同寄给你", "寄给你", "จะส่งงานใหม่วันศุกร"]
        {
            assert!(!quoted_from(quote, &said), "{quote}");
        }
    }

    #[test]
    fn a_quote_is_said_by_you_on_the_line_the_owner_says_was_theirs() {
        use solstone_core_speaker_id::owner_line_labels::{
            LineFingerprint, OwnerLineEntry, encode_owner_line_labels, owner_line_labels_path,
        };
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("chronicle/20260101/watch/090000_300");
        fs::create_dir_all(dir.join("talents")).unwrap();
        let lines = [
            r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"We should ship the deck"}"#,
            r#"{"start":"00:00:02","speaker":2,"sentence_id":2,"text":"I will send it"}"#,
        ];
        fs::write(dir.join("audio.jsonl"), lines.join("\n") + "\n").unwrap();
        fs::write(
            dir.join("talents/speaker_labels.json"),
            json!({"labels":[
                {"sentence_id":1,"speaker":"quinn","method":"acoustic","confidence":"high","attribution_policy":2},
                {"sentence_id":2,"speaker":"owner","method":"owner_centroid","confidence":"high","attribution_policy":2}
            ]})
            .to_string(),
        )
        .unwrap();
        let voices = VoiceNames {
            principal: "owner".into(),
            owner_voice_confirmed: true,
            people: [
                ("quinn".to_owned(), "Quinn".to_owned()),
                ("pat".to_owned(), "Pat".to_owned()),
            ]
            .into(),
            owner_name: None,
        };
        let record = json!({"segments":["090000_300"]})
            .as_object()
            .unwrap()
            .clone();
        let said = || {
            normalize_words(&owner_heard(root.path(), "20260101", &record, Some(&voices)).unwrap())
        };
        assert!(quoted_from("I will send it", &said()));
        assert!(!quoted_from("We should ship the deck", &said()));

        let entry = |line: usize, speaker: &str| {
            let Value::Object(record) = serde_json::from_str(lines[line - 1]).unwrap() else {
                unreachable!()
            };
            OwnerLineEntry {
                source: "audio".into(),
                sentence_id: line as i64,
                fingerprint: LineFingerprint::of_record(&record),
                speaker: Some(speaker.into()),
                set_at: "2026-10-31T12:00:00Z".into(),
            }
        };
        fs::write(
            owner_line_labels_path(&dir),
            encode_owner_line_labels(&[entry(1, "owner"), entry(2, "pat")]),
        )
        .unwrap();
        assert!(quoted_from("We should ship the deck", &said()));
        assert!(!quoted_from("I will send it", &said()));
    }

    #[test]
    fn source_note_provenance_is_replaced_with_the_body_and_owner_held_together() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let row = json!({"id":"activity-1","activity":"reading","segments":["090000_300"]});
        let _ = solstone_core_facets::append_activity_record(
            root.path(),
            "work",
            "20260101",
            row.as_object().unwrap().clone(),
        )
        .unwrap();
        let destination =
            solstone_core_facets::observe_facet_write_identity(root.path(), "work").unwrap();
        let read = || {
            solstone_core_facets::get_activity_record(root.path(), "work", "20260101", "activity-1")
                .unwrap()
                .unwrap()
        };
        let enriched = json!({"body":"Overview.\n\nLiteral notes.","topics":["release request"],"confidence":0.5,"relations":[],"_source_notes":{"sources":[{"sha256":"fixture"}]},"_input_projection":{"kind":"processed_segment_results"}});
        apply_story(
            root.path(),
            "work",
            "work",
            &destination,
            "20260101",
            "activity-1",
            &enriched,
        )
        .unwrap();
        assert_eq!(read()["story"]["source_notes"], enriched["_source_notes"]);
        let plain = json!({"body":"New overview.","topics":["release request"],"confidence":0.5,"relations":[]});
        apply_story(
            root.path(),
            "work",
            "work",
            &destination,
            "20260101",
            "activity-1",
            &plain,
        )
        .unwrap();
        let replaced = read();
        assert_eq!(replaced["story"]["body"], plain["body"]);
        assert!(replaced["story"].get("source_notes").is_none());
        assert!(replaced["story"].get("input_projection").is_none());

        let held_story = json!({"body":"Owner wording.","source_notes":{"owner_note":true}});
        solstone_core_facets::update_activity_record(
            root.path(),
            "work",
            "20260101",
            "activity-1",
            &Map::from_iter([("story".into(), held_story.clone())]),
            "owner:test",
            "hold",
            "2026-01-01T10:00:00Z",
        )
        .unwrap();
        let error = apply_story(
            root.path(),
            "work",
            "work",
            &destination,
            "20260101",
            "activity-1",
            &enriched,
        )
        .unwrap_err();
        assert_eq!(error, "activity output is held by owner");
        assert_eq!(read()["story"], held_story);
    }

    #[test]
    fn the_story_opening_becomes_the_activity_line_unless_the_owner_wrote_it() {
        assert_eq!(
            activity_line("You listened to a podcast episode hosted by Priya. Then Tom spoke.")
                .as_deref(),
            Some("Listened to a podcast episode hosted by Priya.")
        );
        assert_eq!(
            activity_line("You heard Dr. Achebe and J. Ruiz explain aquifers. Later, more.")
                .as_deref(),
            Some("Heard Dr. Achebe and J. Ruiz explain aquifers.")
        );
        assert_eq!(
            activity_line("You and Joel planned a camping trip. Marta drove.").as_deref(),
            Some("You and Joel planned a camping trip.")
        );
        assert_eq!(
            activity_line("The user reviewed the retry patch. Later, tests passed.").as_deref(),
            Some("Reviewed the retry patch.")
        );
        assert_eq!(
            activity_line("The owner was updating the build config.").as_deref(),
            Some("Updating the build config.")
        );
        assert_eq!(
            activity_line("This person debugged the socket timeout.").as_deref(),
            Some("Debugged the socket timeout.")
        );
        assert_eq!(
            activity_line("I merged the parser fix.").as_deref(),
            Some("Merged the parser fix.")
        );
        assert_eq!(
            activity_line(
                "Your agent ran cargo test and fixed the lint failure. You reviewed the diff."
            )
            .as_deref(),
            Some("Your agent ran cargo test and fixed the lint failure.")
        );
        assert_eq!(
            activity_line("Someone described a trip").as_deref(),
            Some("Someone described a trip")
        );
        // Notes under the body are not part of its opening sentence.
        for body in [
            "You listened to a podcast about aquifers.\n\n### Screen Notes (unverified)\n- A map was open.",
            "You listened to a podcast about aquifers\n\n### Screen Notes (unverified)\n- A map was open. More.",
        ] {
            let line = activity_line(body).unwrap();
            assert_eq!(
                line.trim_end_matches('.'),
                "Listened to a podcast about aquifers"
            );
        }
        assert_eq!(
            activity_line("You closed issue #42 and issue #43. Then lunch.").as_deref(),
            Some("Closed issue #42 and issue #43.")
        );
        assert_eq!(activity_line("  "), None);
        assert_eq!(
            activity_line(&format!("You talked about {}", "the plan and ".repeat(40))),
            None
        );

        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let stream = format!("import.bluesky.{}", "a".repeat(64));
        let segment = root
            .path()
            .join("chronicle/20260101")
            .join(&stream)
            .join("190000_1");
        std::fs::create_dir_all(&segment).unwrap();
        std::fs::write(
            segment.join("social.json"),
            json!({"kind":"article","handle":"publisher.test",
            "value":{"title":"Orbits","contributors":[{"role":"writer","displayName":"Alex"}]}})
            .to_string(),
        )
        .unwrap();
        for row in [
            json!({"id":"article","activity":"social","segments":["190000_1"],"stream":stream}),
            json!({"id":"show","activity":"social","segments":["190000_300","190500_300"],
                "description":"Discussed software architecture with a colleague."}),
            json!({"id":"edited","activity":"meeting","segments":["200000_300"],
                "description":"Edited Python code."}),
            json!({"id":"mine","activity":"meeting","source":"user","title":"Launch sync",
                "description":"Owner wrote this.","segments":["210000_300"]}),
        ] {
            let _ = solstone_core_facets::append_activity_record(
                root.path(),
                "work",
                "20260101",
                row.as_object().unwrap().clone(),
            )
            .unwrap();
        }
        solstone_core_facets::update_activity_record(
            root.path(),
            "work",
            "20260101",
            "edited",
            &Map::from_iter([("title".into(), json!("Call with Priya"))]),
            "owner:update",
            "",
            "2026-01-01T10:00:00Z",
        )
        .unwrap();
        let destination =
            solstone_core_facets::observe_facet_write_identity(root.path(), "work").unwrap();
        let story = json!({"body":"You listened to a podcast episode about architecture. The hosts argued for monoliths.",
            "topics":["architecture"],"confidence":0.7,"relations":[]});
        for id in ["show", "edited", "mine", "article"] {
            apply_story(
                root.path(),
                "conversation",
                "work",
                &destination,
                "20260101",
                id,
                &story,
            )
            .unwrap();
        }
        let read = |id: &str| {
            solstone_core_facets::get_activity_record(root.path(), "work", "20260101", id)
                .unwrap()
                .unwrap()
        };
        let line = "Listened to a podcast episode about architecture.";
        let article = read("article");
        let title = article["title"].as_str().unwrap();
        assert!(
            title.contains("publisher.test") && title.contains("Orbits") && title.contains("Alex")
        );
        assert_eq!(article["story"]["body"], article["title"]);
        assert_eq!(article["story"]["topics"], json!([]));
        assert_eq!(read("show")["title"], line);
        assert_eq!(read("show")["description"], line);
        // The owner's title holds, the rest of the story still lands.
        assert_eq!(read("edited")["title"], "Call with Priya");
        assert_eq!(read("edited")["description"], line);
        assert_eq!(read("edited")["story"]["body"], story["body"]);
        // An activity the owner made keeps its own words.
        assert_eq!(read("mine")["title"], "Launch sync");
        assert_eq!(read("mine")["description"], "Owner wrote this.");
        assert_eq!(read("mine")["story"]["body"], story["body"]);

        // Third-person openers strip into title/description while story.body
        // stays verbatim (including any quoted speech) and "Your agent ..." is preserved.
        for (id, body, want_line) in [
            (
                "third-person",
                "The user updated the build script. \"Speaker 2 said hold off,\" you noted.",
                "Updated the build script.",
            ),
            (
                "agent-open",
                "Your agent ran cargo test and fixed the lint failure. You reviewed the diff.",
                "Your agent ran cargo test and fixed the lint failure.",
            ),
        ] {
            let _ = solstone_core_facets::append_activity_record(
                root.path(),
                "work",
                "20260101",
                json!({"id": id, "activity": "coding", "segments": ["220000_300"], "description": "Initial."})
                    .as_object()
                    .unwrap()
                    .clone(),
            )
            .unwrap();
            let payload = json!({"body": body, "topics": [], "confidence": 0.8, "relations": []});
            apply_story(
                root.path(),
                "work",
                "work",
                &destination,
                "20260101",
                id,
                &payload,
            )
            .unwrap();
            let saved = read(id);
            assert_eq!(saved["title"], want_line);
            assert_eq!(saved["description"], want_line);
            assert_eq!(saved["story"]["body"], body);
        }
    }

    #[test]
    fn spoken_you_rests_on_the_owners_recognized_voice() {
        let story_for = |method: &str, talent: &str| {
            let root = tempfile::tempdir().unwrap();
            solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None)
                .unwrap();
            let write = |path: &str, text: String| {
                let path = root.path().join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            };
            write(
                "config/journal.json",
                json!({"identity":{"name":"Jordan Rivers"}}).to_string(),
            );
            write(
                "entities/jordan/entity.json",
                json!({"id":"jordan","name":"Jordan Rivers","type":"Person","is_principal":true})
                    .to_string(),
            );
            write(
                "facets/work/activities/20260101.jsonl",
                json!({"id":"meeting-1","activity":"meeting","segments":["090000_300"]})
                    .to_string()
                    + "\n",
            );
            write(
                "chronicle/20260101/watch/090000_300/audio.jsonl",
                r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"I will send it"}"#
                    .into(),
            );
            write(
                "chronicle/20260101/watch/090000_300/talents/speaker_labels.json",
                json!({"labels":[{"sentence_id":1,"speaker":"jordan","method":method}]})
                    .to_string(),
            );
            let prepared = PreparedTalent::new(
                talent.into(),
                Map::from_iter([
                    ("facet".into(), json!("work")),
                    (
                        "destination_id".into(),
                        json!(
                            solstone_core_facets::observe_facet_write_identity(root.path(), "work")
                                .unwrap()
                        ),
                    ),
                    ("day".into(), json!("20260101")),
                    ("activity".into(), json!({"id":"meeting-1"})),
                ]),
            );
            let output = json!({
                "body":"You agreed to send the deck.",
                "topics":[],
                "confidence":0.9,
                "relations":[
                    {"from":"you","to":"Priya","kind":"works-with","note":"","quote":"I will send it"},
                    {"from":"you","to":"Priya","kind":"works-with","note":"","quote":""}
                ]
            })
            .to_string();
            let plan = commit(
                parse(&output, &prepared, &PrePostState::None).unwrap(),
                &prepared,
                &PrePostState::None,
            )
            .unwrap();
            crate::writers::apply(
                plan,
                &ExecutionContext {
                    journal: root.path().into(),
                },
            )
            .unwrap();
            solstone_core_facets::get_activity_record(root.path(), "work", "20260101", "meeting-1")
                .unwrap()
                .unwrap()["relations"]
                .clone()
        };
        // The owner's own assignment of the line is their voice, and an item
        // quoting those words is what the owner said.
        let heard = story_for("user_confirmed", "conversation");
        assert_eq!(heard[0]["from"], "you");
        assert_eq!(heard[0]["from_entity_id"], "jordan");
        assert_eq!(heard[0]["owner_evidence"], "voice");
        // An item that quotes nothing the owner said is not shown to be theirs.
        assert_eq!(heard[1]["from"], "unknown");
        assert!(heard[1]["from_entity_id"].is_null());
        assert!(heard[1].get("owner_evidence").is_none());
        // A centroid match without a confirmed voiceprint is not their voice.
        let unheard = story_for("owner_centroid", "conversation");
        for item in unheard.as_array().unwrap() {
            assert_eq!(item["from"], "unknown");
            assert!(item["from_entity_id"].is_null());
            assert!(item.get("owner_evidence").is_none());
        }
        // Work Stories are judged by what was typed and sent, not by voice.
        let work = story_for("owner_centroid", "work");
        assert_eq!(work[0]["from_entity_id"], "jordan");
        assert!(work[0].get("owner_evidence").is_none());
    }

    /// Someone the owner blocked, hid in the facet or deleted is named as the story
    /// wrote them, with no link. Someone the day only detected still has one.
    #[test]
    fn a_story_never_links_someone_the_owner_hid() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        let write = |path: &str, text: String| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        let people = [
            ("priya", "Priya Shah"),
            ("blocked", "Omar Blocked"),
            ("named", "Lena Hidden"),
            ("deleted", "Kofi Deleted"),
            ("damaged", "Nora Damaged"),
            ("detected", "Mina Detected"),
        ];
        // Whether the owner blocked them can't be told.
        write("entities/damaged/entity.json", "{not json".into());
        for (id, name) in &people[..3] {
            write(
                &format!("entities/{id}/entity.json"),
                json!({"id":id,"name":name,"type":"Person","blocked":*id == "blocked"}).to_string(),
            );
        }
        write(
            "entities/retired.json",
            json!({"ids":{"deleted":{"state":"deleted","dir":"deleted"}}}).to_string(),
        );
        write(
            "facets/work/entities/20260101.jsonl",
            people
                .map(|(id, name)| json!({"id":id,"name":name,"type":"Person"}).to_string() + "\n")
                .concat(),
        );
        let hides = "facets/work/hidden-names.json";
        let linked = |hidden: &str| {
            write(hides, hidden.to_owned());
            write(
                "facets/work/activities/20260101.jsonl",
                "{\"id\":\"activity-1\"}\n".into(),
            );
            let prepared = PreparedTalent::new(
                "work".into(),
                Map::from_iter([
                    ("facet".into(), json!("work")),
                    (
                        "destination_id".into(),
                        json!(
                            solstone_core_facets::observe_facet_write_identity(root, "work")
                                .unwrap()
                        ),
                    ),
                    ("day".into(), json!("20260101")),
                    ("activity".into(), json!({"id":"activity-1"})),
                ]),
            );
            let output = json!({
                "body":"You planned the launch.", "topics":[], "confidence":0.9,
                "relations": people.map(|(_, name)| {
                    json!({"from":"you","to":name,"kind":"works-with","note":""})
                }),
            })
            .to_string();
            let plan = commit(
                parse(&output, &prepared, &PrePostState::None).unwrap(),
                &prepared,
                &PrePostState::None,
            )
            .unwrap();
            crate::writers::apply(
                plan,
                &ExecutionContext {
                    journal: root.into(),
                },
            )
            .unwrap();
            let record =
                solstone_core_facets::get_activity_record(root, "work", "20260101", "activity-1")
                    .unwrap()
                    .unwrap();
            record["relations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|relation| {
                    (
                        relation["to"].as_str().unwrap().to_owned(),
                        relation["to_entity_id"].as_str().map(str::to_owned),
                    )
                })
                .collect::<Vec<_>>()
        };
        let expected = |shown: &[&str]| {
            people
                .map(|(id, name)| (name.to_owned(), shown.contains(&id).then(|| id.to_owned())))
                .to_vec()
        };
        assert_eq!(
            linked(r#"{"names": [{"name": "Lena Hidden", "hidden_at": "2026-01-01T00:00:00Z"}]}"#),
            expected(&["priya", "detected"])
        );
        // What the owner hid can't be read, so nobody is linked.
        assert_eq!(linked("{not json"), expected(&[]));
    }

    #[test]
    fn story_actors_resolve_the_owner_and_never_resolve_the_agent_or_unknown() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let write = |path: &str, text: String| {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        write(
            "config/journal.json",
            json!({"identity":{"name":"Jordan Rivers","preferred":"Jordan","aliases":["JR"]}})
                .to_string(),
        );
        write(
            "entities/jordan/entity.json",
            json!({"id":"jordan","name":"Jordan Rivers","type":"Person","is_principal":true})
                .to_string(),
        );
        write(
            "facets/work/activities/20260101.jsonl",
            "{\"id\":\"activity-1\"}\n".into(),
        );
        // Detected names that fuzzy matching could reach from "your agent" or "unknown".
        write(
            "facets/work/entities/20260101.jsonl",
            [
                json!({"id":"agent-co","name":"Your Agent Co","type":"Organization"}),
                json!({"id":"unknown-band","name":"Unknown","type":"Organization"}),
                json!({"id":"priya","name":"Priya","type":"Person"}),
            ]
            .map(|row| row.to_string() + "\n")
            .concat(),
        );
        let prepared = PreparedTalent::new(
            "work".into(),
            Map::from_iter([
                ("facet".into(), json!("work")),
                (
                    "destination_id".into(),
                    json!(
                        solstone_core_facets::observe_facet_write_identity(root.path(), "work")
                            .unwrap()
                    ),
                ),
                ("day".into(), json!("20260101")),
                ("activity".into(), json!({"id":"activity-1"})),
            ]),
        );
        let output = json!({
            "body":"You and your agent fixed the retry path.",
            "topics":[],
            "confidence":0.9,
            "relations":[
                {"from":"You","to":"Priya","kind":"works-with","note":""},
                {"from":"Your  Agent","to":"you","kind":"works-with","note":""},
                {"from":"JR","to":"your agent","kind":"works-with","note":""},
                {"from":"unknown","to":"Priya","kind":"works-with","note":""}
            ]
        })
        .to_string();
        let plan = commit(
            parse(&output, &prepared, &PrePostState::None).unwrap(),
            &prepared,
            &PrePostState::None,
        )
        .unwrap();
        crate::writers::apply(
            plan,
            &ExecutionContext {
                journal: root.path().into(),
            },
        )
        .unwrap();
        let record = solstone_core_facets::get_activity_record(
            root.path(),
            "work",
            "20260101",
            "activity-1",
        )
        .unwrap()
        .unwrap();
        let relations = record["relations"].as_array().unwrap();
        assert_eq!(relations[0]["from_entity_id"], "jordan");
        assert_eq!(relations[0]["to_entity_id"], "priya");
        assert_eq!(relations[1]["from"], "your agent");
        assert!(relations[1]["from_entity_id"].is_null());
        assert_eq!(relations[1]["to_entity_id"], "jordan");
        assert_eq!(relations[2]["from_entity_id"], "jordan");
        assert_eq!(relations[2]["to"], "your agent");
        assert!(relations[2]["to_entity_id"].is_null());
        assert_eq!(relations[3]["from"], "unknown");
        assert!(relations[3]["from_entity_id"].is_null());
    }

    #[test]
    fn a_story_with_a_body_and_no_topics_is_kept_and_an_empty_body_is_not() {
        let prepared = PreparedTalent::new("work".into(), Map::new());
        let story = |body: &str| {
            json!({"body":body,"topics":[],"confidence":0.9,"relations":[]}).to_string()
        };
        let ParsedOutput::Json(kept) = parse(
            &story("You read your inbox."),
            &prepared,
            &PrePostState::None,
        )
        .unwrap() else {
            panic!("story output is JSON");
        };
        assert_eq!(kept["topics"], json!([]));
        assert!(parse(&story("  "), &prepared, &PrePostState::None).is_err());
    }

    #[test]
    fn story_parse_accepts_exactly_four_fields_and_rejects_extra_keys() {
        let prepared = PreparedTalent::new("work".into(), Map::new());
        let valid = json!({
            "body": "Valid work narrative.",
            "topics": ["code"],
            "confidence": 0.8,
            "relations": []
        })
        .to_string();
        assert!(parse(&valid, &prepared, &PrePostState::None).is_ok());

        for extra_key in [
            "commitments",
            "closures",
            "decisions",
            "partial_input",
            "unknown",
        ] {
            let mut val = json!({
                "body": "Valid narrative.",
                "topics": [],
                "confidence": 0.8,
                "relations": []
            });
            val.as_object_mut()
                .unwrap()
                .insert(extra_key.into(), json!([]));
            let err = parse(&val.to_string(), &prepared, &PrePostState::None);
            assert!(
                err.is_err(),
                "expected rejection for extra key: {extra_key}"
            );
        }
    }

    #[test]
    fn a_repeated_account_is_dropped_only_where_the_story_was_asked_for_it() {
        let output = json!({
            "correction": "Mina ran the slides.",
            "who_did_what": [{"who": "Mina", "did": "ran the slides"}],
            "body": "You watched Mina run the slides.",
            "topics": [],
            "confidence": 0.8,
            "relations": []
        })
        .to_string();
        let not_asked = PreparedTalent::new("work".into(), Map::new());
        assert!(parse(&output, &not_asked, &PrePostState::None).is_err());

        let mut schema = Map::new();
        repeat_account_first(&mut schema);
        let asked = PreparedTalent::new(
            "work".into(),
            Map::from_iter([("json_schema".to_owned(), Value::Object(schema))]),
        );
        let ParsedOutput::Json(kept) = parse(&output, &asked, &PrePostState::None).unwrap() else {
            panic!("story output is JSON");
        };
        assert!(kept.get(REPEATED_ACCOUNT).is_none());
        assert!(kept.get(ACCOUNT_ROLES).is_none());
        assert_eq!(kept["body"], "You watched Mina run the slides.");
    }

    #[test]
    fn criterion_22_story_stage_uses_plain_resolution_for_written_id() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let activity_path = root.path().join("facets/work/activities/20260101.jsonl");
        let entity_path = root.path().join("facets/work/entities/20260101.jsonl");
        fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        fs::create_dir_all(entity_path.parent().unwrap()).unwrap();
        fs::write(&activity_path, "{\"id\":\"activity-1\"}\n").unwrap();
        // The written id is the only matching evidence: this must resolve through
        // the story stage's plain resolver, not its name-evidence sibling.
        fs::write(
            &entity_path,
            "{\"id\":\"owner-id\",\"name\":\"Different\",\"type\":\"person\"}\n",
        )
        .unwrap();
        let prepared = PreparedTalent::new(
            "conversation".into(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("facet".into(), json!("work")),
                (
                    "destination_id".into(),
                    json!(
                        solstone_core_facets::observe_facet_write_identity(root.path(), "work")
                            .unwrap()
                    ),
                ),
                ("day".into(), json!("20260101")),
                ("activity".into(), json!({"id":"activity-1"})),
            ]),
        );
        let value = r#"{
          "body":"A completed conversation.", "topics":["work"], "confidence":0.9,
          "relations":[{"from":"owner-id","to":"Different","kind":"works-with","note":""}]
        }"#;
        let plan = commit(
            parse(value, &prepared, &PrePostState::None).unwrap(),
            &prepared,
            &PrePostState::None,
        )
        .unwrap();
        crate::writers::apply(
            plan,
            &ExecutionContext {
                journal: root.path().into(),
            },
        )
        .unwrap();
        let record = solstone_core_facets::get_activity_record(
            root.path(),
            "work",
            "20260101",
            "activity-1",
        )
        .unwrap()
        .unwrap();
        assert_eq!(record["relations"][0]["from_entity_id"], "owner-id");
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn criterion_7_story_validation_precedes_on_disk_mutation() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let activity_path = root.path().join("facets/work/activities/20260101.jsonl");
        let entity_path = root.path().join("facets/work/entities/20260101.jsonl");
        fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        fs::create_dir_all(entity_path.parent().unwrap()).unwrap();
        fs::write(
            &activity_path,
            "{\"id\":\"activity-1\",\"story\":{\"old\":true},\"relations\":[\"old\"]}\n",
        )
        .unwrap();
        fs::write(
            &entity_path,
            "{\"id\":\"owner-id\",\"name\":\"Different owner\",\"aka\":[\"Owner\"],\"type\":\"person\"}\n{\"id\":\"counterparty-id\",\"name\":\"Different counterparty\",\"emails\":[\"counterparty@example.com\"],\"type\":\"person\"}\n",
        )
        .unwrap();
        let prepared = PreparedTalent::new(
            "conversation".into(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("facet".into(), json!("work")),
                (
                    "destination_id".into(),
                    json!(
                        solstone_core_facets::observe_facet_write_identity(root.path(), "work")
                            .unwrap()
                    ),
                ),
                ("day".into(), json!("20260101")),
                ("activity".into(), json!({"id":"activity-1"})),
            ]),
        );
        let valid = r#"{
          "body":"A completed conversation.", "topics":["Work"], "confidence":0.9,
          "relations":[{"from":"Owner","to":"counterparty@example.com","kind":"works-with","note":"colleagues"}]
        }"#;
        let plan = commit(
            parse(valid, &prepared, &PrePostState::None).unwrap(),
            &prepared,
            &PrePostState::None,
        )
        .unwrap();
        assert_eq!(
            crate::writers::apply(
                plan,
                &ExecutionContext {
                    journal: root.path().into()
                }
            )
            .unwrap(),
            CommitDisposition::CommittedNoOutput
        );
        let written = solstone_core_facets::get_activity_record(
            root.path(),
            "work",
            "20260101",
            "activity-1",
        )
        .unwrap()
        .unwrap();
        assert!(written.contains_key("story"));
        assert!(written.contains_key("relations"));
        assert!(!written.contains_key("commitments"));
        assert!(!written.contains_key("closures"));
        assert!(!written.contains_key("decisions"));
        assert_eq!(written["story"]["talent"], "conversation");
        assert_eq!(written["relations"][0]["from_entity_id"], "owner-id");
        assert_eq!(written["relations"][0]["to_entity_id"], "counterparty-id");
        assert_eq!(written["edits"].as_array().unwrap().len(), 1);
        assert_eq!(written["edits"][0]["actor"], "story");
        assert!(!root.path().join("output.md").exists());

        let unchanged = fs::read(&activity_path).unwrap();
        let client = solstone_core_generate::OneShotClient::at_path(
            crate::test_support::one_shot_stub(root.path(), "not json"),
        );
        let mut sink = Vec::new();
        let outcome = generate_and_write(
            &mut prepared.clone(),
            &ExecutionContext {
                journal: root.path().into(),
            },
            &client,
            &mut sink,
            Some((&STORY, PrePostState::None)),
            &solstone_core_generate::Cancellation::never(),
        );
        let crate::RuntimeOutcome::Finished {
            disposition: CommitDisposition::RejectedNoMutation,
            degraded: Some(degraded),
            ..
        } = outcome
        else {
            panic!("a rejected story finishes degraded without mutation");
        };
        assert_eq!(degraded["reason"], "story_rejected");
        assert_eq!(degraded["detail"], "story output is not JSON");
        assert_eq!(fs::read(&activity_path).unwrap(), unchanged);
        assert!(!root.path().join("output.md").exists());
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn a_story_from_a_clipped_request_says_its_input_was_partial() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let activity_path = root.path().join("facets/work/activities/20260101.jsonl");
        fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        fs::write(&activity_path, "{\"id\":\"activity-1\"}\n").unwrap();
        let prepared = PreparedTalent::new(
            "work".into(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("facet".into(), json!("work")),
                (
                    "destination_id".into(),
                    json!(
                        solstone_core_facets::observe_facet_write_identity(root.path(), "work")
                            .unwrap()
                    ),
                ),
                ("day".into(), json!("20260101")),
                ("activity".into(), json!({"id":"activity-1"})),
            ]),
        );
        // Partial input comes from the response input_budget when clipped is true,
        // not from a request field and not from a partial_input field in the model body.
        let output = json!({
            "body":"You worked through a long terminal session.",
            "topics":["work"],
            "confidence":0.7,
            "relations":[]
        })
        .to_string();
        let context = ExecutionContext {
            journal: root.path().into(),
        };
        let run = |input_budget: Value| {
            let client = solstone_core_generate::OneShotClient::at_path(
                crate::test_support::one_shot_stub_with_input_budget(
                    root.path(),
                    &output,
                    input_budget,
                ),
            );
            let outcome = generate_and_write(
                &mut prepared.clone(),
                &context,
                &client,
                &mut Vec::new(),
                Some((&STORY, PrePostState::None)),
                &solstone_core_generate::Cancellation::never(),
            );
            assert!(matches!(
                outcome,
                crate::RuntimeOutcome::Finished {
                    disposition: CommitDisposition::CommittedNoOutput,
                    ..
                }
            ));
            solstone_core_facets::get_activity_record(root.path(), "work", "20260101", "activity-1")
                .unwrap()
                .unwrap()
        };

        let clipped = run(
            json!({"clipped":true,"dropped_chars":90_000,"dropped_entries":3,"budget_tokens":1_000}),
        );
        assert_eq!(
            clipped["story"]["partial_input"],
            json!({"dropped_entries":3,"dropped_chars":90_000})
        );

        let whole = run(Value::Null);
        assert_eq!(whole["story"]["talent"], "work");
        assert!(whole["story"].get("partial_input").is_none());
    }

    #[cfg(all(test, feature = "full-tests"))]
    // Executes a POSIX /bin/sh one-shot fixture, not a Windows executable.
    #[cfg(unix)]
    #[test]
    fn a_story_request_budget_with_a_null_response_budget_does_not_set_partial_input() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let activity_path = root.path().join("facets/work/activities/20260101.jsonl");
        fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        fs::write(&activity_path, "{\"id\":\"activity-1\"}\n").unwrap();
        let mut prepared = PreparedTalent::new(
            "work".into(),
            Map::from_iter([
                ("max_output_tokens".into(), json!(1024)),
                ("facet".into(), json!("work")),
                (
                    "destination_id".into(),
                    json!(
                        solstone_core_facets::observe_facet_write_identity(root.path(), "work")
                            .unwrap()
                    ),
                ),
                ("day".into(), json!("20260101")),
                ("activity".into(), json!({"id":"activity-1"})),
                (
                    crate::INPUT_BUDGET_KEY.into(),
                    json!({"clipped": true, "dropped_entries": 3, "dropped_chars": 90_000}),
                ),
            ]),
        );
        let output = json!({
            "body": "You worked through a long terminal session.",
            "topics": ["work"],
            "confidence": 0.7,
            "relations": []
        })
        .to_string();
        let context = ExecutionContext {
            journal: root.path().into(),
        };
        let client = solstone_core_generate::OneShotClient::at_path(
            crate::test_support::one_shot_stub_with_input_budget(root.path(), &output, Value::Null),
        );
        let outcome = generate_and_write(
            &mut prepared,
            &context,
            &client,
            &mut Vec::new(),
            Some((&STORY, PrePostState::None)),
            &solstone_core_generate::Cancellation::never(),
        );
        assert!(matches!(
            outcome,
            crate::RuntimeOutcome::Finished {
                disposition: CommitDisposition::CommittedNoOutput,
                ..
            }
        ));
        let record = solstone_core_facets::get_activity_record(
            root.path(),
            "work",
            "20260101",
            "activity-1",
        )
        .unwrap()
        .unwrap();
        assert_eq!(record["story"]["talent"], "work");
        assert!(record["story"].get("partial_input").is_none());
    }

    fn spoken(stream: &str, rows: &[(Value, &str)], voice_named: &[i64]) -> EntrySource {
        let records = rows
            .iter()
            .enumerate()
            .map(|(index, (speaker, text))| {
                let mut record = json!({"start": format!("00:00:0{index}"), "sentence_id": index as i64 + 1, "text": text});
                if !speaker.is_null() {
                    record["speaker"] = speaker.clone();
                }
                record.as_object().unwrap().clone()
            })
            .collect::<Vec<_>>();
        let chunks = records
            .iter()
            .map(|record| {
                let label = match record.get("speaker") {
                    Some(Value::Number(n)) => format!(" Speaker {n}:"),
                    Some(Value::String(name)) => format!(" {name}:"),
                    _ => String::new(),
                };
                (
                    format!(
                        "[{}]{label} {}",
                        record["start"].as_str().unwrap(),
                        record["text"].as_str().unwrap()
                    ),
                    record.clone(),
                )
            })
            .collect();
        EntrySource {
            conversation_medium: None,
            path: std::path::PathBuf::from("capture_audio.jsonl"),
            sha256: "fixture".to_owned(),
            rendered_range: 0..0,
            chunk_offsets: Vec::new(),
            stream: Some(stream.to_owned()),
            file: "audio.jsonl".to_owned(),
            records,
            unparsed_lines: 0,
            chunks,
            voice_named: voice_named.iter().copied().collect(),
        }
    }

    #[test]
    fn spoken_lines_frame_only_what_the_voice_gate_named() {
        let source = spoken(
            "phone",
            &[
                (json!("You"), "I'll send the contract."),
                (json!("Mina Okafor"), "I filed the permit."),
                (json!(3), "Push it to May."),
                (Value::Null, "Agreed."),
            ],
            &[1, 2],
        );
        let lines = spoken_lines(&source, false, true).unwrap();
        let framing = lines
            .iter()
            .map(|(framing, _)| framing.clone())
            .collect::<Vec<_>>();
        assert_eq!(
            framing,
            [
                Framing::Owner,
                Framing::Named("Mina Okafor".into()),
                Framing::Numbered("3".into()),
                Framing::Unknown,
            ]
        );
    }

    #[test]
    fn a_line_that_stores_no_sentence_id_is_framed_by_its_ordinal() {
        let numbered = spoken(
            "phone",
            &[(json!(2), "Hello."), (json!("You"), "I paid it.")],
            &[2],
        );
        let mut unnumbered = numbered.clone();
        for (record, chunk) in unnumbered
            .records
            .iter_mut()
            .zip(unnumbered.chunks.iter_mut())
        {
            record.remove("sentence_id");
            chunk.1 = record.clone();
        }
        let framed = spoken_lines(&numbered, false, true);
        assert!(framed.is_some());
        assert_eq!(spoken_lines(&unnumbered, false, true), framed);
    }

    #[test]
    fn a_name_the_file_carries_is_not_voice_evidence() {
        // The same rows, but no sentence was named by the voice gate.
        let stored = spoken(
            "phone",
            &[(json!("You"), "I paid it."), (json!(2), "Thanks.")],
            &[],
        );
        assert!(spoken_lines(&stored, false, true).is_none());
        let named = spoken("phone", &[(json!("Priya"), "It shipped.")], &[]);
        assert!(spoken_lines(&named, true, true).is_none());
    }

    #[test]
    fn imported_recordings_and_unrendered_lines_keep_the_model_body() {
        let imported = spoken("import.plaud", &[(json!("You"), "I paid it.")], &[1]);
        assert!(spoken_lines(&imported, true, true).is_none());
        let mut changed = spoken(
            "phone",
            &[(json!(1), "It shipped."), (json!(2), "Not yet.")],
            &[],
        );
        changed.chunks[1].0.push_str(" *(happy)*");
        assert!(spoken_lines(&changed, false, true).is_none());
    }

    #[test]
    fn a_possible_speaker_change_or_shifted_sentence_id_keeps_the_model_body() {
        let mut flagged = spoken(
            "phone",
            &[(json!("You"), "Can you send it"), (json!(2), "Yes.")],
            &[1],
        );
        flagged.records[0].insert("turn_boundary_suspect".into(), Value::Bool(true));
        flagged.chunks[0].1 = flagged.records[0].clone();
        assert!(spoken_lines(&flagged, false, true).is_none());
        let mut shifted = spoken(
            "phone",
            &[(json!(2), "Hello."), (json!("You"), "I paid it.")],
            &[2],
        );
        shifted.records[1].insert("sentence_id".into(), json!(7));
        shifted.chunks[1].1 = shifted.records[1].clone();
        shifted.voice_named = [7].into();
        assert!(spoken_lines(&shifted, false, true).is_none());
    }

    #[test]
    fn a_run_nobody_is_named_for_is_introduced_once_and_its_line_stops_after_two() {
        let someone = |quotes: &[&str]| Copy::SomeoneSaid {
            quotes: quotes.iter().map(|quote| (*quote).to_owned()).collect(),
        };
        let owner = |quote: &str| Copy::OwnerSpeech {
            quote: quote.to_owned(),
        };
        let unplaced = |quotes: &[&'static str]| {
            quotes
                .iter()
                .map(|quote| (Framing::Unknown, *quote))
                .collect::<Vec<_>>()
        };
        let root = tempfile::tempdir().unwrap();
        solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None).unwrap();
        let destination =
            solstone_core_facets::observe_facet_write_identity(root.path(), "work").unwrap();
        let four = ["Is it done?", "Not yet.", "Try Monday.", "Fine."];
        // What was said, all of it as the story has it, and as the line has it.
        let cases = [
            (
                "alone",
                unplaced(&four[..1]),
                vec![someone(&four[..1])],
                vec![someone(&four[..1])],
            ),
            (
                "run",
                unplaced(&four),
                vec![someone(&four)],
                vec![someone(&four[..2])],
            ),
            (
                "answered",
                [
                    vec![(Framing::Owner, "Hello.")],
                    unplaced(&four[..3]),
                    vec![(Framing::Owner, "Bye.")],
                    unplaced(&four[3..]),
                ]
                .concat(),
                vec![
                    owner("Hello."),
                    someone(&four[..3]),
                    owner("Bye."),
                    someone(&four[3..]),
                ],
                vec![owner("Hello."), someone(&four[..2])],
            ),
        ];
        let render = |copies: &[Copy], locale: &str| {
            copies
                .iter()
                .map(|copy| copy.render(locale))
                .collect::<Vec<_>>()
                .join(" ")
        };
        for (id, quotes, all, line) in cases {
            let _ = solstone_core_facets::append_activity_record(
                root.path(),
                "work",
                "20260101",
                json!({"id": id, "activity": "meeting", "segments": ["190000_300"]})
                    .as_object()
                    .unwrap()
                    .clone(),
            )
            .unwrap();
            let document = quoting_document(quotes).unwrap();
            let story = json!({"body": &*document, "_body_display": document.talent_receipt(),
                "topics": [], "confidence": 0.8, "relations": []});
            apply_story(
                root.path(),
                "conversation",
                "work",
                &destination,
                "20260101",
                id,
                &story,
            )
            .unwrap();
            let stored =
                solstone_core_facets::get_activity_record(root.path(), "work", "20260101", id)
                    .unwrap()
                    .unwrap();
            let path = solstone_core_format::talent_display::activity_path(
                root.path(),
                "work",
                "20260101",
            );
            let receipts = solstone_core_format::talent_display::read(root.path(), &path).unwrap();
            for tag in ["en-US", "en-XA"] {
                let locale = solstone_core_window_catalog::packaged_locale(Some(tag));
                let mut shown = stored.clone();
                solstone_core_format::talent_display::project_story(&mut shown, &receipts, locale);
                assert_eq!(shown["story"]["body"], render(&all, locale), "{id} {tag}");
                assert_eq!(shown["description"], shown["title"], "{id} {tag}");
                let title = shown["title"].as_str().unwrap();
                if id == "answered" {
                    // A line the owner opens drops them, as every line does.
                    assert!(title.ends_with(&render(&line[1..], locale)), "{title}");
                } else {
                    assert_eq!(title, render(&line, locale), "{id} {tag}");
                }
            }
        }
    }

    #[test]
    fn introducing_a_run_once_lets_no_longer_source_in() {
        let quote = "x".repeat(MAX_QUOTE_CHARS.min(200));
        let introduced = Copy::UnknownSpeech {
            quote: quote.clone(),
        }
        .render("en-US");
        // As many as fit with each introduced on its own, then one more.
        let fit = (MAX_STORY_BODY_CHARS + 1) / (introduced.chars().count() + 1);
        let quotes = |count| vec![(Framing::Unknown, quote.as_str()); count];
        assert!(quoting_document(quotes(fit)).is_some());
        assert!(quoting_document(quotes(fit + 1)).is_none());
    }

    #[test]
    fn several_files_quote_speakers_without_their_numbers() {
        let source = spoken(
            "phone",
            &[(json!("You"), "I booked it."), (json!(1), "Thanks.")],
            &[1],
        );
        let framing = spoken_lines(&source, false, false)
            .unwrap()
            .into_iter()
            .map(|(framing, _)| framing)
            .collect::<Vec<_>>();
        assert_eq!(framing, [Framing::Owner, Framing::Unknown]);
    }

    #[test]
    fn a_recording_header_record_is_not_a_statement() {
        let mut source = spoken(
            "phone",
            &[(json!("You"), "I paid it."), (json!(2), "Thanks.")],
            &[1],
        );
        source
            .records
            .insert(0, json!({"raw": "audio.flac"}).as_object().unwrap().clone());
        let framing = spoken_lines(&source, false, true)
            .unwrap()
            .into_iter()
            .map(|(framing, _)| framing)
            .collect::<Vec<_>>();
        assert_eq!(framing, [Framing::Owner, Framing::Numbered("2".into())]);
    }

    #[test]
    fn one_numbered_utterance_keeps_its_measured_framing() {
        let one = spoken("phone", &[(json!(1), "It shipped.")], &[]);
        assert_eq!(
            spoken_lines(&one, true, true).unwrap(),
            [(Framing::Unknown, "It shipped.")]
        );
    }

    #[test]
    fn story_non_person_relation_respects_allow_polite_on_owner_and_day_detections_do_not_poison_guards()
     {
        // Spoken meeting with owner named "渡辺さん" (`is_principal: true`) and a
        // `works-at` target `"渡辺"` (a company sharing the owner's bare base).
        // `apply_story_cancellable` must neither overwrite `to` with `"unknown"` nor
        // link `to_entity_id` to `"watanabe_owner"`, while a corroborated `from: "渡辺"`
        // on `knows` still resolves to `watanabe_owner` even with raw day detection
        // `{"id":"du_bian_san","name":"渡辺さん"}` present.
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None).unwrap();
        solstone_core_entity::save_entity_identity(
            root,
            "watanabe_owner",
            &json!({"id":"watanabe_owner","name":"渡辺さん","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
        let seg = root.join("chronicle/20260101/watch/100000_60");
        fs::create_dir_all(seg.join("talents")).unwrap();
        fs::write(
            seg.join("audio.jsonl"),
            format!(
                "{}\n",
                json!({"start":"00:00:01","speaker":1,"sentence_id":1,"text":"We talked about Watanabe Corp."})
            ),
        )
        .unwrap();
        fs::write(
            seg.join("talents/speaker_labels.json"),
            json!({"labels":[{"sentence_id":1,"speaker":"watanabe_owner","method":"user_confirmed"}]})
                .to_string(),
        )
        .unwrap();
        let activity_path = root.join("facets/work/activities/20260101.jsonl");
        fs::create_dir_all(activity_path.parent().unwrap()).unwrap();
        fs::write(
            &activity_path,
            format!(
                "{}\n",
                json!({"id":"act-1","activity":"meeting","segments":["100000_60"]})
            ),
        )
        .unwrap();
        let entity_path = root.join("facets/work/entities/20260101.jsonl");
        fs::create_dir_all(entity_path.parent().unwrap()).unwrap();
        fs::write(
            &entity_path,
            format!(
                "{}\n{}\n",
                json!({"id":"du_bian_san","name":"渡辺さん","type":"Person"}),
                json!({"id":"sato","name":"佐藤","type":"Person"})
            ),
        )
        .unwrap();
        let prepared = PreparedTalent::new(
            "conversation".into(),
            Map::from_iter([
                ("max_output_tokens".to_owned(), json!(1024)),
                ("facet".into(), json!("work")),
                (
                    "destination_id".into(),
                    json!(
                        solstone_core_facets::observe_facet_write_identity(root, "work").unwrap()
                    ),
                ),
                ("day".into(), json!("20260101")),
                ("activity".into(), json!({"id":"act-1"})),
            ]),
        );
        let value = json!({
            "body": "Discussed employment at Watanabe.",
            "topics": ["work"],
            "confidence": 0.9,
            "relations": [
                {
                    "from": "佐藤",
                    "to": "渡辺",
                    "kind": "works-at",
                    "note": "company",
                    "quote": "Sato works at Watanabe."
                },
                {
                    "from": "佐藤",
                    "to": "渡辺",
                    "kind": "works-at",
                    "note": "company spoken by owner",
                    "quote": "We talked about Watanabe Corp."
                },
                {
                    "from": "渡辺",
                    "to": "佐藤",
                    "kind": "knows",
                    "note": "colleague",
                    "quote": "We talked about Watanabe Corp."
                }
            ]
        });
        let ctx = ExecutionContext {
            journal: root.to_path_buf(),
        };
        let plan = commit(
            parse(&value.to_string(), &prepared, &PrePostState::None).unwrap(),
            &prepared,
            &PrePostState::None,
        )
        .unwrap();
        crate::writers::apply(plan, &ctx).unwrap();
        let saved = solstone_core_facets::get_activity_record(root, "work", "20260101", "act-1")
            .unwrap()
            .unwrap();
        let rels = saved["relations"].as_array().unwrap();
        assert_eq!(rels[0]["to"], json!("渡辺"));
        assert_eq!(rels[0]["to_entity_id"], Value::Null);
        assert!(rels[0].get("owner_evidence").is_none());
        assert_eq!(rels[1]["to"], json!("渡辺"));
        assert_eq!(rels[1]["to_entity_id"], Value::Null);
        assert!(rels[1].get("owner_evidence").is_none());
        assert_eq!(rels[2]["from_entity_id"], json!("watanabe_owner"));
        assert_eq!(rels[2]["to_entity_id"], json!("sato"));
        assert_eq!(rels[2]["owner_evidence"], json!("voice"));
    }
}
