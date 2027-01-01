// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What becomes of a run whose answer tells the owner's day as somebody else's.

use super::*;
use crate::contract::CommitDisposition;
use std::sync::Mutex;

const DAY: &str = "20261105";
const EARLIER: &str = r#"{"full_details":"Most recently, you watered the seedlings.","model":"configured-model","ts":1}"#;
const SLIP: &str = "Most recently, Robin reviewed the seed order and he approved it.";
const GOOD: &str = "Most recently, you reviewed the seed order and approved it.";

struct Run {
    outcome: RuntimeOutcome,
    /// The text of every request the model got.
    asked: Vec<String>,
    /// The day's stored accounts, one line each.
    rows: Vec<String>,
    shown: Option<String>,
    events: Vec<Value>,
}

/// One run over a day with one segment. `None` is a call the model never answers.
fn run(earlier: Option<&str>, answers: &[Option<&str>]) -> Run {
    let root = tempfile::tempdir().unwrap();
    let journal = root.path().to_owned();
    let write = |path: &str, text: &str| {
        let path = journal.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(
        "config/journal.json",
        r#"{"identity":{"name":"Robin Vale","preferred":"Robin"},"providers":{"active":{"provider":"test","model":"configured-model"}}}"#,
    );
    let segment = format!("chronicle/{DAY}/device_audio/120000_300/talents");
    write(
        &format!("{segment}/activity.md"),
        "Reviewed the seed order.",
    );
    let file = format!("chronicle/{DAY}/talents/pulse.jsonl");
    if let Some(earlier) = earlier {
        write(&file, &format!("{earlier}\n"));
    }
    let asked = Mutex::new(Vec::new());
    let executor = |request: &solstone_core_generate::GenerateRequest| {
        let mut asked = asked.lock().unwrap();
        let answer = answers[asked.len()];
        asked.push(format!("{:?}", request.contents));
        let Some(details) = answer else {
            return Err(solstone_core_generate::ClientError::Resolve(
                "fixture transport failure".into(),
            ));
        };
        let text = json!({"title":"Seed order","one_sentence":"A seed order.","full_details":details,"needs_you":[]});
        let mut response = crate::test_support::generated_response_value(
            &text.to_string(),
            json!({"valid":true,"errors":[]}),
        );
        response["usage"] = json!({"input_tokens":100,"output_tokens":10,"total_tokens":110});
        Ok(solstone_core_generate::decode_one_shot_response(&response.to_string()).unwrap())
    };
    let packaged = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../payload/solstone");
    let paths = crate::prepare::RuntimePaths {
        talent_root: packaged.join("talent"),
        apps_root: packaged.join("apps"),
        templates_dir: packaged.join("templates"),
    };
    let request = json!({"name":"pulse","use_id":"1794000000001","prompt":"","day":DAY,"cadence_window":{"since_ms":7,"segments":[{"day":DAY,"segment":"120000_300","stream":"device_audio","ts":1}],"activities":[]}});
    let mut events = Vec::new();
    let outcome = crate::execute_request(
        request.as_object().unwrap().clone(),
        &paths,
        &ExecutionContext {
            journal: journal.clone(),
        },
        &executor,
        &mut events,
        &solstone_core_generate::Cancellation::never(),
    );
    let home = HomeContext::new(&journal, Timestamp::now());
    Run {
        outcome,
        asked: asked.into_inner().unwrap(),
        rows: fs::read_to_string(journal.join(file))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect(),
        shown: solstone_core_home::readers::load_pulse_narrative(&home, DAY).content,
        events: String::from_utf8(events)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect(),
    }
}

impl Run {
    fn finished(&self) -> (&str, CommitDisposition, &Value) {
        match &self.outcome {
            RuntimeOutcome::Finished {
                output,
                disposition,
                usage,
                degraded: None,
                ..
            } => (output, *disposition, usage.as_deref().unwrap()),
            outcome => panic!("{outcome:?}"),
        }
    }

    fn logged(&self, event: &str) -> Vec<&Value> {
        self.events.iter().filter(|e| e["event"] == event).collect()
    }
}

#[test]
fn a_refused_answer_is_asked_for_once_more_and_only_the_good_one_is_stored() {
    let run = run(Some(EARLIER), &[Some(SLIP), Some(GOOD)]);
    assert_eq!(run.rows.len(), 2);
    assert_eq!(run.rows[0], EARLIER);
    let stored: Value = serde_json::from_str(&run.rows[1]).unwrap();
    assert_eq!(stored["full_details"], GOOD);
    assert_eq!(stored["use_id"], "1794000000001");
    assert_eq!(run.shown.as_deref(), Some(GOOD));
    let (output, disposition, usage) = run.finished();
    assert_eq!(disposition, CommitDisposition::Written);
    assert_eq!(
        serde_json::from_str::<Value>(output).unwrap()["full_details"],
        GOOD
    );
    // The second request is the first one and why its answer was refused.
    let correction = format!("{:?}", correction("Robin"));
    let correction = correction.trim_matches('"');
    assert!(!run.asked[0].contains(correction));
    assert!(run.asked[1].contains(correction));
    // Both calls are on the record, in tokens and in the run's log.
    assert_eq!(usage["attempts"], 2);
    assert_eq!(usage["total_tokens"], 220);
    assert_eq!(run.logged("generate_input").len(), 2);
    assert_eq!(run.logged("generate_attempt").len(), 2);
    let refusals = run.logged("account_refused");
    assert_eq!(refusals.len(), 1);
    assert_eq!(refusals[0]["said"], "Robin");
    assert!(refusals[0]["answer"].as_str().unwrap().contains(SLIP));
}

#[test]
fn two_refusals_or_a_lost_second_call_keep_the_days_last_account() {
    for (second, refusals) in [(Some(SLIP), 2), (None, 1)] {
        let run = run(Some(EARLIER), &[Some(SLIP), second]);
        assert_eq!(run.asked.len(), 2, "asked once more, not twice");
        assert_eq!(run.rows, [EARLIER]);
        assert_eq!(
            run.shown.as_deref(),
            Some("Most recently, you watered the seedlings.")
        );
        let (output, disposition, usage) = run.finished();
        assert_eq!(output, "");
        assert_eq!(disposition, CommitDisposition::CommittedNoOutput);
        assert_eq!(usage["attempts"], 2);
        assert_eq!(usage["usage_complete"], second.is_some());
        assert_eq!(run.logged("account_refused").len(), refusals);
        assert!(run.logged("error").is_empty());
    }
}

/// The page then says the day's summary isn't written yet, which is so.
#[test]
fn two_refusals_on_the_days_first_run_store_nothing() {
    let run = run(None, &[Some(SLIP), Some(SLIP)]);
    assert!(run.rows.is_empty(), "{:?}", run.rows);
    assert_eq!(run.shown, None);
    assert_eq!(run.finished().1, CommitDisposition::CommittedNoOutput);
}

#[test]
fn an_account_told_to_the_owner_is_asked_for_once() {
    let run = run(Some(EARLIER), &[Some(GOOD)]);
    assert_eq!(run.asked.len(), 1);
    assert_eq!(run.shown.as_deref(), Some(GOOD));
    assert!(run.logged("account_refused").is_empty());
}

/// Whoever the evidence names beside the owner reaches the check.
#[test]
fn the_people_in_the_evidence_are_known() {
    let unit = Unit {
        activity: None,
        segments: Vec::new(),
        ended: 0,
        seconds: 0,
        value: json!({"supporting_evidence":{
            "entities":[
                {"name":"Robyn Hale","type":"Person"},
                {"name":"Robin Nurseries","type":"Company"},
            ],
            "quotes":[{"text":"The order is late.","speaker":"Dana"},{"text":"Yes.","speaker":null}],
        }}),
    };
    assert_eq!(people_in(&[unit]), ["Robyn Hale", "Dana"]);
}
