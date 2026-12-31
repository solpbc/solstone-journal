// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which run wrote an account Home shows, and what that run read.
//!
//! Both answers come only from what the writer stored: a pulse record's own
//! `use_id`, and the receipts the briefing's daily unit kept when it committed.
//! A run is never matched to words by its time or its place in a list, so an
//! account written before its run was stored has no run here.

use std::path::Path;

use serde_json::{Value, json};
use solstone_core_journal_io::{
    DailyUnitIdentity, DailyUnitRecord, accepted_daily_artifacts_valid, observe_daily_unit_record,
};

use crate::context::HomeContext;
use crate::model::PulseWindow;
use crate::readers::{morning_briefing_path, read_jsonl_objects};

const PULSE: &str = "pulse";
const BRIEFING: &str = "morning_briefing";

/// The run a pulse record names, while its log is still here to open.
pub(crate) fn pulse_run(journal: &Path, record: &serde_json::Map<String, Value>) -> Option<String> {
    openable(journal, PULSE, record.get("use_id")?.as_str()?)
}

/// The run that wrote the briefing Home shows on `day`, as the file stands now.
pub(crate) fn briefing_run(context: &HomeContext, day: &str) -> Option<String> {
    let journal = context.journal_root();
    let path = morning_briefing_path(context, day)?;
    let analysis = path.parent()?.parent()?.file_name()?.to_str()?;
    let identity = DailyUnitIdentity::new(analysis, BRIEFING, None);
    let record = observe_daily_unit_record(journal, &identity).ok()??;
    let run = artifact_run(journal, &record, path.strip_prefix(journal).ok()?)?;
    openable(journal, BRIEFING, run)
}

/// The run whose committed write is `artifact` as it is on disk. An edit since,
/// or a write that more than one run took part in, leaves nobody to name.
fn artifact_run<'a>(
    journal: &Path,
    record: &'a DailyUnitRecord,
    artifact: &Path,
) -> Option<&'a str> {
    let receipts = &record.accepted.as_ref()?.receipts;
    let kind = |receipt: &Value, kind: &str| receipt["kind"] == kind;
    receipts.iter().find(|receipt| {
        kind(receipt, "required_artifact")
            && receipt["path"]
                .as_str()
                .is_some_and(|path| Path::new(path) == artifact)
    })?;
    let mut runs = receipts
        .iter()
        .filter(|receipt| kind(receipt, "owner_action"))
        .map(|receipt| receipt["token"].as_str());
    let run = runs.next()??;
    (runs.all(|other| other == Some(run))
        && accepted_daily_artifacts_valid(journal, record).ok()?)
    .then_some(run)
}

/// `run` when its finished log can be opened. A recovery that completes another
/// run's write signs with a token that has no log, so it is never named.
fn openable(journal: &Path, talent: &str, run: &str) -> Option<String> {
    let plain = !run.is_empty() && run.bytes().all(|byte| byte.is_ascii_alphanumeric());
    (plain
        && journal
            .join("talents")
            .join(talent)
            .join(format!("{run}.jsonl"))
            .is_file())
    .then(|| run.to_owned())
}

/// What `run` read, as counts, for the runs whose writer stored it.
pub fn run_read(journal: &Path, talent: &str, day: &str, run: &str) -> Option<Value> {
    solstone_core_time::parse_day(day)?;
    match talent {
        PULSE => pulse_read(journal, day, run),
        BRIEFING => briefing_read(journal, day, run),
        _ => None,
    }
}

fn pulse_read(journal: &Path, day: &str, run: &str) -> Option<Value> {
    let path = journal
        .join("chronicle")
        .join(day)
        .join("talents/pulse.jsonl");
    let record = read_jsonl_objects(&path)
        .into_iter()
        .rfind(|record| record.get("use_id").and_then(Value::as_str) == Some(run))?;
    let window: PulseWindow = serde_json::from_value(record.get("window")?.clone()).ok()?;
    let activities = window.day_activities.unwrap_or(window.activities);
    Some(json!({
        "activities": activities,
        "entries": window.segments,
        "since_ms": window.since_ms.filter(|since| *since > 0),
        "incomplete": !window.gaps.is_empty(),
    }))
}

