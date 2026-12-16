// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable JSONL transcript and NPZ embedding-sidecar publication.

use solstone_core_cli_copy::MessageDetail;
use std::collections::HashSet;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Map, Value};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, atomic_replace, install_file, install_retained_file,
    write_bytes_exclusive, write_reader_exclusive,
};
use solstone_core_speakers::{SPEAKER_TURN_EVIDENCE_VERSION, SpeakerTurnEvidence};

use crate::ascii_json;
use crate::npz::NpzMembers;

const REQUEST_SCHEMA: &str = "solstone-speaker-transcript-write-request-v1";
pub const RESPONSE_SCHEMA: &str = "solstone-speaker-transcript-write-response-v1";
const MAX_BASE_TIME_US: u64 = 86_399_999_999;
const EMBEDDING_WIDTH: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeakerTranscriptWriteError {
    MalformedRequest {
        detail: MessageDetail,
    },
    UnknownSchema {
        schema: String,
    },
    MissingStatementId {
        statement_index: usize,
    },
    InvalidStatementId {
        statement_index: usize,
        detail: MessageDetail,
    },
    DuplicateStatementId {
        statement_index: usize,
        id: i64,
    },
    InvalidStatement {
        statement_index: usize,
        detail: MessageDetail,
    },
    InvalidHeader {
        detail: MessageDetail,
    },
    InvalidOutputPath {
        detail: MessageDetail,
    },
    DestinationExists {
        path: String,
    },
    PayloadUnreadable {
        path: String,
        detail: MessageDetail,
    },
    PayloadInvalid {
        path: String,
        detail: MessageDetail,
    },
    PayloadNonFinite {
        row: usize,
        col: usize,
    },
    OutputUnwritable {
        path: String,
        detail: MessageDetail,
    },
    NpzVerificationFailed {
        path: String,
        detail: MessageDetail,
    },
    Internal {
        detail: MessageDetail,
    },
    /// Publication stopped before the staged pair was admitted.
    Cancelled,
}

impl SpeakerTranscriptWriteError {
    pub fn reason(&self) -> &'static str {
        match self {
            Self::MalformedRequest { .. } => "malformed-request",
            Self::UnknownSchema { .. } => "unknown-schema",
            Self::MissingStatementId { .. } => "missing-statement-id",
            Self::InvalidStatementId { .. } => "invalid-statement-id",
            Self::DuplicateStatementId { .. } => "duplicate-statement-id",
            Self::InvalidStatement { .. } => "invalid-statement",
            Self::InvalidHeader { .. } => "invalid-header",
            Self::InvalidOutputPath { .. } => "invalid-output-path",
            Self::DestinationExists { .. } => "destination-exists",
            Self::PayloadUnreadable { .. } => "payload-unreadable",
            Self::PayloadInvalid { .. } => "payload-invalid",
            Self::PayloadNonFinite { .. } => "payload-non-finite",
            Self::OutputUnwritable { .. } => "output-unwritable",
            Self::NpzVerificationFailed { .. } => "npz-verification-failed",
            Self::Internal { .. } => "internal-error",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn detail(&self) -> String {
        self.render(solstone_core_cli_copy::ENGLISH)
    }
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::MalformedRequest { detail }
            | Self::InvalidHeader { detail }
            | Self::InvalidOutputPath { detail }
            | Self::PayloadInvalid { detail, .. }
            | Self::Internal { detail } => detail.render(locale),
            Self::UnknownSchema { schema } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.writer.schema",
                [("schema", &(schema))],
            ),
            Self::MissingStatementId { statement_index } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.writer.statement.id.missing",
                [("index", &(statement_index))],
            ),
            Self::InvalidStatementId {
                statement_index,
                detail,
            }
            | Self::InvalidStatement {
                statement_index,
                detail,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.writer.statement",
                [
                    ("index", &(statement_index)),
                    ("detail", &(detail.render(locale))),
                ],
            ),
            Self::DuplicateStatementId {
                statement_index,
                id,
            } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.writer.statement.duplicate",
                [("index", &(statement_index)), ("id", &(id))],
            ),
            Self::DestinationExists { path } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.writer.destination",
                [("path", &(path))],
            ),
            Self::PayloadNonFinite { row, col } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.transcribe.error.writer.payload.finite",
                [("row", &(row)), ("column", &(col))],
            ),
            Self::Cancelled => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.transcribe.error.writer.cancelled",
                &[],
            ),
            Self::PayloadUnreadable { path, detail }
            | Self::OutputUnwritable { path, detail }
            | Self::NpzVerificationFailed { path, detail } => {
                format!("{path}: {}", detail.render(locale))
            }
        }
    }

    fn into_detail(self) -> MessageDetail {
        // These validators can only return MalformedRequest.
        match self {
            Self::MalformedRequest { detail } => detail,
            other => other.detail().into(),
        }
    }
}

impl fmt::Display for SpeakerTranscriptWriteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail())
    }
}

impl std::error::Error for SpeakerTranscriptWriteError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteResponse {
    pub jsonl_path: String,
    pub npz_path: String,
    pub statement_count: usize,
    pub embedding_row_count: usize,
}

/// Parse, validate, and durably publish a transcript writer request.
pub fn write_request(bytes: &[u8]) -> Result<WriteResponse, SpeakerTranscriptWriteError> {
    let value: Value = serde_json::from_slice(bytes).map_err(|error| {
        SpeakerTranscriptWriteError::MalformedRequest {
            detail: error.to_string().into(),
        }
    })?;
    let request = Request::parse(value)?;
    request.publish()
}

struct Request {
    output: Output,
    jsonl: Vec<u8>,
    npz: Option<NpzMembers>,
    statement_count: usize,
    embedding_row_count: usize,
}

struct Output {
    jsonl_path: PathBuf,
    npz_path: PathBuf,
    redo: bool,
}

/// The finest time intervals the recognizer actually supplied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Precision {
    #[default]
    Word,
    Token,
    Segment,
}

impl Precision {
    pub fn label(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::Token => "token",
            Self::Segment => "segment",
        }
    }

    pub fn detail_key(self) -> Option<&'static str> {
        match self {
            Self::Word => Some("words"),
            Self::Token => Some("tokens"),
            Self::Segment => None,
        }
    }
}

struct Statement {
    id: i32,
    start_offset_us: i64,
    text: String,
    speaker: Option<Value>,
    timing: Option<Value>,
    precision: Precision,
    words: Option<Value>,
    speaker_turn_evidence: Option<SpeakerTurnEvidence>,
    turn_boundary_suspect: bool,
}

struct Embeddings {
    values: Vec<f32>,
    statement_ids: Vec<i32>,
    durations_s: Vec<f32>,
    encoder: String,
}

impl Request {
    fn parse(value: Value) -> Result<Self, SpeakerTranscriptWriteError> {
        let object = object(&value, "request")?;
        let schema = string(required(object, "schema")?, "schema")?;
        if schema != REQUEST_SCHEMA {
            return Err(SpeakerTranscriptWriteError::UnknownSchema {
                schema: schema.to_owned(),
            });
        }
        let output = Output::parse(required(object, "output")?)?;
        let base_time_us_of_day = unsigned(
            required(object, "base_time_us_of_day")?,
            "base_time_us_of_day",
        )?;
        if base_time_us_of_day > MAX_BASE_TIME_US {
            return Err(SpeakerTranscriptWriteError::MalformedRequest {
                detail: MessageDetail::message(
                    "journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day",
                    [],
                ),
            });
        }
        let source = optional_string(object.get("source"), "source")?;
        let statements = parse_statements(required(object, "statements")?)?;
        let header = build_header(required(object, "header")?)?;
        let embeddings = Embeddings::parse(required(object, "embeddings")?, &statements)?;
        let jsonl = build_jsonl(&header, &statements, source, base_time_us_of_day)?;
        let row_count = embeddings.statement_ids.len();
        let npz = if row_count == 0 {
            None
        } else {
            Some(NpzMembers::build(
                &embeddings.values,
                row_count,
                &embeddings.statement_ids,
                &embeddings.durations_s,
                &embeddings.encoder,
            ))
        };
        Ok(Self {
            output,
            jsonl,
            npz,
            statement_count: statements.len(),
            embedding_row_count: row_count,
        })
    }

    fn publish(self) -> Result<WriteResponse, SpeakerTranscriptWriteError> {
        self.preflight_destinations()?;
        if let Some(npz) = &self.npz {
            let bytes = npz
                .archive()
                .map_err(|detail| SpeakerTranscriptWriteError::Internal {
                    detail: detail.into(),
                })?;
            publish_file(&self.output.npz_path, &bytes, self.output.redo)?;
            npz.verify_at(&self.output.npz_path).map_err(|detail| {
                SpeakerTranscriptWriteError::NpzVerificationFailed {
                    path: self.output.npz_path.display().to_string(),
                    detail,
                }
            })?;
        }
        publish_file(&self.output.jsonl_path, &self.jsonl, self.output.redo)?;
        Ok(WriteResponse {
            jsonl_path: self.output.jsonl_path.display().to_string(),
            npz_path: self.output.npz_path.display().to_string(),
            statement_count: self.statement_count,
            embedding_row_count: self.embedding_row_count,
        })
    }

    fn preflight_destinations(&self) -> Result<(), SpeakerTranscriptWriteError> {
        if self.output.redo {
            return Ok(());
        }
        ensure_absent(&self.output.jsonl_path)?;
        if self.npz.is_some() {
            ensure_absent(&self.output.npz_path)?;
        }
        Ok(())
    }
}

impl Output {
    fn parse(value: &Value) -> Result<Self, SpeakerTranscriptWriteError> {
        let object = object(value, "output")?;
        let jsonl_path = PathBuf::from(string(
            required(object, "jsonl_path")?,
            "output.jsonl_path",
        )?);
        let npz_path = PathBuf::from(string(required(object, "npz_path")?, "output.npz_path")?);
        let redo = object
            .get("redo")
            .map_or(Ok(false), |value| boolean(value, "output.redo"))?;
        validate_output_paths(&jsonl_path, &npz_path)?;
        Ok(Self {
            jsonl_path,
            npz_path,
            redo,
        })
    }
}

impl Embeddings {
    fn parse(value: &Value, statements: &[Statement]) -> Result<Self, SpeakerTranscriptWriteError> {
        Self::parse_inner(value, statements).map_err(|error| match error {
            SpeakerTranscriptWriteError::MalformedRequest { detail } => payload_invalid(detail),
            error => error,
        })
    }

