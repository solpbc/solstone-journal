// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{MAX_STRUCTURED_EXPORT_BYTES, Recognition, recognize};

/// The phone libraries expose a synchronous byte reader with a smaller allocation budget.
pub fn recognize_mobile(format: i32, bytes: &[u8]) -> i32 {
    let extension = match format {
        1 => "json",
        2 => "csv",
        3 => "tsv",
        4 => "html",
        _ => return -1,
    };
    if bytes.len() > MAX_STRUCTURED_EXPORT_BYTES {
        return -1;
    }
    if bytes.is_empty() {
        return 0;
    }
    if format == 1 && !within_mobile_budget(bytes) {
        return 2;
    }
    match recognize(extension, bytes) {
        Recognition::NoMatch => 0,
        Recognition::Transcript => 1,
        Recognition::Unreadable => 2,
    }
}

// A small JSON document can expand into millions of heap allocations. Bound
// the tree before building it. Ignore punctuation inside strings. Treat a
// budget refusal like unreadable input, never as permission to send a document.
fn within_mobile_budget(json: &[u8]) -> bool {
    let mut budget: i64 = 128 * 1024 * 1024;
    let mut quoted = false;
    let mut escape = false;
    for &byte in json {
        if escape {
            escape = false;
        } else if byte == b'"' {
            quoted = !quoted;
        } else if quoted {
            escape = byte == b'\\';
        } else {
            // Approximate container, array slot and map entry costs. This
            // bounds structural density independently of the input byte cap.
            budget -= match byte {
                b'{' => 640,
                b'[' | b',' | b':' => 64,
                _ => continue,
            };
            if budget < 0 {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_json_and_quoted_punctuation() {
        assert!(!within_mobile_budget(b"0,".repeat(2_200_000).as_slice()));
        let text = format!(r#"["\"{}"]"#, "{".repeat(250_000));
        assert!(within_mobile_budget(text.as_bytes()));
    }

    #[test]
    fn refusal_cannot_fall_through_to_document_delivery() {
        assert_eq!(recognize_mobile(1, &b"0,".repeat(2_200_000)), 2);
        assert_eq!(recognize_mobile(2, b"price,count"), 0);
        assert_eq!(recognize_mobile(0, b""), -1);
    }
}
