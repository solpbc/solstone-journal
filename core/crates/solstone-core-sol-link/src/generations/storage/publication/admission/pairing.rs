// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One direct window, one committed signing identity and one restricted leg.
//! Only the application decoder participates in network I/O. The caller
//! drops the admission guard before driving each async phase.

use super::*;
use crate::generations::AdmissionLedger;
use crate::pairing_identity::CeremonyPairingIdentity;
use spl_core::pairing::{Secret as WindowSecret, Version};
use spl_home::{Claimed, Issuance, JournalSigner, PairLeg, VerifiedCommit, Window};
use std::sync::{Mutex, Weak};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::Instant,
};

pub(in crate::generations::storage::publication) mod persist;
mod wire;
pub use persist::Stored;

type Service = Weak<Mutex<Option<Generations>>>;

/// Created for the listener's installed proof view. Only direct claims.
pub struct Direct {
    service: Service,
    window: Window,
}
impl Direct {
    pub fn open(view: &ProofView, window: Id, secret: WindowSecret) -> Self {
        Self {
            service: Arc::downgrade(&view.rows),
            window: Window::open(Version::Direct, window, secret),
        }
    }
    pub fn deadline(&self) -> Instant {
        self.window.deadline()
    }
    pub fn close(&self) {
        self.window.close();
    }
    pub async fn expire(&self) {
        self.window.expire().await;
    }
    pub fn claim<S>(&self, leg: PairLeg<S>) -> Option<Claim<S>> {
        Some(Claim {
            leg: self.window.direct(leg)?,
            service: self.service.clone(),
            deadline: self.deadline(),
        })
    }
}

pub struct Claim<S> {
    leg: Claimed<S>,
    service: Service,
    deadline: Instant,
}

struct Binding {
    service: Service,
    deadline: Instant,
    id: Id,
    ca: Vec<u8>,
}
impl Binding {
    fn live(&self, view: &ProofView, active: &dyn Fn() -> bool) -> bool {
        self.service.ptr_eq(&Arc::downgrade(&view.rows))
            && active()
            && Instant::now() < self.deadline
    }
}

pub struct Challenge<S> {
    leg: Claimed<S>,
    signer: JournalSigner,
    binding: Binding,
}
pub struct Requested<S> {
    leg: Issuance<S>,
    input: wire::Request,
    binding: Binding,
}
pub struct Offer<S> {
    request: Requested<S>,
    leaf: Vec<u8>,
    ticket: Issued,
}

/// The raw acknowledgement capability cannot leave this module.
pub struct Pending<S> {
    verified: VerifiedCommit<S>,
    ticket: Issued,
    binding: Binding,
    label: String,
    hints: CeremonyPairingIdentity,
}

impl<S: AsyncRead + AsyncWrite + Unpin> Challenge<S> {
    pub async fn request(self) -> Result<Requested<S>> {
        let Self {
            leg,
            signer,
            binding,
        } = self;
        let exchange = leg
            .begin(&signer, binding.id, &binding.ca, &[])
            .await
            .map_err(|_| BAD)?;
        drop(signer);
        let (input, leg) = exchange.request(wire::issuance).await.map_err(|_| BAD)?;
        Ok(Requested {
            leg,
            input,
            binding,
        })
    }
}
impl<S: AsyncRead + AsyncWrite + Unpin> Offer<S> {
    pub async fn verify(self) -> Result<Pending<S>> {
        let Requested {
            leg,
            input,
            binding,
        } = self.request;
        let reply = wire::reply(&self.leaf);
        let commit = leg
            .issued(self.ticket.jid, &input.csr, &self.leaf, &reply)
            .await
            .map_err(|_| BAD)?;
        let verified = commit.request(wire::commit).await.map_err(|_| BAD)?;
        Ok(Pending {
            verified,
            ticket: self.ticket,
            binding,
            label: input.label,
            hints: input.hints,
        })
    }
}

impl AdmissionLedger<'_> {
    pub fn pair_challenge<S>(
        &self,
        view: &ProofView,
        claim: Claim<S>,
        active: &dyn Fn() -> bool,
    ) -> Result<Challenge<S>> {
        let Claim {
            leg,
            service,
            deadline,
        } = claim;
        let (files, identity) = self.move_context()?;
        let mut id = [0; 16];
        SystemRandom::new().fill(&mut id).map_err(|_| BAD)?;
        let binding = Binding {
            service,
            deadline,
            id,
            ca: identity.certificate_der().to_vec(),
        };
        if !binding.live(view, active) {
            return Err(BAD);
        }
        files.with_lock(false, |store| {
            let now = wall_clock()?;
            view::current(store, view, now)?;
            inspect(store, now, |home, _| home.unused(id))
        })??;
        let signer = crate::ca::move_signer(identity.ca()).ok_or(BAD)?;
        if !self.current() || !binding.live(view, active) {
            return Err(BAD);
        }
        Ok(Challenge {
            leg,
            signer,
            binding,
        })
    }

    /// The only path to an issuance response. The returned typed offer
    /// already has a permanent legacy exclusion, even on disconnect.
    pub fn issue_pair<S>(
        &self,
        view: &ProofView,
        request: Requested<S>,
        active: &dyn Fn() -> bool,
    ) -> Result<Offer<S>> {
        let binding = &request.binding;
        if !binding.live(view, active) {
            return Err(BAD);
        }
        let (files, identity) = self.move_context()?;
        if identity.certificate_der() != binding.ca {
            return Err(BAD);
        }
        let leaf = crate::ca::pair_leaf(identity.ca(), &request.input.csr, &request.input.label)
            .ok_or(Denied::Ineligible)?;
        movement::verify_issuer(&binding.ca, &leaf)?;
        let cid = sha256(&leaf);
        let ticket = files.with_lock(false, |store| {
            view::current(store, view, wall_clock()?)?;
            if self.permits(cid)? || !binding.live(view, active) {
                return Err(BAD);
            }
            let ticket = exclude(store, binding.id, cid, wall_clock()?, &|| {
                self.current() && binding.live(view, active)
            })?;
            if !self.current() || !binding.live(view, active) {
                return Err(BAD);
            }
            Ok(ticket)
        })??;
        Ok(Offer {
            request,
            leaf,
            ticket,
        })
    }
}

pub(in crate::generations::storage::publication) fn exclude(
    store: &mut impl LockedRecords,
    id: Id,
    cid: Cid,
    now: u64,
    active: &dyn Fn() -> bool,
) -> Result<Issued> {
    let (history, mut home, now) = recover(store, now, false)?;
    let result = if active() {
        home.issue(id, cid)
    } else {
        Err(BAD)
    };
    if result.is_ok() {
        publish(store, Some(history), &home, now).map_err(|_| BAD)?;
    }
    // Ordinary refusals leave the service usable. A failed publication
    // keeps the view unavailable until storage is reconciled.
    store.clock().refresh(home);
    result
}

#[cfg(feature = "test-hooks")]
impl Generations {
    pub fn issued_for_test(&self, id: Id) -> Option<Cid> {
        self.history
            .rows
            .get(&id)
            .filter(|row| row.phase == Phase::Issued)
            .map(|row| row.cid)
    }
}
