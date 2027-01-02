// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde_json::{Map, Value, json};
use std::path::Path;

use solstone_core_backup::{
    BackupState, HostedBinding, LatestTry, WeeklyCheck, backup_answer, check_shown,
    load_hosted_binding, read_setup_in_use, setup_in_use,
};
use solstone_core_backup_runtime::{next_step::next_step, schedule::scheduled};
use solstone_core_offload::status::build_checked_offload_status;

use crate::{
    config,
    last_counted::LastCounted,
    measurement::{self, SharedMeasurementCache},
    operation::{Operation, SharedOperationSlot, Standing},
};

/// How many of the files a restore set aside the page names.
const SET_ASIDE_NAMED: usize = 50;

/// What the last whole restore set aside, while it's still here.
fn set_aside(root: &Path) -> Value {
    match solstone_core_retention::restore_intent::set_aside_here(root) {
        Ok(files) => json!({
            "count": files.len(),
            "files": files.iter().take(SET_ASIDE_NAMED).collect::<Vec<_>>(),
        }),
        Err(error) => {
            log::warn!("what a restore set aside: {error}");
            Value::Null
        }
    }
}

/// Whether a restore of the whole journal left something its owner has to know:
/// files it set aside, or files that didn't come back with nothing to say why.
pub fn restore_left_open(root: &Path) -> bool {
    let untold = solstone_core_backup::get_backup_config(root)
        .is_ok_and(|backup| backup["last_restore"]["files_untold"].is_object());
    untold
        || set_aside(root)["count"]
            .as_u64()
            .is_some_and(|count| count > 0)
}

pub(crate) fn operation_value(root: &Path, operation: Option<&Operation>) -> Value {
    let Some(operation) = operation else {
        return Value::Null;
    };
    let mut value = serde_json::to_value(operation).expect("operation is serializable");
    value["standing"] = json!(operation.standing());
    if let Some(Value::String(url)) = value.get_mut("portal_url") {
        *url = solstone_core_journal_config::portal_url_for_journal(url, root);
    }
    value
}

fn hosted_view(binding: Option<&HostedBinding>, operation: Option<&Operation>) -> Value {
    if operation
        .is_some_and(|operation| operation.kind == "enable_hosted" && operation.phase != "done")
    {
        return json!({"bound": false});
    }

    // Lift bound/bucket/prefix only. status_view has no success/operation and
    // errors when destination is missing.
    match binding {
        Some(binding) => json!({
            "bound": true,
            "bucket": binding.bucket,
            "prefix": binding.prefix,
        }),
        None => json!({"bound": false}),
    }
}

// A worker writes its result to disk before it publishes a terminal phase, so a
// snapshot must observe the operation before it reads the persisted state. Read
// in the other order and a result that lands between the two reads is missed
// while its terminal phase is still reported. The read waits out a brief holder:
// a route that just started a worker or poll thread is racing that thread for the
// slot, and losing the race must not turn its answer into an error.
pub fn status(root: &Path, operations: &SharedOperationSlot) -> Result<Value, String> {
    let operation = crate::operation::current(operations);
    status_with_operation(root, operation.as_ref())
}

fn result_matches_setup(result: &Value, current: Option<&str>) -> Option<bool> {
    let current = current?;
    let stored = result.get("setup_fingerprint")?.as_str()?;
    (stored.len() == 64 && stored.bytes().all(|b| b.is_ascii_hexdigit()))
        .then_some(stored == current)
}

/// The effective schedule. `next_due`, in epoch seconds, is there only when the
/// scheduler can say when the next backup is due. A time that has passed is a
/// run that is outstanding.
fn schedule(root: &Path) -> Value {
    let mut schedule = solstone_core_backup_runtime::effective_backup_schedule(root);
    if schedule["enabled"] == true
        && let Some(due) = solstone_core_system::schedule::read_next_due(
            root.join("config/schedules.json"),
            root.join("health/scheduler.json"),
            "maintenance:backup:run",
            &solstone_core_system::schedule::ScheduleNow::in_zone(
                jiff::Timestamp::now(),
                solstone_core_journal_config::owner_zone(root),
            ),
        )
    {
        schedule["next_due"] = json!(due.div_euclid(1_000));
    }
    schedule
}

