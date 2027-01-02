// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use jiff::civil::Date;
use jiff::tz::Offset;
use jiff::{SignedDuration, Timestamp};
use rusqlite::functions::FunctionFlags;
use rusqlite::types::Value;
use rusqlite::{
    Connection, Error, ErrorCode, OpenFlags, OptionalExtension, params, params_from_iter,
};
use solstone_core_indexer_store::db::AUTHORED_CHAT_PATH_PREDICATE;

use crate::compile::{CompileOutcome, QueryCompilation, journal_query};
use crate::ladder::{relaxed_candidate_plans, relaxed_plan};
use crate::matching::{self, BASE_MATCH as MATCH_CLAUSE, WordClause, WordCoverage};
use crate::predicate::{EffectiveDateConstraint, PredicateInput, QueryPredicate};
use crate::searched_words::SearchedWords;
use crate::temporal::TemporalExtraction;
use crate::types::{
    AdmittedCategory, CalendarHit, CalendarVersion, ConnectionBoundary, ConnectionCorpusRefusal,
    ConnectionIndexDegraded, ConnectionScope, ConnectionSearchHit, ConnectionSearchRequest,
    ConnectionSearchResponse, CountsResponse, CoverageResponse, CoverageState, IndexAccessError,
    IndexBuildCounts, IndexDegraded, Order, OwnerBoundary, QueryBoundary, SearchHit,
    SearchMetadata, SearchRequest, SearchResponse,
};

/// Execute one journal search.
///
/// Reads committed index rows without acquiring a writer lock.
pub fn search(
    journal: &Path,
    _boundary: OwnerBoundary,
    request: &SearchRequest,
    reference_date: Date,
) -> Result<SearchResponse, IndexAccessError> {
    let compilation = journal_query(&request.query, reference_date, Some(journal));
    if let Some(response) = untokenizable_response(&compilation) {
        return Ok(response);
    }
    let mut connection = open_index_reader(journal, &QueryBoundary::Owner)?;
    search_on_connection(&mut connection, request, reference_date, compilation)
}

fn untokenizable_response(compilation: &QueryCompilation) -> Option<SearchResponse> {
    matches!(compilation.outcome, CompileOutcome::NoTokenizableTerm).then(|| SearchResponse {
        results: Vec::new(),
        order: order_for_plan(false),
        relaxed: false,
        total: None,
        counts: None,
        reason: Some("not_tokenizable".to_string()),
        cleaned_query: compilation.temporal.remaining_text.clone(),
        degraded: None,
    })
}

/// Execute journal aggregation independently of a search invocation.
pub fn search_counts(
    journal: &Path,
    _boundary: OwnerBoundary,
    request: &SearchRequest,
    reference_date: Date,
) -> Result<CountsResponse, IndexAccessError> {
    let mut owner_index = open_owner_index(journal, OwnerBoundary)?;
    let resolved = owner_index.resolve_counts(request, reference_date)?;
    Ok(resolved.counts)
}

/// Connection aggregation is deliberately not a scoped approximation of the
/// owner histogram: it requires the owner corpus boundary.
pub fn search_counts_connection(
    _journal: &Path,
    _boundary: &ConnectionBoundary,
) -> Result<CountsResponse, IndexAccessError> {
    Err(IndexAccessError::ConnectionCorpusRefusal(
        ConnectionCorpusRefusal::Counts,
    ))
}

/// Connection search. Possible-name rows are never returned.
pub fn search_connection(
    journal: &Path,
    boundary: &ConnectionBoundary,
    request: &ConnectionSearchRequest,
    reference_date: Date,
) -> Result<ConnectionSearchResponse, IndexAccessError> {
    search_connection_admitting(journal, boundary, request, reference_date, None, None)
}

/// Connection search that returns the possible-name rows `admission` admits
/// and the body records' entries `body_entries` admits.
///
/// Both run inside the query, before a row can match, relax the query, rank,
/// count or anchor a continuation, so a row refused leaves no trace.
pub fn search_connection_with_possible_names(
    journal: &Path,
    boundary: &ConnectionBoundary,
    request: &ConnectionSearchRequest,
    reference_date: Date,
    admission: PossibleNameAdmission,
    body_entries: BodyEntryAdmission,
) -> Result<ConnectionSearchResponse, IndexAccessError> {
    search_connection_admitting(
        journal,
        boundary,
        request,
        reference_date,
        Some((admission, body_entries)),
        None,
    )
}

/// Connection search that applies possible-name, body-entry, and optional
/// speech-line admissions inside SQLite before ranking, segment collapse,
/// query relaxation, or continuation anchoring.
pub fn search_connection_with_admissions(
    journal: &Path,
    boundary: &ConnectionBoundary,
    request: &ConnectionSearchRequest,
    reference_date: Date,
    admission: PossibleNameAdmission,
    body_entries: BodyEntryAdmission,
    speech_lines: Option<SpeechLineAdmission>,
) -> Result<ConnectionSearchResponse, IndexAccessError> {
    search_connection_admitting(
        journal,
        boundary,
        request,
        reference_date,
        Some((admission, body_entries)),
        speech_lines,
    )
}

/// Whether a connection's search would have matched what a body import brought
/// in, had it held the body permission: a window, workout, body document or
/// summary, a body record's entry, or an unconverted Strava line. `boundary` is
/// the connection's own with body added, and `body_entries` admits body
/// records' entries as they would then read. Whether the search is relaxed, and
/// how far, depends on everything it finds. Then only body material is asked
/// for, and one row settles it.
const WITHHELD_BODY_PATH_CLAUSE: &str = "CASE WHEN typeof(chunks.path)='text' THEN (chunks.path LIKE 'facets/%/activities/%.jsonl' OR solstone_indexed_permission(chunks.path,'transcripts')='body') ELSE 0 END";

pub fn connection_search_withheld_body(
    journal: &Path,
    boundary: &ConnectionBoundary,
    request: &ConnectionSearchRequest,
    reference_date: Date,
    body_entries: BodyEntryAdmission,
    possible_names: Option<PossibleNameAdmission>,
    activity_text: Option<crate::ActivityTextReader>,
) -> Result<bool, IndexAccessError> {
    let compilation = journal_query(&request.query, reference_date, Some(journal));
    let day_bounded =
        request.day.is_some() || request.day_from.is_some() || request.day_to.is_some();
    if matches!(compilation.outcome, CompileOutcome::NoTokenizableTerm) && !day_bounded {
        return Ok(false);
    }
    let query_boundary = QueryBoundary::Connection(boundary.clone());
    let mut connection = match open_index_reader(journal, &query_boundary) {
        Ok(connection) => connection,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => return Ok(false),
        Err(error) => return Err(error),
    };
    if let Some(admission) = possible_names {
        connection.admit_possible_names(admission)?;
    }
    connection.admit_activity_text(activity_text)?;
    connection.set_body_entries(BodyEntries::Admitted {
        admission: body_entries,
        strava_lines: true,
        only_body: false,
    });
    let owner_request = owner_request_for_connection(request);

    if let Some(found) = connection.withheld_body_fast(
        journal,
        boundary,
        &owner_request,
        reference_date,
        &compilation,
    )? {
        return Ok(found);
    }

    let (mut plan, _) = resolve_plan_with_boundary(
        &mut connection,
        &owner_request,
        reference_date,
        compilation,
        Some(boundary),
        false,
        None,
    )?;
    // An activity file's rows are judged by the admission: body entries and
    // Strava lines only.
    connection.ask_only_for_body(true);
    plan.where_clause.push_str(" AND ");
    plan.where_clause.push_str(WITHHELD_BODY_PATH_CLAUSE);
    if let Some(key) = &mut plan.key {
        // Reject other kinds before testing the grant and date for each match.
        // The full row predicate still judges every nominated entry.
        key.clause = format!(
            "CASE WHEN {WITHHELD_BODY_PATH_CLAUSE} THEN ({}) ELSE 0 END",
            key.clause
        );
    }
    connection.any_row(&plan)
}

/// Single-request-scoped read-only index session for a connection.
///
/// Reuses one SQLite connection across multiple search batches and
/// [`Self::read_activity_observation`] calls, and caches
/// structural checks until the SQLite version changes. Each call executes
/// a fresh read with no transaction held open between calls so in-place index
/// updates remain visible immediately; like [`OwnerIndex`], `solstone_today_anywhere`
/// and `solstone_body_data_open` are captured once at open and the reader stays on
/// the opened database inode for the lifetime of the request.
pub struct ConnectionIndexReader {
    journal: PathBuf,
    boundary: ConnectionBoundary,
    possible_names: Option<PossibleNameAdmission>,
    speech_lines: Option<SpeechLineAdmission>,
    activity_text: Option<crate::ActivityTextReader>,
    connection: Option<Option<QueryConnection>>,
}

impl ConnectionIndexReader {
    /// Prepare a lazy reader for one connection request. The index file is not
    /// opened until the first search or observation read.
    #[must_use]
    pub fn new(
        journal: impl Into<PathBuf>,
        boundary: ConnectionBoundary,
        possible_names: Option<PossibleNameAdmission>,
        speech_lines: Option<SpeechLineAdmission>,
    ) -> Self {
        Self {
            journal: journal.into(),
            boundary,
            possible_names,
            speech_lines,
            activity_text: None,
            connection: None,
        }
    }

    #[cfg(any(test, feature = "test-hooks"))]
    #[must_use]
    pub fn coverage_calls(&self) -> usize {
        self.connection
            .as_ref()
            .and_then(Option::as_ref)
            .map_or(0, |conn| conn.checks.borrow().coverage_calls)
    }

    #[cfg(test)]
    pub(crate) fn mapping_calls(&self) -> usize {
        self.connection
            .as_ref()
            .unwrap()
            .as_ref()
            .unwrap()
            .checks
            .borrow()
            .mapping_calls
    }

    /// Check the words an agent may see before choosing a page or retrying.
    #[must_use]
    pub fn with_activity_text(mut self, read: crate::ActivityTextReader) -> Self {
        self.activity_text = Some(read);
        self
    }

    /// Continue on the same index within a range request. The caller checks
    /// that the file has not been replaced. Reinstall every admission and
    /// source reader, including those backed by files outside SQLite.
    pub fn reuse_index(&mut self, previous: Self) -> Result<(), IndexAccessError> {
        if self.journal == previous.journal
            && self.connection.is_none()
            && let Some(Some(prior)) = previous.connection
        {
            let boundary = QueryBoundary::Connection(self.boundary.clone());
            let opened = configure_reader(&self.journal, &boundary, prior.connection, prior.path)
                .inspect(|reader| {
                    reader.checks.replace(prior.checks.into_inner());
                });
            self.install(opened)?;
        }
        Ok(())
    }

    fn install(
        &mut self,
        opened: Result<QueryConnection, IndexAccessError>,
    ) -> Result<(), IndexAccessError> {
        self.connection = Some(match opened {
            Ok(mut connection) => {
                if let Some(admission) = &self.possible_names {
                    connection.admit_possible_names(Arc::clone(admission))?;
                }
                if let Some(admission) = &self.speech_lines {
                    connection.admit_speech_lines(Arc::clone(admission))?;
                }
                connection.admit_activity_text(self.activity_text.take())?;
                Some(connection)
            }
            Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => None,
            Err(error) => return Err(error),
        });
        Ok(())
    }

    fn ensure_open(&mut self) -> Result<Option<&mut QueryConnection>, IndexAccessError> {
        if self.connection.is_none() {
            let query_boundary = QueryBoundary::Connection(self.boundary.clone());
            self.install(open_index_reader(&self.journal, &query_boundary))?;
        }
        Ok(self.connection.as_mut().expect("opened above").as_mut())
    }

    /// Execute one connection search batch using a caller-supplied per-batch
    /// `body_entries` admission (resetting cached body-entry state on every call).
    pub fn search_connection(
        &mut self,
        request: &ConnectionSearchRequest,
        reference_date: Date,
        body_entries: BodyEntryAdmission,
    ) -> Result<ConnectionSearchResponse, IndexAccessError> {
        let compilation = journal_query(&request.query, reference_date, Some(&self.journal));
        let boundary = self.boundary.clone();
        let speech_lines_only = self.speech_lines.is_some();
        let Some(connection) = self.ensure_open()? else {
            return Ok(empty_connection_response(
                compilation.temporal.remaining_text.clone(),
            ));
        };
        search_connection_on_open(
            connection,
            &boundary,
            request,
            reference_date,
            compilation,
            Some(body_entries),
            speech_lines_only,
        )
    }

    /// Read one indexed observation on the reused connection using a fresh query.
    pub fn read_activity_observation(
        &mut self,
        path: &str,
        idx: i64,
        row_id: i64,
        max_bytes: u64,
    ) -> Result<ActivityObservationRead, IndexAccessError> {
        let query_boundary = QueryBoundary::Connection(self.boundary.clone());
        let Some(reader) = self.ensure_open()? else {
            return Ok(ActivityObservationRead::Absent);
        };
        read_activity_observation_with_reader(reader, &query_boundary, path, idx, row_id, max_bytes)
    }
}

fn search_connection_admitting(
    journal: &Path,
    boundary: &ConnectionBoundary,
    request: &ConnectionSearchRequest,
    reference_date: Date,
    admission: Option<(PossibleNameAdmission, BodyEntryAdmission)>,
    speech_lines: Option<SpeechLineAdmission>,
) -> Result<ConnectionSearchResponse, IndexAccessError> {
    let compilation = journal_query(&request.query, reference_date, Some(journal));
    let query_boundary = QueryBoundary::Connection(boundary.clone());
    let mut connection = match open_index_reader(journal, &query_boundary) {
        Ok(connection) => connection,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => {
            return Ok(empty_connection_response(
                compilation.temporal.remaining_text.clone(),
            ));
        }
        Err(error) => return Err(error),
    };
    let body_entries = match admission {
        Some((possible_names, body_entries)) => {
            connection.admit_possible_names(possible_names)?;
            Some(body_entries)
        }
        None => None,
    };
    let speech_lines_only = speech_lines.is_some();
    if let Some(speech_admission) = speech_lines {
        connection.admit_speech_lines(speech_admission)?;
    }
    search_connection_on_open(
        &mut connection,
        boundary,
        request,
        reference_date,
        compilation,
        body_entries,
        speech_lines_only,
    )
}

#[allow(clippy::too_many_arguments)]
fn search_connection_on_open(
    connection: &mut QueryConnection,
    boundary: &ConnectionBoundary,
    request: &ConnectionSearchRequest,
    reference_date: Date,
    compilation: QueryCompilation,
    body_entries: Option<BodyEntryAdmission>,
    speech_lines_only: bool,
) -> Result<ConnectionSearchResponse, IndexAccessError> {
    let no_tokenizable_term = matches!(compilation.outcome, CompileOutcome::NoTokenizableTerm);
    let strava_lines = boundary.categories().contains(&AdmittedCategory::Body);
    // A caller that says nothing about body data is given none.
    let body_entries = body_entries.unwrap_or_else(|| {
        let journal = connection.journal_root().map(Path::to_path_buf);
        Arc::new(move |path: &str, _: i64, _: &str| {
            !path.starts_with("facets/")
                && !solstone_core_format::content::body_material::is_body_material(
                    journal.as_deref(),
                    path,
                )
        })
    });
    connection.set_body_entries(BodyEntries::Admitted {
        admission: body_entries,
        strava_lines,
        only_body: false,
    });
    let resolve_coverage = |conn: &QueryConnection| -> Result<bool, IndexAccessError> {
        let mut checks = conn.current_checks()?;
        if let Some(value) = checks.classified {
            return Ok(value);
        }
        #[cfg(any(test, feature = "test-hooks"))]
        {
            checks.coverage_calls += 1;
        }
        let value = conn.classification_coverage_complete()?;
        checks.classified = Some(value);
        Ok(value)
    };
    // A query with no searchable word still lists a bounded day range, as an
    // empty query does; without a day bound it finds nothing.
    let day_bounded =
        request.day.is_some() || request.day_from.is_some() || request.day_to.is_some();
    if no_tokenizable_term && !day_bounded {
        return Ok(ConnectionSearchResponse {
            coverage_complete: resolve_coverage(connection)?,
            speech_transcripts_indexed: connection.speech_transcripts_indexed(),
            degraded: connection.connection_index_degraded()?,
            ..empty_connection_response(compilation.temporal.remaining_text.clone())
        });
    }
    let owner_request = owner_request_for_connection(request);
    let cleaned_query = compilation.temporal.remaining_text.clone();
    let calendar_filter =
        if request.calendar_version.is_some() || request.calendar_changed_to.is_some() {
            let has_calendar_hits = connection.has_table("calendar_hits")?;
            Some(CalendarQueryFilter::from_request(
                request,
                has_calendar_hits,
            ))
        } else {
            None
        };
    let word_coverage = connection.word_coverage(&cleaned_query)?;
    let (mut plan, retry) = resolve_plan_with_boundary(
        connection,
        &owner_request,
        reference_date,
        compilation,
        Some(boundary),
        speech_lines_only,
        calendar_filter.as_ref(),
    )?;
    let order = if plan.has_live_match_expression {
        request.order
    } else {
        Order::Recency
    };
    if order == Order::Recency {
        append_connection_start_after(&mut plan, request.start_after.as_ref());
    }
    // A blank browse has no FTS postings. Start with row ids from the
    // corresponding index, then apply the full predicate to the actual row.
    if !plan.has_live_match_expression {
        if calendar_filter.as_ref().is_some_and(|f| !f.reject_all) {
            plan.where_clause
                .push_str(" AND chunks.rowid IN (SELECT rowid FROM calendar_hits)");
        } else if request.activity_records_only
            && solstone_core_indexer_store::chunk_sources::path_lookup_ready(&connection.connection)
            && connection.has_table("activity_provenance")?
            && connection.has_table("activity_membership")?
        {
            // A shaped activity need not live under activities/. Keep rows
            // with missing proofs for live withholding, including older
            // entries whose membership is unknown and agent is ambiguous.
            plan.where_clause.push_str(
                " AND chunks.rowid IN (
                    SELECT rowid FROM activity_provenance
                    UNION
                    SELECT s.rowid FROM chunk_sources s
                    LEFT JOIN activity_membership m ON m.rowid=s.rowid
                    WHERE m.is_activity IS NOT 0 AND (
                        m.is_activity=1 OR s.path GLOB 'facets/*/activities/*.jsonl'
                        OR EXISTS (SELECT 1 FROM chunks legacy WHERE legacy.rowid=s.rowid
                                   AND (legacy.agent IS NULL OR legacy.agent='activity'))
                    )
                )",
            );
        }
    } else if request.activity_records_only
        && calendar_filter.is_none()
        && solstone_core_indexer_store::chunk_sources::path_lookup_ready(&connection.connection)
        && connection.has_table("activity_provenance")?
        && connection.has_table("activity_membership")?
    {
        // `key.clause` runs against `chunk_sources AS chunks` (no `agent`
        // column), so reference only `chunks.rowid` from the outer alias and
        // probe `chunks legacy` for the legacy-agent fallback.
        push_keyed(
            &mut plan,
            " AND (EXISTS (SELECT 1 FROM activity_provenance p WHERE p.rowid=chunks.rowid) \
             OR EXISTS (SELECT 1 FROM chunk_sources s \
             LEFT JOIN activity_membership m ON m.rowid=s.rowid \
             WHERE s.rowid=chunks.rowid AND m.is_activity IS NOT 0 AND (\
             m.is_activity=1 OR s.path GLOB 'facets/*/activities/*.jsonl' \
             OR EXISTS (SELECT 1 FROM chunks legacy WHERE legacy.rowid=s.rowid \
             AND (legacy.agent IS NULL OR legacy.agent='activity')))))",
            &[],
        );
    }
    append_excluded_days(&mut plan, &request.exclude_days);
    let window = if request.query.trim().is_empty()
        && !plan.has_live_match_expression
        && !request.activity_records_only
        && calendar_filter.is_none()
        && !speech_lines_only
    {
        connection.browse_window(&plan, request, boundary)?
    } else {
        None
    };
    let hits = match window {
        Some(hits) => hits,
        None => connection.fetch_connection_hits(
            &plan,
            request.limit,
            order,
            request.start_after.as_ref(),
            request.collapse_segments,
        )?,
    };
    let results = hits
        .into_iter()
        .map(|hit| ConnectionSearchHit {
            row_id: hit.row_id,
            id: hit.id,
            text: hit.text,
            metadata: hit.metadata,
            score: hit.score,
        })
        .collect();
    let word_coverage = connection.word_coverage_stayed(&word_coverage)?;
    Ok(ConnectionSearchResponse {
        results,
        order,
        relaxed: retry.is_some(),
        cleaned_query,
        coverage_complete: word_coverage && resolve_coverage(connection)?,
        speech_transcripts_indexed: connection.speech_transcripts_indexed(),
        degraded: connection
            .connection_index_degraded()?
            .or_else(|| (!word_coverage).then_some(ConnectionIndexDegraded::Unknown)),
    })
}

fn empty_connection_response(cleaned_query: String) -> ConnectionSearchResponse {
    ConnectionSearchResponse {
        results: Vec::new(),
        order: Order::Recency,
        relaxed: false,
        cleaned_query,
        coverage_complete: false,
        speech_transcripts_indexed: false,
        degraded: None,
    }
}

fn owner_request_for_connection(request: &ConnectionSearchRequest) -> SearchRequest {
    SearchRequest {
        query: request.query.clone(),
        limit: request.limit,
        offset: 0,
        day: request.day.clone(),
        day_from: request.day_from.clone(),
        day_to: request.day_to.clone(),
        facet: request.facet.clone(),
        agent: request.agent.clone(),
        stream: request.stream.clone(),
        time_bucket: request.time_bucket.clone(),
        relax: request.relax,
        counts: false,
        order: Order::Recency,
        body_owner_words: false,
        glow_owner_text: false,
        transactions: Default::default(),
        without_entity_entries: false,
    }
}

fn append_connection_start_after(
    plan: &mut SqlPlan,
    start_after: Option<&crate::types::ConnectionStartAfter>,
) {
    let Some(start_after) = start_after else {
        return;
    };
    push_keyed(
        plan,
        " AND (COALESCE(day, '') < ? OR (COALESCE(day, '') = ? AND (path < ? OR (path = ? AND idx < CAST(? AS INTEGER)))))",
        &[
            start_after.day.clone(),
            start_after.day.clone(),
            start_after.path.clone(),
            start_after.path.clone(),
            start_after.idx.to_string(),
        ],
    );
}

fn append_excluded_days(plan: &mut SqlPlan, days: &[String]) {
    let days: Vec<String> = days
        .iter()
        .filter(|day| solstone_core_format::segment::is_date_key(day))
        .cloned()
        .collect();
    if days.is_empty() {
        return;
    }
    push_keyed(
        plan,
        &format!(
            " AND COALESCE(day, '') NOT IN ({})",
            category_placeholders(days.len())
        ),
        &days,
    );
}

/// Whether a connection hit ranks after `start_after` in the order a
/// connection search pages through: relevance when the anchor carries a
/// score, newest first otherwise. The same test the index applies to a cursor.
pub fn connection_hit_ranks_after(
    start_after: &crate::types::ConnectionStartAfter,
    score: f64,
    day: &str,
    path: &str,
    idx: i64,
) -> bool {
    is_after_relevance_start_after(
        score,
        relevance_tie_priority(path),
        day,
        path,
        idx,
        start_after,
    )
}

/// Collapse key for relevance-ordered connection searches so multiple chunks
/// and derived talent files of one chronicle segment (or one day's
/// `location.md`) occupy at most one result slot.
///
/// Chronicle segments (`YYYYMMDD/<stream>/<seg>/...` and legacy streamless
/// `YYYYMMDD/<seg>/...`) collapse to their segment prefix, except:
/// - `calendar_*.jsonl` (one sync segment holds many independent events, and
///   one event can appear on both its recorded day and occurrence day);
/// - `talents/possible_names.json` (tentative entity-gated hits with their own
///   contract that must not shadow or collide with primary segment hits);
/// - `body.jsonl` (one window file holds multiple distinct body records).
pub(crate) fn relevance_collapse_key(path: &str) -> Option<&str> {
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    if rel.ends_with("/location.md")
        || solstone_core_format::content::segment_items::coordinate(rel).is_some()
    {
        return Some(rel);
    }
    let (day, after_day) = rel.split_once('/')?;
    if !solstone_core_format::segment::is_date_key(day) {
        return rel.ends_with("/document_transcript.md").then_some(rel);
    }
    let (second, after_second) = after_day.split_once('/')?;
    if matches!(second, "" | "." | "..") {
        return None;
    }
    let (prefix_len, stream, rest) = if let Some((third, rest)) = after_second.split_once('/') {
        if matches!(third, "" | "." | "..") || rest.is_empty() {
            return None;
        }
        if third == "talents" && solstone_core_format::segment::segment_key(second).is_some() {
            (day.len() + 1 + second.len(), None, after_second)
        } else if second != "talents" {
            (
                day.len() + 1 + second.len() + 1 + third.len(),
                Some(second),
                rest,
            )
        } else {
            return None;
        }
    } else if solstone_core_format::segment::segment_key(second).is_some()
        && !after_second.is_empty()
    {
        (day.len() + 1 + second.len(), None, after_second)
    } else {
        return None;
    };

    if stream == Some("calendar")
        || rest
            .rsplit('/')
            .next()
            .is_some_and(|name| name.starts_with("calendar_") && name.ends_with(".jsonl"))
        || rest == "talents/possible_names.json"
        || rest == "body.jsonl"
    {
        return None;
    }

    Some(&rel[..prefix_len])
}

/// Tie-break priority applied on exact BM25 score ties (smaller wins):
/// - `0`: direct spoken transcripts (`audio.jsonl`, `*_audio.jsonl`, `*_transcript.jsonl`),
///   which carry exact line timestamps and live speaker attribution;
/// - `1`: other primary segment transcripts/originals (`note_transcript.md`,
///   `image_transcript.md`, `document_transcript.md`, `talents/screen_text.md`, etc.);
/// - `2`: derived talent summaries (`topics.md`, `activity.md`, `sense.md`, etc.)
///   and non-segment entries.
pub(crate) fn relevance_tie_priority(path: &str) -> i64 {
    if solstone_core_format::content::is_audio_transcript_path(path) {
        return 0;
    }
    if solstone_core_format::content::screen_text::is_screen_text_path(path) {
        return 1;
    }
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    if relevance_collapse_key(rel).is_some()
        && !rel.ends_with("/location.md")
        && !rel.contains("/talents/")
    {
        return 1;
    }
    2
}

fn is_after_relevance_start_after(
    score: f64,
    tie_priority: i64,
    day: &str,
    path: &str,
    idx: i64,
    start_after: &crate::types::ConnectionStartAfter,
) -> bool {
    let key_after = || {
        day < start_after.day.as_str()
            || (day == start_after.day.as_str()
                && (path < start_after.path.as_str()
                    || (path == start_after.path.as_str() && idx < start_after.idx)))
    };
    if let Some(score_bits) = start_after.score_bits {
        let anchor_score = f64::from_bits(score_bits);
        let anchor_priority = relevance_tie_priority(&start_after.path);
        score > anchor_score
            || (score == anchor_score
                && (tie_priority > anchor_priority
                    || (tie_priority == anchor_priority && key_after())))
    } else {
        key_after()
    }
}

