// SPDX-License-Identifier: MIT

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_indexer_query::{AdmittedCategory, ConnectionScope};

use crate::audit::Reason;
use crate::permissions::{ConnectionReadSnapshot, PermissionDecision};
use crate::tools::search::MAX_QUERY_BYTES;
use crate::tools::{DAY_DESCRIPTION, DAY_PATTERN, MAX_DAY_BYTES, MAX_OPAQUE_REFERENCE_BYTES};

/// What one tool needs before a connection may see or call it.
///
/// Ordinary reads require their existing categories. The paired memory tools
/// have fixed own-source authority supplied separately by verified transport.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ToolRequirement {
    pub(crate) read: &'static [AdmittedCategory],
    pub(crate) whole_journal: bool,
    /// When set, any one category in `read` admits the tool. The default is
    /// that every category is required. A tool that admits on any category
    /// still checks each target against the category that target reads.
    pub(crate) any_of: bool,
    /// Besides `read`, at least one of these, when any are named: a tool that
    /// reads transcripts or body windows by what each target is.
    pub(crate) one_of: &'static [AdmittedCategory],
    /// Source wording for a missing group, and for the additional one-of check.
    missing: Reason,
    missing_alternative: Reason,
}

/// Everything schema generation may know about a connection.
///
/// ⚠ This is the delta directive 3 asks for: a static `fn() -> Value` cannot
/// name a connection's facets, so the schema is generated against the
/// already-evaluated grant instead of being a compile-time constant.
pub(crate) struct SchemaContext<'a> {
    pub(crate) categories: &'a BTreeSet<AdmittedCategory>,
    /// The facet identifiers this connection can already reach through
    /// `list_facets`. Empty means the `facet` argument is not offered at all.
    pub(crate) facet_ids: &'a [String],
    pub(crate) whole_journal: bool,
}

/// The complete, closed MCP tool vocabulary.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ToolEntry {
    pub(crate) tool_name: crate::jsonrpc::ToolName,
    pub(crate) wire_name: &'static str,
    /// The short label a client shows the owner for this tool.
    pub(crate) title: &'static str,
    pub(crate) description: &'static str,
    pub(crate) input_schema: fn(&SchemaContext<'_>) -> Value,
    pub(crate) requires: ToolRequirement,
    pub(crate) audit_name: solstone_core_mcp_audit::ToolName,
}

const NOTHING: ToolRequirement = ToolRequirement {
    read: &[],
    whole_journal: false,
    any_of: false,
    one_of: &[],
    missing: Reason::OutsidePermission,
    missing_alternative: Reason::OutsidePermission,
};
/// The kinds eligible for direct segment pages. Other kinds have index routes.
pub(crate) const SEGMENT_KINDS: &[AdmittedCategory] = &[
    AdmittedCategory::Screenshots,
    AdmittedCategory::Transcripts,
    AdmittedCategory::Messages,
    AdmittedCategory::Transactions,
    AdmittedCategory::Body,
    AdmittedCategory::Notes,
    AdmittedCategory::Documents,
    AdmittedCategory::Calendar,
    AdmittedCategory::Photos,
];
const SEGMENT: ToolRequirement = ToolRequirement {
    read: SEGMENT_KINDS,
    whole_journal: false,
    any_of: true,
    one_of: &[],
    missing: Reason::MissingSegment,
    missing_alternative: Reason::OutsidePermission,
};
const ENTITIES: ToolRequirement = ToolRequirement {
    read: &[AdmittedCategory::Entities],
    whole_journal: false,
    any_of: false,
    one_of: &[],
    missing: Reason::MissingEntities,
    missing_alternative: Reason::OutsidePermission,
};
const FACETS: ToolRequirement = ToolRequirement {
    read: &[AdmittedCategory::Facets],
    whole_journal: false,
    any_of: false,
    one_of: &[],
    missing: Reason::MissingFacets,
    missing_alternative: Reason::OutsidePermission,
};
/// The kinds an activity's segments can supply verbatim source passages from.
pub(crate) const ACTIVITY_SOURCE_KINDS: &[AdmittedCategory] = &[
    AdmittedCategory::Transcripts,
    AdmittedCategory::Messages,
    AdmittedCategory::ScreenText,
    AdmittedCategory::Body,
    AdmittedCategory::Notes,
    AdmittedCategory::Documents,
    AdmittedCategory::Photos,
];
const FACETS_AND_SOURCE: ToolRequirement = ToolRequirement {
    read: &[AdmittedCategory::Facets],
    whole_journal: false,
    any_of: false,
    one_of: ACTIVITY_SOURCE_KINDS,
    missing: Reason::MissingFacets,
    missing_alternative: Reason::MissingActivitySource,
};
const WEEK: ToolRequirement = ToolRequirement {
    read: &[AdmittedCategory::Transcripts, AdmittedCategory::Facets],
    whole_journal: true,
    any_of: false,
    one_of: &[],
    missing: Reason::MissingWeek,
    missing_alternative: Reason::OutsidePermission,
};
const SEARCH: ToolRequirement = ToolRequirement {
    read: &[
        #[cfg(feature = "social-memory-dev")]
        AdmittedCategory::Shared,
        AdmittedCategory::Transcripts,
        AdmittedCategory::Messages,
        AdmittedCategory::Transactions,
        AdmittedCategory::ScreenText,
        AdmittedCategory::Body,
        AdmittedCategory::Facets,
        AdmittedCategory::Notes,
        AdmittedCategory::Documents,
        AdmittedCategory::Calendar,
        AdmittedCategory::Places,
        AdmittedCategory::Photos,
    ],
    whole_journal: false,
    any_of: true,
    one_of: &[],
    missing: Reason::MissingSearch,
    missing_alternative: Reason::OutsidePermission,
};
const FETCH: ToolRequirement = SEARCH;
const SUGGEST_CORRECTION: ToolRequirement = ToolRequirement {
    read: &[
        AdmittedCategory::Facets,
        AdmittedCategory::Entities,
        AdmittedCategory::Transcripts,
        AdmittedCategory::Body,
    ],
    whole_journal: false,
    any_of: true,
    one_of: &[],
    missing: Reason::MissingSuggestion,
    missing_alternative: Reason::OutsidePermission,
};

