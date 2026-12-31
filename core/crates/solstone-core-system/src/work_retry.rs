// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Durable retry permission, never output acceptance. Callers must hold the
//! owning unit's execution claim while consuming permission and doing work.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use solstone_core_journal_io::{
    JsonWriteOptions, LockError, LockOptions, hold_lock, path_lexists, read_only_locks_enabled,
    remove_file_immediate, write_json,
};
use solstone_core_window_catalog::{ENGLISH, text};

pub mod daily;
pub mod input;
pub mod raw;
mod retire;
pub use raw::RetryContext;
pub use retire::{RetireError, RetireReport, retire_inert_at_checked, retire_inert_checked};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Unit {
    Raw {
        day: String,
        stream: String,
        segment: String,
        handler: String,
        output: String,
        direct: bool,
    },
    Segment {
        day: String,
        stream: String,
        segment: String,
        talent: String,
        direct: bool,
    },
    Daily {
        day: String,
        talent: String,
        facet: Option<String>,
    },
    Activity {
        day: String,
        facet: String,
        activity: String,
        talent: String,
    },
}

/// A retry-record read failure retained until the caller chooses its display language.
#[derive(Debug)]
pub enum ReadFailure {
    Io(String),
    Message(&'static str),
    InvalidId,
    Unrecognized,
    InvalidDay,
    InvalidUnit,
}

impl From<String> for ReadFailure {
    fn from(value: String) -> Self {
        Self::Io(value)
    }
}
impl From<ReadFailure> for String {
    fn from(value: ReadFailure) -> Self {
        value.render(ENGLISH)
    }
}
impl ReadFailure {
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::Io(detail) => detail.clone(),
            Self::Message(id) => solstone_core_cli_copy::render_for(locale, id, &[]),
            Self::InvalidDay => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.reprocess.retry.invalid.day",
                &[],
            ),
            Self::InvalidUnit => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.reprocess.retry.invalid.unit",
                &[],
            ),
            Self::InvalidId => text(
                locale,
                "journal.window.health.action.retry.identity.invalid",
            ),
            Self::Unrecognized => text(
                locale,
                "journal.window.health.action.retry.record.unrecognized",
            ),
        }
    }
}

impl Unit {
    pub fn day(&self) -> &str {
        match self {
            Self::Raw { day, .. }
            | Self::Segment { day, .. }
            | Self::Daily { day, .. }
            | Self::Activity { day, .. } => day,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        self.validate_in(ENGLISH)
    }
    fn validate_in(&self, locale: &str) -> Result<(), String> {
        self.validate_typed().map_err(|e| e.render(locale))
    }
    fn validate_typed(&self) -> Result<(), ReadFailure> {
        if self.day().len() != 8 || solstone_core_time::parse_day(self.day()).is_none() {
            return Err(ReadFailure::InvalidDay);
        }
        let component = |value: &str| {
            !value.is_empty() && value != "." && value != ".." && !value.contains(['/', '\\', '\0'])
        };
        let valid = match self {
            Self::Raw {
                stream,
                segment,
                handler,
                output,
                ..
            } => {
                component(stream)
                    && component(segment)
                    && component(output)
                    && (output.ends_with(".jsonl")
                        || (solstone_core_segment::glow::ENABLED
                            && output.ends_with(".gtext")
                            && matches!(handler.as_str(), "transcribe" | "depict")
                            && (solstone_core_segment::glow::is_input(
                                &std::path::Path::new(output).with_extension("gwav"),
                            ) || (handler == "transcribe"
                                && solstone_core_segment::glow::runs::is_run_output(
                                    std::path::Path::new(output),
                                )))))
                    && matches!(handler.as_str(), "describe" | "depict" | "transcribe")
            }
            Self::Segment {
                stream,
                segment,
                talent,
                ..
            } => component(stream) && component(segment) && component(talent),
            Self::Daily { talent, facet, .. } => {
                component(talent) && facet.as_deref().is_none_or(component)
            }
            Self::Activity {
                facet,
                activity,
                talent,
                ..
            } => component(facet) && component(activity) && component(talent),
        };
        if valid {
            Ok(())
        } else {
            Err(ReadFailure::InvalidUnit)
        }
    }

    pub fn id(&self) -> Result<String, String> {
        self.id_typed().map_err(|e| e.render(ENGLISH))
    }
    fn id_typed(&self) -> Result<String, ReadFailure> {
        self.validate_typed()?;
        let mut identity = self.clone();
        if let Self::Daily { day, talent, facet } = &mut identity
            && talent == "daily_schedule"
        {
            day.clear();
            *facet = None;
        }
        Ok(format!(
            "{:x}",
            Sha256::digest(
                serde_json::to_vec(&identity).map_err(|e| ReadFailure::Io(e.to_string()))?
            )
        ))
    }

    pub fn segment_directory(&self, journal: &Path) -> Result<PathBuf, String> {
        self.validate()?;
        match self {
            Self::Raw {
                day,
                stream,
                segment,
                direct,
                ..
            }
            | Self::Segment {
                day,
                stream,
                segment,
                direct,
                ..
            } => {
                let day = journal.join("chronicle").join(day);
                Ok(if *direct {
                    day.join(segment)
                } else {
                    day.join(stream).join(segment)
                })
            }
            _ => Err("retry unit is not a recording".into()),
        }
    }
}

pub fn file_fingerprint(path: &Path) -> Result<String, String> {
    file_fingerprint_checked(path, &|| Ok(()))
}

/// Hash a regular file, polling `checkpoint` before each 64 KiB read.
pub fn file_fingerprint_checked(
    path: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<String, String> {
    file_fingerprint_typed(path, checkpoint).map_err(String::from)
}

fn file_fingerprint_typed(
    path: &Path,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<String, ReadFailure> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let before = file.metadata().map_err(|e| e.to_string())?;
    if !before.is_file() {
        return Err(ReadFailure::Message(
            "journal.cli.describe.pipeline.retry.input.regular",
        ));
    }
    let mut hash = Sha256::new();
    let mut bytes = [0_u8; 65536];
    loop {
        checkpoint()?;
        let count = file.read(&mut bytes).map_err(|e| e.to_string())?;
        if count == 0 {
            break;
        }
        hash.update(&bytes[..count]);
    }
    let after = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if before.len() != after.len()
        || before.modified().map_err(|e| e.to_string())?
            != after.modified().map_err(|e| e.to_string())?
    {
        return Err(ReadFailure::Message(
            "journal.cli.describe.pipeline.retry.input.changed",
        ));
    }
    Ok(format!("{:x}", hash.finalize()))
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Attempt {
    pub cause: String,
    pub input: String,
    pub reason: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Record {
    version: u32,
    pub unit: Unit,
    pub held: bool,
    pub reason: String,
    pub input: String,
    pub owner: Option<String>,
    pub consumed: BTreeSet<String>,
    pub attempt: Option<Attempt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attempt_added_causes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    attempt_prior_input: Option<String>,
    #[serde(default)]
    failure_count: u32,
    #[serde(default)]
    first_failure_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_retry_ms: Option<i64>,
    // A returned camera grant is still held. Its rest is independent of
    // transient failure counts and must survive a new discovery process.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub camera_retry_after_ms: Option<i64>,
    // Only permission checks need the journal to verify a published Glow.
    // Listing records and updating unrelated fields must not read media.
    #[serde(skip)]
    journal: PathBuf,
}

/// Entries are explicit shipped fixes, not an application-version reset.
pub struct DeclaredFix {
    pub id: &'static str,
    pub reason: &'static str,
    pub introduced: &'static str,
    /// When `Some`, scopes the fix to `Unit::Raw` records for this handler
    /// (for example `"transcribe"`) and permits one re-entry even on a data
    /// verdict when the classifier itself changed.
    pub raw_handler: Option<&'static str>,
    pub glow_only: bool,
}

/// A change that fixes a failure class declares it here, keyed on the reason
/// code the held records carry and the version that first ships the fix.
/// Without an entry, work set aside for that reason stays set aside on every
/// journal until its input changes or the owner asks. Entries are permanent:
/// a journal that updates later still owes its held work one attempt.
pub const DECLARED_FIXES: &[DeclaredFix] = &[
    DeclaredFix {
        // Screen read a long terminal segment in batches that shared one output
        // allowance; it now reads the sampled terminal reading in one request.
        id: "screen-terminal-reading",
        reason: "incomplete_json_length",
        introduced: "2.0.61",
        raw_handler: None,
        glow_only: false,
    },
    DeclaredFix {
        id: "spp-proof-before-appraisal",
        reason: "attestation_failed",
        introduced: "2.0.64",
        raw_handler: None,
        glow_only: false,
    },
    DeclaredFix {
        // Empty and header-only audio stubs previously failed as corrupt_input;
        // transcribe now publishes empty/no_decodable_audio for them.
        id: "transcribe-empty-audio-stubs",
        reason: "corrupt_input",
        introduced: "2.0.88",
        raw_handler: Some("transcribe"),
        glow_only: false,
    },
    DeclaredFix {
        // A crowded segment's entity list had no bound and ran past the talent's
        // output budget; the list now stops at 16 so the answer can close.
        id: "bounded-detection-list",
        reason: "incomplete_json_length",
        introduced: "2.0.103",
        raw_handler: None,
        glow_only: false,
    },
    DeclaredFix {
        // A busy calendar screen could list 40 events, about twice what its
        // output budget holds; the list now stops at 16. Describe holds every
        // failed frame as analysis_failed, so this is scoped to describe.
        id: "bounded-calendar-events",
        reason: "analysis_failed",
        introduced: "2.0.103",
        raw_handler: Some("describe"),
        glow_only: false,
    },
    DeclaredFix {
        // A text screen reading that ran to its output ceiling was refused and
        // retried; on one screen that is a loop, and describe now keeps what it
        // read, with a repeated line written once.
        id: "ceiling-markdown-kept",
        reason: "analysis_failed",
        introduced: "2.0.103",
        raw_handler: Some("describe"),
        glow_only: false,
    },
    DeclaredFix {
        id: "glow-segment-inventory",
        reason: "talent_stage_failed",
        introduced: "2.0.109",
        raw_handler: None,
        glow_only: true,
    },
    DeclaredFix {
        id: "glow-front-observations",
        reason: "analysis_failed",
        introduced: "2.0.109",
        raw_handler: Some("depict"),
        glow_only: true,
    },
    DeclaredFix {
        // A reading that mentioned a screen in the scene was refused as if it
        // had called the photo a screen; only the second is refused now. First
        // shipped after 2.0.122, the version of the tree it landed on.
        id: "glow-screens-in-scene",
        reason: "analysis_failed",
        introduced: "2.0.122",
        raw_handler: Some("depict"),
        glow_only: true,
    },
    DeclaredFix {
        // On Windows, every face check of a camera frame was refused at
        // startup, which held the whole frame. First shipped after 2.0.126, the
        // version of the tree it landed on.
        id: "glow-faces-refused-at-start",
        reason: "analysis_failed",
        introduced: "2.0.126",
        raw_handler: Some("depict"),
        glow_only: true,
    },
    DeclaredFix {
        // Parakeet used to reject a whole transcript on a standalone word
        // boundary. Older failures only identify the inference stage.
        id: "parakeet-empty-word-boundary",
        reason: "inference_error",
        introduced: "2.0.128",
        raw_handler: Some("transcribe"),
        glow_only: false,
    },
];

fn glow_fix_target(journal: &Path, unit: &Unit, reason: &str) -> bool {
    use solstone_core_segment::glow;
    if !glow::ENABLED {
        return false;
    }
    match (unit, reason) {
        (Unit::Segment { talent, .. }, "talent_stage_failed") if talent == "entities:detection" => {
            unit.segment_directory(journal)
                .ok()
                .and_then(|dir| glow::load(&dir))
                .is_some()
        }
        (
            Unit::Raw {
                handler, output, ..
            },
            "analysis_failed",
        ) if handler == "depict" && output.ends_with(".gtext") => unit
            .segment_directory(journal)
            .ok()
            .and_then(|dir| glow::input(&dir.join(output).with_extension("gframe")))
            .is_some_and(|item| matches!(item.kind.as_str(), "front" | "rear")),
        _ => false,
    }
}

impl DeclaredFix {
    fn applies_to(&self, unit: &Unit, reason: &str) -> bool {
        if self.reason != reason || !fix_available(self) {
            return false;
        }
        match self.raw_handler {
            Some(expected) => matches!(unit, Unit::Raw { handler, .. } if handler == expected),
            None => !data_verdict(reason),
        }
    }
}

fn fix_available(fix: &DeclaredFix) -> bool {
    let version = |text: &str| -> Option<[u64; 3]> {
        let values = text
            .split('.')
            .map(str::parse)
            .collect::<Result<Vec<u64>, _>>()
            .ok()?;
        values.try_into().ok()
    };
    version(fix.introduced)
        .zip(version(env!("CARGO_PKG_VERSION")))
        .is_some_and(|(introduced, running)| introduced <= running)
}

fn data_verdict(reason: &str) -> bool {
    matches!(reason, "corrupt_input" | "no_audio_stream")
}

fn input_cause(input: &str) -> String {
    format!("input:{input}")
}

const TRANSIENT_ESCALATE_MIN_FAILURES: u32 = 5;
const TRANSIENT_ESCALATE_MIN_ELAPSED_MS: i64 = 7_200_000;

fn transient_retry_backoff_ms(failure_count: u32) -> i64 {
    match failure_count {
        0 | 1 => 120_000,
        2 => 300_000,
        3 => 900_000,
        4 => 1_800_000,
        _ => 3_600_000,
    }
}

pub fn transient_retry_cause(failure_count: u32) -> String {
    format!("transient:{failure_count}")
}

pub fn parse_transient_retry_cause(cause: &str) -> Option<u32> {
    let raw = cause.strip_prefix("transient:")?;
    if raw.is_empty() || !raw.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    raw.parse::<u32>().ok().filter(|&count| count > 0)
}

fn is_pure_transient_retry(record: &Record) -> bool {
    !record.held
        && record.next_retry_ms.is_some()
        && record.owner.is_none()
        && record.attempt.is_none()
        && record.attempt_added_causes.is_empty()
        && record.attempt_prior_input.is_none()
        && record.consumed.len() == 1
        && record.consumed.contains(&input_cause(&record.input))
}

impl Record {
    pub fn failure_count(&self) -> u32 {
        self.failure_count
    }

    pub fn first_failure_ms(&self) -> Option<i64> {
        self.first_failure_ms
    }

    pub fn is_pending_transient_retry(&self) -> bool {
        !self.held && self.next_retry_ms.is_some()
    }

    pub fn camera_resting(&self, now_ms: i64) -> bool {
        self.camera_retry_after_ms.is_some_and(|due| now_ms < due)
    }

    pub fn pending_retry_due(&self, now_ms: i64) -> Option<u32> {
        if !self.held && self.next_retry_ms.is_some_and(|due| now_ms >= due) {
            Some(self.failure_count)
        } else {
            None
        }
    }

    /// Read-only eligibility. The owning reader supplies current relevant
    /// inputs; an unreadable input must never be represented as a new digest.
    pub fn permission(&self, input: &str, fixes: &[DeclaredFix]) -> Option<Attempt> {
        self.permission_with(input, fixes, || {
            glow_fix_target(&self.journal, &self.unit, &self.reason)
        })
    }

    /// The discovery pass already has the published camera-frame set. The
    /// writer still verifies the live source before consuming a grant.
    pub fn camera_frame_permission(&self, input: &str) -> Option<Attempt> {
        self.permission_with(input, DECLARED_FIXES, || {
            matches!(&self.unit,
            Unit::Raw { handler, output, .. } if handler == "depict" && output.ends_with(".gtext"))
        })
    }

    fn permission_with(
        &self,
        input: &str,
        fixes: &[DeclaredFix],
        glow_target: impl Fn() -> bool,
    ) -> Option<Attempt> {
        if !self.held || input.is_empty() {
            return None;
        }
        let changed = input != self.input;
        let data = data_verdict(&self.reason);
        let mut causes = Vec::new();
        if !data || changed {
            if let Some(owner) = &self.owner {
                causes.push(format!("owner:{owner}"));
            }
            if changed {
                causes.push(input_cause(input));
            }
        }
        causes.extend(
            fixes
                .iter()
                .filter(|fix| {
                    fix.applies_to(&self.unit, &self.reason)
                        && !self.consumed.contains(&format!("fix:{}", fix.id))
                        && (!fix.glow_only || glow_target())
                })
                .map(|fix| format!("fix:{}", fix.id)),
        );
        causes
            .into_iter()
            .find(|cause| !self.consumed.contains(cause))
            .map(|cause| Attempt {
                cause,
                input: input.into(),
                reason: self.reason.clone(),
            })
    }
}

fn directory(journal: &Path) -> PathBuf {
    journal.join("health/work-retry")
}

fn records_lock_base(journal: &Path) -> PathBuf {
    directory(journal).join("records")
}

fn execution_claims_lock_base(journal: &Path) -> PathBuf {
    directory(journal).join("execution-claims")
}

fn claims_directory(journal: &Path) -> PathBuf {
    directory(journal).join("claims")
}

fn execution_claim_base(journal: &Path, id: &str) -> PathBuf {
    claims_directory(journal).join(format!("{id}.execution"))
}

const EXECUTION_CLAIM_DROP_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(250);

fn path(journal: &Path, id: &str) -> Result<PathBuf, ReadFailure> {
    if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ReadFailure::InvalidId);
    }
    Ok(directory(journal).join(format!("{id}.json")))
}

pub fn read(journal: &Path, id: &str) -> Result<Option<Record>, String> {
    read_in(journal, id, ENGLISH)
}

pub fn read_in(journal: &Path, id: &str, locale: &str) -> Result<Option<Record>, String> {
    read_typed(journal, id).map_err(|error| match error {
        ReadFailure::InvalidDay | ReadFailure::InvalidUnit => error.render(ENGLISH),
        _ => error.render(locale),
    })
}

pub fn read_typed(journal: &Path, id: &str) -> Result<Option<Record>, ReadFailure> {
    let bytes = match std::fs::read(path(journal, id)?) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(ReadFailure::Io(e.to_string())),
    };
    let mut record: Record =
        serde_json::from_slice(&bytes).map_err(|e| ReadFailure::Io(e.to_string()))?;
    if record.version != 1
        || record.unit.id_typed()? != id
        || record.input.is_empty()
        || record.reason.is_empty()
        || record
            .owner
            .as_ref()
            .is_some_and(|id| id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()))
        || !record.consumed.contains(&input_cause(&record.input))
        || record.attempt.as_ref().is_some_and(|attempt| {
            !record.consumed.contains(&attempt.cause) || attempt.input != record.input
        })
        || (record.held && record.next_retry_ms.is_some())
        || (!record.held
            && record.next_retry_ms.is_some()
            && (record.failure_count == 0
                || record.first_failure_ms.is_none()
                || record.attempt.is_some()))
    {
        return Err(ReadFailure::Unrecognized);
    }
    record.journal = journal.to_owned();
    Ok(Some(record))
}

