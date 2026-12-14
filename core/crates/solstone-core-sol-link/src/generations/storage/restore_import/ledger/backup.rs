// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The encrypted snapshot authenticates the bytes. A record alone can
//! neither establish provenance nor authorize any returning device.
use super::*;

pub const MARKER: &str = "spl_backup_version";
pub const FORMAT: u8 = 1;

pub fn marked(settings: &[u8]) -> Result<bool> {
    serde_json::from_slice::<UniqueJson>(settings).map_err(|_| BAD)?;
    let fields: BTreeMap<String, &RawValue> = serde_json::from_slice(settings).map_err(|_| BAD)?;
    match fields.get(MARKER) {
        None => Ok(false),
        Some(token) if serde_json::from_str::<u8>(token.get()).ok() == Some(FORMAT) => Ok(true),
        _ => Err(BAD),
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Consistency {
    version: u8,
    jid: Id,
    protected: Digest,
    ledger: Option<Digest>,
}

impl Consistency {
    fn new(jid: Id, protected: &[u8], ledger: Option<&[u8]>) -> Self {
        Self {
            version: FORMAT,
            jid,
            protected: sha256(protected),
            ledger: ledger.map(sha256),
        }
    }
}

/// Supplied by a complete authenticated directory listing. A failed
/// read, ambiguous path or unknown artifact is never evidence of absence.
#[derive(Clone, Copy)]
pub enum Artifacts<'a> {
    Absent,
    Present {
        protected: &'a [u8],
        consistency: &'a [u8],
    },
}

pub struct Selected<'a> {
    pub snapshot: Digest,
    pub jid: Id,
    pub settings: &'a [u8],
    pub ledger: Option<&'a [u8]>,
    pub artifacts: Artifacts<'a>,
}

impl<'a> Selected<'a> {
    /// The caller must independently attest the selected tree, including
    /// required settings and positive absence of each omitted path.
    pub fn verify(&self, attested: &dyn Fn(&Self) -> bool) -> Result<Backup<'a>> {
        if self.snapshot == [0; 32] || !attested(self) {
            return Err(BAD);
        }
        let backup = match (marked(self.settings)?, self.artifacts) {
            (false, Artifacts::Absent) => Backup::VerifiedLegacy,
            (
                true,
                Artifacts::Present {
                    protected,
                    consistency,
                },
            ) => {
                if consistency.len() > 1024
                    || parse::<Consistency>(consistency)?
                        != Consistency::new(self.jid, protected, self.ledger)
                {
                    return Err(BAD);
                }
                Backup::Protected(protected)
            }
            _ => return Err(BAD),
        };
        let rows = inventory(self.jid, self.ledger)?.rows;
        check_rows(self.jid, &rows, backup)?;
        if !attested(self) {
            return Err(BAD);
        }
        Ok(backup)
    }

    pub fn matches(&self, image: &Image<'_>, attested: &dyn Fn(&Self) -> bool) -> bool {
        self.snapshot == image.binding.snapshot
            && self.jid == image.binding.jid
            && self.ledger == image.ledger
            && match (self.verify(attested), image.backup) {
                (Ok(Backup::VerifiedLegacy), Backup::VerifiedLegacy) => true,
                (Ok(Backup::Protected(a)), Backup::Protected(b)) => a == b,
                _ => false,
            }
    }
}

// Only the current recovered home can vouch for negative history. A
// tombstone in the protected file cannot identify a stale certificate.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(in crate::generations::storage) fn prepare(
    home: &Generations,
    protected: &[u8],
    ledger: Option<&[u8]>,
) -> Result<Vec<u8>> {
    let rows = inventory(home.jid, ledger)?.rows;
    let (eligible, _, _) = check_rows(home.jid, &rows, Backup::Protected(protected))?;
    let live: BTreeSet<_> = home
        .history
        .rows
        .values()
        .filter(|r| matches!(r.phase, Phase::Active | Phase::Migrating))
        .map(|r| r.cid)
        .collect();
    if !live.is_subset(&eligible)
        || eligible
            .iter()
            .any(|cid| !live.contains(cid) && !home.permits_legacy(*cid))
    {
        return Err(BAD);
    }
    encode(&Consistency::new(home.jid, protected, ledger))
}

#[cfg(all(test, feature = "full-tests"))]
mod tests;
