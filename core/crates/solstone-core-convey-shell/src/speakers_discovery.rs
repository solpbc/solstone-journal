// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only speaker discovery-cache routes.

use crate::window_catalog;
use solstone_core_convey_http::coalesce::ResponseLocale;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path as RoutePath, Query};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::envelope::error_envelope;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_journal_io::SegmentLayout;

use crate::JournalRoot;
use crate::speakers_calendar::{
    journal_principal_id, live_entities, load_segment_speakers, load_speaker_labels, value_truthy,
};
use crate::speakers_dismissals::{DiscoveryMember, dismissal_suppressed, fold_dismissal_members};
use crate::speakers_review::is_admissible_speaker_entity;
use solstone_core_speaker_resolve::audio_sample::audio_info;
use solstone_core_speaker_resolve::discovery_cache::lines_digest;
use solstone_core_speaker_resolve::segment_catalog::{
    SegmentLookup, decode_stream_layout_value, lookup_segment,
};

#[derive(Debug, Deserialize)]
pub struct ResolveStatementQuery {
    voice_day: Option<String>,
    voice_stream_layout: Option<String>,
    voice_stream: Option<String>,
    voice_segment_key: Option<String>,
    voice_source: Option<String>,
    voice_sentence_id: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum MemberLayout {
    Direct,
    Named,
}

impl MemberLayout {
    fn from_layout(layout: SegmentLayout) -> Self {
        match layout {
            SegmentLayout::Direct => Self::Direct,
            SegmentLayout::Named => Self::Named,
        }
    }

    fn layout(self) -> SegmentLayout {
        match self {
            Self::Direct => SegmentLayout::Direct,
            Self::Named => SegmentLayout::Named,
        }
    }

