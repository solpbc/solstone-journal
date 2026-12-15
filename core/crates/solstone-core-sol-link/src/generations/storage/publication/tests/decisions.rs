// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::admission::{AdmissionGuard, Candidate, Committed, Identity, Status, locked};
use super::*;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{aws_lc_rs::default_provider, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, Error as RustlsError, SignatureScheme};
use spl_core::proof::{
    Outcome, Pending,
    ProofKind::{Move, Traffic},
};
use spl_home::{Admission, AuthLeg, InnerTls, MuxLimits, Reply, SelectedTls};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};
use tokio::sync::oneshot;
use tokio::time::{Duration, Instant, timeout};
use tokio_rustls::{TlsConnector, client::TlsStream};

const LIMIT: Duration = Duration::from_secs(10);
#[derive(Debug)]
struct TransportLeaf;

impl ServerCertVerifier for TransportLeaf {
    fn verify_server_cert(
        &self,
        cert: &CertificateDer<'_>,
        chain: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> std::result::Result<ServerCertVerified, RustlsError> {
        assert!(chain.is_empty());
        let (rest, leaf) = x509_parser::parse_x509_certificate(cert).unwrap();
        assert!(rest.is_empty());
        assert_eq!(leaf.subject(), leaf.issuer());
        assert_eq!(leaf.subject().to_string(), "CN=SPL");
        assert!(leaf.extensions().is_empty());

        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        _: &[u8],
        _: &CertificateDer<'_>,
        _: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, RustlsError> {
        unreachable!()
    }
    fn verify_tls13_signature(
        &self,
        msg: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, RustlsError> {
        verify_tls13_signature(
            msg,
            cert,
            dss,
            &default_provider().signature_verification_algorithms,
        )
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![SignatureScheme::ECDSA_NISTP384_SHA384]
    }
}

fn device(offers: &[&[u8]]) -> rustls::ClientConfig {
    let mut cfg = rustls::ClientConfig::builder_with_provider(Arc::new(default_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(TransportLeaf))
        .with_no_client_auth();
    cfg.alpn_protocols = offers.iter().map(|p| p.to_vec()).collect();
    cfg
}

struct Peer(TlsStream<DuplexStream>, Pending);
type Leg = AuthLeg<DuplexStream>;
type Answer = Reply<DuplexStream>;

async fn attempt(id: Id, kind: ProofKind, parents: &Parents, cross: bool) -> (Leg, Peer) {
    let tls = InnerTls::new().unwrap();
    let (client, server) = duplex(65536);
    let (selected, peer) =
        tokio::join!(tls.select(server, || None, Instant::now() + LIMIT), async {
            let mut peer = TlsConnector::from(Arc::new(device(&[b"solstone-spl/2"])))
                .connect("spl.local".try_into().unwrap(), client)
                .await
                .unwrap();
            let mut cb = peer
                .get_ref()
                .1
                .export_keying_material([0; 32], b"EXPORTER-Channel-Binding", Some(&[]))
                .unwrap();
            if cross {
                cb[0] ^= 1;
            }
            let key = if kind == Traffic {
                &parents.dev
            } else {
                &parents.mig
            };
            let (pending, frame) = Pending::begin(kind, id, cb, key).unwrap();
            peer.write_all(&frame).await.unwrap();
            peer.flush().await.unwrap();
            Peer(peer, pending)
        });
    let SelectedTls::Auth(leg) = selected.unwrap() else {
        panic!()
    };
    (leg, peer)
}

impl Peer {
    async fn check(mut self, answer: Answer, status: u8, expected: Outcome) {
        let admission = answer.finish(Instant::now() + LIMIT).await.unwrap();
        let mut bytes = [0; 34];
        timeout(LIMIT, self.0.read_exact(&mut bytes))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(bytes[1], status);
        assert!(self.1.finish(&bytes) == expected);
        assert!(matches!(
            (expected, admission),
            (Outcome::Retry | Outcome::Revoked(_), Admission::Closed)
                | (Outcome::MoveOnly(_), Admission::Move(_))
                | (Outcome::Traffic(_), Admission::Traffic { .. })
        ));
    }
}

#[derive(Default)]
struct Policy {
    stale: bool,
    denied: bool,
    unavailable: bool,
    fail_register: bool,
    checked: Vec<Candidate>,
    registered: Vec<Promotion>,
    fenced: Vec<Candidate>,
    events: BTreeSet<(Id, Id)>,
    cancelled: BTreeSet<Id>,
    legacy: BTreeSet<Cid>,
    issuance: BTreeSet<Cid>,
    sender: Option<oneshot::Sender<()>>,
}

impl AdmissionGuard for Policy {
    fn authorize(
        &mut self,
        c: Candidate,
        _: &std::collections::BTreeMap<Cid, Cid>,
    ) -> std::result::Result<(), Refusal> {
        self.checked.push(c);
        if self.unavailable {
            Err(Refusal::Unavailable)
        } else if self.denied {
            Err(Refusal::Unknown)
        } else {
            Ok(())
        }
    }
    fn still_current(&self) -> bool {
        !self.stale
    }
    fn fence(&mut self, c: Candidate) {
        self.fenced.push(c);
    }
    fn register(
        &mut self,
        decision: &Committed,
    ) -> std::result::Result<oneshot::Receiver<()>, Refusal> {
        let c = decision.candidate;
        let p = decision.transition;
        assert!(self.checked.last() == Some(&c));
        if let Some(parent) = c.predecessor {
            self.cancelled.insert(parent.id);
            self.events.insert((parent.id, c.identity.id));
        }
        self.legacy.remove(&c.identity.cid);
        self.issuance.remove(&c.identity.cid);
        self.registered.push(p);
        if self.fail_register {
            return Err(Refusal::Unavailable);
        }
        let (tx, rx) = oneshot::channel();
        self.sender = Some(tx);
        Ok(rx)
    }
}

fn pending() -> (Memory, ProofView) {
    let mut store = Memory::ready();
    let ticket = store.pair();
    commit(&mut store, ticket, keys(12), 10).unwrap();
    let view = start_view(&mut store, 11).unwrap();
    (store, view)
}

fn decide(store: &mut Memory, view: &ProofView, leg: Leg, guard: &mut Policy) -> Answer {
    if let Err(reason) = store.clock.screen(JOURNAL, view, 12, leg.request()) {
        return admission::refuse(leg, MuxLimits::default(), reason).unwrap();
    }
    locked(store, view, leg, MuxLimits::default(), guard, || Ok(12)).unwrap()
}

#[tokio::test]
async fn screened_refusals_do_no_storage_work_and_fresh_ledger_denial_never_promotes() {
    let (mut store, view) = pending();
    let mut p = Policy::default();
    let before = (store.begins, store.writes);
    for (id, kind, k, cross) in [
        (B, Traffic, 12, false),
        (A, Move, 12, false),
        (A, Traffic, 9, false),
        (A, Traffic, 12, true),
    ] {
        let (leg, peer) = attempt(id, kind, &keys(k), cross).await;
        peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
            .await;
    }
    assert_eq!(before, (store.begins, store.writes));
    assert!(p.checked.is_empty());
    p.denied = true;
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
        .await;
    assert!(
        p.checked.len() == 1
            && p.checked[0].status == Status::Provisional
            && p.registered.is_empty()
    );
    assert_eq!(store.writes, before.1);
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    let newer = start_view(&mut store, 12).unwrap();
    peer.check(decide(&mut store, &view, leg, &mut p), 3, Outcome::Retry)
        .await;
    assert_eq!(p.checked.len(), 1);
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    store.barrier_failed = true;
    peer.check(decide(&mut store, &newer, leg, &mut p), 3, Outcome::Retry)
        .await;
    assert_eq!(p.checked.len(), 1);
}

#[tokio::test]
async fn expiry_while_waiting_for_the_guard_or_authorizing_prevents_promotion() {
    for at in [1, 2, 3] {
        let (mut store, view) = pending();
        let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
        let mut p = Policy::default();
        let mut n = 0;
        let answer = locked(&mut store, &view, leg, MuxLimits::default(), &mut p, || {
            n += 1;
            Ok(if n == at { 910 } else { 12 })
        })
        .unwrap();
        peer.check(answer, 2, Outcome::Retry).await;
        assert!(p.registered.is_empty());
        assert_eq!(p.checked.len(), usize::from(at == 3));
        let file: KeyFile = parse(store.protected.stable.as_ref().unwrap()).unwrap();
        assert!(file.entries.is_empty());
        store.crash(false);
        let view = start_view(&mut store, 12).unwrap();
        let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
        peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
            .await;
    }
}

#[tokio::test]
async fn lost_reply_recovers_promotion_once_and_cancellation_precedes_flush() {
    let (mut store, view) = pending();
    let mut p = Policy::default();
    let (leg, _peer) = attempt(A, Traffic, &keys(12), false).await;
    drop(decide(&mut store, &view, leg, &mut p));
    assert!(p.registered == [Promotion::Paired(X)]);
    store.crash(false);
    let view = start_view(&mut store, 13).unwrap();
    let before = store.writes;
    for kind in [Traffic, Move] {
        let (leg, peer) = attempt(A, kind, &keys(12), false).await;
        peer.check(
            decide(&mut store, &view, leg, &mut p),
            0,
            if kind == Traffic {
                Outcome::Traffic(A)
            } else {
                Outcome::MoveOnly(A)
            },
        )
        .await;
        assert!(
            p.checked.last()
                == Some(&Candidate {
                    identity: Identity { id: A, cid: X },
                    kind,
                    status: Status::Active,
                    predecessor: None
                })
        );
    }
    assert_eq!(store.writes, before);
    assert!(p.registered[1..] == [Promotion::Existing, Promotion::Existing]);
    let (leg, mut peer) = attempt(A, Traffic, &keys(12), false).await;
    let reply = decide(&mut store, &view, leg, &mut p);
    p.sender.take().unwrap().send(()).unwrap();
    assert!(reply.finish(Instant::now() + LIMIT).await.is_err());
    assert!(!matches!(
        timeout(LIMIT, peer.0.read(&mut [0; 1])).await.unwrap(),
        Ok(1)
    ));
}

#[tokio::test]
async fn fresh_records_overrule_screen_on_removal_and_key_change() {
    for kind in [Traffic, Move] {
        let (mut store, view) = pending();
        promote(&mut store, A, 11).unwrap();
        let mut p = Policy::default();
        let mut other = store.clone();
        revoke(&mut other, X, 12).unwrap();
        store.history = other.history;
        store.protected = other.protected;
        let (leg, peer) = attempt(A, kind, &keys(12), false).await;
        peer.check(
            decide(&mut store, &view, leg, &mut p),
            1,
            Outcome::Revoked(A),
        )
        .await;
        let (leg, peer) = attempt(A, kind, &keys(13), false).await;
        peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
            .await;
        assert!(p.checked.is_empty());
    }
    let (mut store, view) = pending();
    let mut other = Memory::ready();
    let ticket = other.pair();
    commit(&mut other, ticket, keys(42), 10).unwrap();
    store.history = other.history;
    store.protected = other.protected;
    let mut p = Policy::default();
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
        .await;
    assert!(p.checked.is_empty());
    let (leg, peer) = attempt(A, Traffic, &keys(42), false).await;
    peer.check(
        decide(&mut store, &view, leg, &mut p),
        0,
        Outcome::Traffic(A),
    )
    .await;
}

#[tokio::test]
async fn move_recovery_supplies_the_original_event_identity_after_interruption() {
    for cut in [1, 2, 3, 4] {
        for survives in [false, true] {
            let (mut store, view) = pending();
            promote(&mut store, A, 11).unwrap();
            let (request, leaf) = crate::generations::storage::tests::signed(14);
            stage_move(&mut store, A, request.clone(), B, [32; 32], &leaf, 12).unwrap();
            let moved = Moved::issue(&request, B, [32; 32], &leaf).unwrap();
            let parents = moved.parents(&request, &keys(12).mig, &JOURNAL).unwrap();
            let mut p = Policy::default();
            if cut == 4 {
                p.fail_register = true;
            } else {
                store.fail(cut, Publication::Uncertain);
            }
            let (leg, peer) = attempt(B, Traffic, &parents, false).await;
            peer.check(decide(&mut store, &view, leg, &mut p), 3, Outcome::Retry)
                .await;
            assert_eq!(p.events.len(), usize::from(cut == 4));
            assert!(p.fenced.len() == 1 && p.sender.is_none());
            let (leg, peer) = attempt(B, Traffic, &parents, false).await;
            peer.check(decide(&mut store, &view, leg, &mut p), 3, Outcome::Retry)
                .await;
            assert_eq!(p.checked.len(), 1);

            store.crash(survives);
            let committed = cut > 2 || (cut == 2 && survives);
            let mut recovered = Policy {
                events: p.events,
                ..Default::default()
            };
            let view = start_view(&mut store, 13).unwrap();
            for retry in [false, true] {
                let (leg, peer) = attempt(B, Traffic, &parents, false).await;
                let answer = decide(&mut store, &view, leg, &mut recovered);
                let c = *recovered.checked.last().unwrap();
                assert!(
                    c.identity
                        == Identity {
                            id: B,
                            cid: sha256(&leaf)
                        }
                );
                assert!(c.predecessor == Some(Identity { id: A, cid: X }));
                let existing = committed || retry;
                assert!(
                    c.status
                        == if existing {
                            Status::Active
                        } else {
                            Status::Moving
                        }
                );
                assert!(
                    recovered.registered.last()
                        == Some(&if existing {
                            Promotion::Existing
                        } else {
                            Promotion::Moved {
                                predecessor: A,
                                successor: B,
                            }
                        })
                );
                assert_eq!(recovered.events, BTreeSet::from([(A, B)]));
                assert_eq!(recovered.cancelled, BTreeSet::from([A]));
                peer.check(answer, 0, Outcome::Traffic(B)).await;
            }
            let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
            peer.check(
                decide(&mut store, &view, leg, &mut recovered),
                1,
                Outcome::Revoked(A),
            )
            .await;
        }
    }
}

#[tokio::test]
async fn migration_fences_only_its_legacy_work_before_ok_even_on_retry() {
    let mut store = Memory::ready();
    migrate(&mut store, A, X, keys(18), 8).unwrap();
    let view = start_view(&mut store, 9).unwrap();
    for first in [true, false] {
        let mut p = Policy {
            legacy: BTreeSet::from([X, Y]),
            issuance: BTreeSet::from([X, Y]),
            fail_register: first,
            ..Default::default()
        };
        let (leg, peer) = attempt(A, Traffic, &keys(18), false).await;
        let reply = decide(&mut store, &view, leg, &mut p);
        assert_eq!(p.legacy, BTreeSet::from([Y]));
        assert_eq!(p.issuance, BTreeSet::from([Y]));
        assert!(
            p.registered
                == [if first {
                    Promotion::Enforced(X)
                } else {
                    Promotion::Existing
                }]
        );
        assert_eq!(p.fenced.len(), usize::from(first));
        inspect(&mut store, 14, |h, _| {
            assert!(!h.permits_legacy(X) && h.permits_legacy(Y));
            Ok(())
        })
        .unwrap();
        if first {
            peer.check(reply, 3, Outcome::Retry).await;
        } else {
            peer.check(reply, 0, Outcome::Traffic(A)).await;
        }
    }
}

#[tokio::test]
async fn move_kind_repairs_unrelated_expiry_durably_before_a_clean_retry() {
    for at in [1, 2, 3] {
        for fail in [true, false] {
            let (mut store, view) = pending();
            promote(&mut store, A, 11).unwrap();
            let ticket = issue(&mut store, B, Y, 12).unwrap();
            commit(&mut store, ticket, keys(30), 12).unwrap();
            let mut p = Policy::default();
            let before = store.writes;
            if fail {
                store.fail(2, Publication::Unpublished);
            }
            let (leg, peer) = attempt(A, Move, &keys(12), false).await;
            let mut n = 0;
            let answer = locked(&mut store, &view, leg, MuxLimits::default(), &mut p, || {
                n += 1;
                Ok(if n == at { 912 } else { 911 })
            })
            .unwrap();
            if fail {
                peer.check(answer, 3, Outcome::Retry).await;
                assert!(p.registered.is_empty() && store.clock.fenced.contains(&B));
                let (leg, peer) = attempt(B, Traffic, &keys(30), false).await;
                peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
                    .await;
            } else {
                peer.check(answer, 0, Outcome::MoveOnly(A)).await;
                assert_eq!(store.writes, before + 3);
            }
            store.crash(false);
            let view = start_view(&mut store, 911).unwrap();
            let after = store.writes;
            let (leg, peer) = attempt(B, Traffic, &keys(30), false).await;
            peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
                .await;
            let (leg, peer) = attempt(A, Move, &keys(12), false).await;
            peer.check(
                decide(&mut store, &view, leg, &mut p),
                0,
                Outcome::MoveOnly(A),
            )
            .await;
            assert_eq!(store.writes, after);
        }
    }
}

#[tokio::test]
async fn expired_candidate_is_fenced_if_late_cleanup_fails() {
    let (mut store, view) = pending();
    store.fail(2, Publication::Unpublished);
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    let mut p = Policy::default();
    let mut times = [909, 909, 910].into_iter();
    let answer = locked(&mut store, &view, leg, MuxLimits::default(), &mut p, || {
        Ok(times.next().unwrap())
    })
    .unwrap();
    peer.check(answer, 2, Outcome::Retry).await;
    assert!(p.registered.is_empty() && store.clock.fenced.contains(&A));
    store.crash(false);
    let view = start_view(&mut store, 909).unwrap();
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    peer.check(decide(&mut store, &view, leg, &mut p), 2, Outcome::Retry)
        .await;
}

#[cfg(all(
    feature = "full-tests",
    any(unix, all(windows, feature = "test-hooks"))
))]
pub(in crate::generations::storage) async fn file_decision(
    home: &HomeFiles,
    inner_held: impl Fn() -> bool,
) {
    use std::sync::{Mutex, MutexGuard};
    struct Guard<'a> {
        _outer: MutexGuard<'a, ()>,
        check: &'a dyn Fn(),
        sender: &'a mut Option<oneshot::Sender<()>>,
    }
    impl AdmissionGuard for Guard<'_> {
        fn authorize(
            &mut self,
            c: Candidate,
            _: &std::collections::BTreeMap<Cid, Cid>,
        ) -> std::result::Result<(), Refusal> {
            (self.check)();
            assert!(c.identity == Identity { id: A, cid: X } && c.status == Status::Migrating);
            Ok(())
        }
        fn still_current(&self) -> bool {
            true
        }
        fn fence(&mut self, _: Candidate) {
            panic!()
        }
        fn register(
            &mut self,
            decision: &Committed,
        ) -> std::result::Result<oneshot::Receiver<()>, Refusal> {
            (self.check)();
            assert!(decision.transition == Promotion::Enforced(X));
            let (tx, rx) = oneshot::channel();
            *self.sender = Some(tx);
            Ok(rx)
        }
    }
    let view = home
        .with_lock(false, |store| {
            migrate(store, A, X, keys(13), 7).unwrap();
            start_view(store, 8).unwrap()
        })
        .unwrap();
    let (leg, peer) = attempt(A, Traffic, &keys(13), true).await;
    let answer = home
        .decide::<_, Policy>(&view, leg, MuxLimits::default(), || {
            panic!("failed screen opened authorization")
        })
        .unwrap();
    peer.check(answer, 2, Outcome::Retry).await;
    let (leg, peer) = attempt(A, Traffic, &keys(13), false).await;
    let answer = home
        .decide::<_, Policy>(&view, leg, MuxLimits::default(), || None)
        .unwrap();
    peer.check(answer, 3, Outcome::Retry).await;
    let outer = Mutex::new(());
    let mut sender = None;
    let check = || assert!(outer.try_lock().is_err() && inner_held());
    let (leg, peer) = attempt(A, Traffic, &keys(13), false).await;
    let answer = home
        .decide(&view, leg, MuxLimits::default(), || {
            assert!(!inner_held());
            Some(Guard {
                _outer: outer.lock().unwrap(),
                check: &check,
                sender: &mut sender,
            })
        })
        .unwrap();
    assert!(outer.try_lock().is_ok() && !inner_held() && sender.is_some());
    home.with_lock(false, |store| {
        inspect(store, 9, |h, _| {
            assert!(!h.permits_legacy(X));
            Ok(())
        })
    })
    .unwrap()
    .unwrap();
    peer.check(answer, 0, Outcome::Traffic(A)).await;
}

