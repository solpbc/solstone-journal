// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Verification of owner read isolation (spawn_blocking) across all qualifying GET handlers.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::Value;
use solstone_core_convey_http::owner_read::{OwnerReadRole, test_hooks};
use solstone_core_convey_shell::router;
use tokio::sync::Mutex;
use tower::ServiceExt;

static TEST_LOCK: Mutex<()> = Mutex::const_new(());

struct Fixture {
    root: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::TempDir::new_in("/var/tmp").expect("fixture tempdir");
        for path in [
            "facets",
            "entities",
            "chronicle",
            "talents",
            "config",
            "awareness",
            "speakers",
        ] {
            fs::create_dir_all(root.path().join(path)).expect("journal directory");
        }
        fs::write(
            root.path().join("config/journal.json"),
            serde_json::to_string_pretty(&serde_json::json!({
                "setup": {"completed_at": 1},
                "identity": {"name": "Test Owner", "timezone": "UTC"},
                "providers": {"active": {"provider": "test"}}
            }))
            .expect("config"),
        )
        .expect("write journal.json");
        Self { root }
    }

    fn path(&self) -> PathBuf {
        self.root.path().to_path_buf()
    }
}

async fn get_response(
    path: &str,
    journal_root: &Path,
) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let app = router(journal_root.to_path_buf());
    let response = app
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let headers = response.headers().clone();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body")
        .to_vec();
    (status, headers, body)
}

