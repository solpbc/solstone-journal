// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;
use std::io::Write;

use jiff::{Timestamp, civil::date, tz::TimeZone};
use serde_json::{Value, json};
use solstone_core_entity::linkedin::ensure_key;
use solstone_core_format::content::segment_items::linkedin_chat_stream;
use tempfile::TempDir;

use super::*;
use crate::chats::{Kept, Place, short};
use crate::takeout::plan::ProductPlan;
use crate::zip_names::fixtures::{ascii, build_zip};

/// 2021-03-01T10:00:00Z.
const T: i64 = 1_614_592_800;
const DAY: i64 = 1440;
const YEAR: i64 = 365 * DAY;
type Person = (&'static str, &'static str);
const ME: Person = ("Robin Vale", "https://www.linkedin.com/in/robin-vale");
const SAM: Person = ("Sam Reyes", "https://www.linkedin.com/in/sam-reyes");
const DANA: Person = ("Dana Fox", "https://www.linkedin.com/in/dana-fox");
const GONE: Person = ("LinkedIn Member", "");
type File = (&'static str, String);

/// One row of `messages.csv`, `at` in minutes after [`T`].
#[derive(Clone, Default)]
struct Row {
    chat: String,
    title: &'static str,
    from: Person,
    to: String,
    links: String,
    at: i64,
    subject: &'static str,
    words: String,
    draft: &'static str,
}

fn row(chat: &str, from: Person, to: Person, at: i64, words: &str) -> Row {
    Row {
        chat: chat.to_owned(),
        from,
        to: to.0.to_owned(),
        links: to.1.to_owned(),
        at,
        words: words.to_owned(),
        ..Row::default()
    }
}

fn cell(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// Newest first, as LinkedIn writes it.
fn messages(rows: &[Row]) -> File {
    let mut out = "CONVERSATION ID,CONVERSATION TITLE,FROM,SENDER PROFILE URL,TO,\
        RECIPIENT PROFILE URLS,DATE,SUBJECT,CONTENT,FOLDER,ATTACHMENTS,IS MESSAGE DRAFT,\
        IS CONVERSATION DRAFT\n"
        .to_owned();
    let mut rows = rows.to_vec();
    rows.sort_by_key(|row| row.at);
    for row in rows.iter().rev() {
        let at = Timestamp::from_second(T + row.at * 60).unwrap();
        let cells = [
            &row.chat,
            row.title,
            row.from.0,
            row.from.1,
            &row.to,
            &row.links,
            &at.strftime("%Y-%m-%d %H:%M:%S UTC").to_string(),
            row.subject,
            &row.words,
            "INBOX",
            "",
            row.draft,
            "No",
        ];
        out.push_str(&cells.map(cell).join(","));
        out.push('\n');
    }
    ("messages.csv", out)
}

/// Notes the owner sent, as who to, when and what.
fn notes(rows: &[(Person, i64, &str)]) -> File {
    let mut out =
        "From,To,Sent At,Message,Direction,inviterProfileUrl,inviteeProfileUrl\n".to_owned();
    for (to, at, words) in rows {
        let at = Timestamp::from_second(T + at * 60).unwrap();
        let at = at.strftime("%-m/%-d/%y, %-I:%M %p").to_string();
        out.push_str(
            &[ME.0, to.0, &at, words, "OUTGOING", ME.1, to.1]
                .map(cell)
                .join(","),
        );
        out.push('\n');
    }
    ("Invitations.csv", out)
}

/// The owner's own address, and nothing to bring in.
fn known() -> File {
    notes(&[(("Ines Vale", "https://www.linkedin.com/in/ines"), 0, "")])
}

fn profile(first: &str, last: &str) -> File {
    (
        "Profile.csv",
        format!("First Name,Last Name,Headline\n{first},{last},Baker\n"),
    )
}

struct Held {
    key: TempDir,
    imports: BTreeMap<String, Vec<Kept>>,
    text: BTreeMap<String, Vec<(String, String)>>,
}

struct Review {
    lead: ProductPlan,
    plans: Vec<ProductPlan>,
}

impl Review {
    fn questions(&self) -> Vec<String> {
        let keys = self.lead.choices.iter().filter_map(|c| c["key"].as_str());
        keys.filter(|key| key.starts_with("chat_"))
            .map(str::to_owned)
            .collect()
    }

    fn offers(&self, key: &str) -> Vec<String> {
        let choice = self.lead.choices.iter().find(|c| c["key"] == key).unwrap();
        let values = choice["options"].as_array().unwrap().iter();
        values
            .map(|option| option["value"].as_str().unwrap().to_owned())
            .filter(|value| !value.is_empty() && value != "separate")
            .collect()
    }

    fn added(&self) -> usize {
        self.plans.iter().map(|plan| plan.entries).sum()
    }

    fn streams(&self) -> Vec<&str> {
        let plans = self.plans.iter().filter(|plan| !plan.files.is_empty());
        plans.map(|plan| plan.stream.as_str()).collect()
    }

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

    /// Who said what, in order.
    fn said(&self) -> Vec<(String, String)> {
        let text = |value: &Value| value.as_str().unwrap().to_owned();
        self.lines()
            .iter()
            .map(|(_, line)| (text(&line["speaker"]), text(&line["text"])))
            .collect()
    }

    fn titles(&self) -> Vec<&str> {
        let items = self.plans.iter().flat_map(|plan| &plan.items);
        items.map(|item| item["title"].as_str().unwrap()).collect()
    }

    fn says(&self, key: &str, count: &str) -> bool {
        self.lead.lines.contains(&plan::detail(key, count))
    }
}

impl Default for Held {
    fn default() -> Self {
        Self {
            key: tempfile::tempdir().unwrap(),
            imports: BTreeMap::new(),
            text: BTreeMap::new(),
        }
    }
}

impl Held {
    fn plan(&self, id: &str, files: &[File], choices: &[(&str, &str)]) -> Review {
        let journal = tempfile::tempdir().unwrap();
        let mut selection = BTreeMap::from([("chats".to_owned(), "all".to_owned())]);
        for (key, value) in choices {
            selection.insert((*key).to_owned(), (*value).to_owned());
        }
        let mut all = vec![(
            "Connections.csv",
            "First Name,Last Name,Connected On\n".to_owned(),
        )];
        all.extend_from_slice(files);
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let members: Vec<_> = all
            .iter()
            .map(|(name, data)| ascii(name, data.as_bytes()))
            .collect();
        file.write_all(&build_zip(&members)).unwrap();
        let found = read(&mut Export::open(file.path()).unwrap().unwrap()).unwrap();
        assert!(found.unreadable.is_empty() && found.bad_rows == 0);
        let zone = TimeZone::UTC;
        let mut lead = ProductPlan::new(SOURCE);
        let plans = chats::plan(
            &found.mail,
            &ensure_key(self.key.path()).unwrap(),
            self.imports.values().flatten().cloned().collect(),
            &Place {
                journal: journal.path(),
                selection: &selection,
                zone: &zone,
                today: date(2024, 3, 1),
                from: None,
                through: None,
                import_id: id,
            },
            2_000_000_000_000,
            &mut lead,
        )
        .unwrap();
        Review { lead, plans }
    }

    fn bring(&mut self, id: &str, files: &[File], choices: &[(&str, &str)]) -> Review {
        let review = self.plan(id, files, choices);
        if let Some(head) = review.plans.first() {
            let rows = serde_json::from_value(head.records.clone()).unwrap();
            self.imports.insert(id.to_owned(), rows);
        }
        let lines = review.lines().into_iter();
        let text = lines.map(|(stream, line)| (stream, line["text"].as_str().unwrap().to_owned()));
        self.text.insert(id.to_owned(), text.collect());
        review
    }

    /// The streams each words are held in.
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

    fn streams(&self) -> usize {
        let streams = self.text.values().flatten().map(|(stream, _)| stream);
        streams.collect::<std::collections::BTreeSet<_>>().len()
    }

    /// The same export again adds nothing and asks nothing.
    fn settled(&self, files: &[File]) {
        let again = self.plan("again", files, &[]);
        assert_eq!(again.added(), 0, "{:?}", again.said());
        assert_eq!(again.questions(), Vec::<String>::new());
    }
}

/// Four messages with one person, from `at`.
fn talk(chat: &str, with: Person, at: i64) -> Vec<Row> {
    vec![
        row(chat, with, ME, at, "are you coming on Friday?"),
        row(chat, ME, with, at + 1, "yes, I'll bring the café list"),
        row(chat, with, ME, at + 2, "great, seven at the harbour"),
        row(chat, with, ME, at + 9, "bring a coat"),
    ]
}

fn joined(parts: &[Vec<Row>]) -> File {
    messages(&parts.concat())
}

// Reading.

#[test]
fn a_chat_keeps_who_said_what_in_its_own_stream() {
    let files = [
        known(),
        joined(&[talk("c1", SAM, 0), talk("c2", DANA, DAY)]),
    ];
    let mut held = Held::default();
    let review = held.bring("1", &files, &[]);
    assert_eq!(review.streams().len(), 2);
    assert!(review.streams().iter().all(|s| linkedin_chat_stream(s)));
    let said = review.said();
    assert_eq!(said.len(), 8);
    for (who, words) in &said {
        assert_eq!(*who == "You", words.starts_with("yes"), "{who}: {words}");
    }
    let mut titles = review.titles();
    titles.sort_unstable();
    assert_eq!(titles, ["Dana Fox", "Sam Reyes"]);
    let days: Vec<&str> = review.plans[1..]
        .iter()
        .flat_map(|plan| plan.files.iter().map(|file| file.day.as_str()))
        .collect();
    assert!(days.contains(&"20210301") && days.contains(&"20210302"));
    held.settled(&files);
}

#[test]
fn words_that_look_like_markup_are_kept() {
    for text in [
        "Vec<String> is what I meant",
        "a < b",
        "if a<b && c>d then stop",
        "if a<b and c>d then stop",
        "R&amp;D budget",
        "use <T> here",
        "a <p and that is all",
        "tag <b is bold>",
        "<3 see you",
    ] {
        assert_eq!(body::plain(text), text);
    }
    for (text, plain) in [
        (
            "<p>Hello Robin,</p><p>see <b>you</b> soon</p>",
            vec!["Hello Robin,", "see you soon"],
        ),
        ("one<br>two<br/>three", vec!["one", "two", "three"]),
        ("<p>R&amp;D &lt;now&gt;</p>", vec!["R&D <now>"]),
        (
            "<p>Vec<String> and a < b</p>",
            vec!["Vec<String> and a < b"],
        ),
        (
            "<ol start=\"9223372036854775807\"><li>one</li><ol class=\"a\"><li>nested</li></ol><li>two</li></ol>",
            vec!["one", "nested", "two"],
        ),
        ("<ol class=\"a<b\"><li>one</li></ol>", vec!["one"]),
        ("<ol class=\"x\" <li>one</li></ol>", vec!["one"]),
        (
            "<ol>intro<li>x</li><p>para</p></ol>",
            vec!["intro", "x", "para"],
        ),
        (
            "<ul><li>eggs</li><li>flour</li></ul>",
            vec!["eggs", "flour"],
        ),
        (
            "see <a href=\"https://example.com/x?y=1\">the page</a>",
            vec!["see the page"],
        ),
        (
            "<div class=\"x\">inside</div> after",
            vec!["inside", "after"],
        ),
    ] {
        let read = body::plain(text);
        let mut from = 0;
        for part in plain {
            let at = read[from..].find(part);
            assert!(at.is_some(), "{text}: {read:?} has no {part:?}");
            from += at.unwrap() + part.len();
        }
        assert!(
            !read.contains("href") && !read.contains("example.com"),
            "{read}"
        );
    }
    let long = format!("<p>{}</p>", "word ".repeat(400));
    assert!(!body::plain(&long).contains('\n'));
    let deep = format!("{}deep{}", "<div>".repeat(3000), "</div>".repeat(3000));
    assert!(body::plain(&deep).contains("deep"));
    // Nothing but markup reads as nothing, so what came is kept.
    assert_eq!(body::plain("<p></p>"), "<p></p>");
}

#[test]
fn a_subject_shows_once_above_its_message_in_each_conversation() {
    let with = |mut row: Row, subject| {
        row.subject = subject;
        row
    };
    let rows = [
        with(row("c1", SAM, ME, 0, "first"), "The bakery"),
        with(row("c1", ME, SAM, 1, "second"), "RE: The bakery"),
        with(row("c1", SAM, ME, 2, "third"), "The van"),
        with(row("c2", SAM, ME, 3, "fourth"), "The van"),
        with(row("c2", ME, SAM, 4, ""), "Only a subject"),
    ];
    let files = [known(), messages(&rows)];
    let mut held = Held::default();
    let words: Vec<String> = held
        .bring("1", &files, &[])
        .said()
        .into_iter()
        .map(|(_, words)| words)
        .collect();
    assert_eq!(
        words,
        [
            "The bakery\n\nfirst",
            "second",
            "The van\n\nthird",
            "The van\n\nfourth",
            "Only a subject",
        ]
    );
    held.settled(&files);
    // A subject is no part of what makes a message the same.
    let bare = rows.map(|mut row| {
        if !row.words.is_empty() {
            row.subject = "";
        }
        row
    });
    held.settled(&[known(), messages(&bare)]);
}

#[test]
fn repeated_rows_are_one_message_and_two_people_are_two() {
    let mut rows = talk("c1", SAM, 0);
    rows.extend([rows[1].clone(), rows[2].clone()]);
    // The owner's row can come once with their address and once without.
    let mut bare = rows[1].clone();
    bare.from.1 = "";
    rows.push(bare);
    // So can the other person's, with only the two of them there.
    let mut bare = rows[2].clone();
    bare.from.1 = "";
    rows.push(bare);
    // And under no conversation, or under another one with the same person.
    for chat in ["", "c2"] {
        let mut again = rows[0].clone();
        again.chat = chat.to_owned();
        rows.push(again);
    }
    rows.push(row("c1", ME, SAM, 20, "ok"));
    rows.push(row("c1", SAM, ME, 20, "ok"));
    // In a group, a name that is one person's says whose a row is.
    let mut group = group("g1", ",");
    let sent = group.len();
    let mut bare = group.iter().find(|row| row.from == SAM).unwrap().clone();
    bare.from.1 = "";
    group.push(bare);
    let grouped = Held::default().plan("1", &[known(), messages(&group)], &[]);
    assert_eq!(grouped.added(), sent);
    let files = [known(), messages(&rows)];
    let mut held = Held::default();
    let said = held.bring("1", &files, &[]).said();
    assert_eq!(said.len(), 6, "{said:?}");
    held.settled(&files);
}

#[test]
fn an_export_without_messages_or_without_invitations_still_reads() {
    let held = Held::default();
    let none = held.plan("1", &[profile("Robin", "Vale")], &[]);
    assert!(none.plans.is_empty() && none.lead.choices.is_empty() && none.lead.ready);
    let only_chats = [profile("Robin", "Vale"), messages(&talk("c1", SAM, 0))];
    assert_eq!(held.plan("1", &only_chats, &[]).added(), 4);
    let only_notes = [notes(&[(SAM, 0, "we met at the market")])];
    let review = held.plan("1", &only_notes, &[]);
    assert_eq!(review.titles(), ["Sam Reyes"]);
    assert_eq!(
        review.said(),
        [("You".to_owned(), "we met at the market".to_owned())]
    );
    // With nothing the owner wrote, there is nothing to ask.
    let review = held.plan("1", &[known()], &[("chats", "")]);
    assert!(review.lead.ready && review.lead.choices.is_empty());
}

#[test]
fn drafts_and_chats_the_owner_never_wrote_in_are_left_out() {
    let mut draft = row("c1", ME, SAM, 5, "not sent");
    draft.draft = "Yes";
    let mut empty = row("c3", ME, DANA, 6, "");
    empty.words = String::new();
    let rows = [
        row("c1", SAM, ME, 0, "an offer"),
        draft,
        row("c3", DANA, ME, 5, "here is the file"),
        empty,
    ];
    let review = Held::default().plan("1", &[known(), messages(&rows)], &[]);
    // Sending only a file still counts as writing.
    assert_eq!(
        review.said(),
        [("Dana Fox".to_owned(), "here is the file".to_owned())]
    );
    let line = |key, n| review.lead.lines.contains(&chats::CHATS.detail(key, n));
    assert!(line("messagedrafts", "1") && line("notyours", "1") && line("wordless", "1"));
}

#[test]
fn rows_with_no_conversation_never_mix_two_people() {
    let mut rows = talk("", SAM, 0);
    rows.extend(talk("", DANA, 1));
    rows.push(row("", GONE, ME, 30, "who am I"));
    let mut group = row("", SAM, ME, 40, "to both of you");
    group.to = "Robin Vale, Dana Fox".to_owned();
    group.links = format!("{}, {}", ME.1, DANA.1);
    rows.push(group);
    let review = Held::default().plan("1", &[known(), messages(&rows)], &[]);
    assert_eq!(review.streams().len(), 2);
    for plan in &review.plans[1..] {
        let people: Vec<Value> = plan
            .files
            .iter()
            .flat_map(|file| file.contents.lines().next())
            .map(|line| serde_json::from_str::<Value>(line).unwrap()["people"].clone())
            .collect();
        assert!(people.iter().all(|p| p.as_array().unwrap().len() == 1));
    }
    assert!(
        review
            .lead
            .lines
            .contains(&chats::CHATS.detail("unplacedmessages", "2"))
    );
    assert_eq!(review.added(), 8);
}

fn group(chat: &str, separator: &str) -> Vec<Row> {
    let to = |names: [&str; 2], links: [&str; 2]| (names.join(", "), links.join(separator));
    let mut rows = vec![
        row(chat, SAM, ME, 0, "shall the three of us meet?"),
        row(chat, ME, SAM, 1, "yes, on Tuesday"),
        row(chat, DANA, ME, 2, "Tuesday is good"),
    ];
    (rows[0].to, rows[0].links) = to([ME.0, "Dana Fox, PhD"], [ME.1, DANA.1]);
    (rows[1].to, rows[1].links) = to([SAM.0, "Dana Fox, PhD"], [SAM.1, DANA.1]);
    (rows[2].to, rows[2].links) = to([ME.0, SAM.0], [ME.1, SAM.1]);
    rows
}

#[test]
fn groups_read_with_commas_in_names_and_either_separator() {
    for separator in [",", ", ", ";", "; ", " "] {
        let mut rows = group("g1", separator);
        rows.extend(talk("c1", SAM, DAY));
        let files = [known(), messages(&rows)];
        let mut held = Held::default();
        let review = held.bring("1", &files, &[]);
        assert_eq!(review.streams().len(), 2, "{separator:?}");
        assert!(review.titles().contains(&"Dana Fox, Sam Reyes"));
        held.settled(&files);
    }
    let mut rows = group("g1", ",");
    rows.iter_mut().for_each(|row| row.title = "Market day");
    let review = Held::default().plan("1", &[known(), messages(&rows)], &[]);
    assert_eq!(review.titles(), ["Market day"]);
}

/// Any arrangement of the tags this reads as markup, well formed or not.
#[test]
fn no_arrangement_of_tags_loses_a_word() {
    let mut seed = 7_u64;
    let mut next = |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % 1000).unwrap() % below
    };
    for _ in 0..4000 {
        let mut text = String::new();
        let mut words = Vec::new();
        for n in 0..2 + next(9) {
            let tag = body::TAGS[next(body::TAGS.len())];
            match next(6) {
                4 => text.push_str(&format!("<{tag} title=\"a<{tag}>b\">")),
                5 => text.push_str(&format!("<{tag} title=\"")),
                0 => text.push_str(&format!("<{tag}>")),
                1 => text.push_str(&format!("</{tag}>")),
                2 => text.push_str(&format!("<{tag} class=\"x\">")),
                _ => {
                    words.push(format!("w{n}q"));
                    text.push_str(&format!(" w{n}q "));
                }
            }
        }
        let read = body::plain(&text);
        // What an unclosed tag swallows is a browser's guess too.
        if text.contains("title=\"<") || text.contains("title=\" ") || text.ends_with("title=\"") {
            continue;
        }
        for word in &words {
            assert!(read.contains(word), "{text}: {read:?} has no {word}");
        }
    }
}

