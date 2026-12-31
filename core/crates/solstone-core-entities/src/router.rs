// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(test)]
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::{Extension, Path as RoutePath, Query, RawQuery, Request, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::envelope::{ErrorEnvelope, not_found_fallback};
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::refusal::MergeRepairRequired;
use solstone_core_convey_http::window_catalog::{response_locale, strings, text};
use solstone_core_entity::{ChosenEntity, EntityLifecycleError};
use solstone_core_entity_matching::{
    EntityNameCandidate, EntityNameMatchOutcome, NameMatcher, PoliteCandidateMeta, name_filter_key,
};
use solstone_core_facets::TitledFacet;
use solstone_core_indexer::entity_search::json_truthy;
use solstone_core_indexer_query::{
    EdgeEvidenceRequest, EdgeFilters, EdgeQueryError, IndexAccessError, IndexDegraded,
    NETWORK_EVIDENCE_LIMIT_MAX, NETWORK_NEIGHBOR_LIMIT_MAX, NetworkOverviewRequest, NetworkRequest,
    Order, OwnerBoundary, QueryBoundary, SearchHit, SearchRequest, coverage, indexed_entity_ids,
    is_safe_entity_id_component, load_edge_evidence, load_entity_network, load_network_overview,
    search,
};

use crate::model::{
    ATTENDANCE_KINDS, ReasonCode, RefusalDetail, Shown, connections_horizon_note, entities_copy,
    entity_changed, refusal, refusal_label, refusal_with_status,
};

#[derive(Clone)]
pub(crate) struct RouterState {
    pub(crate) journal_root: PathBuf,
}

fn unresolved_voiceprint_encoder() -> solstone_core_entity::EncoderIdentity {
    solstone_core_entity::EncoderIdentity {
        id: "unresolved".to_owned(),
        sha256: "0000000000000000000000000000000000000000000000000000000000000000".to_owned(),
        width: 256,
    }
}

fn has_voiceprint_in_entity_dir(journal_root: &Path, entity_dir: &str) -> bool {
    // Scoped facet rows already resolved the effective ID to this durable
    // directory. Resolving it again for each row rewalks every identity.
    solstone_core_entity::entity_voiceprints_path(journal_root, entity_dir)
        .is_ok_and(|path| path.exists())
}

fn valid_last_seen_day(relationship: &Value) -> Option<&str> {
    let last_seen = relationship.get("last_seen")?.as_str()?;
    solstone_core_time::parse_day(last_seen)
        .is_some()
        .then_some(last_seen)
}

fn link_established_day<'a>(
    relationship: &'a Value,
    observations: Option<&'a solstone_core_facets::ObservationSummary>,
    today: &str,
) -> Option<&'a str> {
    let last_seen = valid_last_seen_day(relationship).filter(|&day| day <= today);
    let source_day = observations
        .and_then(|summary| summary.latest_source_day.as_deref())
        .filter(|&day| day <= today);
    last_seen.into_iter().chain(source_day).max()
}

/// When an entity was last active in one facet: the latest source day its name
/// came up in your journal (via last seen, observation source day, or detected
/// mentions on or before today), not a record timestamp.
fn scoped_activity_ts(
    relationship: &Value,
    observations: Option<&solstone_core_facets::ObservationSummary>,
    detected_day: Option<&str>,
    today: &str,
    zone: &solstone_core_journal_config::TimeZone,
) -> Option<i64> {
    let established = link_established_day(relationship, observations, today);
    let best_day = established.into_iter().chain(detected_day).max()?;
    solstone_core_entity::journal_day_start_ms(best_day, zone)
}

/// When an entity was last active anywhere in the journal: its latest day in a
/// facet that still holds it, or the last day its own record was seen.
fn entity_activity_ts(
    facet_activity_ts: Option<i64>,
    identity: &Value,
    today: &str,
    zone: &solstone_core_journal_config::TimeZone,
) -> Option<i64> {
    let last_seen_ts = valid_last_seen_day(identity)
        .filter(|&day| day <= today)
        .and_then(|day| solstone_core_entity::journal_day_start_ms(day, zone));
    facet_activity_ts.max(last_seen_ts)
}

/// A facet link as the detected-mention lookup asks about it.
fn detected_link_ref<'a>(
    scoped: &'a solstone_core_facets::ScopedFacetEntity,
    observations: Option<&'a solstone_core_facets::ObservationSummary>,
    today: &str,
) -> solstone_core_facets::DetectedLinkRef<'a> {
    solstone_core_facets::DetectedLinkRef {
        relationship_dir: &scoped.relationship_dir,
        entity_dir: &scoped.entity_dir,
        entity_id: &scoped.entity_id,
        entity_type: scoped.identity.get("type").and_then(Value::as_str),
        identity: &scoped.identity,
        established_day: link_established_day(&scoped.relationship, observations, today),
    }
}

/// Fields a facet link holds about its entity in that facet.
const LINK_FIELDS: [&str; 6] = [
    "description",
    "tags",
    "detached",
    "attached_at",
    "updated_at",
    "last_seen",
];

/// Carry a facet link's own fields onto the identity it names, so a facet
/// view shows the entity as that facet holds it.
fn insert_link_fields(object: &mut serde_json::Map<String, Value>, relationship: &Value) {
    for field in LINK_FIELDS {
        if let Some(value) = relationship.get(field).filter(|value| !value.is_null()) {
            object.insert(field.to_owned(), value.clone());
        }
    }
}

/// Record an activity timestamp and its journal-local day, both `null` when
/// the journal has no source day for the entity on or before today.
fn insert_activity(
    object: &mut serde_json::Map<String, Value>,
    activity_ts: Option<i64>,
    zone: &solstone_core_journal_config::TimeZone,
) {
    object.insert("last_active_ts".to_owned(), json!(activity_ts));
    object.insert(
        "last_active_day".to_owned(),
        json!(activity_ts.and_then(|ts| solstone_core_entity::last_active_day_for_ts(ts, zone))),
    );
}

impl Deref for RouterState {
    type Target = PathBuf;

    fn deref(&self) -> &Self::Target {
        &self.journal_root
    }
}

/// Build the mergeable entity and facet-curation API route surface.
pub fn api_router(journal_root: impl AsRef<Path>) -> Router {
    api_router_from_state(Arc::new(RouterState {
        journal_root: journal_root.as_ref().to_path_buf(),
    }))
}

fn api_router_from_state(state: Arc<RouterState>) -> Router {
    Router::new()
        .route(
            "/app/entities/api/journal/entity/{entity_id}/voice-samples",
            get(crate::voice_samples::panel),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/voice-samples/remove",
            post(crate::voice_samples::remove_route),
        )
        .route("/app/entities/api/state", get(state_route))
        .route("/app/entities/api/network", get(index_plate_network))
        .route("/app/entities/api/history", get(index_plate_history))
        .route("/app/entities/api/overview", get(index_plate_overview))
        .route("/app/entities/api/search", get(index_plate_search))
        .route("/app/entities/api/types", get(types_route))
        .route("/app/entities/api/journal", get(journal_route))
        .route(
            "/app/entities/api/journal/summary",
            get(journal_summary_route),
        )
        .route(
            "/app/entities/api/journal/last-mentioned",
            get(journal_last_mentioned_route),
        )
        .route(
            "/app/entities/api/journal/tidy-up",
            get(journal_tidy_up_route),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}",
            get(journal_entity_route)
                .put(update_journal_entity_route)
                .delete(crate::trash_delete::delete_entity),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/delete",
            get(crate::trash_delete::preview),
        )
        .route(
            "/app/entities/api/journal/delete",
            post(crate::trash_delete::delete_set),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/faces",
            get(crate::photo_routes::panel),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/faces/crop/{key}",
            get(crate::photo_routes::crop),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/photo",
            get(crate::photo_routes::photo),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/faces/choose",
            post(crate::photo_routes::choose),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/faces/reject",
            post(crate::photo_routes::reject),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/faces/dismiss",
            post(crate::photo_routes::dismiss),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/faces/undo",
            post(crate::photo_routes::undo),
        )
        .route(
            "/app/entities/api/journal/faces/clear",
            post(crate::photo_routes::clear),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/history",
            get(history_route),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/linkedin",
            get(linkedin_route).post(linkedin_not_them_route),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/observations",
            get(journal_observations_route),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/restore",
            post(restore_journal_entity_version_route),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/block",
            post(block_journal_entity_route),
        )
        .route(
            "/app/entities/api/journal/entity/{entity_id}/unblock",
            post(unblock_journal_entity_route),
        )
        .route(
            "/app/entities/api/journal/block",
            post(block_journal_entities_route),
        )
        .route(
            "/app/entities/api/journal/unblock",
            post(unblock_journal_operation_route),
        )
        .route("/app/entities/api/merge", post(merge_route))
        .route(
            "/app/entities/api/merge-candidates",
            get(merge_candidates_route),
        )
        .route(
            "/app/entities/api/record-merge-candidate",
            post(record_merge_candidate_route),
        )
        .route(
            "/app/entities/api/accept-merge-candidate",
            post(accept_merge_candidate_route),
        )
        .route(
            "/app/entities/api/dismiss-merge-candidate",
            post(dismiss_merge_candidate_route),
        )
        .route("/app/entities/api/review", get(review_route))
        .route("/app/entities/api/review/sweep", post(sweep_review_route))
        .route(
            "/app/entities/api/review/restore",
            post(restore_review_route),
        )
        .route("/app/entities/api/ambiguities", get(ambiguities_route))
        .route(
            "/app/entities/api/ambiguities/group-resolve",
            post(group_resolve_ambiguities_route),
        )
        .route(
            "/app/entities/api/ambiguities/{ambiguity_id}/resolve",
            post(resolve_ambiguity_route),
        )
        .route(
            "/app/entities/api/ambiguities/{ambiguity_id}/dismiss",
            post(dismiss_ambiguity_route),
        )
        .route("/app/entities/api/move", post(move_route))
        .route(
            "/app/entities/api/{facet_name}",
            get(facet_route).post(create_entity_route),
        )
        .route(
            "/app/entities/api/{facet_name}/resolve",
            get(resolve_facet_entity_route),
        )
        .route(
            "/app/entities/api/{facet_name}/detected",
            get(detected_route).post(detect_entity_route),
        )
        .route(
            "/app/entities/api/{facet_name}/detected/hide",
            post(hide_detected_route),
        )
        .route(
            "/app/entities/api/{facet_name}/detected/unhide",
            post(unhide_detected_route),
        )
        .route(
            "/app/entities/api/{facet_name}/update-detected",
            post(update_detected_route),
        )
        .route("/app/entities/api/{facet_name}/attach", post(attach_route))
        .route("/app/entities/api/{facet_name}/aka", post(aka_route))
        .route(
            "/app/entities/api/{facet_name}/update",
            put(update_entity_route),
        )
        .route(
            "/app/entities/api/{facet_name}/update-description",
            post(update_description_route),
        )
        .route(
            "/app/entities/api/{facet_name}/observations",
            get(observations_route),
        )
        .route(
            "/app/entities/api/{facet_name}/observe",
            post(observe_route),
        )
        .route(
            "/app/entities/api/{facet_name}/entity/{entity_id}",
            get(entity_detail_route).delete(detach_route),
        )
        .route(
            "/app/entities/api/{facet_name}/entity/{entity_id}/grid",
            get(grid_route),
        )
        .route(
            "/app/entities/api/{facet_name}/entity/{entity_id}/description",
            put(update_path_description_route),
        )
        .route(
            "/app/entities/api/{facet_name}/entity/{entity_id}/observations/{obs_id}",
            patch(edit_observation_route),
        )
        .route(
            "/app/entities/api/{facet_name}/entity/{entity_id}/observations/{obs_id}/hide",
            post(hide_observation_route),
        )
        .route(
            "/app/entities/api/{facet_name}/entity/{entity_id}/observations/{obs_id}/unhide",
            post(unhide_observation_route),
        )
        .route(
            "/app/entities/api/{facet_name}/entity/{entity_id}/observations/{obs_id}/move",
            post(move_observation_route),
        )
        .route(
            "/app/curation/api/facet/candidates",
            get(curation_candidates_route),
        )
        .route(
            "/app/curation/api/facet/accept",
            post(accept_facet_candidate_route),
        )
        .route(
            "/app/curation/api/facet/dismiss",
            post(dismiss_facet_candidate_route),
        )
        .route(
            "/app/curation/api/facet/restore",
            post(restore_facet_candidate_route),
        )
        .layer(axum::middleware::from_fn(crate::model::localize_refusal))
        .with_state(state)
}

// Kept for in-crate test use only (see router_tests.rs); deliberately excluded from the crate's public API — api_router() is the real external surface.
#[allow(dead_code)]
pub(crate) fn router(journal_root: impl AsRef<Path>) -> Router {
    api_router(journal_root).fallback(not_found_fallback)
}

#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) enum ForcedWriteOutcome {
    Contended,
    Acquired,
}

#[cfg(test)]
thread_local! {
    static FORCED_WRITE_OUTCOME: Cell<Option<ForcedWriteOutcome>> = const { Cell::new(None) };
}

#[cfg(test)]
pub(crate) struct ForcedWriteGuard;

#[cfg(test)]
pub(crate) fn force_write_outcome(outcome: ForcedWriteOutcome) -> ForcedWriteGuard {
    FORCED_WRITE_OUTCOME.with(|cell| cell.set(Some(outcome)));
    ForcedWriteGuard
}

#[cfg(test)]
impl Drop for ForcedWriteGuard {
    fn drop(&mut self) {
        FORCED_WRITE_OUTCOME.with(|cell| cell.set(None));
    }
}

#[cfg(test)]
fn forced_lock_timeout() -> solstone_core_entity::LockError {
    solstone_core_entity::LockError::Timeout(solstone_core_entity::LockTimeout {
        path: PathBuf::from("health/locks/test"),
        timeout: std::time::Duration::from_millis(1),
    })
}

async fn run_facet_entity_write<T, F>(
    operation: F,
) -> Result<Result<T, solstone_core_facets::FacetEntityWriteError>, tokio::task::JoinError>
where
    F: FnOnce() -> Result<T, solstone_core_facets::FacetEntityWriteError> + Send + 'static,
    T: Send + 'static,
{
    #[cfg(test)]
    {
        if let Some(ForcedWriteOutcome::Contended) = FORCED_WRITE_OUTCOME.with(|cell| cell.get()) {
            return Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
                solstone_core_facets::FacetTrustLockError::Lock(forced_lock_timeout()),
            )));
        }
    }
    solstone_core_serving::seam::run_blocking(operation).await
}

async fn run_entity_write<T, F>(
    operation: F,
) -> Result<Result<T, solstone_core_entity::EntityWriteError>, tokio::task::JoinError>
where
    F: FnOnce() -> Result<T, solstone_core_entity::EntityWriteError> + Send + 'static,
    T: Send + 'static,
{
    #[cfg(test)]
    {
        if let Some(ForcedWriteOutcome::Contended) = FORCED_WRITE_OUTCOME.with(|cell| cell.get()) {
            return Ok(Err(solstone_core_entity::EntityWriteError::TrustLock(
                solstone_core_entity::EntityTrustLockError::Lock(forced_lock_timeout()),
            )));
        }
    }
    solstone_core_serving::seam::run_blocking(operation).await
}

async fn run_entity_lifecycle<T, F>(
    operation: F,
) -> Result<Result<T, solstone_core_entity::EntityLifecycleError>, tokio::task::JoinError>
where
    F: FnOnce() -> Result<T, solstone_core_entity::EntityLifecycleError> + Send + 'static,
    T: Send + 'static,
{
    #[cfg(test)]
    {
        if let Some(ForcedWriteOutcome::Contended) = FORCED_WRITE_OUTCOME.with(|cell| cell.get()) {
            return Ok(Err(solstone_core_entity::EntityLifecycleError::TrustLock(
                solstone_core_entity::EntityTrustLockError::Lock(forced_lock_timeout()),
            )));
        }
    }
    solstone_core_serving::seam::run_blocking(operation).await
}

async fn run_observation_write<T, F>(
    operation: F,
) -> Result<Result<T, solstone_core_facets::ObservationWriteError>, tokio::task::JoinError>
where
    F: FnOnce() -> Result<T, solstone_core_facets::ObservationWriteError> + Send + 'static,
    T: Send + 'static,
{
    #[cfg(test)]
    {
        if let Some(ForcedWriteOutcome::Contended) = FORCED_WRITE_OUTCOME.with(|cell| cell.get()) {
            return Ok(Err(solstone_core_facets::ObservationWriteError::TrustLock(
                solstone_core_facets::FacetTrustLockError::Lock(forced_lock_timeout()),
            )));
        }
    }
    solstone_core_serving::seam::run_blocking(operation).await
}

#[derive(Deserialize)]
struct Candidates {
    facet: Option<String>,
    status: Option<String>,
}
#[derive(Deserialize)]
struct FacetFlags {
    include_detached: Option<String>,
    include_blocked: Option<String>,
}

#[derive(Default, Deserialize)]
struct IndexPlateQuery {
    entity: Option<String>,
    peer: Option<String>,
    #[serde(default)]
    kinds: Vec<String>,
    facet: Option<String>,
    day_from: Option<String>,
    day_to: Option<String>,
    limit: Option<String>,
    offset: Option<String>,
    evidence_limit: Option<String>,
    include_principal: Option<String>,
}

#[derive(Default, Deserialize)]
struct EntitySearchQuery {
    query: Option<String>,
    #[serde(rename = "type")]
    entity_type: Option<String>,
    facet: Option<String>,
    since: Option<String>,
    limit: Option<String>,
}

#[derive(Clone, Copy)]
enum IndexPlateRoute {
    Network,
    History,
    Overview,
}

const RESOLUTION_FUZZY_THRESHOLD: f64 = 90.0;

#[derive(Clone, Default)]
pub(crate) struct EntitySearchParams {
    pub(crate) query: Option<String>,
    pub(crate) entity_type: Option<String>,
    pub(crate) facet: Option<String>,
    pub(crate) since: Option<String>,
    pub(crate) limit: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntitySearchFailure {
    ActivityUnavailable,
    IndexBusy,
    IndexStale,
    IndexUnavailable,
}

#[derive(Clone)]
struct FacetResolutionEntity {
    entity_dir: String,
    identity: Value,
    resolution: solstone_core_entity::EntityResolutionEntity,
}

#[derive(Clone)]
struct IndexPlateEntity {
    entity_dir: String,
    written: bool,
    identity: Value,
    resolution: solstone_core_entity::EntityResolutionEntity,
}

enum FacetResolutionError {
    Facet(solstone_core_facets::FacetEntityWriteError),
    Resolution(solstone_core_entity::EntityResolutionError),
}

/// Load the entity slice shared by the read and recording resolution-door routes.
fn load_facet_resolution_entities(
    journal_root: &Path,
    facet_name: &str,
    include_blocked: bool,
) -> Result<Vec<FacetResolutionEntity>, FacetResolutionError> {
    solstone_core_facets::list_scoped_facet_entities(
        journal_root,
        facet_name,
        false,
        include_blocked,
    )
    .map_err(FacetResolutionError::Facet)
    .map(|entities| {
        entities
            .into_iter()
            .map(|entity| FacetResolutionEntity {
                entity_dir: entity.entity_dir,
                resolution: solstone_core_entity::EntityResolutionEntity {
                    id: Some(entity.entity_id),
                    name: identity_name(&entity.identity),
                    aka: identity_string_list(&entity.identity, "aka"),
                    emails: identity_string_list(&entity.identity, "emails"),
                    blocked: entity.blocked,
                },
                identity: entity.identity,
            })
            .collect()
    })
}

fn identity_name(identity: &Value) -> String {
    identity
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn identity_string_list(identity: &Value, key: &str) -> Vec<String> {
    identity
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

fn load_journal_resolution_entities(
    journal_root: &Path,
) -> Result<Vec<IndexPlateEntity>, solstone_core_entity::EntityStoreError> {
    let groups = solstone_core_entity::read_identity_group_map(journal_root)?;
    let mut entity_dirs = groups.groups.into_values().flatten().collect::<Vec<_>>();
    entity_dirs.sort();
    let mut entities = Vec::new();
    for entity_dir in entity_dirs {
        let Some(identity) = solstone_core_entity::read_entity_identity(journal_root, &entity_dir)?
        else {
            continue;
        };
        let value = identity.value().clone();
        let blocked = value.get("blocked") == Some(&Value::Bool(true));
        entities.push(IndexPlateEntity {
            entity_dir: entity_dir.clone(),
            written: identity.was_written(),
            identity: value,
            resolution: solstone_core_entity::EntityResolutionEntity {
                id: Some(entity_dir),
                name: identity_name(identity.value()),
                aka: identity_string_list(identity.value(), "aka"),
                emails: identity_string_list(identity.value(), "emails"),
                blocked,
            },
        });
    }
    Ok(entities)
}

fn exact_journal_entity_dir(entities: &[IndexPlateEntity], query: &str) -> Option<String> {
    let query = query.trim();
    if query.is_empty() {
        return None;
    }
    if let Some(entity) = entities.iter().find(|entity| entity.entity_dir == query) {
        return Some(entity.entity_dir.clone());
    }
    entities
        .iter()
        .filter(|entity| entity.identity.get("id").and_then(Value::as_str) == Some(query))
        .min_by_key(|entity| (!entity.written, entity.entity_dir.as_str()))
        .map(|entity| entity.entity_dir.clone())
}

fn find_journal_principal_dir(
    journal_root: &Path,
) -> Result<Option<(String, Value)>, solstone_core_entity::EntityStoreError> {
    solstone_core_entity::journal_principal_entry(journal_root)
}

fn identity_polite_meta(identity: &Value) -> PoliteCandidateMeta {
    PoliteCandidateMeta::typed(
        identity.get("type").and_then(Value::as_str),
        solstone_core_entity::identity_is_principal(identity),
    )
}

fn journal_resolution_slice(
    entities: &[IndexPlateEntity],
) -> (
    Vec<solstone_core_entity::EntityResolutionEntity>,
    Vec<PoliteCandidateMeta>,
) {
    entities
        .iter()
        .filter(|entity| !entity.resolution.blocked)
        .map(|entity| {
            (
                entity.resolution.clone(),
                identity_polite_meta(&entity.identity),
            )
        })
        .unzip()
}

fn index_plate_entity_as_facet(entity: &IndexPlateEntity) -> FacetResolutionEntity {
    FacetResolutionEntity {
        entity_dir: entity.entity_dir.clone(),
        identity: entity.identity.clone(),
        resolution: entity.resolution.clone(),
    }
}

fn resolution_candidate_payloads(
    candidates: &[solstone_core_entity::ResolutionCandidate],
    entities: &[FacetResolutionEntity],
) -> Vec<Value> {
    candidates
        .iter()
        .map(|candidate| {
            let entity = entities
                .iter()
                .find(|entity| entity.resolution.id.as_deref() == Some(candidate.id.as_str()));
            json!({
                "name": candidate.name,
                "id": candidate.id,
                "type": entity
                    .and_then(|entity| entity.identity.get("type"))
                    .cloned()
                    .unwrap_or(Value::Null),
            })
        })
        .collect()
}

fn closest_resolution_candidate_payloads(
    query: &str,
    entities: &[FacetResolutionEntity],
) -> Vec<Value> {
    let sorted_query = solstone_core_entity_matching::token_sort(query);
    let mut scored: Vec<_> = entities
        .iter()
        .filter_map(|entity| {
            let id = entity.resolution.id.as_ref()?.clone();
            let score = std::iter::once(entity.resolution.name.as_str())
                .chain(entity.resolution.aka.iter().map(String::as_str))
                .filter(|choice| !choice.is_empty())
                .map(|choice| {
                    rapidfuzz::fuzz::ratio(
                        sorted_query.chars(),
                        solstone_core_entity_matching::token_sort(choice).chars(),
                    ) * 100.0
                })
                .max_by(f64::total_cmp)
                .unwrap_or(0.0);
            Some((
                score,
                entity.resolution.name.clone(),
                id,
                entity.identity.clone(),
            ))
        })
        .collect();
    scored.sort_by(|left, right| {
        right
            .0
            .total_cmp(&left.0)
            .then_with(|| left.1.cmp(&right.1))
            .then_with(|| left.2.cmp(&right.2))
    });

    let mut names = BTreeSet::new();
    scored
        .into_iter()
        .filter(|(_, name, _, _)| names.insert(name.clone()))
        .take(3)
        .map(|(_, name, id, identity)| {
            json!({
                "name": name,
                "id": id,
                "type": identity.get("type").cloned().unwrap_or(Value::Null),
            })
        })
        .collect()
}

fn resolution_error_response(error: FacetResolutionError) -> Response {
    match error {
        FacetResolutionError::Resolution(
            solstone_core_entity::EntityResolutionError::ResolvedChoiceEntityAbsent { .. },
        ) => refusal(
            ReasonCode::ResolvedChoiceEntityAbsent,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet",
            ),
        ),
        FacetResolutionError::Resolution(
            solstone_core_entity::EntityResolutionError::ResolvedChoiceEntityBlocked { .. },
        ) => refusal(
            ReasonCode::ResolvedChoiceEntityBlocked,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.recorded.entity.choice.is.hidden",
            ),
        ),
        FacetResolutionError::Resolution(solstone_core_entity::EntityResolutionError::Read(
            solstone_core_entity::EntityStoreError::AmbiguityInvalidRow { path, .. },
        )) => refusal(
            ReasonCode::EntityAmbiguityCorrupt,
            RefusalDetail::Formatted(
                "journal.window.entities.response.ambiguity.file.corrupt",
                vec![("file_path", path.display().to_string())],
            ),
        ),
        FacetResolutionError::Facet(error) => {
            refusal(ReasonCode::EntityOperationFailed, error.to_string())
        }
        FacetResolutionError::Resolution(error) => {
            refusal(ReasonCode::EntityOperationFailed, error.to_string())
        }
    }
}

/// The entity whose id is exactly `id`, when that's also a name that a person
/// and a thing share: the friend with the id austin, beside the city. Such a
/// name fits both, so the id is the only way to say which is meant.
fn named_by_shared_id(id: &str, entities: Vec<FacetResolutionEntity>) -> Option<Value> {
    use solstone_core_entity_matching::normalize_resolution_query;

    let type_of = |entity: &FacetResolutionEntity| {
        entity
            .identity
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let index = entities
        .iter()
        .position(|entity| entity.resolution.id.as_deref() == Some(id))?;
    let own_type = type_of(&entities[index]);
    let is_person = solstone_core_entity::entity_type_is_person;
    let query = normalize_resolution_query(id);
    let shared = entities.iter().any(|other| {
        is_person(own_type.as_deref()) != is_person(type_of(other).as_deref())
            && std::iter::once(&other.resolution.name)
                .chain(&other.resolution.aka)
                .any(|name| normalize_resolution_query(name) == query)
    });
    entities
        .into_iter()
        .nth(index)
        .filter(|_| shared)
        .map(|entity| entity.identity)
}

async fn resolve_facet_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet_name): RoutePath<String>,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Response {
    if let Some(response) = admitted(&b) {
        return response;
    }
    let Some(name) = query
        .get("name")
        .map(|name| name.trim())
        .filter(|name| !name.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.name.is.required"),
        );
    };
    let name = name.to_owned();
    let facet_exists = root.join("facets").join(&facet_name).is_dir();
    let id_root = Arc::clone(&root);
    let id_facet = facet_name.clone();
    let id = name.clone();
    if let Ok(Ok(Some(identity))) = solstone_core_serving::seam::run_blocking(move || {
        load_facet_resolution_entities(&id_root, &id_facet, false)
            .map(|entities| named_by_shared_id(&id, entities))
    })
    .await
    {
        return Json(json!({
            "facet_exists": facet_exists,
            "resolved": identity,
            "candidates": [],
            "blocked": false,
            "blocked_name": null,
        }))
        .into_response();
    }
    let primary_root = Arc::clone(&root);
    let primary_facet = facet_name.clone();
    let primary_name = name.clone();
    let primary = match solstone_core_serving::seam::run_blocking(move || {
        let entities = load_facet_resolution_entities(&primary_root, &primary_facet, false)?;
        let resolution_entities: Vec<_> = entities
            .iter()
            .map(|entity| entity.resolution.clone())
            .collect();
        let polite_meta: Vec<_> = entities
            .iter()
            .map(|entity| identity_polite_meta(&entity.identity))
            .collect();
        let resolution = solstone_core_entity::record_entity_resolution_with_polite_meta(
            &primary_root,
            &primary_name,
            &resolution_entities,
            &polite_meta,
            None,
            solstone_core_entity::NameOf::UNKNOWN,
            json!({"kind":"facet","facet":primary_facet}),
            Value::Null,
            RESOLUTION_FUZZY_THRESHOLD,
            true,
        )
        .map_err(FacetResolutionError::Resolution)?;
        Ok::<_, FacetResolutionError>((entities, resolution))
    })
    .await
    {
        Ok(Ok(primary)) => primary,
        Ok(Err(error)) => return resolution_error_response(error),
        Err(_) => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.resolution.task.failed",
                ),
            );
        }
    };

    let (entities, resolution) = primary;
    let (blocked, blocked_name) =
        if resolution.outcome == solstone_core_entity::EntityResolutionOutcome::Resolved {
            (false, None)
        } else {
            let blocked_root = Arc::clone(&root);
            let blocked_facet = facet_name.clone();
            let blocked_name_query = name.clone();
            match solstone_core_serving::seam::run_blocking(move || {
                let entities = load_facet_resolution_entities(&blocked_root, &blocked_facet, true)?;
                let entities: Vec<_> = entities
                    .into_iter()
                    .filter(|entity| entity.resolution.blocked)
                    .collect();
                let resolution_entities: Vec<_> = entities
                    .iter()
                    .map(|entity| entity.resolution.clone())
                    .collect();
                let polite_meta: Vec<_> = entities
                    .iter()
                    .map(|entity| identity_polite_meta(&entity.identity))
                    .collect();
                let resolution = solstone_core_entity::record_entity_resolution_with_polite_meta(
                    &blocked_root,
                    &blocked_name_query,
                    &resolution_entities,
                    &polite_meta,
                    None,
                    solstone_core_entity::NameOf::UNKNOWN,
                    json!({"kind":"facet","facet":blocked_facet}),
                    Value::Null,
                    RESOLUTION_FUZZY_THRESHOLD,
                    true,
                )
                .map_err(FacetResolutionError::Resolution)?;
                Ok::<_, FacetResolutionError>((entities, resolution))
            })
            .await
            {
                Ok(Ok((entities, resolution)))
                    if resolution.outcome
                        == solstone_core_entity::EntityResolutionOutcome::Resolved =>
                {
                    let name = resolution
                        .entity_index
                        .and_then(|index| entities.get(index))
                        .map(|entity| entity.resolution.name.clone());
                    (name.is_some(), name)
                }
                Ok(Ok(_)) => (false, None),
                Ok(Err(error)) => return resolution_error_response(error),
                Err(_) => {
                    return refusal(
                        ReasonCode::EntityOperationFailed,
                        RefusalDetail::Catalog(
                            "journal.window.entities.response.detail.resolution.task.failed",
                        ),
                    );
                }
            }
        };

    let (resolved, candidates) = match resolution.outcome {
        solstone_core_entity::EntityResolutionOutcome::Resolved => (
            resolution
                .entity_index
                .and_then(|index| entities.get(index))
                .map(|entity| entity.identity.clone()),
            Vec::new(),
        ),
        solstone_core_entity::EntityResolutionOutcome::Ambiguous => (
            None,
            resolution_candidate_payloads(&resolution.candidates, &entities),
        ),
        solstone_core_entity::EntityResolutionOutcome::NoMatch => (
            None,
            closest_resolution_candidate_payloads(&name, &entities),
        ),
    };
    Json(json!({
        "facet_exists": facet_exists,
        "resolved": resolved,
        "candidates": candidates,
        "blocked": blocked,
        "blocked_name": blocked_name,
    }))
    .into_response()
}

