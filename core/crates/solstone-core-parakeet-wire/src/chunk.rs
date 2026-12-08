// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Client-side window planning and word deduplication for continuous speech intervals
//! that exceed the helper's per-call duration cap.

use crate::frame::SAMPLE_RATE;
use crate::normalize::NormalizedWord;

pub const CLIENT_DIRECT_MAX_SECONDS: usize = 290;
pub const CLIENT_DIRECT_MAX_SAMPLES: usize = CLIENT_DIRECT_MAX_SECONDS * SAMPLE_RATE as usize;
pub const CLIENT_CHUNK_WINDOW_SECONDS: usize = 240;
pub const CLIENT_CHUNK_WINDOW_SAMPLES: usize = CLIENT_CHUNK_WINDOW_SECONDS * SAMPLE_RATE as usize;
pub const CLIENT_CHUNK_OVERLAP_SECONDS: usize = 2;
pub const CLIENT_CHUNK_OVERLAP_SAMPLES: usize = CLIENT_CHUNK_OVERLAP_SECONDS * SAMPLE_RATE as usize;

/// One PCM slice window with the non-overlapping committed sample range it owns on the
/// caller's interval timeline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PcmChunk {
    pub slice_start: usize,
    pub slice_end: usize,
    pub committed_start: usize,
    pub committed_end: usize,
    pub is_last: bool,
}

/// Model input limits in 16 kHz samples. The direct limit can be higher
/// than a long-form window to preserve ordinary single-call recognition.
#[derive(Clone, Copy, Debug)]
pub struct AcousticWindows {
    direct: usize,
    window: usize,
    overlap: usize,
}

impl AcousticWindows {
    pub const PARAKEET: Self = Self {
        direct: CLIENT_DIRECT_MAX_SAMPLES,
        window: CLIENT_CHUNK_WINDOW_SAMPLES,
        overlap: CLIENT_CHUNK_OVERLAP_SAMPLES,
    };

    /// Short-window models must respect the same hard cap on every call.
    pub fn bounded(cap: usize, overlap: usize) -> Option<Self> {
        (cap > overlap).then_some(Self {
            direct: cap,
            window: cap,
            overlap,
        })
    }
}

impl PcmChunk {
    /// Restore a local span once and select the single window owning its start.
    pub fn place(
        self,
        local_start: f64,
        local_end: f64,
        total_samples: usize,
    ) -> Option<(f64, f64)> {
        let rate = f64::from(SAMPLE_RATE);
        let origin = self.slice_start as f64 / rate;
        let duration = total_samples as f64 / rate;
        let start = (local_start + origin).clamp(0.0, duration);
        let end = (local_end + origin).clamp(start, duration);
        self.owns((start * rate).round() as usize)
            .then_some((start, end))
    }

    /// Which window owns a span whose start is on the recording timeline.
    pub fn owns(&self, start_sample: usize) -> bool {
        start_sample >= self.committed_start
            && (start_sample < self.committed_end
                || (self.is_last && start_sample == self.committed_end))
    }
}

/// Partition an interval of `total_samples` 16 kHz mono samples into helper-bounded chunks.
///
/// - `0` samples yields no chunks.
/// - `<= 290 s` (`4_640_000` samples) yields a single unmodified chunk so ordinary VAD
///   intervals pass through untouched.
/// - `> 290 s` splits into `<= 240 s` windows overlapping adjacent neighbors by `2 s`,
///   assigning ownership across the overlap at its exact midpoint (`+1 s`).
#[must_use]
pub fn plan_pcm_chunks(total_samples: usize) -> Vec<PcmChunk> {
    AcousticWindows::PARAKEET.plan(total_samples)
}

impl AcousticWindows {
    /// Plan overlapping calls and disjoint owned ranges on the input timeline.
    pub fn plan(self, total_samples: usize) -> Vec<PcmChunk> {
        if total_samples == 0 {
            return Vec::new();
        }
        if total_samples <= self.direct {
            return vec![PcmChunk {
                slice_start: 0,
                slice_end: total_samples,
                committed_start: 0,
                committed_end: total_samples,
                is_last: true,
            }];
        }
        let step = self.window - self.overlap;
        let mut slices = Vec::new();
        let mut start = 0;
        while start < total_samples {
            let end = total_samples.min(start.saturating_add(self.window));
            slices.push((start, end));
            if end == total_samples {
                break;
            }
            start += step;
        }

        let count = slices.len();
        let mut chunks = Vec::with_capacity(count);
        for (idx, &(slice_start, slice_end)) in slices.iter().enumerate() {
            let committed_start = if idx == 0 {
                0
            } else {
                let prev_end = slices[idx - 1].1;
                slice_start + (prev_end - slice_start) / 2
            };
            let committed_end = if idx + 1 == count {
                total_samples
            } else {
                let next_start = slices[idx + 1].0;
                next_start + (slice_end - next_start) / 2
            };
            chunks.push(PcmChunk {
                slice_start,
                slice_end,
                committed_start,
                committed_end,
                is_last: idx + 1 == count,
            });
        }
        chunks
    }
}

