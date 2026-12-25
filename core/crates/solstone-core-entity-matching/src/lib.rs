// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

mod batch;
mod exclusion;
mod matcher;
mod normalize;
mod slug;

pub use batch::{build_name_resolution_map, find_entity_by_email, is_name_variant_match};
pub use exclusion::{ExclusionKeys, NameProbe};
pub use matcher::{
    ConfidentMatcher, EntityNameCandidate, EntityNameMatch, EntityNameMatchOutcome, MatchTier,
    NameMatcher, char_len, find_matching_entity, find_matching_entity_detailed, first_word_match,
    prefix_token_match, single_token_first_word_match, token_sort, token_sort_ratio,
    token_subset_match,
};
pub use normalize::{
    matchable_resolution_query, name_filter_key, name_spelling_key, normalize_resolution_query,
    person_name_parts,
};
pub use slug::{MAX_ENTITY_SLUG_LENGTH, entity_slug, html_entity};
