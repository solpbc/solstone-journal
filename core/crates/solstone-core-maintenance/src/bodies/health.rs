// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! In-process health maintenance routines backed by the retention library.

use crate::copy::Output;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::civil::Date;
use serde_json::{Map, Value};
use solstone_core_journal_config::read_journal_config;
use solstone_core_retention::content::{ClosedHandlerSet, JournalMedia};
use solstone_core_retention::door::{
    compact_log_checked, remove_logs_checked, remove_planned_oplogs_checked,
};
use solstone_core_retention::logs::{
    Compaction, EntryKind, Kept, LogPlan, LogPolicy, day_key, plan as plan_logs, plan_compactions,
};
use solstone_core_retention::mark_mutation::reconcile_policy;
use solstone_core_retention::marks::{MarkId, MarkState, RemovalClass, StoreError, load};
use solstone_core_retention::oplog_retention::{OplogRetentionPlan, plan_oplog_retention};
use solstone_core_retention::policy::{policy_from_journal_config, policy_would_release};
use solstone_core_retention::receipt::Outcome;
use solstone_core_retention::sweep::plan as plan_sweep;

use crate::{CliRun, HealthServices};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LogRetentionConfig {
    enabled: bool,
    days: u32,
}

#[derive(Default)]
struct PruneStats {
    files: u64,
    dirs: u64,
    bytes: u64,
}

pub fn run(id: &str, args: &[String], journal: &Path, services: &HealthServices) -> CliRun {
    run_checked(id, args, journal, services, &|| Ok(()))
}

