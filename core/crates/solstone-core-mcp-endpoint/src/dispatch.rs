// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared, transport-independent execution of authenticated MCP tool calls.

use crate::audit::Reason;
use solstone_core_convey_http::window_catalog::ENGLISH;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use jiff::Timestamp;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::agent_memory::{Coordinate, Origin, SourceKey};
use solstone_core_format::content::topics::{
    TopicDocument, kind_words, segment_path as topic_segment,
};
use solstone_core_indexer_query::{
    AdmittedCategory, ConnectionBoundary, ConnectionIndexReader, ConnectionScope,
    ConnectionSearchRequest, ConnectionStartAfter, EntryLocation, IndexedObservationStats,
    IndexedObservationSummary, OwnMemoryOpenError, QueryBoundary, SpeechLineAdmission,
    indexed_observation_stats_by_path, indexed_observation_summaries_by_path,
    indexed_path_has_later_chunk, locate_indexed_entry, memory_row_matches_original,
    open_own_memory_index, read_indexed_entry, read_indexed_path_entries, read_own_memory_row,
    scan_indexed_observation_entries,
};
use solstone_core_indexer_store::classification::{FacetDeclarationSet, classify_source};
use solstone_core_journal_io::paths::{Segment, day_dirs};
use solstone_core_memory_original::{OriginalRead, read_original};
use solstone_core_possible_names::is_possible_names_path;
use solstone_core_transcripts::segment_clock;

use solstone_core_mcp_audit::{Admission, AuditCoordinates, Outcome, result_shape};

use crate::activity_admit::{
    ActivityAdmit, ActivityCursorProof, activity_cursor_proof_matches, admit_activity,
    admit_activity_with_reader,
};
use crate::audit;
use crate::permissions::{ConnectionReadSnapshot, PermissionDecision, evaluate_connection_read};
use crate::possible_names::ConnectionPossibleNames;
use crate::references::{
    ActivityReference, CursorReference, EntityListCursor, EntityNotesCursor, EntityReference,
    EntryReference, ExperienceReference, FacetListCursor, ReferenceCodec, ReferenceKind,
    ReferenceTarget, SegmentReference, TranscriptListCursor,
};
use crate::registry::{ToolEntry, category_token, find_tool, requirement_refusal};
use crate::segment_links::{
    LinkSubject, LiveTranscriptPages, SegmentLinkContext, issue_segment_links_with_context,
};
use crate::tools::{
    EntityBatchOptions, EntityNotesOrder, SearchDedup, ToolError, TranscriptReferenceRequest,
    ValidatedFetch, ValidatedGetActivitySources, ValidatedGetEntity, ValidatedGetTranscript,
    ValidatedGetWeek, ValidatedListEntities, ValidatedListFacets, ValidatedListTranscripts,
    ValidatedSearch, ValidatedTool, execute_after_audit,
};

/// Upper bound on indexed rows examined to fill one search page after live drops.
pub(crate) const MAX_SEARCH_EXAMINED_ROWS: usize = 1_000;
/// Upper bound on indexed rows examined to aggregate `search(..., summary: true)`.
pub(crate) const MAX_SEARCH_SUMMARY_EXAMINED_ROWS: usize = 10_000;
const SEARCH_SUMMARY_BATCH_SIZE: usize = 2_000;
/// Maximum photos in the top-level compact `get_week` `photos` roster.
pub(crate) const MAX_ROSTER_PHOTOS: usize = 200;
/// Maximum serialized bytes for the top-level compact `get_week` `photos` roster.
pub(crate) const MAX_ROSTER_PHOTOS_BYTES: usize = 88 * 1024;
const MAX_INDEXED_ENTRY_BYTES: u64 = 64 * 1024;
const MAX_SNIPPET_CHARS: usize = 800;
const MAX_IMPORT_PREVIEW_ENTRIES: usize = 8;
/// What `get_entity` returns of an entity's notes per page.
const MAX_ENTITY_NOTES: usize = 100;
const MAX_ENTITY_NOTE_BYTES: u64 = 4 * 1024;
const MAX_ENTITY_DESCRIPTION_CHARS: usize = 2_000;
const MAX_ENTITY_SUMMARY_DESCRIPTION_CHARS: usize = 400;
const MAX_CARD_DESCRIPTION_CHARS: usize = 400;
const MAX_CARD_OBSERVATIONS_CHARS: usize = 400;
const MAX_CARD_NOTES: usize = 8;
const MAX_CARD_NOTE_BYTES: u64 = 2048;

static REFERENCES: OnceLock<ReferenceCodec> = OnceLock::new();

// The plain-words reading of each empty result. An empty search never proves
// something never happened: an unrecorded moment, a different word, or a
// permission boundary can still leave a query empty.
const SEARCH_EMPTY: &str = "no results. nothing this connection can search in the journal \
matches this. this is a complete answer, not an error, though it does not show that something \
never happened. if the owner named a day and transcripts are allowed, call list_transcripts for \
that day, narrowed to any time they mention, then get_transcript. otherwise tell the owner a \
search of the journal found nothing on this, rather than reading transcripts one by one.";
const SEARCH_EMPTY_UNINDEXED_SPEECH: &str = "no results. nothing this connection can search in \
the journal matches this. this is a complete answer, not an error, and spoken transcripts aren't \
indexed yet. if the owner named a day and transcripts are allowed, call list_transcripts for \
that day, narrowed to any time they mention, then get_transcript. otherwise tell the owner a \
search of the journal found nothing on this, rather than reading transcripts one by one.";
pub(crate) const SEARCH_EMPTY_INCOMPLETE: &str = "No results, but this search did not check the whole \
index, so it does not show the journal has nothing on this. Tell the owner the search came back \
empty and may be incomplete.";
// An empty page that carries a cursor is a stopping point, not an answer.
pub(crate) const SEARCH_EMPTY_PAGE: &str = "No results on this page, but the search stopped before \
reaching the end of what could match. Call search again with next_cursor as cursor to keep \
looking. Don't tell the owner it found nothing yet.";
const SEARCH_OUTSIDE_FACETS: &str = "This connection sees only some facets. Calendar events \
and the rest of the journal that belongs to no facet are not in these results.";
const LIST_FACETS_EMPTY: &str = "No facets. This connection can see none.";
const LIST_ENTITIES_EMPTY: &str = "No entities. This connection can see none that match. This is a complete answer, not an error.";
pub(crate) const LIST_TRANSCRIPTS_EMPTY: &str = "No transcript segments. This connection can see none that \
match. This is a complete answer, not an error.";
/// An empty answer that couldn't open some of what it covers, in place of any
/// note that would call it complete.
pub(crate) const EMPTY_BUT_UNREADABLE: &str = "Nothing could be read, and some of what this covers \
couldn't be opened, so this is not a complete answer. Try again later.";
// A list that left out a kind says so, so an empty one is never taken for an empty day.
pub(crate) const LIST_TRANSCRIPTS_KINDS_WITHHELD: &str = "this connection doesn't have the permission for \
each kind in withheld_kinds, so what this list covers of those kinds isn't shown. the owner can \
grant them in the journal's agents view.";
pub(crate) const LIST_TRANSCRIPTS_EMPTY_KINDS_WITHHELD: &str = "No transcript segments this connection may \
read. This list covers entries of the kinds in withheld_kinds, which this connection doesn't have \
the permission for. The owner can grant them in the journal's agents view.";
const LIST_TRANSCRIPTS_BODY_ELSEWHERE: &str = "No transcript segments, but this journal holds body data. List a day to see which body sources it holds in other_sources.";
const LIST_TRANSCRIPTS_OTHER_SOURCES: &str = "No transcript segments, but this day holds body data. Pass a label from other_sources as source to list it.";
const LIST_TRANSCRIPTS_WORKOUTS: &str = "This list leaves out Strava workouts, counted in omitted_workouts. No source label lists them: search finds a workout by its words, and list_activities lists the activity recorded for it, when it has one.";
// Screen and terminal text is never transcript, so an empty read says where it is.
const GET_TRANSCRIPT_EMPTY: &str = "This segment has no transcript text. Text shown on a \
screen or in a terminal is not transcript: search with category screen_text finds it, when \
this connection may read screen text.";
pub(crate) const ACTIVITY_SOURCES_EMPTY: &str = "this activity has no source passages this \
connection can read. this is a complete answer, not an error.";
// Out of this connection's reach is permanent, so it never reads as a retry.
pub(crate) const ACTIVITY_SOURCES_OUT_OF_REACH: &str = "This connection may not read this \
activity's sources. This is a complete answer, not an error: asking again returns the same.";

/// A prepared response together with the owner coordinates it was built from.
///
/// ⚠ Those coordinates are deliberately absent from `value`: an agent-visible
/// response carries no path, chunk index, row id or stream (increment B), while
/// the owner's log carries exactly those. One prepared value, two audiences.
pub(crate) struct Prepared {
    value: Value,
    images: Vec<Vec<u8>>,
    audio: Vec<Vec<u8>>,
    resource_links: Vec<crate::jsonrpc::ResourceLink>,
    count: usize,
    targets: Vec<String>,
    empty_note: Option<String>,
    served_as_is: &'static [&'static str],
}

impl Prepared {
    pub(crate) fn new(value: Value, count: usize, targets: Vec<String>) -> Self {
        Self {
            value,
            images: Vec::new(),
            audio: Vec::new(),
            resource_links: Vec::new(),
            count,
            targets,
            empty_note: None,
            served_as_is: &[],
        }
    }

    /// Name the fields release must not escape: text the tool already made
    /// literal itself, or a reference the agent passes back unchanged.
    pub(crate) fn served_as_is(mut self, keys: &'static [&'static str]) -> Self {
        self.served_as_is = keys;
        self
    }

    /// Attach the plain-words reading of an empty result. Ignored when the
    /// result is not empty, so a caller cannot tell an agent "nothing" about
    /// a response that carries something.
    pub(crate) fn when_empty(mut self, note: impl Into<String>) -> Self {
        if self.count == 0 {
            self.empty_note = Some(note.into());
        }
        self
    }
}

/// A released tool response: the typed value, and for an empty result a plain
/// sentence telling the agent what the zero means.
///
/// 🔑 Small local models keep digging after an empty result (measured: a 12B
/// model made five or six calls on a question the journal had nothing on, and
/// a skill-file rule did not stop it). The response itself is the lever, so a
/// valid zero says so in words beside the typed empty array.
pub(crate) struct ToolOutput {
    pub(crate) images: Vec<Vec<u8>>,
    pub(crate) audio: Vec<Vec<u8>>,
    pub(crate) resource_links: Vec<crate::jsonrpc::ResourceLink>,
    pub(crate) value: Value,
    pub(crate) empty_note: Option<String>,
}

/// The authenticated connection identity supplied by either wire or probe.
#[derive(Clone, Copy)]
pub(crate) struct DispatchPrincipal<'a> {
    pub(crate) connection: &'a str,
    pub(crate) agent_identity: &'a str,
}

/// Transport-neutral result classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DispatchError {
    InvalidInput,
    PermissionDenied(&'static str),
    KindDenied(AdmittedCategory),
    Tool(ToolError),
}

/// Public probe failure shape. It never contains journal coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpProbeError {
    InvalidTool,
    InvalidInput,
    PermissionDenied,
    Unavailable,
}

/// Invoke the exact wire dispatch sequence without creating a listener or socket.
pub fn run_mcp_probe(
    journal_root: &Path,
    connection: &str,
    tool: &str,
    arguments: &Value,
) -> Result<Value, McpProbeError> {
    let entry = crate::registry::tool_by_wire_name(tool).ok_or(McpProbeError::InvalidTool)?;
    if entry.tool_name.is_memory() || entry.tool_name.is_tile() {
        return Err(McpProbeError::InvalidTool);
    }
    dispatch_authenticated_tool_call(
        journal_root,
        DispatchPrincipal {
            connection,
            agent_identity: connection,
        },
        entry.tool_name,
        Some(arguments),
        Timestamp::now(),
    )
    .map(|output| crate::jsonrpc::with_note(output.value, output.empty_note.as_deref()))
    .map_err(|error| match error {
        DispatchError::InvalidInput
        | DispatchError::Tool(
            ToolError::UseGetTranscript
            | ToolError::UseFetch
            | ToolError::ActivityDayArguments
            | ToolError::ActivityProjectionTooLarge
            | ToolError::TranscriptTimeArguments
            | ToolError::WeekRangeArguments,
        ) => McpProbeError::InvalidInput,
        DispatchError::PermissionDenied(_) | DispatchError::KindDenied(_) => {
            McpProbeError::PermissionDenied
        }
        DispatchError::Tool(_) => McpProbeError::Unavailable,
    })
}

/// Run the only authenticated known-tool sequence. Wire and CLI probe call this
/// function; no caller may read before it has admitted the current snapshot.
pub(crate) fn dispatch_authenticated_tool_call(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    tool_name: crate::jsonrpc::ToolName,
    arguments: Option<&Value>,
    now: Timestamp,
) -> Result<ToolOutput, DispatchError> {
    if tool_name == crate::jsonrpc::ToolName::SuggestCorrection
        && !crate::suggestions::suggestions_ready()
    {
        return Err(DispatchError::InvalidInput);
    }
    let entry = find_tool(tool_name);
    // ⚠ Validation precedes admission, unchanged: malformed protocol traffic
    // stays outside the per-agent tool trail, and only a syntactically valid
    // known tool call earns a record.
    let validated = validate(journal_root, entry, arguments)?;
    let recorded = recorded_arguments(&validated);

    let snapshot = match evaluate_connection_read(journal_root, principal.connection) {
        PermissionDecision::Snapshot(snapshot) => snapshot,
        PermissionDecision::Denied { reason } => {
            let coordinates = audit_call(journal_root, now, principal, entry, recorded, None)?;
            record_outcome(
                journal_root,
                &coordinates,
                now,
                Outcome::Refused,
                owner_denial_reason(reason),
            );
            return Err(DispatchError::PermissionDenied(reason));
        }
    };

    if let Some((refusal, missing_kind)) =
        scope_refusal(journal_root, principal, &snapshot, entry, &validated)
    {
        // Missing categories are permission denials and are still durable audit
        // events — now ones an owner can tell apart from a served call.
        let coordinates = audit_call(
            journal_root,
            now,
            principal,
            entry,
            recorded,
            Some(&snapshot),
        )?;
        record_outcome(journal_root, &coordinates, now, Outcome::Refused, refusal);
        return Err(missing_kind.map_or(
            DispatchError::PermissionDenied("no_permission"),
            DispatchError::KindDenied,
        ));
    }

    let (coordinates, executed) = execute_after_audit(
        || {
            audit_call(
                journal_root,
                now,
                principal,
                entry,
                recorded,
                Some(&snapshot),
            )
        },
        || execute_validated(journal_root, principal, &snapshot, validated),
    )?;

    let mut prepared = match executed {
        Ok(prepared) => prepared,
        Err(error) => {
            record_outcome(
                journal_root,
                &coordinates,
                now,
                Outcome::Error,
                owner_error_reason(error),
            );
            return Err(error);
        }
    };

    // A grant can be narrowed while a bounded read is in flight. Do not release
    // any prepared bytes after that change.
    if !permission_generation_is_current(journal_root, principal.connection, &snapshot) {
        record_outcome(
            journal_root,
            &coordinates,
            now,
            Outcome::Refused,
            Reason::PermissionChanged,
        );
        return Err(DispatchError::PermissionDenied("no_permission"));
    }

    literal_journal_values(&mut prepared.value, prepared.served_as_is);

    // 🔑 The digest is what makes replay a checkable claim rather than an
    // assumed one: re-fetch the named targets, compare, and a difference means
    // the journal actually moved. See `content_digest` for why it cannot be
    // taken over the released bytes.
    let shape = result_shape(
        prepared.count,
        prepared.targets,
        if !prepared.audio.is_empty() {
            if prepared.audio.len() == 1 && prepared.value.get("items").is_none() {
                let clip = &prepared.audio[0];
                content_digest(
                    &json!({"value": prepared.value, "audio_sha256": format!("{:x}", Sha256::digest(clip))}),
                )
            } else {
                let digests: Vec<_> = prepared
                    .audio
                    .iter()
                    .map(|clip| format!("{:x}", Sha256::digest(clip)))
                    .collect();
                content_digest(&json!({"value": prepared.value, "audio_sha256": digests}))
            }
        } else if prepared.images.len() == 1 && prepared.value.get("items").is_none() {
            let image = &prepared.images[0];
            content_digest(
                &json!({"value": prepared.value, "image_sha256": format!("{:x}", Sha256::digest(image))}),
            )
        } else if !prepared.images.is_empty() {
            let digests: Vec<_> = prepared
                .images
                .iter()
                .map(|image| format!("{:x}", Sha256::digest(image)))
                .collect();
            content_digest(&json!({"value": prepared.value, "image_sha256": digests}))
        } else {
            content_digest(&prepared.value)
        },
    );
    let outcome = if prepared.count == 0 {
        Outcome::Empty
    } else {
        Outcome::Served
    };
    // ⚠ The outcome record gates release. A prepared response whose outcome
    // cannot be recorded is refused rather than served: that widens fail-closed,
    // ⛔ it does not relax it. The admission stays, so the call reads uncertain.
    audit::write_outcome(journal_root, &coordinates, now, outcome, None, Some(shape))
        .map_err(|_| DispatchError::Tool(ToolError::AuditUnavailable))?;

    Ok(ToolOutput {
        images: prepared.images,
        audio: prepared.audio,
        resource_links: prepared.resource_links,
        value: prepared.value,
        empty_note: prepared.empty_note,
    })
}

/// Serve journal text literally, so markup in it cannot become a live link,
/// image or HTML when an agent's reply is displayed.
///
/// 🔑 Every read tool's response passes through here, so a field a tool adds
/// later is covered without the tool remembering to escape it. A value that
/// cannot carry markup keeps its bytes, which leaves references, ids, days and
/// counts as they were. Object keys are escaped too, because some responses
/// key a map by a journal name.
pub(crate) fn literal_journal_values(value: &mut Value, served_as_is: &[&str]) {
    match value {
        Value::String(text) => *text = solstone_core_format::markdown::literal_markup(text),
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| literal_journal_values(item, served_as_is)),
        Value::Object(object) => {
            *object = std::mem::take(object)
                .into_iter()
                .map(|(key, mut value)| {
                    if served_as_is.contains(&key.as_str()) {
                        return (key, value);
                    }
                    literal_journal_values(&mut value, served_as_is);
                    (solstone_core_format::markdown::literal_markup(&key), value)
                })
                .collect();
        }
        _ => {}
    }
}

/// An activity record served as JSON text: each value literal, and the JSON
/// itself inert if the text is displayed whole.
fn literal_record_text(record: Map<String, Value>) -> Result<String, DispatchError> {
    let mut record = Value::Object(record);
    literal_journal_values(&mut record, &[]);
    serde_json::to_string(&record)
        .map(|json| solstone_core_format::markdown::literal_json_syntax(&json))
        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))
}

/// Record a terminal outcome for a call that is already failing.
///
/// ⚠ Best effort, deliberately: the call's result is decided, and a second
/// failure here can only degrade the owner's reading from `refused` or `error`
/// to `uncertain`. ⛔ It can never turn a refusal into a release — that
/// direction is the one guarded by `?` at the serving gate.
pub(crate) fn record_outcome(
    journal_root: &Path,
    coordinates: &AuditCoordinates,
    now: Timestamp,
    outcome: Outcome,
    reason: Reason,
) {
    let _ = audit::write_described_outcome(journal_root, coordinates, now, outcome, reason, false);
}

/// A named kind can be refused in words without revealing what the journal
/// holds. Other scope details are visible only in the owner's log.
fn scope_refusal(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    entry: &ToolEntry,
    request: &ValidatedTool,
) -> Option<(Reason, Option<AdmittedCategory>)> {
    let named = match request {
        ValidatedTool::GetTranscript(ValidatedGetTranscript::Reference(request))
            if request.offset_ms.is_some()
                && !snapshot.categories.contains(&AdmittedCategory::Screenshots) =>
        {
            Some(AdmittedCategory::Screenshots)
        }
        ValidatedTool::GetTranscript(ValidatedGetTranscript::Reference(request))
            if request.audio.is_some()
                && !snapshot.categories.contains(&AdmittedCategory::AudioMedia) =>
        {
            Some(AdmittedCategory::AudioMedia)
        }
        ValidatedTool::GetTranscript(ValidatedGetTranscript::Reference(request))
            if request.speaker.is_some()
                && !snapshot.categories.contains(&AdmittedCategory::Transcripts) =>
        {
            Some(AdmittedCategory::Transcripts)
        }
        ValidatedTool::GetTranscript(ValidatedGetTranscript::Range(_))
            if !snapshot.categories.contains(&AdmittedCategory::Transcripts) =>
        {
            Some(AdmittedCategory::Transcripts)
        }
        ValidatedTool::ListTranscripts(request)
            if (request.group_by_speaker || request.speaker.is_some())
                && !snapshot.categories.contains(&AdmittedCategory::Transcripts) =>
        {
            Some(AdmittedCategory::Transcripts)
        }
        ValidatedTool::Search(request) | ValidatedTool::Find(_, request) => request
            .category
            .into_iter()
            .chain(request.content_kinds.iter().flatten().copied())
            .chain(
                request
                    .speaker
                    .as_ref()
                    .map(|_| AdmittedCategory::Transcripts),
            )
            .chain(
                (request.calendar_version.is_some() || request.calendar_changed_to.is_some())
                    .then_some(AdmittedCategory::Calendar),
            )
            .find(|category| !snapshot.categories.contains(category)),
        _ => fetch_target_missing_kind(journal_root, principal, snapshot, request),
    };
    let named = named.or_else(|| match request {
        ValidatedTool::Search(request) | ValidatedTool::Find(_, request)
            if request.place.is_some()
                && !snapshot.categories.contains(&AdmittedCategory::Places) =>
        {
            Some(AdmittedCategory::Places)
        }
        _ => None,
    });
    if let Some(kind) = named {
        return Some((kind_reason(kind), Some(kind)));
    }
    if let Some(reason) = requirement_refusal(snapshot, entry) {
        return Some((reason, None));
    }
    if let ValidatedTool::Search(request) | ValidatedTool::Find(_, request) = request {
        if request.place.is_some() && !matches!(snapshot.scope, ConnectionScope::WholeJournal) {
            return Some((Reason::WholePlace, None));
        }
        if (request.person.is_some() || request.activity.is_some())
            && !snapshot.categories.contains(&AdmittedCategory::Facets)
        {
            return Some((Reason::PersonOrActivity, Some(AdmittedCategory::Facets)));
        }
    }
    if !arguments_within_scope(snapshot, request) {
        return Some((Reason::OutsideScope, None));
    }
    None
}

pub(crate) fn kind_refusal(kind: AdmittedCategory) -> String {
    kind_reason(kind).render(ENGLISH)
}

pub(crate) fn kind_reason(kind: AdmittedCategory) -> Reason {
    match kind {
        AdmittedCategory::Transcripts => Reason::ReadTranscripts,
        AdmittedCategory::AudioMedia => Reason::ReadAudioMedia,
        AdmittedCategory::Messages => Reason::ReadMessages,
        AdmittedCategory::Glows => Reason::OutsidePermission,
        AdmittedCategory::Social => Reason::ReadSocial,
        AdmittedCategory::Transactions | AdmittedCategory::TransactionRows => {
            Reason::ReadTransactions
        }
        AdmittedCategory::Home => Reason::ReadHome,
        AdmittedCategory::Entities => Reason::ReadEntities,
        AdmittedCategory::ProfilePics => Reason::ReadProfilePics,
        AdmittedCategory::Facets => Reason::ReadFacets,
        AdmittedCategory::ScreenText => Reason::ReadScreenText,
        AdmittedCategory::Screenshots => Reason::ReadScreenshots,
        AdmittedCategory::Body => Reason::ReadBody,
        AdmittedCategory::WomensHealth => Reason::ReadWomensHealth,
        AdmittedCategory::Notes => Reason::ReadNotes,
        AdmittedCategory::Documents => Reason::ReadDocuments,
        AdmittedCategory::Calendar => Reason::ReadCalendar,
        AdmittedCategory::Places => Reason::ReadPlaces,
        AdmittedCategory::Photos => Reason::ReadPhotos,
        AdmittedCategory::Shared => Reason::ReadShared,
    }
}

/// A reference follows its target's registered material category. An unresolved
/// token is left for the tool to report as a missing reference.
fn fetch_target_missing_kind(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: &ValidatedTool,
) -> Option<AdmittedCategory> {
    let ValidatedTool::Fetch(fetch) = request else {
        return None;
    };
    // An activity's name follows the facets category whatever it names, so
    // the refusal says nothing of whether the activity is there. A segment
    // name has the same three-part slash syntax; leave it for `fetch` to
    // direct to `get_transcript` instead of reporting a missing facets grant.
    if crate::names::parse_activity(&fetch.reference).is_some()
        && !crate::names::is_segment_name_shape(&fetch.reference)
    {
        return (!snapshot.categories.contains(&AdmittedCategory::Facets))
            .then_some(AdmittedCategory::Facets);
    }
    let Ok(target) = codec().resolve_entry_or_activity(
        &fetch.reference,
        principal.connection,
        snapshot.generation,
    ) else {
        return None;
    };
    let missing = match target {
        ReferenceTarget::Entry(entry) => {
            let path = entry.path.strip_prefix("chronicle/").unwrap_or(&entry.path);
            let spec = solstone_core_format::content::resolve_spec(path)?;
            let solstone_core_format::content::IndexDisposition::Admitted { .. } = spec.disposition
            else {
                return None;
            };
            use solstone_core_format::content::kinds::{
                additional_indexed_permission, agent_indexed_permission,
            };
            // The topic boundary does not disclose which inputs a saved reference may contain.
            let category = agent_indexed_permission(Some(journal_root), path)?;
            [
                Some(category),
                additional_indexed_permission(path),
                solstone_core_format::content::transactions::requires_rows(path, category)
                    .then_some(AdmittedCategory::TransactionRows),
            ]
            .into_iter()
            .flatten()
            .find(|kind| !snapshot.categories.contains(kind))?
        }
        #[cfg(feature = "social-memory-dev")]
        ReferenceTarget::SharedExperience { .. }
            if !snapshot.categories.contains(&AdmittedCategory::Shared) =>
        {
            AdmittedCategory::Shared
        }
        ReferenceTarget::Activity(_) | ReferenceTarget::Experience(_)
            if !snapshot.categories.contains(&AdmittedCategory::Facets) =>
        {
            AdmittedCategory::Facets
        }
        ReferenceTarget::LocationDay(_)
            if !snapshot.categories.contains(&AdmittedCategory::Places) =>
        {
            AdmittedCategory::Places
        }
        _ => return None,
    };
    Some(missing)
}

pub(crate) fn owner_denial_reason(reason: &'static str) -> Reason {
    match reason {
        "unenforceable" => Reason::Unenforceable,
        _ => Reason::NoRead,
    }
}

/// ⛔ **No failure reason may contain an outcome word.** `served`, `empty`,
/// `refused`, `error` and `uncertain` are the five values an owner filters on,
/// so a reason reading *"the connection's permission refused the request"* on
/// the `error` path means `--outcome refused` does not return the row whose own
/// text says refused: the surface that exists to say how a request ended
/// disagrees with itself about the ending.
///
/// ⚠ The two non-tool arms are unreachable from the one call site: an executor
/// returns only [`ToolError`], because invalid input is rejected before
/// admission and permission is decided above. They are kept exhaustive and
/// worded accurately rather than left to imply a path that does not exist.
///
/// The title an agent shows for an indexed entry: the day when there is one.
fn entry_title(day: &str) -> String {
    if day.is_empty() {
        "journal entry".to_owned()
    } else {
        format!("journal entry from {day}")
    }
}

/// ⛔ **Never name the journal's derived index as "the journal index".**
/// Owner-facing copy reserves "the journal" for the owner's files. An owner
/// reading *"the journal index is empty"* can read it as **their journal** being
/// empty, when a full journal with an unbuilt search index reports exactly
/// that. ✅ Name the mechanism — the search index — and leave the journal out
/// of the compound.
fn owner_error_reason(error: DispatchError) -> Reason {
    match error {
        DispatchError::Tool(ToolError::IndexAbsent) => Reason::IndexAbsent,
        DispatchError::Tool(ToolError::IndexUnreadable) => Reason::IndexUnreadable,
        DispatchError::Tool(ToolError::IndexLocked) => Reason::IndexLocked,
        DispatchError::Tool(ToolError::EmptyIndex) => Reason::EmptyIndex,
        DispatchError::Tool(ToolError::NotIndexed) => Reason::NotIndexed,
        DispatchError::Tool(ToolError::FileUnreadable) => Reason::FileUnreadable,
        DispatchError::Tool(ToolError::ReferenceNotFound) => Reason::ReferenceMissing,
        DispatchError::Tool(ToolError::AuditUnavailable) => Reason::AuditUnavailable,
        DispatchError::Tool(
            ToolError::InvalidInput
            | ToolError::UseGetTranscript
            | ToolError::UseFetch
            | ToolError::SourceArguments
            | ToolError::ActivityDayArguments
            | ToolError::ActivityProjectionTooLarge
            | ToolError::TranscriptTimeArguments
            | ToolError::WeekRangeArguments,
        )
        | DispatchError::InvalidInput => Reason::InvalidArguments,
        DispatchError::Tool(ToolError::SuggestionOperationConflict) => Reason::OperationConflict,
        DispatchError::PermissionDenied(_) | DispatchError::KindDenied(_) => {
            Reason::OutsidePermission
        }
    }
}

