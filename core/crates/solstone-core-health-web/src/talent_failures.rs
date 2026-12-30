// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

/// Today's talent failures, "today" being the journal's owner-zone day.
pub fn today(root: &std::path::Path) -> (Vec<Value>, bool) {
    today_at(root, Timestamp::now())
}

fn today_at(root: &std::path::Path, now: Timestamp) -> (Vec<Value>, bool) {
    let zone = solstone_core_journal_config::owner_zone(root);
    let wanted = solstone_core_time::day_key(now.to_zoned_datetime(zone.clone()).date());
    let directory = root.join("talents");
    let entries = match std::fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (Vec::new(), true);
        }
        Err(_) => return (Vec::new(), false),
    };
    let since = day_start(now, &zone);
    let mut all = Vec::new();
    let mut ok = true;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|x| x.to_str()) != Some("jsonl")
            || path
                .file_stem()
                .and_then(|x| x.to_str())
                .is_none_or(|x| x.len() != 8)
            || solstone_core_system_health::last_written_before(&path, since)
        {
            continue;
        }
        match std::fs::read_to_string(&path) {
            Ok(lines) => {
                for line in lines.lines() {
                    if !before(line, since.as_millisecond())
                        && let Some(value) = execution_row(line, &wanted, &zone)
                    {
                        all.push(value);
                    }
                }
            }
            Err(_) => ok = false,
        }
    }
    (failures(all), ok)
}

/// The start of `now`'s day in the owner's zone. A day log last written
/// before it holds no execution from today, so it is not read.
fn day_start(now: Timestamp, zone: &TimeZone) -> Timestamp {
    now.to_zoned_datetime(zone.clone())
        .start_of_day()
        .map_or(now, |start| start.timestamp())
}

// Most rows are historical. Validate the entire JSON value without building a
// tree for each one. IgnoredAny would silently accept e.g. out-of-range numbers
// in other fields. Fall back to Value for escaped keys and unusual timestamps.
struct ExecutionTimestamp(Option<i64>);

impl<'de> Deserialize<'de> for ExecutionTimestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ExecutionTimestamp(None))
    }
}

impl<'de> Visitor<'de> for ExecutionTimestamp {
    type Value = Self;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a talent log value")
    }

    fn visit_map<M: MapAccess<'de>>(mut self, mut map: M) -> Result<Self, M::Error> {
        while let Some(key) = map.next_key::<&str>()? {
            if key == "ts" {
                // Value keeps the last duplicate key.
                self.0 = Some(map.next_value::<i64>()?);
            } else {
                map.next_value::<Self>()?;
            }
        }
        Ok(self)
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Self, S::Error> {
        while seq.next_element::<Self>()?.is_some() {}
        Ok(self)
    }

    fn visit_str<E>(self, _: &str) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> Result<Self, E> {
        Ok(self)
    }
    fn visit_unit<E>(self) -> Result<Self, E> {
        Ok(self)
    }
}

pub(super) fn before(line: &str, cutoff: i64) -> bool {
    matches!(serde_json::from_str::<ExecutionTimestamp>(line), Ok(ExecutionTimestamp(Some(ts))) if ts < cutoff)
}

fn execution_row(line: &str, wanted: &str, zone: &TimeZone) -> Option<Value> {
    let value: Value = serde_json::from_str(line).ok()?;
    (execution_day(value.get("ts"), zone).as_deref() == Some(wanted)).then_some(value)
}

fn failures(all: Vec<Value>) -> Vec<Value> {
    let mut successes: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    let mut errors = Vec::new();
    for value in all {
        let Some(obj) = value.as_object() else {
            continue;
        };
        let Some(name) = obj
            .get("name")
            .and_then(Value::as_str)
            .filter(|x| !x.is_empty())
        else {
            continue;
        };
        let Some(ts) = timestamp(obj.get("ts")) else {
            continue;
        };
        if obj.get("status").and_then(Value::as_str) == Some("completed")
            && obj
                .get("skip_reason")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty)
        {
            successes
                .entry(name.to_owned())
                .and_modify(|old| *old = (*old).max(ts))
                .or_insert(ts);
        } else if obj.get("status").and_then(Value::as_str) == Some("error") {
            errors.push((name.to_owned(), ts, obj.clone()));
        }
    }
    errors.sort_by_key(|(_, ts, _)| *ts);
    errors.into_iter().filter(|(name,ts,_)| successes.get(name).copied().unwrap_or(0)<=*ts).map(|(_,ts,obj)| json!({"type":"agent","id":use_id(obj.get("use_id")),"name":obj.get("name"),"ts":ts,"service":"cortex","error":"thinking error","reason_code":string_or_null(obj.get("reason_code")),"provider":string_or_null(obj.get("provider")),"model":string_or_null(obj.get("model"))})).collect()
}