fn append_relevance_start_after(
    clause: &mut String,
    values: &mut Vec<Value>,
    start_after: Option<&crate::types::ConnectionStartAfter>,
) {
    let Some(start_after) = start_after else {
        return;
    };
    if let Some(score_bits) = start_after.score_bits {
        let score = f64::from_bits(score_bits);
        let tie_priority = relevance_tie_priority(&start_after.path);
        clause.push_str(
            " AND (score > ? OR (score = ? AND (tie_priority > ? OR (tie_priority = ? AND (COALESCE(day, '') < ? OR (COALESCE(day, '') = ? AND (path < ? OR (path = ? AND idx < ?))))))))",
        );
        values.extend([
            Value::Real(score),
            Value::Real(score),
            Value::Integer(tie_priority),
            Value::Integer(tie_priority),
            Value::Text(start_after.day.clone()),
            Value::Text(start_after.day.clone()),
            Value::Text(start_after.path.clone()),
            Value::Text(start_after.path.clone()),
            Value::Integer(start_after.idx),
        ]);
    } else {
        clause.push_str(
            " AND (COALESCE(day, '') < ? OR (COALESCE(day, '') = ? AND (path < ? OR (path = ? AND idx < ?))))",
        );
        values.extend([
            Value::Text(start_after.day.clone()),
            Value::Text(start_after.day.clone()),
            Value::Text(start_after.path.clone()),
            Value::Text(start_after.path.clone()),
            Value::Integer(start_after.idx),
        ]);
    }
}

/// Return whether one exact journal path and chunk index are represented in the index.
pub fn hit_at(
    journal: &Path,
    boundary: QueryBoundary,
    path: &str,
    idx: i64,
) -> Result<bool, IndexAccessError> {
    if matches!(boundary, QueryBoundary::Connection(_)) {
        return Err(IndexAccessError::ConnectionCorpusRefusal(
            ConnectionCorpusRefusal::HitAt,
        ));
    }
    let mut connection = open_index_reader(journal, &boundary)?;
    connection.hit_at(path, idx)
}

/// Return the distinct nonempty indexed agents. Search never calls this query.
pub fn agents(journal: &Path, boundary: QueryBoundary) -> Result<Vec<String>, IndexAccessError> {
    if matches!(boundary, QueryBoundary::Connection(_)) {
        return Err(IndexAccessError::ConnectionCorpusRefusal(
            ConnectionCorpusRefusal::Agents,
        ));
    }
    let mut connection = open_index_reader(journal, &boundary)?;
    connection.agents()
}

/// Return the dated span of a nonempty index.
pub fn coverage(
    journal: &Path,
    boundary: QueryBoundary,
) -> Result<CoverageResponse, IndexAccessError> {
    if matches!(boundary, QueryBoundary::Connection(_)) {
        return Err(IndexAccessError::ConnectionCorpusRefusal(
            ConnectionCorpusRefusal::CoverageSpan,
        ));
    }
    let mut connection = open_index_reader(journal, &boundary)?;
    let mut coverage = connection.coverage()?;
    coverage.degraded = connection.index_degraded()?;
    Ok(coverage)
}

/// Return the canonical entity IDs represented by indexed entity-search rows.
pub fn indexed_entity_ids(
    journal: &Path,
    boundary: QueryBoundary,
) -> Result<BTreeSet<String>, IndexAccessError> {
    if matches!(boundary, QueryBoundary::Connection(_)) {
        return Err(IndexAccessError::ConnectionCorpusRefusal(
            ConnectionCorpusRefusal::IndexedEntityIds,
        ));
    }
    let mut connection = open_index_reader(journal, &boundary)?;
    connection.indexed_entity_ids()
}

fn search_on_connection(
    connection: &mut QueryConnection,
    request: &SearchRequest,
    reference_date: Date,
    compilation: crate::QueryCompilation,
) -> Result<SearchResponse, IndexAccessError> {
    let cleaned_query = compilation.temporal.remaining_text.clone();
    let word_coverage = connection.word_coverage(&cleaned_query)?;
    let (plan, retry) = resolve_plan(connection, request, reference_date, compilation)?;
    let relaxed = retry.is_some();
    let order = order_for_plan(plan.has_live_match_expression);
    let results = connection.fetch_hits(&plan, request.limit, request.offset, order)?;
    let results = if let Some(journal) = connection.journal_root() {
        let mut filtered = Vec::with_capacity(results.len());
        let mut source_checks = BTreeMap::new();
        for hit in results {
            if solstone_core_format::content::screen_text::is_screen_text_path(&hit.metadata.path)
                && !*source_checks
                    .entry((
                        hit.metadata.path.clone(),
                        hit.metadata.source_digest.clone(),
                    ))
                    .or_insert_with(|| {
                        solstone_core_indexer_store::screen_text_current_digest(
                            &connection.connection,
                            journal,
                            &hit.metadata.path,
                        )
                        .ok()
                        .flatten()
                        .is_some_and(|digest| Some(&digest) == hit.metadata.source_digest.as_ref())
                    })
            {
                continue;
            }
            filtered.push(hit);
        }
        filtered
    } else {
        results
    };
    let counts = request
        .counts
        .then(|| connection.aggregate_counts(&plan, relaxed))
        .transpose()?;
    Ok(SearchResponse {
        results,
        order,
        relaxed,
        total: counts.as_ref().map(|value| value.total),
        counts,
        reason: None,
        degraded: connection.degraded_for_query(&word_coverage)?,
        cleaned_query,
    })
}

/// The plan that answers a search, and the words it looked for if that took a retry.
fn resolve_plan(
    connection: &mut QueryConnection,
    request: &SearchRequest,
    reference_date: Date,
    compilation: crate::QueryCompilation,
) -> Result<(SqlPlan, Option<String>), IndexAccessError> {
    connection.set_body_entries(if request.body_owner_words {
        BodyEntries::All
    } else {
        BodyEntries::None
    });
    resolve_plan_with_boundary(
        connection,
        request,
        reference_date,
        compilation,
        None,
        false,
        None,
    )
}

#[derive(Clone, Debug)]
pub(crate) struct CalendarQueryFilter {
    version: Option<CalendarVersion>,
    changed_to_iso: Option<String>,
    reject_all: bool,
}

impl CalendarQueryFilter {
    fn from_request(request: &ConnectionSearchRequest, has_calendar_hits_table: bool) -> Self {
        if !has_calendar_hits_table {
            return Self {
                version: None,
                changed_to_iso: None,
                reject_all: true,
            };
        }
        let changed_to_iso = match request.calendar_changed_to.as_deref() {
            Some(raw) => match calendar_day_iso(raw) {
                Some(iso) => Some(iso),
                None => {
                    return Self {
                        version: None,
                        changed_to_iso: None,
                        reject_all: true,
                    };
                }
            },
            None => None,
        };
        Self {
            version: request.calendar_version,
            changed_to_iso,
            reject_all: false,
        }
    }
}

/// Normalize a validated calendar day (`YYYYMMDD` or `YYYY-MM-DD`) into
/// `YYYY-MM-DD` for lexical prefix comparison against RFC 3339 `changed_at`.
fn calendar_day_iso(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if !trimmed.is_ascii() {
        return None;
    }
    let compact = if trimmed.len() == 8 && trimmed.bytes().all(|b| b.is_ascii_digit()) {
        trimmed.to_owned()
    } else if trimmed.len() == 10 && trimmed.as_bytes()[4] == b'-' && trimmed.as_bytes()[7] == b'-'
    {
        let mut digits = String::with_capacity(8);
        digits.push_str(&trimmed[0..4]);
        digits.push_str(&trimmed[5..7]);
        digits.push_str(&trimmed[8..10]);
        if !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        digits
    } else {
        return None;
    };
    let date = solstone_core_time::parse_day(&compact)?;
    Some(format!(
        "{:04}-{:02}-{:02}",
        date.year(),
        date.month(),
        date.day()
    ))
}

fn resolve_plan_with_boundary(
    connection: &mut QueryConnection,
    request: &SearchRequest,
    reference_date: Date,
    compilation: crate::QueryCompilation,
    boundary: Option<&ConnectionBoundary>,
    speech_lines_only: bool,
    calendar_filter: Option<&CalendarQueryFilter>,
) -> Result<(SqlPlan, Option<String>), IndexAccessError> {
    let words =
        matching::words_available(&connection.connection, &compilation.temporal.remaining_text)
            .map_err(|error| connection.classify(error))?;
    let options = PlanOptions {
        boundary,
        speech_lines_only,
        calendar_filter,
        words_available: words,
        activity_text: connection.activity_text,
    };
    let mut plan = plan_with_options(
        compilation.outcome.clone(),
        &compilation.temporal,
        request,
        options,
    );
    let mut retried = None;
    // A date browse has no words to relax. Probing it would run the same
    // scan again, including every live admission, before fetching the page.
    if request.relax
        && !compilation.temporal.remaining_text.trim().is_empty()
        && !connection.any_row(&plan)?
        && let Some((words, candidate)) =
            relaxed_plan(connection, &compilation, request, reference_date, options)?
    {
        plan = candidate;
        retried = Some(words);
    }
    Ok((plan, retried))
}

/// Derive ordering only from the final plan's executable MATCH state.
pub(crate) fn order_for_plan(has_live_match_expression: bool) -> Order {
    if has_live_match_expression {
        Order::Relevance
    } else {
        Order::Recency
    }
}

pub(crate) fn plan_from_outcome(
    outcome: CompileOutcome,
    temporal: &TemporalExtraction,
    request: &SearchRequest,
) -> SqlPlan {
    plan_with_options(outcome, temporal, request, PlanOptions::default())
}

#[derive(Clone, Copy, Default)]
pub(super) struct PlanOptions<'a> {
    boundary: Option<&'a ConnectionBoundary>,
    speech_lines_only: bool,
    calendar_filter: Option<&'a CalendarQueryFilter>,
    words_available: bool,
    activity_text: bool,
}

pub(super) fn plan_with_options(
    outcome: CompileOutcome,
    temporal: &TemporalExtraction,
    request: &SearchRequest,
    options: PlanOptions<'_>,
) -> SqlPlan {
    let PlanOptions {
        boundary,
        speech_lines_only,
        calendar_filter,
        words_available,
        activity_text,
    } = options;
    let predicate = QueryPredicate::new(outcome, temporal, predicate_input(request));
    let mut plan = match &predicate.outcome {
        CompileOutcome::Compiled { expression } => SqlPlan {
            where_clause: MATCH_CLAUSE.to_string(),
            params: vec![expression.clone()],
            has_live_match_expression: true,
            key: None,
        },
        CompileOutcome::NoInput
        | CompileOutcome::FiltersOnly
        | CompileOutcome::NoTokenizableTerm => SqlPlan {
            where_clause: "1=1".to_string(),
            params: Vec::new(),
            has_live_match_expression: false,
            key: None,
        },
    };
    let words = words_available
        && plan.params.first().is_some_and(|expression| {
            solstone_core_indexer_store::word_search::uses_word_search(expression)
        });
    if boundary.is_some() && !words {
        plan.key = Some(KeyPlan {
            match_expression: match &predicate.outcome {
                CompileOutcome::Compiled { expression } => Some(expression.clone()),
                _ => None,
            },
            clause: "1=1".to_string(),
            params: Vec::new(),
        });
    }
    // Reject unrelated days before opening source files for live checks.
    // MATCH stays first so the keyed plans can split off its binding.
    append_filters(&mut plan, &predicate);
    if speech_lines_only {
        push_keyed(
            &mut plan,
            " AND solstone_is_audio_transcript(chunks.path)",
            &[],
        );
    }
    if let Some(filter) = calendar_filter {
        append_calendar_filter(&mut plan, filter);
    }
    if let Some(key) = &mut plan.key {
        key.clause = visible_keys(&key.clause);
    }
    plan.where_clause = visible_rows(&plan.where_clause);
    // Both admissions read a row's words, so the keys can't apply them: a
    // candidate the keys pick is admitted or not with its row.
    if boundary.is_none() && !request.glow_owner_text {
        push_keyed(&mut plan, " AND chunks.path NOT GLOB '*/glow.json'", &[]);
    } else {
        plan.where_clause.push_str(" AND (chunks.path NOT GLOB '*/glow.json' OR solstone_current_glow_chunk(chunks.path,chunks.idx,chunks.content))");
    }
    if request.without_entity_entries {
        push_keyed(
            &mut plan,
            " AND chunks.path NOT GLOB 'entity_search:*'",
            &[],
        );
    }
    if boundary.is_none() {
        use crate::TransactionSearch;
        match request.transactions {
            TransactionSearch::Exclude => push_keyed(
                &mut plan,
                " AND NOT solstone_is_transaction(chunks.path)",
                &[],
            ),
            TransactionSearch::Only => {
                push_keyed(&mut plan, " AND solstone_is_transaction(chunks.path)", &[])
            }
            TransactionSearch::All => {}
        }
        if request.transactions != TransactionSearch::Exclude {
            append_transaction_filter(&mut plan, &temporal.remaining_text, words);
        }
    }
    plan.where_clause.push_str(POSSIBLE_NAME_ROWS_ADMITTED);
    plan.where_clause.push_str(BODY_ENTRY_ROWS_ADMITTED);
    if speech_lines_only {
        plan.where_clause.push_str(SPEECH_LINE_ROWS_ADMITTED);
    }
    if let Some(boundary) = boundary {
        // Empty Photos and Notes queries browse the original items (including week previews).
        let originals_only = boundary.has_kind_filter() && !plan.has_live_match_expression;
        append_connection_prefilter_for_query(
            &mut plan,
            boundary,
            originals_only,
            &temporal.remaining_text,
            words,
        );
    }
    if activity_text
        && let CompileOutcome::Compiled { expression } = &predicate.outcome
        && crate::activity_search::admit(&mut plan, expression, &temporal.remaining_text, words)
    {
        return plan;
    }
    if words {
        plan.where_clause = plan.where_clause.replacen(
            MATCH_CLAUSE,
            &matching::predicate(&plan.params[0], true),
            1,
        );
        let bindings = matching::bindings(&plan.params[0], true);
        plan.params.splice(..1, bindings);
    } else if plan.has_live_match_expression {
        // No row has word postings to search, so this is the base index's side.
        plan.params
            .splice(..1, matching::bindings(&plan.params[0], false));
        if let Some(expression) = plan
            .key
            .as_mut()
            .and_then(|key| key.match_expression.as_mut())
        {
            expression.clone_from(&plan.params[0]);
        }
    }
    plan
}

fn append_calendar_filter(plan: &mut SqlPlan, filter: &CalendarQueryFilter) {
    if filter.reject_all {
        push_keyed(plan, " AND 0", &[]);
        return;
    }
    let mut clause = String::from(
        " AND EXISTS (SELECT 1 FROM calendar_hits ch WHERE ch.rowid=chunks.rowid AND ch.path=chunks.path AND ch.idx=chunks.idx",
    );
    let mut params = Vec::new();
    if let Some(version) = filter.version {
        clause.push_str(" AND ch.version=?");
        params.push(version.as_str().to_owned());
    }
    if let Some(changed_to_iso) = &filter.changed_to_iso {
        clause.push_str(
            " AND substr(ch.changed_at, 1, 10) GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]' AND substr(ch.changed_at, 1, 10)<=?",
        );
        params.push(changed_to_iso.clone());
    }
    clause.push(')');
    push_keyed(plan, &clause, &params);
}

fn predicate_input(request: &SearchRequest) -> PredicateInput {
    PredicateInput {
        day: request.day.clone(),
        day_from: request.day_from.clone(),
        day_to: request.day_to.clone(),
        facet: request.facet.clone(),
        agent: request.agent.clone(),
        stream: request.stream.clone(),
        time_bucket: request.time_bucket.clone(),
    }
}

fn append_filters(plan: &mut SqlPlan, predicate: &QueryPredicate) {
    // `facet` is a lowercased chunks path-shape filter. It intersects the
    // boundary; a facet outside scope is indistinguishable from no such facet.
    match &predicate.effective_date {
        EffectiveDateConstraint::None => {}
        EffectiveDateConstraint::Exact(day) => append_keyed_filter(plan, "day=?", day.clone()),
        EffectiveDateConstraint::Range { day_from, day_to } => {
            if let Some(day_from) = day_from {
                append_keyed_filter(plan, "day>=?", day_from.clone());
            }
            if let Some(day_to) = day_to {
                append_keyed_filter(plan, "day<=?", day_to.clone());
            }
        }
    }
    if let Some(facet) = &predicate.facet {
        append_filter(plan, "facet=?", facet.clone());
    }
    if let Some(agent) = &predicate.agent {
        append_filter(plan, "agent=?", agent.clone());
    }
    if let Some(stream) = &predicate.stream {
        append_filter(plan, "stream=?", stream.clone());
    }
    if let Some(time_bucket) = &predicate.time_bucket {
        append_filter(plan, "time_bucket=?", time_bucket.clone());
    }
}

fn append_connection_prefilter(
    plan: &mut SqlPlan,
    boundary: &ConnectionBoundary,
    originals_only: bool,
) {
    append_connection_prefilter_for_query(plan, boundary, originals_only, "", false)
}

fn classification_filter(boundary: &ConnectionBoundary) -> (String, Vec<String>) {
    if boundary.categories().is_empty()
        || matches!(boundary.scope(), ConnectionScope::ChosenFacets { ids } if ids.is_empty())
    {
        return ("0".into(), Vec::new());
    }
    let categories: Vec<_> = boundary
        .categories()
        .iter()
        .filter(|category| boundary.selects_kind(**category))
        .map(|category| category.as_str().to_owned())
        .collect();
    if categories.is_empty() {
        return ("0".into(), Vec::new());
    }
    let placeholders = category_placeholders(categories.len());
    let mut clause = format!(
        "cc.eligible=1 AND cc.unclassified=0 AND (solstone_is_topic(cc.path) OR solstone_indexed_permission(cc.path,cc.category) IN ({placeholders}))"
    );
    // Require the child before a match can consume a slot, influence
    // relaxation or earn a count. A legacy text import's summary may also
    // resolve to transactions through its manifest.
    if !boundary
        .categories()
        .contains(&AdmittedCategory::TransactionRows)
        && boundary
            .categories()
            .contains(&AdmittedCategory::Transactions)
    {
        clause.push_str(" AND (cc.path GLOB '*/transaction_summary.md' OR solstone_indexed_permission(cc.path,cc.category) IS NOT 'transactions')");
    }
    let mut params = categories;
    append_facet_scope(boundary, &mut clause, &mut params);
    (clause, params)
}

fn append_connection_prefilter_for_query(
    plan: &mut SqlPlan,
    boundary: &ConnectionBoundary,
    originals_only: bool,
    query: &str,
    words: bool,
) {
    let (filter, params) = classification_filter(boundary);
    if params.is_empty() {
        push_keyed(plan, " AND 0", &[]);
        return;
    }
    let clause = format!(
        "EXISTS (SELECT 1 FROM chunk_classification cc WHERE cc.path=chunks.path AND {filter})"
    );
    push_keyed(plan, &format!(" AND {clause}"), &params);
    if boundary.facet_filter().is_some() {
        // Check live assignments before admitting a row, including for
        // relaxation and body hints. Sorting keys must not open every match's file.
        plan.where_clause
            .push_str(" AND solstone_live_scope(chunks.path,chunks.stream)");
    }
    let grant = kind_mask(boundary.categories().iter().copied());
    let selection = kind_mask(boundary.categories().iter().copied().filter(|kind| {
        boundary.selects_kind(*kind)
            && !(originals_only
                && matches!(kind, AdmittedCategory::Notes | AdmittedCategory::Photos))
    }));
    let has_kind_filter = i64::from(boundary.has_kind_filter());
    plan.where_clause.push_str(&format!(
        " AND CASE WHEN solstone_is_topic(chunks.path)
          THEN solstone_current_topic_chunk(chunks.path,chunks.idx,chunks.content,{grant},{selection},{has_kind_filter})
          ELSE 1 END"
    ));
    plan.where_clause.push_str(" AND (chunks.path NOT GLOB 'imports/*/summary.md' OR solstone_current_summary_chunk(chunks.path,chunks.idx,chunks.content))");
    if !boundary
        .categories()
        .contains(&AdmittedCategory::Transcripts)
    {
        push_keyed(
            plan,
            " AND solstone_extra_permission(chunks.path) != 'transcripts'",
            &[],
        );
    }
    if boundary.has_kind_filter() || !boundary.categories().contains(&AdmittedCategory::Messages) {
        push_keyed(
            plan,
            " AND solstone_extra_permission(chunks.path) != 'messages'",
            &[],
        );
    }
    if boundary
        .categories()
        .contains(&AdmittedCategory::Transactions)
    {
        if boundary.checks_transaction_scope() {
            // The cached assignment can outlive the source's facet file.
            // Reject it before a row can affect counts or the recall ladder.
            push_keyed(
                plan,
                " AND (NOT solstone_is_transaction(chunks.path) OR solstone_live_scope(chunks.path,chunks.stream))",
                &[],
            );
        }
        append_transaction_filter(plan, query, words);
    }
}

// Both the ranked query and the withheld-body probe use cc for the
// classification. Apply the grant and selection before counting or relaxing.
fn append_facet_scope(
    boundary: &ConnectionBoundary,
    clause: &mut String,
    params: &mut Vec<String>,
) {
    if let ConnectionScope::ChosenFacets { ids } = boundary.scope() {
        let placeholders = category_placeholders(ids.len());
        clause.push_str(" AND ((cc.basis='facet_owned' AND EXISTS (SELECT 1 FROM chunk_classification_facets cf WHERE cf.path=cc.path AND cf.facet_id IN (");
        clause.push_str(&placeholders);
        clause.push_str("))) OR (cc.basis='segment_assigned' AND EXISTS (SELECT 1 FROM chunk_classification_facets cf WHERE cf.path=cc.path) AND NOT EXISTS (SELECT 1 FROM chunk_classification_facets cf WHERE cf.path=cc.path AND cf.facet_id NOT IN (");
        clause.push_str(&placeholders);
        clause.push_str("))))");
        for _ in 0..2 {
            params.extend(ids.iter().cloned());
        }
    }

    if let Some(facet) = boundary.facet_filter() {
        clause.push_str(" AND cc.basis IN ('facet_owned','segment_assigned') AND EXISTS (SELECT 1 FROM chunk_classification_facets cf WHERE cf.path=cc.path AND cf.facet_id=?)");
        params.push(facet.to_owned());
    }
}

/// Append one clause, over the keys alone, to both the plan and its keys.
fn push_keyed(plan: &mut SqlPlan, clause: &str, params: &[String]) {
    plan.where_clause.push_str(clause);
    plan.params.extend(params.iter().cloned());
    if let Some(key) = &mut plan.key {
        key.clause.push_str(clause);
        key.params.extend(params.iter().cloned());
    }
}

/// A keyed plan's match expression, and its clause and parameters without the
/// match, for checking rows the match already picked. `None` when the plan
/// has no match, or its clause doesn't start with it.
fn keyed_row_clause<'a>(
    plan: &'a SqlPlan,
    key: &'a KeyPlan,
) -> Option<(&'a String, String, &'a [String])> {
    let expression = key.match_expression.as_ref()?;
    let rest = plan.where_clause.strip_prefix(MATCH_CLAUSE)?;
    (plan.params.first() == Some(expression))
        .then(|| (expression, format!("1=1{rest}"), &plan.params[1..]))
}

fn append_keyed_filter(plan: &mut SqlPlan, clause: &str, value: String) {
    push_keyed(plan, &format!(" AND {clause}"), &[value]);
}

fn category_placeholders(count: usize) -> String {
    std::iter::repeat_n("?", count)
        .collect::<Vec<_>>()
        .join(", ")
}

fn kind_mask(kinds: impl IntoIterator<Item = AdmittedCategory>) -> i64 {
    kinds
        .into_iter()
        .fold(0, |mask, kind| mask | (1 << kind as u32))
}

// The key-only plan cannot read content. Apply this to the full row,
// including direct entry reads, alongside the existing live admissions.
fn append_transaction_filter(plan: &mut SqlPlan, query: &str, words: bool) {
    let filter = if plan.has_live_match_expression && query.contains(['.', ',']) {
        crate::atomize::transaction_amount(query, &plan.params[0])
    } else {
        None
    };
    let amount = filter.map(|(amount, candidate)| {
        if candidate != plan.params[0] {
            // Expand candidates for typed rows only. Other kinds must still
            // match the unmodified query, including its relaxation rules.
            let original = plan.params[0].clone();
            let expanded = format!("({original}) OR ({candidate})");
            plan.params[0] = expanded.clone();
            if let Some(key) = &mut plan.key {
                key.match_expression = Some(expanded);
            }
            let original_predicate = if words {
                matching::predicate(&original, true)
            } else {
                "chunks.rowid IN (SELECT rowid FROM chunks WHERE chunks MATCH ?)".to_owned()
            };
            plan.where_clause.push_str(&format!(
                " AND (chunks.path GLOB '*/transaction_rows.jsonl' OR {original_predicate})"
            ));
            plan.params.extend(matching::bindings(&original, words));
        }
        amount
    });
    plan.where_clause.push_str(
        " AND (NOT (chunks.path GLOB '*/transaction_rows.jsonl' \
         OR chunks.path GLOB '*/transaction_summary.md' \
         OR chunks.path GLOB '*/transaction_transcript.md') \
         OR solstone_current_transaction(chunks.path,chunks.idx,chunks.content,",
    );
    if let Some(amount) = amount {
        plan.where_clause.push_str("?))");
        plan.params.push(amount);
    } else {
        plan.where_clause.push_str("NULL))");
    }
}