/// What the owner's log records about the request itself.
///
/// 🔒 Directive 1: the query and arguments are recorded. What was asked of an
/// owner's memory is the owner's right to know, not a privacy trade-off.
fn recorded_arguments(validated: &ValidatedTool) -> Map<String, Value> {
    let mut arguments = Map::new();
    match validated {
        ValidatedTool::ListFacets(request) => {
            arguments.insert("limit".to_owned(), request.limit.into());
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::Search(request) | ValidatedTool::Find(_, request) => {
            arguments.insert("query".to_owned(), request.query.clone().into());
            if request.summary {
                arguments.insert("summary".to_owned(), Value::Bool(true));
            } else {
                arguments.insert("limit".to_owned(), request.limit.into());
                if request.compact {
                    arguments.insert("compact".to_owned(), Value::Bool(true));
                }
            }
            insert_present(&mut arguments, "day", request.day.as_deref());
            insert_present(&mut arguments, "day_from", request.day_from.as_deref());
            insert_present(&mut arguments, "day_to", request.day_to.as_deref());
            insert_present(&mut arguments, "facet", request.facet_id.as_deref());
            insert_present(&mut arguments, "person", request.person.as_deref());
            insert_present(&mut arguments, "place", request.place.as_deref());
            insert_present(&mut arguments, "activity", request.activity.as_deref());
            if let Some(speaker) = request.speaker.as_deref() {
                if crate::references::is_framed_entity_token(speaker) {
                    arguments.insert("speaker".to_owned(), reference_fingerprint(speaker).into());
                } else {
                    arguments.insert("speaker".to_owned(), speaker.into());
                }
            }
            if let Some(version) = request.calendar_version {
                arguments.insert("calendar_version".to_owned(), version.as_str().into());
            }
            insert_present(
                &mut arguments,
                "calendar_changed_to",
                request.calendar_changed_to.as_deref(),
            );
            if request.dedup != SearchDedup::Segment {
                arguments.insert("dedup".to_owned(), request.dedup.as_str().into());
            }
            if let Some(kinds) = &request.content_kinds {
                arguments.insert(
                    "kind".into(),
                    json!(kinds.iter().map(category_token).collect::<Vec<_>>()),
                );
            }
            if let Some(category) = request.category {
                arguments.insert("category".to_owned(), category_token(&category).into());
            }
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::ReadBatch {
            tool,
            references,
            size,
            day_to,
            entity_options,
        } => {
            arguments.insert(
                "references".to_owned(),
                json!(
                    references
                        .iter()
                        .map(|reference| reference_fingerprint(reference))
                        .collect::<Vec<_>>()
                ),
            );
            if let Some(size) = size {
                arguments.insert("size".to_owned(), size.as_str().into());
            }
            insert_present(&mut arguments, "day_to", day_to.as_deref());
            if *tool == crate::jsonrpc::ToolName::GetEntity {
                if !entity_options.include_photo {
                    arguments.insert("include_photo".to_owned(), Value::Bool(false));
                }
                if entity_options.all_facets {
                    arguments.insert("all_facets".to_owned(), Value::Bool(true));
                }
                if entity_options.notes_order != EntityNotesOrder::default() {
                    arguments.insert(
                        "notes_order".to_owned(),
                        entity_options.notes_order.as_str().into(),
                    );
                }
            }
        }
        ValidatedTool::Fetch(request) => {
            arguments.insert(
                "reference".to_owned(),
                reference_fingerprint(&request.reference).into(),
            );
            if let Some(size) = request.size {
                arguments.insert("size".to_owned(), size.as_str().into());
            }
        }
        ValidatedTool::ListTranscripts(request) => {
            if request.group_by_speaker {
                arguments.insert("group_by".into(), "speaker".into());
            } else if request.summary {
                arguments.insert("summary".to_owned(), Value::Bool(true));
            } else {
                arguments.insert("limit".to_owned(), request.limit.into());
            }
            insert_present(&mut arguments, "day", request.day.as_deref());
            insert_present(&mut arguments, "day_from", request.day_from.as_deref());
            insert_present(&mut arguments, "day_to", request.day_to.as_deref());
            insert_present(&mut arguments, "facet", request.facet_id.as_deref());
            insert_present(&mut arguments, "time_from", request.time_from.as_deref());
            insert_present(&mut arguments, "time_to", request.time_to.as_deref());
            insert_present(&mut arguments, "source", request.source.as_deref());
            insert_present(&mut arguments, "entry_kind", request.kind.as_deref());
            if let Some(speaker) = request.speaker.as_deref() {
                if crate::references::is_framed_entity_token(speaker) {
                    arguments.insert("speaker".to_owned(), reference_fingerprint(speaker).into());
                } else {
                    arguments.insert("speaker".to_owned(), speaker.into());
                }
            }
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::GetTranscript(ValidatedGetTranscript::Reference(request)) => {
            if let Some(offset) = request.offset_ms {
                arguments.insert("offset_ms".into(), offset.into());
            }
            insert_present(&mut arguments, "display", request.display.as_deref());
            if let Some(audio) = &request.audio {
                arguments.insert("audio".into(), Value::Bool(true));
                if audio.start_ms > 0 {
                    arguments.insert("audio_start_ms".into(), audio.start_ms.into());
                }
                arguments.insert("audio_duration_ms".into(), audio.duration_ms.into());
                insert_present(&mut arguments, "audio_track", audio.track.as_deref());
                if audio.encoding != crate::tools::transcripts::AudioEncoding::Content {
                    arguments.insert("audio_encoding".into(), audio.encoding.as_str().into());
                }
            }
            arguments.insert(
                "reference".to_owned(),
                reference_fingerprint(&request.reference).into(),
            );
            if let Some(speaker) = request.speaker.as_deref() {
                if crate::references::is_framed_entity_token(speaker) {
                    arguments.insert("speaker".to_owned(), reference_fingerprint(speaker).into());
                } else {
                    arguments.insert("speaker".to_owned(), speaker.into());
                }
            }
            if request.context_lines > 0 {
                arguments.insert("context_lines".into(), request.context_lines.into());
            }
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::GetTranscript(ValidatedGetTranscript::Range(request)) => {
            insert_present(&mut arguments, "day", request.day.as_deref());
            insert_present(&mut arguments, "day_from", request.day_from.as_deref());
            insert_present(&mut arguments, "day_to", request.day_to.as_deref());
            insert_present(&mut arguments, "facet", request.facet_id.as_deref());
            insert_present(&mut arguments, "source", request.source.as_deref());
            if let Some(speaker) = request.speaker.as_deref() {
                if crate::references::is_framed_entity_token(speaker) {
                    arguments.insert("speaker".to_owned(), reference_fingerprint(speaker).into());
                } else {
                    arguments.insert("speaker".to_owned(), speaker.into());
                }
            }
            if request.context_lines > 0 {
                arguments.insert("context_lines".into(), request.context_lines.into());
            }
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::ListEntities(request) => {
            insert_present(&mut arguments, "query", request.query.as_deref());
            arguments.insert("limit".to_owned(), request.limit.into());
            insert_present(&mut arguments, "facet", request.facet_id.as_deref());
            insert_present(&mut arguments, "day_to", request.day_to.as_deref());
            if request.include_summary {
                arguments.insert("include_summary".to_owned(), Value::Bool(true));
            }
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::GetEntity(request) => {
            arguments.insert(
                "reference".to_owned(),
                reference_fingerprint(&request.reference).into(),
            );
            insert_present(&mut arguments, "day_to", request.day_to.as_deref());
            if !request.include_photo {
                arguments.insert("include_photo".to_owned(), Value::Bool(false));
            }
            if request.all_facets {
                arguments.insert("all_facets".to_owned(), Value::Bool(true));
            }
            if request.notes_order != EntityNotesOrder::default() {
                arguments.insert(
                    "notes_order".to_owned(),
                    request.notes_order.as_str().into(),
                );
            }
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::GetWeek(request) => {
            match &request.query {
                crate::tools::week::WeekQuery::Single(week) => {
                    insert_present(&mut arguments, "week", week.as_deref());
                }
                crate::tools::week::WeekQuery::Range {
                    day_from,
                    day_to,
                    cursor,
                } => {
                    arguments.insert("day_from".to_owned(), day_from.clone().into());
                    arguments.insert("day_to".to_owned(), day_to.clone().into());
                    if let Some(cursor) = cursor.as_deref() {
                        arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
                    }
                }
            }
            if !request.include.is_empty() {
                arguments.insert(
                    "include".into(),
                    json!(
                        request
                            .include
                            .iter()
                            .map(category_token)
                            .collect::<Vec<_>>()
                    ),
                );
            }
            if request.compact {
                arguments.insert("compact".to_owned(), Value::Bool(true));
            }
        }
        ValidatedTool::ListActivities(request) => {
            if request.group_by.is_none() {
                arguments.insert("limit".to_owned(), request.limit.into());
            }
            insert_present(&mut arguments, "day", request.day.as_deref());
            arguments.insert("from".to_owned(), request.from.clone().into());
            arguments.insert("to".to_owned(), request.to.clone().into());
            insert_present(&mut arguments, "facet", request.facet.as_deref());
            if let Some(entity) = request.entity.as_deref() {
                if crate::references::is_framed_entity_token(entity) {
                    arguments.insert("entity".to_owned(), reference_fingerprint(entity).into());
                } else {
                    arguments.insert("entity".to_owned(), entity.into());
                }
            }
            if let Some(person) = request.person.as_deref() {
                if crate::references::is_framed_entity_token(person) {
                    arguments.insert("person".to_owned(), reference_fingerprint(person).into());
                } else {
                    arguments.insert("person".to_owned(), person.into());
                }
            }
            if let Some(roles) = &request.roles {
                arguments.insert(
                    "roles".to_owned(),
                    json!(roles.iter().map(|role| role.as_str()).collect::<Vec<_>>()),
                );
            }
            if !request.activity.is_empty() {
                arguments.insert("activity".to_owned(), json!(request.activity));
            }
            if let Some(group_by) = &request.group_by {
                arguments.insert(
                    "group_by".to_owned(),
                    json!(group_by.iter().map(|dim| dim.as_str()).collect::<Vec<_>>()),
                );
            }
            if !request.fields.is_empty() {
                arguments.insert("fields".to_owned(), json!(request.fields));
            }
            if request.compact {
                arguments.insert("compact".to_owned(), Value::Bool(true));
            }
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::GetActivitySources(request) => {
            arguments.insert(
                "reference".to_owned(),
                reference_fingerprint(&request.reference).into(),
            );
            if let Some(cursor) = request.cursor.as_deref() {
                arguments.insert("cursor".to_owned(), reference_fingerprint(cursor).into());
            }
        }
        ValidatedTool::SuggestCorrection(request) => {
            return crate::suggestions::submit::recorded_arguments(request);
        }
    }
    arguments
}

fn insert_present(arguments: &mut Map<String, Value>, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        arguments.insert(key.to_owned(), value.into());
    }
}

/// A short, stable stand-in for an opaque reference argument.
///
/// ⛔ The token itself is never recorded. It is an encrypted, process-local
/// capability bound to one connection and grant generation, so its bytes tell
/// an owner nothing and stop meaning anything at the next restart. ✅ The
/// fingerprint distinguishes two calls, and the outcome record names the target
/// the reference resolved to, in the owner's own coordinates.
pub(crate) fn reference_fingerprint(token: &str) -> String {
    digest(token).chars().take(16).collect()
}

pub(crate) fn permission_generation_is_current(
    journal_root: &Path,
    connection: &str,
    snapshot: &ConnectionReadSnapshot,
) -> bool {
    matches!(
        evaluate_connection_read(journal_root, connection),
        PermissionDecision::Snapshot(current) if &current == snapshot
    )
}

fn validate(
    journal_root: &Path,
    entry: &ToolEntry,
    arguments: Option<&Value>,
) -> Result<ValidatedTool, DispatchError> {
    if matches!(
        entry.tool_name,
        crate::jsonrpc::ToolName::Fetch
            | crate::jsonrpc::ToolName::GetTranscript
            | crate::jsonrpc::ToolName::GetActivitySources
            | crate::jsonrpc::ToolName::GetEntity
    ) && let Some(object) = arguments.and_then(Value::as_object)
        && let Some(references) = object.get("references")
    {
        let Some(references) = references.as_array() else {
            return Err(DispatchError::InvalidInput);
        };
        let allowed_keys = match entry.tool_name {
            crate::jsonrpc::ToolName::Fetch => object
                .keys()
                .all(|key| matches!(key.as_str(), "references" | "size")),
            crate::jsonrpc::ToolName::GetEntity => object.keys().all(|key| {
                matches!(
                    key.as_str(),
                    "references" | "day_to" | "include_photo" | "all_facets" | "notes_order"
                )
            }),
            _ => object.len() == 1,
        };
        if !allowed_keys || !(1..=crate::tools::MAX_BATCH_REFERENCES).contains(&references.len()) {
            return Err(DispatchError::InvalidInput);
        }
        let size = if entry.tool_name == crate::jsonrpc::ToolName::Fetch {
            crate::tools::fetch::parse_size(object.get("size"))
                .map_err(|_| DispatchError::InvalidInput)?
        } else {
            None
        };
        let (day_to, entity_options) = if entry.tool_name == crate::jsonrpc::ToolName::GetEntity {
            let day_to = crate::tools::entities::parse_optional_day_to(object.get("day_to"))
                .map_err(|_| DispatchError::InvalidInput)?;
            let include_photo =
                crate::tools::entities::parse_optional_bool(object.get("include_photo"), true)
                    .map_err(|_| DispatchError::InvalidInput)?;
            let all_facets =
                crate::tools::entities::parse_optional_bool(object.get("all_facets"), false)
                    .map_err(|_| DispatchError::InvalidInput)?;
            let notes_order =
                crate::tools::entities::parse_optional_notes_order(object.get("notes_order"))
                    .map_err(|_| DispatchError::InvalidInput)?;
            (
                day_to,
                EntityBatchOptions {
                    include_photo,
                    all_facets,
                    notes_order,
                },
            )
        } else {
            (None, EntityBatchOptions::default())
        };
        let references = references
            .iter()
            .map(|reference| {
                reference
                    .as_str()
                    .filter(|value| {
                        !value.is_empty() && value.len() <= crate::tools::MAX_OPAQUE_REFERENCE_BYTES
                    })
                    .map(str::to_owned)
                    .ok_or(DispatchError::InvalidInput)
            })
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(ValidatedTool::ReadBatch {
            tool: entry.tool_name,
            references,
            size,
            day_to,
            entity_options,
        });
    }
    use crate::jsonrpc::ToolName;
    if entry.tool_name == ToolName::ListTranscripts
        && let Some(object) = arguments.and_then(Value::as_object)
        && (["person", "place", "activity"]
            .iter()
            .any(|key| object.contains_key(*key))
            || (object.contains_key("kind")
                && !(object.contains_key("source")
                    && object.get("kind").is_some_and(Value::is_string))))
    {
        if object.keys().any(|key| {
            !matches!(
                key.as_str(),
                "day"
                    | "day_from"
                    | "day_to"
                    | "from"
                    | "to"
                    | "facet"
                    | "limit"
                    | "cursor"
                    | "kind"
                    | "person"
                    | "place"
                    | "activity"
            )
        }) {
            return Err(DispatchError::InvalidInput);
        }
        let request = crate::tools::search::validate(arguments).map_err(|error| match error {
            ToolError::InvalidInput => DispatchError::InvalidInput,
            error => DispatchError::Tool(error),
        })?;
        return Ok(ValidatedTool::Find(entry.tool_name, request));
    }
    let validated = match entry.tool_name {
        crate::jsonrpc::ToolName::ListFacets => {
            crate::tools::facets::validate(arguments).map(ValidatedTool::ListFacets)
        }
        crate::jsonrpc::ToolName::Search => {
            crate::tools::search::validate(arguments).map(ValidatedTool::Search)
        }
        crate::jsonrpc::ToolName::Fetch => {
            crate::tools::fetch::validate(arguments).map(ValidatedTool::Fetch)
        }
        crate::jsonrpc::ToolName::ListTranscripts => {
            crate::tools::transcripts::validate_list(arguments).map(ValidatedTool::ListTranscripts)
        }
        crate::jsonrpc::ToolName::GetTranscript => {
            crate::tools::transcripts::validate_get(arguments).map(ValidatedTool::GetTranscript)
        }
        crate::jsonrpc::ToolName::ListEntities => {
            crate::tools::entities::validate_list(arguments).map(ValidatedTool::ListEntities)
        }
        crate::jsonrpc::ToolName::GetEntity => {
            crate::tools::entities::validate_get(arguments).map(ValidatedTool::GetEntity)
        }
        crate::jsonrpc::ToolName::GetWeek => {
            crate::tools::week::validate(arguments).map(ValidatedTool::GetWeek)
        }
        crate::jsonrpc::ToolName::ListActivities => {
            let owner_zone = solstone_core_journal_config::owner_zone(journal_root);
            crate::tools::activities::validate_list(arguments, &owner_zone)
                .map(ValidatedTool::ListActivities)
        }
        crate::jsonrpc::ToolName::GetActivitySources => {
            crate::tools::activities::validate_get_sources(arguments)
                .map(ValidatedTool::GetActivitySources)
        }
        crate::jsonrpc::ToolName::SuggestCorrection => {
            crate::suggestions::submit::validate(arguments).map(ValidatedTool::SuggestCorrection)
        }
        crate::jsonrpc::ToolName::SaveMemory | crate::jsonrpc::ToolName::RecallMemory => {
            return Err(DispatchError::InvalidInput);
        }
        #[cfg(feature = "tiles-dev")]
        crate::jsonrpc::ToolName::ReadTiles | crate::jsonrpc::ToolName::EditTile => {
            return Err(DispatchError::InvalidInput);
        }
    };
    validated.map_err(|error| match error {
        ToolError::InvalidInput => DispatchError::InvalidInput,
        error => DispatchError::Tool(error),
    })
}

fn audit_call(
    journal_root: &Path,
    now: Timestamp,
    principal: DispatchPrincipal<'_>,
    entry: &ToolEntry,
    arguments: Map<String, Value>,
    snapshot: Option<&ConnectionReadSnapshot>,
) -> Result<AuditCoordinates, DispatchError> {
    audit::write_admitted_interaction(
        journal_root,
        now,
        &Admission {
            connection: principal.connection,
            agent_identity: principal.agent_identity,
            tool_name: entry.audit_name,
            arguments,
            permission: snapshot.map(audit_permission_snapshot),
        },
    )
    .map_err(|_| DispatchError::Tool(ToolError::AuditUnavailable))
}

pub(crate) fn audit_permission_snapshot(
    snapshot: &ConnectionReadSnapshot,
) -> solstone_core_mcp_audit::PermissionSnapshotRecord {
    let categories = snapshot
        .categories
        .iter()
        .map(|category| category.as_str().to_owned())
        .collect();
    let (scope, facet_ids) = match &snapshot.scope {
        solstone_core_indexer_query::ConnectionScope::WholeJournal => {
            ("whole_journal".to_owned(), Vec::new())
        }
        solstone_core_indexer_query::ConnectionScope::ChosenFacets { ids } => {
            ("facets".to_owned(), ids.iter().cloned().collect())
        }
    };
    solstone_core_mcp_audit::PermissionSnapshotRecord {
        generation: snapshot.generation,
        categories,
        scope,
        facet_ids,
    }
}

fn get_week(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedGetWeek,
) -> Result<Prepared, DispatchError> {
    let read = crate::tools::week::read_week(journal_root, &request, principal, snapshot)
        .map_err(DispatchError::Tool)?;
    #[cfg(feature = "social-memory-dev")]
    let read = {
        let mut read = read;
        let continued = matches!(
            &request.query,
            crate::tools::week::WeekQuery::Range {
                cursor: Some(_),
                ..
            }
        );
        if snapshot.categories.contains(&AdmittedCategory::Shared)
            && !continued
            && !request.compact
            && read.value.get("shared_experiences").is_none()
        {
            let bounds = read.value.get("week").or_else(|| read.value.get("range"));
            if let Some((start, end)) = bounds.and_then(|v| {
                Some((
                    v["start"].as_str()?.to_owned(),
                    v["end"].as_str()?.to_owned(),
                ))
            }) {
                let owner_week_present =
                    read.value.get("days").is_some() || read.value.get("memories").is_some();
                match crate::shared::add_week(
                    journal_root,
                    principal,
                    snapshot,
                    &mut read,
                    &start,
                    &end,
                ) {
                    Ok(()) => {}
                    Err(_) if owner_week_present => {
                        read.value["shared_experiences_unavailable"] = json!(true);
                    }
                    Err(err) => return Err(DispatchError::Tool(err)),
                }
            }
        }
        read
    };
    // A said entry's uri and the already-literal preview snippets keep their bytes.
    Ok(Prepared::new(read.value, read.count, read.targets).served_as_is(&["uri", "snippet"]))
}

/// Maximum photo items included per day in `get_week(include=["photos"])`.
/// Keeps single-week and 96 KiB range pages well within client limits even on
/// unusually busy days while returning full days without truncation in ordinary
/// use; days with more set `"more": true`.
pub(crate) const MAX_WEEK_PHOTOS_PER_DAY: usize = 50;
const MAX_WEEK_NOTES_PER_DAY: usize = 8;
/// Safety bound on cursor pages pulled for one `get_week` page's kind summary
/// (up to 2,000 rows per page).
const MAX_WEEK_KIND_PAGES: usize = 20;

/// Chronological sort key for photos within a single day: timed photos first in
/// ascending `HH:MM:SS` order, followed by untimed (`upload_fallback`) photos
/// in deterministic path order.
fn photo_chronological_key<'a>(row: &'a Value, target: &'a str) -> (bool, &'a str, &'a str) {
    let time = row.get("time").and_then(Value::as_str);
    (time.is_none(), time.unwrap_or(""), target)
}

fn compact_photo_roster_item(day: &str, row: &Value) -> Value {
    let mut item = json!({
        "day": day,
        "title": row["title"],
    });
    for field in ["time", "time_source", "reference", "link"] {
        if let Some(value) = row.get(field) {
            item[field] = value.clone();
        }
    }
    item
}

/// Chronological compact photo roster across the full requested `get_week` span.
pub(crate) struct WeekPhotoRoster {
    pub(crate) items: Vec<Value>,
    pub(crate) total: usize,
    pub(crate) truncated: bool,
    pub(crate) count_is_lower_bound: bool,
    pub(crate) targets: Vec<String>,
    pub(crate) error_note: Option<String>,
}

/// Pre-fetched index-backed daily summaries (`photos` or `notes`) for one
/// `get_week` page span, keyed by day so audit targets are attributed strictly
/// to days the page actually serves.
pub(crate) struct WeekKindSummaries {
    by_day: BTreeMap<String, (Value, Vec<String>)>,
    photo_roster_entries: Vec<(String, Value, String)>,
    cutoff_day: Option<String>,
    range_incomplete: bool,
    error_note: Option<String>,
}

impl WeekKindSummaries {
    pub(crate) fn take_day(&mut self, day: &str) -> (Value, Vec<String>) {
        if let Some(note) = &self.error_note {
            return (json!({"note": note}), Vec::new());
        }
        if let Some(entry) = self.by_day.remove(day) {
            return entry;
        }
        let mut summary = json!({"count": 0, "items": []});
        if self.range_incomplete || self.cutoff_day.as_deref().is_some_and(|cut| day <= cut) {
            summary["count_is_lower_bound"] = json!(true);
        }
        (summary, Vec::new())
    }

    /// Build the top-level chronological compact `photos` roster across the full
    /// requested span. Uses the already-fetched first-page span entries and only
    /// fetches compact rows for any trailing days beyond `candidate_day_keys`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build_photos_roster(
        &self,
        journal: &Path,
        principal: DispatchPrincipal<'_>,
        snapshot: &ConnectionReadSnapshot,
        remainder_from: Option<&str>,
        range_end: &str,
        max_items: usize,
        max_bytes: usize,
    ) -> WeekPhotoRoster {
        if let Some(note) = &self.error_note {
            return WeekPhotoRoster {
                items: Vec::new(),
                total: 0,
                truncated: false,
                count_is_lower_bound: false,
                targets: Vec::new(),
                error_note: Some(note.clone()),
            };
        }
        let mut entries = self.photo_roster_entries.clone();
        let mut incomplete = self.range_incomplete || self.cutoff_day.is_some();

        if let Some(rem_from) = remainder_from
            && rem_from <= range_end
        {
            let mut rem_grouped: BTreeMap<String, Vec<(Value, String)>> = BTreeMap::new();
            let mut cursor: Option<String> = None;
            for page_idx in 0..MAX_WEEK_KIND_PAGES {
                let request = ValidatedSearch {
                    query: String::new(),
                    limit: 100,
                    cursor: cursor.clone(),
                    day: None,
                    day_from: Some(rem_from.to_owned()),
                    day_to: Some(range_end.to_owned()),
                    category: None,
                    content_kinds: Some(BTreeSet::from([AdmittedCategory::Photos])),
                    facet_id: None,
                    person: None,
                    place: None,
                    activity: None,
                    speaker: None,
                    calendar_version: None,
                    calendar_changed_to: None,
                    dedup: SearchDedup::Segment,
                    summary: false,
                    compact: true,
                };
                let mut result = match search(journal, principal, snapshot, request) {
                    Ok(result) => result,
                    Err(_) => {
                        incomplete = true;
                        break;
                    }
                };
                if result.value["coverage"]["live_examination_complete"] != true
                    || result.value["coverage"]["index_classification_complete"] != true
                    || result.value["degraded"] == true
                {
                    incomplete = true;
                }
                let next = result.value["next_cursor"].as_str().map(str::to_owned);
                let rows = result
                    .value
                    .get_mut("results")
                    .and_then(Value::as_array_mut)
                    .map(std::mem::take)
                    .unwrap_or_default();
                for (row, target) in rows.into_iter().zip(result.targets) {
                    let day = row["date"].as_str().unwrap_or_default().to_owned();
                    rem_grouped.entry(day).or_default().push((row, target));
                }
                if next.is_none() {
                    break;
                }
                if page_idx + 1 == MAX_WEEK_KIND_PAGES {
                    incomplete = true;
                    break;
                }
                cursor = next;
            }
            for (day, mut day_entries) in rem_grouped {
                day_entries.sort_by(|(a_row, a_target), (b_row, b_target)| {
                    photo_chronological_key(a_row, a_target)
                        .cmp(&photo_chronological_key(b_row, b_target))
                });
                for (row, target) in day_entries {
                    let item = compact_photo_roster_item(&day, &row);
                    entries.push((day.clone(), item, target));
                }
            }
        }

        let total = entries.len();
        let targets: Vec<String> = entries
            .iter()
            .map(|(_, _, target)| target.clone())
            .collect();
        let mut items = Vec::with_capacity(total.min(max_items));
        let mut used_bytes = 2_usize;
        let mut truncated = false;
        for (_, item, _) in entries {
            if items.len() >= max_items {
                truncated = true;
                break;
            }
            let item_bytes = serde_json::to_string(&item).map_or(0, |s| s.len()) + 1;
            if used_bytes.saturating_add(item_bytes) > max_bytes {
                truncated = true;
                break;
            }
            used_bytes = used_bytes.saturating_add(item_bytes);
            items.push(item);
        }
        WeekPhotoRoster {
            items,
            total,
            truncated,
            count_is_lower_bound: incomplete,
            targets,
            error_note: None,
        }
    }
}

/// Read admitted rows for one index-backed `get_week.include` kind across a
/// whole page span (`day_from..=day_to`) in batched range queries instead of
/// scanning the index once per day, preserving the exact search boundary,
/// live release checks and per-day audit target attribution.
pub(crate) fn week_kind_summaries_range(
    journal: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    day_from: &str,
    day_to: &str,
    kind: AdmittedCategory,
) -> WeekKindSummaries {
    let mut grouped: BTreeMap<String, Vec<(Value, String)>> = BTreeMap::new();
    let mut cursor: Option<String> = None;
    let mut range_incomplete = false;
    let mut cutoff_day: Option<String> = None;
    let mut oldest_seen_day: Option<String> = None;

    for page_idx in 0..MAX_WEEK_KIND_PAGES {
        let request = ValidatedSearch {
            query: String::new(),
            limit: 100,
            cursor: cursor.clone(),
            day: None,
            day_from: Some(day_from.to_owned()),
            day_to: Some(day_to.to_owned()),
            category: None,
            content_kinds: Some(BTreeSet::from([kind])),
            facet_id: None,
            person: None,
            place: None,
            activity: None,
            speaker: None,
            calendar_version: None,
            calendar_changed_to: None,
            dedup: SearchDedup::Segment,
            summary: false,
            compact: false,
        };
        let mut result = match search(journal, principal, snapshot, request) {
            Ok(result) => result,
            Err(DispatchError::Tool(error)) => {
                if page_idx == 0 {
                    return WeekKindSummaries {
                        by_day: BTreeMap::new(),
                        photo_roster_entries: Vec::new(),
                        cutoff_day: None,
                        range_incomplete: false,
                        error_note: Some(error.agent_message().to_owned()),
                    };
                }
                range_incomplete = true;
                break;
            }
            Err(_) => {
                if page_idx == 0 {
                    return WeekKindSummaries {
                        by_day: BTreeMap::new(),
                        photo_roster_entries: Vec::new(),
                        cutoff_day: None,
                        range_incomplete: false,
                        error_note: Some("this day's entries could not be read".to_owned()),
                    };
                }
                range_incomplete = true;
                break;
            }
        };
        if result.value["coverage"]["live_examination_complete"] != true
            || result.value["coverage"]["index_classification_complete"] != true
            || result.value["degraded"] == true
        {
            range_incomplete = true;
        }
        let next = result.value["next_cursor"].as_str().map(str::to_owned);
        let rows = result
            .value
            .get_mut("results")
            .and_then(Value::as_array_mut)
            .map(std::mem::take)
            .unwrap_or_default();
        for (row, target) in rows.into_iter().zip(result.targets) {
            let day = row["date"].as_str().unwrap_or_default().to_owned();
            if !day.is_empty()
                && oldest_seen_day
                    .as_deref()
                    .is_none_or(|oldest| day.as_str() < oldest)
            {
                oldest_seen_day = Some(day.clone());
            }
            grouped.entry(day).or_default().push((row, target));
        }
        if next.is_none() {
            break;
        }
        if page_idx + 1 == MAX_WEEK_KIND_PAGES {
            cutoff_day = oldest_seen_day.clone().or_else(|| Some(day_to.to_owned()));
            break;
        }
        cursor = next;
    }

    let limit = match kind {
        AdmittedCategory::Photos => MAX_WEEK_PHOTOS_PER_DAY,
        AdmittedCategory::Notes => MAX_WEEK_NOTES_PER_DAY,
        _ => 3,
    };
    let mut by_day = BTreeMap::new();
    let mut photo_roster_entries = Vec::new();
    for (day, mut entries) in grouped {
        if kind == AdmittedCategory::Photos {
            entries.sort_by(|(a_row, a_target), (b_row, b_target)| {
                photo_chronological_key(a_row, a_target)
                    .cmp(&photo_chronological_key(b_row, b_target))
            });
            for (row, target) in &entries {
                photo_roster_entries.push((
                    day.clone(),
                    compact_photo_roster_item(&day, row),
                    target.clone(),
                ));
            }
        }
        let total = entries.len();
        let mut items = Vec::with_capacity(total.min(limit));
        for (row, _) in entries.iter().take(limit) {
            let mut item = json!({"title": row["title"]});
            for field in ["source", "reference", "link"] {
                if let Some(value) = row.get(field) {
                    item[field] = value.clone();
                }
            }
            if kind == AdmittedCategory::Photos {
                for field in ["time", "time_source", "description"] {
                    if let Some(value) = row.get(field) {
                        item[field] = value.clone();
                    }
                }
            }
            items.push(item);
        }
        let mut summary = json!({"count": total, "items": items});
        if total > limit {
            summary["more"] = json!(true);
        }
        if range_incomplete || cutoff_day.as_deref().is_some_and(|cut| day.as_str() <= cut) {
            summary["count_is_lower_bound"] = json!(true);
        }
        let day_targets = entries.into_iter().map(|(_, target)| target).collect();
        by_day.insert(day, (summary, day_targets));
    }

    WeekKindSummaries {
        by_day,
        photo_roster_entries,
        cutoff_day,
        range_incomplete,
        error_note: None,
    }
}

fn execute_validated(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    validated: ValidatedTool,
) -> Result<Prepared, DispatchError> {
    match validated {
        ValidatedTool::ListFacets(request) => {
            list_facets(journal_root, principal, snapshot, request)
        }
        ValidatedTool::ListActivities(request) => {
            crate::tools::activities::execute_list(journal_root, principal, snapshot, request)
        }
        ValidatedTool::GetActivitySources(request) => {
            crate::tools::activities::execute_get_sources(
                journal_root,
                principal,
                snapshot,
                request,
            )
        }
        ValidatedTool::Search(request) => {
            #[cfg(feature = "social-memory-dev")]
            match crate::shared::search(journal_root, principal, snapshot, &request) {
                Ok(Some(page)) => {
                    if page.exclusive {
                        let returned = page.items.len();
                        let days_returned = count_distinct_result_days(&page.items);
                        let has_more = page.next.is_some();
                        let mut val = json!({
                            "results": page.items,
                            "returned": returned,
                            "days_returned": days_returned,
                            "has_more": has_more,
                            "next_cursor": page.next,
                        });
                        if has_more {
                            val["truncated"] = Value::Bool(true);
                        }
                        return Ok(Prepared::new(val, page.targets.len(), page.targets));
                    }
                    let mut result = match search(journal_root, principal, snapshot, request) {
                        Ok(result) => result,
                        Err(DispatchError::Tool(
                            ToolError::IndexAbsent | ToolError::EmptyIndex,
                        )) if !page.items.is_empty() => Prepared::new(
                            json!({
                                "results": [],
                                "returned": 0,
                                "days_returned": 0,
                                "has_more": false,
                                "next_cursor": null,
                                "degraded": true,
                            }),
                            0,
                            vec![],
                        ),
                        Err(err) => return Err(err),
                    };
                    if !page.items.is_empty() {
                        result.value["shared_experiences"] = Value::Array(page.items);
                        result.value["shared_next_cursor"] = json!(page.next);
                        result.count += page.targets.len();
                        result.targets.extend(page.targets);
                        result.empty_note = None;
                    }
                    return Ok(result);
                }
                Ok(None) => {}
                Err(err) => {
                    if crate::shared::is_exclusive_search(snapshot, &request) {
                        return Err(DispatchError::Tool(err));
                    }
                    let mut result = search(journal_root, principal, snapshot, request)?;
                    result.value["shared_experiences_unavailable"] = json!(true);
                    return Ok(result);
                }
            }
            search(journal_root, principal, snapshot, request)
        }
        ValidatedTool::Find(tool, request) => {
            #[cfg(feature = "social-memory-dev")]
            if request.category == Some(AdmittedCategory::Shared)
                || request
                    .content_kinds
                    .as_ref()
                    .is_some_and(|set| set.contains(&AdmittedCategory::Shared))
            {
                return Err(DispatchError::Tool(ToolError::InvalidInput));
            }
            let mut found = search(journal_root, principal, snapshot, request)?;
            let rows_key = match tool {
                crate::jsonrpc::ToolName::ListTranscripts => "transcripts",
                _ => unreachable!("only list_transcripts uses the find projection"),
            };
            found.value[rows_key] = found
                .value
                .as_object_mut()
                .expect("search result object")
                .remove("results")
                .expect("search rows");
            Ok(found)
        }
        ValidatedTool::Fetch(request) => fetch(journal_root, principal, snapshot, request),
        ValidatedTool::ReadBatch {
            tool,
            references,
            size,
            day_to,
            entity_options,
        } => Ok(read_batch(
            journal_root,
            principal,
            snapshot,
            tool,
            references,
            size,
            day_to,
            entity_options,
        )),
        ValidatedTool::ListTranscripts(request) => {
            list_transcripts(journal_root, principal, snapshot, request)
        }
        ValidatedTool::GetTranscript(request) => {
            get_transcript(journal_root, principal, snapshot, request)
        }
        ValidatedTool::ListEntities(request) => {
            list_entities(journal_root, principal, snapshot, request)
        }
        ValidatedTool::GetEntity(request) => get_entity(journal_root, principal, snapshot, request),
        ValidatedTool::GetWeek(request) => get_week(journal_root, principal, snapshot, request),
        ValidatedTool::SuggestCorrection(request) => crate::suggestions::submit::execute(
            journal_root,
            principal,
            snapshot,
            request,
            Timestamp::now(),
        ),
    }
}

/// Batch one page per reference through the existing readers. The outer
/// dispatch still admits and releases the entire response under one grant.
#[allow(clippy::too_many_arguments)]
fn read_batch(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    tool: crate::jsonrpc::ToolName,
    references: Vec<String>,
    size: Option<crate::photo_picture::PictureSize>,
    day_to: Option<String>,
    entity_options: EntityBatchOptions,
) -> Prepared {
    use crate::jsonrpc::ToolName;

    const MAX_ITEM_TEXT_BYTES: usize = 192 * 1024;
    const MAX_IMAGE_BYTES: usize = 3 * 1024 * 1024;
    let mut items = Vec::with_capacity(references.len());
    let mut batch = Prepared::new(Value::Null, 0, Vec::new());
    let mut text_bytes = 0;
    let mut image_bytes = 0;
    let mut owner_links = crate::journal_links::Recordings::default();
    let mut segment_links = matches!(tool, ToolName::Fetch)
        .then(|| SegmentLinkContext::new(journal_root, snapshot))
        .flatten();
    for (index, reference) in references.into_iter().enumerate() {
        let request = match tool {
            ToolName::Fetch => ValidatedTool::Fetch(ValidatedFetch { reference, size }),
            ToolName::GetTranscript => ValidatedTool::GetTranscript(
                ValidatedGetTranscript::Reference(TranscriptReferenceRequest {
                    offset_ms: None,
                    display: None,
                    audio: None,
                    reference,
                    speaker: None,
                    context_lines: 0,
                    cursor: None,
                }),
            ),
            ToolName::GetActivitySources => {
                ValidatedTool::GetActivitySources(ValidatedGetActivitySources {
                    reference,
                    cursor: None,
                })
            }
            ToolName::GetEntity => ValidatedTool::GetEntity(ValidatedGetEntity {
                reference,
                day_to: day_to.clone(),
                include_photo: entity_options.include_photo,
                all_facets: entity_options.all_facets,
                notes_order: entity_options.notes_order,
                cursor: None,
            }),
            _ => unreachable!("only reference readers are batchable"),
        };
        if let Some((message, _)) = scope_refusal(
            journal_root,
            principal,
            snapshot,
            crate::registry::find_tool(tool),
            &request,
        ) {
            items.push(json!({
                "index": index,
                "error": {"code": "permission_denied", "message": message.render(ENGLISH)},
            }));
            continue;
        }
        let read = match request {
            ValidatedTool::Fetch(fetch_request) => fetch_with_links(
                journal_root,
                principal,
                snapshot,
                fetch_request,
                segment_links.as_mut(),
                &mut owner_links,
            ),
            ValidatedTool::GetTranscript(transcript_request) => get_transcript_with_links(
                journal_root,
                principal,
                snapshot,
                transcript_request,
                &mut owner_links,
            ),
            other => execute_validated(journal_root, principal, snapshot, other),
        };
        let mut item = match read {
            Ok(item) => item,
            Err(error) => {
                let error = match error {
                    DispatchError::Tool(error) => error,
                    _ => ToolError::ReferenceNotFound,
                };
                items.push(json!({
                    "index": index,
                    "error": {"code": error.reason(), "message": error.agent_message()},
                }));
                continue;
            }
        };
        literal_journal_values(&mut item.value, item.served_as_is);
        let result = crate::jsonrpc::with_note(item.value, item.empty_note.as_deref());
        let mut row = json!({"index": index, "result": result});
        if !item.images.is_empty() {
            // The text result is content[0], followed by the images.
            row["image_content_index"] = json!(batch.images.len() + 1);
        }
        let bytes = row.to_string().len();
        let image_size: usize = item.images.iter().map(Vec::len).sum();
        if text_bytes + bytes > MAX_ITEM_TEXT_BYTES || image_bytes + image_size > MAX_IMAGE_BYTES {
            items.push(json!({
                "index": index,
                "error": {
                    "code": "batch_size_limit",
                    "message": "read this reference separately or in a smaller batch",
                },
            }));
            continue;
        }
        items.push(row);
        text_bytes += bytes;
        image_bytes += image_size;
        batch.count += item.count;
        batch.targets.extend(item.targets);
        batch.images.extend(item.images);
        batch.resource_links.extend(item.resource_links);
    }
    batch.value = json!({"items": items});
    // Each successful item was made literal with its own reader's rules.
    batch.served_as_is(&["result"])
}

fn arguments_within_scope(snapshot: &ConnectionReadSnapshot, request: &ValidatedTool) -> bool {
    let requested_facet = match request {
        ValidatedTool::Search(request) | ValidatedTool::Find(_, request) => {
            request.facet_id.as_deref()
        }
        ValidatedTool::ListTranscripts(request) => request.facet_id.as_deref(),
        ValidatedTool::GetTranscript(ValidatedGetTranscript::Range(request)) => {
            request.facet_id.as_deref()
        }
        ValidatedTool::ListEntities(request) => request.facet_id.as_deref(),
        _ => None,
    };
    let facet_ok = requested_facet.is_none_or(|id| match &snapshot.scope {
        ConnectionScope::WholeJournal => true,
        ConnectionScope::ChosenFacets { ids } => ids.contains(id),
    });
    let category_ok = match request {
        ValidatedTool::Search(request) => request
            .category
            .is_none_or(|category| snapshot.categories.contains(&category)),
        _ => true,
    };
    facet_ok && category_ok
}

pub(crate) fn boundary(
    snapshot: &ConnectionReadSnapshot,
    category: Option<AdmittedCategory>,
    facet: Option<&str>,
) -> ConnectionBoundary {
    let categories = category
        .map(|category| BTreeSet::from([category]))
        .unwrap_or_else(|| snapshot.categories.clone());
    ConnectionBoundary::from_category_tokens(
        categories.iter().map(category_token),
        snapshot.scope.clone(),
    )
    .expect("closed admitted categories construct a boundary")
    .with_facet_filter(facet)
}

/// The segment route applies this scope, then checks each eligible file.
pub(crate) fn segment_boundary(
    snapshot: &ConnectionReadSnapshot,
    facet: Option<&str>,
) -> Option<ConnectionBoundary> {
    crate::registry::SEGMENT_KINDS
        .iter()
        .any(|category| snapshot.categories.contains(category))
        .then(|| boundary(snapshot, None, facet))
}

/// The activity-sources route applies this scope, then checks each eligible file.
pub(crate) fn activity_source_boundary(
    snapshot: &ConnectionReadSnapshot,
    facet: Option<&str>,
) -> Option<ConnectionBoundary> {
    crate::registry::ACTIVITY_SOURCE_KINDS
        .iter()
        .any(|category| snapshot.categories.contains(category))
        .then(|| boundary(snapshot, None, facet))
}

pub(crate) fn live_allows(
    journal_root: &Path,
    boundary: &ConnectionBoundary,
    path: &str,
    stream: Option<&str>,
) -> bool {
    FacetDeclarationSet::from_journal(journal_root)
        .map(|declarations| classify_source(journal_root, path, stream, &declarations))
        .is_ok_and(|classification| boundary.allows_classification(journal_root, &classification))
}

/// The reference an answer gives for an activity: its name, which stays the
/// same from one answer to the next, or a sealed reference when a part of the
/// name can't be written in one.
pub(crate) fn activity_reference(
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    target: ActivityReference,
) -> Result<String, DispatchError> {
    if let Some(name) =
        crate::names::activity_name(&target.day, &target.facet_dir, &target.record_identity)
    {
        return Ok(name);
    }
    codec()
        .mint(
            principal.connection,
            snapshot.generation,
            ReferenceTarget::Activity(target),
        )
        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))
}

/// The reference an answer gives for a segment: its name, or a sealed
/// reference when the name can't be written.
pub(crate) fn segment_reference(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    target: SegmentReference,
) -> Result<String, DispatchError> {
    if let Some(name) =
        crate::names::segment_name(journal_root, &target.day, &target.stream, &target.segment)
    {
        return Ok(name);
    }
    codec()
        .mint(
            principal.connection,
            snapshot.generation,
            ReferenceTarget::Segment(target),
        )
        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))
}

/// The reference an answer gives for an entity in one facet: its name, or a
/// sealed reference when the name can't be written.
pub(crate) fn entity_reference(
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    facet_dir: Option<&str>,
    target: EntityReference,
) -> Result<String, DispatchError> {
    if let Some(name) = facet_dir.and_then(|dir| crate::names::entity_name(dir, &target.entity_id))
    {
        return Ok(name);
    }
    codec()
        .mint(
            principal.connection,
            snapshot.generation,
            ReferenceTarget::Entity(target),
        )
        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))
}

pub(crate) fn codec() -> &'static ReferenceCodec {
    REFERENCES.get_or_init(|| {
        ReferenceCodec::new().expect("system randomness initializes MCP reference codec")
    })
}

fn is_plain_literal_query(query: &str) -> bool {
    if query
        .chars()
        .any(|c| matches!(c, '"' | ':' | '*' | '(' | ')'))
    {
        return false;
    }
    for token in query.split_whitespace() {
        if matches!(token, "AND" | "OR" | "NOT") {
            return false;
        }
    }
    true
}

pub(crate) fn fold_literal(text: &str) -> String {
    let trimmed = text.trim();
    let mut result = String::with_capacity(trimmed.len());
    let mut in_whitespace = false;
    for ch in trimmed.chars() {
        if ch.is_whitespace() {
            if !in_whitespace {
                result.push(' ');
                in_whitespace = true;
            }
        } else {
            in_whitespace = false;
            for lower in ch.to_lowercase() {
                result.push(lower);
            }
        }
    }
    result
}

/// Whether this connection may match entities by global aliases (`aka`).
/// Restricted to `whole_journal` connections holding `Entities` permission;
/// facet-scoped connections (`ChosenFacets`) always exclude global `aka`.
pub(crate) fn allows_global_aka(snapshot: &ConnectionReadSnapshot) -> bool {
    matches!(snapshot.scope, ConnectionScope::WholeJournal)
        && snapshot.categories.contains(&AdmittedCategory::Entities)
}

pub(crate) fn entity_aka_matches_exact(identity: &Value, folded_target: &str) -> bool {
    if folded_target.is_empty() {
        return false;
    }
    identity
        .get("aka")
        .and_then(Value::as_array)
        .is_some_and(|aliases| {
            aliases.iter().filter_map(Value::as_str).any(|alias| {
                let folded = fold_literal(alias);
                !folded.is_empty() && folded == folded_target
            })
        })
}

pub(crate) fn entity_aka_contains(identity: &Value, folded_needle: &str) -> bool {
    if folded_needle.is_empty() {
        return false;
    }
    identity
        .get("aka")
        .and_then(Value::as_array)
        .is_some_and(|aliases| {
            aliases.iter().filter_map(Value::as_str).any(|alias| {
                let folded = fold_literal(alias);
                !folded.is_empty() && folded.contains(folded_needle)
            })
        })
}

pub(crate) fn clean_note_entry(raw: &str) -> Option<String> {
    let cleaned = raw.trim().trim_start_matches("- ").trim();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_owned())
    }
}

