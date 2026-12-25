// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Sense says where it found each entity. A heard source must have been heard.
//!
//! The model picks `source` itself, and a name that was only on screen can come
//! back as `voice` or `transcript`. Rules, applied after generation:
//!
//! 0. A name the segment's input never says or shows is not in this segment,
//!    and is dropped. Sense also reads the owner's known entities in the facet
//!    list, and a name from there alone is the journal's memory, not something
//!    seen or heard now. The input must hold the name as written: the whole
//!    name, its words run together, one of its significant words, a 4+ letter
//!    part either way ("Homebrew" for `brew`), or its initials in capitals
//!    ("AN" for "Avery Nguyen"). Only what may have been heard gets leeway for
//!    speech recognition: a 5+ letter word of the name spelled close enough.
//!    The heard test below is too loose for this over a whole screen or
//!    terminal, where "been" would name Ben and "app" would name Apple.
//! 1. With no transcript in its input, nothing was heard: `voice` and
//!    `transcript` become `screen`, or `other` without screen input either.
//!    A `speaker_label` with screen input becomes `screen` too: a participant
//!    label with nothing heard is a name on a call's screen.
//! 2. With a transcript, a heard name that nothing else the model read says,
//!    but a screen input shows, becomes `screen`. The check leans toward heard:
//!    any significant word spelled close enough, accents folded, or the name's
//!    initials count, so a name speech recognition misspelled or shortened
//!    stays heard. Only what the owner saw counts as shown: screen descriptions,
//!    browser pages, window titles and protected-video notes. The owner's own name is
//!    left alone, because a recognized owner voice is labelled "You".
//! 3. One entry per name, type and source: repeats the first two rules
//!    create, or the model wrote, are dropped.
//!
//! 4. A `mentioned` name whose source is `screen` was only seen, so its role
//!    becomes `visible`, unless the input holds no screen at all, or a
//!    transcript in it says the name by the same lenient check: a name both
//!    said and shown stays `mentioned`. Attendees are left alone.
//!
//! After rule 0, nothing is dropped for being unheard; only its source and role change.

use crate::{JournalOwner, NamedActor, PreparedTalent};
use serde_json::Value;
use solstone_core_format::unspaced::is_unspaced_letter;
use std::collections::BTreeSet;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

const HEARD: [&str; 2] = ["voice", "transcript"];
const CLOSE_ENOUGH: f64 = 75.0;
const MIN_WORD: usize = 3;
const MIN_PART: usize = 4;
const MIN_MISHEARD: usize = 5;
const FILLER: [&str; 6] = ["the", "and", "for", "inc", "llc", "app"];

/// Publishing and reacting are observed actions. A facet description supplies
/// neither the author of the article nor evidence that the owner read the post.
fn ground_social_action(prepared: &PreparedTalent, journal: &Path, output: &mut Value) -> bool {
    let value = |key| prepared.config.get(key).and_then(Value::as_str);
    let (Some(day), Some(key), Some(stream)) = (value("day"), value("segment"), value("stream"))
    else {
        return false;
    };
    let Some((record, summary)) = observed_social_action(journal, day, key, stream) else {
        return false;
    };
    output["content_type"] = serde_json::json!("social");
    output["activity_summary"] = serde_json::json!(summary);
    for facet in output["facets"].as_array_mut().into_iter().flatten() {
        facet["activity"] = serde_json::json!(summary);
    }
    output["meeting_detected"] = Value::Bool(false);
    output["speakers"] = serde_json::json!([]);
    if matches!(record["kind"].as_str(), Some("like" | "repost")) {
        for field in ["quotes", "topics", "entities", "recommend"] {
            output[field] = serde_json::json!([]);
        }
    } else if let Some(topics) = output["topics"].as_array_mut() {
        let source = record["value"].to_string().to_lowercase();
        topics.retain(|topic| {
            topic
                .as_str()
                .is_some_and(|t| source.contains(&t.to_lowercase()))
        });
    }
    true
}

pub(crate) fn observed_social_action(
    journal: &Path,
    day: &str,
    segment: &str,
    stream: &str,
) -> Option<(Value, String)> {
    if !solstone_core_format::content::segment_items::social_source(stream) {
        return None;
    }
    let dir = solstone_core_segment::SegmentDir::resolve(journal, day, segment, stream).ok()?;
    let root = solstone_core_journal_io::JournalRoot::open(journal).ok()?;
    // The resolved segment path is canonical, so it is relative to the canonical
    // journal: a symlinked journal or a Windows verbatim path differs in spelling.
    let canonical = solstone_core_journal_io::realpath_non_strict(journal).ok()?;
    let relative = dir.path().strip_prefix(canonical).ok()?.join("social.json");
    let raw =
        solstone_core_journal_io::read_relative_file_bounded(&root, &relative, 2 * 1024 * 1024)
            .ok()??;
    let record: Value = serde_json::from_slice(&raw.bytes).ok()?;
    let locale = solstone_core_journal_config::read_output_language(journal)
        .unwrap_or(solstone_core_window_catalog::ENGLISH);
    let reacted = match stream {
        "import.facebook" => Some("journal.window.sources.facebook.activity.reaction"),
        "import.linkedin" => Some("journal.window.sources.linkedin.activity.reaction"),
        _ => None,
    };
    if let Some(reacted) = reacted {
        // Grounded as a like is: the action alone, with nothing read into it.
        return only_reactions(&record, reacted, locale)
            .map(|summary| (serde_json::json!({"kind": "like"}), summary));
    }
    let summary = social_action_text(&record, locale)?;
    Some((record, summary))
}

/// A window holding only reactions has nothing to interpret. Facebook's own
/// sentence says who reacted to what; without one, only that it happened.
fn only_reactions(window: &Value, reacted: &str, locale: &str) -> Option<String> {
    let records = window["records"].as_array().filter(|r| !r.is_empty())?;
    if !records.iter().all(|r| r["surface"] == "reaction") {
        return None;
    }
    let mut said: Vec<&str> = records
        .iter()
        .filter_map(|r| r["sentence"].as_str())
        .filter(|sentence| !sentence.is_empty())
        .collect();
    said.dedup();
    Some(if said.is_empty() {
        solstone_core_window_catalog::text(locale, reacted)
    } else {
        said.join(" ")
    })
}

fn social_action_text(record: &Value, locale: &str) -> Option<String> {
    use solstone_core_window_catalog::strings;
    let account = record["handle"].as_str().or(record["did"].as_str())?;
    let value = &record["value"];
    match record["kind"].as_str()? {
        kind @ ("like" | "repost") => {
            let uri = value["subject"]["uri"].as_str()?;
            let (subject, _) = uri.strip_prefix("at://")?.split_once('/')?;
            let message = if kind == "like" {
                "journal.window.sources.bluesky.activity.like"
            } else {
                "journal.window.sources.bluesky.activity.repost"
            };
            Some(strings(
                locale,
                message,
                [("account", account), ("subject", subject)],
            ))
        }
        "article" => {
            let title = value["title"].as_str()?;
            let writers: Vec<_> = value["contributors"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|c| matches!(c["role"].as_str(), Some("author" | "writer")))
                .filter_map(|c| c["displayName"].as_str().or(c["did"].as_str()))
                .collect();
            if writers.is_empty() {
                Some(strings(
                    locale,
                    "journal.window.sources.bluesky.activity.article",
                    [("account", account), ("title", title)],
                ))
            } else {
                Some(strings(
                    locale,
                    "journal.window.sources.bluesky.activity.credited.article",
                    [
                        ("account", account),
                        ("title", title),
                        ("writer", &writers.join(", ")),
                    ],
                ))
            }
        }
        _ => None,
    }
}

