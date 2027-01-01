// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native owner-facing `solstone-core install-models` orchestration.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use solstone_core_cli::{InstallModelsOptions, InstallModelsVariant};
use solstone_core_journal_config::{
    JournalConfigRead,
    parakeet_coreml::{parakeet_coreml_cache_dir, parakeet_coreml_model_root},
    read_journal_config,
};

/// RF-DETR assets are verified from the release tree, so this disclosure must
/// describe the bundled payload rather than an upstream or mirror endpoint.
fn rfdetr_bundled_asset_disclosure() -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled",
        [("version", &rfdetr_install::ENGINE_VERSION)],
    )
}

use solstone_core_assets::canonical_host_pair;
use solstone_core_local::install::rfdetr_readiness::RfdetrReadiness;
use solstone_core_local::install::{
    DispatchError, coreml_install, fingerprint, fit_report, install_parakeet_with_lease, lease,
    manifest, pins, rfdetr_install, status,
};
use solstone_core_transcribe::resolve_model_asset;

use crate::{
    EXIT_DATAERR, EXIT_IOERR, EXIT_TEMPFAIL, EXIT_UNAVAILABLE, EXIT_USAGE,
    eprint_journal_path_error, resolve_process_journal_path,
};

use solstone_core_check::evaluate_host_rfdetr_in;

fn rfdetr_ready_record(
    journal: &Path,
    os_name: &str,
    arch: &str,
    record: rfdetr_install::RfdetrInstallRecord,
) -> Result<rfdetr_install::RfdetrInstallRecord, rfdetr_install::RfdetrInstallError> {
    match evaluate_host_rfdetr_in(crate::host_locale(), journal, os_name, arch) {
        RfdetrReadiness::Ready { .. } => Ok(record),
        RfdetrReadiness::Unsupported { .. } => {
            Ok(rfdetr_install::RfdetrInstallRecord::PlatformUnavailable)
        }
        RfdetrReadiness::Degraded { detail, .. } => Err(rfdetr_install::RfdetrInstallError::new(
            "unrunnable",
            detail,
            69,
        )),
    }
}

const OBSERVE_POLL_INTERVAL: Duration = Duration::from_secs(1);
const OBSERVE_TIMEOUT: Duration = Duration::from_secs(60 * 60);
const OBSERVE_PROGRESS_INTERVAL: Duration = Duration::from_secs(10);

// Python reports all failures as stderr/exit 1. This native-only command has no
// caller that parses that status, so use the bin's sysexits convention instead:
// invalid variants use EX_USAGE, asset/ready-state corruption EX_DATAERR,
// unavailable host or fit EX_UNAVAILABLE, and lease waits EX_TEMPFAIL.
#[derive(Debug, Clone, PartialEq, Eq)]
struct HostPlatform {
    os_name: String,
    arch: String,
    journal_variant: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResolvedVariant {
    Cpu,
    Cuda,
    Coreml,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InstallerAction {
    Check,
    Install { force: bool },
}

type RfdetrInstaller<'a> = dyn FnMut(
        &Path,
        &str,
        &str,
        InstallerAction,
    ) -> Result<rfdetr_install::RfdetrInstallRecord, rfdetr_install::RfdetrInstallError>
    + 'a;
type CoremlInstaller<'a> = dyn FnMut(
        &Path,
        &Path,
        &JournalConfigRead,
        InstallerAction,
    ) -> Result<PathBuf, coreml_install::CoremlInstallError>
    + 'a;

struct ProviderInstallers<'a> {
    rfdetr: Box<RfdetrInstaller<'a>>,
    coreml: Box<CoremlInstaller<'a>>,
}

fn install_required_rfdetr(
    journal: &Path,
    host: &HostPlatform,
    options: &InstallModelsOptions,
    provider: &mut RfdetrInstaller<'_>,
    stdout: &mut Vec<String>,
) -> Result<(), rfdetr_install::RfdetrInstallError> {
    if rfdetr_install::rfdetr_uses_package_payload(&host.os_name, &host.arch) {
        let action = if options.check {
            InstallerAction::Check
        } else {
            InstallerAction::Install {
                force: options.force,
            }
        };
        return provider(journal, &host.os_name, &host.arch, action)
            .map(|_| ())
            .map_err(|error| {
                let message = solstone_core_cli_copy::display_for(crate::host_locale(), "journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or", [("error", &error)]);
                rfdetr_install::RfdetrInstallError::new(error.reason_code, message, error.exit_code)
            });
    }
    if rfdetr_install::rfdetr_artifact_key(&host.os_name, &host.arch).is_none() {
        stdout.push(solstone_core_cli_copy::display_for(crate::host_locale(), "journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform", [("os", &host.os_name), ("arch", &host.arch)]));
        return Ok(());
    }
    if options.check {
        provider(journal, &host.os_name, &host.arch, InstallerAction::Check)?;
        return Ok(());
    }
    let ready = if options.force {
        false
    } else {
        matches!(
            provider(journal, &host.os_name, &host.arch, InstallerAction::Check),
            Ok(rfdetr_install::RfdetrInstallRecord::Installed)
        )
    };
    if !ready {
        stdout.push(rfdetr_bundled_asset_disclosure());
        provider(
            journal,
            &host.os_name,
            &host.arch,
            InstallerAction::Install {
                force: options.force,
            },
        )?;
    }
    Ok(())
}

struct InstallModelsHooks<A> {
    asset_gate: A,
    parakeet_needed: fn(&Path, &str, &str) -> bool,
    report_override: Option<fit_report::FitReport>,
}