pub fn run_checked(
    id: &str,
    args: &[String],
    journal: &Path,
    services: &HealthServices,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> CliRun {
    run_checked_in(Output::canonical(), id, args, journal, services, checkpoint)
}

pub(crate) fn run_checked_in(
    copy: Output<'_>,
    id: &str,
    args: &[String],
    journal: &Path,
    services: &HealthServices,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> CliRun {
    match id {
        "health:mark-raw" if args.is_empty() => mark_raw(copy, journal, services, checkpoint),
        "health:mark-raw" => usage_error(copy, "health:mark-raw", args),
        "health:prune-logs" => {
            let run = prune_logs(copy, args, journal, services, checkpoint);
            // Daily housekeeping also carries the quiet structural repairs. They
            // add nothing to the routine's output and never run on a dry run,
            // invalid arguments, or a failed prune.
            let non_dry_run = matches!(parse_prune_args(args), Ok((false, _)));
            if run.exit_code == 0
                && run.stderr.is_empty()
                && non_dry_run
                && journal.is_dir()
                && checkpoint().is_ok()
            {
                let today = services.now.to_zoned_datetime(services.zone.clone()).date();
                let day = today.strftime("%Y%m%d").to_string();
                crate::bodies::self_heal::run_self_heal_checked(
                    journal,
                    &day,
                    services.now.as_millisecond(),
                    checkpoint,
                );
            }
            run
        }
        _ => usage_error(copy, id, args),
    }
}

fn mark_raw(
    copy: Output<'_>,
    journal: &Path,
    services: &HealthServices,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> CliRun {
    let config = match read_config(copy, journal) {
        Ok(config) => config,
        Err(error) => return mark_unavailable(copy, error),
    };
    let policy = policy_from_journal_config(&config);
    if !policy_would_release(&policy) {
        let register = match load(journal) {
            Ok(register) => register,
            Err(error) => return mark_store_refused(copy, &error),
        };
        let has_marked_policy_raw_release = register.marks.values().any(|mark| {
            matches!(mark.state, MarkState::Marked) && mark.class == RemovalClass::PolicyRawRelease
        });
        if has_marked_policy_raw_release
            && let Err(error) = reconcile_policy(journal, &[], &[], services.now, checkpoint)
        {
            return mark_store_refused(copy, &error);
        }
        return success(copy.message("journal.cli.maintenance.health.keep", []));
    }

    // The owner's day: the approval in Home re-checks the same date.
    let today = services.now.to_zoned_datetime(services.zone.clone()).date();
    let before = match load(journal) {
        Ok(register) => register,
        Err(error) => return mark_store_refused(copy, &error),
    };
    let plan = plan_sweep(
        journal,
        &policy,
        &ClosedHandlerSet,
        &JournalMedia,
        today,
        services.now,
    );
    if plan.chronicle_unavailable {
        return mark_refused(copy);
    }
    let proposals = plan
        .candidates
        .iter()
        .map(solstone_core_retention::sweep::Candidate::proposal)
        .collect::<Vec<_>>();
    // Only this sweep's fresh decisions have known provenance. A carried proposal may
    // contain caller-supplied English, even when it resembles a policy decision.
    let locale = copy.locale();
    let fresh_decisions: BTreeMap<_, _> = if locale == solstone_core_cli_copy::ENGLISH {
        BTreeMap::new()
    } else {
        plan.candidates
            .iter()
            .zip(&proposals)
            .map(|(candidate, (target, proposal))| {
                (
                    MarkId::derive(RemovalClass::PolicyRawRelease, target, &proposal.names),
                    candidate.eligibility,
                )
            })
            .collect()
    };
    let after = match reconcile_policy(
        journal,
        &proposals,
        &plan.unreadable_days,
        services.now,
        checkpoint,
    ) {
        Ok(register) => register,
        Err(error) => return mark_store_refused(copy, &error),
    };
    let before_ids = policy_mark_ids(&before);
    let after_ids = policy_mark_ids(&after);
    let new_ids = after_ids
        .difference(&before_ids)
        .cloned()
        .collect::<Vec<_>>();
    let mut output = copy.line(
        "journal.cli.maintenance.health.mark.summary",
        [("new", &new_ids.len()), ("total", &after_ids.len())],
    );
    for id in new_ids {
        if let Some(mark) = after.marks.get(&id) {
            let displayed = fresh_decisions
                .get(&id)
                .map(|decision| decision.proposal_reason(locale));
            output.push_str(&copy.line(
                "journal.cli.maintenance.health.mark.entry",
                [
                    ("id", &id.as_str()),
                    (
                        "reason",
                        &displayed.as_deref().unwrap_or(&mark.proposal.reason),
                    ),
                ],
            ));
        }
    }
    success(output.trim_end().to_owned())
}

fn prune_logs(
    copy: Output<'_>,
    args: &[String],
    journal: &Path,
    services: &HealthServices,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> CliRun {
    let (dry_run, override_days) = match parse_prune_args(args) {
        Ok(parsed) => parsed,
        Err(error) => return prune_usage(copy, &error),
    };
    let config = match load_log_retention_config(copy, journal) {
        Ok(config) => config,
        Err(error) => return prune_unavailable(copy, error),
    };
    let days = match override_days {
        Some(days) => days,
        None => config.days,
    };
    if !config.enabled {
        return success(copy.message("journal.cli.maintenance.health.prune.disabled", []));
    }
    if !journal.is_dir() {
        return prune_unavailable(
            copy,
            copy.message("journal.cli.maintenance.health.prune.missing", []),
        );
    }
    // The owner's day; the injected zone keeps the result deterministic in tests.
    let today = services.now.to_zoned_datetime(services.zone.clone()).date();
    let policy = LogPolicy {
        days,
        enabled: true,
    };
    let plan = plan_logs(journal, &policy, today);
    let oplogs = plan_oplog_retention(journal, &policy, today);
    let compactions = plan_compactions(journal, &policy, today, &plan);
    if dry_run {
        return render_prune(copy, today, days, true, &plan, &oplogs, &compactions);
    }
    if let Err(message) = checkpoint() {
        return CliRun {
            stdout: String::new(),
            stderr: copy.line(
                "journal.cli.maintenance.health.prune.halted",
                [("message", &message)],
            ),
            exit_code: 1,
        };
    }
    let mut outcome = remove_logs_checked(journal, &plan.prunable, checkpoint);
    if outcome.halted.is_none() {
        let oplog_outcome = remove_planned_oplogs_checked(journal, &oplogs.prunable, checkpoint);
        outcome.targets.extend(oplog_outcome.targets);
        outcome.halted = oplog_outcome.halted;
    }
    if outcome.halted.is_none() {
        for compaction in &compactions {
            let compacted = compact_log_checked(journal, compaction, checkpoint);
            outcome.targets.extend(compacted.targets);
            if compacted.halted.is_some() {
                outcome.halted = compacted.halted;
                break;
            }
        }
    }
    for removed in outcome.removed_paths() {
        let path = removed.as_str();
        if (path.starts_with("config/actions/")
            || (path.starts_with("facets/") && path.contains("/logs/")))
            && let Err(error) = solstone_core_indexer_todo::enqueue_path(journal, Path::new(path))
        {
            return prune_unavailable(
                copy,
                copy.message(
                    "journal.cli.maintenance.health.prune.queue",
                    [("error", &error)],
                ),
            );
        }
    }
    if outcome.halted.is_some()
        || outcome
            .targets
            .iter()
            .any(|target| !target.not_removed.is_empty())
    {
        return prune_refused(copy, &outcome);
    }
    render_prune(copy, today, days, false, &plan, &oplogs, &compactions)
}

fn read_config(copy: Output<'_>, journal: &Path) -> Result<Map<String, Value>, String> {
    read_journal_config(journal)
        .map_err(|error| error.render(copy.locale()))
        .map(|read| read.config.unwrap_or_default())
}

fn load_log_retention_config(
    copy: Output<'_>,
    journal: &Path,
) -> Result<LogRetentionConfig, String> {
    let config = read_config(copy, journal)?;
    let retention = config
        .get("retention")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let logs = retention
        .get("journal_logs")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let enabled = logs.get("enabled").cloned().unwrap_or(Value::Bool(true));
    let Value::Bool(enabled) = enabled else {
        return Err(copy.message("journal.cli.maintenance.health.config.enabled", []));
    };
    let days = logs.get("days").cloned().unwrap_or(Value::from(30));
    let days = positive_config_days(&days)
        .ok_or_else(|| copy.message("journal.cli.maintenance.health.config.days", []))?;
    Ok(LogRetentionConfig { enabled, days })
}

fn positive_config_days(value: &Value) -> Option<u32> {
    match value {
        Value::Bool(_) => None,
        Value::Number(number) => number.as_u64().and_then(|value| u32::try_from(value).ok()),
        _ => None,
    }
    .filter(|days| *days >= 1)
}

fn policy_mark_ids(
    register: &solstone_core_retention::marks::Register,
) -> BTreeSet<solstone_core_retention::marks::MarkId> {
    register
        .marks
        .iter()
        .filter(|(_, mark)| mark.class == RemovalClass::PolicyRawRelease)
        .map(|(id, _)| id.clone())
        .collect()
}

enum PruneArgError {
    MissingDays,
    InvalidInteger(String),
    Unexpected(String),
    InvalidDays,
}

fn parse_prune_args(args: &[String]) -> Result<(bool, Option<u32>), PruneArgError> {
    let mut dry_run = false;
    let mut days = None;
    let mut index = 0usize;
    while index < args.len() {
        match args[index].as_str() {
            "--dry-run" => dry_run = true,
            "--days" => {
                let Some(value) = args.get(index.saturating_add(1)) else {
                    return Err(PruneArgError::MissingDays);
                };
                let Ok(parsed) = value.parse::<i64>() else {
                    return Err(PruneArgError::InvalidInteger(value.clone()));
                };
                if parsed < 1 {
                    return Err(PruneArgError::InvalidDays);
                }
                let Ok(parsed) = u32::try_from(parsed) else {
                    return Err(PruneArgError::InvalidDays);
                };
                days = Some(parsed);
                index = index.saturating_add(1);
            }
            _ => {
                return Err(PruneArgError::Unexpected(args[index].clone()));
            }
        }
        index = index.saturating_add(1);
    }
    Ok((dry_run, days))
}

fn render_prune(
    copy: Output<'_>,
    today: Date,
    days: u32,
    dry_run: bool,
    plan: &LogPlan,
    oplogs: &OplogRetentionPlan,
    compactions: &[Compaction],
) -> CliRun {
    let mut stats = BTreeMap::<String, PruneStats>::new();
    let mut errors = Vec::new();
    let mut total_files = 0u64;
    let mut total_dirs = 0u64;
    let mut total_bytes = 0u64;
    for target in &plan.prunable {
        let entry = stats.entry(target.class().to_owned()).or_default();
        match target.kind() {
            EntryKind::File => entry.files = entry.files.saturating_add(1),
            EntryKind::Directory => entry.dirs = entry.dirs.saturating_add(1),
        }
        entry.bytes = entry.bytes.saturating_add(target.bytes());
        total_bytes = total_bytes.saturating_add(target.bytes());
    }
    for target in &oplogs.prunable {
        let entry = stats.entry("oplog_retention".to_owned()).or_default();
        entry.files = entry.files.saturating_add(1);
        entry.bytes = entry.bytes.saturating_add(target.bytes());
        total_bytes = total_bytes.saturating_add(target.bytes());
    }
    for entry in stats.values() {
        total_files = total_files.saturating_add(entry.files);
        total_dirs = total_dirs.saturating_add(entry.dirs);
    }
    for retained in &plan.retained {
        match &retained.reason {
            Kept::Undateable => {
                errors.push(copy.line("journal.cli.maintenance.health.prune.undateable", []))
            }
            Kept::ContentUnreadable { detail, .. } => errors.push(copy.line(
                "journal.cli.maintenance.health.prune.unreadable",
                [("detail", &detail)],
            )),
            Kept::TooYoung(_) | Kept::Exempt | Kept::NotAMatch | Kept::ContentNotFullyOld => {}
        }
    }
    for compaction in compactions {
        let freed = compaction
            .bytes_before
            .saturating_sub(compaction.bytes_after);
        total_bytes = total_bytes.saturating_add(freed);
    }
    let cutoff = jiff::Span::new()
        .try_days(days)
        .ok()
        .and_then(|span| today.checked_sub(span).ok())
        .map(day_key)
        .unwrap_or_default();
    let id = if dry_run {
        "journal.cli.maintenance.health.prune.preview"
    } else {
        "journal.cli.maintenance.health.prune.result"
    };
    let mut output = copy.counted(
        id,
        [
            ("files_quantity", total_files),
            ("dirs_quantity", total_dirs),
        ],
        [
            ("files", &total_files),
            ("dirs", &total_dirs),
            ("bytes", &human_bytes(total_bytes)),
            ("cutoff", &cutoff),
        ],
    );
    output.push('\n');
    for (class, entry) in stats {
        if entry.files > 0 || entry.dirs > 0 || entry.bytes > 0 {
            output.push_str(&copy.counted(
                "journal.cli.maintenance.health.prune.class",
                [
                    ("files_quantity", entry.files),
                    ("dirs_quantity", entry.dirs),
                ],
                [
                    ("class", &class),
                    ("files", &entry.files),
                    ("dirs", &entry.dirs),
                    ("bytes", &human_bytes(entry.bytes)),
                ],
            ));
            output.push('\n');
        }
    }
    for error in errors {
        output.push_str(&error);
    }
    success(output.trim_end().to_owned())
}

fn human_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if value.abs() < 1000.0 {
            return if unit == "B" {
                format!("{} B", value as u64)
            } else {
                format!("{value:.1} {unit}")
            };
        }
        value /= 1000.0;
    }
    format!("{value:.1} PB")
}

/// The owner's line names no cause, so the log has to. Its `Debug` form: the
/// written one says nothing was changed, which isn't so once a write has landed.
fn mark_store_refused(copy: Output<'_>, error: &StoreError) -> CliRun {
    log::warn!("mark-raw stopped at the removal register: {error:?}");
    mark_refused(copy)
}

fn mark_refused(copy: Output<'_>) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: copy.line("journal.cli.maintenance.health.mark.refused", []),
        exit_code: 1,
    }
}

fn mark_unavailable(copy: Output<'_>, error: String) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: copy.line(
            "journal.cli.maintenance.health.mark.unavailable",
            [("error", &error)],
        ),
        exit_code: 1,
    }
}

