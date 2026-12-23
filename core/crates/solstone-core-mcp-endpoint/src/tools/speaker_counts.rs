// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::Path;

use serde_json::json;
use solstone_core_indexer_query::AdmittedCategory;
use solstone_core_indexer_store::classification::FacetDeclarationSet;
use solstone_core_journal_io::paths::day_dirs;
use solstone_core_transcripts::{SegmentTranscriptReadError, read_spoken_segment_lines};

use super::{ToolError, transcripts::ValidatedListTranscripts};
use crate::dispatch::{
    DispatchError, Prepared, available_facets, entity_name, owner_today_day_key,
    read_scoped_entities_resolved, segment_boundary,
};
use crate::permissions::ConnectionReadSnapshot;
use crate::possible_names::ConnectionPossibleNames;
use crate::segment_span::day_segments;

const MAX_SPEAKERS: usize = 200;

pub(crate) fn visible_people(
    root: &Path,
    snapshot: &ConnectionReadSnapshot,
    facet: Option<&str>,
) -> Result<BTreeMap<String, String>, DispatchError> {
    let mut names = BTreeMap::new();
    if snapshot.categories.contains(&AdmittedCategory::Entities) {
        let identities = solstone_core_facets::read_identity_map(root)
            .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
        for (id, dir, _) in available_facets(root, snapshot)? {
            if facet.is_some_and(|wanted| wanted != id) {
                continue;
            }
            for person in read_scoped_entities_resolved(root, &dir, &identities)? {
                if person.identity["type"]
                    .as_str()
                    .is_none_or(|kind| kind.eq_ignore_ascii_case("person"))
                {
                    names.insert(person.entity_id, entity_name(&person.identity));
                }
            }
        }
    }
    Ok(names)
}

pub(crate) fn read(
    root: &Path,
    snapshot: &ConnectionReadSnapshot,
    request: &ValidatedListTranscripts,
) -> Result<Prepared, DispatchError> {
    let facet = request.facet_id.as_deref();
    let from = request
        .day
        .as_ref()
        .or(request.day_from.as_ref())
        .ok_or(DispatchError::InvalidInput)?;
    let to = request
        .day
        .as_ref()
        .or(request.day_to.as_ref())
        .ok_or(DispatchError::InvalidInput)?;
    let today = owner_today_day_key(root);
    let speakers = solstone_core_talent_runtime::agent_speakers(root);
    let names = visible_people(root, snapshot, facet)?;
    let possible_names = ConnectionPossibleNames::new(root, snapshot);
    let hides = crate::body_source::BodyHides::read(root);
    let declarations = FacetDeclarationSet::from_journal(root)
        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    let boundary = segment_boundary(snapshot, facet)
        .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
    let mut days: Vec<_> = day_dirs(root)
        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?
        .into_keys()
        .filter(|day| day >= from && day <= to && day <= &today)
        .collect();
    days.sort_unstable();
    let mut counts = BTreeMap::<String, usize>::new();
    let mut owner_lines = 0;
    let mut unattributed_lines = 0;
    let mut unreadable_segments = 0;
    let mut targets = Vec::new();
    for day in &days {
        let (segments, unread) = day_segments(root, snapshot, day, None, None, None)?;
        unreadable_segments += unread;
        for item in segments {
            let released = || {
                crate::source_release::check_segment_transcript_release(
                    root,
                    day,
                    &item.stream,
                    &item.name,
                )
            };
            if crate::may_see::segment_shown_within(
                root,
                &boundary,
                &declarations,
                &hides,
                day,
                &item.stream,
                &item.name,
                &item.segment,
            )
            .is_none()
                || !released()
            {
                continue;
            }
            let spoken = read_spoken_segment_lines(
                &item.segment,
                speakers.as_ref(),
                possible_names.labels(item.segment.path()).as_ref(),
                Some(&snapshot.categories),
            );
            if !released() {
                continue;
            }
            let spoken = match spoken {
                Ok(spoken) => spoken,
                Err(SegmentTranscriptReadError::NoPermittedFiles) => continue,
                // Only label a failure as speech when the source can be classified.
                // A damaged inventory cannot establish a complete count of any kind.
                Err(_)
                    if !solstone_core_transcripts::segment_has_spoken_transcript_files(
                        &item.segment,
                        &snapshot.categories,
                    ) =>
                {
                    return Err(DispatchError::Tool(ToolError::FileUnreadable));
                }
                Err(_) => {
                    unreadable_segments += 1;
                    continue;
                }
            };
            for line in spoken.lines {
                if line.is_owner {
                    owner_lines += 1;
                } else if let Some(id) = line.speaker_entity_id.filter(|id| names.contains_key(id))
                {
                    *counts.entry(id).or_default() += 1;
                } else {
                    unattributed_lines += 1;
                }
            }
            targets.push(format!("{day}/{}/{}", item.stream, item.name));
        }
    }
    let total_lines = owner_lines + unattributed_lines + counts.values().sum::<usize>();
    let mut ranked: Vec<_> = counts.into_iter().collect();
    ranked.sort_by(|(a, ac), (b, bc)| (Reverse(ac), a).cmp(&(Reverse(bc), b)));
    let speakers_total = ranked.len();
    let mut rows = Vec::new();
    let mut remaining = 96 * 1024 - 2;
    for (id, lines) in ranked.into_iter().take(MAX_SPEAKERS) {
        let row = json!({"id":id,"name":names[&id],"lines":lines});
        if !super::take_json_row(&row, &mut remaining) {
            break;
        }
        rows.push(row);
    }
    Ok(Prepared::new(
        json!({"speakers":rows,"speakers_total":speakers_total,"truncated":rows.len() < speakers_total,"total_lines":total_lines,"owner_lines":owner_lines,"unattributed_lines":unattributed_lines,"unreadable_segments":unreadable_segments}),
        total_lines,
        targets,
    ))
}
