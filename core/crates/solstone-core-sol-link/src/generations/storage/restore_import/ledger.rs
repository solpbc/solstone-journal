// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Plan from the complete authenticated files. The ordinary ledger's
//! ClientEntry projection cannot reproduce all pairing or future metadata.

use super::*;
use crate::{
    device_migration::{certificate_digest, valid_uuid},
    ledger::CERT_KIND,
};
use serde_json::value::RawValue;

type Digest = [u8; 32];

/// Verify the complete original snapshot, including positive evidence
/// for absent files, the destination, operation and current clock bounds.
pub struct Image<'a> {
    pub target: Digest,
    pub binding: Binding,
    pub history: History,
    pub ledger: Option<&'a [u8]>,
    pub backup: Backup<'a>,
    pub now: u64,
    pub high_water: u64,
    pub attested: &'a dyn Fn(&Image<'_>) -> bool,
}

pub struct Reviewed {
    input: Digest,
    review: Review,
}

/// Only a proposed publication. It cannot independently authorize a copy
/// or admission. The decision digest is stable across revision allocation
/// and expiry. Verify the exact output bytes separately on publication.
pub struct Proposed {
    decision: Digest,
    ledger: Option<Vec<u8>>,
    records: Records,
}

impl fmt::Debug for Proposed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Proposed([redacted])")
    }
}

impl Proposed {
    pub fn decision(&self) -> Digest {
        self.decision
    }
    pub fn ledger(&self) -> Option<&[u8]> {
        self.ledger.as_deref()
    }
    pub fn records(&self) -> &Records {
        &self.records
    }
}

struct Inventory<'a> {
    rows: Vec<Row>,
    raw: Vec<(Option<Cid>, &'a RawValue)>,
}

// Traverse the complete document under the ordinary JSON depth limit.
// Reject duplicate keys and the private map tag serde_json::Value can
// interpret as embedded JSON. Raw slices below preserve reviewed bytes.
struct UniqueJson;

impl<'de> serde::de::Visitor<'de> for UniqueJson {
    type Value = UniqueJson;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unique fields")
    }
    fn visit_map<M: serde::de::MapAccess<'de>>(
        self,
        mut map: M,
    ) -> std::result::Result<Self, M::Error> {
        let mut seen = BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if key == "$serde_json::private::RawValue" || !seen.insert(key) {
                return Err(serde::de::Error::custom("ambiguous field"));
            }
            map.next_value::<UniqueJson>()?;
        }
        Ok(self)
    }
    fn visit_seq<S: serde::de::SeqAccess<'de>>(
        self,
        mut seq: S,
    ) -> std::result::Result<Self, S::Error> {
        while seq.next_element::<UniqueJson>()?.is_some() {}
        Ok(self)
    }
    fn visit_str<E>(self, _: &str) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_u64<E>(self, _: u64) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_i64<E>(self, _: i64) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_f64<E>(self, _: f64) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_bool<E>(self, _: bool) -> std::result::Result<Self, E> {
        Ok(self)
    }
    fn visit_unit<E>(self) -> std::result::Result<Self, E> {
        Ok(self)
    }
}
impl<'de> Deserialize<'de> for UniqueJson {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        d.deserialize_any(UniqueJson)
    }
}

pub mod backup;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn seed_inventory(jid: Id, bytes: &[u8]) -> Result<BTreeSet<Cid>> {
    let mut ids = BTreeSet::new();
    for row in inventory(jid, Some(bytes))?.rows {
        if !ids.insert(row.cid) {
            return Err(BAD);
        }
    }
    Ok(ids)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn omit_retired(
    jid: Id,
    bytes: &[u8],
    retired: &BTreeSet<Cid>,
) -> Result<Option<Vec<u8>>> {
    let inventory = inventory(jid, Some(bytes))?;
    let kept: Vec<_> = inventory
        .raw
        .iter()
        .filter_map(|(cid, raw)| cid.is_none_or(|c| !retired.contains(&c)).then_some(*raw))
        .collect();
    if kept.len() == inventory.raw.len() {
        return Ok(None);
    }
    encode(&kept).map(Some)
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(feature = "test-hooks", all(test, feature = "full-tests"))
))]
pub(in crate::generations::storage) fn move_fingerprint(
    jid: Id,
    bytes: &[u8],
    old: Cid,
    new: Cid,
) -> Result<Vec<u8>> {
    let ids = seed_inventory(jid, bytes)?;
    if !ids.contains(&old) || ids.contains(&new) {
        return Err(BAD);
    }
    let rows = inventory(jid, Some(bytes))?;
    let mut raw: Vec<_> = rows.raw.iter().map(|(_, r)| *r).collect();
    let index = rows
        .raw
        .iter()
        .position(|(cid, _)| *cid == Some(old))
        .ok_or(BAD)?;
    // Preserve all unknown fields and numeric tokens, even on the moved row.
    let mut fields: BTreeMap<String, &RawValue> =
        serde_json::from_str(raw[index].get()).map_err(|_| BAD)?;
    let digest = new.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let fingerprint =
        serde_json::value::to_raw_value(&format!("sha256:{digest}")).map_err(|_| BAD)?;
    fields.insert("fingerprint".into(), &fingerprint);
    let updated = serde_json::value::to_raw_value(&fields).map_err(|_| BAD)?;
    raw[index] = &updated;
    encode(&raw)
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    any(feature = "test-hooks", all(test, feature = "full-tests"))
))]
pub(in crate::generations::storage) fn pair_row(
    jid: Id,
    ledger: Option<&[u8]>,
    cid: Cid,
    entry: crate::ledger::ClientEntry,
    repair: bool,
) -> Result<Option<Vec<u8>>> {
    let bytes = ledger.unwrap_or(b"[]");
    let ids = seed_inventory(jid, bytes)?;
    let rows = inventory(jid, Some(bytes))?;
    let value = crate::ledger::paired_row(bytes, entry).ok_or(BAD)?;
    if ids.contains(&cid) {
        let row = rows
            .raw
            .iter()
            .find(|(key, _)| *key == Some(cid))
            .ok_or(BAD)?
            .1;
        if !repair
            || serde_json::from_str::<serde_json::Value>(row.get()).map_err(|_| BAD)? != value
        {
            return Err(BAD);
        }
        return Ok(None);
    }
    let added = serde_json::value::to_raw_value(&value).map_err(|_| BAD)?;
    let mut raw: Vec<_> = rows.raw.iter().map(|(_, r)| *r).collect();
    raw.push(&added);
    let changed = encode(&raw)?;
    if !seed_inventory(jid, &changed)?.contains(&cid) {
        return Err(BAD);
    }
    Ok(Some(changed))
}

