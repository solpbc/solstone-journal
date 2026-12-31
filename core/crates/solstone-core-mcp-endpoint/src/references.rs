// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Process-local, self-contained opaque MCP references.

use base64::Engine as _;
use ring::{
    aead, hmac,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};

const TOKEN_VERSION: u8 = 1;
const NONCE_BYTES: usize = 12;
const HMAC_BYTES: usize = 32;

/// Closed reference kinds; a token minted for one tool cannot be reinterpreted
/// by another tool.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ReferenceKind {
    Entry,
    Segment,
    Entity,
    Cursor,
    MemoryRecall,
    TranscriptList,
    FacetList,
    EntityList,
    Activity,
    ActivityList,
    SourceSpan,
    SegmentSpan,
    WeekRange,
    LocationDay,
    Experience,
    TranscriptRange,
    EntityNotes,
    #[cfg(feature = "social-memory-dev")]
    SharedExperience,
    #[cfg(feature = "social-memory-dev")]
    SharedSearch,
}

impl ReferenceKind {
    const fn tag(self) -> u8 {
        match self {
            Self::Entry => 1,
            Self::Segment => 2,
            Self::Entity => 3,
            Self::Cursor => 4,
            Self::MemoryRecall => 5,
            Self::TranscriptList => 6,
            Self::FacetList => 7,
            Self::EntityList => 8,
            Self::Activity => 9,
            Self::ActivityList => 10,
            Self::SourceSpan => 11,
            Self::SegmentSpan => 12,
            Self::WeekRange => 13,
            Self::LocationDay => 14,
            Self::Experience => 15,
            Self::TranscriptRange => 16,
            #[cfg(feature = "social-memory-dev")]
            Self::SharedExperience => 17,
            #[cfg(feature = "social-memory-dev")]
            Self::SharedSearch => 18,
            Self::EntityNotes => 19,
        }
    }

    fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(Self::Entry),
            2 => Some(Self::Segment),
            3 => Some(Self::Entity),
            4 => Some(Self::Cursor),
            5 => Some(Self::MemoryRecall),
            6 => Some(Self::TranscriptList),
            7 => Some(Self::FacetList),
            8 => Some(Self::EntityList),
            9 => Some(Self::Activity),
            10 => Some(Self::ActivityList),
            11 => Some(Self::SourceSpan),
            12 => Some(Self::SegmentSpan),
            13 => Some(Self::WeekRange),
            14 => Some(Self::LocationDay),
            15 => Some(Self::Experience),
            16 => Some(Self::TranscriptRange),
            #[cfg(feature = "social-memory-dev")]
            17 => Some(Self::SharedExperience),
            #[cfg(feature = "social-memory-dev")]
            18 => Some(Self::SharedSearch),
            19 => Some(Self::EntityNotes),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct EntryReference {
    pub day: String,
    pub stream: String,
    pub path: String,
    pub idx: i64,
    pub row_id: i64,
    /// File digest bound into an activity reference. Absent for every other entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_proof: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub record_identity: Option<String>,
    /// Markdown chunk positions can move when their file is indexed again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub markdown_fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub byte_offset: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct SegmentReference {
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub version: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_index: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub byte_offset: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement_ordinal: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<solstone_core_transcripts::MessageBounds>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct EntityReference {
    pub facet_id: String,
    pub entity_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct CursorReference {
    pub query_hash: String,
    pub categories: Vec<String>,
    pub scope_ids: Vec<String>,
    pub whole_journal: bool,
    pub day: String,
    pub stream: String,
    pub path: String,
    pub idx: i64,
    pub row_id: i64,
    /// IEEE-754 bits of the anchor's BM25 score when paging a relevance-ordered search.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score_bits: Option<u64>,
    pub content_fingerprint: String,
    /// File digest bound into an activity cursor. Absent for every other cursor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_proof: Option<String>,
    /// Location day path already emitted on the previous page so remaining chunks
    /// of the same day's `location.md` are skipped without duplicates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emitted_location_path: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct MemoryRecallCursor {
    pub source_key: String,
    pub credential_lineage: String,
    pub query: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default)]
    pub include_superseded: bool,
    pub reference_date: jiff::civil::Date,
    pub compiled_mode: solstone_core_indexer_query::OwnMemoryQueryMode,
    pub effective_date: solstone_core_indexer_query::EffectiveDateConstraint,
    pub anchor_day: String,
    pub anchor_path: String,
    pub anchor_inclusive: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct TranscriptListCursor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    /// A body source's label, for a list of that source alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// One kind of body entry, for a source's list of the windows holding it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Optional speaker filter bound into a spoken-segment list continuation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    pub last_day: String,
    pub last_stream: String,
    pub last_name: String,
}

/// Where a body source's span read stands: the first row not yet served, by its
/// place in time order. `at_ms` is milliseconds into the day on the rows' own
/// clock, then the window and the row break ties. A window that changes under an
/// open cursor reads as it now is, from this place on.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct SourceSpanPosition {
    pub at_ms: i64,
    pub segment: String,
    pub row: String,
}