async fn get(path: &str, journal_root: &Path) -> (StatusCode, Vec<u8>) {
    let (status, _, body) = get_response(path, journal_root).await;
    (status, body)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RouteClassification {
    Moved(OwnerReadRole),
    AlreadyIsolated,
    NoQualifyingWork,
}

#[test]
fn owner_read_role_classification_table_exhaustiveness() {
    let table: &[(&str, RouteClassification)] = &[
        // Speakers (27 live GET paths in convey-shell lib.rs:755-854)
        ("/app/speakers/", RouteClassification::NoQualifyingWork),
        ("/app/speakers/{day}", RouteClassification::NoQualifyingWork),
        (
            "/app/speakers/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/speakers/static/who_is_this.js",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/speakers/api/state",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/speakers/api/index",
            RouteClassification::Moved(OwnerReadRole::SpeakersIndex),
        ),
        (
            "/app/speakers/api/grid",
            RouteClassification::Moved(OwnerReadRole::SpeakersGrid),
        ),
        (
            "/app/speakers/api/quality",
            RouteClassification::Moved(OwnerReadRole::SpeakersQuality),
        ),
        (
            "/app/speakers/api/owner/status",
            RouteClassification::Moved(OwnerReadRole::SpeakersOwnerStatus),
        ),
        (
            "/app/speakers/api/discovery/cache",
            RouteClassification::Moved(OwnerReadRole::SpeakersDiscoveryCache),
        ),
        (
            "/app/speakers/api/discovery/cluster/{cluster_id}/presence",
            RouteClassification::Moved(OwnerReadRole::SpeakersDiscoveryPresence),
        ),
        (
            "/app/speakers/api/discovery/resolve-statement",
            RouteClassification::Moved(OwnerReadRole::SpeakersDiscoveryResolveStatement),
        ),
        (
            "/app/speakers/api/people/search",
            RouteClassification::Moved(OwnerReadRole::SpeakersPeopleSearch),
        ),
        (
            "/app/speakers/api/serve_audio/{day}/{*rel_path}",
            RouteClassification::Moved(OwnerReadRole::SpeakersServeAudio),
        ),
        (
            "/app/speakers/api/speakers/known",
            RouteClassification::Moved(OwnerReadRole::SpeakersKnown),
        ),
        (
            "/app/speakers/api/speakers/{day}/{stream}/{segment_key}",
            RouteClassification::Moved(OwnerReadRole::SpeakersSegmentSpeakers),
        ),
        (
            "/app/speakers/api/review/{day}/{stream}/{segment_key}/{source}",
            RouteClassification::Moved(OwnerReadRole::SpeakersReview),
        ),
        (
            "/app/speakers/api/stats/{month}",
            RouteClassification::Moved(OwnerReadRole::SpeakersMonthStats),
        ),
        (
            "/app/speakers/api/segments/{day}",
            RouteClassification::Moved(OwnerReadRole::SpeakersSegments),
        ),
        (
            "/app/speakers/api/segments-cli/{day}",
            RouteClassification::Moved(OwnerReadRole::SpeakersSegmentsCli),
        ),
        (
            "/app/speakers/api/review-cli/{day}/{stream}/{segment_key}/{source}",
            RouteClassification::Moved(OwnerReadRole::SpeakersReviewCli),
        ),
        (
            "/app/speakers/api/status",
            RouteClassification::Moved(OwnerReadRole::SpeakersStatus),
        ),
        (
            "/app/speakers/api/suggest",
            RouteClassification::Moved(OwnerReadRole::SpeakersSuggest),
        ),
        (
            "/app/speakers/api/name-variants/keep-separate",
            RouteClassification::Moved(OwnerReadRole::SpeakersKeepSeparate),
        ),
        (
            "/app/speakers/api/discovery/dismissals",
            RouteClassification::Moved(OwnerReadRole::SpeakersDismissals),
        ),
        (
            "/app/speakers/api/discovery/identify/operations",
            RouteClassification::Moved(OwnerReadRole::SpeakersIdentifyOperations),
        ),
        (
            "/app/speakers/api/discovery/identify/operations/{operation_id}",
            RouteClassification::Moved(OwnerReadRole::SpeakersIdentifyOperation),
        ),
        // Transcripts (17 live GET paths in transcripts-web lib.rs)
        ("/app/transcripts/", RouteClassification::NoQualifyingWork),
        (
            "/app/transcripts/api/open-day",
            RouteClassification::Moved(OwnerReadRole::TranscriptsRoot),
        ),
        (
            "/app/transcripts/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/transcripts/{day}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/transcripts/api/index",
            RouteClassification::Moved(OwnerReadRole::TranscriptsIndex),
        ),
        (
            "/app/transcripts/api/stats/{month}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsMonthStats),
        ),
        (
            "/app/transcripts/api/ranges/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsRanges),
        ),
        (
            "/app/transcripts/api/segments/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsSegments),
        ),
        (
            "/app/transcripts/api/day/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsDay),
        ),
        (
            "/app/transcripts/api/read/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsRead),
        ),
        (
            "/app/transcripts/api/segment/{day}/{stream}/{segment_key}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsSegment),
        ),
        (
            "/app/transcripts/api/segment/{day}/{stream}/{segment_key}/transactions",
            RouteClassification::Moved(OwnerReadRole::TranscriptsSegment),
        ),
        (
            "/app/transcripts/api/location/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsLocation),
        ),
        (
            "/app/transcripts/api/browser/day/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsBrowserDay),
        ),
        (
            "/app/transcripts/api/browser/window/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsBrowserWindow),
        ),
        (
            "/app/transcripts/api/browser/compare/{day}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsBrowserCompare),
        ),
        (
            "/app/transcripts/api/browser/thumb/{day}/{stream}/{segment_key}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsBrowserThumb),
        ),
        (
            "/app/transcripts/api/serve_file/{day}/{*rel_path}",
            RouteClassification::Moved(OwnerReadRole::TranscriptsServeFile),
        ),
        // Map (15 live GET paths in map-web lib.rs)
        (
            "/app/map/",
            RouteClassification::Moved(OwnerReadRole::MapRoot),
        ),
        ("/app/map/workspace", RouteClassification::NoQualifyingWork),
        ("/app/map/{day}", RouteClassification::NoQualifyingWork),
        (
            "/app/map/api/index",
            RouteClassification::Moved(OwnerReadRole::MapIndex),
        ),
        (
            "/app/map/api/stats/{month}",
            RouteClassification::Moved(OwnerReadRole::MapMonthStats),
        ),
        (
            "/app/map/api/day/{day}",
            RouteClassification::Moved(OwnerReadRole::MapDay),
        ),
        (
            "/app/map/api/accuracy",
            RouteClassification::Moved(OwnerReadRole::MapAccuracy),
        ),
        ("/app/map/places", RouteClassification::NoQualifyingWork),
        ("/app/map/place/{id}", RouteClassification::NoQualifyingWork),
        ("/app/map/week/{day}", RouteClassification::NoQualifyingWork),
        (
            "/app/map/month/{month}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/map/api/places",
            RouteClassification::Moved(OwnerReadRole::MapPlaces),
        ),
        (
            "/app/map/api/place/{id}",
            RouteClassification::Moved(OwnerReadRole::MapPlace),
        ),
        (
            "/app/map/api/week/{day}",
            RouteClassification::Moved(OwnerReadRole::MapWeek),
        ),
        (
            "/app/map/api/month/{month}",
            RouteClassification::Moved(OwnerReadRole::MapMonth),
        ),
        // Stats (8 live GET paths in stats-web lib.rs:24-43)
        ("/app/stats/", RouteClassification::NoQualifyingWork),
        (
            "/app/stats/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/stats/static/{*name}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/stats/background",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/stats/api/stats",
            RouteClassification::Moved(OwnerReadRole::StatsData),
        ),
        (
            "/app/stats/api/usage",
            RouteClassification::Moved(OwnerReadRole::StatsUsage),
        ),
        (
            "/app/stats/api/index",
            RouteClassification::Moved(OwnerReadRole::StatsIndex),
        ),
        (
            "/app/stats/api/stats/{month}",
            RouteClassification::Moved(OwnerReadRole::StatsMonthStats),
        ),
        (
            "/app/settings/api/home-assistant",
            RouteClassification::AlreadyIsolated,
        ),
        (
            "/app/settings/api/lunchmoney",
            RouteClassification::AlreadyIsolated,
        ),
        (
            "/app/settings/api/bluesky",
            RouteClassification::AlreadyIsolated,
        ),
        (
            "/app/settings/api/bluesky/signin/{id}",
            RouteClassification::AlreadyIsolated,
        ),
        (
            "/app/settings/api/bluesky/media/{id}",
            RouteClassification::AlreadyIsolated,
        ),
        // Health routes and its journal-data reports.
        ("/app/health/", RouteClassification::NoQualifyingWork),
        (
            "/app/health/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/health/static/{*name}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/health/api/state",
            RouteClassification::Moved(OwnerReadRole::HealthState),
        ),
        (
            "/app/health/api/media-backlog",
            RouteClassification::Moved(OwnerReadRole::HealthMediaBacklog),
        ),
        (
            "/app/health/api/log",
            RouteClassification::Moved(OwnerReadRole::HealthLog),
        ),
        (
            "/app/health/api/info",
            RouteClassification::Moved(OwnerReadRole::HealthInfo),
        ),
        (
            "/app/health/api/speech-setup",
            RouteClassification::Moved(OwnerReadRole::HealthSpeechSetup),
        ),
        (
            "/app/health/api/speech-packs",
            RouteClassification::Moved(OwnerReadRole::HealthSpeechPacks),
        ),
        (
            "/app/health/api/ocr-packs",
            RouteClassification::Moved(OwnerReadRole::HealthOcrPacks),
        ),
        (
            "/app/settings/api/ocr-packs",
            RouteClassification::Moved(OwnerReadRole::SettingsOcrPacks),
        ),
        (
            "/app/settings/api/ocr-packs/notices/{tag}",
            RouteClassification::Moved(OwnerReadRole::SettingsOcrPackNotices),
        ),
        (
            "/app/settings/api/speech-packs/notices/{tag}",
            RouteClassification::Moved(OwnerReadRole::SettingsSpeechPackNotices),
        ),
        (
            "/api/health/summary",
            RouteClassification::Moved(OwnerReadRole::HealthSummary),
        ),
        ("/api/health/full", RouteClassification::AlreadyIsolated),
        (
            "/api/health/range",
            RouteClassification::Moved(OwnerReadRole::HealthRange),
        ),
        (
            "/api/health/pipeline",
            RouteClassification::Moved(OwnerReadRole::HealthPipeline),
        ),
        // Home (14 live GET paths in home-web lib.rs)
        ("/app/home/", RouteClassification::NoQualifyingWork),
        ("/app/home", RouteClassification::NoQualifyingWork),
        (
            "/app/home/originals/",
            RouteClassification::NoQualifyingWork,
        ),
        ("/app/home/workspace", RouteClassification::NoQualifyingWork),
        (
            "/app/home/static/home.js",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/home/static/removals.js",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/home/static/week.js",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/home/static/week.css",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/home/api/removals",
            RouteClassification::AlreadyIsolated,
        ),
        (
            "/app/home/api/removals/group",
            RouteClassification::AlreadyIsolated,
        ),
        (
            "/app/home/api/pulse",
            RouteClassification::Moved(OwnerReadRole::HomePulse),
        ),
        (
            "/app/home/api/first-minutes",
            RouteClassification::Moved(OwnerReadRole::HomeFirstMinutes),
        ),
        (
            "/app/home/api/briefing",
            RouteClassification::Moved(OwnerReadRole::HomeBriefing),
        ),
        (
            "/app/home/week/{week}",
            RouteClassification::Moved(OwnerReadRole::HomeWeek),
        ),
        (
            "/app/home/api/week/{week}",
            RouteClassification::Moved(OwnerReadRole::HomeWeek),
        ),
        // Backup (6 live GET paths in backup-web lib.rs:160-170)
        ("/app/backup/", RouteClassification::NoQualifyingWork),
        (
            "/app/backup/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/backup/background",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/backup/static/{name}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/backup/status",
            RouteClassification::Moved(OwnerReadRole::BackupStatus),
        ),
        (
            "/app/backup/offload/status",
            RouteClassification::Moved(OwnerReadRole::BackupOffloadStatus),
        ),
        (
            "/source",
            RouteClassification::Moved(OwnerReadRole::SourceLink),
        ),
        // Activities & Experiences (17 unconditional GET paths in facets-web activities/mod.rs)
        ("/app/activities/", RouteClassification::NoQualifyingWork),
        (
            "/app/activities/{day}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/activities/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        ("/app/experiences/", RouteClassification::NoQualifyingWork),
        (
            "/app/experiences/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/experiences/{day}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/activities/api/index",
            RouteClassification::Moved(OwnerReadRole::ActivitiesIndex),
        ),
        (
            "/app/activities/api/stats/{month}",
            RouteClassification::Moved(OwnerReadRole::ActivitiesMonthStats),
        ),
        (
            "/app/activities/api/day/{day}/view",
            RouteClassification::Moved(OwnerReadRole::ActivitiesDayView),
        ),
        (
            "/app/activities/api/day/{day}/records",
            RouteClassification::Moved(OwnerReadRole::ActivitiesDayRecords),
        ),
        (
            "/app/activities/api/day/{day}/record/{span_id}",
            RouteClassification::Moved(OwnerReadRole::ActivitiesRecordDetail),
        ),
        (
            "/app/experiences/api/index",
            RouteClassification::Moved(OwnerReadRole::ExperiencesIndex),
        ),
        (
            "/app/activities/api/experiences",
            RouteClassification::Moved(OwnerReadRole::ExperiencesList),
        ),
        (
            "/app/activities/api/experiences/stats/{month}",
            RouteClassification::Moved(OwnerReadRole::ExperiencesMonthStats),
        ),
        (
            "/app/activities/api/day/{day}/experiences",
            RouteClassification::Moved(OwnerReadRole::ExperiencesDay),
        ),
        (
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}",
            RouteClassification::Moved(OwnerReadRole::ExperiencesDetail),
        ),
        (
            "/app/activities/api/day/{anchor_day}/experience/{exp_id}/share-preview",
            RouteClassification::Moved(OwnerReadRole::ExperiencesSharePreview),
        ),
        ("/app/year/", RouteClassification::NoQualifyingWork),
        ("/app/year/workspace", RouteClassification::NoQualifyingWork),
        (
            "/app/year/static/{*rest}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/year/api/view",
            RouteClassification::Moved(OwnerReadRole::YearView),
        ),
        ("/app/notifications/", RouteClassification::NoQualifyingWork),
        (
            "/app/notifications/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/notifications/static/{*rest}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/notifications/ready.json",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/notifications/{id}",
            RouteClassification::NoQualifyingWork,
        ),
        ("/app/items/", RouteClassification::NoQualifyingWork),
        (
            "/app/items/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/items/static/{*rest}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/items/api/list",
            RouteClassification::Moved(OwnerReadRole::ItemsList),
        ),
        (
            "/app/items/api/item",
            RouteClassification::Moved(OwnerReadRole::ItemsRead),
        ),
        ("/app/export/", RouteClassification::NoQualifyingWork),
        (
            "/app/export/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/export/static/{*rest}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/export/api/estimate",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/export/api/state",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/export/api/ready/{id}/download",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/api/shell/badges",
            RouteClassification::Moved(OwnerReadRole::ShellBadges),
        ),
        (
            "/app/network/api/clients",
            RouteClassification::Moved(OwnerReadRole::NetworkClients),
        ),
        (
            "/app/link/api/clients",
            RouteClassification::Moved(OwnerReadRole::NetworkClients),
        ),
        (
            "/app/network/api/devices",
            RouteClassification::Moved(OwnerReadRole::NetworkDevices),
        ),
        (
            "/app/link/api/devices",
            RouteClassification::Moved(OwnerReadRole::NetworkDevices),
        ),
        // Thinking (29 live GET paths in thinking.rs)
        ("/app/thinking/", RouteClassification::NoQualifyingWork),
        ("/app/thinking", RouteClassification::NoQualifyingWork),
        (
            "/app/thinking/workspace",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/thinking/static/{*rest}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/thinking/background",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/thinking/api/local/models",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/thinking/api/local/endpoint",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/thinking/api/chatgpt/sign-in/{attempt_id}",
            RouteClassification::NoQualifyingWork,
        ),
        (
            "/app/thinking/api/pace",
            RouteClassification::AlreadyIsolated,
        ),
        (
            "/app/thinking/api/state",
            RouteClassification::Moved(OwnerReadRole::ThinkingState),
        ),
        (
            "/app/thinking/api/schedule",
            RouteClassification::Moved(OwnerReadRole::ThinkingSchedule),
        ),
        (
            "/app/thinking/api/providers",
            RouteClassification::Moved(OwnerReadRole::ThinkingProviders),
        ),
        (
            "/app/thinking/api/keys",
            RouteClassification::Moved(OwnerReadRole::ThinkingKeys),
        ),
        (
            "/app/thinking/api/providers/local/status",
            RouteClassification::Moved(OwnerReadRole::ThinkingLocalStatus),
        ),
        (
            "/app/thinking/api/local/availability",
            RouteClassification::Moved(OwnerReadRole::ThinkingLocalAvailability),
        ),
        (
            "/app/thinking/api/local/bootstrap/status",
            RouteClassification::Moved(OwnerReadRole::ThinkingLocalBootstrapStatus),
        ),
        (
            "/app/thinking/api/local/runtime",
            RouteClassification::Moved(OwnerReadRole::ThinkingLocalRuntime),
        ),
        (
            "/app/thinking/api/generators",
            RouteClassification::Moved(OwnerReadRole::ThinkingGenerators),
        ),
        (
            "/app/thinking/api/validate-keys",
            RouteClassification::Moved(OwnerReadRole::ThinkingValidateKeys),
        ),
        (
            "/app/thinking/api/chatgpt/status",
            RouteClassification::Moved(OwnerReadRole::ThinkingChatgptStatus),
        ),
        (
            "/app/thinking/api/chatgpt/models",
            RouteClassification::Moved(OwnerReadRole::ThinkingChatgptModels),
        ),
        (
            "/app/thinking/api/talents/{day}",
            RouteClassification::Moved(OwnerReadRole::ThinkingTalentsDay),
        ),
        (
            "/app/thinking/api/run/{use_id}",
            RouteClassification::Moved(OwnerReadRole::ThinkingRun),
        ),
        (
            "/app/thinking/api/output/{day}/{*path}",
            RouteClassification::Moved(OwnerReadRole::ThinkingOutput),
        ),
        (
            "/app/thinking/api/preview/{*name}",
            RouteClassification::Moved(OwnerReadRole::ThinkingPreview),
        ),
        (
            "/app/thinking/api/index",
            RouteClassification::Moved(OwnerReadRole::ThinkingIndex),
        ),
        (
            "/app/thinking/api/stats/{month}",
            RouteClassification::Moved(OwnerReadRole::ThinkingMonthStats),
        ),
        (
            "/app/thinking/api/badge-count",
            RouteClassification::Moved(OwnerReadRole::ThinkingBadgeCount),
        ),
        (
            "/app/thinking/api/updated-days",
            RouteClassification::Moved(OwnerReadRole::ThinkingUpdatedDays),
        ),
    ];

    assert_eq!(table.len(), 182, "Must classify all 182 live GET routes");

    let mut distinct_paths = BTreeSet::new();
    for (path, _) in table {
        assert!(
            distinct_paths.insert(*path),
            "Duplicate path in live GET table: {path}"
        );
    }

    let moved_roles: BTreeSet<OwnerReadRole> = table
        .iter()
        .filter_map(|(_, classification)| match classification {
            RouteClassification::Moved(role) => Some(*role),
            _ => None,
        })
        .collect();

    let all_roles: BTreeSet<OwnerReadRole> = OwnerReadRole::ALL.iter().copied().collect();
    assert_eq!(
        moved_roles, all_roles,
        "Moved roles must equal OwnerReadRole::ALL exactly"
    );
    assert_eq!(moved_roles.len(), 106);

    let ten_measured = [
        OwnerReadRole::SpeakersKnown,
        OwnerReadRole::SpeakersGrid,
        OwnerReadRole::SpeakersOwnerStatus,
        OwnerReadRole::TranscriptsIndex,
        OwnerReadRole::TranscriptsMonthStats,
        OwnerReadRole::StatsIndex,
        OwnerReadRole::HealthSummary,
        OwnerReadRole::HomePulse,
        OwnerReadRole::HomeBriefing,
        OwnerReadRole::BackupOffloadStatus,
    ];
    for measured in ten_measured {
        assert!(
            all_roles.contains(&measured),
            "OwnerReadRole::ALL must contain measured role {measured:?}"
        );
    }

    let already_isolated: BTreeSet<&str> = table
        .iter()
        .filter_map(|(path, classification)| match classification {
            RouteClassification::AlreadyIsolated => Some(*path),
            _ => None,
        })
        .collect();
    assert_eq!(
        already_isolated,
        BTreeSet::from([
            "/app/home/api/removals",
            "/app/home/api/removals/group",
            "/api/health/full",
            "/app/settings/api/bluesky",
            "/app/settings/api/home-assistant",
            "/app/settings/api/lunchmoney",
            "/app/settings/api/bluesky/media/{id}",
            "/app/settings/api/bluesky/signin/{id}",
            "/app/thinking/api/pace",
        ]),
        "AlreadyIsolated routes must run their journal reads off the async executor"
    );

    let no_qualifying: Vec<&str> = table
        .iter()
        .filter_map(|(path, classification)| match classification {
            RouteClassification::NoQualifyingWork => Some(*path),
            _ => None,
        })
        .collect();
    assert_eq!(
        no_qualifying.len(),
        64,
        "NoQualifyingWork must have exactly 64 routes"
    );
}

fn shares_counts_run(role: OwnerReadRole) -> bool {
    matches!(
        role,
        OwnerReadRole::TranscriptsIndex | OwnerReadRole::TranscriptsMonthStats
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn owner_read_homogeneous_isolation() {
    let _lock = TEST_LOCK.lock().await;
    let fixture = Fixture::new();
    let journal_root = fixture.path();

    for &role in OwnerReadRole::ALL {
        test_hooks::reset();
        test_hooks::hold(role);
        let uri = role.probe_uri();
        // Identical GETs on a coalesced route share one run, so only a distinct
        // query is sure to hold a second blocking task. Transcript counts share
        // one run per journal whatever the query, so those roles hold one.
        let held_tasks = if shares_counts_run(role) { 1 } else { 2 };
        let separator = if uri.contains('?') { '&' } else { '?' };
        let second_uri = format!("{uri}{separator}isolation=second");

        let root1 = journal_root.clone();
        let handle1 = tokio::spawn(async move { get(uri, &root1).await });
        let root2 = journal_root.clone();
        let handle2 = tokio::spawn(async move { get(&second_uri, &root2).await });

        tokio::time::timeout(
            Duration::from_secs(5),
            tokio::task::spawn_blocking(move || {
                test_hooks::wait_entered(role, held_tasks);
            }),
        )
        .await
        .unwrap_or_else(|_| panic!("wait_entered timed out for role {role:?} at URI {uri}"))
        .expect("wait_entered join handle");

        let shell_root = journal_root.clone();
        let shell_res = tokio::time::timeout(Duration::from_secs(5), async move {
            get("/api/shell", &shell_root).await
        })
        .await
        .expect("GET /api/shell timed out while blocking tasks were held");

        assert_eq!(
            shell_res.0,
            StatusCode::OK,
            "GET /api/shell must succeed with 200 while {role:?} is held"
        );

        test_hooks::release(role);

        let _ = tokio::time::timeout(Duration::from_secs(5), handle1)
            .await
            .expect("slow request 1 timed out")
            .expect("join handle 1");
        let _ = tokio::time::timeout(Duration::from_secs(5), handle2)
            .await
            .expect("slow request 2 timed out")
            .expect("join handle 2");

        test_hooks::reset();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn owner_read_mixed_isolation() {
    let _lock = TEST_LOCK.lock().await;
    test_hooks::reset();
    let fixture = Fixture::new();
    let journal_root = fixture.path();

    for &role in OwnerReadRole::ALL {
        test_hooks::hold(role);
    }

    let mut handles = Vec::new();
    for &role in OwnerReadRole::ALL {
        let uri = role.probe_uri();
        let root = journal_root.clone();
        handles.push(tokio::spawn(async move { get(uri, &root).await }));
    }

    for &role in OwnerReadRole::ALL {
        if shares_counts_run(role) {
            continue;
        }
        let uri = role.probe_uri();
        tokio::time::timeout(
            Duration::from_secs(5),
            tokio::task::spawn_blocking(move || {
                test_hooks::wait_entered(role, 1);
            }),
        )
        .await
        .unwrap_or_else(|_| panic!("wait_entered timed out for role {role:?} at URI {uri}"))
        .expect("wait_entered join handle");
    }

    // Whichever transcript counts request opens the run holds it for both.
    tokio::time::timeout(Duration::from_secs(5), async {
        while OwnerReadRole::ALL
            .iter()
            .filter(|role| shares_counts_run(**role))
            .all(|role| test_hooks::entered(*role) == 0)
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("no transcript counts request entered its run");

    let shell_root = journal_root.clone();
    let shell_res = tokio::time::timeout(Duration::from_secs(5), async move {
        get("/api/shell", &shell_root).await
    })
    .await
    .expect("GET /api/shell timed out while all 47 roles were held");

    assert_eq!(
        shell_res.0,
        StatusCode::OK,
        "GET /api/shell must succeed with 200 while all 47 roles are held"
    );

    test_hooks::release_all();

    for handle in handles {
        let _ = tokio::time::timeout(Duration::from_secs(5), handle)
            .await
            .expect("task timed out after release_all")
            .expect("join handle");
    }

    test_hooks::reset();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn owner_read_panic_recovery_returns_500_zero_byte_body() {
    let _lock = TEST_LOCK.lock().await;
    let fixture = Fixture::new();
    let journal_root = fixture.path();

    for &role in OwnerReadRole::ALL {
        test_hooks::reset();
        test_hooks::panic(role);

        let (status, body) = get(role.probe_uri(), &journal_root).await;
        assert_eq!(
            status,
            StatusCode::INTERNAL_SERVER_ERROR,
            "Role {role:?} must return 500 on worker panic"
        );
        assert!(
            body.is_empty(),
            "Role {role:?} on panic must return 0-byte body, got {} bytes: {:?}",
            body.len(),
            String::from_utf8_lossy(&body)
        );
        test_hooks::reset();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn owner_read_admission_unestablished_and_corrupt_config() {
    let _lock = TEST_LOCK.lock().await;

    // 1. Unestablished journal (no setup completed)
    let unestablished_dir = tempfile::TempDir::new_in("/var/tmp").expect("unestablished tempdir");
    let unestablished_root = unestablished_dir.path();
    for &role in OwnerReadRole::ALL {
        test_hooks::reset();
        let uri = role.probe_uri();
        let (status, headers, _body) = get_response(uri, unestablished_root).await;
        assert_eq!(
            status,
            StatusCode::FOUND,
            "Unestablished journal for role {role:?} at {uri} must return 302 Found"
        );
        assert_eq!(
            headers.get(header::LOCATION).and_then(|h| h.to_str().ok()),
            Some("/init"),
            "Unestablished journal for role {role:?} must redirect to /init"
        );
        assert_eq!(
            test_hooks::entered(role),
            0,
            "Role {role:?} must not enter blocking hook on unestablished journal"
        );
    }

    // 2. Corrupt journal.json
    let corrupt_dir = tempfile::TempDir::new_in("/var/tmp").expect("corrupt tempdir");
    let corrupt_root = corrupt_dir.path();
    fs::create_dir_all(corrupt_root.join("config")).expect("config dir");
    fs::write(corrupt_root.join("config/journal.json"), b"{not json")
        .expect("corrupt config write");

    for &role in OwnerReadRole::ALL {
        test_hooks::reset();
        let uri = role.probe_uri();
        let (status, _headers, body) = get_response(uri, corrupt_root).await;
        assert_eq!(
            status,
            StatusCode::INTERNAL_SERVER_ERROR,
            "Corrupt config for role {role:?} at {uri} must return 500"
        );
        if uri.trim_matches('/').split('/').any(|s| s == "api") {
            let val: Value = serde_json::from_slice(&body).unwrap_or_else(|_| {
                panic!("Role {role:?} at {uri} should return JSON error envelope")
            });
            assert_eq!(
                val["reason_code"], "corrupt_config",
                "Role {role:?} at {uri} should return reason_code corrupt_config"
            );
        }
        assert_eq!(
            test_hooks::entered(role),
            0,
            "Role {role:?} must not enter blocking hook on corrupt journal"
        );
    }

    test_hooks::reset();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn owner_read_cheap_admission_checks_stay_async() {
    let _lock = TEST_LOCK.lock().await;
    test_hooks::reset();
    let fixture = Fixture::new();
    let journal_root = fixture.path();

    // 1. SpeakersPeopleSearch with empty query -> returns 200 without entering hook
    let (status, body) = get("/app/speakers/api/people/search?q=", &journal_root).await;
    assert_eq!(status, StatusCode::OK);
    let v: Value = serde_json::from_slice(&body).expect("json body");
    assert_eq!(v["query"], "");
    assert_eq!(v["people"], serde_json::json!([]));
    assert_eq!(
        test_hooks::entered(OwnerReadRole::SpeakersPeopleSearch),
        0,
        "Empty people search should stay async"
    );

    // 2. SpeakersServeAudio with invalid day format -> returns 404 without entering hook
    let (status, _) = get(
        "/app/speakers/api/serve_audio/bad-day/audio.wav",
        &journal_root,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::SpeakersServeAudio),
        0,
        "Invalid day audio serve should stay async"
    );

    // 3. TranscriptsServeFile with invalid day format -> returns 404 without entering hook
    let (status, _) = get(
        "/app/transcripts/api/serve_file/bad-day/raw.jsonl",
        &journal_root,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::TranscriptsServeFile),
        0,
        "Invalid day transcripts serve should stay async"
    );

    // 4. Speakers Month Stats with invalid month format -> returns 400 without entering hook
    let (status, _) = get("/app/speakers/api/stats/invalid_month", &journal_root).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::SpeakersMonthStats),
        0,
        "Invalid month speakers stats should stay async"
    );

    // 5. Transcripts Month Stats with invalid month format -> returns 400 without entering hook
    let (status, _) = get("/app/transcripts/api/stats/invalid_month", &journal_root).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::TranscriptsMonthStats),
        0,
        "Invalid month transcripts stats should stay async"
    );

    // 6. Stats Calendar with invalid month format -> returns 400 without entering hook
    let (status, _) = get("/app/stats/api/stats/invalid_month", &journal_root).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::StatsMonthStats),
        0,
        "Invalid month stats calendar should stay async"
    );

    // 7. Health Logs with missing/invalid path -> returns 400 without entering hook
    let (status, _) = get("/app/health/api/log?path=invalid", &journal_root).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::HealthLog),
        0,
        "Invalid health log path should stay async"
    );

    // 8. Health Pipeline without day -> returns 400 without entering hook
    let (status, _) = get("/api/health/pipeline", &journal_root).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::HealthPipeline),
        0,
        "Missing health pipeline day should stay async"
    );

    // 9. TranscriptsBrowserDay with invalid day -> returns 404 without entering hook
    let (status, _) = get("/app/transcripts/api/browser/day/20260230", &journal_root).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::TranscriptsBrowserDay),
        0,
        "Invalid calendar day on browser/day should stay async"
    );

    // 10. TranscriptsBrowserWindow with invalid picks -> returns 400 without entering hook
    for bad_uri in [
        "/app/transcripts/api/browser/window/20260901?mode=picks&picks=[]",
        "/app/transcripts/api/browser/window/20260901?mode=picks&picks=not-json",
        "/app/transcripts/api/browser/window/20260901?mode=window&from_min=120&to_min=60",
    ] {
        let (status, _) = get(bad_uri, &journal_root).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad_uri}");
    }
    assert_eq!(
        test_hooks::entered(OwnerReadRole::TranscriptsBrowserWindow),
        0,
        "Invalid query params on browser/window should stay async"
    );

    // 11. TranscriptsBrowserCompare with invalid interval -> returns 400 without entering hook
    let (status, _) = get(
        "/app/transcripts/api/browser/compare/20260901?from_min=60&to_min=60",
        &journal_root,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::TranscriptsBrowserCompare),
        0,
        "Invalid interval on browser/compare should stay async"
    );

    // 12. TranscriptsBrowserThumb with unsupported width -> returns 400 without entering hook
    let (status, _) = get(
        "/app/transcripts/api/browser/thumb/20260901/photos/090000_0?file=original.jpg&w=999",
        &journal_root,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::TranscriptsBrowserThumb),
        0,
        "Unsupported width on browser/thumb should stay async"
    );

    // 13. Thinking cheap parameter checks stay async
    for (uri, role) in [
        (
            "/app/thinking/api/stats/invalid_month",
            OwnerReadRole::ThinkingMonthStats,
        ),
        (
            "/app/thinking/api/talents/bad-day",
            OwnerReadRole::ThinkingTalentsDay,
        ),
        (
            "/app/thinking/api/output/bad-day/x.md",
            OwnerReadRole::ThinkingOutput,
        ),
        (
            "/app/thinking/api/providers?local_model=bogus",
            OwnerReadRole::ThinkingProviders,
        ),
        (
            "/app/thinking/api/local/availability?model=bogus",
            OwnerReadRole::ThinkingLocalAvailability,
        ),
        (
            "/app/thinking/api/local/bootstrap/status?model=bogus",
            OwnerReadRole::ThinkingLocalBootstrapStatus,
        ),
    ] {
        let (status, _) = get(uri, &journal_root).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(
            test_hooks::entered(role),
            0,
            "Invalid request {uri} for {role:?} should stay async"
        );
    }

    // 14. Activities records and Experiences cheap validation stays async
    for (uri, expected_status, role) in [
        (
            "/app/activities/api/experiences?limit=0",
            StatusCode::BAD_REQUEST,
            OwnerReadRole::ExperiencesList,
        ),
        (
            "/app/activities/api/experiences?limit=abc",
            StatusCode::BAD_REQUEST,
            OwnerReadRole::ExperiencesList,
        ),
        (
            "/app/activities/api/experiences?from=bad-day",
            StatusCode::NOT_FOUND,
            OwnerReadRole::ExperiencesList,
        ),
        (
            "/app/activities/api/experiences?to=bad-day",
            StatusCode::NOT_FOUND,
            OwnerReadRole::ExperiencesList,
        ),
        (
            "/app/activities/api/experiences?before=bad-day",
            StatusCode::NOT_FOUND,
            OwnerReadRole::ExperiencesList,
        ),
        (
            "/app/activities/api/experiences/stats/invalid_month",
            StatusCode::BAD_REQUEST,
            OwnerReadRole::ExperiencesMonthStats,
        ),
        (
            "/app/activities/api/day/bad-day/experiences",
            StatusCode::NOT_FOUND,
            OwnerReadRole::ExperiencesDay,
        ),
        (
            "/app/activities/api/day/bad-day/experience/exp_1",
            StatusCode::NOT_FOUND,
            OwnerReadRole::ExperiencesDetail,
        ),
        (
            "/app/activities/api/day/bad-day/experience/exp_1/share-preview",
            StatusCode::NOT_FOUND,
            OwnerReadRole::ExperiencesSharePreview,
        ),
        (
            "/app/activities/api/day/20260901/record/span_1",
            StatusCode::NOT_FOUND,
            OwnerReadRole::ActivitiesRecordDetail,
        ),
    ] {
        let (status, _) = get(uri, &journal_root).await;
        assert_eq!(status, expected_status, "{uri}");
        assert_eq!(
            test_hooks::entered(role),
            0,
            "Invalid request {uri} for {role:?} should stay async"
        );
    }

    // 15. Share preview resolves missing experience (404) before checking tier (400) inside blocking
    let (status, _) = get(
        "/app/activities/api/day/20260901/experience/missing_exp/share-preview?tier=bogus",
        &journal_root,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(
        test_hooks::entered(OwnerReadRole::ExperiencesSharePreview),
        1,
        "Missing experience + bogus tier must enter blocking and preserve 404 over 400"
    );
    test_hooks::reset();
}