fn invalid_entity_type() -> Response {
    refusal(ReasonCode::InvalidEntityType, RefusalDetail::EntityTypes)
}

fn own_entity_stays_a_person() -> Response {
    refusal(
        ReasonCode::InvalidEntityType,
        RefusalDetail::Catalog(
            "journal.window.entities.response.detail.your.own.entity.is.a.person",
        ),
    )
}

async fn detect_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet_name): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(response) = admitted(&b) {
        return response;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: Value = match serde_json::from_slice::<Value>(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let Some(day) = body.get("day").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.day.is.required"),
        );
    };
    let Some(entity_type) = body.get("type").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.type.is.required"),
        );
    };
    let Some(entity_query) = body.get("entity").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.is.required"),
        );
    };
    let Some(description) = body.get("description").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.description.is.required",
            ),
        );
    };
    if !solstone_core_entity::ENTITY_TYPES.contains(&entity_type) {
        return invalid_entity_type();
    }

    let day = day.to_owned();
    let entity_type = entity_type.to_owned();
    let entity_query = entity_query.to_owned();
    let description = description.to_owned();
    let primary_root = Arc::clone(&root);
    let primary_facet = facet_name.clone();
    let primary_day = day.clone();
    let primary_query = entity_query.clone();
    let asked = solstone_core_entity::NameOf::typed(Some(&entity_type));
    let primary = match solstone_core_serving::seam::run_blocking(move || {
        let entities = load_facet_resolution_entities(&primary_root, &primary_facet, false)?;
        let resolution_entities: Vec<_> = entities
            .iter()
            .map(|entity| entity.resolution.clone())
            .collect();
        let origin = json!({
            "lane":"apps.entities.detect",
            "facet":primary_facet,
            "day":primary_day,
            "field":"entity",
        });
        let scope = json!({"kind":"facet","facet":primary_facet});
        let polite_meta: Vec<_> = entities
            .iter()
            .map(|entity| identity_polite_meta(&entity.identity))
            .collect();
        let resolution = solstone_core_entity::record_entity_resolution_with_polite_meta(
            &primary_root,
            &primary_query,
            &resolution_entities,
            &polite_meta,
            None,
            asked,
            scope,
            origin,
            RESOLUTION_FUZZY_THRESHOLD,
            false,
        )
        .map_err(FacetResolutionError::Resolution)?;
        Ok::<_, FacetResolutionError>((entities, resolution))
    })
    .await
    {
        Ok(Ok(primary)) => primary,
        Ok(Err(error)) => return resolution_error_response(error),
        Err(_) => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.resolution.task.failed",
                ),
            );
        }
    };

    let (entities, resolution) = primary;
    if resolution.outcome != solstone_core_entity::EntityResolutionOutcome::Resolved {
        let blocked_root = Arc::clone(&root);
        let blocked_facet = facet_name.clone();
        let blocked_query = entity_query.clone();
        let blocked = match solstone_core_serving::seam::run_blocking(move || {
            let entities = load_facet_resolution_entities(&blocked_root, &blocked_facet, true)?;
            let entities: Vec<_> = entities
                .into_iter()
                .filter(|entity| entity.resolution.blocked)
                .collect();
            let resolution_entities: Vec<_> = entities
                .iter()
                .map(|entity| entity.resolution.clone())
                .collect();
            let scope = json!({"kind":"facet","facet":blocked_facet});
            let polite_meta: Vec<_> = entities
                .iter()
                .map(|entity| identity_polite_meta(&entity.identity))
                .collect();
            let resolution = solstone_core_entity::record_entity_resolution_with_polite_meta(
                &blocked_root,
                &blocked_query,
                &resolution_entities,
                &polite_meta,
                None,
                asked,
                scope,
                Value::Null,
                RESOLUTION_FUZZY_THRESHOLD,
                true,
            )
            .map_err(FacetResolutionError::Resolution)?;
            Ok::<_, FacetResolutionError>((entities, resolution))
        })
        .await
        {
            Ok(Ok(blocked)) => blocked,
            Ok(Err(error)) => return resolution_error_response(error),
            Err(_) => {
                return refusal(
                    ReasonCode::EntityOperationFailed,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.resolution.task.failed",
                    ),
                );
            }
        };
        if blocked.1.outcome == solstone_core_entity::EntityResolutionOutcome::Resolved {
            let name = blocked
                .1
                .entity_index
                .and_then(|index| blocked.0.get(index))
                .map(|entity| entity.resolution.name.as_str())
                .filter(|name| !name.is_empty())
                .unwrap_or(&entity_query);
            return refusal(ReasonCode::EntityBlocked, name.to_owned());
        }
    }

    let name = if resolution.outcome == solstone_core_entity::EntityResolutionOutcome::Resolved {
        resolution
            .entity_index
            .and_then(|index| entities.get(index))
            .map(|entity| entity.resolution.name.clone())
            .unwrap_or_else(|| entity_query.clone())
    } else {
        entity_query.clone()
    };
    let response_name = name.clone();
    match run_facet_entity_write(move || {
        solstone_core_facets::save_detected_entity(
            &root,
            &facet_name,
            &day,
            &entity_type,
            &name,
            &description,
        )
    })
    .await
    {
        Ok(Ok(_)) => Json(json!({"success":true,"name":response_name})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityExists { .. }))
        | Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.invalid.detected.entity",
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityTrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.detected.entity.save.failed",
            ),
        ),
    }
}

pub(crate) fn admitted(b: &AccessBasis) -> Option<Response> {
    (!require_access(b)).then(|| {
        refusal(
            ReasonCode::AgentUnavailable,
            RefusalDetail::Catalog("journal.window.entities.response.detail.access.denied"),
        )
    })
}

async fn state_route(
    Extension(b): Extension<AccessBasis>,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    Json(json!({"entities_copy":entities_copy(response_locale(locale)),"attendance_kinds":ATTENDANCE_KINDS}))
        .into_response()
}
async fn types_route(Extension(b): Extension<AccessBasis>) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    Json(json!({"types":solstone_core_entity::ENTITY_TYPES.map(|name|json!({"name":name}))}))
        .into_response()
}
async fn facet_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(f): RoutePath<String>,
    Query(q): Query<FacetFlags>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let d = q.include_detached.as_deref() == Some("true");
    let k = q.include_blocked.as_deref() == Some("true");
    match solstone_core_serving::seam::run_blocking(move || {
        let entities = solstone_core_facets::list_scoped_facet_entities(&root, &f, d, k)?;
        let faces_enabled = crate::photos::enabled_for_lists(&root);
        let zone = solstone_core_journal_config::owner_zone(&root);
        let today =
            solstone_core_time::day_key(Timestamp::now().to_zoned_datetime(zone.clone()).date());
        let summaries: Vec<_> = entities
            .iter()
            .map(|entity| {
                solstone_core_facets::observation_summary(&root, &f, &entity.relationship_dir).ok()
            })
            .collect();
        let link_refs: Vec<_> = entities
            .iter()
            .zip(&summaries)
            .map(|(entity, summary)| {
                let established_day =
                    link_established_day(&entity.relationship, summary.as_ref(), &today);
                solstone_core_facets::DetectedLinkRef {
                    relationship_dir: &entity.relationship_dir,
                    entity_dir: &entity.entity_dir,
                    entity_id: &entity.entity_id,
                    entity_type: entity
                        .identity
                        .get("type")
                        .and_then(serde_json::Value::as_str),
                    identity: &entity.identity,
                    established_day,
                }
            })
            .collect();
        let detected_days =
            solstone_core_facets::load_detected_link_days(&root, &f, &link_refs, &today)?;
        let mut attached = Vec::new();
        for (entity, summary) in entities.into_iter().zip(summaries) {
            let detected_day = detected_days
                .get(&entity.relationship_dir)
                .map(String::as_str);
            let activity_ts = scoped_activity_ts(
                &entity.relationship,
                summary.as_ref(),
                detected_day,
                &today,
                &zone,
            );
            let voiceprint = has_voiceprint_in_entity_dir(&root, &entity.entity_dir);
            let mut value = with_label_text(entity.identity);
            let object = value
                .as_object_mut()
                .expect("identity reader returns objects");
            object.insert(
                "observation_count".to_owned(),
                json!(summary.map(|summary| summary.count)),
            );
            object.insert("has_voiceprint".to_owned(), json!(voiceprint));
            object.insert(
                "has_photo".to_owned(),
                json!(crate::photos::has_photo_in_dir(
                    &root,
                    &entity.entity_dir,
                    faces_enabled
                )),
            );
            insert_link_fields(object, &entity.relationship);
            insert_activity(object, activity_ts, &zone);
            attached.push(value);
        }
        // When what the facet hides can't be read, no detection is listed
        // and the answer says so; attached entities still are.
        let recent = match solstone_core_facets::load_detected_entities_recent(&root, &f, 30) {
            Ok(recent) => Some(recent),
            Err(solstone_core_facets::FacetEntityWriteError::HiddenUndecidable(error)) => {
                log::warn!("detections not listed facet={f}: {error}");
                None
            }
            Err(error) => return Err(error),
        };
        Ok::<_, solstone_core_facets::FacetEntityWriteError>((attached, recent))
    })
    .await
    {
        Ok(Ok((attached, Some(recent)))) => Json(json!({
            "attached": attached,
            "detected": recent.detected,
            "hidden": recent.hidden,
            "hidden_unreadable": false,
        }))
        .into_response(),
        Ok(Ok((attached, None))) => Json(json!({
            "attached": attached,
            "detected": [],
            "hidden": [],
            "hidden_unreadable": true,
        }))
        .into_response(),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.facet.read.failed"),
        ),
    }
}
/// Mark each detected row a hide covers: `hidden: true`, and `hidden_by`
/// naming the owner or the hidden entity.
fn mark_hidden_rows(
    rows: &mut [serde_json::Value],
    keys: &solstone_core_entity::hidden_names::HiddenKeys,
) {
    use solstone_core_entity::hidden_names::HiddenBy;
    for row in rows {
        let name = row
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let entity_type = row.get("type").and_then(serde_json::Value::as_str);
        let hidden_by = match keys.hidden_by_typed(&name, entity_type) {
            Some(HiddenBy::Owner) => json!({"kind": "owner"}),
            Some(HiddenBy::Entity(entity)) => {
                json!({"kind": "entity", "id": entity.id, "name": entity.name})
            }
            None => continue,
        };
        if let Some(object) = row.as_object_mut() {
            object.insert("hidden".to_owned(), serde_json::Value::Bool(true));
            object.insert("hidden_by".to_owned(), hidden_by);
        }
    }
}

async fn detected_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(f): RoutePath<String>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let day = q.get("day").cloned().unwrap_or_default();
    if day.is_empty() {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.day.is.required"),
        );
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let mut rows = solstone_core_facets::read_detected_entities(&root, &f, &day)?;
        let keys = solstone_core_entity::hidden_names::facet_hidden_keys(&root, &f)?;
        mark_hidden_rows(&mut rows, &keys);
        Ok::<_, solstone_core_facets::FacetEntityWriteError>(rows)
    })
    .await
    {
        Ok(Ok(v)) => Json(json!({"total":v.len(),"items":v})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::HiddenUndecidable(_))) => refusal(
            ReasonCode::EntityRecordDamaged,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are",
            ),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.detected.read.failed"),
        ),
    }
}

async fn merge_candidates_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    Query(q): Query<Candidates>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_entity::load_merge_candidates(&root, q.facet.as_deref(), q.status.as_deref())
    })
    .await
    {
        Ok(Ok(v)) => Json(json!({"total":v.len(),"items":v})).into_response(),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.candidate.read.failed"),
        ),
    }
}
/// The ids a suggestion to merge `source` into `target` is about, or why there
/// is none: a name is unclear, or the two are a person and a place.
fn merge_candidate_ids(
    source: &str,
    target: &str,
    saved: &[solstone_core_entity::JournalEntity],
) -> Result<(String, String), RefusalDetail> {
    let source = merge_candidate_id(source, saved)?;
    let target = merge_candidate_id(target, saved)?;
    let type_of = |id: &str| {
        saved
            .iter()
            .find(|entity| entity.id == id)
            .map(|entity| entity.entity_type())
    };
    let apart = type_of(&source)
        .zip(type_of(&target))
        .is_some_and(|(source, target)| solstone_core_entity::types_apart(source, target));
    if apart {
        return Err(RefusalDetail::Catalog(
            "journal.window.entities.response.merge.refusal.person.place",
        ));
    }
    Ok((source, target))
}

/// The id a suggestion to merge `name` is about: the one saved entity with that
/// name, or the name's slug when nobody saved has it. A saved entity's exact id
/// is that one. Merges are permanent, so a name that could be either of two is
/// refused, and so is one whose slug is only the id of somebody else's name.
fn merge_candidate_id(
    name: &str,
    saved: &[solstone_core_entity::JournalEntity],
) -> Result<String, RefusalDetail> {
    use solstone_core_entity::{entity_type_is_person, entity_type_is_place};
    use solstone_core_entity_matching::{
        NameSpelling, SpellingRelation, normalize_resolution_query,
    };

    let slug = solstone_core_entity_matching::written_entity_id(name);
    let holder = saved.iter().find(|entity| entity.id == slug);
    if slug == name && holder.is_some() {
        return Ok(slug);
    }
    let query = normalize_resolution_query(name);
    let named: Vec<_> = saved
        .iter()
        .filter(|entity| {
            !entity.is_blocked()
                && normalize_resolution_query(&entity.resolution_entity().name) == query
        })
        .collect();
    match named.as_slice() {
        [] => {
            // Different names can make one slug. Only a name in plain letters
            // can be an older one of whoever holds it now.
            if let Some(holder) = holder
                && NameSpelling::new(name)
                    .to_id_holder(solstone_core_entity::identity_names(&holder.value))
                    != SpellingRelation::Same
            {
                return Err(RefusalDetail::Formatted(
                    "journal.window.entities.response.merge.refusal.name.missing",
                    vec![
                        ("name", name.to_owned()),
                        ("id", slug),
                        ("other", holder.resolution_entity().name),
                    ],
                ));
            }
            Ok(slug)
        }
        [one] => Ok(one.id.clone()),
        several => {
            let people = several
                .iter()
                .filter(|entity| entity_type_is_person(entity.entity_type()))
                .count();
            let places: Vec<_> = several
                .iter()
                .filter(|entity| entity_type_is_place(entity.entity_type()))
                .collect();
            if people == 0 || people == several.len() {
                if let [place] = places[..] {
                    return Ok(place.id.clone());
                }
                if places.is_empty() && several.iter().any(|entity| entity.id == slug) {
                    return Ok(slug);
                }
            }
            Err(RefusalDetail::NameShared {
                name: name.to_owned(),
                ids: several.iter().map(|entity| entity.id.clone()).collect(),
            })
        }
    }
}

async fn record_merge_candidate_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog("journal.window.entities.response.detail.facet.is.required"),
            );
        }
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(facet) = body.get("facet").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.facet.is.required"),
        );
    };
    let Some(day) = body.get("day").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.day.is.required"),
        );
    };
    let Some(source) = body.get("source").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.source.is.required"),
        );
    };
    let Some(target) = body.get("target").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.target.is.required"),
        );
    };
    let Some(evidence) = body.get("evidence").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.evidence.is.required"),
        );
    };
    let lookup_root = Arc::clone(&root);
    let names = (source.to_owned(), target.to_owned());
    let (source_slug, target_slug) = match solstone_core_serving::seam::run_blocking(move || {
        let saved = solstone_core_entity::load_all_journal_entities(&lookup_root)?;
        Ok::<_, solstone_core_entity::EntityStoreError>(merge_candidate_ids(
            &names.0, &names.1, &saved,
        ))
    })
    .await
    {
        Ok(Ok(Ok(ids))) => ids,
        Ok(Ok(Err(why))) => {
            return refusal(ReasonCode::InvalidRequestValue, why);
        }
        _ => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.merge.candidate.record.failed",
                ),
            );
        }
    };
    if source_slug == target_slug {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity",
            ),
        );
    }
    let basis = body
        .get("basis")
        .and_then(serde_json::Value::as_str)
        .filter(|basis| !basis.is_empty())
        .unwrap_or("name-variant")
        .to_owned();
    let parse_integer = |value: &serde_json::Value| {
        value
            .as_i64()
            .or_else(|| value.as_str().and_then(|value| value.parse::<i64>().ok()))
    };
    let detections = body.get("detections").and_then(parse_integer);
    let needs = body.get("needs").and_then(parse_integer);
    let facet = facet.to_owned();
    let day = day.to_owned();
    let source = source.to_owned();
    let target = target.to_owned();
    let evidence = evidence.to_owned();
    // What a dismissed suggestion of this pair answers.
    let kept_separate = json!({
        "facet": facet, "source": source, "source_slug": source_slug,
        "target": target, "target_slug": target_slug, "status": "dismissed",
    });
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_entity::record_merge_candidate(
            &root,
            &facet,
            &day,
            &source,
            &source_slug,
            &target,
            &target_slug,
            &evidence,
            Some(&basis),
            detections,
            needs,
        )
    })
    .await
    {
        Ok(Ok((row, created))) => {
            Json(json!({"success":true,"row":row,"created":created})).into_response()
        }
        Ok(Err(solstone_core_entity::EntityReviewCandidateError::KeptSeparate)) => {
            Json(json!({"success":true,"row":kept_separate,"created":false})).into_response()
        }
        Ok(Err(error)) => entity_review_candidate_error_response(
            error,
            "journal.window.entities.response.detail.merge.candidate.record.failed",
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.merge.candidate.record.failed",
            ),
        ),
    }
}

fn entity_merge_candidate_error(key: &str, error: impl Into<String>) -> Response {
    Json(json!({
        "status": "error",
        "kind": "entity_merge",
        "key": key,
        "error": error.into(),
    }))
    .into_response()
}

pub(crate) fn entity_review_candidate_error_response(
    error: solstone_core_entity::EntityReviewCandidateError,
    detail_id: &'static str,
) -> Response {
    match error {
        solstone_core_entity::EntityReviewCandidateError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )
        | solstone_core_entity::EntityReviewCandidateError::Lock(
            solstone_core_entity::LockError::Timeout(_),
        ) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(detail_id),
        ),
    }
}

fn merge_report_value(report: &solstone_core_entity::EntityMergeReport) -> serde_json::Value {
    json!({
        "merge_id": report.merge_id,
        "source_id": report.source_id,
        "target_id": report.target_id,
        "completed_phases": report.completed_phases,
        "aliases_added": report.aliases_added,
        "emails_added": report.emails_added,
    })
}

fn merge_error_is_busy(error: &solstone_core_entity::EntityMergeError) -> bool {
    matches!(
        error,
        solstone_core_entity::EntityMergeError::Write(
            solstone_core_entity::EntityWriteError::TrustLock(
                solstone_core_entity::EntityTrustLockError::Lock(
                    solstone_core_entity::LockError::Timeout(_)
                )
            )
        ) | solstone_core_entity::EntityMergeError::Write(
            solstone_core_entity::EntityWriteError::AmbiguityLock(
                solstone_core_entity::LockError::Timeout(_)
            )
        )
    )
}

fn classified_operation_error(detail: String) -> Response {
    let lowered = detail.to_lowercase();
    if lowered.contains("not found") {
        refusal(ReasonCode::EntityNotFound, detail)
    } else if lowered.contains("hidden") {
        refusal(ReasonCode::EntityBlocked, detail)
    } else if lowered.contains("must be different")
        || lowered.contains("two principal")
        || lowered.contains("both are marked as you")
        || lowered.contains("isn't a person")
    {
        refusal(ReasonCode::InvalidRequestValue, detail)
    } else if lowered.contains("lock") || lowered.contains("timed out") || lowered.contains("busy")
    {
        refusal(ReasonCode::EntityBusy, detail)
    } else {
        refusal(ReasonCode::EntityOperationFailed, detail)
    }
}

fn repair_envelope(detail: String, locale: &str) -> ErrorEnvelope {
    ErrorEnvelope {
        error: refusal_label(locale),
        reason_code: ReasonCode::EntityOperationFailed.as_str().to_owned(),
        detail,
    }
}

pub(crate) fn classify_merge_error(
    error: &solstone_core_entity::EntityMergeError,
    locale: &str,
) -> Response {
    use solstone_core_entity::EntityMergeRefusal;

    match error {
        solstone_core_entity::EntityMergeError::Rejected(reason) => {
            let code = match reason {
                EntityMergeRefusal::SourceMissing(_) | EntityMergeRefusal::TargetMissing(_) => {
                    ReasonCode::EntityNotFound
                }
                EntityMergeRefusal::SourceHidden | EntityMergeRefusal::TargetHidden => {
                    ReasonCode::EntityBlocked
                }
                EntityMergeRefusal::Changed => ReasonCode::EntityChanged,
                EntityMergeRefusal::SameEntity
                | EntityMergeRefusal::BothPrincipal
                | EntityMergeRefusal::PrincipalIntoNonPerson
                | EntityMergeRefusal::PersonIntoNonPerson
                | EntityMergeRefusal::PlaceIntoPerson
                | EntityMergeRefusal::NoType => ReasonCode::InvalidRequestValue,
            };
            refusal(code, RefusalDetail::Merge(reason.clone()))
        }
        solstone_core_entity::EntityMergeError::Failed {
            failed_phase,
            report,
            ..
        } => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(MergeRepairRequired {
                envelope: repair_envelope(error.to_string(), locale),
                failed_phase: failed_phase.clone(),
                source_id: report.source_id.clone(),
                target_id: report.target_id.clone(),
                operation_state: "partially_applied".to_owned(),
                mutation_applied: true,
                source_state: json!({"id": report.source_id}),
                target_state: json!({"id": report.target_id}),
                safe_remediation: text(locale, "journal.window.entities.response.merge.repair"),
            }),
        )
            .into_response(),
        _ => classified_operation_error(error.to_string()),
    }
}

fn body_bool(body: &serde_json::Value, name: &str, default: bool) -> bool {
    let Some(value) = body.get(name) else {
        return default;
    };
    value.as_bool().unwrap_or_else(|| {
        matches!(
            value.as_str().unwrap_or_default().to_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

fn merge_preview_value(
    preview: solstone_core_entity::EntityMergePreview,
    both_have_profile_pic: bool,
) -> serde_json::Value {
    json!({
        "source_id": preview.source_id,
        "target_id": preview.target_id,
        "target_identity": preview.target_identity,
        "aliases_added": preview.aliases_added,
        "emails_added": preview.emails_added,
        "voiceprints_added": preview.voiceprints_added,
        "voiceprints_target_total": preview.voiceprints_target_total,
        "notes_on_source": preview.notes_on_source,
        "speaker_labels": preview.speaker_labels,
        "activity_records": preview.activity_records,
        "both_have_profile_pic": both_have_profile_pic,
        // Remaining changes include photos and related links.
        "other_changes_not_previewed": true,
    })
}

async fn merge_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = response_locale(locale);
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.source.slug.is.required",
                ),
            );
        }
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(source_slug) = body.get("source_slug").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.source.slug.is.required",
            ),
        );
    };
    let Some(target_slug) = body.get("target_slug").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.target.slug.is.required",
            ),
        );
    };
    let commit = body_bool(&body, "commit", false);
    let options = solstone_core_entity::EntityMergeOptions {
        keep_source_as_aka: body_bool(&body, "keep_source_as_aka", true),
    };
    // The folder a page showed each in, beside its id.
    let folder = |field: &str| body.get(field).and_then(Value::as_str).map(str::to_owned);
    let (source_folder, target_folder) = (folder("source_folder"), folder("target_folder"));
    let source_slug = source_slug.to_owned();
    let target_slug = target_slug.to_owned();
    if !commit {
        return match solstone_core_serving::seam::run_blocking(
            move || -> Result<_, solstone_core_entity::EntityMergeError> {
                let preview = solstone_core_entity::preview_entity_merge(
                    &root,
                    ChosenEntity {
                        id: &source_slug,
                        folder: source_folder.as_deref(),
                    },
                    ChosenEntity {
                        id: &target_slug,
                        folder: target_folder.as_deref(),
                    },
                    options,
                )?;
                // From the folder the page showed, as the preview itself.
                let has_profile_pic = |id: &str, folder: Option<&str>| {
                    use solstone_core_entity::faceprints;
                    match folder {
                        Some(folder) => faceprints::read_confirmed_photo_in_dir(&root, folder),
                        None => faceprints::confirmed_photo(&root, id),
                    }
                    .is_ok_and(|photo| photo.is_some())
                };
                let both_have_profile_pic = has_profile_pic(&source_slug, source_folder.as_deref())
                    && has_profile_pic(&target_slug, target_folder.as_deref());
                Ok((preview, both_have_profile_pic))
            },
        )
        .await
        {
            Ok(Ok((preview, both_have_profile_pic))) => {
                Json(merge_preview_value(preview, both_have_profile_pic)).into_response()
            }
            Ok(Err(error)) if merge_error_is_busy(&error) => refusal(
                ReasonCode::EntityBusy,
                RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
            ),
            Ok(Err(error)) => classify_merge_error(&error, locale),
            Err(_) => refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.merge.preview.failed",
                ),
            ),
        };
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let fallback_encoder = unresolved_voiceprint_encoder();
        solstone_core_entity::commit_entity_merge(
            &root,
            ChosenEntity {
                id: &source_slug,
                folder: source_folder.as_deref(),
            },
            ChosenEntity {
                id: &target_slug,
                folder: target_folder.as_deref(),
            },
            options,
            &fallback_encoder,
        )
    })
    .await
    {
        Ok(Ok(report)) => Json(merge_report_value(&report)).into_response(),
        Ok(Err(error)) if merge_error_is_busy(&error) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(error)) => classify_merge_error(&error, locale),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.merge.commit.failed"),
        ),
    }
}

/// A suggested merge keeps the merged name as an alias in its preview and its
/// commit, as the manual merge here does by default.
const SUGGESTED_MERGE: solstone_core_entity::EntityMergeOptions =
    solstone_core_entity::EntityMergeOptions {
        keep_source_as_aka: true,
    };

/// A suggestion whose two have since become a person and a place isn't merged.
fn suggested_merge_still_stands(
    root: &Path,
    source: &str,
    target: &str,
) -> Result<(), solstone_core_entity::EntityMergeError> {
    let saved = solstone_core_entity::read_identity_map(root)?;
    if saved.is_person_and_place(root, source, target) {
        return Err(solstone_core_entity::EntityMergeError::Rejected(
            solstone_core_entity::EntityMergeRefusal::Changed,
        ));
    }
    Ok(())
}

async fn accept_merge_candidate_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = response_locale(locale);
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog("journal.window.entities.response.detail.facet.is.required"),
            );
        }
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(facet) = body.get("facet").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.facet.is.required"),
        );
    };
    let Some(source_slug) = body.get("source_slug").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.source.slug.is.required",
            ),
        );
    };
    let Some(target_slug) = body.get("target_slug").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.target.slug.is.required",
            ),
        );
    };
    let commit = body
        .get("commit")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let facet = facet.to_owned();
    let source_slug = source_slug.to_owned();
    let target_slug = target_slug.to_owned();
    let key = format!("{facet}|{source_slug}|{target_slug}");

    let candidate = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let facet = facet.clone();
        let source_slug = source_slug.clone();
        let target_slug = target_slug.clone();
        move || {
            solstone_core_entity::load_merge_candidates(&root, Some(&facet), None).map(|rows| {
                rows.into_iter().find(|row| {
                    row.get("source_slug").and_then(serde_json::Value::as_str)
                        == Some(source_slug.as_str())
                        && row.get("target_slug").and_then(serde_json::Value::as_str)
                            == Some(target_slug.as_str())
                })
            })
        }
    })
    .await
    {
        Ok(Ok(Some(candidate))) => candidate,
        Ok(Ok(None)) => {
            return entity_merge_candidate_error(
                &key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.not.found",
                ),
            );
        }
        _ => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.candidate.read.failed",
                ),
            );
        }
    };
    let status = candidate
        .get("status")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("open");

    if !commit {
        if status != "open" {
            return entity_merge_candidate_error(
                &key,
                strings(
                    locale,
                    "journal.window.entities.response.candidate.status.preview",
                    [("status", status)],
                ),
            );
        }
        let preview = solstone_core_serving::seam::run_blocking({
            let root = Arc::clone(&root);
            let source_slug = source_slug.clone();
            let target_slug = target_slug.clone();
            move || {
                suggested_merge_still_stands(&root, &source_slug, &target_slug)?;
                solstone_core_entity::preview_entity_merge(
                    &root,
                    &source_slug,
                    &target_slug,
                    SUGGESTED_MERGE,
                )
            }
        })
        .await;
        return match preview {
            Ok(Ok(preview)) => Json(json!({
                "status": "preview",
                "kind": "entity_merge",
                "key": key,
                "fields": {
                    "akas_added": preview.aliases_added,
                    "emails_added_count": preview.emails_added,
                    "voiceprints_added": preview.voiceprints_added,
                    "voiceprints_target_total": preview.voiceprints_target_total,
                    "notes_on_source": preview.notes_on_source,
                    "speaker_labels": preview.speaker_labels,
                    "activity_records": preview.activity_records,
                    "other_changes_not_previewed": true,
                },
            }))
            .into_response(),
            Ok(Err(error)) if merge_error_is_busy(&error) => refusal(
                ReasonCode::EntityBusy,
                RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
            ),
            Ok(Err(error)) => entity_merge_candidate_error(
                &key,
                match error {
                    solstone_core_entity::EntityMergeError::Rejected(reason) => {
                        reason.render(locale)
                    }
                    _ => error.to_string(),
                },
            ),
            Err(_) => refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.merge.preview.failed",
                ),
            ),
        };
    }

    if status == "accepted" {
        let merge_id = candidate
            .get("merge_id")
            .and_then(serde_json::Value::as_str)
            .filter(|merge_id| !merge_id.is_empty());
        return Json(json!({
            "status": "already_accepted",
            "kind": "entity_merge",
            "key": key,
            "candidate": candidate,
            "merge_id": merge_id,
        }))
        .into_response();
    }
    if status != "open" {
        return entity_merge_candidate_error(
            &key,
            strings(
                locale,
                "journal.window.entities.response.candidate.status.accept",
                [("status", status)],
            ),
        );
    }

    // One blocking task owns both steps. Dropping the HTTP future after a
    // client timeout cannot cancel candidate bookkeeping after source commit.
    enum AcceptError {
        Merge(solstone_core_entity::EntityMergeError),
        Candidate(solstone_core_entity::EntityReviewCandidateError),
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let existing =
            solstone_core_entity::standing_merge_for_suggestion(&root, &source_slug, &target_slug)
                .map_err(AcceptError::Candidate)?;
        let report = if existing.is_none() {
            suggested_merge_still_stands(&root, &source_slug, &target_slug)
                .map_err(AcceptError::Merge)?;
            let fallback_encoder = unresolved_voiceprint_encoder();
            Some(
                solstone_core_entity::commit_entity_merge(
                    &root,
                    &source_slug,
                    &target_slug,
                    SUGGESTED_MERGE,
                    &fallback_encoder,
                )
                .map_err(AcceptError::Merge)?,
            )
        } else {
            None
        };
        let merge_id = existing.unwrap_or_else(|| {
            report
                .as_ref()
                .expect("new merge has a report")
                .merge_id
                .clone()
        });
        let candidate = solstone_core_entity::accept_merge_candidate(
            &root,
            &facet,
            &source_slug,
            &target_slug,
            &merge_id,
        )
        .map_err(AcceptError::Candidate)?;
        Ok::<_, AcceptError>((report, candidate, merge_id))
    })
    .await
    {
        Ok(Ok((report, Some(candidate), merge_id))) => Json(json!({
            "status": "accepted",
            "kind": "entity_merge",
            "key": key,
            "merge": report.as_ref().map(merge_report_value),
            "candidate": candidate,
            "merge_id": merge_id,
        }))
        .into_response(),
        Ok(Ok((_, None, _))) => entity_merge_candidate_error(
            &key,
            text(
                locale,
                "journal.window.entities.response.candidate.not.found",
            ),
        ),
        Ok(Err(AcceptError::Merge(error))) if merge_error_is_busy(&error) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(AcceptError::Merge(error))) => entity_merge_candidate_error(
            &key,
            match error {
                solstone_core_entity::EntityMergeError::Rejected(reason) => reason.render(locale),
                _ => error.to_string(),
            },
        ),
        // Why a merge can't be reconciled (a stopped merge that won't settle,
        // a damaged record, a merge that doesn't stand) is the owner's to read.
        Ok(Err(AcceptError::Candidate(
            solstone_core_entity::EntityReviewCandidateError::NoActiveRecordedMerge,
        ))) => entity_merge_candidate_error(
            &key,
            text(
                locale,
                solstone_core_entity::EntityReviewCandidateError::NO_ACTIVE_RECORD,
            ),
        ),
        Ok(Err(AcceptError::Candidate(
            solstone_core_entity::EntityReviewCandidateError::RecordedMerge(error),
        ))) => entity_merge_candidate_error(&key, error),
        Ok(Err(AcceptError::Candidate(error))) => entity_review_candidate_error_response(
            error,
            "journal.window.entities.response.detail.merge.candidate.accept.failed",
        ),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.merge.commit.failed"),
        ),
    }
}

