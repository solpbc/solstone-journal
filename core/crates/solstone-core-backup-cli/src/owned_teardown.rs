// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;

use solstone_core_backup::archive_admission::ArchiveCancellation;
use solstone_core_backup_runtime::teardown::owned::{Cause, StorageKeeps, StorageRetention};
use solstone_core_offload::teardown::{
    Amount, OwnedTeardownOutcome, TeardownQuestion, TeardownRunRefusal, cause, held_reason,
    run_owned_teardown, storage_retention_message_id, superseded,
};

use super::{CliRun, ProductionClock, copy, human_bytes, window};

pub(super) fn prelaunch_held() -> String {
    copy::text("journal.cli.backup.teardown.prelaunch.held")
}

/// What the owner is told about a held turn-off, in the page's words where the
/// terminal has none of its own.
fn held_message(reason: &str) -> String {
    let label = match reason {
        "backup_only_held" => {
            return copy::text("journal.cli.backup.teardown.backup.only.held");
        }
        "teardown_partial" => return copy::text("journal.cli.backup.teardown.partial"),
        "backup_only_unplaced" => "backup.only.unplaced",
        "backup_changed" => "backup.changed",
        "backup_unread" => "backup.unread",
        "offload_record_unavailable" => "offload.record.unavailable",
        "destination_unsupported" => "destination.unsupported",
        "teardown_tool_unavailable" => "teardown.tool.unavailable",
        "backup_running" => "backup.running",
        "backup_busy" => "backup.busy",
        "locked" => "locked",
        _ => "storage.unreached",
    };
    window::text(
        copy::cli_locale(),
        &format!("journal.window.backup.copy.operation.reason.labels.{label}"),
    )
}

/// What the page keeps under "technical details", and where to get help.
fn details(cause: &Cause) -> String {
    let said = cause.said.clone().unwrap_or_else(|| {
        let none = "journal.window.backup.status.no.message";
        format!("{}: {}", cause.code, window::text(copy::cli_locale(), none))
    });
    format!("{said}\n{}", copy::text("journal.cli.backup.step.support"))
}

/// The question a turn-off stopped to ask, in the page's words, and the command
/// that says yes to it and to nothing else.
fn question_message(question: &TeardownQuestion) -> String {
    let locale = copy::cli_locale();
    let render = |id: &str, arguments: &[(&str, window::Value<'_>)]| {
        let id = format!("journal.window.backup.teardown.question.{id}");
        window::render(locale, &id, arguments)
    };
    let amounts = |amount: &Amount| {
        let size = amount
            .bytes
            .map_or_else(|| render("size.unknown", &[]), human_bytes);
        let size = ("size", window::Value::String(&size));
        let day = |at| {
            let at = jiff::Timestamp::from_second(at).unwrap_or(jiff::Timestamp::UNIX_EPOCH);
            let here = jiff::tz::TimeZone::system().to_datetime(at);
            here.date().to_string()
        };
        let Some((first, last)) = amount.uploaded.map(|(first, last)| (day(first), day(last)))
        else {
            return render("details.undated", &[size]);
        };
        if first == last {
            return render(
                "details.day",
                &[size, ("date", window::Value::String(&first))],
            );
        }
        let days = [
            size,
            ("first", window::Value::String(&first)),
            ("last", window::Value::String(&last)),
        ];
        render("details.range", &days)
    };
    let mut lines = vec![render(if question.changed { "again" } else { "lead" }, &[])];
    for (id, name, quantity, amount) in [
        ("copies", "files", "files_quantity", &question.copies),
        ("others", "backups", "backups_quantity", &question.others),
    ] {
        if amount.count > 0 {
            let count = i64::try_from(amount.count).unwrap_or(i64::MAX);
            let arguments = [
                (quantity, window::Value::Cardinal(count)),
                (name, window::Value::String(&amount.count.to_string())),
                ("details", window::Value::String(&amounts(amount))),
            ];
            lines.push(render(id, &arguments));
        }
    }
    if let Some(cause) = &question.unread {
        lines.extend([render("unlooked", &[]), details(cause)]);
    }
    lines.push(render("keep", &[]));
    let command = format!(
        "solstone journal backup off --yes --also-delete {}",
        question.code
    );
    lines.push(copy::strings(
        "journal.cli.backup.teardown.question.command",
        [("command", &command)],
    ));
    lines.join("\n")
}

fn not_started() -> String {
    copy::text("journal.cli.backup.teardown.not.started")
}

/// The complete native outcome remains alive while output is borrowed.
#[must_use = "Retain the whole teardown result through printing and exit"]
pub struct OwnedTeardownCliRun {
    outcome: OwnedTeardownOutcome,
    output: CliRun,
}

impl std::fmt::Debug for OwnedTeardownCliRun {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedTeardownCliRun")
            .field("phase", &self.outcome.phase())
            .field("exit_code", &self.output.exit_code)
            .finish_non_exhaustive()
    }
}

