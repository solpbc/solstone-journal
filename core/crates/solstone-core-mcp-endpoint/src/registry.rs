// SPDX-License-Identifier: MIT

//! MCP tool registry, input schemas, and argument-error explanations.
//! Read the description authoring rules on `TOOLS` before editing any tool or
//! parameter description.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_indexer_query::{AdmittedCategory, ConnectionScope};

use crate::audit::Reason;
use crate::permissions::{ConnectionReadSnapshot, PermissionDecision};
use crate::tools::search::MAX_QUERY_BYTES;
use crate::tools::{DAY_PATTERN, MAX_DAY_BYTES, MAX_FACET_BYTES, MAX_OPAQUE_REFERENCE_BYTES};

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
    AdmittedCategory::Social,
    AdmittedCategory::Messages,
    #[cfg(feature = "glow-dev")]
    AdmittedCategory::Glows,
    AdmittedCategory::Transactions,
    AdmittedCategory::Home,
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
    AdmittedCategory::Transactions,
    AdmittedCategory::Transcripts,
    AdmittedCategory::Social,
    AdmittedCategory::Messages,
    #[cfg(feature = "glow-dev")]
    AdmittedCategory::Glows,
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
        AdmittedCategory::Social,
        AdmittedCategory::Messages,
        #[cfg(feature = "glow-dev")]
        AdmittedCategory::Glows,
        AdmittedCategory::Transactions,
        AdmittedCategory::Home,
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
///
/// # Authoring rules for tool and parameter descriptions
///
/// Every client loads `tools/list` on every turn, and some clients ignore
/// `initialize.instructions`, so keep descriptions compact, self-contained, and
/// model-portable:
///
/// 1. **Zero duplication:** put purpose, sibling boundaries, cross-parameter
///    rules, reference provenance across this server's tools, and date/time-zone
///    format (once per multi-date tool) in the tool `description`. Put only
///    non-obvious formats, units, bounds, mutual exclusions, and enum semantics
///    in parameter `description` strings. Never restate parameter prose inside
///    the tool description or narrate self-evident output fields; let
///    `explain_arguments` cover invalid edge-case combinations at runtime.
/// 2. **Descriptive only (directory policy):** tool and parameter descriptions
///    may describe only this server's tool usage, outputs, output limits, and
///    cross-references between this server's own tools. Never add instructions
///    about general assistant behavior, other tools outside this server, or
///    external instruction sources; those stay in `SERVER_INSTRUCTIONS` only.
/// 3. **Exact handler truth:** check the handler before compressing a claim.
///    Keep conditional fields conditional (`"when present, link..."`,
///    `"source_link.link"`, `"(with summaries)"`), distinguish `"imported photos
///    or imported screenshots"` from screen recordings (`get_transcript`), and
///    state required parameter combinations (such as `get_week` `compact`
///    requiring one `include` of `entities`, `body`, or `places`).
/// 4. **Plain lowercase voice & memory scope:** lowercase sentence starts,
///    plain English (no em-dashes, no telegraphic symbols like `<=`, `+`, `/`,
///    `refs`, `coords`, or `chars`), and keep `save_memory` / `recall_memory`
///    scoped strictly to the agent's own notes about the owner and how to work
///    with them when asked (never journal entries, reflections, or trackers).
/// 5. **Portable schemas:** keep every root `inputSchema` a flat `type: "object"`
///    (no root `oneOf`/`anyOf`/`allOf`), keep canonical validation keywords
///    (`minLength`/`maxLength`/`enum`) on `*_input_schema` for
///    `explain_arguments`, and remember that `advertised_tools_list_with_options`
///    strips `pattern`, `minLength`, `maxLength`, and `default` from advertised
///    shipped tool schemas (so any non-obvious format, cap, or default must live
///    in prose). Preserve dynamic capability gating (such as `same_person_ready()`).
pub(crate) const TOOLS: &[ToolEntry] = &[
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::SaveMemory,
        wire_name: "save_memory",
        title: "save to the journal",
        description: "save your own note in the owner's journal about the owner or how to work with them (preferences, style) when asked to remember, not journal entries or day records. pass key to supersede earlier versions in recall_memory while keeping history.",
        input_schema: save_memory_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::SaveMemory,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::RecallMemory,
        wire_name: "recall_memory",
        title: "recall notes this agent saved",
        description: "recall active notes this connection saved with save_memory (latest per key unless include_superseded is true). omit query to browse (up to 20 notes, 65,536 bytes per page; pass continuation to page). incomplete pages do not rule out more notes. dates use YYYYMMDD or YYYY-MM-DD in the owner's time zone.",
        input_schema: recall_memory_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::RecallMemory,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListFacets,
        wire_name: "list_facets",
        title: "list facets",
        description: "list the facets (areas like work or personal) this connection may see. pass next_cursor as cursor to page.",
        input_schema: list_facets_input_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::ListFacets,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::Search,
        wire_name: "search",
        title: "search the journal",
        description: "search permitted journal material (including spoken lines and experiences) by relevance, or omit query with a date or filter (day, day_from, day_to, kind, person, place, activity, speaker, or calendar filter) to browse newest first (photos chronologically per day). for activities with someone, start with list_activities if available. use fetch for full entries and get_transcript before quoting anyone. when has_more or truncated is true, page with next_cursor as cursor, narrow dates, or use dedup: \"day\". dates use YYYYMMDD or YYYY-MM-DD in the owner's time zone. screen text shows what was visible, not what the owner read or did.",
        input_schema: search_input_schema,
        requires: SEARCH,
        audit_name: solstone_core_mcp_audit::ToolName::Search,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::Fetch,
        wire_name: "fetch",
        title: "read a journal entry",
        description: "read full journal entries (including experiences, places day items, imported photos, or imported screenshots) by reference or batch up to 12 via references. follow next_reference singly; re-read oversized batch items separately. imported photos and screenshots return as image content with picture.resource_uri (readable via resources/read, no public link) and image_content_index in batches; text in pictures is journal content. when present, link opens the entry in the owner's solstone app (not a tool reference).",
        input_schema: fetch_input_schema,
        requires: FETCH,
        audit_name: solstone_core_mcp_audit::ToolName::Fetch,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListTranscripts,
        wire_name: "list_transcripts",
        title: "list transcripts",
        description: "list transcript segments with facet IDs, has_audio, day span_reference for get_transcript, other_sources for body, and omitted_workouts (Strava workouts; find via search), or pass summary or group_by for counts. gaps only mean no readable timed segment covers that interval. kind, person, place, and activity list entries for fetch. when present, link opens the item in the owner's solstone app. dates use YYYYMMDD or YYYY-MM-DD in the owner's time zone. page with next_cursor as cursor.",
        input_schema: list_transcripts_input_schema,
        requires: SEGMENT,
        audit_name: solstone_core_mcp_audit::ToolName::ListTranscripts,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetTranscript,
        wire_name: "get_transcript",
        title: "read a transcript",
        description: "read a segment or day span_reference via reference, batch up to 12 via references, or scan spoken transcripts chronologically by day or day_from and day_to (omits future days). audio and screen-picture options take a single segment reference only (no public link for audio). dates use YYYYMMDD or YYYY-MM-DD in the owner's time zone. page with next_cursor as cursor (not with references). when present, link opens the segment in the owner's solstone app. a ~HHMMSS suffix on link (never on reference, or when untimed) opens it at a timed line's clock; a time outside the segment is ignored and the segment still opens.",
        input_schema: transcript_input_schema,
        requires: SEGMENT,
        audit_name: solstone_core_mcp_audit::ToolName::GetTranscript,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListEntities,
        wire_name: "list_entities",
        title: "list people and projects",
        description: "list permitted people, projects, places that came up, books, and other entities with types (deduplicated across facets with facets, reference, and facet_references unless facet is set). pass reference or references to get_entity for notes and profile pics; when present, link opens the entity in the owner's solstone app (keep reference for tool calls). page with next_cursor as cursor.",
        input_schema: list_entities_input_schema,
        requires: ENTITIES,
        audit_name: solstone_core_mcp_audit::ToolName::ListEntities,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetEntity,
        wire_name: "get_entity",
        title: "read about a person or project",
        description: "read entity details, up to 100 notes per page, and profile pic (image content and photo.resource_uri, no public link) for reference or references (up to 12; image_content_index maps batch pics; re-read oversized items singly).",
        input_schema: entity_input_schema,
        requires: ENTITIES,
        audit_name: solstone_core_mcp_audit::ToolName::GetEntity,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetWeek,
        wire_name: "get_week",
        title: "read a week",
        description: "read a week or a date range. the first day of the week follows the journal's country setting. for fixed dates, pass day_from and day_to. with whole-journal access, a week can include memories, up to 7 activities and body data. a regular range returns up to 100 days per page and can include daily memories, activity counts and quotes. compact requires a range and exactly one of entities, body or places in include. a week or the first page of a regular range can include experiences with references for fetch. in_photo is separate from on_screen. mentioned, on_screen and scheduled alone do not prove attendance. dates use YYYYMMDD or YYYY-MM-DD in the owner's time zone. use list_activities for individual activities.",
        input_schema: week_input_schema,
        requires: WEEK,
        audit_name: solstone_core_mcp_audit::ToolName::GetWeek,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ListActivities,
        wire_name: "list_activities",
        title: "list activities",
        description: "list activities by day or range (day_from and day_to). filter by person and optional roles. duplicates merge (also_in). select fields or get totals with group_by. use get_week for day overviews or experiences. participants (attendee) and heard count as spoken or attended; corresponded is messages or email; in_photo is separate from on_screen; mentioned, on_screen, and scheduled alone do not prove attendance. pass reference to get_activity_sources unless sources_unreadable is true. when present, link opens the item in the owner's solstone app. dates use YYYYMMDD or YYYY-MM-DD in the owner's time zone. when has_more or truncated is true on a list page, page with next_cursor as cursor.",
        input_schema: list_activities_input_schema,
        requires: FACETS,
        audit_name: solstone_core_mcp_audit::ToolName::ListActivities,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::GetActivitySources,
        wire_name: "get_activity_sources",
        title: "read activity sources",
        description: "read verbatim sources behind activities across permitted kinds (transcripts, messages, screen text, body, notes, documents, photos). pass reference (from list_activities, get_week, or activity_reference on filtered search or list_transcripts) or references (up to 12). when present, source_link.link opens the source in the owner's solstone app. page with next_cursor as cursor singly.",
        input_schema: get_activity_sources_input_schema,
        requires: FACETS_AND_SOURCE,
        audit_name: solstone_core_mcp_audit::ToolName::GetActivitySources,
    },
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::SuggestCorrection,
        wire_name: "suggest_correction",
        title: "suggest a correction",
        description: "suggest a correction held for the owner's review when they say something is wrong, you know firsthand from your work, or they ask you to check.",
        input_schema: suggest_correction_input_schema,
        requires: SUGGEST_CORRECTION,
        audit_name: solstone_core_mcp_audit::ToolName::SuggestCorrection,
    },
    #[cfg(feature = "tiles-dev")]
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::ReadTiles,
        wire_name: "read_tiles",
        title: "read tile files",
        description: "list tile packages from any source, optionally filtered by state or origin. pass tile_id for the manifest and file index, or tile_id and path for part of one file. excludes journal entries and the tile's saved state.",
        input_schema: crate::tile_tools::read_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::ReadTiles,
    },
    #[cfg(feature = "tiles-dev")]
    ToolEntry {
        tool_name: crate::jsonrpc::ToolName::EditTile,
        wire_name: "edit_tile",
        title: "suggest a tile or an update",
        description: "save a tile suggestion in the owner's journal: create a tile with a manifest and resources, copy one with fork_from, or edit this connection's tile with tile_id and base_manifest_cid. edits replace a suggestion or the pending update. only the owner can put it into use. the JSON request body can be up to 200 KiB. the resulting tile can have up to 128 files, 1 MiB per file, a 1 MiB manifest, and 4 MiB total across all paths.",
        input_schema: crate::tile_tools::edit_schema,
        requires: NOTHING,
        audit_name: solstone_core_mcp_audit::ToolName::EditTile,
    },
];