async fn dismiss_merge_candidate_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = response_locale(locale);
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog("journal.window.entities.response.detail.facet.is.required"),
            );
        }
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(facet) = body.get("facet").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.facet.is.required"),
        );
    };
    let Some(source_slug) = body.get("source_slug").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.source.slug.is.required",
            ),
        );
    };
    let Some(target_slug) = body.get("target_slug").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.target.slug.is.required",
            ),
        );
    };
    let facet = facet.to_owned();
    let source_slug = source_slug.to_owned();
    let target_slug = target_slug.to_owned();
    let key = format!("{facet}|{source_slug}|{target_slug}");
    let candidate = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let facet = facet.clone();
        let source_slug = source_slug.clone();
        let target_slug = target_slug.clone();
        move || {
            solstone_core_entity::load_merge_candidates(&root, Some(&facet), None).map(|rows| {
                rows.into_iter().find(|row| {
                    row.get("source_slug").and_then(serde_json::Value::as_str)
                        == Some(source_slug.as_str())
                        && row.get("target_slug").and_then(serde_json::Value::as_str)
                            == Some(target_slug.as_str())
                })
            })
        }
    })
    .await
    {
        Ok(Ok(Some(candidate))) => candidate,
        Ok(Ok(None)) => {
            return entity_merge_candidate_error(
                &key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.not.found",
                ),
            );
        }
        _ => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.candidate.read.failed",
                ),
            );
        }
    };
    let status = candidate
        .get("status")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("open");
    if status == "dismissed" {
        return Json(json!({
            "status": "already_dismissed",
            "kind": "entity_merge",
            "key": key,
            "candidate": candidate,
        }))
        .into_response();
    }
    if status != "open" {
        return entity_merge_candidate_error(
            &key,
            strings(
                locale,
                "journal.window.entities.response.candidate.status.dismiss",
                [("status", status)],
            ),
        );
    }
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_entity::dismiss_merge_candidate(&root, &facet, &source_slug, &target_slug)
    })
    .await
    {
        Ok(Ok(candidate)) => Json(json!({
            "status": "dismissed",
            "kind": "entity_merge",
            "key": key,
            "candidate": candidate,
        }))
        .into_response(),
        Ok(Err(error)) => entity_review_candidate_error_response(
            error,
            "journal.window.entities.response.detail.merge.candidate.dismiss.failed",
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.merge.candidate.dismiss.failed",
            ),
        ),
    }
}

async fn curation_candidates_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let today = jiff::Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(&root))
            .date();
        solstone_core_facets::load_listed_candidates(&root, today)
    })
    .await
    {
        Ok(Ok(v)) => Json(json!({"total":v.len(),"items":v})).into_response(),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.candidate.read.failed"),
        ),
    }
}

fn facet_candidate_error(key: &str, error: impl Into<String>) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({
            "status":"error",
            "kind":"facet_candidate",
            "key":key,
            "error":error.into(),
        })),
    )
        .into_response()
}

fn facet_candidate_error_is_busy(error: &solstone_core_facets::FacetReviewCandidateError) -> bool {
    matches!(
        error,
        solstone_core_facets::FacetReviewCandidateError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_)
            )
        ) | solstone_core_facets::FacetReviewCandidateError::Lock(
            solstone_core_entity::LockError::Timeout(_)
        )
    )
}

fn facet_write_error_is_busy(error: &solstone_core_facets::FacetWriteError) -> bool {
    matches!(
        error,
        solstone_core_facets::FacetWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_)
            )
        )
    )
}

async fn accept_facet_candidate_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = response_locale(locale);
    if let Some(response) = admitted(&b) {
        return response;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog("journal.window.entities.response.detail.missing.name.key"),
            );
        }
    };
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    let Some(name_key) = body
        .get("name_key")
        .and_then(Value::as_str)
        .filter(|name_key| !name_key.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.missing.name.key"),
        );
    };
    let name_key = name_key.to_owned();
    let candidate = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let name_key = name_key.clone();
        move || {
            solstone_core_facets::load_candidates(&root).map(|candidates| {
                candidates.into_iter().find(|candidate| {
                    candidate.get("name_key").and_then(Value::as_str) == Some(name_key.as_str())
                })
            })
        }
    })
    .await
    {
        Ok(Ok(Some(candidate))) => candidate,
        Ok(Ok(None)) => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.not.found",
                ),
            );
        }
        Ok(Err(error)) if facet_candidate_error_is_busy(&error) => {
            return refusal(
                ReasonCode::EntityBusy,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.suggestions.are.busy.try.again",
                ),
            );
        }
        _ => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.facet.candidate.read.failed",
                ),
            );
        }
    };
    let status = candidate
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("open");
    if status == "accepted" {
        return Json(json!({
            "status":"already_accepted",
            "kind":"facet_candidate",
            "key":name_key,
            "candidate":candidate,
        }))
        .into_response();
    }
    if status != "open" {
        return facet_candidate_error(
            &name_key,
            strings(
                locale,
                "journal.window.entities.response.candidate.status.accept",
                [("status", status)],
            ),
        );
    }
    let raw_name = candidate
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let title = solstone_core_facets::humanize_facet_title(&raw_name);
    let facet_slug = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        move || {
            let made = solstone_core_facets::create_titled_facet(&root, &title, "", "", "", None)?;
            // One of that very title is what an earlier try left, or the owner's own: the
            // suggestion is answered by it.
            if let TitledFacet::Exists(name) = &made
                && solstone_core_facets::read_facet_declaration(&root, name)?
                    .is_some_and(|facet| facet.title == title)
            {
                return Ok(TitledFacet::Created(name.clone()));
            }
            Ok::<_, solstone_core_facets::FacetWriteError>(made)
        }
    })
    .await
    {
        Ok(Ok(TitledFacet::Created(name))) => name,
        Ok(Ok(TitledFacet::Unusable(name))) => {
            return facet_candidate_error(
                &name_key,
                strings(
                    locale,
                    "journal.window.entities.response.candidate.facet.slug.invalid",
                    [("facet", &name)],
                ),
            );
        }
        Ok(Ok(TitledFacet::Exists(name))) => {
            return facet_candidate_error(
                &name_key,
                strings(
                    locale,
                    "journal.window.entities.response.candidate.facet.already.exists",
                    [("facet", &name)],
                ),
            );
        }
        Ok(Err(error)) if facet_write_error_is_busy(&error) => {
            return refusal(
                ReasonCode::EntityBusy,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.suggestions.are.busy.try.again",
                ),
            );
        }
        Ok(Err(
            solstone_core_facets::FacetWriteError::Read(_)
            | solstone_core_facets::FacetWriteError::DeclarationDamaged { .. }
            | solstone_core_facets::FacetWriteError::DeclarationUnreadable { .. },
        )) => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.facet.facet.lookup.failed",
                ),
            );
        }
        Ok(Err(error)) => return facet_candidate_error(&name_key, error.to_string()),
        Err(_) => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.facet.facet.creation.failed",
                ),
            );
        }
    };
    let response_key = name_key.clone();
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::accept_candidate(&root, &name_key)
    })
    .await
    {
        Ok(Ok(Some(candidate))) => Json(json!({
            "status":"accepted",
            "kind":"facet_candidate",
            "key":response_key,
            "facet_slug":facet_slug,
            "candidate":candidate,
        }))
        .into_response(),
        Ok(Ok(None)) => facet_candidate_error(
            &response_key,
            text(
                locale,
                "journal.window.entities.response.candidate.not.found",
            ),
        ),
        Ok(Err(error)) if facet_candidate_error_is_busy(&error) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.suggestions.are.busy.try.again",
            ),
        ),
        _ => facet_candidate_error(
            &response_key,
            text(
                locale,
                "journal.window.entities.response.candidate.facet.candidate.accept.failed",
            ),
        ),
    }
}

async fn dismiss_facet_candidate_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = response_locale(locale);
    if let Some(response) = admitted(&b) {
        return response;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog("journal.window.entities.response.detail.missing.name.key"),
            );
        }
    };
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    let Some(name_key) = body
        .get("name_key")
        .and_then(Value::as_str)
        .filter(|name_key| !name_key.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.missing.name.key"),
        );
    };
    let name_key = name_key.to_owned();
    let candidate = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let name_key = name_key.clone();
        move || {
            solstone_core_facets::load_candidates(&root).map(|candidates| {
                candidates.into_iter().find(|candidate| {
                    candidate.get("name_key").and_then(Value::as_str) == Some(name_key.as_str())
                })
            })
        }
    })
    .await
    {
        Ok(Ok(Some(candidate))) => candidate,
        Ok(Ok(None)) => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.not.found",
                ),
            );
        }
        Ok(Err(error)) if facet_candidate_error_is_busy(&error) => {
            return refusal(
                ReasonCode::EntityBusy,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.suggestions.are.busy.try.again",
                ),
            );
        }
        _ => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.facet.candidate.read.failed",
                ),
            );
        }
    };
    let status = candidate
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("open");
    if status == "dismissed" {
        return Json(json!({
            "status":"already_dismissed",
            "kind":"facet_candidate",
            "key":name_key,
            "candidate":candidate,
        }))
        .into_response();
    }
    if status != "open" {
        return facet_candidate_error(
            &name_key,
            strings(
                locale,
                "journal.window.entities.response.candidate.status.dismiss",
                [("status", status)],
            ),
        );
    }
    let response_key = name_key.clone();
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::dismiss_candidate(&root, &name_key)
    })
    .await
    {
        Ok(Ok(Some(candidate))) => Json(json!({
            "status":"dismissed",
            "kind":"facet_candidate",
            "key":response_key,
            "candidate":candidate,
        }))
        .into_response(),
        Ok(Ok(None)) => facet_candidate_error(
            &response_key,
            text(
                locale,
                "journal.window.entities.response.candidate.not.found",
            ),
        ),
        Ok(Err(error)) if facet_candidate_error_is_busy(&error) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.suggestions.are.busy.try.again",
            ),
        ),
        _ => facet_candidate_error(
            &response_key,
            text(
                locale,
                "journal.window.entities.response.candidate.facet.candidate.dismiss.failed",
            ),
        ),
    }
}

async fn restore_facet_candidate_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    locale: Option<Extension<ResponseLocale>>,
    request: Request,
) -> Response {
    let locale = response_locale(locale);
    if let Some(response) = admitted(&b) {
        return response;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog("journal.window.entities.response.detail.missing.name.key"),
            );
        }
    };
    let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    let Some(name_key) = body
        .get("name_key")
        .and_then(Value::as_str)
        .filter(|name_key| !name_key.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.missing.name.key"),
        );
    };
    let name_key = name_key.to_owned();
    let candidate = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let name_key = name_key.clone();
        move || {
            solstone_core_facets::load_candidates(&root).map(|candidates| {
                candidates.into_iter().find(|candidate| {
                    candidate.get("name_key").and_then(Value::as_str) == Some(name_key.as_str())
                })
            })
        }
    })
    .await
    {
        Ok(Ok(Some(candidate))) => candidate,
        Ok(Ok(None)) => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.not.found",
                ),
            );
        }
        Ok(Err(error)) if facet_candidate_error_is_busy(&error) => {
            return refusal(
                ReasonCode::EntityBusy,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.suggestions.are.busy.try.again",
                ),
            );
        }
        _ => {
            return facet_candidate_error(
                &name_key,
                text(
                    locale,
                    "journal.window.entities.response.candidate.facet.candidate.read.failed",
                ),
            );
        }
    };
    let status = candidate
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("open");
    if status == "open" {
        return Json(json!({
            "status":"already_open",
            "kind":"facet_candidate",
            "key":name_key,
            "candidate":candidate,
        }))
        .into_response();
    }
    if status != "dismissed" {
        return facet_candidate_error(
            &name_key,
            text(
                locale,
                "journal.window.entities.response.candidate.facet.candidate.restore.accepted",
            ),
        );
    }
    let response_key = name_key.clone();
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::reopen_candidate(&root, &name_key)
    })
    .await
    {
        Ok(Ok(Some(candidate))) => Json(json!({
            "status":"open",
            "kind":"facet_candidate",
            "key":response_key,
            "candidate":candidate,
        }))
        .into_response(),
        Ok(Ok(None)) => facet_candidate_error(
            &response_key,
            text(
                locale,
                "journal.window.entities.response.candidate.not.found",
            ),
        ),
        Ok(Err(error)) if facet_candidate_error_is_busy(&error) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.suggestions.are.busy.try.again",
            ),
        ),
        _ => facet_candidate_error(
            &response_key,
            text(
                locale,
                "journal.window.entities.response.candidate.facet.candidate.restore.failed",
            ),
        ),
    }
}

/// Each group in fold_journal_moments has at most one copy per facet.
/// Its count for a given text is the largest multiplicity in any one facet.
/// Visit facets in order, including every link in a facet before the next.
#[derive(Default)]
struct NoteCopies {
    facet_index: usize,
    in_facet: u64,
    most: u64,
}

#[derive(Default)]
struct JournalNotes {
    copies: HashMap<String, NoteCopies>,
    count: u64,
    unreadable: bool,
}

#[cfg(test)]
thread_local! {
    static RECORDED_LINK_READS: RefCell<Option<Vec<(String, String)>>> = const { RefCell::new(None) };
}

#[cfg(test)]
pub(crate) struct LinkReadRecorderGuard;

#[cfg(test)]
impl LinkReadRecorderGuard {
    pub(crate) fn start() -> Self {
        RECORDED_LINK_READS.with(|cell| *cell.borrow_mut() = Some(Vec::new()));
        Self
    }

    pub(crate) fn take(&self) -> Vec<(String, String)> {
        RECORDED_LINK_READS.with(|cell| {
            cell.borrow_mut()
                .as_mut()
                .map(std::mem::take)
                .unwrap_or_default()
        })
    }
}

#[cfg(test)]
impl Drop for LinkReadRecorderGuard {
    fn drop(&mut self) {
        RECORDED_LINK_READS.with(|cell| *cell.borrow_mut() = None);
    }
}

impl JournalNotes {
    fn add(&mut self, facet_index: usize, content: &str) {
        let text = solstone_core_facets::normalize_observation_content(content);
        if text.is_empty() {
            self.count += 1;
            return;
        }
        let copies = self.copies.entry(text).or_default();
        if copies.facet_index != facet_index {
            copies.facet_index = facet_index;
            copies.in_facet = 0;
        }
        copies.in_facet += 1;
        if copies.in_facet > copies.most {
            copies.most = copies.in_facet;
            self.count += 1;
        }
    }

    fn read_link(
        &mut self,
        root: &Path,
        zone: &solstone_core_journal_config::TimeZone,
        facet: &str,
        relationship: &str,
        active: Option<usize>,
    ) -> Option<solstone_core_facets::ObservationSummary> {
        #[cfg(test)]
        RECORDED_LINK_READS.with(|cell| {
            if let Some(reads) = cell.borrow_mut().as_mut() {
                reads.push((facet.to_owned(), relationship.to_owned()));
            }
        });
        let parsed = solstone_core_facets::read_parsed_observations(root, facet, relationship).ok();
        if let Some(index) = active {
            if let Some(rows) = &parsed {
                for row in rows.live_rows() {
                    self.add(index, &row.content);
                }
            } else {
                self.unreadable = true;
            }
        }
        parsed.map(|rows| rows.summary(zone))
    }
}

struct JournalProjectionContext<'a> {
    root: &'a Path,
    zone: solstone_core_journal_config::TimeZone,
    today: String,
    faces_enabled: bool,
}

impl<'a> JournalProjectionContext<'a> {
    fn at(root: &'a Path, now: Timestamp) -> Self {
        let zone = solstone_core_journal_config::owner_zone(root);
        let today = solstone_core_time::day_key(now.to_zoned_datetime(zone.clone()).date());
        Self {
            root,
            zone,
            today,
            faces_enabled: crate::photos::enabled_for_lists(root),
        }
    }
}

type DetailActiveLinks = BTreeMap<String, Vec<(String, usize, Option<i64>)>>;

struct ProjectedEntity {
    blocked: bool,
    facets: Vec<Value>,
    notes: JournalNotes,
    facet_activity_ts: Option<i64>,
    active_links: Option<DetailActiveLinks>,
}

impl ProjectedEntity {
    fn new(blocked: bool, track_active_links: bool) -> Self {
        Self {
            blocked,
            facets: Vec::new(),
            notes: JournalNotes::default(),
            facet_activity_ts: None,
            active_links: track_active_links.then(BTreeMap::new),
        }
    }

    fn finish(
        mut self,
        ctx: &JournalProjectionContext<'_>,
        entity_dir: &str,
        winning_entity_id: Option<&str>,
        identity: &Value,
    ) -> (Value, JournalNotes, Option<DetailActiveLinks>) {
        self.facets
            .sort_by_key(|facet| std::cmp::Reverse(facet["last_active_ts"].as_i64().unwrap_or(0)));
        let activity_ts =
            entity_activity_ts(self.facet_activity_ts, identity, &ctx.today, &ctx.zone);
        let mut record = json!({
            "id": entity_dir,
            "entity_id": winning_entity_id.map(|id| Value::String(id.to_owned())).unwrap_or(Value::Null),
            "name": identity.get("name").cloned().unwrap_or_else(|| json!("")),
            "type": identity.get("type").cloned().unwrap_or_else(|| json!("")),
            "aka": identity.get("aka").cloned().unwrap_or_else(|| json!([])),
            "is_principal": identity.get("is_principal").cloned().unwrap_or_else(|| json!(false)),
            "blocked": Value::Bool(self.blocked),
            "has_photo": crate::photos::has_photo_in_dir(ctx.root, entity_dir, ctx.faces_enabled),
            "facets": self.facets,
            "total_observation_count": (!self.notes.unreadable).then_some(self.notes.count),
        });
        insert_activity(
            record.as_object_mut().expect("entity record is an object"),
            activity_ts,
            &ctx.zone,
        );
        insert_label(&mut record, identity);
        (record, self.notes, self.active_links)
    }
}

/// Project every declared facet's links onto the caller's entity projections,
/// visiting facets in monotonic index order so `JournalNotes::add` counts
/// every link in one facet before moving to the next.
fn project_journal_entity_facets(
    ctx: &JournalProjectionContext<'_>,
    projections: &mut [ProjectedEntity],
    index_for: impl Fn(&str) -> Option<usize>,
    mut load_links: impl FnMut(
        &str,
    ) -> Result<
        Vec<solstone_core_facets::ScopedFacetEntity>,
        solstone_core_facets::FacetEntityWriteError,
    >,
) -> Result<(), solstone_core_facets::FacetEntityWriteError> {
    let mut namesakes = solstone_core_facets::Namesakes::of(ctx.root);
    for (index, facet_dir) in solstone_core_facets::list_facet_directories(ctx.root)?
        .into_iter()
        .enumerate()
    {
        let declaration = match solstone_core_facets::read_facet_declaration(ctx.root, &facet_dir) {
            Ok(Some(declaration)) => declaration,
            Ok(None) | Err(_) => continue,
        };
        // A muted facet stays on the record, marked, but its notes don't
        // count: the entity's moments and the facet menu leave it out too.
        let muted = declaration.muted == Some(true);
        let declaration = declaration.value();
        let title = declaration
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or(&facet_dir);
        let color = declaration
            .get("color")
            .and_then(Value::as_str)
            .unwrap_or("");
        let emoji = declaration
            .get("emoji")
            .and_then(Value::as_str)
            .unwrap_or("");
        let icon = declaration
            .get("icon")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty());
        let icon_svg = solstone_core_convey_http::icons::svg(icon);
        let mut scoped_entities = load_links(&facet_dir)?;
        scoped_entities.retain(|scoped| index_for(&scoped.entity_dir).is_some());
        if scoped_entities.is_empty() {
            continue;
        }
        let summaries: Vec<_> = scoped_entities
            .iter()
            .map(|scoped| {
                let target = &mut projections[index_for(&scoped.entity_dir)
                    .expect("retained scoped entity has a projection")];
                target.notes.read_link(
                    ctx.root,
                    &ctx.zone,
                    &facet_dir,
                    &scoped.relationship_dir,
                    (!muted && !scoped.detached && !target.blocked).then_some(index),
                )
            })
            .collect();
        let link_refs: Vec<_> = scoped_entities
            .iter()
            .zip(&summaries)
            .map(|(scoped, summary)| detected_link_ref(scoped, summary.as_ref(), &ctx.today))
            .collect();
        let detected_days: HashMap<_, _> = solstone_core_facets::load_detected_link_days_by_set(
            ctx.root,
            &facet_dir,
            &[&link_refs],
            &ctx.today,
            &mut namesakes,
        )?
        .into_iter()
        .flatten()
        .collect();
        for (scoped, summary) in scoped_entities.into_iter().zip(summaries) {
            let Some(record_index) = index_for(&scoped.entity_dir) else {
                continue;
            };
            let target = &mut projections[record_index];
            let observation_count = json!(summary.as_ref().map(|summary| summary.count));
            let relationship = &scoped.relationship;
            let detected_day = detected_days
                .get(&scoped.relationship_dir)
                .map(String::as_str);
            let activity_ts = scoped_activity_ts(
                relationship,
                summary.as_ref(),
                detected_day,
                &ctx.today,
                &ctx.zone,
            );
            let mut facet = json!({
                "name": facet_dir,
                "title": title,
                "color": color,
                "emoji": emoji,
                "icon": icon.unwrap_or(""),
                "icon_svg": icon_svg,
                "description": relationship.get("description").cloned().unwrap_or_else(|| json!("")),
                "last_seen": relationship.get("last_seen").cloned().unwrap_or(Value::Null),
                "attached_at": relationship.get("attached_at").cloned().unwrap_or(Value::Null),
                "updated_at": relationship.get("updated_at").cloned().unwrap_or(Value::Null),
                "observation_count": observation_count,
                "has_voiceprint": has_voiceprint_in_entity_dir(ctx.root, &scoped.entity_dir),
            });
            insert_activity(
                facet.as_object_mut().expect("facet record is an object"),
                activity_ts,
                &ctx.zone,
            );
            if muted {
                facet
                    .as_object_mut()
                    .expect("facet record is an object")
                    .insert("muted".to_owned(), Value::Bool(true));
            }
            if scoped.detached {
                facet
                    .as_object_mut()
                    .expect("facet record is an object")
                    .insert("detached".to_owned(), Value::Bool(true));
            } else {
                if !muted && let Some(active_links) = target.active_links.as_mut() {
                    let (count, latest_obs) = summary
                        .as_ref()
                        .map(|summary| (summary.count as usize, summary.latest_observed_at))
                        .unwrap_or((0, None));
                    active_links.entry(facet_dir.clone()).or_default().push((
                        scoped.relationship_dir.clone(),
                        count,
                        latest_obs,
                    ));
                }
                target.facet_activity_ts = target.facet_activity_ts.max(activity_ts);
            }
            target.facets.push(facet);
        }
    }
    Ok(())
}

/// How many entities one read of last-mentioned days answers for.
const LAST_MENTIONED_MAX: usize = 12;

/// The day each of `ids` was last mentioned, by the rule its own page's read
/// follows ([`read_single_journal_entity_payload_at`]), or `None` where that
/// page has no day to show. The facets are gone through once for all of them.
/// Only the identity map says which folder an id shared by two resolves to, and
/// only that one has the id's links, so it is read once too.
pub(crate) fn last_mentioned_days_at(
    root: &Path,
    ids: BTreeSet<String>,
    now: Timestamp,
) -> Result<BTreeMap<String, Option<String>>, String> {
    let zone = solstone_core_journal_config::owner_zone(root);
    let today = solstone_core_time::day_key(now.to_zoned_datetime(zone.clone()).date());
    let resolved = solstone_core_entity::read_identity_map(root)
        .map_err(|error| error.to_string())?
        .resolved;
    let mut identities = BTreeMap::new();
    let mut linked = solstone_core_entity::ResolvedEntityIdentities::new();
    for id in &ids {
        if !is_safe_entity_id_component(id) {
            continue;
        }
        let Some(identity) = solstone_core_entity::read_entity_identity(root, id)
            .ok()
            .flatten()
        else {
            continue;
        };
        if resolved.get(identity.entity_id()) == Some(id) {
            linked.insert(
                identity.entity_id().to_owned(),
                (id.clone(), identity.value().clone()),
            );
        }
        identities.insert(id.as_str(), identity);
    }

    let mut facet_activity_ts: HashMap<String, Option<i64>> = HashMap::new();
    if !linked.is_empty() {
        let mut namesakes = solstone_core_facets::Namesakes::of(root);
        for facet_dir in
            solstone_core_facets::list_facet_directories(root).map_err(|error| error.to_string())?
        {
            if !matches!(
                solstone_core_facets::read_facet_declaration(root, &facet_dir),
                Ok(Some(_))
            ) {
                continue;
            }
            // A link the facet let go of doesn't date its entity.
            let links = solstone_core_facets::list_scoped_facet_entities_tolerant_with_identities(
                root, &facet_dir, false, true, &linked,
            )
            .map_err(|error| error.to_string())?;
            let summaries: Vec<_> = links
                .iter()
                .map(|scoped| {
                    solstone_core_facets::read_parsed_observations(
                        root,
                        &facet_dir,
                        &scoped.relationship_dir,
                    )
                    .ok()
                    .map(|rows| rows.summary(&zone))
                })
                .collect();
            // A detected name can be one entity's or another's. Each page asks
            // for its own entity alone, so each is asked for alone here.
            let mut sets: BTreeMap<&str, Vec<_>> = BTreeMap::new();
            for (scoped, summary) in links.iter().zip(&summaries) {
                sets.entry(&scoped.entity_dir)
                    .or_default()
                    .push(detected_link_ref(scoped, summary.as_ref(), &today));
            }
            let sets: Vec<_> = sets.values().map(Vec::as_slice).collect();
            let detected: HashMap<_, _> = solstone_core_facets::load_detected_link_days_by_set(
                root,
                &facet_dir,
                &sets,
                &today,
                &mut namesakes,
            )
            .map_err(|error| error.to_string())?
            .into_iter()
            .flatten()
            .collect();
            for (scoped, summary) in links.iter().zip(&summaries) {
                let activity_ts = scoped_activity_ts(
                    &scoped.relationship,
                    summary.as_ref(),
                    detected.get(&scoped.relationship_dir).map(String::as_str),
                    &today,
                    &zone,
                );
                let latest = facet_activity_ts
                    .entry(scoped.entity_dir.clone())
                    .or_default();
                *latest = (*latest).max(activity_ts);
            }
        }
    }

    let days: BTreeMap<String, Option<String>> = ids
        .iter()
        .map(|id| {
            let day = identities.get(id.as_str()).and_then(|identity| {
                let in_facets = facet_activity_ts.get(id).copied().flatten();
                let activity_ts = entity_activity_ts(in_facets, identity.value(), &today, &zone)?;
                solstone_core_entity::last_active_day_for_ts(activity_ts, &zone)
            });
            (id.clone(), day)
        })
        .collect();
    Ok(days)
}

/// The last-mentioned day of each `entity` named in the query, for a page that
/// lists a few entities and has no other need of their pages' reads.
async fn journal_last_mentioned_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RawQuery(raw): RawQuery,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let ids: BTreeSet<String> = raw
        .as_deref()
        .unwrap_or_default()
        .split('&')
        .filter_map(|pair| pair.strip_prefix("entity="))
        .map(percent_decode_query_component)
        .collect();
    if ids.is_empty() || ids.len() > LAST_MENTIONED_MAX {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.ids.count.invalid",
                vec![("id_count", ids.len().to_string())],
            ),
        );
    }
    match solstone_core_serving::seam::run_blocking(move || {
        last_mentioned_days_at(&root, ids, Timestamp::now())
    })
    .await
    {
        Ok(Ok(days)) => Json(json!({"days": days})).into_response(),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.read.failed"),
        ),
    }
}

