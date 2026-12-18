// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_journal_io::whole_journal_restore::TargetUse;
use solstone_core_sol_link::{
    device_migration::{
        ChoiceAccess, MigrationError, MigrationReasonCode as Code, RekeyAccess, RemovalCaller,
    },
    generations::carriers::{Drain, Work},
    ledger::ClientEntry,
};
use std::{path::Path, sync::Weak};

#[derive(Clone)]
pub(crate) struct RemovalContext(Source);
#[derive(Clone)]
enum Source {
    Owner(Weak<DoorLifecycle>),
    Linked(Arc<DoorConnectionConfig>, Work, AccessBasis),
    #[cfg(test)]
    Fixture,
}

struct Bound {
    service: Arc<linked::Service>,
    live: Arc<Registry>,
    target: TargetUse,
}

const OFF: MigrationError = MigrationError {
    reason: Code::MigrationStateUnavailable,
};

impl RemovalContext {
    pub(crate) fn owner(door: &Arc<DoorLifecycle>) -> Self {
        Self(Source::Owner(Arc::downgrade(door)))
    }

    #[cfg(test)]
    pub(crate) fn fixture() -> Self {
        Self(Source::Fixture)
    }

    pub(super) fn linked(
        config: &Arc<DoorConnectionConfig>,
        work: &Work,
        basis: &AccessBasis,
    ) -> Self {
        Self(Source::Linked(config.clone(), work.clone(), basis.clone()))
    }

    pub(crate) fn guarded(&self) -> bool {
        match &self.0 {
            Source::Owner(door) => door.upgrade().is_none_or(|d| {
                d.loopback_carriers.managed() || d.loopback_carriers.proofs().is_some()
            }),
            Source::Linked(config, ..) => {
                config.dual.proofs.is_some()
                    || config
                        .dual
                        .population
                        .upgrade()
                        .is_none_or(|p| p.proofs().is_some())
            }
            #[cfg(test)]
            Source::Fixture => false,
        }
    }

    fn population(&self) -> Result<Arc<recovery::Carriers>, MigrationError> {
        match &self.0 {
            Source::Owner(weak) => Ok(weak.upgrade().ok_or(OFF)?.loopback_carriers.clone()),
            Source::Linked(config, ..) => config.dual.population.upgrade().ok_or(OFF),
            #[cfg(test)]
            Source::Fixture => Err(OFF),
        }
    }

    fn bind(
        &self,
        journal: &Path,
        population: &recovery::Carriers,
    ) -> Result<TargetUse, MigrationError> {
        match &self.0 {
            #[cfg(test)]
            Source::Fixture => Err(OFF),
            Source::Owner(weak) => {
                let door = weak.upgrade().ok_or(OFF)?;
                let target = door.target_use.begin().map_err(|_| OFF)?;
                if door.journal_root() != journal
                    || (population.managed() && !door.is_bound())
                    || door.is_stopped()
                    || door.recovery_paused.load(Ordering::Acquire)
                {
                    return Err(OFF);
                }
                Ok(target)
            }
            Source::Linked(config, work, basis) => {
                let target = config.dual.target.begin().map_err(|_| OFF)?;
                if !work.live()
                    || config.journal_root != journal
                    || !matches!(basis, AccessBasis::LinkedDevice { .. })
                    || !config.dual.current(population)
                {
                    return Err(OFF);
                }
                Ok(target)
            }
        }
    }