#[tokio::test]
async fn authorization_deadline_is_resampled_after_a_durable_cleanup() {
    let (mut store, view) = pending();
    let ticket = issue(&mut store, B, Y, 11).unwrap();
    commit(&mut store, ticket, keys(30), 11).unwrap();
    let mut p = Policy::default();
    let (leg, peer) = attempt(B, Traffic, &keys(30), false).await;
    let mut times = [909, 909, 910, 911, 909].into_iter();
    let before = store.writes;
    let reply = locked(&mut store, &view, leg, MuxLimits::default(), &mut p, || {
        Ok(times.next().unwrap())
    })
    .unwrap();
    peer.check(reply, 2, Outcome::Retry).await;
    assert!(p.checked.len() == 1 && p.registered.is_empty());
    assert_eq!(store.writes, before + 6);
    store.crash(false);
    inspect(&mut store, 909, |home, now| {
        assert_eq!(now, 911);
        assert!(home.keys.is_empty());
        Ok(())
    })
    .unwrap();
}

#[tokio::test]
async fn known_expiry_takes_precedence_over_a_concurrent_ledger_outage() {
    for (end, status) in [(909, 3), (910, 2)] {
        let (mut store, view) = pending();
        let mut p = Policy {
            unavailable: true,
            ..Default::default()
        };
        let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
        let mut n = 0;
        let reply = locked(&mut store, &view, leg, MuxLimits::default(), &mut p, || {
            n += 1;
            Ok(if n < 3 { 909 } else { end })
        })
        .unwrap();
        peer.check(reply, status, Outcome::Retry).await;
        assert!(p.checked.len() == 1 && p.registered.is_empty());
        store.crash(false);
        inspect(&mut store, 909, |h, _| {
            assert_eq!(h.keys.contains_key(&A), end < 910);
            Ok(())
        })
        .unwrap();
    }
}

