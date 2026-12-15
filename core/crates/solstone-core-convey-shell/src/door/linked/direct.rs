// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_sol_link::generations::publication::admission::pairing::Direct;
#[cfg(test)]
use spl_core::pairing::Secret;

struct Window {
    direct: Arc<Direct>,
    expiry: tokio::task::JoinHandle<()>,
}

impl Drop for Window {
    fn drop(&mut self) {
        self.expiry.abort();
        self.direct.close();
    }
}

// Across ordinary listener rebinds there is one claim for this service.
// Take this lock last. The pinned transport releases its own lock just
// before persistence, so closure must also wait for the journal decision.
#[derive(Default)]
pub(in crate::door) struct Windows {
    slot: Mutex<Option<Window>>,
    #[cfg(test)]
    pub(in crate::door) hold: Mutex<Option<(bool, Hold)>>,
    #[cfg(test)]
    pub(in crate::door) queued_issue: Mutex<Option<Hold>>,
    #[cfg(test)]
    pub(in crate::door) waiting: tokio::sync::Notify,
    #[cfg(test)]
    pub(in crate::door) abandoned: tokio::sync::Notify,
    #[cfg(test)]
    pub(in crate::door) expired: tokio::sync::Notify,
}

impl Windows {
    pub(in crate::door) fn close(&self) {
        #[cfg(test)]
        if self.busy() {
            self.waiting.notify_one();
        }
        self.slot.lock().unwrap_or_else(|e| e.into_inner()).take();
    }

    #[cfg(test)]
    pub(in crate::door) fn idle(&self) -> bool {
        self.slot.try_lock().is_ok_and(|held| held.is_none())
    }

    #[cfg(test)]
    pub(in crate::door) fn busy(&self) -> bool {
        matches!(
            self.slot.try_lock(),
            Err(std::sync::TryLockError::WouldBlock)
        )
    }

    fn current(&self) -> Option<Arc<Direct>> {
        Some(self.slot.lock().ok()?.as_ref()?.direct.clone())
    }

    fn decide<T>(
        &self,
        expected: &Arc<Direct>,
        step: Step,
        run: impl FnOnce() -> Option<T>,
    ) -> Option<T> {
        #[cfg(test)]
        let pause = |inside| {
            if let Some((_, (notify, release))) =
                self.hold.lock().ok()?.take_if(|(at, _)| *at == inside)
            {
                notify.send(()).ok()?;
                release.recv_timeout(Duration::from_secs(10)).ok()?;
            }
            Some(())
        };
        #[cfg(test)]
        match step {
            Step::Challenge => (),
            Step::Issue => {
                if let Some((notify, release)) = self.queued_issue.lock().ok()?.take() {
                    notify.send(()).ok()?;
                    release.recv_timeout(Duration::from_secs(10)).ok()?;
                }
            }
            Step::Commit => pause(false)?,
        }
        #[cfg(not(test))]
        let _ = step;
        let held = self.slot.lock().ok()?;
        Arc::ptr_eq(&held.as_ref()?.direct, expected).then_some(())?;
        #[cfg(test)]
        if matches!(step, Step::Commit) {
            pause(true)?;
        }
        run()
    }
}

impl Service {
    // Owner window creation remains disabled until pairing activation.
    #[cfg(test)]
    pub(in crate::door) fn open_direct(
        self: &Arc<Self>,
        id: [u8; 16],
        secret: Secret,
    ) -> Option<()> {
        let mut held = self.direct.slot.lock().ok()?;
        if self.stopped.load(Ordering::Acquire) {
            return None;
        }
        held.take();
        let direct = Arc::new(Direct::open(&self.view, id, secret));
        let deadline = direct.deadline();
        let service = Arc::downgrade(self);
        let expected = Arc::downgrade(&direct);
        let expiry = tokio::spawn(async move {
            tokio::time::sleep_until(deadline).await;
            let _ = tokio::task::spawn_blocking(move || {
                if let (Some(service), Some(expected)) = (service.upgrade(), expected.upgrade()) {
                    let mut held = service
                        .direct
                        .slot
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    if held
                        .as_ref()
                        .is_some_and(|w| Arc::ptr_eq(&w.direct, &expected))
                    {
                        held.take();
                        #[cfg(test)]
                        service.direct.expired.notify_one();
                    }
                }
            })
            .await;
        });
        *held = Some(Window { direct, expiry });
        Some(())
    }
}

enum Step {
    Challenge,
    Issue,
    Commit,
}

fn with_guard<T>(
    window: &Arc<Direct>,
    step: Step,
    config: &DoorConnectionConfig,
    active: &dyn Fn() -> bool,
    run: impl FnOnce(&Locked<'_>, &dyn Fn() -> bool) -> Option<T>,
) -> Option<T> {
    let population = config.dual.population.upgrade()?;
    let _installed = population.installation.read().ok()?;
    if !active() || !config.dual.current(&population) {
        return None;
    }
    let guard = Locked::acquire(config)?;
    let current = || active() && guard.current();
    guard.service.direct.decide(window, step, || {
        if !current() {
            return None;
        }
        run(&guard, &current)
    })
}

pub(in crate::door) async fn pair<S: AsyncRead + AsyncWrite + Unpin + Send + 'static>(
    config: Arc<DoorConnectionConfig>,
    slot: &Arc<preauth::Slot>,
    scope: &mut recovery::Scope,
    leg: spl_home::PairLeg<S>,
) -> Option<()> {
    let service = config.dual.proofs.clone()?;
    // The selector already required HELLO within the first-frame budget.
    // Keep the permit while the restricted exchange uses the window clock.
    let (window, claim) = blocking(scope, slot, move |active| {
        let window = service.direct.current()?;
        let claim = window.claim(leg)?;
        active().then_some((window, claim))
    })
    .await?;
    let end = window.deadline();
    let start = config.clone();
    let first = window.clone();
    let challenge = blocking_until(scope, slot, end, move |active| {
        with_guard(&first, Step::Challenge, &start, active, |guard, current| {
            guard
                .ledger
                .pair_challenge(&guard.service.view, claim, current)
                .ok()
        })
    })
    .await?;
    let requested = challenge.request().await.ok()?;
    let issue = config.clone();
    let issuing = window.clone();
    let offer = blocking_until(scope, slot, end, move |active| {
        with_guard(&issuing, Step::Issue, &issue, active, |guard, current| {
            guard
                .ledger
                .issue_pair(&guard.service.view, requested, current)
                .ok()
        })
    })
    .await?;
    let Ok(pending) = offer.verify().await else {
        #[cfg(test)]
        config.dual.proofs.as_ref()?.direct.abandoned.notify_one();
        return None;
    };
    let stored = blocking_until(scope, slot, end, move |active| {
        with_guard(&window, Step::Commit, &config, active, |guard, current| {
            guard
                .ledger
                .commit_pair(&guard.service.view, pending, current)
                .ok()
        })
    })
    .await?;
    stored.acknowledge().await.ok()
}
