// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;

use jiff::{civil::date, tz::TimeZone};
use serde_json::{Value, json};

use super::chat_plan;
use super::messages::read;
use super::plan::chosen_day;
use super::*;
use crate::chats::{Kept, Place};
use crate::takeout::plan::ProductPlan;
use crate::zip_names::fixtures::{ascii, build_zip};

const ME: &str = "Robin Vale";
/// 2017-07-14T02:40:00Z.
const T: i64 = 1_500_000_000_000;
const MINUTE: i64 = 60_000;
const YEAR: i64 = 365 * 86_400_000;

type Said<'a> = (i64, &'a str, &'a str);
type File = (String, Vec<u8>);

fn garble(text: &str) -> String {
    text.bytes().map(char::from).collect()
}

/// A chat in the main export, newest message first and bytes written as letters.
fn folder(name: &str, people: &[&str], said: &[Said]) -> File {
    let said: Vec<Value> = said
        .iter()
        .rev()
        .map(|(at, who, words)| {
            json!({"sender_name": garble(who), "timestamp_ms": at, "content": garble(words)})
        })
        .collect();
    let people: Vec<Value> = people.iter().map(|p| json!({"name": garble(p)})).collect();
    let path = format!("your_facebook_activity/messages/{name}/message_1.json");
    let value = json!({"participants": people, "messages": said,
        "title": people[0]["name"], "thread_path": name});
    (path, value.to_string().into_bytes())
}

/// A chat in the separate download of encrypted chats.
fn flat(name: &str, people: &[&str], said: &[Said]) -> File {
    let said: Vec<Value> = said
        .iter()
        .rev()
        .map(|(at, who, words)| {
            json!({"senderName": who, "timestamp": at, "text": words,
                "type": "Generic", "isUnsent": false})
        })
        .collect();
    let value = json!({"participants": people, "threadName": people[0], "messages": said});
    (
        format!("messages/{name}.json"),
        value.to_string().into_bytes(),
    )
}

fn profile(name: &str) -> File {
    (
        "your_facebook_activity/personal_information/profile_information/profile_information.json"
            .to_owned(),
        json!({"profile_v2": {"name": {"full_name": garble(name)}}})
            .to_string()
            .into_bytes(),
    )
}

fn zipped(files: &[File]) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    std::io::Write::write_all(
        &mut file,
        &build_zip(
            &files
                .iter()
                .map(|(name, data)| ascii(name, data))
                .collect::<Vec<_>>(),
        ),
    )
    .unwrap();
    file
}

/// Imports that finished, by id.
#[derive(Default)]
struct Held {
    imports: BTreeMap<String, Vec<Kept>>,
    text: BTreeMap<String, Vec<(String, String)>>,
}

struct Review {
    lead: ProductPlan,
    plans: Vec<ProductPlan>,
    whole: bool,
}

impl Review {
    fn questions(&self) -> Vec<String> {
        self.lead
            .choices
            .iter()
            .filter_map(|choice| choice["key"].as_str())
            .filter(|key| key.starts_with("chat_"))
            .map(str::to_owned)
            .collect()
    }

    /// The choice that says a held chat is the one likeliest to match it.
    fn first_offer(&self, key: &str) -> String {
        self.offers(key)[0].0.clone()
    }

    fn offers(&self, key: &str) -> Vec<(String, String)> {
        let choice = self.lead.choices.iter().find(|c| c["key"] == key).unwrap();
        choice["options"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| [&o["value"], &o["label"]].map(|v| v.as_str().unwrap().to_owned()))
            .map(|[value, label]| (value, label))
            .filter(|(value, _)| !value.is_empty() && value != "separate")
            .collect()
    }

    fn added(&self) -> usize {
        self.plans.iter().map(|plan| plan.entries).sum()
    }

    fn streams(&self) -> Vec<&str> {
        self.plans[1..].iter().map(|p| p.stream.as_str()).collect()
    }

    /// Every line written, as its stream, speaker and words.
    fn lines(&self) -> Vec<(String, Value)> {
        let mut out = Vec::new();
        for plan in &self.plans {
            for file in &plan.files {
                for line in file.contents.lines().skip(1) {
                    out.push((plan.stream.clone(), serde_json::from_str(line).unwrap()));
                }
            }
        }
        out
    }
}

impl Held {
    fn review(&self, id: &str, files: &[File], choices: &[(&str, &str)]) -> Review {
        self.review_with(id, files, choices, "all")
            .expect("a usable export")
    }

    fn review_with(
        &self,
        id: &str,
        files: &[File],
        choices: &[(&str, &str)],
        reach: &str,
    ) -> std::io::Result<Review> {
        let journal = tempfile::tempdir().unwrap();
        let mut selection = BTreeMap::from([("chats".to_owned(), reach.to_owned())]);
        for (key, value) in choices {
            selection.insert((*key).to_owned(), (*value).to_owned());
        }
        let file = zipped(files);
        let mut export = Export::open(file.path())?.unwrap();
        assert_eq!(export.refusal(), None);
        let found = read(&mut export, T + 20 * YEAR);
        let zone = TimeZone::UTC;
        let mut lead = ProductPlan::new(SOURCE);
        let (plans, whole) = chat_plan::plan(
            found,
            export.owner_name(),
            self.imports.values().flatten().cloned().collect(),
            &Place {
                journal: journal.path(),
                selection: &selection,
                zone: &zone,
                today: date(2026, 1, 1),
                from: chosen_day(&selection, "from")?,
                through: chosen_day(&selection, "through")?,
                import_id: id,
            },
            &mut lead,
        )?;
        Ok(Review { lead, plans, whole })
    }

    /// Review and finish an import.
    fn bring(&mut self, id: &str, files: &[File], choices: &[(&str, &str)]) -> Review {
        let review = self.review(id, files, choices);
        self.keep(id, &review);
        review
    }

    fn keep(&mut self, id: &str, review: &Review) {
        let rows = serde_json::from_value(review.plans[0].records.clone()).unwrap();
        self.imports.insert(id.to_owned(), rows);
        let text = review
            .lines()
            .into_iter()
            .map(|(stream, line)| (stream, line["text"].as_str().unwrap().to_owned()))
            .collect();
        self.text.insert(id.to_owned(), text);
    }

    /// How many times each words are held, and in which streams.
    fn all(&self) -> BTreeMap<&str, Vec<&str>> {
        let mut out: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (stream, words) in self.text.values().flatten() {
            out.entry(words).or_default().push(stream);
        }
        out
    }

    fn once(&self) -> bool {
        self.all().values().all(|streams| streams.len() == 1)
    }
}

