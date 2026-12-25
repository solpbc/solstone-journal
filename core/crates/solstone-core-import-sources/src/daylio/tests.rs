// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};

use solstone_core_time::zone;

use super::{
    Choice, Column, FileError, FoldSide, Ledger, Limit, MAX_FIELD_BYTES, PlanRequest, RowFailure,
    StoredOccurrence, detects, note_imports, plan, read_diary, review_page,
};

const SECRET_PHRASE: &str = "ZXQ-DIARY-PHRASE";

#[test]
fn test_secrecy_fixture_phrase_never_leaks_in_errors() {
    // Unterminated quote containing SECRET_PHRASE
    let unterminated = format!(
        "full_date,date,weekday,time,mood,activities,note_title,note\n\
         2026-01-01,Jan 1,Thursday,12:00,good,\"work,\",Title,\"incomplete {SECRET_PHRASE}"
    );
    let err = read_diary(unterminated.as_bytes()).expect_err("unterminated quote must fail");
    let display_str = format!("{err}");
    let debug_str = format!("{err:?}");
    assert!(
        !display_str.contains(SECRET_PHRASE),
        "Display leaked secret phrase: {display_str}"
    );
    assert!(
        !debug_str.contains(SECRET_PHRASE),
        "Debug leaked secret phrase: {debug_str}"
    );

    // Invalid UTF-8 containing SECRET_PHRASE
    let mut bad_utf8 = format!(
        "full_date,date,weekday,time,mood,activities,note_title,note\n\
         2026-01-01,Jan 1,Thursday,12:00,good,work,Title,{SECRET_PHRASE}"
    )
    .into_bytes();
    bad_utf8.push(0xFF); // Invalid UTF-8 byte
    let err2 = read_diary(bad_utf8.as_slice()).expect_err("invalid UTF-8 must fail");
    let display2 = format!("{err2}");
    let debug2 = format!("{err2:?}");
    assert!(
        !display2.contains(SECRET_PHRASE),
        "Display leaked secret phrase: {display2}"
    );
    assert!(
        !debug2.contains(SECRET_PHRASE),
        "Debug leaked secret phrase: {debug2}"
    );

    // Valid row sample DOES contain SECRET_PHRASE
    let valid = format!(
        "full_date,date,weekday,time,mood,activities,note_title,note\n\
         2026-01-01,Jan 1,Thursday,12:00,good,work,Title,{SECRET_PHRASE}\n"
    );
    let diary = read_diary(valid.as_bytes()).expect("valid diary");
    let denver = zone("America/Denver").unwrap();
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let page = review_page(&diary, &req, 0);
    assert_eq!(page.rows.len(), 1);
    let sample = page.rows[0].sample.as_ref().expect("sample exists");
    assert!(
        sample.body.contains(SECRET_PHRASE),
        "Sample should contain secret phrase"
    );
}

#[test]
fn test_case1_modern_headers_bom_extra_columns_legacy_header_only() {
    // Modern with UTF-8 BOM, reordered headers, and extra column
    let mut modern_bom = vec![0xef, 0xbb, 0xbf];
    modern_bom.extend_from_slice(
        b"time,date,mood,custom_scale,activities,full_date,weekday,note_title,note\n\
          12:30,Jan 1,great,high,hiking,2026-01-01,Thursday,Summit,Great day!\n",
    );
    assert!(detects(&modern_bom));

    let diary = read_diary(modern_bom.as_slice()).expect("read modern diary");
    assert_eq!(diary.extra_columns, vec!["custom_scale"]);
    assert_eq!(diary.rows.len(), 1);
    assert_eq!(
        diary.rows[0].extras,
        vec![("custom_scale".to_owned(), "high".to_owned())]
    );

    // Extra column reorder should not change canonical identity/confirmation
    let modern_bom2 = b"time,date,mood,activities,custom_scale,full_date,weekday,note_title,note\n\
                        12:30,Jan 1,great,hiking,high,2026-01-01,Thursday,Summit,Great day!\n";
    let diary2 = read_diary(modern_bom2.as_slice()).expect("read modern diary 2");
    let denver = zone("America/Denver").unwrap();
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let plan1 = plan(&diary, &req).expect("plan 1");
    let plan2 = plan(&diary2, &req).expect("plan 2");
    assert_eq!(plan1.confirmation, plan2.confirmation);

    // Extra column survives into the rendered document
    let contents = &plan1.files[0].contents;
    assert!(contents.contains("custom_scale: high"));

    // Legacy exactly seven headers
    let legacy = b"year,date,weekday,time,mood,activities,note\n\
                   2026,January 1,Thursday,12:30,great,hiking,Great day!\n";
    assert!(detects(legacy));
    let legacy_diary = read_diary(legacy.as_slice()).expect("read legacy diary");
    assert_eq!(legacy_diary.layout, super::Layout::Legacy);
    assert_eq!(legacy_diary.rows.len(), 1);
    assert_eq!(legacy_diary.rows[0].title, "");

    // Header-only
    let header_only = b"full_date,date,weekday,time,mood,activities,note_title,note\n";
    assert!(detects(header_only));
    let empty_err = read_diary(header_only.as_slice()).expect_err("header only is empty");
    assert_eq!(empty_err, FileError::Empty);
}

#[test]
fn test_case2_distinct_non_claims_and_errors() {
    // Strava-shaped header
    let strava = b"Activity ID,Activity Date,Activity Name,Activity Type\n1,2,3,4\n";
    assert!(!detects(strava));
    assert_eq!(
        read_diary(strava.as_slice()).unwrap_err(),
        FileError::UnrecognizedHeader
    );

    // Empty file
    assert!(!detects(b""));
    assert_eq!(read_diary(b"".as_slice()).unwrap_err(), FileError::Empty);

    // Blank header cell
    let blank_hdr = b"full_date,date,weekday,time,,activities,note_title,note\n";
    assert!(!detects(blank_hdr));
    assert_eq!(
        read_diary(blank_hdr.as_slice()).unwrap_err(),
        FileError::BlankHeader { index: 4 }
    );

    // Duplicate header name
    let dup_hdr = b"full_date,date,weekday,time,mood,mood,note_title,note\n";
    assert!(!detects(dup_hdr));
    assert_eq!(
        read_diary(dup_hdr.as_slice()).unwrap_err(),
        FileError::DuplicateHeader { index: 5 }
    );

    // Partially overlapping names
    let partial = b"full_date,time,mood,note\n";
    assert!(!detects(partial));
    assert_eq!(
        read_diary(partial.as_slice()).unwrap_err(),
        FileError::UnrecognizedHeader
    );
}

