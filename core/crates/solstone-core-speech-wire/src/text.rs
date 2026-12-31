// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Adapter output normalization: SentencePiece joining, structural control-token
//! stripping, checked integer-sample timestamp conversion, and cross-fragment NFC
//! normalization.

use unicode_normalization::char::canonical_combining_class;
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

fn normalize_whitespace_to_ascii_space(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch == '▁' || ch.is_whitespace() {
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_han_char(ch: char) -> bool {
    matches!(
        ch as u32,
        0x3005..=0x3007 // CJK iteration / ideographic zero (々〆〇)
            | 0x3400..=0x4DBF // CJK Unified Ideographs Extension A
            | 0x4E00..=0x9FFF // CJK Unified Ideographs
            | 0xF900..=0xFAFF // CJK Compatibility Ideographs
            | 0x20000..=0x323AF // CJK Unified Ideographs Extensions B..I
    )
}

/// Space suppression predicate for mixed Simplified Mandarin / English Zipformer
/// transducer (`SherpaZipformerTransducerV1`) output.
///
/// Mirrors `sherpa-onnx` v2.0.3 `RemoveSpaceBetweenCjk()` across all real
/// `tokens.txt` characters (including `'`, `-`, and CJK opening brackets) while
/// eliminating stray post-CJK-punctuation spaces and preserving `Han <-> Latin`,
/// `Latin <-> Latin`, and `ASCII_punct -> Han/Latin` word spacing.
fn should_suppress_zipformer_zh_en_space(prev: char, next: char) -> bool {
    let next_no_leading_space = matches!(
        next,
        '，' | '。'
            | '！'
            | '？'
            | '：'
            | '；'
            | '、'
            | ','
            | '.'
            | '!'
            | '?'
            | ':'
            | ';'
            | '\''
            | '-'
            | '（'
            | '）'
            | '【'
            | '】'
            | '《'
            | '》'
            | '「'
            | '」'
            | '『'
            | '』'
            | '“'
            | '”'
            | '‘'
            | '’'
    );
    if next_no_leading_space {
        return true;
    }
    let prev_cjk_punct_without_trailing_space = matches!(
        prev,
        '，' | '。'
            | '！'
            | '？'
            | '：'
            | '；'
            | '、'
            | '（'
            | '）'
            | '【'
            | '】'
            | '《'
            | '》'
            | '「'
            | '」'
            | '『'
            | '』'
            | '“'
            | '”'
            | '‘'
            | '’'
    );
    if prev_cjk_punct_without_trailing_space {
        return true;
    }
    is_han_char(prev) && is_han_char(next)
}

fn strip_zipformer_zh_en_spaces(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut prev_non_space: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if ch == ' ' {
            let next_non_space = chars[i + 1..].iter().copied().find(|&c| c != ' ');
            match (prev_non_space, next_non_space) {
                (Some(prev), Some(next)) if should_suppress_zipformer_zh_en_space(prev, next) => {}
                (Some(_), Some(_)) => out.push(' '),
                _ => out.push(' '),
            }
        } else {
            out.push(ch);
            prev_non_space = Some(ch);
        }
        i += 1;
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
    normalize_sherpa_output_inner(
        false,
        raw_text,
        tokens,
        timestamps_sec,
        durations_sec,
        samples_len,
    )
}

fn normalize_sherpa_output_inner(
    cjk_join: bool,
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
    let raw_parts: Vec<String> = if cjk_join {
        tokens
            .iter()
            .map(|s| normalize_whitespace_to_ascii_space(s))
            .collect()
    } else {
        tokens.iter().map(|s| s.replace('▁', " ")).collect()
    };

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
            } else if cjk_join {
                // `sherpa-onnx` `RemoveSpaceBetweenCjk` strips any single space
                // immediately before `<` (ASCII punctuation), so a bare control
                // tag like `<unk>` cancels an inherited pending space.
                pending_space = false;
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
        let mut trailing_space = false;
        if cjk_join {
            if cleaned.ends_with(' ') {
                trailing_space = true;
                cleaned = cleaned.trim_end_matches(' ').to_owned();
            }
            if cleaned.contains(' ') {
                let had_leading = cleaned.starts_with(' ');
                let stripped = strip_zipformer_zh_en_spaces(cleaned.trim_start_matches(' '));
                cleaned = if had_leading {
                    let mut with_sp = String::with_capacity(stripped.len() + 1);
                    with_sp.push(' ');
                    with_sp.push_str(&stripped);
                    with_sp
                } else {
                    stripped
                };
            }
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
        if cjk_join && cleaned.starts_with(' ') {
            let prev_ch = fragments.last().and_then(|f| f.join.chars().last());
            let next_ch = cleaned.trim_start_matches(' ').chars().next();
            if let (Some(prev), Some(next)) = (prev_ch, next_ch)
                && should_suppress_zipformer_zh_en_space(prev, next)
            {
                cleaned = cleaned.trim_start_matches(' ').to_owned();
            }
        }
        if cleaned.trim().is_empty() {
            if trailing_space {
                pending_space = true;
            }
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
        if trailing_space {
            pending_space = true;
        }
    }

    let cleaned_text = if cjk_join {
        let normalized_raw = collapse_whitespace(&strip_control_tokens(
            &normalize_whitespace_to_ascii_space(raw_text),
        ));
        strip_zipformer_zh_en_spaces(&normalized_raw)
    } else {
        collapse_whitespace(&strip_control_tokens(&raw_text.replace('▁', " ")))
    };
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
            suppression: None,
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
            suppression: None,
        });
    }

    let precision = if durations_sec.is_empty() {
        NativePrecision::TokenOnset
    } else {
        NativePrecision::TokenInterval
    };

    // Normalize fragments to Unicode NFC using starter-bounded UAX #15 merging:
    // already-NFC boundaries keep zero-diff fragment counts while multi-mark
    // combining cascades (e.g. ["က", "\u{103A}", "\u{103A}", "\u{1037}"]) and
    // non-starter-bridged triples (e.g. ["i", "\u{0329}", "\u{0306}"]) merge
    // cleanly back to their preceding starter so `concat(fragments)` is always NFC.
    let mut nfc_fragments: Vec<DecodedFragment> = Vec::with_capacity(fragments.len());
    for mut frag in fragments {
        if !is_nfc(&frag.join) {
            frag.join = frag.join.nfc().collect();
        }
        nfc_fragments.push(frag);
        loop {
            let cur_idx = nfc_fragments.len() - 1;
            if cur_idx == 0 {
                break;
            }
            let starts_non_ascii = nfc_fragments[cur_idx]
                .join
                .chars()
                .next()
                .is_some_and(|first| !first.is_ascii());
            if !starts_non_ascii {
                break;
            }
            // Scan back over trailing non-starter-only fragments to the preceding starter.
            let mut start_idx = cur_idx - 1;
            while start_idx > 0
                && nfc_fragments[start_idx]
                    .join
                    .chars()
                    .all(|ch| canonical_combining_class(ch) > 0)
            {
                start_idx -= 1;
            }
            let total_len: usize = nfc_fragments[start_idx..]
                .iter()
                .map(|f| f.join.len())
                .sum();
            let mut combined = String::with_capacity(total_len);
            for f in &nfc_fragments[start_idx..] {
                combined.push_str(&f.join);
            }
            if is_nfc(&combined) {
                break;
            }
            let merged_join: String = combined.nfc().collect();
            let first_start = nfc_fragments[start_idx].start_sample;
            let merged_end = if precision == NativePrecision::TokenInterval {
                nfc_fragments[start_idx..]
                    .iter()
                    .map(|f| f.end_sample)
                    .max()
                    .unwrap_or(first_start)
            } else {
                first_start
            };
            let merged_conf = nfc_fragments[start_idx..]
                .iter()
                .try_fold(f32::INFINITY, |acc, f| f.confidence.map(|c| acc.min(c)));
            nfc_fragments.truncate(start_idx + 1);
            let target = &mut nfc_fragments[start_idx];
            target.join = merged_join;
            target.end_sample = merged_end;
            target.confidence = merged_conf;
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
            suppression: None,
        });
    }

    Ok(DecodePayload {
        precision,
        text: joined_nfc,
        fragments: nfc_fragments,
        suppression: None,
    })
}

