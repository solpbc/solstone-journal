// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value};

use crate::contract::GateDecision;
use crate::floor_reading::{
    FloorReading, FloorReadingOutcome, document_built_event, document_not_built_event, floor_budget,
};
use crate::{ExecutionContext, PreparedTalent, StageError};

/// A page's opening lines, at the least, worth showing a reader.
const MIN_EXCERPT_TOKENS: u32 = 60;
const PAGE_HEADING: &str = "\n## Page ";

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

/// Prepare a floor reading for a long imported document, paired with its
/// content-free `floor_reading` run-log event. Returns no reading and no event
/// when the document fits with its whole reply.
pub(crate) fn prepare(talent: &str, config: &Map<String, Value>) -> FloorReadingOutcome {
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
    read_to_budget(talent, transcript, raw_tokens, budget)
}

fn read_to_budget(
    talent: &str,
    transcript: &str,
    raw_tokens: u32,
    budget: u32,
) -> FloorReadingOutcome {
    let (head, pages) = split_pages(transcript);
    let page_count = pages.len();
    if page_count < 2 {
        return FloorReadingOutcome::event_only(document_not_built_event(
            talent,
            "too_few_pages",
            raw_tokens,
            budget,
            page_count,
        ));
    }
    let count = solstone_core_tokens::count;
    // The note is counted at its longest form: every page range it can name.
    let Some(room) = budget.checked_sub(count(head) + 96) else {
        return FloorReadingOutcome::event_only(document_not_built_event(
            talent,
            "header_exceeds_budget",
            raw_tokens,
            budget,
            page_count,
        ));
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
        let reading = assemble(head, &pages, first, last, &chosen, excerpt_chars);
        let reading_tokens = count(&reading.text);
        if reading_tokens <= budget {
            let event = document_built_event(
                talent,
                raw_tokens,
                budget,
                page_count,
                reading_tokens,
                &reading,
            );
            return FloorReadingOutcome::built(reading, event);
        }
        if excerpt_chars == 0 {
            return FloorReadingOutcome::event_only(document_not_built_event(
                talent,
                "excerpts_exceed_budget",
                raw_tokens,
                budget,
                page_count,
            ));
        }
        excerpt_chars = excerpt_chars * 9 / 10;
    }
}

