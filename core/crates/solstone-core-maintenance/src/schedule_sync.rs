// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read-only maintenance schedule status and additive schedule synchronization.

use crate::copy::Output;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_journal_io::durability::{ArtifactId, DurableRead, read_json_durable};
use solstone_core_system::schedule::{
    ScheduleMutation, initialize_schedule_config, mutate_schedule_entries,
};

use crate::registry::{Cadence, RoutineDescriptor};

const MAINTENANCE_PREFIX: &str = "maintenance:";
const RETIRED_ENTRIES: &[&str] = &[
    "maintenance:health:release-raw",
    "maintenance:timeline:rollup",
    "maintenance:timeline:rollup-day",
    "maintenance:timeline:rollup-master",
    "owner:source:audio",
    "owner:source:obsidian",
    "sync:audio",
    "sync:obsidian",
];

/// Limits that were raised, and what they shipped as before. The limit is saved
/// in each journal, so an update has to raise it there too. One the owner set
/// stays.
const RAISED_LIMITS: &[(&str, &str)] = &[("backup:verify", "90m")];

/// A routine's relationship to its generated schedule entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleStatus {
    Missing,
    Synced,
    Divergent,
    Disabled,
    /// This host never schedules the routine; see [`host_unscheduled`].
    NotHere,
}

impl ScheduleStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Synced => "synced",
            Self::Divergent => "divergent",
            Self::Disabled => "disabled",
            Self::NotHere => "n/a",
        }
    }
}

/// The list/sync status for one registered routine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutineStatus<'a> {
    pub descriptor: &'a RoutineDescriptor,
    pub status: ScheduleStatus,
}

/// Summary emitted by maintenance schedule synchronization.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncSummary {
    pub removed: Vec<String>,
    pub added: Vec<String>,
    pub synced: Vec<String>,
    pub divergent: Vec<String>,
    pub disabled: Vec<String>,
}

/// Routines this host never schedules. Mobile offload uses the embedded owned
/// leaf; other hosts require the installed producer.
/// Sync does not add these entries and removes one
/// already present, so the scheduler never records a daily failure for work
/// that does not run.
pub fn host_unscheduled() -> &'static [&'static str] {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        &["faces:reconcile", "faces:backfill"]
    } else if solstone_core_offload::cli_run::PRODUCER_SUPPORTED {
        &[]
    } else {
        &["backup:offload"]
    }
}

/// The journal-local schedules configuration path.
pub fn schedules_path(journal: &Path) -> std::path::PathBuf {
    journal.join("config/schedules.json")
}

/// Read and classify every routine against the raw schedule map.
pub fn statuses<'a>(
    path: &Path,
    routines: &'a [RoutineDescriptor],
) -> Result<Vec<RoutineStatus<'a>>, String> {
    let raw = read_raw_schedules(Output::canonical(), path)?;
    Ok(classify(routines, &raw, host_unscheduled()))
}

/// Render the reference maintenance routine list.
pub fn render_list(path: &Path, routines: &[RoutineDescriptor]) -> Result<String, String> {
    render_list_in(Output::canonical(), path, routines)
}

pub(crate) fn render_list_in(
    copy: Output<'_>,
    path: &Path,
    routines: &[RoutineDescriptor],
) -> Result<String, String> {
    if routines.is_empty() {
        return Ok(copy.line("journal.cli.maintenance.list.empty", []));
    }
    let statuses = classify(
        routines,
        &read_raw_schedules(copy, path)?,
        host_unscheduled(),
    );
    let id_width = routines
        .iter()
        .map(|descriptor| descriptor.id.len())
        .max()
        .unwrap_or(2)
        .max(2);
    let mut output = format!(
        "  {:<id_width$}  {:<8}  {:<9}  {:<11}  {}\n",
        copy.message("journal.cli.maintenance.list.heading.id", []),
        copy.message("journal.cli.maintenance.list.heading.every", []),
        copy.message("journal.cli.maintenance.list.heading.status", []),
        copy.message("journal.cli.maintenance.list.heading.runtime", []),
        copy.message("journal.cli.maintenance.list.heading.description", [])
    );
    for item in statuses {
        let descriptor = item.descriptor;
        output.push_str(&format!(
            "  {:<id_width$}  {:<8}  {:<9}  {:<11}  {}\n",
            descriptor.id,
            solstone_core_cli_copy::MessageDetail::window(
                match descriptor.cadence {
                    Cadence::Hourly =>
                        "journal.window.backup.copy.management.retention.labels.hourly",
                    Cadence::Daily =>
                        "journal.window.backup.copy.management.retention.labels.daily",
                    Cadence::Weekly =>
                        "journal.window.backup.copy.management.retention.labels.weekly",
                },
                []
            )
            .render(copy.locale()),
            match item.status {
                ScheduleStatus::Missing =>
                    copy.message("journal.cli.maintenance.list.status.missing", []),
                ScheduleStatus::Synced =>
                    copy.message("journal.cli.maintenance.list.status.synced", []),
                ScheduleStatus::Divergent =>
                    copy.message("journal.cli.maintenance.list.status.divergent", []),
                ScheduleStatus::Disabled =>
                    copy.message("journal.cli.talent.list.tag.disabled", []),
                ScheduleStatus::NotHere =>
                    copy.message("journal.cli.maintenance.list.status.nothere", []),
            },
            descriptor.max_runtime.unwrap_or("-"),
            descriptor.display_description(copy),
        ));
    }
    Ok(output)
}

