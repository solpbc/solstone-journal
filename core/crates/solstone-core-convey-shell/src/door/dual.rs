// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

#[cfg(test)]
pub(super) type HoldPresence = (
    bool,
    bool,
    tokio::sync::oneshot::Sender<()>,
    std::sync::mpsc::Receiver<()>,
);

pub(super) struct Config {
    #[cfg(test)]
    pub(super) hold_presence: Mutex<Option<HoldPresence>>,
    pub(super) population: std::sync::Weak<recovery::Carriers>,
    pub(super) proofs: Option<Arc<linked::Service>>,
    pub(super) live: Arc<Registry>,
    #[cfg(test)]
    pub(super) buffered: selection_tests::Buffered,
    #[cfg(test)]
    pub(super) reporting: Arc<tokio::sync::Notify>,
    #[cfg(test)]
    pub(super) closed: watch::Sender<Option<spl_home::CarrierClose>>,
    pub(super) target: solstone_core_journal_io::whole_journal_restore::TargetUseOwner,
    pub(super) transport: spl_home::InnerTls,
}

impl Config {
    pub(super) fn current(&self, population: &recovery::Carriers) -> bool {
        Arc::ptr_eq(&self.live, &population.live())
            && match (&self.proofs, population.proofs()) {
                (None, None) => true,
                (Some(expected), Some(current)) => {
                    Arc::ptr_eq(expected, &current) && !current.stopped.load(Ordering::Acquire)
                }
                _ => false,
            }
    }
}

pub(super) async fn server_identity_for_admission(
    slot: &Arc<preauth::Slot>,
    identity: Arc<Mutex<ServerIdentity>>,
    now: i64,
) -> Result<
    (
        Vec<CertificateDer<'static>>,
        rustls::pki_types::PrivateKeyDer<'static>,
    ),
    String,