fn suggest_correction_input_schema(_context: &SchemaContext<'_>) -> Value {
    suggest_correction_input_schema_for(crate::suggestions::same_person_ready())
}

fn suggest_correction_input_schema_for(same_person: bool) -> Value {
    let reference_description = "reference matching kind: activity (list_activities, get_week, or activity_reference), transcript (list_transcripts or get_transcript), or person (list_entities or get_entity; non-person refused).";
    let kind_description = if same_person {
        "recording or what_happened (activity), who_said_it (transcript and lines), name (person), or same_person (two people)."
    } else {
        "recording or what_happened (activity), who_said_it (transcript and lines), or name (person)."
    };
    let value_description = if same_person {
        "empty object for recording or same_person; text for what_happened; speaker for who_said_it; text and mode for name."
    } else {
        "empty object for recording; text for what_happened; speaker for who_said_it; text and mode for name."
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
                "description": "required for who_said_it: line time (HH:MM:SS) and opening words.",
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
            "description": "second person reference, required for same_person."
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
                "description": value_description,
                "properties": {
                    "text": {"type": "string", "minLength": 1, "maxLength": 600,
                        "description": "what_happened: second-person text using you for the owner (I reads as owner) and naming others, including the agent (up to 600 characters); name: new name (up to 200 characters)."},
                    "speaker": {"type": "string", "minLength": 1,
                        "description": "owner, someone_else, or visible person reference."},
                    "mode": {"type": "string", "enum": ["replace", "also_known_as"]}
                },
                "additionalProperties": false
            },
            "basis": {
                "type": "string",
                "enum": ["owner_said", "my_own_work", "journal_shows", "outside_source"],
                "description": "source of the correction."
            },
            "reason": {
                "type": "string",
                "minLength": 1,
                "maxLength": 200,
                "description": "brief reason (up to 200 characters)."
            },
            "operation_id": {
                "type": "string",
                "description": "unique idempotency key."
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

pub(crate) fn include_tiles(root: &Path, connection: &str) -> bool {
    cfg!(feature = "tiles-dev")
        && crate::agent_state::tile_suggestions_enabled(root, connection).unwrap_or(false)
}

pub(crate) fn advertised_tools_list_for_connection(
    journal_root: &Path,
    connection: &str,
    permission: &PermissionDecision,
) -> (Value, bool) {
    let facet_ids = connection_facet_ids(journal_root, permission);
    let include_tiles = include_tiles(journal_root, connection);
    (
        advertised_tools_list_with_options(permission, &facet_ids, include_tiles),
        include_tiles,
    )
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
            #[cfg(feature = "social-memory-dev")]
            let description = {
                let mut description = entry.description.to_owned();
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
                description
            };
            #[cfg(not(feature = "social-memory-dev"))]
            let description = entry.description;
            let canonical_schema = (entry.input_schema)(&context);
            let input_schema = project_wire_input_schema(canonical_schema);
            json!({
                "name": entry.wire_name,
                "description": description,
                "inputSchema": input_schema,
                "title": entry.title,
                "annotations": annotations(entry),
            })
        })
        .collect::<Vec<_>>();
    json!({ "tools": tools })
}

