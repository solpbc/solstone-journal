// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use tokio::time::advance;

fn lan(n: u8) -> SocketAddr {
    ([192, 0, 2, n], 443).into()
}
fn local() -> SocketAddr {
    ([127, 0, 0, 1], 8080).into()
}
fn attempt(b: &Arc<Budget>, ip: SocketAddr) -> Option<Attempt> {
    b.reserve(ip, Instant::now(), Duration::from_secs(30))
}

async fn fill(b: &Arc<Budget>, ip: SocketAddr, n: usize) -> Vec<Arc<Slot>> {
    let mut slots = Vec::new();
    for _ in 0..n {
        slots.push(attempt(b, ip).unwrap().enter().await.unwrap())
    }
    slots
}

#[tokio::test(start_paused = true)]
async fn preauth_relay_and_mapped_addresses_share_limits_and_waiters_progress() {
    let b = Arc::new(Budget::new());
    let mut busy = fill(&b, local(), 64).await;
    let accepted = Instant::now();
    let mut queued = Vec::new();
    for ip in [
        "[::1]:45",
        "127.0.0.2:45",
        "[::ffff:127.0.0.1]:42",
        "127.0.0.1:123",
        "127.0.0.1:456",
        "[::1]:123",
        "[::1]:124",
        "[::1]:125",
    ] {
        queued.push(attempt(&b, ip.parse().unwrap()).unwrap())
    }
    assert!(attempt(&b, local()).is_none());
    let first = tokio::spawn(queued.remove(0).enter());
    tokio::task::yield_now().await;
    advance(Duration::from_millis(249)).await;
    assert!(!first.is_finished());
    busy.pop();
    let admitted = first.await.unwrap().unwrap();
    assert!(Instant::now() < accepted + Duration::from_millis(250));
    assert_eq!(admitted.end, accepted + Duration::from_secs(10));
    let mut direct = fill(&b, lan(1), 8).await;
    let mapped = attempt(&b, "[::ffff:192.0.2.1]:25".parse().unwrap()).unwrap();
    let direct_wait = attempt(&b, lan(1)).unwrap();
    assert!(attempt(&b, lan(1)).is_none());
    drop(direct_wait);
    direct.pop();
    assert!(mapped.enter().await.is_some());
    drop((queued, busy, admitted, direct));
    assert!(b.sources.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn preauth_global_wait_bound_cancellation_and_expiration() {
    let b = Arc::new(Budget::new());
    let mut busy = fill(&b, local(), 64).await;
    for n in 1..=4 {
        busy.extend(fill(&b, lan(n), 8).await)
    }
    let mut waiting = (5..21)
        .map(|n| attempt(&b, lan(n)).unwrap())
        .collect::<Vec<_>>();
    for n in 21..=254 {
        assert!(attempt(&b, lan(n)).is_none())
    }
    assert_eq!(b.sources.lock().unwrap().len(), 21);
    let cancelled = tokio::spawn(waiting.pop().unwrap().enter());
    tokio::task::yield_now().await;
    cancelled.abort();
    assert!(cancelled.await.is_err());
    let retry = attempt(&b, lan(21)).unwrap();
    assert!(attempt(&b, lan(22)).is_none());
    let live = tokio::spawn(retry.enter());
    tokio::task::yield_now().await;
    assert!(!live.is_finished());
    busy.pop();
    let admitted = live.await.unwrap().unwrap();
    let expired = tokio::spawn(waiting.pop().unwrap().enter());
    tokio::task::yield_now().await;
    advance(Duration::from_millis(250)).await;
    busy.pop();
    assert!(expired.await.unwrap().is_none());
    assert!(waiting.pop().unwrap().enter().await.is_none());
    drop((admitted, busy, waiting));
    assert_eq!(b.total.active.available_permits(), 96);
    assert_eq!(b.total.waiting.available_permits(), 16);
    assert!(b.sources.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn preauth_host_limit_includes_the_queue_and_delayed_poll() {
    let b = Arc::new(Budget::new());
    let accepted = Instant::now();
    let short = Duration::from_millis(25);
    let slow = b.reserve(lan(1), accepted, short).unwrap();
    let busy = fill(&b, local(), 64).await;
    let waiting = b.reserve(local(), accepted, short).unwrap();
    let live = tokio::spawn(waiting.enter());
    tokio::task::yield_now().await;
    advance(short).await;
    drop(busy);
    assert!(live.await.unwrap().is_none());
    assert!(slow.enter().await.is_none());
    assert!(b.reserve(lan(1), accepted, short).is_none());
    assert!(b.sources.lock().unwrap().is_empty());
}

#[tokio::test]
async fn preauth_rebind_and_detached_blocking_work_keep_the_original_slot() {
    let peer = lan(201);
    let reserve_again = || reserve(peer, Instant::now(), Duration::from_secs(10)).unwrap();
    let mut slots = Vec::new();
    for _ in 0..8 {
        slots.push(reserve_again().enter().await.unwrap())
    }
    let active = slots.pop().unwrap();
    let (release, wait) = std::sync::mpsc::channel();
    let (ready, started) = tokio::sync::oneshot::channel();
    let (done, finished) = tokio::sync::oneshot::channel();
    let reader = tokio::spawn(async move {
        active
            .read(async {
                active
                    .blocking(move || {
                        ready.send(()).unwrap();
                        wait.recv().unwrap();
                        done.send(()).unwrap();
                    })
                    .await
            })
            .await
    });
    started.await.unwrap();
    reader.abort();
    assert!(reader.await.is_err());
    let replacement = reserve_again();
    assert!(matches!(replacement.permits, Reservation::Waiting(_)));
    release.send(()).unwrap();
    finished.await.unwrap();
    let live = replacement.enter().await.unwrap();
    assert!(matches!(reserve_again().permits, Reservation::Waiting(_)));
    drop(live);
    assert!(matches!(reserve_again().permits, Reservation::Active(_)));
}

#[tokio::test(start_paused = true)]
async fn preauth_ready_authorization_cannot_win_at_one_second() {
    let b = Arc::new(Budget::new());
    for ms in [999, 1000, 1001] {
        let active = attempt(&b, lan(1)).unwrap().enter().await.unwrap();
        let (ready, work) = tokio::sync::oneshot::channel();
        let mut read = std::pin::pin!(active.read(work));
        tokio::select! {biased; _=&mut read=>unreachable!(),()=tokio::task::yield_now()=>{}}
        ready.send(1).unwrap();
        advance(Duration::from_millis(ms)).await;
        assert_eq!(read.await.is_some(), ms < 1000);
        assert!(Instant::now() < active.end);
    }
}
