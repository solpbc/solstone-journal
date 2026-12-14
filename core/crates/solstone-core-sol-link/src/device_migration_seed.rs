// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Read only unfinished pre-upgrade operations under authorization.
use super::*;
use crate::{
    committed::{CommittedIdentity, load_committed_identity_bound},
    generations::{Cid, restore_import::ledger::seed_inventory},
};
use solstone_core_journal_io::{self as io, FlatDirectory, whole_journal_restore::TargetUse};
use std::{ffi::OsStr, os::unix::fs::MetadataExt};

const OFF: MigrationError = MigrationError {
    reason: Code::MigrationStateUnavailable,
};

pub(super) fn verify_child(
    home: &CommittedIdentity,
    record: &OperationRecord,
) -> Result<Cid, MigrationError> {
    let child = record.issued_cid.as_deref().ok_or(OFF)?;
    let pem = record.issued_pem.as_deref().ok_or(OFF)?;
    let pairing = record.pairing.as_ref().ok_or(OFF)?;
    let (rest, leaf) = parse_x509_pem(pem.as_bytes()).map_err(|_| OFF)?;
    let cid = certificate_digest(child).ok_or(OFF)?;
    let request: RekeyRequest = serde_json::from_slice(&record.raw_body).map_err(|_| OFF)?;
    if record.previous_cid != record.caller_cid
        || !rest.is_empty()
        || leaf.label != "CERTIFICATE"
        || spl_core::ca::sha256(&leaf.contents) != cid
        || pairing["fingerprint"] != child
        || pairing["client_cert"] != pem
        || pairing["instance_id"] != home.instance_id()
        || request.operation_id != record.operation_id
        || request.protocol_version != 1
        || !(1..=80).contains(&request.device_label.trim().len())
        || !(1..=MAX_CLIENT_LABEL_BYTES).contains(&request.client_label.len())
        || Platform::from_wire(&request.platform).is_none()
    {
        return Err(OFF);
    }
    // Verify the CSR signature and require the signed leaf to use the
    // requested key. This is provenance, not admission or a renewal.
    CertificateSigningRequestParams::from_pem(&request.csr).map_err(|_| OFF)?;
    let (_, csr) = parse_x509_pem(request.csr.as_bytes()).map_err(|_| OFF)?;
    let ([], csr) = X509CertificationRequest::from_der(&csr.contents).map_err(|_| OFF)? else {
        return Err(OFF);
    };
    let ([], cert) = x509_parser::parse_x509_certificate(&leaf.contents).map_err(|_| OFF)? else {
        return Err(OFF);
    };
    let ([], ca) = x509_parser::parse_x509_certificate(home.certificate_der()).map_err(|_| OFF)?
    else {
        return Err(OFF);
    };
    if cert.is_ca()
        || cert.issuer() != ca.subject()
        || !cert
            .extended_key_usage()
            .map_err(|_| OFF)?
            .is_some_and(|e| e.value.client_auth)
        || !spl_core::ca::is_ec_p256_spki(cert.public_key().raw)
        || cert.public_key().raw != csr.certification_request_info.subject_pki.raw
        || cert
            .subject()
            .iter_common_name()
            .next()
            .and_then(|cn| cn.as_str().ok())
            != Some(request.device_label.trim())
    {
        return Err(OFF);
    }
    ring::signature::UnparsedPublicKey::new(
        &ring::signature::ECDSA_P256_SHA256_ASN1,
        ca.public_key().subject_public_key.data.as_ref(),
    )
    .verify(
        cert.tbs_certificate.as_ref(),
        cert.signature_value.data.as_ref(),
    )
    .map_err(|_| OFF)?;
    Ok(cid)
}

fn child(parent: &FlatDirectory, name: &str) -> Result<Option<FlatDirectory>, MigrationError> {
    if parent.observe(OsStr::new(name)).map_err(|_| OFF)?.is_none() {
        return Ok(None);
    }
    parent
        .descend_normal(Path::new(name))
        .map(Some)
        .map_err(|_| OFF)
}

pub(super) fn read(
    dir: &FlatDirectory,
    name: &OsStr,
) -> Result<Option<io::FileObservation>, MigrationError> {
    let Some(record) = io::read_observed_file(dir, name).map_err(|_| OFF)? else {
        return Ok(None);
    };
    let file = dir.open_regular_file(&record.entry).map_err(|_| OFF)?;
    if file.metadata().map_err(|_| OFF)?.nlink() != 1 {
        return Err(OFF);
    }
    Ok(Some(record))
}