/// Adapter-dispatched wrapper around raw sherpa recognizer output normalization.
///
/// Routes SentencePiece adapters (`SherpaNemoCtcV1`, `SherpaNemoTransducerV1`,
/// `SherpaOmnilingualCtcV1`) through standard SentencePiece space joining and
/// `SherpaZipformerTransducerV1` through mixed Mandarin/English CJK joining
/// matching `sherpa-onnx` v2.0.3 `RemoveSpaceBetweenCjk()` while preserving
/// native 40 ms `TokenOnset` timestamps.
pub fn normalize_sherpa_output_for_adapter(
    adapter: AdapterKind,
    raw_text: &str,
    tokens: &[String],
    timestamps_sec: &[f32],
    durations_sec: &[f32],
    samples_len: u32,
) -> Result<DecodePayload, ValidationError> {
    match adapter {
        AdapterKind::SherpaCohereV1 => {
            if tokens.join(" ") != raw_text
                || tokens.len() != durations_sec.len()
                || tokens.len() != timestamps_sec.len()
                || !is_nfc(raw_text)
            {
                return Err(ValidationError::new("incomplete word alignment"));
            }
            let mut fragments = Vec::with_capacity(tokens.len());
            let mut previous = 0;
            for (i, word) in tokens.iter().enumerate() {
                let start = timestamps_sec[i];
                let duration = durations_sec[i];
                if word.trim().is_empty()
                    || word.trim() != word
                    || !start.is_finite()
                    || !duration.is_finite()
                    || start < 0.0
                    || duration <= 0.0
                {
                    return Err(ValidationError::new("invalid aligned word"));
                }
                let start_sample = (start * SAMPLE_RATE as f32).round() as u32;
                let end_sample =
                    start_sample.saturating_add((duration * SAMPLE_RATE as f32).round() as u32);
                if start_sample < previous || end_sample <= start_sample || end_sample > samples_len
                {
                    return Err(ValidationError::new("invalid word interval"));
                }
                fragments.push(DecodedFragment {
                    join: if i == 0 {
                        word.clone()
                    } else {
                        format!(" {word}")
                    },
                    start_sample,
                    end_sample,
                    confidence: None,
                });
                previous = end_sample;
            }
            Ok(DecodePayload {
                precision: NativePrecision::WordInterval,
                text: raw_text.to_owned(),
                fragments,
                suppression: None,
            })
        }
        AdapterKind::SherpaNemoCtcV1
        | AdapterKind::SherpaNemoTransducerV1
        | AdapterKind::SherpaOmnilingualCtcV1 => normalize_sherpa_output_inner(
            false,
            raw_text,
            tokens,
            timestamps_sec,
            durations_sec,
            samples_len,
        ),
        AdapterKind::SherpaZipformerTransducerV1 => normalize_sherpa_output_inner(
            true,
            raw_text,
            tokens,
            timestamps_sec,
            durations_sec,
            samples_len,
        ),
    }
}