#[test]
fn test_case3_quoted_comma_newline_crlf_doubled_quotes() {
    let csv_data = "full_date,date,weekday,time,mood,activities,note_title,note\r\n\
                    2026-05-10,May 10,Sunday,09:15,good,\"reading, coding\",\"My \"\"Title\"\"\",\"Line 1\nLine 2\"\r\n";
    let diary = read_diary(csv_data.as_bytes()).expect("read complex csv");
    assert_eq!(diary.rows.len(), 1);
    let row = &diary.rows[0];
    assert_eq!(row.activities, "reading, coding");
    assert_eq!(row.title, "My \"Title\"");
    assert_eq!(row.body, "Line 1\nLine 2");
}

#[test]
fn test_case4_field_count_bad_date_clock_and_omission() {
    let data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                2026-01-01,Jan 1,Thu,08:00,good,reading,Title,Valid Row 1\n\
                2026-01-02,Jan 2,Fri,08:05:00,good,reading,Title,Bad Time Row 2\n\
                2026-02-31,Feb 31,Sat,09:00,good,reading,Title,Bad Date Row 3\n\
                2026-01-04,too,few,fields\n\
                2026-01-05,Jan 5,Mon,10:00,rad,,,\n"; // Mood only

    let diary = read_diary(data.as_bytes()).expect("read with recoverable failures");
    assert_eq!(diary.rows.len(), 2); // rows 1 and 5
    assert_eq!(diary.failures.len(), 3); // rows 2, 3, 4

    assert_eq!(diary.failures[0], RowFailure::LocalTime { record: 2 });
    assert_eq!(
        diary.failures[1],
        RowFailure::LocalDate {
            record: 3,
            column: Column::FullDate
        }
    );
    assert_eq!(
        diary.failures[2],
        RowFailure::FieldCount {
            record: 4,
            expected: 8,
            actual: 4
        }
    );

    let denver = zone("America/Denver").unwrap();
    let mut req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };

    // Unomitted failures block planning
    let blocked_plan = plan(&diary, &req).expect("blocked plan");
    assert!(blocked_plan.size.is_none());
    assert!(!blocked_plan.blockers.is_empty());

    // After omitting records 2, 3, 4, planning succeeds
    req.omit.insert(2);
    req.omit.insert(3);
    req.omit.insert(4);
    let ok_plan = plan(&diary, &req).expect("unblocked plan");
    assert!(ok_plan.size.is_some());
    assert_eq!(ok_plan.new_entries, 2); // Row 1 and Row 5 (mood-only)
    assert_eq!(ok_plan.size.as_ref().unwrap().skipped, 3);
}

#[test]
fn test_case5_clock_equivalence() {
    let data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                2026-01-01,Jan 1,Thu,8:05,good,read,T,Row 1\n\
                2026-01-01,Jan 1,Thu,08:05,good,read,T,Row 1\n\
                2026-01-01,Jan 1,Thu,8:05 AM,good,read,T,Row 1\n\
                2026-01-01,Jan 1,Thu,8:05 PM,good,read,T,Row 1\n";

    let diary = read_diary(data.as_bytes()).expect("read clocks");
    assert_eq!(diary.rows.len(), 4);
    assert_eq!(diary.rows[0].civil_time, "08:05");
    assert_eq!(diary.rows[1].civil_time, "08:05");
    assert_eq!(diary.rows[2].civil_time, "08:05");
    assert_eq!(diary.rows[3].civil_time, "20:05");

    let fp0 = super::plan::canonical_fingerprint(&diary.rows[0]);
    let fp1 = super::plan::canonical_fingerprint(&diary.rows[1]);
    let fp2 = super::plan::canonical_fingerprint(&diary.rows[2]);
    let fp3 = super::plan::canonical_fingerprint(&diary.rows[3]);

    assert_eq!(fp0, fp1);
    assert_eq!(fp0, fp2);
    assert_ne!(fp0, fp3);
}

#[test]
fn test_case6_legacy_wrong_weekday() {
    // 2020-01-23 was actually Thursday, but Daylio says Friday
    let legacy = "year,date,weekday,time,mood,activities,note\n\
                  2020,January 23,Friday,10:00,good,work,Note body\n";
    let diary = read_diary(legacy.as_bytes()).expect("read legacy wrong weekday");
    assert_eq!(diary.rows.len(), 1);
    assert_eq!(diary.rows[0].civil_date, "2020-01-23");
    assert_eq!(diary.rows[0].display_date, "January 23");
    assert_eq!(diary.rows[0].display_weekday, "Friday");
    assert_eq!(diary.rows[0].display_clock, "10:00");

    let denver = zone("America/Denver").unwrap();
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let p = plan(&diary, &req).expect("plan");
    let occ = &p.next_ledger.occurrences[0];
    assert_eq!(occ.display_date, "January 23");
    assert_eq!(occ.display_weekday, "Friday");
    assert_eq!(occ.display_clock, "10:00");
    assert_eq!(occ.mood, "good");
    assert_eq!(occ.activities, "work");
    assert_eq!(occ.body, "Note body");
}

