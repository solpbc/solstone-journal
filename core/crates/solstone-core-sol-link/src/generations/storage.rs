// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Paired local records. Only protected bytes enter the encrypted journal backup.
//! Loading a backup without its local history is a different operation.

use super::*;
use ring::rand::{SecureRandom, SystemRandom};
use rustls::pki_types::CertificateSigningRequestDer;
use x509_parser::{certification_request::X509CertificationRequest, prelude::FromDer};

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod projection;
pub mod publication;
pub mod restore_import;
#[cfg(unix)]
pub mod unix;
#[cfg(windows)]
pub mod windows;

enum Binding {
    New,
    History,
    Both,
}

fn candidate(name: &str) -> bool {
    if !solstone_core_journal_io::is_publication_candidate_name(std::ffi::OsStr::new(name)) {
        return false;
    }
    let Some((pid, seq)) = name
        .strip_prefix(".tmp_")
        .and_then(|s| s.strip_suffix(".tmp"))
        .and_then(|s| s.split_once('_'))
    else {
        return false;
    };
    pid.parse::<u32>().is_ok_and(|n| n.to_string() == pid)
        && seq.parse::<u64>().is_ok_and(|n| n.to_string() == seq)
}

const VERSION: u8 = 1;
const BAD: Denied = Denied::Unavailable;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HistoryFile {
    version: u8,
    jid: Id,
    revision: Id,
    digest: [u8; 32],
    observed: u64,
    rows: Vec<(Id, Record)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    detached: Vec<(Id, Phase)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    confirmed: Option<BTreeSet<Cid>>,
    removed: Vec<Cid>,
    rekeys: Vec<(Cid, Rekey)>,
    successors: Vec<(Cid, Cid)>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyFile {
    version: u8,
    jid: Id,
    revision: Id,
    entries: Vec<(Id, Entry)>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Entry {
    Live {
        cid: Cid,
        floor: bool,
        phase: Phase,
        dev: [u8; 32],
        mig: [u8; 32],
        replay: Option<PendingMove>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        staging: Option<serde_json::Value>,
    },
    Tombstone {
        reason: Retirement,
        at: u64,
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

// Only the protected half carries names. Decode them separately so a
// malformed hint cannot prevent retiring an otherwise intact generation.
#[derive(Serialize, Deserialize)]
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

    fn valid(&self, phase: Phase, wall: u64) -> bool {
        let timely = match phase {
            Phase::Provisional(until) => {
                wall >= self.at && self.at.checked_add(PROVISIONAL) == Some(until)
            }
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

/// Keep both files owner-only. Only protected bytes belong under link/.
pub struct Records {
    pub history: Vec<u8>,
    pub protected: Vec<u8>,
}

impl fmt::Debug for Records {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Records([redacted])")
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

impl HistoryFile {
    // Detect corruption of the sole surviving removal or operation digest.
    // This checksum is local to the owner-only store, not an authenticator.
    fn checked_bytes(&self) -> Result<Vec<u8>> {
        encode(&(sha256(&encode(self)?), self))
    }

    fn read(jid: Id, bytes: &[u8]) -> Result<Self> {
        let (checksum, history): ([u8; 32], Self) = parse(bytes)?;
        if history.version != VERSION
            || history.jid != jid
            || sha256(&encode(&history)?) != checksum
        {
            return Err(BAD);
        }
        Ok(history)
    }
}

impl Entry {
    fn from_secret(
        history: &Lineage,
        id: Id,
        secret: &Secret,
        staging: Option<&Staging>,
    ) -> Result<Self> {
        match secret {
            Secret::Live(keys, receipt) => {
                let row = history.rows.get(&id).ok_or(BAD)?;
                let replay = if let Some(receipt) = receipt {
                    let parent = row.origin.as_ref().ok_or(BAD)?.parent;
                    let (request, response) = receipt.protected_wires(parent).ok_or(BAD)?;
                    Some(PendingMove {
                        parent,
                        request,
                        response,
                    })
                } else {
                    None
                };
                Ok(Self::Live {
                    cid: row.cid,
                    floor: row.floor,
                    phase: row.phase,
                    dev: keys.dev,
                    mig: keys.mig,
                    replay,
                    staging: staging
                        .map(serde_json::to_value)
                        .transpose()
                        .map_err(|_| BAD)?,
                })
            }
            Secret::Retired(keys) => {
                let Phase::Retired(reason, at) = history.phase(id).ok_or(BAD)? else {
                    return Err(BAD);
                };
                Ok(Self::Tombstone {
                    reason,
                    at,
                    expires: at.checked_add(RETENTION).ok_or(BAD)?,
                    d: keys.d,
                    md: keys.md,
                    rt: keys.rt,
                    rm: keys.rm,
                })
            }
        }
    }

    fn into_secret(self, id: Id, history: &Lineage) -> Result<Secret> {
        match self {
            Self::Live {
                cid,
                floor,
                phase,
                dev,
                mig,
                replay,
                staging,
            } => {
                let row = history.rows.get(&id).ok_or(BAD)?;
                if (staging.is_some()
                    && (row.origin.is_some()
                        || !matches!(phase, Phase::Provisional(_) | Phase::Active)))
                    || row.phase != phase
                    || row.cid != cid
                    || row.floor != floor
                    || !matches!(
                        phase,
                        Phase::Provisional(_) | Phase::Migrating | Phase::Moving(_) | Phase::Active
                    )
                    || replay.is_some() != matches!(phase, Phase::Moving(_))
                {
                    return Err(BAD);
                }
                let receipt = replay.map(|pending| pending.decode(id, row)).transpose()?;
                Ok(Secret::Live(Parents { dev, mig }, receipt.map(Box::new)))
            }
            Self::Tombstone {
                reason,
                at,
                expires,
                d,
                md,
                rt,
                rm,
            } => {
                if history.phase(id) != Some(Phase::Retired(reason, at))
                    || at.checked_add(RETENTION) != Some(expires)
                {
                    return Err(BAD);
                }
                Ok(Secret::Retired(Tombstone { d, md, rt, rm }))
            }
        }
    }
}

impl PendingMove {
    fn decode(self, id: Id, row: &Record) -> Result<Receipt> {
        let origin = row.origin.as_ref().ok_or(BAD)?;
        let request = MoveRequest::decode(&self.request).ok_or(BAD)?;
        let response = Moved::decode(&self.response).ok_or(BAD)?;
        if self.parent != origin.parent
            || operation_hash(self.parent, request.operation()) != origin.operation_hash
            || response.successor() != id
            || sha256(response.leaf()) != row.cid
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

impl Generations {
    /// Always allocate a fresh revision, including on a keyless change.
    pub fn records(&self) -> Result<Records> {
        let mut revision = [0; 16];
        SystemRandom::new().fill(&mut revision).map_err(|_| BAD)?;
        let mut entries = Vec::with_capacity(self.keys.len());
        for (&id, secret) in &self.keys {
            entries.push((
                id,
                Entry::from_secret(&self.history, id, secret, self.staged.get(&id))?,
            ));
        }
        let protected = encode(&KeyFile {
            version: VERSION,
            jid: self.jid,
            revision,
            entries,
        })?;
        let history = HistoryFile {
            version: VERSION,
            jid: self.jid,
            revision,
            digest: sha256(&protected),
            observed: 0,
            rows: self
                .history
                .rows
                .iter()
                .map(|(&id, &row)| (id, row))
                .collect(),
            detached: self
                .history
                .detached
                .iter()
                .map(|(&id, &phase)| (id, phase))
                .collect(),
            confirmed: self.history.confirmed.clone(),
            removed: self.history.removed.iter().copied().collect(),
            rekeys: self.history.rekeys.iter().map(|(&c, &r)| (c, r)).collect(),
            successors: self
                .history
                .successors
                .iter()
                .map(|(&c, &r)| (c, r))
                .collect(),
        }
        .checked_bytes()?;
        Ok(Records { history, protected })
    }

    /// Load the committed pair only. The writer must publish cleanup before
    /// admission when a deadline has passed.
    pub fn load_records(jid: Id, records: &Records, now: u64) -> Result<Self> {
        let history = HistoryFile::read(jid, &records.history)?;
        if history.digest != sha256(&records.protected) {
            return Err(BAD);
        }
        let file: KeyFile = parse(&records.protected)?;
        if file.version != VERSION || file.jid != jid || file.revision != history.revision {
            return Err(BAD);
        }
        let mut state = Self::new(jid);
        for (id, row) in history.rows {
            if state.history.rows.insert(id, row).is_some() {
                return Err(BAD);
            }
        }
        for (id, phase) in history.detached {
            if state.history.detached.insert(id, phase).is_some() {
                return Err(BAD);
            }
        }
        state.history.confirmed = history.confirmed;
        for cid in history.removed {
            if !state.history.removed.insert(cid) {
                return Err(BAD);
            }
        }
        for (cid, rekey) in history.rekeys {
            if state.history.rekeys.insert(cid, rekey).is_some() {
                return Err(BAD);
            }
        }
        for (cid, successor) in history.successors {
            if state.history.successors.insert(cid, successor).is_some() {
                return Err(BAD);
            }
        }
        let mut invalid = Vec::new();
        for (id, entry) in file.entries {
            if let Entry::Live {
                phase,
                staging: Some(value),
                ..
            } = &entry
            {
                match serde_json::from_value::<Staging>(value.clone()) {
                    Ok(stage) if stage.valid(*phase, now) => {
                        state.staged.insert(id, stage);
                    }
                    _ => invalid.push(id),
                }
            }
            let secret = entry.into_secret(id, &state.history)?;
            if state.keys.insert(id, secret).is_some() {
                return Err(BAD);
            }
        }
        state.validate()?;
        for id in invalid {
            state.discard(id);
        }
        state.expire(now.max(history.observed));
        Ok(state)
    }

    fn discard(&mut self, id: Id) {
        self.history
            .rows
            .get_mut(&id)
            .expect("validated pairing")
            .phase = Phase::Unknown;
        self.staged.remove(&id);
        self.keys.remove(&id);
    }

    fn validate(&self) -> Result<()> {
        self.history.validate_succession()?;
        for (&id, &phase) in &self.history.detached {
            let (Phase::Retired(_, at) | Phase::Purged(_, at)) = phase else {
                return Err(BAD);
            };
            if at.checked_add(RETENTION).is_none()
                || self.history.rows.contains_key(&id)
                || matches!(phase, Phase::Retired(..)) != self.keys.contains_key(&id)
            {
                return Err(BAD);
            }
        }
        let mut current = BTreeSet::new();
        let mut operations = BTreeSet::new();
        let mut promoted = BTreeSet::new();
        let mut replaced = BTreeSet::new();
        let mut pending = BTreeSet::new();
        let mut superseded = BTreeSet::new();
        let mut migration_roots = BTreeSet::new();
        let mut visited = BTreeSet::new();
        for (&id, row) in &self.history.rows {
            let required = !matches!(
                row.phase,
                Phase::Unknown | Phase::Omitted | Phase::Issued | Phase::Purged(..)
            );
            if required != self.keys.contains_key(&id) {
                return Err(BAD);
            }
            let removed = self.history.removed.contains(&row.cid);
            if !self.history.allowed(row.cid)
                && !matches!(row.phase, Phase::Omitted | Phase::Unknown)
            {
                return Err(BAD);
            }
            // Only superseded pending migrations can share a certificate.
            if row.phase == Phase::Unknown && !row.floor {
                superseded.insert(row.cid);
            } else if !current.insert(row.cid) {
                return Err(BAD);
            }
            if let Some(origin) = &row.origin {
                if !row.floor || !operations.insert((origin.parent, origin.operation_hash)) {
                    return Err(BAD);
                }
                let parent = self.history.rows.get(&origin.parent).ok_or(BAD)?;
                if !parent.floor
                    || parent.origin.is_some_and(|relation| !relation.promoted)
                    || !matches!(
                        parent.phase,
                        Phase::Active | Phase::Omitted | Phase::Retired(..) | Phase::Purged(..)
                    )
                    || (self.history.removed.contains(&parent.cid) && !removed)
                {
                    return Err(BAD);
                }
                if origin.promoted {
                    if !matches!(
                        row.phase,
                        Phase::Active | Phase::Omitted | Phase::Retired(..) | Phase::Purged(..)
                    ) || !promoted.insert(origin.parent)
                    {
                        return Err(BAD);
                    }
                } else {
                    match row.phase {
                        Phase::Moving(_) => {
                            if !pending.insert(origin.parent) {
                                return Err(BAD);
                            }
                            self.validate_move(id, origin.parent)?;
                        }
                        Phase::Unknown
                        | Phase::Retired(Retirement::Revoked, _)
                        | Phase::Purged(Retirement::Revoked, _) => {}
                        _ => return Err(BAD),
                    }
                }
            } else if matches!(
                row.phase,
                Phase::Migrating
                    | Phase::Active
                    | Phase::Omitted
                    | Phase::Retired(..)
                    | Phase::Purged(..)
            ) {
                migration_roots.insert(row.cid);
            }
            match row.phase {
                Phase::Migrating if row.floor || removed => return Err(BAD),
                Phase::Moving(_) if row.origin.is_none() => return Err(BAD),
                Phase::Issued | Phase::Active | Phase::Moving(_) | Phase::Provisional(_)
                    if !row.floor || removed =>
                {
                    return Err(BAD);
                }
                Phase::Retired(reason, at) | Phase::Purged(reason, at) => {
                    if reason == Retirement::Replaced && row.floor {
                        replaced.insert(id);
                    }
                    if at.checked_add(RETENTION).is_none()
                        || (reason == Retirement::Revoked && !removed)
                    {
                        return Err(BAD);
                    }
                }
                _ => {}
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
                    .history
                    .rows
                    .get(&key)
                    .ok_or(BAD)?
                    .origin
                    .as_ref()
                    .map(|o| o.parent);
            }
            visited.append(&mut path);
        }
        // Every MOVE replacement has exactly one promoted child, even when
        // revoked or purged. Superseded migrations never stand alone.
        if promoted != replaced || !superseded.is_subset(&migration_roots) {
            return Err(BAD);
        }
        Ok(())
    }

    fn validate_move(&self, id: Id, parent: Id) -> Result<()> {
        let Some(Secret::Live(keys, Some(receipt))) = self.keys.get(&id) else {
            return Err(BAD);
        };
        let (request, _) = receipt.protected_wires(parent).ok_or(BAD)?;
        let request = MoveRequest::decode(&request).ok_or(BAD)?;
        let reply = receipt.response_for(parent, &request).ok_or(BAD)?;
        let derived = reply
            .parents(
                &request,
                &self.active(parent).map_err(|_| BAD)?.mig,
                &self.jid,
            )
            .ok_or(BAD)?;
        if derived.dev != keys.dev || derived.mig != keys.mig {
            return Err(BAD);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
