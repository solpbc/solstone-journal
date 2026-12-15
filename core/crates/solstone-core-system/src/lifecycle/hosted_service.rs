// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Birth-admitted parent lifetime for one hosted Journal service.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use thiserror::Error;
use tokio::sync::Notify;
use tokio::time::Instant;

use super::{
    AdmissionIdentity, DeclaredParent, HostedServiceKind, ParentAdmissionFailure,
    ParentLossAdmissionError, ParentLossLedger, ParentLossPhase, ParentLossReason,
    ParentLossServiceWitnessDrop, ParentWatch, ParentWatchStatus, PlatformParentExitWatcher,
    acknowledge_parent_loss_admission, write_parent_loss_service_witness,
};
use crate::process::{
    HostedLaunchProvenance, InspectResult, ProcessInstance, ProcessInstanceSource,
    SystemProcessInstanceSource, terminate_descendants_exact,
};

const HOSTED_PARENT_ENV: &str = "SOL_SUPERVISOR_SPAWNED";
const PARENT_LOSS_DESCENDANT_TIMEOUT: Duration = Duration::from_secs(2);
const HOSTED_LAUNCH_ACKNOWLEDGEMENT_TIMEOUT: Duration = Duration::from_secs(3);
const RETIRE_EXPECTED_REQUEST_TIMEOUT: Duration = Duration::from_secs(3);
const RETIRE_EXPECTED_REQUEST_POLL_INTERVAL: Duration = Duration::from_millis(25);

/// The admitted hosted-service state. It is absent for ordinary, unhosted
/// command invocation so those commands keep their pre-existing lifecycle.
pub struct HostedServiceParentRuntime {
    journal: PathBuf,
    retire_expected_path: PathBuf,
    kind: HostedServiceKind,
    parent: ParentWatch,
    instance: ProcessInstance,
    uid: u32,
    admission: AdmissionIdentity,
    loss_signal: Arc<ParentLossSignal>,
}

/// Service-owned shutdown facts captured before its parent-loss witness is
/// published. The service, rather than the generic admission layer, owns
/// these observations because only it knows its listener and runner topology.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostedServiceShutdownEvidence {
    pub listener_stopped: bool,
    pub service_runner_stopped: bool,
    pub operational_artifacts_cleaned: bool,
}

impl HostedServiceParentRuntime {
    /// Derive exact generation provenance for one child launched by this
    /// already-admitted hosted service.
    pub fn child_launch_provenance(&self, launch_id: String) -> HostedLaunchProvenance {
        HostedLaunchProvenance {
            journal: self.journal.clone(),
            generation: self.admission.generation,
            launch_id,
            service: None,
            parent_launch_id: Some(self.admission.launch_id.clone()),
            acknowledgement_timeout: HOSTED_LAUNCH_ACKNOWLEDGEMENT_TIMEOUT,
        }
    }

    /// Wait until the armed platform watcher confirms (or fail-closed cannot
    /// verify) the admitted parent has gone away.
    pub async fn await_parent_loss(&self) -> ParentLossReason {
        loop {
            let notified = self.loss_signal.notify.notified();
            if let Some(reason) = *self
                .loss_signal
                .reason
                .lock()
                .expect("hosted parent-loss signal lock poisoned")
            {
                return reason;
            }
            notified.await;
        }
    }

    /// A hosted service may write its own shutdown witness during a requested
    /// graceful supervisor stop. The coordinator still authenticates the
    /// control drop with its private capability before it can publish
    /// `retired_expected`; this merely lets the service take its normal
    /// listener/runner cleanup path instead of being killed mid-cleanup.
    pub fn retire_expected_requested(&self) -> bool {
        self.retire_expected_path.is_file()
    }

