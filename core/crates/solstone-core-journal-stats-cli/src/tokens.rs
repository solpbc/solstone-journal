// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_cli_copy as copy;

use crate::document::TokenUsage;

type DayCounts = BTreeMap<String, BTreeMap<String, i64>>;

#[derive(Deserialize, Serialize)]
struct TokenCache {
    version: u8,
    source: String,
    models: DayCounts,
}

pub(crate) fn scan_tokens(
    journal_root: &Path,
    now: Timestamp,
    use_cache: bool,
    diagnostics: &mut Vec<String>,
) -> TokenUsage {
    scan_tokens_with_checkpoint(journal_root, now, use_cache, diagnostics, None).unwrap_or_default()
}

fn token_files(dir: &Path, diagnostics: &mut Vec<String>) -> Vec<PathBuf> {
    let directory_error = || {
        copy::display(
            "journal.cli.stats.tokens.directory",
            [("path", &dir.display())],
        )
    };
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                diagnostics.push(directory_error());
            }
            return Vec::new();
        }
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    diagnostics.push(directory_error());
                }
                continue;
            }
        };
        let path = entry.path();
        if path
            .extension()
            .is_none_or(|extension| extension != "jsonl")
        {
            continue;
        }
        match fs::metadata(&path) {
            Ok(metadata) if metadata.is_file() => files.push(path),
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                diagnostics.push(read_error(&path, &error))
            }
            _ => {}
        }
    }
    files.sort();
    files
}

fn read_error(path: &Path, error: &io::Error) -> String {
    copy::display(
        "journal.cli.stats.tokens.read",
        [("path", &path.display()), ("error", error)],
    )
}

pub(crate) fn scan_tokens_with_checkpoint(
    journal_root: &Path,
    now: Timestamp,
    use_cache: bool,
    diagnostics: &mut Vec<String>,
    checkpoint: Option<&dyn Fn() -> Result<(), String>>,
) -> Result<TokenUsage, String> {
    let today = solstone_core_system::daily_coverage::local_day(journal_root, now);
    let tokens_dir = journal_root.join("tokens");
    let files = token_files(&tokens_dir, diagnostics);
    let mut usage = TokenUsage::default();
    for token_file in files {
        if let Some(check) = checkpoint {
            check()?;
        }
        let Some(day) = token_file.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let cache_file = tokens_dir.join(format!("{day}.tokens_cache.json"));
        let cache_path = (use_cache && day != today).then_some(cache_file.as_path());
        let counts = match read_day(&token_file, cache_path, diagnostics, checkpoint) {
            Ok(counts) => counts,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    diagnostics.push(read_error(&token_file, &error));
                }
                continue;
            }
        };
        if let Some(check) = checkpoint {
            check()?;
        }
        // A cache of an empty fold must not introduce a date that the source
        // fold omits. Lifetime totals always use these same per-day counts.
        if counts.is_empty() {
            continue;
        }
        for (model, types) in &counts {
            let totals = usage.by_model.entry(model.clone()).or_default();
            for (kind, count) in types {
                *totals.entry(kind.clone()).or_default() += count;
            }
        }
        usage.by_day.insert(day.to_owned(), counts);
    }
    if let Some(check) = checkpoint {
        check()?;
    }
    Ok(usage)
}

#[cfg(unix)]
fn source_stamp(path: &Path) -> io::Result<String> {
    use std::os::unix::fs::MetadataExt;
    let metadata = fs::metadata(path)?;
    Ok(format!(
        "unix:{}:{}:{}:{}:{}:{}:{}",
        metadata.dev(),
        metadata.ino(),
        metadata.size(),
        metadata.mtime(),
        metadata.mtime_nsec(),
        metadata.ctime(),
        metadata.ctime_nsec()
    ))
}

fn read_token_cache(path: &Path) -> io::Result<TokenCache> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let bytes = solstone_core_journal_io::read_regular_file_capped(path, meta.len())
        .map_err(io::Error::other)?;
    serde_json::from_slice(&bytes).map_err(io::Error::other)
}

fn read_day(
    source: &Path,
    cache_path: Option<&Path>,
    diagnostics: &mut Vec<String>,
    checkpoint: Option<&dyn Fn() -> Result<(), String>>,
) -> io::Result<DayCounts> {
    if let Some(cache_path) = cache_path {
        for _ in 0..2 {
            match read_cached_day(source, cache_path, diagnostics, checkpoint) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                result => return result,
            }
        }
    }
    // A current or changing token file may still be growing. Read the prefix
    // present on open and fold complete rows without certifying a reusable cache.
    use std::io::Read;
    let file = fs::File::open(source)?;
    let size = file.metadata()?.len();
    let mut bytes = Vec::new();
    file.take(size).read_to_end(&mut bytes)?;
    Ok(fold_rows(&bytes, source, diagnostics))
}

