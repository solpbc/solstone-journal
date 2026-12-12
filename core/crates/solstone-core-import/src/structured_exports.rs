// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use solstone_core_structured_exports::MAX_STRUCTURED_EXPORT_BYTES;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Whether `rule_id` is a structured-export rule admitted for `extension`.
pub(crate) fn rule_matches_extension(rule_id: &str, extension: &str) -> bool {
    match extension.to_ascii_lowercase().as_str() {
        "json" => matches!(
            rule_id,
            "whisper_json"
                | "macwhisper_json"
                | "podcast_transcript_json"
                | "telegram_json"
                | "slack_json"
        ),
        "csv" => rule_id == "fireflies_csv",
        "tsv" => rule_id == "whisper_tsv",
        "html" => rule_id == "telegram_html",
        _ => false,
    }
}

/// Read up to `MAX_STRUCTURED_EXPORT_BYTES` from `path`.
/// Returns `Ok(None)` when the file exceeds the cap.
pub(crate) fn read_bounded_bytes(path: &Path) -> Result<Option<Vec<u8>>, std::io::Error> {
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_file() || metadata.len() > MAX_STRUCTURED_EXPORT_BYTES as u64 {
        return Ok(None);
    }
    let file = File::open(path)?;
    let mut bytes = Vec::with_capacity((metadata.len() as usize).min(64 * 1024));
    file.take(MAX_STRUCTURED_EXPORT_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_STRUCTURED_EXPORT_BYTES {
        return Ok(None);
    }
    Ok(Some(bytes))
}