    fn run(
        &self,
        bound: &Bound,
        journal: &Path,
        cid: &str,
        current_only: bool,
        check: impl FnOnce(&[ClientEntry]) -> Result<(), MigrationError>,
    ) -> (Result<bool, MigrationError>, Option<Drain>) {
        let (caller, keyed) = match &self.0 {
            Source::Owner(_) => (RemovalCaller::Local, false),
            Source::Linked(_, _, AccessBasis::LinkedDevice { cid, leaf_spki, .. }) => {
                (RemovalCaller::Linked(cid.as_str()), leaf_spki.is_empty())
            }
            _ => return (Err(OFF), None),
        };
        let active = || {
            !bound.service.stopped.load(Ordering::Acquire)
                && match &self.0 {
                    Source::Owner(weak) => weak.upgrade().is_some_and(|door| {
                        !door.is_stopped()
                            && (!door.loopback_carriers.managed() || door.is_bound())
                            && !door.recovery_paused.load(Ordering::Acquire)
                            && door
                                .loopback_carriers
                                .proofs()
                                .is_some_and(|s| Arc::ptr_eq(&s, &bound.service))
                            && Arc::ptr_eq(&door.loopback_carriers.live(), &bound.live)
                    }),
                    Source::Linked(_, work, _) => work.live(),
                    #[cfg(test)]
                    Source::Fixture => false,
                }
        };
        let access = ChoiceAccess {
            link: RekeyAccess {
                files: &bound.service.files,
                view: &bound.service.view,
                target: &bound.target,
                active: &active,
            },
            keyed,
            live: &bound.live,
            drain: Default::default(),
        };
        let result = access
            .revoke(journal, caller, cid, current_only, check)
            .and_then(|removal| {
                removal.finish(
                    |child, old, stored, resume| {
                        resume_transfer(journal, child, old, stored, resume)
                    },
                    |gone| cleanup(journal, gone, &|| true),
                )
            });
        (result, access.drain.into_inner())
    }

    pub(crate) async fn remove(
        context: Option<Extension<Self>>,
        journal: &Path,
        cid: &str,
        current_only: bool,
        locale: &str,
        check: impl FnOnce(&Path, &str, &str, &[ClientEntry]) -> Option<Response> + Send + 'static,
    ) -> Result<bool, Response> {
        let message =
            crate::window_catalog::text(locale, "journal.window.network.pair.removalunknown");
        let unavailable = move |error: MigrationError| {
            let status = axum::http::StatusCode::from_u16(error.status_code())
                .unwrap_or(axum::http::StatusCode::SERVICE_UNAVAILABLE);
            crate::network::refusal(error.reason_code(), &message, status)
        };
        let Some(Extension(context)) = context else {
            return Err(unavailable(OFF));
        };
        #[cfg(test)]
        if matches!(context.0, Source::Fixture) {
            // Match the synchronous uninstalled route, including its
            // request-thread error reporting. No population can attach here.
            return crate::paired_device::remove_paired_device(journal, cid)
                .map(|outcome| outcome.authorized_removed)
                .map_err(|error| crate::network::unpair_mutation_refusal(error, locale));
        }
        let journal = journal.to_path_buf();
        let cid = cid.to_owned();
        let locale = locale.to_owned();
        // Keep restore exclusion and finish local cleanup even when retirement
        // cancels this same request. Wait for writers off the runtime thread.
        let worker_error = unavailable.clone();
        let (result, drain, failure) = tokio::task::spawn_blocking(move || {
            let unavailable = worker_error;
            let uninstalled = || {
                crate::paired_device::remove_paired_device(&journal, &cid)
                    .map(|outcome| (Ok(outcome.authorized_removed), None, None))
                    .map_err(|error| {
                        Box::new(crate::network::unpair_mutation_refusal(error, &locale))
                    })
            };
            let population = context
                .population()
                .map_err(|error| Box::new(unavailable(error)))?;
            let _stability = population
                .installation
                .read()
                .map_err(|_| Box::new(unavailable(OFF)))?;
            let target = context
                .bind(&journal, &population)
                .map_err(|error| Box::new(unavailable(error)))?;
            let Some(service) = population.proofs() else {
                if population.managed() {
                    return Err(Box::new(unavailable(OFF)));
                }
                return uninstalled();
            };
            let bound = Bound {
                service,
                live: population.live(),
                target,
            };
            let mut failure = None;
            let (result, drain) = context.run(&bound, &journal, &cid, current_only, |rows| {
                failure = check(&journal, &cid, &locale, rows);
                if failure.is_some() { Err(OFF) } else { Ok(()) }
            });
            #[cfg(test)]
            if drain.is_some() {
                bound.service.draining.notify_one();
            }
            Ok((
                result,
                drain.map(|d| (d, bound.service.choice_drain_limit)),
                failure,
            ))
        })
        .await
        .map_err(|_| unavailable(OFF))?
        .map_err(|response| *response)?;
        if let Some((drain, drain_limit)) = drain
            && tokio::time::timeout(drain_limit, drain.wait())
                .await
                .is_err()
        {
            // Admission is already fenced. Preserve the mutation result,
            // including any cleanup error, when a prior writer is slow.
            log::warn!("device removal is still draining prior writes");
        }
        if let Some(response) = failure {
            return Err(response);
        }
        match result {
            Err(MigrationError {
                reason: Code::PairedDeviceNotFound,
            }) => Ok(false),
            result => result.map_err(unavailable),
        }
    }
}

