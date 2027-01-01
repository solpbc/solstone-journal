// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Router-free assembly for the home pulse and briefing payloads.

use std::collections::BTreeSet;

use jiff::{Timestamp, ZonedDateTime};
use serde_json::{Map, Value, json};
use solstone_core_entity::read_journal_principal;
use solstone_core_facets::{ConnectionsHorizon, read_connections_horizon};
use solstone_core_journal_io::paths::{PathOrDay, read_day_segments};

use crate::HomeContext;
use crate::connections::build_connections_card_in;
use crate::formatting::{format_gap_links_in, format_processing_summary_in, relative_time_ago};
use crate::health_glance::{
    build_health_glance_with_integrity_in, integrity_slot_from_receipt, search_index_issue,
    unassessed_has_reason,
};
use crate::needs_you::{classify_needs_you, classify_owner_voice_needs_in, needs_dedup_key};
use crate::readers::{
    briefing_freshness, briefing_lateness_state, collect_activities,
    collect_top_activities_yesterday, compute_briefing_phase, count_journal_age_days, first_import,
    get_capture_health, last_observe_relative_seconds, load_awareness, load_backlog_source,
    load_briefing, load_connections_network, load_flow_md, load_pulse_narrative_at,
    overnight_window_passed, read_attention, read_home_day, render_briefing_sections,
    resolve_owner_voice_tier, summarize_pipeline_day,
};

const FIRST_WEEK_FRAMING_ID: &str = "journal.window.home.welcome.first.week.framing";

/// Complete pre-route pulse context. The instant stays typed until projection.
///
/// `now` is the wall clock the surface reads — the instant in the journal's
/// local day coordinate. Its only consumer compares it against local activity
/// end times, so a UTC wall clock would misjudge which events are past.
struct PulseContext {
    fields: Map<String, Value>,
    now: ZonedDateTime,
}

impl PulseContext {
    fn into_pulse_payload(mut self) -> Value {
        self.fields.remove("show_welcome");
        self.fields
            .insert("now".to_owned(), format_now(&self.now).into());
        if let Some(attention) = self.fields.get("attention").and_then(Value::as_object) {
            self.fields.insert(
                "attention".to_owned(),
                json!({
                    "placeholder_text": attention.get("placeholder_text").cloned().unwrap_or(Value::Null),
                    "context_lines": attention.get("context_lines").cloned().unwrap_or_else(|| json!([])),
                }),
            );
        }
        Value::Object(self.fields)
    }
}

/// Assemble all fields used by the Python home context in its build order.
fn build_pulse_context(
    context: &HomeContext,
    account_time: Option<jiff::Timestamp>,
    index_issue: Option<Value>,
) -> PulseContext {
    let account = account_time.map(|now| {
        HomeContext::with_zone(context.journal_root(), now, context.zone().clone())
            .with_locale(context.locale())
    });
    let account_context = account.as_ref().unwrap_or(context);
    let latest = account_time.map(|instant| instant.as_millisecond());
    let today = account_context.today();
    let yesterday = account_context.yesterday();
    let journal_age_days = count_journal_age_days(context);
    let mut capture_health = get_capture_health(context);
    if unassessed_has_reason(&capture_health, "awaiting_first_delivery")
        && let Some(import) = first_import(context, &capture_health)
    {
        capture_health["import"] = import;
    }
    let awareness = load_awareness(context);
    let attention_source = read_attention(context, &awareness);
    let attention = attention_source
        .as_ref()
        .map(|notice| notice.project(context.locale()))
        .unwrap_or(Value::Null);
    let day_observation = read_home_day(account_context, &today).unwrap_or_default();
    let observed_segments = day_observation.stats.transcript_segments;
    let segment_count = observed_segments.unwrap_or(0);
    let facet_data = if day_observation.facet_data.is_null() {
        json!({})
    } else {
        day_observation.facet_data
    };
    let flow = load_flow_md(account_context, &today, latest);
    let flow_updated_at = flow.updated_at.and_then(|timestamp| {
        Timestamp::new(timestamp as i64, 0)
            .ok()
            .map(solstone_core_time::utc_rfc3339)
    });
    let narrative = load_pulse_narrative_at(account_context, &today, latest);
    let (
        narrative_content,
        narrative_updated_at,
        narrative_source,
        narrative_header,
        pulse_needs,
        narrative_window,
        narrative_run,
    ) = if let Some(content) = narrative.content {
        (
            Some(content),
            narrative.updated_at,
            "pulse",
            "pulse",
            narrative.needs.into_iter().map(Value::String).collect(),
            serde_json::to_value(narrative.window).unwrap_or(Value::Null),
            narrative.run,
        )
    } else {
        (
            flow.content.clone(),
            flow_updated_at.clone(),
            "flow",
            "today's flow",
            Vec::new(),
            Value::Null,
            None,
        )
    };
    let activities = collect_activities(account_context, &today, latest);
    let latest_weekly_reflection = account
        .as_ref()
        .map_or_else(|| crate::weekly::card(context), crate::weekly::card_at);
    let horizon = if account_time.is_none() {
        read_connections_horizon(context.journal_root())
    } else {
        None
    };
    let connections = load_connections_card(context, horizon, account_time);
    let last_observe_relative = last_observe_relative_seconds(context)
        .map(|seconds| relative_time_ago(seconds as f64, context.locale()));

    let briefing = Briefing::read(
        context,
        account_context,
        &today,
        &yesterday,
        segment_count,
        last_observe_relative.is_some(),
    );
    let body_data = briefing.body_data;
    let reflection_state = latest_weekly_reflection
        .get("state")
        .and_then(Value::as_str);
    // A journal holding body data or yesterday experiences isn't empty, even on a day with no lines.
    let show_welcome = !body_data
        && briefing.experiences.is_empty()
        && narrative_content.is_none()
        && activities.is_empty()
        && !briefing.exists
        && attention.is_null()
        && pulse_needs.is_empty()
        && !matches!(reflection_state, Some("week") | Some("unreadable"))
        && !(account_time.is_some() && connections["state"] == "ok");

    let mut needs_keys = BTreeSet::new();
    if let Some(notice) = &attention_source {
        let key = if context.locale() == solstone_core_window_catalog::ENGLISH {
            needs_dedup_key(&attention)
        } else {
            needs_dedup_key(&notice.project(solstone_core_window_catalog::ENGLISH))
        };
        needs_keys.insert(key);
    }
    let mut needs_you_items = classify_needs_you(&attention);
    let owner_voice_outcome = resolve_owner_voice_tier(context);
    let mut owner_voice_candidate_ready = false;
    if let Some(outcome) = owner_voice_outcome.clone()
        && let Some(voice_item) = classify_owner_voice_needs_in(
            outcome,
            || {
                let setup = solstone_core_speaker_resolve::owner_voice::owner_voice_setup(
                    context.journal_root(),
                );
                if matches!(
                    setup,
                    solstone_core_speaker_resolve::owner_voice::OwnerVoiceSetup::CandidateReady
                ) {
                    owner_voice_candidate_ready = true;
                }
                setup
            },
            // The date as the owner's clock will read it then, at that day's
            // own offset.
            |at| {
                let day = at.to_zoned_datetime(context.zone().clone()).date();
                let locale = context.locale();
                let weekday = format!(
                    "journal.window.date.weekdays.short.{}",
                    day.strftime("%a").to_string().to_ascii_lowercase()
                );
                let month = format!(
                    "journal.window.date.months.short.{}",
                    day.strftime("%b").to_string().to_ascii_lowercase()
                );
                solstone_core_window_catalog::strings(
                    locale,
                    "journal.window.home.needs.voice.next.look.date",
                    [
                        (
                            "weekday",
                            &solstone_core_window_catalog::text(locale, &weekday),
                        ),
                        ("month", &solstone_core_window_catalog::text(locale, &month)),
                        ("day", &day.day().to_string()),
                    ],
                )
            },
            context.locale(),
        )
        // Teaching works from transcribed lines, and here there are none yet.
        && !(voice_item["source_id"] == crate::needs_you::SOURCE_ID_OWNER_VOICE_NOT_ESTABLISHED
            && crate::readers::speech_waits(context.journal_root()))
    {
        let key = needs_dedup_key(&voice_item);
        if needs_keys.insert(key) {
            needs_you_items.push(voice_item);
        }
    }
    let pin_candidates = collect_pin_candidates(
        context.journal_root(),
        body_data,
        owner_voice_candidate_ready,
    );
    let brain = crate::readers::build_brain_snapshot(context);
    let transcription_issue = solstone_core_thinking::read_config(context.journal_root())
        .ok()
        .and_then(|config| {
            crate::readers::transcription_processing_issue(
                context.journal_root(),
                &config,
                brain.pointer("/identity/lane").and_then(Value::as_str),
                context.locale(),
            )
        });
    let backlog = load_backlog_source(context);
    let integrity_receipt =
        solstone_core_system_health::read_integrity_receipt(context.journal_root());
    let health_glance = build_health_glance_with_integrity_in(
        &capture_health,
        last_observe_relative.as_deref(),
        &backlog,
        &brain,
        context.now_utc,
        transcription_issue.as_ref(),
        index_issue.as_ref(),
        Some(&integrity_receipt),
        context.locale(),
    );
    let integrity = integrity_slot_from_receipt(&integrity_receipt, context.locale());
    let yesterday_processing =
        summarize_yesterday_processing(context, journal_age_days).map(|mut summary| {
            if account.is_some() {
                summary["analysis_day"] = context.yesterday().into();
            }
            summary
        });
    let mut fields = Map::new();
    fields.insert("today".to_owned(), today.into());
    fields.insert("briefing_analysis_day".to_owned(), yesterday.clone().into());
    fields.insert("now".to_owned(), Value::Null);
    fields.insert("health_glance".to_owned(), health_glance);
    fields.insert("integrity".to_owned(), integrity);
    fields.insert("capture_health".to_owned(), capture_health);
    fields.insert("attention".to_owned(), attention);
    fields.insert("segment_count".to_owned(), json!(observed_segments));
    fields.insert("facet_data".to_owned(), facet_data);
    fields.insert("narrative_content".to_owned(), narrative_content.into());
    fields.insert(
        "narrative_updated_at".to_owned(),
        narrative_updated_at.into(),
    );
    fields.insert("narrative_window".to_owned(), narrative_window);
    fields.insert("narrative_run".to_owned(), narrative_run.into());
    fields.insert("narrative_source".to_owned(), narrative_source.into());
    fields.insert("narrative_header".to_owned(), narrative_header.into());
    fields.insert("pulse_needs".to_owned(), Value::Array(pulse_needs));
    fields.insert("flow_content".to_owned(), flow.content.into());
    fields.insert("flow_updated_at".to_owned(), flow_updated_at.into());
    fields.insert("activities".to_owned(), Value::Array(activities));
    fields.insert("needs_you_items".to_owned(), Value::Array(needs_you_items));
    let saved_lane = briefing.saved_lane();
    fields.insert("briefing_sections".to_owned(), briefing.sections);
    fields.insert("briefing_body".to_owned(), Value::Array(briefing.body));
    fields.insert(
        "briefing_experiences".to_owned(),
        Value::Array(briefing.experiences),
    );
    fields.insert("briefing_meta".to_owned(), briefing.meta);
    fields.insert("briefing_phase".to_owned(), briefing.phase.into());
    fields.insert("briefing_saved_lane".to_owned(), saved_lane);
    fields.insert("briefing_lateness".to_owned(), briefing.lateness);
    fields.insert("briefing_exists".to_owned(), briefing.exists.into());
    fields.insert("briefing_run".to_owned(), briefing.run.into());
    let sometimes = usize::from(briefing.waiting_speech.is_some());
    if let Some(waiting) = briefing.waiting_speech {
        fields.insert("briefing_waiting_speech".to_owned(), waiting);
    }
    fields.insert(
        "latest_weekly_reflection".to_owned(),
        latest_weekly_reflection,
    );
    fields.insert(
        "yesterday_processing".to_owned(),
        yesterday_processing.into(),
    );
    fields.insert("connections".to_owned(), connections);
    fields.insert("show_welcome".to_owned(), show_welcome.into());
    fields.insert("journal_age_days".to_owned(), journal_age_days.into());
    // A quiet count for the Entities duplicate review: never a need, a notice
    // or anything the health glance reads.
    fields.insert(
        "possible_duplicates_count".to_owned(),
        possible_duplicates_count(context.journal_root()).into(),
    );
    fields.insert("pin_candidates".to_owned(), Value::Array(pin_candidates));
    fields.insert(
        "home_state".to_owned(),
        if show_welcome { "welcome" } else { "active" }.into(),
    );
    fields.insert(
        "welcome_framing".to_owned(),
        if show_welcome && journal_age_days <= 7 {
            Value::String(solstone_core_window_catalog::text(
                context.locale(),
                FIRST_WEEK_FRAMING_ID,
            ))
        } else {
            Value::Null
        },
    );
    debug_assert_eq!(fields.len(), 38 + sometimes);
    PulseContext {
        fields,
        now: account_context.now_local(),
    }
}

