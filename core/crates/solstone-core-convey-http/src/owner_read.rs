// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::body::Body;
use axum::http::StatusCode;
use axum::response::Response;

/// One expensive handler that must not run on a Convey async worker.
///
/// Convey serves every HTTP handler and `spl-home`'s carrier driver from a
/// single two-worker Tokio runtime, and that driver is the only task that can
/// answer a paired device's keepalive PING or emit a WINDOW grant. Any handler
/// that folds the journal therefore runs on the blocking pool, whoever asked
/// for it: the owner's own browser reads and the paired device's sync routes
/// share one runtime and one hazard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OwnerReadRole {
    SpeakersIndex,
    SpeakersGrid,
    SpeakersQuality,
    SpeakersOwnerStatus,
    SpeakersDiscoveryCache,
    SpeakersDiscoveryPresence,
    SpeakersDiscoveryResolveStatement,
    SpeakersPeopleSearch,
    SpeakersServeAudio,
    SpeakersKnown,
    SpeakersSegmentSpeakers,
    SpeakersReview,
    SpeakersMonthStats,
    SpeakersSegments,
    SpeakersSegmentsCli,
    SpeakersReviewCli,
    SpeakersStatus,
    SpeakersSuggest,
    SpeakersKeepSeparate,
    SpeakersDismissals,
    SpeakersIdentifyOperations,
    SpeakersIdentifyOperation,
    TranscriptsRoot,
    TranscriptsIndex,
    TranscriptsMonthStats,
    TranscriptsRanges,
    TranscriptsSegments,
    TranscriptsDay,
    TranscriptsRead,
    TranscriptsSegment,
    TranscriptsServeFile,
    TranscriptsLocation,
    TranscriptsBrowserDay,
    TranscriptsBrowserWindow,
    TranscriptsBrowserCompare,
    TranscriptsBrowserThumb,
    MapRoot,
    MapIndex,
    MapMonthStats,
    MapDay,
    MapAccuracy,
    MapPlaces,
    MapPlace,
    MapWeek,
    MapMonth,
    StatsData,
    StatsUsage,
    StatsIndex,
    StatsMonthStats,
    HealthState,
    HealthMediaBacklog,
    HealthLog,
    HealthInfo,
    HealthSummary,
    HealthRange,
    HealthPipeline,
    HealthSpeechSetup,
    HealthSpeechPacks,
    HealthOcrPacks,
    SettingsOcrPacks,
    SettingsOcrPackNotices,
    SettingsSpeechPackNotices,
    HomePulse,
    HomeFirstMinutes,
    HomeBriefing,
    HomeWeek,
    BackupStatus,
    BackupOffloadStatus,
    SourceLink,
    DeviceIngestUpload,
    DeviceIngestSegments,
    ActivitiesDayView,
    ActivitiesIndex,
    ActivitiesMonthStats,
    YearView,
    ShellBadges,
    StreamLabels,
    ItemsList,
    ItemsRead,
    NetworkClients,
    NetworkDevices,
    ThinkingState,
    ThinkingSchedule,
    ThinkingProviders,
    ThinkingKeys,
    ThinkingLocalStatus,
    ThinkingLocalAvailability,
    ThinkingLocalBootstrapStatus,
    ThinkingLocalRuntime,
    ThinkingGenerators,
    ThinkingValidateKeys,
    ThinkingChatgptStatus,
    ThinkingChatgptModels,
    ThinkingTalentsDay,
    ThinkingRun,
    ThinkingOutput,
    ThinkingPreview,
    ThinkingIndex,
    ThinkingMonthStats,
    ThinkingBadgeCount,
    ThinkingUpdatedDays,
    ActivitiesDayRecords,
    ActivitiesRecordDetail,
    ExperiencesIndex,
    ExperiencesList,
    ExperiencesMonthStats,
    ExperiencesDay,
    ExperiencesDetail,
    ExperiencesSharePreview,
}

