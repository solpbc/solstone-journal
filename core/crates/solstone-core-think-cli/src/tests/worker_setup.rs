// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::Cell;

use super::*;

const CLOUD: &str = r#"{"providers":{"active":{"provider":"google"}}}"#;
const BUNDLED: &str = r#"{"providers":{"active":{"provider":"local"}}}"#;
const NO_MODEL: &str = r#"{"providers":{"active":{"provider":"local"},"local":{"endpoint_url":"http://127.0.0.1:9"}}}"#;
const CUSTOM: &str = r#"{"providers":{"active":{"provider":"local"},"local":{"endpoint_url":"http://127.0.0.1:9","served_model_id":"m"}}}"#;
const CLOUD_WITH_SAVED_CUSTOM: &str = r#"{"providers":{"active":{"provider":"google"},"local":{"endpoint_url":"http://127.0.0.1:9","served_model_id":"m"}}}"#;

fn journal_with(settings: Option<&str>) -> tempfile::TempDir {
    let journal = tempdir().unwrap();
    if let Some(settings) = settings {
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(journal.path().join("config/journal.json"), settings).unwrap();
    }
    journal
}

fn words(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

/// The setup's outcome for `settings`, with how often the slots were asked for.
fn setup(
    settings: &str,
    cpu_count: Option<usize>,
    arguments: &[&str],
) -> (Result<usize, CliError>, usize) {
    let args::ParseOutcome::Args(parsed) = args::parse(&words(arguments)).unwrap() else {
        panic!("arguments must parse");
    };
    let journal = journal_with(Some(settings));
    let (uses_local, endpoint) = configured_local_selection(journal.path());
    let probes = Cell::new(0);
    let result = segment_worker_setup(&parsed, cpu_count, uses_local, endpoint, || {
        probes.set(probes.get() + 1);
        Some(1)
    });
    (result, probes.get())
}

#[test]
fn local_selection_follows_the_settings_file() {
    for (settings, uses_local, custom) in [
        (None, false, false),
        (Some("{"), false, false),
        (Some("[]"), false, false),
        (Some("{}"), false, false),
        (Some(CLOUD), false, false),
        (
            Some(r#"{"providers":{"active":{"provider":"Local"}}}"#),
            false,
            false,
        ),
        (Some(BUNDLED), true, false),
        (Some(NO_MODEL), true, false),
        (Some(CUSTOM), true, true),
        (Some(CLOUD_WITH_SAVED_CUSTOM), false, true),
    ] {
        let journal = journal_with(settings);
        let (local, endpoint) = configured_local_selection(journal.path());
        assert_eq!(local, uses_local, "{settings:?}");
        assert_eq!(
            matches!(endpoint, LocalEndpointResolution::Byo(_)),
            custom,
            "{settings:?}"
        );
    }
}

#[test]
fn only_the_bundled_engine_is_asked_for_slots() {
    let unlimited = ["--segments", "--jobs", "0"];
    for (settings, workers, probes) in [
        (CLOUD, 8, 0),
        (CLOUD_WITH_SAVED_CUSTOM, 8, 0),
        (BUNDLED, 1, 1),
        (NO_MODEL, 1, 1),
        (CUSTOM, 2, 0),
    ] {
        assert_eq!(setup(settings, Some(16), &[]), (Ok(workers), probes));
        assert_eq!(setup(settings, None, &[]), (Ok(1), probes));

        let (result, asked) = setup(settings, Some(16), &unlimited);
        assert_eq!(asked, probes, "{settings}");
        if workers > 1 {
            assert!(matches!(result, Err(CliError::Usage { .. })), "{settings}");
        } else {
            assert_eq!(result, Ok(workers), "{settings}");
        }
        assert_eq!(setup(settings, None, &unlimited), (Ok(1), probes));
    }
}

/// Asking wakes an engine that was unloaded for idling.
#[test]
fn only_a_run_with_segment_workers_asks_for_slots() {
    let day = ["--day", "20260813"];
    let segment = ["--segment", "120000_60"];
    let asked = |arguments: &[&str]| {
        let (result, probes) = setup(BUNDLED, Some(16), arguments);
        assert_eq!(result, Ok(1), "{arguments:?}");
        probes
    };
    for arguments in [
        &["--cadence"][..],
        &["--cadence", "--dry-run"],
        &["--settle"],
        &["--flush", segment[0], segment[1]],
        &["--activity-media"],
        &["--weekly"],
        &[
            "--activity",
            "coding_120000_60",
            "--facet",
            "work",
            day[0],
            day[1],
        ],
        &["--experience", "exp_1", "--facet", "work", day[0], day[1]],
        &[segment[0], segment[1]],
        &["--repair-segment", day[0], day[1], segment[0], segment[1]],
        &["--daily-only", day[0], day[1]],
        &[
            "--retry-unit",
            "unit",
            "--retry-cause",
            "retry",
            day[0],
            day[1],
        ],
        &["--dry-run"],
        &["--dry-run", "--segments"],
        &["--dry-run", "--segments", "--jobs", "0"],
    ] {
        assert_eq!(asked(arguments), 0, "{arguments:?}");
    }
    for arguments in [
        &[][..],
        &day,
        &["--refresh"],
        &["--segments"],
        &["--segments", "--jobs", "0"],
    ] {
        assert_eq!(asked(arguments), 1, "{arguments:?}");
    }
}

#[test]
fn an_explicit_worker_count_decides_the_refusal() {
    let with_workers = |workers| ["--segments", "--jobs", "0", "--segment-workers", workers];
    assert_eq!(setup(CLOUD, Some(16), &with_workers("1")).0, Ok(8));
    assert_eq!(setup(CUSTOM, Some(16), &with_workers("1")).0, Ok(2));
    assert_eq!(setup(BUNDLED, Some(16), &with_workers("1")), (Ok(1), 1));
    let (refused, probes) = setup(BUNDLED, Some(16), &with_workers("2"));
    assert!(matches!(refused, Err(CliError::Usage { .. })));
    assert_eq!(probes, 1);
    for settings in [CLOUD, BUNDLED, CUSTOM] {
        for (workers, accepted) in [("0", false), ("1", true), ("32", true), ("33", false)] {
            let (result, _) = setup(
                settings,
                Some(16),
                &["--segments", "--segment-workers", workers],
            );
            assert_eq!(result.is_ok(), accepted, "{settings} {workers}");
        }
    }
}

#[test]
fn runs_that_end_early_never_reach_the_setup() {
    let calls = |arguments: &[&str], supervised: bool| {
        let journal = tempdir().unwrap();
        let (endpoint, cpu, slots) = (Cell::new(0), Cell::new(0), Cell::new(0));
        let run = run_cli_with(
            &words(arguments),
            journal.path(),
            |_| None,
            || supervised,
            today,
            || 1_785_000_000_000,
            || {
                cpu.set(cpu.get() + 1);
                Some(8)
            },
            || {
                endpoint.set(endpoint.get() + 1);
                (true, LocalEndpointResolution::Bundled)
            },
            || {
                slots.set(slots.get() + 1);
                Some(1)
            },
            &solstone_core_system::process::ChildLaunchContext::default(),
        );
        (run.exit_code, [endpoint.get(), cpu.get(), slots.get()])
    };
    for (arguments, supervised, exit_code) in [
        (&["--help"][..], true, 0),
        (&["--no-such-option"], true, 2),
        (&["--dry-run"], false, 1),
        (&["--updated"], true, 0),
        (&["--sense-batch", "--segments"], true, 2),
        (&["--dry-run", "--day", "bad"], true, 1),
    ] {
        assert_eq!(
            calls(arguments, supervised),
            (exit_code, [0, 0, 0]),
            "{arguments:?}"
        );
    }
    assert_eq!(calls(&["--dry-run"], true), (0, [1, 1, 0]));
}

/// The embedded command reads the host's CPU count itself.
#[cfg(all(test, feature = "full-tests"))]
#[test]
fn embedded_and_terminal_commands_size_work_alike() {
    let host_cpus = || {
        std::thread::available_parallelism()
            .ok()
            .map(|count| count.get())
    };
    assert!(
        host_cpus().is_some_and(|count| count >= 6),
        "fewer than 6 CPUs cannot tell the default worker counts apart"
    );
    let day = "20260813";
    let roots = tempdir().unwrap();
    let packaged =
        ThinkContext::new(roots.path(), day.to_owned(), roots.path().join(day), 0).unwrap();
    let mut plans = BTreeSet::new();
    for settings in [
        None,
        Some("{"),
        Some(CLOUD),
        Some(CLOUD_WITH_SAVED_CUSTOM),
        Some(BUNDLED),
        Some(NO_MODEL),
        Some(CUSTOM),
    ] {
        let journal = journal_with(settings);
        let context = ThinkContext::hosted(
            journal.path(),
            day.to_owned(),
            journal.path().join("chronicle").join(day),
            1_785_000_000_000,
            packaged.talent_root.clone(),
            packaged.apps_root.clone(),
            Arc::new(Recorder::default()),
            Arc::new(IndexRecorder::default()),
            Arc::new(|| 1_785_000_000_000),
            None,
            Arc::new(|| false),
        );
        let commands = [
            words(&["--dry-run", "--day", day]),
            words(&["--dry-run", "--day", day, "--segments", "--jobs", "0"]),
        ];
        let child = solstone_core_system::process::ChildLaunchContext::default();
        let mut embedded = commands
            .each_ref()
            .map(|command| run_hosted_command(&context, command, &child));
        assert!(!journal.path().join("chronicle").exists());
        let terminal = commands.each_ref().map(|command| {
            run_cli_with(
                command,
                journal.path(),
                |_| None,
                || true,
                today,
                || 1_785_000_000_000,
                host_cpus,
                || configured_local_selection(journal.path()),
                || workers::bundled_slots(journal.path()),
                &child,
            )
        });
        embedded[0].stdout = terminal_plan_total(&embedded[0].stdout);
        assert_eq!(embedded, terminal, "{settings:?}");
        assert_eq!(embedded[0].exit_code, 0, "{settings:?}");
        plans.insert(embedded[0].stdout.clone());
    }
    assert_eq!(
        plans.len(),
        3,
        "each default worker count shows in the plan"
    );
}