/// One body source's windows over a span of a day, read in order, of one kind of
/// entry when `kind` is given.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct SourceSpanReference {
    pub day: String,
    pub stream: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<SourceSpanPosition>,
}

/// Where a span read of a day's segments stands: the segment to read next, and
/// the place inside it when its transcript ran past one page.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct SegmentSpanPosition {
    pub stream: String,
    pub segment: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inside: Option<SegmentSpanInside>,
}

/// A place inside one segment's transcript, as `get_transcript` pages it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct SegmentSpanInside {
    pub version: u64,
    pub source_index: usize,
    pub byte_offset: u64,
    pub statement_ordinal: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<solstone_core_transcripts::MessageBounds>,
}

/// What a day's `list_transcripts` matched, read in time order: the same day,
/// time range, facet and source label the list was given.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct SegmentSpanReference {
    pub day: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<SegmentSpanPosition>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct FacetListCursor {
    pub last_facet_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct EntityListCursor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub include_summary: bool,
    pub last_facet_id: String,
    pub last_entity_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct EntityNotesCursor {
    pub facet_id: String,
    pub entity_id: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_facets: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_to: Option<String>,
    pub notes_order: String,
    pub offset: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ActivityReference {
    pub facet_id: String,
    pub facet_dir: String,
    pub day: String,
    pub record_identity: String,
    pub file_digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_index: Option<usize>,
    /// Digest of the admitted transcript versions and composed text. Present on
    /// a source-page continuation. A later page refuses when this no longer
    /// matches the transcripts the activity points at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_binding: Option<String>,
}

/// The activity a read was asked for. A sealed reference also pins the day
/// file it was listed from and, as a cursor, the place in its sources.
pub(crate) struct ActivityAddress {
    /// The facet's id or its folder; resolved against the facets this
    /// connection reaches, never joined into a path.
    pub facet: String,
    pub day: String,
    pub record_identity: String,
    pub file_digest: Option<String>,
    pub unit_index: Option<usize>,
    pub source_binding: Option<String>,
}

impl From<ActivityReference> for ActivityAddress {
    fn from(reference: ActivityReference) -> Self {
        Self {
            facet: reference.facet_id,
            day: reference.day,
            record_identity: reference.record_identity,
            file_digest: Some(reference.file_digest),
            unit_index: reference.unit_index,
            source_binding: reference.source_binding,
        }
    }
}

/// The segment a read was asked for. A sealed reference also pins the
/// transcript as it read when listed.
pub(crate) struct SegmentAddress {
    pub day: String,
    pub stream: String,
    pub segment: String,
    pub version: Option<u64>,
}

impl From<SegmentReference> for SegmentAddress {
    fn from(reference: SegmentReference) -> Self {
        Self {
            day: reference.day,
            stream: reference.stream,
            segment: reference.segment,
            version: Some(reference.version),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ActivityListCursor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub activity: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compact: bool,
    pub last_day: String,
    pub last_facet: String,
    pub last_created_at: i64,
    pub last_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ProjectedActivityCursor {
    pub query_hash: String,
    pub day: String,
    pub consumed: usize,
    pub anchor_hash: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct WeekRangeCursor {
    /// Preserve the calendar grouping across pages, but never cache visibility.
    pub calendar_start: jiff::civil::Date,
    pub day_from: String,
    pub day_to: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub include: Vec<String>,
    pub next_day: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compact: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct LocationDayReference {
    pub day: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ExperienceReference {
    pub facet_id: String,
    pub facet_dir: String,
    pub anchor_day: String,
    pub experience_id: String,
}

/// Where a date-range or speaker-filtered spoken transcript scan stands.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct TranscriptRangePosition {
    pub day: String,
    pub stream: String,
    pub segment: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_line_index: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u64>,
}

/// Bound continuation cursor for `get_transcript` date-range or speaker-filtered scans.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct TranscriptRangeCursor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    #[serde(default)]
    pub context_lines: usize,
    /// When paging a speaker-filtered single-segment read, binds the segment itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub single_segment: Option<(String, String, String)>,
    pub position: TranscriptRangePosition,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "target", rename_all = "snake_case")]
pub(crate) enum ReferenceTarget {
    Entry(EntryReference),
    Segment(SegmentReference),
    Entity(EntityReference),
    Cursor(CursorReference),
    MemoryRecall(MemoryRecallCursor),
    TranscriptList(TranscriptListCursor),
    FacetList(FacetListCursor),
    EntityList(EntityListCursor),
    Activity(ActivityReference),
    ActivityList(ActivityListCursor),
    ProjectedActivityList(ProjectedActivityCursor),
    SourceSpan(SourceSpanReference),
    SegmentSpan(SegmentSpanReference),
    WeekRange(WeekRangeCursor),
    LocationDay(LocationDayReference),
    Experience(ExperienceReference),
    #[cfg(feature = "social-memory-dev")]
    SharedExperience {
        id: String,
    },
    #[cfg(feature = "social-memory-dev")]
    SharedSearch {
        query_hash: String,
        from: Option<String>,
        to: Option<String>,
        day: String,
        id: String,
    },
    TranscriptRange(TranscriptRangeCursor),
    EntityNotes(EntityNotesCursor),
}

impl ReferenceTarget {
    pub(crate) const fn kind(&self) -> ReferenceKind {
        match self {
            Self::Entry(_) => ReferenceKind::Entry,
            Self::Segment(_) => ReferenceKind::Segment,
            Self::Entity(_) => ReferenceKind::Entity,
            Self::Cursor(_) => ReferenceKind::Cursor,
            Self::MemoryRecall(_) => ReferenceKind::MemoryRecall,
            Self::TranscriptList(_) => ReferenceKind::TranscriptList,
            Self::FacetList(_) => ReferenceKind::FacetList,
            Self::EntityList(_) => ReferenceKind::EntityList,
            Self::Activity(_) => ReferenceKind::Activity,
            Self::ActivityList(_) | Self::ProjectedActivityList(_) => ReferenceKind::ActivityList,
            Self::SourceSpan(_) => ReferenceKind::SourceSpan,
            Self::SegmentSpan(_) => ReferenceKind::SegmentSpan,
            Self::WeekRange(_) => ReferenceKind::WeekRange,
            Self::LocationDay(_) => ReferenceKind::LocationDay,
            Self::Experience(_) => ReferenceKind::Experience,
            #[cfg(feature = "social-memory-dev")]
            Self::SharedExperience { .. } => ReferenceKind::SharedExperience,
            #[cfg(feature = "social-memory-dev")]
            Self::SharedSearch { .. } => ReferenceKind::SharedSearch,
            Self::TranscriptRange(_) => ReferenceKind::TranscriptRange,
            Self::EntityNotes(_) => ReferenceKind::EntityNotes,
        }
    }
}

pub(crate) fn is_framed_entity_token(value: &str) -> bool {
    if let Ok(bytes) = base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(value) {
        bytes.len() >= 2 + NONCE_BYTES + 16 + HMAC_BYTES
            && bytes[0] == TOKEN_VERSION
            && bytes[1] == ReferenceKind::Entity.tag()
    } else {
        false
    }
}

fn is_zero_i64(value: &i64) -> bool {
    *value == 0
}

fn split_day_stream_prefix(path: &str) -> Option<(&str, &str)> {
    let mut parts = path.splitn(3, '/');
    let day = parts.next()?;
    let stream = parts.next()?;
    let rest = parts.next()?;
    (!day.is_empty() && !stream.is_empty() && !rest.is_empty()).then_some((day, stream))
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

fn decode_hex_sha256(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let bytes = hex.as_bytes();
    let mut out = [0_u8; 32];
    for (slot, pair) in out.iter_mut().zip(bytes.chunks_exact(2)) {
        let hi = hex_nibble(pair[0])?;
        let lo = hex_nibble(pair[1])?;
        *slot = (hi << 4) | lo;
    }
    Some(out)
}

fn encode_hex_sha256(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

/// Compact internal wire encoding for `EntryReference` inside the encrypted
/// token payload, keeping large photo/search rosters well within page budgets
/// while preserving exact `EntryReference` field fidelity.
#[derive(Deserialize, Serialize)]
struct CompactEntryWire {
    p: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    d: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    s: Option<String>,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    i: i64,
    r: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    a: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    k: Option<String>,
    /// Base64url-encoded 32-byte SHA-256 `markdown_fingerprint`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    m: Option<String>,
    /// Verbatim fallback when `markdown_fingerprint` is not 64-char lowercase hex.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mf: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    g: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    o: Option<u64>,
}

impl CompactEntryWire {
    fn from_entry(entry: EntryReference) -> Self {
        let prefix_matches = split_day_stream_prefix(&entry.path)
            == Some((entry.day.as_str(), entry.stream.as_str()));
        let (d, s) = if prefix_matches {
            (None, None)
        } else {
            (Some(entry.day), Some(entry.stream))
        };
        let (m, mf) = match entry.markdown_fingerprint {
            Some(fp) => match decode_hex_sha256(&fp) {
                Some(raw) => (
                    Some(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw)),
                    None,
                ),
                None => (None, Some(fp)),
            },
            None => (None, None),
        };
        Self {
            p: entry.path,
            d,
            s,
            i: entry.idx,
            r: entry.row_id,
            a: entry.activity_proof,
            k: entry.record_identity,
            m,
            mf,
            g: entry.source_digest,
            o: entry.byte_offset,
        }
    }

    fn into_entry(self) -> Result<EntryReference, ReferenceError> {
        let (day, stream) = match (self.d, self.s) {
            (Some(day), Some(stream)) => (day, stream),
            (None, None) => {
                let (day, stream) =
                    split_day_stream_prefix(&self.p).ok_or(ReferenceError::NotFound)?;
                (day.to_owned(), stream.to_owned())
            }
            _ => return Err(ReferenceError::NotFound),
        };
        let markdown_fingerprint = match (self.m, self.mf) {
            (Some(b64), None) => {
                let raw = base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(b64)
                    .map_err(|_| ReferenceError::NotFound)?;
                let raw: [u8; 32] = raw.try_into().map_err(|_| ReferenceError::NotFound)?;
                Some(encode_hex_sha256(&raw))
            }
            (None, mf) => mf,
            (Some(_), Some(_)) => return Err(ReferenceError::NotFound),
        };
        Ok(EntryReference {
            day,
            stream,
            path: self.p,
            idx: self.i,
            row_id: self.r,
            activity_proof: self.a,
            record_identity: self.k,
            markdown_fingerprint,
            source_digest: self.g,
            byte_offset: self.o,
        })
    }
}

/// Fixed-prefix injective AEAD AAD binding version, kind, permission
/// generation and connection identity into every minted token.
fn reference_aad(kind: ReferenceKind, connection: &str, generation: u64) -> Vec<u8> {
    let mut aad = Vec::with_capacity(2 + 8 + connection.len());
    aad.push(TOKEN_VERSION);
    aad.push(kind.tag());
    aad.extend_from_slice(&generation.to_le_bytes());
    aad.extend_from_slice(connection.as_bytes());
    aad
}

/// A self-contained reference codec. Its random keys are intentionally never
/// persisted, so a restart invalidates every outstanding token.
pub(crate) struct ReferenceCodec {
    encryption: aead::LessSafeKey,
    mac: hmac::Key,
    random: SystemRandom,
    signing_generation: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReferenceError {
    NotFound,
}

impl ReferenceCodec {
    pub(crate) fn new() -> Result<Self, ReferenceError> {
        let random = SystemRandom::new();
        let mut key = [0_u8; 32];
        random
            .fill(&mut key)
            .map_err(|_| ReferenceError::NotFound)?;
        let mut signing_generation = [0_u8; 8];
        random
            .fill(&mut signing_generation)
            .map_err(|_| ReferenceError::NotFound)?;
        let encryption = aead::LessSafeKey::new(
            aead::UnboundKey::new(&aead::AES_256_GCM, &key)
                .map_err(|_| ReferenceError::NotFound)?,
        );
        Ok(Self {
            encryption,
            mac: hmac::Key::new(hmac::HMAC_SHA256, &key),
            random,
            signing_generation: u64::from_le_bytes(signing_generation),
        })
    }

    pub(crate) fn signing_generation(&self) -> u64 {
        self.signing_generation
    }

    pub(crate) fn mint(
        &self,
        connection: &str,
        generation: u64,
        target: ReferenceTarget,
    ) -> Result<String, ReferenceError> {
        let kind = target.kind();
        let mut ciphertext = match target {
            ReferenceTarget::Entry(entry) => {
                serde_json::to_vec(&CompactEntryWire::from_entry(entry))
            }
            other => serde_json::to_vec(&other),
        }
        .map_err(|_| ReferenceError::NotFound)?;
        let mut nonce = [0_u8; NONCE_BYTES];
        self.random
            .fill(&mut nonce)
            .map_err(|_| ReferenceError::NotFound)?;
        let aad = reference_aad(kind, connection, generation);
        self.encryption
            .seal_in_place_append_tag(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::from(aad.as_slice()),
                &mut ciphertext,
            )
            .map_err(|_| ReferenceError::NotFound)?;
        let mut token = Vec::with_capacity(2 + NONCE_BYTES + ciphertext.len() + HMAC_BYTES);
        token.extend([TOKEN_VERSION, kind.tag()]);
        token.extend(nonce);
        token.extend(ciphertext);
        let tag = hmac::sign(&self.mac, &token);
        token.extend(tag.as_ref());
        Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(token))
    }

    pub(crate) fn resolve(
        &self,
        value: &str,
        expected_kind: ReferenceKind,
        connection: &str,
        generation: u64,
    ) -> Result<ReferenceTarget, ReferenceError> {
        let token = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(value)
            .map_err(|_| ReferenceError::NotFound)?;
        if token.len() <= 2 + NONCE_BYTES + HMAC_BYTES || token[0] != TOKEN_VERSION {
            return Err(ReferenceError::NotFound);
        }
        let Some(kind) = ReferenceKind::from_tag(token[1]) else {
            return Err(ReferenceError::NotFound);
        };
        if kind != expected_kind {
            return Err(ReferenceError::NotFound);
        }
        let signed_len = token.len() - HMAC_BYTES;
        hmac::verify(&self.mac, &token[..signed_len], &token[signed_len..])
            .map_err(|_| ReferenceError::NotFound)?;
        let nonce: [u8; NONCE_BYTES] = token[2..2 + NONCE_BYTES]
            .try_into()
            .map_err(|_| ReferenceError::NotFound)?;
        let mut ciphertext = token[2 + NONCE_BYTES..signed_len].to_vec();
        let aad = reference_aad(kind, connection, generation);
        let plaintext = self
            .encryption
            .open_in_place(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::from(aad.as_slice()),
                &mut ciphertext,
            )
            .map_err(|_| ReferenceError::NotFound)?;
        let target = if expected_kind == ReferenceKind::Entry {
            let wire: CompactEntryWire =
                serde_json::from_slice(plaintext).map_err(|_| ReferenceError::NotFound)?;
            ReferenceTarget::Entry(wire.into_entry()?)
        } else {
            serde_json::from_slice(plaintext).map_err(|_| ReferenceError::NotFound)?
        };
        if target.kind() != expected_kind {
            return Err(ReferenceError::NotFound);
        }
        Ok(target)
    }

    /// A reference `get_transcript` takes: one segment, a body source's span,
    /// or the span of a day's listed segments.
    pub(crate) fn resolve_segment_or_span(
        &self,
        value: &str,
        connection: &str,
        generation: u64,
    ) -> Result<ReferenceTarget, ReferenceError> {
        let token = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(value)
            .map_err(|_| ReferenceError::NotFound)?;
        if token.len() <= 2 + NONCE_BYTES + HMAC_BYTES || token[0] != TOKEN_VERSION {
            return Err(ReferenceError::NotFound);
        }
        let kind = match ReferenceKind::from_tag(token[1]) {
            Some(ReferenceKind::SourceSpan) => ReferenceKind::SourceSpan,
            Some(ReferenceKind::SegmentSpan) => ReferenceKind::SegmentSpan,
            _ => ReferenceKind::Segment,
        };
        self.resolve(value, kind, connection, generation)
    }

    pub(crate) fn resolve_entry_or_activity(
        &self,
        value: &str,
        connection: &str,
        generation: u64,
    ) -> Result<ReferenceTarget, ReferenceError> {
        let token = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(value)
            .map_err(|_| ReferenceError::NotFound)?;
        if token.len() <= 2 + NONCE_BYTES + HMAC_BYTES || token[0] != TOKEN_VERSION {
            return Err(ReferenceError::NotFound);
        }
        let Some(kind) = ReferenceKind::from_tag(token[1]) else {
            return Err(ReferenceError::NotFound);
        };
        #[cfg(feature = "social-memory-dev")]
        if kind == ReferenceKind::SharedExperience {
            return self.resolve(value, kind, connection, generation);
        }
        if kind != ReferenceKind::Entry
            && kind != ReferenceKind::Activity
            && kind != ReferenceKind::LocationDay
            && kind != ReferenceKind::Experience
        {
            return Err(ReferenceError::NotFound);
        }
        self.resolve(value, kind, connection, generation)
    }
}

#[cfg(test)]
mod tests {
    use super::{EntryReference, ReferenceCodec, ReferenceError, ReferenceKind, ReferenceTarget};

    #[test]
    fn references_are_opaque_and_bound_to_connection_generation_and_kind() {
        let codec = ReferenceCodec::new().unwrap();
        let token = codec
            .mint(
                "bearer:a",
                7,
                ReferenceTarget::Entry(EntryReference {
                    day: "20260914".to_owned(),
                    stream: "default".to_owned(),
                    path: "notes/private.md".to_owned(),
                    idx: 2,
                    row_id: 9,
                    activity_proof: None,
                    record_identity: None,
                    markdown_fingerprint: None,
                    source_digest: None,
                    byte_offset: None,
                }),
            )
            .unwrap();
        assert!(!token.contains("notes"));
        assert!(matches!(
            codec.resolve(&token, ReferenceKind::Entry, "bearer:a", 7),
            Ok(ReferenceTarget::Entry(_))
        ));
        assert_eq!(
            codec.resolve(&token, ReferenceKind::Entry, "bearer:b", 7),
            Err(ReferenceError::NotFound)
        );
        assert_eq!(
            codec.resolve("notes/a:b.txt:42", ReferenceKind::Entry, "bearer:a", 7),
            Err(ReferenceError::NotFound)
        );
        let mut tampered = token.into_bytes();
        let last = tampered.len() - 1;
        tampered[last] = if tampered[last] == b'A' { b'B' } else { b'A' };
        assert_eq!(
            codec.resolve(
                std::str::from_utf8(&tampered).unwrap(),
                ReferenceKind::Entry,
                "bearer:a",
                7
            ),
            Err(ReferenceError::NotFound)
        );
    }

    #[test]
    fn reference_kind_tags_roundtrip_1_through_15() {
        for (kind, expected_tag) in [
            (ReferenceKind::Entry, 1),
            (ReferenceKind::Segment, 2),
            (ReferenceKind::Entity, 3),
            (ReferenceKind::Cursor, 4),
            (ReferenceKind::MemoryRecall, 5),
            (ReferenceKind::TranscriptList, 6),
            (ReferenceKind::FacetList, 7),
            (ReferenceKind::EntityList, 8),
            (ReferenceKind::Activity, 9),
            (ReferenceKind::ActivityList, 10),
            (ReferenceKind::SourceSpan, 11),
            (ReferenceKind::SegmentSpan, 12),
            (ReferenceKind::WeekRange, 13),
            (ReferenceKind::LocationDay, 14),
            (ReferenceKind::Experience, 15),
            (ReferenceKind::TranscriptRange, 16),
            #[cfg(feature = "social-memory-dev")]
            (ReferenceKind::SharedExperience, 17),
            #[cfg(feature = "social-memory-dev")]
            (ReferenceKind::SharedSearch, 18),
            (ReferenceKind::EntityNotes, 19),
        ] {
            assert_eq!(kind.tag(), expected_tag);
            assert_eq!(ReferenceKind::from_tag(expected_tag), Some(kind));
        }
        #[cfg(feature = "social-memory-dev")]
        let unknowns = [0, 20, 255];
        #[cfg(not(feature = "social-memory-dev"))]
        let unknowns = [0, 17, 18, 20, 255];
        for unknown in unknowns {
            assert_eq!(ReferenceKind::from_tag(unknown), None);
        }
    }

    #[test]
    fn list_cursors_fail_cross_kind_resolve() {
        let codec = ReferenceCodec::new().unwrap();
        let facet_token = codec
            .mint(
                "bearer:a",
                1,
                ReferenceTarget::FacetList(super::FacetListCursor {
                    last_facet_id: "facet-1".to_owned(),
                }),
            )
            .unwrap();
        assert_eq!(
            codec.resolve(&facet_token, ReferenceKind::EntityList, "bearer:a", 1),
            Err(ReferenceError::NotFound)
        );
        let entity_token = codec
            .mint(
                "bearer:a",
                1,
                ReferenceTarget::EntityList(super::EntityListCursor {
                    facet: None,
                    day_to: None,
                    query: None,
                    include_summary: false,
                    last_facet_id: "facet-1".to_owned(),
                    last_entity_id: "ent-1".to_owned(),
                }),
            )
            .unwrap();
        assert_eq!(
            codec.resolve(&entity_token, ReferenceKind::FacetList, "bearer:a", 1),
            Err(ReferenceError::NotFound)
        );
    }

    #[test]
    fn entity_list_cursor_without_day_to_decodes_as_absent() {
        let cursor: super::EntityListCursor =
            serde_json::from_str(r#"{"last_facet_id":"facet-1","last_entity_id":"ent-1"}"#)
                .expect("legacy entity list cursor");
        assert_eq!(cursor.facet, None);
        assert_eq!(cursor.day_to, None);
        assert_eq!(cursor.query, None);
        assert!(!cursor.include_summary);
        assert_eq!(cursor.last_facet_id, "facet-1");
        assert_eq!(cursor.last_entity_id, "ent-1");
    }

    #[test]
    fn entry_without_activity_proof_decodes_as_absent() {
        let entry: EntryReference = serde_json::from_str(
            r#"{"day":"20260914","stream":"default","path":"notes/private.md","idx":2,"row_id":9}"#,
        )
        .expect("legacy entry");
        assert!(entry.activity_proof.is_none());
        let cursor: super::CursorReference = serde_json::from_str(
            r#"{"query_hash":"abc","categories":[],"scope_ids":[],"whole_journal":true,"day":"20260914","stream":"default","path":"notes/private.md","idx":2,"row_id":9,"content_fingerprint":"def"}"#,
        )
        .expect("legacy cursor");
        assert!(cursor.activity_proof.is_none());
    }

    #[test]
    fn compact_entry_reference_roundtrips_and_stays_short() {
        let codec = ReferenceCodec::new().unwrap();
        let sha256_hex = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let photo_entry = EntryReference {
            day: "20250412".to_owned(),
            stream: "import.photo".to_owned(),
            path: "20250412/import.photo/123456_0/description.md".to_owned(),
            idx: 0,
            row_id: 12_345,
            activity_proof: None,
            record_identity: None,
            markdown_fingerprint: Some(sha256_hex.to_owned()),
            source_digest: None,
            byte_offset: None,
        };
        let token = codec
            .mint(
                "bearer:photo",
                42,
                ReferenceTarget::Entry(photo_entry.clone()),
            )
            .unwrap();
        assert!(
            token.len() <= 260,
            "photo entry reference should stay compact (got {} chars)",
            token.len()
        );
        assert_eq!(
            codec.resolve(&token, ReferenceKind::Entry, "bearer:photo", 42),
            Ok(ReferenceTarget::Entry(photo_entry))
        );
        assert_eq!(
            codec.resolve(&token, ReferenceKind::Entry, "bearer:photo", 43),
            Err(ReferenceError::NotFound)
        );
        assert_eq!(
            codec.resolve(&token, ReferenceKind::Entry, "bearer:other", 42),
            Err(ReferenceError::NotFound)
        );

        let non_prefix_entry = EntryReference {
            day: "20250412".to_owned(),
            stream: "facets".to_owned(),
            path: "facets/work/activities/20250412.jsonl".to_owned(),
            idx: 3,
            row_id: 99,
            activity_proof: Some("proof-digest".to_owned()),
            record_identity: Some("rec-1".to_owned()),
            markdown_fingerprint: Some("non-hex-fingerprint".to_owned()),
            source_digest: Some("src-digest".to_owned()),
            byte_offset: Some(128),
        };
        let token2 = codec
            .mint(
                "bearer:photo",
                42,
                ReferenceTarget::Entry(non_prefix_entry.clone()),
            )
            .unwrap();
        assert_eq!(
            codec.resolve(&token2, ReferenceKind::Entry, "bearer:photo", 42),
            Ok(ReferenceTarget::Entry(non_prefix_entry))
        );
    }
}