> {
    slot.blocking(move || {
        identity
            .lock()
            .map_err(|_| "server certificate lock poisoned".to_owned())?
            .for_admission(now)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| format!("server certificate task failed: {error}"))?
}

pub(super) fn configure_socket(stream: &TcpStream) {
    let keepalive = TcpKeepalive::new()
        .with_time(Duration::from_secs(30))
        .with_interval(Duration::from_secs(10))
        .with_retries(3);
    if let Err(error) = SockRef::from(stream).set_tcp_keepalive(&keepalive) {
        log::debug!("paired-device door could not configure TCP keepalive: {error}");
    }
    // Every response is small writes a device is waiting on; never hold one
    // back for the peer's delayed acknowledgement.
    if let Err(error) = stream.set_nodelay(true) {
        log::debug!("paired-device door could not disable Nagle: {error}");
    }
}

// Keep last-seen accounting off the mux driver. Recovery joins even
// a queued worker. A restore hold before admission refuses the write.
// A busy carrier coalesces pings until its previous update finishes.
fn presence(
    config: &Arc<DoorConnectionConfig>,
    workers: &mut tokio::task::JoinSet<()>,
    cid: &LinkedDeviceCid,
    handshake: bool,
) -> tokio::task::AbortHandle {
    let config = config.clone();
    let cid = cid.clone();
    workers.spawn_blocking(move || {
        #[cfg(test)]
        let pause = |admitted: bool| {
            let hold = config
                .dual
                .hold_presence
                .lock()
                .unwrap()
                .take_if(|(first, held, _, _)| *first == handshake && *held == admitted);
            if let Some((_, _, started, release)) = hold {
                started.send(()).unwrap();
                release.recv_timeout(Duration::from_secs(10)).unwrap();
            }
        };
        #[cfg(test)]
        pause(false);
        let Ok(target) = config.dual.target.begin() else {
            return;
        };
        #[cfg(test)]
        pause(true);
        if target.root().revalidate_canonical_binding().is_err() {
            return;
        }
        if handshake {
            record_completed_handshake(&config.journal_root, &cid);
            #[cfg(test)]
            config.dual.buffered.handshake_recorded.notify_one();
        } else {
            solstone_core_sol_link::note_live_device(&config.journal_root, cid.as_str());
        }
        drop(target);
    })
}

pub(super) async fn serve_carrier(
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
    peer: Option<SocketAddr>,
    router: Router,
    config: Arc<DoorConnectionConfig>,
    stream_stall_timeout: Duration,
    (slot, relay_admission): (Arc<preauth::Slot>, Option<RelayAdmissionClaim>),
    scope: &mut recovery::Scope,
) {
    let direct = relay_admission.is_none();
    let carrier_peer = carrier_peer_label(peer, !direct);
    let identity: IdentityCell = Arc::new(Mutex::new(None));
    let mut pairing_admission = None;
    let selected = config
        .dual
        .transport
        .select_at(
            stream,
            || {
                selection::legacy_config(
                    &config,
                    &slot,
                    relay_admission,
                    &carrier_peer,
                    identity.clone(),
                    &mut pairing_admission,
                )
            },
            slot.accepted,
            config.handshake_timeout,
        )
        .await;
    let (
        linked::Ready {
            basis,
            mut connection,
            migration,
            driver,
            lease,
        },
        pairing_control,
        _lease,
    ) = match selected {
        Ok(spl_home::SelectedTls::Auth(leg)) => {
            let Some(ready) = linked::proof(config.clone(), &slot, scope, peer, leg).await else {
                return;
            };
            (ready, None, None)
        }
        Ok(spl_home::SelectedTls::Legacy(legacy)) => {
            let certless_pairing_admitted = pairing_admission.is_some();
            let Some(basis) = capture_to_basis(&identity, peer, certless_pairing_admitted) else {
                log::debug!("paired-device carrier completed without an accepted identity");
                return;
            };
            let pairing_carrier = matches!(basis, AccessBasis::PairingPeer { .. });
            let pairing_control = if pairing_carrier {
                let admission = pairing_admission
                    .clone()
                    .expect("pairing basis requires a pairing admission");
                match config.pairing_registry.admit(admission) {
                    Some(control) => Some(control),
                    None => {
                        // TLS has completed at this point. Refuse without writing a
                        // mux response so the fifth pairing tunnel cannot hang or
                        // masquerade as a TLS admission failure.
                        log::warn!("pairing carrier cap reached; closing cert-less carrier");
                        config
                            .pairing_registry
                            .refusals
                            .fetch_add(1, Ordering::AcqRel);
                        return;
                    }
                }
            } else {
                None
            };
            let _lease = pairing_control
                .as_ref()
                .map(|(id, _, _)| selection::PairingLease(config.pairing_registry.clone(), *id));
            let digest = match &basis {
                AccessBasis::LinkedDevice { .. } => {
                    let Some(digest) = identity
                        .lock()
                        .ok()
                        .and_then(|cell| cell.as_ref().map(|entry| entry.digest))
                    else {
                        return;
                    };
                    Some(digest)
                }
                AccessBasis::PairingPeer { .. } => None,
                AccessBasis::Localhost => return,
            };
            let enabled = digest.and_then(|cid| {
                config
                    .dual
                    .proofs
                    .as_ref()?
                    .migration
                    .identity(&config, cid)
            });
            let Ok(spl_home::LegacyAdmission {
                connection,
                driver,
                stop,
                migration,
            }) = legacy.admit(enabled)
            else {
                return;
            };
            if tokio::time::Instant::now() >= slot.end {
                return;
            }
            let Some(lease) = linked::legacy(config.clone(), &slot, scope, digest, stop).await
            else {
                return;
            };
            (
                linked::Ready {
                    basis,
                    connection,
                    driver,
                    lease,
                    migration: digest.zip(migration),
                },
                pairing_control,
                _lease,
            )
        }
        Ok(spl_home::SelectedTls::Pair(leg)) => {
            if direct {
                let _ = linked::pair(config, &slot, scope, leg).await;
            }
            return;
        }
        Err(error) => {
            log::warn!("paired-device carrier TLS/mux failed peer={carrier_peer}: {error}");
            return;
        }
    };
    let lease = &*scope.lease.insert(lease);
    let workers = &mut scope.workers;
    // The driver may answer a buffered PING on its very first poll,
    // before join! first polls the serving future.
    let mut last_pings_answered = connection.carrier_counts().pings_answered;
    let drive = async {
        driver.await;
        lease.disconnect();
        #[cfg(all(test, feature = "full-tests"))]
        config.dual.buffered.eof.notify_one();
    };
    drop(slot);
    let cid = linked_device_cid(&basis);
    let (counts, mut reports) = watch::channel(RefusalCounts::default());
    let reporter = async {
        let mut reported = RefusalCounts::default();
        while reports.changed().await.is_ok() {
            let current = *reports.borrow_and_update();
            report_carrier_refusals(&config, cid.as_ref(), current, &mut reported).await;
        }
        reported
    };
    let serve = async {
        let mut disconnected = false;
        let mut accounting = cid
            .as_ref()
            .map(|cid| presence(&config, workers, cid, true));
        // The publisher feeds the door's carrier loop. Neither the gate nor the verifier consumes it for decisions.
        let mut authorization = config.authorization.clone();
        // `subscribe()` precedes `refresh_once()`, so this clone can inherit a
        // successful change that predates this carrier's fresh ledger handshake.
        authorization.mark_unchanged();
        let mut authorization_watch_open = true;
        let mut pairing_close = pairing_control
            .as_ref()
            .map(|(_, _, receiver)| receiver.clone());
        let mut refusal_report = tokio::time::interval_at(
            tokio::time::Instant::now() + REFUSAL_REPORT_INTERVAL,
            REFUSAL_REPORT_INTERVAL,
        );
        refusal_report.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut ping_check = tokio::time::interval_at(
            tokio::time::Instant::now() + CARRIER_PING_CHECK_INTERVAL,
            CARRIER_PING_CHECK_INTERVAL,
        );
        ping_check.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            #[cfg(debug_assertions)]
            config
                .carrier_loop_iterations
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            tokio::select! {
                stream = connection.accept_stream() => {
                    let Ok(stream) = stream else { disconnected = true; break; };
                    #[cfg(all(test, feature = "full-tests"))]
                    if config.dual.buffered.pause.swap(false, Ordering::AcqRel) {
                        config.dual.buffered.waiting.notify_one();
                        config.dual.buffered.eof.notified().await;
                    }
                    let work = lease.work();
                    if !work.live() || !config.dual.population.upgrade().is_some_and(|p|config.dual.current(&p)) {
                        disconnected = true;
                        break;
                    }
                    while workers.try_join_next().is_some() {}
                    let router = router.clone()
                        .layer(Extension(RemovalContext::linked(&config, &work, &basis)))
                        .layer(Extension(linked::RekeyContext::new(&config, &work)));
                    let router = if let Some((cid,source))=&migration {
                        let Some(bound)=source.bind(&stream) else {continue;};
                        router.layer(Extension(linked::migration::Request::new(&config,&work,*cid,bound)))
                    }else {router};
                    // Jobs dispatched before attachment can run afterwards.
                    // Track writers from the first linked stream on this door.
                    let router = if matches!(&basis, AccessBasis::LinkedDevice { .. }) {
                        router.layer(Extension(solstone_core_ingest::DeviceWrites(work.clone())))
                    } else {
                        router
                    };
                    let basis = basis.clone();
                    let pairing_admission = pairing_admission.clone();
                    let pairing_state = pairing_control.as_ref().map(|(_, state, _)| state.clone());
                    if let Some(state) = &pairing_state {
                        state.active_streams.fetch_add(1, Ordering::AcqRel);
                    }
                    let stream_pairing_admission = matches!(&basis, AccessBasis::PairingPeer { .. })
                        .then(|| match &pairing_admission {
                            Some(PairingAdmission::Direct)
                                if direct_pairing_window_open(
                                    &NonceStore::new(&config.journal_root),
                                    unix_seconds(),
                                ) => Some(PairingAdmission::Direct),
                            Some(PairingAdmission::Relay(identity)) => {
                                Some(PairingAdmission::Relay(identity.clone()))
                            }
                            Some(PairingAdmission::Direct) | None => None,
                        })
                        .flatten();
                    workers.spawn(async move {
                        let builder = mux_builder();
                        // A 60 s production bound is injected through `serve` for tests.
                        // Every non-zero successful write (including one enabled by a returned
                        // window credit during a slow 2 MiB transfer) resets this deadline.
                        let stream = StallBoundStream::new(stream, stream_stall_timeout);
                        let router = pairing_state.as_ref().map_or(router.clone(), |state| {
                            router.layer(middleware::from_fn_with_state(
                                state.clone(),
                                constrain_pair_dispatch,
                            ))
                        });
                        let router = match stream_pairing_admission {
                            Some(admission) => router.layer(Extension(admission)),
                            None => router,
                        };
                        let router = router.layer(Extension(work.clone()));
                        if let Some(Err(error)) = work.run(serve_connection(stream, router, basis, &builder)).await {
                            // warn, not debug: see the TLS/mux-failed warn above — same reasoning.
                            log::warn!("paired-device door stream failed: {error}");
                        }
                        if let Some(state) = pairing_state {
                            let remaining = state.active_streams.fetch_sub(1, Ordering::AcqRel) - 1;
                            if remaining == 0 && state.close_after_response.load(Ordering::Acquire) {
                                state.delay.delay(PAIRING_CARRIER_DRAIN_GRACE).await;
                                state.close();
                            }
                        }
                    });
                }
                changed = authorization.changed(), if authorization_watch_open => {
                    match changed {
                        Ok(()) => {
                            if cid.as_ref().is_some_and(|cid| {
                                close_for_revocation(authorization.borrow().as_read(), cid)
                            }) {
                                let _ = connection.close();
                                break;
                            }
                        }
                        Err(_) => {
                            // The authorization publisher is closed (the refresh task stopped
                            // or panicked). Disable this arm rather than closing or spinning:
                            // the handshake and request gate resolve the ledger directly.
                            authorization_watch_open = false;
                        }
                    }
                }
                changed = async {
                    match &mut pairing_close {
                        Some(receiver) => receiver.changed().await,
                        None => std::future::pending().await,
                    }
                } => {
                    if changed.is_ok() {
                        let _ = connection.close();
                    }
                    break;
                }
                _ = refusal_report.tick() => {
                    // The cumulative tally can be coalesced. Do not block
                    // revocation, new streams or the driver on the ledger lock.
                    counts.send_replace(connection.refusals());
                }
                _ = ping_check.tick() => {
                    if let Some(cid) = &cid {
                        let answered = connection.carrier_counts().pings_answered;
                        if answered > last_pings_answered
                            && accounting.as_ref().is_none_or(tokio::task::AbortHandle::is_finished)
                        {
                            while workers.try_join_next().is_some() {}
                            accounting = Some(presence(&config, workers, cid, false));
                            last_pings_answered = answered;
                        }
                    }
                }
            }
        }
        drop(counts);
        if disconnected {
            // Allow active readers one second to observe interrupted
            // bodies. The driver has already closed dispatch.
            lease.disconnect();
            let _ = tokio::time::timeout(Duration::from_secs(1), async {
                while workers.join_next().await.is_some() {}
            })
            .await;
        }
        lease.close();
        workers.shutdown().await;
    };
    let ((), (), mut reported) = tokio::join!(drive, serve, reporter);
    drop(scope.lease.take());
    let final_counts = connection.carrier_counts();
    #[cfg(all(test, feature = "full-tests"))]
    config.dual.closed.send_replace(Some(final_counts.close));
    report_carrier_close(cid.as_ref(), final_counts, None);
    report_carrier_refusals(&config, cid.as_ref(), connection.refusals(), &mut reported).await;
}

