// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Atomic local-link identity establishment.
//!
//! The Rust-only identity bundle deliberately nests `state.json` in `link/ca/`
//! beside `cert.pem` and `private.pem`, so `publish_staged_dir` can publish the
//! complete identity with one create-only rename. Legacy journals keep
//! `state.json` at `link/state.json`; committed-identity and SPL readers accept
//! both layouts without copying or rewriting either one.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use solstone_core_journal_io::{
    JsonWriteOptions, LockError, LockOptions, StagedDirOptions, StagedWriteError,
    hold_existing_lock, hold_lock, publish_staged_dir, write_json,
};

use crate::ca::{CaError, LocalCa, generate_ca, jid_from_spki, load_ca};
use crate::mark::{Mark, MarkError, MarkRenderSpec, mark_from_jid, mark_words_from_jid};
use crate::publish_checkpoint::PublishCheckpoint;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkState {
    pub instance_id: String,
    pub home_label: String,
    pub locked_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkState {
    Locked,
    Proposed,
    Unavailable,
}

impl MarkState {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Locked => "locked",
            Self::Proposed => "proposed",
            Self::Unavailable => "unavailable",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkSnapshot {
    pub state: MarkState,
    pub proposal_id: Option<String>,
    pub render: Option<MarkRenderSpec>,
}

#[derive(Debug)]
pub enum EstablishError {
    Lock(LockError),
    Publish(StagedWriteError),
    Ca(CaError),
    Mark(MarkError),
    NoCandidate,
    ProposalConflict,
    AlreadyLocked,
    State(String),
    CatalogState {
        id: &'static str,
        diagnostic: Option<String>,
    },
}

impl EstablishError {
    pub(crate) fn presentation(&self, locale: &str) -> String {
        use solstone_core_convey_http::window_catalog::{strings, text};
        match self {
            Self::Lock(LockError::Io { path, source }) => {
                let path = path.display().to_string();
                let source = source.to_string();
                strings(
                    locale,
                    "journal.setup.identity.io.error",
                    [("path", path.as_str()), ("error", source.as_str())],
                )
            }
            Self::Lock(LockError::Timeout(timeout)) => {
                let path = timeout.path.display().to_string();
                let seconds = timeout.timeout.as_secs_f64().to_string();
                strings(
                    locale,
                    "journal.setup.identity.lock.timeout",
                    [("path", path.as_str()), ("seconds", seconds.as_str())],
                )
            }
            Self::Publish(StagedWriteError::Io { path, source }) => {
                let path = path.display().to_string();
                let source = source.to_string();
                strings(
                    locale,
                    "journal.setup.identity.io.error",
                    [("path", path.as_str()), ("error", source.as_str())],
                )
            }
            Self::Publish(StagedWriteError::Populate { path, source }) => {
                let path = path.display().to_string();
                let source = source.to_string();
                strings(
                    locale,
                    "journal.setup.identity.io.error",
                    [("path", path.as_str()), ("error", source.as_str())],
                )
            }
            Self::Ca(CaError::Rcgen(error)) => error.to_string(),
            Self::Ca(CaError::InvalidCa(message)) => strings(
                locale,
                "journal.setup.identity.ca.invalid",
                [("detail", *message)],
            ),
            Self::Ca(CaError::InvalidSpki(message)) => strings(
                locale,
                "journal.setup.identity.spki.invalid",
                [("detail", *message)],
            ),
            Self::Ca(CaError::Randomness) => {
                text(locale, "journal.setup.identity.ca.randomness.unavailable")
            }
            Self::Mark(MarkError::Asset(message)) => strings(
                locale,
                "journal.setup.identity.mark.asset.invalid",
                [("detail", message.as_str())],
            ),
            Self::Mark(MarkError::Argon2(error)) => error.to_string(),
            Self::Mark(MarkError::InvalidJid(message)) => strings(
                locale,
                "journal.setup.identity.mark.jid.invalid",
                [("detail", message.as_str())],
            ),
            Self::NoCandidate => text(locale, "journal.setup.identity.no.candidate"),
            Self::ProposalConflict => {
                text(locale, "journal.setup.refusal.identity.proposal.conflict")
            }
            Self::AlreadyLocked => text(locale, "journal.setup.refusal.journal.id.already.locked"),
            Self::State(detail) => strings(
                locale,
                "journal.setup.identity.invalid",
                [("detail", detail)],
            ),
            Self::CatalogState {
                id,
                diagnostic: Some(value),
            } => strings(locale, id, [("error", value)]),
            Self::CatalogState {
                id,
                diagnostic: None,
            } => text(locale, id),
        }
    }
}

impl fmt::Display for EstablishError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.presentation(solstone_core_convey_http::window_catalog::ENGLISH))
    }
}