struct TwoWorkerHttpServer {
    addr: std::net::SocketAddr,
    stop: Option<std::sync::mpsc::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl TwoWorkerHttpServer {
    fn start(journal_root: &Path) -> Self {
        let root = journal_root.to_path_buf();
        let (addr_tx, addr_rx) = std::sync::mpsc::channel();
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<()>();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .expect("two-worker server runtime");
            let app = router(root);
            let (addr, accept_task) = runtime.block_on(async move {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
                    .await
                    .expect("bind loopback");
                let addr = listener.local_addr().expect("local addr");
                let task = tokio::spawn(async move {
                    let builder = solstone_core_convey_http::serve::tcp_builder();
                    loop {
                        let Ok((stream, _)) = listener.accept().await else {
                            break;
                        };
                        let app = app.clone();
                        let b = builder.clone();
                        tokio::spawn(async move {
                            let _ = solstone_core_convey_http::serve::serve_connection(
                                stream,
                                app,
                                solstone_core_convey_http::identity::AccessBasis::Localhost,
                                &b,
                            )
                            .await;
                        });
                    }
                });
                (addr, task)
            });
            addr_tx.send(addr).expect("server addr");
            let _ = stop_rx.recv();
            accept_task.abort();
            runtime.shutdown_timeout(Duration::from_secs(2));
        });
        let addr = addr_rx.recv().expect("server starts");
        Self {
            addr,
            stop: Some(stop_tx),
            thread: Some(thread),
        }
    }
}