    fn parse_inner(
        value: &Value,
        statements: &[Statement],
    ) -> Result<Self, SpeakerTranscriptWriteError> {
        let object = object(value, "embeddings")?;
        let payload_path = string(required(object, "payload_path")?, "embeddings.payload_path")?;
        let payload_format = string(
            required(object, "payload_format")?,
            "embeddings.payload_format",
        )?;
        if payload_format != "raw-f32le-row-major-v1" {
            return Err(payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1",
                [],
            )));
        }
        let dtype = string(required(object, "dtype")?, "embeddings.dtype")?;
        if dtype != "float32-le" {
            return Err(payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.dtype.must.be.float32.le",
                [],
            )));
        }
        let shape = array(required(object, "shape")?, "embeddings.shape")?;
        if shape.len() != 2 || unsigned(&shape[1], "embeddings.shape[1]")? != EMBEDDING_WIDTH as u64
        {
            return Err(payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.shape.must.be.row.count.width",
                [],
            )));
        }
        let rows = usize::try_from(unsigned(&shape[0], "embeddings.shape[0]")?).map_err(|_| {
            payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.shape.row.count.is.too.large",
                [],
            ))
        })?;
        let byte_count = usize::try_from(unsigned(
            required(object, "byte_count")?,
            "embeddings.byte_count",
        )?)
        .map_err(|_| {
            payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.byte.count.is.too.large",
                [],
            ))
        })?;
        let expected_byte_count = rows
            .checked_mul(EMBEDDING_WIDTH)
            .and_then(|count| count.checked_mul(std::mem::size_of::<f32>()))
            .ok_or_else(|| {
                payload_invalid(MessageDetail::message(
                    "journal.cli.transcribe.error.writer.shape.byte.count.overflows",
                    [],
                ))
            })?;
        if byte_count != expected_byte_count {
            return Err(payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.byte.count.does.not.match.shape",
                [],
            )));
        }
        let statement_ids =
            parse_embedding_ids(required(object, "statement_ids")?, statements, rows)?;
        let durations_s = parse_durations(required(object, "durations_s")?, rows)?;
        let encoder = string(required(object, "encoder")?, "embeddings.encoder")?.to_owned();
        if encoder.is_empty() {
            return Err(payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.encoder.must.be.nonempty",
                [],
            )));
        }
        let bytes = fs::read(payload_path).map_err(|error| {
            SpeakerTranscriptWriteError::PayloadUnreadable {
                path: payload_path.to_owned(),
                detail: error.to_string().into(),
            }
        })?;
        if bytes.len() != byte_count {
            return Err(payload_invalid(MessageDetail::message(
                "journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count",
                [],
            )));
        }
        let mut values = Vec::with_capacity(rows * EMBEDDING_WIDTH);
        for (index, chunk) in bytes.chunks_exact(std::mem::size_of::<f32>()).enumerate() {
            let value = f32::from_le_bytes(chunk.try_into().map_err(|_| {
                SpeakerTranscriptWriteError::Internal {
                    detail: MessageDetail::message(
                        "journal.cli.transcribe.error.writer.invalid.f32.payload.chunk",
                        [],
                    ),
                }
            })?);
            if !value.is_finite() {
                return Err(SpeakerTranscriptWriteError::PayloadNonFinite {
                    row: index / EMBEDDING_WIDTH,
                    col: index % EMBEDDING_WIDTH,
                });
            }
            values.push(value);
        }
        Ok(Self {
            values,
            statement_ids,
            durations_s,
            encoder,
        })
    }
}

fn parse_statements(value: &Value) -> Result<Vec<Statement>, SpeakerTranscriptWriteError> {
    let values = array(value, "statements")?;
    let mut ids = HashSet::with_capacity(values.len());
    values
        .iter()
        .enumerate()
        .map(|(statement_index, value)| {
            let object = object(value, "statement").map_err(|error| match error {
                SpeakerTranscriptWriteError::MalformedRequest { detail } => {
                    SpeakerTranscriptWriteError::InvalidStatement {
                        statement_index,
                        detail,
                    }
                }
                error => error,
            })?;
            let id = match object.get("id") {
                None | Some(Value::Null) => {
                    return Err(SpeakerTranscriptWriteError::MissingStatementId {
                        statement_index,
                    });
                }
                Some(value) => integer(value, "id").map_err(|detail| {
                    SpeakerTranscriptWriteError::InvalidStatementId {
                        statement_index,
                        detail,
                    }
                })?,
            };
            if id <= 0 || id > i64::from(i32::MAX) {
                return Err(SpeakerTranscriptWriteError::InvalidStatementId {
                    statement_index,
                    detail: MessageDetail::message("journal.cli.transcribe.error.writer.id.range", []),
                });
            }
            if !ids.insert(id) {
                return Err(SpeakerTranscriptWriteError::DuplicateStatementId {
                    statement_index,
                    id,
                });
            }
            let start_offset_us = match object.get("start_offset_us") {
                None | Some(Value::Null) => 0,
                Some(value) => integer(value, "start_offset_us").map_err(|detail| {
                    SpeakerTranscriptWriteError::InvalidStatement {
                        statement_index,
                        detail,
                    }
                })?,
            };
            let text = string(required_statement(object, "text", statement_index)?, "text")
                .map_err(|error| invalid_statement(statement_index, error))?
                .to_owned();
            // ASCII whitespace only: Unicode trim would refuse U+0085/U+2028/U+2029,
            // which hazard_bytes_are_not_present_raw pins as publishable (escaped).
            if text
                .trim_matches(|character: char| character.is_ascii_whitespace())
                .is_empty()
            {
                return Err(invalid_statement(
                    statement_index,
                    SpeakerTranscriptWriteError::MalformedRequest {
                        detail: MessageDetail::message("journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string", []),
                    },
                ));
            }
            let speaker = match object.get("speaker") {
                None | Some(Value::Null) => None,
                Some(Value::String(value)) => Some(Value::String(value.clone())),
                Some(Value::Number(value)) if value.is_i64() || value.is_u64() => {
                    Some(Value::Number(value.clone()))
                }
                Some(_) => {
                    return Err(SpeakerTranscriptWriteError::InvalidStatement {
                        statement_index,
                        detail: MessageDetail::message("journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent", []),
                    });
                }
            };
            let speaker_turn_evidence = match object.get("speaker_turn_evidence") {
                None => None,
                Some(value) => Some(SpeakerTurnEvidence::from_value(value).map_err(|error| {
                    SpeakerTranscriptWriteError::InvalidStatement {
                        statement_index,
                        detail: { let solstone_core_speakers::speaker_turns::SpeakerTurnError::Malformed {detail} = error; detail.context("journal.cli.transcribe.error.writer.turn.invalid") },
                    }
                })?),
            };
            let timing = object
                .get("timing")
                .map(|value| {
                    validate_timing(value, "timing")?;
                    Ok::<_, SpeakerTranscriptWriteError>(value.clone())
                })
                .transpose()
                .map_err(|error| invalid_statement(statement_index, error))?;
            let precision = match object.get("timing_granularity") {
                None => Precision::Word,
                Some(v) if v.as_str() == Some("word") => Precision::Word,
                Some(v) if v.as_str() == Some("token") => Precision::Token,
                Some(v) if v.as_str() == Some("segment") => Precision::Segment,
                Some(_) => return Err(invalid_statement(statement_index, invalid_timing_precision())),
            };
            if ["words", "tokens"].iter().any(|key| object.contains_key(*key) && Some(*key) != precision.detail_key()) {
                return Err(invalid_statement(statement_index, invalid_timing_precision()));
            }
            let words = precision.detail_key().and_then(|key| object.get(key))
                .map(|value| {
                    validate_words(value, precision)?;
                    Ok::<_, SpeakerTranscriptWriteError>(value.clone())
                })
                .transpose()
                .map_err(|error| invalid_statement(statement_index, error))?;
            let turn_boundary_suspect = match object.get("turn_boundary_suspect") {
                None => false,
                Some(Value::Bool(true)) => true,
                Some(_) => {
                    return Err(SpeakerTranscriptWriteError::InvalidStatement {
                        statement_index,
                        detail: MessageDetail::message("journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present", []),
                    });
                }
            };
            Ok(Statement {
                id: id as i32,
                start_offset_us,
                text,
                speaker,
                timing,
                precision,
                words,
                speaker_turn_evidence,
                turn_boundary_suspect,
            })
        })
        .collect()
}

fn validate_timing(value: &Value, field: &str) -> Result<(), SpeakerTranscriptWriteError> {
    let fields = object(value, field)?;
    for key in ["start", "end"] {
        number(required(fields, key)?, &format!("{field}.{key}"))?;
    }
    Ok(())
}

fn invalid_timing_precision() -> SpeakerTranscriptWriteError {
    SpeakerTranscriptWriteError::MalformedRequest {
        detail: "inconsistent transcript timing granularity"
            .to_owned()
            .into(),
    }
}

fn validate_words(value: &Value, precision: Precision) -> Result<(), SpeakerTranscriptWriteError> {
    for word in array(value, "words")? {
        let fields = object(word, "word")?;
        string(required(fields, precision.label())?, precision.label())?;
        validate_timing(word, "word")?;
        let probability = required(fields, "probability")?;
        if !probability.is_null() {
            number(probability, "word.probability")?;
        }
    }
    Ok(())
}

fn parse_embedding_ids(
    value: &Value,
    statements: &[Statement],
    rows: usize,
) -> Result<Vec<i32>, SpeakerTranscriptWriteError> {
    let values = array(value, "embeddings.statement_ids")?;
    if values.len() != rows {
        return Err(payload_invalid(MessageDetail::message(
            "journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape",
            [],
        )));
    }
    let statement_ids: HashSet<_> = statements.iter().map(|statement| statement.id).collect();
    let mut seen = HashSet::with_capacity(values.len());
    values
        .iter()
        .map(|value| {
            let id = integer(value, "embeddings.statement_ids")
                .map_err(payload_invalid)?;
            let id =
                i32::try_from(id).map_err(|_| payload_invalid(MessageDetail::message("journal.cli.transcribe.error.writer.statement.id.is.outside.i32", [])))?;
            if id <= 0 || !statement_ids.contains(&id) {
                return Err(payload_invalid(MessageDetail::message("journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id", [])));
            }
            if !seen.insert(id) {
                return Err(payload_invalid(MessageDetail::message("journal.cli.transcribe.error.writer.statement.ids.must.be.unique", [])));
            }
            Ok(id)
        })
        .collect()
}