    fn flag(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Named => "named",
        }
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Member {
    day: String,
    stream: String,
    segment_key: String,
    source: String,
    sentence_id: i64,
    layout: MemberLayout,
}

#[derive(Default)]
struct EvidenceBuckets {
    screen: BTreeSet<ConversationKey>,
    meeting_day: BTreeSet<String>,
    setting: BTreeSet<ConversationKey>,
    speakers: BTreeSet<ConversationKey>,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct ConversationKey(String, String, String, String, String);

type Evidence = Vec<(String, Vec<String>)>;
type EvidenceGaps = Vec<(String, String)>;

pub async fn cache(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    spawn_blocking_response(OwnerReadRole::SpeakersDiscoveryCache, move || {
        let Some(cache) = load_discovery_cache(&root.0) else {
            return Json(json!({"status": "cache_unavailable", "clusters": []})).into_response();
        };
        let clusters = cache
            .get("clusters")
            .and_then(Value::as_object)
            .expect("discovery cache was structurally validated");
        match serialize_clusters(&root.0, clusters) {
            Ok(clusters) => Json(json!({"status": "ok", "clusters": clusters})).into_response(),
            Err(detail) => error_envelope(
                "speaker_command_failed",
                window_catalog::text(
                    locale,
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                ),
                detail,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        }
    })
    .await
}

pub async fn presence(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    RoutePath(cluster_id): RoutePath<String>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    if cluster_id.is_empty() || !cluster_id.bytes().all(|byte| byte.is_ascii_digit()) {
        return error_envelope(
            "http_error",
            window_catalog::text(
                locale,
                "journal.window.speakers.error.that.request.didn.t.finish",
            ),
            "",
            StatusCode::NOT_FOUND,
        )
        .into_response();
    }
    let raw_cluster_id = cluster_id;
    let cluster_id = raw_cluster_id.parse::<i64>().ok();
    let Some(cluster_id) = cluster_id else {
        return cluster_not_found(locale, &raw_cluster_id);
    };
    spawn_blocking_response(
        OwnerReadRole::SpeakersDiscoveryPresence,
        move || match cluster_presence(&root.0, cluster_id) {
            Ok(Some(payload)) => Json(payload).into_response(),
            Ok(None) => cluster_not_found(locale, &cluster_id.to_string()),
            Err(detail) => error_envelope(
                "speaker_command_failed",
                window_catalog::text(
                    locale,
                    "journal.window.speakers.error.that.speaker.command.didn.t.finish",
                ),
                detail,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
            .into_response(),
        },
    )
    .await
}

pub async fn resolve_statement(
    locale: Option<axum::Extension<ResponseLocale>>,
    Extension(root): Extension<Arc<JournalRoot>>,
    Query(query): Query<ResolveStatementQuery>,
) -> Response {
    let locale = window_catalog::response_locale(locale);
    let layout = match solstone_core_speaker_resolve::segment_catalog::decode_stream_layout(
        query.voice_stream_layout.as_deref(),
    ) {
        Ok(layout) => MemberLayout::from_layout(layout),
        Err(error) => {
            return error_envelope(
                "invalid_request_value",
                window_catalog::text(
                    locale,
                    "journal.window.speakers.error.one.of.those.values.couldn.t.be.used",
                ),
                error.to_string(),
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };
    let values = [
        ("voice_day", query.voice_day),
        ("voice_stream", query.voice_stream),
        ("voice_segment_key", query.voice_segment_key),
        ("voice_source", query.voice_source),
        ("voice_sentence_id", query.voice_sentence_id),
    ];
    let missing = values
        .iter()
        .filter_map(|(name, value)| {
            value
                .as_deref()
                .filter(|value| !value.is_empty())
                .is_none()
                .then_some(*name)
        })
        .collect::<Vec<_>>();
    if !missing.is_empty() {
        return error_envelope(
            "missing_required_field",
            window_catalog::text(
                locale,
                "journal.window.speakers.error.that.request.didn.t.finish",
            ),
            format!("Missing required fields: {}", missing.join(", ")),
            StatusCode::BAD_REQUEST,
        )
        .into_response();
    }
    let sentence_id = match values[4]
        .1
        .as_deref()
        .unwrap_or_default()
        .trim()
        .parse::<i64>()
    {
        Ok(sentence_id) => sentence_id,
        Err(_) => {
            return error_envelope(
                "invalid_request_value",
                window_catalog::text(
                    locale,
                    "journal.window.speakers.error.one.of.those.values.couldn.t.be.used",
                ),
                window_catalog::text(
                    locale,
                    "journal.window.speakers.error.voice.sentence.id.must.be.an.integer",
                ),
                StatusCode::BAD_REQUEST,
            )
            .into_response();
        }
    };
    let [
        (_, Some(day)),
        (_, Some(stream)),
        (_, Some(segment_key)),
        (_, Some(source)),
        _,
    ] = values
    else {
        unreachable!("missing required query values returned above");
    };
    spawn_blocking_response(
        OwnerReadRole::SpeakersDiscoveryResolveStatement,
        move || {
            Json(resolve_statement_cluster(
                &root.0,
                &day,
                &stream,
                &segment_key,
                &source,
                sentence_id,
                layout,
            ))
            .into_response()
        },
    )
    .await
}

fn load_discovery_cache(root: &Path) -> Option<Value> {
    let cache: Value =
        serde_json::from_slice(&fs::read(root.join("awareness/discovery_clusters.json")).ok()?)
            .ok()?;
    cache.as_object()?.get("clusters")?.as_object()?;
    Some(cache)
}

fn normalize_member(member: &Value) -> Option<Member> {
    let object = member.as_object()?;
    let string = |name| {
        object
            .get(name)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    Some(Member {
        day: string("day")?,
        stream: string("stream")?,
        segment_key: string("segment_key")?,
        source: string("source")?,
        sentence_id: member_sentence_id(object.get("sentence_id")?)?,
        layout: MemberLayout::from_layout(
            decode_stream_layout_value(object.get("stream_layout")).ok()?,
        ),
    })
}

fn member_sentence_id(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|value| value.trim().parse().ok()))
        .or_else(|| value.as_bool().map(i64::from))
}

fn serialize_clusters(
    root: &Path,
    clusters: &serde_json::Map<String, Value>,
) -> Result<Vec<Value>, String> {
    let mut rows = Vec::new();
    let mut dismissals = None;
    for (raw_id, members) in clusters {
        let cluster_id = raw_id
            .parse::<i64>()
            .map_err(|_| format!("invalid discovery cluster id: {raw_id}"))?;
        let members = members
            .as_array()
            .ok_or_else(|| format!("invalid discovery cluster members: {raw_id}"))?;
        let members = members
            .iter()
            .map(normalize_member)
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| format!("invalid discovery cluster member: {raw_id}"))?;
        if members.is_empty() {
            continue;
        }
        if dismissals.is_none() {
            dismissals = Some(folded_dismissal_members(root)?);
        }
        let dismissals = dismissals.as_ref().expect("dismissals were loaded");
        let candidate = members.iter().map(Member::dismissal_key).collect();
        if !dismissal_suppressed(&candidate, dismissals) {
            rows.push(ranked_cluster(
                cluster_id,
                &candidate,
                members.len(),
                cluster_samples(root, &members),
            ));
        }
    }
    Ok(ordered_clusters(rows))
}

pub(super) struct RankedCluster {
    rank: (std::cmp::Reverse<(usize, usize, usize)>, i64),
    row: Value,
}

// Several sentences from one recording can outnumber a voice heard on many days.
// Use the same normalized segment identity as dismissal, including stream layout.
pub(super) fn ranked_cluster(
    id: i64,
    members: &BTreeSet<DiscoveryMember>,
    size: usize,
    samples: Vec<Value>,
) -> RankedCluster {
    let days = members.iter().map(|m| &m.0).collect::<BTreeSet<_>>().len();
    let segments = members
        .iter()
        .map(|m| (&m.0, &m.1, &m.2, &m.3))
        .collect::<BTreeSet<_>>()
        .len();
    RankedCluster {
        rank: (std::cmp::Reverse((days, segments, size)), id),
        row: json!({"cluster_id":id,"size":size,"segment_count":segments,"samples":samples}),
    }
}

pub(super) fn ordered_clusters(mut rows: Vec<RankedCluster>) -> Vec<Value> {
    rows.sort_by_key(|cluster| cluster.rank);
    rows.into_iter().map(|cluster| cluster.row).collect()
}

fn cluster_samples(root: &Path, members: &[Member]) -> Vec<Value> {
    let mut samples = samples_by_segment(root, members);
    if samples.len() < 3 {
        for member in members {
            if let Some(sample) = cluster_sample(root, member, None)
                && !samples.contains(&sample)
            {
                samples.push(sample);
            }
            if samples.len() == 3 {
                break;
            }
        }
    }
    samples
}

fn cluster_presence(root: &Path, cluster_id: i64) -> Result<Option<Value>, String> {
    let Some(cache) = load_discovery_cache(root) else {
        return Ok(None);
    };
    let clusters = cache
        .get("clusters")
        .and_then(Value::as_object)
        .ok_or_else(|| "invalid discovery cache clusters".to_owned())?;
    let cluster_key = cluster_id.to_string();
    let Some(raw_members) = clusters.get(&cluster_key) else {
        return Ok(None);
    };
    let raw_members = raw_members
        .as_array()
        .ok_or_else(|| format!("invalid discovery cluster members: {cluster_id}"))?;
    if raw_members.is_empty() {
        return Ok(None);
    }
    let members = raw_members
        .iter()
        .map(normalize_member)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| format!("invalid discovery cluster member: {cluster_id}"))?;
    let context = conversation_context(root, &members);
    let live = live_entities(root);
    let all_entities = live
        .iter()
        .map(|(_, entity)| (entity.id.clone(), entity.value.clone()))
        .collect::<Vec<_>>();
    let folders = live
        .iter()
        .map(|(dir, entity)| (entity.id.clone(), dir.clone()))
        .collect::<HashMap<_, _>>();
    let merged = merged_evidence_ids(root, &live);
    let principal_id = journal_principal_id(root);
    let owner_names = solstone_core_entity::journal_identity_names(root);
    let mut buckets = BTreeMap::<String, EvidenceBuckets>::new();
    let mut evidence_gaps = Vec::new();
    for segment in &context.segment_order {
        let segment_dir = match lookup_segment(
            root,
            &segment.0,
            &segment.1,
            &segment.2,
            Ok(layout_from_flag(segment.3)),
        ) {
            SegmentLookup::Present(path) => path,
            SegmentLookup::Absent => {
                evidence_gaps.push(json!({
                    "day": segment.0,
                    "stream_layout": segment.3,
                    "stream": segment.1,
                    "segment_key": segment.2,
                    "source": Value::Null,
                    "reason": "segment_missing",
                }));
                continue;
            }
            SegmentLookup::MalformedLayout => {
                evidence_gaps.push(json!({
                    "day": segment.0,
                    "stream_layout": segment.3,
                    "stream": segment.1,
                    "segment_key": segment.2,
                    "source": Value::Null,
                    "reason": "segment_identity_invalid",
                }));
                continue;
            }
            SegmentLookup::Failed(error) => {
                evidence_gaps.push(json!({
                    "day": segment.0,
                    "stream_layout": segment.3,
                    "stream": segment.1,
                    "segment_key": segment.2,
                    "source": Value::Null,
                    "reason": format!("segment_lookup_failed: {error}"),
                }));
                continue;
            }
        };
        let (evidence, gaps) = segment_evidence(&segment_dir, &all_entities, &owner_names, &merged);
        for gap in gaps {
            evidence_gaps.push(json!({
                "day": segment.0,
                "stream_layout": segment.3,
                "stream": segment.1,
                "segment_key": segment.2,
                "source": gap.0,
                "reason": gap.1,
            }));
        }
        let conversation = context
            .conversation_keys
            .get(segment)
            .expect("conversation context includes every segment");
        for (entity_id, sources) in evidence {
            let bucket = buckets.entry(entity_id).or_default();
            for source in sources {
                match source.as_str() {
                    "screen" => {
                        bucket.screen.insert(conversation.clone());
                    }
                    "meeting_day" => {
                        bucket.meeting_day.insert(segment.0.clone());
                    }
                    "setting" => {
                        bucket.setting.insert(conversation.clone());
                    }
                    "speakers" => {
                        bucket.speakers.insert(conversation.clone());
                    }
                    _ => {}
                }
            }
        }
    }
    let mut candidates = buckets
        .into_iter()
        .filter(|(entity_id, _)| principal_id.as_deref() != Some(entity_id))
        .filter_map(|(entity_id, bucket)| {
            presence_candidate(root, &all_entities, &folders, &entity_id, bucket)
        })
        .collect::<Vec<_>>();
    let mut co_presence = candidates
        .iter()
        .filter(|candidate| {
            candidate["screen_conversations"]
                .as_u64()
                .unwrap_or_default()
                > 0
                || candidate["meeting_days"].as_u64().unwrap_or_default() > 0
        })
        .cloned()
        .collect::<Vec<_>>();
    co_presence.sort_by(presence_sort);
    let co_presence_ids = co_presence
        .iter()
        .filter_map(|candidate| candidate["entity_id"].as_str())
        .collect::<BTreeSet<_>>();
    candidates.retain(|candidate| {
        !co_presence_ids.contains(candidate["entity_id"].as_str().unwrap_or_default())
    });
    let mut mention = candidates
        .into_iter()
        .filter(|candidate| {
            candidate["setting_conversations"]
                .as_u64()
                .unwrap_or_default()
                > 0
                || candidate["speaker_conversations"]
                    .as_u64()
                    .unwrap_or_default()
                    > 0
        })
        .collect::<Vec<_>>();
    mention.sort_by(mention_sort);

    let days = context
        .first_members
        .keys()
        .map(|(day, _, _, _)| day.clone())
        .collect::<BTreeSet<_>>();
    let streams = context
        .first_members
        .keys()
        .map(|(_, stream, _, _)| stream.clone())
        .collect::<BTreeSet<_>>();
    let mut presence = json!({
        "cluster_id": cluster_id,
        "facts": {
            "statement_count": raw_members.len(),
            "segment_count": context.first_members.len(),
            "day_count": days.len(),
            "streams": streams,
            "conversation_count": context.conversation_keys.values().collect::<BTreeSet<_>>().len(),
            "samples": context
                .segment_order
                .iter()
                .take(3)
                .filter_map(|segment| {
                    cluster_sample(
                        root,
                        context
                            .first_members
                            .get(segment)
                            .expect("segment order refers to a first member"),
                        Some(
                            context
                                .settings
                                .get(segment)
                                .expect("segment order has a setting")
                                .clone(),
                        ),
                    )
                })
                .collect::<Vec<_>>(),
        },
        "evidence_complete": evidence_gaps.is_empty(),
        "evidence_gaps": evidence_gaps,
        "candidates": {"co_presence": co_presence, "mention": mention},
    });
    // Sent back with a name or a dismissal, so that it reaches this voice only.
    if let Ok(digest) = lines_digest(raw_members) {
        presence["lines_digest"] = digest.into();
    }
    Ok(Some(presence))
}

struct ConversationContext {
    segment_order: Vec<(String, String, String, &'static str)>,
    first_members: BTreeMap<(String, String, String, &'static str), Member>,
    conversation_keys: BTreeMap<(String, String, String, &'static str), ConversationKey>,
    settings: BTreeMap<(String, String, String, &'static str), Option<String>>,
}

fn conversation_context(root: &Path, members: &[Member]) -> ConversationContext {
    let mut first_members = BTreeMap::new();
    let mut segment_order = Vec::new();
    for member in members {
        let segment = member.segment();
        if let std::collections::btree_map::Entry::Vacant(entry) = first_members.entry(segment) {
            segment_order.push(entry.key().clone());
            entry.insert(member.clone());
        }
    }
    let mut settings = BTreeMap::new();
    let mut conversation_keys = BTreeMap::new();
    for segment in first_members.keys() {
        let setting = resolved_segment_dir(
            root,
            &segment.0,
            &segment.1,
            &segment.2,
            layout_from_flag(segment.3),
        )
        .and_then(|path| setting_field(&path));
        let key = match &setting {
            Some(setting) if !setting.is_empty() => ConversationKey(
                segment.0.clone(),
                segment.3.to_owned(),
                segment.1.clone(),
                setting.clone(),
                String::new(),
            ),
            _ => ConversationKey(
                segment.0.clone(),
                segment.3.to_owned(),
                segment.1.clone(),
                "__segment__".to_owned(),
                segment.2.clone(),
            ),
        };
        settings.insert(segment.clone(), setting);
        conversation_keys.insert(segment.clone(), key);
    }
    ConversationContext {
        segment_order,
        first_members,
        conversation_keys,
        settings,
    }
}

fn samples_by_segment(root: &Path, members: &[Member]) -> Vec<Value> {
    let mut seen = BTreeSet::new();
    let mut samples = Vec::new();
    for member in members {
        if seen.insert(member.segment())
            && let Some(sample) = cluster_sample(root, member, None)
        {
            samples.push(sample);
        }
        if samples.len() == 3 {
            break;
        }
    }
    samples
}

fn cluster_sample(root: &Path, member: &Member, setting: Option<Option<String>>) -> Option<Value> {
    // A recording in the trash, or erased, is never offered as a sample.
    if solstone_core_segment::segment_removed(
        root,
        &member.day,
        &member.stream,
        &member.segment_key,
    ) {
        return None;
    }
    let segment_dir = resolved_segment_dir(
        root,
        &member.day,
        &member.stream,
        &member.segment_key,
        member.layout.layout(),
    )?;
    let (audio_url, _) = audio_info(
        &segment_dir,
        &member.day,
        &member.stream,
        &member.segment_key,
        &member.source,
        member.layout.layout(),
    );
    let row = sentence_row(&segment_dir, &member.source, member.sentence_id);
    let (offset_s, end_s) = row.as_ref().map_or((None, None), |row| {
        solstone_core_speaker_resolve::owner_candidate_hydrate::row_playback_range(
            row,
            &member.segment_key,
        )
    });
    let end_s = end_s.or_else(|| {
        let contents =
            fs::read_to_string(segment_dir.join(format!("{}.jsonl", member.source))).ok()?;
        let rows: Vec<Value> = contents
            .lines()
            .skip(1)
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        solstone_core_speaker_resolve::owner_candidate_hydrate::next_line_start(
            rows.iter(),
            offset_s?,
            &member.segment_key,
        )
    });
    let mut sample = json!({
        "day": member.day,
        "stream_layout": member.layout.flag(),
        "stream": member.stream,
        "segment_key": member.segment_key,
        "source": member.source,
        "sentence_id": member.sentence_id,
        "audio_url": audio_url,
        "offset_s": offset_s,
        "end_s": end_s,
        "text": row
            .as_ref()
            .and_then(|row| row.get("text"))
            .and_then(Value::as_str)
            .unwrap_or_default(),
    });
    if let Some(setting) = setting
        && let Some(object) = sample.as_object_mut()
    {
        object.insert("setting".to_owned(), json!(setting));
    }
    Some(sample)
}

fn sentence_row(segment_dir: &Path, source: &str, sentence_id: i64) -> Option<Value> {
    let contents = fs::read_to_string(segment_dir.join(format!("{source}.jsonl"))).ok()?;
    let lines = contents.lines().collect::<Vec<_>>();
    if sentence_id < 1 || usize::try_from(sentence_id).ok()? >= lines.len() {
        return None;
    }
    serde_json::from_str(lines[usize::try_from(sentence_id).ok()?]).ok()
}

fn setting_field(segment_dir: &Path) -> Option<String> {
    let first = fs::read_to_string(segment_dir.join("imported_audio.jsonl"))
        .ok()?
        .lines()
        .next()?
        .to_owned();
    serde_json::from_str::<Value>(&first)
        .ok()?
        .get("setting")?
        .as_str()
        .map(str::to_owned)
}

// This route deliberately scopes the much larger Python attribution reader to
// the frozen journal's speakers channel. The shared matcher already covers all
// eight tiers, including rapidfuzz-backed fuzzy resolution; setting, screen,
// and meeting inputs plus ambiguity-aware resolution need a future full port.
/// Each merged-away id with the id of the live entity that absorbed it, so
/// evidence recorded before a merge counts for the person it joined.
fn merged_evidence_ids(
    root: &Path,
    live: &[(String, solstone_core_entity::JournalEntity)],
) -> HashMap<String, String> {
    let id_by_folder = live
        .iter()
        .map(|(dir, entity)| (dir.as_str(), entity.id.as_str()))
        .collect::<HashMap<_, _>>();
    let folder_by_id = live
        .iter()
        .map(|(dir, entity)| (entity.id.as_str(), dir.as_str()))
        .collect::<HashMap<_, _>>();
    solstone_core_entity::entity_edge_aliases(root, |id| folder_by_id.get(id).copied())
        .into_iter()
        .filter_map(|alias| {
            let survivor = id_by_folder.get(alias.canonical.as_str())?;
            Some((alias.raw, (*survivor).to_owned()))
        })
        .collect()
}

fn segment_evidence(
    segment_dir: &Path,
    entities: &[(String, Value)],
    owner_names: &[String],
    merged: &HashMap<String, String>,
) -> (Evidence, EvidenceGaps) {
    if let Some(labels) = load_speaker_labels(segment_dir)
        && labels.get("candidate_evidence").is_some()
    {
        let candidate_evidence = labels
            .get("candidate_evidence")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|item| {
                let entity_id = item.get("entity_id")?.as_str()?.to_owned();
                let sources: Vec<String> = item
                    .get("sources")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect();
                Some((entity_id, sources))
            })
            .collect::<Vec<_>>();
        let mut evidence = Vec::new();
        let mut gaps = labels
            .get("candidate_evidence_gaps")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|gap| {
                Some((
                    gap.get("source")?.as_str()?.to_owned(),
                    gap.get("reason")?.as_str()?.to_owned(),
                ))
            })
            .collect::<EvidenceGaps>();
        for (entity_id, sources) in candidate_evidence {
            // A live id answers for itself; a merged-away one for its survivor.
            let entity_id = if entities.iter().any(|(id, _)| *id == entity_id) {
                entity_id
            } else {
                merged.get(&entity_id).cloned().unwrap_or(entity_id)
            };
            if entities
                .iter()
                .any(|(id, entity)| id == &entity_id && is_admissible_speaker_entity(entity))
            {
                evidence.push((entity_id, sources));
            } else {
                if sources.is_empty() {
                    gaps.push((
                        "candidate_evidence".to_owned(),
                        "candidate_evidence_entity_not_admissible_person".to_owned(),
                    ));
                } else {
                    gaps.extend(sources.into_iter().map(|source| {
                        (
                            source,
                            "candidate_evidence_entity_not_admissible_person".to_owned(),
                        )
                    }));
                }
            }
        }
        return (evidence, gaps);
    }
    let evidence = load_segment_speakers(segment_dir)
        .into_iter()
        .filter_map(|name| {
            let entity = crate::speakers_review::find_matching_entity_with_owner_names(
                &name,
                entities,
                owner_names,
            )?;
            entity
                .get("id")
                .and_then(Value::as_str)
                .map(|id| (id.to_owned(), vec!["speakers".to_owned()]))
        })
        .collect();
    (evidence, Vec::new())
}

fn presence_candidate(
    root: &Path,
    entities: &[(String, Value)],
    folders: &HashMap<String, String>,
    entity_id: &str,
    bucket: EvidenceBuckets,
) -> Option<Value> {
    let (_, entity) = entities.iter().find(|(id, _)| id == entity_id)?;
    if entity.get("blocked").is_some_and(value_truthy) {
        return None;
    }
    // Read-only presence badge, from the folder that holds the entity; this
    // listing does not write.
    let has_voice = folders
        .get(entity_id)
        .and_then(|dir| solstone_core_entity::entity_voiceprints_path(root, dir).ok())
        .is_some_and(|path| path.is_file());
    Some(json!({
        "entity_id": entity_id,
        "name": entity.get("name").cloned().unwrap_or_else(|| json!(entity_id)),
        "has_voice": has_voice,
        "screen_conversations": bucket.screen.len(),
        "meeting_days": bucket.meeting_day.len(),
        "setting_conversations": bucket.setting.len(),
        "speaker_conversations": bucket.speakers.len(),
    }))
}

fn presence_sort(left: &Value, right: &Value) -> std::cmp::Ordering {
    right["screen_conversations"]
        .as_u64()
        .cmp(&left["screen_conversations"].as_u64())
        .then_with(|| {
            right["meeting_days"]
                .as_u64()
                .cmp(&left["meeting_days"].as_u64())
        })
        .then_with(|| left["name"].as_str().cmp(&right["name"].as_str()))
        .then_with(|| left["entity_id"].as_str().cmp(&right["entity_id"].as_str()))
}

fn mention_sort(left: &Value, right: &Value) -> std::cmp::Ordering {
    right["setting_conversations"]
        .as_u64()
        .cmp(&left["setting_conversations"].as_u64())
        .then_with(|| {
            right["speaker_conversations"]
                .as_u64()
                .cmp(&left["speaker_conversations"].as_u64())
        })
        .then_with(|| left["name"].as_str().cmp(&right["name"].as_str()))
        .then_with(|| left["entity_id"].as_str().cmp(&right["entity_id"].as_str()))
}

fn resolve_statement_cluster(
    root: &Path,
    day: &str,
    stream: &str,
    segment_key: &str,
    source: &str,
    sentence_id: i64,
    layout: MemberLayout,
) -> Value {
    let Some(cache) = load_discovery_cache(root) else {
        return json!({"status": "cache_unavailable", "cluster_id": null});
    };
    let mut clusters = Vec::new();
    for (raw_id, members) in cache["clusters"].as_object().into_iter().flatten() {
        let Some(cluster_id) = raw_id.parse::<i64>().ok() else {
            return json!({"status": "cache_incomplete", "cluster_id": null});
        };
        let Some(members) = members.as_array() else {
            return json!({"status": "cache_incomplete", "cluster_id": null});
        };
        let Some(members) = members
            .iter()
            .map(normalize_member)
            .collect::<Option<Vec<_>>>()
        else {
            return json!({"status": "cache_incomplete", "cluster_id": null});
        };
        clusters.push((cluster_id, members));
    }
    clusters.sort_by_key(|(cluster_id, _)| *cluster_id);
    for (cluster_id, members) in clusters {
        for member in members {
            if member.day == day
                && member.stream == stream
                && member.segment_key == segment_key
                && member.source == source
                && member.sentence_id == sentence_id
                && member.layout == layout
            {
                return json!({"status": "hit", "cluster_id": cluster_id});
            }
        }
    }
    json!({"status": "miss", "cluster_id": null})
}

fn cluster_not_found(locale: &str, cluster_id: &str) -> Response {
    error_envelope(
        "speaker_review_unavailable",
        window_catalog::text(
            locale,
            "journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded",
        ),
        format!("Cluster {cluster_id} was not found. Run a discovery scan first."),
        StatusCode::NOT_FOUND,
    )
    .into_response()
}

fn folded_dismissal_members(root: &Path) -> Result<Vec<BTreeSet<DiscoveryMember>>, String> {
    let path = root.join("speakers/cluster-dismissals.jsonl");
    let contents = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("failed to read {}: {error}", path.display())),
    };
    let mut dismissals = Vec::new();
    for (index, line) in contents.lines().enumerate() {
        let event: Value = serde_json::from_str(line)
            .map_err(|error| format!("invalid dismissal line {}: {error}", index + 1))?;
        let members = event
            .get("members")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("invalid dismissal members on line {}", index + 1))?;
        let dismissed = members
            .iter()
            .map(|member| normalize_member(member).map(|member| member.dismissal_key()))
            .collect::<Option<BTreeSet<_>>>()
            .ok_or_else(|| format!("invalid dismissal member on line {}", index + 1))?;
        dismissals.push(dismissed);
    }
    Ok(fold_dismissal_members(&dismissals))
}

impl Member {
    fn dismissal_key(&self) -> DiscoveryMember {
        (
            self.day.clone(),
            self.layout.flag().to_owned(),
            self.stream.clone(),
            self.segment_key.clone(),
            self.source.clone(),
            self.sentence_id,
        )
    }