// The owner.

#[test]
fn the_owner_is_known_by_address_blank_rows_and_an_old_address() {
    let mut rows = talk("c1", SAM, 0);
    rows.push(row("c1", (ME.0, ""), SAM, 10, "no address here"));
    let old = (ME.0, "https://www.linkedin.com/in/robin-v-1987");
    rows.push(row("c2", old, DANA, 20, "from my old address"));
    rows.push(row("c2", DANA, old, 21, "found you"));
    let review = Held::default().plan("1", &[known(), messages(&rows)], &[]);
    let said = review.said();
    let who = |words: &str| said.iter().find(|(_, w)| w == words).unwrap().0.clone();
    assert_eq!(who("no address here"), "You");
    assert_eq!(who("from my old address"), "You");
    assert_eq!(who("found you"), "Dana Fox");
    assert!(
        review
            .lead
            .asides
            .iter()
            .any(|line| line.contains("Robin Vale"))
    );
}

#[test]
fn a_name_nobody_uses_is_asked_about_without_naming_anyone_in_the_answer() {
    let mut rows = talk("c1", SAM, 0);
    rows.extend(talk("c2", DANA, DAY));
    let held = Held::default();
    // The profile's name settles it.
    let files = [profile("Robin", "Vale"), messages(&rows)];
    assert_eq!(held.plan("1", &files, &[]).added(), 8);
    // A changed one does not.
    let files = [profile("Robin", "Archer"), messages(&rows)];
    let review = held.plan("1", &files, &[]);
    assert!(!review.lead.ready && review.added() == 0);
    let choice = review
        .lead
        .choices
        .iter()
        .find(|choice| choice["key"] == "you")
        .unwrap();
    let options = choice["options"].as_array().unwrap();
    let mine = options
        .iter()
        .find(|option| option["label"].as_str().unwrap().contains("Robin Vale"))
        .unwrap()["value"]
        .as_str()
        .unwrap();
    assert_ne!(mine, short(&["Robin Vale"]));
    let review = held.plan("1", &files, &[("you", mine)]);
    assert!(review.lead.ready);
    let own = review.said().iter().filter(|(who, _)| who == "You").count();
    assert_eq!((review.added(), own), (8, 2));
}

