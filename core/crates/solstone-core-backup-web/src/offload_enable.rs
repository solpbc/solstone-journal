// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Commit offload preferences through the originally admitted config parent.

use std::{path::Path, sync::Arc};

use axum::{http::StatusCode, response::Response};
use serde_json::{Map, Value, json};
use solstone_core_backup::{BackupError, settings_error};
use solstone_core_backup_runtime::supervisor;
use solstone_core_journal_config::read_journal_config_in_directory;
use solstone_core_journal_config_write::{
    BoundConfigOutcome, BoundConfigRefusal, JournalConfigMutation, LockOptions,
    MAX_BOUND_CONFIG_BYTES, conditional_update_journal_config_in_directory_checked,
    mutate_journal_config_at_root_checked,
};
use solstone_core_journal_io::{JournalRoot, media::MediaDirectory, whole_journal_restore};

use crate::{AdmitWrite, BackupWebDeps, admit_write, config, keys, measurement, response};

const UNREAD: &str = "the settings file wasn't read";
const NO_CHECK: &str = "the first check of the backup couldn't be started";
pub(crate) const NO_STATE: &str = "the state of your older originals wasn't read";

/// Never the path, which the refusal can carry.
fn unsaved(refusal: &BoundConfigRefusal) -> String {
    match refusal {
        BoundConfigRefusal::Write(error) => {
            format!("the settings file wasn't saved: {}", error.source.kind())
        }
        refusal => format!("the settings file wasn't saved: {refusal}"),
    }
}

/// What the journal can't tell about a change that was written.
fn unconfirmed(outcome: &BoundConfigOutcome) -> String {
    let doubt = match outcome {
        BoundConfigOutcome::Unchanged => None,
        BoundConfigOutcome::Published(published) => published
            .durability_uncertainty
            .as_ref()
            .or(published.observation_uncertainty.as_ref()),
    };
    let said = "the settings file was written but couldn't be confirmed";
    doubt.map_or_else(
        || said.to_owned(),
        |error| format!("{said}: {}", error.kind()),
    )
}

struct EnableSnapshot {
    root: Arc<JournalRoot>,
    directory: Arc<MediaDirectory>,
    sha256: String,
    backup: Map<String, Value>,
}

impl EnableSnapshot {
    fn read(root: Arc<JournalRoot>) -> Result<Self, String> {
        let directory = MediaDirectory::open(Arc::clone(&root), Path::new("config"))
            .map_err(|error| format!("{UNREAD}: {}", error.kind()))?;
        let read = read_journal_config_in_directory(&directory, MAX_BOUND_CONFIG_BYTES)
            .map_err(|error| settings_error(&BackupError::ConfigLoad(error)))?;
        let (Some(sha256), Some(settings)) = (read.sha256, read.config) else {
            return Err(UNREAD.to_owned());
        };
        let backup = config::backup_from_map(&settings).map_err(|_| UNREAD.to_owned())?;
        Ok(Self {
            root,
            directory,
            sha256,
            backup,
        })
    }

    fn commit(
        &self,
        defaults: &Value,
        checkpoint: &dyn Fn() -> Result<(), String>,
    ) -> Result<BoundConfigOutcome, BoundConfigRefusal> {
        conditional_update_journal_config_in_directory_checked(
            &self.root,
            &self.directory,
            &self.sha256,
            |config| {
                let mut config = config.clone();
                let backup = config.get_mut("backup")?.as_object_mut()?;
                let old = backup.get("offload").and_then(Value::as_object);
                let preference = |name: &str| {
                    old.and_then(|old| old.get(name))
                        .filter(|value| !value.is_null())
                        .cloned()
                        .unwrap_or_else(|| defaults["suggested_defaults"][name].clone())
                };
                let offload = json!({
                    "enabled": true,
                    "budget_bytes": preference("budget_bytes"),
                    "floor_bytes": preference("floor_bytes"),
                });
                if backup.get("offload") == Some(&offload) {
                    return None;
                }
                backup.insert("offload".into(), offload);
                Some(config)
            },
            LockOptions::default(),
            checkpoint,
        )
    }
}