impl std::error::Error for EstablishError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Lock(error) => Some(error),
            Self::Publish(error) => Some(error),
            Self::Ca(error) => Some(error),
            Self::Mark(error) => Some(error),
            Self::NoCandidate
            | Self::ProposalConflict
            | Self::AlreadyLocked
            | Self::State(_)
            | Self::CatalogState { .. } => None,
        }
    }
}

impl From<LockError> for EstablishError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}

impl From<StagedWriteError> for EstablishError {
    fn from(error: StagedWriteError) -> Self {
        Self::Publish(error)
    }
}

impl From<CaError> for EstablishError {
    fn from(error: CaError) -> Self {
        Self::Ca(error)
    }
}

impl From<MarkError> for EstablishError {
    fn from(error: MarkError) -> Self {
        Self::Mark(error)
    }
}

pub fn lock_in(journal_root: &Path) -> Result<LinkState, EstablishError> {
    lock_in_with_interruption(journal_root, &NoopInterruption)
}

trait PublishInterruption {
    fn at(&self, checkpoint: PublishCheckpoint) -> Result<(), EstablishError>;
}

struct NoopInterruption;

impl PublishInterruption for NoopInterruption {
    fn at(&self, _checkpoint: PublishCheckpoint) -> Result<(), EstablishError> {
        Ok(())
    }
}

fn lock_in_with_interruption(
    journal_root: &Path,
    interruption: &dyn PublishInterruption,
) -> Result<LinkState, EstablishError> {
    let bundle = bundle_path(journal_root);
    let _lock = hold_lock(identity_lock_path(journal_root), LockOptions::default())?;
    if bundle.exists() {
        let state = load_bundle(&bundle)?;
        discard_candidate_unlocked(&candidate_path(journal_root));
        return Ok(state);
    }

    let candidate = candidate_path(journal_root);
    let ca = load_candidate_for_promotion(&candidate)?;
    promote_candidate(journal_root, &ca, interruption)
}

fn promote_candidate(
    journal_root: &Path,
    ca: &LocalCa,
    interruption: &dyn PublishInterruption,
) -> Result<LinkState, EstablishError> {
    let bundle = bundle_path(journal_root);
    let candidate = candidate_path(journal_root);
    let instance_id = jid_from_spki(ca.spki_der())?;
    let home_label = mark_words_from_jid(&instance_id)?;
    let state = LinkState {
        instance_id,
        home_label,
        locked_at: now_ms(),
    };
    publish_bundle(&bundle, ca, &state, interruption)?;
    discard_candidate_unlocked(&candidate);
    Ok(state)
}

pub fn read_mark_snapshot(journal_root: &Path) -> Result<MarkSnapshot, EstablishError> {
    let lock_path = identity_lock_path(journal_root);
    let lock = hold_existing_lock(&lock_path, LockOptions::default())?;
    let snapshot = read_mark_snapshot_unlocked(journal_root);
    if lock.is_some() {
        return snapshot;
    }
    // A first writer may have created the authority while the unlocked read ran.
    // Re-read under that same sidecar if it appeared; never create one for a GET.
    let born_lock = hold_existing_lock(&lock_path, LockOptions::default())?;
    if born_lock.is_some() {
        read_mark_snapshot_unlocked(journal_root)
    } else {
        snapshot
    }
}

/// The retained preview route may create the first proposal, under the same
/// identity lock that guards regeneration and commit.
pub fn ensure_mark_snapshot(journal_root: &Path) -> Result<MarkSnapshot, EstablishError> {
    let _lock = hold_lock(identity_lock_path(journal_root), LockOptions::default())?;
    let snapshot = read_mark_snapshot_unlocked(journal_root)?;
    if snapshot.state != MarkState::Unavailable {
        return Ok(snapshot);
    }
    generate_and_publish_candidate(&candidate_path(journal_root))?;
    read_mark_snapshot_unlocked(journal_root)
}

fn read_mark_snapshot_unlocked(journal_root: &Path) -> Result<MarkSnapshot, EstablishError> {
    if let Some(state) = load_committed(journal_root)? {
        let render = mark_from_jid(&state.instance_id)?.to_render_spec();
        return Ok(MarkSnapshot {
            state: MarkState::Locked,
            proposal_id: Some(state.instance_id),
            render: Some(render),
        });
    }

    let candidate = candidate_path(journal_root);
    match load_candidate_for_promotion(&candidate) {
        Ok(ca) => {
            let instance_id = jid_from_spki(ca.spki_der())?;
            let render = mark_from_jid(&instance_id)?.to_render_spec();
            Ok(MarkSnapshot {
                state: MarkState::Proposed,
                proposal_id: Some(instance_id),
                render: Some(render),
            })
        }
        Err(EstablishError::NoCandidate) => Ok(MarkSnapshot {
            state: MarkState::Unavailable,
            proposal_id: None,
            render: None,
        }),
        Err(error) => Err(error),
    }
}