fn register_indexed_permissions(
    connection: &Connection,
    journal: Option<PathBuf>,
) -> rusqlite::Result<()> {
    use solstone_core_format::content::kinds::{
        additional_indexed_permission, agent_indexed_permission,
    };
    use solstone_core_format::content::topics::{TopicDocument, segment_path};
    connection.create_scalar_function(
        "solstone_is_topic",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_DIRECTONLY,
        |ctx| Ok(segment_path(ctx.get_raw(0).as_str()?).is_some()),
    )?;
    connection.create_scalar_function(
        "solstone_is_transaction",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_DIRECTONLY,
        |ctx| {
            Ok(solstone_core_format::content::transactions::is_transaction(
                ctx.get_raw(0).as_str()?,
            ))
        },
    )?;
    let transaction_root = journal.clone();
    connection.create_scalar_function(
        "solstone_current_transaction",
        4,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |ctx| {
            let path = ctx.get_raw(0).as_str()?;
            let idx = ctx.get_raw(1).as_i64()?;
            let text = ctx.get_raw(2).as_str()?;
            Ok(transaction_root.as_ref().is_some_and(|root| {
                solstone_core_indexer_store::scan::current_transaction_chunk(
                    root,
                    path,
                    idx,
                    text,
                    ctx.get_raw(3).as_str().ok(),
                )
            }))
        },
    )?;
    let glow_root = journal.clone();
    connection.create_scalar_function(
        "solstone_current_glow_chunk",
        3,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |ctx| {
            let path = ctx.get_raw(0).as_str()?;
            let idx = ctx.get_raw(1).as_i64()?;
            let text = ctx.get_raw(2).as_str()?;
            Ok(glow_root.as_ref().is_some_and(|root| {
                solstone_core_indexer_store::scan::current_glow_chunk(root, path, idx, text)
            }))
        },
    )?;
    let topic_root = journal.clone();
    let last_topic = std::cell::RefCell::new(None::<(String, Option<i64>, Option<TopicDocument>)>);
    connection.create_scalar_function(
        "solstone_current_topic_chunk",
        6,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |ctx| {
            let path = ctx.get_raw(0).as_str()?;
            let index = ctx.get_raw(1).as_i64()?;
            let text = ctx.get_raw(2).as_str()?;
            let grant = ctx.get_raw(3).as_i64()?;
            let selection = ctx.get_raw(4).as_i64()?;
            let has_kind_filter = ctx.get_raw(5).as_i64()? != 0;
            if has_kind_filter && selection == 0 {
                return Ok(false);
            }
            let selected = has_kind_filter.then_some(selection);
            let mut last = last_topic.borrow_mut();
            if !last
                .as_ref()
                .is_some_and(|(old, filter, _)| old == path && *filter == selected)
            {
                *last = Some((
                    path.to_owned(),
                    selected,
                    topic_root.as_deref().and_then(|root| {
                        TopicDocument::read_for_search(root, path, has_kind_filter, |kind| {
                            kind_mask([kind]) & selection != 0
                        })
                    }),
                ));
            }
            Ok(last
                .as_ref()
                .and_then(|(_, _, doc)| doc.as_ref())
                .is_some_and(|doc| {
                    let required = kind_mask(doc.required_kinds());
                    required & grant == required
                        && doc.matches_kind_filter(has_kind_filter, |kind| {
                            kind_mask([kind]) & selection != 0
                        })
                        && doc.matches_chunk(path, index, text)
                }))
        },
    )?;
    // The same path may back many indexed chunks. Cache only within this
    // reader, as with body import manifests before the other kinds were added.
    let summary_root = journal.clone();
    // Chunks for the same file can satisfy several terms. Retain only the
    // last file in this connection, independently of how many imports exist.
    let last_summary = std::cell::RefCell::new(
        None::<(
            String,
            Option<Vec<solstone_core_format::chunker::MarkdownChunk>>,
        )>,
    );
    connection.create_scalar_function(
        "solstone_current_summary_chunk",
        3,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |ctx| {
            let path = ctx.get_raw(0).as_str()?;
            let index = usize::try_from(ctx.get_raw(1).as_i64()?).ok();
            let text = ctx.get_raw(2).as_str()?;
            let mut last = last_summary.borrow_mut();
            if !last.as_ref().is_some_and(|(old, _)| old == path) {
                *last = Some((
                    path.to_owned(),
                    summary_root.as_deref().and_then(|root| {
                        solstone_core_format::content::kinds::current_import_summary_chunks(
                            root, path,
                        )
                    }),
                ));
            }
            Ok(last
                .as_ref()
                .and_then(|(_, chunks)| chunks.as_ref()?.get(index?))
                .is_some_and(|chunk| chunk.markdown.trim() == text))
        },
    )?;
    // Only import summaries consult a manifest. Other permissions are
    // pure path lookups. Keep adjacent chunks cheap without retaining
    // the entire file list during a sparse browse.
    let summaries = std::cell::RefCell::new(BTreeMap::new());
    let last_path = std::cell::RefCell::new((String::new(), None));
    connection.create_scalar_function(
        "solstone_indexed_permission",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |context| {
            let path = context.get_raw(0).as_str()?;
            let stored = context
                .get_raw(1)
                .as_str()
                .ok()
                .and_then(crate::types::category_from_sql_name);
            let Some(_stored) = stored else {
                return Ok(None);
            };
            let mut last = last_path.borrow_mut();
            if last.0 != path {
                last.1 = if path.ends_with("summary.md") {
                    *summaries
                        .borrow_mut()
                        .entry(path.to_owned())
                        .or_insert_with(|| agent_indexed_permission(journal.as_deref(), path))
                } else {
                    agent_indexed_permission(journal.as_deref(), path)
                };
                path.clone_into(&mut last.0);
            }
            let category = last.1;
            Ok(category.map(AdmittedCategory::as_str))
        },
    )?;
    connection.create_scalar_function(
        "solstone_extra_permission",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_DIRECTONLY,
        |context| {
            Ok(additional_indexed_permission(context.get_raw(0).as_str()?)
                .map_or("", AdmittedCategory::as_str))
        },
    )?;
    connection.create_scalar_function(
        "solstone_relevance_collapse_key",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_DIRECTONLY,
        |context| match context.get_raw(0).as_str() {
            Ok(path) => Ok(relevance_collapse_key(path).map(str::to_owned)),
            Err(_) => Ok(None),
        },
    )?;
    // Adjacent speech chunks share the same file. Classification is a pure
    // path operation; never cache the live speaker or transcript decision.
    let last_audio = std::cell::RefCell::new(None::<(String, bool)>);
    connection.create_scalar_function(
        "solstone_is_audio_transcript",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_DIRECTONLY,
        move |context| {
            let Ok(path) = context.get_raw(0).as_str() else {
                return Ok(false);
            };
            let mut last = last_audio.borrow_mut();
            if let Some((previous, answer)) = last.as_ref()
                && previous == path
            {
                return Ok(*answer);
            }
            let answer = solstone_core_format::content::is_audio_transcript_path(path);
            *last = Some((path.to_owned(), answer));
            Ok(answer)
        },
    )?;
    connection.create_scalar_function(
        "solstone_relevance_tie_priority",
        1,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_DIRECTONLY,
        |context| match context.get_raw(0).as_str() {
            Ok(path) => Ok(relevance_tie_priority(path)),
            Err(_) => Ok(2_i64),
        },
    )
}

fn append_filter(plan: &mut SqlPlan, clause: &str, value: String) {
    plan.where_clause.push_str(" AND ");
    plan.where_clause.push_str(clause);
    plan.params.push(value);
}

pub(crate) struct SqlPlan {
    pub(crate) where_clause: String,
    pub(crate) params: Vec<String>,
    pub(crate) has_live_match_expression: bool,
    /// For a connection's search: what of `where_clause` the chunk path
    /// lookup's keys (path, day and position) can decide alone. The rows it
    /// admits include every row the plan admits, so it can pick candidates
    /// in recency order without reading their words, and the plan itself
    /// still decides each one.
    pub(crate) key: Option<KeyPlan>,
}

pub(crate) struct KeyPlan {
    pub(crate) match_expression: Option<String>,
    pub(crate) clause: String,
    pub(crate) params: Vec<String>,
}

const FIRST_RELEVANCE_WINDOW: usize = 256;

/// An opaque resolved query plan.
pub struct SearchPlan(pub(crate) SqlPlan);

/// Resolved counts and corresponding opaque query plan.
pub struct ResolvedCounts {
    pub counts: CountsResponse,
    pub plan: SearchPlan,
    /// The words that plan looks for, which a retry can leave some of out.
    pub words: SearchedWords,
}

/// A shared reader session for owner index queries.
pub struct OwnerIndex {
    pub(crate) connection: QueryConnection,
}

/// Open an owner index reader session.
pub fn open_owner_index(
    journal_root: &Path,
    _boundary: OwnerBoundary,
) -> Result<OwnerIndex, IndexAccessError> {
    let connection = open_index_reader(journal_root, &QueryBoundary::Owner)?;
    Ok(OwnerIndex { connection })
}

/// What a match says, so another that says the same on its day can be told from
/// one that doesn't.
#[derive(Default)]
pub struct Said {
    /// Matches that share one of these say the same.
    pub keys: Vec<String>,
    /// When it was said, where that is known.
    pub time: Option<String>,
    /// The moment it was kept in, when that moment is one hit however many of
    /// its entries match.
    pub moment: Option<String>,
    /// The row of its day's map that shows it, for an entry of a day's places.
    pub location_key: Option<String>,
}

/// What a match says, or nothing for one that is always a hit of its own.
pub type SaidBy<'a> = dyn Fn(&SearchHit) -> Option<Said> + 'a;

/// A match's clock and source, including a screen group's offset when indexed
/// and a place's row on the map.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct SaidAt {
    pub time: String,
    pub path: String,
    pub group_offset_ms: Option<i64>,
    pub location_key: Option<String>,
}

/// One day's hits, best first.
#[derive(Default)]
pub struct DayHits {
    pub day: String,
    pub hits: Vec<SearchHit>,
    /// By the row of a hit: when and where it was said, the hit's own first.
    pub said_at: BTreeMap<i64, Vec<SaidAt>>,
    /// By the row of a hit: the agent and path of each other match in its
    /// moment that says something else, best first.
    pub beside: BTreeMap<i64, Vec<(String, String)>>,
    /// How many matches say what a better one on their day says, or are in its
    /// moment, whether or not that one is among the hits.
    pub repeats: u64,
    /// How many matches were read and left out because their screen entry has
    /// changed since it was indexed.
    pub out_of_date: u64,
}

/// How many of a day's matches are read to find what they say. It is the same
/// for any limit, so a day has one count of its repeats.
const LOOK_FOR_REPEATS: usize = 1000;

/// One day as its matches are read.
struct DayRead {
    found: DayHits,
    /// What has been said so far, each with its place in `shown`.
    said: HashMap<String, usize>,
    /// The moments met so far, each with its place in `shown`.
    moments: HashMap<String, usize>,
    /// The hit that shows each thing said, if one does.
    shown: Vec<Option<i64>>,
    looked: usize,
    done: bool,
}

impl DayRead {
    fn of(found: DayHits) -> Self {
        Self {
            found,
            said: HashMap::new(),
            moments: HashMap::new(),
            shown: Vec::new(),
            looked: 0,
            done: false,
        }
    }
}

fn without_repeats(days: Vec<DayHits>) -> Vec<(String, Vec<SearchHit>)> {
    days.into_iter().map(|day| (day.day, day.hits)).collect()
}

impl OwnerIndex {
    /// Let this session's searches and counts return the possible-name rows
    /// `admission` admits. Until then, they return none.
    pub fn admit_possible_names(
        &mut self,
        admission: PossibleNameAdmission,
    ) -> Result<(), IndexAccessError> {
        self.connection.admit_possible_names(admission)
    }

    /// Check the source identity captured with a screen-text hit before release.
    /// Ordinary families retain their existing release rules.
    pub fn screen_text_hit_current(&self, hit: &SearchHit) -> bool {
        if !solstone_core_format::content::screen_text::is_screen_text_path(&hit.metadata.path) {
            return true;
        }
        let Some(journal) = self.connection.journal_root() else {
            return false;
        };
        solstone_core_indexer_store::screen_text_current_digest(
            &self.connection.connection,
            journal,
            &hit.metadata.path,
        )
        .ok()
        .flatten()
        .is_some_and(|digest| Some(&digest) == hit.metadata.source_digest.as_ref())
    }

    /// Search using this reader without opening another SQLite connection.
    ///
    /// Each invocation finishes its statements; it does not retain a read
    /// transaction between calls. Commits to the same index become visible on
    /// the next call. Reopen this session if the index file itself is replaced.
    pub fn search(
        &mut self,
        request: &SearchRequest,
        reference_date: Date,
    ) -> Result<SearchResponse, IndexAccessError> {
        let compilation = journal_query(
            &request.query,
            reference_date,
            self.connection.journal_root(),
        );
        if let Some(response) = untokenizable_response(&compilation) {
            return Ok(response);
        }
        search_on_connection(&mut self.connection, request, reference_date, compilation)
    }

    pub fn resolve_counts(
        &mut self,
        request: &SearchRequest,
        reference: Date,
    ) -> Result<ResolvedCounts, IndexAccessError> {
        let compilation = journal_query(&request.query, reference, self.connection.journal_root());
        if matches!(compilation.outcome, CompileOutcome::NoTokenizableTerm) {
            let plan = plan_from_outcome(compilation.outcome, &compilation.temporal, request);
            return Ok(ResolvedCounts {
                counts: CountsResponse::default(),
                plan: SearchPlan(plan),
                words: SearchedWords::default(),
            });
        }
        let searched = compilation.temporal.remaining_text.clone();
        let word_coverage = self.connection.word_coverage(&searched)?;
        let (plan, retried) = resolve_plan(&mut self.connection, request, reference, compilation)?;
        let mut counts = self.connection.aggregate_counts(&plan, retried.is_some())?;
        counts.degraded = self.connection.degraded_for_query(&word_coverage)?;
        Ok(ResolvedCounts {
            counts,
            plan: SearchPlan(plan),
            words: SearchedWords::of(&retried.unwrap_or(searched)),
        })
    }

    pub fn fetch_day_hits(
        &mut self,
        plan: &SearchPlan,
        days: &[String],
        per_day_limit: usize,
    ) -> Result<Vec<(String, Vec<SearchHit>)>, IndexAccessError> {
        self.connection
            .fetch_day_hits(&plan.0, days, per_day_limit, false, false, None)
            .map(without_repeats)
    }

    pub fn fetch_day_hits_with_passages(
        &mut self,
        plan: &SearchPlan,
        days: &[String],
        limit: usize,
    ) -> Result<Vec<(String, Vec<SearchHit>)>, IndexAccessError> {
        self.connection
            .fetch_day_hits(&plan.0, days, limit, true, false, None)
            .map(without_repeats)
    }

    /// Include each writer's presentation stamp in the same read as its owner-visible row.
    pub fn fetch_localized_day_hits(
        &mut self,
        plan: &SearchPlan,
        days: &[String],
        limit: usize,
    ) -> Result<Vec<(String, Vec<SearchHit>)>, IndexAccessError> {
        self.connection
            .fetch_day_hits(&plan.0, days, limit, true, true, None)
            .map(without_repeats)
    }

    /// An owner's hits, where matches that say the same on one day are one hit,
    /// and so are those of one moment: the best of them, with when and where
    /// each was said and what else matched in the moment. A day is read past its
    /// limit to find them, up to `LOOK_FOR_REPEATS` matches.
    pub fn fetch_day_hits_said_once(
        &mut self,
        plan: &SearchPlan,
        days: &[String],
        limit: usize,
        localized: bool,
        said: &SaidBy<'_>,
    ) -> Result<Vec<DayHits>, IndexAccessError> {
        self.connection
            .fetch_day_hits(&plan.0, days, limit, true, localized, Some(said))
    }

