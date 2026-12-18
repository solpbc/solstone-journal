// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Raw-JSON helpers for `link/authorized_clients.json` so projections preserve
//! unknown fields and exact numeric tokens written by newer clients.

use super::*;
use crate::{
    device_migration::{certificate_digest, valid_uuid},
    ledger::CERT_KIND,
};
use serde_json::value::RawValue;

struct Inventory<'a> {
    // Every certificate row, and whether it names this journal's id.
    cids: Vec<(Cid, bool)>,
    raw: Vec<(Option<Cid>, &'a RawValue)>,
}

// Traverse the complete document under serde_json's depth limit, rejecting
// duplicate keys and the private RawValue map tag.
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

/// Every listed certificate, each at most once. The value is false for a row
/// from before the journal took its current id. Pairing recorded that id but
/// never renewed it, so such a row says nothing against the rows beside it. It
/// is kept as written and never counts as a row of the current id.
pub(in crate::generations::storage) fn listed(
    jid: Id,
    bytes: &[u8],
) -> Result<BTreeMap<Cid, bool>> {
    let mut ids = BTreeMap::new();
    for (cid, current) in inventory(jid, Some(bytes))?.cids {
        if ids.insert(cid, current).is_some() {
            return Err(BAD);
        }
    }
    Ok(ids)
}

/// Only the rows of the current id can hold or gain SPL/2 authority.
pub(in crate::generations::storage) fn seed_inventory(
    jid: Id,
    bytes: &[u8],
) -> Result<BTreeSet<Cid>> {
    Ok(listed(jid, bytes)?
        .into_iter()
        .filter_map(|(cid, current)| current.then_some(cid))
        .collect())
}

pub(in crate::generations::storage) fn omit_retired(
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

pub(in crate::generations::storage) fn move_fingerprint(
    jid: Id,
    bytes: &[u8],
    old: Cid,
    new: Cid,
) -> Result<Vec<u8>> {
    let ids = listed(jid, bytes)?;
    if ids.get(&old) != Some(&true) || ids.contains_key(&new) {
        return Err(BAD);
    }
    let rows = inventory(jid, Some(bytes))?;
    let mut raw: Vec<_> = rows.raw.iter().map(|(_, r)| *r).collect();
    let index = rows
        .raw
        .iter()
        .position(|(cid, _)| *cid == Some(old))
        .ok_or(BAD)?;
    // Preserve all unknown fields and numeric tokens on the moved row.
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
        cids: Vec::new(),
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
            let current = text("instance_id")
                .is_ok_and(|id| valid_uuid(&id) && id.replace('-', "") == identity);
            let cid = certificate_digest(&text("fingerprint")?).ok_or(BAD)?;
            inventory.cids.push((cid, current));
            Some(cid)
        };
        inventory.raw.push((cid, object));
    }
    Ok(inventory)
}
