// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Production process composition for the journal-local MCP endpoint.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use solstone_core_journal_config::{
    McpEndpointCapability, mcp_endpoint_capability, read_journal_config,
};
use solstone_core_system::lifecycle::{
    HostedServiceParentRuntime, HostedServiceShutdownEvidence, ParentLossReason,
};
use tokio::sync::{oneshot, watch};
use tokio::task::JoinSet;

use crate::{bootstrap_mcp_endpoint_owner_identity, mcp_endpoint_server_config};

/// Class-only failures from starting or operating the hosted MCP endpoint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum McpServiceError {
    /// The dedicated service runtime could not start.
    Runtime,
    /// The capability-enabled owner identity could not be opened.
    Bootstrap,
    /// The account-authorized TLS tunnel could not be established.
    Tunnel,
    /// Retained error class for listener startup failure (the hosted endpoint uses an in-process channel).
    Bind,
    /// The listener ended unexpectedly.
    Listener,
    /// The bridge forwarder ended unexpectedly.
    Forwarder,
    /// The ACME renewal loop ended with a certificate lifecycle error.
    Renewal,
    /// A hosted parent-loss witness could not be published.
    ParentLoss,
}

impl McpServiceError {
    /// Return the safe class for process output.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::Runtime => "runtime",
            Self::Bootstrap => "bootstrap",
            Self::Tunnel => "tunnel",
            Self::Bind => "bind",
            Self::Listener => "listener",
            Self::Forwarder => "forwarder",
            Self::Renewal => "renewal",
            Self::ParentLoss => "parent-loss",
        }
    }
}

impl fmt::Display for McpServiceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.class())
    }
}

impl std::error::Error for McpServiceError {}

/// Run the existing endpoint topology on an embedding app's Tokio runtime.
///
/// The app owns shutdown; no process-wide signal handlers are installed. A true
/// shutdown value or a closed channel stops the listener, bridge and renewal
/// tasks and waits for their normal cleanup before returning.
///
/// # Errors
///
/// Returns the same startup and operation failures as the native service.
pub async fn run_embedded_service(
    journal_root: PathBuf,
    mut shutdown: watch::Receiver<bool>,
) -> Result<(), McpServiceError> {
    if shutdown_requested(&shutdown) || shutdown.has_changed().is_err() {
        return Ok(());
    }
    let (stop, receiver) = watch::channel(false);
    let topology = run_endpoint_topology(journal_root, stop.clone(), receiver);
    tokio::pin!(topology);
    loop {
        tokio::select! {
            result = &mut topology => return result,
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow_and_update() {
                    stop.send_replace(true);
                    return topology.await;
                }
            }
        }
    }
}

/// Run the production MCP service with optional supervisor parent tracking.
///
/// # Errors
///
/// Returns a class-only error when an enabled service cannot bootstrap, start,
/// or keep its listener, bridge forwarder, and certificate renewal running.
pub fn run_native_service_with_hosted_parent(
    journal_root: PathBuf,
    hosted_parent: Option<Arc<HostedServiceParentRuntime>>,
) -> Result<(), McpServiceError> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("mcp-service")
        .build()
        .map_err(|_| McpServiceError::Runtime)?;
    let result = runtime.block_on(run_native_service_async(journal_root, hosted_parent));
    runtime.shutdown_timeout(Duration::from_secs(2));
    result
}

async fn run_native_service_async(
    journal_root: PathBuf,
    hosted_parent: Option<Arc<HostedServiceParentRuntime>>,
) -> Result<(), McpServiceError> {
    let (shutdown_send, shutdown_receive) = watch::channel(false);
    let signal_task = tokio::spawn(wait_for_shutdown_signal(shutdown_send.clone()));
    let (parent_loss_send, mut parent_loss_receive) = oneshot::channel();
    let parent_task = hosted_parent.as_ref().map(|parent| {
        tokio::spawn(wait_for_hosted_parent(
            Arc::clone(parent),
            shutdown_send.clone(),
            parent_loss_send,
        ))
    });

    let result = run_endpoint_topology(journal_root, shutdown_send.clone(), shutdown_receive).await;
    let service_stopped = result.is_ok();
    signal_task.abort();
    let _ = signal_task.await;
    if let Some(parent_task) = parent_task {
        parent_task.abort();
        let _ = parent_task.await;
    }
    if let Some(parent) = hosted_parent {
        // As spl and cortex do: a host signal can arrive before the
        // supervisor's retirement request, so wait for either briefly.
        let mut reason = parent_loss_receive.try_recv().ok();
        if reason.is_none() {
            reason = parent.await_parent_loss_or_retire_expected_request().await;
        }
        if reason.is_some() {
            parent
                .finish_parent_loss(HostedServiceShutdownEvidence {
                    listener_stopped: service_stopped,
                    service_runner_stopped: service_stopped,
                    operational_artifacts_cleaned: true,
                })
                .map_err(|_| McpServiceError::ParentLoss)?;
        }
    }
    result
}

