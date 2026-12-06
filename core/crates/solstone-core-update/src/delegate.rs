// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

use crate::ownership::{RecordedComponent, ServicePolicy};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdinMode {
    Closed,
    Inherit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallerOutput {
    pub success: bool,
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub trait InstallerRunner: Send + Sync {
    fn run(
        &self,
        program: &Path,
        args: &[OsString],
        stdin: StdinMode,
    ) -> std::io::Result<InstallerOutput>;
}

pub struct RealInstallerRunner;

impl InstallerRunner for RealInstallerRunner {
    fn run(
        &self,
        program: &Path,
        args: &[OsString],
        stdin: StdinMode,
    ) -> std::io::Result<InstallerOutput> {
        // An installation stays in the foreground until its owner exits;
        // timing out a privileged package manager could return while it is
        // still changing the system.
        run_installer(program, args, stdin, &[])
    }
}

/// Runs the installer for an automatic update: no terminal, and the signal
/// the journal's setup reads to leave the service as it is.
pub struct UnattendedInstallerRunner;

impl InstallerRunner for UnattendedInstallerRunner {
    fn run(
        &self,
        program: &Path,
        args: &[OsString],
        _stdin: StdinMode,
    ) -> std::io::Result<InstallerOutput> {
        run_installer(
            program,
            args,
            StdinMode::Closed,
            &[(crate::automatic::UNATTENDED_ENV, "1")],
        )
    }
}

fn drain_output(mut input: impl Read, echo: bool) -> std::io::Result<Vec<u8>> {
    const LIMIT: usize = 1024 * 1024;
    let mut captured = Vec::new();
    let mut buf = [0; 8192];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        if echo {
            let mut stderr = std::io::stderr().lock();
            stderr.write_all(&buf[..n])?;
            stderr.flush()?;
        }
        let keep = n.min(LIMIT.saturating_sub(captured.len()));
        captured.extend_from_slice(&buf[..keep]);
    }
    Ok(captured)
}

fn run_installer(
    program: &Path,
    args: &[OsString],
    stdin: StdinMode,
    envs: &[(&str, &str)],
) -> std::io::Result<InstallerOutput> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .envs(envs.iter().copied())
        .stdin(match stdin {
            StdinMode::Closed => Stdio::null(),
            StdinMode::Inherit => Stdio::inherit(),
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    let output_thread = thread::spawn(move || drain_output(stdout, false));
    // Prompts and the exact package command must reach the terminal before the
    // installer waits for approval. Structured stdout remains captured.
    let error_thread = thread::spawn(move || drain_output(stderr, true));
    let status = child.wait()?;
    let stdout = output_thread
        .join()
        .map_err(|_| std::io::Error::other("installer output reader failed"))??;
    let stderr = error_thread
        .join()
        .map_err(|_| std::io::Error::other("installer diagnostic reader failed"))??;
    Ok(InstallerOutput {
        success: status.success(),
        exit_code: status.code(),
        stdout,
        stderr,
    })
}

pub fn validate_safe_arg(arg: &str) -> Result<(), String> {
    if arg.contains('\n') || arg.contains('\r') || arg.contains('\0') {
        return Err(format!(
            "argument contains invalid newline or null: {arg:?}"
        ));
    }
    if arg.contains('`')
        || arg.contains('$')
        || arg.contains(';')
        || arg.contains('|')
        || arg.contains('&')
    {
        return Err(format!("argument contains shell metacharacters: {arg:?}"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformInvocation {
    pub args: Vec<OsString>,
    pub stdin_mode: StdinMode,
    pub components: Vec<String>,
}

pub fn append_pq_flags(
    argv: &mut Vec<OsString>,
    pq: &crate::auth::DelegatedPqContext,
) -> Result<(), String> {
    fn check_path<'a>(path: &'a Path, label: &str) -> Result<&'a str, String> {
        let s = path
            .to_str()
            .ok_or_else(|| format!("{label} path is not valid utf-8"))?;
        validate_safe_arg(s)?;
        Ok(s)
    }
    let verifier = check_path(&pq.verifier, "pq verifier")?;
    let trust = check_path(&pq.trust, "pq trust")?;
    let offer = check_path(&pq.offer, "pq offer")?;
    argv.push(OsString::from("--pq-verifier"));
    argv.push(OsString::from(verifier));
    argv.push(OsString::from("--pq-trust"));
    argv.push(OsString::from(trust));
    argv.push(OsString::from("--pq-offer"));
    argv.push(OsString::from(offer));
    if let Some(ref state_dir) = pq.state_dir {
        let dir = check_path(state_dir, "pq state dir")?;
        argv.push(OsString::from("--pq-state-dir"));
        argv.push(OsString::from(dir));
    }
    Ok(())
}

pub fn build_platform_mutation_invocations(
    script: &Path,
    components: &[RecordedComponent],
    prefix: Option<&Path>,
    verified_platform_version: Option<&str>,
    lane: &str,
    yes: bool,
) -> Result<Vec<PlatformInvocation>, String> {
    build_platform_mutation_invocations_with_pq(
        script,
        components,
        prefix,
        verified_platform_version,
        lane,
        yes,
        None,
    )
}

pub fn build_platform_mutation_invocations_with_pq(
    script: &Path,
    components: &[RecordedComponent],
    prefix: Option<&Path>,
    verified_platform_version: Option<&str>,
    lane: &str,
    yes: bool,
    pq: Option<&crate::auth::DelegatedPqContext>,
) -> Result<Vec<PlatformInvocation>, String> {
    validate_safe_arg(lane)?;
    if let Some(ver) = verified_platform_version {
        validate_safe_arg(ver)?;
    }

    let script_str = script
        .to_str()
        .ok_or_else(|| "script path is not valid utf-8".to_owned())?;
    validate_safe_arg(script_str)?;

    if let Some(p) = prefix {
        let p_str = p
            .to_str()
            .ok_or_else(|| "prefix path is not valid utf-8".to_owned())?;
        validate_safe_arg(p_str)?;
    }

    // Split components into Start and NoStart groups
    let mut start_comps = Vec::new();
    let mut nostart_comps = Vec::new();

    for comp in components {
        validate_safe_arg(&comp.name)?;
        match comp.policy {
            ServicePolicy::Start => start_comps.push(comp),
            ServicePolicy::NoStart => nostart_comps.push(comp),
        }
    }

    let mut invocations = Vec::new();

    // Under PQ authorization (rev >= 24 installer), run mixed Start + NoStart
    // components inside ONE single installer transaction using
    // `--no-start-components` so every selected component is pre-verified and
    // retained once before any component activates and the receipt is never
    // marked complete across split groups.
    let consolidated_pq = pq.is_some() && !start_comps.is_empty() && !nostart_comps.is_empty();
    let groups: Vec<(Vec<&RecordedComponent>, bool, Vec<String>)> = if consolidated_pq {
        let mut combined = Vec::with_capacity(start_comps.len() + nostart_comps.len());
        combined.extend(start_comps.iter().copied());
        combined.extend(nostart_comps.iter().copied());
        let ns_names = nostart_comps.iter().map(|c| c.name.clone()).collect();
        vec![(combined, false, ns_names)]
    } else {
        vec![
            (start_comps, false, Vec::new()),
            (nostart_comps, true, Vec::new()),
        ]
    };

    for (group_comps, is_nostart, nostart_subset) in groups {
        if group_comps.is_empty() {
            continue;
        }

        let comp_names: Vec<String> = group_comps.iter().map(|c| c.name.clone()).collect();
        let comps_arg = comp_names.join(",");

        let mut argv = vec![
            OsString::from(script),
            OsString::from("--upgrade"),
            OsString::from("--json"),
            OsString::from("--no-path"),
            OsString::from("--confirm-package-command"),
            OsString::from("--lane"),
            OsString::from(lane),
            OsString::from("--components"),
            OsString::from(comps_arg),
        ];

        let has_tree = group_comps.iter().any(|c| c.route == "tree");
        if has_tree && let Some(p) = prefix {
            argv.push(OsString::from("--prefix"));
            argv.push(OsString::from(p));
        }

        if let Some(ver) = verified_platform_version {
            argv.push(OsString::from("--version"));
            argv.push(OsString::from(ver));
        }

        if is_nostart {
            argv.push(OsString::from("--no-start"));
        } else if !nostart_subset.is_empty() {
            argv.push(OsString::from("--no-start-components"));
            argv.push(OsString::from(nostart_subset.join(",")));
        }

        if let Some(pq_ctx) = pq {
            append_pq_flags(&mut argv, pq_ctx)?;
        }

        #[cfg(feature = "update-test-origin")]
        {
            let (origin, host) = crate::fetch::update_origin();
            if host == "127.0.0.1" {
                validate_safe_arg(&origin)?;
                argv.push(OsString::from("--origin"));
                argv.push(OsString::from(origin));
            }
        }

        let stdin_mode = if yes {
            argv.push(OsString::from("--yes"));
            StdinMode::Closed
        } else {
            StdinMode::Inherit
        };

        invocations.push(PlatformInvocation {
            args: argv,
            stdin_mode,
            components: comp_names,
        });
    }

    Ok(invocations)
}

pub fn build_native_mutation_argv(
    script: &Path,
    prefix: &Path,
    version: &str,
    lane: &str,
    role: &str,
    policy: ServicePolicy,
) -> Result<Vec<OsString>, String> {
    build_native_mutation_argv_with_pq(script, prefix, version, lane, role, policy, None)
}

pub fn build_native_mutation_argv_with_pq(
    script: &Path,
    prefix: &Path,
    version: &str,
    lane: &str,
    role: &str,
    policy: ServicePolicy,
    pq: Option<&crate::auth::DelegatedPqContext>,
) -> Result<Vec<OsString>, String> {
    validate_safe_arg(lane)?;
    validate_safe_arg(role)?;
    validate_safe_arg(version)?;

    if version.contains("-r") {
        return Err(
            "native bootstrap version must be MAJOR.MINOR.PATCH, never a platform revision"
                .to_owned(),
        );
    }

    let script_str = script
        .to_str()
        .ok_or_else(|| "script path is not valid utf-8".to_owned())?;
    validate_safe_arg(script_str)?;

    let p_str = prefix
        .to_str()
        .ok_or_else(|| "prefix path is not valid utf-8".to_owned())?;
    validate_safe_arg(p_str)?;

    let mut argv = vec![
        OsString::from(script),
        OsString::from("--upgrade"),
        OsString::from("--prefix"),
        OsString::from(prefix),
        OsString::from("--version"),
        OsString::from(version),
        OsString::from("--lane"),
        OsString::from(lane),
        OsString::from("--no-path"),
        OsString::from("--role"),
        OsString::from(role),
    ];

    if policy == ServicePolicy::NoStart {
        argv.push(OsString::from("--no-start"));
    }

    if let Some(pq_ctx) = pq {
        append_pq_flags(&mut argv, pq_ctx)?;
    }

    #[cfg(feature = "update-test-origin")]
    {
        let (origin, host) = crate::fetch::update_origin();
        if host == "127.0.0.1" {
            validate_safe_arg(&origin)?;
            argv.push(OsString::from("--origin"));
            argv.push(OsString::from(origin));
        }
    }

    Ok(argv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argv_builder_rejects_shell_metacharacters_and_newlines() {
        let script = Path::new("/var/tmp/install.sh");
        let prefix = Path::new("/var/tmp/prefix\nwith\nnewline");
        let comps = vec![RecordedComponent {
            name: "journal".to_owned(),
            route: "tree".to_owned(),
            policy: ServicePolicy::Start,
            version: Some("2.0.48".to_owned()),
        }];

        let res = build_platform_mutation_invocations(
            script,
            &comps,
            Some(prefix),
            Some("2.0.48-r1"),
            "release",
            true,
        );
        assert!(res.is_err(), "expected newline in prefix to be rejected");

        let bad_prefix = Path::new("/var/tmp/prefix;rm -rf /");
        let res2 = build_platform_mutation_invocations(
            script,
            &comps,
            Some(bad_prefix),
            Some("2.0.48-r1"),
            "release",
            true,
        );
        assert!(res2.is_err(), "expected semicolon in prefix to be rejected");
    }

    #[test]
    fn argv_builder_splits_differing_service_policies_into_separate_invocations() {
        let script = Path::new("/var/tmp/install.sh");
        let prefix = Path::new("/var/tmp/prefix");
        let comps = vec![
            RecordedComponent {
                name: "journal".to_owned(),
                route: "tree".to_owned(),
                policy: ServicePolicy::Start,
                version: Some("2.0.48".to_owned()),
            },
            RecordedComponent {
                name: "desktop".to_owned(),
                route: "tree".to_owned(),
                policy: ServicePolicy::NoStart,
                version: Some("2.0.48".to_owned()),
            },
        ];

        let invocations = build_platform_mutation_invocations(
            script,
            &comps,
            Some(prefix),
            Some("2.0.48-r2"),
            "release",
            true,
        )
        .unwrap();

        assert_eq!(invocations.len(), 2);

        // Group 1: start
        let inv1 = &invocations[0];
        assert_eq!(inv1.components, vec!["journal"]);
        assert!(
            inv1.args
                .contains(&OsString::from("--confirm-package-command"))
        );
        assert!(!inv1.args.contains(&OsString::from("--no-start")));
        assert!(inv1.args.contains(&OsString::from("--yes")));

        // Group 2: nostart
        let inv2 = &invocations[1];
        assert_eq!(inv2.components, vec!["desktop"]);
        assert!(
            inv2.args
                .contains(&OsString::from("--confirm-package-command"))
        );
        assert!(inv2.args.contains(&OsString::from("--no-start")));
        assert!(inv2.args.contains(&OsString::from("--yes")));
    }

    #[test]
    fn argv_builder_appends_confirm_package_command_to_all_platform_mutations() {
        let script = Path::new("/var/tmp/install.sh");
        let comps = vec![RecordedComponent {
            name: "journal".to_owned(),
            route: "deb".to_owned(),
            policy: ServicePolicy::Start,
            version: Some("2.0.48".to_owned()),
        }];

        let invocations = build_platform_mutation_invocations(
            script,
            &comps,
            None,
            Some("2.0.48-r1"),
            "release",
            false,
        )
        .unwrap();

        assert_eq!(invocations.len(), 1);
        assert!(
            invocations[0]
                .args
                .contains(&OsString::from("--confirm-package-command"))
        );
        // package only -> no --prefix
        assert!(!invocations[0].args.contains(&OsString::from("--prefix")));
    }

    #[test]
    fn argv_builder_omits_skip_signature_and_origin_flags() {
        let script = Path::new("/var/tmp/install.sh");
        let comps = vec![RecordedComponent {
            name: "journal".to_owned(),
            route: "tree".to_owned(),
            policy: ServicePolicy::Start,
            version: Some("2.0.48".to_owned()),
        }];

        let invocations = build_platform_mutation_invocations(
            script,
            &comps,
            Some(Path::new("/var/tmp/prefix")),
            Some("2.0.48-r1"),
            "release",
            true,
        )
        .unwrap();

        for arg in &invocations[0].args {
            let s = arg.to_string_lossy();
            assert_ne!(s, "--skip-signature");
            assert_ne!(s, "--origin");
            assert_ne!(s, "--dry-run");
            assert_ne!(s, "--route");
        }
    }

    #[test]
    fn argv_builder_sets_yes_only_when_explicitly_requested() {
        let script = Path::new("/var/tmp/install.sh");
        let comps = vec![RecordedComponent {
            name: "journal".to_owned(),
            route: "deb".to_owned(),
            policy: ServicePolicy::Start,
            version: Some("2.0.48".to_owned()),
        }];

        // yes = false
        let inv_no_yes = build_platform_mutation_invocations(
            script,
            &comps,
            None,
            Some("2.0.48-r1"),
            "release",
            false,
        )
        .unwrap();
        assert!(!inv_no_yes[0].args.contains(&OsString::from("--yes")));
        assert_eq!(inv_no_yes[0].stdin_mode, StdinMode::Inherit);

        // yes = true
        let inv_yes = build_platform_mutation_invocations(
            script,
            &comps,
            None,
            Some("2.0.48-r1"),
            "release",
            true,
        )
        .unwrap();
        assert!(inv_yes[0].args.contains(&OsString::from("--yes")));
        assert_eq!(inv_yes[0].stdin_mode, StdinMode::Closed);
    }

    #[test]
    fn native_version_is_the_journal_component_version_never_platform_revision() {
        let script = Path::new("/var/tmp/install.sh");
        let prefix = Path::new("/var/tmp/prefix");

        let err = build_native_mutation_argv(
            script,
            prefix,
            "2.0.48-r1",
            "release",
            "journal",
            ServicePolicy::Start,
        )
        .unwrap_err();
        assert!(err.contains("never a platform revision"));

        let ok = build_native_mutation_argv(
            script,
            prefix,
            "2.0.48",
            "release",
            "journal",
            ServicePolicy::Start,
        )
        .unwrap();
        assert!(ok.contains(&OsString::from("2.0.48")));
        let ver_idx = ok.iter().position(|a| a == "--version").unwrap();
        assert_eq!(ok[ver_idx + 1], "2.0.48");
        assert!(!ok[ver_idx + 1].to_string_lossy().contains("-r"));
    }

    #[test]
    fn newline_in_a_prefix_is_not_spawned() {
        let bad_prefix = Path::new("/tmp/test\nnewline");
        let err = build_native_mutation_argv(
            Path::new("/tmp/install.sh"),
            bad_prefix,
            "2.0.48",
            "release",
            "journal",
            ServicePolicy::Start,
        )
        .unwrap_err();
        assert!(err.contains("newline"));
    }

    #[test]
    fn pq_mixed_service_policies_consolidate_into_single_transaction() {
        let comps = vec![
            RecordedComponent {
                name: "journal".to_owned(),
                route: "tree".to_owned(),
                policy: ServicePolicy::Start,
                version: Some("2.0.100".to_owned()),
            },
            RecordedComponent {
                name: "desktop".to_owned(),
                route: "tree".to_owned(),
                policy: ServicePolicy::NoStart,
                version: Some("2.0.70".to_owned()),
            },
        ];
        let pq = crate::auth::DelegatedPqContext {
            verifier: std::path::PathBuf::from("/opt/solstone"),
            trust: std::path::PathBuf::from("/tmp/trust.cbor"),
            offer: std::path::PathBuf::from("/tmp/offer.cose"),
            state_dir: Some(std::path::PathBuf::from("/tmp/state")),
        };
        let invs = build_platform_mutation_invocations_with_pq(
            Path::new("/tmp/install.sh"),
            &comps,
            Some(Path::new("/home/u/.local")),
            Some("2.0.101-r1"),
            "release",
            true,
            Some(&pq),
        )
        .unwrap();
        assert_eq!(invs.len(), 1);
        assert_eq!(invs[0].components, vec!["journal", "desktop"]);
        let args = &invs[0].args;
        assert!(args.windows(2).any(|w| {
            w == [
                OsString::from("--components"),
                OsString::from("journal,desktop"),
            ]
        }));
        assert!(args.windows(2).any(|w| {
            w == [
                OsString::from("--no-start-components"),
                OsString::from("desktop"),
            ]
        }));
        assert!(!args.contains(&OsString::from("--no-start")));

        // Legacy non-PQ path retains two invocations for older installers.
        let legacy = build_platform_mutation_invocations(
            Path::new("/tmp/install.sh"),
            &comps,
            Some(Path::new("/home/u/.local")),
            Some("2.0.101-r1"),
            "release",
            true,
        )
        .unwrap();
        assert_eq!(legacy.len(), 2);
    }
}

#[cfg(all(test, feature = "full-tests", target_os = "linux"))]
mod process_tests {
    use super::*;
    #[test]
    fn real_shell_receives_installer_flags_and_captures_one_json_result() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("installer.sh");
        std::fs::write(
            &script,
            r#"case "$1" in --upgrade) printf '{"root_code":"upgraded"}\n';; *) exit 17;; esac
"#,
        )
        .unwrap();
        let args = vec![script.into_os_string(), OsString::from("--upgrade")];
        let output = RealInstallerRunner
            .run(Path::new("/bin/sh"), &args, StdinMode::Closed)
            .unwrap();
        assert!(output.success, "{output:?}");
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()["root_code"],
            "upgraded"
        );
    }
}