pub(crate) fn assemble_journal_entity_records(
    root: &Path,
) -> Result<Vec<Value>, solstone_core_facets::FacetEntityWriteError> {
    assemble_journal_entity_records_at(root, Timestamp::now())
}

pub(crate) fn assemble_journal_entity_records_at(
    root: &Path,
    now: Timestamp,
) -> Result<Vec<Value>, solstone_core_facets::FacetEntityWriteError> {
    let ctx = JournalProjectionContext::at(root, now);
    let groups = solstone_core_entity::read_identity_group_map(root)?;
    let winner_by_folder: HashMap<String, String> = groups
        .groups
        .iter()
        .filter_map(|(id, dirs)| dirs.first().map(|dir| (dir.clone(), id.clone())))
        .collect();
    let mut resolved_identities: solstone_core_entity::ResolvedEntityIdentities =
        HashMap::with_capacity(winner_by_folder.len());
    let mut entities = Vec::new();
    let mut projections = Vec::new();
    for entity_dir in groups.groups.into_values().flatten() {
        let identity = match solstone_core_entity::read_entity_identity(root, &entity_dir) {
            Ok(Some(identity)) => identity,
            Ok(None) | Err(_) => continue,
        };
        let winning_entity_id = winner_by_folder.get(&entity_dir).cloned().inspect(|id| {
            resolved_identities.insert(id.clone(), (entity_dir.clone(), identity.value().clone()));
        });
        projections.push(ProjectedEntity::new(
            solstone_core_entity::entity_is_hidden(identity.value()),
            false,
        ));
        entities.push((entity_dir, winning_entity_id, identity));
    }

    let record_indexes: HashMap<_, _> = entities
        .iter()
        .enumerate()
        .map(|(index, (entity_dir, _, _))| (entity_dir.as_str(), index))
        .collect();
    project_journal_entity_facets(
        &ctx,
        &mut projections,
        |entity_dir| record_indexes.get(entity_dir).copied(),
        |facet_dir| {
            solstone_core_facets::list_scoped_facet_entities_tolerant_with_identities(
                root,
                facet_dir,
                true,
                true,
                &resolved_identities,
            )
        },
    )?;

    Ok(entities
        .into_iter()
        .zip(projections)
        .map(|((entity_dir, winning_entity_id, identity), projection)| {
            projection
                .finish(
                    &ctx,
                    &entity_dir,
                    winning_entity_id.as_deref(),
                    identity.value(),
                )
                .0
        })
        .collect())
}

/// Put the label a page shows on `record`: its text, or nothing when the
/// entity has none. Who wrote it stays on the entity.
fn insert_label(record: &mut Value, identity: &Value) {
    let label = solstone_core_entity::entity_label(identity);
    if let Some(object) = record.as_object_mut() {
        match label {
            Some(label) => object.insert("label".to_owned(), Value::String(label.text)),
            None => object.remove("label"),
        };
    }
}

/// An identity as a page reads it, with its label as the text alone.
fn with_label_text(mut identity: Value) -> Value {
    let read = identity.clone();
    insert_label(&mut identity, &read);
    identity
}

/// The label in an edit, when the owner changed it. The page sends the field
/// only then, so the journal's own label never becomes theirs by a save made
/// for another reason.
fn edited_label(body: &Value) -> Option<String> {
    body.get("label").and_then(Value::as_str).map(str::to_owned)
}

fn label_too_long() -> Response {
    refusal(
        ReasonCode::InvalidRequestValue,
        RefusalDetail::Formatted(
            "journal.window.entities.response.label.too.long",
            vec![("maximum", solstone_core_entity::LABEL_MAX_CHARS.to_string())],
        ),
    )
}

/// Card-sized projection of the journal entity graph, paged for the list view.
///
/// The full `/app/entities/api/journal` read stays available for callers that
/// need every facet description; the list surface only needs what a card
/// draws, so this route carries names, bucketed types, badge counts and dot
/// colors and nothing else.
const JOURNAL_SUMMARY_DEFAULT_LIMIT: usize = 60;
const JOURNAL_SUMMARY_MAX_LIMIT: usize = 100;
/// Canonical filter buckets, in display order. Every stored type outside this
/// set collapses into [`JOURNAL_OTHER_BUCKET`] rather than becoming its own
/// filter option.
const JOURNAL_TYPE_BUCKETS: [&str; 5] = ["person", "company", "project", "tool", "place"];
const JOURNAL_OTHER_BUCKET: &str = "other";
/// How many entities share a label before it is offered as a filter.
const JOURNAL_LABEL_FILTER_MINIMUM: usize = 3;

/// The folder an entity of this stored type is listed in, by the type it means.
pub(crate) fn journal_type_bucket(stored: &str) -> &'static str {
    let normalized =
        solstone_core_entity_matching::canonical_entity_type(Some(stored)).to_lowercase();
    JOURNAL_TYPE_BUCKETS
        .into_iter()
        .find(|bucket| *bucket == normalized)
        .unwrap_or(JOURNAL_OTHER_BUCKET)
}

pub(crate) fn journal_bucket_rank(bucket: &str) -> usize {
    JOURNAL_TYPE_BUCKETS
        .iter()
        .position(|candidate| *candidate == bucket)
        .unwrap_or(JOURNAL_TYPE_BUCKETS.len())
}

#[derive(Deserialize)]
struct JournalSummaryQuery {
    offset: Option<String>,
    limit: Option<String>,
    #[serde(rename = "type")]
    entity_type: Option<String>,
    label: Option<String>,
    q: Option<String>,
    sort: Option<String>,
    hidden: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum JournalHiddenFilter {
    Include,
    Exclude,
    Only,
}

struct JournalSummaryParams {
    offset: usize,
    limit: usize,
    bucket: Option<String>,
    label: Option<String>,
    needle: Option<String>,
    by_name: bool,
    hidden: JournalHiddenFilter,
}

fn parse_journal_summary_query(
    query: &JournalSummaryQuery,
) -> Result<JournalSummaryParams, Box<Response>> {
    let offset = index_plate_integer(query.offset.as_deref(), "offset", 0)?;
    let limit = index_plate_integer(
        query.limit.as_deref(),
        "limit",
        JOURNAL_SUMMARY_DEFAULT_LIMIT as i64,
    )?;
    if offset < 0 {
        return Err(Box::new(refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.offset.must.not.be.negative",
            ),
        )));
    }
    if limit < 0 || limit > JOURNAL_SUMMARY_MAX_LIMIT as i64 {
        return Err(Box::new(refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.summary.limit.bounded",
                vec![("maximum", JOURNAL_SUMMARY_MAX_LIMIT.to_string())],
            ),
        )));
    }
    let bucket =
        normalize_entity_search_value(query.entity_type.clone()).map(|value| value.to_lowercase());
    if let Some(bucket) = bucket.as_deref()
        && bucket != JOURNAL_OTHER_BUCKET
        && !JOURNAL_TYPE_BUCKETS.contains(&bucket)
    {
        return Err(Box::new(refusal(
            ReasonCode::InvalidEntityType,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other",
            ),
        )));
    }
    let by_name = match query.sort.as_deref().map(str::trim) {
        None | Some("") | Some("activity") => false,
        Some("name") => true,
        Some(_) => {
            return Err(Box::new(refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.sort.must.be.activity.or.name",
                ),
            )));
        }
    };
    let hidden = match query.hidden.as_deref().map(str::trim) {
        None | Some("") | Some("include") => JournalHiddenFilter::Include,
        Some("exclude") => JournalHiddenFilter::Exclude,
        Some("only") => JournalHiddenFilter::Only,
        Some(_) => {
            return Err(Box::new(refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only",
                ),
            )));
        }
    };
    Ok(JournalSummaryParams {
        offset: usize::try_from(offset).unwrap_or_default(),
        limit: usize::try_from(limit).unwrap_or_default(),
        bucket,
        label: normalize_entity_search_value(query.label.clone())
            .map(|value| name_filter_key(&value)),
        needle: normalize_entity_search_value(query.q.clone()).map(|value| name_filter_key(&value)),
        by_name,
        hidden,
    })
}

struct JournalSummaryRow {
    rank: usize,
    last_active_ts: i64,
    name_key: String,
    bucket: &'static str,
    label_key: Option<String>,
    blocked: bool,
    item: Value,
}

fn summarize_journal_entities(
    root: &Path,
    params: &JournalSummaryParams,
) -> Result<Value, solstone_core_facets::FacetEntityWriteError> {
    let records = assemble_journal_entity_records(root)?;
    let entity_total = records.len();
    let mut type_counts: HashMap<&'static str, usize> = HashMap::new();
    let mut facet_counts: HashMap<String, usize> = HashMap::new();
    // Spellings that differ only in case are one label.
    let mut label_counts: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut folder_all = 0usize;
    let mut folder_people = 0usize;
    let mut folder_companies = 0usize;
    let mut folder_projects = 0usize;
    let mut folder_tools = 0usize;
    let mut folder_places = 0usize;
    let mut folder_other = 0usize;
    let mut folder_hidden = 0usize;
    let mut rows: Vec<JournalSummaryRow> = Vec::with_capacity(entity_total);
    for record in &records {
        let stored_type = record.get("type").and_then(Value::as_str).unwrap_or("");
        let bucket = journal_type_bucket(stored_type);
        *type_counts.entry(bucket).or_default() += 1;
        let blocked = record
            .get("blocked")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let entity_id = record.get("entity_id").cloned().unwrap_or(Value::Null);
        let label = record.get("label").and_then(Value::as_str);
        let label_key = label.map(name_filter_key);
        if let (Some(label), Some(key), false) = (label, &label_key, blocked) {
            *label_counts
                .entry(key.clone())
                .or_default()
                .entry(label.to_owned())
                .or_default() += 1;
        }

        if blocked {
            folder_hidden += 1;
        } else {
            folder_all += 1;
            match bucket {
                "person" => folder_people += 1,
                "company" => folder_companies += 1,
                "project" => folder_projects += 1,
                "tool" => folder_tools += 1,
                "place" => folder_places += 1,
                _ => folder_other += 1,
            }
        }

        let empty = Vec::new();
        let facets = record
            .get("facets")
            .and_then(Value::as_array)
            .unwrap_or(&empty);
        let mut dots = Vec::with_capacity(facets.len());
        let mut memberships = BTreeSet::new();
        for facet in facets {
            let detached = facet
                .get("detached")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let name = facet.get("name").and_then(Value::as_str).unwrap_or("");
            if !detached && !blocked && !name.is_empty() {
                memberships.insert(name.to_owned());
            }
            let mut dot = json!({
                "name": name,
                "title": facet.get("title").cloned().unwrap_or_else(|| json!("")),
                "color": facet.get("color").cloned().unwrap_or_else(|| json!("")),
            });
            // The page draws no dot for either.
            for key in ["detached", "muted"] {
                if facet.get(key) == Some(&Value::Bool(true)) {
                    dot[key] = Value::Bool(true);
                }
            }
            dots.push(dot);
        }
        for name in memberships {
            *facet_counts.entry(name).or_default() += 1;
        }
        let name = record.get("name").and_then(Value::as_str).unwrap_or("");
        let last_active_ts = record
            .get("last_active_ts")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        rows.push(JournalSummaryRow {
            rank: journal_bucket_rank(bucket),
            last_active_ts,
            name_key: name.to_lowercase(),
            bucket,
            label_key,
            blocked,
            item: json!({
                "id": record.get("id").cloned().unwrap_or_else(|| json!("")),
                "entity_id": entity_id,
                "name": name,
                "type": stored_type,
                "type_bucket": bucket,
                "has_photo": record.get("has_photo").cloned().unwrap_or(Value::Bool(false)),
                "is_principal": record.get("is_principal").cloned().unwrap_or_else(|| json!(false)),
                "blocked": blocked,
                "total_observation_count": record.get("total_observation_count").cloned().unwrap_or_else(|| json!(0)),
                "last_active_ts": record.get("last_active_ts").cloned().unwrap_or(Value::Null),
                "last_active_day": record.get("last_active_day").cloned().unwrap_or(Value::Null),
                "facets": dots,
            }),
        });
        if let (Some(label), Some(row)) = (label, rows.last_mut()) {
            row.item["label"] = json!(label);
        }
    }
    rows.retain_mut(|row| {
        let matches_hidden = match params.hidden {
            JournalHiddenFilter::Include => true,
            JournalHiddenFilter::Exclude => !row.blocked,
            JournalHiddenFilter::Only => row.blocked,
        };
        matches_hidden
            && params
                .bucket
                .as_deref()
                .is_none_or(|bucket| bucket == row.bucket)
            && params
                .label
                .as_deref()
                .is_none_or(|label| row.label_key.as_deref() == Some(label))
            && params.needle.as_deref().is_none_or(|needle| {
                let by_name =
                    name_filter_key(row.item["name"].as_str().unwrap_or("")).contains(needle);
                let by_label = row
                    .label_key
                    .as_deref()
                    .is_some_and(|label| label.contains(needle));
                // The row says why it is here only when its name doesn't.
                if by_label && !by_name {
                    row.item["label_matched"] = Value::Bool(true);
                }
                by_name || by_label
            })
    });
    // A filter being looked at stays offered, even with too few to start one.
    if let Some(label) = &params.label {
        label_counts.entry(label.clone()).or_default();
    }
    let mut labels: Vec<(String, String, usize)> = label_counts
        .into_iter()
        .filter_map(|(key, spellings)| {
            let count = spellings.values().sum();
            let current = params.label.as_ref() == Some(&key);
            // The most used spelling, and the first of equals.
            let label = spellings
                .into_iter()
                .rev()
                .max_by_key(|(_, count)| *count)
                .map_or_else(|| key.clone(), |(label, _)| label);
            (current || count >= JOURNAL_LABEL_FILTER_MINIMUM).then_some((key, label, count))
        })
        .collect();
    labels.sort_by(|left, right| right.2.cmp(&left.2).then_with(|| left.1.cmp(&right.1)));
    // Each page reads a fresh identity map. Break ties with the unique
    // folder so equal names and dates cannot move across page boundaries.
    rows.sort_by(|left, right| {
        let order = if params.by_name {
            left.name_key
                .cmp(&right.name_key)
                .then_with(|| right.last_active_ts.cmp(&left.last_active_ts))
        } else {
            left.rank
                .cmp(&right.rank)
                .then_with(|| right.last_active_ts.cmp(&left.last_active_ts))
                .then_with(|| left.name_key.cmp(&right.name_key))
        };
        order.then_with(|| left.item["id"].as_str().cmp(&right.item["id"].as_str()))
    });
    let total = rows.len();
    let items: Vec<Value> = rows
        .into_iter()
        .skip(params.offset)
        .take(params.limit)
        .map(|row| row.item)
        .collect();
    let type_totals: Vec<Value> = JOURNAL_TYPE_BUCKETS
        .into_iter()
        .chain(std::iter::once(JOURNAL_OTHER_BUCKET))
        .filter_map(|bucket| {
            type_counts
                .get(bucket)
                .map(|count| json!({"bucket": bucket, "count": count}))
        })
        .collect();
    let folder_counts = json!({
        "all": folder_all,
        "people": folder_people,
        "companies": folder_companies,
        "projects": folder_projects,
        "tools": folder_tools,
        "places": folder_places,
        "other": folder_other,
        "hidden": folder_hidden,
    });
    Ok(json!({
        "items": items,
        "total": total,
        "offset": params.offset,
        "limit": params.limit,
        "entity_total": entity_total,
        "type_counts": type_totals,
        "facet_counts": facet_counts,
        "folder_counts": folder_counts,
        "label_counts": labels
            .into_iter()
            .map(|(key, label, count)| json!({"key": key, "label": label, "count": count}))
            .collect::<Vec<_>>(),
    }))
}

async fn journal_summary_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    Query(query): Query<JournalSummaryQuery>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let params = match parse_journal_summary_query(&query) {
        Ok(params) => params,
        Err(response) => return *response,
    };
    match solstone_core_serving::seam::run_blocking(move || {
        summarize_journal_entities(&root, &params)
    })
    .await
    {
        Ok(Ok(summary)) => Json(summary).into_response(),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.journal.read.failed"),
        ),
    }
}

#[derive(Deserialize)]
struct JournalTidyUpQuery {
    offset: Option<String>,
    limit: Option<String>,
}

async fn journal_tidy_up_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    Query(query): Query<JournalTidyUpQuery>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let offset = match index_plate_integer(query.offset.as_deref(), "offset", 0) {
        Ok(v) => v,
        Err(resp) => return *resp,
    };
    let limit = match index_plate_integer(
        query.limit.as_deref(),
        "limit",
        JOURNAL_SUMMARY_DEFAULT_LIMIT as i64,
    ) {
        Ok(v) => v,
        Err(resp) => return *resp,
    };
    if offset < 0 {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.offset.must.not.be.negative",
            ),
        );
    }
    if limit < 0 || limit > JOURNAL_SUMMARY_MAX_LIMIT as i64 {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.summary.limit.bounded",
                vec![("maximum", JOURNAL_SUMMARY_MAX_LIMIT.to_string())],
            ),
        );
    }
    let offset = usize::try_from(offset).unwrap_or_default();
    let limit = usize::try_from(limit).unwrap_or_default();
    match solstone_core_serving::seam::run_blocking(move || {
        crate::tidy::build_tidy_up_response(&root, offset, limit)
    })
    .await
    {
        Ok(Ok(response)) => Json(response).into_response(),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.journal.read.failed"),
        ),
    }
}

fn unique_principal_id(
    resolved_identities: &solstone_core_entity::ResolvedEntityIdentities,
) -> Option<&str> {
    let mut principals = resolved_identities.iter().filter_map(|(id, (_, val))| {
        (solstone_core_entity::identity_is_principal(val)
            && !solstone_core_entity::entity_is_hidden(val))
        .then_some(id.as_str())
    });
    let first = principals.next()?;
    principals.next().is_none().then_some(first)
}

/// The other entities this one may be a duplicate of, strongest first, one row
/// each. A pair can be suggested in several facets and in either direction, so
/// its rows are joined: every reason, and every facet by its own title.
fn entity_open_merge_suggestions(
    root: &Path,
    entity_dir: &str,
    entity_id: Option<&str>,
    resolved_identities: &solstone_core_entity::ResolvedEntityIdentities,
) -> Vec<Value> {
    struct Suggestion<'a> {
        other_id: String,
        other_dir: &'a str,
        other_name: String,
        other_type: Option<String>,
        bases: Vec<String>,
        facets: Vec<String>,
    }
    let Some(target_id) = entity_id else {
        return Vec::new();
    };
    let Ok(rows) = solstone_core_entity::load_merge_candidates(root, None, None) else {
        return Vec::new();
    };
    let mut matches: Vec<(f64, String, String, String, String)> = Vec::new();
    for row in rows {
        if solstone_core_entity::entity_merge_open_class(&row)
            != solstone_core_entity::EntityMergeOpenClass::Open
        {
            continue;
        }
        let source_slug = row
            .get("source_slug")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let target_slug = row
            .get("target_slug")
            .and_then(Value::as_str)
            .unwrap_or_default();
        // A folder can be named like someone else's id, so its name counts
        // only when nobody has it as an id.
        let matches_self = |slug: &str| {
            slug == target_id || (slug == entity_dir && !resolved_identities.contains_key(slug))
        };
        let other_slug = if matches_self(source_slug) && !matches_self(target_slug) {
            target_slug
        } else if matches_self(target_slug) && !matches_self(source_slug) {
            source_slug
        } else {
            continue;
        };
        let facet = row.get("facet").and_then(Value::as_str).unwrap_or_default();
        let evidence = row.get("evidence").and_then(Value::as_object);
        let strength =
            solstone_core_entity::json_i64(evidence.and_then(|e| e.get("detection_count"))) as f64;
        let basis = evidence
            .and_then(|e| e.get("basis"))
            .and_then(Value::as_str)
            .unwrap_or("name-variant");
        matches.push((
            strength,
            solstone_core_entity::entity_merge_row_key(facet, source_slug, target_slug),
            other_slug.to_owned(),
            basis.to_owned(),
            facet.to_owned(),
        ));
    }
    matches.sort_by(|left, right| {
        solstone_core_entity::cmp_composite_then_key(left.0, &left.1, right.0, &right.1)
    });
    let type_of = |identity: &'_ Value| {
        identity
            .get("type")
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let own_type = resolved_identities
        .get(target_id)
        .and_then(|(_, identity)| type_of(identity));
    let mut suggestions: Vec<Suggestion<'_>> = Vec::new();
    for (_, _, other_id, basis, facet) in matches {
        let Some((other_dir, other_identity)) = resolved_identities.get(&other_id) else {
            continue;
        };
        // One of the two may have become a place since it was suggested.
        if solstone_core_entity::entity_is_hidden(other_identity)
            || solstone_core_entity::types_apart(
                own_type.as_deref(),
                type_of(other_identity).as_deref(),
            )
        {
            continue;
        }
        let at = suggestions
            .iter()
            .position(|row| row.other_dir == other_dir)
            .unwrap_or_else(|| {
                suggestions.push(Suggestion {
                    other_name: other_identity
                        .get("name")
                        .and_then(Value::as_str)
                        .filter(|name| !name.is_empty())
                        .unwrap_or(&other_id)
                        .to_owned(),
                    other_type: type_of(other_identity),
                    other_id,
                    other_dir,
                    bases: Vec::new(),
                    facets: Vec::new(),
                });
                suggestions.len() - 1
            });
        let row = &mut suggestions[at];
        if !row.bases.contains(&basis) {
            row.bases.push(basis);
        }
        if !row.facets.contains(&facet) {
            row.facets.push(facet);
        }
    }
    let mut titles = HashMap::<String, Option<String>>::new();
    suggestions
        .into_iter()
        .map(|row| {
            let facets = row
                .facets
                .into_iter()
                .filter_map(|facet| {
                    titles
                        .entry(facet.clone())
                        .or_insert_with(|| {
                            solstone_core_facets::read_facet_declaration(root, &facet)
                                .ok()
                                .flatten()
                                .map(|declaration| declaration.title)
                                .filter(|title| !title.is_empty())
                        })
                        .clone()
                })
                .collect::<Vec<_>>();
            json!({
                "other_id": row.other_id,
                "other_dir": row.other_dir,
                "other_name": row.other_name,
                "other_type": row.other_type,
                "bases": row.bases,
                "facets": facets,
            })
        })
        .collect()
}

pub(crate) fn read_single_journal_entity_payload(
    root: &Path,
    id: &str,
) -> Result<Option<Value>, String> {
    read_single_journal_entity_payload_at(root, id, Timestamp::now())
}

pub(crate) fn read_single_journal_entity_payload_at(
    root: &Path,
    id: &str,
    now: Timestamp,
) -> Result<Option<Value>, String> {
    let Some(identity) =
        solstone_core_entity::read_entity_identity(root, id).map_err(|e| e.to_string())?
    else {
        return Ok(None);
    };
    let (_, resolved_identities) =
        solstone_core_entity::every_journal_entity_with_resolved_identities(root)
            .map_err(|e| e.to_string())?;
    let is_winner = resolved_identities
        .get(identity.entity_id())
        .is_some_and(|(winner_dir, _)| winner_dir == id);
    let winning_entity_id: Option<String> = is_winner.then(|| identity.entity_id().to_owned());

    let ctx = JournalProjectionContext::at(root, now);
    let value = identity.value();
    let blocked = solstone_core_entity::entity_is_hidden(value);
    let mut single = [ProjectedEntity::new(blocked, true)];

    if let Some(ref target_entity_id) = winning_entity_id {
        project_journal_entity_facets(
            &ctx,
            &mut single,
            |entity_dir| (entity_dir == id).then_some(0),
            |facet_dir| {
                solstone_core_facets::list_scoped_facet_links_for_entity(
                    root,
                    facet_dir,
                    id,
                    target_entity_id,
                    value,
                    true,
                )
            },
        )
        .map_err(|e| e.to_string())?;
    }

    let [projection] = single;
    let (mut entity, notes, active_links) =
        projection.finish(&ctx, id, winning_entity_id.as_deref(), value);
    let active_links = active_links.unwrap_or_default();

    // Faces are kept by id, so an entity that lost its id to another has none.
    let photo_state = match winning_entity_id.as_deref() {
        Some(entity_id) => {
            let principal_id = unique_principal_id(&resolved_identities);
            crate::photos::panel_for_resolved(root, entity_id, principal_id)
                .map_err(|e| format!("{e:?}"))?
                .state
        }
        None => crate::photos::State::None,
    };
    entity["photo_state"] = json!(photo_state);

    let lookup_id = winning_entity_id.as_deref().unwrap_or(id);
    if let Ok(clue_status) = solstone_core_facets::clues_roster::clue_facet_for_entity(
        root,
        lookup_id,
        value,
        &active_links,
        &resolved_identities,
    ) {
        entity["clue_facet"] = json!(clue_status.clue_facet);
        entity["active_facet_count"] = json!(clue_status.active_facet_count);
    }

    let name = value.get("name").and_then(Value::as_str).unwrap_or("");
    let looks_like_id = is_winner
        && crate::id_shape::looks_like_generated_id(name)
        && !blocked
        && !solstone_core_entity::entity_is_hide_protected(&identity)
        && !notes.unreadable
        && notes.count == 0;

    let voice_sample_count = match winning_entity_id.as_deref() {
        Some(eid) => crate::voice_samples::count(root, eid),
        None => 0,
    };

    let open_merge_suggestions =
        entity_open_merge_suggestions(root, id, winning_entity_id.as_deref(), &resolved_identities);

    Ok(Some(json!({
        "entity": entity,
        "looks_like_id": looks_like_id,
        "voice_sample_count": voice_sample_count,
        "open_merge_suggestions": open_merge_suggestions,
    })))
}

async fn journal_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        read_single_journal_entity_payload(&root, &id)
    })
    .await
    {
        Ok(Ok(payload)) => match payload {
            Some(payload) => Json(payload).into_response(),
            None => refusal(
                ReasonCode::EntityNotFound,
                RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
            ),
        },
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.read.failed"),
        ),
    }
}

type LinkedinFact = std::io::Result<Option<solstone_core_entity::linkedin::Fact>>;

/// What a LinkedIn import says about `entity`. From a page, only while it is
/// still the entity that page showed.
fn linkedin_fact(
    root: &Path,
    entity: ChosenEntity<'_>,
) -> Result<LinkedinFact, EntityLifecycleError> {
    if entity.folder.is_some() {
        solstone_core_entity::resolve_entity_dir(root, entity)?;
    }
    Ok(solstone_core_entity::linkedin::fact(root, entity.id))
}

fn linkedin_answer<E>(read: Result<Result<LinkedinFact, EntityLifecycleError>, E>) -> Response {
    match read {
        Ok(Ok(Ok(fact))) => Json(json!({"connection": fact.map(|fact| json!({
            "connected": fact.connection.day,
            "title": fact.connection.title,
            "company": fact.connection.company,
            "exported": fact.connection.exported,
            "day": fact.day,
            "stream": solstone_core_entity::linkedin::STREAM,
            "segment": fact.segment,
        }))}))
        .into_response(),
        Ok(Err(EntityLifecycleError::EntityChanged { .. })) => entity_changed(),
        Ok(Err(EntityLifecycleError::EntityNotFound { .. })) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.read.failed"),
        ),
    }
}

/// What a LinkedIn import says about this person, read from the import now.
async fn linkedin_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(id): RoutePath<String>,
    Query(shown): Query<Shown>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    linkedin_answer(
        solstone_core_serving::seam::run_blocking(move || linkedin_fact(&root, shown.chosen(&id)))
            .await,
    )
}

#[derive(serde::Deserialize)]
struct NotThemBody {
    not_them: bool,
}

/// The owner says the connection shown is someone else, or takes that back.
async fn linkedin_not_them_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(id): RoutePath<String>,
    Query(shown): Query<Shown>,
    Json(body): Json<NotThemBody>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    linkedin_answer(
        solstone_core_serving::seam::run_blocking(move || {
            let entity = shown.chosen(&id);
            // Held so nobody else becomes that entity before it is written.
            let _trust = solstone_core_entity::hold_entity_trust_lock(&root)?;
            if entity.folder.is_some() {
                solstone_core_entity::resolve_entity_dir(&root, entity)?;
            }
            let changed = if body.not_them {
                solstone_core_entity::linkedin::not_them(&root, &id).map(|_| ())
            } else {
                solstone_core_entity::linkedin::forget_person(&root, &id)
            };
            match changed {
                Ok(()) => linkedin_fact(&root, entity),
                Err(error) => Ok(Err(error)),
            }
        })
        .await,
    )
}

/// A page of journal-wide moments: at most this many unless asked for fewer.
const JOURNAL_MOMENTS_DEFAULT_LIMIT: usize = 50;
const JOURNAL_MOMENTS_MAX_LIMIT: usize = 200;

/// One of an entity's moments, with the facet it was noted in.
struct JournalMoment {
    day: Option<String>,
    facet: String,
    facet_title: String,
    facet_color: String,
    id: u64,
    content: String,
    observed_at: i64,
    source_day: Option<String>,
    by: Option<String>,
    edited: bool,
}

/// The day a moment is about: its source day, else the day it was written
/// in the owner's zone.
fn journal_moment_day(
    source_day: Option<&str>,
    observed_at: i64,
    zone: &solstone_core_journal_config::TimeZone,
) -> Option<String> {
    source_day
        .filter(|day| solstone_core_time::parse_day(day).is_some())
        .map(str::to_owned)
        .or_else(|| {
            (observed_at > 0)
                .then(|| solstone_core_entity::last_active_day_for_ts(observed_at, zone))
                .flatten()
        })
}

/// Live observation count for one active facet on an entity.
struct JournalFacetCount {
    facet: String,
    title: String,
    color: String,
    count: usize,
}

/// One visual moment in journal-wide `all` view, folding exact normalized-text
/// copies across distinct active facets while keeping every copy's provenance.
struct FoldedJournalMoment {
    copies: Vec<JournalMoment>,
}

fn fold_journal_moments(moments: Vec<JournalMoment>) -> Vec<FoldedJournalMoment> {
    let mut groups: Vec<FoldedJournalMoment> = Vec::new();
    let mut by_norm: HashMap<String, Vec<usize>> = HashMap::new();
    for moment in moments {
        let norm = solstone_core_facets::normalize_observation_content(&moment.content);
        if !norm.is_empty()
            && let Some(indices) = by_norm.get(&norm)
            && let Some(&group_idx) = indices.iter().find(|&&idx| {
                !groups[idx]
                    .copies
                    .iter()
                    .any(|copy| copy.facet == moment.facet)
            })
        {
            groups[group_idx].copies.push(moment);
            continue;
        }
        let group_idx = groups.len();
        groups.push(FoldedJournalMoment {
            copies: vec![moment],
        });
        if !norm.is_empty() {
            by_norm.entry(norm).or_default().push(group_idx);
        }
    }
    groups
}

