// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Compilation and read-only execution of journal full-text queries.
//!
//! `load_entity_network`, `load_network_overview`, `load_edge_evidence`, and
//! `open_edges_reader` are a separate relationship-edge surface and are not
//! bounded by this chunk-query claim.

mod atomize;
mod compile;
mod edges;
mod execute;
mod ladder;
mod matching;
mod own_memory;
mod predicate;
mod temporal;
mod types;
mod vietnamese;
mod visual_stills;

#[cfg(test)]
mod test_support;

pub use atomize::{QueryTerm, query_terms};
pub use atomize::{korean_highlight_stem, korean_particle_matches};
pub use compile::{CompileOutcome, QueryCompilation, compile_query};
pub use edges::{
    DirectedCounts, EdgeAliases, EdgeEvidenceRequest, EdgeEvidenceResponse, EdgeFilters,
    EdgeFiltersPayload, EdgeQueryError, EntityTypeLookup, EvidenceRow, KindSummary,
    NETWORK_EVIDENCE_LIMIT_MAX, NETWORK_NEIGHBOR_LIMIT_MAX, NetworkNeighbor,
    NetworkOverviewRequest, NetworkOverviewResponse, NetworkRequest, NetworkResponse,
    OverviewEntity, OverviewTotals, is_safe_entity_id_component, load_edge_evidence,
    load_entity_network, load_network_overview, network_bound_detail, open_edges_reader,
};
#[cfg(any(test, feature = "test-hooks"))]
pub use execute::QueryCounters;
pub use execute::{
    ActivityObservation, ActivityObservationRead, BodyEntryAdmission, ConnectionIndexReader,
    DayHits, EntryLocation, IndexedEntry, IndexedObservationRow, IndexedObservationScan,
    IndexedObservationStats, IndexedObservationSummary, IndexedPathEntries, OwnerIndex,
    PossibleNameAdmission, ResolvedCounts, Said, SaidAt, SearchPlan, SpeechLineAdmission, agents,
    connection_hit_ranks_after, connection_search_withheld_body, coverage, full_pass_working,
    hit_at, indexed_entity_ids, indexed_observation_stats_by_path,
    indexed_observation_summaries_by_path, indexed_path_has_later_chunk, locate_indexed_entry,
    open_owner_index, read_activity_observation, read_indexed_entry, read_indexed_path_entries,
    read_owner_entry_for_display, scan_indexed_observation_entries, search, search_connection,
    search_connection_with_admissions, search_connection_with_possible_names, search_counts,
    search_counts_connection,
};
pub use ladder::{Retry, retries_whole_word_prefix};
pub use own_memory::{
    MemoryOriginalRow, OwnMemoryDateFilters, OwnMemoryOpenError, OwnMemoryQuery,
    OwnMemoryQueryMode, compile_own_memory_query, inspect_own_memory_index,
    memory_row_matches_original, open_own_memory_connection, open_own_memory_index,
    own_memory_candidate_paths, own_memory_candidate_statement, own_memory_candidates,
    read_own_memory_row, report_memory_read_damage,
};
pub use predicate::{EffectiveDateConstraint, PredicateInput, QueryPredicate};
pub use solstone_core_indexer_store::calendar::IndexedCalendarDisplay;
pub use solstone_core_indexer_store::screen_text_source_current;
pub use solstone_core_indexer_store::word_search::{
    is_whole_word_letter, search_forms, uses_word_search, word_spans,
};
pub use temporal::{TemporalExtraction, extract_temporal_references};
pub use types::{
    AdmittedCategory, CalendarHit, CalendarVersion, ConnectionBoundary, ConnectionBoundaryError,
    ConnectionCorpusRefusal, ConnectionIndexDegraded, ConnectionScope, ConnectionSearchHit,
    ConnectionSearchRequest, ConnectionSearchResponse, ConnectionStartAfter, CountsResponse,
    CoverageResponse, CoverageState, IndexAccessError, IndexBuildCounts, IndexDegraded, NeedsOwner,
    Order, OwnerBoundary, QueryBoundary, SearchHit, SearchMetadata, SearchRequest, SearchResponse,
    TransactionSearch,
};
pub use vietnamese::{finds_vietnamese, vietnamese_word_spans};
pub use visual_stills::{VisualStillFtsHit, find_visual_still_token_hits};

#[cfg(test)]
mod calendar_tests;
#[cfg(test)]
mod edges_tests;
#[cfg(test)]
mod execute_tests;
#[cfg(test)]
mod tests;
