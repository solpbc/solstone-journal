// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{DoorLifecycle, Ordering};
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
#[path = "population.rs"]
mod population;
#[cfg(not(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
)))]
mod population {
    use std::future::Future;
    use std::sync::Mutex;

    use tokio::sync::watch;
    use tokio::task::JoinHandle;

    struct State {
        stopped: bool,
        tasks: Vec<JoinHandle<()>>,
    }

    pub(in crate::door) struct Carriers {
        stop: watch::Sender<bool>,
        state: Mutex<State>,
    }

    impl Carriers {
        pub(in crate::door) fn new() -> Self {
            let (stop, _) = watch::channel(false);
            Self {
                stop,
                state: Mutex::new(State {
                    stopped: false,
                    tasks: Vec::new(),
                }),
            }
        }

        pub(in crate::door) fn spawn(&self, carrier: impl Future<Output = ()> + Send + 'static) {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if state.stopped {
                return;
            }
            state.tasks.retain(|task| !task.is_finished());
            let mut stop = self.stop.subscribe();
            state.tasks.push(tokio::spawn(async move {
                if *stop.borrow() {
                    return;
                }
                tokio::select! {
                    () = carrier => {},
                    _ = stop.changed() => {},
                }
            }));
        }

        pub(in crate::door) fn request_stop(&self) {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            state.stopped = true;
            self.stop.send_replace(true);
        }

        pub(in crate::door) async fn stop_and_join(&self) {
            self.request_stop();
            let tasks = {
                let mut state = self
                    .state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                std::mem::take(&mut state.tasks)
            };
            for task in tasks {
                let _ = task.await;
            }
        }

        pub(in crate::door) fn resume(&self) -> Result<(), String> {
            let mut state = self
                .state
                .lock()
                .map_err(|_| "paired door is unavailable")?;
            if !state.tasks.is_empty() {
                return Err("paired door has not drained".into());
            }
            state.stopped = false;
            self.stop.send_replace(false);
            Ok(())
        }
    }
}
pub(super) use population::Carriers;
#[cfg(all(
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
    any(target_os = "linux", target_os = "macos", windows)
))]
pub(super) use population::Scope;

#[cfg(all(
    windows,
    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2"))
))]
fn confirm_port(
    root: &solstone_core_journal_io::JournalRoot,
    port: u16,
    outcome: &solstone_core_journal_config_write::BoundConfigOutcome,
    check: &dyn Fn() -> Result<(), String>,
) -> Option<()> {
    use solstone_core_journal_config_write::{
        BoundConfigOutcome, DirectoryFlush, MAX_BOUND_CONFIG_BYTES,
    };
    use solstone_core_journal_io as io;
    use std::ffi::OsStr;
    let config =
        io::open_windows_flat_directory_bound(root, OsStr::new("config"), root.canonical_path())
            .ok()??;
    let current = io::windows_sync_dir::read_single_link_file_bounded(
        &config,
        OsStr::new("journal.json"),
        MAX_BOUND_CONFIG_BYTES,
    )
    .ok()??;
    if let BoundConfigOutcome::Published(record) = outcome
        && (record.directory_flush != DirectoryFlush::Unavailable
            || record.durability_uncertainty.is_some()
            || record.observation_uncertainty.is_some()
            || record.confirmation_refusal.is_some()
            || record.published_identity != Some(current.identity().into())
            || record.candidate_sha256
                != solstone_core_journal_config::fingerprint_journal_config_bytes(current.bytes()))
    {
        return None;
    }
    let settings: serde_json::Value = serde_json::from_slice(current.bytes()).ok()?;
    if settings["pairing"]["direct_port"].as_u64() != Some(u64::from(port)) {
        return None;
    }
    io::confirm_ntfs_observation(&config, &current, check).ok()
}

impl DoorLifecycle {
    fn check_recovery_root(&self, journal: &std::path::Path) -> Result<(), String> {
        self.target_use
            .revalidate()
            .map_err(|error| error.to_string())?;
        if journal != self.parts.journal_root {
            return Err("paired door is bound to a different journal".into());
        }
        Ok(())
    }