#[test]
fn test_case7_denver_dst_gap_and_fold() {
    let denver = zone("America/Denver").unwrap();

    // Denver DST Gap: 2026-03-08 02:30 does not exist
    let gap_data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                    2026-03-08,Mar 8,Sun,02:30,good,read,Gap,Body\n";
    let gap_diary = read_diary(gap_data.as_bytes()).expect("read gap");
    let req_gap = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let gap_plan = plan(&gap_diary, &req_gap).expect("gap plan");
    assert!(gap_plan.size.is_none());
    assert!(!gap_plan.blockers.is_empty());
    assert!(gap_plan.blockers[0].contains("daylight saving gap"));

    // Denver DST Fold: 2026-11-01 01:30 is ambiguous
    let fold_data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                     2026-11-01,Nov 1,Sun,01:30,good,read,Fold,Body\n";
    let fold_diary = read_diary(fold_data.as_bytes()).expect("read fold");

    // Unresolved fold blocks
    let mut req_fold = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let unplaced_fold = plan(&fold_diary, &req_fold).expect("unplaced fold");
    assert!(unplaced_fold.size.is_none());

    // Unplaced Denver fold review lists #earlier and #later and no prior snippet
    let fold_page = review_page(&fold_diary, &req_fold, 0);
    assert_eq!(fold_page.rows[0].kind, super::ReviewKind::UnplacedFold);
    assert_eq!(fold_page.rows[0].targets.len(), 2);
    assert_eq!(fold_page.rows[0].targets[0].id, "2026-11-01T01:30#earlier");
    assert!(fold_page.rows[0].targets[0].prior.is_none());
    assert_eq!(fold_page.rows[0].targets[1].id, "2026-11-01T01:30#later");
    assert!(fold_page.rows[0].targets[1].prior.is_none());

    // Earlier fold choice
    req_fold
        .fold_choices
        .insert("2026-11-01T01:30".to_owned(), FoldSide::Earlier);
    let plan_earlier = plan(&fold_diary, &req_fold).expect("earlier fold");
    assert!(plan_earlier.size.is_some());
    let occ_earlier = &plan_earlier.next_ledger.occurrences[0];
    let ts_earlier = jiff::Timestamp::from_second(occ_earlier.window_start_epoch).unwrap();
    let offset_earlier = denver.to_offset(ts_earlier);
    assert!(offset_earlier.to_string().starts_with("-06"));

    // Later fold choice
    req_fold
        .fold_choices
        .insert("2026-11-01T01:30".to_owned(), FoldSide::Later);
    let plan_later = plan(&fold_diary, &req_fold).expect("later fold");
    assert!(plan_later.size.is_some());
    let occ_later = &plan_later.next_ledger.occurrences[0];
    let ts_later = jiff::Timestamp::from_second(occ_later.window_start_epoch).unwrap();
    let offset_later = denver.to_offset(ts_later);
    assert!(offset_later.to_string().starts_with("-07"));
}

#[test]
fn test_case8_segment_keys_and_length_bump() {
    let denver = zone("America/Denver").unwrap();

    // Two different entries at the same minute
    let data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                2026-06-01,Jun 1,Mon,14:00,good,work,Title 1,Body A\n\
                2026-06-01,Jun 1,Mon,14:00,rad,work,Title 2,Body B\n";
    let diary = read_diary(data.as_bytes()).expect("read 2 at one min");
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let planned = plan(&diary, &req).expect("plan 2 at one min");
    assert_eq!(planned.files.len(), 1);
    assert_eq!(planned.files[0].segment, "140000_300");
    assert_eq!(planned.files[0].units, 2);

    // Length bump across Denver DST fold
    // Plan 1: row at 01:30 with Earlier
    let row1 = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                2026-11-01,Nov 1,Sun,01:30,good,read,Title 1,First\n";
    let diary1 = read_diary(row1.as_bytes()).expect("read row 1");
    let req1 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::from([("2026-11-01T01:30".to_owned(), FoldSide::Earlier)]),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let p1 = plan(&diary1, &req1).expect("plan 1");
    assert_eq!(p1.next_ledger.occurrences[0].segment_key, "013000_300");

    // Plan 2: replay row 1 (matches exact) and add different row at 01:30 with Later
    let row1_and_2 = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                      2026-11-01,Nov 1,Sun,01:30,good,read,Title 1,First\n\
                      2026-11-01,Nov 1,Sun,01:30,rad,party,Title 2,Second\n";
    let diary2 = read_diary(row1_and_2.as_bytes()).expect("read row 1 and 2");
    let req2 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::from([("2026-11-01T01:30".to_owned(), FoldSide::Later)]),
        choices: Vec::new(),
        ledger: &p1.next_ledger,
    };
    let p2 = plan(&diary2, &req2).expect("plan 2");
    assert_eq!(p2.next_ledger.occurrences.len(), 2);
    let occ_first = p2
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.title == "Title 1")
        .unwrap();
    let occ_second = p2
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.title == "Title 2")
        .unwrap();
    // Exact match stays on 013000_300
    assert_eq!(occ_first.segment_key, "013000_300");
    // New row gets bumped length 013000_301
    assert_eq!(occ_second.segment_key, "013000_301");
}

#[test]
fn test_case9_reordering_and_duplicate_ordinals() {
    let denver = zone("America/Denver").unwrap();

    let d1 = "full_date,date,weekday,time,mood,activities,note_title,note\n\
              2026-01-01,Jan 1,Thu,10:00,good,work,T1,Identical\n\
              2026-01-01,Jan 1,Thu,10:00,good,work,T1,Identical\n";
    let diary1 = read_diary(d1.as_bytes()).expect("read 2 identical");
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let p1 = plan(&diary1, &req).expect("plan 2 identical");
    assert_eq!(p1.next_ledger.occurrences.len(), 2);
    assert!(p1.next_ledger.occurrences[0].id.ends_with(":0"));
    assert!(p1.next_ledger.occurrences[1].id.ends_with(":1"));

    // Replay with swapped rows produces identical confirmation
    let d1_swapped = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                      2026-01-01,Jan 1,Thu,10:00,good,work,T1,Identical\n\
                      2026-01-01,Jan 1,Thu,10:00,good,work,T1,Identical\n";
    let diary1_swapped = read_diary(d1_swapped.as_bytes()).expect("read swapped");
    let p1_swapped = plan(&diary1_swapped, &req).expect("plan swapped");
    assert_eq!(p1.confirmation, p1_swapped.confirmation);

    // Adding a 3rd identical row assigns ordinal :2
    let d3 = "full_date,date,weekday,time,mood,activities,note_title,note\n\
              2026-01-01,Jan 1,Thu,10:00,good,work,T1,Identical\n\
              2026-01-01,Jan 1,Thu,10:00,good,work,T1,Identical\n\
              2026-01-01,Jan 1,Thu,10:00,good,work,T1,Identical\n";
    let diary3 = read_diary(d3.as_bytes()).expect("read 3 identical");
    let req3 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &p1.next_ledger,
    };
    let p3 = plan(&diary3, &req3).expect("plan 3 identical");
    assert_eq!(p3.new_entries, 1);
    assert_eq!(p3.next_ledger.occurrences.len(), 3);
    assert!(p3.next_ledger.occurrences[2].id.ends_with(":2"));
}

