// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};

use serde_json::Map;
use solstone_core_callosum::{
    CallosumConnectionPhase, CallosumGapReason, CallosumReceiveEvent, CallosumSocketConnection,
};
use solstone_core_system::lifecycle::{
    HostedServiceParentRuntime, HostedServiceShutdownEvidence, ParentLossReason,
};
use thiserror::Error;
use tokio::time::{Duration, MissedTickBehavior};

use crate::dispatch::{Outbound, SenseDispatcher};

#[derive(Clone, Copy, Debug)]
pub struct SenseOptions {
    pub verbose: bool,
    pub debug: bool,
}

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum NativeServiceError {
    #[error("service runtime unavailable")]
    Runtime,
    #[error("hosted parent-loss coordination failed")]
    ParentLoss,
}
impl NativeServiceError {
    pub const fn class(self) -> &'static str {
        match self {
            Self::Runtime => "runtime",
            Self::ParentLoss => "parent-loss",
        }
    }
}

pub fn run_native_service(
    journal: PathBuf,
    options: SenseOptions,
) -> Result<(), NativeServiceError> {
    run_native_service_with_hosted_parent(
        journal,
        options,
        solstone_core_system::process::ChildLaunchContext::default(),
        None,
    )
}

/// Run Sense with an optional birth-admitted hosted parent lifetime.
///
/// `child_environment` is forwarded unchanged to
/// [`SenseDispatcher::new_with_hosted_parent`] — see that constructor's doc
/// comment for what it carries.
pub fn run_native_service_with_hosted_parent(
    journal: PathBuf,
    options: SenseOptions,
    child_environment: solstone_core_system::process::ChildLaunchContext,
    hosted_parent: Option<Arc<HostedServiceParentRuntime>>,
) -> Result<(), NativeServiceError> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("sense-service")
        .build()
        .map_err(|_| NativeServiceError::Runtime)?
        .block_on(run(journal, options, child_environment, hosted_parent))
}

async fn run(
    journal: PathBuf,
    options: SenseOptions,
    child_environment: solstone_core_system::process::ChildLaunchContext,
    hosted_parent: Option<Arc<HostedServiceParentRuntime>>,
) -> Result<(), NativeServiceError> {
    let connection =
        CallosumSocketConnection::new(journal.join("health/callosum.sock"), Map::new());
    let (outbound, receiver) = mpsc::channel::<Outbound>();
    let dispatcher = Arc::new(SenseDispatcher::new_with_hosted_parent(
        journal,
        options.verbose,
        options.debug,
        outbound,
        child_environment,
        hosted_parent.clone(),
    ));
    let outcome = run_until_with_shutdown_status(
        connection,
        dispatcher,
        receiver,
        shutdown_with_hosted_parent(hosted_parent.clone()),
    )
    .await;
    let parent_loss = outcome.shutdown.flatten();
    if let Some(parent) = hosted_parent {
        let mut reason = parent_loss;
        if reason.is_none() {
            reason = parent.await_parent_loss_or_retire_expected_request().await;
        }
        if reason.is_some() {
            // `connection.stop` is infallible and always runs before this point.
            // Worker joins are independently observed so a panic cannot claim a
            // completed service runner in parent-loss coordination.
            parent
                .finish_parent_loss(HostedServiceShutdownEvidence {
                    listener_stopped: true,
                    service_runner_stopped: outcome.service_runner_stopped,
                    // Sense has no separate health artifact to withdraw.
                    operational_artifacts_cleaned: true,
                })
                .map_err(|_| NativeServiceError::ParentLoss)?;
        }
    }
    Ok(())
}

/// Drives the service loop until the supplied shutdown future resolves.
///
/// The production signal path and socket integration tests share this exact
/// lifecycle so worker output is always drained after bounded termination.
pub async fn run_until<F, T>(
    connection: CallosumSocketConnection,
    dispatcher: Arc<SenseDispatcher>,
    receiver: mpsc::Receiver<Outbound>,
    shutdown: F,
) -> Option<T>
where
    F: Future<Output = T> + Send + 'static,
{
    run_until_with_shutdown_status(connection, dispatcher, receiver, shutdown)
        .await
        .shutdown
}

