// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The admission and copy state machine is shared by both native stores.
//! The caller supplies fresh operation authority, independently of storage.

use super::{Arc, BAD, HelperHold, JournalRoot, Lease, Result, fmt, sha256};

pub(super) const BASE: &str = "spl-restore-v1";
pub(super) const RECEIPT: &str = "receipt";
pub(super) type Digest = [u8; 32];

pub fn target(journal: &JournalRoot) -> Digest {
    sha256(format!("{BASE}/{}", journal.identity().observation_id()).as_bytes())
}

/// The independent installation record must positively attest the prior
/// state. Complete includes durable reconciliation, even on lost replies.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Prior {
    First,
    Clean,
    Complete(Digest),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Admit(Prior),
    Begin(Prior, Digest),
    Resume(Digest),
    Finish(Digest),
    #[cfg(unix)]
    Stage(super::Action, Digest),
    #[cfg(unix)]
    InspectSource(Digest, super::Id),
    #[cfg(unix)]
    Prerequisites(Digest, super::Layout),
    #[cfg(unix)]
    PublishedSet(Digest),
    #[cfg(unix)]
    Settings(super::Settings),
    #[cfg(unix)]
    Install(Digest, super::Setup),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Clean,
    Pending(Digest),
    Complete(Digest),
}

impl Phase {
    pub(super) fn bytes(self, target: Digest) -> Result<Vec<u8>> {
        let (kind, op) = match self {
            Self::Clean => (0, [0; 32]),
            Self::Pending(d) => (1, d),
            Self::Complete(d) => (2, d),
        };
        if kind != 0 && op == [0; 32] {
            return Err(BAD);
        }
        let mut bytes = Vec::from(BASE.as_bytes());
        bytes.extend_from_slice(&target);
        bytes.push(kind);
        bytes.extend_from_slice(&op);
        bytes.extend_from_slice(&sha256(&bytes));
        Ok(bytes)
    }
}

impl Prior {
    fn expected(self) -> Option<Phase> {
        match self {
            Self::First => None,
            Self::Clean => Some(Phase::Clean),
            Self::Complete(op) => Some(Phase::Complete(op)),
        }
    }
}

/// Supply the original physical target from independent evidence on retries.
/// The callback must check the exact outstanding operation (including
/// freshness for Begin), installation, and absence of competing helpers.
/// Do not re-enter installation locks from inside this callback.
#[derive(Clone, Copy)]
pub struct Destination<'a> {
    pub journal: &'a JournalRoot,
    pub profile: &'a JournalRoot,
    pub expected_target: Digest,
    #[cfg(unix)]
    pub retained: &'a [super::Source],
    pub authorized: &'a dyn Fn(Intent) -> bool,
}

#[must_use]
pub struct Admission<'a>(Lease<'a>);
#[must_use]
pub struct CopyLease<'a>(pub(super) Lease<'a>, pub(super) Digest);

impl fmt::Debug for Admission<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Admission([redacted])")
    }
}
impl fmt::Debug for CopyLease<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CopyLease([redacted])")
    }
}

impl<'a> Destination<'a> {
    pub fn admit(self, prior: Prior) -> Result<Admission<'a>> {
        let mut lease = self.acquire(Intent::Admit(prior), prior.expected())?;
        if prior == Prior::First {
            lease.publish(Phase::Clean)?
        }
        Ok(Admission(lease))
    }

    pub fn begin(self, prior: Prior, op: Digest) -> Result<CopyLease<'a>> {
        if op == [0; 32] || prior == Prior::Complete(op) {
            return Err(BAD);
        }
        let mut lease = self.acquire(Intent::Begin(prior, op), prior.expected())?;
        lease.publish(Phase::Pending(op))?;
        Ok(CopyLease(lease, op))
    }

    pub fn resume(self, op: Digest) -> Result<CopyLease<'a>> {
        let lease = self.acquire(Intent::Resume(op), Some(Phase::Pending(op)))?;
        Ok(CopyLease(lease, op))
    }
}

impl Admission<'_> {
    /// Hold through the final protected effect.
    pub fn current(&self) -> bool {
        self.0.current().is_ok()
    }
}

pub struct Outcome {
    pub integrity_verified: bool,
    pub degraded: bool,
    pub reconciled: bool,
    pub helpers_drained: bool,
}

impl CopyLease<'_> {
    pub fn current(&self) -> bool {
        self.0.current().is_ok()
    }

    /// Retain in BoundedHelperResources alongside the admitted native root.
    /// Drop the local runner before Finish. A detached cleanup still owns
    /// this hold and prevents another acquisition, even by the same operation.
    pub fn helper_hold(&self) -> Result<Arc<HelperHold>> {
        self.0.current()?;
        #[cfg(unix)]
        self.0.allow_helper()?;
        Ok(self.0.lock.clone())
    }

    /// Keep the lease through writer shutdown and durable per-jid
    /// reconciliation. Losing a reply never authorizes a second copy.
    pub fn finish(&mut self, outcome: Outcome) -> Result<()> {
        if !outcome.integrity_verified
            || outcome.degraded
            || !outcome.reconciled
            || !outcome.helpers_drained
            || Arc::get_mut(&mut self.0.lock).is_none()
        {
            self.0.failed.set(true);
            return Err(BAD);
        }
        // Switch to independently durable reconciliation evidence. The
        // operation may no longer be entitled to start another copy.
        self.0.intent = Intent::Finish(self.1);
        let result = self.0.publish(Phase::Complete(self.1));
        // Keep exclusion for cleanup even on refusal. A completed or
        // uncertain operation never supplies another copy permit.
        self.0.failed.set(true);
        result
    }
}