#[test]
fn test_case10_choices_exact_match_target_consumed_quiet_replay() {
    let denver = zone("America/Denver").unwrap();

    // Stored occurrence A
    let data_a = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                  2026-01-01,Jan 1,Thu,10:00,good,read,Title A,Body A\n";
    let diary_a = read_diary(data_a.as_bytes()).expect("read a");
    let req_a = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let plan_a = plan(&diary_a, &req_a).expect("plan a");
    let stored_a_id = plan_a.next_ledger.occurrences[0].id.clone();

    // Incoming A and B at same minute: A is exact match, B is new entry
    let data_ab = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                   2026-01-01,Jan 1,Thu,10:00,good,read,Title A,Body A\n\
                   2026-01-01,Jan 1,Thu,10:00,rad,code,Title B,Body B\n";
    let diary_ab = read_diary(data_ab.as_bytes()).expect("read ab");
    let req_ab = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &plan_a.next_ledger,
    };
    let plan_ab = plan(&diary_ab, &req_ab).expect("plan ab");
    assert_eq!(plan_ab.new_entries, 1);
    assert_eq!(plan_ab.next_ledger.occurrences.len(), 2);

    // Stored C at 10:00 is an unmatched candidate for incoming B if A was already paired
    // Second RecordEdit consuming C twice produces ChoiceError::TargetConsumed
    let conflict_data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                         2026-01-01,Jan 1,Thu,10:00,meh,sleep,Title 1,B1\n\
                         2026-01-01,Jan 1,Thu,10:00,bad,cry,Title 2,B2\n";
    let diary_conf = read_diary(conflict_data.as_bytes()).expect("read conflict");
    let req_double_consume = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: vec![
            Choice::RecordEdit {
                incoming: 1,
                target: stored_a_id.clone(),
            },
            Choice::RecordEdit {
                incoming: 2,
                target: stored_a_id.clone(),
            },
        ],
        ledger: &plan_a.next_ledger,
    };
    let plan_double = plan(&diary_conf, &req_double_consume).expect("plan double");
    assert!(plan_double.size.is_none());
    assert!(
        plan_double
            .blockers
            .iter()
            .any(|b| b.contains("already been consumed")),
        "Expected TargetConsumed blocker: {:?}",
        plan_double.blockers
    );

    // Quiet replay: replaying plan_ab against next_ledger adds 0 new entries
    let req_replay = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &plan_ab.next_ledger,
    };
    let plan_replay = plan(&diary_ab, &req_replay).expect("plan replay");
    assert_eq!(plan_replay.new_entries, 0);
    assert_eq!(plan_replay.changed_placements, 0);
    assert_eq!(plan_replay.next_ledger, plan_ab.next_ledger);
}

#[test]
fn test_case11_two_edit_candidates_change_confirmation() {
    let denver = zone("America/Denver").unwrap();

    // Ledger with 2 stored occurrences at same minute
    let init_data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                     2026-01-01,Jan 1,Thu,10:00,good,read,Title 1,Body 1\n\
                     2026-01-01,Jan 1,Thu,10:00,rad,run,Title 2,Body 2\n";
    let diary_init = read_diary(init_data.as_bytes()).expect("read init");
    let req_init = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let plan_init = plan(&diary_init, &req_init).expect("plan init");
    let c1 = plan_init.next_ledger.occurrences[0].id.clone();
    let c2 = plan_init.next_ledger.occurrences[1].id.clone();

    // Incoming row edit choosing c1 vs c2
    let edit_row = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                    2026-01-01,Jan 1,Thu,10:00,meh,swim,Title New,Body New\n";
    let diary_edit = read_diary(edit_row.as_bytes()).expect("read edit");

    let req_c1 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: vec![Choice::RecordEdit {
            incoming: 1,
            target: c1,
        }],
        ledger: &plan_init.next_ledger,
    };
    let plan_c1 = plan(&diary_edit, &req_c1).expect("plan c1");

    let req_c2 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: vec![Choice::RecordEdit {
            incoming: 1,
            target: c2,
        }],
        ledger: &plan_init.next_ledger,
    };
    let plan_c2 = plan(&diary_edit, &req_c2).expect("plan c2");

    assert_eq!(plan_c1.new_entries, plan_c2.new_entries);
    assert_ne!(plan_c1.confirmation, plan_c2.confirmation);
}

#[test]
fn test_case12_changed_minute_is_new_occurrence() {
    let denver = zone("America/Denver").unwrap();

    let d1 = "full_date,date,weekday,time,mood,activities,note_title,note\n\
              2026-01-01,Jan 1,Thu,10:00,good,read,Title,Body\n";
    let diary1 = read_diary(d1.as_bytes()).expect("read 1");
    let req1 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let p1 = plan(&diary1, &req1).expect("p1");

    // Same note text but at 10:05
    let d2 = "full_date,date,weekday,time,mood,activities,note_title,note\n\
              2026-01-01,Jan 1,Thu,10:05,good,read,Title,Body\n";
    let diary2 = read_diary(d2.as_bytes()).expect("read 2");
    let req2 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &p1.next_ledger,
    };
    let p2 = plan(&diary2, &req2).expect("p2");
    assert_eq!(p2.new_entries, 1);
    assert_eq!(p2.next_ledger.occurrences.len(), 2);
    let occ_1000 = p2
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.source_civil_minute == "10:00")
        .unwrap();
    let occ_1005 = p2
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.source_civil_minute == "10:05")
        .unwrap();
    assert_eq!(occ_1000.source_civil_minute, "10:00");
    assert_eq!(occ_1005.source_civil_minute, "10:05");
}