fn install_models_hooks<A>(
    asset_gate: A,
    report_override: Option<fit_report::FitReport>,
) -> InstallModelsHooks<A>
where
    A: FnMut(&str) -> Result<(), String>,
{
    InstallModelsHooks {
        asset_gate,
        parakeet_needed: solstone_core_system::speech_routing::parakeet_needed_on,
        report_override,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InstallModelsOutcome {
    resolved_variant: Option<ResolvedVariant>,
    exit_code: u8,
    stdout: Vec<String>,
    stderr: Vec<String>,
}

impl InstallModelsOutcome {
    fn success(variant: Option<ResolvedVariant>, stdout: Vec<String>) -> Self {
        Self {
            resolved_variant: variant,
            exit_code: 0,
            stdout,
            stderr: Vec::new(),
        }
    }

    fn failure(
        variant: Option<ResolvedVariant>,
        exit_code: u8,
        message: impl Into<String>,
    ) -> Self {
        Self {
            resolved_variant: variant,
            exit_code,
            stdout: Vec::new(),
            stderr: vec![message.into()],
        }
    }

    fn failure_with_stdout(
        variant: Option<ResolvedVariant>,
        exit_code: u8,
        message: impl Into<String>,
        stdout: Vec<String>,
    ) -> Self {
        Self {
            resolved_variant: variant,
            exit_code,
            stdout,
            stderr: vec![message.into()],
        }
    }
}

/// Collect process inputs only; all command decisions live in `run_inner`.
pub fn run(options: InstallModelsOptions) -> ExitCode {
    let (os_name, arch) = canonical_host_pair(std::env::consts::OS, std::env::consts::ARCH);
    let host = HostPlatform {
        os_name: os_name.to_owned(),
        arch: arch.to_owned(),
        journal_variant: std::env::var("JOURNAL_VARIANT").ok(),
    };
    let home_dir = std::env::home_dir().unwrap_or_default();
    let outcome = run_inner(
        host,
        || solstone_core_local::probe_nvidia_gpu().detected,
        options,
        || match resolve_process_journal_path() {
            Ok(journal) => Ok(journal.path),
            Err(error) => {
                eprint_journal_path_error(error);
                Err(())
            }
        },
        install_model,
        &home_dir,
    );
    for line in outcome.stdout {
        println!("{line}");
    }
    for line in outcome.stderr {
        eprintln!("{line}");
    }
    ExitCode::from(outcome.exit_code)
}

fn run_inner<P, J, I>(
    host: HostPlatform,
    nvidia_probe: P,
    options: InstallModelsOptions,
    journal_resolver: J,
    install_executor: I,
    home_dir: &Path,
) -> InstallModelsOutcome
where
    P: FnOnce() -> bool,
    J: FnOnce() -> Result<PathBuf, ()>,
    I: FnOnce(&Path, &HostPlatform, lease::InstallLease) -> Result<PathBuf, Box<DispatchError>>,
{
    run_inner_with(
        host,
        nvidia_probe,
        options,
        journal_resolver,
        install_models_hooks(
            |name: &str| {
                resolve_model_asset(name)
                    .map(|_| ())
                    .map_err(|error| error.render(crate::host_locale()))
            },
            None,
        ),
        ProviderInstallers {
            rfdetr: Box::new(|journal, os_name, arch, action| match action {
                InstallerAction::Check => rfdetr_install::check_rfdetr_model_in(
                    crate::host_locale(),
                    journal,
                    os_name,
                    arch,
                )
                .and_then(|record| rfdetr_ready_record(journal, os_name, arch, record)),
                InstallerAction::Install { force } => rfdetr_install::install_rfdetr_in(
                    crate::host_locale(),
                    journal,
                    os_name,
                    arch,
                    force,
                )
                .and_then(|record| rfdetr_ready_record(journal, os_name, arch, record)),
            }),
            coreml: Box::new(|journal, home_dir, config, action| match action {
                InstallerAction::Check => {
                    coreml_install::check_parakeet_coreml_install(home_dir, config).map(|()| {
                        parakeet_coreml_model_root(&parakeet_coreml_cache_dir(config, home_dir))
                    })
                }
                InstallerAction::Install { force } => {
                    let lease = solstone_core_local::install::lease::acquire(journal, "parakeet")
                        .map_err(|e| {
                            coreml_install::CoremlInstallError::new(
                                "install_busy",
                                solstone_core_local::install::io_detail(e),
                                EXIT_TEMPFAIL,
                            )
                        })?
                        .ok_or_else(|| {
                            coreml_install::CoremlInstallError::new(
                                "install_busy",
                                solstone_core_cli_copy::render_for(crate::host_locale(), "journal.cli.host.install.models.run.inner.speech.install.already.running.wait", &[]),
                                EXIT_TEMPFAIL,
                            )
                        })?;
                    coreml_install::run_coreml_parakeet_attempt(
                        journal,
                        &lease,
                        home_dir,
                        config,
                        force,
                        |_| {},
                    )
                }
            }),
        },
        install_executor,
        home_dir,
    )
}

#[allow(clippy::too_many_arguments)] // The injected home is a deliberate test-safety seam.
fn run_inner_with<'a, P, J, A, I>(
    host: HostPlatform,
    nvidia_probe: P,
    options: InstallModelsOptions,
    journal_resolver: J,
    mut hooks: InstallModelsHooks<A>,
    mut providers: ProviderInstallers<'a>,
    install_executor: I,
    home_dir: &Path,
) -> InstallModelsOutcome
where
    P: FnOnce() -> bool,
    J: FnOnce() -> Result<PathBuf, ()>,
    A: FnMut(&str) -> Result<(), String>,
    I: FnOnce(&Path, &HostPlatform, lease::InstallLease) -> Result<PathBuf, Box<DispatchError>>,
{
    if options.required_only {
        let journal = match journal_resolver() {
            Ok(journal) => journal,
            Err(()) => {
                return InstallModelsOutcome {
                    resolved_variant: None,
                    exit_code: EXIT_TEMPFAIL,
                    stdout: Vec::new(),
                    stderr: Vec::new(),
                };
            }
        };
        let mut provider_stdout = Vec::new();
        if let Err(error) = install_required_rfdetr(
            &journal,
            &host,
            &options,
            providers.rfdetr.as_mut(),
            &mut provider_stdout,
        ) {
            return InstallModelsOutcome::failure_with_stdout(
                None,
                error.exit_code,
                error.to_string(),
                provider_stdout,
            );
        }
        return InstallModelsOutcome::success(None, provider_stdout);
    }

    let variant = match resolve_variant(&options, &host, nvidia_probe) {
        Ok(variant) => variant,
        Err(message) => return InstallModelsOutcome::failure(None, EXIT_USAGE, message),
    };

    // Intentionally no native equivalent of `solstone/think/provider_cache_seed.py` here:
    // it is a developer-worktree hardlink convenience, and this owner-facing subcommand
    // has no developer-worktree cache-seeding path.
    for asset in [
        "wespeaker-resnet34-256.onnx",
        "pyannote-segmentation-3.0.onnx",
    ] {
        if let Err(error) = (hooks.asset_gate)(asset) {
            return InstallModelsOutcome::failure(
                variant,
                EXIT_DATAERR,
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed",
                    [("error", &error)],
                ),
            );
        }
    }

    let journal = match journal_resolver() {
        Ok(journal) => journal,
        Err(()) => {
            return InstallModelsOutcome {
                resolved_variant: variant,
                exit_code: EXIT_TEMPFAIL,
                stdout: Vec::new(),
                stderr: Vec::new(),
            };
        }
    };
    let mut provider_stdout = Vec::new();
    if let Err(error) = install_required_rfdetr(
        &journal,
        &host,
        &options,
        providers.rfdetr.as_mut(),
        &mut provider_stdout,
    ) {
        return InstallModelsOutcome::failure_with_stdout(
            variant,
            error.exit_code,
            error.to_string(),
            provider_stdout,
        );
    }

    let Some(variant) = variant else {
        return InstallModelsOutcome::success(
            None,
            [
                provider_stdout,
                vec![parakeet_without_download(&host.os_name, &host.arch)],
            ]
            .concat(),
        );
    };

    // A journal whose speech goes to a speech pack or to confidential processing never runs
    // Parakeet, so setup doesn't fetch it. Naming a variant still does.
    if options.variant == InstallModelsVariant::Auto
        && !options.force
        && !(hooks.parakeet_needed)(&journal, &host.os_name, &host.arch)
    {
        return InstallModelsOutcome::success(
            Some(variant),
            [
                provider_stdout,
                vec![solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    if options.check {
                        "journal.cli.doctor.parakeet.not.used"
                    } else {
                        "journal.cli.host.install.models.parakeet.not.used"
                    },
                    &[],
                )],
            ]
            .concat(),
        );
    }

    if variant == ResolvedVariant::Coreml {
        let config = match read_journal_config(&journal) {
            Ok(config) => config,
            Err(error) => {
                return InstallModelsOutcome::failure_with_stdout(
                    Some(variant),
                    EXIT_DATAERR,
                    error.render(crate::host_locale()),
                    provider_stdout,
                );
            }
        };
        let action = if options.check {
            InstallerAction::Check
        } else {
            InstallerAction::Install {
                force: options.force,
            }
        };
        return match (providers.coreml)(&journal, home_dir, &config, action) {
            Ok(path) => InstallModelsOutcome {
                resolved_variant: Some(variant),
                exit_code: 0,
                stdout: [provider_stdout, vec![ready_line(&path)]].concat(),
                stderr: (!options.check)
                    .then(|| solstone_core_cli_copy::render_for(crate::host_locale(), "journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt", &[]))
                    .into_iter()
                    .collect(),
            },
            Err(error) => InstallModelsOutcome::failure_with_stdout(
                Some(variant),
                error.exit_code,
                error.into_detail().render(crate::host_locale()),
                provider_stdout,
            ),
        };
    }

    let key = match pins::parakeet_artifact_key(&host.os_name, &host.arch) {
        Ok(key) => key,
        Err(error) => {
            return InstallModelsOutcome::failure_with_stdout(
                Some(variant),
                EXIT_DATAERR,
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.install.speech.platform",
                    [("os_name", &error.os_name), ("arch", &error.arch)],
                ),
                provider_stdout,
            );
        }
    };
    if options.check {
        return match parakeet_ready(&journal, &key) {
            Ok(path) => InstallModelsOutcome::success(
                Some(variant),
                [provider_stdout, vec![ready_line(&path)]].concat(),
            ),
            Err(message) => InstallModelsOutcome::failure_with_stdout(
                Some(variant),
                EXIT_DATAERR,
                message,
                provider_stdout,
            ),
        };
    }
    if !options.force
        && let Ok(path) = parakeet_ready(&journal, &key)
    {
        return InstallModelsOutcome::success(
            Some(variant),
            [provider_stdout, vec![ready_line(&path)]].concat(),
        );
    }

    let report = hooks.report_override.unwrap_or_else(|| {
        fit_report::build_parakeet_fit_report_in(
            crate::host_locale(),
            &journal,
            &host.os_name,
            &host.arch,
        )
    });
    let rendered = fit_report::render_fit_report_in(crate::host_locale(), &report);
    if report.overall() == fit_report::FitSeverity::Blocked {
        return InstallModelsOutcome::failure_with_stdout(
            Some(variant),
            EXIT_UNAVAILABLE,
            rendered,
            provider_stdout,
        );
    }
    let mut stderr = Vec::new();
    if report.overall() == fit_report::FitSeverity::Warning {
        stderr.push(rendered);
    }

    let target_sha = match parakeet_target_sha(&journal, &host) {
        Ok(value) => value,
        Err(error) => {
            return InstallModelsOutcome::failure(Some(variant), EXIT_DATAERR, error.to_string());
        }
    };
    let held = match lease::acquire(&journal, "parakeet") {
        Ok(value) => value,
        Err(error) => {
            return InstallModelsOutcome::failure(
                Some(variant),
                EXIT_IOERR,
                solstone_core_local::install::io_detail(error).render(crate::host_locale()),
            );
        }
    };
    let model = match held {
        Some(held) => match install_with_live_progress(&journal, &host, held, install_executor) {
            Ok(path) => path,
            Err(error) => {
                return InstallModelsOutcome::failure(
                    Some(variant),
                    error.exit_code,
                    install_error_message(*error),
                );
            }
        },
        None => {
            let observed = observe_parakeet_with(
                &journal,
                &key,
                &target_sha,
                variant,
                OBSERVE_POLL_INTERVAL,
                |state| {
                    let suffix = state
                        .progress_bytes_received
                        .map(|received| match state.progress_bytes_total {
                            Some(total) => format!(" {received}/{total}"),
                            None => format!(" {received}"),
                        })
                        .unwrap_or_default();
                    eprintln!(
                        "{}",
                        solstone_core_cli_copy::display_for(
                            crate::host_locale(),
                            "journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix",
                            [("state", &state.install_state), ("suffix", &suffix)]
                        )
                    );
                },
            );
            match observed {
                Ok(path) => path,
                Err(outcome) => return outcome,
            }
        }
    };
    provider_stdout.push(ready_line(&model));
    InstallModelsOutcome {
        resolved_variant: Some(variant),
        exit_code: 0,
        stdout: provider_stdout,
        stderr,
    }
}