#[cfg(test)]
mod zipformer_zh_en_tests {
    use super::*;
    use crate::protocol::validate_decode_payload;

    fn toks(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    fn grid_40ms(n: usize) -> Vec<f32> {
        (0..n).map(|i| (i as f32 + 1.0) * 0.04).collect()
    }

    #[test]
    fn mixed_mandarin_english_and_clock_preserves_40ms_token_onset() {
        // Real sherpa-onnx SymbolTable converts leading '▁' to ' ' and
        // RemoveSpaceBetweenCjk leaves stray space after full-width comma.
        let tokens = toks(&[
            " 明", " 天", " 上", " 午", " 九", " 点", " 二", " 十", " 五", " ，", " 在", " East",
            " Bay", " 检", " 查", " p", "H", " 值", " 。",
        ]);
        let ts = grid_40ms(tokens.len());
        let raw_text = " 明天上午九点二十五， 在 East Bay 检查 pH 值。";
        let payload = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaZipformerTransducerV1,
            raw_text,
            &tokens,
            &ts,
            &[],
            32_000,
        )
        .expect("normalize succeeds");
        validate_decode_payload(&payload, 32_000).expect("payload valid");
        assert_eq!(payload.precision, NativePrecision::TokenOnset);
        assert_eq!(payload.text, "明天上午九点二十五，在 East Bay 检查 pH 值。");
        assert_eq!(payload.fragments.len(), tokens.len());
        // Native 40 ms Zipformer onset grid -> 640-sample steps.
        assert_eq!(payload.fragments[0].start_sample, 640);
        assert_eq!(payload.fragments[1].start_sample, 1280);
        assert_eq!(
            payload.fragments[0].end_sample,
            payload.fragments[0].start_sample
        );

        // Same input using raw SentencePiece '▁' tokens and raw concat text matches identically.
        let sp_tokens = toks(&[
            "▁明", "▁天", "▁上", "▁午", "▁九", "▁点", "▁二", "▁十", "▁五", "▁，", "▁在", "▁East",
            "▁Bay", "▁检", "▁查", "▁p", "H", "▁值", "▁。",
        ]);
        let sp_raw = sp_tokens.join("");
        let sp_payload = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaZipformerTransducerV1,
            &sp_raw,
            &sp_tokens,
            &ts,
            &[],
            32_000,
        )
        .expect("sp normalize succeeds");
        assert_eq!(sp_payload, payload);
    }

    #[test]
    fn sherpa_remove_space_between_cjk_edge_cases_stay_token_onset() {
        // 1. Bare '▁' (" ") before apostrophe, hyphen, Han double-space, CJK opening brackets,
        //    and bare <unk> + continuation subword (matching sherpa-onnx v2.0.3 text-utils.cc).
        let cases: &[(&[&str], &str, &str)] = &[
            (
                &[" don", " ", "'", "t", " stop"],
                " don't stop",
                "don't stop",
            ),
            (
                &[" co", " ", "-", "op", " 模", " 式"],
                " co-op 模式",
                "co-op 模式",
            ),
            (
                &[" 你", " （", " 测", " 试", " ）", " 好"],
                " 你（测试）好",
                "你（测试）好",
            ),
            (
                &[" Py", " ", "<unk>", "Torch", " 模", " 型"],
                " Py<unk>Torch 模型",
                "PyTorch 模型",
            ),
            (
                &[" Py", " ", "<unk>", " Torch"],
                " Py<unk> Torch",
                "Py Torch",
            ),
            (&[" 烘", " ", " 食", " 物"], " 烘  食物", "烘食物"),
            (&[" 咖", " ", " ，", " 味"], " 咖 ， 味", "咖，味"),
            (
                &[" 氢", " ，", " p", "H", " 值", " ,", " 稳", " 定"],
                " 氢， pH 值, 稳定",
                "氢，pH 值, 稳定",
            ),
            (
                &[" doc", "ker", " con", "tainer", " v", "2"],
                " docker container v2",
                "docker container v2",
            ),
        ];
        for (raw_toks, raw_text, expected) in cases {
            let tokens = toks(raw_toks);
            let ts = grid_40ms(tokens.len());
            let payload = normalize_sherpa_output_for_adapter(
                AdapterKind::SherpaZipformerTransducerV1,
                raw_text,
                &tokens,
                &ts,
                &[],
                32_000,
            )
            .unwrap_or_else(|e| panic!("case {expected:?} failed: {e}"));
            validate_decode_payload(&payload, 32_000).expect("valid payload");
            assert_eq!(
                payload.precision,
                NativePrecision::TokenOnset,
                "case {expected:?} downgraded to WindowOnly"
            );
            assert_eq!(payload.text, *expected);
        }
    }

    #[test]
    fn mismatch_returns_window_only_while_silence_stays_empty_token_onset() {
        // Content mismatch -> WindowOnly (speech_worker.rs rejects fail-closed for transducers).
        let mismatch = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaZipformerTransducerV1,
            "世界",
            &toks(&[" 你", " 好"]),
            &[0.04, 0.08],
            &[],
            16_000,
        )
        .expect("mismatch produces WindowOnly payload");
        assert_eq!(mismatch.precision, NativePrecision::WindowOnly);

        // Empty tokens with non-empty raw_text -> WindowOnly.
        let empty_toks = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaZipformerTransducerV1,
            "你好",
            &[],
            &[],
            &[],
            16_000,
        )
        .expect("empty tokens with text produces WindowOnly");
        assert_eq!(empty_toks.precision, NativePrecision::WindowOnly);

        // Pure silence (empty raw_text + empty tokens) -> empty TokenOnset.
        let silence = normalize_sherpa_output_for_adapter(
            AdapterKind::SherpaZipformerTransducerV1,
            "",
            &[],
            &[],
            &[],
            48_000,
        )
        .expect("silence valid");
        assert_eq!(silence.precision, NativePrecision::TokenOnset);
        assert!(silence.text.is_empty());
        assert!(silence.fragments.is_empty());
    }

    #[test]
    fn non_zipformer_adapters_keep_sentencepiece_behavior_unchanged() {
        let tokens = toks(&["▁สวัสดี", "▁", "▁f", "er", "n"]);
        let ts = grid_40ms(tokens.len());
        let raw = "▁สวัสดี▁▁fern";
        let base = normalize_sherpa_output(raw, &tokens, &ts, &[], 32_000).unwrap();
        for adapter in [
            AdapterKind::SherpaNemoCtcV1,
            AdapterKind::SherpaNemoTransducerV1,
            AdapterKind::SherpaOmnilingualCtcV1,
        ] {
            let out = normalize_sherpa_output_for_adapter(adapter, raw, &tokens, &ts, &[], 32_000)
                .unwrap();
            assert_eq!(
                out, base,
                "adapter {adapter:?} must match normalize_sherpa_output"
            );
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
