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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformInvocationMode {
    Manual { yes: bool },
    Unattended,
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

pub fn build_platform_mutation_invocation(
    script: &Path,
    components: &[RecordedComponent],
    prefix: Option<&Path>,
    verified_platform_version: &str,
    lane: &str,
    mode: PlatformInvocationMode,
    pq: &crate::auth::DelegatedPqContext,
) -> Result<PlatformInvocation, String> {
    if components.is_empty() {
        return Err("no components selected for platform update".to_owned());
    }
    if verified_platform_version.is_empty() {
        return Err("platform update version must not be empty".to_owned());
    }
    validate_safe_arg(lane)?;
    validate_safe_arg(verified_platform_version)?;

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

    let mut start_comps = Vec::new();
    let mut nostart_comps = Vec::new();

    for comp in components {
        validate_safe_arg(&comp.name)?;
        if matches!(mode, PlatformInvocationMode::Unattended) && comp.route != "tree" {
            return Err(format!(
                "unattended update requires tree route, found {:?} for {:?}",
                comp.route, comp.name
            ));
        }
        match comp.policy {
            ServicePolicy::Start => start_comps.push(comp),
            ServicePolicy::NoStart => nostart_comps.push(comp),
        }
    }

    let mut ordered = Vec::with_capacity(start_comps.len() + nostart_comps.len());
    ordered.extend(start_comps.iter().copied());
    ordered.extend(nostart_comps.iter().copied());

    let comp_names: Vec<String> = ordered.iter().map(|c| c.name.clone()).collect();
    let comps_arg = comp_names.join(",");
    let has_tree = ordered.iter().any(|c| c.route == "tree");

    let mut argv = vec![
        OsString::from(script),
        OsString::from("--upgrade"),
        OsString::from("--json"),
        OsString::from("--no-path"),
    ];

    match mode {
        PlatformInvocationMode::Manual { .. } => {
            argv.push(OsString::from("--confirm-package-command"));
            argv.push(OsString::from("--lane"));
            argv.push(OsString::from(lane));
            argv.push(OsString::from("--components"));
            argv.push(OsString::from(comps_arg));
            if has_tree && let Some(p) = prefix {
                argv.push(OsString::from("--prefix"));
                argv.push(OsString::from(p));
            }
            argv.push(OsString::from("--version"));
            argv.push(OsString::from(verified_platform_version));
        }
        PlatformInvocationMode::Unattended => {
            argv.push(OsString::from("--non-interactive"));
            argv.push(OsString::from("--lane"));
            argv.push(OsString::from(lane));
            argv.push(OsString::from("--version"));
            argv.push(OsString::from(verified_platform_version));
            argv.push(OsString::from("--components"));
            argv.push(OsString::from(comps_arg));
            if has_tree && let Some(p) = prefix {
                argv.push(OsString::from("--prefix"));
                argv.push(OsString::from(p));
            }
        }
    }

    if start_comps.is_empty() {
        argv.push(OsString::from("--no-start"));
    } else if !nostart_comps.is_empty() {
        let nostart_names: Vec<&str> = nostart_comps.iter().map(|c| c.name.as_str()).collect();
        argv.push(OsString::from("--no-start-components"));
        argv.push(OsString::from(nostart_names.join(",")));
    }

    append_pq_flags(&mut argv, pq)?;

    #[cfg(feature = "update-test-origin")]
    {
        let (origin, host) = crate::fetch::update_origin();
        if host == "127.0.0.1" {
            validate_safe_arg(&origin)?;
            argv.push(OsString::from("--origin"));
            argv.push(OsString::from(origin));
        }
    }

    let stdin_mode = match mode {
        PlatformInvocationMode::Manual { yes: true } => {
            argv.push(OsString::from("--yes"));
            StdinMode::Closed
        }
        PlatformInvocationMode::Manual { yes: false } => StdinMode::Inherit,
        PlatformInvocationMode::Unattended => StdinMode::Closed,
    };

    Ok(PlatformInvocation {
        args: argv,
        stdin_mode,
        components: comp_names,
    })
}

pub fn build_native_mutation_argv(
    script: &Path,
    prefix: &Path,
    version: &str,
    lane: &str,
    role: &str,
    policy: ServicePolicy,
    pq: &crate::auth::DelegatedPqContext,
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

    append_pq_flags(&mut argv, pq)?;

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

    fn sample_pq() -> crate::auth::DelegatedPqContext {
        crate::auth::DelegatedPqContext {
            verifier: std::path::PathBuf::from("/opt/solstone"),
            trust: std::path::PathBuf::from("/tmp/trust.cbor"),
            offer: std::path::PathBuf::from("/tmp/offer.cose"),
            state_dir: Some(std::path::PathBuf::from("/tmp/state")),
        }
    }

    fn comp(name: &str, route: &str, policy: ServicePolicy) -> RecordedComponent {
        RecordedComponent {
            name: name.to_owned(),
            route: route.to_owned(),
            policy,
            version: Some("2.0.100".to_owned()),
        }
    }

    fn strings(argv: &[OsString]) -> Vec<String> {
        argv.iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn argv_builder_rejects_shell_metacharacters_newlines_and_empty_inputs() {
        let script = Path::new("/var/tmp/install.sh");
        let prefix = Path::new("/var/tmp/prefix");
        let pq = sample_pq();
        let comps = vec![comp("journal", "tree", ServicePolicy::Start)];

        let res = build_platform_mutation_invocation(
            script,
            &comps,
            Some(Path::new("/var/tmp/prefix\nwith\nnewline")),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(res.is_err(), "expected newline in prefix to be rejected");

        let res2 = build_platform_mutation_invocation(
            script,
            &comps,
            Some(Path::new("/var/tmp/prefix;rm -rf /")),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(res2.is_err(), "expected semicolon in prefix to be rejected");

        // Package-only omits --prefix from argv but still validates a supplied prefix.
        let bad_pkg_prefix = build_platform_mutation_invocation(
            script,
            &[comp("journal", "deb", ServicePolicy::Start)],
            Some(Path::new("/var/tmp/prefix;evil")),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(
            bad_pkg_prefix.is_err(),
            "expected bad prefix to be rejected even for package-only"
        );

        let bad_script = build_platform_mutation_invocation(
            Path::new("/var/tmp/install$(id).sh"),
            &comps,
            Some(prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(
            bad_script.is_err(),
            "expected metachar in script to be rejected"
        );

        let bad_lane = build_platform_mutation_invocation(
            script,
            &comps,
            Some(prefix),
            "2.0.101-r1",
            "release|evil",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(
            bad_lane.is_err(),
            "expected metachar in lane to be rejected"
        );

        let bad_ver = build_platform_mutation_invocation(
            script,
            &comps,
            Some(prefix),
            "2.0.101-r1`id`",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(
            bad_ver.is_err(),
            "expected metachar in version to be rejected"
        );

        let bad_comp = build_platform_mutation_invocation(
            script,
            &[comp("journal&evil", "tree", ServicePolicy::Start)],
            Some(prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(
            bad_comp.is_err(),
            "expected metachar in component name to be rejected"
        );

        for (label, bad_pq) in [
            (
                "verifier",
                crate::auth::DelegatedPqContext {
                    verifier: std::path::PathBuf::from("/opt/sol;evil"),
                    ..sample_pq()
                },
            ),
            (
                "trust",
                crate::auth::DelegatedPqContext {
                    trust: std::path::PathBuf::from("/tmp/trust\n.cbor"),
                    ..sample_pq()
                },
            ),
            (
                "offer",
                crate::auth::DelegatedPqContext {
                    offer: std::path::PathBuf::from("/tmp/offer$x.cose"),
                    ..sample_pq()
                },
            ),
            (
                "state_dir",
                crate::auth::DelegatedPqContext {
                    state_dir: Some(std::path::PathBuf::from("/tmp/state|bad")),
                    ..sample_pq()
                },
            ),
        ] {
            let err = build_platform_mutation_invocation(
                script,
                &comps,
                Some(prefix),
                "2.0.101-r1",
                "release",
                PlatformInvocationMode::Manual { yes: true },
                &bad_pq,
            );
            assert!(
                err.is_err(),
                "expected metachar/newline in pq {label} to be rejected"
            );
        }

        let empty_comps = build_platform_mutation_invocation(
            script,
            &[],
            Some(prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        );
        assert!(
            empty_comps.is_err(),
            "expected empty components to be rejected"
        );

        let empty_ver = build_platform_mutation_invocation(
            script,
            &comps,
            Some(prefix),
            "",
            "release",
            PlatformInvocationMode::Unattended,
            &pq,
        );
        assert!(empty_ver.is_err(), "expected empty version to be rejected");

        let non_tree_unattended = build_platform_mutation_invocation(
            script,
            &[comp("journal", "deb", ServicePolicy::Start)],
            None,
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Unattended,
            &pq,
        );
        assert!(
            non_tree_unattended.is_err(),
            "expected non-tree component to be rejected in unattended mode"
        );
    }

    #[test]
    fn platform_builder_preserves_exact_manual_and_unattended_argv_across_policies() {
        let script = Path::new("/tmp/install.sh");
        let prefix = Path::new("/home/u/.local");
        let pq = sample_pq();

        // Mixed Start + NoStart, intentionally passed with NoStart first to verify ordering.
        let mixed = vec![
            comp("desktop", "tree", ServicePolicy::NoStart),
            comp("journal", "tree", ServicePolicy::Start),
        ];
        let manual_mixed = build_platform_mutation_invocation(
            script,
            &mixed,
            Some(prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        )
        .unwrap();
        assert_eq!(manual_mixed.components, vec!["journal", "desktop"]);
        assert_eq!(manual_mixed.stdin_mode, StdinMode::Closed);
        assert_eq!(
            strings(&manual_mixed.args),
            vec![
                "/tmp/install.sh",
                "--upgrade",
                "--json",
                "--no-path",
                "--confirm-package-command",
                "--lane",
                "release",
                "--components",
                "journal,desktop",
                "--prefix",
                "/home/u/.local",
                "--version",
                "2.0.101-r1",
                "--no-start-components",
                "desktop",
                "--pq-verifier",
                "/opt/solstone",
                "--pq-trust",
                "/tmp/trust.cbor",
                "--pq-offer",
                "/tmp/offer.cose",
                "--pq-state-dir",
                "/tmp/state",
                "--yes",
            ]
        );
        assert!(!manual_mixed.args.contains(&OsString::from("--no-start")));
        assert!(
            !manual_mixed
                .args
                .contains(&OsString::from("--non-interactive"))
        );

        let unattended_mixed = build_platform_mutation_invocation(
            script,
            &mixed,
            Some(prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Unattended,
            &pq,
        )
        .unwrap();
        assert_eq!(unattended_mixed.components, vec!["journal", "desktop"]);
        assert_eq!(unattended_mixed.stdin_mode, StdinMode::Closed);
        assert_eq!(
            strings(&unattended_mixed.args),
            vec![
                "/tmp/install.sh",
                "--upgrade",
                "--json",
                "--no-path",
                "--non-interactive",
                "--lane",
                "release",
                "--version",
                "2.0.101-r1",
                "--components",
                "journal,desktop",
                "--prefix",
                "/home/u/.local",
                "--no-start-components",
                "desktop",
                "--pq-verifier",
                "/opt/solstone",
                "--pq-trust",
                "/tmp/trust.cbor",
                "--pq-offer",
                "/tmp/offer.cose",
                "--pq-state-dir",
                "/tmp/state",
            ]
        );
        assert!(
            !unattended_mixed
                .args
                .contains(&OsString::from("--no-start"))
        );
        assert!(!unattended_mixed.args.contains(&OsString::from("--yes")));
        assert!(
            !unattended_mixed
                .args
                .contains(&OsString::from("--confirm-package-command"))
        );

        // All Start -> neither --no-start nor --no-start-components.
        let all_start = vec![
            comp("journal", "tree", ServicePolicy::Start),
            comp("desktop", "tree", ServicePolicy::Start),
        ];
        for mode in [
            PlatformInvocationMode::Manual { yes: false },
            PlatformInvocationMode::Unattended,
        ] {
            let inv = build_platform_mutation_invocation(
                script,
                &all_start,
                Some(prefix),
                "2.0.101-r1",
                "release",
                mode,
                &pq,
            )
            .unwrap();
            assert!(!inv.args.contains(&OsString::from("--no-start")));
            assert!(!inv.args.contains(&OsString::from("--no-start-components")));
        }

        // All NoStart -> --no-start, never --no-start-components.
        let all_nostart = vec![
            comp("journal", "tree", ServicePolicy::NoStart),
            comp("desktop", "tree", ServicePolicy::NoStart),
        ];
        for mode in [
            PlatformInvocationMode::Manual { yes: false },
            PlatformInvocationMode::Unattended,
        ] {
            let inv = build_platform_mutation_invocation(
                script,
                &all_nostart,
                Some(prefix),
                "2.0.101-r1",
                "release",
                mode,
                &pq,
            )
            .unwrap();
            assert!(inv.args.contains(&OsString::from("--no-start")));
            assert!(!inv.args.contains(&OsString::from("--no-start-components")));
        }
    }

    #[test]
    fn platform_builder_emits_custom_prefix_for_both_mixed_routes_and_omits_for_package_only() {
        let script = Path::new("/tmp/install.sh");
        let custom_prefix = Path::new("/opt/custom-solstone");
        let pq = sample_pq();

        // Mixed route 1: tree journal + deb desktop with custom prefix.
        let tree_journal_pkg_desktop = vec![
            comp("journal", "tree", ServicePolicy::Start),
            comp("desktop", "deb", ServicePolicy::NoStart),
        ];
        let inv1 = build_platform_mutation_invocation(
            script,
            &tree_journal_pkg_desktop,
            Some(custom_prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: false },
            &pq,
        )
        .unwrap();
        assert_eq!(inv1.stdin_mode, StdinMode::Inherit);
        assert!(inv1.args.windows(2).any(|w| {
            w == [
                OsString::from("--prefix"),
                OsString::from("/opt/custom-solstone"),
            ]
        }));
        assert!(inv1.args.windows(2).any(|w| {
            w == [
                OsString::from("--no-start-components"),
                OsString::from("desktop"),
            ]
        }));

        // Mixed route 2: rpm journal + tree desktop with custom prefix.
        let pkg_journal_tree_desktop = vec![
            comp("journal", "rpm", ServicePolicy::Start),
            comp("desktop", "tree", ServicePolicy::NoStart),
        ];
        let inv2 = build_platform_mutation_invocation(
            script,
            &pkg_journal_tree_desktop,
            Some(custom_prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: false },
            &pq,
        )
        .unwrap();
        assert!(inv2.args.windows(2).any(|w| {
            w == [
                OsString::from("--prefix"),
                OsString::from("/opt/custom-solstone"),
            ]
        }));

        // Package-only omits --prefix even when a prefix is passed.
        let pkg_only = vec![
            comp("journal", "deb", ServicePolicy::Start),
            comp("desktop", "deb", ServicePolicy::Start),
        ];
        let inv3 = build_platform_mutation_invocation(
            script,
            &pkg_only,
            Some(custom_prefix),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: false },
            &pq,
        )
        .unwrap();
        assert!(!inv3.args.contains(&OsString::from("--prefix")));
        assert!(
            inv3.args
                .contains(&OsString::from("--confirm-package-command"))
        );

        // Takeover (prefix = None) omits --prefix even for tree components.
        let takeover = build_platform_mutation_invocation(
            script,
            &[comp("journal", "tree", ServicePolicy::Start)],
            None,
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        )
        .unwrap();
        assert!(!takeover.args.contains(&OsString::from("--prefix")));
    }

    #[test]
    fn argv_builder_omits_skip_signature_and_origin_flags() {
        let script = Path::new("/var/tmp/install.sh");
        let pq = sample_pq();
        let comps = vec![comp("journal", "tree", ServicePolicy::Start)];

        let inv = build_platform_mutation_invocation(
            script,
            &comps,
            Some(Path::new("/var/tmp/prefix")),
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        )
        .unwrap();

        for arg in &inv.args {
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
        let pq = sample_pq();
        let comps = vec![comp("journal", "deb", ServicePolicy::Start)];

        let inv_no_yes = build_platform_mutation_invocation(
            script,
            &comps,
            None,
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: false },
            &pq,
        )
        .unwrap();
        assert!(!inv_no_yes.args.contains(&OsString::from("--yes")));
        assert_eq!(inv_no_yes.stdin_mode, StdinMode::Inherit);

        let inv_yes = build_platform_mutation_invocation(
            script,
            &comps,
            None,
            "2.0.101-r1",
            "release",
            PlatformInvocationMode::Manual { yes: true },
            &pq,
        )
        .unwrap();
        assert!(inv_yes.args.contains(&OsString::from("--yes")));
        assert_eq!(inv_yes.stdin_mode, StdinMode::Closed);
    }

    #[test]
    fn native_version_is_the_journal_component_version_never_platform_revision() {
        let script = Path::new("/var/tmp/install.sh");
        let prefix = Path::new("/var/tmp/prefix");
        let pq = sample_pq();

        let err = build_native_mutation_argv(
            script,
            prefix,
            "2.0.48-r1",
            "release",
            "journal",
            ServicePolicy::Start,
            &pq,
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
            &pq,
        )
        .unwrap();
        assert_eq!(
            strings(&ok),
            vec![
                "/var/tmp/install.sh",
                "--upgrade",
                "--prefix",
                "/var/tmp/prefix",
                "--version",
                "2.0.48",
                "--lane",
                "release",
                "--no-path",
                "--role",
                "journal",
                "--pq-verifier",
                "/opt/solstone",
                "--pq-trust",
                "/tmp/trust.cbor",
                "--pq-offer",
                "/tmp/offer.cose",
                "--pq-state-dir",
                "/tmp/state",
            ]
        );
    }

    #[test]
    fn newline_in_a_prefix_is_not_spawned() {
        let bad_prefix = Path::new("/tmp/test\nnewline");
        let pq = sample_pq();
        let err = build_native_mutation_argv(
            Path::new("/tmp/install.sh"),
            bad_prefix,
            "2.0.48",
            "release",
            "journal",
            ServicePolicy::Start,
            &pq,
        )
        .unwrap_err();
        assert!(err.contains("newline"));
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

    #[test]
    fn unattended_runner_sets_unattended_env_and_closed_stdin_while_real_runner_omits_it() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("probe.sh");
        std::fs::write(
            &script,
            r#"stdin_eof=0
if ! read -r _line; then stdin_eof=1; fi
printf '{"unattended":"%s","stdin_eof":%s}\n' "${SOLSTONE_UPDATE_UNATTENDED:-}" "$stdin_eof"
"#,
        )
        .unwrap();
        let args = vec![script.into_os_string()];

        let unattended = UnattendedInstallerRunner
            .run(Path::new("/bin/sh"), &args, StdinMode::Inherit)
            .unwrap();
        assert!(unattended.success, "{unattended:?}");
        let u_json: serde_json::Value = serde_json::from_slice(&unattended.stdout).unwrap();
        assert_eq!(u_json["unattended"], "1");
        assert_eq!(u_json["stdin_eof"], 1);

        let manual = RealInstallerRunner
            .run(Path::new("/bin/sh"), &args, StdinMode::Closed)
            .unwrap();
        assert!(manual.success, "{manual:?}");
        let m_json: serde_json::Value = serde_json::from_slice(&manual.stdout).unwrap();
        assert_eq!(m_json["unattended"], "");
        assert_eq!(m_json["stdin_eof"], 1);
    }
}