/// The packet a daily summary was made from is kept with its unit.
fn briefing_read(journal: &Path, day: &str, run: &str) -> Option<Value> {
    let identity = DailyUnitIdentity::new(day, BRIEFING, None);
    let record = observe_daily_unit_record(journal, &identity).ok()??;
    if !record.status.is_terminal_success() || record.use_id.as_deref() != Some(run) {
        return None;
    }
    let state = record
        .frozen_packet
        .as_ref()?
        .pointer("/state/MorningBriefing")?;
    let gaps = state["gap_reasons"].as_array()?;
    if let (Some(read_activities), Some(read_stories)) = (
        state.get("read_activities").and_then(Value::as_u64),
        state.get("read_stories").and_then(Value::as_u64),
    ) {
        return Some(json!({
            "activities": read_activities,
            "stories": read_stories,
            "incomplete": !gaps.is_empty(),
        }));
    }
    // Legacy fallback for pre-upgrade frozen packets where cuts were always
    // from the tail and explicit read counts were not stored.
    let activities = state["activities"].as_array()?;
    let omitted = |kind: &str| {
        gaps.iter()
            .filter(|gap| gap["kind"] == kind)
            .filter_map(|gap| gap["count"].as_u64())
            .sum::<u64>()
    };
    let read = (activities.len() as u64).checked_sub(omitted("activities"))?;
    let stories = activities
        .iter()
        .take(usize::try_from(read).ok()?)
        .filter(|activity| activity["story_body"].is_string())
        .count() as u64;
    Some(json!({
        "activities": read,
        "stories": stories.checked_sub(omitted("stories"))?,
        "incomplete": !gaps.is_empty(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};
    use solstone_core_journal_io::{AcceptedDailyResult, DailyUnitStatus, save_daily_unit_record};
    use std::fs;
    use tempfile::TempDir;

    const RUN: &str = "1780405200000";
    const FILE: &str = "chronicle/20260601/talents/morning_briefing.json";

    fn write(root: &Path, relative: &str, content: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn home(root: &Path) -> HomeContext {
        HomeContext::with_zone(
            root,
            jiff::Timestamp::from_millisecond(1_780_405_200_000).unwrap(),
            jiff::tz::TimeZone::UTC,
        )
    }

    fn committed(root: &Path, tokens: &[&str]) {
        let bytes = fs::read(root.join(FILE)).unwrap();
        let mut receipts = tokens
            .iter()
            .enumerate()
            .map(|(index, token)| {
                json!({"kind":"owner_action","action_id":format!("{index}:a"),"token":token,"state":"committed"})
            })
            .collect::<Vec<_>>();
        receipts.push(json!({
            "kind":"required_artifact",
            "path":FILE,
            "sha256":format!("{:x}", Sha256::digest(&bytes)),
        }));
        let identity = DailyUnitIdentity::new("20260601", BRIEFING, None);
        let mut record = DailyUnitRecord::new(identity, "E", "C");
        record.status = DailyUnitStatus::Committed;
        record.use_id = Some(tokens[0].to_owned());
        record.frozen_packet = Some(json!({"state":{"MorningBriefing":{
            "activities":[{"story_body":"a"},{"story_body":"b"},{"story_body":null},{"story_body":"c"}],
            "gap_reasons":[{"kind":"activities","count":1},{"kind":"stories","count":1}],
        }}}));
        record.accepted = Some(AcceptedDailyResult {
            evidence_revision: "E".into(),
            contract_digest: "C".into(),
            status: DailyUnitStatus::Committed,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(json!({"response":"{}","output":"{}"})),
            receipts,
            committed_at_ms: 1,
        });
        save_daily_unit_record(root, &record).unwrap();
    }

    #[test]
    fn a_pulse_names_only_the_run_stored_with_it() {
        let root = TempDir::new().unwrap();
        write(root.path(), &format!("talents/pulse/{RUN}.jsonl"), "{}\n");
        let run = |record: Value| pulse_run(root.path(), record.as_object().unwrap());
        assert_eq!(run(json!({"use_id":RUN})).as_deref(), Some(RUN));
        assert_eq!(run(json!({"ts":1_780_405_200_000_i64})), None);
        assert_eq!(
            run(json!({"use_id":"1780405200001"})),
            None,
            "its log is gone"
        );
        assert_eq!(run(json!({"use_id":"../pulse/1780405200000"})), None);
    }

    #[test]
    fn a_pulse_run_read_what_its_own_record_says() {
        let root = TempDir::new().unwrap();
        let row = |run: Option<&str>, activities: u64| {
            let mut row = json!({"ts":1,"full_details":"details","window":{
                "segments":2,"activities":1,"input_segments":2,"input_activities":1,
                "day_activities":activities,"since_ms":5,"gaps":[]}});
            if let Some(run) = run {
                row["use_id"] = run.into();
            }
            row.to_string()
        };
        write(
            root.path(),
            "chronicle/20260602/talents/pulse.jsonl",
            &format!(
                "{}\n{}\n{}\n",
                row(Some(RUN), 4),
                row(Some("7"), 9),
                row(None, 11)
            ),
        );
        assert_eq!(
            run_read(root.path(), PULSE, "20260602", RUN).unwrap(),
            json!({"activities":4,"entries":2,"since_ms":5,"incomplete":false})
        );
        assert_eq!(run_read(root.path(), PULSE, "20260602", "8"), None);
        assert_eq!(run_read(root.path(), "sense", "20260602", RUN), None);
    }

    #[test]
    fn a_briefing_names_the_run_whose_receipt_matches_the_file() {
        let root = TempDir::new().unwrap();
        let context = home(root.path());
        write(root.path(), FILE, "{\"written\":true}");
        for run in [RUN, "1780405200001"] {
            write(
                root.path(),
                &format!("talents/{BRIEFING}/{run}.jsonl"),
                "{}\n",
            );
        }
        assert_eq!(briefing_run(&context, "20260602"), None, "nothing stored");

        committed(root.path(), &[RUN]);
        assert_eq!(briefing_run(&context, "20260602").as_deref(), Some(RUN));
        assert_eq!(
            run_read(root.path(), BRIEFING, "20260601", RUN).unwrap(),
            json!({"activities":3,"stories":1,"incomplete":true})
        );
        assert_eq!(
            run_read(root.path(), BRIEFING, "20260601", "1780405200001"),
            None
        );

        committed(root.path(), &[RUN, "1780405200001"]);
        assert_eq!(
            briefing_run(&context, "20260602"),
            None,
            "two runs took part"
        );
        committed(root.path(), &["recovery-abc"]);
        assert_eq!(
            briefing_run(&context, "20260602"),
            None,
            "a recovery is not a run"
        );

        committed(root.path(), &[RUN]);
        write(root.path(), FILE, "{\"written\":\"since\"}");
        assert_eq!(briefing_run(&context, "20260602"), None, "changed since");
    }

    #[test]
    fn briefing_read_prefers_explicit_non_tail_counts_when_present() {
        let root = TempDir::new().unwrap();
        write(root.path(), FILE, "{\"written\":true}");
        committed(root.path(), &[RUN]);
        let identity = DailyUnitIdentity::new("20260601", BRIEFING, None);
        let mut record = observe_daily_unit_record(root.path(), &identity)
            .unwrap()
            .unwrap();
        // Non-tail cut: item 0 (no story) was dropped while item 2 (with story)
        // stayed. The legacy tail-only fallback would inspect only take(2)
        // ([null, null]) and report stories=0 instead of 1.
        record.frozen_packet = Some(json!({"state":{"MorningBriefing":{
            "activities":[{"story_body":null},{"story_body":null},{"story_body":"c"}],
            "gap_reasons":[{"kind":"activities","count":1}],
            "read_activities":2,
            "read_stories":1,
        }}}));
        save_daily_unit_record(root.path(), &record).unwrap();
        assert_eq!(
            run_read(root.path(), BRIEFING, "20260601", RUN).unwrap(),
            json!({"activities":2,"stories":1,"incomplete":true})
        );

        // Non-tail cut with 2 omitted activities and a dropped story while the
        // first 2 items have no story: legacy tail-only fallback inspects
        // take(2) ([null, null]), underflows `0usize.checked_sub(1)`, and
        // returns None.
        record.frozen_packet = Some(json!({"state":{"MorningBriefing":{
            "activities":[{"story_body":null},{"story_body":null},{"story_body":"c"},{"story_body":"d"}],
            "gap_reasons":[{"kind":"activities","count":2},{"kind":"stories","count":1}],
            "read_activities":2,
            "read_stories":1,
        }}}));
        save_daily_unit_record(root.path(), &record).unwrap();
        assert_eq!(
            run_read(root.path(), BRIEFING, "20260601", RUN).unwrap(),
            json!({"activities":2,"stories":1,"incomplete":true})
        );
    }
}