const BATCH_CONNECT_FLUSH_WAIT: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BatchBusState {
    Connecting,
    Connected,
    Offline,
    Disconnected,
}

fn apply_batch_bus_event(
    state: &mut BatchBusState,
    event: Option<CallosumReceiveEvent>,
    connection: &CallosumSocketConnection,
    receiver: &mpsc::Receiver<Outbound>,
    inbound_open: &mut bool,
) {
    match event {
        None => {
            *inbound_open = false;
            *state = BatchBusState::Offline;
            discard(receiver);
        }
        Some(CallosumReceiveEvent::Envelope { .. }) => {}
        Some(CallosumReceiveEvent::Continuity { phase, .. }) => match phase {
            CallosumConnectionPhase::Connected => {
                *state = BatchBusState::Connected;
                drain(connection, receiver);
            }
            CallosumConnectionPhase::Unavailable { .. }
            | CallosumConnectionPhase::Stopped { .. } => {
                *state = BatchBusState::Offline;
                discard(receiver);
            }
            CallosumConnectionPhase::Gapped {
                reason: CallosumGapReason::Disconnected,
                ..
            } => {
                *state = BatchBusState::Disconnected;
            }
            CallosumConnectionPhase::Gapped {
                reason:
                    CallosumGapReason::InboundSaturated | CallosumGapReason::MalformedFrameDropped,
                ..
            } => {}
            CallosumConnectionPhase::Connecting { .. } => {
                if *state != BatchBusState::Offline {
                    *state = BatchBusState::Connecting;
                }
            }
        },
    }
}

/// Drives a finite batch dispatcher until `shutdown` resolves.
///
/// Unlike the live Sense daemon loop (`run_until`), a finite batch connects to
/// Callosum solely to publish its own outbound events: it drains and discards
/// inbound traffic so the connection's continuity latch stays clear without
/// feeding concurrent live segments into the batch dispatcher, starts no
/// background archive poller, and runs no periodic status ticks.
pub(crate) async fn run_batch_until_checked<F, T>(
    mut connection: CallosumSocketConnection,
    dispatcher: Arc<SenseDispatcher>,
    receiver: mpsc::Receiver<Outbound>,
    shutdown: F,
) -> (Option<T>, bool)
where
    F: Future<Output = T> + Send + 'static,
{
    connection.start();
    let mut outbound_interval = tokio::time::interval(Duration::from_millis(10));
    outbound_interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut bus_state = BatchBusState::Connecting;
    let mut inbound_open = true;
    tokio::pin!(shutdown);
    let shutdown_outcome = loop {
        tokio::select! {
            _ = outbound_interval.tick() => match bus_state {
                BatchBusState::Connected => drain(&connection, &receiver),
                BatchBusState::Offline => discard(&receiver),
                BatchBusState::Connecting | BatchBusState::Disconnected => {}
            },
            outcome = &mut shutdown => break Some(outcome),
            event = connection.next_event(), if inbound_open => {
                apply_batch_bus_event(
                    &mut bus_state,
                    event,
                    &connection,
                    &receiver,
                    &mut inbound_open,
                );
            }
        }
    };
    let stopping_dispatcher = Arc::clone(&dispatcher);
    let workers_stopped = tokio::task::spawn_blocking(move || stopping_dispatcher.stop_and_wait())
        .await
        .unwrap_or(false);
    while let Some(event) = connection.try_next_event() {
        apply_batch_bus_event(
            &mut bus_state,
            Some(event),
            &connection,
            &receiver,
            &mut inbound_open,
        );
    }
    let mut remaining = Vec::new();
    while let Ok(event) = receiver.try_recv() {
        remaining.push(event);
    }
    if !remaining.is_empty() && bus_state == BatchBusState::Connecting && inbound_open {
        let _ = tokio::time::timeout(BATCH_CONNECT_FLUSH_WAIT, async {
            while bus_state == BatchBusState::Connecting && inbound_open {
                match connection.next_event().await {
                    None => {
                        inbound_open = false;
                        bus_state = BatchBusState::Offline;
                    }
                    Some(CallosumReceiveEvent::Envelope { .. }) => {}
                    Some(CallosumReceiveEvent::Continuity { phase, .. }) => match phase {
                        CallosumConnectionPhase::Connected => {
                            bus_state = BatchBusState::Connected;
                        }
                        CallosumConnectionPhase::Unavailable { .. }
                        | CallosumConnectionPhase::Stopped { .. } => {
                            bus_state = BatchBusState::Offline;
                        }
                        CallosumConnectionPhase::Gapped {
                            reason: CallosumGapReason::Disconnected,
                            ..
                        } => {
                            bus_state = BatchBusState::Disconnected;
                        }
                        CallosumConnectionPhase::Gapped {
                            reason:
                                CallosumGapReason::InboundSaturated
                                | CallosumGapReason::MalformedFrameDropped,
                            ..
                        }
                        | CallosumConnectionPhase::Connecting { .. } => {}
                    },
                }
            }
        })
        .await;
    }
    if bus_state == BatchBusState::Connected {
        for event in remaining {
            let _ = connection.emit(event.tract, event.event, event.fields);
        }
        drain(&connection, &receiver);
    }
    connection.stop().await;
    (shutdown_outcome, workers_stopped)
}

