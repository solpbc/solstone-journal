// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;

use jiff::ToSpan;
use serde_json::Value;

use crate::weekly_reflection::{
    Candidate, DayClassification, DayReport, Said, WeeklyReflectionState, assemble_reflection,
};
use solstone_core_home::weekly::{WeekJudgment, judge, page_model};

fn classification_places() -> Vec<(DayClassification, &'static str)> {
    [
        DayClassification::NothingShared,
        DayClassification::NotReady,
        DayClassification::NotOnPage,
        DayClassification::Memory,
        DayClassification::Unreadable,
    ]
    .into_iter()
    .map(|classification| {
        let place = match classification {
            DayClassification::NothingShared => "nothing_shared",
            DayClassification::NotReady => "not_ready",
            DayClassification::NotOnPage => "not_on_page",
            DayClassification::Memory => "memory",
            DayClassification::Unreadable => "unreadable",
        };
        (classification, place)
    })
    .collect()
}

#[test]
fn producer_week_opens_in_the_reader() {
    let places = classification_places();
    let mut assigned = places.clone();
    let filler = places[0];
    while !assigned.len().is_multiple_of(7) {
        assigned.push(filler);
    }

    let root = tempfile::tempdir().unwrap();
    let first = jiff::civil::date(2026, 3, 8);
    for (week_index, chunk) in assigned.chunks(7).enumerate() {
        let start = first + (week_index as i64 * 7).days();
        let mut reports = Vec::with_capacity(7);
        let mut candidates = Vec::new();
        for (offset, (classification, _)) in chunk.iter().enumerate() {
            let day = solstone_core_time::day_key(start + (offset as i64).days());
            if matches!(classification, DayClassification::Memory) {
                candidates.push(Candidate {
                    day: day.clone(),
                    position: 0,
                    text: "A memory from this day.".to_owned(),
                    placeholder: false,
                    word_count: 5,
                });
            }
            reports.push(DayReport {
                day,
                classification: *classification,
            });
        }

        let said = vec![
            Said {
                speech_file: format!("{}/mic/090000_300/audio.jsonl", reports[0].day),
                sentence_id: 1,
                day: reports[0].day.clone(),
                facet: "work".to_owned(),
                record_id: "meeting_1".to_owned(),
                quote: "I'll get you the deck by friday".to_owned(),
            },
            Said {
                speech_file: format!("{}/mic/090000_300/audio.jsonl", reports[1].day),
                sentence_id: 1,
                day: reports[1].day.clone(),
                facet: "work".to_owned(),
                record_id: "meeting_1".to_owned(),
                quote: "let's go with blue then".to_owned(),
            },
        ];
        let start_day = reports[0].day.clone();
        let state = WeeklyReflectionState {
            publication: Default::default(),
            start_day: start_day.clone(),
            end_day: reports[6].day.clone(),
            today: start,
            generated_at: "2026-03-15T18:00:00Z".to_owned(),
            day_reports: reports,
            slots: Vec::new(),
            all_candidates: Vec::new(),
            said,
            has_experiences: false,
            kept: None,
        };
        let (_markdown, document) =
            assemble_reflection(&state, "model", None, &candidates).unwrap();
        let path = root
            .path()
            .join(format!("reflections/weekly/{start_day}.json"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &document).unwrap();

        let doc: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let WeekJudgment::Page(trusted) = judge(root.path(), &start_day) else {
            panic!("week {start_day} did not open");
        };
        let solstone_core_home::weekly::Said::Entries(entries) = &trusted.said else {
            panic!("said list was unreadable");
        };
        let raw_said = doc["said"].as_array().unwrap();
        assert_eq!(entries.len(), raw_said.len());
        for (entry, raw) in entries.iter().zip(raw_said) {
            assert_eq!(entry.id, raw["id"].as_str().unwrap());
            assert_eq!(entry.key, raw["key"].as_str().unwrap());
            assert_eq!(entry.day, raw["day"].as_str().unwrap());
            assert_eq!(entry.quote, raw["quote"].as_str().unwrap());
            assert_eq!(entry.uri, raw["source"]["uri"].as_str().unwrap());
        }

        let model = page_model(root.path(), &start_day, 2026, &|_| false).unwrap();
        let cells = model["cells"].as_array().unwrap();
        let doc_days = doc["days"].as_array().unwrap();
        assert_eq!(cells.len(), 7);
        assert_eq!(doc_days.len(), 7);
        for (offset, cell) in cells.iter().enumerate() {
            assert_eq!(cell["state"], doc_days[offset]["state"]);
            assert_eq!(cell["state"].as_str().unwrap(), chunk[offset].1);
            let name = cell["accessible_name"].as_str().unwrap();
            let phrase = name.split_once(", ").map(|(_, phrase)| phrase).unwrap();
            assert!(!phrase.is_empty());
        }
    }
}

#[test]
fn producer_experiences_only_and_direct_weeks_open_in_home_reader() {
    let root = tempfile::tempdir().unwrap();
    let facet_dir = root.path().join("facets/personal");
    fs::create_dir_all(facet_dir.join("experiences")).unwrap();
    fs::write(facet_dir.join("facet.json"), r#"{"title":"Personal"}"#).unwrap();

    // 1. Experiences-only week produced with selection="none", memories=[], has_experiences=true.
    let exp_week = "20260308";
    fs::write(
        facet_dir.join("experiences/20260308.jsonl"),
        serde_json::json!({
            "id": "exp_sun",
            "primary_facet": "personal",
            "anchor_day": "20260308",
            "started_at": "2026-03-08T10:00:00",
            "ended_at": "2026-03-08T12:00:00",
            "hidden": false,
            "title": "Coast *hike*\nloop",
            "summary": "Walked the ridge trail.",
        })
        .to_string(),
    )
    .unwrap();
    let exp_days: Vec<DayReport> = (0..7)
        .map(|i| DayReport {
            day: format!("202603{:02}", 8 + i),
            classification: if i == 0 {
                DayClassification::NotOnPage
            } else {
                DayClassification::NothingShared
            },
        })
        .collect();
    let exp_state = WeeklyReflectionState {
        publication: Default::default(),
        start_day: exp_week.to_owned(),
        end_day: "20260314".to_owned(),
        today: jiff::civil::date(2026, 3, 16),
        generated_at: "2026-03-15T18:00:00Z".to_owned(),
        day_reports: exp_days,
        slots: Vec::new(),
        all_candidates: Vec::new(),
        said: Vec::new(),
        has_experiences: true,
        kept: None,
    };
    let (exp_md, exp_json) = assemble_reflection(&exp_state, "none", None, &[]).unwrap();
    assert!(exp_md.is_empty());
    let exp_path = root
        .path()
        .join(format!("reflections/weekly/{exp_week}.json"));
    fs::create_dir_all(exp_path.parent().unwrap()).unwrap();
    fs::write(&exp_path, &exp_json).unwrap();

    assert!(matches!(
        judge(root.path(), exp_week),
        WeekJudgment::Page(_)
    ));
    let exp_model = page_model(root.path(), exp_week, 2026, &|_| false).unwrap();
    assert!(exp_model["rows"].as_array().unwrap().is_empty());
    assert_eq!(exp_model["cells"][0]["state"], "memory");
    assert_eq!(exp_model["intro"], "your week, a memory from one day.");
    assert_eq!(exp_model["week_days"][0]["experiences"][0]["id"], "exp_sun");

    let now = jiff::Timestamp::from_second(1773700000).unwrap();
    let ctx = solstone_core_home::HomeContext::new(root.path(), now);
    let exp_card = solstone_core_home::weekly::card(&ctx);
    assert_eq!(exp_card["state"], "week");
    assert_eq!(
        exp_card["memory"],
        "**Coast \\*hike\\* loop**\n\nWalked the ridge trail."
    );

    // 2. Single-choice direct week produced with selection="direct", model=None.
    let direct_week = "20260315";
    let direct_cand = Candidate {
        day: "20260316".to_owned(),
        position: 0,
        text: "Reviewed the Q2 budget notes.".to_owned(),
        placeholder: false,
        word_count: 5,
    };
    let direct_days: Vec<DayReport> = (0..7)
        .map(|i| DayReport {
            day: format!("202603{:02}", 15 + i),
            classification: if i == 1 {
                DayClassification::Memory
            } else {
                DayClassification::NothingShared
            },
        })
        .collect();
    let direct_state = WeeklyReflectionState {
        publication: Default::default(),
        start_day: direct_week.to_owned(),
        end_day: "20260321".to_owned(),
        today: jiff::civil::date(2026, 3, 23),
        generated_at: "2026-03-22T18:00:00Z".to_owned(),
        day_reports: direct_days,
        slots: Vec::new(),
        all_candidates: Vec::new(),
        said: Vec::new(),
        has_experiences: false,
        kept: None,
    };
    let (_direct_md, direct_json) =
        assemble_reflection(&direct_state, "direct", None, &[direct_cand]).unwrap();
    let direct_path = root
        .path()
        .join(format!("reflections/weekly/{direct_week}.json"));
    fs::write(&direct_path, &direct_json).unwrap();

    assert!(matches!(
        judge(root.path(), direct_week),
        WeekJudgment::Page(_)
    ));
    let direct_model = page_model(root.path(), direct_week, 2026, &|_| false).unwrap();
    assert_eq!(direct_model["rows"][0]["day"], "20260316");
    assert_eq!(
        direct_model["rows"][0]["text"],
        "Reviewed the Q2 budget notes."
    );
}
