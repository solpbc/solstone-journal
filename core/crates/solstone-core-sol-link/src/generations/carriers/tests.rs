// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::tests::{A, B, C, X, Y};
use std::{
    collections::BTreeSet,
    pin::Pin,
    task::{Context, Waker},
    time::Duration,
};
use tokio::time::timeout;

const FIRST: Identity = Identity { id: A, cid: X };
const SECOND: Identity = Identity { id: B, cid: Y };
const LIMIT: Duration = Duration::from_secs(5);

fn pending(task: Pin<&mut impl Future>) {
    assert!(
        task.poll(&mut Context::from_waker(Waker::noop()))
            .is_pending()
    );
}

// Simulate the drop of the TLS library's LegacyStop.
fn legacy(registry: &Registry, cid: Option<Cid>) -> (Lease, oneshot::Receiver<()>) {
    let (tx, rx) = oneshot::channel();
    (registry.insert(Peer::Legacy(cid), tx).unwrap(), rx)
}

#[tokio::test]
async fn enforcement_then_global_disable_includes_certless_pairing_only_at_disable() {
    let r = Registry::default();
    let (pair, pair_rx) = legacy(&r, None);
    let (a, rx_a) = legacy(&r, Some(X));
    let (b, rx_b) = legacy(&r, Some(X));
    let (other, rx_other) = legacy(&r, Some(Y));
    let (new, mut rx) = r.generation(FIRST).unwrap();
    let mut enforced = std::pin::pin!(r.enforce(X).wait());
    pending(enforced.as_mut());
    assert!(!a.work().live() && !b.work().live());
    assert!(pair.work().live() && other.work().live() && new.work().live());
    assert!(timeout(LIMIT, rx_a).await.unwrap().is_err());
    assert!(timeout(LIMIT, rx_b).await.unwrap().is_err());
    drop(a);
    pending(enforced.as_mut());
    drop(b);
    timeout(LIMIT, enforced).await.unwrap();

    let mut disabled = std::pin::pin!(r.disable_legacy().wait());
    assert!(!pair.work().live() && !other.work().live());
    assert!(timeout(LIMIT, rx_other).await.unwrap().is_err());
    assert!(timeout(LIMIT, pair_rx).await.unwrap().is_err());
    drop(other);
    pending(disabled.as_mut());
    drop(pair);
    timeout(LIMIT, disabled).await.unwrap();
    assert!(r.insert(Peer::Legacy(None), ()).is_none());
    assert!(r.insert(Peer::Legacy(Some(X)), ()).is_none());
    assert!(new.work().live());
    pending(Pin::new(&mut rx));
    let (retained, _) = r.generation(SECOND).unwrap();
    assert!(retained.work().live());
}

#[tokio::test]
async fn duplicate_retirements_wait_for_traffic_and_move_exchange_even_after_lost_waiter() {
    let r = Registry::default();
    let (traffic, rx) = r.generation(FIRST).unwrap();
    let (movement, rx_m) = r.generation(FIRST).unwrap();
    let (control, mut active) = r.generation(SECOND).unwrap();
    async fn parked(drain: Drain) -> tokio::task::JoinHandle<()> {
        let (signal, ready) = oneshot::channel();
        let task = tokio::spawn(async move {
            let mut wait = std::pin::pin!(drain.wait());
            let mut signal = Some(signal);
            std::future::poll_fn(|cx| {
                let state = wait.as_mut().poll(cx);
                if let Some(tx) = signal.take() {
                    assert!(state.is_pending());
                    tx.send(()).unwrap();
                }
                state
            })
            .await;
        });
        timeout(LIMIT, ready).await.unwrap().unwrap();
        task
    }
    let lost = parked(r.predecessor(A)).await;
    let one = parked(r.predecessor(A)).await;
    assert!(timeout(LIMIT, rx).await.unwrap().is_err());
    assert!(timeout(LIMIT, rx_m).await.unwrap().is_err());
    assert!(!traffic.work().live() && !movement.work().live());
    lost.abort();
    assert!(lost.await.unwrap_err().is_cancelled());
    drop(traffic);
    movement.close();
    let two = parked(r.predecessor(A)).await;
    assert!(!one.is_finished() && !two.is_finished());
    assert!(control.work().live());
    pending(Pin::new(&mut active));
    tokio::spawn(async move { drop(movement) }).await.unwrap();
    timeout(LIMIT, async {
        one.await.unwrap();
        two.await.unwrap()
    })
    .await
    .unwrap();
    assert_eq!(r.0.lock().unwrap().entries.len(), 1);
}