async fn run_endpoint_topology(
    journal_root: PathBuf,
    shutdown_send: watch::Sender<bool>,
    mut shutdown_receive: watch::Receiver<bool>,
) -> Result<(), McpServiceError> {
    let _ = crate::agent_state::ensure_tile_permission_migrated(&journal_root, false);
    while !capability_enabled(&journal_root) {
        tokio::select! {
            changed = shutdown_receive.changed() => {
                if changed.is_err() || *shutdown_receive.borrow_and_update() {
                    return Ok(());
                }
            }
            () = tokio::time::sleep(std::time::Duration::from_secs(1)) => {}
        }
    }
    crate::owner_state::write_mcp_owner_state(
        &journal_root,
        "turning_on",
        None,
        ("in_progress", "waiting", "waiting"),
        None,
    );
    let Some(owner) = bootstrap_mcp_endpoint_owner_identity(&journal_root).map_err(|_| {
        crate::owner_state::write_mcp_owner_state(
            &journal_root,
            "failed",
            None,
            ("failed", "waiting", "waiting"),
            Some(crate::owner_state::OwnerDetail::BootstrapFailed),
        );
        McpServiceError::Bootstrap
    })?
    else {
        return Ok(());
    };

    let Some(tunnel) = acquire_tunnel(&journal_root, &shutdown_receive, || {
        let mut attempt_shutdown = shutdown_receive.clone();
        let owner = &owner;
        async move {
            owner
                .connect_mcp_endpoint_tunnel(&mut attempt_shutdown)
                .await
        }
    })
    .await?
    else {
        return Ok(());
    };
    let (tls, forwarder_session) = tunnel.into_service_parts();
    let tls = Arc::new(tls);
    let cert_changes = tls.subscribe_ordinary_certificate();
    let endpoint_address = tls.authorized_hostname().to_owned();
    crate::owner_state::write_mcp_owner_state(
        &journal_root,
        if tls.ordinary_certificate_is_active() {
            "on"
        } else {
            "turning_on"
        },
        Some(&endpoint_address),
        if tls.ordinary_certificate_is_active() {
            ("done", "done", "in_progress")
        } else {
            ("done", "in_progress", "waiting")
        },
        None,
    );
    let tls_config = mcp_endpoint_server_config(&tls);
    let resource_origin = format!("https://{}", tls.authorized_hostname());
    let (listener, connector) = crate::bridge_forwarder::in_process_channel();

    let mut tasks = JoinSet::new();
    let capability_root = journal_root.clone();
    let capability_shutdown = shutdown_send.clone();
    let mut capability_parent_shutdown = shutdown_receive.clone();
    tasks.spawn(async move {
        loop {
            tokio::select! {
                changed = capability_parent_shutdown.changed() => {
                    if changed.is_err() || *capability_parent_shutdown.borrow_and_update() {
                        return Ok(());
                    }
                }
                () = tokio::time::sleep(std::time::Duration::from_secs(1)) => {
                    if !capability_enabled(&capability_root) {
                        capability_shutdown.send_replace(true);
                        return Ok(());
                    }
                }
            }
        }
    });
    let state_root = journal_root.clone();
    let state_tls = Arc::clone(&tls);
    let state_address = endpoint_address.clone();
    let state_shutdown = shutdown_receive.clone();
    tasks.spawn(run_owner_state_writer(
        state_root,
        state_tls,
        state_address,
        cert_changes,
        state_shutdown,
    ));
    let listener_shutdown = shutdown_receive.clone();
    let listener_root = Arc::new(journal_root);
    let server_root = Arc::clone(&listener_root);
    let renewal_root = Arc::clone(&listener_root);
    let oauth = Arc::new(crate::oauth::OAuthRuntime::new(
        listener_root.as_path(),
        resource_origin,
    ));
    tasks.spawn(async move {
        crate::server::serve_in_process(listener, tls_config, server_root, oauth, listener_shutdown)
            .await
            .map_err(|_| McpServiceError::Listener)
    });
    let mut forwarder_shutdown = shutdown_receive.clone();
    let forwarder_tls = Arc::clone(&tls);
    let forwarder_owner = owner.renewal_owner();
    tasks.spawn(async move {
        crate::bridge_forwarder::run_bound_session(
            forwarder_owner,
            forwarder_tls,
            forwarder_session,
            connector,
            &mut forwarder_shutdown,
        )
        .await
        .map_err(|_| McpServiceError::Forwarder)
    });
    let renewal_tls = Arc::clone(&tls);
    let mut renewal_shutdown = shutdown_receive.clone();
    tasks.spawn(async move {
        renewal_tls
            .run_acme_renewal_with_owner_state(renewal_root.as_path(), &mut renewal_shutdown)
            .await
            .map_err(|_| McpServiceError::Renewal)
    });

    let result = tokio::select! {
        changed = shutdown_receive.changed() => {
            let _ = changed;
            Ok(())
        }
        joined = tasks.join_next() => match joined {
            Some(Ok(Ok(()))) if shutdown_requested(&shutdown_receive) => Ok(()),
            Some(Ok(Ok(()))) => Err(McpServiceError::Listener),
            Some(Ok(Err(error))) => Err(error),
            Some(Err(_)) | None => Err(McpServiceError::Listener),
        },
    };
    if matches!(result, Err(McpServiceError::Forwarder))
        && capability_enabled(listener_root.as_path())
    {
        crate::owner_state::write_mcp_owner_state(
            listener_root.as_path(),
            "offline",
            Some(&endpoint_address),
            ("done", "done", "waiting"),
            Some(crate::owner_state::OwnerDetail::Offline),
        );
    }
    shutdown_send.send_replace(true);
    while tasks.join_next().await.is_some() {}
    result
}

