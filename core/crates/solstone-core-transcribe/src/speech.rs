// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Speech evidence on the recognizer input timeline, before recording placement.

use solstone_core_observe_audio::AudioReduction;
use unicode_segmentation::UnicodeSegmentation;

pub(crate) use solstone_core_speaker_id::writer::Precision;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpeechSpan {
    /// Verbatim join fragment. Spaces belong to the recognizer adapter.
    pub(crate) text: String,
    pub(crate) start: f64,
    pub(crate) end: f64,
    pub(crate) probability: Option<f64>,
    pub(crate) precision: Precision,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Recognition {
    pub(crate) spans: Vec<SpeechSpan>,
    pub(crate) text: String,
}

/// Metadata retained in transcript headers for this backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModelInfo {
    pub(crate) model: String,
    pub(crate) device: String,
    pub(crate) compute_type: String,
}

/// Decode one retained interval. A failed window discards the entire interval.
#[cfg(any(target_os = "linux", windows, all(test, target_os = "macos")))]
pub(crate) fn recognize_windows<E>(
    pcm: &[f32],
    policy: solstone_core_parakeet_wire::chunk::AcousticWindows,
    mut decode: impl FnMut(&[f32]) -> Result<Recognition, E>,
) -> Result<Recognition, E> {
    let windows = policy.plan(pcm.len());
    if windows.len() == 1 {
        return decode(pcm);
    }
    let mut spans = Vec::new();
    for window in windows {
        let recognition = decode(&pcm[window.slice_start..window.slice_end])?;
        for mut span in recognition.spans {
            if let Some((start, end)) = window.place(span.start, span.end, pcm.len()) {
                span.start = start;
                span.end = end;
                spans.push(span);
            }
        }
    }
    spans.sort_by(|a, b| {
        a.start
            .total_cmp(&b.start)
            .then_with(|| a.end.total_cmp(&b.end))
    });
    let text = spans
        .iter()
        .map(|s| s.text.as_str())
        .collect::<String>()
        .trim()
        .to_owned();
    Ok(Recognition { spans, text })
}

const PAUSE_SECONDS: f64 = 0.8;
const MAX_STATEMENT_GRAPHEMES: usize = 80;

/// State shared by the in-memory and streaming statement builders. Only the final
/// extended grapheme is carried across recognizer fragments.
#[derive(Default)]
pub(crate) struct StatementBoundary {
    last_cluster: String,
    graphemes: usize,
    previous_end: f64,
    last_precision: Option<Precision>,
    ended: bool,
    uses_pause: bool,
}

fn uses_pause(c: char) -> bool {
    matches!(c as u32, 0x0900..=0x097f | 0x0c00..=0x0c7f | 0x0e00..=0x0e7f |
        0x1000..=0x109f | 0xa9e0..=0xa9ff | 0xaa60..=0xaa7f |
        0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x323af)
}

