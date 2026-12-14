// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

fn settle(copy: &mut CopyLease<'_>, op: Digest) {
    #[cfg(unix)]
    {
        let plan = fresh(op);
        if !copy.copy_permitted(plan) {
            copy.prepare_stage(plan, None).unwrap();
        }
        copy.accept_publication(plan).unwrap();
    }
    #[cfg(windows)]
    let _ = op;
    copy.finish(done()).unwrap();
}

#[test]
fn retains_exclusion_through_changed_journal_and_restart() {
    fixture(|d, path| {
        assert!(d.admit(Clean).is_err());
        assert!(d.resume(A).is_err());
        assert!(d.begin(First, [0; 32]).is_err());
        assert!(!path.exists());
        let read = d.admit(First).unwrap();
        assert!(read.current());
        assert_eq!(format!("{read:?}"), "Admission([redacted])");
        assert!(d.begin(Clean, A).is_err());
        drop(read);
        assert!(d.admit(First).is_err());
        assert!(d.admit(Clean).unwrap().current());
        let link = d.journal.canonical_path().join("link");
        assert!(!link.exists());
        let copy = d.begin(Clean, A).unwrap();
        assert_eq!(format!("{copy:?}"), "CopyLease([redacted])");
        assert!(d.resume(A).is_err());
        assert!(d.admit(Clean).is_err());
        assert!(d.begin(Clean, B).is_err());
        fs::create_dir(&link).unwrap();
        fs::write(link.join("state.json"), "incoming-journal").unwrap();
        assert!(copy.current());
        drop(copy);
        let old = fs::read(path.join(RECEIPT)).unwrap();
        assert_eq!(old, Phase::Pending(A).bytes(d.expected_target).unwrap());
        assert!(d.admit(Clean).is_err());
        assert!(d.resume(B).is_err());
        assert!(d.begin(First, A).is_err());
        #[cfg(unix)]
        let old = {
            let mut copy = d.resume(A).unwrap();
            copy.prepare_stage(fresh(A), None).unwrap();
            fs::read(path.join(RECEIPT)).unwrap()
        };
        for outcome in [
            Outcome {
                degraded: true,
                ..done()
            },
            Outcome {
                integrity_verified: false,
                ..done()
            },
            Outcome {
                reconciled: false,
                ..done()
            },
            Outcome {
                helpers_drained: false,
                ..done()
            },
        ] {
            let mut copy = d.resume(A).unwrap();
            #[cfg(unix)]
            copy.accept_publication(fresh(A)).unwrap();
            assert!(copy.finish(outcome).is_err());
            assert_eq!(fs::read(path.join(RECEIPT)).unwrap(), old);
            assert!(!copy.current() && d.resume(A).is_err());
            assert!(copy.finish(done()).is_err());
        }
        assert_eq!(fs::read(path.join(RECEIPT)).unwrap(), old);
        settle(&mut d.resume(A).unwrap(), A);
        assert!(d.resume(A).is_err());
        assert!(d.begin(Complete(A), A).is_err());
        assert!(d.admit(Complete(A)).unwrap().current());
        settle(&mut d.begin(Complete(A), B).unwrap(), B);
        assert!(d.admit(Complete(A)).is_err());
        assert!(d.resume(A).is_err());
        assert!(d.admit(Complete(B)).unwrap().current());
    })
}