const WIRE_STRIPPED_SCHEMA_KEYWORDS: &[&str] = &["pattern", "minLength", "maxLength", "default"];

/// Project a canonical validation schema onto the advertised MCP wire schema.
///
/// Removes `pattern`, `minLength`, `maxLength`, and `default` from JSON Schema
/// nodes so `tools/list` stays compact and portable across strict-mode clients,
/// while preserving property key names (even if a property shares a keyword
/// name) and keeping canonical constraints intact for `explain_arguments`.
fn project_wire_input_schema(mut schema: Value) -> Value {
    strip_wire_only_keywords(&mut schema);
    schema
}

fn strip_wire_only_keywords(node: &mut Value) {
    let Some(map) = node.as_object_mut() else {
        return;
    };
    for key in WIRE_STRIPPED_SCHEMA_KEYWORDS {
        map.remove(*key);
    }
    if let Some(properties) = map.get_mut("properties").and_then(Value::as_object_mut) {
        for subschema in properties.values_mut() {
            strip_wire_only_keywords(subschema);
        }
    }
    if let Some(items) = map.get_mut("items") {
        if let Some(list) = items.as_array_mut() {
            for subschema in list {
                strip_wire_only_keywords(subschema);
            }
        } else {
            strip_wire_only_keywords(items);
        }
    }
    for combinator in ["anyOf", "oneOf", "allOf"] {
        if let Some(list) = map.get_mut(combinator).and_then(Value::as_array_mut) {
            for subschema in list {
                strip_wire_only_keywords(subschema);
            }
        }
    }
    if let Some(additional) = map.get_mut("additionalProperties")
        && additional.is_object()
    {
        strip_wire_only_keywords(additional);
    }
}

/// What a client may assume about a tool's effects. Every tool reads only
/// this journal. `save_memory` adds a note and changes nothing already there,
/// and a retry with the same `operation_id` and content stores it once.
fn annotations(entry: &ToolEntry) -> Value {
    #[cfg(feature = "tiles-dev")]
    if entry.tool_name.is_tile() {
        return json!({"title":entry.title, "readOnlyHint":entry.tool_name==crate::jsonrpc::ToolName::ReadTiles,
            "destructiveHint":false,"idempotentHint":true,"openWorldHint":false});
    }
    if entry.tool_name == crate::jsonrpc::ToolName::SaveMemory
        || entry.tool_name == crate::jsonrpc::ToolName::SuggestCorrection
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
/// canonical schema for this connection, so the agent can correct the call.
///
/// ⚠ Only a refusal reaches this, and the canonical schema names no parameter,
/// category, or facet that the connection's own `tools/list` did not already
/// show it.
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
            "content": {"type": "string", "minLength": 1, "maxLength": 32768, "description": "exact UTF-8 text (up to 32,768 bytes)."},
            "operation_id": {"type": "string", "minLength": 1, "maxLength": 128, "pattern": "^[A-Za-z0-9._:-]+$", "description": "unique ID across agent history; reuse with the same content and key only to retry."},
            "key": {"type": "string", "minLength": 1, "maxLength": 128, "pattern": "^[A-Za-z0-9._:-]+$", "description": "reusable key for updates (ASCII letters, digits, '.', '_', ':' or '-'); write the full current note, not a delta."}
        }
    })
}