/// Ground and clean `output["speakers"]`: keep valid numbered speaker labels
/// (`Speaker N`) and grounded non-owner person names, dropping owner labels,
/// self-pronouns, generic placeholders, pure-filler tokens, ungrounded names,
/// non-strings, and case-insensitive duplicates.
fn ground_speakers(
    output: &mut Value,
    journal: &Path,
    written: Option<&Written>,
    heard: Option<&Heard>,
    owner: &mut Option<Option<JournalOwner>>,
) -> bool {
    let Some(speakers) = output.get_mut("speakers").and_then(Value::as_array_mut) else {
        return false;
    };
    let mut cleaned: Vec<Value> = Vec::with_capacity(speakers.len());
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for entry in speakers.iter() {
        let Some(raw) = entry.as_str() else {
            continue;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let folded = crate::fold_name(trimmed);
        if folded.is_empty() {
            continue;
        }
        let is_numbered = solstone_core_speaker_resolve::activity_reresolution::speaker_number(
            &trimmed.to_lowercase(),
        )
        .is_some();
        if !is_numbered {
            if solstone_core_entity::is_placeholder_name(trimmed)
                || crate::is_owner_self_pronoun(trimmed)
                || matches!(
                    folded.as_str(),
                    "owner"
                        | "the owner"
                        | "user"
                        | "the user"
                        | "your agent"
                        | "assistant"
                        | "ai assistant"
                )
            {
                continue;
            }
            let loaded = owner.get_or_insert_with(|| JournalOwner::load(journal).ok());
            if loaded.as_ref().is_some_and(|owner| {
                owner.actor(trimmed) != NamedActor::Other || owner.sounds_like(trimmed)
            }) {
                continue;
            }
            if let Some(written) = written
                && !speaker_grounded(trimmed, written, heard)
            {
                continue;
            }
        }
        if seen.insert(folded) {
            cleaned.push(Value::String(trimmed.to_owned()));
        }
    }
    if cleaned == *speakers {
        return false;
    }
    *speakers = cleaned;
    true
}

fn speaker_grounded(name: &str, written: &Written, heard: Option<&Heard>) -> bool {
    let name_words = words(name);
    if name_words.is_empty()
        || name_words
            .iter()
            .all(|word| FILLER.contains(&word.as_str()))
    {
        return false;
    }
    let has_significant = name_words
        .iter()
        .any(|word| word.chars().count() >= MIN_WORD && !FILLER.contains(&word.as_str()));
    if has_significant {
        written.names(name) || heard.is_some_and(|heard| heard.misheard(name))
    } else {
        let joined = name_words.concat();
        written.words.contains(&joined)
            || written.pairs.contains(&joined)
            || written
                .joined
                .contains(&format!(" {} ", name_words.join(" ")))
    }
}

/// The response with grounded entity sources and roles, or `None` when nothing changed.
pub(crate) fn ground(prepared: &PreparedTalent, journal: &Path, response: &str) -> Option<String> {
    if prepared.name != "sense" {
        return None;
    }
    let mut output = serde_json::from_str::<Value>(response).ok()?;
    let mut changed = ground_social_action(prepared, journal, &mut output);
    let is_static_sense = prepared
        .config
        .get("_sense_static")
        .and_then(Value::as_bool)
        == Some(true);
    let visual_static = prepared.topic_input_kinds.as_ref().is_some_and(|kinds| {
        kinds.contains(&solstone_core_format::content::AdmittedCategory::Photos)
            || kinds.contains(&solstone_core_format::content::AdmittedCategory::Screenshots)
    });
    if is_static_sense && let Some(root_obj) = output.as_object_mut() {
        for (key, default_val) in [
            ("meeting_detected", Value::Bool(false)),
            ("speakers", Value::Array(Vec::new())),
            ("recommend", Value::Array(Vec::new())),
            ("quotes", Value::Array(Vec::new())),
        ] {
            if !root_obj.contains_key(key) {
                root_obj.insert(key.to_owned(), default_val);
                changed = true;
            }
        }
    }
    changed |= dedup_facets_keep_highest(&mut output);
    let meeting_detected = output
        .get("meeting_detected")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let counts = prepared.config.get("source_counts");
    let transcripts = counts
        .and_then(|counts| counts.get("transcripts"))
        .and_then(Value::as_u64);
    // Evidence and the owner are read only when needed: the owner means
    // reading every entity. Either one missing changes nothing.
    let mut evidence: Option<Option<Evidence>> = None;
    let mut owner: Option<Option<JournalOwner>> = None;
    let transcript_input = prepared
        .config
        .get("transcript")
        .and_then(Value::as_str)
        .filter(|input| !input.trim().is_empty());
    let written = transcript_input.map(Written::new);
    let mut whole_heard: Option<Heard> = None;
    let has_entities = output.get("entities").is_some_and(Value::is_array);
    let has_speakers = output.get("speakers").is_some_and(Value::is_array);
    let needs_heard =
        transcript_input.is_some() && transcripts != Some(0) && (has_entities || has_speakers);
    if needs_heard
        && evidence
            .get_or_insert_with(|| Evidence::read(prepared))
            .is_none()
        && let Some(input) = transcript_input
    {
        whole_heard = Some(Heard::new(input));
    }
    let heard_ref = if transcripts == Some(0) {
        None
    } else if let Some(Some(ev)) = evidence.as_ref() {
        Some(&ev.heard)
    } else {
        whole_heard.as_ref()
    };

    changed |= ground_speakers(
        &mut output,
        journal,
        written.as_ref(),
        heard_ref,
        &mut owner,
    );

    let Some(entities) = output.get_mut("entities").and_then(Value::as_array_mut) else {
        return changed.then(|| output.to_string());
    };
    if is_static_sense {
        for entity in entities.iter_mut() {
            if let Some(row) = entity.as_object_mut()
                && !row.contains_key("source")
            {
                let default_source = if visual_static {
                    "screen"
                } else {
                    "transcript"
                };
                row.insert(
                    "source".to_owned(),
                    Value::String(default_source.to_owned()),
                );
                if visual_static && row.get("role").and_then(Value::as_str) == Some("mentioned") {
                    row.insert("role".to_owned(), Value::String("visible".to_owned()));
                }
                changed = true;
            }
        }
    }
    // A row with no name, or a Person named only by a label such as
    // "Unknown Person 1" or "Speaker 2", names no one.
    let before_unnamed = entities.len();
    entities.retain(|entity| {
        let Some(row) = entity.as_object() else {
            return true;
        };
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let is_person = row
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(|kind| kind.eq_ignore_ascii_case("person"));
        !name.is_empty() && !(is_person && unnamed_person(name))
    });
    changed |= entities.len() != before_unnamed;
    if let Some(written) = written.as_ref() {
        let before = entities.len();
        entities.retain(|entity| {
            let name = entity
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            written.names(name) || heard_ref.is_some_and(|heard| heard.misheard(name))
        });
        changed |= entities.len() != before;
    }
    // The journal owner is in every segment and is never listed as an entity.
    let before_owner = entities.len();
    entities.retain(|entity| {
        let Some(row) = entity.as_object() else {
            return true;
        };
        if !row
            .get("type")
            .and_then(Value::as_str)
            .is_some_and(|kind| kind.eq_ignore_ascii_case("person"))
        {
            return true;
        }
        let name = row.get("name").and_then(Value::as_str).unwrap_or_default();
        let loaded = owner.get_or_insert_with(|| JournalOwner::load(journal).ok());
        !loaded
            .as_ref()
            .is_some_and(|owner| owner.actor(name) == NamedActor::Owner || owner.sounds_like(name))
    });
    changed |= entities.len() != before_owner;

    // `role: attendee` is valid only for Person entities in a detected meeting.
    for entity in entities.iter_mut() {
        let Some(row) = entity.as_object_mut() else {
            continue;
        };
        if row.get("role").and_then(Value::as_str) == Some("attendee") {
            let is_person = row
                .get("type")
                .and_then(Value::as_str)
                .is_some_and(|kind| kind.eq_ignore_ascii_case("person"));
            if !meeting_detected || !is_person {
                row.insert("role".to_owned(), Value::String("mentioned".to_owned()));
                changed = true;
            }
        }
    }

    let Some(transcripts) = transcripts else {
        return changed.then(|| output.to_string());
    };
    let percepts = counts
        .and_then(|counts| counts.get("percepts"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    for entity in entities.iter_mut() {
        let Some(row) = entity.as_object_mut() else {
            continue;
        };
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if transcripts == 0
            && percepts > 0
            && row.get("source").and_then(Value::as_str) == Some("speaker_label")
        {
            row.insert("source".to_owned(), Value::String("screen".to_owned()));
            changed = true;
        }
        // A name only the shown inputs hold, filed under `other` (a camera
        // view, say), was seen.
        if transcripts > 0
            && row.get("role").and_then(Value::as_str) == Some("mentioned")
            && row.get("source").and_then(Value::as_str) == Some("other")
            && evidence
                .get_or_insert_with(|| Evidence::read(prepared))
                .as_ref()
                .is_some_and(|evidence| evidence.was_shown(&name) && !evidence.was_heard(&name))
        {
            row.insert("source".to_owned(), Value::String("screen".to_owned()));
            row.insert("role".to_owned(), Value::String("visible".to_owned()));
            changed = true;
            continue;
        }
        if !row
            .get("source")
            .and_then(Value::as_str)
            .is_some_and(|source| HEARD.contains(&source))
        {
            if seen_only(row)
                && if transcripts == 0 {
                    percepts > 0
                } else {
                    evidence
                        .get_or_insert_with(|| Evidence::read(prepared))
                        .as_ref()
                        .is_some_and(|evidence| {
                            !evidence.shown.is_empty() && !evidence.was_heard(&name)
                        })
                }
            {
                row.insert("role".to_owned(), Value::String("visible".to_owned()));
                changed = true;
            }
            continue;
        }
        let grounded = if transcripts == 0 {
            Some(if percepts > 0 { "screen" } else { "other" })
        } else {
            evidence
                .get_or_insert_with(|| Evidence::read(prepared))
                .as_ref()
                .filter(|evidence| !evidence.was_heard(&name) && evidence.was_shown(&name))
                .map(|_| "screen")
        };
        if let Some(source) = grounded {
            row.insert("source".to_owned(), Value::String(source.to_owned()));
            if seen_only(row) {
                row.insert("role".to_owned(), Value::String("visible".to_owned()));
            }
            changed = true;
        }
    }
    let mut seen = BTreeSet::new();
    let before = entities.len();
    entities.retain(|entity| {
        let field = |key| entity.get(key).and_then(Value::as_str).unwrap_or_default();
        seen.insert((
            crate::fold_name(field("name")),
            field("type").to_owned(),
            field("source").to_owned(),
        ))
    });
    changed |= entities.len() != before;
    changed.then(|| output.to_string())
}

/// Deduplicate `facets[]` by facet slug preserving first-seen order and keeping
/// the highest level (`high` > `medium` > `low`) when the model repeats a slug.
fn dedup_facets_keep_highest(output: &mut Value) -> bool {
    let Some(facets) = output.get_mut("facets").and_then(Value::as_array_mut) else {
        return false;
    };
    if facets.len() <= 1 {
        return false;
    }
    let level_rank = |entry: &Value| -> u8 {
        match entry.get("level").and_then(Value::as_str) {
            Some("high") => 3,
            Some("medium") => 2,
            Some("low") => 1,
            _ => 0,
        }
    };
    let mut kept: Vec<Value> = Vec::with_capacity(facets.len());
    let mut positions: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut changed = false;
    for entry in facets.drain(..) {
        if let Some(slug) = entry
            .get("facet")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Some(&idx) = positions.get(slug) {
                changed = true;
                if level_rank(&entry) > level_rank(&kept[idx]) {
                    kept[idx] = entry;
                }
            } else {
                positions.insert(slug.to_owned(), kept.len());
                kept.push(entry);
            }
        } else {
            kept.push(entry);
        }
    }
    *facets = kept;
    changed
}

/// A Person label for someone the input never named: the journal's own
/// placeholders ("Speaker 2", "Unknown"), plus the ones a model writes for
/// someone it only described ("Unknown Person 1", "Person 2").
pub(crate) fn unnamed_person(name: &str) -> bool {
    if solstone_core_entity::is_placeholder_name_or_slug(name) {
        return true;
    }
    let slug = solstone_core_entity_matching::entity_slug(name).replace('_', " ");
    let rest = match slug.as_str() {
        "person" | "unknown person" => return true,
        _ => match slug
            .strip_prefix("unknown person ")
            .or_else(|| slug.strip_prefix("person "))
        {
            Some(rest) => rest,
            None => return false,
        },
    };
    (!rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
        || (rest.len() == 1 && rest.chars().all(|c| c.is_ascii_lowercase()))
}

/// A `mentioned` row from the screen.
fn seen_only(row: &serde_json::Map<String, Value>) -> bool {
    let field = |key| row.get(key).and_then(Value::as_str).unwrap_or_default();
    field("role") == "mentioned" && field("source") == "screen"
}

/// What the model read, split into what the owner saw and everything else.
struct Evidence {
    heard: Heard,
    shown: String,
}

/// Text that was heard, and the lenient test of whether a name was said in it.
pub(crate) struct Heard {
    text: String,
    words: BTreeSet<String>,
}

impl Heard {
    pub(crate) fn new(text: &str) -> Self {
        let heard = words(text);
        let mut words = heard.iter().cloned().collect::<BTreeSet<_>>();
        words.extend(heard.windows(2).map(|pair| pair.concat()));
        Self {
            text: heard.concat(),
            words,
        }
    }

    /// The check leans toward heard: the whole name, its initials, or any
    /// significant word spelled close enough, accents folded.
    pub(crate) fn said(&self, name: &str) -> bool {
        let name_words = words(name);
        let significant = name_words
            .iter()
            .filter(|word| word.chars().count() >= MIN_WORD && !FILLER.contains(&word.as_str()))
            .collect::<Vec<_>>();
        if significant.is_empty() || self.text.contains(&name_words.concat()) {
            return true;
        }
        let initials = name_words
            .iter()
            .filter_map(|word| word.chars().next())
            .collect::<String>();
        if name_words.len() > 1 && self.words.contains(&initials) {
            return true;
        }
        significant.into_iter().any(|word| {
            let length = word.chars().count();
            self.words.contains(word)
                || self.words.iter().any(|heard| {
                    // Two lengths this far apart cannot score close enough.
                    let other = heard.chars().count();
                    2.0 * length.min(other) as f64 * 100.0 >= CLOSE_ENOUGH * (length + other) as f64
                        && solstone_core_entity_matching::token_sort_ratio(word, heard)
                            >= CLOSE_ENOUGH
                })
        })
    }
}

impl Heard {
    /// Rule 0's leeway for speech recognition: a 5+ letter significant word of
    /// the name spelled close enough to a word that may have been heard.
    fn misheard(&self, name: &str) -> bool {
        words(name)
            .iter()
            .filter(|word| word.chars().count() >= MIN_MISHEARD && !FILLER.contains(&word.as_str()))
            .any(|word| self.close(word))
    }

    fn close(&self, word: &str) -> bool {
        let length = word.chars().count();
        self.words.contains(word)
            || self.words.iter().any(|heard| {
                // Two lengths this far apart cannot score close enough.
                let other = heard.chars().count();
                2.0 * length.min(other) as f64 * 100.0 >= CLOSE_ENOUGH * (length + other) as f64
                    && solstone_core_entity_matching::token_sort_ratio(word, heard) >= CLOSE_ENOUGH
            })
    }
}

/// Whether a word of the segment is `word`, or holds it where a word can end
/// unmarked: beside a letter of a script written without spaces, or before the
/// ending Korean puts on a name. "been" is not Ben.
fn written_in(seen: &str, word: &str) -> bool {
    // Both are in their parts here: a Korean syllable counts as one letter, and
    // begins with one of these.
    let begins_syllable = |c: char| matches!(c, '\u{1100}'..='\u{115e}');
    seen == word
        || word.nfc().count() >= MIN_WORD
            && seen.match_indices(word).any(|(at, found)| {
                let before = seen[..at].chars().next_back();
                let after = seen[at + found.len()..].chars().next();
                before
                    .is_none_or(|c| is_unspaced_letter(c) || found.starts_with(is_unspaced_letter))
                    && after.is_none_or(|c| {
                        is_unspaced_letter(c)
                            || begins_syllable(c)
                            || found.ends_with(is_unspaced_letter)
                    })
            })
}

/// Rule 0's test of whether the input holds a name as written.
struct Written {
    /// Every word.
    words: BTreeSet<String>,
    /// Every two neighbouring words run together ("red hat" → "redhat").
    pairs: BTreeSet<String>,
    /// The words in order, space-separated and space-bounded.
    joined: String,
    /// Words written in capitals, lowercased: where initials stand for a name.
    capitals: BTreeSet<String>,
}

impl Written {
    fn new(text: &str) -> Self {
        let all = words(text);
        let capitals = folded(text)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| word.chars().count() >= 2 && word.chars().all(char::is_uppercase))
            .map(str::to_lowercase)
            .collect();
        Self {
            words: all.iter().cloned().collect(),
            pairs: all.windows(2).map(|pair| pair.concat()).collect(),
            joined: format!(" {} ", all.join(" ")),
            capitals,
        }
    }

    fn names(&self, name: &str) -> bool {
        let name_words = words(name);
        let significant = name_words
            .iter()
            .filter(|word| word.chars().count() >= MIN_WORD && !FILLER.contains(&word.as_str()))
            .collect::<Vec<_>>();
        if significant.is_empty()
            || self.words.contains(&name_words.concat())
            || self.pairs.contains(&name_words.concat())
            || self.joined.contains(&format!(" {} ", name_words.join(" ")))
            || significant
                .iter()
                .any(|word| self.words.iter().any(|seen| written_in(seen, word)))
        {
            return true;
        }
        let initials = name_words
            .iter()
            .filter_map(|word| word.chars().next())
            .collect::<String>();
        (name_words.len() > 1 && self.capitals.contains(&initials))
            || name_words
                .iter()
                .filter(|word| word.chars().count() >= MIN_PART)
                .any(|word| {
                    self.words.iter().any(|seen| {
                        seen.chars().count() >= MIN_PART
                            && (word.contains(seen.as_str()) || seen.contains(word.as_str()))
                    })
                })
    }
}

impl Evidence {
    /// Shown text is every seen input, cut from the input at its rendered
    /// range. Everything else the model read counts as heard, unsourced and
    /// unrecognized inputs included, so an input the runtime cannot classify
    /// never makes a name look unheard.
    fn read(prepared: &PreparedTalent) -> Option<Self> {
        let input = prepared.config.get("transcript")?.as_str()?;
        let shift = if input.starts_with(crate::prepare::SPARSE_INPUT_NOTE) {
            crate::prepare::SPARSE_INPUT_NOTE.len()
        } else {
            0
        };
        let mut cuts = Vec::new();
        let mut shown = Vec::new();
        for source in prepared.entry_sources.iter().flatten() {
            let glow_frame = source.file.ends_with(".gtext")
                && source.records.first().is_some_and(|header| {
                    header
                        .get("raw")
                        .and_then(Value::as_str)
                        .is_some_and(|raw| raw.ends_with(".gframe"))
                });
            if !glow_frame && !solstone_core_transcripts::is_seen_input(&source.file) {
                continue;
            }
            let range = source.rendered_range.start.saturating_add(shift)
                ..source.rendered_range.end.saturating_add(shift);
            if input.get(range.clone()).is_some() {
                shown.extend(source.chunks.iter().flat_map(|(chunk, _)| words(chunk)));
                cuts.push(range);
            }
        }
        cuts.sort_by_key(|range| range.start);
        let mut rest = String::with_capacity(input.len());
        let mut at = 0;
        for range in cuts {
            if range.start >= at {
                rest.push_str(&input[at..range.start]);
                rest.push('\n');
                at = range.end;
            }
        }
        rest.push_str(&input[at..]);
        Some(Self {
            heard: Heard::new(&rest),
            shown: shown.concat(),
        })
    }

    fn was_heard(&self, name: &str) -> bool {
        self.heard.said(name)
    }

    fn was_shown(&self, name: &str) -> bool {
        let name = words(name).concat();
        !name.is_empty() && self.shown.contains(&name)
    }
}

/// Text with accents folded, case kept.
fn folded(text: &str) -> String {
    text.nfkd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .collect()
}

/// Lowercase words with accents folded, so "José" and "Jose" are one word.
pub(crate) fn words(text: &str) -> Vec<String> {
    folded(text)
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Map, json};
    use solstone_core_transcripts::EntrySource;

    fn source(file: &str, lines: &[&str]) -> (Option<EntrySource>, &'static str) {
        (
            Some(EntrySource {
                conversation_medium: None,
                path: file.into(),
                sha256: "fixture".into(),
                rendered_range: 0..0,
                stream: None,
                file: file.into(),
                records: Vec::new(),
                unparsed_lines: 0,
                chunks: lines
                    .iter()
                    .map(|line| ((*line).to_owned(), Map::new()))
                    .collect(),
                chunk_offsets: Vec::new(),
                voice_named: BTreeSet::new(),
            }),
            "",
        )
    }

    /// A Sense input assembled from `sources`; a `None` source renders `text`.
    fn sense(
        transcripts: usize,
        percepts: usize,
        sources: Vec<(Option<EntrySource>, &str)>,
    ) -> PreparedTalent {
        let mut sources = sources;
        let mut transcript = String::new();
        for (source, text) in &mut sources {
            transcript.push_str("### next\n");
            let body = match source {
                Some(source) => source
                    .chunks
                    .iter()
                    .map(|(chunk, _)| chunk.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
                None => (*text).to_owned(),
            };
            if let Some(source) = source {
                source.rendered_range = transcript.len()..transcript.len() + body.len();
            }
            transcript.push_str(&body);
            transcript.push('\n');
        }
        let mut prepared = PreparedTalent::new(
            "sense".into(),
            json!({"transcript":transcript,"source_counts":{"transcripts":transcripts,"percepts":percepts,"talents":0}})
                .as_object()
                .unwrap()
                .clone(),
        );
        prepared.entry_sources = sources.into_iter().map(|(source, _)| source).collect();
        prepared
    }

    /// A journal with an empty entity store, so the owner loads.
    fn journal() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(journal.path().join("entities")).unwrap();
        journal
    }

    fn entity(name: &str, kind: &str, source: &str) -> Value {
        json!({"type":kind,"name":name,"role":"mentioned","source":source,"level":"low","context":"came up"})
    }

    fn grounded(prepared: &PreparedTalent, entities: Vec<Value>) -> Vec<(String, String)> {
        let journal = journal();
        let response = json!({"density":"active","entities":entities}).to_string();
        let output = ground(prepared, journal.path(), &response).unwrap_or(response);
        serde_json::from_str::<Value>(&output).unwrap()["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["name"].as_str().unwrap().into(),
                    e["source"].as_str().unwrap().into(),
                )
            })
            .collect()
    }

    fn pairs(rows: &[(&str, &str)]) -> Vec<(String, String)> {
        rows.iter()
            .map(|(a, b)| ((*a).into(), (*b).into()))
            .collect()
    }

    #[test]
    fn a_name_only_in_the_facet_list_is_not_in_the_segment() {
        // The owner's journal knows a film from an earlier week. Sense reads it in
        // the facet list, but this terminal segment never shows it.
        let terminal = sense(
            0,
            1,
            vec![source(
                "tmux_0_screen.jsonl",
                &[
                    "~/src/harborlight $ cargo test parse",
                    "test result: ok. 2 passed",
                ],
            )],
        );
        assert_eq!(
            grounded(
                &terminal,
                vec![
                    entity("Dogma", "Project", "screen"),
                    entity("Kevin Smith", "Person", "transcript"),
                    entity("harborlight", "Project", "screen"),
                ]
            ),
            pairs(&[("harborlight", "screen")])
        );
        let speech = sense(
            1,
            0,
            vec![(None, "Speaker 1: the tide table parser is fixed now")],
        );
        assert_eq!(
            grounded(&speech, vec![entity("Dogma", "Project", "voice")]),
            pairs(&[])
        );
    }

    #[test]
    fn a_name_the_model_spelled_out_from_the_segment_stays() {
        let terminal = sense(
            0,
            1,
            vec![source(
                "tmux_0_screen.jsonl",
                &[
                    "~ $ brew upgrade",
                    "notes: rewatch with Sam, ask AN about the deck",
                ],
            )],
        );
        assert_eq!(
            grounded(
                &terminal,
                vec![
                    entity("Homebrew", "Tool", "screen"),
                    entity("Sam Ortiz", "Person", "screen"),
                    entity("Avery Nguyen", "Person", "screen"),
                ]
            ),
            pairs(&[
                ("Homebrew", "screen"),
                ("Sam Ortiz", "screen"),
                ("Avery Nguyen", "screen")
            ])
        );
    }

    #[test]
    fn a_short_name_in_unspaced_writing_is_in_the_segment() {
        for (line, name) in [
            ("今天王小明来了", "王小明"),
            ("昨日は佐々木さんと話した", "佐々木"),
            ("今天Ben来了", "Ben"),
            ("오늘 Kim이 왔다", "Kim"),
            ("김서연이 왔다", "김서연"),
            ("ဒီနေ့ကိုအောင်လာတယ်", "ကိုအောင်"),
        ] {
            let terminal = sense(0, 1, vec![source("tmux_0_screen.jsonl", &[line])]);
            assert_eq!(
                grounded(&terminal, vec![entity(name, "Person", "screen")]),
                pairs(&[(name, "screen")]),
                "{name} in {line}"
            );
        }
        // A name inside another word, or in a run of digits, is still not in it.
        for (line, name) in [
            ("오늘 김치를 먹었다", "김 서연"),
            ("महासागर देखा", "सागर"),
            ("विकिरण का स्तर", "किरण"),
            ("వికిరణం స్థాయి", "కిరణ్"),
            ("commit 4ada1f2 landed", "Ada"),
            ("今天Bens来了", "Ben"),
        ] {
            let terminal = sense(0, 1, vec![source("tmux_0_screen.jsonl", &[line])]);
            assert_eq!(
                grounded(&terminal, vec![entity(name, "Person", "screen")]),
                pairs(&[]),
                "{name} in {line}"
            );
        }
        // A different name is still not in it.
        let terminal = sense(
            0,
            1,
            vec![source("tmux_0_screen.jsonl", &["今天王小明来了"])],
        );
        assert_eq!(
            grounded(&terminal, vec![entity("李小红", "Person", "screen")]),
            pairs(&[])
        );
    }

    #[test]
    fn a_name_near_a_common_word_is_not_in_the_segment() {
        // Roster names a busy terminal only comes close to: "been", "read",
        // "app" and "is" are not Ben, Red Hat, Apple or Ian Smith.
        let terminal = sense(
            0,
            1,
            vec![source(
                "tmux_0_screen.jsonl",
                &[
                    "warning: this crate has been yanked; read the notes in the app config",
                    "Is it fixed? see map pleasant.toml",
                ],
            )],
        );
        assert_eq!(
            grounded(
                &terminal,
                vec![
                    entity("Ben Affleck", "Person", "screen"),
                    entity("Red Hat", "Company", "screen"),
                    entity("Apple", "Company", "screen"),
                    entity("Ian Smith", "Person", "screen"),
                ]
            ),
            pairs(&[])
        );
        // Speech keeps its leeway for a longer misheard word, and only that.
        let speech = sense(
            1,
            0,
            vec![source(
                "audio.jsonl",
                &["[09:00:01] Speaker 1: Kubernets has been down since the read replica"],
            )],
        );
        assert_eq!(
            grounded(
                &speech,
                vec![
                    entity("Kubernetes", "Tool", "transcript"),
                    entity("Ben Affleck", "Person", "transcript"),
                    entity("Red Hat", "Company", "transcript"),
                ]
            ),
            pairs(&[("Kubernetes", "transcript")])
        );
    }

    #[test]
    fn a_segment_without_a_transcript_hears_no_one() {
        let screen = sense(
            0,
            1,
            vec![source(
                "tmux_1_screen.jsonl",
                &["Ada Lovelace reviewed the LyricWhiz paper with Grace Hopper"],
            )],
        );
        assert_eq!(
            grounded(
                &screen,
                vec![
                    entity("Ada Lovelace", "Person", "voice"),
                    entity("LyricWhiz", "Project", "transcript"),
                    entity("Grace Hopper", "Person", "speaker_label"),
                ]
            ),
            pairs(&[
                ("Ada Lovelace", "screen"),
                ("LyricWhiz", "screen"),
                ("Grace Hopper", "screen")
            ])
        );
        let nothing = sense(0, 0, Vec::new());
        assert_eq!(
            grounded(
                &nothing,
                vec![
                    entity("Ada Lovelace", "Person", "voice"),
                    entity("Grace Hopper", "Person", "speaker_label"),
                ]
            ),
            pairs(&[("Ada Lovelace", "other"), ("Grace Hopper", "speaker_label")])
        );
    }

    #[test]
    fn a_call_on_screen_with_nothing_heard_keeps_its_attendees_seen() {
        // A phone screen recording of a video call, with no audio: the names
        // on the call's tiles are attendees, read from the screen.
        let call = sense(0, 1, vec![source("screen.jsonl", &["Aaron Daniel jc"])]);
        let journal = journal();
        let response = json!({"meeting_detected":true,"entities":[
            {"type":"Person","name":"Aaron","role":"attendee","source":"speaker_label","level":"high","context":"on a tile"}
        ]})
        .to_string();
        let output = ground(&call, journal.path(), &response).expect("grounded");
        let row = &serde_json::from_str::<Value>(&output).unwrap()["entities"][0];
        assert_eq!(
            (row["role"].as_str(), row["source"].as_str()),
            (Some("attendee"), Some("screen"))
        );

        // With a transcript, a speaker label may be the transcript's own.
        let heard = sense(1, 1, vec![(None, "Aaron: hi all")]);
        assert_eq!(
            grounded(&heard, vec![entity("Aaron", "Person", "speaker_label")]),
            pairs(&[("Aaron", "speaker_label")])
        );
    }

    #[test]
    fn a_name_only_on_screen_is_not_heard_and_appears_once() {
        // The reported shape: one screen name written three times, three ways.
        let prepared = sense(
            1,
            1,
            vec![
                source(
                    "audio.jsonl",
                    &["[22:05:01] Speaker 1: let's look at the lyrics results"],
                ),
                source(
                    "display_1_screen.jsonl",
                    &["Assistant: LyricWhiz aligns lyrics to audio"],
                ),
            ],
        );
        assert_eq!(
            grounded(
                &prepared,
                vec![
                    entity("LyricWhiz", "Project", "screen"),
                    entity("LyricWhiz", "Project", "transcript"),
                    entity("LyricWhiz", "Project", "voice"),
                ]
            ),
            pairs(&[("LyricWhiz", "screen")])
        );
    }

    #[test]
    fn names_that_were_said_keep_their_heard_source() {
        let prepared = sense(
            1,
            1,
            vec![
                source(
                    "audio.jsonl",
                    &[
                        "[09:00:01] Speaker 1: I asked Maya about the soul stone release",
                        "[09:00:04] Ada Lovelace: and Kubernets is down again",
                    ],
                ),
                source(
                    "display_1_screen.jsonl",
                    &["Maya Chen · Solstone · Kubernetes · Ada Lovelace · Priya Patel"],
                ),
            ],
        );
        assert_eq!(
            grounded(
                &prepared,
                vec![
                    entity("Maya Chen", "Person", "voice"),
                    entity("Solstone", "Project", "voice"),
                    entity("Kubernetes", "Tool", "transcript"),
                    entity("Ada Lovelace", "Person", "voice"),
                    entity("Priya Patel", "Person", "voice"),
                ]
            ),
            pairs(&[
                ("Maya Chen", "voice"),
                ("Solstone", "voice"),
                ("Kubernetes", "transcript"),
                ("Ada Lovelace", "voice"),
                ("Priya Patel", "screen"),
            ])
        );
    }

    #[test]
    fn screen_text_that_repeats_a_spoken_word_leaves_the_speech_heard() {
        let prepared = sense(
            1,
            1,
            vec![
                source("audio.jsonl", &["[09:00:01] Speaker 1: Maya"]),
                source("display_1_screen.jsonl", &["Maya"]),
            ],
        );
        assert_eq!(
            grounded(&prepared, vec![entity("Maya", "Person", "voice")]),
            pairs(&[("Maya", "voice")])
        );
    }

    #[test]
    fn any_input_that_is_not_a_screen_counts_as_heard() {
        // A recording transcribed under its own name, found by its header.
        let prepared = sense(
            1,
            1,
            vec![
                source(
                    "meeting.jsonl",
                    &["[09:00:01] Speaker 1: Priya Patel joined"],
                ),
                source("display_1_screen.jsonl", &["Priya Patel · Calendar"]),
            ],
        );
        assert_eq!(
            grounded(&prepared, vec![entity("Priya Patel", "Person", "voice")]),
            pairs(&[("Priya Patel", "voice")])
        );
    }

    #[test]
    fn accents_initials_and_short_names_stay_heard() {
        let prepared = sense(
            1,
            1,
            vec![
                source(
                    "audio.jsonl",
                    &["[09:00:01] Speaker 1: Jose and AN said Steven would call"],
                ),
                source(
                    "display_1_screen.jsonl",
                    &["José · Avery Nguyen · Bo Li · Stephen Hale · Grace Hopper"],
                ),
            ],
        );
        assert_eq!(
            grounded(
                &prepared,
                vec![
                    entity("José", "Person", "voice"),
                    entity("Avery Nguyen", "Person", "voice"),
                    entity("Bo Li", "Person", "voice"),
                    entity("Stephen Hale", "Person", "voice"),
                    entity("Grace Hopper", "Person", "voice"),
                ]
            ),
            pairs(&[
                ("José", "voice"),
                ("Avery Nguyen", "voice"),
                ("Bo Li", "voice"),
                ("Stephen Hale", "voice"),
                ("Grace Hopper", "screen"),
            ])
        );
    }

    #[test]
    fn repeats_are_the_same_name_not_the_same_letters() {
        let prepared = sense(
            0,
            1,
            vec![source("display_1_screen.jsonl", &["C · C++ · C#"])],
        );
        assert_eq!(
            grounded(
                &prepared,
                vec![
                    entity("C", "Tool", "screen"),
                    entity("C++", "Tool", "screen"),
                    entity("C#", "Tool", "voice"),
                    entity("c ", "Tool", "screen"),
                ]
            ),
            pairs(&[("C", "screen"), ("C++", "screen"), ("C#", "screen")])
        );
    }

    #[test]
    fn a_name_neither_heard_nor_shown_is_not_in_the_segment() {
        let prepared = sense(
            1,
            1,
            vec![
                source("audio.jsonl", &["[09:00:01] Speaker 1: the pump is fixed"]),
                source("display_1_screen.jsonl", &["Irrigation dashboard"]),
            ],
        );
        let journal = journal();
        let response = json!({"entities":[entity("Maya Chen", "Person", "voice")]}).to_string();
        assert_eq!(
            ground(&prepared, journal.path(), &response).as_deref(),
            Some(r#"{"entities":[]}"#)
        );
    }

    #[test]
    fn an_unsourced_input_counts_as_heard_and_never_hides_the_screen() {
        // Browser and desktop-activity inputs carry no typed source: what they
        // say may have been heard, and a name on screen beside them is still shown.
        let prepared = sense(
            1,
            2,
            vec![
                source(
                    "audio.jsonl",
                    &["[22:05:01] Speaker 1: let's compare the results"],
                ),
                (None, "Window: Ada Lovelace notes"),
                source(
                    "display_1_screen.jsonl",
                    &["Ada Lovelace · LyricWhiz · Grace Hopper"],
                ),
            ],
        );
        assert_eq!(
            grounded(
                &prepared,
                vec![
                    entity("Ada Lovelace", "Person", "voice"),
                    entity("LyricWhiz", "Project", "voice"),
                ]
            ),
            pairs(&[("Ada Lovelace", "voice"), ("LyricWhiz", "screen")])
        );
        let journal = journal();
        let mut unread = prepared.clone();
        unread.config.remove("transcript");
        let response = json!({"entities":[entity("LyricWhiz", "Project", "voice")]}).to_string();
        assert_eq!(ground(&unread, journal.path(), &response), None);
    }

    #[test]
    fn the_owners_self_entries_are_dropped_while_others_ground() {
        let journal = journal();
        let owner = journal.path().join("config");
        std::fs::create_dir_all(&owner).unwrap();
        std::fs::write(
            owner.join("journal.json"),
            r#"{"identity":{"name":"Avery Nguyen"}}"#,
        )
        .unwrap();
        let prepared = sense(
            1,
            1,
            vec![
                source("audio.jsonl", &["[09:00:01] You: I'll send it tonight"]),
                source(
                    "display_1_screen.jsonl",
                    &["Avery Nguyen · Inbox · Priya Patel"],
                ),
            ],
        );
        let response = json!({"entities":[
            entity("Avery Nguyen", "Person", "voice"),
            entity("Priya Patel", "Person", "voice"),
            entity("Avery N", "Person", "voice"),
        ]})
        .to_string();
        let output: Value =
            serde_json::from_str(&ground(&prepared, journal.path(), &response).unwrap()).unwrap();
        let names = output["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e["name"].as_str().unwrap(), e["source"].as_str().unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(names, vec![("Priya Patel", "screen")]);
    }
    fn roles(prepared: &PreparedTalent, entities: Vec<Value>) -> Vec<(String, String, String)> {
        roles_with_meeting(prepared, true, entities)
    }

    fn roles_with_meeting(
        prepared: &PreparedTalent,
        meeting_detected: bool,
        entities: Vec<Value>,
    ) -> Vec<(String, String, String)> {
        let journal = journal();
        let response = json!({
            "density":"active",
            "meeting_detected":meeting_detected,
            "entities":entities
        })
        .to_string();
        let output = ground(prepared, journal.path(), &response).unwrap_or(response);
        serde_json::from_str::<Value>(&output).unwrap()["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["name"].as_str().unwrap().into(),
                    e["role"].as_str().unwrap().into(),
                    e["source"].as_str().unwrap().into(),
                )
            })
            .collect()
    }

    fn with_role(name: &str, role: &str, source: &str) -> Value {
        json!({"type":"Person","name":name,"role":role,"source":source,"level":"low","context":"came up"})
    }

    fn triples(rows: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
        rows.iter()
            .map(|(a, b, c)| ((*a).into(), (*b).into(), (*c).into()))
            .collect()
    }

    #[test]
    fn a_name_only_on_screen_is_visible_not_mentioned() {
        // #404 case 2: paper authors from an on-screen literature search.
        let terminal = sense(
            0,
            1,
            vec![source(
                "tmux_1_screen.jsonl",
                &["Cifka and Suda, 2024", "call: Grace Hopper"],
            )],
        );
        assert_eq!(
            roles(
                &terminal,
                vec![
                    with_role("Cifka", "mentioned", "voice"),
                    with_role("Suda", "mentioned", "screen"),
                    with_role("Grace Hopper", "attendee", "speaker_label"),
                ]
            ),
            triples(&[
                ("Cifka", "visible", "screen"),
                ("Suda", "visible", "screen"),
                ("Grace Hopper", "attendee", "screen"),
            ])
        );
    }

    #[test]
    fn glow_camera_only_name_is_visible_even_beside_spoken_names() {
        let mut frame = source("glow-1.gtext", &["Ada Lovelace and Cifka"]);
        frame
            .0
            .as_mut()
            .unwrap()
            .records
            .push(json!({"raw":"glow-1.gframe"}).as_object().unwrap().clone());
        let mixed = sense(
            1,
            1,
            vec![(None, "[glow owner spoke] Ada sent the draft"), frame],
        );
        assert_eq!(
            roles(
                &mixed,
                vec![
                    with_role("Ada Lovelace", "mentioned", "voice"),
                    with_role("Cifka", "mentioned", "voice")
                ]
            ),
            triples(&[
                ("Ada Lovelace", "mentioned", "voice"),
                ("Cifka", "visible", "screen")
            ])
        );
    }

    #[test]
    fn glow_camera_name_filed_as_other_is_visible_unless_it_was_said() {
        let mut frame = source(
            "glow-1.gtext",
            &["Cifka at the whiteboard beside Ada Lovelace"],
        );
        frame
            .0
            .as_mut()
            .unwrap()
            .records
            .push(json!({"raw":"glow-1.gframe"}).as_object().unwrap().clone());
        let mixed = sense(
            1,
            1,
            vec![(None, "[glow owner spoke] Ada sent the draft"), frame],
        );
        assert_eq!(
            roles(
                &mixed,
                vec![
                    with_role("Cifka", "mentioned", "other"),
                    with_role("Ada Lovelace", "mentioned", "other")
                ]
            ),
            triples(&[
                ("Cifka", "visible", "screen"),
                ("Ada Lovelace", "mentioned", "other")
            ])
        );
    }

    #[test]
    fn unnamed_and_placeholder_people_are_never_listed() {
        let prepared = sense(
            1,
            1,
            vec![source(
                "audio.jsonl",
                &["[09:00:01] Speaker 1: Ada Lovelace opened Person Finder and a person waved"],
            )],
        );
        let journal = journal();
        let response = json!({"entities":[
            entity("", "Person", "voice"),
            entity("  ", "Person", "voice"),
            entity("Unknown Person 1", "Person", "voice"),
            entity("Person 2", "Person", "voice"),
            entity("Speaker 3", "Person", "voice"),
            entity("unknown_person_1", "Person", "voice"),
            entity("", "Tool", "voice"),
            entity("Ada Lovelace", "Person", "voice"),
            entity("Person Finder", "Project", "voice"),
            entity("Personal", "Person", "voice"),
        ]})
        .to_string();
        let output = ground(&prepared, journal.path(), &response).expect("rows dropped");
        let names = serde_json::from_str::<Value>(&output).unwrap()["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["Ada Lovelace", "Person Finder", "Personal"]);
        for label in ["Person", "person b", "Unknown Person", "UNKNOWN PERSON 12"] {
            assert!(unnamed_person(label), "{label}");
        }
        for name in [
            "Persona",
            "the person",
            "Person of Interest",
            "Person Two",
            "Ada",
        ] {
            assert!(!unnamed_person(name), "{name}");
        }
    }

    #[test]
    fn a_name_that_was_said_stays_mentioned_beside_the_screen() {
        let mixed = sense(
            1,
            1,
            vec![
                source("audio.jsonl", &["[10:00:01] Speaker 1: Ada sent the draft"]),
                source(
                    "desktop_screen.jsonl",
                    &["Ada Lovelace — draft.pdf", "Cifka et al."],
                ),
            ],
        );
        assert_eq!(
            roles(
                &mixed,
                vec![
                    with_role("Ada Lovelace", "mentioned", "voice"),
                    with_role("Cifka", "mentioned", "transcript"),
                ]
            ),
            triples(&[
                ("Ada Lovelace", "mentioned", "voice"),
                ("Cifka", "visible", "screen"),
            ])
        );
    }

    #[test]
    fn a_screen_name_that_was_said_stays_mentioned() {
        let mixed = sense(
            1,
            1,
            vec![
                source("audio.jsonl", &["[10:00:01] Speaker 1: ask Ada about it"]),
                source("desktop_screen.jsonl", &["Ada", "Suda"]),
            ],
        );
        assert_eq!(
            roles(
                &mixed,
                vec![
                    with_role("Ada", "mentioned", "screen"),
                    with_role("Suda", "mentioned", "screen")
                ]
            ),
            triples(&[
                ("Ada", "mentioned", "screen"),
                ("Suda", "visible", "screen")
            ])
        );
        // Without screen input nothing is visible, whatever source the model wrote.
        let neither = sense(0, 0, vec![]);
        assert_eq!(
            roles(
                &neither,
                vec![
                    with_role("Ada", "mentioned", "voice"),
                    with_role("Suda", "mentioned", "screen")
                ]
            ),
            triples(&[
                ("Ada", "mentioned", "other"),
                ("Suda", "mentioned", "screen")
            ])
        );
        let audio = sense(
            1,
            0,
            vec![source(
                "audio.jsonl",
                &["[10:00:01] Speaker 1: hello from Suda"],
            )],
        );
        assert_eq!(
            roles(&audio, vec![with_role("Suda", "mentioned", "screen")]),
            triples(&[("Suda", "mentioned", "screen")])
        );
    }

    #[test]
    fn a_name_in_a_window_title_was_seen_not_heard() {
        // #404: a shop named after a person, open in front while audio ran.
        // The window title names her; nothing heard does.
        let desktop = sense(
            1,
            1,
            vec![
                source("audio.jsonl", &["[10:00:01] Speaker 1: that print is nice"]),
                source(
                    "090000_300_desktop_activity.jsonl",
                    &["Firefox — Mara Quinn Prints"],
                ),
            ],
        );
        assert_eq!(
            roles(
                &desktop,
                vec![
                    with_role("Mara Quinn", "mentioned", "screen"),
                    with_role("Mara Quinn", "mentioned", "voice"),
                ]
            ),
            triples(&[("Mara Quinn", "visible", "screen")])
        );
    }

    #[test]
    fn attendee_role_demotes_when_not_meeting_or_non_person() {
        let terminal = sense(
            0,
            1,
            vec![source(
                "tmux_1_screen.jsonl",
                &["Grace Hopper", "Zoom", "Acme Corp"],
            )],
        );
        // When meeting_detected is false, Person attendee demotes (then becomes visible if screen-only).
        assert_eq!(
            roles_with_meeting(
                &terminal,
                false,
                vec![with_role("Grace Hopper", "attendee", "screen")]
            ),
            triples(&[("Grace Hopper", "visible", "screen")])
        );
        // Audio-only non-meeting demotes attendee -> mentioned.
        let audio = sense(
            1,
            0,
            vec![source(
                "audio.jsonl",
                &["[10:00:01] Speaker 1: Zoom and Acme Corp with Grace Hopper"],
            )],
        );
        assert_eq!(
            roles_with_meeting(
                &audio,
                false,
                vec![with_role("Grace Hopper", "attendee", "voice")]
            ),
            triples(&[("Grace Hopper", "mentioned", "voice")])
        );
        // Non-Person entities with role=attendee demote even when meeting_detected is true.
        assert_eq!(
            roles_with_meeting(
                &audio,
                true,
                vec![
                    json!({"type":"Tool","name":"Zoom","role":"attendee","source":"screen","level":"low","context":"call app"}),
                    json!({"type":"Company","name":"Acme Corp","role":"attendee","source":"transcript","level":"low","context":"mentioned"}),
                    with_role("Grace Hopper", "attendee", "voice"),
                ]
            ),
            triples(&[
                ("Zoom", "mentioned", "screen"),
                ("Acme Corp", "mentioned", "transcript"),
                ("Grace Hopper", "attendee", "voice"),
            ])
        );
    }

    #[test]
    fn multi_word_owner_given_name_and_short_sounds_like_drop_unless_contact_collides() {
        let j = journal();
        std::fs::create_dir_all(j.path().join("config")).unwrap();
        std::fs::write(
            j.path().join("config/journal.json"),
            r#"{"identity":{"name":"Will Sterling"}}"#,
        )
        .unwrap();
        let prepared = sense(
            1,
            0,
            vec![source(
                "audio.jsonl",
                &["[10:00:01] Speaker 1: Will Willy Priya"],
            )],
        );
        let response = json!({
            "meeting_detected": false,
            "entities": [
                entity("Will", "Person", "voice"),
                entity("Willy", "Person", "voice"),
                entity("Will Sterling", "Person", "voice"),
                entity("Priya Patel", "Person", "voice"),
            ]
        })
        .to_string();
        let out: Value =
            serde_json::from_str(&ground(&prepared, j.path(), &response).unwrap()).unwrap();
        let names = out["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["Priya Patel"]);

        // Adding an admitted non-principal Person named "Will Adams" protects
        // "Will" and "Willy" from being dropped as the owner while still dropping "Will Sterling".
        std::fs::create_dir_all(j.path().join("entities/will_adams")).unwrap();
        std::fs::write(
            j.path().join("entities/will_adams/entity.json"),
            r#"{"id":"will_adams","name":"Will Adams","type":"Person"}"#,
        )
        .unwrap();
        let out2: Value =
            serde_json::from_str(&ground(&prepared, j.path(), &response).unwrap()).unwrap();
        let names2 = out2["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(names2, vec!["Will", "Willy", "Priya Patel"]);
    }

    #[cfg(unix)]
    #[test]
    fn social_activity_is_read_through_a_journal_reached_by_a_symlink() {
        let target = journal();
        let link_parent = tempfile::tempdir().unwrap();
        let link = link_parent.path().join("journal");
        std::os::unix::fs::symlink(target.path(), &link).unwrap();
        let stream = format!("import.bluesky.{}", "a".repeat(64));
        let dir = link
            .join("chronicle/20261208")
            .join(&stream)
            .join("111000_1");
        std::fs::create_dir_all(&dir).unwrap();
        let record =
            json!({"handle":"publisher.example","kind":"article","value":{"title":"Orbits"}});
        std::fs::write(dir.join("social.json"), record.to_string()).unwrap();
        let (_, summary) = observed_social_action(&link, "20261208", "111000_1", &stream).unwrap();
        assert!(summary.contains("publisher.example") && summary.contains("Orbits"));
    }

    #[test]
    fn only_a_window_of_reactions_gets_the_fixed_facebook_summary() {
        let j = journal();
        let dir = j
            .path()
            .join("chronicle/20170714/import.facebook/024000_300");
        std::fs::create_dir_all(&dir).unwrap();
        let summary = |records: Value| {
            std::fs::write(
                dir.join("social.json"),
                json!({"source": "facebook", "records": records}).to_string(),
            )
            .unwrap();
            observed_social_action(j.path(), "20170714", "024000_300", "import.facebook")
                .map(|(_, summary)| summary)
        };
        let said = json!({"surface": "reaction", "sentence": "Ada Example liked a post."});
        let unsaid = json!({"surface": "reaction", "sentence": ""});
        let post = json!({"surface": "post", "sentence": "", "words": "We took the ferry."});
        assert_eq!(
            summary(json!([said, said])).as_deref(),
            Some("Ada Example liked a post.")
        );
        assert_eq!(
            summary(json!([unsaid])).as_deref(),
            Some("reacted to something on Facebook.")
        );
        assert_eq!(summary(json!([said, post])), None);
        assert_eq!(summary(json!([])), None);
    }

    #[test]
    fn social_activity_names_the_observed_actor_publisher_and_writer() {
        let j = journal();
        let stream = format!("import.bluesky.{}", "a".repeat(64));
        let day = "20261208";
        let segment = "111000_1";
        let dir = j
            .path()
            .join("chronicle")
            .join(day)
            .join(&stream)
            .join(segment);
        std::fs::create_dir_all(&dir).unwrap();
        let prepared = PreparedTalent::new(
            "sense".into(),
            json!({"day":day,"segment":segment,"stream":stream})
                .as_object()
                .unwrap()
                .clone(),
        );
        let ungrounded = json!({
            "activity_summary":"Read a report from an unrelated firm.",
            "facets":[{"facet":"work","activity":"Attended an unrelated meeting.","level":"high"}],
            "meeting_detected":true, "speakers":["Sam"], "entities":[], "topics":["dashboard"],
        });
        let cases = [
            (
                "article",
                json!({"title":"Orbits","contributors":[{"role":"writer","displayName":"Alex"}]}),
                vec!["Orbits", "Alex"],
            ),
            (
                "like",
                json!({"subject":{"uri":"at://did:plc:sam/app.bsky.feed.post/p"}}),
                vec!["did:plc:sam"],
            ),
        ];
        for (kind, value, credited) in cases {
            let record = json!({"did":"did:plc:reader","handle":"publisher.example","kind":kind,"value":value});
            std::fs::write(dir.join("social.json"), record.to_string()).unwrap();
            let output = ground(&prepared, j.path(), &ungrounded.to_string()).unwrap();
            let out: Value = serde_json::from_str(&output).unwrap();
            let activity = out["activity_summary"].as_str().unwrap();
            assert!(activity.contains("publisher.example"));
            for name in credited {
                assert!(activity.contains(name), "{activity}");
            }
            assert_eq!(out["facets"][0]["activity"], activity);
            assert_eq!(out["meeting_detected"], false);
            assert_eq!(out["speakers"], json!([]));
            assert_eq!(out["topics"], json!([]));
        }
    }

    #[test]
    fn dedup_facets_collapses_repeated_slug_and_keeps_highest_level() {
        let j = tempfile::tempdir().unwrap();
        let prepared = PreparedTalent::new(
            "sense".into(),
            json!({"day": "20261118", "stream": "audio", "segment": "122000_119"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let response = json!({
            "density": "active",
            "content_type": "social",
            "meeting_detected": false,
            "facets": [
                {"facet": "personal", "activity": "Talked about pottery.", "level": "medium"},
                {"facet": "personal", "activity": "Planned family dinner.", "level": "high"},
                {"facet": "work", "activity": "Mentioned standup.", "level": "low"},
                {"facet": "personal", "activity": "Repeat low.", "level": "low"},
            ],
            "entities": []
        })
        .to_string();
        let out: Value =
            serde_json::from_str(&ground(&prepared, j.path(), &response).unwrap()).unwrap();
        let facets = out["facets"].as_array().unwrap();
        assert_eq!(facets.len(), 2);
        assert_eq!(facets[0]["facet"], "personal");
        assert_eq!(facets[0]["level"], "high");
        assert_eq!(facets[0]["activity"], "Planned family dinner.");
        assert_eq!(facets[1]["facet"], "work");
        assert_eq!(facets[1]["level"], "low");
    }

    #[test]
    fn ground_strips_first_person_pronoun_people_while_preserving_real_short_names() {
        let j = tempfile::tempdir().unwrap();
        let prepared = PreparedTalent::new(
            "sense".into(),
            json!({"day": "20261118", "stream": "screen", "segment": "122000_119"})
                .as_object()
                .unwrap()
                .clone(),
        );
        let response = json!({
            "density": "active",
            "content_type": "messaging",
            "meeting_detected": false,
            "facets": [{"facet": "personal", "activity": "Messaged with Don and May.", "level": "high"}],
            "entities": [
                {"name": "Me", "type": "Person", "role": "mentioned", "level": "high", "context": "Sent messages."},
                {"name": "Myself", "type": "Person", "role": "mentioned", "level": "low", "context": "Self."},
                {"name": "I", "type": "Person", "role": "mentioned", "level": "low", "context": "Self."},
                {"name": "May", "type": "Person", "role": "mentioned", "level": "high", "context": "Replied in chat."},
                {"name": "Don", "type": "Person", "role": "mentioned", "level": "high", "context": "Shared a link."}
            ]
        })
        .to_string();
        let out: Value =
            serde_json::from_str(&ground(&prepared, j.path(), &response).unwrap()).unwrap();
        let names = out["entities"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["name"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["May", "Don"]);
    }

    #[test]
    fn ground_cleans_speakers_across_missing_entities_missing_counts_and_owner_load_failure() {
        let j = tempfile::tempdir().unwrap();
        let owner_dir = j.path().join("entities/owner_person");
        std::fs::create_dir_all(&owner_dir).unwrap();
        std::fs::write(
            owner_dir.join("entity.json"),
            r#"{"id":"owner_person","name":"Jordan Rivera","aka":["Jord"],"type":"Person","is_principal":true}"#,
        )
        .unwrap();

        // Include owner names, sounds_like variant, and role/placeholder words
        // directly in the transcript so Rule 0 alone would admit them; each
        // non-person / owner / filler / whole-word guard must independently
        // reject them.
        let prepared = PreparedTalent::new(
            "sense".into(),
            json!({
                "day": "20261118",
                "stream": "watch-audio",
                "segment": "122000_300",
                "transcript": "You: Jordan Rivera, Jord, Jorden Rivera, Owner, Your Agent, Unknown, Speaker — the meeting for Li and Alice went well."
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        // Entities omitted AND source_counts omitted (transcripts: None).
        let response = json!({
            "density": "active",
            "content_type": "social",
            "meeting_detected": false,
            "facets": [{"facet": "personal", "activity": "Chatted with Alice and Li.", "level": "high"}],
            "speakers": [
                null,
                42,
                "   ",
                "the",
                "and",
                "for",
                "Al",
                "Owner",
                "You",
                "Your Agent",
                "Unknown",
                "Speaker",
                "Jordan Rivera",
                "Jord",
                "Jorden Rivera",
                "Hallucinated",
                "Alice",
                "alice",
                "Li",
                "Speaker 1",
                "SPEAKER 2"
            ]
        })
        .to_string();
        let out: Value =
            serde_json::from_str(&ground(&prepared, j.path(), &response).unwrap()).unwrap();
        assert_eq!(
            out["speakers"],
            json!(["Alice", "Li", "Speaker 1", "SPEAKER 2"])
        );

        // Clean speakers with no other changes returns None (no-op).
        let clean = json!({
            "density": "active",
            "content_type": "social",
            "meeting_detected": false,
            "facets": [{"facet": "personal", "activity": "Chatted with Alice.", "level": "high"}],
            "entities": [],
            "speakers": ["Alice", "Speaker 1"]
        })
        .to_string();
        assert!(ground(&prepared, j.path(), &clean).is_none());

        // Even when JournalOwner::load fails (no entities dir / invalid path),
        // self-pronouns and role placeholders are still stripped.
        let missing_journal = j.path().join("does-not-exist");
        let missing_entities_null = json!({
            "density": "active",
            "content_type": "social",
            "meeting_detected": false,
            "facets": [],
            "entities": null,
            "speakers": ["You", "Owner", "Your Agent", "Alice"]
        })
        .to_string();
        let out_missing: Value = serde_json::from_str(
            &ground(&prepared, &missing_journal, &missing_entities_null).unwrap(),
        )
        .unwrap();
        assert_eq!(out_missing["speakers"], json!(["Alice"]));
    }
}