/// Prune retired schedule entries and add missing generated entries in one
/// locked whole-file transaction.
pub fn sync(path: &Path, routines: &[RoutineDescriptor]) -> Result<SyncSummary, String> {
    sync_in(Output::canonical(), path, routines)
}

pub(crate) fn sync_in(
    copy: Output<'_>,
    path: &Path,
    routines: &[RoutineDescriptor],
) -> Result<SyncSummary, String> {
    sync_at_in(
        copy,
        path,
        routines,
        jiff::Timestamp::now().as_millisecond(),
    )
}

/// Reconcile against the startup clock so every added entry can identify its first eligible mark
/// even when the process stops immediately after the schedules file is published.
pub fn sync_at(
    path: &Path,
    routines: &[RoutineDescriptor],
    now_ms: i64,
) -> Result<SyncSummary, String> {
    sync_at_in(Output::canonical(), path, routines, now_ms)
}

fn sync_at_in(
    copy: Output<'_>,
    path: &Path,
    routines: &[RoutineDescriptor],
    now_ms: i64,
) -> Result<SyncSummary, String> {
    initialize_schedule_config(path).map_err(|error| schedule_detail(copy, error))?;
    mutate_schedule_entries(path, |raw| {
        let mut next = raw.clone();
        let summary = plan_sync(&mut next, routines, host_unscheduled());
        for id in &summary.added {
            next[&schedule_name(id)]["registered_at_ms"] = Value::from(now_ms);
        }
        let changed = next != *raw;
        if changed {
            *raw = next;
        }
        ScheduleMutation {
            changed,
            value: summary,
        }
    })
    .map_err(|error| schedule_detail(copy, error))
}

fn schedule_detail(
    copy: Output<'_>,
    error: solstone_core_system::schedule::ScheduleError,
) -> String {
    use solstone_core_system::schedule::ScheduleError;
    match error {
        ScheduleError::Io(detail) => {
            copy.message("journal.cli.maintenance.schedule.io", [("detail", &detail)])
        }
        ScheduleError::MalformedConfig { path } => copy.message(
            "journal.cli.maintenance.schedule.malformed",
            [("path", &path.display())],
        ),
        ScheduleError::StateShape { path } => copy.message(
            "journal.cli.maintenance.schedule.state.shape",
            [("path", &path.display())],
        ),
        ScheduleError::InvalidMaintenanceTime => {
            copy.message("journal.cli.talent.daily.validation.maintenance.time", [])
        }
        ScheduleError::UnknownMetadataKeys { keys } => copy.message(
            "journal.cli.maintenance.schedule.metadata",
            [("keys", &format!("{keys:?}"))],
        ),
    }
}

/// Match a direct invocation of the retired audio-folder sync command without
/// matching unrelated tools, flag values, or archive/connect/list modes.
#[must_use]
pub fn is_retired_audio_sync_command(command: &[String]) -> bool {
    let Some((program, args)) = command.split_first() else {
        return false;
    };
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let lower_name = name.to_ascii_lowercase();
    let executable = lower_name.strip_suffix(".exe").unwrap_or(&lower_name);
    let (verb, args) = match (executable, args) {
        ("solstone" | "solstone-core-sol", [family, args @ ..]) if family == "journal" => {
            ("importer", strip_journal_verbose(args))
        }
        ("solstone-core-journal", args) => ("importer", strip_journal_verbose(args)),
        ("journal", args) if program == name || installed_journal_alias(program) => {
            ("importer", strip_journal_verbose(args))
        }
        ("solstone-core", args) => ("importer", args),
        ("sol", args) if program == name => ("import", args),
        _ => return false,
    };
    let [subcommand, rest @ ..] = args else {
        return false;
    };
    subcommand == verb && importer_args_select_audio_sync(rest)
}