impl OwnedTeardownCliRun {
    fn receive(outcome: OwnedTeardownOutcome) -> Self {
        let output = render(&outcome);
        Self { outcome, output }
    }

    pub fn outcome(&self) -> &OwnedTeardownOutcome {
        &self.outcome
    }

    pub fn output(&self) -> (&str, &str, i32) {
        (
            &self.output.stdout,
            &self.output.stderr,
            self.output.exit_code,
        )
    }
}

pub(super) fn run(journal: &Path, answer: Option<&str>) -> OwnedTeardownCliRun {
    let outcome = run_owned_teardown(
        journal,
        Arc::new(ProductionClock),
        ArchiveCancellation::new(),
        env!("CARGO_PKG_VERSION"),
        answer,
    );
    solstone_core_offload::teardown::record_backup_off(
        journal,
        &outcome,
        solstone_core_removals::Surface::Cli,
    );
    OwnedTeardownCliRun::receive(outcome)
}

fn retention_code(retention: StorageRetention) -> &'static str {
    match retention {
        StorageRetention::Removes => "removes",
        StorageRetention::Keeps(StorageKeeps::Versions) => "keeps_versions",
        StorageRetention::Keeps(StorageKeeps::ObjectLock) => "keeps_object_lock",
        StorageRetention::Keeps(StorageKeeps::FileLock) => "keeps_file_lock",
        StorageRetention::Keeps(StorageKeeps::HiddenFiles) => "keeps_hidden_files",
        StorageRetention::Unknown => "unknown",
    }
}

fn reason(outcome: &OwnedTeardownOutcome) -> &'static str {
    if superseded(outcome) {
        return "superseded";
    }
    // The codes these had before the page and the terminal shared one list stay.
    if let Some(reason) = held_reason(outcome).filter(|reason| {
        matches!(
            *reason,
            "backup_only_held"
                | "backup_only_unplaced"
                | "offload_record_unavailable"
                | "backup_running"
                | "backup_changed"
                | "backup_unread"
        )
    }) {
        return reason;
    }
    match outcome.refusal() {
        Some(TeardownRunRefusal::UnsupportedPlatform) => "platform_unavailable",
        Some(TeardownRunRefusal::UnsupportedDestination) => "destination_unavailable",
        Some(TeardownRunRefusal::ToolUnavailable) => "restic_unavailable",
        Some(TeardownRunRefusal::Root(_)) => "journal_unavailable",
        Some(TeardownRunRefusal::BackupRunning) => "backup_running",
        Some(TeardownRunRefusal::BackupUseUnknown) => "backup_use_unknown",
        Some(TeardownRunRefusal::Budget(_)) => "deadline_unavailable",
        Some(TeardownRunRefusal::Admission(_)) => "admission_refused",
        Some(TeardownRunRefusal::CarrierPreparation) => "preparation_refused",
        Some(TeardownRunRefusal::Remote(_)) => "remote_refused",
        Some(TeardownRunRefusal::Question(_)) => "backup_unaccounted",
        Some(TeardownRunRefusal::BackupUnread(_)) => "backup_unread",
        Some(TeardownRunRefusal::Clear) => "configuration_refused",
        Some(TeardownRunRefusal::Binding) => "binding_refused",
        #[cfg(any(unix, windows))]
        Some(TeardownRunRefusal::Finish(_)) => "finish_refused",
        Some(TeardownRunRefusal::CarrierShared) => "carrier_shared",
        Some(TeardownRunRefusal::RetirementUncertain) => "retirement_uncertain",
        None => "none",
    }
}

