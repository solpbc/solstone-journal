// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Restoring from a backup during setup: find the backups at a destination,
//! choose one, and restore it on the recorded path, so that a stop or a failed
//! check stays at setup with its retry.

use std::cell::Cell;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::response::Response;
use serde_json::{Map, Value, json};
use solstone_core_backup::{Destination, HostedBinding};
use solstone_core_backup_runtime::BackupServices;
use solstone_core_backup_runtime::restore::{
    JournalBackup, MobileRestoreIdentity, MobileSelection, RESTORE_REASON_SNAPSHOT_CATALOG_INVALID,
    RESTORE_REASON_SNAPSHOT_SELECTION_AMBIGUOUS, RestoreStop, list_journal_backups,
};
use solstone_core_backup_runtime::restore_sweep::{abandon_init_restore, mark_init_restore};
use solstone_core_journal_io::whole_journal_restore::without_journal_path;

use crate::first_restore::PausedRestore;
use crate::{BackupWebDeps, RestoreRefusal, response, validation};

/// What encrypted backup needs to continue once the owner has chosen.
pub(crate) struct HostedChoice {
    pub binding: HostedBinding,
    pub recovery_key: String,
    pub backups: Vec<JournalBackup>,
}

pub(crate) type SharedHostedChoice = Arc<Mutex<Option<HostedChoice>>>;

/// Drains admitted work before the restore writes.
pub type Drain = Box<dyn FnMut() -> Result<Box<dyn PausedRestore>, String> + Send>;

/// One `/init/api/restore/<op>` request. `drain` is only used by `start` and
/// `hosted/choose`.
pub async fn api(deps: BackupWebDeps, op: String, body: Bytes, drain: Drain) -> Response {
    match op.as_str() {
        "find" => blocking(deps, move |deps| find(deps, &body)).await,
        "start" => blocking(deps, move |deps| start(deps, &body, drain)).await,
        "abandon" => blocking(deps, abandon).await,
        "status" => crate::status_response(&deps),
        "hosted/prepare" => {
            if !cfg!(target_os = "ios")
                && crate::hosted_transfer::recorded_source(&deps.journal_root).is_none()
                && let Err(error) = mark_init_restore(&deps.journal_root)
            {
                return failed(&without_journal_path(
                    &error.to_string(),
                    &deps.journal_root,
                ));
            }
            crate::restore_hosted_prepare_route(deps).await
        }
        "hosted/key" => crate::restore_hosted_key_route(deps, body).await,
        "hosted/arm" => crate::restore_hosted_arm_route(deps, body).await,
        "hosted/activate" => crate::restore_hosted_activate_route(deps, body).await,
        "hosted/cancel" => crate::restore_hosted_cancel_route(deps, body).await,
        "hosted/backups" => hosted_backups(&deps),
        "hosted/choose" => blocking(deps, move |deps| choose(deps, &body, drain)).await,
        _ => response::error(
            axum::http::StatusCode::NOT_FOUND,
            "that action isn't available.",
            "invalid_operation_for_state",
            "",
        ),
    }
}

async fn blocking(
    deps: BackupWebDeps,
    work: impl FnOnce(&BackupWebDeps) -> Response + Send + 'static,
) -> Response {
    match tokio::task::spawn_blocking(move || work(&deps)).await {
        Ok(response) => response,
        Err(error) => failed(&error.to_string()),
    }
}

fn failed(detail: &str) -> Response {
    let refusal = RestoreRefusal {
        error_text: Some(detail.to_owned()),
        ..RestoreRefusal::from("restore_failed")
    };
    response::restore_refused(refusal, detail)
}

fn refused(reason: &str, detail: &str) -> Response {
    response::error(
        axum::http::StatusCode::CONFLICT,
        "the restore didn't complete",
        reason,
        detail,
    )
}

fn own_storage(body: &Bytes) -> Result<(Map<String, Value>, String), Response> {
    let payload = validation::object(body, response::missing)?;
    let key = validation::required_string(&payload, "recovery_key")?;
    validation::destination(&payload)?;
    Ok((payload, key))
}

/// The backups to choose from. A lock this removes is remembered for the restore
/// that follows.
pub(crate) fn search(
    deps: &BackupWebDeps,
    services: &BackupServices<'_>,
    destination: &Destination,
    key: &str,
    read_only: bool,
) -> Result<Vec<JournalBackup>, RestoreStop> {
    let cleared = Cell::new(false);
    let found = list_journal_backups(services, destination, key, read_only, &cleared);
    if cleared.get() {
        deps.init_lock_cleared.store(true, Ordering::Release);
    }
    found
}