/// The possible duplicate pairs the Entities review shows now; 0 when the
/// suggestions can't be read.
fn possible_duplicates_count(journal: &std::path::Path) -> usize {
    solstone_core_entities::count_possible_duplicates(journal).unwrap_or_else(|error| {
        log::warn!("home: possible duplicates not counted: {error}");
        0
    })
}

fn collect_pin_candidates(
    journal: &std::path::Path,
    body_data: bool,
    owner_voice_candidate_ready: bool,
) -> Vec<Value> {
    let mut candidates = Vec::new();
    if body_data {
        candidates.push(json!({"view": "body", "kind": "body"}));
    }
    if let Some(kind) = map_pin_candidate_kind(journal) {
        candidates.push(json!({"view": "map", "kind": kind}));
    }
    if let Some(kind) = speakers_pin_candidate_kind(journal, owner_voice_candidate_ready) {
        candidates.push(json!({"view": "speakers", "kind": kind}));
    }
    if has_any_experience(journal) {
        candidates.push(json!({"view": "experiences", "kind": "experiences"}));
    }
    candidates
}

fn unmuted_declared_facets(journal: &std::path::Path) -> Vec<String> {
    solstone_core_facets::list_declared_facet_names(journal)
        .unwrap_or_default()
        .into_iter()
        .filter(|facet| {
            solstone_core_facets::observe_facet_declaration(journal, facet)
                .ok()
                .flatten()
                .is_none_or(|d| d.muted != Some(true))
        })
        .collect()
}

fn has_any_experience(journal: &std::path::Path) -> bool {
    for facet in unmuted_declared_facets(journal) {
        let Ok(stems) = solstone_core_facets::list_experience_day_stems(journal, &facet) else {
            continue;
        };
        for day in stems.iter().rev() {
            if solstone_core_facets::load_experiences(journal, &facet, day, false)
                .is_ok_and(|rows| !rows.is_empty())
            {
                return true;
            }
        }
    }
    false
}

fn collect_day_experiences(journal: &std::path::Path, day: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    for facet in unmuted_declared_facets(journal) {
        let Ok(exps) =
            solstone_core_facets::load_experiences_overlapping_day(journal, &facet, day, false)
        else {
            continue;
        };
        for exp in exps {
            if exp.hidden {
                continue;
            }
            let href = format!(
                "/app/experiences/{}#{}/{}",
                exp.anchor_day, exp.primary_facet, exp.id
            );
            rows.push((
                exp.started_at.clone(),
                exp.id.clone(),
                json!({
                    "id": exp.id,
                    "primary_facet": exp.primary_facet,
                    "anchor_day": exp.anchor_day,
                    "title": exp.title,
                    "summary": exp.summary,
                    "started_at": exp.started_at,
                    "ended_at": exp.ended_at,
                    "locations": exp.locations,
                    "activity_count": exp.activities.len(),
                    "moment_count": exp.moments.len(),
                    "href": href,
                }),
            ));
        }
    }
    rows.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    rows.into_iter().map(|(_, _, value)| value).collect()
}

fn map_pin_candidate_kind(journal: &std::path::Path) -> Option<&'static str> {
    let store = solstone_core_location::places::PlaceStore::read(journal);
    if store
        .places
        .iter()
        .any(|place| !place.dormant && !place.hidden)
    {
        return Some("places");
    }
    let mut days: Vec<String> = solstone_core_journal_io::day_dirs(journal)
        .map(|map| map.into_keys().collect())
        .unwrap_or_default();
    days.sort_unstable_by(|left, right| right.cmp(left));
    days.truncate(400);
    let mut has_location = false;
    for (idx, day) in days.iter().enumerate() {
        if let Some(record) = solstone_core_location::projection::read_build_record(journal, day) {
            if !record.stays.is_empty() || record.visits > 0 {
                return Some("places");
            }
            if record.readings > 0 {
                has_location = true;
            }
        } else if !has_location
            && idx < 14
            // Only which hint to offer: what reads is enough.
            && let Ok(listed) = read_day_segments(journal, PathOrDay::Day(day), |_| true)
        {
            for segment in listed.segments.into_iter().take(32) {
                if std::fs::symlink_metadata(segment.path().join("location.jsonl"))
                    .is_ok_and(|meta| meta.is_file() && meta.len() > 0)
                {
                    has_location = true;
                    break;
                }
            }
        }
    }
    has_location.then_some("location")
}

fn speakers_pin_candidate_kind(
    journal: &std::path::Path,
    owner_voice_candidate_ready: bool,
) -> Option<&'static str> {
    if owner_voice_candidate_ready {
        return Some("unnamed");
    }
    if solstone_core_speaker_resolve::discovery_cache::load_discovery_cache(journal)
        .and_then(|cache| {
            cache
                .get("clusters")
                .and_then(Value::as_object)
                .map(|clusters| !clusters.is_empty())
        })
        .unwrap_or(false)
    {
        return Some("unnamed");
    }
    let Ok(entries) = std::fs::read_dir(journal.join("entities")) else {
        return None;
    };
    let mut has_named = false;
    for entry in entries.take(512).filter_map(Result::ok) {
        if !entry.file_type().is_ok_and(|ft| ft.is_dir()) {
            continue;
        }
        let Some(dir_name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let has_voiceprints = solstone_core_entity::entity_voiceprints_path(journal, &dir_name)
            .ok()
            .is_some_and(|path| {
                std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file() && meta.len() > 0)
            });
        if !has_voiceprints {
            continue;
        }
        let Ok(solstone_core_entity::IdentityObservation::Present(snap)) =
            solstone_core_entity::observe_entity_identity(journal, &dir_name)
        else {
            continue;
        };
        let entity = snap.value();
        if entity.get("type").and_then(Value::as_str) != Some("Person")
            || entity.get("blocked").and_then(Value::as_bool) == Some(true)
            || solstone_core_entity::identity_is_principal(entity)
        {
            continue;
        }
        let name = entity
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(snap.entity_id())
            .trim();
        if is_placeholder_speaker_label(name, ' ')
            || is_placeholder_speaker_label(snap.entity_id().trim(), '_')
        {
            return Some("unnamed");
        }
        if solstone_core_entity::is_placeholder_name(name) {
            continue;
        }
        has_named = true;
    }
    has_named.then_some("named")
}

fn is_placeholder_speaker_label(value: &str, separator: char) -> bool {
    let lower = value.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("speaker") else {
        return false;
    };
    let trimmed = rest.trim_start_matches(separator);
    trimmed.len() < rest.len() && !trimmed.is_empty() && trimmed.bytes().all(|b| b.is_ascii_digit())
}

/// Project a full context to the public pulse API shape.
pub fn pulse_payload(context: &HomeContext) -> Value {
    pulse_payload_at(context, None)
}

/// Override the account clock for this read while keeping operational status live.
pub fn pulse_payload_at(context: &HomeContext, account_time: Option<jiff::Timestamp>) -> Value {
    pulse_payload_with_search(context, account_time, search_index_issue(context))
}

/// Render a dashboard using its last completed search check.
pub fn pulse_payload_with_search(
    context: &HomeContext,
    account_time: Option<jiff::Timestamp>,
    index_issue: Option<Value>,
) -> Value {
    build_pulse_context(context, account_time, index_issue).into_pulse_payload()
}

/// Before the nightly run has had its first chance, no briefing is late or
/// missing: say when the first one is due instead (the day-0 rule).
fn briefing_not_yet_phase(
    briefing_exists: bool,
    not_yet: Option<solstone_core_system_health::NotYet>,
    has_content: bool,
) -> Option<&'static str> {
    use solstone_core_system_health::NotYet;
    if briefing_exists {
        return None;
    }
    match not_yet? {
        NotYet::AwaitingEngine(_) => Some("awaiting_engine"),
        NotYet::FirstNight if has_content => Some("first_night"),
        NotYet::FirstNight => Some("first_night_empty"),
    }
}

/// Whether `day` owes a briefing: it holds a segment, and one of its segments
/// holds something the owner did. Calendar notes and body records alone owe no
/// thinking, as reprocessing and the backlog read it.
fn owes_a_briefing(journal: &std::path::Path, day: &str) -> bool {
    // A day that can't be listed might owe one: keep the placeholder.
    let Ok(segments) = solstone_core_journal_io::iter_segments(
        journal,
        solstone_core_journal_io::PathOrDay::Day(day),
    ) else {
        return true;
    };
    !segments.is_empty() && !solstone_core_segment::day_holds_nothing_the_owner_did(journal, day)
}

/// Project the briefing fields from a freshly assembled context for this request.
pub fn briefing_payload(context: &HomeContext) -> Value {
    briefing_payload_at(context, None)
}

pub fn briefing_payload_at(context: &HomeContext, account_time: Option<jiff::Timestamp>) -> Value {
    // Only what the briefing reads, as the pulse reads it: building the whole
    // pulse here doubled every home open's work.
    let account = account_time.map(|now| {
        HomeContext::with_zone(context.journal_root(), now, context.zone().clone())
            .with_locale(context.locale())
    });
    let account_context = account.as_ref().unwrap_or(context);
    let today = account_context.today();
    let yesterday = account_context.yesterday();
    let segment_count = read_home_day(account_context, &today)
        .unwrap_or_default()
        .stats
        .transcript_segments
        .unwrap_or(0);
    let briefing = Briefing::read(
        context,
        account_context,
        &today,
        &yesterday,
        segment_count,
        last_observe_relative_seconds(context).is_some(),
    );
    let saved_lane = briefing.saved_lane();
    let mut payload = json!({
        "exists": briefing.exists,
        "phase": briefing.phase,
        "saved_lane": saved_lane,
        "analysis_day": yesterday,
        "meta": briefing.meta,
        "sections": briefing.sections,
        "body": briefing.body,
        "experiences": briefing.experiences,
        "run": briefing.run,
    });
    // Only a day that lacks words this way carries it.
    if let Some(waiting) = briefing.waiting_speech {
        payload["waiting_speech"] = waiting;
    }
    payload
}