#[test]
fn test_case13_cross_date_replace() {
    let denver = zone("America/Denver").unwrap();
    let london = zone("Europe/London").unwrap();

    // First plan: source Denver, journal London, civil 2024-01-01 23:30 (Denver MST is UTC-7).
    // In London (GMT, UTC+0), 2024-01-01 23:30 MST is 2024-01-02 06:30 GMT.
    let data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                2024-01-01,Jan 1,Mon,23:30,good,sleep,Night,Sleep well\n";
    let diary = read_diary(data.as_bytes()).expect("read 23:30");
    let req1 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &london,
        journal_zone_name: "Europe/London",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let p1 = plan(&diary, &req1).expect("plan 1");
    let occ1 = &p1.next_ledger.occurrences[0];
    assert_eq!(occ1.journal_day, "20240102");
    assert_eq!(occ1.segment_key, "063000_300");

    // Second plan: source London, journal London. Default keeps stored window.
    let req2_default = PlanRequest {
        source_zone: &london,
        source_zone_name: "Europe/London",
        journal_zone: &london,
        journal_zone_name: "Europe/London",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &p1.next_ledger,
    };
    let review_before = review_page(&diary, &req2_default, 0);
    assert_eq!(review_before.rows[0].kind, super::ReviewKind::Matched);
    assert_eq!(review_before.rows[0].targets.len(), 1);
    assert_eq!(review_before.rows[0].targets[0].id, occ1.id);
    assert_eq!(
        review_before.rows[0].targets[0]
            .prior
            .as_ref()
            .unwrap()
            .body,
        "Sleep well"
    );

    let p2_def = plan(&diary, &req2_default).expect("plan 2 def");
    assert_eq!(p2_def.new_entries, 0);
    assert_eq!(p2_def.next_ledger.occurrences[0].journal_day, "20240102");

    // Second plan with Replace: moves to 20240101 233000_300
    let req2_replace = PlanRequest {
        source_zone: &london,
        source_zone_name: "Europe/London",
        journal_zone: &london,
        journal_zone_name: "Europe/London",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: vec![Choice::Replace {
            occurrence: review_before.rows[0].targets[0].id.clone(),
        }],
        ledger: &p1.next_ledger,
    };
    let p2_rep = plan(&diary, &req2_replace).expect("plan 2 replace");
    assert_eq!(p2_rep.new_entries, 0);
    let occ2 = &p2_rep.next_ledger.occurrences[0];
    assert_eq!(occ2.id, occ1.id);
    assert_eq!(occ2.journal_day, "20240101");
    assert_eq!(occ2.segment_key, "233000_300");

    let recs = &p2_rep.size.as_ref().unwrap().recordings;
    assert_eq!(recs.len(), 2);
    assert!(
        recs.iter()
            .any(|r| r.day == "20240101" && r.segment == "233000_300")
    );
    assert!(
        recs.iter()
            .any(|r| r.day == occ1.journal_day && r.segment == occ1.segment_key)
    );
    assert!(p2_rep.files.iter().any(|f| f.day == occ1.journal_day
        && f.segment == occ1.segment_key
        && f.contents.is_empty()));
}

#[test]
fn test_case14_sibling_recomposition_and_import_size() {
    let denver = zone("America/Denver").unwrap();

    let data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                2026-01-01,Jan 1,Thu,10:00,good,work,Note 1,Body 1\n\
                2026-01-01,Jan 1,Thu,10:00,rad,play,Note 2,Body 2\n";
    let diary = read_diary(data.as_bytes()).expect("read siblings");
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let p1 = plan(&diary, &req).expect("p1 siblings");
    assert_eq!(p1.files.len(), 1);
    assert!(p1.files[0].contents.contains("Body 1"));
    assert!(p1.files[0].contents.contains("Body 2"));

    // RecordEdit Note 1
    let edit_data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                     2026-01-01,Jan 1,Thu,10:00,good,work,Note 1,Updated Body 1\n\
                     2026-01-01,Jan 1,Thu,10:00,rad,play,Note 2,Body 2\n";
    let diary_edit = read_diary(edit_data.as_bytes()).expect("read edit siblings");
    let req_edit = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: vec![Choice::RecordEdit {
            incoming: 1,
            target: p1.next_ledger.occurrences[0].id.clone(),
        }],
        ledger: &p1.next_ledger,
    };
    let p2 = plan(&diary_edit, &req_edit).expect("p2 edited sibling");
    assert_eq!(p2.files.len(), 1);
    // Recomposed segment retains Note 2's body
    assert!(p2.files[0].contents.contains("Body 2"));
    assert!(p2.files[0].contents.contains("Updated Body 1"));

    // ImportSize
    let size = p2.size.as_ref().expect("size exists");
    assert_eq!(size.recordings.len(), 1);
    assert_eq!(size.skipped, 0);
    assert!(size.other_units.is_none());
    assert!(size.listed_moves.is_none());

    let json_render = size.render(true);
    assert!(json_render.contains("solstone.import.size.v1"));
}