pub(crate) fn status_with_operation(
    root: &Path,
    operation: Option<&Operation>,
) -> Result<Value, String> {
    let backup = config::backup(root)?;
    let binding = load_hosted_binding(root);
    let in_use = setup_in_use(&backup, binding.as_ref());
    let answer = backup_answer(&backup, &in_use, jiff::Timestamp::now().as_second());
    let scheduled = scheduled(root);
    let executable = std::env::current_exe().ok();
    let next = next_step(&backup, &answer, scheduled, executable.as_deref());
    let hosted = hosted_view(binding.as_ref(), operation);
    // An adopted backup can still have its former account's link on disk, so
    // the offer goes only once hosted backup is linked and working — and
    // returns right away if an operation's link was just refused.
    let offer_hosted_reconnect = backup["mode"] == "operated"
        && (!(hosted["bound"] == true
            && matches!(answer.latest, LatestTry::Worked | LatestTry::Partial))
            || operation.is_some_and(|op| op.reason_code.as_deref() == Some("binding_invalid")));
    let attempt = &backup["last_backup"];
    // An explicit null is unknown. Older journals used the successful
    // attempt itself as the history record.
    let last_success = attempt.get("last_success").unwrap_or(attempt);
    let success_matches_setup = if last_success["status"] == "ok"
        && last_success["snapshot_id"]
            .as_str()
            .is_some_and(|id| !id.is_empty())
    {
        result_matches_setup(last_success, in_use.fingerprint.as_deref())
    } else {
        None
    };
    let destination = backup.get("destination").and_then(Value::as_object);
    let pending_val = backup.get("pending_key_revocation");
    let revocation_unresolved = pending_val.is_some();
    let revocation_pending = pending_val
        .and_then(solstone_core_backup::PendingKeyRevocation::parse)
        .is_some();
    let question =
        solstone_core_backup::left_behind_question(&backup, binding.as_ref()).filter(|_| {
            backup["enabled"] == true
                || backup.contains_key("bundles_recovery_bound")
                || root.join("bundles/keys.age").symlink_metadata().is_ok()
        });
    let mut status = with_cleanup_admission(json!({
        "recovery_key_left_behind": question.as_ref().map(|q| &q.0),
        "recovery_key_left_behind_where": question.as_ref().map(|q| &q.1),
        "success": true, "enabled": backup.get("enabled").cloned().unwrap_or(Value::Null), "paused_at": solstone_core_backup::backup_paused_at(&backup).map_or(Value::Null, Value::from), "mode": backup.get("mode").cloned().unwrap_or(Value::Null),
        "destination": {"repository": destination.and_then(|d| d.get("repository")).cloned().unwrap_or(Value::Null), "backend": destination.and_then(|d| d.get("backend")).cloned().unwrap_or(Value::Null), "credentials_set": destination.and_then(|d| d.get("credentials")).is_some_and(|value| value.as_object().is_some_and(|value| !value.is_empty()))},
        "daily_key_set": backup.get("daily_key").is_some_and(|value| !value.is_null()), "recovery_key_set": backup.get("recovery_key").is_some_and(|value| !value.is_null()), "recovery_key_confirmed": backup.get("confirmed_recovery_key").and_then(Value::as_bool).unwrap_or(false),
        "recovery_key_revocation_pending": revocation_pending, "recovery_key_revocation_unresolved": revocation_unresolved,
        "retention": backup.get("retention").cloned().unwrap_or(Value::Null), "offload": backup.get("offload").cloned().unwrap_or(Value::Null), "schedule": schedule(root), "checks_scheduled": scheduled.checks,
        "answer": answer.summary, "next": next, "last_backup": attempt, "last_success_current_setup": success_matches_setup,
        "last_prune": backup.get("last_prune").cloned().unwrap_or(Value::Null), "last_offload": backup.get("last_offload").cloned().unwrap_or(Value::Null), "last_verification": check_shown(&backup, in_use.storage.as_deref()), "last_restore": backup.get("last_restore").cloned().unwrap_or(Value::Null), "set_aside": set_aside(root), "hosted": hosted, "offer_hosted_reconnect": offer_hosted_reconnect, "operation": operation_value(root, operation),
    }));
    if let Some(last) = LastCounted::load(root, jiff::Timestamp::now().as_second()) {
        status["media_last_counted"] = json!(last);
    }
    Ok(status)
}

