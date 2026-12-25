// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Splits continuous speech into calls a recognizer can take, for Parakeet, the
//! desktop speech worker and hosted speech v2. Phone builds compile this too, so
//! it stays free of desktop-only dependencies. Their own streaming split is in
//! `embedded_units.rs`.

#[cfg(any(test, target_os = "linux", windows))]
use solstone_core_observe_audio::SAMPLE_RATE;

/// One recognizer call: the slice it hears, and the part of the interval whose
/// words it owns. Owned ranges are disjoint and meet at the middle of each overlap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BoundedWindow {
    pub(crate) slice_start: usize,
    pub(crate) slice_end: usize,
    pub(crate) committed_start: usize,
    pub(crate) committed_end: usize,
    pub(crate) is_last: bool,
}

impl BoundedWindow {
    /// Whether this window owns a span whose start falls at `start_sample`. The
    /// last window also owns a start that rounds to the very end.
    pub(crate) fn owns(&self, start_sample: usize) -> bool {
        start_sample >= self.committed_start
            && (start_sample < self.committed_end
                || (self.is_last && start_sample == self.committed_end))
    }
}

/// A recognizer's input limits in samples. The single-call limit can be higher
/// than a long-form window, to keep ordinary recognition in one call.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AcousticWindows {
    direct: usize,
    window: usize,
    overlap: usize,
}

impl AcousticWindows {
    /// The Parakeet helper refuses calls over 300 s. Up to 290 s goes in one
    /// call; anything longer is cut into 240 s windows that overlap by 2 s.
    #[cfg(any(test, target_os = "linux", windows))]
    pub(crate) const PARAKEET: Self = Self {
        direct: 290 * SAMPLE_RATE as usize,
        window: 240 * SAMPLE_RATE as usize,
        overlap: 2 * SAMPLE_RATE as usize,
    };

    /// One hard cap for every call. `None` when the cap is zero or the overlap
    /// leaves no room to advance.
    pub(crate) fn bounded(cap: usize, overlap: usize) -> Option<Self> {
        (cap > overlap).then_some(Self {
            direct: cap,
            window: cap,
            overlap,
        })
    }

    /// Plan the calls for an interval of `total_samples`.
    pub(crate) fn plan(self, total_samples: usize) -> Vec<BoundedWindow> {
        if total_samples == 0 {
            return Vec::new();
        }
        if total_samples <= self.direct {
            return vec![BoundedWindow {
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
        let mut windows = Vec::with_capacity(count);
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
            windows.push(BoundedWindow {
                slice_start,
                slice_end,
                committed_start,
                committed_end,
                is_last: idx + 1 == count,
            });
        }
        windows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: usize = SAMPLE_RATE as usize;

    #[test]
    fn a_cap_needs_room_beyond_its_overlap() {
        for (cap, overlap) in [(0, 0), (5, 5), (5, 6)] {
            assert!(
                AcousticWindows::bounded(cap, overlap).is_none(),
                "cap={cap} overlap={overlap}"
            );
        }
    }

    #[test]
    fn every_sample_has_one_owner_and_every_call_fits() {
        for (cap, overlap) in [
            (1, 0),
            (7, 3),
            (8, 5),
            (15 * SECOND, 0),
            (15 * SECOND, 24_001),
            (245_760, SECOND),
        ] {
            let limits = AcousticWindows::bounded(cap, overlap).unwrap();
            assert!(limits.plan(0).is_empty());
            for total in [1, cap, cap + 1, 2 * cap - overlap, 2 * cap, 20 * cap + 1] {
                let windows = limits.plan(total);
                let case = format!("cap={cap} overlap={overlap} total={total}");
                assert_eq!(windows.len() == 1, total <= cap, "{case}");
                let mut next = 0;
                for window in &windows {
                    assert!(window.slice_end - window.slice_start <= cap, "{case}");
                    assert!(window.slice_start <= window.committed_start, "{case}");
                    assert!(window.committed_end <= window.slice_end, "{case}");
                    assert_eq!(window.committed_start, next, "{case}");
                    assert!(window.owns(next), "{case}");
                    assert_eq!(window.owns(window.committed_end), window.is_last, "{case}");
                    next = window.committed_end;
                }
                assert_eq!(next, total, "{case}");
                for pair in windows.windows(2) {
                    assert_eq!(pair[0].slice_end - pair[1].slice_start, overlap, "{case}");
                }
            }
        }
    }

    #[test]
    fn an_odd_overlap_is_cut_below_its_middle() {
        let windows = AcousticWindows::bounded(10, 3).unwrap().plan(15);
        assert_eq!((windows[0].slice_end, windows[1].slice_start), (10, 7));
        assert_eq!(windows[0].committed_end, 8);
        assert_eq!(windows[1].committed_start, 8);
    }

    #[test]
    fn parakeet_splits_only_past_its_single_call_limit() {
        for total in [241 * SECOND, 290 * SECOND] {
            let windows = AcousticWindows::PARAKEET.plan(total);
            assert_eq!(windows.len(), 1);
            assert_eq!((windows[0].slice_start, windows[0].slice_end), (0, total));
        }

        let total = 290 * SECOND + 1;
        let windows = AcousticWindows::PARAKEET.plan(total);
        let bounds: Vec<_> = windows
            .iter()
            .map(|w| {
                (
                    w.slice_start,
                    w.slice_end,
                    w.committed_start,
                    w.committed_end,
                )
            })
            .collect();
        assert_eq!(
            bounds,
            [
                (0, 240 * SECOND, 0, 239 * SECOND),
                (238 * SECOND, total, 239 * SECOND, total),
            ]
        );
    }
}
