// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native owner-facing `solstone-core install-provider` orchestration.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use serde_json::{Value, json};
use solstone_core_assets::canonical_host_pair;
use solstone_core_cli::InstallProviderOptions;
use solstone_core_journal_config::read_journal_config;
use solstone_core_local::install::{
    DispatchError, InstallVerb, dispatch, fingerprint, fit_report, install_parakeet_with_lease,
    lease, local_backend_choice, mlx_candidate, pins, readiness, status,
};
use solstone_core_local::{
    MemorySource, bundled_local_model_holds_gpu, probe_nvidia_gpu, select_device,
};
use solstone_core_segment::{SupervisorRefusal, is_solstone_up, require_solstone_with};
#[cfg(test)]
use solstone_core_system::provider_runtime::decide_parakeet_auto_placement;
use solstone_core_system::provider_runtime::parakeet_placement_for_devices;

use crate::{EXIT_TEMPFAIL, eprint_journal_path_error, resolve_process_journal_path};

const OBSERVE_POLL_INTERVAL: Duration = Duration::from_secs(1);
const OBSERVE_TIMEOUT: Duration = Duration::from_secs(60 * 60);
const OBSERVE_PROGRESS_INTERVAL: Duration = Duration::from_secs(10);
// Every byte this verb fetches resolves through `Artifact::origin_key` against a
// single-element host allowlist, so naming github.com and huggingface.co here
// would name two parties the native path never contacts. Carried verbatim from
// the reference's post-flip wording rather than re-authored.
const PARAKEET_DOWNLOAD_DISCLOSURE: &str =
    "journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model";
const LOCAL_DOWNLOAD_DISCLOSURE: &str =
    "journal.cli.host.install.provider.global.local.model.assets.downloading.llama";
const WINDOWS_PARAKEET_BUNDLED: &str =
    "journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech";
const MAC_PARAKEET_UNAVAILABLE: &str =
    "journal.cli.host.install.provider.global.parakeet.cpp.can.t.run";
const WINDOWS_LOCAL_DOWNLOAD_DISCLOSURE: &str =
    "journal.cli.host.install.provider.global.local.thinking.downloads.model.and";
const MLX_LOCAL_DOWNLOAD_DISCLOSURE: &str =
    "journal.cli.host.install.provider.global.local.thinking.downloads.model.apache";

#[derive(Debug, Clone, PartialEq, Eq)]
struct InstallProviderOutcome {
    exit_code: u8,
    stdout: Vec<String>,
    stderr: Vec<String>,
}

impl InstallProviderOutcome {
    fn success(stdout: Vec<String>, stderr: Vec<String>) -> Self {
        Self {
            exit_code: 0,
            stdout,
            stderr,
        }
    }

    fn failure(exit_code: u8, message: impl Into<String>) -> Self {
        Self {
            exit_code,
            stdout: Vec::new(),
            stderr: vec![message.into()],
        }
    }
}

/// Map a supervisor refusal onto the reference's observable surface.
///
/// Measured against the reference: with the stack down, `install-provider`
/// exits 1 after printing the supervisor line, and exits 75 with **zero** bytes
/// of stderr when `SOL_SUPERVISOR_SPAWNED=1` -- the supervisor's own spawn path
/// is the caller least able to notice a spurious line.
fn supervisor_refusal_outcome(refusal: SupervisorRefusal) -> InstallProviderOutcome {
    InstallProviderOutcome {
        exit_code: match refusal {
            SupervisorRefusal::SpawnedUnavailable => EXIT_TEMPFAIL,
            SupervisorRefusal::Unavailable => 1,
        },
        stdout: Vec::new(),
        stderr: refusal
            .message()
            .map(|_| {
                solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    "journal.cli.streams.supervisor",
                    &[],
                )
            })
            .into_iter()
            .collect(),
    }
}

/// The reference gates this verb on the journal service *after* argument
/// parsing and *before* validating the provider name, and it reaches the gate
/// through `read_service_port`, which swallows a journal it cannot resolve. So
/// an unresolvable journal refuses as "not running" rather than as a path
/// error, and `.ok()` here is that behaviour, not a swallowed failure.
fn supervisor_preflight() -> Result<(), SupervisorRefusal> {
    let journal = resolve_process_journal_path().ok().map(|line| line.path);
    require_solstone_with(
        |name| std::env::var(name).ok(),
        || journal.as_deref().is_some_and(is_solstone_up),
    )
}

/// Collect process inputs only; command decisions live in `run_inner`.
pub fn run(options: InstallProviderOptions) -> ExitCode {
    if let Err(refusal) = supervisor_preflight() {
        let outcome = supervisor_refusal_outcome(refusal);
        for line in outcome.stderr {
            eprintln!("{line}");
        }
        return ExitCode::from(outcome.exit_code);
    }
    let is_local = options.name == "local";
    let outcome = run_inner(
        options,
        || match resolve_process_journal_path() {
            Ok(journal) => Ok(journal.path),
            Err(error) => {
                eprint_journal_path_error(error);
                Err(())
            }
        },
        move |journal| {
            let (os_name, arch) = canonical_host_pair(std::env::consts::OS, std::env::consts::ARCH);
            readiness_for(journal, is_local, os_name, arch)
        },
        install_parakeet,
        install_local,
    );
    for line in outcome.stdout {
        println!("{line}");
    }
    for line in outcome.stderr {
        eprintln!("{line}");
    }
    ExitCode::from(outcome.exit_code)
}

fn run_inner<J, R, P, L>(
    options: InstallProviderOptions,
    journal_resolver: J,
    readiness_provider: R,
    parakeet_executor: P,
    local_executor: L,
) -> InstallProviderOutcome
where
    J: FnOnce() -> Result<PathBuf, ()>,
    R: FnOnce(&Path) -> Value,
    P: FnOnce(&Path, lease::InstallLease) -> Result<Value, Box<DispatchError>>,
    L: FnOnce(
        &Path,
        solstone_core_local::LocalHardwareAdmission,
    ) -> Result<Value, Box<DispatchError>>,
{
    let (os_name, arch) = canonical_host_pair(std::env::consts::OS, std::env::consts::ARCH);
    run_inner_with(
        options,
        journal_resolver,
        readiness_provider,
        None,
        None,
        parakeet_executor,
        local_executor,
        os_name,
        arch,
    )
}

#[allow(clippy::too_many_arguments)] // Explicit platform injection is a testable host-boundary seam.
fn run_inner_with<J, R, P, L>(
    options: InstallProviderOptions,
    journal_resolver: J,
    readiness_provider: R,
    report_override: Option<fit_report::FitReport>,
    admission_override: Option<solstone_core_local::LocalHardwareAdmission>,
    parakeet_executor: P,
    local_executor: L,
    os_name: &str,
    arch: &str,
) -> InstallProviderOutcome
where
    J: FnOnce() -> Result<PathBuf, ()>,
    R: FnOnce(&Path) -> Value,
    P: FnOnce(&Path, lease::InstallLease) -> Result<Value, Box<DispatchError>>,
    L: FnOnce(
        &Path,
        solstone_core_local::LocalHardwareAdmission,
    ) -> Result<Value, Box<DispatchError>>,
{
    match options.name.as_str() {
        "parakeet" => {}
        "local" => {
            return run_local_inner_with_platform(
                journal_resolver,
                readiness_provider,
                report_override,
                admission_override,
                local_executor,
                os_name,
                arch,
            );
        }
        name => {
            return InstallProviderOutcome::failure(
                2,
                solstone_core_cli_copy::display_for(
                    crate::host_locale(),
                    "journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local",
                    [("provider", &reference_repr(name))],
                ),
            );
        }
    }

    let journal = match journal_resolver() {
        Ok(journal) => journal,
        Err(()) => {
            return InstallProviderOutcome {
                exit_code: 1,
                stdout: Vec::new(),
                stderr: Vec::new(),
            };
        }
    };
    if let Some(outcome) = parakeet_host_without_install(os_name) {
        return outcome;
    }
    let readiness = readiness_provider(&journal);
    let mut stderr = vec![solstone_core_cli_copy::render_for(
        crate::host_locale(),
        PARAKEET_DOWNLOAD_DISCLOSURE,
        &[],
    )];
    let readiness_status = readiness["status"].as_str().unwrap_or("proof-unavailable");
    if readiness_status == "ready" {
        let install = match status::read_status(&journal, "parakeet") {
            Ok(install) => install,
            Err(error) => return unavailable_status_error("parakeet", stderr, error),
        };
        stderr.push(solstone_core_cli_copy::render_for(
            crate::host_locale(),
            "journal.cli.host.install.provider.run.inner.with.parakeet.already.installed",
            &[],
        ));
        return InstallProviderOutcome::success(vec![render_status(&install)], stderr);
    }
    if matches!(readiness_status, "proof-unavailable" | "host-ineligible") {
        stderr.push(
            readiness["reason_code"]
                .as_str()
                .unwrap_or("readiness_unavailable")
                .to_owned(),
        );
        return InstallProviderOutcome {
            exit_code: 1,
            stdout: Vec::new(),
            stderr,
        };
    }

    let target_sha = match parakeet_target_sha(&journal, os_name, arch) {
        Ok(target_sha) => target_sha,
        Err(error) => {
            stderr.push(error);
            return InstallProviderOutcome {
                exit_code: 1,
                stdout: Vec::new(),
                stderr,
            };
        }
    };
    let held = match lease::acquire(&journal, "parakeet") {
        Ok(held) => held,
        Err(error) => {
            stderr
                .push(solstone_core_local::install::io_detail(error).render(crate::host_locale()));
            return InstallProviderOutcome {
                exit_code: 1,
                stdout: Vec::new(),
                stderr,
            };
        }
    };
    let Some(held) = held else {
        return observe_existing(&journal, "parakeet", &target_sha, stderr);
    };

    // Unlike install-models, this owner-facing Python-parity command reports
    // all refusal and installation failures as exit 1 rather than sysexits.
    let report = report_override.unwrap_or_else(|| {
        fit_report::build_parakeet_fit_report_in(crate::host_locale(), &journal, os_name, arch)
    });
    stderr.push(fit_report::render_fit_report_in(
        crate::host_locale(),
        &report,
    ));
    if report.overall() == fit_report::FitSeverity::Blocked {
        return InstallProviderOutcome {
            exit_code: 1,
            stdout: Vec::new(),
            stderr,
        };
    }

    match parakeet_executor(&journal, held) {
        Ok(result) => {
            let install = result["status"].clone();
            // The direct installer reports failure only for a terminal failed
            // status; observation below instead requires installed success.
            let exit_code = u8::from(install["install_state"] == "failed");
            InstallProviderOutcome {
                exit_code,
                stdout: vec![render_value(&install)],
                stderr,
            }
        }
        Err(error) => install_failure(&journal, "parakeet", *error, stderr),
    }
}

/// Hosts where this verb has nothing to fetch: Windows ships parakeet.cpp and
/// its model inside the signed journal package, and a mac cannot run it.
fn parakeet_host_without_install(os_name: &str) -> Option<InstallProviderOutcome> {
    match os_name {
        "windows" => Some(InstallProviderOutcome::success(
            Vec::new(),
            vec![solstone_core_cli_copy::render_for(
                crate::host_locale(),
                WINDOWS_PARAKEET_BUNDLED,
                &[],
            )],
        )),
        "darwin" => Some(InstallProviderOutcome::failure(
            1,
            solstone_core_cli_copy::render_for(crate::host_locale(), MAC_PARAKEET_UNAVAILABLE, &[]),
        )),
        _ => None,
    }
}

fn install_parakeet(
    journal: &Path,
    held: lease::InstallLease,
) -> Result<Value, Box<DispatchError>> {
    let (os_name, arch) = canonical_host_pair(std::env::consts::OS, std::env::consts::ARCH);
    install_parakeet_with_lease(journal, os_name, arch, held).map_err(Box::new)
}

fn install_local(
    journal: &Path,
    admission: solstone_core_local::LocalHardwareAdmission,
) -> Result<Value, Box<DispatchError>> {
    let owner = match solstone_core_system::process::current_process_identity() {
        Some(instance) if instance.birth.is_verifiable() => json!(instance),
        _ => {
            return Err(Box::new(DispatchError {
                detail: None,
                envelope: solstone_core_local::install::InstallEnvelope {
                    schema: "solstone-local-install-v1",
                    outcome: "error",
                    result: None,
                    error: Some(solstone_core_local::install::InstallError {
                        kind: "state".into(),
                        reason_code: "owner_unavailable".into(),
                        message: "could not capture installer process identity".into(),
                    }),
                },
                exit_code: 74,
            }));
        }
    };
    let mut payload = json!({
        "journal": journal.display().to_string(),
        "model_id": "local/qwen3.5-4b",
    });
    payload["owner"] = owner;
    let payload_map = payload.as_object().cloned().unwrap_or_default();
    let result = solstone_core_local::run_local_with_gpu_admission(&payload_map, admission)
        .map_err(Box::new)?;
    Ok(result)
}

fn run_local_inner_with_platform<J, R, L>(
    journal_resolver: J,
    readiness_provider: R,
    report_override: Option<fit_report::FitReport>,
    admission_override: Option<solstone_core_local::LocalHardwareAdmission>,
    install_executor: L,
    os_name: &str,
    arch: &str,
) -> InstallProviderOutcome
where
    J: FnOnce() -> Result<PathBuf, ()>,
    R: FnOnce(&Path) -> Value,
    L: FnOnce(
        &Path,
        solstone_core_local::LocalHardwareAdmission,
    ) -> Result<Value, Box<DispatchError>>,
{
    run_local_inner_with_platform_and_target_sha(
        journal_resolver,
        readiness_provider,
        report_override,
        admission_override,
        install_executor,
        local_target_sha,
        os_name,
        arch,
    )
}

fn finish_verified_retry(
    journal: &Path,
    prior: &status::InstallStatus,
    current: status::InstallStatus,
) -> Result<status::InstallStatus, status::StatusError> {
    let written = if current == *prior {
        let installed = status::transition(current, "installed", None, None)?;
        status::write_status(journal, installed)?
    } else {
        current
    };
    // A watcher can finish the same attempt first. The status writer returns
    // that terminal record unchanged, even when it records a failure.
    if written.install_state != "installed"
        || written.attempt_id != prior.attempt_id
        || written.owner != prior.owner
        || written.target_fingerprint_sha256 != prior.target_fingerprint_sha256
    {
        return Err(status::StatusError::Diagnostic(
            solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight",
                [],
            ),
        ));
    }
    Ok(written)
}