fn count_folded_journal_moments(moments: &[JournalMoment]) -> usize {
    let mut count: usize = 0;
    let mut by_norm: HashMap<String, Vec<Vec<&str>>> = HashMap::new();
    for moment in moments {
        let norm = solstone_core_facets::normalize_observation_content(&moment.content);
        if !norm.is_empty() {
            let entries = by_norm.entry(norm).or_default();
            if let Some(facets) = entries
                .iter_mut()
                .find(|facets| !facets.contains(&moment.facet.as_str()))
            {
                facets.push(moment.facet.as_str());
                continue;
            }
            entries.push(vec![moment.facet.as_str()]);
        }
        count += 1;
    }
    count
}

/// One page of an entity's moments from every facet it is in (or one requested
/// facet), newest day first, or `None` when the journal holds no such entity.
///
/// A facet counts as the entities view shows it: declared and not muted
/// (the view's facet list leaves muted facets out), with a link to the entity
/// the owner hasn't detached. A hidden entity has no moments here, as its
/// facet rows open nothing.
fn journal_entity_moments(
    root: &Path,
    entity_dir: &str,
    offset: usize,
    limit: usize,
    include_hidden: bool,
    facet_filter: Option<&str>,
) -> Result<Option<Value>, String> {
    let Some(identity) =
        solstone_core_entity::read_entity_identity(root, entity_dir).map_err(|e| e.to_string())?
    else {
        return Ok(None);
    };
    let mut moments = Vec::new();
    let mut hidden_moments = Vec::new();
    let mut facet_counts = Vec::new();
    if !solstone_core_entity::entity_is_hidden(identity.value()) {
        let (_, resolved_identities) =
            solstone_core_entity::every_journal_entity_with_resolved_identities(root)
                .map_err(|e| e.to_string())?;
        let target_entity_id = identity.entity_id();
        let is_winner = resolved_identities
            .get(target_entity_id)
            .is_some_and(|(winner_dir, _)| winner_dir == entity_dir);
        let zone = solstone_core_journal_config::owner_zone(root);
        if is_winner {
            for facet_dir in
                solstone_core_facets::list_facet_directories(root).map_err(|e| e.to_string())?
            {
                let declaration =
                    match solstone_core_facets::read_facet_declaration(root, &facet_dir) {
                        Ok(Some(declaration)) => declaration,
                        Ok(None) | Err(_) => continue,
                    };
                if declaration.muted == Some(true) {
                    continue;
                }
                let links = solstone_core_facets::list_scoped_facet_links_for_entity(
                    root,
                    &facet_dir,
                    entity_dir,
                    target_entity_id,
                    identity.value(),
                    false,
                )
                .map_err(|e| e.to_string())?;
                let facet_title = if declaration.title.is_empty() {
                    facet_dir.clone()
                } else {
                    declaration.title.clone()
                };
                let mut facet_live_count: usize = 0;
                let mut read = HashSet::new();
                for link in links {
                    if !read.insert(link.relationship_dir.clone()) {
                        continue;
                    }
                    let parsed = solstone_core_facets::read_parsed_observations(
                        root,
                        &facet_dir,
                        &link.relationship_dir,
                    )
                    .map_err(|e| e.to_string())?;
                    for row in parsed.full_rows {
                        let moment = JournalMoment {
                            day: journal_moment_day(
                                row.source_day.as_deref(),
                                row.observed_at,
                                &zone,
                            ),
                            facet: facet_dir.clone(),
                            facet_title: facet_title.clone(),
                            facet_color: declaration.color.clone(),
                            id: row.id,
                            content: row.content,
                            observed_at: row.observed_at,
                            source_day: row.source_day,
                            by: row.by,
                            edited: !row.history.is_empty(),
                        };
                        if row.retired.is_none() {
                            facet_live_count += 1;
                            moments.push(moment);
                        } else if include_hidden
                            && row
                                .retired
                                .as_ref()
                                .is_some_and(solstone_core_entity::Retired::is_owner_hidden)
                        {
                            hidden_moments.push(moment);
                        }
                    }
                }
                if facet_live_count > 0 {
                    facet_counts.push(JournalFacetCount {
                        facet: facet_dir,
                        title: facet_title,
                        color: declaration.color,
                        count: facet_live_count,
                    });
                }
            }
        }
    }
    facet_counts.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
            .then_with(|| left.facet.cmp(&right.facet))
    });
    let sort_moments = |left: &JournalMoment, right: &JournalMoment| {
        right
            .day
            .cmp(&left.day)
            .then_with(|| right.observed_at.cmp(&left.observed_at))
            .then_with(|| left.facet.cmp(&right.facet))
            .then_with(|| right.id.cmp(&left.id))
    };
    moments.sort_by(sort_moments);
    hidden_moments.sort_by(sort_moments);
    let serialize_moment = |moment: JournalMoment| {
        json!({
            "id": moment.id,
            "facet": moment.facet,
            "facet_title": moment.facet_title,
            "facet_color": moment.facet_color,
            "content": moment.content,
            "observed_at": moment.observed_at,
            "source_day": moment.source_day,
            "by": moment.by,
            "edited": moment.edited,
        })
    };
    let serialize_folded_moment = |group: FoldedJournalMoment| {
        let edited = group.copies.iter().any(|copy| copy.edited);
        let has_multiple = group.copies.len() > 1;
        let primary = &group.copies[0];
        let mut obj = json!({
            "id": primary.id,
            "facet": primary.facet,
            "facet_title": primary.facet_title,
            "facet_color": primary.facet_color,
            "content": primary.content,
            "observed_at": primary.observed_at,
            "source_day": primary.source_day,
            "by": primary.by,
            "edited": edited,
        });
        if has_multiple {
            let copies: Vec<Value> = group
                .copies
                .into_iter()
                .map(|copy| {
                    json!({
                        "id": copy.id,
                        "facet": copy.facet,
                        "facet_title": copy.facet_title,
                        "facet_color": copy.facet_color,
                        "observed_at": copy.observed_at,
                        "source_day": copy.source_day,
                        "by": copy.by,
                        "edited": copy.edited,
                    })
                })
                .collect();
            obj["copies"] = Value::Array(copies);
        }
        obj
    };
    let (all_count, total, items) = if let Some(selected_facet) = facet_filter {
        let all_count = count_folded_journal_moments(&moments);
        let filtered: Vec<JournalMoment> = moments
            .into_iter()
            .filter(|moment| moment.facet == selected_facet)
            .collect();
        let total = filtered.len();
        let items: Vec<Value> = filtered
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(serialize_moment)
            .collect();
        (all_count, total, items)
    } else {
        let folded = fold_journal_moments(moments);
        let all_count = folded.len();
        let items: Vec<Value> = folded
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(serialize_folded_moment)
            .collect();
        (all_count, all_count, items)
    };
    let facet_counts_json: Vec<Value> = facet_counts
        .into_iter()
        .map(|entry| {
            json!({
                "facet": entry.facet,
                "title": entry.title,
                "color": entry.color,
                "count": entry.count,
            })
        })
        .collect();
    let mut payload = json!({
        "total": total,
        "all_count": all_count,
        "facet_counts": facet_counts_json,
        "offset": offset,
        "limit": limit,
        "has_more": offset.saturating_add(items.len()) < total,
        "items": items,
    });
    if include_hidden {
        let hidden_items: Vec<Value> = hidden_moments.into_iter().map(serialize_moment).collect();
        payload["hidden_count"] = json!(hidden_items.len());
        payload["hidden_items"] = json!(hidden_items);
    }
    Ok(Some(payload))
}

async fn journal_observations_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(id): RoutePath<String>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let include_hidden = matches!(
        q.get("include_hidden").map(String::as_str),
        Some("true" | "1")
    );
    let facet_filter = q
        .get("facet")
        .map(|value| value.trim())
        .filter(|value| !value.is_empty() && !value.eq_ignore_ascii_case("all"))
        .map(str::to_owned);
    let limit = match q.get("limit") {
        Some(s) => match s.parse::<usize>() {
            Ok(n) if n <= JOURNAL_MOMENTS_MAX_LIMIT => n,
            _ => {
                return refusal(
                    ReasonCode::InvalidRequestValue,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.limit.bounded.two.hundred",
                    ),
                );
            }
        },
        None => JOURNAL_MOMENTS_DEFAULT_LIMIT,
    };
    let offset = match q.get("offset") {
        Some(s) => match s.parse::<usize>() {
            Ok(n) => n,
            Err(_) => {
                return refusal(
                    ReasonCode::InvalidRequestValue,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.offset.must.be.a.non.negative.integer",
                    ),
                );
            }
        },
        None => 0,
    };
    match solstone_core_serving::seam::run_blocking(move || {
        journal_entity_moments(
            &root,
            &id,
            offset,
            limit,
            include_hidden,
            facet_filter.as_deref(),
        )
    })
    .await
    {
        Ok(Ok(Some(page))) => Json(page).into_response(),
        Ok(Ok(None)) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.read.failed"),
        ),
    }
}

async fn edit_observation_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((facet, entity_id, obs_id)): RoutePath<(String, String, u64)>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: Value = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let Some(content) = body
        .get("content")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.content.is.required"),
        );
    };
    let content = content.to_owned();
    match run_observation_write(move || {
        solstone_core_facets::edit_observation_by_owner(&root, &facet, &entity_id, obs_id, &content)
    })
    .await
    {
        Ok(Ok(Some(row))) => Json(json!({
            "success": true,
            "observation": {
                "id": row.id,
                "content": row.content,
                "observed_at": row.observed_at,
                "source_day": row.source_day,
                "by": row.by,
                "edited": !row.history.is_empty(),
            }
        }))
        .into_response(),
        Ok(Ok(None)) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        Ok(Err(solstone_core_facets::ObservationWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.update.failed"),
        ),
    }
}

async fn hide_observation_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((facet, entity_id, obs_id)): RoutePath<(String, String, u64)>,
) -> Response {
    toggle_observation_hidden_route(b, root, facet, entity_id, obs_id, true).await
}

async fn unhide_observation_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((facet, entity_id, obs_id)): RoutePath<(String, String, u64)>,
) -> Response {
    toggle_observation_hidden_route(b, root, facet, entity_id, obs_id, false).await
}

async fn toggle_observation_hidden_route(
    b: AccessBasis,
    root: Arc<RouterState>,
    facet: String,
    entity_id: String,
    obs_id: u64,
    hide: bool,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match run_observation_write(move || {
        solstone_core_facets::set_observation_hidden_by_owner(
            &root, &facet, &entity_id, obs_id, hide,
        )
    })
    .await
    {
        Ok(Ok(Some(row))) => Json(json!({
            "success": true,
            "hidden": row.retired.is_some(),
            "observation": {
                "id": row.id,
                "content": row.content,
                "observed_at": row.observed_at,
                "source_day": row.source_day,
                "by": row.by,
                "edited": !row.history.is_empty(),
            }
        }))
        .into_response(),
        Ok(Ok(None)) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        Ok(Err(solstone_core_facets::ObservationWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.update.failed"),
        ),
    }
}

async fn move_observation_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((from_facet, entity_id, obs_id)): RoutePath<(String, String, u64)>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: Value = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let Some(to_facet) = body
        .get("to_facet")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.to.facet.is.required"),
        );
    };
    let to_facet = to_facet.to_owned();
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::move_observation_by_owner(
            &root,
            &from_facet,
            &to_facet,
            &entity_id,
            obs_id,
        )
    })
    .await
    {
        Ok(Ok(result)) => Json(json!({
            "success": true,
            "new_id": result.new_id,
            "moved_from": result.from_facet,
            "moved_to": result.to_facet,
            "attached_to_destination": result.attached_to_destination,
        }))
        .into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityBlocked { .. })) => refusal(
            ReasonCode::EntityBlocked,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.hidden"),
        ),
        Ok(Err(error @ solstone_core_facets::FacetEntityWriteError::SameFacet { .. })) => {
            refusal(ReasonCode::InvalidRequestValue, error.to_string())
        }
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.move.failed"),
        ),
    }
}

async fn update_journal_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(entity_id): RoutePath<String>,
    Query(shown): Query<Shown>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(body) if body.as_object().is_some_and(|body| !body.is_empty()) => body,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    // The page gives the entity's id with the folder it showed. A path alone
    // names the folder.
    let (entity_dir, existing) = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let entity_id = entity_id.clone();
        move || {
            let entity_dir = match shown.folder {
                Some(_) => {
                    solstone_core_entity::resolve_entity_dir(&root, shown.chosen(&entity_id))?
                }
                None => entity_id,
            };
            let identity = solstone_core_entity::read_entity_identity(&root, &entity_dir)?;
            Ok::<_, solstone_core_entity::EntityLifecycleError>(
                identity.map(|identity| (entity_dir, identity.value().clone())),
            )
        }
    })
    .await
    {
        Ok(Ok(Some(found))) => found,
        Ok(Err(solstone_core_entity::EntityLifecycleError::EntityChanged { .. })) => {
            return entity_changed();
        }
        Ok(Ok(None))
        | Ok(Err(solstone_core_entity::EntityLifecycleError::EntityNotFound { .. })) => {
            return refusal(
                ReasonCode::EntityNotFound,
                RefusalDetail::Formatted(
                    "journal.window.entities.response.entity.missing",
                    vec![("entity_id", entity_id.to_string())],
                ),
            );
        }
        _ => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.entity.read.failed",
                ),
            );
        }
    };
    let mut updated = existing.clone();
    {
        let object = updated
            .as_object_mut()
            .expect("identity reader returns objects");
        if let Some(label) = edited_label(&body)
            && solstone_core_entity::set_owner_label(
                object,
                &label,
                Timestamp::now().as_millisecond(),
            )
            .is_err()
        {
            return label_too_long();
        }

        if let Some(name) = body
            .get("name")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .filter(|name| existing.get("name").and_then(serde_json::Value::as_str) != Some(*name))
        {
            object.insert("name".to_owned(), json!(name));
        }
        if let Some(kind) = body
            .get("type")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|kind| !kind.is_empty())
            && existing.get("type").and_then(serde_json::Value::as_str) != Some(kind)
        {
            if !solstone_core_entity::ENTITY_TYPES.contains(&kind) {
                return invalid_entity_type();
            }
            if solstone_core_entity::identity_is_principal(&existing) {
                return own_entity_stays_a_person();
            }
            object.insert("type".to_owned(), json!(kind));
        }
        if let Some(aka) = body.get("aka") {
            let new_akas: Vec<String> = match aka {
                serde_json::Value::String(akas) => akas
                    .split(',')
                    .map(str::trim)
                    .filter(|aka| !aka.is_empty())
                    .map(str::to_owned)
                    .collect(),
                serde_json::Value::Array(akas) => akas
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                _ => Vec::new(),
            };
            let old_akas: BTreeSet<_> = existing
                .get("aka")
                .and_then(serde_json::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .collect();
            let new_aka_set: BTreeSet<_> = new_akas.iter().map(String::as_str).collect();
            if new_aka_set != old_akas {
                object.insert(
                    "aka".to_owned(),
                    serde_json::Value::Array(
                        new_akas
                            .into_iter()
                            .map(serde_json::Value::String)
                            .collect(),
                    ),
                );
            }
        }
    }
    if updated == existing {
        return Json(json!({"success":true,"message":"No changes made"})).into_response();
    }
    updated
        .as_object_mut()
        .expect("identity reader returns objects")
        .insert(
            "updated_at".to_owned(),
            json!(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as u64
            ),
        );
    let entity = updated.clone();
    let saved = solstone_core_serving::seam::run_blocking(move || {
        let saved = solstone_core_entity::save_entity_identity_in_folder(
            &root,
            &entity_dir,
            &existing,
            &updated,
        );
        if matches!(saved, Ok(Some(_))) && existing.get("type") != updated.get("type") {
            look_again_at_questions(&root, &updated);
        }
        saved
    })
    .await;
    match saved {
        Ok(saved) => identity_edit_response(saved, entity),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.update.failed"),
        ),
    }
}

/// A question about who spoke waits until someone it names is saved as a person,
/// so what asks about an entity is looked at again once its type has changed.
/// The change is saved by now: a failure is noted, and the daily look tries again.
fn look_again_at_questions(root: &std::path::Path, entity: &Value) {
    let Some(id) = entity.get("id").and_then(Value::as_str) else {
        return;
    };
    if solstone_core_entity::review_names_entity(root, id)
        && let Err(error) = solstone_core_entity::refresh_entity_review_policy(root)
    {
        log::warn!("questions about {id} weren't looked at again after its type changed: {error}");
    }
}

/// What an edit of an entity's own details answers once its save returned.
pub(crate) fn identity_edit_response(
    saved: Result<
        Option<solstone_core_entity::EntitySaveResult>,
        solstone_core_entity::EntityWriteError,
    >,
    entity: Value,
) -> Response {
    match saved {
        Ok(Some(_)) => {
            Json(json!({"success":true,"entity":with_label_text(entity)})).into_response()
        }
        Ok(None) => entity_changed(),
        Err(solstone_core_entity::EntityWriteError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Err(solstone_core_entity::EntityWriteError::EntityHidden { .. }) => refusal(
            ReasonCode::EntityBlocked,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t",
            ),
        ),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.update.failed"),
        ),
    }
}

async fn restore_journal_entity_version_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(entity_id): RoutePath<String>,
    Query(shown): Query<Shown>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.version.id.is.required",
                ),
            );
        }
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(version_id) = body.get("version_id").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.version.id.is.required",
            ),
        );
    };
    let version_id = version_id.to_owned();
    match run_entity_lifecycle(move || {
        // Held until the answer is read, so it is of the entity restored.
        let _trust = solstone_core_entity::hold_entity_trust_lock(&root)?;
        let chosen = shown.chosen(&entity_id);
        let event = solstone_core_entity::restore_journal_entity_version(
            &root,
            chosen,
            &version_id,
            Some(json!("entities.restore-version")),
        )?;
        let entity_dir = solstone_core_entity::resolve_entity_dir(&root, chosen)?;
        let entity =
            solstone_core_entity::read_entity_identity(&root, &entity_dir)?.ok_or_else(|| {
                solstone_core_entity::EntityLifecycleError::EntityNotFound {
                    entity_id: entity_id.clone(),
                }
            })?;
        if event.pointer("/identity_before/type") != entity.value().get("type") {
            look_again_at_questions(&root, entity.value());
        }
        Ok::<_, solstone_core_entity::EntityLifecycleError>((
            event,
            with_label_text(entity.value().clone()),
        ))
    })
    .await
    {
        Ok(Err(solstone_core_entity::EntityLifecycleError::InvalidEntityType)) => {
            invalid_entity_type()
        }
        Ok(Ok((event, entity))) => {
            Json(json!({"restored":true,"entity":entity,"event":event})).into_response()
        }
        Ok(Err(solstone_core_entity::EntityLifecycleError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_entity::EntityLifecycleError::Write(
            solstone_core_entity::EntityWriteError::TrustLock(
                solstone_core_entity::EntityTrustLockError::Lock(
                    solstone_core_entity::LockError::Timeout(_),
                ),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(solstone_core_entity::EntityLifecycleError::EntityChanged { .. })) => {
            entity_changed()
        }
        Ok(Err(solstone_core_entity::EntityLifecycleError::EntityNotFound { entity_id })) => {
            refusal(ReasonCode::EntityNotFound, entity_id)
        }
        Ok(Err(solstone_core_entity::EntityLifecycleError::HistoryVersionNotFound { .. })) => {
            refusal(
                ReasonCode::EntityNotFound,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.history.version.was.not.found",
                ),
            )
        }
        Ok(Err(
            solstone_core_entity::EntityLifecycleError::RestoreTargetsRecordedMerge
            | solstone_core_entity::EntityLifecycleError::RestoreCrossesRecordedMerge
            | solstone_core_entity::EntityLifecycleError::RestoreWouldCreateSecondPrincipal {
                ..
            },
        )) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.restore.is.not.available",
            ),
        ),
        Ok(Err(solstone_core_entity::EntityLifecycleError::RestoreWhileHidden { .. })) => refusal(
            ReasonCode::EntityBlocked,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities",
            ),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.restore.failed"),
        ),
    }
}

async fn block_journal_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(entity_id): RoutePath<String>,
    Query(shown): Query<Shown>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let result = solstone_core_facets::block_journal_entity(&root, shown.chosen(&entity_id));
        // Queued on every call, refused or unchanged too, so a retry heals.
        solstone_core_facets::queue_linked_facet_detections(&root, &[entity_id]);
        result
    })
    .await
    {
        Ok(Ok(report)) => Json(json!({"facets_detached":report.facets_detached})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityLifecycleError::RelationshipsUnreadable {
            path,
        })) => refusal(ReasonCode::EntityRecordDamaged, path),
        Ok(Err(
            error @ solstone_core_facets::FacetEntityLifecycleError::PrincipalEntityProtected {
                ..
            },
        ))
        | Ok(Err(
            error @ solstone_core_facets::FacetEntityLifecycleError::Entity(
                solstone_core_entity::EntityLifecycleError::EntityNotFound { .. },
            ),
        )) => refusal_with_status(
            ReasonCode::EntityOperationFailed,
            error.to_string(),
            axum::http::StatusCode::BAD_REQUEST,
        ),
        Ok(Err(solstone_core_facets::FacetEntityLifecycleError::Entity(
            solstone_core_entity::EntityLifecycleError::EntityChanged { .. },
        ))) => entity_changed(),
        Ok(Err(error)) => refusal(ReasonCode::EntityOperationFailed, error.to_string()),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.couldn.t.hide.entity"),
        ),
    }
}

async fn unblock_journal_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(entity_id): RoutePath<String>,
    Query(shown): Query<Shown>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let result = solstone_core_facets::unblock_journal_entity(&root, shown.chosen(&entity_id));
        // Queued on every call, refused or unchanged too, so a retry heals.
        solstone_core_facets::queue_linked_facet_detections(&root, &[entity_id]);
        result
    })
    .await
    {
        Ok(Ok(report)) => {
            let mut event = report.event;
            if let Some(obj) = event.as_object_mut() {
                obj.insert(
                    "facets_reattached".to_owned(),
                    json!(report.facets_reattached),
                );
                obj.insert(
                    "relationships_unreadable".to_owned(),
                    json!(report.relationships_unreadable),
                );
            }
            Json(event).into_response()
        }
        Ok(Err(
            error @ solstone_core_facets::FacetEntityLifecycleError::Entity(
                solstone_core_entity::EntityLifecycleError::EntityNotFound { .. },
            ),
        ))
        | Ok(Err(
            error @ solstone_core_facets::FacetEntityLifecycleError::Entity(
                solstone_core_entity::EntityLifecycleError::EntityNotBlocked { .. },
            ),
        )) => refusal_with_status(
            ReasonCode::EntityOperationFailed,
            error.to_string(),
            axum::http::StatusCode::BAD_REQUEST,
        ),
        Ok(Err(solstone_core_facets::FacetEntityLifecycleError::Entity(
            solstone_core_entity::EntityLifecycleError::EntityChanged { .. },
        ))) => entity_changed(),
        Ok(Err(error)) => refusal(ReasonCode::EntityOperationFailed, error.to_string()),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.couldn.t.unhide.entity",
            ),
        ),
    }
}

async fn block_journal_entities_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.request.body.could.not.be.read",
                ),
            );
        }
    };
    let value: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(_) => {
            return refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.body.is.not.valid.json",
                ),
            );
        }
    };
    let Some(obj) = value.as_object() else {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.body.must.be.a.json.object",
            ),
        );
    };

    if !obj.contains_key("operation") {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.operation.is.required"),
        );
    }
    let Some(operation) = obj.get("operation").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.operation.must.be.a.string",
            ),
        );
    };
    let operation = operation.to_owned();

    if !obj.contains_key("ids") {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.ids.is.required"),
        );
    }
    let Some(ids_array) = obj.get("ids").and_then(Value::as_array) else {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog("journal.window.entities.response.detail.ids.must.be.an.array"),
        );
    };
    let mut ids = Vec::with_capacity(ids_array.len());
    for item in ids_array {
        let Some(id_str) = item.as_str() else {
            return refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.ids.elements.must.be.strings",
                ),
            );
        };
        ids.push(id_str.to_owned());
    }

    match solstone_core_serving::seam::run_blocking(move || {
        let result = solstone_core_facets::block_journal_entities(&root, &operation, &ids);
        // Queued on every call, refused or unchanged too, so a retry heals.
        solstone_core_facets::queue_linked_facet_detections(&root, &ids);
        result
    })
    .await
    {
        Ok(Ok(report)) => Json(json!(report)).into_response(),
        Ok(Err(e)) if e.is_lock_timeout() => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::InvalidOperationId(id))) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.operation.id.invalid",
                vec![("operation_id", id.to_string())],
            ),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::InvalidIdsCount(count))) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.ids.count.invalid",
                vec![("id_count", count.to_string())],
            ),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::OperationUndone(op))) => refusal(
            ReasonCode::OperationUndone,
            RefusalDetail::Formatted(
                "journal.window.entities.response.operation.already.undone",
                vec![("operation_id", op.to_string())],
            ),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::PrincipalEntityProtected { entity_id })) => {
            refusal(
                ReasonCode::PrincipalEntityProtected,
                RefusalDetail::Formatted(
                    "journal.window.entities.response.principal.protected",
                    vec![("entity_id", entity_id.to_string())],
                ),
            )
        }
        Ok(Err(solstone_core_facets::BulkJournalError::RelationshipsUnreadable { path })) => {
            refusal(ReasonCode::EntityRecordDamaged, path)
        }
        Ok(Err(other)) => refusal(ReasonCode::EntityOperationFailed, other.to_string()),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.batch.block.failed"),
        ),
    }
}

async fn unblock_journal_operation_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.request.body.could.not.be.read",
                ),
            );
        }
    };
    let value: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(v) => v,
        Err(_) => {
            return refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.body.is.not.valid.json",
                ),
            );
        }
    };
    let Some(obj) = value.as_object() else {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.body.must.be.a.json.object",
            ),
        );
    };

    if !obj.contains_key("operation") {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.operation.is.required"),
        );
    }
    let Some(operation) = obj.get("operation").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.operation.must.be.a.string",
            ),
        );
    };
    let operation = operation.to_owned();

    if !obj.contains_key("limit") {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.limit.is.required"),
        );
    }
    let Some(limit_val) = obj.get("limit") else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.limit.is.required"),
        );
    };
    let Some(limit) = limit_val.as_i64() else {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.limit.must.be.an.integer",
            ),
        );
    };

    match solstone_core_serving::seam::run_blocking(move || {
        let result = solstone_core_facets::unblock_journal_operation(&root, &operation, limit);
        // Which entities the undo reaches isn't known before it runs, and a
        // refused one reaches none, so every facet is queued on every call.
        solstone_core_facets::queue_every_facet_detections(&root);
        result
    })
    .await
    {
        Ok(Ok(report)) => Json(json!(report)).into_response(),
        Ok(Err(e)) if e.is_lock_timeout() => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::InvalidOperationId(id))) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.operation.id.invalid",
                vec![("operation_id", id.to_string())],
            ),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::InvalidLimit(limit))) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.operation.limit.invalid",
                vec![("limit", limit.to_string())],
            ),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::OperationUndone(op))) => refusal(
            ReasonCode::OperationUndone,
            RefusalDetail::Formatted(
                "journal.window.entities.response.operation.already.undone",
                vec![("operation_id", op.to_string())],
            ),
        ),
        Ok(Err(solstone_core_facets::BulkJournalError::RelationshipsUnreadable { path })) => {
            refusal(ReasonCode::EntityRecordDamaged, path)
        }
        Ok(Err(other)) => refusal(ReasonCode::EntityOperationFailed, other.to_string()),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.batch.unblock.failed"),
        ),
    }
}

async fn journal_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || assemble_journal_entity_records(&root))
        .await
    {
        Ok(Ok(records)) => Json(json!({"entities":records})).into_response(),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.journal.read.failed"),
        ),
    }
}

#[derive(Deserialize)]
struct AmbiguityQuery {
    status: Option<String>,
}

async fn ambiguities_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    Query(query): Query<AmbiguityQuery>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    if !matches!(
        query.status.as_deref(),
        None | Some("") | Some("open") | Some("resolved")
    ) {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.status.must.be.open.or.resolved",
            ),
        );
    }
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_entity::read_ambiguities(&root, solstone_core_entity::MalformedPolicy::Raise)
    })
    .await
    {
        Ok(Ok(v)) => {
            let rows: Vec<_> = match query.status.as_deref().filter(|value| !value.is_empty()) {
                Some(status) => v
                    .into_iter()
                    .filter(|row| {
                        row.get("status").and_then(serde_json::Value::as_str) == Some(status)
                    })
                    .collect(),
                None => v,
            };
            Json(json!({"total":rows.len(),"items":rows})).into_response()
        }
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.ambiguity.read.failed"),
        ),
    }
}

async fn resolve_ambiguity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(ambiguity_id): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.entity.id.is.required",
                ),
            );
        }
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(entity_id) = body.get("entity_id").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.id.is.required"),
        );
    };
    let entity_id = entity_id.to_owned();
    let plan = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let ambiguity_id = ambiguity_id.clone();
        let entity_id = entity_id.clone();
        move || {
            let rows = solstone_core_entity::read_ambiguities(
                &root,
                solstone_core_entity::MalformedPolicy::Raise,
            )
            .map_err(|error| error.to_string())?;
            let Some(row) = rows.into_iter().find(|row| {
                row.get("ambiguity_id").and_then(serde_json::Value::as_str)
                    == Some(ambiguity_id.as_str())
            }) else {
                return Ok::<_, String>(None);
            };
            let scope = row
                .get("scope")
                .cloned()
                .ok_or_else(|| "ambiguity row has no scope".to_owned())?;
            let query = row
                .get("latest_query")
                .and_then(serde_json::Value::as_str)
                .or_else(|| {
                    row.get("original_query")
                        .and_then(serde_json::Value::as_str)
                })
                .unwrap_or_default()
                .to_owned();
            let mut eligible = Vec::new();
            let mut chosen = None;
            if scope.get("kind").and_then(serde_json::Value::as_str) == Some("journal") {
                let identities = solstone_core_entity::read_identity_map(&root)
                    .map_err(|error| error.to_string())?;
                for (id, entity_dir) in identities.resolved {
                    let Some(identity) =
                        solstone_core_entity::read_entity_identity(&root, &entity_dir)
                            .map_err(|error| error.to_string())?
                    else {
                        continue;
                    };
                    let value = identity.value().clone();
                    if id == entity_id {
                        chosen = Some(value.clone());
                    }
                    eligible.push(solstone_core_entity::AmbiguityChoiceEntity {
                        id,
                        blocked: value.get("blocked") == Some(&serde_json::Value::Bool(true)),
                    });
                }
            } else {
                let facet = scope
                    .get("facet")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| "facet ambiguity scope has no facet".to_owned())?;
                let entities =
                    solstone_core_facets::list_scoped_facet_entities(&root, facet, false, false)
                        .map_err(|error| error.to_string())?;
                for entity in entities {
                    if entity.entity_id == entity_id {
                        chosen = Some(entity.identity.clone());
                    }
                    eligible.push(solstone_core_entity::AmbiguityChoiceEntity {
                        id: entity.entity_id,
                        blocked: entity.blocked,
                    });
                }
            }
            Ok(Some((scope, query, eligible, chosen)))
        }
    })
    .await
    {
        Ok(Ok(Some(plan))) => plan,
        Ok(Ok(None)) => return refusal(ReasonCode::EntityNotFound, ambiguity_id),
        _ => {
            return refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.ambiguity.resolve.failed",
                ),
            );
        }
    };
    let (scope, query, eligible, chosen) = plan;
    let request = solstone_core_entity::AmbiguityChoiceRequest {
        scope,
        query,
        entity_id,
        origin: Some(json!({
            "lane": "apps.entities.resolve_ambiguity",
            "field": "entity_id",
        })),
    };
    match run_entity_write(move || {
        solstone_core_entity::record_ambiguity_choice(&root, &request, &eligible)
    })
    .await
    {
        Ok(Ok(ambiguity)) => Json(json!({"ambiguity":ambiguity,"entity":chosen})).into_response(),
        Ok(Err(solstone_core_entity::EntityWriteError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_entity::EntityWriteError::AmbiguityLock(
            solstone_core_entity::LockError::Timeout(_),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.ambiguity.resolve.failed",
            ),
        ),
    }
}

