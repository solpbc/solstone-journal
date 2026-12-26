// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use solstone_core_sol_link::generations::publication::admission::pairing::PairWindow as Direct;
use spl_core::pairing::Secret;

struct Window {
    id: [u8; 16],
    direct: Arc<Direct>,
    expiry: tokio::task::JoinHandle<()>,
    _closed: watch::Sender<()>,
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

    #[cfg(all(test, unix))]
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

    pub(super) fn close_if_current(&self, expected: &Arc<Direct>) {
        let mut held = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        if held
            .as_ref()
            .is_some_and(|w| Arc::ptr_eq(&w.direct, expected))
        {
            held.take();
            #[cfg(test)]
            self.expired.notify_one();
        }
    }

    pub(super) fn current(&self) -> Option<Arc<Direct>> {
        Some(self.slot.lock().ok()?.as_ref()?.direct.clone())
    }

    pub(super) fn inspect(&self, id: &str, close: bool) -> Option<(u64, Option<String>)> {
        let mut held = self.slot.lock().ok()?;
        let entry = held.as_ref()?;
        if format!("{:032x}", u128::from_be_bytes(entry.id)) != id {
            return None;
        }
        if close {
            held.take();
            return None;
        }
        let remaining = entry
            .direct
            .deadline()
            .saturating_duration_since(tokio::time::Instant::now());
        use solstone_core_sol_link::generations::publication::admission::pairing::WindowOutcome;
        let cid = match entry.direct.outcome() {
            Some(WindowOutcome::Uncertain) => return None,
            Some(WindowOutcome::Stored(cid)) => Some(text(cid).ok()?.as_str().to_owned()),
            None => None,
        };
        Some((remaining.as_secs(), cid))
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
    pub(in crate::door) fn open_direct(
        self: &Arc<Self>,
        id: [u8; 16],
        secret: Secret,
    ) -> Option<()> {
        self.install_window(id, Arc::new(Direct::open(&self.view, id, secret)))
            .map(|_| ())
    }

    pub(in crate::door) fn install_window(
        self: &Arc<Self>,
        id: [u8; 16],
        direct: Arc<Direct>,
    ) -> Option<watch::Receiver<()>> {
        let mut held = self.direct.slot.lock().ok()?;
        if self.stopped.load(Ordering::Acquire) {
            return None;
        }
        held.take();

        let deadline = direct.deadline();
        let service = Arc::downgrade(self);
        let expected = Arc::downgrade(&direct);
        let expiry = tokio::spawn(async move {
            tokio::time::sleep_until(deadline).await;
            let _ = tokio::task::spawn_blocking(move || {
                if let (Some(service), Some(expected)) = (service.upgrade(), expected.upgrade()) {
                    service.direct.close_if_current(&expected);
                }
            })
            .await;
        });
        let (tx, rx) = watch::channel(());
        *held = Some(Window {
            id,
            direct,
            expiry,
            _closed: tx,
        });
        Some(rx)
    }
}

#[derive(Clone, Copy)]
enum Step {
    Challenge,
    Issue,
    Commit,
}

impl Step {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Challenge => "challenge",
            Self::Issue => "issue",
            Self::Commit => "commit",
        }
    }
}

fn with_guard<T>(
    window: &Arc<Direct>,
    step: Step,
    hosted: Option<&hosted::Grant>,
    config: &DoorConnectionConfig,
    active: &dyn Fn() -> bool,
    run: impl FnOnce(&Locked<'_>, &dyn Fn() -> bool) -> Option<T>,
) -> Option<T> {
    let population = config.dual.population.upgrade()?;
    let _installed = population.installation.read().ok()?;
    if !active() || !config.dual.current(&population) {
        return None;
    }
    let carrier = if hosted.is_some() { "hosted" } else { "direct" };
    let Some(guard) = Locked::acquire(config) else {
        log::warn!(
            "spl2 pairing {carrier} {}: could not acquire journal lock",
            step.as_str()
        );
        return None;
    };
    guard.service.direct.decide(window, step, || {
        let authorized = |fresh: &dyn Fn() -> bool| {
            let current = || active() && guard.current() && fresh();
            current().then(|| run(&guard, &current))?
        };
        match hosted {
            Some(grant) => grant.decide(authorized),
            None => authorized(&|| true),
        }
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
    exchange(config, slot, scope, window, claim, None).await
}

pub(super) async fn exchange<S: AsyncRead + AsyncWrite + Unpin + Send + 'static>(
    config: Arc<DoorConnectionConfig>,
    slot: &Arc<preauth::Slot>,
    scope: &mut recovery::Scope,
    window: Arc<Direct>,
    claim: solstone_core_sol_link::generations::publication::admission::pairing::Claim<S>,
    hosted: Option<Arc<hosted::Grant>>,
) -> Option<()> {
    let carrier = if hosted.is_some() { "hosted" } else { "direct" };
    let end = window.deadline();
    let start = config.clone();
    let first = window.clone();
    let grant = hosted.clone();
    let challenge = blocking_until(scope, slot, end, move |active| {
        with_guard(
            &first,
            Step::Challenge,
            grant.as_deref(),
            &start,
            active,
            |guard, current| {
                guard
                    .ledger
                    .pair_challenge(&guard.service.view, claim, current)
                    .inspect_err(|denied| {
                        log::warn!("spl2 pairing {carrier} challenge refused: {denied:?}");
                    })
                    .ok()
            },
        )
    })
    .await?;
    if let Some(grant) = hosted.as_ref()
        && !grant.verify(scope).await
    {
        return None;
    }
    let requested = challenge.request().await.ok()?;
    let issue = config.clone();
    let issuing = window.clone();
    let grant = hosted.clone();
    let offer = blocking_until(scope, slot, end, move |active| {
        with_guard(
            &issuing,
            Step::Issue,
            grant.as_deref(),
            &issue,
            active,
            |guard, current| {
                guard
                    .ledger
                    .issue_pair(&guard.service.view, requested, current)
                    .inspect_err(|denied| {
                        log::warn!("spl2 pairing {carrier} issue refused: {denied:?}");
                    })
                    .ok()
            },
        )
    })
    .await?;
    let Ok(pending) = offer.verify().await else {
        #[cfg(test)]
        config.dual.proofs.as_ref()?.direct.abandoned.notify_one();
        return None;
    };
    let stored = blocking_until(scope, slot, end, move |active| {
        with_guard(
            &window,
            Step::Commit,
            hosted.as_deref(),
            &config,
            active,
            |guard, current| {
                guard
                    .ledger
                    .commit_pair(&guard.service.view, pending, current)
                    .inspect_err(|denied| {
                        log::warn!("spl2 pairing {carrier} commit refused: {denied:?}");
                    })
                    .ok()
            },
        )
    })
    .await?;
    stored.acknowledge().await.ok()
}
