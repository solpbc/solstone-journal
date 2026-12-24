// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

#[test]
fn native_discovery_refusal_keeps_actual_check_without_backfill_or_effects() {
    use solstone_core_backup::archive_readback::{
        NativeDiscoveryCheck as Check, NativeDiscoveryDiagnostic, NativeDiscoveryPhase as Phase,
        ReadbackError,
    };
    let old = creation_reason(&OffloadCreationRefusal::Readback(
        ReadbackError::IncompleteDiscovery,
    ));
    assert!(old.get("discovery").is_none());
    for (phase, check, status) in [
        (Phase::Repository, Check::NativeCap, Some(5)),
        (Phase::SnapshotCatalog, Check::Metadata, Some(1)),
        (Phase::SnapshotNodes, Check::Metadata, None),
        (Phase::SnapshotNodes, Check::Decode, None),
        (Phase::SnapshotNodes, Check::DuplicatePath, None),
        (Phase::SnapshotNodes, Check::OutputEncoding, None),
        (Phase::SnapshotNodes, Check::OutputSize, None),
    ] {
        let diagnostic = NativeDiscoveryDiagnostic {
            phase,
            check,
            status,
        };
        let error = ReadbackError::IncompleteDiscoveryAt(diagnostic);
        let value = creation_reason(&OffloadCreationRefusal::Readback(error));
        assert_eq!(value["kind"], old["kind"]);
        assert_eq!(value["reason"], old["reason"]);
        assert_eq!(value["discovery"], json!(diagnostic));
        assert_eq!(value.as_object().unwrap().len(), 3);
    }
    assert_eq!(
        creation_reason(&OffloadCreationRefusal::Readback(
            ReadbackError::IncompleteDiscovery
        )),
        old
    );
}

#[test]
fn offload_report_keeps_uncertain_effects_and_unavailable_totals() {
    let failures = vec!["private-path credential-bearing diagnostic".into()];
    let value = ledger(
        [OffloadLedgerWrite::Recorded {
            effect: OffloadLedgerEffect::Attempted { written: Some(7) },
            durability: [
                OffloadLedgerSync::Confirmed,
                OffloadLedgerSync::Uncertain,
                OffloadLedgerSync::Confirmed,
                OffloadLedgerSync::Uncertain,
            ],
            confirmation: OffloadLedgerSync::Uncertain,
            failures: &failures,
        }]
        .into_iter(),
    );
    assert_eq!(value[0]["effect"], "attempted");
    assert_eq!(value[0]["bytes"], 7);
    assert_eq!(value[0]["confirmation"], "uncertain");
    assert_eq!(value[0]["durability"][0], "confirmed");
    assert_eq!(value[0]["durability"][1], "uncertain");
    assert_eq!(value[0]["failures"][0]["detail_available"], true);
    assert!(!value.to_string().contains("credential-bearing"));
    let planning = planning_fields(
        OffloadPlanningPhase::OffersPublished,
        None,
        None,
        None,
        None,
        None,
    );
    assert_eq!(planning["phase"], "offers_published");
    for field in ["budget_bytes", "local", "decision", "initial_projection"] {
        assert!(planning[field].is_null(), "{field}");
    }
    assert!(planning.get("budget_met").is_none());
}

#[test]
fn native_archive_refusal_stage_is_per_failure_and_never_settles_effects() {
    use solstone_core_backup::archive_admission::NativeArchiveStartStage;
    use solstone_core_backup_runtime::ArchiveError;
    let failures = [
        Some(NativeArchiveStartStage::StateBinding),
        None,
        Some(NativeArchiveStartStage::SourceRoot),
        NativeArchiveStartStage::from_code(28),
        NativeArchiveStartStage::from_code(35),
    ]
    .map(|stage| {
        Err(ArchiveFailure {
            diagnostic: None,
            error: ArchiveError::NativeStart { status: 1, stage },
            remote_effects: ArchiveRemoteEffects::NotAttempted,
        })
    });
    let report = archives(&failures);
    assert_eq!(
        report[0]["native_start"],
        json!({"status":1,"refusal_stage":"state_binding"})
    );
    assert!(report[1]["native_start"].is_null());
    assert_eq!(
        report[2]["native_start"],
        json!({"status":1,"refusal_stage":"source_root"})
    );
    assert_eq!(
        report[3]["native_start"],
        json!({"status":1,"refusal_stage":"source_root_open_denied"})
    );
    assert_eq!(
        report[4]["native_start"],
        json!({"status":1,"refusal_stage":"source_root_cleanup"})
    );
    for row in report.as_array().unwrap() {
        assert_eq!(row["reason"], "archive start refused (status 1)");
        assert_eq!(row["remote_effects"], json!({"state":"not_attempted"}));
        assert!(row["diagnostic"].is_null());
    }
    assert!(NativeArchiveStartStage::from_code(0).is_none());
    assert!(NativeArchiveStartStage::from_code(u32::MAX).is_none());
}