#[test]
fn a_chat_with_someone_of_the_owners_name_is_left_out_and_named() {
    let twin = (ME.0, "https://www.linkedin.com/in/another-robin");
    let mut rows = talk("c1", SAM, 0);
    rows.push(row("c2", twin, ME, 5, "we share a name"));
    rows.push(row("c2", ME, twin, 6, "we do"));
    let review = Held::default().plan("1", &[known(), messages(&rows)], &[]);
    assert_eq!(review.added(), 4);
    assert!(
        review
            .lead
            .asides
            .contains(&chats::CHATS.detail("twoyou", "Robin Vale")),
        "{:?}",
        review.lead.asides
    );
}

#[test]
fn a_namesake_is_never_the_owner_when_no_invitation_says_who_is() {
    let twin = (ME.0, "https://www.linkedin.com/in/another-robin");
    let mut rows = talk("c1", SAM, 0);
    // The owner has not answered, so the only sender of that name is not them.
    rows.push(row("c2", twin, ME, 5, "we share a name"));
    let files = [profile("Robin", "Vale"), messages(&rows)];
    let review = Held::default().plan("1", &files, &[]);
    assert_eq!(review.added(), 4);
    let left = chats::CHATS.detail("twoyou", "Robin Vale");
    assert!(review.lead.asides.contains(&left));
}