/// Wait for the installer that holds the lease, then require the model it was
/// installing. A record that moves to another target is a refusal, whatever
/// state the other install is in.
fn observe_parakeet_with<P>(
    journal: &Path,
    key: &str,
    target_sha: &str,
    variant: ResolvedVariant,
    poll_interval: Duration,
    progress: P,
) -> Result<PathBuf, InstallModelsOutcome>
where
    P: FnMut(&status::InstallStatus),
{
    let refuse = |exit_code, message: String| {
        Err(InstallModelsOutcome::failure(
            Some(variant),
            exit_code,
            message,
        ))
    };
    let render = |id| solstone_core_cli_copy::render_for(crate::host_locale(), id, &[]);
    const DIFFERENT_TARGET: &str =
        "journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for";

    let current = match status::read_status(journal, "parakeet") {
        Ok(status) => status,
        Err(error) => {
            return refuse(EXIT_IOERR, error.into_detail().render(crate::host_locale()));
        }
    };
    if !status::is_in_flight(&current.install_state)
        || current.target_fingerprint_sha256.as_deref() != Some(target_sha)
    {
        return refuse(EXIT_TEMPFAIL, render(DIFFERENT_TARGET));
    }
    match status::observe_attempt(
        journal,
        "parakeet",
        target_sha,
        poll_interval,
        OBSERVE_TIMEOUT,
        OBSERVE_PROGRESS_INTERVAL,
        progress,
    ) {
        Ok(status::ObserveAttempt::Terminal(state)) if state.install_state == "installed" => {
            parakeet_ready(journal, key).or_else(|message| refuse(EXIT_DATAERR, message))
        }
        Ok(status::ObserveAttempt::Terminal(state)) => refuse(
            EXIT_DATAERR,
            status::display_error(journal, &state, crate::host_locale()).unwrap_or_else(|| {
                render("journal.cli.host.install.models.run.inner.with.parakeet.install.failed")
            }),
        ),
        Ok(status::ObserveAttempt::DifferentTarget(_)) => {
            refuse(EXIT_TEMPFAIL, render(DIFFERENT_TARGET))
        }
        Ok(status::ObserveAttempt::TimedOut) => refuse(
            EXIT_TEMPFAIL,
            render(
                "journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install",
            ),
        ),
        Err(error) => refuse(EXIT_IOERR, error.into_detail().render(crate::host_locale())),
    }
}

