// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use solstone_core_talent_config::{TalentConfig, discover_in, is_truthy, merge, validate_in};

use crate::{ExecutionContext, PreparedTalent, transcript};

pub(crate) const SPARSE_INPUT_NOTE: &str =
    "**Input Note:** Limited recordings for this day. Scale analysis to available input.\n\n";

#[derive(Clone, Debug)]
pub struct RuntimePaths {
    pub talent_root: PathBuf,
    pub apps_root: PathBuf,
    pub templates_dir: PathBuf,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrepareMode {
    Execute,
    Preview,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrepareFailure {
    Refusal(String),
    NoBrainConfigured,
}

impl std::fmt::Display for PrepareFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refusal(message) => formatter.write_str(message),
            Self::NoBrainConfigured => {
                formatter.write_str("No model is chosen yet. Choose one in Thinking.")
            }
        }
    }
}

pub fn prepare(
    request: Map<String, Value>,
    paths: &RuntimePaths,
    context: &ExecutionContext,
    mode: PrepareMode,
) -> Result<PreparedTalent, PrepareFailure> {
    prepare_in(None, request, paths, context, mode)
}

/// The last thing said about a social source, to every model and talent. A
/// Bluesky record can be anyone's; a Facebook export holds only the owner's own,
/// and a LinkedIn one also holds what others wrote about them.
fn social_rule(stream: &str) -> Option<&'static str> {
    use solstone_core_format::content::segment_items::{
        linkedin_chat_stream, messenger_stream, social_stream,
    };
    if solstone_core_format::content::segment_items::telegram_stream(stream) {
        return Some(TELEGRAM_RULE);
    }
    if solstone_core_format::content::segment_items::instagram_chat_stream(stream) {
        return Some(INSTAGRAM_CHAT_RULE);
    }
    if stream == "import.instagram" {
        return Some(
            "These are the owner's Instagram posts, comments, stories, reels and likes. Attribute only the owner's own words to them. A like alone says nothing about agreement or participation. Never infer someone's identity from a picture.",
        );
    }
    if messenger_stream(stream) {
        return Some(MESSENGER_RULE);
    }
    if solstone_core_format::content::segment_items::whatsapp_stream(stream) {
        return Some(WHATSAPP_RULE);
    }
    if linkedin_chat_stream(stream) {
        return Some(LINKEDIN_CHAT_RULE);
    }
    if stream == "import.facebook" {
        return Some(FACEBOOK_RULE);
    }
    if stream == "import.linkedin" {
        return Some(LINKEDIN_RULE);
    }
    social_stream(stream).then_some("This source records an account publishing or reacting. Name the account that acted. Attribute an article to its publisher and its explicitly credited writers. A like or repost records that action alone. A cited account, a mention, or a facet description supplies no evidence of participation, authorship, reading, endorsement, or a meeting.")
}

macro_rules! chat_closing {
    ($service:literal) => {
        concat!("This source is one ", $service, " chat between the owner and other people, as written messages: nobody is speaking, and it is not a meeting or a call. Each line starts with the name of whoever wrote it, and the lines marked You are the owner's. Keep every message with the person who wrote it: what another person did, plans or feels is theirs, never the owner's. Start with the owner's act for the owner's own messages and with the writer's name for everyone else's: \"Told Sam that...\", \"Asked Sam whether...\", \"Sam wrote that...\". A message that asks or offers is not an agreement: say it was agreed only when a reply says so. Someone who is only mentioned took no part.")
    };
}

macro_rules! picture_chat {
    ($service:literal) => {
        concat!(
            chat_closing!($service),
            " A line that says only \"sent with an image\" or \"sent with images\" is a picture or several with no words. An entry headed [Picture Noor Haddad sent in this chat] says what that picture shows: tell it as something its sender sent, \"Noor Haddad sent a picture of a red kite over a beach\", or \"Sent Noor Haddad a picture of...\" when the owner sent it. Call the people in a picture people, never by a name, and never say that the owner or the sender is in it."
        )
    };
}

const MESSENGER_RULE: &str = picture_chat!("Facebook Messenger");
const INSTAGRAM_CHAT_RULE: &str = picture_chat!("Instagram");
const TELEGRAM_RULE: &str = picture_chat!("Telegram");
const WHATSAPP_RULE: &str = picture_chat!("WhatsApp");

const LINKEDIN_CHAT_RULE: &str = chat_closing!("LinkedIn");

/// One line of an imported chat.
struct ChatLine {
    mine: bool,
    /// It has words, and is not only a picture.
    worded: bool,
}

/// An imported chat segment's header, and its lines.
fn chat_lines(journal: &Path, composed: &Map<String, Value>) -> Option<(Value, Vec<ChatLine>)> {
    let part = |key: &str| composed.get(key).and_then(Value::as_str);
    let (day, stream, segment) = (part("day")?, part("stream")?, part("segment")?);
    if !solstone_core_format::content::segment_items::chat_stream(stream) {
        return None;
    }
    let file = journal
        .join("chronicle")
        .join(day)
        .join(stream)
        .join(segment)
        .join("conversation_transcript.jsonl");
    let text = fs::read_to_string(file).unwrap_or_default();
    let mut rows = text
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    // The segment is five minutes of the chat, so who wrote in it does not say
    // who a question was put to. The header counts everyone in the chat.
    let header = rows.next().unwrap_or_default();
    let lines = rows.map(|row| ChatLine {
        mine: row["is_owner"] == true,
        worded: row["wordless"] != true,
    });
    Some((header, lines.collect()))
}

// WhatsApp lists only people who wrote during the exported interval.
// Even one other visible writer does not establish a sole recipient.
fn writers_only(composed: &Map<String, Value>) -> bool {
    composed
        .get("stream")
        .and_then(Value::as_str)
        .is_some_and(solstone_core_format::content::segment_items::whatsapp_stream)
}

/// The one person the owner wrote to, when only the owner wrote in the segment.
/// A closed account is counted in the chat but has no name here.
fn chat_written_to(journal: &Path, composed: &Map<String, Value>) -> Option<String> {
    if writers_only(composed) {
        return None;
    }
    let (header, lines) = chat_lines(journal, composed)?;
    if lines.iter().any(|line| !line.mine) || !lines.iter().any(|line| line.worded) {
        return None;
    }
    if header["others"].as_u64() != Some(1) {
        return None;
    }
    let [Value::String(name)] = header["people"].as_array()?.as_slice() else {
        return None;
    };
    // Quotes and backticks would end the examples the name is put in.
    let name: String = name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '`' | '"'))
        .take(80)
        .collect();
    Some(name.trim().to_owned()).filter(|name| !name.is_empty())
}

/// Who an imported chat segment's lines are between. A small model credits the
/// owner with a friend's question unless it is told exactly this, and one rule
/// for every chat trades that mistake for others in groups.
fn chat_rule(journal: &Path, composed: &Map<String, Value>) -> String {
    let Some((header, lines)) = chat_lines(journal, composed) else {
        return String::new();
    };
    let one_other = header["others"].as_u64() == Some(1);
    // A picture answers nothing that anyone could tell.
    let worded: Vec<bool> = lines
        .iter()
        .filter(|line| line.worded)
        .map(|line| line.mine)
        .collect();
    let replied = worded.windows(2).any(|pair| pair == [false, true]);
    let rule = if lines.iter().all(|line| line.mine) {
        let Some(name) = chat_written_to(journal, composed) else {
            return String::new();
        };
        return format!(
            "- Only the owner wrote in this segment, and wrote to {name}. Whoever is congratulated, asked, praised or offered something here is {name}, so name {name} there (`\"Told {name} that...\"`). Never write `the owner` in a summary.\n"
        );
    } else if !lines.iter().any(|line| line.mine) {
        "The owner wrote nothing in this segment. Say what the others wrote and name them (`\"Received Noor Haddad's request to bring chairs.\"`). Never write that the owner asked, sent, answered or agreed to anything."
    } else if one_other && (writers_only(composed) || !replied) {
        // Leave the addressee open if the export omits membership or
        // there was nothing to answer.
        return String::new();
    } else if one_other {
        "This chat is between the owner and one other person, so every question or request in that person's lines was put to the owner: say the owner answered it (`\"Answered Noor Haddad's question about parking.\"`). The owner did only what the lines marked `You` say. Never write that the owner asked, requested or inquired about what only the other person asked."
    } else {
        "Several people are in this chat. Name who asked whom (`\"Sam Ortiz asked Alex Kim to bring chairs.\"`), and keep each answer with whoever gave it. The owner did only what the lines marked `You` say."
    };
    format!("- {rule}\n")
}

const FACEBOOK_RULE: &str = "This source is the owner's own Facebook export. Each entry is something the owner wrote or did, as written words: nobody is speaking. The name that opens a line such as \"Ada Example commented on Sam's post.\" is the owner's own name, so leave it out and start with the owner's act: \"Posted that...\", \"Asked...\", \"Commented on Sam's post that...\", \"Became Facebook friends with Sam\". Use no pronoun for the owner: \"my sister\" becomes \"a sister\". Never write that the owner received, read, reviewed or viewed an entry. A comment comes without the post it answers, so say only what the comment says. The other people named are only mentioned: that is no evidence of a conversation, a meeting or taking part. A place is where the post says it was. An entry headed [Picture on the owner's Facebook post] says what a picture shows, and its first line gives the time of the post it belongs to: tell what it shows as part of that post, \"Posted a picture of a red kite over a beach\", and call the people in it people, never by a name and never as the owner. An entry headed [Picture added to Facebook, not posted] is told the same way, but as added: \"Added a picture of a red kite over a beach to Facebook\". Name an album only when that entry's first line does. Its time is when it was added, never when it was taken, so never say the owner was there or did what it shows that day. Otherwise never mention a photo unless the text does. A reaction is only a reaction.";

const LINKEDIN_RULE: &str = "This source is the owner's own LinkedIn export, as written words: nobody is speaking. Each entry opens by saying what it is. Start with the owner's act and use no pronoun for the owner: \"Posted that...\", \"Commented that...\", \"Recommended Sam as...\". A recommendation about the owner is the words of the person it names and never the owner's: \"Sam wrote in a recommendation that...\". A comment, reaction, vote or repost comes without the post it answers, so say only what the entry says and never guess what the post said. A repost with no words is \"Reposted something on LinkedIn.\" A LinkedIn profile entry is what the profile listed, not something that happened that day: \"LinkedIn profile listed...\", with each job or degree given only the dates beside it. The other people and companies named are only mentioned: that is no evidence of a conversation, a meeting or taking part. Never write that the owner read, reviewed or viewed an entry. Never mention a picture unless the text does. A reaction is only a reaction.";