fn prune_unavailable(copy: Output<'_>, error: String) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: copy.line(
            "journal.cli.maintenance.health.prune.unavailable",
            [("error", &error)],
        ),
        exit_code: 0,
    }
}

fn prune_refused(copy: Output<'_>, outcome: &Outcome) -> CliRun {
    let summary = outcome
        .targets
        .iter()
        .flat_map(|target| target.not_removed.iter())
        .map(|failure| format!("{}: {}", failure.entry, failure.reason))
        .collect::<Vec<_>>()
        .join("; ");
    let stderr = if summary.is_empty() {
        copy.line("journal.cli.maintenance.health.prune.refused.unnamed", [])
    } else {
        copy.line(
            "journal.cli.maintenance.health.prune.refused",
            [("summary", &summary)],
        )
    };
    CliRun {
        stdout: String::new(),
        stderr,
        exit_code: 0,
    }
}

fn success(line: String) -> CliRun {
    CliRun {
        stdout: format!("{line}\n"),
        stderr: String::new(),
        exit_code: 0,
    }
}

fn usage_error(copy: Output<'_>, id: &str, args: &[String]) -> CliRun {
    CliRun {
        stdout: String::new(),
        stderr: copy.line(
            "journal.cli.maintenance.health.usage",
            [("id", &id), ("args", &args.join(" "))],
        ),
        exit_code: 2,
    }
}

fn prune_usage(copy: Output<'_>, error: &PruneArgError) -> CliRun {
    let (stderr, exit_code) = match error {
        PruneArgError::MissingDays => (
            copy.line("journal.cli.maintenance.health.prune.args.missing", []),
            2,
        ),
        PruneArgError::InvalidInteger(value) => (
            copy.line(
                "journal.cli.maintenance.health.prune.args.integer",
                [("value", &value)],
            ),
            2,
        ),
        PruneArgError::Unexpected(value) => (
            copy.line(
                "journal.cli.maintenance.health.prune.args.unexpected",
                [("value", &value)],
            ),
            2,
        ),
        PruneArgError::InvalidDays => (
            copy.line("journal.cli.maintenance.health.prune.args.positive", []),
            1,
        ),
    };
    CliRun {
        stdout: String::new(),
        stderr,
        exit_code,
    }
}

#[cfg(test)]
mod tests {
    use super::{positive_config_days, prune_refused, run};
    use crate::HealthServices;
    use jiff::Timestamp;
    use jiff::tz::{Offset, TimeZone};
    use serde_json::{Map, Value, json};
    use solstone_core_journal_io::JournalRoot;
    use solstone_core_journal_io::operational_log::{OplogFormat, create_oplog_at};
    use solstone_core_journal_io::paths::SegmentLayout;
    use solstone_core_retention::Target;
    use solstone_core_retention::archive_proof::{
        AcceptedProcessingObservation, ArchiveFileProof, OffloadOffer, OffloadProof,
    };
    use solstone_core_retention::marks::{
        Failure, Mark, MarkId, MarkState, Proposal, Register, RemovalClass, load,
    };
    use solstone_core_retention::policy::{policy_from_journal_config, policy_would_release};
    use solstone_core_retention::receipt::{NotRemoved, Outcome, RunHalt, TargetOutcome};

    #[test]
    fn policy_translation_matches_keep_days_processed_and_stream_overrides() {
        let config = json!({
            "retention": {
                "raw_media": "days", "raw_media_days": 3,
                "raw_media_minimum_days": -7,
                "per_stream": {
                    "keep": {"raw_media": "keep"},
                    "processed": {"raw_media": "processed"},
                    "bad": 1
                }
            }
        });
        let policy = policy_from_journal_config(&object(config));
        assert_eq!(policy.default_rule.period.unwrap().0, 3);
        assert!(policy.rule_for("keep").period.is_none());
        assert_eq!(policy.rule_for("processed").period.unwrap().0, 0);
        assert_eq!(policy.minimum_age.0, 0);
        assert!(policy_would_release(&policy));
    }

    #[test]
    fn invalid_days_keep_and_config_days_reject_bool_and_nonpositive() {
        let config = json!({
            "retention": {"raw_media": "days", "raw_media_days": 0, "empty_audio": "keep"}
        });
        let policy = policy_from_journal_config(&object(config));
        assert!(!policy_would_release(&policy));
        assert_eq!(positive_config_days(&json!(30)), Some(30));
        assert_eq!(positive_config_days(&json!(true)), None);
        assert_eq!(positive_config_days(&json!(0)), None);
    }

