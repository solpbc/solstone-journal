// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Endpoint-independent profile response composition.

use std::path::Path;

use jiff::ZonedDateTime;
use solstone_core_entity::{ChosenEntity, EntityLifecycleError, read_identity_map};

use crate::cadence::{compute_cadence, last_spoke_or_met, list_active_entity_ids};
use crate::error::{ProfileError, ProfileResult};
use crate::relationships::{
    description_for, detached_facets, load_facet_descriptions, selected_facets,
};
use crate::resolution::resolve_target;
use crate::types::{Cadence, Profile, ProfileBrief};

pub(crate) fn full(
    journal_root: &Path,
    name: &str,
    facets: Option<&[String]>,
    include_mentions: bool,
    now: &ZonedDateTime,
) -> ProfileResult<Option<Profile>> {
    let Some(target) = resolve_target(journal_root, name)? else {
        return Ok(None);
    };
    let descriptions = load_facet_descriptions(journal_root, &target)?;
    let (cadence, sources) =
        compute_cadence(journal_root, &target.entity_id, include_mentions, now)?;

    Ok(Some(Profile {
        entity_id: target.entity_id,
        name: target.name,
        r#type: target.r#type,
        aka: target.aka,
        is_self: target.is_self,
        blocked: target.blocked,
        facets: selected_facets(&descriptions, facets),
        detached_facets: detached_facets(&descriptions),
        description: description_for(&descriptions, facets),
        cadence,
        sources,
        generated_at: now.timestamp().as_millisecond(),
    }))
}

pub(crate) fn brief(
    journal_root: &Path,
    name: &str,
    now: &ZonedDateTime,
) -> ProfileResult<Option<ProfileBrief>> {
    let Some(target) = resolve_target(journal_root, name)? else {
        return Ok(None);
    };
    let descriptions = load_facet_descriptions(journal_root, &target)?;
    let (cadence, _) = compute_cadence(journal_root, &target.entity_id, false, now)?;

    Ok(Some(ProfileBrief {
        entity_id: target.entity_id,
        name: target.name,
        r#type: target.r#type,
        blocked: target.blocked,
        description: description_for(&descriptions, None),
        last_seen: cadence.last_seen,
    }))
}

pub(crate) fn cadence(
    journal_root: &Path,
    name: &str,
    include_mentions: bool,
    now: &ZonedDateTime,
) -> ProfileResult<Option<Cadence>> {
    let Some(target) = resolve_target(journal_root, name)? else {
        return Ok(None);
    };
    compute_cadence(journal_root, &target.entity_id, include_mentions, now)
        .map(|(cadence, _)| Some(cadence))
}

/// Cadence for the journal entity with exactly this id. The entities view
/// asks about the entity it is showing, so no name match may stand in for it.
/// It shows `last_seen` as the last day they spoke or met, so here that day is
/// looked for past the cadence window, and in the recordings of their voice.
pub(crate) fn cadence_by_id(
    journal_root: &Path,
    entity: ChosenEntity<'_>,
    now: &ZonedDateTime,
) -> ProfileResult<Option<Cadence>> {
    let entity_id = entity.id;
    let map = read_identity_map(journal_root).map_err(ProfileError::internal)?;
    match entity.dir_in(journal_root, &map.resolved) {
        Ok(_) => {}
        Err(
            EntityLifecycleError::EntityNotFound { .. }
            | EntityLifecycleError::EntityChanged { .. },
        ) => return Ok(None),
        Err(error) => return Err(ProfileError::internal(error)),
    }
    let (mut cadence, _) = compute_cadence(journal_root, entity_id, false, now)?;
    cadence.last_seen = last_spoke_or_met(journal_root, entity_id, cadence.last_seen, now)?;
    Ok(Some(cadence))
}

pub(crate) fn list_active(
    journal_root: &Path,
    window_days: i64,
    now: &ZonedDateTime,
) -> ProfileResult<Vec<String>> {
    list_active_entity_ids(journal_root, window_days, now)
}