fn parse_durations(value: &Value, rows: usize) -> Result<Vec<f32>, SpeakerTranscriptWriteError> {
    let values = array(value, "embeddings.durations_s")?;
    if values.len() != rows {
        return Err(payload_invalid(MessageDetail::message(
            "journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape",
            [],
        )));
    }
    values
        .iter()
        .map(|value| {
            let value = number(value, "embeddings.durations_s")
                .map_err(|error| payload_invalid(error.into_detail()))?;
            let value = value as f32;
            if value.is_finite() {
                Ok(value)
            } else {
                Err(payload_invalid(MessageDetail::message(
                    "journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values",
                    [],
                )))
            }
        })
        .collect()
}

fn build_header(value: &Value) -> Result<Value, SpeakerTranscriptWriteError> {
    let input = object(value, "header")?;
    let mut header = Map::new();
    header.insert(
        "raw".to_owned(),
        Value::String(string(required(input, "raw")?, "header.raw")?.to_owned()),
    );
    header.insert(
        "backend".to_owned(),
        Value::String(
            optional_string(input.get("backend"), "header.backend")?
                .filter(|value| !value.is_empty())
                .unwrap_or("unknown")
                .to_owned(),
        ),
    );
    for key in ["model", "device", "compute_type"] {
        header.insert(
            key.to_owned(),
            Value::String(
                optional_string(input.get(key), key)?
                    .unwrap_or("unknown")
                    .to_owned(),
            ),
        );
    }
    if let Some(observer) = optional_string(input.get("observer"), "header.observer")?
        && !observer.is_empty()
    {
        header.insert("observer".to_owned(), Value::String(observer.to_owned()));
    }
    add_vad(input, &mut header)?;
    add_overlap(input, &mut header)?;
    add_speaker_evidence(input, &mut header)?;
    if let Some(value) = input
        .get("speaker_analysis_producer")
        .filter(|value| !value.is_null())
    {
        header.insert(
            "speaker_analysis_producer".to_owned(),
            Value::String(string(value, "header.speaker_analysis_producer")?.to_owned()),
        );
    }
    if let Some(Value::Object(segment_meta)) = input.get("segment_meta") {
        if !segment_meta.is_empty() {
            for (key, value) in segment_meta {
                header.insert(key.clone(), value.clone());
            }
        }
    } else if input
        .get("segment_meta")
        .is_some_and(|value| !value.is_null())
    {
        return Err(SpeakerTranscriptWriteError::InvalidHeader {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.segment.meta.must.be.an.object",
                [],
            ),
        });
    }
    for key in ["_solstone_processing", "sound_tags", "sound_tag_status"] {
        if let Some(value) = input.get(key).filter(|value| !value.is_null()) {
            header.insert(key.to_owned(), value.clone());
        }
    }
    if let Some(value) = input.get("speech_provenance") {
        if let Some(obj) = value.as_object() {
            if !obj.is_empty() {
                header.insert("speech_provenance".to_owned(), Value::Object(obj.clone()));
            }
        } else if !value.is_null() {
            return Err(SpeakerTranscriptWriteError::InvalidHeader {
                detail: "header.speech_provenance must be an object".into(),
            });
        }
    }
    Ok(Value::Object(header))
}

fn add_vad(
    input: &Map<String, Value>,
    header: &mut Map<String, Value>,
) -> Result<(), SpeakerTranscriptWriteError> {
    let duration = input.get("duration").filter(|value| !value.is_null());
    let noisy = input.get("noisy").filter(|value| !value.is_null());
    match (duration, noisy) {
        (None, None) => return Ok(()),
        (Some(duration), Some(noisy)) => {
            header.insert(
                "duration".to_owned(),
                rounded_value(number(duration, "header.duration")?, 2)?,
            );
            header.insert(
                "noisy".to_owned(),
                Value::Bool(boolean(noisy, "header.noisy")?),
            );
        }
        _ => {
            return Err(SpeakerTranscriptWriteError::InvalidHeader {
                detail: MessageDetail::message(
                    "journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together",
                    [],
                ),
            });
        }
    }
    if let Some(noisy_rms) = input.get("noisy_rms").filter(|value| !value.is_null()) {
        header.insert(
            "noisy_rms".to_owned(),
            rounded_value(number(noisy_rms, "header.noisy_rms")?, 4)?,
        );
        let noisy_s = input
            .get("noisy_s")
            .filter(|value| !value.is_null())
            .ok_or_else(|| SpeakerTranscriptWriteError::InvalidHeader {
                detail: MessageDetail::message("journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present", []),
            })?;
        header.insert(
            "noisy_s".to_owned(),
            rounded_value(number(noisy_s, "header.noisy_s")?, 1)?,
        );
    }
    let loud_windows = input.get("loud_windows").filter(|value| !value.is_null());
    if let Some(loud_windows) = loud_windows {
        let loud_windows = unsigned(loud_windows, "header.loud_windows")?;
        if loud_windows > 0 {
            header.insert("loud_windows".to_owned(), Value::from(loud_windows));
            let speech = input
                .get("speech_loud_windows")
                .filter(|value| !value.is_null())
                .ok_or_else(|| SpeakerTranscriptWriteError::InvalidHeader {
                    detail: MessageDetail::message("journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is", []),
                })?;
            header.insert(
                "speech_loud_windows".to_owned(),
                Value::from(unsigned(speech, "header.speech_loud_windows")?),
            );
            if let Some(ratio) = input
                .get("loud_speech_ratio")
                .filter(|value| !value.is_null())
            {
                header.insert(
                    "loud_speech_ratio".to_owned(),
                    rounded_value(number(ratio, "header.loud_speech_ratio")?, 2)?,
                );
            }
        }
    }
    Ok(())
}

fn add_overlap(
    input: &Map<String, Value>,
    header: &mut Map<String, Value>,
) -> Result<(), SpeakerTranscriptWriteError> {
    let fraction = input
        .get("overlap_fraction")
        .filter(|value| !value.is_null());
    let detector = input
        .get("overlap_detector")
        .filter(|value| !value.is_null());
    if let (Some(fraction), Some(detector)) = (fraction, detector) {
        header.insert(
            "overlap_fraction".to_owned(),
            rounded_value(number(fraction, "header.overlap_fraction")?, 4)?,
        );
        header.insert(
            "overlap_detector".to_owned(),
            Value::String(string(detector, "header.overlap_detector")?.to_owned()),
        );
    }
    Ok(())
}

fn add_speaker_evidence(
    input: &Map<String, Value>,
    header: &mut Map<String, Value>,
) -> Result<(), SpeakerTranscriptWriteError> {
    let Some(evidence) = input
        .get("speaker_evidence")
        .filter(|value| !value.is_null())
    else {
        return Ok(());
    };
    header.insert("speaker_evidence".to_owned(), evidence.clone());
    let fraction = input
        .get("speaker_evidence_multi_fraction")
        .filter(|value| !value.is_null())
        .ok_or_else(|| SpeakerTranscriptWriteError::InvalidHeader {
            detail: MessageDetail::message("journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence", []),
        })?;
    header.insert(
        "speaker_evidence_multi_fraction".to_owned(),
        rounded_value(
            number(fraction, "header.speaker_evidence_multi_fraction")?,
            4,
        )?,
    );
    let version = input
        .get("speaker_evidence_version")
        .filter(|value| !value.is_null())
        .ok_or_else(|| SpeakerTranscriptWriteError::InvalidHeader {
            detail: MessageDetail::message("journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence", []),
        })?;
    header.insert(
        "speaker_evidence_version".to_owned(),
        Value::String(string(version, "header.speaker_evidence_version")?.to_owned()),
    );
    Ok(())
}

fn build_jsonl(
    header: &Value,
    statements: &[Statement],
    source: Option<&str>,
    base_time_us_of_day: u64,
) -> Result<Vec<u8>, SpeakerTranscriptWriteError> {
    let mut lines = Vec::with_capacity(statements.len() + 1);
    lines.push(ascii_json::to_string(header));
    for statement in statements {
        lines.push(statement_line(statement, source, base_time_us_of_day)?);
    }
    Ok(format!("{}\n", lines.join("\n")).into_bytes())
}

fn statement_line(
    statement: &Statement,
    source: Option<&str>,
    base_time_us_of_day: u64,
) -> Result<String, SpeakerTranscriptWriteError> {
    let mut entry = Map::new();
    entry.insert(
        "start".to_owned(),
        Value::String(format_start(
            base_time_us_of_day,
            statement.start_offset_us,
        )?),
    );
    entry.insert("text".to_owned(), Value::String(statement.text.clone()));
    if let Some(source) = source.filter(|source| !source.is_empty()) {
        entry.insert("source".to_owned(), Value::String(source.to_owned()));
    }
    if let Some(speaker) = &statement.speaker {
        entry.insert("speaker".to_owned(), speaker.clone());
    }
    entry.insert(
        "sentence_id".to_owned(),
        Value::from(i64::from(statement.id)),
    );
    if let Some(timing) = &statement.timing {
        entry.insert("timing".to_owned(), timing.clone());
    }
    if statement.precision != Precision::Word {
        entry.insert(
            "timing_granularity".into(),
            Value::from(statement.precision.label()),
        );
    }
    if let (Some(key), Some(words)) = (statement.precision.detail_key(), &statement.words) {
        entry.insert(key.to_owned(), words.clone());
    }
    if let Some(evidence) = &statement.speaker_turn_evidence {
        entry.insert("speaker_turn_evidence".to_owned(), evidence.to_value());
    }
    if statement.turn_boundary_suspect {
        entry.insert("turn_boundary_suspect".to_owned(), Value::Bool(true));
    }
    Ok(ascii_json::to_string(&Value::Object(entry)))
}

/// Zip staged NPY payload files into one transcript NPZ.
///
/// Each payload chunk polls `cancel`. A true callback is
/// [`SpeakerTranscriptWriteError::Cancelled`] and leaves no admitted NPZ.
pub fn stage_npz_from_files(
    destination: &Path,
    embeddings_f32le: &Path,
    rows: usize,
    statement_ids_i32le: &Path,
    durations_f32le: &Path,
    encoder: &str,
    cancel: &dyn Fn() -> bool,
) -> Result<(), SpeakerTranscriptWriteError> {
    crate::npz::write_npz_from_files(
        destination,
        embeddings_f32le,
        rows,
        statement_ids_i32le,
        durations_f32le,
        encoder,
        cancel,
    )
    .map_err(|error| match error {
        crate::npz::StagedNpzError::Cancelled => SpeakerTranscriptWriteError::Cancelled,
        crate::npz::StagedNpzError::Detail(detail) => {
            SpeakerTranscriptWriteError::NpzVerificationFailed {
                path: destination.display().to_string(),
                detail,
            }
        }
    })
}

