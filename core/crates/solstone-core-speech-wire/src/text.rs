// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Adapter output normalization: SentencePiece joining, structural control-token
//! stripping, checked integer-sample timestamp conversion, and cross-fragment NFC
//! normalization.

use unicode_normalization::{UnicodeNormalization, is_nfc};

use crate::frame::SAMPLE_RATE;
use crate::protocol::{
    AdapterKind, DecodePayload, DecodedFragment, NativePrecision, ValidationError,
};

fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_space = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out
}

#[must_use]
pub fn is_control_tag(token: &str) -> bool {
    let Some(inner) = token
        .strip_prefix('<')
        .and_then(|rest| rest.strip_suffix('>'))
    else {
        return false;
    };
    !inner.is_empty()
        && inner.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'/' | b'|' | b':' | b'+' | b'-')
        })
}

fn find_control_tag_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    if bytes.get(start) != Some(&b'<') {
        return None;
    }
    let mut i = start + 1;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'>' {
            return (i > start + 1).then_some(i + 1);
        }
        if !(b.is_ascii_alphanumeric()
            || matches!(b, b'_' | b'.' | b'/' | b'|' | b':' | b'+' | b'-'))
        {
            return None;
        }
        i += 1;
    }
    None
}

#[must_use]
pub fn strip_control_tokens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if let Some(mut end) = find_control_tag_end(text, i) {
            loop {
                if let Some(next_end) = find_control_tag_end(text, end) {
                    end = next_end;
                    continue;
                }
                if text[end..].starts_with(' ')
                    && let Some(next_end) = find_control_tag_end(text, end + 1)
                {
                    end = next_end;
                    continue;
                }
                break;
            }
            let space_before = out.chars().last().is_some_and(char::is_whitespace);
            if space_before && text[end..].starts_with(' ') {
                end += 1;
            }
            i = end;
            continue;
        }
        let ch = text[i..].chars().next().expect("non-empty slice");
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Convert raw offline sherpa recognizer output (seconds) into a validated
/// integer-sample `DecodePayload` at 16 kHz.
pub fn normalize_sherpa_output(
    raw_text: &str,
    tokens: &[String],
    timestamps_sec: &[f32],
    durations_sec: &[f32],
    samples_len: u32,
) -> Result<DecodePayload, ValidationError> {
    if (!timestamps_sec.is_empty() && timestamps_sec.len() != tokens.len())
        || (!durations_sec.is_empty() && durations_sec.len() != timestamps_sec.len())
    {
        return Err(ValidationError::new("malformed token timing arrays"));
    }

    let duration_sec = f64::from(samples_len) / f64::from(SAMPLE_RATE);
    let raw_parts: Vec<String> = tokens.iter().map(|s| s.replace('▁', " ")).collect();

    let mut previous_sec = 0.0_f64;
    let mut fragments: Vec<DecodedFragment> = Vec::new();
    let mut pending_space = false;

    for (i, &start_raw) in timestamps_sec.iter().enumerate() {
        let start_sec = f64::from(start_raw);
        let dur_sec = f64::from(durations_sec.get(i).copied().unwrap_or(0.0));
        let end_sec = start_sec + dur_sec;
        if !start_sec.is_finite()
            || !end_sec.is_finite()
            || start_sec < previous_sec
            || end_sec < start_sec
            || end_sec > duration_sec + 0.001
        {
            return Err(ValidationError::new("invalid token timing in window"));
        }
        previous_sec = start_sec;

        let part = &raw_parts[i];
        if is_control_tag(part.trim()) {
            if part.starts_with(char::is_whitespace) || part.ends_with(char::is_whitespace) {
                pending_space = true;
            }
            continue;
        }
        let mut cleaned = collapse_whitespace(&strip_control_tokens(part));
        // Fold standalone bare "▁" / whitespace-only tokens into `pending_space`
        // so words never glue and no blank fragment is emitted.
        if cleaned.trim().is_empty() {
            if !cleaned.is_empty() || part.starts_with(char::is_whitespace) {
                pending_space = true;
            }
            continue;
        }
        if pending_space {
            let prev_ends_ws = fragments
                .last()
                .and_then(|f| f.join.chars().last())
                .is_some_and(char::is_whitespace);
            if !prev_ends_ws && !cleaned.starts_with(char::is_whitespace) && !fragments.is_empty() {
                cleaned.insert(0, ' ');
            }
            pending_space = false;
        }
        // Avoid leading space on the very first fragment so trimmed/untrimmed match.
        if fragments.is_empty() && cleaned.starts_with(char::is_whitespace) {
            cleaned = cleaned.trim_start().to_owned();
        }
        // Collapse double space across adjacent fragments.
        if let Some(prev) = fragments.last()
            && prev.join.ends_with(char::is_whitespace)
            && cleaned.starts_with(char::is_whitespace)
        {
            cleaned = cleaned.trim_start().to_owned();
        }
        if cleaned.trim().is_empty() {
            continue;
        }
        let start_sample = (start_sec * f64::from(SAMPLE_RATE))
            .round()
            .clamp(0.0, f64::from(samples_len)) as u32;
        let end_sample = if durations_sec.is_empty() {
            start_sample
        } else {
            (end_sec * f64::from(SAMPLE_RATE))
                .round()
                .clamp(f64::from(start_sample), f64::from(samples_len)) as u32
        };
        fragments.push(DecodedFragment {
            join: cleaned,
            start_sample,
            end_sample,
            confidence: None,
        });
    }

    let cleaned_text = collapse_whitespace(&strip_control_tokens(&raw_text.replace('▁', " ")));
    let trimmed_clean_text = cleaned_text.trim();
    if trimmed_clean_text.is_empty() && fragments.is_empty() {
        return Ok(DecodePayload {
            precision: if durations_sec.is_empty() {
                NativePrecision::TokenOnset
            } else {
                NativePrecision::TokenInterval
            },
            text: String::new(),
            fragments: Vec::new(),
        });
    }
    if trimmed_clean_text.is_empty() {
        return Ok(DecodePayload {
            precision: if durations_sec.is_empty() {
                NativePrecision::TokenOnset
            } else {
                NativePrecision::TokenInterval
            },
            text: String::new(),
            fragments: Vec::new(),
        });
    }

    let precision = if durations_sec.is_empty() {
        NativePrecision::TokenOnset
    } else {
        NativePrecision::TokenInterval
    };

    // Normalize fragments to Unicode NFC, merging adjacent same-precision
    // fragments ONLY when their boundary crosses a non-NFC combining sequence
    // (e.g. ["e", "\u{0301}"] -> "é" or ["\u{0c15}\u{0c46}", "\u{0c56}"] -> "కై").
    let mut nfc_fragments: Vec<DecodedFragment> = Vec::with_capacity(fragments.len());
    for mut frag in fragments {
        if !is_nfc(&frag.join) {
            frag.join = frag.join.nfc().collect();
        }
        let cross_boundary_non_nfc = nfc_fragments.last().is_some_and(|prev| {
            frag.join
                .chars()
                .next()
                .is_some_and(|first| !first.is_ascii())
                && {
                    let mut combined = String::with_capacity(prev.join.len() + frag.join.len());
                    combined.push_str(&prev.join);
                    combined.push_str(&frag.join);
                    !is_nfc(&combined)
                }
        });
        if cross_boundary_non_nfc {
            let prev = nfc_fragments.last_mut().expect("checked above");
            let mut combined = String::with_capacity(prev.join.len() + frag.join.len());
            combined.push_str(&prev.join);
            combined.push_str(&frag.join);
            prev.join = combined.nfc().collect();
            // TokenOnset preserves equal start/end == first.start_sample;
            // interval precisions span (first.start_sample, second.end_sample).
            if precision == NativePrecision::TokenInterval {
                prev.end_sample = prev.end_sample.max(frag.end_sample);
            }
            prev.confidence = match (prev.confidence, frag.confidence) {
                (Some(a), Some(b)) => Some(a.min(b)),
                _ => None,
            };
        } else {
            nfc_fragments.push(frag);
        }
    }

    let nfc_clean_text: String = trimmed_clean_text.nfc().collect();
    let joined_nfc: String = nfc_fragments
        .iter()
        .map(|f| f.join.as_str())
        .collect::<String>()
        .trim()
        .nfc()
        .collect();

    if nfc_fragments.is_empty() || joined_nfc != nfc_clean_text {
        return Ok(DecodePayload {
            precision: NativePrecision::WindowOnly,
            text: nfc_clean_text.clone(),
            fragments: vec![DecodedFragment {
                join: nfc_clean_text,
                start_sample: 0,
                end_sample: samples_len,
                confidence: None,
            }],
        });
    }

    Ok(DecodePayload {
        precision,
        text: joined_nfc,
        fragments: nfc_fragments,
    })
}

