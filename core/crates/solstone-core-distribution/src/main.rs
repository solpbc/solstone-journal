// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use solstone_core_distribution::acquire;
use solstone_core_distribution::ced_windows_source;
use solstone_core_distribution::cleanroom::{
    bind_loopback, plan_text_from_inventory_path, serve_directory, serve_generation_fixture,
    serve_root_from_args,
};
use solstone_core_distribution::discover_and_validate_inventory;
use solstone_core_distribution::ffmpeg_windows;
use solstone_core_distribution::llama_windows_source;
use solstone_core_distribution::nvattest_windows_source;
use solstone_core_distribution::onnx_windows_source;
use solstone_core_distribution::parakeet_windows_source;
use solstone_core_distribution::produce::{self, ProduceArgs};
use solstone_core_distribution::publish;
use solstone_core_distribution::rfdetr_windows_source;

fn usage() -> &'static str {
    "usage: solstone-distribution <validate|check-build-features|produce|dev-package|check-installed|ffmpeg-bindings|publish|sign|acquire|journal-artifacts|register-v2-origin|fetch-set|windows-component-evidence|windows-native-inputs|ced-windows|ced-windows-arm64|ffmpeg-windows|onnx-windows|onnx-windows-arm64|parakeet-windows|parakeet-windows-arm64|rfdetr-windows|rfdetr-windows-arm64|restic-windows|openmp-windows|llama-windows|llama-windows-arm64|nvattest-windows|nvattest-windows-arm64|cleanroom-plan|cleanroom-serve|cleanroom-generate-serve|help> [ARG]\n\nproduce TARGET DEST [--build-inputs ABSOLUTE_JSON] (Windows also requires --inputs and --logs)\n\nwindows-component-evidence PAYLOAD OUT [--windows-target windows-x86_64|windows-aarch64] (default windows-x86_64)\n\nThe inventory lists files, not an SBOM. Code compiled into an executable is outside it: FFmpeg, the WebView2 loader, Velopack, the Rust crates, and FluidAudio in parakeet-helper and cohere-coreml-helper."
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("check-build-features") => {
            let start = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            match discover_and_validate_inventory(&start)
                .map_err(|error| error.to_string())
                .and_then(|inventory| {
                    produce::build_features::check(&start, &inventory)
                        .map_err(|error| error.to_string())
                }) {
                Ok(checked) => {
                    println!("ORT-linked producer batches checked: {checked}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("fetch-set") => {
            let Some(target) = args.next() else {
                eprintln!("{}", usage());
                return ExitCode::from(2);
            };
            match solstone_core_assets::runtime_fetch_set(&target) {
                Ok(fetches) => {
                    let keys: Vec<String> = fetches
                        .into_iter()
                        .map(|f| f.origin_key().to_string())
                        .collect();
                    match serde_json::to_string(&keys) {
                        Ok(json) => {
                            println!("{json}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => {
                            eprintln!("{e}");
                            ExitCode::from(2)
                        }
                    }
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("windows-component-evidence") => {
            let Some(payload_root) = args.next().map(PathBuf::from) else {
                eprintln!("{}", usage());
                return ExitCode::from(2);
            };
            let Some(out_dir) = args.next().map(PathBuf::from) else {
                eprintln!("{}", usage());
                return ExitCode::from(2);
            };
            // Intel stays the default; ARM is named explicitly, never read
            // from the manifest being checked.
            let architecture = match (args.next().as_deref(), args.next(), args.next()) {
                (None, _, _) => solstone_core_installed_payload::WindowsArchitecture::X86_64,
                (Some("--windows-target"), Some(target), None) => {
                    match solstone_core_installed_payload::WindowsArchitecture::ALL
                        .into_iter()
                        .find(|architecture| architecture.target_id() == target)
                    {
                        Some(architecture) => architecture,
                        None => {
                            eprintln!("unknown --windows-target {target}");
                            return ExitCode::from(2);
                        }
                    }
                }
                _ => {
                    eprintln!("{}", usage());
                    return ExitCode::from(2);
                }
            };
            let dirty = std::process::Command::new("git")
                .args(["status", "--porcelain"])
                .output()
                .map(|o| !o.stdout.is_empty())
                .unwrap_or(false);
            let head = std::process::Command::new("git")
                .args(["rev-parse", "HEAD"])
                .output()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .unwrap_or_default();
            match solstone_core_distribution::component_evidence::render_windows_component_evidence_for_target(
                &payload_root,
                &head,
                dirty,
                None,
                &out_dir,
                architecture,
            ) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("validate") => {
            let start = args
                .next()
                .map(PathBuf::from)
                .or_else(|| env::current_dir().ok())
                .unwrap_or_else(|| PathBuf::from("."));
            match discover_and_validate_inventory(&start) {
                Ok(inventory) => {
                    println!(
                        "inventory ok: product={} entries={} denies={}",
                        inventory.product,
                        inventory.entry.len(),
                        inventory.deny.len()
                    );
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("acquire") => {
            let rest = args.collect::<Vec<_>>();
            match acquire::run(&rest) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("windows-native-inputs") => {
            let rest = args.collect::<Vec<_>>();
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::produce::windows_cli::run_verify_cli(&cwd, &rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("restic-windows") => {
            let rest = args.collect::<Vec<_>>();
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::produce::windows_restic::run_cli(&cwd, &rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("openmp-windows") => {
            let rest = args.collect::<Vec<_>>();
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::produce::windows_openmp::run_cli(&cwd, &rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("ced-windows-arm64") => {
            let rest = args.collect::<Vec<_>>();
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::produce::windows_ced_arm64::run_cli(&cwd, &rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("parakeet-windows-arm64") => {
            let rest = args.collect::<Vec<_>>();
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::produce::windows_parakeet_arm64::run_cli(&cwd, &rest)
            {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("onnx-windows-arm64") => {
            let rest = args.collect::<Vec<_>>();
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::produce::windows_onnx_arm64::run_cli(&cwd, &rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("rfdetr-windows-arm64") => {
            let rest = args.collect::<Vec<_>>();
            let cwd = match env::current_dir() {
                Ok(cwd) => cwd,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::produce::windows_rfdetr_arm64::run_cli(&cwd, &rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("ced-windows") => {
            let rest = args.collect::<Vec<_>>();
            match ced_windows_source::run_cli(&rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("ffmpeg-windows") => {
            let rest = args.collect::<Vec<_>>();
            match ffmpeg_windows::run_cli(&rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("onnx-windows") => {
            let rest = args.collect::<Vec<_>>();
            match onnx_windows_source::run_cli(&rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("parakeet-windows") => {
            let rest = args.collect::<Vec<_>>();
            match parakeet_windows_source::run_cli(&rest) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("llama-windows-arm64") => {
            let args = args.collect::<Vec<_>>();
            let result = if args.first().is_some_and(|arg| arg == "inspect-artifacts") {
                produce::windows_llama_arm64::run_cli(&args)
            } else {
                match env::current_dir() {
                    Ok(start) => produce::windows_llama_arm64_controlled::run_cli(&start, &args),
                    Err(error) => Err(format!("Llama product directory unavailable: {error}")),
                }
            };
            match result {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("llama-windows") => match llama_windows_source::run_cli(&args.collect::<Vec<_>>()) {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(2)
            }
        },
        Some("rfdetr-windows") => match rfdetr_windows_source::run_cli(&args.collect::<Vec<_>>()) {
            Ok(line) => {
                println!("{line}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(2)
            }
        },
        Some("nvattest-windows") => {
            match nvattest_windows_source::run_cli(&args.collect::<Vec<_>>()) {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("nvattest-windows-arm64") => {
            let args = args.collect::<Vec<_>>();
            let result = if args.first().is_some_and(|arg| arg == "inspect-artifacts") {
                solstone_core_distribution::nvattest_windows_arm64::run_cli(&args)
            } else {
                match env::current_dir() {
                    Ok(start) => produce::windows_nvattest_arm64::run_cli(&start, &args),
                    Err(error) => Err(format!(
                        "ARM nvattest product directory unavailable: {error}"
                    )),
                }
            };
            match result {
                Ok(line) => {
                    println!("{line}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("publish") => {
            let rest = args.collect::<Vec<_>>();
            match publish::run_cli(&rest) {
                Ok(report) => {
                    println!(
                        "published lane={} version={} dest={}",
                        report.lane,
                        report.version,
                        report.dest.display()
                    );
                    for path in report.objects {
                        println!("{}", path.display());
                    }
                    println!("{}", report.latest.display());
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("ffmpeg-bindings") => match args.next() {
            Some(target) => {
                let start = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                match produce::ffmpeg_bindings::run(&target, &start) {
                    Ok(written) => {
                        for path in written {
                            println!("{}", path.display());
                        }
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::from(2)
                    }
                }
            }
            None => {
                eprintln!(
                    "usage: solstone-distribution ffmpeg-bindings <linux-x86_64|linux-aarch64|macos-arm64>"
                );
                ExitCode::from(2)
            }
        },
        Some("produce") => {
            let target = args.next();
            if let Some(architecture) = target
                .as_deref()
                .and_then(solstone_core_installed_payload::WindowsArchitecture::from_target_id)
            {
                let start = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                return match produce::windows_cli::run_cli(
                    &start,
                    &args.collect::<Vec<_>>(),
                    architecture,
                ) {
                    Ok(report) => {
                        println!("{report}");
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::from(2)
                    }
                };
            }
            let dest = args.next();
            match (target, dest) {
                (Some(target), Some(dest)) => {
                    let start = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                    let build_inputs = match args.collect::<Vec<_>>().as_slice() {
                        [] => None,
                        [flag, path] if flag == "--build-inputs" => Some(PathBuf::from(path)),
                        _ => {
                            eprintln!("{}", usage());
                            return ExitCode::from(2);
                        }
                    };
                    match produce::run(ProduceArgs {
                        build_inputs,
                        target_id: target,
                        dest: PathBuf::from(dest),
                        start,
                    }) {
                        Ok(report) => {
                            println!(
                                "produced target={} commit={} lock_sha256={} onnx_wheel_sha256={} onnx_source={}",
                                report.target,
                                report.commit,
                                report.lock_sha256,
                                report.onnx_wheel_sha256,
                                report.onnx_source
                            );
                            for path in report.artifacts {
                                println!("{}", path.display());
                            }
                            println!(
                                "build_host_paths files_scanned={} refusals=0",
                                report.host_path_files_scanned
                            );
                            println!(
                                "{}",
                                produce::format_build_inputs_report_line(
                                    &report.target,
                                    report.build_inputs_sha256.as_deref(),
                                    report.microsoft_sign_in_offered
                                )
                            );
                            match report.cache_prune {
                                Ok(pruned) => eprintln!(
                                    "warm cache: removed {} superseded entries ({} bytes)",
                                    pruned.entries, pruned.bytes
                                ),
                                Err(error) => {
                                    eprintln!("warning: warm cache prune failed: {error}")
                                }
                            }
                            ExitCode::SUCCESS
                        }
                        Err(error) => {
                            eprintln!("{error}");
                            ExitCode::from(2)
                        }
                    }
                }
                _ => {
                    eprintln!("{}", usage());
                    ExitCode::from(2)
                }
            }
        }
        Some("dev-package") => {
            let rest = args.collect::<Vec<_>>();
            let repo = match env::current_dir() {
                Ok(repo) => repo,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(2);
                }
            };
            match solstone_core_distribution::dev_package::parse(&rest)
                .and_then(|parsed| solstone_core_distribution::dev_package::run(&repo, &parsed))
            {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("check-installed") => {
            let root = args.next();
            let version = args.next();
            let target = args.next();
            match (root, version, target) {
                (Some(root), Some(version), Some(target)) => {
                    match solstone_core_distribution::installed_check::check_installed(
                        std::path::Path::new(&root),
                        &version,
                        &target,
                    ) {
                        Ok(()) => {
                            print!(
                                "{}",
                                solstone_core_distribution::installed_check::admitted_line()
                            );
                            ExitCode::SUCCESS
                        }
                        Err(refusal) => {
                            print!(
                                "{}",
                                solstone_core_distribution::installed_check::refusal_line(&refusal)
                            );
                            ExitCode::from(2)
                        }
                    }
                }
                _ => {
                    eprintln!("{}", usage());
                    ExitCode::from(2)
                }
            }
        }
        Some("sign") => {
            solstone_core_distribution::cli_sign::run(&args.collect::<Vec<_>>(), usage())
        }
        Some(command @ ("journal-artifacts" | "register-v2-origin")) => {
            match solstone_core_distribution::transparency::run_cli(
                command,
                &args.collect::<Vec<_>>(),
            ) {
                Ok(code) => ExitCode::from(code),
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("cleanroom-plan") => {
            let start = args
                .next()
                .map(PathBuf::from)
                .or_else(|| env::current_dir().ok())
                .unwrap_or_else(|| PathBuf::from("."));
            let path = start.join("core/distribution/inventory.toml");
            let inventory_path = if path.is_file() { path } else { start.clone() };
            match plan_text_from_inventory_path(&inventory_path) {
                Ok(text) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("cleanroom-serve") => {
            let rest = args.collect::<Vec<_>>();
            match serve_root_from_args(&rest) {
                Ok(root) => match bind_loopback() {
                    Ok((listener, port)) => {
                        println!("127.0.0.1:{port}");
                        let _ = std::io::Write::flush(&mut std::io::stdout());
                        match serve_directory(listener, &root) {
                            Ok(()) => ExitCode::SUCCESS,
                            Err(error) => {
                                eprintln!("{error}");
                                ExitCode::from(2)
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::from(2)
                    }
                },
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::from(2)
                }
            }
        }
        Some("cleanroom-generate-serve") => {
            let evidence = args.next().map(PathBuf::from);
            match evidence {
                Some(evidence) if args.next().is_none() => match bind_loopback() {
                    Ok((listener, port)) => {
                        println!("127.0.0.1:{port}");
                        let _ = std::io::Write::flush(&mut std::io::stdout());
                        match serve_generation_fixture(listener, &evidence) {
                            Ok(()) => ExitCode::SUCCESS,
                            Err(error) => {
                                eprintln!("{error}");
                                ExitCode::from(2)
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("{error}");
                        ExitCode::from(2)
                    }
                },
                _ => {
                    eprintln!("usage: solstone-distribution cleanroom-generate-serve EVIDENCE");
                    ExitCode::from(2)
                }
            }
        }
        Some("help" | "--help" | "-h") | None => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("unknown command {other:?}");
            println!("{}", usage());
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_mentions_out_of_scope_technologies() {
        let u = usage();
        assert!(u.contains("not an SBOM"));
        assert!(u.contains("FFmpeg"));
        assert!(u.contains("WebView2"));
        assert!(u.contains("Velopack"));
        assert!(u.contains("Rust crates"));
        assert!(u.contains("FluidAudio"));
    }
}