    /// Resolve once the supervisor has asked this service to retire. A hosted
    /// service selects on this beside genuine parent loss and the host signal
    /// so a requested stop takes its normal cleanup path at once instead of
    /// running out the supervisor's termination grace.
    pub async fn await_retire_expected_request(&self) {
        while !self.retire_expected_requested() {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }

    /// Allow either genuine parent loss or the supervisor's authenticated
    /// retirement control a bounded window to arrive after a host-level
    /// signal stops this service. On systemd, `KillMode=control-group`
    /// delivers SIGTERM to the supervisor and its services concurrently, so
    /// an immediate filesystem check can race the supervisor's control drop.
    pub async fn await_parent_loss_or_retire_expected_request(&self) -> Option<ParentLossReason> {
        await_parent_loss_or_retire_expected_request(
            &self.retire_expected_path,
            Some(&self.loss_signal),
            RETIRE_EXPECTED_REQUEST_TIMEOUT,
        )
        .await
    }

    /// Stop every still-owned exact descendant after the caller has stopped
    /// its own listener and service runner, then write only this service's
    /// immutable witness. The coordinator owns all terminal adjudication.
    pub fn finish_parent_loss(
        &self,
        shutdown: HostedServiceShutdownEvidence,
    ) -> Result<(), HostedServiceParentLossError> {
        let descendants = terminate_descendants_exact(
            self.instance,
            self.uid,
            PARENT_LOSS_DESCENDANT_TIMEOUT,
            &SystemProcessInstanceSource,
            || {},
        );

        let (descendants_retired, descendant_failure) = match descendants {
            Ok(_) => (true, None),
            Err(failure) => (false, Some(failure)),
        };
        let witness = ParentLossServiceWitnessDrop {
            schema: 1,
            service: self.kind,
            parent: self.parent.instance(),
            identity: self.admission.clone(),
            listener_stopped: shutdown.listener_stopped,
            service_runner_stopped: shutdown.service_runner_stopped,
            operational_artifacts_cleaned: shutdown.operational_artifacts_cleaned,
            descendants_retired,
            shutdown_complete: shutdown.listener_stopped && shutdown.service_runner_stopped,
            descendant_failure,
        };
        write_parent_loss_service_witness(&self.journal, &witness)?;
        Ok(())
    }
}

fn retire_expected_path(ledger: &ParentLossLedger, generation: u64) -> PathBuf {
    ledger
        .generation_path(generation)
        .join("control/retire-expected.json")
}

async fn await_parent_loss_or_retire_expected_request(
    retire_expected_path: &Path,
    loss_signal: Option<&ParentLossSignal>,
    timeout: Duration,
) -> Option<ParentLossReason> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(reason) = loss_signal.and_then(ParentLossSignal::reason) {
            return Some(reason);
        }
        if retire_expected_path.is_file() {
            return Some(ParentLossReason::ExitedOrReused);
        }
        let now = Instant::now();
        if now >= deadline {
            return None;
        }
        tokio::time::sleep(RETIRE_EXPECTED_REQUEST_POLL_INTERVAL.min(deadline - now)).await;
    }
}