fn derived_name_query(name: &str, kind: Option<&str>) -> Option<String> {
    let kind = kind?;
    let folded_kind = fold_literal(kind);
    let folded_name = fold_literal(name);
    let kind_tokens: Vec<&str> = folded_kind.split(' ').filter(|t| !t.is_empty()).collect();
    let name_tokens: Vec<&str> = folded_name.split(' ').filter(|t| !t.is_empty()).collect();
    if kind_tokens.is_empty() || kind_tokens.len() >= name_tokens.len() {
        return None;
    }
    if !name_tokens.starts_with(&kind_tokens) {
        return None;
    }
    let collapsed_name_tokens: Vec<&str> = name.split_whitespace().collect();
    if collapsed_name_tokens.len() != name_tokens.len() {
        return None;
    }
    let remainder = collapsed_name_tokens[kind_tokens.len()..].join(" ");
    if remainder.is_empty() {
        None
    } else {
        Some(remainder)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntityResolutionStatus {
    NotAttempted,
    Incomplete,
    Resolved,
}

struct ResolvedIdentitySummary {
    facet_id: String,
    entity_id: String,
    name: String,
    kind: Option<String>,
    derived: Option<String>,
}

struct EntityMatchCard {
    facet_id: String,
    entity_id: String,
    value: Value,
    observations_path: Option<String>,
}

struct EntityResolutionOutcome {
    status: EntityResolutionStatus,
    effective_query: String,
    identities: Vec<ResolvedIdentitySummary>,
    cards: Vec<EntityMatchCard>,
    matches_truncated: bool,
}

fn resolve_search_entities(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    search_boundary: &ConnectionBoundary,
    request: &ValidatedSearch,
    identities: &mut Option<solstone_core_facets::EntityIdentityMap>,
) -> EntityResolutionOutcome {
    if !search_boundary
        .categories()
        .contains(&AdmittedCategory::Entities)
        || !search_boundary.selects_kind(AdmittedCategory::Entities)
        || request
            .category
            .is_some_and(|kind| kind != AdmittedCategory::Entities)
        || request.query.trim().is_empty()
        || !is_plain_literal_query(&request.query)
    {
        return EntityResolutionOutcome {
            status: EntityResolutionStatus::NotAttempted,
            effective_query: request.query.clone(),
            identities: Vec::new(),
            cards: Vec::new(),
            matches_truncated: false,
        };
    }

    let facets = match available_facets(journal_root, snapshot) {
        Ok(facets) => facets,
        Err(_) => {
            return EntityResolutionOutcome {
                status: EntityResolutionStatus::Incomplete,
                effective_query: request.query.clone(),
                identities: Vec::new(),
                cards: Vec::new(),
                matches_truncated: false,
            };
        }
    };

    struct GrantedMatch {
        facet_id: String,
        facet_dir: String,
        entity_id: String,
        name: String,
        kind: Option<String>,
        derived: Option<String>,
        relationship_dir: String,
        relationship: Value,
    }

    let mut matches = Vec::new();
    let query_folded = fold_literal(&request.query);
    let allow_aka = allows_global_aka(snapshot);

    for (facet_id, facet_dir, _) in facets {
        if request.facet_id.as_deref().is_some_and(|id| id != facet_id) {
            continue;
        }
        if matches!(
            search_boundary.scope(),
            ConnectionScope::ChosenFacets { ids } if !ids.contains(&facet_id)
        ) {
            continue;
        }
        if identities.is_none() {
            // Read once a facet needs it: it reads every entity in the journal.
            *identities = solstone_core_facets::read_identity_map(journal_root).ok();
        }
        let scoped = match identities.as_ref().map_or(
            Err(DispatchError::Tool(ToolError::FileUnreadable)),
            |identities| read_scoped_entities_resolved(journal_root, &facet_dir, identities),
        ) {
            Ok(scoped) => scoped,
            Err(_) => {
                return EntityResolutionOutcome {
                    status: EntityResolutionStatus::Incomplete,
                    effective_query: request.query.clone(),
                    identities: Vec::new(),
                    cards: Vec::new(),
                    matches_truncated: false,
                };
            }
        };
        for item in scoped {
            let name = entity_name(&item.identity);
            let kind = item
                .identity
                .get("type")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(str::to_owned);
            let name_matched = fold_literal(&name) == query_folded;
            let aka_matched = !name_matched
                && allow_aka
                && entity_aka_matches_exact(&item.identity, &query_folded);
            drop(item.identity);

            if name_matched || aka_matched {
                // Only derive a kind-stripped query when the canonical name itself
                // matched; an alias hit must not replace the caller's alias with
                // a stripped fragment of the canonical name.
                let derived = name_matched
                    .then(|| derived_name_query(&name, kind.as_deref()))
                    .flatten();
                matches.push(GrantedMatch {
                    facet_id: facet_id.clone(),
                    facet_dir: facet_dir.clone(),
                    entity_id: item.entity_id,
                    name,
                    kind,
                    derived,
                    relationship_dir: item.relationship_dir,
                    relationship: item.relationship,
                });
            }
        }
    }

    matches.sort_by(|a, b| {
        a.facet_id
            .cmp(&b.facet_id)
            .then_with(|| a.entity_id.cmp(&b.entity_id))
    });

    let effective_query = if matches.is_empty() {
        request.query.clone()
    } else {
        if let Some(derived) = &matches[0].derived {
            if matches.iter().all(|m| m.derived.as_ref() == Some(derived)) {
                derived.clone()
            } else {
                request.query.clone()
            }
        } else {
            request.query.clone()
        }
    };

    let identities = matches
        .iter()
        .map(|m| ResolvedIdentitySummary {
            facet_id: m.facet_id.clone(),
            entity_id: m.entity_id.clone(),
            name: m.name.clone(),
            kind: m.kind.clone(),
            derived: m.derived.clone(),
        })
        .collect();

    let is_dated = request.day.is_some() || request.day_from.is_some() || request.day_to.is_some();
    if is_dated {
        return EntityResolutionOutcome {
            status: EntityResolutionStatus::Resolved,
            effective_query,
            identities,
            cards: Vec::new(),
            matches_truncated: false,
        };
    }

    let total_matches = matches.len();
    let matches_truncated = total_matches > request.limit;
    let returned_matches = &matches[..total_matches.min(request.limit)];

    let mut cards = Vec::new();
    for m in returned_matches {
        let desc = m
            .relationship
            .get("description")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|t| !t.is_empty());
        let desc_chars_count = desc.map(|d| d.chars().count()).unwrap_or(0);
        let desc_was_cut = desc_chars_count > MAX_CARD_DESCRIPTION_CHARS;
        let desc_cut = desc.map(|d| {
            d.chars()
                .take(MAX_CARD_DESCRIPTION_CHARS)
                .collect::<String>()
        });

        let notes_path =
            solstone_core_facets::facet_links::LinkDirs::for_facet(journal_root, &m.facet_dir)
                .observations_rel(&m.relationship_dir);

        let notes_boundary = boundary(
            snapshot,
            Some(AdmittedCategory::Entities),
            Some(&m.facet_id),
        );
        let indexed_notes = match read_indexed_path_entries(
            journal_root,
            &notes_boundary,
            &notes_path,
            MAX_CARD_NOTES,
            MAX_CARD_NOTE_BYTES,
        ) {
            Ok(notes) => notes,
            Err(_) => {
                return EntityResolutionOutcome {
                    status: EntityResolutionStatus::Incomplete,
                    effective_query: request.query.clone(),
                    identities: Vec::new(),
                    cards: Vec::new(),
                    matches_truncated: false,
                };
            }
        };

        let cleaned_notes = indexed_notes
            .entries
            .iter()
            .filter_map(|e| clean_note_entry(e))
            .collect::<Vec<_>>();

        let joined = cleaned_notes.join("\n");
        let joined_chars_count = joined.chars().count();
        let joined_was_cut = joined_chars_count > MAX_CARD_OBSERVATIONS_CHARS;
        let observations_cut = if joined.is_empty() {
            None
        } else {
            Some(
                joined
                    .chars()
                    .take(MAX_CARD_OBSERVATIONS_CHARS)
                    .collect::<String>(),
            )
        };
        let observations_path = if !cleaned_notes.is_empty() {
            Some(notes_path)
        } else {
            None
        };

        let is_truncated = desc_was_cut || joined_was_cut || indexed_notes.truncated;

        let reference = match entity_reference(
            principal,
            snapshot,
            Some(&m.facet_dir),
            EntityReference {
                facet_id: m.facet_id.clone(),
                entity_id: m.entity_id.clone(),
            },
        ) {
            Ok(r) => r,
            Err(_) => {
                return EntityResolutionOutcome {
                    status: EntityResolutionStatus::Incomplete,
                    effective_query: request.query.clone(),
                    identities: Vec::new(),
                    cards: Vec::new(),
                    matches_truncated: false,
                };
            }
        };

        let mut card_val = json!({
            "name": m.name,
            "facet": m.facet_id,
            "reference": reference,
        });
        crate::journal_links::attach(
            journal_root,
            &mut card_val,
            solstone_core_journal_link::Place::Person {
                id: m.entity_id.clone(),
            },
        );
        if let Some(kind) = &m.kind {
            card_val["type"] = json!(kind);
        }
        if let Some(description) = desc_cut {
            card_val["description"] = json!(description);
        }
        if let Some(observations) = observations_cut {
            card_val["observations"] = json!(observations);
        }
        if is_truncated {
            card_val["truncated"] = Value::Bool(true);
        }

        cards.push(EntityMatchCard {
            facet_id: m.facet_id.clone(),
            entity_id: m.entity_id.clone(),
            value: card_val,
            observations_path,
        });
    }

    EntityResolutionOutcome {
        status: EntityResolutionStatus::Resolved,
        effective_query,
        identities,
        cards,
        matches_truncated,
    }
}

struct SearchAnchor {
    day: String,
    stream: String,
    path: String,
    idx: i64,
    row_id: i64,
    score_bits: Option<u64>,
    content_fingerprint: String,
    activity_proof: Option<String>,
    omit_cursor: bool,
}

fn search(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    mut request: ValidatedSearch,
) -> Result<Prepared, DispatchError> {
    let filtered = request.category.is_some()
        || request.content_kinds.is_some()
        || request.activity.is_some()
        || request.person.is_some()
        || request.place.is_some()
        || request.speaker.is_some()
        || request.calendar_version.is_some()
        || request.calendar_changed_to.is_some();
    let implicit_end = filtered
        && request.query.trim().is_empty()
        && request.day.is_none()
        && request.day_from.is_none()
        && request.day_to.is_none();
    let boundary =
        boundary(snapshot, None, request.facet_id.as_deref()).filtered_to(request.category);
    let boundary = if let Some(kinds) = &request.content_kinds {
        boundary.with_kind_filter(Some(kinds.clone()))
    } else {
        boundary
    };
    let boundary = if request.speaker.is_some() {
        boundary.filtered_to(Some(AdmittedCategory::Transcripts))
    } else if request.calendar_version.is_some() || request.calendar_changed_to.is_some() {
        boundary.filtered_to(Some(AdmittedCategory::Calendar))
    } else {
        boundary
    };
    let speakers = request
        .speaker
        .as_ref()
        .and_then(|_| solstone_core_talent_runtime::agent_speakers(journal_root));
    let speaker_filter = request
        .speaker
        .as_deref()
        .map(|raw| {
            crate::speaker_filter::resolve_speaker_filter(
                journal_root,
                principal,
                snapshot,
                request.facet_id.as_deref(),
                speakers.as_ref(),
                raw,
            )
        })
        .transpose()?;
    let mut search_identities = None;
    let resolution = resolve_search_entities(
        journal_root,
        principal,
        snapshot,
        &boundary,
        &request,
        &mut search_identities,
    );
    let resolution_status_str = match resolution.status {
        EntityResolutionStatus::NotAttempted => "not_attempted",
        EntityResolutionStatus::Incomplete => "incomplete",
        EntityResolutionStatus::Resolved => "resolved",
    };
    let resolution_identities_val = resolution
        .identities
        .iter()
        .map(|id| {
            json!({
                "facet_id": id.facet_id,
                "entity_id": id.entity_id,
                "name": id.name,
                "type": id.kind,
                "derived": id.derived,
            })
        })
        .collect::<Vec<_>>();
    let mut query_identity = json!({
        "query": request.query,
        "effective_query": resolution.effective_query,
        "day": request.day,
        "day_from": request.day_from,
        "day_to": request.day_to,
        "category": request.category.map(|category| category_token(&category)),
        "facet": request.facet_id,
        "entity_resolution": {
            "status": resolution_status_str,
            "identities": resolution_identities_val,
        },
    });
    if let Some(kinds) = &request.content_kinds {
        query_identity["content_kind"] =
            json!(kinds.iter().map(category_token).collect::<Vec<_>>());
    }
    for (key, value) in [
        ("person", &request.person),
        ("place", &request.place),
        ("activity", &request.activity),
        ("speaker", &request.speaker),
        ("calendar_changed_to", &request.calendar_changed_to),
    ] {
        if let Some(value) = value {
            query_identity[key] = json!(value);
        }
    }
    if let Some(version) = request.calendar_version {
        query_identity["calendar_version"] = json!(version.as_str());
    }
    if request.dedup != SearchDedup::Segment {
        query_identity["dedup"] = json!(request.dedup.as_str());
    }
    if request.compact {
        query_identity["compact"] = json!(true);
    }
    let query_hash = digest_json(&query_identity);
    let resolved_cursor = request
        .cursor
        .as_deref()
        .map(|cursor| {
            resolve_search_cursor(
                journal_root,
                principal,
                snapshot,
                &boundary,
                &query_hash,
                cursor,
            )
        })
        .transpose()?;
    let mut start_after = resolved_cursor.as_ref().map(|(sa, _)| sa.clone());
    // One result per day: a later page replays the ranks before its cursor,
    // through the same admission, to learn which days earlier pages answered,
    // so a day whose best row this connection may not read is never lost.
    let day_dedup = request.dedup == SearchDedup::Day;
    let mut seen_days: BTreeSet<String> = BTreeSet::new();
    let mut replay_anchor = if day_dedup { start_after.clone() } else { None };
    let mut replayed = 0_usize;
    // In day mode the replay decides which days are answered, and skipping a
    // served location document there would leave its day open.
    let mut seen_location_paths: BTreeSet<String> = resolved_cursor
        .filter(|_| !day_dedup)
        .and_then(|(_, path)| path)
        .into_iter()
        .collect();
    if implicit_end {
        // Blank-query browsing is newest-first. On a later page the cursor
        // already bounds it, so the query identity does not depend on midnight.
        request.day_to = Some(start_after.as_ref().map_or_else(
            || {
                solstone_core_time::day_key(
                    Timestamp::now()
                        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
                        .date(),
                )
            },
            |anchor| anchor.day.clone(),
        ));
    }
    let incoming_cursor_day = start_after.as_ref().map(|a| a.day.clone());
    if let Some(anchor) = &replay_anchor {
        // Newest first, every row after the cursor is on its day or an older
        // one, so the replay starts at the top of that day. By relevance any
        // earlier rank can be on any day. The date range stays as it is: a
        // range written in the query gives way to one set here.
        start_after = anchor.score_bits.is_none().then(|| ConnectionStartAfter {
            path: char::MAX.to_string(),
            idx: i64::MAX,
            ..anchor.clone()
        });
    }
    let mut locations = BTreeMap::new();
    let mut location_documents = BTreeMap::new();
    let mut filtered_body_documents: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut seen_filtered_body_paths: BTreeSet<String> = BTreeSet::new();
    let may_read_womens_health = crate::body_source::holds_womens_health(snapshot);
    let may_read_locations = snapshot.categories.contains(&AdmittedCategory::Places)
        && matches!(snapshot.scope, ConnectionScope::WholeJournal);
    let mut results = Vec::new();
    let mut owner_links = crate::journal_links::Recordings::default();
    let mut segment_links = SegmentLinkContext::new(journal_root, snapshot);
    let listable_facets = std::cell::LazyCell::new(|| {
        source_facet_ids(journal_root, snapshot, request.facet_id.as_deref())
    });
    let mut screen_text_checks = std::collections::BTreeMap::new();
    let mut response_checks = 0;
    // The owner's coordinates for each hit released. ⚠ These never enter
    // `results`: the wire response carries no path or chunk index.
    let mut targets = Vec::new();
    let mut examined = 0_usize;
    let mut live_dropped = false;
    let mut index_coverage_complete = true;
    let mut speech_transcripts_indexed = true;
    let mut degraded = false;
    let mut relaxed = false;
    let mut raw_more_rows = false;
    let mut found_more_admitted = false;
    let mut anchor: Option<SearchAnchor> = None;
    // Possible-name rows are admitted inside the query, so one this connection
    // may not see never matches, counts, relaxes the query or anchors a cursor.
    let possible_names = ConnectionPossibleNames::new(journal_root, snapshot);
    let mut checker = LiveTranscriptPages::new(Arc::clone(&possible_names), snapshot);
    let speech_lines = Arc::new(std::sync::Mutex::new(
        solstone_core_transcripts::SpeechLineCache::default(),
    ));
    let speech_admission: Option<SpeechLineAdmission> = speaker_filter.as_ref().map(|filter| {
        let root = journal_root.to_path_buf();
        let cache = Arc::clone(&speech_lines);
        let speakers = speakers.clone();
        let filter = filter.clone();
        let admission: SpeechLineAdmission =
            Arc::new(move |path: &str, idx: i64, content: &str| {
                let mut cache = cache
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                cache
                    .resolve_line(&root, path, idx, content, speakers.as_ref(), None)
                    .is_some_and(|line| filter.matches(&line))
            });
        admission
    });
    let mut import_previews = BTreeMap::new();
    let mut sources: Option<BTreeMap<String, String>> = None;
    let mut seen_document_paths: BTreeSet<String> = (!request.query.trim().is_empty())
        .then(|| {
            start_after
                .as_ref()
                .filter(|cursor| cursor.path.ends_with("/document_transcript.md"))
                .map(|cursor| cursor.path.clone())
        })
        .flatten()
        .into_iter()
        .collect();
    let person_filter_owner = request
        .person
        .as_ref()
        .map(|_| crate::people_view::OwnerIdentity::load(journal_root));
    let person_filter = match request.person.as_deref() {
        Some(raw) => {
            if snapshot.categories.contains(&AdmittedCategory::Entities) {
                let scoped_facets: Vec<_> = available_facets(journal_root, snapshot)?
                    .into_iter()
                    .filter(|(id, _, _)| request.facet_id.as_deref().is_none_or(|want| want == id))
                    .map(|(id, dir, _)| (id, dir, String::new()))
                    .collect();
                Some(crate::tools::activities::resolve_literal_entity_filter(
                    journal_root,
                    snapshot,
                    &scoped_facets,
                    raw,
                    true,
                    &mut search_identities,
                )?)
            } else {
                Some(crate::tools::activities::EntityFilter::Literal {
                    target: fold_literal(raw),
                    entity_ids: std::collections::HashSet::new(),
                    folded_names: std::collections::HashSet::new(),
                })
            }
        }
        None => None,
    };
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum SearchSummaryKind {
        Kind(AdmittedCategory),
        Kinds(Vec<AdmittedCategory>),
        UnresolvedConversation,
        UnknownKind,
    }
    #[derive(Default)]
    struct SearchSummaryBucket {
        count: usize,
        days: BTreeSet<String>,
        by_month: BTreeMap<String, usize>,
    }
    let mut activity_records = crate::activity_admit::ActivityRecords::default();
    let mut summary_total: usize = 0;
    let mut summary_undated: usize = 0;
    let mut summary_days: BTreeSet<String> = BTreeSet::new();
    let mut summary_by_month: BTreeMap<String, usize> = BTreeMap::new();
    let mut summary_by_kind: BTreeMap<SearchSummaryKind, SearchSummaryBucket> = BTreeMap::new();
    // A location document can span hundreds of chunks but yields one
    // result per day. Browse it once within the usual examination budget.
    // Day dedup needs the next batch to exclude days already served.
    let browse_places = !day_dedup
        && request.query.trim().is_empty()
        && (request.category == Some(AdmittedCategory::Places)
            || request.content_kinds.as_ref().is_some_and(|kinds| {
                kinds.len() == 1 && kinds.contains(&AdmittedCategory::Places)
            }));
    // A sparse person filter applies to live activity records after SQL
    // admission, so a person last seen weeks ago can sit behind thousands of
    // newer activities. Give it the summary budget: the first batch is the
    // usual one-pass page, later batches are summary-sized. Day grouping must
    // still exclude each newly answered day.
    let browse_person = !day_dedup && request.person.is_some();
    let fallback_declarations = if segment_links.is_none() {
        FacetDeclarationSet::from_journal(journal_root).ok()
    } else {
        None
    };
    // Journal days are the owner's days, so relative dates resolve against
    // the owner's today.
    let reference_date = Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
        .date();
    let mut index_reader = ConnectionIndexReader::new(
        journal_root,
        boundary.clone(),
        Some(possible_names.admission()),
        speech_admission.clone(),
    );
    let max_examined = if request.summary || browse_person {
        MAX_SEARCH_SUMMARY_EXAMINED_ROWS
    } else {
        MAX_SEARCH_EXAMINED_ROWS
    };
    while (request.summary || !found_more_admitted)
        && examined < max_examined
        && replayed < MAX_SEARCH_SUMMARY_EXAMINED_ROWS
    {
        // One query reads each activity day file once.
        let day_files = crate::body_source::ActivityDayFiles::default();
        // Summary mode scans in larger batches with a single lookahead row so
        // exact boundary counts are not misreported as lower bounds.
        // Non-summary mode likewise keeps a single lookahead row past each
        // batch (and on short first pages processes `limit + 1` rows in one
        // query) so probing for a live-admitted next page costs no extra SQL
        // round-trip on common queries and exact boundaries stay exact.
        let (batch, process_limit) = if request.summary {
            let process_limit = (max_examined - examined).min(SEARCH_SUMMARY_BATCH_SIZE);
            (process_limit + 1, process_limit)
        } else if browse_person {
            let step = if examined == 0 {
                MAX_SEARCH_EXAMINED_ROWS
            } else {
                SEARCH_SUMMARY_BATCH_SIZE
            };
            let process_limit = (max_examined - examined).min(step);
            (process_limit + 1, process_limit)
        } else if browse_places {
            let remaining = max_examined - examined;
            (remaining + 1, remaining)
        } else {
            let remaining = (max_examined - examined).min(100 - examined % 100);
            let short = start_after.is_none()
                && replay_anchor.is_none()
                && examined == 0
                && !request.query.trim().is_empty()
                && request.limit + 1 < remaining;
            let process_limit = if short {
                (request.limit + 1).min(max_examined - examined)
            } else {
                remaining
            };
            (process_limit + 1, process_limit)
        };
        let response = index_reader
            .search_connection(
                &ConnectionSearchRequest {
                    query: resolution.effective_query.clone(),
                    limit: batch,
                    start_after: start_after.clone(),
                    activity_records_only: request.person.is_some(),
                    day: request.day.clone(),
                    day_from: request.day_from.clone(),
                    day_to: request.day_to.clone(),
                    // A hosted agent sends a sentence as often as keywords. When every
                    // word must match and none does, the index retries on the content
                    // words; `relaxed` tells the agent the hits match only some of them.
                    relax: true,
                    collapse_segments: request.dedup.collapse_segments(),
                    calendar_version: request.calendar_version,
                    calendar_changed_to: request.calendar_changed_to.clone(),
                    exclude_days: seen_days.iter().cloned().collect(),
                    ..ConnectionSearchRequest::default()
                },
                reference_date,
                crate::body_source::body_entry_admission(journal_root, snapshot, day_files.clone()),
            )
            .map_err(index_error)?;
        index_coverage_complete &= response.coverage_complete;
        speech_transcripts_indexed &= response.speech_transcripts_indexed;
        degraded |= response.degraded.is_some();
        relaxed |= response.relaxed;
        let batch_len = response.results.len();
        if batch_len == 0 {
            raw_more_rows = false;
            break;
        }
        let batch_order = response.order;
        let batch_query = response.cleaned_query.clone();
        let batch_retry = response.retry;
        let batch_covered = response.coverage_complete;
        let mut processed = 0;
        for hit in response.results.into_iter().take(process_limit) {
            let probing_more = !request.summary && results.len() >= request.limit;
            processed += 1;
            let replaying = replay_anchor.as_ref().is_some_and(|anchor| {
                !solstone_core_indexer_query::connection_hit_ranks_after(
                    anchor,
                    hit.score,
                    &hit.metadata.day,
                    &hit.metadata.path,
                    hit.metadata.idx,
                )
            });
            if replaying {
                replayed += 1;
            } else {
                replay_anchor = None;
                examined += 1;
            }
            let hit_score_bits = (batch_order == solstone_core_indexer_query::Order::Relevance)
                .then(|| hit.score.to_bits());
            start_after = Some(ConnectionStartAfter {
                day: hit.metadata.day.clone(),
                path: hit.metadata.path.clone(),
                idx: hit.metadata.idx,
                score_bits: hit_score_bits,
            });
            let dedup_day = (day_dedup && solstone_core_journal_io::is_day_key(&hit.metadata.day))
                .then(|| hit.metadata.day.clone());
            if dedup_day
                .as_ref()
                .is_some_and(|day| seen_days.contains(day))
                || (replaying && dedup_day.is_none())
            {
                continue;
            }
            // Where the next page resumes. `resolve_search_cursor` checks the
            // row again, so one skipped above, which has no activity proof, or
            // one whose live classification is refused below never becomes it.
            let anchors = !probing_more && !replaying;
            let previous_anchor = if anchors {
                anchor.replace(SearchAnchor {
                    day: hit.metadata.day.clone(),
                    stream: hit.metadata.stream.clone(),
                    path: hit.metadata.path.clone(),
                    idx: hit.metadata.idx,
                    row_id: hit.row_id,
                    score_bits: hit_score_bits,
                    content_fingerprint: digest(&hit.text),
                    activity_proof: None,
                    omit_cursor: false,
                })
            } else {
                None
            };
            if location_file_day(&hit.metadata.path).is_some()
                && seen_location_paths.contains(&hit.metadata.path)
            {
                continue;
            }
            if !may_read_womens_health
                && body_file_day(&hit.metadata.path).is_some()
                && seen_filtered_body_paths.contains(&hit.metadata.path)
            {
                continue;
            }
            let topic = if topic_segment(&hit.metadata.path).is_some() {
                let Some(document) =
                    TopicDocument::read(journal_root, &hit.metadata.path).filter(|doc| {
                        boundary.allows_topic(doc)
                            && doc.matches_chunk(&hit.metadata.path, hit.metadata.idx, &hit.text)
                    })
                else {
                    live_dropped |= !probing_more;
                    continue;
                };
                Some(document)
            } else {
                None
            };
            let classification = segment_links
                .as_ref()
                .map(SegmentLinkContext::declarations)
                .or(fallback_declarations.as_ref())
                .map(|declarations| {
                    classify_source(
                        journal_root,
                        &hit.metadata.path,
                        Some(&hit.metadata.stream),
                        declarations,
                    )
                });
            let Some(classification) = classification.filter(|classification| {
                if topic.is_some() {
                    boundary.allows_scope(classification)
                } else {
                    boundary.allows_classification(journal_root, classification)
                }
            }) else {
                live_dropped |= !probing_more;
                if anchors {
                    anchor = previous_anchor;
                }
                continue;
            };
            let (served_text, activity_proof, hidden, record, record_identity) =
                match admit_activity_with_reader(
                    &mut index_reader,
                    journal_root,
                    &hit.metadata.path,
                    hit.metadata.idx,
                    hit.row_id,
                    Some(&hit.text),
                    None,
                    false,
                    None,
                    MAX_INDEXED_ENTRY_BYTES,
                    &mut activity_records,
                ) {
                    Ok(ActivityAdmit::NotActivity(text)) => (text, None, None, None, None),
                    Ok(ActivityAdmit::Admitted(admitted)) => (
                        admitted.text,
                        Some(admitted.proof),
                        Some(admitted.hidden),
                        Some(admitted.record),
                        Some(admitted.record_identity),
                    ),
                    Ok(ActivityAdmit::Withheld { cursor_proof }) => {
                        if !probing_more && let Some(anchor) = anchor.as_mut() {
                            match cursor_proof {
                                Some(proof) => anchor.activity_proof = Some(proof),
                                None => anchor.omit_cursor = true,
                            }
                        }
                        live_dropped |= !probing_more;
                        continue;
                    }
                    Err(error) => return Err(index_error(error)),
                };
            if !probing_more && let Some(anchor) = anchor.as_mut() {
                anchor.activity_proof = activity_proof.clone();
            }
            // A body record's entry reads as its composed record does for this
            // connection, a group's hide included.
            let hidden = if record
                .as_ref()
                .is_some_and(solstone_core_facets::is_body_record)
            {
                let Some(face) = crate::body_source::body_entry_face(
                    journal_root,
                    snapshot,
                    &day_files,
                    &hit.metadata.path,
                    hit.metadata.idx,
                ) else {
                    live_dropped |= !probing_more;
                    continue;
                };
                Some(face.hidden)
            } else {
                hidden
            };
            // A hidden activity is never returned: indexing leaves its entry
            // out, and this drops one a body group hides through another
            // member, or one indexed before that.
            if hidden == Some(true) {
                continue;
            }
            // A possible name serves its label and the words it labels, which
            // the segment's transcript grant (this row's own classification)
            // lets this connection read.
            let is_possible_name = is_possible_names_path(&hit.metadata.path);
            let is_speech_line =
                solstone_core_format::content::is_audio_transcript_path(&hit.metadata.path);
            let mut resolved_speech: Option<solstone_core_transcripts::ResolvedSpeechLine> = None;
            let mut served_text = if is_possible_name {
                let Some(entry) =
                    possible_names.indexed(&hit.metadata.path, hit.metadata.idx, &hit.text)
                else {
                    live_dropped |= !probing_more;
                    continue;
                };
                crate::possible_names::matched_text(&entry)
            } else if is_speech_line {
                let segment_dir = speech_segment_dir(journal_root, &hit.metadata.path);
                let line_possible_names = segment_dir
                    .as_deref()
                    .and_then(|dir| possible_names.labels(dir));
                let Some(resolved) = speech_lines
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .resolve_line(
                        journal_root,
                        &hit.metadata.path,
                        hit.metadata.idx,
                        &served_text,
                        checker.speakers(journal_root),
                        line_possible_names.as_ref(),
                    )
                else {
                    live_dropped |= !probing_more;
                    continue;
                };
                if speaker_filter
                    .as_ref()
                    .is_some_and(|filter| !filter.matches(&resolved))
                {
                    live_dropped |= !probing_more;
                    continue;
                }
                let text = resolved.text.clone();
                resolved_speech = Some(resolved);
                text
            } else {
                served_text
            };
            if !may_read_womens_health {
                if let Some(day) = body_file_day(&hit.metadata.path) {
                    let filtered = filtered_body_documents
                        .entry(day.to_owned())
                        .or_insert_with(|| {
                            solstone_core_location::body_day::render_day_document_for_agent(
                                journal_root,
                                day,
                                false,
                            )
                        })
                        .clone();
                    let Some(filtered) = filtered else {
                        live_dropped |= !probing_more;
                        continue;
                    };
                    if !filtered_text_matches_query(
                        &filtered,
                        &batch_query,
                        batch_retry,
                        batch_covered,
                    ) {
                        live_dropped |= !probing_more;
                        continue;
                    }
                    served_text = filtered;
                } else if solstone_core_format::content::body_material::is_body_import_summary(
                    journal_root,
                    &hit.metadata.path,
                ) {
                    let filtered =
                        solstone_core_format::content::body_records::filter_womens_health_summary(
                            &served_text,
                        );
                    if filtered.trim().is_empty()
                        || !filtered_text_matches_query(
                            &filtered,
                            &batch_query,
                            batch_retry,
                            batch_covered,
                        )
                    {
                        live_dropped |= !probing_more;
                        continue;
                    }
                    served_text = filtered;
                }
            }
            let photo = crate::photo_picture::is_photo_description(&hit.metadata.path);
            let category: Option<AdmittedCategory> = if let Some(doc) = &topic {
                doc.kinds
                    .as_ref()
                    .filter(|kinds| kinds.len() == 1)
                    .and_then(|kinds| kinds.first().copied())
            } else {
                let Some(found) = solstone_core_format::content::kinds::agent_indexed_permission(
                    Some(journal_root),
                    &hit.metadata.path,
                ) else {
                    live_dropped |= !probing_more;
                    continue;
                };
                Some(found)
            };
            let is_document = category == Some(AdmittedCategory::Documents)
                && hit.metadata.path.ends_with("/document_transcript.md");
            let has_kind_filter = request.content_kinds.is_some() || request.category.is_some();
            if request.query.trim().is_empty()
                && ((is_document && hit.metadata.idx != 0)
                    || (has_kind_filter
                        && if let Some(doc) = &topic {
                            !doc.matches_kind_filter(true, |kind| {
                                boundary.selects_kind(kind)
                                    && !matches!(
                                        kind,
                                        AdmittedCategory::Notes | AdmittedCategory::Photos
                                    )
                            })
                        } else {
                            match category {
                                Some(AdmittedCategory::Photos) => !photo || hit.metadata.idx != 0,
                                Some(AdmittedCategory::Notes) => hit.metadata.idx != 0,
                                _ => false,
                            }
                        }))
            {
                continue;
            }
            if is_document && seen_document_paths.contains(&hit.metadata.path) {
                continue;
            }
            if !matches_find_filters(
                &request,
                record.as_ref(),
                category,
                topic.as_ref(),
                person_filter.as_ref(),
                person_filter_owner.as_ref(),
            ) {
                continue;
            }
            let mut activity_source = None;
            if filtered
                && let (Some(record), Some(id), Some((facet, day))) = (
                    &record,
                    record_identity.as_deref(),
                    crate::body_source::activity_file_place(&hit.metadata.path),
                )
            {
                let Some(seen) =
                    crate::may_see::activity_at(journal_root, snapshot, &facet, &day, id, None)
                else {
                    continue;
                };
                let shown = match &seen.record {
                    crate::may_see::SeenRecord::Activity(row)
                    | crate::may_see::SeenRecord::Body(row) => row,
                };
                if shown != record {
                    live_dropped |= !probing_more;
                    continue;
                }
                if !request.summary && !request.compact && !replaying && !probing_more {
                    activity_source = Some(activity_reference(
                        principal,
                        snapshot,
                        ActivityReference {
                            facet_id: seen.place.facet_id,
                            facet_dir: seen.place.facet_dir,
                            day,
                            record_identity: id.to_owned(),
                            file_digest: seen.file_digest,
                            unit_index: None,
                            source_binding: None,
                        },
                    )?);
                }
            }
            let mut location_full_text = None;
            if category == Some(AdmittedCategory::Places)
                && let Some(day) = location_file_day(&hit.metadata.path)
            {
                let live = location_documents
                    .entry(day.to_owned())
                    .or_insert_with(|| current_location_document(journal_root, day));
                let Some(full_text) = verified_markdown_document(
                    journal_root,
                    &hit.metadata.path,
                    hit.metadata.idx,
                    &served_text,
                )
                .filter(|text| {
                    live.as_ref()
                        .is_none_or(|current| current.as_deref() == Some(text))
                }) else {
                    live_dropped |= !probing_more;
                    continue;
                };
                location_full_text = Some(full_text);
            }
            if let Some(place) = &request.place {
                if !may_read_locations {
                    continue;
                }
                let place = fold_literal(place);
                let matched = if category == Some(AdmittedCategory::Places) {
                    fold_literal(&served_text).contains(&place)
                } else {
                    record
                        .as_ref()
                        .and_then(|record| {
                            let span = solstone_core_facets::activity_span(record)?;
                            let stream = record.get("stream").and_then(Value::as_str);
                            locations
                                .entry(hit.metadata.day.clone())
                                .or_insert_with(|| {
                                    crate::tools::week::activity_locations(
                                        journal_root,
                                        &hit.metadata.day,
                                    )
                                })
                                .as_ref()
                                .and_then(|(store, day)| {
                                    solstone_core_location::location_beside(
                                        day, store, span, stream,
                                    )
                                })
                        })
                        .is_some_and(|location| fold_literal(&location.words).contains(&place))
                };
                if !matched {
                    continue;
                }
            }
            let memory_origin = if hit.metadata.stream.starts_with("agent-memory-") {
                let Some(origin) =
                    memory_hit_origin(journal_root, &hit.metadata.path, &hit.metadata.stream)
                else {
                    live_dropped |= !probing_more;
                    continue;
                };
                Some(origin)
            } else {
                None
            };

            let is_screen_text =
                solstone_core_format::content::screen_text::is_screen_text_path(&hit.metadata.path);
            let (source_digest, byte_offset) = if is_screen_text {
                let Some(sha256) = hit.metadata.source_digest.clone() else {
                    live_dropped |= !probing_more;
                    continue;
                };
                (Some(sha256), Some(0))
            } else {
                (None, None)
            };

            let imported = photo || is_document;
            let preview = if imported
                && !request.summary
                && !request.compact
                && !replaying
                && !probing_more
            {
                let content = import_preview_content(&served_text);
                if !photo && !content.is_empty() {
                    Some(content.chars().take(MAX_SNIPPET_CHARS).collect::<String>())
                } else {
                    import_previews
                        .entry(hit.metadata.path.clone())
                        .or_insert_with(|| {
                            if photo
                                && let Some(full_text) = verified_markdown_document(
                                    journal_root,
                                    &hit.metadata.path,
                                    hit.metadata.idx,
                                    &served_text,
                                )
                            {
                                match crate::photo_picture::photo_preview_from_document(
                                    &full_text,
                                    MAX_SNIPPET_CHARS,
                                ) {
                                    crate::photo_picture::PhotoDocumentPreview::Description(
                                        text,
                                    ) => {
                                        return Some(text);
                                    }
                                    crate::photo_picture::PhotoDocumentPreview::Empty => {
                                        return None;
                                    }
                                    crate::photo_picture::PhotoDocumentPreview::Unstructured => {}
                                }
                            }
                            match read_indexed_path_entries(
                                journal_root,
                                &boundary,
                                &hit.metadata.path,
                                MAX_IMPORT_PREVIEW_ENTRIES,
                                MAX_INDEXED_ENTRY_BYTES,
                            ) {
                                Ok(indexed)
                                    if indexed
                                        .entries
                                        .iter()
                                        .any(|entry| entry == &served_text) =>
                                {
                                    import_preview(&indexed.entries, photo)
                                }
                                Ok(_) => None,
                                Err(_) => {
                                    degraded = true;
                                    None
                                }
                            }
                        })
                        .clone()
                }
            } else {
                None
            };

            #[cfg(feature = "test-hooks")]
            if !probing_more {
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::Before,
                );
            }
            let allowed = crate::source_release::check_indexed_source_release(
                journal_root,
                &hit.metadata.path,
            );
            let mut single_subject = [LinkSubject {
                path: &hit.metadata.path,
                idx: hit.metadata.idx,
                text: &served_text,
                segments: Vec::new(),
                more_segments: false,
                activity_record: record.as_ref(),
            }];
            if allowed
                && !is_screen_text
                && !request.summary
                && !request.compact
                && !replaying
                && !probing_more
                && let Some(ctx) = segment_links.as_mut()
            {
                issue_segment_links_with_context(
                    journal_root,
                    principal,
                    snapshot,
                    &mut single_subject,
                    3,
                    30,
                    &mut response_checks,
                    &mut checker,
                    ctx,
                    &mut owner_links,
                );
            }
            #[cfg(feature = "test-hooks")]
            if !probing_more {
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::After,
                );
            }

            if !allowed
                || topic.as_ref().is_some_and(|doc| {
                    TopicDocument::read(journal_root, &hit.metadata.path).as_ref() != Some(doc)
                })
                || source_digest.as_deref().is_some_and(|digest| {
                    !*screen_text_checks
                        .entry((hit.metadata.path.clone(), digest.to_owned()))
                        .or_insert_with(|| {
                            screen_text_identity_current(journal_root, &hit.metadata.path, digest)
                        })
                })
            {
                live_dropped |= !probing_more;
                continue;
            }

            let live_experience =
                if crate::experiences::parse_experience_path(&hit.metadata.path).is_some() {
                    let Some(found) = crate::experiences::live_experience_for_indexed_hit(
                        journal_root,
                        snapshot,
                        &hit.metadata.path,
                        hit.metadata.idx,
                    ) else {
                        live_dropped |= !probing_more;
                        continue;
                    };
                    // A place name may be all that matched. The agent may read this
                    // Experience, and its answer leaves the places out without `Places`.
                    Some(found)
                } else {
                    None
                };

            if probing_more {
                found_more_admitted = true;
                break;
            }
            if let Some(day) = dedup_day {
                seen_days.insert(day);
            }
            if replaying {
                continue;
            }
            targets.push(format!("{}#{}", hit.metadata.path, hit.metadata.idx));
            let hit_kind = if record.as_ref().is_some_and(|record| {
                solstone_core_facets::is_body_record(record)
                    || solstone_core_format::content::is_strava_reading(record)
            }) {
                Some(AdmittedCategory::Body)
            } else {
                category
            };
            if is_document {
                seen_document_paths.insert(hit.metadata.path.clone());
            }
            if location_file_day(&hit.metadata.path).is_some() {
                seen_location_paths.insert(hit.metadata.path.clone());
            }
            if !may_read_womens_health && body_file_day(&hit.metadata.path).is_some() {
                seen_filtered_body_paths.insert(hit.metadata.path.clone());
            }
            if request.summary {
                let summary_kind = if let Some(doc) = &topic {
                    match &doc.kinds {
                        Some(kinds) if kinds.len() == 1 => {
                            SearchSummaryKind::Kind(*kinds.first().expect("one kind"))
                        }
                        Some(kinds) => SearchSummaryKind::Kinds(kinds.iter().copied().collect()),
                        None => SearchSummaryKind::UnknownKind,
                    }
                } else if solstone_core_format::content::conversation::unresolved_markdown(
                    &hit.metadata.path,
                ) {
                    SearchSummaryKind::UnresolvedConversation
                } else {
                    SearchSummaryKind::Kind(hit_kind.expect("non-topic hit has kind"))
                };
                let hit_day = live_experience
                    .as_ref()
                    .map(|(exp_rec, ..)| exp_rec.anchor_day.as_str())
                    .unwrap_or(hit.metadata.day.as_str());
                summary_total += 1;
                let bucket = summary_by_kind.entry(summary_kind).or_default();
                bucket.count += 1;
                if solstone_core_journal_io::is_day_key(hit_day) {
                    let month = format!("{}-{}", &hit_day[0..4], &hit_day[4..6]);
                    summary_days.insert(hit_day.to_owned());
                    *summary_by_month.entry(month.clone()).or_insert(0) += 1;
                    bucket.days.insert(hit_day.to_owned());
                    *bucket.by_month.entry(month).or_insert(0) += 1;
                } else {
                    summary_undated += 1;
                }
                continue;
            }
            // A sibling can take the same row number after an edit.
            let source_digest = if hit.metadata.path.ends_with("/transaction_rows.jsonl") {
                let Some(row) = solstone_core_indexer_store::scan::read_transaction_row(
                    journal_root,
                    &hit.metadata.path,
                    hit.metadata.idx,
                    &hit.text,
                    &|_, _| None,
                ) else {
                    live_dropped |= !probing_more;
                    continue;
                };
                Some(row.fingerprint)
            } else {
                source_digest
            };
            let hit_activity_id = record_identity.clone();
            let reference =
                if let Some((ref exp_rec, ref facet_id, ref facet_dir, _)) = live_experience {
                    codec()
                        .mint(
                            principal.connection,
                            snapshot.generation,
                            ReferenceTarget::Experience(ExperienceReference {
                                facet_id: facet_id.clone(),
                                facet_dir: facet_dir.clone(),
                                anchor_day: exp_rec.anchor_day.clone(),
                                experience_id: exp_rec.id.clone(),
                            }),
                        )
                        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
                } else {
                    codec()
                        .mint(
                            principal.connection,
                            snapshot.generation,
                            ReferenceTarget::Entry(EntryReference {
                                day: hit.metadata.day.clone(),
                                stream: hit.metadata.stream.clone(),
                                path: hit.metadata.path.clone(),
                                idx: hit.metadata.idx,
                                row_id: hit.row_id,
                                activity_proof,
                                record_identity,
                                markdown_fingerprint: (!is_screen_text
                                    && hit.metadata.path.ends_with(".md"))
                                .then(|| digest(&hit.text)),
                                source_digest,
                                byte_offset,
                            }),
                        )
                        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
                };
            let mut value = if let Some((ref exp_rec, _, _, ref facet_title)) = live_experience {
                if request.compact {
                    json!({
                        "title": exp_rec.title,
                        "date": exp_rec.anchor_day,
                        "reference": reference,
                        "experience_id": exp_rec.id,
                        "facet": facet_title,
                    })
                } else {
                    let summary_text = if !exp_rec.summary.trim().is_empty() {
                        exp_rec.summary.as_str()
                    } else {
                        exp_rec.title.as_str()
                    };
                    json!({
                        "title": exp_rec.title,
                        "date": exp_rec.anchor_day,
                        "snippet": snippet(summary_text),
                        "reference": reference,
                        "experience_id": exp_rec.id,
                        "facet": facet_title,
                        "derived": true,
                    })
                }
            } else if request.compact {
                json!({
                    "title": entry_title(&hit.metadata.day),
                    "date": hit.metadata.day,
                    "reference": reference,
                })
            } else {
                json!({
                    "title": entry_title(&hit.metadata.day),
                    "date": hit.metadata.day,
                    "snippet": if is_screen_text {
                        screen_text_snippet(&served_text)
                    } else if imported {
                        snippet(preview.as_deref().unwrap_or_default())
                    } else if request.query.trim().is_empty()
                        && request.place.is_none()
                        && let Some(full_text) = location_full_text.as_deref()
                    {
                        snippet(&crate::places_view::search_day_places_snippet(
                            full_text,
                            MAX_SNIPPET_CHARS,
                        ))
                    } else {
                        snippet(&served_text)
                    },
                    "reference": reference,
                })
            };
            if live_experience.is_none() && category != Some(AdmittedCategory::Calendar) {
                owner_links.entry(
                    journal_root,
                    &mut value,
                    &hit.metadata.path,
                    hit_activity_id.as_deref(),
                );
            }
            if category == Some(AdmittedCategory::Calendar)
                && value.get("link").is_none()
                && solstone_core_journal_io::is_day_key(&hit.metadata.day)
            {
                crate::journal_links::attach(
                    journal_root,
                    &mut value,
                    solstone_core_journal_link::Place::Day {
                        day: hit.metadata.day.clone(),
                    },
                );
            }
            if let Some(doc) = &topic {
                insert_topic_kinds(&mut value, doc);
            } else {
                insert_indexed_kind(
                    &mut value,
                    &hit.metadata.path,
                    hit_kind.expect("non-topic hit has kind"),
                );
            }
            if (!request.compact || memory_origin.is_some())
                && let Some(stream) =
                    indexed_hit_stream(&hit.metadata.stream, &hit.metadata.path, record.as_ref())
            {
                let labels = sources.get_or_insert_with(|| source_labels(journal_root));
                value["source"] = json!(source_label(labels, stream));
            }
            if let Some(reference) = activity_source {
                value["activity_reference"] = json!(reference);
            }
            if let Some(record) = &record {
                if request.activity.is_some() || request.content_kinds.is_some() {
                    value["title"] = json!(crate::tools::activities::activity_title(record));
                }
            } else if imported || category == Some(AdmittedCategory::Notes) {
                let title = if category == Some(AdmittedCategory::Notes) {
                    note_title(&served_text)
                } else {
                    material_title(&served_text)
                };
                if let Some(title) = title {
                    value["title"] = json!(title);
                }
                if let Some(preview) = preview {
                    value["description"] = json!(preview);
                }
                if value.get("link").is_none()
                    && solstone_core_journal_io::is_day_key(&hit.metadata.day)
                {
                    crate::journal_links::attach(
                        journal_root,
                        &mut value,
                        solstone_core_journal_link::Place::Day {
                            day: hit.metadata.day.clone(),
                        },
                    );
                }
            }
            if photo {
                let clock =
                    crate::photo_picture::photo_clock_info(journal_root, &hit.metadata.path);
                if let Some(time) = clock.time {
                    value["time"] = Value::String(time);
                }
                if let Some(time_source) = clock.time_source {
                    value["time_source"] = Value::String(time_source.to_owned());
                }
            }
            if is_possible_name {
                // Tentative: the journal's guess at who or what was meant.
                value["possible_name"] = Value::Bool(true);
            }
            if let Some(speech) = &resolved_speech {
                if let Some(candidate) = &speech.speaker_candidate {
                    value["speaker_candidate"] = json!({"state":"maybe","name":candidate});
                }
                if let Some(time) = &speech.time {
                    value["time"] = Value::String(time.clone());
                }
                if let Some(speaker) = &speech.speaker {
                    value["speaker"] = Value::String(speaker.clone());
                }
                if speech.untimed {
                    value["untimed"] = Value::Bool(true);
                }
            }
            if let Some(offset_ms) = hit.metadata.group_offset_ms {
                let segment = solstone_core_format::content::screen_text::screen_text_segment(
                    &hit.metadata.path,
                );
                if let Some(segment) = segment {
                    value["segment"] = Value::String(segment.to_owned());
                }
                value["minute"] = Value::String(
                    solstone_core_format::content::screen_text::screen_text_minute(offset_ms),
                );
                // When it was on screen, on the recording device's clock: the
                // offset alone reads as midnight for a screenshot.
                if let Some(time) = segment.and_then(|segment| {
                    solstone_core_format::content::screen_text::screen_text_clock(
                        segment, offset_ms,
                    )
                }) {
                    value["time"] = Value::String(time);
                }
            }
            if !request.compact {
                let is_story_activity = record
                    .as_ref()
                    .and_then(|r| r.get("story"))
                    .and_then(|s| s.get("body"))
                    .and_then(Value::as_str)
                    .is_some_and(|b| !b.trim().is_empty());
                let is_weekly_reflection = hit.metadata.path.starts_with("reflections/weekly/")
                    && hit.metadata.path.ends_with(".md");
                if is_story_activity || is_weekly_reflection {
                    value["derived"] = Value::Bool(true);
                }
                if let Some(hidden) = hidden {
                    value["hidden"] = Value::Bool(hidden);
                }
            }
            if let Some(origin) = memory_origin {
                value["origin"] = public_memory_origin(&origin);
            }
            let is_facet_attached_kind = |cat: AdmittedCategory| {
                matches!(
                    cat,
                    AdmittedCategory::Photos
                        | AdmittedCategory::Documents
                        | AdmittedCategory::Notes
                        | AdmittedCategory::Transcripts
                        | AdmittedCategory::ScreenText
                        | AdmittedCategory::Screenshots
                )
            };
            let attaches_source_facets = if let Some(doc) = &topic {
                doc.kinds
                    .as_ref()
                    .is_some_and(|kinds| kinds.iter().copied().any(is_facet_attached_kind))
            } else {
                category.is_some_and(is_facet_attached_kind)
            };
            if attaches_source_facets {
                attach_source_facets(&mut value, classification.facet_ids, &listable_facets);
            }
            // A calendar result says whether it is the latest version of the
            // event or a change recorded on its date, and when it was recorded.
            if let Some(calendar) = &hit.metadata.calendar {
                value["calendar"] = json!(calendar);
            }
            if !single_subject[0].segments.is_empty() {
                value["segments"] = Value::Array(std::mem::take(&mut single_subject[0].segments));
            }
            if single_subject[0].more_segments {
                value["more_segments"] = Value::Bool(true);
            }
            results.push(value);
        }
        raw_more_rows = processed < batch_len;
        if found_more_admitted || !raw_more_rows {
            break;
        }
    }
    let transcript_index_note = if speech_transcripts_indexed {
        "search reads spoken transcript lines when transcripts are allowed. use get_transcript on a result's segment for surrounding context before quoting anyone."
    } else {
        "spoken transcripts aren't indexed yet. when transcripts are allowed, use get_transcript on a result's segment to read conversations word for word."
    };
    if request.summary {
        let hit_examination_cap = examined >= max_examined && raw_more_rows;
        let live_examination_complete = !hit_examination_cap && !live_dropped;
        let complete = index_coverage_complete && live_examination_complete && !degraded;
        let summary_kind_rank = |kind: &SearchSummaryKind| -> u8 {
            match kind {
                SearchSummaryKind::Kind(_) => 0,
                SearchSummaryKind::Kinds(_) => 1,
                SearchSummaryKind::UnresolvedConversation => 2,
                SearchSummaryKind::UnknownKind => 3,
            }
        };
        let compare_summary_kind =
            |a: &SearchSummaryKind, b: &SearchSummaryKind| -> std::cmp::Ordering {
                summary_kind_rank(a)
                    .cmp(&summary_kind_rank(b))
                    .then_with(|| match (a, b) {
                        (SearchSummaryKind::Kind(left), SearchSummaryKind::Kind(right)) => {
                            left.as_str().cmp(right.as_str())
                        }
                        (SearchSummaryKind::Kinds(left), SearchSummaryKind::Kinds(right)) => left
                            .iter()
                            .map(|kind| kind.as_str())
                            .cmp(right.iter().map(|kind| kind.as_str())),
                        _ => std::cmp::Ordering::Equal,
                    })
            };
        let mut kind_rows: Vec<(SearchSummaryKind, SearchSummaryBucket)> =
            summary_by_kind.into_iter().collect();
        kind_rows.sort_by(|(a_kind, a), (b_kind, b)| {
            Reverse(a.count)
                .cmp(&Reverse(b.count))
                .then_with(|| compare_summary_kind(a_kind, b_kind))
        });
        let by_kind_json: Vec<Value> = kind_rows
            .into_iter()
            .map(|(kind, bucket)| {
                let mut obj = Map::new();
                match kind {
                    SearchSummaryKind::Kind(cat) => {
                        obj.insert("kind".to_owned(), json!(cat.as_str()));
                    }
                    SearchSummaryKind::Kinds(cats) => {
                        obj.insert(
                            "kinds".to_owned(),
                            json!(cats.iter().map(|cat| cat.as_str()).collect::<Vec<_>>()),
                        );
                    }
                    SearchSummaryKind::UnresolvedConversation => {
                        obj.insert("conversation_state".to_owned(), json!("unresolved"));
                    }
                    SearchSummaryKind::UnknownKind => {
                        obj.insert("kind_state".to_owned(), json!("unknown"));
                    }
                }
                obj.insert("count".to_owned(), json!(bucket.count));
                obj.insert("days".to_owned(), json!(bucket.days.len()));
                if let Some(first_day) = bucket.days.first() {
                    obj.insert("first_day".to_owned(), json!(first_day));
                }
                if let Some(last_day) = bucket.days.last() {
                    obj.insert("last_day".to_owned(), json!(last_day));
                }
                if !bucket.by_month.is_empty() {
                    obj.insert("by_month".to_owned(), json!(bucket.by_month));
                }
                Value::Object(obj)
            })
            .collect();
        let mut response_val = json!({
            "summary": true,
            "total_matches": summary_total,
            "total_days": summary_days.len(),
            "by_month": summary_by_month,
            "by_kind": by_kind_json,
            "coverage": {
                "index_classification_complete": index_coverage_complete,
                "live_examination_complete": live_examination_complete,
                "transcript_index": transcript_index_note,
            },
            "degraded": degraded,
            "relaxed": relaxed,
        });
        if let Some(first_day) = summary_days.first() {
            response_val["first_day"] = json!(first_day);
        }
        if let Some(last_day) = summary_days.last() {
            response_val["last_day"] = json!(last_day);
        }
        if summary_undated > 0 {
            response_val["undated_count"] = json!(summary_undated);
        }
        if !complete {
            response_val["count_is_lower_bound"] = Value::Bool(true);
        }
        if !matches!(boundary.scope(), ConnectionScope::WholeJournal) {
            response_val["coverage"]["outside_facets"] = json!(SEARCH_OUTSIDE_FACETS);
        }
        if resolution.status == EntityResolutionStatus::Incomplete {
            response_val["entity_context_incomplete"] = Value::Bool(true);
        }
        let body_withheld = request.content_kinds.is_none()
            && search_withheld_body(journal_root, snapshot, &boundary, &resolution, &request)?;
        if body_withheld {
            response_val["body_note"] = json!(crate::body_source::BODY_NOT_GRANTED);
        }
        let mut prepared =
            Prepared::new(response_val, summary_total, targets).served_as_is(&["query"]);
        if summary_total == 0 && body_withheld {
            prepared = prepared.when_empty(crate::body_source::BODY_NOT_GRANTED);
        } else if summary_total == 0 && resolution.status != EntityResolutionStatus::Incomplete {
            prepared = prepared.when_empty(if !complete {
                SEARCH_EMPTY_INCOMPLETE
            } else if speech_transcripts_indexed {
                SEARCH_EMPTY
            } else {
                SEARCH_EMPTY_UNINDEXED_SPEECH
            });
        }
        return Ok(prepared);
    }
    let hit_examination_cap = !found_more_admitted && examined >= max_examined && raw_more_rows;
    // Replay stopped short of the cursor: another page would only replay again.
    let replay_capped = replay_anchor.is_some() && replayed >= MAX_SEARCH_SUMMARY_EXAMINED_ROWS;
    let anchor_day = anchor.as_ref().map(|a| a.day.clone());
    let next_cursor = anchor
        .filter(|anchor| !anchor.omit_cursor && !replay_capped)
        .filter(|_| found_more_admitted || hit_examination_cap)
        .map(|anchor| {
            let emitted_location_path = seen_location_paths
                .contains(&anchor.path)
                .then(|| anchor.path.clone());
            codec().mint(
                principal.connection,
                snapshot.generation,
                ReferenceTarget::Cursor(CursorReference {
                    query_hash,
                    categories: boundary
                        .categories()
                        .iter()
                        .map(category_token)
                        .map(str::to_owned)
                        .collect(),
                    scope_ids: scope_ids(boundary.scope()),
                    whole_journal: matches!(boundary.scope(), ConnectionScope::WholeJournal),
                    day: anchor.day,
                    stream: anchor.stream,
                    path: anchor.path,
                    idx: anchor.idx,
                    row_id: anchor.row_id,
                    score_bits: anchor.score_bits,
                    content_fingerprint: anchor.content_fingerprint,
                    activity_proof: anchor.activity_proof,
                    emitted_location_path,
                }),
            )
        })
        .transpose()
        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?;
    let live_examination_complete = !hit_examination_cap
        && !replay_capped
        && !(live_dropped && results.len() < request.limit)
        && !(found_more_admitted && next_cursor.is_none());
    let pure_photo_browse =
        request.query.trim().is_empty()
            && (request.content_kinds.as_ref().is_some_and(|kinds| {
                kinds.len() == 1 && kinds.contains(&AdmittedCategory::Photos)
            }) || request.category == Some(AdmittedCategory::Photos));
    if pure_photo_browse && results.len() > 1 && results.len() == targets.len() {
        let trailing_split_day = if next_cursor.is_some() {
            anchor_day.as_deref()
        } else {
            None
        };
        let leading_split_day = incoming_cursor_day.as_deref();
        let mut paired: Vec<(Value, String)> = results.into_iter().zip(targets).collect();
        let mut start = 0;
        while start < paired.len() {
            let run_day = paired[start]
                .0
                .get("date")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let mut end = start + 1;
            while end < paired.len()
                && paired[end].0.get("date").and_then(Value::as_str) == Some(run_day.as_str())
            {
                end += 1;
            }
            if end - start > 1
                && trailing_split_day != Some(run_day.as_str())
                && leading_split_day != Some(run_day.as_str())
            {
                paired[start..end].sort_by(|(a_row, a_target), (b_row, b_target)| {
                    photo_chronological_key(a_row, a_target)
                        .cmp(&photo_chronological_key(b_row, b_target))
                });
            }
            start = end;
        }
        (results, targets) = paired.into_iter().unzip();
    }
    let card_count = if request.compact {
        0
    } else {
        resolution.cards.len()
    };
    let mut count = results.len() + card_count;
    if !request.compact {
        for card in &resolution.cards {
            targets.push(format!("facet:{}/entity:{}", card.facet_id, card.entity_id));
            if let Some(obs_path) = &card.observations_path {
                targets.push(obs_path.clone());
            }
        }
    }
    let complete = index_coverage_complete && live_examination_complete && !degraded;
    let returned = results.len();
    let days_returned = count_distinct_result_days(&results);
    let page_has_more = next_cursor.is_some();
    let truncated = page_has_more || !live_examination_complete;
    let mut response_val = json!({
        "results": results,
        "returned": returned,
        "days_returned": days_returned,
        "has_more": page_has_more,
        "next_cursor": next_cursor,
        "coverage": {
            "index_classification_complete": index_coverage_complete,
            "live_examination_complete": live_examination_complete,
            "transcript_index": transcript_index_note,
        },
        "degraded": degraded,
        "relaxed": relaxed,
    });
    if truncated {
        response_val["truncated"] = Value::Bool(true);
    }
    // A facet-limited connection never sees what belongs to no facet, such as
    // calendar events. Saying so keeps that boundary from reading as an empty
    // day.
    if !matches!(boundary.scope(), ConnectionScope::WholeJournal) {
        response_val["coverage"]["outside_facets"] = json!(SEARCH_OUTSIDE_FACETS);
    }
    if !request.compact && !resolution.cards.is_empty() {
        let card_vals = resolution
            .cards
            .iter()
            .map(|c| c.value.clone())
            .collect::<Vec<_>>();
        response_val["entity_matches"] = Value::Array(card_vals);
    }
    if !request.compact && resolution.matches_truncated {
        response_val["entity_matches_truncated"] = Value::Bool(true);
    }
    if resolution.status == EntityResolutionStatus::Incomplete {
        response_val["entity_context_incomplete"] = Value::Bool(true);
    }
    // A connection without the body permission is told when its search would
    // have found body data with it. Once, on the first page.
    let body_withheld = request.cursor.is_none()
        && request.content_kinds.is_none()
        && search_withheld_body(journal_root, snapshot, &boundary, &resolution, &request)?;
    if body_withheld {
        response_val["body_note"] = json!(crate::body_source::BODY_NOT_GRANTED);
    }
    let places_requested = request.category == Some(AdmittedCategory::Places)
        || request
            .content_kinds
            .as_ref()
            .is_some_and(|kinds| kinds.contains(&AdmittedCategory::Places));
    if !request.compact
        && request.cursor.is_none()
        && places_requested
        && let Some(precision) = snapshot.places_precision()
    {
        response_val["places_precision"] = json!(precision.wire_value());
        let today = solstone_core_time::day_key(
            Timestamp::now()
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
                .date(),
        );
        let (roster_from, roster_to) = match request.day.as_deref() {
            Some(day) => (Some(day), Some(day)),
            None => (request.day_from.as_deref(), request.day_to.as_deref()),
        };
        let query_filter = (!request.query.trim().is_empty()).then_some(request.query.as_str());
        if let Some(roster) = crate::places_view::build_places_roster(
            journal_root,
            roster_from,
            roster_to,
            &today,
            precision,
            query_filter,
            request.place.as_deref(),
        ) {
            count += roster.items.len();
            response_val["places"] = Value::Array(roster.items);
            if roster.truncated {
                response_val["places_truncated"] = Value::Bool(true);
            }
        }
    }
    // Each snippet is made literal where it is cut.
    let mut prepared =
        Prepared::new(response_val, count, targets).served_as_is(&["snippet", "query"]);
    if count == 0 && page_has_more {
        prepared = prepared.when_empty(SEARCH_EMPTY_PAGE);
    } else if count == 0 && body_withheld {
        prepared = prepared.when_empty(crate::body_source::BODY_NOT_GRANTED);
    } else if count == 0 && resolution.status != EntityResolutionStatus::Incomplete {
        prepared = prepared.when_empty(if !complete {
            SEARCH_EMPTY_INCOMPLETE
        } else if speech_transcripts_indexed {
            SEARCH_EMPTY
        } else {
            SEARCH_EMPTY_UNINDEXED_SPEECH
        });
    }
    Ok(prepared)
}