#[test]
fn test_case15_paged_review_with_ragged_record() {
    let mut csv = String::from("full_date,date,weekday,time,mood,activities,note_title,note\n");
    // 20 valid rows
    for i in 1..=20 {
        csv.push_str(&format!(
            "2026-01-01,Jan 1,Thu,10:{i:02},good,work,Title {i},Body {i}\n"
        ));
    }
    // Record 21: ragged row
    csv.push_str("2026-01-01,bad,ragged,row\n");
    // Record 22: valid row with unique body
    csv.push_str("2026-01-01,Jan 1,Thu,11:00,rad,code,Final Title,UNIQUE-FINAL-BODY\n");

    let diary = read_diary(csv.as_bytes()).expect("read 22 records");
    assert_eq!(diary.rows.len(), 21);
    assert_eq!(diary.failures.len(), 1);

    let denver = zone("America/Denver").unwrap();
    let mut req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };

    // Review page 0 (rows 1..=10)
    let page0 = review_page(&diary, &req, 0);
    assert_eq!(page0.rows.len(), 10);
    assert_eq!(page0.page_count, 3);
    assert_eq!(page0.total_rows, 22);

    // Review page 1 (rows 11..=20)
    let page1 = review_page(&diary, &req, 1);
    assert_eq!(page1.rows.len(), 10);

    // Review page 2 (rows 21..=22)
    let page2 = review_page(&diary, &req, 2);
    assert_eq!(page2.rows.len(), 2);
    assert_eq!(page2.rows[0].record, 21);
    assert_eq!(page2.rows[0].kind, super::ReviewKind::Failure);
    assert_eq!(page2.rows[1].record, 22);
    assert_eq!(page2.rows[1].kind, super::ReviewKind::New);
    assert_eq!(
        page2.rows[1].sample.as_ref().unwrap().body,
        "UNIQUE-FINAL-BODY"
    );

    // Planning blocked without omitting record 21
    let blocked = plan(&diary, &req).expect("blocked");
    assert!(blocked.size.is_none());

    // After omitting record 21, planning plans all 21 valid rows including record 22
    req.omit.insert(21);
    let planned = plan(&diary, &req).expect("unblocked");
    assert!(planned.size.is_some());
    assert_eq!(planned.new_entries, 21);
    let last_occ = planned
        .next_ledger
        .occurrences
        .iter()
        .find(|occ| occ.body == "UNIQUE-FINAL-BODY");
    assert!(last_occ.is_some());
}

#[test]
fn test_field_limit_exceeded() {
    let large_field = "a".repeat(MAX_FIELD_BYTES + 10);
    let csv = format!(
        "full_date,date,weekday,time,mood,activities,note_title,note\n\
         2026-01-01,Jan 1,Thu,10:00,good,work,Title,{large_field}\n"
    );
    let err = read_diary(csv.as_bytes()).expect_err("field limit");
    assert_eq!(err, FileError::Limit(Limit::Field));
}

#[test]
fn test_source_values_survival_and_escaping() {
    let csv = "full_date,date,weekday,time,mood,activities,note_title,note\n\
               2026-01-01,Jan 1,Thu,10:00,cheerful,work | read,My Title,\"Hello, world. Unicode: café.\"\n\
               2026-01-01,Jan 1,Thu,10:05,good,read,Link Note,\"[link](http://x) & <tags>\"\n";
    let diary = read_diary(csv.as_bytes()).expect("read");
    let denver = zone("America/Denver").unwrap();
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let planned = plan(&diary, &req).expect("plan");
    let contents1 = &planned.files[0].contents;
    let contents2 = &planned.files[1].contents;

    // Mood and activities survived, named as Daylio's own labels.
    assert!(contents1.contains("mood in Daylio · cheerful"));
    assert!(contents1.contains("activities in Daylio · work | read"));
    assert!(contents1.contains("## My Title · 10:00"));
    assert!(contents1.contains("Hello, world. Unicode: café."));

    // Untrusted markdown link should NOT appear as raw [link](http://x)
    assert!(
        !contents2.contains("[link](http://x)"),
        "Raw link delimiters must be escaped: {contents2}"
    );
    // HTML tags escaped
    assert!(!contents2.contains("<tags>"));
}

#[test]
fn test_conflict_two_candidates_targets_and_choices() {
    let denver = zone("America/Denver").unwrap();

    let init_data = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                     2026-01-01,Jan 1,Thu,10:00,good,work,Title 1,Alpha Body\n\
                     2026-01-01,Jan 1,Thu,10:00,rad,play,Title 2,Beta Body\n";
    let diary_init = read_diary(init_data.as_bytes()).expect("read init");
    let req_init = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let plan_init = plan(&diary_init, &req_init).expect("plan init");
    let id_alpha = plan_init
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.body == "Alpha Body")
        .unwrap()
        .id
        .clone();
    let id_beta = plan_init
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.body == "Beta Body")
        .unwrap()
        .id
        .clone();

    // Incoming row at 10:00 (unmatched)
    let incoming = "full_date,date,weekday,time,mood,activities,note_title,note\n\
                    2026-01-01,Jan 1,Thu,10:00,meh,study,Title 3,Incoming Body\n";
    let diary_inc = read_diary(incoming.as_bytes()).expect("read inc");
    let req_unresolved = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &plan_init.next_ledger,
    };
    let rev_page = review_page(&diary_inc, &req_unresolved, 0);
    let rev_row = &rev_page.rows[0];
    assert_eq!(rev_row.kind, super::ReviewKind::Conflict);
    assert_eq!(rev_row.targets.len(), 2);

    let target_ids: Vec<String> = rev_row.targets.iter().map(|t| t.id.clone()).collect();
    assert!(target_ids.contains(&id_alpha));
    assert!(target_ids.contains(&id_beta));

    let t_alpha = rev_row.targets.iter().find(|t| t.id == id_alpha).unwrap();
    let t_beta = rev_row.targets.iter().find(|t| t.id == id_beta).unwrap();
    assert_eq!(t_alpha.prior.as_ref().unwrap().body, "Alpha Body");
    assert_ne!(t_alpha.prior.as_ref().unwrap().body, "Beta Body");
    assert_eq!(t_beta.prior.as_ref().unwrap().body, "Beta Body");
    assert_ne!(t_beta.prior.as_ref().unwrap().body, "Alpha Body");

    let keep_first = PlanRequest {
        choices: vec![Choice::KeepExisting {
            incoming: 1,
            target: id_alpha.clone(),
        }],
        ..req_unresolved
    };
    let kept = plan(&diary_inc, &keep_first).expect("plan keeping existing entry");
    assert!(kept.blockers.is_empty());
    assert_eq!(kept.unchanged_entries, 1);
    assert_eq!(kept.changed_placements, 0);
    assert!(kept.files.is_empty());
    assert_eq!(kept.next_ledger, plan_init.next_ledger);

    // After that choice, review_page still returns the conflict's candidate targets
    let rev_kept = review_page(&diary_inc, &keep_first, 0);
    assert_eq!(rev_kept.rows[0].kind, super::ReviewKind::Conflict);
    assert_eq!(rev_kept.rows[0].targets.len(), 2);

    // Passing one of those ids to RecordEdit proceeds
    let req_edit = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: vec![Choice::RecordEdit {
            incoming: 1,
            target: id_alpha,
        }],
        ledger: &plan_init.next_ledger,
    };
    let plan_edit = plan(&diary_inc, &req_edit).expect("plan edit");
    assert!(plan_edit.size.is_some());

    // An id that is not in targets does not proceed
    let req_bad = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: vec![Choice::RecordEdit {
            incoming: 1,
            target: "bogus_id_not_in_targets".to_owned(),
        }],
        ledger: &plan_init.next_ledger,
    };
    let plan_bad = plan(&diary_inc, &req_bad).expect("plan bad");
    assert!(plan_bad.size.is_none());
}