fn install_with_live_progress<I>(
    journal: &Path,
    host: &HostPlatform,
    held: lease::InstallLease,
    install_executor: I,
) -> Result<PathBuf, Box<DispatchError>>
where
    I: FnOnce(&Path, &HostPlatform, lease::InstallLease) -> Result<PathBuf, Box<DispatchError>>,
{
    let model_name = pins::PARAKEET_MODEL.1;
    eprintln!(
        "{}",
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model",
            [("model_name", &model_name)]
        )
    );
    let (stop_tx, stop_rx) = mpsc::channel();
    let journal_path = journal.to_path_buf();
    let monitor = thread::spawn(move || {
        let mut last_line = None;
        let mut last_at: Option<Instant> = None;
        loop {
            if let Ok(state) = status::read_status(&journal_path, "parakeet") {
                let line = match state.install_state.as_str() {
                    "downloading" => {
                        let received = state.progress_bytes_received.unwrap_or(0);
                        match state.progress_bytes_total {
                            Some(total) if total == pins::PARAKEET_MODEL.4 => {
                                solstone_core_cli_copy::display_for(
                                    crate::host_locale(),
                                    "journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent",
                                    [
                                        ("model_name", &model_name),
                                        ("percent", &(received.saturating_mul(100) / total)),
                                        (
                                            "received",
                                            &format!("{:.1}", received as f64 / 1_000_000.0),
                                        ),
                                        ("total", &format!("{:.1}", total as f64 / 1_000_000.0)),
                                    ],
                                )
                            }
                            Some(total) if total > 0 => solstone_core_cli_copy::display_for(
                                crate::host_locale(),
                                "journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files",
                                [
                                    ("percent", &(received.saturating_mul(100) / total)),
                                    ("received", &format!("{:.1}", received as f64 / 1_000_000.0)),
                                    ("total", &format!("{:.1}", total as f64 / 1_000_000.0)),
                                ],
                            ),
                            _ => solstone_core_cli_copy::render_for(
                                crate::host_locale(),
                                "journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting",
                                &[],
                            ),
                        }
                    }
                    "verifying" => solstone_core_cli_copy::display_for(
                        crate::host_locale(),
                        "journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying",
                        [("model_name", &model_name)],
                    ),
                    _ => String::new(),
                };
                if !line.is_empty()
                    && (last_at.is_none_or(|at| at.elapsed() >= OBSERVE_PROGRESS_INTERVAL)
                        || (state.install_state == "verifying"
                            && last_line.as_ref() != Some(&line)))
                {
                    eprintln!("{line}");
                    last_line = Some(line);
                    last_at = Some(Instant::now());
                }
            }
            match stop_rx.recv_timeout(OBSERVE_POLL_INTERVAL) {
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                _ => break,
            }
        }
    });
    let result = install_executor(journal, host, held);
    let _ = stop_tx.send(());
    let _ = monitor.join();
    result
}

/// The line `install-models` prints when this host has no Parakeet download.
/// Windows is not unsupported: the speech engine and its model ship inside the
/// app package, so there is nothing to fetch, and saying "unsupported platform"
/// there told an owner their speech recognition did not work when it did.
fn parakeet_without_download(os: &str, arch: &str) -> String {
    if os == "windows" {
        solstone_core_cli_copy::render_for(crate::host_locale(), PARAKEET_BUNDLED_ON_WINDOWS, &[])
    } else {
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os",
            [("os", &os), ("arch", &arch)],
        )
    }
}

const PARAKEET_BUNDLED_ON_WINDOWS: &str = "journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside";

fn resolve_variant<P>(
    options: &InstallModelsOptions,
    host: &HostPlatform,
    nvidia_probe: P,
) -> Result<Option<ResolvedVariant>, String>
where
    P: FnOnce() -> bool,
{
    match options.variant {
        InstallModelsVariant::Cpu => {
            if host.os_name != "linux" {
                return Err(solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on",
                    [("os", &host.os_name)],
                ));
            }
            if !matches!(host.arch.as_str(), "x86_64" | "arm64") {
                return Err(solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch",
                    [("os", &host.os_name), ("arch", &host.arch)],
                ));
            }
            Ok(Some(ResolvedVariant::Cpu))
        }
        InstallModelsVariant::Cuda => {
            if host.os_name != "linux" {
                return Err(solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on",
                    [("os", &host.os_name)],
                ));
            }
            if host.arch != "x86_64" {
                return Err(solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch",
                    [("os", &host.os_name), ("arch", &host.arch)],
                ));
            }
            Ok(Some(ResolvedVariant::Cuda))
        }
        InstallModelsVariant::Coreml => {
            if host.os_name != "darwin" {
                return Err(solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on",
                    [("os", &host.os_name)],
                ));
            }
            if host.arch != "arm64" {
                return Err(solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch",
                    [("os", &host.os_name), ("arch", &host.arch)],
                ));
            }
            Ok(Some(ResolvedVariant::Coreml))
        }
        InstallModelsVariant::Auto => {
            if host.os_name == "darwin" && host.arch == "arm64" {
                return Ok(Some(ResolvedVariant::Coreml));
            }
            if host.os_name == "linux" && matches!(host.arch.as_str(), "x86_64" | "arm64") {
                if let Some(value) = host
                    .journal_variant
                    .as_deref()
                    .filter(|value| !value.is_empty())
                {
                    match value {
                        "cpu" => return Ok(Some(ResolvedVariant::Cpu)),
                        "cuda" if host.arch == "x86_64" => return Ok(Some(ResolvedVariant::Cuda)),
                        "cuda" => {
                            return Err(solstone_core_cli_copy::display_for(
                                crate::host_locale(),
                                "journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu",
                                [("os", &host.os_name), ("arch", &host.arch)],
                            ));
                        }
                        _ => {
                            return Err(solstone_core_cli_copy::display_for(
                                crate::host_locale(),
                                "journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu",
                                [("value", &value)],
                            ));
                        }
                    }
                }
                if host.arch != "x86_64" {
                    return Ok(Some(ResolvedVariant::Cpu));
                }
                return Ok(Some(if nvidia_probe() {
                    ResolvedVariant::Cuda
                } else {
                    ResolvedVariant::Cpu
                }));
            }
            Ok(None)
        }
    }
}

fn parakeet_target_sha(journal: &Path, host: &HostPlatform) -> Result<String, String> {
    let target = solstone_core_local::install::parakeet_target_for_platform(
        journal,
        &host.os_name,
        &host.arch,
    )
    .map_err(install_error_message)?;
    let text = fingerprint::canonical(target).map_err(|error| error.to_string())?;
    Ok(fingerprint::sha256(&text))
}

fn parakeet_ready(journal: &Path, key: &str) -> Result<PathBuf, String> {
    let paths = pins::parakeet_paths(journal, key);
    let model = PathBuf::from(paths["model_path"].as_str().ok_or(
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing",
            &[],
        ),
    )?);
    if !model.is_file() {
        return Err(solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model",
            [("path", &model.display())],
        ));
    }
    // The file alone doesn't show which model it is or that it finished
    // arriving. Require the installer's own record and the bytes it names.
    let proof = manifest::prove_manifest_required(
        &manifest::artifact_manifest_path(model.parent().expect("model path has a directory")),
        &pins::parakeet_model_identity(),
        &[pins::PARAKEET_MODEL.1],
    );
    if proof["status"] != "ready" {
        return Err(solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.record",
            [("path", &model.display())],
        ));
    }
    Ok(model)
}

fn install_model(
    journal: &Path,
    host: &HostPlatform,
    held: lease::InstallLease,
) -> Result<PathBuf, Box<DispatchError>> {
    let result =
        install_parakeet_with_lease(journal, &host.os_name, &host.arch, held).map_err(Box::new)?;
    Ok(PathBuf::from(
        result["install"]["model_path"]
            .as_str()
            .expect("parakeet install returned a model path"),
    ))
}

fn install_error_message(error: DispatchError) -> String {
    if error.envelope.error.is_some() {
        error.into_detail().render(crate::host_locale())
    } else {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.install.models.run.inner.with.parakeet.install.failed",
            &[],
        )
    }
}

/// Rebuilt from its components so a path joined from `/`-separated pieces
/// prints with one separator on Windows, where the journal root uses `\`.
fn ready_line(path: &Path) -> String {
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.install.models.ready.line.model.ready.path",
        [("path", &path.components().collect::<PathBuf>().display())],
    )
}

#[cfg(test)]
mod disclosure_tests {
    use super::rfdetr_bundled_asset_disclosure;
    use solstone_core_local::install::coreml_install::PARAKEET_COREML_DOWNLOAD_DISCLOSURE;

