// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The searchable part of a transaction is also its maximum agent text.
//! Coordinates are projected separately at read time, never as search input.

use super::{AdmittedCategory, IndexChunk, JsonObject, ProducedChunks};
use serde_json::Value;

pub const ROWS: &str = "transaction_rows.jsonl";
pub const SUMMARY: &str = "transaction_summary.md";
pub const LEGACY: &str = "transaction_transcript.md";

/// Sense helps assign facets and entities to a purchase. Its raw output is
/// internal, even when a written shape or an old index still names it.
pub fn is_purchase_sense(path: &str) -> bool {
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    rel.ends_with("/talents/sense.json")
        && rel
            .split('/')
            .nth(1)
            .is_some_and(|stream| stream.starts_with("lunchmoney."))
}

pub fn is_transaction(path: &str) -> bool {
    matches!(path.rsplit('/').next(), Some(ROWS | SUMMARY | LEGACY))
}

/// Includes summaries of older text imports. Only the dedicated segment
/// summary is produced from amount-free input.
pub fn requires_rows(path: &str, kind: AdmittedCategory) -> bool {
    kind == AdmittedCategory::Transactions && path.rsplit('/').next() != Some(SUMMARY)
}

/// Compare provider decimals as strings, without rounding through a float.
pub fn canonical_amount(text: &str) -> Option<String> {
    let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    if whole.is_empty()
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let whole = whole.trim_start_matches('0');
    let fraction = fraction.trim_end_matches('0');
    let negative = text.starts_with('-') && !(whole.is_empty() && fraction.is_empty());
    let mut value = if negative {
        String::from("-")
    } else {
        String::new()
    };
    value.push_str(if whole.is_empty() { "0" } else { whole });
    if !fraction.is_empty() {
        value.push('.');
        value.push_str(fraction);
    }
    Some(value)
}

pub fn row_text(row: &JsonObject) -> Option<String> {
    let field = |name: &str| row.get(name)?.as_str();
    let payee = field("payee")?;
    let date = field("date")?;
    let time = field("time").unwrap_or("time unknown");
    let amount = field("amount")?;
    let currency = field("currency")?;
    let mut text = format!("{date} {time} · {payee} · {amount} {currency}");
    if let Some(category) = field("category") {
        text.push_str(" · ");
        text.push_str(category);
    }
    if row.get("is_pending").and_then(Value::as_bool) == Some(true) {
        text.push_str(" · pending");
    }
    Some(text)
}

fn index_text(row: &JsonObject) -> String {
    let mut content = row_text(row).unwrap_or_default();
    // FTS tokenizes the fractional part as one word. Keep the original
    // decimal and index its currency spelling without padding too.
    if !content.is_empty()
        && let Some(amount) = row.get("amount").and_then(Value::as_str)
        && let Some((whole, fraction)) = amount.split_once('.')
    {
        let digits = fraction.trim_end_matches('0').len().max(2);
        if digits < fraction.len() && fraction.bytes().all(|b| b.is_ascii_digit()) {
            content.push_str(&format!(" ({whole}.{})", &fraction[..digits]));
        }
    }
    content
}

/// Re-read only the indexed fields and the merchant point from the same
/// observation. Provider metadata never becomes part of the response.
pub fn read_row(row: &JsonObject, location: &dyn Fn(f64, f64) -> Option<String>) -> Option<String> {
    let mut text = row_text(row)?;
    if let Some(point) = row.get("location")
        && let (Some(lat), Some(lon)) = (point["lat"].as_f64(), point["lon"].as_f64())
        && (-90.0..=90.0).contains(&lat)
        && (-180.0..=180.0).contains(&lon)
        && let Some(location) = location(lat, lon)
    {
        text.push_str(" · ");
        text.push_str(&location);
    }
    Some(text)
}

pub fn current_row(source: &str, idx: usize, indexed: &str) -> Option<JsonObject> {
    let row = source
        .lines()
        .filter_map(super::parse_jsonl_line)
        .flatten()
        .nth(idx)?;
    (index_text(&row).trim() == indexed).then_some(row)
}

pub(super) fn render(records: &[JsonObject]) -> ProducedChunks {
    let chunks = records
        .iter()
        .map(|row| IndexChunk {
            content: index_text(row),
            occurrence_time_ms: None,
            // Only the row's clock is evidence for a time-of-day filter.
            source: row
                .get("time")
                .filter(|t| t.is_string())
                .map(|time| JsonObject::from_iter([("time".to_owned(), time.clone())])),
            group_offset_ms: None,
        })
        .collect();
    ProducedChunks {
        chunks,
        agent_override: None,
        header: None,
        error: None,
        warnings: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_transaction_evidence_is_searchable() {
        let row = json!({"date":"2026-12-15","payee":"Cedar Cafe","amount":"4.7500",
            "currency":"usd","is_pending":true,"location":{"lat":17.12345,"lon":50.0},
            "notes":"private","account_id":147923});
        let text = row_text(row.as_object().unwrap()).unwrap();
        assert!(text.contains("Cedar Cafe") && text.contains("4.7500"));
        for withheld in ["17.12345", "private", "147923"] {
            assert!(!text.contains(withheld));
        }
    }
}