fn render(outcome: &OwnedTeardownOutcome) -> CliRun {
    let (status, exit_code) = match outcome {
        OwnedTeardownOutcome::Finished(_) => ("completed", 0),
        OwnedTeardownOutcome::Held(_) => ("held", 1),
        OwnedTeardownOutcome::Unknown(_) => ("unknown", 1),
    };
    let mut stdout = format!("teardown_status={status} reason={}\n", reason(outcome));
    if let Some(remote) = outcome.remote() {
        writeln!(stdout, "delete_attempts={} delete_confirmations={} abort_attempts={} abort_confirmations={} objects_empty={} uploads_empty={}",
            remote.delete_attempts(), remote.delete_confirmations(), remote.abort_attempts(),
            remote.abort_confirmations(), remote.objects_empty(), remote.uploads_empty()).unwrap();
        if let Some(retention) = remote.storage_retention() {
            writeln!(stdout, "storage_retention={}", retention_code(retention)).unwrap();
        }
    }
    let attempts = outcome.attempts();
    writeln!(
        stdout,
        "configuration_attempted={} binding_attempted={} retirement_attempted={}",
        attempts.clear(),
        attempts.binding(),
        attempts.retirement()
    )
    .unwrap();
    if let Some(publication) = outcome.publication() {
        writeln!(stdout, "configuration_published=true directory_flush={:?} durability_uncertain={} observation_uncertain={} confirmation_refused={}",
            publication.directory_flush, publication.durability_uncertainty.is_some(),
            publication.observation_uncertainty.is_some(), publication.confirmation_refusal.is_some()).unwrap();
    }
    #[cfg(any(unix, windows))]
    if let Some(binding) = outcome.binding() {
        writeln!(stdout, "binding_receipt_available=true removal_attempted={} removal_complete={} confirmation_refused={}",
            binding.attempted(), binding.complete(), binding.confirmation().is_err()).unwrap();
    }
    if let Some(retirement) = outcome.retirement() {
        writeln!(
            stdout,
            "retirement_effect={:?} root_durability={:?} confirmation={:?} failure_count={}",
            retirement.effect(),
            retirement.root_durability(),
            retirement.confirmation(),
            retirement.failures().len()
        )
        .unwrap();
    }
    let message = if superseded(outcome) {
        Some(window::text(
            copy::cli_locale(),
            "journal.window.backup.status.backup.off.superseded",
        ))
    } else if exit_code == 0 {
        // Own storage was emptied, but the owner's bucket may still keep it.
        outcome
            .remote()
            .and_then(|remote| remote.storage_retention())
            .and_then(storage_retention_message_id)
            .map(|id| window::text(copy::cli_locale(), id))
    } else if outcome.phase() == solstone_core_offload::teardown::TeardownRunPhase::Prelaunch {
        Some(prelaunch_held())
    } else if let Some(TeardownRunRefusal::Question(question)) = outcome.refusal() {
        Some(question_message(question))
    } else if let Some(reason) = held_reason(outcome) {
        Some(held_message(reason))
    } else if outcome.refused_before_effects() {
        Some(not_started())
    } else {
        Some(copy::text("journal.cli.backup.teardown.partial"))
    };
    // A question says why in the middle, before what it asks.
    let details = match outcome.refusal() {
        Some(TeardownRunRefusal::Question(_)) => None,
        _ => cause(outcome).as_ref().map(details),
    };
    let stderr = [message, details]
        .into_iter()
        .flatten()
        .map(|line| line + "\n")
        .collect();
    CliRun {
        stdout,
        stderr,
        exit_code,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const PRELAUNCH_HELD: &str =
        "turning off and deleting your backup isn't available here. no backup changes were made.";
    #[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
    const BACKUP_ONLY_HELD: &str = "your backup holds the only copy of some of your media, so no backup changes were made. restore everything from the backup page first, then try again.";
    #[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
    const DESTINATION_UNSUPPORTED: &str = "your backup's settings are incomplete, so your journal can't reach it, and no backup changes were made.";
    #[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
    const BACKUP_ONLY_UNPLACED: &str = "your backup holds the only copy of some older media that can't be matched to a recording on this computer, so it can't be restored and no backup changes were made. if your journal was moved or copied, bring back its missing days, then try again.";
    #[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
    const OFFLOAD_RECORD_UNAVAILABLE: &str = "the record of what media offload moved into your backup is missing or can't be read, so no backup changes were made. if your journal was moved or copied, bring back its health folder, then try again.";
    const NOT_STARTED: &str =
        "turning off and deleting your backup couldn't start. no backup changes were made.";
    use crate::{CliOutcome, classify_tool_resolution, owned_teardown_options, run_cli};
    use solstone_core_offload::teardown::TeardownRunPhase;

    /// Whatever isn't known is said to be, and only the command carries the yes.
    #[test]
    fn a_question_says_how_much_and_when_and_gives_its_own_command() {
        let noon = 1_772_452_800; // 2026-03-02T12:00:00Z
        let mut question = TeardownQuestion {
            code: "3f9a1c27d0b84e65".into(),
            changed: false,
            unread: None,
            copies: Amount {
                count: 214,
                bytes: Some(3_200_000_000),
                uploaded: Some((noon, noon + 9 * 86_400)),
            },
            others: Amount::default(),
        };
        let text = question_message(&question);
        for part in ["214", "3.2 GB", "2026-03-02", "2026-03-11"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        let command = "solstone journal backup off --yes --also-delete 3f9a1c27d0b84e65";
        assert!(text.ends_with(command), "{text}");
        assert_eq!(text.lines().count(), 4);

        question.copies.bytes = None;
        question.copies.uploaded = None;
        question.others.count = 2;
        question.unread = Some("timeout".into());
        question.changed = true;
        let unknown = question_message(&question);
        assert_eq!(unknown.lines().count(), 8);
        assert_ne!(unknown.lines().next(), text.lines().next());
        assert!(
            !unknown.contains(" GB") && !unknown.contains("1970"),
            "{unknown}"
        );
    }

    #[test]
    fn off_yes_retains_whole_unstarted_result_without_root_or_tools() {
        for args in [
            vec!["off".into(), "--yes".into()],
            vec![
                "--verbose".into(),
                "off".into(),
                "--yes".into(),
                "--yes".into(),
                "--".into(),
            ],
        ] {
            assert_eq!(classify_tool_resolution(&args), None);
            let run = run_cli(&args, Path::new("/does-not-exist/teardown-cli"));
            let CliOutcome::Teardown(owned) = &run else {
                panic!("whole teardown outcome required")
            };
            let native = owned.outcome();
            if cfg!(any(target_os = "linux", target_os = "macos", windows)) {
                assert_eq!(native.phase(), TeardownRunPhase::Admission);
                assert!(matches!(
                    native.refusal(),
                    Some(TeardownRunRefusal::Root(_))
                ));
                assert!(!native.remote().unwrap().broker_attempted());
                assert!(run.output().0.contains("reason=journal_unavailable"));
                assert!(run.output().1.contains(NOT_STARTED));
            } else {
                assert_eq!(native.phase(), TeardownRunPhase::Prelaunch);
                assert!(matches!(
                    native.refusal(),
                    Some(TeardownRunRefusal::UnsupportedPlatform)
                ));
                assert!(native.remote().is_none());
                assert!(run.output().1.contains(PRELAUNCH_HELD));
            }
            assert!(native.refused_before_effects());
            assert!(native.journal_root().is_none());
            assert!(native.teardown_lease().is_none());
            assert!(native.publication().is_none());
            assert!(native.retirement().is_none());
            assert!(!native.attempts().clear());
            assert!(!native.attempts().binding());
            assert!(!native.attempts().retirement());
            assert_ne!(run.output().2, 0);
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn off_yes_names_backup_only_media_and_unsupported_destinations() {
        use solstone_core_backup::{HostedBinding, save_hosted_binding};
        use solstone_core_retention::archive_catalog::OffloadFile;
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir(journal.path().join("config")).unwrap();
        let config = journal.path().join("config/journal.json");
        std::fs::write(&config, br#"{"backup":{"enabled":true,"mode":"operated"}}"#).unwrap();
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        save_hosted_binding(
            journal.path(),
            &HostedBinding {
                broker_endpoint: format!("http://{}", listener.local_addr().unwrap()),
                account_id: "account".into(),
                instance_id: "instance".into(),
                bucket: "bucket".into(),
                prefix: "owner/".into(),
                broker_token: "fixture-token".into(),
            },
        )
        .unwrap();
        solstone_core_offload::ledger::v1_sample::append_v1_archive(
            journal.path(),
            "20260101",
            "_default",
            "010000_001",
            "legacy-snapshot",
            &[OffloadFile {
                name: "clip.webm".into(),
                bytes: 3,
                sha256: "a".repeat(64),
            }],
            1,
        )
        .unwrap();
        let args = vec!["off".into(), "--yes".into()];
        let refuses = |reason: &str, message: &str| {
            let before = std::fs::read(&config).unwrap();
            let run = run_cli(&args, journal.path());
            let (stdout, stderr, code) = run.output();
            assert_eq!(code, 1);
            assert!(stdout.contains(&format!("reason={reason}")), "{stdout}");
            let (said, why) = stderr.split_once('\n').unwrap();
            assert_eq!(said, message);
            // Only the last of these got as far as the storage.
            let why: Vec<_> = why.lines().collect();
            assert_eq!(why.is_empty(), reason != "backup_unread", "{stderr}");
            assert!(why.is_empty() || why[0].starts_with("unreachable: "));
            assert!(matches!(
                listener.accept(),
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock
            ));
            assert_eq!(std::fs::read(&config).unwrap(), before);
        };
        // The recording this historical media belongs to is not on this device.
        refuses("backup_only_unplaced", BACKUP_ONLY_UNPLACED);
        let segment = journal.path().join("chronicle/20260101/010000_001");
        std::fs::create_dir_all(&segment).unwrap();
        refuses("backup_only_held", BACKUP_ONLY_HELD);
        // A record that can't be read.
        let ledger = solstone_core_offload::ledger::ledger_path_for_day(journal.path(), "20260101");
        std::fs::write(ledger.unwrap(), b"{\n{\n").unwrap();
        refuses("offload_record_unavailable", OFFLOAD_RECORD_UNAVAILABLE);
        // Offload was on, but its record is gone, and nothing answers for the storage.
        std::fs::remove_dir_all(journal.path().join("health/offload")).unwrap();
        std::fs::write(
            &config,
            br#"{"backup":{"enabled":true,"mode":"operated","offload":{"enabled":true}}}"#,
        )
        .unwrap();
        refuses("backup_unread", &held_message("backup_unread"));

        std::fs::write(
            &config,
            br#"{"backup":{"enabled":true,"destination":{"repository":"s3:bucket/prefix","backend":"s3"}}}"#,
        )
        .unwrap();
        let run = run_cli(&args, journal.path());
        let (stdout, stderr, code) = run.output();
        assert_eq!(code, 1);
        assert!(
            stdout.contains("reason=destination_unavailable"),
            "{stdout}"
        );
        assert_eq!(stderr, format!("{DESTINATION_UNSUPPORTED}\n"));
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    mod held {
        use super::*;
        use solstone_core_backup::{
            Destination, HostedBinding, generate_and_store_keys, save_hosted_binding,
            set_destination, set_enabled,
        };
        use solstone_core_backup_runtime::runner::{ToolOutput, ToolRequest, ToolRunner};
        use solstone_core_backup_runtime::{storage_use, test_support::teardown_restic};
        use std::io::{Read, Write as _};

        const STOPPED: &str = "Fatal: the storage stopped";

        struct Answers(fn(&[String]) -> i32);
        impl ToolRunner for Answers {
            fn run(&self, request: &ToolRequest<'_>) -> std::io::Result<ToolOutput> {
                let argv: Vec<String> = request
                    .argv
                    .iter()
                    .map(|word| word.to_string_lossy().into_owned())
                    .collect();
                let stdout = if argv.iter().any(|word| word == "snapshots") {
                    b"aaaa\n".to_vec()
                } else {
                    Vec::new()
                };
                let returncode = (self.0)(&argv);
                Ok(ToolOutput {
                    returncode,
                    stdout,
                    stderr: match returncode {
                        0 => Vec::new(),
                        _ => STOPPED.into(),
                    },
                })
            }
        }

        fn own_storage() -> (tempfile::TempDir, String) {
            let journal = tempfile::tempdir().unwrap();
            let name = journal.path().file_name().unwrap().to_str().unwrap();
            let repository = format!("s3:http://127.0.0.1:9/bucket/{name}");
            let destination = Destination {
                repository: repository.clone(),
                backend: "s3".into(),
                credentials: serde_json::json!({
                    "access_key_id": "made-up", "secret_access_key": "made-up"
                })
                .as_object()
                .unwrap()
                .clone(),
            };
            set_destination(journal.path(), &destination).unwrap();
            generate_and_store_keys(journal.path()).unwrap();
            set_enabled(journal.path(), true).unwrap();
            (journal, repository)
        }

        fn off(journal: &Path) -> CliOutcome {
            run_cli(&["off".into(), "--yes".into()], journal)
        }

        /// Held with this sentence, and what the `tool` said when it was the one to
        /// stop. The settings are as they were.
        fn assert_held(journal: &Path, reason: &str, tool: bool) {
            let config = journal.join("config/journal.json");
            let before = std::fs::read(&config).unwrap();
            let run = off(journal);
            let (stdout, stderr, code) = run.output();
            assert_eq!(code, 1, "{stdout}");
            assert_eq!(
                stderr.lines().next(),
                Some(&*held_message(reason)),
                "{stdout}"
            );
            assert_eq!(stderr.lines().nth(1), tool.then_some(STOPPED), "{stderr}");
            assert_ne!(held_message(reason), held_message("teardown_partial"));
            assert_eq!(std::fs::read(&config).unwrap(), before);
        }

        #[test]
        fn each_reason_a_turn_off_stops_has_its_own_sentence() {
            let reasons = [
                "backup_only_held",
                "backup_only_unplaced",
                "offload_record_unavailable",
                "destination_unsupported",
                "teardown_tool_unavailable",
                "backup_changed",
                "backup_unread",
                "backup_running",
                "backup_busy",
                "locked",
                "storage_unreached",
                "teardown_partial",
            ];
            let sentences: std::collections::BTreeSet<_> =
                reasons.into_iter().map(held_message).collect();
            assert_eq!(sentences.len(), reasons.len());
            assert!(sentences.iter().all(|sentence| sentence.contains(' ')));
        }

        #[test]
        fn only_the_command_a_question_gives_deletes_what_it_asked_about() {
            let (journal, repository) = own_storage();
            let _restic = teardown_restic(
                &repository,
                solstone_core_backup_runtime::test_support::UnnamedUpload::default(),
            );
            let config = journal.path().join("config/journal.json");
            let before = std::fs::read(&config).unwrap();
            let run = |more: &[&str]| {
                let args: Vec<String> = ["off", "--yes"]
                    .iter()
                    .chain(more)
                    .map(ToString::to_string)
                    .collect();
                run_cli(&args, journal.path())
            };
            let mut code = String::new();
            for more in [&[][..], &["--yes"], &["--also-delete", "0123456789abcdef"]] {
                let asked = run(more);
                let (stdout, stderr, exit) = asked.output();
                assert_eq!(exit, 1, "{stdout}");
                assert!(stdout.contains("reason=backup_unaccounted"), "{stdout}");
                assert_eq!(std::fs::read(&config).unwrap(), before);
                let (_, command) = stderr.trim_end().rsplit_once(": ").unwrap();
                let (command, given) = command.rsplit_once(' ').unwrap();
                assert_eq!(command, "solstone journal backup off --yes --also-delete");
                code = given.to_owned();
            }
            let finished = run(&["--also-delete", &code]);
            assert_eq!(finished.output().2, 0, "{}", finished.output().1);
        }

        #[test]
        fn a_running_backup_is_named_and_nothing_starts() {
            let (journal, repository) = own_storage();
            let _restic = teardown_restic(&repository, Answers(|_| panic!("nothing may start")));
            let running = storage_use::share(journal.path()).ok().unwrap();
            assert_held(journal.path(), "backup_running", false);
            assert!(
                off(journal.path())
                    .output()
                    .0
                    .contains("reason=backup_running")
            );
            drop(running);
        }

        #[test]
        fn busy_storage_and_unreached_storage_are_told_apart() {
            for (code, reason) in [(11, "locked"), (1, "storage_unreached")] {
                let (journal, repository) = own_storage();
                let _restic = teardown_restic(
                    &repository,
                    Answers(if code == 11 {
                        |argv| i32::from(argv.iter().any(|word| word == "snapshots")) * 11
                    } else {
                        |argv| i32::from(argv.iter().any(|word| word == "snapshots"))
                    }),
                );
                assert_held(journal.path(), reason, true);
            }
        }

        #[test]
        fn a_turn_off_that_deleted_something_never_says_it_deleted_nothing() {
            let (journal, repository) = own_storage();
            let _restic = teardown_restic(
                &repository,
                Answers(|argv| i32::from(argv.iter().any(|word| word == "prune"))),
            );
            let run = off(journal.path());
            let (stdout, stderr, code) = run.output();
            assert_eq!(code, 1, "{stdout}");
            let partway = copy::text("journal.cli.backup.teardown.partial");
            assert_eq!(stderr.lines().next(), Some(&*partway));
            assert_eq!(stderr.lines().nth(1), Some(STOPPED));
            assert!(
                solstone_core_backup::get_destination(journal.path())
                    .unwrap()
                    .is_some()
            );
        }

        #[test]
        #[cfg_attr(
            any(target_os = "linux", target_os = "macos"),
            ignore = "requires the copied installed package with the actual owned DNS member"
        )]
        fn a_backup_another_copy_took_over_is_never_called_deleted() {
            let journal = tempfile::tempdir().unwrap();
            std::fs::create_dir(journal.path().join("config")).unwrap();
            std::fs::write(
                journal.path().join("config/journal.json"),
                br#"{"backup":{"enabled":true,"mode":"operated"}}"#,
            )
            .unwrap();
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            save_hosted_binding(
                journal.path(),
                &HostedBinding {
                    broker_endpoint: format!("http://{}", listener.local_addr().unwrap()),
                    account_id: "account".into(),
                    instance_id: "instance".into(),
                    bucket: "bucket".into(),
                    prefix: "owner/".into(),
                    broker_token: "fixture-token".into(),
                },
            )
            .unwrap();
            let broker = std::thread::spawn(move || {
                // The look asks first, and then the delete does.
                for _ in 0..2 {
                    let (mut peer, _) = listener.accept().unwrap();
                    peer.set_read_timeout(Some(std::time::Duration::from_secs(5)))
                        .unwrap();
                    let mut head = Vec::new();
                    while !head.ends_with(b"\r\n\r\n") {
                        let mut byte = [0];
                        peer.read_exact(&mut byte).unwrap();
                        head.push(byte[0]);
                    }
                    let length = String::from_utf8(head)
                        .unwrap()
                        .lines()
                        .filter_map(|line| line.split_once(':'))
                        .find(|(key, _)| key.eq_ignore_ascii_case("content-length"))
                        .map_or(0, |(_, value)| value.trim().parse().unwrap());
                    peer.read_exact(&mut vec![0; length]).unwrap();
                    let body = r#"{"error":"binding_superseded"}"#;
                    write!(
                        peer,
                        "HTTP/1.1 401 Unauthorized\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    )
                    .unwrap();
                }
            });
            let run = off(journal.path());
            let (stdout, stderr, code) = run.output();
            assert_eq!(code, 0, "{stdout}{stderr}");
            assert!(stdout.contains("reason=superseded"), "{stdout}");
            assert_eq!(
                stderr,
                format!(
                    "{}\n",
                    window::text(
                        copy::cli_locale(),
                        "journal.window.backup.status.backup.off.superseded"
                    )
                )
            );
            let history = solstone_core_removals::history(journal.path(), 10).unwrap();
            assert_eq!(history.total, 0);
            broker.join().unwrap();
        }
    }

    #[test]
    fn off_help_unconfirmed_and_invalid_options_do_not_select_owned_execution() {
        for args in [
            vec!["off".into()],
            vec!["off".into(), "--help".into()],
            vec!["off".into(), "--wat".into()],
            vec!["off".into(), "--".into(), "--yes".into()],
            vec![
                "off".into(),
                "--also-delete".into(),
                "0123456789abcdef".into(),
            ],
            vec!["off".into(), "--yes".into(), "--also-delete".into()],
        ] {
            assert!(owned_teardown_options(&args).is_none());
            assert_eq!(classify_tool_resolution(&args), None);
        }
    }

    #[test]
    fn whole_cli_result_is_send_static() {
        fn assert_closed<T: Send + 'static>() {}
        assert_closed::<OwnedTeardownCliRun>();
        assert_closed::<CliOutcome>();
    }
}