#[allow(clippy::too_many_arguments)] // Explicit platform injection is a testable host-boundary seam.
fn run_local_inner_with_platform_and_target_sha<J, R, L, T>(
    journal_resolver: J,
    readiness_provider: R,
    report_override: Option<fit_report::FitReport>,
    admission_override: Option<solstone_core_local::LocalHardwareAdmission>,
    install_executor: L,
    target_sha_provider: T,
    os_name: &str,
    arch: &str,
) -> InstallProviderOutcome
where
    J: FnOnce() -> Result<PathBuf, ()>,
    R: FnOnce(&Path) -> Value,
    L: FnOnce(
        &Path,
        solstone_core_local::LocalHardwareAdmission,
    ) -> Result<Value, Box<DispatchError>>,
    T: Fn(&Path) -> Result<String, String>,
{
    let journal = match journal_resolver() {
        Ok(journal) => journal,
        Err(()) => {
            return InstallProviderOutcome {
                exit_code: 1,
                stdout: Vec::new(),
                stderr: Vec::new(),
            };
        }
    };
    let mut stderr = vec![if os_name.eq_ignore_ascii_case("windows") {
        solstone_core_cli_copy::render_for(
            crate::host_locale(),
            WINDOWS_LOCAL_DOWNLOAD_DISCLOSURE,
            &[],
        )
    } else if os_name == "darwin" {
        solstone_core_cli_copy::render_for(crate::host_locale(), MLX_LOCAL_DOWNLOAD_DISCLOSURE, &[])
    } else {
        solstone_core_cli_copy::render_for(crate::host_locale(), LOCAL_DOWNLOAD_DISCLOSURE, &[])
    }];
    let prior = match status::read_status(&journal, "local") {
        Ok(value) => value,
        Err(error) => return unavailable_status_error("local", stderr, error),
    };
    // A previous writer may have finished the files but not the last status
    // write. Only an explicit retry can finish that attempt, under its lease.
    let repair = if prior.install_state == "verifying"
        && prior.attempt_id.is_some()
        && matches!(os_name, "linux" | "windows" | "darwin")
    {
        match lease::is_held(&journal, "local").and_then(|busy| {
            if busy {
                Ok(None)
            } else {
                lease::acquire(&journal, "local")
            }
        }) {
            Ok(value) => value,
            Err(error) => return unavailable_status_error("local", stderr, error.into()),
        }
    } else {
        None
    };
    let readiness = readiness_provider(&journal);
    let readiness_status = readiness["status"].as_str().unwrap_or("proof-unavailable");
    if readiness_status == "ready" {
        let mut install = match status::read_status(&journal, "local") {
            Ok(install) => install,
            Err(error) => return unavailable_status_error("local", stderr, error),
        };
        if repair.is_some()
            && readiness["ready"] == true
            && prior
                .target_fingerprint_sha256
                .as_deref()
                .is_some_and(|sha| {
                    !sha.is_empty()
                        && Some(sha) == readiness["target"]["target_fingerprint_sha256"].as_str()
                })
        {
            install = match finish_verified_retry(&journal, &prior, install) {
                Ok(written) => written,
                Err(error) => return unavailable_status_error("local", stderr, error),
            };
        }
        stderr.push(solstone_core_cli_copy::render_for(crate::host_locale(), "journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed", &[]));
        return InstallProviderOutcome::success(vec![render_status(&install)], stderr);
    }
    drop(repair);
    if matches!(readiness_status, "proof-unavailable" | "host-ineligible") {
        let reason_code = readiness["reason_code"]
            .as_str()
            .unwrap_or("readiness_unavailable");
        if let Err(error) =
            status::record_terminal_refusal(&journal, "local", reason_code, reason_code)
        {
            stderr.push(error.into_detail().render(crate::host_locale()));
        }
        stderr.push(reason_code.to_owned());
        return InstallProviderOutcome {
            exit_code: 1,
            stdout: Vec::new(),
            stderr,
        };
    }
    // A new installer resolves its fingerprint under the install lease. Only an
    // observer needs another fingerprint here to identify the existing attempt.
    match lease::is_held(&journal, "local") {
        Ok(true) => {
            let target_sha = match target_sha_provider(&journal) {
                Ok(target_sha) => target_sha,
                Err(error) => {
                    stderr.push(error);
                    return InstallProviderOutcome {
                        exit_code: 1,
                        stdout: Vec::new(),
                        stderr,
                    };
                }
            };
            return observe_existing(&journal, "local", &target_sha, stderr);
        }
        Ok(false) => {}
        Err(error) => {
            stderr
                .push(solstone_core_local::install::io_detail(error).render(crate::host_locale()));
            return InstallProviderOutcome {
                exit_code: 1,
                stdout: Vec::new(),
                stderr,
            };
        }
    }
    let (report, admission) = match (admission_override, report_override) {
        (Some(admission), Some(report)) => (report, admission),
        (Some(admission), None) => {
            let report = fit_report::FitReport {
                artifact: "local provider artifacts".to_string(),
                checks: vec![fit_report::FitCheck {
                    name: "platform",
                    severity: fit_report::FitSeverity::Ok,
                    detail: format!("injected hardware admission for {os_name}-{arch}"),
                }],
            };
            (report, admission)
        }
        (None, Some(report)) => {
            if os_name.eq_ignore_ascii_case("windows") {
                (
                    report,
                    solstone_core_local::LocalHardwareAdmission::WindowsUnobserved,
                )
            } else {
                stderr.push("hardware admission required when report is supplied".to_string());
                return InstallProviderOutcome {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr,
                };
            }
        }
        (None, None) => match build_platform_report(&journal, os_name, arch) {
            Ok((report, admission)) => (report, admission),
            Err(error) => {
                if let Err(persistence_error) = status::record_terminal_refusal_detail(
                    &journal,
                    "local",
                    "install_failed",
                    &error,
                ) {
                    stderr.push(persistence_error.into_detail().render(crate::host_locale()));
                }
                stderr.push(error.render(crate::host_locale()));
                return InstallProviderOutcome {
                    exit_code: 1,
                    stdout: Vec::new(),
                    stderr,
                };
            }
        },
    };
    stderr.push(fit_report::render_fit_report_in(
        crate::host_locale(),
        &report,
    ));
    match install_executor(&journal, admission) {
        Ok(result) => {
            let install = result["status"].clone();
            let exit_code = u8::from(install["install_state"] == "failed");
            InstallProviderOutcome {
                exit_code,
                stdout: vec![render_value(&install)],
                stderr,
            }
        }
        Err(error) if is_install_busy(&error) => {
            let target_sha = match target_sha_provider(&journal) {
                Ok(target_sha) => target_sha,
                Err(error) => {
                    stderr.push(error);
                    return InstallProviderOutcome {
                        exit_code: 1,
                        stdout: Vec::new(),
                        stderr,
                    };
                }
            };
            observe_existing(&journal, "local", &target_sha, stderr)
        }
        Err(error) => install_failure(&journal, "local", *error, stderr),
    }
}

fn build_platform_report(
    journal: &Path,
    os_name: &str,
    arch: &str,
) -> Result<
    (
        fit_report::FitReport,
        solstone_core_local::LocalHardwareAdmission,
    ),
    solstone_core_cli_copy::MessageDetail,
> {
    build_local_report(journal, os_name, arch)
}

fn build_local_report(
    journal: &Path,
    os_name: &str,
    arch: &str,
) -> Result<
    (
        fit_report::FitReport,
        solstone_core_local::LocalHardwareAdmission,
    ),
    solstone_core_cli_copy::MessageDetail,
> {
    build_local_report_with(
        journal,
        os_name,
        arch,
        probe_nvidia_gpu,
        solstone_core_system::vulkan_observe::observe_vulkan_devices,
        solstone_core_local::apple_physical_memory_bytes,
    )
}

fn build_local_report_with<N, V, A>(
    journal: &Path,
    os_name: &str,
    arch: &str,
    nvidia_probe_fn: N,
    vulkan_observe_fn: V,
    apple_total_bytes: A,
) -> Result<
    (
        fit_report::FitReport,
        solstone_core_local::LocalHardwareAdmission,
    ),
    solstone_core_cli_copy::MessageDetail,
>
where
    N: FnOnce() -> solstone_core_local::nvidia::NvidiaProbe,
    V: FnOnce() -> solstone_core_system::vulkan_observe::VulkanObservation,
    A: FnOnce() -> Option<u64>,
{
    let is_windows = os_name.eq_ignore_ascii_case("windows");
    let nvidia_probe = if is_windows {
        solstone_core_local::nvidia::NvidiaProbe::absent()
    } else {
        nvidia_probe_fn()
    };
    let vulkan_obs = vulkan_observe_fn();
    let devices = vulkan_obs.devices;
    let (override_index, brain_lane_active) =
        local_override_and_brain_lane(journal).map_err(|error| error.diagnostic())?;
    let selected = select_device(&devices, override_index);
    let unified_memory = nvidia_probe.memory_source() == MemorySource::SystemAvailable;
    let force_cpu = parakeet_placement_for_devices(
        &devices,
        selected.as_ref(),
        unified_memory,
        brain_lane_active,
    )
    .force_cpu;
    let choice = match local_backend_choice(journal, Some(nvidia_probe.clone())) {
        solstone_core_local::BackendSelection::Selected(choice) => choice,
        solstone_core_local::BackendSelection::IntegrityBlocked => {
            return Err(solstone_core_cli_copy::MessageDetail::message(
                "journal.cli.install.cuda.integrity",
                [],
            ));
        }
    };
    let locale = crate::host_locale();
    let report = fit_report::build_local_fit_report_in(
        locale,
        journal,
        "local/qwen3.5-4b",
        os_name,
        arch,
        fit_report::free_bytes_in(locale, &pins::cache_root(journal)),
        available_memory_bytes(),
        &nvidia_probe,
        &choice,
        vulkan_obs.succeeded,
        &devices,
        override_index,
        force_cpu,
    );
    let admission = if is_windows {
        solstone_core_local::LocalHardwareAdmission::WindowsObserved {
            probe_ok: vulkan_obs.succeeded,
            devices,
            override_index,
        }
    } else if os_name.eq_ignore_ascii_case("darwin") {
        if arch.eq_ignore_ascii_case("aarch64") || arch.eq_ignore_ascii_case("arm64") {
            solstone_core_local::LocalHardwareAdmission::AppleSilicon {
                total_bytes: apple_total_bytes(),
            }
        } else {
            solstone_core_local::LocalHardwareAdmission::UnsupportedDarwin
        }
    } else {
        solstone_core_local::LocalHardwareAdmission::GpuHost {
            backend: choice.backend,
            nvidia_detected: nvidia_probe.detected,
            nvidia_memory_bytes: nvidia_probe
                .vram_mib
                .or(nvidia_probe.unified_memory_mib)
                .map(|m| m.saturating_mul(1024 * 1024)),
            probe_ok: vulkan_obs.succeeded,
            devices,
            override_index,
        }
    };
    Ok((report, admission))
}

fn local_override_and_brain_lane(
    journal: &Path,
) -> Result<(Option<u32>, bool), solstone_core_journal_config::ConfigLoadError> {
    let read = read_journal_config(journal)?;
    let config = read.config.clone().unwrap_or_default();
    let override_index = config
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get("local"))
        .and_then(Value::as_object)
        .and_then(|local| local.get("vulkan_device_index"))
        .and_then(local_vulkan_device_index);
    let bundled_local_selected_or_planned = if read.present {
        bundled_local_model_holds_gpu(&config)
    } else {
        true
    };
    Ok((override_index, bundled_local_selected_or_planned))
}

fn local_vulkan_device_index(value: &Value) -> Option<u32> {
    solstone_core_local::vulkan::local_vulkan_device_index(value)
}

fn available_memory_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let memory = std::fs::read_to_string("/proc/meminfo").ok()?;
        let mut available = None;
        let mut total = None;
        for line in memory.lines() {
            let mut fields = line.split_whitespace();
            match (fields.next(), fields.next()) {
                (Some("MemAvailable:"), Some(value)) => available = value.parse::<u64>().ok(),
                (Some("MemTotal:"), Some(value)) => total = value.parse::<u64>().ok(),
                _ => {}
            }
        }
        let available = available?.checked_mul(1024)?;
        let total = total?.checked_mul(1024)?;
        (available > 0 && total > 0 && available <= total).then_some(available)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

fn parakeet_target_sha(journal: &Path, os_name: &str, arch: &str) -> Result<String, String> {
    let target = solstone_core_local::install::parakeet_target_for_platform(journal, os_name, arch)
        .map_err(|error| dispatch_message("parakeet", error))?;
    let text = fingerprint::canonical(target).map_err(|error| error.to_string())?;
    Ok(fingerprint::sha256(&text))
}