/// Adapter-dispatched wrapper around raw sherpa recognizer output normalization.
///
/// Routes all current SentencePiece adapters (`SherpaNemoCtcV1`,
/// `SherpaNemoTransducerV1`, `SherpaZipformerTransducerV1`) while providing the
/// single adapter entry point for language-specific join extensions.
pub fn normalize_sherpa_output_for_adapter(
    adapter: AdapterKind,
    raw_text: &str,
    tokens: &[String],
    timestamps_sec: &[f32],
    durations_sec: &[f32],
    samples_len: u32,
) -> Result<DecodePayload, ValidationError> {
    match adapter {
        AdapterKind::SherpaNemoCtcV1
        | AdapterKind::SherpaNemoTransducerV1
        | AdapterKind::SherpaZipformerTransducerV1 => {
            normalize_sherpa_output(raw_text, tokens, timestamps_sec, durations_sec, samples_len)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_ascii_whitespace_collapses_consistently_with_fragments() {
        let tokens = vec!["hello\u{00A0}".to_owned(), "▁world".to_owned()];
        let payload =
            normalize_sherpa_output("hello\u{00A0} world", &tokens, &[0.1, 0.4], &[], 16_000)
                .expect("normalize succeeds");
        assert_eq!(payload.precision, NativePrecision::TokenOnset);
        assert_eq!(payload.text, "hello world");

        let tab_tokens = vec!["foo\t".to_owned(), "▁bar".to_owned()];
        let tab_payload =
            normalize_sherpa_output("foo\t bar", &tab_tokens, &[0.1, 0.4], &[], 16_000)
                .expect("tab normalize succeeds");
        assert_eq!(tab_payload.precision, NativePrecision::TokenOnset);
        assert_eq!(tab_payload.text, "foo bar");
    }
}
