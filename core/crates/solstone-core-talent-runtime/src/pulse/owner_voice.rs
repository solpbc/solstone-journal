// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether an account opens by telling the owner's day as somebody else's.
//!
//! The prompt has the first sentence say what the owner did most recently, so
//! that sentence is the evidence, and the only one read here. It slips when it
//! names the owner, when its subject is a near spelling of their name, or when
//! its subject in English is "he" or "she".
//!
//! A wrong refusal leaves an older account on the page, so what is in doubt
//! passes: the owner named after the first sentence, a misspelling that isn't
//! the subject, is in the first three letters or is somebody's name in the
//! evidence, a surname alone, a name in lowercase or with a case ending, and
//! "he" in any other language when no name comes with it.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use rapidfuzz::distance::levenshtein;
use regex::Regex;
use solstone_core_format::unspaced::script;

use crate::experiences::compose::{opening_sentence, strip_quoted_spans};

static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\w+").expect("word regex"));

/// The most words that come before a subject: "Most recently, Robin" and
/// "Zuletzt hat Robin", but not "Most recently, you met Robin".
const BEFORE_SUBJECT: usize = 2;

/// Shorter names are a letter or two from too many other people's.
const MISSPELLED_MIN_CHARS: usize = 5;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct OwnerVoice {
    /// The owner's names and the first word of each, lowercased.
    names: BTreeSet<String>,
    /// Each word of those names.
    own_words: BTreeSet<String>,
    /// Each word of the names of the people the packet has, lowercased.
    others: BTreeSet<String>,
    /// One of those people goes by one of the owner's names too.
    shared: bool,
    english: bool,
}

impl OwnerVoice {
    /// The owner's names are the ones they set: the names gathered for their
    /// entity can be somebody else's.
    pub(super) fn load(journal: &Path, people: &[String]) -> Self {
        let mut names = BTreeSet::new();
        for name in solstone_core_entity::journal_identity_names(journal) {
            let name = name.to_lowercase();
            names.extend(name.split_whitespace().next().map(str::to_owned));
            names.insert(name);
        }
        let words = |name: &str| {
            WORD.find_iter(&name.to_lowercase())
                .map(|word| word.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        let own_words: BTreeSet<_> = names.iter().flat_map(|name| words(name)).collect();
        let shared = people.iter().any(|name| {
            let words = words(name);
            words.iter().any(|word| names.contains(word))
                && words.iter().any(|word| !own_words.contains(word))
        });
        Self {
            names,
            own_words,
            others: people.iter().flat_map(|name| words(name)).collect(),
            shared,
            english: solstone_core_journal_config::read_output_language(journal).is_none(),
        }
    }

    /// The word an account opens with where it should say "you".
    pub(super) fn slip(&self, account: &str) -> Option<String> {
        let account = strip_quoted_spans(account);
        let opening = opening_sentence(&account);
        if self.english {
            let rest = opening.strip_prefix("Most recently").unwrap_or(opening);
            if let Some(subject) = WORD.find(rest).map(|word| word.as_str())
                && ["he", "she"].contains(&subject.to_lowercase().as_str())
            {
                return Some(subject.to_owned());
            }
        }
        let words = WORD.find_iter(opening).collect::<Vec<_>>();
        // A capitalized word or a number right beside the name makes it something
        // else's: "Robin Hale", "Christopher Robin", "May 12". The sentence's
        // first word is capitalized whatever it is.
        let in_longer_name = |at: usize| {
            [at.saturating_sub(1), at + 1].into_iter().any(|beside| {
                let Some(word) = words.get(beside).filter(|_| beside > 0 && beside != at) else {
                    return false;
                };
                let between = words[at.min(beside)].end()..words[at.max(beside)].start();
                matches!(&opening[between], " " | "-")
                    && word
                        .as_str()
                        .starts_with(|c: char| c.is_uppercase() || c.is_numeric())
                    && !self.own_words.contains(&word.as_str().to_lowercase())
            })
        };
        (0..words.len())
            .filter(|&at| !in_longer_name(at))
            .find_map(|at| self.owner_named(words[at].as_str(), at))
            .map(str::to_owned)
    }

    /// The part of the word at `at` that names the owner.
    fn owner_named<'a>(&self, word: &'a str, at: usize) -> Option<&'a str> {
        // "will" and "may" are words, "Will" and "May" are names.
        if word.starts_with(char::is_lowercase) {
            return None;
        }
        let subject = at <= BEFORE_SUBJECT;
        let low = word.to_lowercase();
        if self.names.contains(&low) {
            return (subject || !self.shared).then_some(word);
        }
        // Writing without spaces, and Korean, join what follows to the name.
        let attached = self.names.iter().find(|name| {
            name.chars().count() > 1
                && name.chars().all(|c| script(c).is_some())
                && word.starts_with(name.as_str())
        });
        if let Some(name) = attached {
            return (subject || !self.shared).then(|| &word[..name.len()]);
        }
        (subject && at > 0 && self.misspelled(&low)).then_some(word)
    }