fn strip_journal_verbose(args: &[String]) -> &[String] {
    match args {
        [flag, args @ ..] if matches!(flag.as_str(), "-v" | "--verbose") => args,
        _ => args,
    }
}

fn installed_journal_alias(program: &str) -> bool {
    #[cfg(windows)]
    {
        std::env::current_exe()
            .ok()
            .map(|path| path.with_file_name("journal.exe"))
            .and_then(|path| path.to_str().map(|path| path.replace('\\', "/")))
            .is_some_and(|path| path.eq_ignore_ascii_case(&program.replace('\\', "/")))
    }
    #[cfg(not(windows))]
    {
        let _ = program;
        false
    }
}

fn importer_args_select_audio_sync(args: &[String]) -> bool {
    let mut sync_backend: Option<&str> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--" {
            break;
        }
        if matches!(arg, "-h" | "--help" | "--list-importers" | "--backends") {
            return false;
        }
        if let Some((flag, value)) = arg.split_once('=') {
            if matches!(
                flag,
                "--connect"
                    | "--audio-archive"
                    | "--resume"
                    | "--audio-archive-status"
                    | "--audio-archive-members"
            ) {
                return false;
            }
            if flag == "--sync" {
                sync_backend = Some(value);
            }
            index += 1;
            continue;
        }
        if arg == "--sync" {
            let Some(value) = args.get(index + 1).map(String::as_str) else {
                return false;
            };
            sync_backend = Some(value);
            index += 2;
            continue;
        }
        if matches!(
            arg,
            "--connect"
                | "--audio-archive"
                | "--resume"
                | "--audio-archive-status"
                | "--audio-archive-members"
        ) {
            return false;
        }
        if matches!(
            arg,
            "--preview-token"
                | "--preview-zone"
                | "--preview-stamp"
                | "--fallback-timestamp"
                | "--snapshot-digest"
                | "--timestamp"
                | "--facet"
                | "--bulk-selection"
                | "--listed-moves-shown"
                | "--import-id"
                | "--setting"
                | "--source"
                | "--path"
                | "--window-days"
                | "--date-from"
                | "--date-to"
                | "--archive-identity"
                | "--source-zone"
                | "--offset"
                | "--limit"
        ) {
            index += 2;
            continue;
        }
        if arg == "--auto" {
            if args
                .get(index + 1)
                .is_some_and(|next| !next.starts_with('-'))
            {
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }
        index += 1;
    }
    sync_backend == Some("audio")
}

fn entry_runs_retired_audio_sync(entry: &Value) -> bool {
    entry
        .get("cmd")
        .and_then(|cmd| serde_json::from_value::<Vec<String>>(cmd.clone()).ok())
        .is_some_and(|cmd| is_retired_audio_sync_command(&cmd))
}

fn plan_sync(
    raw: &mut Map<String, Value>,
    routines: &[RoutineDescriptor],
    unscheduled: &[&str],
) -> SyncSummary {
    let mut summary = SyncSummary::default();
    for entry in RETIRED_ENTRIES {
        if raw.remove(*entry).is_some() {
            summary.removed.push((*entry).to_owned());
        }
    }
    raw.retain(|name, entry| {
        if entry_runs_retired_audio_sync(entry) {
            summary.removed.push(name.clone());
            false
        } else {
            true
        }
    });

    for (id, before) in RAISED_LIMITS {
        let raised = routines.iter().find(|routine| routine.id == *id);
        if let Some(limit) = raw
            .get_mut(&schedule_name(id))
            .and_then(|entry| entry.get_mut("max_runtime"))
            && *limit == *before
            && let Some(raised) = raised.and_then(|routine| routine.max_runtime)
        {
            *limit = raised.into();
        }
    }

    let classified = classify(routines, raw, unscheduled)
        .into_iter()
        .filter(|item| !is_retired_schedule_entry(item.descriptor.id));
    for item in classified {
        match item.status {
            ScheduleStatus::Missing => {
                summary.added.push(item.descriptor.id.to_owned());
                raw.insert(
                    schedule_name(item.descriptor.id),
                    expected_entry(item.descriptor),
                );
            }
            ScheduleStatus::Synced => summary.synced.push(item.descriptor.id.to_owned()),
            ScheduleStatus::Divergent => summary.divergent.push(item.descriptor.id.to_owned()),
            ScheduleStatus::Disabled => summary.disabled.push(item.descriptor.id.to_owned()),
            ScheduleStatus::NotHere => {
                let name = schedule_name(item.descriptor.id);
                if raw.remove(&name).is_some() {
                    summary.removed.push(name);
                }
            }
        }
    }
    summary
}

/// Render the reference schedule synchronization summary and warnings.
pub fn render_summary(summary: &SyncSummary) -> String {
    render_summary_in(Output::canonical(), summary)
}

