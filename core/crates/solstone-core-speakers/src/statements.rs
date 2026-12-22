// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ops::Range;

use crate::{FeatureMatrix, SpeakerFeatureError, compute_wespeaker_filterbank_cmn};

/// The shortest statement worth embedding. Deliberately distinct from
/// `diarization::MIN_INTERVAL_S`, which is 0.5.
const MIN_STATEMENT_DURATION_S: f64 = 0.3;

/// The fewest samples a statement may hold at this rate.
pub fn min_statement_samples(sample_rate_hz: u32) -> usize {
    (MIN_STATEMENT_DURATION_S * f64::from(sample_rate_hz)) as usize
}

/// The samples of a statement worth embedding, or `None` when it is too short.
///
/// Everything that embeds a statement, or predicts which statements will be
/// embedded, asks here, so the answers cannot differ. The bounds are clamped to
/// the audio and must then be at least 0.3 seconds apart.
/// Sample coordinates are truncated: rounding them would admit a span the
/// duration refuses. Truncation can still leave one sample too few, so the
/// sample count is checked as well.
pub fn statement_sample_range(
    start_s: f64,
    end_s: f64,
    audio_samples: usize,
    sample_rate_hz: u32,
) -> Option<Range<usize>> {
    if !start_s.is_finite() || !end_s.is_finite() || sample_rate_hz == 0 {
        return None;
    }
    let rate = f64::from(sample_rate_hz);
    let audio_duration_s = audio_samples as f64 / rate;
    let start_s = start_s.clamp(0.0, audio_duration_s);
    let end_s = end_s.clamp(0.0, audio_duration_s);
    if end_s - start_s < MIN_STATEMENT_DURATION_S {
        return None;
    }
    let start = ((start_s * rate) as usize).min(audio_samples);
    let end = ((end_s * rate) as usize).min(audio_samples);
    (start < end && end - start >= min_statement_samples(sample_rate_hz)).then_some(start..end)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatementSpan {
    pub statement_id: i64,
    pub start_s: Option<f64>,
    pub end_s: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AdmittedStatement {
    pub statement_id: i64,
    pub features: FeatureMatrix,
    pub duration_s: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StatementAdmissionResult {
    pub admitted: Vec<AdmittedStatement>,
    pub skipped_count: usize,
}

pub fn admit_statement_features(
    audio: &[f32],
    sample_rate_hz: u32,
    spans: &[StatementSpan],
) -> Result<StatementAdmissionResult, SpeakerFeatureError> {
    let mut admitted = Vec::new();
    for span in spans {
        let (Some(start_s), Some(end_s)) = (span.start_s, span.end_s) else {
            continue;
        };
        let Some(range) = statement_sample_range(start_s, end_s, audio.len(), sample_rate_hz)
        else {
            continue;
        };
        let duration_s = range.len() as f64 / f64::from(sample_rate_hz);

        let features = compute_wespeaker_filterbank_cmn(&audio[range], sample_rate_hz)?;
        if features.frames() == 0 {
            continue;
        }

        admitted.push(AdmittedStatement {
            statement_id: span.statement_id,
            features,
            duration_s,
        });
    }

    Ok(StatementAdmissionResult {
        skipped_count: spans.len() - admitted.len(),
        admitted,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn audio(seconds: f64) -> Vec<f32> {
        let samples = (seconds * 16_000.0) as usize;
        (0..samples).map(|idx| (idx as f32 * 0.001).sin()).collect()
    }

    fn span(statement_id: i64, start_s: Option<f64>, end_s: Option<f64>) -> StatementSpan {
        StatementSpan {
            statement_id,
            start_s,
            end_s,
        }
    }

    #[test]
    fn statement_range_is_refused_just_under_the_minimum_and_kept_at_it() {
        let range = |start_s, end_s| statement_sample_range(start_s, end_s, 32_000, 16_000);

        assert_eq!(range(0.0, 0.3_f64.next_down()), None);
        assert_eq!(range(0.0, 0.3), Some(0..4_800));
        assert_eq!(range(0.0, 0.3_f64.next_up()), Some(0..4_800));
        // At least 0.3 s apart, but truncating both ends leaves 4,799 samples.
        let (start_s, end_s) = (0.087_875, 0.087_875 + 0.3);
        assert!(end_s - start_s >= MIN_STATEMENT_DURATION_S);
        assert_eq!(range(start_s, end_s), None);
        assert_eq!(range(start_s, 0.387_938), Some(1_406..6_207));
    }

    #[test]
    fn statement_range_clamps_to_the_audio_and_truncates() {
        let range = |start_s, end_s| statement_sample_range(start_s, end_s, 16_000, 16_000);

        assert_eq!(range(-1.0, 0.5), Some(0..8_000));
        assert_eq!(range(0.6, 9.0), Some(9_600..16_000));
        assert_eq!(range(0.8, 9.0), None);
        assert_eq!(range(2.0, 3.0), None);
        assert_eq!(range(0.7, 0.2), None);
        assert_eq!(range(0.000_099, 0.500_099), Some(1..8_001));
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(range(bad, 0.5), None);
            assert_eq!(range(0.0, bad), None);
        }
        assert_eq!(statement_sample_range(0.0, 1.0, 0, 16_000), None);
        assert_eq!(statement_sample_range(0.0, 1.0, 16_000, 0), None);
    }

    #[test]
    fn statement_admission_rejects_missing_and_nonnumeric_bounds() {
        let audio = audio(1.0);
        let spans = [
            span(1, None, Some(0.5)),
            span(2, Some(0.0), None),
            span(3, Some(0.1), Some(0.5)),
        ];

        let result = admit_statement_features(&audio, 16_000, &spans).expect("admission");

        assert_eq!(result.admitted.len(), 1);
        assert_eq!(result.admitted[0].statement_id, 3);
        assert_eq!(result.skipped_count, 2);
    }

    #[test]
    fn statement_admission_clamps_before_duration_gate() {
        let audio = audio(1.0);
        let spans = [
            span(1, Some(0.8), Some(1.2)),
            span(2, Some(-0.1), Some(0.31)),
        ];

        let result = admit_statement_features(&audio, 16_000, &spans).expect("admission");

        assert_eq!(result.admitted.len(), 1);
        assert_eq!(result.admitted[0].statement_id, 2);
        assert_eq!(result.skipped_count, 1);
    }

    #[test]
    fn statement_admission_uses_realized_slice_gate() {
        let audio = vec![0.0_f32; 70];
        let spans = [span(
            1,
            Some(0.114_285_714_285_714_28),
            Some(0.414_285_714_285_714_26),
        )];

        let result = admit_statement_features(&audio, 70, &spans).expect("admission");

        assert!(result.admitted.is_empty());
        assert_eq!(result.skipped_count, 1);
    }

    #[test]
    fn statement_admission_records_duration_from_indices() {
        let audio = audio(1.0);
        let spans = [span(1, Some(0.0), Some(0.333_375))];

        let result = admit_statement_features(&audio, 16_000, &spans).expect("admission");

        assert_eq!(result.admitted.len(), 1);
        assert_eq!(result.admitted[0].duration_s, 5334.0 / 16_000.0);
    }

    #[test]
    fn statement_span_past_audio_end_clamps_and_counts_once() {
        let audio = audio(1.0);
        let spans = [span(1, Some(0.6), Some(1.2))];

        let result = admit_statement_features(&audio, 16_000, &spans).expect("admission");

        assert_eq!(result.admitted.len(), 1);
        assert_eq!(result.skipped_count, 0);
        assert_eq!(result.admitted[0].duration_s, 0.4);
    }

    #[test]
    fn statement_span_passes_before_clamp_fails_after_clamp() {
        let audio = audio(1.0);
        let spans = [span(1, Some(0.8), Some(1.2))];

        let result = admit_statement_features(&audio, 16_000, &spans).expect("admission");

        assert!(result.admitted.is_empty());
        assert_eq!(result.skipped_count, 1);
    }

    #[test]
    fn statement_zero_length_span_skips() {
        let audio = audio(1.0);
        let spans = [span(1, Some(0.5), Some(0.5))];

        let result = admit_statement_features(&audio, 16_000, &spans).expect("admission");

        assert!(result.admitted.is_empty());
        assert_eq!(result.skipped_count, 1);
    }
}