// G2-B05: "names to clarify" was the one curation group with no way to say no.
// Modelled on dismiss_facet_candidate_route: read the row, reply
// already_dismissed rather than erroring when the answer is already recorded,
// and refuse a status a dismissal must not overwrite. The dismissed row leaves
// the curation queue, which filters to status == "open".
async fn dismiss_ambiguity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(ambiguity_id): RoutePath<String>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let existing = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let ambiguity_id = ambiguity_id.clone();
        move || {
            solstone_core_entity::read_ambiguities(
                &root,
                solstone_core_entity::MalformedPolicy::Raise,
            )
            .map(|rows| {
                rows.into_iter().find(|row| {
                    row.get("ambiguity_id").and_then(serde_json::Value::as_str)
                        == Some(ambiguity_id.as_str())
                })
            })
        }
    })
    .await
    {
        Ok(Ok(Some(row))) => row,
        Ok(Ok(None)) => return refusal(ReasonCode::EntityNotFound, ambiguity_id),
        _ => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.ambiguity.read.failed",
                ),
            );
        }
    };
    let status = existing
        .get("status")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("open");
    if status == "dismissed" {
        return Json(json!({"status":"already_dismissed","ambiguity":existing})).into_response();
    }
    if status != "open" {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.ambiguity.dismiss.status",
                vec![("ambiguity_status", status.to_string())],
            ),
        );
    }
    match run_entity_write(move || solstone_core_entity::dismiss_ambiguity(&root, &ambiguity_id))
        .await
    {
        Ok(Ok(Some(ambiguity))) => {
            Json(json!({"status":"dismissed","ambiguity":ambiguity})).into_response()
        }
        Ok(Ok(None)) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.ambiguity.not.found"),
        ),
        Ok(Err(solstone_core_entity::EntityWriteError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_entity::EntityWriteError::AmbiguityLock(
            solstone_core_entity::LockError::Timeout(_),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.ambiguity.dismiss.failed",
            ),
        ),
    }
}

async fn review_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let root = Arc::clone(&root);
    let result = solstone_core_serving::seam::run_blocking(move || {
        let ambiguities = solstone_core_entity::read_ambiguities(
            &root,
            solstone_core_entity::MalformedPolicy::Raise,
        )
        .map_err(|e| e.to_string())?;
        let merge_candidates = solstone_core_entity::load_merge_candidates(&root, None, None)
            .map_err(|e| e.to_string())?;
        Ok::<_, String>((ambiguities, merge_candidates))
    })
    .await;

    let (ambiguities, merge_candidates) = match result {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => return refusal(ReasonCode::EntityOperationFailed, err),
        Err(_) => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.review.read.failed",
                ),
            );
        }
    };

    let mut set_aside_ambiguities = Vec::new();
    let mut set_aside_merge_candidates = Vec::new();

    for candidate in merge_candidates {
        if solstone_core_entity::entity_merge_open_class(&candidate)
            == solstone_core_entity::EntityMergeOpenClass::SuppressedOpen
        {
            set_aside_merge_candidates.push(candidate);
        }
    }

    // Group open, unsuppressed ambiguities by candidate ID set
    let mut group_map: HashMap<Vec<String>, Vec<Value>> = HashMap::new();
    let mut candidate_data_by_set: HashMap<Vec<String>, Vec<Value>> = HashMap::new();

    for row in ambiguities {
        let status = row.get("status").and_then(Value::as_str).unwrap_or("open");
        let is_suppressed = row
            .get("review")
            .and_then(Value::as_object)
            .and_then(|r| r.get("suppression"))
            .is_some_and(|s| !s.is_null());

        if (is_suppressed && status == "open")
            || (status == "resolved"
                && row.pointer("/review/choice/kind").and_then(Value::as_str) == Some("automatic"))
        {
            set_aside_ambiguities.push(row);
            continue;
        }

        if status != "open" {
            continue;
        }

        let candidates = row
            .get("ranked_candidates")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut candidate_ids: Vec<String> = candidates
            .iter()
            .filter_map(|c| c.get("id").and_then(Value::as_str).map(str::to_owned))
            .collect();
        candidate_ids.sort();
        candidate_ids.dedup();

        candidate_data_by_set
            .entry(candidate_ids.clone())
            .or_insert_with(|| candidates);
        group_map.entry(candidate_ids).or_default().push(row);
    }

    let mut ambiguity_cards = Vec::new();
    for (candidate_ids, members) in group_map {
        let member_objs: Vec<&serde_json::Map<String, Value>> =
            members.iter().filter_map(Value::as_object).collect();
        let revision = solstone_core_entity::ambiguity_group_revision(&candidate_ids, &member_objs);
        let candidates = candidate_data_by_set
            .remove(&candidate_ids)
            .unwrap_or_default();
        ambiguity_cards.push(json!({
            "candidate_ids": candidate_ids,
            "candidates": candidates,
            "members": members,
            "revision": revision,
        }));
    }

    // Sort cards deterministically by candidate_ids
    ambiguity_cards.sort_by(|a, b| {
        let a_key = a
            .get("candidate_ids")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        let b_key = b
            .get("candidate_ids")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .unwrap_or_default();
        a_key.cmp(&b_key)
    });

    Json(json!({
        "ambiguity_cards": ambiguity_cards,
        "set_aside_ambiguities": set_aside_ambiguities,
        "set_aside_merge_candidates": set_aside_merge_candidates,
    }))
    .into_response()
}

async fn sweep_review_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let root = Arc::clone(&root);
    match run_entity_write(move || solstone_core_entity::sweep_entity_review_policy(&root)).await {
        Ok(Ok(())) => Json(json!({"ok": true})).into_response(),
        Ok(Err(solstone_core_entity::EntityWriteError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_entity::EntityWriteError::AmbiguityLock(
            solstone_core_entity::LockError::Timeout(_),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.review.sweep.failed"),
        ),
    }
}

async fn restore_review_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let target_kind = body
        .get("target")
        .and_then(Value::as_str)
        .unwrap_or_default();

    let target = match target_kind {
        "ambiguity" => {
            let Some(ambiguity_id) = body.get("ambiguity_id").and_then(Value::as_str) else {
                return refusal(
                    ReasonCode::MissingRequiredField,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.ambiguity.id.is.required",
                    ),
                );
            };
            solstone_core_entity::ReviewRestoreTarget::Ambiguity {
                ambiguity_id: ambiguity_id.to_owned(),
            }
        }
        "merge_candidate" => {
            let Some(facet) = body.get("facet").and_then(Value::as_str) else {
                return refusal(
                    ReasonCode::MissingRequiredField,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.facet.is.required",
                    ),
                );
            };
            let Some(source_slug) = body.get("source_slug").and_then(Value::as_str) else {
                return refusal(
                    ReasonCode::MissingRequiredField,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.source.slug.is.required",
                    ),
                );
            };
            let Some(target_slug) = body.get("target_slug").and_then(Value::as_str) else {
                return refusal(
                    ReasonCode::MissingRequiredField,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.target.slug.is.required",
                    ),
                );
            };
            solstone_core_entity::ReviewRestoreTarget::MergeCandidate {
                facet: facet.to_owned(),
                source_slug: source_slug.to_owned(),
                target_slug: target_slug.to_owned(),
            }
        }
        _ => {
            return refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.invalid.target.kind",
                ),
            );
        }
    };

    let root = Arc::clone(&root);
    match run_entity_write(move || solstone_core_entity::restore_review(&root, &target)).await {
        Ok(Ok(Some(item))) => Json(json!({"ok": true, "item": item})).into_response(),
        Ok(Ok(None)) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.review.item.not.found"),
        ),
        Ok(Err(solstone_core_entity::EntityWriteError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_entity::EntityWriteError::AmbiguityLock(
            solstone_core_entity::LockError::Timeout(_),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.review.restore.failed"),
        ),
    }
}

async fn group_resolve_ambiguities_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(entity_id) = body.get("entity_id").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.id.is.required"),
        );
    };
    let entity_id = entity_id.to_owned();
    let Some(member_ids) = body.get("member_ids").and_then(Value::as_array) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.member.ids.is.required",
            ),
        );
    };
    let Some(member_ids) = member_ids
        .iter()
        .map(|value| value.as_str().map(str::to_owned))
        .collect::<Option<Vec<String>>>()
    else {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.member.ids.must.contain.only.strings",
            ),
        );
    };
    if member_ids.is_empty() {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.member.ids.must.not.be.empty",
            ),
        );
    }
    let Some(revision) = body.get("revision").and_then(Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.revision.is.required"),
        );
    };
    let revision = revision.to_owned();

    let root = Arc::clone(&root);
    match run_entity_write(move || {
        let _trust = solstone_core_entity::hold_entity_trust_lock(&root)?;
        let eligible_by_member = (|| -> Result<_, String> {
            let rows = solstone_core_entity::read_ambiguities(
                &root,
                solstone_core_entity::MalformedPolicy::Raise,
            )
            .map_err(|error| error.to_string())?;

            let mut eligible_by_member = HashMap::new();

            for member_id in &member_ids {
                let Some(row) = rows.iter().find(|r| {
                    r.get("ambiguity_id").and_then(Value::as_str) == Some(member_id.as_str())
                }) else {
                    return Err("group member not found".to_owned());
                };

                let scope = row
                    .get("scope")
                    .cloned()
                    .ok_or_else(|| "ambiguity row has no scope".to_owned())?;

                let origins = row
                    .get("origins")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let is_speaker_only = !origins.is_empty()
                    && origins.iter().all(|origin| {
                        origin
                            .as_object()
                            .and_then(|o| o.get("lane"))
                            .and_then(Value::as_str)
                            .is_some_and(|lane| {
                                lane == "apps.speakers.attribution"
                                    || lane == "talent.speaker_attribution"
                            })
                    });

                let mut eligible = Vec::new();
                if scope.get("kind").and_then(Value::as_str) == Some("journal") {
                    let identities = solstone_core_entity::read_identity_map(&root)
                        .map_err(|error| error.to_string())?;
                    for (id, entity_dir) in identities.resolved {
                        let Some(identity) =
                            solstone_core_entity::read_entity_identity(&root, &entity_dir)
                                .map_err(|error| error.to_string())?
                        else {
                            continue;
                        };
                        let value = identity.value().clone();
                        let kind = value.get("type").and_then(Value::as_str);
                        if is_speaker_only && kind != Some("Person") {
                            continue;
                        }
                        eligible.push(solstone_core_entity::AmbiguityChoiceEntity {
                            id,
                            blocked: value.get("blocked") == Some(&Value::Bool(true)),
                        });
                    }
                } else {
                    let facet = scope
                        .get("facet")
                        .and_then(Value::as_str)
                        .ok_or_else(|| "facet ambiguity scope has no facet".to_owned())?;
                    let entities = solstone_core_facets::list_scoped_facet_entities(
                        &root, facet, false, false,
                    )
                    .map_err(|error| error.to_string())?;
                    for entity in entities {
                        let kind = entity.identity.get("type").and_then(Value::as_str);
                        if is_speaker_only && kind != Some("Person") {
                            continue;
                        }
                        eligible.push(solstone_core_entity::AmbiguityChoiceEntity {
                            id: entity.entity_id,
                            blocked: entity.blocked,
                        });
                    }
                }
                eligible_by_member.insert(member_id.clone(), eligible);
            }

            Ok(eligible_by_member)
        })()
        .map_err(|detail| solstone_core_entity::EntityWriteError::AmbiguityRowInvalid { detail })?;
        let req = solstone_core_entity::AmbiguityGroupResolveRequest {
            entity_id,
            member_ids,
            revision,
            eligible_by_member,
        };
        solstone_core_entity::record_ambiguity_group_choice(&root, &req)
    })
    .await
    {
        Ok(Ok(resolved)) => Json(json!({"ok": true, "resolved": resolved})).into_response(),
        Ok(Err(solstone_core_entity::EntityWriteError::TrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_entity::EntityWriteError::AmbiguityLock(
            solstone_core_entity::LockError::Timeout(_),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog("journal.window.entities.response.detail.group.resolve.failed"),
        ),
    }
}

async fn observations_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    // A page says whose notes by id. A caller with only a name gets the first
    // entity of that name the facet links.
    let entity_id = q.get("entity_id").filter(|id| !id.is_empty()).cloned();
    let name = q.get("name").filter(|name| !name.is_empty()).cloned();
    if entity_id.is_none() && name.is_none() {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.name.is.required"),
        );
    }
    let limit = match q.get("limit") {
        Some(s) => match s.parse::<usize>() {
            Ok(n) if n <= 200 => n,
            _ => {
                return refusal(
                    ReasonCode::InvalidRequestValue,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.limit.bounded.two.hundred",
                    ),
                );
            }
        },
        None => 50,
    };
    let offset = match q.get("offset") {
        Some(s) => match s.parse::<usize>() {
            Ok(n) => Some(n),
            _ => {
                return refusal(
                    ReasonCode::InvalidRequestValue,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.offset.must.be.a.non.negative.integer",
                    ),
                );
            }
        },
        None => None,
    };
    let after_id = match q.get("after_id") {
        Some(s) => match s.parse::<u64>() {
            Ok(n) => Some(n),
            Err(_) => {
                return refusal(
                    ReasonCode::InvalidRequestValue,
                    RefusalDetail::Catalog(
                        "journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer",
                    ),
                );
            }
        },
        None => None,
    };
    if offset.is_some() && after_id.is_some() {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together",
            ),
        );
    }
    let order = match q.get("order").map(|s| s.as_str()) {
        Some("oldest") => solstone_core_facets::ObservationReadOrder::Oldest,
        _ => solstone_core_facets::ObservationReadOrder::Newest,
    };
    let read_query = solstone_core_facets::ObservationReadQuery {
        offset,
        limit,
        after_id,
        order,
    };
    match solstone_core_serving::seam::run_blocking(move || {
        let failed = |detail: String| {
            (
                ReasonCode::EntityOperationFailed,
                RefusalDetail::from(detail),
            )
        };
        let entity_dir = match entity_id {
            Some(id) => solstone_core_facets::facet_links::LinkDirs::for_facet(&root, &facet)
                .find(&id)
                .map_err(|error| failed(error.to_string()))?
                .map(|link| link.dir),
            None => {
                let name = name.unwrap_or_default();
                let found = facet_observation_entity_dir(&root, &facet, &name);
                let (dir, _) = found.map_err(|error| match error {
                    solstone_core_facets::FacetEntityWriteError::NameUnclear { .. } => {
                        (ReasonCode::InvalidRequestValue, name_unclear(&error))
                    }
                    error => failed(error.to_string()),
                })?;
                Some(dir)
            }
        };
        entity_dir
            .map(|dir| {
                solstone_core_facets::read_live_observations(&root, &facet, &dir, read_query)
                    .map_err(|error| failed(error.to_string()))
            })
            .transpose()
    })
    .await
    {
        // Nobody's notes stand in for an entity the facet doesn't link.
        Ok(Ok(None)) => Json(json!({
            "total": 0,
            "offset": offset.unwrap_or(0),
            "limit": limit,
            "has_more": false,
            "items": [],
        }))
        .into_response(),
        Ok(Ok(Some(page))) => Json(json!({
            "total": page.total,
            "offset": page.offset,
            "limit": page.limit,
            "has_more": page.has_more,
            "items": page.items,
        }))
        .into_response(),
        Ok(Err((code, detail))) => refusal(code, detail),
        Err(error) => refusal(ReasonCode::EntityOperationFailed, error.to_string()),
    }
}

/// Where a facet's notes about `name`, or the entity whose exact id it is, live:
/// the linked entity's own folder (preferring the one named by its id) with that
/// entity's id, or, for a name the facet doesn't link, the folder named by its
/// slug and no id.
fn facet_observation_entity_dir(
    journal_root: &Path,
    facet: &str,
    name: &str,
) -> Result<(String, Option<String>), solstone_core_facets::FacetEntityWriteError> {
    let attached =
        solstone_core_facets::list_scoped_facet_entities(journal_root, facet, false, false)?;
    let inclusive =
        || solstone_core_facets::list_scoped_facet_entities(journal_root, facet, true, true);
    let normalized = solstone_core_entity_matching::normalize_resolution_query;
    let wanted = normalized(name);
    let one = |mut entities: Vec<solstone_core_facets::ScopedFacetEntity>| {
        if let Some(index) = entities.iter().position(|entity| entity.entity_id == name) {
            return Ok(Some(entities.swap_remove(index)));
        }
        entities.retain(|entity| {
            let name = entity.identity.get("name").and_then(Value::as_str);
            name.is_some_and(|name| normalized(name) == wanted)
        });
        solstone_core_facets::one_named(name, entities)
    };
    let linked = match one(attached)? {
        Some(entity) => Some(entity),
        None => one(inclusive()?)?,
    };
    let Some(entity) = linked else {
        // A note addressed only by name must not fall into another
        // person's folder just because both spellings have the same slug.
        let slug = solstone_core_entity_matching::entity_slug(name);
        let spelling = solstone_core_entity_matching::NameSpelling::new(name);
        let someone_elses = |other: &solstone_core_facets::ScopedFacetEntity| {
            other.relationship_dir == slug
                && solstone_core_entity::entity_type_is_person(other.identity["type"].as_str())
                && spelling.to_id_holder(solstone_core_entity::identity_names(&other.identity))
                    != solstone_core_entity_matching::SpellingRelation::Same
        };
        if inclusive()?.iter().any(someone_elses) {
            return Err(solstone_core_facets::FacetEntityWriteError::NameUnclear {
                name: name.to_owned(),
                ids: Vec::new(),
            });
        }
        return Ok((slug, None));
    };
    let dir = solstone_core_facets::facet_links::LinkDirs::for_facet(journal_root, facet)
        .find(&entity.entity_id)?
        .map_or(entity.relationship_dir, |link| link.dir);
    Ok((dir, Some(entity.entity_id)))
}

/// What to say when a name alone doesn't say which entity is meant.
fn name_unclear(error: &solstone_core_facets::FacetEntityWriteError) -> RefusalDetail {
    match error {
        solstone_core_facets::FacetEntityWriteError::NameUnclear { ids, .. } if ids.is_empty() => {
            RefusalDetail::Catalog("journal.window.entities.copy.conn.ambiguous")
        }
        solstone_core_facets::FacetEntityWriteError::NameUnclear { name, ids } => {
            RefusalDetail::NameShared {
                name: name.clone(),
                ids: ids.clone(),
            }
        }
        error => error.to_string().into(),
    }
}

fn facet_entity_write_error_is_busy(error: &solstone_core_facets::FacetEntityWriteError) -> bool {
    matches!(
        error,
        solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ) | solstone_core_facets::FacetEntityWriteError::EntityTrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )
    )
}

/// Owner copy for a name whose entity was merged away.
fn merged_entity_refusal(journal_root: &Path, identity_id: &str, successor: &str) -> Response {
    let survivor = solstone_core_entity::live_merge_successor(journal_root, successor)
        .unwrap_or_else(|| successor.to_owned());
    refusal(
        ReasonCode::EntityMerged,
        RefusalDetail::Formatted(
            "journal.window.entities.response.entity.merged.permanent",
            vec![
                ("merged_id", identity_id.to_string()),
                ("survivor_id", survivor.to_string()),
            ],
        ),
    )
}

fn merged_identity(
    error: &solstone_core_facets::FacetEntityWriteError,
) -> Option<(String, String)> {
    match error {
        solstone_core_facets::FacetEntityWriteError::EntityWrite(
            solstone_core_entity::EntityWriteError::IdentityMerged {
                identity_id,
                successor,
            },
        ) => Some((identity_id.clone(), successor.clone())),
        _ => None,
    }
}

pub(crate) fn attach_entity_write_error_response(
    journal_root: &Path,
    error: solstone_core_facets::FacetEntityWriteError,
) -> Response {
    if let Some((identity_id, successor)) = merged_identity(&error) {
        return merged_entity_refusal(journal_root, &identity_id, &successor);
    }
    match error {
        error @ solstone_core_facets::FacetEntityWriteError::NameUnclear { .. } => {
            refusal(ReasonCode::InvalidRequestValue, name_unclear(&error))
        }
        solstone_core_facets::FacetEntityWriteError::EntityExists { .. } => refusal(
            ReasonCode::EntityAlreadyExists,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.already.exists"),
        ),
        solstone_core_facets::FacetEntityWriteError::EntityBlocked { .. } => refusal(
            ReasonCode::EntityBlocked,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.hidden"),
        ),
        solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. } => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        error @ solstone_core_facets::FacetEntityWriteError::LinkFolders(
            solstone_core_facets::facet_links::LinkFolderError::NeedsRepair { .. },
        ) => refusal(ReasonCode::EntityOperationFailed, error.to_string()),
        _ => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
    }
}

pub(crate) fn create_entity_write_error_response(
    journal_root: &Path,
    error: solstone_core_facets::FacetEntityWriteError,
) -> Response {
    if let Some((identity_id, successor)) = merged_identity(&error) {
        return merged_entity_refusal(journal_root, &identity_id, &successor);
    }
    match error {
        error @ solstone_core_facets::FacetEntityWriteError::NameUnclear { .. } => {
            refusal(ReasonCode::InvalidRequestValue, name_unclear(&error))
        }
        solstone_core_facets::FacetEntityWriteError::EntityLifecycle(
            EntityLifecycleError::InvalidEntityType,
        ) => invalid_entity_type(),
        solstone_core_facets::FacetEntityWriteError::EntityLifecycle(
            EntityLifecycleError::EntityChanged { .. },
        ) => entity_changed(),
        solstone_core_facets::FacetEntityWriteError::EntityLifecycle(
            EntityLifecycleError::EntityNotFound { .. },
        ) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        solstone_core_facets::FacetEntityWriteError::EntityBlocked { .. } => refusal(
            ReasonCode::EntityBlocked,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.hidden"),
        ),
        solstone_core_facets::FacetEntityWriteError::EntityExists { .. } => refusal(
            ReasonCode::EntityAlreadyExists,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet",
            ),
        ),
        error @ solstone_core_facets::FacetEntityWriteError::LinkFolders(
            solstone_core_facets::facet_links::LinkFolderError::NeedsRepair { .. },
        ) => refusal(ReasonCode::EntityOperationFailed, error.to_string()),
        error if facet_entity_write_error_is_busy(&error) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.create.failed"),
        ),
    }
}

async fn attach_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    if bytes.is_empty() {
        return refusal(
            ReasonCode::MissingRequestBody,
            RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
        );
    }
    let body: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let Some(kind) = body
        .get("type")
        .and_then(serde_json::Value::as_str)
        .filter(|v| !v.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.type.is.required"),
        );
    };
    let Some(name) = body
        .get("name")
        .and_then(serde_json::Value::as_str)
        .filter(|v| !v.is_empty())
    else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.name.is.required"),
        );
    };
    if !solstone_core_entity::ENTITY_TYPES.contains(&kind) {
        return invalid_entity_type();
    }
    let description = body
        .get("description")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let kind = kind.to_owned();
    let name = name.to_owned();
    let refusal_root = root.clone();
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::attach_or_reactivate_entity_for_owner(
            &root,
            &facet,
            &kind,
            &name,
            &description,
        )
    })
    .await
    {
        Ok(Ok(result)) => {
            if result.reactivated {
                return Json(json!({"success":true})).into_response();
            }
            let (relationship, saved) = (result.relationship, result.identity);
            Json(json!({"id":relationship["entity_id"],"name":saved["name"],"type":saved["type"],"description":relationship["description"],"attached_at":relationship["attached_at"],"updated_at":relationship["updated_at"]})).into_response()
        }
        Ok(Err(error)) => attach_entity_write_error_response(&refusal_root, error),
        _ => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
    }
}

async fn create_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(body) if body.as_object().is_some_and(|body| !body.is_empty()) => body,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let kind = body
        .get("type")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    let name = body
        .get("name")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    if kind.is_empty() || name.is_empty() {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.type.and.name.are.required",
            ),
        );
    }
    if body.get("entity_id").is_none() && !solstone_core_entity::ENTITY_TYPES.contains(&kind) {
        return invalid_entity_type();
    }
    let description = body
        .get("description")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    let kind = kind.to_owned();
    let name = name.to_owned();
    // A page that shows an entity sends its id with the folder it showed, and
    // that one is attached or nobody is. A name alone is looked up, and becomes
    // a new entity when nothing has it.
    let entity_id = match body.get("entity_id") {
        None => None,
        Some(Value::String(id)) if !id.is_empty() => Some(id.clone()),
        Some(_) => return entity_changed(),
    };
    let folder = body
        .get("folder")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let refusal_root = root.clone();
    match solstone_core_serving::seam::run_blocking(move || match &entity_id {
        Some(id) => {
            let shown = ChosenEntity {
                id,
                folder: folder.as_deref(),
            };
            solstone_core_facets::attach_chosen_entity(
                &root,
                &facet,
                shown,
                &name,
                &kind,
                &description,
            )
        }
        None => solstone_core_facets::attach_or_reactivate_entity_for_owner(
            &root,
            &facet,
            &kind,
            &name,
            &description,
        ),
    })
    .await
    {
        Ok(Ok(result)) => {
            if result.reactivated {
                return Json(json!({"success":true,"reattached":true})).into_response();
            }
            let (relationship, saved) = (result.relationship, result.identity);
            (
                axum::http::StatusCode::CREATED,
                Json(json!({
                    "id":relationship["entity_id"],
                    "name":saved["name"],
                    "type":saved["type"],
                    "description":relationship["description"],
                    "attached_at":relationship["attached_at"],
                    "updated_at":relationship["updated_at"],
                })),
            )
                .into_response()
        }
        Ok(Err(error)) => create_entity_write_error_response(&refusal_root, error),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.create.failed"),
        ),
    }
}

async fn update_description_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let Some(entity_id) = body.get("entity_id").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.id.is.required"),
        );
    };
    let Some(description) = body.get("description").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.description.is.required",
            ),
        );
    };
    let entity_id = entity_id.to_owned();
    let description = description.to_owned();
    match run_facet_entity_write(move || {
        solstone_core_facets::update_facet_entity_description(
            &root,
            &facet,
            &entity_id,
            &description,
        )
    })
    .await
    {
        Ok(Ok(entity)) => Json(json!({"success":true,"entity":entity})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityTrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.description.update.failed",
            ),
        ),
    }
}

async fn update_detected_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let Some(day) = body.get("day").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.day.is.required"),
        );
    };
    let Some(entity) = body.get("entity").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.is.required"),
        );
    };
    let Some(description) = body.get("description").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.description.is.required",
            ),
        );
    };
    let entity_type = body
        .get("type")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|kind| !kind.is_empty())
        .map(str::to_owned);
    let day = day.to_owned();
    let entity = entity.to_owned();
    let description = description.to_owned();
    match run_facet_entity_write(move || {
        solstone_core_facets::update_detected_entity(
            &root,
            &facet,
            &day,
            entity_type.as_deref(),
            &entity,
            &description,
        )
    })
    .await
    {
        Ok(Ok(entity)) => Json(json!({"success":true,"entity":entity})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.detected.entity.not.found",
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::DetectedTypeNeeded { .. })) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog("journal.window.entities.response.detail.type.is.required"),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.detected.entity.update.failed",
            ),
        ),
    }
}

async fn move_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let entity_id = body
        .get("entity_id")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let entity = body
        .get("entity")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if entity_id.is_none() && entity.is_none() {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.is.required"),
        );
    }
    let Some(from_facet) = body.get("from_facet").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.from.facet.is.required",
            ),
        );
    };
    let Some(to_facet) = body.get("to_facet").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.to.facet.is.required"),
        );
    };
    let merge = body
        .get("merge")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let leave_detached = body
        .get("leave_detached")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let reactivate_destination = body
        .get("reactivate_destination")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(leave_detached);
    let _consent = body
        .get("consent")
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let requested_by_id = entity_id.is_some();
    let entity_id = entity_id.map(str::to_owned);
    let entity = entity.map(str::to_owned);
    let from_facet = from_facet.to_owned();
    let to_facet = to_facet.to_owned();
    let entity_for_response = entity
        .clone()
        .or_else(|| entity_id.clone())
        .unwrap_or_default();
    let from_facet_for_response = from_facet.clone();
    let to_facet_for_response = to_facet.clone();
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::move_facet_entity_with_options(
            &root,
            &from_facet,
            &to_facet,
            solstone_core_facets::FacetEntityMoveOptions {
                entity_id: entity_id.as_deref(),
                entity_name: entity.as_deref(),
                merge,
                leave_detached,
                reactivate_destination,
            },
        )
    })
    .await
    {
        Ok(Ok(result)) => {
            let mut payload = json!({
                "success":true,
                "entity":entity_for_response,
                "moved_from":from_facet_for_response,
                "moved_to":to_facet_for_response,
                "merged":result.merged,
            });
            if requested_by_id || result.left_detached {
                payload["entity_id"] = json!(result.entity_dir);
                payload["left_detached"] = json!(result.left_detached);
            }
            Json(payload).into_response()
        }
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet",
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityExists { .. })) => refusal(
            ReasonCode::EntityAlreadyExists,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to",
            ),
        ),
        Ok(Err(error @ solstone_core_facets::FacetEntityWriteError::SameFacet { .. })) => {
            refusal(ReasonCode::InvalidRequestValue, error.to_string())
        }
        Ok(Err(error @ solstone_core_facets::FacetEntityWriteError::NameUnclear { .. })) => {
            refusal(ReasonCode::InvalidRequestValue, name_unclear(&error))
        }
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        // A link folder held by another entity: say where the repair is.
        Ok(Err(
            error @ solstone_core_facets::FacetEntityWriteError::LinkFolders(
                solstone_core_facets::facet_links::LinkFolderError::NeedsRepair { .. },
            ),
        )) => refusal(ReasonCode::EntityOperationFailed, error.to_string()),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.move.failed"),
        ),
    }
}