fn find(deps: &BackupWebDeps, body: &Bytes) -> Response {
    let (payload, key) = match own_storage(body) {
        Ok(parsed) => parsed,
        Err(error) => return error,
    };
    let destination: Destination = crate::destination_from_payload(&payload);
    let tools = match crate::resolve_tools(deps) {
        Ok(tools) => tools,
        Err(error) => {
            let detail = error.detail().to_owned();
            return response::restore_refused(error.into(), &detail);
        }
    };
    let services = crate::services(deps, deps.runner.as_ref(), &tools);
    match search(deps, &services, &destination, &key, false) {
        Ok(backups) => response::success(json!({ "backups": backups })),
        Err(stop) => response::restore_refused(stop.into(), ""),
    }
}

fn selection(payload: &Map<String, Value>) -> Result<MobileSelection, Response> {
    Ok(MobileSelection {
        snapshot_id: validation::required_string(payload, "snapshot_id")?,
        subtree: validation::required_string(payload, "subtree")?,
    })
}

fn outcome(result: Result<(), RestoreRefusal>) -> Response {
    match result {
        Ok(()) => response::success(json!({ "accepted": true })),
        Err(refusal) => response::restore_refused(refusal, ""),
    }
}

fn start(deps: &BackupWebDeps, body: &Bytes, mut drain: Drain) -> Response {
    let (payload, key) = match own_storage(body) {
        Ok(parsed) => parsed,
        Err(error) => return error,
    };
    let chosen = match selection(&payload) {
        Ok(chosen) => chosen,
        Err(error) => return error,
    };
    if let Err(error) = mark_init_restore(&deps.journal_root) {
        return failed(&without_journal_path(
            &error.to_string(),
            &deps.journal_root,
        ));
    }
    outcome(crate::run_recorded(
        deps,
        crate::destination_from_payload(&payload),
        key,
        MobileRestoreIdentity::Byo,
        chosen,
        None,
        &mut drain,
        |terminal, _| terminal,
    ))
}

fn hosted_backups(deps: &BackupWebDeps) -> Response {
    match deps.init_hosted_choice.lock() {
        Ok(choice) => match choice.as_ref() {
            Some(choice) => response::success(json!({ "backups": choice.backups })),
            None => refused("invalid_operation_for_state", ""),
        },
        Err(_) => failed("the choice couldn't be read"),
    }
}

fn choose(deps: &BackupWebDeps, body: &Bytes, mut drain: Drain) -> Response {
    let payload = match validation::object(body, response::missing) {
        Ok(payload) => payload,
        Err(error) => return error,
    };
    let snapshot_id = match validation::required_string(&payload, "snapshot_id") {
        Ok(id) => id,
        Err(error) => return error,
    };
    let (held, subtree) = match deps.init_hosted_choice.lock() {
        Ok(mut choice) => {
            let Some(held) = choice.as_ref() else {
                return refused("invalid_operation_for_state", "");
            };
            let mut matches = held
                .backups
                .iter()
                .filter(|backup| backup.id == snapshot_id);
            let Some(first) = matches.next() else {
                return refused(RESTORE_REASON_SNAPSHOT_CATALOG_INVALID, "");
            };
            if matches.next().is_some() {
                return refused(RESTORE_REASON_SNAPSHOT_SELECTION_AMBIGUOUS, "");
            }
            if validation::require_portal_origin(&held.binding.broker_endpoint, &deps.portal_base)
                .is_err()
            {
                return refused("restore_source_mismatch", "");
            }
            let subtree = first.subtree.clone();
            let Some(held) = choice.take() else {
                return refused("invalid_operation_for_state", "");
            };
            (held, subtree)
        }
        Err(_) => return failed("the choice couldn't be read"),
    };
    let credentials = match crate::fetch_hosted_credentials(
        deps.http.as_ref(),
        &held.binding,
        if held.binding.is_restore_grant() {
            "restore"
        } else {
            "maintenance"
        },
        deps.version,
    ) {
        Ok(credentials) => credentials,
        Err(error) => {
            return response::restore_refused(crate::kept(deps, error.into()), "");
        }
    };
    let destination = crate::operated_destination(&held.binding, &credentials);
    let binding = held.binding;
    outcome(crate::run_recorded(
        deps,
        destination,
        held.recovery_key,
        MobileRestoreIdentity::Hosted {
            account_id: binding.account_id.clone(),
            instance_id: binding.instance_id.clone(),
            bucket: binding.bucket.clone(),
            prefix: binding.prefix.clone(),
        },
        MobileSelection {
            snapshot_id,
            subtree,
        },
        binding.is_restore_grant().then_some(&binding),
        &mut drain,
        |terminal, root| crate::first_restore::finish_hosted_mode(deps, root, terminal),
    ))
}