fn talk(from: i64) -> Vec<Said<'static>> {
    vec![
        (from, "Sam Reyes", "are you coming on Friday?"),
        (from + MINUTE, ME, "yes, I'll bring the café list"),
        (
            from + 2 * MINUTE,
            "Sam Reyes",
            "great, seven at the harbour",
        ),
        (from + 3 * MINUTE, "Sam Reyes", "bring a coat"),
    ]
}

#[test]
fn a_chat_keeps_who_said_what_in_its_own_stream() {
    let files = [
        profile(ME),
        folder("inbox/samreyes_77", &["Sam Reyes", ME], &talk(T)),
    ];
    let review = Held::default().review("1", &files, &[]);
    let [stream] = review.streams()[..] else {
        panic!("one chat")
    };
    assert!(solstone_core_format::content::segment_items::messenger_stream(stream));
    let lines = review.lines();
    let said: Vec<_> = lines
        .iter()
        .map(|(_, line)| {
            (
                line["start"].as_str().unwrap(),
                line["speaker"].as_str().unwrap(),
                line["text"].as_str().unwrap(),
                line["is_owner"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        said[0],
        ("00:00:00", "Sam Reyes", "are you coming on Friday?", false)
    );
    assert_eq!(
        said[1],
        ("00:01:00", "You", "yes, I'll bring the café list", true)
    );
    assert_eq!(said.len(), 4);
    assert_eq!(lines[0].1["source_ms"], T);
    let header: Value =
        serde_json::from_str(review.plans[1].files[0].contents.lines().next().unwrap()).unwrap();
    assert_eq!(header["people"], json!(["Sam Reyes"]));
    assert_eq!(header["others"], 1);
    assert_eq!(header["first_sent_at"], "2017-07-14T02:40:00Z");
    // One activity worth its extra thoughts.
    assert_eq!(review.plans[1].thoughts, 2);
}

/// Closed accounts count, and so does someone who left after writing.
#[test]
fn a_chat_counts_everyone_in_it_besides_the_owner() {
    let closed = "Facebook user";
    for (people, writer, others) in [
        (vec!["Sam Reyes", ME], "Sam Reyes", 1),
        (vec!["Sam Reyes", ME], "Alex Kim", 2),
        (vec![closed, closed, ME], closed, 2),
    ] {
        let said = [(T, writer, "hello"), (T + 60_000, ME, "hi")];
        let review = Held::default().review(
            "1",
            &[profile(ME), folder("inbox/a_1", &people, &said)],
            &[],
        );
        let text = &review.plans[1].files[0].contents;
        let header: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
        assert_eq!(header["others"], others, "{people:?} {writer}");
    }
}

#[test]
fn receipts_and_kept_lines_hold_no_words_or_names() {
    let files = [
        profile(ME),
        folder("inbox/samreyes_77", &["Sam Reyes", ME], &talk(T)),
        folder("inbox/dana_78", &["Dana Fox", ME, ME], &talk(T + YEAR)),
        (
            "your_facebook_activity/messages/inbox/noor_79/message_1.json".to_owned(),
            b"{".to_vec(),
        ),
    ];
    let review = Held::default().review("1", &files, &[]);
    assert!(!review.whole);
    let kept = format!("{}{:?}", review.plans[0].records, review.lead.lines);
    for private in ["Sam", "Reyes", "Dana", "Robin", "noor", "coat", "harbour"] {
        assert!(!kept.contains(private), "{private}: {kept}");
    }
    let shown = review.lead.asides.join("\n");
    assert!(
        shown.contains("noor_79") && shown.contains("Dana Fox"),
        "{shown}"
    );
    assert!(
        review
            .lead
            .choices
            .iter()
            .all(|c| !c["key"].to_string().contains("Sam"))
    );
}

#[test]
fn both_downloads_of_one_chat_give_one_copy_in_either_order() {
    let main = [
        profile(ME),
        folder("inbox/samreyes_77", &["Sam Reyes", ME], &talk(T)),
    ];
    let mut later = talk(T);
    later.push((T + 9 * MINUTE, "Sam Reyes", "running late"));
    let encrypted = [flat("Sam Reyes_1", &["Sam Reyes", ME], &later)];
    let code = crate::chats::short(&[ME]);
    let mine = [("you", code.as_str())];
    for (first, second) in [(&main[..], &encrypted[..]), (&encrypted[..], &main[..])] {
        let mut held = Held::default();
        let streams = held.bring("1", first, &mine[..usize::from(first.len() == 1)]);
        let again = held.bring("2", second, &mine[..usize::from(second.len() == 1)]);
        assert!(again.questions().is_empty());
        assert!(again.streams().iter().all(|s| *s == streams.streams()[0]));
        assert!(held.once(), "{:?}", held.all());
        assert_eq!(held.all().len(), 5);
    }
    // Both in one ZIP, and one chat written to two folders of an export.
    let mut held = Held::default();
    let mut both = main.to_vec();
    both.push((
        format!("your_facebook_activity/{}", encrypted[0].0),
        encrypted[0].1.clone(),
    ));
    both.push(folder(
        "e2ee_cutover/samreyes_77",
        &["Sam Reyes", ME],
        &later,
    ));
    let review = held.bring("1", &both, &[]);
    assert_eq!(review.streams().len(), 1);
    assert!(held.once() && held.all().len() == 5, "{:?}", held.all());
}

#[test]
fn two_hundred_chats_twice_add_nothing_the_second_time() {
    let mut files = vec![profile(ME)];
    for n in 0..200 {
        let who = format!("Friend {n}");
        files.push(folder(
            &format!("inbox/friend_{n}"),
            &[&who, ME],
            &[
                (T + n * YEAR / 100, &who, &format!("question {n}")),
                (T + n * YEAR / 100 + 5, ME, &format!("answer {n}")),
            ],
        ));
    }
    let mut held = Held::default();
    let first = held.bring("1", &files, &[]);
    assert_eq!((first.streams().len(), first.added()), (200, 400));
    let rows = first.plans[0].records.as_array().unwrap();
    assert_eq!(rows.iter().filter(|r| r["row"] == "chat").count(), 200);
    let again = held.review("2", &files, &[]);
    assert_eq!((again.added(), again.questions().len()), (0, 0));
}

#[test]
fn a_later_export_with_new_names_adds_only_what_is_new() {
    let mut held = Held::default();
    let first = held.bring(
        "1",
        &[
            profile(ME),
            folder("inbox/samreyes_77", &["Sam Reyes", ME], &talk(T)),
        ],
        &[],
    );
    let mut later: Vec<Said> = talk(T)
        .into_iter()
        .map(|(at, who, words)| (at, if who == ME { ME } else { "Facebook user" }, words))
        .collect();
    later.push((T + YEAR, ME, "still there?"));
    let files = [
        profile(ME),
        folder(
            "archived_threads/facebookuser_77",
            &["Facebook user", ME],
            &later,
        ),
    ];
    let again = held.bring("2", &files, &[]);
    assert_eq!((again.added(), again.streams()), (1, first.streams()));
    assert!(held.once());
}

#[test]
fn yearly_exports_and_full_ones_hold_every_message_once() {
    let year = |n: i64| -> Vec<Said<'static>> {
        let words = [["a0", "b0"], ["a1", "b1"], ["a2", "b2"], ["a3", "b3"]][n as usize];
        vec![
            (T + n * YEAR, "Sam Reyes", words[0]),
            (T + n * YEAR + 1, ME, words[1]),
        ]
    };
    let export = |years: &[i64]| {
        let said: Vec<Said> = years.iter().flat_map(|n| year(*n)).collect();
        [
            profile(ME),
            folder("inbox/samreyes_77", &["Sam Reyes", ME], &said),
        ]
    };
    let mut held = Held::default();
    for (id, years) in [("1", vec![0]), ("2", vec![1]), ("3", vec![2])] {
        held.bring(id, &export(&years), &[]);
    }
    assert_eq!(held.bring("4", &export(&[0, 1, 2]), &[]).added(), 0);
    assert_eq!(held.bring("5", &export(&[0, 1, 2, 3]), &[]).added(), 2);
    assert!(held.once() && held.all().len() == 8);
    // The middle one is deleted, and a full export brings it back.
    held.imports.remove("2");
    held.text.remove("2");
    assert_eq!(held.bring("6", &export(&[0, 1, 2, 3]), &[]).added(), 2);
    assert!(held.once() && held.all().len() == 8);
}

#[test]
fn a_file_that_could_not_be_read_comes_in_from_the_next_export() {
    let (older, newer) = (talk(T), talk(T + YEAR));
    let mut files = vec![
        profile(ME),
        folder("inbox/samreyes_77", &["Sam Reyes", ME], &newer),
        folder("inbox/samreyes_77", &["Sam Reyes", ME], &older),
    ];
    files[2].0 = files[2].0.replace("message_1", "message_2");
    let whole = files.clone();
    files[2].1.truncate(40);
    let mut held = Held::default();
    let first = held.bring("1", &files, &[]);
    assert_eq!((first.whole, first.added()), (false, 4));
    let second = held.bring("2", &whole, &[]);
    assert_eq!((second.whole, second.added()), (true, 4));
}

fn later_talk() -> Vec<Said<'static>> {
    vec![
        (T + YEAR, "Sam Reyes", "did you keep the tent?"),
        (T + YEAR + 1, "Sam Reyes", "I need it in June"),
        (T + YEAR + 2, ME, "it's in the shed"),
        (T + YEAR + 3, "Sam Reyes", "I'll come by"),
    ]
}

/// The same three messages sent to two friends, each with one reply.
fn sent_to_both(reply: &'static str, who: &'static str) -> Vec<Said<'static>> {
    vec![
        (T, ME, "we moved house"),
        (T + 1, ME, "new address soon"),
        (T + 2, ME, "party in March"),
        (T + MINUTE, who, reply),
    ]
}

