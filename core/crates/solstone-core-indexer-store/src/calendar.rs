// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Calendar notes in the search index, and the listing derived from them.
//!
//! Each note is findable on the day it was stored, like any other segment
//! content: one stored-day row per note, filed under its file. The listing
//! adds, for every event, rows under each day the event happens, built from
//! the latest version received for its identity (`event`, `occurrence`). Those
//! rows are filed under the file that holds that latest note.
//!
//! Every write here happens inside the caller's index transaction, so a newer
//! note replaces the rows filed under an older note's file in one commit. Only
//! the single index writer reaches these functions; producers add work to the
//! indexer's to-do list. The listing is derived from stored notes alone, so a
//! rebuild yields the same listing.
//!
//! Timed events are listed in the journal's time zone as it is when they are
//! indexed. When the zone changes, the next scan lists every calendar file
//! again (`reindex_calendar_if_owner_changed`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use sha2::{Digest, Sha256};

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::{Offset, TimeZone};
use jiff::{SignedDuration, Timestamp};
use rusqlite::{Connection, OptionalExtension, params};
use solstone_core_format::calendar::{
    CalendarNote, OwnerAddresses, When, import_stamp, listed_days, parse_calendar_note,
    read_calendar_notes, render_calendar_note, validate_import_calendar_file,
};
use solstone_core_format::segment::hour_bucket;

use crate::StoreError;
use crate::activity_provenance::{delete_activity_provenance, record_activity_membership};
use crate::chunk_sources::{delete_chunk_source_rowids, record_chunk_source};

pub(crate) const CREATE_CALENDAR_NOTES: &str = "\
CREATE TABLE IF NOT EXISTS calendar_notes(
path TEXT NOT NULL,
line INTEGER NOT NULL,
file_name TEXT NOT NULL,
stream TEXT,
event TEXT NOT NULL,
occurrence TEXT NOT NULL,
changed_at_ms INTEGER NOT NULL,
change_rank INTEGER NOT NULL,
changed_at TEXT NOT NULL,
record TEXT NOT NULL,
import TEXT,
imported_at_ms INTEGER,
PRIMARY KEY(path, line)
)";

/// Add the import columns to a table an earlier version created.
pub(crate) fn ensure_calendar_note_columns(conn: &Connection) -> Result<(), StoreError> {
    let columns = {
        let mut statement = conn.prepare("SELECT name FROM pragma_table_info('calendar_notes')")?;
        statement
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<Result<BTreeSet<_>, _>>()?
    };
    for (column, kind) in [("import", "TEXT"), ("imported_at_ms", "INTEGER")] {
        if !columns.contains(column) {
            conn.execute(
                &format!("ALTER TABLE calendar_notes ADD COLUMN {column} {kind}"),
                [],
            )?;
        }
    }
    Ok(())
}

/// The stream every calendar import writes to.
pub const CALENDAR_IMPORT_STREAM: &str = "import.ics";

/// How far past an import its expansion of a repeating series reaches.
const IMPORT_EXPANSION_DAYS: i64 = 365;
pub(crate) const CREATE_CALENDAR_NOTES_IDENTITY: &str =
    "CREATE INDEX IF NOT EXISTS calendar_notes_identity ON calendar_notes(event, occurrence)";
pub(crate) const CREATE_CALENDAR_NOTES_STREAM: &str =
    "CREATE INDEX IF NOT EXISTS calendar_notes_stream ON calendar_notes(stream)";
/// One row per calendar chunk, keyed by the chunk's row id: which version the
/// hit is and when that version was recorded.
pub(crate) const CREATE_CALENDAR_HITS: &str = "\
CREATE TABLE IF NOT EXISTS calendar_hits(
rowid INTEGER PRIMARY KEY,
path TEXT NOT NULL,
idx INTEGER NOT NULL,
version TEXT NOT NULL CHECK (version IN ('latest', 'recorded')),
event TEXT NOT NULL,
occurrence TEXT NOT NULL,
changed_at TEXT NOT NULL,
continues INTEGER NOT NULL CHECK (continues IN (0, 1))
)";
pub(crate) const CREATE_CALENDAR_HITS_PATH: &str =
    "CREATE INDEX IF NOT EXISTS calendar_hits_path ON calendar_hits(path)";
pub(crate) const CREATE_CALENDAR_HITS_IDENTITY: &str =
    "CREATE INDEX IF NOT EXISTS calendar_hits_identity ON calendar_hits(event, occurrence)";

