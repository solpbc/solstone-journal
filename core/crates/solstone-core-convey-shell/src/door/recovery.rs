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

impl DoorLifecycle {
    fn check_recovery_root(&self, journal: &std::path::Path) -> Result<(), String> {
        self.target_use
            .revalidate()
            .map_err(|error| error.to_string())?;
        if journal != self.options.journal_root {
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
            self.options.relay_admissions.clear_door_port();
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
        match transaction.outcome {
            BoundConfigOutcome::Unchanged => {}
            BoundConfigOutcome::Published(publication)
                if (publication.directory_flush == DirectoryFlush::Synced
                    || (cfg!(windows)
                        && publication.directory_flush == DirectoryFlush::Unavailable))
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
        let mut options = self.options.clone();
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

    #[cfg(all(
        feature = "full-tests",
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    #[tokio::test]
    async fn managed_door_auto_inits_restores_in_place_and_fails_closed_on_corrupt_state() {
        use crate::door::selection_tests::support::Fixture;
        use crate::door::{AuthorizedClientsRead, DeviceDoorAuthorization};
        use crate::door::{DoorLifecycle, DoorStartOptions, RelayAdmissionRegistry};
        use axum::Router;
        use solstone_core_sol_link::generations::{HomeFiles, publication};
        use spl_core::{generation::Parents, proof::ProofKind};
        use std::time::{Duration, SystemTime, UNIX_EPOCH};
        use tokio::sync::watch;

        let f = Fixture::established(1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for path in [&f.root, &f.root.join("link")] {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
            }
            std::fs::set_permissions(
                f.root.join("link/authorized_clients.json"),
                std::fs::Permissions::from_mode(0o600),
            )
            .unwrap();
        }
        let make_door = || {
            let (tx, _) = watch::channel(DeviceDoorAuthorization::from(
                AuthorizedClientsRead::Missing,
            ));
            let d = DoorLifecycle::new(DoorStartOptions {
                journal_root: f.root.clone(),
                port: 0,
                network_ipv4: None,
                handshake_timeout: Duration::from_secs(10),
                stream_stall_timeout: Duration::from_secs(10),
                router: Router::new(),
                carrier_loop_iterations: Default::default(),
                handshake_authorization_read_ticks: Default::default(),
                authorization_sender: tx,
                relay_admissions: Arc::new(RelayAdmissionRegistry::new()),
            });
            d.loopback_carriers.enable_managed();
            d
        };

        let state_path = f.root.join("link/spl2.json");
        assert!(!state_path.exists());
        let d = make_door();
        assert!(d.ensure_started().await);
        assert!(state_path.is_file());

        // Capture T1 with one paired Provisional device.
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let hex = f.instance_id.replace('-', "");
        let jid: [u8; 16] =
            std::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap());
        let id = [0x51; 16];
        let cid = [0x52; 32];
        let keys = Parents {
            dev: [0x53; 32],
            mig: [0x54; 32],
        };
        let service = d.loopback_carriers.proofs().unwrap();
        service
            .files
            .with_lock(|s| {
                let ticket = publication::issue(s, id, cid, now).unwrap();
                publication::commit(s, ticket, keys, now).unwrap();
            })
            .unwrap();
        let t1_bytes = std::fs::read(&state_path).unwrap();

        // Advance to T2 far past T1's provisional deadline and revoke.
        service
            .files
            .with_lock(|s| {
                publication::revoke(s, cid, now + 100_000).unwrap();
            })
            .unwrap();
        drop(service);

        // Same-process pause -> in-place restore of T1 -> resume resets clock watermark.
        d.pause_for_recovery(&f.root).await.unwrap();
        std::fs::write(&state_path, &t1_bytes).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&state_path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        d.resume_after_recovery(&f.root).await.unwrap();
        let resumed = d.loopback_carriers.proofs().unwrap();
        resumed
            .files
            .with_lock(|s| {
                publication::inspect(s, now, |g, current| {
                    assert!(matches!(
                        g.lookup(id, ProofKind::Traffic, current),
                        spl_core::proof::Lookup::Live { .. }
                    ));
                    Ok(())
                })
                .unwrap();
            })
            .unwrap();
        drop(resumed);

        // Same-process pause -> in-place restore of T0 (absent) -> resume recreates empty file.
        d.pause_for_recovery(&f.root).await.unwrap();
        std::fs::remove_file(&state_path).unwrap();
        d.resume_after_recovery(&f.root).await.unwrap();
        assert!(state_path.is_file());
        let empty = d.loopback_carriers.proofs().unwrap();
        empty
            .files
            .with_lock(|s| {
                publication::inspect(s, now, |g, _| {
                    assert!(g.permits_legacy(cid));
                    Ok(())
                })
                .unwrap();
            })
            .unwrap();
        drop(empty);
        d.shutdown_and_wait().await;

        // Corrupt link/spl2.json withholds managed door without overwriting bytes.
        std::fs::write(&state_path, b"corrupt").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&state_path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        let d2 = make_door();
        assert!(!d2.ensure_started().await);
        d2.shutdown_and_wait().await;
        assert_eq!(std::fs::read(&state_path).unwrap(), b"corrupt");
        let _ = HomeFiles::open(&f.root.canonicalize().unwrap(), jid).unwrap();
    }
}
