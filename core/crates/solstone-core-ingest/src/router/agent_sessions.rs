// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The source lock serializes receipts across devices. Only the filtered wire
//! type is accepted. Neither the envelope nor the input file is a transcript.
use super::*;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use solstone_core_import::{
    ManifestWriteRequest, SourceHash, allocate_import_id, validate_timestamp, write_manifest,
};

#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Batch {
    v: u8,
    source: String,
    import: Option<String>,
    turns: Vec<Turn>,
}
#[derive(Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    id: String,
    thread: String,
    ms: i64,
    input: String,
    reply: Option<String>,
}

pub(super) fn handles(source: &str) -> bool {
    matches!(source, "claude_code" | "codex")
}
fn key(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}
pub(super) fn validate(
    source: &str,
    day: &str,
    segment: &str,
    files: &[IncomingFile],
) -> Result<(), (ReasonCode, String)> {
    let invalid = || {
        (
            ReasonCode::EnvelopeInvalid,
            "invalid agent session batch".to_owned(),
        )
    };
    if !handles(source) {
        return if files.iter().any(|f| {
            f.submitted.starts_with("agent_") && f.submitted.ends_with(".json")
                || matches!(
                    f.submitted.as_str(),
                    "codex_transcript.jsonl" | "claude_code_transcript.jsonl"
                )
        }) {
            Err(invalid())
        } else {
            Ok(())
        };
    }
    if !segment.ends_with("_300")
        || validate_timestamp(&format!("{day}_{}", &segment[..6])).is_err()
    {
        return Err(invalid());
    }
    let [f] = files else { return Err(invalid()) };
    if f.submitted != format!("agent_{day}-{segment}-{:x}.json", Sha256::digest(&f.bytes)) {
        return Err(invalid());
    }
    let b: Batch = serde_json::from_slice(&f.bytes).map_err(|_| invalid())?;
    let mut ids = HashSet::new();
    if b.v != 1
        || b.source != source
        || b.import.as_ref().is_some_and(|k| !key(k))
        || !(1..=100).contains(&b.turns.len())
        || b.turns.iter().any(|t| {
            !key(&t.id)
                || !key(&t.thread)
                || !ids.insert(&t.id)
                || (t.input.trim().is_empty()
                    && (!t.input.is_empty()
                        || t.reply.as_deref().is_none_or(|r| r.trim().is_empty())))
                || t.ms < 0
                || t.ms > now_ms() + 86_400_000
        })
    {
        return Err(invalid());
    }
    Ok(())
}

type ResultOf<T> = Result<T, Box<dyn std::error::Error>>;
fn render(batch: &Batch, import_id: Option<&str>, root: &Path) -> ResultOf<Vec<u8>> {
    let time = |t: &Turn| jiff::Timestamp::from_millisecond(t.ms).map(|ts| ts.to_string());
    let mut header = json!({"source":batch.source,"first_sent_at":time(&batch.turns[0])?,
        "last_sent_at":time(batch.turns.last().ok_or("empty")?)?});
    if let Some(id) = import_id {
        header["imported"] = json!({"id":id,"source":batch.source});
    }
    let mut out = serde_json::to_vec(&header)?;
    out.push(b'\n');
    for t in &batch.turns {
        let at = time(t)?;
        let clock = jiff::Timestamp::from_millisecond(t.ms)?
            .to_zoned_datetime(solstone_core_journal_config::owner_zone(root))
            .strftime("%H:%M:%S")
            .to_string();
        // A session's last reply has no prompt after it and arrives alone,
        // at its own time.
        let alone = t.input.is_empty();
        let prompt = (!alone).then_some(&t.input);
        for (owner, text) in [(false, t.reply.as_ref()), (true, prompt)] {
            let Some(text) = text else { continue };
            let speaker = if owner { "You" } else { "Assistant" };
            let timed = owner || alone;
            let mut row = json!({"start":if timed {json!(clock)}else{Value::Null},
                "text":text,"speaker":speaker,"is_owner":owner,"source":batch.source,
                "conversation_id":t.thread,"message_id":format!("{}-{speaker}",t.id),
                "source_ms":t.ms});
            // Context is attached to the prompt. The answer's own send time is unknown.
            if timed {
                row["sent_at"] = json!(at)
            } else {
                row["sent_at"] = Value::Null;
            }
            serde_json::to_writer(&mut out, &row)?;
            out.push(b'\n');
        }
    }
    Ok(out)
}

