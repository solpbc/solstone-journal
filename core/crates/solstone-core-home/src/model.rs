// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct BacklogSource {
    pub backlog: Option<serde_json::Map<String, Value>>,
    pub validity: BacklogValidity,
    pub generated_at: Option<String>,
    pub saved_lane: Option<solstone_core_journal_config::SavedLane>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BacklogValidity {
    Missing,
    /// No summary yet, and the nightly catch-up hasn't had its first chance to
    /// write one. Calm on home: shown as a note, never counted.
    NotYet(solstone_core_system_health::NotYet),
    Unparseable,
    Malformed,
    NoBacklogKey,
    Valid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FlowDocument {
    pub content: Option<String>,
    pub updated_at: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PulseNarrative {
    pub content: Option<String>,
    pub updated_at: Option<String>,
    pub needs: Vec<String>,
    pub window: Option<PulseWindow>,
    /// The run that wrote it. Absent on records written before runs were stored
    /// with their words, and once the run's log is gone.
    pub run: Option<String>,
}

/// Counts refer to input records, which may describe overlapping activity.
#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct PulseWindow {
    pub segments: u64,
    pub activities: u64,
    pub input_segments: u64,
    pub input_activities: u64,
    /// How many of the day's activities the account was written from. Absent on
    /// records written before accounts covered the day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_activities: Option<u64>,
    /// How many the day held to write it from. Absent on records written before
    /// it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_total: Option<u64>,
    pub since_ms: Option<i64>,
    pub gaps: Vec<String>,
}