/// Prefer a heading from the material itself, whenever one exists.
fn material_title(text: &str) -> Option<String> {
    let line = text.lines().find(|line| !line.trim().is_empty())?.trim();
    let heading = line.trim_start_matches('#').strip_prefix(' ')?.trim();
    (!heading.is_empty()).then(|| heading.chars().take(160).collect())
}

/// Prefer a heading for a note; fall back to its first non-empty line when the
/// note has no heading (Obsidian notes and agent-memory notes).
fn note_title(text: &str) -> Option<String> {
    if let Some(heading) = material_title(text) {
        return Some(heading);
    }
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.chars().all(|ch| ch == '#'))?;
    Some(line.chars().take(160).collect())
}

/// The index keeps an import header and its content in separate chunks.
fn import_preview_content(chunk: &str) -> &str {
    let mut content = chunk.trim();
    while let Some((line, rest)) = content.split_once('\n') {
        if !line.starts_with("# ") && !line.starts_with("## ") {
            break;
        }
        content = rest.trim_start();
    }
    let first = content.lines().next().unwrap_or_default().trim();
    if matches!(first, "Type: Image" | "Type: Document")
        || first
            .trim_start_matches(['[', ' '])
            .starts_with("page text unavailable")
        || first
            .trim_start_matches(['[', ' '])
            .starts_with("image description unavailable")
    {
        return "";
    }
    content
}

fn import_preview(entries: &[String], photo: bool) -> Option<String> {
    let chunks = || entries.iter().map(|entry| import_preview_content(entry));
    let text: std::borrow::Cow<'_, str> = if photo {
        chunks()
            .find_map(|chunk| {
                let (heading, body) = chunk.split_once('\n')?;
                if heading.trim_matches(['[', ']', ' ']) != "image description — model-derived" {
                    return None;
                }
                let body = body.trim();
                (!body.is_empty()
                    && body != "unavailable"
                    && !body.starts_with("unavailable —")
                    && !body.starts_with("unavailable -"))
                .then(|| {
                    std::borrow::Cow::Owned(crate::photo_picture::repair_chunked_punctuation(body))
                })
            })
            .or_else(|| {
                chunks().find_map(|chunk| {
                    let (heading, body) = chunk.split_once('\n')?;
                    (heading.trim() == "Caption:" && !body.trim().is_empty())
                        .then(|| std::borrow::Cow::Borrowed(body.trim()))
                })
            })
            .or_else(|| {
                chunks()
                    .find(|chunk| {
                        let first = chunk.lines().next().unwrap_or_default();
                        !first.is_empty()
                            && first.trim_matches(['[', ']', ' '])
                                != "image description — model-derived"
                            && first.trim() != "Caption:"
                    })
                    .map(std::borrow::Cow::Borrowed)
            })?
    } else {
        std::borrow::Cow::Borrowed(chunks().find(|chunk| !chunk.is_empty())?)
    };
    Some(text.chars().take(MAX_SNIPPET_CHARS).collect())
}

fn count_distinct_result_days(results: &[Value]) -> usize {
    results
        .iter()
        .filter_map(|row| row.get("date").and_then(Value::as_str))
        .filter(|day| solstone_core_journal_io::is_day_key(day))
        .collect::<BTreeSet<_>>()
        .len()
}

fn matches_find_filters(
    request: &ValidatedSearch,
    record: Option<&Map<String, Value>>,
    category: Option<AdmittedCategory>,
    topic: Option<&TopicDocument>,
    person_filter: Option<&crate::tools::activities::EntityFilter>,
    owner: Option<&crate::people_view::OwnerIdentity>,
) -> bool {
    use crate::tools::activities::{
        activity_kind, participant_matches_filter, resolve_activity_participants,
    };
    if request.activity.as_deref().is_some_and(|wanted| {
        // A mixed-kind find leaves selected original material in the answer.
        // With no other kind selected the activity predicate is exclusive.
        if category != Some(AdmittedCategory::Facets) {
            return request.content_kinds.as_ref().is_none_or(|kinds| {
                if let Some(doc) = topic {
                    !doc.matches_kind_filter(true, |kind| kinds.contains(&kind))
                } else {
                    category.is_none_or(|cat| !kinds.contains(&cat))
                }
            });
        }
        !record
            .and_then(activity_kind)
            .is_some_and(|kind| kind.eq_ignore_ascii_case(wanted))
    }) {
        return false;
    }
    if let Some(person_filter) = person_filter {
        let matched = record.is_some_and(|record| {
            resolve_activity_participants(std::iter::once(record), None, None, None, owner)
                .participants
                .iter()
                .any(|participant| participant_matches_filter(participant, person_filter))
        });
        if !matched {
            return false;
        }
    }
    true
}