enum RecordMutation {
    Write,
    Keep,
    Remove,
}

fn update<T>(
    locale: &str,
    journal: &Path,
    unit: &Unit,
    mutate: impl FnOnce(&mut Option<Record>) -> Result<T, String>,
) -> Result<T, String> {
    update_checked_in(journal, unit, &|| Ok(()), mutate, locale)
}

fn update_checked<T>(
    journal: &Path,
    unit: &Unit,
    checkpoint: &dyn Fn() -> Result<(), String>,
    mutate: impl FnOnce(&mut Option<Record>) -> Result<T, String>,
) -> Result<T, String> {
    update_checked_in(journal, unit, checkpoint, mutate, ENGLISH)
}

fn update_checked_in<T>(
    journal: &Path,
    unit: &Unit,
    checkpoint: &dyn Fn() -> Result<(), String>,
    mutate: impl FnOnce(&mut Option<Record>) -> Result<T, String>,
    locale: &str,
) -> Result<T, String> {
    mutate_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            let before = slot.clone();
            let result = mutate(slot)?;
            let action = if slot.is_some() && *slot != before {
                RecordMutation::Write
            } else {
                RecordMutation::Keep
            };
            Ok((action, result))
        },
        locale,
    )
}

fn mutate_checked_in<T>(
    journal: &Path,
    unit: &Unit,
    checkpoint: &dyn Fn() -> Result<(), String>,
    mutate: impl FnOnce(&mut Option<Record>) -> Result<(RecordMutation, T), String>,
    locale: &str,
) -> Result<T, String> {
    let id = unit.id_typed().map_err(|error| error.render(locale))?;
    let path = path(journal, &id).map_err(|e| e.render(locale))?;
    std::fs::create_dir_all(directory(journal)).map_err(|e| e.to_string())?;
    let _lock = hold_lock(records_lock_base(journal), LockOptions::default())
        .map_err(|error| solstone_core_journal_io::cli_diagnostics::lock_detail(locale, &error))?;
    checkpoint()?;
    let mut record = read_in(journal, &id, locale)?;
    let (action, result) = mutate(&mut record)?;
    match action {
        RecordMutation::Write => {
            if let Some(record) = record {
                checkpoint()?;
                write_json(path, &record, JsonWriteOptions::default()).map_err(|error| {
                    solstone_core_journal_io::cli_diagnostics::atomic_message(&error).render(locale)
                })?;
            }
        }
        RecordMutation::Keep => {}
        RecordMutation::Remove => {
            checkpoint()?;
            #[expect(
                clippy::disallowed_methods,
                reason = "system internal: remove resolved or dismissed pure transient work-retry record"
            )]
            remove_file_immediate(&path).map_err(|e| e.to_string())?;
        }
    }
    Ok(result)
}

/// Seed legacy evidence conservatively. Repeated discovery cannot reset an
/// attempt or adopt changed input as its baseline. Owning writers use finish.
pub fn observe_held(journal: &Path, unit: &Unit, reason: &str, input: &str) -> Result<(), String> {
    observe_held_checked(journal, unit, reason, input, &|| Ok(()))
}

pub fn observe_held_checked(
    journal: &Path,
    unit: &Unit,
    reason: &str,
    input: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    observe_held_checked_in(journal, unit, reason, input, checkpoint, ENGLISH)
}

fn observe_held_checked_in(
    journal: &Path,
    unit: &Unit,
    reason: &str,
    input: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
    locale: &str,
) -> Result<(), String> {
    checkpoint()?;
    if reason.is_empty() || input.is_empty() {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.reprocess.retry.missing.evidence",
            &[],
        ));
    }
    let id = unit.id_typed().map_err(|error| error.render(locale))?;
    if let Some(record) = read_in(journal, &id, locale)?
        && record.held
        && record.reason == reason
        && record.next_retry_ms.is_none()
    {
        return Ok(());
    }
    update_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            if let Some(record) = slot {
                record.reason = reason.into();
                record.next_retry_ms = None;
                if !record.held {
                    record.held = true;
                    record.input = input.into();
                    record.consumed.insert(input_cause(input));
                }
            } else {
                *slot = Some(Record {
                    version: 1,
                    unit: unit.clone(),
                    held: true,
                    reason: reason.into(),
                    input: input.into(),
                    owner: None,
                    consumed: BTreeSet::from([input_cause(input)]),
                    attempt: None,
                    attempt_added_causes: Vec::new(),
                    attempt_prior_input: None,
                    failure_count: 0,
                    first_failure_ms: None,
                    next_retry_ms: None,
                    camera_retry_after_ms: None,
                    journal: journal.to_owned(),
                });
            }
            Ok(())
        },
        locale,
    )
}

/// Independent failures remain observable if a sibling record is malformed.
pub fn list(journal: &Path) -> (Vec<Record>, Vec<String>) {
    let (held, _, errors) = list_with_pending(journal);
    (held, errors)
}

/// Read `health/work-retry/` in a single scan, returning `(held, pending_transient, errors)`,
/// each sorted newest-day-first. Held records match [`list`]; pending transient records
/// are unheld records scheduled for automatic retry.
pub fn list_with_pending(journal: &Path) -> (Vec<Record>, Vec<Record>, Vec<String>) {
    let entries = match std::fs::read_dir(directory(journal)) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (vec![], vec![], vec![]),
        Err(e) => return (vec![], vec![], vec![e.to_string()]),
    };
    let mut held = Vec::new();
    let mut pending = Vec::new();
    let mut errors = Vec::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                errors.push(e.to_string());
                continue;
            }
        };
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        match read(journal, id) {
            Ok(Some(record)) if listed(&record) => held.push(record),
            Ok(Some(record)) if record.is_pending_transient_retry() => pending.push(record),
            Ok(_) => {}
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    held.sort_by(|a, b| b.unit.day().cmp(a.unit.day()));
    pending.sort_by(|a, b| b.unit.day().cmp(a.unit.day()));
    (held, pending, errors)
}

/// Whether [`list`] shows a record: held work, never a retired daily talent's.
fn listed(record: &Record) -> bool {
    record.held
        && !matches!(&record.unit, Unit::Daily { talent, .. }
            if crate::daily_coverage::RETIRED_DAILY_TALENTS.contains(&talent.as_str()))
}

/// As [`list`], for the named records only: what a surface showing those
/// units needs, without reading every record in the journal. A name that is
/// not a record id, or has no record, is left out; an unreadable record is
/// an error, as in [`list`].
pub fn list_named<'a>(
    journal: &Path,
    ids: impl IntoIterator<Item = &'a str>,
) -> (Vec<Record>, Vec<String>) {
    let mut records = Vec::new();
    let mut errors = Vec::new();
    for id in ids.into_iter().collect::<BTreeSet<_>>() {
        let Ok(path) = path(journal, id) else {
            continue;
        };
        match read(journal, id) {
            Ok(Some(record)) if listed(&record) => records.push(record),
            Ok(_) => {}
            Err(e) => errors.push(format!("{}: {e}", path.display())),
        }
    }
    records.sort_by(|a, b| b.unit.day().cmp(a.unit.day()));
    (records, errors)
}

/// Exclusive execution claim for one retry-tracked unit.
///
/// Releasing the guard drops its OS lock handle and unlinks its per-unit claim
/// sidecar under the persistent coordinator lock so completed work does not
/// accumulate lock files.
#[derive(Debug)]
pub struct ExecutionClaim {
    inner: Option<solstone_core_journal_io::FileLock>,
    work_retry_dir: PathBuf,
    coord_lock_base: PathBuf,
    sidecar_path: PathBuf,
}