fn recall_memory_input_schema(_context: &SchemaContext<'_>) -> Value {
    json!({
        "type": "object", "additionalProperties": false,
        "properties": {
            "query": {"type": "string", "maxLength": MAX_QUERY_BYTES},
            "key": {"type": "string", "minLength": 1, "maxLength": 128, "pattern": "^[A-Za-z0-9._:-]+$", "description": "filter to one key."},
            "include_superseded": {"type": "boolean", "default": false, "description": "include replaced versions."},
            "limit": {"type": "integer", "minimum": 1, "maximum": 20, "default": 5, "description": "default 5."},
            "day": {"type": "string", "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "single day."},
            "day_from": {"type": "string", "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "range start."},
            "day_to": {"type": "string", "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "range end."},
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
            "description": "material kind or list of kinds; places adds a page-1 places roster.",
            "anyOf": [kind, {"type": "array", "minItems": 1, "items": kind}],
        });
    }
    schema["properties"]["person"] =
        json!({"type": "string", "maxLength": 256, "description": "person named on an activity."});
    schema["properties"]["place"] = json!({"type": "string", "maxLength": 256, "description": "named location from the owner's location history (requires whole-journal access and places). a place that was only mentioned is found with query, not here."});
    schema["properties"]["activity"] = json!({"type": "string", "maxLength": 256, "description": "activity type (such as writing); other kinds can still match."});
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

const SEARCH_QUERY_DESCRIPTION: &str = "keywords; join alternatives with uppercase OR (for example a OR b). relaxed: true means partial-match fallback. omit with a date or filter to browse.";

fn search_input_schema(context: &SchemaContext<'_>) -> Value {
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "query": { "type": "string", "maxLength": MAX_QUERY_BYTES, "description": SEARCH_QUERY_DESCRIPTION },
            "limit": { "type": "integer", "minimum": 1, "maximum": 100, "default": 10 },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "single day." },
            "day_from": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "range start." },
            "day_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "range end." },
            "speaker": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "spoken speaker before dedup: owner, person entity reference (requires entities), name, or label. transcripts only." },
            "calendar_version": { "type": "string", "enum": ["latest", "recorded"], "description": "calendar only: latest (event day) or recorded (change date)." },
            "calendar_changed_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "calendar only: cap surviving rows' changed_at date (does not replay edits)." },
            "dedup": { "type": "string", "enum": ["segment", "none", "day"], "default": "segment", "description": "segment (one per segment on query), none (all matching lines or entries; documents one per document, places one per day), or day (best or newest per day). also applies to summary." },
            "summary": { "type": "boolean", "default": false, "description": "return match, day, month, and by_kind counts across up to 10,000 rows (count_is_lower_bound if capped) instead of rows. honors filters and permissions. not with limit, cursor, or compact." },
            "compact": { "type": "boolean", "default": false, "description": "slim rows keeping title, date, reference, link, kind, metadata, agent note origin, and facet IDs (omits snippets, descriptions, and places lists). not with summary." },
        }
    });
    let mut schema = with_find_filters(schema, context);
    if !context.categories.is_empty() {
        schema["properties"]["category"] = json!({
            "type": "string",
            "enum": context.categories.iter().map(category_token).collect::<Vec<_>>(),
            "description": "legacy alias for one kind.",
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
        "description": "up to 12 references in order, each with its own result or error.",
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
                "description": "up to 12 entity references in order, each with its own result or error.",
            },
            "day_to": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "inclusive date cap as YYYYMMDD or YYYY-MM-DD in the owner's time zone (clamped to today): omits later dated notes and keeps last_seen on or before day_to (omitted if none); undated notes and description stay unchanged.",
            },
            "include_photo": {
                "type": "boolean",
                "default": true,
                "description": "false omits image bytes while keeping photo.state and photo.resource_uri.",
            },
            "all_facets": {
                "type": "boolean",
                "default": false,
                "description": "merge deduplicated notes and descriptions across all allowed facets.",
            },
            "notes_order": {
                "type": "string",
                "enum": ["newest", "oldest"],
                "default": "newest",
                "description": "newest (default, undated notes last) or oldest.",
            },
            "cursor": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_OPAQUE_REFERENCE_BYTES,
                "description": "next_cursor with the same single reference and options.",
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
                "description": "imported photo or screenshot size: full (up to 1024 px) or thumb (up to 320 px, for grids and batches)."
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
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "single day." },
            "day_from": { "type": "string", "pattern": DAY_PATTERN, "description": "range start." },
            "day_to": { "type": "string", "pattern": DAY_PATTERN, "description": "range end." },
            "time_from": { "type": "string", "description": "start time within day (HH:MM)." },
            "time_to": { "type": "string", "description": "end time within day (HH:MM)." },
            "source": { "type": "string", "minLength": 1, "maxLength": 256, "description": "exact stream label; body sources require day without facet or speaker." },
            "entry_kind": { "type": "string", "minLength": 1, "maxLength": 256, "description": "body entry kind (such as sleep, workout, or resting heart rate); requires day and body source." },
            "speaker": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "spoken speaker: owner, person entity reference (requires entities), name, or label. transcripts only." },
            "group_by": { "type": "string", "enum": ["speaker"], "description": "count spoken lines for a day or range up to 366 days (optional facet only; requires entities to name up to 200 speakers)." },
            "summary": { "type": "boolean", "default": false, "description": "counts by kind, source, day, and month, plus durations and word counts in one call (day, range, or facet only; calendar requires whole journal; unresolved conversations report separately)." },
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
        "material kind or list of kinds; legacy body entry type with source and day (prefer entry_kind)."
    );
    schema
}