/// Whether this search would have found body data had the connection held the
/// body permission, within the same query, days, facets and kinds.
fn search_withheld_body(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    boundary: &ConnectionBoundary,
    resolution: &EntityResolutionOutcome,
    request: &ValidatedSearch,
) -> Result<bool, DispatchError> {
    if crate::body_source::holds_body(snapshot)
        || request.calendar_version.is_some()
        || request.calendar_changed_to.is_some()
        || request.category.is_some_and(|kind| {
            !matches!(
                kind,
                AdmittedCategory::Transcripts | AdmittedCategory::Facets | AdmittedCategory::Body
            )
        })
    {
        return Ok(false);
    }
    let mut with_body = snapshot.clone();
    with_body.categories.insert(AdmittedCategory::Body);
    let mut categories = boundary.categories().clone();
    categories.insert(AdmittedCategory::Body);
    let probe = ConnectionBoundary::from_category_tokens(
        categories.iter().map(category_token),
        boundary.scope().clone(),
    )
    .expect("closed admitted categories construct a boundary")
    .with_facet_filter(boundary.facet_filter());
    solstone_core_indexer_query::connection_search_withheld_body(
        journal_root,
        &probe,
        &ConnectionSearchRequest {
            query: resolution.effective_query.clone(),
            limit: 1,
            day: request.day.clone(),
            day_from: request.day_from.clone(),
            day_to: request.day_to.clone(),
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
            .date(),
        crate::body_source::body_entry_admission(
            journal_root,
            &with_body,
            crate::body_source::ActivityDayFiles::default(),
        ),
    )
    .map_err(index_error)
}

fn resolve_search_cursor(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    boundary: &ConnectionBoundary,
    query_hash: &str,
    token: &str,
) -> Result<(ConnectionStartAfter, Option<String>), DispatchError> {
    let ReferenceTarget::Cursor(cursor) = codec()
        .resolve(
            token,
            ReferenceKind::Cursor,
            principal.connection,
            snapshot.generation,
        )
        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
    else {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    };
    if cursor.query_hash != query_hash
        || cursor.categories
            != boundary
                .categories()
                .iter()
                .map(category_token)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        || cursor.scope_ids != scope_ids(boundary.scope())
        || cursor.whole_journal != matches!(boundary.scope(), ConnectionScope::WholeJournal)
        || !live_allows(journal_root, boundary, &cursor.path, Some(&cursor.stream))
    {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    // A cursor names its anchor by row id; a re-index since moves it. The
    // fingerprint below still decides whether it is the same text.
    let row_id = current_row_id(
        journal_root,
        boundary,
        &cursor.path,
        cursor.idx,
        cursor.row_id,
    )?
    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?
    .0;
    let entry = read_indexed_entry(
        journal_root,
        QueryBoundary::Connection(boundary.clone()),
        &cursor.path,
        cursor.idx,
        row_id,
        MAX_INDEXED_ENTRY_BYTES,
    )
    .map_err(index_error)?;
    let Some(content) = entry.content().map(str::to_owned) else {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    };
    match activity_cursor_proof_matches(
        journal_root,
        boundary,
        &cursor.path,
        cursor.idx,
        row_id,
        &content,
        cursor.activity_proof.as_deref().unwrap_or(""),
        MAX_INDEXED_ENTRY_BYTES,
    )
    .map_err(index_error)?
    {
        ActivityCursorProof::NotActivity => {}
        ActivityCursorProof::Matches => {}
        ActivityCursorProof::Reject => {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        }
    }
    if digest(&content) != cursor.content_fingerprint {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    Ok((
        ConnectionStartAfter {
            day: cursor.day,
            path: cursor.path,
            idx: cursor.idx,
            score_bits: cursor.score_bits,
        },
        cursor.emitted_location_path,
    ))
}

pub(crate) fn speech_segment_dir(journal_root: &Path, path: &str) -> Option<std::path::PathBuf> {
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    let parts: Vec<&str> = rel.split('/').collect();
    let [day, stream, seg_key, _] = parts.as_slice() else {
        return None;
    };
    solstone_core_journal_io::paths::Segment::resolve_exact(journal_root, day, stream, seg_key)
        .ok()?
        .map(|segment| segment.path().to_path_buf())
}

/// The row that holds `path` at `idx` for this boundary now, and whether it
/// differs from the one the search named because the file was indexed again.
/// `None` when neither holds it.
fn current_row_id(
    journal_root: &Path,
    boundary: &ConnectionBoundary,
    path: &str,
    idx: i64,
    row_id: i64,
) -> Result<Option<(i64, bool)>, DispatchError> {
    Ok(
        match locate_indexed_entry(
            journal_root,
            QueryBoundary::Connection(boundary.clone()),
            path,
            idx,
            row_id,
        )
        .map_err(index_error)?
        {
            EntryLocation::AsSearched => Some((row_id, false)),
            EntryLocation::Reindexed(row_id) => Some((row_id, true)),
            EntryLocation::Gone => None,
        },
    )
}

/// How a markdown fetch represents an indexed chunk.
enum MarkdownFetch {
    /// The indexed chunk is still that index in the current file, so the whole
    /// file is the record.
    Document(String),
    /// The index admitted no later chunk of this path, and the current file
    /// does not verify it. ac10 keeps that indexed snapshot rather than the
    /// bytes now on disk. A non-markdown path is the same snapshot: this fetch
    /// does not expand it. Nor does it expand a week page that quotes something
    /// hidden.
    IndexedChunk,
    /// The index admitted a later chunk of this path, or this reference is not
    /// the first chunk, and the current file does not verify it. The indexed
    /// slice is not the whole record.
    Reject,
}

fn markdown_fetch(
    journal_root: &Path,
    boundary: &ConnectionBoundary,
    path: &str,
    idx: i64,
    indexed: &str,
) -> Result<MarkdownFetch, DispatchError> {
    if !path.ends_with(".md") {
        return Ok(MarkdownFetch::IndexedChunk);
    }
    if let Some(full_text) = verified_markdown_document(journal_root, path, idx, indexed) {
        // The rest of a week page can quote an activity that is hidden.
        if path.starts_with("reflections/weekly/")
            && !solstone_core_indexer_store::SearchVisibility::default()
                .admits_whole_week(journal_root, path)
        {
            return Ok(MarkdownFetch::IndexedChunk);
        }
        return Ok(MarkdownFetch::Document(full_text));
    }
    // A first chunk is the whole indexed document only when the index admitted
    // no later chunk of this path. The connection boundary is the same one
    // that admitted the reference; classification is per path, so a sibling
    // chunk is visible whenever this one is.
    if idx == 0
        && !indexed_path_has_later_chunk(journal_root, boundary, path).map_err(index_error)?
    {
        return Ok(MarkdownFetch::IndexedChunk);
    }
    Ok(MarkdownFetch::Reject)
}

fn location_file_day(path: &str) -> Option<&str> {
    path.strip_prefix("chronicle/")
        .unwrap_or(path)
        .strip_suffix("/location.md")
        .filter(|day| solstone_core_journal_io::is_day_key(day))
}

fn body_file_day(path: &str) -> Option<&str> {
    path.strip_prefix("chronicle/")
        .unwrap_or(path)
        .strip_suffix("/body.md")
        .filter(|day| solstone_core_journal_io::is_day_key(day))
}

/// Check whether a live-filtered document still satisfies the query tokens,
/// preventing an oracle when Women's Health lines are withheld from `body.md`
/// or a body import summary.
///
/// A form that search itself wouldn't accept must not pass here. The hit could
/// then rest on a withheld word alone, and showing it would confirm that word.
/// `retry` is the one that found the hit, if the search as typed didn't.
/// `every_entry_read` says whether search could use its word forms on every
/// entry; until it can, some were matched by the typed word only. Words that
/// are matched whole can't be told from longer ones that begin with them, so
/// one found only by that retry is dropped.
fn filtered_text_matches_query(
    text: &str,
    query: &str,
    retry: Option<solstone_core_indexer_query::Retry>,
    every_entry_read: bool,
) -> bool {
    use solstone_core_indexer_query::{
        QueryTerm, Retry, finds_vietnamese, query_terms, word_spans,
    };
    use unicode_normalization::UnicodeNormalization as _;
    let tokens = |text: &str| -> Vec<String> {
        text.split(|c: char| !c.is_alphanumeric())
            .filter(|token| !token.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    // The query's terms come back composed.
    let words = tokens(&text.nfc().collect::<String>());
    let mut found = Vec::new();
    for term in query_terms(query, retry) {
        match term {
            QueryTerm::Word(mut forms) => {
                if !every_entry_read {
                    forms.truncate(1);
                    forms[0].beginning = false;
                }
                found.push(!word_spans(text, &forms).is_empty());
            }
            QueryTerm::Vietnamese(word) => found.push(finds_vietnamese(text, &word, retry)),
            QueryTerm::Text(term) => found.extend(tokens(&term).iter().map(|token| {
                words.iter().any(|word| {
                    word.starts_with(token) || (word.len() >= 3 && token.starts_with(word.as_str()))
                })
            })),
        }
    }
    match retry {
        None | Some(Retry::WithoutMarks | Retry::FewerWords) => !found.contains(&false),
        Some(Retry::AnyWord | Retry::Beginnings | Retry::DatesOnly) => {
            found.is_empty() || found.contains(&true)
        }
    }
}

#[cfg(test)]
#[test]
fn a_filtered_document_is_matched_only_by_the_forms_search_accepts() {
    use solstone_core_indexer_query::Retry::{AnyWord, Beginnings, FewerWords, WithoutMarks};
    for (text, query, retry, matches) in [
        ("నీటి బిల్లు", "నీరు", None, true),
        ("పుస్తకాలు సర్దాను", "పుస్తకం", None, true),
        ("పేట దాటాం", "పాట", None, false),
        ("పాటించాలి", "పాట", None, false),
        ("పాటించాలి", "పాట*", None, true),
        ("ఇంట్లో ఉన్నాం", "\"ఇల్లు\"", None, false),
        ("ఇంట్లో ఉన్నాం", "ఇల్లు*", None, false),
        ("ఇంట్లో రవి", "ఇల్లు-రవి", None, false),
        ("ఇల్లు రవికి", "ఇల్లు-రవి", None, true),
        ("మాట్లాడాను", "మాట్లాడ", None, false),
        ("మాట్లాడాను", "మాట్లాడ", Some(Beginnings), false),
        ("పాటించాలి", "పాట ఊరు", Some(AnyWord), false),
        ("नीले लड़के आए", "लड़का", None, true),
        ("नीले लड़के आए", "\"लड़का\"", None, false),
        ("तोंड धुतले", "तो घर", Some(AnyWord), false),
        ("పాటలు Zoom", "పాట zoom", None, true),
        ("పాటలు", "పాట zoom", None, false),
        ("పాటలు", "పాట zoom", Some(AnyWord), true),
        ("Release notes", "release-note", None, true),
        ("Release notes", "\"release notes\"", None, true),
        ("cafe\u{301} notes", "cafe\u{301}", None, true),
        ("Đỗ Mai đến", "do mai", None, true),
        ("Mai đến", "do mai", None, false),
        ("Đỗ Mai đến", "\"do mai\"", None, false),
        ("Đỗ Mai đến", "Đô Mai", None, false),
        ("Mò têp mói", "mở tệp mới", None, false),
        ("Mò têp mói", "mở tệp mới?", Some(WithoutMarks), true),
        // Search would have found these only by a word that isn't shown.
        ("heart rate", "he", None, false),
        ("nguy hiểm", "nguyet", None, false),
        ("nguy hiểm", "nguyet tháng", Some(AnyWord), false),
        ("hệt nhau", "hệ tháng", Some(AnyWord), false),
        ("đo đạc", "do* tháng", Some(AnyWord), false),
        ("things to do", "thing", Some(Beginnings), true),
        ("running 5 km", "how was my run?", Some(Beginnings), true),
        ("trẻ em", "trễ kinh", Some(WithoutMarks), false),
        ("trẻ em", "trễ kinh tháng", Some(AnyWord), false),
        ("tháng tư", "trễ kinh tháng", Some(AnyWord), true),
        ("nguy hiểm", "nguyệt", None, false),
        ("đi làm", "là", None, false),
        ("Hạ ngủ", "hà", None, true),
        ("the weather", "the flow", Some(FewerWords), false),
        (
            "weather report",
            "what is the weather today",
            Some(FewerWords),
            false,
        ),
        ("Release notes", "?!", None, true),
    ] {
        assert_eq!(
            filtered_text_matches_query(text, query, retry, true),
            matches,
            "{query} in {text}"
        );
    }
    // Until every entry is read again, search looks up only the typed word in some.
    for (text, matches) in [("ఇంట్లో ఉన్నాం", false), ("ఇల్లు కొన్నాం", true)]
    {
        assert_eq!(
            filtered_text_matches_query(text, "ఇల్లు", None, false),
            matches
        );
    }
}

/// Current projection of a day the location writer has built. Older
/// standalone documents still have to match their contained indexed bytes.
fn current_location_document(journal: &Path, day: &str) -> Option<Option<String>> {
    solstone_core_location::projection::read_build_record(journal, day)?;
    Some(crate::tools::week::location_document(journal, day))
}

fn verified_markdown_document(
    journal_root: &Path,
    path: &str,
    idx: i64,
    indexed: &str,
) -> Option<String> {
    let bytes = crate::activity_admit::read_contained_source(journal_root, path)?;
    let full_text = String::from_utf8(bytes).ok()?;
    let produced = solstone_core_format::content::produce_chunks(
        solstone_core_format::content::Family::Markdown,
        path,
        &full_text,
    );
    let idx = usize::try_from(idx).ok()?;
    let chunk = produced.chunks.get(idx)?;
    (chunk.content == indexed).then_some(full_text)
}

/// A reference to a related entry, given only where that entry is itself readable.
fn mint_linked_entry(
    root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    access: &ConnectionBoundary,
    stream: &str,
    (path, idx): (&str, i64),
    expected: Option<&str>,
) -> Option<String> {
    if !live_allows(root, access, path, Some(stream))
        || !crate::source_release::check_indexed_source_release(root, path)
    {
        return None;
    }
    let (rid, _) = current_row_id(root, access, path, idx, -1).ok()??;
    let chunk = read_indexed_entry(
        root,
        QueryBoundary::Connection(access.clone()),
        path,
        idx,
        rid,
        MAX_INDEXED_ENTRY_BYTES,
    )
    .ok()?;
    let text = chunk.content()?;
    if expected.is_some_and(|expected| expected != text) {
        return None;
    }
    codec()
        .mint(
            principal.connection,
            snapshot.generation,
            ReferenceTarget::Entry(EntryReference {
                day: path.split('/').next()?.into(),
                stream: stream.into(),
                path: path.into(),
                idx,
                row_id: rid,
                activity_proof: None,
                record_identity: None,
                markdown_fingerprint: path.ends_with(".md").then(|| digest(text)),
                source_digest: None,
                byte_offset: None,
            }),
        )
        .ok()
}

/// Leads from posts to their pictures and from a picture to its posts. Opening
/// a post opens every post of its segment, so every picture of theirs is listed;
/// each one's name says when its post was made.
fn post_picture_links(
    root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    entry: &EntryReference,
    result: &mut Value,
) {
    use solstone_core_format::content::segment_items;
    const STREAM: &str = "import.facebook";
    let parts: Vec<_> = entry.path.split('/').collect();
    let [day, STREAM, key, ..] = parts.as_slice() else {
        return;
    };
    let folder = format!("{day}/{STREAM}/{key}");
    let text = format!("{folder}/social_transcript.md");
    let picture = segment_items::coordinate(&entry.path);
    if entry.path != text && picture.is_none() {
        return;
    }
    let access = boundary(snapshot, None, None);
    if !live_allows(root, &access, &text, Some(STREAM)) {
        return;
    }
    let segment = root.join("chronicle").join(&folder);
    let pictures = segment_items::read_pictures(&segment);
    let mint =
        |path: &str| mint_linked_entry(root, principal, snapshot, &access, STREAM, (path, 0), None);
    if let Some((id, _)) = picture {
        if pictures.iter().any(|picture| picture.attachment_id == id)
            && let Some(reference) = mint(&text)
        {
            result["message_reference"] = Value::String(reference);
        }
        return;
    }
    let links: Vec<_> = pictures
        .iter()
        .filter_map(|picture| {
            let file = segment_items::published_item(&segment, &picture.attachment_id)?;
            let path = format!(
                "{folder}/items/{}/{}",
                picture.attachment_id,
                file.file_name()?.to_str()?
            );
            Some(json!({"name": picture.name, "reference": mint(&path)?}))
        })
        .collect();
    if !links.is_empty() {
        result["attachment_references"] = Value::Array(links);
    }
}

/// An attachment's relationship to its message is itself visible only where both ends are readable.
fn email_item_links(
    root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    entry: &EntryReference,
    content: &str,
    result: &mut Value,
) {
    use solstone_core_format::content::{conversation::indexed_message, segment_items};
    let parts: Vec<_> = entry.path.split('/').collect();
    let [day, stream, key, ..] = parts.as_slice() else {
        return;
    };
    let stream = *stream;
    if stream != "import.email" && !segment_items::picture_chat_stream(stream) {
        return;
    }
    let message = format!("{day}/{stream}/{key}/conversation_transcript.jsonl");
    let incoming = segment_items::coordinate(&entry.path);
    if entry.path != message && incoming.is_none() {
        return;
    }
    let access = boundary(snapshot, None, None);
    if !live_allows(root, &access, &message, Some(stream)) {
        return;
    }
    let Some(bytes) =
        segment_items::read_file(root, &format!("chronicle/{message}"), 8 * 1024 * 1024)
    else {
        return;
    };
    let Ok(raw) = std::str::from_utf8(&bytes) else {
        return;
    };
    let mint = |path: &str, idx: i64, expected: Option<&str>| {
        mint_linked_entry(
            root,
            principal,
            snapshot,
            &access,
            stream,
            (path, idx),
            expected,
        )
    };
    let mut links = Vec::new();
    let rows = raw
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Map<String, Value>>(line).ok())
        .filter_map(|row| Some((indexed_message(&row)?, row)));
    let seg_dir = root.join("chronicle").join(day).join(stream).join(key);
    let phase1_index = segment_items::read_phase1_index(&seg_dir);
    for (idx, (text, row)) in rows.enumerate() {
        if incoming.is_none() && (entry.idx != idx as i64 || content != text) {
            continue;
        }
        let sent_key = row
            .get("email")
            .and_then(|email| email.get("key"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        let own_iter = row
            .get("attachments")
            .and_then(Value::as_array)
            .into_iter()
            .flat_map(|arr| {
                arr.iter()
                    .enumerate()
                    .map(|(raw_idx, attachment)| (false, raw_idx, attachment))
            });
        let reply_iter = row
            .get("reply_to")
            .and_then(|r| r.get("attachments"))
            .and_then(Value::as_array)
            .into_iter()
            .flat_map(|arr| {
                arr.iter()
                    .enumerate()
                    .map(|(raw_idx, attachment)| (true, raw_idx, attachment))
            });
        for (is_reply_to, raw_idx, attachment) in own_iter.chain(reply_iter).take(64) {
            let fallback_id = (!sent_key.is_empty())
                .then(|| {
                    phase1_index.get(&segment_items::phase1_index_key(
                        sent_key,
                        is_reply_to,
                        raw_idx,
                    ))
                })
                .flatten()
                .map(String::as_str);
            let Some((target_day, target_segment, id)) =
                segment_items::resolve_item_origin(root, stream, day, key, attachment, fallback_id)
            else {
                continue;
            };
            if let Some((item_id, _)) = incoming {
                if (target_day.as_str(), target_segment.as_str(), id.as_str())
                    == (*day, *key, item_id)
                    && let Some(reference) = mint(&message, idx as i64, Some(&text))
                {
                    result["message_reference"] = Value::String(reference);
                    return;
                }
            } else {
                let parent = format!("{target_day}/{stream}/{target_segment}");
                let Some(file) =
                    segment_items::published_item(&root.join("chronicle").join(&parent), &id)
                else {
                    continue;
                };
                let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let path = format!("{parent}/items/{id}/{name}");
                if let Some(reference) = mint(&path, 0, None) {
                    links.push(json!({"name":attachment["name"], "reference":reference}));
                }
            }
        }
    }
    if !links.is_empty() {
        result["attachment_references"] = Value::Array(links)
    }
}

fn screen_text_identity_current(journal_root: &Path, path: &str, pinned_digest: &str) -> bool {
    let Ok(connection) = solstone_core_indexer_store::open_index_reader(journal_root) else {
        return false;
    };
    solstone_core_indexer_store::screen_text_current_digest(&connection, journal_root, path)
        .ok()
        .flatten()
        .is_some_and(|digest| digest == pinned_digest)
}

fn fetch(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedFetch,
) -> Result<Prepared, DispatchError> {
    let mut owner_links = crate::journal_links::Recordings::default();
    let mut segment_links = SegmentLinkContext::new(journal_root, snapshot);
    fetch_with_links(
        journal_root,
        principal,
        snapshot,
        request,
        segment_links.as_mut(),
        &mut owner_links,
    )
}

fn fetch_with_links(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedFetch,
    segment_links: Option<&mut SegmentLinkContext>,
    owner_links: &mut crate::journal_links::Recordings,
) -> Result<Prepared, DispatchError> {
    // An activity's name: read as this connection's own list shows it now.
    if crate::names::is_name(&request.reference) {
        let Some(address) = crate::names::parse_activity(&request.reference) else {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        };
        return match fetch_activity_with_links(
            journal_root,
            principal,
            snapshot,
            &address,
            segment_links,
            owner_links,
        ) {
            Err(DispatchError::Tool(ToolError::ReferenceNotFound))
                if crate::names::is_segment_name_shape(&request.reference) =>
            {
                Err(DispatchError::Tool(ToolError::UseGetTranscript))
            }
            result => result,
        };
    }
    let target = match codec().resolve_entry_or_activity(
        &request.reference,
        principal.connection,
        snapshot.generation,
    ) {
        Ok(target) => target,
        Err(_)
            if codec()
                .resolve_segment_or_span(
                    &request.reference,
                    principal.connection,
                    snapshot.generation,
                )
                .is_ok() =>
        {
            return Err(DispatchError::Tool(ToolError::UseGetTranscript));
        }
        Err(_) => return Err(DispatchError::Tool(ToolError::ReferenceNotFound)),
    };
    match target {
        ReferenceTarget::Entry(entry) => {
            let is_screen_text =
                solstone_core_format::content::screen_text::is_screen_text_path(&entry.path);
            let boundary = boundary(snapshot, None, None);
            let allowed = live_allows(journal_root, &boundary, &entry.path, Some(&entry.stream));
            // Body data the owner hid that day reads as not there, shut or open.
            let hidden = || {
                solstone_core_format::content::body_material::is_body_path(&entry.path)
                    && crate::body_source::BodyHides::read(journal_root).day_hidden(&entry.day)
            };
            // Some kinds are judged by what is in the file, so one that can't be
            // opened is judged by its source instead. `allowed` alone isn't enough
            // to tell a connection limited to facets: a path can name its facet.
            if crate::source_release::cant_be_opened(journal_root, &entry.path)
                && !hidden()
                && (allowed && crate::may_see::told_of_unread(snapshot)
                    || crate::may_see::told_of_unread_stream(
                        journal_root,
                        snapshot,
                        &entry.day,
                        &entry.stream,
                    ))
            {
                return Err(DispatchError::Tool(ToolError::FileUnreadable));
            }
            if !allowed {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }
            if crate::experiences::parse_experience_path(&entry.path).is_some() {
                let Some((record, _, _, facet_title)) =
                    crate::experiences::live_experience_for_indexed_hit(
                        journal_root,
                        snapshot,
                        &entry.path,
                        entry.idx,
                    )
                else {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                };
                let admitted_dirs = crate::experiences::admitted_facet_dirs(journal_root, snapshot);
                let hydrated = solstone_core_facets::hydrate_experience(journal_root, record, None);
                let value = crate::experiences::filter_hydrated_experience(
                    journal_root,
                    snapshot,
                    &admitted_dirs,
                    &hydrated,
                    &facet_title,
                    Some(request.reference.clone()),
                );
                let target = format!("{}#{}", entry.path, entry.idx);
                return Ok(Prepared::new(value, 1, vec![target]));
            }
            let topic = if topic_segment(&entry.path).is_some() {
                Some(
                    TopicDocument::read(journal_root, &entry.path)
                        .filter(|doc| boundary.allows_topic(doc))
                        .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?,
                )
            } else {
                None
            };
            let possible_names = ConnectionPossibleNames::new(journal_root, snapshot);
            if is_screen_text {
                #[cfg(feature = "test-hooks")]
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::Before,
                );
                let (Some(source_digest), Some(byte_offset)) =
                    (entry.source_digest.as_deref(), entry.byte_offset)
                else {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                };
                let Ok(conn) = solstone_core_indexer_store::open_index_reader(journal_root) else {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                };
                let page = solstone_core_indexer_store::screen_text_pinned_page(
                    &conn,
                    journal_root,
                    &entry.path,
                    source_digest,
                    byte_offset,
                )
                .ok()
                .flatten()
                .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                let mut value = json!({
                    "title": entry_title(&entry.day),
                    "date": entry.day,
                    "text": page.text,
                    "content_kind": AdmittedCategory::ScreenText.as_str(),
                });
                if let Some(stream) = indexed_hit_stream(&entry.stream, &entry.path, None) {
                    value["source"] = json!(source_label(&source_labels(journal_root), stream));
                }
                // The text keeps its bytes, and its headings count from here: when
                // its recording began, on the recording device's clock.
                if let Some(start) =
                    solstone_core_format::content::screen_text::screen_text_segment(&entry.path)
                        .and_then(|segment| {
                            solstone_core_format::content::screen_text::screen_text_clock(
                                segment, 0,
                            )
                        })
                {
                    value["segment_start"] = Value::String(start);
                }
                if let Some(next_off) = page.next_offset {
                    let next_ref = codec()
                        .mint(
                            principal.connection,
                            snapshot.generation,
                            ReferenceTarget::Entry(EntryReference {
                                day: entry.day.clone(),
                                stream: entry.stream.clone(),
                                path: entry.path.clone(),
                                idx: entry.idx,
                                row_id: entry.row_id,
                                activity_proof: None,
                                record_identity: None,
                                markdown_fingerprint: None,
                                source_digest: Some(source_digest.to_owned()),
                                byte_offset: Some(next_off),
                            }),
                        )
                        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    value["next_reference"] = json!(next_ref);
                }
                #[cfg(feature = "test-hooks")]
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::After,
                );
                if !crate::source_release::check_indexed_source_release(journal_root, &entry.path)
                    || !screen_text_identity_current(journal_root, &entry.path, source_digest)
                {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                }
                let target = format!("{}#{}", entry.path, entry.idx);
                // Screen text is written literal when it is recorded.
                return Ok(Prepared::new(value, 1, vec![target]).served_as_is(&["text"]));
            }
            // The file may have been indexed again since the search; read the
            // row that holds this path and chunk index now, and say so.
            let (row_id, reindexed) = current_row_id(
                journal_root,
                &boundary,
                &entry.path,
                entry.idx,
                entry.row_id,
            )?
            .unwrap_or((entry.row_id, false));
            let mut resolved_speech: Option<solstone_core_transcripts::ResolvedSpeechLine> = None;
            let mut fetch_speakers: Option<Option<solstone_core_transcripts::AgentSpeakers>> = None;
            let (text, hidden, record) = match admit_activity(
                journal_root,
                &boundary,
                &entry.path,
                entry.idx,
                row_id,
                None,
                entry.activity_proof.as_deref(),
                true,
                entry.record_identity.as_deref(),
                MAX_INDEXED_ENTRY_BYTES,
                &mut crate::activity_admit::ActivityRecords::default(),
            )
            .map_err(index_error)?
            {
                // An activity file's record passes the same test the lists
                // make: hidden, superseded, a Strava line this connection no
                // longer reads and a body record without the body permission
                // are not found, as a missing one isn't.
                ActivityAdmit::Admitted(a)
                    if a.hidden
                        || crate::body_source::activity_file_place(&entry.path).is_some_and(
                            |(facet, day)| {
                                crate::may_see::ActivityDay::read(
                                    journal_root,
                                    snapshot,
                                    &facet,
                                    &day,
                                )
                                .is_none_or(|judged| {
                                    judged.shows(&a.record) != crate::may_see::Shown::Yes
                                })
                            },
                        ) =>
                {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                }
                // Never the file's row: a body record is served composed, for
                // this connection.
                ActivityAdmit::Admitted(a) if solstone_core_facets::is_body_record(&a.record) => {
                    let (facet, day) = crate::body_source::activity_file_place(&entry.path)
                        .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    return fetch_body_face(
                        journal_root,
                        snapshot,
                        &facet,
                        &day,
                        &a.record_identity,
                        &entry.path,
                        &a.record,
                    );
                }
                ActivityAdmit::Admitted(a) => {
                    let owner = crate::people_view::OwnerIdentity::load(journal_root);
                    let cleaned =
                        crate::tools::activities::clean_activity_record_for_wire_with_owner(
                            a.record.clone(),
                            Some(&owner),
                        );
                    let cleaned_text = literal_record_text(cleaned)?;
                    // Links resolve from the admitted record. Cleaning drops
                    // `stream`, and the resolver would then cross streams.
                    (cleaned_text, Some(a.hidden), Some(a.record))
                }
                // A single chunk still names the whole document after a
                // reindex. In a split document the numbered position can
                // move, so the reference must still match that chunk.
                ActivityAdmit::NotActivity(content)
                    if entry
                        .markdown_fingerprint
                        .as_ref()
                        .is_some_and(|fingerprint| *fingerprint != digest(&content))
                        && (entry.idx != 0
                            || indexed_path_has_later_chunk(
                                journal_root,
                                &boundary,
                                &entry.path,
                            )
                            .map_err(index_error)?) =>
                {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                }
                ActivityAdmit::NotActivity(content)
                    if entry.path.ends_with("/transaction_rows.jsonl") =>
                {
                    let row = solstone_core_indexer_store::scan::read_transaction_row(
                        journal_root,
                        &entry.path,
                        entry.idx,
                        &content,
                        &|lat, lon| {
                            crate::body_source::merchant_location(
                                snapshot.places_precision(),
                                lat,
                                lon,
                            )
                        },
                    )
                    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    if entry.source_digest.as_ref() != Some(&row.fingerprint) {
                        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                    }
                    (row.text, None, None)
                }
                // A possible name is re-checked for this connection now, as search did.
                ActivityAdmit::NotActivity(content) if is_possible_names_path(&entry.path) => {
                    let live = possible_names
                        .indexed(&entry.path, entry.idx, &content)
                        .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    (crate::possible_names::matched_text(&live), None, None)
                }
                // An indexed speech line is verified and rendered live, matching get_transcript.
                ActivityAdmit::NotActivity(content)
                    if solstone_core_format::content::is_audio_transcript_path(&entry.path) =>
                {
                    let speakers = fetch_speakers
                        .get_or_insert_with(|| {
                            solstone_core_talent_runtime::agent_speakers(journal_root)
                        })
                        .as_ref();
                    let line_possible_names = speech_segment_dir(journal_root, &entry.path)
                        .as_deref()
                        .and_then(|dir| possible_names.labels(dir));
                    let resolved = solstone_core_transcripts::SpeechLineCache::default()
                        .resolve_line(
                            journal_root,
                            &entry.path,
                            entry.idx,
                            &content,
                            speakers,
                            line_possible_names.as_ref(),
                        )
                        .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    let text = resolved.text.clone();
                    resolved_speech = Some(resolved);
                    (text, None, None)
                }
                ActivityAdmit::NotActivity(content) if location_file_day(&entry.path).is_some() => {
                    let day = location_file_day(&entry.path).expect("location document day");
                    let text =
                        verified_markdown_document(journal_root, &entry.path, entry.idx, &content)
                            .filter(|text| {
                                current_location_document(journal_root, day)
                                    .is_none_or(|live| live.as_ref() == Some(text))
                            })
                            .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    (text, None, None)
                }
                ActivityAdmit::NotActivity(content) if topic.is_some() => {
                    let doc = topic
                        .as_ref()
                        .filter(|doc| doc.matches_chunk(&entry.path, entry.idx, &content))
                        .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    (doc.text.clone(), None, None)
                }
                ActivityAdmit::NotActivity(content)
                    if !crate::body_source::holds_womens_health(snapshot)
                        && body_file_day(&entry.path).is_some() =>
                {
                    let day = body_file_day(&entry.path).expect("body document day");
                    // Keep the same freshness check against the on-disk document.
                    match markdown_fetch(journal_root, &boundary, &entry.path, entry.idx, &content)?
                    {
                        MarkdownFetch::Document(_) | MarkdownFetch::IndexedChunk => {}
                        MarkdownFetch::Reject => {
                            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                        }
                    }
                    let text = solstone_core_location::body_day::render_day_document_for_agent(
                        journal_root,
                        day,
                        false,
                    )
                    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                    (text, None, None)
                }
                ActivityAdmit::NotActivity(content) => {
                    let text = match markdown_fetch(
                        journal_root,
                        &boundary,
                        &entry.path,
                        entry.idx,
                        &content,
                    )? {
                        MarkdownFetch::Document(text) => text,
                        MarkdownFetch::IndexedChunk => content,
                        MarkdownFetch::Reject => {
                            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                        }
                    };
                    let text = if !crate::body_source::holds_womens_health(snapshot)
                        && solstone_core_format::content::body_material::is_body_import_summary(
                            journal_root,
                            &entry.path,
                        ) {
                        let filtered = solstone_core_format::content::body_records::filter_womens_health_summary(&text);
                        if filtered.trim().is_empty() {
                            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                        }
                        filtered
                    } else {
                        text
                    };
                    (text, None, None)
                }
                ActivityAdmit::Withheld { .. } => {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                }
            };
            #[cfg(feature = "test-hooks")]
            crate::source_freeze_barrier::checkpoint(
                crate::source_freeze_barrier::FreezePoint::Before,
            );
            let allowed =
                crate::source_release::check_indexed_source_release(journal_root, &entry.path);
            let mut subjects = [LinkSubject {
                path: &entry.path,
                idx: entry.idx,
                text: &text,
                segments: Vec::new(),
                more_segments: false,
                activity_record: record.as_ref(),
            }];
            let mut checker = match fetch_speakers {
                Some(speakers) => {
                    LiveTranscriptPages::with_speakers(speakers, possible_names, snapshot)
                }
                None => LiveTranscriptPages::new(possible_names, snapshot),
            };
            let mut response_checks = 0;
            if allowed && let Some(ctx) = segment_links {
                issue_segment_links_with_context(
                    journal_root,
                    principal,
                    snapshot,
                    &mut subjects,
                    48,
                    48,
                    &mut response_checks,
                    &mut checker,
                    ctx,
                    owner_links,
                );
            }
            #[cfg(feature = "test-hooks")]
            crate::source_freeze_barrier::checkpoint(
                crate::source_freeze_barrier::FreezePoint::After,
            );

            if !allowed
                || topic.as_ref().is_some_and(|doc| {
                    TopicDocument::read(journal_root, &entry.path).as_ref() != Some(doc)
                })
            {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }

            // An activity record arrives as literal JSON text; any other text
            // is made literal at release. Server-minted `resource_uri` values
            // stay verbatim so query delimiters keep their bytes.
            let served_as_is: &'static [&'static str] = if record.is_some() {
                &["text", "resource_uri"]
            } else {
                &["resource_uri"]
            };
            let photo = crate::photo_picture::is_photo_description(&entry.path);
            let decoded = photo
                .then(|| crate::photo_picture::decode_model_text(&text))
                .flatten();
            let mut value = json!({
                "title": entry_title(&entry.day),
                "date": entry.day,
                "text": decoded.as_deref().unwrap_or(&text),
            });
            if photo {
                let clock = crate::photo_picture::photo_clock_info(journal_root, &entry.path);
                if let Some(time) = clock.time {
                    value["time"] = Value::String(time);
                }
                if let Some(time_source) = clock.time_source {
                    value["time_source"] = Value::String(time_source.to_owned());
                }
            }
            if let Some(speech) = &resolved_speech {
                if let Some(candidate) = &speech.speaker_candidate {
                    value["speaker_candidate"] = json!({"state":"maybe","name":candidate});
                }
                if let Some(time) = &speech.time {
                    value["time"] = Value::String(time.clone());
                }
                if let Some(speaker) = &speech.speaker {
                    value["speaker"] = Value::String(speaker.clone());
                }
                if speech.untimed {
                    value["untimed"] = Value::Bool(true);
                }
                owner_links.entry(journal_root, &mut value, &entry.path, None);
            }
            if let Some(doc) = &topic {
                insert_topic_kinds(&mut value, doc);
            } else {
                let kind = indexed_entry_kind(journal_root, &entry.path, record.as_ref())
                    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                insert_indexed_kind(&mut value, &entry.path, kind);
                if kind == AdmittedCategory::Calendar
                    && value.get("link").is_none()
                    && solstone_core_journal_io::is_day_key(&entry.day)
                {
                    crate::journal_links::attach(
                        journal_root,
                        &mut value,
                        solstone_core_journal_link::Place::Day {
                            day: entry.day.clone(),
                        },
                    );
                }
            }
            if let Some(stream) = indexed_hit_stream(&entry.stream, &entry.path, record.as_ref()) {
                value["source"] = json!(source_label(&source_labels(journal_root), stream));
            }
            email_item_links(journal_root, principal, snapshot, &entry, &text, &mut value);
            post_picture_links(journal_root, principal, snapshot, &entry, &mut value);
            if let Some(hidden) = hidden {
                value["hidden"] = Value::Bool(hidden);
            }
            if reindexed {
                value["reindexed_since_search"] = Value::Bool(true);
            }
            if entry.stream.starts_with("agent-memory-") {
                let origin = memory_hit_origin(journal_root, &entry.path, &entry.stream)
                    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
                value["origin"] = public_memory_origin(&origin);
            }
            if !subjects[0].segments.is_empty() {
                value["segments"] = Value::Array(subjects[0].segments.clone());
            }
            if let Some(ref act_record) = record {
                let mut media_cache = solstone_core_facets::ActivityMediaCache::new();
                let projected = crate::activity_media::project_activity_media(
                    journal_root,
                    principal,
                    snapshot,
                    act_record,
                    &mut media_cache,
                );
                if !projected.is_empty() {
                    value["media"] = Value::Array(projected);
                }
            }
            if subjects[0].more_segments {
                value["more_segments"] = Value::Bool(true);
            }
            // A photo's description arrives with the photo itself: the photos
            // kind that admitted the description admits its picture.
            let picture_size = request.size.unwrap_or_default();
            let mut picture = None;
            let mut resource_link = None;
            if photo {
                let (mut state, kept) =
                    crate::photo_picture::photo_picture(journal_root, &entry.path, picture_size);
                if let Some(kept) = kept {
                    let link = crate::resources::entry_picture_link(
                        &request.reference,
                        &entry.day,
                        crate::resources::EntryPictureKind::Photo,
                        picture_size,
                        &kept.jpeg,
                    );
                    state["resource_uri"] = json!(link.uri);
                    resource_link = Some(link);
                    picture = Some(kept.jpeg);
                }
                value["picture"] = state;
            }
            if let Some(folder) = crate::screen_picture::import_folder(&entry.path) {
                let kind = solstone_core_format::content::kinds::picture_permission(
                    &entry.path,
                    AdmittedCategory::Screenshots,
                );
                let (mut info, image) = if snapshot.categories.contains(&kind) {
                    crate::screen_picture::imported(journal_root, folder, picture_size)
                } else {
                    (
                        json!({"state":"not_allowed","message":kind_refusal(kind)}),
                        None,
                    )
                };
                if !live_allows(journal_root, &boundary, &entry.path, Some(&entry.stream))
                    || !crate::source_release::check_indexed_source_release(
                        journal_root,
                        &entry.path,
                    )
                {
                    return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
                }
                if let Some(ref jpeg) = image {
                    let link = crate::resources::entry_picture_link(
                        &request.reference,
                        &entry.day,
                        crate::resources::EntryPictureKind::Screenshot,
                        picture_size,
                        jpeg,
                    );
                    info["resource_uri"] = json!(link.uri);
                    resource_link = Some(link);
                }
                value["picture"] = info;
                picture = image;
            }
            if let Some(day) = location_file_day(&entry.path)
                && let Some(precision) = snapshot.places_precision()
            {
                value["places_precision"] = json!(precision.wire_value());
                if let Some((store, day_loc)) =
                    crate::tools::week::activity_locations(journal_root, day)
                    && let Some((items, fixes_truncated)) =
                        crate::places_view::build_fetch_day_places(&store, &day_loc, precision)
                {
                    value["items"] = Value::Array(items);
                    if fixes_truncated {
                        value["fixes_truncated"] = Value::Bool(true);
                    }
                }
            }
            let target = format!("{}#{}", entry.path, entry.idx);
            let mut prepared = Prepared::new(value, 1, vec![target]).served_as_is(served_as_is);
            prepared.images.extend(picture);
            prepared.resource_links.extend(resource_link);
            Ok(prepared)
        }
        ReferenceTarget::Activity(act_ref) => fetch_activity_with_links(
            journal_root,
            principal,
            snapshot,
            &act_ref.into(),
            segment_links,
            owner_links,
        ),
        #[cfg(feature = "social-memory-dev")]
        ReferenceTarget::SharedExperience { id } => {
            crate::shared::fetch(journal_root, snapshot, &id, &request.reference)
                .map_err(DispatchError::Tool)
        }
        ReferenceTarget::Experience(exp_ref) => {
            let Some((record, facet_title, admitted_dirs)) =
                crate::experiences::live_experience_for_ref(journal_root, snapshot, &exp_ref)
            else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            let hydrated = solstone_core_facets::hydrate_experience(journal_root, record, None);
            let value = crate::experiences::filter_hydrated_experience(
                journal_root,
                snapshot,
                &admitted_dirs,
                &hydrated,
                &facet_title,
                Some(request.reference.clone()),
            );
            let target = format!(
                "experience:{}/{}/{}",
                exp_ref.facet_dir, exp_ref.anchor_day, exp_ref.experience_id
            );
            Ok(Prepared::new(value, 1, vec![target]))
        }
        ReferenceTarget::LocationDay(location_day) => {
            let Some(precision) = snapshot.places_precision() else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            if !solstone_core_journal_io::is_day_key(&location_day.day) {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }
            let today = solstone_core_time::day_key(
                Timestamp::now()
                    .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
                    .date(),
            );
            if location_day.day > today {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }
            let Some((store, day_loc)) =
                crate::tools::week::activity_locations(journal_root, &location_day.day)
            else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            let Some((items, fixes_truncated)) =
                crate::places_view::build_fetch_day_places(&store, &day_loc, precision)
            else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            let text = solstone_core_location::projection::render_day_document(&day_loc, &store);
            let mut value = json!({
                "title": entry_title(&location_day.day),
                "date": location_day.day,
                "text": text,
                "content_kind": AdmittedCategory::Places.as_str(),
                "places_precision": precision.wire_value(),
                "items": items,
            });
            if fixes_truncated {
                value["fixes_truncated"] = Value::Bool(true);
            }
            crate::journal_links::attach(
                journal_root,
                &mut value,
                solstone_core_journal_link::Place::Day {
                    day: location_day.day.clone(),
                },
            );
            let target = format!("location:{}", location_day.day);
            Ok(Prepared::new(value, 1, vec![target]))
        }
        _ => Err(DispatchError::Tool(ToolError::ReferenceNotFound)),
    }
}

/// An activity fetched by reference: its record as this connection's own
/// list shows it now.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn fetch_activity(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    address: &crate::references::ActivityAddress,
) -> Result<Prepared, DispatchError> {
    let mut owner_links = crate::journal_links::Recordings::default();
    let mut segment_links = SegmentLinkContext::new(journal_root, snapshot);
    fetch_activity_with_links(
        journal_root,
        principal,
        snapshot,
        address,
        segment_links.as_mut(),
        &mut owner_links,
    )
}

fn fetch_activity_with_links(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    address: &crate::references::ActivityAddress,
    segment_links: Option<&mut SegmentLinkContext>,
    owner_links: &mut crate::journal_links::Recordings,
) -> Result<Prepared, DispatchError> {
    // Hidden, superseded, out of scope and gone all read as not found.
    let seen = crate::may_see::activity_at(
        journal_root,
        snapshot,
        &address.facet,
        &address.day,
        &address.record_identity,
        address.file_digest.as_deref(),
    )
    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
    let place = seen.place;
    let record = match seen.record {
        crate::may_see::SeenRecord::Body(body) => {
            return fetch_body_face(
                journal_root,
                snapshot,
                &place.facet_dir,
                &place.day,
                &address.record_identity,
                &place.rel_path,
                &body,
            );
        }
        crate::may_see::SeenRecord::Activity(record) => record,
    };
    let owner = crate::people_view::OwnerIdentity::load(journal_root);
    let cleaned = crate::tools::activities::clean_activity_record_for_wire_with_owner(
        record.clone(),
        Some(&owner),
    );
    let text = literal_record_text(cleaned)?;

    #[cfg(feature = "test-hooks")]
    crate::source_freeze_barrier::checkpoint(crate::source_freeze_barrier::FreezePoint::Before);
    let allowed =
        crate::source_release::check_indexed_source_release(journal_root, &place.rel_path);
    let mut subjects = [LinkSubject {
        path: &place.rel_path,
        idx: 0,
        text: &text,
        segments: Vec::new(),
        more_segments: false,
        activity_record: Some(&record),
    }];
    let mut checker = LiveTranscriptPages::new(
        ConnectionPossibleNames::new(journal_root, snapshot),
        snapshot,
    );
    let mut response_checks = 0;
    if allowed && let Some(ctx) = segment_links {
        issue_segment_links_with_context(
            journal_root,
            principal,
            snapshot,
            &mut subjects,
            48,
            48,
            &mut response_checks,
            &mut checker,
            ctx,
            owner_links,
        );
    }
    #[cfg(feature = "test-hooks")]
    crate::source_freeze_barrier::checkpoint(crate::source_freeze_barrier::FreezePoint::After);

    if !allowed {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }

    let activity_content_kind = if solstone_core_format::content::is_strava_reading(&record) {
        AdmittedCategory::Body
    } else {
        AdmittedCategory::Facets
    };
    let mut value = json!({
        "title": entry_title(&place.day),
        "date": place.day,
        "text": text,
        "content_kind": activity_content_kind.as_str(),
    });
    if let Some(stream) = record
        .get("stream")
        .and_then(Value::as_str)
        .filter(|stream| !stream.is_empty())
    {
        value["source"] = json!(source_label(&source_labels(journal_root), stream));
    }
    if !subjects[0].segments.is_empty() {
        value["segments"] = Value::Array(subjects[0].segments.clone());
    }
    if subjects[0].more_segments {
        value["more_segments"] = Value::Bool(true);
    }
    let mut media_cache = solstone_core_facets::ActivityMediaCache::new();
    let projected_media = crate::activity_media::project_activity_media(
        journal_root,
        principal,
        snapshot,
        &record,
        &mut media_cache,
    );
    if !projected_media.is_empty() {
        value["media"] = Value::Array(projected_media);
    }
    let target = format!("{}#{}", place.rel_path, address.record_identity);
    Ok(Prepared::new(value, 1, vec![target]).served_as_is(&["text", "resource_uri"]))
}

/// A body record fetched by reference: the group it is in, as this connection
/// may read it. Any member's reference, a former anchor's included, reaches the
/// group. A record whose window this connection can't read is not found.
fn fetch_body_face(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    facet_dir: &str,
    day: &str,
    record_identity: &str,
    rel_path: &str,
    record: &Map<String, Value>,
) -> Result<Prepared, DispatchError> {
    let face = body_face_for(journal_root, snapshot, facet_dir, day, record)?;
    // A hidden group is not found, as a missing one isn't.
    if face.hidden {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    // A source app names itself, so every value is a third party's text: served
    // literal, as a capture record is.
    let Value::Object(item) = solstone_core_location::body_records::face_json(&face) else {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    };
    let text = literal_record_text(item)?;
    let value = json!({
        "title": entry_title(&face.anchor.day),
        "date": face.anchor.day,
        "text": text,
        "content_kind": AdmittedCategory::Body.as_str(),
    });
    let mut targets = vec![format!("{rel_path}#{record_identity}")];
    crate::body_source::name_windows(&mut targets, crate::body_source::face_windows(&face));
    Ok(Prepared::new(value, 1, targets).served_as_is(&["text"]))
}

/// The face a body record is shown under for this connection.
pub(crate) fn body_face_for(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    facet_dir: &str,
    day: &str,
    record: &Map<String, Value>,
) -> Result<solstone_core_location::body_records::Face, DispatchError> {
    // A body record and everything on it is body data.
    if !crate::body_source::holds_body(snapshot) {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    let id = record.get("id").and_then(Value::as_str).unwrap_or_default();
    let gate = crate::body_source::window_gate(journal_root, snapshot);
    // Every day the record's group can show under, grouped once.
    let anchor_day = day.to_owned();
    let days = solstone_core_location::body_records::days_after(day);
    let from = days
        .iter()
        .min()
        .map_or(&anchor_day, |day| day.min(&anchor_day));
    let to = days
        .iter()
        .max()
        .map_or(&anchor_day, |day| day.max(&anchor_day));
    solstone_core_location::body_records::body_faces_range(
        journal_root,
        facet_dir,
        from,
        to,
        Some(&gate),
        true,
    )
    .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
    .into_values()
    .flatten()
    .find(|face| face.members.iter().any(|member| member.id == id))
    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))
}

fn memory_hit_origin(journal_root: &Path, path: &str, stream: &str) -> Option<Origin> {
    let component = stream.strip_prefix("agent-memory-")?;
    let Ok(source_key) = SourceKey::parse(format!("sha256:{component}")) else {
        return None;
    };
    let parts = path
        .strip_prefix("chronicle/")
        .unwrap_or(path)
        .split('/')
        .collect::<Vec<_>>();
    let [day, path_stream, segment, note] = parts.as_slice() else {
        return None;
    };
    if *note != "note.txt" || *path_stream != stream {
        return None;
    }
    let coordinate = Coordinate {
        day: (*day).to_owned(),
        stream: stream.to_owned(),
        segment: (*segment).to_owned(),
    };
    let live = match read_original(journal_root, &source_key, &coordinate) {
        OriginalRead::Ready {
            bytes,
            origin,
            ready,
        } => (bytes, origin, ready),
        _ => return None,
    };
    let connection = match open_own_memory_index(journal_root, std::time::Duration::from_secs(5)) {
        Ok(connection) => connection,
        Err(OwnMemoryOpenError::Pending | OwnMemoryOpenError::Unavailable) => return None,
    };
    let row = read_own_memory_row(&connection, source_key.as_str(), path)
        .ok()
        .flatten()?;
    memory_row_matches_original(&row, &source_key, &coordinate, &live.0, &live.1, &live.2)
        .then_some(live.1)
}

fn public_memory_origin(origin: &Origin) -> Value {
    json!({"kind": origin.kind, "creation_label": origin.creation_label, "created_at": solstone_core_time::utc_iso(origin.created_at)})
}

fn list_facets(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedListFacets,
) -> Result<Prepared, DispatchError> {
    let cursor = request
        .cursor
        .as_deref()
        .map(|token| {
            let ReferenceTarget::FacetList(cursor) = codec()
                .resolve(
                    token,
                    ReferenceKind::FacetList,
                    principal.connection,
                    snapshot.generation,
                )
                .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
            else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            Ok(cursor)
        })
        .transpose()?;

    let include_details = snapshot.categories.contains(&AdmittedCategory::Facets);
    let mut facets = available_facets(journal_root, snapshot)?;
    facets.sort_by(|(id_a, _, _), (id_b, _, _)| id_a.cmp(id_b));

    if let Some(cursor) = cursor.as_ref() {
        facets.retain(|(id, _, _)| id > &cursor.last_facet_id);
    }

    let has_more = facets.len() > request.limit;
    let page = facets.into_iter().take(request.limit).collect::<Vec<_>>();
    let last_facet_id = page.last().map(|(id, _, _)| id.clone());

    let mut targets = Vec::new();
    let values = page
        .into_iter()
        .map(|(id, name, declaration)| {
            let title = declaration.as_ref().map_or_else(
                || name.clone(),
                |value| {
                    if value.title.is_empty() {
                        name.clone()
                    } else {
                        value.title.clone()
                    }
                },
            );
            targets.push(format!("facet:{id}"));
            if include_details {
                json!({
                    "id": id,
                    "name": title,
                    "description": declaration.as_ref().map(|item| item.description.clone()).unwrap_or_default(),
                })
            } else {
                json!({"id": id, "name": title})
            }
        })
        .collect::<Vec<_>>();

    let next_cursor = if has_more {
        if let Some(last_facet_id) = last_facet_id {
            Some(
                codec()
                    .mint(
                        principal.connection,
                        snapshot.generation,
                        ReferenceTarget::FacetList(FacetListCursor { last_facet_id }),
                    )
                    .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?,
            )
        } else {
            None
        }
    } else {
        None
    };

    let count = values.len();
    let mut response_val = json!({"facets": values});
    if let Some(next_cursor) = next_cursor {
        response_val["next_cursor"] = json!(next_cursor);
    }
    Ok(Prepared::new(response_val, count, targets).when_empty(LIST_FACETS_EMPTY))
}

pub(crate) fn read_scoped_entities(
    journal_root: &Path,
    facet_dir: &str,
) -> Result<Vec<solstone_core_facets::ScopedFacetEntity>, DispatchError> {
    let identities = solstone_core_facets::read_identity_map(journal_root)
        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    read_scoped_entities_resolved(journal_root, facet_dir, &identities)
}

/// [`read_scoped_entities`] against one request's read of the identity map.
pub(crate) fn read_scoped_entities_resolved(
    journal_root: &Path,
    facet_dir: &str,
    identities: &solstone_core_facets::EntityIdentityMap,
) -> Result<Vec<solstone_core_facets::ScopedFacetEntity>, DispatchError> {
    let mut entities = solstone_core_facets::list_scoped_facet_entities_with_resolved_ids(
        journal_root,
        facet_dir,
        false,
        false,
        &identities.resolved,
    )
    .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    // Legacy folders can name the same facet relationship. Match the link
    // owner's preference: the folder named by the entity id, then name order.
    entities.sort_by(|a, b| {
        a.entity_id
            .cmp(&b.entity_id)
            .then_with(|| {
                (a.relationship_dir != a.entity_id).cmp(&(b.relationship_dir != b.entity_id))
            })
            .then_with(|| a.relationship_dir.cmp(&b.relationship_dir))
    });
    entities.dedup_by(|a, b| a.entity_id == b.entity_id);
    Ok(entities)
}

pub(crate) fn owner_today_day_key(journal_root: &Path) -> String {
    solstone_core_time::day_key(
        Timestamp::now()
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal_root))
            .date(),
    )
}