    #[test]
    fn keep_journal_with_no_empty_audio_does_not_create_a_mark_register() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::create_dir_all(journal.path().join("chronicle")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            b"{\"retention\": {\"raw_media\": \"keep\"}}",
        )
        .unwrap();
        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                now: utc(2026, 3, 2, 1, 0, 0),
                zone: TimeZone::UTC,
            },
        );
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.contains("new items: 0"));
        assert!(result.stdout.contains("standing total: 0"));
        assert!(!journal.path().join("health/retention-marks.json").exists());
    }

    #[test]
    fn mark_raw_takes_its_day_in_the_zone_it_is_given() {
        // The routine reads its day in `HealthServices::zone`, which production
        // fills with the owner zone; it does not reread the config file itself.
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "identity": {"timezone": "Asia/Tokyo"},
                "retention": {"raw_media": "days", "raw_media_days": 1}
            }),
        );
        write_proven_segment(journal.path(), "20260301", "field.audio", "070000_17");
        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                // This is Mar 1 in Los Angeles and Mar 2 in configured Tokyo.
                now: utc(2026, 3, 2, 1, 30, 0),
                zone: solstone_core_time::zone("America/Los_Angeles").unwrap(),
            },
        );
        assert_eq!(result.exit_code, 0);
        assert_eq!(
            result.stdout,
            "mark-raw: new items: 0.\n  standing total: 0.\n"
        );
    }

    #[test]
    fn mark_raw_reports_only_new_marks_and_keeps_the_full_standing_total() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({"retention": {"raw_media": "days", "raw_media_days": 7}}),
        );
        write_proven_segment(journal.path(), "20260130", "first.audio", "070000_17");
        let services = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let first = run("health:mark-raw", &[], journal.path(), &services);
        assert_eq!(first.exit_code, 0);
        assert!(
            first
                .stdout
                .starts_with("mark-raw: new items: 1.\n  standing total: 1.")
        );
        assert_eq!(
            load(journal.path())
                .unwrap()
                .marks
                .values()
                .next()
                .unwrap()
                .proposal
                .reason,
            "policy eligibility: Eligible { anchor: Captured, age_days: 30, period: Days(7) }"
        );
        let first_id = mark_ids_from_output(&first.stdout).pop().unwrap();

        // A second stream becomes eligible after the first register reconciliation.
        write_proven_segment(journal.path(), "20260130", "second.audio", "070000_17");
        let second = run("health:mark-raw", &[], journal.path(), &services);
        assert_eq!(second.exit_code, 0);
        assert!(
            second
                .stdout
                .starts_with("mark-raw: new items: 1.\n  standing total: 2.")
        );
        let second_ids = mark_ids_from_output(&second.stdout);
        assert_eq!(second_ids.len(), 1);
        assert_ne!(second_ids[0], first_id);
    }

    #[test]
    fn prune_argument_validation_matches_manual_and_argparse_branches() {
        let journal = tempfile::tempdir().unwrap();
        let services = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let zero = run(
            "health:prune-logs",
            &["--days".to_owned(), "0".to_owned()],
            journal.path(),
            &services,
        );
        assert_eq!(zero.exit_code, 1);
        assert_eq!(
            zero.stderr,
            "prune-logs: --days must be a positive integer\n"
        );
        let text = run(
            "health:prune-logs",
            &["--days".to_owned(), "nope".to_owned()],
            journal.path(),
            &services,
        );
        assert_eq!(text.exit_code, 2);
        assert!(
            text.stderr
                .starts_with("usage: solstone journal maintenance run health:prune-logs")
        );
    }

    #[test]
    fn disabled_prune_short_circuits_before_any_retention_work() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(journal.path().join("config")).unwrap();
        std::fs::write(
            journal.path().join("config/journal.json"),
            b"{\"retention\": {\"journal_logs\": {\"enabled\": false}}}",
        )
        .unwrap();
        let result = run(
            "health:prune-logs",
            &[],
            journal.path(),
            &HealthServices {
                now: utc(2026, 3, 2, 1, 0, 0),
                zone: TimeZone::UTC,
            },
        );
        assert_eq!(result.exit_code, 0);
        assert_eq!(result.stdout, "prune-logs: disabled\n");
        assert!(!journal.path().join("health").exists());
    }

    #[test]
    fn prune_dry_run_only_plans_and_execute_uses_the_retention_door() {
        let journal = tempfile::tempdir().unwrap();
        let token = journal.path().join("tokens/20200101.jsonl");
        std::fs::create_dir_all(token.parent().unwrap()).unwrap();
        std::fs::write(&token, b"old token log\n").unwrap();
        let services = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let dry_run = run(
            "health:prune-logs",
            &["--dry-run".to_owned()],
            journal.path(),
            &services,
        );
        assert_eq!(dry_run.exit_code, 0);
        assert!(
            dry_run
                .stdout
                .starts_with("prune-logs: would prune 1 operational-log file(s)")
        );
        assert!(token.exists());

        let executed = run("health:prune-logs", &[], journal.path(), &services);
        assert_eq!(executed.exit_code, 0);
        assert!(
            executed
                .stdout
                .starts_with("prune-logs: pruned 1 operational-log file(s)")
        );
        assert!(!token.exists());
    }

    #[test]
    fn pruning_indexed_logs_queues_the_removed_paths_under_a_held_writer() {
        let journal = tempfile::tempdir().unwrap();
        let expected = [
            "config/actions/20200101.jsonl",
            "facets/work/logs/20200101.jsonl",
        ];
        for rel in expected {
            let path = journal.path().join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(
                path,
                "{\"timestamp\":\"2020-01-01T00:00:00Z\",\"action\":\"kestrel\"}\n",
            )
            .unwrap();
        }
        solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        let lease = solstone_core_journal_io::hold_lock(
            solstone_core_indexer_store::db::db_path(journal.path()),
            Default::default(),
        )
        .unwrap();
        let services = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let result = run("health:prune-logs", &[], journal.path(), &services);
        assert_eq!(result.exit_code, 0, "{}", result.stderr);
        assert_eq!(
            solstone_core_indexer_todo::inspect(journal.path())
                .unwrap()
                .keys,
            expected
        );
        drop(lease);
        assert_eq!(
            solstone_core_indexer_store::todo::drain(journal.path(), Default::default())
                .unwrap()
                .failed,
            0
        );
        let conn = solstone_core_indexer_store::open_index_reader(journal.path()).unwrap();
        let count: i64 = conn
            .query_row(
                "SELECT count(*) FROM chunks WHERE chunks MATCH 'kestrel'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
        let check = solstone_core_indexer_store::scan::scan_journal(journal.path(), false).unwrap();
        assert_eq!((check.indexed, check.removed), (0, 0));
    }

    #[test]
    fn prune_logs_measures_the_window_from_the_day_in_the_zone_it_is_given() {
        let journal = tempfile::tempdir().unwrap();
        let token = journal.path().join("tokens/20260130.jsonl");
        std::fs::create_dir_all(token.parent().unwrap()).unwrap();
        std::fs::write(&token, b"token log at the window edge\n").unwrap();
        // 01:00 UTC on Mar 2 is the evening of Mar 1 in Denver, so a 30-day
        // window still reaches back to Jan 30 there.
        let now = utc(2026, 3, 2, 1, 0, 0);
        let evening = run(
            "health:prune-logs",
            &[],
            journal.path(),
            &HealthServices {
                now,
                zone: solstone_core_time::zone("America/Denver").unwrap(),
            },
        );
        assert_eq!(evening.exit_code, 0);
        assert!(token.exists(), "a day inside the local window is kept");

        let next_day = run(
            "health:prune-logs",
            &[],
            journal.path(),
            &HealthServices {
                now,
                zone: TimeZone::UTC,
            },
        );
        assert_eq!(next_day.exit_code, 0);
        assert!(!token.exists(), "the same file ages out once the day turns");
    }

    #[test]
    fn prune_logs_plans_and_removes_released_canonical_oplogs() {
        let journal = tempfile::tempdir().unwrap();
        let instant = solstone_core_time::at_offset(utc(2026, 1, 1, 12, 0, 0), Offset::UTC);
        let leaf = {
            let writer = create_oplog_at(
                JournalRoot::open(journal.path()).unwrap(),
                "source",
                "run",
                OplogFormat::Log,
                &instant,
            )
            .unwrap();
            writer.leaf_name().to_owned()
        };
        let path = journal.path().join("chronicle/20260101/health").join(&leaf);
        // Last written on the day it was opened, so it is old by its write too.
        std::fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(std::time::SystemTime::try_from(instant.timestamp()).unwrap())
            .unwrap();
        let services = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };

        let dry_run = run(
            "health:prune-logs",
            &["--dry-run".to_owned()],
            journal.path(),
            &services,
        );
        assert_eq!(dry_run.exit_code, 0);
        assert!(
            dry_run
                .stdout
                .contains("would prune 1 operational-log file(s)")
        );
        assert!(dry_run.stdout.contains("oplog_retention: 1 file(s)"));
        assert!(path.exists(), "dry-run keeps the planned oplog");

        let executed = run("health:prune-logs", &[], journal.path(), &services);
        assert_eq!(executed.exit_code, 0);
        assert!(executed.stdout.contains("pruned 1 operational-log file(s)"));
        assert!(executed.stdout.contains("oplog_retention: 1 file(s)"));
        assert!(
            !path.exists(),
            "the daily health routine removed the planned oplog"
        );
    }

    #[test]
    fn prune_logs_refusal_uses_the_reference_stderr_without_a_breakdown() {
        let outcome = Outcome {
            targets: vec![TargetOutcome {
                target: Target {
                    day: String::new(),
                    stream: String::new(),
                    dir: "tokens".to_owned(),
                },
                removed: Vec::new(),
                not_removed: vec![NotRemoved {
                    entry: "tokens/20260101.jsonl".to_owned(),
                    reason: "the log entry could not be removed: permission denied".to_owned(),
                    staged: None,
                }],
                post_commit_failure: None,
            }],
            halted: None,
        };
        let result = prune_refused(crate::copy::Output::canonical(), &outcome);
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.is_empty());
        assert_eq!(
            result.stderr,
            "prune-logs: some logs could not be pruned: tokens/20260101.jsonl: the log entry could not be removed: permission denied\n"
        );
        assert!(!result.stderr.contains("cutoff="));
        assert!(!result.stderr.contains("pruned "));
    }

    #[test]
    fn prune_logs_halted_without_named_entries_uses_the_reference_fallback() {
        let outcome = Outcome {
            targets: Vec::new(),
            halted: Some(RunHalt {
                reason: "fixture halt".to_owned(),
            }),
        };
        let result = prune_refused(crate::copy::Output::canonical(), &outcome);
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.is_empty());
        assert_eq!(
            result.stderr,
            "prune-logs: some logs could not be pruned: the retention tool refused without naming an entry.\n"
        );
    }

    fn write_config(journal: &std::path::Path, config: Value) {
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(journal.join("config/journal.json"), config.to_string()).unwrap();
    }

    fn write_proven_segment(journal: &std::path::Path, day: &str, stream: &str, dir: &str) {
        let segment = journal.join("chronicle").join(day).join(stream).join(dir);
        std::fs::create_dir_all(&segment).unwrap();
        let raw = b"the owner's recording";
        std::fs::write(segment.join("audio.flac"), raw).unwrap();
        let header = json!({
            "segment": dir,
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "analyzed",
                "reason_code": "ok",
                "handler": "transcribe",
                "attempted_at": "2026-02-28T00:00:00Z",
                "input_size": raw.len(),
            }
        });
        std::fs::write(
            segment.join("audio.jsonl"),
            format!("{header}\n{{\"start\":0.0,\"text\":\"hello\"}}\n"),
        )
        .unwrap();
    }

    fn seed_empty_terminal_on(
        journal: &std::path::Path,
        day: &str,
        stream: &str,
        dir: &str,
    ) -> std::path::PathBuf {
        let segment = journal.join("chronicle").join(day).join(stream).join(dir);
        std::fs::create_dir_all(&segment).unwrap();
        let raw = b"raw";
        std::fs::write(segment.join("audio.flac"), raw).unwrap();
        let header = json!({
            "segment": dir,
            "_solstone_processing": {
                "schema": "solstone.processing.v1",
                "state": "empty",
                "reason_code": "no_decodable_audio",
                "handler": "transcribe",
                "attempted_at": "2026-03-01T00:00:00Z",
                "input_size": raw.len(),
            }
        });
        std::fs::write(segment.join("audio.jsonl"), format!("{header}\n")).unwrap();
        segment
    }

    #[test]
    fn unreleasing_journal_reconciles_existing_marked_raw_release_marks() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "keep", "empty_audio": "keep"}
            }),
        );
        let target = Target {
            day: "20260301".to_owned(),
            stream: "field.audio".to_owned(),
            dir: "070000_17".to_owned(),
        };
        let names = vec!["audio.flac".to_owned()];
        let now = utc(2026, 3, 2, 1, 0, 0);
        solstone_core_retention::marks::reconcile(
            journal.path(),
            RemovalClass::PolicyRawRelease,
            &[(
                target,
                solstone_core_retention::marks::Proposal {
                    bytes: 100,
                    reason: "initial mark".to_owned(),
                    names,
                },
            )],
            now,
        )
        .unwrap();
        let before = load(journal.path()).unwrap();
        assert_eq!(before.marks.len(), 1);

        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                now,
                zone: TimeZone::UTC,
            },
        );
        assert_eq!(result.exit_code, 0);
        assert_eq!(
            result.stdout,
            "mark-raw: your retention settings keep all original media.\n"
        );
        let after = load(journal.path()).unwrap();
        assert!(after.marks.is_empty());
    }

    /// The register moves to version 2 with its first offload offer and stays
    /// there, also once no offer is left in it.
    fn save_register(journal: &std::path::Path, version: u32, marks: &[&Mark]) {
        let register = Register {
            version,
            marks: marks
                .iter()
                .map(|mark| (mark.id.clone(), (*mark).clone()))
                .collect(),
        };
        std::fs::create_dir_all(journal.join("health")).unwrap();
        std::fs::write(
            journal.join("health/retention-marks.json"),
            serde_json::to_vec(&register).unwrap(),
        )
        .unwrap();
        assert_eq!(load(journal).unwrap(), register);
    }

    fn standing_mark(class: RemovalClass, dir: &str) -> Mark {
        let target = Target {
            day: "20260130".to_owned(),
            stream: "field.audio".to_owned(),
            dir: dir.to_owned(),
        };
        let proposal = Proposal {
            bytes: 3,
            reason: "initial mark".to_owned(),
            names: vec!["audio.flac".to_owned()],
        };
        let offload = (class == RemovalClass::OffloadRawRelease).then(|| {
            OffloadOffer::new(OffloadProof {
                journal_id: "native-root-v1:unix:0000000000000001:0000000000000002".to_owned(),
                manifest_id: "manifest".to_owned(),
                target: target.clone(),
                layout: SegmentLayout::Named,
                repository_id: "a".repeat(64),
                snapshot_id: "b".repeat(64),
                files: vec![ArchiveFileProof {
                    witness_id: "witness".to_owned(),
                    name: "audio.flac".to_owned(),
                    bytes: 3,
                    sha256: "c".repeat(64),
                    archive_path: "/stage/audio.flac".to_owned(),
                    processing: AcceptedProcessingObservation {
                        record: None,
                        has_analysis_row: true,
                    },
                }],
            })
            .unwrap()
        });
        Mark {
            id: MarkId::derive(class, &target, &proposal.names),
            class,
            target,
            marked_at: "2026-02-01T00:00:00Z".to_owned(),
            proposal,
            state: MarkState::Marked,
            offload,
        }
    }

    #[test]
    fn mark_raw_proposes_originals_beside_offload_offers() {
        // The ordinary case: a file with a backup copy that the policy also proposes.
        let offer = standing_mark(RemovalClass::OffloadRawRelease, "070000_17");
        for (case, version, standing) in [
            ("version 1", 1, None),
            ("version 2 with no offer left", 2, None),
            ("version 2 with a live offer", 2, Some(&offer)),
        ] {
            let journal = tempfile::tempdir().unwrap();
            write_config(
                journal.path(),
                json!({"retention": {"raw_media": "days", "raw_media_days": 7}}),
            );
            write_proven_segment(journal.path(), "20260130", "field.audio", "070000_17");
            save_register(journal.path(), version, standing.as_slice());

            let result = run(
                "health:mark-raw",
                &[],
                journal.path(),
                &HealthServices {
                    now: utc(2026, 3, 2, 1, 0, 0),
                    zone: TimeZone::UTC,
                },
            );

            assert_eq!(result.exit_code, 0, "{case}: {}", result.stderr);
            let register = load(journal.path()).unwrap();
            assert_eq!(register.version, version, "{case}");
            assert_eq!(register.marks.get(&offer.id), standing, "{case}");
            let proposed = register
                .marks
                .values()
                .filter(|mark| mark.class == RemovalClass::PolicyRawRelease)
                .map(|mark| mark.target.dir.as_str())
                .collect::<Vec<_>>();
            assert_eq!(proposed, ["070000_17"], "{case}");
        }
    }

    /// Nothing proposed for a day that can't be read is no reason to withdraw
    /// what was proposed there before.
    #[cfg(unix)]
    #[test]
    fn mark_raw_keeps_marks_on_a_day_it_cannot_read() {
        use std::os::unix::fs::PermissionsExt;
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({"retention": {"raw_media": "days", "raw_media_days": 7}}),
        );
        write_proven_segment(journal.path(), "20260130", "field.audio", "070000_17");
        let standing = standing_mark(RemovalClass::PolicyRawRelease, "070000_17");
        save_register(journal.path(), 2, &[&standing]);
        let day = journal.path().join("chronicle/20260130");
        std::fs::set_permissions(&day, std::fs::Permissions::from_mode(0o000)).unwrap();

        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                now: utc(2026, 3, 2, 1, 0, 0),
                zone: TimeZone::UTC,
            },
        );
        std::fs::set_permissions(&day, std::fs::Permissions::from_mode(0o755)).unwrap();

        assert_eq!(result.exit_code, 0, "{}", result.stderr);
        let register = load(journal.path()).unwrap();
        assert_eq!(register.marks.values().collect::<Vec<_>>(), [&standing]);
    }

    #[test]
    fn keep_all_withdraws_policy_marks_beside_offload_offers() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({"retention": {"raw_media": "keep", "empty_audio": "keep"}}),
        );
        let offer = standing_mark(RemovalClass::OffloadRawRelease, "080000_17");
        let policy = standing_mark(RemovalClass::PolicyRawRelease, "070000_17");
        save_register(journal.path(), 2, &[&offer, &policy]);

        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                now: utc(2026, 3, 2, 1, 0, 0),
                zone: TimeZone::UTC,
            },
        );

        assert_eq!(result.exit_code, 0, "{}", result.stderr);
        let register = load(journal.path()).unwrap();
        assert_eq!(register.version, 2);
        assert_eq!(register.marks.values().collect::<Vec<_>>(), [&offer]);
    }

    #[test]
    fn unreleasing_journal_without_marks_does_not_create_register_file() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "keep", "empty_audio": "keep"}
            }),
        );
        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                now: utc(2026, 3, 2, 1, 0, 0),
                zone: TimeZone::UTC,
            },
        );
        assert_eq!(result.exit_code, 0);
        assert_eq!(
            result.stdout,
            "mark-raw: your retention settings keep all original media.\n"
        );
        assert!(!journal.path().join("health/retention-marks.json").exists());
    }

    #[test]
    fn mark_raw_preserves_empty_audio_when_preserve_all_is_true() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "transcribe": {"preserve_all": true},
                "retention": {"raw_media": "processed", "empty_audio": "processed"}
            }),
        );
        seed_empty_terminal_on(journal.path(), "20260301", "field.audio", "070000_17");

        let services = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let result = run("health:mark-raw", &[], journal.path(), &services);
        assert_eq!(result.exit_code, 0);
        let register = load(journal.path()).unwrap();
        assert_eq!(register.marks.len(), 0);
    }

    #[test]
    fn mark_raw_marks_empty_audio_when_preserve_all_is_absent() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "processed", "empty_audio": "processed"}
            }),
        );
        seed_empty_terminal_on(journal.path(), "20260301", "field.audio", "070000_17");

        let services = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let result = run("health:mark-raw", &[], journal.path(), &services);
        assert_eq!(result.exit_code, 0);
        assert!(result.stdout.contains("new items: 1"));
        let register = load(journal.path()).unwrap();
        assert_eq!(register.marks.len(), 1);
        let mark = register.marks.values().next().unwrap();
        assert_eq!(mark.proposal.names, vec!["audio.flac"]);
    }

    #[test]
    fn unreleasing_journal_with_malformed_register_returns_error_and_preserves_bytes() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "keep", "empty_audio": "keep"}
            }),
        );
        let health_dir = journal.path().join("health");
        std::fs::create_dir_all(&health_dir).unwrap();
        let marks_path = health_dir.join("retention-marks.json");
        let malformed_bytes = b"not valid json {{{";
        std::fs::write(&marks_path, malformed_bytes).unwrap();

        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                now: utc(2026, 3, 2, 1, 0, 0),
                zone: TimeZone::UTC,
            },
        );
        assert_ne!(result.exit_code, 0);
        let current_bytes = std::fs::read(&marks_path).unwrap();
        assert_eq!(current_bytes, malformed_bytes);
    }

    #[test]
    fn keep_keep_with_no_register_leaves_health_directory_nonexistent() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "keep", "empty_audio": "keep"}
            }),
        );
        let result = run(
            "health:mark-raw",
            &[],
            journal.path(),
            &HealthServices {
                now: utc(2026, 3, 2, 1, 0, 0),
                zone: TimeZone::UTC,
            },
        );
        assert_eq!(result.exit_code, 0);
        assert_eq!(
            result.stdout,
            "mark-raw: your retention settings keep all original media.\n"
        );
        assert!(!journal.path().join("health").exists());
    }

    #[test]
    fn keep_keep_reconciles_marked_and_preserves_failed_policy_raw_release_marks() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "processed", "empty_audio": "processed"}
            }),
        );
        let segment =
            seed_empty_terminal_on(journal.path(), "20260301", "field.audio", "070000_17");

        let services_day2 = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let result1 = run("health:mark-raw", &[], journal.path(), &services_day2);
        assert_eq!(result1.exit_code, 0);
        assert!(result1.stdout.contains("new items: 1"));

        let register1 = load(journal.path()).unwrap();
        assert_eq!(register1.marks.len(), 1);

        let fail_target = Target {
            day: "20260301".to_owned(),
            stream: "field.audio".to_owned(),
            dir: "080000_17".to_owned(),
        };
        let fail_names = vec!["audio.flac".to_owned()];
        let first_mark = register1.marks.values().next().unwrap();
        solstone_core_retention::marks::reconcile(
            journal.path(),
            RemovalClass::PolicyRawRelease,
            &[
                (first_mark.target.clone(), first_mark.proposal.clone()),
                (
                    fail_target.clone(),
                    solstone_core_retention::marks::Proposal {
                        bytes: 3,
                        reason: "fail test".to_owned(),
                        names: fail_names.clone(),
                    },
                ),
            ],
            services_day2.now,
        )
        .unwrap();
        solstone_core_retention::marks::record_failure(
            journal.path(),
            RemovalClass::PolicyRawRelease,
            &fail_target,
            &fail_names,
            Failure {
                reason: "permission denied".to_owned(),
                at: String::new(),
                staged: None,
            },
            services_day2.now,
        )
        .unwrap();

        let register_with_failed = load(journal.path()).unwrap();
        assert_eq!(register_with_failed.marks.len(), 2);

        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "keep", "empty_audio": "keep"}
            }),
        );

        let services_day3 = HealthServices {
            now: utc(2026, 3, 3, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let result2 = run("health:mark-raw", &[], journal.path(), &services_day3);
        assert_eq!(result2.exit_code, 0);
        assert_eq!(
            result2.stdout,
            "mark-raw: your retention settings keep all original media.\n"
        );

        let register2 = load(journal.path()).unwrap();
        assert_eq!(register2.marks.len(), 1);
        let remaining = register2.marks.values().next().unwrap();
        assert_eq!(remaining.target, fail_target);
        assert!(matches!(
            remaining.state,
            solstone_core_retention::marks::MarkState::Failed(_)
        ));
        assert!(segment.join("audio.flac").exists());
    }

    #[test]
    fn headline_migration_marks_empty_audio_under_releasing_config_then_reconciles_on_preserve_all_config()
     {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": {"raw_media": "processed", "empty_audio": "processed"}
            }),
        );
        let segment =
            seed_empty_terminal_on(journal.path(), "20260301", "field.audio", "070000_17");

        let services_day2 = HealthServices {
            now: utc(2026, 3, 2, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let result1 = run("health:mark-raw", &[], journal.path(), &services_day2);
        assert_eq!(result1.exit_code, 0);
        assert!(result1.stdout.contains("new items: 1"));

        let register1 = load(journal.path()).unwrap();
        assert_eq!(register1.marks.len(), 1);

        let fail_target = Target {
            day: "20260301".to_owned(),
            stream: "field.audio".to_owned(),
            dir: "080000_17".to_owned(),
        };
        let fail_names = vec!["audio.flac".to_owned()];
        let first_mark = register1.marks.values().next().unwrap();
        solstone_core_retention::marks::reconcile(
            journal.path(),
            RemovalClass::PolicyRawRelease,
            &[
                (first_mark.target.clone(), first_mark.proposal.clone()),
                (
                    fail_target.clone(),
                    solstone_core_retention::marks::Proposal {
                        bytes: 3,
                        reason: "fail test".to_owned(),
                        names: fail_names.clone(),
                    },
                ),
            ],
            services_day2.now,
        )
        .unwrap();
        solstone_core_retention::marks::record_failure(
            journal.path(),
            RemovalClass::PolicyRawRelease,
            &fail_target,
            &fail_names,
            Failure {
                reason: "permission denied".to_owned(),
                at: String::new(),
                staged: None,
            },
            services_day2.now,
        )
        .unwrap();

        let register_with_failed = load(journal.path()).unwrap();
        assert_eq!(register_with_failed.marks.len(), 2);
        let has_marked = register_with_failed
            .marks
            .values()
            .any(|m| matches!(m.state, solstone_core_retention::marks::MarkState::Marked));
        assert!(has_marked, "Marked must be present immediately before run");

        // Headline configuration change: preserve_all true + keep + processed
        write_config(
            journal.path(),
            json!({
                "transcribe": {"preserve_all": true},
                "retention": {"raw_media": "keep", "empty_audio": "processed"}
            }),
        );

        let services_day3 = HealthServices {
            now: utc(2026, 3, 3, 1, 0, 0),
            zone: TimeZone::UTC,
        };
        let result2 = run("health:mark-raw", &[], journal.path(), &services_day3);
        assert_eq!(result2.exit_code, 0);
        assert_eq!(
            result2.stdout,
            "mark-raw: your retention settings keep all original media.\n"
        );

        let register2 = load(journal.path()).unwrap();
        assert_eq!(register2.marks.len(), 1);
        let remaining = register2.marks.values().next().unwrap();
        assert_eq!(remaining.target, fail_target);
        assert!(matches!(
            remaining.state,
            solstone_core_retention::marks::MarkState::Failed(_)
        ));
        assert!(segment.join("audio.flac").exists());
    }

    fn mark_ids_from_output(output: &str) -> Vec<&str> {
        output
            .lines()
            .filter_map(|line| line.strip_prefix("  "))
            .filter_map(|line| line.split_once(": policy eligibility:"))
            .map(|(id, _)| id)
            .collect()
    }

    fn object(value: Value) -> Map<String, Value> {
        value.as_object().unwrap().clone()
    }

    fn utc(year: i16, month: i8, day: i8, hour: i8, minute: i8, second: i8) -> Timestamp {
        Offset::UTC
            .to_timestamp(jiff::civil::date(year, month, day).at(hour, minute, second, 0))
            .unwrap()
    }

    struct SeededWorkRetry {
        class1: std::path::PathBuf,
        class2_old: std::path::PathBuf,
        class2_recent: std::path::PathBuf,
        legacy_lock: std::path::PathBuf,
    }

    fn seed_work_retry_fixtures(journal: &std::path::Path, now_ms: i64) -> SeededWorkRetry {
        use solstone_core_journal_io::{JsonWriteOptions, write_json};
        use solstone_core_system::work_retry::Unit;

        let dir = journal.join("health/work-retry");
        std::fs::create_dir_all(&dir).unwrap();

        let write_rec = |segment: &str, reason: &str, failure_count: u32, first_ms: Option<i64>| {
            let unit = Unit::Segment {
                day: "20260301".into(),
                stream: "desktop".into(),
                segment: segment.into(),
                talent: "documents".into(),
                direct: false,
            };
            let id = unit.id().unwrap();
            let path = dir.join(format!("{id}.json"));
            let value = json!({
                "version": 1,
                "unit": unit,
                "held": false,
                "reason": reason,
                "input": "input-a",
                "owner": null,
                "consumed": ["input:input-a"],
                "attempt": null,
                "failure_count": failure_count,
                "first_failure_ms": first_ms,
            });
            write_json(&path, &value, JsonWriteOptions::default()).unwrap();
            path
        };

        let class1 = write_rec("100000_60", "floor_failed", 0, None);
        let class2_old = write_rec(
            "100100_60",
            "talent_unfinished",
            1,
            Some(now_ms - 86_400_000),
        );
        let class2_recent = write_rec(
            "100200_60",
            "talent_unfinished",
            1,
            Some(now_ms - 86_400_000 + 1),
        );
        let legacy_lock = dir.join(format!("{}.json.lock", "a".repeat(64)));
        std::fs::write(&legacy_lock, b"").unwrap();
        SeededWorkRetry {
            class1,
            class2_old,
            class2_recent,
            legacy_lock,
        }
    }

    #[test]
    fn prune_logs_retires_inert_work_retry_with_injected_clock_even_when_retention_disabled() {
        let journal = tempfile::tempdir().unwrap();
        write_config(
            journal.path(),
            json!({
                "retention": { "journal_logs": { "enabled": false, "days": 14 } }
            }),
        );
        // Fixed past timestamp far below wall clock so wall-clock fallback would misclassify.
        let services = HealthServices {
            now: utc(2024, 6, 15, 12, 0, 0),
            zone: TimeZone::UTC,
        };
        let seeded = seed_work_retry_fixtures(journal.path(), services.now.as_millisecond());

        let result = run("health:prune-logs", &[], journal.path(), &services);
        assert_eq!(result.exit_code, 0);
        assert_eq!(result.stdout, "prune-logs: disabled\n");
        assert!(!seeded.class1.exists());
        assert!(!seeded.class2_old.exists());
        assert!(
            seeded.class2_recent.is_file(),
            "Class 2 record aged 24h - 1ms relative to services.now must be preserved"
        );
        assert!(!seeded.legacy_lock.exists());
    }

    #[test]
    fn prune_logs_skips_work_retry_cleanup_on_dry_run_invalid_args_and_failed_prune() {
        let services = HealthServices {
            now: utc(2026, 3, 2, 12, 0, 0),
            zone: TimeZone::UTC,
        };

        // 1. --dry-run
        let dry = tempfile::tempdir().unwrap();
        write_config(
            dry.path(),
            json!({"retention": {"journal_logs": {"enabled": true, "days": 14}}}),
        );
        let seeded = seed_work_retry_fixtures(dry.path(), services.now.as_millisecond());
        let dry_res = run(
            "health:prune-logs",
            &["--dry-run".to_owned()],
            dry.path(),
            &services,
        );
        assert_eq!(dry_res.exit_code, 0);
        assert!(
            seeded.class1.is_file() && seeded.class2_old.is_file() && seeded.legacy_lock.is_file()
        );

        // 2. Invalid CLI arguments (--days 0 and --unknown)
        for bad_args in [
            vec!["--days".to_owned(), "0".to_owned()],
            vec!["--unknown".to_owned()],
        ] {
            let bad = tempfile::tempdir().unwrap();
            write_config(
                bad.path(),
                json!({"retention": {"journal_logs": {"enabled": true, "days": 14}}}),
            );
            let seeded = seed_work_retry_fixtures(bad.path(), services.now.as_millisecond());
            let res = run("health:prune-logs", &bad_args, bad.path(), &services);
            assert_ne!(res.exit_code, 0);
            assert!(
                seeded.class1.is_file()
                    && seeded.class2_old.is_file()
                    && seeded.legacy_lock.is_file()
            );
        }

        // 3. Failed prune_logs (malformed config/journal.json -> prune_unavailable on stderr)
        let corrupt = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(corrupt.path().join("config")).unwrap();
        std::fs::write(corrupt.path().join("config/journal.json"), "{broken").unwrap();
        let seeded = seed_work_retry_fixtures(corrupt.path(), services.now.as_millisecond());
        let corrupt_res = run("health:prune-logs", &[], corrupt.path(), &services);
        assert!(!corrupt_res.stderr.is_empty());
        assert!(
            seeded.class1.is_file() && seeded.class2_old.is_file() && seeded.legacy_lock.is_file()
        );
    }

    #[test]
    fn prune_logs_mid_sweep_cancellation_halts_remaining_work_retry_and_subsequent_self_heal_passes()
     {
        let services = HealthServices {
            now: utc(2026, 3, 2, 12, 0, 0),
            zone: TimeZone::UTC,
        };

        let seed_journal = || {
            let journal = tempfile::tempdir().unwrap();
            write_config(
                journal.path(),
                json!({"retention": {"journal_logs": {"enabled": false, "days": 14}}}),
            );
            // Seed 4 inert work-retry records.
            let dir = journal.path().join("health/work-retry");
            std::fs::create_dir_all(&dir).unwrap();
            for idx in 0..4 {
                let unit = solstone_core_system::work_retry::Unit::Segment {
                    day: "20260301".into(),
                    stream: "desktop".into(),
                    segment: format!("10000{idx}_60"),
                    talent: "documents".into(),
                    direct: false,
                };
                let id = unit.id().unwrap();
                solstone_core_journal_io::write_json(
                    dir.join(format!("{id}.json")),
                    &json!({
                        "version": 1,
                        "unit": unit,
                        "held": false,
                        "reason": "floor_failed",
                        "input": "input-a",
                        "owner": null,
                        "consumed": ["input:input-a"],
                        "attempt": null,
                        "failure_count": 0,
                        "first_failure_ms": null,
                    }),
                    solstone_core_journal_io::JsonWriteOptions::default(),
                )
                .unwrap();
            }
            // Seed a repairable downstream stream-tail target (marker without streams/phone.json).
            let marker_dir = journal.path().join("chronicle/20260301/phone/120000_60");
            std::fs::create_dir_all(&marker_dir).unwrap();
            std::fs::write(
                marker_dir.join("stream.json"),
                r#"{"stream":"phone","seq":1}"#,
            )
            .unwrap();
            journal
        };

        // Entry-cancelled checkpoint skips self_heal entirely.
        let at_entry = seed_journal();
        let res = super::run_checked(
            "health:prune-logs",
            &[],
            at_entry.path(),
            &services,
            &|| Err("cancelled".into()),
        );
        assert_eq!(res.exit_code, 0);
        assert_eq!(
            std::fs::read_dir(at_entry.path().join("health/work-retry"))
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
                .count(),
            4
        );
        assert!(!at_entry.path().join("streams/phone.json").exists());

        // Mid-sweep cancellation after removing the first record halts remaining records
        // AND prevents subsequent self_heal passes (heal_stream_tails) from running.
        let mid_sweep = seed_journal();
        let mid_res = super::run_checked(
            "health:prune-logs",
            &[],
            mid_sweep.path(),
            &services,
            &|| {
                let remaining = std::fs::read_dir(mid_sweep.path().join("health/work-retry"))
                    .unwrap()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
                    .count();
                if remaining < 4 {
                    Err("mid-sweep-stop".into())
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(mid_res.exit_code, 0);
        let remaining_after = std::fs::read_dir(mid_sweep.path().join("health/work-retry"))
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
            .count();
        assert!(
            (1..4).contains(&remaining_after),
            "expected partial halt, remaining={remaining_after}"
        );
        assert!(
            !mid_sweep.path().join("streams/phone.json").exists(),
            "subsequent heal_stream_tails pass must not run after mid-sweep cancellation"
        );

        // Positive twin: without cancellation, all 4 records are removed AND heal_stream_tails runs.
        let uncancelled = seed_journal();
        let ok_res = run("health:prune-logs", &[], uncancelled.path(), &services);
        assert_eq!(ok_res.exit_code, 0);
        assert_eq!(
            std::fs::read_dir(uncancelled.path().join("health/work-retry"))
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().to_str().is_some_and(|n| n.ends_with(".json")))
                .count(),
            0
        );
        assert!(
            uncancelled.path().join("streams/phone.json").is_file(),
            "positive twin must confirm heal_stream_tails repairs the seeded stream when uncancelled"
        );
    }
}