async fn detach_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((facet, entity_id)): RoutePath<(String, String)>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match run_facet_entity_write(move || {
        solstone_core_facets::detach_facet_entity(&root, &facet, &entity_id)
    })
    .await
    {
        Ok(Ok(_)) => Json(json!({"success":true})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.not.found.in.facet",
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.detach.failed"),
        ),
    }
}

async fn update_path_description_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((facet, entity_id)): RoutePath<(String, String)>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(body) if body.as_object().is_some_and(|body| !body.is_empty()) => body,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let description = body
        .get("description")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned();
    match run_facet_entity_write(move || {
        solstone_core_facets::update_facet_entity_description(
            &root,
            &facet,
            &entity_id,
            &description,
        )
    })
    .await
    {
        Ok(Ok(_)) => Json(json!({"success":true})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.not.found.in.facet",
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.description.update.failed",
            ),
        ),
    }
}

async fn observe_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice(&bytes) {
        Ok(body) => body,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let Some(name) = body.get("name").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.name.is.required"),
        );
    };
    let Some(content) = body.get("content").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.content.is.required"),
        );
    };
    // The page sends the id of the entity it shows, and the note is that one's
    // or nobody's: another entity in the facet can have the same name.
    let entity_id = match body.get("entity_id") {
        None => None,
        Some(Value::String(id)) if !id.is_empty() => Some(id.clone()),
        Some(_) => return entity_changed(),
    };
    let name = name.to_owned();
    let entity_dir = match solstone_core_serving::seam::run_blocking({
        let root = Arc::clone(&root);
        let facet = facet.clone();
        let name = name.clone();
        move || {
            let by_id = entity_id.is_some();
            let (entity_dir, linked) = match entity_id {
                Some(id) => (id.clone(), Some(id)),
                None => facet_observation_entity_dir(&root, &facet, &name)?,
            };
            // A name or an id whose entity was merged or deleted has no folder
            // of its own to take notes: they would sit where nothing lists them.
            let retired = if by_id || linked.is_none() {
                solstone_core_entity::retired_state(&root, &entity_dir)
            } else {
                Ok(None)
            };
            Ok::<_, solstone_core_facets::FacetEntityWriteError>(((entity_dir, linked), retired))
        }
    })
    .await
    {
        Ok(Ok((target, Ok(None)))) => target,
        Ok(Ok((
            (entity_id, _),
            Ok(Some(solstone_core_entity::RetiredState::Merged { successor })),
        ))) => {
            return merged_entity_refusal(&root, &entity_id, &successor);
        }
        Ok(Ok((_, Ok(Some(solstone_core_entity::RetiredState::Deleted))))) => {
            return refusal(
                ReasonCode::EntityNotFound,
                RefusalDetail::Formatted(
                    "journal.window.entities.response.facet.entity.missing",
                    vec![("entity_name", name.to_string())],
                ),
            );
        }
        // The record can't say whether the name was deleted, so nothing is
        // written where it might not be listed.
        Ok(Ok((_, Err(detail)))) => {
            return refusal(ReasonCode::EntityRecordDamaged, detail);
        }
        Ok(Err(error @ solstone_core_facets::FacetEntityWriteError::NameUnclear { .. })) => {
            return refusal(ReasonCode::InvalidRequestValue, name_unclear(&error));
        }
        _ => {
            return refusal(
                ReasonCode::EntityOperationFailed,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.observation.entity.lookup.failed",
                ),
            );
        }
    };
    let (entity_dir, linked) = entity_dir;
    if entity_dir.is_empty() {
        return refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.name.is.invalid",
            ),
        );
    }
    let content = content.to_owned();
    let source_day = body
        .get("source_day")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let write_root = Arc::clone(&root);
    let write_linked = linked.clone();
    let written = run_observation_write(move || match write_linked {
        // A linked entity's folder is found again under the same lock that
        // guards the write, so a folder merged or moved away in between is
        // never written to.
        Some(entity_id) => solstone_core_facets::add_observation_for_entity(
            &write_root,
            &facet,
            &entity_id,
            &content,
            source_day.as_deref(),
            None,
        ),
        None => solstone_core_facets::add_observation(
            &write_root,
            &facet,
            &entity_dir,
            &content,
            source_day.as_deref(),
            None,
        )
        .map(Some),
    })
    .await;
    match written {
        Ok(Ok(None)) => {
            let entity_id = linked.unwrap_or_default();
            if let Ok(Some(solstone_core_entity::RetiredState::Merged { successor })) =
                solstone_core_entity::retired_state(&root, &entity_id)
            {
                return merged_entity_refusal(&root, &entity_id, &successor);
            }
            refusal(
                ReasonCode::EntityNotFound,
                RefusalDetail::Formatted(
                    "journal.window.entities.response.facet.entity.missing",
                    vec![("entity_name", name.to_string())],
                ),
            )
        }
        Ok(Ok(Some((observations, count, already_present)))) => Json(json!({
            "success": true,
            "added": !already_present,
            "count": count,
            "items": observations,
            "result": {
                "observations": observations,
                "count": count,
                "already_present": already_present
            }
        }))
        .into_response(),
        Ok(Err(e)) if e.is_lock_timeout() => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(solstone_core_facets::ObservationWriteError::EmptyContent)) => refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.observation.content.cannot.be.empty",
            ),
        ),
        Ok(Err(e)) => refusal(ReasonCode::EntityOperationFailed, e.to_string()),
        Err(e) => refusal(ReasonCode::EntityOperationFailed, e.to_string()),
    }
}

/// Read a `{name}` body for a detected-name hide or unhide.
async fn detected_name_body(request: Request) -> Result<String, Response> {
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return Err(refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            ));
        }
    };
    let body = serde_json::from_slice::<serde_json::Value>(&bytes).unwrap_or_default();
    body.get("name")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog("journal.window.entities.response.detail.name.is.required"),
            )
        })
}

fn hidden_names_refusal(error: &solstone_core_facets::HiddenNamesError) -> Response {
    match error {
        error if error.is_busy() => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        solstone_core_facets::HiddenNamesError::EmptyName => refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.name.is.required"),
        ),
        solstone_core_facets::HiddenNamesError::Damaged { .. } => refusal(
            ReasonCode::EntityRecordDamaged,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be",
            ),
        ),
        solstone_core_facets::HiddenNamesError::Facet(_) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.facet.not.found"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed",
            ),
        ),
    }
}

/// Hide a name's detections in a facet. They stay in the journal, marked
/// hidden, however often the name is detected again.
async fn hide_detected_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let name = match detected_name_body(request).await {
        Ok(name) => name,
        Err(response) => return response,
    };
    #[cfg(test)]
    if let Some(ForcedWriteOutcome::Contended) = FORCED_WRITE_OUTCOME.with(|cell| cell.get()) {
        return hidden_names_refusal(&solstone_core_facets::HiddenNamesError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(forced_lock_timeout()),
        ));
    }
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::hide_detected_name(&root, &facet, &name)
    })
    .await
    {
        Ok(Ok(write)) => Json(json!({
            "success": true,
            "changed": write.changed,
            "search_queued": write.search_queued,
        }))
        .into_response(),
        Ok(Err(error)) => hidden_names_refusal(&error),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed",
            ),
        ),
    }
}

/// Unhide a name in a facet. When a hidden entity linked here still matches
/// it, the answer names that entity: the name stays out of the list until
/// the entity is unhidden.
async fn unhide_detected_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let name = match detected_name_body(request).await {
        Ok(name) => name,
        Err(response) => return response,
    };
    match solstone_core_serving::seam::run_blocking(move || {
        let write = solstone_core_facets::unhide_detected_name(&root, &facet, &name)?;
        let still_hidden_by = solstone_core_entity::hidden_names::facet_hidden_keys(&root, &facet)
            .ok()
            .and_then(|keys| {
                keys.hidden_by_entity(&name)
                    .map(|entity| json!({"id": entity.id, "name": entity.name}))
            });
        Ok((write, still_hidden_by))
    })
    .await
    {
        Ok(Ok((write, still_hidden_by))) => {
            let mut body = json!({
                "success": true,
                "changed": write.changed,
                "search_queued": write.search_queued,
            });
            if let Some(entity) = still_hidden_by {
                body["still_hidden_by"] = entity;
            }
            Json(body).into_response()
        }
        Ok(Err(error)) => hidden_names_refusal(&error),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed",
            ),
        ),
    }
}

// Alias uniqueness is enforced by the pre-existing facet store guard; these
// handlers only translate its error variants into route-level refusal codes.
async fn aka_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return refusal(
                ReasonCode::MissingRequiredField,
                RefusalDetail::Catalog(
                    "journal.window.entities.response.detail.entity.id.is.required",
                ),
            );
        }
    };
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({}));
    let Some(entity_id) = body.get("entity_id").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.id.is.required"),
        );
    };
    let Some(aka) = body.get("aka").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.aka.is.required"),
        );
    };
    let Some(exclude_name) = body.get("exclude_name").and_then(serde_json::Value::as_str) else {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.exclude.name.is.required",
            ),
        );
    };
    let entity_id = entity_id.to_owned();
    let aka = aka.to_owned();
    let exclude_name = exclude_name.to_owned();
    match solstone_core_serving::seam::run_blocking(move || {
        solstone_core_facets::add_entity_aka(
            &root,
            &facet,
            &entity_id,
            &aka,
            serde_json::json!({"owner_answer": true}),
            |_| Ok(()),
        )
    })
    .await
    {
        Ok(Ok(aka)) => Json(json!({"success":true,"aka":aka})).into_response(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::AkaConflict {
            alias,
            conflict_name,
        })) => refusal(
            ReasonCode::EntityAliasConflict,
            RefusalDetail::Formatted(
                "journal.window.entities.response.alias.conflict",
                vec![
                    ("alias", alias.to_string()),
                    ("conflicting_name", conflict_name.to_string()),
                ],
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => {
            refusal(ReasonCode::EntityNotFound, exclude_name)
        }
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityTrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityWrite(
            solstone_core_entity::EntityWriteError::EntityHidden { .. },
        ))) => refusal(
            ReasonCode::EntityBlocked,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t",
            ),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.alias.update.failed",
            ),
        ),
    }
}

async fn update_entity_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(facet): RoutePath<String>,
    request: Request,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    let bytes = match axum::body::to_bytes(request.into_body(), usize::MAX).await {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let body: serde_json::Value = match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(body) if body.as_object().is_some_and(|body| !body.is_empty()) => body,
        _ => {
            return refusal(
                ReasonCode::MissingRequestBody,
                RefusalDetail::Catalog("journal.window.entities.response.detail.no.data.provided"),
            );
        }
    };
    let old_name = body
        .get("old_name")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    let new_name = body
        .get("new_name")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or_default();
    if old_name.is_empty() || new_name.is_empty() {
        return refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.old.name.and.new.name.are.required",
            ),
        );
    }
    let entity_type = body
        .get("type")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_owned();
    let aka_list = body
        .get("aka_list")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|aka| !aka.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    // Which one, when the old name is both a person's and a thing's.
    let entity_id = match body.get("entity_id") {
        None => None,
        Some(Value::String(id)) if !id.is_empty() => Some(id.clone()),
        Some(_) => return entity_changed(),
    };
    let old_name = old_name.to_owned();
    let new_name = new_name.to_owned();
    let label = edited_label(&body);
    let new_name_for_detail = new_name.clone();
    match run_facet_entity_write(move || {
        let mut type_before = None;
        let saved = solstone_core_facets::update_facet_entity_identity(
            &root,
            &facet,
            &old_name,
            &new_name,
            &entity_type,
            &aka_list,
            label.as_deref(),
            entity_id.as_deref(),
            serde_json::json!({"owner_answer": true}),
            |identity| {
                type_before = identity.get("type").cloned();
                let another_type = !entity_type.is_empty() && entity_type != "Person";
                if another_type && solstone_core_entity::identity_is_principal(identity) {
                    return Err(
                        solstone_core_entity::EntityLifecycleError::PrincipalStaysPerson.into(),
                    );
                }
                Ok(())
            },
        );
        if let Ok(entity) = &saved
            && entity.get("type") != type_before.as_ref()
        {
            look_again_at_questions(&root, entity);
        }
        saved
    })
    .await
    {
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityLifecycle(
            solstone_core_entity::EntityLifecycleError::InvalidEntityType,
        ))) => invalid_entity_type(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityLifecycle(
            solstone_core_entity::EntityLifecycleError::PrincipalStaysPerson,
        ))) => own_entity_stays_a_person(),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::LabelTooLong)) => label_too_long(),
        Ok(Ok(entity)) => {
            Json(json!({"success":true,"entity":with_label_text(entity)})).into_response()
        }
        Ok(Err(error @ solstone_core_facets::FacetEntityWriteError::NameUnclear { .. })) => {
            refusal(ReasonCode::InvalidRequestValue, name_unclear(&error))
        }
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityNotFound { .. })) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.not.found.variant2",
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityExists { .. })) => refusal(
            ReasonCode::EntityAlreadyExists,
            RefusalDetail::Formatted(
                "journal.window.entities.response.entity.exists",
                vec![("entity_name", new_name_for_detail.to_string())],
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::AkaConflict {
            alias,
            conflict_name,
        })) => refusal(
            ReasonCode::EntityAliasConflict,
            RefusalDetail::Formatted(
                "journal.window.entities.response.alias.conflict.rename",
                vec![
                    ("alias", alias.to_string()),
                    ("conflicting_name", conflict_name.to_string()),
                ],
            ),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::TrustLock(
            solstone_core_facets::FacetTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        )))
        | Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityTrustLock(
            solstone_core_entity::EntityTrustLockError::Lock(
                solstone_core_entity::LockError::Timeout(_),
            ),
        ))) => refusal(
            ReasonCode::EntityBusy,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.busy"),
        ),
        Ok(Err(solstone_core_facets::FacetEntityWriteError::EntityWrite(
            solstone_core_entity::EntityWriteError::EntityHidden { .. },
        ))) => refusal(
            ReasonCode::EntityBlocked,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t",
            ),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.update.failed"),
        ),
    }
}

async fn entity_detail_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((facet, id)): RoutePath<(String, String)>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let rows = solstone_core_facets::list_scoped_facet_entities(&root, &facet, true, true)
            .map_err(|error| error.to_string())?;
        if let Some(row) = rows
            .into_iter()
            .filter(|row| row.entity_id == id)
            .min_by_key(|row| row.relationship_dir != id) {
            let obs_result = solstone_core_facets::read_live_observations(
                &root,
                &facet,
                &row.relationship_dir,
                solstone_core_facets::ObservationReadQuery {
                    limit: 50,
                    order: solstone_core_facets::ObservationReadOrder::Newest,
                    ..Default::default()
                },
            );
            let zone = solstone_core_journal_config::owner_zone(&root);
            let today = solstone_core_time::day_key(
                Timestamp::now().to_zoned_datetime(zone.clone()).date(),
            );
            let summary =
                solstone_core_facets::observation_summary(&root, &facet, &row.relationship_dir).ok();
            let established_day =
                link_established_day(&row.relationship, summary.as_ref(), &today);
            let link_ref = solstone_core_facets::DetectedLinkRef {
                relationship_dir: &row.relationship_dir,
                entity_dir: &row.entity_dir,
                entity_id: &row.entity_id,
                entity_type: row.identity.get("type").and_then(serde_json::Value::as_str),
                identity: &row.identity,
                established_day,
            };
            let detected_days = solstone_core_facets::load_detected_link_days(
                &root,
                &facet,
                &[link_ref],
                &today,
            )
            .map_err(|error| error.to_string())?;
            let detected_day = detected_days.get(&row.relationship_dir).map(String::as_str);
            let activity_ts = scoped_activity_ts(
                &row.relationship,
                summary.as_ref(),
                detected_day,
                &today,
                &zone,
            );
            let mut entity = with_label_text(row.identity);
            let hidden = solstone_core_entity::entity_is_hidden(&entity);
            let voiceprint = has_voiceprint_in_entity_dir(&root, &row.entity_dir);
            let photo_state = crate::photos::panel(&root, &id).map_err(|e| format!("{e:?}"))?.state;
            let object = entity.as_object_mut().expect("identity reader returns objects");
            if hidden {
                // However its file says so.
                object.insert("blocked".to_owned(), json!(true));
            }
            object.insert("has_photo".to_owned(), json!(crate::photos::has_photo_in_dir(&root, &row.entity_dir, crate::photos::enabled_for_lists(&root))));
            object.insert("photo_state".to_owned(), json!(photo_state));
            insert_link_fields(object, &row.relationship);
            insert_activity(object, activity_ts, &zone);
            match obs_result {
                Ok(page) => {
                    object.insert("observation_count".to_owned(), json!(page.total));
                    object.insert("has_voiceprint".to_owned(), json!(voiceprint));
                    return Ok::<_, String>(Some((entity, Some(page.items), Some(page.total), Some(page.has_more), None)));
                }
                Err(err) => {
                    object.insert("observation_count".to_owned(), Value::Null);
                    object.insert("has_voiceprint".to_owned(), json!(voiceprint));
                    return Ok::<_, String>(Some((entity, None, None, None, Some(err.to_string()))));
                }
            }
        }
        let identity = solstone_core_entity::read_entity_identity(&root, &id).map_err(|error| error.to_string())?;
        // This page names it by its folder; faces are kept by id. One that lost
        // its id to another folder has none.
        let (photo_state, own_id) = match &identity {
            Some(identity) => match crate::photos::panel(&root, ChosenEntity { id: identity.entity_id(), folder: Some(&id) }) {
                Ok(panel) => (panel.state, Some(identity.entity_id().to_owned())),
                Err(crate::photos::Error::EntityChanged) => (crate::photos::State::None, None),
                Err(error) => return Err(format!("{error:?}")),
            },
            None => (crate::photos::State::None, None),
        };
        Ok(identity.map(|identity| {
            let value = identity.value();
            (
                {
                    let mut record = json!({"id":id,"entity_id":own_id,"name":value.get("name").cloned().unwrap_or_default(),"type":value.get("type").cloned().unwrap_or_default(),"aka":value.get("aka").cloned().unwrap_or_else(||json!([])),"is_principal":value.get("is_principal").cloned().unwrap_or_else(||json!(false)),"blocked":solstone_core_entity::entity_is_hidden(value),"needs_attachment":true,"observation_count":0,"has_voiceprint":false,"has_photo":crate::photos::has_photo_in_dir(&root,&id,crate::photos::enabled_for_lists(&root)),"photo_state":photo_state});
                    insert_label(&mut record, value);
                    record
                },
                Some(Vec::new()),
                Some(0),
                Some(false),
                None,
            )
        }))
    })
    .await
    {
        Ok(Ok(Some((entity, observations, total, has_more, observation_error)))) => {
            let mut response = json!({
                "entity": entity,
            });
            if let Some(obs) = observations {
                response["observations"] = json!(obs);
                response["total"] = json!(total.unwrap_or(0));
                response["has_more"] = json!(has_more.unwrap_or(false));
            }
            if let Some(err) = observation_error {
                response["observation_error"] = json!(err);
            }
            Json(response).into_response()
        }
        Ok(Ok(None)) => refusal(ReasonCode::EntityNotFound, RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found")),
        _ => refusal(ReasonCode::EntityOperationFailed, RefusalDetail::Catalog("journal.window.entities.response.detail.entity.read.failed")),
    }
}
async fn grid_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath((facet, id)): RoutePath<(String, String)>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        let rows = solstone_core_facets::list_scoped_facet_entities(&root, &facet, true, true)
            .map_err(|error| error.to_string())?;
        let Some(row) = rows
            .into_iter()
            .filter(|row| row.entity_id == id)
            .min_by_key(|row| row.relationship_dir != id)
        else {
            return solstone_core_entity::read_entity_identity(&root, &id)
                .map(|identity| identity.map(|_| std::collections::BTreeMap::new()))
                .map_err(|error| error.to_string());
        };
        solstone_core_facets::observation_day_counts(&root, &facet, &row.relationship_dir)
            .map(Some)
            .map_err(|error| error.to_string())
    })
    .await
    {
        Ok(Ok(Some(counts))) => {
            let watermark = counts.keys().next_back().cloned();
            let mut days = serde_json::Map::new();
            let mut pending = serde_json::Map::new();
            for (day, count) in &counts {
                let target = if watermark
                    .as_deref()
                    .is_some_and(|watermark| day.as_str() <= watermark)
                {
                    &mut days
                } else {
                    &mut pending
                };
                target.insert(day.clone(), json!(count));
            }
            let keys: Vec<_> = days.keys().chain(pending.keys()).collect();
            let coverage = keys
                .iter()
                .min()
                .zip(keys.iter().max())
                .map(|(start, end)| json!({"start":start,"end":end}))
                .unwrap_or(serde_json::Value::Null);
            Json(json!({"coverage":coverage,"days":days,"pending":pending})).into_response()
        }
        Ok(Ok(None)) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.grid.read.failed"),
        ),
    }
}
async fn history_route(
    Extension(b): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RoutePath(id): RoutePath<String>,
    Query(shown): Query<Shown>,
) -> Response {
    if let Some(r) = admitted(&b) {
        return r;
    }
    match solstone_core_serving::seam::run_blocking(move || {
        // A page reads the history of the folder it shows, whoever that is now.
        // Anyone else asks for whoever has the id.
        let dir = match shown.folder {
            Some(folder) => folder,
            None => match solstone_core_entity::resolve_entity_dir(&root, &id) {
                Ok(dir) => dir,
                Err(EntityLifecycleError::EntityNotFound { .. }) => return Ok(None),
                Err(error) => return Err(error),
            },
        };
        if solstone_core_entity::read_entity_identity(&root, &dir)?.is_none() {
            return Ok(None);
        };
        let mut items = solstone_core_entity::read_visible_history(&root, &dir)?
            .into_iter()
            .map(|event| event.value().clone())
            .collect::<Vec<_>>();
        let latest_merge_seq = items
            .iter()
            .filter(|event| {
                matches!(
                    event.get("kind").and_then(serde_json::Value::as_str),
                    Some("merge" | "merge_undo")
                )
            })
            .filter_map(|event| event.get("seq").and_then(serde_json::Value::as_i64))
            .max()
            .unwrap_or_default();
        let undone_ids: std::collections::HashSet<String> = items
            .iter()
            .filter(|event| {
                event.get("kind").and_then(serde_json::Value::as_str) == Some("merge_undo")
            })
            .filter_map(|event| {
                event
                    .get("operation")
                    .and_then(serde_json::Value::as_object)?
                    .get("undo_of")
                    .map(|value| value.to_string().trim_matches('"').to_owned())
            })
            .collect();
        for event in &mut items {
            let kind = event
                .get("kind")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let seq = event
                .get("seq")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or_default();
            let object = event
                .as_object_mut()
                .expect("history reader returns objects");
            object.insert(
                "restore_available".to_owned(),
                json!(kind != "merge" && kind != "merge_undo" && seq > latest_merge_seq),
            );
            if kind == "merge"
                && let Some(operation) = object
                    .get("operation")
                    .and_then(serde_json::Value::as_object)
            {
                let merge_id = operation
                    .get("merge_id")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned);
                object.insert(
                    "merge_id".to_owned(),
                    merge_id
                        .clone()
                        .map(serde_json::Value::String)
                        .unwrap_or(serde_json::Value::Null),
                );
                object.insert(
                    "merge_state".to_owned(),
                    json!(
                        if merge_id.as_ref().is_some_and(|id| undone_ids.contains(id)) {
                            "undone"
                        } else {
                            "open"
                        }
                    ),
                );
            }
            if let Some(suggested_by) = object
                .get("operation")
                .and_then(serde_json::Value::as_object)
                .and_then(|op| op.get("suggested_by"))
                .filter(|v| v.is_object())
            {
                object.insert("suggested_by".to_owned(), suggested_by.clone());
            }
        }
        Ok(Some((id, items)))
    })
    .await
    {
        Ok(Ok(Some((id, items)))) => Json(json!({"entity_id":id,"items":items})).into_response(),
        Ok(Ok(None)) => refusal(
            ReasonCode::EntityNotFound,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.not.found"),
        ),
        _ => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog("journal.window.entities.response.detail.history.read.failed"),
        ),
    }
}

fn percent_decode_query_component(value: &str) -> String {
    let mut output = Vec::new();
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Some(hex) = std::str::from_utf8(&bytes[index + 1..index + 3])
                .ok()
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            output.push(hex);
            index += 3;
            continue;
        }
        output.push(if bytes[index] == b'+' {
            b' '
        } else {
            bytes[index]
        });
        index += 1;
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn parse_index_plate_query(raw: Option<&str>) -> IndexPlateQuery {
    let mut query = IndexPlateQuery::default();
    for pair in raw
        .unwrap_or_default()
        .split('&')
        .filter(|pair| !pair.is_empty())
    {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = percent_decode_query_component(key);
        let value = percent_decode_query_component(value);
        match key.as_str() {
            "entity" => query.entity = Some(value),
            "peer" => query.peer = Some(value),
            "kinds" => {
                query.kinds.extend(
                    value
                        .split(',')
                        .map(str::trim)
                        .filter(|kind| !kind.is_empty())
                        .map(str::to_owned),
                );
            }
            "facet" => query.facet = Some(value),
            "day_from" => query.day_from = Some(value),
            "day_to" => query.day_to = Some(value),
            "limit" => query.limit = Some(value),
            "offset" => query.offset = Some(value),
            "evidence_limit" => query.evidence_limit = Some(value),
            "include_principal" => query.include_principal = Some(value),
            _ => {}
        }
    }
    query
}

fn optional_query_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn include_principal_flag(value: Option<&str>) -> bool {
    matches!(
        value
            .map(str::trim)
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "true" | "1" | "yes"
    )
}

fn index_plate_edge_filters(query: &IndexPlateQuery) -> EdgeFilters {
    EdgeFilters {
        kinds: if query.kinds.is_empty() {
            None
        } else {
            Some(query.kinds.clone())
        },
        facet: optional_query_text(query.facet.as_deref()),
        day_from: optional_query_text(query.day_from.as_deref()),
        day_to: optional_query_text(query.day_to.as_deref()),
    }
}

fn required_index_plate_entity(query: &IndexPlateQuery) -> Result<String, Box<Response>> {
    optional_query_text(query.entity.as_deref()).ok_or_else(|| {
        Box::new(refusal(
            ReasonCode::MissingRequiredField,
            RefusalDetail::Catalog("journal.window.entities.response.detail.entity.is.required"),
        ))
    })
}

fn edge_query_error_response(error: EdgeQueryError) -> Response {
    match error {
        EdgeQueryError::EdgeIndexUnavailable { detail, .. } => {
            refusal(ReasonCode::EdgeIndexUnavailable, detail)
        }
        EdgeQueryError::InvalidRequestValue { detail } => {
            refusal(ReasonCode::InvalidRequestValue, detail)
        }
        EdgeQueryError::Internal { detail } => refusal(ReasonCode::EntityOperationFailed, detail),
    }
}

fn index_plate_store_error(error: solstone_core_entity::EntityStoreError) -> Response {
    match error {
        solstone_core_entity::EntityStoreError::AmbiguityInvalidRow { path, .. } => refusal(
            ReasonCode::EntityAmbiguityCorrupt,
            RefusalDetail::Formatted(
                "journal.window.entities.response.ambiguity.file.corrupt",
                vec![("file_path", path.display().to_string())],
            ),
        ),
        error => refusal(ReasonCode::EntityOperationFailed, error.to_string()),
    }
}