pub fn commit_proposal(
    journal_root: &Path,
    proposal_id: &str,
) -> Result<LinkState, EstablishError> {
    let _lock = hold_lock(identity_lock_path(journal_root), LockOptions::default())?;
    let bundle = bundle_path(journal_root);
    if bundle.exists() {
        let state = load_bundle(&bundle)?;
        if state.instance_id == proposal_id {
            return Ok(state);
        } else {
            return Err(EstablishError::ProposalConflict);
        }
    }

    let candidate = candidate_path(journal_root);
    let ca = match load_candidate_for_promotion(&candidate) {
        Ok(ca) => ca,
        Err(EstablishError::NoCandidate) => return Err(EstablishError::ProposalConflict),
        Err(e) => return Err(e),
    };
    let candidate_id = jid_from_spki(ca.spki_der())?;
    if candidate_id != proposal_id {
        return Err(EstablishError::ProposalConflict);
    }
    promote_candidate(journal_root, &ca, &NoopInterruption)
}

pub fn regenerate_proposal(journal_root: &Path) -> Result<LocalCa, EstablishError> {
    let _lock = hold_lock(identity_lock_path(journal_root), LockOptions::default())?;
    if load_committed(journal_root)?.is_some() {
        return Err(EstablishError::AlreadyLocked);
    }
    let candidate = candidate_path(journal_root);
    match load_candidate_for_promotion(&candidate) {
        Ok(_) | Err(EstablishError::NoCandidate) => {}
        Err(error) => return Err(error),
    }
    discard_candidate_required(&candidate)?;
    generate_and_publish_candidate(&candidate)
}

#[cfg(all(feature = "host", feature = "test-hooks"))]
#[doc(hidden)]
pub fn run_env_paused_lock_in() {
    let Ok(journal) = std::env::var("SOL_LINK_TEST_JOURNAL") else {
        return;
    };
    let name = std::env::var("JOURNAL_IO_TEST_PAUSE_AT")
        .unwrap_or_else(|_| panic!("JOURNAL_IO_TEST_PAUSE_AT is required"));
    let checkpoint = PublishCheckpoint::from_name(&name)
        .unwrap_or_else(|| panic!("unknown publication checkpoint {name}"));
    let marker = std::env::var("JOURNAL_IO_TEST_MARKER")
        .ok()
        .map(PathBuf::from);
    lock_in_with_interruption(
        Path::new(&journal),
        &EnvPauseInterruption {
            wanted: checkpoint,
            marker,
        },
    )
    .expect("env-paused lock_in");
}

#[cfg(feature = "test-hooks")]
struct EnvPauseInterruption {
    wanted: PublishCheckpoint,
    marker: Option<PathBuf>,
}