fn publication(outcome: &BoundConfigOutcome) -> Value {
    match outcome {
        BoundConfigOutcome::Unchanged => json!({"state":"unchanged","confirmed":true}),
        BoundConfigOutcome::Published(p) => json!({
            "state":"published",
            "confirmed":p.durability_uncertainty.is_none()
                && p.observation_uncertainty.is_none() && p.confirmation_refusal.is_none(),
            "durability_uncertain":p.durability_uncertainty.is_some(),
            "observation_uncertain":p.observation_uncertainty.is_some(),
            "confirmation_refused":p.confirmation_refusal.is_some(),
        }),
    }
}

fn partial(reason: &str, said: &str, publication: Value, verification: Value) -> Response {
    response::payload(
        StatusCode::SERVICE_UNAVAILABLE,
        json!({
            "error": "journal.window.backup.response.offload.change.partial",
            "reason_code": reason,
            "error_text": said,
            "configuration_publication": publication,
            "verification_request": verification,
        }),
    )
}

pub(crate) fn admit(
    deps: BackupWebDeps,
) -> Result<impl FnOnce() -> Response + Send + 'static, Response> {
    admit_with(deps, enable)
}

pub(crate) enum PreferenceChange {
    Limits { budget: i64, floor: i64 },
    Disable,
}

pub(crate) fn admit_preferences(
    deps: BackupWebDeps,
    change: PreferenceChange,
) -> Result<impl FnOnce() -> Response + Send + 'static, Response> {
    admit_with(deps, move |deps, root, guard, target_use| {
        update_preferences(deps, root, guard, target_use, change)
    })
}

fn admit_with(
    deps: BackupWebDeps,
    work: impl FnOnce(
        BackupWebDeps,
        Arc<JournalRoot>,
        crate::WriteGuard,
        whole_journal_restore::TargetUse,
    ) -> Response
    + Send
    + 'static,
) -> Result<impl FnOnce() -> Response + Send + 'static, Response> {
    let guard = admit_write(&deps.operations, AdmitWrite::DuringOperation)?;
    let root = deps
        .retained_root()
        .map_err(|_| crate::invalid_operation_response())?;
    let target_use = whole_journal_restore::begin_target_use_bound(Arc::clone(&root))
        .map_err(|_| crate::invalid_operation_response())?;
    // Admission belongs to the queued frame before the blocking executor can
    // delay it or the HTTP caller can disappear.
    Ok(move || work(deps, root, guard, target_use))
}

fn checkpoint(deps: &BackupWebDeps, root: &JournalRoot) -> Result<(), String> {
    if deps.operations.is_stopping()
        || whole_journal_restore::whole_journal_restore_blocks(root.canonical_path())
    {
        return Err("backup owner unavailable".into());
    }
    root.revalidate_canonical_binding()
        .map_err(|_| "backup root changed".into())
}

