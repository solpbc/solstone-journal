// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Write-owning SPL enrollment and posture operations.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use crate::service_token_write::{
    ServiceTokenPublication, ServiceTokenWriteRefusal, save_service_token_at_root_unlocked,
};
use serde_json::{Map, Value, json};
use solstone_core_journal_config::{get_journal_config_path, read_journal_config};
use solstone_core_journal_config_write::{
    BoundConfigOutcome, BoundConfigRefusal, ConfigMutationError, JournalConfigMutation,
    mutate_journal_config, mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_sol_link::ca::LocalCa;
use solstone_core_sol_link::pairing::attestation::mint_home_enroll_proof;
use solstone_core_sol_link::service_identity::{
    ServiceIdentity, ServiceIdentityError, load_or_create_service_identity,
    load_service_identity_ca,
};
use thiserror::Error;

pub const DEFAULT_RELAY_URL: &str = "https://link.solstone.app";

#[derive(Debug, Error)]
pub enum EnrollError {
    #[error("relay rejected enrollment (HTTP {status})")]
    Rejected { status: u16, reason: Option<String> },
    #[error("relay is unreachable: {0}")]
    Unreachable(String),
    #[error("relay response was invalid: {0}")]
    Response(String),
    #[error("could not sign the enrollment proof: {0}")]
    Proof(String),
}

#[derive(Debug, Error)]
pub enum EnableSplError {
    #[error("private-link enable was interrupted")]
    Interrupted,
    #[error("journal config is not initialized")]
    JournalNotInitialized,
    #[error(transparent)]
    Identity(#[from] ServiceIdentityError),
    #[error(transparent)]
    Enroll(#[from] EnrollError),
    #[error(transparent)]
    Mutation(#[from] BoundConfigRefusal),
    #[error("private-link service token publication was refused")]
    Token(Box<SplTokenFailure>),
}

#[derive(Debug, Error)]
pub enum DisableSplError {
    #[error("journal config is not initialized")]
    JournalNotInitialized,
    #[error(transparent)]
    Mutation(#[from] ConfigMutationError),
    #[error("could not remove private-link service credential: {0}")]
    TokenRemoval(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SplDisableOutcome {
    pub was_enabled: bool,
}

/// Persisted pending private-link turn-on intent stored under `config/journal.json`
/// (`link.pending_enable`), paired with the monotonic `link.intent_generation`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PendingEnableIntent {
    pub generation: u64,
    pub started_at: i64,
    pub reason_code: Option<String>,
    pub retry_after_unix: Option<i64>,
}

/// Snapshot of `link` posture and pending intent from `config/journal.json`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LinkIntentState {
    pub posture_spl: bool,
    pub intent_generation: u64,
    pub pending_enable: Option<PendingEnableIntent>,
}

#[derive(Debug, Error)]
pub enum PendingEnableError {
    #[error("private-link is already enabled")]
    AlreadyEnabled,
    #[error("journal config is not initialized")]
    JournalNotInitialized,
    #[error("private-link enable was interrupted")]
    Interrupted,
    #[error(transparent)]
    Mutation(#[from] BoundConfigRefusal),
    #[error("could not clear stale service credential: {0}")]
    TokenRemoval(String),
}

#[derive(Debug, Error)]
pub enum CancelPendingError {
    #[error("private-link is already enabled")]
    AlreadyEnabled,
    #[error("journal config is not initialized")]
    JournalNotInitialized,
    #[error(transparent)]
    Mutation(#[from] ConfigMutationError),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CancelPendingOutcome {
    pub cancelled: bool,
}

#[derive(Debug)]
pub enum CommitFreeEnableOutcome {
    Committed(Box<SplEnablePublication>),
    Cancelled,
}

pub fn read_link_intent(journal_root: &Path) -> LinkIntentState {
    let Ok(read) = read_journal_config(journal_root) else {
        return LinkIntentState::default();
    };
    let Some(config) = read.config else {
        return LinkIntentState::default();
    };
    let Some(link) = config.get("link").and_then(Value::as_object) else {
        return LinkIntentState::default();
    };
    let posture_spl = link.get("posture").and_then(Value::as_str) == Some("spl");
    let intent_generation = link
        .get("intent_generation")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let pending_enable = link
        .get("pending_enable")
        .and_then(Value::as_object)
        .and_then(|pending| {
            let generation = pending.get("generation").and_then(Value::as_u64)?;
            let started_at = pending.get("started_at").and_then(Value::as_i64)?;
            let reason_code = pending
                .get("reason_code")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let retry_after_unix = pending.get("retry_after_unix").and_then(Value::as_i64);
            Some(PendingEnableIntent {
                generation,
                started_at,
                reason_code,
                retry_after_unix,
            })
        });
    LinkIntentState {
        posture_spl,
        intent_generation,
        pending_enable,
    }
}

pub fn relay_url(journal_root: &Path) -> String {
    if let Ok(value) = std::env::var("SOL_LINK_RELAY_URL") {
        let value = value.trim();
        if !value.is_empty() {
            return value.trim_end_matches('/').to_owned();
        }
    }
    if let Ok(read) = read_journal_config(journal_root)
        && let Some(value) = read
            .config
            .as_ref()
            .and_then(|config| config.get("link"))
            .and_then(Value::as_object)
            .and_then(|link| link.get("relay_url"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
    {
        return value.trim_end_matches('/').to_owned();
    }
    DEFAULT_RELAY_URL.to_owned()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnrollMode {
    Establish,
    Renew,
}

/// Enroll or renew at the relay, proving possession of the CA private key.
///
/// The CA public key is not a secret, so every call carries a fresh proof
/// signed with the CA; a relay that has recorded one refuses unsigned calls.
pub fn enroll_home(
    relay_base_url: &str,
    instance_id: &str,
    ca: &LocalCa,
    mode: EnrollMode,
) -> Result<String, EnrollError> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| EnrollError::Proof(error.to_string()))?
        .as_secs() as i64;
    let proof = mint_home_enroll_proof(ca, instance_id, &relay_audience(relay_base_url), now)
        .map_err(|error| EnrollError::Proof(error.to_string()))?;
    let payload = enroll_payload(instance_id, &ca.public_key_spki_pem(), &proof, mode);
    let agent = crate::relay_access::build_isolated_ureq_agent(Duration::from_secs(30));
    let response = agent
        .post(&format!(
            "{}/enroll/home",
            relay_base_url.trim_end_matches('/')
        ))
        .header("Content-Type", "application/json")
        .header("User-Agent", "")
        .send(payload);
    let response = match response {
        Ok(response) => response,
        Err(error) => return Err(EnrollError::Unreachable(error.to_string())),
    };
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        let body = response.into_body().read_to_string().unwrap_or_default();
        return map_enroll_response(status, &body);
    }
    let body = response.into_body().read_to_string().map_err(|error| {
        if matches!(error, ureq::Error::Timeout(_)) {
            EnrollError::Unreachable(error.to_string())
        } else {
            EnrollError::Response(error.to_string())
        }
    })?;
    map_enroll_response(status, &body)
}

/// The relay's host as it sees itself in a request URL: the authority without
/// credentials, lowercased, with the scheme's default port omitted.
pub(crate) fn relay_audience(relay_base_url: &str) -> String {
    let (scheme, rest) = relay_base_url
        .split_once("://")
        .unwrap_or(("", relay_base_url));
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let authority = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host)
        .to_ascii_lowercase();
    let default_port = match scheme.to_ascii_lowercase().as_str() {
        "https" | "wss" => ":443",
        "http" | "ws" => ":80",
        _ => return authority,
    };
    authority
        .strip_suffix(default_port)
        .map_or(authority.clone(), str::to_owned)
}

fn enroll_payload(instance_id: &str, ca_pubkey: &str, proof: &str, mode: EnrollMode) -> String {
    let mut body = json!({"instance_id": instance_id, "ca_pubkey": ca_pubkey, "proof": proof});
    if mode == EnrollMode::Renew {
        body["mode"] = Value::String("renew".to_owned());
    }
    serde_json::to_string(&body).expect("enrollment payload serializes")
}

/// Load the committed CA for a relay call made on behalf of `journal_root`.
pub fn enrollment_ca(journal_root: &Path) -> Result<LocalCa, EnrollError> {
    load_service_identity_ca(journal_root).map_err(|error| EnrollError::Proof(error.to_string()))
}

fn map_enroll_response(status: u16, body: &str) -> Result<String, EnrollError> {
    if !(200..300).contains(&status) {
        let reason = serde_json::from_str::<Value>(body).ok().and_then(|value| {
            value
                .get("error")
                .and_then(Value::as_str)
                .map(str::to_owned)
        });
        return Err(EnrollError::Rejected { status, reason });
    }
    let value: Value = serde_json::from_str(body)
        .map_err(|_| EnrollError::Response("body was not JSON".to_owned()))?;
    value
        .get("service_token")
        .or_else(|| value.get("account_token"))
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| EnrollError::Response("service token was missing".to_owned()))
}

/// Publication facts for the two independently atomic local changes.
#[derive(Debug)]
pub struct SplEnablePublication {
    pub posture: BoundConfigOutcome,
    /// Absent when the posture landed but its confirmation was uncertain.
    pub token: Option<ServiceTokenPublication>,
}

impl SplEnablePublication {
    pub fn confirmed(&self) -> bool {
        config_confirmed(&self.posture)
            && self
                .token
                .as_ref()
                .is_some_and(ServiceTokenPublication::confirmed)
    }
}

#[derive(Debug)]
pub struct SplTokenFailure {
    pub posture: BoundConfigOutcome,
    pub refusal: ServiceTokenWriteRefusal,
}

fn config_confirmed(outcome: &BoundConfigOutcome) -> bool {
    match outcome {
        BoundConfigOutcome::Unchanged => true,
        BoundConfigOutcome::Published(p) => {
            p.durability_uncertainty.is_none()
                && p.observation_uncertainty.is_none()
                && p.confirmation_refusal.is_none()
        }
    }
}

pub fn enable_spl(journal_root: &Path) -> Result<SplEnablePublication, EnableSplError> {
    enable_spl_with(
        journal_root,
        |identity, _ca_pubkey| {
            enroll_home(
                &relay_url(journal_root),
                &identity.instance_id,
                &enrollment_ca(journal_root)?,
                EnrollMode::Establish,
            )
        },
        || true,
    )
}

/// One-shot desktop entry: existing identity establishment precedes enrollment.
/// Embedded consent passes its already prepared identity to the bound entry.
pub fn enable_spl_with(
    journal_root: &Path,
    enroll: impl FnOnce(&ServiceIdentity, &str) -> Result<String, EnrollError>,
    active: impl Fn() -> bool,
) -> Result<SplEnablePublication, EnableSplError> {
    if !active() {
        return Err(EnableSplError::Interrupted);
    }
    require_journal_config(journal_root)?;
    let root = Arc::new(
        JournalRoot::open(journal_root)
            .map_err(|e| EnableSplError::Mutation(BoundConfigRefusal::Admission(Box::new(e))))?,
    );
    let identity = load_or_create_service_identity(journal_root)?;
    let ca = load_service_identity_ca(journal_root)?;
    enable_spl_at_root_with(&root, &identity, &ca.public_key_spki_pem(), enroll, active)
}

/// Publish only through the originally admitted root. Identity and CA belong to
/// the already signed consent request; this entry never establishes identity.
pub fn enable_spl_at_root_with(
    root: &Arc<JournalRoot>,
    identity: &ServiceIdentity,
    ca_pubkey: &str,
    enroll: impl FnOnce(&ServiceIdentity, &str) -> Result<String, EnrollError>,
    active: impl Fn() -> bool,
) -> Result<SplEnablePublication, EnableSplError> {
    let check = || {
        if !active() {
            return Err("private-link enable was interrupted".to_owned());
        }
        root.revalidate_canonical_binding()
            .map_err(|e| e.to_string())
    };
    check().map_err(|_| EnableSplError::Interrupted)?;
    let token = enroll(identity, ca_pubkey)?;
    crate::relay_access::mutate_service_configuration(root.canonical_path(), || {
        check().map_err(|_| EnableSplError::Interrupted)?;
        let posture =
            mutate_journal_config_at_root_checked(root, Default::default(), &check, |config| {
                let changed = config
                    .get("link")
                    .and_then(Value::as_object)
                    .and_then(|link| link.get("posture"))
                    .and_then(Value::as_str)
                    != Some("spl");
                if changed {
                    object_at(config, "link")
                        .insert("posture".to_owned(), Value::String("spl".to_owned()));
                }
                JournalConfigMutation { changed, value: () }
            })?
            .outcome;
        if !config_confirmed(&posture) {
            return Ok(SplEnablePublication {
                posture,
                token: None,
            });
        }
        match save_service_token_at_root_unlocked(root, &token, &check) {
            Ok(token) => Ok(SplEnablePublication {
                posture,
                token: Some(token),
            }),
            Err(refusal) => Err(EnableSplError::Token(Box::new(SplTokenFailure {
                posture,
                refusal,
            }))),
        }
    })
}

/// One-shot caller: capture a root once and retain actual publication facts.
pub fn save_service_token(
    journal_root: &Path,
    token: &str,
) -> Result<ServiceTokenPublication, ServiceTokenWriteRefusal> {
    let root =
        Arc::new(JournalRoot::open(journal_root).map_err(ServiceTokenWriteRefusal::from_error)?);
    crate::relay_access::mutate_service_configuration(root.canonical_path(), || {
        save_service_token_at_root_unlocked(&root, token, &|| Ok(()))
    })
}

fn remove_service_token_file_unlocked(journal_root: &Path) -> Result<(), String> {
    let tokens_dir = match solstone_core_journal_io::contained_path(journal_root, "link/tokens") {
        Ok(path) => path,
        Err(solstone_core_journal_io::PathError::Io { source, .. })
            if matches!(
                source.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(());
        }
        Err(error) => return Err(error.to_string()),
    };
    if !tokens_dir.is_dir() {
        return Ok(());
    }
    #[expect(
        clippy::disallowed_methods,
        reason = "system internal: removing service credential on private-link disable or lapsed reset"
    )]
    match solstone_core_journal_io::remove_file_immediate(&tokens_dir.join("account.json")) {
        Ok(_) => Ok(()),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(error.to_string()),
    }
}

fn current_intent_generation(link: &Map<String, Value>) -> u64 {
    link.get("intent_generation")
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

fn pending_generation_matches(link: &Map<String, Value>, expected: u64) -> bool {
    current_intent_generation(link) == expected
        && link
            .get("pending_enable")
            .and_then(Value::as_object)
            .and_then(|pending| pending.get("generation"))
            .and_then(Value::as_u64)
            == Some(expected)
}

fn pending_enable_json(
    generation: u64,
    started_at: i64,
    reason_code: Option<&str>,
    retry_after_unix: Option<i64>,
) -> Value {
    let mut map = Map::new();
    map.insert("generation".to_owned(), Value::from(generation));
    map.insert("started_at".to_owned(), Value::from(started_at));
    if let Some(reason) = reason_code {
        map.insert("reason_code".to_owned(), Value::String(reason.to_owned()));
    }
    if let Some(retry_after) = retry_after_unix {
        map.insert("retry_after_unix".to_owned(), Value::from(retry_after));
    }
    Value::Object(map)
}

/// Persist durable pending private-link turn-on intent and return its generation.
///
/// When `allow_from_lapsed_spl` is true and `link.posture` is stale `"spl"` (for
/// a confirmed lapsed or missing-token home), atomically resets `posture` to
/// `"direct"` and deletes any stale legacy `account.json` so pending/cancel/retry
/// share one canonical state.
pub fn begin_pending_enable_at_root(
    root: &Arc<JournalRoot>,
    started_at: i64,
    reason_code: Option<&str>,
    retry_after_unix: Option<i64>,
    allow_from_lapsed_spl: bool,
    active: impl Fn() -> bool,
) -> Result<u64, PendingEnableError> {
    require_journal_config(root.canonical_path())
        .map_err(|_| PendingEnableError::JournalNotInitialized)?;
    let check = || {
        if !active() {
            return Err("private-link enable was interrupted".to_owned());
        }
        root.revalidate_canonical_binding()
            .map_err(|e| e.to_string())
    };
    check().map_err(|_| PendingEnableError::Interrupted)?;
    crate::relay_access::mutate_service_configuration(root.canonical_path(), || {
        check().map_err(|_| PendingEnableError::Interrupted)?;
        let mut already_enabled = false;
        let mut cleared_lapsed_spl = false;
        let result =
            mutate_journal_config_at_root_checked(root, Default::default(), &check, |config| {
                let is_spl = config
                    .get("link")
                    .and_then(Value::as_object)
                    .and_then(|link| link.get("posture"))
                    .and_then(Value::as_str)
                    == Some("spl");
                if is_spl && !allow_from_lapsed_spl {
                    already_enabled = true;
                    return JournalConfigMutation {
                        changed: false,
                        value: 0,
                    };
                }
                let link = object_at(config, "link");
                if is_spl {
                    link.insert("posture".to_owned(), Value::String("direct".to_owned()));
                    cleared_lapsed_spl = true;
                }
                let next_gen = current_intent_generation(link).saturating_add(1);
                link.insert("intent_generation".to_owned(), Value::from(next_gen));
                link.insert(
                    "pending_enable".to_owned(),
                    pending_enable_json(next_gen, started_at, reason_code, retry_after_unix),
                );
                JournalConfigMutation {
                    changed: true,
                    value: next_gen,
                }
            })
            .map_err(|err| {
                if !active() {
                    PendingEnableError::Interrupted
                } else {
                    PendingEnableError::Mutation(err)
                }
            })?;
        if already_enabled {
            return Err(PendingEnableError::AlreadyEnabled);
        }
        if cleared_lapsed_spl {
            remove_service_token_file_unlocked(root.canonical_path())
                .map_err(PendingEnableError::TokenRemoval)?;
        }
        Ok(result.value)
    })
}

/// Update `reason_code` and `retry_after_unix` on an active pending enable if
/// its generation still matches.
pub fn update_pending_enable_at_root(
    root: &Arc<JournalRoot>,
    expected_generation: u64,
    reason_code: Option<&str>,
    retry_after_unix: Option<i64>,
) -> Result<bool, BoundConfigRefusal> {
    let check = || {
        root.revalidate_canonical_binding()
            .map_err(|e| e.to_string())
    };
    crate::relay_access::mutate_service_configuration(root.canonical_path(), || {
        let result =
            mutate_journal_config_at_root_checked(root, Default::default(), &check, |config| {
                let Some(link) = config.get_mut("link").and_then(Value::as_object_mut) else {
                    return JournalConfigMutation {
                        changed: false,
                        value: false,
                    };
                };
                if !pending_generation_matches(link, expected_generation) {
                    return JournalConfigMutation {
                        changed: false,
                        value: false,
                    };
                }
                let started_at = link
                    .get("pending_enable")
                    .and_then(Value::as_object)
                    .and_then(|p| p.get("started_at"))
                    .and_then(Value::as_i64)
                    .unwrap_or(0);
                let next = pending_enable_json(
                    expected_generation,
                    started_at,
                    reason_code,
                    retry_after_unix,
                );
                let changed = link.get("pending_enable") != Some(&next);
                if changed {
                    link.insert("pending_enable".to_owned(), next);
                }
                JournalConfigMutation {
                    changed,
                    value: true,
                }
            })?;
        Ok(result.value)
    })
}

/// Clear `pending_enable` and bump `intent_generation` only if `expected_generation`
/// is still active (e.g. when services or relay refuses with `403`).
pub fn clear_pending_enable_if_matches(
    root: &Arc<JournalRoot>,
    expected_generation: u64,
) -> Result<bool, BoundConfigRefusal> {
    let check = || {
        root.revalidate_canonical_binding()
            .map_err(|e| e.to_string())
    };
    crate::relay_access::mutate_service_configuration(root.canonical_path(), || {
        let result =
            mutate_journal_config_at_root_checked(root, Default::default(), &check, |config| {
                let Some(link) = config.get_mut("link").and_then(Value::as_object_mut) else {
                    return JournalConfigMutation {
                        changed: false,
                        value: false,
                    };
                };
                if !pending_generation_matches(link, expected_generation) {
                    return JournalConfigMutation {
                        changed: false,
                        value: false,
                    };
                }
                link.remove("pending_enable");
                let next_gen = current_intent_generation(link).saturating_add(1);
                link.insert("intent_generation".to_owned(), Value::from(next_gen));
                JournalConfigMutation {
                    changed: true,
                    value: true,
                }
            })?;
        Ok(result.value)
    })
}

/// Commit a validated free credential, fencing against cancel/disable via
/// `expected_generation`.
pub fn commit_free_enable_at_root(
    root: &Arc<JournalRoot>,
    expected_generation: Option<u64>,
    token: &str,
    active: impl Fn() -> bool,
) -> Result<CommitFreeEnableOutcome, EnableSplError> {
    let check = || {
        if !active() {
            return Err("private-link enable was interrupted".to_owned());
        }
        root.revalidate_canonical_binding()
            .map_err(|e| e.to_string())
    };
    check().map_err(|_| EnableSplError::Interrupted)?;
    crate::relay_access::mutate_service_configuration(root.canonical_path(), || {
        check().map_err(|_| EnableSplError::Interrupted)?;
        let mut cancelled = false;
        let posture =
            mutate_journal_config_at_root_checked(root, Default::default(), &check, |config| {
                if let Some(expected_gen) = expected_generation {
                    let matches = config
                        .get("link")
                        .and_then(Value::as_object)
                        .is_some_and(|link| pending_generation_matches(link, expected_gen));
                    if !matches {
                        cancelled = true;
                        return JournalConfigMutation {
                            changed: false,
                            value: (),
                        };
                    }
                }
                let link = object_at(config, "link");
                link.insert("posture".to_owned(), Value::String("spl".to_owned()));
                link.remove("pending_enable");
                let next_gen = current_intent_generation(link).saturating_add(1);
                link.insert("intent_generation".to_owned(), Value::from(next_gen));
                JournalConfigMutation {
                    changed: true,
                    value: (),
                }
            })?
            .outcome;
        if cancelled {
            return Ok(CommitFreeEnableOutcome::Cancelled);
        }
        if !config_confirmed(&posture) {
            return Ok(CommitFreeEnableOutcome::Committed(Box::new(
                SplEnablePublication {
                    posture,
                    token: None,
                },
            )));
        }
        match save_service_token_at_root_unlocked(root, token, &check) {
            Ok(token) => Ok(CommitFreeEnableOutcome::Committed(Box::new(
                SplEnablePublication {
                    posture,
                    token: Some(token),
                },
            ))),
            Err(refusal) => Err(EnableSplError::Token(Box::new(SplTokenFailure {
                posture,
                refusal,
            }))),
        }
    })
}

/// Cancel a persisted pending private-link turn-on without touching an already
/// enabled posture.
pub fn cancel_pending_enable(
    journal_root: &Path,
) -> Result<CancelPendingOutcome, CancelPendingError> {
    require_journal_config(journal_root).map_err(|_| CancelPendingError::JournalNotInitialized)?;
    crate::relay_access::mutate_service_configuration(journal_root, || {
        let mut already_enabled = false;
        let result = mutate_journal_config(journal_root, Default::default(), |config| {
            let is_spl = config
                .get("link")
                .and_then(Value::as_object)
                .and_then(|link| link.get("posture"))
                .and_then(Value::as_str)
                == Some("spl");
            if is_spl {
                already_enabled = true;
                return JournalConfigMutation {
                    changed: false,
                    value: CancelPendingOutcome { cancelled: false },
                };
            }
            let has_pending = config
                .get("link")
                .and_then(Value::as_object)
                .and_then(|link| link.get("pending_enable"))
                .is_some();
            if !has_pending {
                return JournalConfigMutation {
                    changed: false,
                    value: CancelPendingOutcome { cancelled: false },
                };
            }
            let link = object_at(config, "link");
            link.remove("pending_enable");
            let next_gen = current_intent_generation(link).saturating_add(1);
            link.insert("intent_generation".to_owned(), Value::from(next_gen));
            JournalConfigMutation {
                changed: true,
                value: CancelPendingOutcome { cancelled: true },
            }
        })?;
        if already_enabled {
            return Err(CancelPendingError::AlreadyEnabled);
        }
        Ok(result.value)
    })
}

pub fn disable_spl(journal_root: &Path) -> Result<SplDisableOutcome, DisableSplError> {
    require_journal_config(journal_root).map_err(|_| DisableSplError::JournalNotInitialized)?;
    crate::relay_access::mutate_service_configuration(journal_root, || {
        let result = mutate_journal_config(journal_root, Default::default(), |config| {
            let link_obj = config.get("link").and_then(Value::as_object);
            let enabled = link_obj
                .and_then(|link| link.get("posture"))
                .and_then(Value::as_str)
                == Some("spl");
            let has_pending = link_obj
                .and_then(|link| link.get("pending_enable"))
                .is_some();
            let changed = enabled || has_pending;
            if changed {
                let link = object_at(config, "link");
                link.insert("posture".to_owned(), Value::String("direct".to_owned()));
                link.remove("pending_enable");
                let next_gen = current_intent_generation(link).saturating_add(1);
                link.insert("intent_generation".to_owned(), Value::from(next_gen));
            }
            JournalConfigMutation {
                changed,
                value: SplDisableOutcome {
                    was_enabled: enabled,
                },
            }
        })?;
        remove_service_token_file_unlocked(journal_root).map_err(DisableSplError::TokenRemoval)?;
        Ok(result.value)
    })
}

fn require_journal_config(journal_root: &Path) -> Result<(), EnableSplError> {
    get_journal_config_path(journal_root)
        .is_file()
        .then_some(())
        .ok_or(EnableSplError::JournalNotInitialized)
}

fn object_at<'a>(parent: &'a mut Map<String, Value>, key: &str) -> &'a mut Map<String, Value> {
    if !parent.get(key).is_some_and(Value::is_object) {
        parent.insert(key.to_owned(), Value::Object(Map::new()));
    }
    parent
        .get_mut(key)
        .and_then(Value::as_object_mut)
        .expect("object inserted")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_proof_names_the_relay_host_the_call_goes_to() {
        for (url, host) in [
            ("https://link.solstone.app", "link.solstone.app"),
            ("https://Link.Solstone.App/", "link.solstone.app"),
            ("https://link.solstone.app:443/x", "link.solstone.app"),
            ("https://relay.example:8443", "relay.example:8443"),
            ("http://127.0.0.1:8787", "127.0.0.1:8787"),
            ("http://u:p@relay.example:80/", "relay.example"),
        ] {
            assert_eq!(relay_audience(url), host, "{url}");
        }
    }
    use std::{
        fs,
        path::PathBuf,
        sync::atomic::{AtomicU64, Ordering},
    };

    struct TempJournal(PathBuf);
    impl TempJournal {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "solstone-private-link-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            fs::create_dir_all(path.join("config")).unwrap();
            fs::write(
                path.join("config/journal.json"),
                b"{\"link\":{\"posture\":\"direct\"}}\n",
            )
            .unwrap();
            Self(path)
        }
    }
    impl Drop for TempJournal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn map_enroll_response_accepts_a_legacy_account_token() {
        let result = map_enroll_response(200, r#"{"account_token":"legacy-token"}"#);
        assert_eq!(result.unwrap(), "legacy-token");
    }

    #[test]
    fn map_enroll_response_rejects_non_json_http_error_bodies() {
        let result = map_enroll_response(503, "temporarily unavailable");
        assert!(matches!(
            result,
            Err(EnrollError::Rejected {
                status: 503,
                reason: None,
            })
        ));
    }

    #[test]
    fn token_overwrite_drops_legacy_key() {
        let journal = TempJournal::new();
        let path = journal.0.join("link/tokens/account.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"{\"account_token\":\"old\"}").unwrap();
        save_service_token(&journal.0, "new").unwrap();
        assert_eq!(
            fs::read_to_string(path)
                .unwrap()
                .replace(char::is_whitespace, ""),
            "{\"service_token\":\"new\"}"
        );
    }

    #[test]
    fn disable_noop_does_not_replace_config() {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;

        let journal = TempJournal::new();
        let path = journal.0.join("config/journal.json");
        let before = fs::read(&path).unwrap();
        #[cfg(unix)]
        let inode = fs::metadata(&path).unwrap().ino();
        assert_eq!(
            disable_spl(&journal.0).unwrap(),
            SplDisableOutcome { was_enabled: false }
        );
        assert_eq!(fs::read(path).unwrap(), before);
        #[cfg(unix)]
        assert_eq!(
            fs::metadata(journal.0.join("config/journal.json"))
                .unwrap()
                .ino(),
            inode
        );
    }

    #[test]
    fn disable_changes_only_spl_posture() {
        let journal = TempJournal::new();
        fs::write(
            journal.0.join("config/journal.json"),
            b"{\"link\":{\"posture\":\"spl\"}}\n",
        )
        .unwrap();
        assert_eq!(
            disable_spl(&journal.0).unwrap(),
            SplDisableOutcome { was_enabled: true }
        );
        assert_eq!(
            serde_json::from_slice::<Value>(
                &fs::read(journal.0.join("config/journal.json")).unwrap()
            )
            .unwrap()["link"]["posture"],
            "direct"
        );
    }

    #[test]
    fn interrupted_enrollment_cannot_publish_posture_or_token() {
        let journal = TempJournal::new();
        let config = journal.0.join("config/journal.json");
        let before = fs::read(&config).unwrap();
        let active = std::cell::Cell::new(true);
        let result = enable_spl_with(
            &journal.0,
            |_, _| {
                active.set(false);
                Ok("synthetic-token".to_owned())
            },
            || active.get(),
        );
        assert!(matches!(result, Err(EnableSplError::Interrupted)));
        assert_eq!(fs::read(config).unwrap(), before);
        assert!(!journal.0.join("link/tokens/account.json").exists());
    }

    #[test]
    fn posture_is_saved_before_a_failed_token_write() {
        let journal = TempJournal::new();
        fs::create_dir_all(journal.0.join("link")).unwrap();
        fs::write(journal.0.join("link/tokens"), b"not a directory").unwrap();
        let error =
            enable_spl_with(&journal.0, |_, _| Ok("token".to_owned()), || true).unwrap_err();
        assert!(matches!(error, EnableSplError::Token(_)));
        assert_eq!(
            serde_json::from_slice::<Value>(
                &fs::read(journal.0.join("config/journal.json")).unwrap()
            )
            .unwrap()["link"]["posture"],
            "spl"
        );
    }

    #[cfg(all(unix, feature = "test-hooks"))]
    #[test]
    fn bound_token_publication_never_reopens_a_substituted_root_or_parent() {
        use solstone_core_journal_io::{
            BoundPublicationPrimitive as Primitive, run_with_bound_publication_barrier,
        };
        for replace_root in [true, false] {
            for primitive in [Primitive::TempCreate, Primitive::AuthorizedRename] {
                let journal = TempJournal::new();
                let root = Arc::new(JournalRoot::open(&journal.0).unwrap());
                let save = |token| save_service_token_at_root_unlocked(&root, token, &|| Ok(()));
                assert!(save("original-token").unwrap().confirmed());
                let target = if replace_root {
                    journal.0.clone()
                } else {
                    journal.0.join("link/tokens")
                };
                let retained = target.with_extension("retained");
                let replacement_token = if replace_root {
                    target.join("link/tokens/account.json")
                } else {
                    target.join("account.json")
                };
                let retained_token = if replace_root {
                    retained.join("link/tokens/account.json")
                } else {
                    retained.join("account.json")
                };
                let moved = retained.clone();
                let replaced = target.clone();
                let control = replacement_token.clone();
                let (result, fired) = run_with_bound_publication_barrier(
                    primitive,
                    1,
                    move || {
                        fs::rename(&replaced, &moved).unwrap();
                        fs::create_dir_all(control.parent().unwrap()).unwrap();
                        fs::write(control, b"replacement-control").unwrap();
                    },
                    || save("new-synthetic-secret"),
                );
                assert!(fired);
                assert_eq!(
                    fs::read(&replacement_token).unwrap(),
                    b"replacement-control"
                );
                if primitive == Primitive::AuthorizedRename {
                    let publication = result.unwrap();
                    assert!(!publication.confirmed());
                    assert!(publication.confirmation_refusal.is_some());
                    assert!(matches!(
                        publication.native(),
                        solstone_core_journal_io::BoundAtomicOutcome::Published { .. }
                    ));
                    assert!(
                        String::from_utf8(fs::read(&retained_token).unwrap())
                            .unwrap()
                            .contains("new-synthetic-secret")
                    );
                    assert!(!format!("{publication:?}").contains("new-synthetic-secret"));
                } else {
                    let error = result.unwrap_err();
                    assert!(!format!("{error:?} {error}").contains("new-synthetic-secret"));
                    assert!(
                        String::from_utf8(fs::read(&retained_token).unwrap())
                            .unwrap()
                            .contains("original-token")
                    );
                }
                fs::remove_dir_all(retained).unwrap();
            }
        }
    }

    #[cfg(all(unix, feature = "test-hooks"))]
    #[test]
    fn bound_token_native_uncertainty_and_late_cancel_remain_publications() {
        use solstone_core_journal_io::{
            BoundPublicationPrimitive as Primitive, run_with_bound_publication_barrier,
            run_with_bound_publication_fault,
        };
        let journal = TempJournal::new();
        let root = Arc::new(JournalRoot::open(&journal.0).unwrap());
        {
            let primitive = Primitive::ParentSync;
            let (result, consumed) = run_with_bound_publication_fault(primitive, 1, 5, || {
                save_service_token_at_root_unlocked(&root, "uncertain-secret", &|| Ok(()))
            });
            assert!(consumed);
            let publication = result.unwrap();
            assert!(!publication.confirmed());
            assert!(
                String::from_utf8(fs::read(journal.0.join("link/tokens/account.json")).unwrap())
                    .unwrap()
                    .contains("uncertain-secret")
            );
            assert!(!format!("{publication:?}").contains("uncertain-secret"));
        }
        let published_path = journal.0.join("link/tokens/account.json");
        let (result, fired) = run_with_bound_publication_barrier(
            Primitive::ParentSync,
            1,
            move || fs::remove_file(&published_path).unwrap(),
            || save_service_token_at_root_unlocked(&root, "observation-secret", &|| Ok(())),
        );
        assert!(fired);
        let publication = result.unwrap();
        assert!(!publication.confirmed());
        assert!(matches!(
            publication.native(),
            solstone_core_journal_io::BoundAtomicOutcome::PublishedObservationUncertain { .. }
        ));
        assert!(publication.confirmation_refusal.is_some());
        assert!(!format!("{publication:?}").contains("observation-secret"));
        let active = std::rc::Rc::new(std::cell::Cell::new(true));
        let cancelled = active.clone();
        let (result, fired) = run_with_bound_publication_barrier(
            Primitive::AuthorizedRename,
            1,
            move || cancelled.set(false),
            || {
                save_service_token_at_root_unlocked(&root, "late-secret", &|| {
                    if active.get() {
                        Ok(())
                    } else {
                        Err("cancelled".to_owned())
                    }
                })
            },
        );
        assert!(fired);
        let publication = result.unwrap();
        assert!(!publication.confirmed());
        assert!(publication.confirmation_refusal.is_some());
        let before = fs::read(journal.0.join("link/tokens/account.json")).unwrap();
        assert!(
            save_service_token_at_root_unlocked(&root, "withheld", &|| Err("cancelled".to_owned()))
                .is_err()
        );
        assert_eq!(
            fs::read(journal.0.join("link/tokens/account.json")).unwrap(),
            before
        );
    }

    #[cfg(all(unix, feature = "test-hooks"))]
    #[test]
    fn enable_preserves_posture_when_confirmation_or_the_later_token_refuses() {
        use solstone_core_journal_io::{
            BoundPublicationPrimitive, run_with_bound_publication_fault,
        };
        let journal = TempJournal::new();
        let identity = load_or_create_service_identity(&journal.0).unwrap();
        let ca = load_service_identity_ca(&journal.0).unwrap();
        let root = Arc::new(JournalRoot::open(&journal.0).unwrap());
        let enrollments = std::cell::Cell::new(0);
        let enroll = |_: &ServiceIdentity, _: &str| {
            enrollments.set(enrollments.get() + 1);
            Ok("aggregate-secret".to_owned())
        };
        let (result, consumed) =
            run_with_bound_publication_fault(BoundPublicationPrimitive::ParentSync, 1, 5, || {
                enable_spl_at_root_with(&root, &identity, &ca.public_key_spki_pem(), enroll, || {
                    true
                })
            });
        assert!(consumed);
        let publication = result.unwrap();
        assert!(matches!(
            publication.posture,
            BoundConfigOutcome::Published(_)
        ));
        assert!(!publication.confirmed());
        assert!(publication.token.is_none());
        assert!(!journal.0.join("link/tokens").exists());
        assert_eq!(enrollments.get(), 1);
        assert!(!format!("{publication:?}").contains("aggregate-secret"));

        disable_spl(&journal.0).unwrap();
        fs::write(journal.0.join("link/tokens"), b"blocked").unwrap();
        let error =
            enable_spl_at_root_with(&root, &identity, &ca.public_key_spki_pem(), enroll, || true)
                .unwrap_err();
        let EnableSplError::Token(ref failure) = error else {
            panic!("token must refuse after posture publication");
        };
        assert!(matches!(failure.posture, BoundConfigOutcome::Published(_)));
        assert!(config_confirmed(&failure.posture));
        assert_eq!(enrollments.get(), 2);
        assert_eq!(fs::read(journal.0.join("link/tokens")).unwrap(), b"blocked");
        assert!(!format!("{error:?} {error}").contains("aggregate-secret"));
        let config: Value =
            serde_json::from_slice(&fs::read(journal.0.join("config/journal.json")).unwrap())
                .unwrap();
        assert_eq!(config["link"]["posture"], "spl");
        let before = fs::read(journal.0.join("config/journal.json")).unwrap();
        let error =
            enable_spl_at_root_with(&root, &identity, &ca.public_key_spki_pem(), enroll, || true)
                .unwrap_err();
        let EnableSplError::Token(failure) = error else {
            panic!("token remains refused");
        };
        assert!(matches!(failure.posture, BoundConfigOutcome::Unchanged));
        assert_eq!(
            fs::read(journal.0.join("config/journal.json")).unwrap(),
            before
        );
        assert_eq!(enrollments.get(), 3);
    }

    #[test]
    fn disable_spl_deletes_token_clears_pending_handles_corrupt_tokens_and_preserves_ca() {
        let journal = TempJournal::new();
        let identity = load_or_create_service_identity(&journal.0).unwrap();
        let root = Arc::new(JournalRoot::open(&journal.0).unwrap());

        // Seed authorized_clients.json + devices.json + local_network setting alongside SPL.
        fs::write(
            journal.0.join("link/authorized_clients.json"),
            b"[{\"fingerprint\":\"sha256:abc\"}]",
        )
        .unwrap();
        fs::write(journal.0.join("link/devices.json"), b"{}").unwrap();
        let ca_before = fs::read(journal.0.join("link/ca/cert.pem")).unwrap();

        let generation =
            begin_pending_enable_at_root(&root, 1_700_000_000, None, None, false, || true).unwrap();
        assert_eq!(generation, 1);
        let outcome =
            commit_free_enable_at_root(&root, Some(generation), "free-cred-token", || true)
                .unwrap();
        assert!(matches!(outcome, CommitFreeEnableOutcome::Committed(p) if p.confirmed()));
        assert!(journal.0.join("link/tokens/account.json").exists());

        // Turn off: deletes account.json, clears posture, bumps intent_generation, preserves CA & clients.
        let disabled = disable_spl(&journal.0).unwrap();
        assert!(disabled.was_enabled);
        assert!(!journal.0.join("link/tokens/account.json").exists());
        let intent = read_link_intent(&journal.0);
        assert!(!intent.posture_spl);
        assert!(intent.pending_enable.is_none());
        assert_eq!(intent.intent_generation, 3);
        assert_eq!(
            fs::read(journal.0.join("link/ca/cert.pem")).unwrap(),
            ca_before
        );
        assert!(journal.0.join("link/authorized_clients.json").exists());
        assert!(journal.0.join("link/devices.json").exists());
        assert!(!identity.instance_id.is_empty());

        // No-op disable preserves config/journal.json bytes/inode on unix.
        #[cfg(unix)]
        let inode_before = {
            use std::os::unix::fs::MetadataExt;
            fs::metadata(journal.0.join("config/journal.json"))
                .unwrap()
                .ino()
        };
        let second = disable_spl(&journal.0).unwrap();
        assert!(!second.was_enabled);
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let inode_after = fs::metadata(journal.0.join("config/journal.json"))
                .unwrap()
                .ino();
            assert_eq!(inode_before, inode_after);
        }

        // Corrupt non-directory link/tokens file must not block disable_spl escape.
        let _ = fs::remove_dir_all(journal.0.join("link/tokens"));
        fs::write(journal.0.join("link/tokens"), b"not-a-directory").unwrap();
        let escaped = disable_spl(&journal.0).unwrap();
        assert!(!escaped.was_enabled);
    }

    #[test]
    fn pending_enable_generation_fencing_cancel_and_lapsed_reenable() {
        let journal = TempJournal::new();
        let root = Arc::new(JournalRoot::open(&journal.0).unwrap());

        // Cancelled operation cannot persist pending_enable even if it races cancel.
        assert!(matches!(
            begin_pending_enable_at_root(&root, 1_700_000_000, None, None, false, || false),
            Err(PendingEnableError::Interrupted)
        ));
        assert!(read_link_intent(&journal.0).pending_enable.is_none());

        // Start pending enable -> generation 1.
        let gen1 = begin_pending_enable_at_root(
            &root,
            1_700_000_000,
            Some("services_unreachable"),
            Some(1_700_000_060),
            false,
            || true,
        )
        .unwrap();
        assert_eq!(gen1, 1);
        assert!(
            update_pending_enable_at_root(
                &root,
                gen1,
                Some("enrollments_paused"),
                Some(1_700_000_300),
            )
            .unwrap()
        );
        let intent = read_link_intent(&journal.0);
        assert_eq!(
            intent
                .pending_enable
                .as_ref()
                .and_then(|p| p.reason_code.as_deref()),
            Some("enrollments_paused")
        );

        // Cancel bumps generation -> 2 and clears pending_enable.
        let cancel = cancel_pending_enable(&journal.0).unwrap();
        assert!(cancel.cancelled);
        let intent_after = read_link_intent(&journal.0);
        assert!(intent_after.pending_enable.is_none());
        assert_eq!(intent_after.intent_generation, 2);

        // Late-arriving update or commit with stale gen1 is fenced out.
        assert!(
            !update_pending_enable_at_root(&root, gen1, Some("services_unreachable"), None)
                .unwrap()
        );
        let late =
            commit_free_enable_at_root(&root, Some(gen1), "late-token-must-not-land", || true)
                .unwrap();
        assert!(matches!(late, CommitFreeEnableOutcome::Cancelled));
        assert!(!journal.0.join("link/tokens/account.json").exists());
        assert!(!read_link_intent(&journal.0).posture_spl);

        // Lapsed legacy home (`posture: "spl"` with stale token) re-enables cleanly when allowed.
        fs::write(
            journal.0.join("config/journal.json"),
            b"{\"setup\":{\"completed_at\":1},\"link\":{\"posture\":\"spl\"}}\n",
        )
        .unwrap();
        save_service_token(&journal.0, "stale-lapsed-token").unwrap();
        assert!(matches!(
            begin_pending_enable_at_root(&root, 1_700_000_100, None, None, false, || true),
            Err(PendingEnableError::AlreadyEnabled)
        ));
        let lapsed_gen =
            begin_pending_enable_at_root(&root, 1_700_000_100, None, None, true, || true).unwrap();
        assert!(!read_link_intent(&journal.0).posture_spl);
        assert!(!journal.0.join("link/tokens/account.json").exists());
        let committed =
            commit_free_enable_at_root(&root, Some(lapsed_gen), "fresh-free-cred", || true)
                .unwrap();
        assert!(matches!(committed, CommitFreeEnableOutcome::Committed(p) if p.confirmed()));
        assert!(read_link_intent(&journal.0).posture_spl);
        assert!(matches!(
            cancel_pending_enable(&journal.0),
            Err(CancelPendingError::AlreadyEnabled)
        ));
    }
}