#[cfg(feature = "test-hooks")]
impl PublishInterruption for EnvPauseInterruption {
    fn at(&self, checkpoint: PublishCheckpoint) -> Result<(), EstablishError> {
        if checkpoint != self.wanted {
            return Ok(());
        }
        if let Some(path) = &self.marker {
            let _ = fs::write(path, checkpoint.as_str());
        }
        loop {
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }
}

/// Return a valid staged candidate, regenerating a missing or invalid one.
pub fn current_candidate(journal_root: &Path) -> Result<LocalCa, EstablishError> {
    let candidate = candidate_path(journal_root);
    let _lock = hold_lock(identity_lock_path(journal_root), LockOptions::default())?;
    match load_candidate(&candidate) {
        Ok(ca) => Ok(ca),
        Err(_) => {
            discard_candidate_required(&candidate)?;
            generate_and_publish_candidate(&candidate)
        }
    }
}

/// Replace any staged candidate with a freshly generated CA.
pub fn regenerate_candidate(journal_root: &Path) -> Result<LocalCa, EstablishError> {
    let candidate = candidate_path(journal_root);
    let _lock = hold_lock(identity_lock_path(journal_root), LockOptions::default())?;
    discard_candidate_required(&candidate)?;
    generate_and_publish_candidate(&candidate)
}

/// Discard the staged candidate, if any.
pub fn discard_candidate(journal_root: &Path) -> Result<(), EstablishError> {
    let candidate = candidate_path(journal_root);
    let _lock = hold_lock(identity_lock_path(journal_root), LockOptions::default())?;
    discard_candidate_required(&candidate)
}

/// Derive the preview mark for a staged candidate CA.
pub fn candidate_mark(ca: &LocalCa) -> Result<Mark, EstablishError> {
    Ok(mark_from_jid(&jid_from_spki(ca.spki_der())?)?)
}

pub fn load_committed(journal_root: &Path) -> Result<Option<LinkState>, EstablishError> {
    let bundle = bundle_path(journal_root);
    match fs::symlink_metadata(&bundle) {
        Ok(_) => load_bundle(&bundle).map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(EstablishError::CatalogState {
            id: "journal.setup.identity.state.identity.directory",
            diagnostic: Some(error.to_string()),
        }),
    }
}

pub fn bundle_path(journal_root: &Path) -> PathBuf {
    journal_root.join("link").join("ca")
}

pub fn candidate_path(journal_root: &Path) -> PathBuf {
    journal_root.join("link").join("ca-staging")
}

fn identity_lock_path(journal_root: &Path) -> PathBuf {
    journal_root.join("link").join("identity")
}

fn load_candidate_for_promotion(candidate: &Path) -> Result<LocalCa, EstablishError> {
    match fs::symlink_metadata(candidate) {
        Ok(_) => load_candidate(candidate),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(EstablishError::NoCandidate),
        Err(error) => Err(EstablishError::CatalogState {
            id: "journal.setup.identity.state.candidate.directory",
            diagnostic: Some(error.to_string()),
        }),
    }
}

fn load_candidate(candidate: &Path) -> Result<LocalCa, EstablishError> {
    if !candidate.is_dir() {
        return Err(EstablishError::CatalogState {
            id: "journal.setup.identity.state.candidate.ca.is.not.a.directory",
            diagnostic: None,
        });
    }
    let certificate_pem = fs::read_to_string(candidate.join("cert.pem")).map_err(|error| {
        EstablishError::CatalogState {
            id: "journal.setup.identity.state.candidate.cert.pem",
            diagnostic: Some(error.to_string()),
        }
    })?;
    let private_key_pem = fs::read_to_string(candidate.join("private.pem")).map_err(|error| {
        EstablishError::CatalogState {
            id: "journal.setup.identity.state.candidate.private.pem",
            diagnostic: Some(error.to_string()),
        }
    })?;
    Ok(load_ca(&certificate_pem, &private_key_pem)?)
}

// Only new suggestions are screened. A word in an existing mark must keep its
// place in the frozen word table, including when a journal is restored.
const SKIP_SUGGESTIONS: &str = "
agonizing agony aneurism arousal bladder bloated bloating bonehead brownnose bucktooth
carnage cesspool chokehold chump commode deceased defile defiling degrading demeaning
depraved depravity deranged diaper dingbat disfigure douche enslave eskimo excretion
excretory fascism fester filth flaccid flogging fondling gangrene gigolo gonad gore
gory groin grope hatred humiliate humped idiocy imbecile impale impotence impotency
impotent jockstrap junkie latrine laxative lustfully lustily lustiness lusty maggot
maimed mammary moaner moaning mortuary mutilated mutilator neuter nutcase obituary
parasite parasitic racism rancidity rectal repugnant repulsive rotten rotting scabbed
scabby seduce seducing septic skinhead slain slobbery spew stank stench stinking
stinky stool strangle suffocate thong twerp unclothed underage underwear undress
unlovable unloved unwanted unworthy upchuck violate violator wimp zit
";

fn draw_suggestion<T>(
    mut draw: impl FnMut() -> Result<(T, [String; 2]), EstablishError>,
) -> Result<T, EstablishError> {
    loop {
        let (candidate, words) = draw()?;
        if !SKIP_SUGGESTIONS
            .split_ascii_whitespace()
            .any(|word| word == words[0] || word == words[1])
        {
            return Ok(candidate);
        }
    }
}

fn generate_and_publish_candidate(candidate: &Path) -> Result<LocalCa, EstablishError> {
    let ca = draw_suggestion(|| {
        let ca = generate_ca()?;
        let words = candidate_mark(&ca)?.to_render_spec().words;
        Ok((ca, words))
    })?;
    publish_candidate(candidate, &ca)?;
    Ok(ca)
}

fn publish_candidate(candidate: &Path, ca: &LocalCa) -> Result<(), EstablishError> {
    publish_staged_dir(
        candidate,
        StagedDirOptions {
            directory_mode: Some(0o700),
        },
        |staging| {
            write_ca_material(staging, ca)?;
            Ok::<_, io::Error>(())
        },
    )?;
    Ok(())
}

fn discard_candidate_required(candidate: &Path) -> Result<(), EstablishError> {
    match fs::symlink_metadata(candidate) {
        Ok(metadata) if metadata.is_dir() => {
            fs::remove_dir_all(candidate).map_err(|error| EstablishError::CatalogState {
                id: "journal.setup.identity.state.candidate.directory",
                diagnostic: Some(error.to_string()),
            })
        }
        Ok(_) => fs::remove_file(candidate).map_err(|error| EstablishError::CatalogState {
            id: "journal.setup.identity.state.candidate.directory",
            diagnostic: Some(error.to_string()),
        }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(EstablishError::CatalogState {
            id: "journal.setup.identity.state.candidate.directory",
            diagnostic: Some(error.to_string()),
        }),
    }
}

fn discard_candidate_unlocked(candidate: &Path) {
    let _ = discard_candidate_required(candidate);
}

fn publish_bundle(
    bundle: &Path,
    ca: &crate::ca::LocalCa,
    state: &LinkState,
    interruption: &dyn PublishInterruption,
) -> Result<(), EstablishError> {
    interruption.at(PublishCheckpoint::BeforeStagingDirCreate)?;
    publish_staged_dir(
        bundle,
        StagedDirOptions {
            directory_mode: Some(0o700),
        },
        |staging| {
            interruption
                .at(PublishCheckpoint::AfterStagingDirCreate)
                .map_err(io::Error::other)?;
            write_certificate(staging, ca)?;
            interruption
                .at(PublishCheckpoint::MidPopulateCert)
                .map_err(io::Error::other)?;
            write_private_key(staging, ca)?;
            interruption
                .at(PublishCheckpoint::MidPopulateKey)
                .map_err(io::Error::other)?;
            write_json(
                staging.join("state.json"),
                &json!({
                    "instance_id": state.instance_id,
                    "home_label": state.home_label,
                    "locked_at": state.locked_at,
                }),
                JsonWriteOptions {
                    mode: Some(0o600),
                    ..JsonWriteOptions::default()
                },
            )
            .map_err(io::Error::other)?;
            interruption
                .at(PublishCheckpoint::AfterPopulate)
                .map_err(io::Error::other)?;
            Ok::<_, io::Error>(())
        },
    )?;
    Ok(())
}

fn write_ca_material(staging: &Path, ca: &LocalCa) -> Result<(), io::Error> {
    write_certificate(staging, ca)?;
    write_private_key(staging, ca)
}

fn write_certificate(staging: &Path, ca: &LocalCa) -> Result<(), io::Error> {
    write_identity_file(staging, "cert.pem", ca.certificate_pem().as_bytes(), 0o644)
}

fn write_private_key(staging: &Path, ca: &LocalCa) -> Result<(), io::Error> {
    write_identity_file(
        staging,
        "private.pem",
        ca.private_key_pem().as_bytes(),
        0o600,
    )
}

#[cfg(target_os = "android")]
fn write_identity_file(
    staging: &Path,
    name: &str,
    bytes: &[u8],
    mode: u32,
) -> Result<(), io::Error> {
    // App policy denies path-based hard-link publication. Use the maintained
    // descriptor-bound create-only writer for these already-created stage dirs.
    let root = solstone_core_journal_io::JournalRoot::open(staging).map_err(io::Error::other)?;
    solstone_core_journal_io::write_bytes_exclusive_bound(
        &root,
        std::ffi::OsStr::new(name),
        bytes,
        mode,
    )
    .map_err(io::Error::other)
}

#[cfg(not(target_os = "android"))]
fn write_identity_file(
    staging: &Path,
    name: &str,
    bytes: &[u8],
    mode: u32,
) -> Result<(), io::Error> {
    solstone_core_journal_io::write_bytes_exclusive(
        staging.join(name),
        bytes,
        solstone_core_journal_io::AtomicWriteOptions { mode: Some(mode) },
    )
    .map_err(io::Error::other)
}

fn load_bundle(bundle: &Path) -> Result<LinkState, EstablishError> {
    if !bundle.is_dir() {
        return Err(EstablishError::CatalogState {
            id: "journal.setup.identity.state.ca.bundle.is.not.a.directory",
            diagnostic: None,
        });
    }
    let certificate_pem = fs::read_to_string(bundle.join("cert.pem")).map_err(|error| {
        EstablishError::CatalogState {
            id: "journal.setup.identity.state.cert.pem",
            diagnostic: Some(error.to_string()),
        }
    })?;
    let private_key_pem = fs::read_to_string(bundle.join("private.pem")).map_err(|error| {
        EstablishError::CatalogState {
            id: "journal.setup.identity.state.private.pem",
            diagnostic: Some(error.to_string()),
        }
    })?;
    let ca = load_ca(&certificate_pem, &private_key_pem)?;
    let state = read_state(&bundle.join("state.json"))?;
    let expected = jid_from_spki(ca.spki_der())?;
    if state.instance_id != expected {
        return Err(EstablishError::CatalogState {
            id: "journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key",
            diagnostic: None,
        });
    }
    Ok(state)
}

fn read_state(path: &Path) -> Result<LinkState, EstablishError> {
    let contents = fs::read_to_string(path).map_err(|error| EstablishError::CatalogState {
        id: "journal.setup.identity.state.state.json",
        diagnostic: Some(error.to_string()),
    })?;
    let value: Value =
        serde_json::from_str(&contents).map_err(|error| EstablishError::CatalogState {
            id: "journal.setup.identity.state.state.json",
            diagnostic: Some(error.to_string()),
        })?;
    let object = value
        .as_object()
        .ok_or_else(|| EstablishError::CatalogState {
            id: "journal.setup.identity.state.state.json.must.be.an.object",
            diagnostic: None,
        })?;
    let instance_id = object
        .get("instance_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| EstablishError::CatalogState {
            id: "journal.setup.identity.state.state.json.instance.id.is.missing",
            diagnostic: None,
        })?;
    let home_label = object
        .get("home_label")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let locked_at = object
        .get("locked_at")
        .and_then(Value::as_i64)
        .ok_or_else(|| EstablishError::CatalogState {
            id: "journal.setup.identity.state.state.json.locked.at.is.missing",
            diagnostic: None,
        })?;
    Ok(LinkState {
        instance_id: instance_id.to_owned(),
        home_label: home_label.to_owned(),
        locked_at,
    })
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .try_into()
        .unwrap_or(i64::MAX)
}

#[cfg(test)]
#[test]
fn mark_suggestions_skip_either_word_until_the_first_acceptable_draw() {
    for pairs in [
        &[["lather", "rectangle"]][..],
        &[
            ["lather", "rectal"],
            ["rectal", "lather"],
            ["lather", "rectangle"],
        ],
    ] {
        let mut draws = pairs.iter().enumerate();
        let accepted = draw_suggestion(|| {
            let (index, pair) = draws.next().expect("drew past the acceptable mark");
            Ok((index, pair.map(String::from)))
        })
        .unwrap();
        assert_eq!(accepted, pairs.len() - 1);
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn lock_in_publishes_one_complete_bundle_and_is_idempotent() {
        let temporary = TempDir::new();
        current_candidate(temporary.path()).unwrap();
        let first = lock_in(temporary.path()).unwrap();
        let bundle = bundle_path(temporary.path());
        let before = fs::read(bundle.join("state.json")).unwrap();

        let second = lock_in(temporary.path()).unwrap();

        assert_eq!(
            first.home_label,
            mark_words_from_jid(&first.instance_id).unwrap()
        );
        assert_eq!(first, second);
        assert_eq!(fs::read(bundle.join("state.json")).unwrap(), before);
        assert!(bundle.join("cert.pem").is_file());
        // POSIX mode bits are not the Windows private-file permission model.
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(bundle.join("private.pem"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        assert_complete_bundle(temporary.path());
    }

    #[test]
    fn inconsistent_existing_bundle_fails_loudly() {
        let temporary = TempDir::new();
        let bundle = bundle_path(temporary.path());
        fs::create_dir_all(&bundle).unwrap();
        fs::write(bundle.join("cert.pem"), "not a certificate").unwrap();

        let error = lock_in(temporary.path()).unwrap_err();

        assert!(error.to_string().contains("invalid local link state"));
    }

    #[test]
    fn concurrent_commit_and_regeneration_never_lock_an_unseen_proposal() {
        let temporary = TempDir::new();
        let offered = ensure_mark_snapshot(temporary.path()).unwrap();
        let expected_id = offered.proposal_id.clone().unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(3));
        let commit_root = temporary.path().to_owned();
        let commit_barrier = barrier.clone();
        let commit_id = expected_id.clone();
        let commit = std::thread::spawn(move || {
            commit_barrier.wait();
            commit_proposal(&commit_root, &commit_id)
        });
        let regenerate_root = temporary.path().to_owned();
        let regenerate_barrier = barrier.clone();
        let regenerate = std::thread::spawn(move || {
            regenerate_barrier.wait();
            regenerate_proposal(&regenerate_root)
        });
        barrier.wait();
        let committed = commit.join().unwrap();
        let regenerated = regenerate.join().unwrap();
        let snapshot = read_mark_snapshot(temporary.path()).unwrap();
        match (committed, regenerated) {
            (Ok(locked), Err(EstablishError::AlreadyLocked)) => {
                assert_eq!(locked.instance_id, expected_id);
                assert_eq!(snapshot.state, MarkState::Locked);
                assert_eq!(snapshot.proposal_id, Some(expected_id));
                assert_eq!(
                    serde_json::to_value(snapshot.render).unwrap(),
                    serde_json::to_value(offered.render).unwrap()
                );
            }
            (Err(EstablishError::ProposalConflict), Ok(candidate)) => {
                assert!(load_committed(temporary.path()).unwrap().is_none());
                assert_eq!(snapshot.state, MarkState::Proposed);
                let new_id = jid_from_spki(candidate.spki_der()).unwrap();
                assert_ne!(new_id, expected_id);
                assert_eq!(snapshot.proposal_id, Some(new_id));
            }
            _ => panic!("commit and regeneration did not share identity authority"),
        }
    }

    #[test]
    fn candidate_survives_between_previews() {
        let temporary = TempDir::new();
        let first = current_candidate(temporary.path()).unwrap();
        let second = current_candidate(temporary.path()).unwrap();

        assert_eq!(first.certificate_pem(), second.certificate_pem());
        assert_eq!(
            candidate_mark(&first).unwrap(),
            candidate_mark(&second).unwrap()
        );
        assert!(candidate_path(temporary.path()).join("cert.pem").is_file());
        assert!(
            candidate_path(temporary.path())
                .join("private.pem")
                .is_file()
        );
    }

    #[test]
    fn regenerate_candidate_replaces_the_existing_candidate() {
        let temporary = TempDir::new();
        let first = current_candidate(temporary.path()).unwrap();
        let first_certificate = first.certificate_pem().to_owned();
        let second = regenerate_candidate(temporary.path()).unwrap();

        assert_ne!(first_certificate, second.certificate_pem());
        assert_eq!(
            fs::read_to_string(candidate_path(temporary.path()).join("cert.pem")).unwrap(),
            second.certificate_pem()
        );
        assert_eq!(
            fs::read_dir(candidate_path(temporary.path()))
                .unwrap()
                .count(),
            2
        );
    }

    #[test]
    fn discard_candidate_leaves_nothing_to_promote() {
        let temporary = TempDir::new();
        current_candidate(temporary.path()).unwrap();
        discard_candidate(temporary.path()).unwrap();

        assert!(!candidate_path(temporary.path()).exists());
        assert!(matches!(
            lock_in(temporary.path()),
            Err(EstablishError::NoCandidate)
        ));
    }

    #[test]
    fn lock_in_commits_the_last_previewed_candidate() {
        let temporary = TempDir::new();
        let first = current_candidate(temporary.path()).unwrap();
        let first_mark = candidate_mark(&first).unwrap();
        let regenerated = regenerate_candidate(temporary.path()).unwrap();
        let regenerated_mark = candidate_mark(&regenerated).unwrap();
        assert_ne!(first.certificate_pem(), regenerated.certificate_pem());
        let previewed = current_candidate(temporary.path()).unwrap();
        assert_eq!(candidate_mark(&previewed).unwrap(), regenerated_mark);

        lock_in(temporary.path()).unwrap();
        let committed = load_ca(
            &fs::read_to_string(bundle_path(temporary.path()).join("cert.pem")).unwrap(),
            &fs::read_to_string(bundle_path(temporary.path()).join("private.pem")).unwrap(),
        )
        .unwrap();
        assert_eq!(candidate_mark(&committed).unwrap(), regenerated_mark);
        assert_ne!(first_mark, regenerated_mark);
    }

    #[test]
    fn committed_lock_in_discards_a_stray_candidate() {
        let temporary = TempDir::new();
        current_candidate(temporary.path()).unwrap();
        let first = lock_in(temporary.path()).unwrap();
        regenerate_candidate(temporary.path()).unwrap();
        assert!(candidate_path(temporary.path()).exists());

        assert_eq!(lock_in(temporary.path()).unwrap(), first);
        assert!(!candidate_path(temporary.path()).exists());
    }

    #[test]
    fn lock_in_rejects_bundle_missing_cert_pem() {
        let temporary = committed_journal();
        fs::remove_file(bundle_path(temporary.path()).join("cert.pem")).unwrap();
        let error = lock_in(temporary.path()).unwrap_err();
        assert!(error.to_string().contains("cert.pem"));
    }

    #[test]
    fn lock_in_rejects_bundle_missing_private_pem() {
        let temporary = committed_journal();
        fs::remove_file(bundle_path(temporary.path()).join("private.pem")).unwrap();
        let error = lock_in(temporary.path()).unwrap_err();
        assert!(error.to_string().contains("private.pem"));
    }

    #[test]
    fn lock_in_rejects_bundle_missing_state_json() {
        let temporary = committed_journal();
        fs::remove_file(bundle_path(temporary.path()).join("state.json")).unwrap();
        let error = lock_in(temporary.path()).unwrap_err();
        assert!(error.to_string().contains("state.json"));
    }

    #[test]
    fn lock_in_rejects_bundle_with_invalid_private_key() {
        let temporary = committed_journal();
        fs::write(
            bundle_path(temporary.path()).join("private.pem"),
            "not a private key",
        )
        .unwrap();
        let error = lock_in(temporary.path()).unwrap_err();
        assert!(matches!(error, EstablishError::Ca(_)));
    }

    #[test]
    fn lock_in_rejects_bundle_with_malformed_state_json() {
        let temporary = committed_journal();
        fs::write(bundle_path(temporary.path()).join("state.json"), b"[]").unwrap();
        let error = lock_in(temporary.path()).unwrap_err();
        assert!(error.to_string().contains("state.json must be an object"));
    }

    #[test]
    fn lock_in_rejects_bundle_when_state_instance_id_does_not_match_ca() {
        let temporary = committed_journal();
        let path = bundle_path(temporary.path()).join("state.json");
        let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["instance_id"] = json!("not-the-committed-jid");
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        let error = lock_in(temporary.path()).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("state instance_id does not match the CA public key")
        );
    }

    #[test]
    fn interrupt_before_staging_dir_create_leaves_no_bundle_and_retries() {
        assert_interrupt_before_publish_then_retry(PublishCheckpoint::BeforeStagingDirCreate);
    }

    #[test]
    fn interrupt_after_staging_dir_create_leaves_no_bundle_and_retries() {
        assert_interrupt_before_publish_then_retry(PublishCheckpoint::AfterStagingDirCreate);
    }

    #[test]
    fn interrupt_after_cert_write_leaves_no_bundle_and_retries() {
        assert_interrupt_before_publish_then_retry(PublishCheckpoint::MidPopulateCert);
    }

    #[test]
    fn interrupt_after_private_key_write_leaves_no_bundle_and_retries() {
        assert_interrupt_before_publish_then_retry(PublishCheckpoint::MidPopulateKey);
    }

    #[test]
    fn interrupt_after_populate_leaves_no_bundle_and_retries() {
        assert_interrupt_before_publish_then_retry(PublishCheckpoint::AfterPopulate);
    }

    struct FailAt(PublishCheckpoint);

    impl PublishInterruption for FailAt {
        fn at(&self, checkpoint: PublishCheckpoint) -> Result<(), EstablishError> {
            if checkpoint == self.0 {
                Err(EstablishError::State(format!(
                    "injected at {}",
                    checkpoint.as_str()
                )))
            } else {
                Ok(())
            }
        }
    }

    fn committed_journal() -> TempDir {
        let temporary = TempDir::new();
        current_candidate(temporary.path()).unwrap();
        lock_in(temporary.path()).unwrap();
        temporary
    }

    fn assert_interrupt_before_publish_then_retry(checkpoint: PublishCheckpoint) {
        let temporary = TempDir::new();
        current_candidate(temporary.path()).unwrap();
        assert!(
            lock_in_with_interruption(temporary.path(), &FailAt(checkpoint)).is_err(),
            "checkpoint: {}",
            checkpoint.as_str()
        );
        assert!(
            !bundle_path(temporary.path()).exists(),
            "checkpoint: {}",
            checkpoint.as_str()
        );
        lock_in(temporary.path()).unwrap();
        assert_complete_bundle(temporary.path());
    }

    fn assert_complete_bundle(journal: &Path) {
        let bundle = bundle_path(journal);
        assert!(bundle.join("cert.pem").is_file());
        assert!(bundle.join("private.pem").is_file());
        assert!(bundle.join("state.json").is_file());
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(bundle.join("private.pem"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        let state = load_committed(journal).unwrap().unwrap();
        let ca = load_ca(
            &fs::read_to_string(bundle.join("cert.pem")).unwrap(),
            &fs::read_to_string(bundle.join("private.pem")).unwrap(),
        )
        .unwrap();
        assert_eq!(state.instance_id, jid_from_spki(ca.spki_der()).unwrap());
    }

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "solstone-core-sol-link-establish-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