impl Drop for TwoWorkerHttpServer {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn seed_person(journal_root: &Path, id: &str, name: &str, is_principal: bool) {
    let dir = journal_root.join("entities").join(id);
    fs::create_dir_all(&dir).expect("entity dir");
    fs::write(
        dir.join("entity.json"),
        serde_json::to_vec(&serde_json::json!({
            "id": id,
            "name": name,
            "type": "Person",
            "is_principal": is_principal,
        }))
        .expect("entity json"),
    )
    .expect("write entity.json");
}

async fn wire_http(addr: std::net::SocketAddr, request_bytes: Vec<u8>) -> (StatusCode, Vec<u8>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let mut stream = tokio::net::TcpStream::connect(addr)
        .await
        .expect("connect loopback server");
    stream
        .write_all(&request_bytes)
        .await
        .expect("write request");
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).await.expect("read response");
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("HTTP response header boundary");
    let head = std::str::from_utf8(&raw[..split]).expect("HTTP status line utf8");
    let code: u16 = head
        .split_whitespace()
        .nth(1)
        .expect("HTTP status code")
        .parse()
        .expect("numeric HTTP status");
    (
        StatusCode::from_u16(code).expect("valid HTTP status"),
        raw[split + 4..].to_vec(),
    )
}

async fn wait_for_hook_count(
    read_count: impl Fn() -> usize,
    expected: usize,
    timeout: Duration,
    label: &str,
) {
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        if read_count() >= expected {
            return;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for {expected} requests to enter {label} (saw {})",
            read_count()
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn speakers_propagate_preview_does_not_stall_trivial_route_on_two_workers() {
    use solstone_core_convey_shell::speakers_attribution::test_hooks as attr_hooks;

    struct ReleaseOnDrop;
    impl Drop for ReleaseOnDrop {
        fn drop(&mut self) {
            attr_hooks::reset();
        }
    }

    let _guard = TEST_LOCK.lock().await;
    attr_hooks::reset();

    let fixture = Fixture::new();
    let journal_root = fixture.path();
    seed_person(&journal_root, "owner", "Owner", true);
    seed_person(&journal_root, "alice", "Alice", false);
    seed_person(&journal_root, "bob", "Bob", false);

    // Declare server before ReleaseOnDrop so hook release always runs before
    // server shutdown if an assertion fails.
    let server = TwoWorkerHttpServer::start(&journal_root);
    let release = ReleaseOnDrop;
    attr_hooks::set_hold_propagate(true);

    let post_body = serde_json::to_vec(&serde_json::json!({
        "old_speaker": "alice",
        "new_speaker": "bob",
        "commit": false,
    }))
    .expect("propagate body");
    let mut post_req = format!(
        "POST /app/speakers/api/propagate-correction HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        post_body.len()
    )
    .into_bytes();
    post_req.extend_from_slice(&post_body);

    let addr = server.addr;
    let p1 = tokio::spawn(wire_http(addr, post_req.clone()));
    let p2 = tokio::spawn(wire_http(addr, post_req));

    wait_for_hook_count(
        attr_hooks::entered_hold_propagate,
        2,
        Duration::from_secs(5),
        "speakers_attribution::propagate",
    )
    .await;

    let state_req =
        b"GET /app/speakers/api/state HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            .to_vec();
    let (state_status, _) =
        tokio::time::timeout(Duration::from_secs(2), wire_http(addr, state_req))
            .await
            .expect(
                "GET /app/speakers/api/state must not stall while 2 propagate previews are held",
            );
    assert_eq!(state_status, StatusCode::OK);

    drop(release);
    for task in [p1, p2] {
        let (status, body) = tokio::time::timeout(Duration::from_secs(5), task)
            .await
            .expect("propagate finishes after release")
            .expect("propagate task joins");
        assert_eq!(status, StatusCode::OK);
        let parsed: Value = serde_json::from_slice(&body).expect("propagate json");
        assert_eq!(parsed["status"], "preview", "{parsed}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn speakers_owner_confirm_does_not_stall_trivial_route_on_two_workers() {
    use solstone_core_convey_shell::speakers_owner_write::test_hooks as owner_hooks;

    struct ReleaseOnDrop;
    impl Drop for ReleaseOnDrop {
        fn drop(&mut self) {
            owner_hooks::reset();
        }
    }

    let _guard = TEST_LOCK.lock().await;
    owner_hooks::reset();

    let fixture = Fixture::new();
    let journal_root = fixture.path();
    seed_person(&journal_root, "owner", "Owner", true);

    let server = TwoWorkerHttpServer::start(&journal_root);
    let release = ReleaseOnDrop;
    owner_hooks::set_hold_confirm_or_reject(true);

    let post_body = serde_json::to_vec(&serde_json::json!({
        "version": "20260808T100000Z",
        "samples": [],
    }))
    .expect("owner confirm body");
    let mut post_req = format!(
        "POST /app/speakers/api/owner/confirm HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        post_body.len()
    )
    .into_bytes();
    post_req.extend_from_slice(&post_body);

    let addr = server.addr;
    let p1 = tokio::spawn(wire_http(addr, post_req.clone()));
    let p2 = tokio::spawn(wire_http(addr, post_req));

    wait_for_hook_count(
        owner_hooks::entered_hold_confirm_or_reject,
        2,
        Duration::from_secs(5),
        "speakers_owner_write::confirm",
    )
    .await;

    let state_req =
        b"GET /app/speakers/api/state HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            .to_vec();
    let (state_status, _) =
        tokio::time::timeout(Duration::from_secs(2), wire_http(addr, state_req))
            .await
            .expect(
                "GET /app/speakers/api/state must not stall while 2 owner/confirm writes are held",
            );
    assert_eq!(state_status, StatusCode::OK);

    drop(release);
    for task in [p1, p2] {
        let (status, body) = tokio::time::timeout(Duration::from_secs(5), task)
            .await
            .expect("owner confirm finishes after release")
            .expect("owner confirm task joins");
        assert_ne!(
            status,
            StatusCode::INTERNAL_SERVER_ERROR,
            "owner confirm must not fail with 500: {}",
            String::from_utf8_lossy(&body)
        );
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn link_and_network_clients_and_devices_isolate_and_preserve_parity_and_refusals() {
    let _guard = TEST_LOCK.lock().await;
    test_hooks::reset();

    let fixture = Fixture::new();
    let journal_root = fixture.path();

    // Seed a non-empty paired client with description, activity, and own-capture segment receipt
    // so `/app/link/api/*` and `/app/network/api/*` exercise clients::list, CarriedLookup,
    // FixedClock, HostLabelOverride, and network::devices end-to-end across spawn_blocking.
    let cid = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
    fs::create_dir_all(journal_root.join("link")).expect("link dir");
    fs::write(
        journal_root.join("link/authorized_clients.json"),
        serde_json::json!([
            {
                "fingerprint": cid,
                "device_label": "Field Phone",
                "paired_at": "2026-09-01T00:00:00Z",
                "instance_id": "device-instance",
                "role": "observer",
                "network": "home",
                "client_label": "Phone",
                "label_ordinal": 1,
                "kind": "cert"
            }
        ])
        .to_string(),
    )
    .expect("authorized_clients");
    fs::write(
        journal_root.join("link/devices.json"),
        serde_json::json!({
            cid: {
                "last_seen_at": "2026-09-01T00:10:00Z",
                "last_accepted_ingest_at": "2026-09-01T00:09:00Z",
                "last_accepted_segment": {"day": "20260901", "name": "090000_60"}
            }
        })
        .to_string(),
    )
    .expect("devices.json");
    let seg_dir = journal_root.join("chronicle/20260901/phone_audio/090000_60");
    fs::create_dir_all(&seg_dir).expect("seg dir");
    fs::create_dir_all(journal_root.join("streams")).expect("streams dir");
    fs::write(
        journal_root.join("streams/phone_audio.json"),
        serde_json::json!({
            "name": "phone_audio",
            "kind": "observer",
            "created_at": 1_788_220_800_i64,
            "seq": 1,
            "cid": cid,
            "source": "audio"
        })
        .to_string(),
    )
    .expect("stream record");

    let fixed_now = jiff::Timestamp::from_millisecond(1_788_300_000_000).expect("fixed now");
    let app = solstone_core_convey_shell::read_only_router(
        journal_root.clone(),
        Some(fixed_now),
        Vec::new(),
    )
    .layer(axum::Extension(
        solstone_core_convey_shell::HostLabelOverride("audit-host".to_owned()),
    ));

    let call = |uri: &str| {
        let app = app.clone();
        let uri = uri.to_owned();
        async move {
            let resp = app
                .oneshot(
                    Request::get(&uri)
                        .header(header::HOST, "localhost")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            let status = resp.status();
            let body = to_bytes(resp.into_body(), usize::MAX)
                .await
                .expect("body")
                .to_vec();
            (status, body)
        }
    };

    // Verify both `/app/link/api/*` aliases enter their OwnerReadRole blocking pool hooks
    // and match `/app/network/api/*` byte-for-byte with non-empty client/device payloads.
    for (network_uri, link_uri, role, list_key) in [
        (
            "/app/network/api/clients",
            "/app/link/api/clients",
            OwnerReadRole::NetworkClients,
            "clients",
        ),
        (
            "/app/network/api/devices",
            "/app/link/api/devices",
            OwnerReadRole::NetworkDevices,
            "devices",
        ),
    ] {
        test_hooks::reset();
        let (net_status, net_body) = call(network_uri).await;
        assert_eq!(net_status, StatusCode::OK, "{network_uri}");
        assert_eq!(test_hooks::entered(role), 1, "{network_uri}");
        let parsed: Value = serde_json::from_slice(&net_body).expect("json body");
        assert_eq!(
            parsed[list_key].as_array().map(Vec::len),
            Some(1),
            "{network_uri} must return seeded client"
        );

        test_hooks::reset();
        let (link_status, link_body) = call(link_uri).await;
        assert_eq!(link_status, StatusCode::OK, "{link_uri}");
        assert_eq!(test_hooks::entered(role), 1, "{link_uri}");
        assert_eq!(link_body, net_body, "{link_uri} vs {network_uri}");
    }

    // Verify 503 refusal parity on malformed authorization ledger across all 4 routes.
    fs::write(journal_root.join("link/authorized_clients.json"), b"{bad").expect("bad ledger");
    for uri in [
        "/app/network/api/clients",
        "/app/link/api/clients",
        "/app/network/api/devices",
        "/app/link/api/devices",
    ] {
        let (status, body) = get(uri, &journal_root).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{uri}");
        let parsed: Value = serde_json::from_slice(&body).expect("refusal json");
        assert_eq!(
            parsed["reason_code"], "authorization_ledger_malformed",
            "{uri}"
        );
    }
}
