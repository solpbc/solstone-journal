// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

#[cfg(windows)]
#[path = "support/parakeet_queue.rs"]
mod parakeet_queue;

use solstone_core_journal_config::work_priority::WorkPriority;
use solstone_core_system::lifecycle::{SupervisorLifecycle, WriterId};
#[cfg(unix)]
use solstone_core_system::lifecycle::{
    acknowledge_hosted_child_admission, arm_parent_loss_coordinator_termination_guard,
};
use solstone_core_system::process::{ManagedProcess, SpawnOptions, apply_parent_death_kill};
#[cfg(unix)]
use std::path::Path;

fn writer_id() -> WriterId {
    WriterId::parse("0123456789abcdef0123456789abcdef").expect("writer ID")
}

fn measure_stdin() {
    let mut held = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut held);
    println!("inherited stdin held {} bytes", held.len());
}

fn read_jobs() {
    let mut pipe = solstone_core_system::process::JobPipe::take()
        .expect("take the pipe")
        .expect("a pipe was offered");
    let status = Command::new(std::env::current_exe().expect("own path"))
        .arg("job-pipe-stdin")
        .status()
        .expect("child with inherited stdin");
    assert!(status.success());
    while let Some(job) = pipe.next_job() {
        println!("job {}", job.sequence);
    }
    println!("pipe closed");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("solstone system test child");
        return;
    }
    #[cfg(unix)]
    {
        if let Some(journal) = std::env::var_os("SOLSTONE_JOURNAL")
            && let Err(error) = acknowledge_hosted_child_admission(Path::new(&journal))
        {
            eprintln!("hosted fixture child admission failed: {error}");
            std::process::exit(78);
        }
    }
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_default();
    match mode.as_str() {
        "job-pipe" => read_jobs(),
        "job-pipe-stdin" => measure_stdin(),
        "job-pipe-bystander" => std::thread::sleep(Duration::from_secs(60)),
        #[cfg(windows)]
        "parakeet-queue-driver" => parakeet_queue::run(args),
        #[cfg(windows)]
        "parakeet-e2e-driver" => parakeet_queue::run_e2e(args),
        #[cfg(windows)]
        "parakeet-start-driver" => parakeet_queue::run_start_outcomes(args),
        #[cfg(windows)]
        "journal" if args.next().as_deref() == Some("think") => parakeet_queue::probe(args),
        // "-m" is llama-server's model flag; "--model" is legacy parakeet-server's.
        "-m" | "--model" => launch_stub(args),
        // Bundled `solstone-core-parakeet-serve` CLI surface.
        #[cfg(any(target_os = "linux", windows))]
        "probe" => {
            let mut backend = "cpu".to_owned();
            let mut rest = args;
            while let Some(arg) = rest.next() {
                if arg == "--backend"
                    && let Some(val) = rest.next()
                {
                    backend = val;
                }
            }
            println!(
                "{{\"ok\":true,\"abi_version\":10,\"lib_version\":\"0.6.1-fixture\",\"backend\":\"{backend}\"}}"
            );
        }
        #[cfg(any(target_os = "linux", windows))]
        "serve" => {
            let mut journal: Option<PathBuf> = None;
            let mut model: Option<PathBuf> = None;
            let mut backend = "cpu".to_owned();
            let mut rest = args;
            while let Some(arg) = rest.next() {
                match arg.as_str() {
                    "--journal" => journal = rest.next().map(PathBuf::from),
                    "--model" => model = rest.next().map(PathBuf::from),
                    "--backend" => {
                        if let Some(val) = rest.next() {
                            backend = val;
                        }
                    }
                    "--threads"
                    | "--max-audio-seconds"
                    | "--max-request-bytes"
                    | "--max-output-bytes"
                    | "--deadline-ms" => {
                        let _ = rest.next();
                    }
                    _ => {}
                }
            }
            let journal = journal.expect("serve fixture requires --journal");
            let model = model.expect("serve fixture requires --model");
            if let Err(error) =
                solstone_core_system::provider_runtime::run_parakeet_test_child_ipc_server(
                    &journal, &model, &backend,
                )
            {
                eprintln!("parakeet IPC fixture error: {error}");
                std::process::exit(1);
            }
        }
        "lines" => {
            println!("stdout-line");
            let _ = std::io::stderr().write_all(b"stderr-line\n");
        }
        "sleep" => std::thread::sleep(Duration::from_secs(30)),
        "think" => think_worker(),
        "hold-model-call" => hold_model_call(args),
        #[cfg(unix)]
        "fork-member" => {
            let ready_path = args.next().expect("ready path");
            // SAFETY: fork is safe in this single-threaded fixture binary entry point
            #[allow(unsafe_code)]
            match unsafe { nix::unistd::fork() }.expect("fork") {
                nix::unistd::ForkResult::Parent { .. } => {
                    let ready = std::path::Path::new(&ready_path);
                    for _ in 0..500 {
                        if ready.exists() {
                            std::process::exit(0);
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    std::process::exit(1);
                }
                nix::unistd::ForkResult::Child => {
                    publish(&ready_path, &std::process::id().to_string());
                    loop {
                        std::thread::park();
                    }
                }
            }
        }
        #[cfg(unix)]
        "parent-loss-termination-guard" => {
            let ready_path = args.next().expect("ready path");
            arm_parent_loss_coordinator_termination_guard()
                .expect("arm parent-loss termination guard");
            publish(ready_path, &std::process::id().to_string());
            std::thread::sleep(Duration::from_secs(30));
        }
        #[cfg(windows)]
        "echo-stdin" => {
            let mut input = Vec::new();
            std::io::stdin()
                .read_to_end(&mut input)
                .expect("read bounded helper input");
            std::io::stdout()
                .write_all(&input)
                .expect("write bounded helper output");
        }
        #[cfg(windows)]
        "write-stdout" => {
            let count = args
                .next()
                .expect("output byte count")
                .parse::<usize>()
                .expect("numeric output byte count");
            std::io::stdout()
                .write_all(&vec![b'x'; count])
                .expect("write bounded stdout fixture");
        }
        #[cfg(windows)]
        "environment-present" => {
            let name = args.next().expect("environment variable name");
            println!(
                "{}",
                if std::env::var_os(name).is_some() {
                    "present"
                } else {
                    "absent"
                }
            );
        }
        #[cfg(windows)]
        "environment-empty" => {
            let name = args.next().expect("environment variable name");
            println!(
                "{}",
                match std::env::var_os(name) {
                    Some(value) if value.is_empty() => "empty",
                    Some(_) => "present",
                    None => "absent",
                }
            );
        }
        #[cfg(windows)]
        "current-directory" => {
            println!(
                "{}",
                std::env::current_dir()
                    .expect("read child current directory")
                    .display()
            );
        }
        #[cfg(windows)]
        "exit-code" => {
            let code = args
                .next()
                .expect("exit code")
                .parse::<u32>()
                .expect("numeric exit code");
            std::process::exit(code as i32);
        }
        #[cfg(windows)]
        "probe-handle-absent" => {
            use windows_sys::Win32::Foundation::{ERROR_INVALID_HANDLE, GetHandleInformation};

            let raw = args
                .next()
                .expect("handle value")
                .parse::<usize>()
                .expect("numeric handle value") as *mut _;
            let mut flags = 0;
            // SAFETY: this intentionally probes only the numeric handle value
            // supplied by the parent; the API writes one HANDLE_FLAGS result.
            #[allow(unsafe_code)]
            let result = unsafe { GetHandleInformation(raw, &raw mut flags) };
            if result != 0 {
                println!("present");
            } else if std::io::Error::last_os_error().raw_os_error()
                == Some(ERROR_INVALID_HANDLE as i32)
            {
                println!("absent");
            } else {
                eprintln!(
                    "unexpected GetHandleInformation failure: {}",
                    std::io::Error::last_os_error()
                );
                std::process::exit(65);
            }
        }
        #[cfg(windows)]
        "job-tree-root" => {
            let root_ready = args.next().expect("root readiness path");
            let grandchild_ready = args.next().expect("grandchild readiness path");
            let executable = std::env::current_exe().expect("fixture executable");
            let mut grandchild = Command::new(executable)
                .args(["job-tree-grandchild", &grandchild_ready])
                .spawn()
                .expect("spawn Job-tree grandchild");
            publish(root_ready, &std::process::id().to_string());
            let _ = grandchild.wait();
        }
        #[cfg(windows)]
        "job-tree-grandchild" => {
            let ready_path = args.next().expect("grandchild readiness path");
            publish(ready_path, &std::process::id().to_string());
            std::thread::sleep(Duration::from_secs(30));
        }
        "host-death-managed" => {
            let ready_path = args.next().expect("ready path");
            let journal_root = args.next().expect("journal root");
            let executable = std::env::current_exe().expect("fixture executable");
            let process = ManagedProcess::spawn(
                vec![
                    executable.to_string_lossy().into_owned(),
                    "sleep".to_owned(),
                ],
                SpawnOptions {
                    journal_root: PathBuf::from(journal_root),
                    reference: "host-death".to_owned(),
                    day: None,
                    sink: None,
                    environment: Default::default(),
                },
            )
            .expect("spawn host-death managed child");
            publish(&ready_path, &process.pid().to_string());
            std::thread::sleep(Duration::from_secs(30));
        }
        "host-death-direct" => {
            let ready_path = args.next().expect("ready path");
            let executable = std::env::current_exe().expect("fixture executable");
            let mut command = Command::new(executable);
            command.arg("sleep");
            apply_parent_death_kill(&mut command);
            // This process is about to be killed externally to simulate host
            // death; the child outliving it (or being reaped by PDEATHSIG) is
            // exactly what the test observes, so it is never wait()ed on here.
            #[allow(clippy::zombie_processes)]
            let child = command.spawn().expect("spawn host-death direct child");
            publish(&ready_path, &child.id().to_string());
            std::thread::sleep(Duration::from_secs(30));
        }
        "hold-supervisor-lock" => {
            let journal = args.next().expect("journal path");
            let ready_path = args.next().expect("ready path");
            let _lifecycle =
                SupervisorLifecycle::boot(&journal, writer_id()).expect("acquire supervisor lock");
            publish(ready_path, "ready");
            std::thread::sleep(Duration::from_secs(30));
        }
        "try-supervisor-lock" => {
            let journal = args.next().expect("journal path");
            let result_path = args.next().expect("result path");
            let value = match SupervisorLifecycle::boot(&journal, writer_id()) {
                Ok(_lifecycle) => "acquired",
                Err(error) if error.to_string() == "supervisor already running" => {
                    "already-running"
                }
                Err(error) => panic!("unexpected lifecycle error: {error}"),
            };
            publish(result_path, value);
        }
        "orphan-sweep-spawner" => {
            let journal = args.next().expect("journal path");
            let ready_path = args.next().expect("ready path");
            let holder_mode = args
                .next()
                .unwrap_or_else(|| "orphan-sweep-holder".to_owned());
            let executable = args
                .next()
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::env::current_exe().expect("fixture executable"));
            let child = Command::new(executable)
                .args([&holder_mode, &journal, &ready_path])
                .env("SOLSTONE_JOURNAL", &journal)
                .spawn()
                .expect("spawn orphan holder");
            // This fixture's purpose is to orphan the holder on this process's exit.
            std::mem::forget(child);
        }
        "orphan-sweep-holder" | "orphan-sweep-holder-resists-term" => {
            let _journal = args.next().expect("journal path");
            let ready_path = args.next().expect("ready path");
            if mode == "orphan-sweep-holder-resists-term" {
                #[cfg(any(target_os = "linux", target_os = "macos"))]
                {
                    let mut signals = nix::sys::signal::SigSet::empty();
                    signals.add(nix::sys::signal::Signal::SIGTERM);
                    signals.thread_block().expect("block SIGTERM");
                }
                #[cfg(not(any(target_os = "linux", target_os = "macos")))]
                std::process::exit(64);
            }
            #[cfg(target_os = "linux")]
            std::fs::write("/proc/self/comm", "journal:holder\n").expect("set proc title");
            publish(ready_path, &std::process::id().to_string());
            std::thread::sleep(Duration::from_secs(30));
        }
        "ready-wait" => {
            let ready_path = args.next().expect("ready path");
            let release_path = args.next().expect("release path");
            publish(ready_path, &fixture_ready_marker());
            while !std::path::Path::new(&release_path).exists() {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
        "ready-sleep" => {
            let ready_path = args.next().expect("ready path");
            let millis: u64 = args
                .next()
                .expect("milliseconds")
                .parse()
                .expect("milliseconds integer");
            publish(ready_path, &fixture_ready_marker());
            std::thread::sleep(Duration::from_millis(millis));
        }
        "ready-sleep-crash-once" => {
            let ready_path = args.next().expect("ready path");
            let state_path = args.next().expect("state path");
            let port_path = args.next().expect("port path");
            publish(&ready_path, &fixture_ready_marker());
            write_fixture_port_file(std::path::Path::new(&port_path));
            match std::fs::read_to_string(&state_path).ok().as_deref() {
                None => {
                    std::fs::write(&state_path, "initial").expect("record initial fixture run");
                    loop {
                        std::thread::park();
                    }
                }
                Some("initial") => {
                    std::fs::write(&state_path, "crashed").expect("record fixture crash");
                    std::process::exit(1);
                }
                Some("crashed") => loop {
                    std::thread::park();
                },
                Some(_) => panic!("unexpected crash-once fixture state"),
            }
        }
        "continuous-lines" => {
            let ready_path = args.next().expect("ready path");
            publish(ready_path, &fixture_ready_marker());
            for index in 0_u64.. {
                println!("line-{index}");
                std::io::stdout().flush().expect("flush stdout");
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        "ready-park" => {
            let ready_path = args.next().expect("ready path");
            publish(ready_path, &fixture_ready_marker());
            loop {
                std::thread::park();
            }
        }
        "always-exit" => std::process::exit(1),
        "always-tempfail" => std::process::exit(75),
        "fail-count-then-park" => {
            let state_path = args.next().expect("state path");
            let failure_count = args
                .next()
                .expect("failure count")
                .parse::<u32>()
                .expect("numeric failure count");
            let exit_code = args
                .next()
                .expect("exit code")
                .parse::<i32>()
                .expect("numeric exit code");
            let attempts = std::fs::read_to_string(&state_path)
                .ok()
                .and_then(|value| value.trim().parse::<u32>().ok())
                .unwrap_or(0)
                + 1;
            std::fs::write(&state_path, attempts.to_string()).expect("record fixture attempt");
            if attempts <= failure_count {
                std::process::exit(exit_code);
            }
            loop {
                std::thread::park();
            }
        }
        "fail-count-then-healthy-exit-then-park" => {
            let state_path = args.next().expect("state path");
            let failure_count = args
                .next()
                .expect("failure count")
                .parse::<u32>()
                .expect("numeric failure count");
            let exit_code = args
                .next()
                .expect("exit code")
                .parse::<i32>()
                .expect("numeric exit code");
            let attempts = std::fs::read_to_string(&state_path)
                .ok()
                .and_then(|value| value.trim().parse::<u32>().ok())
                .unwrap_or(0)
                + 1;
            std::fs::write(&state_path, attempts.to_string()).expect("record fixture attempt");
            if attempts <= failure_count {
                std::process::exit(exit_code);
            }
            if attempts == failure_count + 1 {
                std::thread::sleep(Duration::from_secs(61));
                std::process::exit(0);
            }
            loop {
                std::thread::park();
            }
        }
        "never-ready" => loop {
            std::thread::park();
        },
        "restart-once" => {
            let state_path = args.next().expect("state path");
            if std::path::Path::new(&state_path).exists() {
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                }
            } else {
                std::fs::write(&state_path, "exited").expect("record fixture exit");
                std::process::exit(1);
            }
        }
        // Convey's own life once: its door opens after setup, then a clean exit
        // withdraws it, which advances the record's generation.
        "door-withdraw-once" => {
            let state_path = args.next().expect("state path");
            let journal = PathBuf::from(args.next().expect("journal path"));
            if std::path::Path::new(&state_path).exists() {
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                }
            }
            use solstone_core_system::direct_door::{
                DirectDoorOutcome, DirectDoorPublishResult, peek_direct_door_generation,
                publish_direct_door, withhold_direct_door,
            };
            let port = solstone_core_journal_config::read_direct_door_port(&journal)
                .expect("direct-door port");
            let generation = peek_direct_door_generation(&journal).expect("door generation");
            assert_eq!(
                publish_direct_door(&journal, generation, DirectDoorOutcome::Bound { port })
                    .expect("publish door"),
                DirectDoorPublishResult::Published
            );
            assert_eq!(
                withhold_direct_door(&journal, generation, port).expect("withdraw door"),
                DirectDoorPublishResult::Published
            );
            std::fs::write(&state_path, "exited").expect("record fixture exit");
            std::process::exit(0);
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        "block-term-count" => {
            let ready_path = args.next().expect("ready path");
            let count_path = args.next().expect("count path");
            let mut signals = nix::sys::signal::SigSet::empty();
            signals.add(nix::sys::signal::Signal::SIGTERM);
            signals.thread_block().expect("block SIGTERM");
            publish(ready_path, "ready");
            loop {
                let signal = signals.wait().expect("wait SIGTERM");
                if signal == nix::sys::signal::Signal::SIGTERM {
                    let mut file = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&count_path)
                        .expect("open count file");
                    writeln!(file, "term").expect("record SIGTERM");
                    file.flush().expect("flush count");
                }
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        "block-term-count" => std::process::exit(64),
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        "block-term-sleep" => {
            let ready_path = args.next().expect("ready path");
            let mut signals = nix::sys::signal::SigSet::empty();
            signals.add(nix::sys::signal::Signal::SIGTERM);
            signals.thread_block().expect("block SIGTERM");
            publish(ready_path, "ready");
            std::thread::sleep(Duration::from_secs(30));
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        "block-term-sleep" => std::process::exit(64),
        "term-resistant-descendant" => {
            let ready_path = args.next().expect("ready path");
            let executable = std::env::current_exe().expect("fixture executable");
            let mut child = Command::new(executable)
                .args(["block-term-sleep", &ready_path])
                .spawn()
                .expect("spawn term-resistant descendant");
            let _ = child.wait();
        }
        "tcp-descendant-root" => {
            let ready_path = args.next().expect("ready path");
            let executable = std::env::current_exe().expect("fixture executable");
            let mut child = Command::new(executable)
                .args(["tcp-descendant-holder", &ready_path])
                .spawn()
                .expect("spawn TCP descendant");
            let _ = child.wait();
        }
        "tcp-descendant-holder" => {
            let ready_path = args.next().expect("ready path");
            let listener = TcpListener::bind("127.0.0.1:0").expect("bind TCP resource");
            std::fs::write(
                ready_path,
                listener
                    .local_addr()
                    .expect("TCP resource address")
                    .port()
                    .to_string(),
            )
            .expect("signal TCP resource readiness");
            std::thread::sleep(Duration::from_secs(30));
        }
        "setsid-grandchild" => {
            let ready_path = args.next().expect("ready path");
            let executable = std::env::current_exe().expect("fixture executable");
            let mut child = Command::new(executable)
                .args(["escaped-sleep", &ready_path])
                .spawn()
                .expect("spawn escaped grandchild");
            let _ = child.wait();
        }
        "escaped-sleep" => {
            let ready_path = args.next().expect("ready path");
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            nix::unistd::setsid().expect("escape parent process group");
            // Publish the pid, not a literal: the escaped-descendant test has to
            // assert this process is *gone*, and "the parent exited cleanly" is
            // equally true of an implementation that never looked for it.
            publish(ready_path, &std::process::id().to_string());
            std::thread::sleep(Duration::from_secs(30));
        }
        _ => std::process::exit(64),
    }
}

fn fixture_ready_marker() -> String {
    // The trailing pid field must stay last: some callers extract it via
    // `rsplit(':').next()`. The speakers-analyze generation-id field is
    // inserted before it (never appended after) so that extraction, and the
    // `"ready:1"` prefix substring check some callers use, both keep working
    // unchanged.
    format!(
        "ready:{}:{}:{}",
        std::env::var("SOL_SUPERVISOR_SPAWNED").unwrap_or_default(),
        u8::from(std::env::var_os("SOL_SPEAKERS_ANALYZE_INSTALL_GENERATION_ID").is_some()),
        std::process::id()
    )
}

fn write_fixture_port_file(port_path: &std::path::Path) {
    let temporary = port_path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&temporary, "5015").expect("write fixture port");
    std::fs::rename(temporary, port_path).expect("replace fixture port");
}

fn launch_stub(mut args: impl Iterator<Item = String>) {
    let model_path = args.next().unwrap_or_default();
    let arguments = args.collect::<Vec<_>>();
    let port = arguments
        .windows(2)
        .find(|window| window[0] == "--port")
        .and_then(|window| window[1].parse::<u16>().ok());
    // Lifecycle tests may pass either the historic literal marker or a real
    // pinned model path whose fixture contents carry that marker.
    let model = std::fs::read_to_string(&model_path).unwrap_or(model_path);
    match model.trim() {
        "test-ready" | "test-ready-block-term" => {
            if model.trim() == "test-ready-block-term" {
                #[cfg(any(target_os = "linux", target_os = "macos"))]
                {
                    let mut signals = nix::sys::signal::SigSet::empty();
                    signals.add(nix::sys::signal::Signal::SIGTERM);
                    signals.thread_block().expect("block SIGTERM");
                }
                #[cfg(not(any(target_os = "linux", target_os = "macos")))]
                std::process::exit(64);
            }
            let listener = TcpListener::bind(("127.0.0.1", port.expect("launch port")))
                .expect("bind launch stub");
            for stream in listener.incoming() {
                let mut stream = stream.expect("accept health probe");
                let mut request = [0_u8; 1024];
                let _ = stream.read(&mut request);
                stream
                    .write_all(
                        b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
                    )
                    .expect("write health response");
            }
        }
        "test-hold" => std::thread::sleep(Duration::from_secs(30)),
        model => match model.strip_prefix("test-generate\n") {
            Some(directory) => generate_stub(directory.as_ref(), port.expect("launch port")),
            None => std::process::exit(64),
        },
    }
}

/// An engine that takes as long to start as `delay_ms` in `directory` says,
/// wants this launch's key and answers. `log` there gets one line per start
/// and one per request.
fn generate_stub(directory: &std::path::Path, port: u16) {
    let delay_ms = std::fs::read_to_string(directory.join("delay_ms"))
        .map_or(0, |delay| delay.trim().parse().expect("start delay"));
    let log = directory.join("log");
    let record = |line: &str| {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .and_then(|mut log| log.write_all(format!("{line}\n").as_bytes()))
            .expect("append generate stub log");
    };
    let key = std::env::var("LLAMA_API_KEY").expect("launch key");
    record("start");
    std::thread::sleep(Duration::from_millis(delay_ms));
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind generate stub");
    for stream in listener.incoming() {
        let mut stream = stream.expect("accept generate request");
        let Some((head, body)) = read_request(&mut stream) else {
            continue;
        };
        let path = head.split_whitespace().nth(1).unwrap_or_default();
        let authorized =
            head.lines()
                .filter_map(|line| line.split_once(':'))
                .any(|(name, value)| {
                    name.eq_ignore_ascii_case("authorization")
                        && value.trim() == format!("Bearer {key}")
                });
        let (status, answer) = if path != "/health" && !authorized {
            (401, "{}")
        } else {
            match path {
                "/health" => (200, r#"{"loaded_model":"served"}"#),
                "/props" => (200, r#"{"n_ctx":16384,"total_slots":1}"#),
                "/tokenize" => (200, r#"{"tokens":[1]}"#),
                "/v1/chat/completions/input_tokens" => (
                    200,
                    r#"{"object":"response.input_tokens","input_tokens":1}"#,
                ),
                "/v1/chat/completions" => (
                    200,
                    r#"{"choices":[{"message":{"content":"hello"},"finish_reason":"stop"}],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2}}"#,
                ),
                _ => (404, "{}"),
            }
        };
        record(&format!("{path} {status} {}", body.replace('\n', " ")));
        let _ = stream.write_all(
            format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                answer.len()
            )
            .as_bytes(),
        );
    }
}

/// Read one request whole. `None` when the peer hung up first.
fn read_request(stream: &mut impl Read) -> Option<(String, String)> {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk).ok().filter(|read| *read > 0)?;
        bytes.extend_from_slice(&chunk[..read]);
        let text = String::from_utf8_lossy(&bytes);
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let length = head
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
            .map_or(0, |(_, value)| value.trim().parse().unwrap_or(0));
        if body.len() >= length {
            return Some((head.to_owned(), body.to_owned()));
        }
    }
}

/// Publish a readiness or result file by rename, so a test polling for it
/// never reads it while it is still empty.
fn publish(path: impl AsRef<std::path::Path>, contents: &str) {
    let path = path.as_ref();
    let mut staged = path.as_os_str().to_owned();
    staged.push(".partial");
    std::fs::write(&staged, contents).expect("stage fixture file");
    std::fs::rename(&staged, path).expect("publish fixture file");
}

/// A stand-in think worker: one model call through the journal's call line at
/// the priority its queue gave it, logged around the call.
fn think_worker() {
    let journal = PathBuf::from(std::env::var_os("SOLSTONE_TEST_JOURNAL").expect("journal"));
    let reference = std::env::args().next_back().expect("reference");
    let priority = WorkPriority::from_environment().expect("work priority");
    model_call(&journal, priority, || {
        log_model(&format!("start {reference}"));
        std::thread::sleep(Duration::from_millis(100));
        log_model(&format!("end {reference}"));
    });
}

/// Holds the journal's call line as a long call would, until released.
fn hold_model_call(mut args: impl Iterator<Item = String>) {
    let journal = PathBuf::from(args.next().expect("journal"));
    let ready = args.next().expect("ready path");
    let release = PathBuf::from(args.next().expect("release path"));
    model_call(&journal, "4:0".parse().expect("priority"), || {
        publish(&ready, "held");
        // Bounded, so a killed test run cannot orphan a holder forever.
        let deadline = std::time::Instant::now() + Duration::from_secs(60);
        while !release.exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    });
}

fn model_call(journal: &std::path::Path, priority: WorkPriority, call: impl FnOnce()) {
    let _turn = solstone_core_local::admission::wait_for_model_call(journal, priority, &|| false)
        .expect("model call line");
    call();
}

fn log_model(line: &str) {
    let path = std::env::var_os("SOLSTONE_TEST_MODEL_LOG").expect("model log");
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut log| log.write_all(format!("{line}\n").as_bytes()))
        .expect("append model log");
}
