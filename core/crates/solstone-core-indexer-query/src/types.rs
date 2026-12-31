// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize};
pub use solstone_core_format::content::AdmittedCategory;
use solstone_core_indexer_store::db::ChunkClassification;

/// Explicit owner token. Owner access is not a widest connection boundary.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OwnerBoundary;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QueryBoundary {
    /// Owner is a prefilter choice at query time, not live re-verification of
    /// journal sources. It is not the widest connection and does not consult
    /// the admitted-family map.
    Owner,
    /// Verified principal's own private originals. This never widens into an
    /// owner query or a connection category grant.
    OwnMemory {
        source_key: String,
    },
    Connection(ConnectionBoundary),
}

impl QueryBoundary {
    pub fn connection(&self) -> Option<&ConnectionBoundary> {
        match self {
            Self::Owner | Self::OwnMemory { .. } => None,
            Self::Connection(boundary) => Some(boundary),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConnectionScope {
    WholeJournal,
    ChosenFacets { ids: BTreeSet<String> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectionBoundary {
    categories: BTreeSet<AdmittedCategory>,
    kind_filter: Option<BTreeSet<AdmittedCategory>>,
    scope: ConnectionScope,
    facet_filter: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConnectionBoundaryError {
    UnknownCategory { token: String },
}

impl ConnectionBoundary {
    pub fn from_category_tokens<I, S>(
        tokens: I,
        scope: ConnectionScope,
    ) -> Result<Self, ConnectionBoundaryError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut categories = BTreeSet::new();
        for token in tokens {
            let category = AdmittedCategory::from_query_token(token.as_ref()).ok_or_else(|| {
                ConnectionBoundaryError::UnknownCategory {
                    token: token.as_ref().to_string(),
                }
            })?;
            categories.insert(category);
        }
        Ok(Self {
            categories,
            kind_filter: None,
            facet_filter: None,
            scope,
        })
    }

    pub fn categories(&self) -> &BTreeSet<AdmittedCategory> {
        &self.categories
    }

    pub fn filtered_to(self, category: Option<AdmittedCategory>) -> Self {
        self.with_kind_filter(category.map(|kind| BTreeSet::from([kind])))
    }

    /// The search selects these kinds using the connection's full grant.
    pub fn with_kind_filter(mut self, kinds: Option<BTreeSet<AdmittedCategory>>) -> Self {
        self.kind_filter = kinds;
        self
    }

    pub(crate) fn has_kind_filter(&self) -> bool {
        self.kind_filter.is_some()
    }

    pub fn selects_kind(&self, kind: AdmittedCategory) -> bool {
        self.kind_filter
            .as_ref()
            .is_none_or(|kinds| kinds.contains(&kind))
    }

    pub fn scope(&self) -> &ConnectionScope {
        &self.scope
    }

    /// Select one facet without changing the connection's grant.
    pub fn with_facet_filter(mut self, facet: Option<&str>) -> Self {
        self.facet_filter = facet.map(str::to_owned);
        self
    }

    pub fn facet_filter(&self) -> Option<&str> {
        self.facet_filter.as_deref()
    }

    pub(crate) fn checks_transaction_scope(&self) -> bool {
        self.facet_filter.is_none()
            && matches!(self.scope, ConnectionScope::ChosenFacets { .. })
            && self.categories.contains(&AdmittedCategory::Transactions)
    }

    pub fn allows_topic(
        &self,
        document: &solstone_core_format::content::topics::TopicDocument,
    ) -> bool {
        document
            .required_kinds()
            .all(|kind| self.categories.contains(&kind))
            && document.matches_kind_filter(self.has_kind_filter(), |kind| self.selects_kind(kind))
    }

    /// Decide whether a freshly classified source remains inside this connection.
    ///
    /// This is the in-memory equivalent of the connection classification
    /// prefilter. Callers use it after reclassifying a source from the journal,
    /// rather than trusting a classification row recorded by an earlier index run.
    /// What a body import brought in is body, whatever category it was stored
    /// under, so its journal is needed to read a summary's manifest.
    #[must_use]
    pub fn allows_classification(
        &self,
        journal: &Path,
        classification: &ChunkClassification,
    ) -> bool {
        if !classification.eligible || classification.unclassified {
            return false;
        }
        if classification
            .category
            .and_then(category_from_sql_name)
            .is_none()
        {
            return false;
        }
        let path = &classification.path;
        use solstone_core_format::content::topics::{TopicDocument, segment_path};
        if segment_path(path).is_some() {
            return self.allows_scope(classification)
                && TopicDocument::read(journal, path)
                    .is_some_and(|document| self.allows_topic(&document));
        }
        let Some(category) =
            solstone_core_format::content::kinds::agent_indexed_permission(Some(journal), path)
        else {
            return false;
        };
        if (self.kind_filter.is_some()
            && solstone_core_format::content::conversation::unresolved_markdown(path))
            || !self.categories.contains(&category)
            || !self.selects_kind(category)
            || (solstone_core_format::content::transactions::requires_rows(path, category)
                && !self.categories.contains(&AdmittedCategory::TransactionRows))
            || solstone_core_format::content::kinds::additional_indexed_permission(path)
                .is_some_and(|required| !self.categories.contains(&required))
        {
            return false;
        }
        self.allows_scope(classification)
    }

    /// Apply the existing facet rules to a route whose file eligibility and
    /// kinds are decided independently of the index.
    pub fn allows_scope(&self, classification: &ChunkClassification) -> bool {
        if !classification.eligible || classification.unclassified {
            return false;
        }
        if let Some(facet) = self.facet_filter()
            && (!matches!(
                classification.basis,
                Some("facet_owned" | "segment_assigned")
            ) || !classification.facet_ids.iter().any(|id| id == facet))
        {
            return false;
        }
        match &self.scope {
            ConnectionScope::WholeJournal => true,
            ConnectionScope::ChosenFacets { ids } => match classification.basis {
                Some("facet_owned") => classification.facet_ids.iter().any(|id| ids.contains(id)),
                Some("segment_assigned") => {
                    !classification.facet_ids.is_empty()
                        && classification.facet_ids.iter().all(|id| ids.contains(id))
                }
                _ => false,
            },
        }
    }
}

pub(crate) fn category_from_sql_name(value: &str) -> Option<AdmittedCategory> {
    match value {
        "glows" if solstone_core_format::GLOW_ENABLED => Some(AdmittedCategory::Glows),
        "transcripts" => Some(AdmittedCategory::Transcripts),
        "entities" => Some(AdmittedCategory::Entities),
        "facets" => Some(AdmittedCategory::Facets),
        "screen_text" => Some(AdmittedCategory::ScreenText),
        _ => None,
    }
}

/// Requested and reported ordering for journal search results.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    #[default]
    Relevance,
    Recency,
}

impl<'de> Deserialize<'de> for Order {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "relevance" => Ok(Self::Relevance),
            "recency" => Ok(Self::Recency),
            _ => Err(serde::de::Error::unknown_variant(
                &value,
                &["relevance", "recency"],
            )),
        }
    }
}

/// Restrict a local search before matches are ranked or counted.
/// Agent searches have their own connection boundary.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TransactionSearch {
    #[default]
    All,
    Only,
    Exclude,
}

/// Filters and options for one read-only journal search.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchRequest {
    pub query: String,
    pub limit: usize,
    pub offset: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_bucket: Option<String>,
    #[serde(default)]
    pub relax: bool,
    #[serde(default)]
    pub counts: bool,
    #[serde(default)]
    pub order: Order,
    /// Whether body records' entries, the words their owner wrote on them, may
    /// come back. Only the owner's own surfaces set it. A talent's search never
    /// does, so a new caller gets none unless it opts in.
    #[serde(default)]
    pub body_owner_words: bool,
    /// Private dashboard opt-in. Evidence searches for shared model outputs
    /// must not inherit the owner's access by using an owner index handle.
    #[serde(skip)]
    pub glow_owner_text: bool,
    #[serde(skip)]
    pub transactions: TransactionSearch,
    /// Leave out each entity's own entry. It repeats the entity's record, and
    /// holds a label that is only for the owner.
    #[serde(skip)]
    pub without_entity_entries: bool,
}