fn abandon(deps: &BackupWebDeps) -> Response {
    if let Ok(mut choice) = deps.init_hosted_choice.lock() {
        *choice = None;
    }
    match abandon_init_restore(&deps.journal_root) {
        Ok(()) => {
            if let Ok(root) = deps.retained_root()
                && matches!(crate::hosted_transfer::pending(root.clone()), Ok(Some(_)))
                && let Err(reason) = crate::hosted_transfer::forget(&root)
            {
                return failed(&reason);
            }
            response::success(json!({ "abandoned": true }))
        }
        Err(error) => failed(&without_journal_path(
            &error.to_string(),
            &deps.journal_root,
        )),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use solstone_core_backup_runtime::hosted_runtime::{
        HttpError, HttpRequest, HttpResponse, HttpTransport,
    };

    use super::*;

    #[derive(Default)]
    struct CountingFailingHttp {
        calls: AtomicUsize,
    }

    impl HttpTransport for CountingFailingHttp {
        fn execute(&self, _request: &HttpRequest) -> Result<HttpResponse, HttpError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Err(HttpError::Other)
        }
    }

    fn backup(id: &str, time: &str, subtree: &str) -> JournalBackup {
        JournalBackup {
            id: id.to_owned(),
            time: time.to_owned(),
            subtree: subtree.to_owned(),
        }
    }

    fn deps_with_choice(
        broker_endpoint: &str,
        portal_base: &str,
        backups: Vec<JournalBackup>,
    ) -> (BackupWebDeps, Arc<CountingFailingHttp>) {
        let http = Arc::new(CountingFailingHttp::default());
        let mut deps = BackupWebDeps::new(PathBuf::from("unused-init-restore-unit"));
        deps.portal_base = portal_base.to_owned();
        deps.http = http.clone();
        let mut binding = crate::test_support::hosted_binding();
        binding.broker_endpoint = broker_endpoint.to_owned();
        *deps.init_hosted_choice.lock().expect("lock") = Some(HostedChoice {
            binding,
            recovery_key: crate::test_support::RECOVERY_KEY.to_owned(),
            backups,
        });
        (deps, http)
    }

    fn counting_drain(counter: &Arc<AtomicUsize>) -> Drain {
        let counter = counter.clone();
        Box::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            Err("unexpected drain".to_owned())
        })
    }

    async fn read_json(response: Response) -> (u16, Value) {
        let status = response.status().as_u16();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, serde_json::from_slice(&bytes).expect("json"))
    }

    #[tokio::test]
    async fn choose_preserves_held_choice_on_missing_duplicate_and_origin_refusals() {
        let catalog = vec![
            backup("snap-dup", "2026-12-05T03:00:00Z", "/a"),
            backup("snap-unique", "2026-12-05T02:00:00Z", "/u"),
            backup("snap-dup", "2026-12-05T01:00:00Z", "/b"),
            backup("snap-same", "2026-12-04T02:00:00Z", "/same"),
            backup("snap-same", "2026-12-04T01:00:00Z", "/same"),
        ];
        let (deps, http) = deps_with_choice(
            "https://services.example",
            "https://services.example",
            catalog,
        );
        let drains = Arc::new(AtomicUsize::new(0));

        // Missing snapshot_id -> 409 snapshot_catalog_invalid, choice preserved.
        let (status, body) = read_json(choose(
            &deps,
            &Bytes::from_static(br#"{"snapshot_id":"snap-missing"}"#),
            counting_drain(&drains),
        ))
        .await;
        assert_eq!(status, 409);
        assert_eq!(body["reason_code"], "snapshot_catalog_invalid");
        assert_eq!(http.calls.load(Ordering::SeqCst), 0);
        assert_eq!(drains.load(Ordering::SeqCst), 0);
        let (b_status, b_body) = read_json(hosted_backups(&deps)).await;
        assert_eq!(b_status, 200);
        assert_eq!(b_body["backups"].as_array().expect("array").len(), 5);

        // Non-adjacent duplicate snapshot_id (distinct subtrees) -> 409 snapshot_selection_ambiguous.
        let (status, body) = read_json(choose(
            &deps,
            &Bytes::from_static(br#"{"snapshot_id":"snap-dup"}"#),
            counting_drain(&drains),
        ))
        .await;
        assert_eq!(status, 409);
        assert_eq!(body["reason_code"], "snapshot_selection_ambiguous");
        assert_eq!(http.calls.load(Ordering::SeqCst), 0);
        assert_eq!(drains.load(Ordering::SeqCst), 0);
        assert_eq!(read_json(hosted_backups(&deps)).await.0, 200);

        // Duplicate snapshot_id with identical subtrees -> 409 snapshot_selection_ambiguous.
        let (status, body) = read_json(choose(
            &deps,
            &Bytes::from_static(br#"{"snapshot_id":"snap-same"}"#),
            counting_drain(&drains),
        ))
        .await;
        assert_eq!(status, 409);
        assert_eq!(body["reason_code"], "snapshot_selection_ambiguous");
        assert_eq!(http.calls.load(Ordering::SeqCst), 0);
        assert_eq!(drains.load(Ordering::SeqCst), 0);
        assert_eq!(read_json(hosted_backups(&deps)).await.0, 200);

        // Negative twin: once validation passes and credential fetch runs (and fails),
        // init_hosted_choice IS consumed and cannot be reused.
        let (status, _body) = read_json(choose(
            &deps,
            &Bytes::from_static(br#"{"snapshot_id":"snap-unique"}"#),
            counting_drain(&drains),
        ))
        .await;
        assert_eq!(status, 409);
        assert_eq!(http.calls.load(Ordering::SeqCst), 1);
        assert_eq!(drains.load(Ordering::SeqCst), 0);
        let (b_status, b_body) = read_json(hosted_backups(&deps)).await;
        assert_eq!(b_status, 409);
        assert_eq!(b_body["reason_code"], "invalid_operation_for_state");
        let (retry_status, retry_body) = read_json(choose(
            &deps,
            &Bytes::from_static(br#"{"snapshot_id":"snap-unique"}"#),
            counting_drain(&drains),
        ))
        .await;
        assert_eq!(retry_status, 409);
        assert_eq!(retry_body["reason_code"], "invalid_operation_for_state");
        assert_eq!(http.calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn choose_checks_snapshot_precedence_before_portal_origin_and_keeps_choice() {
        let catalog = vec![
            backup("snap-dup", "2026-12-05T03:00:00Z", "/a"),
            backup("snap-unique", "2026-12-05T02:00:00Z", "/u"),
            backup("snap-dup", "2026-12-05T01:00:00Z", "/b"),
        ];
        let (deps, http) = deps_with_choice(
            "https://untrusted.example",
            "https://services.example",
            catalog,
        );
        let drains = Arc::new(AtomicUsize::new(0));

        // Precedence: missing beats portal mismatch.
        let (status, body) = read_json(choose(
            &deps,
            &Bytes::from_static(br#"{"snapshot_id":"snap-missing"}"#),
            counting_drain(&drains),
        ))
        .await;
        assert_eq!(status, 409);
        assert_eq!(body["reason_code"], "snapshot_catalog_invalid");

        // Precedence: duplicate beats portal mismatch.
        let (status, body) = read_json(choose(
            &deps,
            &Bytes::from_static(br#"{"snapshot_id":"snap-dup"}"#),
            counting_drain(&drains),
        ))
        .await;
        assert_eq!(status, 409);
        assert_eq!(body["reason_code"], "snapshot_selection_ambiguous");

        // Unique ID with mismatched origin -> 409 restore_source_mismatch, kept for repeated calls.
        for _ in 0..2 {
            let (status, body) = read_json(choose(
                &deps,
                &Bytes::from_static(br#"{"snapshot_id":"snap-unique"}"#),
                counting_drain(&drains),
            ))
            .await;
            assert_eq!(status, 409);
            assert_eq!(body["reason_code"], "restore_source_mismatch");
        }
        assert_eq!(read_json(hosted_backups(&deps)).await.0, 200);
        assert_eq!(http.calls.load(Ordering::SeqCst), 0);
        assert_eq!(drains.load(Ordering::SeqCst), 0);
    }
}