#[test]
fn someone_with_no_address_still_names_their_chat() {
    let plain = ("Dana Fox", "");
    let rows = talk("c1", plain, 0);
    let review = Held::default().plan("1", &[known(), messages(&rows)], &[]);
    assert_eq!(review.titles(), ["Dana Fox"]);
    // Nor do they have to have written.
    for to in ["Dana Fox", "Dana Fox, Sam Reyes"] {
        let mut row = row("c1", ME, plain, 0, "are you there?");
        row.to = to.to_owned();
        let review = Held::default().plan("1", &[known(), messages(&[row])], &[]);
        assert_eq!(review.titles(), [to]);
    }
}

// Sameness.

#[test]
fn both_archives_in_either_order_bring_in_chats_once() {
    let basic = vec![known(), messages(&talk("c1", SAM, 0))];
    let mut complete = vec![profile("Robin", "Vale"), messages(&talk("c1", SAM, 0))];
    complete.push(notes(&[(SAM, -30, "we met at the market")]));
    for (first, second, more) in [(&basic, &complete, 1), (&complete, &basic, 0)] {
        let mut held = Held::default();
        held.bring("1", first, &[]);
        let review = held.bring("2", second, &[]);
        assert_eq!((review.added(), review.questions().len()), (more, 0));
        assert!(held.once() && held.streams() == 1);
    }
}

#[test]
fn two_messages_in_one_second_are_not_an_edit() {
    // One conversation of a closed account, then another in the same second.
    let mut rows = talk("c1", SAM, 0);
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    // The owner writes nothing at that second, so this is not their edit.
    rows.push(row("c1", ME, SAM, 2, "and I say this"));
    let files = [known(), messages(&rows)];
    assert_eq!(held.bring("2", &files, &[]).added(), 1);
    held.settled(&files);
    // The same person's other words at that second are.
    rows[3].words = "bring a warm coat".to_owned();
    let review = held.plan("3", &[known(), messages(&rows)], &[]);
    assert_eq!(review.added(), 0);
    let line = chats::CHATS.detail("messagesedited", "1");
    assert!(review.lead.lines.contains(&line));
    // The owner's old rows keep a name they no longer go by, with no address.
    let mut rows = talk("c1", SAM, 0);
    for row in rows.iter_mut().filter(|row| row.from == ME) {
        row.from.1 = "";
    }
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    rows.push(row("c1", SAM, ("Robin Hale", ME.1), 40, "see you soon"));
    let files = [profile("Robin", "Hale"), known(), messages(&rows)];
    assert_eq!(held.bring("2", &files, &[]).added(), 1);
    held.settled(&files);
    // Two people say the same word in one second, and one of them is held.
    for turned in [false, true] {
        let mut rows = talk("c1", SAM, 0);
        rows.push(row("c1", ME, SAM, 20, "ok"));
        let mut held = Held::default();
        held.bring("1", &[known(), messages(&rows)], &[]);
        let at = rows.len() - usize::from(turned);
        rows.insert(at, row("c1", SAM, ME, 20, "ok"));
        let files = [known(), messages(&rows)];
        assert_eq!(held.bring("2", &files, &[]).added(), 1);
        held.settled(&files);
    }
    // A reply in the same minute as a stored note is a reply.
    let mut held = Held::default();
    held.bring("1", &[notes(&[(SAM, 0, "we met at the market")])], &[]);
    let files = [known(), messages(&[row("c1", SAM, ME, 0, "we did")])];
    assert_eq!(held.bring("2", &files, &[]).added(), 1);
}

fn renamed(rows: &[Row], from: &str, to: &str) -> Vec<Row> {
    rows.iter()
        .cloned()
        .map(|mut row| {
            if row.chat == from {
                row.chat = to.to_owned();
            }
            row
        })
        .collect()
}

/// The same rows once `person` shows another address, or none.
fn moved(rows: &[Row], person: Person, now: Person) -> Vec<Row> {
    rows.iter()
        .cloned()
        .map(|mut row| {
            if row.from == person {
                row.from = now;
            }
            if row.links == person.1 {
                row.links = now.1.to_owned();
                row.to = now.0.to_owned();
            }
            row
        })
        .collect()
}

const NEW_SAM: Person = ("Sam Reyes", "https://www.linkedin.com/in/samreyes-2");

#[test]
fn every_conversation_id_changed_matches_people_and_asks_about_groups() {
    let mut rows = talk("c1", SAM, 0);
    rows.extend(group("g1", ",").into_iter().map(|mut row| {
        row.at += 2 * DAY;
        row
    }));
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    let rows = renamed(&renamed(&rows, "c1", "x9"), "g1", "x8");
    let files = [known(), messages(&rows)];
    let review = held.bring("2", &files, &[]);
    assert_eq!((review.added(), review.questions().len()), (0, 1));
    let key = &review.questions()[0];
    let offer = &review.offers(key)[0];
    held.bring("3", &files, &[(key, offer)]);
    assert!(held.once());
    held.settled(&files);
}