fn local_target_sha(journal: &Path) -> Result<String, String> {
    let payload = json!({
        "journal": journal.display().to_string(),
        "model_id": "local/qwen3.5-4b",
    });
    let envelope = dispatch(InstallVerb::FingerprintLocal, payload)
        .map_err(|error| dispatch_message("local", error))?;
    envelope
        .result
        .and_then(|result| {
            result
                .get("target_fingerprint_sha256")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .ok_or_else(|| solstone_core_cli_copy::render_for(crate::host_locale(), "journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target", &[]))
}

fn observe_existing(
    journal: &Path,
    provider: &str,
    target_sha: &str,
    stderr: Vec<String>,
) -> InstallProviderOutcome {
    observe_existing_with(
        journal,
        provider,
        target_sha,
        stderr,
        OBSERVE_POLL_INTERVAL,
        OBSERVE_TIMEOUT,
        OBSERVE_PROGRESS_INTERVAL,
        |state, stderr| {
            stderr.push(progress_line(provider, state));
        },
    )
}

const OBSERVE_DIFFERENT_TARGET_MESSAGE: &str =
    "journal.cli.host.install.provider.observe.existing.with.different.target";
const OBSERVE_TARGET_ABSENT_MESSAGE: &str =
    "journal.cli.host.install.provider.observe.existing.with.target.absent";

fn different_target_stderr_message(
    status: &status::InstallStatus,
    watched_target_sha: &str,
) -> &'static str {
    if status
        .target_fingerprint_sha256
        .as_deref()
        .is_some_and(|fp| !fp.trim().is_empty() && fp != watched_target_sha)
    {
        OBSERVE_DIFFERENT_TARGET_MESSAGE
    } else {
        OBSERVE_TARGET_ABSENT_MESSAGE
    }
}

#[allow(clippy::too_many_arguments)] // Provider parameterization plus the injected poll/timeout test seam.
fn observe_existing_with<P>(
    journal: &Path,
    provider: &str,
    target_sha: &str,
    mut stderr: Vec<String>,
    poll_interval: Duration,
    timeout: Duration,
    progress_interval: Duration,
    mut progress: P,
) -> InstallProviderOutcome
where
    P: FnMut(&status::InstallStatus, &mut Vec<String>),
{
    let current = match status::read_status(journal, provider) {
        Ok(status) => status,
        Err(error) => return unavailable_status_error(provider, stderr, error),
    };
    if !status::is_in_flight(&current.install_state)
        || current.target_fingerprint_sha256.as_deref() != Some(target_sha)
    {
        stderr.push(solstone_core_cli_copy::display_for(crate::host_locale(), "journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for", [("provider", &provider)]));
        return InstallProviderOutcome {
            exit_code: 1,
            stdout: Vec::new(),
            stderr,
        };
    }
    match status::observe_attempt(
        journal,
        provider,
        target_sha,
        poll_interval,
        timeout,
        progress_interval,
        |state| progress(state, &mut stderr),
    ) {
        Ok(status::ObserveAttempt::Terminal(status)) => {
            // Python observation succeeds only after an installed terminal
            // record, even if a direct result reports an in-flight state.
            let exit_code = u8::from(status.install_state != "installed");
            InstallProviderOutcome {
                exit_code,
                stdout: vec![render_status(&status)],
                stderr,
            }
        }
        // The install being followed was replaced or its target is no longer
        // in status, so its own result is unknown even when stdout shows
        // installed.
        Ok(status::ObserveAttempt::DifferentTarget(status)) => {
            let message_id = different_target_stderr_message(&status, target_sha);
            stderr.push(solstone_core_cli_copy::display_for(
                crate::host_locale(),
                message_id,
                [("provider", &provider)],
            ));
            InstallProviderOutcome {
                exit_code: 1,
                stdout: vec![render_status(&status)],
                stderr,
            }
        }
        Ok(status::ObserveAttempt::TimedOut) => {
            stderr.push(solstone_core_cli_copy::display_for(crate::host_locale(), "journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install", [("provider", &provider)]));
            InstallProviderOutcome {
                exit_code: 1,
                stdout: Vec::new(),
                stderr,
            }
        }
        Err(error) => unavailable_status_error(provider, stderr, error),
    }
}

fn progress_line(provider: &str, state: &status::InstallStatus) -> String {
    let suffix = state
        .progress_bytes_received
        .map(|received| match state.progress_bytes_total {
            Some(total) => format!(" {received}/{total}"),
            None => format!(" {received}"),
        })
        .unwrap_or_default();
    solstone_core_cli_copy::display_for(
        crate::host_locale(),
        "journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix",
        [
            ("provider", &provider),
            ("state", &state.install_state),
            ("suffix", &suffix),
        ],
    )
}

fn install_failure(
    journal: &Path,
    provider: &str,
    error: DispatchError,
    mut stderr: Vec<String>,
) -> InstallProviderOutcome {
    let failure_line = if provider == "local" {
        error
            .envelope
            .error
            .as_ref()
            .map(|err| err.reason_code.clone())
            .unwrap_or_else(|| dispatch_message(provider, error))
    } else {
        dispatch_message(provider, error)
    };
    stderr.push(failure_line);
    match status::read_status(journal, provider) {
        Ok(status) => InstallProviderOutcome {
            exit_code: 1,
            stdout: vec![render_status(&status)],
            stderr,
        },
        Err(error) => unavailable_status_error(provider, stderr, error),
    }
}

fn unavailable_status_error(
    provider: &str,
    error_lines: Vec<String>,
    error: status::StatusError,
) -> InstallProviderOutcome {
    let mut stderr = error_lines;
    stderr.push(solstone_core_cli_copy::display_for(crate::host_locale(), "journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider", [("provider", &provider), ("error", &error.into_detail().render(crate::host_locale()))]));
    InstallProviderOutcome {
        exit_code: 1,
        stdout: Vec::new(),
        stderr,
    }
}

fn is_install_busy(error: &DispatchError) -> bool {
    error
        .envelope
        .error
        .as_ref()
        .is_some_and(|error| error.reason_code == "install_busy")
}

fn dispatch_message(provider: &str, error: DispatchError) -> String {
    if error.envelope.error.is_some() {
        error.into_detail().render(crate::host_locale())
    } else {
        solstone_core_cli_copy::display_for(
            crate::host_locale(),
            "journal.cli.host.install.provider.dispatch.message.provider.install.failed",
            [("provider", &provider)],
        )
    }
}

fn render_status(status: &status::InstallStatus) -> String {
    render_value(&serde_json::to_value(status).expect("install status serializes"))
}

fn render_value(value: &Value) -> String {
    serde_json::to_string_pretty(value).expect("JSON value serializes")
}

fn readiness_for(journal: &Path, provider_is_local: bool, os_name: &str, arch: &str) -> Value {
    let input = json!({"journal": journal.display().to_string()})
        .as_object()
        .expect("journal input is an object")
        .clone();
    if !provider_is_local {
        return readiness::inspect_parakeet(input);
    }
    if os_name == "darwin" && arch == "arm64" {
        return mlx_candidate::inspect_verified_default(journal);
    }
    readiness::inspect_local(input)
}

/// Quote a rejected provider name the way the reference's `!r` does.
///
/// Rust's `{:?}` always double-quotes, so the reference's `'bogus'` came out as
/// `"bogus"`. The reference prefers single quotes and switches to double only
/// when the value contains a single quote and no double quote. Escaping of
/// backslashes and non-printables is deliberately not reproduced: the input is
/// an argv provider name, and the parity coverage this verb owes is boundary
/// cases plus one representative per class, not the whole repr grammar.
fn reference_repr(value: &str) -> String {
    if value.contains('\'') && !value.contains('"') {
        format!("\"{value}\"")
    } else {
        format!("'{value}'")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use solstone_core_local::{Backend, BackendChoice, NvidiaProbe};

    fn options(name: &str) -> InstallProviderOptions {
        InstallProviderOptions {
            name: name.to_owned(),
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn local_install_reaches_existing_lease_with_current_process_identity() {
        let journal = tempfile::tempdir().unwrap();
        let held = lease::acquire(journal.path(), "local").unwrap().unwrap();
        // Exercise the real installer entry, stopping at the OS lease before
        // package checks or downloads. The Unix-only PID inspector used to
        // refuse Windows here before the dispatcher could observe this lease.
        let admission = if cfg!(target_os = "windows") {
            solstone_core_local::LocalHardwareAdmission::WindowsObserved {
                probe_ok: true,
                devices: vec![solstone_core_local::VulkanDevice {
                    index: 0,
                    name: "GPU".into(),
                    device_type: Some(2),
                    vram_mib: 6144,
                }],
                override_index: None,
            }
        } else if cfg!(target_os = "macos") {
            solstone_core_local::LocalHardwareAdmission::AppleSilicon {
                total_bytes: Some(16 * 1024 * 1024 * 1024),
            }
        } else {
            solstone_core_local::LocalHardwareAdmission::GpuHost {
                backend: solstone_core_local::Backend::Vulkan,
                nvidia_detected: false,
                nvidia_memory_bytes: None,
                probe_ok: true,
                devices: vec![solstone_core_local::VulkanDevice {
                    index: 0,
                    name: "GPU".into(),
                    device_type: Some(2),
                    vram_mib: 6144,
                }],
                override_index: None,
            }
        };
        let error = install_local(journal.path(), admission).unwrap_err();
        assert_eq!(error.exit_code, lease::BUSY_EXIT_CODE);
        assert_eq!(error.envelope.error.unwrap().reason_code, "install_busy");
        assert!(lease::is_held(journal.path(), "local").unwrap());
        drop(held);
        assert!(!lease::is_held(journal.path(), "local").unwrap());
        #[cfg(windows)]
        println!("JOURNAL_WIN_CI_INSTALLER_IDENTITY=executed/pass");
    }

    fn missing_readiness() -> Value {
        json!({"status":"missing-or-mismatched","reason_code":"manifest_missing"})
    }

    fn status_value(state: &str) -> Value {
        let mut status = status::idle_status("parakeet");
        status.install_state = state.to_owned();
        serde_json::to_value(status).unwrap()
    }

    #[cfg(target_os = "linux")]
    fn stage_ready_parakeet(journal: &Path) -> (PathBuf, PathBuf) {
        use solstone_core_local::install::{manifest, pins};

        let key = pins::parakeet_artifact_key("linux", "x86_64").unwrap();
        let paths = pins::parakeet_paths(journal, &key);
        let model_path = PathBuf::from(paths["model_path"].as_str().unwrap());
        let model_root = model_path.parent().unwrap();
        fs::create_dir_all(model_root).unwrap();
        fs::write(&model_path, b"parakeet model").unwrap();
        let built = manifest::build_manifest(
            "parakeet",
            "parakeet-model",
            "target",
            json!({"pin_identity": pins::parakeet_model_identity()}),
            manifest::inventory_for_tree(model_root, "model").unwrap(),
            None,
            None,
        )
        .unwrap();
        let model_manifest = manifest::artifact_manifest_path(model_root);
        manifest::write_manifest(&model_manifest, &built).unwrap();
        (model_path, model_manifest)
    }

    fn report(severity: fit_report::FitSeverity) -> fit_report::FitReport {
        fit_report::FitReport {
            artifact: "test".to_string(),
            checks: vec![fit_report::FitCheck {
                name: "test",
                severity,
                detail: "detail".to_owned(),
            }],
        }
    }

    #[test]
    fn injected_parakeet_platform_controls_refusal_and_executor_reachability() {
        let journal = tempfile::tempdir().unwrap();
        let refused = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| panic!("darwin platform must refuse before the executor"),
            |_, _| panic!("local must not install"),
            "darwin",
            "arm64",
        );
        assert_eq!(refused.exit_code, 1);
        assert_eq!(
            refused.stderr,
            vec![solstone_core_cli_copy::render_for(
                crate::host_locale(),
                MAC_PARAKEET_UNAVAILABLE,
                &[]
            )]
        );

        let bundled = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| panic!("windows has nothing to inspect"),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| panic!("windows platform must not reach the executor"),
            |_, _| panic!("local must not install"),
            "windows",
            "x86_64",
        );
        assert_eq!(bundled.exit_code, 0);
        assert_eq!(
            bundled.stderr,
            vec![solstone_core_cli_copy::render_for(
                crate::host_locale(),
                WINDOWS_PARAKEET_BUNDLED,
                &[]
            )]
        );

        let reached = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| Ok(json!({"status": status_value("installed")})),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(reached.exit_code, 0);
    }

    #[test]
    fn install_provider_parakeet_target_sha_uses_its_explicit_platform() {
        // This names install_provider::parakeet_target_sha, not the distinct
        // install_models::parakeet_target_sha which already accepts HostPlatform.
        let journal = tempfile::tempdir().unwrap();
        assert!(parakeet_target_sha(journal.path(), "linux", "x86_64").is_ok());
        assert_eq!(
            parakeet_target_sha(journal.path(), "darwin", "arm64"),
            Err("parakeet-cpp is unsupported on darwin/arm64".to_owned())
        );
    }

    #[test]
    fn parakeet_fit_report_without_override_uses_the_injected_platform() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            None,
            |_, _| Ok(json!({"status": status_value("installed")})),
            |_, _| panic!("local must not install"),
            "linux",
            "aarch64",
        );
        assert_eq!(outcome.exit_code, 0);
        assert!(outcome.stderr.iter().any(|line| {
            line.contains(
                "pinned parakeet.cpp speech model is available for aarch64-unknown-linux-gnu",
            )
        }));
    }

    #[test]
    fn ac1_fit_exit_surface_and_warning_continues() {
        let journal = tempfile::tempdir().unwrap();
        let blocked = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Blocked)),
            None,
            |_, _| panic!("blocked must not install"),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(blocked.exit_code, 1);
        assert!(
            blocked
                .stderr
                .iter()
                .any(|line| line.contains("test fit check: blocked"))
        );

        let warning = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Warning)),
            None,
            |_, _| Ok(json!({"status": status_value("installed")})),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(warning.exit_code, 0);
        assert!(
            warning
                .stderr
                .iter()
                .any(|line| line.contains("test fit check: warning"))
        );
    }

    #[test]
    fn ac2_direct_and_observed_status_exit_predicates_diverge_for_in_flight_status() {
        let journal = tempfile::tempdir().unwrap();
        let direct = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| Ok(json!({"status": status_value("downloading")})),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(direct.exit_code, 0);

        // This is install_provider::parakeet_target_sha, not the HostPlatform helper.
        let target_sha = parakeet_target_sha(journal.path(), "linux", "x86_64").unwrap();
        let mut current = status::idle_status("parakeet");
        current.target_fingerprint_sha256 = Some(target_sha.clone());
        let current = status::transition(current, "resolving", None, None).unwrap();
        status::write_status(journal.path(), current.clone()).unwrap();
        let _lease = lease::acquire(journal.path(), "parakeet").unwrap().unwrap();
        let observed = observe_existing_with(
            journal.path(),
            "parakeet",
            &target_sha,
            Vec::new(),
            Duration::ZERO,
            OBSERVE_TIMEOUT,
            OBSERVE_PROGRESS_INTERVAL,
            |state, _| {
                let mut next = state.clone();
                next.target_fingerprint_sha256 = Some("different".to_owned());
                next.install_state = "downloading".to_owned();
                status::write_status(journal.path(), next).unwrap();
            },
        );
        assert_eq!(observed.exit_code, 1);
        assert!(!observed.stdout.is_empty(), "{observed:?}");
        assert_eq!(
            serde_json::from_str::<Value>(&observed.stdout[0]).unwrap()["install_state"],
            "downloading"
        );
    }

    #[test]
    fn ac2_direct_failed_status_exits_one() {
        let journal = tempfile::tempdir().unwrap();
        let outcome = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| Ok(json!({"status": status_value("failed")})),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(outcome.exit_code, 1);
    }

    #[test]
    fn ac2_observed_terminal_installed_exits_zero_with_status() {
        let journal = tempfile::tempdir().unwrap();
        let _lease = lease::acquire(journal.path(), "parakeet").unwrap().unwrap();
        // This is install_provider::parakeet_target_sha, not the HostPlatform helper.
        let target_sha = parakeet_target_sha(journal.path(), "linux", "x86_64").unwrap();
        let mut current = status::idle_status("parakeet");
        current.target_fingerprint_sha256 = Some(target_sha.clone());
        let current = status::transition(current, "resolving", None, None).unwrap();
        status::write_status(journal.path(), current).unwrap();

        let outcome = observe_existing_with(
            journal.path(),
            "parakeet",
            &target_sha,
            Vec::new(),
            Duration::ZERO,
            OBSERVE_TIMEOUT,
            OBSERVE_PROGRESS_INTERVAL,
            |state, _| {
                let installed = status::transition(state.clone(), "installed", None, None).unwrap();
                status::write_status(journal.path(), installed).unwrap();
            },
        );
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(
            serde_json::from_str::<Value>(&outcome.stdout[0]).unwrap()["install_state"],
            "installed"
        );
    }

    #[test]
    fn a_replaced_install_never_reads_as_the_watched_one_succeeding() {
        // Use literal catalog IDs independent of the production constants so
        // swapping or miswiring the production keys fails these checks.
        const DIFFERENT_TARGET_ID: &str =
            "journal.cli.host.install.provider.observe.existing.with.different.target";
        const TARGET_ABSENT_ID: &str =
            "journal.cli.host.install.provider.observe.existing.with.target.absent";

        fn begin(journal: &Path, provider: &str, target: &str) -> status::InstallStatus {
            status::begin_or_replace(
                journal,
                provider,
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
        #[derive(Clone, Copy)]
        enum ExpectedStderr {
            DifferentTarget,
            TargetAbsent,
            TerminalProgress,
            UnreadableStatus,
        }
        type Change = fn(&Path, &str, &mut Option<lease::InstallLease>);
        let cases: [(&str, Change, u8, Option<&str>, ExpectedStderr); 9] = [
            (
                "another target downloading",
                |journal, provider, _| drop(begin(journal, provider, "other")),
                1,
                Some("downloading"),
                ExpectedStderr::DifferentTarget,
            ),
            (
                "another target installed",
                |journal, provider, _| end(journal, begin(journal, provider, "other"), "installed"),
                1,
                Some("installed"),
                ExpectedStderr::DifferentTarget,
            ),
            (
                "another target failed",
                |journal, provider, _| end(journal, begin(journal, provider, "other"), "failed"),
                1,
                Some("failed"),
                ExpectedStderr::DifferentTarget,
            ),
            (
                "record removed",
                |journal, provider, _| {
                    fs::remove_file(status::status_path(journal, provider)).unwrap();
                },
                1,
                Some("idle"),
                ExpectedStderr::TargetAbsent,
            ),
            (
                "present terminal refusal with no target",
                |journal, provider, held_lease| {
                    drop(held_lease.take());
                    let written = status::record_terminal_refusal(
                        journal,
                        provider,
                        "installer_missing",
                        "synthetic refusal",
                    )
                    .unwrap();
                    assert_eq!(written.install_state, "failed");
                    assert_eq!(written.target_fingerprint_sha256, None);
                    assert_eq!(written.error_code.as_deref(), Some("installer_missing"));
                    assert_eq!(written.install_error.as_deref(), Some("synthetic refusal"));
                },
                1,
                Some("failed"),
                ExpectedStderr::TargetAbsent,
            ),
            (
                "blank target fingerprint",
                |journal, provider, _| {
                    let written = begin(journal, provider, "   ");
                    assert_eq!(written.target_fingerprint_sha256.as_deref(), Some("   "));
                },
                1,
                Some("downloading"),
                ExpectedStderr::TargetAbsent,
            ),
            (
                "record unreadable",
                |journal, provider, _| {
                    fs::write(status::status_path(journal, provider), b"{").unwrap();
                },
                1,
                None,
                ExpectedStderr::UnreadableStatus,
            ),
            (
                "same target installed by a new attempt",
                |journal, provider, _| {
                    end(journal, begin(journal, provider, "watched"), "installed");
                },
                0,
                Some("installed"),
                ExpectedStderr::TerminalProgress,
            ),
            (
                "same target failed",
                |journal, provider, _| {
                    let current = status::read_status(journal, provider).unwrap();
                    end(journal, current, "failed");
                },
                1,
                Some("failed"),
                ExpectedStderr::TerminalProgress,
            ),
        ];

        // Verify distinct non-empty catalog rendering for both providers in
        // both host locale and compiled non-English ("de") fallback.
        for locale in [crate::host_locale(), "de"] {
            let local_replaced = solstone_core_cli_copy::display_for(
                locale,
                DIFFERENT_TARGET_ID,
                [("provider", &"local")],
            );
            let parakeet_replaced = solstone_core_cli_copy::display_for(
                locale,
                DIFFERENT_TARGET_ID,
                [("provider", &"parakeet")],
            );
            let local_absent = solstone_core_cli_copy::display_for(
                locale,
                TARGET_ABSENT_ID,
                [("provider", &"local")],
            );
            let parakeet_absent = solstone_core_cli_copy::display_for(
                locale,
                TARGET_ABSENT_ID,
                [("provider", &"parakeet")],
            );
            assert!(!local_replaced.is_empty(), "{locale}");
            assert!(!parakeet_replaced.is_empty(), "{locale}");
            assert!(!local_absent.is_empty(), "{locale}");
            assert!(!parakeet_absent.is_empty(), "{locale}");
            assert_ne!(local_replaced, local_absent, "{locale}");
            assert_ne!(parakeet_replaced, parakeet_absent, "{locale}");
            assert_ne!(local_replaced, parakeet_replaced, "{locale}");
            assert_ne!(local_absent, parakeet_absent, "{locale}");
        }

        for provider in status::PROVIDERS {
            let replaced_line = solstone_core_cli_copy::display_for(
                crate::host_locale(),
                DIFFERENT_TARGET_ID,
                [("provider", &provider)],
            );
            let absent_line = solstone_core_cli_copy::display_for(
                crate::host_locale(),
                TARGET_ABSENT_ID,
                [("provider", &provider)],
            );
            for (name, change, exit_code, expected_state, expected_stderr) in cases {
                let root = tempfile::tempdir().unwrap();
                let journal = root.path();
                let mut held_lease = Some(lease::acquire(journal, provider).unwrap().unwrap());
                let initial_status = begin(journal, provider, "watched");
                let initial_line = format!("synthetic prior stderr for {provider}");
                let first_progress = progress_line(provider, &initial_status);
                let record = || fs::read(status::status_path(journal, provider)).ok();
                let mut left = None;
                let mut expected_status = None;
                let outcome = observe_existing_with(
                    journal,
                    provider,
                    "watched",
                    vec![initial_line.clone()],
                    Duration::ZERO,
                    Duration::from_secs(5),
                    OBSERVE_PROGRESS_INTERVAL,
                    |state, stderr| {
                        stderr.push(progress_line(provider, state));
                        if left.is_none() {
                            change(journal, provider, &mut held_lease);
                            left = Some(record());
                            expected_status = status::read_status(journal, provider).ok();
                        }
                    },
                );
                assert_eq!(outcome.exit_code, exit_code, "{provider}: {name}");
                assert_eq!(left, Some(record()), "{provider}: {name}");
                if let Some(expected_state) = expected_state {
                    let expected = expected_status
                        .as_ref()
                        .expect("expected readable status for stdout comparison");
                    assert_eq!(expected.install_state, expected_state, "{provider}: {name}");
                    if name == "record removed" {
                        assert_eq!(
                            expected,
                            &status::idle_status(provider),
                            "{provider}: {name}"
                        );
                        assert_eq!(
                            outcome.stdout,
                            vec![render_status(&status::idle_status(provider))],
                            "{provider}: {name}"
                        );
                    } else {
                        assert_eq!(
                            outcome.stdout,
                            vec![render_status(expected)],
                            "{provider}: {name}"
                        );
                    }
                    let shown_json: Value = serde_json::from_str(&outcome.stdout[0]).unwrap();
                    assert_eq!(
                        shown_json["install_state"], expected_state,
                        "{provider}: {name}"
                    );
                } else {
                    assert!(outcome.stdout.is_empty(), "{provider}: {name}");
                }
                match expected_stderr {
                    ExpectedStderr::DifferentTarget => {
                        assert_eq!(
                            outcome.stderr,
                            vec![initial_line, first_progress, replaced_line.clone()],
                            "{provider}: {name}"
                        );
                    }
                    ExpectedStderr::TargetAbsent => {
                        if name == "present terminal refusal with no target" {
                            assert!(
                                left.as_ref().unwrap().is_some(),
                                "{provider}: refusal file must stay present on disk"
                            );
                        }
                        assert_eq!(
                            outcome.stderr,
                            vec![initial_line, first_progress, absent_line.clone()],
                            "{provider}: {name}"
                        );
                    }
                    ExpectedStderr::TerminalProgress => {
                        let expected = expected_status.as_ref().unwrap();
                        assert_eq!(
                            outcome.stderr,
                            vec![
                                initial_line,
                                first_progress,
                                progress_line(provider, expected),
                            ],
                            "{provider}: {name}"
                        );
                        assert!(
                            !outcome.stderr.contains(&replaced_line),
                            "{provider}: {name}"
                        );
                        assert!(!outcome.stderr.contains(&absent_line), "{provider}: {name}");
                    }
                    ExpectedStderr::UnreadableStatus => {
                        assert_eq!(outcome.stderr.len(), 3, "{provider}: {name}");
                        assert_eq!(outcome.stderr[0], initial_line, "{provider}: {name}");
                        assert_eq!(outcome.stderr[1], first_progress, "{provider}: {name}");
                        assert_ne!(outcome.stderr[2], replaced_line, "{provider}: {name}");
                        assert_ne!(outcome.stderr[2], absent_line, "{provider}: {name}");
                        let unreadable_error = status::read_status(journal, provider).unwrap_err();
                        let expected_err_line = solstone_core_cli_copy::display_for(
                            crate::host_locale(),
                            "journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider",
                            [
                                ("provider", &provider),
                                (
                                    "error",
                                    &unreadable_error.into_detail().render(crate::host_locale()),
                                ),
                            ],
                        );
                        assert_eq!(outcome.stderr[2], expected_err_line, "{provider}: {name}");
                    }
                }
            }
        }
    }

    #[test]
    fn observe_existing_preserves_timeout_and_early_mismatch_for_both_providers() {
        const DIFFERENT_TARGET_ID: &str =
            "journal.cli.host.install.provider.observe.existing.with.different.target";
        const TARGET_ABSENT_ID: &str =
            "journal.cli.host.install.provider.observe.existing.with.target.absent";
        const TIMED_OUT_ID: &str = "journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install";
        const ALREADY_RUNNING_ID: &str = "journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for";

        for provider in status::PROVIDERS {
            let replaced_line = solstone_core_cli_copy::display_for(
                crate::host_locale(),
                DIFFERENT_TARGET_ID,
                [("provider", &provider)],
            );
            let absent_line = solstone_core_cli_copy::display_for(
                crate::host_locale(),
                TARGET_ABSENT_ID,
                [("provider", &provider)],
            );
            let timed_out_line = solstone_core_cli_copy::display_for(
                crate::host_locale(),
                TIMED_OUT_ID,
                [("provider", &provider)],
            );
            let already_running_line = solstone_core_cli_copy::display_for(
                crate::host_locale(),
                ALREADY_RUNNING_ID,
                [("provider", &provider)],
            );

            // Timeout preserves empty stdout and existing timeout stderr line.
            let timeout_root = tempfile::tempdir().unwrap();
            let _lease = lease::acquire(timeout_root.path(), provider)
                .unwrap()
                .unwrap();
            let mut in_flight = status::idle_status(provider);
            in_flight.target_fingerprint_sha256 = Some("watched".to_owned());
            let in_flight = status::transition(in_flight, "resolving", None, None).unwrap();
            status::write_status(timeout_root.path(), in_flight.clone()).unwrap();
            let initial_line = format!("synthetic prior stderr for {provider}");
            let timed_out = observe_existing_with(
                timeout_root.path(),
                provider,
                "watched",
                vec![initial_line.clone()],
                Duration::ZERO,
                Duration::ZERO,
                OBSERVE_PROGRESS_INTERVAL,
                |state, stderr| stderr.push(progress_line(provider, state)),
            );
            assert_eq!(timed_out.exit_code, 1, "{provider}: timeout");
            assert!(timed_out.stdout.is_empty(), "{provider}: timeout");
            assert_eq!(
                timed_out.stderr,
                vec![
                    initial_line.clone(),
                    progress_line(provider, &in_flight),
                    timed_out_line,
                ],
                "{provider}: timeout"
            );
            assert!(!timed_out.stderr.contains(&replaced_line));
            assert!(!timed_out.stderr.contains(&absent_line));

            // Early mismatch before observe_attempt starts (wrong target in flight,
            // and terminal status for the watched target).
            for (label, state_name, fp) in [
                ("in-flight different target", "downloading", Some("other")),
                (
                    "already installed watched target",
                    "installed",
                    Some("watched"),
                ),
                ("missing record idle", "idle", None),
            ] {
                let mismatch_root = tempfile::tempdir().unwrap();
                if let Some(target) = fp {
                    let begun = status::begin_or_replace(
                        mismatch_root.path(),
                        provider,
                        "{}".into(),
                        target.into(),
                        None,
                        "downloading",
                        None,
                    )
                    .unwrap();
                    if state_name != "downloading" {
                        let done = status::transition(begun, state_name, None, None).unwrap();
                        status::write_status(mismatch_root.path(), done).unwrap();
                    }
                }
                let outcome = observe_existing_with(
                    mismatch_root.path(),
                    provider,
                    "watched",
                    vec![initial_line.clone()],
                    Duration::ZERO,
                    OBSERVE_TIMEOUT,
                    OBSERVE_PROGRESS_INTERVAL,
                    |_, _| panic!("early mismatch must return before observe_attempt"),
                );
                assert_eq!(outcome.exit_code, 1, "{provider}: {label}");
                assert!(outcome.stdout.is_empty(), "{provider}: {label}");
                assert_eq!(
                    outcome.stderr,
                    vec![initial_line.clone(), already_running_line.clone()],
                    "{provider}: {label}"
                );
                assert!(!outcome.stderr.contains(&replaced_line));
                assert!(!outcome.stderr.contains(&absent_line));
            }
        }
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn observing_a_disappeared_installer_reports_interruption_without_writing() {
        for provider in status::PROVIDERS {
            let root = tempfile::tempdir().unwrap();
            let journal = root.path();
            let mut lease = lease::acquire(journal, provider).unwrap();
            let original = status::begin_or_replace(
                journal,
                provider,
                "{}".into(),
                "target".into(),
                None,
                "downloading",
                None,
            )
            .unwrap();
            let mut seen = vec![];
            let outcome = observe_existing_with(
                journal,
                provider,
                "target",
                vec![],
                Duration::from_millis(1),
                Duration::from_millis(250),
                OBSERVE_PROGRESS_INTERVAL,
                |record, _| {
                    seen.push(record.install_state.clone());
                    drop(lease.take());
                },
            );
            assert_eq!(seen, ["downloading", "failed"]);
            assert_eq!(outcome.exit_code, 1);
            assert_eq!(
                serde_json::from_str::<Value>(&outcome.stdout[0]).unwrap()["error_code"],
                "install_interrupted"
            );
            assert_eq!(status::read_status(journal, provider).unwrap(), original);
        }
    }

    #[test]
    fn verified_retry_does_not_claim_a_terminal_write_it_lost() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let _lease = lease::acquire(journal, "local").unwrap().unwrap();
        let before = status::begin_or_replace(
            journal,
            "local",
            "{}".into(),
            "same".into(),
            Some(json!({"pid":123})),
            "verifying",
            None,
        )
        .unwrap();
        let failed = status::record_interrupted(
            journal,
            before.attempt_id.as_deref().unwrap(),
            Some("same"),
        )
        .unwrap();
        assert!(finish_verified_retry(journal, &before, before.clone()).is_err());
        assert_eq!(status::read_status(journal, "local").unwrap(), failed);
    }

    #[test]
    fn verified_retry_refuses_interruption_during_readiness() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let lease = lease::acquire(journal, "local").unwrap().unwrap();
        let before = status::begin_or_replace(
            journal,
            "local",
            "{}".into(),
            "current".into(),
            Some(json!({"pid":123})),
            "verifying",
            None,
        )
        .unwrap();
        drop(lease);
        let mut failed = None;
        let outcome = run_local_inner_with_platform_and_target_sha(
            || Ok(journal.into()),
            |path| {
                failed = Some(
                    status::record_interrupted(
                        path,
                        before.attempt_id.as_deref().unwrap(),
                        Some("current"),
                    )
                    .unwrap(),
                );
                json!({"ready":true,"status":"ready","target":{"target_fingerprint_sha256":"current"}})
            },
            None,
            None,
            |_, _| panic!("already verified"),
            |_| Ok("current".into()),
            "windows",
            "x86_64",
        );
        assert_ne!(outcome.exit_code, 0);
        assert_eq!(
            status::read_status(journal, "local").unwrap(),
            failed.unwrap()
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn verified_retry_finishes_only_the_abandoned_current_install() {
        for host in ["linux", "windows", "darwin"] {
            for (target, held) in [("current", false), ("other", false), ("current", true)] {
                let root = tempfile::tempdir().unwrap();
                let journal = root.path();
                let lease = lease::acquire(journal, "local").unwrap().unwrap();
                let before = status::begin_or_replace(
                    journal,
                    "local",
                    "{}".into(),
                    target.into(),
                    Some(json!({"pid":123})),
                    "verifying",
                    None,
                )
                .unwrap();
                let _live = held.then_some(lease);
                if !held {
                    assert_eq!(
                        status::read_observed_status(journal, "local")
                            .unwrap()
                            .error_code
                            .as_deref(),
                        Some("install_interrupted")
                    );
                }
                let outcome = run_local_inner_with_platform_and_target_sha(
                    || Ok(journal.into()),
                    |_| json!({"ready":true,"status":"ready","target":{"target_fingerprint_sha256":"current"},"host":{"backend":if host=="darwin" {"mlx"} else {"vulkan"}}}),
                    None,
                    None,
                    |_, _| panic!("already verified"),
                    |_| Ok("current".into()),
                    host,
                    "x86_64",
                );
                let after = status::read_status(journal, "local").unwrap();
                if !held && target == "current" {
                    assert_eq!(outcome.exit_code, 0);
                    assert_eq!(after.install_state, "installed", "{host}");
                    assert_eq!(after.revision, before.revision + 1);
                    assert_eq!(after.attempt_id, before.attempt_id);
                    assert_eq!(after.owner, before.owner);
                    assert!(!lease::is_held(journal, "local").unwrap());
                } else {
                    assert_eq!(before, after);
                }
            }
        }
    }

    #[test]
    fn ac2_observed_timeout_exits_one() {
        let journal = tempfile::tempdir().unwrap();
        let _lease = lease::acquire(journal.path(), "parakeet").unwrap().unwrap();
        // This is install_provider::parakeet_target_sha, not the HostPlatform helper.
        let target_sha = parakeet_target_sha(journal.path(), "linux", "x86_64").unwrap();
        let mut current = status::idle_status("parakeet");
        current.target_fingerprint_sha256 = Some(target_sha.clone());
        let current = status::transition(current, "resolving", None, None).unwrap();
        status::write_status(journal.path(), current).unwrap();

        let outcome = observe_existing_with(
            journal.path(),
            "parakeet",
            &target_sha,
            Vec::new(),
            Duration::ZERO,
            Duration::ZERO,
            OBSERVE_PROGRESS_INTERVAL,
            |_, _| {},
        );
        assert_eq!(outcome.exit_code, 1);
        assert!(outcome.stdout.is_empty());
        assert!(
            outcome
                .stderr
                .iter()
                .any(|line| line == "timed out observing parakeet install")
        );
    }

    #[test]
    fn ac3_delegating_lease_does_not_mint_a_new_attempt() {
        let journal = tempfile::tempdir().unwrap();
        assert_eq!(
            status::read_status(journal.path(), "parakeet")
                .unwrap()
                .attempt_id,
            None
        );
        let executor_entered = Arc::new(AtomicBool::new(false));
        let entered = executor_entered.clone();
        let direct = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            move |path, _| {
                assert_eq!(
                    status::read_status(path, "parakeet").unwrap().attempt_id,
                    None
                );
                entered.store(true, Ordering::SeqCst);
                Ok(json!({"status": status_value("installed")}))
            },
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(direct.exit_code, 0);
        assert!(executor_entered.load(Ordering::SeqCst));
        assert_eq!(
            status::read_status(journal.path(), "parakeet")
                .unwrap()
                .attempt_id,
            None
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn ac4_ready_short_circuits_and_unsound_readiness_does_not() {
        let journal = tempfile::tempdir().unwrap();
        let (model_path, model_manifest) = stage_ready_parakeet(journal.path());
        let model_before = fs::metadata(&model_path).unwrap();
        let manifest_before = fs::metadata(&model_manifest).unwrap();
        let outcome = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| json!({"status": "ready"}),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| panic!("ready must not install"),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        let model_after = fs::metadata(&model_path).unwrap();
        let manifest_after = fs::metadata(&model_manifest).unwrap();
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(
            model_before.modified().unwrap(),
            model_after.modified().unwrap()
        );
        assert_eq!(
            manifest_before.modified().unwrap(),
            manifest_after.modified().unwrap()
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;

            assert_eq!(model_before.ino(), model_after.ino());
            assert_eq!(manifest_before.ino(), manifest_after.ino());
        }
        assert_no_temporary_files(&solstone_core_local::install::pins::parakeet_cache_root(
            journal.path(),
        ));

        let unsound = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Blocked)),
            None,
            |_, _| panic!("blocked report proves non-ready reached install path"),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(unsound.exit_code, 1);
        assert!(unsound.stderr.iter().any(|line| line.contains("fit check")));
    }

    #[test]
    fn ac5_unavailable_readiness_refuses_without_executor() {
        for (state, reason) in [
            ("proof-unavailable", "status_unavailable"),
            ("proof-unavailable", "lease_unavailable"),
            ("proof-unavailable", "manifest_io_error"),
            ("host-ineligible", "binary_exit"),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let entered = Arc::new(AtomicBool::new(false));
            let called = entered.clone();
            let outcome = run_inner_with(
                options("parakeet"),
                || Ok(journal.path().to_path_buf()),
                |_| json!({"status":state,"reason_code":reason}),
                Some(report(fit_report::FitSeverity::Ok)),
                None,
                move |_, _| {
                    called.store(true, Ordering::SeqCst);
                    panic!("unavailable must not install")
                },
                |_, _| panic!("local must not install"),
                "linux",
                "x86_64",
            );
            assert_eq!(outcome.exit_code, 1, "{reason}");
            assert!(outcome.stderr.iter().any(|line| line == reason));
            assert!(!entered.load(Ordering::SeqCst));
            assert!(
                !solstone_core_local::install::pins::parakeet_cache_root(journal.path()).exists()
            );
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn local_unavailable_readiness_refuses_without_executor() {
        for (state, reason) in [
            ("proof-unavailable", "status_unavailable"),
            ("proof-unavailable", "lease_unavailable"),
            ("host-ineligible", "binary_exit"),
        ] {
            let journal = tempfile::tempdir().unwrap();
            let entered = Arc::new(AtomicBool::new(false));
            let called = entered.clone();

            let stale = status::transition(
                status::idle_status("local"),
                "failed",
                Some("old error".into()),
                Some("old_error".into()),
            )
            .unwrap();
            status::write_status(journal.path(), stale).unwrap();

            let outcome = run_inner_with(
                options("local"),
                || Ok(journal.path().to_path_buf()),
                |_| json!({"status": state, "reason_code": reason}),
                Some(report(fit_report::FitSeverity::Ok)),
                None,
                |_, _| panic!("parakeet must not install"),
                move |_, _| {
                    called.store(true, Ordering::SeqCst);
                    panic!("local must not install")
                },
                "linux",
                "x86_64",
            );
            assert_eq!(outcome.exit_code, 1, "{reason}");
            assert!(outcome.stderr.iter().any(|line| line == reason));
            assert!(
                !outcome
                    .stderr
                    .iter()
                    .any(|line| line.contains("raw message"))
            );
            assert!(!entered.load(Ordering::SeqCst));

            let current = status::read_status(journal.path(), "local").unwrap();
            assert_eq!(current.install_state, "failed");
            assert_eq!(current.error_code.as_deref(), Some(reason));

            let in_flight = status::transition(current, "downloading", None, None).unwrap();
            status::write_status(journal.path(), in_flight).unwrap();
            let _held = lease::acquire(journal.path(), "local").unwrap().unwrap();

            let outcome_inflight = run_inner_with(
                options("local"),
                || Ok(journal.path().to_path_buf()),
                |_| json!({"status": state, "reason_code": reason}),
                Some(report(fit_report::FitSeverity::Ok)),
                None,
                |_, _| panic!("parakeet must not install"),
                |_, _| panic!("local must not install"),
                "linux",
                "x86_64",
            );
            assert_eq!(outcome_inflight.exit_code, 1, "{reason}");
            assert!(outcome_inflight.stderr.iter().any(|line| line == reason));

            let current_inflight = status::read_status(journal.path(), "local").unwrap();
            assert_eq!(current_inflight.install_state, "downloading");
            assert_eq!(current_inflight.error_code, None);
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn local_refusal_reports_persistence_failure() {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(lease::lease_path(journal.path(), "local")).unwrap();
        let outcome = run_inner_with(
            options("local"),
            || Ok(journal.path().to_path_buf()),
            |_| json!({"status":"host-ineligible","reason_code":"binary_exit"}),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| panic!("parakeet must not install"),
            |_, _| panic!("local must not install"),
            "windows",
            "x86_64",
        );
        assert_eq!(outcome.exit_code, 1);
        assert!(outcome.stderr.iter().any(|line| line == "binary_exit"));
        assert!(
            outcome.stderr.len() >= 3,
            "persistence failure must be reported"
        );
        assert_eq!(
            status::read_status(journal.path(), "local")
                .unwrap()
                .install_state,
            "idle"
        );
    }

    #[test]
    fn local_blocked_report_still_reaches_executor() {
        let journal = tempfile::tempdir().unwrap();
        let entered = Arc::new(AtomicBool::new(false));
        let called = entered.clone();
        let local = run_inner_with(
            options("local"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(fit_report::FitReport {
                artifact: "local provider artifacts".to_string(),
                checks: vec![fit_report::FitCheck {
                    name: "disk",
                    severity: fit_report::FitSeverity::Blocked,
                    detail: "too small".to_owned(),
                }],
            }),
            Some(solstone_core_local::LocalHardwareAdmission::GpuHost {
                backend: solstone_core_local::Backend::Vulkan,
                nvidia_detected: false,
                nvidia_memory_bytes: None,
                probe_ok: true,
                devices: vec![solstone_core_local::VulkanDevice {
                    index: 0,
                    name: "GPU".into(),
                    device_type: Some(2),
                    vram_mib: 6144,
                }],
                override_index: None,
            }),
            |_, _| panic!("parakeet executor must not run"),
            move |_, _| {
                called.store(true, Ordering::SeqCst);
                Ok(json!({"status": status_value("installed")}))
            },
            "linux",
            "x86_64",
        );
        assert_eq!(local.exit_code, 0);
        assert_eq!(
            local.stderr[1].lines().next(),
            Some("local provider artifacts fit check: blocked")
        );
        assert!(entered.load(Ordering::SeqCst));
    }

    #[test]
    fn local_failure_reads_persisted_status_or_names_local_status_error() {
        let journal = tempfile::tempdir().unwrap();
        let eligible = solstone_core_local::LocalHardwareAdmission::GpuHost {
            backend: solstone_core_local::Backend::Vulkan,
            nvidia_detected: false,
            nvidia_memory_bytes: None,
            probe_ok: true,
            devices: vec![solstone_core_local::VulkanDevice {
                index: 0,
                name: "GPU".into(),
                device_type: Some(2),
                vram_mib: 6144,
            }],
            override_index: None,
        };
        let persisted = run_inner_with(
            options("local"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            Some(eligible.clone()),
            |_, _| panic!("parakeet executor must not run"),
            |_, _| Err(dispatch_error("download failed")),
            "linux",
            "x86_64",
        );
        assert_eq!(persisted.exit_code, 1);
        assert_eq!(
            serde_json::from_str::<Value>(&persisted.stdout[0]).unwrap()["provider"],
            "local"
        );
        assert!(
            persisted
                .stderr
                .iter()
                .any(|line| line == "download_failed")
        );

        fs::create_dir_all(
            status::status_path(journal.path(), "local")
                .parent()
                .unwrap(),
        )
        .unwrap();
        fs::write(status::status_path(journal.path(), "local"), b"not-json").unwrap();
        let unreadable = run_inner_with(
            options("local"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            Some(eligible),
            |_, _| panic!("parakeet executor must not run"),
            |_, _| Err(dispatch_error("download failed")),
            "linux",
            "x86_64",
        );
        assert_eq!(unreadable.exit_code, 1);
        assert!(unreadable.stdout.is_empty());
        assert!(
            unreadable
                .stderr
                .iter()
                .any(|line| { line.starts_with("could not read persisted local install status:") })
        );
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn new_local_install_does_not_require_an_observers_fingerprint() {
        let journal = tempfile::tempdir().unwrap();
        let entered = std::cell::Cell::new(false);
        let outcome = run_local_inner_with_platform_and_target_sha(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(
                solstone_core_local::LocalHardwareAdmission::WindowsObserved {
                    probe_ok: true,
                    devices: vec![solstone_core_local::VulkanDevice {
                        index: 0,
                        name: "GPU".into(),
                        device_type: Some(2),
                        vram_mib: 6144,
                    }],
                    override_index: None,
                },
            ),
            |_, _| {
                entered.set(true);
                Ok(json!({"status": status_value("installed")}))
            },
            |_| Err("observer fingerprint unavailable".to_owned()),
            "windows",
            "x86_64",
        );
        assert!(entered.get());
        assert_eq!(outcome.exit_code, 0);
    }

    #[test]
    fn an_existing_local_lease_requires_a_current_observer_fingerprint() {
        let journal = tempfile::tempdir().unwrap();
        let _held = lease::acquire(journal.path(), "local").unwrap().unwrap();
        let outcome = run_local_inner_with_platform_and_target_sha(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| panic!("another writer owns the lease"),
            |_| Err("observer fingerprint unavailable".to_owned()),
            "windows",
            "x86_64",
        );
        assert_eq!(outcome.exit_code, 1);
        assert!(outcome.stdout.is_empty());
        assert!(
            outcome
                .stderr
                .iter()
                .any(|line| line == "observer fingerprint unavailable")
        );
    }

    #[test]
    fn local_install_busy_observes_the_existing_local_attempt() {
        let journal = tempfile::tempdir().unwrap();
        let _lease = lease::acquire(journal.path(), "local").unwrap().unwrap();
        let target_sha = "local-target".to_owned();
        let mut current = status::idle_status("local");
        current.target_fingerprint_sha256 = Some(target_sha.clone());
        let current = status::transition(current, "resolving", None, None).unwrap();
        status::write_status(journal.path(), current).unwrap();
        assert!(is_install_busy(&install_busy_error()));

        let outcome = observe_existing_with(
            journal.path(),
            "local",
            &target_sha,
            Vec::new(),
            Duration::ZERO,
            OBSERVE_TIMEOUT,
            OBSERVE_PROGRESS_INTERVAL,
            |state, _| {
                let installed = status::transition(state.clone(), "installed", None, None).unwrap();
                status::write_status(journal.path(), installed).unwrap();
            },
        );
        assert_eq!(outcome.exit_code, 0);
        assert_eq!(
            serde_json::from_str::<Value>(&outcome.stdout[0]).unwrap()["install_state"],
            "installed"
        );
    }

    #[test]
    fn local_override_accepts_python_integer_strings_but_corrupt_config_surfaces() {
        let configured = json!({"providers":{"local":{"vulkan_device_index":" 2 "}}});
        let value = configured["providers"]["local"]["vulkan_device_index"].clone();
        assert_eq!(local_vulkan_device_index(&value), Some(2));
        assert_eq!(local_vulkan_device_index(&json!("-0")), Some(0));
        assert_eq!(local_vulkan_device_index(&json!(true)), Some(1));
        assert_eq!(local_vulkan_device_index(&json!(2.0)), Some(2));
        assert_eq!(local_vulkan_device_index(&json!(-0.5)), Some(0));
        assert_eq!(
            local_vulkan_device_index(&json!(u64::from(u32::MAX) + 1)),
            Some(u32::MAX)
        );
        assert_eq!(
            local_vulkan_device_index(&json!("4294967296")),
            Some(u32::MAX)
        );
        assert_eq!(local_vulkan_device_index(&json!(-1)), None);
        assert_eq!(local_vulkan_device_index(&json!("not-an-index")), None);

        let journal = tempfile::tempdir().unwrap();
        let config = journal.path().join("config");
        fs::create_dir_all(&config).unwrap();
        fs::write(config.join("journal.json"), b"not-json").unwrap();
        // The Python-parity fallback applies only to the brain-lane predicate;
        // the separately read override must still surface corrupt settings.
        assert!(local_override_and_brain_lane(journal.path()).is_err());
    }

    #[test]
    fn local_darwin_reaches_the_native_installer_instead_of_refusing() {
        // Native local must stay installable on Darwin through the same
        // orchestrator seam used by the Linux backends.
        let journal = tempfile::tempdir().unwrap();
        let installed = std::cell::Cell::new(false);
        let local = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            Some(solstone_core_local::LocalHardwareAdmission::AppleSilicon {
                total_bytes: Some(16 * 1024 * 1024 * 1024),
            }),
            |_, _| {
                installed.set(true);
                Ok(json!({"status": {"install_state": "installed"}}))
            },
            "darwin",
            "arm64",
        );
        assert!(installed.get(), "Darwin must reach the installer");
        assert_eq!(local.exit_code, 0);
        // ⛔ The refusal string must not survive anywhere in the output. Asserting
        // only on exit code would pass if the refusal moved to a later branch.
        assert!(
            !local
                .stderr
                .iter()
                .any(|line| line.contains("unavailable on Darwin")),
            "{:?}",
            local.stderr
        );
    }

    #[test]
    fn darwin_and_linux_fit_reports_name_the_shared_native_4b_artifacts() {
        let journal = tempfile::tempdir().unwrap();
        let probe = NvidiaProbe {
            schema: "solstone-local-nvidia-probe-v1".to_owned(),
            detected: false,
            gpu_index: None,
            gpu_name: None,
            compute_cap: None,
            arch: None,
            driver_cuda_major: None,
            vram_mib: None,
            unified_memory_mib: None,
            probe_error: Some("injected".to_owned()),
        };
        let choice = BackendChoice {
            backend: Backend::Vulkan,
            reason: "injected".to_owned(),
        };
        let darwin = fit_report::build_local_fit_report(
            journal.path(),
            "local/qwen3.5-4b",
            "darwin",
            "arm64",
            Ok(u64::MAX),
            None,
            &probe,
            &choice,
            true,
            &[],
            None,
            false,
        );
        assert_eq!(darwin.artifact, "local provider artifacts");
        let linux = fit_report::build_local_fit_report(
            journal.path(),
            "local/qwen3.5-4b",
            "linux",
            "x86_64",
            Ok(u64::MAX),
            None,
            &probe,
            &choice,
            true,
            &[],
            None,
            false,
        );
        assert_eq!(linux.artifact, "local provider artifacts");
    }

    #[test]
    fn local_inactive_brain_lane_cannot_add_the_placement_suffix() {
        // Keep this composition-level check: copying the -check hardcoded
        // `true` would make the placement suffix incorrectly reappear.
        let force_cpu = decide_parakeet_auto_placement(Some(6144), true, 1, false, false).force_cpu;
        assert!(!force_cpu);
        let report = fit_report::build_local_fit_report(
            Path::new("/journal"),
            "local/qwen3.5-4b",
            "linux",
            "x86_64",
            Ok(20_u64 * 1024 * 1024 * 1024),
            Some(8_u64 * 1024 * 1024 * 1024),
            &solstone_core_local::NvidiaProbe {
                schema: "test".to_owned(),
                detected: true,
                gpu_index: None,
                gpu_name: None,
                compute_cap: None,
                arch: None,
                driver_cuda_major: None,
                vram_mib: Some(6144),
                unified_memory_mib: None,
                probe_error: None,
            },
            &solstone_core_local::BackendChoice {
                backend: solstone_core_local::Backend::Cuda,
                reason: "test choice".to_owned(),
            },
            true,
            &[solstone_core_local::VulkanDevice {
                index: 0,
                name: "Test GPU".to_owned(),
                device_type: Some(2),
                vram_mib: 6144,
            }],
            None,
            force_cpu,
        );
        let gpu = report
            .checks
            .iter()
            .find(|check| check.name == "gpu")
            .unwrap();
        assert!(!gpu.detail.contains(solstone_core_local::CPU_PLACEMENT_COPY));
    }

    #[cfg(all(feature = "full-tests", target_os = "linux"))]
    #[test]
    fn selected_provider_agrees_in_check_and_setup_on_an_eight_gib_card() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        let device = solstone_core_local::VulkanDevice {
            index: 0,
            name: "Test GPU".into(),
            device_type: Some(2),
            vram_mib: 8192,
        };
        for (config, expected_cpu) in [
            (json!({"providers":{"active":{"provider":"local"}}}), true),
            (json!({"providers":{"active":{"provider":"google"}}}), false),
            (json!({"providers":{"active":{}}}), false),
            (
                json!({"providers":{"active":{"provider":"local"},"local":{
                    "endpoint_url":"http://127.0.0.1:8080","served_model_id":"test-model"
                }}}),
                false,
            ),
        ] {
            fs::write(
                journal.path().join("config/journal.json"),
                config.to_string(),
            )
            .unwrap();
            let observation = || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: vec![device.clone()],
                succeeded: true,
            };
            let (setup, _) = build_local_report_with(
                journal.path(),
                "linux",
                "x86_64",
                NvidiaProbe::absent,
                observation,
                || None,
            )
            .unwrap();
            let inputs = solstone_core_check::gather_host_inputs_with(
                journal.path(),
                "test",
                "linux",
                NvidiaProbe::absent,
                observation,
            );
            let check = solstone_core_check::build_check_report(&inputs);
            let setup_gpu = setup.checks.iter().find(|row| row.name == "gpu").unwrap();
            let check_gpu = check.checks.iter().find(|row| row.name == "gpu").unwrap();
            assert_eq!(
                (
                    setup_gpu
                        .detail
                        .contains(solstone_core_local::CPU_PLACEMENT_COPY),
                    check_gpu
                        .detail
                        .contains(solstone_core_local::CPU_PLACEMENT_COPY)
                ),
                (expected_cpu, expected_cpu)
            );
        }
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn darwin_local_readiness_uses_mlx_and_the_shared_4b_identity() {
        let journal = tempfile::tempdir().unwrap();

        let darwin = readiness_for(journal.path(), true, "darwin", "arm64");
        assert_eq!(darwin["host"]["platform_supported"], json!(true));
        assert_eq!(darwin["host"]["backend"], json!("mlx"));
        assert_eq!(darwin["target"]["model_id"], json!("local/qwen3.5-4b"));
        assert_eq!(darwin["artifacts"]["binary_installed"], json!(false));
        assert!(darwin["host"].get("package_available").is_none());

        let linux = readiness_for(journal.path(), true, "linux", "x86_64");
        assert_eq!(linux["target"]["model_id"], json!("local/qwen3.5-4b"));

        let parakeet = readiness_for(journal.path(), false, "darwin", "arm64");
        assert_eq!(parakeet["provider"], json!("parakeet"));
    }

    #[test]
    fn supervisor_gate_reproduces_all_four_reference_rows() {
        // Measured by running the reference on a host with the stack down:
        //   SOL_SKIP_SUPERVISOR_CHECK=1 -> proceeds (exit 2 on a bad name)
        //   convey accepting            -> proceeds
        //   SOL_SUPERVISOR_SPAWNED=1    -> exit 75, ZERO bytes of stderr
        //   otherwise                   -> exit 1 plus the supervisor line
        let env_of = |set: &'static str| {
            move |name: &str| (name == set).then(|| "1".to_owned()) as Option<String>
        };

        assert!(require_solstone_with(env_of("SOL_SKIP_SUPERVISOR_CHECK"), || false).is_ok());
        assert!(require_solstone_with(|_| None, || true).is_ok());

        let spawned = supervisor_refusal_outcome(
            require_solstone_with(env_of("SOL_SUPERVISOR_SPAWNED"), || false)
                .expect_err("spawned + down must refuse"),
        );
        assert_eq!(spawned.exit_code, 75);
        assert!(
            spawned.stderr.is_empty(),
            "a spawned child must stay silent: {:?}",
            spawned.stderr
        );
        assert!(spawned.stdout.is_empty());

        let interactive = supervisor_refusal_outcome(
            require_solstone_with(|_| None, || false).expect_err("down must refuse"),
        );
        assert_eq!(interactive.exit_code, 1);
        assert_eq!(
            interactive.stderr,
            ["journal isn't running. start it with 'solstone journal up' and retry."]
        );
        assert!(interactive.stdout.is_empty());
    }

    #[test]
    fn unsupported_provider_quotes_the_name_like_the_reference() {
        // `{:?}` double-quotes unconditionally, so this surface read
        // `unsupported provider "bogus"` where the reference reads 'bogus'.
        assert_eq!(reference_repr("bogus"), "'bogus'");
        assert_eq!(reference_repr("it's"), "\"it's\"");
        assert_eq!(reference_repr("say \"hi\""), "'say \"hi\"'");
        assert_eq!(reference_repr("both'and\""), "'both'and\"'");
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn darwin_local_arm_discloses_the_bundled_mlx_runtime_once() {
        // The Mac disclosure describes model downloads and the bundled runtime.
        let journal = tempfile::tempdir().unwrap();
        let executor = |_: &Path, _: solstone_core_local::LocalHardwareAdmission| {
            Ok(json!({"status": {"install_state": "installed"}}))
        };

        let darwin = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(solstone_core_local::LocalHardwareAdmission::AppleSilicon {
                total_bytes: Some(16 * 1024 * 1024 * 1024),
            }),
            executor,
            "darwin",
            "arm64",
        );
        assert_eq!(
            darwin
                .stderr
                .iter()
                .filter(|line| line.as_str()
                    == solstone_core_cli_copy::render_for(
                        crate::host_locale(),
                        MLX_LOCAL_DOWNLOAD_DISCLOSURE,
                        &[]
                    ))
                .count(),
            1,
            "{:?}",
            darwin.stderr
        );

        let linux = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(solstone_core_local::LocalHardwareAdmission::GpuHost {
                backend: solstone_core_local::Backend::Vulkan,
                nvidia_detected: false,
                nvidia_memory_bytes: None,
                probe_ok: true,
                devices: vec![solstone_core_local::VulkanDevice {
                    index: 0,
                    name: "GPU".into(),
                    device_type: Some(2),
                    vram_mib: 6144,
                }],
                override_index: None,
            }),
            executor,
            "linux",
            "x86_64",
        );
        assert_eq!(
            linux.stderr[0],
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                LOCAL_DOWNLOAD_DISCLOSURE,
                &[]
            )
        );
    }

    #[test]
    fn parakeet_disclosure_names_only_the_origin_this_verb_fetches_from() {
        // Every parakeet byte resolves through the artifact catalog's
        // `origin_key` against a single-element host allowlist, so a disclosure
        // naming github.com or huggingface.co would name parties this path
        // never contacts.
        assert!(
            solstone_core_cli_copy::render_for(
                crate::host_locale(),
                PARAKEET_DOWNLOAD_DISCLOSURE,
                &[]
            )
            .contains("updates.solstone.app")
        );
        for third_party in ["github.com", "huggingface.co"] {
            assert!(
                !solstone_core_cli_copy::render_for(
                    crate::host_locale(),
                    PARAKEET_DOWNLOAD_DISCLOSURE,
                    &[]
                )
                .contains(third_party),
                "parakeet disclosure names {third_party}"
            );
        }
        assert!(
            !solstone_core_cli_copy::render_for(
                crate::host_locale(),
                LOCAL_DOWNLOAD_DISCLOSURE,
                &[]
            )
            .contains("github.com")
        );
        assert!(
            !solstone_core_cli_copy::render_for(
                crate::host_locale(),
                LOCAL_DOWNLOAD_DISCLOSURE,
                &[]
            )
            .contains("huggingface.co")
        );
    }

    #[test]
    fn ac6_unknown_provider_surface() {
        let unknown = run_inner(
            options("bogus"),
            || panic!("unknown must not resolve journal"),
            |_| panic!("unknown must not inspect"),
            |_, _| panic!("unknown must not install"),
            |_, _| panic!("local must not install"),
        );
        assert_eq!(unknown.exit_code, 2);
        assert_eq!(
            unknown.stderr,
            ["unsupported provider 'bogus'; supported: local, parakeet"]
        );
    }

    #[test]
    fn ac7_failure_reads_persisted_status_or_reports_unreadable_status() {
        let journal = tempfile::tempdir().unwrap();
        let persisted = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| Err(dispatch_error("download failed")),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(persisted.exit_code, 1);
        assert_eq!(
            serde_json::from_str::<Value>(&persisted.stdout[0]).unwrap()["install_state"],
            "idle"
        );

        fs::create_dir_all(
            status::status_path(journal.path(), "parakeet")
                .parent()
                .unwrap(),
        )
        .unwrap();
        fs::write(status::status_path(journal.path(), "parakeet"), b"not-json").unwrap();
        let unreadable = run_inner_with(
            options("parakeet"),
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report(fit_report::FitSeverity::Ok)),
            None,
            |_, _| Err(dispatch_error("download failed")),
            |_, _| panic!("local must not install"),
            "linux",
            "x86_64",
        );
        assert_eq!(unreadable.exit_code, 1);
        assert!(unreadable.stdout.is_empty());
        assert!(
            unreadable
                .stderr
                .iter()
                .any(|line| line.starts_with("could not read persisted parakeet install status:"))
        );
    }

    fn dispatch_error(message: &str) -> Box<DispatchError> {
        Box::new(DispatchError {
            detail: None,
            envelope: solstone_core_local::install::InstallEnvelope {
                schema: "solstone-local-install-v1",
                outcome: "error",
                result: None,
                error: Some(solstone_core_local::install::InstallError {
                    kind: "download".to_owned(),
                    reason_code: "download_failed".to_owned(),
                    message: message.to_owned(),
                }),
            },
            exit_code: 74,
        })
    }

    fn install_busy_error() -> Box<DispatchError> {
        Box::new(DispatchError {
            detail: None,
            envelope: solstone_core_local::install::InstallEnvelope {
                schema: "solstone-local-install-v1",
                outcome: "error",
                result: None,
                error: Some(solstone_core_local::install::InstallError {
                    kind: "busy".to_owned(),
                    reason_code: "install_busy".to_owned(),
                    message: "local install lease is held".to_owned(),
                }),
            },
            exit_code: lease::BUSY_EXIT_CODE,
        })
    }

    #[cfg(target_os = "linux")]
    fn assert_no_temporary_files(root: &Path) {
        for entry in fs::read_dir(root).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            assert!(
                !entry.file_name().to_string_lossy().contains(".tmp"),
                "temporary artifact leaked under {}",
                path.display()
            );
            if path.is_dir() {
                assert_no_temporary_files(&path);
            }
        }
    }

    #[test]
    #[cfg(feature = "full-tests")]
    fn build_local_report_windows_platform_skips_nvidia_and_calls_vulkan_once() {
        let temp = tempfile::tempdir().unwrap();
        let hardware = solstone_core_local::VulkanDevice {
            index: 0,
            name: "RTX".into(),
            device_type: Some(1),
            vram_mib: 16384,
        };

        // 1. Without verified package (unverified / missing)
        solstone_core_local::install::windows_engine::set_test_windows_llama_package(None);
        for (obs, expected_gpu_severity) in [
            (
                solstone_core_system::vulkan_observe::VulkanObservation {
                    devices: vec![hardware.clone()],
                    succeeded: true,
                },
                solstone_core_local::install::fit_report::FitSeverity::Warning,
            ),
            (
                solstone_core_system::vulkan_observe::VulkanObservation {
                    devices: Vec::new(),
                    succeeded: true,
                },
                solstone_core_local::install::fit_report::FitSeverity::Blocked,
            ),
            (
                solstone_core_system::vulkan_observe::VulkanObservation {
                    devices: Vec::new(),
                    succeeded: false,
                },
                solstone_core_local::install::fit_report::FitSeverity::Unknown,
            ),
        ] {
            let mut nvidia_calls = 0;
            let mut vulkan_calls = 0;
            let (report, _admission) = build_local_report_with(
                temp.path(),
                "windows",
                "x86_64",
                || {
                    nvidia_calls += 1;
                    solstone_core_local::nvidia::NvidiaProbe::absent()
                },
                || {
                    vulkan_calls += 1;
                    obs
                },
                || None,
            )
            .expect("local fit report on windows");

            assert_eq!(nvidia_calls, 0);
            assert_eq!(vulkan_calls, 1);
            let platform_check = report
                .checks
                .iter()
                .find(|c| c.name == "platform")
                .expect("platform check");
            assert_eq!(
                platform_check.severity,
                solstone_core_local::install::fit_report::FitSeverity::Blocked
            );
            let gpu_check = report
                .checks
                .iter()
                .find(|c| c.name == "gpu")
                .expect("gpu check");
            assert_eq!(gpu_check.severity, expected_gpu_severity);
            assert_ne!(
                gpu_check.severity,
                solstone_core_local::install::fit_report::FitSeverity::Ok
            );
        }

        // 2. With verified package injected
        solstone_core_local::install::windows_engine::set_test_windows_llama_package(Some(
            solstone_core_local::install::windows_engine::WindowsLlamaPackage::mock(),
        ));
        for (obs, expected_gpu_severity) in [
            (
                solstone_core_system::vulkan_observe::VulkanObservation {
                    devices: vec![hardware],
                    succeeded: true,
                },
                solstone_core_local::install::fit_report::FitSeverity::Ok,
            ),
            (
                solstone_core_system::vulkan_observe::VulkanObservation {
                    devices: Vec::new(),
                    succeeded: true,
                },
                solstone_core_local::install::fit_report::FitSeverity::Blocked,
            ),
            (
                solstone_core_system::vulkan_observe::VulkanObservation {
                    devices: Vec::new(),
                    succeeded: false,
                },
                solstone_core_local::install::fit_report::FitSeverity::Unknown,
            ),
        ] {
            let mut nvidia_calls = 0;
            let mut vulkan_calls = 0;
            let (report, _) = build_local_report_with(
                temp.path(),
                "windows",
                "x86_64",
                || {
                    nvidia_calls += 1;
                    solstone_core_local::nvidia::NvidiaProbe::absent()
                },
                || {
                    vulkan_calls += 1;
                    obs
                },
                || None,
            )
            .expect("local fit report on windows");

            assert_eq!(nvidia_calls, 0);
            assert_eq!(vulkan_calls, 1);
            let platform_check = report
                .checks
                .iter()
                .find(|c| c.name == "platform")
                .expect("platform check");
            assert_eq!(
                platform_check.severity,
                solstone_core_local::install::fit_report::FitSeverity::Ok
            );
            let gpu_check = report
                .checks
                .iter()
                .find(|c| c.name == "gpu")
                .expect("gpu check");
            assert_eq!(gpu_check.severity, expected_gpu_severity);
        }
        solstone_core_local::install::windows_engine::set_test_windows_llama_package(None);
    }

    #[cfg(all(test, feature = "full-tests"))]
    #[test]
    fn install_provider_refuses_below_bar_hardware_before_acquisition() {
        use solstone_core_local::install::{
            AcquisitionTestGuard, TEST_ACQUIRE_MINT_COUNT, TEST_FETCH_RUNTIME_MEMBER_COUNT,
            TEST_INSTALL_MODEL_COUNT,
        };

        let _guard = AcquisitionTestGuard::new(true);

        // 1. Below-bar AppleSilicon on ("darwin", "aarch64"):
        let journal = tempfile::tempdir().unwrap();
        let below_bar_apple = solstone_core_local::LocalHardwareAdmission::AppleSilicon {
            total_bytes: Some(8 * 1024 * 1024 * 1024),
        };
        let outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(below_bar_apple),
            install_local,
            "darwin",
            "aarch64",
        );
        assert_ne!(outcome.exit_code, 0);
        assert!(
            outcome
                .stderr
                .iter()
                .any(|line| line == "memory_insufficient")
        );
        assert_eq!(TEST_ACQUIRE_MINT_COUNT.with(std::cell::Cell::get), 0);
        assert_eq!(
            TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get),
            0
        );
        assert_eq!(TEST_INSTALL_MODEL_COUNT.with(std::cell::Cell::get), 0);

        // Below-bar GpuHost on ("linux", "x86_64"):
        let journal = tempfile::tempdir().unwrap();
        let below_bar_gpu = solstone_core_local::LocalHardwareAdmission::GpuHost {
            backend: solstone_core_local::Backend::Vulkan,
            nvidia_detected: false,
            nvidia_memory_bytes: None,
            probe_ok: true,
            devices: vec![solstone_core_local::VulkanDevice {
                index: 0,
                name: "dev0".into(),
                device_type: Some(2),
                vram_mib: 4096,
            }],
            override_index: None,
        };
        let outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(below_bar_gpu),
            install_local,
            "linux",
            "x86_64",
        );
        assert_ne!(outcome.exit_code, 0);
        assert!(
            outcome
                .stderr
                .iter()
                .any(|line| line == "gpu_memory_insufficient")
        );
        assert_eq!(TEST_ACQUIRE_MINT_COUNT.with(std::cell::Cell::get), 0);
        assert_eq!(
            TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get),
            0
        );
        assert_eq!(TEST_INSTALL_MODEL_COUNT.with(std::cell::Cell::get), 0);
    }

    // The Windows build installs through its own engine and never fetches these runtime members.
    #[cfg(all(test, feature = "full-tests", not(windows)))]
    #[test]
    fn install_provider_admitted_hardware_reaches_acquisition() {
        use solstone_core_local::install::{
            AcquisitionTestGuard, TEST_ACQUIRE_MINT_COUNT, TEST_FETCH_RUNTIME_MEMBER_COUNT,
        };

        // 2. Eligible and non-Windows unreadable: counters increase.
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let eligible_apple = solstone_core_local::LocalHardwareAdmission::AppleSilicon {
            total_bytes: Some(16 * 1024 * 1024 * 1024),
        };
        let _outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(eligible_apple),
            install_local,
            "darwin",
            "aarch64",
        );
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);

        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let unreadable_apple =
            solstone_core_local::LocalHardwareAdmission::AppleSilicon { total_bytes: None };
        let _outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(unreadable_apple),
            install_local,
            "darwin",
            "aarch64",
        );
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);

        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let eligible_gpu = solstone_core_local::LocalHardwareAdmission::GpuHost {
            backend: solstone_core_local::Backend::Vulkan,
            nvidia_detected: false,
            nvidia_memory_bytes: None,
            probe_ok: true,
            devices: vec![solstone_core_local::VulkanDevice {
                index: 0,
                name: "dev0".into(),
                device_type: Some(2),
                vram_mib: 6144,
            }],
            override_index: None,
        };
        let _outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            None,
            Some(eligible_gpu),
            install_local,
            "linux",
            "x86_64",
        );
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);

        // build_local_report_with on failed probe returns Ok and reaches executor:
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let (report, admission) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            solstone_core_local::nvidia::NvidiaProbe::absent,
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: Vec::new(),
                succeeded: false,
            },
            || None,
        )
        .expect("failed probe build_local_report_with returns Ok");
        let _outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report),
            Some(admission),
            install_local,
            "linux",
            "x86_64",
        );
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);

        // 3. Journal providers.local.vulkan_device_index:
        // Override from a below-bar device to a 6144 MiB device reaches acquisition:
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let config_dir = journal.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            config_dir.join("journal.json"),
            json!({
                "providers": {
                    "local": {
                        "vulkan_device_index": 1
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        let devices = vec![
            solstone_core_local::VulkanDevice {
                index: 0,
                name: "dev0".into(),
                device_type: Some(2),
                vram_mib: 4096,
            },
            solstone_core_local::VulkanDevice {
                index: 1,
                name: "dev1".into(),
                device_type: Some(2),
                vram_mib: 6144,
            },
        ];
        let (report, admission) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            solstone_core_local::nvidia::NvidiaProbe::absent,
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices,
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let _outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report),
            Some(admission),
            install_local,
            "linux",
            "x86_64",
        );
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);

        // Override that misses hardware refuses gpu_unavailable:
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let config_dir = journal.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            config_dir.join("journal.json"),
            json!({
                "providers": {
                    "local": {
                        "vulkan_device_index": 99
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        let devices = vec![
            solstone_core_local::VulkanDevice {
                index: 0,
                name: "dev0".into(),
                device_type: Some(2),
                vram_mib: 4096,
            },
            solstone_core_local::VulkanDevice {
                index: 1,
                name: "dev1".into(),
                device_type: Some(2),
                vram_mib: 6144,
            },
        ];
        let (report, admission) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            solstone_core_local::nvidia::NvidiaProbe::absent,
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices,
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report),
            Some(admission),
            install_local,
            "linux",
            "x86_64",
        );
        assert_ne!(outcome.exit_code, 0);
        assert!(outcome.stderr.iter().any(|line| line == "gpu_unavailable"));
        assert_eq!(TEST_ACQUIRE_MINT_COUNT.with(std::cell::Cell::get), 0);
        assert_eq!(
            TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get),
            0
        );

        // 4. Unequal Vulkan cases through build_local_report_with:
        // Case A: large NVIDIA memory, rejected arch (sm_70), dev0 eligible (8192), dev1 below-bar (4096), index 1
        let _g = AcquisitionTestGuard::new(true);
        TEST_ACQUIRE_MINT_COUNT.with(|c| c.set(0));
        TEST_FETCH_RUNTIME_MEMBER_COUNT.with(|c| c.set(0));
        let journal = tempfile::tempdir().unwrap();
        let config_dir = journal.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            config_dir.join("journal.json"),
            json!({"providers": {"local": {"vulkan_device_index": 1}}}).to_string(),
        )
        .unwrap();
        let devices = vec![
            solstone_core_local::VulkanDevice {
                index: 0,
                name: "eligible-dev0".into(),
                device_type: Some(2),
                vram_mib: 8192,
            },
            solstone_core_local::VulkanDevice {
                index: 1,
                name: "below-bar-dev1".into(),
                device_type: Some(2),
                vram_mib: 4096,
            },
        ];
        let probe_case_a = solstone_core_local::NvidiaProbe {
            schema: "test".to_owned(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("Tesla V100".into()),
            compute_cap: Some("7.0".into()),
            arch: Some("sm_70".into()),
            driver_cuda_major: Some(12),
            vram_mib: Some(24576),
            unified_memory_mib: None,
            probe_error: None,
        };
        let (report_a, admission_a) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            || probe_case_a.clone(),
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: devices.clone(),
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let gpu_check_a = report_a.checks.iter().find(|c| c.name == "gpu").unwrap();
        assert_ne!(gpu_check_a.severity, fit_report::FitSeverity::Ok);
        assert!(gpu_check_a.detail.contains("below-bar-dev1"));
        let outcome_a = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report_a),
            Some(admission_a),
            install_local,
            "linux",
            "x86_64",
        );
        assert_ne!(outcome_a.exit_code, 0);
        assert!(
            outcome_a
                .stderr
                .iter()
                .any(|line| line == "gpu_memory_insufficient")
        );
        assert_eq!(TEST_ACQUIRE_MINT_COUNT.with(std::cell::Cell::get), 0);
        assert_eq!(
            TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get),
            0
        );

        // Case B: small NVIDIA memory (2048), rejected arch (sm_70), dev0 below-bar (4096), dev1 eligible (8192), index 1
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let config_dir = journal.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            config_dir.join("journal.json"),
            json!({"providers": {"local": {"vulkan_device_index": 1}}}).to_string(),
        )
        .unwrap();
        let devices_b = vec![
            solstone_core_local::VulkanDevice {
                index: 0,
                name: "below-bar-dev0".into(),
                device_type: Some(2),
                vram_mib: 4096,
            },
            solstone_core_local::VulkanDevice {
                index: 1,
                name: "eligible-dev1".into(),
                device_type: Some(2),
                vram_mib: 8192,
            },
        ];
        let probe_case_b = solstone_core_local::NvidiaProbe {
            schema: "test".to_owned(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("Quadro P400".into()),
            compute_cap: Some("7.0".into()),
            arch: Some("sm_70".into()),
            driver_cuda_major: Some(12),
            vram_mib: Some(2048),
            unified_memory_mib: None,
            probe_error: None,
        };
        let (report_b, admission_b) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            || probe_case_b.clone(),
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: devices_b.clone(),
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let gpu_check_b = report_b.checks.iter().find(|c| c.name == "gpu").unwrap();
        assert_eq!(gpu_check_b.severity, fit_report::FitSeverity::Ok);
        assert!(gpu_check_b.detail.contains("eligible-dev1"));
        let _outcome_b = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report_b),
            Some(admission_b),
            install_local,
            "linux",
            "x86_64",
        );
        assert!(TEST_ACQUIRE_MINT_COUNT.with(std::cell::Cell::get) > 0);
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);
    }

    // These cases require native CUDA pins: build_local_report_with injects
    // hardware observations, while local_backend_choice resolves the host runtime.
    #[cfg(all(target_os = "linux", feature = "full-tests"))]
    #[test]
    fn install_provider_cuda_admission_composed_lifecycle() {
        use solstone_core_local::install::{AcquisitionTestGuard, TEST_FETCH_RUNTIME_MEMBER_COUNT};

        // build_local_report_with on NVIDIA with both memory fields empty returns Ok and reaches executor:
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let nvd_empty = solstone_core_local::nvidia::NvidiaProbe {
            schema: "solstone-nvidia-probe-v1".into(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("NVIDIA".into()),
            compute_cap: Some("8.9".into()),
            arch: Some("sm_89".into()),
            driver_cuda_major: Some(13),
            vram_mib: None,
            unified_memory_mib: None,
            probe_error: None,
        };
        let (report, admission) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            || nvd_empty,
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: Vec::new(),
                succeeded: true,
            },
            || None,
        )
        .expect("empty nvidia memory build_local_report_with returns Ok");
        let _outcome = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report),
            Some(admission),
            install_local,
            "linux",
            "x86_64",
        );
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);

        // IntegrityBlocked returns before the executor:
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let cuda_key = solstone_core_local::install::pins::platform_key();
        let (_, digest, _) = solstone_core_local::install::pins::cuda_pin(&cuda_key).unwrap();
        let install_dir = solstone_core_local::install::pins::cache_root(journal.path())
            .join("cuda")
            .join(&cuda_key)
            .join(digest);
        fs::create_dir_all(&install_dir).unwrap();
        fs::write(install_dir.join("llama-server"), b"corrupted launcher").unwrap();
        fs::write(install_dir.join("libggml-cuda.so"), b"corrupted twin").unwrap();
        let probe = solstone_core_local::nvidia::NvidiaProbe {
            schema: "solstone-nvidia-probe-v1".into(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("NVIDIA GeForce RTX 4090".into()),
            compute_cap: Some("8.9".into()),
            arch: Some("sm_89".into()),
            driver_cuda_major: Some(13),
            vram_mib: Some(24_576),
            unified_memory_mib: None,
            probe_error: None,
        };
        let report_res = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            || probe,
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: Vec::new(),
                succeeded: true,
            },
            || None,
        );
        assert_eq!(
            report_res.unwrap_err().to_string(),
            "cuda runtime integrity failure"
        );
        assert_eq!(
            TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get),
            0
        );
    }

    #[cfg(all(target_os = "linux", feature = "full-tests"))]
    #[test]
    fn install_provider_cuda_admission_keeps_nvidia_capacity() {
        use solstone_core_local::install::{AcquisitionTestGuard, TEST_FETCH_RUNTIME_MEMBER_COUNT};

        // 6. CUDA proof: empty journal, qualifying probe (sm_89, cuda 13).
        // Below-bar NVIDIA (4096) refuses even if Vulkan dev1 is large (8192). Refusal bytes is NVIDIA size (4294967296).
        TEST_FETCH_RUNTIME_MEMBER_COUNT.with(|c| c.set(0));
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let config_dir = journal.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            config_dir.join("journal.json"),
            json!({"providers": {"local": {"vulkan_device_index": 1}}}).to_string(),
        )
        .unwrap();
        let devices_cuda = vec![
            solstone_core_local::VulkanDevice {
                index: 0,
                name: "dev0".into(),
                device_type: Some(2),
                vram_mib: 4096,
            },
            solstone_core_local::VulkanDevice {
                index: 1,
                name: "large-vulkan-dev1".into(),
                device_type: Some(2),
                vram_mib: 8192,
            },
        ];
        let probe_cuda_below = solstone_core_local::NvidiaProbe {
            schema: "test".to_owned(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("RTX 4050".into()),
            compute_cap: Some("8.9".into()),
            arch: Some("sm_89".into()),
            driver_cuda_major: Some(13),
            vram_mib: Some(4096),
            unified_memory_mib: None,
            probe_error: None,
        };
        let (report_c1, admission_c1) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            || probe_cuda_below.clone(),
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: devices_cuda.clone(),
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let outcome_c1 = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report_c1),
            Some(admission_c1),
            install_local,
            "linux",
            "x86_64",
        );
        assert_ne!(outcome_c1.exit_code, 0);
        assert!(
            outcome_c1
                .stderr
                .iter()
                .any(|line| line == "gpu_memory_insufficient")
        );
        assert!(
            outcome_c1
                .stdout
                .iter()
                .chain(outcome_c1.stderr.iter())
                .any(|line| line.contains("4294967296 bytes"))
        );
        assert_eq!(
            TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get),
            0
        );

        // Eligible NVIDIA (8192) admits even if Vulkan dev1 is small (2048).
        let _g = AcquisitionTestGuard::new(true);
        let journal = tempfile::tempdir().unwrap();
        let config_dir = journal.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            config_dir.join("journal.json"),
            json!({"providers": {"local": {"vulkan_device_index": 1}}}).to_string(),
        )
        .unwrap();
        let devices_cuda_small = vec![
            solstone_core_local::VulkanDevice {
                index: 0,
                name: "dev0".into(),
                device_type: Some(2),
                vram_mib: 4096,
            },
            solstone_core_local::VulkanDevice {
                index: 1,
                name: "small-vulkan-dev1".into(),
                device_type: Some(2),
                vram_mib: 2048,
            },
        ];
        let probe_cuda_eligible = solstone_core_local::NvidiaProbe {
            schema: "test".to_owned(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("RTX 4090".into()),
            compute_cap: Some("8.9".into()),
            arch: Some("sm_89".into()),
            driver_cuda_major: Some(13),
            vram_mib: Some(8192),
            unified_memory_mib: None,
            probe_error: None,
        };
        let (report_c2, admission_c2) = build_local_report_with(
            journal.path(),
            "linux",
            "x86_64",
            || probe_cuda_eligible.clone(),
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: devices_cuda_small.clone(),
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let _outcome_c2 = run_local_inner_with_platform(
            || Ok(journal.path().to_path_buf()),
            |_| missing_readiness(),
            Some(report_c2),
            Some(admission_c2),
            install_local,
            "linux",
            "x86_64",
        );
        assert!(TEST_FETCH_RUNTIME_MEMBER_COUNT.with(std::cell::Cell::get) > 0);
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn fit_report_parakeet_auto_placement_gpu_detail_respects_bundled_vs_byo() {
        let discrete_dev = solstone_core_local::VulkanDevice {
            index: 0,
            name: "RTX 4070".into(),
            device_type: Some(2),
            vram_mib: 8192,
        };
        let probe = solstone_core_local::NvidiaProbe {
            schema: "test".to_owned(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("RTX 4070".into()),
            compute_cap: Some("8.9".into()),
            arch: Some("sm_89".into()),
            driver_cuda_major: Some(13),
            vram_mib: Some(8192),
            unified_memory_mib: None,
            probe_error: None,
        };

        // First install: temp journal, providers.active unset, no endpoint (bundled), no model
        let journal_bundled = tempfile::tempdir().unwrap();
        let (report_bundled, _) = build_local_report_with(
            journal_bundled.path(),
            "linux",
            "x86_64",
            || probe.clone(),
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: vec![discrete_dev.clone()],
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let gpu_check_bundled = report_bundled
            .checks
            .iter()
            .find(|check| check.name == "gpu")
            .expect("gpu check");
        assert!(
            gpu_check_bundled
                .detail
                .contains(solstone_core_local::CPU_PLACEMENT_COPY)
        );

        // Twin on the same devices with both endpoint_url and served_model_id set (BYO)
        let journal_byo = tempfile::tempdir().unwrap();
        let config_dir = journal_byo.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        fs::write(
            config_dir.join("journal.json"),
            json!({
                "providers": {
                    "local": {
                        "endpoint_url": "http://127.0.0.1:8080",
                        "served_model_id": "custom-model"
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        let (report_byo, _) = build_local_report_with(
            journal_byo.path(),
            "linux",
            "x86_64",
            || probe.clone(),
            || solstone_core_system::vulkan_observe::VulkanObservation {
                devices: vec![discrete_dev.clone()],
                succeeded: true,
            },
            || None,
        )
        .unwrap();
        let gpu_check_byo = report_byo
            .checks
            .iter()
            .find(|check| check.name == "gpu")
            .expect("gpu check");
        assert!(
            !gpu_check_byo
                .detail
                .contains(solstone_core_local::CPU_PLACEMENT_COPY)
        );
    }
}