    /// The entities whose search entry holds every word of `name`, each with the
    /// text of one entry. Matches and entity entries are intersected by row id,
    /// so a name found in thousands of ordinary entries reads none of their text.
    pub fn entities_mentioning(
        &self,
        name: &str,
    ) -> Result<BTreeMap<String, String>, IndexAccessError> {
        let expression = crate::atomize::name_terms(name)
            .iter()
            .map(crate::atomize::Term::expression)
            .collect::<Vec<_>>()
            .join(" AND ");
        if expression.is_empty() {
            return Ok(BTreeMap::new());
        }
        self.connection
            .entity_entries(&expression)
            .map_err(|error| self.connection.classify(error))
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn query_counters(&self) -> QueryCounters {
        QueryCounters {
            aggregate_calls: self.connection.aggregate_calls,
            fetch_hits_calls: self.connection.fetch_hits_calls,
            agents_calls: self.connection.agents_calls,
        }
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn inject_aggregate_failure(&mut self) {
        self.connection.injected_aggregate_failure = true;
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn inject_fetch_failure(&mut self) {
        self.connection.injected_fetch_failure = true;
    }

    pub fn raw_connection(&self) -> &Connection {
        &self.connection.connection
    }
}

#[cfg(test)]
impl OwnerIndex {
    pub(crate) fn trace_v2(
        &mut self,
        flags: rusqlite::trace::TraceEventCodes,
        callback: Option<fn(rusqlite::trace::TraceEvent<'_>)>,
    ) {
        self.connection
            .connection
            .trace_v2(flags, callback)
            .expect("set the statement trace");
    }
}

#[derive(Default)]
struct IndexChecks {
    prefix: Option<(EffectiveDateConstraint, Arc<Vec<i64>>)>,
    version: (i64, u64),
    classified: Option<bool>,
    mapped: bool,
    #[cfg(any(test, feature = "test-hooks"))]
    coverage_calls: usize,
    #[cfg(test)]
    mapping_calls: usize,
}

pub(crate) struct QueryConnection {
    checks: std::cell::RefCell<IndexChecks>,
    connection: Connection,
    path: PathBuf,
    activity_text: bool,
    /// What this session's queries do with a body record's entry. The SQL
    /// function reads it, so a long-lived session can change it per request.
    body_entries: Arc<Mutex<BodyEntryState>>,
    #[cfg(any(test, feature = "test-hooks"))]
    aggregate_calls: usize,
    #[cfg(any(test, feature = "test-hooks"))]
    fetch_hits_calls: usize,
    #[cfg(any(test, feature = "test-hooks"))]
    agents_calls: usize,
    #[cfg(any(test, feature = "test-hooks"))]
    injected_aggregate_failure: bool,
    #[cfg(any(test, feature = "test-hooks"))]
    injected_fetch_failure: bool,
}

impl QueryConnection {
    // data_version is comparable only on this SQLite connection. A writer
    // commit invalidates both proofs. Never retain a live admission here.
    fn current_checks(&self) -> Result<std::cell::RefMut<'_, IndexChecks>, IndexAccessError> {
        let version = (
            matching::data_version(&self.connection).map_err(|e| self.classify(e))?,
            self.connection.total_changes(),
        );
        let mut checks = self.checks.borrow_mut();
        if checks.version != version {
            *checks = IndexChecks {
                version,
                #[cfg(any(test, feature = "test-hooks"))]
                coverage_calls: checks.coverage_calls,
                #[cfg(test)]
                mapping_calls: checks.mapping_calls,
                ..Default::default()
            };
        }
        Ok(checks)
    }

    fn admit_activity_text(
        &mut self,
        read: Option<crate::ActivityTextReader>,
    ) -> Result<(), IndexAccessError> {
        if let Some(read) = read
            && self.has_table("activity_provenance")?
        {
            crate::activity_search::register(&self.connection, read)
                .map_err(|error| self.classify(error))?;
            self.activity_text = true;
        }
        Ok(())
    }

    pub(crate) fn journal_root(&self) -> Option<&Path> {
        self.path.parent().and_then(|p| p.parent())
    }

    fn admit_possible_names(
        &mut self,
        admission: PossibleNameAdmission,
    ) -> Result<(), IndexAccessError> {
        register_possible_name_admission(&self.connection, Some(admission))
            .map_err(|error| self.classify(error))
    }

    fn admit_speech_lines(
        &mut self,
        admission: SpeechLineAdmission,
    ) -> Result<(), IndexAccessError> {
        register_speech_line_admission(&self.connection, Some(admission))
            .map_err(|error| self.classify(error))
    }

    fn set_body_entries(&self, entries: BodyEntries) {
        let mut state = self
            .body_entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.entries = entries;
        // A new query reads the journal as it is now.
        state.files.clear();
        state.may_fold = None;
    }

    /// Within one query, ask only after body material or after everything. The
    /// day files it has read stay read.
    fn ask_only_for_body(&self, only: bool) {
        let mut state = self
            .body_entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let BodyEntries::Admitted { only_body, .. } = &mut state.entries {
            *only_body = only;
        }
    }
}

// A previous scan may still hold a purchase's internal Sense projection.
fn visible_keys(clause: &str) -> String {
    format!(
        "{clause} AND NOT ({AUTHORED_CHAT_PATH_PREDICATE}) AND {NOT_AFTER_TODAY} AND {BODY_DATA_ROWS_OPEN} AND path NOT GLOB '*/lunchmoney.*/*/talents/sense.json'"
    )
}

// Only full rows have content. Key-only projections nominate candidates,
// whose rows must still pass this check before they can match or count.
const CURRENT_HIDES: &str = " AND (NOT (chunks.path GLOB 'facets/*/entities/*.jsonl' \
    OR chunks.path GLOB 'facets/*/experiences/*.jsonl' OR chunks.path GLOB 'entity_search:*' \
    OR chunks.path GLOB 'reflections/weekly/*.md') \
    OR solstone_visible_now(chunks.path,chunks.idx,chunks.content))";

fn visible_rows(clause: &str) -> String {
    format!("{}{CURRENT_HIDES}", visible_keys(clause))
}

pub(crate) fn register_visibility(
    connection: &Connection,
    root: Option<PathBuf>,
) -> rusqlite::Result<()> {
    let state = std::cell::RefCell::new(solstone_core_indexer_store::SearchVisibility::default());
    connection.create_scalar_function(
        "solstone_visible_now",
        3,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |ctx| {
            let Some(root) = root.as_deref() else {
                return Ok(false);
            };
            Ok(state.borrow_mut().admits(
                root,
                ctx.get_raw(0).as_str()?,
                ctx.get_raw(1).as_i64()?,
                ctx.get_raw(2).as_str()?,
            ))
        },
    )
}

/// A body window's, a Strava workout's or a body document's row.
macro_rules! body_day_rows {
    () => {
        "(path GLOB '*/import.apple_health/*' OR path GLOB '*/import.oura/*' \
         OR path GLOB '*/import.garmin/*' OR path GLOB '*/import.strava/*' \
         OR path GLOB '[0-9][0-9][0-9][0-9][0-9][0-9][0-9][0-9]/body.md')"
    };
}

/// While the owner's hidden body days can't be read, no body window's,
/// Strava workout's or body document's entry is returned: what is already in
/// the index may be a day the owner hid. Every other row passes untouched.
const BODY_DATA_ROWS_OPEN: &str =
    concat!("(solstone_body_data_open() OR NOT ", body_day_rows!(), ")");

/// Register `solstone_body_data_open()`: whether the owner's hidden body days
/// can be read, asked once when the reader opens.
pub(crate) fn register_body_data_open(
    connection: &Connection,
    journal: Option<&Path>,
) -> rusqlite::Result<()> {
    let open = body_data_open(journal);
    connection.create_scalar_function(
        "solstone_body_data_open",
        0,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_INNOCUOUS,
        move |_| Ok(open),
    )
}

/// Whether the owner's hidden body days can be read; a journal unknown to the
/// reader has none.
fn body_data_open(journal: Option<&Path>) -> bool {
    journal.is_none_or(|journal| {
        solstone_core_format::content::body_hidden_days::read_hidden_days(journal)
            .days()
            .is_some()
    })
}

/// The journal returns nothing dated after today. A day has arrived once it
/// has begun anywhere, so no time zone, travel or changed zone setting hides a
/// real moment. An undated row has no day to be after it. A row dated later
/// stays in the index and is returned once its day arrives.
const NOT_AFTER_TODAY: &str = "(day IS NULL OR day <= solstone_today_anywhere())";

/// The latest calendar day anywhere right now, at UTC+14, as `YYYYMMDD`.
pub fn today_anywhere(now: Timestamp) -> String {
    solstone_core_time::day_key(
        Offset::UTC
            .to_datetime(now + SignedDuration::from_hours(14))
            .date(),
    )
}

#[cfg(test)]
thread_local! {
    /// Lets a test move the clock that readers opened on its thread see.
    pub(crate) static TEST_NOW: std::cell::Cell<Option<Timestamp>> =
        const { std::cell::Cell::new(None) };
}

fn now() -> Timestamp {
    #[cfg(test)]
    if let Some(now) = TEST_NOW.with(std::cell::Cell::get) {
        return now;
    }
    Timestamp::now()
}

/// Register `solstone_today_anywhere()`. It is read once, when the reader
/// opens, so one query sees one day.
pub(crate) fn register_today_anywhere(connection: &Connection) -> rusqlite::Result<()> {
    let today = today_anywhere(now());
    connection.create_scalar_function(
        "solstone_today_anywhere",
        0,
        FunctionFlags::SQLITE_UTF8
            | FunctionFlags::SQLITE_DETERMINISTIC
            | FunctionFlags::SQLITE_INNOCUOUS,
        move |_| Ok(today.clone()),
    )
}

/// A query plan returns a possible-name row only when the session's
/// admission says so. Without one, the function refuses every such row. The
/// path test comes first so no other row pays for the call or its content.
const POSSIBLE_NAME_ROWS_ADMITTED: &str = " AND (chunks.path NOT LIKE '%/talents/possible_names.json' \
     OR solstone_possible_name_admitted(chunks.path, chunks.idx, chunks.content))";
const POSSIBLE_NAME_ADMISSION_FUNCTION: &str = "solstone_possible_name_admitted";

/// Decides whether one indexed possible-name row may be returned: the stored
/// path, chunk index and chunk content. Rows of every other family pass
/// without calling it.
pub type PossibleNameAdmission = std::sync::Arc<dyn Fn(&str, i64, &str) -> bool + Send + Sync>;

fn register_possible_name_admission(
    connection: &Connection,
    admission: Option<PossibleNameAdmission>,
) -> rusqlite::Result<()> {
    connection.create_scalar_function(
        POSSIBLE_NAME_ADMISSION_FUNCTION,
        3,
        // Not deterministic: an admission reads the journal as it is now.
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |context| {
            let path = context.get_raw(0).as_str().unwrap_or_default();
            if !solstone_core_format::content::possible_names::is_possible_names_path(path) {
                return Ok(true);
            }
            let Some(admission) = admission.as_ref() else {
                return Ok(false);
            };
            let idx = match context.get_raw(1) {
                rusqlite::types::ValueRef::Integer(idx) => idx,
                rusqlite::types::ValueRef::Text(text) => {
                    match std::str::from_utf8(text).ok().and_then(|t| t.parse().ok()) {
                        Some(idx) => idx,
                        None => return Ok(false),
                    }
                }
                _ => return Ok(false),
            };
            let content = context.get_raw(2).as_str().unwrap_or_default();
            Ok(admission(path, idx, content))
        },
    )
}

const SPEECH_LINE_ROWS_ADMITTED: &str =
    " AND solstone_speech_line_admitted(chunks.path, chunks.idx, chunks.content)";
const SPEECH_LINE_ADMISSION_FUNCTION: &str = "solstone_speech_line_admitted";

/// Decides whether one indexed audio speech transcript row may be returned:
/// the stored path, chunk index and chunk content.
pub type SpeechLineAdmission = std::sync::Arc<dyn Fn(&str, i64, &str) -> bool + Send + Sync>;

fn register_speech_line_admission(
    connection: &Connection,
    admission: Option<SpeechLineAdmission>,
) -> rusqlite::Result<()> {
    connection.create_scalar_function(
        SPEECH_LINE_ADMISSION_FUNCTION,
        3,
        // Not deterministic: an admission reads the journal as it is now.
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |context| {
            let path = context.get_raw(0).as_str().unwrap_or_default();
            if !solstone_core_format::content::is_audio_transcript_path(path) {
                return Ok(false);
            }
            let Some(admission) = admission.as_ref() else {
                return Ok(false);
            };
            let idx = match context.get_raw(1) {
                rusqlite::types::ValueRef::Integer(idx) => idx,
                rusqlite::types::ValueRef::Text(text) => {
                    match std::str::from_utf8(text).ok().and_then(|t| t.parse().ok()) {
                        Some(idx) => idx,
                        None => return Ok(false),
                    }
                }
                _ => return Ok(false),
            };
            let content = context.get_raw(2).as_str().unwrap_or_default();
            Ok(admission(path, idx, content))
        },
    )
}

/// A query plan returns a body record's entry only as the session's setting
/// says, and a body window's, a body document's or an import summary's row too.
/// The path test comes first, and the function looks at a row's own words before
/// opening any file, so no other row pays for it.
const BODY_ENTRY_ROWS_ADMITTED: &str = concat!(
    " AND ((chunks.path NOT LIKE 'facets/%/activities/%.jsonl' AND NOT ",
    body_day_rows!(),
    " AND chunks.path NOT GLOB 'imports/*/summary.md') \
     OR solstone_body_entry_admitted(chunks.path, chunks.idx, chunks.content))"
);
const BODY_ENTRY_ADMISSION_FUNCTION: &str = "solstone_body_entry_admitted";

/// Decides whether a connection may be given one body record's entry, or one row
/// of a body window, a body day's document or an import's summary: its stored
/// path, position and content.
pub type BodyEntryAdmission = std::sync::Arc<dyn Fn(&str, i64, &str) -> bool + Send + Sync>;

/// What a query does with body records' entries, and the day files it has read
/// so far: many matching rows share a file, and a query reads each one once.
#[derive(Default)]
pub(crate) struct BodyEntryState {
    entries: BodyEntries,
    files: BTreeMap<String, DayFileView>,
    /// Whether a Strava conversion could have left a folded line, asked once.
    may_fold: Option<bool>,
}

/// What a query needs from one activity day file.
///
/// The Strava/superseded sets are loaded first without JSON-parsing files that
/// carry no `"import.strava"` stream marker; the full ordinary-entry rendering
/// and moved-body positions are loaded lazily only when a row actually carries
/// `BODY_ENTRY_LINE`.
struct DayFileView {
    readable: bool,
    strava_loaded: bool,
    /// What a record another now stands for says in the index.
    superseded: BTreeSet<String>,
    /// What an unconverted Strava line says in the index: body data, shown
    /// only to a connection with the body permission.
    strava: BTreeSet<String>,
    /// Loaded on demand when a chunk contains `BODY_ENTRY_LINE`.
    full: Option<FullDayFileView>,
}

struct FullDayFileView {
    /// What the file's other records say in the index, by position.
    ordinary: Vec<String>,
    /// The entry positions of body records that show from another file.
    moved: BTreeSet<usize>,
}

/// What this session's queries do with a body record's entry.
#[derive(Clone, Default)]
pub(crate) enum BodyEntries {
    /// Nothing asked for them: a talent's search, or any new caller.
    #[default]
    None,
    /// The owner's own surfaces.
    All,
    /// A connection: each one as its composed record reads for it, and an
    /// unconverted Strava line only when it holds the body permission.
    Admitted {
        admission: BodyEntryAdmission,
        strava_lines: bool,
        /// Asking only after body material: an activity file's ordinary rows
        /// count only when they are unconverted Strava lines.
        only_body: bool,
    },
}

impl BodyEntries {
    fn only_body(&self) -> bool {
        matches!(
            self,
            Self::Admitted {
                only_body: true,
                ..
            }
        )
    }
}

fn unreadable_day_file_view() -> DayFileView {
    DayFileView {
        readable: false,
        strava_loaded: true,
        superseded: BTreeSet::new(),
        strava: BTreeSet::new(),
        full: None,
    }
}

/// Load only the Strava/superseded view for one activity day file.
///
/// `folded_strava_lines` and `strava` only ever contain non-body, non-retired
/// records whose `stream` is `"import.strava"`, so files without that marker
/// need neither JSON parsing nor markdown rendering.
fn load_day_file_strava_view(journal: &Path, path: &str, may_fold: bool) -> DayFileView {
    use solstone_core_format::content::{is_body_record, is_retired_plan, is_strava_reading};
    let Some((facet, day)) = activity_day_of(path) else {
        return unreadable_day_file_view();
    };
    let Ok(text) = std::fs::read_to_string(journal.join(path)) else {
        return unreadable_day_file_view();
    };
    if !text.contains(solstone_core_format::content::strava_body::STRAVA_STREAM) {
        return DayFileView {
            readable: true,
            strava_loaded: true,
            superseded: BTreeSet::new(),
            strava: BTreeSet::new(),
            full: None,
        };
    }
    let records = solstone_core_format::content::parse_jsonl_objects(&text);
    let strava_records: Vec<_> = records
        .iter()
        .filter(|record| {
            !is_retired_plan(record) && !is_body_record(record) && is_strava_reading(record)
        })
        .cloned()
        .collect();
    if strava_records.is_empty() {
        return DayFileView {
            readable: true,
            strava_loaded: true,
            superseded: BTreeSet::new(),
            strava: BTreeSet::new(),
            full: None,
        };
    }
    let rendered = solstone_core_format::content::ordinary_entries(path, &strava_records);
    let gone = if may_fold {
        solstone_core_facets::superseded_record_ids(journal, facet, day, &records)
    } else {
        BTreeSet::new()
    };
    let mut superseded = BTreeSet::new();
    let mut strava = BTreeSet::new();
    for (record, entry) in strava_records.iter().zip(rendered) {
        if record
            .get("id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| gone.contains(id))
        {
            superseded.insert(entry.clone());
        }
        strava.insert(entry);
    }
    DayFileView {
        readable: true,
        strava_loaded: true,
        superseded,
        strava,
        full: None,
    }
}

/// Load the full ordinary-entry and moved-body-position view for one activity
/// day file when a row carries `BODY_ENTRY_LINE`.
fn load_day_file_full_view(journal: &Path, path: &str) -> Option<FullDayFileView> {
    use solstone_core_format::content::body_record_at;
    let (facet, day) = activity_day_of(path)?;
    let text = std::fs::read_to_string(journal.join(path)).ok()?;
    let records = solstone_core_format::content::parse_jsonl_objects(&text);
    let ordinary = solstone_core_format::content::ordinary_entries(path, &records);
    let gone = solstone_core_facets::superseded_record_ids(journal, facet, day, &records);
    let is_gone = |record: &serde_json::Map<String, serde_json::Value>| {
        record
            .get("id")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|id| gone.contains(id))
    };
    let moved = (0..records.len() + ordinary.len())
        .filter(|position| body_record_at(&records, *position).is_some_and(&is_gone))
        .collect();
    Some(FullDayFileView { ordinary, moved })
}

/// The facet and day of `facets/<facet>/activities/<day>.jsonl`.
fn activity_day_of(path: &str) -> Option<(&str, &str)> {
    let rest = path.strip_prefix("facets/")?;
    let (facet, rest) = rest.split_once("/activities/")?;
    Some((facet, rest.strip_suffix(".jsonl")?))
}

/// A row's position, which the index can hold as text.
pub(crate) fn row_index(value: rusqlite::types::ValueRef<'_>) -> Option<i64> {
    match value {
        rusqlite::types::ValueRef::Integer(idx) => Some(idx),
        rusqlite::types::ValueRef::Text(text) => std::str::from_utf8(text).ok()?.parse().ok(),
        _ => None,
    }
}

fn register_body_entry_admission(
    connection: &Connection,
    journal: Option<PathBuf>,
    state: Arc<Mutex<BodyEntryState>>,
) -> rusqlite::Result<()> {
    use solstone_core_format::content::body_hidden_days::read_hidden_days;
    let hidden = journal.as_deref().map(read_hidden_days);
    // While the hidden body days can't be read, no body record's entry is
    // returned to anyone.
    let body_open = hidden.as_ref().is_none_or(|days| days.days().is_some());
    connection.create_scalar_function(
        BODY_ENTRY_ADMISSION_FUNCTION,
        3,
        // Not deterministic: it reads the journal as it is now.
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |context| {
            let content = context.get_raw(2).as_str().unwrap_or_default();
            let path = context.get_raw(0).as_str().unwrap_or_default();
            // A window, document or summary. Only a connection may be refused one.
            if !path.starts_with("facets/") {
                let entries = state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .entries
                    .clone();
                return Ok(match entries {
                    BodyEntries::None | BodyEntries::All => true,
                    BodyEntries::Admitted { admission, .. } => row_index(context.get_raw(1))
                        .is_some_and(|idx| admission(path, idx, content)),
                });
            }
            // Every body record's entry has this line. Any other row is done,
            // unless a conversion in flight has folded its record into another.
            if !content.contains(solstone_core_format::content::BODY_ENTRY_LINE) {
                let Some(journal) = journal.as_deref() else {
                    return Ok(true);
                };
                let mut state = state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                // A connection without the body permission is shown no Strava
                // line, and none is shown one of a day the owner hid. A file that
                // can't be read can't vouch that a row isn't one.
                let withhold_strava = match &state.entries {
                    BodyEntries::None | BodyEntries::All => false,
                    BodyEntries::Admitted {
                        strava_lines: false,
                        ..
                    } => true,
                    BodyEntries::Admitted { .. } => activity_day_of(path)
                        .zip(hidden.as_ref())
                        .is_some_and(|((_, day), hidden)| hidden.hides(day) != Some(false)),
                };
                let only_body = state.entries.only_body();
                let may_fold = *state.may_fold.get_or_insert_with(|| {
                    solstone_core_facets::strava_lines_may_be_folded(journal)
                });
                if !may_fold && !withhold_strava && !only_body {
                    return Ok(true);
                }
                let view = state
                    .files
                    .entry(path.to_owned())
                    .or_insert_with(|| load_day_file_strava_view(journal, path, may_fold));
                if !view.strava_loaded {
                    let loaded = load_day_file_strava_view(journal, path, may_fold);
                    view.readable = loaded.readable;
                    view.strava_loaded = true;
                    view.superseded = loaded.superseded;
                    view.strava = loaded.strava;
                }
                let shown = if !view.readable {
                    !withhold_strava && !only_body
                } else {
                    let entry = content.trim();
                    !(may_fold && view.superseded.contains(entry))
                        && !(withhold_strava && view.strava.contains(entry))
                        && (!only_body || view.strava.contains(entry))
                };
                return Ok(shown);
            }
            let Some(idx) = row_index(context.get_raw(1)) else {
                return Ok(false);
            };
            let mut state = state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            // An ordinary record's words can hold the line too. The row is one
            // only if the file's record at that position still says exactly
            // this. The index can lag the file, so anything else goes through
            // the gate, an ordinary record included until it's reindexed.
            if let Some(journal) = journal.as_deref() {
                let view = state.files.entry(path.to_owned()).or_insert_with(|| {
                    match load_day_file_full_view(journal, path) {
                        Some(full) => DayFileView {
                            readable: true,
                            strava_loaded: false,
                            superseded: BTreeSet::new(),
                            strava: BTreeSet::new(),
                            full: Some(full),
                        },
                        None => unreadable_day_file_view(),
                    }
                });
                if view.readable && view.full.is_none() {
                    match load_day_file_full_view(journal, path) {
                        Some(full) => view.full = Some(full),
                        None => view.readable = false,
                    }
                }
                let full = view.full.as_ref();
                let position = usize::try_from(idx).ok();
                // An open move shows from one side only.
                if full
                    .zip(position)
                    .is_some_and(|(full, position)| full.moved.contains(&position))
                {
                    return Ok(false);
                }
                let vouched = full
                    .zip(position)
                    .and_then(|(full, position)| full.ordinary.get(position))
                    .is_some_and(|entry| entry == content.trim());
                if vouched {
                    return Ok(!state.entries.only_body());
                }
            }
            let entries = state.entries.clone();
            drop(state);
            Ok(match entries {
                _ if !body_open => false,
                BodyEntries::None => false,
                BodyEntries::All => true,
                BodyEntries::Admitted { admission, .. } => admission(path, idx, content),
            })
        },
    )
}

fn open_index_reader(
    journal: &Path,
    boundary: &QueryBoundary,
) -> Result<QueryConnection, IndexAccessError> {
    if matches!(boundary, QueryBoundary::OwnMemory { .. }) {
        return Err(IndexAccessError::Unreadable {
            path: solstone_core_indexer_store::db::db_path(journal),
            detail: "own-memory reads use the dedicated private index opener".to_owned(),
        });
    }
    let path = solstone_core_indexer_store::db::db_path(journal);
    if !path.is_file() {
        return Err(IndexAccessError::Absent { path });
    }
    let connection = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|error| classify_sql_error(path.clone(), error))?;
    // Match the store's openers: without a busy timeout a momentary indexer write
    // fails every concurrent search instantly with SQLITE_BUSY.
    connection
        .execute_batch("PRAGMA busy_timeout=5000;")
        .map_err(|error| classify_sql_error(path.clone(), error))?;
    configure_reader(journal, boundary, connection, path)
}

fn configure_reader(
    journal: &Path,
    boundary: &QueryBoundary,
    connection: Connection,
    path: PathBuf,
) -> Result<QueryConnection, IndexAccessError> {
    let mut connection = QueryConnection::new(connection, path)?;
    if let QueryBoundary::Connection(grant) = boundary
        && (grant.facet_filter().is_some() || grant.checks_transaction_scope())
    {
        use solstone_core_indexer_store::classification::{FacetDeclarationSet, classify_source};
        let root = journal.to_path_buf();
        let grant = grant.clone();
        // Resolve facet names once for this request. Read the assignment
        // for the segment itself on each admission, including direct reads.
        let declarations = if grant.facet_filter().is_some() {
            let live = FacetDeclarationSet::from_journal(journal).map_err(|error| {
                IndexAccessError::Unreadable {
                    path: journal.join("facets"),
                    detail: error.to_string(),
                }
            })?;
            std::cell::OnceCell::from(Some(live))
        } else {
            std::cell::OnceCell::new()
        };
        connection
            .connection
            .create_scalar_function(
                "solstone_live_scope",
                2,
                FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
                move |ctx| {
                    let path = ctx.get_raw(0).as_str()?;
                    let stream = ctx.get_raw(1).as_str().ok();
                    let live =
                        declarations.get_or_init(|| FacetDeclarationSet::from_journal(&root).ok());
                    Ok(live.as_ref().is_some_and(|set| {
                        grant.allows_scope(&classify_source(&root, path, stream, set))
                    }))
                },
            )
            .map_err(|error| connection.classify(error))?;
    }
    connection.require_nonempty_chunks(boundary)?;
    Ok(connection)
}

/// A full pass is queued or working through the index. One that keeps failing
/// isn't getting anywhere, and Health says so instead.
#[must_use]
pub fn full_pass_working(journal: &Path) -> bool {
    solstone_core_indexer_store::todo::full_pass_working(journal, false).unwrap_or(false)
}

/// A bounded snapshot of one entry as stored in the search index.
#[derive(Debug, PartialEq)]
pub enum IndexedEntry {
    Found(String),
    /// The file was indexed again after the search that named this entry, so
    /// the search's row is gone. This is what the index now holds at the same
    /// path and chunk index; its text, or which entry sits there, may differ.
    Reindexed(String),
    TooLarge,
    NotFound,
}

impl IndexedEntry {
    /// The text, whether the search's own row held it or a later index of the
    /// same file did.
    #[must_use]
    pub fn content(&self) -> Option<&str> {
        match self {
            Self::Found(content) | Self::Reindexed(content) => Some(content),
            Self::TooLarge | Self::NotFound => None,
        }
    }
}

/// Where a search result's entry is now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryLocation {
    /// The search's row still holds this path and chunk index.
    AsSearched,
    /// The file was indexed again since the search; this row now holds the
    /// same path and chunk index.
    Reindexed(i64),
    /// Neither: the entry is gone, hidden from this boundary, or the path
    /// lookup that would find a re-indexed row is not ready.
    Gone,
}

/// The boundary-filtered predicate for one row of `path` at `idx`, and its
/// parameters after the leading row id.
pub(crate) fn entry_row_predicate(
    boundary: &QueryBoundary,
    path: &str,
    idx: i64,
) -> (String, Vec<Value>) {
    let mut plan = SqlPlan {
        where_clause: visible_rows("chunks.rowid=? AND chunks.path=? AND chunks.idx=?"),
        params: Vec::new(),
        has_live_match_expression: false,
        key: None,
    };
    if let QueryBoundary::Connection(connection_boundary) = boundary {
        append_connection_prefilter(&mut plan, connection_boundary, false);
    } else if solstone_core_format::content::transactions::is_transaction(path) {
        append_transaction_filter(&mut plan, "", false);
    }
    let mut values = vec![Value::Text(path.to_string()), Value::Integer(idx)];
    values.extend(plan.params.into_iter().map(Value::Text));
    (plan.where_clause, values)
}

fn entry_row_exists(
    reader: &QueryConnection,
    boundary: &QueryBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
) -> Result<bool, IndexAccessError> {
    let (clause, rest) = entry_row_predicate(boundary, path, idx);
    let mut values = vec![Value::Integer(row_id)];
    values.extend(rest);
    reader
        .connection
        .query_row(
            &format!("SELECT 1 FROM chunks WHERE {clause} LIMIT 1"),
            params_from_iter(values.iter()),
            |_| Ok(()),
        )
        .optional()
        .map(|found| found.is_some())
        .map_err(|error| reader.classify(error))
}

/// CROSS JOIN keeps `chunk_sources` outermost, so `chunks` is only ever probed
/// by row id.
pub(crate) const REINDEXED_ROWS: &str = "SELECT c.rowid FROM chunk_sources AS s \
    CROSS JOIN chunks AS c ON c.rowid = s.rowid \
    WHERE s.path = ?1 AND c.path = ?1 AND c.idx = ?2 AND c.rowid != ?3 ORDER BY c.rowid";

/// Rows of `path` at `idx` other than `row_id`, found through the path lookup
/// rather than by matching `path` on `chunks`, which reads the whole index.
/// A lookup that is not ready, or cannot be read, finds none: the caller then
/// reports the entry gone, as before the lookup existed.
fn reindexed_rows(reader: &QueryConnection, path: &str, idx: i64, row_id: i64) -> Vec<i64> {
    if !solstone_core_indexer_store::chunk_sources::path_lookup_ready(&reader.connection) {
        return Vec::new();
    }
    let rows = reader
        .connection
        .prepare(REINDEXED_ROWS)
        .and_then(|mut statement| {
            statement
                .query_map(params![path, idx, row_id], |row| row.get::<_, i64>(0))?
                .collect::<Result<Vec<_>, _>>()
        });
    rows.unwrap_or_default()
}

fn locate_entry(
    reader: &QueryConnection,
    boundary: &QueryBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
) -> Result<EntryLocation, IndexAccessError> {
    if entry_row_exists(reader, boundary, path, idx, row_id)? {
        return Ok(EntryLocation::AsSearched);
    }
    for candidate in reindexed_rows(reader, path, idx, row_id) {
        if entry_row_exists(reader, boundary, path, idx, candidate)? {
            return Ok(EntryLocation::Reindexed(candidate));
        }
    }
    Ok(EntryLocation::Gone)
}

/// Where the entry a search named by `path`, `idx` and `row_id` is now, inside
/// `boundary`. Read-only. An absent or empty index has nothing: `Gone`.
pub fn locate_indexed_entry(
    journal: &Path,
    boundary: QueryBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
) -> Result<EntryLocation, IndexAccessError> {
    let reader = match open_index_reader(journal, &boundary) {
        Ok(reader) => reader,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => {
            return Ok(EntryLocation::Gone);
        }
        Err(error) => return Err(error),
    };
    locate_entry(&reader, &boundary, path, idx, row_id)
}

/// Read a result without modifying the index, checking current visibility.
/// The path and chunk index guard against a row id reused by a later index build.
/// When the file was indexed again after the search, the row at the same path
/// and chunk index is returned as [`IndexedEntry::Reindexed`].
pub fn read_indexed_entry(
    journal: &Path,
    boundary: QueryBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
    max_bytes: u64,
) -> Result<IndexedEntry, IndexAccessError> {
    Ok(read_entry_snapshot(journal, boundary, path, idx, row_id, max_bytes, false)?.0)
}

/// Read an owner's bounded entry and the display stamp saved with that same indexed row.
pub fn read_owner_entry_for_display(
    journal: &Path,
    path: &str,
    idx: i64,
    row_id: i64,
    max_bytes: u64,
) -> Result<(IndexedEntry, Option<String>), IndexAccessError> {
    read_entry_snapshot(
        journal,
        QueryBoundary::Owner,
        path,
        idx,
        row_id,
        max_bytes,
        true,
    )
}

fn read_entry_snapshot(
    journal: &Path,
    boundary: QueryBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
    max_bytes: u64,
    display: bool,
) -> Result<(IndexedEntry, Option<String>), IndexAccessError> {
    let reader = match open_index_reader(journal, &boundary) {
        Ok(reader) => reader,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. })
            if matches!(&boundary, QueryBoundary::Connection(_)) =>
        {
            return Ok((IndexedEntry::NotFound, None));
        }
        Err(error) => return Err(error),
    };
    let (row_id, reindexed) = match locate_entry(&reader, &boundary, path, idx, row_id)? {
        EntryLocation::AsSearched => (row_id, false),
        EntryLocation::Reindexed(row_id) => (row_id, true),
        EntryLocation::Gone => return Ok((IndexedEntry::NotFound, None)),
    };
    let (clause, rest) = entry_row_predicate(&boundary, path, idx);
    let mut values = vec![
        Value::Integer(i64::try_from(max_bytes).unwrap_or(i64::MAX)),
        Value::Integer(row_id),
    ];
    values.extend(rest);
    let stamp = reader.display_stamp_expression(display)?;
    let found: Option<(i64, Option<String>, Option<String>)> = reader
        .connection
        .query_row(
            &format!(
                "SELECT length(CAST(content AS BLOB)), CASE WHEN length(CAST(content AS BLOB)) <= ? THEN content ELSE NULL END, {stamp}
         FROM chunks WHERE {clause} LIMIT 1"
            ),
            params_from_iter(values.iter()),
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()
        .map_err(|error| reader.classify(error))?;
    let owner = matches!(&boundary, QueryBoundary::Owner);
    Ok(match found {
        None => (IndexedEntry::NotFound, None),
        Some((_, Some(content), stamp)) if reindexed => (IndexedEntry::Reindexed(content), stamp),
        Some((_, Some(content), stamp)) => (IndexedEntry::Found(content), stamp),
        // An agent is not told the size of an entry it cannot read.
        Some(_) if owner => (IndexedEntry::TooLarge, None),
        Some(_) => (IndexedEntry::NotFound, None),
    })
}

/// Indexed activity text, the file digest that produced it, and its stored
/// hidden flag. Owner search results do not carry the digest.
#[derive(Debug, PartialEq, Eq)]
pub struct ActivityObservation {
    pub content: String,
    pub digest: [u8; 32],
    pub hidden: bool,
}

/// One bounded observation of text, written family, and optional Activity proof.
/// Missing rows never authorize an earlier search candidate. Legacy rows whose
/// agent cannot be Activity remain readable; ambiguous rows need writer refresh.
#[derive(Debug, PartialEq, Eq)]
pub enum ActivityObservationRead {
    Absent,
    Unproven,
    Unavailable,
    NonActivity(String),
    Ready(ActivityObservation),
}

/// Reads text and family together; malformed digests are projected to NULL
/// before allocation. This reader never repairs the index or opens a sidecar.
pub fn read_activity_observation(
    journal: &Path,
    boundary: QueryBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
    max_bytes: u64,
) -> Result<ActivityObservationRead, IndexAccessError> {
    let reader = match open_index_reader(journal, &boundary) {
        Ok(reader) => reader,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => {
            return Ok(ActivityObservationRead::Absent);
        }
        Err(error) => return Err(error),
    };
    read_activity_observation_with_reader(&reader, &boundary, path, idx, row_id, max_bytes)
}