#[test]
fn a_changed_group_that_agrees_only_in_the_owners_words_is_asked_about() {
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&group("g1", ","))], &[]);
    // The others' messages are gone and one of them has closed their account.
    let mut one = row("g2", ME, SAM, 1, "yes, on Tuesday");
    one.to = "Sam Reyes, LinkedIn Member".to_owned();
    let gone = row("g2", GONE, ME, 3, "a later one");
    let review = held.plan("2", &[known(), messages(&[one, gone])], &[]);
    assert_eq!((review.added(), review.questions().len()), (0, 1));
}

#[test]
fn a_changed_address_is_known_by_its_conversation_and_both_changed_is_asked() {
    let rows = talk("c1", SAM, 0);
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    let now = moved(&rows, SAM, NEW_SAM);
    held.settled(&[known(), messages(&now)]);
    let both = [known(), messages(&renamed(&now, "c1", "c9"))];
    let review = held.plan("2", &both, &[]);
    assert_eq!((review.added(), review.questions().len()), (0, 1));
}

#[test]
fn conversations_with_one_person_are_one_stream_and_a_third_adds_to_it() {
    let mut rows = talk("c1", SAM, 0);
    rows.push(row("c2", ME, SAM, 3 * DAY, "a second conversation"));
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    assert_eq!(held.streams(), 1);
    rows.push(row("c3", SAM, ME, 5 * DAY, "and a third"));
    rows.push(row("c1", SAM, ME, 6 * DAY, "back to the first"));
    let files = [known(), messages(&rows)];
    let review = held.bring("2", &files, &[]);
    assert!(review.questions().is_empty());
    // The third alone shares no time and no id: only the person ties it.
    assert_eq!((held.streams(), review.added()), (1, 2));
    held.settled(&files);
    // Two joined conversations arrive once the person's address is gone.
    let gone = [known(), messages(&moved(&rows, SAM, GONE))];
    held.settled(&gone);
}

/// Two stored chats that turn out to be with one person: the second arrived
/// while the person's account was hidden.
fn two_pieces() -> (Held, Vec<Row>) {
    let first = talk("c1", SAM, 0);
    let mut later = talk("c2", SAM, 9 * DAY);
    later
        .iter_mut()
        .for_each(|row| row.words.push_str(" (May)"));
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&first)], &[]);
    held.bring("2", &[known(), messages(&moved(&later, SAM, GONE))], &[]);
    assert_eq!((held.streams(), held.once()), (2, true));
    (held, [first, later].concat())
}

#[test]
fn two_stored_pieces_of_one_chat_join_when_an_export_meets_both() {
    let (mut held, mut rows) = two_pieces();
    rows.push(row("c2", SAM, ME, 20 * DAY, "one more"));
    let files = [known(), messages(&rows)];
    let review = held.bring("3", &files, &[]);
    assert!(review.questions().is_empty());
    assert_eq!(review.added(), 1);
    assert!(held.once());
    held.settled(&files);
}

/// One person's address, with two chats the owner said are separate.
fn told_apart() -> (Held, Vec<Row>, Vec<Row>) {
    let old = talk("c1", SAM, 0);
    let mut new = vec![
        row("c2", SAM, ME, 2, "great, seven at the harbour"),
        row("c2", ME, SAM, 5, "who is this?"),
        row("c2", SAM, ME, 6, "someone new at this address"),
    ];
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&old)], &[]);
    // It says something the first chat also says, so it has to be asked about.
    let arrives = moved(&new, SAM, NEW_SAM);
    let files = [known(), messages(&arrives)];
    let review = held.plan("2", &files, &[]);
    let [key] = &review.questions()[..] else {
        panic!("{:?}", review.said())
    };
    held.bring("2", &files, &[(key, "separate")]);
    assert_eq!(held.streams(), 2);
    new = arrives;
    (held, old, new)
}

#[test]
fn chats_the_owner_told_apart_stay_apart_under_one_address() {
    let (mut held, old, new) = told_apart();
    let both = [old.clone(), new.clone()].concat();
    held.settled(&[known(), messages(&both)]);
    // The address becomes the first person's: both conversations show one link.
    let mut both = [old, moved(&new, NEW_SAM, SAM)].concat();
    both.push(row("c1", SAM, ME, 3 * DAY, "to the first"));
    both.push(row("c2", SAM, ME, 3 * DAY, "to the second"));
    let files = [known(), messages(&both)];
    let review = held.bring("3", &files, &[]);
    assert!(review.questions().is_empty());
    assert_eq!(review.added(), 2);
    let all = held.all();
    assert_eq!(all["to the first"], all["bring a coat"]);
    assert_eq!(all["to the second"], all["who is this?"]);
    held.settled(&files);
}

#[test]
fn a_separate_answer_on_a_short_range_reaches_the_older_messages() {
    let mut rows = talk("c1", SAM, 0);
    rows.push(row("c1", SAM, ME, 2 * YEAR, "same words, later"));
    let mut other = vec![
        row("c2", NEW_SAM, ME, 1, "an older one"),
        row("c2", ME, NEW_SAM, 3, "and mine"),
        row("c2", NEW_SAM, ME, 2 * YEAR, "same words, later"),
    ];
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    let files = [known(), messages(&other)];
    let year = ("chats", "1");
    let review = held.plan("2", &files, &[year]);
    let key = review.questions()[0].clone();
    let review = held.bring("2", &files, &[year, (&key, "separate")]);
    assert_eq!(review.added(), 1);
    other.push(row("c2", NEW_SAM, ME, 2 * YEAR + 5, "newest"));
    let files = [known(), messages(&other)];
    let review = held.bring("3", &files, &[]);
    assert!(review.questions().is_empty());
    let all = held.all();
    assert_eq!(all["an older one"], all["newest"]);
    assert_eq!(held.streams(), 2);
    held.settled(&files);
}

#[test]
fn a_picked_chat_then_a_hidden_follow_up_copies_nothing() {
    let first = talk("c1", SAM, 0);
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&first)], &[]);
    // Both ids changed: the owner says it is the same chat.
    let changed = renamed(&moved(&first, SAM, NEW_SAM), "c1", "c5");
    let files = [known(), messages(&changed)];
    let review = held.plan("2", &files, &[]);
    let key = review.questions()[0].clone();
    let offer = review.offers(&key)[0].clone();
    held.bring("2", &files, &[(&key, &offer)]);
    let follow = vec![
        row("c6", ME, NEW_SAM, 4 * DAY, "how was it?"),
        row("c6", NEW_SAM, ME, 4 * DAY + 1, "wonderful"),
    ];
    held.bring(
        "3",
        &[known(), messages(&moved(&follow, NEW_SAM, GONE))],
        &[],
    );
    let files = [known(), joined(&[changed, follow])];
    held.settled(&files);
    assert!(held.once());
}