#[test]
fn one_message_to_two_friends_stays_two_chats() {
    let dana = folder(
        "inbox/dana_1",
        &["Dana Fox", ME],
        &sent_to_both("congrats", "Dana Fox"),
    );
    let alex = sent_to_both("about time", "Alex Kim");
    let mut held = Held::default();
    held.bring("1", &[profile(ME), dana.clone()], &[]);
    let files = [
        profile(ME),
        dana.clone(),
        folder("inbox/alex_2", &["Alex Kim", ME], &alex),
    ];
    let review = held.review("2", &files, &[]);
    assert!(review.questions().is_empty());
    assert_eq!((review.added(), review.streams().len()), (4, 1));
    assert_ne!(review.streams()[0], held.all()["congrats"][0]);

    // Without a number for the chat, the owner is asked.
    let code = crate::chats::short(&[ME]);
    let files = [flat("Alex Kim_1", &["Alex Kim", ME], &alex)];
    let review = held.review("3", &files, &[("you", &code)]);
    assert_eq!((review.questions().len(), review.added()), (1, 0));

    // A chat that matches its own stored copy is not held up by the shared words.
    held.bring(
        "4",
        &[
            profile(ME),
            folder("inbox/alex_2", &["Alex Kim", ME], &alex),
        ],
        &[],
    );
    let review = held.review("5", &files, &[("you", &code)]);
    assert_eq!((review.questions().len(), review.added()), (0, 0));
}

#[test]
fn uncertain_chats_are_never_merged_or_copied_silently() {
    let code = crate::chats::short(&[ME]);
    let mine = [("you", code.as_str())];
    let stored = |said: &[Said], people: &[&str]| {
        let mut held = Held::default();
        held.bring(
            "1",
            &[profile(ME), folder("inbox/samreyes_77", people, said)],
            &[],
        );
        held
    };
    let sam = &["Sam Reyes", ME][..];
    let gone = &["Facebook user", ME][..];
    let renamed: Vec<Said> = talk(T)
        .into_iter()
        .map(|(at, who, words)| (at, if who == ME { ME } else { "Facebook user" }, words))
        .collect();
    let encoded: Vec<Said> = vec![
        (T, "Sam Reyes", "are you coming on Friday ?"),
        (T + MINUTE, ME, "yes, I'll bring the caf\u{65}\u{301} list"),
    ];
    let shifted = talk(T + 3_600_000);
    let group = &["Sam Reyes", "Dana Fox", ME][..];
    let new_group: Vec<Said> = vec![
        (T + 3 * MINUTE, "Sam Reyes", "bring a coat"),
        (T + YEAR, ME, "new group, same people"),
    ];
    let to_groups: Vec<Said> = vec![
        (T, "Sam Reyes", "one for everyone"),
        (T + 1, "Sam Reyes", "two for everyone"),
        (T + 2, "Sam Reyes", "three for everyone"),
        (T + 3, ME, "thanks"),
    ];
    for (name, held, people, said) in [
        ("closed account", stored(&talk(T), sam), gone, &renamed[..2]),
        ("other letters", stored(&talk(T), sam), sam, &encoded[..]),
        ("other times", stored(&talk(T), sam), sam, &shifted[..]),
        ("new group", stored(&talk(T), group), group, &new_group[..]),
        ("two groups", stored(&to_groups, sam), group, &to_groups[..]),
    ] {
        let review = held.review("2", &[flat("Chat_1", people, said)], &mine);
        assert_eq!((review.questions().len(), review.added()), (1, 0), "{name}");
        assert!(
            review.lead.lines.iter().any(|line| line.ends_with('1')),
            "{name}"
        );
        assert!(
            review
                .lead
                .choices
                .iter()
                .any(|c| { c["selected"] == "" && c["options"][0]["value"] == "" })
        );
    }
    // Every number changed between two exports.
    let files = [profile(ME), folder("inbox/samreyes_990", sam, &talk(T))];
    let review = stored(&talk(T), sam).review("2", &files, &[]);
    assert_eq!((review.questions().len(), review.added()), (1, 0));
}