/// Home's small read-only observation: what backup is doing now, then what is
/// recorded. Historical and routine failures are quiet. A lasting failure that
/// can't be tied to a setup is unavailable, never recovery.
pub fn home_backup_observation(deps: &crate::BackupWebDeps) -> Value {
    let quiet = json!({"available": true, "issue": false});
    let unavailable = json!({"available": false});
    let issue = |reason: &str| json!({"available": true, "issue": true, "reason": reason});
    // Operation first, then persisted state: see `status`.
    let operation = crate::operation::current(&deps.operations);
    let Ok(backup) = config::backup(&deps.journal_root) else {
        return unavailable;
    };
    if !backup["enabled"].is_boolean() {
        return unavailable;
    }
    let standing = operation.as_ref().map(|operation| {
        let reason = operation.reason_code.as_deref().unwrap_or(&operation.phase);
        (operation.standing(), reason)
    });
    match standing {
        Some((Standing::Stuck, _)) => return issue("cleanup_pending"),
        Some((Standing::Trouble | Standing::Subscription, reason)) => return issue(reason),
        _ => {}
    }
    let in_use = read_setup_in_use(&deps.journal_root, &backup);
    let answer = backup_answer(&backup, &in_use, jiff::Timestamp::now().as_second());
    let running = matches!(standing, Some((Standing::Running, _)));
    match (answer.state, answer.latest) {
        (BackupState::TakenOver, _) => issue("cleared_superseded"),
        (BackupState::Off | BackupState::Paused, _) => quiet,
        _ if running => quiet,
        (BackupState::CannotTell, _) => unavailable,
        (
            BackupState::NeedsOwner | BackupState::FailingForAWhile,
            LatestTry::Failed { reason, .. },
        ) => issue(reason.unwrap_or("failed")),
        (BackupState::CheckFailed, _) => issue("verification_failed"),
        _ if answer.check == (WeeklyCheck::Unfinished { overdue: true }) => {
            issue("verification_failed")
        }
        _ => quiet,
    }
}

pub fn offload(
    root: &Path,
    cache: &SharedMeasurementCache,
    operations: &SharedOperationSlot,
) -> Result<Value, ()> {
    // Operation first, then persisted state: see `status`.
    let operation = crate::operation::current(operations);
    let mut value = build_checked_offload_status(root).map_err(|_| ())?.value;
    value["enable_supported"] = json!(!cfg!(any(target_os = "ios", target_os = "android")));
    let measured = measurement::snapshot(cache);
    let device = Map::from_iter([
        ("free_bytes".to_owned(), measured["free_bytes"].clone()),
        ("total_bytes".to_owned(), measured["total_bytes"].clone()),
    ]);
    value
        .as_object_mut()
        .ok_or(())?
        .insert("device".to_owned(), Value::Object(device));
    value.as_object_mut().ok_or(())?.insert(
        "suggested_defaults".to_owned(),
        measured["suggested_defaults"].clone(),
    );
    value
        .as_object_mut()
        .ok_or(())?
        .insert("success".to_owned(), Value::Bool(true));
    value.as_object_mut().ok_or(())?.insert(
        "operation".to_owned(),
        operation_value(root, operation.as_ref()),
    );
    Ok(with_cleanup_admission(value))
}