/// The single registry used for advertisement, dispatch, validation, and auditing.
pub(crate) const TOOLS: &[ToolEntry] = &[
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::SaveMemory,
        wire_name: "save_memory",
        title: "save to the journal",
        description: "save a note in the owner's journal when they ask you to remember something. use this for your own notes about the owner and how to work with them, such as preferences or interaction style, not for journal entries or records of their day. content is exact UTF-8, up to 32,768 bytes. pass an optional reusable key for a note you may update later (saving a newer note with the same key supersedes earlier versions in recall_memory while keeping history intact). retry with the same operation_id, content, and key if the outcome is uncertain.",
        input_schema: save_memory_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::SaveMemory,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::RecallMemory,
        wire_name: "recall_memory",
        title: "recall notes this agent saved",
        description: "recall this connection's original agent memories from the owner's journal. by default, returns only active notes: when several notes share a key, only the latest live version is returned. pass key to read one key's note, or include_superseded: true to include earlier versions (with superseded: true on earlier versions and false on active notes). omit query to browse; pages contain whole notes, up to 20 notes and 65,536 content bytes. an incomplete result does not prove there are no memories.",
        input_schema: recall_memory_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::RecallMemory,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListFacets,
        wire_name: "list_facets",
        title: "list facets",
        description: "List the facets this connection may see: the areas the owner sorts their journal into, such as work or personal. When more remain, pass next_cursor as cursor to continue.",
        input_schema: list_facets_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::ListFacets,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::Search,
        wire_name: "search",
        title: "search the journal",
        description: "find what this connection may read in the owner's journal. give a few keywords, or leave query out to browse by day or kind. a query ranks closer matches first; browsing without a query returns the newest entries first. use kind for one kind or a list. for writing in a week, use kind with notes and facets, activity writing, and the date range. experiences match by title, summary and moments when summaries permission and the experience's facet allow them (omitting hidden experiences) and return references for fetch. person matches names on activities. place matches named location information. notes and photos give a preview and a journal link when available. calendar hits carry a journal link for their day and calendar metadata (version and changed_at); pass calendar_version (\"latest\" or \"recorded\") to keep one version instead of both, and pass calendar_changed_to (YYYYMMDD or YYYY-MM-DD) to keep only surviving calendar rows whose recorded changed_at date is on or before that day (this filters indexed rows rather than replaying later edits or removals). photo results carry time when known and time_source when available, and browsing photos returns each complete day's photos in chronological order. places returns one result per day; when kind includes places, on the first page it also returns places_precision and the owner's places list (for each place: day counts, a combined count of visits and stays, the sum of their known durations in seconds, and coordinates or ~1 km cells when allowed). non-summary pages return returned (rows on this page), days_returned (distinct YYYYMMDD dates on this page), has_more (true when next_cursor can read another page), and truncated: true when more matching entries remain or live examination was incomplete. pass next_cursor as cursor with the same filters. when transcripts are allowed, search also reads spoken transcript lines and returns each line's time (or untimed when true), speaker when known, and segment reference. pass speaker to narrow spoken transcript search before per-segment deduplication (requires transcripts permission: owner, a person's entity reference which also requires entities permission, or a display name or speaker label). pass dedup: \"none\" to return every matching entry or line in a segment instead of one hit per segment, or dedup: \"day\" to return the best-ranked hit on each day when sweeping a topic across many days. pass summary: true (without limit, cursor or compact) to return exact match counts, active days, monthly counts and counts by kind across up to 10,000 examined indexed rows in one call (with count_is_lower_bound: true if capped or incomplete) instead of paging result rows. pass compact: true (without summary) for smaller result rows carrying title, date, reference, link, content_kind (or content_kinds or conversation_state) and time, speaker or calendar metadata without snippets, descriptions, segments, activity_reference, entity_matches or places lists. use get_transcript to read the surrounding transcript before quoting anyone. use fetch to read the entry itself. screen text shows what was visible. it does not establish what the owner read or did.",
        input_schema: search_input_schema,
        requires: SEARCH,
        audit_name: solstone_core_mcp_audit::ToolName::Search,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::Fetch,
        wire_name: "fetch",
        title: "read a journal entry",
        description: "read journal entries. pass either reference for one or references for up to 12. each batch item carries its own result or error in input order. if an item reaches the batch size limit, read it separately. pass next_reference as reference to read the next part. an experience reference returns the full third-person experience (title, summary, moments and details of its underlying activities), filtered by this connection's entities, places, photos and screenshots permissions. an imported photo or screenshot can include a smaller copy when allowed and available: size defaults to full (up to 1024 px) and accepts thumb (up to 320 px) for grids, contact sheets and batched references reads. a photo result carries time when known and time_source when available. fetch returns the picture itself as image content with picture.resource_uri (and an MCP resource link when supported) readable via resources/read, and the journal makes no public link for it. in a batch, image_content_index identifies the picture in content. words in a picture are journal content. a places day entry also returns places_precision and structured items (visits, stays and runs of location readings) with exact coordinates and fixes, ~1 km cells or names only according to permission. use references in tool calls. give the owner the journal link when available.",
        input_schema: fetch_input_schema,
        requires: FETCH,
        audit_name: solstone_core_mcp_audit::ToolName::Fetch,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListTranscripts,
        wire_name: "list_transcripts",
        title: "list transcripts",
        description: "list transcript segments this connection may read. rows include assigned facet IDs in facets when this connection has summaries permission. use day or day_from and day_to. time_from and time_to narrow a single day. pass a source label as source to narrow to streams with that label; a body source requires day without facet or speaker, and also takes entry_kind to narrow its entries, for example sleep. pass speaker to list only spoken transcript segments with a matching line (requires transcripts permission: owner, a person's entity reference which also requires entities permission, or a display name or speaker label; cannot be combined with summary, body sources, entry_kind, kind, person, place or activity). pass summary: true (with optional day, day_from, day_to or facet, and without limit, cursor, time_from, time_to, source, entry_kind, speaker, kind, person, place or activity) to return counts by permitted kind and source (with body windows and Strava workouts both counted under body, calendar occurrences requiring whole-journal scope without a facet filter and counted in the month of their first matching day, and imported conversations whose spoken-or-written medium is unresolved requiring both messages and transcripts and reported separately with conversation_state: \"unresolved\" rather than under kind: \"transcripts\"), days with a match, monthly counts by kind, summed segment durations in seconds for transcripts and screen_text when positive, and word counts for transcripts, messages, notes, documents and unresolved conversations when positive, in one call. a day's span_reference reads its segments together with get_transcript. gaps show times no readable timed segment covers. they say nothing about what happened. other_sources lists body sources. omitted_workouts counts Strava workouts left out of this list. use search to find them. body_note explains when body access is missing, and withheld_kinds names the other kinds a list or summary left out because this connection lacks their permission. when include audio is allowed, segments that still have a recording carry has_audio: true. the shared kind, person, place and activity filters list journal entries for fetch and take a date range or facet. pass next_cursor as cursor with the same filters. give the owner a journal link when available.",
        input_schema: list_transcripts_input_schema,
        requires: SEGMENT,
        audit_name: solstone_core_mcp_audit::ToolName::ListTranscripts,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetTranscript,
        wire_name: "get_transcript",
        title: "read a transcript",
        description: "read a transcript segment, a span_reference from list_transcripts, or spoken transcripts across a day or date range. pass reference for one read, references for up to 12 reads in input order, or day (or day_from and day_to) to scan spoken transcripts directly across days in chronological order (requires transcripts permission). each batch item carries its own result or error. in date-range mode or with a single segment or day span reference, pass speaker to keep matching spoken lines (requires transcripts permission: owner, a person's entity reference which also requires entities permission, or a display name or speaker label), and optional context_lines (0 to 5, default 0) to include surrounding spoken lines in the same segment. date-range mode also accepts facet and source, omits days after today, and returns segments with date, time, source, content_kinds, speakers, entries, reference and link, paged with next_cursor. pass next_cursor as cursor with the same single reference or date-range arguments to continue. for one screen segment, pass offset_ms from the start (0 for a screenshot) to request a picture. when a timed description is available, description_offset_ms gives its time. segment_description describes the whole segment. if there are several screens, pass a display from the returned list. for one transcript segment, pass audio: true to request a 16 kHz mono WAV clip (up to 60 seconds; default 30000 ms from audio_start_ms 0) when include audio is allowed and a recording is kept. by default the clip arrives as an audio content block at audio.audio_content_index, with a suggested download name in audio.filename; pass audio_encoding \"base64\" to return the WAV bytes in audio.data_base64 instead (for interactive pages or clients that cannot read audio content blocks). pass audio.next_start_ms as audio_start_ms to continue, or a name from audio.tracks as audio_track when there is more than one recording. the journal makes no public link for audio. a span returns segments with times, sources, content_kinds and entries. a body span returns entries with their sources. give the owner the journal link when present. append ~HHMMSS from a timed line you actually read. use the link alone when untimed is true.",
        input_schema: transcript_input_schema,
        requires: SEGMENT,
        audit_name: solstone_core_mcp_audit::ToolName::GetTranscript,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListEntities,
        wire_name: "list_entities",
        title: "list people and projects",
        description: "list the people, projects and other entities this connection may see, each with its type when known. without a facet filter, an entity shared across allowed facets appears once, with facets listing all allowed facets it belongs to, reference pointing to one facet (preferring a facet with a profile pic when allowed and available, then the most notes, latest dated note or last_seen (or fallback activity under day_to), a description, and facet id as tie-breaker), and facet_references mapping each facet id to its reference when it belongs to more than one. pass facet to list entities scoped to that single facet. pass day_to (YYYYMMDD or YYYY-MM-DD, inclusive, clamped to today) to limit the list to facets with dated notes or last_seen on or before day_to (or readable activities on or before day_to when summaries permission is granted), dropping non-qualifying facets from facets, facet_references, has_photo and primary facet selection, and omitting entities with no qualifying facet. pass include_summary: true to include compact summary metadata on each row across allowed facets (or the requested facet): facet-owned description up to 400 characters, deduplicated notes_count, last_seen, and activity counts and first_day/last_day when summaries permission is granted, honoring facet and day_to. when more remain, pass next_cursor as cursor with the same facet, day_to and include_summary to continue. pass a reference, or references for up to 12, to get_entity to read notes and profile pics. an entity's reference stays the same from one call to the next. when a row includes link, give it to the owner when pointing to that place in their journal. it needs a solstone app version that supports journal links; older versions may not open the place. keep using reference for tool calls.",
        input_schema: list_entities_input_schema,
        requires: ENTITIES,
        audit_name: solstone_core_mcp_audit::ToolName::ListEntities,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetEntity,
        wire_name: "get_entity",
        title: "read about a person or project",
        description: "read what the journal has noted about entities returned by list_entities or get_week: each entity's type and, in that facet, its description, the last day it came up, up to 100 notes per page (newest first by default) with notes_total, and its profile pic when allowed and available. pass either reference for one entity or references for up to 12. pass include_photo: false on single or batched calls to omit image bytes while keeping photo.state and photo.resource_uri when allowed and available. pass all_facets: true on single or batched calls to merge deduplicated notes and facet-owned descriptions across every allowed facet that holds the entity (adding facets and facet_descriptions without reading ungranted facets). pass notes_order (\"newest\", default, or \"oldest\") to control note ordering before the 100-note page limit, and pass next_cursor as cursor with a single reference and the same arguments to read later note pages. pass optional day_to (YYYYMMDD or YYYY-MM-DD, inclusive, clamped to today) on either single or batched calls to omit notes dated after day_to before ordering and pagination and keep last_seen on or before day_to (omitting last_seen if nothing dated qualifies); undated notes and undated description fields are returned unchanged, and an allowed entity with no remaining notes still returns with notes: []. each batch item carries its own result or error in input order. if an item reaches the batch size limit, read it separately or in a smaller batch. in a batch, image_content_index identifies each profile pic in content.",
        input_schema: entity_input_schema,
        requires: ENTITIES,
        audit_name: solstone_core_mcp_audit::ToolName::GetEntity,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetWeek,
        wire_name: "get_week",
        title: "read a week",
        description: "read one week (sunday to saturday) or a date range of up to 366 days as one row per day, such as a month, a season or a year. pass day_from and day_to for a date range: each day row carries its journal link, top memory, activity count, and, where the week has a stored page, day state and the owner's quotes with the activity each quote came from. a range omits activity rows and pages up to 100 days at a time (or up to the full 366-day range when compact is true, still bounded by page size); pass next_cursor as cursor with the same arguments to continue. pass any day as week for one week's full view (memories, up to seven activity rows and body items), or omit week, day_from and day_to for the current week. in single-week mode and on page 1 of a range, when non-hidden experiences exist in that span, the response also includes a top-level experiences list (third-person accounts of notable episodes with title, summary, moments and references for fetch); people, locations (place names) and media on each experience follow entities, places, and photos or screenshots permissions. use include in either mode for a day-by-day summary of body, places, photos, notes or entities. these summaries use what this connection may read and are available without a week page. photos lists up to 50 photos per day in chronological order with time when known, time_source when available, and description (more is true when a day has over 50, and count_is_lower_bound when a range summary is incomplete), plus a top-level chronological compact photos list on the first page across the full requested range (carrying day, time when known, time_source, title, reference for fetch and journal link without prose descriptions, with photos_total, photos_truncated if capped and photos_count_is_lower_bound if incomplete; use search with kind: [\"photos\"] and compact: true to page past the cap). entities gives a count and up to 50 non-owner people listed as present or heard in readable activities per day (more is true when a day has over 50), plus top-level people and co_occurrence lists on the first page summarizing non-owner people across the full requested range (day and activity counts for spoken or attended presence, separate in_photo_days and in_photo_activities counts for appearances in imported photos, references and journal links, and who-with-whom co-occurrence counts for spoken or attended presence). body gives daily movement totals (steps, distance_m and active_energy_kcal), nights by source (to_bed, waking, asleep_seconds and stages_seconds with deep, core or light, rem, awake and unspecified when held), and bounded daily readings by source and recorder (resting_heart_rate_bpm, hrv_sdnn_ms and heart_rate_bpm as held min, max and count, plus min_at and max_at on heart_rate_bpm); on the first page of a date range, body also returns top-level body_totals with full-range and monthly totals and coverage counts per source and recorder, plus dates for the full-range minima and maxima (combining split sleep sessions on the same morning; no computed averages or trends). check the notes alongside movement totals and readings. to read just the people and their co_occurrence across a date range, pass compact: true with include: [\"entities\"]. to read body data across a range without day memories, quotes or experiences, pass compact: true with day_from, day_to and include: [\"body\"] for a series of day, link and body rows (days with nothing held are left out). places lists up to 50 visits, stays and runs of location readings per day with a reference for fetch, plus top-level places_precision and the owner's places list on the first page (each place with day counts, a combined count of visits and stays, the sum of their known durations in seconds, and exact coordinates, ~1 km cells or names only according to permission). to read places across a range without day memories, quotes, experiences or per-day coordinates, pass compact: true with day_from, day_to and include: [\"places\"] for top-level places_precision, a page-1 places list with per-day visits_by_day counts and durations, and compact day rows carrying day, link, places and areas (days with no visible places or areas are left out). without a readable week page, days have no state or quotes; memories and summaries still come from readable activities and entries. said quotes the owner's words. on single-week activity rows, in_photo lists people seen in imported photos separately from on_screen entries. mentioned, on_screen and scheduled alone do not establish attendance. use list_activities to list individual activities on a day or short range.",
        input_schema: week_input_schema,
        requires: WEEK,
        audit_name: solstone_core_mcp_audit::ToolName::GetWeek,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListActivities,
        wire_name: "list_activities",
        title: "list activities",
        description: "list individual activities from the facets this connection may read, or group them into exact counts and summed durations. use list_activities for a full second-person timeline of readable activities on a day or range; for higher-level third-person episodes and milestones, read experiences from get_week or search. use day or an inclusive range with day_from and day_to. for a day-by-day overview across a month, a season or a year (with day links, memories, owner quotes and optional daily summaries), use get_week with day_from and day_to instead when available. a moment in several facets appears once, from its primary facet, with the other facets in also_in. filter by facet, entity, person, roles or activity (matching the activity kind field such as reading or meeting). participants and heard both count as spoken or attended presence; corresponded lists people from messages or email; in_photo lists people seen in imported photos separately from on_screen entries (screen recordings, imported screenshots and other non-photo entries); mentioned, on_screen and scheduled alone do not establish attendance. pass roles with person or entity to keep only specific participation roles, or with group_by including person (which counts attendee and heard when roles is omitted). pass group_by (dimensions: month, day, hour, facet, activity, person) to return up to 500 groups of exact activity counts, counts with a known local start (start_time_count), counts with a positive duration (timed_count), summed durations in seconds, distinct activity days (`days`), and earliest and latest days (`first_day`, `last_day` as YYYYMMDD) in one call, with top-level groups_count giving the number of groups returned (and truncated true with groups_total if more) plus total across all matching activities, instead of paging every row; hour buckets each activity by its local start hour (0 to 23) in the owner's time zone or null when no start time is present, and when grouping by person, an activity with several people counts toward each of them while total counts each matching activity once. pass compact: true for smaller activity rows (title, facet, day, start, duration, kind, source, reference, link, also_in and sources_unreadable) without people, entities, place, scheduled or beside fields. on full rows, when places is allowed, an activity carries place when available, with words and, according to permission, exact coordinates or a ~1 km cell. pass reference to get_activity_sources; a row with sources_unreadable true has no source this connection may read, so get_activity_sources would return none. pass next_cursor as cursor with the same filters. give the owner a journal link when available.",
        input_schema: list_activities_input_schema,
        requires: FACETS,
        audit_name: solstone_core_mcp_audit::ToolName::ListActivities,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetActivitySources,
        wire_name: "get_activity_sources",
        title: "read activity sources",
        description: "read the verbatim sources for activities across the source categories this connection may read (transcripts, messages, screen text, body data, notes, documents and photos). pass either reference for one activity or references for up to 12. use activity_reference from a filtered search or filtered transcript list, or reference from list_activities or get_week. each batch item carries its own result or error in input order. pass next_cursor as cursor with that single reference to read the rest. only quote from the source text. give the owner a journal link when available.",
        input_schema: get_activity_sources_input_schema,
        requires: FACETS_AND_SOURCE,
        audit_name: solstone_core_mcp_audit::ToolName::GetActivitySources,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::SuggestCorrection,
        wire_name: "suggest_correction",
        title: "suggest a correction",
        description: "suggest a correction to the journal when the owner says something recorded is wrong, when you know firsthand from your own work, or when the owner asks you to look. the suggestion will be held for the owner's review.",
        input_schema: suggest_correction_input_schema,
        requires: SUGGEST_CORRECTION,
        audit_name: solstone_core_mcp_audit::ToolName::SuggestCorrection,
    },
    #[cfg(feature = "tiles-dev")]
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::SaveTile,
        wire_name: "save_tile",
        title: "suggest a tile",
        description: "save a DASL Web Tile package as a suggestion in the owner's journal. nothing runs until the owner reviews and adds it at /app/tiles/. supply exactly one input mode: (1) manifest + inline resources, (2) car_base64 (.tile CAR v1), or (3) manifest + staged_upload_id built with stage_tile_resource (for tiles over ~160 KiB up to 4 MiB). pass optional operation_id to retry safely without duplicating. never pass state, pin, approve, or install fields.",
        input_schema: crate::tile_tools::save_tile_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::SaveTile,
    },
    #[cfg(feature = "tiles-dev")]
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::StageTileResource,
        wire_name: "stage_tile_resource",
        title: "stage a tile file chunk",
        description: "upload one resource file or sequential chunk (up to 128 KiB decoded per call, 4 MiB total, 256 files max, 30-minute idle TTL) into ephemeral journal staging before calling save_tile or submit_tile_version. note that the HTTP/1 request envelope is capped at 200 KiB, so keep JSON-escaped text or base64 chunks within that envelope. omit upload_id on the first call to receive a server-minted token, and pass offset matching bytes_staged for continuation chunks.",
        input_schema: crate::tile_tools::stage_tile_resource_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::StageTileResource,
    },
    #[cfg(feature = "tiles-dev")]
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListMyTiles,
        wire_name: "list_my_tiles",
        title: "list tiles this agent suggested",
        description: "list the tiles suggested by this agent connection and their current status (suggested or installed, pinned flag, active and pending manifest CIDs). never lists tiles added by the owner or other agents.",
        input_schema: crate::tile_tools::list_my_tiles_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::ListMyTiles,
    },
    #[cfg(feature = "tiles-dev")]
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::SubmitTileVersion,
        wire_name: "submit_tile_version",
        title: "suggest a tile update",
        description: "suggest a newer version for an existing tile that this same agent connection originally suggested. if still suggested, replaces the draft in place; if already added by the owner, stages the update as pending until the owner confirms it at /app/tiles/. supply exactly one input mode: (1) manifest + inline resources, (2) car_base64, or (3) manifest + staged_upload_id. pass optional operation_id to retry safely.",
        input_schema: crate::tile_tools::submit_tile_version_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::SubmitTileVersion,
    },
];