fn split_pages(transcript: &str) -> (&str, Vec<&str>) {
    let mut starts: Vec<usize> = transcript
        .match_indices(PAGE_HEADING)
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

fn assemble(
    head: &str,
    pages: &[&str],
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
    }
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
    let note = format!(
        "[Long document, {} pages. {complete}. Other pages show only their opening lines, and some are not shown.]\n\n",
        pages.len(),
    );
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
    format!("{} …\n\n", cut[..end].trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeSet;
    use std::fs;

    const BUDGET: u32 = 20_000;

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
                "pages",
            ]);
            assert_eq!(keys, expected);
        }
    }

    #[test]
    fn a_long_document_keeps_its_ends_and_samples_between_them_within_the_floor() {
        for (pages, sentences) in [(30, 60), (100, 60), (500, 60), (3, 4_000)] {
            let text = document(pages, sentences);
            let raw = solstone_core_tokens::count(&text);
            let outcome = read_to_budget("documents", &text, raw, BUDGET);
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
        let raw = solstone_core_tokens::count(&text);
        let reading = read_to_budget("documents", &text, raw, BUDGET)
            .reading
            .expect("sampled");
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
            let raw = solstone_core_tokens::count(&text);
            let reading = read_to_budget("documents", &text, raw, BUDGET)
                .reading
                .expect("sampled");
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
        let outcome = prepare("documents", &config);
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
    fn document_floor_events_cover_under_floor_too_few_pages_header_overflow_and_content_free() {
        let sentinel_header = "SENTINEL_DOC_HEADER_77123";
        let sentinel_body = "SENTINEL_DOC_BODY_88123";
        let mut config = Map::new();
        config.insert("max_output_tokens".into(), json!(9984));
        config.insert("prompt".into(), json!("Read it."));

        // Under floor: no reading and no event.
        config.insert("transcript".into(), json!(document(5, 20)));
        let outcome = prepare("documents", &config);
        assert!(outcome.reading.is_none());
        assert!(outcome.event.is_none());

        // Over floor with 0 pages: too_few_pages, pages=0.
        config.insert(
            "transcript".into(),
            json!(format!("{sentinel_header}\n{}", "word ".repeat(60_000))),
        );
        let outcome = prepare("documents", &config);
        assert!(outcome.reading.is_none());
        let ev0 = outcome.event.expect("event");
        assert_closed_document_event(&ev0);
        assert_eq!(ev0["built"], json!(false));
        assert_eq!(ev0["reason"], json!("too_few_pages"));
        assert_eq!(ev0["pages"], json!(0));
        assert!(!ev0.to_string().contains(sentinel_header));

        // Over floor with 1 page: boundary of pages.len() < 2.
        config.insert(
            "transcript".into(),
            json!(format!(
                "## 2026-11-03 12:00:00 - 12:00:00\n\n### Transcript\n# {sentinel_header}\n\n## Page 1\n\n{sentinel_body} {}",
                "word ".repeat(35_000)
            )),
        );
        let outcome = prepare("documents", &config);
        assert!(outcome.reading.is_none());
        let ev1 = outcome.event.expect("event");
        assert_closed_document_event(&ev1);
        assert_eq!(ev1["built"], json!(false));
        assert_eq!(ev1["reason"], json!("too_few_pages"));
        assert_eq!(ev1["pages"], json!(1));
        assert!(!ev1.to_string().contains(sentinel_header));
        assert!(!ev1.to_string().contains(sentinel_body));

        // Over floor with huge header before ## Page 1: header_exceeds_budget.
        config.insert(
            "transcript".into(),
            json!(format!(
                "## 2026-11-03 12:00:00 - 12:00:00\n\n### Transcript\n# {sentinel_header}\n{}\n## Page 1\n\n{sentinel_body}\n## Page 2\n\nSecond page.\n",
                "preamble ".repeat(30_000)
            )),
        );
        let outcome = prepare("documents", &config);
        assert!(outcome.reading.is_none());
        let ev_head = outcome.event.expect("event");
        assert_closed_document_event(&ev_head);
        assert_eq!(ev_head["built"], json!(false));
        assert_eq!(ev_head["reason"], json!("header_exceeds_budget"));
        assert_eq!(ev_head["pages"], json!(2));
        assert!(!ev_head.to_string().contains(sentinel_header));
        assert!(!ev_head.to_string().contains(sentinel_body));

        // Built event also stays content-free.
        config.insert(
            "transcript".into(),
            json!(format!("# {sentinel_header}\n{}", document(100, 60))),
        );
        let outcome = prepare("documents", &config);
        let reading = outcome.reading.expect("sampled");
        let ev_built = outcome.event.expect("event");
        assert_closed_document_event(&ev_built);
        assert_eq!(ev_built["built"], json!(true));
        assert!(!ev_built.to_string().contains(sentinel_header));
        assert_eq!(reading.input_budget().unwrap()["clipped"], true);
        assert_eq!(
            reading.input_budget().unwrap()["dropped_chars"],
            json!(reading.chars_left_out)
        );
    }

    #[test]
    fn sense_on_over_floor_single_page_import_document_preserves_document_failure_event() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let talent_root = root.path().join("talents");
        let templates_dir = root.path().join("templates");
        let seg_dir = journal.join("chronicle/20261103/import.document/120000_0");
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
        fs::write(
            seg_dir.join("document_transcript.md"),
            format!(
                "# Single Page Contract\n\n**Pages:** 1\n\n## Page 1\n\n{}\n",
                "The clause applies throughout the term. ".repeat(4_000)
            ),
        )
        .unwrap();
        let paths = crate::prepare::RuntimePaths {
            talent_root,
            apps_root: root.path().join("apps"),
            templates_dir,
        };
        let context = ExecutionContext { journal };
        let req = json!({
            "name": "sense",
            "day": "20261103",
            "stream": "import.document",
            "segment": "120000_0",
        })
        .as_object()
        .unwrap()
        .clone();
        let prepared =
            crate::prepare::prepare(req, &paths, &context, crate::prepare::PrepareMode::Execute)
                .expect("prepare");
        assert!(prepared.floor_reading.is_none());
        let ev = prepared
            .floor_reading_event
            .as_ref()
            .expect("document failure event must not be clobbered by browser_reading");
        assert_closed_document_event(ev);
        assert_eq!(ev["talent"], json!("sense"));
        assert_eq!(ev["built"], json!(false));
        assert_eq!(ev["reason"], json!("too_few_pages"));
        assert_eq!(ev["pages"], json!(1));
        assert!(!prepared.topic_input_kinds.as_ref().is_some_and(|k| {
            k.contains(&solstone_core_format::content::AdmittedCategory::ScreenText)
        }));
    }
}