fn read_activity_observation_with_reader(
    reader: &QueryConnection,
    boundary: &QueryBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
    max_bytes: u64,
) -> Result<ActivityObservationRead, IndexAccessError> {
    let mut clause = visible_rows("chunks.rowid=? AND chunks.path=? AND chunks.idx=?");
    let mut values = vec![
        Value::Integer(i64::try_from(max_bytes).unwrap_or(i64::MAX)),
        Value::Integer(row_id),
        Value::Text(path.to_string()),
        Value::Integer(idx),
    ];
    if let QueryBoundary::Connection(connection_boundary) = boundary {
        let mut plan = SqlPlan {
            where_clause: clause,
            params: Vec::new(),
            has_live_match_expression: false,
            key: None,
        };
        append_connection_prefilter(&mut plan, connection_boundary, false);
        clause = plan.where_clause;
        values.extend(plan.params.into_iter().map(Value::Text));
    }
    let proof_table = reader.has_table("activity_provenance")?;
    let kind_table = reader.has_table("activity_membership")?;
    let proof_columns = if proof_table {
        "CASE WHEN p.rowid IS NOT NULL THEN 1 ELSE 0 END,
         CASE WHEN typeof(p.digest)='blob' AND length(p.digest)=32 THEN p.digest ELSE NULL END,
         CASE WHEN typeof(p.hidden)='integer' AND p.hidden IN (0,1) THEN p.hidden ELSE NULL END"
    } else {
        "0, NULL, NULL"
    };
    let kind_column = if kind_table {
        "CASE WHEN typeof(m.is_activity)='integer' AND m.is_activity IN (0,1) THEN m.is_activity ELSE NULL END"
    } else {
        "NULL"
    };
    let proof_join = if proof_table {
        "LEFT JOIN activity_provenance AS p ON p.rowid=chunks.rowid"
    } else {
        ""
    };
    let kind_join = if kind_table {
        "LEFT JOIN activity_membership AS m ON m.rowid=chunks.rowid"
    } else {
        ""
    };
    let found = reader.connection.query_row(
        &format!("SELECT CASE WHEN length(CAST(chunks.content AS BLOB)) <= ? THEN chunks.content ELSE NULL END,
                    {proof_columns}, {kind_column},
                    CASE WHEN chunks.agent IS NOT NULL AND chunks.agent != 'activity' THEN 1 ELSE 0 END
             FROM chunks {proof_join} {kind_join} WHERE {clause} LIMIT 1"),
        params_from_iter(values.iter()),
        |row| Ok((row.get::<_,Option<String>>(0)?, row.get::<_,i64>(1)?,
            row.get::<_,Option<Vec<u8>>>(2)?, row.get::<_,Option<i64>>(3)?,
            row.get::<_,Option<i64>>(4)?, row.get::<_,bool>(5)?)),
    ).optional().map_err(|error| reader.classify(error))?;
    let Some((content, proof_present, digest, hidden, kind, legacy_non_activity)) = found else {
        return Ok(ActivityObservationRead::Absent);
    };
    let Some(content) = content else {
        return Ok(ActivityObservationRead::Unavailable);
    };
    if kind == Some(0) {
        return Ok(if proof_present == 0 {
            ActivityObservationRead::NonActivity(content)
        } else {
            ActivityObservationRead::Unavailable
        });
    }
    if proof_present == 0 {
        let canonical_activity = solstone_core_format::content::classify(path)
            == solstone_core_format::content::ContentResolution::Indexed(
                solstone_core_format::content::Family::Activity,
            );
        return Ok(
            if kind.is_none() && legacy_non_activity && !canonical_activity {
                ActivityObservationRead::NonActivity(content)
            } else {
                ActivityObservationRead::Unproven
            },
        );
    }
    let (Some(digest), Some(hidden)) = (digest, hidden) else {
        return Ok(ActivityObservationRead::Unavailable);
    };
    let Ok(digest) = <[u8; 32]>::try_from(digest.as_slice()) else {
        return Ok(ActivityObservationRead::Unavailable);
    };
    Ok(ActivityObservationRead::Ready(ActivityObservation {
        content,
        digest,
        hidden: hidden == 1,
    }))
}

/// The indexed entries one source file produced, in file order, inside a
/// connection's boundary.
pub struct IndexedPathEntries {
    pub entries: Vec<String>,
    /// More entries exist than were returned, or one was too large to return.
    pub truncated: bool,
}

/// The clause selecting one path's rows, with its values. Through the path
/// lookup `chunks` is only probed by row id, because matching `path` on `chunks`
/// reads the whole index.
fn rows_of_path(reader: &QueryConnection, path: &str) -> (String, Vec<Value>) {
    let value = || Value::Text(path.to_string());
    if solstone_core_indexer_store::chunk_sources::path_lookup_ready(&reader.connection) {
        (
            "chunks.rowid IN (SELECT s.rowid FROM chunk_sources AS s WHERE s.path=?) AND chunks.path=?"
                .to_owned(),
            vec![value(), value()],
        )
    } else {
        ("path=?".to_owned(), vec![value()])
    }
}

/// Read up to `max_entries` indexed entries of one path, without opening its
/// source file, admitting only rows the connection's boundary admits.
///
/// An absent or empty index is no entries: the path has nothing indexed yet.
pub fn read_indexed_path_entries(
    journal: &Path,
    boundary: &ConnectionBoundary,
    path: &str,
    max_entries: usize,
    max_entry_bytes: u64,
) -> Result<IndexedPathEntries, IndexAccessError> {
    let query_boundary = QueryBoundary::Connection(boundary.clone());
    let reader = match open_index_reader(journal, &query_boundary) {
        Ok(reader) => reader,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => {
            return Ok(IndexedPathEntries {
                entries: Vec::new(),
                truncated: false,
            });
        }
        Err(error) => return Err(error),
    };
    let (rows_of_path, path_values) = rows_of_path(&reader, path);
    let mut plan = SqlPlan {
        where_clause: visible_rows(&rows_of_path),
        params: Vec::new(),
        has_live_match_expression: false,
        key: None,
    };
    append_connection_prefilter(&mut plan, boundary, false);
    let mut values = vec![Value::Integer(
        i64::try_from(max_entry_bytes).unwrap_or(i64::MAX),
    )];
    values.extend(path_values);
    values.extend(plan.params.into_iter().map(Value::Text));
    values.push(Value::Integer(
        i64::try_from(max_entries.saturating_add(1)).unwrap_or(i64::MAX),
    ));
    let mut statement = reader
        .connection
        .prepare(&format!(
            "SELECT CASE WHEN length(CAST(content AS BLOB)) <= ? THEN content ELSE NULL END
             FROM chunks WHERE {} ORDER BY idx LIMIT ?",
            plan.where_clause
        ))
        .map_err(|error| reader.classify(error))?;
    let rows = statement
        .query_map(params_from_iter(values.iter()), |row| {
            row.get::<_, Option<String>>(0)
        })
        .map_err(|error| reader.classify(error))?;
    let mut entries = Vec::new();
    let mut truncated = false;
    for row in rows {
        match row.map_err(|error| reader.classify(error))? {
            _ if entries.len() == max_entries => {
                truncated = true;
                break;
            }
            Some(content) => entries.push(content),
            None => truncated = true,
        }
    }
    Ok(IndexedPathEntries { entries, truncated })
}

/// One admitted indexed entity observation row, preserving its chunk index and
/// parsed observation day (`YYYYMMDD`, when dated).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexedObservationRow {
    pub idx: i64,
    pub content: String,
    pub observed_day: Option<String>,
}

/// All admitted bounded observation rows of one entity notes file on or before
/// an optional `day_to` cutoff.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct IndexedObservationScan {
    pub rows: Vec<IndexedObservationRow>,
    /// True when at least one qualifying row exceeded `max_entry_bytes` and
    /// could not be returned.
    pub oversized_skipped: bool,
    /// Latest parsed observation day (`YYYYMMDD`) across all admitted dated
    /// entries on or before `day_to`, including oversized rows.
    pub latest_day: Option<String>,
}

/// Per-path summary of admitted indexed entity observations, optionally cut off
/// at an inclusive `YYYYMMDD` day.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct IndexedObservationStats {
    /// Count of admitted entries on or before `day_to` (including undated notes).
    pub note_count: usize,
    /// Count of admitted entries with a parsed observation day on or before `day_to`.
    pub dated_note_count: usize,
    /// Latest parsed observation day (`YYYYMMDD`) on or before `day_to`.
    pub latest_day: Option<String>,
}

/// Per-path summary of admitted indexed entity observations with cleaned note
/// text for cross-facet deduplication in compact roster summaries.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct IndexedObservationSummary {
    /// Count of admitted entries on or before `day_to` (including undated notes).
    pub note_count: usize,
    /// Count of admitted entries with a parsed observation day on or before `day_to`.
    pub dated_note_count: usize,
    /// Latest parsed observation day (`YYYYMMDD`) on or before `day_to`.
    pub latest_day: Option<String>,
    /// Distinct non-empty cleaned observation texts admitted on or before `day_to`.
    pub cleaned_notes: BTreeSet<String>,
    /// Admitted entries exceeding `max_entry_bytes` whose text was omitted.
    pub oversized_count: usize,
}

/// The day of an indexed note: the one its text names, else the one it is filed
/// under. A note that says only when it was written names none.
fn observation_day(text: Option<&str>, filed: Option<String>) -> Option<String> {
    solstone_core_format::content::parse_indexed_observation_day(text.unwrap_or_default())
        .or_else(|| filed.filter(|day| !day.is_empty()))
}

/// Scan all admitted bounded observation rows of `path` in file (`idx`) order,
/// optionally omitting dated notes after `day_to` (`YYYYMMDD`, inclusive).
///
/// Callers can sort oldest-first or newest-first, merge and deduplicate across
/// allowed facets, count totals, and slice cursor pages without truncating
/// before sorting. An absent or empty index returns an empty scan.
pub fn scan_indexed_observation_entries(
    journal: &Path,
    boundary: &ConnectionBoundary,
    path: &str,
    day_to: Option<&str>,
    max_entry_bytes: u64,
) -> Result<IndexedObservationScan, IndexAccessError> {
    let query_boundary = QueryBoundary::Connection(boundary.clone());
    let reader = match open_index_reader(journal, &query_boundary) {
        Ok(reader) => reader,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => {
            return Ok(IndexedObservationScan::default());
        }
        Err(error) => return Err(error),
    };
    let (rows_of_path, path_values) = rows_of_path(&reader, path);
    let mut plan = SqlPlan {
        where_clause: visible_rows(&rows_of_path),
        params: Vec::new(),
        has_live_match_expression: false,
        key: None,
    };
    append_connection_prefilter(&mut plan, boundary, false);
    let mut values = vec![Value::Integer(
        i64::try_from(max_entry_bytes).unwrap_or(i64::MAX),
    )];
    values.extend(path_values);
    values.extend(plan.params.into_iter().map(Value::Text));
    let mut statement = reader
        .connection
        .prepare(&format!(
            "SELECT idx, \
             CASE WHEN length(CAST(content AS BLOB)) <= ? THEN content ELSE NULL END, \
             substr(rtrim(content, char(9, 10, 13, 32)), -48), day \
             FROM chunks WHERE {} ORDER BY idx",
            plan.where_clause
        ))
        .map_err(|error| reader.classify(error))?;
    let rows = statement
        .query_map(params_from_iter(values.iter()), |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })
        .map_err(|error| reader.classify(error))?;
    let mut scan = IndexedObservationScan::default();
    for row in rows {
        let (idx, maybe_content, tail, day) = row.map_err(|error| reader.classify(error))?;
        let obs_day = observation_day(maybe_content.as_deref().or(tail.as_deref()), day);
        if let (Some(cutoff), Some(note_day)) = (day_to, obs_day.as_deref())
            && note_day > cutoff
        {
            continue;
        }
        if let Some(note_day) = obs_day.as_ref()
            && scan
                .latest_day
                .as_deref()
                .is_none_or(|current| note_day.as_str() > current)
        {
            scan.latest_day = Some(note_day.clone());
        }
        if let Some(content) = maybe_content {
            scan.rows.push(IndexedObservationRow {
                idx,
                content,
                observed_day: obs_day,
            });
        } else {
            scan.oversized_skipped = true;
        }
    }
    Ok(scan)
}

/// Summarize admitted indexed entity observation files under `boundary`,
/// keyed by journal-relative observation file path.
///
/// When `day_to` (`YYYYMMDD`, inclusive) is provided, dated observation rows
/// after `day_to` are excluded from `note_count`, `dated_note_count`, and
/// `latest_day`. Undated rows still contribute to `note_count` (never to
/// `dated_note_count` or `latest_day`). An absent or empty index returns an
/// empty map.
pub fn indexed_observation_stats_by_path(
    journal: &Path,
    boundary: &ConnectionBoundary,
    day_to: Option<&str>,
) -> Result<BTreeMap<String, IndexedObservationStats>, IndexAccessError> {
    let summaries = observation_summaries(journal, boundary, day_to, None)?;
    Ok(summaries
        .into_iter()
        .map(|(path, summary)| {
            let stats = IndexedObservationStats {
                note_count: summary.note_count,
                dated_note_count: summary.dated_note_count,
                latest_day: summary.latest_day,
            };
            (path, stats)
        })
        .collect())
}

/// Summarize admitted indexed entity observation files under `boundary` with
/// cleaned note text for cross-facet deduplication, keyed by journal-relative
/// observation file path.
///
/// When `day_to` (`YYYYMMDD`, inclusive) is provided, dated observation rows
/// after `day_to` are excluded. An absent or empty index returns an empty map.
pub fn indexed_observation_summaries_by_path(
    journal: &Path,
    boundary: &ConnectionBoundary,
    day_to: Option<&str>,
    max_entry_bytes: u64,
) -> Result<BTreeMap<String, IndexedObservationSummary>, IndexAccessError> {
    observation_summaries(journal, boundary, day_to, Some(max_entry_bytes))
}

/// The one selection behind both per-path readers: which notes a connection
/// may count, up to which day.
///
/// Without `max_entry_bytes` SQLite returns only each note's last 48
/// characters, enough for its day, and the summaries carry no text and no
/// oversized count.
fn observation_summaries(
    journal: &Path,
    boundary: &ConnectionBoundary,
    day_to: Option<&str>,
    max_entry_bytes: Option<u64>,
) -> Result<BTreeMap<String, IndexedObservationSummary>, IndexAccessError> {
    let query_boundary = QueryBoundary::Connection(boundary.clone());
    let reader = match open_index_reader(journal, &query_boundary) {
        Ok(reader) => reader,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => {
            return Ok(BTreeMap::new());
        }
        Err(error) => return Err(error),
    };
    let obs_glob = solstone_core_format::content::observation_path_glob();
    let (path_filter, path_values) =
        if solstone_core_indexer_store::chunk_sources::path_lookup_ready(&reader.connection) {
            (
                "chunks.rowid IN (SELECT obs_s.rowid FROM chunk_classification AS obs_cc \
                 JOIN chunk_sources AS obs_s ON obs_s.path = obs_cc.path \
                 WHERE obs_cc.eligible = 1 AND obs_cc.unclassified = 0 \
                 AND obs_cc.category = 'entities' \
                 AND obs_cc.path GLOB ?) \
                 AND chunks.path GLOB ?",
                vec![
                    Value::Text(obs_glob.to_owned()),
                    Value::Text(obs_glob.to_owned()),
                ],
            )
        } else {
            ("chunks.path GLOB ?", vec![Value::Text(obs_glob.to_owned())])
        };
    let mut plan = SqlPlan {
        where_clause: visible_rows(path_filter),
        params: Vec::new(),
        has_live_match_expression: false,
        key: None,
    };
    append_connection_prefilter(&mut plan, boundary, false);
    let (body, mut values) = match max_entry_bytes {
        Some(bytes) => (
            "CASE WHEN length(CAST(chunks.content AS BLOB)) <= ? THEN chunks.content ELSE NULL END",
            vec![Value::Integer(i64::try_from(bytes).unwrap_or(i64::MAX))],
        ),
        None => ("NULL", Vec::new()),
    };
    values.extend(path_values);
    values.extend(plan.params.into_iter().map(Value::Text));
    let mut statement = reader
        .connection
        .prepare(&format!(
            "SELECT chunks.path, {body}, \
             substr(rtrim(chunks.content, char(9, 10, 13, 32)), -48), chunks.day \
             FROM chunks WHERE {}",
            plan.where_clause
        ))
        .map_err(|error| reader.classify(error))?;
    let rows = statement
        .query_map(params_from_iter(values.iter()), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })
        .map_err(|error| reader.classify(error))?;
    let mut summaries: BTreeMap<String, IndexedObservationSummary> = BTreeMap::new();
    for row in rows {
        let (path, maybe_content, tail, day) = row.map_err(|error| reader.classify(error))?;
        let obs_day = observation_day(maybe_content.as_deref().or(tail.as_deref()), day);
        if let (Some(cutoff), Some(note_day)) = (day_to, obs_day.as_deref())
            && note_day > cutoff
        {
            continue;
        }
        let entry = summaries.entry(path).or_default();
        entry.note_count += 1;
        if let Some(note_day) = obs_day {
            entry.dated_note_count += 1;
            if entry
                .latest_day
                .as_deref()
                .is_none_or(|current| note_day.as_str() > current)
            {
                entry.latest_day = Some(note_day);
            }
        }
        if let Some(content) = maybe_content {
            let cleaned = content.trim().trim_start_matches("- ").trim();
            if !cleaned.is_empty() {
                entry.cleaned_notes.insert(cleaned.to_owned());
            }
        } else if max_entry_bytes.is_some() {
            entry.oversized_count += 1;
        }
    }
    Ok(summaries)
}

/// Whether this connection's boundary admits a chunk of `path` after index
/// zero. Two rows that both sit at index zero are still one indexed chunk.
/// An absent or empty index has no later chunk.
pub fn indexed_path_has_later_chunk(
    journal: &Path,
    boundary: &ConnectionBoundary,
    path: &str,
) -> Result<bool, IndexAccessError> {
    let query_boundary = QueryBoundary::Connection(boundary.clone());
    let reader = match open_index_reader(journal, &query_boundary) {
        Ok(reader) => reader,
        Err(IndexAccessError::Absent { .. } | IndexAccessError::Empty { .. }) => {
            return Ok(false);
        }
        Err(error) => return Err(error),
    };
    let (rows_of_path, mut values) = rows_of_path(&reader, path);
    let mut plan = SqlPlan {
        where_clause: visible_rows(&format!("{rows_of_path} AND idx>0")),
        params: Vec::new(),
        has_live_match_expression: false,
        key: None,
    };
    append_connection_prefilter(&mut plan, boundary, false);
    values.extend(plan.params.into_iter().map(Value::Text));
    let found: Option<i64> = reader
        .connection
        .query_row(
            &format!("SELECT 1 FROM chunks WHERE {} LIMIT 1", plan.where_clause),
            params_from_iter(values.iter()),
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| reader.classify(error))?;
    Ok(found.is_some())
}

/// Decode the columns every hit query selects first: `content, path, day,
/// facet, agent, stream, idx`, the score, the row id, then
/// [`QueryConnection::hit_projection`]'s five. Text the row doesn't have reads
/// as empty. The caller adds a display stamp or match spans when its query
/// selects them.
fn hit_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SearchHit> {
    let path: String = row.get(1)?;
    let idx: i64 = row.get(6)?;
    let text_or_empty = |column| -> rusqlite::Result<String> {
        Ok(row.get::<_, Option<String>>(column)?.unwrap_or_default())
    };
    Ok(SearchHit {
        display_stamp: None,
        match_spans: Vec::new(),
        row_id: row.get(8)?,
        id: format!("{path}:{idx}"),
        text: row.get(0)?,
        metadata: SearchMetadata {
            day: text_or_empty(2)?,
            facet: text_or_empty(3)?,
            agent: text_or_empty(4)?,
            stream: text_or_empty(5)?,
            path,
            idx,
            group_offset_ms: row.get(9)?,
            source_digest: row.get(10)?,
            calendar: CalendarHit::from_columns(row.get(11)?, row.get(12)?, row.get(13)?),
        },
        score: row.get(7)?,
    })
}

impl QueryConnection {
    pub(crate) fn new(connection: Connection, path: PathBuf) -> Result<Self, IndexAccessError> {
        register_visibility(
            &connection,
            path.parent().and_then(Path::parent).map(Path::to_path_buf),
        )
        .map_err(|error| classify_sql_error(path.clone(), error))?;
        register_possible_name_admission(&connection, None)
            .map_err(|error| classify_sql_error(path.clone(), error))?;
        register_speech_line_admission(&connection, None)
            .map_err(|error| classify_sql_error(path.clone(), error))?;
        register_indexed_permissions(
            &connection,
            path.parent().and_then(Path::parent).map(Path::to_path_buf),
        )
        .map_err(|error| classify_sql_error(path.clone(), error))?;
        let body_entries = Arc::new(Mutex::new(BodyEntryState::default()));
        register_body_entry_admission(
            &connection,
            path.parent().and_then(Path::parent).map(Path::to_path_buf),
            Arc::clone(&body_entries),
        )
        .map_err(|error| classify_sql_error(path.clone(), error))?;
        register_today_anywhere(&connection)
            .map_err(|error| classify_sql_error(path.clone(), error))?;
        register_body_data_open(&connection, path.parent().and_then(Path::parent))
            .map_err(|error| classify_sql_error(path.clone(), error))?;
        Ok(Self {
            checks: Default::default(),
            connection,
            path,
            body_entries,
            activity_text: false,
            #[cfg(any(test, feature = "test-hooks"))]
            aggregate_calls: 0,
            #[cfg(any(test, feature = "test-hooks"))]
            fetch_hits_calls: 0,
            #[cfg(any(test, feature = "test-hooks"))]
            agents_calls: 0,
            #[cfg(any(test, feature = "test-hooks"))]
            injected_aggregate_failure: false,
            #[cfg(any(test, feature = "test-hooks"))]
            injected_fetch_failure: false,
        })
    }