pub(crate) enum IndexPlateError {
    Store(solstone_core_entity::EntityStoreError),
    Facet(solstone_core_facets::FacetEntityWriteError),
    Resolution(solstone_core_entity::EntityResolutionError),
    Query(EdgeQueryError),
    InvalidRequestValue(&'static str),
    OperationFailed(String),
}

fn index_plate_error_response(error: IndexPlateError) -> Response {
    match error {
        IndexPlateError::Store(error) => index_plate_store_error(error),
        IndexPlateError::Facet(error) => {
            resolution_error_response(FacetResolutionError::Facet(error))
        }
        IndexPlateError::Resolution(error) => {
            resolution_error_response(FacetResolutionError::Resolution(error))
        }
        IndexPlateError::Query(error) => edge_query_error_response(error),
        IndexPlateError::InvalidRequestValue(detail) => {
            refusal(ReasonCode::InvalidRequestValue, detail)
        }
        IndexPlateError::OperationFailed(detail) => {
            refusal(ReasonCode::EntityOperationFailed, detail)
        }
    }
}

enum IndexPlateOutcome {
    Unresolved {
        query: String,
        candidates: Vec<Value>,
    },
    Payload(Value),
}

enum IndexPlateTarget {
    Directory(String),
    Unresolved {
        query: String,
        candidates: Vec<Value>,
    },
}

fn index_plate_entity_type(journal_root: &Path, entity_id: &str) -> Option<String> {
    if !is_safe_entity_id_component(entity_id) {
        return None;
    }
    solstone_core_entity::read_entity_identity(journal_root, entity_id)
        .ok()
        .flatten()?
        .value()
        .get("type")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

pub(crate) fn require_existing_entity_dir(
    journal_root: &Path,
    entity_dir: String,
) -> Result<String, IndexPlateError> {
    match solstone_core_entity::read_entity_identity(journal_root, &entity_dir) {
        Ok(Some(_)) => Ok(entity_dir),
        Ok(None) => Err(IndexPlateError::OperationFailed(
            "resolved entity is not a journal entity".to_owned(),
        )),
        Err(error) => Err(IndexPlateError::Store(error)),
    }
}

fn resolved_directory(
    resolution: &solstone_core_entity::EntityResolution,
    entity_dir: impl Fn(usize) -> Option<String>,
) -> Result<String, IndexPlateError> {
    resolution.entity_index.and_then(entity_dir).ok_or_else(|| {
        IndexPlateError::OperationFailed("resolved entity is not a journal entity".to_owned())
    })
}

fn resolve_index_plate_target(
    journal_root: &Path,
    query: &str,
    facet: Option<&str>,
    journal_entities: &[IndexPlateEntity],
) -> Result<IndexPlateTarget, IndexPlateError> {
    if let Some(entity_dir) = exact_journal_entity_dir(journal_entities, query) {
        return Ok(IndexPlateTarget::Directory(entity_dir));
    }
    if let Some(facet_name) = facet {
        let entities =
            load_facet_resolution_entities(journal_root, facet_name, false).map_err(|error| {
                match error {
                    FacetResolutionError::Facet(error) => IndexPlateError::Facet(error),
                    FacetResolutionError::Resolution(error) => IndexPlateError::Resolution(error),
                }
            })?;
        let resolution_entities: Vec<_> = entities
            .iter()
            .map(|entity| entity.resolution.clone())
            .collect();
        let polite_meta: Vec<_> = entities
            .iter()
            .map(|entity| identity_polite_meta(&entity.identity))
            .collect();
        let resolution = solstone_core_entity::record_entity_resolution_with_polite_meta(
            journal_root,
            query,
            &resolution_entities,
            &polite_meta,
            None,
            solstone_core_entity::NameOf::UNKNOWN,
            json!({"kind":"facet","facet":facet_name}),
            Value::Null,
            RESOLUTION_FUZZY_THRESHOLD,
            true,
        )
        .map_err(IndexPlateError::Resolution)?;
        return index_plate_target_from_resolution(query, &entities, &resolution, |entity| {
            entity.entity_dir.clone()
        });
    }
    let (resolution_entities, polite_meta) = journal_resolution_slice(journal_entities);
    let resolution = solstone_core_entity::record_entity_resolution_with_polite_meta(
        journal_root,
        query,
        &resolution_entities,
        &polite_meta,
        None,
        solstone_core_entity::NameOf::UNKNOWN,
        json!({"kind":"journal"}),
        Value::Null,
        RESOLUTION_FUZZY_THRESHOLD,
        true,
    )
    .map_err(IndexPlateError::Resolution)?;
    let views: Vec<_> = journal_entities
        .iter()
        .filter(|entity| !entity.resolution.blocked)
        .map(index_plate_entity_as_facet)
        .collect();
    index_plate_target_from_resolution(query, &views, &resolution, |entity| {
        entity.entity_dir.clone()
    })
}

fn index_plate_target_from_resolution(
    query: &str,
    entities: &[FacetResolutionEntity],
    resolution: &solstone_core_entity::EntityResolution,
    entity_dir: impl Fn(&FacetResolutionEntity) -> String,
) -> Result<IndexPlateTarget, IndexPlateError> {
    match resolution.outcome {
        solstone_core_entity::EntityResolutionOutcome::Resolved => {
            let entity_dir =
                resolved_directory(resolution, |index| entities.get(index).map(&entity_dir))?;
            Ok(IndexPlateTarget::Directory(entity_dir))
        }
        solstone_core_entity::EntityResolutionOutcome::Ambiguous => {
            Ok(IndexPlateTarget::Unresolved {
                query: query.to_owned(),
                candidates: resolution_candidate_payloads(&resolution.candidates, entities),
            })
        }
        solstone_core_entity::EntityResolutionOutcome::NoMatch => {
            Ok(IndexPlateTarget::Unresolved {
                query: query.to_owned(),
                candidates: closest_resolution_candidate_payloads(query, entities),
            })
        }
    }
}

fn payload_value<T: Serialize>(value: T) -> Result<IndexPlateOutcome, IndexPlateError> {
    serde_json::to_value(value)
        .map(IndexPlateOutcome::Payload)
        .map_err(|error| IndexPlateError::OperationFailed(error.to_string()))
}

fn network_plate_work(
    journal_root: &Path,
    query: &IndexPlateQuery,
    entity: &str,
    locale: &str,
) -> Result<IndexPlateOutcome, IndexPlateError> {
    let journal_entities =
        load_journal_resolution_entities(journal_root).map_err(IndexPlateError::Store)?;
    match resolve_index_plate_target(
        journal_root,
        entity,
        optional_query_text(query.facet.as_deref()).as_deref(),
        &journal_entities,
    )? {
        IndexPlateTarget::Unresolved { query, candidates } => {
            Ok(IndexPlateOutcome::Unresolved { query, candidates })
        }
        IndexPlateTarget::Directory(entity_dir) => {
            let entity_dir = require_existing_entity_dir(journal_root, entity_dir)?;
            let principal_id = find_journal_principal_dir(journal_root)
                .map_err(IndexPlateError::Store)?
                .map(|(entity_dir, _)| entity_dir);
            let limit = index_plate_integer(query.limit.as_deref(), "limit", 25).unwrap_or(25);
            let evidence_limit =
                index_plate_integer(query.evidence_limit.as_deref(), "evidence_limit", 5)
                    .unwrap_or(5);
            let request = NetworkRequest {
                filters: index_plate_edge_filters(query),
                include_principal: include_principal_flag(query.include_principal.as_deref()),
                limit,
                evidence_limit,
                ..NetworkRequest::default()
            };
            let response = load_entity_network(
                journal_root,
                &entity_dir,
                &request,
                principal_id.as_deref(),
                &ATTENDANCE_KINDS,
                &crate::edge_aliases(journal_root).map_err(IndexPlateError::Store)?,
            )
            .map_err(IndexPlateError::Query)?;
            let mut value = serde_json::to_value(&response)
                .map_err(|error| IndexPlateError::OperationFailed(error.to_string()))?;
            if principal_id.as_deref() == Some(entity_dir.as_str())
                && let Some(horizon) = solstone_core_facets::read_connections_horizon(journal_root)
            {
                let object = value
                    .as_object_mut()
                    .expect("NetworkResponse serializes to an object");
                object.insert("horizon_day".to_owned(), Value::String(horizon.day));
                object.insert(
                    "horizon_earlier_days".to_owned(),
                    serde_json::json!(horizon.earlier_days),
                );
                object.insert(
                    "horizon_note".to_owned(),
                    Value::String(connections_horizon_note(locale, horizon.earlier_days)),
                );
            }
            Ok(IndexPlateOutcome::Payload(value))
        }
    }
}

fn history_plate_work(
    journal_root: &Path,
    query: &IndexPlateQuery,
    entity: &str,
) -> Result<IndexPlateOutcome, IndexPlateError> {
    let journal_entities =
        load_journal_resolution_entities(journal_root).map_err(IndexPlateError::Store)?;
    let facet = optional_query_text(query.facet.as_deref());
    let entity_dir = match resolve_index_plate_target(
        journal_root,
        entity,
        facet.as_deref(),
        &journal_entities,
    )? {
        IndexPlateTarget::Unresolved { query, candidates } => {
            return Ok(IndexPlateOutcome::Unresolved { query, candidates });
        }
        IndexPlateTarget::Directory(entity_dir) => {
            require_existing_entity_dir(journal_root, entity_dir)?
        }
    };
    let peer_dir = match optional_query_text(query.peer.as_deref()) {
        Some(peer) => match resolve_index_plate_target(
            journal_root,
            &peer,
            facet.as_deref(),
            &journal_entities,
        )? {
            IndexPlateTarget::Unresolved { query, candidates } => {
                return Ok(IndexPlateOutcome::Unresolved { query, candidates });
            }
            IndexPlateTarget::Directory(peer_dir) => {
                require_existing_entity_dir(journal_root, peer_dir)?
            }
        },
        None => match find_journal_principal_dir(journal_root).map_err(IndexPlateError::Store)? {
            Some((entity_dir, _)) => entity_dir,
            None => {
                return Err(IndexPlateError::InvalidRequestValue(
                    "history requires PEER because no principal entity is configured",
                ));
            }
        },
    };
    let limit = index_plate_integer(query.limit.as_deref(), "limit", 50).unwrap_or(50);
    let offset = index_plate_integer(query.offset.as_deref(), "offset", 0).unwrap_or(0);
    let request = EdgeEvidenceRequest {
        filters: index_plate_edge_filters(query),
        limit,
        offset,
    };
    let response = load_edge_evidence(
        journal_root,
        &entity_dir,
        &peer_dir,
        &request,
        &ATTENDANCE_KINDS,
        &crate::edge_aliases(journal_root).map_err(IndexPlateError::Store)?,
    )
    .map_err(IndexPlateError::Query)?;
    payload_value(response)
}

fn overview_plate_work(
    journal_root: &Path,
    query: &IndexPlateQuery,
) -> Result<IndexPlateOutcome, IndexPlateError> {
    let limit = index_plate_integer(query.limit.as_deref(), "limit", 25).unwrap_or(25);
    let request = NetworkOverviewRequest {
        filters: index_plate_edge_filters(query),
        limit,
        reference_day: None,
    };
    let response = load_network_overview(
        journal_root,
        &request,
        &ATTENDANCE_KINDS,
        &|entity_id| index_plate_entity_type(journal_root, entity_id),
        &crate::edge_aliases(journal_root).map_err(IndexPlateError::Store)?,
    )
    .map_err(IndexPlateError::Query)?;
    payload_value(response)
}

fn index_plate_outcome_response(outcome: IndexPlateOutcome) -> Response {
    match outcome {
        IndexPlateOutcome::Unresolved { query, candidates } => Json(json!({
            "resolved": Value::Null,
            "query": query,
            "candidates": candidates,
        }))
        .into_response(),
        IndexPlateOutcome::Payload(value) => Json(value).into_response(),
    }
}

async fn finish_index_plate(
    work: impl std::future::Future<
        Output = Result<Result<IndexPlateOutcome, IndexPlateError>, tokio::task::JoinError>,
    >,
) -> Response {
    match work.await {
        Ok(Ok(outcome)) => index_plate_outcome_response(outcome),
        Ok(Err(error)) => index_plate_error_response(error),
        Err(_) => refusal(
            ReasonCode::EntityOperationFailed,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.index.plate.task.failed",
            ),
        ),
    }
}

fn index_plate_integer(
    value: Option<&str>,
    name: &str,
    default: i64,
) -> Result<i64, Box<Response>> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value.parse::<i64>().map_err(|_| {
            Box::new(refusal(
                ReasonCode::InvalidRequestValue,
                RefusalDetail::Formatted(
                    "journal.window.entities.response.query.integer.required",
                    vec![("parameter_name", name.to_string())],
                ),
            ))
        }),
        None => Ok(default),
    }
}

fn parse_network_bound(
    value: Option<&str>,
    name: &str,
    default: i64,
    max: i64,
) -> Result<i64, Box<Response>> {
    let trimmed = match value.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => value,
        None => return Ok(default),
    };
    let digits_part = trimmed
        .strip_prefix('+')
        .or_else(|| trimmed.strip_prefix('-'))
        .unwrap_or(trimmed);
    if digits_part.is_empty() || !digits_part.chars().all(|c| c.is_ascii_digit()) {
        return Err(Box::new(refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.query.integer.required",
                vec![("parameter_name", name.to_string())],
            ),
        )));
    }
    match trimmed.parse::<i64>() {
        Ok(parsed) if (0..=max).contains(&parsed) => Ok(parsed),
        _ => Err(Box::new(refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Formatted(
                "journal.window.entities.response.query.integer.bounded",
                vec![
                    ("parameter_name", name.to_owned()),
                    ("maximum", max.to_string()),
                ],
            ),
        ))),
    }
}

fn validate_index_plate_pagination(
    route: IndexPlateRoute,
    query: &IndexPlateQuery,
) -> Result<(), Box<Response>> {
    match route {
        IndexPlateRoute::Network => {
            let _limit = parse_network_bound(
                query.limit.as_deref(),
                "limit",
                25,
                NETWORK_NEIGHBOR_LIMIT_MAX,
            )?;
            let _evidence_limit = parse_network_bound(
                query.evidence_limit.as_deref(),
                "evidence_limit",
                5,
                NETWORK_EVIDENCE_LIMIT_MAX,
            )?;
        }
        IndexPlateRoute::History => {
            let _limit = index_plate_integer(query.limit.as_deref(), "limit", 50)?;
            let _offset = index_plate_integer(query.offset.as_deref(), "offset", 0)?;
        }
        IndexPlateRoute::Overview => {
            let _limit = index_plate_integer(query.limit.as_deref(), "limit", 25)?;
        }
    }
    Ok(())
}

fn normalize_entity_search_value(value: Option<String>) -> Option<String> {
    value.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    })
}

fn parse_entity_search_query(
    query: EntitySearchQuery,
) -> Result<EntitySearchParams, Box<Response>> {
    let since = normalize_entity_search_value(query.since);
    if since
        .as_deref()
        .is_some_and(|day| !is_entity_search_day(day))
    {
        return Err(Box::new(refusal(
            ReasonCode::InvalidRequestValue,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day",
            ),
        )));
    }
    let limit = query
        .limit
        .as_deref()
        .and_then(|value| value.trim().parse::<i64>().ok())
        .unwrap_or(20);
    Ok(EntitySearchParams {
        query: normalize_entity_search_value(query.query),
        entity_type: normalize_entity_search_value(query.entity_type),
        facet: normalize_entity_search_value(query.facet).map(|facet| facet.to_lowercase()),
        since,
        limit: usize::try_from(limit).unwrap_or_default(),
    })
}

fn entity_search_index_access_failure(error: IndexAccessError) -> EntitySearchFailure {
    match error {
        IndexAccessError::Locked { .. } => EntitySearchFailure::IndexBusy,
        IndexAccessError::Absent { .. }
        | IndexAccessError::Unreadable { .. }
        | IndexAccessError::Empty { .. }
        | IndexAccessError::ConnectionCorpusRefusal(_) => EntitySearchFailure::IndexUnavailable,
    }
}

fn entity_search_degradation_failure(
    degraded: Option<&IndexDegraded>,
) -> Result<(), EntitySearchFailure> {
    match degraded {
        Some(IndexDegraded::Building { .. }) => Err(EntitySearchFailure::IndexBusy),
        Some(IndexDegraded::Unknown) => Err(EntitySearchFailure::IndexStale),
        None => Ok(()),
    }
}

fn entity_search_failure_response(failure: EntitySearchFailure) -> Response {
    match failure {
        EntitySearchFailure::ActivityUnavailable => refusal(
            ReasonCode::EntitySearchActivityUnavailable,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.detected.entity.activity.is.unavailable",
            ),
        ),
        EntitySearchFailure::IndexBusy => refusal(
            ReasonCode::EntitySearchIndexBusy,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.search.index.is.busy",
            ),
        ),
        EntitySearchFailure::IndexStale => refusal(
            ReasonCode::EntitySearchIndexStale,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.search.index.is.stale",
            ),
        ),
        EntitySearchFailure::IndexUnavailable => refusal(
            ReasonCode::EntitySearchIndexUnavailable,
            RefusalDetail::Catalog(
                "journal.window.entities.response.detail.entity.search.index.is.unavailable",
            ),
        ),
    }
}

pub(crate) fn eligible_entity_records(
    root: &Path,
    records: Vec<Value>,
) -> Result<Vec<Value>, EntitySearchFailure> {
    let facets = solstone_core_facets::list_facet_directories(root)
        .map_err(|_| EntitySearchFailure::IndexStale)?;
    let mut truthy_detached = HashSet::new();
    if !facets.is_empty() {
        let resolved = solstone_core_entity::read_identity_map(root)
            .map_err(|_| EntitySearchFailure::IndexStale)?
            .resolved;
        for facet in facets {
            for entity in
                solstone_core_facets::list_scoped_facet_entities_tolerant_with_resolved_ids(
                    root, &facet, true, true, &resolved,
                )
                .map_err(|_| EntitySearchFailure::IndexStale)?
            {
                if json_truthy(entity.relationship.get("detached")) {
                    truthy_detached.insert((entity.entity_dir, facet.clone()));
                }
            }
        }
    }

    Ok(records
        .into_iter()
        .filter(|record| !json_truthy(record.get("blocked")))
        .map(|mut record| {
            let entity_id = entity_record_id(&record).unwrap_or_default().to_owned();
            if let Some(facets) = record.get_mut("facets").and_then(Value::as_array_mut) {
                facets.retain(|facet| {
                    let name = facet
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    !json_truthy(facet.get("detached"))
                        && !truthy_detached.contains(&(entity_id.clone(), name.to_owned()))
                });
            }
            record
        })
        .collect())
}

fn entity_record_id(record: &Value) -> Option<&str> {
    record
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
}

fn entity_search_records_for_request(records: &[Value], params: &EntitySearchParams) -> Vec<Value> {
    records
        .iter()
        .filter(|record| {
            params.entity_type.as_deref().is_none_or(|entity_type| {
                use solstone_core_entity_matching::canonical_entity_type;
                let stored = record.get("type").and_then(Value::as_str);
                canonical_entity_type(stored)
                    .eq_ignore_ascii_case(canonical_entity_type(Some(entity_type)))
            })
        })
        .filter_map(|record| {
            let mut record = record.clone();
            if let Some(facet) = params.facet.as_deref() {
                let facets = record.get_mut("facets").and_then(Value::as_array_mut)?;
                facets.retain(|item| {
                    item.get("name")
                        .and_then(Value::as_str)
                        .is_some_and(|name| name.eq_ignore_ascii_case(facet))
                });
                if facets.is_empty() {
                    return None;
                }
            }
            Some(record)
        })
        .collect()
}

fn entity_name_candidates(
    records: &[Value],
) -> (Vec<EntityNameCandidate>, Vec<PoliteCandidateMeta>) {
    records
        .iter()
        .filter_map(|record| {
            let id = entity_record_id(record)?.to_owned();
            let name = record.get("name").and_then(Value::as_str)?.to_owned();
            let candidate = EntityNameCandidate {
                id: Some(id),
                name,
                aka: record
                    .get("aka")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default(),
                emails: Vec::new(),
            };
            let meta = identity_polite_meta(record);
            Some((candidate, meta))
        })
        .unzip()
}

fn resolve_detected_entity_name(
    name: &str,
    entity_type: &str,
    candidates: &[EntityNameCandidate],
    matcher: &NameMatcher,
) -> Option<String> {
    let asked = solstone_core_entity::NameOf::typed(Some(entity_type));
    match matcher.find_detailed_for(name, RESOLUTION_FUZZY_THRESHOLD, asked) {
        EntityNameMatchOutcome::Matched {
            candidate_index, ..
        } => candidates.get(candidate_index)?.id.clone(),
        EntityNameMatchOutcome::Ambiguous { .. } | EntityNameMatchOutcome::NoMatch => None,
    }
}

fn entity_ids_detected_since(
    root: &Path,
    since: &str,
    facet: Option<&str>,
    candidates: &[EntityNameCandidate],
    matcher: &NameMatcher,
) -> Result<HashSet<String>, EntitySearchFailure> {
    solstone_core_facets::iter_detected_entity_names_and_types_since_strict(root, since, facet)
        .map_err(|_| EntitySearchFailure::ActivityUnavailable)
        .map(|detections| {
            detections
                .into_iter()
                .filter_map(|(name, entity_type, _, _)| {
                    resolve_detected_entity_name(&name, &entity_type, candidates, matcher)
                })
                .collect()
        })
}

fn is_entity_search_day(value: &str) -> bool {
    solstone_core_time::parse_day(value).is_some()
}

fn detected_hit_entity_id(
    root: &Path,
    hit: &SearchHit,
    names_by_day: &mut HashMap<(String, String), Vec<(String, String)>>,
    candidates: &[EntityNameCandidate],
    matcher: &NameMatcher,
) -> Result<Option<String>, EntitySearchFailure> {
    let facet = &hit.metadata.facet;
    let day = &hit.metadata.day;
    let Some(index) = usize::try_from(hit.metadata.idx).ok() else {
        return Err(EntitySearchFailure::IndexStale);
    };
    if facet.is_empty() || !is_entity_search_day(day) {
        return Err(EntitySearchFailure::IndexStale);
    }
    let expected_path = format!("facets/{facet}/entities/{day}.jsonl");
    if hit.metadata.path != expected_path {
        return Err(EntitySearchFailure::IndexStale);
    }
    let key = (facet.clone(), day.clone());
    if !names_by_day.contains_key(&key) {
        let names =
            solstone_core_facets::read_detected_entity_names_and_types_strict(root, facet, day)
                .map_err(|_| EntitySearchFailure::ActivityUnavailable)?;
        names_by_day.insert(key.clone(), names);
    }
    let (name, entity_type) = names_by_day
        .get(&key)
        .and_then(|names| names.get(index))
        .ok_or(EntitySearchFailure::IndexStale)?;
    Ok(resolve_detected_entity_name(
        name,
        entity_type,
        candidates,
        matcher,
    ))
}

fn entity_search_item(record: &Value) -> Value {
    let facets = record
        .get("facets")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let description = facets
        .first()
        .and_then(|facet| facet.get("description"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let facet_names: Vec<_> = facets
        .iter()
        .filter_map(|facet| facet.get("name").and_then(Value::as_str))
        .collect();
    let mut item = json!({
        "entity_id": entity_record_id(record).unwrap_or_default(),
        "name": record.get("name").and_then(Value::as_str).unwrap_or_default(),
        "type": record.get("type").and_then(Value::as_str).unwrap_or_default(),
        "description": description,
        "has_photo": record.get("has_photo").cloned().unwrap_or(Value::Bool(false)),
        "facets": facet_names,
    });
    if let Some(label) = record.get("label") {
        item["label"] = label.clone();
    }
    item
}

/// The entities whose label holds `query`, compared as the Entities page's
/// filter does: the ones it is the whole label of, then the rest, each by name.
fn entities_labeled(records: &HashMap<String, Value>, query: &str) -> [Vec<String>; 2] {
    let needle = name_filter_key(query);
    let mut found = [Vec::new(), Vec::new()];
    for (id, record) in records {
        let Some(label) = record.get("label").and_then(Value::as_str) else {
            continue;
        };
        let label = name_filter_key(label);
        if label.contains(&needle) {
            let name = record.get("name").and_then(Value::as_str).unwrap_or("");
            found[usize::from(label != needle)].push((name.to_lowercase(), id.clone()));
        }
    }
    found.map(|mut entities| {
        entities.sort();
        entities.into_iter().map(|(_, id)| id).collect()
    })
}

fn entity_search_work(
    root: &Path,
    params: &EntitySearchParams,
) -> Result<Value, EntitySearchFailure> {
    entity_search_work_at(root, params, Timestamp::now())
}

pub(crate) fn entity_search_work_at(
    root: &Path,
    params: &EntitySearchParams,
    now: Timestamp,
) -> Result<Value, EntitySearchFailure> {
    let coverage_response =
        coverage(root, QueryBoundary::Owner).map_err(entity_search_index_access_failure)?;
    entity_search_degradation_failure(coverage_response.degraded.as_ref())?;

    let assembled =
        assemble_journal_entity_records(root).map_err(|_| EntitySearchFailure::IndexStale)?;
    let owner_names = solstone_core_entity::journal_identity_names(root);
    let assembled_entities: Vec<solstone_core_entity::JournalEntity> = assembled
        .iter()
        .map(|record| solstone_core_entity::JournalEntity {
            id: entity_record_id(record).unwrap_or_default().to_owned(),
            value: record.clone(),
        })
        .collect();
    let journal_guards = solstone_core_entity::polite_guards_from_entities(
        &assembled_entities,
        owner_names.iter().map(String::as_str),
    );
    let eligible = eligible_entity_records(root, assembled)?;
    let eligible_ids: BTreeSet<_> = eligible
        .iter()
        .filter_map(entity_record_id)
        .map(str::to_owned)
        .collect();
    let indexed_ids = indexed_entity_ids(root, QueryBoundary::Owner)
        .map_err(entity_search_index_access_failure)?;
    if indexed_ids != eligible_ids {
        return Err(EntitySearchFailure::IndexStale);
    }

    let (candidates, polite_meta) = entity_name_candidates(&eligible);
    let candidate_matcher =
        NameMatcher::with_explicit_polite_guards(&candidates, &polite_meta, journal_guards);
    let requested_records = entity_search_records_for_request(&eligible, params);
    let requested_by_id: HashMap<_, _> = requested_records
        .into_iter()
        .filter_map(|record| {
            let id = entity_record_id(&record)?.to_owned();
            Some((id, record))
        })
        .collect();

    let today = now
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
        .date();
    let (entity_hits, detected_hits) = if let Some(query) = params.query.as_deref() {
        let mut entity_request = SearchRequest::new(query, Order::Relevance);
        entity_request.limit = usize::MAX;
        entity_request.agent = Some("entity".to_owned());
        entity_request.facet = params.facet.clone();
        let entity_response = search(root, OwnerBoundary, &entity_request, today)
            .map_err(entity_search_index_access_failure)?;
        entity_search_degradation_failure(entity_response.degraded.as_ref())?;

        let mut detected_request = SearchRequest::new(query, Order::Relevance);
        detected_request.limit = usize::MAX;
        detected_request.agent = Some("entity:detected".to_owned());
        detected_request.facet = params.facet.clone();
        detected_request.day_from = params.since.clone();
        let detected_response = search(root, OwnerBoundary, &detected_request, today)
            .map_err(entity_search_index_access_failure)?;
        entity_search_degradation_failure(detected_response.degraded.as_ref())?;
        (entity_response.results, detected_response.results)
    } else {
        (Vec::new(), Vec::new())
    };

    let since_ids = params
        .since
        .as_deref()
        .map(|since| {
            entity_ids_detected_since(
                root,
                since,
                params.facet.as_deref(),
                &candidates,
                &candidate_matcher,
            )
        })
        .transpose()?;

    let mut records: Vec<Value> = if let Some(query) = params.query.as_deref() {
        let mut hits: Vec<_> = entity_hits
            .into_iter()
            .map(|hit| (0_u8, hit))
            .chain(detected_hits.into_iter().map(|hit| (1_u8, hit)))
            .collect();
        hits.sort_by(|(left_priority, left), (right_priority, right)| {
            left.score
                .total_cmp(&right.score)
                .then_with(|| left_priority.cmp(right_priority))
                .then_with(|| left.metadata.path.cmp(&right.metadata.path))
                .then_with(|| left.metadata.idx.cmp(&right.metadata.idx))
        });

        // The index doesn't hold labels.
        let [labeled_so, label_includes] = entities_labeled(&requested_by_id, query);
        let mut names_by_day = HashMap::new();
        let mut found = labeled_so;
        for (priority, hit) in hits {
            let entity_id = if priority == 0 {
                hit.metadata
                    .path
                    .strip_prefix("entity_search:")
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned)
                    .ok_or(EntitySearchFailure::IndexStale)?
            } else {
                let Some(entity_id) = detected_hit_entity_id(
                    root,
                    &hit,
                    &mut names_by_day,
                    &candidates,
                    &candidate_matcher,
                )?
                else {
                    continue;
                };
                entity_id
            };
            found.push(entity_id);
        }
        found.extend(label_includes);
        let mut seen = HashSet::new();
        found
            .into_iter()
            .filter(|id| since_ids.as_ref().is_none_or(|ids| ids.contains(id)))
            .filter(|id| seen.insert(id.clone()))
            .filter_map(|id| requested_by_id.get(&id).cloned())
            .collect()
    } else {
        requested_by_id
            .into_values()
            .filter(|record| {
                since_ids
                    .as_ref()
                    .is_none_or(|ids| entity_record_id(record).is_some_and(|id| ids.contains(id)))
            })
            .collect()
    };

    if params.query.is_none() {
        records.sort_by(|left, right| {
            left.get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_lowercase()
                .cmp(
                    &right
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_lowercase(),
                )
                .then_with(|| entity_record_id(left).cmp(&entity_record_id(right)))
        });
    }
    records.truncate(params.limit);
    Ok(json!({
        "items": records.iter().map(entity_search_item).collect::<Vec<_>>(),
    }))
}

async fn index_plate_network(
    Extension(basis): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RawQuery(raw): RawQuery,
    locale: Option<Extension<ResponseLocale>>,
) -> Response {
    if let Some(response) = admitted(&basis) {
        return response;
    }
    let query = parse_index_plate_query(raw.as_deref());
    if let Err(response) = validate_index_plate_pagination(IndexPlateRoute::Network, &query) {
        return *response;
    }
    let entity = match required_index_plate_entity(&query) {
        Ok(entity) => entity,
        Err(response) => return *response,
    };
    let locale = response_locale(locale);
    finish_index_plate(solstone_core_serving::seam::run_blocking(move || {
        network_plate_work(&root, &query, &entity, locale)
    }))
    .await
}

async fn index_plate_history(
    Extension(basis): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RawQuery(raw): RawQuery,
) -> Response {
    if let Some(response) = admitted(&basis) {
        return response;
    }
    let query = parse_index_plate_query(raw.as_deref());
    if let Err(response) = validate_index_plate_pagination(IndexPlateRoute::History, &query) {
        return *response;
    }
    let entity = match required_index_plate_entity(&query) {
        Ok(entity) => entity,
        Err(response) => return *response,
    };
    finish_index_plate(solstone_core_serving::seam::run_blocking(move || {
        history_plate_work(&root, &query, &entity)
    }))
    .await
}

async fn index_plate_overview(
    Extension(basis): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    RawQuery(raw): RawQuery,
) -> Response {
    if let Some(response) = admitted(&basis) {
        return response;
    }
    let query = parse_index_plate_query(raw.as_deref());
    if let Err(response) = validate_index_plate_pagination(IndexPlateRoute::Overview, &query) {
        return *response;
    }
    finish_index_plate(solstone_core_serving::seam::run_blocking(move || {
        overview_plate_work(&root, &query)
    }))
    .await
}

async fn index_plate_search(
    Extension(basis): Extension<AccessBasis>,
    State(root): State<Arc<RouterState>>,
    Query(query): Query<EntitySearchQuery>,
) -> Response {
    if let Some(response) = admitted(&basis) {
        return response;
    }
    let params = match parse_entity_search_query(query) {
        Ok(params) => params,
        Err(response) => return *response,
    };
    match solstone_core_serving::seam::run_blocking(move || entity_search_work(&root, &params))
        .await
    {
        Ok(Ok(body)) => Json(body).into_response(),
        Ok(Err(failure)) => entity_search_failure_response(failure),
        Err(_) => entity_search_failure_response(EntitySearchFailure::IndexUnavailable),
    }
}

#[cfg(test)]
mod access_tests {
    use super::admitted;
    use solstone_core_convey_http::identity::{AccessBasis, Carrier};

    #[test]
    fn entity_admission_accepts_localhost_and_refuses_pairing_peers() {
        assert!(admitted(&AccessBasis::Localhost).is_none());
        assert!(
            admitted(&AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            })
            .is_some()
        );
    }
}

#[cfg(test)]
mod entity_search_type_tests {
    use super::*;

    #[test]
    fn entity_search_by_type_finds_older_entries() {
        let records = [
            json!({"entity_id": "acme", "name": "Acme", "type": "Organization"}),
            json!({"entity_id": "blue", "name": "Blue", "type": "Company"}),
            json!({"entity_id": "ada", "name": "Ada"}),
            json!({"entity_id": "bo", "name": "Bo", "type": ""}),
            json!({"entity_id": "cy", "name": "Cy", "type": "person"}),
            json!({"entity_id": "solder", "name": "Solder", "type": "Tool"}),
        ];
        for (asked, found) in [
            ("Company", &["acme", "blue"][..]),
            ("organization", &["acme", "blue"][..]),
            ("Person", &["ada", "bo", "cy"][..]),
            ("tool", &["solder"][..]),
        ] {
            let params = EntitySearchParams {
                query: None,
                entity_type: Some(asked.to_owned()),
                facet: None,
                since: None,
                limit: 20,
            };
            let ids: Vec<_> = entity_search_records_for_request(&records, &params)
                .iter()
                .map(|record| record["entity_id"].as_str().unwrap().to_owned())
                .collect();
            assert_eq!(ids, found, "{asked}");
        }
    }
}