pub(crate) fn prepare_in(
    display_locale: Option<&str>,
    request: Map<String, Value>,
    paths: &RuntimePaths,
    context: &ExecutionContext,
    mode: PrepareMode,
) -> Result<PreparedTalent, PrepareFailure> {
    let locale = display_locale.unwrap_or(solstone_core_cli_copy::ENGLISH);
    // Only a prompt preview localizes the assembled source document. Execution uses
    // its language for diagnostics, never for transcript or floor text sent to a model.
    let display_locale = display_locale.filter(|_| mode == PrepareMode::Preview);
    let name = request
        .get("name")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            PrepareFailure::Refusal(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.talent.prepare.talent.request.missing.name",
                &[],
            ))
        })?
        .to_owned();
    // Keep the ordinary Sense scheduling and retry identity. This talent
    // consumes typed evidence and never enters the shared transcript loader.
    let transaction = crate::transactions::input(&context.journal, &name, &request)
        .map_err(PrepareFailure::Refusal)?;
    let config = resolve_talent_config_in(
        locale,
        if transaction.is_some() {
            "transactions"
        } else {
            &name
        },
        paths,
        context,
    )?;
    reject_request_fields_in(locale, &config, &request, &name)?;
    let focused_facet = request.get("facet").and_then(Value::as_str);
    let mut composed = solstone_core_talent_cli::compose_talent_in(
        locale,
        &config,
        &context.journal,
        &paths.templates_dir,
        focused_facet,
    )
    .map_err(PrepareFailure::Refusal)?;
    // Only native source admission below may supply this runtime-owned body.
    composed.remove(crate::story::SOURCE_BODY_KEY);
    let talent_schema = composed.get("json_schema").cloned();
    let request_has_schema = request.get("json_schema").is_some_and(|v| !v.is_null());
    let request_has_max_tokens = request
        .get("max_output_tokens")
        .is_some_and(|v| !v.is_null());
    for (key, value) in request {
        if !value.is_null()
            && !matches!(
                key.as_str(),
                "unavailable_selection"
                    | "_memory_sources"
                    | crate::story::SOURCE_BODY_KEY
                    | crate::story::INPUT_WHOLE_KEY
                    | crate::product_names::VIEW_KEY
            )
        {
            composed.insert(key, value);
        }
    }
    if mode == PrepareMode::Execute && composed.get("activity").is_some() {
        let facet = composed
            .get("facet")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                PrepareFailure::Refusal("activity destination facet is missing".to_owned())
            })?;
        let request_id = composed.get("destination_id");
        let record_id = composed
            .get("activity")
            .and_then(|value| value.get("destination_id"));
        if request_id.is_some() && record_id.is_some() && request_id != record_id {
            return Err(PrepareFailure::Refusal(
                "activity destination identities disagree".to_owned(),
            ));
        }
        let binding = request_id.or(record_id);
        let destination_id = if let Some(binding) = binding {
            let expected = binding
                .as_str()
                .filter(|id| !id.is_empty())
                .ok_or_else(|| {
                    PrepareFailure::Refusal("activity destination identity is invalid".to_owned())
                })?;
            let _guard =
                solstone_core_facets::hold_activity_enrichment(&context.journal, facet, expected)
                    .map_err(|error| PrepareFailure::Refusal(error.to_string()))?;
            expected.to_owned()
        } else {
            let id = solstone_core_facets::admit_activity_destination(&context.journal, facet)
                .map_err(|error| PrepareFailure::Refusal(error.to_string()))?;
            let _guard =
                solstone_core_facets::hold_activity_enrichment(&context.journal, facet, &id)
                    .map_err(|error| PrepareFailure::Refusal(error.to_string()))?;
            id
        };
        composed.insert("destination_id".to_owned(), Value::String(destination_id));
    }
    mobile_local_timeout_in(locale, &composed, &name)?;
    let (provider, model) = configured_brain(&context.journal);
    composed.insert("provider".to_owned(), Value::String(provider));
    composed.insert("model".to_owned(), Value::String(model));
    if mode == PrepareMode::Execute
        && composed.get("provider").and_then(Value::as_str) == Some("none")
    {
        return Err(PrepareFailure::NoBrainConfigured);
    }
    if composed.get("disabled").is_some_and(is_truthy) {
        composed.insert(
            "skip_reason".to_owned(),
            Value::String("disabled".to_owned()),
        );
        return Ok(PreparedTalent::new(name, composed));
    }
    if let Some(input) = &transaction {
        composed.remove("sources");
        composed.insert("transcript".into(), Value::String(input.context()));
    }
    let sources = composed.get("sources").and_then(Value::as_object).cloned();
    let mut entry_sources = Vec::new();
    let mut loaded_input_kinds = None;
    let mut topic_input_kinds = None;
    let mut glow_channels = std::collections::BTreeSet::new();
    let mut speaker_count = None;
    let mut passage_digest = None;
    let mut entry_layout = solstone_core_transcripts::TranscriptLayout::default();
    if composed
        .get("day")
        .and_then(Value::as_str)
        .is_some_and(|day| !day.is_empty())
        && sources
            .as_ref()
            .is_some_and(transcript::sources_are_enabled)
    {
        let loaded = transcript::load_transcript_in(display_locale, &context.journal, &composed)
            .map_err(PrepareFailure::Refusal)?;
        if loaded.memory_incomplete {
            return Err(PrepareFailure::Refusal(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.talent.prepare.memory.incomplete",
                &[],
            )));
        }
        composed.insert(
            "_memory_sources".to_owned(),
            serde_json::to_value(&loaded.memory_sources).unwrap_or(Value::Array(Vec::new())),
        );
        let mut transcript = loaded.text;
        let counts = loaded.counts;
        entry_sources = loaded.sources;
        loaded_input_kinds = loaded.input_kinds;
        if name == "sense" {
            topic_input_kinds = loaded_input_kinds.clone();
            glow_channels = loaded.glow_channels;
        }
        entry_layout = loaded.layout;
        if mode == PrepareMode::Preview
            && entry_layout.entries.iter().any(|offset| {
                transcript
                    .get(*offset..)
                    .and_then(|entry| entry.lines().next())
                    .is_some_and(|heading| {
                        matches!(
                            heading,
                            "### Written Messages" | "### Imported Conversation"
                        )
                    })
            })
        {
            use sha2::Digest;
            passage_digest = Some(sha2::Sha256::digest(transcript.as_bytes()).into());
        }
        let mut screen_cuts = loaded.screen_cuts;
        composed.insert("transcript".to_owned(), Value::String(transcript.clone()));
        composed.insert("source_counts".to_owned(), Value::from(counts));

        let mut source_entries = sources
            .as_ref()
            .expect("enabled sources are present")
            .iter()
            .collect::<Vec<_>>();
        source_entries.sort_by_key(|(source, _)| *source);
        for (source, value) in source_entries {
            if solstone_core_talent_config::source_is_required(value)
                && source_count(&counts, source) == 0
            {
                composed.insert(
                    "skip_reason".to_owned(),
                    Value::String(format!("missing_required_{source}")),
                );
                return Ok(PreparedTalent::new(name, composed));
            }
        }
        if solstone_core_transcripts::is_no_input(&transcript, &counts) {
            composed.insert(
                "skip_reason".to_owned(),
                Value::String("no_input".to_owned()),
            );
            return Ok(PreparedTalent::new(name, composed));
        }
        // Speech ranges refer to the loaded transcript, before the sparse note.
        if name == "conversation" {
            speaker_count = crate::story_input::speaker_count(&transcript, &entry_sources);
            if let Some(heard) = composed
                .get("activity")
                .and_then(Value::as_object)
                .and_then(|activity| {
                    let day = composed.get("day").and_then(Value::as_str)?;
                    let stream = activity.get("stream").and_then(Value::as_str);
                    let segments = activity
                        .get("segments")?
                        .as_array()?
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>();
                    crate::story_input::broadcast_count(&context.journal, day, stream, &segments)
                })
            {
                speaker_count = Some(match speaker_count {
                    Some(count) => format!("{count}\n\n{heard}"),
                    None => heard,
                });
            }
        }
        if counts.total() < 3 {
            transcript.insert_str(0, SPARSE_INPUT_NOTE);
            for cut in &mut screen_cuts {
                cut.byte_offset = cut.byte_offset.saturating_add(SPARSE_INPUT_NOTE.len());
                cut.observation_byte_offset = cut
                    .observation_byte_offset
                    .saturating_add(SPARSE_INPUT_NOTE.len());
            }
            composed.insert("transcript".to_owned(), Value::String(transcript));
        }
        if name == "screen" && !screen_cuts.is_empty() {
            composed.insert(
                "_screen_batch_cuts".to_owned(),
                Value::Array(
                    screen_cuts
                        .into_iter()
                        .map(|cut| {
                            serde_json::json!({
                                "byte_offset": cut.byte_offset,
                                "observation_byte_offset": cut.observation_byte_offset,
                                "reset_carry": cut.reset_carry,
                            })
                        })
                        .collect(),
                ),
            );
        }
    }
    let mut from_folder = false;
    let mut static_folder_sense = false;
    let import_facet = (name == "sense")
        .then(|| crate::import_facet::chosen(&entry_sources, &context.journal, &composed))
        .flatten();
    if composed
        .get("day")
        .and_then(Value::as_str)
        .is_some_and(|day| !day.is_empty())
    {
        let configured_stream = composed
            .get("stream")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty());
        let environment_stream = std::env::var("SOL_STREAM").ok();
        let stream_name =
            configured_stream.or(environment_stream.as_deref().filter(|s| !s.is_empty()));
        let binding = stream_name.and_then(|name| {
            if name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-')
                && !name.contains("..")
                && name != "."
            {
                let stream_path = context.journal.join("streams").join(format!("{name}.json"));
                fs::read(stream_path)
                    .ok()
                    .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                    .and_then(|v| match v {
                        Value::Object(map) => Some(map),
                        _ => None,
                    })
            } else {
                None
            }
        });
        let mut prompt_context = crate::prompt_context::build(
            &context.journal,
            &composed,
            binding.as_ref(),
            loaded_input_kinds.as_ref(),
        );
        let focused_facet_owned = composed
            .get("facet")
            .and_then(Value::as_str)
            .or(import_facet.as_deref())
            .map(str::to_owned);
        let focused_facet = focused_facet_owned.as_deref();
        let default_sense = name == "sense"
            && !request_has_schema
            && talent_overrides(&context.journal)
                .as_ref()
                .is_none_or(|overrides| !overrides.contains_key("sense"));
        let use_glow_sense = default_sense
            && composed.get("segment").is_some_and(is_truthy)
            && !composed.get("span").is_some_and(is_truthy)
            && topic_input_kinds.as_ref().is_some_and(|kinds| {
                kinds.len() == 1
                    && kinds.contains(&solstone_core_format::content::AdmittedCategory::Glows)
            });
        if use_glow_sense {
            // Naming an absent channel in an instruction can elicit an
            // invented quotation. Ask only about the evidence actually loaded.
            let voice = glow_channels.contains("owner spoke");
            let typed = glow_channels.contains("owner typed");
            let tapped = glow_channels.contains("owner tapped from watch");
            let camera = glow_channels.contains("front") || glow_channels.contains("rear");
            let mut instructions = Vec::new();
            if voice {
                instructions.push("Begin with what the owner said. Preserve names, purpose, numbers and corrections from owner spoke lines. Keep a short statement in full.");
            }
            if typed {
                instructions.push("Preserve the final owner typed message verbatim as writing. A plan or reminder is still pending. Never invent an action or recipient.");
            }
            if tapped {
                instructions.push("Treat owner tapped from watch lines as quick structured notes the owner tapped on their watch, not spoken words. Preserve every tapped note's meaning, names, places, projects and category without inventing detail. Treat tapped feelings as the owner's own stated note, and keep tapped reminders or plans (such as remember to or come back to) pending rather than completed.");
                if voice {
                    instructions.push("When both speech and tapped notes appear, weave them together in time order without quoting tapped notes as speech.");
                }
            }
            if camera {
                if !voice && !typed && !tapped {
                    instructions.push("This recording consists entirely of camera observations. Use visible items for topics.");
                }
                if glow_channels.contains("front") {
                    instructions.push(
                        "Give the front camera its own sentence about visible objects and changes.",
                    );
                }
                if glow_channels.contains("rear") {
                    instructions.push(
                        "Give the rear camera its own sentence about visible objects and changes.",
                    );
                }
                instructions.push("Include each view in activity_summary by name. These views may occur together. Mention any brief change and return. Never infer travel, possession, purpose, identity, appearance or emotion from a picture.");
            }
            prompt_context.insert("glow_summary".into(), instructions.join("\n\n"));
            prompt_context.insert("glow_quotes".into(),if voice {
                "For quotes, use only verbatim passages of 3 to 30 words from owner speech, with speaker You. Otherwise use an empty array."
            } else {"Leave quotes empty."}.into());
        }
        let use_static_sense = default_sense
            && composed
                .get("source_counts")
                .and_then(|c| c.get("percepts"))
                .and_then(Value::as_u64)
                == Some(0)
            && topic_input_kinds.as_ref().is_some_and(|kinds| {
                !kinds.is_empty()
                    && !kinds
                        .contains(&solstone_core_format::content::AdmittedCategory::Transcripts)
                    && !kinds.contains(&solstone_core_format::content::AdmittedCategory::Glows)
                    && !kinds.contains(&solstone_core_format::content::AdmittedCategory::ScreenText)
            })
            && paths.templates_dir.join("sense_static.md").is_file()
            && paths.talent_root.join("sense_static.schema.json").is_file();

        if use_static_sense {
            let static_schema = solstone_core_talent_cli::compose_talent_schema_in(
                locale,
                &name,
                &paths.talent_root,
                "sense_static.schema.json",
                &context.journal,
            )
            .map_err(PrepareFailure::Refusal)?;
            composed.insert("json_schema".to_owned(), static_schema);
            composed.insert("_sense_static".to_owned(), Value::Bool(true));
            if !request_has_max_tokens {
                composed.insert("max_output_tokens".to_owned(), Value::from(2048_u64));
            }
        }
        let source = binding
            .as_ref()
            .and_then(|binding| binding.get("source"))
            .and_then(Value::as_str);
        from_folder = source.is_some_and(solstone_core_format::folder::is_folder_source_name);
        static_folder_sense = from_folder && use_static_sense;
        let folder_rules = crate::folder_files::rules(
            &context.journal,
            &composed,
            source,
            topic_input_kinds.as_ref(),
        );
        if use_static_sense {
            let rule = chat_rule(&context.journal, &composed) + &folder_rules;
            prompt_context.insert("chat_rule".into(), rule);
        } else if !folder_rules.is_empty() {
            prompt_context.insert(
                "imported_recording_rule".into(),
                folder_rules.trim_end().to_owned(),
            );
        }
        let instruction = if use_static_sense || use_glow_sense {
            let template = if use_glow_sense {
                "sense_glow.md"
            } else {
                "sense_static.md"
            };
            let body = fs::read_to_string(paths.templates_dir.join(template))
                .map_err(|e| PrepareFailure::Refusal(e.to_string()))?;
            solstone_core_talent_cli::compose_prompt_body_with_facets_in(
                locale,
                &body,
                &context.journal,
                &paths.templates_dir,
                focused_facet,
                &prompt_context,
            )
            .map_err(PrepareFailure::Refusal)?
        } else {
            solstone_core_talent_cli::compose_talent_instruction_in(
                locale,
                &config,
                &context.journal,
                &paths.templates_dir,
                focused_facet,
                &prompt_context,
            )
            .map_err(PrepareFailure::Refusal)?
        };
        // Conversation reads who spoke as a counted fact, not an inference:
        // the owner is usually a minor speaker in their own conversations.
        let instruction = match speaker_count {
            Some(count) => format!("{count}\n\n{instruction}"),
            None => instruction,
        };
        let instruction = match composed
            .get("activity")
            .and_then(Value::as_object)
            .and_then(crate::prompt_context::correction_last)
        {
            Some(correction) => format!("{instruction}\n\n{correction}"),
            None => instruction,
        };
        let story_talent = composed
            .get("hook")
            .and_then(|hook| hook.get("post"))
            .and_then(Value::as_str)
            == Some("story");
        let short_account_stands = composed
            .get("activity")
            .and_then(Value::as_object)
            .and_then(crate::prompt_context::owner_account)
            .is_some_and(|account| account.len() <= crate::story::REPEATED_ACCOUNT_MAX_BYTES);
        let instruction = match composed
            .get_mut("json_schema")
            .and_then(Value::as_object_mut)
            .filter(|_| story_talent && short_account_stands)
        {
            Some(schema) => {
                crate::story::repeat_account_first(schema);
                format!(
                    "{instruction}\n\nStart your JSON with the field `{}`: copy those words exactly. Then `{}`: each person those words name, and what they say that person did. Then the body: its first sentence says what those words say happened.",
                    crate::story::REPEATED_ACCOUNT,
                    crate::story::ACCOUNT_ROLES
                )
            }
            None => instruction,
        };
        let mut instruction = instruction;
        if story_talent
            && matches!(name.as_str(), "work" | "conversation")
            && let Some(payees) = crate::transactions::activity_context(&context.journal, &composed)
        {
            instruction.push_str("\n\n");
            instruction.push_str(&payees);
        }
        if let Some(rule) = composed
            .get("stream")
            .and_then(Value::as_str)
            .and_then(social_rule)
        {
            instruction.push_str("\n\n");
            instruction.push_str(rule);
        }
        // Said again last: the facets above list people the owner knows, and a
        // small model puts one of them in place of the person written to.
        if let Some(name) = chat_written_to(&context.journal, &composed) {
            instruction.push_str(&format!(
                " Every line here was written by the owner to {name}. {name} is the only other person in this chat: name nobody else as the one the owner wrote to, and never write that the owner received a message."
            ));
        }
        composed.insert("user_instruction".to_owned(), Value::String(instruction));
    }
    if let Some(output) = composed.get("output").and_then(Value::as_str)
        && let Some(day) = composed.get("day").and_then(Value::as_str)
    {
        let output_path = composed
            .get("output_path")
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let environment_stream = std::env::var("SOL_STREAM").ok();
                solstone_core_talent_config::get_output_path(
                    &context.journal.join("chronicle").join(day),
                    &name,
                    composed.get("segment").and_then(Value::as_str),
                    Some(output),
                    composed.get("facet").and_then(Value::as_str),
                    composed
                        .get("stream")
                        .and_then(Value::as_str)
                        .filter(|stream| !stream.is_empty())
                        .or(environment_stream
                            .as_deref()
                            .filter(|stream| !stream.is_empty())),
                )
            });
        composed.insert(
            "output_path".to_owned(),
            Value::String(output_path.display().to_string()),
        );
    }
    validate_config_in(locale, &composed).map_err(PrepareFailure::Refusal)?;
    // A request that replaces the output schema the model reads asks for a
    // body the talent's own source-word body was never measured against.
    let story_document = (mode == PrepareMode::Execute
        && composed.get("json_schema") == talent_schema.as_ref())
    .then(|| crate::story::source_document(&name, &composed, &entry_sources))
    .flatten();
    if let Some(body) = &story_document {
        composed.insert(
            crate::story::SOURCE_BODY_KEY.to_owned(),
            Value::String(body.to_string()),
        );
    }
    if let Some(facet) = &import_facet {
        crate::import_facet::narrow_schema(&mut composed, facet);
    }
    let participation_floor = if composed
        .get("sources")
        .and_then(Value::as_object)
        .and_then(|sources| sources.get("sample_to_floor"))
        .and_then(Value::as_bool)
        == Some(true)
        && composed.get("messages").is_none()
    {
        Some(
            crate::participation_floor::apply_in(
                display_locale,
                &mut composed,
                &entry_sources,
                &entry_layout,
                &context.journal,
            )
            .map_err(PrepareFailure::Refusal)?,
        )
    } else {
        None
    };
    crate::product_names::prepare(&context.journal, &name, &mut composed, &entry_sources);
    let mut prepared = PreparedTalent::new(name, composed);
    prepared.transaction = transaction;
    prepared.story_document = story_document;
    prepared.participation_floor = participation_floor;
    prepared.topic_input_kinds = topic_input_kinds;
    prepared.log_generate_input = logs_talent_requests(&context.journal);
    // Work's message notes read the raw request, before any floor packet.
    if prepared.name == "work" {
        prepared.entry_sources = std::mem::take(&mut entry_sources);
        prepared.story_messages =
            crate::story_messages::Candidate::prepare(&prepared.entry_sources, &prepared.config);
    }
    if matches!(prepared.name.as_str(), "work" | "conversation") {
        prepared.story_input =
            crate::story_input::prepare_in(display_locale, &context.journal, &prepared.config)
                .map_err(PrepareFailure::Refusal)?;
        // Over the floor, the fitted packet is the input on every backend, so
        // a story never depends on the window that happens to serve it.
        if let Some(candidate) = &prepared.story_input
            && crate::story_input::over_floor(&prepared.config)
        {
            prepared.config.insert(
                "transcript".to_owned(),
                Value::String(candidate.compact_transcript.clone()),
            );
            match &candidate.product_spelling_view {
                Some(view) => {
                    prepared
                        .config
                        .insert(crate::product_names::VIEW_KEY.to_owned(), view.clone());
                }
                None => {
                    prepared.config.remove(crate::product_names::VIEW_KEY);
                }
            }
            prepared.story_input_fitted = true;
        }
    }
    if prepared.name == "work" && !prepared.story_input_fitted {
        crate::terminal_reading::prepare_for_work(&mut prepared);
    }
    let (document_files, documents) = if matches!(prepared.name.as_str(), "documents" | "sense") {
        crate::documents::files(
            prepared
                .config
                .get("transcript")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            from_folder,
            &entry_layout,
        )
    } else {
        (Vec::new(), 0)
    };
    if static_folder_sense
        && (2..=5).contains(&documents)
        && let Some(Value::String(instruction)) = prepared.config.get_mut("user_instruction")
    {
        instruction.push_str(&format!(
            "\n\nThese are {documents} separate documents. In activity_summary start with Saved and list all {documents} titles in order in one sentence. Use the subject when a title is uninformative. Keep the list short by leaving out details."
        ));
    }
    if matches!(prepared.name.as_str(), "sense" | "screen") {
        prepared.entry_sources = entry_sources;
        let report = crate::terminal_reading::prepare(&mut prepared, context);
        prepared.terminal_reading = report;
        if prepared.terminal_reading.is_none()
            && prepared.floor_reading.is_none()
            && prepared.floor_reading_event.is_none()
        {
            let outcome =
                crate::browser_reading::prepare(&prepared.name, &prepared.config, &context.journal);
            prepared.floor_reading = outcome.reading;
            prepared.floor_reading_event = outcome.event;
            if prepared.floor_reading.is_some()
                && let Some(kinds) = &mut prepared.topic_input_kinds
            {
                kinds.insert(solstone_core_format::content::AdmittedCategory::ScreenText);
            }
        }
    }
    if prepared.terminal_reading.is_none()
        && prepared.floor_reading.is_none()
        && prepared.floor_reading_event.is_none()
    {
        let outcome = crate::documents::prepare(&prepared.name, &prepared.config, &document_files);
        prepared.floor_reading = outcome.reading;
        prepared.floor_reading_event = outcome.event;
    }
    prepared.passage_layout = passage_digest.map(|digest| (digest, entry_layout));
    Ok(prepared)
}