/// One JSONL header line, after the writer's header normalization.
pub fn stage_header_line(header: &Value) -> Result<String, SpeakerTranscriptWriteError> {
    Ok(ascii_json::to_string(&build_header(header)?))
}

/// One JSONL statement line. `statement` is one native request statement object.
pub fn stage_statement_line(
    statement: &Value,
    source: Option<&str>,
    base_time_us_of_day: u64,
) -> Result<String, SpeakerTranscriptWriteError> {
    let statements = parse_statements(&Value::Array(vec![statement.clone()]))?;
    statement_line(
        statements.first().expect("one statement"),
        source,
        base_time_us_of_day,
    )
}

const COPY_CHUNK: usize = 64 * 1024;

static STAGED_COPY_SEQ: AtomicU64 = AtomicU64::new(0);

/// Copy staged JSONL and optional NPZ into their destinations.
///
/// This copy does not observe cancellation. A stop that is already true still
/// publishes both files. Embedded publication uses [`prepare_private_pair`]
/// and [`admit_private_pair`] so the recording-sized copy finishes, and can
/// still be cancelled, before the destination names exist. `redo` replaces;
/// otherwise the destination names must be absent. Bytes are copied in 64 KiB
/// chunks.
pub fn publish_staged_pair(
    staged_jsonl: &Path,
    staged_npz: Option<&Path>,
    jsonl_path: &Path,
    npz_path: &Path,
    redo: bool,
    statement_count: usize,
    embedding_row_count: usize,
) -> Result<WriteResponse, SpeakerTranscriptWriteError> {
    validate_output_paths(jsonl_path, npz_path)?;
    if !redo {
        ensure_absent(jsonl_path)?;
        if staged_npz.is_some() {
            ensure_absent(npz_path)?;
        }
    }
    if let Some(staged_npz) = staged_npz {
        copy_published(staged_npz, npz_path, redo)?;
        crate::npz::verify_npz_file(npz_path).map_err(|detail| {
            SpeakerTranscriptWriteError::NpzVerificationFailed {
                path: npz_path.display().to_string(),
                detail,
            }
        })?;
    }
    copy_published(staged_jsonl, jsonl_path, redo)?;
    Ok(WriteResponse {
        jsonl_path: jsonl_path.display().to_string(),
        npz_path: npz_path.display().to_string(),
        statement_count,
        embedding_row_count,
    })
}

fn copy_published(
    source: &Path,
    destination: &Path,
    redo: bool,
) -> Result<(), SpeakerTranscriptWriteError> {
    if redo {
        let parent =
            destination
                .parent()
                .ok_or_else(|| SpeakerTranscriptWriteError::InvalidOutputPath {
                    detail: MessageDetail::message(
                        "journal.cli.transcribe.error.writer.output.path.has.no.parent",
                        [],
                    ),
                })?;
        fs::create_dir_all(parent).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: destination.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
        let temporary = parent.join(format!(
            ".solstone-stage-{}-{}",
            std::process::id(),
            STAGED_COPY_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let copy = (|| -> Result<(), SpeakerTranscriptWriteError> {
            stream_copy(source, &temporary)?;
            install_file(&temporary, destination, AtomicWriteOptions::default())
                .map_err(|error| atomic_error(destination, error))
        })();
        if copy.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        return copy;
    }
    let mut reader =
        File::open(source).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: source.display().to_string(),
            detail: error.to_string().into(),
        })?;
    write_reader_exclusive(destination, &mut reader, AtomicWriteOptions::default())
        .map(|_| ())
        .map_err(|error| atomic_error(destination, error))
}

fn stream_copy(source: &Path, destination: &Path) -> Result<(), SpeakerTranscriptWriteError> {
    let mut input =
        File::open(source).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: source.display().to_string(),
            detail: error.to_string().into(),
        })?;
    let mut output = File::create(destination).map_err(|error| {
        SpeakerTranscriptWriteError::OutputUnwritable {
            path: destination.display().to_string(),
            detail: error.to_string().into(),
        }
    })?;
    let mut buffer = [0_u8; COPY_CHUNK];
    loop {
        let read = input.read(&mut buffer).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: source.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
        if read == 0 {
            break;
        }
        output.write_all(&buffer[..read]).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: destination.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
    }
    output
        .sync_all()
        .map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: destination.display().to_string(),
            detail: error.to_string().into(),
        })
}

fn format_start(
    base_time_us_of_day: u64,
    start_offset_us: i64,
) -> Result<String, SpeakerTranscriptWriteError> {
    let total_us = i128::from(base_time_us_of_day) + i128::from(start_offset_us);
    let display_second = total_us.div_euclid(1_000_000).rem_euclid(86_400);
    let hour = display_second / 3_600;
    let minute = (display_second % 3_600) / 60;
    let second = display_second % 60;
    Ok(format!("{hour:02}:{minute:02}:{second:02}"))
}

#[test]
fn glow_output_requires_matching_private_siblings() {
    let valid = |a: &str, b: &str| validate_output_paths(Path::new(a), Path::new(b)).is_ok();
    assert!(valid("glow-0.gtext", "glow-0.gnpz"));
    assert!(!valid("glow-0.gtext", "glow-0.npz"));
    assert!(!valid("glow-0.jsonl", "glow-0.gnpz"));
    assert!(!valid("glow-0.gtext", "glow-1.gnpz"));
    assert!(!valid("audio.gtext", "audio.gnpz"));
}

fn validate_output_paths(
    jsonl_path: &Path,
    npz_path: &Path,
) -> Result<(), SpeakerTranscriptWriteError> {
    if jsonl_path.as_os_str().is_empty() || npz_path.as_os_str().is_empty() {
        return Err(SpeakerTranscriptWriteError::InvalidOutputPath {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.output.paths.must.be.nonempty",
                [],
            ),
        });
    }
    let pair = (
        jsonl_path.extension().and_then(|s| s.to_str()),
        npz_path.extension().and_then(|s| s.to_str()),
    );
    let valid = (pair == (Some("jsonl"), Some("npz"))
        || (pair == (Some("gtext"), Some("gnpz"))
            && jsonl_path
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| {
                    s.strip_prefix("glow-run-")
                        .or_else(|| s.strip_prefix("glow-"))
                })
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))))
        && jsonl_path.parent() == npz_path.parent()
        && jsonl_path.file_stem() == npz_path.file_stem();
    if valid {
        Ok(())
    } else {
        Err(SpeakerTranscriptWriteError::InvalidOutputPath {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files",
                [],
            ),
        })
    }
}

fn publish_file(path: &Path, bytes: &[u8], redo: bool) -> Result<(), SpeakerTranscriptWriteError> {
    let result = if redo {
        atomic_replace(path, bytes, AtomicWriteOptions::default())
    } else {
        write_bytes_exclusive(path, bytes, AtomicWriteOptions::default())
    };
    result.map_err(|error| atomic_error(path, error))
}

fn ensure_absent(path: &Path) -> Result<(), SpeakerTranscriptWriteError> {
    match path.try_exists() {
        Ok(true) => Err(SpeakerTranscriptWriteError::DestinationExists {
            path: path.display().to_string(),
        }),
        Ok(false) => Ok(()),
        Err(error) => Err(SpeakerTranscriptWriteError::OutputUnwritable {
            path: path.display().to_string(),
            detail: error.to_string().into(),
        }),
    }
}

fn atomic_error(path: &Path, error: AtomicWriteError) -> SpeakerTranscriptWriteError {
    match error {
        AtomicWriteError::Io { source, .. } if source.kind() == io::ErrorKind::AlreadyExists => {
            SpeakerTranscriptWriteError::DestinationExists {
                path: path.display().to_string(),
            }
        }
        error => SpeakerTranscriptWriteError::OutputUnwritable {
            path: path.display().to_string(),
            detail: error.to_string().into(),
        },
    }
}

fn rounded_value(value: f64, places: u32) -> Result<Value, SpeakerTranscriptWriteError> {
    if !value.is_finite() {
        return Err(SpeakerTranscriptWriteError::InvalidHeader {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.header.numbers.must.be.finite",
                [],
            ),
        });
    }
    let scale = 10_f64.powi(places as i32);
    serde_json::Number::from_f64((value * scale).round_ties_even() / scale)
        .map(Value::Number)
        .ok_or_else(|| SpeakerTranscriptWriteError::InvalidHeader {
            detail: MessageDetail::message("journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable", []),
        })
}

fn required<'a>(
    object: &'a Map<String, Value>,
    key: &str,
) -> Result<&'a Value, SpeakerTranscriptWriteError> {
    object
        .get(key)
        .ok_or_else(|| SpeakerTranscriptWriteError::MalformedRequest {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.missing.required.field.key",
                [("key", &(key))],
            ),
        })
}

fn required_statement<'a>(
    object: &'a Map<String, Value>,
    key: &str,
    statement_index: usize,
) -> Result<&'a Value, SpeakerTranscriptWriteError> {
    object
        .get(key)
        .ok_or_else(|| SpeakerTranscriptWriteError::InvalidStatement {
            statement_index,
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.missing.required.field.key",
                [("key", &(key))],
            ),
        })
}

fn object<'a>(
    value: &'a Value,
    field: &str,
) -> Result<&'a Map<String, Value>, SpeakerTranscriptWriteError> {
    value
        .as_object()
        .ok_or_else(|| SpeakerTranscriptWriteError::MalformedRequest {
            detail: MessageDetail::message(
                "journal.cli.brain.writer.field.must.be.an.object",
                [("field", &(field))],
            ),
        })
}

fn array<'a>(value: &'a Value, field: &str) -> Result<&'a [Value], SpeakerTranscriptWriteError> {
    value.as_array().map(Vec::as_slice).ok_or_else(|| {
        SpeakerTranscriptWriteError::MalformedRequest {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.field.must.be.an.array",
                [("field", &(field))],
            ),
        }
    })
}

fn string<'a>(value: &'a Value, field: &str) -> Result<&'a str, SpeakerTranscriptWriteError> {
    value
        .as_str()
        .ok_or_else(|| SpeakerTranscriptWriteError::MalformedRequest {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.field.must.be.a.string",
                [("field", &(field))],
            ),
        })
}

fn optional_string<'a>(
    value: Option<&'a Value>,
    field: &str,
) -> Result<Option<&'a str>, SpeakerTranscriptWriteError> {
    match value {
        None | Some(Value::Null) => Ok(None),
        Some(value) => string(value, field).map(Some),
    }
}