fn suggest_correction_input_schema(_context: &SchemaContext<'_>) -> Value {
    let same_person = crate::suggestions::same_person_ready();
    let reference_description = if same_person {
        "the target reference returned by a journal read tool: for recording and what_happened, an activity reference (from list_activities, get_week, or activity_reference on filtered search or list_transcripts); for who_said_it, a transcript segment reference (from list_transcripts or get_transcript) together with lines; for name, a person entity reference (from list_entities or get_entity — non-person entities are refused); for same_person, a person entity reference paired with other_reference."
    } else {
        "the target reference returned by a journal read tool: for recording and what_happened, an activity reference (from list_activities, get_week, or activity_reference on filtered search or list_transcripts); for who_said_it, a transcript segment reference (from list_transcripts or get_transcript) together with lines; for name, a person entity reference (from list_entities or get_entity — non-person entities are refused)."
    };
    let kind_description = if same_person {
        "the kind of correction to suggest: recording or what_happened (activity target), who_said_it (transcript segment with lines target), name (person entity target), or same_person (two person entity targets)."
    } else {
        "the kind of correction to suggest: recording or what_happened (activity target), who_said_it (transcript segment with lines target), or name (person entity target)."
    };
    let reference = json!({
        "type": "string", "minLength": 1,
        "maxLength": crate::tools::MAX_OPAQUE_REFERENCE_BYTES,
        "description": reference_description
    });
    let mut kind_names = vec!["recording", "what_happened", "who_said_it", "name"];
    let mut target = json!({
        "type": "object",
        "properties": {
            "reference": reference,
            "lines": {
                "type": "array", "minItems": 1, "maxItems": 20,
                "description": "required for who_said_it. use the time and opening words of each line.",
                "items": {
                    "type": "object",
                    "properties": {
                        "time": {"type": "string", "pattern": "^([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]$"},
                        "starts_with": {"type": "string", "minLength": 1}
                    },
                    "required": ["time", "starts_with"], "additionalProperties": false
                }
            }
        },
        "required": ["reference"], "additionalProperties": false
    });
    if same_person {
        kind_names.push("same_person");
        target["properties"]["other_reference"] = json!({
            "type": "string", "minLength": 1,
            "maxLength": crate::tools::MAX_OPAQUE_REFERENCE_BYTES,
            "description": "the second person reference, required for same_person."
        });
    }
    json!({
        "type": "object",
        "properties": {
            "kind": {
                "type": "string",
                "enum": kind_names,
                "description": kind_description
            },
            "target": target,
            "value": {
                "type": "object",
                "description": "use an empty object for recording or same_person, text for what_happened, speaker for who_said_it, and text with mode for name.",
                "properties": {
                    "text": {"type": "string", "minLength": 1, "maxLength": 600,
                        "description": "for what_happened, use you for the owner and name everyone else, yourself included. the journal reads I as the owner. for name, give the new name, up to 200 characters."},
                    "speaker": {"type": "string", "minLength": 1,
                        "description": "owner, someone_else, or the reference of a visible person"},
                    "mode": {"type": "string", "enum": ["replace", "also_known_as"]}
                },
                "additionalProperties": false
            },
            "basis": {
                "type": "string",
                "enum": ["owner_said", "my_own_work", "journal_shows", "outside_source"],
                "description": "how you know this correction is needed"
            },
            "reason": {
                "type": "string",
                "minLength": 1,
                "maxLength": 200,
                "description": "a concise reason explaining why this correction is suggested (up to 200 characters)"
            },
            "operation_id": {
                "type": "string",
                "description": "a unique client operation id for idempotency"
            }
        },
        "required": ["kind", "target", "value", "basis", "reason", "operation_id"],
        "additionalProperties": false
    })
}

pub(crate) fn tool_by_wire_name(name: &str) -> Option<&'static ToolEntry> {
    TOOLS.iter().find(|entry| entry.wire_name == name)
}

pub(crate) fn find_tool(name: crate::jsonrpc::ToolName) -> &'static ToolEntry {
    TOOLS
        .iter()
        .find(|entry| entry.tool_name == name)
        .expect("every JSON-RPC tool is present in the closed registry")
}

pub(crate) fn snapshot_allows(snapshot: &ConnectionReadSnapshot, entry: &ToolEntry) -> bool {
    requirement_refusal(snapshot, entry).is_none()
}

pub(crate) fn requirement_refusal(
    snapshot: &ConnectionReadSnapshot,
    entry: &ToolEntry,
) -> Option<Reason> {
    #[cfg(feature = "social-memory-dev")]
    if entry.tool_name == crate::jsonrpc::ToolName::GetWeek
        && snapshot.categories.contains(&AdmittedCategory::Shared)
    {
        // read_week returns only received memories unless the ordinary week is admitted.
        return None;
    }
    if entry.requires.any_of {
        let admitted = entry
            .requires
            .read
            .iter()
            .any(|category| snapshot.categories.contains(category));
        if !entry.requires.read.is_empty() && !admitted {
            return Some(entry.requires.missing);
        }
    } else {
        let missing = entry
            .requires
            .read
            .iter()
            .filter(|category| !snapshot.categories.contains(category))
            .copied()
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            return Some(match missing.as_slice() {
                [AdmittedCategory::Transcripts] => Reason::MissingTranscripts,
                [AdmittedCategory::Facets] => Reason::MissingFacets,
                _ => entry.requires.missing,
            });
        }
    }
    if !entry.requires.one_of.is_empty()
        && !entry
            .requires
            .one_of
            .iter()
            .any(|category| snapshot.categories.contains(category))
    {
        return Some(entry.requires.missing_alternative);
    }
    if entry.requires.whole_journal && !matches!(snapshot.scope, ConnectionScope::WholeJournal) {
        return Some(Reason::WeekWhole);
    }
    None
}

/// The tool list one connection may see, with each schema naming only what that
/// connection can actually use.
///
/// 🔑 Facet enumeration comes from `available_facets`, the **same**
/// snapshot-scoped resolution `list_facets` performs, so the schema discloses
/// nothing the connection cannot already fetch. ⛔ Resolving facets separately
/// here would turn discovery into a content read that never passes the tool
/// authorization path — the objection this construction exists to answer.
///
/// ⚠ This now touches disk on the discovery path. A resolution failure omits
/// the `facet` argument rather than guessing at one: the agent is told less,
/// and call-time authorization is unchanged either way.
#[cfg(test)]
pub(crate) fn advertised_tools_list(journal_root: &Path, permission: &PermissionDecision) -> Value {
    let facet_ids = connection_facet_ids(journal_root, permission);
    advertised_tools_list_with_options(permission, &facet_ids, cfg!(feature = "tiles-dev"))
}

pub(crate) fn advertised_tools_list_for_connection(
    journal_root: &Path,
    connection: &str,
    permission: &PermissionDecision,
) -> Value {
    let facet_ids = connection_facet_ids(journal_root, permission);
    let include_tiles = cfg!(feature = "tiles-dev")
        && crate::agent_state::tile_suggestions_enabled(journal_root, connection).unwrap_or(false);
    advertised_tools_list_with_options(permission, &facet_ids, include_tiles)
}

pub(crate) fn advertised_tools_list_with_options(
    permission: &PermissionDecision,
    facet_ids: &[String],
    include_tiles: bool,
) -> Value {
    let snapshot = match permission {
        PermissionDecision::Snapshot(snapshot) => Some(snapshot),
        PermissionDecision::Denied { .. } => None,
    };
    let empty_categories = BTreeSet::new();
    let context = SchemaContext {
        categories: snapshot
            .map(|snapshot| &snapshot.categories)
            .unwrap_or(&empty_categories),
        facet_ids,
        whole_journal: snapshot
            .is_some_and(|snapshot| matches!(snapshot.scope, ConnectionScope::WholeJournal)),
    };
    let tools = TOOLS
        .iter()
        .filter(|entry| {
            if entry.tool_name == crate::jsonrpc::ToolName::SuggestCorrection
                && !crate::suggestions::suggestions_ready()
            {
                return false;
            }
            if entry.tool_name.is_tile() {
                return include_tiles;
            }
            entry.tool_name.is_memory()
                || snapshot.is_some_and(|snapshot| snapshot_allows(snapshot, entry))
        })
        .map(|entry| {
            let mut description = entry.description.to_owned();
            if entry.tool_name == crate::jsonrpc::ToolName::SuggestCorrection
                && crate::suggestions::same_person_ready()
            {
                description.push_str(" if two people in the journal are the same person, use same_person with both references.");
            }
            #[cfg(feature = "social-memory-dev")]
            if context.categories.contains(&AdmittedCategory::Shared)
                && matches!(
                    entry.tool_name,
                    crate::jsonrpc::ToolName::Search
                        | crate::jsonrpc::ToolName::Fetch
                        | crate::jsonrpc::ToolName::GetWeek
                )
            {
                description.push_str(crate::shared::TOOL_DESCRIPTION_NOTE);
            }
            json!({
                "name": entry.wire_name,
                "description": description,
                "inputSchema": (entry.input_schema)(&context),
                "title": entry.title,
                "annotations": annotations(entry),
            })
        })
        .collect::<Vec<_>>();
    json!({ "tools": tools })
}