#[test]
fn failed_archive_stderr_reaches_report_bounded_and_redacted_without_settling_effects() {
    use solstone_core_backup::archive_readback::{
        ArchiveCommandDiagnostic, DirectArchiveEffects, DirectArchiveFailure, ReadbackError,
    };
    use std::{collections::BTreeMap, ffi::OsString};
    let environment = BTreeMap::from([
        (
            OsString::from("RESTIC_REPOSITORY"),
            OsString::from("s3:host/bucket/place"),
        ),
        (
            OsString::from("RESTIC_PASSWORD"),
            OsString::from("fixture-password"),
        ),
        (
            OsString::from("AWS_SECRET_ACCESS_KEY"),
            OsString::from("fixture-secret"),
        ),
        (
            OsString::from("RCLONE_CONFIG_SPB_SESSION_TOKEN"),
            OsString::from("fixture-session"),
        ),
        (
            OsString::from("RCLONE_CONFIG_SPB_TYPE"),
            OsString::from("s3"),
        ),
    ]);
    let stderr = format!(
        "Fatal: s3 command refused fixture-password fixture-secret fixture-session {}",
        "\u{03b1}".repeat(4096)
    );
    let diagnostic =
        ArchiveCommandDiagnostic::from_stderr(stderr.as_bytes(), &environment).unwrap();
    let direct = DirectArchiveFailure {
        reason: ReadbackError::ToolFailed,
        effects: DirectArchiveEffects::Attempted {
            returncode: Some(1),
            observed_snapshot_id: None,
        },
        diagnostic: Some(diagnostic),
    };
    let report = archives(&[Err(ArchiveFailure::from(direct))]);
    let message = report[0]["diagnostic"]["stderr"].as_str().unwrap();
    assert!(message.starts_with("Fatal: s3 command refused [redacted] [redacted] [redacted]"));
    assert!(message.chars().count() <= 4_000);
    assert!(
        !message.contains("fixture-password")
            && !message.contains("fixture-secret")
            && !message.contains("fixture-session")
    );
    assert_eq!(
        report[0]["remote_effects"],
        json!({"state":"attempted","returncode":1,"observed_snapshot_id":null})
    );
    let missing = DirectArchiveFailure {
        reason: ReadbackError::ToolFailed,
        effects: DirectArchiveEffects::NotAttempted,
        diagnostic: None,
    };
    assert!(archives(&[Err(ArchiveFailure::from(missing))])[0]["diagnostic"].is_null());
    assert!(ArchiveCommandDiagnostic::from_stderr(b"", &environment).is_none());
}

/// The page falls back to its general words for a reason it doesn't know, so
/// each one a run can end with is looked for here.
#[test]
fn the_page_has_words_for_every_reason_a_run_stops_with() {
    let page = include_str!("../../assets/backup.js");
    let labels = page.split("\"stall_reason_labels\": {").nth(1).unwrap();
    let labels = labels.split('}').next().unwrap();
    for reason in solstone_core_offload::run::OFFLOAD_STALL_REASONS {
        assert!(labels.contains(&format!("\"{reason}\": ")), "{reason}");
    }
}

/// The page and the terminal choose a step by the same rule.
#[test]
fn the_page_has_the_step_for_every_reason_a_bring_back_stops_with() {
    use solstone_core_offload::restore::{OFFLOAD_RESTORE_REASONS, RestoreStep, restore_step};
    let page = include_str!("../../assets/backup.js");
    let table = |name: &str, end: &str| {
        let after = page.split(&format!("const {name} = ")).nth(1).unwrap();
        after.split(end).next().unwrap()
    };
    let plain = table("RESTORE_PLAIN", "];");
    let keep = table("RESTORE_KEEP", "];");
    let steps = table("RESTORE_STEPS", "};").split([',', '{']);
    let steps: Vec<_> = steps.map(str::trim).collect();
    for reason in OFFLOAD_RESTORE_REASONS {
        let step = restore_step(reason);
        let quoted = format!("'{reason}'");
        assert_eq!(plain.contains(&quoted), step.is_none(), "{reason}");
        assert_eq!(
            keep.contains(&quoted),
            step == Some(RestoreStep::Keep),
            "{reason}"
        );
        let named = match step {
            Some(RestoreStep::Conflict) => Some("conflict"),
            Some(RestoreStep::GetHelp) => Some("help"),
            Some(RestoreStep::Online) => Some("online"),
            Some(RestoreStep::Portal) => Some("portal"),
            Some(RestoreStep::Space) => Some("space"),
            _ => None,
        };
        let entry = named.map(|name| format!("{reason}: '{name}'"));
        assert_eq!(
            steps
                .iter()
                .any(|step| step.starts_with(&format!("{reason}: "))),
            entry.is_some(),
            "{reason}"
        );
        assert!(
            entry.is_none_or(|entry| steps.contains(&&*entry)),
            "{reason}"
        );
    }
}
