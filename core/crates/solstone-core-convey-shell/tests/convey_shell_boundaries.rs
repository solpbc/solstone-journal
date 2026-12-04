// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[path = "boundary_relay.rs"]
mod boundary_relay;
#[path = "boundary_speakers_helper.rs"]
mod boundary_speakers_helper;
#[path = "boundary_tcp.rs"]
mod boundary_tcp;

#[cfg(all(unix, feature = "host"))]
mod bounded_stop_sigterm {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::process::{Child, Command, Stdio};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use axum::Router;
    use axum::routing::get;
    use nix::sys::signal::{Signal, kill};
    use nix::unistd::Pid;

    const CHILD_TEST: &str = "bounded_stop_sigterm::convey_bounded_stop_sigterm_child";
    const MODE_ENV: &str = "CONVEY_BOUNDED_STOP_TEST_MODE";

    struct KillChildOnDrop(Option<Child>);

    impl KillChildOnDrop {
        fn pid(&self) -> i32 {
            self.0
                .as_ref()
                .expect("child present")
                .id()
                .try_into()
                .expect("pid fits i32")
        }

        fn try_wait(&mut self) -> std::io::Result<Option<std::process::ExitStatus>> {
            self.0.as_mut().expect("child present").try_wait()
        }

        fn disarm(&mut self) {
            self.0.take();
        }
    }

    impl Drop for KillChildOnDrop {
        fn drop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    #[ignore]
    #[test]
    fn convey_bounded_stop_sigterm_child() {
        let Ok(_mode) = std::env::var(MODE_ENV) else {
            return;
        };
        let app = Router::new()
            .route(
                "/wedge-worker",
                get(|| async {
                    // Wedge the other worker with a task spawned from outside
                    // the runtime. This worker took the request because it
                    // was polling the I/O driver, and once it blocks nothing
                    // polls the driver again, so a second request might never
                    // be accepted. A spawn from outside wakes the idle worker.
                    let handle = tokio::runtime::Handle::current();
                    std::thread::spawn(move || {
                        drop(handle.spawn(async {
                            println!("ENTERED");
                            let _ = std::io::stdout().flush();
                            std::thread::sleep(Duration::from_secs(60));
                        }));
                    });
                    println!("ENTERED");
                    let _ = std::io::stdout().flush();
                    std::thread::sleep(Duration::from_secs(60));
                    "done"
                }),
            )
            .route(
                "/wedge-blocking",
                get(|| async {
                    let _ = tokio::task::spawn_blocking(|| {
                        println!("ENTERED");
                        let _ = std::io::stdout().flush();
                        std::thread::sleep(Duration::from_secs(60));
                    })
                    .await;
                    "done"
                }),
            );
        solstone_core_convey_shell::run_convey_router_until_signal_for_test(
            app,
            |addr| {
                // Leading newline separates READY from libtest's un-terminated
                // `test <name> ... ` prefix under `--nocapture`.
                println!("\nREADY {addr}");
                let _ = std::io::stdout().flush();
            },
            || {
                println!("SHUTDOWN_COMPLETE");
                let _ = std::io::stdout().flush();
            },
        )
        .expect("bounded stop child exits cleanly");
    }

    fn run_sigterm_wedge_case(mode: &str, path: &'static str, wedges: usize) {
        let mut child = Command::new(std::env::current_exe().expect("test executable"))
            .args([
                "--exact",
                CHILD_TEST,
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(MODE_ENV, mode)
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("spawn bounded-stop child");

        let stdout = child.stdout.take().expect("child stdout");
        let (line_tx, line_rx) = mpsc::channel::<String>();
        let reader = std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = line_tx.send(line);
            }
        });

        let mut guard = KillChildOnDrop(Some(child));
        let ready_deadline = Instant::now() + Duration::from_secs(10);
        let mut seen = Vec::new();
        let addr: SocketAddr = loop {
            let remaining = ready_deadline.saturating_duration_since(Instant::now());
            assert!(
                !remaining.is_zero(),
                "timed out waiting for child READY line; seen={seen:?}"
            );
            let line = line_rx
                .recv_timeout(remaining)
                .unwrap_or_else(|err| panic!("child did not emit READY ({err:?}); seen={seen:?}"));
            if let Some(raw_addr) = line.strip_prefix("READY ") {
                break raw_addr.trim().parse().expect("valid SocketAddr");
            }
            seen.push(line);
        };

        let request_bytes =
            format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .into_bytes();
        let client = std::thread::spawn(move || {
            if let Ok(mut stream) = TcpStream::connect(addr) {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let _ = stream.write_all(&request_bytes);
                let _ = stream.flush();
                let mut sink = [0u8; 16];
                let _ = stream.read(&mut sink);
            }
        });

        let enter_deadline = Instant::now() + Duration::from_secs(10);
        let mut entered = 0usize;
        while entered < wedges {
            let remaining = enter_deadline.saturating_duration_since(Instant::now());
            let line = line_rx.recv_timeout(remaining).unwrap_or_else(|err| {
                panic!("waiting for {wedges} ENTERED lines (saw {entered}): {err:?}")
            });
            if line.trim() == "ENTERED" {
                entered += 1;
            }
        }

        let term_sent = Instant::now();
        kill(Pid::from_raw(guard.pid()), Signal::SIGTERM).expect("send SIGTERM to child");

        let exit_deadline = term_sent + Duration::from_secs(6);
        let status = loop {
            if let Some(status) = guard.try_wait().expect("try_wait child") {
                guard.disarm();
                break status;
            }
            assert!(
                Instant::now() < exit_deadline,
                "child ({mode}) did not exit within 6 s of SIGTERM"
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        let elapsed = term_sent.elapsed();

        let _ = client.join();
        let _ = reader.join();

        let remaining_lines: Vec<String> = line_rx.try_iter().collect();
        assert!(
            remaining_lines
                .iter()
                .any(|line| line.trim() == "SHUTDOWN_COMPLETE"),
            "child ({mode}) exited without post-shutdown sentinel; status={status:?} lines={remaining_lines:?}"
        );
        assert!(
            status.success(),
            "child ({mode}) must exit 0 after bounded shutdown, got {status:?}"
        );
        assert!(
            elapsed >= Duration::from_millis(1800),
            "child ({mode}) exited too quickly ({elapsed:?}) — handler may not have been wedged through the 2 s shutdown timeout"
        );
        assert!(
            elapsed < Duration::from_secs(6),
            "child ({mode}) exceeded bounded shutdown window: {elapsed:?}"
        );
    }

    #[test]
    fn wedged_async_workers_exit_within_shutdown_deadline_on_sigterm() {
        run_sigterm_wedge_case("workers", "/wedge-worker", 2);
    }

    #[test]
    fn wedged_spawn_blocking_work_exits_within_shutdown_deadline_on_sigterm() {
        run_sigterm_wedge_case("blocking", "/wedge-blocking", 1);
    }
}