    /// Older databases have no stamp column. Every supported reader can still serve their rows.
    fn display_stamp_expression(&self, requested: bool) -> Result<&'static str, IndexAccessError> {
        if requested && self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('files') WHERE name='display_stamp')",
            [],
            |row| row.get::<_, bool>(0),
        ).map_err(|err| self.classify(err))? {
            // files.path is the primary key. This correlated lookup reads one file row and
            // remains in the same SQLite snapshot as the chunk supplying its text.
            Ok("(SELECT display_stamp FROM files WHERE files.path=chunks.path AND typeof(display_stamp)='text' AND length(display_stamp)=64)")
        } else {
            Ok("NULL")
        }
    }

    /// Extra per-hit columns, in order: the screen-text group offset, the
    /// screen-text source digest, then a calendar hit's version, recorded time
    /// and continuation. Each is NULL where its table does not exist.
    fn hit_projection(&self) -> Result<(String, String), IndexAccessError> {
        let has_table = |name: &str| -> Result<bool, IndexAccessError> {
            self.connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?)",
                    [name],
                    |row| row.get(0),
                )
                .map_err(|error| self.classify(error))
        };
        let mut joins = String::new();
        let mut columns = Vec::new();
        if has_table("chunk_group_offset")? {
            joins.push_str(
                " LEFT JOIN (SELECT path, idx, offset_ms FROM chunk_group_offset) USING(path, idx)",
            );
            columns.push("offset_ms");
        } else {
            columns.push("NULL");
        }
        if has_table("screen_text_source")? {
            joins.push_str(" LEFT JOIN (SELECT path, sha256 AS screen_text_digest FROM screen_text_source) USING(path)");
            columns.push("screen_text_digest");
        } else {
            columns.push("NULL");
        }
        // Matching path and position too keeps a reused row id from borrowing
        // another hit's version.
        if has_table("calendar_hits")? {
            joins.push_str(" LEFT JOIN (SELECT rowid AS calendar_rowid, path AS calendar_path, idx AS calendar_idx, version AS calendar_version, changed_at AS calendar_changed_at, continues AS calendar_continues FROM calendar_hits) ON calendar_rowid=chunks.rowid AND calendar_path=chunks.path AND calendar_idx=chunks.idx");
            columns.extend([
                "calendar_version",
                "calendar_changed_at",
                "calendar_continues",
            ]);
        } else {
            columns.extend(["NULL", "NULL", "NULL"]);
        }
        Ok((columns.join(", "), joins))
    }

    fn has_table(&self, table: &str) -> Result<bool, IndexAccessError> {
        self.connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?)",
                [table],
                |row| row.get(0),
            )
            .map_err(|error| self.classify(error))
    }

    fn require_nonempty_chunks(
        &mut self,
        boundary: &QueryBoundary,
    ) -> Result<(), IndexAccessError> {
        let chunks_exists: Option<i64> = self
            .connection
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type='table' AND name='chunks'",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| self.classify(error))?;
        if chunks_exists.is_none() {
            return Err(IndexAccessError::Empty {
                path: self.path.clone(),
            });
        }
        if matches!(boundary, QueryBoundary::Connection(_))
            && !self.classification_tables_exist()?
        {
            return Err(IndexAccessError::Empty {
                path: self.path.clone(),
            });
        }
        // A row dated after today is held back, not missing: an index holding only
        // those has nothing to return yet, which is zero results and not an empty index.
        let found: Option<i64> = self
            .connection
            .query_row(
                &format!("SELECT 1 FROM chunks WHERE NOT ({AUTHORED_CHAT_PATH_PREDICATE}) LIMIT 1"),
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| self.classify(error))?;
        if found.is_none() {
            return Err(IndexAccessError::Empty {
                path: self.path.clone(),
            });
        }
        Ok(())
    }

    fn unreadable(&self, error: &solstone_core_indexer_store::StoreError) -> IndexAccessError {
        let detail = error.to_string();
        report_damage_at(&self.path, &detail);
        IndexAccessError::Unreadable {
            path: self.path.clone(),
            detail,
        }
    }

    fn classification_tables_exist(&self) -> Result<bool, IndexAccessError> {
        solstone_core_indexer_store::db::chunk_classification_tables_exist(&self.connection)
            .map_err(|error| self.unreadable(&error))
    }

    fn classification_coverage_complete(&self) -> Result<bool, IndexAccessError> {
        // Coverage is unquantifiable: it deliberately exposes no withheld count.
        if !self.classification_tables_exist()? {
            return Ok(false);
        }
        let state =
            solstone_core_indexer_store::db::read_chunk_classification_backfill(&self.connection)
                .map_err(|error| self.unreadable(&error))?;
        let Some(state) = state else {
            return Ok(false);
        };
        if !state.completed || state.stalled {
            return Ok(false);
        }
        // The path lookup holds every chunk's path, and walking it stays off the
        // chunks themselves, which is most of the index. Without it, read them.
        let unclassified_chunk = if solstone_core_indexer_store::chunk_sources::path_lookup_ready(
            &self.connection,
        ) {
            "(EXISTS(SELECT 1 FROM chunk_sources WHERE path IS NULL) OR EXISTS(SELECT path FROM chunk_sources WHERE path IS NOT NULL EXCEPT SELECT path FROM chunk_classification WHERE path IS NOT NULL))"
        } else {
            "EXISTS(SELECT 1 FROM chunks c LEFT JOIN chunk_classification cc ON cc.path=c.path WHERE cc.path IS NULL)"
        };
        let incomplete: i64 = self.connection.query_row(
            &format!(
                "SELECT {unclassified_chunk} OR EXISTS(SELECT 1 FROM chunk_classification WHERE unclassified=1) OR (EXISTS(SELECT 1 FROM files) AND NOT EXISTS(SELECT 1 FROM chunk_classification))"
            ),
            [], |row| row.get(0),
        ).map_err(|error| self.classify(error))?;
        Ok(incomplete == 0)
    }

    fn connection_index_degraded(
        &self,
    ) -> Result<Option<ConnectionIndexDegraded>, IndexAccessError> {
        let state = solstone_core_indexer_store::db::read_index_build_state(&self.connection)
            .map_err(|error| self.unreadable(&error))?;
        Ok(match state {
            None => Some(ConnectionIndexDegraded::Unknown),
            Some(state)
                if state.state
                    == solstone_core_indexer_store::db::IndexBuildLifecycle::Building =>
            {
                Some(ConnectionIndexDegraded::Building {
                    state_schema_version: state.schema_version,
                })
            }
            Some(_) => None,
        })
    }

    fn word_coverage(&self, text: &str) -> Result<WordCoverage, IndexAccessError> {
        WordCoverage::read(&self.connection, text).map_err(|error| self.classify(error))
    }

    fn word_coverage_stayed(&self, coverage: &WordCoverage) -> Result<bool, IndexAccessError> {
        coverage
            .still_complete(&self.connection)
            .map_err(|error| self.classify(error))
    }

    fn degraded_for_query(
        &self,
        coverage: &WordCoverage,
    ) -> Result<Option<IndexDegraded>, IndexAccessError> {
        let complete = self.word_coverage_stayed(coverage)?;
        Ok(self
            .index_degraded()?
            .or_else(|| (!complete).then_some(IndexDegraded::Unknown)))
    }

    fn index_degraded(&self) -> Result<Option<IndexDegraded>, IndexAccessError> {
        let state = solstone_core_indexer_store::db::read_index_build_state(&self.connection)
            .map_err(|error| match error {
                solstone_core_indexer_store::StoreError::Sql(error) => self.classify(error),
                other => self.unreadable(&other),
            })?;
        let Some(state) = state else {
            return Ok(Some(IndexDegraded::Unknown));
        };
        match state.state {
            solstone_core_indexer_store::db::IndexBuildLifecycle::Complete => Ok(None),
            solstone_core_indexer_store::db::IndexBuildLifecycle::Building => {
                let (files, chunks): (i64, i64) = self
                    .connection
                    .query_row(
                        "SELECT (SELECT count(*) FROM files), (SELECT count(*) FROM chunks)",
                        [],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .map_err(|error| self.classify(error))?;
                Ok(Some(IndexDegraded::Building {
                    state_schema_version: state.schema_version,
                    recorded_counts: IndexBuildCounts {
                        files: state.files_count as u64,
                        chunks: state.chunks_count as u64,
                    },
                    observed_counts: IndexBuildCounts {
                        files: files as u64,
                        chunks: chunks as u64,
                    },
                }))
            }
        }
    }

    pub(crate) fn has_rows(&self, plan: &SqlPlan) -> Result<bool, IndexAccessError> {
        let sql = format!("SELECT 1 FROM chunks WHERE {} LIMIT 1", plan.where_clause);
        let found: Option<i64> = self
            .connection
            .query_row(&sql, params_from_iter(plan.params.iter()), |row| row.get(0))
            .optional()
            .map_err(|error| self.classify(error))?;
        Ok(found.is_some())
    }

    fn fetch_hits(
        &mut self,
        plan: &SqlPlan,
        limit: usize,
        offset: usize,
        order: Order,
    ) -> Result<Vec<SearchHit>, IndexAccessError> {
        let ordering = match order {
            Order::Relevance => "ORDER BY bm25(chunks) ASC, rowid ASC",
            Order::Recency => "ORDER BY day DESC, rowid DESC",
        };
        self.fetch_hits_with_ordering(plan, limit, offset, ordering)
    }

    fn speech_transcripts_indexed(&self) -> bool {
        solstone_core_indexer_store::generation::speech_transcripts_indexed(&self.connection)
            .unwrap_or(false)
    }

    /// Blank browsing has no postings. Order a bounded prefix of the cheap
    /// keys first, then run the *entire* predicate, including live checks, on
    /// the corresponding text rows. A short prefix cannot establish absence.
    fn browse_window(
        &self,
        plan: &SqlPlan,
        request: &ConnectionSearchRequest,
        boundary: &ConnectionBoundary,
    ) -> Result<Option<Vec<SearchHit>>, IndexAccessError> {
        // Narrow grants may reject most of a recent day's rows. Keep
        // only IDs for this prefix and load their text in small batches.
        const WINDOW: usize = 8192;
        if request.limit == 0 || request.limit > WINDOW {
            return Ok(None);
        }
        let snapshot = self
            .connection
            .unchecked_transaction()
            .map_err(|e| self.classify(e))?;
        if !solstone_core_indexer_store::chunk_sources::chunk_keys_ready(&snapshot)
            || !self.has_table("chunks_docsize")?
        {
            return Ok(None);
        }
        // Like the MATCH path, fall back if a writer left a row unmapped.
        // FTS5's document-size table enumerates row IDs without their text.
        let mut checks = self.current_checks()?;
        if !checks.mapped {
            #[cfg(test)]
            {
                checks.mapping_calls += 1;
            }
            let missing: bool = snapshot
                .query_row(
                    "SELECT EXISTS (SELECT 1 FROM chunks_docsize d LEFT JOIN chunk_sources s \
             ON s.rowid=d.id WHERE s.rowid IS NULL)",
                    [],
                    |row| row.get(0),
                )
                .map_err(|e| self.classify(e))?;
            if missing {
                return Ok(None);
            }
            checks.mapped = true;
        }
        let dates = request.day.as_ref().map_or_else(
            || EffectiveDateConstraint::Range {
                day_from: request.day_from.clone(),
                day_to: request.day_to.clone(),
            },
            |day| EffectiveDateConstraint::Exact(day.clone()),
        );
        let (clause, params) = effective_date_sql_clause(&dates);
        let mut keys = SqlPlan {
            where_clause: format!("1=1{clause}"),
            params,
            has_live_match_expression: false,
            key: None,
        };
        append_connection_start_after(&mut keys, request.start_after.as_ref());
        append_excluded_days(&mut keys, &request.exclude_days);
        // The prefix must use real text rows for admission. A legacy writer
        // may reuse a row ID with a different path in the mapping.
        // First pages for different kinds use the same ordered IDs. Only
        // share this bounded list without a cursor or day exclusions.
        let first = request.start_after.is_none() && request.exclude_days.is_empty();
        let ids =
            if first && let Some((_, ids)) = checks.prefix.as_ref().filter(|(d, _)| *d == dates) {
                Arc::clone(ids)
            } else {
                let ids = snapshot
                    .prepare(&format!(
                        "SELECT rowid FROM chunk_sources WHERE {} \
             ORDER BY COALESCE(day, '') DESC, path DESC, idx DESC, rowid ASC LIMIT {}",
                        keys.where_clause,
                        WINDOW + 1
                    ))
                    .and_then(|mut stmt| {
                        stmt.query_map(params_from_iter(&keys.params), |row| row.get::<_, i64>(0))?
                            .collect::<rusqlite::Result<Vec<_>>>()
                    })
                    .map_err(|e| self.classify(e))?;
                let ids = Arc::new(ids);
                if first {
                    checks.prefix = Some((dates, Arc::clone(&ids)));
                }
                ids
            };
        let (extra, joins) = self.hit_projection()?;
        let mut hits = Vec::new();
        let mut admit = |batch: &[i64]| -> Result<bool, IndexAccessError> {
            let sql = format!(
                "SELECT content, path, day, facet, agent, stream, idx, 0.0, chunks.rowid, {extra} \
                 FROM chunks{joins} WHERE chunks.rowid IN ({}) AND {} \
                 ORDER BY COALESCE(day, '') DESC, path DESC, idx DESC, chunks.rowid ASC",
                category_placeholders(batch.len()),
                plan.where_clause
            );
            let mut values: Vec<Value> = batch.iter().copied().map(Value::Integer).collect();
            values.extend(plan.params.iter().cloned().map(Value::Text));
            hits.extend(self.hit_rows(&sql, &values)?);
            hits.truncate(request.limit);
            Ok(hits.len() == request.limit)
        };
        let prefix = &ids[..ids.len().min(WINDOW)];
        for batch in prefix.chunks(256) {
            if admit(batch)? {
                return Ok(Some(hits));
            }
        }
        if ids.len() <= WINDOW {
            return Ok(Some(hits));
        }

        // Sparse filters exhausted the cheap prefix. Order only candidate
        // keys. Test the complete row predicate in the same read snapshot.
        // For a short range, discard other days before looking up paths.
        // For open history, classify once per file instead of once per chunk.
        let Some(key) = &plan.key else {
            return Ok(None);
        };
        let (filter, params) = if request.day.is_some() || request.day_from.is_some() {
            (key.clause.clone(), key.params.clone())
        } else {
            let (filter, params) = classification_filter(boundary);
            keys.params.extend(params);
            (
                format!(
                    "{} AND path IN (SELECT cc.path FROM chunk_classification cc WHERE {filter})",
                    keys.where_clause
                ),
                keys.params,
            )
        };
        let sql = format!(
            "SELECT rowid FROM chunk_sources AS chunks WHERE {filter}
             ORDER BY COALESCE(day, '') DESC, path DESC, idx DESC, rowid ASC"
        );
        let mut stmt = snapshot.prepare(&sql).map_err(|e| self.classify(e))?;
        let rows = stmt
            .query_map(params_from_iter(params), |row| row.get::<_, i64>(0))
            .map_err(|e| self.classify(e))?;
        let examined: std::collections::HashSet<_> = prefix.iter().copied().collect();
        let mut batch = Vec::with_capacity(256);
        for row in rows {
            let id = row.map_err(|e| self.classify(e))?;
            if examined.contains(&id) {
                continue;
            }
            batch.push(id);
            if batch.len() == 256 {
                if admit(&batch)? {
                    return Ok(Some(hits));
                }
                batch.clear();
            }
        }
        if !batch.is_empty() {
            admit(&batch)?;
        }
        Ok(Some(hits))
    }

    fn fetch_connection_hits(
        &mut self,
        plan: &SqlPlan,
        limit: usize,
        order: Order,
        start_after: Option<&crate::types::ConnectionStartAfter>,
        collapse_segments: bool,
    ) -> Result<Vec<SearchHit>, IndexAccessError> {
        const CONNECTION_RECENCY_ORDER: &str =
            "ORDER BY COALESCE(day, '') DESC, path DESC, idx DESC";
        self.fetch_hook()?;
        if limit == 0 {
            return Ok(Vec::new());
        }
        match order {
            Order::Recency => {
                if let Some(key) = &plan.key
                    && solstone_core_indexer_store::chunk_sources::chunk_keys_ready(
                        &self.connection,
                    )
                    && let Some(hits) = self.fetch_connection_hits_by_keys(plan, key, limit)?
                {
                    return Ok(hits);
                }
                self.query_hits(plan, limit, 0, CONNECTION_RECENCY_ORDER)
            }
            Order::Relevance => {
                if let Some(hits) =
                    self.first_relevance_page(plan, limit, start_after, collapse_segments)?
                {
                    return Ok(hits);
                }
                if let Some(key) = &plan.key
                    && solstone_core_indexer_store::chunk_sources::chunk_keys_ready(
                        &self.connection,
                    )
                    && let Some(hits) = self.fetch_connection_hits_by_keys_relevance(
                        plan,
                        key,
                        limit,
                        start_after,
                        collapse_segments,
                    )?
                {
                    return Ok(hits);
                }
                self.fetch_connection_hits_relevance(plan, limit, start_after, collapse_segments)
            }
        }
    }

    /// Only complete score groups can decide a page. A tie crossing the window,
    /// hidden rows, or several hits in one segment can leave too few winners;
    /// in that case the ordinary exhaustive query decides it.
    fn first_relevance_page(
        &self,
        plan: &SqlPlan,
        limit: usize,
        start_after: Option<&crate::types::ConnectionStartAfter>,
        collapse_segments: bool,
    ) -> Result<Option<Vec<SearchHit>>, IndexAccessError> {
        const WINDOW: usize = FIRST_RELEVANCE_WINDOW;
        if limit > WINDOW {
            return Ok(None);
        }
        let Some(rest) = plan.where_clause.strip_prefix(MATCH_CLAUSE) else {
            return Ok(None);
        };
        // Keep rowids and scores tied to the same index snapshot as admission.
        let snapshot = self
            .connection
            .unchecked_transaction()
            .map_err(|e| self.classify(e))?;
        let mut statement = snapshot.prepare(
            "SELECT rowid, bm25(chunks) FROM chunks WHERE chunks MATCH ? ORDER BY bm25(chunks) LIMIT ?",
        ).map_err(|e| self.classify(e))?;
        let mut ranked = statement
            .query_map(
                rusqlite::params![plan.params[0], (WINDOW + 1) as i64],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, f64>(1)?)),
            )
            .and_then(|rows| rows.collect::<rusqlite::Result<Vec<_>>>())
            .map_err(|e| self.classify(e))?;
        let complete = ranked.len() <= WINDOW;
        if !complete {
            let cutoff = ranked[WINDOW].1;
            ranked.truncate(ranked.partition_point(|(_, score)| *score < cutoff));
            if ranked.len() < limit {
                return Ok(None);
            }
        }
        if ranked.is_empty() {
            return Ok(Some(Vec::new()));
        }
        let matched = format!(
            "VALUES {}",
            std::iter::repeat_n("(?,?)", ranked.len())
                .collect::<Vec<_>>()
                .join(",")
        );
        let values = ranked
            .into_iter()
            .flat_map(|(rid, score)| [Value::Integer(rid), Value::Real(score)])
            .collect();
        let hits = self.pick_relevance_hits(
            plan,
            rest,
            &matched,
            values,
            limit,
            start_after,
            collapse_segments,
        )?;
        Ok((complete || hits.len() == limit).then_some(hits))
    }

    /// Relevance-ordered connection search using the FTS5 inverted index and
    /// `chunk_sources` keys so that `chunks` content pages are only read for
    /// returned batches (and lazily for any collapsed group that spans the
    /// continuation cursor). `bm25(chunks)` reads only postings and `docsize`.
    fn fetch_connection_hits_by_keys_relevance(
        &mut self,
        plan: &SqlPlan,
        key: &KeyPlan,
        limit: usize,
        start_after: Option<&crate::types::ConnectionStartAfter>,
        collapse_segments: bool,
    ) -> Result<Option<Vec<SearchHit>>, IndexAccessError> {
        if limit == 0 {
            return Ok(Some(Vec::new()));
        }
        let Some((expression, row_clause, row_params)) = keyed_row_clause(plan, key) else {
            return Ok(None);
        };
        let key_clause = &key.clause;
        let collapse_expr = if collapse_segments {
            "solstone_relevance_collapse_key(chunks.path)"
        } else {
            "NULL"
        };
        let mut values = vec![Value::Text(expression.clone())];
        values.extend(key.params.iter().cloned().map(Value::Text));
        let sql = format!(
            "WITH matched(rid, score) AS MATERIALIZED (SELECT rowid, bm25(chunks) FROM chunks WHERE chunks MATCH ?) \
             SELECT matched.rid, matched.score, (chunks.rowid IS NULL) AS unkeyed, \
                    solstone_relevance_tie_priority(chunks.path) AS tie_priority, \
                    COALESCE(chunks.day, '') AS day, COALESCE(chunks.path, '') AS path, \
                    COALESCE(chunks.idx, 0) AS idx, \
                    {collapse_expr} AS collapse_key \
             FROM matched LEFT JOIN chunk_sources AS chunks ON chunks.rowid = matched.rid \
             WHERE chunks.rowid IS NULL OR ({key_clause}) \
             ORDER BY unkeyed DESC, matched.score ASC, tie_priority ASC, \
                      COALESCE(chunks.day, '') DESC, chunks.path DESC, chunks.idx DESC, matched.rid DESC"
        );
        let (extra_columns, joins) = self.hit_projection()?;
        let batch = limit.min(500);
        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|error| self.classify(error))?;
        let mut candidates = statement
            .query(params_from_iter(values.iter()))
            .map_err(|error| self.classify(error))?;
        let mut hits = Vec::new();
        let mut pending: Vec<(i64, f64, Option<String>)> = Vec::with_capacity(batch);
        let mut seen_groups: BTreeSet<String> = BTreeSet::new();
        let mut pre_cursor_groups: BTreeMap<String, Vec<i64>> = BTreeMap::new();
        let mut first = true;
        loop {
            let row = candidates.next().map_err(|error| self.classify(error))?;
            let done = row.is_none();
            if let Some(row) = row {
                let unkeyed: bool = row.get(2).map_err(|error| self.classify(error))?;
                if first && unkeyed {
                    return Ok(None);
                }
                first = false;
                let rid: i64 = row.get(0).map_err(|error| self.classify(error))?;
                let score: f64 = row.get(1).map_err(|error| self.classify(error))?;
                let tie_priority: i64 = row.get(3).map_err(|error| self.classify(error))?;
                let day: String = row.get(4).map_err(|error| self.classify(error))?;
                let path: String = row.get(5).map_err(|error| self.classify(error))?;
                let idx: i64 = row.get(6).map_err(|error| self.classify(error))?;
                let collapse_key: Option<String> =
                    row.get(7).map_err(|error| self.classify(error))?;

                if let Some(anchor) = start_after
                    && !is_after_relevance_start_after(
                        score,
                        tie_priority,
                        &day,
                        &path,
                        idx,
                        anchor,
                    )
                {
                    if let Some(group) = collapse_key {
                        pre_cursor_groups.entry(group).or_default().push(rid);
                    }
                    continue;
                }

                if let Some(group) = collapse_key.as_deref() {
                    if seen_groups.contains(group) {
                        continue;
                    }
                    if let Some(prior_rids) = pre_cursor_groups.remove(group)
                        && self.any_rowid_admitted(&prior_rids, &row_clause, row_params)?
                    {
                        seen_groups.insert(group.to_owned());
                        continue;
                    }
                }

                pending.push((rid, score, collapse_key));
                let target_batch = (limit - hits.len()).clamp(1, batch);
                if pending.len() < target_batch {
                    continue;
                }
            }
            if !pending.is_empty() {
                let sql = format!(
                    "SELECT content, path, day, facet, agent, stream, idx, 0.0, chunks.rowid, {extra_columns} \
                     FROM chunks{joins} WHERE chunks.rowid IN ({}) AND {row_clause}",
                    category_placeholders(pending.len())
                );
                let mut row_values: Vec<Value> = pending
                    .iter()
                    .map(|(rid, _, _)| Value::Integer(*rid))
                    .collect();
                row_values.extend(row_params.iter().cloned().map(Value::Text));
                let mut admitted: BTreeMap<i64, SearchHit> = self
                    .hit_rows(&sql, &row_values)?
                    .into_iter()
                    .map(|hit| (hit.row_id, hit))
                    .collect();
                for (row_id, score, collapse_key) in pending.drain(..) {
                    if let Some(mut hit) = admitted.remove(&row_id) {
                        if let Some(group) = collapse_key
                            && !seen_groups.insert(group)
                        {
                            continue;
                        }
                        hit.score = score;
                        hits.push(hit);
                        if hits.len() == limit {
                            return Ok(Some(hits));
                        }
                    }
                }
            }
            if done {
                return Ok(Some(hits));
            }
        }
    }

    fn any_rowid_admitted(
        &self,
        rids: &[i64],
        row_clause: &str,
        row_params: &[String],
    ) -> Result<bool, IndexAccessError> {
        for chunk in rids.chunks(500) {
            let sql = format!(
                "SELECT 1 FROM chunks WHERE chunks.rowid IN ({}) AND {row_clause} LIMIT 1",
                category_placeholders(chunk.len())
            );
            let mut values: Vec<Value> = chunk.iter().copied().map(Value::Integer).collect();
            values.extend(row_params.iter().cloned().map(Value::Text));
            let found: Option<i64> = self
                .connection
                .query_row(&sql, params_from_iter(values.iter()), |row| row.get(0))
                .optional()
                .map_err(|error| self.classify(error))?;
            if found.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn fetch_connection_hits_relevance(
        &mut self,
        plan: &SqlPlan,
        limit: usize,
        start_after: Option<&crate::types::ConnectionStartAfter>,
        collapse_segments: bool,
    ) -> Result<Vec<SearchHit>, IndexAccessError> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        if let Some(words) = WordClause::of(&plan.where_clause) {
            return self.pick_relevance_hits(
                plan,
                words.rest,
                &words.ranked(false),
                plan.params[..words.binding_count()]
                    .iter()
                    .cloned()
                    .map(Value::Text)
                    .collect(),
                limit,
                start_after,
                collapse_segments,
            );
        }
        let Some(rest) = plan.where_clause.strip_prefix(MATCH_CLAUSE) else {
            return self.query_hits(
                plan,
                limit,
                0,
                "ORDER BY bm25(chunks) ASC, COALESCE(day, '') DESC, path DESC, idx DESC",
            );
        };
        let Some(expression) = plan.params.first() else {
            return Ok(Vec::new());
        };
        self.pick_relevance_hits(
            plan,
            rest,
            "SELECT rowid, bm25(chunks) FROM chunks WHERE chunks MATCH ?",
            vec![Value::Text(expression.clone())],
            limit,
            start_after,
            collapse_segments,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn pick_relevance_hits(
        &self,
        plan: &SqlPlan,
        rest: &str,
        matched: &str,
        mut values: Vec<Value>,
        limit: usize,
        start_after: Option<&crate::types::ConnectionStartAfter>,
        collapse_segments: bool,
    ) -> Result<Vec<SearchHit>, IndexAccessError> {
        let (extra_columns, joins) = self.hit_projection()?;
        let base_where = format!("1=1{rest}");
        let collapse_expr = if collapse_segments {
            "solstone_relevance_collapse_key(chunks.path)"
        } else {
            "NULL"
        };
        let binding_count =
            WordClause::of(&plan.where_clause).map_or(1, |words| words.binding_count());
        values.extend(
            plan.params[binding_count..]
                .iter()
                .cloned()
                .map(Value::Text),
        );
        let mut outer_filter = String::from("1=1");
        append_relevance_start_after(&mut outer_filter, &mut values, start_after);
        values.push(Value::Integer(limit as i64));
        let sql = format!(
            "WITH matched(rid, score) AS MATERIALIZED ({matched}), \
             admitted AS MATERIALIZED ( \
                 SELECT matched.rid AS rid, matched.score AS score, \
                        solstone_relevance_tie_priority(chunks.path) AS tie_priority, \
                        chunks.day AS day, chunks.path AS path, chunks.idx AS idx, \
                        {collapse_expr} AS collapse_key \
                 FROM matched CROSS JOIN chunks ON chunks.rowid = matched.rid \
                 WHERE ({base_where}) \
             ), \
             picked AS ( \
                 SELECT rid, score, tie_priority, day, path, idx FROM ( \
                     SELECT rid, score, tie_priority, day, path, idx \
                     FROM admitted \
                     WHERE collapse_key IS NULL \
                     UNION ALL \
                     SELECT rid, score, tie_priority, day, path, idx FROM ( \
                         SELECT rid, score, tie_priority, day, path, idx, \
                                ROW_NUMBER() OVER (PARTITION BY collapse_key ORDER BY score ASC, tie_priority ASC, COALESCE(day, '') DESC, path DESC, idx DESC, rid DESC) AS rn \
                         FROM admitted \
                         WHERE collapse_key IS NOT NULL \
                     ) WHERE rn = 1 \
                 ) \
                 WHERE {outer_filter} \
                 ORDER BY score ASC, tie_priority ASC, COALESCE(day, '') DESC, path DESC, idx DESC, rid DESC \
                 LIMIT ? \
             ) \
             SELECT chunks.content, chunks.path, chunks.day, chunks.facet, chunks.agent, \
                    chunks.stream, chunks.idx, picked.score, chunks.rowid, {extra_columns} \
             FROM picked JOIN chunks ON chunks.rowid = picked.rid{joins} \
             ORDER BY picked.score ASC, picked.tie_priority ASC, COALESCE(chunks.day, '') DESC, chunks.path DESC, chunks.idx DESC, picked.rid DESC"
        );
        self.hit_rows(&sql, &values)
    }

    /// The connection's recency order, picked from the path lookup's keys so
    /// that only the returned rows' words are read: a common word matches
    /// most of the index, and reading every match's row to sort it is what
    /// made a first search after a restart, with the index not yet in
    /// memory, outrun an agent's deadline. The keys put the candidates in
    /// order once, and the full plan decides them a batch at a time. `None`
    /// when a matched row has no keys, or the plan has no match to pick from,
    /// so the caller reads the rows instead.
    fn fetch_connection_hits_by_keys(
        &mut self,
        plan: &SqlPlan,
        key: &KeyPlan,
        limit: usize,
    ) -> Result<Option<Vec<SearchHit>>, IndexAccessError> {
        if limit == 0 {
            return Ok(Some(Vec::new()));
        }
        let Some((expression, row_clause, row_params)) = keyed_row_clause(plan, key) else {
            return Ok(None);
        };
        // A matched row with no keys sorts first, so the first candidate shows
        // whether the keys cover the match.
        let sql = format!(
            "WITH matched(rid) AS MATERIALIZED (SELECT rowid FROM chunks WHERE chunks MATCH ?) \
             SELECT matched.rid, chunks.rowid IS NULL \
             FROM matched LEFT JOIN chunk_sources AS chunks ON chunks.rowid = matched.rid \
             WHERE chunks.rowid IS NULL OR ({}) \
             ORDER BY chunks.rowid IS NULL DESC, COALESCE(chunks.day, '') DESC, chunks.path DESC, \
             chunks.idx DESC, matched.rid DESC",
            key.clause
        );
        let (extra_columns, joins) = self.hit_projection()?;
        let batch = limit.min(500);
        let mut values = vec![Value::Text(expression.clone())];
        values.extend(key.params.iter().cloned().map(Value::Text));
        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|error| self.classify(error))?;
        let mut candidates = statement
            .query(params_from_iter(values.iter()))
            .map_err(|error| self.classify(error))?;
        let mut hits = Vec::new();
        let mut pending = Vec::with_capacity(batch);
        let mut first = true;
        loop {
            let row = candidates.next().map_err(|error| self.classify(error))?;
            let done = row.is_none();
            if let Some(row) = row {
                let unkeyed: bool = row.get(1).map_err(|error| self.classify(error))?;
                if first && unkeyed {
                    return Ok(None);
                }
                first = false;
                pending.push(row.get::<_, i64>(0).map_err(|error| self.classify(error))?);
                if pending.len() < batch {
                    continue;
                }
            }
            if !pending.is_empty() {
                let sql = format!(
                    "SELECT content, path, day, facet, agent, stream, idx, 0.0, chunks.rowid, {extra_columns} \
                     FROM chunks{joins} WHERE chunks.rowid IN ({}) AND {row_clause}",
                    category_placeholders(pending.len())
                );
                let mut values: Vec<Value> = pending.iter().copied().map(Value::Integer).collect();
                values.extend(row_params.iter().cloned().map(Value::Text));
                let mut admitted: BTreeMap<i64, SearchHit> = self
                    .hit_rows(&sql, &values)?
                    .into_iter()
                    .map(|hit| (hit.row_id, hit))
                    .collect();
                for row_id in pending.drain(..) {
                    if let Some(hit) = admitted.remove(&row_id) {
                        hits.push(hit);
                        if hits.len() == limit {
                            return Ok(Some(hits));
                        }
                    }
                }
            }
            if done {
                return Ok(Some(hits));
            }
        }
    }

    /// Fast withheld-body probe that avoids scanning millions of FTS5 matches
    /// for common words across non-body rows.
    ///
    /// Returns `Ok(Some(found))` when settled cleanly, or `Ok(None)` to fall
    /// back to the general keyed/row scan (e.g. legacy indexes without ready
    /// `chunk_sources` keys, or journals with very large body candidate sets).
    fn withheld_body_fast(
        &self,
        journal: &Path,
        boundary: &ConnectionBoundary,
        owner_request: &SearchRequest,
        reference_date: Date,
        compilation: &QueryCompilation,
    ) -> Result<Option<bool>, IndexAccessError> {
        const RARE_MATCH_CAP: usize = 256;
        const CANDIDATE_ROWID_CAP: usize = 500_000;

        if boundary.categories().is_empty()
            || matches!(boundary.scope(), ConnectionScope::ChosenFacets { ids } if ids.is_empty())
        {
            return Ok(Some(false));
        }
        let admits_body = boundary.categories().contains(&AdmittedCategory::Body)
            && boundary.selects_kind(AdmittedCategory::Body);
        let admits_facets = boundary.categories().contains(&AdmittedCategory::Facets)
            && boundary.selects_kind(AdmittedCategory::Facets);
        if !admits_body && !admits_facets {
            return Ok(Some(false));
        }

        if solstone_core_indexer_store::word_search::uses_word_search(
            &compilation.temporal.remaining_text,
        ) {
            return Ok(None);
        }
        let options = PlanOptions {
            boundary: Some(boundary),
            activity_text: self.activity_text,
            ..PlanOptions::default()
        };
        let initial_plan = plan_with_options(
            compilation.outcome.clone(),
            &compilation.temporal,
            owner_request,
            options,
        );

        // 1. Small FTS5 match set (rare/normal queries): evaluate the exact
        // matched rowids inside one snapshot without scanning `chunk_classification`
        // or opening files unrelated to the matched rows.
        if let Some(rest) = initial_plan.where_clause.strip_prefix(MATCH_CLAUSE)
            && let Some(expression) = initial_plan.params.first()
        {
            let tx = self
                .connection
                .unchecked_transaction()
                .map_err(|error| self.classify(error))?;
            let matched: Vec<i64> = {
                let mut stmt = tx
                    .prepare("SELECT rowid FROM chunks WHERE chunks MATCH ? LIMIT ?")
                    .map_err(|error| self.classify(error))?;
                stmt.query_map(
                    params![expression.as_str(), (RARE_MATCH_CAP + 1) as i64],
                    |row| row.get(0),
                )
                .map_err(|error| self.classify(error))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| self.classify(error))?
            };
            if matched.len() <= RARE_MATCH_CAP {
                let row_params = &initial_plan.params[1..];
                if !matched.is_empty() {
                    let body_row_clause = format!("1=1{rest} AND {WITHHELD_BODY_PATH_CLAUSE}");
                    self.ask_only_for_body(true);
                    if self.any_rowid_admitted_on(&tx, &matched, &body_row_clause, row_params)? {
                        return Ok(Some(true));
                    }
                }
                if !owner_request.relax {
                    return Ok(Some(false));
                }
                let relaxed_plans = relaxed_candidate_plans(
                    compilation,
                    owner_request,
                    reference_date,
                    self.journal_root(),
                    options,
                );
                if relaxed_plans.is_empty() {
                    return Ok(Some(false));
                }
                if !matched.is_empty() {
                    let row_clause = format!("1=1{rest}");
                    self.ask_only_for_body(false);
                    if self.any_rowid_admitted_on(&tx, &matched, &row_clause, row_params)? {
                        // A non-body row matched the strict plan, so relaxation will not run.
                        return Ok(Some(false));
                    }
                }
                // Zero rows matched the strict plan and relaxation candidates exist:
                // drop this snapshot and let candidate-path inversion handle relaxation.
            }
        }

        // 2. Large FTS5 match set (common words like "the"), date-only browse,
        // or relaxed query: invert via `chunk_classification` + `chunk_sources`
        // inside one read snapshot so only actual body-bearing paths are probed.
        let _snapshot = self
            .connection
            .unchecked_transaction()
            .map_err(|error| self.classify(error))?;
        if !solstone_core_indexer_store::chunk_sources::chunk_keys_ready(&self.connection) {
            return Ok(None);
        }
        let predicate = QueryPredicate::new(
            compilation.outcome.clone(),
            &compilation.temporal,
            predicate_input(owner_request),
        );
        let candidate_paths = self.collect_withheld_body_candidate_paths(
            journal,
            boundary,
            admits_body,
            admits_facets,
            &predicate.effective_date,
        )?;
        if candidate_paths.is_empty() {
            return Ok(Some(false));
        }
        let Some(candidate_rowids) = self.withheld_body_rowids_for_paths(
            &candidate_paths,
            &predicate.effective_date,
            CANDIDATE_ROWID_CAP,
        )?
        else {
            return Ok(None);
        };
        if candidate_rowids.is_empty() {
            return Ok(Some(false));
        }

        let initial_body_plan = SqlPlan {
            where_clause: format!(
                "{} AND {WITHHELD_BODY_PATH_CLAUSE}",
                initial_plan.where_clause
            ),
            params: initial_plan.params.clone(),
            has_live_match_expression: initial_plan.has_live_match_expression,
            key: None,
        };
        self.ask_only_for_body(true);
        if self.any_rowid_matches_plan(&candidate_rowids, &initial_body_plan)? {
            return Ok(Some(true));
        }
        if !owner_request.relax {
            return Ok(Some(false));
        }
        let relaxed_plans = relaxed_candidate_plans(
            compilation,
            owner_request,
            reference_date,
            self.journal_root(),
            options,
        );
        if relaxed_plans.is_empty() {
            return Ok(Some(false));
        }
        self.ask_only_for_body(false);
        if self.any_row(&initial_plan)? {
            return Ok(Some(false));
        }
        for (_, rung) in relaxed_plans {
            let rung_body = SqlPlan {
                where_clause: format!("{} AND {WITHHELD_BODY_PATH_CLAUSE}", rung.where_clause),
                params: rung.params.clone(),
                has_live_match_expression: rung.has_live_match_expression,
                key: None,
            };
            self.ask_only_for_body(true);
            if self.any_rowid_matches_plan(&candidate_rowids, &rung_body)? {
                return Ok(Some(true));
            }
            self.ask_only_for_body(false);
            if self.any_row(&rung)? {
                return Ok(Some(false));
            }
        }
        Ok(Some(false))
    }

    fn collect_withheld_body_candidate_paths(
        &self,
        journal: &Path,
        boundary: &ConnectionBoundary,
        admits_body: bool,
        admits_facets: bool,
        effective_date: &EffectiveDateConstraint,
    ) -> Result<Vec<String>, IndexAccessError> {
        let mut scope_clause = String::new();
        let mut scope_params: Vec<String> = Vec::new();
        append_facet_scope(boundary, &mut scope_clause, &mut scope_params);

        let query_paths = |where_extra: &str| -> Result<Vec<String>, IndexAccessError> {
            let sql = format!(
                "SELECT cc.path FROM chunk_classification cc \
                 WHERE cc.eligible=1 AND cc.unclassified=0 AND ({where_extra}){scope_clause}"
            );
            let mut stmt = self
                .connection
                .prepare(&sql)
                .map_err(|error| self.classify(error))?;
            let rows = stmt
                .query_map(params_from_iter(scope_params.iter()), |row| {
                    row.get::<_, String>(0)
                })
                .map_err(|error| self.classify(error))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| self.classify(error))?;
            Ok(rows)
        };

        let mut candidates = BTreeSet::new();
        if admits_body {
            let mut direct_globs: Vec<String> =
                solstone_core_format::content::body_material::BODY_IMPORT_STREAMS
                    .iter()
                    .map(|stream| format!("cc.path GLOB '*/{stream}/*'"))
                    .collect();
            direct_globs.push("cc.path GLOB '*/body.md'".to_owned());
            let direct = query_paths(&direct_globs.join(" OR "))?;
            for path in direct {
                if solstone_core_format::content::kinds::agent_indexed_permission(
                    Some(journal),
                    &path,
                ) == Some(AdmittedCategory::Body)
                {
                    candidates.insert(path);
                }
            }
            let summaries = query_paths(
                "cc.path >= 'imports/' AND cc.path < 'imports0' \
                 AND cc.path GLOB 'imports/*/summary.md'",
            )?;
            for path in summaries {
                if solstone_core_format::content::kinds::agent_indexed_permission(
                    Some(journal),
                    &path,
                ) == Some(AdmittedCategory::Body)
                {
                    candidates.insert(path);
                }
            }
        }

        if admits_facets {
            let mut activity_paths = query_paths(
                "cc.path >= 'facets/' AND cc.path < 'facets0' \
                 AND cc.path LIKE 'facets/%/activities/%.jsonl'",
            )?;
            if !activity_paths.is_empty()
                && !matches!(effective_date, EffectiveDateConstraint::None)
            {
                activity_paths =
                    self.filter_paths_by_effective_date(&activity_paths, effective_date)?;
            }
            let body_open = body_data_open(Some(journal));
            let mut raw = Vec::new();
            for path in activity_paths {
                let full_path = journal.join(&path);
                raw.clear();
                match std::fs::File::open(&full_path)
                    .and_then(|mut file| file.read_to_end(&mut raw))
                {
                    Ok(_) => {
                        let has_strava = bytes_contain(
                            &raw,
                            solstone_core_format::content::strava_body::STRAVA_STREAM.as_bytes(),
                        );
                        let has_body = body_open && raw_has_body_record_source(&raw);
                        if has_strava || has_body {
                            candidates.insert(path);
                        }
                    }
                    Err(_) => {
                        // An unreadable activity file cannot vouch for Strava lines
                        // (it gives none back), but a stale `BODY_ENTRY_LINE`
                        // chunk still reaches the caller's admission when body data
                        // is open.
                        if body_open {
                            candidates.insert(path);
                        }
                    }
                }
            }
        }

        Ok(candidates.into_iter().collect())
    }

    fn filter_paths_by_effective_date(
        &self,
        paths: &[String],
        effective_date: &EffectiveDateConstraint,
    ) -> Result<Vec<String>, IndexAccessError> {
        let (date_clause, date_params) = effective_date_sql_clause(effective_date);
        let mut kept = Vec::new();
        for batch in paths.chunks(500) {
            let sql = format!(
                "SELECT DISTINCT path FROM chunk_sources WHERE path IN ({}){date_clause}",
                category_placeholders(batch.len()),
            );
            let mut values: Vec<Value> = batch.iter().cloned().map(Value::Text).collect();
            values.extend(date_params.iter().cloned().map(Value::Text));
            let mut stmt = self
                .connection
                .prepare(&sql)
                .map_err(|error| self.classify(error))?;
            let rows = stmt
                .query_map(params_from_iter(values.iter()), |row| {
                    row.get::<_, String>(0)
                })
                .map_err(|error| self.classify(error))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| self.classify(error))?;
            kept.extend(rows);
        }
        Ok(kept)
    }

    fn withheld_body_rowids_for_paths(
        &self,
        paths: &[String],
        effective_date: &EffectiveDateConstraint,
        cap: usize,
    ) -> Result<Option<Vec<i64>>, IndexAccessError> {
        let (date_clause, date_params) = effective_date_sql_clause(effective_date);
        let mut rowids = Vec::new();
        for batch in paths.chunks(500) {
            let remaining = (cap + 1).saturating_sub(rowids.len());
            let sql = format!(
                "SELECT rowid FROM chunk_sources WHERE path IN ({}){date_clause} LIMIT ?",
                category_placeholders(batch.len()),
            );
            let mut values: Vec<Value> = batch.iter().cloned().map(Value::Text).collect();
            values.extend(date_params.iter().cloned().map(Value::Text));
            values.push(Value::Integer(remaining as i64));
            let mut stmt = self
                .connection
                .prepare(&sql)
                .map_err(|error| self.classify(error))?;
            let rows = stmt
                .query_map(params_from_iter(values.iter()), |row| row.get::<_, i64>(0))
                .map_err(|error| self.classify(error))?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| self.classify(error))?;
            rowids.extend(rows);
            if rowids.len() > cap {
                return Ok(None);
            }
        }
        Ok(Some(rowids))
    }

    fn any_rowid_matches_plan(
        &self,
        rowids: &[i64],
        plan: &SqlPlan,
    ) -> Result<bool, IndexAccessError> {
        // SQLite FTS5 evaluates `chunks MATCH ? AND chunks.rowid IN (...)` by
        // seeking each rowid separately through the posting list. That is fast
        // for a handful of candidates, while larger body corpora are faster
        // when streaming the posting list once and intersecting in memory.
        const DIRECT_PROBE_LIMIT: usize = 64;
        if rowids.len() > DIRECT_PROBE_LIMIT
            && let Some(rest) = plan.where_clause.strip_prefix(MATCH_CLAUSE)
            && let Some(expression) = plan.params.first()
        {
            let candidates: std::collections::HashSet<i64> = rowids.iter().copied().collect();
            let row_clause = format!("1=1{rest}");
            let row_params = &plan.params[1..];
            let mut stmt = self
                .connection
                .prepare("SELECT rowid FROM chunks WHERE chunks MATCH ?")
                .map_err(|error| self.classify(error))?;
            let mut rows = stmt
                .query([expression.as_str()])
                .map_err(|error| self.classify(error))?;
            let mut matched_batch = Vec::with_capacity(64);
            while let Some(row) = rows.next().map_err(|error| self.classify(error))? {
                let rid: i64 = row.get(0).map_err(|error| self.classify(error))?;
                if candidates.contains(&rid) {
                    matched_batch.push(rid);
                    if matched_batch.len() >= 64 {
                        if self.any_rowid_admitted_on(
                            &self.connection,
                            &matched_batch,
                            &row_clause,
                            row_params,
                        )? {
                            return Ok(true);
                        }
                        matched_batch.clear();
                    }
                }
            }
            if !matched_batch.is_empty()
                && self.any_rowid_admitted_on(
                    &self.connection,
                    &matched_batch,
                    &row_clause,
                    row_params,
                )?
            {
                return Ok(true);
            }
            return Ok(false);
        }

        for batch in rowids.chunks(500) {
            // Keep `plan.where_clause` at the front of WHERE so SQLite FTS5
            // uses its `MATCH` + `rowid IN (...)` point-lookup plan.
            let sql = format!(
                "SELECT 1 FROM chunks WHERE {} AND chunks.rowid IN ({}) LIMIT 1",
                plan.where_clause,
                category_placeholders(batch.len()),
            );
            let mut values: Vec<Value> = plan.params.iter().cloned().map(Value::Text).collect();
            values.extend(batch.iter().copied().map(Value::Integer));
            let found: Option<i64> = self
                .connection
                .query_row(&sql, params_from_iter(values.iter()), |row| row.get(0))
                .optional()
                .map_err(|error| self.classify(error))?;
            if found.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn any_rowid_admitted_on(
        &self,
        conn: &Connection,
        rids: &[i64],
        row_clause: &str,
        row_params: &[String],
    ) -> Result<bool, IndexAccessError> {
        for chunk in rids.chunks(500) {
            let sql = format!(
                "SELECT 1 FROM chunks WHERE chunks.rowid IN ({}) AND {row_clause} LIMIT 1",
                category_placeholders(chunk.len())
            );
            let mut values: Vec<Value> = chunk.iter().copied().map(Value::Integer).collect();
            values.extend(row_params.iter().cloned().map(Value::Text));
            let found: Option<i64> = conn
                .query_row(&sql, params_from_iter(values.iter()), |row| row.get(0))
                .optional()
                .map_err(|error| self.classify(error))?;
            if found.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether `plan` admits any row, with the keys picking the candidates
    /// when they can, so a common word that admits none doesn't read every
    /// match's row to say so.
    pub(crate) fn any_row(&self, plan: &SqlPlan) -> Result<bool, IndexAccessError> {
        if let Some(key) = &plan.key
            && solstone_core_indexer_store::chunk_sources::chunk_keys_ready(&self.connection)
            && let Some(found) = self.any_row_by_keys(plan, key)?
        {
            return Ok(found);
        }
        self.has_rows(plan)
    }

    /// `None` when a matched row has no keys, or the plan has no match.
    fn any_row_by_keys(
        &self,
        plan: &SqlPlan,
        key: &KeyPlan,
    ) -> Result<Option<bool>, IndexAccessError> {
        const BATCH: usize = 500;
        let Some((expression, row_clause, row_params)) = keyed_row_clause(plan, key) else {
            return Ok(None);
        };
        let sql = format!(
            "WITH matched(rid) AS NOT MATERIALIZED (SELECT rowid FROM chunks WHERE chunks MATCH ?) \
             SELECT matched.rid, chunks.rowid IS NULL \
             FROM matched LEFT JOIN chunk_sources AS chunks ON chunks.rowid = matched.rid \
             WHERE chunks.rowid IS NULL OR ({})",
            key.clause
        );
        let mut values = vec![Value::Text(expression.clone())];
        values.extend(key.params.iter().cloned().map(Value::Text));
        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|error| self.classify(error))?;
        let mut candidates = statement
            .query(params_from_iter(values.iter()))
            .map_err(|error| self.classify(error))?;
        let mut pending = Vec::with_capacity(BATCH);
        let mut target = 1;
        loop {
            let row = candidates.next().map_err(|error| self.classify(error))?;
            let done = row.is_none();
            if let Some(row) = row {
                if row
                    .get::<_, bool>(1)
                    .map_err(|error| self.classify(error))?
                {
                    return Ok(None);
                }
                pending.push(row.get::<_, i64>(0).map_err(|error| self.classify(error))?);
                if pending.len() < target {
                    continue;
                }
            }
            if !pending.is_empty() {
                let sql = format!(
                    "SELECT 1 FROM chunks WHERE chunks.rowid IN ({}) AND {row_clause} LIMIT 1",
                    category_placeholders(pending.len())
                );
                let mut values: Vec<Value> = pending.drain(..).map(Value::Integer).collect();
                values.extend(row_params.iter().cloned().map(Value::Text));
                let found: Option<i64> = self
                    .connection
                    .query_row(&sql, params_from_iter(values.iter()), |row| row.get(0))
                    .optional()
                    .map_err(|error| self.classify(error))?;
                if found.is_some() {
                    return Ok(Some(true));
                }
                target = (target * 2).min(BATCH);
            }
            if done {
                return Ok(Some(false));
            }
        }
    }

    fn fetch_hits_with_ordering(
        &mut self,
        plan: &SqlPlan,
        limit: usize,
        offset: usize,
        ordering: &str,
    ) -> Result<Vec<SearchHit>, IndexAccessError> {
        self.fetch_hook()?;
        self.query_hits(plan, limit, offset, ordering)
    }

    fn fetch_hook(&mut self) -> Result<(), IndexAccessError> {
        #[cfg(any(test, feature = "test-hooks"))]
        {
            if self.injected_fetch_failure {
                self.injected_fetch_failure = false;
                return Err(IndexAccessError::Unreadable {
                    path: self.path.clone(),
                    detail: "injected fetch failure".to_string(),
                });
            }
            self.fetch_hits_calls += 1;
        }
        Ok(())
    }

    fn query_hits(
        &mut self,
        plan: &SqlPlan,
        limit: usize,
        offset: usize,
        ordering: &str,
    ) -> Result<Vec<SearchHit>, IndexAccessError> {
        let (extra_columns, joins) = self.hit_projection()?;
        let sql = if let Some(words) = WordClause::of(&plan.where_clause) {
            let (rest, matched) = (words.rest, words.ranked(false));
            let ordering = ordering.replace("bm25(chunks)", "word_matches.score");
            format!(
                "WITH word_matches AS MATERIALIZED ({matched})
                 SELECT content, path, day, facet, agent, stream, idx, word_matches.score, chunks.rowid, {extra_columns}
                 FROM word_matches CROSS JOIN chunks ON chunks.rowid=word_matches.rid{joins}
                 WHERE 1=1{rest} {ordering} LIMIT ? OFFSET ?"
            )
        } else {
            format!(
                "SELECT content, path, day, facet, agent, stream, idx, bm25(chunks), chunks.rowid, {extra_columns} FROM chunks{joins} WHERE {} {ordering} LIMIT ? OFFSET ?",
                plan.where_clause
            )
        };
        let mut values: Vec<Value> = plan.params.iter().cloned().map(Value::Text).collect();
        values.push(Value::Text(usize_to_sql(limit)));
        values.push(Value::Text(usize_to_sql(offset)));
        self.hit_rows(&sql, &values)
    }

    fn hit_rows(&self, sql: &str, values: &[Value]) -> Result<Vec<SearchHit>, IndexAccessError> {
        let mut statement = self
            .connection
            .prepare(sql)
            .map_err(|error| self.classify(error))?;
        let rows = statement
            .query_map(params_from_iter(values.iter()), hit_from_row)
            .map_err(|error| self.classify(error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| self.classify(error))?;
        Ok(rows)
    }

    fn fetch_day_hits(
        &mut self,
        plan: &SqlPlan,
        days: &[String],
        per_day_limit: usize,
        passages: bool,
        display: bool,
        said: Option<&SaidBy<'_>>,
    ) -> Result<Vec<DayHits>, IndexAccessError> {
        let of_day = |day: &String| DayHits {
            day: day.clone(),
            ..DayHits::default()
        };
        if days.is_empty() {
            return Ok(Vec::new());
        }
        self.fetch_hook()?;
        if per_day_limit == 0 {
            return Ok(days.iter().map(of_day).collect());
        }

        let placeholders = std::iter::repeat_n("?", days.len())
            .collect::<Vec<_>>()
            .join(", ");
        let (score_expr, order_clause) = if plan.has_live_match_expression {
            (
                "bm25(chunks)",
                "ORDER BY day DESC, bm25(chunks) ASC, rowid ASC",
            )
        } else {
            ("0.0", "ORDER BY day DESC, rowid DESC")
        };
        let (extra_columns, joins) = self.hit_projection()?;
        let stamp = self.display_stamp_expression(display)?;
        let marked = if passages && plan.has_live_match_expression {
            "CASE WHEN path GLOB '*/conversation_transcript.jsonl' OR path GLOB '*/imported_audio.jsonl' OR path GLOB '*/codex_transcript.jsonl' OR path GLOB '*/claude_code_transcript.jsonl' THEN highlight(chunks,0,char(1),char(1)) END"
        } else {
            "NULL"
        };
        let word_clause = WordClause::of(&plan.where_clause);
        // Only selected passages need highlighting. Hold their match and
        // highlight statements in the same reader snapshot.
        let _snapshot = if passages && word_clause.is_some() {
            Some(
                self.connection
                    .unchecked_transaction()
                    .map_err(|error| self.classify(error))?,
            )
        } else {
            None
        };
        let sql = if let Some(words) = &word_clause {
            let (rest, matched) = (words.rest, words.ranked(true));
            format!(
                "WITH word_matches AS MATERIALIZED ({matched})
                 SELECT content, path, day, facet, agent, stream, idx, word_matches.score, chunks.rowid, {extra_columns}, NULL, {stamp}, word_matches.projected
                 FROM word_matches CROSS JOIN chunks ON chunks.rowid=word_matches.rid{joins}
                 WHERE 1=1{rest} AND day IN ({placeholders}) ORDER BY day DESC, word_matches.score ASC, chunks.rowid ASC"
            )
        } else {
            format!(
                "SELECT content, path, day, facet, agent, stream, idx, {score_expr}, chunks.rowid, {extra_columns}, {marked}, {stamp}, 0 FROM chunks{joins} WHERE {} AND day IN ({placeholders}) {order_clause}",
                plan.where_clause
            )
        };
        let mut values = plan.params.clone();
        values.extend(days.iter().cloned());

        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|error| self.classify(error))?;

        let mut day_hits_map: BTreeMap<String, DayRead> = days
            .iter()
            .map(|day| (day.clone(), DayRead::of(of_day(day))))
            .collect();
        let mut filled_days = 0_usize;
        let total_days_needed = days.len();
        let folding = said.is_some();

        let rows = statement
            .query_map(params_from_iter(values.iter()), |row| {
                let mut hit = hit_from_row(row)?;
                let marked: Option<String> = row.get(14)?;
                hit.display_stamp = row.get(15)?;
                let projected: u8 = row.get(16)?;
                if let Some(marked) = marked {
                    hit.match_spans = solstone_core_indexer_store::word_search::passage_spans(
                        &hit.text,
                        &marked,
                        projected != 0,
                        projected == 2,
                    );
                }
                Ok((hit, projected))
            })
            .map_err(|error| self.classify(error))?;

        let journal_root = self.journal_root().map(Path::to_path_buf);
        let mut source_checks = BTreeMap::new();
        for hit_res in rows {
            let (mut hit, projected) = hit_res.map_err(|error| self.classify(error))?;
            let Some(read) = day_hits_map
                .get_mut(&hit.metadata.day)
                .filter(|read| !read.done)
            else {
                continue;
            };
            if folding {
                if read.looked == LOOK_FOR_REPEATS {
                    read.done = true;
                    filled_days += 1;
                    if filled_days == total_days_needed {
                        break;
                    }
                    continue;
                }
                read.looked += 1;
            }
            let mut current = |hit: &SearchHit| {
                let Some(journal) = journal_root.as_deref().filter(|_| {
                    solstone_core_format::content::screen_text::is_screen_text_path(
                        &hit.metadata.path,
                    )
                }) else {
                    return true;
                };
                *source_checks
                    .entry((
                        hit.metadata.path.clone(),
                        hit.metadata.source_digest.clone(),
                    ))
                    .or_insert_with(|| {
                        solstone_core_indexer_store::screen_text_current_digest(
                            &self.connection,
                            journal,
                            &hit.metadata.path,
                        )
                        .ok()
                        .flatten()
                        .is_some_and(|digest| Some(&digest) == hit.metadata.source_digest.as_ref())
                    })
            };
            // One that is out of date says nothing, so another that would have
            // said the same is a hit of its own. Checking reads its file, which
            // a full day's other matches don't need.
            let full = read.found.hits.len() == per_day_limit;
            if !full && !current(&hit) {
                read.found.out_of_date += 1;
                continue;
            }
            let said = said.and_then(|said| said(&hit)).map(|said| {
                let Said {
                    keys,
                    time,
                    moment,
                    location_key,
                } = said;
                let before = keys.iter().filter_map(|key| read.said.get(key).copied());
                // Not all of them are shown.
                let same = before.min_by_key(|place| read.shown[*place].is_none());
                let beside = moment
                    .as_ref()
                    .filter(|_| same.is_none())
                    .and_then(|moment| read.moments.get(moment).copied());
                read.found.repeats += u64::from(same.or(beside).is_some());
                let place = same.or(beside).unwrap_or_else(|| {
                    read.shown.push(None);
                    read.shown.len() - 1
                });
                // A moment's hit shows its own words and not those of what is
                // folded into it, so only its own can be said again elsewhere.
                if beside.is_none() {
                    for key in keys {
                        read.said.entry(key).or_insert(place);
                    }
                }
                // Said before in another moment, it leaves this one to its
                // next best match.
                if same.is_none()
                    && let Some(moment) = moment
                {
                    read.moments.entry(moment).or_insert(place);
                }
                (
                    place,
                    beside.is_some(),
                    time.map(|time| SaidAt {
                        time,
                        path: hit.metadata.path.clone(),
                        group_offset_ms: hit.metadata.group_offset_ms,
                        location_key,
                    }),
                )
            });
            if let Some((place, beside, at)) = &said
                && let Some(row) = read.shown[*place]
            {
                // A repeated time links to the source too. Its heading can
                // have moved since the words were indexed.
                if !current(&hit) {
                    continue;
                }
                if !beside {
                    let said_at = read.found.said_at.entry(row).or_default();
                    said_at.extend(at.clone());
                } else {
                    read.found
                        .beside
                        .entry(row)
                        .or_default()
                        .push((hit.metadata.agent.clone(), hit.metadata.path.clone()));
                }
                continue;
            }
            if full {
                continue;
            }
            if let Some((place, _, at)) = said {
                read.shown[place] = Some(hit.row_id);
                read.found
                    .said_at
                    .insert(hit.row_id, at.into_iter().collect());
            }
            if passages && word_clause.is_some() {
                self.highlight_word_passage(&mut hit, &plan.params, projected)?;
            }
            read.found.hits.push(hit);
            if !folding && read.found.hits.len() == per_day_limit {
                read.done = true;
                filled_days += 1;
                if filled_days == total_days_needed {
                    break;
                }
            }
        }

        Ok(days
            .iter()
            .map(|day| {
                day_hits_map
                    .remove(day)
                    .map_or_else(|| of_day(day), |read| read.found)
            })
            .collect())
    }

    fn highlight_word_passage(
        &self,
        hit: &mut SearchHit,
        parameters: &[String],
        projected: u8,
    ) -> Result<(), IndexAccessError> {
        if !matches!(
            hit.metadata.path.rsplit('/').next(),
            Some(
                "conversation_transcript.jsonl"
                    | "imported_audio.jsonl"
                    | "codex_transcript.jsonl"
                    | "claude_code_transcript.jsonl"
            )
        ) {
            return Ok(());
        }
        let (sql, expression) = if projected == 2 {
            (
                "SELECT highlight(arabic_chunks,0,char(1),char(1)) FROM arabic_chunks WHERE rowid=? AND arabic_chunks MATCH ?",
                &parameters[2],
            )
        } else if projected == 1 {
            (
                "SELECT highlight(word_chunks,0,char(1),char(1)) FROM word_chunks WHERE rowid=? AND word_chunks MATCH ?",
                &parameters[0],
            )
        } else {
            (
                "SELECT highlight(chunks,0,char(1),char(1)) FROM chunks WHERE rowid=? AND chunks MATCH ?",
                &parameters[1],
            )
        };
        let marked: Option<String> = self
            .connection
            .prepare_cached(sql)
            .and_then(|mut statement| {
                statement.query_row(params![hit.row_id, expression], |row| row.get(0))
            })
            .optional()
            .map_err(|error| self.classify(error))?;
        if let Some(marked) = marked {
            hit.match_spans = solstone_core_indexer_store::word_search::passage_spans(
                &hit.text,
                &marked,
                projected != 0,
                projected == 2,
            );
        }
        Ok(())
    }

    fn hit_at(&mut self, path: &str, idx: i64) -> Result<bool, IndexAccessError> {
        let found: Option<i64> = self
            .connection
            .query_row(
                &format!(
                    "SELECT 1 FROM chunks WHERE {} LIMIT 1",
                    visible_rows("path=?1 AND idx=?2")
                ),
                params![path, idx],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| self.classify(error))?;
        Ok(found.is_some())
    }

    fn aggregate_counts(
        &mut self,
        plan: &SqlPlan,
        relaxed: bool,
    ) -> Result<CountsResponse, IndexAccessError> {
        #[cfg(any(test, feature = "test-hooks"))]
        {
            if self.injected_aggregate_failure {
                self.injected_aggregate_failure = false;
                return Err(IndexAccessError::Unreadable {
                    path: self.path.clone(),
                    detail: "injected aggregate failure".to_string(),
                });
            }
            self.aggregate_calls += 1;
        }
        let sql = format!(
            "SELECT facet, agent, day, stream FROM chunks WHERE {}",
            plan.where_clause
        );
        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|error| self.classify(error))?;
        let rows = statement
            .query_map(params_from_iter(plan.params.iter()), |row| {
                Ok((
                    row.get::<_, Option<String>>(0)?,
                    row.get::<_, Option<String>>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(|error| self.classify(error))?;
        let mut counts = CountsResponse {
            relaxed,
            ..CountsResponse::default()
        };
        // Counts retain only distinct keys, never one owned tuple per match.
        // Large journals otherwise allocate hundreds of MiB just to count rows.
        for row in rows {
            let (facet, agent, day, stream) = row.map_err(|error| self.classify(error))?;
            counts.total += 1;
            increment_nonempty(&mut counts.facets, facet);
            increment_nonempty(&mut counts.agents, agent);
            increment_nonempty(&mut counts.days, day);
            increment_nonempty(&mut counts.streams, stream);
        }
        Ok(counts)
    }

    fn agents(&mut self) -> Result<Vec<String>, IndexAccessError> {
        #[cfg(any(test, feature = "test-hooks"))]
        {
            self.agents_calls += 1;
        }
        let mut statement = self
            .connection
            .prepare(&format!(
                "SELECT DISTINCT agent FROM chunks WHERE {} ORDER BY agent ASC",
                visible_rows("agent IS NOT NULL AND agent != ''")
            ))
            .map_err(|error| self.classify(error))?;
        statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|error| self.classify(error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| self.classify(error))
    }

    fn entity_entries(&self, expression: &str) -> rusqlite::Result<BTreeMap<String, String>> {
        let words = matching::words_available(&self.connection, expression)?;
        let bindings = matching::bindings(expression, words);
        let matched = matching::predicate(expression, words);
        // While the lookup by path is still being filled, the entries say
        // themselves which are an entity's.
        let sql = if solstone_core_indexer_store::chunk_sources::path_lookup_ready(&self.connection)
        {
            format!(
                "SELECT rowid FROM chunk_sources
                 WHERE path >= 'entity_search:' AND path < 'entity_search;'
                 INTERSECT SELECT rowid FROM chunks WHERE {matched}"
            )
        } else {
            format!("SELECT rowid FROM chunks WHERE {matched} AND path GLOB 'entity_search:*'")
        };
        let rowids = self
            .connection
            .prepare(&sql)?
            .query_map(params_from_iter(bindings.iter()), |row| {
                row.get::<_, i64>(0)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut entry = self
            .connection
            .prepare("SELECT path, content FROM chunks WHERE rowid = ?")?;
        let mut entries = BTreeMap::new();
        for rowid in rowids {
            let (path, content) = entry.query_row([rowid], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            if let Some(entity_id) = path.strip_prefix("entity_search:") {
                entries.entry(entity_id.to_owned()).or_insert(content);
            }
        }
        Ok(entries)
    }

    fn indexed_entity_ids(&mut self) -> Result<BTreeSet<String>, IndexAccessError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT DISTINCT path FROM chunks \
                 WHERE agent='entity' AND path LIKE 'entity_search:%' \
                 ORDER BY path ASC",
            )
            .map_err(|error| self.classify(error))?;
        let paths = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|error| self.classify(error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| self.classify(error))?;
        Ok(paths
            .into_iter()
            .filter_map(|path| path.strip_prefix("entity_search:").map(str::to_owned))
            .filter(|entity_id| !entity_id.is_empty())
            .collect())
    }

    fn coverage(&mut self) -> Result<CoverageResponse, IndexAccessError> {
        let (start, end): (Option<String>, Option<String>) = self
            .connection
            .query_row(
                &format!(
                    "SELECT MIN(day), MAX(day) FROM chunks WHERE {}",
                    visible_rows("day != ''")
                ),
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|error| self.classify(error))?;
        if start.is_none() || end.is_none() {
            return Ok(CoverageResponse {
                state: CoverageState::NoDatedChunks,
                start: None,
                end: None,
                degraded: None,
            });
        }
        Ok(CoverageResponse {
            state: CoverageState::Available,
            start,
            end,
            degraded: None,
        })
    }

    fn classify(&self, error: Error) -> IndexAccessError {
        classify_sql_error(self.path.clone(), error)
    }
}

fn increment_nonempty(values: &mut BTreeMap<String, u64>, value: Option<String>) {
    if let Some(value) = value.filter(|value| !value.is_empty()) {
        *values.entry(value).or_default() += 1;
    }
}

fn effective_date_sql_clause(effective_date: &EffectiveDateConstraint) -> (String, Vec<String>) {
    let mut clause = String::new();
    let mut params = Vec::new();
    match effective_date {
        EffectiveDateConstraint::None => {}
        EffectiveDateConstraint::Exact(day) => {
            clause.push_str(" AND day=?");
            params.push(day.clone());
        }
        EffectiveDateConstraint::Range { day_from, day_to } => {
            if let Some(day_from) = day_from {
                clause.push_str(" AND day>=?");
                params.push(day_from.clone());
            }
            if let Some(day_to) = day_to {
                clause.push_str(" AND day<=?");
                params.push(day_to.clone());
            }
        }
    }
    (clause, params)
}

fn bytes_contain(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if let (Ok(h), Ok(n)) = (std::str::from_utf8(haystack), std::str::from_utf8(needle)) {
        return h.contains(n);
    }
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

/// Whether raw JSONL bytes contain a `"source": "body"` property (allowing any
/// JSON whitespace around `:`), without false-matching unrelated `"body"` keys
/// such as `"story":{"body":...}`.
fn raw_has_body_record_source(haystack: &[u8]) -> bool {
    const KEY: &[u8] = b"\"source\"";
    const VAL: &[u8] = b"\"body\"";
    if let Ok(text) = std::str::from_utf8(haystack) {
        let bytes = text.as_bytes();
        let mut offset = 0;
        while let Some(rel) = text[offset..].find("\"source\"") {
            let mut idx = offset + rel + KEY.len();
            while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                idx += 1;
            }
            if idx < bytes.len() && bytes[idx] == b':' {
                idx += 1;
                while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
                    idx += 1;
                }
                if bytes[idx..].starts_with(VAL) {
                    return true;
                }
            }
            offset += rel + KEY.len();
        }
        return false;
    }
    haystack
        .windows(KEY.len())
        .enumerate()
        .any(|(pos, window)| {
            if window != KEY {
                return false;
            }
            let mut idx = pos + KEY.len();
            while idx < haystack.len() && haystack[idx].is_ascii_whitespace() {
                idx += 1;
            }
            if idx >= haystack.len() || haystack[idx] != b':' {
                return false;
            }
            idx += 1;
            while idx < haystack.len() && haystack[idx].is_ascii_whitespace() {
                idx += 1;
            }
            haystack[idx..].starts_with(VAL)
        })
}

fn usize_to_sql(value: usize) -> String {
    i64::try_from(value).unwrap_or(i64::MAX).to_string()
}

fn classify_sql_error(path: PathBuf, error: Error) -> IndexAccessError {
    let detail = error.to_string();
    report_damage_at(&path, &detail);
    if matches!(
        error,
        Error::SqliteFailure(ref sqlite, _)
            if matches!(sqlite.code, ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
    ) {
        IndexAccessError::Locked { path, detail }
    } else {
        IndexAccessError::Unreadable { path, detail }
    }
}

/// Ask for a check when a read fails the way a damaged file does. `path` is the
/// one this crate built from the journal, so the request reaches the right list.
fn report_damage_at(path: &Path, detail: &str) {
    if let Some(journal) = path.parent().and_then(Path::parent) {
        solstone_core_indexer_store::recovery::report_if_damage_text(journal, detail);
    }
}

/// Counters for observable query execution phases in tests.
#[cfg(any(test, feature = "test-hooks"))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct QueryCounters {
    pub aggregate_calls: usize,
    pub fetch_hits_calls: usize,
    pub agents_calls: usize,
}

#[cfg(test)]
pub(crate) fn search_with_connection_for_test(
    connection: Connection,
    path: PathBuf,
    request: &SearchRequest,
    reference_date: Date,
) -> Result<(SearchResponse, QueryCounters), IndexAccessError> {
    let mut connection = QueryConnection::new(connection, path)?;
    let compilation = journal_query(&request.query, reference_date, connection.journal_root());
    let response = search_on_connection(&mut connection, request, reference_date, compilation)?;
    Ok((
        response,
        QueryCounters {
            aggregate_calls: connection.aggregate_calls,
            fetch_hits_calls: connection.fetch_hits_calls,
            agents_calls: connection.agents_calls,
        },
    ))
}

#[cfg(test)]
pub(crate) fn agents_with_connection_for_test(
    connection: Connection,
    path: PathBuf,
) -> Result<(Vec<String>, QueryCounters), IndexAccessError> {
    let mut connection = QueryConnection::new(connection, path)?;
    let agents = connection.agents()?;
    Ok((
        agents,
        QueryCounters {
            aggregate_calls: connection.aggregate_calls,
            fetch_hits_calls: connection.fetch_hits_calls,
            agents_calls: connection.agents_calls,
        },
    ))
}

#[cfg(test)]
#[test]
fn without_a_word_index_a_telugu_search_reads_the_base_index_for_the_typed_word_only() {
    let boundary = ConnectionBoundary::from_category_tokens(
        ["Transcripts"],
        crate::ConnectionScope::WholeJournal,
    )
    .unwrap();
    let compilation = journal_query("నీళ్ళు meet*", jiff::civil::date(2025, 6, 18), None);
    let typed = "(\"నీళ్ళు\") AND \"meet\"*";
    for boundary in [None, Some(&boundary)] {
        for words_available in [false, true] {
            let plan = plan_with_options(
                compilation.outcome.clone(),
                &compilation.temporal,
                &SearchRequest::default(),
                PlanOptions {
                    boundary,
                    words_available,
                    ..PlanOptions::default()
                },
            );
            // With the word index, the first binding is its own expression.
            assert_eq!(plan.params[usize::from(words_available)], typed);
            assert_eq!(
                plan.key.and_then(|key| key.match_expression).as_deref(),
                (boundary.is_some() && !words_available).then_some(typed)
            );
        }
    }
}

#[cfg(test)]
mod first_page_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn sparse_browse_continues_past_the_prefix_unless_keys_are_incomplete() {
        use solstone_core_indexer_store::chunk_sources::{
            CREATE_CHUNK_SOURCE_KEYS, CREATE_CHUNK_SOURCE_READINESS, CREATE_CHUNK_SOURCES,
        };
        let db = Connection::open_in_memory().unwrap();
        for ddl in [
            CREATE_CHUNK_SOURCES,
            CREATE_CHUNK_SOURCE_READINESS,
            CREATE_CHUNK_SOURCE_KEYS,
        ] {
            db.execute_batch(ddl).unwrap();
        }
        db.execute_batch(
            "CREATE VIRTUAL TABLE chunks USING fts5(content, path UNINDEXED, day UNINDEXED,
                 facet UNINDEXED, agent UNINDEXED, stream UNINDEXED, idx UNINDEXED);
             WITH RECURSIVE nums(i) AS (VALUES (1) UNION ALL SELECT i+1 FROM nums WHERE i<8400)
             INSERT INTO chunks(content,path,day,idx) SELECT 'line','20261201/talk/120000_60/talents/audio.md','20261201',i FROM nums;
             INSERT INTO chunks(content,path,day,idx) VALUES ('later','q','20261202',1);
             CREATE TABLE chunk_classification(path TEXT PRIMARY KEY, eligible INTEGER, unclassified INTEGER, category TEXT);
             INSERT INTO chunk_classification SELECT DISTINCT path,1,0,'transcripts' FROM chunks;
             INSERT INTO chunk_sources(rowid,path,day,idx) SELECT rowid,path,day,idx FROM chunks;
             INSERT INTO chunk_source_readiness VALUES(1,1);
             INSERT INTO chunk_source_keys VALUES(1,8401,1);
             CREATE TRIGGER chunk_sources_keys AFTER INSERT ON chunk_sources
               BEGIN SELECT 1; END;",
        )
        .unwrap();
        let mut reader = QueryConnection::new(db, PathBuf::from(":memory:")).unwrap();
        let boundary = ConnectionBoundary::from_category_tokens(
            ["Transcripts"],
            crate::ConnectionScope::WholeJournal,
        )
        .unwrap();
        let mut plan = SqlPlan {
            where_clause: "day=? AND idx%8=0".into(),
            params: vec!["20261201".into()],
            has_live_match_expression: false,
            key: Some(KeyPlan {
                match_expression: None,
                clause: "day=?".into(),
                params: vec!["20261201".into()],
            }),
        };
        let request = ConnectionSearchRequest {
            day: Some("20261201".into()),
            limit: 1001,
            ..Default::default()
        };
        let hits = reader
            .browse_window(&plan, &request, &boundary)
            .unwrap()
            .unwrap();
        assert_eq!(hits.len(), 1001);
        assert_eq!(hits[0].metadata.idx, 8400);
        assert_eq!(hits[1000].metadata.idx, 400);
        plan.where_clause.push_str(" AND idx<50");
        let hits = reader
            .browse_window(&plan, &request, &boundary)
            .unwrap()
            .unwrap();
        let indices = |rows: &[SearchHit]| rows.iter().map(|h| h.metadata.idx).collect::<Vec<_>>();
        let exhaustive = reader
            .fetch_connection_hits(&plan, request.limit, Order::Recency, None, false)
            .unwrap();
        assert_eq!(indices(&hits), indices(&exhaustive));
        assert_eq!(indices(&hits), [48, 40, 32, 24, 16, 8]);
        let open = ConnectionSearchRequest {
            day: None,
            ..request.clone()
        };
        let mut filtered = SqlPlan {
            where_clause: "idx%8=0 AND idx<50".into(),
            params: Vec::new(),
            has_live_match_expression: false,
            key: Some(KeyPlan {
                match_expression: None,
                clause: "1=1".into(),
                params: Vec::new(),
            }),
        };
        append_connection_prefilter(&mut filtered, &boundary, false);
        let unbounded = reader
            .browse_window(&filtered, &open, &boundary)
            .unwrap()
            .unwrap();
        assert_eq!(indices(&unbounded), indices(&hits));
        assert_eq!(
            indices(&unbounded),
            indices(
                &reader
                    .fetch_connection_hits(&filtered, open.limit, Order::Recency, None, false)
                    .unwrap()
            )
        );
        // A legacy conversation can carry the transcripts category. Its
        // path still admits it to Messages, even beyond the sorted prefix.
        reader.connection.execute_batch(
            "INSERT INTO chunks(content,path,day,idx) VALUES
              ('message','20261201/import.claude/120000_60/conversation_transcript.jsonl','20261201',7),
              ('denied','20261201/import.claude/130000_60/conversation_transcript.jsonl','20261201',9);
             INSERT INTO chunk_classification SELECT path,idx=7,0,'transcripts' FROM chunks WHERE rowid>8401;
             INSERT INTO chunk_sources(rowid,path,day,idx) SELECT rowid,path,day,idx FROM chunks WHERE rowid>8401;"
        ).unwrap();
        let messages = ConnectionBoundary::from_category_tokens(
            ["Messages"],
            crate::ConnectionScope::WholeJournal,
        )
        .unwrap()
        .filtered_to(Some(AdmittedCategory::Messages));
        let mut messages_plan = SqlPlan {
            where_clause: "1=1".into(),
            params: Vec::new(),
            has_live_match_expression: false,
            key: Some(KeyPlan {
                match_expression: None,
                clause: "1=1".into(),
                params: Vec::new(),
            }),
        };
        append_connection_prefilter(&mut messages_plan, &messages, true);
        let admitted = reader
            .browse_window(&messages_plan, &open, &messages)
            .unwrap()
            .unwrap();
        let exhaustive = reader
            .fetch_connection_hits(&messages_plan, open.limit, Order::Recency, None, false)
            .unwrap();
        assert_eq!(indices(&admitted), indices(&exhaustive));
        assert_eq!(indices(&admitted), [7]);
        // A stale topic key beyond the prefix must not veto a real message.
        reader.connection.execute_batch(
            "UPDATE chunk_sources SET path='20261101/talk/090000_300/talents/topics.md' WHERE idx=7 AND path LIKE '%conversation_transcript.jsonl';
             INSERT INTO chunk_classification VALUES('20261101/talk/090000_300/talents/topics.md',1,0,'transcripts');"
        ).unwrap();
        let stale = reader
            .browse_window(&messages_plan, &open, &messages)
            .unwrap()
            .unwrap();
        assert_eq!(indices(&stale), indices(&exhaustive));
        reader
            .connection
            .execute(
                "UPDATE chunk_sources SET path='gone.md' WHERE idx=7 AND path LIKE '%topics.md'",
                [],
            )
            .unwrap();
        for bounded in [
            ConnectionSearchRequest {
                day: Some("20261201".into()),
                ..open.clone()
            },
            ConnectionSearchRequest {
                day_from: Some("20261201".into()),
                day_to: Some("20261201".into()),
                ..open.clone()
            },
        ] {
            let actual = reader
                .browse_window(&messages_plan, &bounded, &messages)
                .unwrap()
                .unwrap();
            assert_eq!(indices(&actual), indices(&exhaustive));
        }
        reader
            .connection
            .execute("DELETE FROM chunk_sources WHERE idx=48", [])
            .unwrap();
        assert!(
            reader
                .browse_window(&plan, &request, &boundary)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            indices(
                &reader
                    .fetch_connection_hits(&plan, request.limit, Order::Recency, None, false)
                    .unwrap()
            ),
            indices(&hits)
        );
    }

    #[test]
    fn facet_filter_checks_live_assignments_in_batches_and_refills_the_page() {
        use std::fs;

        let root = crate::test_support::reserve_temp_path("facet-batches");
        let id = "10000000-0000-4000-8000-000000000001";
        let facet = root.join("facets/work");
        fs::create_dir_all(&facet).unwrap();
        fs::write(facet.join("facet.json"), format!(r#"{{"id":"{id}"}}"#)).unwrap();

        // A tie across the first score window forces the keyed relevance path.
        let path = |minute: usize| {
            format!(
                "20250110/talk/{:02}{:02}00_60/talents",
                minute / 60,
                minute % 60
            )
        };
        for minute in 0..300 {
            let dir = root.join("chronicle").join(path(minute));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("audio.md"), "supper at home").unwrap();
            fs::write(dir.join("facets.json"), r#"[{"facet":"work"}]"#).unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(&root, true).unwrap();
        let boundary = ConnectionBoundary::from_category_tokens(
            ["transcripts"],
            ConnectionScope::WholeJournal,
        )
        .unwrap()
        .with_facet_filter(Some(id));
        let mut reader = ConnectionIndexReader::new(&root, boundary, None, None);
        let db = &reader.ensure_open().unwrap().unwrap().connection;
        assert!(solstone_core_indexer_store::chunk_sources::chunk_keys_ready(db));
        let checks = Arc::new(AtomicUsize::new(0));
        let checked = Arc::clone(&checks);
        // The leading indexed match no longer belongs to work.
        let stale = format!("{}/audio.md", path(299));
        db.create_scalar_function(
            "solstone_live_scope",
            2,
            FunctionFlags::SQLITE_UTF8,
            move |ctx| {
                checked.fetch_add(1, Ordering::Relaxed);
                Ok(ctx.get_raw(0).as_str()? != stale)
            },
        )
        .unwrap();

        for order in [Order::Relevance, Order::Recency] {
            checks.store(0, Ordering::Relaxed);
            let request = ConnectionSearchRequest {
                query: "supper".into(),
                limit: 2,
                relax: true,
                order,
                ..Default::default()
            };
            let response = reader
                .search_connection(
                    &request,
                    Date::constant(2025, 1, 10),
                    Arc::new(|_, _, _| false),
                )
                .unwrap();
            assert!(!response.relaxed);
            assert_eq!(response.results.len(), 2);
            for (hit, minute) in response.results.iter().zip([298, 297]) {
                assert_eq!(hit.metadata.path, format!("{}/audio.md", path(minute)));
            }
            let count = checks.load(Ordering::Relaxed);
            assert!((3..=6).contains(&count), "{order:?} checked {count} rows");
        }
        drop(reader);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn relevance_checks_only_decisive_score_groups_and_preserves_a_split_tie() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE VIRTUAL TABLE chunks USING fts5(content, path UNINDEXED, day UNINDEXED,
                 facet UNINDEXED, agent UNINDEXED, stream UNINDEXED, idx UNINDEXED);
             WITH RECURSIVE nums(i) AS (VALUES (1) UNION ALL SELECT i+1 FROM nums WHERE i<300)
             INSERT INTO chunks(content,path,idx) SELECT 'needle and thread','notes/day.md',i FROM nums;
             INSERT INTO chunks(content,path,idx) VALUES
                 ('needle needle needle','hidden',1), ('needle needle','notes/best.md',1);",
        ).unwrap();
        use solstone_core_indexer_store::chunk_sources::{
            CREATE_CHUNK_SOURCE_KEYS, CREATE_CHUNK_SOURCE_READINESS, CREATE_CHUNK_SOURCES,
        };
        for ddl in [
            CREATE_CHUNK_SOURCES,
            CREATE_CHUNK_SOURCE_READINESS,
            CREATE_CHUNK_SOURCE_KEYS,
        ] {
            db.execute_batch(ddl).unwrap();
        }
        db.execute_batch(
            "INSERT INTO chunk_sources(rowid,path,day,idx) SELECT rowid,path,day,idx FROM chunks;
             INSERT INTO chunk_source_readiness VALUES(1,1);
             INSERT INTO chunk_source_keys VALUES(1,302,1);
             CREATE TRIGGER chunk_sources_keys AFTER INSERT ON chunk_sources
               WHEN NEW.day IS NULL AND NEW.idx IS NULL BEGIN
               UPDATE chunk_sources SET (day,idx)=(SELECT day,idx FROM chunks WHERE rowid=NEW.rowid)
               WHERE rowid=NEW.rowid; END;",
        )
        .unwrap();
        assert!(solstone_core_indexer_store::chunk_sources::chunk_keys_ready(&db));
        let checks = Arc::new(AtomicUsize::new(0));
        let checked = Arc::clone(&checks);
        db.create_scalar_function("admit", 1, FunctionFlags::SQLITE_UTF8, move |ctx| {
            checked.fetch_add(1, Ordering::Relaxed);
            Ok(ctx.get_raw(0).as_str()? != "hidden")
        })
        .unwrap();
        let mut reader = QueryConnection::new(db, PathBuf::from(":memory:")).unwrap();
        let plan = SqlPlan {
            where_clause: "chunks MATCH ? AND admit(path)".into(),
            params: vec!["needle".into()],
            has_live_match_expression: true,
            key: Some(KeyPlan {
                match_expression: Some("needle".into()),
                clause: "admit(chunks.path)".into(),
                params: Vec::new(),
            }),
        };
        let top = reader
            .fetch_connection_hits(&plan, 1, Order::Relevance, None, true)
            .unwrap();
        assert_eq!(top[0].metadata.path, "notes/best.md");
        assert!(
            checks.load(Ordering::Relaxed) < 300,
            "a full admission scan for one decisive hit"
        );
        let page = reader
            .fetch_connection_hits(&plan, 3, Order::Relevance, None, true)
            .unwrap();
        assert_eq!(page.len(), 3);
        assert_eq!(page[0].metadata.path, "notes/best.md");
        assert_eq!(page[1].metadata.idx, 300);
        assert_eq!(page[2].metadata.idx, 299);
    }

    #[test]
    fn raw_body_record_source_matcher_ignores_story_body_fields() {
        assert!(raw_has_body_record_source(
            br#"{"id":"1","source":"body","title":"Sleep"}"#
        ));
        assert!(raw_has_body_record_source(
            br#"{"id":"1","source" : "body" , "title":"Run"}"#
        ));
        assert!(!raw_has_body_record_source(
            br#"{"id":"1","source":"observed","story":{"body":"Met about the project"}}"#
        ));
        assert!(!raw_has_body_record_source(
            br#"{"id":"1","source":"body_other"}"#
        ));
    }
}