#[test]
fn an_answer_is_followed_and_not_asked_for_again() {
    let code = crate::chats::short(&[ME]);
    let mut renamed: Vec<Said> = talk(T)
        .into_iter()
        .map(|(at, who, words)| (at, if who == ME { ME } else { "Facebook user" }, words))
        .collect();
    renamed.push((T + 5 * MINUTE, "Facebook user", "one more"));
    let mut later = renamed.clone();
    later.push((T + YEAR, ME, "and another"));
    let people = &["Facebook user", ME][..];
    for (thread, answer, copies) in [
        (false, "same", 1),
        (false, "separate", 2),
        (true, "same", 1),
        (true, "separate", 2),
    ] {
        let made = |said: &[Said]| {
            if thread {
                vec![profile(ME), folder("inbox/facebookuser_990", people, said)]
            } else {
                vec![flat("Facebook user_1", people, said)]
            }
        };
        let mut held = Held::default();
        let first = [
            profile(ME),
            folder("inbox/samreyes_77", &["Sam Reyes", ME], &talk(T)),
        ];
        held.bring("1", &first, &[]);
        let mine = ("you", code.as_str());
        let mine = if thread { &[][..] } else { &[mine][..] };
        let review = held.review("2", &made(&renamed), mine);
        let question = review.questions();
        assert_eq!(question.len(), 1, "{thread} {answer}");
        let same = review.first_offer(&question[0]);
        let mut choices = mine.to_vec();
        choices.push((&question[0], if answer == "same" { &same } else { answer }));
        held.bring("2", &made(&renamed), &choices);
        let place = held.all();
        assert_eq!(place["bring a coat"].len(), copies, "{thread} {answer}");
        assert_eq!(place["one more"].len(), 1);
        assert_eq!(
            place["one more"][0] == place["bring a coat"][0],
            answer == "same"
        );
        let next = held.bring("3", &made(&later), mine);
        assert_eq!(
            (next.questions().len(), next.added()),
            (0, 1),
            "{thread} {answer}"
        );
        assert_eq!(held.all()["and another"], held.all()["one more"]);
    }
}

#[test]
fn a_chat_the_journal_holds_in_pieces_repeats_neither() {
    let sam = &["Sam Reyes", ME][..];
    let early = talk(T);
    let late = later_talk();
    let code = crate::chats::short(&[ME]);
    let mine = [("you", code.as_str())];
    let mut held = Held::default();
    for (id, said) in [("1", &early), ("2", &late)] {
        held.bring(id, &[flat("Sam_1", sam, said)], &mine);
    }
    let mut whole: Vec<Said> = early.iter().chain(&late).copied().collect();
    whole.push((T + 2 * YEAR, ME, "still here"));
    let review = held.bring("3", &[flat("Sam_1", sam, &whole)], &mine);
    assert_eq!((review.questions().len(), review.added()), (0, 1));
    let rows = review.plans[0].records.as_array().unwrap();
    let chat = rows.iter().find(|row| row["row"] == "chat").unwrap();
    assert_eq!(chat["with"].as_array().unwrap().len(), 1);
}

#[test]
fn saying_which_chat_it_is_never_joins_two_friends() {
    let (dana, alex) = (&["Dana Fox", ME][..], &["Alex Kim", ME][..]);
    let to_dana = sent_to_both("congrats", "Dana Fox");
    let to_alex = sent_to_both("about time", "Alex Kim");
    let mut held = Held::default();
    let first = [
        profile(ME),
        folder("inbox/dana_1", dana, &to_dana),
        folder("inbox/alex_2", alex, &to_alex),
    ];
    held.bring("1", &first, &[]);
    let place = |held: &Held, words: &str| held.all()[words][0].to_owned();
    let (danas, alexs) = (place(&held, "congrats"), place(&held, "about time"));

    let gone: Vec<Said> = to_alex
        .iter()
        .map(|(at, who, words)| (*at, if *who == ME { ME } else { "Facebook user" }, *words))
        .collect();
    let encrypted = [flat("Facebook user_1", &["Facebook user", ME], &gone)];
    let code = crate::chats::short(&[ME]);
    let review = held.review("2", &encrypted, &[("you", &code)]);
    let question = review.questions().remove(0);
    let offers = review.offers(&question);
    assert_eq!(offers.len(), 2);
    assert!(alexs.ends_with(&offers[0].0) && danas.ends_with(&offers[1].0));
    let choices = [("you", code.as_str()), (&question, &offers[0].0)];
    let answered = held.bring("2", &encrypted, &choices);
    // Nothing to add, and still worth saving: it is not asked again.
    assert_eq!((answered.added(), answered.plans[0].settles), (0, true));
    let again = held.review("3", &encrypted, &[("you", &code)]);
    assert_eq!((again.questions().len(), again.added()), (0, 0));

    let (mut to_dana, mut to_alex) = (to_dana, to_alex);
    to_dana.push((T + YEAR, "Dana Fox", "from Dana"));
    to_alex.push((T + YEAR, "Alex Kim", "from Alex"));
    let later = [
        profile(ME),
        folder("inbox/dana_1", dana, &to_dana),
        folder("inbox/alex_2", alex, &to_alex),
    ];
    assert_eq!(held.bring("4", &later, &[]).added(), 2);
    assert_eq!(place(&held, "from Dana"), danas);
    assert_eq!(place(&held, "from Alex"), alexs);
}

const GONE: &[&str] = &["Facebook user", ME];

/// The same messages once the other person's account has closed.
fn closed<'a>(said: &[Said<'a>]) -> Vec<Said<'a>> {
    said.iter()
        .map(|(at, who, words)| (*at, if *who == ME { ME } else { "Facebook user" }, *words))
        .collect()
}