pub(crate) fn render_summary_in(copy: Output<'_>, summary: &SyncSummary) -> String {
    let mut output = String::new();
    for (ids, empty, populated) in [
        (
            &summary.removed,
            "journal.cli.maintenance.sync.removed.empty",
            "journal.cli.maintenance.sync.removed",
        ),
        (
            &summary.added,
            "journal.cli.maintenance.sync.added.empty",
            "journal.cli.maintenance.sync.added",
        ),
        (
            &summary.synced,
            "journal.cli.maintenance.sync.synced.empty",
            "journal.cli.maintenance.sync.synced",
        ),
        (
            &summary.divergent,
            "journal.cli.maintenance.sync.divergent.empty",
            "journal.cli.maintenance.sync.divergent",
        ),
        (
            &summary.disabled,
            "journal.cli.maintenance.sync.disabled.empty",
            "journal.cli.maintenance.sync.disabled",
        ),
    ] {
        let line = if ids.is_empty() {
            copy.line(empty, [])
        } else {
            copy.line(populated, [("count", &ids.len()), ("ids", &ids.join(", "))])
        };
        output.push_str(&line);
    }
    for id in &summary.divergent {
        output.push_str(&copy.line(
            "journal.cli.maintenance.sync.warning.divergent",
            [("id", &id)],
        ));
    }
    for id in &summary.disabled {
        output.push_str(&copy.line(
            "journal.cli.maintenance.sync.warning.disabled",
            [("id", &id)],
        ));
    }
    output
}

/// The generated config entry name for a routine identifier.
pub fn schedule_name(id: &str) -> String {
    format!("{MAINTENANCE_PREFIX}{id}")
}

/// Build the generated raw config entry for one routine.
pub fn expected_entry(descriptor: &RoutineDescriptor) -> Value {
    let command = solstone_core_system::partition::canonical_journal_command([
        "maintenance",
        "run",
        descriptor.id,
    ]);
    let mut entry = Map::from_iter([
        ("cmd".to_owned(), json!(command)),
        (
            "every".to_owned(),
            Value::String(descriptor.cadence.as_str().to_owned()),
        ),
        ("enabled".to_owned(), Value::Bool(true)),
    ]);
    if let Some(max_runtime) = descriptor.max_runtime {
        entry.insert(
            "max_runtime".to_owned(),
            Value::String(max_runtime.to_owned()),
        );
    }
    Value::Object(entry)
}

fn is_retired_schedule_entry(id: &str) -> bool {
    let name = schedule_name(id);
    RETIRED_ENTRIES.contains(&name.as_str())
}

fn read_raw_schedules(copy: Output<'_>, path: &Path) -> Result<Map<String, Value>, String> {
    match read_json_durable::<Value>(ArtifactId::SchedulesConfig, path) {
        Ok(DurableRead::Present(Value::Object(map))) => Ok(map),
        Ok(DurableRead::Absent) => Ok(Map::new()),
        Ok(DurableRead::SetAside(_))
        | Ok(DurableRead::Unreadable { .. })
        | Ok(DurableRead::Present(_)) => Err(copy.message(
            "journal.cli.maintenance.schedule.shape",
            [("path", &path.display())],
        )),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn classify<'a>(
    routines: &'a [RoutineDescriptor],
    raw: &Map<String, Value>,
    unscheduled: &[&str],
) -> Vec<RoutineStatus<'a>> {
    let mut sorted = routines.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|descriptor| descriptor.id);
    sorted
        .into_iter()
        .map(|descriptor| RoutineStatus {
            descriptor,
            status: if unscheduled.contains(&descriptor.id) {
                ScheduleStatus::NotHere
            } else {
                classify_one(descriptor, raw.get(&schedule_name(descriptor.id)))
            },
        })
        .collect()
}

fn classify_one(descriptor: &RoutineDescriptor, raw: Option<&Value>) -> ScheduleStatus {
    let Some(Value::Object(entry)) = raw else {
        return if raw.is_none() {
            ScheduleStatus::Missing
        } else {
            ScheduleStatus::Divergent
        };
    };
    if entry.get("enabled") == Some(&Value::Bool(false)) {
        return ScheduleStatus::Disabled;
    }
    let expected = expected_entry(descriptor);
    let Value::Object(expected) = expected else {
        unreachable!("expected entry is an object")
    };
    if alias_command(entry.get("cmd")) != alias_command(expected.get("cmd"))
        || entry.get("every") != expected.get("every")
    {
        return ScheduleStatus::Divergent;
    }
    match descriptor.max_runtime {
        Some(max_runtime)
            if entry.get("max_runtime") == Some(&Value::String(max_runtime.to_owned())) =>
        {
            ScheduleStatus::Synced
        }
        Some(_) => ScheduleStatus::Divergent,
        None if matches!(entry.get("max_runtime"), None | Some(Value::Null)) => {
            ScheduleStatus::Synced
        }
        None => ScheduleStatus::Divergent,
    }
}