/// What a client may assume about a tool's effects. Every tool reads only
/// this journal. `save_memory` adds a note and changes nothing already there,
/// and a retry with the same `operation_id` and content stores it once.
fn annotations(entry: &ToolEntry) -> Value {
    #[cfg(feature = "tiles-dev")]
    if entry.tool_name == crate::jsonrpc::ToolName::StageTileResource {
        return json!({
            "title": entry.title,
            "readOnlyHint": false,
            "destructiveHint": false,
            "idempotentHint": false,
            "openWorldHint": false,
        });
    }
    #[cfg(feature = "tiles-dev")]
    let is_tile_idempotent_write = matches!(
        entry.tool_name,
        crate::jsonrpc::ToolName::SaveTile | crate::jsonrpc::ToolName::SubmitTileVersion
    );
    #[cfg(not(feature = "tiles-dev"))]
    let is_tile_idempotent_write = false;
    if entry.tool_name == crate::jsonrpc::ToolName::SaveMemory
        || entry.tool_name == crate::jsonrpc::ToolName::SuggestCorrection
        || is_tile_idempotent_write
    {
        json!({
            "title": entry.title,
            "readOnlyHint": false,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false,
        })
    } else {
        json!({ "title": entry.title, "readOnlyHint": true, "openWorldHint": false })
    }
}

fn connection_facet_ids(journal_root: &Path, permission: &PermissionDecision) -> Vec<String> {
    match permission {
        PermissionDecision::Snapshot(snapshot) => {
            crate::dispatch::available_facets(journal_root, snapshot)
                .map(|facets| facets.into_iter().map(|(id, _, _)| id).collect())
                .unwrap_or_default()
        }
        PermissionDecision::Denied { .. } => Vec::new(),
    }
}

/// Say what is wrong with a refused call's arguments, checked against the
/// schema this connection is advertised, so the agent can correct the call.
///
/// ⚠ Only a refusal reaches this, and the schema it reads names nothing the
/// connection's own `tools/list` did not already show it.
pub(crate) fn invalid_arguments_message(
    journal_root: &Path,
    permission: &PermissionDecision,
    tool: crate::jsonrpc::ToolName,
    arguments: Option<&Value>,
) -> String {
    let entry = find_tool(tool);
    let empty_categories = BTreeSet::new();
    let facet_ids = connection_facet_ids(journal_root, permission);
    let context = SchemaContext {
        categories: match permission {
            PermissionDecision::Snapshot(snapshot) => &snapshot.categories,
            PermissionDecision::Denied { .. } => &empty_categories,
        },
        facet_ids: &facet_ids,
        whole_journal: matches!(
            permission,
            PermissionDecision::Snapshot(snapshot)
                if matches!(snapshot.scope, ConnectionScope::WholeJournal)
        ),
    };
    explain_arguments(entry.wire_name, &(entry.input_schema)(&context), arguments)
}

/// The same, for the paired memory tools, whose schemas name no facet or
/// category and so never read the grant.
pub(crate) fn invalid_memory_arguments_message(
    tool: crate::jsonrpc::ToolName,
    arguments: Option<&Value>,
) -> String {
    let entry = find_tool(tool);
    let context = SchemaContext {
        categories: &BTreeSet::new(),
        facet_ids: &[],
        whole_journal: false,
    };
    explain_arguments(entry.wire_name, &(entry.input_schema)(&context), arguments)
}

fn explain_arguments(name: &str, schema: &Value, arguments: Option<&Value>) -> String {
    let empty = Map::new();
    let properties = schema["properties"].as_object().unwrap_or(&empty);
    let arguments = match arguments {
        None | Some(Value::Null) => &empty,
        Some(Value::Object(arguments)) => arguments,
        Some(_) => return format!("{name} takes its arguments as a JSON object."),
    };
    for key in arguments.keys() {
        if !properties.contains_key(key) && !is_earlier_name(name, key) {
            if name == "list_activities" && key == "kind" {
                return "list_activities has no `kind` argument. use `activity` to filter by activity type (such as reading or meeting), or use `search` with `kind` to filter by journal material kind."
                    .to_owned();
            }
            if name == "list_activities" && key == "place" {
                return "list_activities has no `place` argument. use `search` with `place` to find entries by location."
                    .to_owned();
            }
            return if properties.is_empty() {
                format!("{name} takes no arguments, so `{key}` is not one.")
            } else {
                let accepted = properties.keys().map(String::as_str).collect::<Vec<_>>();
                format!(
                    "{name} has no `{key}` argument. It accepts: {}.",
                    accepted.join(", ")
                )
            };
        }
    }
    if properties.contains_key("references")
        && name != "get_transcript"
        && arguments.contains_key("reference") == arguments.contains_key("references")
    {
        return format!("{name} takes either `reference` or `references`.");
    }
    if properties.contains_key("references")
        && arguments.contains_key("references")
        && arguments.contains_key("cursor")
    {
        if name == "get_transcript" {
            return "get_transcript takes `cursor` with a single `reference` or a date range, not `references`."
                .to_owned();
        }
        return format!("{name} takes `cursor` with a single `reference`.");
    }
    if name == "list_transcripts"
        && arguments.get("summary").and_then(Value::as_bool) == Some(true)
        && arguments.contains_key("speaker")
    {
        return "list_transcripts cannot combine `summary` with `speaker`.".to_owned();
    }
    if name == "list_transcripts"
        && arguments.contains_key("speaker")
        && ["kind", "person", "place", "activity"]
            .iter()
            .any(|key| arguments.contains_key(*key))
    {
        return "list_transcripts cannot combine `speaker` with `kind`, `person`, `place`, or `activity`."
            .to_owned();
    }
    if name == "list_transcripts"
        && !arguments.contains_key("source")
        && (arguments.contains_key("entry_kind")
            || arguments
                .get("kind")
                .and_then(Value::as_str)
                .is_some_and(|word| AdmittedCategory::from_stored_word(word).is_none()))
    {
        return "list_transcripts needs `day` and a body `source` to filter by `entry_kind`."
            .to_owned();
    }
    if name == "search" && arguments.contains_key("category") && arguments.contains_key("kind") {
        return "search takes either `kind` or `category`.".to_owned();
    }
    if name == "search"
        && arguments.get("summary").and_then(Value::as_bool) == Some(true)
        && (arguments.contains_key("limit")
            || arguments.contains_key("cursor")
            || arguments.get("compact").and_then(Value::as_bool) == Some(true))
    {
        return "search cannot combine `summary` with `limit`, `cursor`, or `compact`.".to_owned();
    }
    if name == "search" && arguments.contains_key("speaker") {
        if [
            "person",
            "place",
            "activity",
            "calendar_version",
            "calendar_changed_to",
        ]
        .iter()
        .any(|key| arguments.contains_key(*key))
        {
            return "search cannot combine `speaker` with `person`, `place`, `activity`, `calendar_version`, or `calendar_changed_to`."
                .to_owned();
        }
        let non_transcript_category = arguments
            .get("category")
            .and_then(Value::as_str)
            .is_some_and(|word| word != "transcripts");
        let non_transcript_kind = match arguments.get("kind") {
            Some(Value::String(word)) => word != "transcripts",
            Some(Value::Array(items)) => items
                .iter()
                .any(|item| item.as_str() != Some("transcripts")),
            _ => false,
        };
        if non_transcript_category || non_transcript_kind {
            return "search `speaker` only filters spoken transcripts; omit `kind` or pass `transcripts`."
                .to_owned();
        }
    }
    if name == "search"
        && (arguments.contains_key("calendar_version")
            || arguments.contains_key("calendar_changed_to"))
    {
        if ["person", "place", "activity", "speaker"]
            .iter()
            .any(|key| arguments.contains_key(*key))
        {
            return "search cannot combine `calendar_version` or `calendar_changed_to` with `person`, `place`, `activity`, or `speaker`."
                .to_owned();
        }
        let non_calendar_category = arguments
            .get("category")
            .and_then(Value::as_str)
            .is_some_and(|word| word != "calendar");
        let non_calendar_kind = match arguments.get("kind") {
            Some(Value::String(word)) => word != "calendar",
            Some(Value::Array(items)) => items.iter().any(|item| item.as_str() != Some("calendar")),
            _ => false,
        };
        if non_calendar_category || non_calendar_kind {
            return "search `calendar_version` and `calendar_changed_to` only filter calendar hits; omit `kind` or pass `calendar`."
                .to_owned();
        }
    }
    if name == "list_activities" {
        if let Some(group_by) = arguments.get("group_by") {
            if arguments.contains_key("limit")
                || arguments.contains_key("cursor")
                || arguments.get("compact").and_then(Value::as_bool) == Some(true)
            {
                return "list_activities cannot combine `group_by` with `limit`, `cursor`, or `compact`."
                    .to_owned();
            }
            if let Some(items) = group_by.as_array() {
                let mut seen = BTreeSet::new();
                for item in items.iter().filter_map(Value::as_str) {
                    if !seen.insert(item) {
                        return "list_activities: `group_by` must not repeat a dimension."
                            .to_owned();
                    }
                }
            }
        }
        if arguments.contains_key("roles") {
            let groups_by_person = arguments
                .get("group_by")
                .and_then(Value::as_array)
                .is_some_and(|items| items.iter().any(|item| item.as_str() == Some("person")));
            if !arguments.contains_key("person")
                && !arguments.contains_key("entity")
                && !groups_by_person
            {
                return "list_activities needs `person`, `entity`, or `group_by` including `person` when using `roles`."
                    .to_owned();
            }
        }
    }
    if name == "get_transcript" {
        let has_range = ["day", "day_from", "day_to", "facet", "source"]
            .iter()
            .any(|key| arguments.contains_key(*key));
        let has_date = ["day", "day_from", "day_to"]
            .iter()
            .any(|key| arguments.contains_key(*key));
        if has_range
            && (arguments.contains_key("reference") || arguments.contains_key("references"))
        {
            return "get_transcript takes either `reference`/`references` or a date range (`day`, `day_from`, `day_to`), not both."
                .to_owned();
        }
        if !has_range && arguments.contains_key("reference") == arguments.contains_key("references")
        {
            return "get_transcript takes `reference`, `references`, or a date (`day`, `day_from`, or `day_to`)."
                .to_owned();
        }
        if has_range && !has_date {
            return "get_transcript needs `day`, `day_from`, or `day_to` when filtering by `facet` or `source`."
                .to_owned();
        }
        if arguments.contains_key("context_lines") && !arguments.contains_key("speaker") {
            return "get_transcript needs `speaker` when using `context_lines`.".to_owned();
        }
        if arguments.contains_key("references")
            && (arguments.contains_key("speaker") || arguments.contains_key("context_lines"))
        {
            return "get_transcript takes `speaker` with a single `reference` or a date range, not `references`."
                .to_owned();
        }
        let has_audio_options = [
            "audio_start_ms",
            "audio_duration_ms",
            "audio_track",
            "audio_encoding",
        ]
        .iter()
        .any(|key| arguments.contains_key(*key));
        let audio_requested = arguments.get("audio").and_then(Value::as_bool) == Some(true);
        if has_audio_options && !audio_requested {
            return "get_transcript needs `audio: true` when using `audio_start_ms`, `audio_duration_ms`, `audio_track`, or `audio_encoding`."
                .to_owned();
        }
        if audio_requested
            && (arguments.contains_key("references")
                || arguments.contains_key("cursor")
                || arguments.contains_key("offset_ms")
                || arguments.contains_key("display")
                || arguments.contains_key("speaker")
                || has_range)
        {
            return "get_transcript takes `audio` with a single segment `reference`, without `references`, `cursor`, `offset_ms`, `display`, `speaker`, or date-range arguments."
                .to_owned();
        }
    }
    for key in schema["required"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        if !arguments.contains_key(key) {
            return format!("{name} needs `{key}`.");
        }
    }
    for (key, value) in arguments {
        if is_earlier_name(name, key) {
            continue;
        }
        if let Some(problem) = explain_value(key, &properties[key], value) {
            return format!("{name}: {problem}");
        }
    }
    let day_bounded = ["day", "day_from", "day_to"]
        .iter()
        .any(|key| arguments.contains_key(*key));
    let query_empty = arguments
        .get("query")
        .and_then(Value::as_str)
        .is_none_or(|query| query.trim().is_empty());
    if name == "search"
        && query_empty
        && !day_bounded
        && ![
            "kind",
            "category",
            "person",
            "place",
            "activity",
            "speaker",
            "calendar_version",
            "calendar_changed_to",
        ]
        .iter()
        .any(|key| arguments.contains_key(*key))
    {
        return "search needs `query`, a day or date range, or a find filter such as `kind`."
            .to_owned();
    }
    let formats = arguments
        .keys()
        .filter_map(|key| format_rule(key).map(|rule| format!("`{key}` {rule}")))
        .collect::<Vec<_>>();
    if formats.is_empty() {
        format!("{name} could not use these arguments together.")
    } else {
        format!(
            "{name} could not use these arguments. Check that {}.",
            formats.join(", and ")
        )
    }
}

