// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub mod describe;
pub mod detection;
pub mod duplicates;
pub mod labels;
pub mod observer;
pub mod review;
pub mod suggest;

use std::path::Path;

use serde_json::Value;
use solstone_core_entity::hidden_names::{HiddenKeys, facet_hidden_keys};
use solstone_core_entity::{IdentityObservation, observe_entity_identity};

/// Who a facet's own pages may link to. Someone the owner blocked, deleted or hid
/// there is never linked, and nobody is while that can't be read.
pub(crate) struct Linkable<'a> {
    journal: &'a Path,
    hidden: Option<HiddenKeys>,
}

impl<'a> Linkable<'a> {
    pub(crate) fn in_facet(journal: &'a Path, facet: &str) -> Self {
        let hidden = facet_hidden_keys(journal, facet)
            .inspect_err(|error| {
                log::warn!("nobody is linked in {facet}: what is hidden can't be read: {error}");
            })
            .ok();
        Self { journal, hidden }
    }

    /// Whether the live entity `identity` may be linked.
    pub(crate) fn saved(&self, id: &str, identity: &Value) -> bool {
        let text = |field: &str| identity.get(field).and_then(Value::as_str);
        let kind = text("type");
        self.hidden.as_ref().is_some_and(|hidden| {
            !solstone_core_entity::entity_is_hidden(identity)
                && !hidden.is_hidden_as_written(id, kind)
                && !hidden.is_hidden_as_written(text("name").unwrap_or_default(), kind)
        })
    }

    /// Whether what `name` resolved to may be linked: a live entity, or one the day
    /// detected that isn't saved.
    pub(crate) fn named(&self, id: &str, name: &str) -> bool {
        if !self
            .hidden
            .as_ref()
            .is_some_and(|hidden| !hidden.is_hidden(name))
        {
            return false;
        }
        match observe_entity_identity(self.journal, id) {
            Ok(IdentityObservation::Present(identity)) => self.saved(id, identity.value()),
            Ok(IdentityObservation::Absent) => matches!(
                solstone_core_entity::retired_state(self.journal, id),
                Ok(None)
            ),
            // Whether the owner blocked them can't be told.
            Ok(IdentityObservation::Malformed(_) | IdentityObservation::Unreadable(_)) | Err(_) => {
                false
            }
        }
    }
}

/// Entity outcome files carry source English for direct readers.
fn outcome_error<const N: usize>(id: &str, args: [(&str, &dyn std::fmt::Display); N]) -> String {
    solstone_core_cli_copy::display_for(solstone_core_cli_copy::ENGLISH, id, args)
}