/// A routine's command spelled `solstone journal …` is the same routine as its
/// `journal …` alias, so either spelling reads as synced.
fn alias_command(cmd: Option<&Value>) -> Option<Vec<String>> {
    let cmd = cmd?
        .as_array()?
        .iter()
        .map(|arg| arg.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()?;
    Some(solstone_core_system::partition::journal_alias_form(&cmd).into_owned())
}

#[cfg(test)]
mod tests {
    use super::{
        ScheduleStatus, classify, classify_one, expected_entry, host_unscheduled, plan_sync,
        schedule_name, sync,
    };
    use crate::registry::{Cadence, RoutineDescriptor, routines};
    use serde_json::{Value, json};
    use std::fs;

    const CAPPED: RoutineDescriptor = RoutineDescriptor {
        id: "app:capped",
        description: "capped",
        cadence: Cadence::Daily,
        max_runtime: Some("30m"),
    };
    const UNCAPPED: RoutineDescriptor = RoutineDescriptor {
        id: "app:uncapped",
        description: "uncapped",
        cadence: Cadence::Weekly,
        max_runtime: None,
    };

    #[test]
    fn restart_between_registration_and_first_catchup_preserves_only_preexisting_debt() {
        use solstone_core_system::{
            request::ScheduledRequest,
            schedule::{
                ScheduleEngine, ScheduleNow, ScheduleSubmissionSink, register_default_entries_at,
            },
        };

        struct Queue;
        impl ScheduleSubmissionSink for Queue {
            fn submit(&self, _: ScheduledRequest) -> bool {
                true
            }
        }

        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("config/schedules.json");
        let state = root.path().join("health/scheduler.json");
        let tick =
            |stamp: &str| ScheduleNow::in_zone(stamp.parse().unwrap(), jiff::tz::TimeZone::UTC);
        let registered = tick("2026-11-21T17:47:00Z");
        let reopened = tick("2026-11-21T17:48:00Z");
        write_config(
            &config,
            &json!({
                "old": {"cmd":["journal","heartbeat"], "every":"daily"}
            }),
        );
        register_default_entries_at(&config, registered.unix_millis).unwrap();
        super::sync_at(&config, &[CAPPED, UNCAPPED], registered.unix_millis).unwrap();

        // Simulate exit before the initial scheduler had a chance to start or catch up.
        assert!(!state.exists());
        assert!(
            register_default_entries_at(&config, reopened.unix_millis)
                .unwrap()
                .is_empty()
        );
        assert!(
            super::sync_at(&config, &[CAPPED, UNCAPPED], reopened.unix_millis)
                .unwrap()
                .added
                .is_empty()
        );
        let (mut engine, _) = ScheduleEngine::init(&config, &state, reopened.clone()).unwrap();
        assert_eq!(
            engine
                .catch_up(reopened, &Queue, &Default::default())
                .submitted,
            ["old"]
        );

        let next_day = tick("2026-11-22T02:00:00Z");
        let report = engine.check(next_day, &Queue).unwrap();
        assert!(report.submitted.iter().any(|s| s == "heartbeat"));
        assert!(
            report
                .submitted
                .iter()
                .any(|s| s == "maintenance:app:capped")
        );
        assert!(
            !report
                .submitted
                .iter()
                .any(|s| s == "maintenance:app:uncapped")
        );
        let weekly = engine.check(tick("2026-11-22T03:15:00Z"), &Queue).unwrap();
        assert!(
            weekly
                .submitted
                .iter()
                .any(|s| s == "maintenance:app:uncapped")
        );
    }

    #[test]
    fn sync_initializes_staggered_metadata_for_a_missing_schedule_config() {
        let root = tempfile::tempdir().expect("temporary journal");
        let config = root.path().join("config/schedules.json");
        std::fs::create_dir_all(config.parent().expect("config directory"))
            .expect("config directory");

        let summary = sync(&config, &[CAPPED, UNCAPPED]).expect("sync");
        assert_eq!(summary.added, vec![CAPPED.id, UNCAPPED.id]);
        let raw: Value =
            serde_json::from_slice(&std::fs::read(config).expect("schedule config")).expect("json");
        assert!(raw.get("maintenance_time").is_none());
        assert_eq!(raw["weekly_time"], "03:15");
    }

    #[test]
    fn a_solstone_journal_spelling_of_a_routine_is_synced_and_kept() {
        let entry = json!({
            "cmd": ["solstone", "journal", "maintenance", "run", "app:capped"],
            "every": "daily",
            "enabled": true,
            "max_runtime": "30m",
        });
        assert_eq!(classify_one(&CAPPED, Some(&entry)), ScheduleStatus::Synced);
        let root = tempfile::tempdir().expect("temporary journal");
        let config = root.path().join("config/schedules.json");
        std::fs::create_dir_all(config.parent().expect("config directory"))
            .expect("config directory");
        std::fs::write(
            &config,
            json!({"maintenance:app:capped": entry}).to_string(),
        )
        .expect("schedule config");
        let summary = sync(&config, &[CAPPED]).expect("sync");
        assert_eq!(summary.synced, vec![CAPPED.id]);
        let raw: Value =
            serde_json::from_slice(&std::fs::read(config).expect("schedule config")).expect("json");
        assert_eq!(raw["maintenance:app:capped"]["cmd"][0], "solstone");
    }

    #[test]
    fn a_raised_limit_reaches_a_journal_that_saved_the_old_one() {
        let name = schedule_name("backup:verify");
        let now = routines()
            .iter()
            .find(|routine| routine.id == "backup:verify")
            .unwrap();
        for (saved, enabled, limit) in [
            ("90m", true, now.max_runtime.unwrap()),
            ("90m", false, now.max_runtime.unwrap()),
            ("45m", true, "45m"),
        ] {
            let mut entry = expected_entry(now);
            entry["max_runtime"] = json!(saved);
            entry["enabled"] = json!(enabled);
            let mut raw = serde_json::Map::from_iter([(name.clone(), entry)]);
            plan_sync(&mut raw, routines(), &[]);
            assert_eq!(raw[&name]["max_runtime"], limit, "{saved}");
            assert_eq!(raw[&name]["enabled"], enabled);
        }
    }

    #[test]
    fn status_classification_preserves_operator_owned_fields_and_special_cases() {
        assert_eq!(classify_one(&CAPPED, None), ScheduleStatus::Missing);
        assert_eq!(
            classify_one(&CAPPED, Some(&json!(false))),
            ScheduleStatus::Divergent
        );
        assert_eq!(
            classify_one(&CAPPED, Some(&json!({"enabled": false}))),
            ScheduleStatus::Disabled
        );
        for disabled_like in [json!(null), json!(0), json!(""), json!([])] {
            let mut entry = expected_entry(&CAPPED);
            entry["enabled"] = disabled_like;
            assert_eq!(classify_one(&CAPPED, Some(&entry)), ScheduleStatus::Synced);
        }
        let mut extra = expected_entry(&CAPPED);
        extra["operator_note"] = json!("keep");
        assert_eq!(classify_one(&CAPPED, Some(&extra)), ScheduleStatus::Synced);
        let mut cap_missing = expected_entry(&CAPPED);
        cap_missing
            .as_object_mut()
            .expect("object")
            .remove("max_runtime");
        assert_eq!(
            classify_one(&CAPPED, Some(&cap_missing)),
            ScheduleStatus::Divergent
        );
        let uncapped = expected_entry(&UNCAPPED);
        assert_eq!(
            classify_one(&UNCAPPED, Some(&uncapped)),
            ScheduleStatus::Synced
        );
        let mut null_cap = expected_entry(&UNCAPPED);
        null_cap["max_runtime"] = json!(null);
        assert_eq!(
            classify_one(&UNCAPPED, Some(&null_cap)),
            ScheduleStatus::Synced
        );
    }

    fn write_config(path: &std::path::Path, value: &Value) {
        fs::create_dir_all(path.parent().expect("config parent")).expect("config parent");
        fs::write(path, format!("{value}\n")).expect("schedule config");
    }

    #[test]
    fn sync_prunes_retired_timeline_entries_and_preserves_operator_added_entries() {
        let root = tempfile::tempdir().expect("temporary journal");
        let config = root.path().join("config/schedules.json");
        write_config(
            &config,
            &json!({
                "maintenance:timeline:rollup": {
                    "cmd": ["journal", "maintenance", "run", "timeline:rollup", "--commit"],
                    "every": "daily",
                    "enabled": true,
                },
                "maintenance:timeline:rollup-day": {
                    "cmd": ["journal", "maintenance", "run", "timeline:rollup-day"],
                    "every": "daily",
                    "enabled": true,
                },
                "maintenance:timeline:rollup-master": {
                    "cmd": ["journal", "maintenance", "run", "timeline:rollup-master"],
                    "every": "daily",
                    "enabled": true,
                },
                "maintenance:operator:custom": {
                    "cmd": ["operator", "custom"],
                    "every": "daily",
                    "enabled": true,
                },
            }),
        );

        let summary = sync(&config, routines()).expect("sync");
        assert_eq!(
            summary.removed,
            vec![
                "maintenance:timeline:rollup".to_owned(),
                "maintenance:timeline:rollup-day".to_owned(),
                "maintenance:timeline:rollup-master".to_owned(),
            ]
        );
        assert!(
            !summary
                .added
                .iter()
                .chain(&summary.synced)
                .any(|id| id.starts_with("timeline:"))
        );
        let raw: Value = serde_json::from_slice(&fs::read(&config).expect("config")).expect("json");
        assert!(raw.get("maintenance:timeline:rollup").is_none());
        assert!(raw.get("maintenance:timeline:rollup-day").is_none());
        assert!(raw.get("maintenance:timeline:rollup-master").is_none());
        assert_eq!(
            raw["maintenance:operator:custom"]["cmd"],
            json!(["operator", "custom"])
        );
    }

    #[test]
    fn sync_removes_retired_notes_and_audio_folder_entries_and_keeps_their_siblings() {
        let forms = [
            (
                json!({"cmd": ["solstone", "journal", "importer", "--sync", "obsidian", "--save"], "every": "hourly", "enabled": true}),
                json!({"cmd": ["journal", "importer", "--sync", "obsidian", "--save", "--path", "/retained/vault"], "every": "hourly"}),
                json!({"cmd": ["solstone", "journal", "importer", "--sync", "audio", "--save"], "every": "hourly", "enabled": true}),
                json!({"cmd": ["journal", "importer", "--sync", "audio", "--save", "--path", "/retained/audio"], "every": "daily"}),
            ),
            (
                json!({"cmd": ["solstone", "journal", "importer", "--sync=obsidian"], "every": "daily", "enabled": false}),
                json!({"cmd": ["journal", "importer", "--sync", "obsidian"], "every": "weekly", "enabled": false}),
                json!({"cmd": ["solstone", "journal", "importer", "--sync=audio"], "every": "daily", "enabled": false}),
                json!({"cmd": ["journal", "importer", "--sync", "audio"], "every": "weekly", "enabled": false}),
            ),
            (
                json!(false),
                json!("not an entry"),
                json!(false),
                json!("not an entry"),
            ),
        ];
        for (sync_obsidian, owner_obsidian, sync_audio, owner_audio) in forms {
            let root = tempfile::tempdir().expect("temporary journal");
            let config = root.path().join("config/schedules.json");
            let plaud = json!({"cmd": ["solstone", "journal", "importer", "--sync", "plaud", "--save"], "every": "hourly", "enabled": false});
            let custom_audio = json!({"cmd": ["journal", "importer", "--sync=audio", "--save"], "every": "daily", "enabled": true});
            write_config(
                &config,
                &json!({
                    "daily_time": "00:15",
                    "weekly_time": "03:15",
                    "sync:obsidian": sync_obsidian,
                    "owner:source:obsidian": owner_obsidian,
                    "sync:audio": sync_audio,
                    "owner:source:audio": owner_audio,
                    "custom:audio": custom_audio,
                    "sync:plaud": plaud,
                }),
            );

            let summary = sync(&config, &[]).expect("sync");
            assert_eq!(
                summary.removed,
                vec![
                    "owner:source:audio".to_owned(),
                    "owner:source:obsidian".to_owned(),
                    "sync:audio".to_owned(),
                    "sync:obsidian".to_owned(),
                    "custom:audio".to_owned(),
                ]
            );
            let raw: Value =
                serde_json::from_slice(&fs::read(&config).expect("config")).expect("json");
            assert!(raw.get("sync:obsidian").is_none(), "{raw}");
            assert!(raw.get("owner:source:obsidian").is_none(), "{raw}");
            assert!(raw.get("sync:audio").is_none(), "{raw}");
            assert!(raw.get("owner:source:audio").is_none(), "{raw}");
            assert!(raw.get("custom:audio").is_none(), "{raw}");
            assert_eq!(raw["sync:plaud"], plaud, "{raw}");
            assert_eq!(raw["daily_time"], "00:15");

            let again = sync(&config, &[]).expect("second sync");
            assert!(again.removed.is_empty());
        }
    }

    #[test]
    fn sync_keeps_legacy_alias_command_synced_and_writes_canonical_form_for_missing() {
        let legacy_entry = json!({
            "cmd": ["journal", "maintenance", "run", "app:capped"],
            "every": "daily",
            "enabled": true,
            "max_runtime": "30m",
        });
        assert_eq!(
            classify_one(&CAPPED, Some(&legacy_entry)),
            ScheduleStatus::Synced
        );

        let root = tempfile::tempdir().expect("temporary journal");
        let config = root.path().join("config/schedules.json");
        write_config(
            &config,
            &json!({
                "maintenance:app:capped": legacy_entry,
            }),
        );

        let summary = sync(&config, &[CAPPED, UNCAPPED]).expect("sync");
        assert_eq!(summary.synced, vec![CAPPED.id]);
        assert_eq!(summary.added, vec![UNCAPPED.id]);

        let raw: Value = serde_json::from_slice(&fs::read(&config).expect("config")).expect("json");
        // Legacy entry cmd was not rewritten
        assert_eq!(
            raw["maintenance:app:capped"]["cmd"],
            json!(["journal", "maintenance", "run", "app:capped"])
        );
        // Added entry cmd uses canonical wire form
        assert_eq!(
            raw["maintenance:app:uncapped"]["cmd"],
            json!(["solstone", "journal", "maintenance", "run", "app:uncapped"])
        );
    }

    const OFFLOAD: &str = "backup:offload";

    fn offload_descriptor() -> &'static RoutineDescriptor {
        routines()
            .iter()
            .find(|descriptor| descriptor.id == OFFLOAD)
            .expect("offload routine")
    }

    #[test]
    fn a_routine_this_host_cannot_run_is_never_scheduled_and_its_entry_is_removed() {
        let offload = schedule_name(OFFLOAD);
        let mut raw = serde_json::Map::new();
        raw.insert(offload.clone(), expected_entry(offload_descriptor()));
        let summary = plan_sync(&mut raw, routines(), &[OFFLOAD]);
        assert_eq!(summary.removed, vec![offload.clone()]);
        assert!(raw.get(&offload).is_none());
        assert!(!summary.added.iter().any(|id| id == OFFLOAD));
        assert_eq!(summary.added.len(), routines().len() - 1);

        let again = plan_sync(&mut raw, routines(), &[OFFLOAD]);
        assert!(again.removed.is_empty() && again.added.is_empty());
        assert!(raw.get(&offload).is_none());

        let mut disabled = serde_json::Map::new();
        disabled.insert(offload.clone(), json!({"enabled": false}));
        let summary = plan_sync(&mut disabled, routines(), &[OFFLOAD]);
        assert_eq!(summary.removed, vec![offload.clone()]);
        assert!(summary.disabled.is_empty());

        let statuses = classify(routines(), &raw, &[OFFLOAD]);
        for item in statuses {
            assert_eq!(
                item.status == ScheduleStatus::NotHere,
                item.descriptor.id == OFFLOAD,
                "{}",
                item.descriptor.id
            );
        }
    }

    #[test]
    fn a_routine_this_host_runs_keeps_its_existing_sync_behavior() {
        let offload = schedule_name(OFFLOAD);
        let mut raw = serde_json::Map::new();
        let summary = plan_sync(&mut raw, routines(), &[]);
        assert!(summary.removed.is_empty());
        assert!(summary.added.iter().any(|id| id == OFFLOAD));
        assert_eq!(raw[&offload], expected_entry(offload_descriptor()));

        let again = plan_sync(&mut raw, routines(), &[]);
        assert!(again.removed.is_empty() && again.added.is_empty());
        assert!(again.synced.iter().any(|id| id == OFFLOAD));
    }

    #[test]
    fn offload_is_scheduled_where_an_owned_producer_runs() {
        assert_eq!(
            host_unscheduled().contains(&OFFLOAD),
            !(cfg!(any(target_os = "android", target_os = "ios"))
                || solstone_core_offload::cli_run::PRODUCER_SUPPORTED)
        );
        assert_eq!(
            solstone_core_offload::cli_run::PRODUCER_SUPPORTED,
            cfg!(any(target_os = "linux", target_os = "macos", windows))
        );
        let root = tempfile::tempdir().expect("temporary journal");
        let config = root.path().join("config/schedules.json");
        let offload = schedule_name(OFFLOAD);
        write_config(
            &config,
            &json!({offload.clone(): expected_entry(offload_descriptor())}),
        );
        sync(&config, routines()).expect("sync");
        let raw: Value = serde_json::from_slice(&fs::read(&config).expect("config")).expect("json");
        assert_eq!(
            raw.get(&offload).is_some(),
            solstone_core_offload::cli_run::PRODUCER_SUPPORTED
        );
        for descriptor in routines().iter().filter(|routine| routine.id != OFFLOAD) {
            assert!(
                raw.get(schedule_name(descriptor.id)).is_some(),
                "{}",
                descriptor.id
            );
        }
    }
}
