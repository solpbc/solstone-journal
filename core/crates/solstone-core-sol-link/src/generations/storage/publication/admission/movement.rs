// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Issue under the same authorization and generation locks as admission.
//! No response escapes a failed publication. Never wait for network I/O here.

use super::*;
use crate::generations::AdmissionLedger;
use spl_core::movement::Receipt;
use tokio::io::{AsyncRead, AsyncWrite};

// A valid cached request and digest alone do not establish the issuer.
pub(super) fn verify_issuer(issuer: &[u8], leaf: &[u8]) -> Result<()> {
    let ([], ca) = x509_parser::parse_x509_certificate(issuer).map_err(|_| BAD)? else {
        return Err(BAD);
    };
    let ([], cert) = x509_parser::parse_x509_certificate(leaf).map_err(|_| BAD)? else {
        return Err(BAD);
    };
    if cert.issuer() != ca.subject()
        || cert.is_ca()
        || !cert
            .extended_key_usage()
            .map_err(|_| BAD)?
            .is_some_and(|e| e.value.client_auth && !e.value.server_auth && !e.value.any)
    {
        return Err(BAD);
    }
    ring::signature::UnparsedPublicKey::new(
        &ring::signature::ECDSA_P256_SHA256_ASN1,
        ca.public_key().subject_public_key.data.as_ref(),
    )
    .verify(
        cert.tbs_certificate.as_ref(),
        cert.signature_value.data.as_ref(),
    )
    .map_err(|_| BAD)
}

impl AdmissionLedger<'_> {
    /// Only the committed journal identity may sign a MOVE_IDENT.
    pub fn move_signer(&self) -> Result<spl_home::JournalSigner> {
        let (_, identity) = self.move_context()?;
        crate::ca::move_signer(identity.ca()).ok_or(BAD)
    }

    /// Run on the blocking worker while the authenticated move leg is live.
    /// The caller drops both guards before responding on that same leg.
    pub fn move_receipt<S: AsyncRead + AsyncWrite + Unpin>(
        &self,
        view: &ProofView,
        leg: &spl_home::MoveExchange<S>,
        active: &dyn Fn() -> bool,
    ) -> Result<Receipt> {
        let (parent, request) = leg.request();
        self.move_at(view, parent, request, active, wall_clock)
    }

    pub(in crate::generations::storage) fn move_at(
        &self,
        view: &ProofView,
        parent: Id,
        request: &MoveRequest,
        active: &dyn Fn() -> bool,
        mut time: impl FnMut() -> Result<u64>,
    ) -> Result<Receipt> {
        if !active() {
            return Err(BAD);
        }
        let (files, identity) = self.move_context()?;
        files.with_lock(|store| {
            let now = time()?;
            view::current(store, view, now)?;
            let (mut home, _) = recover(store, now, false)?;
            let refresh = std::cell::Cell::new(true);
            let result = (|| {
                let mut sample = |store: &mut _, home: &mut Generations| {
                    at_decision(store, home, parent, &mut time).map_err(|_| {
                        refresh.set(false);
                        BAD
                    })
                };
                let now = sample(store, &mut home)?;
                let fresh = home.retry(parent, request, now)?.is_none();
                let cid = home.rows.get(&parent).ok_or(BAD)?.cid;
                let authorized = || self.permits(cid).is_ok_and(|ok| ok) && active();
                if !authorized() {
                    return Err(BAD);
                }
                if fresh {
                    let leaf = crate::ca::move_leaf(identity.ca(), request.csr())
                        .ok_or(Denied::Ineligible)?;
                    let mut id = [0; 16];
                    let mut nonce = [0; 32];
                    let rng = SystemRandom::new();
                    rng.fill(&mut id).map_err(|_| BAD)?;
                    rng.fill(&mut nonce).map_err(|_| BAD)?;
                    if self.permits(sha256(&leaf))? || !authorized() {
                        return Err(BAD);
                    }
                    let now = sample(store, &mut home)?;
                    // Expiry cleanup can outlive the leg.
                    if !self.current() || !active() {
                        return Err(BAD);
                    }
                    home.stage_move(parent, request.clone(), id, nonce, &leaf, now)?;
                    publish(store, &home, now).map_err(|_| {
                        refresh.set(false);
                        BAD
                    })?;
                }
                let leaf = home
                    .retry(parent, request, now)?
                    .and_then(|r| r.response_for(parent, request))
                    .ok_or(BAD)?
                    .leaf();
                verify_issuer(identity.certificate_der(), leaf)?;
                if self.permits(sha256(leaf))? || !authorized() {
                    return Err(BAD);
                }
                // On `fresh == true`, `publish` already synced the file and
                // directory atomically. On `fresh == false` retries, no extra
                // directory barrier is issued beyond the original publish.
                if !self.current() || !active() {
                    return Err(BAD);
                }
                // Resample after the last blocking identity check.
                let now = sample(store, &mut home)?;
                let receipt = home.retry(parent, request, now)?.ok_or(BAD)?;
                let response = receipt
                    .response_for(parent, request)
                    .and_then(Moved::wire)
                    .ok_or(BAD)?;
                let moved = Moved::decode(&response).ok_or(BAD)?;
                if !active() {
                    return Err(BAD);
                }
                Receipt::new(parent, request.clone(), moved).ok_or(BAD)
            })();
            if refresh.get() {
                store.clock().refresh(home);
            }
            result
        })?
    }
}