fn parse_relationship_last_seen_day(relationship: &Value) -> Option<String> {
    let raw = relationship.get("last_seen")?.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    crate::tools::normalize_day(Some(raw.to_owned()))
        .ok()
        .flatten()
}

fn has_non_empty_description(relationship: &Value) -> bool {
    relationship
        .get("description")
        .and_then(Value::as_str)
        .is_some_and(|text| !text.trim().is_empty())
}

/// Which entity a bare name is, by the name as [`fold_literal`] writes it. A
/// name more than one entity has is no one's.
#[derive(Default)]
struct NamedEntities {
    any: BTreeMap<String, Option<String>>,
    /// The same without places: someone taking part is never a place, so a
    /// friend called Austin doesn't put the owner's day in the city.
    not_places: BTreeMap<String, Option<String>>,
}

impl NamedEntities {
    fn add(&mut self, item: &solstone_core_facets::ScopedFacetEntity) {
        let folded = fold_literal(&entity_name(&item.identity));
        if folded.is_empty() {
            return;
        }
        let claim = |names: &mut BTreeMap<String, Option<String>>| {
            names
                .entry(folded.clone())
                .and_modify(|held| {
                    if held.as_ref() != Some(&item.entity_id) {
                        *held = None;
                    }
                })
                .or_insert_with(|| Some(item.entity_id.clone()));
        };
        claim(&mut self.any);
        if !is_place(&item.identity) {
            claim(&mut self.not_places);
        }
    }

    /// The entity mentioned by this name.
    fn mentioned(&self, name: &str) -> Option<&String> {
        self.any.get(&fold_literal(name))?.as_ref()
    }

    /// The entity that took part under this name.
    fn taking_part(&self, name: &str) -> Option<&String> {
        self.not_places.get(&fold_literal(name))?.as_ref()
    }
}

fn is_place(identity: &Value) -> bool {
    solstone_core_entity::entity_type_is_place(identity.get("type").and_then(Value::as_str))
}

/// The id a participant was written down with, unless it's one of `places`, the
/// ids of all the journal's places: the owner may have made the entity a place
/// since. Then only the name still says who it was.
fn someone_taking_part<'a>(
    entry: &'a Map<String, Value>,
    places: &BTreeSet<String>,
) -> Option<&'a str> {
    entry
        .get("entity_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty() && !places.contains(*id))
}

/// The folded names of everyone taking part in an activity. Its list of names
/// has them too, with no types, so one of these there isn't a place coming up.
fn names_taking_part(record: &Map<String, Value>) -> BTreeSet<String> {
    record
        .get("participation")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.get("name").and_then(Value::as_str))
        .map(fold_literal)
        .collect()
}

/// For facet-entity links not yet qualified by dated observations or `last_seen`
/// on or before `effective_day_to`, find the latest day `<= effective_day_to` on
/// which an admitted non-hidden, non-body activity in that facet references the
/// entity.
///
/// Only called when the connection holds `AdmittedCategory::Facets`.
fn latest_activity_day_for_unresolved_entities(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    effective_day_to: &str,
    all_entities: &[(String, String, solstone_core_facets::ScopedFacetEntity)],
    unresolved_by_facet: &BTreeMap<String, (String, BTreeSet<String>)>,
    places: &BTreeSet<String>,
) -> Result<BTreeMap<(String, String), String>, DispatchError> {
    let mut found: BTreeMap<(String, String), String> = BTreeMap::new();
    if unresolved_by_facet.is_empty() || !snapshot.categories.contains(&AdmittedCategory::Facets) {
        return Ok(found);
    }

    // Build per-facet unambiguous folded-name -> entity_id lookup across ALL
    // scoped entities in each facet so bare names never falsely match across
    // collisions, and track Person vs non-Person types so active_entities /
    // sense.json fallback never qualifies a Person without participation.
    let mut names_by_facet: BTreeMap<&str, NamedEntities> = BTreeMap::new();
    let mut is_person_by_id: BTreeMap<String, bool> = BTreeMap::new();
    for (facet_id, _, item) in all_entities {
        let kind = item
            .identity
            .get("type")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let is_person = kind.is_none_or(|k| k.eq_ignore_ascii_case("person"));
        is_person_by_id
            .entry(item.entity_id.clone())
            .or_insert(is_person);
        if unresolved_by_facet.contains_key(facet_id) {
            names_by_facet
                .entry(facet_id.as_str())
                .or_default()
                .add(item);
        }
    }

    let mut entity_resolver =
        crate::tools::activities::ActivityEntityResolver::new(journal_root, snapshot);

    for (facet_id, (facet_dir, unresolved)) in unresolved_by_facet {
        let mut remaining = unresolved.clone();
        if remaining.is_empty() {
            continue;
        }
        let unique_names = names_by_facet.get(facet_id.as_str());
        let mut stems = solstone_core_facets::list_activity_day_stems(journal_root, facet_dir)
            .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
        stems.retain(|day| day.as_str() <= effective_day_to);
        stems.sort_by(|a, b| b.cmp(a));

        for day in stems {
            let rows =
                solstone_core_facets::read_activity_records_strict(journal_root, facet_dir, &day)
                    .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
            let judged =
                crate::may_see::ActivityDay::new(journal_root, snapshot, facet_dir, &day, &rows);
            for record in &rows {
                if judged.shows(record) != crate::may_see::Shown::Yes
                    || solstone_core_facets::is_body_record(record)
                {
                    continue;
                }
                if let Some(entries) = record.get("participation").and_then(Value::as_array) {
                    for entry in entries.iter().filter_map(Value::as_object) {
                        if let Some(eid) = someone_taking_part(entry, places) {
                            if remaining.remove(eid) {
                                found.insert((facet_id.clone(), eid.to_owned()), day.clone());
                            }
                        } else if let Some(name) = entry
                            .get("name")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            && let Some(eid) =
                                unique_names.and_then(|names| names.taking_part(name))
                            && remaining.remove(eid.as_str())
                        {
                            found.insert((facet_id.clone(), eid.clone()), day.clone());
                        }
                    }
                }
                if remaining
                    .iter()
                    .any(|eid| !is_person_by_id.get(eid).copied().unwrap_or(true))
                {
                    let taking_part = names_taking_part(record);
                    for token in entity_resolver.resolve_record(facet_dir, &day, record) {
                        let of_someone = taking_part.contains(&fold_literal(&token));
                        let resolved_id = if remaining.contains(token.as_str()) {
                            Some(token)
                        } else {
                            unique_names
                                .and_then(|names| names.mentioned(&token))
                                .filter(|eid| remaining.contains(eid.as_str()))
                                .cloned()
                        };
                        let Some(eid) = resolved_id else {
                            continue;
                        };
                        if is_person_by_id.get(&eid).copied().unwrap_or(true)
                            || (of_someone && places.contains(eid.as_str()))
                        {
                            continue;
                        }
                        if remaining.remove(eid.as_str()) {
                            found.insert((facet_id.clone(), eid), day.clone());
                        }
                    }
                }
                if remaining.is_empty() {
                    break;
                }
            }
            if remaining.is_empty() {
                break;
            }
        }
    }
    Ok(found)
}

enum ObservationLookup {
    None,
    Stats(BTreeMap<String, IndexedObservationStats>),
    Summaries(BTreeMap<String, IndexedObservationSummary>),
}

impl ObservationLookup {
    fn note_count(&self, path: &str) -> usize {
        match self {
            Self::None => 0,
            Self::Stats(map) => map.get(path).map_or(0, |s| s.note_count),
            Self::Summaries(map) => map.get(path).map_or(0, |s| s.note_count),
        }
    }

    fn dated_note_count(&self, path: &str) -> usize {
        match self {
            Self::None => 0,
            Self::Stats(map) => map.get(path).map_or(0, |s| s.dated_note_count),
            Self::Summaries(map) => map.get(path).map_or(0, |s| s.dated_note_count),
        }
    }

    fn latest_day(&self, path: &str) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Stats(map) => map.get(path).and_then(|s| s.latest_day.as_deref()),
            Self::Summaries(map) => map.get(path).and_then(|s| s.latest_day.as_deref()),
        }
    }

    fn summary(&self, path: &str) -> Option<&IndexedObservationSummary> {
        match self {
            Self::Summaries(map) => map.get(path),
            _ => None,
        }
    }
}

#[derive(Default)]
struct EntityActivitySummary {
    present_days: BTreeSet<String>,
    activities: usize,
    corresponded_days: BTreeSet<String>,
    corresponded_activities: usize,
    in_photo_days: BTreeSet<String>,
    in_photo_activities: usize,
}

impl EntityActivitySummary {
    fn first_day(&self) -> Option<&str> {
        self.present_days
            .first()
            .into_iter()
            .chain(self.corresponded_days.first())
            .chain(self.in_photo_days.first())
            .map(String::as_str)
            .min()
    }

    fn last_day(&self) -> Option<&str> {
        self.present_days
            .last()
            .into_iter()
            .chain(self.corresponded_days.last())
            .chain(self.in_photo_days.last())
            .map(String::as_str)
            .max()
    }
}

fn summarize_entity_activities(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    facets_in_scope: &[(String, String)],
    all_entities: &[(String, String, solstone_core_facets::ScopedFacetEntity)],
    page_entity_ids: &BTreeSet<String>,
    cutoff_day: &str,
    places: &BTreeSet<String>,
) -> Result<(BTreeMap<String, EntityActivitySummary>, Vec<String>), DispatchError> {
    if !snapshot.categories.contains(&AdmittedCategory::Facets)
        || facets_in_scope.is_empty()
        || page_entity_ids.is_empty()
    {
        return Ok((BTreeMap::new(), Vec::new()));
    }

    let mut is_person_by_id: BTreeMap<String, bool> = BTreeMap::new();
    let mut names = NamedEntities::default();
    for (_, _, item) in all_entities {
        let kind = item
            .identity
            .get("type")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let is_person = kind.is_none_or(|k| k.eq_ignore_ascii_case("person"));
        is_person_by_id
            .entry(item.entity_id.clone())
            .or_insert(is_person);
        names.add(item);
    }

    struct ScannedActivity {
        day: String,
        facet_dir: String,
        sort_key: (String, String, i64, String),
        record: Map<String, Value>,
    }

    let mut by_day: BTreeMap<String, Vec<ScannedActivity>> = BTreeMap::new();
    let mut read_targets = Vec::new();
    for (facet_id, facet_dir) in facets_in_scope {
        let stems = solstone_core_facets::list_activity_day_stems(journal_root, facet_dir)
            .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
        let mut read_any_in_facet = false;
        for day in stems {
            if day.as_str() > cutoff_day {
                continue;
            }
            let rel_path = format!("facets/{facet_dir}/activities/{day}.jsonl");
            let day_file_bytes =
                crate::activity_admit::read_contained_source(journal_root, &rel_path)
                    .unwrap_or_default();
            if day_file_bytes.is_empty() {
                let rows = solstone_core_facets::read_activity_records_strict(
                    journal_root,
                    facet_dir,
                    &day,
                )
                .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
                if !rows.is_empty() {
                    return Err(DispatchError::Tool(ToolError::FileUnreadable));
                }
                continue;
            }
            let rows =
                solstone_core_facets::read_activity_records_strict(journal_root, facet_dir, &day)
                    .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
            read_any_in_facet = true;
            let judged =
                crate::may_see::ActivityDay::new(journal_root, snapshot, facet_dir, &day, &rows);
            for row in rows {
                if judged.shows(&row) != crate::may_see::Shown::Yes
                    || solstone_core_facets::is_body_record(&row)
                {
                    continue;
                }
                let sort_key = crate::tools::activities::sort_activity_key(&day, facet_id, &row);
                by_day
                    .entry(day.clone())
                    .or_default()
                    .push(ScannedActivity {
                        day: day.clone(),
                        facet_dir: facet_dir.clone(),
                        sort_key,
                        record: row,
                    });
            }
        }
        if read_any_in_facet {
            read_targets.push(format!("facet:{facet_id}/activities"));
        }
    }

    let mut photo_cache = BTreeMap::new();
    let mut entity_resolver =
        crate::tools::activities::ActivityEntityResolver::new(journal_root, snapshot);
    let page_has_non_person = page_entity_ids
        .iter()
        .any(|eid| !is_person_by_id.get(eid).copied().unwrap_or(true));
    let mut summaries: BTreeMap<String, EntityActivitySummary> = BTreeMap::new();
    for (day, mut day_items) in by_day {
        day_items.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));
        let merged = solstone_core_facets::merge_moment_copies(
            day_items,
            |item| item.day.as_str(),
            |item| &item.record,
        );
        for moment in merged {
            let mut best_rank: BTreeMap<String, u8> = BTreeMap::new();
            for copy in std::iter::once(&moment.primary).chain(moment.copies.iter()) {
                let photo_rec = solstone_core_segment::activity_images::is_real_photo_record(
                    journal_root,
                    &day,
                    &copy.record,
                    &mut photo_cache,
                );
                if let Some(entries) = copy.record.get("participation").and_then(Value::as_array) {
                    for entry in entries.iter().filter_map(Value::as_object) {
                        let resolved_id = if let Some(eid) = someone_taking_part(entry, places) {
                            page_entity_ids.contains(eid).then(|| eid.to_owned())
                        } else if let Some(name) = entry
                            .get("name")
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .filter(|s| {
                                !s.is_empty() && !crate::tools::activities::is_unnamed_voice(s)
                            })
                        {
                            names
                                .taking_part(name)
                                .filter(|eid| page_entity_ids.contains(eid.as_str()))
                                .cloned()
                        } else {
                            None
                        };
                        let Some(eid) = resolved_id else {
                            continue;
                        };
                        let role = entry
                            .get("role")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        let rank = match role {
                            "attendee" => 5,
                            "heard" => 4,
                            "corresponded" => 3,
                            "visible" if photo_rec => 2,
                            "visible" => 0,
                            _ => 1,
                        };
                        best_rank
                            .entry(eid)
                            .and_modify(|r| *r = (*r).max(rank))
                            .or_insert(rank);
                    }
                }
                if page_has_non_person {
                    let taking_part = names_taking_part(&copy.record);
                    for token in entity_resolver.resolve_record(&copy.facet_dir, &day, &copy.record)
                    {
                        let of_someone = taking_part.contains(&fold_literal(&token));
                        let resolved_id = if page_entity_ids.contains(token.as_str()) {
                            Some(token)
                        } else {
                            names
                                .mentioned(&token)
                                .filter(|eid| page_entity_ids.contains(eid.as_str()))
                                .cloned()
                        };
                        let Some(eid) = resolved_id else {
                            continue;
                        };
                        if is_person_by_id.get(&eid).copied().unwrap_or(true)
                            || (of_someone && places.contains(eid.as_str()))
                        {
                            continue;
                        }
                        best_rank
                            .entry(eid)
                            .and_modify(|r| *r = (*r).max(5))
                            .or_insert(5);
                    }
                }
            }
            for (eid, rank) in best_rank {
                if rank < 2 {
                    continue;
                }
                let entry = summaries.entry(eid).or_default();
                if rank >= 4 {
                    entry.present_days.insert(day.clone());
                    entry.activities += 1;
                } else if rank == 3 {
                    entry.corresponded_days.insert(day.clone());
                    entry.corresponded_activities += 1;
                } else {
                    entry.in_photo_days.insert(day.clone());
                    entry.in_photo_activities += 1;
                }
            }
        }
    }

    Ok((summaries, read_targets))
}

fn attach_entity_summary_fields(
    row: &mut Value,
    description: Option<&str>,
    notes_count: usize,
    last_seen: Option<&str>,
    facets_permitted: bool,
    activity: Option<&EntityActivitySummary>,
    is_place: bool,
) {
    if let Some(description) = description {
        if description.chars().count() > MAX_ENTITY_SUMMARY_DESCRIPTION_CHARS {
            row["description_truncated"] = json!(true);
        }
        row["description"] = json!(
            description
                .chars()
                .take(MAX_ENTITY_SUMMARY_DESCRIPTION_CHARS)
                .collect::<String>()
        );
    }
    row["notes_count"] = json!(notes_count);
    // A place's days are the days it came up. They have names of their own, so
    // that none reads as a day someone was there.
    if is_place {
        if facets_permitted {
            row["mentioned_days"] = json!(activity.map_or(0, |a| a.present_days.len()));
            row["mentioned_activities"] = json!(activity.map_or(0, |a| a.activities));
            if let Some(first_day) = activity.and_then(EntityActivitySummary::first_day) {
                row["first_mentioned"] = json!(first_day);
            }
        }
        if let Some(day) = last_seen {
            row["last_mentioned"] = json!(day);
        }
        return;
    }
    if let Some(last_seen) = last_seen {
        row["last_seen"] = json!(last_seen);
    }
    if facets_permitted {
        let activity_days = activity.map_or(0, |a| a.present_days.len());
        let activities = activity.map_or(0, |a| a.activities);
        row["activity_days"] = json!(activity_days);
        row["activities"] = json!(activities);
        if let Some(act) = activity {
            if act.corresponded_activities > 0 {
                row["corresponded_days"] = json!(act.corresponded_days.len());
                row["corresponded_activities"] = json!(act.corresponded_activities);
            }
            if act.in_photo_activities > 0 {
                row["in_photo_days"] = json!(act.in_photo_days.len());
                row["in_photo_activities"] = json!(act.in_photo_activities);
            }
            if let Some(first_day) = act.first_day() {
                row["first_day"] = json!(first_day);
            }
            if let Some(last_day) = act.last_day() {
                row["last_day"] = json!(last_day);
            }
        }
    }
}

fn list_entities(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedListEntities,
) -> Result<Prepared, DispatchError> {
    let cursor = request
        .cursor
        .as_deref()
        .map(|token| {
            let ReferenceTarget::EntityList(cursor) = codec()
                .resolve(
                    token,
                    ReferenceKind::EntityList,
                    principal.connection,
                    snapshot.generation,
                )
                .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
            else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            if cursor.facet != request.facet_id
                || cursor.day_to != request.day_to
                || cursor.query != request.query
                || cursor.include_summary != request.include_summary
            {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }
            Ok(cursor)
        })
        .transpose()?;

    // Clamp `day_to` against the owner's today after cursor validation so
    // future cutoffs still obey `NOT_AFTER_TODAY` while preserving exact cursor binding.
    let effective_day_to = request.day_to.as_deref().map(|day_to| {
        let today = owner_today_day_key(journal_root);
        if day_to <= today.as_str() {
            day_to.to_owned()
        } else {
            today
        }
    });

    let facets = available_facets(journal_root, snapshot)?;
    // Read once a facet needs it: it reads every entity in the journal.
    let mut identities = None;
    // Every facet in the effective filter must be read before paging so a malformed relationship fails closed.
    let mut all_entities = Vec::new();
    let mut facets_in_scope = Vec::new();
    // Each facet's folder, which an entity's name is written with.
    let folders: BTreeMap<String, String> = facets
        .iter()
        .map(|(id, dir, _)| (id.clone(), dir.clone()))
        .collect();
    for (facet_id, facet_dir, _) in facets {
        if request.facet_id.as_deref().is_some_and(|id| id != facet_id) {
            continue;
        }
        facets_in_scope.push((facet_id.clone(), facet_dir.clone()));
        if identities.is_none() {
            identities = Some(
                solstone_core_facets::read_identity_map(journal_root)
                    .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?,
            );
        }
        let identities = identities.as_ref().expect("read above");
        let scoped = read_scoped_entities_resolved(journal_root, &facet_dir, identities)?;
        for item in scoped {
            all_entities.push((facet_id.clone(), facet_dir.clone(), item));
        }
    }
    let no_places = BTreeSet::new();
    let places = identities
        .as_ref()
        .map_or(&no_places, |identities| &identities.places);

    let allow_aka = allows_global_aka(snapshot);
    let query_folded = request.query.as_deref().map(fold_literal);
    let mut eligible: Vec<bool> = all_entities
        .iter()
        .map(|(_, _, item)| match query_folded.as_deref() {
            None => true,
            Some(needle) => {
                fold_literal(&entity_name(&item.identity)).contains(needle)
                    || (allow_aka && entity_aka_contains(&item.identity, needle))
            }
        })
        .collect();
    let any_matched = eligible.iter().any(|&matched| matched);

    let obs_lookup = if any_matched && request.include_summary {
        ObservationLookup::Summaries(
            indexed_observation_summaries_by_path(
                journal_root,
                &boundary(
                    snapshot,
                    Some(AdmittedCategory::Entities),
                    request.facet_id.as_deref(),
                ),
                effective_day_to.as_deref(),
                MAX_ENTITY_NOTE_BYTES,
            )
            .map_err(index_error)?,
        )
    } else if any_matched && (request.facet_id.is_none() || effective_day_to.is_some()) {
        ObservationLookup::Stats(
            indexed_observation_stats_by_path(
                journal_root,
                &boundary(
                    snapshot,
                    Some(AdmittedCategory::Entities),
                    request.facet_id.as_deref(),
                ),
                effective_day_to.as_deref(),
            )
            .map_err(index_error)?,
        )
    } else {
        ObservationLookup::None
    };

    let mut activity_latest_day: BTreeMap<(String, String), String> = BTreeMap::new();
    if let Some(cutoff) = effective_day_to.as_deref()
        && any_matched
    {
        let mut unresolved_by_facet: BTreeMap<String, (String, BTreeSet<String>)> = BTreeMap::new();
        for (idx, (facet_id, facet_dir, item)) in all_entities.iter().enumerate() {
            if !eligible[idx] {
                continue;
            }
            let obs_rel =
                solstone_core_facets::facet_links::LinkDirs::for_facet(journal_root, facet_dir)
                    .observations_rel(&item.relationship_dir);
            let has_dated_obs = obs_lookup.dated_note_count(&obs_rel) > 0;
            let has_last_seen = parse_relationship_last_seen_day(&item.relationship)
                .is_some_and(|day| day.as_str() <= cutoff);
            if !has_dated_obs && !has_last_seen {
                unresolved_by_facet
                    .entry(facet_id.clone())
                    .or_insert_with(|| (facet_dir.clone(), BTreeSet::new()))
                    .1
                    .insert(item.entity_id.clone());
            }
        }
        if !unresolved_by_facet.is_empty() {
            // Keep `all_entities` unfiltered so bare-name collision disambiguation
            // across all scoped entities stays intact when `query` is set.
            activity_latest_day = latest_activity_day_for_unresolved_entities(
                journal_root,
                snapshot,
                cutoff,
                &all_entities,
                &unresolved_by_facet,
                places,
            )?;
        }
        for (idx, (facet_id, facet_dir, item)) in all_entities.iter().enumerate() {
            if !eligible[idx] {
                continue;
            }
            let obs_rel =
                solstone_core_facets::facet_links::LinkDirs::for_facet(journal_root, facet_dir)
                    .observations_rel(&item.relationship_dir);
            eligible[idx] = obs_lookup.dated_note_count(&obs_rel) > 0
                || parse_relationship_last_seen_day(&item.relationship)
                    .is_some_and(|day| day.as_str() <= cutoff)
                || activity_latest_day.contains_key(&(facet_id.clone(), item.entity_id.clone()));
        }
    }

    let any_eligible = eligible.iter().any(|&ok| ok);
    let photos_allowed = any_eligible
        && snapshot.categories.contains(&AdmittedCategory::ProfilePics)
        && solstone_core_entities::photos::enabled(journal_root)
            .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    let facets_permitted = snapshot.categories.contains(&AdmittedCategory::Facets);
    let summary_cutoff = request.include_summary.then(|| {
        effective_day_to
            .clone()
            .unwrap_or_else(|| owner_today_day_key(journal_root))
    });
    let entity_type = |identity: &Value| {
        identity
            .get("type")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let relationship_description = |relationship: &Value| {
        relationship
            .get("description")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };

    let mut targets = Vec::new();
    let mut entities = Vec::new();
    let (has_more, last_anchor) = if request.facet_id.is_some() {
        let mut page_indices: Vec<usize> = all_entities
            .iter()
            .enumerate()
            .filter(|(idx, (facet_id, _, item))| {
                eligible[*idx]
                    && cursor.as_ref().is_none_or(|c| {
                        (facet_id.as_str(), item.entity_id.as_str())
                            > (c.last_facet_id.as_str(), c.last_entity_id.as_str())
                    })
            })
            .map(|(idx, _)| idx)
            .collect();
        page_indices.sort_by(|&a, &b| {
            let (f_a, _, item_a) = &all_entities[a];
            let (f_b, _, item_b) = &all_entities[b];
            f_a.cmp(f_b)
                .then_with(|| item_a.entity_id.cmp(&item_b.entity_id))
        });

        let has_more = page_indices.len() > request.limit;
        page_indices.truncate(request.limit);

        let last_anchor = page_indices.last().map(|&idx| {
            let (facet_id, _, item) = &all_entities[idx];
            (facet_id.clone(), item.entity_id.clone())
        });

        let activity_summaries = if let Some(cutoff) = summary_cutoff.as_deref() {
            let page_ids: BTreeSet<String> = page_indices
                .iter()
                .map(|&idx| all_entities[idx].2.entity_id.clone())
                .collect();
            let (summaries, act_targets) = summarize_entity_activities(
                journal_root,
                snapshot,
                &facets_in_scope,
                &all_entities,
                &page_ids,
                cutoff,
                places,
            )?;
            targets.extend(act_targets);
            summaries
        } else {
            BTreeMap::new()
        };

        for idx in page_indices {
            let (facet_id, facet_dir, item) = &all_entities[idx];
            let reference = entity_reference(
                principal,
                snapshot,
                folders.get(facet_id).map(String::as_str),
                EntityReference {
                    facet_id: facet_id.clone(),
                    entity_id: item.entity_id.clone(),
                },
            )?;
            targets.push(format!("facet:{facet_id}/entity:{}", item.entity_id));
            let mut row = json!({
                "name": entity_name(&item.identity),
                "facet": facet_id,
                "reference": reference,
                "has_photo": photos_allowed
                    && solstone_core_entities::photos::has_photo_in_facet(
                        journal_root,
                        &item.entity_dir,
                        facet_dir,
                    )
                    .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?,
            });
            if let Some(kind) = entity_type(&item.identity) {
                row["type"] = json!(kind);
            }
            if request.include_summary {
                let obs_rel =
                    solstone_core_facets::facet_links::LinkDirs::for_facet(journal_root, facet_dir)
                        .observations_rel(&item.relationship_dir);
                let obs_summary = obs_lookup.summary(&obs_rel);
                let notes_count = obs_summary.map_or(0, |s| {
                    s.cleaned_notes.len().saturating_add(s.oversized_count)
                });
                if notes_count > 0 {
                    targets.push(obs_rel.clone());
                }
                let obs_day = obs_summary.and_then(|s| s.latest_day.as_deref());
                let rel_day = parse_relationship_last_seen_day(&item.relationship).filter(|day| {
                    effective_day_to
                        .as_deref()
                        .is_none_or(|cutoff| day.as_str() <= cutoff)
                });
                let act_summary = activity_summaries.get(&item.entity_id);
                let act_day = act_summary
                    .and_then(EntityActivitySummary::last_day)
                    .or_else(|| {
                        activity_latest_day
                            .get(&(facet_id.clone(), item.entity_id.clone()))
                            .map(String::as_str)
                    });
                let last_seen = obs_day
                    .into_iter()
                    .chain(rel_day.as_deref())
                    .chain(act_day)
                    .max();
                let desc = relationship_description(&item.relationship);
                attach_entity_summary_fields(
                    &mut row,
                    desc.as_deref(),
                    notes_count,
                    last_seen,
                    facets_permitted,
                    act_summary,
                    is_place(&item.identity),
                );
            }
            crate::journal_links::attach(
                journal_root,
                &mut row,
                solstone_core_journal_link::Place::Person {
                    id: item.entity_id.clone(),
                },
            );
            entities.push(row);
        }
        (has_more, last_anchor)
    } else {
        // Without a facet filter, collapse multi-facet entities into one row per
        // global entity id across this connection's allowed qualifying facets,
        // choosing the primary reference deterministically by photo availability,
        // admitted note count, latest dated evidence, description presence, and
        // facet id ascending as the final tie-breaker.
        type FacetPrimaryRank = (bool, usize, Option<String>, bool, std::cmp::Reverse<String>);
        let mut grouped: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (idx, (_, _, item)) in all_entities.iter().enumerate() {
            if eligible[idx] {
                grouped.entry(item.entity_id.clone()).or_default().push(idx);
            }
        }

        let mut deduped: Vec<(String, Vec<usize>)> = grouped
            .into_iter()
            .filter(|(entity_id, _)| {
                cursor
                    .as_ref()
                    .is_none_or(|c| entity_id.as_str() > c.last_entity_id.as_str())
            })
            .collect();

        let has_more = deduped.len() > request.limit;
        deduped.truncate(request.limit);

        let last_anchor = deduped
            .last()
            .map(|(entity_id, _)| (String::new(), entity_id.clone()));

        let activity_summaries = if let Some(cutoff) = summary_cutoff.as_deref() {
            let page_ids: BTreeSet<String> = deduped
                .iter()
                .map(|(entity_id, _)| entity_id.clone())
                .collect();
            let (summaries, act_targets) = summarize_entity_activities(
                journal_root,
                snapshot,
                &facets_in_scope,
                &all_entities,
                &page_ids,
                cutoff,
                places,
            )?;
            targets.extend(act_targets);
            summaries
        } else {
            BTreeMap::new()
        };

        for (entity_id, mut entry_indices) in deduped {
            entry_indices.sort_by(|&a, &b| all_entities[a].0.cmp(&all_entities[b].0));
            let mut per_facet = Vec::with_capacity(entry_indices.len());
            let mut ranks: Vec<(usize, FacetPrimaryRank)> = Vec::with_capacity(entry_indices.len());
            let mut primary_pos = 0usize;
            let mut best_rank: Option<FacetPrimaryRank> = None;
            let mut found_photo = false;
            let mut merged_notes: BTreeSet<&str> = BTreeSet::new();
            let mut merged_oversized: usize = 0;
            let mut merged_last_seen: Option<String> = None;

            for (pos, &entry_idx) in entry_indices.iter().enumerate() {
                let (facet_id, facet_dir, item) = &all_entities[entry_idx];
                let has_facet_photo = photos_allowed
                    && solstone_core_entities::photos::has_photo_in_facet(
                        journal_root,
                        &item.entity_dir,
                        facet_dir,
                    )
                    .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
                found_photo = found_photo || has_facet_photo;
                let obs_rel =
                    solstone_core_facets::facet_links::LinkDirs::for_facet(journal_root, facet_dir)
                        .observations_rel(&item.relationship_dir);
                let note_count = obs_lookup.note_count(&obs_rel);
                let obs_day = obs_lookup.latest_day(&obs_rel);
                if request.include_summary
                    && let Some(summary) = obs_lookup.summary(&obs_rel)
                {
                    if !summary.cleaned_notes.is_empty() || summary.oversized_count > 0 {
                        targets.push(obs_rel.clone());
                    }
                    for note in &summary.cleaned_notes {
                        merged_notes.insert(note.as_str());
                    }
                    merged_oversized = merged_oversized.saturating_add(summary.oversized_count);
                }
                let rel_day = parse_relationship_last_seen_day(&item.relationship).filter(|day| {
                    effective_day_to
                        .as_deref()
                        .is_none_or(|cutoff| day.as_str() <= cutoff)
                });
                let act_day = activity_latest_day
                    .get(&(facet_id.clone(), entity_id.clone()))
                    .map(String::as_str);
                let latest_day = obs_day
                    .into_iter()
                    .chain(rel_day.as_deref())
                    .chain(act_day)
                    .max()
                    .map(str::to_owned);
                if let Some(ref day) = latest_day
                    && merged_last_seen
                        .as_deref()
                        .is_none_or(|current| day.as_str() > current)
                {
                    merged_last_seen = Some(day.clone());
                }
                let rank: FacetPrimaryRank = (
                    has_facet_photo,
                    note_count,
                    latest_day,
                    has_non_empty_description(&item.relationship),
                    std::cmp::Reverse(facet_id.clone()),
                );
                if best_rank.as_ref().is_none_or(|best| rank > *best) {
                    best_rank = Some(rank.clone());
                    primary_pos = pos;
                }
                ranks.push((entry_idx, rank));
                let reference = entity_reference(
                    principal,
                    snapshot,
                    folders.get(facet_id).map(String::as_str),
                    EntityReference {
                        facet_id: facet_id.clone(),
                        entity_id: entity_id.clone(),
                    },
                )?;
                targets.push(format!("facet:{facet_id}/entity:{entity_id}"));
                per_facet.push((facet_id.clone(), reference));
            }

            let primary_item = &all_entities[entry_indices[primary_pos]].2;
            let (primary_facet, primary_ref) = &per_facet[primary_pos];
            let facet_ids: Vec<String> = per_facet.iter().map(|(fid, _)| fid.clone()).collect();
            let mut row = json!({
                "name": entity_name(&primary_item.identity),
                "facet": primary_facet,
                "facets": facet_ids,
                "reference": primary_ref,
                "has_photo": found_photo,
            });
            if let Some(kind) = entity_type(&primary_item.identity) {
                row["type"] = json!(kind);
            }
            if per_facet.len() > 1 {
                let mut ref_map = Map::new();
                for (fid, reference) in per_facet {
                    ref_map.insert(fid, json!(reference));
                }
                row["facet_references"] = Value::Object(ref_map);
            }
            if request.include_summary {
                // Choose facet-owned description: primary facet first, falling
                // back to the highest-ranked qualifying allowed facet that carries
                // a description. Never read journal-level identity.description or aka.
                let desc = relationship_description(&primary_item.relationship).or_else(|| {
                    ranks
                        .iter()
                        .filter_map(|(entry_idx, rank)| {
                            relationship_description(&all_entities[*entry_idx].2.relationship)
                                .map(|text| (rank, text))
                        })
                        .max_by(|(rank_a, _), (rank_b, _)| rank_a.cmp(rank_b))
                        .map(|(_, text)| text)
                });
                let act_summary = activity_summaries.get(&entity_id);
                if let Some(act_day) = act_summary.and_then(EntityActivitySummary::last_day)
                    && merged_last_seen
                        .as_deref()
                        .is_none_or(|current| act_day > current)
                {
                    merged_last_seen = Some(act_day.to_owned());
                }
                let notes_count = merged_notes.len().saturating_add(merged_oversized);
                attach_entity_summary_fields(
                    &mut row,
                    desc.as_deref(),
                    notes_count,
                    merged_last_seen.as_deref(),
                    facets_permitted,
                    act_summary,
                    is_place(&primary_item.identity),
                );
            }
            crate::journal_links::attach(
                journal_root,
                &mut row,
                solstone_core_journal_link::Place::Person { id: entity_id },
            );
            entities.push(row);
        }
        (has_more, last_anchor)
    };

    let next_cursor = if has_more {
        if let Some((last_facet_id, last_entity_id)) = last_anchor {
            Some(
                codec()
                    .mint(
                        principal.connection,
                        snapshot.generation,
                        ReferenceTarget::EntityList(EntityListCursor {
                            facet: request.facet_id.clone(),
                            day_to: request.day_to.clone(),
                            query: request.query.clone(),
                            include_summary: request.include_summary,
                            last_facet_id,
                            last_entity_id,
                        }),
                    )
                    .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?,
            )
        } else {
            None
        }
    } else {
        None
    };

    let count = entities.len();
    let mut response_val = json!({"entities": entities});
    if let Some(next_cursor) = next_cursor {
        response_val["next_cursor"] = json!(next_cursor);
    }
    Ok(Prepared::new(response_val, count, targets).when_empty(LIST_ENTITIES_EMPTY))
}

#[derive(Clone, Copy)]
struct EntityReadOptions<'a> {
    day_to: Option<&'a str>,
    include_photo: bool,
    all_facets: bool,
    notes_order: EntityNotesOrder,
    cursor: Option<&'a str>,
}