#[test]
fn once_a_group_always_a_group() {
    let rows = group("g1", ",");
    let mut held = Held::default();
    held.bring("1", &[known(), joined(&[rows, talk("c1", SAM, DAY)])], &[]);
    assert_eq!(held.streams(), 2);
    // Dana left and the group shows one other person.
    let mut one = vec![
        row("g1", SAM, ME, 0, "shall the three of us meet?"),
        row("g1", ME, SAM, 1, "yes, on Tuesday"),
        row("g1", SAM, ME, 3 * DAY, "just us now"),
    ];
    one.extend(talk("c1", SAM, DAY));
    let files = [known(), messages(&one)];
    let review = held.bring("2", &files, &[]);
    assert!(review.questions().is_empty());
    let all = held.all();
    assert_eq!(all["just us now"], all["Tuesday is good"]);
    assert_ne!(all["just us now"], all["bring a coat"]);
    held.settled(&files);
}

/// The second member of a group shows only in a list of names. A later export
/// lists one person, who also has a chat of their own.
#[test]
fn what_could_have_been_a_group_never_joins_a_private_chat() {
    let mut listed = vec![
        row("g1", SAM, ME, DAY, "the two of you should talk"),
        row("g1", ME, SAM, DAY + 1, "happy to"),
    ];
    let private = talk("c1", SAM, 0);
    for (list, linked) in [
        ("Sam Reyes, LinkedIn Member", true),
        ("Sam Reyes, Dana Fox", true),
        // With no address for anyone.
        ("Sam Reyes, LinkedIn Member", false),
        ("Sam Reyes, Dana Fox", false),
    ] {
        listed[1].to = list.to_owned();
        let mut first = listed.clone();
        if !linked {
            first.remove(0);
            first[0].links = String::new();
        }
        for with_private in [true, false] {
            let mut held = Held::default();
            let mut rows = vec![first.clone()];
            rows.extend(with_private.then(|| private.clone()));
            held.bring("1", &[known(), joined(&rows)], &[]);
            assert_eq!(held.streams(), rows.len());
            let mut alone = listed.clone();
            alone[1].to = SAM.0.to_owned();
            alone.push(row("g1", SAM, ME, 2 * DAY, "to the group"));
            let mut rows = [alone, private.clone()].concat();
            rows.push(row("c1", SAM, ME, 2 * DAY + 5, "to you"));
            let files = [known(), messages(&rows)];
            let review = held.bring("2", &files, &[]);
            assert_eq!(review.questions().len(), 0);
            let all = held.all();
            assert_eq!(all["to the group"], all["happy to"]);
            assert_eq!(all["to you"], all["bring a coat"]);
            assert_ne!(all["to you"], all["to the group"]);
            assert!(held.once() && held.streams() == 2);
            held.settled(&files);
        }
    }
    // A comma in one person's name: their own reply later says it is a name.
    let doctor = ("Sam Reyes, MBA", SAM.1);
    let mut rows = vec![row("c1", ME, doctor, 0, "are you in on Monday?")];
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    rows.push(row("c1", doctor, ME, 5, "I am"));
    rows.push(row("c2", ME, doctor, DAY, "a second conversation"));
    let files = [known(), messages(&rows)];
    held.bring("2", &files, &[]);
    assert_eq!(held.streams(), 1);
    // They change their name, and it is still settled.
    let rows = moved(&rows, doctor, SAM);
    held.settled(&[known(), messages(&rows)]);
    assert_eq!(
        held.plan("3", &[known(), messages(&rows)], &[])
            .streams()
            .len(),
        0
    );
    // Or their name changes before they answer, and the words were also a note.
    let words = "we met at the market";
    let rows = [row("c1", ME, doctor, 10, words)];
    for noted in [false, true] {
        let mut held = Held::default();
        let mut files = vec![known(), messages(&rows)];
        if noted {
            files[0] = notes(&[(doctor, 0, words)]);
        }
        held.bring("1", &files, &[]);
        assert!(held.once());
        let rows = [
            row("c1", ME, SAM, 10, words),
            row("c1", SAM, ME, 15, "we did"),
        ];
        let files = [notes(&[(SAM, 0, words)]), messages(&rows)];
        assert_eq!(held.bring("2", &files, &[]).added(), 1);
        assert!(held.once() && held.streams() == 1);
        held.settled(&files);
    }
}

#[test]
fn a_note_goes_only_to_the_told_apart_chat_that_has_it() {
    let (mut held, old, new) = told_apart();
    // The second person was sent a note, and it is stored in their chat.
    let words = "nice to meet you";
    let note = |to| notes(&[(to, 4, words)]);
    let files = [note(NEW_SAM), joined(&[old.clone(), new.clone()])];
    let review = held.bring("3", &files, &[]);
    assert_eq!((review.added(), review.questions().len()), (1, 0));
    assert_eq!(held.all()[words], held.all()["who is this?"]);
    // Then both chats show one address.
    let both = [old, moved(&new, NEW_SAM, SAM)].concat();
    let files = [note(SAM), messages(&both)];
    held.settled(&files);
    // Nothing says which of them a new note is for, so it is left out, counted.
    let later = notes(&[(SAM, 4, words), (SAM, 5 * DAY, "hello again")]);
    let line = chats::CHATS.detail("namelessnotes", "1");
    let first = held.plan("4", &[later.clone(), messages(&both)], &[]);
    assert_eq!((first.added(), first.questions().len()), (0, 0));
    assert!(first.lead.lines.contains(&line));
    // The export that shows them at one address is also how the journal knows.
    assert_eq!(held.bring("both", &files, &[]).added(), 0);
    for both in [Vec::new(), both] {
        let mut files = vec![later.clone()];
        files.extend((!both.is_empty()).then(|| messages(&both)));
        let review = held.bring("4", &files, &[]);
        assert_eq!((review.added(), review.questions().len()), (0, 0));
        assert!(review.lead.lines.contains(&line));
    }
}

#[test]
fn someone_with_a_friends_old_address_never_shares_a_stream_with_them() {
    let friend = talk("c1", SAM, 0);
    let stranger = vec![
        row("c7", SAM, ME, 2, "hello, I sell boats"),
        row("c7", ME, SAM, 3, "no thank you"),
    ];
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&friend)], &[]);
    // The friend's own chat has their new address.
    let both = [moved(&friend, SAM, NEW_SAM), stranger.clone()].concat();
    let review = held.plan("2", &[known(), messages(&both)], &[]);
    assert_eq!((review.added(), review.questions().len()), (0, 1));
    let alone = held.plan("2", &[known(), messages(&stranger)], &[]);
    assert_eq!((alone.added(), alone.questions().len()), (0, 1));
    let key = alone.questions()[0].clone();
    let files = [known(), messages(&both)];
    held.bring("2", &files, &[(&key, "separate")]);
    let all = held.all();
    assert_ne!(all["no thank you"], all["bring a coat"]);
    held.settled(&files);
}

