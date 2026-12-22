// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Who the pages that show a recording's lines can name them as.

use std::path::Path;

use serde_json::Value;
use solstone_core_entity::{JournalEntity, is_admissible_person};
use solstone_core_transcripts::VoiceNames;

use crate::owner_admission::{OwnerAdmission, admitted_owner_among};
use crate::owner_centroid::owner_voice_confirmed_in;

/// The names a page asks [`VoiceNames::named_id`] with, from its own read of
/// the journal's live entities, each with the folder that holds it.
///
/// A page shows everyone's lines, so it differs from a reader that speaks for
/// the owner in two ways. A journal with no single admitted owner still names
/// other people: `principal` is then empty, which no row can match, and no
/// owner's voice is confirmed. A person with no name is named by their id.
pub fn page_voice_names(journal: &Path, live: &[(String, JournalEntity)]) -> VoiceNames {
    let owner = match admitted_owner_among(live.iter().map(|(_, entity)| entity)) {
        OwnerAdmission::Admitted(id) => Some(id),
        OwnerAdmission::Invalid => None,
    };
    let owner_voice_confirmed = live
        .iter()
        .find(|(_, entity)| owner.as_ref() == Some(&entity.id))
        .is_some_and(|(folder, _)| owner_voice_confirmed_in(journal, folder));
    let people = live
        .iter()
        .map(|(_, entity)| entity)
        .filter(|entity| {
            is_admissible_person(entity) && owner.as_deref() != Some(entity.id.as_str())
        })
        .map(|entity| {
            let name = entity.value.get("name").and_then(Value::as_str);
            (entity.id.clone(), name.unwrap_or(&entity.id).to_owned())
        })
        .collect();
    VoiceNames {
        principal: owner.unwrap_or_default(),
        owner_voice_confirmed,
        people,
        owner_name: None,
    }
}
