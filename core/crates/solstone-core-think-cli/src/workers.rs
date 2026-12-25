// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;
use std::time::{Duration, Instant};

use solstone_core_local::LocalEndpointResolution;

/// The bundled engine's serving capacity. Linux reads it with the engine's
/// per-launch key; macOS runs single-slot MLX directly without waking an
/// idle-unloaded helper or sending an unauthenticated probe; Windows keeps its
/// single-slot sizing.
pub(crate) fn bundled_slots(journal: &Path) -> Option<u32> {
    if cfg!(target_os = "macos") {
        return Some(1);
    }
    let mut authority = if cfg!(target_os = "linux") {
        solstone_core_callosum::local_inference_refresh(journal).map(|refresh| {
            solstone_core_local::LocalInferenceAuthority::new(0, 0, String::new(), Some(refresh))
        })
    } else {
        None
    };
    Some(solstone_core_local::bundled_parallel_slots_with_authority(
        journal,
        authority.as_mut(),
    ))
}

/// How long one check may spend waiting for the bundled engine. The wait and the
/// call after it both fit in a check's ten minutes.
pub(crate) const ENGINE_WAIT: Duration = Duration::from_secs(300);

/// Have the bundled engine up for the call a check is about to make.
pub(crate) fn await_engine(journal: &Path, deadline: Instant) {
    if let Some(refresh) = solstone_core_callosum::local_inference_refresh(journal) {
        solstone_core_local::await_engine(
            journal,
            &mut solstone_core_local::LocalInferenceAuthority::new(
                0,
                0,
                String::new(),
                Some(refresh),
            ),
            &|journal| solstone_core_system::lifecycle::readiness_is_valid(journal),
            deadline,
        );
    }
}

pub(crate) fn default_segment_workers(
    cpu_count: Option<usize>,
    uses_local: bool,
    endpoint: LocalEndpointResolution,
    bundled_slots: Option<u32>,
) -> usize {
    let formula = (cpu_count.unwrap_or(2) / 2).clamp(1, 8);
    if !uses_local {
        return formula;
    }
    let slots = match endpoint {
        // Calls take turns in the journal's one call line: one runs while
        // another waits its turn.
        LocalEndpointResolution::Byo(_) => Some(2),
        LocalEndpointResolution::Bundled => bundled_slots,
    };
    slots.map_or(formula, |slots| formula.min(slots as usize))
}