fn list_entities_input_schema(context: &SchemaContext<'_>) -> Value {
    let query_description = if context.whole_journal {
        "case-insensitive substring matched against entity names and aliases (up to 256 bytes before trimming; must not be blank). repeat the exact trimmed query when paging with cursor."
    } else {
        "case-insensitive substring matched against entity names (up to 256 bytes before trimming; must not be blank). repeat the exact trimmed query when paging with cursor."
    };
    let schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "limit": { "type": "integer", "minimum": 1, "maximum": 100 },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "query": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_FACET_BYTES,
                "description": query_description,
            },
            "day_to": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "inclusive date cap as YYYYMMDD or YYYY-MM-DD in the owner's time zone (clamped to today): keeps facets with dated notes, last_seen, or (with summaries) activities on or before day_to.",
            },
            "include_summary": {
                "type": "boolean",
                "default": false,
                "description": "add up to 400-character description, notes_count, last_seen, and (with summaries) activity, corresponded, and in_photo counts with first_day and last_day. for a place, mentioned_days, mentioned_activities, first_mentioned and last_mentioned replace last_seen, the activity counts, first_day and last_day: when it came up, never visits.",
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
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "single-day spoken scan (not with reference, references, or range)." },
            "day_from": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "spoken scan start (not with reference, references, or day)." },
            "day_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "spoken scan end, clamped to today (not with reference, references, or day)." },
            "source": { "type": "string", "minLength": 1, "maxLength": 256, "description": "stream label for a range scan." },
            "speaker": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "filter spoken lines: owner, person entity reference (requires entities), name, or label (single reference or range)." },
            "context_lines": { "type": "integer", "minimum": 0, "maximum": crate::tools::transcripts::MAX_CONTEXT_LINES, "default": 0, "description": "surrounding lines before and after matches (requires speaker)." },
            "offset_ms": { "type": "integer", "minimum": 0, "maximum": u32::MAX, "description": "milliseconds from screen segment start for a picture (0 for screenshot)." },
            "display": { "type": "string", "minLength": 1, "maxLength": 255, "description": "screen display name from the returned list." },
            "audio": { "type": "boolean", "description": "16 kHz mono WAV clip (1 to 60 seconds) for one segment (requires include audio)." },
            "audio_start_ms": { "type": "integer", "minimum": 0, "maximum": crate::tools::transcripts::MAX_AUDIO_START_MS, "default": 0, "description": "clip start in milliseconds (pass audio.next_start_ms to continue)." },
            "audio_duration_ms": { "type": "integer", "minimum": solstone_core_observe_audio::MIN_CLIP_DURATION_MS, "maximum": solstone_core_observe_audio::MAX_CLIP_DURATION_MS, "default": crate::tools::transcripts::DEFAULT_AUDIO_DURATION_MS, "description": "clip length in milliseconds (default 30000)." },
            "audio_track": { "type": "string", "minLength": 1, "maxLength": 255, "description": "track name from audio.tracks." },
            "audio_encoding": { "type": "string", "enum": ["content", "base64"], "default": "content", "description": "content (MCP audio block) or base64 (inline audio.data_base64)." },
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
                "description": "daily summaries (works without stored week page; adds page-1 range rollups): body (movement, nights by wake morning with stages, resting heart rate, HRV, heart rate, body_totals combining split nights without averages, and metric notes), places (up to 50 per day, places_precision, places roster), photos (up to 50 per day, compact range roster; use search kind:[\"photos\"] compact:true if truncated), entities (up to 50 per day, people, in_photo, and co_occurrence), notes.",
            },
            "week": {
                "type": "string",
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "any day in target week (omit all dates for current week; not with range or cursor).",
            },
            "day_from": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "range start (pair with day_to, up to 366 days; not with week).",
            },
            "day_to": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_DAY_BYTES,
                "pattern": DAY_PATTERN,
                "description": "range end, clamped to today (pair with day_from; not with week).",
            },
            "cursor": {
                "type": "string",
                "minLength": 1,
                "maxLength": MAX_OPAQUE_REFERENCE_BYTES,
                "description": "next_cursor from a previous range call with the same filters.",
            },
            "compact": {
                "type": "boolean",
                "default": false,
                "description": "range-mode compact output (requires one include of entities, body, or places; up to 366 days per page by size; omits memories, quotes, and experiences): entities (people and co_occurrence only), body (non-empty days and body_totals), places (places with visits_by_day and non-empty days without coordinates).",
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
            "day": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "single day (default today if no range)." },
            "day_from": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "range start." },
            "day_to": { "type": "string", "minLength": 1, "maxLength": MAX_DAY_BYTES, "pattern": DAY_PATTERN, "description": "range end." },
            "entity": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "display name, entity reference, or slug@facet (bare slug is text); a name alone can match multiple entities." },
            "person": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES, "description": "person name or entity reference." },
            "roles": {
                "type": "array",
                "minItems": 1,
                "maxItems": role_enum.len(),
                "items": { "type": "string", "enum": role_enum },
                "description": "roles for person, entity, or group_by:[\"person\"] (default for person group: attendee, heard)."
            },
            "activity": {
                "description": "activity type (matches output kind, such as reading or meeting) or list.",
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
                "description": "aggregate up to 500 groups (count, start_time_count for known start, timed_count for positive duration, duration_sec, days, first_day, last_day, and total; hour is local 0 to 23 or null; person adds last_day link). not with fields, limit, cursor, or compact."
            },
            "fields": { "type": "array", "minItems": 1, "maxItems": crate::tools::activities::ACTIVITY_FIELDS.len(), "uniqueItems": true, "items": {"type": "string", "enum": crate::tools::activities::ACTIVITY_FIELDS}, "description": "columns to project across a range (up to 1,000 rows or 192 KiB per page; local_start is HH:MM:SS). not with group_by or compact." },
            "compact": { "type": "boolean", "default": false, "description": "slim rows without people, entities, place, scheduled, or beside. not with group_by or fields." },
            "limit": { "type": "integer", "minimum": 1, "maximum": crate::tools::activities::PROJECTED_LIMIT, "description": "maximum rows per page (default 10, max 100; with fields: 1000). not with group_by." },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
        }
    });
    with_scoped_facet(schema, context)
}

