// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A browser segment over the floor window, as Sense and Screen read it there
//! (docs/THINK.md § Browser segments). A window that holds the segment still
//! reads it whole: this text reaches the model through `overflow_text`.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value};

use crate::floor_reading::{
    FloorReading, FloorReadingOutcome, browser_built_event, browser_not_built_event, floor_budget,
};

/// Room that leaves a file's reading with only its repeats removed.
const NO_LIMIT: u32 = 1 << 30;

/// Prepare the reading for a browser segment over the floor, along with its
/// content-free `floor_reading` run-log event. Returns no reading and no event
/// when the segment fits the floor or holds no `browser_*.jsonl` files.
pub(crate) fn prepare(
    talent: &str,
    config: &Map<String, Value>,
    journal: &Path,
) -> FloorReadingOutcome {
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
    let (Some(day), Some(segment_key)) = (
        config.get("day").and_then(Value::as_str),
        config.get("segment").and_then(Value::as_str),
    ) else {
        return FloorReadingOutcome::none();
    };
    let stream = config
        .get("stream")
        .and_then(Value::as_str)
        .unwrap_or(solstone_core_journal_io::DEFAULT_STREAM);
    let Ok(Some(segment)) =
        solstone_core_journal_io::paths::Segment::resolve_exact(journal, day, stream, segment_key)
    else {
        return FloorReadingOutcome::none();
    };
    let Ok(entries) = fs::read_dir(segment.path()) else {
        return FloorReadingOutcome::none();
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("browser_") && name.ends_with(".jsonl"))
        })
        .collect();
    files.sort();
    if files.is_empty() {
        return FloorReadingOutcome::none();
    }
    if ["messages", "hook", "span", "activity"]
        .iter()
        .any(|key| config.contains_key(*key))
    {
        return FloorReadingOutcome::event_only(browser_not_built_event(
            talent,
            "excluded_request_shape",
            raw_tokens,
            budget,
            files.len(),
            None,
        ));
    }
    if config.contains_key("_screen_batch_cuts") {
        return FloorReadingOutcome::event_only(browser_not_built_event(
            talent,
            "screen_batch_cuts",
            raw_tokens,
            budget,
            files.len(),
            None,
        ));
    }
    if crate::product_names::model_text(config).is_some() {
        return FloorReadingOutcome::event_only(browser_not_built_event(
            talent,
            "product_names_view",
            raw_tokens,
            budget,
            files.len(),
            None,
        ));
    }
    read_files(talent, transcript, raw_tokens, &files, budget)
}

fn read_files(
    talent: &str,
    transcript: &str,
    raw_tokens: u32,
    files: &[std::path::PathBuf],
    budget: u32,
) -> FloorReadingOutcome {
    let count = solstone_core_tokens::count;
    let file_count = files.len();
    let mut sources = Vec::new();
    for path in files {
        let Ok(text) = fs::read_to_string(path) else {
            return FloorReadingOutcome::event_only(browser_not_built_event(
                talent,
                "read_failed",
                raw_tokens,
                budget,
                file_count,
                None,
            ));
        };
        let rendered = solstone_core_format::content::produce_browser_attended_chunks(&text)
            .chunks
            .into_iter()
            .map(|chunk| chunk.content)
            .collect::<Vec<_>>()
            .join("\n\n");
        let rendered = rendered.trim().to_owned();
        if rendered.is_empty() {
            continue;
        }
        let match_count = transcript.matches(&rendered).count();
        if match_count != 1 {
            return FloorReadingOutcome::event_only(browser_not_built_event(
                talent,
                "rendered_not_located",
                raw_tokens,
                budget,
                file_count,
                Some(match_count),
            ));
        }
        sources.push((text, rendered));
    }
    if sources.is_empty() {
        return FloorReadingOutcome::event_only(browser_not_built_event(
            talent,
            "empty_browser_render",
            raw_tokens,
            budget,
            file_count,
            None,
        ));
    }
    let mut rest = transcript.to_owned();
    for (_, rendered) in &sources {
        rest = rest.replacen(rendered.as_str(), "", 1);
    }
    let Some(mut room) = budget.checked_sub(count(&rest)) else {
        return FloorReadingOutcome::event_only(browser_not_built_event(
            talent,
            "non_browser_exceeds_budget",
            raw_tokens,
            budget,
            file_count,
            None,
        ));
    };
    // What each file needs once its repeats are gone. A file that needs less than its share stays whole.
    let needs: Vec<u32> = sources
        .iter()
        .map(|(text, _)| {
            solstone_core_format::content::browser_attended_reading(text, NO_LIMIT, &count)
                .map_or(NO_LIMIT, |reading| count(&reading.text))
        })
        .collect();
    for _ in 0..3 {
        let shares = shares_of(&needs, room);
        let mut result = transcript.to_owned();
        let mut lines_left_out = 0;
        let mut chars_left_out = 0;
        for ((text, rendered), share) in sources.iter().zip(shares) {
            let Some(reading) =
                solstone_core_format::content::browser_attended_reading(text, share, &count)
            else {
                return FloorReadingOutcome::event_only(browser_not_built_event(
                    talent,
                    "headings_exceed_budget",
                    raw_tokens,
                    budget,
                    file_count,
                    None,
                ));
            };
            result = result.replacen(rendered.as_str(), &reading.text, 1);
            lines_left_out += reading.lines_left_out;
            chars_left_out += reading.chars_left_out;
        }
        let tokens = count(&result);
        if tokens <= budget {
            let reading = FloorReading {
                text: result,
                pages_not_whole: lines_left_out,
                chars_left_out,
            };
            let event =
                browser_built_event(talent, raw_tokens, budget, file_count, tokens, &reading);
            return FloorReadingOutcome::built(reading, event);
        }
        // Tokenizing the joined text can cost a little more than its parts.
        room = room.saturating_sub(tokens - budget);
    }
    FloorReadingOutcome::event_only(browser_not_built_event(
        talent,
        "shrink_exceeded_budget",
        raw_tokens,
        budget,
        file_count,
        None,
    ))
}