impl OwnerReadRole {
    pub const ALL: &'static [Self] = &[
        Self::SpeakersIndex,
        Self::SpeakersGrid,
        Self::SpeakersQuality,
        Self::SpeakersOwnerStatus,
        Self::SpeakersDiscoveryCache,
        Self::SpeakersDiscoveryPresence,
        Self::SpeakersDiscoveryResolveStatement,
        Self::SpeakersPeopleSearch,
        Self::SpeakersServeAudio,
        Self::SpeakersKnown,
        Self::SpeakersSegmentSpeakers,
        Self::SpeakersReview,
        Self::SpeakersMonthStats,
        Self::SpeakersSegments,
        Self::SpeakersSegmentsCli,
        Self::SpeakersReviewCli,
        Self::SpeakersStatus,
        Self::SpeakersSuggest,
        Self::SpeakersKeepSeparate,
        Self::SpeakersDismissals,
        Self::SpeakersIdentifyOperations,
        Self::SpeakersIdentifyOperation,
        Self::TranscriptsRoot,
        Self::TranscriptsIndex,
        Self::TranscriptsMonthStats,
        Self::TranscriptsRanges,
        Self::TranscriptsSegments,
        Self::TranscriptsDay,
        Self::TranscriptsRead,
        Self::TranscriptsSegment,
        Self::TranscriptsServeFile,
        Self::TranscriptsLocation,
        Self::TranscriptsBrowserDay,
        Self::TranscriptsBrowserWindow,
        Self::TranscriptsBrowserCompare,
        Self::TranscriptsBrowserThumb,
        Self::MapRoot,
        Self::MapIndex,
        Self::MapMonthStats,
        Self::MapDay,
        Self::MapAccuracy,
        Self::MapPlaces,
        Self::MapPlace,
        Self::MapWeek,
        Self::MapMonth,
        Self::StatsData,
        Self::StatsUsage,
        Self::StatsIndex,
        Self::StatsMonthStats,
        Self::HealthState,
        Self::HealthMediaBacklog,
        Self::HealthLog,
        Self::HealthInfo,
        Self::HealthSummary,
        Self::HealthRange,
        Self::HealthPipeline,
        Self::HealthSpeechSetup,
        Self::HealthSpeechPacks,
        Self::HealthOcrPacks,
        Self::SettingsOcrPacks,
        Self::SettingsOcrPackNotices,
        Self::SettingsSpeechPackNotices,
        Self::HomePulse,
        Self::HomeFirstMinutes,
        Self::HomeBriefing,
        Self::HomeWeek,
        Self::BackupStatus,
        Self::BackupOffloadStatus,
        Self::SourceLink,
        Self::ActivitiesDayView,
        Self::ActivitiesIndex,
        Self::ActivitiesMonthStats,
        Self::YearView,
        Self::ShellBadges,
        Self::StreamLabels,
        Self::ItemsList,
        Self::ItemsRead,
        Self::NetworkClients,
        Self::NetworkDevices,
        Self::ThinkingState,
        Self::ThinkingSchedule,
        Self::ThinkingProviders,
        Self::ThinkingKeys,
        Self::ThinkingLocalStatus,
        Self::ThinkingLocalAvailability,
        Self::ThinkingLocalBootstrapStatus,
        Self::ThinkingLocalRuntime,
        Self::ThinkingGenerators,
        Self::ThinkingValidateKeys,
        Self::ThinkingChatgptStatus,
        Self::ThinkingChatgptModels,
        Self::ThinkingTalentsDay,
        Self::ThinkingRun,
        Self::ThinkingOutput,
        Self::ThinkingPreview,
        Self::ThinkingIndex,
        Self::ThinkingMonthStats,
        Self::ThinkingBadgeCount,
        Self::ThinkingUpdatedDays,
        Self::ActivitiesDayRecords,
        Self::ActivitiesRecordDetail,
        Self::ExperiencesIndex,
        Self::ExperiencesList,
        Self::ExperiencesMonthStats,
        Self::ExperiencesDay,
        Self::ExperiencesDetail,
        Self::ExperiencesSharePreview,
    ];

    /// The paired-device sync roles. Kept separate from [`Self::ALL`] because
    /// they refuse without a linked-device basis and a protocol header, so a
    /// probe that reaches an owner route does not reach these.
    pub const DEVICE_SYNC: &'static [Self] =
        &[Self::DeviceIngestUpload, Self::DeviceIngestSegments];

    pub fn probe_uri(&self) -> &'static str {
        match self {
            Self::SpeakersIndex => "/app/speakers/api/index",
            Self::SpeakersGrid => "/app/speakers/api/grid",
            Self::SpeakersQuality => "/app/speakers/api/quality",
            Self::SpeakersOwnerStatus => "/app/speakers/api/owner/status",
            Self::SpeakersDiscoveryCache => "/app/speakers/api/discovery/cache",
            Self::SpeakersDiscoveryPresence => "/app/speakers/api/discovery/cluster/1/presence",
            Self::SpeakersDiscoveryResolveStatement => {
                "/app/speakers/api/discovery/resolve-statement?voice_day=20260901&voice_stream=default&voice_segment_key=000000_000100&voice_source=mic&voice_sentence_id=1"
            }
            Self::SpeakersPeopleSearch => "/app/speakers/api/people/search?q=a",
            Self::SpeakersServeAudio => "/app/speakers/api/serve_audio/20260901/audio.wav",
            Self::SpeakersKnown => "/app/speakers/api/speakers/known",
            Self::SpeakersSegmentSpeakers => {
                "/app/speakers/api/speakers/20260901/default/000000_000100"
            }
            Self::SpeakersReview => "/app/speakers/api/review/20260901/default/000000_000100/mic",
            Self::SpeakersMonthStats => "/app/speakers/api/stats/202609",
            Self::SpeakersSegments => "/app/speakers/api/segments/20260901",
            Self::SpeakersSegmentsCli => "/app/speakers/api/segments-cli/20260901",
            Self::SpeakersReviewCli => {
                "/app/speakers/api/review-cli/20260901/default/000000_000100/mic"
            }
            Self::SpeakersStatus => "/app/speakers/api/status",
            Self::SpeakersSuggest => "/app/speakers/api/suggest",
            Self::SpeakersKeepSeparate => "/app/speakers/api/name-variants/keep-separate",
            Self::SpeakersDismissals => "/app/speakers/api/discovery/dismissals",
            Self::SpeakersIdentifyOperations => "/app/speakers/api/discovery/identify/operations",
            Self::SpeakersIdentifyOperation => "/app/speakers/api/discovery/identify/operations/1",
            Self::TranscriptsRoot => "/app/transcripts/api/open-day",
            Self::TranscriptsIndex => "/app/transcripts/api/index",
            Self::TranscriptsMonthStats => "/app/transcripts/api/stats/202609",
            Self::TranscriptsRanges => "/app/transcripts/api/ranges/20260901",
            Self::TranscriptsSegments => "/app/transcripts/api/segments/20260901",
            Self::TranscriptsDay => "/app/transcripts/api/day/20260901",
            Self::TranscriptsRead => "/app/transcripts/api/read/20260901",
            Self::TranscriptsSegment => {
                "/app/transcripts/api/segment/20260901/default/000000_000100"
            }
            Self::TranscriptsServeFile => "/app/transcripts/api/serve_file/20260901/mic.jsonl",
            Self::TranscriptsLocation => "/app/transcripts/api/location/20260901",
            Self::TranscriptsBrowserDay => "/app/transcripts/api/browser/day/20260901",
            Self::TranscriptsBrowserWindow => {
                "/app/transcripts/api/browser/window/20260901?from_min=0&to_min=60"
            }
            Self::TranscriptsBrowserCompare => {
                "/app/transcripts/api/browser/compare/20260901?from_min=0&to_min=60"
            }
            Self::TranscriptsBrowserThumb => {
                "/app/transcripts/api/browser/thumb/20260901/photos/000000_0?file=original.jpg&w=160"
            }
            Self::MapRoot => "/app/map/",
            Self::MapIndex => "/app/map/api/index",
            Self::MapMonthStats => "/app/map/api/stats/202609",
            Self::MapDay => "/app/map/api/day/20260901",
            Self::MapAccuracy => "/app/map/api/accuracy",
            Self::MapPlaces => "/app/map/api/places",
            Self::MapPlace => "/app/map/api/place/0123456789ab",
            Self::MapWeek => "/app/map/api/week/20260901",
            Self::MapMonth => "/app/map/api/month/202609",
            Self::StatsData => "/app/stats/api/stats",
            Self::StatsUsage => "/app/stats/api/usage",
            Self::StatsIndex => "/app/stats/api/index",
            Self::StatsMonthStats => "/app/stats/api/stats/202609",
            Self::HealthState => "/app/health/api/state",
            Self::HealthMediaBacklog => "/app/health/api/media-backlog",
            Self::HealthLog => "/app/health/api/log?path=chronicle/20260901/health/think.log",
            Self::HealthInfo => "/app/health/api/info",
            Self::HealthSummary => "/api/health/summary",
            Self::HealthRange => "/api/health/range",
            Self::HealthPipeline => "/api/health/pipeline?day=20260901",
            Self::HealthSpeechSetup => "/app/health/api/speech-setup",
            Self::HealthSpeechPacks => "/app/health/api/speech-packs",
            Self::HealthOcrPacks => "/app/health/api/ocr-packs",
            Self::SettingsOcrPacks => "/app/settings/api/ocr-packs",
            Self::SettingsOcrPackNotices => "/app/settings/api/ocr-packs/notices/te",
            Self::SettingsSpeechPackNotices => "/app/settings/api/speech-packs/notices/te",
            Self::HomePulse => "/app/home/api/pulse",
            Self::HomeFirstMinutes => "/app/home/api/first-minutes",
            Self::HomeBriefing => "/app/home/api/briefing",
            Self::HomeWeek => "/app/home/week/20260308",
            Self::BackupStatus => "/app/backup/status",
            Self::BackupOffloadStatus => "/app/backup/offload/status",
            Self::SourceLink => "/source?ref=sol%3A%2F%2F20260901%2F100000_300",
            Self::DeviceIngestUpload => "/app/devices/ingest",
            Self::DeviceIngestSegments => "/app/devices/ingest/segments/20260901",
            Self::ActivitiesDayView => "/app/activities/api/day/20260901/view",
            Self::ActivitiesIndex => "/app/activities/api/index",
            Self::ActivitiesMonthStats => "/app/activities/api/stats/202609",
            Self::YearView => "/app/year/api/view",
            Self::ShellBadges => "/api/shell/badges",
            Self::StreamLabels => "/api/streams/labels",
            Self::ItemsList => "/app/items/api/list",
            Self::ItemsRead => {
                "/app/items/api/item?id=20260901%7C_default%7C000000_000100%7Cdoc%3A0"
            }
            Self::NetworkClients => "/app/network/api/clients",
            Self::NetworkDevices => "/app/network/api/devices",
            Self::ThinkingState => "/app/thinking/api/state",
            Self::ThinkingSchedule => "/app/thinking/api/schedule",
            Self::ThinkingProviders => "/app/thinking/api/providers",
            Self::ThinkingKeys => "/app/thinking/api/keys",
            Self::ThinkingLocalStatus => "/app/thinking/api/providers/local/status",
            Self::ThinkingLocalAvailability => "/app/thinking/api/local/availability",
            Self::ThinkingLocalBootstrapStatus => "/app/thinking/api/local/bootstrap/status",
            Self::ThinkingLocalRuntime => "/app/thinking/api/local/runtime",
            Self::ThinkingGenerators => "/app/thinking/api/generators",
            Self::ThinkingValidateKeys => "/app/thinking/api/validate-keys",
            Self::ThinkingChatgptStatus => "/app/thinking/api/chatgpt/status",
            Self::ThinkingChatgptModels => "/app/thinking/api/chatgpt/models",
            Self::ThinkingTalentsDay => "/app/thinking/api/talents/20260901",
            Self::ThinkingRun => "/app/thinking/api/run/1767268800000",
            Self::ThinkingOutput => {
                "/app/thinking/api/output/20260901/chronicle/20260901/talents/demo.md"
            }
            Self::ThinkingPreview => "/app/thinking/api/preview/demo",
            Self::ThinkingIndex => "/app/thinking/api/index",
            Self::ThinkingMonthStats => "/app/thinking/api/stats/202609",
            Self::ThinkingBadgeCount => "/app/thinking/api/badge-count",
            Self::ThinkingUpdatedDays => "/app/thinking/api/updated-days",
            Self::ActivitiesDayRecords => "/app/activities/api/day/20260901/records",
            Self::ActivitiesRecordDetail => {
                "/app/activities/api/day/20260901/record/span_1?facet=work"
            }
            Self::ExperiencesIndex => "/app/experiences/api/index",
            Self::ExperiencesList => "/app/activities/api/experiences",
            Self::ExperiencesMonthStats => "/app/activities/api/experiences/stats/202609",
            Self::ExperiencesDay => "/app/activities/api/day/20260901/experiences",
            Self::ExperiencesDetail => "/app/activities/api/day/20260901/experience/exp_1",
            Self::ExperiencesSharePreview => {
                "/app/activities/api/day/20260901/experience/exp_1/share-preview"
            }
        }
    }
}

