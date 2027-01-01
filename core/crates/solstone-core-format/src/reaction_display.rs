// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal says about the owner's like or repost of someone else's post.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};
use solstone_core_window_catalog::{strings, text as message};

use crate::content::{activity_field_held, segment_items::social_stream};

/// Whether `text` is how a network writes an account or a record down, which
/// says nothing to the owner.
#[must_use]
pub fn is_code(text: &str) -> bool {
    (text.starts_with("did:") || text.starts_with("at://")) && !text.contains(char::is_whitespace)
}

/// The owner's `kind` ("like" or "repost"), with whose post it was when the
/// journal knows them by a name or a handle.
#[must_use]
pub fn sentence(locale: &str, kind: &str, author: Option<&str>) -> Option<String> {
    let (plain, with_author) = match kind {
        "like" => (
            "journal.window.transcripts.social.row.like",
            "journal.window.transcripts.social.row.like.author",
        ),
        "repost" => (
            "journal.window.transcripts.social.row.repost",
            "journal.window.transcripts.social.row.repost.author",
        ),
        _ => return None,
    };
    Some(match author.filter(|author| !is_code(author)) {
        Some(author) if author.contains('.') && !author.starts_with('@') => {
            strings(locale, with_author, [("author", &format!("@{author}"))])
        }
        Some(author) => strings(locale, with_author, [("author", author)]),
        None => message(locale, plain),
    })
}

/// The language `text` is in and the kind of reaction it tells of, when it is the
/// sentence the journal wrote while it named both accounts, and the author only by
/// code. It wrote that in the owner's language of the time.
fn coded(text: &str) -> Option<(&'static str, &'static str)> {
    if !text.contains("did:") {
        return None;
    }
    static WRITTEN: OnceLock<Vec<(&'static str, &'static str, Regex)>> = OnceLock::new();
    const SENTENCES: &[(&str, &str, &str)] = include!(concat!(env!("OUT_DIR"), "/reactions.rs"));
    WRITTEN
        .get_or_init(|| {
            SENTENCES
                .iter()
                .map(|&(locale, kind, written)| {
                    let pattern = regex::escape(written)
                        .replace('\u{f0000}', r"\S+")
                        .replace('\u{f0001}', r"did:\S+");
                    let pattern = Regex::new(&format!("^{pattern}$"));
                    (
                        locale,
                        kind,
                        pattern.expect("an escaped sentence is a pattern"),
                    )
                })
                .collect()
        })
        .iter()
        .find_map(|(locale, kind, written)| written.is_match(text).then_some((*locale, *kind)))
}

/// The sentence shown for `text` when it is one that names accounts by code.
#[must_use]
pub fn shown(text: &str, locale: &str) -> Option<String> {
    sentence(locale, coded(text)?.1, None)
}

/// As [`shown`], in the language `text` is in. What is shared has to say the same
/// whoever looks at it.
#[must_use]
pub fn as_written(text: &str) -> Option<String> {
    let (locale, kind) = coded(text)?;
    sentence(locale, kind, None)
}

/// Whether an activity can hold a sentence [`project`] rewrites.
#[must_use]
pub fn may_hold(record: &Map<String, Value>) -> bool {
    record
        .get("stream")
        .and_then(Value::as_str)
        .is_some_and(social_stream)
}

/// Show an activity written while the journal named accounts by code the way it
/// is written now. Only a whole sentence of the journal's own is changed, and
/// never one the owner wrote or changed.
pub fn project(record: &mut Map<String, Value>, locale: &str) {
    rewrite(record, |text| shown(text, locale));
}

/// [`project`], with each sentence kept in the language it is in.
pub fn project_as_written(record: &mut Map<String, Value>) {
    rewrite(record, as_written);
}