#[test]
fn test_two_titled_entries_in_one_window_show_original_clocks() {
    let denver = zone("America/Denver").unwrap();
    // 14:00 and 14:02 share the 140000_300 window. Titles would hide the time.
    let csv = "full_date,date,weekday,time,mood,activities,note_title,note\n\
               2026-06-01,Jun 1,Mon,2:00 PM,good,work,Alpha,First\n\
               2026-06-01,Jun 1,Mon,2:02 PM,rad,read,Beta,Second\n";
    let diary = read_diary(csv.as_bytes()).expect("read two titled");
    let req = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let planned = plan(&diary, &req).expect("plan two titled");
    assert_eq!(planned.files.len(), 1);
    assert_eq!(planned.files[0].segment, "140000_300");
    assert_eq!(planned.files[0].units, 2);
    let text = &planned.files[0].contents;
    assert!(text.contains("## Alpha · 2:00 PM"));
    assert!(text.contains("## Beta · 2:02 PM"));
    assert!(text.contains("mood in Daylio · good"));
    assert!(text.contains("activities in Daylio · read"));

    let alpha = planned
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.title == "Alpha")
        .unwrap();
    let beta = planned
        .next_ledger
        .occurrences
        .iter()
        .find(|o| o.title == "Beta")
        .unwrap();
    assert_eq!(alpha.display_clock, "2:00 PM");
    assert_eq!(alpha.source_civil_date, "2026-06-01");
    assert_eq!(alpha.source_civil_minute, "14:00");
    assert_eq!(beta.display_clock, "2:02 PM");
    assert_eq!(beta.source_civil_date, "2026-06-01");
    assert_eq!(beta.source_civil_minute, "14:02");
}

#[test]
fn test_source_regression_only_changed_windows_and_reversed_ledger() {
    let denver = zone("America/Denver").unwrap();
    let csv_3 = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-10-01,Oct 1,Thu,09:00,good,work,Morning,Desk work
2026-10-02,Oct 2,Fri,12:00,great,lunch,Noon,Cafe
2026-10-03,Oct 3,Sat,15:00,rad,hike,Trail,Mountain walk
";
    let diary_3 = read_diary(csv_3.as_bytes()).expect("read 3 rows");
    let req_1 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &Ledger::default(),
    };
    let plan_1 = plan(&diary_3, &req_1).expect("plan 1");
    assert_eq!(plan_1.new_entries, 3);
    assert_eq!(plan_1.changed_placements, 3);
    assert_eq!(plan_1.files.len(), 3);

    // Reverse next_ledger.occurrences and plan the same three rows again
    let mut reversed_ledger = plan_1.next_ledger.clone();
    reversed_ledger.occurrences.reverse();

    let req_2 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &reversed_ledger,
    };
    let plan_2 = plan(&diary_3, &req_2).expect("plan 2");
    assert!(plan_2.files.is_empty());
    assert_eq!(plan_2.changed_placements, 0);

    // Plan those three rows in reverse order plus the fourth row (2026-10-06 porch)
    let csv_4_rev = "\
full_date,date,weekday,time,mood,activities,note_title,note
2026-10-03,Oct 3,Sat,15:00,rad,hike,Trail,Mountain walk
2026-10-02,Oct 2,Fri,12:00,great,lunch,Noon,Cafe
2026-10-01,Oct 1,Thu,09:00,good,work,Morning,Desk work
2026-10-06,Oct 6,Tue,18:00,peaceful,read,Porch,Sitting on porch
";
    let diary_4 = read_diary(csv_4_rev.as_bytes()).expect("read 4 rows");
    let req_3 = PlanRequest {
        source_zone: &denver,
        source_zone_name: "America/Denver",
        journal_zone: &denver,
        journal_zone_name: "America/Denver",
        date_range: None,
        records: None,
        omit: BTreeSet::new(),
        fold_choices: BTreeMap::new(),
        choices: Vec::new(),
        ledger: &reversed_ledger,
    };
    let plan_3 = plan(&diary_4, &req_3).expect("plan 3");
    assert_eq!(plan_3.new_entries, 1);
    assert_eq!(plan_3.changed_placements, 1);
    assert_eq!(plan_3.files.len(), 1);
    assert_eq!(plan_3.files[0].day, "20261006");

    let recs = &plan_3.size.as_ref().unwrap().recordings;
    assert_eq!(recs.len(), 1);
    let rec = recs.iter().next().unwrap();
    assert_eq!(rec.day, "20261006");
}