/// Listing rows take chunk positions above every stored-day row of their file,
/// so each hit has its own position for search paging. A note's listing day
/// `n` sits at `LISTING_IDX_BASE + line * LISTING_IDX_STRIDE + n`.
pub const LISTING_IDX_BASE: i64 = 1_000_000_000;
pub(crate) const LISTING_IDX_STRIDE: i64 = 1_000;

/// New indexes identify the typed source used to write their English excerpts.
pub fn display_stamp(bytes: &[u8]) -> String {
    let digest = Sha256::new()
        .chain_update(b"solstone-calendar-display-v1\0")
        .chain_update(bytes)
        .finalize();
    format!("{digest:x}")
}

fn note_line(idx: i64) -> Option<usize> {
    let line = if idx >= LISTING_IDX_BASE {
        (idx - LISTING_IDX_BASE) / LISTING_IDX_STRIDE
    } else {
        idx
    };
    usize::try_from(line).ok()
}

/// Display text for requested Calendar rows, paired with the indexer's English.
/// Both stored-day and listing rows refer back to the same physical note line.
pub struct IndexedCalendarDisplay(BTreeMap<usize, (String, String)>);

impl IndexedCalendarDisplay {
    pub fn load(
        journal: &Path,
        rel: &str,
        stamp: &str,
        locale: &str,
        indices: impl Iterator<Item = i64>,
    ) -> Option<Self> {
        use solstone_core_format::calendar::{MAX_FILE_BYTES, calendar_note_for_locale};
        use solstone_core_journal_io::{JournalRoot, read_relative_file_bounded};

        let rel = Path::new(rel);
        let relative = Path::new("chronicle").join(rel.strip_prefix("chronicle").unwrap_or(rel));
        let root = JournalRoot::open(journal).ok()?;
        let file = read_relative_file_bounded(&root, &relative, MAX_FILE_BYTES).ok()??;
        if display_stamp(&file.bytes) != stamp {
            return None;
        }
        let source = std::str::from_utf8(&file.bytes).ok()?;
        let requested: BTreeSet<_> = indices.filter_map(note_line).collect();
        let owner = owner_addresses(journal).ok()?;
        let conn = crate::db::open_index_reader(journal).ok()?;
        let mut rows = BTreeMap::new();
        let mut owners = BTreeMap::new();
        for (line, raw) in source
            .lines()
            .enumerate()
            .filter(|(line, _)| requested.contains(line))
        {
            let Ok(note) = parse_calendar_note(raw) else {
                continue;
            };
            if !owners.contains_key(&note.event) {
                owners.insert(
                    note.event.clone(),
                    event_owner(&conn, &owner, &note.event).ok()?,
                );
            }
            let owner = &owners[&note.event];
            rows.insert(
                line,
                (
                    render_calendar_note(&note, owner),
                    calendar_note_for_locale(&note, owner, locale),
                ),
            );
        }
        Some(Self(rows))
    }

    pub fn get(&self, idx: i64, english: &str) -> Option<&str> {
        let (original, localized) = self.0.get(&note_line(idx)?)?;
        (original == english).then_some(localized.as_str())
    }
}

/// The agent every calendar chunk is indexed under.
pub const CALENDAR_AGENT: &str = "calendar";

pub(crate) type Identity = (String, String);

/// Index one calendar file's notes as stored-day rows, returning the
/// identities it holds. The caller relists them in the same transaction.
///
/// Calendar notes are read only from calendar streams; a calendar-named file
/// anywhere else adds nothing.
pub(crate) fn index_calendar_file(
    conn: &Connection,
    journal: &Path,
    rel: &str,
    text: &str,
    day: &str,
    stream: Option<&str>,
    bucket: &str,
) -> Result<
    (
        BTreeSet<Identity>,
        Vec<solstone_core_cli_copy::MessageDetail>,
    ),
    StoreError,
