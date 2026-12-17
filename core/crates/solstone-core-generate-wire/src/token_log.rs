// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io;
use std::path::Path;

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use solstone_core_journal_config::owner_zone;

struct UsageRecord<'a> {
    journal_path: &'a Path,
    model: &'a str,
    context: &'a str,
    usage: &'a Value,
    entry_type: &'a str,
    segment: Option<&'a str>,
    provider: Option<&'a str>,
}

pub fn record_generate_usage(
    journal_path: &Path,
    model: &str,
    context: &str,
    usage: &Value,
) -> io::Result<()> {
    record_generate_usage_with_provider(journal_path, model, context, usage, None)
}

pub fn record_generate_usage_with_provider(
    journal_path: &Path,
    model: &str,
    context: &str,
    usage: &Value,
    provider: Option<&str>,
) -> io::Result<()> {
    record_generate_usage_at(
        journal_path,
        model,
        context,
        usage,
        provider,
        Timestamp::now(),
    )
}

fn record_generate_usage_at(
    journal_path: &Path,
    model: &str,
    context: &str,
    usage: &Value,
    provider: Option<&str>,
    now: Timestamp,
) -> io::Result<()> {
    record_usage_at(
        UsageRecord {
            journal_path,
            model,
            context,
            usage,
            entry_type: "generate",
            segment: None,
            provider,
        },
        now,
    )
}

pub fn record_usage(
    journal_path: &Path,
    model: &str,
    context: &str,
    usage: &Value,
    entry_type: &str,
    segment: Option<&str>,
) -> io::Result<()> {
    record_usage_at(
        UsageRecord {
            journal_path,
            model,
            context,
            usage,
            entry_type,
            segment,
            provider: None,
        },
        Timestamp::now(),
    )
}

fn record_usage_at(record: UsageRecord<'_>, now: Timestamp) -> io::Result<()> {
    if record.context == crate::PRIVATE_GLOW_WORDS_CONTEXT {
        return Ok(());
    }
    let mut entry = serde_json::Map::from_iter([
        (
            "timestamp".into(),
            json!(now.as_second() as f64 + f64::from(now.subsec_nanosecond()) / 1_000_000_000.0),
        ),
        ("model".into(), json!(record.model)),
        ("context".into(), json!(record.context)),
        ("usage".into(), record.usage.clone()),
    ]);
    if let Some(segment) = record.segment {
        entry.insert("segment".into(), json!(segment));
    }
    if let Some(provider) = record.provider.map(str::trim).filter(|p| !p.is_empty()) {
        entry.insert("provider".into(), json!(provider));
    }
    entry.insert("type".into(), json!(record.entry_type));
    let zone = owner_zone(record.journal_path);
    let path = record
        .journal_path
        .join("tokens")
        .join(solstone_core_time::day_key(now.to_zoned_datetime(zone).date()) + ".jsonl");
    // Generate runs in the supervisor and in CLI processes alike: the shared
    // append holds the day file's lock across processes, starts on a fresh
    // line after a cut-short one, and syncs the row.
    solstone_core_journal_io::append_jsonl(&path, &Value::Object(entry)).map_err(
        |error| match error {
            solstone_core_journal_io::AppendError::Io { source, .. } => source,
        },
    )
}

/// The day logs under `tokens/`, without the lock sidecars beside them.
#[cfg(test)]
pub(crate) fn token_log_files(journal: &Path) -> Vec<std::path::PathBuf> {
    let mut files = std::fs::read_dir(journal.join("tokens"))
        .expect("tokens directory")
        .map(|entry| entry.expect("tokens entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "jsonl")
        })
        .collect::<Vec<_>>();
    files.sort();
    files
}

