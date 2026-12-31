// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::Write;
use std::process::Command;
use std::time::Duration;

#[path = "warm_child.rs"]
mod warm_child;

/// Run live Sense on one recording until this process is killed.
fn run_sense(journal: &std::path::Path) {
    let (outbound, _events) = std::sync::mpsc::channel();
    let dispatcher = solstone_core_sense::SenseDispatcher::new_with_fixture_program(
        journal.to_path_buf(),
        false,
        false,
        outbound,
        std::env::current_exe().expect("own path"),
    );
    dispatcher.handle(&solstone_core_callosum::CallosumEnvelope {
        tract: "observe".into(),
        event: "observing".into(),
        ts: None,
        extra: serde_json::Map::from_iter([
            ("day".into(), "20260812".into()),
            ("stream".into(), "default".into()),
            ("segment".into(), "120000_2".into()),
            ("files".into(), vec!["warm.flac"].into()),
        ]),
    });
    while journal.exists() {
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn main() {
    let arguments = std::env::args().collect::<Vec<_>>();
    match arguments.get(1).map(String::as_str) {
        Some("--worker") => return warm_child::run_worker(arguments[2].as_ref()),
        Some("--sense") => return run_sense(arguments[2].as_ref()),
        _ => {}
    }
    if let Some((file, journal)) = arguments
        .iter()
        .map(std::path::Path::new)
        .find_map(|file| Some((file, warm_child::journal_of(file)?)))
    {
        if arguments[1] == "transcribe" {
            warm_child::run_child(&journal, file);
        }
        let name = file.file_name().expect("name").to_string_lossy();
        warm_child::event(&journal, &format!("heavy-start {name}"));
        let release = std::path::PathBuf::from(format!("{}.release", file.display()));
        while name.contains("held") && !release.is_file() && journal.exists() {
            std::thread::sleep(Duration::from_millis(20));
        }
        warm_child::event(&journal, &format!("heavy-end {name}"));
        std::process::exit(7);
    }
    if arguments
        .get(1)
        .is_some_and(|value| value == "--grandchild")
    {
        let path = arguments.get(2).expect("grandchild pid path");
        let pending = format!("{path}.tmp");
        std::fs::write(&pending, std::process::id().to_string()).expect("write grandchild pid");
        std::fs::rename(pending, path).expect("publish grandchild pid");
        // Outlive the watchdog and raw-signal control, even on a slow host.
        // If the harness fails, stop when its scratch directory goes away.
        for _ in 0..30 {
            std::thread::sleep(Duration::from_secs(1));
            if !std::path::Path::new(path).exists() {
                break;
            }
        }
        return;
    }
    let file = arguments
        .iter()
        .find(|value| {
            [".flac", ".m4a", ".webm", ".png"]
                .iter()
                .any(|suffix| value.ends_with(suffix))
        })
        .expect("handler input file");
    let marker = format!("{file}.handler");
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(marker)
        .expect("handler log");
    writeln!(
        log,
        "{}",
        arguments.get(1).map(String::as_str).unwrap_or("unknown")
    )
    .expect("handler log write");
    for key in [
        "SOL_SEGMENT",
        "OBSERVER_NAME",
        "SEGMENT_META",
        "SOL_QUEUE_WAIT_MS",
        "SOLSTONE_WORK_PRIORITY",
    ] {
        if let Ok(value) = std::env::var(key) {
            writeln!(log, "{key}={value}").expect("handler environment log write");
        }
    }
    if file.contains("blocked") {
        eprintln!("speech server not ready");
        std::process::exit(69);
    }
    // A handler that records its own failure in the file's processing record.
    for (name, reason, attempts, code) in [
        ("corrupt-zero", "corrupt_input", 1, 0),
        ("corrupt", "corrupt_input", 1, 1),
        ("retryable", "analysis_failed", 1, 1),
    ] {
        if file.contains(name) {
            let handler = if file.ends_with(".png") {
                "depict"
            } else if file.ends_with(".webm") {
                "describe"
            } else {
                "transcribe"
            };
            let header = format!(
                "{{\"_solstone_processing\":{{\"schema\":\"solstone.processing.v1\",\"state\":\"failed\",\"reason_code\":\"{reason}\",\"handler\":\"{handler}\",\"attempts\":{attempts},\"input_size\":5}}}}\n"
            );
            let output = std::path::Path::new(file).with_extension("jsonl");
            std::fs::write(output, header).expect("handler record");
            std::process::exit(code);
        }
    }
    if file.contains("fail") {
        std::process::exit(7);
    }
    if file.contains("gate") {
        let release = std::path::PathBuf::from(format!("{file}.release"));
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !release.is_file() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    if file.contains("sleep") {
        std::thread::sleep(Duration::from_secs(30));
    }
    if file.contains("grandchild") {
        let pid_file = format!("{file}.grandchild-pid");
        #[allow(clippy::zombie_processes)]
        // Intentional: the dispatcher must reap this orphaned child.
        let _grandchild = Command::new(std::env::current_exe().expect("handler exe"))
            .args(["--grandchild", &pid_file])
            .spawn()
            .expect("spawn grandchild");
        std::thread::sleep(Duration::from_secs(30));
    }
    if !file.contains("no-output") {
        let output = std::path::Path::new(file).with_extension("jsonl");
        std::fs::create_dir_all(output.parent().unwrap()).expect("output parent");
        let row = if file.ends_with(".webm") {
            "{\"timestamp\":0}\n"
        } else {
            "{\"start\":0,\"text\":\"fixture\"}\n"
        };
        std::fs::write(output, format!("{{}}\n{row}")).expect("handler output");
    }
}