/// Offset per-chunk words onto the interval timeline, keep each word owned by its chunk's
/// committed range (inclusive of `total_samples` on the final chunk so a word whose rounded
/// start falls at the interval end is preserved), clamp times to `[0.0, total_duration_s]`,
/// and join the resulting words into a transcript string.
#[must_use]
pub fn merge_chunk_words(
    total_samples: usize,
    chunk_results: &[(PcmChunk, Vec<NormalizedWord>)],
) -> (String, Vec<NormalizedWord>) {
    let mut merged = Vec::new();
    for (chunk, words) in chunk_results {
        for word in words {
            let Some((start, end)) = chunk.place(word.start, word.end, total_samples) else {
                continue;
            };
            merged.push(NormalizedWord {
                word: word.word.clone(),
                start,
                end,
                conf: word.conf,
            });
        }
    }
    merged.sort_by(|a, b| {
        a.start
            .total_cmp(&b.start)
            .then_with(|| a.end.total_cmp(&b.end))
    });
    let text = merged
        .iter()
        .map(|w| w.word.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    (text, merged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_model_limits_cover_every_sample_once() {
        assert!(AcousticWindows::bounded(0, 0).is_none());
        assert!(AcousticWindows::bounded(5, 5).is_none());
        let cap = 245_760;
        let windows = AcousticWindows::bounded(cap, 16_000).unwrap();
        for total in [0, cap, cap + 1, 5 * 60 * SAMPLE_RATE as usize] {
            let chunks = windows.plan(total);
            let mut next = 0;
            for chunk in &chunks {
                assert!(chunk.slice_end - chunk.slice_start <= cap);
                assert_eq!(chunk.committed_start, next);
                assert!(chunk.owns(next));
                assert_eq!(chunk.owns(chunk.committed_end), chunk.is_last);
                next = chunk.committed_end;
            }
            assert_eq!(next, total);
        }
    }

    #[test]
    fn empty_and_direct_intervals_stay_unmodified() {
        assert!(plan_pcm_chunks(0).is_empty());
        let direct = plan_pcm_chunks(CLIENT_DIRECT_MAX_SAMPLES);
        assert_eq!(direct.len(), 1);
        assert_eq!(
            direct[0],
            PcmChunk {
                slice_start: 0,
                slice_end: CLIENT_DIRECT_MAX_SAMPLES,
                committed_start: 0,
                committed_end: CLIENT_DIRECT_MAX_SAMPLES,
                is_last: true,
            }
        );
    }

    #[test]
    fn splits_305s_and_600s_with_midpoint_seam_and_dedups_words() {
        for seconds in [305_usize, 600_usize] {
            let total = seconds * SAMPLE_RATE as usize;
            let chunks = plan_pcm_chunks(total);
            assert!(chunks.len() >= 2);
            assert_eq!(chunks.first().unwrap().committed_start, 0);
            assert_eq!(chunks.last().unwrap().committed_end, total);
            assert!(chunks.last().unwrap().is_last);
            for pair in chunks.windows(2) {
                assert_eq!(pair[0].committed_end, pair[1].committed_start);
                assert_eq!(
                    pair[0].slice_end - pair[1].slice_start,
                    CLIENT_CHUNK_OVERLAP_SAMPLES
                );
                assert!(!pair[0].is_last);
            }
            for chunk in &chunks {
                assert!(chunk.slice_end - chunk.slice_start <= CLIENT_CHUNK_WINDOW_SAMPLES);
            }
        }

        // Deduplicate seam words and retain a final word rounding exactly to total_samples.
        let total = 305 * SAMPLE_RATE as usize;
        let chunks = plan_pcm_chunks(total);
        let seam_s = chunks[0].committed_end as f64 / f64::from(SAMPLE_RATE); // 239.0 s
        let c0_words = vec![
            NormalizedWord {
                word: "early".into(),
                start: 10.0,
                end: 10.5,
                conf: Some(0.9),
            },
            NormalizedWord {
                word: "before-seam".into(),
                start: seam_s - 0.5,
                end: seam_s - 0.1,
                conf: None,
            },
            NormalizedWord {
                word: "dup-after".into(),
                start: seam_s + 0.2,
                end: seam_s + 0.4,
                conf: Some(0.7),
            },
        ];
        let c1_origin = chunks[1].slice_start as f64 / f64::from(SAMPLE_RATE); // 238.0 s
        let c1_words = vec![
            NormalizedWord {
                word: "dup-before".into(),
                start: (seam_s - 0.5) - c1_origin,
                end: (seam_s - 0.1) - c1_origin,
                conf: Some(0.8),
            },
            NormalizedWord {
                word: "after-seam".into(),
                start: (seam_s + 0.2) - c1_origin,
                end: (seam_s + 0.4) - c1_origin,
                conf: Some(0.95),
            },
            NormalizedWord {
                word: "tail".into(),
                start: 305.0 - c1_origin,
                end: 305.0 - c1_origin,
                conf: None,
            },
        ];
        let (text, merged) =
            merge_chunk_words(total, &[(chunks[0], c0_words), (chunks[1], c1_words)]);
        assert_eq!(text, "early before-seam after-seam tail");
        assert_eq!(merged[1].conf, None);
        assert_eq!(merged[2].conf, Some(0.95));
        assert_eq!(merged[3].start, 305.0);
        for pair in merged.windows(2) {
            assert!(pair[0].start <= pair[1].start);
        }
    }
}