/// An argument name a tool took before its arguments were given one
/// vocabulary. It is still accepted, and no longer advertised.
fn is_earlier_name(tool: &str, key: &str) -> bool {
    tool == "list_activities" && matches!(key, "from" | "to")
}

/// The shape a formatted argument must take, for arguments whose format the
/// type, length and range checks cannot see.
fn format_rule(key: &str) -> Option<&'static str> {
    match key {
        "day" | "day_from" | "day_to" | "from" | "to" | "calendar_changed_to" => {
            Some("is YYYYMMDD or YYYY-MM-DD")
        }
        "week" => Some("is YYYYMMDD or YYYY-MM-DD"),
        "time_from" | "time_to" => Some("is HH:MM"),
        "operation_id" | "key" => Some("uses only letters, digits, '.', '_', ':' or '-'"),
        _ => None,
    }
}

fn explain_value(key: &str, property: &Value, value: &Value) -> Option<String> {
    match property["type"].as_str() {
        Some("string") => {
            let Some(text) = value.as_str() else {
                return Some(format!("`{key}` must be a string."));
            };
            if property["minLength"]
                .as_u64()
                .is_some_and(|minimum| minimum > 0)
                && text.is_empty()
            {
                return Some(format!("`{key}` must not be empty."));
            }
            if let Some(maximum) = property["maxLength"].as_u64()
                && text.len() as u64 > maximum
            {
                return Some(format!("`{key}` is too long: at most {maximum} bytes."));
            }
            if let Some(allowed) = property["enum"].as_array()
                && !allowed.contains(value)
            {
                let allowed = allowed.iter().filter_map(Value::as_str).collect::<Vec<_>>();
                return Some(format!("`{key}` must be one of: {}.", allowed.join(", ")));
            }
            None
        }
        Some("integer") => {
            let Some(number) = value.as_i64() else {
                return Some(format!("`{key}` must be a whole number."));
            };
            let minimum = property["minimum"].as_i64();
            let maximum = property["maximum"].as_i64();
            if minimum.is_some_and(|minimum| number < minimum)
                || maximum.is_some_and(|maximum| number > maximum)
            {
                return Some(match (minimum, maximum) {
                    (Some(minimum), Some(maximum)) => {
                        format!("`{key}` must be from {minimum} to {maximum}.")
                    }
                    (Some(minimum), None) => format!("`{key}` must be at least {minimum}."),
                    (None, _) => {
                        format!("`{key}` must be at most {}.", maximum.unwrap_or_default())
                    }
                });
            }
            None
        }
        Some("boolean") => {
            if !value.is_boolean() {
                return Some(format!("`{key}` must be true or false."));
            }
            None
        }
        Some("array") => {
            let Some(items) = value.as_array() else {
                return Some(format!("`{key}` must be a list."));
            };
            if property["minItems"]
                .as_u64()
                .is_some_and(|minimum| (items.len() as u64) < minimum)
            {
                return Some(format!("`{key}` must not be empty."));
            }
            if let Some(maximum) = property["maxItems"].as_u64()
                && items.len() as u64 > maximum
            {
                return Some(format!("`{key}` has too many items: at most {maximum}."));
            }
            let item_schema = &property["items"];
            if item_schema.is_object() {
                for item in items {
                    if let Some(problem) = explain_value(key, item_schema, item) {
                        return Some(problem);
                    }
                }
            }
            None
        }
        _ => {
            if let Some(choices) = property["anyOf"].as_array()
                && !choices
                    .iter()
                    .any(|choice| explain_value(key, choice, value).is_none())
            {
                return Some(format!("`{key}` is not valid."));
            }
            None
        }
    }
}

fn save_memory_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object", "additionalProperties": false,
        "required": ["content", "operation_id"],
        "properties": {
            "content": {"type": "string", "minLength": 1, "maxLength": 32768, "description": "exact UTF-8 content, limited to 32,768 decoded bytes"},
            "operation_id": {"type": "string", "minLength": 1, "maxLength": 128, "pattern": "^[A-Za-z0-9._:-]+$", "description": "an id you choose for this save, made of letters, digits, '.', '_', ':' or '-'; reuse it only to retry the same note. the id is unique across this agent's whole history, not only the current pairing."},
            "key": {"type": "string", "minLength": 1, "maxLength": 128, "pattern": "^[A-Za-z0-9._:-]+$", "description": "optional reusable key for a note you may update later, made of letters, digits, '.', '_', ':' or '-'. saving a newer note with the same key supersedes earlier versions in recall_memory; write the full current note rather than a delta."}
        }
    })
}

fn recall_memory_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object", "additionalProperties": false,
        "properties": {
            "query": {"type": "string", "maxLength": MAX_QUERY_BYTES},
            "key": {"type": "string", "minLength": 1, "maxLength": 128, "pattern": "^[A-Za-z0-9._:-]+$", "description": "optional key to narrow recall to notes saved with that key"},
            "include_superseded": {"type": "boolean", "default": false, "description": "when true, include earlier versions superseded by a newer note with the same key and include a superseded boolean on each note (true on earlier versions, false on active notes)"},
            "limit": {"type": "integer", "minimum": 1, "maximum": 20, "default": 5},
            "day": {"type": "string", "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION},
            "day_from": {"type": "string", "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION},
            "day_to": {"type": "string", "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION},
            "continuation": {"type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES}
        }
    })
}

pub(crate) fn category_token(category: &AdmittedCategory) -> &'static str {
    category.as_str()
}

/// The `facet` argument, enumerated for this connection. `None` means the
/// connection has no facet it may name, so the argument is not offered.
fn facet_property(context: &SchemaContext<'_>) -> Option<Value> {
    if context.facet_ids.is_empty() {
        return None;
    }
    Some(json!({ "type": "string", "enum": context.facet_ids }))
}

/// Add the `facet` argument when, and only when, this connection has a facet
/// it may name. ⛔ An empty `enum` is not valid JSON Schema and would advertise
/// an argument no value satisfies, so the property is omitted instead.
fn with_scoped_facet(mut schema: Value, context: &SchemaContext<'_>) -> Value {
    if let Some(property) = facet_property(context)
        && let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut)
    {
        properties.insert("facet".to_owned(), property);
    }
    schema
}

fn with_find_filters(mut schema: Value, context: &SchemaContext<'_>) -> Value {
    let kinds: Vec<_> = context
        .categories
        .iter()
        .filter(|category| category.kind_spec().option_of().is_none())
        .map(category_token)
        .collect();
    if !kinds.is_empty() {
        let kind = json!({"type": "string", "enum": kinds});
        schema["properties"]["kind"] = json!({
            "description": "one kind of material, or a list of kinds.",
            "anyOf": [kind, {"type": "array", "minItems": 1, "items": kind}],
        });
    }
    schema["properties"]["person"] = json!({"type": "string", "maxLength": 256, "description": "a person named on the activity."});
    schema["properties"]["place"] = json!({"type": "string", "maxLength": 256, "description": "a place named in the entry's location information. requires whole-journal access and the places permission."});
    schema["properties"]["activity"] = json!({"type": "string", "maxLength": 256, "description": "a type of activity such as writing. other selected kinds can still match."});
    with_scoped_facet(schema, context)
}

fn list_facets_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "limit": { "type": "integer", "minimum": 1, "maximum": 100 },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
        }
    })
}

const SEARCH_QUERY_DESCRIPTION: &str = "a few plain keywords such as names or topics; join alternate words with uppercase OR (for example term1 OR term2) to match any of them in one search. with plain keywords, when no entry matches every word, results match some of them and `relaxed` is true. leave it out to list what a day or range of days holds.";

fn search_input_schema(context: &SchemaContext<'_>) -> Value {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "query": { "type": "string", "maxLength": MAX_QUERY_BYTES, "description": SEARCH_QUERY_DESCRIPTION },
            "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 10 },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION },
            "day_from": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION },
            "day_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION },
            "speaker": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "filter spoken transcript lines by speaker before per-segment deduplication. requires transcripts permission: owner, a person's entity reference (also requires entities permission), or a display name or speaker label. cannot be combined with non-transcript kinds or person, place, activity, calendar_version or calendar_changed_to." },
            "calendar_version": { "type": "string", "enum": ["latest", "recorded"], "description": "filter calendar hits by version: latest (current event state on each day it happens) or recorded (calendar changes on the day recorded). omit to return both. requires calendar permission; cannot be combined with non-calendar kinds or person, place, activity or speaker." },
            "calendar_changed_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "inclusive upper bound on the recorded date of each surviving calendar hit's changed_at, as YYYYMMDD or YYYY-MM-DD. filters indexed calendar rows by their recorded changed_at date and does not replay later edits or removals. requires calendar permission; cannot be combined with non-calendar kinds or person, place, activity or speaker." },
            "dedup": { "type": "string", "enum": ["segment", "none", "day"], "default": "segment", "description": "how search groups multiple hits. segment (default) and none apply when a query ranks results: segment returns one hit per segment, and none returns every matching entry or line in a segment (documents still return one hit per document and places one per day). day returns the best-ranked hit this connection may read on each day (the newest when browsing without a query), so busy days don't crowd out days with a single mention; undated hits are never grouped together. summary counts follow the same grouping." },
            "summary": { "type": "boolean", "default": false, "description": "return total_matches, total_days, first_day, last_day, monthly counts (by_month) and counts by kind (by_kind, keyed by kind, kinds for multi-kind topics, conversation_state: \"unresolved\" for unresolved imported conversations, or kind_state: \"unknown\" for topics whose source kinds were not recorded or could not be verified) across up to 10,000 examined indexed rows in one call, honoring every filter and permission boundary, with count_is_lower_bound: true if capped or incomplete. cannot be combined with limit, cursor or compact." },
            "compact": { "type": "boolean", "default": false, "description": "return smaller result rows (title, date, reference, link, content_kind or content_kinds or conversation_state, and time, speaker or calendar metadata) without snippet, description, segments, activity_reference, derived, hidden, entity_matches or places lists. agent notes keep their source and origin. notes, photos, documents, transcripts, screenshots and screen text include assigned facet IDs when available to this connection. cannot be combined with summary." },
        }
    });
    let mut schema = with_find_filters(schema, context);
    if !context.categories.is_empty() {
        schema["properties"]["category"] = json!({
            "type": "string",
            "enum": context.categories.iter().map(category_token).collect::<Vec<_>>(),
            "description": "older name for a single kind. use category or kind.",
        });
    }
    schema
}

fn with_batch_references(schema: &mut Value) {
    schema["properties"]["references"] = json!({
        "type": "array",
        "minItems": 1,
        "maxItems": crate::tools::MAX_BATCH_REFERENCES,
        "items": schema["properties"]["reference"],
        "description": "read one page per reference in order. each item has its own result or error. follow page continuations in a single read.",
    });
}

fn entity_input_schema(_context: &SchemaContext<'_>) -> Value {
    let reference = json!({
        "type": "string",
        "minLength": 1,
        "maxLength": MAX_OPAQUE_REFERENCE_BYTES,
    });
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "reference": reference,
            "references": {
                "type": "array",
                "minItems": 1,
                "maxItems": crate::tools::MAX_BATCH_REFERENCES,
                "items": reference,
                "description": "read up to 12 entities in order, each with its own result or error.",
            },
            "day_to": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "inclusive upper date bound in the owner's time zone, as YYYYMMDD or YYYY-MM-DD (clamped to today). omits notes dated after day_to before ordering and pagination and keeps last_seen on or before day_to (omitting last_seen if nothing dated qualifies); undated notes and undated description fields are returned unchanged. works for both reference and references.",
            },
            "include_photo": {
                "type": "boolean",
                "default": true,
                "description": "include the profile pic image block when allowed and available (default true). pass false for text-only reads that keep photo.state and photo.resource_uri without image bytes. works for both reference and references.",
            },
            "all_facets": {
                "type": "boolean",
                "default": false,
                "description": "combine facet-owned descriptions and deduplicated notes across every allowed facet that holds this entity (default false, which reads only the referenced facet). adds facets and facet_descriptions, and checks other allowed facets for a profile pic if the referenced facet has none. never reads ungranted facets. works for both reference and references.",
            },
            "notes_order": {
                "type": "string",
                "enum": ["newest", "oldest"],
                "default": "newest",
                "description": "order for returned notes: newest (default; most recent dated notes first, undated notes last) or oldest. works for both reference and references.",
            },
            "cursor": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_OPAQUE_REFERENCE_BYTES,
                "description": "opaque cursor from next_cursor in a previous get_entity call to read the next page of up to 100 notes. pass with the same single reference, day_to, all_facets and notes_order (not with references).",
            },
        }
    })
}