fn inventory(jid: Id, ledger: Option<&[u8]>) -> Result<Inventory<'_>> {
    let raw: Vec<&RawValue> = match ledger {
        None => Vec::new(),
        Some(bytes) => {
            serde_json::from_slice::<UniqueJson>(bytes).map_err(|_| BAD)?;
            serde_json::from_slice(bytes).map_err(|_| BAD)?
        }
    };
    let mut inventory = Inventory {
        rows: Vec::new(),
        raw: Vec::with_capacity(raw.len()),
    };
    let identity = jid.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for object in raw {
        let fields: BTreeMap<String, &RawValue> =
            serde_json::from_str(object.get()).map_err(|_| BAD)?;
        let text = |name: &str| {
            let token = fields.get(name).ok_or(BAD)?;
            serde_json::from_str::<String>(token.get()).map_err(|_| BAD)
        };
        let cid = if fields.contains_key("kind") && text("kind")? != CERT_KIND {
            None
        } else {
            let instance = text("instance_id")?;
            if !valid_uuid(&instance) || instance.replace('-', "") != identity {
                return Err(BAD);
            }
            let cid = certificate_digest(&text("fingerprint")?).ok_or(BAD)?;
            inventory.rows.push(Row {
                cid,
                digest: sha256(object.get().as_bytes()),
            });
            Some(cid)
        };
        inventory.raw.push((cid, object));
    }
    Ok(inventory)
}

impl<'a> Image<'a> {
    fn inspect(&self) -> Result<(Digest, Inventory<'a>)> {
        if self.target == [0; 32]
            || matches!(self.history,History::Surviving{target,..} if target!=self.target)
            || !(self.attested)(self)
        {
            return Err(BAD);
        }
        let input = sha256(&encode(&(
            "spl-restore-input-v1",
            self.target,
            self.binding,
            self.history,
            self.ledger.map(sha256),
            match self.backup {
                Backup::VerifiedLegacy => None,
                Backup::Protected(bytes) => Some(sha256(bytes)),
            },
        ))?);
        Ok((input, inventory(self.binding.jid, self.ledger)?))
    }

    pub fn review(&self) -> Result<Reviewed> {
        let (input, inventory) = self.inspect()?;
        let review = Snapshot {
            binding: self.binding,
            history: self.history,
            ledger: &inventory.rows,
            backup: self.backup,
            attested: &|_| (self.attested)(self),
        }
        .review()?;
        Ok(Reviewed { input, review })
    }

    pub fn reconcile(&self, staged: Staged) -> Result<Proposed> {
        self.plan(|_, snapshot, now| staged.reconcile(snapshot, now))
    }

    fn plan(
        &self,
        apply: impl FnOnce(Digest, &Snapshot<'_>, u64) -> Result<Import>,
    ) -> Result<Proposed> {
        let (input, inventory) = self.inspect()?;
        let snapshot = Snapshot {
            binding: self.binding,
            history: self.history,
            ledger: &inventory.rows,
            backup: self.backup,
            attested: &|_| (self.attested)(self),
        };
        let Import {
            authorized,
            records,
        } = apply(input, &snapshot, self.now.max(self.high_water))?;
        let decision = sha256(&encode(&("spl-restore-choice-v1", input, &authorized))?);
        let ledger = match self.ledger {
            None => None,
            Some(original) => {
                let keep: Vec<_> = inventory
                    .raw
                    .iter()
                    .filter_map(|(cid, object)| {
                        cid.is_none_or(|c| authorized.contains(&c))
                            .then_some(*object)
                    })
                    .collect();
                Some(if keep.len() == inventory.raw.len() {
                    original.to_vec()
                } else {
                    encode(&keep)?
                })
            }
        };
        if !(self.attested)(self) {
            return Err(BAD);
        }
        Ok(Proposed {
            decision,
            ledger,
            records,
        })
    }
}

impl Reviewed {
    pub fn eligible(&self) -> &BTreeSet<Cid> {
        self.review.eligible()
    }
    pub fn apply(self, image: &Image<'_>, selection: Option<&[Cid]>) -> Result<Proposed> {
        image.plan(|input, snapshot, now| {
            if input != self.input {
                return Err(BAD);
            }
            self.review.apply(snapshot, selection, now)
        })
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests;