#[tokio::test]
async fn stale_leg_still_advances_replacement_view_past_expiry() {
    let (mut store, old) = pending();
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    assert!(
        store
            .clock
            .screen(JOURNAL, &old, 909, leg.request())
            .is_ok()
    );
    let current = start_view(&mut store, 909).unwrap();
    let mut p = Policy::default();
    let before = (store.begins, store.writes);
    let reply = locked(&mut store, &old, leg, MuxLimits::default(), &mut p, || {
        Ok(910)
    })
    .unwrap();
    peer.check(reply, 3, Outcome::Retry).await;
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    peer.check(decide(&mut store, &current, leg, &mut p), 2, Outcome::Retry)
        .await;
    assert_eq!(before, (store.begins, store.writes));
    assert!(p.checked.is_empty() && p.registered.is_empty());
}

fn detached(reason: Retirement, survivor: bool) -> Memory {
    use restore_import::{Backup, Binding, Row, Snapshot};
    let mut old = crate::generations::tests::active();
    old.revoke(X, 12).unwrap();
    if survivor {
        old.migrate(B, Y, keys(33)).unwrap();
        old.promote(B, 12).unwrap();
    }
    let mut file: KeyFile = parse(&old.records().unwrap().protected).unwrap();
    let Entry::Tombstone { reason: r, .. } = &mut file.entries[0].1 else {
        panic!()
    };
    *r = reason;
    let source = encode(&file).unwrap();
    let ledger = if survivor {
        vec![Row { cid: Y, digest: Y }]
    } else {
        Vec::new()
    };
    let snapshot = Snapshot {
        history: restore_import::History::Absent,
        binding: Binding {
            jid: JOURNAL,
            operation: [1; 32],
            snapshot: [2; 32],
            revision: [3; 32],
        },
        backup: Backup::Protected(&source),
        ledger: &ledger,
        attested: &|_| true,
    };
    let import = snapshot
        .review()
        .unwrap()
        .apply(&snapshot, if survivor { Some(&[Y]) } else { None }, 12)
        .unwrap();
    let mut memory = Memory::default();
    let history = HistoryFile::read(JOURNAL, &import.records.history).unwrap();
    memory.write_history(&Manifest::Committed(history).bytes().unwrap());
    memory.write_protected(&import.records.protected);
    memory.crash(false);
    memory
}