    /// Whether `word` is one of the owner's names with a letter or two wrong
    /// after the first three, and nobody the packet has is called that.
    fn misspelled(&self, word: &str) -> bool {
        word.chars().count() >= MISSPELLED_MIN_CHARS
            && !self.others.contains(word)
            && self.names.iter().any(|name| {
                name.chars().count() >= MISSPELLED_MIN_CHARS
                    && name.chars().take(3).eq(word.chars().take(3))
                    && levenshtein::distance(name.chars(), word.chars()) <= 2
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(identity: serde_json::Value, people: &[&str]) -> OwnerVoice {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::json!({ "identity": identity }).to_string(),
        )
        .unwrap();
        let people = people.iter().map(|name| (*name).to_owned());
        OwnerVoice::load(root.path(), &people.collect::<Vec<_>>())
    }

    #[test]
    fn an_account_that_opens_with_the_owner_as_somebody_else_slips() {
        let owner =
            || serde_json::json!({"name":"Robin Vale","preferred":"Robbie","aliases":["Birdie"]});
        for (opening, people, said) in [
            // By any of their names, wherever the first sentence has it.
            (
                "Most recently, Robin reviewed the seed order.",
                &[][..],
                Some("Robin"),
            ),
            (
                "Most recently, Robin Vale reviewed the seed order.",
                &[],
                Some("Robin"),
            ),
            (
                "Most recently, Robbie reviewed the seed order.",
                &[],
                Some("Robbie"),
            ),
            (
                "Most recently, Birdie reviewed the seed order.",
                &[],
                Some("Birdie"),
            ),
            ("Robin reviewed the seed order.", &[], Some("Robin")),
            (
                "Most recently, Robin's seed order arrived.",
                &[],
                Some("Robin"),
            ),
            (
                "Most recently, Robin’s seed order arrived.",
                &[],
                Some("Robin"),
            ),
            (
                "Most recently, Dana sent Robin the lease and asked him to sign.",
                &[],
                Some("Robin"),
            ),
            ("Zuletzt hat Robin das Angebot geprüft.", &[], Some("Robin")),
            // Misspelled by a letter or two, as the subject.
            (
                "Most recently, Robyn reviewed the seed order.",
                &[],
                Some("Robyn"),
            ),
            (
                "Most recently, Robni Vale reviewed the seed order.",
                &[],
                Some("Robni"),
            ),
            (
                "Most recently, Robyn reviewed the seed order.",
                &["Dana Reyes"],
                Some("Robyn"),
            ),
            // Somebody in the evidence has that exact spelling.
            (
                "Most recently, Robyn presented the seed order.",
                &["Robyn Hale"],
                None,
            ),
            (
                "Most recently, Robyn presented the seed order.",
                &["Robyn"],
                None,
            ),
            (
                "Most recently, you met Robyn about the seed order.",
                &[],
                None,
            ),
            // Somebody shares the name: only the subject can be the owner.
            (
                "Most recently, you met Robin about the seed order.",
                &["Robin Hale"],
                None,
            ),
            (
                "Most recently, Robin reviewed the seed order.",
                &["Robin Hale"],
                Some("Robin"),
            ),
            (
                "Most recently, Robin Hale presented the seed order.",
                &["Robin Hale"],
                None,
            ),
            (
                "Most recently, Robin Hale presented the seed order.",
                &[],
                None,
            ),
            (
                "Most recently, you read a letter from Christopher Robin.",
                &[],
                None,
            ),
            // The owner's own full name in the evidence is not somebody else.
            (
                "Most recently, Dana sent Robin the lease.",
                &["Robin Vale", "Robin"],
                Some("Robin"),
            ),
            // The subject is a pronoun, or the pronoun is somebody else's.
            (
                "Most recently, he reviewed the seed order.",
                &[],
                Some("he"),
            ),
            ("She reviewed the seed order.", &[], Some("She")),
            (
                "Most recently, Dana said she would sign, and he agreed.",
                &[],
                None,
            ),
            (
                "Most recently, you helped Dana with the order she placed.",
                &[],
                None,
            ),
            // Told to the owner.
            ("Most recently, you reviewed the seed order.", &[], None),
            (
                "Most recently, you reviewed the seed order. Dana thanked Robin.",
                &[],
                None,
            ),
            (
                "Most recently, you wrote “Robin: a field guide” with Dana.",
                &[],
                None,
            ),
            ("Most recently, you pushed the robin branch.", &[], None),
            ("Most recently, the lease arrived.", &[], None),
        ] {
            assert_eq!(
                voice(owner(), people).slip(opening).as_deref(),
                said,
                "{opening} {people:?}"
            );
        }
    }

    #[test]
    fn a_name_is_found_in_the_writing_it_is_written_in() {
        for (name, opening, said) in [
            (
                "健太",
                "直近では、健太さんは種の注文を確認しました。",
                Some("健太"),
            ),
            (
                "健太",
                "直近では、あなたは健太さんの種の注文を確認しました。",
                None,
            ),
            (
                "健太",
                "直近では、佐藤健太さんが種の注文を説明しました。",
                None,
            ),
            (
                "민준",
                "가장 최근에 민준은 씨앗 주문을 확인했습니다.",
                Some("민준"),
            ),
            (
                "민준",
                "가장 최근에 김민준은 씨앗 주문을 설명했습니다.",
                None,
            ),
            ("สมชาย", "ล่าสุด สมชายตรวจใบสั่งซื้อเมล็ดพันธุ์", Some("สมชาย")),
            ("रवि", "सबसे हाल में, रवि ने बीज का ऑर्डर देखा।", Some("रवि")),
            ("रवि", "सबसे हाल में, आपने रविवार का ऑर्डर देखा।", None),
            (
                "Аркадий",
                "Недавно Аркадий проверил заказ семян.",
                Some("Аркадий"),
            ),
            (
                "Аркадий",
                "Недавно Аркади проверил заказ семян.",
                Some("Аркади"),
            ),
            ("Аркадий", "Недавно вы проверили заказ семян.", None),
            ("رامي", "مؤخرًا، رامي راجع طلب البذور.", Some("رامي")),
        ] {
            let voice = voice(serde_json::json!({ "preferred": name }), &[]);
            assert_eq!(voice.slip(opening).as_deref(), said, "{opening}");
        }
    }

    /// Names that are also words, and a journal with no name set.
    #[test]
    fn an_ordinary_word_is_not_the_owner() {
        for (name, opening) in [
            ("An", "Most recently, an invoice arrived."),
            ("Will", "Most recently, you said you will sign the lease."),
            ("May", "Most recently, you planned the May 12 trip."),
            ("Zuleta", "Zuletzt haben Sie den Vertrag geprüft."),
            ("", "Most recently, Robin presented the seed order."),
        ] {
            let voice = voice(serde_json::json!({ "preferred": name }), &[]);
            assert_eq!(voice.slip(opening), None, "{name}: {opening}");
        }
    }

    /// "he" opens an ordinary Spanish sentence about what the writer has done.
    #[test]
    fn the_english_pronouns_are_read_only_in_english() {
        let mut voice = voice(serde_json::json!({ "preferred": "Robin" }), &[]);
        let opening = "He revisado el pedido de semillas.";
        assert_eq!(voice.slip(opening).as_deref(), Some("He"));
        voice.english = false;
        assert_eq!(voice.slip(opening), None);
    }
}