fn fetch_input_schema(_context: &SchemaContext<'_>) -> Value {
    let mut schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "reference": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "size": {
                "type": "string",
                "enum": ["full", "thumb"],
                "default": "full",
                "description": "image size for imported photos and screenshots: full (default, up to 1024 px) or thumb (up to 320 px, for grids, contact sheets and batches)."
            },
        }
    });
    with_batch_references(&mut schema);
    schema
}

fn list_transcripts_input_schema(context: &SchemaContext<'_>) -> Value {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 10 },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION },
            "day_from": { "type": "string", "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION },
            "day_to": { "type": "string", "pattern": DAY_PATTERN, "description": DAY_DESCRIPTION },
            "time_from": { "type": "string", "description": "Start of a time range within day, as HH:MM." },
            "time_to": { "type": "string", "description": "End of a time range within day, as HH:MM." },
            "source": { "type": "string", "minLength": 1, "maxLength": 256, "description": "a source label, exactly as a segment, search result, other_sources or that day's body document gives it. matches every readable stream with that label. a body source needs day without facet or speaker." },
            "entry_kind": { "type": "string", "minLength": 1, "maxLength": 256, "description": "one kind of entry in a body source, such as resting heart rate, workout or sleep. the list shows windows with matching entries. the span returns only those entries." },
            "speaker": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "filter to spoken transcript segments with a matching line. requires transcripts permission: owner, a person's entity reference (also requires entities permission), or a display name or speaker label. cannot be combined with summary, body sources, entry_kind, kind, person, place or activity." },
            "group_by": { "type": "string", "enum": ["speaker"], "description": "count spoken lines for one day or a date range of up to 366 days. facet is optional. requires transcripts permission. owner_lines counts lines attributed to the owner. with entities permission, speakers lists up to 200 people this connection can identify, with their line counts. unattributed_lines counts lines the connection cannot attribute to the owner or an identified person. unreadable_segments counts transcript segments the journal could not read." },
            "summary": { "type": "boolean", "default": false, "description": "return counts by permitted kind and source (with body windows and Strava workouts both counted under body, calendar occurrences requiring whole-journal scope without a facet filter and counted in the month of their first matching day, and imported conversations whose spoken-or-written medium is unresolved requiring both messages and transcripts and reported separately with conversation_state: \"unresolved\" rather than under kind: \"transcripts\"), days with a match, monthly counts by kind, summed segment durations in seconds for transcripts and screen_text when positive, and word counts for transcripts, messages, notes, documents and unresolved conversations when positive, across the requested day or date range in one call, without paging individual segments. cannot be combined with limit, cursor, time_from, time_to, source, entry_kind, speaker, kind, person, place or activity." },
        }
    });
    #[cfg(feature = "social-memory-dev")]
    let filtered_categories: BTreeSet<AdmittedCategory> = context
        .categories
        .iter()
        .copied()
        .filter(|category| *category != AdmittedCategory::Shared)
        .collect();
    #[cfg(feature = "social-memory-dev")]
    let find_context = SchemaContext {
        categories: &filtered_categories,
        facet_ids: context.facet_ids,
        whole_journal: context.whole_journal,
    };
    #[cfg(not(feature = "social-memory-dev"))]
    let find_context = SchemaContext {
        categories: context.categories,
        facet_ids: context.facet_ids,
        whole_journal: context.whole_journal,
    };
    let mut schema = with_find_filters(schema, &find_context);
    let legacy_kind = json!({"type": "string", "minLength": 1, "maxLength": 256});
    let kind = &mut schema["properties"]["kind"];
    if let Some(choices) = kind["anyOf"].as_array_mut() {
        // The string form also accepts older callers' body entry names.
        choices[0] = legacy_kind;
    } else {
        *kind = legacy_kind;
    }
    kind["description"] = json!(
        "one kind of journal material, or a list of kinds. older calls can give a body entry type here with source and day. use entry_kind for that."
    );
    schema
}

fn list_entities_input_schema(context: &SchemaContext<'_>) -> Value {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "limit": { "type": "integer", "minimum": 1, "maximum": 100 },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "day_to": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "inclusive upper date bound in the owner's time zone, as YYYYMMDD or YYYY-MM-DD (clamped to today). keeps only facets with dated notes or last_seen on or before day_to (or readable activities on or before day_to when summaries permission is granted), excluding non-qualifying facets from facets, facet_references, has_photo and primary facet selection, and omitting entities with no qualifying facet.",
            },
            "include_summary": {
                "type": "boolean",
                "default": false,
                "description": "include compact summary fields on each row across allowed facets (or the requested facet): facet-owned description (up to 400 characters, with description_truncated when cut), deduplicated notes_count, last_seen, and, when summaries permission is granted, activity_days, activities, optional corresponded_days, corresponded_activities, in_photo_days and in_photo_activities, plus first_day and last_day. honors facet and day_to.",
            },
        }
    });
    with_scoped_facet(schema, context)
}

fn transcript_input_schema(context: &SchemaContext<'_>) -> Value {
    let mut schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "reference": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "scan spoken transcripts on a single day in chronological order, as YYYYMMDD or YYYY-MM-DD (requires transcripts permission; mutually exclusive with reference, references, day_from and day_to)." },
            "day_from": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "first day of an inclusive spoken-transcript scan, as YYYYMMDD or YYYY-MM-DD (requires transcripts permission; mutually exclusive with reference, references and day)." },
            "day_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "last day of an inclusive spoken-transcript scan, as YYYYMMDD or YYYY-MM-DD (days after today are omitted; requires transcripts permission; mutually exclusive with reference, references and day)." },
            "source": { "type": "string", "minLength": 1, "maxLength": 256, "description": "narrow a date-range spoken-transcript scan to streams with this source label." },
            "speaker": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "filter spoken transcript lines by speaker in date-range mode or on a single segment or day span. requires transcripts permission: owner, a person's entity reference (also requires entities permission), or a display name or speaker label." },
            "context_lines": { "type": "integer", "minimum": 0, "maximum": crate::tools::transcripts::MAX_CONTEXT_LINES, "default": 0, "description": "surrounding spoken lines to include before and after each matching line in the same segment, from 0 to 5 (default 0). requires speaker." },
            "offset_ms": { "type": "integer", "minimum": 0, "maximum": u32::MAX, "description": "milliseconds from the start of a single screen segment" },
            "display": { "type": "string", "minLength": 1, "maxLength": 255 },
            "audio": { "type": "boolean", "description": "request a bounded 16 kHz mono WAV clip from a single transcript segment. requires the include audio permission." },
            "audio_start_ms": { "type": "integer", "minimum": 0, "maximum": crate::tools::transcripts::MAX_AUDIO_START_MS, "default": 0, "description": "start offset in milliseconds within the segment's audio recording (default 0). requires audio: true." },
            "audio_duration_ms": { "type": "integer", "minimum": solstone_core_observe_audio::MIN_CLIP_DURATION_MS, "maximum": solstone_core_observe_audio::MAX_CLIP_DURATION_MS, "default": crate::tools::transcripts::DEFAULT_AUDIO_DURATION_MS, "description": "clip length in milliseconds, from 1000 to 60000 (default 30000). requires audio: true." },
            "audio_track": { "type": "string", "minLength": 1, "maxLength": 255, "description": "track name from audio.tracks when a segment has more than one audio recording. requires audio: true." },
            "audio_encoding": { "type": "string", "enum": ["content", "base64"], "default": "content", "description": "how to return the WAV bytes: content (default, as an MCP audio content block at content[audio.audio_content_index]) or base64 (inline in audio.data_base64 for pages or clients that cannot read MCP audio blocks). requires audio: true." },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
        }
    });
    with_batch_references(&mut schema);
    with_scoped_facet(schema, context)
}

fn week_input_schema(context: &SchemaContext<'_>) -> Value {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "include": {
                "type": "array",
                "maxItems": crate::tools::week::SUMMARY_KINDS.len(),
                "items": {"type": "string", "enum": crate::tools::week::SUMMARY_KINDS.iter().map(category_token).collect::<Vec<_>>()},
                "description": "kinds to summarize inside each day, for one week or across a date range. body gives daily movement totals (steps, distance_m, active_energy_kcal), nights with stages_seconds, and bounded daily readings (resting_heart_rate_bpm, hrv_sdnn_ms, heart_rate_bpm min/max/count), plus top-level body_totals with full-range and monthly totals and coverage counts on the first page of a date range. places lists daily visits, stays and runs plus the first-page places list (for each place: day counts, a combined count of visits and stays, and the sum of their known durations). photos lists up to 50 photos per day in chronological order with time when known, time_source when available, and description, plus a top-level chronological compact photos list (day, time when known, time_source, title, reference and link, with photos_total, photos_truncated if capped and photos_count_is_lower_bound if incomplete) across the full requested range on the first page. entities gives a count and up to 50 non-owner people per day, plus top-level people and co_occurrence summaries across the full range on the first page.",
            },
            "week": {
                "type": "string",
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "any day in a single week (sunday to saturday), as YYYYMMDD or YYYY-MM-DD. omit week, day_from and day_to to read the week containing today. mutually exclusive with day_from, day_to and cursor.",
            },
            "day_from": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "first day of an inclusive date range (up to 366 days, such as a month, a season or a year), as YYYYMMDD or YYYY-MM-DD. use with day_to to read one compact row per day instead of a single week. mutually exclusive with week.",
            },
            "day_to": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "last day of an inclusive date range (up to 366 days), as YYYYMMDD or YYYY-MM-DD. use with day_from to read one compact row per day instead of a single week. days after today are omitted. mutually exclusive with week.",
            },
            "cursor": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_OPAQUE_REFERENCE_BYTES,
                "description": "opaque cursor from next_cursor in a previous get_week date-range call. pass with the same day_from, day_to, include and compact.",
            },
            "compact": {
                "type": "boolean",
                "default": false,
                "description": "with a date range and include: [\"entities\"], return the people and their co_occurrence in one call. with day_from, day_to and include: [\"body\"] or include: [\"places\"], return a compact daily series without memories, quotes, states or experiences. for body, each row carries just day, link and the body held that day (leaving out days with nothing held), page 1 carries body_totals, and body_note says when body permission is missing. for places, page 1 carries places_precision and the owner's places list with per-day visits_by_day counts and durations, each day row carries just day, link, places and areas without coordinates (leaving out days with no visible places or areas), and places_note says when places permission is missing. compact pages are bounded by page size rather than the 100-day cap, so up to 366 days can return in one call when the series fits; pass next_cursor as cursor to continue if a dense range still paginates.",
            }
        }
    });
    #[cfg(feature = "social-memory-dev")]
    let schema = {
        let mut schema = schema;
        let owner_week = context.whole_journal
            && context.categories.contains(&AdmittedCategory::Transcripts)
            && context.categories.contains(&AdmittedCategory::Facets);
        if !owner_week
            && context.categories.contains(&AdmittedCategory::Shared)
            && let Some(props) = schema.get_mut("properties").and_then(Value::as_object_mut)
        {
            props.remove("include");
            props.remove("cursor");
        }
        schema
    };
    let _ = context;
    schema
}