fn number(value: &Value, field: &str) -> Result<f64, SpeakerTranscriptWriteError> {
    value
        .as_f64()
        .filter(|value| value.is_finite())
        .ok_or_else(|| SpeakerTranscriptWriteError::MalformedRequest {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.field.must.be.a.finite.number",
                [("field", &(field))],
            ),
        })
}

fn integer(value: &Value, field: &str) -> Result<i64, MessageDetail> {
    value.as_i64().ok_or_else(|| {
        MessageDetail::message(
            "journal.cli.transcribe.error.writer.field.must.be.an.integer",
            [("field", &(field))],
        )
    })
}

fn unsigned(value: &Value, field: &str) -> Result<u64, SpeakerTranscriptWriteError> {
    value
        .as_u64()
        .ok_or_else(|| SpeakerTranscriptWriteError::MalformedRequest {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer",
                [("field", &(field))],
            ),
        })
}

fn boolean(value: &Value, field: &str) -> Result<bool, SpeakerTranscriptWriteError> {
    value
        .as_bool()
        .ok_or_else(|| SpeakerTranscriptWriteError::MalformedRequest {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.field.must.be.a.boolean",
                [("field", &(field))],
            ),
        })
}

fn invalid_statement(
    statement_index: usize,
    error: SpeakerTranscriptWriteError,
) -> SpeakerTranscriptWriteError {
    SpeakerTranscriptWriteError::InvalidStatement {
        statement_index,
        detail: error.into_detail(),
    }
}

fn payload_invalid(detail: MessageDetail) -> SpeakerTranscriptWriteError {
    SpeakerTranscriptWriteError::PayloadInvalid {
        path: "embeddings.payload".to_owned(),
        detail,
    }
}

/// One word of a streamed statement line. Only this word is resident.
#[derive(Clone)]
pub struct StagedWord {
    pub word: String,
    pub start: f64,
    pub end: f64,
    pub probability: Option<f64>,
}

/// One turn range yielded while a statement line is written.
///
/// `count` is the number of times `next_range` is called. Zero calls write an
/// empty `ranges` array. The callback is not asked for the whole statement.
pub struct StagedTurnWrite<'a> {
    pub audio_duration_s: f64,
    pub count: u64,
    pub next_range: &'a mut dyn FnMut() -> Result<(f64, f64), SpeakerTranscriptWriteError>,
}

/// Fields around the streamed text of one statement line.
pub struct StagedStatementLine<'a> {
    pub precision: Precision,
    pub start_offset_us: i64,
    pub base_time_us_of_day: u64,
    pub source: Option<&'a str>,
    pub speaker: Option<i64>,
    pub sentence_id: i64,
    pub timing: Option<(f64, f64)>,
    pub turn_evidence: Option<StagedTurnWrite<'a>>,
    pub turn_boundary_suspect: bool,
}

const TURN_RANGE_CHECKPOINT: u64 = 32;

/// Write one JSONL statement object.
///
/// `text` is the already-trimmed statement text. It is escaped in chunks and
/// is not wrapped in one `String`. `next_word` yields one word at a time.
pub fn write_staged_statement_line(
    output: &mut impl Write,
    fields: &mut StagedStatementLine<'_>,
    text: &mut impl Read,
    text_len: u64,
    cancel: &dyn Fn() -> bool,
    mut next_word: impl FnMut() -> Result<Option<StagedWord>, SpeakerTranscriptWriteError>,
) -> Result<(), SpeakerTranscriptWriteError> {
    let start = format_start(fields.base_time_us_of_day, fields.start_offset_us)?;
    write_staged(output, b"{")?;
    write_json_key(output, "start")?;
    write_json_string(output, &start)?;
    write_staged(output, b",")?;
    write_json_key(output, "text")?;
    write_quoted_reader(output, text, text_len, cancel)?;
    if let Some(source) = fields.source.filter(|source| !source.is_empty()) {
        write_staged(output, b",")?;
        write_json_key(output, "source")?;
        write_json_string(output, source)?;
    }
    if let Some(speaker) = fields.speaker {
        write_staged(output, b",")?;
        write_json_key(output, "speaker")?;
        write!(output, "{speaker}").map_err(staged_io)?;
    }
    write_staged(output, b",")?;
    write_json_key(output, "sentence_id")?;
    write!(output, "{}", fields.sentence_id).map_err(staged_io)?;
    if let Some((start_s, end_s)) = fields.timing {
        write_staged(output, b",")?;
        write_json_key(output, "timing")?;
        let timing = serde_json::json!({"start": start_s, "end": end_s});
        write_staged(output, ascii_json::to_string(&timing).as_bytes())?;
    }
    if fields.precision != Precision::Word {
        write_staged(output, b",")?;
        write_json_key(output, "timing_granularity")?;
        write_json_string(output, fields.precision.label())?;
    }
    if let Some(key) = fields.precision.detail_key() {
        write_staged(output, b",")?;
        write_json_key(output, key)?;
        write_staged(output, b"[")?;
        let mut any_word = false;
        while let Some(word) = next_word()? {
            if any_word {
                write_staged(output, b",")?;
            }
            any_word = true;
            let value = serde_json::json!({
                (fields.precision.label()): word.word,
                "start": word.start,
                "end": word.end,
                "probability": word.probability,
            });
            write_staged(output, ascii_json::to_string(&value).as_bytes())?;
        }
        write_staged(output, b"]")?;
    }
    if let Some(evidence) = fields.turn_evidence.as_mut() {
        write_staged(output, b",")?;
        write_json_key(output, "speaker_turn_evidence")?;
        write_turn_evidence(output, evidence, cancel)?;
    }
    if fields.turn_boundary_suspect {
        write_staged(output, b",\"turn_boundary_suspect\":true")?;
    }
    write_staged(output, b"}")
}

/// Private copies of a staged transcript. Dropping this removes them.
///
/// The copies live in an unscanned directory on the destination filesystem.
/// Speaker discovery reads only direct `.npz` children of a segment, so the
/// directory is invisible until admission renames the files into public names.
pub struct PrivatePair {
    stage: Option<PathBuf>,
    jsonl: Option<PathBuf>,
    npz: Option<PathBuf>,
    /// A failed rollback keeps the stage so the prior sidecars remain recoverable.
    keep_recovery: bool,
}

impl Drop for PrivatePair {
    fn drop(&mut self) {
        if self.keep_recovery {
            // The new copies were never the recovery record. The prior sidecars
            // and their directory stay where admission can still find them.
            if let Some(path) = self.jsonl.take() {
                let _ = fs::remove_file(path);
            }
            if let Some(path) = self.npz.take() {
                let _ = fs::remove_file(path);
            }
            self.stage.take();
            return;
        }
        if let Some(path) = self.jsonl.take() {
            let _ = fs::remove_file(path);
        }
        if let Some(path) = self.npz.take() {
            let _ = fs::remove_file(path);
        }
        if let Some(path) = self.stage.take() {
            remove_stage_dir(&path);
        }
    }
}

fn remove_stage_dir(path: &Path) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return;
    }
    for name in [
        "transcript.jsonl",
        "transcript.npz",
        "prior.jsonl",
        "prior.npz",
    ] {
        let _ = fs::remove_file(path.join(name));
    }
    let _ = fs::remove_dir(path);
}

fn create_stage_dir(parent: &Path) -> Result<PathBuf, SpeakerTranscriptWriteError> {
    let seq = STAGED_COPY_SEQ.fetch_add(1, Ordering::Relaxed);
    let path = parent.join(format!(".solstone-stage-{}-{seq}", std::process::id()));
    if let Ok(meta) = fs::symlink_metadata(&path) {
        let detail = if meta.file_type().is_symlink() {
            MessageDetail::message(
                "journal.cli.transcribe.error.writer.stage.path.is.a.symlink",
                [],
            )
        } else {
            MessageDetail::message(
                "journal.cli.transcribe.error.writer.stage.path.already.exists",
                [],
            )
        };
        return Err(SpeakerTranscriptWriteError::OutputUnwritable {
            path: path.display().to_string(),
            detail,
        });
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder
            .create(&path)
            .map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
                path: path.display().to_string(),
                detail: error.to_string().into(),
            })?;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: path.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
    }
    #[cfg(not(unix))]
    {
        fs::create_dir(&path).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: path.display().to_string(),
            detail: error.to_string().into(),
        })?;
    }
    let meta = fs::symlink_metadata(&path).map_err(|error| {
        SpeakerTranscriptWriteError::OutputUnwritable {
            path: path.display().to_string(),
            detail: error.to_string().into(),
        }
    })?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(SpeakerTranscriptWriteError::OutputUnwritable {
            path: path.display().to_string(),
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory",
                [],
            ),
        });
    }
    Ok(path)
}

/// Copy and verify the staged pair in an unscanned directory beside the public names.
///
/// Every 64 KiB read polls `cancel`. The public JSONL and NPZ names are not
/// created. Cancellation removes the stage directory.
pub fn prepare_private_pair(
    staged_jsonl: &Path,
    staged_npz: Option<&Path>,
    destination_dir: &Path,
    cancel: &dyn Fn() -> bool,
) -> Result<PrivatePair, SpeakerTranscriptWriteError> {
    publication_cancelled(cancel)?;
    fs::create_dir_all(destination_dir).map_err(|error| {
        SpeakerTranscriptWriteError::OutputUnwritable {
            path: destination_dir.display().to_string(),
            detail: error.to_string().into(),
        }
    })?;
    let stage = create_stage_dir(destination_dir)?;
    let mut pair = PrivatePair {
        stage: Some(stage.clone()),
        jsonl: None,
        npz: None,
        keep_recovery: false,
    };
    let jsonl = stage.join("transcript.jsonl");
    pair.jsonl = Some(jsonl.clone());
    copy_cancellable(staged_jsonl, &jsonl, cancel)?;
    compare_private(staged_jsonl, &jsonl, cancel)?;
    if let Some(staged_npz) = staged_npz {
        let npz = stage.join("transcript.npz");
        pair.npz = Some(npz.clone());
        copy_cancellable(staged_npz, &npz, cancel)?;
        compare_private(staged_npz, &npz, cancel)?;
        publication_cancelled(cancel)?;
        crate::npz::verify_npz_file(&npz).map_err(|detail| {
            SpeakerTranscriptWriteError::NpzVerificationFailed {
                path: npz.display().to_string(),
                detail,
            }
        })?;
    }
    Ok(pair)
}