impl Default for SearchRequest {
    fn default() -> Self {
        Self {
            query: String::new(),
            limit: 10,
            offset: 0,
            day: None,
            day_from: None,
            day_to: None,
            facet: None,
            agent: None,
            stream: None,
            time_bucket: None,
            relax: false,
            counts: false,
            order: Order::Relevance,
            body_owner_words: false,
            glow_owner_text: false,
            transactions: Default::default(),
            without_entity_entries: false,
        }
    }
}

impl SearchRequest {
    pub fn new(query: impl Into<String>, order: Order) -> Self {
        Self {
            query: query.into(),
            order,
            ..Self::default()
        }
    }
}

const fn default_true() -> bool {
    true
}

/// Connection search deliberately has no offset and no aggregate-count mode.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ConnectionSearchRequest {
    pub query: String,
    pub limit: usize,
    /// Internal stable continuation coordinate for recency paging.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_after: Option<ConnectionStartAfter>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_bucket: Option<String>,
    #[serde(default)]
    pub relax: bool,
    #[serde(default)]
    pub order: Order,
    /// Collapse multiple hits from the same chronicle segment into one result
    /// slot during relevance-ordered search. Defaults to `true`.
    #[serde(default = "default_true")]
    pub collapse_segments: bool,
    /// A person filter can match only records from activity files.
    #[serde(skip)]
    pub activity_records_only: bool,
    /// Optional filter restricting results to one calendar hit version
    /// (`latest` or `recorded`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar_version: Option<CalendarVersion>,
    /// Optional inclusive upper bound (`YYYYMMDD` or `YYYY-MM-DD`) on the
    /// recorded date of each surviving calendar hit's `changed_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar_changed_to: Option<String>,
    /// Days (`YYYYMMDD`) whose rows are left out entirely, so a caller that
    /// keeps one result per day stops reading days it has already answered.
    /// Undated rows are never excluded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclude_days: Vec<String>,
}