impl Default for EntityReadOptions<'_> {
    fn default() -> Self {
        Self {
            day_to: None,
            include_photo: true,
            all_facets: false,
            notes_order: EntityNotesOrder::default(),
            cursor: None,
        }
    }
}

fn get_entity(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedGetEntity,
) -> Result<Prepared, DispatchError> {
    let options = EntityReadOptions {
        day_to: request.day_to.as_deref(),
        include_photo: request.include_photo,
        all_facets: request.all_facets,
        notes_order: request.notes_order,
        cursor: request.cursor.as_deref(),
    };
    if crate::names::is_name(&request.reference) {
        let (entity_id, facet) = crate::names::parse_entity(&request.reference)
            .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
        return read_entity_with_reference(
            journal_root,
            Some(principal),
            snapshot,
            &facet,
            &entity_id,
            Some(&request.reference),
            options,
        );
    }
    let ReferenceTarget::Entity(reference) = codec()
        .resolve(
            &request.reference,
            ReferenceKind::Entity,
            principal.connection,
            snapshot.generation,
        )
        .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
    else {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    };
    read_entity_with_reference(
        journal_root,
        Some(principal),
        snapshot,
        &reference.facet_id,
        &reference.entity_id,
        Some(&request.reference),
        options,
    )
}

/// One entity as one facet holds it, when this connection's own list of that
/// facet's entities shows it now. `facet` is the facet's id or its folder,
/// matched against the facets this connection reaches.
pub(crate) fn read_entity(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    facet: &str,
    entity_id: &str,
) -> Result<Prepared, DispatchError> {
    read_entity_with_reference(
        journal_root,
        None,
        snapshot,
        facet,
        entity_id,
        None,
        EntityReadOptions::default(),
    )
}

fn read_entity_with_reference(
    journal_root: &Path,
    principal: Option<DispatchPrincipal<'_>>,
    snapshot: &ConnectionReadSnapshot,
    facet: &str,
    entity_id: &str,
    wire_reference: Option<&str>,
    options: EntityReadOptions<'_>,
) -> Result<Prepared, DispatchError> {
    if !snapshot.categories.contains(&AdmittedCategory::Entities) {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    let Some((facet_id, facet_dir)) = crate::may_see::reached_facet(journal_root, snapshot, facet)
    else {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    };

    let offset = if let Some(token) = options.cursor {
        let principal = principal.ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
        let ReferenceTarget::EntityNotes(note_cursor) = codec()
            .resolve(
                token,
                ReferenceKind::EntityNotes,
                principal.connection,
                snapshot.generation,
            )
            .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
        else {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        };
        if note_cursor.facet_id != facet_id
            || note_cursor.entity_id != entity_id
            || note_cursor.all_facets != options.all_facets
            || note_cursor.day_to.as_deref() != options.day_to
            || note_cursor.notes_order != options.notes_order.as_str()
        {
            return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
        }
        note_cursor.offset
    } else {
        0
    };

    let primary_item = read_scoped_entities(journal_root, &facet_dir)?
        .into_iter()
        .find(|item| item.entity_id == entity_id)
        .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;

    let scoped_facets: Vec<(String, String, solstone_core_facets::ScopedFacetEntity)> = if options
        .all_facets
    {
        let allowed = available_facets(journal_root, snapshot)?;
        let identities = solstone_core_facets::read_identity_map(journal_root)
            .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
        let mut collected = Vec::new();
        for (fid, fdir, _) in allowed {
            if fid == facet_id {
                collected.push((fid, fdir, primary_item.clone()));
                continue;
            }
            if let Some(found) = read_scoped_entities_resolved(journal_root, &fdir, &identities)?
                .into_iter()
                .find(|item| item.entity_id == entity_id)
            {
                collected.push((fid, fdir, found));
            }
        }
        collected.sort_by(|a, b| a.0.cmp(&b.0));
        collected
    } else {
        vec![(facet_id.clone(), facet_dir.clone(), primary_item.clone())]
    };

    let mut targets: Vec<String> = scoped_facets
        .iter()
        .map(|(fid, _, _)| format!("facet:{fid}/entity:{entity_id}"))
        .collect();

    // 🔑 Only what the granted facet(s) hold about the entity: relationship(s)
    // and notes inside allowed facets. ⛔ Never journal-level aliases (`aka`),
    // journal-level description, or anything from an ungranted facet.
    let mut value = json!({"name": entity_name(&primary_item.identity)});
    let text = |object: &Value, key: &str| {
        object
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    if let Some(kind) = text(&primary_item.identity, "type") {
        value["type"] = json!(kind);
    }

    if options.all_facets {
        let attached_ids: Vec<&str> = scoped_facets
            .iter()
            .map(|(fid, _, _)| fid.as_str())
            .collect();
        value["facets"] = json!(attached_ids);
        let mut description_truncated = false;
        let mut facet_descriptions = Map::new();
        let mut primary_description = None;
        for (fid, _, item) in &scoped_facets {
            if let Some(description) = text(&item.relationship, "description") {
                if description.chars().count() > MAX_ENTITY_DESCRIPTION_CHARS {
                    description_truncated = true;
                }
                let bounded: String = description
                    .chars()
                    .take(MAX_ENTITY_DESCRIPTION_CHARS)
                    .collect();
                if fid == &facet_id || primary_description.is_none() {
                    primary_description = Some(bounded.clone());
                }
                facet_descriptions.insert(fid.clone(), json!(bounded));
            }
        }
        if description_truncated {
            value["description_truncated"] = json!(true);
        }
        if let Some(description) = primary_description {
            value["description"] = json!(description);
        }
        if !facet_descriptions.is_empty() {
            value["facet_descriptions"] = Value::Object(facet_descriptions);
        }
    } else if let Some(description) = text(&primary_item.relationship, "description") {
        if description.chars().count() > MAX_ENTITY_DESCRIPTION_CHARS {
            value["description_truncated"] = json!(true);
        }
        value["description"] = json!(
            description
                .chars()
                .take(MAX_ENTITY_DESCRIPTION_CHARS)
                .collect::<String>()
        );
    }

    // Notes are read from the index, as `fetch` reads, never from the live file.
    let effective_day_to = options.day_to.map(|req| {
        let today = owner_today_day_key(journal_root);
        if req <= today.as_str() {
            req.to_owned()
        } else {
            today
        }
    });

    struct CollectedNote {
        text: String,
        observed_day: Option<String>,
        facet_id: String,
        idx: i64,
        notes_path: String,
    }

    let mut collected_notes: Vec<CollectedNote> = Vec::new();
    let mut oversized_skipped = false;
    let mut latest_obs_day: Option<String> = None;

    for (fid, fdir, item) in &scoped_facets {
        let notes_path = solstone_core_facets::facet_links::LinkDirs::for_facet(journal_root, fdir)
            .observations_rel(&item.relationship_dir);
        let notes_boundary = boundary(snapshot, Some(AdmittedCategory::Entities), Some(fid));
        let scan = scan_indexed_observation_entries(
            journal_root,
            &notes_boundary,
            &notes_path,
            effective_day_to.as_deref(),
            MAX_ENTITY_NOTE_BYTES,
        )
        .map_err(index_error)?;
        oversized_skipped |= scan.oversized_skipped;
        if let Some(day) = scan.latest_day
            && latest_obs_day
                .as_deref()
                .is_none_or(|current| day.as_str() > current)
        {
            latest_obs_day = Some(day);
        }
        for row in scan.rows {
            if let Some(cleaned) = clean_note_entry(&row.content) {
                collected_notes.push(CollectedNote {
                    text: cleaned,
                    observed_day: row.observed_day,
                    facet_id: fid.clone(),
                    idx: row.idx,
                    notes_path: notes_path.clone(),
                });
            }
        }
    }

    if let Some(cutoff) = effective_day_to.as_deref() {
        let rel_last_seen = scoped_facets
            .iter()
            .filter_map(|(_, _, item)| parse_relationship_last_seen_day(&item.relationship))
            .filter(|day| day.as_str() <= cutoff)
            .max();
        if let Some(last_seen) = rel_last_seen
            .as_deref()
            .into_iter()
            .chain(latest_obs_day.as_deref())
            .max()
        {
            value["last_seen"] = json!(last_seen);
        }
    } else if options.all_facets {
        let rel_last_seen = scoped_facets
            .iter()
            .filter_map(|(_, _, item)| parse_relationship_last_seen_day(&item.relationship))
            .max();
        if let Some(last_seen) = rel_last_seen
            .as_deref()
            .into_iter()
            .chain(latest_obs_day.as_deref())
            .max()
        {
            value["last_seen"] = json!(last_seen);
        } else if let Some(raw) = text(&primary_item.relationship, "last_seen") {
            value["last_seen"] = json!(raw);
        }
    } else if let Some(last_seen) = text(&primary_item.relationship, "last_seen") {
        value["last_seen"] = json!(last_seen);
    }

    // The day a place last came up isn't a day it was seen.
    if is_place(&primary_item.identity)
        && let Some(fields) = value.as_object_mut()
        && let Some(day) = fields.remove("last_seen")
    {
        fields.insert("last_mentioned".to_owned(), day);
    }

    if let Some((connection, segment_path)) = linkedin_connection(
        journal_root,
        snapshot,
        entity_id,
        effective_day_to.as_deref(),
    ) {
        value["linkedin"] = connection;
        targets.push(segment_path);
    }

    if options.all_facets {
        match options.notes_order {
            EntityNotesOrder::Oldest => {
                collected_notes.sort_by(|a, b| {
                    a.observed_day
                        .is_none()
                        .cmp(&b.observed_day.is_none())
                        .then_with(|| a.observed_day.cmp(&b.observed_day))
                        .then_with(|| a.facet_id.cmp(&b.facet_id))
                        .then_with(|| a.idx.cmp(&b.idx))
                });
            }
            EntityNotesOrder::Newest => {
                collected_notes.sort_by(|a, b| {
                    a.observed_day
                        .is_none()
                        .cmp(&b.observed_day.is_none())
                        .then_with(|| b.observed_day.cmp(&a.observed_day))
                        .then_with(|| b.idx.cmp(&a.idx))
                        .then_with(|| a.facet_id.cmp(&b.facet_id))
                });
            }
        }
        let mut seen_notes = BTreeSet::new();
        collected_notes.retain(|note| seen_notes.insert(note.text.clone()));
    } else if options.notes_order == EntityNotesOrder::Newest {
        collected_notes.sort_by(|a, b| {
            a.observed_day
                .is_none()
                .cmp(&b.observed_day.is_none())
                .then_with(|| b.observed_day.cmp(&a.observed_day))
                .then_with(|| b.idx.cmp(&a.idx))
        });
    }

    let notes_total = collected_notes.len();
    let page_notes: Vec<CollectedNote> = collected_notes
        .into_iter()
        .skip(offset)
        .take(MAX_ENTITY_NOTES)
        .collect();
    let has_more = offset.saturating_add(page_notes.len()) < notes_total;

    let mut note_targets = BTreeSet::new();
    let mut notes_list = Vec::with_capacity(page_notes.len());
    for note in page_notes {
        note_targets.insert(note.notes_path);
        notes_list.push(note.text);
    }
    targets.extend(note_targets);

    value["notes"] = json!(notes_list);
    value["notes_total"] = json!(notes_total);
    if has_more || oversized_skipped {
        value["notes_truncated"] = json!(true);
    }
    if has_more && let Some(principal) = principal {
        let next_cursor = codec()
            .mint(
                principal.connection,
                snapshot.generation,
                ReferenceTarget::EntityNotes(EntityNotesCursor {
                    facet_id: facet_id.clone(),
                    entity_id: entity_id.to_owned(),
                    all_facets: options.all_facets,
                    day_to: options.day_to.map(str::to_owned),
                    notes_order: options.notes_order.as_str().to_owned(),
                    offset: offset.saturating_add(notes_list.len()),
                }),
            )
            .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?;
        value["next_cursor"] = json!(next_cursor);
    }

    let mut image = None;
    let mut resource_link = None;
    // The connection's profile pics option, then the owner's switch, read the
    // one way every face reader reads it.
    if snapshot.categories.contains(&AdmittedCategory::ProfilePics)
        && solstone_core_entities::photos::enabled(journal_root)
            .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?
    {
        let mut photo =
            solstone_core_entities::photos::photo(journal_root, entity_id, Some(&facet_dir))
                .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
        let mut photo_wire_ref = wire_reference.map(str::to_owned);
        if photo.jpeg.is_none() && options.all_facets {
            for (fid, fdir, _) in &scoped_facets {
                if fid == &facet_id {
                    continue;
                }
                let candidate =
                    solstone_core_entities::photos::photo(journal_root, entity_id, Some(fdir))
                        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
                if candidate.jpeg.is_some() {
                    photo = candidate;
                    photo_wire_ref = if let Some(principal) = principal {
                        Some(entity_reference(
                            principal,
                            snapshot,
                            Some(fdir.as_str()),
                            EntityReference {
                                facet_id: fid.clone(),
                                entity_id: entity_id.to_owned(),
                            },
                        )?)
                    } else {
                        None
                    };
                    break;
                }
            }
        }
        let mut photo_val = json!({"state": photo.state});
        if options.include_photo {
            image = photo.jpeg.map(|bytes| bounded_photo(&bytes)).transpose()?;
            if let (Some(wire_ref), Some(jpeg)) = (photo_wire_ref.as_deref(), image.as_ref()) {
                let link = crate::resources::entity_profile_pic_link(wire_ref, entity_id, jpeg);
                photo_val["resource_uri"] = json!(link.uri);
                resource_link = Some(link);
            }
        } else if photo.jpeg.is_some()
            && let Some(wire_ref) = photo_wire_ref.as_deref()
        {
            photo_val["resource_uri"] = json!(crate::resources::entity_profile_pic_uri(wire_ref));
        }
        value["photo"] = photo_val;
    }
    let mut prepared =
        Prepared::new(value, 1, targets).served_as_is(&["resource_uri", "next_cursor"]);
    prepared.images.extend(image);
    prepared.resource_links.extend(resource_link);
    Ok(prepared)
}

/// What a LinkedIn import says about a person, for a connection that sees the
/// whole journal and its social media. Each part counts from the day it was true.
fn linkedin_connection(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    entity_id: &str,
    day_to: Option<&str>,
) -> Option<(Value, String)> {
    use solstone_core_entity::linkedin;
    if snapshot.scope != solstone_core_indexer_query::ConnectionScope::WholeJournal
        || !snapshot.categories.contains(&AdmittedCategory::Social)
    {
        return None;
    }
    let shown = |fact: &linkedin::Fact| {
        // Matched by name: a resolved path can be spelled differently from a
        // listed one, on Windows or through a symlinked journal.
        let listed = crate::may_see::segment_at(
            journal_root,
            snapshot,
            &fact.day,
            linkedin::STREAM,
            &fact.segment,
        )
        .ok()?;
        crate::may_see::segment_shown_within(
            journal_root,
            &segment_boundary(snapshot, None)?,
            &FacetDeclarationSet::from_journal(journal_root).ok()?,
            &crate::body_source::BodyHides::read(journal_root),
            &fact.day,
            linkedin::STREAM,
            &fact.segment,
            &listed,
        )?;
        crate::source_release::check_segment_transcript_release(
            journal_root,
            &fact.day,
            linkedin::STREAM,
            &fact.segment,
        )
        .then_some(())
    };
    // A record that can't be read says nothing about anyone.
    let fact = linkedin::fact(journal_root, entity_id).ok()??;
    shown(&fact)?;
    let by = |day: &str| !day.is_empty() && day_to.is_none_or(|cutoff| day <= cutoff);
    if !by(&fact.connection.day) {
        return None;
    }
    let mut value = json!({"connected_day": fact.connection.day});
    let exported = &fact.connection.exported;
    if by(exported) {
        for (name, text) in [
            ("listed_title", &fact.connection.title),
            ("listed_company", &fact.connection.company),
        ] {
            if !text.is_empty() {
                value[name] = json!(text);
                value["listed_as_of"] = json!(exported);
            }
        }
    }
    let path = crate::source_release::segment_rel_dir(&fact.day, linkedin::STREAM, &fact.segment)
        .join(linkedin::CONNECTIONS_PASSAGE)
        .to_string_lossy()
        .replace('\\', "/");
    // It may have been deleted while it was being read.
    shown(&fact)?;
    Some((value, path))
}

fn is_after_cursor(
    day: &str,
    start_seconds: u32,
    stream: &str,
    name: &str,
    cursor: Option<&TranscriptListCursor>,
) -> bool {
    let Some(cursor) = cursor else {
        return true;
    };
    let cursor_start = segment_clock(&cursor.last_name)
        .map(|c| c.start_seconds)
        .unwrap_or(0);
    match day.cmp(&cursor.last_day) {
        std::cmp::Ordering::Greater => false,
        std::cmp::Ordering::Less => true,
        std::cmp::Ordering::Equal => {
            (start_seconds, stream, name)
                > (
                    cursor_start,
                    cursor.last_stream.as_str(),
                    cursor.last_name.as_str(),
                )
        }
    }
}

fn list_transcripts(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedListTranscripts,
) -> Result<Prepared, DispatchError> {
    if request.group_by_speaker {
        return crate::tools::speaker_counts::read(journal_root, snapshot, &request);
    }
    if request.summary {
        return crate::tools::transcripts::execute_summary(journal_root, snapshot, &request);
    }
    let cursor = request
        .cursor
        .as_deref()
        .map(|token| {
            let ReferenceTarget::TranscriptList(cursor) = codec()
                .resolve(
                    token,
                    ReferenceKind::TranscriptList,
                    principal.connection,
                    snapshot.generation,
                )
                .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
            else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            if cursor.day != request.day
                || cursor.day_from != request.day_from
                || cursor.day_to != request.day_to
                || cursor.time_from != request.time_from
                || cursor.time_to != request.time_to
                || cursor.facet != request.facet_id
                || cursor.source != request.source
                || cursor.kind != request.kind
                || cursor.speaker != request.speaker
            {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }
            Ok(cursor)
        })
        .transpose()?;
    let speakers = solstone_core_talent_runtime::agent_speakers(journal_root);
    let speaker_filter = request
        .speaker
        .as_deref()
        .map(|raw| {
            crate::speaker_filter::resolve_speaker_filter(
                journal_root,
                principal,
                snapshot,
                request.facet_id.as_deref(),
                speakers.as_ref(),
                raw,
            )
        })
        .transpose()?;
    // A body source's label lists that source's windows, its own way. Any
    // other label a list shows narrows this list to the segments it names.
    let mut source_filter: Option<crate::segment_span::SourceFilter> = None;
    if let Some(source) = request.source.as_deref() {
        if crate::body_source::is_body_source(journal_root, source) {
            return crate::body_source::list_source(
                journal_root,
                principal,
                snapshot,
                &request,
                source,
                cursor.as_ref(),
            );
        }
        let filter = crate::segment_span::SourceFilter::new(journal_root, source);
        // A label that names nothing here is said so, with nothing claimed
        // about the day.
        if let Some(day) = request.day.as_deref()
            && !crate::segment_span::day_holds_readable(journal_root, snapshot, day, &filter)?
        {
            return Ok(Prepared::new(json!({ "transcripts": [] }), 0, Vec::new())
                .when_empty(crate::body_source::NOTHING_READABLE));
        }
        // A kind belongs to a body source's entries. Said only of a source
        // this connection already reads.
        if request.kind.is_some() {
            return Err(DispatchError::Tool(ToolError::SourceArguments));
        }
        source_filter = Some(filter);
    }

    // A segment is read as what it is: a body window under body, any other
    // under transcripts. One of them may be all this connection holds.
    let segments_boundary = segment_boundary(snapshot, request.facet_id.as_deref());
    // Body windows and workouts are counted under body alone. Without it, what
    // would have been counted is said to need it instead.
    let body_boundary = boundary(
        snapshot,
        Some(AdmittedCategory::Body),
        request.facet_id.as_deref(),
    );
    let holds_body = crate::body_source::holds_body(snapshot);
    let holds_womens_health = crate::body_source::holds_womens_health(snapshot);
    let mut body_withheld = false;
    let owner_zone = solstone_core_journal_config::owner_zone(journal_root);

    let day_map =
        day_dirs(journal_root).map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    let days: Vec<String> = if let Some(ref day) = request.day {
        if day_map.contains_key(day) {
            vec![day.clone()]
        } else {
            Vec::new()
        }
    } else {
        let mut keys: Vec<String> = day_map
            .into_keys()
            .filter(|day| {
                request.day_from.as_ref().is_none_or(|from| day >= from)
                    && request.day_to.as_ref().is_none_or(|to| day <= to)
            })
            .collect();
        keys.sort_unstable_by(|a, b| b.cmp(a));
        keys
    };

    let parse_time_to_seconds = |t: &str| -> Option<u32> {
        let (h, m) = t.split_once(':')?;
        let h: u32 = h.parse().ok()?;
        let m: u32 = m.parse().ok()?;
        Some(h * 3600 + m * 60)
    };

    let time_filter =
        if request.day.is_some() && (request.time_from.is_some() || request.time_to.is_some()) {
            let from_sec = request
                .time_from
                .as_deref()
                .and_then(parse_time_to_seconds)
                .unwrap_or(0);
            let to_sec = request
                .time_to
                .as_deref()
                .and_then(parse_time_to_seconds)
                .unwrap_or(86400);
            Some((from_sec, to_sec))
        } else {
            None
        };

    let sources = source_labels(journal_root);
    let mut owner_links = crate::journal_links::Recordings::default();
    let listable_facets = std::cell::LazyCell::new(|| {
        source_facet_ids(journal_root, snapshot, request.facet_id.as_deref())
    });
    let mut segments = Vec::new();
    let mut targets = Vec::new();
    let mut unreadable = 0;
    let mut last_examined: Option<(String, String, String)> = None;
    let mut has_more = false;
    let mut omitted_body = false;
    let mut withheld_kinds = std::collections::BTreeSet::new();
    // Each workout counts once, by its id: a workout has a tile every five
    // minutes of its span.
    let mut omitted_workouts = std::collections::BTreeSet::new();
    // What the owner hid of their body data, read once for the list.
    let hides = crate::body_source::BodyHides::read(journal_root);
    let declarations = FacetDeclarationSet::from_journal(journal_root).ok();
    let possible_names = ConnectionPossibleNames::new(journal_root, snapshot);

    'outer: for day in &days {
        let (day_segments, unread) =
            crate::may_see::listed_day(journal_root, snapshot, day, |stream, clock| {
                (source_filter.as_ref()).is_none_or(|source| source.admits(stream))
                    && (time_filter.zip(clock))
                        .is_none_or(|((from, to), clock)| clock.overlaps(from, to))
            })?;
        // Newest day first: a page counts the days it lists from, not those
        // an earlier page finished.
        if cursor.as_ref().is_none_or(|cursor| *day <= cursor.last_day) {
            unreadable += unread;
        }

        let mut matching_segments = Vec::new();
        for segment in day_segments {
            let Ok(identity) = segment.record_identity() else {
                continue;
            };
            let stream = identity.stream.to_string();
            let name = identity.name.to_string();
            if source_filter
                .as_ref()
                .is_some_and(|source| !source.admits(&stream))
            {
                continue;
            }
            // Calendar notes are not something the owner did; they are found
            // through search, not listed as a moment of the day.
            if solstone_core_segment::is_calendar_stream(journal_root, &stream) {
                continue;
            }
            // Body windows are reached by naming their source: hundreds a day would
            // push what the owner said off the page.
            if solstone_core_segment::is_body_only_segment(&segment) {
                // What the owner hid isn't counted: a hidden day's windows and
                // workouts, and what a night or workout that started on one
                // left on a later day.
                if hides
                    .shown(journal_root, day, &stream, &segment, holds_womens_health)
                    .is_none()
                {
                    continue;
                }
                // A Strava workout is body data too, but no source lists it:
                // the list counts it and says where it is found.
                if crate::body_source::is_left_out_workout(&segment)
                    && live_allows(
                        journal_root,
                        &body_boundary,
                        &segment_assignment_probe_path(day, &stream, &name),
                        Some(&stream),
                    )
                    && crate::source_release::check_segment_transcript_release(
                        journal_root,
                        day,
                        &stream,
                        &name,
                    )
                {
                    if holds_body {
                        omitted_workouts.insert(crate::body_source::workout_id(&segment));
                    } else {
                        body_withheld = true;
                    }
                }
                let window = segment
                    .path()
                    .join(solstone_core_format::content::body_records::BODY_RECORDS_FILE)
                    .is_file()
                    && !crate::body_source::holds_only_moved(segment.path())
                    && live_allows(
                        journal_root,
                        &body_boundary,
                        &segment_assignment_probe_path(day, &stream, &name),
                        Some(&stream),
                    )
                    && hides
                        .shown(
                            journal_root,
                            day,
                            &stream,
                            &segment,
                            crate::body_source::holds_womens_health(snapshot),
                        )
                        .is_some();
                omitted_body = omitted_body || window && holds_body;
                body_withheld = body_withheld || window && !holds_body;
                continue;
            }
            let clock = segment_clock(&name);
            if let Some((from_sec, to_sec)) = time_filter {
                if solstone_core_transcripts::transaction_time_unknown(&segment) {
                    continue;
                }
                let Some(ref clock) = clock else {
                    continue;
                };
                if !clock.overlaps(from_sec, to_sec) {
                    continue;
                }
            }
            matching_segments.push((segment, stream, name, clock));
        }

        matching_segments.sort_by(
            |(_, stream_a, name_a, clock_a), (_, stream_b, name_b, clock_b)| {
                let start_a = clock_a.as_ref().map(|c| c.start_seconds).unwrap_or(0);
                let start_b = clock_b.as_ref().map(|c| c.start_seconds).unwrap_or(0);
                start_a
                    .cmp(&start_b)
                    .then_with(|| stream_a.cmp(stream_b))
                    .then_with(|| name_a.cmp(name_b))
            },
        );

        for (segment, stream, name, clock) in matching_segments {
            let start_seconds = clock.as_ref().map(|c| c.start_seconds).unwrap_or(0);
            if !is_after_cursor(day, start_seconds, &stream, &name, cursor.as_ref()) {
                continue;
            }

            // Scope comes first: a segment this connection may not read neither
            // fills the page nor earns a `next_cursor`. The test is the one a
            // read of this segment makes again.
            let Some((left_out, facet_ids)) = segments_boundary.as_ref().and_then(|boundary| {
                crate::may_see::segment_shown_within(
                    journal_root,
                    boundary,
                    declarations.as_ref()?,
                    &hides,
                    day,
                    &stream,
                    &name,
                    &segment,
                )
            }) else {
                continue;
            };

            // Each way of listing decides what it lists and starts its own row. `span`
            // is the clock when it says how long the segment lasted.
            let (mut row, span, more_lines, has_audio) = if let Some(filter) = &speaker_filter {
                if !solstone_core_transcripts::segment_has_spoken_transcript_files(
                    &segment,
                    &snapshot.categories,
                ) {
                    continue;
                }
                #[cfg(feature = "test-hooks")]
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::Before,
                );
                let allowed = crate::source_release::check_segment_transcript_release(
                    journal_root,
                    day,
                    &stream,
                    &name,
                );
                let spoken_res = if allowed {
                    Some(solstone_core_transcripts::read_spoken_segment_lines(
                        &segment,
                        speakers.as_ref(),
                        possible_names.labels(segment.path()).as_ref(),
                        Some(&snapshot.categories),
                    ))
                } else {
                    None
                };
                let segment_has_audio = allowed
                    && segments.len() < request.limit
                    && snapshot.categories.contains(&AdmittedCategory::AudioMedia)
                    && spoken_res.as_ref().is_some_and(Result::is_ok)
                    && crate::audio_media::has_audio(journal_root, segment.path());
                let allowed = allowed
                    && crate::source_release::check_segment_transcript_release(
                        journal_root,
                        day,
                        &stream,
                        &name,
                    );
                #[cfg(feature = "test-hooks")]
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::After,
                );
                if !allowed {
                    continue;
                }
                let spoken = match spoken_res.expect("allowed reads spoken lines") {
                    Ok(spoken) => spoken,
                    Err(
                        solstone_core_transcripts::SegmentTranscriptReadError::NoPermittedFiles,
                    ) => {
                        continue;
                    }
                    Err(_) => {
                        unreadable += 1;
                        continue;
                    }
                };
                let matched_lines = spoken.lines.iter().filter(|l| filter.matches(l)).count();
                if matched_lines == 0 {
                    continue;
                }
                if segments.len() == request.limit {
                    has_more = true;
                    break 'outer;
                }
                last_examined = Some((day.clone(), stream.clone(), name.clone()));
                let reference = segment_reference(
                    journal_root,
                    principal,
                    snapshot,
                    SegmentReference {
                        day: day.clone(),
                        stream: stream.clone(),
                        segment: name.clone(),
                        version: spoken.version.fingerprint(),
                        source_index: None,
                        byte_offset: None,
                        statement_ordinal: None,
                        message: None,
                    },
                )?;
                targets.push(format!("{day}/{stream}/{name}"));
                let time_str = clock.as_ref().map(|c| c.label.as_str()).unwrap_or("");
                let seg_val = json!({
                    "title": segment_title(&["transcripts"], false, day),
                    "date": day,
                    "time": time_str,
                    "source": source_label(&sources, &stream),
                    "content_kinds": ["transcripts"],
                    "speakers": spoken.speakers,
                    "reference": reference,
                    "lines": matched_lines,
                });
                (seg_val, clock.as_ref(), false, segment_has_audio)
            } else {
                #[cfg(feature = "test-hooks")]
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::Before,
                );
                let allowed = crate::source_release::check_segment_transcript_release(
                    journal_root,
                    day,
                    &stream,
                    &name,
                );
                let page = if allowed {
                    // Read as get_transcript serves it, so `lines` counts nothing
                    // the owner hid.
                    Some(crate::body_source::read_body_aware_page(
                        &segment,
                        None,
                        speakers.as_ref(),
                        possible_names.labels(segment.path()).as_ref(),
                        &left_out,
                        &snapshot.categories,
                        snapshot.places_precision(),
                    ))
                } else {
                    None
                };
                let segment_has_audio = allowed
                    && segments.len() < request.limit
                    && snapshot.categories.contains(&AdmittedCategory::AudioMedia)
                    && page.as_ref().is_some_and(Result::is_ok)
                    && crate::audio_media::has_audio(journal_root, segment.path());
                // Freeze the page before the last deletion observation. A removal
                // can replace the directory while its initial live marker is read.
                let allowed = allowed
                    && crate::source_release::check_segment_transcript_release(
                        journal_root,
                        day,
                        &stream,
                        &name,
                    );
                #[cfg(feature = "test-hooks")]
                crate::source_freeze_barrier::checkpoint(
                    crate::source_freeze_barrier::FreezePoint::After,
                );

                if !allowed {
                    continue;
                }
                // What this segment holds of a kind the connection lacks is said,
                // not silently left out. Body says so in its own words.
                withheld_kinds.extend(
                    solstone_core_transcripts::segment_withheld_kinds(
                        &segment,
                        &snapshot.categories,
                    )
                    .into_iter()
                    .filter(|kind| *kind != AdmittedCategory::Body),
                );

                let page = match page.expect("allowed reads page") {
                    Ok(page) => page,
                    Err(
                        solstone_core_transcripts::SegmentTranscriptReadError::NoPermittedFiles,
                    ) => {
                        continue;
                    }
                    Err(_) => {
                        unreadable += 1;
                        continue;
                    }
                };

                if page.content_kinds.is_empty() && !page.unresolved_conversation {
                    continue;
                }

                if segments.len() == request.limit {
                    has_more = true;
                    break 'outer;
                }
                last_examined = Some((day.clone(), stream.clone(), name.clone()));

                let reference = segment_reference(
                    journal_root,
                    principal,
                    snapshot,
                    SegmentReference {
                        day: day.clone(),
                        stream: stream.clone(),
                        segment: name.clone(),
                        version: page.version.fingerprint(),
                        source_index: None,
                        byte_offset: None,
                        statement_ordinal: None,
                        message: None,
                    },
                )?;

                targets.push(format!("{day}/{stream}/{name}"));
                let time_str = clock.as_ref().map(|c| c.label.as_str()).unwrap_or("");
                let mut seg_val = json!({
                    "title": segment_title(&page.content_kinds, page.unresolved_conversation, day),
                    "date": day,
                    "time": time_str,
                    "source": source_label(&sources, &stream),
                    "content_kinds": page.content_kinds,
                    "reference": reference,
                    // How much was said, so a segment can be chosen without reading it.
                    "lines": page.entries.len(),
                });
                if page.untimed && page.content_kinds.contains(&"transactions") {
                    seg_val["untimed"] = json!(true);
                    seg_val["time"] = json!("");
                }
                if page.unresolved_conversation {
                    seg_val["conversation_state"] = json!("unresolved");
                }
                let span = clock
                    .as_ref()
                    .filter(|_| !page.content_kinds.contains(&"transactions"));
                (seg_val, span, page.next.is_some(), segment_has_audio)
            };

            attach_source_facets(&mut row, facet_ids, &listable_facets);
            owner_links.attach(journal_root, &mut row, day, &stream, &name);
            if let Some(clock) = span {
                row["seconds"] = json!(
                    clock
                        .exclusive_end_seconds
                        .saturating_sub(clock.start_seconds)
                );
            }
            if more_lines {
                row["more_lines"] = Value::Bool(true);
            }
            if has_audio {
                row["has_audio"] = Value::Bool(true);
            }
            if let Some(zone) =
                differing_capture_zone(journal_root, &owner_zone, day, &name, &segment)
            {
                row["capture_zone"] = zone;
            }
            segments.push(row);
        }
    }

    let next_cursor = if has_more {
        if let Some((last_day, last_stream, last_name)) = last_examined {
            Some(
                codec()
                    .mint(
                        principal.connection,
                        snapshot.generation,
                        ReferenceTarget::TranscriptList(TranscriptListCursor {
                            day: request.day.clone(),
                            day_from: request.day_from.clone(),
                            day_to: request.day_to.clone(),
                            time_from: request.time_from.clone(),
                            time_to: request.time_to.clone(),
                            facet: request.facet_id.clone(),
                            source: request.source.clone(),
                            kind: None,
                            speaker: request.speaker.clone(),
                            last_day,
                            last_stream,
                            last_name,
                        }),
                    )
                    .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?,
            )
        } else {
            None
        }
    } else {
        None
    };

    let count = segments.len();
    let mut response_val = json!({
        "transcripts": segments,
    });
    if let Some(cursor) = next_cursor {
        response_val["next_cursor"] = json!(cursor);
    }
    if unreadable > 0 {
        response_val["unreadable"] = json!(unreadable);
    }
    // A day's list can be read in one go, and says what it doesn't cover.
    if let Some(day) = request.day.as_deref()
        && speaker_filter.is_none()
    {
        response_val["gaps"] = json!(crate::segment_span::day_gaps(
            journal_root,
            snapshot,
            request.facet_id.as_deref(),
            day,
            request.time_from.as_deref(),
            request.time_to.as_deref(),
            source_filter.as_ref(),
        )?);
        if count > 0 {
            response_val["span_reference"] = json!(crate::segment_span::span_reference(
                principal,
                snapshot,
                day,
                request.time_from.as_deref(),
                request.time_to.as_deref(),
                request.facet_id.as_deref(),
                request.source.as_deref(),
            )?);
        }
    }
    // A list narrowed to one source or speaker says nothing of the day's other sources.
    let other_sources = request
        .day
        .as_deref()
        .filter(|_| request.source.is_none() && speaker_filter.is_none())
        .map_or_else(Vec::new, |day| {
            crate::body_source::other_sources(journal_root, snapshot, &hides, day)
        });
    if let Some(note) = request.day.as_deref().and_then(|day| {
        crate::body_source::listing_earlier_import_note(journal_root, snapshot, day)
    }) {
        response_val["earlier_imports_note"] = json!(note);
    }
    if !omitted_workouts.is_empty() {
        response_val["omitted_workouts"] = json!(omitted_workouts.len());
        response_val["workouts_note"] = json!(LIST_TRANSCRIPTS_WORKOUTS);
    }
    let body_withheld = body_withheld
        || request.day.as_deref().is_some_and(|day| {
            crate::body_source::earlier_import_withheld(journal_root, snapshot, day)
        });
    if body_withheld {
        response_val["body_note"] = json!(crate::body_source::BODY_NOT_GRANTED);
    }
    if !withheld_kinds.is_empty() {
        response_val["withheld_kinds"] = json!(
            withheld_kinds
                .iter()
                .map(|kind: &AdmittedCategory| kind.as_str())
                .collect::<Vec<_>>()
        );
        response_val["kinds_note"] = json!(LIST_TRANSCRIPTS_KINDS_WITHHELD);
    }
    if !other_sources.is_empty() {
        response_val["other_sources"] = json!(other_sources);
    }
    let empty_note = if unreadable > 0 {
        EMPTY_BUT_UNREADABLE
    } else if !other_sources.is_empty() {
        LIST_TRANSCRIPTS_OTHER_SOURCES
    } else if body_withheld {
        crate::body_source::BODY_NOT_GRANTED
    } else if omitted_body && request.day.is_none() {
        LIST_TRANSCRIPTS_BODY_ELSEWHERE
    } else if !omitted_workouts.is_empty() {
        LIST_TRANSCRIPTS_WORKOUTS
    } else if !withheld_kinds.is_empty() {
        LIST_TRANSCRIPTS_EMPTY_KINDS_WITHHELD
    } else {
        LIST_TRANSCRIPTS_EMPTY
    };

    Ok(Prepared::new(response_val, count, targets).when_empty(empty_note))
}