/// Copy the public pair into the stage before the last stop check.
///
/// Admission then only renames. Each 64 KiB read polls `cancel`. A missing
/// public file is not a snapshot: there is nothing to put back.
pub fn snapshot_replaced_pair(
    pair: &PrivatePair,
    jsonl_path: &Path,
    npz_path: &Path,
    cancel: &dyn Fn() -> bool,
) -> Result<(), SpeakerTranscriptWriteError> {
    let stage = pair
        .stage
        .as_deref()
        .ok_or_else(|| SpeakerTranscriptWriteError::Internal {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.private.stage.is.missing",
                [],
            ),
        })?;
    if regular_file(jsonl_path) {
        copy_cancellable(jsonl_path, &stage.join("prior.jsonl"), cancel)?;
    }
    if regular_file(npz_path) {
        copy_cancellable(npz_path, &stage.join("prior.npz"), cancel)?;
    }
    Ok(())
}

/// Install an already verified private pair.
///
/// The caller has taken the last cancellation check and, for a replacement,
/// has already snapshotted the public files. This renames the private files
/// into the public names and does not read the recording again. NPZ is
/// installed first. A failed JSONL install puts the snapshotted pair back.
/// A successful install with no new NPZ removes a stale public NPZ, and a
/// failed removal puts the snapshotted pair back.
pub fn admit_private_pair(
    mut pair: PrivatePair,
    jsonl_path: &Path,
    npz_path: &Path,
    redo: bool,
    statement_count: usize,
    embedding_row_count: usize,
) -> Result<WriteResponse, SpeakerTranscriptWriteError> {
    validate_output_paths(jsonl_path, npz_path)?;
    let stage = pair
        .stage
        .clone()
        .ok_or_else(|| SpeakerTranscriptWriteError::Internal {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.private.stage.is.missing",
                [],
            ),
        })?;
    let mut prior_jsonl = None;
    let mut prior_npz = None;
    if redo {
        if regular_file(jsonl_path) {
            let destination = stage.join("prior.jsonl");
            if !regular_file(&destination) {
                return Err(SpeakerTranscriptWriteError::Internal {
                    detail: MessageDetail::message(
                        "journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing",
                        [],
                    ),
                });
            }
            prior_jsonl = Some(destination);
        }
        if regular_file(npz_path) {
            let destination = stage.join("prior.npz");
            if !regular_file(&destination) {
                return Err(SpeakerTranscriptWriteError::Internal {
                    detail: MessageDetail::message(
                        "journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing",
                        [],
                    ),
                });
            }
            prior_npz = Some(destination);
        }
    }
    let had_npz = pair.npz.is_some();
    let mut installed_npz = false;
    if let Some(source) = pair.npz.take() {
        if !redo && let Err(error) = ensure_absent(npz_path) {
            let _ = fs::remove_file(&source);
            return Err(error);
        }
        if let Err(error) = install_copied(&source, npz_path) {
            let _ = fs::remove_file(&source);
            return Err(error);
        }
        installed_npz = true;
    }
    let Some(source) = pair.jsonl.take() else {
        if installed_npz {
            let _ = fs::remove_file(npz_path);
        }
        return Err(SpeakerTranscriptWriteError::Internal {
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing",
                [],
            ),
        });
    };
    if !redo && let Err(error) = ensure_absent(jsonl_path) {
        let _ = fs::remove_file(&source);
        if installed_npz {
            let _ = fs::remove_file(npz_path);
        }
        return Err(error);
    }
    if let Err(error) = install_copied(&source, jsonl_path) {
        let _ = fs::remove_file(&source);
        if installed_npz
            && let Err(restore_error) = restore_prior_pair(
                npz_path,
                jsonl_path,
                prior_npz.as_deref(),
                prior_jsonl.as_deref(),
            )
        {
            pair.keep_recovery = true;
            return Err(restore_error);
        }
        return Err(error);
    }
    if !had_npz
        && regular_file(npz_path)
        && let Err(unlink_error) = remove_stale_npz(npz_path)
    {
        if let Err(restore_error) = restore_prior_pair(
            npz_path,
            jsonl_path,
            prior_npz.as_deref(),
            prior_jsonl.as_deref(),
        ) {
            pair.keep_recovery = true;
            return Err(restore_error);
        }
        return Err(unlink_error);
    }
    Ok(WriteResponse {
        jsonl_path: jsonl_path.display().to_string(),
        npz_path: npz_path.display().to_string(),
        statement_count,
        embedding_row_count,
    })
}

fn regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_file())
}

#[cfg(all(test, feature = "full-tests"))]
thread_local! {
    static FAIL_STALE_NPZ_UNLINK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_PRIOR_RESTORE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(all(test, feature = "full-tests"))]
fn set_fail_stale_npz_unlink(fail: bool) {
    FAIL_STALE_NPZ_UNLINK.with(|cell| cell.set(fail));
}

#[cfg(all(test, feature = "full-tests"))]
fn set_fail_prior_restore(fail: bool) {
    FAIL_PRIOR_RESTORE.with(|cell| cell.set(fail));
}

fn remove_stale_npz(path: &Path) -> Result<(), SpeakerTranscriptWriteError> {
    #[cfg(all(test, feature = "full-tests"))]
    if FAIL_STALE_NPZ_UNLINK.with(|cell| cell.get()) {
        return Err(SpeakerTranscriptWriteError::OutputUnwritable {
            path: path.display().to_string(),
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.stale.npz.unlink.refused",
                [],
            ),
        });
    }
    fs::remove_file(path).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
        path: path.display().to_string(),
        detail: error.to_string().into(),
    })
}

fn restore_prior_pair(
    npz_path: &Path,
    jsonl_path: &Path,
    prior_npz: Option<&Path>,
    prior_jsonl: Option<&Path>,
) -> Result<(), SpeakerTranscriptWriteError> {
    #[cfg(all(test, feature = "full-tests"))]
    if FAIL_PRIOR_RESTORE.with(|cell| cell.get()) {
        return Err(SpeakerTranscriptWriteError::OutputUnwritable {
            path: jsonl_path.display().to_string(),
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.prior.restore.refused",
                [],
            ),
        });
    }
    // Rename replaces the public file. Deleting it first would drop the only
    // public copy before the prior sidecar has taken its place.
    if let Some(prior_npz) = prior_npz {
        install_retained(prior_npz, npz_path)?;
    } else if regular_file(npz_path) {
        fs::remove_file(npz_path).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: npz_path.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
    }
    if let Some(prior_jsonl) = prior_jsonl {
        install_retained(prior_jsonl, jsonl_path)?;
    }
    Ok(())
}

fn install_retained(source: &Path, destination: &Path) -> Result<(), SpeakerTranscriptWriteError> {
    let parent =
        destination
            .parent()
            .ok_or_else(|| SpeakerTranscriptWriteError::InvalidOutputPath {
                detail: MessageDetail::message(
                    "journal.cli.transcribe.error.writer.output.path.has.no.parent",
                    [],
                ),
            })?;
    fs::create_dir_all(parent).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
        path: destination.display().to_string(),
        detail: error.to_string().into(),
    })?;
    install_retained_file(source, destination, AtomicWriteOptions::default())
        .map_err(|error| atomic_error(destination, error))
}

fn install_copied(source: &Path, destination: &Path) -> Result<(), SpeakerTranscriptWriteError> {
    let parent =
        destination
            .parent()
            .ok_or_else(|| SpeakerTranscriptWriteError::InvalidOutputPath {
                detail: MessageDetail::message(
                    "journal.cli.transcribe.error.writer.output.path.has.no.parent",
                    [],
                ),
            })?;
    fs::create_dir_all(parent).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
        path: destination.display().to_string(),
        detail: error.to_string().into(),
    })?;
    install_file(source, destination, AtomicWriteOptions::default())
        .map_err(|error| atomic_error(destination, error))
}

fn copy_cancellable(
    source: &Path,
    destination: &Path,
    cancel: &dyn Fn() -> bool,
) -> Result<(), SpeakerTranscriptWriteError> {
    publication_cancelled(cancel)?;
    let mut input =
        File::open(source).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: source.display().to_string(),
            detail: error.to_string().into(),
        })?;
    let mut output = File::create(destination).map_err(|error| {
        SpeakerTranscriptWriteError::OutputUnwritable {
            path: destination.display().to_string(),
            detail: error.to_string().into(),
        }
    })?;
    let mut buffer = [0_u8; COPY_CHUNK];
    loop {
        publication_cancelled(cancel)?;
        let read = input.read(&mut buffer).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: source.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
        if read == 0 {
            break;
        }
        output.write_all(&buffer[..read]).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: destination.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
    }
    output
        .sync_all()
        .map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: destination.display().to_string(),
            detail: error.to_string().into(),
        })
}

fn compare_private(
    left: &Path,
    right: &Path,
    cancel: &dyn Fn() -> bool,
) -> Result<(), SpeakerTranscriptWriteError> {
    let mut left_file =
        File::open(left).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: left.display().to_string(),
            detail: error.to_string().into(),
        })?;
    let mut right_file =
        File::open(right).map_err(|error| SpeakerTranscriptWriteError::OutputUnwritable {
            path: right.display().to_string(),
            detail: error.to_string().into(),
        })?;
    let mut left_buffer = [0_u8; COPY_CHUNK];
    let mut right_buffer = [0_u8; COPY_CHUNK];
    loop {
        publication_cancelled(cancel)?;
        let left_read = left_file.read(&mut left_buffer).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: left.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
        let right_read = right_file.read(&mut right_buffer).map_err(|error| {
            SpeakerTranscriptWriteError::OutputUnwritable {
                path: right.display().to_string(),
                detail: error.to_string().into(),
            }
        })?;
        if left_read == 0 && right_read == 0 {
            return Ok(());
        }
        if left_read != right_read || left_buffer[..left_read] != right_buffer[..right_read] {
            return Err(SpeakerTranscriptWriteError::Internal {
                detail: MessageDetail::message(
                    "journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file",
                    [],
                ),
            });
        }
    }
}

fn publication_cancelled(cancel: &dyn Fn() -> bool) -> Result<(), SpeakerTranscriptWriteError> {
    if cancel() {
        Err(SpeakerTranscriptWriteError::Cancelled)
    } else {
        Ok(())
    }
}

fn write_staged(output: &mut impl Write, bytes: &[u8]) -> Result<(), SpeakerTranscriptWriteError> {
    output.write_all(bytes).map_err(staged_io)
}

fn write_json_key(output: &mut impl Write, key: &str) -> Result<(), SpeakerTranscriptWriteError> {
    write!(output, "\"{key}\":").map_err(staged_io)
}

fn write_json_number(
    output: &mut impl Write,
    value: f64,
) -> Result<(), SpeakerTranscriptWriteError> {
    match serde_json::Number::from_f64(value) {
        Some(number) => write!(output, "{number}").map_err(staged_io),
        None => write_staged(output, b"null"),
    }
}