/// The typed reason hosted service admission refused to start service work.
#[derive(Debug, Error)]
pub enum HostedServiceAdmissionFailure {
    #[error("hosted service parent admission failed: {0:?}")]
    Parent(ParentAdmissionFailure),
    #[error("hosted service parent was lost before serving: {0:?}")]
    ParentLostBeforeServing(ParentLossReason),
    #[error("hosted service parent watch registration failed: {0}")]
    Watch(#[source] HostedServiceWatchError),
    #[error("hosted service could not verify its own process identity")]
    SelfUnverifiable,
    #[error("hosted service admission failed: {0}")]
    Admission(#[source] ParentLossAdmissionError),
    #[error("hosted service lifecycle state rejects admission")]
    LifecycleRejected,
}

/// Failure writing the service's own parent-loss evidence drop.
#[derive(Debug, Error)]
pub enum HostedServiceParentLossError {
    #[error("hosted service witness write failed: {0}")]
    Witness(#[from] ParentLossAdmissionError),
}

/// A failure installing the watcher that must make admission fail closed.
#[derive(Debug, Error)]
pub enum HostedServiceWatchError {
    #[error("hosted parent exit watcher failed: {0}")]
    Parent(#[from] super::ParentExitWatchError),
    #[error("could not start hosted parent watcher: {0}")]
    Thread(#[source] std::io::Error),
}

/// Admit and arm the hosted-parent contract. A missing or non-`"1"` marker
/// deliberately leaves the service unhosted.
pub fn admit_hosted_service_parent(
    journal: &Path,
    kind: HostedServiceKind,
) -> Result<Option<HostedServiceParentRuntime>, HostedServiceAdmissionFailure> {
    if std::env::var_os(HOSTED_PARENT_ENV).as_deref() != Some(OsStr::new("1")) {
        return Ok(None);
    }

    let declared =
        DeclaredParent::capture_current().map_err(HostedServiceAdmissionFailure::Parent)?;
    let source = SystemProcessInstanceSource;
    let parent =
        ParentWatch::admit(declared, &source).map_err(HostedServiceAdmissionFailure::Parent)?;
    let (instance, uid) = match source.inspect(std::process::id()) {
        InspectResult::Present { instance, uid, .. } => (instance, uid),
        InspectResult::Absent | InspectResult::Unverifiable => {
            return Err(HostedServiceAdmissionFailure::SelfUnverifiable);
        }
    };
    let admission = super::parent_loss_admission::parse_hosted_admission_environment(instance, uid)
        .map_err(HostedServiceAdmissionFailure::Admission)?;
    let ledger = ParentLossLedger::open(journal).map_err(|error| {
        HostedServiceAdmissionFailure::Admission(ParentLossAdmissionError::Ledger(error))
    })?;
    let active = ledger
        .active_generation()
        .map_err(|error| {
            HostedServiceAdmissionFailure::Admission(ParentLossAdmissionError::Ledger(error))
        })?
        .ok_or(HostedServiceAdmissionFailure::LifecycleRejected)?;
    if active.generation != admission.generation
        || active.supervisor != parent.instance()
        || active.phase != ParentLossPhase::Admitting
        || active.coordinator.is_none()
    {
        return Err(HostedServiceAdmissionFailure::LifecycleRejected);
    }
    acknowledge_parent_loss_admission(journal, admission.clone())
        .map_err(HostedServiceAdmissionFailure::Admission)?;
    // Re-read after acknowledging: a closer that sealed the pointer between
    // the check above and this acknowledgement must find this service
    // refusing, not serving (`require_generation_still_admitting`).
    super::parent_loss_admission::require_generation_still_admitting(journal, admission.generation)
        .map_err(|_| HostedServiceAdmissionFailure::LifecycleRejected)?;

    let watcher = PlatformParentExitWatcher::arm(parent.instance())
        .map_err(|error| HostedServiceAdmissionFailure::Watch(error.into()))?;
    if let ParentWatchStatus::Lost(reason) = parent.check(&source) {
        return Err(HostedServiceAdmissionFailure::ParentLostBeforeServing(
            reason,
        ));
    }
    let loss_signal = Arc::new(ParentLossSignal::default());
    let watcher_signal = Arc::clone(&loss_signal);
    thread::Builder::new()
        .name("hosted-parent-watch".to_owned())
        .spawn(move || watcher_signal.publish(watcher.wait_for_loss(parent)))
        .map_err(HostedServiceWatchError::Thread)
        .map_err(HostedServiceAdmissionFailure::Watch)?;

    let retire_expected_path = retire_expected_path(&ledger, admission.generation);

    Ok(Some(HostedServiceParentRuntime {
        journal: journal.to_path_buf(),
        retire_expected_path,
        kind,
        parent,
        instance,
        uid,
        admission,
        loss_signal,
    }))
}

#[derive(Default)]
struct ParentLossSignal {
    reason: Mutex<Option<ParentLossReason>>,
    notify: Notify,
}

impl ParentLossSignal {
    fn reason(&self) -> Option<ParentLossReason> {
        *self
            .reason
            .lock()
            .expect("hosted parent-loss signal lock poisoned")
    }

    fn publish(&self, reason: ParentLossReason) {
        *self
            .reason
            .lock()
            .expect("hosted parent-loss signal lock poisoned") = Some(reason);
        self.notify.notify_waiters();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::{ExecutionState, InstanceCensus, ProcessBirth};

    struct FakeParentSource {
        parent: ProcessInstance,
        self_instance: ProcessInstance,
    }

    impl ProcessInstanceSource for FakeParentSource {
        fn inspect(&self, pid: u32) -> InspectResult {
            if pid == std::process::id() {
                InspectResult::Present {
                    instance: self.self_instance,
                    ppid: Some(self.parent.pid),
                    pgid: None,
                    uid: 1000,
                    execution: ExecutionState::Running,
                }
            } else if pid == self.parent.pid {
                InspectResult::Present {
                    instance: self.parent,
                    ppid: Some(1),
                    pgid: None,
                    uid: 1000,
                    execution: ExecutionState::Running,
                }
            } else {
                InspectResult::Absent
            }
        }

        fn census(&self) -> InstanceCensus {
            InstanceCensus::Incomplete(Vec::new())
        }
    }

    fn runtime_for_test(journal: &Path, generation: u64) -> HostedServiceParentRuntime {
        let ledger = ParentLossLedger::open(journal).expect("parent-loss ledger");
        let parent_instance = ProcessInstance {
            pid: 4242,
            birth: ProcessBirth::linux(77, 1, 100),
        };
        let self_instance = ProcessInstance {
            pid: std::process::id(),
            birth: ProcessBirth::linux(88, 1, 100),
        };
        let source = FakeParentSource {
            parent: parent_instance,
            self_instance,
        };
        let parent = ParentWatch::admit(DeclaredParent::from_instance(parent_instance), &source)
            .expect("admit fake parent");
        HostedServiceParentRuntime {
            journal: journal.to_path_buf(),
            retire_expected_path: retire_expected_path(&ledger, generation),
            kind: HostedServiceKind::Convey,
            parent,
            instance: self_instance,
            uid: 1000,
            admission: AdmissionIdentity {
                generation,
                launch_id: "test-launch".to_owned(),
                instance: self_instance,
                uid: 1000,
                parent_launch_id: None,
            },
            loss_signal: Arc::new(ParentLossSignal::default()),
        }
    }

    #[tokio::test]
    async fn delayed_retire_expected_request_is_observed() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        let generation = 7;
        let ledger = ParentLossLedger::open(journal.path()).expect("parent-loss ledger");
        let control = retire_expected_path(&ledger, generation);
        std::fs::create_dir_all(control.parent().expect("control parent"))
            .expect("create control directory");
        let writer = control.clone();
        let write = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            std::fs::write(writer, b"{}\n").expect("write delayed control");
        });

        assert_eq!(
            await_parent_loss_or_retire_expected_request(&control, None, Duration::from_secs(1),)
                .await,
            Some(ParentLossReason::ExitedOrReused)
        );
        write.await.expect("delayed control task");
    }

    #[tokio::test]
    async fn absent_retire_expected_request_times_out() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        let ledger = ParentLossLedger::open(journal.path()).expect("parent-loss ledger");
        let control = retire_expected_path(&ledger, 7);

        assert_eq!(
            await_parent_loss_or_retire_expected_request(&control, None, Duration::from_millis(5),)
                .await,
            None
        );
    }

    #[tokio::test]
    async fn parent_loss_is_observed_while_retirement_control_is_absent() {
        let journal = tempfile::TempDir::new().expect("temporary journal");
        let ledger = ParentLossLedger::open(journal.path()).expect("parent-loss ledger");
        let control = retire_expected_path(&ledger, 7);
        let signal = Arc::new(ParentLossSignal::default());
        let publisher = Arc::clone(&signal);
        let publish = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            publisher.publish(ParentLossReason::Unverifiable);
        });

        assert_eq!(
            await_parent_loss_or_retire_expected_request(
                &control,
                Some(&signal),
                Duration::from_secs(1),
            )
            .await,
            Some(ParentLossReason::Unverifiable)
        );
        publish.await.expect("parent-loss publication task");
    }

