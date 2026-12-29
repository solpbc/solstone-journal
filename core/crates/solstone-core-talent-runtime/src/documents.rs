// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ops::Range;

use serde_json::{Map, Value};
use solstone_core_format::content::AdmittedCategory;
use solstone_core_transcripts::TranscriptLayout;

use crate::contract::GateDecision;
use crate::floor_reading::{
    FloorReading, FloorReadingOutcome, document_built_event, document_not_built_event,
    floor_budget, shares_of,
};
use crate::prepare::SPARSE_INPUT_NOTE;
use crate::{ExecutionContext, PreparedTalent, StageError};

/// A page's opening lines, at the least, worth showing a reader.
const MIN_EXCERPT_TOKENS: u32 = 60;
const PAGE_HEADING: &str = "\n## Page ";
/// The longest note about what a shortened file shows, in tokens.
const NOTE_TOKENS: u32 = 96;
/// Under this much room, a file's opening says more than scattered passages.
const MIN_SAMPLED_TOKENS: u32 = 512;
/// The longest passage of a file with no pages, near the length of a short page.
const PASSAGE_CHARS: usize = 1_500;
const GAP: &str = " …\n\n";

pub fn gate(
    prepared: &PreparedTalent,
    _context: &ExecutionContext,
) -> Result<GateDecision, StageError> {
    // Callable hosts do not project request.env into the host environment.
    // The prepared request carries the same bound stream in every host.
    Ok(gate_stream_in(
        prepared.skip_locale(),
        prepared
            .config
            .get("stream")
            .and_then(serde_json::Value::as_str),
    ))
}

fn gate_stream_in(locale: &str, stream: Option<&str>) -> GateDecision {
    if stream == Some("import.document") {
        GateDecision::Proceed
    } else {
        GateDecision::Skip(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.talent.hook.document.stream",
            &[],
        ))
    }
}

/// Where each file sits in the transcript, and how many are documents.
///
/// A document or a note is a file in any segment. In a watched folder's segment
/// everything is, so a long transcript or a large batch of pictures shares the
/// room too. The renderer says where an entry starts and what kind it is,
/// because a file can hold a line shaped like any heading.
pub(crate) fn files(
    transcript: &str,
    from_folder: bool,
    layout: &TranscriptLayout,
) -> (Vec<Range<usize>>, usize) {
    // The layout is measured before the note about limited input goes in front.
    let shift = if transcript.starts_with(SPARSE_INPUT_NOTE) {
        SPARSE_INPUT_NOTE.len()
    } else {
        0
    };
    let mut files = Vec::new();
    let mut documents = 0;
    for (entry, kind) in layout.entries.iter().zip(&layout.kinds) {
        if !from_folder
            && !matches!(
                kind,
                Some(AdmittedCategory::Documents | AdmittedCategory::Notes)
            )
        {
            continue;
        }
        let start = entry + shift;
        let end = layout
            .entries
            .iter()
            .chain(&layout.groups)
            .map(|next| next + shift)
            .filter(|next| *next > start)
            .min()
            .unwrap_or(transcript.len());
        let Some(heading) = transcript
            .get(start..end)
            .and_then(|entry| entry.find('\n'))
        else {
            continue;
        };
        let mut from = start + heading + 1;
        let joints: &[usize] = &match kind {
            Some(AdmittedCategory::Documents) => {
                let joints = document_joints(&transcript[from..end]);
                documents += 1 + joints.len();
                joints
            }
            Some(AdmittedCategory::Notes) => note_joints(&transcript[from..end]),
            _ => Vec::new(),
        };
        let body = from;
        for joint in joints {
            files.push(from..body + joint);
            from = body + joint;
        }
        files.push(from..end);
    }
    (files, documents)
}

/// Where the second and later documents of one window start, each at its title.
/// The writer puts a rule between them, and a document's own text can hold a
/// rule before a heading, so the title must also be one the writer makes: over
/// a type line, or the name of a plain text file.
fn document_joints(text: &str) -> Vec<usize> {
    const RULE: &str = "\n---\n\n";
    text.match_indices(&format!("{RULE}# "))
        .map(|(at, _)| at + RULE.len())
        .filter(|at| {
            let (title, rest) = text[*at..].split_once('\n').unwrap_or_default();
            let title = title.to_ascii_lowercase();
            rest.starts_with("\n**Type:** Document\n")
                || [".md", ".markdown", ".txt", ".log"]
                    .iter()
                    .any(|extension| title.ends_with(extension))
        })
        .collect()
}

/// Where the second and later notes of one window start: a title over the line
/// that names the note's file.
fn note_joints(text: &str) -> Vec<usize> {
    text.match_indices("\n\n## ")
        .map(|(at, _)| at + 2)
        .filter(|at| {
            text[*at..]
                .split_once('\n')
                .is_some_and(|(_, rest)| rest.starts_with("Source: "))
        })
        .collect()
}

