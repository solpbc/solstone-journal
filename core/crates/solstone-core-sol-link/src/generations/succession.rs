// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rekey {
    pub(super) issuer: Cid,
    pub(super) pending: bool,
}

impl Generations {
    pub(super) fn fresh_cid(&self, cid: Cid) -> Result<()> {
        let h = &self.history;
        if h.confirmed.as_ref().is_some_and(|set| set.contains(&cid))
            || h.removed.contains(&cid)
            || h.rows.values().any(|row| row.cid == cid)
            || h.rekeys.contains_key(&cid)
            || h.rekeys.values().any(|r| r.issuer == cid)
            || h.successors.contains_key(&cid)
            || h.successors.values().any(|&child| child == cid)
        {
            return Err(Denied::Collision);
        }
        Ok(())
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn eligible_replay(&self, issuer: Cid, child: Cid, repair: bool) -> bool {
        issuer != child
            && self.permits_legacy(issuer)
            && self.permits_legacy(child)
            && match self.history.rekeys.get(&child) {
                Some(edge) => edge.issuer == issuer,
                None => !repair, // Pre-upgrade completed issuance only. Never add a row.
            }
    }

    /// The issuer has just signed a new certificate and checked the
    /// ledger under the same authorization guard. Never call on import.
    pub(super) fn legacy_pair(&mut self, cid: Cid) -> Result<()> {
        self.fresh_cid(cid)?;
        self.history.issued(cid);
        Ok(())
    }

    pub fn legacy_issue(&mut self, issuer: Cid, child: Cid) -> Result<()> {
        if issuer == child || !self.permits_legacy(issuer) {
            return Err(Denied::Ineligible);
        }
        if let Some(previous) = self.history.rekeys.get(&child) {
            return if previous.issuer == issuer && self.permits_legacy(child) {
                Ok(())
            } else {
                Err(Denied::Collision)
            };
        }
        self.legacy_pair(child)?;
        self.history.rekeys.insert(
            child,
            Rekey {
                issuer,
                pending: true,
            },
        );
        Ok(())
    }

    pub(crate) fn may_choose(&self, cid: Cid, keyed: bool) -> bool {
        if keyed {
            self.history
                .rows
                .values()
                .any(|r| r.cid == cid && r.phase == Phase::Active)
        } else {
            self.permits_legacy(cid)
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn affected_successions(
        &self,
        set: &Removal,
    ) -> std::collections::BTreeMap<Cid, Cid> {
        self.history
            .successors
            .iter()
            .filter_map(|(&parent, &child)| {
                (set.certificates.contains(&parent) || set.certificates.contains(&child))
                    .then_some((parent, child))
            })
            .collect()
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn issuance_pending(&self, child: Cid) -> bool {
        self.history.rekeys.get(&child).is_some_and(|r| r.pending)
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn replaced_by(&self, cid: Cid, chooser: Cid) -> bool {
        self.history.successors.get(&cid) == Some(&chooser)
    }

    /// Supply the actual retirement selected by the authorized source
    /// operation. None keeps both devices. Pre-upgrade issuances have no
    /// recorded provenance. The chooser may since have migrated.
    pub fn legacy_choice(
        &mut self,
        chooser: Cid,
        retired: Option<Cid>,
        now: u64,
    ) -> Result<Removal> {
        let h = &self.history;
        if !self.permits_legacy(chooser)
            && !h
                .rows
                .values()
                .any(|r| r.cid == chooser && r.phase == Phase::Active)
        {
            return Err(Denied::Ineligible);
        }
        let affected = self.affected(retired.into_iter().collect());
        if let Some(target) = retired {
            if target == chooser || h.removed.contains(&target) {
                return Err(Denied::Ineligible);
            }
            if let Some(previous) = h.successors.get(&target) {
                if *previous != chooser {
                    return Err(Denied::Ineligible);
                }
                return Ok(affected);
            }
            if !self.permits_legacy(target) {
                return Err(Denied::Ineligible);
            }
            if let Some(&id) = affected
                .generations
                .iter()
                .find(|id| h.rows[*id].phase == Phase::Migrating)
            {
                let tombstone = self.tombstone(id, now)?;
                self.keys.insert(id, tombstone);
                self.history
                    .rows
                    .get_mut(&id)
                    .expect("pending migration")
                    .phase = Phase::Retired(Retirement::Replaced, now);
            }
            self.history.successors.insert(target, chooser);
        }
        if let Some(rekey) = self.history.rekeys.get_mut(&chooser) {
            rekey.pending = false;
        }
        Ok(affected)
    }

    pub(super) fn affected(&self, certificates: BTreeSet<Cid>) -> Removal {
        let generations = self
            .history
            .rows
            .iter()
            .filter_map(|(&id, row)| certificates.contains(&row.cid).then_some(id))
            .collect();
        Removal {
            certificates,
            generations,
        }
    }
}

impl Lineage {
    pub(super) fn descendants(&self, cid: Cid) -> BTreeSet<Cid> {
        let mut edges = BTreeMap::<Cid, Vec<Cid>>::new();
        for (&child, rekey) in &self.rekeys {
            if rekey.pending {
                edges.entry(rekey.issuer).or_default().push(child);
            }
        }
        for (&parent, &child) in &self.successors {
            edges.entry(parent).or_default().push(child);
        }
        for row in self.rows.values() {
            if let Some(origin) = row.origin {
                edges
                    .entry(self.rows[&origin.parent].cid)
                    .or_default()
                    .push(row.cid);
            }
        }
        let mut seen = BTreeSet::new();
        let mut stack = vec![cid];
        while let Some(parent) = stack.pop() {
            if seen.insert(parent)
                && let Some(children) = edges.get(&parent)
            {
                stack.extend(children);
            }
        }
        seen
    }

    pub(super) fn validate_succession(&self) -> Result<()> {
        let bad = Denied::Unavailable;
        let incomplete = |parent: &Cid, child: &Cid| {
            self.removed.contains(parent) && !self.removed.contains(child)
        };
        let mut visited = BTreeSet::new();
        let mut legacy = BTreeSet::new();
        for (&child, rekey) in &self.rekeys {
            legacy.extend([child, rekey.issuer]);
            if rekey.pending && incomplete(&rekey.issuer, &child) {
                return Err(bad);
            }
            // Issuance always introduces a fresh child. Later choices can
            // create succession cycles but never change issuance ancestry.
            let mut path = BTreeSet::new();
            let mut cursor = child;
            while let Some(edge) = self.rekeys.get(&cursor) {
                if visited.contains(&cursor) {
                    break;
                }
                if !path.insert(cursor) {
                    return Err(bad);
                }
                cursor = edge.issuer;
            }
            visited.append(&mut path);
        }
        for (parent, child) in &self.successors {
            if parent == child
                || incomplete(parent, child)
                || self.rekeys.get(child).is_some_and(|r| r.pending)
            {
                return Err(bad);
            }
        }
        let choosers: BTreeSet<_> = self.successors.values().copied().collect();
        for row in self.rows.values() {
            let issued_on_legacy = legacy.contains(&row.cid);
            // A chooser can be an active SPL/2 device. A rekey issuer or
            // child must predate SPL/2 enforcement on that certificate.
            if (issued_on_legacy || choosers.contains(&row.cid))
                && (row.origin.is_some_and(|r| issued_on_legacy || !r.promoted)
                    || matches!(row.phase, Phase::Issued | Phase::Provisional(_))
                    || (row.phase == Phase::Unknown && row.floor))
            {
                return Err(bad);
            }
            let replaced = matches!(
                row.phase,
                Phase::Retired(Retirement::Replaced, _) | Phase::Purged(Retirement::Replaced, _)
            );
            if self.successors.contains_key(&row.cid) {
                if row.floor || (!replaced && !matches!(row.phase, Phase::Unknown | Phase::Omitted))
                {
                    return Err(bad);
                }
            } else if replaced && !row.floor {
                return Err(bad);
            }
        }
        Ok(())
    }
}