#[tokio::test]
async fn detached_proofs_can_only_produce_revoked_or_unknown() {
    for reason in [Retirement::Replaced, Retirement::Revoked] {
        let mut store = detached(reason, false);
        let view = start_view(&mut store, 12).unwrap();
        let mut policy = Policy::default();
        for kind in [Move, Traffic] {
            let (leg, peer) = attempt(A, kind, &keys(8), false).await;
            peer.check(
                decide(&mut store, &view, leg, &mut policy),
                1,
                Outcome::Revoked(A),
            )
            .await;
            let (leg, peer) = attempt(A, kind, &keys(10), false).await;
            let before = store.begins;
            peer.check(
                decide(&mut store, &view, leg, &mut policy),
                2,
                Outcome::Retry,
            )
            .await;
            assert_eq!(store.begins, before);
        }
        assert!(policy.checked.is_empty() && policy.registered.is_empty());
    }
}

#[tokio::test]
async fn detached_expiry_late_in_a_locked_decision_fences_until_retry() {
    let mut store = detached(Retirement::Revoked, true);
    let view = start_view(&mut store, 12).unwrap();
    let mut policy = Policy::default();
    store.fail(2, Publication::Unpublished);
    let (leg, peer) = attempt(B, Traffic, &keys(33), false).await;
    let mut times = [RETENTION + 11, RETENTION + 12].into_iter();
    let reply = locked(
        &mut store,
        &view,
        leg,
        MuxLimits::default(),
        &mut policy,
        || Ok(times.next().unwrap()),
    )
    .unwrap();
    peer.check(reply, 3, Outcome::Retry).await;
    assert!(store.clock.fenced.contains(&A));
    let (leg, peer) = attempt(A, Move, &keys(8), false).await;
    peer.check(
        decide(&mut store, &view, leg, &mut policy),
        2,
        Outcome::Retry,
    )
    .await;
    store.crash(false);
    let view = start_view(&mut store, 1).unwrap();
    let (leg, peer) = attempt(B, Traffic, &keys(33), false).await;
    peer.check(
        decide(&mut store, &view, leg, &mut policy),
        0,
        Outcome::Traffic(B),
    )
    .await;
    let file: KeyFile = parse(store.protected.stable.as_ref().unwrap()).unwrap();
    assert_eq!(
        file.entries.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        vec![B]
    );
    assert!(issue(&mut store, A, [23; 32], 12).is_err());
}