struct ServiceLoopOutcome<T> {
    shutdown: Option<T>,
    service_runner_stopped: bool,
}

async fn run_until_with_shutdown_status<F, T>(
    mut connection: CallosumSocketConnection,
    dispatcher: Arc<SenseDispatcher>,
    receiver: mpsc::Receiver<Outbound>,
    shutdown: F,
) -> ServiceLoopOutcome<T>
where
    F: Future<Output = T> + Send + 'static,
{
    connection.start();
    let (archive_stop, archive_worker) = crate::archive::start(Arc::clone(&dispatcher));
    let mut interval = tokio::time::interval(Duration::from_secs(5));
    let mut outbound_interval = tokio::time::interval(Duration::from_millis(10));
    interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
    outbound_interval.set_missed_tick_behavior(MissedTickBehavior::Skip);
    tokio::pin!(shutdown);
    let shutdown_outcome = loop {
        tokio::select! {
            _ = interval.tick() => dispatcher.status(),
            _ = outbound_interval.tick() => drain(&connection, &receiver),
            outcome = &mut shutdown => break Some(outcome),
            message = connection.next_message() => {
                if let Some(message) = message {
                    dispatcher.handle(&message);
                } else {
                    break None;
                }
            }
        }
    };
    let _ = archive_stop.send(());
    let stopping_dispatcher = Arc::clone(&dispatcher);
    let service_runner_stopped = tokio::task::spawn_blocking(move || {
        let workers_stopped = stopping_dispatcher.stop_and_wait();
        archive_worker.join().is_ok() && workers_stopped
    })
    .await
    .unwrap_or(false);
    drain(&connection, &receiver);
    connection.stop().await;
    ServiceLoopOutcome {
        shutdown: shutdown_outcome,
        service_runner_stopped,
    }
}

async fn shutdown_with_hosted_parent(
    hosted_parent: Option<Arc<HostedServiceParentRuntime>>,
) -> Option<ParentLossReason> {
    let Some(parent) = hosted_parent else {
        shutdown_signal().await;
        return None;
    };
    tokio::select! {
        _ = shutdown_signal() => None,
        _ = parent.await_retire_expected_request() => None,
        reason = parent.await_parent_loss() => Some(reason),
    }
}

fn drain(connection: &CallosumSocketConnection, receiver: &mpsc::Receiver<Outbound>) {
    while let Ok(event) = receiver.try_recv() {
        let _ = connection.emit(event.tract, event.event, event.fields);
    }
}