/// Resolve owner overrides and definition-level refusals without composing a
/// prompt or reading facet/segment source context.
pub(crate) fn resolve_talent_config_in(
    locale: &str,
    name: &str,
    paths: &RuntimePaths,
    context: &ExecutionContext,
) -> Result<TalentConfig, PrepareFailure> {
    let configs = merged_talent_configs(locale, paths, context)?;
    select_talent_config(locale, configs, name)
}

/// Activity preview admits talents through the same whole-corpus validation
/// gate production activity dispatch uses, without changing execute semantics.
pub(crate) fn resolve_validated_talent_config_in(
    locale: &str,
    name: &str,
    paths: &RuntimePaths,
    context: &ExecutionContext,
) -> Result<TalentConfig, PrepareFailure> {
    let mut configs = merged_talent_configs(locale, paths, context)?;
    validate_in(locale, &mut configs).map_err(PrepareFailure::Refusal)?;
    select_talent_config(locale, configs, name)
}

fn merged_talent_configs(
    locale: &str,
    paths: &RuntimePaths,
    context: &ExecutionContext,
) -> Result<Vec<TalentConfig>, PrepareFailure> {
    let mut configs = discover_in(locale, &paths.talent_root, &paths.apps_root)
        .map_err(PrepareFailure::Refusal)?;
    let overrides = talent_overrides(&context.journal);
    merge(&mut configs, overrides.as_ref());
    Ok(configs)
}

fn select_talent_config(
    locale: &str,
    configs: Vec<TalentConfig>,
    name: &str,
) -> Result<TalentConfig, PrepareFailure> {
    let config = configs
        .into_iter()
        .find(|config| config.key == name)
        .ok_or_else(|| {
            PrepareFailure::Refusal(solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.talent.prepare.talent.name.not.found",
                [("name", &(name))],
            ))
        })?;
    reject_definition_fields_in(locale, &config, name)?;
    Ok(config)
}

fn source_count(counts: &solstone_core_transcripts::SourceCounts, source: &str) -> usize {
    match source {
        "transcripts" => counts.transcripts,
        "percepts" => counts.percepts,
        "talents" => counts.talents,
        _ => 0,
    }
}