fn get_transcript(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedGetTranscript,
) -> Result<Prepared, DispatchError> {
    let mut owner_links = crate::journal_links::Recordings::default();
    get_transcript_with_links(journal_root, principal, snapshot, request, &mut owner_links)
}

fn get_transcript_with_links(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    request: ValidatedGetTranscript,
    owner_links: &mut crate::journal_links::Recordings,
) -> Result<Prepared, DispatchError> {
    let request = match request {
        ValidatedGetTranscript::Range(range) => {
            return crate::segment_span::read_transcript_range(
                journal_root,
                principal,
                snapshot,
                &range,
            );
        }
        ValidatedGetTranscript::Reference(request) => request,
    };
    let moment = request.offset_ms.map(|ms| (ms, request.display.as_deref()));
    // A segment's name: found among the day's segments as the journal lists
    // them, then read as any segment is.
    if crate::names::is_name(&request.reference) {
        let address = crate::names::resolve_segment(journal_root, &request.reference)
            .map_err(DispatchError::Tool)?;
        if request.speaker.is_some() {
            return crate::segment_span::read_spoken_single_segment(
                journal_root,
                principal,
                snapshot,
                &address,
                &request,
                Some(&request.reference),
            );
        }
        return read_segment_with_reference(
            journal_root,
            principal,
            snapshot,
            &address,
            request.cursor.as_deref(),
            moment,
            request.audio.as_ref(),
            Some(&request.reference),
            owner_links,
        );
    }
    let reference = match codec()
        .resolve_segment_or_span(
            &request.reference,
            principal.connection,
            snapshot.generation,
        )
        .map_err(|_| {
            // `fetch` reads this one: a search row's own reference, say.
            let for_fetch = codec().resolve_entry_or_activity(
                &request.reference,
                principal.connection,
                snapshot.generation,
            );
            DispatchError::Tool(match for_fetch {
                Ok(_) => ToolError::UseFetch,
                Err(_) => ToolError::ReferenceNotFound,
            })
        })? {
        ReferenceTarget::Segment(reference) => reference,
        ReferenceTarget::SourceSpan(_)
            if request.offset_ms.is_some()
                || request.audio.is_some()
                || request.speaker.is_some() =>
        {
            return Err(DispatchError::InvalidInput);
        }
        ReferenceTarget::SegmentSpan(_)
            if request.offset_ms.is_some() || request.audio.is_some() =>
        {
            return Err(DispatchError::InvalidInput);
        }
        ReferenceTarget::SourceSpan(span) => {
            return crate::body_source::read_source_span(
                journal_root,
                principal,
                snapshot,
                &request,
                span,
            );
        }
        ReferenceTarget::SegmentSpan(span) => {
            return crate::segment_span::read_segment_span_with_links(
                journal_root,
                principal,
                snapshot,
                &request,
                span,
                owner_links,
            );
        }
        _ => return Err(DispatchError::Tool(ToolError::ReferenceNotFound)),
    };
    let address: crate::references::SegmentAddress = reference.into();
    if request.speaker.is_some() {
        return crate::segment_span::read_spoken_single_segment(
            journal_root,
            principal,
            snapshot,
            &address,
            &request,
            Some(&request.reference),
        );
    }
    read_segment_with_reference(
        journal_root,
        principal,
        snapshot,
        &address,
        request.cursor.as_deref(),
        moment,
        request.audio.as_ref(),
        Some(&request.reference),
        owner_links,
    )
}

/// One segment's transcript, when this connection may read that segment now.
#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn read_segment(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    reference: &crate::references::SegmentAddress,
    cursor: Option<&str>,
    moment: Option<(u32, Option<&str>)>,
    audio_request: Option<&crate::tools::transcripts::AudioClipRequest>,
) -> Result<Prepared, DispatchError> {
    let mut owner_links = crate::journal_links::Recordings::default();
    read_segment_with_reference(
        journal_root,
        principal,
        snapshot,
        reference,
        cursor,
        moment,
        audio_request,
        None,
        &mut owner_links,
    )
}

#[allow(clippy::too_many_arguments)]
fn read_segment_with_reference(
    journal_root: &Path,
    principal: DispatchPrincipal<'_>,
    snapshot: &ConnectionReadSnapshot,
    reference: &crate::references::SegmentAddress,
    cursor: Option<&str>,
    moment: Option<(u32, Option<&str>)>,
    audio_request: Option<&crate::tools::transcripts::AudioClipRequest>,
    wire_reference: Option<&str>,
    owner_links: &mut crate::journal_links::Recordings,
) -> Result<Prepared, DispatchError> {
    let owner_zone = solstone_core_journal_config::owner_zone(journal_root);
    let segment = crate::may_see::segment_at(
        journal_root,
        snapshot,
        &reference.day,
        &reference.stream,
        &reference.segment,
    )
    .map_err(DispatchError::Tool)?;
    // The same test every list and link makes before it shows this segment:
    // out of scope, a calendar note, a workout tile and a body window the
    // owner hid all read as one that isn't there. A later day's window leaves
    // out what a hidden night left in it.
    let left_out = crate::may_see::segment_shown(
        journal_root,
        snapshot,
        &crate::body_source::BodyHides::read(journal_root),
        None,
        &reference.day,
        &reference.stream,
        &reference.segment,
        &segment,
    )
    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?;
    let continuation = cursor
        .map(|token| {
            let ReferenceTarget::Segment(cursor) = codec()
                .resolve(
                    token,
                    ReferenceKind::Segment,
                    principal.connection,
                    snapshot.generation,
                )
                .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))?
            else {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            };
            if cursor.day != reference.day
                || cursor.stream != reference.stream
                || cursor.segment != reference.segment
                || reference
                    .version
                    .is_some_and(|version| cursor.version != version)
            {
                return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
            }
            Ok(solstone_core_transcripts::SegmentTranscriptCursor {
                source_index: cursor
                    .source_index
                    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?,
                byte_offset: cursor
                    .byte_offset
                    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?,
                message: cursor.message,
                statement_ordinal: cursor
                    .statement_ordinal
                    .ok_or(DispatchError::Tool(ToolError::ReferenceNotFound))?,
                version: solstone_core_transcripts::SegmentTranscriptVersion::from_fingerprint(
                    cursor.version,
                ),
            })
        })
        .transpose()?;
    // A cursor keeps its pin: the transcript as it read on the page before.
    let pinned = reference.version.or(continuation
        .as_ref()
        .map(|continuation| continuation.version.fingerprint()));
    #[cfg(feature = "test-hooks")]
    crate::source_freeze_barrier::checkpoint(crate::source_freeze_barrier::FreezePoint::Before);
    let allowed = crate::source_release::check_segment_transcript_release(
        journal_root,
        &reference.day,
        &reference.stream,
        &reference.segment,
    );
    let page_res = if allowed {
        let speakers = solstone_core_talent_runtime::agent_speakers(journal_root);
        // A possible name is shown beside the words it may refer to, only
        // while it holds and only for an entity this connection may see.
        let possible_names =
            ConnectionPossibleNames::new(journal_root, snapshot).labels(segment.path());
        Some(crate::body_source::read_body_aware_page(
            &segment,
            continuation.as_ref(),
            speakers.as_ref(),
            possible_names.as_ref(),
            &left_out,
            &snapshot.categories,
            snapshot.places_precision(),
        ))
    } else {
        None
    };
    let screen = if allowed && page_res.as_ref().is_some_and(Result::is_ok) {
        moment
            .map(|(offset, display)| {
                crate::screen_picture::moment(
                    journal_root,
                    segment.path(),
                    reference,
                    offset,
                    display,
                )
            })
            .transpose()?
    } else {
        None
    };
    let audio = if allowed
        && snapshot.categories.contains(&AdmittedCategory::AudioMedia)
        && page_res.as_ref().is_some_and(Result::is_ok)
    {
        audio_request
            .map(|request| {
                crate::audio_media::clip(journal_root, segment.path(), reference, request)
            })
            .transpose()?
    } else {
        None
    };
    let segment_has_audio = allowed
        && audio_request.is_none()
        && moment.is_none()
        && snapshot.categories.contains(&AdmittedCategory::AudioMedia)
        && page_res.as_ref().is_some_and(Result::is_ok)
        && crate::audio_media::has_audio(journal_root, segment.path());
    let allowed = allowed
        && ((screen.is_none() && audio.is_none() && !segment_has_audio)
            || crate::may_see::segment_scope(
                journal_root,
                snapshot,
                &reference.day,
                &reference.stream,
                &reference.segment,
            ) == Some(true))
        && crate::source_release::check_segment_transcript_release(
            journal_root,
            &reference.day,
            &reference.stream,
            &reference.segment,
        );
    #[cfg(feature = "test-hooks")]
    crate::source_freeze_barrier::checkpoint(crate::source_freeze_barrier::FreezePoint::After);

    if !allowed {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    let page = page_res.expect("allowed reads page").map_err(|error| {
        use solstone_core_transcripts::SegmentTranscriptReadError as Read;
        DispatchError::Tool(match error {
            Read::Io | Read::RecordTooLarge => ToolError::FileUnreadable,
            Read::NoPermittedFiles | Read::Changed | Read::InvalidCursor => {
                ToolError::ReferenceNotFound
            }
        })
    })?;
    let version = page.version.fingerprint();
    if pinned.is_some_and(|pinned| pinned != version) {
        return Err(DispatchError::Tool(ToolError::ReferenceNotFound));
    }
    let next_cursor = page
        .next
        .map(|next| {
            codec()
                .mint(
                    principal.connection,
                    snapshot.generation,
                    ReferenceTarget::Segment(SegmentReference {
                        day: reference.day.clone(),
                        stream: reference.stream.clone(),
                        segment: reference.segment.clone(),
                        version,
                        source_index: Some(next.source_index),
                        byte_offset: Some(next.byte_offset),
                        statement_ordinal: Some(next.statement_ordinal),
                        message: next.message,
                    }),
                )
                .map_err(|_| DispatchError::Tool(ToolError::ReferenceNotFound))
        })
        .transpose()?;
    let target = format!(
        "{}/{}/{}",
        reference.day, reference.stream, reference.segment
    );
    let candidates: Vec<_> = page
        .entries
        .iter()
        .enumerate()
        .filter_map(|(entry, item)| {
            item.speaker_candidate
                .as_ref()
                .map(|name| json!({"entry":entry, "state":"maybe","name":name}))
        })
        .collect();
    let parts = page
        .entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| {
            entry
                .turn_part
                .as_ref()
                .map(|part| json!({"entry":index,"part":part}))
        })
        .collect::<Vec<_>>();
    let entries = page
        .entries
        .into_iter()
        .map(|item| solstone_core_format::markdown::literal_text(&item.text))
        .collect::<Vec<_>>();
    let count = entries.len();
    let mut content_kinds = page.content_kinds;
    if screen.is_some() && !content_kinds.contains(&AdmittedCategory::ScreenText.as_str()) {
        content_kinds.push(AdmittedCategory::ScreenText.as_str());
    }
    let mut response_val = json!({
        "entries": entries,
        "source": source_label(&source_labels(journal_root), &reference.stream),
        "content_kinds": content_kinds,
        "next_cursor": next_cursor,
    });
    if !candidates.is_empty() {
        response_val["speaker_candidates"] = json!(candidates);
    }
    if !parts.is_empty() {
        response_val["turn_parts"] = json!(parts);
    }
    if page.unresolved_conversation {
        response_val["conversation_state"] = json!("unresolved");
    }
    owner_links.attach(
        journal_root,
        &mut response_val,
        &reference.day,
        &reference.stream,
        &reference.segment,
    );
    if page.untimed {
        response_val["untimed"] = Value::Bool(true);
    }
    if segment_has_audio {
        response_val["has_audio"] = Value::Bool(true);
    }
    if let Some(zone) = differing_capture_zone(
        journal_root,
        &owner_zone,
        &reference.day,
        &reference.segment,
        &segment,
    ) {
        response_val["capture_zone"] = zone;
    }
    // Each transcript entry is made literal after paging; inline base64 audio
    // bytes and server-minted resource URIs stay exact.
    let mut prepared = Prepared::new(response_val, count, vec![target]).served_as_is(&[
        "entries",
        "data_base64",
        "resource_uri",
    ]);
    if let Some((mut info, image)) = screen {
        if let (Some(wire_ref), Some(jpeg)) = (wire_reference, image.as_ref()) {
            let display = info
                .get("display")
                .and_then(Value::as_str)
                .unwrap_or("screen");
            let offset_ms = moment.map(|(ms, _)| ms).unwrap_or(0);
            let link =
                crate::resources::screen_moment_link(wire_ref, reference, offset_ms, display, jpeg);
            info["resource_uri"] = json!(link.uri);
            prepared.resource_links.push(link);
        }
        prepared.value["picture"] = info;
        prepared.images.extend(image);
        prepared.count = prepared.count.max(1);
        Ok(prepared)
    } else if let Some((mut info, clip)) = audio {
        if let (Some(wire_ref), Some(audio_req)) = (wire_reference, audio_request)
            && info.get("state").and_then(Value::as_str) == Some("attached")
        {
            let track = info.get("track").and_then(Value::as_str).unwrap_or("audio");
            if let Some(wav) = clip.as_ref() {
                let filename = info
                    .get("filename")
                    .and_then(Value::as_str)
                    .unwrap_or("audio.wav");
                let link = crate::resources::audio_clip_link(
                    wire_ref,
                    reference,
                    audio_req.start_ms,
                    audio_req.duration_ms,
                    track,
                    filename,
                    wav,
                );
                info["resource_uri"] = json!(link.uri);
                prepared.resource_links.push(link);
            } else {
                // `audio_encoding: "base64"` intentionally emits one text block
                // without extra media/link content blocks; still expose the URI.
                info["resource_uri"] = json!(crate::resources::audio_clip_uri(
                    wire_ref,
                    audio_req.start_ms,
                    audio_req.duration_ms,
                    track,
                ));
            }
        }
        prepared.value["audio"] = info;
        prepared.audio.extend(clip);
        prepared.count = prepared.count.max(1);
        Ok(prepared)
    } else {
        Ok(prepared.when_empty(GET_TRANSCRIPT_EMPTY))
    }
}

pub(crate) fn differing_capture_zone(
    journal_root: &Path,
    owner: &solstone_core_journal_config::TimeZone,
    day: &str,
    key: &str,
    segment: &Segment,
) -> Option<Value> {
    let reported = solstone_core_callosum::read_reported_zone(journal_root, segment.path())?;
    let view = solstone_core_journal_config::capture_zone_view(
        day,
        key,
        reported.tz.as_deref(),
        reported.utc_offset_seconds,
        owner,
    )?;
    if !view.differs {
        return None;
    }
    Some(json!({
        "tz": view.tz,
        "utc_offset_seconds": view.utc_offset_seconds,
        "label": view.label,
    }))
}

/// Restrict source assignments to IDs the connection can discover with list_facets.
fn source_facet_ids(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
    requested: Option<&str>,
) -> BTreeSet<String> {
    if !snapshot.categories.contains(&AdmittedCategory::Facets) {
        return BTreeSet::new();
    }
    available_facets(journal_root, snapshot)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, _, _)| id)
        .filter(|id| requested.is_none_or(|facet| id == facet))
        .collect()
}

/// The live classification that admitted this source supplies its assignments.
fn attach_source_facets(row: &mut Value, mut ids: Vec<String>, listable: &BTreeSet<String>) {
    ids.retain(|id| listable.contains(id));
    if !ids.is_empty() {
        row["facets"] = json!(ids);
    }
}

/// An admitted segment-derived path used only to classify the segment's live
/// assignment. The path need not exist: `classify_source` reads `facets.json`.
pub(crate) fn segment_assignment_probe_path(day: &str, stream: &str, segment: &str) -> String {
    format!("{day}/{stream}/{segment}/talents/transcript.md")
}

/// Stream behind an indexed search hit or fetched entry, if any.
///
/// Entries with no stream behind them (day documents, weekly reflections,
/// import summaries, body faces, streamless activities) return `None` so they
/// carry no `source`.
fn indexed_hit_stream<'a>(
    stored_stream: &'a str,
    path: &'a str,
    activity_record: Option<&'a Map<String, Value>>,
) -> Option<&'a str> {
    if !stored_stream.is_empty() {
        return Some(stored_stream);
    }
    if let Some(record) = activity_record {
        if solstone_core_facets::is_body_record(record) {
            return None;
        }
        return record
            .get("stream")
            .and_then(Value::as_str)
            .filter(|stream| !stream.is_empty());
    }
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    let mut parts = rel.split('/');
    let day = parts.next()?;
    let second = parts.next()?;
    if !solstone_core_journal_io::is_day_key(day) {
        return None;
    }
    let third = parts.next()?;
    if !second.is_empty()
        && solstone_core_format::segment::segment_key(third).is_some()
        && parts.next().is_some()
    {
        return Some(second);
    }
    if solstone_core_format::segment::segment_key(second).is_some() {
        return Some(solstone_core_journal_io::paths::DEFAULT_STREAM);
    }
    None
}

/// Older imported Markdown may be admitted without establishing a medium.
fn insert_indexed_kind(value: &mut Value, path: &str, kind: AdmittedCategory) {
    if solstone_core_format::content::conversation::unresolved_markdown(path) {
        value["conversation_state"] = json!("unresolved");
    } else {
        value["content_kind"] = json!(kind.as_str());
    }
}

fn insert_topic_kinds(value: &mut Value, doc: &TopicDocument) {
    let Some(kinds) = &doc.kinds else {
        return;
    };
    if kinds.len() == 1 {
        value["content_kind"] = json!(kinds.first().expect("one kind").as_str());
    } else {
        value["content_kinds"] = json!(kind_words(kinds));
    }
}

/// Content kind of an indexed entry as the registry and permission check settle it.
pub(crate) fn indexed_entry_kind(
    journal_root: &Path,
    path: &str,
    activity_record: Option<&Map<String, Value>>,
) -> Option<AdmittedCategory> {
    if activity_record.is_some_and(|record| {
        solstone_core_facets::is_body_record(record)
            || solstone_core_format::content::is_strava_reading(record)
    }) {
        return Some(AdmittedCategory::Body);
    }
    let rel = path.strip_prefix("chronicle/").unwrap_or(path);
    solstone_core_format::content::kinds::agent_indexed_permission(Some(journal_root), rel)
}

/// Title for a listed segment row: speech keeps `"Transcript segment — {day}"`;
/// segments holding no speech are titled by what they actually hold.
fn segment_title(content_kinds: &[&str], unresolved: bool, day: &str) -> String {
    if content_kinds.contains(&AdmittedCategory::Transcripts.as_str()) {
        return format!("Transcript segment — {day}");
    }
    if content_kinds.is_empty() {
        return if unresolved {
            format!("Conversation — {day}")
        } else {
            format!("Segment — {day}")
        };
    }
    let noun = |kind: &str| match kind {
        "messages" => "messages",
        "transactions" => "transaction",
        "home" => "home moment",
        "notes" => "note",
        "documents" => "document",
        "photos" => "photo",
        "screen_text" => "screen",
        "body" => "body records",
        "calendar" => "calendar event",
        "places" => "places",
        "facets" => "activity",
        "entities" => "entity",
        _ => "segment",
    };
    let mut nouns: Vec<&str> = content_kinds.iter().map(|kind| noun(kind)).collect();
    if unresolved {
        nouns.push("conversation");
    }
    let phrase = match nouns.as_slice() {
        [only] => (*only).to_owned(),
        [first, second] => format!("{first} and {second}"),
        many => many.join(", "),
    };
    let mut chars = phrase.chars();
    let titled = match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => "Segment".to_owned(),
    };
    format!("{titled} — {day}")
}

/// Where each stream's segments came from, in the owner's words. ⛔ Never a
/// stream name. Unified import sources (`imported file`, `Obsidian`, `Evernote`,
/// `PDF`) share one label across their backing streams so narrowing by `source`
/// matches all of them; `content_kinds` and `reference` distinguish same-time
/// segments that share a source.
pub(crate) fn source_labels(journal_root: &Path) -> BTreeMap<String, String> {
    use solstone_core_home::provenance::{agent_stream_labels, load_stream_labels};
    agent_stream_labels(&load_stream_labels(journal_root))
}

pub(crate) fn source_label(labels: &BTreeMap<String, String>, stream: &str) -> String {
    use solstone_core_home::provenance::{ProvenancePart, provenance_label};
    labels
        .get(stream)
        .cloned()
        .unwrap_or_else(|| provenance_label(&ProvenancePart::Unknown, None))
}

/// The facets this connection may reach, resolved from the live journal.
///
/// 🔑 The registry generates a connection's tool schemas through **this**
/// function, the same resolution `list_facets` performs, so discovery names
/// only what the connection can already fetch. ⛔ Resolving facets separately
/// for the schema would make `tools/list` a content read that never passes the
/// tool authorization path.
pub(crate) fn available_facets(
    journal_root: &Path,
    snapshot: &ConnectionReadSnapshot,
) -> Result<
    Vec<(
        String,
        String,
        Option<solstone_core_facets::FacetDeclarationSnapshot>,
    )>,
    DispatchError,
> {
    // `list_facet_directories` is a bare readdir with no per-entry open, unlike
    // `list_declared_facet_names` (which opens every `facet.json` once itself
    // to pre-filter). Reading each candidate's declaration here, once, and
    // skipping whatever that single read cannot resolve, halves the opens on
    // this call's discovery-path callers without changing anything this
    // function returns: a missing, malformed, or non-object declaration was
    // already silently excluded by the two-read form, for the same reason
    // `read_text`/`read_json` treat any read failure as "not declared" there.
    let names = solstone_core_facets::list_facet_directories(journal_root)
        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    let mut facets = Vec::new();
    for name in names {
        let Ok(Some(declaration)) =
            solstone_core_facets::read_facet_declaration(journal_root, &name)
        else {
            continue;
        };
        let Some(id) = declaration
            .value()
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| solstone_core_facets::is_well_formed_facet_id(id))
            .map(str::to_owned)
        else {
            continue;
        };
        facets.push((id, name, Some(declaration)));
    }
    if let ConnectionScope::ChosenFacets { ids } = &snapshot.scope {
        // An ID two folders declare names neither of them, as in the index.
        let mut folders = BTreeMap::<String, usize>::new();
        for (id, _, _) in &facets {
            *folders.entry(id.clone()).or_default() += 1;
        }
        facets.retain(|(id, _, _)| ids.contains(id) && folders[id] == 1);
    }
    Ok(facets)
}

pub(crate) fn entity_name(identity: &Value) -> String {
    identity
        .get("name")
        .or_else(|| identity.get("display_name"))
        .and_then(Value::as_str)
        .unwrap_or("Entity")
        .to_owned()
}

pub(crate) fn scope_ids(scope: &ConnectionScope) -> Vec<String> {
    match scope {
        ConnectionScope::WholeJournal => Vec::new(),
        ConnectionScope::ChosenFacets { ids } => ids.iter().cloned().collect(),
    }
}

/// Screen text is stored literal, so its snippet is cut, never escaped again.
/// A cut never leaves half an escape.
fn screen_text_snippet(value: &str) -> String {
    let mut cut = value.chars().take(MAX_SNIPPET_CHARS).collect::<String>();
    if cut.len() < value.len() {
        if let Some(amp) = cut.rfind('&')
            && !cut[amp..].contains(';')
        {
            cut.truncate(amp);
        }
        let trailing = cut.len() - cut.trim_end_matches('\\').len();
        if trailing % 2 == 1 {
            cut.pop();
        }
    }
    cut
}

fn snippet(value: &str) -> String {
    solstone_core_format::markdown::literal_text(
        &value.chars().take(MAX_SNIPPET_CHARS).collect::<String>(),
    )
}

pub(crate) fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

/// SHA-256 over the content a call served, with the ephemeral envelope removed.
///
/// 🔴 **The obvious digest — over the prepared bytes exactly as released —
/// cannot tell whether a replay still serves the same content, and it fails green.**
/// Those bytes embed opaque references, which are AES-GCM tokens minted with a
/// fresh nonce on every call, so an identical replay of identical content
/// produces a different digest *every* time. Measured on a real journal: the
/// same `search` replayed against an unchanged corpus recorded `5cdb11ce…`
/// and then `dc800021…`. Nothing errors; the owner is simply told their
/// journal changed, always.
///
/// ✅ So the digest covers what was served — titles, dates, snippets, text,
/// names, coverage — with every sealed token (`reference`, `message_reference`,
/// `next_cursor`, `shared_next_cursor`, `span_reference`, `next_reference`,
/// `continuation`, and journal `link`) and classification label
/// (`content_kind`, `content_kinds`) excluded, and object keys sorted so a
/// later field reordering does not silently invalidate every record already
/// written. ⚠ It is therefore a
/// digest of the **content**, not a fingerprint of the exact bytes on the wire;
/// the targets beside it say which records that content came from.
pub(crate) fn content_digest(value: &Value) -> String {
    digest(&canonical_content(value).to_string())
}

pub(crate) fn canonical_content(value: &Value) -> Value {
    match value {
        Value::Object(fields) => {
            let mut keys = fields
                .iter()
                // A null one isn't sealed, and recorded digests hold it.
                .filter(|(key, value)| *key != "shared_next_cursor" || !value.is_string())
                .map(|(key, _)| key.as_str())
                .filter(|key| {
                    !matches!(
                        *key,
                        "reference"
                            | "activity_reference"
                            | "message_reference"
                            | "resource_uri"
                            | "link"
                            | "next_cursor"
                            | "span_reference"
                            | "next_reference"
                            | "continuation"
                            | "content_kind"
                            | "content_kinds"
                            | "conversation_state"
                    )
                })
                .collect::<Vec<_>>();
            keys.sort_unstable();
            let mut canonical = Map::new();
            for key in keys {
                canonical.insert(key.to_owned(), canonical_content(&fields[key]));
            }
            Value::Object(canonical)
        }
        Value::Array(items) => Value::Array(items.iter().map(canonical_content).collect()),
        other => other.clone(),
    }
}
fn digest_json(value: &Value) -> String {
    digest(&serde_json::to_string(value).expect("JSON value serializes"))
}

fn index_error(error: solstone_core_indexer_query::IndexAccessError) -> DispatchError {
    let tool_error = match error.reason() {
        "index_absent" => ToolError::IndexAbsent,
        "index_unreadable" => ToolError::IndexUnreadable,
        "index_locked" => ToolError::IndexLocked,
        "empty_index" => ToolError::EmptyIndex,
        _ => ToolError::NotIndexed,
    };
    DispatchError::Tool(tool_error)
}

pub(crate) fn bounded_photo(bytes: &[u8]) -> Result<Vec<u8>, DispatchError> {
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    let image = image.thumbnail(256, 256).to_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85)
        .encode_image(&image)
        .map_err(|_| DispatchError::Tool(ToolError::FileUnreadable))?;
    Ok(jpeg)
}

#[cfg(test)]
mod literal_tests {
    use pulldown_cmark::{Event, Options, Parser, Tag};

    use super::{MAX_SNIPPET_CHARS, content_digest, snippet};

    #[test]
    fn audit_digest_tracks_presentation_and_ignores_randomized_references() {
        let source = "![cover](https://example.test/cover.png)";
        let before = serde_json::json!({"snippet":source, "reference":"first", "link":"one"});
        let after =
            serde_json::json!({"snippet":snippet(source), "reference":"second", "link":"two"});
        let replay =
            serde_json::json!({"snippet":snippet(source), "reference":"third", "link":"three"});
        assert_ne!(content_digest(&before), content_digest(&after));
        assert_eq!(content_digest(&after), content_digest(&replay));
    }

    #[test]
    fn audit_digest_ignores_a_sealed_shared_cursor_but_keeps_a_null_one() {
        let served = serde_json::json!({"shared_experiences": [{"title": "hike"}]});
        let with = |cursor: serde_json::Value| {
            let mut value = served.clone();
            value["shared_next_cursor"] = cursor;
            content_digest(&value)
        };
        assert_eq!(with("first".into()), with("second".into()));
        assert_ne!(with(serde_json::Value::Null), with("first".into()));
        assert_ne!(with(serde_json::Value::Null), content_digest(&served));
    }

    #[test]
    fn audit_digest_ignores_added_kind_labels_but_tracks_content_and_source() {
        let plain_hit = serde_json::json!({
            "title": "journal entry from 20260407",
            "date": "20260407",
            "snippet": "body summary line",
            "reference": "ref-1"
        });
        let labelled_hit = serde_json::json!({
            "title": "journal entry from 20260407",
            "date": "20260407",
            "snippet": "body summary line",
            "content_kind": "body",
            "reference": "ref-2"
        });
        assert_eq!(content_digest(&plain_hit), content_digest(&labelled_hit));

        let plain_segment = serde_json::json!({
            "entries": ["[10:00:05] hello"],
            "source": "your mac · audio",
            "next_cursor": null
        });
        let labelled_segment = serde_json::json!({
            "entries": ["[10:00:05] hello"],
            "source": "your mac · audio",
            "content_kinds": ["transcripts"],
            "next_cursor": null
        });
        assert_eq!(
            content_digest(&plain_segment),
            content_digest(&labelled_segment)
        );

        let moved_content = serde_json::json!({
            "entries": ["[10:00:05] different words"],
            "source": "your mac · audio",
            "content_kinds": ["transcripts"],
            "next_cursor": null
        });
        assert_ne!(
            content_digest(&labelled_segment),
            content_digest(&moved_content)
        );

        let moved_source = serde_json::json!({
            "entries": ["[10:00:05] hello"],
            "source": "imported file",
            "content_kinds": ["transcripts"],
            "next_cursor": null
        });
        assert_ne!(
            content_digest(&labelled_segment),
            content_digest(&moved_source)
        );
    }

    #[test]
    fn snippets_escape_legacy_markup_after_truncating_source_characters() {
        let payload = "![cover](https://example.test/cover.png) <img src=x> &#33; 日本語\\";
        for text in [
            payload.to_owned(),
            format!(
                "{}![cover](https://example.test/cover.png)",
                "é".repeat(MAX_SNIPPET_CHARS - 12)
            ),
        ] {
            let escaped = snippet(&text);
            let mut visible = String::new();
            for event in Parser::new_ext(&escaped, Options::all()) {
                match event {
                    Event::Start(Tag::Image { .. } | Tag::Link { .. })
                    | Event::Html(_)
                    | Event::InlineHtml(_) => panic!("active snippet markup in {escaped:?}"),
                    Event::Text(text) => visible.push_str(&text),
                    _ => {}
                }
            }
            assert_eq!(
                visible,
                text.chars().take(MAX_SNIPPET_CHARS).collect::<String>()
            );
        }
    }

    #[test]
    fn count_distinct_result_days_counts_valid_unique_dates_only() {
        assert_eq!(super::count_distinct_result_days(&[]), 0);
        let rows = vec![
            serde_json::json!({"date": "20260309"}),
            serde_json::json!({"date": "20260309"}),
            serde_json::json!({"date": "20260310"}),
            serde_json::json!({"date": ""}),
            serde_json::json!({"date": "not-a-day"}),
            serde_json::json!({"title": "undated"}),
        ];
        assert_eq!(super::count_distinct_result_days(&rows), 2);
    }

    #[test]
    fn search_non_summary_emits_truncation_metadata_and_exact_lookahead() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for (day, seg) in [
            ("20260309", "090000_300"),
            ("20260309", "100000_300"),
            ("20260310", "090000_300"),
        ] {
            let tdir = root
                .join("chronicle")
                .join(day)
                .join("desk")
                .join(seg)
                .join("talents");
            std::fs::create_dir_all(&tdir).unwrap();
            std::fs::write(
                tdir.join("audio.md"),
                format!("lantern rehearsal note on {day} {seg}\n"),
            )
            .unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();

        let conn = "bearer:search-meta-unit";
        crate::permissions::PermissionStore::open(root)
            .set_permission(
                conn,
                crate::permissions::ReadPermission {
                    categories: vec!["transcripts".to_owned()],
                    scope: crate::permissions::ReadScope::WholeJournal,
                },
            )
            .unwrap();

        // Page 1 of 2 (limit 2 on 3 hits across 2 days): has_more + truncated.
        let p1 = super::run_mcp_probe(
            root,
            conn,
            "search",
            &serde_json::json!({"query": "lantern", "limit": 2}),
        )
        .unwrap();
        assert_eq!(p1["returned"], 2);
        assert!(p1["days_returned"].as_u64().unwrap() >= 1);
        assert_eq!(p1["has_more"], true);
        assert_eq!(p1["truncated"], true);
        let cursor = p1["next_cursor"].as_str().unwrap().to_owned();

        // Page 2 exhausts remaining 1 hit: has_more false, next_cursor null, truncated omitted.
        let p2 = super::run_mcp_probe(
            root,
            conn,
            "search",
            &serde_json::json!({"query": "lantern", "limit": 2, "cursor": cursor}),
        )
        .unwrap();
        assert_eq!(p2["returned"], 1);
        assert_eq!(p2["days_returned"], 1);
        assert_eq!(p2["has_more"], false);
        assert!(p2["next_cursor"].is_null());
        assert!(p2.get("truncated").is_none());

        // Exact limit boundary (limit 3 on 3 hits): has_more false, truncated omitted.
        let exact = super::run_mcp_probe(
            root,
            conn,
            "search",
            &serde_json::json!({"query": "lantern", "limit": 3}),
        )
        .unwrap();
        assert_eq!(exact["returned"], 3);
        assert_eq!(exact["days_returned"], 2);
        assert_eq!(exact["has_more"], false);
        assert!(exact["next_cursor"].is_null());
        assert!(exact.get("truncated").is_none());

        // dedup: "day" exact-day boundary (2 distinct days at limit 2): has_more false, truncated omitted.
        let by_day = super::run_mcp_probe(
            root,
            conn,
            "search",
            &serde_json::json!({"query": "lantern", "dedup": "day", "limit": 2}),
        )
        .unwrap();
        assert_eq!(by_day["returned"], 2);
        assert_eq!(by_day["days_returned"], 2);
        assert_eq!(by_day["has_more"], false);
        assert!(by_day["next_cursor"].is_null());
        assert!(by_day.get("truncated").is_none());

        // compact: true carries the same metadata.
        let compact = super::run_mcp_probe(
            root,
            conn,
            "search",
            &serde_json::json!({"query": "lantern", "compact": true, "limit": 2}),
        )
        .unwrap();
        assert_eq!(compact["returned"], 2);
        assert_eq!(compact["has_more"], true);
        assert_eq!(compact["truncated"], true);

        // summary: true omits all four fields.
        let summary = super::run_mcp_probe(
            root,
            conn,
            "search",
            &serde_json::json!({"query": "lantern", "summary": true}),
        )
        .unwrap();
        for key in ["returned", "days_returned", "has_more", "truncated"] {
            assert!(summary.get(key).is_none(), "summary unexpectedly had {key}");
        }
    }
}