fn list_activities_input_schema(context: &SchemaContext<'_>) -> Value {
    let role_enum: Vec<&str> = crate::tools::activities::ActivityRole::ALL
        .iter()
        .map(|role| role.as_str())
        .collect();
    let group_by_enum: Vec<&str> = crate::tools::activities::GroupByDimension::ALL
        .iter()
        .map(|dim| dim.as_str())
        .collect();
    let activity_word = json!({
        "type": "string",
        "minLength": 1,
        "maxLength": crate::tools::activities::MAX_ACTIVITY_TYPE_BYTES,
    });
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "a single day, YYYYMMDD or YYYY-MM-DD. mutually exclusive with day_from and day_to. without any of them, today." },
            "day_from": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "first day of a range of individual activities, YYYYMMDD or YYYY-MM-DD (inclusive). for one summary row per day across a month, season or year, use get_week with day_from and day_to when available." },
            "day_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "last day of a range of individual activities, YYYYMMDD or YYYY-MM-DD (inclusive)." },
            "entity": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "filter by display name, entity reference or slug@facet. a bare slug is read as text. pass facet to narrow the activities searched. a name alone on an activity can match more than one entity." },
            "person": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "filter by a person's display name or entity reference on activity participation. combine with roles to narrow how they took part." },
            "roles": {
                "type": "array",
                "minItems": 1,
                "maxItems": role_enum.len(),
                "items": { "type": "string", "enum": role_enum },
                "description": "participation roles to match with person or entity, or to count when group_by includes person. attendee and heard both count as spoken or attended presence; in_photo matches real photos separately from on_screen."
            },
            "activity": {
                "description": "filter by one activity type (matching the output kind field, such as reading, meeting or writing) or a list of activity types.",
                "anyOf": [
                    activity_word,
                    {
                        "type": "array",
                        "minItems": 1,
                        "maxItems": crate::tools::activities::MAX_ACTIVITY_FILTER_ITEMS,
                        "items": activity_word,
                    }
                ]
            },
            "group_by": {
                "type": "array",
                "minItems": 1,
                "maxItems": group_by_enum.len(),
                "items": { "type": "string", "enum": group_by_enum },
                "description": "group matching activities in the journal and return up to 500 groups with count (all activities), start_time_count (a known local start, including zero-duration moments), timed_count (positive duration), duration_sec, days (distinct activity days), first_day and last_day (YYYYMMDD) per group, top-level groups_count giving the number of groups returned (and truncated true with groups_total if more), and total across all matching activities, in one call. cannot be combined with fields, limit, cursor or compact. hour groups by local start hour (0 to 23) in the owner's time zone, or null when no start time is present. grouping by person without roles counts attendee and heard. when grouping by person, link opens a matching activity on last_day when available."
            },
            "fields": { "type": "array", "minItems": 1, "maxItems": crate::tools::activities::ACTIVITY_FIELDS.len(), "uniqueItems": true, "items": {"type": "string", "enum": crate::tools::activities::ACTIVITY_FIELDS}, "description": "choose the columns to return for each activity across a date range. topics and description come from the activity. entities lists names when entities permission is allowed. local_start gives the local clock time as HH:MM:SS when known. place_words gives the words for an activity's place when available to this connection. projected pages hold up to 192 KiB of activity rows. repeat the same query with next_cursor as cursor to continue. use without group_by or compact." },
            "compact": { "type": "boolean", "default": false, "description": "return smaller activity rows (title, facet, day, start, duration, kind, source, reference, link, also_in and sources_unreadable), omitting people, entities, place, scheduled and beside fields. cannot be combined with group_by." },
            "limit": { "type": "integer", "minimum": 1, "maximum": crate::tools::activities::PROJECTED_LIMIT, "description": "maximum activities per page. with fields, the default and maximum are 1000. otherwise the default is 10 and the maximum is 100. cannot be combined with group_by." },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "opaque cursor from a previous list_activities call. cannot be combined with group_by." },
        }
    });
    with_scoped_facet(schema, context)
}