#[test]
fn a_group_with_a_hidden_member_never_joins_the_visible_ones_chat() {
    let doctor = ("Sam Reyes, MBA", SAM.1);
    let hidden = |who: Person| {
        let mut rows = vec![
            row("g1", who, ME, DAY, "the two of you should talk"),
            row("g1", ME, who, DAY + 1, "happy to"),
            row("g1", GONE, ME, DAY + 2, "me too"),
        ];
        rows[1].to = format!("{}, LinkedIn Member", who.0);
        rows
    };
    // With no message from the hidden member, only the list of names tells.
    let quiet = |who| hidden(who)[..2].to_vec();
    for who in [SAM, doctor] {
        for rows in [hidden(who), quiet(who)] {
            let files = [known(), joined(&[rows, talk("c1", who, 0)])];
            let mut held = Held::default();
            held.bring("1", &files, &[]);
            assert_eq!(held.streams(), 2, "{}", who.0);
            held.settled(&files);
        }
    }
    // One person with a comma in their name is still one person.
    let mut rows = talk("c1", doctor, 0);
    rows.push(row("c2", ME, doctor, DAY, "a second conversation"));
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    assert_eq!(held.streams(), 1);
}

#[test]
fn an_unanswered_chat_waits_while_another_is_written() {
    let rows = [talk("c1", SAM, 0), talk("c2", DANA, 2 * DAY)].concat();
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    let dana = ("Dana Fox", "https://www.linkedin.com/in/dana-2");
    let mut rows = moved(&moved(&rows, SAM, NEW_SAM), DANA, dana);
    rows = renamed(&renamed(&rows, "c1", "c8"), "c2", "c9");
    rows.push(row("c8", ME, NEW_SAM, 4 * DAY, "new to Sam"));
    rows.push(row("c9", ME, dana, 4 * DAY, "new to Dana"));
    let files = [known(), messages(&rows)];
    let review = held.plan("2", &files, &[]);
    let keys = review.questions();
    assert_eq!(keys.len(), 2);
    let offer = review.offers(&keys[0])[0].clone();
    let review = held.bring("2", &files, &[(&keys[0], &offer)]);
    assert_eq!(review.added(), 1);
    assert_eq!(held.plan("3", &files, &[]).questions(), [keys[1].clone()]);
    let kept: usize = held.text.values().map(Vec::len).sum();
    assert_eq!((kept, held.streams()), (9, 2));
}

#[test]
fn a_deleted_import_comes_back() {
    let part = |n: i64| {
        let mut rows = talk("c1", SAM, n * 9 * DAY);
        rows.iter_mut()
            .for_each(|row| row.words.push_str(&format!(" {n}")));
        rows
    };
    let upto = |n: i64| [known(), joined(&(0..n).map(part).collect::<Vec<_>>())];
    let mut held = Held::default();
    for n in 1..=3 {
        assert_eq!(held.bring(&n.to_string(), &upto(n), &[]).added(), 4);
    }
    for gone in ["2", "1", "3"] {
        held.imports.remove(gone);
        held.text.remove(gone);
        let back = held.bring(&format!("{gone}b"), &upto(3), &[]);
        assert!(back.questions().is_empty());
        assert_eq!((back.added(), held.streams(), held.once()), (4, 1, true));
    }
}

#[test]
fn a_lost_key_copies_nothing_silently() {
    let words = "we met at the market";
    let copy = row("c1", ME, SAM, 5, words);
    let export = [
        notes(&[(SAM, 0, words)]),
        messages(std::slice::from_ref(&copy)),
    ];
    for first in [
        vec![known(), messages(&talk("c1", SAM, 0))],
        vec![known(), messages(&group("g1", ","))],
        vec![notes(&[(SAM, 0, words)])],
        export.to_vec(),
    ] {
        let mut held = Held::default();
        let stored = held.bring("1", &first, &[]).added();
        assert!(stored > 0);
        held.key = tempfile::tempdir().unwrap();
        let again = if first.len() == 1 {
            export.to_vec()
        } else {
            first
        };
        let review = held.plan("2", &again, &[]);
        assert_eq!((review.added(), review.questions().len()), (0, 1));
        let key = &review.questions()[0];
        let offer = &review.offers(key)[0];
        assert_eq!(held.bring("2", &again, &[(key, offer)]).added(), 0);
        held.settled(&again);
    }
}

// Notes.

const HELLO: &str = "we met at the market";

#[test]
fn a_note_and_its_copy_in_the_chat_are_one_message() {
    let note = |at| notes(&[(SAM, at, HELLO)]);
    let chat = |at| {
        messages(&[
            row("c1", ME, SAM, at, HELLO),
            row("c1", SAM, ME, at + 30, "I remember!"),
        ])
    };
    for apart in [0, 1, 7 * 60, -7 * 60, DAY] {
        let together = [note(0), chat(apart)];
        let mut held = Held::default();
        held.bring("1", &together, &[]);
        assert!(held.once(), "{apart}: {:?}", held.all());
        held.settled(&together);
        for (first, second) in [
            (vec![note(0)], vec![known(), chat(apart)]),
            (vec![known(), chat(apart)], vec![note(0)]),
            (vec![note(0)], together.to_vec()),
            (vec![known(), chat(apart)], together.to_vec()),
        ] {
            let mut held = Held::default();
            held.bring("1", &first, &[]);
            let review = held.bring("2", &second, &[]);
            assert!(review.questions().is_empty(), "{apart}");
            assert!(
                held.once() && held.streams() == 1,
                "{apart}: {:?}",
                held.all()
            );
            held.settled(&together);
        }
    }
    let far = [note(0), chat(DAY + 2)];
    let mut held = Held::default();
    held.bring("1", &far, &[]);
    assert_eq!((held.all()[HELLO].len(), held.streams()), (2, 1));
    held.settled(&far);
}

#[test]
fn a_note_a_message_and_a_reply_over_three_exports_are_one_stream() {
    let doctor = ("Sam Reyes, MBA", SAM.1);
    let note = notes(&[(doctor, 0, HELLO)]);
    let mut held = Held::default();
    held.bring("1", std::slice::from_ref(&note), &[]);
    let mut rows = vec![row("c1", ME, doctor, 3 * DAY, "are you in on Monday?")];
    let review = held.bring("2", &[note.clone(), messages(&rows)], &[]);
    assert_eq!((review.added(), review.questions().len()), (1, 0));
    rows.push(row("c1", doctor, ME, 4 * DAY, "I am"));
    let files = [note, messages(&rows)];
    let review = held.bring("3", &files, &[]);
    assert_eq!((review.added(), review.questions().len()), (1, 0));
    assert_eq!((held.streams(), held.once()), (1, true));
    held.settled(&files);
}

#[test]
fn one_note_to_two_people_is_two_streams() {
    let files = [notes(&[(SAM, 0, HELLO), (DANA, 0, HELLO)])];
    let mut held = Held::default();
    let review = held.bring("1", &files, &[]);
    assert_eq!((review.added(), held.streams()), (2, 2));
    held.settled(&files);
}

#[test]
fn the_same_words_sent_again_much_later_are_written() {
    for chat in [vec![], vec![row("c1", ME, SAM, 1, HELLO)]] {
        let mut rows = chat;
        rows.push(row("c1", SAM, ME, 60, "hello"));
        let note = notes(&[(SAM, 0, HELLO)]);
        let mut held = Held::default();
        held.bring("1", &[note.clone(), messages(&rows)], &[]);
        rows.push(row("c1", ME, SAM, YEAR, HELLO));
        let files = [note, messages(&rows)];
        assert_eq!(held.bring("2", &files, &[]).added(), 1);
        assert_eq!(held.all()[HELLO].len(), 2);
        held.settled(&files);
    }
}