pub fn usage_for_log(usage: &Value) -> Value {
    let mut normalized = Map::new();
    for name in [
        "input_tokens",
        "output_tokens",
        "total_tokens",
        "cached_tokens",
        "reasoning_tokens",
        "cache_creation_tokens",
        "requests",
    ] {
        if usage
            .get(name)
            .and_then(Value::as_u64)
            .is_some_and(|value| value != 0)
        {
            normalized.insert(name.to_owned(), usage[name].clone());
        }
    }
    if !normalized.contains_key("cached_tokens")
        && usage
            .get("cached_input_tokens")
            .and_then(Value::as_u64)
            .is_some_and(|value| value != 0)
    {
        normalized.insert("cached_tokens".into(), usage["cached_input_tokens"].clone());
    }
    if !normalized.contains_key("total_tokens") {
        let input = normalized
            .get("input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let output = normalized
            .get("output_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if input != 0 || output != 0 {
            normalized.insert(
                "total_tokens".into(),
                Value::from(input.saturating_add(output)),
            );
        }
    }
    Value::Object(normalized)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;

    const REQUIRED_USAGE_KEYS: [&str; 5] = ["timestamp", "model", "context", "usage", "type"];
    const FORBIDDEN_SECRET_KEYS: [&str; 6] = [
        "api_key",
        "authorization",
        "secret",
        "credential",
        "access_token",
        "api_key_override",
    ];

    fn fixed_utc() -> Timestamp {
        "2020-01-02T03:04:05Z"
            .parse::<Timestamp>()
            .expect("fixed utc timestamp")
    }

    fn assert_generate_line(value: &Value) {
        let object = value.as_object().expect("usage line is an object");
        for key in REQUIRED_USAGE_KEYS {
            assert!(object.contains_key(key), "missing required key {key}");
        }
        assert_eq!(value["type"], "generate");
        for key in FORBIDDEN_SECRET_KEYS {
            assert!(
                !object.contains_key(key),
                "usage line must not carry secret field {key}"
            );
        }
    }

    #[test]
    fn appends_exactly_one_line_per_completion() {
        let directory = crate::validation::isolated_journal_dir("token-log");
        let now = fixed_utc();
        let usage = json!({"input_tokens": 2, "output_tokens": 1, "total_tokens": 3});
        let record = || UsageRecord {
            journal_path: &directory,
            model: "model",
            context: "context",
            usage: &usage,
            entry_type: "generate",
            segment: None,
            provider: None,
        };
        record_usage_at(record(), now).unwrap();
        record_usage_at(record(), now).unwrap();
        let zone = owner_zone(&directory);
        let path = directory
            .join("tokens")
            .join(now.to_zoned_datetime(zone).strftime("%Y%m%d").to_string() + ".jsonl");
        let text = fs::read_to_string(path).unwrap();
        let lines = text.lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 2);
        for line in lines {
            let value: Value = serde_json::from_str(line).unwrap();
            assert_generate_line(&value);
        }
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn generate_wrapper_remains_identical_to_generalized_generate_record() {
        let wrapper_directory = crate::validation::isolated_journal_dir("token-wrapper");
        let generic_directory = crate::validation::isolated_journal_dir("token-generic");
        let now = fixed_utc();
        let usage = json!({"input_tokens": 2});
        record_generate_usage_at(&wrapper_directory, "model", "context", &usage, None, now)
            .unwrap();
        record_usage_at(
            UsageRecord {
                journal_path: &generic_directory,
                model: "model",
                context: "context",
                usage: &usage,
                entry_type: "generate",
                segment: None,
                provider: None,
            },
            now,
        )
        .unwrap();
        let zone = owner_zone(&wrapper_directory);
        let name = now.to_zoned_datetime(zone).strftime("%Y%m%d").to_string() + ".jsonl";
        assert_eq!(
            fs::read(wrapper_directory.join("tokens").join(&name)).unwrap(),
            fs::read(generic_directory.join("tokens").join(name)).unwrap()
        );
        fs::remove_dir_all(wrapper_directory).unwrap();
        fs::remove_dir_all(generic_directory).unwrap();
    }

    #[test]
    fn records_tokens_under_owner_zone_day_across_midnight() {
        let directory = crate::validation::isolated_journal_dir("token-zone-midnight");
        fs::create_dir_all(directory.join("config")).unwrap();
        fs::write(
            directory.join("config/journal.json"),
            json!({ "identity": { "timezone": "Asia/Tokyo" } }).to_string(),
        )
        .unwrap();

        let now = "2026-09-30T20:00:00Z".parse::<Timestamp>().unwrap();
        let usage = json!({"input_tokens": 10, "output_tokens": 5, "total_tokens": 15});
        record_usage_at(
            UsageRecord {
                journal_path: &directory,
                model: "model",
                context: "context",
                usage: &usage,
                entry_type: "generate",
                segment: None,
                provider: None,
            },
            now,
        )
        .unwrap();

        // 20:00 UTC on 2026-09-30 is 05:00 on 2026-10-01 in Tokyo (UTC+9)
        let tokyo_path = directory.join("tokens/20261001.jsonl");
        let utc_path = directory.join("tokens/20260930.jsonl");
        assert!(
            tokyo_path.exists(),
            "must write to Tokyo day file 20261001.jsonl"
        );
        assert!(!utc_path.exists(), "must not write to UTC day file");

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn private_glow_words_context_skips_direct_token_log_write() {
        let directory = crate::validation::isolated_journal_dir("token-private-glow-words");
        let now = "2026-12-12T12:00:00Z".parse::<Timestamp>().unwrap();
        let usage = json!({"input_tokens": 120, "output_tokens": 45, "total_tokens": 165});
        record_generate_usage_at(
            &directory,
            "model",
            crate::PRIVATE_GLOW_WORDS_CONTEXT,
            &usage,
            None,
            now,
        )
        .unwrap();
        assert!(
            !directory.join("tokens").exists(),
            "private glow_words context must never write token log files"
        );
        let _ = fs::remove_dir_all(directory);
    }

    #[test]
    fn records_explicit_provider_when_supplied() {
        let directory = crate::validation::isolated_journal_dir("token-provider");
        let now = fixed_utc();
        let usage = json!({"input_tokens": 10, "output_tokens": 2, "total_tokens": 12});
        record_generate_usage_at(
            &directory,
            "Qwen/Qwen3.5-4B",
            "talent.system.work",
            &usage,
            Some("confidential"),
            now,
        )
        .unwrap();
        let zone = owner_zone(&directory);
        let path = directory
            .join("tokens")
            .join(now.to_zoned_datetime(zone).strftime("%Y%m%d").to_string() + ".jsonl");
        let value: Value = serde_json::from_str(fs::read_to_string(path).unwrap().trim()).unwrap();
        assert_eq!(value["provider"], "confidential");
        let _ = fs::remove_dir_all(directory);
    }
}