    #[tokio::test]
    async fn retire_expected_poll_uses_admitted_canonical_path_without_reopening_journal_alias() {
        let dir = tempfile::TempDir::new().expect("tempdir");
        let canonical = dir.path().join("canonical-journal");
        let decoy = dir.path().join("decoy-journal");
        let alias = dir.path().join("journal-alias");
        std::fs::create_dir_all(&canonical).expect("canonical dir");
        std::fs::create_dir_all(&decoy).expect("decoy dir");
        std::os::unix::fs::symlink(&canonical, &alias).expect("initial symlink");

        let generation = 11;
        let runtime = runtime_for_test(&alias, generation);
        assert!(!runtime.retire_expected_requested());

        // Retarget the symlink alias to a decoy journal containing the control file.
        // Because the runtime checks the canonical path resolved at admission, it
        // must ignore the decoy instead of reopening `self.journal`.
        let decoy_control = ParentLossLedger::open(&decoy)
            .expect("decoy ledger")
            .generation_path(generation)
            .join("control/retire-expected.json");
        std::fs::create_dir_all(decoy_control.parent().expect("decoy control parent"))
            .expect("decoy control dir");
        std::fs::write(&decoy_control, b"{}\n").expect("write decoy control");
        std::fs::remove_file(&alias).expect("remove initial symlink");
        std::os::unix::fs::symlink(&decoy, &alias).expect("retarget symlink to decoy");
        assert!(
            !runtime.retire_expected_requested(),
            "retire_expected_requested must not reopen the retargeted journal alias"
        );

        // Remove the symlink alias altogether (so reopening `alias` fails with ENOENT)
        // and write the control file inside the admitted canonical journal.
        std::fs::remove_file(&alias).expect("remove decoy symlink");
        let canonical_control = ParentLossLedger::open(&canonical)
            .expect("canonical ledger")
            .generation_path(generation)
            .join("control/retire-expected.json");
        std::fs::create_dir_all(
            canonical_control
                .parent()
                .expect("canonical control parent"),
        )
        .expect("canonical control dir");
        std::fs::write(&canonical_control, b"{}\n").expect("write canonical control");

        assert!(
            runtime.retire_expected_requested(),
            "retire_expected_requested must observe control under the admitted canonical path"
        );
        assert_eq!(
            runtime.await_parent_loss_or_retire_expected_request().await,
            Some(ParentLossReason::ExitedOrReused),
        );
    }
}