/// Record the streams this carrier has refused since the last report.
///
/// The door reads a running tally rather than being notified per refusal, so
/// this writes the **increase** and advances `reported`. Writing the total
/// would compound the count on every tick.
async fn report_carrier_refusals(
    config: &DoorConnectionConfig,
    cid: Option<&LinkedDeviceCid>,
    current: RefusalCounts,
    reported: &mut RefusalCounts,
) {
    if current == *reported {
        return;
    }
    let stream_limit = current.stream_limit.saturating_sub(reported.stream_limit);
    // warn, not debug: a refused stream reaches the client as a closed stream
    // with no status and reached this side as nothing at all until spl-rust
    // started counting. Production runs at the `warn` default.
    log::warn!(
        "paired-device carrier refused streams: stream_limit={} flow_control={} protocol={} internal={}",
        current.stream_limit,
        current.flow_control,
        current.protocol,
        current.internal
    );
    // A cert-less pairing carrier has no device row to attribute this to; the
    // log line above is the whole record for it.
    let Some(cid) = cid.filter(|_| stream_limit > 0) else {
        *reported = current;
        return;
    };
    // Hold target use from scheduling through the last disk operation,
    // even if the serving task is cancelled during whole-journal recovery.
    let Ok(target) = config.dual.target.begin() else {
        return;
    };
    let root = config.journal_root.clone();
    let fingerprint = cid.as_str().to_owned();
    #[cfg(all(test, feature = "full-tests"))]
    let reporting = config.dual.reporting.clone();
    match tokio::task::spawn_blocking(move || {
        let _target = target;
        #[cfg(all(test, feature = "full-tests"))]
        reporting.notify_one();
        AuthorizationLedger::new(&root).record_transport_refusal(
            &fingerprint,
            STREAM_LIMIT_REASON_CODE,
            stream_limit,
        )
    })
    .await
    {
        // Ok(false) means the device is no longer in the ledger.
        Ok(Ok(_)) => *reported = current,
        Err(_) => log::debug!("paired-device refusal record task failed"),
        // ⛔ Do not advance the baseline here. The next tick recomputes the
        // same delta and tries again; advancing past a failed write would drop
        // the count silently, which is the exact failure this record exists to
        // end. The warn above repeating is the intended cost -- a journal that
        // cannot write its own device ledger is worth seeing more than once.
        Ok(Err(error)) => log::debug!("paired-device refusal record failed: {error}"),
    }
}