impl Default for ConnectionSearchRequest {
    fn default() -> Self {
        Self {
            query: String::new(),
            limit: 10,
            start_after: None,
            day: None,
            day_from: None,
            day_to: None,
            facet: None,
            agent: None,
            stream: None,
            time_bucket: None,
            relax: false,
            order: Order::Relevance,
            collapse_segments: true,
            activity_records_only: false,
            calendar_version: None,
            calendar_changed_to: None,
            exclude_days: Vec::new(),
        }
    }
}

/// A connection paging anchor. It is stable across database row-id reuse.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ConnectionStartAfter {
    pub day: String,
    pub path: String,
    pub idx: i64,
    /// IEEE-754 bits of the anchor's BM25 score when paging a relevance-ordered search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score_bits: Option<u64>,
}

/// One FTS row, shaped like the Python journal search result.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SearchHit {
    /// Writer's display identity captured with the row for a localized owner response.
    #[serde(skip)]
    pub display_stamp: Option<String>,
    /// Byte spans in the indexed content matched by SQLite, when an owner
    /// opens a passage from a saved conversation.
    #[serde(skip)]
    pub match_spans: Vec<std::ops::Range<usize>>,
    #[serde(skip)]
    pub row_id: i64,
    pub id: String,
    pub text: String,
    pub metadata: SearchMetadata,
    pub score: f64,
}

/// Metadata attached to a journal search result.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SearchMetadata {
    pub day: String,
    pub facet: String,
    pub agent: String,
    pub stream: String,
    pub path: String,
    pub idx: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_offset_ms: Option<i64>,
    /// Source identity read in the same SQLite statement as this chunk.
    #[serde(skip)]
    pub source_digest: Option<String>,
    /// Which version of a calendar event this hit is, for a calendar hit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calendar: Option<CalendarHit>,
}

/// Which version of a calendar event a hit is.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CalendarVersion {
    /// The latest version received, listed under a day the event happens.
    Latest,
    /// A change, found on the day it was recorded.
    Recorded,
}

impl CalendarVersion {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Latest => "latest",
            Self::Recorded => "recorded",
        }
    }
}

/// What a calendar hit says about itself.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CalendarHit {
    pub version: CalendarVersion,
    /// When this version was recorded, as the device wrote it.
    pub changed_at: String,
    /// The event goes on past the last day it is listed under.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub continues: bool,
}

impl CalendarHit {
    pub(crate) fn from_columns(
        version: Option<String>,
        changed_at: Option<String>,
        continues: Option<i64>,
    ) -> Option<Self> {
        let version = match version.as_deref()? {
            "latest" => CalendarVersion::Latest,
            "recorded" => CalendarVersion::Recorded,
            _ => return None,
        };
        Some(Self {
            version,
            changed_at: changed_at?,
            continues: continues == Some(1),
        })
    }
}