fn write_turn_evidence(
    output: &mut impl Write,
    evidence: &mut StagedTurnWrite<'_>,
    cancel: &dyn Fn() -> bool,
) -> Result<(), SpeakerTranscriptWriteError> {
    write_staged(output, b"{\"version\":")?;
    write_json_string(output, SPEAKER_TURN_EVIDENCE_VERSION)?;
    write_staged(output, b",")?;
    write_json_key(output, "audio_duration_s")?;
    write_json_number(output, evidence.audio_duration_s)?;
    write_staged(output, b",\"ranges\":[")?;
    for index in 0..evidence.count {
        if index.is_multiple_of(TURN_RANGE_CHECKPOINT) {
            publication_cancelled(cancel)?;
        }
        if index > 0 {
            write_staged(output, b",")?;
        }
        let (start_s, end_s) = (evidence.next_range)()?;
        write_staged(output, b"{\"start_s\":")?;
        write_json_number(output, start_s)?;
        write_staged(output, b",\"end_s\":")?;
        write_json_number(output, end_s)?;
        write_staged(output, b"}")?;
    }
    write_staged(output, b"]}")
}

fn write_json_string(
    output: &mut impl Write,
    value: &str,
) -> Result<(), SpeakerTranscriptWriteError> {
    output.write_all(b"\"").map_err(staged_io)?;
    ascii_json::write_escaped_to(output, value).map_err(staged_io)?;
    output.write_all(b"\"").map_err(staged_io)
}

fn write_quoted_reader(
    output: &mut impl Write,
    input: &mut impl Read,
    len: u64,
    cancel: &dyn Fn() -> bool,
) -> Result<(), SpeakerTranscriptWriteError> {
    output.write_all(b"\"").map_err(staged_io)?;
    let mut left = len;
    let mut pending = [0_u8; 3];
    let mut pending_len = 0_usize;
    let mut raw = [0_u8; 64 * 1024 + 3];
    while left > 0 {
        publication_cancelled(cancel)?;
        raw[..pending_len].copy_from_slice(&pending[..pending_len]);
        let want = std::cmp::min(64 * 1024, left) as usize;
        let read = input
            .read(&mut raw[pending_len..pending_len + want])
            .map_err(staged_io)?;
        if read == 0 {
            return Err(SpeakerTranscriptWriteError::InvalidStatement {
                statement_index: 0,
                detail: MessageDetail::message(
                    "journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length",
                    [],
                ),
            });
        }
        left -= read as u64;
        let filled = pending_len + read;
        let split = if left == 0 {
            filled
        } else {
            utf8_floor(&raw[..filled])
        };
        let text = std::str::from_utf8(&raw[..split]).map_err(|_| {
            SpeakerTranscriptWriteError::InvalidStatement {
                statement_index: 0,
                detail: MessageDetail::message(
                    "journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8",
                    [],
                ),
            }
        })?;
        ascii_json::write_escaped_to(output, text).map_err(staged_io)?;
        pending_len = filled - split;
        pending[..pending_len].copy_from_slice(&raw[split..filled]);
    }
    if pending_len != 0 {
        return Err(SpeakerTranscriptWriteError::InvalidStatement {
            statement_index: 0,
            detail: MessageDetail::message(
                "journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8",
                [],
            ),
        });
    }
    output.write_all(b"\"").map_err(staged_io)
}

fn utf8_floor(bytes: &[u8]) -> usize {
    if bytes.is_empty() {
        return 0;
    }
    let mut index = bytes.len() - 1;
    let mut continuations = 0_usize;
    while bytes[index] & 0b1100_0000 == 0b1000_0000 {
        continuations += 1;
        if index == 0 || continuations == 3 {
            break;
        }
        index -= 1;
    }
    let width = match bytes[index] {
        byte if byte & 0b1000_0000 == 0 => 1,
        byte if byte & 0b1110_0000 == 0b1100_0000 => 2,
        byte if byte & 0b1111_0000 == 0b1110_0000 => 3,
        byte if byte & 0b1111_1000 == 0b1111_0000 => 4,
        _ => return index,
    };
    if width == continuations + 1 {
        bytes.len()
    } else {
        index
    }
}

fn staged_io(error: io::Error) -> SpeakerTranscriptWriteError {
    SpeakerTranscriptWriteError::OutputUnwritable {
        path: "staged-statement".to_owned(),
        detail: error.to_string().into(),
    }
}

#[cfg(test)]
mod staged_line_tests {
    use super::*;

    #[test]
    fn streamed_statement_matches_the_parsed_line() {
        let native = serde_json::json!({
            "id": 1,
            "start_offset_us": 1_500_000,
            "text": "hello \"there\".",
            "speaker": 2,
            "timing": {"start": 1.5, "end": 2.25},
            "words": [
                {"word": " hello", "start": 1.5, "end": 1.8, "probability": null},
                {"word": " \"there\".", "start": 1.8, "end": 2.25, "probability": 0.5}
            ]
        });
        let expected = stage_statement_line(&native, Some("mic"), 0).unwrap();
        let text = "hello \"there\".";
        let words = [
            StagedWord {
                word: " hello".to_owned(),
                start: 1.5,
                end: 1.8,
                probability: None,
            },
            StagedWord {
                word: " \"there\".".to_owned(),
                start: 1.8,
                end: 2.25,
                probability: Some(0.5),
            },
        ];
        let mut index = 0_usize;
        let mut actual = Vec::new();
        write_staged_statement_line(
            &mut actual,
            &mut StagedStatementLine {
                precision: Precision::Word,
                start_offset_us: 1_500_000,
                base_time_us_of_day: 0,
                source: Some("mic"),
                speaker: Some(2),
                sentence_id: 1,
                timing: Some((1.5, 2.25)),
                turn_evidence: None,
                turn_boundary_suspect: false,
            },
            &mut io::Cursor::new(text.as_bytes()),
            text.len() as u64,
            &|| false,
            &mut || {
                if index >= words.len() {
                    return Ok(None);
                }
                let word = words[index].clone();
                index += 1;
                Ok(Some(word))
            },
        )
        .unwrap();
        assert_eq!(String::from_utf8(actual).unwrap(), expected);
    }

    #[test]
    fn streamed_turn_ranges_match_the_evidence_value() {
        let native = serde_json::json!({
            "id": 1,
            "start_offset_us": 0,
            "text": "hello.",
            "timing": {"start": 1.0, "end": 2.0},
            "words": [{"word": " hello.", "start": 1.0, "end": 2.0, "probability": null}],
            "speaker_turn_evidence": {
                "version": "window-local-turns-v1",
                "audio_duration_s": 20.0,
                "ranges": [
                    {"start_s": 1.25, "end_s": 1.5},
                    {"start_s": 4.0, "end_s": 5.0}
                ]
            },
            "turn_boundary_suspect": true
        });
        let expected = stage_statement_line(&native, None, 0).unwrap();
        let ranges = [(1.25_f64, 1.5_f64), (4.0, 5.0)];
        let mut index = 0_usize;
        let mut next_range = || {
            let range = ranges[index];
            index += 1;
            Ok(range)
        };
        let text = "hello.";
        let mut word_sent = false;
        let mut actual = Vec::new();
        write_staged_statement_line(
            &mut actual,
            &mut StagedStatementLine {
                precision: Precision::Word,
                start_offset_us: 0,
                base_time_us_of_day: 0,
                source: None,
                speaker: None,
                sentence_id: 1,
                timing: Some((1.0, 2.0)),
                turn_evidence: Some(StagedTurnWrite {
                    audio_duration_s: 20.0,
                    count: 2,
                    next_range: &mut next_range,
                }),
                turn_boundary_suspect: true,
            },
            &mut io::Cursor::new(text.as_bytes()),
            text.len() as u64,
            &|| false,
            &mut || {
                if word_sent {
                    return Ok(None);
                }
                word_sent = true;
                Ok(Some(StagedWord {
                    word: " hello.".to_owned(),
                    start: 1.0,
                    end: 2.0,
                    probability: None,
                }))
            },
        )
        .unwrap();
        assert_eq!(index, 2);
        assert_eq!(String::from_utf8(actual).unwrap(), expected);
    }

    #[test]
    fn empty_turn_evidence_does_not_ask_for_a_range() {
        let native = serde_json::json!({
            "id": 1,
            "start_offset_us": 0,
            "text": "hello.",
            "words": [{"word": " hello.", "start": 0.0, "end": 0.2, "probability": null}],
            "speaker_turn_evidence": {
                "version": "window-local-turns-v1",
                "audio_duration_s": 1.0,
                "ranges": []
            }
        });
        let expected = stage_statement_line(&native, None, 0).unwrap();
        let mut next_range = || -> Result<(f64, f64), SpeakerTranscriptWriteError> {
            panic!("empty evidence asked for a range");
        };
        let text = "hello.";
        let mut word_sent = false;
        let mut actual = Vec::new();
        write_staged_statement_line(
            &mut actual,
            &mut StagedStatementLine {
                precision: Precision::Word,
                start_offset_us: 0,
                base_time_us_of_day: 0,
                source: None,
                speaker: None,
                sentence_id: 1,
                timing: None,
                turn_evidence: Some(StagedTurnWrite {
                    audio_duration_s: 1.0,
                    count: 0,
                    next_range: &mut next_range,
                }),
                turn_boundary_suspect: false,
            },
            &mut io::Cursor::new(text.as_bytes()),
            text.len() as u64,
            &|| false,
            &mut || {
                if word_sent {
                    return Ok(None);
                }
                word_sent = true;
                Ok(Some(StagedWord {
                    word: " hello.".to_owned(),
                    start: 0.0,
                    end: 0.2,
                    probability: None,
                }))
            },
        )
        .unwrap();
        assert_eq!(String::from_utf8(actual).unwrap(), expected);
    }