fn records<T: serde::de::DeserializeOwned>(
    base: &FlatDirectory,
    name: &str,
    id: fn(&T) -> &str,
) -> Result<Vec<T>, MigrationError> {
    let Some(dir) = child(base, name)? else {
        return Ok(Vec::new());
    };
    let mut entries = io::list_flat_directory(&dir, usize::MAX)
        .map_err(|_| OFF)?
        .ok_or(OFF)?;
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    let mut rows = Vec::new();
    for entry in entries {
        let file = read(&dir, &entry.name)?.ok_or(OFF)?;
        if file.entry != entry {
            return Err(OFF);
        }
        // An interrupted publication is never a checkpoint. Skip only
        // same-directory candidates, after verifying the regular file.
        if io::is_publication_candidate_name(&entry.name) {
            continue;
        }
        let row = serde_json::from_slice(&file.bytes).map_err(|_| OFF)?;
        if !valid_uuid(id(&row))
            || entry.name.to_str() != Some(format!("{}.json", id(&row)).as_str())
        {
            return Err(OFF);
        }
        rows.push(row);
    }
    dir.revalidate().map_err(|_| OFF)?;
    Ok(rows)
}

/// The checked rekey path must validate the same record directories
/// as first installation, including decisions that determine order.
pub(super) fn checked_records(target: &TargetUse) -> Result<MigrationRecords, MigrationError> {
    let root = target.root();
    root.revalidate_canonical_binding().map_err(|_| OFF)?;
    let link = FlatDirectory::open(&root, Path::new("link")).map_err(|_| OFF)?;
    let Some(base) = child(&link, RECORD_DIR)? else {
        return Ok(MigrationRecords::default());
    };
    let mut out = MigrationRecords {
        operations: records(&base, OPERATION_DIR, |r: &OperationRecord| &r.operation_id)?,
        decisions: records(&base, DECISION_DIR, |r: &DecisionRecord| &r.decision_id)?,
    };
    out.operations.sort_by_key(|r| r.order);
    out.decisions.sort_by_key(|r| r.order);
    base.revalidate().map_err(|_| OFF)?;
    link.revalidate().map_err(|_| OFF)?;
    root.revalidate_canonical_binding().map_err(|_| OFF)?;
    Ok(out)
}

/// Caller holds the authorization sidecar and excludes migration writers.
pub(crate) fn pending_rekeys(
    target: &TargetUse,
    instance: [u8; 16],
    link: &FlatDirectory,
) -> Result<Vec<(Cid, Cid)>, MigrationError> {
    let root = target.root();
    let Some(base) = child(link, RECORD_DIR)? else {
        return Ok(Vec::new());
    };
    let mut operations = records(&base, OPERATION_DIR, |r: &OperationRecord| &r.operation_id)?;
    operations.retain(|op| op.checkpoint == OperationCheckpoint::CertRecorded);
    if operations.is_empty() {
        return Ok(Vec::new());
    }
    operations.sort_by_key(|op| op.order);
    let decisions = records(&base, DECISION_DIR, |r: &DecisionRecord| &r.decision_id)?;
    let home = load_committed_identity_bound(&root).map_err(|_| OFF)?;
    let ledger = read(link, OsStr::new("authorized_clients.json"))?.ok_or(OFF)?;
    let entries = seed_inventory(instance, &ledger.bytes).map_err(|_| OFF)?;
    let mut edges = Vec::new();
    for record in &operations {
        let issuer = certificate_digest(&record.caller_cid).ok_or(OFF)?;
        if !entries.contains(&issuer) {
            continue;
        }
        let child = verify_child(&home, record)?;
        // An earlier writer could remove a row before advancing Prepared.
        if decisions.iter().any(|r| {
            r.replaced_cid == record.issued_cid
                && (!entries.contains(&child) || r.checkpoint != DecisionCheckpoint::Prepared)
        }) {
            continue;
        }
        if edges.iter().any(|&(_, seen)| seen == child) {
            return Err(OFF);
        }
        edges.push((issuer, child));
    }
    base.revalidate().map_err(|_| OFF)?;
    link.revalidate().map_err(|_| OFF)?;
    Ok(edges)
}