#[test]
fn an_answer_about_one_friend_never_speaks_for_another() {
    let code = crate::chats::short(&[ME]);
    let mine = ("you", code.as_str());
    let to_alex = sent_to_both("about time", "Alex Kim");
    let to_dana = &to_alex[..3];
    for numbered in [true, false] {
        let mut held = Held::default();
        let first = [
            profile(ME),
            folder("inbox/dana_1", &["Dana Fox", ME], to_dana),
            folder("inbox/alex_2", &["Alex Kim", ME], &to_alex),
        ];
        held.bring("1", &first, &[]);
        let alexs = held.all()["about time"][0].to_owned();
        let made = |number: &str, said: &[Said]| {
            if numbered {
                folder(&format!("inbox/facebookuser_{number}"), GONE, said)
            } else {
                flat("Facebook user_1", GONE, said)
            }
        };
        let danas = [made("990", to_dana)];
        let review = held.review("2", &danas, &[mine]);
        let question = review.questions().remove(0);
        let offers = review.offers(&question);
        let dana = offers.iter().find(|(code, _)| !alexs.ends_with(code));
        held.bring("2", &danas, &[mine, (&question, &dana.unwrap().0)]);
        let again = held.review("3", &danas, &[mine]);
        assert_eq!((again.questions().len(), again.added()), (0, 0));

        let mut more = closed(&to_alex);
        more.push((T + YEAR, "Facebook user", "from Alex"));
        let review = held.bring("3", &[made("2", &more)], &[mine]);
        if numbered {
            assert_eq!(held.all()["from Alex"], [alexs.as_str()]);
        } else {
            assert_eq!((review.questions().len(), review.added()), (1, 0));
        }
    }
}

#[test]
fn picking_one_piece_of_a_chat_repeats_nothing_in_the_others() {
    let code = crate::chats::short(&[ME]);
    let mine = ("you", code.as_str());
    let sam = &["Sam Reyes", ME][..];
    let (early, late) = (talk(T), later_talk());
    let mut whole: Vec<Said> = closed(&[early.clone(), late.clone()].concat());
    whole.push((T + 2 * YEAR, ME, "still here"));
    let files = [flat("Facebook user_1", GONE, &whole)];
    for pick in 0..2 {
        let mut held = Held::default();
        held.bring("1", &[flat("Sam_1", sam, &early)], &[mine]);
        held.bring("2", &[flat("Sam_1", sam, &late)], &[mine]);
        let review = held.review("3", &files, &[mine]);
        let question = review.questions().remove(0);
        let offers = review.offers(&question);
        assert_eq!(offers.len(), 2);
        let answer = (question.as_str(), offers[pick].0.as_str());
        assert_eq!(held.bring("3", &files, &[mine, answer]).added(), 1);
        assert!(held.once());
        let mut more = whole.clone();
        more.push((T + 2 * YEAR + 1, ME, "and here"));
        let next = held.bring("4", &[flat("Facebook user_1", GONE, &more)], &[mine]);
        assert_eq!((next.questions().len(), next.added()), (0, 1));
        assert!(held.once());
    }
}

#[test]
fn a_chat_with_two_numbers_is_still_one_chat() {
    let sam = &["Sam Reyes", ME][..];
    let mut held = Held::default();
    let at = |number: &str, said: &[Said]| {
        [
            profile(ME),
            folder(&format!("inbox/sam_{number}"), sam, said),
        ]
    };
    held.bring("1", &at("1", &talk(T)), &[]);
    let review = held.review("2", &at("990", &talk(T)), &[]);
    let question = review.questions().remove(0);
    let answer = review.first_offer(&question);
    held.bring("2", &at("990", &talk(T)), &[(&question, &answer)]);
    // Only what came after, from the main export and then the encrypted one.
    let review = held.bring("3", &at("990", &later_talk()), &[]);
    assert_eq!((review.questions().len(), review.added()), (0, 4));
    let code = crate::chats::short(&[ME]);
    let mut last = later_talk();
    last.push((T + 2 * YEAR, ME, "still here"));
    let review = held.bring("4", &[flat("Sam_1", sam, &last)], &[("you", &code)]);
    assert_eq!((review.questions().len(), review.added()), (0, 1));
    let place = held.all();
    assert_eq!(place["still here"], place["bring a coat"]);
}

#[test]
fn an_answer_does_not_hide_a_later_piece() {
    let code = crate::chats::short(&[ME]);
    let mine = ("you", code.as_str());
    let sam = &["Sam Reyes", ME][..];
    let mut held = Held::default();
    held.bring("1", &[flat("Sam_1", sam, &talk(T))], &[mine]);
    let mut little = vec![(T - MINUTE, ME, "hey"), (T - 1, ME, "there?")];
    little.extend(talk(T).into_iter().take(3));
    let review = held.review("2", &[flat("Sam_1", sam, &little)], &[mine]);
    let question = review.questions().remove(0);
    let answer = review.first_offer(&question);
    let choices = [mine, (question.as_str(), answer.as_str())];
    held.bring("2", &[flat("Sam_1", sam, &little)], &choices);
    held.bring("3", &[flat("Sam_1", sam, &later_talk())], &[mine]);
    little.push((T + 3 * MINUTE, "Sam Reyes", "bring a coat"));
    little.extend(later_talk());
    little.push((T + 2 * YEAR, ME, "still here"));
    let review = held.bring("4", &[flat("Sam_1", sam, &little)], &[mine]);
    assert_eq!((review.questions().len(), review.added()), (0, 1));
    assert!(held.once());
}

#[test]
fn a_chat_only_the_owner_writes_in_is_asked_about_once() {
    let code = crate::chats::short(&[ME]);
    let mine = ("you", code.as_str());
    let sam = &["Sam Reyes", ME][..];
    let mut said: Vec<Said> = vec![(T, ME, "did it arrive?"), (T + 1, ME, "no rush")];
    let mut held = Held::default();
    held.bring("1", &[flat("Sam_1", sam, &said)], &[mine]);
    let review = held.review("2", &[flat("Sam_1", sam, &said)], &[mine]);
    let question = review.questions().remove(0);
    let answer = review.first_offer(&question);
    let choices = [mine, (question.as_str(), answer.as_str())];
    held.bring("2", &[flat("Sam_1", sam, &said)], &choices);
    let more = [
        (T + YEAR, ME, "still there?"),
        (T + YEAR + 1, "Sam Reyes", "it came!"),
    ];
    for (id, next) in ["3", "4"].into_iter().zip(more) {
        said.push(next);
        let review = held.bring(id, &[flat("Sam_1", sam, &said)], &[mine]);
        assert_eq!((review.questions().len(), review.added()), (0, 1));
    }
    assert!(held.once());
}