impl ExecutionClaim {
    fn noop() -> Self {
        Self {
            inner: None,
            work_retry_dir: PathBuf::new(),
            coord_lock_base: PathBuf::new(),
            sidecar_path: PathBuf::new(),
        }
    }
}

impl Drop for ExecutionClaim {
    fn drop(&mut self) {
        let Some(inner) = self.inner.take() else {
            return;
        };
        let dir_present =
            std::fs::symlink_metadata(&self.work_retry_dir).is_ok_and(|metadata| metadata.is_dir());
        let sidecar_present = matches!(path_lexists(&self.sidecar_path), Ok(true));
        if read_only_locks_enabled() || !dir_present || !sidecar_present {
            drop(inner);
            return;
        }
        let coord = hold_lock(
            &self.coord_lock_base,
            LockOptions {
                timeout: EXECUTION_CLAIM_DROP_TIMEOUT,
                ..LockOptions::default()
            },
        );
        // Release the per-unit OS handle before unlinking so Windows holds zero
        // open handles on the claim file while the coordinator lock holds exclusion.
        drop(inner);
        let Ok(_coord) = coord else {
            return;
        };
        #[expect(
            clippy::disallowed_methods,
            reason = "system internal: remove released work-retry execution claim sidecar"
        )]
        let _ = remove_file_immediate(&self.sidecar_path);
    }
}

/// Why acquiring a unit's non-blocking execution claim failed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutionClaimError {
    /// Another worker currently holds this unit's zero-timeout per-unit claim lock.
    Busy(String),
    /// Coordinator lock timeout, validation error, or filesystem failure.
    Failed(String),
}

impl std::fmt::Display for ExecutionClaimError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Busy(detail) | Self::Failed(detail) => formatter.write_str(detail),
        }
    }
}

impl std::error::Error for ExecutionClaimError {}

/// Generic talent execution exclusion. Daily and native writers use their
/// existing domain claims. Never hold the record lock while acquiring it.
pub fn execution_claim(journal: &Path, unit: &Unit) -> Result<ExecutionClaim, String> {
    execution_claim_typed(journal, unit).map_err(|error| error.to_string())
}

/// Typed variant of [`execution_claim`] distinguishing per-unit contention
/// (`ExecutionClaimError::Busy`) from coordinator or filesystem errors.
pub fn execution_claim_typed(
    journal: &Path,
    unit: &Unit,
) -> Result<ExecutionClaim, ExecutionClaimError> {
    let id = unit.id().map_err(ExecutionClaimError::Failed)?;
    if read_only_locks_enabled() {
        return Ok(ExecutionClaim::noop());
    }
    let work_retry_dir = directory(journal);
    let coord_lock_base = execution_claims_lock_base(journal);
    let _coord = hold_lock(&coord_lock_base, LockOptions::default())
        .map_err(|e| ExecutionClaimError::Failed(e.to_string()))?;
    std::fs::create_dir_all(claims_directory(journal))
        .map_err(|e| ExecutionClaimError::Failed(e.to_string()))?;
    let claim_base = execution_claim_base(journal, &id);
    let sidecar_path = claims_directory(journal).join(format!("{id}.execution.lock"));
    let inner = hold_lock(
        &claim_base,
        LockOptions {
            timeout: std::time::Duration::ZERO,
            ..LockOptions::default()
        },
    )
    .map_err(|e| match e {
        LockError::Timeout(_) => ExecutionClaimError::Busy(e.to_string()),
        other => ExecutionClaimError::Failed(other.to_string()),
    })?;
    Ok(ExecutionClaim {
        inner: Some(inner),
        work_retry_dir,
        coord_lock_base,
        sidecar_path,
    })
}

pub fn request(journal: &Path, unit: &Unit) -> Result<String, String> {
    request_in(journal, unit, ENGLISH)
}

fn request_in(journal: &Path, unit: &Unit, locale: &str) -> Result<String, String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    let id: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    update(locale, journal, unit, |slot| {
        let record = slot.as_mut().filter(|r| r.held).ok_or_else(|| {
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.reprocess.retry.no.longer.held",
                &[],
            )
        })?;
        record.owner = Some(id.clone());
        Ok(())
    })?;
    Ok(id)
}

/// Expand an existing durable day intent once for this unit. Repeated scans
/// must not turn the same owner ask into fresh permission after consumption.
pub fn request_with_id(journal: &Path, unit: &Unit, id: &str) -> Result<(), String> {
    request_with_id_checked(journal, unit, id, &|| Ok(()))
}

pub fn request_with_id_checked(
    journal: &Path,
    unit: &Unit,
    id: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    if id.len() != 32 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid owner retry identity".into());
    }
    let uid = unit.id_typed().map_err(|error| error.render(ENGLISH))?;
    let owner_cause = format!("owner:{id}");
    if let Some(record) = read_in(journal, &uid, ENGLISH)?
        && record.held
        && record.attempt.is_none()
        && (record.owner.as_deref() == Some(id) || record.consumed.contains(&owner_cause))
    {
        return Ok(());
    }
    update_checked(journal, unit, checkpoint, |slot| {
        let record = slot
            .as_mut()
            .filter(|r| r.held)
            .ok_or("unit is no longer held")?;
        if record
            .owner
            .as_ref()
            .is_none_or(|owner| record.consumed.contains(&format!("owner:{owner}")))
            && !record.consumed.contains(&format!("owner:{id}"))
        {
            record.owner = Some(id.to_owned());
        }
        Ok(())
    })
}

/// Call only under the unit's execution claim, after re-reading its failure
/// and inputs. Persisted consumption precedes all model or publication work.
pub fn consume(
    journal: &Path,
    unit: &Unit,
    selected: &Attempt,
    reason: &str,
    input: &str,
    fixes: &[DeclaredFix],
) -> Result<(), String> {
    consume_checked(journal, unit, selected, reason, input, fixes, &|| Ok(()))
}

pub fn consume_checked(
    journal: &Path,
    unit: &Unit,
    selected: &Attempt,
    reason: &str,
    input: &str,
    fixes: &[DeclaredFix],
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    consume_checked_in(
        journal, unit, selected, reason, input, fixes, checkpoint, ENGLISH,
    )
}

#[allow(clippy::too_many_arguments)]
fn consume_checked_in(
    journal: &Path,
    unit: &Unit,
    selected: &Attempt,
    reason: &str,
    input: &str,
    fixes: &[DeclaredFix],
    checkpoint: &dyn Fn() -> Result<(), String>,
    locale: &str,
) -> Result<(), String> {
    // Read the publication under the caller's execution claim, outside
    // the journal-wide records lock. Recheck the ledger inside the lock.
    let glow_target = fixes
        .iter()
        .any(|fix| fix.glow_only && fix.applies_to(unit, reason))
        && glow_fix_target(journal, unit, reason);
    update_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            let record = slot.as_mut().ok_or_else(|| {
                solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.describe.pipeline.retry.evidence.missing",
                    &[],
                )
            })?;
            if reason != record.reason
                || selected.reason != reason
                || selected.input != input
                || record
                    .permission_with(input, fixes, || glow_target)
                    .as_ref()
                    != Some(selected)
            {
                return Err(solstone_core_cli_copy::render_for(
                    locale,
                    "journal.cli.think.retry.permission.changed",
                    &[],
                ));
            }
            let mut added_causes = Vec::new();
            let mut record_cause = |cause: String| {
                if record.consumed.insert(cause.clone()) {
                    added_causes.push(cause);
                }
            };
            record_cause(selected.cause.clone());
            // One attempt satisfies all currently available causes for these
            // inputs. Otherwise an owner ask plus changed input could run twice.
            record_cause(input_cause(input));
            for fix in fixes.iter().filter(|fix| {
                fix.applies_to(&record.unit, reason) && (!fix.glow_only || glow_target)
            }) {
                record_cause(format!("fix:{}", fix.id));
            }
            let prior_input = (record.input != input).then(|| record.input.clone());
            record.input = input.into();
            record.camera_retry_after_ms = None;
            record.attempt = Some(selected.clone());
            record.attempt_added_causes = added_causes;
            record.attempt_prior_input = prior_input;
            Ok(())
        },
        locale,
    )
}

/// The caller has observed the actual writer's terminal outcome. A newer owner
/// request survives; terminal bookkeeping never certifies an output current.
pub fn finish(
    journal: &Path,
    unit: &Unit,
    attempt: &Attempt,
    remaining_reason: Option<&str>,
) -> Result<(), String> {
    finish_checked(journal, unit, attempt, remaining_reason, &|| Ok(()))
}

pub fn finish_checked(
    journal: &Path,
    unit: &Unit,
    attempt: &Attempt,
    remaining_reason: Option<&str>,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    update_checked(journal, unit, checkpoint, |slot| {
        let record = slot.as_mut().ok_or("missing retry evidence")?;
        if record.attempt.as_ref() != Some(attempt) {
            return Ok(());
        }
        record.attempt = None;
        record.attempt_added_causes.clear();
        record.attempt_prior_input = None;
        if record
            .owner
            .as_ref()
            .is_some_and(|id| attempt.cause == format!("owner:{id}"))
        {
            record.owner = None;
        }
        record.held = remaining_reason.is_some();
        record.next_retry_ms = None;
        if let Some(reason) = remaining_reason {
            record.reason = reason.into();
        }
        Ok(())
    })
}

/// Finish a consumed held-unit retry attempt that deferred on transient
/// contention by transitioning it to a bounded pending transient retry while
/// keeping its consumed cause so the owner ask cannot spin.
pub fn finish_as_transient_retry_checked(
    journal: &Path,
    unit: &Unit,
    attempt: &Attempt,
    reason: &str,
    now_ms: i64,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    if reason.is_empty() {
        return Err(solstone_core_cli_copy::render_for(
            ENGLISH,
            "journal.cli.reprocess.retry.missing.evidence",
            &[],
        ));
    }
    mutate_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            let Some(record) = slot.as_mut() else {
                return Ok((RecordMutation::Keep, ()));
            };
            if record.attempt.as_ref() != Some(attempt) {
                return Ok((RecordMutation::Keep, ()));
            }
            record.attempt = None;
            record.attempt_added_causes.clear();
            record.attempt_prior_input = None;
            if record
                .owner
                .as_ref()
                .is_some_and(|id| attempt.cause == format!("owner:{id}"))
            {
                record.owner = None;
            }
            record.held = false;
            record.reason = reason.into();
            record.failure_count = 1;
            record.first_failure_ms = Some(now_ms);
            record.next_retry_ms = Some(now_ms.saturating_add(transient_retry_backoff_ms(1)));
            Ok((RecordMutation::Write, ()))
        },
        ENGLISH,
    )
}

/// Record one transient contention failure on an automatic retry-tracked unit.
/// Returns `Ok(true)` if the record is now held (either already held or freshly
/// escalated after hitting the failure and elapsed-time cap).
pub fn record_transient_retry_checked(
    journal: &Path,
    unit: &Unit,
    input: &str,
    reason: &str,
    now_ms: i64,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, String> {
    checkpoint()?;
    if reason.is_empty() || input.is_empty() {
        return Err(solstone_core_cli_copy::render_for(
            ENGLISH,
            "journal.cli.reprocess.retry.missing.evidence",
            &[],
        ));
    }
    mutate_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            if let Some(record) = slot.as_mut() {
                if record.held {
                    return Ok((RecordMutation::Keep, true));
                }
                if record.input != input {
                    let was_pure = is_pure_transient_retry(record);
                    record.failure_count = 0;
                    record.first_failure_ms = None;
                    record.input = input.into();
                    if was_pure {
                        record.consumed = BTreeSet::from([input_cause(input)]);
                    } else {
                        record.consumed.insert(input_cause(input));
                    }
                }
                record.reason = reason.into();
                record.failure_count = record.failure_count.saturating_add(1);
                let first = *record.first_failure_ms.get_or_insert(now_ms);
                let escalate = record.failure_count >= TRANSIENT_ESCALATE_MIN_FAILURES
                    && now_ms.saturating_sub(first) >= TRANSIENT_ESCALATE_MIN_ELAPSED_MS;
                if escalate {
                    record.held = true;
                    record.next_retry_ms = None;
                } else {
                    record.held = false;
                    record.next_retry_ms = Some(
                        now_ms.saturating_add(transient_retry_backoff_ms(record.failure_count)),
                    );
                }
                return Ok((RecordMutation::Write, record.held));
            }
            let backoff = transient_retry_backoff_ms(1);
            *slot = Some(Record {
                version: 1,
                unit: unit.clone(),
                held: false,
                reason: reason.into(),
                input: input.into(),
                owner: None,
                consumed: BTreeSet::from([input_cause(input)]),
                attempt: None,
                attempt_added_causes: Vec::new(),
                attempt_prior_input: None,
                failure_count: 1,
                first_failure_ms: Some(now_ms),
                next_retry_ms: Some(now_ms.saturating_add(backoff)),
                camera_retry_after_ms: None,
                journal: journal.to_owned(),
            });
            Ok((RecordMutation::Write, false))
        },
        ENGLISH,
    )
}

