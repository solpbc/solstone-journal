// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Normalizes `parakeet_capi_transcribe_pcm_batch_json` single-clip output into the
//! `verbose_json`-compatible document expected by `solstone-core-transcribe`.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NormalizedWord {
    pub word: String,
    pub start: f64,
    pub end: f64,
    pub conf: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NormalizedTranscript {
    pub text: String,
    pub frame_sec: f64,
    pub duration: f64,
    pub words: Vec<NormalizedWord>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NormalizeError {
    InvalidDuration,
    InvalidJson,
    ExpectedSingleElementArray { actual: Option<usize> },
    ClipNotObject,
    InvalidFrameSec,
    InvalidTextType,
    MissingWords,
    TextWithoutTimings,
    WordNotObject { index: usize },
    MissingWordKey { index: usize },
    BlankWord { index: usize },
    InvalidTiming { index: usize, field: &'static str },
    InvertedTiming { index: usize },
    InvalidConfidence { index: usize },
}

impl fmt::Display for NormalizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Diagnostics never include transcript text values.
        match self {
            Self::InvalidDuration => f.write_str("invalid audio duration"),
            Self::InvalidJson => f.write_str("C API returned malformed JSON"),
            Self::ExpectedSingleElementArray { actual: Some(n) } => {
                write!(f, "C API returned {n} batch elements (expected 1)")
            }
            Self::ExpectedSingleElementArray { actual: None } => {
                f.write_str("C API batch response was not a JSON array")
            }
            Self::ClipNotObject => f.write_str("C API batch element was not a JSON object"),
            Self::InvalidFrameSec => f.write_str("C API frame_sec was missing or invalid"),
            Self::InvalidTextType => f.write_str("C API text field had invalid type"),
            Self::MissingWords => f.write_str("C API response missing words array"),
            Self::TextWithoutTimings => f.write_str("C API returned text with empty words array"),
            Self::WordNotObject { index } => write!(f, "word[{index}] was not a JSON object"),
            Self::MissingWordKey { index } => write!(f, "word[{index}] missing key 'w'"),
            Self::BlankWord { index } => write!(f, "word[{index}] was blank"),
            Self::InvalidTiming { index, field } => {
                write!(
                    f,
                    "word[{index}].{field} was missing, negative, or non-finite"
                )
            }
            Self::InvertedTiming { index } => {
                write!(f, "word[{index}].end was earlier than start")
            }
            Self::InvalidConfidence { index } => {
                write!(
                    f,
                    "word[{index}].conf was present and non-null but not a finite number"
                )
            }
        }
    }
}

impl std::error::Error for NormalizeError {}

/// Parse a 1-clip JSON array from `parakeet_capi_transcribe_pcm_batch_json`, renaming `"w"` to
/// `"word"`, dropping `"tokens"`, attaching `audio_duration_sec`, and preserving absent or
/// explicit `null` `conf` as `None`.
pub fn normalize_capi_batch_json(
    raw: &str,
    audio_duration_sec: f64,
) -> Result<NormalizedTranscript, NormalizeError> {
    if !audio_duration_sec.is_finite() || audio_duration_sec < 0.0 {
        return Err(NormalizeError::InvalidDuration);
    }
    let root: Value = serde_json::from_str(raw).map_err(|_| NormalizeError::InvalidJson)?;
    let items = root
        .as_array()
        .ok_or(NormalizeError::ExpectedSingleElementArray { actual: None })?;
    if items.len() != 1 {
        return Err(NormalizeError::ExpectedSingleElementArray {
            actual: Some(items.len()),
        });
    }
    let clip = items[0].as_object().ok_or(NormalizeError::ClipNotObject)?;
    let frame_sec = match clip.get("frame_sec") {
        Some(value) => value
            .as_f64()
            .filter(|v| v.is_finite() && *v > 0.0)
            .ok_or(NormalizeError::InvalidFrameSec)?,
        None => 0.08,
    };
    let text = match clip.get("text") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.trim().to_owned(),
        Some(_) => return Err(NormalizeError::InvalidTextType),
    };
    let raw_words = clip
        .get("words")
        .and_then(Value::as_array)
        .ok_or(NormalizeError::MissingWords)?;
    if raw_words.is_empty() {
        if text.is_empty() {
            return Ok(NormalizedTranscript {
                text,
                frame_sec,
                duration: audio_duration_sec,
                words: Vec::new(),
            });
        }
        return Err(NormalizeError::TextWithoutTimings);
    }

    let mut words = Vec::with_capacity(raw_words.len());
    for (index, item) in raw_words.iter().enumerate() {
        let obj = item
            .as_object()
            .ok_or(NormalizeError::WordNotObject { index })?;
        let word = parse_capi_word(index, obj)?;
        // A standalone word boundary can produce a timed "" between words.
        // It has no speech text to publish, but its metadata must still be valid.
        if !word.word.is_empty() {
            words.push(word);
        }
    }
    if words.is_empty() {
        return Err(NormalizeError::BlankWord { index: 0 });
    }
    Ok(NormalizedTranscript {
        text,
        frame_sec,
        duration: audio_duration_sec,
        words,
    })
}