> {
    let mut identities = BTreeSet::new();
    if stream == Some(CALENDAR_IMPORT_STREAM) {
        return index_imported_calendar_file(conn, rel, text);
    }
    let Some(stream) =
        stream.filter(|stream| solstone_core_segment::is_calendar_stream(journal, stream))
    else {
        return Ok((
            identities,
            vec![solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.calendar.source",
                [("rel", &(rel))],
            )],
        ));
    };
    let file_name = rel.rsplit('/').next().unwrap_or(rel);
    let owner = owner_addresses(journal)?;
    let (notes, warnings) = read_calendar_notes(text);
    for (line, note) in notes {
        let line = line as i64;
        let rowid = insert_chunk(
            conn,
            &render_calendar_note(&note, &owner),
            rel,
            day,
            stream,
            line,
            bucket,
        )?;
        record_hit(conn, rowid, rel, line, "recorded", &note, false)?;
        conn.execute(
            "INSERT INTO calendar_notes(path, line, file_name, stream, event, occurrence, changed_at_ms, change_rank, changed_at, record) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                rel,
                line,
                file_name,
                stream,
                note.event,
                note.occurrence,
                note.changed_at_ms(),
                note.change.rank(),
                note.changed_at_text(),
                serde_json::Value::Object(note.record.clone()).to_string(),
            ],
        )?;
        identities.insert((note.event.clone(), note.occurrence.clone()));
    }
    Ok((identities, warnings))
}

/// The imports whose surviving lines hold one event, newest first by upload
/// time with the import id breaking ties, each with what it covers.
///
/// Each import defines the event across what it covers, for itself and every
/// older import: an import's line counts only where no newer import covers
/// its date.
struct EventImports {
    newest_first: Vec<ImportCover>,
}

/// What one import covers of an event.
struct ImportCover {
    import: String,
    /// It holds a line for the event as a single, non-repeating event.
    single: bool,
    /// The earliest and latest instants it covers, for a series: its earliest
    /// and latest written occurrences. When it expanded the series' rule, it
    /// covers up to a year past the import, as far as an import expands one,
    /// even when its last written occurrence is earlier.
    span: Option<(DateTime, DateTime)>,
}

impl ImportCover {
    fn covers(&self, occurrence: &str) -> bool {
        if occurrence.is_empty() {
            return self.single;
        }
        match (self.span, occurrence_instant(occurrence)) {
            (Some((first, last)), Some(at)) => first <= at && at <= last,
            _ => false,
        }
    }
}

impl EventImports {
    /// Whether a line from `import` for `occurrence` still counts. Lines that
    /// did not come from an import always count; an import's count unless a
    /// newer import covers their date.
    fn admits(&self, import: Option<&str>, occurrence: &str) -> bool {
        let Some(import) = import else {
            return true;
        };
        self.newest_first
            .iter()
            .take_while(|cover| cover.import != import)
            .all(|cover| !cover.covers(occurrence))
    }
}

fn event_imports(conn: &Connection, event: &str) -> Result<EventImports, StoreError> {
    let rows = {
        let mut statement = conn.prepare_cached(
            "SELECT import, imported_at_ms, occurrence, json_extract(record, '$.expanded') IS 1 \
             FROM calendar_notes WHERE event=? AND import IS NOT NULL",
        )?;
        statement
            .query_map([event], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            })?
            .collect::<Result<Vec<_>, _>>()?
    };
    // Per import: its upload time, whether it expanded a rule, and its dates.
    let mut imports: BTreeMap<String, (i64, bool, Vec<String>)> = BTreeMap::new();
    for (import, imported_at_ms, occurrence, expanded) in rows {
        let entry = imports
            .entry(import)
            .or_insert_with(|| (imported_at_ms, false, Vec::new()));
        entry.0 = entry.0.max(imported_at_ms);
        entry.1 |= expanded;
        entry.2.push(occurrence);
    }
    let mut newest_first = imports
        .into_iter()
        .map(|(import, (imported_at_ms, expanded, occurrences))| {
            let single = occurrences.iter().any(String::is_empty);
            let instants = occurrences
                .iter()
                .filter_map(|occurrence| occurrence_instant(occurrence))
                .collect::<Vec<_>>();
            let span = match (instants.iter().min(), instants.iter().max()) {
                (Some(&first), Some(&last)) => {
                    let expanded_to = Timestamp::from_millisecond(imported_at_ms)
                        .ok()
                        .and_then(|at| {
                            at.checked_add(SignedDuration::from_hours(24 * IMPORT_EXPANSION_DAYS))
                                .ok()
                        })
                        .map(|at| Offset::UTC.to_datetime(at));
                    let end = expanded_to
                        .filter(|_| expanded)
                        .map_or(last, |end| end.max(last));
                    Some((first, end))
                }
                _ => None,
            };
            (
                imported_at_ms,
                ImportCover {
                    import,
                    single,
                    span,
                },
            )
        })
        .collect::<Vec<_>>();
    newest_first.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| right.1.import.cmp(&left.1.import))
    });
    Ok(EventImports {
        newest_first: newest_first.into_iter().map(|(_, cover)| cover).collect(),
    })
}