/// Prepare a floor reading for a segment whose files are over the floor window,
/// paired with its content-free `floor_reading` run-log event.
/// Returns no reading and no event when the segment fits with its whole reply
/// or holds no such file.
pub(crate) fn prepare(
    talent: &str,
    config: &Map<String, Value>,
    files: &[Range<usize>],
) -> FloorReadingOutcome {
    if files.is_empty() {
        return FloorReadingOutcome::none();
    }
    let Some(budget) = floor_budget(config) else {
        return FloorReadingOutcome::none();
    };
    let Some(transcript) = config.get("transcript").and_then(Value::as_str) else {
        return FloorReadingOutcome::none();
    };
    let raw_tokens = solstone_core_tokens::count(transcript);
    if raw_tokens <= budget {
        return FloorReadingOutcome::none();
    }
    let declined = if ["messages", "span", "activity"]
        .iter()
        .any(|key| config.contains_key(*key))
    {
        Some("excluded_request_shape")
    } else {
        // The model reads the corrected spelling, which these ranges don't match.
        crate::product_names::model_text(config).map(|_| "product_names_view")
    };
    if let Some(reason) = declined {
        return FloorReadingOutcome::event_only(document_not_built_event(
            talent,
            reason,
            raw_tokens,
            budget,
            files.len(),
            page_count(transcript, files),
        ));
    }
    read_to_budget(talent, transcript, files, raw_tokens, budget)
}

/// The numbered pages these files hold.
fn page_count(transcript: &str, files: &[Range<usize>]) -> usize {
    files
        .iter()
        .map(|file| split_pages(&transcript[file.clone()]).1.len())
        .sum()
}

fn read_to_budget(
    talent: &str,
    transcript: &str,
    files: &[Range<usize>],
    raw_tokens: u32,
    budget: u32,
) -> FloorReadingOutcome {
    let count = solstone_core_tokens::count;
    let pages = page_count(transcript, files);
    let not_built = |reason| {
        FloorReadingOutcome::event_only(document_not_built_event(
            talent,
            reason,
            raw_tokens,
            budget,
            files.len(),
            pages,
        ))
    };
    // The headings, and whatever in the segment isn't a file, stay whole.
    let mut rest = String::new();
    let mut at = 0;
    for file in files {
        rest.push_str(&transcript[at..file.start]);
        at = file.end;
    }
    rest.push_str(&transcript[at..]);
    let Some(mut room) = budget.checked_sub(count(&rest)) else {
        return not_built("other_text_exceeds_budget");
    };
    let needs: Vec<u32> = files
        .iter()
        .map(|file| count(&transcript[file.clone()]))
        .collect();
    for _ in 0..3 {
        let mut reading = FloorReading {
            text: String::new(),
            pages_not_whole: 0,
            chars_left_out: 0,
        };
        let mut at = 0;
        for ((file, need), share) in files.iter().zip(&needs).zip(shares_of(&needs, room)) {
            reading.text.push_str(&transcript[at..file.start]);
            at = file.end;
            let text = &transcript[file.clone()];
            if *need <= share {
                reading.text.push_str(text);
                continue;
            }
            let sampled = sample(text, share);
            reading.text.push_str(&sampled.text);
            reading.pages_not_whole += sampled.pages_not_whole;
            reading.chars_left_out += sampled.chars_left_out;
        }
        reading.text.push_str(&transcript[at..]);
        let reading_tokens = count(&reading.text);
        if reading_tokens <= budget {
            let event = document_built_event(
                talent,
                raw_tokens,
                budget,
                files.len(),
                pages,
                reading_tokens,
                &reading,
            );
            return FloorReadingOutcome::built(reading, event);
        }
        // Tokenizing the joined text can cost a little more than its parts.
        room = room.saturating_sub(reading_tokens - budget);
    }
    not_built("shrink_exceeded_budget")
}