/// Wait for the first account-authorized tunnel.
///
/// `Ok(None)` means the service was asked to stop, or the capability was turned
/// off, while waiting. A refusal is held for
/// `first_connect_on_carrier_error`'s delay instead of ending the process, so
/// the supervisor does not restart it every few seconds.
///
/// A missing subscription is different: the owner is often paying at that
/// moment. From the first such answer the service asks every few seconds for an
/// hour, then at the ordinary delay, and an attempt that fails on the way does
/// not end it.
async fn acquire_tunnel<T, F, Fut>(
    journal_root: &Path,
    shutdown: &watch::Receiver<bool>,
    mut connect: F,
) -> Result<Option<T>, McpServiceError>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, crate::bridge_carrier::McpBridgeCarrierError>>,
{
    // A local, so each service process gets its own hour.
    let mut subscription_wait_since: Option<tokio::time::Instant> = None;
    loop {
        match connect().await {
            Ok(tunnel) => return Ok(Some(tunnel)),
            Err(_) if shutdown_requested(shutdown) => return Ok(None),
            Err(ref error) => match first_connect_while_waiting(error, subscription_wait_since) {
                FirstConnectAction::StayAlive(hold, mut delay) => {
                    if hold == crate::bridge_carrier::RegistrationHold::NeedsSubscription {
                        let since =
                            *subscription_wait_since.get_or_insert_with(tokio::time::Instant::now);
                        if since.elapsed() < crate::bridge_carrier::SUBSCRIPTION_PENDING_WINDOW {
                            delay = crate::bridge_carrier::SUBSCRIPTION_PENDING_DELAY;
                        }
                    }
                    let next_attempt = jiff::Timestamp::now()
                        + jiff::SignedDuration::try_from(delay)
                            .unwrap_or(jiff::SignedDuration::from_secs(300));
                    crate::owner_state::write_mcp_hold_state(
                        journal_root,
                        hold,
                        None,
                        ("waiting", "waiting", "waiting"),
                        next_attempt,
                    );
                    let carried = crate::sme_account_replace::pending_request(
                        journal_root,
                        jiff::Timestamp::now(),
                    );
                    let mut sleep = std::pin::pin!(tokio::time::sleep(delay));
                    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(1));
                    loop {
                        tokio::select! {
                            _ = &mut sleep => break,
                            _ = ticker.tick() => {
                                if shutdown_requested(shutdown) || !capability_enabled(journal_root) {
                                    return Ok(None);
                                }
                                // The owner asked to bring the address back: ask now
                                // rather than at the end of the hold.
                                if hold == crate::bridge_carrier::RegistrationHold::AccountChanged
                                    && crate::sme_account_replace::new_click(journal_root, carried)
                                {
                                    break;
                                }
                            }
                        }
                    }
                    if shutdown_requested(shutdown) || !capability_enabled(journal_root) {
                        return Ok(None);
                    }
                }
                FirstConnectAction::ExitTunnel => {
                    crate::owner_state::write_mcp_owner_state(
                        journal_root,
                        "offline",
                        None,
                        ("failed", "waiting", "waiting"),
                        Some(crate::owner_state::OwnerDetail::ServicesUnavailable),
                    );
                    return Err(McpServiceError::Tunnel);
                }
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum FirstConnectAction {
    StayAlive(crate::bridge_carrier::RegistrationHold, std::time::Duration),
    ExitTunnel,
}

/// `first_connect_on_carrier_error`, except that once the service is waiting on
/// a subscription an attempt that could not get through is one more wait, not
/// the end of the service.
fn first_connect_while_waiting(
    error: &crate::bridge_carrier::McpBridgeCarrierError,
    subscription_wait_since: Option<tokio::time::Instant>,
) -> FirstConnectAction {
    use crate::bridge_carrier::{McpBridgeCarrierError as Failure, RegistrationHold};
    let did_not_get_through = matches!(
        error,
        Failure::Account | Failure::Deadline | Failure::Connect | Failure::Tls | Failure::Io
    );
    if subscription_wait_since.is_some() && did_not_get_through {
        return FirstConnectAction::StayAlive(
            RegistrationHold::NeedsSubscription,
            crate::bridge_carrier::REGISTRATION_HOLD_DELAY,
        );
    }
    first_connect_on_carrier_error(error)
}

pub(crate) fn first_connect_on_carrier_error(
    error: &crate::bridge_carrier::McpBridgeCarrierError,
) -> FirstConnectAction {
    if let Some((hold, delay)) = crate::bridge_carrier::registration_hold(error) {
        FirstConnectAction::StayAlive(hold, delay)
    } else {
        FirstConnectAction::ExitTunnel
    }
}

async fn run_owner_state_writer(
    state_root: PathBuf,
    state_tls: Arc<crate::tls::McpEndpointTlsService>,
    state_address: String,
    mut cert_changes: watch::Receiver<u64>,
    mut state_shutdown: watch::Receiver<bool>,
) -> Result<(), McpServiceError> {
    loop {
        tokio::select! {
            changed = state_shutdown.changed() => {
                if changed.is_err() || *state_shutdown.borrow_and_update() {
                    return Ok(());
                }
            }
            changed = cert_changes.changed() => {
                if changed.is_err() {
                    return Ok(());
                }
                let _ = *cert_changes.borrow_and_update();
            }
            () = tokio::time::sleep(std::time::Duration::from_secs(3)) => {}
        }
        let active = state_tls.ordinary_certificate_is_active();
        let current_state = crate::owner_state::read_mcp_owner_state(&state_root);
        if keeps_stored_state(current_state.as_ref(), active, jiff::Timestamp::now()) {
            continue;
        }
        crate::owner_state::write_mcp_owner_state(
            &state_root,
            if active { "on" } else { "turning_on" },
            Some(&state_address),
            if active {
                ("done", "done", "done")
            } else {
                ("done", "in_progress", "waiting")
            },
            if active {
                None
            } else {
                Some(crate::owner_state::OwnerDetail::Retrying)
            },
        );
    }
}

/// A subscription hold outlives its `next_attempt_at` by the longest a retry can
/// take (ten seconds for the account request, ten for the bridge) plus one state
/// writer tick, so the writer does not report the address as open while that
/// retry is still in flight.
const SUBSCRIPTION_RETRY_GRACE_SECONDS: i64 = 30;

/// Whether the periodic state writer must leave the stored state alone.
fn keeps_stored_state(
    state: Option<&crate::owner_state::McpOwnerState>,
    certificate_active: bool,
    now: jiff::Timestamp,
) -> bool {
    let Some(state) = state else {
        return false;
    };
    let Some(next_attempt_at) = state.next_attempt_at else {
        return false;
    };
    if matches!(
        state.status.as_str(),
        "needs_subscription"
            | "not_accepted"
            | "update_required"
            | "account_changed"
            | "address_not_ready"
            | "address_refused"
    ) {
        return next_attempt_at + jiff::SignedDuration::from_secs(SUBSCRIPTION_RETRY_GRACE_SECONDS)
            > now;
    }
    state.certificate_leg == "not_this_week" && next_attempt_at > now && !certificate_active
}

fn capability_enabled(journal_root: &Path) -> bool {
    matches!(
        read_journal_config(journal_root)
            .ok()
            .and_then(|read| mcp_endpoint_capability(&read).ok()),
        Some(McpEndpointCapability::Enabled)
    )
}

fn shutdown_requested(shutdown: &watch::Receiver<bool>) -> bool {
    *shutdown.borrow()
}

async fn wait_for_hosted_parent(
    parent: Arc<HostedServiceParentRuntime>,
    shutdown: watch::Sender<bool>,
    parent_loss: oneshot::Sender<ParentLossReason>,
) {
    // A requested retirement is the supervisor's ordinary stop. Selecting on
    // it beside genuine parent loss lets this door take its normal cleanup
    // path at once; waiting on loss alone ran out the supervisor's
    // termination grace on every Windows service stop. The
    // exit path reads the request itself, so only genuine loss is sent.
    tokio::select! {
        reason = parent.await_parent_loss() => {
            let _ = parent_loss.send(reason);
        }
        () = parent.await_retire_expected_request() => {}
    }
    let _ = shutdown.send(true);
}

async fn wait_for_shutdown_signal(shutdown: watch::Sender<bool>) {
    crate::signals::termination_requested().await;
    let _ = shutdown.send(true);
}

#[cfg(all(test, feature = "full-tests"))]
mod embedded_tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn embedded_idle_service_stops_on_request_or_owner_loss() {
        for close_sender in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let (stop, receiver) = watch::channel(false);
            let task = tokio::spawn(run_embedded_service(root.path().to_path_buf(), receiver));
            tokio::task::yield_now().await;
            assert!(!task.is_finished());
            stop.send_replace(false);
            tokio::task::yield_now().await;
            assert!(!task.is_finished());
            if close_sender {
                drop(stop);
            } else {
                stop.send_replace(true);
            }
            tokio::time::timeout(std::time::Duration::from_secs(2), task)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
            assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        }
    }

    #[tokio::test]
    async fn embedded_service_does_not_start_after_shutdown() {
        for close_sender in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let (stop, receiver) = watch::channel(!close_sender);
            if close_sender {
                drop(stop);
            }
            run_embedded_service(root.path().to_path_buf(), receiver)
                .await
                .unwrap();
            assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        }
    }
}

