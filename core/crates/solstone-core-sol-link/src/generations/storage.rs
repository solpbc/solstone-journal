// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Single-file serialization for one journal's SPL/2 identity record.
//! Keep the serialized file owner-only under `link/spl2.json` so encrypted
//! journal backups and restores carry authentic point-in-time state.

use super::*;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use ring::rand::{SecureRandom, SystemRandom};
use rustls::pki_types::CertificateSigningRequestDer;
use x509_parser::{certification_request::X509CertificationRequest, prelude::FromDer};

#[cfg(any(unix, windows))]
pub mod files;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod ledger;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod projection;
pub mod publication;

const VERSION: u8 = 1;
const BAD: Denied = Denied::Unavailable;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StateFile {
    version: u8,
    jid: Id,
    observed: u64,
    rows: Vec<(Id, StoredRow)>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredRow {
    cid: Cid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    origin: Option<Relation>,
    floor: bool,
    phase: Phase,
    secret: StoredSecret,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum StoredSecret {
    Live {
        dev: [u8; 32],
        mig: [u8; 32],
        #[serde(default, skip_serializing_if = "Option::is_none")]
        replay: Option<PendingMove>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        staging: Option<Staging>,
    },
    Tombstone {
        expires: u64,
        d: [u8; 32],
        md: [u8; 32],
        rt: [u8; 32],
        rm: [u8; 32],
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PendingMove {
    parent: Id,
    request: Vec<u8>,
    response: Vec<u8>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Staging {
    label: String,
    platform: Option<String>,
    client_label: Option<String>,
    role: String,
    at: u64,
}

impl Staging {
    fn timestamp(&self) -> Option<String> {
        time::OffsetDateTime::from_unix_timestamp(self.at.try_into().ok()?)
            .ok()?
            .format(&time::format_description::well_known::Rfc3339)
            .ok()
    }

    fn valid_fields(&self, phase: Phase) -> bool {
        let timely = match phase {
            Phase::Provisional(until) => self.at.checked_add(PROVISIONAL) == Some(until),
            Phase::Active => self.at.checked_add(PROVISIONAL).is_some(),
            _ => false,
        };
        timely
            && self.timestamp().is_some()
            && self.role.is_empty()
            && self
                .platform
                .as_deref()
                .is_none_or(|v| crate::pairing_identity::Platform::from_wire(v).is_some())
            && self.client_label.as_ref().is_none_or(|v| {
                (1..=crate::pairing_identity::MAX_CLIENT_LABEL_BYTES).contains(&v.len())
            })
    }
}

fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    serde_json::to_vec(value).map_err(|_| BAD)
}

fn parse<T: for<'de> Deserialize<'de> + Serialize>(bytes: &[u8]) -> Result<T> {
    let value = serde_json::from_slice(bytes).map_err(|_| BAD)?;
    if encode(&value)? != bytes {
        return Err(BAD);
    }
    Ok(value)
}

impl PendingMove {
    fn decode(self, id: Id, cid: Cid, origin: Option<Relation>) -> Result<Receipt> {
        let origin = origin.ok_or(BAD)?;
        let request = MoveRequest::decode(&self.request).ok_or(BAD)?;
        let response = Moved::decode(&self.response).ok_or(BAD)?;
        if self.parent != origin.parent
            || operation_hash(self.parent, request.operation()) != origin.operation_hash
            || response.successor() != id
            || sha256(response.leaf()) != cid
        {
            return Err(BAD);
        }
        let ([], csr) = X509CertificationRequest::from_der(request.csr()).map_err(|_| BAD)? else {
            return Err(BAD);
        };
        let ([], leaf) = x509_parser::parse_x509_certificate(response.leaf()).map_err(|_| BAD)?
        else {
            return Err(BAD);
        };
        let key = csr.certification_request_info.subject_pki.raw;
        if !spl_core::ca::is_ec_p256_spki(key) || leaf.public_key().raw != key {
            return Err(BAD);
        }
        rcgen::CertificateSigningRequestParams::from_der(&CertificateSigningRequestDer::from(
            request.csr(),
        ))
        .map_err(|_| BAD)?;
        Receipt::new(self.parent, request, response).ok_or(BAD)
    }
}

impl StoredRow {
    fn from_row(row: &Row) -> Result<Self> {
        let secret = match &row.secret {
            Secret::Live(keys, receipt) => {
                let replay = if let Some(receipt) = receipt {
                    let parent = row.origin.ok_or(BAD)?.parent;
                    let (request, response) = receipt.protected_wires(parent).ok_or(BAD)?;
                    Some(PendingMove {
                        parent,
                        request,
                        response,
                    })
                } else {
                    None
                };
                StoredSecret::Live {
                    dev: keys.dev,
                    mig: keys.mig,
                    replay,
                    staging: row.staging.clone(),
                }
            }
            Secret::Retired(keys) => {
                let Phase::Retired(_, at) = row.phase else {
                    return Err(BAD);
                };
                StoredSecret::Tombstone {
                    expires: at.checked_add(RETENTION).ok_or(BAD)?,
                    d: keys.d,
                    md: keys.md,
                    rt: keys.rt,
                    rm: keys.rm,
                }
            }
        };
        Ok(Self {
            cid: row.cid,
            origin: row.origin,
            floor: row.floor,
            phase: row.phase,
            secret,
        })
    }

    fn into_row(self, id: Id) -> Result<Row> {
        let (secret, staging) = match (self.phase, self.secret) {
            (
                Phase::Provisional(_) | Phase::Migrating | Phase::Moving(_) | Phase::Active,
                StoredSecret::Live {
                    dev,
                    mig,
                    replay,
                    staging,
                },
            ) => {
                if replay.is_some() != matches!(self.phase, Phase::Moving(_)) {
                    return Err(BAD);
                }
                if let Some(stage) = &staging
                    && (self.origin.is_some() || !stage.valid_fields(self.phase))
                {
                    return Err(BAD);
                }
                let receipt = replay
                    .map(|pending| pending.decode(id, self.cid, self.origin))
                    .transpose()?;
                (
                    Secret::Live(Parents { dev, mig }, receipt.map(Box::new)),
                    staging,
                )
            }
            (
                Phase::Retired(_, at),
                StoredSecret::Tombstone {
                    expires,
                    d,
                    md,
                    rt,
                    rm,
                },
            ) => {
                if at.checked_add(RETENTION) != Some(expires) {
                    return Err(BAD);
                }
                (Secret::Retired(Tombstone { d, md, rt, rm }), None)
            }
            _ => return Err(BAD),
        };
        Ok(Row {
            cid: self.cid,
            origin: self.origin,
            floor: self.floor,
            phase: self.phase,
            secret,
            staging,
        })
    }
}

impl Generations {
    /// Encode one complete checksummed snapshot. Keep the output owner-only.
    pub fn encode_state(&self, observed: u64) -> Result<Vec<u8>> {
        let mut rows = Vec::with_capacity(self.rows.len());
        for (&id, row) in &self.rows {
            rows.push((id, StoredRow::from_row(row)?));
        }
        let state = StateFile {
            version: VERSION,
            jid: self.jid,
            observed,
            rows,
        };
        // Local corruption detector for the owner-only file, not an authenticator.
        encode(&(sha256(&encode(&state)?), state))
    }

    /// Strictly decode and validate one snapshot. Fails closed on any corruption.
    pub fn decode_state(jid: Id, bytes: &[u8]) -> Result<(Self, u64)> {
        let (checksum, file): ([u8; 32], StateFile) = parse(bytes)?;
        if file.version != VERSION || file.jid != jid || sha256(&encode(&file)?) != checksum {
            return Err(BAD);
        }
        let mut state = Self::new(jid);
        for (id, stored) in file.rows {
            let row = stored.into_row(id)?;
            if state.rows.insert(id, row).is_some() {
                return Err(BAD);
            }
        }
        state.validate()?;
        Ok((state, file.observed))
    }

    fn validate(&self) -> Result<()> {
        let mut cids = BTreeSet::new();
        let mut promoted = BTreeSet::new();
        let mut pending = BTreeSet::new();
        let mut visited = BTreeSet::new();
        for (&id, row) in &self.rows {
            if !cids.insert(row.cid) {
                return Err(BAD);
            }
            match row.phase {
                Phase::Migrating if row.floor || row.origin.is_some() => return Err(BAD),
                Phase::Provisional(_) if !row.floor || row.origin.is_some() => return Err(BAD),
                Phase::Moving(_) if !row.floor || row.origin.is_none() => return Err(BAD),
                Phase::Active if !row.floor => return Err(BAD),
                Phase::Retired(reason, at) => {
                    if at.checked_add(RETENTION).is_none() {
                        return Err(BAD);
                    }
                    if row.origin.is_some() && !row.floor {
                        return Err(BAD);
                    }
                    if reason == Retirement::Replaced
                        && row.origin.is_some_and(|origin| !origin.promoted)
                    {
                        return Err(BAD);
                    }
                }
                _ => {}
            }
            if let Some(origin) = row.origin {
                if origin.parent == id || origin.parent_cid == row.cid || !row.floor {
                    return Err(BAD);
                }
                if let Some(parent) = self.rows.get(&origin.parent)
                    && (parent.cid != origin.parent_cid
                        || !parent.floor
                        || parent.origin.is_some_and(|rel| !rel.promoted))
                {
                    return Err(BAD);
                }
                if origin.promoted {
                    if !matches!(row.phase, Phase::Active | Phase::Retired(..))
                        || !promoted.insert(origin.parent)
                    {
                        return Err(BAD);
                    }
                    if let Some(parent) = self.rows.get(&origin.parent)
                        && !matches!(parent.phase, Phase::Retired(..))
                    {
                        return Err(BAD);
                    }
                } else {
                    match row.phase {
                        Phase::Moving(_) => {
                            if !pending.insert(origin.parent) {
                                return Err(BAD);
                            }
                            self.validate_move(row, origin.parent)?;
                        }
                        Phase::Retired(Retirement::Revoked, _) => {}
                        _ => return Err(BAD),
                    }
                }
            }
            let mut path = BTreeSet::new();
            let mut next = Some(id);
            while let Some(key) = next {
                if visited.contains(&key) {
                    break;
                }
                if !path.insert(key) {
                    return Err(BAD);
                }
                next = self
                    .rows
                    .get(&key)
                    .and_then(|entry| entry.origin.map(|o| o.parent));
            }
            visited.append(&mut path);
        }
        // Only a live parent may hold a pending move; an expired retired parent
        // may already have been deleted independently of its promoted successor.
        Ok(())
    }

    fn validate_move(&self, row: &Row, parent: Id) -> Result<()> {
        let Secret::Live(keys, Some(receipt)) = &row.secret else {
            return Err(BAD);
        };
        let (request, _) = receipt.protected_wires(parent).ok_or(BAD)?;
        let request = MoveRequest::decode(&request).ok_or(BAD)?;
        let reply = receipt.response_for(parent, &request).ok_or(BAD)?;
        let (_, parent_keys) = self.active(parent).map_err(|_| BAD)?;
        let derived = reply
            .parents(&request, &parent_keys.mig, &self.jid)
            .ok_or(BAD)?;
        if derived.dev != keys.dev || derived.mig != keys.mig {
            return Err(BAD);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