#[test]
fn detached_only_never_means_uninitialized() {
    let mut store = detached(Retirement::Replaced, false);
    store.fail(1, Publication::Unpublished);
    assert!(start_view(&mut store, RETENTION + 12).is_err());
    assert!(store.clock.fenced.contains(&A));
    start_view(&mut store, 12).unwrap();
    let bytes = store.history.stable.as_deref().unwrap();
    let Manifest::Committed(h) = Manifest::read(JOURNAL, bytes).unwrap() else {
        panic!()
    };
    assert!(h.rows.is_empty() && h.detached.len() == 1);
    assert!(matches!(
        h.detached[0].1,
        Phase::Purged(Retirement::Replaced, 12)
    ));
    let invalid = Manifest::Prepared {
        previous: None,
        proposed: h,
    }
    .bytes()
    .unwrap();
    assert!(Manifest::read(JOURNAL, &invalid).is_err());
}

#[cfg(all(feature = "full-tests", any(target_os = "linux", target_os = "macos")))]
pub(in crate::generations::storage) async fn backup_admission(
    home: &HomeFiles,
    stale: &ProofView,
    live: &ProofView,
) {
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    let answer = home
        .decide::<_, Policy>(stale, leg, MuxLimits::default(), || panic!("stale view"))
        .unwrap();
    peer.check(answer, 3, Outcome::Retry).await;
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    let mut policy = Policy::default();
    let answer = home
        .with_lock(false, |s| {
            locked(s, live, leg, MuxLimits::default(), &mut policy, || Ok(1))
        })
        .unwrap()
        .unwrap();
    assert!(policy.checked.len() == 1 && policy.checked[0].identity == Identity { id: A, cid: X });
    assert!(policy.registered == [Promotion::Existing]);
    peer.check(answer, 0, Outcome::Traffic(A)).await;
}