fn read_cached_day(
    source: &Path,
    cache_path: &Path,
    diagnostics: &mut Vec<String>,
    checkpoint: Option<&dyn Fn() -> Result<(), String>>,
) -> io::Result<DayCounts> {
    #[cfg(unix)]
    let stamp = source_stamp(source)?;
    #[cfg(not(unix))]
    let contents = fs::read_to_string(source)?;
    #[cfg(not(unix))]
    let stamp = solstone_core_journal_io::media::digest_reader(&mut contents.as_bytes())?.sha256;

    match read_token_cache(cache_path) {
        Ok(cache) if cache.version == 1 && cache.source == stamp => {
            #[cfg(unix)]
            if source_stamp(source)? != stamp {
                return Err(io::ErrorKind::Interrupted.into());
            }
            return Ok(cache.models);
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => diagnostics.push(copy::display(
            "journal.cli.stats.tokens.load",
            [("path", &source.display()), ("error", &error)],
        )),
    }
    #[cfg(unix)]
    let contents = fs::read_to_string(source)?;
    #[cfg(unix)]
    if source_stamp(source)? != stamp {
        return Err(io::ErrorKind::Interrupted.into());
    }
    let cache = TokenCache {
        version: 1,
        source: stamp,
        models: fold_rows(contents.as_bytes(), source, diagnostics),
    };
    let written = if let Some(check) = checkpoint {
        crate::publication::StatsPublication::open(cache_path, check)
            .and_then(|publication| publication.json(&cache, check))
    } else {
        solstone_core_journal_io::write_json(cache_path, &cache, Default::default())
            .map_err(crate::JournalStatsError::from)
    };
    if let Err(error) = written {
        diagnostics.push(copy::display(
            "journal.cli.stats.tokens.save",
            [
                ("path", &source.display()),
                ("error", &error.render(copy::cli_locale())),
            ],
        ));
    }
    Ok(cache.models)
}

fn fold_rows(contents: &[u8], source: &Path, diagnostics: &mut Vec<String>) -> DayCounts {
    let mut models = DayCounts::new();
    for line in contents
        .split(|b| *b == b'\n')
        .map(<[u8]>::trim_ascii)
        .filter(|line| !line.is_empty())
    {
        match serde_json::from_slice::<Value>(line) {
            Ok(entry) => process_entry(&entry, &mut models),
            Err(error) => diagnostics.push(copy::display(
                "journal.cli.stats.tokens.json",
                [("path", &source.display()), ("error", &error)],
            )),
        }
    }
    models
}

fn process_entry(entry: &Value, models: &mut DayCounts) {
    let Some(timestamp) = entry.get("timestamp").and_then(Value::as_f64) else {
        return;
    };
    if timestamp == 0.0 {
        return;
    }
    // The filename supplies the owner-local day. The timestamp is a presence
    // check only, including for entries written while processing older material.
    let model = entry
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let Some(values) = entry.get("usage").and_then(Value::as_object) else {
        return;
    };
    for (kind, value) in values {
        if let Some(count) = usage_count(value) {
            *models
                .entry(model.to_owned())
                .or_default()
                .entry(kind.clone())
                .or_default() += count;
        }
    }
}

fn usage_count(value: &Value) -> Option<i64> {
    match value {
        Value::Number(number) => number.as_i64(),
        Value::Bool(value) => Some(i64::from(*value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(count: u64) -> String {
        format!("{{\"timestamp\":1,\"model\":\"test\",\"usage\":{{\"total_tokens\":{count}}}}}\n")
    }

    #[test]
    fn same_length_token_restore_with_preserved_mtime_replaces_both_rollups() {
        let root = tempfile::tempdir().unwrap();
        let tokens = root.path().join("tokens");
        fs::create_dir(&tokens).unwrap();
        let date = "20250101";
        let source = tokens.join(format!("{date}.jsonl"));
        fs::write(&source, row(3)).unwrap();
        fs::write(tokens.join("20250102.jsonl"), row(2)).unwrap();
        let modified =
            filetime::FileTime::from_last_modification_time(&fs::metadata(&source).unwrap());
        let scan = || {
            scan_tokens_with_checkpoint(root.path(), Timestamp::now(), true, &mut vec![], None)
                .unwrap()
        };
        assert_eq!(scan().by_model["test"]["total_tokens"], 5);
        let replacement = tokens.join("replacement");
        fs::write(&replacement, row(7)).unwrap();
        filetime::set_file_mtime(&replacement, modified).unwrap();
        fs::remove_file(&source).unwrap();
        fs::rename(&replacement, &source).unwrap();
        let changed = scan();
        assert_eq!(changed.by_day[date]["test"]["total_tokens"], 7);
        assert_eq!(changed.by_model["test"]["total_tokens"], 9);
        assert_eq!(scan(), changed);

        fs::write(&source, "").unwrap();
        let empty = scan();
        assert!(!empty.by_day.contains_key(date));
        assert_eq!(empty.by_model["test"]["total_tokens"], 2);
        assert_eq!(scan(), empty);
    }

    #[test]
    fn owner_local_today_bypasses_cache_at_utc_date_boundary() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        let tokens = root.path().join("tokens");
        fs::create_dir(&tokens).unwrap();
        fs::write(tokens.join("20260809.jsonl"), row(3)).unwrap();
        let now = "2026-08-10T00:30:00Z".parse::<Timestamp>().unwrap();
        let usage = scan_tokens_with_checkpoint(root.path(), now, true, &mut vec![], None).unwrap();
        assert_eq!(usage.by_day["20260809"]["test"]["total_tokens"], 3);
        assert!(!tokens.join("20260809.tokens_cache.json").exists());
    }

    #[test]
    fn retention_after_listing_and_partial_current_row_keep_other_token_counts() {
        let root = tempfile::tempdir().unwrap();
        let tokens = root.path().join("tokens");
        fs::create_dir(&tokens).unwrap();
        let now = "2026-08-10T12:00:00Z".parse::<Timestamp>().unwrap();
        let today = solstone_core_system::daily_coverage::local_day(root.path(), now);
        let retired = tokens.join("20250101.jsonl");
        fs::write(&retired, row(100)).unwrap();
        fs::write(tokens.join("20250102.jsonl"), row(2)).unwrap();
        let mut growing = row(3).into_bytes();
        growing.extend_from_slice(b"{\"model\":\"");
        growing.push(0xe2); // In the middle of a UTF-8 character during an append.
        fs::write(tokens.join(format!("{today}.jsonl")), growing).unwrap();
        let retired_once = std::cell::Cell::new(false);
        let prune = || {
            if !retired_once.replace(true) {
                fs::remove_file(&retired).unwrap();
            }
            Ok(())
        };
        let usage =
            scan_tokens_with_checkpoint(root.path(), now, true, &mut vec![], Some(&prune)).unwrap();
        assert!(!usage.by_day.contains_key("20250101"));
        assert_eq!(usage.by_day[&today]["test"]["total_tokens"], 3);
        assert_eq!(usage.by_model["test"]["total_tokens"], 5);
        assert!(!tokens.join(format!("{today}.tokens_cache.json")).exists());
    }

    #[test]
    fn unreadable_token_source_is_omitted_but_stop_aborts_the_report() {
        use std::cell::Cell;
        let root = tempfile::tempdir().unwrap();
        let tokens = root.path().join("tokens");
        fs::create_dir(&tokens).unwrap();
        let first = tokens.join("20250101.jsonl");
        fs::write(&first, row(3)).unwrap();
        let last = tokens.join("20250102.jsonl");
        fs::write(&last, [0xff, 0xff]).unwrap();
        let mut diagnostics = Vec::new();
        let usage = scan_tokens_with_checkpoint(
            root.path(),
            Timestamp::now(),
            true,
            &mut diagnostics,
            None,
        )
        .unwrap();
        assert_eq!(usage.by_model["test"]["total_tokens"], 3);
        assert!(!usage.by_day.contains_key("20250102"));
        assert!(!diagnostics.is_empty());
        assert!(!tokens.join("20250102.tokens_cache.json").exists());
        fs::write(last, row(2)).unwrap();
        let count = Cell::new(0);
        let stop = || {
            count.set(count.get() + 1);
            if count.get() == 2 {
                Err("stopped".to_owned())
            } else {
                Ok(())
            }
        };
        assert!(
            scan_tokens_with_checkpoint(
                root.path(),
                Timestamp::now(),
                false,
                &mut vec![],
                Some(&stop)
            )
            .is_err()
        );
    }
}