/// One file within its share: its opening and its end whole, and opening lines
/// from pages spread evenly between. Never over the share.
fn sample(file: &str, share: u32) -> FloorReading {
    let count = solstone_core_tokens::count;
    let (head, pages) = split_pages(file);
    // Without pages to go by, the file is read as consecutive passages. A few
    // late headings shaped like pages leave most of the text in the header.
    let paged = pages.len() >= 2 && count(head) <= share / 4;
    let head = if paged { head } else { "" };
    let room = share.saturating_sub(count(head) + NOTE_TOKENS);
    if room < MIN_SAMPLED_TOKENS {
        return opening_only(file, share);
    }
    let pages = if paged {
        pages
    } else {
        // Short enough that the last one fits the room kept for the end.
        let chars = file.chars().count() * (room / 10) as usize / count(file).max(1) as usize;
        split_passages(file, chars.clamp(1, PASSAGE_CHARS))
    };
    let tokens: Vec<u32> = pages.iter().map(|page| count(page)).collect();
    let (mut first, mut front_room) = (0, room / 2);
    while first < pages.len() && tokens[first] <= front_room {
        front_room -= tokens[first];
        first += 1;
    }
    let mut last = pages.len();
    let mut back_room = room / 8;
    while last > first && tokens[last - 1] <= back_room {
        back_room -= tokens[last - 1];
        last -= 1;
    }
    let between_room = room.saturating_sub(room / 2 + room / 8) + front_room + back_room;
    let between = last - first;
    // Evenly spaced from the first of them to the last, so a first or last page
    // too large to read whole still opens the reading or closes it.
    let shown = between
        .min((between_room / MIN_EXCERPT_TOKENS) as usize)
        .max(between.min(2));
    let chosen: Vec<usize> = (0..shown)
        .map(|index| first + index * (between - 1) / (shown - 1).max(1))
        .collect();
    // Shrinks to no excerpts at all, so the bound holds whatever the pages hold.
    let mut excerpt_chars = if shown == 0 {
        0
    } else {
        (between_room / shown as u32) as usize * 3
    };
    loop {
        let reading = assemble(head, &pages, paged, first, last, &chosen, excerpt_chars);
        if count(&reading.text) <= share {
            return reading;
        }
        if excerpt_chars == 0 {
            return opening_only(file, share);
        }
        excerpt_chars = excerpt_chars * 9 / 10;
    }
}

/// A share too small to sample from still says what the file is.
fn opening_only(file: &str, share: u32) -> FloorReading {
    let mut chars = share as usize * 3;
    loop {
        let text = if chars == 0 {
            String::new()
        } else {
            page_opening(file, chars)
        };
        if chars == 0 || solstone_core_tokens::count(&text) <= share {
            return FloorReading {
                pages_not_whole: 1,
                chars_left_out: file.chars().count().saturating_sub(text.chars().count()),
                text,
            };
        }
        chars = chars * 9 / 10;
    }
}

fn split_pages(transcript: &str) -> (&str, Vec<&str>) {
    let mut starts: Vec<usize> = transcript
        .match_indices(PAGE_HEADING)
        .filter(|(at, heading)| {
            let number = transcript[at + heading.len()..].split('\n').next();
            number.is_some_and(|number| number.parse::<u32>().is_ok())
        })
        .map(|(at, _)| at + 1)
        .collect();
    let Some(&start) = starts.first() else {
        return (transcript, Vec::new());
    };
    starts.push(transcript.len());
    let pages = starts
        .windows(2)
        .map(|pair| &transcript[pair[0]..pair[1]])
        .collect();
    (&transcript[..start], pages)
}

/// Consecutive passages of at most `chars`, each ending at the best break
/// in its second half: before a heading, then a blank line, a line, a sentence
/// or a word. Text with none of those is cut where it stands.
fn split_passages(file: &str, chars: usize) -> Vec<&str> {
    let mut passages = Vec::new();
    let mut rest = file;
    while let Some((end, _)) = rest.char_indices().nth(chars) {
        let cut = [("\n#", 1), ("\n\n", 2), ("\n", 1), (". ", 2), (" ", 1)]
            .iter()
            .find_map(|(mark, kept)| {
                rest[..end]
                    .rfind(mark)
                    .filter(|at| *at >= end / 2)
                    .map(|at| at + kept)
            })
            .unwrap_or(end);
        passages.push(&rest[..cut]);
        rest = &rest[cut..];
    }
    if !rest.is_empty() {
        passages.push(rest);
    }
    passages
}

fn assemble(
    head: &str,
    pages: &[&str],
    paged: bool,
    first: usize,
    last: usize,
    chosen: &[usize],
    excerpt_chars: usize,
) -> FloorReading {
    let mut body = String::new();
    let mut chars_left_out = 0;
    for (index, page) in pages.iter().enumerate() {
        let whole = index < first || index >= last;
        if whole {
            body.push_str(page);
            continue;
        }
        let excerpt = (excerpt_chars > 0 && chosen.contains(&index))
            .then(|| page_opening(page, excerpt_chars));
        let kept = excerpt.as_deref().unwrap_or_default();
        chars_left_out += page.chars().count().saturating_sub(kept.chars().count());
        body.push_str(kept);
        // A page names itself; a passage needs the gap after it marked.
        if !paged && kept.is_empty() && !body.ends_with(GAP) {
            body.push_str(GAP);
        }
    }
    let note = if paged {
        let mut complete = Vec::new();
        if first > 0 {
            complete.push(format!("1-{first}"));
        }
        if last < pages.len() {
            complete.push(format!("{}-{}", last + 1, pages.len()));
        }
        let complete = if complete.is_empty() {
            "No page is complete".to_owned()
        } else {
            format!("Pages {} are complete", complete.join(" and "))
        };
        format!(
            "[Long document, {} pages. {complete}. Other pages show only their opening lines, and some are not shown.]\n\n",
            pages.len(),
        )
    } else {
        let complete = match (first > 0, last < pages.len()) {
            (true, true) => "Its beginning and end are complete. Between them",
            (true, false) => "Its beginning is complete. After that",
            (false, true) => "Its end is complete. Before that",
            (false, false) => "In this reading",
        };
        format!("[Long document. {complete}, only some passages show their opening lines.]\n\n")
    };
    FloorReading {
        text: format!("{head}{note}{body}"),
        pages_not_whole: last - first,
        chars_left_out,
    }
}