#[tokio::test]
async fn retirement_addresses_all_ids_and_certificates_and_rejects_queued_work() {
    let r = Registry::default();
    let (legacy, _) = legacy(&r, Some(X));
    let (keyed, _) = r.generation(FIRST).unwrap();
    let (descendant, _) = r.generation(SECOND).unwrap();
    let (other, _) = r
        .generation(Identity {
            id: C,
            cid: [44; 32],
        })
        .unwrap();
    let work = descendant.work();
    let (started, ready) = oneshot::channel();
    let running = tokio::spawn(async move {
        work.run(async {
            started.send(()).unwrap();
            std::future::pending::<()>().await;
        })
        .await
    });
    timeout(LIMIT, ready).await.unwrap().unwrap();
    let retired = Removal {
        certificates: BTreeSet::from([X]),
        generations: BTreeSet::from([B]),
    };
    let drain = r.retire(&retired);
    assert!(timeout(LIMIT, running).await.unwrap().unwrap().is_none());
    for w in [legacy.work(), keyed.work(), descendant.work()] {
        assert!(!w.live());
        assert!(
            w.run(async { panic!("queued handler ran") })
                .await
                .is_none()
        );
    }
    assert_eq!(other.work().run(async { 17 }).await, Some(17));
    drop((legacy, keyed, descendant));
    timeout(LIMIT, drain.wait()).await.unwrap();
}

#[tokio::test]
async fn lease_exit_fences_stale_work_without_confusing_simultaneous_connections() {
    let r = Registry::default();
    let (a, _) = r.generation(FIRST).unwrap();
    let (b, _) = r.generation(FIRST).unwrap();
    let stale = a.work();
    drop(a);
    let (replacement, _) = r.generation(FIRST).unwrap();
    assert!(!stale.live());
    assert!(
        stale
            .run(async { panic!("stale work ran") })
            .await
            .is_none()
    );
    assert!(b.work().live() && replacement.work().live());
    b.close();
    assert!(!b.work().live() && replacement.work().live());
    let stopped = r.stop();
    assert!(r.generation(SECOND).is_none());
    assert!(r.insert(Peer::Legacy(None), ()).is_none());
    assert!(!replacement.work().live());
    let mut wait = std::pin::pin!(stopped.wait());
    pending(wait.as_mut());
    drop((b, replacement));
    timeout(LIMIT, wait).await.unwrap();
    assert!(r.0.lock().unwrap().entries.is_empty());
}

#[tokio::test]
async fn service_drop_and_cancellation_mid_poll_suppress_ready_results() {
    let r = Registry::default();
    let (a, rx) = r.generation(FIRST).unwrap();
    let (b, rx_b) = r.generation(SECOND).unwrap();
    let result = a
        .work()
        .run(async {
            drop(r.predecessor(A));
            1
        })
        .await;
    assert_eq!(result, None);
    assert!(timeout(LIMIT, rx).await.unwrap().is_err());
    assert!(b.work().live());
    drop(r);
    assert!(!b.work().live());
    assert!(timeout(LIMIT, rx_b).await.unwrap().is_err());
}

#[tokio::test]
async fn disconnect_between_select_and_first_poll_suppresses_dispatch() {
    tokio::spawn(async {
        let registry = Registry::default();
        let (lease, _rx) = registry.generation(FIRST).unwrap();
        let handle = lease.work();
        let mut task = std::pin::pin!(handle.run(async {
            panic!("queued handler polled after disconnect");
        }));
        while tokio::task::coop::has_budget_remaining() {
            tokio::task::consume_budget().await;
        }
        pending(task.as_mut());
        lease.disconnect();
        tokio::task::yield_now().await;
        assert!(task.await.is_none());
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn started_reader_can_drain_after_disconnect_but_cannot_deliver() {
    let registry = Registry::default();
    let (lease, _rx) = registry.generation(FIRST).unwrap();
    let handle = lease.work();
    let (tx, rx) = oneshot::channel();
    let drained = std::cell::Cell::new(false);
    let mut task = std::pin::pin!(handle.run(async {
        rx.await.unwrap();
        drained.set(true);
    }));
    pending(task.as_mut());
    lease.disconnect();
    tx.send(()).unwrap();
    assert_eq!(task.await, None);
    assert!(drained.get());
}