/// Home's briefing panel: what the pulse and the briefing read both show.
struct Briefing {
    exists: bool,
    sections: Value,
    meta: Value,
    not_yet: Option<solstone_core_system_health::NotYet>,
    phase: &'static str,
    lateness: Value,
    experiences: Vec<Value>,
    body: Vec<Value>,
    body_data: bool,
    /// The run that wrote it, when its writer stored which.
    run: Option<String>,
    /// Recordings the day was written up without, when there are any.
    waiting_speech: Option<Value>,
}

impl Briefing {
    fn read(
        context: &HomeContext,
        account_context: &HomeContext,
        today: &str,
        yesterday: &str,
        segment_count: i64,
        observed: bool,
    ) -> Self {
        let briefing = load_briefing(account_context, today);
        let briefing_document = briefing.clone().unwrap_or(Value::Null);
        let rendered_sections = render_briefing_sections(&briefing_document);
        // A valid quiet-day summary (`"yesterday": []`) is still a written
        // summary and must not read as missing or failed.
        let briefing_exists = briefing.is_some();
        let briefing_sections = Value::Object(
            rendered_sections
                .into_iter()
                .map(|(key, value)| (key, Value::String(value)))
                .collect(),
        );
        let briefing_meta = briefing_document
            .get("metadata")
            .cloned()
            .unwrap_or(Value::Null);
        let briefing_not_yet = if briefing_exists {
            None
        } else {
            solstone_core_system_health::journal_not_yet(
                context.journal_root(),
                account_context.now_local().datetime(),
            )
        };
        let body_data = solstone_core_location::body_records::has_body_data(context.journal_root());
        let not_yet_phase = briefing_not_yet_phase(
            briefing_exists,
            briefing_not_yet,
            segment_count > 0 || observed,
        );
        // Nothing the owner did yesterday, so no briefing is coming: nothing may
        // say one is late, pending or due. A not-yet phase says what the first
        // briefing waits on and keeps its place, except beside body lines, which
        // stand alone.
        let briefing_phase = if !briefing_exists
            && (body_data || not_yet_phase.is_none())
            && !owes_a_briefing(context.journal_root(), yesterday)
        {
            "none_owed"
        } else {
            not_yet_phase.unwrap_or_else(|| {
                compute_briefing_phase(segment_count, account_context.local_hour(), briefing_exists)
            })
        };
        let briefing_run = briefing_exists
            .then(|| crate::account_run::briefing_run(account_context, today))
            .flatten();
        let briefing_lateness =
            briefing_lateness_state(&account_context.now_local(), briefing_phase);
        let briefing_experiences = collect_day_experiences(context.journal_root(), yesterday);
        // The day's body lines, composed when read and never stored: a hide or a
        // late import shows at once, and the briefing stays as its model wrote it.
        // A read that fails leaves the section out, never the panel.
        let briefing_body = solstone_core_location::body_records::day_lines_in(
            context.journal_root(),
            yesterday,
            context.locale(),
        )
        .unwrap_or_default();
        Self {
            exists: briefing_exists,
            sections: briefing_sections,
            meta: briefing_meta,
            not_yet: briefing_not_yet,
            phase: briefing_phase,
            lateness: briefing_lateness,
            experiences: briefing_experiences,
            body: briefing_body,
            body_data,
            run: briefing_run,
            waiting_speech: solstone_core_system_health::day_waiting_speech(
                context.journal_root(),
                yesterday,
            ),
        }
    }

    fn saved_lane(&self) -> Value {
        match self.not_yet {
            Some(solstone_core_system_health::NotYet::AwaitingEngine(Some(lane))) => {
                Value::String(lane.as_str().to_owned())
            }
            _ => Value::Null,
        }
    }
}

fn format_now(now: &ZonedDateTime) -> String {
    now.strftime("%Y-%m-%dT%H:%M:%S%.6f").to_string()
}

fn load_connections_card(
    context: &HomeContext,
    horizon: Option<ConnectionsHorizon>,
    as_of: Option<Timestamp>,
) -> Value {
    let principal = read_journal_principal(context.journal_root()).map_err(|_| ());
    let network = match principal.as_ref() {
        Err(_) | Ok(None) => Ok(json!({})),
        Ok(Some(principal))
            if principal
                .get("id")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty) =>
        {
            Ok(json!({}))
        }
        Ok(Some(principal)) => load_connections_network(context, principal, as_of)
            .map_err(|_| ())
            .and_then(|network| {
                network
                    .map(|network| serde_json::to_value(network).map_err(|_| ()))
                    .transpose()
            })
            .map(|network| network.unwrap_or_else(|| json!({}))),
    };
    build_connections_card_in(principal, network, horizon, context.locale())
}

fn summarize_yesterday_processing(context: &HomeContext, journal_age_days: i64) -> Option<Value> {
    if journal_age_days == 0 {
        return None;
    }
    let observation = read_home_day(context, &context.yesterday())?;
    let transcript_seconds = observation.stats.transcript_duration.unwrap_or(0.0);
    let transcript_segments = observation.stats.transcript_segments.unwrap_or(0);
    let has_facet_activity = observation.facet_data.as_object().is_some_and(|facets| {
        facets.values().any(|facet| {
            facet.get("minutes").and_then(Value::as_f64).unwrap_or(0.0) > 0.0
                || facet.get("count").and_then(Value::as_i64).unwrap_or(0) > 0
        })
    });
    let activities = collect_top_activities_yesterday(context);
    if transcript_seconds <= 0.0
        && transcript_segments <= 0
        && !has_facet_activity
        && activities.is_empty()
    {
        return None;
    }
    let yesterday = context.yesterday();
    let today = context.today();
    let pipeline = summarize_pipeline_day(context, &yesterday);
    let briefing = briefing_freshness(context, &today);
    // A yesterday that owes no briefing can't be missing one.
    let briefing_valid = briefing
        .get("valid")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        || !owes_a_briefing(context.journal_root(), &yesterday);
    let overnight_passed = overnight_window_passed(context.local_hour());
    let sparse = (transcript_seconds > 0.0 || transcript_segments > 0)
        && !has_facet_activity
        && activities.is_empty();
    let mut reasons = Vec::new();
    let pipeline_unavailable = pipeline.get("status").and_then(Value::as_str) == Some("unknown");
    if pipeline_unavailable {
        reasons.push(Value::String("pipeline_unavailable".to_owned()));
    } else if pipeline.get("status").and_then(Value::as_str) != Some("healthy") {
        reasons.push(Value::String("pipeline_warning".to_owned()));
    }
    // Before the overnight window has passed for the local day, a briefing that
    // is not there yet is pending, not missing.
    if !briefing_valid && overnight_passed {
        reasons.push(Value::String("briefing_missing".to_owned()));
    }
    let mode = if sparse {
        "sparse"
    } else if reasons.is_empty() {
        "healthy"
    } else {
        "degraded"
    };
    // Home reads only whether a night went wrong and what didn't finish. A
    // sparse night is not a failure, whatever its reasons say.
    Some(json!({
        "mode": mode,
        "summary_line": if pipeline_unavailable { solstone_core_window_catalog::text(context.locale(), "journal.window.home.night.status.unavailable") } else { format_processing_summary_in(mode, context.locale()) },
        "gap_links": if mode == "degraded" { Value::Array(format_gap_links_in(&pipeline, briefing_valid, &yesterday, overnight_passed, context.locale())) } else { Value::Array(Vec::new()) },
        "status_reasons": reasons,
    }))
}