#[test]
fn the_other_persons_same_words_do_not_stand_for_the_note() {
    let files = [
        notes(&[(SAM, 0, HELLO)]),
        messages(&[row("c1", SAM, ME, 5, HELLO)]),
    ];
    let mut held = Held::default();
    let mut said = held.bring("1", &files, &[]).said();
    said.sort();
    let both = [SAM.0, "You"].map(|who| (who.to_owned(), HELLO.to_owned()));
    assert_eq!(said, both);
    held.settled(&files);
}

#[test]
fn a_reply_joins_a_stored_note_the_export_no_longer_has() {
    let mut held = Held::default();
    held.bring("1", &[notes(&[(SAM, 0, HELLO)])], &[]);
    let files = [known(), messages(&[row("c1", SAM, ME, 60, "hello Robin")])];
    let review = held.bring("2", &files, &[]);
    // The owner wrote nothing here, but the chat is one they wrote in.
    assert_eq!((review.added(), review.questions().len()), (1, 0));
    assert_eq!(held.streams(), 1);
    held.settled(&files);
}

#[test]
fn a_note_to_someone_with_no_address_is_counted() {
    let files = [notes(&[(GONE, 0, HELLO), (SAM, 5, "hello")])];
    let mut held = Held::default();
    let review = held.bring("1", &files, &[]);
    assert_eq!(review.added(), 1);
    let line = chats::CHATS.detail("namelessnotes", "1");
    assert!(review.lead.lines.contains(&line));
    held.settled(&files);
}

// Safety.

#[test]
fn no_range_means_not_ready_and_nothing_planned() {
    let files = [known(), messages(&talk("c1", SAM, 0))];
    let held = Held::default();
    let review = held.plan("1", &files, &[("chats", "")]);
    assert!(!review.lead.ready && review.added() == 0);
    let review = held.plan("1", &files, &[("chats", "none")]);
    assert!(review.lead.ready && review.added() == 0);
    assert!(
        review
            .lead
            .lines
            .contains(&chats::CHATS.detail("chats", "1"))
    );
    let review = held.plan("1", &files, &[("chats", "1")]);
    assert_eq!(review.added(), 0);
}

#[test]
fn receipts_hold_no_words_names_addresses_or_plain_digests() {
    let rows = [talk("conv-77", SAM, 0), group("group-88", ",")].concat();
    let files = [notes(&[(DANA, 0, HELLO)]), messages(&rows)];
    let mut held = Held::default();
    let first = held.bring("1", &files, &[]);
    let changed = renamed(&moved(&rows, SAM, NEW_SAM), "conv-77", "conv-99");
    let files = [known(), messages(&changed)];
    let review = held.plan("2", &files, &[]);
    let key = review.questions()[0].clone();
    let second = held.plan("2", &files, &[(&key, "separate")]);
    let mut kept = String::new();
    for review in [&first, &second] {
        kept.push_str(&format!(
            "{}{:?}{key}",
            review.plans[0].records, review.lead.lines
        ));
        kept.push_str(&review.streams().join(" "));
    }
    let digest = |text: &str| {
        use sha2::{Digest, Sha256};
        format!("{:x}", Sha256::digest(text.as_bytes()))[..12].to_owned()
    };
    for private in [
        "Sam",
        "Reyes",
        "Dana",
        "Robin",
        "linkedin.com",
        "sam-reyes",
        "conv-77",
        "conv-99",
        "group-88",
        "market",
        "harbour",
        "coat",
    ] {
        assert!(!kept.contains(private), "{private}");
    }
    for private in [
        SAM.0,
        DANA.0,
        ME.0,
        SAM.1,
        "linkedin.com/in/sam-reyes",
        "conv-77",
        "group-88",
    ] {
        for code in [short(&[private]), digest(private)] {
            assert!(!kept.contains(&code), "{private}");
        }
    }
    // Alone, and together as Messenger's receipts hold a chat's names.
    let names = [
        &[SAM.0][..],
        &[DANA.0],
        &[ME.0],
        &[DANA.0, SAM.0],
        &[SAM.0, DANA.0],
        &[DANA.0, ME.0, SAM.0],
    ]
    .map(|names| serde_json::to_string(&crate::chats::says(names)));
    for name in names {
        assert!(!kept.contains(name.unwrap().trim_matches('"')));
    }
}

#[test]
fn a_chat_never_stops_the_rest_of_an_import() {
    let files = [
        known(),
        messages(&[
            row("c1", ME, SAM, 0, "<p>fine</p>"),
            row(
                "c1",
                SAM,
                ME,
                1,
                &format!("{}<b>x</b>", "<table><tr><td>".repeat(500)),
            ),
            row("c1", SAM, ME, 2, "\u{0}\u{7}bell"),
        ]),
    ];
    let review = Held::default().plan("1", &files, &[]);
    assert_eq!(review.added(), 3);
    assert!(!review.says("undated", "1"));
}

#[test]
fn a_chat_says_how_many_others_are_in_it() {
    let others = |rows: &[Row]| {
        let review = Held::default().plan("1", &[known(), messages(rows)], &[]);
        let header = review.plans[1].files[0].contents.lines().next().unwrap();
        serde_json::from_str::<Value>(header).unwrap()["others"].clone()
    };
    assert_eq!(others(&talk("c1", SAM, 0)), 1);
    assert_eq!(others(&talk("c1", GONE, 0)), 1);
    assert_eq!(others(&group("g1", ",")), 2);
    // A second name for one person is still one person.
    let mut renamed = talk("c1", SAM, 0);
    renamed[0].from.0 = "Sam Reyes-Hart";
    assert_eq!(others(&renamed), 1);
    // The list may hold someone else, and is never shown as one person's name.
    let mut listed = row("c1", ME, SAM, 0, "hello both");
    listed.to = "Sam Reyes, Dana Fox".to_owned();
    assert_eq!(others(&[listed.clone()]), 2);
    listed.title = "Market day";
    listed.links = String::new();
    let header = |held: &Held, export: &str, rows: &[Row]| {
        let review = held.plan(export, &[known(), messages(rows)], &[]);
        let text = &review.plans[1].files[0].contents;
        serde_json::from_str::<Value>(text.lines().next().unwrap()).unwrap()
    };
    let told = header(&Held::default(), "1", &[listed.clone()]);
    assert_eq!(told["title"], "Market day");
    assert_eq!((&told["people"], &told["others"]), (&json!([]), &json!(2)));
    // A later export that shows one of them does not make it a private chat.
    listed.title = "";
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&[listed.clone()])], &[]);
    listed.to = SAM.0.to_owned();
    let mut rows = vec![listed, row("c1", ME, SAM, DAY, "congratulations Dana")];
    assert_eq!(header(&held, "2", &rows)["others"], 2);
    // Their own reply under that very name does.
    let doctor = ("Sam Reyes, MBA", SAM.1);
    rows = vec![row("c1", ME, doctor, 0, "are you in on Monday?")];
    let mut held = Held::default();
    held.bring("1", &[known(), messages(&rows)], &[]);
    rows.push(row("c1", doctor, ME, DAY, "I am"));
    assert_eq!(header(&held, "2", &rows)["others"], 1);
}