#[cfg(all(test, not(feature = "full-tests")))]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use tokio::sync::watch;
    use tokio::task::JoinHandle;

    use super::{
        FirstConnectAction, McpServiceError, acquire_tunnel, capability_enabled,
        first_connect_on_carrier_error, keeps_stored_state, run_owner_state_writer,
    };
    use crate::bridge_carrier::{McpBridgeCarrierError, RegistrationHold};
    use crate::owner_state::read_mcp_owner_state;

    fn enabled_journal() -> tempfile::TempDir {
        let journal = tempfile::tempdir().expect("fixture journal");
        fs::create_dir_all(journal.path().join("config")).expect("config directory");
        fs::create_dir_all(journal.path().join("mcp-endpoint")).expect("state directory");
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"mcp_endpoint":{"enabled":true}}"#,
        )
        .expect("enabled config");
        journal
    }

    fn spawn_first_connect(
        root: PathBuf,
        shutdown: watch::Receiver<bool>,
        attempts: Arc<AtomicUsize>,
        first_failure: McpBridgeCarrierError,
    ) -> JoinHandle<Result<Option<()>, McpServiceError>> {
        tokio::spawn(async move {
            acquire_tunnel(&root, &shutdown, || {
                let attempt = attempts.fetch_add(1, Ordering::SeqCst);
                async move {
                    if attempt == 0 {
                        Err(first_failure)
                    } else {
                        Ok(())
                    }
                }
            })
            .await
        })
    }

    async fn settle() {
        for _ in 0..8 {
            tokio::task::yield_now().await;
        }
    }

    async fn assert_a_hold_waits_five_minutes(failure: McpBridgeCarrierError, status: &str) {
        let journal = enabled_journal();
        let (_keep, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let task = spawn_first_connect(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            failure,
        );
        settle().await;
        assert_eq!(attempts.load(Ordering::SeqCst), 1);

        let state = read_mcp_owner_state(journal.path()).expect("owner state");
        assert_eq!(state.status, status);
        let wait = state.next_attempt_at.expect("next attempt") - jiff::Timestamp::now();
        assert!((295..=300).contains(&wait.as_secs()), "{wait:?}");
        assert!(
            !state
                .detail
                .unwrap_or_default()
                .contains("could not reach services.solstone.app")
        );

        tokio::time::advance(Duration::from_secs(299)).await;
        settle().await;
        assert_eq!(
            attempts.load(Ordering::SeqCst),
            1,
            "a second attempt inside five minutes"
        );
        assert!(!task.is_finished());

        tokio::time::advance(Duration::from_secs(2)).await;
        settle().await;
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        assert_eq!(task.await.expect("task"), Ok(Some(())));
    }

    /// Each attempt takes the next failure from `script`; past its end the
    /// last one repeats. `None` is a success.
    fn spawn_scripted(
        root: PathBuf,
        shutdown: watch::Receiver<bool>,
        attempts: Arc<AtomicUsize>,
        script: Vec<Option<McpBridgeCarrierError>>,
    ) -> JoinHandle<Result<Option<()>, McpServiceError>> {
        tokio::spawn(async move {
            acquire_tunnel(&root, &shutdown, || {
                let attempt = attempts.fetch_add(1, Ordering::SeqCst);
                let outcome = script[attempt.min(script.len() - 1)];
                async move { outcome.map_or(Ok(()), Err) }
            })
            .await
        })
    }

    fn seconds_to_next_attempt(root: &std::path::Path) -> i64 {
        let state = read_mcp_owner_state(root).expect("owner state");
        (state.next_attempt_at.expect("next attempt") - jiff::Timestamp::now()).as_secs()
    }

    #[tokio::test(start_paused = true)]
    async fn a_missing_subscription_is_asked_about_every_few_seconds_for_an_hour() {
        let journal = enabled_journal();
        let (_keep, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let task = spawn_scripted(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            vec![Some(McpBridgeCarrierError::NeedsSubscription)],
        );
        settle().await;
        assert!(seconds_to_next_attempt(journal.path()) <= 5);
        let state = read_mcp_owner_state(journal.path()).expect("owner state");
        assert_eq!(state.status, "needs_subscription");

        tokio::time::sleep(Duration::from_millis(3_600_500)).await;
        let within_the_hour = attempts.load(Ordering::SeqCst);
        assert!(
            (700..=721).contains(&within_the_hour),
            "{within_the_hour} attempts in the first hour"
        );
        assert!((294..=300).contains(&seconds_to_next_attempt(journal.path())));

        tokio::time::sleep(Duration::from_secs(298)).await;
        assert_eq!(attempts.load(Ordering::SeqCst), within_the_hour);
        tokio::time::sleep(Duration::from_secs(3)).await;
        assert_eq!(attempts.load(Ordering::SeqCst), within_the_hour + 1);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn a_subscription_that_arrives_is_picked_up_within_seconds() {
        let journal = enabled_journal();
        let (_keep, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let task = spawn_scripted(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            vec![Some(McpBridgeCarrierError::NeedsSubscription), None],
        );
        let connected = tokio::time::timeout(Duration::from_secs(10), task)
            .await
            .expect("asked again within ten seconds");
        assert_eq!(connected.expect("task"), Ok(Some(())));
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_attempt_while_waiting_on_a_subscription_does_not_end_the_service() {
        let journal = enabled_journal();
        let (_keep, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let mut script = vec![Some(McpBridgeCarrierError::NeedsSubscription)];
        script.extend(
            [
                McpBridgeCarrierError::Account,
                McpBridgeCarrierError::Deadline,
                McpBridgeCarrierError::Connect,
                McpBridgeCarrierError::Tls,
                McpBridgeCarrierError::Io,
            ]
            .map(Some),
        );
        script.push(None);
        let task = spawn_scripted(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            script,
        );
        tokio::time::sleep(Duration::from_millis(25_500)).await;
        assert_eq!(attempts.load(Ordering::SeqCst), 6);
        let state = read_mcp_owner_state(journal.path()).expect("owner state");
        assert_eq!(state.status, "needs_subscription");

        tokio::time::sleep(Duration::from_secs(10)).await;
        assert_eq!(task.await.expect("task"), Ok(Some(())));
    }

    #[tokio::test(start_paused = true)]
    async fn a_local_fault_while_waiting_on_a_subscription_still_ends_the_service() {
        for fault in [McpBridgeCarrierError::State, McpBridgeCarrierError::Pop] {
            let journal = enabled_journal();
            let (_keep, shutdown) = watch::channel(false);
            let task = spawn_scripted(
                journal.path().to_path_buf(),
                shutdown,
                Arc::new(AtomicUsize::new(0)),
                vec![Some(McpBridgeCarrierError::NeedsSubscription), Some(fault)],
            );
            let ended = tokio::time::timeout(Duration::from_secs(10), task)
                .await
                .expect("ends at the second attempt");
            assert_eq!(
                ended.expect("task"),
                Err(McpServiceError::Tunnel),
                "{fault:?}"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_request_the_service_did_not_accept_waits_five_minutes_before_the_next_attempt() {
        assert_a_hold_waits_five_minutes(McpBridgeCarrierError::NotAccepted, "not_accepted").await;
    }

    #[tokio::test(start_paused = true)]
    async fn the_owners_click_on_a_changed_account_asks_again_at_once_and_nothing_else_does() {
        let journal = enabled_journal();
        let (_keep, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let task = spawn_first_connect(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            McpBridgeCarrierError::AccountChanged,
        );
        settle().await;
        assert_eq!(
            read_mcp_owner_state(journal.path())
                .expect("owner state")
                .status,
            "account_changed"
        );
        tokio::time::advance(Duration::from_secs(60)).await;
        settle().await;
        assert_eq!(
            attempts.load(Ordering::SeqCst),
            1,
            "no click, no new attempt"
        );

        crate::sme_account_replace::record_request(journal.path(), jiff::Timestamp::now())
            .expect("click records");
        tokio::time::advance(Duration::from_secs(2)).await;
        settle().await;
        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        assert_eq!(task.await.expect("task"), Ok(Some(())));
    }

    #[tokio::test(start_paused = true)]
    async fn a_click_does_not_cut_short_any_other_hold() {
        let journal = enabled_journal();
        let (_keep, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let task = spawn_first_connect(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            McpBridgeCarrierError::NotAccepted,
        );
        settle().await;
        crate::sme_account_replace::record_request(journal.path(), jiff::Timestamp::now())
            .expect("click records");
        tokio::time::advance(Duration::from_secs(60)).await;
        settle().await;
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
        task.abort();
    }

    #[tokio::test(start_paused = true)]
    async fn any_other_first_connect_failure_still_ends_the_service_at_once() {
        for error in [
            McpBridgeCarrierError::Account,
            McpBridgeCarrierError::Deadline,
            McpBridgeCarrierError::Connect,
            McpBridgeCarrierError::Tls,
            McpBridgeCarrierError::Io,
            McpBridgeCarrierError::Pop,
            McpBridgeCarrierError::State,
        ] {
            let journal = enabled_journal();
            let (_keep, shutdown) = watch::channel(false);
            let attempts = Arc::new(AtomicUsize::new(0));
            let counter = Arc::clone(&attempts);
            let result = acquire_tunnel(journal.path(), &shutdown, || {
                counter.fetch_add(1, Ordering::SeqCst);
                async move { Err::<(), _>(error) }
            })
            .await;
            assert_eq!(result, Err(McpServiceError::Tunnel), "{error}");
            assert_eq!(attempts.load(Ordering::SeqCst), 1, "{error}");
            let state = read_mcp_owner_state(journal.path()).expect("owner state");
            assert_eq!(state.status, "offline", "{error}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn turning_the_capability_off_ends_the_subscription_wait() {
        let journal = enabled_journal();
        let (_keep, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let task = spawn_first_connect(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            McpBridgeCarrierError::NeedsSubscription,
        );
        settle().await;
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"mcp_endpoint":{"enabled":false}}"#,
        )
        .expect("disabled config");
        tokio::time::advance(Duration::from_secs(2)).await;
        settle().await;
        assert!(task.is_finished());
        assert_eq!(task.await.expect("task"), Ok(None));
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_state_writer_leaves_a_subscription_hold_alone_while_its_retry_can_still_answer() {
        let journal = enabled_journal();
        let next = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(300);
        crate::owner_state::write_mcp_hold_state(
            journal.path(),
            RegistrationHold::NeedsSubscription,
            Some("aaaqeaye.solstone.me"),
            ("done", "done", "waiting"),
            next,
        );
        let state = read_mcp_owner_state(journal.path()).expect("owner state");
        let at = |seconds: i64| next + jiff::SignedDuration::from_secs(seconds);
        assert!(
            keeps_stored_state(Some(&state), true, at(-1)),
            "hold running"
        );
        assert!(
            keeps_stored_state(Some(&state), true, at(10)),
            "retry in flight"
        );
        assert!(
            keeps_stored_state(Some(&state), true, at(29)),
            "retry still bounded"
        );
        assert!(
            !keeps_stored_state(Some(&state), true, at(31)),
            "a retry that ended without rewriting the state means the subscription is active"
        );
        assert!(!keeps_stored_state(None, true, at(0)));
    }

    #[test]
    fn the_state_writer_leaves_each_certificate_account_hold_alone_until_it_ends() {
        for hold in [
            RegistrationHold::UpdateRequired,
            RegistrationHold::AccountChanged,
            RegistrationHold::AddressNotReady,
            RegistrationHold::AddressRefused,
        ] {
            let journal = enabled_journal();
            let next = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(60);
            crate::owner_state::write_mcp_hold_state(
                journal.path(),
                hold,
                None,
                ("waiting", "waiting", "waiting"),
                next,
            );
            let state = read_mcp_owner_state(journal.path()).expect("owner state");
            let at = |seconds: i64| next + jiff::SignedDuration::from_secs(seconds);
            assert!(keeps_stored_state(Some(&state), true, at(-1)), "{hold:?}");
            assert!(!keeps_stored_state(Some(&state), true, at(31)), "{hold:?}");
        }
    }

    #[test]
    fn the_state_writer_leaves_a_not_accepted_hold_alone_for_the_same_window() {
        let journal = enabled_journal();
        let next = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(300);
        crate::owner_state::write_mcp_hold_state(
            journal.path(),
            RegistrationHold::NotAccepted,
            None,
            ("waiting", "waiting", "waiting"),
            next,
        );
        let state = read_mcp_owner_state(journal.path()).expect("owner state");
        let at = |seconds: i64| next + jiff::SignedDuration::from_secs(seconds);
        assert!(keeps_stored_state(Some(&state), true, at(-1)));
        assert!(keeps_stored_state(Some(&state), true, at(29)));
        assert!(!keeps_stored_state(Some(&state), true, at(31)));
    }

    #[test]
    fn the_certificate_allowance_hold_keeps_its_original_rules() {
        let journal = enabled_journal();
        let next = jiff::Timestamp::now() + jiff::SignedDuration::from_secs(300);
        crate::owner_state::write_mcp_rate_limit_state(
            journal.path(),
            "aaaqeaye.solstone.me",
            next,
        );
        let state = read_mcp_owner_state(journal.path()).expect("owner state");
        let now = next - jiff::SignedDuration::from_secs(10);
        assert!(
            keeps_stored_state(Some(&state), false, now),
            "held while no certificate is active"
        );
        assert!(
            !keeps_stored_state(Some(&state), true, now),
            "an active certificate ends the hold"
        );
        assert!(
            !keeps_stored_state(
                Some(&state),
                false,
                next + jiff::SignedDuration::from_secs(1)
            ),
            "no grace after the allowance window: the subscription grace does not apply here"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_shutdown_request_ends_the_subscription_wait() {
        let journal = enabled_journal();
        let (send, shutdown) = watch::channel(false);
        let attempts = Arc::new(AtomicUsize::new(0));
        let task = spawn_first_connect(
            journal.path().to_path_buf(),
            shutdown,
            Arc::clone(&attempts),
            McpBridgeCarrierError::NeedsSubscription,
        );
        settle().await;
        send.send_replace(true);
        tokio::time::advance(Duration::from_secs(2)).await;
        settle().await;
        assert!(task.is_finished());
        assert_eq!(task.await.expect("task"), Ok(None));
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn capability_recheck_fails_closed_before_network_or_listener_work() {
        let journal = tempfile::tempdir().expect("fixture journal");
        assert!(!capability_enabled(journal.path()));
        fs::create_dir_all(journal.path().join("config")).expect("fixture config directory");
        fs::write(journal.path().join("config/journal.json"), "not json")
            .expect("fixture malformed config");
        assert!(!capability_enabled(journal.path()));
    }

    #[test]
    fn first_connect_error_classification() {
        assert_eq!(
            first_connect_on_carrier_error(&McpBridgeCarrierError::NeedsSubscription),
            FirstConnectAction::StayAlive(
                RegistrationHold::NeedsSubscription,
                Duration::from_secs(300)
            )
        );
        assert_eq!(
            first_connect_on_carrier_error(&McpBridgeCarrierError::NotAccepted),
            FirstConnectAction::StayAlive(RegistrationHold::NotAccepted, Duration::from_secs(300))
        );
        for other_error in [
            McpBridgeCarrierError::Account,
            McpBridgeCarrierError::Cancelled,
            McpBridgeCarrierError::Deadline,
            McpBridgeCarrierError::Connect,
            McpBridgeCarrierError::Tls,
            McpBridgeCarrierError::Io,
            McpBridgeCarrierError::Pop,
            McpBridgeCarrierError::State,
        ] {
            assert_eq!(
                first_connect_on_carrier_error(&other_error),
                FirstConnectAction::ExitTunnel
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn owner_state_flips_to_on_immediately_when_certificate_activates() {
        let journal = enabled_journal();
        let journal_root = Arc::new(
            solstone_core_journal_io::journal_root::JournalRoot::open(journal.path())
                .expect("journal root"),
        );
        let hostname = "aaaqeaye.solstone.me";
        let tls = Arc::new(
            crate::tls::McpEndpointTlsService::for_authorized_hostname(
                journal_root,
                hostname.to_owned(),
                solstone_core_journal_config::McpEndpointCertificateEnvironment::Staging,
                false,
            )
            .expect("tls service"),
        );
        let cert_changes = tls.subscribe_ordinary_certificate();
        crate::owner_state::write_mcp_owner_state(
            journal.path(),
            "turning_on",
            Some(hostname),
            ("done", "in_progress", "waiting"),
            None,
        );
        let (shutdown_tx, shutdown_rx) = watch::channel(false);
        let writer = tokio::spawn(run_owner_state_writer(
            journal.path().to_path_buf(),
            Arc::clone(&tls),
            hostname.to_owned(),
            cert_changes,
            shutdown_rx,
        ));
        settle().await;
        assert_eq!(
            read_mcp_owner_state(journal.path())
                .expect("turning_on state")
                .status,
            "turning_on"
        );

        let now = time::OffsetDateTime::now_utc().unix_timestamp();
        let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).expect("key");
        let mut params = rcgen::CertificateParams::new(vec![hostname.to_owned()]).expect("params");
        params.use_authority_key_identifier_extension = true;
        params.not_before =
            time::OffsetDateTime::from_unix_timestamp(now - 60).expect("not_before");
        params.not_after =
            time::OffsetDateTime::from_unix_timestamp(now + 3600).expect("not_after");
        let cert = params.self_signed(&key).expect("self signed");
        tls.install_ordinary_certificate(
            vec![cert.der().to_vec()],
            key.serialize_der(),
            now - 60,
            now + 3600,
        )
        .expect("install certificate");

        // No 3-second clock advance: certificate activation wakes the writer immediately.
        settle().await;
        let state = read_mcp_owner_state(journal.path()).expect("on state");
        assert_eq!(state.status, "on");
        assert_eq!(state.address_leg, "done");
        assert_eq!(state.certificate_leg, "done");
        assert_eq!(state.relay_leg, "done");
        assert!(state.detail.is_none());

        shutdown_tx.send_replace(true);
        assert_eq!(writer.await.expect("writer join"), Ok(()));
    }
}