/// Run `f` on the blocking pool as `role`'s work. It runs to its end whether or
/// not anyone waits for it.
pub fn spawn_blocking_work<T, F>(role: OwnerReadRole, f: F) -> tokio::task::JoinHandle<T>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    tokio::task::spawn_blocking(move || {
        enter_expensive_work(role);
        f()
    })
}

pub async fn spawn_blocking_response<F>(role: OwnerReadRole, f: F) -> Response
where
    F: FnOnce() -> Response + Send + 'static,
{
    match spawn_blocking_work(role, f).await {
        Ok(response) => response,
        Err(_) => join_failed(),
    }
}

pub fn join_failed() -> Response {
    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .body(Body::empty())
        .expect("empty 500 response")
}

#[cfg(not(feature = "test-hooks"))]
#[inline(always)]
fn enter_expensive_work(_role: OwnerReadRole) {}

#[cfg(feature = "test-hooks")]
pub fn enter_expensive_work(role: OwnerReadRole) {
    hooks::enter(role);
}

#[cfg(feature = "test-hooks")]
pub mod test_hooks {
    use super::*;

    pub fn hold(role: OwnerReadRole) {
        hooks::hold(role);
    }

    pub fn panic(role: OwnerReadRole) {
        hooks::panic(role);
    }

    pub fn entered(role: OwnerReadRole) -> usize {
        hooks::entered(role)
    }

