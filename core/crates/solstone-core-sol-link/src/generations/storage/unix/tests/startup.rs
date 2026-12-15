// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::sha256;
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};
use io::whole_journal_restore::{TargetRestoreHold, TargetUse, begin_target_use_bound};
use serde_json::json;

struct Startup {
    f: Fixture,
    home: HomeFiles,
    witness: JournalRoot,
    target: TargetUse,
}

impl Startup {
    fn new() -> Self {
        let f = Fixture::new();
        let root = Arc::new(retained(&f.journal, false).unwrap());
        let witness = f.account.with_file_name("witness");
        fs::create_dir(&witness).unwrap();
        mode(&witness, 0o700);
        fs::create_dir(f.journal.join("config")).unwrap();
        fs::write(f.journal.join("config/journal.json"), br#"{"extra":[1]}"#).unwrap();
        Self {
            home: f.home(),
            f,
            witness: retained(&witness, true).unwrap(),
            target: begin_target_use_bound(root).unwrap(),
        }
    }
    fn start(&self, first: bool) -> Result<tx::ProofView> {
        self.home
            .start_installed(&self.target, &self.witness, first, &|| true, |ready| {
                ready().then_some(()).ok_or(BAD)
            })
    }
    fn outside(&self) -> PathBuf {
        self.witness.canonical_path().join(&self.home.name)
    }
    fn config(&self) -> PathBuf {
        self.f.journal.join("config/journal.json")
    }
    fn seed(&self, n: u8) -> [u8; 32] {
        self.issue(n, false, false)
    }
    fn issue(&self, n: u8, foreign: bool, invalid: bool) -> [u8; 32] {
        let cid = |bytes: [u8; 32]| {
            format!(
                "sha256:{}",
                bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
            )
        };
        let caller = cid(X);
        let root = self.target.root();
        let identity = load_committed_identity_bound(&root).unwrap();
        let jid = identity.instance_id();
        if n == 1 {
            AuthorizationLedger::new(&self.f.journal)
                .add(ClientEntry::new(
                    &caller,
                    "Device",
                    "2026-12-12",
                    jid,
                    ClientRole::Roleless,
                ))
                .unwrap();
        }
        let key = rcgen::KeyPair::generate().unwrap();
        let csr = rcgen::CertificateParams::default()
            .serialize_request(&key)
            .unwrap()
            .pem()
            .unwrap();
        let other = foreign.then(|| crate::ca::generate_ca().unwrap());
        let issued =
            crate::ca::sign_csr(other.as_ref().unwrap_or(identity.ca()), &csr, "Device").unwrap();
        let pem = issued.pem();
        let leaf = x509_parser::pem::parse_x509_pem(pem.as_bytes()).unwrap().1;
        let child = sha256(&leaf.contents);
        let op = format!("123e4567-e89b-42d3-a456-4266141740{n:02}");
        let body = if invalid {
            vec![]
        } else {
            serde_json::to_vec(&json!({
            "protocol_version":1,"operation_id":op,"csr":csr,"device_label":"Device","client_label":"Migration client","platform":"ios"
        })).unwrap()
        };
        let record = json!({
            "caller_cid":caller,"operation_id":op,"raw_body":body,
            "issued_pem":pem,"issued_cid":cid(child),"previous_cid":caller,
            "pairing":{"fingerprint":cid(child),"client_cert":pem,"instance_id":jid},
            "checkpoint":"cert_recorded","generation":1,"order":n
        });
        let dir = self.f.journal.join("link/device-migrations/operations");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{op}.json")), record.to_string()).unwrap();
        child
    }
    fn interrupted(&self) {
        *self.home.interrupt_protected.lock().unwrap() = Some(true);
        assert!(self.start(true).is_err());
        assert!(self.outside().exists());
        assert!(self.start(false).is_err());
        self.home
            .with_lock(false, |s| tx::initialize(s, 1))
            .unwrap()
            .unwrap();
    }
}

#[test]
fn only_exact_ordered_seed_prefixes_resume_before_recovery() {
    for survives in [true, false] {
        for wrong in [true, false] {
            let f = Startup::new();
            let a = f.seed(1);
            let b = f.seed(2);
            f.interrupted();
            *f.home.interrupt_protected.lock().unwrap() = Some(survives);
            f.home
                .with_lock(false, |s| {
                    assert_eq!(
                        tx::legacy_issue(s, X, if wrong { b } else { a }, 1),
                        Err(tx::Failure::Uncertain)
                    );
                })
                .unwrap();
            let history = f.f.lineage().join(HISTORY);
            let before = fs::read(&history).unwrap();
            let candidate = f.f.lineage().join(".tmp_123_2.tmp");
            fs::write(&candidate, b"").unwrap();
            mode(&candidate, 0o600);
            if wrong {
                assert!(f.start(true).is_err());
                assert_eq!(fs::read(&history).unwrap(), before);
                assert!(candidate.exists());
                continue;
            }
            let view = f.start(true).unwrap();
            assert!(!candidate.exists());
            f.home
                .with_lock(false, |s| {
                    tx::inspect_legacy(s, &view, 2, |g| {
                        for id in [a, b] {
                            let edge = g.history.rekeys.get(&id).unwrap();
                            assert!(edge.issuer == X && edge.pending);
                        }
                    })
                    .unwrap();
                    tx::revoke(s, X, 3).unwrap();
                })
                .unwrap();
            drop(view);
            let next = f.start(true).unwrap();
            f.home
                .with_lock(false, |s| {
                    tx::inspect_legacy(s, &next, 4, |g| {
                        assert!([X, a, b].into_iter().all(|id| !g.permits_legacy(id)));
                    })
                    .unwrap();
                })
                .unwrap();
        }
    }
}

#[test]
fn first_installation_preserves_settings_and_requires_both_names_on_every_start() {
    for missing in [
        "history",
        "keys",
        "both",
        "witness",
        "lock",
        "marker",
        "config",
        "version",
        "corrupt",
        "alias",
        "permissions",
    ] {
        let f = Startup::new();
        assert!(f.start(false).is_err());
        assert!(!f.outside().exists() && !f.f.lineage().exists());
        drop(f.start(true).unwrap());
        let config: serde_json::Value =
            serde_json::from_slice(&fs::read(f.config()).unwrap()).unwrap();
        assert_eq!(config, json!({"extra":[1],"spl_backup_version":1}));
        let history = f.f.lineage().join(HISTORY);
        match missing {
            "both" => {
                fs::remove_file(&history).unwrap();
                fs::remove_file(f.f.keys()).unwrap();
            }
            "history" => fs::remove_file(&history).unwrap(),
            "keys" => fs::remove_file(f.f.keys()).unwrap(),
            "witness" => fs::remove_file(f.outside()).unwrap(),
            "lock" => fs::remove_file(f.f.lineage().join(LOCK)).unwrap(),
            "marker" => fs::remove_file(f.f.lineage().join(installation::UPGRADE)).unwrap(),
            "config" => fs::remove_file(f.config()).unwrap(),
            "version" => fs::write(f.config(), b"{}").unwrap(),
            "corrupt" => fs::write(&history, b"{").unwrap(),
            "alias" => fs::hard_link(f.outside(), f.f.account.join("other")).unwrap(),
            "permissions" => mode(&f.outside(), 0o644),
            _ => unreachable!(),
        }
        for first in [true, false] {
            assert!(f.start(first).is_err(), "{missing}");
        }
    }
}

#[test]
fn restored_or_failed_recovery_never_returns_a_view_or_reseeds() {
    let f = Startup::new();
    assert!(
        f.home
            .start_installed(&f.target, &f.witness, true, &|| true, |_| Err(BAD))
            .is_err()
    );
    let late = f.seed(1);
    let next = f.start(false).unwrap();
    f.home
        .with_lock(false, |s| {
            tx::inspect_legacy(s, &next, 4, |g| {
                assert!(!g.history.rekeys.contains_key(&late))
            })
            .unwrap();
        })
        .unwrap();
    drop(next);
    let mut hold = None;
    let result = f
        .home
        .start_installed(&f.target, &f.witness, false, &|| true, |ready| {
            assert!(ready());
            hold = Some(TargetRestoreHold::acquire(f.target.root()).unwrap());
            assert!(!ready());
            Ok(())
        });
    assert!(result.is_err());
    drop(hold);
    drop(f.start(false).unwrap());
}

#[test]
fn config_sync_and_grant_are_required_before_first_marker() {
    for at in 0..3 {
        let f = Startup::new();
        marker::FAIL_SYNC.set(Some(at));
        assert!(f.start(true).is_err());
        assert!(marker::FAIL_SYNC.get().is_none());
        assert!(!f.outside().exists() && !f.f.lineage().exists());
        assert!(
            f.home
                .start_installed(&f.target, &f.witness, true, &|| false, |_| panic!())
                .is_err()
        );
        drop(f.start(true).unwrap());
    }
}

#[test]
fn reject_foreign_issuance_and_missing_request_before_seeding() {
    for (foreign, invalid) in [(true, false), (false, true)] {
        let f = Startup::new();
        f.issue(1, foreign, invalid);
        assert!(f.start(true).is_err());
        assert!(!f.f.keys().exists() && !f.f.lineage().join(HISTORY).exists());
    }
}

#[test]
fn replacement_intent_excludes_missing_child_and_aliases_are_not_absence() {
    for alias in [
        "none",
        "decisions",
        "operations",
        "device-migrations",
        "authorized_clients.json",
        "file",
    ] {
        let f = Startup::new();
        let child = f.seed(1);
        let link = f.f.journal.join("link");
        let base = link.join("device-migrations");
        let decisions = base.join("decisions");
        fs::create_dir(&decisions).unwrap();
        let id = "123e4567-e89b-42d3-a456-426614174099";
        let cid = |bytes: [u8; 32]| {
            format!(
                "sha256:{}",
                bytes.iter().map(|b| format!("{b:02x}")).collect::<String>()
            )
        };
        let file = decisions.join(format!("{id}.json"));
        fs::write(
            &file,
            json!({
                "caller_cid":cid(Y),"decision_id":id,"raw_body":[],"choice":"replace_device",
                "replaced_cid":cid(child),"checkpoint":"prepared","order":2
            })
            .to_string(),
        )
        .unwrap();
        if alias == "none" {
            let view = f.start(true).unwrap();
            f.home
                .with_lock(false, |s| {
                    tx::inspect_legacy(s, &view, 1, |g| {
                        assert!(!g.history.rekeys.contains_key(&child))
                    })
                })
                .unwrap()
                .unwrap();
            continue;
        }
        let path = match alias {
            "file" => file,
            "operations" | "decisions" => base.join(alias),
            _ => link.join(alias),
        };
        let real = link.join("saved");
        fs::rename(&path, &real).unwrap();
        if alias == "decisions" {
            symlink(link.join("missing"), &path).unwrap();
        } else {
            symlink(real, &path).unwrap();
        }
        assert!(f.start(true).is_err(), "{alias}");
        assert!(!f.f.keys().exists() && !f.f.lineage().join(HISTORY).exists());
    }
}

#[test]
fn first_install_checks_ordered_issuance_before_publishing_settings() {
    for valid in [false, true] {
        let f = Startup::new();
        let child = f.seed(1);
        let cid = format!(
            "sha256:{}",
            child.iter().map(|b| format!("{b:02x}")).collect::<String>()
        );
        let identity = load_committed_identity_bound(&f.target.root()).unwrap();
        AuthorizationLedger::new(&f.f.journal)
            .add(ClientEntry::new(
                &cid,
                "Second",
                "2026-12-12",
                identity.instance_id(),
                ClientRole::Roleless,
            ))
            .unwrap();
        if !valid {
            let path = f.f.journal.join(
                "link/device-migrations/operations/123e4567-e89b-42d3-a456-426614174001.json",
            );
            let mut op: serde_json::Value =
                serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            op["caller_cid"] = json!(cid);
            op["previous_cid"] = json!(cid);
            fs::write(path, serde_json::to_vec(&op).unwrap()).unwrap();
        }
        let before = fs::read(f.config()).unwrap();
        let result = f
            .home
            .install_first(&f.target, &f.witness, &|| true, |_| Ok(()));
        if valid {
            assert!(result.is_ok());
            assert!(f.start(false).is_ok());
        } else {
            assert_eq!(result.err(), Some(crate::generations::Denied::Ineligible));
            assert!(fs::read(f.config()).unwrap() == before);
            assert!(!f.outside().exists());
            assert!(!f.f.account.join(&f.home.name).exists());
            assert!(!f.f.journal.join("link/spl2").exists());
        }
    }
}