    pub(crate) async fn pause_for_recovery(&self, journal: &std::path::Path) -> Result<(), String> {
        self.check_recovery_root(journal)?;
        let retire = async {
            let _rebinding = self.rebinding.lock().await;
            if self.is_stopped() {
                return Err("paired door has stopped".into());
            }
            self.recovery_paused.store(true, Ordering::Release);
            #[cfg(all(
                any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
                any(target_os = "linux", target_os = "macos", windows)
            ))]
            self.loopback_carriers.request_stop();
            self.parts.relay_admissions.clear_door_port();
            self.retire_listener().await;
            self.loopback_carriers.stop_and_join().await;
            self.check_recovery_root(journal)
        };
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        tokio::time::timeout(crate::CONVEY_RUNTIME_SHUTDOWN_TIMEOUT, retire)
            .await
            .map_err(|_| "paired door has not drained")??;
        #[cfg(not(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        )))]
        retire.await?;
        Ok(())
    }

    pub(crate) async fn resume_after_recovery(
        &self,
        journal: &std::path::Path,
    ) -> Result<(), String> {
        #[cfg(not(all(
            windows,
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2"))
        )))]
        use solstone_core_journal_config_write::{BoundConfigOutcome, DirectoryFlush};
        use solstone_core_journal_io::JournalRoot;
        use std::sync::Arc;

        let _rebinding = self.rebinding.lock().await;
        let _target_use = self.target_use.begin().map_err(|error| error.to_string())?;
        let root = Arc::new(JournalRoot::open(journal).map_err(|error| error.to_string())?);
        let check = || {
            self.check_recovery_root(journal)?;
            if self.stopped.load(Ordering::Acquire) {
                return Err("paired door has stopped".into());
            }
            if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(
                journal,
            ) {
                return Err("whole-journal restore is pending".into());
            }
            Ok(())
        };
        check()?;
        let port = self.selected_port.load(Ordering::Acquire);
        if port == 0 {
            return Err("paired door has no selected port".into());
        }
        let transaction =
            solstone_core_journal_config_write::persist_direct_door_port_at_root_checked(
                &root, port, &check,
            )
            .map_err(|error| error.to_string())?;
        #[cfg(all(
            windows,
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2"))
        ))]
        confirm_port(&root, port, &transaction.outcome, &check)
            .ok_or("bound port publication is uncertain")?;
        #[cfg(not(all(
            windows,
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2"))
        )))]
        match transaction.outcome {
            BoundConfigOutcome::Unchanged => {}
            BoundConfigOutcome::Published(publication)
                if publication.directory_flush == DirectoryFlush::Synced
                    && publication.durability_uncertainty.is_none()
                    && publication.observation_uncertainty.is_none()
                    && publication.confirmation_refusal.is_none() => {}
            BoundConfigOutcome::Published(_) => {
                return Err("bound port publication is uncertain".into());
            }
        }
        check()?;
        self.loopback_carriers.resume()?;
        self.recovery_paused.store(false, Ordering::Release);
        let mut options = self.parts.to_options();
        options.port = port;
        let started =
            super::start_with_carriers(options, Arc::clone(&self.loopback_carriers)).await;
        if !self.install_started(started).await {
            self.recovery_paused.store(true, Ordering::Release);
            self.loopback_carriers.stop_and_join().await;
            return Err("paired door did not resume".into());
        }
        self.publish_record().map_err(|error| error.to_string())?;
        check()
    }

    pub(crate) async fn shutdown_and_wait(&self) {
        self.shutdown();
        let _rebinding = self.rebinding.lock().await;
        self.retire_listener().await;
        self.loopback_carriers.stop_and_join().await;
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        self.loopback_carriers.release();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::Carriers;
    use crate::door::{DoorOutcome, DoorStart};

    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn lifecycle_waits_for_in_progress_stream_poll_after_cancelling_carrier() {
        let carriers = Arc::new(Carriers::new());
        let (release, held) = std::sync::mpsc::channel();
        let (signal, entered) = tokio::sync::oneshot::channel();
        let (exited, exit) = tokio::sync::oneshot::channel();
        let (closing, closed) = tokio::sync::oneshot::channel::<()>();
        carriers.spawn(move |scope| {
            Box::pin(async move {
                let _closing = closing;
                scope.workers.spawn(async move {
                    signal.send(()).unwrap();
                    held.recv_timeout(std::time::Duration::from_secs(5))
                        .unwrap();
                    exited.send(()).unwrap();
                });
                std::future::pending::<()>().await;
            })
        });
        entered.await.unwrap();
        let mut drained = std::pin::pin!(carriers.stop_and_join());
        std::future::poll_fn(|cx| {
            assert!(drained.as_mut().poll(cx).is_pending());
            std::task::Poll::Ready(())
        })
        .await;
        assert!(closed.await.is_err());
        assert!(
            tokio::time::timeout(std::time::Duration::from_millis(50), drained.as_mut())
                .await
                .is_err()
        );
        release.send(()).unwrap();
        tokio::time::timeout(std::time::Duration::from_secs(5), drained)
            .await
            .unwrap();
        exit.await.unwrap();
    }

    #[tokio::test]
    async fn retiring_a_listener_joins_its_accepted_network_carrier() {
        struct Dropped(Arc<AtomicBool>);
        impl Drop for Dropped {
            fn drop(&mut self) {
                self.0.store(true, Ordering::Release);
            }
        }

        let carriers = Arc::new(Carriers::new());
        let dropped = Arc::new(AtomicBool::new(false));
        let guard = Dropped(Arc::clone(&dropped));
        let (ready, started) = tokio::sync::oneshot::channel();
        #[cfg(not(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        )))]
        carriers.spawn(async move {
            let _guard = guard;
            ready.send(()).expect("carrier entered");
            std::future::pending::<()>().await;
        });
        #[cfg(all(
            any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
            any(target_os = "linux", target_os = "macos", windows)
        ))]
        carriers.spawn(move |_| {
            Box::pin(async move {
                let _guard = guard;
                ready.send(()).expect("carrier entered");
                std::future::pending::<()>().await;
            })
        });
        started.await.expect("accepted carrier started");
        let listener = DoorStart {
            outcome: DoorOutcome::Bound("127.0.0.1:47657".parse().expect("address")),
            refresh_task: None,
            accept_task: None,
            network_carriers: Some(carriers),
            pairing_reaper_task: None,
            pairing_cap_refusals: None,
        };
        listener.retire().await;
        assert!(dropped.load(Ordering::Acquire), "accepted carrier joined");
    }
}