    pub fn wait_entered(role: OwnerReadRole, n: usize) {
        hooks::wait_entered(role, n);
    }

    pub fn release(role: OwnerReadRole) {
        hooks::release(role);
    }

    pub fn release_all() {
        hooks::release_all();
    }

    pub fn reset() {
        hooks::reset();
    }
}

#[cfg(feature = "test-hooks")]
mod hooks {
    use std::collections::HashMap;
    use std::sync::{Condvar, Mutex, OnceLock};

    use super::OwnerReadRole;

    #[derive(Default)]
    struct State {
        entered: HashMap<OwnerReadRole, usize>,
        held: HashMap<OwnerReadRole, bool>,
        panics: HashMap<OwnerReadRole, bool>,
    }

    struct Coordinator {
        state: Mutex<State>,
        cvar: Condvar,
    }

    fn coordinator() -> &'static Coordinator {
        static COORD: OnceLock<Coordinator> = OnceLock::new();
        COORD.get_or_init(|| Coordinator {
            state: Mutex::new(State::default()),
            cvar: Condvar::new(),
        })
    }

    pub(crate) fn enter(role: OwnerReadRole) {
        let coord = coordinator();
        let mut guard = coord.state.lock().expect("hook lock");
        *guard.entered.entry(role).or_insert(0) += 1;
        coord.cvar.notify_all();
        let should_panic = guard.panics.get(&role).copied().unwrap_or(false);
        if should_panic {
            drop(guard);
            coord.cvar.notify_all();
            std::panic::panic_any("expensive_work_panic");
        }
        while guard.held.get(&role).copied().unwrap_or(false) {
            guard = coord.cvar.wait(guard).expect("hook wait");
        }
    }

    pub(crate) fn hold(role: OwnerReadRole) {
        let coord = coordinator();
        let mut guard = coord.state.lock().expect("hook lock");
        guard.held.insert(role, true);
    }

    pub(crate) fn panic(role: OwnerReadRole) {
        let coord = coordinator();
        let mut guard = coord.state.lock().expect("hook lock");
        guard.panics.insert(role, true);
    }

    pub(crate) fn entered(role: OwnerReadRole) -> usize {
        let coord = coordinator();
        let guard = coord.state.lock().expect("hook lock");
        guard.entered.get(&role).copied().unwrap_or(0)
    }

    pub(crate) fn wait_entered(role: OwnerReadRole, n: usize) {
        let coord = coordinator();
        let mut guard = coord.state.lock().expect("hook lock");
        while guard.entered.get(&role).copied().unwrap_or(0) < n {
            guard = coord.cvar.wait(guard).expect("hook wait");
        }
    }

    pub(crate) fn release(role: OwnerReadRole) {
        let coord = coordinator();
        let mut guard = coord.state.lock().expect("hook lock");
        guard.held.insert(role, false);
        coord.cvar.notify_all();
    }

    pub(crate) fn release_all() {
        let coord = coordinator();
        let mut guard = coord.state.lock().expect("hook lock");
        guard.held.clear();
        coord.cvar.notify_all();
    }

    pub(crate) fn reset() {
        let coord = coordinator();
        let mut guard = coord.state.lock().expect("hook lock");
        guard.entered.clear();
        guard.held.clear();
        guard.panics.clear();
        coord.cvar.notify_all();
    }
}