/// One cap across the files' needs: each gets what it needs, up to the largest cap the room allows.
fn shares_of(needs: &[u32], room: u32) -> Vec<u32> {
    let total = |cap: u32| -> u64 {
        needs
            .iter()
            .map(|need| u64::from((*need).min(cap)))
            .sum::<u64>()
    };
    let (mut low, mut high) = (0, needs.iter().copied().max().unwrap_or(0));
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        if total(middle) <= u64::from(room) {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    needs.iter().map(|need| (*need).min(low)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeSet;
    use std::sync::Mutex;

    const BUDGET: u32 = 12_000;

    fn long_page(title: &str, lines: usize) -> String {
        let blocks = (0..lines)
            .map(|line| {
                json!({"type":"text","text":format!("Line {line} of {title} says something plain enough to read.")})
            })
            .collect::<Vec<_>>();
        json!({"t":"segment_start","ts":1,"inst":"i","ctx":title,"url":format!("https://{title}.example/"),"title":title,"tab":{"front":true,"focused":true},"blocks":blocks}).to_string()
    }

    fn written(text: &str) -> (tempfile::TempDir, std::path::PathBuf, String) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("browser_pages.jsonl");
        fs::write(&path, text).unwrap();
        let rendered = solstone_core_format::content::produce_browser_attended_chunks(text)
            .chunks
            .into_iter()
            .map(|chunk| chunk.content)
            .collect::<Vec<_>>()
            .join("\n\n");
        let transcript = format!(
            "## 2026-11-03 12:00:00 - 12:04:59\n\n### Browser Content\n{}\n\n### desktop activity\nFront app noted.\n",
            rendered.trim()
        );
        (directory, path, transcript)
    }

    fn assert_closed_browser_event(event: &Value) {
        let obj = event.as_object().expect("event object");
        assert_eq!(obj.get("event"), Some(&json!("floor_reading")));
        assert_eq!(obj.get("kind"), Some(&json!("browser")));
        assert!(obj.get("talent").and_then(Value::as_str).is_some());
        let built = obj.get("built").and_then(Value::as_bool).expect("built");
        let reason = obj.get("reason").and_then(Value::as_str).expect("reason");
        assert!(obj.get("raw_tokens").and_then(Value::as_u64).is_some());
        assert!(obj.get("budget_tokens").and_then(Value::as_u64).is_some());
        assert!(obj.get("files").and_then(Value::as_u64).is_some());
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
                "reading_tokens",
                "lines_left_out",
                "chars_left_out",
                "partial",
            ]);
            assert_eq!(keys, expected);
            assert!(obj["reading_tokens"].as_u64().is_some());
            assert!(obj["lines_left_out"].as_u64().is_some());
            assert!(obj["chars_left_out"].as_u64().is_some());
            assert!(obj["partial"].as_bool().is_some());
        } else {
            assert_ne!(reason, "built");
            let mut expected: BTreeSet<&str> = BTreeSet::from([
                "event",
                "kind",
                "talent",
                "built",
                "reason",
                "raw_tokens",
                "budget_tokens",
                "files",
            ]);
            if reason == "rendered_not_located" {
                expected.insert("match_count");
                assert!(obj["match_count"].as_u64().is_some());
            }
            assert_eq!(keys, expected);
        }
    }

    fn prepare_fixture_journal(
        stream: &str,
        filename: &str,
        browser_jsonl: &str,
    ) -> (
        tempfile::TempDir,
        crate::prepare::RuntimePaths,
        crate::ExecutionContext,
    ) {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path().join("journal");
        let talent_root = root.path().join("talents");
        let templates_dir = root.path().join("templates");
        let seg_dir = journal
            .join("chronicle/20261103")
            .join(stream)
            .join("120000_300");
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
            ("talent/screen.md", talent_root.join("screen.md")),
            (
                "talent/screen.schema.json",
                talent_root.join("screen.schema.json"),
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
        fs::write(seg_dir.join(filename), browser_jsonl).unwrap();
        let paths = crate::prepare::RuntimePaths {
            talent_root,
            apps_root: root.path().join("apps"),
            templates_dir,
        };
        (root, paths, crate::ExecutionContext { journal })
    }

    #[test]
    fn a_reading_that_fitting_then_cut_still_says_so() {
        let cut = json!({"clipped": true, "used_overflow_text": true, "dropped_entries": 1, "dropped_chars": 9000});
        let mut prepared = crate::PreparedTalent::new("sense".into(), Map::new());
        prepared.floor_reading = Some(FloorReading {
            text: "repeats gone".into(),
            pages_not_whole: 0,
            chars_left_out: 0,
        });
        crate::record_input_budget(&mut prepared, Some(&cut));
        let marker = crate::partial_input::marker(&prepared).expect("left out");
        assert_eq!(marker["dropped_chars"], json!(9000));

        prepared.config.remove(crate::INPUT_BUDGET_KEY);
        crate::record_input_budget(
            &mut prepared,
            Some(&json!({"clipped": false, "used_overflow_text": true})),
        );
        assert!(crate::partial_input::marker(&prepared).is_none());

        prepared.floor_reading = Some(FloorReading {
            text: "lines left out".into(),
            pages_not_whole: 3,
            chars_left_out: 100,
        });
        crate::record_input_budget(&mut prepared, Some(&cut));
        let marker = crate::partial_input::marker(&prepared).expect("left out");
        assert_eq!(marker["dropped_entries"], json!(4));
        assert_eq!(marker["dropped_chars"], json!(9100));
    }

    #[test]
    fn shares_give_a_small_file_what_it_needs_and_the_rest_to_the_large_one() {
        assert_eq!(shares_of(&[100_000, 40], 20_000), vec![19_960, 40]);
        assert_eq!(shares_of(&[5_000, 5_000], 25_000), vec![5_000, 5_000]);
        assert_eq!(shares_of(&[30_000, 30_000], 20_000), vec![10_000, 10_000]);
    }

    #[test]
    fn the_browser_view_is_replaced_in_place_and_the_rest_of_the_request_stays() {
        let (_directory, path, transcript) = written(&format!(
            "{}\n{}\n",
            long_page("oldest", 800),
            long_page("newest", 800)
        ));
        let raw_tokens = solstone_core_tokens::count(&transcript);
        let outcome = read_files("sense", &transcript, raw_tokens, &[path], BUDGET);
        let reading = outcome.reading.expect("read");
        let event = outcome.event.expect("event");
        assert_closed_browser_event(&event);
        assert_eq!(event["built"], json!(true));
        assert_eq!(event["partial"], json!(true));
        assert_eq!(event["files"], json!(1));
        assert_eq!(event["lines_left_out"], json!(reading.pages_not_whole));
        assert_eq!(event["chars_left_out"], json!(reading.chars_left_out));
        assert!(event["reading_tokens"].as_u64().unwrap() <= u64::from(BUDGET));
        assert!(solstone_core_tokens::count(&reading.text) <= BUDGET);
        assert!(reading.text.starts_with("## 2026-11-03 12:00:00"));
        assert!(
            reading
                .text
                .contains("### Browser Content\n[Long browsing segment")
        );
        assert!(reading.text.contains("## oldest"));
        assert!(reading.text.contains("## newest"));
        assert!(
            reading
                .text
                .ends_with("### desktop activity\nFront app noted.\n")
        );
        assert!(reading.pages_not_whole > 0);
        assert!(reading.input_budget().is_some());
    }

    #[test]
    fn a_reading_that_removed_only_repeats_is_whole() {
        let page = long_page("again", 400);
        let (_directory, path, transcript) = written(&format!("{page}\n{page}\n{page}\n{page}\n"));
        let raw_tokens = solstone_core_tokens::count(&transcript);
        assert!(raw_tokens > BUDGET);
        let outcome = read_files("sense", &transcript, raw_tokens, &[path], BUDGET);
        let reading = outcome.reading.expect("read");
        let event = outcome.event.expect("event");
        assert_closed_browser_event(&event);
        assert_eq!(event["built"], json!(true));
        assert_eq!(event["partial"], json!(false));
        assert_eq!(event["lines_left_out"], json!(0));
        assert_eq!(event["chars_left_out"], json!(0));
        assert_eq!(reading.pages_not_whole, 0);
        assert!(reading.input_budget().is_none());
    }

    #[test]
    fn a_rendering_it_cannot_locate_leaves_the_ordinary_path_and_logs_reason() {
        let (_directory, path, transcript) = written(&long_page("elsewhere", 800));
        let miss = "no such rendering in here";
        let outcome = read_files(
            "sense",
            miss,
            BUDGET + 100,
            std::slice::from_ref(&path),
            BUDGET,
        );
        assert!(outcome.reading.is_none());
        let event = outcome.event.expect("event");
        assert_closed_browser_event(&event);
        assert_eq!(event["built"], json!(false));
        assert_eq!(event["reason"], json!("rendered_not_located"));
        assert_eq!(event["match_count"], json!(0));

        let duplicated = format!("{transcript}\n{transcript}");
        let dup_tokens = solstone_core_tokens::count(&duplicated);
        let outcome = read_files("sense", &duplicated, dup_tokens, &[path], BUDGET);
        assert!(outcome.reading.is_none());
        let event = outcome.event.expect("event");
        assert_closed_browser_event(&event);
        assert_eq!(event["built"], json!(false));
        assert_eq!(event["reason"], json!("rendered_not_located"));
        assert_eq!(event["match_count"], json!(2));
    }

    #[test]
    fn a_default_stream_segment_is_read_where_it_sits_under_its_day() {
        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20261103/120000_300");
        fs::create_dir_all(&segment).unwrap();
        let (_directory, path, transcript) = written(&format!(
            "{}\n{}\n",
            long_page("oldest", 3000),
            long_page("newest", 3000)
        ));
        fs::copy(&path, segment.join("browser_pages.jsonl")).unwrap();
        let mut config = Map::new();
        for (key, value) in [
            ("day", "20261103"),
            ("stream", "_default"),
            ("segment", "120000_300"),
            ("prompt", "Read."),
        ] {
            config.insert(key.into(), json!(value));
        }
        config.insert("max_output_tokens".into(), json!(6912));
        config.insert("transcript".into(), json!(transcript));
        let outcome = prepare("sense", &config, journal.path());
        assert!(outcome.reading.is_some());
        let event = outcome.event.expect("event");
        assert_closed_browser_event(&event);
        assert_eq!(event["built"], json!(true));
    }

    #[test]
    fn a_segment_that_fits_holds_no_browser_file_or_lacks_valid_coords_emits_no_event() {
        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20261103/web/120000_300");
        fs::create_dir_all(&segment).unwrap();
        let mut config = Map::new();
        for (key, value) in [
            ("day", "20261103"),
            ("stream", "web"),
            ("segment", "120000_300"),
            ("prompt", "Read."),
        ] {
            config.insert(key.into(), json!(value));
        }
        config.insert("max_output_tokens".into(), json!(6912));
        config.insert("transcript".into(), json!("short"));
        let outcome = prepare("sense", &config, journal.path());
        assert!(outcome.reading.is_none());
        assert!(outcome.event.is_none());

        // Over floor but no browser_*.jsonl files.
        config.insert("transcript".into(), json!("word ".repeat(40_000)));
        let outcome = prepare("sense", &config, journal.path());
        assert!(outcome.reading.is_none());
        assert!(outcome.event.is_none());

        // Missing max_output_tokens.
        let mut no_budget = config.clone();
        no_budget.remove("max_output_tokens");
        let outcome = prepare("sense", &no_budget, journal.path());
        assert!(outcome.reading.is_none());
        assert!(outcome.event.is_none());

        // Invalid / empty coordinates or missing directory, even on excluded shapes.
        for (key, bad) in [
            ("day", ""),
            ("segment", ""),
            ("stream", ""),
            ("day", "20990101"),
        ] {
            let mut bad_cfg = config.clone();
            bad_cfg.insert(key.into(), json!(bad));
            bad_cfg.insert("activity".into(), json!({"id": "a1"}));
            let outcome = prepare("sense", &bad_cfg, journal.path());
            assert!(outcome.reading.is_none(), "{key}={bad}");
            assert!(outcome.event.is_none(), "{key}={bad}");
        }
    }

    #[test]
    fn not_built_browser_reasons_precedence_and_content_free_invariant() {
        let sentinel_host = "SENTINEL_HOST_99182";
        let sentinel_title = "SENTINEL_TITLE_44123";
        let sentinel_url = format!("https://{sentinel_title}.example/");
        let page = long_page(sentinel_title, 3000);
        let (_dir, path, transcript) = written(&format!("{page}\n{}", long_page("second", 3000)));

        let journal = tempfile::tempdir().unwrap();
        let segment = journal.path().join("chronicle/20261103/web/120000_300");
        fs::create_dir_all(&segment).unwrap();
        let browser_file = segment.join(format!("browser_{sentinel_host}.jsonl"));
        fs::copy(&path, &browser_file).unwrap();

        let base_config = || {
            let mut config = Map::new();
            for (key, value) in [
                ("day", "20261103"),
                ("stream", "web"),
                ("segment", "120000_300"),
                ("prompt", "Read."),
            ] {
                config.insert(key.into(), json!(value));
            }
            config.insert("max_output_tokens".into(), json!(6912));
            config.insert("transcript".into(), json!(transcript));
            config
        };

        let assert_no_sentinels = |event: &Value| {
            let serialized = event.to_string();
            assert!(!serialized.contains(sentinel_host), "{serialized}");
            assert!(!serialized.contains(sentinel_title), "{serialized}");
            assert!(!serialized.contains(&sentinel_url), "{serialized}");
            assert!(!serialized.contains("Line 0 of"), "{serialized}");
            assert!(!serialized.contains("chronicle"), "{serialized}");
        };

        // Built event is content-free.
        let built = prepare("sense", &base_config(), journal.path());
        assert!(built.reading.is_some());
        let built_ev = built.event.expect("built event");
        assert_closed_browser_event(&built_ev);
        assert_no_sentinels(&built_ev);

        // Exclusion precedence: excluded_request_shape > screen_batch_cuts > product_names_view.
        let mut all_three = base_config();
        all_three.insert("activity".into(), json!({"id": "a1"}));
        all_three.insert("_screen_batch_cuts".into(), json!([]));
        all_three.insert(
            crate::product_names::VIEW_KEY.into(),
            json!({"text": "view", "original_sha256": "a", "view_sha256": "b", "lines": [], "gaps": []}),
        );
        let outcome = prepare("screen", &all_three, journal.path());
        assert!(outcome.reading.is_none());
        let ev = outcome.event.expect("event");
        assert_closed_browser_event(&ev);
        assert_eq!(ev["reason"], json!("excluded_request_shape"));
        assert_no_sentinels(&ev);

        let mut cuts_and_view = base_config();
        cuts_and_view.insert("_screen_batch_cuts".into(), json!([]));
        cuts_and_view.insert(
            crate::product_names::VIEW_KEY.into(),
            json!({"text": "view", "original_sha256": "a", "view_sha256": "b", "lines": [], "gaps": []}),
        );
        let outcome = prepare("screen", &cuts_and_view, journal.path());
        assert!(outcome.reading.is_none());
        let ev = outcome.event.expect("event");
        assert_closed_browser_event(&ev);
        assert_eq!(ev["reason"], json!("screen_batch_cuts"));
        assert_no_sentinels(&ev);

        let mut view_only = base_config();
        view_only.insert(
            crate::product_names::VIEW_KEY.into(),
            json!({"text": "view", "original_sha256": "a", "view_sha256": "b", "lines": [], "gaps": []}),
        );
        let outcome = prepare("sense", &view_only, journal.path());
        assert!(outcome.reading.is_none());
        let ev = outcome.event.expect("event");
        assert_closed_browser_event(&ev);
        assert_eq!(ev["reason"], json!("product_names_view"));
        assert_no_sentinels(&ev);

        // non_browser_exceeds_budget: huge non-browser text alongside browser rendering.
        let mut big_rest = base_config();
        big_rest.insert(
            "transcript".into(),
            json!(format!("{transcript}\n{}", "extra ".repeat(30_000))),
        );
        let outcome = prepare("sense", &big_rest, journal.path());
        assert!(outcome.reading.is_none());
        let ev = outcome.event.expect("event");
        assert_closed_browser_event(&ev);
        assert_eq!(ev["reason"], json!("non_browser_exceeds_budget"));
        assert_no_sentinels(&ev);

        // headings_exceed_budget: room > 0 after non-browser text, but too small for page headings.
        let non_browser_tokens = solstone_core_tokens::count(
            "## 2026-11-03 12:00:00 - 12:04:59\n\n### Browser Content\n\n\n### desktop activity\nFront app noted.\n",
        );
        let outcome = read_files(
            "sense",
            &transcript,
            40_000,
            std::slice::from_ref(&browser_file),
            non_browser_tokens + 5,
        );
        assert!(outcome.reading.is_none());
        let ev = outcome.event.expect("event");
        assert_closed_browser_event(&ev);
        assert_eq!(ev["reason"], json!("headings_exceed_budget"));
        assert_no_sentinels(&ev);

        // empty_browser_render: browser_*.jsonl file produces no attended chunks.
        fs::write(&browser_file, "\n").unwrap();
        let outcome = prepare("sense", &base_config(), journal.path());
        assert!(outcome.reading.is_none());
        let ev = outcome.event.expect("event");
        assert_closed_browser_event(&ev);
        assert_eq!(ev["reason"], json!("empty_browser_render"));
        assert_no_sentinels(&ev);

        // read_failed: replace browser_<sentinel_host>.jsonl with a directory so read_to_string fails.
        fs::remove_file(&browser_file).unwrap();
        fs::create_dir(&browser_file).unwrap();
        let outcome = prepare("sense", &base_config(), journal.path());
        assert!(outcome.reading.is_none());
        let ev = outcome.event.expect("event");
        assert_closed_browser_event(&ev);
        assert_eq!(ev["reason"], json!("read_failed"));
        assert_no_sentinels(&ev);
    }

    #[test]
    fn prepare_to_generate_response_emits_floor_reading_on_whole_window_and_on_refusal() {
        struct RecordingExecutor {
            seen_overflow: Mutex<Option<String>>,
            refuse: bool,
        }
        impl solstone_core_generate::GenerateExecutor for RecordingExecutor {
            fn execute(
                &self,
                request: &solstone_core_generate::GenerateRequest,
            ) -> Result<solstone_core_generate::GenerateResponse, solstone_core_generate::ClientError>
            {
                *self.seen_overflow.lock().unwrap() = request.overflow_text.clone();
                if self.refuse {
                    Ok(solstone_core_generate::GenerateResponse::Refused(
                        solstone_core_generate::RefusedResponse {
                            id: None,
                            reason: solstone_core_generate::RefusalReason::IncompleteJson,
                            reason_code: None,
                            retryable: true,
                            blocking: false,
                            reset_at_ms: None,
                            provider: None,
                            detail: "simulated refusal".to_owned(),
                        },
                    ))
                } else {
                    Ok(solstone_core_generate::GenerateResponse::Generated(
                        Box::new(solstone_core_generate::GeneratedResponse {
                            id: None,
                            text: r#"{"summary":"ok","topics":[],"entities":[]}"#.to_owned(),
                            model: "test-model".to_owned(),
                            usage: json!({}),
                            finish_reason: "stop".to_owned(),
                            thinking: None,
                            schema_validation: None,
                            input_budget: None,
                            request_budget: None,
                            inference: None,
                            hints_applied: Vec::new(),
                        }),
                    ))
                }
            }
        }

        let content = format!(
            "{}\n{}\n",
            long_page("alpha", 2500),
            long_page("beta", 2500)
        );
        let (_root, paths, context) =
            prepare_fixture_journal("web", "browser_pages.jsonl", &content);
        let req = json!({
            "name": "sense",
            "day": "20261103",
            "stream": "web",
            "segment": "120000_300",
        })
        .as_object()
        .unwrap()
        .clone();

        // Case 1: Large window returns Ok with input_budget: None.
        let mut prepared = crate::prepare::prepare(
            req.clone(),
            &paths,
            &context,
            crate::prepare::PrepareMode::Execute,
        )
        .expect("prepare");
        let expected_overflow = prepared
            .floor_reading
            .as_ref()
            .expect("floor reading built")
            .text
            .clone();
        assert!(prepared.topic_input_kinds.as_ref().is_some_and(|k| {
            k.contains(&solstone_core_format::content::AdmittedCategory::ScreenText)
        }));
        let executor = RecordingExecutor {
            seen_overflow: Mutex::new(None),
            refuse: false,
        };
        let mut out = Vec::new();
        let _ = crate::generate_response(&mut prepared, &executor, &mut out).expect("ok");
        assert_eq!(
            executor.seen_overflow.lock().unwrap().as_deref(),
            Some(expected_overflow.as_str())
        );
        let events: Vec<Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let floor_indices: Vec<usize> = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| (e["event"] == "floor_reading").then_some(i))
            .collect();
        let call_index = events
            .iter()
            .position(|e| e["event"] == "generate_call")
            .expect("generate_call");
        assert_eq!(floor_indices.len(), 1);
        assert!(floor_indices[0] < call_index);
        let ev = &events[floor_indices[0]];
        assert_closed_browser_event(ev);
        assert_eq!(ev["talent"], json!("sense"));
        assert_eq!(ev["built"], json!(true));
        assert_eq!(ev["partial"], json!(true));

        // Case 2: Generate call refuses — floor_reading still appears once before generate_call.
        let mut prepared_refused =
            crate::prepare::prepare(req, &paths, &context, crate::prepare::PrepareMode::Execute)
                .expect("prepare");
        let refusing = RecordingExecutor {
            seen_overflow: Mutex::new(None),
            refuse: true,
        };
        let mut out_refused = Vec::new();
        assert!(
            crate::generate_response(&mut prepared_refused, &refusing, &mut out_refused).is_err()
        );
        let events: Vec<Value> = String::from_utf8(out_refused)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let floor_indices: Vec<usize> = events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| (e["event"] == "floor_reading").then_some(i))
            .collect();
        let call_index = events
            .iter()
            .position(|e| e["event"] == "generate_call")
            .expect("generate_call");
        assert_eq!(floor_indices.len(), 1);
        assert!(floor_indices[0] < call_index);
        assert_closed_browser_event(&events[floor_indices[0]]);
    }

    #[test]
    fn terminal_only_segment_handled_by_terminal_reading_emits_no_floor_reading_event() {
        let big_line = "cargo test output line with distinct tokens ".repeat(800);
        let frame = json!({
            "timestamp": 0.001,
            "analysis": {"primary": "tmux", "visual_description": "A terminal"},
            "content": {
                "tmux": {
                    "session": "main",
                    "window": {"id": "@0", "index": 0, "name": "dev"},
                    "windows": [{"id": "@0", "index": 0, "name": "dev", "active": true}],
                    "panes": [{
                        "id": "%0",
                        "index": 0,
                        "left": 0,
                        "top": 0,
                        "width": 80,
                        "height": 24,
                        "active": true,
                        "content": format!("$ run\n{big_line}\ndone"),
                    }]
                }
            }
        })
        .to_string();
        let (_root, paths, context) =
            prepare_fixture_journal("device", "tmux_main_screen.jsonl", &format!("{frame}\n"));
        let req = json!({
            "name": "sense",
            "day": "20261103",
            "stream": "device",
            "segment": "120000_300",
        })
        .as_object()
        .unwrap()
        .clone();
        let prepared =
            crate::prepare::prepare(req, &paths, &context, crate::prepare::PrepareMode::Execute)
                .expect("prepare");
        assert!(prepared.terminal_reading.is_some());
        assert!(prepared.floor_reading.is_none());
        assert!(prepared.floor_reading_event.is_none());
    }
}