    #[test]
    fn speech_provenance_object_passes_through_and_invalid_type_fails_closed() {
        let base_header = serde_json::json!({
            "raw": "mic_audio.wav",
            "backend": "additional-local:indic-600m-ext2-r1-te",
            "model": "indic-conformer-600m",
            "device": "cpu",
            "speech_provenance": {
                "spoken_tag": "te",
                "timing_precision": "token_starts",
                "profile_id": "indic-600m-ext2-r1-te"
            }
        });
        let built = build_header(&base_header).expect("valid provenance object passes");
        assert_eq!(
            built.get("speech_provenance"),
            Some(&serde_json::json!({
                "spoken_tag": "te",
                "timing_precision": "token_starts",
                "profile_id": "indic-600m-ext2-r1-te"
            }))
        );

        let baseline_header = serde_json::json!({
            "raw": "mic_audio.wav",
            "backend": "parakeet",
            "model": "parakeet-tdt-0.6b-v3",
            "device": "cpu"
        });
        let built_baseline = build_header(&baseline_header).expect("baseline header passes");
        assert!(built_baseline.get("speech_provenance").is_none());

        let null_header = serde_json::json!({
            "raw": "mic_audio.wav",
            "speech_provenance": null
        });
        let built_null = build_header(&null_header).expect("null provenance omitted");
        assert!(built_null.get("speech_provenance").is_none());

        for bad in [
            serde_json::json!("te"),
            serde_json::json!(42),
            serde_json::json!(["te"]),
            serde_json::json!(true),
        ] {
            let err = build_header(&serde_json::json!({
                "raw": "mic_audio.wav",
                "speech_provenance": bad
            }))
            .expect_err("non-object speech_provenance must fail closed");
            assert!(matches!(
                err,
                SpeakerTranscriptWriteError::InvalidHeader { .. }
            ));
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod replacement_tests {
    use solstone_core_journal_io::{AtomicWriteOptions, install_retained_file};

    use super::*;

    fn npz_with_marker(dir: &Path, name: &str, marker: u8) -> Vec<u8> {
        let embeddings = dir.join(format!("{name}-embeddings.f32le"));
        let mut bytes = vec![0_u8; 256 * 4];
        bytes[0] = marker;
        fs::write(&embeddings, bytes).unwrap();
        let ids = dir.join(format!("{name}-ids.i32le"));
        fs::write(&ids, 1_i32.to_le_bytes()).unwrap();
        let durations = dir.join(format!("{name}-durations.f32le"));
        fs::write(&durations, 1.0_f32.to_le_bytes()).unwrap();
        let npz = dir.join(format!("{name}.npz"));
        stage_npz_from_files(&npz, &embeddings, 1, &ids, &durations, "wespeaker", &|| {
            false
        })
        .unwrap();
        fs::read(npz).unwrap()
    }

    fn public_paths(dir: &Path) -> (PathBuf, PathBuf) {
        (dir.join("audio.jsonl"), dir.join("audio.npz"))
    }

    fn stage_replacement(
        segment: &Path,
        jsonl: &Path,
        npz: &Path,
        transcript_jsonl: Option<&[u8]>,
        transcript_npz: Option<&[u8]>,
    ) -> (PrivatePair, PathBuf) {
        let stage = create_stage_dir(segment).unwrap();
        if let Some(bytes) = transcript_jsonl {
            fs::write(stage.join("transcript.jsonl"), bytes).unwrap();
        }
        if let Some(bytes) = transcript_npz {
            fs::write(stage.join("transcript.npz"), bytes).unwrap();
        }
        let stage_path = stage.clone();
        let pair = PrivatePair {
            stage: Some(stage),
            jsonl: Some(stage_path.join("transcript.jsonl")),
            npz: transcript_npz.map(|_| stage_path.join("transcript.npz")),
            keep_recovery: false,
        };
        snapshot_replaced_pair(&pair, jsonl, npz, &|| false).unwrap();
        (pair, stage_path)
    }

    #[test]
    fn jsonl_install_failure_restores_the_previous_pair() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("segment");
        fs::create_dir(&segment).unwrap();
        let (jsonl, npz) = public_paths(&segment);
        let prior_jsonl = b"prior-jsonl\n".to_vec();
        let prior_npz = npz_with_marker(&segment, "prior", 1);
        fs::write(&jsonl, &prior_jsonl).unwrap();
        fs::write(&npz, &prior_npz).unwrap();
        let replacement = npz_with_marker(&segment, "replacement", 2);
        let (pair, stage_path) =
            stage_replacement(&segment, &jsonl, &npz, None, Some(&replacement));
        let error = admit_private_pair(pair, &jsonl, &npz, true, 1, 1).unwrap_err();
        assert!(matches!(
            error,
            SpeakerTranscriptWriteError::OutputUnwritable { .. }
        ));
        assert_eq!(fs::read(&jsonl).unwrap(), prior_jsonl);
        assert_eq!(fs::read(&npz).unwrap(), prior_npz);
        assert!(!stage_path.exists());
    }

    #[test]
    fn zero_row_replacement_removes_a_stale_npz() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("segment");
        fs::create_dir(&segment).unwrap();
        let (jsonl, npz) = public_paths(&segment);
        fs::write(&jsonl, b"old\n").unwrap();
        fs::write(&npz, npz_with_marker(&segment, "stale", 3)).unwrap();
        let (pair, stage_path) = stage_replacement(&segment, &jsonl, &npz, Some(b"new\n"), None);
        admit_private_pair(pair, &jsonl, &npz, true, 1, 0).unwrap();
        assert_eq!(fs::read(&jsonl).unwrap(), b"new\n");
        assert!(!npz.exists());
        assert!(!stage_path.exists());
    }

    #[test]
    fn replacement_publishes_the_new_pair() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("segment");
        fs::create_dir(&segment).unwrap();
        let (jsonl, npz) = public_paths(&segment);
        fs::write(&jsonl, b"old\n").unwrap();
        fs::write(&npz, npz_with_marker(&segment, "old", 4)).unwrap();
        let new_npz = npz_with_marker(&segment, "new", 5);
        let (pair, stage_path) =
            stage_replacement(&segment, &jsonl, &npz, Some(b"new\n"), Some(&new_npz));
        admit_private_pair(pair, &jsonl, &npz, true, 1, 1).unwrap();
        assert_eq!(fs::read(&jsonl).unwrap(), b"new\n");
        assert_eq!(fs::read(&npz).unwrap(), new_npz);
        assert!(!stage_path.exists());
    }

    #[test]
    fn stale_npz_unlink_failure_restores_the_previous_pair() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("segment");
        fs::create_dir(&segment).unwrap();
        let (jsonl, npz) = public_paths(&segment);
        let prior_jsonl = b"old-jsonl\n".to_vec();
        let prior_npz = npz_with_marker(&segment, "stale-fail", 6);
        fs::write(&jsonl, &prior_jsonl).unwrap();
        fs::write(&npz, &prior_npz).unwrap();
        set_fail_stale_npz_unlink(true);
        let (pair, stage_path) =
            stage_replacement(&segment, &jsonl, &npz, Some(b"new-jsonl\n"), None);
        let error = admit_private_pair(pair, &jsonl, &npz, true, 1, 0).unwrap_err();
        set_fail_stale_npz_unlink(false);
        assert!(matches!(
            error,
            SpeakerTranscriptWriteError::OutputUnwritable { .. }
        ));
        assert_eq!(fs::read(&jsonl).unwrap(), prior_jsonl);
        assert_eq!(fs::read(&npz).unwrap(), prior_npz);
        assert!(!stage_path.exists());
    }

    #[test]
    fn failed_rollback_keeps_the_prior_sidecars() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("segment");
        fs::create_dir(&segment).unwrap();
        let (jsonl, npz) = public_paths(&segment);
        let prior_jsonl = b"kept-jsonl\n".to_vec();
        let prior_npz = npz_with_marker(&segment, "kept", 7);
        fs::write(&jsonl, &prior_jsonl).unwrap();
        fs::write(&npz, &prior_npz).unwrap();
        set_fail_stale_npz_unlink(true);
        set_fail_prior_restore(true);
        let (pair, stage_path) =
            stage_replacement(&segment, &jsonl, &npz, Some(b"new-jsonl\n"), None);
        let error = admit_private_pair(pair, &jsonl, &npz, true, 1, 0).unwrap_err();
        set_fail_stale_npz_unlink(false);
        set_fail_prior_restore(false);
        assert!(matches!(
            error,
            SpeakerTranscriptWriteError::OutputUnwritable { ref detail, .. }
                if detail.to_string() == "prior restore refused"
        ));
        assert_eq!(
            fs::read(stage_path.join("prior.jsonl")).unwrap(),
            prior_jsonl
        );
        assert_eq!(fs::read(stage_path.join("prior.npz")).unwrap(), prior_npz);

        let source = segment.join("retained-source.npz");
        fs::write(&source, &prior_npz).unwrap();
        let parent = segment.join("not-a-directory");
        fs::write(&parent, b"file").unwrap();
        let destination = parent.join("audio.npz");
        assert!(
            install_retained_file(&source, &destination, AtomicWriteOptions::default()).is_err()
        );
        assert_eq!(fs::read(&source).unwrap(), prior_npz);
        let blocked = segment.join("blocked-dest");
        fs::create_dir(&blocked).unwrap();
        assert!(install_retained_file(&source, &blocked, AtomicWriteOptions::default()).is_err());
        assert_eq!(fs::read(&source).unwrap(), prior_npz);
    }

    #[test]
    fn cancel_during_prior_snapshot_leaves_the_public_pair() {
        let root = tempfile::tempdir().unwrap();
        let segment = root.path().join("segment");
        fs::create_dir(&segment).unwrap();
        let (jsonl, npz) = public_paths(&segment);
        let prior_jsonl = vec![b'a'; COPY_CHUNK + 64];
        let prior_npz = npz_with_marker(&segment, "snapshot", 8);
        fs::write(&jsonl, &prior_jsonl).unwrap();
        fs::write(&npz, &prior_npz).unwrap();
        let stage = create_stage_dir(&segment).unwrap();
        let pair = PrivatePair {
            stage: Some(stage.clone()),
            jsonl: None,
            npz: None,
            keep_recovery: false,
        };
        let immediate = snapshot_replaced_pair(&pair, &jsonl, &npz, &|| true).unwrap_err();
        assert!(matches!(immediate, SpeakerTranscriptWriteError::Cancelled));
        assert_eq!(fs::read(&jsonl).unwrap(), prior_jsonl);
        assert_eq!(fs::read(&npz).unwrap(), prior_npz);
        let polls = std::cell::Cell::new(0_usize);
        let partial = snapshot_replaced_pair(&pair, &jsonl, &npz, &|| {
            let seen = polls.get();
            polls.set(seen + 1);
            seen >= 2
        })
        .unwrap_err();
        assert!(matches!(partial, SpeakerTranscriptWriteError::Cancelled));
        assert_eq!(fs::read(&jsonl).unwrap(), prior_jsonl);
        assert_eq!(fs::read(&npz).unwrap(), prior_npz);
        let copied = fs::metadata(stage.join("prior.jsonl")).unwrap().len();
        assert!(copied > 0 && copied < prior_jsonl.len() as u64, "{copied}");
    }
}