/// The provider and the model a run's records name. On a local endpoint
/// generation sends the endpoint's served model, never the configured active
/// model, so the records name the served one — and confidential endpoints
/// record provider `"confidential"` rather than `"local"` so runs views don't
/// label confidential processing as local thinking.
fn configured_brain(journal: &Path) -> (String, String) {
    let configured = read_journal_config(journal);
    let active = configured
        .as_ref()
        .and_then(|value| value.pointer("/providers/active"));
    let configured_provider = active
        .and_then(|value| value.get("provider"))
        .and_then(Value::as_str)
        .unwrap_or("none")
        .to_owned();
    let resolved = configured
        .as_ref()
        .and_then(Value::as_object)
        .filter(|_| configured_provider == "local")
        .and_then(
            |config| match solstone_core_local::resolve_local_endpoint(config) {
                solstone_core_local::LocalEndpointResolution::Byo(endpoint) => Some((
                    if endpoint.is_confidential {
                        "confidential".to_owned()
                    } else {
                        configured_provider.clone()
                    },
                    endpoint.served_model_id,
                )),
                solstone_core_local::LocalEndpointResolution::Bundled => None,
            },
        );
    if let Some((provider, model)) = resolved {
        return (provider, model);
    }
    let model = active
        .and_then(|value| value.get("model"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    (configured_provider, model)
}

pub(crate) fn mobile_local_timeout(
    composed: &Map<String, Value>,
    name: &str,
) -> Result<Option<std::time::Duration>, PrepareFailure> {
    mobile_local_timeout_in(solstone_core_cli_copy::ENGLISH, composed, name)
}

pub(crate) fn mobile_local_timeout_in(
    locale: &str,
    composed: &Map<String, Value>,
    name: &str,
) -> Result<Option<std::time::Duration>, PrepareFailure> {
    let Some(value) = composed.get("mobile_local_timeout_s") else {
        return Ok(None);
    };
    let duration = value
        .as_f64()
        .filter(|seconds| *seconds > 0.0)
        .and_then(|seconds| std::time::Duration::try_from_secs_f64(seconds).ok())
        .filter(|duration| !duration.is_zero())
        .ok_or_else(|| {
            PrepareFailure::Refusal(solstone_core_cli_copy::display_for(locale, "journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout", [("name", &(name))]))
        })?;
    Ok(Some(duration))
}

fn talent_overrides(journal: &Path) -> Option<Map<String, Value>> {
    read_journal_config(journal)
        .and_then(|configured| configured.get("talent_overrides").cloned())
        .and_then(|overrides| overrides.as_object().cloned())
}

/// Whether the owner asked for every talent's generate request in its run log.
/// Off unless `debug.log_talent_requests` is exactly `true`.
pub(crate) fn logs_talent_requests(journal: &Path) -> bool {
    read_journal_config(journal)
        .and_then(|configured| configured.pointer("/debug/log_talent_requests").cloned())
        == Some(Value::Bool(true))
}

fn read_journal_config(journal: &Path) -> Option<Value> {
    std::fs::read_to_string(journal.join("config/journal.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
}

#[cfg(test)]
fn reject_definition_fields(config: &TalentConfig, name: &str) -> Result<(), PrepareFailure> {
    reject_definition_fields_in(solstone_core_cli_copy::ENGLISH, config, name)
}

fn reject_definition_fields_in(
    locale: &str,
    config: &TalentConfig,
    name: &str,
) -> Result<(), PrepareFailure> {
    if config.metadata.contains_key("outbound_approval") {
        return Err(PrepareFailure::Refusal(
            solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter",
                [("name", &(name))],
            ),
        ));
    }
    for field in ["provider", "model"] {
        if config.metadata.contains_key(field) {
            return Err(PrepareFailure::Refusal(
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter",
                    [("name", &(name)), ("field", &(field))],
                ),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
fn reject_request_fields(
    config: &TalentConfig,
    request: &Map<String, Value>,
    name: &str,
) -> Result<(), PrepareFailure> {
    reject_request_fields_in(solstone_core_cli_copy::ENGLISH, config, request, name)
}

fn reject_request_fields_in(
    locale: &str,
    config: &TalentConfig,
    request: &Map<String, Value>,
    name: &str,
) -> Result<(), PrepareFailure> {
    for field in ["provider", "model"] {
        if request.get(field).is_some_and(|value| !value.is_null()) {
            return Err(PrepareFailure::Refusal(
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed",
                    [("field", &(field))],
                ),
            ));
        }
    }
    // A talent's budgets and sampling are its own; a request can neither raise nor
    // lower them.
    for field in [
        "max_output_tokens",
        "timeout_s",
        "mobile_local_timeout_s",
        "thinking_budget",
        "context_window",
        "temperature",
    ] {
        if request.get(field).is_some_and(|value| !value.is_null()) {
            return Err(PrepareFailure::Refusal(
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget",
                    [("field", &(field))],
                ),
            ));
        }
    }
    let equal_or_refuse = |field: &str, declared: Option<&Value>| -> Result<(), PrepareFailure> {
        let Some(requested) = request.get(field).filter(|value| !value.is_null()) else {
            return Ok(());
        };
        if declared != Some(requested) {
            return Err(PrepareFailure::Refusal(
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed",
                    [
                        ("declared", &(python_repr(declared))),
                        ("requested", &(python_repr(Some(requested)))),
                        ("field", &(field)),
                        ("name", &(name)),
                    ],
                ),
            ));
        }
        Ok(())
    };
    for field in ["cwd", "access_tier"] {
        if request.get(field).is_some_and(|value| !value.is_null()) {
            return Err(PrepareFailure::Refusal(
                solstone_core_cli_copy::display_for(
                    locale,
                    "journal.cli.talent.prepare.request.field.field.is.retired",
                    [("field", &(field))],
                ),
            ));
        }
    }
    equal_or_refuse("type", config.metadata.get("type"))
}

fn python_repr(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "None".to_owned(),
        Some(Value::String(value)) => format!("'{value}'"),
        Some(Value::Bool(true)) => "True".to_owned(),
        Some(Value::Bool(false)) => "False".to_owned(),
        Some(value) => value.to_string(),
    }
}

pub fn validate_config(config: &Map<String, Value>) -> Result<(), String> {
    validate_config_in(solstone_core_cli_copy::ENGLISH, config)
}

pub fn validate_config_in(locale: &str, config: &Map<String, Value>) -> Result<(), String> {
    let kind = config
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let prompt = config
        .get("prompt")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.is_empty());
    let instruction = config
        .get("user_instruction")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.is_empty());
    let day = config
        .get("day")
        .and_then(Value::as_str)
        .is_some_and(|value| !value.is_empty());
    if !kind.is_empty() && kind != "generate" {
        return Err(solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.talent.prepare.invalid.talent.type.kind",
            [("kind", &(kind))],
        ));
    }
    if !day && !instruction && !prompt {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt",
            &[],
        ));
    }
    if (config.get("segment").is_some_and(is_truthy) || config.get("span").is_some_and(is_truthy))
        && !day
    {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day",
            &[],
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;
    #[cfg(feature = "full-tests")]
    use solstone_core_format::agent_memory::SourceKey;

    use super::*;

    #[cfg(feature = "full-tests")]
    fn test_scratch_root() -> std::path::PathBuf {
        if cfg!(windows) {
            std::env::temp_dir()
        } else {
            std::path::PathBuf::from("/var/tmp")
        }
    }

    #[test]
    fn a_facebook_entry_is_the_owners_own_and_a_bluesky_one_names_its_account() {
        let bluesky = format!("import.bluesky.{}", "a".repeat(64));
        assert!(social_rule(&bluesky).unwrap().contains("Name the account"));
        let facebook = social_rule("import.facebook").unwrap();
        assert!(facebook.contains("the owner wrote or did"));
        assert!(!facebook.contains("Name the account"));
        let linkedin = social_rule("import.linkedin").unwrap();
        assert!(linkedin.contains("never the owner's"));
        assert!(!linkedin.contains("Name the account"));
        assert_eq!(social_rule("import.ics"), None);
        let chat = social_rule("import.facebook_messenger.0123456789ab").unwrap();
        assert!(chat.contains("nobody is speaking") && chat.contains("never the owner's"));
        assert_eq!(social_rule("import.facebook_messenger.sam"), None);
        let instagram = social_rule("import.instagram_messages.0123456789ab").unwrap();
        assert_eq!(instagram, chat.replace("Facebook Messenger", "Instagram"));
        assert!(instagram.contains("never say that the owner or the sender is in it"));
        let activity = social_rule("import.instagram").unwrap();
        assert!(activity.contains("only the owner's own words"));
        assert!(activity.contains("Never infer someone's identity"));
        let linkedin = social_rule("import.linkedin_messages.0123456789ab").unwrap();
        assert!(
            chat.starts_with(&linkedin.replace("LinkedIn", "Facebook Messenger")),
            "{chat}"
        );
        assert!(!linkedin.contains("picture"), "{linkedin}");
    }

    #[test]
    fn a_chat_segment_is_told_who_wrote_in_it() {
        let journal = tempfile::tempdir().unwrap();
        let rule = |stream: &str, segment: &str, others: usize, writers: &[&str]| {
            let dir = journal
                .path()
                .join("chronicle/20250803")
                .join(stream)
                .join(segment);
            fs::create_dir_all(&dir).unwrap();
            let mut rows = format!(
                "{}\n",
                json!({"title": "Sam", "people": ["Sam"], "others": others})
            );
            for name in writers {
                let row = json!({"speaker": name, "is_owner": *name == "You", "text": "hi"});
                rows.push_str(&format!("{row}\n"));
            }
            fs::write(dir.join("conversation_transcript.jsonl"), rows).unwrap();
            let composed = json!({"day": "20250803", "stream": stream, "segment": segment});
            chat_rule(journal.path(), composed.as_object().unwrap())
        };
        for stream in [
            "import.facebook_messenger.0123456789ab",
            "import.linkedin_messages.0123456789ab",
        ] {
            assert!(rule(stream, "100000_300", 1, &["Sam", "You"]).contains("one other person"));
            assert_eq!(rule(stream, "100200_300", 1, &["You", "Sam"]), "");
            // Five minutes of a group chat can hold only one friend.
            assert!(rule(stream, "100500_300", 2, &["Sam", "You"]).contains("who asked whom"));
            assert!(rule(stream, "101000_300", 1, &["Sam", "Sam"]).contains("wrote nothing"));
            assert!(rule(stream, "101500_300", 1, &["You"]).contains("wrote to Sam."));
            assert_eq!(rule(stream, "102000_300", 2, &["You"]), "");
        }
        let whatsapp = "import.whatsapp.0123456789ab";
        assert_eq!(rule(whatsapp, "100000_300", 1, &["Sam", "You"]), "");
        assert_eq!(rule(whatsapp, "101500_300", 1, &["You"]), "");
        assert_eq!(rule("import.chatgpt", "100000_300", 1, &["Sam", "You"]), "");
        // A picture says who is here, and answers nothing.
        let pictured = |segment: &str, lines: &[(&str, bool)]| {
            let dir = journal
                .path()
                .join("chronicle/20250803/import.facebook_messenger.0123456789ab")
                .join(segment);
            fs::create_dir_all(&dir).unwrap();
            let mut rows = format!("{}\n", json!({"people": ["Sam"], "others": 1}));
            for (name, worded) in lines {
                let mut row = json!({"speaker": name, "is_owner": *name == "You", "text": "hi"});
                if !worded {
                    row["wordless"] = json!(true);
                }
                rows.push_str(&format!("{row}\n"));
            }
            fs::write(dir.join("conversation_transcript.jsonl"), rows).unwrap();
            let composed = json!({"day": "20250803", "segment": segment,
                "stream": "import.facebook_messenger.0123456789ab"});
            chat_rule(journal.path(), composed.as_object().unwrap())
        };
        assert_eq!(
            pictured("130000_300", &[("Sam", true), ("You", false)]),
            "",
            "a picture is no answer"
        );
        assert!(pictured("130500_300", &[("Sam", false), ("You", true)]).is_empty());
        assert!(pictured("131000_300", &[("Sam", false)]).contains("wrote nothing"));
        assert!(pictured("131500_300", &[("You", true), ("You", false)]).contains("wrote to Sam."));
        assert_eq!(pictured("132000_300", &[("You", false)]), "");
        // The closing line names the other person only when just the owner wrote.
        let to = |stream: &str, segment: &str| {
            let composed = json!({"day": "20250803", "stream": stream, "segment": segment});
            chat_written_to(journal.path(), composed.as_object().unwrap())
        };
        let chat = "import.linkedin_messages.0123456789ab";
        assert_eq!(to(chat, "101500_300").as_deref(), Some("Sam"));
        for segment in ["100000_300", "101000_300", "102000_300", "110000_300"] {
            assert_eq!(to(chat, segment), None, "{segment}");
        }
        assert_eq!(to("import.chatgpt", "100000_300"), None);
        for (name, shown) in [
            ("Robert \"Bob\" Hale", Some("Robert Bob Hale")),
            ("`\"", None),
        ] {
            let dir = journal
                .path()
                .join("chronicle/20250803")
                .join(chat)
                .join("120000_300");
            fs::create_dir_all(&dir).unwrap();
            let header = json!({"people": [name], "others": 1});
            let rows = format!("{header}\n{}\n", json!({"is_owner": true, "text": "hi"}));
            fs::write(dir.join("conversation_transcript.jsonl"), rows).unwrap();
            assert_eq!(to(chat, "120000_300").as_deref(), shown);
        }
    }

    #[test]
    fn criterion_3_and_25_request_refusals_preserve_equal_echoes() {
        let config = TalentConfig {
            key: "demo".to_owned(),
            file: String::new(),
            body: String::new(),
            metadata: Map::from_iter([
                ("type".to_owned(), json!("generate")),
                ("max_output_tokens".to_owned(), json!(1024)),
            ]),
        };
        let echo = Map::from_iter([("type".to_owned(), json!("generate"))]);
        assert!(reject_request_fields(&config, &echo, "demo").is_ok());
        for field in ["provider", "model"] {
            assert_eq!(
                reject_request_fields(
                    &config,
                    &Map::from_iter([(field.to_owned(), json!("x"))]),
                    "demo"
                )
                .unwrap_err()
                .to_string(),
                format!(
                    "request overrides for '{field}' are not allowed; thinking provider and model are configured only in Thinking"
                )
            );
        }
        assert_eq!(
            reject_request_fields(
                &config,
                &Map::from_iter([("cwd".to_owned(), json!("other"))]),
                "demo"
            )
            .unwrap_err()
            .to_string(),
            "request field 'cwd' is retired"
        );
        assert_eq!(
            reject_request_fields(
                &config,
                &Map::from_iter([("type".to_owned(), json!("cogitate"))]),
                "demo"
            )
            .unwrap_err()
            .to_string(),
            "Request overrides 'type' for talent 'demo' are not allowed ('generate' != 'cogitate')"
        );
        assert_eq!(
            reject_request_fields(
                &config,
                &Map::from_iter([("access_tier".to_owned(), json!("full"))]),
                "demo"
            )
            .unwrap_err()
            .to_string(),
            "request field 'access_tier' is retired"
        );
        for (field, message) in [
            (
                "outbound_approval",
                "talent 'demo' declares 'outbound_approval' in frontmatter; this field is launch-config-only and may not come from a talent definition",
            ),
            (
                "provider",
                "talent 'demo' declares 'provider' in frontmatter; thinking provider and model are configured only in Thinking",
            ),
            (
                "model",
                "talent 'demo' declares 'model' in frontmatter; thinking provider and model are configured only in Thinking",
            ),
        ] {
            let definition = TalentConfig {
                key: "demo".to_owned(),
                file: String::new(),
                body: String::new(),
                metadata: Map::from_iter([(field.to_owned(), json!(true))]),
            };
            assert_eq!(
                reject_definition_fields(&definition, "demo")
                    .unwrap_err()
                    .to_string(),
                message
            );
        }
    }

    #[test]
    fn request_timeout_cannot_override_the_talent_budget() {
        let config = TalentConfig {
            key: "declared".to_owned(),
            file: String::new(),
            body: String::new(),
            metadata: Map::from_iter([
                ("timeout_s".to_owned(), json!(480)),
                ("mobile_local_timeout_s".to_owned(), json!(1200)),
            ]),
        };
        for field in ["timeout_s", "mobile_local_timeout_s"] {
            for timeout in [1, 480, 1200, 1800] {
                let request = Map::from_iter([(field.to_owned(), json!(timeout))]);
                assert!(reject_request_fields(&config, &request, "declared").is_err());
            }
        }
        assert!(reject_request_fields(&config, &Map::new(), "declared").is_ok());
        let mut configs = vec![config];
        merge(
            &mut configs,
            Some(
                json!({"talent.system.declared": {
                    "timeout_s": 1, "mobile_local_timeout_s": 1
                }})
                .as_object()
                .unwrap(),
            ),
        );
        assert_eq!(configs[0].metadata["timeout_s"], 480);
        assert_eq!(configs[0].metadata["mobile_local_timeout_s"], 1200);
    }

    #[test]
    fn mobile_timeout_preserves_the_base_request_on_every_preparation_lane() {
        for provider in ["local", "google", "openai", "anthropic"] {
            for original in [None, Some(json!(480.5))] {
                let mut config = json!({
                    "provider": provider,
                    "max_output_tokens": 512,
                    "prompt": "Read the supplied source.",
                    "mobile_local_timeout_s": 1200.5
                })
                .as_object()
                .unwrap()
                .clone();
                if let Some(original) = &original {
                    config.insert("timeout_s".into(), original.clone());
                }
                assert_eq!(
                    mobile_local_timeout(&config, "declared").unwrap(),
                    Some(std::time::Duration::from_secs_f64(1200.5))
                );
                let request =
                    crate::native_generate_request(&PreparedTalent::new("declared".into(), config))
                        .unwrap();
                assert_eq!(request.timeout_s, original.as_ref().and_then(Value::as_f64));
            }
        }
        assert_eq!(
            mobile_local_timeout(&Map::new(), "undeclared").unwrap(),
            None
        );
    }

    #[test]
    fn mobile_timeout_refuses_invalid_declarations() {
        for value in [
            Value::Null,
            json!("1200"),
            json!(true),
            json!([]),
            json!({}),
            json!(0),
            json!(-1),
            json!(1e30),
            json!(1e-30),
        ] {
            let config = Map::from_iter([("mobile_local_timeout_s".into(), value)]);
            assert!(mobile_local_timeout(&config, "invalid").is_err());
        }
    }

    #[test]
    fn criterion_4_validation_messages_are_verbatim() {
        assert_eq!(
            validate_config(&Map::from_iter([
                ("type".to_owned(), json!("cogitate")),
                ("max_output_tokens".to_owned(), json!(1024))
            ]))
            .unwrap_err(),
            "invalid talent type 'cogitate'"
        );
        assert_eq!(
            validate_config(&Map::new()).unwrap_err(),
            "Invalid config: must have 'type', 'day', or 'prompt'"
        );
        assert_eq!(
            validate_config(&Map::from_iter([
                ("type".to_owned(), json!("generate")),
                ("max_output_tokens".to_owned(), json!(1024)),
            ]))
            .unwrap_err(),
            "Invalid config: must have 'type', 'day', or 'prompt'"
        );
        assert_eq!(
            validate_config(&Map::from_iter([
                ("type".to_owned(), json!("generate")),
                ("max_output_tokens".to_owned(), json!(1024)),
                ("segment".to_owned(), json!("x")),
                ("prompt".to_owned(), json!("x"))
            ]))
            .unwrap_err(),
            "Invalid config: 'segment' or 'span' requires 'day'"
        );
    }

    #[test]
    fn run_records_name_the_model_generation_sends() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        let endpoint = r#""local":{"endpoint_url":"https://endpoint.invalid/v1","served_model_id":"served-model"}"#;
        for (config, expected_provider, expected_model) in [
            (
                r#"{"providers":{"active":{"provider":"local","model":"local/qwen3.5-4b"}}}"#
                    .to_owned(),
                "local",
                "local/qwen3.5-4b",
            ),
            (
                format!(
                    r#"{{"providers":{{"active":{{"provider":"local","model":"local/qwen3.5-4b"}},{endpoint}}}}}"#
                ),
                "local",
                "served-model",
            ),
            (
                format!(
                    r#"{{"providers":{{"active":{{"provider":"local","model":"local/qwen3.5-4b"}},{endpoint}}},"services":{{"confidential":{{}}}}}}"#
                ),
                "confidential",
                "served-model",
            ),
            (
                format!(
                    r#"{{"providers":{{"active":{{"provider":"google","model":"gemini-model"}},{endpoint}}}}}"#
                ),
                "google",
                "gemini-model",
            ),
        ] {
            fs::write(journal.path().join("config").join("journal.json"), &config).unwrap();
            let (provider, model) = configured_brain(journal.path());
            assert_eq!(provider, expected_provider, "{config}");
            assert_eq!(model, expected_model, "{config}");
        }
    }

    #[test]
    fn talent_request_logging_is_on_only_when_the_owner_sets_it_true() {
        let journal = tempfile::tempdir().unwrap();
        assert!(!logs_talent_requests(journal.path()));
        fs::create_dir_all(journal.path().join("config")).unwrap();
        for (config, expected) in [
            (r#"{}"#, false),
            (r#"{"debug":{"log_talent_requests":false}}"#, false),
            (r#"{"debug":{"log_talent_requests":"true"}}"#, false),
            (r#"{"debug":{"log_talent_requests":true}}"#, true),
        ] {
            fs::write(journal.path().join("config").join("journal.json"), config).unwrap();
            assert_eq!(logs_talent_requests(journal.path()), expected, "{config}");
        }
    }

    #[test]
    fn activity_preparation_preserves_record_identity_and_rejects_conflicting_bindings() {
        let root = tempfile::tempdir().unwrap();
        let paths = RuntimePaths {
            talent_root: root.path().join("talent"),
            apps_root: root.path().join("apps"),
            templates_dir: root.path().join("templates"),
        };
        let context = ExecutionContext {
            journal: root.path().join("journal"),
        };
        for path in [&paths.talent_root, &paths.apps_root, &paths.templates_dir] {
            fs::create_dir_all(path).unwrap();
        }
        fs::create_dir_all(context.journal.join("config")).unwrap();
        fs::write(
            context.journal.join("config").join("journal.json"),
            r#"{"providers":{"active":{"provider":"test","model":"test-model"}}}"#,
        )
        .unwrap();
        fs::write(
            paths.talent_root.join("probe.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024\n}\nbody",
        )
        .unwrap();
        solstone_core_facets::create_facet(&context.journal, "work", "Work", "", "", "", None)
            .unwrap();
        let id =
            solstone_core_facets::observe_facet_write_identity(&context.journal, "work").unwrap();
        let request = json!({"name":"probe","day":"20260101","facet":"work","activity":{"id":"a","destination_id":id,"segments":[]}}).as_object().unwrap().clone();
        let prepared = prepare(request.clone(), &paths, &context, PrepareMode::Execute).unwrap();
        assert_eq!(prepared.config["destination_id"], id);
        let mut conflicting = request.clone();
        conflicting.insert(
            "destination_id".to_owned(),
            json!("00000000-0000-4000-8000-000000000099"),
        );
        assert!(
            prepare(conflicting, &paths, &context, PrepareMode::Execute)
                .unwrap_err()
                .to_string()
                .contains("disagree")
        );
        // A journal keeps one enabled facet; the sibling lets "work" go.
        let _ = solstone_core_facets::create_facet(
            &context.journal,
            "personal",
            "Personal",
            "",
            "",
            "",
            None,
        );
        solstone_core_facets::delete_facet(
            &solstone_core_removals::Removal::begin(
                &context.journal,
                solstone_core_removals::Action::FacetDelete,
                solstone_core_removals::Surface::Cli,
            ),
            "work",
        )
        .unwrap();
        // These tests recreate "work" to prove the fences against a replaced facet;
        // the store never reuses a name, so the retired record is dropped as a hand edit would.
        let _ = std::fs::remove_file(
            std::path::Path::new(&context.journal)
                .join("facets")
                .join("retired.json"),
        );
        solstone_core_facets::create_facet(
            &context.journal,
            "work",
            "Replacement",
            "",
            "",
            "",
            None,
        )
        .unwrap();
        assert!(
            prepare(request, &paths, &context, PrepareMode::Execute)
                .unwrap_err()
                .to_string()
                .contains("replaced")
        );
    }

    #[test]
    fn preview_mode_skips_only_the_no_brain_check() {
        let root = tempfile::tempdir().unwrap();
        let talent_root = root.path().join("talent");
        std::fs::create_dir_all(&talent_root).unwrap();
        std::fs::create_dir_all(root.path().join("apps")).unwrap();
        std::fs::create_dir_all(root.path().join("templates")).unwrap();
        std::fs::write(
            talent_root.join("demo.md"),
            "{\n\"type\": \"generate\", \"max_output_tokens\": 1024\n}\nbody",
        )
        .unwrap();
        let journal = root.path().join("journal");
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(
            journal.join("config").join("journal.json"),
            r#"{"providers":{"active":{"provider":"none"}}}"#,
        )
        .unwrap();
        let paths = RuntimePaths {
            talent_root,
            apps_root: root.path().join("apps"),
            templates_dir: root.path().join("templates"),
        };
        let context = ExecutionContext { journal };
        let request = Map::from_iter([
            ("name".to_owned(), json!("demo")),
            ("prompt".to_owned(), json!("hello")),
        ]);
        assert!(matches!(
            prepare(request.clone(), &paths, &context, PrepareMode::Execute),
            Err(PrepareFailure::NoBrainConfigured)
        ));
        let prepared = prepare(request, &paths, &context, PrepareMode::Preview)
            .expect("preview mode must skip the no-brain check");
        assert_eq!(prepared.config["provider"], "none");
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn corrupt_memory_in_a_mixed_segment_refuses_preparation_without_output() {
        let root = tempfile::Builder::new()
            .prefix("solstone-memory-prepare-refusal-")
            .tempdir_in(test_scratch_root())
            .unwrap();
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        let journal = root.path().join("journal");
        let day = "20260102";
        for directory in [
            talent_root.clone(),
            apps_root.clone(),
            templates_dir.clone(),
            journal.join("config"),
        ] {
            fs::create_dir_all(directory).unwrap();
        }
        fs::write(
            journal.join("config").join("journal.json"),
            r#"{"providers":{"active":{"provider":"none"}}}"#,
        )
        .unwrap();
        fs::write(
            talent_root.join("probe.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"load\":{\"transcripts\":true},\"output\":\"json\"\n}\nAnalyze the input.",
        )
        .unwrap();

        let source = SourceKey::from_verified_id("corrupt-memory-source");
        let stream = format!("agent-memory-{}", source.component());
        let segment = journal
            .join("chronicle")
            .join(day)
            .join(&stream)
            .join("090000_60");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("note.txt"), b"not a validated original").unwrap();
        fs::write(segment.join("ready.json"), b"not json").unwrap();
        fs::write(
            segment.join("stream.json"),
            serde_json::json!({
                "stream": stream,
                "prev_day": null,
                "prev_segment": null,
                "seq": 1
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            segment.join("audio.jsonl"),
            r#"{"start":"00:00:00","text":"readable ordinary transcript"}"#,
        )
        .unwrap();

        let expected_output = journal
            .join("chronicle")
            .join(day)
            .join("talents")
            .join("probe.json");
        let result = prepare(
            json!({"name":"probe","day":day})
                .as_object()
                .unwrap()
                .clone(),
            &RuntimePaths {
                talent_root,
                apps_root,
                templates_dir,
            },
            &ExecutionContext {
                journal: journal.clone(),
            },
            PrepareMode::Preview,
        );
        assert!(matches!(result, Err(PrepareFailure::Refusal(_))));
        assert!(!expected_output.exists());
    }

    #[test]
    fn day_segment_request_renders_the_shipped_preamble_context() {
        let root = tempfile::tempdir().expect("root");
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        let journal = root.path().join("journal");
        for directory in [
            talent_root.clone(),
            apps_root.clone(),
            templates_dir.clone(),
            journal.join("config"),
        ] {
            fs::create_dir_all(directory).expect("fixture directory");
        }
        fs::write(
            journal.join("config").join("journal.json"),
            r#"{"identity":{"preferred":"Soleil"},"providers":{"active":{"provider":"none"}}}"#,
        )
        .expect("journal config");
        fs::write(
            templates_dir.join("segment_preamble.md"),
            "$preferred|$day|$day_YYYYMMDD|$segment_start|$segment_end|$content_description",
        )
        .expect("segment template");
        fs::write(
            talent_root.join("screen.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\"\n}\n$segment_preamble",
        )
        .expect("talent");
        let expected_output = journal
            .join("chronicle")
            .join("20260101")
            .join("import.obsidian")
            .join("090000_60")
            .join("talents")
            .join("screen.json");
        let prepared = prepare(
            json!({
                "name":"screen",
                "day":"20260101",
                "segment":"090000_60",
                "stream":"import.obsidian"
            })
            .as_object()
            .expect("request object")
            .clone(),
            &RuntimePaths {
                talent_root,
                apps_root,
                templates_dir,
            },
            &ExecutionContext { journal },
            PrepareMode::Preview,
        )
        .expect("prepare");
        assert_eq!(
            prepared.config["output_path"].as_str(),
            expected_output.to_str()
        );
        assert_eq!(
            prepared.config["user_instruction"],
            "Soleil|Thursday, January 01, 2026|20260101|9:00 AM|9:01 AM|an imported note from Obsidian"
        );
    }

    /// Render an activity talent's instruction for a two-segment `work`
    /// activity, after `seed` has written whatever the segments hold.
    fn render_activity_instruction(seed: impl FnOnce(&Path)) -> String {
        let root = tempfile::tempdir().expect("root");
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        let journal = root.path().join("journal");
        for directory in [
            talent_root.clone(),
            apps_root.clone(),
            templates_dir.clone(),
            journal.join("config"),
            journal.join("facets").join("work"),
            journal
                .join("chronicle")
                .join("20260101")
                .join("090000_60")
                .join("talents"),
            journal
                .join("chronicle")
                .join("20260101")
                .join("090200_120")
                .join("talents"),
        ] {
            fs::create_dir_all(directory).expect("fixture directory");
        }
        fs::write(
            journal.join("config").join("journal.json"),
            r#"{"identity":{"preferred":"Soleil"},"providers":{"active":{"provider":"none"}}}"#,
        )
        .expect("journal config");
        fs::write(
            journal.join("facets").join("work").join("facet.json"),
            r#"{"name":"work","description":"Work"}"#,
        )
        .expect("facet");
        seed(&journal);
        fs::write(
            templates_dir.join("activity_preamble.md"),
            "You are analyzing a **$activity_type** activity from $preferred's journal on **$day** ($day_YYYYMMDD), covering **$segment_start to $segment_end** (~$activity_duration minutes).\n\n**Entities involved:** $activity_entities",
        )
        .expect("activity template");
        fs::write(
            talent_root.join("work.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"activities\":[\"coding\"]\n}\n$activity_context\n\n$activity_preamble",
        )
        .expect("talent");
        let prepared = prepare(
            json!({
                "name":"work",
                "day":"20260101",
                "facet":"work",
                "span":["090000_60", "090200_120"],
                "activity":{
                    "id":"coding_090000_60",
                    "activity":"coding",
                    "description":"Release work",
                    "level_avg":0.8,
                    "active_entities":["Mina", "Ravi"],
                    "segments":["090000_60", "090200_120"]
                }
            })
            .as_object()
            .expect("request object")
            .clone(),
            &RuntimePaths {
                talent_root,
                apps_root,
                templates_dir,
            },
            &ExecutionContext { journal },
            PrepareMode::Preview,
        )
        .expect("prepare");
        let instruction = prepared.config["user_instruction"]
            .as_str()
            .expect("instruction")
            .to_owned();
        assert!(!instruction.contains("$activity_"));
        assert!(!instruction.contains("$segment_"));
        instruction
    }

    /// The instruction a shipped activity talent renders for `activity`.
    fn render_shipped_talent(talent: &str, activity: Value) -> String {
        prepare_shipped_talent(talent, activity).config["user_instruction"]
            .as_str()
            .expect("instruction")
            .to_owned()
    }

    fn prepare_shipped_talent(talent: &str, activity: Value) -> PreparedTalent {
        prepare_shipped_talent_with_audio(talent, activity, |journal| {
            // Something said in the segment, so the talent has input to run on.
            let mut audio = json!({"raw":"fixture"}).to_string() + "\n";
            for text in ["Let's ship it.", "The release is ready.", "Tag it now."] {
                audio += &(json!({"start":"00:00:01","text":text}).to_string() + "\n");
            }
            fs::write(
                journal.join("chronicle/20260101/090000_60/audio.jsonl"),
                audio,
            )
            .expect("audio");
        })
    }

    fn prepare_shipped_talent_with_audio(
        talent: &str,
        activity: Value,
        write_audio: impl FnOnce(&Path),
    ) -> PreparedTalent {
        let root = tempfile::tempdir().expect("root");
        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let talent_root = root.path().join("talent");
        let journal = root.path().join("journal");
        for directory in [
            talent_root.clone(),
            root.path().join("apps"),
            journal.join("config"),
            journal.join("facets").join("work"),
            journal.join("chronicle").join("20260101").join("090000_60"),
        ] {
            fs::create_dir_all(directory).expect("fixture directory");
        }
        fs::write(
            journal.join("config").join("journal.json"),
            r#"{"identity":{"preferred":"Soleil"},"providers":{"active":{"provider":"none"}}}"#,
        )
        .expect("journal config");
        fs::write(
            journal.join("facets").join("work").join("facet.json"),
            r#"{"name":"work","description":"Work"}"#,
        )
        .expect("facet");
        write_audio(&journal);
        for entry in fs::read_dir(payload.join("talent")).expect("talents") {
            let path = entry.expect("talent").path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name == format!("{talent}.md") || name.ends_with(".schema.json") {
                fs::copy(&path, talent_root.join(&name)).expect("talent copy");
            }
        }
        prepare(
            json!({"name":talent,"day":"20260101","facet":"work","span":["090000_60"],"activity":activity})
                .as_object()
                .expect("request object")
                .clone(),
            &RuntimePaths {
                talent_root,
                apps_root: root.path().join("apps"),
                templates_dir: payload.join("think/templates"),
            },
            &ExecutionContext { journal },
            PrepareMode::Preview,
        )
        .expect("prepare")
    }

    fn sections(text: &str) -> usize {
        text.lines().filter(|line| line.starts_with("## ")).count()
    }

    #[test]
    fn conversation_counts_every_speech_line_in_a_sparse_segment() {
        let activity =
            json!({"id":"meeting_090000_60","activity":"meeting","segments":["090000_60"]});
        let prepared = prepare_shipped_talent_with_audio("conversation", activity, |journal| {
            let segment = journal.join("chronicle/20260101/090000_60");
            let mut audio = Vec::new();
            let mut labels = Vec::new();
            for (id, name, principal) in [("owner", "Soleil", true), ("bea", "Bea", false)] {
                let dir = journal.join("entities").join(id);
                fs::create_dir_all(&dir).unwrap();
                fs::write(
                    dir.join("entity.json"),
                    json!({"id":id,"name":name,"type":"Person","is_principal":principal})
                        .to_string(),
                )
                .unwrap();
            }
            for (i, text) in [
                "I have the first draft ready for review.",
                "I will check the dates in the draft.",
                "I will make the edits this afternoon.",
                "I will send the updated copy tomorrow.",
            ]
            .iter()
            .enumerate()
            {
                let n = i + 1;
                let speaker = if i % 2 == 0 { "owner" } else { "bea" };
                audio.push(json!({"start":format!("00:00:0{n}"),"sentence_id":n,"speaker":1+i%2,"text":text}).to_string());
                labels.push(json!({"sentence_id":n,"speaker":speaker,"method":"user_confirmed"}));
            }
            fs::write(segment.join("audio.jsonl"), audio.join("\n")).unwrap();
            fs::create_dir_all(segment.join("talents")).unwrap();
            fs::write(
                segment.join("talents/speaker_labels.json"),
                json!({"labels":labels}).to_string(),
            )
            .unwrap();
        });
        assert!(
            prepared.config["transcript"]
                .as_str()
                .unwrap()
                .starts_with(super::SPARSE_INPUT_NOTE)
        );
        let instruction = prepared.config["user_instruction"].as_str().unwrap();
        assert!(
            instruction.contains("- You: 2 of 4 lines.\n- Named voices: Bea 2."),
            "{instruction}"
        );
    }

    #[test]
    fn the_owners_account_and_a_recording_reach_every_activity_talent() {
        let base = json!({"id":"coding_090000_60","activity":"coding","description":"Release work","segments":["090000_60"]});
        let account = "We were \"rehearsing\", not presenting.\nMina ran the slides.";
        for talent in ["participation", "work", "conversation"] {
            let plain = render_shipped_talent(talent, base.clone());
            assert!(!plain.contains("$activity_context"), "{talent}");
            let mut told = base.clone();
            told["details"] = json!(account);
            told["playback"] = json!(true);
            let told = render_shipped_talent(talent, told);
            // Each one as a section, and again at the very end of the request.
            assert_eq!(sections(&told), sections(&plain) + 4, "{talent}");
            assert!(told.contains(account), "{talent}");
            // The talent's standing rule names each section it renders, so
            // renaming one in code cannot leave the rule pointing at nothing.
            for heading in ["Your Account", "A Recording"] {
                assert!(told.contains(&format!("\n## {heading}\n")), "{talent}");
                assert!(plain.contains(&format!("`{heading}`")), "{talent}");
            }

            // A record the store normalized, with nothing the owner said.
            let mut normalized = base.clone();
            normalized["details"] = json!("");
            normalized["playback"] = json!(false);
            assert_eq!(render_shipped_talent(talent, normalized), plain, "{talent}");
        }
    }

    #[test]
    fn a_correction_is_the_last_thing_an_activity_talent_reads() {
        let base = json!({"id":"coding_090000_60","activity":"coding","description":"Release work","segments":["090000_60"]});
        let account = "Mina ran the slides.";
        for talent in ["participation", "work", "conversation"] {
            let mut told = base.clone();
            told["details"] = json!(account);
            let told = render_shipped_talent(talent, told);
            let last = format!(
                "## What you told the journal\n\n{account}\n\nThis is what happened. Where anything above says otherwise, write it this way."
            );
            if talent == "participation" {
                assert!(told.ends_with(&last), "{talent}");
            } else {
                assert!(
                    told.ends_with(&format!(
                        "{last}\n\nStart your JSON with the field `correction`: copy those words exactly. Then `who_did_what`: each person those words name, and what they say that person did. Then the body: its first sentence says what those words say happened."
                    )),
                    "{talent}"
                );
            }

            let mut recording = base.clone();
            recording["playback"] = json!(true);
            let recording = render_shipped_talent(talent, recording);
            assert!(recording.contains("\n## A recording\n"), "{talent}");
            assert!(recording.ends_with("write it this way."), "{talent}");

            assert!(
                !render_shipped_talent(talent, base.clone()).contains("write it this way."),
                "{talent}"
            );
        }
    }

    #[test]
    fn a_correction_from_another_copy_names_the_part_of_the_time_it_covers() {
        // This activity runs 9:00 to 9:10; the corrected copy covered 9:05 on.
        let base = json!({"id":"video_090000_300","activity":"video","segments":["090000_300","090500_300"]});
        let stretch = json!({"id":"work/rec/t/1","segments":["090500_300"]});
        let mut copy = base.clone();
        copy["details"] = json!("Juliet ran the demo.");
        copy["playback"] = json!(true);
        copy["edits"] = json!([
            {"actor":"owner:update","timestamp":"t","fields":["details"],"set":{"details":"Juliet ran the demo."},"before":{},"stretch":stretch},
            {"actor":"owner:update","timestamp":"t","fields":["playback"],"set":{"playback":true},"before":{},"stretch":stretch},
        ]);
        for talent in ["participation", "work", "conversation"] {
            let told = render_shipped_talent(talent, copy.clone());
            assert!(
                told.contains(
                    "About 9:05 AM to 9:10 AM, part of this activity:\n\nJuliet ran the demo."
                ),
                "{talent}"
            );
            assert!(
                told.contains("From 9:05 AM to 9:10 AM, part of this activity, a recording or video was playing."),
                "{talent}"
            );
            assert!(
                told.contains("your own recorded voice playing back"),
                "{talent}"
            );
        }
        // Made on this activity itself, or covering all of it, it speaks for
        // the whole activity.
        let mut whole = copy.clone();
        whole["edits"][0]["stretch"] = json!({"id":"x","segments":["090000_300","090500_300"]});
        whole["edits"][1] = json!({"actor":"owner:update","timestamp":"t","fields":["playback"],"set":{"playback":true},"before":{},"stretch":{"id":"y"}});
        let told = render_shipped_talent("work", whole);
        assert!(!told.contains("part of this activity"));
        assert!(told.contains("This was a recording or video playing."));
    }

    #[test]
    fn a_story_talent_repeats_the_owners_account_first() {
        let base = json!({"id":"coding_090000_60","activity":"coding","description":"Release work","segments":["090000_60"]});
        let fields = |talent: &str, activity: Value| -> (Vec<String>, Value) {
            let prepared = prepare_shipped_talent(talent, activity);
            let schema = prepared.config["json_schema"].clone();
            let properties = schema["properties"].as_object().expect("properties");
            (
                properties.keys().cloned().collect(),
                schema["required"].clone(),
            )
        };
        let mut told = base.clone();
        told["details"] = json!("Mina ran the slides.");
        let mut recording = base.clone();
        recording["playback"] = json!(true);
        for talent in ["work", "conversation"] {
            let (first, required) = fields(talent, told.clone());
            assert_eq!(first[..2], ["correction", "who_did_what"], "{talent}");
            assert_eq!(required[0], "correction", "{talent}");
            assert_eq!(required[1], "who_did_what", "{talent}");
            // Only an account: nothing to copy from a recording, and no field
            // with nothing standing.
            for activity in [base.clone(), recording.clone()] {
                let (plain, required) = fields(talent, activity.clone());
                assert!(!plain.contains(&"correction".to_owned()), "{talent}");
                assert!(!required.to_string().contains("correction"), "{talent}");
                assert!(
                    !render_shipped_talent(talent, activity).contains("Start your JSON"),
                    "{talent}"
                );
            }
        }
        // A long account keeps its restatement, and the story keeps its output
        // budget rather than running out mid-JSON on the copy.
        let mut long = base.clone();
        long["details"] = json!("Mina ran the slides. ".repeat(100));
        for talent in ["work", "conversation"] {
            let (plain, _) = fields(talent, long.clone());
            assert!(!plain.contains(&"correction".to_owned()), "{talent}");
            let rendered = render_shipped_talent(talent, long.clone());
            assert!(rendered.ends_with("write it this way."), "{talent}");
        }
        let participation = prepare_shipped_talent("participation", told);
        assert!(
            !participation.config["json_schema"]
                .to_string()
                .contains("\"correction\""),
            "participation"
        );
    }

    #[test]
    fn a_story_opening_is_not_read_back_once_no_correction_stands() {
        const OPENING: &str = "Watched a recording of the keynote.";
        const STORY: &str = "You watched a recording of the keynote. It ran long.";
        let base = json!({"id":"coding_090000_60","activity":"coding","segments":["090000_60"]});
        for talent in ["participation", "work", "conversation"] {
            let reads = |description: &str, story: Option<&str>, playback: bool| {
                let mut activity = base.clone();
                activity["description"] = json!(description);
                if let Some(body) = story {
                    activity["story"] = json!({"talent":"conversation","body":body});
                }
                if playback {
                    activity["playback"] = json!(true);
                }
                render_shipped_talent(talent, activity)
                    .contains(&format!("**Description:** {description}\n"))
            };
            // The correction was removed: the line is what the corrected story opened with.
            assert!(!reads(OPENING, Some(STORY), false), "{talent}");
            // A correction stands, the line is not the story's, or there is no story yet.
            assert!(reads(OPENING, Some(STORY), true), "{talent}");
            assert!(reads("Owner wrote this.", Some(STORY), false), "{talent}");
            assert!(reads(OPENING, None, false), "{talent}");
        }
    }

    /// The shipped Sense prompt and schema over one transcript in a journal with
    /// `desk-a` and `home` enabled.
    fn prepare_shipped_sense(
        stream: &str,
        file: &str,
        header: Value,
        additional_files: &[(&str, &str)],
    ) -> PreparedTalent {
        let root = tempfile::tempdir().expect("root");
        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let talent_root = root.path().join("talent");
        let journal = root.path().join("journal");
        let segment = journal
            .join("chronicle/20260101")
            .join(stream)
            .join("090000_300");
        for directory in [
            talent_root.clone(),
            root.path().join("apps"),
            journal.join("config"),
            segment.clone(),
        ] {
            fs::create_dir_all(directory).expect("fixture directory");
        }
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"preferred":"Soleil"},"providers":{"active":{"provider":"none"}}}"#,
        )
        .expect("journal config");
        for (slug, title) in [("desk-a", "Desk Alpha"), ("home", "Home Things")] {
            let directory = journal.join("facets").join(slug);
            fs::create_dir_all(&directory).expect("facet directory");
            fs::write(
                directory.join("facet.json"),
                json!({"title":title,"description":title}).to_string(),
            )
            .expect("facet");
        }
        let mut transcript = header.to_string() + "\n";
        for text in ["Let's ship it.", "The release is ready.", "Tag it now."] {
            transcript += &(json!({"start":"00:00:01","text":text}).to_string() + "\n");
        }
        fs::write(segment.join(file), transcript).expect("transcript");
        for &(name, text) in additional_files {
            fs::write(segment.join(name), text).expect("additional input");
        }
        for name in ["sense.md", "sense.schema.json", "sense_static.schema.json"] {
            fs::copy(payload.join("talent").join(name), talent_root.join(name))
                .expect("talent copy");
        }
        prepare(
            json!({"name":"sense","day":"20260101","segment":"090000_300","stream":stream})
                .as_object()
                .expect("request object")
                .clone(),
            &RuntimePaths {
                talent_root,
                apps_root: root.path().join("apps"),
                templates_dir: payload.join("think/templates"),
            },
            &ExecutionContext { journal },
            PrepareMode::Preview,
        )
        .expect("prepare")
    }

    fn sense_facet_choices(prepared: &PreparedTalent) -> (Value, Value, Value) {
        let schema = &prepared.config["json_schema"]["properties"]["facets"];
        (
            schema["items"]["properties"]["facet"]["enum"].clone(),
            schema["items"]["properties"]["level"]["enum"].clone(),
            schema["maxItems"].clone(),
        )
    }

    #[test]
    fn an_import_facet_is_the_only_facet_sense_can_answer_with() {
        for (stream, file, header) in [
            (
                "import.audio",
                "imported_audio.jsonl",
                json!({"raw":"imported_audio.m4a","backend":"parakeet","duration":27.78,"import_id":"20260101_090000","stream":"import.audio","facet":"desk-a"}),
            ),
            (
                "import.text",
                "conversation_transcript.jsonl",
                json!({"imported":{"id":"20260101_090000","facet":"desk-a"},"raw":"../../../imports/20260101_090000/note.md","untimed":true,"topics":"lease terms","setting":"workplace"}),
            ),
        ] {
            let prepared = prepare_shipped_sense(stream, file, header, &[]);
            assert_eq!(
                sense_facet_choices(&prepared),
                (json!(["desk-a"]), json!(["high"]), json!(1)),
                "{stream}"
            );
            let instruction = prepared.config["user_instruction"].as_str().unwrap();
            assert!(
                instruction.contains("Desk Alpha"),
                "{stream}: {instruction}"
            );
            assert!(
                !instruction.contains("Home Things"),
                "{stream}: {instruction}"
            );
        }
    }

    #[test]
    fn sense_keeps_every_facet_without_a_declared_import_facet() {
        for (stream, file, header) in [
            ("default", "audio.jsonl", json!({"raw":"audio.flac"})),
            // A facet in a header that no import wrote is not the owner's choice.
            (
                "default",
                "audio.jsonl",
                json!({"raw":"audio.flac","facet":"desk-a"}),
            ),
            (
                "import.audio",
                "imported_audio.jsonl",
                json!({"raw":"imported_audio.m4a","import_id":"20260101_090000","stream":"import.audio"}),
            ),
            // Deleted or renamed since the import: it routes like any other segment.
            (
                "import.text",
                "conversation_transcript.jsonl",
                json!({"imported":{"id":"20260101_090000","facet":"gone"},"raw":"../../../imports/20260101_090000/note.md"}),
            ),
        ] {
            let prepared = prepare_shipped_sense(stream, file, header, &[]);
            assert_eq!(
                sense_facet_choices(&prepared),
                (
                    json!(["desk-a", "home"]),
                    json!(["high", "medium", "low"]),
                    json!(16)
                ),
                "{stream}"
            );
            let instruction = prepared.config["user_instruction"].as_str().unwrap();
            assert!(
                instruction.contains("Home Things"),
                "{stream}: {instruction}"
            );
        }
    }

    #[test]
    #[cfg(feature = "glow-dev")]
    fn glow_uses_one_segment_instruction_and_only_stores_spoken_quotes() {
        use solstone_core_segment::glow;
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let dir = glow::fixture_frames(
            &journal,
            &[
                ("rear", 500, b"camera"),
                ("voice", 0, b"voice"),
                ("front", 500, b"camera"),
            ],
        );
        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let templates_dir = root.path().join("templates");
        fs::create_dir_all(&templates_dir).unwrap();
        fs::create_dir_all(dir.join("talents")).unwrap();
        let talent_root = root.path().join("talent");
        fs::create_dir_all(&talent_root).unwrap();
        fs::copy(
            payload.join("talent/sense.schema.json"),
            talent_root.join("sense.schema.json"),
        )
        .unwrap();
        fs::write(talent_root.join("sense.md"),"{\n\"type\":\"generate\",\"output\":\"json\",\"schema\":\"sense.schema.json\",\"load\":{\"transcripts\":true,\"percepts\":true,\"talents\":false}\n}\nRegular.").unwrap();
        fs::copy(
            payload.join("think/templates/sense_glow.md"),
            templates_dir.join("sense_glow.md"),
        )
        .unwrap();
        let paths = RuntimePaths {
            talent_root,
            templates_dir,
            apps_root: root.path().join("apps"),
        };
        let ctx = ExecutionContext { journal };
        let request = || {
            prepare(json!({"name":"sense","day":"20260101","segment":"120000_60","stream":"phone_glow_2"}).as_object().unwrap().clone(),&paths,&ctx,PrepareMode::Preview).unwrap()
        };
        assert_eq!(request().config["skip_reason"], "no_input");
        let write = |i, handler: &str, text: &str| {
            let ext = if handler == "transcribe" {
                "gwav"
            } else {
                "gframe"
            };
            let h = json!({"raw":format!("glow-{i}.{ext}"),"_solstone_processing":{"state":"analyzed","handler":handler}});
            fs::write(
                dir.join(format!("glow-{i}.gtext")),
                format!("{h}\n{}\n", json!({"text":text})),
            )
            .unwrap();
        };
        write(0, "depict", "Buy more umbrellas");
        // The same caption from two lenses needs distinct attribution.
        // A missing description must not elicit a view of its own.
        let check_views = |front, rear| {
            let prepared = request();
            let instruction = prepared.config["user_instruction"]
                .as_str()
                .unwrap()
                .to_lowercase();
            assert_eq!(instruction.contains("front"), front);
            assert_eq!(instruction.contains("rear"), rear);
        };
        check_views(false, true);
        write(2, "depict", "Buy more umbrellas");
        check_views(true, true);
        fs::remove_file(dir.join("glow-0.gtext")).unwrap();
        check_views(true, false);
        let camera_only = request().config["user_instruction"].clone();
        write(1, "transcribe", "Order the blue chairs.");
        use std::io::Write;
        let mut second = fs::OpenOptions::new()
            .append(true)
            .open(dir.join("glow-1.gtext"))
            .unwrap();
        writeln!(
            second,
            "{}",
            json!({"text":"Tomorrow morning at nine.","start":"00:00:40"})
        )
        .unwrap();
        let mut prepared = request();
        assert_ne!(prepared.config["user_instruction"], camera_only);
        check_views(true, false);
        let transcript = prepared.config["transcript"].as_str().unwrap();
        assert!(
            transcript.contains("Buy more umbrellas")
                && transcript.contains("Order the blue chairs.")
        );
        let output = dir.join("talents/sense.json");
        prepared.config.insert("output_path".into(), json!(output));
        let result = json!({"quotes":[{"speaker":"You","text":"Buy more umbrellas"},{"speaker":"You","text":"blue chairs tomorrow morning"},{"speaker":"Other","text":"Order the blue chairs"}]});
        crate::writers::write_output_if_configured(&prepared, &ctx, &result.to_string()).unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(output).unwrap()).unwrap();
        assert_eq!(
            saved["quotes"],
            json!([{"speaker":"You","text":"Order the blue chairs."}])
        );
        fs::write(
            ctx.journal.join("config/journal.json"),
            r#"{"talent_overrides":{"sense":{"max_output_tokens":800}}}"#,
        )
        .unwrap();
        assert!(
            request().config["user_instruction"]
                .as_str()
                .unwrap()
                .contains("Regular.")
        );
    }

    #[cfg(feature = "glow-dev")]
    #[test]
    fn watch_glow_tapped_prompt_instructions_and_transcript_bracket_sanitization() {
        use sha2::{Digest, Sha256};

        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let payload =
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let templates_dir = root.path().join("templates");
        let talent_root = root.path().join("talent");
        fs::create_dir_all(&templates_dir).unwrap();
        fs::create_dir_all(&talent_root).unwrap();
        fs::copy(
            payload.join("talent/sense.schema.json"),
            talent_root.join("sense.schema.json"),
        )
        .unwrap();
        fs::write(
            talent_root.join("sense.md"),
            "{\n\"type\":\"generate\",\"output\":\"json\",\"schema\":\"sense.schema.json\",\"load\":{\"transcripts\":true,\"percepts\":true,\"talents\":false}\n}\nRegular.",
        )
        .unwrap();
        fs::copy(
            payload.join("think/templates/sense_glow.md"),
            templates_dir.join("sense_glow.md"),
        )
        .unwrap();
        let paths = RuntimePaths {
            talent_root,
            templates_dir,
            apps_root: root.path().join("apps"),
        };
        let ctx = ExecutionContext {
            journal: journal.clone(),
        };

        let write_glow = |stream: &str,
                          key: &str,
                          id: &str,
                          event_source: &str,
                          manifest: Value| {
            let dir = journal.join("chronicle/20261220").join(stream).join(key);
            fs::create_dir_all(dir.join("talents")).unwrap();
            let receipts = journal.join("config/glow/received");
            fs::create_dir_all(&receipts).unwrap();
            let raw = manifest.to_string();
            let event = json!({
                "record_type": "device_ingest",
                "source": event_source,
                "cid": "phone",
                "day": "20261220",
                "stream": stream,
                "segment": key,
                "files": [
                    {"written": "glow.json", "size": raw.len(), "sha256": format!("{:x}", Sha256::digest(raw.as_bytes()))}
                ]
            });
            fs::write(dir.join("glow.json"), &raw).unwrap();
            fs::write(dir.join("events.jsonl"), format!("{event}\n")).unwrap();
            fs::write(
                receipts.join(id),
                json!({"done": true, "day": "20261220", "stream": stream, "key": key, "cid": "phone"})
                    .to_string(),
            )
            .unwrap();
            dir
        };

        // 1. Phone typed glow (no tapped notes) must NOT receive tapped-note prompt guidance.
        let phone_id = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1";
        write_glow(
            "phone_glow",
            "090000_10",
            phone_id,
            "glow",
            json!({
                "id": phone_id,
                "source": "glow",
                "owner": true,
                "opened_at": "2026-12-20T09:00:00.000-07:00",
                "duration_ms": 10000,
                "text": "pick up coffee beans",
                "text_at_ms": 1000,
                "typing_ms": [[0, 1000]],
                "media": []
            }),
        );
        let phone_prep = prepare(
            json!({"name":"sense","day":"20261220","segment":"090000_10","stream":"phone_glow"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &ctx,
            PrepareMode::Preview,
        )
        .unwrap();
        let phone_instr = phone_prep.config["user_instruction"].as_str().unwrap();
        assert!(phone_instr.contains("owner typed"));
        assert!(!phone_instr.contains("owner tapped from watch"));

        // 2. Tap-only watch glow (with `]` and `|` in parts/word.value):
        //    - Sense bracket header sanitizes `]`/`|` while preserving category/path/word/via_recent.
        //    - Prompt includes tapped-note guidance, omits voice/typed guidance, leaves quotes empty.
        //    - write_output_if_configured strips any hallucinated quote copied from tapped text.
        let watch_id = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2";
        let watch_dir = write_glow(
            "watch_glow",
            "091000_1",
            watch_id,
            "watch-glow",
            json!({
                "id": watch_id,
                "source": "glow",
                "device": "watch",
                "owner": true,
                "opened_at": "2026-12-20T09:10:00.000-07:00",
                "duration_ms": 5000,
                "text": "",
                "text_at_ms": null,
                "typing_ms": [],
                "notes": [{
                    "id": "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbb1",
                    "at_ms": 0,
                    "text": "remember to call Maya",
                    "category": "mind",
                    "parts": ["mind", "remember|to]"],
                    "word": {"kind": "person", "value": "Maya]|Ops"},
                    "via_recent": true
                }],
                "media": []
            }),
        );
        let mut watch_prep = prepare(
            json!({"name":"sense","day":"20261220","segment":"091000_1","stream":"watch_glow"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &ctx,
            PrepareMode::Preview,
        )
        .unwrap();
        let watch_instr = watch_prep.config["user_instruction"].as_str().unwrap();
        assert!(watch_instr.contains("owner tapped from watch"));
        assert!(!watch_instr.contains("owner spoke"));
        assert!(!watch_instr.contains("owner typed"));
        assert!(watch_instr.contains("Leave quotes empty."));
        let transcript = watch_prep.config["transcript"].as_str().unwrap();
        assert!(
            transcript.contains(
                "[09:10:00 +0ms owner tapped from watch | category: mind | path: mind > remember to  | person: Maya  Ops | via: recent] You: remember to call Maya"
            ),
            "unexpected transcript: {transcript}"
        );
        let out_path = watch_dir.join("talents/sense.json");
        watch_prep
            .config
            .insert("output_path".into(), json!(out_path));
        crate::writers::write_output_if_configured(
            &watch_prep,
            &ctx,
            &json!({"quotes": [{"speaker": "You", "text": "remember to call Maya"}]}).to_string(),
        )
        .unwrap();
        let saved: Value = serde_json::from_slice(&fs::read(out_path).unwrap()).unwrap();
        assert_eq!(saved["quotes"], json!([]));

        // Raw stored glow.json keeps exact unsanitized values intact.
        let loaded = solstone_core_segment::glow::load(&watch_dir).unwrap();
        assert_eq!(loaded.notes[0].parts, vec!["mind", "remember|to]"]);
        assert_eq!(loaded.notes[0].word.as_ref().unwrap().value, "Maya]|Ops");
    }

    #[test]
    fn sense_persists_journal_owned_input_kinds_with_its_output() {
        use solstone_core_format::content::topics::SENSE_INPUT_KINDS;
        let output = tempfile::tempdir().unwrap();
        for (files, expected) in [
            (&[][..], json!(["transcripts"])),
            (
                &[(
                    "screen.jsonl",
                    concat!(
                        r#"{"frame_id":1,"timestamp":13,"requests":[],"analysis":{"visual_description":"An open editor","primary":"coding","secondary":"none","overlap":false},"content":{"text":"A function in a document"}}"#,
                        "\n",
                    ),
                )][..],
                json!(["transcripts", "screen_text"]),
            ),
        ] {
            let mut prepared =
                prepare_shipped_sense("default", "audio.jsonl", json!({"raw":"audio.flac"}), files);
            let path = output.path().join("sense.json");
            prepared.config.insert("output_path".into(), json!(path));
            let context = ExecutionContext {
                journal: output.path().into(),
            };
            crate::writers::write_output_if_configured(
                &prepared,
                &context,
                r#"{"topics":["Shared ideas"],"_topic_input_kinds":["photos"]}"#,
            )
            .unwrap();
            let written: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            assert_eq!(written["topics"], json!(["Shared ideas"]));
            assert_eq!(written[SENSE_INPUT_KINDS], expected);
        }
    }

    const PER_SEGMENT_SECTION: &str = "Activity State Per Segment";

    #[test]
    fn activity_context_shows_each_segments_facet_classification() {
        let instruction = render_activity_instruction(|journal| {
            fs::write(
                journal.join("chronicle").join("20260101").join("090000_60").join("talents").join("facets.json"),
                r#"[{"facet":"personal","activity":"Replied to a family message.","level":"low"},{"facet":"work","activity":"Debugged retry handling.","level":"high"}]"#,
            )
            .expect("first facets");
            fs::write(
                journal.join("chronicle").join("20260101").join("090200_120").join("talents").join("facets.json"),
                r#"[{"facet":"work","activity":"Verified the provider request.","level":"medium"}]"#,
            )
            .expect("second facets");
        });
        let section = instruction
            .split_once(&format!("## {PER_SEGMENT_SECTION}"))
            .expect("per-segment section is rendered")
            .1;
        let section = section.split_once("\n## ").expect("section ends").0;
        for (segment, level, activity) in [
            ("090000_60", "high", "Debugged retry handling."),
            ("090200_120", "medium", "Verified the provider request."),
        ] {
            assert!(section.contains(segment), "{segment} in {section}");
            assert!(section.contains(level), "{level} in {section}");
            assert!(section.contains(activity), "{activity} in {section}");
        }
        // Another facet's classification of the same segment stays out.
        assert!(!section.contains("family message"));
        assert!(instruction.contains("Release work"));
    }

    #[test]
    fn activity_context_never_points_at_a_per_segment_section_it_did_not_render() {
        for seed in [
            // No segment in the span has been classified.
            (|_: &Path| {}) as fn(&Path),
            // Segments are classified, but only into other facets.
            |journal: &Path| {
                fs::write(
                    journal.join("chronicle").join("20260101").join("090000_60").join("talents").join("facets.json"),
                    r#"[{"facet":"personal","activity":"Replied to a family message.","level":"high"}]"#,
                )
                .expect("facets");
            },
        ] {
            let instruction = render_activity_instruction(seed);
            assert!(
                !instruction.contains(PER_SEGMENT_SECTION),
                "instruction names a section it does not contain: {instruction}"
            );
            assert!(instruction.contains("## Analysis Focus"));
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn browser_binding_does_not_follow_allocation() {
        let root = tempfile::tempdir().expect("root");
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        let journal = root.path().join("journal");
        for directory in [
            talent_root.clone(),
            apps_root.clone(),
            templates_dir.clone(),
            journal.join("config"),
            journal.join("streams"),
            journal.join("chronicle").join("20260101").join("090000_60"),
        ] {
            fs::create_dir_all(directory).expect("fixture directory");
        }
        fs::write(
            journal.join("config").join("journal.json"),
            r#"{"identity":{"preferred":"Soleil"},"providers":{"active":{"provider":"none"}}}"#,
        )
        .expect("journal config");
        fs::write(
            talent_root.join("test_talent.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024\n}\n$content_description",
        )
        .expect("talent");

        // Write streams/label_browser.json where top-level source is not browser, top-level kind is not browser,
        // and allocation.source is "browser"
        fs::write(
            journal.join("streams").join("label_browser.json"),
            r#"{"source":"screen","kind":"observed","allocation":{"source":"browser"}}"#,
        )
        .expect("stream record");

        let paths = RuntimePaths {
            talent_root,
            apps_root,
            templates_dir,
        };
        let exec_ctx = ExecutionContext {
            journal: journal.clone(),
        };

        let prepare_instruction = |stream: &str| {
            let prepared = prepare(
                json!({
                    "name": "test_talent",
                    "day": "20260101",
                    "segment": "090000_60",
                    "stream": stream,
                })
                .as_object()
                .expect("request object")
                .clone(),
                &paths,
                &exec_ctx,
                PrepareMode::Preview,
            )
            .expect("prepare");
            prepared.config["user_instruction"]
                .as_str()
                .expect("prepared instruction")
                .to_owned()
        };
        let screen_instruction = prepare_instruction("label_browser");
        let ordinary_instruction = prepare_instruction("ordinary_stream");
        assert!(!ordinary_instruction.is_empty());
        assert_eq!(screen_instruction, ordinary_instruction);

        fs::write(
            journal.join("streams").join("renamed_feed.json"),
            r#"{"source":"browser","kind":"browser","allocation":{"source":"screen"}}"#,
        )
        .expect("browser stream record");
        let browser_instruction = prepare_instruction("renamed_feed");
        let legacy_instruction = prepare_instruction("suze.browser");
        assert!(!browser_instruction.is_empty());
        assert_eq!(browser_instruction, legacy_instruction);
        assert_ne!(browser_instruction, ordinary_instruction);
    }

    #[test]
    fn a_folder_file_reaches_sense_under_its_kind_with_its_rule() {
        let root = tempfile::tempdir().expect("tempdir");
        let journal = root.path().join("journal");
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        let stream = "laptop_folder_0123456789ab";
        for dir in [
            &talent_root,
            &apps_root,
            &templates_dir,
            &journal.join("config"),
            &journal.join("streams"),
        ] {
            fs::create_dir_all(dir).expect("fixture directory");
        }
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"name":"Robin Vale","preferred":"Robin"},"providers":{"active":{"provider":"none"}}}"#,
        )
        .unwrap();
        fs::write(
            journal.join("streams").join(format!("{stream}.json")),
            json!({"name": stream, "kind": "observer", "source": "folder_0123456789ab"})
                .to_string(),
        )
        .unwrap();
        let schema = r#"{"type":"object","properties":{}}"#;
        fs::write(talent_root.join("sense.schema.json"), schema).unwrap();
        fs::write(talent_root.join("sense_static.schema.json"), schema).unwrap();
        fs::write(
            talent_root.join("sense.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schema\":\"sense.schema.json\",\"load\":{\"transcripts\":true,\"percepts\":true,\"talents\":false}\n}\nLive.\n$imported_recording_rule\nEnd.",
        )
        .unwrap();
        fs::write(
            templates_dir.join("sense_static.md"),
            "Static.\n$chat_rule- End.",
        )
        .unwrap();
        let paths = RuntimePaths {
            talent_root,
            apps_root,
            templates_dir,
        };
        let exec_ctx = ExecutionContext { journal };
        let read = |segment: &str, files: &[(&str, &str)]| {
            let dir = exec_ctx
                .journal
                .join("chronicle/20261214")
                .join(stream)
                .join(segment);
            fs::create_dir_all(&dir).unwrap();
            for (name, text) in files {
                fs::write(dir.join(name), text).unwrap();
            }
            let request =
                json!({"name": "sense", "day": "20261214", "segment": segment, "stream": stream});
            let prepared = prepare(
                request.as_object().unwrap().clone(),
                &paths,
                &exec_ctx,
                PrepareMode::Preview,
            )
            .expect("prepare");
            let text = |key: &str| prepared.config[key].as_str().unwrap().to_owned();
            (text("transcript"), text("user_instruction"))
        };
        let note = (
            "note_transcript.md",
            "## todo\nSource: todo.md\nedited\n\nOrder twelve folding tables before Thursday.\n",
        );
        let letter = (
            "document_transcript.md",
            "# Letter\n\n**Type:** Document\n**Pages:** 1\n**Source:** letter.pdf\n\n---\n\n## Page 1\n\nI ask the council for a crossing. Maya Chen\n",
        );
        let call = (
            "folder_transcript.jsonl",
            "{\"folder\":{\"source\":\"folder\"}}\n{\"start\":\"00:00:00\",\"speaker\":\"Maya Chen\",\"text\":\"Can we move the deadline to Friday?\",\"source\":\"folder\"}\n",
        );

        let (transcript, instruction) = read("090000_300", &[note]);
        assert!(transcript.contains("### Note\n"), "{transcript}");
        assert_eq!(instruction, "Static.\n- End.");

        let (transcript, instruction) = read("091000_300", &[note, letter]);
        assert!(transcript.contains("### Note\n"), "{transcript}");
        assert!(transcript.contains("### Document\n"), "{transcript}");
        assert!(
            instruction.contains("The document here is a file from the owner's folder"),
            "{instruction}"
        );

        let pair = format!(
            "{}\n---\n\n# survey.txt\n\nThe fence is ten feet tall.\n",
            letter.1
        );
        let (_, batch) = read("091500_300", &[note, (letter.0, &pair)]);
        assert_ne!(batch, instruction);
        assert!(!batch.contains("survey.txt"));
        let (_, alone) = read("092500_300", &[(letter.0, &pair)]);
        assert_eq!(batch, alone);
        let six = [pair.as_str(); 3].join("\n---\n\n");
        let (_, large) = read("093000_300", &[note, (letter.0, &six)]);
        assert_eq!(large, instruction);

        let (_, live) = read("093500_300", &[call, letter]);
        let (_, live_batch) = read("094000_300", &[call, (letter.0, &pair)]);
        assert_eq!(live_batch, live);

        let (transcript, instruction) = read("092000_300", &[call]);
        assert!(transcript.contains("### Transcript\n"), "{transcript}");
        assert!(
            instruction.starts_with("Live.\n- The transcript here is a file")
                && instruction.ends_with("\nEnd."),
            "{instruction}"
        );
    }

    #[test]
    fn import_text_sense_and_non_sense_prepare_use_loaded_kinds_and_keep_short_notes() {
        use solstone_core_format::content::AdmittedCategory;
        use std::collections::BTreeSet;

        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let prepare_stream = |stream: &str,
                              talent: &str,
                              seg_key: &str,
                              files: &[(&str, &str)]|
         -> PreparedTalent {
            let root = tempfile::tempdir().expect("tempdir");
            let journal = root.path().join("journal");
            let talent_root = root.path().join("talent");
            let apps_root = root.path().join("apps");
            let segment = journal
                .join("chronicle/20260101")
                .join(stream)
                .join(seg_key);
            for dir in [&talent_root, &apps_root, &journal.join("config"), &segment] {
                fs::create_dir_all(dir).expect("fixture directory");
            }
            fs::write(
                journal.join("config/journal.json"),
                r#"{"identity":{"preferred":"Robin","name":"Robin Vale"},"providers":{"active":{"provider":"none"}}}"#,
            )
            .expect("journal config");
            let facet_dir = journal.join("facets/personal");
            fs::create_dir_all(&facet_dir).expect("facet dir");
            fs::write(
                facet_dir.join("facet.json"),
                r#"{"title":"Personal","description":"Personal notes"}"#,
            )
            .expect("facet");
            for &(name, body) in files {
                fs::create_dir_all(segment.join(name).parent().unwrap()).unwrap();
                fs::write(segment.join(name), body).expect("segment input");
            }
            for name in ["sense.md", "sense.schema.json", "sense_static.schema.json"] {
                fs::copy(payload.join("talent").join(name), talent_root.join(name))
                    .expect("copy sense");
            }
            fs::write(
                talent_root.join("custom_note_reader.md"),
                "{\n\"type\":\"generate\",\"max_output_tokens\":512,\"load\":{\"transcripts\":true,\"percepts\":false,\"talents\":false}\n}\n$segment_preamble\nRead this.",
            )
            .expect("custom talent");

            prepare(
                json!({
                    "name": talent,
                    "day": "20260101",
                    "segment": seg_key,
                    "stream": stream,
                })
                .as_object()
                .expect("request object")
                .clone(),
                &RuntimePaths {
                    talent_root,
                    apps_root,
                    templates_dir: payload.join("think/templates"),
                },
                &ExecutionContext { journal },
                PrepareMode::Preview,
            )
            .expect("prepare")
        };

        let run = |talent: &str, seg_key: &str, files: &[(&str, &str)]| {
            prepare_stream("import.text", talent, seg_key, files)
        };

        // 1. Short 5-byte raw note: not skipped, static sense, ### Note, "an imported note", single $facets expansion.
        let note = run("sense", "090000_300", &[("note_transcript.md", "Done.")]);
        assert!(
            note.config.get("skip_reason").is_none(),
            "short note skipped: {:?}",
            note.config.get("skip_reason")
        );
        assert_eq!(note.config.get("_sense_static"), Some(&Value::Bool(true)));
        let note_tx = note.config["transcript"].as_str().unwrap();
        assert!(note_tx.contains("### Note\n"), "{note_tx}");
        assert!(!note_tx.contains("### Transcript\n"), "{note_tx}");
        let note_inst = note.config["user_instruction"].as_str().unwrap();
        assert!(
            note_inst.contains("This segment contains an imported note."),
            "{note_inst}"
        );
        assert_eq!(
            note_inst.matches("## Available Facets").count(),
            1,
            "expected single Available Facets expansion: {note_inst}"
        );
        assert!(!note_inst.contains("$facets"), "{note_inst}");
        assert_eq!(
            note.topic_input_kinds,
            Some(BTreeSet::from([AdmittedCategory::Notes]))
        );

        // 2. Document in import.text: ### Document and "an imported document".
        let doc = run(
            "sense",
            "090500_300",
            &[("document_transcript.md", "Lease renewal notice.")],
        );
        assert_eq!(doc.config.get("_sense_static"), Some(&Value::Bool(true)));
        assert!(
            doc.config["transcript"]
                .as_str()
                .unwrap()
                .contains("### Document\n")
        );
        assert!(
            doc.config["user_instruction"]
                .as_str()
                .unwrap()
                .contains("This segment contains an imported document.")
        );

        // 3. Mixed note+document, conversation jsonl, and legacy unresolved markdown fall back to "imported text".
        let mixed = run(
            "sense",
            "091000_300",
            &[
                ("note_transcript.md", "Short note."),
                ("document_transcript.md", "Attached document."),
            ],
        );
        assert!(
            mixed.config["user_instruction"]
                .as_str()
                .unwrap()
                .contains("This segment contains imported text.")
        );

        let conv = run(
            "sense",
            "091500_300",
            &[(
                "conversation_transcript.jsonl",
                "{\"imported\":{\"id\":\"1\"}}\n{\"start\":\"00:00:01\",\"speaker\":\"Sam\",\"text\":\"Shall we meet at three?\"}\n",
            )],
        );
        assert!(
            conv.config["transcript"]
                .as_str()
                .unwrap()
                .contains("### Imported Conversation")
        );
        assert!(
            conv.config["user_instruction"]
                .as_str()
                .unwrap()
                .contains("This segment contains imported text.")
        );

        let legacy = run(
            "sense",
            "092000_300",
            &[("saved_transcript.md", "Sam: meeting moved to Friday.")],
        );
        let legacy_tx = legacy.config["transcript"].as_str().unwrap();
        assert!(legacy_tx.contains("### Transcript\n"), "{legacy_tx}");
        assert!(!legacy_tx.contains("### Note\n"), "{legacy_tx}");
        assert!(
            legacy.config["user_instruction"]
                .as_str()
                .unwrap()
                .contains("This segment contains imported text.")
        );

        let standalone = prepare_stream(
            "import.document",
            "sense",
            "092100_300",
            &[(
                "document_transcript.md",
                "A letter signed by Ingrid Solberg.",
            )],
        );
        let id = "01".repeat(32);
        let parent = format!(
            "{}\n{}\n",
            json!({"source":"email","provider":"gmail","email":{"account":"robin@example.org"}}),
            json!({"start":"00:00:00","speaker":"Casey Finch","text":"Letter for review",
                "attachments":[{"name":"letter.pdf","attachment_id":id}]})
        );
        let email = prepare_stream(
            "import.email",
            "sense",
            "092200_300",
            &[
                ("conversation_transcript.jsonl", &parent),
                (
                    &format!("items/{id}/document_transcript.md"),
                    "Signed by Ingrid Solberg.",
                ),
                (
                    &format!("items/{id}/state.json"),
                    r#"{"state":"ready","settled":true,"partial":false}"#,
                ),
            ],
        );
        let text = email.config["transcript"].as_str().unwrap();
        assert!(
            text.contains("Letter for review") && text.contains("Signed by Ingrid Solberg"),
            "{text}"
        );
        assert!(
            email
                .topic_input_kinds
                .as_ref()
                .unwrap()
                .contains(&AdmittedCategory::Documents)
        );
        let credits_writer = |prepared: &PreparedTalent| {
            prepared.config["user_instruction"]
                .as_str()
                .unwrap()
                .contains(crate::folder_files::IMPORTED_DOCUMENT)
        };
        for document in [&doc, &standalone, &mixed] {
            assert!(credits_writer(document));
        }
        for other in [&note, &conv, &legacy, &email] {
            assert!(!credits_writer(other));
        }

        // 4. Non-sense talent still receives "an imported note" while keeping topic_input_kinds None.
        let other = run(
            "custom_note_reader",
            "092500_300",
            &[("note_transcript.md", "Done.")],
        );
        assert!(
            other.config["user_instruction"]
                .as_str()
                .unwrap()
                .contains("This segment contains an imported note.")
        );
        assert!(other.topic_input_kinds.is_none());
    }

    #[test]
    fn import_email_sense_selects_static_sense_with_subject_reply_and_forwarded_context() {
        let root = tempfile::tempdir().expect("tempdir");
        let journal = root.path().join("journal");
        let talent_root = root.path().join("talent");
        let apps_root = root.path().join("apps");
        let templates_dir = root.path().join("templates");
        let seg_dir = journal.join("chronicle/20261118/import.email/101600_300");
        for dir in [
            &talent_root,
            &apps_root,
            &templates_dir,
            &journal.join("config"),
            &seg_dir,
        ] {
            fs::create_dir_all(dir).expect("fixture directory");
        }
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"preferred":"Maya"},"providers":{"active":{"provider":"none"}}}"#,
        )
        .unwrap();
        let schema = r#"{"type":"object","properties":{}}"#;
        fs::write(talent_root.join("sense.schema.json"), schema).unwrap();
        fs::write(talent_root.join("sense_static.schema.json"), schema).unwrap();
        fs::write(
            talent_root.join("sense.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schema\":\"sense.schema.json\",\"load\":{\"transcripts\":true,\"percepts\":true,\"talents\":false}\n}\nLive sense.",
        )
        .unwrap();
        fs::write(templates_dir.join("sense_static.md"), "Static sense.").unwrap();
        fs::write(
            seg_dir.join("conversation_transcript.jsonl"),
            concat!(
                "{\"source\":\"email\",\"provider\":\"gmail\",\"run_id\":\"email-1\",\"email\":{\"account\":\"maya@example.com\"}}\n",
                "{\"start\":\"00:00:00\",\"sent_at\":\"2026-11-18T17:16:00Z\",\"speaker\":\"You\",\"is_owner\":true,\"to\":[\"Casey\"],\"cc\":[\"Lee\"],\"subject\":\"Permit renewal\",\"text\":\"Sounds good!\",\"attachments\":[{\"name\":\"permit.pdf\"}],\"reply_to\":{\"author\":\"Casey\",\"sent_at\":\"2026-11-18T16:50:00Z\",\"text\":\"Can we file the city permit renewal tomorrow morning?\"}}\n"
            ),
        )
        .unwrap();

        let paths = RuntimePaths {
            talent_root,
            apps_root,
            templates_dir,
        };
        let exec_ctx = ExecutionContext { journal };
        let prepared = prepare(
            json!({
                "name": "sense",
                "day": "20261118",
                "segment": "101600_300",
                "stream": "import.email",
            })
            .as_object()
            .unwrap()
            .clone(),
            &paths,
            &exec_ctx,
            PrepareMode::Preview,
        )
        .expect("prepare");
        assert!(
            prepared.config.get("skip_reason").is_none(),
            "short reply with subject/reply_to must not skip as no_input: {:?}",
            prepared.config.get("skip_reason")
        );
        assert_eq!(
            prepared.config.get("_sense_static"),
            Some(&Value::Bool(true))
        );
        let transcript = prepared.config["transcript"].as_str().unwrap();
        assert!(
            transcript.contains("Subject: Permit renewal"),
            "{transcript}"
        );
        assert!(transcript.contains("(cc Lee)"), "{transcript}");
        assert!(
            transcript.contains("Attachments: permit.pdf"),
            "{transcript}"
        );
        assert!(
            transcript.contains("Can we file the city permit renewal tomorrow morning?"),
            "{transcript}"
        );

        // A chat only the owner wrote in ends by saying who they wrote to.
        let stream = "import.linkedin_messages.0123456789ab";
        let dir = exec_ctx
            .journal
            .join("chronicle/20261118")
            .join(stream)
            .join("101600_300");
        fs::create_dir_all(&dir).unwrap();
        let ending = |writers: &[&str]| {
            let mut rows = format!("{}\n", json!({"people": ["Noor Hale"], "others": 1}));
            for name in writers {
                let row = json!({"start": "00:00:00", "speaker": name, "is_owner": *name == "You",
                    "text": "We met at the market, I liked your stall.", "source": "import"});
                rows.push_str(&format!("{row}\n"));
            }
            fs::write(dir.join("conversation_transcript.jsonl"), rows).unwrap();
            let request = json!({"name": "sense", "day": "20261118",
                "segment": "101600_300", "stream": stream});
            let request = request.as_object().unwrap().clone();
            let ready = prepare(request, &paths, &exec_ctx, PrepareMode::Preview).unwrap();
            ready.config["user_instruction"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let alone = ending(&["You"]);
        let (_, last) = alone.split_once(LINKEDIN_CHAT_RULE).unwrap();
        assert!(last.contains("by the owner to Noor Hale"), "{last}");
        assert!(ending(&["Noor Hale", "You"]).ends_with(LINKEDIN_CHAT_RULE));
    }

    #[test]
    fn shipped_conversation_talent_uses_facets_names_without_descriptions_across_prepare_paths() {
        let root = tempfile::tempdir().expect("root");
        let payload = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        let talent_root = root.path().join("talent");
        let journal = root.path().join("journal");
        for directory in [
            talent_root.clone(),
            root.path().join("apps"),
            journal.join("config"),
            journal.join("entities/ada"),
            journal.join("chronicle/20260101/090000_60"),
        ] {
            fs::create_dir_all(directory).expect("fixture directory");
        }
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"preferred":"Soleil"},"providers":{"active":{"provider":"local","model":"test"}}}"#,
        )
        .expect("journal config");
        solstone_core_facets::create_facet(&journal, "work", "Work", "Work", "", "", None)
            .expect("facet");
        let work_id =
            solstone_core_facets::observe_facet_write_identity(&journal, "work").expect("work id");
        fs::create_dir_all(journal.join("facets/work/entities/ada")).expect("link dir");
        fs::write(
            journal.join("entities/ada/entity.json"),
            r#"{"id":"ada","name":"Ada","type":"Person","aka":["A."]}"#,
        )
        .expect("entity");
        fs::write(
            journal.join("facets/work/entities/ada/entity.json"),
            r#"{"entity_id":"ada","description":"Stale facet biography that must not enter conversation."}"#,
        )
        .expect("link");
        fs::write(
            journal.join("chronicle/20260101/090000_60/audio.jsonl"),
            r#"{"start":"00:00:01","sentence_id":1,"speaker":1,"text":"Quick check-in on release timing."}"#,
        )
        .expect("audio");
        for entry in fs::read_dir(payload.join("talent")).expect("talents") {
            let path = entry.expect("talent").path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name == "conversation.md" || name.ends_with(".schema.json") {
                fs::copy(&path, talent_root.join(&name)).expect("talent copy");
            }
        }
        let paths = RuntimePaths {
            talent_root,
            apps_root: root.path().join("apps"),
            templates_dir: payload.join("think/templates"),
        };
        let exec_ctx = ExecutionContext { journal };

        // (a) Execution path (`day` + `facet: Some("work")` + `activity`).
        let execution = prepare(
            json!({
                "name": "conversation",
                "day": "20260101",
                "facet": "work",
                "span": ["090000_60"],
                "activity": {
                    "id": "social_090000_60",
                    "activity": "social",
                    "destination_id": work_id,
                    "segments": ["090000_60"]
                }
            })
            .as_object()
            .unwrap()
            .clone(),
            &paths,
            &exec_ctx,
            PrepareMode::Execute,
        )
        .expect("execute prepare");
        let exec_instr = execution.config["user_instruction"].as_str().unwrap();
        assert!(exec_instr.contains("## Facet Focus"), "{exec_instr}");
        assert!(
            exec_instr.contains("- **Person**: Ada (A.)"),
            "{exec_instr}"
        );
        assert!(
            !exec_instr.contains("Stale facet biography"),
            "{exec_instr}"
        );
        assert!(!exec_instr.contains("$facets_names"), "{exec_instr}");

        // (b) Focused preview path (no `day`, `facet: Some("work")`).
        let focused_preview = prepare(
            json!({"name": "conversation", "facet": "work"})
                .as_object()
                .unwrap()
                .clone(),
            &paths,
            &exec_ctx,
            PrepareMode::Preview,
        )
        .expect("focused preview");
        let focused_instr = focused_preview.config["user_instruction"].as_str().unwrap();
        assert!(focused_instr.contains("## Facet Focus"), "{focused_instr}");
        assert!(
            focused_instr.contains("- **Person**: Ada (A.)"),
            "{focused_instr}"
        );
        assert!(
            !focused_instr.contains("Stale facet biography"),
            "{focused_instr}"
        );
        assert!(!focused_instr.contains("$facets_names"), "{focused_instr}");

        // (c) Unfocused preview path (no `day`, `facet: None`).
        let unfocused_preview = prepare(
            json!({"name": "conversation"}).as_object().unwrap().clone(),
            &paths,
            &exec_ctx,
            PrepareMode::Preview,
        )
        .expect("unfocused preview");
        let unfocused_instr = unfocused_preview.config["user_instruction"]
            .as_str()
            .unwrap();
        assert!(
            unfocused_instr.contains("## Available Facets"),
            "{unfocused_instr}"
        );
        assert!(
            !unfocused_instr.contains("$facets_names"),
            "{unfocused_instr}"
        );
    }
}