fn parse_capi_word(
    index: usize,
    obj: &Map<String, Value>,
) -> Result<NormalizedWord, NormalizeError> {
    let raw_token = obj
        .get("w")
        .and_then(Value::as_str)
        .ok_or(NormalizeError::MissingWordKey { index })?;
    let token = raw_token.trim();
    if token.is_empty() && !raw_token.is_empty() {
        return Err(NormalizeError::BlankWord { index });
    }
    let start = non_negative_finite(obj, index, "start")?;
    let end = non_negative_finite(obj, index, "end")?;
    if end < start {
        return Err(NormalizeError::InvertedTiming { index });
    }
    let conf = match obj.get("conf") {
        None | Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_f64()
                .filter(|v| v.is_finite())
                .ok_or(NormalizeError::InvalidConfidence { index })?,
        ),
    };
    Ok(NormalizedWord {
        word: token.to_owned(),
        start,
        end,
        conf,
    })
}

fn non_negative_finite(
    obj: &Map<String, Value>,
    index: usize,
    field: &'static str,
) -> Result<f64, NormalizeError> {
    obj.get(field)
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite() && *v >= 0.0)
        .ok_or(NormalizeError::InvalidTiming { index, field })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_batch_json_strips_tokens_and_preserves_null_conf() {
        let raw = r#"[{
            "text": " hello world ",
            "frame_sec": 0.08,
            "words": [
                {"w": "hello", "start": 0.1, "end": 0.4, "conf": 0.92},
                {"w": "world", "start": 0.5, "end": 0.9, "conf": null},
                {"w": "again", "start": 1.0, "end": 1.2}
            ],
            "tokens": [{"id": 1, "t": 0.1, "conf": 0.92}]
        }]"#;
        let out = normalize_capi_batch_json(raw, 1.5).unwrap();
        assert_eq!(out.text, "hello world");
        assert_eq!(out.frame_sec, 0.08);
        assert_eq!(out.duration, 1.5);
        assert_eq!(out.words.len(), 3);
        assert_eq!(out.words[0].word, "hello");
        assert_eq!(out.words[0].conf, Some(0.92));
        assert_eq!(out.words[1].conf, None);
        assert_eq!(out.words[2].conf, None);

        let serialized = serde_json::to_string(&out).unwrap();
        assert!(!serialized.contains("\"tokens\""));
        assert!(serialized.contains("\"word\":\"hello\""));
    }

    #[test]
    fn empty_words_with_empty_text_is_valid_nonempty_is_rejected_without_leaking_text() {
        let empty = normalize_capi_batch_json(r#"[{"text":"","words":[]}]"#, 0.5).unwrap();
        assert!(empty.words.is_empty());
        assert!(empty.text.is_empty());

        let err = normalize_capi_batch_json(r#"[{"text":"SECRET_SENTINEL_TEXT","words":[]}]"#, 0.5)
            .unwrap_err();
        assert_eq!(err, NormalizeError::TextWithoutTimings);
        assert!(!err.to_string().contains("SECRET_SENTINEL_TEXT"));

        let bad_json = normalize_capi_batch_json("SECRET_SENTINEL_BROKEN {", 0.5).unwrap_err();
        assert_eq!(bad_json, NormalizeError::InvalidJson);
        assert!(!bad_json.to_string().contains("SECRET_SENTINEL"));
    }

    #[test]
    fn empty_word_boundary_keeps_the_surrounding_words_and_their_timings() {
        let raw = r#"[{"text":"one  two","frame_sec":0.04,"words":[
            {"w":"one","start":0.0,"end":0.4,"conf":null},
            {"w":"","start":0.4,"end":0.8,"conf":1.0},
            {"w":"two","start":0.8,"end":0.8,"conf":0.75}
        ]}]"#;
        let out = normalize_capi_batch_json(raw, 1.2).unwrap();
        assert_eq!(out.text, "one  two");
        assert_eq!((out.frame_sec, out.duration), (0.04, 1.2));
        let words: Vec<_> = out
            .words
            .iter()
            .map(|w| (w.word.as_str(), w.start, w.end, w.conf))
            .collect();
        assert_eq!(
            words,
            [("one", 0.0, 0.4, None), ("two", 0.8, 0.8, Some(0.75))]
        );
    }

    #[test]
    fn empty_boundaries_do_not_hide_invalid_rows_or_replace_all_words() {
        use NormalizeError::*;
        for (row, error) in [
            (r#"{"w":"","start":2,"end":1}"#, InvertedTiming { index: 1 }),
            (
                r#"{"w":"","start":1,"end":2,"conf":false}"#,
                InvalidConfidence { index: 1 },
            ),
            (r#"{"w":" ","start":1,"end":2}"#, BlankWord { index: 1 }),
            (
                r#"{"w":null,"start":1,"end":2}"#,
                MissingWordKey { index: 1 },
            ),
            (r#"{"start":1,"end":2}"#, MissingWordKey { index: 1 }),
        ] {
            let raw = format!(r#"[{{"words":[{{"w":"one","start":0,"end":1}},{row}]}}]"#);
            assert_eq!(normalize_capi_batch_json(&raw, 2.0).unwrap_err(), error);
        }
        let raw = r#"[{"text":"one","words":[{"w":"","start":0,"end":1}]}]"#;
        assert_eq!(
            normalize_capi_batch_json(raw, 1.0).unwrap_err(),
            BlankWord { index: 0 }
        );
    }

    #[test]
    fn rejects_invalid_shapes_timings_and_confidence() {
        assert_eq!(
            normalize_capi_batch_json("[]", 1.0).unwrap_err(),
            NormalizeError::ExpectedSingleElementArray { actual: Some(0) }
        );
        assert_eq!(
            normalize_capi_batch_json(r#"[{"words":[]},{"words":[]}]"#, 1.0).unwrap_err(),
            NormalizeError::ExpectedSingleElementArray { actual: Some(2) }
        );
        assert_eq!(
            normalize_capi_batch_json(r#"{"words":[]}"#, 1.0).unwrap_err(),
            NormalizeError::ExpectedSingleElementArray { actual: None }
        );
        assert_eq!(
            normalize_capi_batch_json(
                r#"[{"text":"a","words":[{"w":"a","start":-0.1,"end":0.2}]}]"#,
                1.0
            )
            .unwrap_err(),
            NormalizeError::InvalidTiming {
                index: 0,
                field: "start"
            }
        );
        assert_eq!(
            normalize_capi_batch_json(
                r#"[{"text":"a","words":[{"w":"a","start":0.5,"end":0.2}]}]"#,
                1.0
            )
            .unwrap_err(),
            NormalizeError::InvertedTiming { index: 0 }
        );
        assert_eq!(
            normalize_capi_batch_json(
                r#"[{"text":"a","words":[{"w":"a","start":0.1,"end":0.2,"conf":"high"}]}]"#,
                1.0
            )
            .unwrap_err(),
            NormalizeError::InvalidConfidence { index: 0 }
        );
        assert_eq!(
            normalize_capi_batch_json(
                r#"[{"text":"a","words":[{"w":"   ","start":0.1,"end":0.2}]}]"#,
                1.0
            )
            .unwrap_err(),
            NormalizeError::BlankWord { index: 0 }
        );
        assert_eq!(
            normalize_capi_batch_json(r#"[{"text":"","words":[]}]"#, f64::NAN).unwrap_err(),
            NormalizeError::InvalidDuration
        );
    }
}