#[test]
fn a_shared_recordings_notes_have_to_match_their_records() {
    let utc = zone("UTC").unwrap();
    let csv = "full_date,date,weekday,time,mood,activities,note_title,note\n\
               2026-01-01,Jan 1,Thu,10:00,good,work,Garden,Picked herbs\n\
               2026-01-01,Jan 1,Thu,10:00,rad,play,Kitchen,Made soup\n";
    let planned = plan(
        &read_diary(csv.as_bytes()).unwrap(),
        &PlanRequest {
            source_zone: &utc,
            source_zone_name: "UTC",
            journal_zone: &utc,
            journal_zone_name: "UTC",
            date_range: None,
            records: None,
            omit: BTreeSet::new(),
            fold_choices: BTreeMap::new(),
            choices: Vec::new(),
            ledger: &Ledger::default(),
        },
    )
    .unwrap();
    let mut records: Vec<StoredOccurrence> = planned
        .next_ledger
        .occurrences
        .into_iter()
        .map(|occurrence| StoredOccurrence {
            day: occurrence.journal_day.clone(),
            segment: occurrence.segment_key.clone(),
            import_id: occurrence.title.clone(),
            occurrence,
        })
        .collect();
    let written = planned.files[0].contents.trim_end();
    let second = written.rfind("\n\n## ").unwrap();
    let notes = [&written[..second], &written[second + 2..]];
    let owners: Vec<_> = notes
        .iter()
        .map(|note| {
            Some(if note.contains("Garden") {
                "Garden"
            } else {
                "Kitchen"
            })
        })
        .collect();

    assert_eq!(note_imports(&notes, &records), owners);
    records.reverse();
    assert_eq!(note_imports(&notes, &records), owners);

    // Order alone, or a missing note or record, doesn't say whose a note is.
    let changed = notes[0].replace("Picked", "Dried").replace("Made", "Ate");
    assert_eq!(note_imports(&[&changed, notes[1]], &records), [None, None]);
    assert_eq!(note_imports(&notes[..1], &records), [None]);
    assert_eq!(note_imports(&notes, &records[..1]), [None, None]);
    assert_eq!(note_imports(&notes, &[]), [None, None]);
    // Nor does an edited note's heading alone.
    for record in &mut records {
        record.occurrence.edit_lineage = vec!["earlier".to_owned()];
    }
    assert_eq!(note_imports(&notes, &records), owners);
    assert_eq!(note_imports(&[&changed, notes[1]], &records), [None, None]);

    for record in &mut records {
        record.import_id = "one".to_owned();
    }
    assert_eq!(
        note_imports(&[&changed, notes[1]], &records),
        [Some("one"), Some("one")]
    );
}

/// An entry at 09:15 called "Walk" that says `body`.
fn walk(fingerprint: &str, body: &str) -> super::Occurrence {
    super::Occurrence {
        id: format!("{fingerprint}:0"),
        fingerprint: fingerprint.to_owned(),
        ordinal: 0,
        source_civil_date: "2026-04-07".to_owned(),
        source_civil_minute: "09:15".to_owned(),
        display_date: "April 7".to_owned(),
        display_weekday: "Tuesday".to_owned(),
        display_clock: "09:15".to_owned(),
        source_zone_name: "UTC".to_owned(),
        fold_side: None,
        journal_zone_name: "UTC".to_owned(),
        journal_day: "20260407".to_owned(),
        segment_key: "091500_300".to_owned(),
        window_start_epoch: 0,
        mood: "good".to_owned(),
        activities: String::new(),
        title: "Walk".to_owned(),
        body: body.to_owned(),
        extras: Vec::new(),
        edit_lineage: Vec::new(),
    }
}

fn note_of(entries: &[super::Occurrence]) -> String {
    super::render_placed(entries).remove(0).contents
}

/// `note` with what it's missing after it, which a second try finds there.
fn completed(note: &str, replaced: Option<&str>, entries: &[super::Occurrence]) -> String {
    let missing = super::plan::missing_from(note, replaced, entries);
    if missing.is_empty() {
        return note.to_owned();
    }
    let whole = format!("{}\n\n{missing}\n", note.trim_end());
    assert_eq!(super::plan::missing_from(&whole, replaced, entries), "");
    whole
}

#[test]
fn an_edited_entry_is_found_in_a_note_that_still_says_what_changed() {
    let mut edited = walk("a", "Sunny now");
    let whole = note_of(std::slice::from_ref(&edited));
    let words = whole.find("\n\n").unwrap();
    let note = format!("{}\n\nIt was raining{}", &whole[..words], &whole[words..]);
    edited.edit_lineage.push("earlier".to_owned());

    // One that can't be read is in the note too, and stays.
    let both = format!("{}\n\n{}", note.trim_end(), note_of(&[walk("b", "Lost")]));
    let edited = [edited];
    assert_eq!(completed(&both, None, &edited), both);
    // In the note that was replaced, only the other one's words are missing.
    let lost = note_of(&[walk("b", "Lost")]);
    let kept = completed(&note, Some(&both), &edited);
    assert_eq!(kept, format!("{}\n\n{lost}", note.trim_end()));
}

#[test]
fn an_entry_that_begins_like_another_is_not_taken_for_it() {
    for [first, second] in [["a", "b"], ["b", "a"]] {
        let short = walk(first, "Good day");
        let long = walk(second, "Good day\nand more");
        let [note, replaced] = [&short, &long].map(|entry| note_of(std::slice::from_ref(entry)));
        let both = format!("{}\n\n{replaced}", note.trim_end());
        // Whether or not the longer one can still be read.
        for entries in [vec![short.clone()], vec![short.clone(), long.clone()]] {
            assert_eq!(completed(&note, Some(&replaced), &entries), both);
            assert_eq!(completed(&both, None, &entries), both);
        }
    }
}

#[test]
fn an_entry_with_a_heading_of_its_own_is_found_whole() {
    let entry = walk("a", "Before\n\n## Lunch\n\nAfter");
    let note = note_of(std::slice::from_ref(&entry));
    let entries = [entry, walk("b", "Other")];
    let whole = format!("{}\n\n{}", note.trim_end(), note_of(&entries[1..]));
    assert_eq!(completed(&note, None, &entries), whole);
    assert_eq!(completed(&whole, Some(&note), &entries), whole);
    // Its words are all kept when it's the one that can't be read.
    let other = note_of(&entries[1..]);
    let kept = completed(&other, Some(&note), &entries[1..]);
    assert_eq!(kept, format!("{}\n\n{note}", other.trim_end()));
}