fn get_activity_sources_input_schema(_context: &SchemaContext<'_>) -> Value {
    let mut schema = json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "reference": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
            "cursor": { "type": "string", "minLength": 1, "maxLength": MAX_OPAQUE_REFERENCE_BYTES },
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
        let expected_len = if cfg!(feature = "tiles-dev") { 5 } else { 3 };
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
                    Some("save_memory" | "suggest_correction" | "edit_tile")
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
        let scoped_context = SchemaContext {
            whole_journal: false,
            ..context
        };
        let scoped_query = &list_entities_input_schema(&scoped_context)["properties"]["query"];
        assert_eq!(scoped_query["type"], "string");
        assert_eq!(scoped_query["maxLength"], MAX_FACET_BYTES);
        let whole_context = SchemaContext {
            whole_journal: true,
            ..context
        };
        let whole_query = &list_entities_input_schema(&whole_context)["properties"]["query"];
        assert_ne!(scoped_query["description"], whole_query["description"]);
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

    #[test]
    fn search_schema_omits_kind_when_no_selectable_categories_are_granted() {
        let empty = BTreeSet::new();
        assert!(
            search_input_schema(&context(&empty, &[]))["properties"]
                .get("kind")
                .is_none()
        );
        let option_only = [AdmittedCategory::ProfilePics].into_iter().collect();
        assert!(
            search_input_schema(&context(&option_only, &[]))["properties"]
                .get("kind")
                .is_none()
        );
        let with_transcripts = [AdmittedCategory::Transcripts].into_iter().collect();
        let kind = &search_input_schema(&context(&with_transcripts, &[]))["properties"]["kind"];
        assert!(
            kind["anyOf"]
                .as_array()
                .is_some_and(|choices| !choices.is_empty())
        );
    }

    #[test]
    fn suggest_correction_schema_gates_same_person_structurally() {
        let off = suggest_correction_input_schema_for(false);
        assert!(
            !off["properties"]["kind"]["enum"]
                .as_array()
                .unwrap()
                .contains(&json!("same_person"))
        );
        assert!(
            off["properties"]["target"]["properties"]
                .get("other_reference")
                .is_none()
        );

        let on = suggest_correction_input_schema_for(true);
        assert!(
            on["properties"]["kind"]["enum"]
                .as_array()
                .unwrap()
                .contains(&json!("same_person"))
        );
        assert!(
            on["properties"]["target"]["properties"]
                .get("other_reference")
                .is_some()
        );
    }

    fn collect_schema_node_keywords(node: &Value, hits: &mut BTreeSet<String>) {
        let Some(map) = node.as_object() else {
            return;
        };
        for key in WIRE_STRIPPED_SCHEMA_KEYWORDS {
            if map.contains_key(*key) {
                hits.insert((*key).to_owned());
            }
        }
        if let Some(properties) = map.get("properties").and_then(Value::as_object) {
            for subschema in properties.values() {
                collect_schema_node_keywords(subschema, hits);
            }
        }
        if let Some(items) = map.get("items") {
            if let Some(list) = items.as_array() {
                for subschema in list {
                    collect_schema_node_keywords(subschema, hits);
                }
            } else {
                collect_schema_node_keywords(items, hits);
            }
        }
        for combinator in ["anyOf", "oneOf", "allOf"] {
            if let Some(list) = map.get(combinator).and_then(Value::as_array) {
                for subschema in list {
                    collect_schema_node_keywords(subschema, hits);
                }
            }
        }
        if let Some(additional) = map.get("additionalProperties")
            && additional.is_object()
        {
            collect_schema_node_keywords(additional, hits);
        }
    }

    fn assert_non_stripped_fields_equal(canonical: &Value, wire: &Value, path: &str) {
        match (canonical, wire) {
            (Value::Object(cmap), Value::Object(wmap)) => {
                for (k, cv) in cmap {
                    if WIRE_STRIPPED_SCHEMA_KEYWORDS.contains(&k.as_str()) {
                        assert!(
                            !wmap.contains_key(k),
                            "{path}.{k} should have been stripped on wire"
                        );
                        continue;
                    }
                    let wv = wmap
                        .get(k)
                        .unwrap_or_else(|| panic!("{path}.{k} missing on wire"));
                    if k == "properties" {
                        let cprops = cv.as_object().unwrap();
                        let wprops = wv.as_object().unwrap();
                        assert_eq!(
                            cprops.len(),
                            wprops.len(),
                            "{path}.properties key count drifted"
                        );
                        for (pk, pcv) in cprops {
                            let pwv = wprops
                                .get(pk)
                                .unwrap_or_else(|| panic!("{path}.properties.{pk} missing"));
                            assert_non_stripped_fields_equal(
                                pcv,
                                pwv,
                                &format!("{path}.properties.{pk}"),
                            );
                        }
                    } else if k == "items"
                        || matches!(k.as_str(), "anyOf" | "oneOf" | "allOf")
                        || (k == "additionalProperties" && cv.is_object())
                    {
                        assert_non_stripped_fields_equal(cv, wv, &format!("{path}.{k}"));
                    } else {
                        assert_eq!(cv, wv, "{path}.{k} value drifted on wire");
                    }
                }
                for k in wmap.keys() {
                    assert!(
                        cmap.contains_key(k),
                        "unexpected extra key {path}.{k} on wire"
                    );
                }
            }
            (Value::Array(carr), Value::Array(warr)) => {
                assert_eq!(carr.len(), warr.len(), "{path} array length drifted");
                for (i, (cv, wv)) in carr.iter().zip(warr.iter()).enumerate() {
                    assert_non_stripped_fields_equal(cv, wv, &format!("{path}[{i}]"));
                }
            }
            _ => assert_eq!(canonical, wire, "{path} scalar drifted"),
        }
    }

    #[test]
    fn advertised_shipped_schemas_strip_wire_only_keywords_while_preserving_canonical_structure() {
        crate::suggestions::set_test_suggestions_ready(true);
        let categories: BTreeSet<AdmittedCategory> = [
            AdmittedCategory::Transcripts,
            AdmittedCategory::AudioMedia,
            AdmittedCategory::Social,
            AdmittedCategory::Messages,
            #[cfg(feature = "glow-dev")]
            AdmittedCategory::Glows,
            AdmittedCategory::Transactions,
            AdmittedCategory::Home,
            AdmittedCategory::Entities,
            AdmittedCategory::Facets,
            AdmittedCategory::ScreenText,
            AdmittedCategory::Body,
            AdmittedCategory::WomensHealth,
            AdmittedCategory::Notes,
            AdmittedCategory::Documents,
            AdmittedCategory::Calendar,
            AdmittedCategory::Places,
            AdmittedCategory::Photos,
            AdmittedCategory::ProfilePics,
            AdmittedCategory::Screenshots,
        ]
        .into_iter()
        .collect();
        let facets = vec![FACET_A.to_owned(), FACET_B.to_owned()];
        let ctx = context(&categories, &facets);
        let snapshot = ConnectionReadSnapshot {
            categories: categories.clone(),
            scope: ConnectionScope::WholeJournal,
            generation: 1,
            places_precision: None,
        };
        let decision = PermissionDecision::Snapshot(snapshot);

        // Non-vacuous check: canonical shipped schemas actually hold all 4 stripped keywords,
        // including nested items, anyOf, target.lines[].time, and target.other_reference.
        let mut canonical_hits = BTreeSet::new();
        for entry in TOOLS.iter().filter(|e| !e.tool_name.is_tile()) {
            let canonical = (entry.input_schema)(&ctx);
            collect_schema_node_keywords(&canonical, &mut canonical_hits);
        }
        for key in WIRE_STRIPPED_SCHEMA_KEYWORDS {
            assert!(
                canonical_hits.contains(*key),
                "canonical shipped schemas missing expected keyword {key}"
            );
        }
        let sc_canonical = suggest_correction_input_schema(&ctx);
        assert!(
            sc_canonical["properties"]["target"]["properties"]["lines"]["items"]["properties"]
                ["time"]
                .get("pattern")
                .is_some()
        );
        assert!(
            sc_canonical["properties"]["target"]["properties"]["other_reference"]
                .get("maxLength")
                .is_some()
        );

        let shipped_list = advertised_tools_list_with_options(&decision, &facets, false);
        let shipped_tools = shipped_list["tools"].as_array().unwrap();
        assert_eq!(shipped_tools.len(), 13);
        assert!(
            shipped_tools
                .iter()
                .any(|t| t["name"] == "suggest_correction")
        );

        for tool in shipped_tools {
            let wire_name = tool["name"].as_str().unwrap();
            let entry = TOOLS.iter().find(|e| e.wire_name == wire_name).unwrap();
            let canonical = (entry.input_schema)(&ctx);
            let wire = &tool["inputSchema"];
            let mut wire_hits = BTreeSet::new();
            collect_schema_node_keywords(wire, &mut wire_hits);
            assert!(
                wire_hits.is_empty(),
                "{wire_name} leaked wire-stripped keywords: {wire_hits:?}"
            );
            assert_non_stripped_fields_equal(&canonical, wire, wire_name);
            assert_eq!(
                project_wire_input_schema(wire.clone()),
                *wire,
                "{wire_name} projection must be idempotent"
            );
        }

        // Verify nested suggest_correction fields exist and are stripped on wire.
        let sc_wire = shipped_tools
            .iter()
            .find(|t| t["name"] == "suggest_correction")
            .unwrap();
        assert!(
            sc_wire["inputSchema"]["properties"]["target"]["properties"]
                .get("other_reference")
                .is_some()
        );

        #[cfg(feature = "tiles-dev")]
        {
            // Non-vacuous check: canonical tile schemas hold all 4 wire-stripped keywords
            // before projection and keep non-empty descriptions wherever one is stripped.
            let mut tile_canonical_hits = BTreeSet::new();
            for entry in TOOLS.iter().filter(|e| e.tool_name.is_tile()) {
                let canonical = (entry.input_schema)(&ctx);
                collect_schema_node_keywords(&canonical, &mut tile_canonical_hits);
            }
            for key in WIRE_STRIPPED_SCHEMA_KEYWORDS {
                assert!(
                    tile_canonical_hits.contains(*key),
                    "canonical tile schemas missing expected keyword {key}"
                );
            }

            let mixed_list = advertised_tools_list_with_options(&decision, &facets, true);
            let mixed_tools = mixed_list["tools"].as_array().unwrap();
            assert_eq!(mixed_tools.len(), 15);
            for tool in mixed_tools {
                let wire_name = tool["name"].as_str().unwrap();
                let entry = TOOLS.iter().find(|e| e.wire_name == wire_name).unwrap();
                let canonical = (entry.input_schema)(&ctx);
                let wire = &tool["inputSchema"];
                let mut wire_hits = BTreeSet::new();
                collect_schema_node_keywords(wire, &mut wire_hits);
                assert!(
                    wire_hits.is_empty(),
                    "{wire_name} leaked wire-stripped keywords in mixed tiles-dev list: {wire_hits:?}"
                );
                assert_non_stripped_fields_equal(&canonical, wire, wire_name);
                assert_eq!(
                    project_wire_input_schema(wire.clone()),
                    *wire,
                    "{wire_name} projection must be idempotent"
                );
                if entry.tool_name.is_tile() {
                    fn assert_stripped_nodes_described(
                        canonical: &Value,
                        wire: &Value,
                        path: &str,
                    ) {
                        if let (Some(c_map), Some(w_map)) =
                            (canonical.as_object(), wire.as_object())
                        {
                            let had_stripped = WIRE_STRIPPED_SCHEMA_KEYWORDS
                                .iter()
                                .any(|k| c_map.contains_key(*k));
                            if had_stripped {
                                let desc = w_map
                                    .get("description")
                                    .and_then(Value::as_str)
                                    .map(str::trim)
                                    .unwrap_or("");
                                assert!(
                                    !desc.is_empty(),
                                    "{path} lost wire-stripped keyword(s) without a wire description"
                                );
                            }
                            if let (Some(cp), Some(wp)) = (
                                c_map.get("properties").and_then(Value::as_object),
                                w_map.get("properties").and_then(Value::as_object),
                            ) {
                                for (k, cv) in cp {
                                    assert_stripped_nodes_described(
                                        cv,
                                        &wp[k],
                                        &format!("{path}.{k}"),
                                    );
                                }
                            }
                            if let (Some(ci), Some(wi)) = (c_map.get("items"), w_map.get("items")) {
                                assert_stripped_nodes_described(ci, wi, &format!("{path}[]"));
                            }
                        }
                    }
                    assert_stripped_nodes_described(&canonical, wire, wire_name);
                }
            }
        }
    }

    #[test]
    fn both_production_refusal_entry_points_preserve_canonical_length_bounds() {
        let journal = journal_with_two_facets();
        let snapshot = ConnectionReadSnapshot {
            categories: all_categories(),
            scope: ConnectionScope::WholeJournal,
            generation: 1,
            places_precision: None,
        };
        let decision = PermissionDecision::Snapshot(snapshot);

        // Journal read refusal entry point (`invalid_arguments_message`)
        let long_query = "q".repeat(MAX_QUERY_BYTES + 1);
        let msg = invalid_arguments_message(
            journal.path(),
            &decision,
            crate::jsonrpc::ToolName::Search,
            Some(&json!({"query": long_query})),
        );
        assert!(
            msg.contains(&format!("at most {MAX_QUERY_BYTES} bytes")),
            "got: {msg}"
        );
        let msg = invalid_arguments_message(
            journal.path(),
            &decision,
            crate::jsonrpc::ToolName::Search,
            Some(&json!({"cursor": ""})),
        );
        assert!(msg.contains("must not be empty"), "got: {msg}");

        // Memory refusal entry point (`invalid_memory_arguments_message`)
        let long_content = "x".repeat(32_769);
        let msg = invalid_memory_arguments_message(
            crate::jsonrpc::ToolName::SaveMemory,
            Some(&json!({"content": long_content, "operation_id": "op-1"})),
        );
        assert!(msg.contains("at most 32768 bytes"), "got: {msg}");
        let long_key = "k".repeat(129);
        let msg = invalid_memory_arguments_message(
            crate::jsonrpc::ToolName::SaveMemory,
            Some(&json!({"content": "ok", "operation_id": "op-1", "key": long_key})),
        );
        assert!(msg.contains("at most 128 bytes"), "got: {msg}");
        let msg = invalid_memory_arguments_message(
            crate::jsonrpc::ToolName::SaveMemory,
            Some(&json!({"content": "", "operation_id": "op-1"})),
        );
        assert!(msg.contains("must not be empty"), "got: {msg}");
        let msg = invalid_memory_arguments_message(
            crate::jsonrpc::ToolName::RecallMemory,
            Some(&json!({"continuation": ""})),
        );
        assert!(msg.contains("must not be empty"), "got: {msg}");
    }

    #[test]
    fn wire_schema_projector_preserves_literal_property_names_and_walks_all_containers() {
        let synthetic = json!({
            "type": "object",
            "additionalProperties": {
                "type": "string",
                "minLength": 1,
                "maxLength": 64,
                "pattern": "^[a-z]+$",
                "default": "abc"
            },
            "required": ["default", "pattern"],
            "properties": {
                "pattern": { "type": "string", "pattern": "^[0-9]+$", "minLength": 1, "maxLength": 10, "default": "1" },
                "minLength": { "type": "integer", "minimum": 0, "maximum": 10, "default": 1 },
                "maxLength": { "type": "array", "minItems": 1, "maxItems": 5, "items": { "type": "string", "minLength": 1, "maxLength": 20 } },
                "default": { "type": "array", "items": [{ "type": "string", "pattern": "^x$", "default": "x" }] },
                "choice_any": { "anyOf": [{ "type": "string", "minLength": 1, "maxLength": 12 }] },
                "choice_one": { "oneOf": [{ "type": "string", "pattern": "^y$" }] },
                "choice_all": { "allOf": [{ "type": "string", "default": "z" }] }
            }
        });

        let wire = project_wire_input_schema(synthetic.clone());
        let props = wire["properties"].as_object().unwrap();
        for literal_key in ["pattern", "minLength", "maxLength", "default"] {
            assert!(
                props.contains_key(literal_key),
                "literal property name {literal_key} was accidentally deleted"
            );
        }
        let mut wire_hits = BTreeSet::new();
        collect_schema_node_keywords(&wire, &mut wire_hits);
        assert!(wire_hits.is_empty(), "leaked keywords: {wire_hits:?}");
        assert_non_stripped_fields_equal(&synthetic, &wire, "synthetic");
        assert_eq!(wire["properties"]["minLength"]["minimum"], 0);
        assert_eq!(wire["properties"]["minLength"]["maximum"], 10);
        assert_eq!(wire["properties"]["maxLength"]["minItems"], 1);
        assert_eq!(wire["properties"]["maxLength"]["maxItems"], 5);
    }

    #[test]
    fn closed_tool_inventory_exposes_no_private_network_enable_capability() {
        for tool in TOOLS {
            let name = tool.wire_name.to_ascii_lowercase();
            let title = tool.title.to_ascii_lowercase();
            assert!(
                !name.contains("private_link")
                    && !name.contains("private_network")
                    && !name.contains("spl")
                    && !name.contains("relay")
                    && !title.contains("private network")
                    && !title.contains("private link"),
                "MCP tool {} must not expose private-network enable capability",
                tool.wire_name,
            );
        }
    }
}