/// A page's heading and opening lines, ending at a sentence when one is near.
fn page_opening(page: &str, chars: usize) -> String {
    if page.chars().count() <= chars {
        return page.to_owned();
    }
    let cut: String = page.chars().take(chars).collect();
    let end = cut
        .rfind(". ")
        .filter(|at| *at >= cut.len() / 2)
        .map_or(cut.len(), |at| at + 1);
    format!("{}{GAP}", cut[..end].trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeSet;
    use std::fs;

    const BUDGET: u32 = 20_000;

    /// The reading of one file that fills the whole transcript.
    fn read(text: &str) -> FloorReadingOutcome {
        read_to_budget(
            "documents",
            text,
            std::slice::from_ref(&(0..text.len())),
            solstone_core_tokens::count(text),
            BUDGET,
        )
    }

    fn document(pages: usize, sentences: usize) -> String {
        let mut text = format!(
            "## 2026-11-03 12:00:00 - 12:00:00\n\n### Transcript\n# trust\n\n**Pages:** {pages}\n"
        );
        for page in 1..=pages {
            text.push_str(&format!("\n## Page {page}\n\nOpening of page {page}. "));
            for sentence in 0..sentences {
                text.push_str(&format!(
                    "The trustee shall hold share {sentence} of page {page} under this article. "
                ));
            }
            text.push_str(&format!("Closing of page {page}.\n"));
        }
        text
    }

    fn prepare_whole(config: &Map<String, Value>) -> FloorReadingOutcome {
        let whole = 0..config["transcript"].as_str().unwrap().len();
        prepare("documents", config, std::slice::from_ref(&whole))
    }

    fn assert_closed_document_event(event: &Value) {
        let obj = event.as_object().expect("event object");
        assert_eq!(obj.get("event"), Some(&json!("floor_reading")));
        assert_eq!(obj.get("kind"), Some(&json!("document")));
        assert!(obj.get("talent").and_then(Value::as_str).is_some());
        let built = obj.get("built").and_then(Value::as_bool).expect("built");
        let reason = obj.get("reason").and_then(Value::as_str).expect("reason");
        assert!(obj.get("raw_tokens").and_then(Value::as_u64).is_some());
        assert!(obj.get("budget_tokens").and_then(Value::as_u64).is_some());
        assert!(obj.get("pages").and_then(Value::as_u64).is_some());
        let keys: BTreeSet<&str> = obj.keys().map(String::as_str).collect();
        if built {
            assert_eq!(reason, "built");
            let expected: BTreeSet<&str> = BTreeSet::from([
                "event",
                "kind",
                "talent",
                "built",
                "reason",
                "raw_tokens",
                "budget_tokens",
                "files",
                "pages",
                "reading_tokens",
                "pages_not_whole",
                "chars_left_out",
                "partial",
            ]);
            assert_eq!(keys, expected);
            assert!(obj["reading_tokens"].as_u64().is_some());
            assert!(obj["pages_not_whole"].as_u64().is_some());
            assert!(obj["chars_left_out"].as_u64().is_some());
            assert!(obj["partial"].as_bool().is_some());
        } else {
            assert_ne!(reason, "built");
            let expected: BTreeSet<&str> = BTreeSet::from([
                "event",
                "kind",
                "talent",
                "built",
                "reason",
                "raw_tokens",
                "budget_tokens",
                "files",
                "pages",
            ]);
            assert_eq!(keys, expected);
        }
    }

    #[test]
    fn a_long_document_keeps_its_ends_and_samples_between_them_within_the_floor() {
        for (pages, sentences) in [(30, 60), (100, 60), (500, 60), (3, 4_000)] {
            let text = document(pages, sentences);
            let outcome = read(&text);
            let reading = outcome.reading.expect("sampled");
            let event = outcome.event.expect("event");
            assert_closed_document_event(&event);
            assert_eq!(event["built"], json!(true));
            assert_eq!(event["pages"], json!(pages));
            assert_eq!(event["partial"], json!(true));
            assert!(event["reading_tokens"].as_u64().unwrap() <= u64::from(BUDGET));
            assert!(
                solstone_core_tokens::count(&reading.text) <= BUDGET,
                "{pages}"
            );
            assert!(reading.text.contains("**Pages:**"), "{pages}");
            assert!(reading.chars_left_out > 0, "{pages}");
            assert!(reading.text.contains("Opening of page 1."), "{pages}");
            assert!(
                reading.text.contains(&format!("## Page {pages}")),
                "{pages}"
            );
        }
    }

    #[test]
    fn a_document_of_many_pages_reads_its_first_page_whole_and_says_what_it_shows() {
        let text = document(100, 60);
        let reading = read(&text).reading.expect("sampled");
        assert!(reading.text.contains("Closing of page 1.\n"));
        assert!(reading.text.contains("Closing of page 100.\n"));
        assert!(reading.text.contains("Opening of page 50."));
        assert!(!reading.text.contains("Closing of page 50.\n"));
        assert!(reading.text.contains("[Long document, 100 pages. Pages 1-"));
        assert!(reading.pages_not_whole > 0);
    }

    #[test]
    fn a_first_or_last_page_too_large_to_read_whole_still_opens_or_closes_the_reading() {
        let huge = "The trustee shall hold this share under this article. ".repeat(20_000);
        let normal = document(400, 60);
        let (head, pages) = split_pages(&normal);
        let last = pages.len() - 1;
        for oversized in [0, last] {
            let mut text = head.to_owned();
            for (index, page) in pages.iter().enumerate() {
                text.push_str(page);
                if index == oversized {
                    text.push_str(&huge);
                    text.push('\n');
                }
            }
            let reading = read(&text).reading.expect("sampled");
            assert!(solstone_core_tokens::count(&reading.text) <= BUDGET);
            assert!(reading.text.contains("## Page 1\n"), "{oversized}");
            assert!(reading.text.contains("## Page 400\n"), "{oversized}");
            assert!(!reading.text.contains("Pages 1-0"), "{oversized}");
            assert!(!reading.text.contains("401-400"), "{oversized}");
        }
    }

    #[test]
    fn a_result_read_from_the_reading_says_what_it_left_out_and_a_whole_read_does_not() {
        let mut config = Map::new();
        config.insert("max_output_tokens".into(), json!(9984));
        config.insert("prompt".into(), json!("Read it."));
        config.insert("transcript".into(), json!(document(100, 60)));
        let outcome = prepare_whole(&config);
        let reading = outcome.reading.expect("sampled");
        let event = outcome.event.expect("event");
        assert_closed_document_event(&event);
        assert_eq!(event["built"], json!(true));
        let mut prepared = PreparedTalent::new("documents".into(), config);
        prepared.floor_reading = Some(reading.clone());
        let request = crate::generate_request(&prepared).expect("request");
        assert_eq!(
            request.overflow_text.as_deref(),
            Some(reading.text.as_str())
        );

        crate::record_input_budget(
            &mut prepared,
            Some(&json!({"clipped": false, "used_overflow_text": true})),
        );
        let marker = crate::partial_input::marker(&prepared).expect("left out");
        assert_eq!(marker["dropped_entries"], json!(reading.pages_not_whole));
        assert_eq!(marker["dropped_chars"], json!(reading.chars_left_out));

        prepared.config.remove(crate::INPUT_BUDGET_KEY);
        crate::record_input_budget(&mut prepared, Some(&json!({"clipped": false})));
        assert!(crate::partial_input::marker(&prepared).is_none());
    }

    #[test]
    fn a_floor_event_says_what_was_read_and_never_what_it_said() {
        let sentinel = "SENTINEL_77123";
        let mut config = Map::new();
        config.insert("max_output_tokens".into(), json!(9984));
        config.insert("prompt".into(), json!("Read it."));

        // Under the floor, or with no file in the segment: no reading and no event.
        config.insert("transcript".into(), json!(document(5, 20)));
        let outcome = prepare_whole(&config);
        assert!(outcome.reading.is_none() && outcome.event.is_none());
        config.insert("transcript".into(), json!(document(100, 60)));
        let outcome = prepare("documents", &config, &[]);
        assert!(outcome.reading.is_none() && outcome.event.is_none());

        // No pages, one page, a header larger than the room, and an ordinary long PDF.
        for (text, pages) in [
            (format!("{sentinel}\n{}", "word ".repeat(60_000)), 0),
            (
                format!("# {sentinel}\n\n## Page 1\n\n{}", "word ".repeat(35_000)),
                1,
            ),
            (
                format!(
                    "# {sentinel}\n{}\n## Page 1\n\nFirst.\n## Page 2\n\nSecond.\n",
                    "preamble ".repeat(30_000)
                ),
                2,
            ),
            (format!("# {sentinel}\n{}", document(100, 60)), 100),
        ] {
            config.insert("transcript".into(), json!(text));
            let outcome = prepare_whole(&config);
            let reading = outcome.reading.expect("sampled");
            let event = outcome.event.expect("event");
            assert_closed_document_event(&event);
            assert_eq!(event["built"], json!(true), "{pages}");
            assert_eq!(event["files"], json!(1), "{pages}");
            assert_eq!(event["pages"], json!(pages));
            assert!(!event.to_string().contains(sentinel), "{pages}");
            assert!(reading.text.contains(sentinel), "{pages}");
            assert_eq!(
                reading.input_budget().unwrap()["dropped_chars"],
                json!(reading.chars_left_out)
            );
        }

        // What isn't a file already fills the room.
        let text = format!("{}\n{}", "picture ".repeat(30_000), document(100, 60));
        let file = text.find("## 2026").unwrap()..text.len();
        config.insert("transcript".into(), json!(text));
        let outcome = prepare("sense", &config, std::slice::from_ref(&file));
        assert!(outcome.reading.is_none());
        let event = outcome.event.expect("event");
        assert_closed_document_event(&event);
        assert_eq!(event["reason"], json!("other_text_exceeds_budget"));
    }

    #[test]
    fn a_file_with_no_pages_is_read_from_its_beginning_to_its_end() {
        let sentences = |from: usize| {
            (from..from + 9_000)
                .map(|line| format!("Sentence {line} says something plain."))
                .collect::<Vec<_>>()
        };
        for joint in ["\n\n", "\n", " ", ""] {
            let text = sentences(0).join(joint);
            let reading = read(&text).reading.expect("sampled");
            assert!(solstone_core_tokens::count(&reading.text) <= BUDGET);
            assert!(reading.text.starts_with("[Long document."), "{joint:?}");
            assert!(reading.text.contains("Sentence 0 says"), "{joint:?}");
            assert!(
                reading
                    .text
                    .ends_with("Sentence 8999 says something plain.")
            );
            let middle =
                (4_000..5_000).any(|line| reading.text.contains(&format!("Sentence {line} says")));
            assert!(middle, "{joint:?}");
        }
        // Nothing to break on, in a script where a character is several bytes.
        let text = format!("始{}終", "記".repeat(89_998));
        let reading = read(&text).reading.expect("sampled");
        assert!(solstone_core_tokens::count(&reading.text) <= BUDGET);
        assert!(reading.text.contains('始') && reading.text.ends_with('終'));
    }

    #[test]
    fn many_long_files_each_keep_their_opening() {
        let mut text = String::new();
        let mut files = Vec::new();
        for file in 0..150 {
            let start = text.len();
            text.push_str(&format!(
                "# Title {file}.\n\n{}\n",
                "The trustee shall hold this share. ".repeat(400)
            ));
            files.push(start..text.len());
        }
        let raw = solstone_core_tokens::count(&text);
        let reading = read_to_budget("sense", &text, &files, raw, BUDGET)
            .reading
            .expect("sampled");
        assert!(solstone_core_tokens::count(&reading.text) <= BUDGET);
        for file in 0..150 {
            assert!(reading.text.contains(&format!("# Title {file}.")), "{file}");
        }
    }

    /// Sense prepared over a real segment folder holding these files.
    fn sense_over(stream: &str, segment: &str, files: &[(&str, String)]) -> PreparedTalent {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let talent_root = root.path().join("talents");
        let templates_dir = root.path().join("templates");
        let seg_dir = journal
            .join("chronicle/20261103")
            .join(stream)
            .join(segment);
        for path in [
            &talent_root,
            &templates_dir,
            &journal.join("config"),
            &seg_dir,
        ] {
            fs::create_dir_all(path).unwrap();
        }
        let payload =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
        for (from, to) in [
            ("talent/sense.md", talent_root.join("sense.md")),
            (
                "talent/sense.schema.json",
                talent_root.join("sense.schema.json"),
            ),
            (
                "think/templates/segment_preamble.md",
                templates_dir.join("segment_preamble.md"),
            ),
        ] {
            fs::copy(payload.join(from), to).unwrap();
        }
        fs::create_dir_all(journal.join("facets/work")).unwrap();
        fs::write(
            journal.join("facets/work/facet.json"),
            r#"{"title":"Work"}"#,
        )
        .unwrap();
        fs::write(
            journal.join("config/journal.json"),
            json!({"providers":{"active":{"provider":"test","model":"test-model"}}}).to_string(),
        )
        .unwrap();
        fs::create_dir_all(journal.join("streams")).unwrap();
        let source = stream.split_once('_').map_or(stream, |(_, source)| source);
        fs::write(
            journal.join("streams").join(format!("{stream}.json")),
            json!({"name": stream, "kind": "observer", "source": source}).to_string(),
        )
        .unwrap();
        for (name, text) in files {
            fs::write(seg_dir.join(name), text).unwrap();
        }
        let paths = crate::prepare::RuntimePaths {
            talent_root,
            apps_root: root.path().join("apps"),
            templates_dir,
        };
        let context = ExecutionContext { journal };
        let req = json!({
            "name": "sense",
            "day": "20261103",
            "stream": stream,
            "segment": segment,
        })
        .as_object()
        .unwrap()
        .clone();
        crate::prepare::prepare(req, &paths, &context, crate::prepare::PrepareMode::Execute)
            .expect("prepare")
    }

    const FOLDER: &str = "laptop_folder_0123456789ab";

    fn pdf(name: &str, pages: usize, sentences: usize) -> String {
        let mut text = format!(
            "# {name}\n\n**Type:** Document\n**Pages:** {pages}\n**Source:** {name}.pdf\n\n---\n"
        );
        for page in 1..=pages {
            text.push_str(&format!(
                "\n## Page {page}\n\nOpening of {name} page {page}. {}Closing of {name} page {page}.\n",
                "The clause applies throughout the term. ".repeat(sentences)
            ));
        }
        text
    }

    fn built(prepared: &PreparedTalent, files: usize) -> &str {
        let event = prepared.floor_reading_event.as_ref().expect("event");
        assert_closed_document_event(event);
        assert_eq!(event["talent"], json!("sense"));
        assert_eq!(event["built"], json!(true));
        assert_eq!(event["files"], json!(files));
        let text = &prepared.floor_reading.as_ref().expect("reading").text;
        assert!(
            u64::from(solstone_core_tokens::count(text))
                <= event["budget_tokens"].as_u64().unwrap()
        );
        text
    }

    #[test]
    fn a_folders_long_pdf_is_sampled_and_the_short_ones_beside_it_stay_whole() {
        let (short, long, last) = (
            pdf("lease", 2, 40),
            pdf("deed", 78, 160),
            pdf("map", 4, 100),
        );
        let prepared = sense_over(
            FOLDER,
            "120000_300",
            &[(
                "document_transcript.md",
                [short.as_str(), long.as_str(), last.as_str()].join("\n---\n\n"),
            )],
        );
        let text = built(&prepared, 3);
        assert!(text.contains(short.trim_end()));
        assert!(text.contains(last.trim_end()));
        assert!(text.contains("# deed\n"));
        assert!(text.contains("Closing of deed page 1."));
        assert!(text.contains("Closing of deed page 78."));
        assert!(text.contains("Opening of deed page 4"));
        assert!(!text.contains("Closing of deed page 40."));
    }

    #[test]
    fn a_folder_segment_keeps_a_picture_and_a_short_document_whole_beside_long_files() {
        let picture = "A red kite above a stone bridge.";
        let letter = pdf("letter", 1, 20);
        let turns = |count: usize| {
            let mut rows = "{\"folder\":{\"source\":\"folder\"}}\n".to_owned();
            for turn in 0..count {
                rows.push_str(&format!(
                    "{}\n",
                    json!({"start": "00:00:00", "speaker": "Maya Chen", "source": "folder",
                        "text": format!("Turn {turn} is about the crossing by the school.")})
                ));
            }
            rows
        };
        let prepared = sense_over(
            FOLDER,
            "120000_300",
            &[
                (
                    "photo_0123456789ab.jsonl",
                    format!(
                        "{{\"raw\":\"photo_0123456789ab.jpg\",\"kind\":\"image\"}}\n{{\"start\":\"00:00:00\",\"text\":\"{picture}\"}}\n"
                    ),
                ),
                ("document_transcript.md", letter.clone()),
                (
                    "note_transcript.md",
                    format!(
                        "## plan\nSource: plan.md\n\nFirst words of the plan. {}Last words of the plan.\n",
                        "Order folding tables before Thursday. ".repeat(6_000)
                    ),
                ),
                ("folder_transcript.jsonl", turns(3_000)),
            ],
        );
        let text = built(&prepared, 4);
        assert!(text.contains(letter.trim_end()));
        assert!(text.contains(picture));
        for kept in [
            "First words of the plan.",
            "Last words of the plan.",
            "Turn 0 is about",
            "Turn 2999 is about",
        ] {
            assert!(text.contains(kept), "{kept}");
        }
    }

    #[test]
    fn the_note_about_limited_input_does_not_move_where_files_start() {
        let letter = pdf("letter", 1, 1_500);
        let plan = format!(
            "## plan\nSource: plan.md\n\nFirst words. {}Last words.\n",
            "Order folding tables before Thursday. ".repeat(4_000)
        );
        let prepared = sense_over(
            FOLDER,
            "120000_300",
            &[
                ("document_transcript.md", letter.clone()),
                ("note_transcript.md", plan.clone()),
            ],
        );
        let transcript = prepared.config["transcript"].as_str().unwrap();
        assert!(transcript.starts_with(SPARSE_INPUT_NOTE));
        // Every entry's heading is followed at once by its own sampled file.
        let text = built(&prepared, 2);
        let entries: Vec<_> = text
            .split("\n### ")
            .skip(1)
            .map(|entry| entry.split_once('\n').unwrap().1.trim_start())
            .collect();
        assert_eq!(entries.len(), 2);
        for entry in entries {
            assert!(entry.starts_with("[Long document."), "{}", &entry[..60]);
        }
    }

    #[test]
    fn a_file_with_a_small_share_still_shows_its_end() {
        let text = format!(
            "It begins here. {}It ends here.",
            "The ferry leaves from the north pier at dawn. ".repeat(3_000)
        );
        for share in [650, 900, 1_400, 2_200] {
            let reading = sample(&text, share);
            assert!(solstone_core_tokens::count(&reading.text) <= share);
            assert!(reading.text.contains("It begins here."), "{share}");
            assert!(reading.text.ends_with("It ends here."), "{share}");
        }
    }

    #[test]
    fn every_picture_in_a_large_batch_is_read_from_its_start() {
        let files: Vec<_> = (0..60)
            .map(|index| {
                (
                    format!("photo_{index:012x}.jsonl"),
                    format!(
                        "{{\"raw\":\"photo_{index:012x}.jpg\",\"kind\":\"image\"}}\n{}\n",
                        json!({"start": "00:00:00",
                            "text": format!("Picture {index} opens. {}", "A gull stands on the harbor wall. ".repeat(90))})
                    ),
                )
            })
            .collect();
        let named: Vec<_> = files
            .iter()
            .map(|(name, text)| (name.as_str(), text.clone()))
            .collect();
        let prepared = sense_over(FOLDER, "120000_300", &named);
        let text = built(&prepared, 60);
        for index in 0..60 {
            assert!(text.contains(&format!("Picture {index} opens.")), "{index}");
        }
    }

    #[test]
    fn a_joined_file_is_split_only_where_the_writer_joined_it() {
        let book = "# Tales\n\n**Type:** Document\n**Format:** epub\n**Source:** tales.epub\n\n---\n\n# One\n\nA.\n\n---\n\n# Two\n\nB.\n";
        let text = [book, &pdf("deed", 2, 1), "# notes/plan.md\n\nC.\n", book].join("\n---\n\n");
        let titles: Vec<_> = document_joints(&text)
            .into_iter()
            .map(|at| text[at..].lines().next().unwrap())
            .collect();
        assert_eq!(titles, ["# deed", "# notes/plan.md", "# Tales"]);

        let document = format!("### Document\n{text}");
        let plan = "### Note\n## Plan\nSource: plan.md\n\nCheck the map.";
        let layout = TranscriptLayout {
            entries: vec![0, document.len()],
            kinds: vec![
                Some(AdmittedCategory::Documents),
                Some(AdmittedCategory::Notes),
            ],
            ..Default::default()
        };
        let transcript = format!("{SPARSE_INPUT_NOTE}{document}{plan}");
        let (ranges, documents) = files(&transcript, true, &layout);
        assert_eq!(documents, 4);
        assert_eq!(ranges.len(), 5);
        assert!(transcript[ranges[3].clone()].starts_with("# Tales"));
        assert!(transcript[ranges[4].clone()].starts_with("## Plan"));

        let notes = solstone_core_format::obsidian::render_transcript(&[
            note("a.md", "First.\n\n## Not a note\nStill the first."),
            note("b/c.md", "Second."),
        ]);
        let titles: Vec<_> = note_joints(&notes)
            .into_iter()
            .map(|at| notes[at..].lines().next().unwrap())
            .collect();
        assert_eq!(titles, ["## c"]);
    }

    fn note(path: &str, body: &str) -> solstone_core_format::obsidian::NoteEntry {
        solstone_core_format::obsidian::NoteEntry {
            path: path.to_owned(),
            status: None,
            body: body.to_owned(),
        }
    }

    #[test]
    fn late_headings_shaped_like_pages_do_not_cost_a_file_its_end() {
        let text = format!(
            "# Guide\n\nIt begins here. {}\n## Page 1\n\nMargins.\n## Page 2\n\nIt ends here.\n",
            "Set the type in one column. ".repeat(9_000)
        );
        let reading = read(&text).reading.expect("sampled");
        assert!(solstone_core_tokens::count(&reading.text) <= BUDGET);
        assert!(reading.text.contains("It begins here."));
        assert!(reading.text.contains("It ends here."));
    }

    #[test]
    fn a_request_the_reading_would_not_match_is_declined() {
        let mut config = Map::new();
        config.insert("max_output_tokens".into(), json!(9984));
        config.insert("prompt".into(), json!("Read it."));
        config.insert("transcript".into(), json!(document(100, 60)));
        for (key, value, reason) in [
            ("activity", json!({"id": "a1"}), "excluded_request_shape"),
            (
                crate::product_names::VIEW_KEY,
                json!({"text": "Corrected."}),
                "product_names_view",
            ),
        ] {
            let mut config = config.clone();
            config.insert(key.into(), value);
            let outcome = prepare_whole(&config);
            assert!(outcome.reading.is_none());
            let event = outcome.event.expect("event");
            assert_closed_document_event(&event);
            assert_eq!(event["reason"], json!(reason));
        }
    }

    #[test]
    fn an_imported_document_with_one_long_page_is_read_from_its_beginning_to_its_end() {
        let prepared = sense_over(
            "import.document",
            "120000_0",
            &[("document_transcript.md", pdf("contract", 1, 5_000))],
        );
        let text = built(&prepared, 1);
        assert!(text.contains("Opening of contract page 1."));
        assert!(text.contains("Closing of contract page 1."));
        assert!(!prepared.topic_input_kinds.as_ref().is_some_and(|kinds| {
            kinds.contains(&solstone_core_format::content::AdmittedCategory::ScreenText)
        }));
    }
}