fn timestamp(value: Option<&Value>) -> Option<i64> {
    match value? {
        Value::Bool(_) => None,
        Value::Number(number) => number
            .as_i64()
            .or_else(|| {
                number
                    .as_u64()
                    .and_then(|number| i64::try_from(number).ok())
            })
            .or_else(|| {
                number
                    .as_f64()
                    .filter(|number| number.is_finite())
                    .and_then(|number| {
                        (number >= i64::MIN as f64 && number <= i64::MAX as f64)
                            .then_some(number as i64)
                    })
            }),
        Value::String(value) => value.trim().parse().ok(),
        _ => None,
    }
}
fn execution_day(value: Option<&Value>, zone: &TimeZone) -> Option<String> {
    let ts = timestamp(value)?;
    if ts <= 0 {
        return None;
    };
    Timestamp::from_millisecond(ts)
        .ok()
        .map(|v| solstone_core_time::day_key(v.to_zoned_datetime(zone.clone()).date()))
}
fn string_or_null(value: Option<&Value>) -> Value {
    value
        .and_then(Value::as_str)
        .map(|s| Value::String(s.to_owned()))
        .unwrap_or(Value::Null)
}

fn use_id(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(value)) if !value.is_empty() => value.to_owned(),
        Some(Value::Bool(true)) => "True".to_owned(),
        Some(Value::Number(value)) if value.as_f64().is_some_and(|value| value != 0.0) => {
            value.to_string()
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn skip_only_valid_objects_with_an_old_integer_timestamp() {
        assert!(super::before(
            r#"{"ts":1,"other":[{"ts":99},true,null,0.5]}"#,
            2
        ));
        for row in [
            r#"{"ts":1,"bad":1e999}"#,
            r#"{"ts":1,"bad":"\uD800"}"#,
            r#"{"ts":1,"ts":2}"#,
            r#"{"ts":"1"}"#,
            r#"[{"ts":1}]"#,
            r#"{"ts":1} garbage"#,
        ] {
            assert!(!super::before(row, 2), "{row}");
        }
    }

    use super::{execution_day, execution_row, timestamp, use_id};
    use jiff::Timestamp;
    use serde_json::{Value, json};

    #[test]
    fn timestamp_and_use_id_match_python_scalar_coercions() {
        assert_eq!(timestamp(Some(&json!(12.9))), Some(12));
        assert_eq!(timestamp(Some(&json!(-12.9))), Some(-12));
        assert_eq!(timestamp(Some(&json!(" 12 "))), Some(12));
        assert_eq!(use_id(Some(&json!(42))), "42");
        assert_eq!(use_id(Some(&json!(true))), "True");
        assert_eq!(use_id(Some(&json!(0))), "");
    }

    #[test]
    fn timestamp_selection_matches_full_value_parsing() {
        let now: Timestamp = "2026-10-20T00:30:00Z".parse().unwrap();
        let today = now.as_millisecond();
        let yesterday = today - 86_400_000;
        let lines = [
            format!(r#"{{"ts":{today},"name":"kept","status":"error"}}"#),
            format!(r#"{{"ts":{yesterday},"ts":{today}}}"#),
            format!(r#"{{"ts":{today},"ts":{yesterday}}}"#),
            format!(r#"{{"ts":{today},"ts":null}}"#),
            format!(r#"{{"ts":{today},"ts":"invalid"}}"#),
            format!(r#"{{"nested":{{"ts":{today}}},"ts":{yesterday}}}"#),
            format!(r#"{{"ts":" {today} "}}"#),
            format!(r#"{{"ts":{today}.9}}"#),
            format!(r#"{{"ts":{today},"other":1e999}}"#),
            format!(r#"{{"ts":{today}}} trailing"#),
            format!(r#"{{"ts":{today},"unfinished":["#),
            r#"{"ts":true}"#.into(),
            r#"{"ts":0}"#.into(),
            r#"{"ts":-1}"#.into(),
            r#"{"ts":18446744073709551615}"#.into(),
            r#"{"ts":{"nested":1}}"#.into(),
            r#"{"ts":[1]}"#.into(),
            r#"{"missing":"timestamp"}"#.into(),
            r#"[{"ts":1}]"#.into(),
            r#"null"#.into(),
            r#"123"#.into(),
            String::new(),
        ];
        let mut selected = 0;
        for zone in [
            jiff::tz::TimeZone::UTC,
            solstone_core_time::zone("America/Denver").unwrap(),
        ] {
            for wanted in ["20261019", "20261020"] {
                for line in &lines {
                    let expected = serde_json::from_str::<Value>(line).ok().filter(|row| {
                        execution_day(row.get("ts"), &zone).as_deref() == Some(wanted)
                    });
                    let actual = execution_row(line, wanted, &zone);
                    selected += usize::from(actual.is_some());
                    assert_eq!(
                        actual,
                        expected,
                        "{} {wanted}: {line}",
                        zone.iana_name().unwrap_or_default()
                    );
                }
            }
        }
        assert!(selected > 0);
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn current_execution_errors_cross_filename_days_and_keep_read_failures() {
        let root = tempfile::tempdir().unwrap();
        let now: Timestamp = "2026-10-20T12:00:00Z".parse().unwrap();
        let ts = now.as_millisecond();
        std::fs::create_dir(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        let talents = root.path().join("talents");
        std::fs::create_dir(&talents).unwrap();
        let rows = [
            json!({"ts":ts-86_400_000,"name":"old","status":"error"}),
            json!({"ts":ts-2,"name":"recovered","status":"error"}),
            json!({"ts":ts-1,"name":"still-failed","status":"error","use_id":"kept"}),
        ];
        std::fs::write(
            talents.join("20000101.jsonl"),
            rows.iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>(),
        )
        .unwrap();
        std::fs::write(
            talents.join("20000102.jsonl"),
            format!(
                "{}\n",
                json!({"ts":ts,"name":"recovered","status":"completed"})
            ),
        )
        .unwrap();
        std::fs::write(talents.join("20000103.jsonl"), [0xff]).unwrap();
        let (errors, ok) = super::today_at(root.path(), now);
        assert!(!ok);
        assert_eq!(
            errors,
            vec![json!({
                "type":"agent","id":"kept","name":"still-failed","ts":ts-1,
                "service":"cortex","error":"thinking error","reason_code":null,
                "provider":null,"model":null,
            })]
        );
    }

    #[test]
    fn skipped_completed_run_does_not_mask_earlier_error_today() {
        let rows = vec![
            json!({
                "ts": 1000,
                "use_id": "err-1",
                "name": "entities:detection",
                "status": "error",
                "reason_code": "entities:detection"
            }),
            json!({
                "ts": 2000,
                "use_id": "skip-2",
                "name": "entities:detection",
                "status": "completed",
                "skip_reason": "no_candidates"
            }),
        ];
        let after_skip = super::failures(rows.clone());
        assert_eq!(after_skip.len(), 1);
        assert_eq!(after_skip[0]["id"], "err-1");
        assert_eq!(after_skip[0]["name"], "entities:detection");

        let mut with_real_success = rows;
        with_real_success.push(json!({
            "ts": 3000,
            "use_id": "ok-3",
            "name": "entities:detection",
            "status": "completed"
        }));
        assert!(super::failures(with_real_success).is_empty());
    }

    /// Every talent day log ever written was read on each health page load to
    /// find today's failures.
    #[test]
    fn a_day_log_last_written_before_yesterday_is_not_read() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        let talents = dir.path().join("talents");
        std::fs::create_dir_all(&talents).unwrap();
        let now = jiff::Timestamp::now();
        let failure = |name: &str| {
            format!(
                r#"{{"ts":{},"name":"{name}","status":"error"}}"#,
                now.as_millisecond()
            )
        };
        std::fs::write(talents.join("20200101.jsonl"), failure("stale")).unwrap();
        std::fs::write(talents.join("20200102.jsonl"), failure("fresh")).unwrap();
        let three_days_ago = now.as_second() - 3 * 86_400;
        filetime::set_file_mtime(
            talents.join("20200101.jsonl"),
            filetime::FileTime::from_unix_time(three_days_ago, 0),
        )
        .unwrap();
        let (items, ok) = super::today_at(dir.path(), now);
        assert!(ok);
        let names = items
            .iter()
            .map(|item| item["name"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(names, ["fresh"]);
    }
}