impl StatementBoundary {
    /// Return true when this fragment starts the next statement. Pause decisions
    /// use original-recording seconds even while downstream embeddings need PCM
    /// coordinates from before silence reduction.
    pub(crate) fn observe(&mut self, span: &SpeechSpan, mapping: Option<&AudioReduction>) -> bool {
        let start = mapping.map_or(span.start, |m| m.restore_timestamp(span.start));
        let end = mapping.map_or(span.end, |m| {
            if span.start == span.end {
                m.restore_timestamp(span.end)
            } else {
                m.restore_end_timestamp(span.end)
            }
        });
        let pause_aware = span.precision == Precision::Token || span.text.chars().any(uses_pause);
        let prev_len = self.last_cluster.len();
        let mut joined = std::mem::take(&mut self.last_cluster);
        joined.push_str(&span.text);
        let mut cluster_count: usize = 0;
        let mut boundary = false;
        let mut tail = "";
        for (offset, cluster) in joined.grapheme_indices(true) {
            boundary |= offset == prev_len;
            cluster_count += 1;
            tail = cluster;
        }
        let should_break = self.last_precision.is_some_and(|previous| {
            previous != span.precision
                || previous == Precision::Segment
                || (boundary
                    && (self.ended
                        || ((pause_aware || self.uses_pause)
                            && (start - self.previous_end >= PAUSE_SECONDS
                                || self.graphemes >= MAX_STATEMENT_GRAPHEMES))))
        });
        self.graphemes = if should_break {
            span.text.graphemes(true).count()
        } else {
            self.graphemes + cluster_count.saturating_sub(usize::from(prev_len > 0))
        };
        self.last_cluster = tail.to_owned();
        self.previous_end = end;
        self.last_precision = Some(span.precision);
        self.uses_pause = pause_aware || (!should_break && self.uses_pause);
        self.ended = span.text.trim_end().ends_with(['.', '?', '!'])
            || span
                .text
                .trim_end()
                .trim_end_matches(['”', '’', '」', '』', '）'])
                .ends_with(['。', '！', '？', '।', '॥', '။']);
        should_break
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fragment(text: &str, start: f64) -> SpeechSpan {
        SpeechSpan {
            text: text.to_owned(),
            start,
            end: start + 0.1,
            probability: None,
            precision: Precision::Token,
        }
    }

    #[cfg(any(target_os = "linux", windows, target_os = "macos"))]
    #[test]
    fn continuous_audio_respects_each_call_limit_and_discards_a_failed_prefix() {
        use solstone_core_parakeet_wire::{SAMPLE_RATE, chunk::AcousticWindows};
        let cap = 15 * SAMPLE_RATE as usize;
        let audio = vec![0.1; 300 * SAMPLE_RATE as usize];
        let policy = AcousticWindows::bounded(cap, SAMPLE_RATE as usize).unwrap();
        let plan = policy.plan(audio.len());
        let mut calls = 0;
        let result = recognize_windows(&audio, policy, |pcm| {
            let window = plan[calls];
            calls += 1;
            assert!(pcm.len() <= cap);
            let mut spans = Vec::new();
            for second in 0..300 {
                let sample = second * SAMPLE_RATE as usize;
                if (window.slice_start..window.slice_end).contains(&sample) {
                    let relative = (sample - window.slice_start) as f64 / f64::from(SAMPLE_RATE);
                    spans.push(fragment(&format!(" {second}"), relative));
                }
            }
            Ok::<_, ()>(Recognition {
                text: String::new(),
                spans,
            })
        })
        .unwrap();
        assert_eq!(result.spans.len(), 300);
        for (second, span) in result.spans.into_iter().enumerate() {
            assert_eq!(
                (span.text, span.start),
                (format!(" {second}"), second as f64)
            );
        }
        let mut calls = 0;
        let error = recognize_windows(&audio, policy, |_| {
            calls += 1;
            if calls == 2 {
                return Err("second call failed");
            }
            Ok(Recognition {
                spans: vec![fragment("partial", 0.1)],
                text: "partial".into(),
            })
        })
        .unwrap_err();
        assert_eq!((calls, error), (2, "second call failed"));
    }

    #[test]
    fn native_sentence_endings_pauses_and_graphemes() {
        for ender in ["。", "？", "！", "।", "॥", "။"] {
            let mut state = StatementBoundary::default();
            assert!(!state.observe(&fragment(&format!("音{ender}"), 0.0), None));
            assert!(state.observe(&fragment("声", 0.2), None));
        }
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&fragment("ก", 0.0), None));
        assert!(!state.observe(&fragment("ิ", 2.0), None));
        assert!(state.observe(&fragment("น", 4.0), None));
        let mut state = StatementBoundary::default();
        assert!(!state.observe(&fragment(&"中".repeat(80), 0.0), None));
        assert!(state.observe(&fragment("文", 0.1), None));
        let mut state = StatementBoundary::default();
        let word = |text, start| SpeechSpan {
            precision: Precision::Word,
            ..fragment(text, start)
        };
        assert!(!state.observe(&word(" long", 0.0), None));
        assert!(!state.observe(&word(" pause", 5.0), None));
    }
}