#[tokio::test]
async fn lost_leg_after_authorization_cannot_promote() {
    let (mut store, view) = pending();
    let before = store.writes;
    let mut policy = Policy {
        stale: true,
        ..Policy::default()
    };
    let (leg, peer) = attempt(A, Traffic, &keys(12), false).await;
    peer.check(
        decide(&mut store, &view, leg, &mut policy),
        3,
        Outcome::Retry,
    )
    .await;
    assert_eq!(policy.checked.len(), 1);
    assert!(policy.registered.is_empty());
    assert_eq!(store.writes, before);
}

#[cfg(all(windows, feature = "full-tests", feature = "test-hooks"))]
pub(in crate::generations::storage) async fn windows_traffic<'a>(
    files: &HomeFiles,
    acquire: impl FnOnce() -> crate::generations::AdmissionLedger<'a>,
    view: &ProofView,
    id: Id,
    parents: &Parents,
    fault: Option<&'static str>,
    status: u8,
) {
    use crate::generations::AdmissionLedger;
    use solstone_core_journal_io::atomic::run_with_windows_detailed_atomic_faults as faults;

    struct Project<'a> {
        ledger: AdmissionLedger<'a>,
        fault: Option<&'static str>,
        sender: Option<oneshot::Sender<()>>,
        fenced: bool,
    }
    impl Project<'_> {
        fn project(
            &mut self,
            op: impl FnOnce(&AdmissionLedger<'_>) -> Result<()>,
        ) -> std::result::Result<(), Refusal> {
            let result = if let Some(point) = self.fault.take() {
                let (res, seen, _) = faults([(point, 1, 5)], || op(&self.ledger));
                assert!(seen.contains(&point) && res.is_err());
                res
            } else {
                op(&self.ledger)
            };
            result.map_err(|_| Refusal::Unavailable)
        }
    }
    impl AdmissionGuard for Project<'_> {
        fn authorize(
            &mut self,
            c: Candidate,
            transfers: &std::collections::BTreeMap<Cid, Cid>,
        ) -> std::result::Result<(), Refusal> {
            if c.predecessor.is_some() {
                self.ledger
                    .check_successor(c, transfers)
                    .map_err(|_| Refusal::Unavailable)
            } else {
                match self.ledger.permits(c.identity.cid) {
                    Ok(true) => Ok(()),
                    Ok(false) => Err(Refusal::Unknown),
                    Err(_) => Err(Refusal::Unavailable),
                }
            }
        }
        fn pairing(
            &mut self,
            pair: admission::PairProjection<'_>,
        ) -> std::result::Result<(), Refusal> {
            if pair.committed() {
                self.project(|ledger| ledger.pairing(pair))
            } else {
                self.ledger.pairing(pair).map_err(|_| Refusal::Unavailable)
            }
        }
        fn still_current(&self) -> bool {
            self.ledger.current()
        }
        fn fence(&mut self, _: Candidate) {
            self.fenced = true;
        }
        fn retries_projection(&self) -> bool {
            true
        }
        fn register(
            &mut self,
            d: &Committed,
        ) -> std::result::Result<oneshot::Receiver<()>, Refusal> {
            if d.candidate.predecessor.is_some() {
                self.project(|ledger| ledger.project_successor(d))?;
            }
            assert!(self.ledger.permits(d.candidate.identity.cid).unwrap());
            let (tx, rx) = oneshot::channel();
            self.sender = Some(tx);
            Ok(rx)
        }
    }
    let (leg, peer) = attempt(id, Traffic, parents, false).await;
    let (answer, _sender) = {
        let mut policy = Project {
            ledger: acquire(),
            fault,
            sender: None,
            fenced: false,
        };
        let answer = files
            .with_lock(false, |store| {
                locked(store, view, leg, MuxLimits::default(), &mut policy, || {
                    Ok(10)
                })
            })
            .unwrap()
            .unwrap();
        assert!(policy.fault.is_none());
        assert_eq!(policy.sender.is_some(), status == 0);
        assert_eq!(policy.fenced, fault.is_some());
        (answer, policy.sender)
    };
    peer.check(
        answer,
        status,
        if status == 0 {
            Outcome::Traffic(id)
        } else {
            Outcome::Retry
        },
    )
    .await;
}