pub(super) fn receive(state: &IngestState, cid: &str, envelope: Envelope) -> IngestCompletion {
    save(state, cid, envelope).unwrap_or_else(|error| {
        log::warn!("agent session receipt failed: {error}");
        let code = ReasonCode::JournalWriteFailed;
        IngestCompletion::rejected(
            code,
            outcome_error(
                "retryable",
                code,
                StatusCode::SERVICE_UNAVAILABLE,
                "cannot record agent session",
            ),
        )
    })
}

fn save(state: &IngestState, cid: &str, mut envelope: Envelope) -> ResultOf<IngestCompletion> {
    let root = &state.journal_root;
    let mut batch: Batch = serde_json::from_slice(&envelope.files[0].bytes)?;
    let dir = root.join("config/agent-sessions");
    solstone_core_journal_io::create_directory_with_mode(&dir, 0o700)?;
    let mut db = Connection::open(dir.join(format!("{}.sqlite3", batch.source)))?;
    db.execute_batch("PRAGMA secure_delete=ON;
        CREATE TABLE IF NOT EXISTS pending(singleton INTEGER PRIMARY KEY CHECK(singleton=1),cid TEXT,day TEXT,segment TEXT,batch BLOB,job TEXT,rendered BLOB);
        CREATE TABLE IF NOT EXISTS received(id TEXT PRIMARY KEY);
        CREATE TABLE IF NOT EXISTS jobs(job TEXT PRIMARY KEY, stamp TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS members(path TEXT PRIMARY KEY, job TEXT NOT NULL, entries INTEGER NOT NULL);")?;
    // Finish the one in-flight write under its original device binding before
    // filtering any overlapping delivery. No new batch can pass it, even
    // across a restart. Its filtered body is erased with the receipt commit.
    let interrupted: Option<(String, String, String, Vec<u8>)> = db
        .query_row("SELECT cid,day,segment,batch FROM pending", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .optional()?;
    if let Some((old, day, segment, bytes)) = interrupted {
        let retry = Envelope {
            day,
            segment,
            source: batch.source.clone(),
            meta: Map::new(),
            files: Vec::new(),
            note_changes: None,
            screenshot: None,
            folder: None,
            photo: None,
            calendar: None,
        };
        let recovered = apply(state, &old, retry, serde_json::from_slice(&bytes)?, &mut db)?;
        if !matches!(recovered.activity, IngestActivity::Accepted(_)) {
            return Err("cannot complete pending receipt".into());
        }
    }
    let mut fresh = Vec::new();
    {
        let mut seen = db.prepare("SELECT 1 FROM received WHERE id=?1")?;
        for t in batch.turns {
            if !seen.exists([&t.id])? {
                fresh.push(t)
            }
        }
    }
    if fresh.is_empty() {
        let body = json!({"status":"duplicate","existing_segment":envelope.segment,"file_descriptors":[],"meta":envelope.meta});
        return Ok(IngestCompletion::accepted(
            envelope.day,
            envelope.segment,
            Json(body).into_response(),
        ));
    }
    batch.turns = fresh;
    batch.turns.sort_by_key(|t| t.ms);
    // Reserve an unused window before the write. A removed window still
    // belongs to its previous batch, including while that batch is in Trash.
    let stream = bind_ingest_stream(
        root,
        &envelope.day,
        &envelope.segment,
        cid,
        &batch.source,
        &StreamHints {
            kind: Some(stream_kind(&batch.source)),
            host: None,
            platform: None,
        },
    )
    .map_err(|_| "cannot bind coding source")?
    .stream;
    let mut selected = None;
    for candidate in solstone_core_ingest_resolve::segment_key_candidates(&envelope.segment)? {
        let relative = format!(
            "{}/{stream}/{candidate}/{}_transcript.jsonl",
            envelope.day, batch.source
        );
        if !root
            .join("chronicle")
            .join(&envelope.day)
            .join(&stream)
            .join(&candidate)
            .try_exists()?
            && !db
                .prepare("SELECT 1 FROM members WHERE path=?1")?
                .exists([&relative])?
        {
            selected = Some(candidate);
            break;
        }
    }
    envelope.segment = selected.ok_or("coding window full")?;
    db.execute(
        "INSERT INTO pending VALUES(1,?1,?2,?3,?4,?5,NULL)",
        params![
            cid,
            envelope.day,
            envelope.segment,
            serde_json::to_vec(&batch)?,
            batch.import
        ],
    )?;
    apply(state, cid, envelope, batch, &mut db)
}

fn apply(
    state: &IngestState,
    cid: &str,
    mut envelope: Envelope,
    batch: Batch,
    db: &mut Connection,
) -> ResultOf<IngestCompletion> {
    let root = &state.journal_root;
    // Reserve the import stamp before apply, so a failed acknowledgement
    // produces identical bytes on retry even when the wall clock advances.
    let stamp = if let Some(job) = &batch.import {
        let old: Option<String> = db
            .query_row("SELECT stamp FROM jobs WHERE job=?1", [job], |r| r.get(0))
            .optional()?;
        Some(if let Some(s) = old {
            s
        } else {
            let ts = validate_timestamp(&format!("{}_{}", envelope.day, &envelope.segment[..6]))?;
            let s = allocate_import_id(root, &ts)?.import_id.as_str().to_owned();
            db.execute("INSERT INTO jobs VALUES(?1,?2)", params![job, s])?;
            s
        })
    } else {
        None
    };
    let stream =
        solstone_core_segment::lookup_stream(root, cid, &batch.source)?.ok_or("missing stream")?;
    let mut discarded =
        solstone_core_segment::segment_removed(root, &envelope.day, &stream, &envelope.segment);
    if let (Some(id), Some(job)) = (&stamp, &batch.import) {
        let path = root.join("imports").join(id).join("import.json");
        if !path.try_exists()? {
            discarded = true;
        } else {
            let mut metadata = solstone_core_import::read_import_metadata(root, id)?;
            if metadata.get("agent_job").is_some_and(|v| v != job)
                || (metadata.contains_key("source_type") && !metadata.contains_key("agent_job"))
            {
                discarded = true;
            } else if !discarded {
                metadata.insert("source_type".to_owned(), json!(batch.source));
                metadata.insert("agent_job".to_owned(), json!(job));
                metadata.insert("imported_via".to_owned(), json!("device"));
                solstone_core_import::write_import_metadata(root, id, &metadata)?;
            }
        }
    }
    if discarded {
        let tx = db.transaction()?;
        for t in &batch.turns {
            tx.execute("INSERT OR IGNORE INTO received VALUES(?1)", [&t.id])?;
        }
        tx.execute("DELETE FROM pending", [])?;
        tx.commit()?;
        let body = json!({"status":"duplicate","existing_segment":envelope.segment,"file_descriptors":[],"meta":envelope.meta});
        return Ok(IngestCompletion::accepted(
            envelope.day,
            envelope.segment,
            Json(body).into_response(),
        ));
    }
    let file = format!("{}_transcript.jsonl", batch.source);
    let stored: Option<Vec<u8>> = db.query_row("SELECT rendered FROM pending", [], |r| r.get(0))?;
    let bytes = if let Some(bytes) = stored {
        bytes
    } else {
        let bytes = render(&batch, stamp.as_deref(), root)?;
        db.execute("UPDATE pending SET rendered=?1", [&bytes])?;
        bytes
    };
    envelope.files = vec![IncomingFile {
        submitted: file.clone(),
        bytes,
        descriptor_extra: Map::new(),
    }];
    let result = write_envelope_inner(state, cid, envelope, None);
    let IngestActivity::Accepted(accepted) = &result.activity else {
        return Ok(result);
    };
    let relative = format!("{}/{}/{}/{}", accepted.day, stream, accepted.name, file);
    solstone_core_indexer_todo::enqueue_path(root, Path::new(&relative))?;
    let tx = db.transaction()?;
    for t in &batch.turns {
        tx.execute("INSERT INTO received VALUES(?1)", [&t.id])?;
    }
    if let (Some(job), Some(id)) = (&batch.import, &stamp) {
        tx.execute(
            "INSERT OR IGNORE INTO members VALUES(?1,?2,?3)",
            params![relative, job, i64::try_from(batch.turns.len())?],
        )?;
        let mut files = Vec::new();
        let mut days = Vec::new();
        let mut count = 0;
        let mut query =
            tx.prepare("SELECT path,entries FROM members WHERE job=?1 ORDER BY path")?;
        let mut rows = query.query([job])?;
        while let Some(row) = rows.next()? {
            let path: String = row.get(0)?;
            days.push(path[..8].to_owned());
            files.push(format!("chronicle/{path}"));
            count += u64::try_from(row.get::<_, i64>(1)?)?;
        }
        days.dedup();
        let import_dir = root.join("imports").join(id);
        let mut record = solstone_core_import::read_publication_record(&import_dir)?
            .unwrap_or_else(|| solstone_core_import::PublicationRecord {
                schema: solstone_core_import::publish::PUBLICATION_SCHEMA.to_owned(),
                status: solstone_core_import::PublicationStatus::Success,
                segments: Vec::new(),
                indexing: Default::default(),
                day_markers: Vec::new(),
            });
        if !record
            .segments
            .iter()
            .any(|s| s.day == accepted.day && s.stream == stream && s.segment == accepted.name)
        {
            let marker = root
                .join("chronicle")
                .join(&relative)
                .with_file_name("stream.json");
            let advance: solstone_core_segment::StreamAdvance =
                serde_json::from_slice(&std::fs::read(marker)?)?;
            record
                .segments
                .push(solstone_core_import::SegmentPublicationOutcome {
                    day: accepted.day.clone(),
                    segment: accepted.name.clone(),
                    stream,
                    outcome: solstone_core_import::SegmentBindingOutcome::Bound {
                        prev_day: advance.prev_day,
                        prev_segment: advance.prev_segment,
                        seq: advance.seq,
                    },
                    body_only: false,
                });
            record
                .indexing
                .queued
                .push(solstone_core_import::QueuedFile {
                    path: relative.into(),
                    warnings: Vec::new(),
                });
        }
        write_manifest(&ManifestWriteRequest {
            journal_root: root,
            import_id: id,
            source_type: &batch.source,
            source_hash: &SourceHash::new(job.clone()),
            entry_count: count,
            days_affected: &days,
            files_created: &files,
            imported_via: "device",
            link_id: None,
            observer_handle: None,
            raw_retention: None,
            span: None,
        })?;
        solstone_core_import::write_publication_record(Some(&import_dir), &record)?;
    }
    tx.execute("DELETE FROM pending", [])?;
    tx.commit()?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_indexer_query::{
        ConnectionBoundary, ConnectionScope, ConnectionSearchRequest, search_connection,
    };

    fn hits(root: &Path, kinds: &[&str], word: &str) -> Vec<String> {
        let boundary =
            ConnectionBoundary::from_category_tokens(kinds, ConnectionScope::WholeJournal)
                .expect("boundary");
        let request = ConnectionSearchRequest {
            query: word.to_owned(),
            limit: 50,
            ..ConnectionSearchRequest::default()
        };
        search_connection(root, &boundary, &request, jiff::civil::date(2025, 8, 5))
            .expect("connection search")
            .results
            .into_iter()
            .map(|hit| hit.text)
            .collect()
    }

    /// The bytes this module writes are what an agent searches: the owner's
    /// prompt and each reply, under their own speaker, for a connection that
    /// may read messages and for no other.
    #[test]
    fn rendered_coding_session_is_searchable_under_messages_only() {
        let root = tempfile::tempdir().expect("journal");
        let batch = Batch {
            v: 1,
            source: "claude_code".to_owned(),
            import: None,
            turns: vec![
                Turn {
                    id: "t1".to_owned(),
                    thread: "s1".to_owned(),
                    ms: 1_754_330_400_000,
                    input: "rename the zyzzogeton module".to_owned(),
                    reply: Some("Here is the plan for quillwort.".to_owned()),
                },
                Turn {
                    id: "t2".to_owned(),
                    thread: "s1".to_owned(),
                    ms: 1_754_330_460_000,
                    input: String::new(),
                    reply: Some("Done with periwinkle.".to_owned()),
                },
            ],
        };
        let bytes = render(&batch, None, root.path()).expect("render");
        let file = root
            .path()
            .join("chronicle/20250804/laptop/180000_300/claude_code_transcript.jsonl");
        std::fs::create_dir_all(file.parent().expect("segment")).expect("segment dir");
        std::fs::write(&file, bytes).expect("write transcript");
        solstone_core_indexer_store::scan::scan_journal(root.path(), true).expect("scan");

        for (word, speaker) in [
            ("zyzzogeton", "You"),
            ("quillwort", "Assistant"),
            ("periwinkle", "Assistant"),
        ] {
            let found = hits(root.path(), &["messages"], word);
            assert_eq!(found.len(), 1, "{word}: {found:?}");
            assert!(
                found[0].contains(word) && found[0].contains(speaker),
                "{word}: {found:?}"
            );
            for kinds in [&["transcripts"][..], &["facets", "entities"][..]] {
                assert!(
                    hits(root.path(), kinds, word).is_empty(),
                    "{kinds:?} {word}"
                );
            }
        }
    }
}