fn get_activity_sources_input_schema(_context: &SchemaContext<'_>) -> Value {
    let mut schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "reference": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "An activity's reference, from list_activities or get_week." },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "Opaque cursor from a previous get_activity_sources call." },
        }
    });
    with_batch_references(&mut schema);
    schema
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::permissions::{ConnectionReadSnapshot, PermissionStore, ReadPermission, ReadScope};
    use crate::tools::MAX_FACET_BYTES;
    use solstone_core_indexer_query::ConnectionScope;
    use std::collections::BTreeSet;
    use std::fs;

    const FACET_A: &str = "123e4567-e89b-42d3-a456-426614174000";
    const FACET_B: &str = "123e4567-e89b-42d3-a456-426614174001";

    fn journal_with_two_facets() -> tempfile::TempDir {
        let journal = tempfile::Builder::new()
            .prefix("solstone-mcp-registry-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        for (name, id, title) in [("alpha", FACET_A, "Alpha"), ("beta", FACET_B, "Beta")] {
            let directory = journal.path().join("facets").join(name);
            fs::create_dir_all(&directory).unwrap();
            fs::write(
                directory.join("facet.json"),
                json!({"id": id, "title": title, "description": format!("{title} details")})
                    .to_string(),
            )
            .unwrap();
        }
        journal
    }

    fn context<'a>(
        categories: &'a BTreeSet<AdmittedCategory>,
        facet_ids: &'a [String],
    ) -> SchemaContext<'a> {
        SchemaContext {
            categories,
            facet_ids,
            whole_journal: true,
        }
    }

    fn all_categories() -> BTreeSet<AdmittedCategory> {
        [
            AdmittedCategory::Transcripts,
            AdmittedCategory::Entities,
            AdmittedCategory::Facets,
            AdmittedCategory::ScreenText,
        ]
        .into_iter()
        .collect()
    }

    #[test]
    fn empty_snapshot_advertises_memory_pair_and_facet_listing() {
        let journal = journal_with_two_facets();
        let snapshot = ConnectionReadSnapshot {
            categories: BTreeSet::new(),
            scope: ConnectionScope::WholeJournal,
            generation: 1,
            places_precision: None,
        };

        let tools = advertised_tools_list(journal.path(), &PermissionDecision::Snapshot(snapshot));
        let expected_len = if cfg!(feature = "tiles-dev") { 7 } else { 3 };
        assert_eq!(tools["tools"].as_array().unwrap().len(), expected_len);
        assert_eq!(tools["tools"][0]["name"], "save_memory");
        assert_eq!(tools["tools"][1]["name"], "recall_memory");
        assert_eq!(tools["tools"][2]["name"], "list_facets");
    }

    #[test]
    fn a_chosen_facet_schema_enumerates_that_facet_and_no_other() {
        let journal = journal_with_two_facets();
        let snapshot = ConnectionReadSnapshot {
            categories: [AdmittedCategory::Transcripts].into_iter().collect(),
            scope: ConnectionScope::ChosenFacets {
                ids: [FACET_A.to_owned()].into_iter().collect(),
            },
            generation: 1,
            places_precision: None,
        };

        let tools = advertised_tools_list(journal.path(), &PermissionDecision::Snapshot(snapshot));
        let search = tools["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "search")
            .unwrap();
        assert_eq!(
            search["inputSchema"]["properties"]["facet"]["enum"],
            json!([FACET_A])
        );
        // The one category this connection has, and not the two it does not.
        assert_eq!(
            search["inputSchema"]["properties"]["kind"]["anyOf"][0]["enum"],
            json!(["transcripts"])
        );
        let serialized = tools.to_string();
        assert!(!serialized.contains(FACET_B), "advertised a foreign facet");
        // ⛔ Discovery still carries no journal content: ids, never titles.
        assert!(!serialized.contains("Alpha"));
        assert!(!serialized.contains("Beta details"));
    }

    #[test]
    fn the_advertised_facet_enum_never_exceeds_what_list_facets_already_returns() {
        let journal = journal_with_two_facets();
        for scope in [
            ConnectionScope::WholeJournal,
            ConnectionScope::ChosenFacets {
                ids: [FACET_B.to_owned()].into_iter().collect(),
            },
        ] {
            let snapshot = ConnectionReadSnapshot {
                categories: all_categories(),
                scope,
                generation: 1,
                places_precision: None,
            };
            PermissionStore::open(journal.path())
                .set_permission(
                    "bearer:registry",
                    ReadPermission {
                        categories: vec![
                            "transcripts".to_owned(),
                            "entities".to_owned(),
                            "facets".to_owned(),
                        ],
                        scope: match &snapshot.scope {
                            ConnectionScope::WholeJournal => ReadScope::WholeJournal,
                            ConnectionScope::ChosenFacets { ids } => ReadScope::Facets {
                                ids: ids.iter().cloned().collect(),
                            },
                        },
                    },
                )
                .unwrap();
            let listed = crate::dispatch::run_mcp_probe(
                journal.path(),
                "bearer:registry",
                "list_facets",
                &json!({}),
            )
            .unwrap();
            let reachable = listed["facets"]
                .as_array()
                .unwrap()
                .iter()
                .map(|facet| facet["id"].as_str().unwrap().to_owned())
                .collect::<BTreeSet<_>>();

            let tools = advertised_tools_list(
                journal.path(),
                &PermissionDecision::Snapshot(snapshot.clone()),
            );
            let advertised = tools["tools"]
                .as_array()
                .unwrap()
                .iter()
                .find(|tool| tool["name"] == "search")
                .unwrap()["inputSchema"]["properties"]["facet"]["enum"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| id.as_str().unwrap().to_owned())
                .collect::<BTreeSet<_>>();
            assert_eq!(
                advertised, reachable,
                "the schema names exactly what list_facets already hands over"
            );
        }
    }

    #[test]
    fn a_journal_with_no_facets_offers_no_facet_argument_at_all() {
        let journal = tempfile::Builder::new()
            .prefix("solstone-mcp-registry-bare-")
            .tempdir_in(crate::test_scratch())
            .unwrap();
        let snapshot = ConnectionReadSnapshot {
            categories: all_categories(),
            scope: ConnectionScope::WholeJournal,
            generation: 1,
            places_precision: None,
        };
        let tools = advertised_tools_list(journal.path(), &PermissionDecision::Snapshot(snapshot));
        for tool in tools["tools"].as_array().unwrap() {
            assert!(
                tool["inputSchema"]["properties"].get("facet").is_none(),
                "{} offered an unusable facet argument",
                tool["name"]
            );
        }
    }

    #[test]
    fn advertised_effects_distinguish_append_from_reads() {
        // Dropped once in a rewrite without anyone noticing; clients use the
        // hint to run a tool without asking the owner each time.
        crate::suggestions::set_test_suggestions_ready(true);
        let journal = journal_with_two_facets();
        let snapshot = ConnectionReadSnapshot {
            categories: all_categories(),
            scope: ConnectionScope::WholeJournal,
            generation: 1,
            places_precision: None,
        };
        let tools = advertised_tools_list(journal.path(), &PermissionDecision::Snapshot(snapshot));
        let tools = tools["tools"].as_array().unwrap();
        assert_eq!(tools.len(), TOOLS.len());
        for tool in tools {
            assert_eq!(
                tool["annotations"]["readOnlyHint"],
                !matches!(
                    tool["name"].as_str(),
                    Some(
                        "save_memory"
                            | "suggest_correction"
                            | "save_tile"
                            | "stage_tile_resource"
                            | "submit_tile_version"
                    )
                ),
                "{} is not marked read-only",
                tool["name"]
            );
            // Connector directories require a title and an effect hint on
            // every tool.
            assert!(
                tool["title"]
                    .as_str()
                    .is_some_and(|title| !title.is_empty()),
                "{} has no title",
                tool["name"]
            );
            assert_eq!(tool["annotations"]["title"], tool["title"]);
        }
        let save = tools
            .iter()
            .find(|tool| tool["name"] == "save_memory")
            .unwrap();
        assert_eq!(save["annotations"]["destructiveHint"], false);
    }

    #[test]
    fn a_refused_call_names_the_argument_to_correct() {
        let journal = journal_with_two_facets();
        let snapshot = ConnectionReadSnapshot {
            categories: all_categories(),
            scope: ConnectionScope::ChosenFacets {
                ids: [FACET_A.to_owned()].into_iter().collect(),
            },
            generation: 1,
            places_precision: None,
        };
        let permission = PermissionDecision::Snapshot(snapshot);
        let explain = |tool, arguments: Value| {
            invalid_arguments_message(journal.path(), &permission, tool, Some(&arguments))
        };
        use crate::jsonrpc::ToolName;
        for (tool, arguments, named) in [
            (
                ToolName::Search,
                json!({"query": "x", "limit": 0}),
                "`limit`",
            ),
            (
                ToolName::Search,
                json!({"query": "x", "colour": "red"}),
                "`colour`",
            ),
            (
                ToolName::Search,
                json!({"query": "x", "category": "audio"}),
                "`category`",
            ),
            (ToolName::Search, json!({}), "`query`"),
            (ToolName::Fetch, json!({}), "`reference`"),
            (
                ToolName::Fetch,
                json!({"reference": "ref-1", "size": "huge"}),
                "`size`",
            ),
            (
                ToolName::Fetch,
                json!({"references": ["ref-1"], "size": "huge"}),
                "`size`",
            ),
            (
                ToolName::ListTranscripts,
                json!({"day": "tuesday"}),
                "`day`",
            ),
            (
                ToolName::ListActivities,
                json!({"from": "tuesday"}),
                "`from`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "kind": "reading"}),
                "`activity`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "place": "London"}),
                "`place`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "roles": ["attendee"]}),
                "`person`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "person": "Ada", "roles": ["guest"]}),
                "`roles`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "group_by": ["year"]}),
                "`group_by`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "group_by": ["month", "month"]}),
                "`group_by`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "group_by": ["month"], "limit": 10}),
                "`group_by`",
            ),
            (
                ToolName::ListActivities,
                json!({"day": "20260308", "group_by": ["month"], "compact": true}),
                "`group_by`",
            ),
            (ToolName::GetWeek, json!({"week": "tuesday"}), "`week`"),
            (
                ToolName::GetWeek,
                json!({"day_from": "tuesday", "day_to": "2025-01-02"}),
                "`day_from`",
            ),
            (
                ToolName::GetWeek,
                json!({"day_from": "2025-01-01", "day_to": "tuesday"}),
                "`day_to`",
            ),
            (
                ToolName::GetTranscript,
                json!({"reference": "ref-1", "audio": "yes"}),
                "`audio`",
            ),
            (
                ToolName::GetTranscript,
                json!({"reference": "ref-1", "audio": true, "audio_duration_ms": 90_000}),
                "`audio_duration_ms`",
            ),
            (
                ToolName::GetTranscript,
                json!({"reference": "ref-1", "audio_start_ms": 5_000}),
                "`audio: true`",
            ),
            (
                ToolName::GetTranscript,
                json!({"reference": "ref-1", "audio": true, "cursor": "cur-1"}),
                "`audio`",
            ),
            (
                ToolName::GetTranscript,
                json!({"reference": "ref-1", "audio": true, "audio_encoding": "mp3"}),
                "`audio_encoding`",
            ),
            (
                ToolName::GetTranscript,
                json!({"reference": "ref-1", "audio_encoding": "base64"}),
                "`audio: true`",
            ),
            (
                ToolName::Search,
                json!({"calendar_version": "all"}),
                "`calendar_version`",
            ),
            (
                ToolName::Search,
                json!({"calendar_changed_to": "tuesday"}),
                "`calendar_changed_to`",
            ),
            (
                ToolName::Search,
                json!({"calendar_version": "latest", "kind": ["calendar", "notes"]}),
                "`calendar`",
            ),
            (
                ToolName::Search,
                json!({"calendar_version": "latest", "person": "Ada"}),
                "`calendar_version`",
            ),
            (
                ToolName::Search,
                json!({"calendar_changed_to": "2026-10-19", "speaker": "owner"}),
                "`calendar_changed_to`",
            ),
        ] {
            let message = explain(tool, arguments);
            assert!(message.contains(named), "{message} does not name {named}");
        }
        // ⛔ A refusal discloses no facet beyond what tools/list already showed.
        let message = explain(ToolName::Search, json!({"query": "x", "facet": "other"}));
        assert!(
            message.contains(FACET_A) && !message.contains(FACET_B),
            "{message}"
        );
        let message =
            invalid_memory_arguments_message(ToolName::SaveMemory, Some(&json!({"content": "x"})));
        assert!(message.contains("`operation_id`"), "{message}");
    }

    #[test]
    fn list_schemas_only_advertise_the_arguments_their_validators_accept() {
        let mut categories = all_categories();
        categories.insert(AdmittedCategory::ProfilePics);
        let facet_ids = vec![FACET_A.to_owned()];
        let context = context(&categories, &facet_ids);
        for schema in [
            list_facets_input_schema(&context),
            list_entities_input_schema(&context),
        ] {
            assert_eq!(schema["additionalProperties"], false);
            assert!(schema["properties"].get("cursor").is_some());
        }
        let transcript_schema = list_transcripts_input_schema(&context);
        assert_eq!(transcript_schema["additionalProperties"], false);
        assert!(transcript_schema["properties"].get("cursor").is_some());
        assert!(transcript_schema["properties"].get("day").is_some());
        assert!(transcript_schema["properties"].get("time_from").is_some());
        assert!(transcript_schema["properties"].get("time_to").is_some());
        assert!(transcript_schema["properties"].get("facet").is_some());
        assert_eq!(
            transcript_schema["properties"]["kind"]["anyOf"][0]["type"],
            "string"
        );
        assert!(
            transcript_schema["properties"]["kind"]["anyOf"][0]
                .get("enum")
                .is_none()
        );
        assert_eq!(
            search_input_schema(&context)["properties"]["category"]["enum"],
            json!(categories.iter().map(category_token).collect::<Vec<_>>())
        );
        assert!(
            list_entities_input_schema(&context)["properties"]
                .get("facet")
                .is_some()
        );
        assert_eq!(
            list_entities_input_schema(&context)["properties"]["day_to"]["pattern"],
            DAY_PATTERN
        );
        let activities_schema = list_activities_input_schema(&context);
        assert_eq!(activities_schema["additionalProperties"], false);
        for key in [
            "day", "day_from", "day_to", "facet", "entity", "person", "roles", "activity",
            "group_by", "compact", "limit", "cursor",
        ] {
            assert!(
                activities_schema["properties"].get(key).is_some(),
                "list_activities missing {key}"
            );
        }
        assert!(activities_schema["properties"].get("kind").is_none());
        assert!(activities_schema["properties"].get("place").is_none());
        assert_eq!(
            search_input_schema(&context)["properties"]["query"]["maxLength"],
            MAX_QUERY_BYTES
        );
        assert!(
            search_input_schema(&context)["properties"]["query"]["description"]
                .as_str()
                .unwrap()
                .contains("uppercase OR")
        );
        assert_eq!(
            search_input_schema(&context)["properties"]["calendar_version"]["enum"],
            json!(["latest", "recorded"])
        );
        assert_eq!(
            search_input_schema(&context)["properties"]["calendar_changed_to"]["pattern"],
            DAY_PATTERN
        );
        assert!(crate::tools::facets::validate(Some(&json!({"cursor": "nope"}))).is_ok());
        assert!(crate::tools::facets::validate(Some(&json!({"cursor": ""}))).is_err());
        assert!(crate::tools::transcripts::validate_list(Some(&json!({"cursor": "nope"}))).is_ok());
        assert!(crate::tools::transcripts::validate_list(Some(&json!({"cursor": ""}))).is_err());
        assert!(crate::tools::entities::validate_list(Some(&json!({"cursor": "nope"}))).is_ok());
        assert!(crate::tools::entities::validate_list(Some(&json!({"cursor": ""}))).is_err());
    }

    #[test]
    fn tool_input_schemas_are_plain_objects_at_the_root() {
        let categories = all_categories();
        let facets = vec![FACET_A.to_owned()];
        let context = context(&categories, &facets);
        for entry in TOOLS {
            let schema = (entry.input_schema)(&context);
            assert_eq!(schema["type"], "object", "{}", entry.wire_name);
            for keyword in ["oneOf", "anyOf", "allOf"] {
                assert!(
                    schema.get(keyword).is_none(),
                    "{} has a top-level {keyword}",
                    entry.wire_name
                );
            }
        }
    }

    #[test]
    fn opaque_schema_bounds_match_the_validators() {
        let categories = all_categories();
        let facet_ids = vec![FACET_A.to_owned()];
        let context = context(&categories, &facet_ids);
        let opaque = "x".repeat(MAX_OPAQUE_REFERENCE_BYTES);
        let too_long = "x".repeat(MAX_OPAQUE_REFERENCE_BYTES + 1);
        assert_eq!(
            search_input_schema(&context)["properties"]["cursor"]["maxLength"],
            MAX_OPAQUE_REFERENCE_BYTES
        );
        assert_eq!(
            list_transcripts_input_schema(&context)["properties"]["cursor"]["maxLength"],
            MAX_OPAQUE_REFERENCE_BYTES
        );
        assert_eq!(
            list_facets_input_schema(&context)["properties"]["cursor"]["maxLength"],
            MAX_OPAQUE_REFERENCE_BYTES
        );
        assert_eq!(
            list_entities_input_schema(&context)["properties"]["cursor"]["maxLength"],
            MAX_OPAQUE_REFERENCE_BYTES
        );
        assert_eq!(
            week_input_schema(&context)["properties"]["cursor"]["maxLength"],
            MAX_OPAQUE_REFERENCE_BYTES
        );
        assert_eq!(
            fetch_input_schema(&context)["properties"]["reference"]["maxLength"],
            MAX_OPAQUE_REFERENCE_BYTES
        );
        assert!(
            crate::tools::search::validate(Some(&json!({
                "query": "query",
                "cursor": opaque,
                "day": "20260914",
                "facet": "facet-id"
            })))
            .is_ok()
        );
        assert!(
            crate::tools::search::validate(Some(&json!({
                "query": "query",
                "day": "x".repeat(MAX_DAY_BYTES + 1)
            })))
            .is_err()
        );
        assert!(
            crate::tools::facets::validate(Some(&json!({
                "cursor": opaque,
            })))
            .is_ok()
        );
        assert!(
            crate::tools::facets::validate(Some(&json!({
                "cursor": too_long,
            })))
            .is_err()
        );
        assert!(
            crate::tools::entities::validate_list(Some(&json!({
                "cursor": opaque,
            })))
            .is_ok()
        );
        assert!(
            crate::tools::entities::validate_list(Some(&json!({
                "cursor": too_long,
            })))
            .is_err()
        );
        assert!(
            crate::tools::entities::validate_list(Some(&json!({
                "facet": "x".repeat(MAX_FACET_BYTES + 1)
            })))
            .is_err()
        );
        let entity_schema = entity_input_schema(&context);
        assert_eq!(entity_schema["additionalProperties"], false);
        assert!(entity_schema.get("required").is_none());
        assert_eq!(
            entity_schema["properties"]["reference"]["maxLength"],
            MAX_OPAQUE_REFERENCE_BYTES
        );
        assert_eq!(
            entity_schema["properties"]["references"]["maxItems"],
            crate::tools::MAX_BATCH_REFERENCES
        );
        assert_eq!(
            entity_schema["properties"]["day_to"]["pattern"],
            DAY_PATTERN
        );
        assert_eq!(
            explain_arguments(
                "get_entity",
                &entity_schema,
                Some(&json!({"reference": "a", "day_to": "tuesday"}))
            ),
            "get_entity could not use these arguments. Check that `day_to` is YYYYMMDD or YYYY-MM-DD."
        );
        assert_eq!(
            explain_arguments(
                "get_entity",
                &entity_schema,
                Some(&json!({"references": ["a"], "day_to": "tuesday"}))
            ),
            "get_entity could not use these arguments. Check that `day_to` is YYYYMMDD or YYYY-MM-DD."
        );
        assert_eq!(
            explain_arguments(
                "list_entities",
                &list_entities_input_schema(&context),
                Some(&json!({"day_to": "tuesday"}))
            ),
            "list_entities could not use these arguments. Check that `day_to` is YYYYMMDD or YYYY-MM-DD."
        );
        let search_schema = search_input_schema(&context);
        assert_eq!(search_schema["properties"]["summary"]["type"], "boolean");
        assert_eq!(search_schema["properties"]["compact"]["type"], "boolean");
        for bad_search in [
            json!({"query": "coffee", "summary": true, "limit": 10}),
            json!({"query": "coffee", "summary": true, "cursor": "tok"}),
            json!({"query": "coffee", "summary": true, "compact": true}),
        ] {
            assert_eq!(
                explain_arguments("search", &search_schema, Some(&bad_search)),
                "search cannot combine `summary` with `limit`, `cursor`, or `compact`."
            );
        }
        let act_schema = list_activities_input_schema(&context);
        let group_enum = act_schema["properties"]["group_by"]["items"]["enum"]
            .as_array()
            .unwrap();
        assert!(group_enum.contains(&json!("hour")));
        assert_eq!(
            act_schema["properties"]["group_by"]["maxItems"],
            crate::tools::activities::GroupByDimension::ALL.len()
        );
        assert_eq!(
            explain_arguments(
                "get_entity",
                &entity_schema,
                Some(&json!({"reference": "a", "references": ["b"]}))
            ),
            "get_entity takes either `reference` or `references`."
        );
        assert_eq!(
            explain_arguments("get_entity", &entity_schema, Some(&json!({}))),
            "get_entity takes either `reference` or `references`."
        );
    }
}