fn with_cleanup_admission(value: Value) -> Value {
    #[cfg(windows)]
    {
        let mut value = value;
        value["cleanup_admission"] = json!(crate::cleanup::readiness());
        value
    }
    #[cfg(not(windows))]
    value
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_a_restore_set_aside_is_counted_and_opens_the_backup_page() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(super::set_aside(root.path())["count"], 0);
        assert!(!super::restore_left_open(root.path()));
        let id = "0123456789abcdef".repeat(2);
        let place = format!("health/offload/20260101.laptop.tmp-offload-{id}.wedged-1770000000-1");
        let folder = root.path().join(&place);
        std::fs::create_dir_all(&folder).unwrap();
        for n in 0..super::SET_ASIDE_NAMED + 1 {
            std::fs::write(folder.join(format!("{n:03}.flac")), b"raw").unwrap();
        }
        let aside = super::set_aside(root.path());
        assert_eq!(aside["count"], super::SET_ASIDE_NAMED + 1);
        assert_eq!(
            aside["files"].as_array().unwrap().len(),
            super::SET_ASIDE_NAMED
        );
        assert_eq!(aside["files"][0], format!("{place}/000.flac"));
        assert!(super::restore_left_open(root.path()));
    }

    #[test]
    fn home_issue_suppresses_active_operation_but_returns_after_each_terminal_phase() {
        use solstone_core_backup::{
            Destination, generate_and_store_keys, record_backup_result, set_destination,
            set_enabled,
        };
        let root = tempfile::tempdir().unwrap();
        set_destination(
            root.path(),
            &Destination {
                repository: "s3:fixture".into(),
                backend: "s3".into(),
                credentials: Map::new(),
            },
        )
        .unwrap();
        generate_and_store_keys(root.path()).unwrap();
        set_enabled(root.path(), true).unwrap();
        let config = solstone_core_backup::get_backup_config(root.path()).unwrap();
        let fingerprint = solstone_core_backup::backup_setup_fingerprint(&config, None).unwrap();
        record_backup_result(
            root.path(),
            "error",
            json!(100),
            Value::Null,
            json!("auth_failed"),
            None,
            Some(&fingerprint),
        )
        .unwrap();
        let deps = crate::BackupWebDeps::new(root.path().into());
        assert_eq!(home_backup_observation(&deps)["issue"], true);
        let begin = crate::operation::begin(&deps.operations, "backup", None, None, None).unwrap();
        assert_eq!(home_backup_observation(&deps)["issue"], false);
        for phase in [
            "cancelling",
            "done",
            "error",
            "degraded",
            "needs_subscription",
            "refused",
        ] {
            deps.operations
                .lock()
                .unwrap()
                .current
                .as_mut()
                .unwrap()
                .view
                .phase = phase.into();
            assert_eq!(
                home_backup_observation(&deps)["issue"],
                crate::operation::is_terminal(phase),
                "phase {phase}"
            );
        }
        let _ = begin;
    }

    #[test]
    fn status_gives_the_next_backup_only_when_the_schedule_can_say() {
        let root = crate::test_support::root("healthy");
        for directory in ["config", "health"] {
            std::fs::create_dir_all(root.path().join(directory)).unwrap();
        }
        let config = root.path().join("config/schedules.json");
        let state = root.path().join("health/scheduler.json");
        let entry = |enabled: bool| {
            json!({"maintenance:backup:run": {
                "cmd": ["journal", "maintenance", "run", "backup:run"],
                "every": "hourly", "enabled": enabled,
            }})
            .to_string()
        };
        let slot = crate::operation::new_slot();
        let read = || super::status(root.path(), &slot).unwrap()["schedule"].clone();
        let now = jiff::Timestamp::now().as_second();

        assert_eq!(read(), json!({"enabled": false, "every": null}));
        std::fs::write(&config, entry(true)).unwrap();
        // A run finished this second, so the next hourly one is ahead.
        std::fs::write(
            &state,
            json!({"maintenance:backup:run": {"last_run": now}}).to_string(),
        )
        .unwrap();
        let ahead = read();
        assert_eq!(ahead["enabled"], true);
        let due = ahead["next_due"].as_i64().expect("a known time");
        assert!(
            due > now && due <= now + 2 * 3_600 + 60,
            "{due} after {now}"
        );
        // Nothing has finished since the day before, so one is outstanding.
        std::fs::write(
            &state,
            json!({"maintenance:backup:run": {"last_run": now - 86_400}}).to_string(),
        )
        .unwrap();
        assert!(read()["next_due"].as_i64().expect("a known time") <= now + 60);

        std::fs::write(&state, "broken").unwrap();
        assert_eq!(read(), json!({"enabled": true, "every": "hourly"}));
        std::fs::write(&config, entry(false)).unwrap();
        assert_eq!(read(), json!({"enabled": false, "every": null}));
    }

    use super::{home_backup_observation, hosted_view};
    use crate::{operation::Operation, test_support::hosted_binding};
    use serde_json::{Map, Value, json};
    use solstone_core_backup::save_hosted_binding;

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn persisted_status_reaches_the_shared_health_backup_renderer() {
        use serde_json::json;
        use std::process::Command;
        let root = crate::test_support::root("healthy");
        let slot = crate::operation::new_slot();
        let success = json!({"status":"ok","time":1770000000,"snapshot_id":"copy-a","error_reason":"incomplete"});
        let mut fixtures = Vec::new();
        for (enabled, attempt, tone) in [
            (
                true,
                json!({"status":"error","time":1770000200,"error_reason":"timeout","last_success":success}),
                "attention",
            ),
            (
                true,
                json!({"status":"ok","time":1770000300,"last_success":null}),
                "neutral",
            ),
            (true, json!({"status":null,"time":null}), "unavailable"),
            (false, json!({"status":null,"time":null}), "neutral"),
        ] {
            crate::config::mutate(root.path(), |backup| {
                backup.insert("enabled".into(), json!(enabled));
                backup.insert("last_backup".into(), attempt.clone());
                (true, ())
            })
            .expect("persist fixture");
            let payload = super::status(root.path(), &slot).expect("actual status producer");
            fixtures.push(json!({"payload":payload,"tone":tone,
                "success_time": if attempt["last_success"]["status"] == "ok" { Some(1770000000_u64) } else { None }}));
        }
        let crate_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let health = crate_dir.parent().unwrap().join("solstone-core-health-web");
        let output = Command::new("node")
            .arg(health.join("tests/health_web_dom.js"))
            .arg(&health)
            .env(
                "BACKUP_STATUS_FIXTURES",
                serde_json::to_string(&fixtures).unwrap(),
            )
            .output()
            .expect("Health DOM consumer starts");
        assert!(
            output.status.success(),
            "Health backup consumer failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn offload_keeps_actual_media_and_cached_geometry_when_catalog_is_uncertain() {
        use serde_json::json;
        use solstone_core_offload::ledger::v1_sample::append_v1_archive;
        use solstone_core_retention::archive_catalog::OffloadFile;
        use std::fs;

        let root = crate::test_support::root("healthy");
        let segment = root.path().join("chronicle/20260101/010000_001");
        fs::create_dir_all(&segment).unwrap();
        for (name, bytes) in [
            ("ordinary.webm", 11),
            ("pending.flac", 7),
            ("kept.flac", 5),
            ("metadata.txt", 100),
        ] {
            fs::write(segment.join(name), vec![0; bytes]).unwrap();
        }
        append_v1_archive(
            root.path(),
            "20260101",
            "_default",
            "010000_001",
            "snapshot",
            &[OffloadFile {
                name: "pending.flac".into(),
                bytes: 7,
                sha256: "a".repeat(64),
            }],
            1,
        )
        .unwrap();
        let cache = crate::measurement::with_geometry(crate::measurement::DeviceGeometry {
            free_bytes: Some(31),
            total_bytes: Some(100),
        });
        let slot = crate::operation::new_slot();
        let before = super::offload(root.path(), &cache, &slot).unwrap();
        assert_eq!(before["raw_media"]["total_bytes"], 23);
        assert_eq!(before["raw_media"]["total_files"], 3);
        assert_eq!(before["raw_media"]["complete"], true);
        assert_eq!(before["backup_only"]["unbound_files"], 1);
        assert_eq!(before["backup_only"]["complete"], false);
        assert!(before["backup_only"]["total_bytes"].is_null());
        assert!(before["pending_release"]["total_bytes"].is_null());
        assert_eq!(before["proposed_release"]["available"], false);
        for key in [
            "structural_bytes",
            "eligible_bytes",
            "projected_local_bytes",
        ] {
            assert!(before["proposed_release"][key].is_null());
        }
        assert_eq!(before["device"], json!({"free_bytes":31,"total_bytes":100}));
        let ledger = solstone_core_offload::ledger_path_for_day(root.path(), "20260101").unwrap();
        fs::write(&ledger, b"{broken}\n").unwrap();
        let after = super::offload(root.path(), &cache, &slot).unwrap();
        assert_eq!(after["raw_media"]["total_bytes"], 23);
        assert_eq!(after["raw_media"]["complete"], true);
        assert_eq!(after["backup_only"]["degraded"], true);
        assert!(after["backup_only"]["total_bytes"].is_null());
        assert_eq!(after["device"], before["device"]);
        assert_eq!(after["suggested_defaults"], before["suggested_defaults"]);
        assert_eq!(fs::read(ledger).unwrap(), b"{broken}\n");
    }

    #[cfg(not(windows))]
    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn status_never_reports_a_terminal_operation_without_its_recorded_result() {
        use serde_json::Value;
        use std::{thread, time::Duration};

        let root = crate::test_support::root("healthy");
        let slot = crate::operation::new_slot();
        crate::operation::begin(&slot, "rotate", None, None, None).expect("begin");

        // The worker holds the slot while its result lands and its terminal
        // phase is published, so a reader started now has to wait for it.
        let mut worker = slot.lock().expect("operation slot lock");
        let reader = {
            let root = root.path().to_path_buf();
            let slot = slot.clone();
            thread::spawn(move || super::status(&root, &slot).expect("status"))
        };
        // Let the reader run up to the slot. A reader that samples persisted
        // state before the operation samples it here, before the result exists.
        thread::sleep(Duration::from_millis(100));
        crate::config::mutate(root.path(), |backup| {
            backup.insert("confirmed_recovery_key".to_owned(), Value::Bool(false));
            (true, ())
        })
        .expect("record result");
        worker.current.as_mut().expect("slot").view.phase = "done".to_owned();
        drop(worker);

        let body = reader.join().expect("reader");
        assert_eq!(body["operation"]["phase"], "done");
        assert_eq!(body["recovery_key_confirmed"], false);
    }

    fn operation(kind: &str, phase: &str) -> Operation {
        Operation {
            kind: kind.to_owned(),
            phase: phase.to_owned(),
            reason_code: None,
            detail: None,
            error_text: None,
            guidance: None,
            recording_failure: None,
            report: None,
            portal_url: None,
            journal_held: false,
        }
    }

    #[test]
    fn hosted_view_reflects_enable_hosted_outcome_not_preliminary_binding() {
        let cases = [
            (
                "enable_hosted setting_up",
                Some(("enable_hosted", "setting_up")),
                false,
            ),
            ("enable_hosted done", Some(("enable_hosted", "done")), true),
            (
                "enable_hosted error",
                Some(("enable_hosted", "error")),
                false,
            ),
            (
                "restore_hosted restoring",
                Some(("restore_hosted", "restoring")),
                true,
            ),
            ("no operation", None, true),
        ];

        for binding_present in [false, true] {
            for (name, state, expected_when_present) in cases {
                let root = tempfile::tempdir().expect("temporary root");
                if binding_present {
                    save_hosted_binding(root.path(), &hosted_binding())
                        .expect("save hosted binding");
                }
                let operation = state.map(|(kind, phase)| operation(kind, phase));
                let view = hosted_view(
                    solstone_core_backup::load_hosted_binding(root.path()).as_ref(),
                    operation.as_ref(),
                );
                let expected = binding_present && expected_when_present;

                assert_eq!(
                    view["bound"], expected,
                    "{name}, binding_present={binding_present}"
                );
                if expected {
                    assert_eq!(view["bucket"], "bucket", "{name}");
                    assert_eq!(view["prefix"], "owner/prefix", "{name}");
                } else {
                    assert!(view.get("bucket").is_none(), "{name}");
                    assert!(view.get("prefix").is_none(), "{name}");
                }
            }
        }
    }

    #[test]
    fn home_backup_observation_evaluates_persistent_reasons_and_precedence() {
        use solstone_core_backup::{
            Destination, generate_and_store_keys, record_backup_result, record_verification_result,
            set_backup_paused, set_destination, set_enabled,
        };
        let root = tempfile::tempdir().unwrap();
        set_destination(
            root.path(),
            &Destination {
                repository: "s3:fixture".into(),
                backend: "s3".into(),
                credentials: Map::new(),
            },
        )
        .unwrap();
        generate_and_store_keys(root.path()).unwrap();
        let deps = crate::BackupWebDeps::new(root.path().into());

        set_enabled(root.path(), false).unwrap();
        crate::config::mutate(root.path(), |backup| {
            backup.insert(
                "last_backup".into(),
                json!({"status": "cleared_superseded", "time": 100}),
            );
            (true, ())
        })
        .unwrap();
        assert_eq!(
            home_backup_observation(&deps),
            json!({"available": true, "issue": true, "reason": "cleared_superseded"})
        );

        crate::config::mutate(root.path(), |backup| {
            backup.insert("last_backup".into(), json!({"status": null, "time": null}));
            (true, ())
        })
        .unwrap();
        let begin =
            crate::operation::begin(&deps.operations, "enable_hosted", None, None, None).unwrap();
        {
            let mut lock = deps.operations.lock().unwrap();
            let view = &mut lock.current.as_mut().unwrap().view;
            view.phase = "cleanup_pending".into();
        }
        assert_eq!(
            home_backup_observation(&deps),
            json!({"available": true, "issue": true, "reason": "cleanup_pending"})
        );
        {
            let mut lock = deps.operations.lock().unwrap();
            let view = &mut lock.current.as_mut().unwrap().view;
            view.phase = "needs_subscription".into();
            view.reason_code = None;
        }
        assert_eq!(
            home_backup_observation(&deps),
            json!({"available": true, "issue": true, "reason": "needs_subscription"})
        );
        {
            let mut lock = deps.operations.lock().unwrap();
            let view = &mut lock.current.as_mut().unwrap().view;
            view.phase = "error".into();
            view.reason_code = Some("cancelled".into());
        }
        assert_eq!(
            home_backup_observation(&deps),
            json!({"available": true, "issue": false})
        );
        for (reason, issue) in [
            ("existing_backup", false),
            ("backup_unaccounted", false),
            ("failed", true),
        ] {
            let mut lock = deps.operations.lock().unwrap();
            let view = &mut lock.current.as_mut().unwrap().view;
            view.reason_code = Some(reason.into());
            drop(lock);
            assert_eq!(home_backup_observation(&deps)["issue"], issue, "{reason}");
        }
        {
            let mut lock = deps.operations.lock().unwrap();
            lock.current = None;
        }
        let _ = begin;

        set_enabled(root.path(), true).unwrap();
        let config = solstone_core_backup::get_backup_config(root.path()).unwrap();
        let fingerprint = solstone_core_backup::backup_setup_fingerprint(&config, None).unwrap();
        for reason in solstone_core_backup::PERSISTENT_BACKUP_REASONS {
            record_backup_result(
                root.path(),
                "error",
                json!(100),
                Value::Null,
                json!(reason),
                None,
                Some(&fingerprint),
            )
            .unwrap();
            assert_eq!(
                home_backup_observation(&deps),
                json!({"available": true, "issue": true, "reason": reason}),
                "persistent reason {reason}"
            );
        }
        for transient in ["timeout", "locked"] {
            record_backup_result(
                root.path(),
                "error",
                json!(101),
                Value::Null,
                json!(transient),
                None,
                Some(&fingerprint),
            )
            .unwrap();
            assert_eq!(
                home_backup_observation(&deps),
                json!({"available": true, "issue": false}),
                "transient reason {transient}"
            );
        }

        record_backup_result(
            root.path(),
            "ok",
            json!(102),
            json!("snap-1"),
            Value::Null,
            None,
            Some(&fingerprint),
        )
        .unwrap();
        record_verification_result(
            root.path(),
            "error",
            json!(103),
            json!("integrity_failed"),
            Value::Null,
            None,
        )
        .unwrap();
        assert_eq!(
            home_backup_observation(&deps),
            json!({"available": true, "issue": true, "reason": "verification_failed"})
        );
        set_backup_paused(root.path(), Some(104)).unwrap();
        assert_eq!(
            home_backup_observation(&deps),
            json!({"available": true, "issue": false})
        );
    }

    /// What each operation means to the owner. The page suites read this file too,
    /// so a standing they don't know fails there.
    #[test]
    fn every_operation_means_the_same_on_home_and_to_the_pages() {
        let rows: Vec<Value> =
            serde_json::from_str(include_str!("../tests/operation_standings.json")).unwrap();
        let root = tempfile::tempdir().unwrap();
        let deps = crate::BackupWebDeps::new(root.path().into());
        let _ = crate::operation::begin(&deps.operations, "restore", None, None, None).unwrap();
        for row in rows {
            {
                let mut lock = deps.operations.lock().unwrap();
                let view = &mut lock.current.as_mut().unwrap().view;
                view.phase = row["phase"].as_str().unwrap().into();
                view.reason_code = row["reason_code"].as_str().map(str::to_owned);
            }
            let sent = super::status(root.path(), &deps.operations).unwrap();
            assert_eq!(sent["operation"]["standing"], row["standing"], "{row}");
            let home = home_backup_observation(&deps);
            assert_eq!(home["available"], true, "{row}");
            let said = home.get("reason").cloned().unwrap_or(json!("quiet"));
            assert_eq!(said, row["home"], "{row}");
        }
    }

    #[test]
    fn home_says_another_copy_took_over_while_it_is_set_up_again() {
        let root = tempfile::tempdir().unwrap();
        crate::config::mutate(root.path(), |backup| {
            backup.insert(
                "last_backup".into(),
                json!({"status": "cleared_superseded", "time": 100}),
            );
            (true, ())
        })
        .unwrap();
        let deps = crate::BackupWebDeps::new(root.path().into());
        let _ =
            crate::operation::begin(&deps.operations, "enable_hosted", None, None, None).unwrap();
        assert_eq!(
            home_backup_observation(&deps)["reason"],
            "cleared_superseded"
        );
    }

    #[test]
    fn a_result_home_cannot_read_comes_before_an_overdue_check() {
        let root = tempfile::tempdir().unwrap();
        crate::config::mutate(root.path(), |backup| {
            backup.insert("enabled".into(), json!(true));
            backup.insert("last_backup".into(), json!({"status": "later"}));
            backup.insert(
                "last_verification".into(),
                json!({"status": "error", "reason": "timeout", "time": 100}),
            );
            (true, ())
        })
        .unwrap();
        let deps = crate::BackupWebDeps::new(root.path().into());
        assert_eq!(home_backup_observation(&deps), json!({"available": false}));
        crate::config::mutate(root.path(), |backup| {
            backup.insert("last_backup".into(), json!({"status": "ok", "time": 100}));
            (true, ())
        })
        .unwrap();
        assert_eq!(home_backup_observation(&deps)["issue"], true);
    }

    #[test]
    fn a_failed_cleanup_reaches_the_page_with_what_the_tool_said() {
        let root = tempfile::tempdir().unwrap();
        solstone_core_backup::record_prune_result(
            root.path(),
            "error",
            json!(100),
            json!("failed"),
            Some("said by the tool"),
        )
        .unwrap();
        let sent = super::status(root.path(), &crate::operation::new_slot()).unwrap();
        assert_eq!(sent["last_prune"]["time"], 100);
        assert_eq!(sent["last_prune"]["error_text"], "said by the tool");
    }

    #[test]
    fn status_operation_portal_url_carries_configured_burmese_language_and_updates_live() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"language":"my"}}"#,
        )
        .unwrap();
        let slot = crate::operation::new_slot();
        let raw_url = "https://services.solstone.app/enable/backup?nonce=abc&intent=restore-v2";
        crate::operation::begin(
            &slot,
            "restore_hosted",
            Some(raw_url.to_owned()),
            Some("abc".to_owned()),
            None,
        )
        .unwrap();

        let burmese = super::status(root.path(), &slot).unwrap();
        assert_eq!(
            burmese["operation"]["portal_url"],
            "https://services.solstone.app/enable/backup?nonce=abc&intent=restore-v2&lang=my"
        );
        // Stored slot keeps the raw URL so changing language updates immediately.
        assert_eq!(
            crate::operation::current(&slot)
                .unwrap()
                .portal_url
                .as_deref(),
            Some(raw_url)
        );

        std::fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"language":"en-US"}}"#,
        )
        .unwrap();
        let english = super::status(root.path(), &slot).unwrap();
        assert_eq!(english["operation"]["portal_url"], raw_url);
    }

    #[test]
    fn offer_hosted_reconnect_turns_on_immediately_for_binding_invalid_operation_in_operated_mode()
    {
        use solstone_core_backup::{
            Destination, HostedBinding, backup_setup_fingerprint, generate_and_store_keys,
            get_backup_config, record_backup_result, save_hosted_binding, set_destination,
            set_enabled, set_mode,
        };
        let root = tempfile::tempdir().unwrap();
        generate_and_store_keys(root.path()).unwrap();
        set_mode(root.path(), "operated").unwrap();
        set_enabled(root.path(), true).unwrap();
        let binding = HostedBinding {
            broker_endpoint: "https://services.solstone.app".into(),
            account_id: "acct".into(),
            instance_id: "inst".into(),
            bucket: "bucket".into(),
            prefix: "prefix/".into(),
            broker_token: "token".into(),
        };
        save_hosted_binding(root.path(), &binding).unwrap();
        let cfg = get_backup_config(root.path()).unwrap();
        let fp = backup_setup_fingerprint(&cfg, Some(&binding)).unwrap();
        record_backup_result(
            root.path(),
            "ok",
            json!(100),
            json!("snap-1"),
            Value::Null,
            None,
            Some(&fp),
        )
        .unwrap();

        let binding_invalid_op = crate::operation::Operation {
            kind: "rotate".into(),
            phase: "error".into(),
            reason_code: Some("binding_invalid".into()),
            detail: None,
            error_text: Some("HTTP 401".into()),
            guidance: None,
            recording_failure: None,
            report: None,
            portal_url: None,
            journal_held: false,
        };
        let refused = super::status_with_operation(root.path(), Some(&binding_invalid_op)).unwrap();
        assert_eq!(refused["offer_hosted_reconnect"], true);

        // Negative twins in operated mode: healthy or non-binding_invalid error stays false.
        let healthy = super::status_with_operation(root.path(), None).unwrap();
        assert_eq!(healthy["offer_hosted_reconnect"], false);
        let timeout_op = crate::operation::Operation {
            reason_code: Some("timeout".into()),
            ..binding_invalid_op.clone()
        };
        let timed_out = super::status_with_operation(root.path(), Some(&timeout_op)).unwrap();
        assert_eq!(timed_out["offer_hosted_reconnect"], false);

        // Negative twin in BYO mode: even a stale binding_invalid operation stays false.
        set_mode(root.path(), "byo").unwrap();
        set_destination(
            root.path(),
            &Destination {
                repository: "s3:https://example.invalid/bucket".into(),
                backend: "s3".into(),
                credentials: Map::new(),
            },
        )
        .unwrap();
        let byo = super::status_with_operation(root.path(), Some(&binding_invalid_op)).unwrap();
        assert_eq!(byo["offer_hosted_reconnect"], false);
    }
}