/// Count degraded overnight rows for the persistent Today navigation badge so
/// `/api/shell/badges` matches the Today view's attention list across every page.
pub fn yesterday_processing_issue_count(context: &HomeContext) -> usize {
    let journal_age_days = count_journal_age_days(context);
    let Some(night) = summarize_yesterday_processing(context, journal_age_days) else {
        return 0;
    };
    if night.get("mode").and_then(Value::as_str) != Some("degraded") {
        return 0;
    }
    let yesterday = context.yesterday();
    let runs_prefix = format!("/app/thinking/#runs/{yesterday}");
    let account_run = format!("{runs_prefix}/morning_briefing");
    let is_account =
        |href: &str| href == account_run || href.starts_with(&format!("{account_run}/"));
    let links = night
        .get("gap_links")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let has_account = links
        .iter()
        .filter_map(|item| item.get("href").and_then(Value::as_str))
        .any(is_account);
    let rest_count = links
        .iter()
        .filter_map(|item| item.get("href").and_then(Value::as_str))
        .filter(|href| !is_account(href))
        .count();
    let unknown = night
        .get("status_reasons")
        .and_then(Value::as_array)
        .is_some_and(|reasons| {
            reasons
                .iter()
                .any(|reason| reason.as_str() == Some("pipeline_unavailable"))
        });

    let mut count = 0usize;
    if has_account {
        // Mirror home.js nightRows: the missing-account row shows whenever Today
        // opens on the today side (or in welcome), not when it opens on yesterday.
        let today = context.today();
        let today_has_material = read_home_day(context, &today)
            .and_then(|obs| obs.stats.transcript_segments)
            .unwrap_or(0)
            > 0
            || load_pulse_narrative_at(context, &today, None)
                .content
                .is_some()
            || load_flow_md(context, &today, None).content.is_some()
            || !collect_activities(context, &today, None).is_empty();
        if today_has_material {
            count += 1;
        }
    }
    if unknown || rest_count > 0 {
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::Write;
    use std::path::Path;

    use solstone_core_journal_io::{
        JournalRoot,
        operational_log::{OplogFormat, create_oplog_at},
    };
    use tempfile::TempDir;

    use super::*;

    fn write_think_oplog(root: &Path, day: &str, run: &str, text: &str) {
        let day = solstone_core_time::parse_day(day).unwrap();
        let opened = solstone_core_time::at_offset(
            jiff::tz::Offset::UTC
                .to_timestamp(day.at(12, 0, 0, 0))
                .unwrap(),
            jiff::tz::Offset::UTC,
        );
        let mut writer = create_oplog_at(
            JournalRoot::open(root).unwrap(),
            "think",
            run,
            OplogFormat::Jsonl,
            &opened,
        )
        .unwrap();
        writer.write_all(text.as_bytes()).unwrap();
    }

    /// The Home wiring end to end: a journal whose thinking runs on another lane
    /// while confidential transcription could not verify the service shows the
    /// processing issue; the same journal without that status does not.
    #[test]
    fn transcription_verification_reaches_the_health_glance_through_the_pulse() {
        let root = TempDir::new().unwrap();
        std::fs::create_dir_all(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "env": {"OPENAI_API_KEY": "synthetic-key"},
                "services": {"confidential": {
                    "device": "abc",
                    "endpoint_url": "http://127.0.0.1:9099",
                    "served_model_id": "served",
                    "credential_fingerprint_sha256": "cca56da30e3c8a13a11277193fd3263961e2e3d6d9f98038a91dac05e8fde16a"
                }},
                "providers": {
                    "active": {"provider": "openai", "model": "gpt-4o"},
                    "local": {
                        "endpoint_url": "http://127.0.0.1:9099",
                        "served_model_id": "served",
                        "credential": "endpoint-credential"
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        // Thinking on the owner's own cloud key, checked and ready.
        solstone_core_brain::generate_fingerprint_key(root.path()).unwrap();
        let now = Timestamp::now();
        let observed = solstone_core_time::utc_rfc3339(now);
        let expires = solstone_core_time::utc_rfc3339(now + jiff::SignedDuration::from_hours(2));
        let ok = json!({"status": "ok", "observed_at": observed, "expires_at": expires});
        let permit = solstone_core_brain::begin_refresh(root.path(), now, None, None, false, None)
            .unwrap()
            .unwrap();
        solstone_core_brain::finish_refresh(
            root.path(),
            permit,
            json!({
                "configuration": ok,
                "generate": ok,
                "lane_prerequisites": ok,
            }),
            now,
            None,
        )
        .unwrap();
        let context = HomeContext::with_zone(root.path(), now, utc_day());
        let headline =
            solstone_core_brain::processing_headline_for_reason("attestation_rejected").unwrap();
        let has_issue = |payload: &Value| {
            payload["health_glance"]["issues"]
                .as_array()
                .is_some_and(|issues| {
                    issues.iter().any(|issue| {
                        issue["text"] == headline && issue["href"] == "/app/thinking/#main"
                    })
                })
        };

        assert!(!has_issue(&pulse_payload(&context)));

        solstone_core_brain::record_transcription_verification(
            root.path(),
            "certificate_invalid",
            "http://127.0.0.1:9099",
        )
        .unwrap();
        assert!(has_issue(&pulse_payload(&context)));
    }

    /// A journal holding one workout on 20261010, in UTC throughout.
    fn body_journal() -> TempDir {
        use solstone_core_format::content::body_records::{BodyRow, RowKind, encode_rows};
        let root = TempDir::new().unwrap();
        let journal = root.path();
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(
            journal.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        fs::create_dir_all(journal.join("imports")).unwrap();
        fs::write(
            journal.join("imports/.apple_health-zone.json"),
            r#"{"zone":"UTC"}"#,
        )
        .unwrap();
        fs::create_dir_all(journal.join("facets/body")).unwrap();
        fs::write(
            journal.join("facets/body/facet.json"),
            r#"{"title":"Body"}"#,
        )
        .unwrap();
        let mut row = BodyRow::new(
            RowKind::Experience,
            "w".to_owned(),
            "apple_health",
            "HKWorkoutActivityTypeRunning",
            "Running".to_owned(),
        );
        row.experience = Some("workout".to_owned());
        row.start = Some("2026-10-10 07:00:00 +0000".to_owned());
        row.end = Some("2026-10-10 07:40:00 +0000".to_owned());
        row.by = Some("Synthetic Watch".to_owned());
        row.values
            .insert("distance".to_owned(), "5.0 km".to_owned());
        row.values
            .insert("energy".to_owned(), "512 kcal".to_owned());
        let window = journal.join("chronicle/20261010/import.apple_health/070000_3600");
        fs::create_dir_all(&window).unwrap();
        fs::write(
            window.join("body.jsonl"),
            encode_rows(std::slice::from_ref(&row)),
        )
        .unwrap();
        let record = serde_json::json!({
            "id": "body_w", "source": "body", "activity": "workout",
            "account": {"key": "import.apple_health\u{1f}w", "start": row.start, "end": row.end,
                "recorder": "watch", "type": "running", "arrived": "20261011"},
        });
        fs::create_dir_all(journal.join("facets/body/activities")).unwrap();
        fs::write(
            journal.join("facets/body/activities/20261010.jsonl"),
            format!("{record}\n"),
        )
        .unwrap();
        root
    }

    #[test]
    fn the_yesterday_side_reads_its_days_body_lines_when_asked_and_stores_nothing() {
        let root = body_journal();
        let context = HomeContext::with_zone(
            root.path(),
            crate::test_time::utc_at(2026, 10, 11, 12, 0, 0),
            utc_day(),
        );
        let payload = briefing_payload(&context);
        assert_eq!(
            payload["body"],
            serde_json::json!([{"name": "running", "start": {"time": "07:00", "date": null},
                "end": {"time": "07:40", "date": null}, "distance": "5.0 km",
                "from": ["Synthetic Watch"], "logged": false, "part_removed": false}])
        );
        // Composed when read: nothing is written beside the briefing.
        assert!(!root.path().join("chronicle/20261011/talents").exists());
        assert!(!root.path().join("chronicle/20261010/talents").exists());
        // A day file that can't be read costs the section, never the panel.
        let day = root.path().join("facets/body/activities/20261009.jsonl");
        fs::create_dir_all(&day).unwrap();
        let payload = briefing_payload(&context);
        assert_eq!(payload["body"], serde_json::json!([]));
        assert!(payload["phase"].is_string());
    }

    /// A journal holding body data is never the welcome page, and a yesterday
    /// that owes no briefing says none is coming: the lines stand alone. A
    /// day holding something the owner did keeps the briefing's phases, and a
    /// journal with no body data keeps its phases and its welcome as they were.
    #[test]
    fn body_data_is_not_an_empty_journal_and_a_body_only_yesterday_owes_no_briefing() {
        let root = body_journal();
        let at = |day: u32| {
            HomeContext::with_zone(
                root.path(),
                crate::test_time::utc_at(2026, 10, day, 12, 0, 0),
                utc_day(),
            )
        };
        // Yesterday holds only the workout's window.
        let pulse = pulse_payload(&at(11));
        assert_eq!(pulse["home_state"], "active");
        assert_eq!(pulse["briefing_phase"], "none_owed");
        assert_eq!(pulse["briefing_body"].as_array().unwrap().len(), 1);
        // Yesterday holds nothing at all: still not the welcome page.
        let pulse = pulse_payload(&at(12));
        assert_eq!(pulse["home_state"], "active");
        assert_eq!(pulse["briefing_phase"], "none_owed");
        assert_eq!(pulse["briefing_body"], json!([]));
        // Something the owner did yesterday owes a briefing, lines or not.
        let capture = root.path().join("chronicle/20261010/090000_300");
        fs::create_dir_all(&capture).unwrap();
        fs::write(capture.join("audio.jsonl"), "{}\n").unwrap();
        let pulse = pulse_payload(&at(11));
        assert_ne!(pulse["briefing_phase"], "none_owed");
        assert_eq!(pulse["briefing_body"].as_array().unwrap().len(), 1);

        // With no body data, an empty yesterday reads as it always has.
        let plain = TempDir::new().unwrap();
        let context = HomeContext::with_zone(
            plain.path(),
            crate::test_time::utc_at(2026, 10, 12, 12, 0, 0),
            utc_day(),
        );
        let pulse = pulse_payload(&context);
        assert_eq!(pulse["home_state"], "welcome");
        assert_ne!(pulse["briefing_phase"], "none_owed");
    }

    /// Without body data too, a yesterday that owes no briefing says so at
    /// every hour, and the overnight gap lines never call it missing. One
    /// holding something the owner did keeps the clock and the gap line.
    #[test]
    fn a_capture_only_yesterday_that_owes_nothing_is_never_late_or_missing() {
        let root = september_journal();
        engine_chosen(root.path());
        let day = |hour: u32| {
            HomeContext::with_zone(
                root.path(),
                crate::test_time::utc_at(2026, 9, 6, hour, 0, 0),
                mountain_day(),
            )
        };
        // 09-05 held only calendar notes.
        fs::remove_dir_all(root.path().join("chronicle/20260905/090000_300")).unwrap();
        fs::create_dir_all(root.path().join("streams")).unwrap();
        fs::write(
            root.path().join("streams/phone_calendar.json"),
            r#"{"name":"phone_calendar","kind":"observer","host":null,"platform":null,"created_at":0,"last_day":null,"last_segment":null,"seq":1,"cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source":"calendar"}"#,
        )
        .unwrap();
        let notes = root
            .path()
            .join("chronicle/20260905/phone_calendar/094000_300");
        fs::create_dir_all(&notes).unwrap();
        fs::write(
            notes.join(format!("calendar_{}.jsonl", "a".repeat(64))),
            "{}\n",
        )
        .unwrap();
        // 14:00, 18:00 and 23:00 UTC are 08:00, noon and 17:00 in Denver.
        for hour in [14, 18, 23] {
            let payload = pulse_payload(&day(hour));
            assert_eq!(payload["briefing_phase"], "none_owed", "hour {hour}");
            assert_eq!(payload["briefing_lateness"]["late"], false, "hour {hour}");
            let processing = summarize_yesterday_processing(&day(hour), 2).unwrap();
            assert!(
                !processing["status_reasons"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("briefing_missing")),
                "hour {hour}: {processing}"
            );
            assert!(
                processing["gap_links"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|link| {
                        !link["href"]
                            .as_str()
                            .unwrap()
                            .ends_with("/morning_briefing")
                    }),
                "hour {hour}: {processing}"
            );
        }
        // Something the owner did yesterday keeps the briefing's clock.
        captured(root.path(), "20260905");
        assert_eq!(pulse_payload(&day(18))["briefing_phase"], "missing");
        let processing = summarize_yesterday_processing(&day(18), 2).unwrap();
        assert!(
            processing["status_reasons"]
                .as_array()
                .unwrap()
                .contains(&json!("briefing_missing"))
        );
    }

    #[test]
    fn empty_payload_has_exact_public_key_set_and_naive_microsecond_now() {
        let root = TempDir::new().unwrap();
        let context = HomeContext::with_zone(
            root.path(),
            crate::test_time::utc_at(2026, 8, 14, 22, 28, 35)
                + jiff::SignedDuration::from_nanos(430_840_000),
            utc_day(),
        );
        let payload = pulse_payload(&context);
        assert_eq!(payload.as_object().unwrap().len(), 37);
        assert_eq!(
            payload
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<BTreeSet<_>>(),
            [
                "today",
                "briefing_analysis_day",
                "now",
                "health_glance",
                "integrity",
                "capture_health",
                "attention",
                "segment_count",
                "facet_data",
                "narrative_content",
                "narrative_updated_at",
                "narrative_source",
                "narrative_header",
                "narrative_window",
                "narrative_run",
                "pulse_needs",
                "flow_content",
                "flow_updated_at",
                "activities",
                "needs_you_items",
                "briefing_sections",
                "briefing_body",
                "briefing_experiences",
                "briefing_meta",
                "briefing_phase",
                "briefing_saved_lane",
                "briefing_lateness",
                "briefing_exists",
                "briefing_run",
                "latest_weekly_reflection",
                "yesterday_processing",
                "connections",
                "journal_age_days",
                "possible_duplicates_count",
                "pin_candidates",
                "home_state",
                "welcome_framing",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        );
        assert_eq!(payload["now"], "2026-08-14T22:28:35.430840");
        assert!(payload.get("show_welcome").is_none());
        assert_eq!(
            payload["briefing_lateness"],
            json!({"late":false,"late_hours":0})
        );
    }

    #[test]
    fn possible_duplicates_count_matches_the_review_and_leaves_the_glance_alone() {
        let root = TempDir::new().unwrap();
        let at = crate::test_time::utc_at(2026, 8, 14, 22, 28, 35);
        let before = pulse_payload(&HomeContext::with_zone(root.path(), at, utc_day()));
        assert_eq!(before["possible_duplicates_count"], 0);

        for (id, blocked) in [
            ("ana", false),
            ("anna", false),
            ("bo", false),
            ("bob", true),
        ] {
            let dir = root.path().join("entities").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("entity.json"),
                json!({"id": id, "name": id, "type": "Person", "blocked": blocked}).to_string(),
            )
            .unwrap();
        }
        let rows = [
            // Shown: open, both sides live; two facets are one pair.
            json!({"facet":"work","source_slug":"ana","target_slug":"anna","status":"open"}),
            json!({"facet":"home","source_slug":"ana","target_slug":"anna","status":"open"}),
            // Not shown: answered, a hidden side, a side that is gone.
            json!({"facet":"work","source_slug":"bo","target_slug":"anna","status":"dismissed"}),
            json!({"facet":"work","source_slug":"bo","target_slug":"bob","status":"open"}),
            json!({"facet":"work","source_slug":"gone","target_slug":"ana","status":"open"}),
        ];
        fs::write(
            root.path().join("entities/review-candidates.jsonl"),
            rows.iter()
                .map(|row| format!("{row}\n"))
                .collect::<String>(),
        )
        .unwrap();

        let after = pulse_payload(&HomeContext::with_zone(root.path(), at, utc_day()));
        assert_eq!(after["possible_duplicates_count"], 1);
        assert_eq!(
            after["possible_duplicates_count"],
            solstone_core_entities::count_possible_duplicates(root.path()).unwrap()
        );
        assert_eq!(after["health_glance"], before["health_glance"]);
        assert_eq!(after["needs_you_items"], before["needs_you_items"]);
    }

    /// The loader wiring, end to end: a journal with a way to think whose first
    /// night is ahead reads calm with a note; once the window closes with no
    /// summary it is the counted amber again.
    #[test]
    fn first_night_reaches_the_payload_and_ends_on_the_clock() {
        let root = TempDir::new().unwrap();
        engine_chosen(root.path());
        fs::create_dir_all(root.path().join("chronicle/20260814")).unwrap();
        let unclear = "it's unclear whether your journal is caught up right now.";
        let has_unclear = |payload: &Value| {
            payload["health_glance"]["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|issue| issue["text"] == unclear)
        };

        let day0 = pulse_payload(&utc_context(
            root.path(),
            crate::test_time::utc_at(2026, 8, 14, 15, 0, 0),
        ));
        assert_eq!(
            day0["health_glance"]["note"]["text"],
            "you'll see whether your journal is caught up after its first night."
        );
        assert!(!has_unclear(&day0), "{}", day0["health_glance"]);
        assert_ne!(day0["health_glance"]["verdict"], "ok");
        assert_eq!(day0["briefing_phase"], "first_night_empty");

        let day1 = pulse_payload(&utc_context(
            root.path(),
            crate::test_time::utc_at(2026, 8, 15, 10, 0, 0),
        ));
        assert!(day1["health_glance"].get("note").is_none());
        assert!(has_unclear(&day1), "{}", day1["health_glance"]);
        // Nothing went in on day 0, so day 1 owes no briefing; had something
        // gone in, the briefing it owes is missing.
        assert_eq!(day1["briefing_phase"], "none_owed");
        captured(root.path(), "20260814");
        let day1 = pulse_payload(&utc_context(
            root.path(),
            crate::test_time::utc_at(2026, 8, 15, 10, 0, 0),
        ));
        assert_eq!(day1["briefing_phase"], "missing");
    }

    #[test]
    fn saved_thinking_lane_in_pulse_and_briefing() {
        let root = TempDir::new().unwrap();
        let context = HomeContext::with_zone(
            root.path(),
            crate::test_time::utc_at(2026, 8, 14, 22, 28, 35),
            utc_day(),
        );

        // thinking_choice "byo" and no provider and no briefing
        std::fs::create_dir_all(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            br#"{"setup":{"thinking_choice":"byo"}}"#,
        )
        .unwrap();

        let payload = pulse_payload(&context);
        assert_eq!(payload["briefing_phase"], "awaiting_engine");
        assert_eq!(payload["briefing_saved_lane"], "byo");

        let briefing = briefing_payload(&context);
        assert_eq!(briefing["phase"], "awaiting_engine");
        assert_eq!(briefing["saved_lane"], "byo");

        // "later"
        std::fs::write(
            root.path().join("config/journal.json"),
            br#"{"setup":{"thinking_choice":"later"}}"#,
        )
        .unwrap();
        let payload = pulse_payload(&context);
        assert_eq!(payload["briefing_saved_lane"], Value::Null);
        let briefing = briefing_payload(&context);
        assert_eq!(briefing["saved_lane"], Value::Null);

        // non-empty active provider
        std::fs::write(
            root.path().join("config/journal.json"),
            br#"{"setup":{"thinking_choice":"byo"},"providers":{"active":{"provider":"anthropic"}}}"#,
        )
        .unwrap();
        let payload = pulse_payload(&context);
        assert_eq!(payload["briefing_saved_lane"], Value::Null);
        let briefing = briefing_payload(&context);
        assert_eq!(briefing["saved_lane"], Value::Null);
    }

    #[test]
    fn briefing_before_the_first_night_says_when_it_is_due() {
        use solstone_core_system_health::NotYet;
        assert_eq!(
            briefing_not_yet_phase(false, Some(NotYet::AwaitingEngine(None)), true),
            Some("awaiting_engine")
        );
        assert_eq!(
            briefing_not_yet_phase(false, Some(NotYet::FirstNight), true),
            Some("first_night")
        );
        assert_eq!(
            briefing_not_yet_phase(false, Some(NotYet::FirstNight), false),
            Some("first_night_empty")
        );
        assert_eq!(
            briefing_not_yet_phase(true, Some(NotYet::AwaitingEngine(None)), true),
            None
        );
        assert_eq!(briefing_not_yet_phase(false, None, true), None);
    }

    #[test]
    fn empty_fixture_matches_the_captured_pulse_and_briefing() {
        let (_fixture, context) = fixture_context(
            "convey_home_empty_journal",
            crate::test_time::utc_at(2026, 8, 14, 22, 28, 35)
                + jiff::SignedDuration::from_nanos(430_840_000),
        );
        let mut reference = reference_payload("reference-pulse-empty-journal.json");
        reference["pulse"]["narrative_window"] = Value::Null;
        // Before the first observation the row count is unknown.
        reference["pulse"]["segment_count"] = Value::Null;
        // Empty registry no longer injects an inline `set one up` CTA beside status headlines.
        reference["pulse"]["health_glance"]["cta"] = Value::Null;
        retire_dropped_fields(&mut reference);
        // Absence of weekly reflections is now the first-week object rather than null.
        let payload = pulse_payload(&context);
        assert_payload_fields(
            &payload,
            &reference["pulse"],
            &["now", "latest_weekly_reflection", "integrity"],
        );
        assert_eq!(payload["integrity"]["state"], "not_checked_yet");
        assert_eq!(payload["integrity"]["tone"], "calm");
        assert_eq!(payload["home_state"], "welcome");
        assert_eq!(payload["latest_weekly_reflection"]["state"], "first");
        assert_eq!(
            payload["latest_weekly_reflection"]["line"],
            "your first week comes once you choose where the thinking happens."
        );
        assert_eq!(briefing_payload(&context), reference["briefing"]);
    }

    #[test]
    fn seeded_fixture_matches_the_captured_pulse_and_briefing() {
        let (_fixture, context) = fixture_context(
            "convey_home_seeded_journal",
            crate::test_time::utc_at(2026, 8, 14, 23, 25, 13)
                + jiff::SignedDuration::from_nanos(793_525_000),
        );
        let payload = pulse_payload(&context);
        let mut reference = reference_payload("reference-pulse-seeded-journal.json");
        retire_dropped_fields(&mut reference);
        let mut expected_pulse = reference["pulse"].clone();
        expected_pulse["narrative_window"] = Value::Null;
        assert_eq!(
            expected_pulse.pointer("/health_glance/cta/href"),
            Some(&json!("/app/network/"))
        );
        // Empty registry now uses the calm ready headline and renders device pairing in the device strip.
        assert!(payload.pointer("/health_glance/cta").unwrap().is_null());
        *expected_pulse.pointer_mut("/health_glance/cta").unwrap() = Value::Null;
        *expected_pulse
            .pointer_mut("/health_glance/headline")
            .unwrap() = json!(solstone_core_window_catalog::text(
            solstone_core_window_catalog::ENGLISH,
            "journal.window.home.status.headline.ready.empty",
        ));
        assert_eq!(
            expected_pulse.pointer("/health_glance/verdict"),
            Some(&json!("ok"))
        );
        assert_eq!(
            payload.pointer("/health_glance/verdict"),
            Some(&json!("calm"))
        );
        *expected_pulse
            .pointer_mut("/health_glance/verdict")
            .unwrap() = json!("calm");
        assert_eq!(
            expected_pulse.pointer("/health_glance/severity"),
            Some(&json!("green"))
        );
        assert_eq!(
            payload.pointer("/health_glance/severity"),
            Some(&json!("neutral"))
        );
        *expected_pulse
            .pointer_mut("/health_glance/severity")
            .unwrap() = json!("neutral");
        if let Some(sections) = expected_pulse
            .get_mut("briefing_sections")
            .and_then(Value::as_object_mut)
        {
            sections.remove("reading");
        }
        assert_payload_fields(
            &payload,
            &expected_pulse,
            &[
                "now",
                "segment_count",
                "facet_data",
                "latest_weekly_reflection",
                "integrity",
            ],
        );
        assert_eq!(payload["integrity"]["state"], "not_checked_yet");
        assert_eq!(payload["integrity"]["tone"], "calm");
        let mut expected_briefing = reference["briefing"].clone();
        if let Some(sections) = expected_briefing
            .pointer_mut("/sections")
            .and_then(Value::as_object_mut)
        {
            sections.remove("reading");
        }
        assert_eq!(briefing_payload(&context), expected_briefing);

        // reference-pulse-seeded-journal.json was captured before the week page and is not the oracle for this object.
        let live_reflection = &payload["latest_weekly_reflection"];
        assert_eq!(live_reflection["state"], "week");
        assert_eq!(live_reflection["url"], "/app/home/week/20260809");
        assert_eq!(live_reflection["title"], "week of august 9");

        let stats: Value = serde_json::from_str(include_str!(
            "../../../fixtures/convey_home_seeded_journal/chronicle/20260814/stats.json"
        ))
        .unwrap();
        assert_eq!(
            payload["segment_count"],
            stats["stats"]["transcript_segments"]
        );
        assert_eq!(payload["facet_data"], stats["facet_data"]);
        for pointer in [
            "/activities",
            "/briefing_sections",
            "/pulse_needs",
            "/narrative_content",
            "/latest_weekly_reflection",
            "/yesterday_processing",
        ] {
            let value = payload.pointer(pointer).unwrap();
            assert!(
                !value.is_null()
                    && !value.as_array().is_some_and(Vec::is_empty)
                    && !value.as_object().is_some_and(Map::is_empty)
                    && value.as_str().is_none_or(|value| !value.is_empty()),
                "seeded payload field {pointer} must be non-empty"
            );
        }
    }

    #[test]
    fn the_briefing_read_alone_matches_the_pulses_briefing_fields() {
        for hour in [3, 11, 21] {
            let (_fixture, context) = fixture_context(
                "convey_home_seeded_journal",
                crate::test_time::utc_at(2026, 8, 14, hour, 0, 0),
            );
            for account_time in [None, Some(crate::test_time::utc_at(2026, 8, 15, 9, 0, 0))] {
                let pulse = pulse_payload_with_search(&context, account_time, None);
                let field = |name: &str| pulse.get(name).cloned().unwrap_or(Value::Null);
                assert_eq!(
                    briefing_payload_at(&context, account_time),
                    json!({
                        "exists": field("briefing_exists"),
                        "phase": field("briefing_phase"),
                        "saved_lane": field("briefing_saved_lane"),
                        "analysis_day": field("briefing_analysis_day"),
                        "meta": field("briefing_meta"),
                        "sections": field("briefing_sections"),
                        "body": field("briefing_body"),
                        "experiences": field("briefing_experiences"),
                        "run": field("briefing_run"),
                    }),
                    "hour {hour}, account time {account_time:?}"
                );
            }
        }
    }

    #[test]
    fn a_quiet_day_summary_with_empty_yesterday_is_still_a_written_summary() {
        for hour in [11, 21] {
            for doc in [
                r#"{"metadata":{"generated":"2026-08-14T07:12:00","model":"local/qwen3.5-4b"},"yesterday":[]}"#,
                r#"{"metadata":{"generated":"2026-08-14T07:12:00"},"yesterday":[],"needs_attention":[{"text":"Confirm the next step"}]}"#,
            ] {
                let (fixture, context) = fixture_context(
                    "convey_home_seeded_journal",
                    crate::test_time::utc_at(2026, 8, 14, hour, 0, 0),
                );
                fs::write(
                    fixture
                        .path()
                        .join("chronicle/20260813/talents/morning_briefing.json"),
                    doc,
                )
                .unwrap();
                let payload = pulse_payload(&context);
                assert_eq!(payload["briefing_exists"], true, "hour {hour}");
                assert_ne!(payload["briefing_phase"], "missing", "hour {hour}");
                assert_eq!(payload["briefing_sections"], json!({}), "hour {hour}");
                assert_eq!(payload["home_state"], "active", "hour {hour}");
                let briefing = briefing_payload(&context);
                assert_eq!(briefing["exists"], true, "hour {hour}");
                assert_eq!(briefing["analysis_day"], "20260813", "hour {hour}");
            }
        }
    }

    #[test]
    fn empty_journal_phase_tracks_the_injected_hour() {
        let root = TempDir::new().unwrap();
        // A way to think is chosen, the first night is long past and yesterday
        // owes a briefing, so the briefing clock alone decides the phase (day 0
        // is briefing_not_yet_phase's).
        engine_chosen_and_first_night_past(root.path());
        captured(root.path(), "20260813");
        for hour in 0..24 {
            let context = utc_context(
                root.path(),
                crate::test_time::utc_at(2026, 8, 14, hour, 0, 0),
            );
            // A briefing that was never prepared is late from the morning end
            // until the evening, and the card that says so is rendered there.
            let missing = (10..20).contains(&hour);
            assert_eq!(
                pulse_payload(&context)["briefing_lateness"],
                json!({"late":missing,"late_hours":if missing { i64::from(hour) - 10 } else { 0 }}),
                "hour {hour}"
            );
        }
        for (hour, expected) in [
            (9, "pending"),
            (10, "missing"),
            (19, "missing"),
            (22, "eod"),
        ] {
            let context = utc_context(
                root.path(),
                crate::test_time::utc_at(2026, 8, 14, hour, 0, 0),
            );
            assert_eq!(pulse_payload(&context)["briefing_phase"], expected);
        }
        let late = crate::readers::briefing_lateness_state(
            &crate::test_time::utc_at(2026, 8, 14, 13, 0, 0).to_zoned_datetime(utc_day()),
            "pending",
        );
        assert_eq!(late, json!({"late":true,"late_hours":3}));

        // With no way to think, no briefing is ever late: the card says what
        // unlocks it, at every hour.
        let blank = TempDir::new().unwrap();
        for hour in [9, 13, 22] {
            let context = utc_context(
                blank.path(),
                crate::test_time::utc_at(2026, 8, 14, hour, 0, 0),
            );
            let payload = pulse_payload(&context);
            assert_eq!(payload["briefing_phase"], "awaiting_engine", "hour {hour}");
            assert_eq!(
                payload["briefing_lateness"],
                json!({"late":false,"late_hours":0})
            );
        }
    }

    fn mountain_day() -> jiff::tz::TimeZone {
        solstone_core_time::zone("America/Denver").unwrap()
    }

    /// Two local days of stats: september 4th and the september 5th that is
    /// still running when the UTC clock has already rolled over to the 6th.
    fn september_journal() -> TempDir {
        let root = TempDir::new().unwrap();
        for (day, stats) in [
            (
                "20260904",
                r#"{"stats":{"transcript_duration":1800,"transcript_segments":6},"facet_data":{"solstone":{"minutes":30,"count":2}}}"#,
            ),
            (
                "20260905",
                r#"{"stats":{"transcript_duration":3600,"transcript_segments":12},"facet_data":{"solstone":{"minutes":45,"count":3}}}"#,
            ),
        ] {
            fs::create_dir_all(root.path().join("chronicle").join(day)).unwrap();
            fs::write(
                root.path().join("chronicle").join(day).join("stats.json"),
                stats,
            )
            .unwrap();
            captured(root.path(), day);
        }
        root
    }

    #[test]
    fn unavailable_log_census_is_not_reported_as_incomplete_processing() {
        let root = september_journal();
        let health = root.path().join("chronicle/20260904/health");
        fs::create_dir_all(&health).unwrap();
        fs::write(health.join("oplog--invalid.log"), "bad").unwrap();
        let context = HomeContext::with_zone(
            root.path(),
            crate::test_time::utc_at(2026, 9, 6, 3, 30, 0),
            mountain_day(),
        );
        let processing = summarize_yesterday_processing(&context, 2).unwrap();
        assert_eq!(
            processing["status_reasons"],
            json!(["pipeline_unavailable", "briefing_missing"])
        );
        assert_eq!(
            processing["summary_line"],
            "yesterday's processing status is unavailable."
        );
    }

    #[test]
    fn a_late_evening_pulse_reports_the_local_day_not_the_utc_one() {
        // 2026-09-05 21:30 in Denver is already 2026-09-06 03:30 UTC.
        let root = september_journal();
        // Its first day is 09-04, so the first night is already past.
        engine_chosen(root.path());
        let context = HomeContext::with_zone(
            root.path(),
            crate::test_time::utc_at(2026, 9, 6, 3, 30, 0),
            mountain_day(),
        );
        let payload = pulse_payload(&context);
        assert_eq!(payload["today"], "20260905");
        assert_eq!(payload["now"], "2026-09-05T21:30:00.000000");
        assert_eq!(
            payload["segment_count"], 12,
            "the day still running supplies the flow narrative's segments"
        );
        assert_eq!(
            payload["briefing_phase"], "eod",
            "no briefing is pending at half past nine at night"
        );
        assert_eq!(
            payload["briefing_lateness"],
            json!({"late":false,"late_hours":0})
        );
        assert_eq!(
            payload.pointer("/yesterday_processing/gap_links"),
            Some(&json!([{
                "text": "yesterday wasn't written up.",
                "href": "/app/thinking/#runs/20260904/morning_briefing",
            }])),
            "the briefing gap points at the local analysis day's run",
        );
    }

    #[test]
    fn the_overnight_gap_lines_wait_for_the_overnight_window_to_pass() {
        let root = september_journal();
        let early = HomeContext::with_zone(
            root.path(),
            // 2026-09-05 08:00 in Denver: the morning briefing is still due.
            crate::test_time::utc_at(2026, 9, 5, 14, 0, 0),
            mountain_day(),
        );
        let payload = pulse_payload(&early);
        assert_eq!(payload["today"], "20260905");
        assert_eq!(
            payload.pointer("/yesterday_processing/gap_links"),
            Some(&json!([])),
            "nothing overnight has missed its window at eight in the morning",
        );
        assert_eq!(
            payload.pointer("/yesterday_processing/status_reasons"),
            Some(&json!(["pipeline_warning"])),
        );

        let late = HomeContext::with_zone(
            root.path(),
            // 2026-09-05 11:00 in Denver: the window has closed.
            crate::test_time::utc_at(2026, 9, 5, 17, 0, 0),
            mountain_day(),
        );
        let payload = pulse_payload(&late);
        assert_eq!(
            payload.pointer("/yesterday_processing/gap_links"),
            Some(&json!([{
                "text": "yesterday wasn't written up.",
                "href": "/app/thinking/#runs/20260904/morning_briefing",
            }])),
        );
        assert_eq!(
            payload.pointer("/yesterday_processing/status_reasons"),
            Some(&json!(["pipeline_warning", "briefing_missing"])),
        );
    }

    #[test]
    fn absent_yesterday_stats_and_empty_yesterday_return_none() {
        let root = TempDir::new().unwrap();
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 13, 0, 0));
        assert!(summarize_yesterday_processing(&context, 1).is_none());

        fs::create_dir_all(root.path().join("chronicle/20260813")).unwrap();
        fs::write(
            root.path().join("chronicle/20260813/stats.json"),
            r#"{"stats":{"transcript_duration":0,"transcript_segments":0},"facet_data":{}}"#,
        )
        .unwrap();
        assert!(summarize_yesterday_processing(&context, 1).is_none());
    }

    #[test]
    fn yesterday_processing_is_absent_on_the_first_journal_day() {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260813")).unwrap();
        fs::write(
            root.path().join("chronicle/20260813/stats.json"),
            r#"{"stats":{"transcript_duration":60,"transcript_segments":1},"facet_data":{"focus":{"minutes":1,"count":1}}}"#,
        )
        .unwrap();
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 13, 0, 0));
        assert!(summarize_yesterday_processing(&context, 0).is_none());
    }

    #[test]
    fn sparse_yesterday_precedes_processing_warnings() {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260813")).unwrap();
        fs::write(
            root.path().join("chronicle/20260813/stats.json"),
            r#"{"stats":{"transcript_duration":60,"transcript_segments":1},"facet_data":{}}"#,
        )
        .unwrap();
        captured(root.path(), "20260813");
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 13, 0, 0));
        let processing = summarize_yesterday_processing(&context, 1).unwrap();
        assert_eq!(processing["mode"], "sparse");
        // A sparse night carries its reasons but is not a failure, so it
        // brings no "what didn't finish" links.
        assert_eq!(processing["gap_links"], json!([]));
        assert_eq!(
            processing["status_reasons"],
            json!(["pipeline_warning", "briefing_missing"])
        );
    }

    #[test]
    fn pipeline_summary_caps_real_failures_before_gap_links() {
        let root = TempDir::new().unwrap();
        let failures = (0..21)
            .map(|index| {
                json!({
                    "event": "talent.fail",
                    "ts": index + 1,
                    "mode": "daily",
                    "name": format!("failure_{index:02}"),
                    "use_id": format!("run-{index:02}"),
                })
                .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n");
        write_think_oplog(root.path(), "20260813", "daily", &format!("{failures}\n"));
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 13, 0, 0));
        let pipeline = summarize_pipeline_day(&context, "20260813");
        assert_eq!(
            pipeline["anomalies"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|anomaly| anomaly["kind"] == "talent_failure")
                .count(),
            20
        );
        assert_eq!(pipeline["talents"]["outstanding_failed"], 21);
        assert_eq!(pipeline["talents"]["failed_list_truncated"], true);
        assert!(
            format_gap_links_in(
                &pipeline,
                true,
                "20260813",
                true,
                solstone_core_window_catalog::ENGLISH
            )
            .iter()
            .any(|link| link["text"] == "…and 1 more didn't finish.")
        );
    }

    #[test]
    fn non_null_attention_is_reshaped_for_the_public_payload() {
        let mut fields = Map::new();
        fields.insert(
            "attention".to_owned(),
            json!({
                "placeholder_text": "Review your calendar",
                "context_lines": ["One meeting", "One follow-up"],
                "private_detail": "not public",
            }),
        );
        let payload = PulseContext {
            fields,
            now: solstone_core_time::at_offset(
                crate::test_time::utc_at(2026, 8, 14, 13, 0, 0),
                jiff::tz::Offset::UTC,
            ),
        }
        .into_pulse_payload();
        assert_eq!(
            payload["attention"],
            json!({
                "placeholder_text": "Review your calendar",
                "context_lines": ["One meeting", "One follow-up"],
            })
        );
        assert_eq!(payload["attention"].as_object().unwrap().len(), 2);
    }

    #[test]
    fn missing_yesterday_health_is_stale_and_degrades_processing() {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260813")).unwrap();
        fs::write(
            root.path().join("chronicle/20260813/stats.json"),
            r#"{"stats":{"transcript_duration":60,"transcript_segments":0},"facet_data":{"focus":{"minutes":1,"count":1}}}"#,
        )
        .unwrap();
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 13, 0, 0));
        assert_eq!(
            summarize_pipeline_day(&context, "20260813")["status"],
            "stale"
        );
        let processing = summarize_yesterday_processing(&context, 1).unwrap();
        assert_eq!(processing["mode"], "degraded");
        assert_eq!(
            processing["summary_line"],
            "some overnight processing didn't finish."
        );
    }

    #[test]
    fn assembly_does_not_create_awareness_in_the_empty_fixture() {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/convey_home_empty_journal");
        let before = tree_entries(&root);
        let context = utc_context(
            &root,
            crate::test_time::utc_at(2026, 8, 14, 22, 28, 35)
                + jiff::SignedDuration::from_nanos(430_840_000),
        );
        let _ = pulse_payload(&context);
        assert_eq!(tree_entries(&root), before);
        assert!(!root.join("awareness").exists());
    }

    #[test]
    fn client_capture_is_active_at_twenty_nine_seconds() {
        let root = TempDir::new().unwrap();
        fs::create_dir_all(root.path().join("link")).unwrap();
        fs::write(
            root.path().join("link/authorized_clients.json"),
            r#"[{"fingerprint":"cid","device_label":"phone","paired_at":"2026-08-13T00:00:00Z","instance_id":"fixture","kind":"cert"}]"#,
        )
        .unwrap();
        fs::write(
            root.path().join("link/devices.json"),
            r#"{"cid":{"last_seen_at":"2026-08-14T23:24:44.793Z","last_accepted_ingest_at":"2026-08-14T23:24:44.793Z"}}"#,
        )
        .unwrap();
        let context = utc_context(
            root.path(),
            jiff::Timestamp::from_millisecond(1_786_749_913_793).unwrap(),
        );
        assert_eq!(
            crate::readers::get_capture_health(&context)["status"],
            "active"
        );
        assert_eq!(last_observe_relative_seconds(&context), Some(29));
    }

    #[test]
    fn reflection_fixture_ignores_an_unparseable_eight_digit_stem() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/convey_home_reflection_journal");
        let context = utc_context(root, crate::test_time::utc_at(2026, 8, 14, 12, 0, 0));
        assert_eq!(crate::weekly::card(&context)["state"], "first");
    }

    #[test]
    fn welcome_state_respects_weekly_reflection_presence() {
        let root = TempDir::new().unwrap();
        let now = crate::test_time::utc_at(2026, 8, 14, 12, 0, 0);
        let context = utc_context(root.path(), now);

        // 1. Empty journal -> welcome
        let payload = pulse_payload(&context);
        assert_eq!(payload["home_state"], "welcome");

        // 2. .md-only week -> first card, home_state stays welcome
        let md_path = root.path().join("reflections/weekly/20260810.md");
        fs::create_dir_all(md_path.parent().unwrap()).unwrap();
        fs::write(&md_path, "# md only").unwrap();
        let payload_md = pulse_payload(&context);
        assert_eq!(payload_md["latest_weekly_reflection"]["state"], "first");
        assert_eq!(payload_md["home_state"], "welcome");

        // 3. .json week -> active card, home_state becomes active
        let fixture_json =
            include_str!("../../../../tests/fixtures/journal/reflections/weekly/20260308.json");
        let json_path = root.path().join("reflections/weekly/20260308.json");
        fs::write(&json_path, fixture_json).unwrap();
        let payload_json = pulse_payload(&context);
        assert_eq!(payload_json["latest_weekly_reflection"]["state"], "week");
        assert_eq!(payload_json["home_state"], "active");
    }

    #[test]
    fn seeded_fixture_omits_inline_empty_registry_cta_and_reports_no_clients() {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/convey_home_seeded_journal");
        let context = utc_context(
            root,
            crate::test_time::utc_at(2026, 8, 14, 23, 25, 13)
                + jiff::SignedDuration::from_nanos(793_525_000),
        );
        let payload = pulse_payload(&context);
        assert!(payload["health_glance"]["cta"].is_null());
        assert_eq!(payload["capture_health"]["status"], "no_clients");
    }

    #[test]
    fn assembly_keeps_muted_activities_but_excludes_them_from_yesterday_processing() {
        let (_fixture, context) = fixture_context(
            "convey_home_seeded_journal",
            crate::test_time::utc_at(2026, 8, 14, 23, 25, 13)
                + jiff::SignedDuration::from_nanos(793_525_000),
        );
        let payload = pulse_payload(&context);
        assert!(
            payload["activities"]
                .as_array()
                .unwrap()
                .iter()
                .any(|activity| activity["facet"] == "muted")
        );
        assert!(!payload.to_string().contains("Unlisted"));
    }

    fn write_principal(root: &Path) {
        solstone_core_entity::save_entity_identity(
            root,
            "owner",
            &json!({"id":"owner","name":"Owner","type":"Person","is_principal":true}),
            None,
        )
        .unwrap();
    }

    fn horizon_context(root: &Path) -> HomeContext {
        utc_context(root, crate::test_time::utc_at(2026, 6, 2, 13, 0, 0))
    }

    fn assert_horizon_failure_does_not_change_card(root: &Path) {
        let ctx = horizon_context(root);
        assert!(read_connections_horizon(root).is_none());
        let with_refresh = load_connections_card(&ctx, read_connections_horizon(root), None);
        let with_none = load_connections_card(&ctx, None, None);
        assert_eq!(with_refresh, with_none);
        assert!(with_refresh.get("horizon_day").is_none());
        assert!(with_refresh.get("horizon_note").is_none());
    }

    #[test]
    fn load_connections_card_does_not_degrade_when_horizon_scan_fails() {
        let missing = TempDir::new().unwrap();
        write_principal(missing.path());
        assert_horizon_failure_does_not_change_card(missing.path());

        let poisoned = TempDir::new().unwrap();
        write_principal(poisoned.path());
        fs::create_dir_all(poisoned.path().join("facets")).unwrap();
        fs::write(
            poisoned
                .path()
                .join("facets/.connections-horizon-cache.json"),
            "not-json{{{",
        )
        .unwrap();
        assert_horizon_failure_does_not_change_card(poisoned.path());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let unreadable = TempDir::new().unwrap();
            write_principal(unreadable.path());
            solstone_core_facets::create_facet(
                unreadable.path(),
                "work",
                "work",
                "Description",
                "blue",
                "💼",
                None,
            )
            .unwrap();
            let day = unreadable
                .path()
                .join("facets/work/entities/20260301.jsonl");
            fs::create_dir_all(day.parent().unwrap()).unwrap();
            fs::write(&day, "{\"name\":\"Ada\",\"segments\":[\"seg-1\"]}\n").unwrap();
            fs::create_dir_all(unreadable.path().join("chronicle/20260101")).unwrap();
            fs::set_permissions(&day, fs::Permissions::from_mode(0o000)).unwrap();
            if fs::File::open(&day).is_ok() {
                fs::set_permissions(&day, fs::Permissions::from_mode(0o600)).unwrap();
                return;
            }
            assert_horizon_failure_does_not_change_card(unreadable.path());
            fs::set_permissions(&day, fs::Permissions::from_mode(0o600)).unwrap();
        }
    }

    #[test]
    fn load_connections_card_omits_horizon_when_store_has_no_gap() {
        let root = TempDir::new().unwrap();
        write_principal(root.path());
        solstone_core_facets::create_facet(
            root.path(),
            "work",
            "work",
            "Description",
            "blue",
            "💼",
            None,
        )
        .unwrap();
        let day = root.path().join("facets/work/entities/20260101.jsonl");
        fs::create_dir_all(day.parent().unwrap()).unwrap();
        fs::write(&day, "{\"name\":\"Ada\",\"segments\":[\"seg-1\"]}\n").unwrap();
        fs::create_dir_all(root.path().join("chronicle/20260101")).unwrap();
        let ctx = horizon_context(root.path());
        let horizon = read_connections_horizon(root.path());
        assert!(horizon.is_none());
        let card = load_connections_card(&ctx, horizon, None);
        assert!(card.get("horizon_day").is_none());
        assert!(card.get("horizon_note").is_none());
    }

    fn utc_day() -> jiff::tz::TimeZone {
        jiff::tz::TimeZone::UTC
    }

    /// Pin the day coordinate so a test's expectations do not depend on the
    /// host's zone; the local-day behaviour has its own tests below.
    fn utc_context(root: impl Into<std::path::PathBuf>, now: Timestamp) -> HomeContext {
        HomeContext::with_zone(root, now, utc_day())
    }

    fn engine_chosen_and_first_night_past(root: &Path) {
        engine_chosen(root);
        fs::create_dir_all(root.join("chronicle/20200101")).unwrap();
    }

    /// A segment holding something the owner did, so `day` owes a briefing.
    fn captured(root: &Path, day: &str) {
        let segment = root.join("chronicle").join(day).join("090000_300");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("audio.jsonl"), "{}\n").unwrap();
    }

    fn engine_chosen(root: &Path) {
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            br#"{"providers":{"active":{"provider":"local"}}}"#,
        )
        .unwrap();
    }

    fn fixture_context(fixture: &str, now: Timestamp) -> (TempDir, HomeContext) {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(fixture);
        let root = TempDir::new().unwrap();
        copy_fixture(&source, root.path());
        if fixture == "convey_home_seeded_journal" {
            write_think_oplog(
                root.path(),
                "20260813",
                "daily",
                "{\"event\":\"run.summary\"}\n",
            );
        }
        // The captured references were recorded with a UTC day coordinate, so
        // pin it here rather than let the host's zone decide which day it is.
        let context = HomeContext::with_zone(root.path(), now, utc_day());
        (root, context)
    }

    fn copy_fixture(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).unwrap();
        for entry in fs::read_dir(source).unwrap().filter_map(Result::ok) {
            let target = destination.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_fixture(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    /// The references were captured before home dropped the briefing's
    /// needs-attention projections, its one-line summaries and the parts of
    /// yesterday's processing only its old card read. Retire those from the
    /// oracle so every field that survives is still compared.
    fn retire_dropped_fields(reference: &mut Value) {
        let pulse = reference["pulse"].as_object_mut().unwrap();
        for key in [
            "briefing_summary",
            "briefing_needs_deduped",
            "briefing_needs_shared_count",
            "briefing_needs_badge",
            "narrative_summary",
            "today_summary",
            "needs_summary",
        ] {
            pulse.remove(key);
        }
        if let Some(sections) = pulse
            .get_mut("briefing_sections")
            .and_then(Value::as_object_mut)
        {
            sections.remove("needs_attention");
        }
        let analysis_day = pulse["briefing_analysis_day"].clone();
        pulse.insert("briefing_body".to_owned(), json!([]));
        // Neither reference journal stored which run wrote what.
        pulse.insert("narrative_run".to_owned(), Value::Null);
        pulse.insert("briefing_run".to_owned(), Value::Null);
        pulse.insert("briefing_experiences".to_owned(), json!([]));
        // The duplicate count and pin candidates came later; neither reference
        // journal holds suggestions, body data, location, or speaker voiceprints.
        pulse.insert("possible_duplicates_count".to_owned(), json!(0));
        pulse.insert("pin_candidates".to_owned(), json!([]));
        pulse.insert("integrity".to_owned(), json!({}));
        if let Some(processing) = pulse
            .get_mut("yesterday_processing")
            .and_then(Value::as_object_mut)
        {
            processing.retain(|key, _| {
                ["mode", "summary_line", "gap_links", "status_reasons"].contains(&key.as_str())
            });
            if processing.get("mode") != Some(&json!("degraded")) {
                processing.insert("summary_line".to_owned(), json!(""));
            }
        }
        let briefing = reference["briefing"].as_object_mut().unwrap();
        for key in [
            "summary",
            "needs_deduped",
            "needs_shared_count",
            "needs_badge",
        ] {
            briefing.remove(key);
        }
        briefing.insert("analysis_day".to_owned(), analysis_day);
        // Body lines and experiences came later, and neither reference journal holds them.
        briefing.insert("body".to_owned(), json!([]));
        briefing.insert("experiences".to_owned(), json!([]));
        briefing.insert("run".to_owned(), Value::Null);
        if let Some(sections) = briefing.get_mut("sections").and_then(Value::as_object_mut) {
            sections.remove("needs_attention");
        }
    }

    fn reference_payload(name: &str) -> Value {
        let text = match name {
            "reference-pulse-empty-journal.json" => {
                include_str!("../../../fixtures/reference-pulse-empty-journal.json")
            }
            "reference-pulse-seeded-journal.json" => {
                include_str!("../../../fixtures/reference-pulse-seeded-journal.json")
            }
            _ => panic!("unknown reference payload: {name}"),
        };
        serde_json::from_str(text).unwrap()
    }

    fn assert_payload_fields(actual: &Value, expected: &Value, exceptions: &[&str]) {
        let actual = actual.as_object().unwrap();
        let expected = expected.as_object().unwrap();
        assert_eq!(
            actual.keys().collect::<BTreeSet<_>>(),
            expected.keys().collect::<BTreeSet<_>>(),
            "payload key set"
        );
        for key in expected.keys() {
            if exceptions.contains(&key.as_str()) {
                continue;
            }
            assert_eq!(actual.get(key), expected.get(key), "payload field {key}");
        }
    }

    fn tree_entries(root: &Path) -> Vec<String> {
        let mut entries =
            fs::read_dir(root)
                .unwrap()
                .filter_map(Result::ok)
                .flat_map(|entry| {
                    let path = entry.path();
                    let mut entries = vec![path.strip_prefix(root).unwrap().display().to_string()];
                    if path.is_dir() {
                        entries.extend(tree_entries(&path).into_iter().map(|child| {
                            format!("{}/{}", entry.file_name().to_string_lossy(), child)
                        }));
                    }
                    entries
                })
                .collect::<Vec<_>>();
        entries.sort();
        entries
    }

    fn seed_principal(root: &Path) {
        let entity_dir = root.join("entities/principal");
        fs::create_dir_all(&entity_dir).expect("create principal directory");
        fs::write(
            entity_dir.join("entity.json"),
            json!({"id":"principal","name":"Principal","type":"Person","is_principal":true})
                .to_string(),
        )
        .expect("write principal identity");
    }

    #[test]
    fn pulse_includes_not_established_owner_voice_item_when_admitted_without_centroid() {
        let root = TempDir::new().unwrap();
        seed_principal(root.path());
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 12, 0, 0));
        let payload = pulse_payload(&context);
        let items = payload["needs_you_items"]
            .as_array()
            .expect("needs_you_items array");
        let item = items
            .iter()
            .find(|item| {
                item.get("source_id").and_then(Value::as_str)
                    == Some(crate::needs_you::SOURCE_ID_OWNER_VOICE_NOT_ESTABLISHED)
            })
            .expect("not established item present");
        assert_eq!(item["kind"], "route");
        assert_eq!(item["payload"]["href"], "/app/speakers/#your-voice");
        assert_eq!(item["disabled"], false);
        assert!(!items.iter().any(|item| {
            item.get("source_id").and_then(Value::as_str)
                == Some(crate::needs_you::SOURCE_ID_OWNER_VOICE_DAMAGED)
        }));
    }

    #[test]
    fn a_journal_whose_recordings_wait_is_not_asked_to_teach_a_voice() {
        for (language, asked) in [("te", true), ("ja", true), ("vi", true), ("mr", false)] {
            // An Apple silicon Mac runs Vietnamese in a helper that only the package carries.
            if language == "vi" && cfg!(all(target_os = "macos", target_arch = "aarch64")) {
                continue;
            }
            let root = TempDir::new().unwrap();
            seed_principal(root.path());
            fs::create_dir_all(root.path().join("config")).unwrap();
            fs::write(
                root.path().join("config/journal.json"),
                json!({"identity": {"language": language}}).to_string(),
            )
            .unwrap();
            let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 12, 0, 0));
            let payload = pulse_payload(&context);
            let offered = payload["needs_you_items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| {
                    item["source_id"] == crate::needs_you::SOURCE_ID_OWNER_VOICE_NOT_ESTABLISHED
                });
            assert_eq!(offered, asked, "{language}");
        }
    }

    #[test]
    fn yesterday_says_which_of_its_recordings_wait_for_their_language() {
        let root = TempDir::new().unwrap();
        let segment = root.path().join("chronicle/20260813/mic/090000_300");
        fs::create_dir_all(&segment).unwrap();
        let raw = segment.join("mic_audio.flac");
        fs::write(&raw, "speech").unwrap();
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 12, 0, 0));
        assert!(
            pulse_payload(&context)
                .get("briefing_waiting_speech")
                .is_none()
        );
        let digest = solstone_core_system::speech_routing::hash_raw_file(&raw).unwrap();
        solstone_core_system::speech_routing::bind_intent_at_admission(
            root.path(),
            &solstone_core_system::work_retry::raw::unit_for_output(
                root.path(),
                &raw.with_extension("jsonl"),
                "transcribe",
            )
            .unwrap(),
            "mic_audio.flac",
            &digest.sha256,
            digest.size,
            "mr",
            solstone_core_journal_config::speech_language::SpeechLanguageOrigin::JournalFollow,
        )
        .unwrap();
        let waiting = json!({"entries": 1, "language": "मराठी", "tag": "mr"});
        assert_eq!(pulse_payload(&context)["briefing_waiting_speech"], waiting);
        assert_eq!(briefing_payload(&context)["waiting_speech"], waiting);
    }

    #[test]
    fn pulse_includes_damaged_owner_voice_item_when_admitted_with_corrupt_centroid() {
        let root = TempDir::new().unwrap();
        seed_principal(root.path());
        fs::write(
            root.path().join("entities/principal/owner_centroid.npz"),
            b"not an archive",
        )
        .expect("write corrupt centroid");
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 12, 0, 0));
        let payload = pulse_payload(&context);
        let items = payload["needs_you_items"]
            .as_array()
            .expect("needs_you_items array");
        let item = items
            .iter()
            .find(|item| {
                item.get("source_id").and_then(Value::as_str)
                    == Some(crate::needs_you::SOURCE_ID_OWNER_VOICE_DAMAGED)
            })
            .expect("damaged item present");
        assert_eq!(item["kind"], "route");
        assert_eq!(item["payload"]["href"], "/app/speakers/");
        assert_eq!(item["disabled"], false);
        assert!(!items.iter().any(|item| {
            item.get("source_id").and_then(Value::as_str)
                == Some(crate::needs_you::SOURCE_ID_OWNER_VOICE_NOT_ESTABLISHED)
        }));
    }

    #[test]
    fn pulse_omits_owner_voice_item_when_healthy_confirmed() {
        let root = TempDir::new().unwrap();
        seed_principal(root.path());
        solstone_core_speaker_resolve::owner_centroid::write_owner_centroid(
            root.path(),
            "principal",
            &solstone_core_speaker_resolve::owner_centroid::OwnerCentroidWriteInput {
                centroid: vec![1.0; 256],
                cluster_size: 5,
                timestamp: "2026-08-14T22:00:00Z".to_owned(),
                evidence_tier: "confirmed".to_owned(),
            },
        )
        .expect("write owner centroid");
        let context = utc_context(root.path(), crate::test_time::utc_at(2026, 8, 14, 12, 0, 0));
        let payload = pulse_payload(&context);
        let items = payload["needs_you_items"]
            .as_array()
            .expect("needs_you_items array");
        assert!(!items.iter().any(|item| {
            let source_id = item.get("source_id").and_then(Value::as_str);
            source_id == Some(crate::needs_you::SOURCE_ID_OWNER_VOICE_NOT_ESTABLISHED)
                || source_id == Some(crate::needs_you::SOURCE_ID_OWNER_VOICE_DAMAGED)
        }));
    }

    #[test]
    fn pin_candidates_distinguishes_body_map_places_vs_location_and_speakers_unnamed_vs_named() {
        let root = TempDir::new().unwrap();
        let at = crate::test_time::utc_at(2026, 8, 14, 12, 0, 0);
        let ctx = || utc_context(root.path(), at);
        assert_eq!(pulse_payload(&ctx())["pin_candidates"], json!([]));

        // Raw location segment without places -> map: location
        let loc_seg = root.path().join("chronicle/20260814/090000_300");
        fs::create_dir_all(&loc_seg).unwrap();
        fs::write(loc_seg.join("location.jsonl"), "{\"lat\":39.75}\n").unwrap();
        assert_eq!(
            pulse_payload(&ctx())["pin_candidates"],
            json!([{"view": "map", "kind": "location"}])
        );

        // Place in PlaceStore -> map: places
        let places_dir = root.path().join("solstone/apps/map");
        fs::create_dir_all(&places_dir).unwrap();
        fs::write(
            places_dir.join("places.json"),
            serde_json::to_vec(&json!({
                "version": 1,
                "places": [{
                    "id": "p1",
                    "latitude": 39.75,
                    "longitude": -105.22
                }]
            }))
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            pulse_payload(&ctx())["pin_candidates"],
            json!([{"view": "map", "kind": "places"}])
        );

        // Named speaker with voiceprints -> speakers: named
        let ada = root.path().join("entities/ada");
        fs::create_dir_all(&ada).unwrap();
        fs::write(
            ada.join("entity.json"),
            json!({"id": "ada", "name": "Ada", "type": "Person"}).to_string(),
        )
        .unwrap();
        fs::write(ada.join("voiceprints.npz"), b"npz").unwrap();
        assert_eq!(
            pulse_payload(&ctx())["pin_candidates"],
            json!([
                {"view": "map", "kind": "places"},
                {"view": "speakers", "kind": "named"}
            ])
        );

        // Placeholder speaker entity -> speakers: unnamed
        let spk = root.path().join("entities/speaker_2");
        fs::create_dir_all(&spk).unwrap();
        fs::write(
            spk.join("entity.json"),
            json!({"id": "speaker_2", "name": "Speaker 2", "type": "Person"}).to_string(),
        )
        .unwrap();
        fs::write(spk.join("voiceprints.npz"), b"npz").unwrap();
        assert_eq!(
            pulse_payload(&ctx())["pin_candidates"],
            json!([
                {"view": "map", "kind": "places"},
                {"view": "speakers", "kind": "unnamed"}
            ])
        );
    }
}