/// Push an existing pending transient retry's `next_retry_ms` forward without
/// altering its failure count, elapsed window, or held state.
pub fn postpone_pending_transient_retry_checked(
    journal: &Path,
    unit: &Unit,
    target_next_retry_ms: i64,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    if read_only_locks_enabled() {
        return Ok(());
    }
    match read(journal, &unit.id()?)? {
        Some(record)
            if record.is_pending_transient_retry()
                && record
                    .next_retry_ms
                    .is_some_and(|due| target_next_retry_ms > due) => {}
        _ => return Ok(()),
    }
    mutate_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            let Some(record) = slot.as_mut() else {
                return Ok((RecordMutation::Keep, ()));
            };
            if record.is_pending_transient_retry()
                && record
                    .next_retry_ms
                    .is_some_and(|due| target_next_retry_ms > due)
            {
                record.next_retry_ms = Some(target_next_retry_ms);
                Ok((RecordMutation::Write, ()))
            } else {
                Ok((RecordMutation::Keep, ()))
            }
        },
        ENGLISH,
    )
}

/// Dismiss a stale pending transient retry (deleted/missing segment or disabled
/// talent): pure transient records are removed from disk; non-pure records keep
/// their permission memory with `next_retry_ms` cleared.
pub fn dismiss_stale_transient_checked(
    journal: &Path,
    unit: &Unit,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    if read_only_locks_enabled() {
        return Ok(());
    }
    match read(journal, &unit.id()?)? {
        Some(record) if record.is_pending_transient_retry() => {}
        _ => return Ok(()),
    }
    mutate_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            let Some(record) = slot.as_mut() else {
                return Ok((RecordMutation::Keep, ()));
            };
            if !record.is_pending_transient_retry() {
                return Ok((RecordMutation::Keep, ()));
            }
            if is_pure_transient_retry(record) {
                return Ok((RecordMutation::Remove, ()));
            }
            record.next_retry_ms = None;
            record.failure_count = 0;
            record.first_failure_ms = None;
            Ok((RecordMutation::Write, ()))
        },
        ENGLISH,
    )
}

/// Stop setting aside a step whose recording is gone from the journal.
pub fn release_gone_checked(
    journal: &Path,
    unit: &Unit,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    reconcile_accepted_checked(journal, unit, checkpoint)
}

/// Release an uncommitted retry attempt when work deferred before publishing
/// any output (for example a missing speech prerequisite, post-attestation
/// capability mismatch, or superseded mid-flight language correction).
///
/// Restores only the causes added by this uncommitted attempt so the next wake
/// can re-enter without stranding or burning the retry grant.
pub fn release_uncommitted_attempt_checked(
    journal: &Path,
    unit: &Unit,
    attempt: &Attempt,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    update_checked(journal, unit, checkpoint, |slot| {
        let Some(record) = slot.as_mut() else {
            return Ok(());
        };
        if record.attempt.as_ref() != Some(attempt) {
            return Ok(());
        }
        record.attempt = None;
        if matches!(unit, Unit::Raw { handler,output,.. } if handler == "depict" && output.ends_with(".gtext"))
        {
            record.camera_retry_after_ms = Some(
                jiff::Timestamp::now()
                    .as_millisecond()
                    .saturating_add(60_000),
            );
        }
        for cause in record.attempt_added_causes.drain(..) {
            record.consumed.remove(&cause);
        }
        if let Some(prior_input) = record.attempt_prior_input.take() {
            record.input = prior_input;
        }
        // Preserve the invariant that `record.consumed` always records `record.input`.
        record.consumed.insert(input_cause(&record.input));
        Ok(())
    })
}

/// The domain owner has reconciled an accepted terminal receipt while holding
/// its execution claim. Acceptance stays in that domain's durable record.
pub fn reconcile_accepted(journal: &Path, unit: &Unit) -> Result<(), String> {
    reconcile_accepted_checked(journal, unit, &|| Ok(()))
}

pub fn reconcile_accepted_checked(
    journal: &Path,
    unit: &Unit,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    if read_only_locks_enabled() {
        return Ok(());
    }
    if read(journal, &unit.id()?)?.is_none() {
        return Ok(());
    }
    mutate_checked_in(
        journal,
        unit,
        checkpoint,
        |slot| {
            let Some(record) = slot.as_mut() else {
                return Ok((RecordMutation::Keep, ()));
            };
            if is_pure_transient_retry(record) {
                return Ok((RecordMutation::Remove, ()));
            }
            record.held = false;
            record.next_retry_ms = None;
            record.failure_count = 0;
            record.first_failure_ms = None;
            record.attempt = None;
            record.attempt_added_causes.clear();
            record.attempt_prior_input = None;
            if record
                .owner
                .as_ref()
                .is_some_and(|owner| record.consumed.contains(&format!("owner:{owner}")))
            {
                record.owner = None;
            }
            Ok((RecordMutation::Write, ()))
        },
        ENGLISH,
    )
}

/// Writer-owned floor disposition, outside prunable diagnostic logs. The
/// caller holds execution exclusion and supplies the input seen before work.
pub fn record_floor_outcome(
    journal: &Path,
    unit: &Unit,
    input: &str,
    failure: Option<&str>,
    now_ms: i64,
) -> Result<(), String> {
    record_floor_outcome_checked(journal, unit, input, failure, now_ms, &|| Ok(()))
}

