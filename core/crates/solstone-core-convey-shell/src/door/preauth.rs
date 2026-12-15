// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Limit work before authentication. A socket address grants no access.

use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex, OnceLock},
    time::Duration,
};
use tokio::{
    sync::{OwnedSemaphorePermit, Semaphore},
    time::{Instant, timeout_at},
};

const WAIT: Duration = Duration::from_millis(250);

struct Capacity {
    active: Arc<Semaphore>,
    waiting: Arc<Semaphore>,
}

impl Capacity {
    fn new(active: usize, waiting: usize) -> Self {
        Self {
            active: Arc::new(Semaphore::new(active)),
            waiting: Arc::new(Semaphore::new(waiting)),
        }
    }
}

struct Population {
    capacity: Arc<Capacity>,
    holders: usize,
}

struct Budget {
    total: Capacity,
    sources: Mutex<HashMap<Option<IpAddr>, Population>>,
}

impl Budget {
    fn new() -> Self {
        Self {
            total: Capacity::new(96, 16),
            sources: Mutex::default(),
        }
    }

    fn reserve(
        self: &Arc<Self>,
        peer: SocketAddr,
        accepted: Instant,
        limit: Duration,
    ) -> Option<Attempt> {
        let ip = peer.ip().to_canonical();
        // Relay bridges and local clients share a single bucket. Never
        // substitute an address or tag from inside a relay message.
        let key = (!ip.is_loopback()).then_some(ip);
        let source = {
            let mut sources = self.sources.lock().ok()?;
            let pop = sources.entry(key).or_insert_with(|| Population {
                capacity: Arc::new(if key.is_none() {
                    Capacity::new(64, 8)
                } else {
                    Capacity::new(8, 2)
                }),
                holders: 0,
            });
            pop.holders += 1;
            pop.capacity.clone()
        };
        let group = Group {
            budget: self.clone(),
            key,
            source,
        };
        let permits = if let Some(pair) = Pair::take(&group.source.active, &self.total.active) {
            Reservation::Active(pair)
        } else {
            Reservation::Waiting(Pair::take(&group.source.waiting, &self.total.waiting)?)
        };
        let end = accepted + limit.min(Duration::from_secs(10));
        (Instant::now() < end).then_some(Attempt {
            group,
            permits,
            end,
            accepted,
        })
    }
}

// Remove the last reference under the same lock as insertion. No strike
// counts, idle buckets, retry timers or other per-peer history survive.
struct Group {
    budget: Arc<Budget>,
    key: Option<IpAddr>,
    source: Arc<Capacity>,
}

impl Drop for Group {
    fn drop(&mut self) {
        let mut sources = self
            .budget
            .sources
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        if let Some(pop) = sources.get_mut(&self.key) {
            pop.holders -= 1;
            if pop.holders == 0 {
                sources.remove(&self.key);
            }
        }
    }
}

struct Pair {
    _source: OwnedSemaphorePermit,
    _global: OwnedSemaphorePermit,
}

impl Pair {
    fn take(source: &Arc<Semaphore>, total: &Arc<Semaphore>) -> Option<Self> {
        Some(Self {
            _source: source.clone().try_acquire_owned().ok()?,
            _global: total.clone().try_acquire_owned().ok()?,
        })
    }
}

enum Reservation {
    Active(Pair),
    Waiting(Pair),
}

pub(super) struct Attempt {
    permits: Reservation,
    group: Group,
    end: Instant,
    accepted: Instant,
}

pub(super) struct Slot {
    _active: Pair,
    _group: Group,
    #[cfg(all(
        any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
        any(target_os = "linux", target_os = "macos", windows)
    ))]
    pub(super) accepted: Instant,
    pub(super) end: Instant,
}

static SHARED: OnceLock<Arc<Budget>> = OnceLock::new();

#[cfg(all(
    test,
    feature = "full-tests",
    any(target_os = "linux", target_os = "macos", windows)
))]
impl Slot {
    pub(super) fn assert_shared_loopback(&self) {
        assert!(self._group.key.is_none());
        assert!(Arc::ptr_eq(&self._group.budget, SHARED.get().unwrap()));
        assert!(Arc::ptr_eq(
            self._active._source.semaphore(),
            &self._group.source.active
        ));
    }
}

pub(super) fn reserve(peer: SocketAddr, accepted: Instant, limit: Duration) -> Option<Attempt> {
    SHARED
        .get_or_init(|| Arc::new(Budget::new()))
        .reserve(peer, accepted, limit)
}

impl Attempt {
    pub(super) async fn enter(self) -> Option<Arc<Slot>> {
        let Self {
            group,
            permits,
            end,
            accepted,
        } = self;
        let active = match permits {
            Reservation::Active(active) => active,
            Reservation::Waiting(waiting) => {
                let until = end.min(accepted + WAIT);
                if Instant::now() >= until {
                    return None;
                }
                // FIFO notification shortens the wait on capacity return.
                // Never hold a global handshake slot while waiting for a peer.
                let pair = timeout_at(until, async {
                    let source = group.source.active.clone().acquire_owned().await.ok()?;
                    let global = group
                        .budget
                        .total
                        .active
                        .clone()
                        .acquire_owned()
                        .await
                        .ok()?;
                    Some(Pair {
                        _source: source,
                        _global: global,
                    })
                })
                .await
                .ok()??;
                if Instant::now() >= until {
                    return None;
                }
                drop(waiting);
                pair
            }
        };
        (Instant::now() < end).then(|| {
            Arc::new(Slot {
                #[cfg(all(
                    any(all(test, feature = "full-tests"), all(not(test), feature = "spl2")),
                    any(target_os = "linux", target_os = "macos", windows)
                ))]
                accepted,
                _active: active,
                _group: group,
                end,
            })
        })
    }
}

impl Slot {
    /// A timed-out or cancelled caller cannot release a running worker's slot.
    pub(super) fn blocking<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> tokio::task::JoinHandle<T> {
        let slot = self.clone();
        tokio::task::spawn_blocking(move || {
            let _held = slot;
            work()
        })
    }

    pub(super) async fn read<T>(&self, work: impl Future<Output = T>) -> Option<T> {
        let end = self.end.min(Instant::now() + Duration::from_secs(1));
        let result = timeout_at(end, work).await.ok()?;
        (Instant::now() < end).then_some(result)
    }
}

#[cfg(test)]
mod tests;