/// A normalized occurrence as a point in time: the UTC instant of a zoned
/// start, the wall clock of a floating one, and the start of an all-day date.
fn occurrence_instant(occurrence: &str) -> Option<DateTime> {
    if let Some(utc) = occurrence.strip_suffix('Z') {
        return DateTime::strptime("%Y-%m-%dT%H:%M:%S%.f", utc).ok();
    }
    DateTime::strptime("%Y-%m-%dT%H:%M:%S%.f", occurrence)
        .ok()
        .or_else(|| {
            Date::strptime("%Y-%m-%d", occurrence)
                .ok()
                .map(|date| date.to_datetime(Time::midnight()))
        })
}

/// Index a calendar file an import wrote beside a window's transcript. Its
/// notes join the listing only: the transcript stays the record of the day
/// the event was placed on. A file that fails the contract, checked against
/// its segment's own span, is skipped and reported.
fn index_imported_calendar_file(
    conn: &Connection,
    rel: &str,
    text: &str,
) -> Result<
    (
        BTreeSet<Identity>,
        Vec<solstone_core_cli_copy::MessageDetail>,
    ),
    StoreError,
> {
    let parts = rel
        .strip_prefix("chronicle/")
        .unwrap_or(rel)
        .split('/')
        .collect::<Vec<_>>();
    let [day, _, segment, file_name] = parts.as_slice() else {
        return Ok((
            BTreeSet::new(),
            vec![solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.journal.indexer.calendar.segment",
                [("rel", &(rel))],
            )],
        ));
    };
    let notes = match validate_import_calendar_file(file_name, text.as_bytes(), day, segment) {
        Ok(notes) => notes,
        Err(error) => {
            return Ok((
                BTreeSet::new(),
                vec![error.into_detail().context_slot(
                    "journal.cli.journal.indexer.calendar.import",
                    "error",
                    [("rel", &rel)],
                )],
            ));
        }
    };
    let mut events = BTreeSet::new();
    for (line, note) in notes.iter().enumerate() {
        let (import, imported_at) =
            import_stamp(&note.record).expect("validated import lines carry their import");
        conn.execute(
            "INSERT INTO calendar_notes(path, line, file_name, stream, event, occurrence, changed_at_ms, change_rank, changed_at, record, import, imported_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                rel,
                line as i64,
                file_name,
                CALENDAR_IMPORT_STREAM,
                note.event,
                note.occurrence,
                note.changed_at_ms(),
                note.change.rank(),
                note.changed_at_text(),
                serde_json::Value::Object(note.record.clone()).to_string(),
                import,
                imported_at.timestamp().as_millisecond(),
            ],
        )?;
        events.insert(note.event.clone());
    }
    Ok((identities_of_events(conn, &events)?, Vec::new()))
}

/// Every identity of these events the index holds a note or a listing for.
/// Which import's lines count for one date of a series depends on the
/// series' other dates, so an import's change relists them all.
fn identities_of_events(
    conn: &Connection,
    events: &BTreeSet<String>,
) -> Result<BTreeSet<Identity>, StoreError> {
    let mut identities = BTreeSet::new();
    let mut statement = conn.prepare_cached(
        "SELECT event, occurrence FROM calendar_notes WHERE event=? \
         UNION SELECT event, occurrence FROM calendar_hits WHERE event=? AND version='latest'",
    )?;
    for event in events {
        let rows = statement.query_map(params![event, event], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            identities.insert(row?);
        }
    }
    Ok(identities)
}

fn insert_chunk(
    conn: &Connection,
    content: &str,
    path: &str,
    day: &str,
    stream: &str,
    idx: i64,
    bucket: &str,
) -> Result<i64, StoreError> {
    conn.execute(
        "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?, ?, ?, '', ?, ?, ?, ?)",
        params![content, path, day, CALENDAR_AGENT, stream, idx, bucket],
    )?;
    let rowid = conn.last_insert_rowid();
    record_activity_membership(conn, rowid, false)?;
    record_chunk_source(conn, Some(rowid), Some(path), Some(stream))?;
    crate::word_search::project_new_chunk(conn, rowid, content)?;
    Ok(rowid)
}

