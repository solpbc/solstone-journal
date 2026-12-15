// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Each cut loses the process clock, retained files and transaction lock.
use super::*;
use crate::generations::tests::{B, check};
use spl_core::proof::{Outcome, ProofKind};
use std::io::Write;
use std::process::{Command, Stdio};

const CHILD: &str = "SOLSTONE_TEST_NTFS_RESTART";
const OBSERVED: i32 = 37;
const OTHER: [u8; 32] = [72; 32];
const LEGACY_CONTROL: [u8; 32] = [73; 32];

fn run_child(f: &Fixture, phase: &str) {
    let module = module_path!().split_once("::").unwrap().1;
    let name = format!("{module}::removal_across_process_restart");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &name, "--nocapture"])
        .env(CHILD, "1")
        .current_dir(f.journal.parent().unwrap())
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let end = std::time::Instant::now() + Duration::from_secs(60);
    let sent = {
        let mut input = child.stdin.take().unwrap();
        writeln!(input, "{phase}").and_then(|()| input.write_all(&f.jid))
    };
    while sent.is_ok() && std::time::Instant::now() < end {
        match child.try_wait() {
            Ok(Some(status)) => {
                assert_eq!(status.code(), Some(OBSERVED), "{phase}");
                return;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => break,
        }
    }
    child
        .kill()
        .unwrap_or_else(|_| panic!("cannot stop restart helper at {phase}"));
    let reap = std::time::Instant::now() + Duration::from_secs(5);
    while child.try_wait().expect("reap restart helper").is_none() {
        assert!(std::time::Instant::now() < reap, "cannot reap {phase}");
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("restart helper failed or timed out at {phase}");
}

// Never unwind through the store after a cut. The parent must observe
// the exact status, so even a child selecting zero tests fails this test.
fn process() -> ! {
    let mut phase = String::new();
    let mut input = std::io::stdin().lock();
    use std::io::BufRead;
    input.read_line(&mut phase).unwrap();
    let mut jid = [0; 16];
    input.read_exact(&mut jid).unwrap();
    let base = std::env::current_dir().unwrap().canonicalize().unwrap();
    let home = HomeFiles::open(&base.join("journal"), &base.join("account"), jid).unwrap();
    let phase = phase.trim();
    // Keep both legacy authorizations on disk even after revocation. A
    // restored ledger cannot override the independent generation store.
    let journal = base.join("journal");
    let id = load_committed_identity_bound(&home.root).unwrap();
    use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
    for (cid, label) in [(Y, "Legacy"), (LEGACY_CONTROL, "Control")] {
        let hex: String = cid.iter().map(|b| format!("{b:02x}")).collect();
        let fp = format!("sha256:{hex}");
        if phase == "seed" {
            AuthorizationLedger::new(&journal)
                .add(ClientEntry::new(
                    &fp,
                    label,
                    "2026-01-01T00:00:00Z",
                    id.instance_id(),
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        assert!(AuthorizationLedger::new(&journal).is_authorized(&fp));
    }
    home.with_lock(phase == "seed", |s| {
        match phase {
            "seed" => {
                tx::initialize(s, 1).unwrap();
                for (id, cid, seed) in [(A, X, 9), (B, OTHER, 15)] {
                    let ticket = tx::issue(s, id, cid, 5).unwrap();
                    tx::commit(s, ticket, keys(seed), 6).unwrap();
                    tx::promote(s, id, 7).unwrap();
                }
                verify(s, false, false, 7);
            }
            "prepare" => failed_write(s, 3, HISTORY, tx::Failure::NoWrite),
            "credentials" => failed_write(s, 4, KEYS, tx::Failure::Uncertain),
            "finalize" => failed_write(s, 5, HISTORY, tx::Failure::Uncertain),
            "remove" => {
                verify(s, false, false, 7);
                tx::revoke(s, X, 12).unwrap();
                tx::revoke(s, Y, 13).unwrap();
            }
            "reopen-credentials" => failed_read(s, 1, KEYS),
            "reopen-history" => failed_read(s, 2, HISTORY),
            "prior" => verify(s, false, false, 12),
            "proposed" => verify(s, true, false, 12),
            "removed" => verify(s, true, true, 13),
            _ => panic!("unknown cut"),
        }
        std::process::exit(OBSERVED)
    })
    .unwrap();
    unreachable!()
}

fn verify(s: &mut WindowsRecords<'_>, removed: bool, legacy_removed: bool, expected: u64) {
    tx::inspect(s, 2, |home, now| {
        assert_eq!(now, expected);
        assert_eq!(home.active(A).is_ok(), !removed);
        assert!(home.active(B).is_ok());
        check(
            home,
            A,
            &keys(9),
            ProofKind::Traffic,
            now,
            if removed {
                Outcome::Revoked(A)
            } else {
                Outcome::Traffic(A)
            },
        );
        check(
            home,
            B,
            &keys(15),
            ProofKind::Traffic,
            now,
            Outcome::Traffic(B),
        );
        assert!(!home.permits_legacy(X));
        assert_eq!(home.permits_legacy(Y), !legacy_removed);
        assert!(home.permits_legacy(LEGACY_CONTROL));
        Ok(())
    })
    .unwrap()
}

fn assert_failed_file(s: &WindowsRecords<'_>, leaf: &str) {
    let file = Held::capture(&s.dir, leaf).unwrap().unwrap();
    assert_eq!(io::atomic::take_failed_ntfs_flush(), Some(file.id));
}

fn failed_write(s: &mut WindowsRecords<'_>, n: usize, leaf: &str, expected: tx::Failure) {
    assert!(io::atomic::take_failed_ntfs_flush().is_none());
    let (result, _, moves) = faults([("ntfs-writable", n, 5)], || tx::revoke(s, X, 12));
    assert_eq!(result.err(), Some(expected));
    assert_eq!(moves, n - 2);
    assert_failed_file(s, leaf);
}

fn failed_read(s: &mut WindowsRecords<'_>, n: usize, leaf: &str) {
    assert!(io::atomic::take_failed_ntfs_flush().is_none());
    let (result, _, moves) = faults([("ntfs-writable", n, 5)], || {
        tx::inspect(s, 30, |_, _| -> Result<()> { panic!("unconfirmed view") })
    });
    assert!(result.is_err());
    assert_eq!(moves, 0);
    assert_failed_file(s, leaf);
}

#[test]
fn removal_across_process_restart() {
    if std::env::var_os(CHILD).is_some() {
        process()
    }
    for (phase, outcome) in [
        ("prepare", "prior"),
        ("credentials", "proposed"),
        ("finalize", "proposed"),
    ] {
        let f = Fixture::new();
        for step in ["seed", phase, outcome] {
            run_child(&f, step)
        }
    }
    let f = Fixture::new();
    for step in [
        "seed",
        "remove",
        "reopen-credentials",
        "reopen-history",
        "removed",
    ] {
        run_child(&f, step)
    }
}