#[test]
fn a_separate_chat_stays_separate_under_one_number() {
    let sam = &["Sam Reyes", ME][..];
    let at = |said: &[Said]| [profile(ME), folder("inbox/sam_77", sam, said)];
    let mut held = Held::default();
    held.bring(
        "1",
        &at(&[(T, ME, "first"), (T + 2 * YEAR, ME, "third")]),
        &[],
    );
    let middle = at(&[(T + YEAR, ME, "second")]);
    let question = held.review("2", &middle, &[]).questions().remove(0);
    held.bring("2", &middle, &[(&question, "separate")]);
    let review = held.bring("3", &at(&[(T + 3 * YEAR, ME, "fourth")]), &[]);
    assert_eq!((review.questions().len(), review.added()), (0, 1));
    let place = held.all();
    assert_eq!(place["fourth"], place["second"]);
    assert_ne!(place["first"], place["second"]);
    let next = held.bring("4", &at(&[(T + 2 * YEAR, ME, "third")]), &[]);
    assert_eq!((next.questions().len(), next.added()), (0, 0));
}

#[test]
fn two_groups_with_the_same_people_are_joined_by_nobody() {
    let code = crate::chats::short(&[ME]);
    let mine = ("you", code.as_str());
    let sam = &["Sam Reyes", ME][..];
    let mut held = Held::default();
    let first = [
        profile(ME),
        folder("inbox/trip_1", sam, &talk(T)),
        folder("inbox/tent_2", sam, &later_talk()),
    ];
    held.bring("1", &first, &[]);
    let mut both = [talk(T), later_talk()].concat();
    let review = held.review("2", &[flat("Sam_1", sam, &both)], &[mine]);
    let question = review.questions().remove(0);
    let offers = review.offers(&question);
    assert_eq!((offers.len(), review.added()), (2, 0));
    let answer = (question.as_str(), offers[0].0.as_str());
    let picked = held.bring("2", &[flat("Sam_1", sam, &both)], &[mine, answer]);
    assert_eq!(picked.added(), 0);
    both.push((T + 2 * YEAR, ME, "still here"));
    let next = held.bring("3", &[flat("Sam_1", sam, &both)], &[mine]);
    assert_eq!((next.questions().len(), next.added()), (0, 1));
    assert!(held.all()["still here"][0].ends_with(&offers[0].0));
    assert!(held.once());
}

#[test]
fn a_new_number_is_asked_about_whatever_was_answered_before() {
    let code = crate::chats::short(&[ME]);
    let mine = ("you", code.as_str());
    let mut held = Held::default();
    let first = [
        profile(ME),
        folder("inbox/sam_1", &["Sam Reyes", ME], &talk(T)),
    ];
    held.bring("1", &first, &[]);
    let encrypted = [flat("Facebook user_1", GONE, &closed(&talk(T)))];
    let review = held.review("2", &encrypted, &[mine]);
    let question = review.questions().remove(0);
    let answer = review.first_offer(&question);
    held.bring("2", &encrypted, &[mine, (&question, &answer)]);
    let renumbered = [
        profile(ME),
        folder("inbox/facebookuser_990", GONE, &closed(&talk(T))),
    ];
    assert_eq!(held.review("3", &renumbered, &[]).questions().len(), 1);
}

#[test]
fn picking_a_chat_that_is_gone_counts_as_no_answer() {
    let sam = &["Sam Reyes", ME][..];
    let mut held = Held::default();
    held.bring(
        "1",
        &[profile(ME), folder("inbox/sam_1", sam, &talk(T))],
        &[],
    );
    let files = [profile(ME), folder("inbox/sam_990", sam, &talk(T))];
    let question = held.review("2", &files, &[]).questions().remove(0);
    let review = held.review("2", &files, &[(&question, "0123456789ab")]);
    assert_eq!((review.questions().len(), review.added()), (1, 0));
    assert!(!review.plans[0].settles);
}

#[test]
fn one_zip_with_both_downloads_counts_each_message_once() {
    let sam = &["Sam Reyes", ME][..];
    let mut more = talk(T);
    // Beside a message the main copy has, at the same moment.
    more.insert(1, (T, "Sam Reyes", "hello?"));
    more.insert(1, (T, "Sam Reyes", "are you coming on Friday?"));
    let mut both = vec![profile(ME), folder("inbox/samreyes_77", sam, &talk(T))];
    let (name, data) = flat("Sam Reyes_1", sam, &more);
    both.push((format!("your_facebook_activity/{name}"), data));
    let mut held = Held::default();
    let review = held.bring("1", &both, &[]);
    assert_eq!(review.streams().len(), 1);
    assert_eq!(review.added(), 6);
    assert_eq!(held.all()["are you coming on Friday?"].len(), 2);
    assert_eq!(held.all()["hello?"].len(), 1);
}

#[test]
fn a_chat_that_ended_before_the_chosen_range_is_not_asked_about() {
    let sam = &["Sam Reyes", ME][..];
    let mut held = Held::default();
    held.bring(
        "1",
        &[profile(ME), folder("inbox/sam_1", sam, &talk(T))],
        &[],
    );
    let files = [profile(ME), folder("inbox/sam_990", sam, &talk(T))];
    assert_eq!(held.review("2", &files, &[]).questions().len(), 1);
    let review = held.review_with("2", &files, &[], "1").unwrap();
    assert_eq!((review.questions().len(), review.added()), (0, 0));
}

#[test]
fn the_dates_set_for_the_export_hold_for_chats_too() {
    let mut said = talk(T);
    said.extend([
        (T + YEAR, ME, "a year on"),
        (T + 2 * YEAR, ME, "two years on"),
    ]);
    let files = [
        profile(ME),
        folder("inbox/sam_1", &["Sam Reyes", ME], &said),
    ];
    for (dates, added) in [
        (&[("from", "2018-01-01")][..], 2),
        (&[("through", "2017-07-14")][..], 4),
        (&[("from", "2018-01-01"), ("through", "2018-12-31")][..], 1),
    ] {
        assert_eq!(Held::default().review("1", &files, dates).added(), added);
    }
}

#[test]
fn quiet_ends_an_activity_and_a_short_one_earns_no_more_thoughts() {
    let lines = |from: i64, count: i64| -> Vec<Said<'static>> {
        (0..count)
            .map(|n| {
                (
                    T + from * MINUTE + n * 1000,
                    if n % 2 == 0 { ME } else { "Sam" },
                    "ok",
                )
            })
            .collect()
    };
    for (said, activities) in [
        (vec![lines(0, 4), lines(9, 4)], 1),
        (vec![lines(0, 4), lines(40, 4)], 2),
        (vec![lines(0, 2), lines(40, 4)], 1),
        (vec![lines(0, 2)], 0),
    ] {
        let files = [
            profile(ME),
            folder("inbox/sam_1", &["Sam", ME], &said.concat()),
        ];
        let review = Held::default().review("1", &files, &[]);
        assert_eq!(review.plans[1].thoughts, 2 * activities);
    }
}