    /// Every artifact this verb fetches resolves through one primitive with a
    /// single-element host allowlist, so no disclosure it prints may name a
    /// third-party host. Asserting the origin IS named would pass on a sentence
    /// that named all three.
    #[test]
    fn native_download_disclosures_name_only_the_fetching_origin() {
        let line = PARAKEET_COREML_DOWNLOAD_DISCLOSURE;
        assert!(line.contains("updates.solstone.app"), "{line}");
        for third_party in ["github.com", "huggingface.co", "hf.co", "githubusercontent"] {
            assert!(!line.contains(third_party), "{line} names {third_party}");
        }
        let rfdetr = rfdetr_bundled_asset_disclosure();
        assert!(rfdetr.contains("verifying the bundled"));
        assert!(!rfdetr.contains("downloading"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    macro_rules! run_inner_with_test {
        (
            $host:expr,
            $probe:expr,
            $options:expr,
            $journal:expr,
            $asset_gate:expr,
            $report:expr,
            $rfdetr:expr,
            $coreml:expr,
            $executor:expr $(,)?
        ) => {{
            run_inner_with_test!(
                $host,
                $probe,
                $options,
                $journal,
                $asset_gate,
                $report,
                $rfdetr,
                $coreml,
                $executor,
                parakeet_needed: |_, _, _| true,
            )
        }};
        (
            $host:expr,
            $probe:expr,
            $options:expr,
            $journal:expr,
            $asset_gate:expr,
            $report:expr,
            $rfdetr:expr,
            $coreml:expr,
            $executor:expr,
            parakeet_needed: $needed:expr $(,)?
        ) => {{
            let home = tempfile::tempdir().unwrap();
            let mut hooks = install_models_hooks($asset_gate, $report);
            hooks.parakeet_needed = $needed;
            run_inner_with(
                $host,
                $probe,
                $options,
                $journal,
                hooks,
                ProviderInstallers {
                    rfdetr: Box::new($rfdetr),
                    coreml: Box::new($coreml),
                },
                $executor,
                home.path(),
            )
        }};
    }

    fn options(variant: InstallModelsVariant) -> InstallModelsOptions {
        InstallModelsOptions {
            check: false,
            force: false,
            required_only: false,
            variant,
        }
    }

    #[test]
    fn required_only_registers_bundled_rfdetr_without_optional_installers() {
        let journal = tempfile::tempdir().unwrap();
        let actions = std::cell::RefCell::new(Vec::new());
        let outcome = run_inner_with_test!(
            host("linux", "x86_64", Some("not-a-variant")),
            || panic!("required-only must not probe the optional STT variant"),
            InstallModelsOptions {
                required_only: true,
                ..options(InstallModelsVariant::Auto)
            },
            || Ok(journal.path().to_path_buf()),
            |_| panic!("required-only must not verify optional model assets"),
            None,
            |_, _, _, action| {
                actions.borrow_mut().push(action);
                match action {
                    InstallerAction::Check => Err(rfdetr_install::RfdetrInstallError::new(
                        "sidecar_missing",
                        "rf-detr sidecar missing",
                        EXIT_DATAERR,
                    )),
                    InstallerAction::Install { force: false } => {
                        Ok(rfdetr_install::RfdetrInstallRecord::Installed)
                    }
                    InstallerAction::Install { force: true } => {
                        panic!("required-only must preserve the default non-forced install")
                    }
                }
            },
            |_, _, _, _| panic!("required-only must not install Core ML"),
            |_, _, _| panic!("required-only must not install Parakeet"),
        );
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert_eq!(
            actions.into_inner(),
            [
                InstallerAction::Check,
                InstallerAction::Install { force: false }
            ]
        );
        assert_eq!(outcome.stdout, [rfdetr_bundled_asset_disclosure()]);
        assert!(
            !journal
                .path()
                .join("health")
                .join("providers")
                .join("parakeet.lease")
                .exists()
        );
    }

    fn host(os_name: &str, arch: &str, journal_variant: Option<&str>) -> HostPlatform {
        HostPlatform {
            os_name: os_name.to_owned(),
            arch: arch.to_owned(),
            journal_variant: journal_variant.map(ToOwned::to_owned),
        }
    }

    #[test]
    fn variant_matrix_normalizes_at_the_inner_operation() {
        let probe = || panic!("probe must not run");
        assert_eq!(
            resolve_variant(
                &options(InstallModelsVariant::Cpu),
                &host("darwin", "arm64", None),
                probe
            ),
            Err("variant 'cpu' not supported on darwin".to_owned())
        );
        assert_eq!(
            resolve_variant(
                &options(InstallModelsVariant::Cpu),
                &host("linux", "riscv64", None),
                || false
            ),
            Err("variant 'cpu' not supported on linux/riscv64".to_owned())
        );
        assert_eq!(
            resolve_variant(
                &options(InstallModelsVariant::Cuda),
                &host("linux", "arm64", None),
                || false
            ),
            Err("variant 'cuda' not supported on linux/arm64".to_owned())
        );
        assert_eq!(
            resolve_variant(
                &options(InstallModelsVariant::Auto),
                &host("linux", "arm64", Some("cuda")),
                || false
            ),
            Err("invalid JOURNAL_VARIANT='cuda'; use 'cpu' on linux/arm64".to_owned())
        );
        assert_eq!(
            resolve_variant(
                &options(InstallModelsVariant::Auto),
                &host("linux", "arm64", None),
                || panic!("probe must not run")
            ),
            Ok(Some(ResolvedVariant::Cpu))
        );
        assert_eq!(
            resolve_variant(
                &options(InstallModelsVariant::Auto),
                &host("linux", "x86_64", Some("")),
                || false
            ),
            Ok(Some(ResolvedVariant::Cpu))
        );
        assert_eq!(
            resolve_variant(
                &options(InstallModelsVariant::Auto),
                &host("linux", "x86_64", Some("foo")),
                || panic!("probe must not run")
            ),
            Err("invalid JOURNAL_VARIANT='foo'; use 'cpu' or 'cuda'".to_owned())
        );
    }

    #[test]
    fn variant_refusal_precedes_journal_resolution() {
        let outcome = run_inner_with_test!(
            host("linux", "arm64", None),
            || false,
            options(InstallModelsVariant::Cuda),
            || Err(()),
            |_| panic!("asset gate must not run"),
            None,
            |_, _, _, _| panic!("rf-detr installer must not run"),
            |_, _, _, _| panic!("coreml installer must not run"),
            |_, _, _| panic!("installer must not run"),
        );
        assert_eq!(outcome.exit_code, EXIT_USAGE);
        assert_eq!(
            outcome.stderr,
            ["variant 'cuda' not supported on linux/arm64"]
        );
    }

    #[test]
    fn windows_is_told_parakeet_ships_with_the_app_not_that_it_is_unsupported() {
        let line = parakeet_without_download("windows", "x86_64");
        assert_eq!(
            line,
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                PARAKEET_BUNDLED_ON_WINDOWS,
                &[]
            )
        );
        assert!(!line.contains("unsupported"));
    }

    #[test]
    fn raw_host_injected_into_run_inner_is_skipped_not_mapped() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with_test!(
            host("macos", "aarch64", None),
            || panic!("probe must not run"),
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, _| panic!("rf-detr installer must not run on an unmapped host"),
            |_, _, _, _| panic!("coreml installer must not run"),
            |_, _, _| panic!("installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(
            outcome.stdout,
            [
                "rf-detr install: unsupported platform macos/aarch64; skipping rf-detr object-detection assets",
                "parakeet install: unsupported platform macos/aarch64; supported: darwin/arm64, linux/x86_64"
            ]
        );
    }

    #[test]
    fn rfdetr_install_record_requires_a_launchable_supported_payload() {
        let journal = tempfile::tempdir().unwrap();
        let error = rfdetr_ready_record(
            journal.path(),
            "linux",
            "x86_64",
            rfdetr_install::RfdetrInstallRecord::Installed,
        )
        .expect_err("a supported host with no launchable payload is not ready");
        assert_eq!(error.reason_code, "unrunnable");
        assert_eq!(error.exit_code, 69);
    }

    #[test]
    fn install_required_rfdetr_does_not_skip_windows_x64() {
        let journal = tempfile::tempdir().unwrap();
        let host = host("windows", "x86_64", None);
        let opts = options(InstallModelsVariant::Auto);
        let mut called = false;
        let mut provider = |_journal: &Path, _os: &str, _arch: &str, _action: InstallerAction| {
            called = true;
            Ok(rfdetr_install::RfdetrInstallRecord::Installed)
        };
        let mut stdout = Vec::new();
        install_required_rfdetr(journal.path(), &host, &opts, &mut provider, &mut stdout)
            .expect("install_required_rfdetr succeeds");
        assert!(called, "provider was called");
        assert!(
            !stdout
                .iter()
                .any(|line| line.contains("unsupported platform windows/x86_64")),
            "stdout should not contain unsupported platform: {stdout:?}"
        );
    }

    #[test]
    fn windows_rfdetr_failure_preserves_reason_and_supplies_repair_guidance() {
        for check in [false, true] {
            let journal = tempfile::tempdir().unwrap();
            let mut opts = options(InstallModelsVariant::Auto);
            opts.check = check;
            opts.force = true;
            let mut provider = |_: &Path, _: &str, _: &str, action: InstallerAction| {
                assert_eq!(
                    action,
                    if check {
                        InstallerAction::Check
                    } else {
                        InstallerAction::Install { force: true }
                    }
                );
                Err(rfdetr_install::RfdetrInstallError::new(
                    "integrity_mismatch",
                    "digest mismatch",
                    65,
                ))
            };
            let error = install_required_rfdetr(
                journal.path(),
                &host("windows", "x86_64", None),
                &opts,
                &mut provider,
                &mut Vec::new(),
            )
            .unwrap_err();
            assert_eq!(error.reason_code, "integrity_mismatch");
            assert_eq!(error.exit_code, 65);
            assert!(error.to_string().contains("your journal"));
            assert!(!error.to_string().contains("solstone app"));
            assert!(error.to_string().contains("digest mismatch"));
            assert_eq!(std::fs::read_dir(journal.path()).unwrap().count(), 0);
        }
    }

    #[test]
    fn rfdetr_not_ready_supported_host_discloses_bundled_assets() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, action| match action {
                InstallerAction::Check => {
                    Ok(rfdetr_install::RfdetrInstallRecord::PlatformUnavailable)
                }
                InstallerAction::Install { force } => {
                    assert!(!force);
                    Ok(rfdetr_install::RfdetrInstallRecord::Installed)
                }
            },
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Install { force: false });
                Ok(journal.path().join("parakeet-tdt-0.6b-v3"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(outcome.stdout.contains(&rfdetr_bundled_asset_disclosure()));
        assert!(
            outcome
                .stdout
                .iter()
                .any(|line| line.contains(rfdetr_install::ENGINE_VERSION))
        );
    }

    #[test]
    fn rfdetr_check_on_installed_model_has_no_bundled_asset_disclosure() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            InstallModelsOptions {
                check: true,
                ..options(InstallModelsVariant::Auto)
            },
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Check);
                Ok(rfdetr_install::RfdetrInstallRecord::Installed)
            },
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Check);
                Ok(journal.path().join("parakeet-tdt-0.6b-v3"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(!outcome.stdout.contains(&rfdetr_bundled_asset_disclosure()));
    }

    #[test]
    fn rfdetr_ready_model_skips_reinstall() {
        let journal = tempfile::tempdir().unwrap();
        let mut actions = Vec::new();
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, action| {
                actions.push(action);
                Ok(rfdetr_install::RfdetrInstallRecord::Installed)
            },
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Install { force: false });
                Ok(journal.path().join("parakeet-tdt-0.6b-v3"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(!outcome.stdout.contains(&rfdetr_bundled_asset_disclosure()));
        assert_eq!(actions, vec![InstallerAction::Check]);
    }

    #[test]
    fn rfdetr_probe_error_falls_through_to_install() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, action| match action {
                InstallerAction::Check => Err(rfdetr_install::RfdetrInstallError::new(
                    "sidecar_missing",
                    "rf-detr sidecar missing",
                    65,
                )),
                InstallerAction::Install { force } => {
                    assert!(!force);
                    Ok(rfdetr_install::RfdetrInstallRecord::Installed)
                }
            },
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Install { force: false });
                Ok(journal.path().join("parakeet-tdt-0.6b-v3"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(outcome.stdout.contains(&rfdetr_bundled_asset_disclosure()));
    }

    #[test]
    fn rfdetr_force_discloses_even_when_installed() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            InstallModelsOptions {
                force: true,
                ..options(InstallModelsVariant::Auto)
            },
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Install { force: true });
                Ok(rfdetr_install::RfdetrInstallRecord::Installed)
            },
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Install { force: true });
                Ok(journal.path().join("parakeet-tdt-0.6b-v3"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(outcome.stdout.contains(&rfdetr_bundled_asset_disclosure()));
    }

    #[test]
    fn darwin_resolves_coreml_after_the_asset_gate_without_probing_nvidia() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::PlatformUnavailable),
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Install { force: false });
                Ok(journal.path().join("parakeet-tdt-0.6b-v3"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.resolved_variant, Some(ResolvedVariant::Coreml));
        assert_eq!(
            outcome.stderr,
            [coreml_install::PARAKEET_COREML_DOWNLOAD_DISCLOSURE]
        );
        assert_eq!(outcome.exit_code, 0);
    }

    #[test]
    fn bundled_asset_gate_names_only_speaker_assets_and_never_enters_the_installer() {
        let journal = tempfile::tempdir().unwrap();
        let mut seen = Vec::new();
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |asset| {
                seen.push(asset.to_owned());
                if asset == "pyannote-segmentation-3.0.onnx" {
                    Err("corrupt".to_owned())
                } else {
                    Ok(())
                }
            },
            None,
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::PlatformUnavailable),
            |_, _, _, _| panic!("coreml installer must not run"),
            |_, _, _| panic!("installer must not run"),
        );
        assert_eq!(outcome.exit_code, EXIT_DATAERR);
        assert_eq!(
            seen,
            [
                "wespeaker-resnet34-256.onnx",
                "pyannote-segmentation-3.0.onnx"
            ]
        );
        assert_journal_empty(journal.path());
    }

    #[test]
    fn blocked_fit_report_does_not_enter_the_installer() {
        let journal = tempfile::tempdir().unwrap();
        let report = fit_report::build_parakeet_fit_report_with_free_bytes(
            journal.path(),
            "linux",
            "x86_64",
            Ok(0),
        );
        let outcome = run_inner_with_test!(
            host("linux", "x86_64", None),
            || false,
            InstallModelsOptions {
                check: false,
                force: true,
                required_only: false,
                variant: InstallModelsVariant::Auto,
            },
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            Some(report),
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::PlatformUnavailable),
            |_, _, _, _| panic!("coreml installer must not run"),
            |_, _, _| panic!("installer must not run"),
        );
        assert_eq!(outcome.exit_code, EXIT_UNAVAILABLE);
    }

    #[test]
    fn warning_fit_report_is_stderr_and_allows_install() {
        let journal = tempfile::tempdir().unwrap();
        let mut report = fit_report::build_parakeet_fit_report_with_free_bytes(
            journal.path(),
            "linux",
            "x86_64",
            Ok(u64::MAX),
        );
        assert_eq!(report.overall(), fit_report::FitSeverity::Ok);
        report.checks.push(fit_report::FitCheck {
            name: "disk",
            severity: fit_report::FitSeverity::Warning,
            detail: "low headroom".to_owned(),
        });
        let rendered = fit_report::render_fit_report(&report);
        let model = journal.path().join("model.gguf");
        let mut installer_entered = false;
        let outcome = run_inner_with_test!(
            host("linux", "x86_64", None),
            || false,
            InstallModelsOptions {
                check: false,
                force: true,
                required_only: false,
                variant: InstallModelsVariant::Auto,
            },
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            Some(report),
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::PlatformUnavailable),
            |_, _, _, _| panic!("coreml installer must not run"),
            |_, _, _| {
                installer_entered = true;
                Ok(model)
            },
        );
        assert!(installer_entered);
        assert_eq!(outcome.exit_code, 0);
        assert!(
            outcome
                .stdout
                .iter()
                .any(|line| line.starts_with("model ready: "))
        );
        assert_eq!(outcome.stderr, [rendered]);
        // This exists to catch the Core ML disclosure leaking into a Linux
        // run. It keyed on "updates.solstone.app", which was unique to that
        // sentence when it was written and stopped being unique the moment a
        // second native disclosure named the same origin -- so it fired on a
        // line it was never about. Name the subject instead of a substring the
        // subject happens to share; that cannot be weakened by a third one.
        assert!(
            !outcome
                .stdout
                .iter()
                .chain(outcome.stderr.iter())
                .any(|line| line == coreml_install::PARAKEET_COREML_DOWNLOAD_DISCLOSURE)
        );
    }

    const SPEECH_KEY: &str = "x86_64-unknown-linux-gnu";

    fn roomy_report(journal: &Path) -> fit_report::FitReport {
        fit_report::build_parakeet_fit_report_with_free_bytes(
            journal,
            "linux",
            "x86_64",
            Ok(u64::MAX),
        )
    }

    fn stage_speech_model(journal: &Path) -> (PathBuf, PathBuf) {
        let model = solstone_core_local::install::test_hooks::stage_ready_parakeet(
            journal, SPEECH_KEY, true,
        )
        .model_path;
        let record = manifest::artifact_manifest_path(model.parent().unwrap());
        (model, record)
    }

    fn edit_record(record: &Path, edit: impl FnOnce(&mut serde_json::Value)) {
        let mut value = serde_json::from_slice(&fs::read(record).unwrap()).unwrap();
        edit(&mut value);
        fs::write(record, serde_json::to_vec(&value).unwrap()).unwrap();
    }

    /// Every path below `root` with its bytes, permissions and modified time.
    fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>, fs::Permissions, std::time::SystemTime)> {
        let mut found = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(path) = pending.pop() {
            let metadata = fs::metadata(&path).unwrap();
            let bytes = if metadata.is_dir() {
                pending.extend(
                    fs::read_dir(&path)
                        .unwrap()
                        .map(|entry| entry.unwrap().path()),
                );
                Vec::new()
            } else {
                fs::read(&path).unwrap()
            };
            found.push((
                path,
                bytes,
                metadata.permissions(),
                metadata.modified().unwrap(),
            ));
        }
        found.sort_by(|left, right| left.0.cmp(&right.0));
        found
    }

    #[test]
    fn speech_is_ready_only_with_a_record_that_matches_the_model() {
        type Damage = fn(&Path, &Path);
        let states: [(&str, Damage); 7] = [
            ("model missing", |model, _| fs::remove_file(model).unwrap()),
            ("record missing", |_, record| {
                fs::remove_file(record).unwrap();
            }),
            ("record malformed", |_, record| {
                fs::write(record, b"{").unwrap();
            }),
            ("record unreadable", |_, record| {
                fs::remove_file(record).unwrap();
                fs::create_dir(record).unwrap();
            }),
            ("record for another model", |_, record| {
                edit_record(record, |value| {
                    value["source"]["pin_identity"]["revision"] = "another".into();
                });
            }),
            ("record without the model", |_, record| {
                edit_record(record, |value| value["inventory"] = serde_json::json!([]));
            }),
            ("model changed at the same size", |model, _| {
                let mut bytes = fs::read(model).unwrap();
                bytes[0] ^= 1;
                fs::write(model, bytes).unwrap();
            }),
        ];
        let run = |journal: &Path, check: bool, entered: &mut u32| {
            run_inner_with_test!(
                host("linux", "x86_64", None),
                || false,
                InstallModelsOptions {
                    check,
                    ..options(InstallModelsVariant::Auto)
                },
                || Ok(journal.to_path_buf()),
                |_| Ok(()),
                Some(roomy_report(journal)),
                |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::Installed),
                |_, _, _, _| panic!("coreml installer must not run"),
                |journal: &Path, _, _| {
                    *entered += 1;
                    let _ = fs::remove_dir_all(journal.join("cache"));
                    Ok(stage_speech_model(journal).0)
                },
            )
        };

        let root = tempfile::tempdir().unwrap();
        let (model, _) = stage_speech_model(root.path());
        let before = snapshot(root.path());
        for check in [true, false] {
            let mut entered = 0;
            let outcome = run(root.path(), check, &mut entered);
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            assert_eq!(outcome.stdout, [ready_line(&model)]);
            assert_eq!(entered, 0, "a verified model is not installed again");
        }
        assert_eq!(snapshot(root.path()), before);

        let mut diagnostics = std::collections::BTreeMap::new();
        for (name, damage) in states {
            // One path for every state, so only the diagnostic can differ.
            fs::remove_dir_all(root.path().join("cache")).unwrap();
            let (model, record) = stage_speech_model(root.path());
            damage(&model, &record);
            let before = snapshot(root.path());
            let mut entered = 0;
            let checked = run(root.path(), true, &mut entered);
            assert_eq!(checked.exit_code, EXIT_DATAERR, "{name}: {checked:?}");
            assert_eq!(entered, 0, "{name}: a check installs nothing");
            assert_eq!(snapshot(root.path()), before, "{name}: a check writes");
            diagnostics.insert(name, checked.stderr);

            let repaired = run(root.path(), false, &mut entered);
            assert_eq!(repaired.exit_code, 0, "{name}: {repaired:?}");
            assert_eq!(entered, 1, "{name}: an ordinary run repairs");
        }
        let missing = diagnostics.remove("model missing").unwrap();
        assert!(diagnostics.values().all(|line| *line != missing));
    }

    #[test]
    fn waiting_for_another_speech_install_requires_the_same_target_and_its_record() {
        fn begin(journal: &Path, target: &str) -> status::InstallStatus {
            status::begin_or_replace(
                journal,
                "parakeet",
                "{}".into(),
                target.into(),
                None,
                "downloading",
                None,
            )
            .unwrap()
        }
        fn end(journal: &Path, current: status::InstallStatus, state: &str) {
            let next = status::transition(current, state, None, None).unwrap();
            status::write_status(journal, next).unwrap();
        }
        type Change = fn(&Path);
        let cases: [(&str, Change, Option<u8>); 5] = [
            (
                "another target downloading",
                |journal| drop(begin(journal, "other")),
                Some(EXIT_TEMPFAIL),
            ),
            (
                "another target installed",
                |journal| {
                    stage_speech_model(journal);
                    end(journal, begin(journal, "other"), "installed");
                },
                Some(EXIT_TEMPFAIL),
            ),
            (
                "installed without its record",
                |journal| {
                    let current = status::read_status(journal, "parakeet").unwrap();
                    end(journal, current, "installed");
                },
                Some(EXIT_DATAERR),
            ),
            (
                "installed with its record",
                |journal| {
                    stage_speech_model(journal);
                    let current = status::read_status(journal, "parakeet").unwrap();
                    end(journal, current, "installed");
                },
                None,
            ),
            (
                "failed",
                |journal| {
                    let current = status::read_status(journal, "parakeet").unwrap();
                    end(journal, current, "failed");
                },
                Some(EXIT_DATAERR),
            ),
        ];
        for (name, change, refused) in cases {
            let root = tempfile::tempdir().unwrap();
            let journal = root.path();
            let (model, record) = stage_speech_model(journal);
            fs::remove_file(&record).unwrap();
            let _lease = lease::acquire(journal, "parakeet").unwrap().unwrap();
            begin(journal, "watched");
            let mut waited = false;
            let outcome = observe_parakeet_with(
                journal,
                SPEECH_KEY,
                "watched",
                ResolvedVariant::Cpu,
                Duration::ZERO,
                |_| {
                    if !waited {
                        waited = true;
                        change(journal);
                    }
                },
            );
            assert!(waited, "{name}");
            assert_eq!(
                outcome.map_err(|refusal| refusal.exit_code),
                refused.map_or(Ok(model), Err),
                "{name}"
            );
        }
    }

    #[test]
    fn delegated_installer_receives_the_simulated_host() {
        let journal = tempfile::tempdir().unwrap();
        let report = fit_report::build_parakeet_fit_report_with_free_bytes(
            journal.path(),
            "linux",
            "arm64",
            Ok(u64::MAX),
        );
        let model = journal.path().join("model.gguf");
        let outcome = run_inner_with_test!(
            host("linux", "arm64", None),
            || panic!("probe must not run"),
            InstallModelsOptions {
                check: false,
                force: true,
                required_only: false,
                variant: InstallModelsVariant::Auto,
            },
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            Some(report),
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::PlatformUnavailable),
            |_, _, _, _| panic!("coreml installer must not run"),
            |_, delegated_host, _| {
                assert_eq!(delegated_host.os_name, "linux");
                assert_eq!(delegated_host.arch, "arm64");
                Ok(model)
            },
        );
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
    }

    #[test]
    fn a_journal_that_never_uses_parakeet_downloads_it_only_when_told_to() {
        let journal = tempfile::tempdir().unwrap();
        let run = |os, arch, options, needed| {
            let (mut coreml, mut parakeet) = (false, false);
            let outcome = run_inner_with_test!(
                host(os, arch, None),
                || false,
                options,
                || Ok(journal.path().to_path_buf()),
                |_| Ok(()),
                Some(roomy_report(journal.path())),
                |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::Installed),
                |_, _, _, _| {
                    coreml = true;
                    Ok(journal.path().join("coreml"))
                },
                |_, _, _| {
                    parakeet = true;
                    Ok(journal.path().join("model.gguf"))
                },
                parakeet_needed: needed,
            );
            assert_eq!(outcome.exit_code, 0, "{outcome:?}");
            (coreml || parakeet, outcome.stdout.concat())
        };
        for (os, arch, named) in [
            ("linux", "x86_64", InstallModelsVariant::Cpu),
            ("darwin", "arm64", InstallModelsVariant::Coreml),
        ] {
            let auto = || options(InstallModelsVariant::Auto);
            let (installed, said) = run(os, arch, auto(), |_, _, _| false);
            assert!(!installed, "{os}");
            assert!(said.contains("wasn't downloaded"), "{said}");
            let check = InstallModelsOptions {
                check: true,
                ..auto()
            };
            let (installed, said) = run(os, arch, check, |_, _, _| false);
            assert!(!installed && !said.contains("--force"), "{os}: {said}");

            let force = InstallModelsOptions {
                force: true,
                ..auto()
            };
            assert!(run(os, arch, force, |_, _, _| false).0, "{os}");
            assert!(run(os, arch, options(named), |_, _, _| false).0, "{os}");
            assert!(run(os, arch, auto(), |_, _, _| true).0, "{os}");
        }
    }

    #[test]
    fn posix_default_runs_parakeet() {
        let journal = tempfile::tempdir().unwrap();
        let mut parakeet_called = false;
        let outcome = run_inner_with_test!(
            host("linux", "x86_64", None),
            || false,
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::Installed),
            |_, _, _, _| panic!("coreml installer must not run"),
            |_, _, _| {
                parakeet_called = true;
                Ok(journal.path().join("model.gguf"))
            },
        );
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(parakeet_called);
    }

    #[test]
    fn posix_check_runs_coreml() {
        let journal = tempfile::tempdir().unwrap();
        let mut coreml_called = false;
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            InstallModelsOptions {
                check: true,
                ..options(InstallModelsVariant::Auto)
            },
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, action| {
                assert_eq!(action, InstallerAction::Check);
                Ok(rfdetr_install::RfdetrInstallRecord::Installed)
            },
            |_, _, _, action| {
                coreml_called = true;
                assert_eq!(action, InstallerAction::Check);
                Ok(journal.path().join("coreml"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(coreml_called);
    }

    #[test]
    fn darwin_default_runs_coreml() {
        let journal = tempfile::tempdir().unwrap();
        let mut coreml_called = false;
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            options(InstallModelsVariant::Auto),
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::Installed),
            |_, _, _, action| {
                coreml_called = true;
                assert_eq!(action, InstallerAction::Install { force: false });
                Ok(journal.path().join("coreml"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0, "{outcome:?}");
        assert!(coreml_called);
    }

    fn assert_journal_empty(journal: &Path) {
        fn collect_entries(directory: &Path, entries: &mut Vec<PathBuf>) {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                entries.push(path.clone());
                if path.is_dir() {
                    collect_entries(&path, entries);
                }
            }
        }

        let mut entries = Vec::new();
        collect_entries(journal, &mut entries);
        assert!(entries.is_empty(), "journal was mutated: {entries:?}");
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn coreml_heal_refresh_and_install_models_share_the_parakeet_lease() {
        let journal = tempfile::tempdir().unwrap();

        let mut opts = options(InstallModelsVariant::Auto);
        opts.check = true;
        let mut check_called = false;
        let outcome = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            opts,
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::Installed),
            |_, _, _, action| {
                check_called = true;
                assert_eq!(action, InstallerAction::Check);
                Ok(journal.path().join("coreml"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(check_called);
        assert!(
            !journal
                .path()
                .join("health")
                .join("providers")
                .join("parakeet.lease")
                .exists()
        );

        let mut opts_force = options(InstallModelsVariant::Auto);
        opts_force.force = true;
        let mut force_called = false;
        let outcome_force = run_inner_with_test!(
            host("darwin", "arm64", None),
            || panic!("probe must not run"),
            opts_force,
            || Ok(journal.path().to_path_buf()),
            |_| Ok(()),
            None,
            |_, _, _, _| Ok(rfdetr_install::RfdetrInstallRecord::Installed),
            |_, _, _, action| {
                force_called = true;
                assert_eq!(action, InstallerAction::Install { force: true });
                Ok(journal.path().join("coreml"))
            },
            |_, _, _| panic!("parakeet installer must not run"),
        );
        assert_eq!(outcome_force.exit_code, 0);
        assert!(force_called);
    }
}