fn record_hit(
    conn: &Connection,
    rowid: i64,
    path: &str,
    idx: i64,
    version: &str,
    note: &CalendarNote,
    continues: bool,
) -> Result<(), StoreError> {
    conn.execute(
        "INSERT OR REPLACE INTO calendar_hits(rowid, path, idx, version, event, occurrence, changed_at, continues) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        params![
            rowid,
            path,
            idx,
            version,
            note.event,
            note.occurrence,
            note.changed_at_text(),
            i64::from(continues),
        ],
    )?;
    Ok(())
}

/// Delete chunks by row id, with everything keyed to them.
fn delete_chunk_rows(conn: &Connection, rows: &[(i64, String)]) -> Result<(), StoreError> {
    let mut delete = conn.prepare_cached("DELETE FROM chunks WHERE rowid=? AND path=?")?;
    for (rowid, path) in rows {
        delete.execute(params![rowid, path])?;
    }
    let rowids = rows.iter().map(|(rowid, _)| *rowid).collect::<Vec<_>>();
    delete_activity_provenance(conn, &rowids)?;
    delete_chunk_source_rowids(conn, &rowids)?;
    let mut forget = conn.prepare_cached("DELETE FROM calendar_hits WHERE rowid=?")?;
    for rowid in &rowids {
        forget.execute([rowid])?;
    }
    Ok(())
}