#[test]
fn short_encrypted_chats_are_recognized_and_wordless_messages_do_not_matter() {
    let code = crate::chats::short(&[ME]);
    let mine = [("you", code.as_str())];
    let mut files = vec![
        flat(
            "Sam_1",
            &["Sam Reyes", ME],
            &[(T, ME, "hi"), (T + 1, "Sam Reyes", "hello")],
        ),
        flat("Dana_1", &["Dana Fox", ME], &[(T, "Dana Fox", "hey")]),
    ];
    // The owner only sent a picture here, which still makes it their chat.
    let mut dana: Value = serde_json::from_slice(&files[1].1).unwrap();
    for n in 0..50 {
        dana["messages"].as_array_mut().unwrap().push(json!({
            "senderName": ME, "timestamp": T + 10 + n, "type": "Media", "media": [{"uri": "x"}]}));
    }
    files[1].1 = dana.to_string().into_bytes();
    let mut held = Held::default();
    let first = held.bring("1", &files, &mine);
    assert_eq!((first.streams().len(), first.added()), (2, 3));
    let again = held.review("2", &files, &mine);
    assert_eq!((again.added(), again.questions().len()), (0, 0));
}

#[test]
fn new_chats_that_begin_alike_or_share_a_title_stay_apart() {
    let files = [
        profile(ME),
        folder(
            "inbox/club_1",
            &["Club", "Sam Reyes", ME],
            &sent_to_both("in", "Sam Reyes"),
        ),
        folder(
            "inbox/club_2",
            &["Club", "Dana Fox", ME],
            &sent_to_both("out", "Dana Fox"),
        ),
        folder(
            "inbox/club_xyz",
            &["Club", "Alex Kim", ME],
            &[(T + YEAR, ME, "third club")],
        ),
    ];
    let held = Held::default();
    let review = held.review("1", &files, &[]);
    assert_eq!(review.streams().len(), 3);
    // Confirming makes the plan again, and it has to come out the same.
    let again = held.review("1", &files, &[]);
    assert_eq!(review.streams(), again.streams());
    assert_ne!(review.streams(), held.review("2", &files, &[]).streams());
}

#[test]
fn two_people_saying_one_word_at_once_are_both_kept_once() {
    let files = [
        profile(ME),
        folder(
            "inbox/club_1",
            &["Club", "Sam Reyes", ME],
            &[(T, "Sam Reyes", "ok"), (T, ME, "ok"), (T + 1, ME, "bye")],
        ),
    ];
    let mut held = Held::default();
    assert_eq!(held.bring("1", &files, &[]).added(), 3);
    assert_eq!(held.review("2", &files, &[]).added(), 0);
    let edited = [
        profile(ME),
        folder(
            "inbox/club_1",
            &["Club", "Sam Reyes", ME],
            &[(T + 1, ME, "goodbye")],
        ),
        folder(
            "e2ee_cutover/club_1",
            &["Club", "Sam Reyes", ME],
            &[(T, ME, "ok")],
        ),
    ];
    let review = held.review("3", &edited, &[]);
    assert_eq!((review.added(), review.plans[0].skipped), (0, 2));
}

#[test]
fn the_owner_is_known_from_the_profile_or_asked() {
    let one = folder("inbox/sam_1", &["Sam Reyes", ME], &talk(T));
    let two = folder("inbox/dana_2", &["Dana Fox", ME], &[(T, ME, "hey Dana")]);
    let twins = folder("inbox/robin_3", &[ME, ME], &[(T, ME, "hello me")]);
    let held = Held::default();
    let asked = |review: &Review| {
        review
            .lead
            .choices
            .iter()
            .find(|c| c["key"] == "you")
            .cloned()
    };

    let review = held.review("1", &[profile(ME), one.clone(), twins], &[]);
    assert!(asked(&review).is_none());
    assert_eq!((review.streams().len(), review.lead.ready), (1, true));

    for files in [
        vec![one.clone(), two.clone()],
        vec![profile("Old Name"), one.clone(), two],
    ] {
        let review = held.review("1", &files, &[]);
        let choice = asked(&review).unwrap();
        assert_eq!(
            (&choice["selected"], review.lead.ready),
            (&json!(""), false)
        );
        assert!(choice["options"][1]["label"].as_str().unwrap().contains(ME));
        assert_ne!(choice["options"][1]["label"], ME);
        assert!(review.plans.is_empty());
        let code = choice["options"][1]["value"].as_str().unwrap();
        assert!(!code.contains(' '));
        let review = held.review("1", &files, &[("you", code)]);
        assert_eq!((review.streams().len(), review.lead.ready), (2, true));
    }
    let review = held.review("1", std::slice::from_ref(&one), &[]);
    assert_eq!(
        asked(&review).unwrap()["options"].as_array().unwrap().len(),
        3
    );
    assert!(
        held.review_with(
            "1",
            std::slice::from_ref(&one),
            &[("you", "someone")],
            "all"
        )
        .is_err()
    );

    // How far back has no default either, and not bringing chats in is an answer.
    let files = [profile(ME), one];
    let review = held.review_with("1", &files, &[], "").unwrap();
    assert_eq!((review.plans.len(), review.lead.ready), (0, false));
    let review = held.review_with("1", &files, &[], "none").unwrap();
    assert_eq!((review.plans.len(), review.lead.ready), (0, true));
    let review = held.review_with("1", &files, &[], "5").unwrap();
    assert_eq!((review.added(), review.lead.ready), (0, true));
}

