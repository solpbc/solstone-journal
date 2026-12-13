// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Live work for one journal service. Admission and retirement select
//! carriers under the same outer guard. Wait for completion after unlock.

use super::{Cid, Id, Removal, publication::admission::Identity};
use spl_home::LegacyStop;
use std::{
    collections::BTreeMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tokio::sync::{oneshot, watch};

#[derive(Clone, Copy)]
enum Peer {
    Legacy(Option<Cid>),
    Generation(Identity),
}

struct Signals {
    // Drop LegacyStop or the oneshot sender to cancel the driver or MOVE.
    _driver: Box<dyn Send>,
    _queued: watch::Sender<()>,
}

struct Entry {
    peer: Peer,
    live: Arc<AtomicBool>,
    signals: Option<Signals>,
    ended: watch::Receiver<()>,
}

impl Entry {
    fn cancel(&mut self) -> Option<Signals> {
        self.live.store(false, Ordering::Release);
        self.signals.take()
    }
}

#[derive(Default)]
struct Book {
    stopped: bool,
    legacy_off: bool,
    next: u64,
    entries: BTreeMap<u64, Entry>,
}

/// Keep one across network rebinds. Use a fresh registry after replacement.
#[derive(Default)]
pub struct Registry(Arc<Mutex<Book>>);

/// Retain until the driver or MOVE exchange has ended. A cloned
/// Work handle cannot keep either the registration or a waiter alive.
#[must_use]
pub struct Lease {
    book: Arc<Mutex<Book>>,
    slot: u64,
    work: Work,
    _ended: watch::Sender<()>,
}

#[derive(Clone)]
pub struct Work {
    connected: Arc<AtomicBool>,
    live: Arc<AtomicBool>,
    cancelled: watch::Receiver<()>,
}

impl Work {
    pub fn live(&self) -> bool {
        self.connected.load(Ordering::Acquire) && self.live.load(Ordering::Acquire)
    }

    /// Race the handler against loss of authority. Writers must still
    /// recheck under their commit guard after any blocking work.
    pub async fn run<T>(&self, work: impl Future<Output = T>) -> Option<T> {
        if !self.live() {
            return None;
        }
        let mut rx = self.cancelled.clone();
        let mut work = std::pin::pin!(work);
        let mut started = false;
        tokio::select! {
            biased;
            _=rx.changed()=>None,
            result=std::future::poll_fn(|cx| {
                // select! can yield before polling either branch. Only
                // readers that already started may drain across driver EOF.
                if !self.live.load(Ordering::Acquire)
                    || (!started && !self.connected.load(Ordering::Acquire))
                {
                    return std::task::Poll::Ready(None);
                }
                started = true;
                work.as_mut().poll(cx).map(|value| self.live().then_some(value))
            })=>result,
        }
    }
}

/// Repeated cancellations include closing carriers until they actually
/// exit. Dropping a waiter cannot undo cancellation.
#[must_use]
pub struct Drain(Vec<watch::Receiver<()>>);

impl Drain {
    pub async fn wait(self) {
        for mut ended in self.0 {
            let _ = ended.changed().await;
        }
    }
}

enum Selection<'a> {
    Enforce(Cid),
    Predecessor(Id),
    Retire(&'a Removal),
    Disable,
    Stop,
}

impl Selection<'_> {
    fn matches(&self, peer: Peer) -> bool {
        match self {
            Self::Enforce(cid) => matches!(peer,Peer::Legacy(Some(c)) if c==*cid),
            Self::Predecessor(id) => matches!(peer,Peer::Generation(i) if i.id==*id),
            Self::Retire(removed) => match peer {
                Peer::Legacy(None) => false,
                Peer::Legacy(Some(cid)) => removed.certificates.contains(&cid),
                Peer::Generation(i) => {
                    removed.generations.contains(&i.id) || removed.certificates.contains(&i.cid)
                }
            },
            Self::Disable => matches!(peer, Peer::Legacy(_)),
            Self::Stop => true,
        }
    }
}

impl Registry {
    /// Caller just checked the accepted legacy leaf and authorization,
    /// or the legacy pairing window for a carrier without a client leaf.
    pub fn legacy(&self, cid: Option<Cid>, stop: LegacyStop) -> Option<Lease> {
        self.insert(Peer::Legacy(cid), stop)
    }

    /// Pass the receiver to spl-home and retain the lease through termination.
    pub fn generation(&self, who: Identity) -> Option<(Lease, oneshot::Receiver<()>)> {
        let (tx, rx) = oneshot::channel();
        Some((self.insert(Peer::Generation(who), tx)?, rx))
    }

    fn insert(&self, peer: Peer, stop: impl Send + 'static) -> Option<Lease> {
        let mut book = self.0.lock().ok()?;
        if book.stopped || (book.legacy_off && matches!(peer, Peer::Legacy(_))) {
            return None;
        }
        let slot = book.next;
        book.next = slot.checked_add(1)?;
        let live = Arc::new(AtomicBool::new(true));
        let (tx, cancelled) = watch::channel(());
        let (done, ended) = watch::channel(());
        book.entries.insert(
            slot,
            Entry {
                peer,
                live: live.clone(),
                signals: Some(Signals {
                    _driver: Box::new(stop),
                    _queued: tx,
                }),
                ended,
            },
        );
        Some(Lease {
            book: self.0.clone(),
            slot,
            work: Work {
                connected: Arc::new(AtomicBool::new(true)),
                live,
                cancelled,
            },
            _ended: done,
        })
    }

    pub fn enforce(&self, cid: Cid) -> Drain {
        self.cancel(Selection::Enforce(cid))
    }
    pub fn predecessor(&self, id: Id) -> Drain {
        self.cancel(Selection::Predecessor(id))
    }
    pub fn retire(&self, removed: &Removal) -> Drain {
        self.cancel(Selection::Retire(removed))
    }
    pub fn disable_legacy(&self) -> Drain {
        self.cancel(Selection::Disable)
    }
    pub fn stop(&self) -> Drain {
        self.cancel(Selection::Stop)
    }

    fn cancel(&self, select: Selection<'_>) -> Drain {
        let mut signals = Vec::new();
        let mut wait = Vec::new();
        {
            let mut book = self.0.lock().unwrap_or_else(|p| p.into_inner());
            book.legacy_off |= matches!(select, Selection::Disable);
            book.stopped |= matches!(select, Selection::Stop);
            for e in book.entries.values_mut().filter(|e| select.matches(e.peer)) {
                if let Some(s) = e.cancel() {
                    signals.push(s);
                }
                wait.push(e.ended.clone());
            }
        }
        // Never wake a driver or a stream worker under the registry lock.
        drop(signals);
        Drain(wait)
    }
}

impl Drop for Registry {
    fn drop(&mut self) {
        drop(self.stop());
    }
}

impl Lease {
    pub fn work(&self) -> Work {
        self.work.clone()
    }

    /// Stop dispatch immediately on driver EOF. The owner may allow
    /// a bounded drain for body readers to observe the stream error.
    pub fn disconnect(&self) {
        self.work.connected.store(false, Ordering::Release);
    }

    /// Request shutdown while continuing to drive the leg to termination.
    pub fn close(&self) {
        let signals = self
            .book
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entries
            .get_mut(&self.slot)
            .and_then(Entry::cancel);
        drop(signals);
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        self.close();
        let entry = self
            .book
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .entries
            .remove(&self.slot);
        drop(entry);
    }
}

#[cfg(test)]
mod tests;
