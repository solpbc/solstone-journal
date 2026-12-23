// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The shape of the stored files. Readers drop a stored day or report with
/// another version at once.
pub const SCHEMA_VERSION: u32 = 10;

/// How a day is counted. Raising it recounts every stored day in the
/// background, a few at a time, while the last finished report stays up.
pub(crate) const COUNTING_VERSION: u8 = 2;

/// Day statistics and the fold degradation marker.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DayStats {
    pub transcript_sessions: u64,
    pub transcript_segments: u64,
    pub transcript_duration: f64,
    pub transcript_ranges: u64,
    pub percept_sessions: u64,
    pub percept_frames: u64,
    pub percept_duration: f64,
    pub percept_ranges: u64,
    pub browser_segments: u64,
    pub pending_segments: u64,
    pub segments_pending_think: u64,
    pub outputs_processed: u64,
    pub outputs_pending: u64,
    pub day_bytes: u64,
    #[serde(default)]
    pub segment_fold_failed: bool,
}

/// Count and estimated duration accumulated for one activity key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActivityTotals {
    pub count: u64,
    pub minutes: f64,
}

/// Per-day heatmap data, with Monday represented by weekday zero.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HeatmapData {
    pub weekday: u8,
    pub hours: BTreeMap<u8, f64>,
}

/// The journal configuration and day inputs used to compute a contribution.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InputRevision {
    pub root: u64,
    pub configuration: u64,
    pub day: u64,
}

/// Durable per-day cache payload and the result of a cache hit or scan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayScan {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_revision: Option<crate::HomeDayRevision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_revision: Option<InputRevision>,
    /// Date of the independent regular-file byte measurement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_measured_at: Option<jiff::Timestamp>,
    #[serde(default)]
    pub daily_coverage: Option<solstone_core_system::daily_coverage::DailyCoverage>,
    pub schema_version: u32,
    pub stats: DayStats,
    pub agent_data: BTreeMap<String, ActivityTotals>,
    pub facet_data: BTreeMap<String, ActivityTotals>,
    pub heatmap_data: HeatmapData,
}

impl Default for DayScan {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            input_revision: None,
            home_revision: None,
            disk_measured_at: None,
            daily_coverage: None,
            stats: DayStats::default(),
            agent_data: BTreeMap::new(),
            facet_data: BTreeMap::new(),
            heatmap_data: HeatmapData::default(),
        }
    }
}

/// Cache behavior observed while producing a day result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheStatus {
    Hit,
    Saved,
    SaveFailed { message: String },
    NotSavedMissingDay,
    NotSavedNoCache,
}

/// A computed day payload plus the observable cache persistence result.
#[derive(Debug, Clone, PartialEq)]
pub struct ScanDayOutcome {
    pub scan: DayScan,
    pub cache_status: CacheStatus,
}