#[test]
fn what_is_left_out_is_counted() {
    let mut chat: Value =
        serde_json::from_slice(&folder("x", &["Sam Reyes", ME], &talk(T)).1).unwrap();
    for extra in [
        json!({"sender_name": ME, "timestamp_ms": T, "is_unsent": true}),
        json!({"sender_name": ME, "timestamp_ms": T, "photos": [{"uri": "a.jpg"}]}),
        json!({"sender_name": ME, "timestamp_ms": 0, "content": "no time"}),
        json!({"sender_name": ME, "timestamp_ms": T + 30 * YEAR, "content": "not yet"}),
    ] {
        chat["messages"].as_array_mut().unwrap().push(extra);
    }
    let path = "your_facebook_activity/messages/inbox/sam_1/message_1.json";
    let files = [
        profile(ME),
        (path.to_owned(), chat.to_string().into_bytes()),
        folder(
            "message_requests/spam_9",
            &["Spam", ME],
            &[(T, "Spam", "buy")],
        ),
        (
            "your_facebook_activity/messages/autofill_1.json".to_owned(),
            b"{\"name\": 1}".to_vec(),
        ),
    ];
    let review = Held::default().review("1", &files, &[]);
    assert_eq!((review.added(), review.whole), (4, true));
    let counts: Vec<char> = review
        .lead
        .lines
        .iter()
        .filter_map(|line| line.chars().rev().find(char::is_ascii_digit))
        .collect();
    assert_eq!(counts, ['1', '1', '1', '2'], "{:?}", review.lead.lines);
}

#[test]
fn only_a_folder_ending_in_digits_has_a_number() {
    // Were these taken for numbers, the second of each would be another chat.
    let sam = &["Sam Reyes", ME][..];
    let mut held = Held::default();
    held.bring(
        "1",
        &[profile(ME), folder("inbox/sam_ab12x", sam, &talk(T))],
        &[],
    );
    let files = [profile(ME), folder("inbox/sam_zz98y", sam, &talk(T))];
    let review = held.review("2", &files, &[]);
    assert_eq!((review.added(), review.questions().len()), (0, 0));
    let code = crate::chats::short(&[ME]);
    let files = [
        flat("Sam_1", sam, &talk(T)),
        flat("Sam_2", sam, &talk(T + YEAR)),
    ];
    let review = Held::default().review("1", &files, &[("you", &code)]);
    assert_eq!(review.streams().len(), 2);
}

#[test]
fn past_forty_questions_the_rest_wait() {
    let mut held = Held::default();
    let make = |n: i64, base: i64| {
        folder(
            &format!("inbox/f_{}", base + n),
            &["Sam Reyes", ME],
            &[
                (T + n * YEAR / 50, "Sam Reyes", "hello"),
                (T + n * YEAR / 50 + 1, ME, "hi"),
            ],
        )
    };
    let all = |base: i64| -> Vec<File> {
        std::iter::once(profile(ME))
            .chain((0..45).map(|n| make(n, base)))
            .collect()
    };
    held.bring("1", &all(1_000), &[]);
    let review = held.review("2", &all(2_000), &[]);
    assert_eq!((review.questions().len(), review.added()), (40, 0));
    assert!(review.lead.lines.iter().any(|line| line.contains('5')));
}

#[test]
fn a_separate_encrypted_download_is_recognized_by_what_is_in_it() {
    let ours = zipped(&[flat("Sam_1", &["Sam Reyes", ME], &talk(T))]);
    assert!(claims_path(ours.path()));
    let theirs: [&[File]; 3] = [
        &[(
            "notes/page_1.json".to_owned(),
            b"{\"title\": \"x\"}".to_vec(),
        )],
        &[(
            "messages/inbox/sam_1/message_1.json".to_owned(),
            folder("x", &["Sam", ME], &talk(T)).1,
        )],
        &[
            flat("Sam_1", &["Sam Reyes", ME], &talk(T)),
            ("other/page_1.json".to_owned(), b"{}".to_vec()),
        ],
    ];
    for files in theirs {
        assert!(!claims_path(zipped(files).path()), "{}", files[0].0);
    }
}

/// Receipts written before other services' chats shared this code. They stay in
/// owners' journals, so the same export has to write them, and read them, alike.
#[test]
fn receipts_keep_the_shape_owners_already_have() {
    let said = &talk(T)[..2];
    let dana = [
        (T + YEAR, "Dana Fox", "hello"),
        (T + YEAR + MINUTE, ME, "hi"),
    ];
    let one = [
        profile(ME),
        folder("inbox/samreyes_77", &["Sam Reyes", ME], said),
    ];
    let two = [
        profile(ME),
        folder("inbox/samreyes_99", &["Sam Reyes", ME], said),
        folder("inbox/dana_5", &["Dana Fox", ME], &dana),
    ];
    let first = json!([
        {"row": "message", "identity": "1500000000000", "at": 1_500_000_000_000_i64,
            "chat": "import.facebook_messenger.adaba589f626",
            "says": "cc516cef5123f722ae310426f6fa4b7b"},
        {"row": "message", "identity": "1500000060000", "at": 1_500_000_060_000_i64,
            "chat": "import.facebook_messenger.adaba589f626",
            "says": "8c9437a20f9e438b61ec3ae8c089b1e2"},
        {"row": "chat", "chat": "import.facebook_messenger.adaba589f626", "thread": "77",
            "people": "f19b162438a3c0332532a39edba6ce44"},
    ]);
    let second = json!([
        {"row": "message", "identity": "1531536000000", "at": 1_531_536_000_000_i64,
            "chat": "import.facebook_messenger.346a7ff1d994",
            "says": "fe745503750fdbf3e6ef676d16d85ee0"},
        {"row": "message", "identity": "1531536060000", "at": 1_531_536_060_000_i64,
            "chat": "import.facebook_messenger.346a7ff1d994",
            "says": "ea3157669b71381037d848d081f57ddf"},
        {"row": "chat", "chat": "import.facebook_messenger.346a7ff1d994", "thread": "5",
            "people": "3fe2b3e02e7137031c221ced6804ffc1"},
        {"row": "chat", "chat": "import.facebook_messenger.adaba589f626", "thread": "99",
            "people": "f19b162438a3c0332532a39edba6ce44",
            "answered": {"names": "a309c499520ac169eefe762353568b9e", "telling": true,
                "first": [[1_500_000_000_000_i64, "cc516cef5123f722ae310426f6fa4b7b"],
                    [1_500_000_060_000_i64, "8c9437a20f9e438b61ec3ae8c089b1e2"]]}},
    ]);
    let mut held = Held::default();
    assert_eq!(held.review("1", &one, &[]).plans[0].records, first);
    // Read what an owner's journal holds, not what this build wrote.
    let rows = serde_json::from_value(first).unwrap();
    held.imports.insert("1".to_owned(), rows);
    let asked = held.review("2", &two, &[]);
    let key = asked.questions()[0].clone();
    let offer = asked.first_offer(&key);
    let answered = held.review("2", &two, &[(&key, &offer)]);
    assert_eq!(answered.plans[0].records, second);
    let rows = serde_json::from_value(second).unwrap();
    held.imports.insert("2".to_owned(), rows);
    assert_eq!(held.review("3", &two, &[]).added(), 0);
}