    fn segment(&self) -> (String, String, String, &'static str) {
        (
            self.day.clone(),
            self.stream.clone(),
            self.segment_key.clone(),
            self.layout.flag(),
        )
    }
}

fn layout_from_flag(flag: &str) -> SegmentLayout {
    match flag {
        "direct" => SegmentLayout::Direct,
        _ => SegmentLayout::Named,
    }
}

fn resolved_segment_dir(
    root: &Path,
    day: &str,
    stream: &str,
    segment_key: &str,
    layout: SegmentLayout,
) -> Option<PathBuf> {
    match lookup_segment(root, day, stream, segment_key, Ok(layout)) {
        SegmentLookup::Present(path) => Some(path),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;

    use serde_json::json;

    use super::{merged_evidence_ids, segment_evidence};

    #[test]
    fn speaker_evidence_regression_recurrence_precedes_volume_in_scan_and_cache() {
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        let clip = |day, segment, sentence| {
            json!({
                "day":day,"stream_layout":"named","stream":"main","segment_key":segment,
                "source":"audio","sentence_id":sentence
            })
        };
        let a = |sentence| clip("20260101", "120000_1", sentence);
        let b = |sentence| clip("20260102", "120000_1", sentence);
        let clusters = json!({
            "0":[a(1),a(2),a(3),a(4)],
            "9":[a(5), clip("20260101","130000_1",6)],
            "2":[a(7),b(8)], "10":[a(9),b(10)],
            "4":[a(11),b(12),b(13)],
            "5":[a(14),b(15),clip("20260103","120000_1",16)]
        });
        fs::create_dir(root.join("speakers")).unwrap();
        fs::write(
            root.join("speakers/cluster-dismissals.jsonl"),
            json!({"members":clusters["5"]}).to_string(),
        )
        .unwrap();
        let cache = super::serialize_clusters(root, clusters.as_object().unwrap()).unwrap();
        let scan = crate::speakers_discovery_write::serialize_scan_clusters(
            root,
            &serde_json::from_value(clusters).unwrap(),
        )
        .unwrap();
        for rows in [&cache, &scan] {
            assert_eq!(
                rows.iter()
                    .map(|r| r["cluster_id"].as_i64().unwrap())
                    .collect::<Vec<_>>(),
                [4, 2, 10, 9, 0]
            );
            assert_eq!(rows[0]["segment_count"], 2);
            assert_eq!(rows[4]["size"], 4);
        }
        assert_eq!(scan[0]["samples"][0], a(11));
    }

    #[test]
    fn evidence_naming_a_merged_away_id_counts_for_the_person_it_joined() {
        let temporary = tempfile::tempdir().expect("temporary journal");
        let root = temporary.path();
        // The survivor's file names an id other than its folder.
        fs::create_dir_all(root.join("entities/t")).expect("entity directory");
        fs::write(
            root.join("entities/t/entity.json"),
            json!({"id":"u","name":"You","type":"Person"}).to_string(),
        )
        .expect("survivor");
        fs::write(
            root.join("entities/retired.json"),
            json!({"ids":{"old":{"state":"merged","dir":"old","successor":"u"}}}).to_string(),
        )
        .expect("merge record");
        let segment = root.join("chronicle/segment");
        fs::create_dir_all(segment.join("talents")).expect("talents directory");
        fs::write(
            segment.join("talents/speaker_labels.json"),
            json!({"candidate_evidence": [
                {"entity_id":"old","sources":["screen"]},
                {"entity_id":"u","sources":["speakers"]}
            ]})
            .to_string(),
        )
        .expect("speaker labels");

        let live = solstone_core_entity::live_journal_entities(root).expect("entities");
        let entities = live
            .iter()
            .map(|(_, entity)| (entity.id.clone(), entity.value.clone()))
            .collect::<Vec<_>>();
        let merged = merged_evidence_ids(root, &live);
        let (evidence, gaps) = segment_evidence(&segment, &entities, &[], &merged);

        assert_eq!(
            evidence,
            vec![
                ("u".to_owned(), vec!["screen".to_owned()]),
                ("u".to_owned(), vec!["speakers".to_owned()])
            ]
        );
        assert!(gaps.is_empty(), "{gaps:?}");
    }

    #[test]
    fn persisted_candidate_evidence_keeps_only_admitted_people_and_reports_gaps() {
        let temporary = tempfile::tempdir().expect("temporary journal");
        let talents = temporary.path().join("talents");
        fs::create_dir_all(&talents).expect("talents directory");
        fs::write(
            talents.join("speaker_labels.json"),
            json!({
                "candidate_evidence": [
                    {"entity_id":"person","sources":["speakers"]},
                    {"entity_id":"tool","sources":["setting"]},
                    {"entity_id":"blocked","sources":["screen"]},
                    {"entity_id":"missing","sources":[]}
                ],
                "candidate_evidence_gaps": [
                    {"source":"legacy","reason":"already_recorded"}
                ]
            })
            .to_string(),
        )
        .expect("speaker labels");
        let entities = vec![
            (
                "person".to_owned(),
                json!({"id":"person","name":"Person","type":"Person"}),
            ),
            (
                "tool".to_owned(),
                json!({"id":"tool","name":"Tool","type":"Tool"}),
            ),
            (
                "blocked".to_owned(),
                json!({"id":"blocked","name":"Blocked","type":"Person","blocked":true}),
            ),
        ];

        let (evidence, gaps) = segment_evidence(temporary.path(), &entities, &[], &HashMap::new());

        assert_eq!(
            evidence,
            vec![("person".to_owned(), vec!["speakers".to_owned()])]
        );
        assert_eq!(
            gaps,
            vec![
                ("legacy".to_owned(), "already_recorded".to_owned()),
                (
                    "setting".to_owned(),
                    "candidate_evidence_entity_not_admissible_person".to_owned(),
                ),
                (
                    "screen".to_owned(),
                    "candidate_evidence_entity_not_admissible_person".to_owned(),
                ),
                (
                    "candidate_evidence".to_owned(),
                    "candidate_evidence_entity_not_admissible_person".to_owned(),
                ),
            ]
        );
    }

    #[test]
    fn fallback_name_matching_uses_the_admitted_person_filter() {
        let temporary = tempfile::tempdir().expect("temporary journal");
        let talents = temporary.path().join("talents");
        fs::create_dir_all(&talents).expect("talents directory");
        fs::write(
            talents.join("speakers.json"),
            json!(["Deploy Bot", "Ada Lovelace"]).to_string(),
        )
        .expect("speakers");
        let entities = vec![
            (
                "tool".to_owned(),
                json!({"id":"tool","name":"Deploy Bot","type":"Tool"}),
            ),
            (
                "person".to_owned(),
                json!({"id":"person","name":"Ada Lovelace","type":"Person"}),
            ),
        ];

        let (evidence, gaps) = segment_evidence(temporary.path(), &entities, &[], &HashMap::new());

        assert_eq!(
            evidence,
            vec![("person".to_owned(), vec!["speakers".to_owned()])]
        );
        assert!(gaps.is_empty());
    }
}