pub fn record_floor_outcome_checked(
    journal: &Path,
    unit: &Unit,
    input: &str,
    failure: Option<&str>,
    now_ms: i64,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    // A run that did nothing wrong has nothing to record. Only an existing
    // record, from an earlier failure, needs its count reset.
    if failure.is_none() && read(journal, &unit.id()?)?.is_none() {
        checkpoint()?;
        return Ok(());
    }
    update_checked(journal, unit, checkpoint, |slot| {
        match failure {
            None => {
                if let Some(record) = slot {
                    record.held = false;
                    record.failure_count = 0;
                    record.first_failure_ms = None;
                    record.next_retry_ms = None;
                }
            }
            Some(reason) => {
                let record = slot.get_or_insert_with(|| Record {
                    version: 1,
                    unit: unit.clone(),
                    held: false,
                    reason: reason.into(),
                    input: input.into(),
                    owner: None,
                    consumed: BTreeSet::from([input_cause(input)]),
                    attempt: None,
                    attempt_added_causes: Vec::new(),
                    attempt_prior_input: None,
                    failure_count: 0,
                    first_failure_ms: None,
                    next_retry_ms: None,
                    camera_retry_after_ms: None,
                    journal: journal.to_owned(),
                });
                if record.input != input && !record.held {
                    record.failure_count = 0;
                    record.first_failure_ms = None;
                    record.input = input.into();
                    record.consumed.insert(input_cause(input));
                }
                record.reason = reason.into();
                record.failure_count = record.failure_count.saturating_add(1);
                let first = *record.first_failure_ms.get_or_insert(now_ms);
                record.held |=
                    record.failure_count >= 5 && now_ms.saturating_sub(first) >= 7_200_000;
                if record.held {
                    record.next_retry_ms = None;
                }
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "full-tests")]
    #[test]
    fn cancelled_retry_terminal_publication_after_record_lock_wait_and_positive_twins() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, mpsc};
        use std::time::Duration;
        for finishing in [false, true] {
            for cancel in [false, true] {
                let root = tempfile::tempdir().unwrap();
                let unit = unit();
                let id = unit.id().unwrap();
                observe_held(root.path(), &unit, "schema_invalid", "input-a").unwrap();
                request(root.path(), &unit).unwrap();
                let grant = read(root.path(), &id)
                    .unwrap()
                    .unwrap()
                    .permission("input-a", &[])
                    .unwrap();
                consume(root.path(), &unit, &grant, "schema_invalid", "input-a", &[]).unwrap();
                let path = path(root.path(), &id).unwrap();
                let before = std::fs::read(&path).unwrap();
                let held =
                    hold_lock(records_lock_base(root.path()), LockOptions::default()).unwrap();
                let cancelled = Arc::new(AtomicBool::new(false));
                let flag = cancelled.clone();
                let journal = root.path().to_path_buf();
                let (started, ready) = mpsc::channel();
                let (checkpoint, reached) = mpsc::channel();
                let worker = std::thread::spawn(move || {
                    started.send(()).unwrap();
                    let check = || {
                        checkpoint.send(()).unwrap();
                        if flag.load(Ordering::SeqCst) {
                            Err("cancelled".into())
                        } else {
                            Ok(())
                        }
                    };
                    if finishing {
                        finish_checked(&journal, &unit, &grant, None, &check)
                    } else {
                        record_floor_outcome_checked(
                            &journal,
                            &unit,
                            "input-a",
                            Some("transport"),
                            1,
                            &check,
                        )
                    }
                });
                ready.recv_timeout(Duration::from_secs(2)).unwrap();
                assert!(reached.recv_timeout(Duration::from_millis(100)).is_err());
                cancelled.store(cancel, Ordering::SeqCst);
                drop(held);
                let result = worker.join().unwrap();
                if cancel {
                    assert_eq!(result.unwrap_err(), "cancelled");
                    assert_eq!(std::fs::read(&path).unwrap(), before);
                } else {
                    result.unwrap();
                    assert_ne!(std::fs::read(&path).unwrap(), before);
                }
            }
        }
    }

    use super::*;
    #[test]
    fn floor_hold_outlives_logs_and_has_no_version_or_tick_reset() {
        let root = tempfile::tempdir().unwrap();
        let unit = Unit::Segment {
            day: "20260101".into(),
            stream: "desktop".into(),
            segment: "120000_300".into(),
            talent: "documents".into(),
            direct: false,
        };
        for index in 0..5 {
            record_floor_outcome(
                root.path(),
                &unit,
                "input",
                Some("schema_invalid"),
                index * 1_800_000,
            )
            .unwrap();
        }
        let record = read(root.path(), &unit.id().unwrap()).unwrap().unwrap();
        assert!(record.held);
        assert!(record.permission("input", DECLARED_FIXES).is_none());
        assert!(record.permission("changed", DECLARED_FIXES).is_some());
        // There are no diagnostic logs in this journal at all.
        assert!(!root.path().join("chronicle").exists());
        assert_eq!(list(root.path()).0.len(), 1);
    }

    #[test]
    fn a_clean_floor_run_leaves_no_record_and_resets_an_earlier_failure() {
        let root = tempfile::tempdir().unwrap();
        let unit = Unit::Segment {
            day: "20260101".into(),
            stream: "desktop".into(),
            segment: "120000_300".into(),
            talent: "documents".into(),
            direct: false,
        };
        let id = unit.id().unwrap();
        let record_path = path(root.path(), &id).unwrap();
        record_floor_outcome(root.path(), &unit, "input", None, 0).unwrap();
        assert!(read(root.path(), &id).unwrap().is_none());
        assert!(!record_path.exists());
        assert!(!record_path.with_extension("json.lock").exists());
        assert!(!directory(root.path()).exists());
        assert!(
            !records_lock_base(root.path())
                .with_extension("lock")
                .exists()
        );
        assert_eq!(
            record_floor_outcome_checked(root.path(), &unit, "input", None, 0, &|| Err(
                "cancelled".into()
            )),
            Err("cancelled".into())
        );

        record_floor_outcome(root.path(), &unit, "input", Some("schema_invalid"), 1).unwrap();
        let failed = read(root.path(), &id).unwrap().unwrap();
        assert_eq!(failed.reason, "schema_invalid");
        assert_eq!(failed.failure_count, 1);
        assert!(!failed.held);
        record_floor_outcome(root.path(), &unit, "input", None, 2).unwrap();
        let reset = read(root.path(), &id).unwrap().unwrap();
        assert_eq!(reset.failure_count, 0);
        assert_eq!(reset.first_failure_ms, None);
        assert!(!reset.held);
    }

    #[test]
    fn inference_failure_fix_targets_only_held_transcription() {
        let eligible = |handler: &str, reason: &str| {
            let unit = Unit::Raw {
                day: "20261028".into(),
                stream: "desktop".into(),
                segment: "104713_300".into(),
                handler: handler.into(),
                output: "audio.jsonl".into(),
                direct: false,
            };
            DECLARED_FIXES
                .iter()
                .any(|fix| fix.applies_to(&unit, reason))
        };
        assert!(eligible("transcribe", "inference_error"));
        assert!(!eligible("describe", "inference_error"));
        assert!(!eligible("transcribe", "invalid_json"));
    }

    #[test]
    fn declared_fixes_give_held_work_one_attempt_on_this_build() {
        for fix in DECLARED_FIXES {
            // Each fix gets its own journal: one attempt spends every fix that
            // applies to a record, so fixes sharing a reason would hide each other.
            let root = tempfile::tempdir().unwrap();
            assert!(fix_available(fix), "{} is not available", fix.id);
            // Glow fixes also require a published segment. The planner
            // exercises those grants with the feature enabled.
            if fix.glow_only {
                continue;
            }
            let unit = match fix.raw_handler {
                Some(handler) => Unit::Raw {
                    day: "20261028".into(),
                    stream: "watch".into(),
                    segment: "104713_1".into(),
                    handler: handler.into(),
                    output: "audio.jsonl".into(),
                    direct: false,
                },
                None => Unit::Segment {
                    day: "20261028".into(),
                    stream: "terminal".into(),
                    segment: "104713_300".into(),
                    talent: "screen".into(),
                    direct: false,
                },
            };
            let id = unit.id().unwrap();
            observe_held(root.path(), &unit, fix.reason, "input").unwrap();
            let grant = read(root.path(), &id)
                .unwrap()
                .unwrap()
                .permission("input", DECLARED_FIXES)
                .unwrap();
            // A fresh record names the first fix that shares this one's scope.
            let first = DECLARED_FIXES
                .iter()
                .find(|other| other.reason == fix.reason && other.raw_handler == fix.raw_handler)
                .unwrap();
            assert_eq!(grant.cause, format!("fix:{}", first.id));
            consume(
                root.path(),
                &unit,
                &grant,
                fix.reason,
                "input",
                DECLARED_FIXES,
            )
            .unwrap();
            finish(root.path(), &unit, &grant, Some(fix.reason)).unwrap();
            let again = read(root.path(), &id).unwrap().unwrap();
            assert!(again.held);
            assert!(again.permission("input", DECLARED_FIXES).is_none());
        }
    }

    #[test]
    fn a_length_hold_that_spent_an_earlier_fix_gets_one_attempt_from_the_bounded_list() {
        let root = tempfile::tempdir().unwrap();
        let unit = Unit::Segment {
            day: "20261207".into(),
            stream: "terminal".into(),
            segment: "104713_300".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let id = unit.id().unwrap();
        // A journal that ran an earlier build knew only the first fix.
        let earlier = &DECLARED_FIXES[..1];
        assert_eq!(earlier[0].id, "screen-terminal-reading");
        observe_held(root.path(), &unit, "incomplete_json_length", "input").unwrap();
        let spent = read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input", earlier)
            .unwrap();
        consume(
            root.path(),
            &unit,
            &spent,
            "incomplete_json_length",
            "input",
            earlier,
        )
        .unwrap();
        finish(root.path(), &unit, &spent, Some("incomplete_json_length")).unwrap();
        let held = read(root.path(), &id).unwrap().unwrap();
        assert!(held.permission("input", earlier).is_none());
        let grant = held.permission("input", DECLARED_FIXES).unwrap();
        assert_eq!(grant.cause, "fix:bounded-detection-list");
    }

    #[test]
    fn a_describe_hold_that_spent_the_calendar_fix_gets_one_attempt_from_the_ceiling_fix() {
        let root = tempfile::tempdir().unwrap();
        let unit = Unit::Raw {
            day: "20260729".into(),
            stream: "desktop".into(),
            segment: "145600_300".into(),
            handler: "describe".into(),
            output: "screen.jsonl".into(),
            direct: false,
        };
        let id = unit.id().unwrap();
        // A journal on 2.0.104 knew every fix up to the calendar bound.
        let position = DECLARED_FIXES
            .iter()
            .position(|fix| fix.id == "ceiling-markdown-kept")
            .unwrap();
        let earlier = &DECLARED_FIXES[..position];
        observe_held(root.path(), &unit, "analysis_failed", "input").unwrap();
        let spent = read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input", earlier)
            .unwrap();
        assert_eq!(spent.cause, "fix:bounded-calendar-events");
        consume(
            root.path(),
            &unit,
            &spent,
            "analysis_failed",
            "input",
            earlier,
        )
        .unwrap();
        finish(root.path(), &unit, &spent, Some("analysis_failed")).unwrap();
        let held = read(root.path(), &id).unwrap().unwrap();
        assert!(held.permission("input", earlier).is_none());
        let grant = held.permission("input", DECLARED_FIXES).unwrap();
        assert_eq!(grant.cause, "fix:ceiling-markdown-kept");
        consume(
            root.path(),
            &unit,
            &grant,
            "analysis_failed",
            "input",
            DECLARED_FIXES,
        )
        .unwrap();
        finish(root.path(), &unit, &grant, Some("analysis_failed")).unwrap();
        let held = read(root.path(), &id).unwrap().unwrap();
        assert!(held.permission("input", DECLARED_FIXES).is_none());
    }

    #[test]
    fn transcribe_scoped_data_verdict_fix_excludes_describe_and_owner_asks() {
        let root = tempfile::tempdir().unwrap();
        let transcribe = Unit::Raw {
            day: "20261122".into(),
            stream: "watch".into(),
            segment: "180302_1".into(),
            handler: "transcribe".into(),
            output: "audio.jsonl".into(),
            direct: false,
        };
        let describe = Unit::Raw {
            day: "20261122".into(),
            stream: "desktop".into(),
            segment: "180302_300".into(),
            handler: "describe".into(),
            output: "screen.jsonl".into(),
            direct: false,
        };
        observe_held(root.path(), &transcribe, "corrupt_input", "input-a").unwrap();
        observe_held(root.path(), &describe, "corrupt_input", "input-a").unwrap();
        request(root.path(), &transcribe).unwrap();
        request(root.path(), &describe).unwrap();

        // Describe corrupt_input stays held and never matches transcribe's fix.
        let describe_record = read(root.path(), &describe.id().unwrap()).unwrap().unwrap();
        assert!(
            describe_record
                .permission("input-a", DECLARED_FIXES)
                .is_none()
        );

        // An unscoped fix cannot punch through a data verdict.
        let unscoped = [DeclaredFix {
            id: "unscoped-corrupt",
            reason: "corrupt_input",
            introduced: "2.0.0",
            raw_handler: None,
            glow_only: false,
        }];
        let transcribe_record = read(root.path(), &transcribe.id().unwrap())
            .unwrap()
            .unwrap();
        assert!(transcribe_record.permission("input-a", &unscoped).is_none());

        // Transcribe corrupt_input gets the declared fix (not the owner ask), once.
        let grant = transcribe_record
            .permission("input-a", DECLARED_FIXES)
            .unwrap();
        assert_eq!(grant.cause, "fix:transcribe-empty-audio-stubs");
        consume(
            root.path(),
            &transcribe,
            &grant,
            "corrupt_input",
            "input-a",
            DECLARED_FIXES,
        )
        .unwrap();
        finish(root.path(), &transcribe, &grant, Some("corrupt_input")).unwrap();
        let after = read(root.path(), &transcribe.id().unwrap())
            .unwrap()
            .unwrap();
        assert!(after.held);
        assert!(after.permission("input-a", DECLARED_FIXES).is_none());
    }

    fn unit() -> Unit {
        Unit::Daily {
            day: "20260101".into(),
            talent: "summary".into(),
            facet: None,
        }
    }
    const FIXES: &[DeclaredFix] = &[DeclaredFix {
        id: "fixed-parser",
        reason: "schema_invalid",
        introduced: "2.0.0",
        raw_handler: None,
        glow_only: false,
    }];

    #[test]
    fn held_retries_of_a_retired_daily_talent_are_not_listed() {
        let root = tempfile::tempdir().unwrap();
        let daily = |talent: &str| Unit::Daily {
            day: "20260910".into(),
            talent: talent.into(),
            facet: None,
        };
        observe_held(root.path(), &daily("schedule"), "schema_invalid", "input-a").unwrap();
        observe_held(
            root.path(),
            &daily("morning_briefing"),
            "schema_invalid",
            "input-a",
        )
        .unwrap();
        let (records, errors) = list(root.path());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].unit, daily("morning_briefing"));
    }

    /// The health page names the records it shows. Reading only those must
    /// answer as the whole list does for them, and read nothing else.
    #[test]
    fn a_named_read_answers_as_the_list_does_for_the_named_units() {
        let root = tempfile::tempdir().unwrap();
        let daily = |talent: &str, day: &str| Unit::Daily {
            day: day.into(),
            talent: talent.into(),
            facet: None,
        };
        let shown = daily("morning_briefing", "20260910");
        let older = daily("morning_briefing", "20260909");
        let unnamed = daily("documents", "20260910");
        let retired = daily("schedule", "20260910");
        let released = daily("documents", "20260908");
        for unit in [&shown, &older, &unnamed, &retired, &released] {
            observe_held(root.path(), unit, "schema_invalid", "input-a").unwrap();
        }
        reconcile_accepted(root.path(), &released).unwrap();
        let id = |unit: &Unit| unit.id().unwrap();
        let unreadable = daily("documents", "20260907");
        std::fs::write(
            root.path()
                .join("health/work-retry")
                .join(format!("{}.json", id(&unreadable))),
            "{",
        )
        .unwrap();

        let named = [
            id(&older),
            id(&shown),
            id(&shown),
            id(&retired),
            id(&released),
            id(&unreadable),
            id(&daily("documents", "20260906")),
            "not-a-record-id".to_owned(),
        ];
        let (records, errors) = list_named(root.path(), named.iter().map(String::as_str));
        let units = |records: &[Record]| records.iter().map(|r| r.unit.clone()).collect::<Vec<_>>();
        assert_eq!(units(&records), [shown.clone(), older.clone()]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains(&id(&unreadable)), "{errors:?}");

        let (all, all_errors) = list(root.path());
        assert_eq!(units(&all).len(), 3);
        assert!(units(&all).contains(&unnamed));
        assert_eq!(all_errors.len(), 1);
    }

    #[test]
    fn causes_are_consumed_before_work_and_new_intent_survives_old_completion() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();
        observe_held(root.path(), &unit, "schema_invalid", "input-a").unwrap();
        assert!(
            read(root.path(), &id)
                .unwrap()
                .unwrap()
                .permission("input-a", &[])
                .is_none()
        );
        request(root.path(), &unit).unwrap();
        let first = read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input-a", &[])
            .unwrap();
        consume(root.path(), &unit, &first, "schema_invalid", "input-a", &[]).unwrap();
        assert!(consume(root.path(), &unit, &first, "schema_invalid", "input-a", &[]).is_err());
        assert!(
            read(root.path(), &id)
                .unwrap()
                .unwrap()
                .permission("input-a", &[])
                .is_none()
        );
        let later = request(root.path(), &unit).unwrap();
        finish(root.path(), &unit, &first, Some("schema_invalid")).unwrap();
        assert_eq!(
            read(root.path(), &id).unwrap().unwrap().owner.as_deref(),
            Some(later.as_str())
        );
    }

    #[test]
    fn changed_input_and_declared_fix_do_not_recreate_each_others_budget() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();
        observe_held(root.path(), &unit, "schema_invalid", "input-a").unwrap();
        let grant = read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input-b", FIXES)
            .unwrap();
        consume(
            root.path(),
            &unit,
            &grant,
            "schema_invalid",
            "input-b",
            FIXES,
        )
        .unwrap();
        finish(root.path(), &unit, &grant, Some("schema_invalid")).unwrap();
        observe_held(root.path(), &unit, "schema_invalid", "input-b").unwrap();
        let record = read(root.path(), &id).unwrap().unwrap();
        assert!(record.permission("input-b", FIXES).is_none());
        assert!(record.permission("input-a", FIXES).is_none());
    }

    #[test]
    fn unchanged_data_verdict_and_corrupt_permission_refuse() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();
        observe_held(root.path(), &unit, "corrupt_input", "input-a").unwrap();
        request(root.path(), &unit).unwrap();
        let record = read(root.path(), &id).unwrap().unwrap();
        assert!(record.permission("input-a", FIXES).is_none());
        assert!(record.permission("input-b", FIXES).is_some());
        std::fs::write(path(root.path(), &id).unwrap(), "{").unwrap();
        assert!(observe_held(root.path(), &unit, "schema_invalid", "input-c").is_err());
        assert!(request(root.path(), &unit).is_err());
        assert_eq!(
            std::fs::read_to_string(path(root.path(), &id).unwrap()).unwrap(),
            "{"
        );
    }

    #[test]
    fn one_declared_fix_is_consumed_once_by_racing_workers() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        observe_held(root.path(), &unit, "schema_invalid", "input-a").unwrap();
        let record = read(root.path(), &unit.id().unwrap()).unwrap().unwrap();
        let future = [DeclaredFix {
            id: "future",
            reason: "schema_invalid",
            introduced: "9999.0.0",
            raw_handler: None,
            glow_only: false,
        }];
        let unrelated = [DeclaredFix {
            id: "other",
            reason: "network",
            introduced: "2.0.0",
            raw_handler: None,
            glow_only: false,
        }];
        assert!(record.permission("input-a", &future).is_none());
        assert!(record.permission("input-a", &unrelated).is_none());
        let selected = record.permission("input-a", FIXES).unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));
        let threads = (0..4)
            .map(|_| {
                let journal = root.path().to_path_buf();
                let unit = unit.clone();
                let selected = selected.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    consume(
                        &journal,
                        &unit,
                        &selected,
                        "schema_invalid",
                        "input-a",
                        FIXES,
                    )
                    .is_ok()
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            threads
                .into_iter()
                .map(|t| usize::from(t.join().unwrap()))
                .sum::<usize>(),
            1
        );
        assert!(
            read(root.path(), &unit.id().unwrap())
                .unwrap()
                .unwrap()
                .permission("input-a", FIXES)
                .is_none()
        );
    }

    #[test]
    fn failing_checkpoint_leaves_consumed_unset_and_finish_keeps_it() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();
        observe_held(root.path(), &unit, "schema_invalid", "input-a").unwrap();
        request(root.path(), &unit).unwrap();
        let first = read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input-a", &[])
            .unwrap();
        assert!(
            consume_checked(
                root.path(),
                &unit,
                &first,
                "schema_invalid",
                "input-a",
                &[],
                &|| Err("stopped".into()),
            )
            .is_err()
        );
        assert!(
            !read(root.path(), &id)
                .unwrap()
                .unwrap()
                .consumed
                .contains(&first.cause)
        );
        consume_checked(
            root.path(),
            &unit,
            &first,
            "schema_invalid",
            "input-a",
            &[],
            &|| Ok(()),
        )
        .unwrap();
        assert!(
            consume_checked(
                root.path(),
                &unit,
                &first,
                "schema_invalid",
                "input-a",
                &[],
                &|| Ok(()),
            )
            .is_err()
        );
        assert!(
            finish_checked(root.path(), &unit, &first, Some("schema_invalid"), &|| Err(
                "stopped".into()
            ),)
            .is_err()
        );
        let held = read(root.path(), &id).unwrap().unwrap();
        assert!(held.consumed.contains(&first.cause));
        assert!(held.attempt.is_some());
        finish_checked(root.path(), &unit, &first, Some("schema_invalid"), &|| {
            Ok(())
        })
        .unwrap();
        observe_held_checked(root.path(), &unit, "schema_invalid", "input-a", &|| Ok(())).unwrap();
        let restored = read(root.path(), &id).unwrap().unwrap();
        assert!(restored.consumed.contains(&first.cause));
        assert!(restored.held);
        assert!(restored.attempt.is_none());
    }

    #[test]
    fn record_mutations_use_single_store_lock_and_create_no_per_record_lock_sidecar() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();
        let per_record_lock = path(root.path(), &id).unwrap().with_extension("json.lock");
        let store_lock = directory(root.path()).join("records.lock");

        observe_held(root.path(), &unit, "schema_invalid", "input-a").unwrap();
        assert!(store_lock.is_file());
        assert!(!per_record_lock.exists());

        request(root.path(), &unit).unwrap();
        assert!(!per_record_lock.exists());

        let owner_id = "0".repeat(32);
        request_with_id(root.path(), &unit, &owner_id).unwrap();
        assert!(!per_record_lock.exists());

        let grant = read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input-a", &[])
            .unwrap();
        consume(root.path(), &unit, &grant, "schema_invalid", "input-a", &[]).unwrap();
        assert!(!per_record_lock.exists());

        finish(root.path(), &unit, &grant, Some("schema_invalid")).unwrap();
        assert!(!per_record_lock.exists());

        reconcile_accepted(root.path(), &unit).unwrap();
        assert!(!per_record_lock.exists());

        record_floor_outcome(root.path(), &unit, "input-a", Some("schema_invalid"), 1).unwrap();
        assert!(store_lock.is_file());
        assert!(!per_record_lock.exists());
    }

    #[test]
    fn reconcile_accepted_fast_path_skips_absent_records_and_propagates_errors() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();

        reconcile_accepted(root.path(), &unit).unwrap();
        assert!(!directory(root.path()).exists());
        assert!(!directory(root.path()).join("records.lock").exists());

        assert_eq!(
            reconcile_accepted_checked(root.path(), &unit, &|| Err("cancelled".into())),
            Err("cancelled".into())
        );
        assert!(!directory(root.path()).exists());

        // Corrupt JSON must still surface as an error rather than being treated as absent.
        std::fs::create_dir_all(directory(root.path())).unwrap();
        std::fs::write(path(root.path(), &id).unwrap(), "{not-json").unwrap();
        assert!(reconcile_accepted(root.path(), &unit).is_err());

        // An existing held record with consumed owner ask still reconciles cleanly.
        let clean_root = tempfile::tempdir().unwrap();
        observe_held(clean_root.path(), &unit, "schema_invalid", "input-a").unwrap();
        request(clean_root.path(), &unit).unwrap();
        let grant = read(clean_root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input-a", &[])
            .unwrap();
        consume(
            clean_root.path(),
            &unit,
            &grant,
            "schema_invalid",
            "input-a",
            &[],
        )
        .unwrap();
        reconcile_accepted(clean_root.path(), &unit).unwrap();
        let reconciled = read(clean_root.path(), &id).unwrap().unwrap();
        assert!(!reconciled.held);
        assert!(reconciled.attempt.is_none());
        assert!(reconciled.owner.is_none());
    }

    #[test]
    fn execution_claim_excludes_same_unit_cleans_up_on_drop_and_orders_dir_creation() {
        let root = tempfile::tempdir().unwrap();
        let unit_a = Unit::Segment {
            day: "20260101".into(),
            stream: "desktop".into(),
            segment: "120000_300".into(),
            talent: "documents".into(),
            direct: false,
        };
        let unit_b = Unit::Segment {
            day: "20260101".into(),
            stream: "desktop".into(),
            segment: "120500_300".into(),
            talent: "documents".into(),
            direct: false,
        };
        let id_a = unit_a.id().unwrap();
        let sidecar_a = claims_directory(root.path()).join(format!("{id_a}.execution.lock"));
        let coord_lock = directory(root.path()).join("execution-claims.lock");

        let claim_a = execution_claim(root.path(), &unit_a).unwrap();
        assert!(coord_lock.is_file());
        assert!(sidecar_a.is_file());

        // Contention must fail immediately and leave the active holder's claim intact.
        assert!(execution_claim(root.path(), &unit_a).is_err());
        assert!(sidecar_a.is_file());
        assert!(execution_claim(root.path(), &unit_a).is_err());

        // Different unit succeeds concurrently.
        let claim_b = execution_claim(root.path(), &unit_b).unwrap();
        drop(claim_b);
        drop(claim_a);

        assert!(!sidecar_a.exists());
        assert!(coord_lock.is_file());
        let reacquired = execution_claim(root.path(), &unit_a).unwrap();
        assert!(sidecar_a.is_file());
        drop(reacquired);
        assert!(!sidecar_a.exists());

        // A failed coordinator lock must not create claims/ ahead of time.
        let broken = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory(broken.path()).join("execution-claims.lock")).unwrap();
        assert!(execution_claim(broken.path(), &unit_a).is_err());
        assert!(!claims_directory(broken.path()).exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn execution_claim_acquire_blocks_while_coordinator_lock_is_held() {
        use std::sync::mpsc;
        use std::time::Duration;

        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        std::fs::create_dir_all(directory(root.path())).unwrap();
        let held_coord = hold_lock(
            execution_claims_lock_base(root.path()),
            LockOptions::default(),
        )
        .unwrap();
        let (started_tx, started_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let journal = root.path().to_path_buf();
        let worker_unit = unit.clone();
        let worker = std::thread::spawn(move || {
            started_tx.send(()).unwrap();
            let claim = execution_claim(&journal, &worker_unit).unwrap();
            done_tx.send(()).unwrap();
            drop(claim);
        });
        started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(
            done_rx.recv_timeout(Duration::from_millis(100)).is_err(),
            "execution_claim must wait on execution-claims.lock"
        );
        drop(held_coord);
        done_rx.recv_timeout(Duration::from_secs(5)).unwrap();
        worker.join().unwrap();
        let id = unit.id().unwrap();
        assert!(
            !claims_directory(root.path())
                .join(format!("{id}.execution.lock"))
                .exists()
        );
    }

    #[test]
    fn execution_claim_multithreaded_contention_never_overlaps_and_leaves_no_sidecars() {
        use std::sync::Barrier;

        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let thread_count = 6;
        let iterations = 8;
        let barrier = Barrier::new(thread_count);
        let results = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..thread_count)
                .map(|_| {
                    scope.spawn(|| {
                        let mut results = Vec::with_capacity(iterations);
                        for _ in 0..iterations {
                            barrier.wait();
                            let claim = execution_claim_typed(root.path(), &unit);
                            // Hold the winning claim until every contender has tried.
                            barrier.wait();
                            results.push(claim.map(drop));
                        }
                        results
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap())
                .collect::<Vec<_>>()
        });
        for round in 0..iterations {
            let mut winners = 0;
            for worker in &results {
                match &worker[round] {
                    Ok(()) => winners += 1,
                    Err(ExecutionClaimError::Busy(_)) => {}
                    Err(error) => panic!("round {round}: {error}"),
                }
            }
            assert_eq!(winners, 1, "round {round}");
        }
        let leftovers: Vec<_> = std::fs::read_dir(claims_directory(root.path()))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert!(leftovers.is_empty(), "leftover claim files: {leftovers:?}");
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn execution_claim_drop_times_out_promptly_under_held_coordinator_and_handles_deleted_dir() {
        use std::time::{Duration, Instant};

        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();
        let claim = execution_claim(root.path(), &unit).unwrap();
        let sidecar = claims_directory(root.path()).join(format!("{id}.execution.lock"));
        let claim_base = execution_claim_base(root.path(), &id);
        assert!(solstone_core_journal_io::lock_is_held_by_any(&claim_base).unwrap());

        let held_coord = hold_lock(
            execution_claims_lock_base(root.path()),
            LockOptions::default(),
        )
        .unwrap();
        let started = Instant::now();
        drop(claim);
        let elapsed = started.elapsed();
        drop(held_coord);

        assert!(
            (Duration::from_millis(200)..Duration::from_secs(3)).contains(&elapsed),
            "drop should honor the short bounded coordinator timeout, took {elapsed:?}"
        );
        assert!(
            sidecar.is_file(),
            "sidecar stays on disk when coordinator lock times out on drop"
        );
        assert!(
            !solstone_core_journal_io::lock_is_held_by_any(&claim_base).unwrap(),
            "inner OS lock must still be released on drop timeout"
        );

        // Dropping after journal removal must neither panic nor recreate the directory.
        let temp = tempfile::tempdir().unwrap();
        let vanished_path = temp.path().to_path_buf();
        let claim_in_vanished = execution_claim(&vanished_path, &unit).unwrap();
        drop(temp);
        drop(claim_in_vanished);
        assert!(!vanished_path.exists());
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn execution_claim_rapid_acquire_drop_cycles_leave_no_sidecars() {
        let root = tempfile::tempdir().unwrap();
        let unit = unit();
        let id = unit.id().unwrap();
        for _ in 0..100 {
            let claim = execution_claim(root.path(), &unit).unwrap();
            drop(claim);
        }
        assert!(
            !claims_directory(root.path())
                .join(format!("{id}.execution.lock"))
                .exists()
        );
        assert_eq!(
            std::fs::read_dir(claims_directory(root.path()))
                .unwrap()
                .count(),
            0
        );
    }

    #[test]
    fn deferred_release_then_wake_preserves_owner_retry_across_same_and_changed_input() {
        // 1. Same input: owner retry consumed, deferred before publication, then woken.
        let root = tempfile::tempdir().unwrap();
        let unit_same = Unit::Raw {
            day: "20260812".into(),
            stream: "field".into(),
            segment: "120000_60".into(),
            handler: "transcribe".into(),
            output: "mic_audio.jsonl".into(),
            direct: false,
        };
        let id_same = unit_same.id().unwrap();
        observe_held(root.path(), &unit_same, "decode_failed", "input-a").unwrap();
        let owner_same = request(root.path(), &unit_same).unwrap();
        let grant_same = read(root.path(), &id_same)
            .unwrap()
            .unwrap()
            .permission("input-a", &[])
            .unwrap();
        assert_eq!(grant_same.cause, format!("owner:{owner_same}"));
        consume(
            root.path(),
            &unit_same,
            &grant_same,
            "decode_failed",
            "input-a",
            &[],
        )
        .unwrap();

        release_uncommitted_attempt_checked(root.path(), &unit_same, &grant_same, &|| Ok(()))
            .unwrap();
        let after_release = read(root.path(), &id_same).unwrap().unwrap();
        assert!(after_release.held);
        assert_eq!(after_release.attempt, None);
        assert_eq!(after_release.owner.as_deref(), Some(owner_same.as_str()));
        assert_eq!(
            after_release.permission("input-a", &[]),
            Some(grant_same.clone()),
            "deferred release must preserve the owner retry grant for the next wake"
        );

        // Next wake re-consumes and finishes cleanly, clearing the owner grant.
        consume(
            root.path(),
            &unit_same,
            &grant_same,
            "decode_failed",
            "input-a",
            &[],
        )
        .unwrap();
        finish(root.path(), &unit_same, &grant_same, None).unwrap();
        let finished = read(root.path(), &id_same).unwrap().unwrap();
        assert!(!finished.held);
        assert_eq!(finished.attempt, None);
        assert_eq!(finished.owner, None);

        // 2. Changed input: rollback restores prior input and keeps owner retry grant alive.
        let unit_changed = Unit::Raw {
            day: "20260812".into(),
            stream: "field".into(),
            segment: "120100_60".into(),
            handler: "transcribe".into(),
            output: "mic_audio.jsonl".into(),
            direct: false,
        };
        let id_changed = unit_changed.id().unwrap();
        observe_held(root.path(), &unit_changed, "decode_failed", "input-a").unwrap();
        let owner_changed = request(root.path(), &unit_changed).unwrap();
        let grant_changed = read(root.path(), &id_changed)
            .unwrap()
            .unwrap()
            .permission("input-b", &[])
            .unwrap();
        assert_eq!(grant_changed.cause, format!("owner:{owner_changed}"));
        consume(
            root.path(),
            &unit_changed,
            &grant_changed,
            "decode_failed",
            "input-b",
            &[],
        )
        .unwrap();

        release_uncommitted_attempt_checked(root.path(), &unit_changed, &grant_changed, &|| Ok(()))
            .unwrap();
        let after_changed = read(root.path(), &id_changed).unwrap().unwrap();
        assert!(after_changed.held);
        assert_eq!(after_changed.attempt, None);
        assert_eq!(after_changed.input, "input-a");
        assert_eq!(after_changed.owner.as_deref(), Some(owner_changed.as_str()));
        assert_eq!(
            after_changed.permission("input-b", &[]),
            Some(grant_changed)
        );
    }

    fn detection_unit(day: &str, segment: &str) -> Unit {
        Unit::Segment {
            day: day.into(),
            stream: "desktop".into(),
            segment: segment.into(),
            talent: "entities:detection".into(),
            direct: false,
        }
    }

    #[test]
    fn transient_retry_legacy_deserialization_serialization_and_contradiction_rejection() {
        let root = tempfile::tempdir().unwrap();
        let unit = detection_unit("20261209", "100000_60");
        let id = unit.id().unwrap();
        let dir = directory(root.path());
        std::fs::create_dir_all(&dir).unwrap();
        let record_path = dir.join(format!("{id}.json"));

        // Pre-change legacy JSON lacking `next_retry_ms` deserializes cleanly.
        let legacy = serde_json::json!({
            "version": 1,
            "unit": unit,
            "held": true,
            "reason": "talent_stage_failed",
            "input": "sense-hash-1",
            "owner": null,
            "consumed": ["input:sense-hash-1"],
            "attempt": null,
            "failure_count": 0,
            "first_failure_ms": null
        });
        std::fs::write(&record_path, serde_json::to_vec(&legacy).unwrap()).unwrap();
        let parsed = read_typed(root.path(), &id).unwrap().unwrap();
        assert_eq!(parsed.next_retry_ms, None);
        assert!(!parsed.is_pending_transient_retry());
        let serialized = serde_json::to_value(&parsed).unwrap();
        assert!(
            serialized.get("next_retry_ms").is_none(),
            "next_retry_ms: None must be omitted from JSON"
        );

        // Contradiction 1: held: true with next_retry_ms: Some(_).
        let mut bad1 = legacy.clone();
        bad1["next_retry_ms"] = serde_json::json!(1_760_000_120_000_i64);
        std::fs::write(&record_path, serde_json::to_vec(&bad1).unwrap()).unwrap();
        assert!(matches!(
            read_typed(root.path(), &id),
            Err(ReadFailure::Unrecognized)
        ));

        // Contradiction 2: !held with next_retry_ms: Some(_) and failure_count == 0.
        let bad2 = serde_json::json!({
            "version": 1,
            "unit": unit,
            "held": false,
            "reason": "trust_lock_busy",
            "input": "sense-hash-1",
            "owner": null,
            "consumed": ["input:sense-hash-1"],
            "attempt": null,
            "failure_count": 0,
            "first_failure_ms": 1_760_000_000_000_i64,
            "next_retry_ms": 1_760_000_120_000_i64
        });
        std::fs::write(&record_path, serde_json::to_vec(&bad2).unwrap()).unwrap();
        assert!(matches!(
            read_typed(root.path(), &id),
            Err(ReadFailure::Unrecognized)
        ));

        // Contradiction 3: !held with next_retry_ms: Some(_) and first_failure_ms == None.
        let bad3 = serde_json::json!({
            "version": 1,
            "unit": unit,
            "held": false,
            "reason": "trust_lock_busy",
            "input": "sense-hash-1",
            "owner": null,
            "consumed": ["input:sense-hash-1"],
            "attempt": null,
            "failure_count": 1,
            "first_failure_ms": null,
            "next_retry_ms": 1_760_000_120_000_i64
        });
        std::fs::write(&record_path, serde_json::to_vec(&bad3).unwrap()).unwrap();
        assert!(matches!(
            read_typed(root.path(), &id),
            Err(ReadFailure::Unrecognized)
        ));

        // Contradiction 4: !held with next_retry_ms: Some(_) and attempt: Some(_).
        let bad4 = serde_json::json!({
            "version": 1,
            "unit": unit,
            "held": false,
            "reason": "trust_lock_busy",
            "input": "sense-hash-1",
            "owner": null,
            "consumed": ["input:sense-hash-1"],
            "attempt": {
                "cause": "input:sense-hash-1",
                "input": "sense-hash-1",
                "reason": "trust_lock_busy"
            },
            "failure_count": 1,
            "first_failure_ms": 1_760_000_000_000_i64,
            "next_retry_ms": 1_760_000_120_000_i64
        });
        std::fs::write(&record_path, serde_json::to_vec(&bad4).unwrap()).unwrap();
        assert!(matches!(
            read_typed(root.path(), &id),
            Err(ReadFailure::Unrecognized)
        ));
    }

    #[test]
    fn transient_retry_backoff_schedule_escalation_and_listing() {
        let root = tempfile::tempdir().unwrap();
        let unit = detection_unit("20261209", "100000_60");
        let id = unit.id().unwrap();
        let t0 = 1_760_000_000_000_i64;

        let expected = [
            (t0, 1_u32, 120_000_i64),
            (t0 + 120_000, 2, 300_000),
            (t0 + 420_000, 3, 900_000),
            (t0 + 1_320_000, 4, 1_800_000),
            (t0 + 3_120_000, 5, 3_600_000),
            // 5 failures reached, but elapsed < 2h -> still unheld with 60m backoff.
            (t0 + 6_720_000, 6, 3_600_000),
        ];
        for (now, count, backoff) in expected {
            let escalated = record_transient_retry_checked(
                root.path(),
                &unit,
                "sense-a",
                "trust_lock_busy",
                now,
                &|| Ok(()),
            )
            .unwrap();
            assert!(!escalated, "failure {count} before 2h must stay unheld");
            let rec = read(root.path(), &id).unwrap().unwrap();
            assert!(!rec.held);
            assert!(rec.is_pending_transient_retry());
            assert_eq!(rec.failure_count(), count);
            assert_eq!(rec.first_failure_ms(), Some(t0));
            assert_eq!(rec.next_retry_ms, Some(now + backoff));
            assert_eq!(rec.pending_retry_due(now + backoff - 1), None);
            assert_eq!(rec.pending_retry_due(now + backoff), Some(count));
        }

        // `list` excludes pending transient records; `list_with_pending` returns them in pending only.
        let (held_only, errs) = list(root.path());
        assert!(errs.is_empty());
        assert!(held_only.is_empty());
        let (held, pending, errs) = list_with_pending(root.path());
        assert!(errs.is_empty());
        assert!(held.is_empty());
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].unit, unit);

        // Once >= 5 failures AND >= 2h elapsed, escalate to held: true, next_retry_ms: None.
        let escalated = record_transient_retry_checked(
            root.path(),
            &unit,
            "sense-a",
            "trust_lock_busy",
            t0 + 7_200_000,
            &|| Ok(()),
        )
        .unwrap();
        assert!(escalated);
        let rec = read(root.path(), &id).unwrap().unwrap();
        assert!(rec.held);
        assert_eq!(rec.next_retry_ms, None);
        assert!(!rec.is_pending_transient_retry());
        let (held, pending, errs) = list_with_pending(root.path());
        assert!(errs.is_empty());
        assert_eq!(held.len(), 1);
        assert!(pending.is_empty());
    }

    #[test]
    fn transient_retry_held_noop_input_change_checkpoint_and_transitions() {
        let root = tempfile::tempdir().unwrap();
        let t0 = 1_760_000_000_000_i64;

        // 1. Already-held record is a strict no-op (must not overwrite reason or un-hold).
        let held_unit = detection_unit("20261209", "100100_60");
        let held_id = held_unit.id().unwrap();
        observe_held(
            root.path(),
            &held_unit,
            "incomplete_json_length",
            "sense-held",
        )
        .unwrap();
        let before = read(root.path(), &held_id).unwrap().unwrap();
        let still_held = record_transient_retry_checked(
            root.path(),
            &held_unit,
            "sense-held",
            "trust_lock_busy",
            t0,
            &|| Ok(()),
        )
        .unwrap();
        assert!(still_held);
        assert_eq!(read(root.path(), &held_id).unwrap().unwrap(), before);

        // 2. Checkpoint abort leaves disk untouched.
        let cancelled_unit = detection_unit("20261209", "100200_60");
        let cancelled_id = cancelled_unit.id().unwrap();
        assert!(
            record_transient_retry_checked(
                root.path(),
                &cancelled_unit,
                "sense-c",
                "trust_lock_busy",
                t0,
                &|| Err("cancelled".into()),
            )
            .is_err()
        );
        assert!(read(root.path(), &cancelled_id).unwrap().is_none());

        // 3. Input change on a pure pending transient record keeps it pure so reconcile unlinks it.
        let pure_unit = detection_unit("20261209", "100300_60");
        let pure_id = pure_unit.id().unwrap();
        let pure_path = path(root.path(), &pure_id).unwrap();
        record_transient_retry_checked(
            root.path(),
            &pure_unit,
            "sense-v1",
            "trust_lock_busy",
            t0,
            &|| Ok(()),
        )
        .unwrap();
        record_transient_retry_checked(
            root.path(),
            &pure_unit,
            "sense-v1",
            "trust_lock_busy",
            t0 + 120_000,
            &|| Ok(()),
        )
        .unwrap();
        record_transient_retry_checked(
            root.path(),
            &pure_unit,
            "sense-v2",
            "trust_lock_busy",
            t0 + 420_000,
            &|| Ok(()),
        )
        .unwrap();
        let after_change = read(root.path(), &pure_id).unwrap().unwrap();
        assert_eq!(after_change.failure_count(), 1);
        assert_eq!(after_change.first_failure_ms(), Some(t0 + 420_000));
        assert_eq!(after_change.input, "sense-v2");
        assert_eq!(
            after_change.consumed,
            BTreeSet::from([input_cause("sense-v2")])
        );
        reconcile_accepted_checked(root.path(), &pure_unit, &|| Ok(())).unwrap();
        assert!(
            !pure_path.exists(),
            "pure transient retry must unlink cleanly on reconcile even after input change"
        );

        // 4. Negative twin: input change on a NON-PURE pending transient record preserves prior consumed causes.
        let non_pure_unit = detection_unit("20261209", "100400_60");
        let non_pure_id = non_pure_unit.id().unwrap();
        let non_pure_path = path(root.path(), &non_pure_id).unwrap();
        observe_held(
            root.path(),
            &non_pure_unit,
            "talent_stage_failed",
            "sense-1",
        )
        .unwrap();
        let owner_ask = request(root.path(), &non_pure_unit).unwrap();
        let grant = read(root.path(), &non_pure_id)
            .unwrap()
            .unwrap()
            .permission("sense-1", &[])
            .unwrap();
        consume(
            root.path(),
            &non_pure_unit,
            &grant,
            "talent_stage_failed",
            "sense-1",
            &[],
        )
        .unwrap();
        finish_as_transient_retry_checked(
            root.path(),
            &non_pure_unit,
            &grant,
            "trust_lock_busy",
            t0,
            &|| Ok(()),
        )
        .unwrap();
        // Mismatched attempt is a strict no-op.
        let stale_attempt = Attempt {
            cause: "owner:00000000000000000000000000000000".into(),
            input: "sense-1".into(),
            reason: "talent_stage_failed".into(),
        };
        finish_as_transient_retry_checked(
            root.path(),
            &non_pure_unit,
            &stale_attempt,
            "other",
            t0 + 999_000,
            &|| Ok(()),
        )
        .unwrap();
        let transitioned = read(root.path(), &non_pure_id).unwrap().unwrap();
        assert!(!transitioned.held);
        assert_eq!(transitioned.owner, None);
        assert_eq!(transitioned.attempt, None);
        assert_eq!(transitioned.reason, "trust_lock_busy");
        assert_eq!(transitioned.failure_count(), 1);
        assert_eq!(transitioned.next_retry_ms, Some(t0 + 120_000));
        assert!(
            transitioned
                .consumed
                .contains(&format!("owner:{owner_ask}"))
        );

        // Input change on non-pure record keeps spent owner cause intact.
        record_transient_retry_checked(
            root.path(),
            &non_pure_unit,
            "sense-2",
            "trust_lock_busy",
            t0 + 200_000,
            &|| Ok(()),
        )
        .unwrap();
        let non_pure_changed = read(root.path(), &non_pure_id).unwrap().unwrap();
        assert_eq!(non_pure_changed.failure_count(), 1);
        assert!(
            non_pure_changed
                .consumed
                .contains(&format!("owner:{owner_ask}"))
        );
        assert!(non_pure_changed.consumed.contains(&input_cause("sense-1")));
        assert!(non_pure_changed.consumed.contains(&input_cause("sense-2")));
        reconcile_accepted_checked(root.path(), &non_pure_unit, &|| Ok(())).unwrap();
        assert!(
            non_pure_path.is_file(),
            "non-pure transient record must preserve permission memory on reconcile"
        );
        let cleared = read(root.path(), &non_pure_id).unwrap().unwrap();
        assert!(!cleared.held);
        assert_eq!(cleared.next_retry_ms, None);
        assert_eq!(cleared.failure_count(), 0);
        assert_eq!(cleared.first_failure_ms(), None);
        assert!(cleared.consumed.contains(&format!("owner:{owner_ask}")));
    }

    #[test]
    fn transient_retry_postpone_observe_held_dismiss_cause_and_execution_claim_busy() {
        let root = tempfile::tempdir().unwrap();
        let t0 = 1_760_000_000_000_i64;

        // Postpone on absent record is an unlocked no-op (creates no records.lock).
        let absent = detection_unit("20261209", "100500_60");
        postpone_pending_transient_retry_checked(root.path(), &absent, t0 + 900_000, &|| Ok(()))
            .unwrap();
        assert!(!directory(root.path()).join("records.lock").exists());

        // Postpone moves next_retry_ms forward only, without touching failure_count/first_failure_ms/held.
        let unit = detection_unit("20261209", "100600_60");
        let id = unit.id().unwrap();
        record_transient_retry_checked(
            root.path(),
            &unit,
            "sense-a",
            "trust_lock_busy",
            t0,
            &|| Ok(()),
        )
        .unwrap();
        postpone_pending_transient_retry_checked(root.path(), &unit, t0 + 60_000, &|| Ok(()))
            .unwrap();
        assert_eq!(
            read(root.path(), &id).unwrap().unwrap().next_retry_ms,
            Some(t0 + 120_000),
            "postpone must never move next_retry_ms backward"
        );
        postpone_pending_transient_retry_checked(root.path(), &unit, t0 + 900_000, &|| Ok(()))
            .unwrap();
        let postponed = read(root.path(), &id).unwrap().unwrap();
        assert_eq!(postponed.next_retry_ms, Some(t0 + 900_000));
        assert_eq!(postponed.failure_count(), 1);
        assert_eq!(postponed.first_failure_ms(), Some(t0));
        assert!(!postponed.held);

        // observe_held_checked on a pending transient record sets held: true and clears next_retry_ms.
        observe_held_checked(
            root.path(),
            &unit,
            "talent_stage_failed",
            "sense-a",
            &|| Ok(()),
        )
        .unwrap();
        let held = read(root.path(), &id).unwrap().unwrap();
        assert!(held.held);
        assert_eq!(held.next_retry_ms, None);
        assert_eq!(held.reason, "talent_stage_failed");
        // dismiss_stale_transient_checked leaves held records intact.
        dismiss_stale_transient_checked(root.path(), &unit, &|| Ok(())).unwrap();
        assert!(read(root.path(), &id).unwrap().unwrap().held);

        // dismiss_stale_transient_checked unlinks pure pending transient records.
        let pure = detection_unit("20261209", "100700_60");
        let pure_id = pure.id().unwrap();
        let pure_path = path(root.path(), &pure_id).unwrap();
        record_transient_retry_checked(
            root.path(),
            &pure,
            "sense-p",
            "trust_lock_busy",
            t0,
            &|| Ok(()),
        )
        .unwrap();
        dismiss_stale_transient_checked(root.path(), &pure, &|| Ok(())).unwrap();
        assert!(!pure_path.exists());

        // dismiss_stale_transient_checked clears next_retry_ms on non-pure pending transient records
        // while preserving consumed causes.
        let non_pure = detection_unit("20261209", "100800_60");
        let non_pure_id = non_pure.id().unwrap();
        observe_held(root.path(), &non_pure, "talent_stage_failed", "sense-np").unwrap();
        let owner_ask = request(root.path(), &non_pure).unwrap();
        let grant = read(root.path(), &non_pure_id)
            .unwrap()
            .unwrap()
            .permission("sense-np", &[])
            .unwrap();
        consume(
            root.path(),
            &non_pure,
            &grant,
            "talent_stage_failed",
            "sense-np",
            &[],
        )
        .unwrap();
        finish_as_transient_retry_checked(
            root.path(),
            &non_pure,
            &grant,
            "trust_lock_busy",
            t0,
            &|| Ok(()),
        )
        .unwrap();
        dismiss_stale_transient_checked(root.path(), &non_pure, &|| Ok(())).unwrap();
        let dismissed = read(root.path(), &non_pure_id).unwrap().unwrap();
        assert!(!dismissed.held);
        assert_eq!(dismissed.next_retry_ms, None);
        assert_eq!(dismissed.failure_count(), 0);
        assert_eq!(dismissed.first_failure_ms(), None);
        assert!(dismissed.consumed.contains(&format!("owner:{owner_ask}")));

        // parse_transient_retry_cause positive & negative cases.
        assert_eq!(
            parse_transient_retry_cause(&transient_retry_cause(1)),
            Some(1)
        );
        assert_eq!(parse_transient_retry_cause("transient:42"), Some(42));
        assert_eq!(parse_transient_retry_cause("transient:0"), None);
        assert_eq!(parse_transient_retry_cause("transient:"), None);
        assert_eq!(parse_transient_retry_cause("transient:+1"), None);
        assert_eq!(parse_transient_retry_cause("transient:abc"), None);
        assert_eq!(parse_transient_retry_cause("owner:1"), None);

        // execution_claim_typed returns Busy on per-unit lock contention, Failed on invalid unit.
        let claim = execution_claim_typed(root.path(), &unit).unwrap();
        assert!(matches!(
            execution_claim_typed(root.path(), &unit),
            Err(ExecutionClaimError::Busy(_))
        ));
        drop(claim);
        let invalid = Unit::Segment {
            day: "bad".into(),
            stream: "desktop".into(),
            segment: "100000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        assert!(matches!(
            execution_claim_typed(root.path(), &invalid),
            Err(ExecutionClaimError::Failed(_))
        ));
    }

    #[test]
    fn unchanged_observe_request_and_locked_noop_skip_writes_and_preserve_errors() {
        let root = tempfile::tempdir().unwrap();
        let unit = detection_unit("20261210", "100000_60");
        let id = unit.id().unwrap();
        let record_path = path(root.path(), &id).unwrap();
        let lock_file = directory(root.path()).join("records.lock");
        let remove_lock = || {
            let _ = std::fs::remove_file(&lock_file);
            assert!(!lock_file.exists());
        };
        #[cfg(unix)]
        let inode = |p: &Path| {
            use std::os::unix::fs::MetadataExt;
            std::fs::metadata(p).unwrap().ino()
        };

        // 1. Seed a held record, clear records.lock, and verify repeated observe_held_checked
        // with unchanged reason skips records.lock and leaves the file untouched.
        observe_held(root.path(), &unit, "talent_stage_failed", "input-a").unwrap();
        #[cfg(unix)]
        let ino_initial = inode(&record_path);
        let bytes_initial = std::fs::read(&record_path).unwrap();
        remove_lock();

        observe_held_checked(
            root.path(),
            &unit,
            "talent_stage_failed",
            "input-a",
            &|| Ok(()),
        )
        .unwrap();
        assert!(
            !lock_file.exists(),
            "unchanged observe_held_checked should not acquire records.lock"
        );
        #[cfg(unix)]
        assert_eq!(inode(&record_path), ino_initial);
        assert_eq!(std::fs::read(&record_path).unwrap(), bytes_initial);

        // Changed reason DOES acquire lock and update disk.
        observe_held_checked(root.path(), &unit, "analysis_failed", "input-a", &|| Ok(())).unwrap();
        assert!(lock_file.exists());
        assert_eq!(
            read(root.path(), &id).unwrap().unwrap().reason,
            "analysis_failed"
        );

        // 2. Owner request_with_id_checked: first call writes; repeated call with same id
        // skips records.lock and leaves file untouched.
        let owner_a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let owner_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let req_a_checkpoints = std::sync::atomic::AtomicUsize::new(0);
        request_with_id_checked(root.path(), &unit, owner_a, &|| {
            req_a_checkpoints.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        })
        .unwrap();
        assert_eq!(
            req_a_checkpoints.load(std::sync::atomic::Ordering::SeqCst),
            3,
            "writing request_with_id_checked invokes pre-lock, post-lock, and pre-write checkpoints"
        );
        let bytes_after_req = std::fs::read(&record_path).unwrap();
        #[cfg(unix)]
        let ino_after_req = inode(&record_path);
        remove_lock();

        request_with_id_checked(root.path(), &unit, owner_a, &|| Ok(())).unwrap();
        assert!(
            !lock_file.exists(),
            "duplicate request_with_id_checked for active owner should skip records.lock"
        );
        assert_eq!(std::fs::read(&record_path).unwrap(), bytes_after_req);
        #[cfg(unix)]
        assert_eq!(inode(&record_path), ino_after_req);

        // A *different* unconsumed owner id MUST NOT short-circuit lock-free (prevents lost-update race
        // with a concurrent worker consuming owner_a), even though under lock it preserves owner_a
        // without rewriting the record file!
        remove_lock();
        let req_b_checkpoints = std::sync::atomic::AtomicUsize::new(0);
        request_with_id_checked(root.path(), &unit, owner_b, &|| {
            req_b_checkpoints.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        })
        .unwrap();
        assert!(
            lock_file.exists(),
            "different unconsumed owner must acquire records.lock"
        );
        assert_eq!(
            req_b_checkpoints.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "locked no-op request_with_id_checked skips pre-write checkpoint and disk write"
        );
        assert_eq!(std::fs::read(&record_path).unwrap(), bytes_after_req);
        #[cfg(unix)]
        assert_eq!(
            inode(&record_path),
            ino_after_req,
            "update_checked_in diff guard should skip disk write when locked mutation is a no-op"
        );
        assert_eq!(
            read(root.path(), &id).unwrap().unwrap().owner.as_deref(),
            Some(owner_a)
        );

        // 3. Locked no-op directly through update_checked_in (finish_checked with non-matching Attempt)
        // acquires lock but skips rewriting the unchanged record file.
        let wrong_attempt = Attempt {
            cause: "owner:00000000000000000000000000000000".into(),
            input: "input-a".into(),
            reason: "analysis_failed".into(),
        };
        let finish_noop_checkpoints = std::sync::atomic::AtomicUsize::new(0);
        finish_checked(root.path(), &unit, &wrong_attempt, None, &|| {
            finish_noop_checkpoints.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        })
        .unwrap();
        assert_eq!(
            finish_noop_checkpoints.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "locked no-op finish_checked skips pre-write checkpoint and disk write"
        );
        assert_eq!(std::fs::read(&record_path).unwrap(), bytes_after_req);
        #[cfg(unix)]
        assert_eq!(inode(&record_path), ino_after_req);

        // 4. Consume owner_a (active attempt): request_with_id_checked with owner_a MUST NOT short-circuit
        // while attempt.is_some(); after finish_checked holds it again, consumed owner_a skips records.lock.
        let grant = read(root.path(), &id)
            .unwrap()
            .unwrap()
            .permission("input-a", &[])
            .unwrap();
        consume(
            root.path(),
            &unit,
            &grant,
            "analysis_failed",
            "input-a",
            &[],
        )
        .unwrap();
        remove_lock();
        request_with_id_checked(root.path(), &unit, owner_a, &|| Ok(())).unwrap();
        assert!(
            lock_file.exists(),
            "active attempt must fall through to records.lock"
        );
        finish_checked(root.path(), &unit, &grant, Some("analysis_failed"), &|| {
            Ok(())
        })
        .unwrap();
        #[cfg(unix)]
        let ino_after_finish = inode(&record_path);
        remove_lock();
        request_with_id_checked(root.path(), &unit, owner_a, &|| Ok(())).unwrap();
        assert!(
            !lock_file.exists(),
            "already-consumed owner id with no active attempt should skip records.lock"
        );
        #[cfg(unix)]
        assert_eq!(inode(&record_path), ino_after_finish);

        // 5. Negative / boundary checks:
        // Failing checkpoint still returns Err even on already-matching record.
        let cp_err =
            observe_held_checked(root.path(), &unit, "analysis_failed", "input-a", &|| {
                Err("cancelled".into())
            })
            .unwrap_err();
        assert_eq!(cp_err, "cancelled");
        let cp_req_err =
            request_with_id_checked(root.path(), &unit, owner_a, &|| Err("cancelled".into()))
                .unwrap_err();
        assert_eq!(cp_req_err, "cancelled");

        // Invalid unit renders in requested locale on observe_held_checked_in.
        let invalid = Unit::Segment {
            day: "bad".into(),
            stream: "desktop".into(),
            segment: "100000_60".into(),
            talent: "entities:detection".into(),
            direct: false,
        };
        let err_de = observe_held_checked_in(
            root.path(),
            &invalid,
            "analysis_failed",
            "input-a",
            &|| Ok(()),
            "de",
        )
        .unwrap_err();
        assert_eq!(err_de, ReadFailure::InvalidDay.render("de"));

        // Absent or unheld unit still returns Err("unit is no longer held") from request_with_id_checked.
        let absent = detection_unit("20261211", "100000_60");
        assert_eq!(
            request_with_id_checked(root.path(), &absent, owner_a, &|| Ok(())).unwrap_err(),
            "unit is no longer held"
        );
        // Unheld record: observe_held_checked flips held: false -> true and writes disk.
        let transient = detection_unit("20261212", "100000_60");
        let transient_id = transient.id().unwrap();
        record_transient_retry_checked(
            root.path(),
            &transient,
            "input-t",
            "analysis_failed",
            1_700_000_000_000,
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            request_with_id_checked(root.path(), &transient, owner_a, &|| Ok(())).unwrap_err(),
            "unit is no longer held"
        );
        observe_held_checked(
            root.path(),
            &transient,
            "analysis_failed",
            "input-t2",
            &|| Ok(()),
        )
        .unwrap();
        let promoted = read(root.path(), &transient_id).unwrap().unwrap();
        assert!(promoted.held);
        assert_eq!(promoted.next_retry_ms, None);
        assert_eq!(promoted.input, "input-t2");

        // Malformed JSON on disk still returns Err from both observe_held_checked and request_with_id_checked.
        let broken = detection_unit("20261213", "100000_60");
        let broken_path = path(root.path(), &broken.id().unwrap()).unwrap();
        std::fs::write(&broken_path, "{not-json").unwrap();
        assert!(
            observe_held_checked(root.path(), &broken, "analysis_failed", "input-b", &|| Ok(
                ()
            ))
            .is_err()
        );
        assert!(request_with_id_checked(root.path(), &broken, owner_a, &|| Ok(())).is_err());
    }
}