/// Remove everything filed under one calendar file: its stored-day rows, any
/// listing rows it held, and its notes. Returns the identities it had notes
/// for, which the caller relists.
pub(crate) fn forget_calendar_path(
    conn: &Connection,
    rel: &str,
) -> Result<BTreeSet<Identity>, StoreError> {
    let identities = {
        let mut statement = conn
            .prepare_cached("SELECT DISTINCT event, occurrence FROM calendar_notes WHERE path=?")?;
        statement
            .query_map([rel], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<BTreeSet<Identity>, _>>()?
    };
    let rows = {
        let mut statement =
            conn.prepare_cached("SELECT rowid, path FROM calendar_hits WHERE path=?")?;
        statement
            .query_map([rel], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<(i64, String)>, _>>()?
    };
    let imported_events = {
        let mut statement = conn.prepare_cached(
            "SELECT DISTINCT event FROM calendar_notes WHERE path=? AND import IS NOT NULL",
        )?;
        statement
            .query_map([rel], |row| row.get(0))?
            .collect::<Result<BTreeSet<String>, _>>()?
    };
    delete_chunk_rows(conn, &rows)?;
    conn.execute("DELETE FROM calendar_notes WHERE path=?", [rel])?;
    let mut identities = identities;
    identities.extend(identities_of_events(conn, &imported_events)?);
    Ok(identities)
}

/// Every calendar file with notes in one stream.
pub(crate) fn calendar_paths_in_stream(
    conn: &Connection,
    stream: &str,
) -> Result<Vec<String>, StoreError> {
    let mut statement =
        conn.prepare("SELECT DISTINCT path FROM calendar_notes WHERE stream=? ORDER BY path")?;
    Ok(statement
        .query_map([stream], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?)
}

/// The journal zone timed events are listed in: the configured zone, or the
/// journal's usual fallback when none is configured. Only a settings file
/// that cannot be read is an error.
pub(crate) fn listing_zone(journal: &Path) -> Result<TimeZone, StoreError> {
    Ok(solstone_core_indexer::edges::owner_timezone_for_journal(
        journal,
    )?)
}

/// The owner's own addresses, from `identity.email_addresses` in the journal
/// settings. None are set when the settings file is absent; only a settings
/// file that cannot be read is an error.
pub(crate) fn owner_addresses(journal: &Path) -> Result<OwnerAddresses, StoreError> {
    solstone_core_entity::journal_identity_emails(journal)
        .map(OwnerAddresses::new)
        .map_err(|error| {
            StoreError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                error.diagnostic(),
            ))
        })
}

/// The owner on one event's invites: their own addresses, plus the names that
/// carried one of them on any note stored for the event, in any occurrence, so
/// an occurrence first sent after the owner answered still finds them.
pub(crate) fn event_owner(
    conn: &Connection,
    owner: &OwnerAddresses,
    event: &str,
) -> Result<OwnerAddresses, StoreError> {
    let records = conn
        .prepare_cached("SELECT record FROM calendar_notes WHERE event=?")?
        .query_map(params![event], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let records = records
        .iter()
        .filter_map(|record| {
            serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(record).ok()
        })
        .collect::<Vec<_>>();
    Ok(owner.carried_from(&records))
}

/// The owner on each note's invites as search has them. Without a search
/// index, or when it cannot be read, the owner's addresses alone.
pub fn note_owners(
    journal: &Path,
    owner: &OwnerAddresses,
    notes: &[CalendarNote],
) -> Vec<OwnerAddresses> {
    let conn = crate::db::db_path(journal)
        .is_file()
        .then(|| crate::db::open_index_reader(journal).ok())
        .flatten();
    notes
        .iter()
        .map(|note| {
            conn.as_ref()
                .and_then(|conn| event_owner(conn, owner, &note.event).ok())
                .unwrap_or_else(|| owner.clone())
        })
        .collect()
}

/// Rewrite the stored-day text of an identity's notes where who is the owner
/// has changed since it was written, keeping each row's id.
fn refresh_recorded(
    conn: &Connection,
    (event, occurrence): &Identity,
    owner: &OwnerAddresses,
) -> Result<(), StoreError> {
    let rows = conn
        .prepare_cached(
            "SELECT h.rowid, c.content, n.record FROM calendar_hits h \
             JOIN chunks c ON c.rowid=h.rowid AND c.path=h.path \
             JOIN calendar_notes n ON n.path=h.path AND n.line=h.idx \
             WHERE h.version='recorded' AND h.event=? AND h.occurrence=?",
        )?
        .query_map(params![event, occurrence], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut update = conn.prepare_cached("UPDATE chunks SET content=? WHERE rowid=?")?;
    for (rowid, content, record) in rows {
        let Ok(note) = parse_calendar_note(&record) else {
            continue;
        };
        let text = render_calendar_note(&note, owner);
        if text != content {
            update.execute(params![text, rowid])?;
            crate::word_search::project_new_chunk(conn, rowid, &text)?;
        }
    }
    Ok(())
}

/// The `index_meta` key holding the owner's addresses calendar text was
/// written with, and the zone timed events were listed in.
const OWNER_ADDRESSES_META: &str = "calendar_owner_addresses";

/// Which rule for finding the owner the calendar text was written with,
/// kept with the addresses. Changing it redoes every calendar file once.
/// 2: a name that carried the owner's address on the same event.
const OWNER_RULE: &str = "2";

/// Which attendee is "you" in calendar text, and who is left off an event's
/// people, follows the owner's addresses; the days timed events are listed on
/// follow the owner's zone. When either or the rule differ from the ones the
/// index was written with, or the index predates this mark, every calendar
/// file is left for this scan to index again, and the mark moves on. An
/// unreadable settings file leaves everything as it is.
pub(crate) fn reindex_calendar_if_owner_changed(
    conn: &Connection,
    journal: &Path,
) -> Result<bool, StoreError> {
    let (Ok(owner), Ok(zone)) = (owner_addresses(journal), listing_zone(journal)) else {
        return Ok(false);
    };
    let stamp = format!(
        "{OWNER_RULE}\n{}\nzone:{}",
        owner.stamp(),
        zone.iana_name().unwrap_or_default()
    );
    let written: Option<String> = conn
        .query_row(
            "SELECT value FROM index_meta WHERE key=?",
            [OWNER_ADDRESSES_META],
            |row| row.get(0),
        )
        .optional()?;
    if written.as_deref() == Some(stamp.as_str()) {
        return Ok(false);
    }
    conn.execute(
        "UPDATE files SET mtime=-1 WHERE path IN (SELECT DISTINCT path FROM calendar_notes)",
        [],
    )?;
    conn.execute(
        "REPLACE INTO index_meta(key, value) VALUES (?, ?)",
        params![OWNER_ADDRESSES_META, stamp],
    )?;
    Ok(true)
}

/// What a relist leaves for its caller.
#[derive(Debug, Default)]
pub(crate) struct Relisted {
    pub(crate) warnings: Vec<solstone_core_cli_copy::MessageDetail>,
    /// Files whose latest note could not be listed yet. The caller marks them
    /// for the next scan after its own `files` writes, so nothing overwrites
    /// the mark.
    pub(crate) reindex: BTreeSet<String>,
}

impl Relisted {
    /// Mark each file left for the next scan to index again.
    pub(crate) fn mark_for_reindex(&self, conn: &Connection) -> Result<(), StoreError> {
        for path in &self.reindex {
            conn.execute("UPDATE files SET mtime=-1 WHERE path=?", [path])?;
        }
        Ok(())
    }
}

/// One listing row an identity should have: position, day and bucket.
type WantedRow = (i64, String, String);

/// Rebuild the listing rows of each identity from its latest surviving note.
///
/// The latest note wins by `changed_at` as an instant; equal instants break
/// removed over changed over added, then by file name. A removal, or no
/// surviving note, lists nothing. Rows already listed from the winning note
/// stay as they are, keeping their row ids. The new rows are worked out before
/// anything is removed: when a timed event cannot be listed because the
/// settings file is unreadable, the rows it has keep standing, its file is
/// left for the next scan to index again, and a warning says so.
pub(crate) fn relist(
    conn: &Connection,
    journal: &Path,
    identities: &BTreeSet<Identity>,
) -> Result<Relisted, StoreError> {
    // Who is the owner is worked out across an event's occurrences, so every
    // occurrence of an event a change touched is relisted with it.
    let events = identities
        .iter()
        .map(|(event, _)| event.clone())
        .collect::<BTreeSet<_>>();
    let mut identities = identities.clone();
    identities.extend(identities_of_events(conn, &events)?);
    let identities = &identities;
    let mut event_owners: BTreeMap<String, OwnerAddresses> = BTreeMap::new();
    let mut relisted = Relisted::default();
    let mut zone: Option<Result<TimeZone, solstone_core_cli_copy::MessageDetail>> = None;
    let mut owner_read: Option<Result<OwnerAddresses, solstone_core_cli_copy::MessageDetail>> =
        None;
    let mut event_covers: BTreeMap<String, EventImports> = BTreeMap::new();
    for identity in identities {
        let (event, occurrence) = identity;
        if !event_covers.contains_key(event) {
            event_covers.insert(event.clone(), event_imports(conn, event)?);
        }
        let covers = &event_covers[event];
        let winner: Option<(String, i64, String, Option<String>)> = {
            let mut statement = conn.prepare_cached(
                "SELECT path, line, record, stream, import FROM calendar_notes WHERE event=? AND occurrence=? \
                 ORDER BY changed_at_ms DESC, change_rank DESC, file_name DESC, path DESC, line DESC",
            )?;
            let mut rows = statement.query(params![event, occurrence])?;
            let mut winner = None;
            while let Some(row) = rows.next()? {
                let import: Option<String> = row.get(4)?;
                if !covers.admits(import.as_deref(), occurrence) {
                    continue;
                }
                winner = Some((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?));
                break;
            }
            winner
        };
        // The rows the winner should have, worked out before any change.
        let mut wanted: Option<(String, String, CalendarNote, Vec<WantedRow>, bool)> = None;
        // Who is "you" in the text needs the settings file too: unreadable,
        // the rows stand and the file waits for the next scan, as for the zone.
        let (owner, owner_known) = match (
            &winner,
            &*owner_read.get_or_insert_with(|| {
                owner_addresses(journal).map_err(|error| error.diagnostic())
            }),
        ) {
            (_, Ok(owner)) => (owner, true),
            (Some((path, ..)), Err(error)) => {
                relisted.warnings.push(error.clone().context_slot(
                    "journal.cli.journal.indexer.calendar.settings",
                    "error",
                    [("path", &path)],
                ));
                relisted.reindex.insert(path.clone());
                continue;
            }
            (None, Err(_)) => (&OwnerAddresses::NONE, false),
        };
        // A name that carried the owner's address on any note of this event
        // is the owner where a later note lost the address.
        let owner = if owner_known {
            let owner = match event_owners.get(event) {
                Some(owner) => owner.clone(),
                None => {
                    let carried = event_owner(conn, owner, event)?;
                    event_owners.insert(event.clone(), carried.clone());
                    carried
                }
            };
            refresh_recorded(conn, identity, &owner)?;
            owner
        } else {
            owner.clone()
        };
        if let Some((path, line, record, stream)) = winner {
            match solstone_core_format::calendar::parse_calendar_note_detail(&record) {
                Err(reason) => relisted.warnings.push(reason.context_slot(
                    "journal.cli.journal.indexer.calendar.unlisted",
                    "reason",
                    [("path", &path)],
                )),
                Ok(note) => {
                    if let Some(schedule) = &note.schedule {
                        let listing = if matches!(schedule.start, When::Date(_)) {
                            Some(listed_days(schedule, &TimeZone::UTC))
                        } else {
                            match zone.get_or_insert_with(|| {
                                listing_zone(journal).map_err(|error| error.diagnostic())
                            }) {
                                Ok(zone) => Some(listed_days(schedule, zone)),
                                Err(error) => {
                                    relisted.warnings.push(error.clone().context_slot(
                                        "journal.cli.journal.indexer.calendar.settings",
                                        "error",
                                        [("path", &path)],
                                    ));
                                    relisted.reindex.insert(path.clone());
                                    None
                                }
                            }
                        };
                        let Some(listing) = listing else {
                            // Leave whatever is listed now in place.
                            continue;
                        };
                        let rows = listing
                            .days
                            .iter()
                            .enumerate()
                            .map(|(offset, day)| {
                                let bucket = match listing.start_hour {
                                    Some(hour) if offset == 0 => hour_bucket(hour),
                                    _ => "",
                                };
                                (
                                    LISTING_IDX_BASE + line * LISTING_IDX_STRIDE + offset as i64,
                                    solstone_core_time::day_key(*day),
                                    bucket.to_owned(),
                                )
                            })
                            .collect();
                        wanted = Some((
                            path,
                            stream.unwrap_or_default(),
                            note,
                            rows,
                            listing.continues,
                        ));
                    }
                }
            }
        }
        let listed = {
            let mut statement = conn.prepare_cached(
                "SELECT h.rowid, h.path, h.idx, c.day, c.time_bucket, c.content FROM calendar_hits h \
                 LEFT JOIN chunks c ON c.rowid=h.rowid AND c.path=h.path \
                 WHERE h.version='latest' AND h.event=? AND h.occurrence=?",
            )?;
            statement
                .query_map(params![event, occurrence], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, i64>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, Option<String>>(5)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?
        };
        let content = wanted
            .as_ref()
            .map(|(_, _, note, _, _)| render_calendar_note(note, &owner));
        // Rows the winning note already owns keep their ids; only text that
        // changed is rewritten.
        if let (Some((path, _, _, rows, _)), Some(content)) = (&wanted, &content) {
            let current = listed
                .iter()
                .filter(|row| &row.1 == path)
                .map(|row| {
                    (
                        row.2,
                        row.3.clone().unwrap_or_default(),
                        row.4.clone().unwrap_or_default(),
                    )
                })
                .collect::<BTreeSet<_>>();
            if listed.len() == rows.len() && current == rows.iter().cloned().collect() {
                let mut update =
                    conn.prepare_cached("UPDATE chunks SET content=? WHERE rowid=?")?;
                for row in listed.iter().filter(|row| row.5.as_ref() != Some(content)) {
                    update.execute(params![content, row.0])?;
                    crate::word_search::project_new_chunk(conn, row.0, content)?;
                }
                continue;
            }
        }
        if listed.is_empty() && wanted.is_none() {
            continue;
        }
        let stale = listed
            .iter()
            .map(|row| (row.0, row.1.clone()))
            .collect::<Vec<_>>();
        delete_chunk_rows(conn, &stale)?;
        interruption_point()?;
        let (Some((path, stream, note, rows, continues)), Some(content)) = (wanted, content) else {
            continue;
        };
        for (idx, day, bucket) in rows {
            let rowid = insert_chunk(conn, &content, &path, &day, &stream, idx, &bucket)?;
            record_hit(conn, rowid, &path, idx, "latest", &note, continues)?;
        }
    }
    crate::calendar_schedule::relink_people(conn, journal, identities)?;
    Ok(relisted)
}

#[cfg(test)]
thread_local! {
    static INTERRUPT_AFTER_FIRST_WRITE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Run `body` with a relist interrupted after its first write, before the
/// transaction can commit.
#[cfg(test)]
pub(crate) fn interrupted_after_first_write<T>(body: impl FnOnce() -> T) -> T {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            INTERRUPT_AFTER_FIRST_WRITE.with(|flag| flag.set(false));
        }
    }
    INTERRUPT_AFTER_FIRST_WRITE.with(|flag| flag.set(true));
    let _reset = Reset;
    body()
}

fn interruption_point() -> Result<(), StoreError> {
    #[cfg(test)]
    if INTERRUPT_AFTER_FIRST_WRITE.with(std::cell::Cell::get) {
        return Err(StoreError::Io(std::io::Error::other(
            "index write interrupted",
        )));
    }
    Ok(())
}

#[cfg(test)]
#[path = "calendar_tests.rs"]
mod tests;