fn enable(
    deps: BackupWebDeps,
    root: Arc<JournalRoot>,
    guard: crate::WriteGuard,
    _target_use: whole_journal_restore::TargetUse,
) -> Response {
    let checkpoint = || checkpoint(&deps, &root);
    if checkpoint().is_err() {
        return crate::invalid_operation_response();
    }
    let snapshot = match EnableSnapshot::read(Arc::clone(&root)) {
        Ok(snapshot) => snapshot,
        Err(said) => return crate::internal_error(said),
    };
    if snapshot.backup.get("enabled") != Some(&Value::Bool(true)) {
        return response::error(
            StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.backup.is.disabled",
            ),
        );
    }
    // Turning offload on starts a verification and offload runs; a paused
    // backup admits neither, so the owner resumes first.
    if crate::pause::paused(&snapshot.backup) {
        return crate::pause::paused_response();
    }
    if snapshot.backup.get("confirmed_recovery_key") != Some(&Value::Bool(true)) {
        return response::error(
            StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on",
            ),
            "backup_not_confirmed",
            "",
        );
    }
    if !matches!(keys::keys(&snapshot.backup), Ok(Some(_))) {
        return response::error(
            StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            "invalid_operation_for_state",
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing",
            ),
        );
    }
    if let Err(reason) = crate::offload_support::check(&deps, &root) {
        return response::error(
            StatusCode::BAD_REQUEST,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.that.action.isn.t.available.in",
            ),
            reason,
            response::Wording::Catalog(
                "journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on",
            ),
        );
    }
    let outcome = match snapshot.commit(&measurement::snapshot(&deps.cache), &checkpoint) {
        Ok(outcome) => outcome,
        Err(refusal) => return crate::internal_error(unsaved(&refusal)),
    };
    let published = publication(&outcome);
    // End the configuration write reservation before the queue can dispatch
    // verification and acquire the ordinary backup maintenance reservation.
    drop(guard);
    measurement::invalidate(&deps.cache);
    if published["confirmed"] != true || checkpoint().is_err() {
        return partial(
            "configuration_unconfirmed",
            &unconfirmed(&outcome),
            published,
            json!({"state":"not_submitted"}),
        );
    }
    let verification = if snapshot.backup["last_verification"]["status"].is_null() {
        match &deps.verification_submitter {
            Some(submit) => match submit() {
                Ok(reference) => json!({"state":"accepted","ref":reference}),
                Err(said) => {
                    let refused = json!({"state":"refused"});
                    return partial("backup_unavailable", said, published, refused);
                }
            },
            None if !cfg!(any(target_os = "ios", target_os = "android")) => {
                if supervisor::request(&deps.journal_root, "backup:verify") {
                    json!({"state":"requested"})
                } else {
                    // Preserve the legacy desktop best-effort request while
                    // reporting refusal independently of the saved setting.
                    json!({"state":"refused"})
                }
            }
            None => {
                let refused = json!({"state":"refused"});
                return partial("backup_unavailable", NO_CHECK, published, refused);
            }
        }
    } else {
        json!({"state":"not_needed"})
    };
    if let Err(said) = checkpoint() {
        return partial("backup_unavailable", &said, published, verification);
    }
    let Ok(mut status) = crate::offload_value(&deps) else {
        return partial("backup_unavailable", NO_STATE, published, verification);
    };
    if let Err(said) = checkpoint() {
        return partial("backup_unavailable", &said, published, verification);
    }
    status["configuration_publication"] = published;
    status["verification_request"] = verification;
    response::success(status)
}

fn update_preferences(
    deps: BackupWebDeps,
    root: Arc<JournalRoot>,
    guard: crate::WriteGuard,
    _target_use: whole_journal_restore::TargetUse,
    change: PreferenceChange,
) -> Response {
    // These actions remain available when a backend is unavailable. Read the
    // old preferences only inside the retained config owner's locked mutation.
    let updated = match mutate_journal_config_at_root_checked(
        &root,
        LockOptions::default(),
        &|| checkpoint(&deps, &root),
        |config| {
            let backup = config.entry("backup").or_insert_with(|| json!({}));
            let Some(backup) = backup.as_object_mut() else {
                return JournalConfigMutation {
                    changed: false,
                    value: Err(()),
                };
            };
            let old = backup.get("offload").and_then(Value::as_object);
            let value = match change {
                PreferenceChange::Limits { budget, floor } => json!({
                    "enabled":old.and_then(|v|v.get("enabled")).cloned().unwrap_or(Value::Bool(false)),
                    "budget_bytes":budget,"floor_bytes":floor,
                }),
                PreferenceChange::Disable => json!({
                    "enabled":false,
                    "budget_bytes":old.and_then(|v|v.get("budget_bytes")).cloned().unwrap_or(Value::Null),
                    "floor_bytes":old.and_then(|v|v.get("floor_bytes")).cloned().unwrap_or(Value::Null),
                }),
            };
            let changed = backup.get("offload") != Some(&value);
            backup.insert("offload".into(), value);
            JournalConfigMutation {
                changed,
                value: Ok(()),
            }
        },
    ) {
        Ok(updated) if updated.value.is_ok() => updated,
        Ok(_) => return crate::internal_error(UNREAD),
        Err(refusal) => return crate::internal_error(unsaved(&refusal)),
    };
    let published = publication(&updated.outcome);
    drop(guard);
    measurement::invalidate(&deps.cache);
    let verification = json!({"state":"not_needed"});
    if published["confirmed"] != true || checkpoint(&deps, &root).is_err() {
        let said = unconfirmed(&updated.outcome);
        return partial("configuration_unconfirmed", &said, published, verification);
    }
    let Ok(mut status) = crate::offload_value(&deps) else {
        return partial("backup_unavailable", NO_STATE, published, verification);
    };
    status["configuration_publication"] = published;
    status["verification_request"] = verification;
    response::success(status)
}

#[cfg(all(test, feature = "full-tests"))]
#[path = "offload_enable_tests.rs"]
mod tests;