fn discard(receiver: &mpsc::Receiver<Outbound>) {
    while receiver.try_recv().is_ok() {}
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = signal.recv() => {} };
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use solstone_core_callosum::CallosumStoppedReason;

    fn sample_outbound(event: &'static str) -> Outbound {
        Outbound {
            tract: "observe",
            event,
            fields: Map::from_iter([("segment".into(), json!("120000_2"))]),
        }
    }

    #[test]
    fn batch_bus_state_machine_handles_offline_reconnect_saturation_and_close() {
        let connection = CallosumSocketConnection::new("unused", Map::new());
        let (tx, rx) = mpsc::channel();
        let mut state = BatchBusState::Connecting;
        let mut inbound_open = true;

        // Offline transition discards queued outbound events and ignores later Connecting retries.
        tx.send(sample_outbound("detected")).unwrap();
        apply_batch_bus_event(
            &mut state,
            Some(CallosumReceiveEvent::Continuity {
                generation: 0,
                epoch: 0,
                phase: CallosumConnectionPhase::Unavailable {
                    latest_attempt: 1,
                    failures_since_success: 1,
                },
            }),
            &connection,
            &rx,
            &mut inbound_open,
        );
        assert_eq!(state, BatchBusState::Offline);
        assert!(inbound_open);
        assert!(
            rx.try_recv().is_err(),
            "Unavailable must discard queued outbound"
        );

        apply_batch_bus_event(
            &mut state,
            Some(CallosumReceiveEvent::Continuity {
                generation: 0,
                epoch: 0,
                phase: CallosumConnectionPhase::Connecting { attempt: 2 },
            }),
            &connection,
            &rx,
            &mut inbound_open,
        );
        assert_eq!(
            state,
            BatchBusState::Offline,
            "Connecting retries must not re-enter buffering after Unavailable"
        );

        // Connected resumes flushing, InboundSaturated keeps Connected, Disconnected pauses it.
        apply_batch_bus_event(
            &mut state,
            Some(CallosumReceiveEvent::Continuity {
                generation: 1,
                epoch: 1,
                phase: CallosumConnectionPhase::Connected,
            }),
            &connection,
            &rx,
            &mut inbound_open,
        );
        assert_eq!(state, BatchBusState::Connected);

        apply_batch_bus_event(
            &mut state,
            Some(CallosumReceiveEvent::Continuity {
                generation: 1,
                epoch: 2,
                phase: CallosumConnectionPhase::Gapped {
                    reason: CallosumGapReason::InboundSaturated,
                    dropped_count: 1,
                },
            }),
            &connection,
            &rx,
            &mut inbound_open,
        );
        assert_eq!(state, BatchBusState::Connected);

        apply_batch_bus_event(
            &mut state,
            Some(CallosumReceiveEvent::Continuity {
                generation: 1,
                epoch: 3,
                phase: CallosumConnectionPhase::Gapped {
                    reason: CallosumGapReason::Disconnected,
                    dropped_count: 1,
                },
            }),
            &connection,
            &rx,
            &mut inbound_open,
        );
        assert_eq!(state, BatchBusState::Disconnected);

        // Stopped and closed inbound both move Offline, discard queued outbound, and stop polling on None.
        tx.send(sample_outbound("observed")).unwrap();
        apply_batch_bus_event(
            &mut state,
            Some(CallosumReceiveEvent::Continuity {
                generation: 1,
                epoch: 3,
                phase: CallosumConnectionPhase::Stopped {
                    reason: CallosumStoppedReason::RetrySourceClosed,
                },
            }),
            &connection,
            &rx,
            &mut inbound_open,
        );
        assert_eq!(state, BatchBusState::Offline);
        assert!(rx.try_recv().is_err());

        tx.send(sample_outbound("observed")).unwrap();
        apply_batch_bus_event(&mut state, None, &connection, &rx, &mut inbound_open);
        assert_eq!(state, BatchBusState::Offline);
        assert!(!inbound_open);
        assert!(rx.try_recv().is_err());
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn batch_loop_buffers_pre_connect_and_flushes_fast_shutdown() {
        use solstone_core_callosum::{CallosumRetrySource, CallosumSocketServer};
        use std::pin::Pin;
        use tokio::sync::Notify;

        struct GatedRetrySource {
            gate: Arc<Notify>,
            attempts: usize,
        }
        impl CallosumRetrySource for GatedRetrySource {
            fn next_attempt(&mut self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
                let gate = Arc::clone(&self.gate);
                self.attempts += 1;
                let allow = self.attempts == 1;
                Box::pin(async move {
                    if allow {
                        gate.notified().await;
                        true
                    } else {
                        false
                    }
                })
            }
        }

        // Case 1: outbound queued while initial connect is still gated survives
        // multiple outbound_interval ticks and flushes once Connected arrives.
        let root = tempfile::tempdir().expect("journal");
        let socket = root.path().join("health").join("callosum.sock");
        #[cfg(windows)]
        let _namespace =
            solstone_core_callosum::test_fixture::WindowsPipeNamespace::register(&socket);
        let server = CallosumSocketServer::bind(&socket).await.expect("server");
        let mut peer = CallosumSocketConnection::new(&socket, Map::new());
        peer.start();
        tokio::time::timeout(Duration::from_secs(5), async {
            while server.client_count() == 0 {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("peer must connect to Callosum server");

        let connect_gate = Arc::new(Notify::new());
        let connection = CallosumSocketConnection::with_retry_source(
            &socket,
            Map::new(),
            64,
            Box::new(GatedRetrySource {
                gate: Arc::clone(&connect_gate),
                attempts: 0,
            }),
        );
        let (outbound, receiver) = mpsc::channel();
        let dispatcher = Arc::new(SenseDispatcher::new(
            root.path().to_path_buf(),
            false,
            false,
            outbound.clone(),
        ));
        let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
        let loop_task = tokio::spawn(run_batch_until_checked(
            connection,
            dispatcher,
            receiver,
            async move {
                let _ = done_rx.await;
            },
        ));
        // Queue outbound before connect is allowed and let outbound_interval tick.
        outbound.send(sample_outbound("detected")).unwrap();
        tokio::time::sleep(Duration::from_millis(40)).await;
        connect_gate.notify_one();

        let received = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let message = peer.next_message().await.expect("peer");
                if message.tract == "observe" && message.event == "detected" {
                    break message;
                }
            }
        })
        .await
        .expect("pre-connect buffered event must flush upon Connected");
        assert_eq!(received.extra["segment"], "120000_2");

        let _ = done_tx.send(());
        let (_, joined) = loop_task.await.expect("batch loop");
        assert!(joined);

        // Case 2: fast shutdown resolves while initial connect is still pending;
        // bounded shutdown wait still flushes queued observe/observed to the peer.
        let fast_gate = Arc::new(Notify::new());
        let fast_connection = CallosumSocketConnection::with_retry_source(
            &socket,
            Map::new(),
            64,
            Box::new(GatedRetrySource {
                gate: Arc::clone(&fast_gate),
                attempts: 0,
            }),
        );
        let (fast_outbound, fast_receiver) = mpsc::channel();
        let fast_dispatcher = Arc::new(SenseDispatcher::new(
            root.path().to_path_buf(),
            false,
            false,
            fast_outbound.clone(),
        ));
        fast_outbound.send(sample_outbound("observed")).unwrap();
        let release = Arc::clone(&fast_gate);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(25)).await;
            release.notify_one();
        });
        let (_, fast_joined) =
            run_batch_until_checked(fast_connection, fast_dispatcher, fast_receiver, async {})
                .await;
        assert!(fast_joined);

        let observed = tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let message = peer.next_message().await.expect("peer");
                if message.tract == "observe" && message.event == "observed" {
                    break message;
                }
            }
        })
        .await
        .expect("fast-shutdown batch must flush queued observe/observed");
        assert_eq!(observed.extra["segment"], "120000_2");

        peer.stop().await;
        server.stop().await;
    }
}