/// Search rows and optional requested counts.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SearchResponse {
    pub results: Vec<SearchHit>,
    pub order: Order,
    pub relaxed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counts: Option<CountsResponse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub cleaned_query: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degraded: Option<IndexDegraded>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConnectionSearchHit {
    /// Internal index coordinate used only to bind an opaque endpoint reference.
    #[serde(skip)]
    pub row_id: i64,
    pub id: String,
    pub text: String,
    pub metadata: SearchMetadata,
    /// Internal BM25 score used only to anchor relevance-ordered continuation cursors.
    #[serde(skip)]
    pub score: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConnectionIndexDegraded {
    Building { state_schema_version: i64 },
    Unknown,
}

/// Connection coverage is intentionally boolean and unquantifiable.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConnectionSearchResponse {
    pub results: Vec<ConnectionSearchHit>,
    pub order: Order,
    pub relaxed: bool,
    pub cleaned_query: String,
    pub coverage_complete: bool,
    pub speech_transcripts_indexed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degraded: Option<ConnectionIndexDegraded>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IndexDegraded {
    Building {
        state_schema_version: i64,
        recorded_counts: IndexBuildCounts,
        observed_counts: IndexBuildCounts,
    },
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct IndexBuildCounts {
    pub files: u64,
    pub chunks: u64,
}

/// Requested aggregation matching Python's ``search_counts`` fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CountsResponse {
    pub total: u64,
    pub facets: BTreeMap<String, u64>,
    pub agents: BTreeMap<String, u64>,
    pub days: BTreeMap<String, u64>,
    pub streams: BTreeMap<String, u64>,
    pub relaxed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degraded: Option<IndexDegraded>,
}

/// The dated portion of a nonempty index.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageState {
    Available,
    NoDatedChunks,
}

/// Corpus coverage, keeping an undated corpus distinct from an unavailable index.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CoverageResponse {
    pub state: CoverageState,
    pub start: Option<String>,
    pub end: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub degraded: Option<IndexDegraded>,
}

/// Why the read-only executor could not use an index.
#[derive(Debug)]
pub enum IndexAccessError {
    Absent { path: PathBuf },
    Unreadable { path: PathBuf, detail: String },
    Locked { path: PathBuf, detail: String },
    Empty { path: PathBuf },
    ConnectionCorpusRefusal(ConnectionCorpusRefusal),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionCorpusRefusal {
    Counts,
    Agents,
    CoverageSpan,
    IndexedEntityIds,
    HitAt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NeedsOwner;

impl ConnectionCorpusRefusal {
    pub fn needs_owner(self) -> NeedsOwner {
        NeedsOwner
    }
}

impl IndexAccessError {
    /// Stable machine-readable error reason for the CLI JSON envelope.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::Absent { .. } => "index_absent",
            Self::Unreadable { .. } => "index_unreadable",
            Self::Locked { .. } => "index_locked",
            Self::Empty { .. } => "empty_index",
            Self::ConnectionCorpusRefusal(_) => "connection_corpus_refusal",
        }
    }
}

impl std::fmt::Display for IndexAccessError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Absent { path } => {
                write!(formatter, "journal index is absent: {}", path.display())
            }
            Self::Unreadable { path, detail } => {
                write!(
                    formatter,
                    "journal index is unreadable ({}): {detail}",
                    path.display()
                )
            }
            Self::Locked { path, detail } => {
                write!(
                    formatter,
                    "journal index is locked ({}): {detail}",
                    path.display()
                )
            }
            Self::Empty { path } => write!(formatter, "journal index is empty: {}", path.display()),
            Self::ConnectionCorpusRefusal(_) => {
                write!(formatter, "connection query needs the owner")
            }
        }
    }
}

impl std::error::Error for IndexAccessError {}

#[cfg(test)]
mod body_category_tests {
    use super::*;

    fn stored_as_transcripts(path: &str) -> ChunkClassification {
        ChunkClassification {
            path: path.to_owned(),
            category: Some("transcripts"),
            basis: Some("segment_assigned"),
            eligible: true,
            unclassified: false,
            facet_ids: vec!["work".to_owned()],
        }
    }

    fn boundary(kinds: &[&str]) -> ConnectionBoundary {
        ConnectionBoundary::from_category_tokens(kinds, ConnectionScope::WholeJournal).unwrap()
    }

    #[test]
    fn a_body_import_stored_as_transcripts_is_read_as_body() {
        let journal = Path::new("/nonexistent-journal");
        let body = stored_as_transcripts("20261010/import.oura/000000_86400/body.jsonl");
        let speech = stored_as_transcripts("20261010/audio/090000_300/talents/transcript.md");
        let transcripts = boundary(&["transcripts", "entities", "facets", "screen_text"]);
        assert!(!transcripts.allows_classification(journal, &body));
        assert!(transcripts.allows_classification(journal, &speech));
        let body_only = boundary(&["body"]);
        assert!(body_only.allows_classification(journal, &body));
        assert!(!body_only.allows_classification(journal, &speech));
    }
}