fn cleanup(journal: &Path, gone: &str, current: &dyn Fn() -> bool) -> Result<(), MigrationError> {
    crate::paired_device::cleanup_revoked(journal, gone, current)
        .then_some(())
        .ok_or(OFF)
}

fn resume_transfer(
    journal: &Path,
    child: &str,
    old: &str,
    stored: &serde_json::Value,
    resume: &mut dyn FnMut(
        &mut solstone_core_sol_link::device_migration::ContinuityPublisher<'_>,
    ) -> Result<(), MigrationError>,
) -> Result<(), MigrationError> {
    use solstone_core_segment::{TakeoverPlan, with_takeover_stream_boundary};
    let plan: TakeoverPlan = serde_json::from_value(stored.clone()).map_err(|_| OFF)?;
    if plan.adopted_cid != child || plan.retired_cid != old {
        return Err(OFF);
    }
    with_takeover_stream_boundary(journal, child, old, |guard| {
        Ok(resume(&mut |value| {
            if value != stored {
                return Err(OFF);
            }
            guard.publish_checked(&plan).map_err(|_| OFF)
        }))
    })
    .map_err(|_| OFF)?
}

// Standalone recovery fixtures use the same callbacks as installed startup.
#[cfg(all(test, feature = "full-tests", unix))]
pub(super) fn reopen(
    files: solstone_core_sol_link::generations::HomeFiles,
    target: &TargetUse,
) -> Result<Arc<linked::Service>, MigrationError> {
    let view = recover(&files, target, &|| true, &mut "")?;
    Ok(service(files, view))
}

pub(super) fn recover(
    files: &solstone_core_sol_link::generations::HomeFiles,
    target: &TargetUse,
    current: &dyn Fn() -> bool,
    step: &mut &'static str,
) -> Result<solstone_core_sol_link::generations::publication::ProofView, MigrationError> {
    let root = target.root();
    let journal = root.canonical_path();
    solstone_core_sol_link::device_migration::recover_retirements(
        files,
        target,
        current,
        |child, old, stored, resume| resume_transfer(journal, child, old, stored, resume),
        |gone| cleanup(journal, gone, current),
        step,
    )
}

pub(super) fn service(
    files: solstone_core_sol_link::generations::HomeFiles,
    view: solstone_core_sol_link::generations::publication::ProofView,
) -> Arc<linked::Service> {
    Arc::new(linked::Service {
        direct: Default::default(),
        migration: Default::default(),
        files,
        view,
        stopped: Default::default(),
        #[cfg(test)]
        locking: Default::default(),
        #[cfg(test)]
        lose_registration: Default::default(),
        #[cfg(test)]
        interrupt_pair: Default::default(),
        #[cfg(test)]
        registered: Default::default(),
        #[cfg(test)]
        draining: Default::default(),
        choice_drain_limit: std::time::Duration::from_secs(10),
        #[cfg(test)]
        hold_legacy: Default::default(),
        #[cfg(test)]
        hold_move: Default::default(),
    })
}
