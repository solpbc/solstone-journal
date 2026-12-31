// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(test)]
mod apart_tests;
mod batch;
mod exclusion;
mod kind;
mod matcher;
mod normalize;
mod slug;
mod spelling;

pub use batch::{build_name_resolution_map, find_entity_by_email, is_name_variant_match};
pub use exclusion::{ExclusionKeys, KindKeys, NameProbe};
pub use kind::{
    NameOf, PLACE_TYPE, canonical_entity_type, entity_id_for, entity_type_is_person,
    entity_type_is_place, id_beside, id_name_slug, ids_for_name, is_place_id, same_kind,
    type_distance, typed_id_slug, types_apart, written_entity_id,
};
pub use matcher::{
    ConfidentMatcher, EntityNameCandidate, EntityNameMatch, EntityNameMatchOutcome, MatchTier,
    NameMatcher, PersonNames, PoliteCandidateMeta, PoliteGuards, char_len, find_matching_entity,
    find_matching_entity_detailed, find_matching_entity_detailed_with_polite,
    find_matching_entity_with_polite, first_word_match, polite_heuristic_veto_untyped,
    prefix_token_match, single_token_first_word_match, token_sort, token_sort_ratio,
    token_subset_match,
};
pub use normalize::{
    ConflictingTitleIndex, candidate_has_role_title_mismatch, has_polite_honorific,
    has_role_title_mismatch, honorific_specificity, honorific_titles_conflict,
    insert_person_guard_bases, is_han_or_kana, is_hangul_syllable, matchable_resolution_query,
    name_filter_key, name_spelling_key, normalize_resolution_query,
    person_name_base_and_title_normalized, person_name_parts, person_title_variant_compatible,
    polite_base_normalized, polite_names_match, strip_bare_korean_role_title_normalized,
    strip_polite_honorific_normalized, strip_title_suffix_normalized,
};
pub use slug::{MAX_ENTITY_SLUG_LENGTH, entity_slug, html_entity};
pub use spelling::{NameSpelling, SpellingRelation, vowel_signs_differ};