#[test]
fn missing_partial_and_corrupt_evidence_stays_closed() {
    for name in [LOCK, RECEIPT, "both", "bytes"] {
        fixture(|d, path| {
            drop(d.begin(First, A).unwrap());
            match name {
                "both" => fs::remove_dir_all(&path).unwrap(),
                "bytes" => {
                    let mut bad = fs::read(path.join(RECEIPT)).unwrap();
                    bad[0] ^= 1;
                    fs::write(path.join(RECEIPT), bad).unwrap()
                }
                _ => fs::remove_file(path.join(name)).unwrap(),
            }
            assert!(d.resume(A).is_err());
            assert!(d.begin(Clean, A).is_err());
            assert!(d.admit(Clean).is_err());
            if name != "both" {
                assert!(d.admit(First).is_err());
                assert!(d.begin(First, B).is_err());
                assert_eq!(path.join(LOCK).exists(), name != LOCK);
                assert_eq!(path.join(RECEIPT).exists(), name != RECEIPT);
            } else {
                let expected = Destination {
                    authorized: &|i| matches!(i, Intent::Resume(A)),
                    ..d
                };
                assert!(expected.admit(First).is_err());
                assert!(expected.begin(First, B).is_err());
                assert!(!path.exists());
            }
        })
    }
}

#[test]
fn helper_cleanup_holds_lock_without_copy_authority() {
    fixture(|d, path| {
        let mut copy = d.begin(First, A).unwrap();
        #[cfg(unix)]
        copy.prepare_stage(fresh(A), None).unwrap();
        let hold = copy.helper_hold().unwrap();
        let old = fs::read(path.join(RECEIPT)).unwrap();
        std::thread::scope(|s| {
            let (release, drain) = std::sync::mpsc::channel();
            s.spawn(move || {
                drain.recv().unwrap();
                drop(hold)
            });
            assert!(copy.finish(done()).is_err());
            drop(copy);
            assert!(d.resume(A).is_err());
            assert!(d.admit(Clean).is_err());
            assert_eq!(old, fs::read(path.join(RECEIPT)).unwrap());
            release.send(()).unwrap();
        });
        let only_resume = Destination {
            authorized: &|intent| intent == Intent::Resume(A),
            ..d
        };
        assert!(only_resume.resume(A).unwrap().finish(done()).is_err());
        assert_eq!(old, fs::read(path.join(RECEIPT)).unwrap());
        settle(&mut d.resume(A).unwrap(), A);
    })
}

#[test]
fn prior_complete_cannot_authorize_an_outstanding_copy() {
    fixture(|d, path| {
        let record = path.join(RECEIPT);
        settle(&mut d.begin(First, A).unwrap(), A);
        let previous = fs::read(&record).unwrap();
        drop(d.begin(Complete(A), B).unwrap());
        let pending = fs::read(&record).unwrap();
        fs::write(&record, &previous).unwrap();
        let recovering = Destination {
            authorized: &|intent| intent == Intent::Resume(B),
            ..d
        };
        assert!(recovering.resume(B).is_err());
        assert!(recovering.admit(Complete(A)).is_err());
        assert!(recovering.begin(Complete(A), B).is_err());
        assert_eq!(fs::read(&record).unwrap(), previous);
        fs::write(&record, pending).unwrap();
        settle(&mut d.resume(B).unwrap(), B);
        let latest = fs::read(&record).unwrap();
        let settled = Destination {
            authorized: &|intent| intent == Intent::Admit(Complete(B)),
            ..d
        };
        assert!(settled.begin(Complete(B), A).is_err());
        assert!(settled.resume(A).is_err());
        fs::write(&record, &previous).unwrap();
        assert!(settled.admit(Complete(B)).is_err());
        assert_eq!(fs::read(&record).unwrap(), previous);
        fs::write(&record, &latest).unwrap();
        assert!(settled.admit(Complete(B)).unwrap().current());
        assert_eq!(fs::read(&record).unwrap(), latest);
    })
}

#[test]
fn pending_encoding_preserves_the_original_destination_record() {
    let bytes = Phase::Pending(A).bytes([2; 32]).unwrap();
    assert_eq!(&bytes[..14], b"spl-restore-v1");
    assert_eq!(&bytes[14..46], &[2; 32]);
    assert_eq!(bytes[46], 1);
    assert_eq!(&bytes[47..79], &[17; 32]);
    assert_eq!(
        bytes[79..]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        "64c613cf2437f6b1952ebb1b5f8a0cec6d97dfebfdd67dd61d56323c500a97c4"
    );
}