fn rewrite(record: &mut Map<String, Value>, shown: impl Fn(&str) -> Option<String>) {
    if !may_hold(record) {
        return;
    }
    let shown = |text: &Value| shown(text.as_str()?);
    for field in ["title", "description"] {
        if !activity_field_held(record, field)
            && let Some(text) = record.get_mut(field)
            && let Some(sentence) = shown(text)
        {
            *text = sentence.into();
        }
    }
    if !activity_field_held(record, "story")
        && let Some(body) = record
            .get_mut("story")
            .and_then(|story| story.get_mut("body"))
        && let Some(sentence) = shown(body)
    {
        *body = sentence.into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use solstone_core_window_catalog::packaged_locales;

    const CODE: &str = "did:plc:abc234";

    fn coded(locale: &str, kind: &str) -> String {
        strings(
            locale,
            &format!("journal.window.sources.bluesky.activity.{kind}"),
            [("account", "ada.example"), ("subject", CODE)],
        )
    }

    fn activity(text: &str) -> Map<String, Value> {
        json!({"id": "a", "stream": format!("import.bluesky.{}", "a".repeat(64)),
            "title": text, "description": text, "story": {"body": text}})
        .as_object()
        .unwrap()
        .clone()
    }

    #[test]
    fn a_reaction_names_its_author_only_when_the_journal_knows_them() {
        for kind in ["like", "repost"] {
            let plain = format!("journal.window.transcripts.social.row.{kind}");
            let named =
                |author: &str| strings("de", &format!("{plain}.author"), [("author", author)]);
            assert_eq!(sentence("de", kind, None), Some(message("de", &plain)));
            assert_eq!(
                sentence("de", kind, Some(CODE)),
                Some(message("de", &plain))
            );
            assert_eq!(
                sentence("de", kind, Some("sam.example")),
                Some(named("@sam.example"))
            );
            assert_eq!(
                sentence("de", kind, Some("Sam Example")),
                Some(named("Sam Example"))
            );
        }
        assert_eq!(sentence("en-US", "article", None), None);
    }

    #[test]
    fn a_stored_reaction_loses_its_codes_in_every_language_it_was_written_in() {
        for written in packaged_locales() {
            for kind in ["like", "repost"] {
                let text = coded(written, kind);
                let mut record = activity(&text);
                project(&mut record, "de");
                let shown = json!(sentence("de", kind, None).unwrap());
                assert_eq!(record["title"], shown, "{written} {kind}");
                assert_eq!(record["description"], shown, "{written} {kind}");
                assert_eq!(record["story"]["body"], shown, "{written} {kind}");

                let mut record = activity(&text);
                project_as_written(&mut record);
                let kept = json!(sentence(written, kind, None).unwrap());
                assert_eq!(record["title"], kept, "{written} {kind}");
                assert_eq!(record["story"]["body"], kept, "{written} {kind}");
            }
        }
    }

    #[test]
    fn a_stored_reaction_keeps_the_owners_words_and_everyone_elses() {
        let text = coded("en-US", "like");
        let mut mixed = activity(&text);
        mixed.insert("title".into(), json!("I talked to did:plc:abc234"));
        project(&mut mixed, "en-US");
        assert_eq!(mixed["title"], "I talked to did:plc:abc234");
        assert_eq!(
            mixed["description"],
            sentence("en-US", "like", None).unwrap()
        );

        // What the owner changed stays, and the rest is still shown anew.
        let mut held = activity(&text);
        held.insert(
            "edits".into(),
            json!([{"actor": "owner:web", "fields": ["title"]}]),
        );
        project(&mut held, "en-US");
        assert_eq!(held["title"], text);
        assert_ne!(held["description"], text);

        // More than the sentence, or another source's activity.
        for (words, stream) in [
            (format!("{text} I should read it again."), None),
            (text.clone(), Some("import.facebook")),
        ] {
            let mut record = activity(&words);
            if let Some(stream) = stream {
                record.insert("stream".into(), stream.into());
            }
            let before = record.clone();
            project(&mut record, "en-US");
            assert_eq!(record, before);
        }
    }
}
