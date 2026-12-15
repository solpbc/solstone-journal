// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::generations::sha256;
use crate::ledger::{AuthorizationLedger, ClientEntry, ClientRole};

impl Startup {
    pub(super) fn seed(&self, n: u8) -> [u8; 32] {
        self.issue(n, false, false)
    }
    pub(super) fn issue(&self, n: u8, foreign: bool, invalid: bool) -> [u8; 32] {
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
}
