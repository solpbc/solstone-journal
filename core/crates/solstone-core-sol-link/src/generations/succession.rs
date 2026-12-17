// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;

impl Generations {
    pub(crate) fn may_choose(&self, cid: Cid, keyed: bool) -> bool {
        if keyed {
            self.rows
                .values()
                .any(|r| r.cid == cid && r.phase == Phase::Active)
        } else {
            self.permits_legacy(cid)
        }
    }

    /// Retire a pending legacy migration when a legacy device-migration choice
    /// replaces `target`. Returns `Ok(true)` only when a row actually changed.
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn retire_migrating(
        &mut self,
        chooser: Cid,
        keyed: bool,
        target: Cid,
        now: u64,
    ) -> Result<bool> {
        if target == chooser || !self.may_choose(chooser, keyed) || !self.permits_legacy(target) {
            return Err(Denied::Ineligible);
        }
        let Some(id) = self.rows.iter().find_map(|(&id, row)| {
            (row.cid == target && row.phase == Phase::Migrating).then_some(id)
        }) else {
            return Ok(false);
        };
        let tombstone = self.tombstone(id, now)?;
        let row = self.rows.get_mut(&id).expect("pending migration");
        row.secret = tombstone;
        row.phase = Phase::Retired(Retirement::Replaced, now);
        Ok(true)
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn legacy_replaced(&self, cid: Cid) -> bool {
        self.rows.values().any(|r| {
            r.cid == cid && !r.floor && matches!(r.phase, Phase::Retired(Retirement::Replaced, _))
        })
    }

    pub(super) fn descendants(&self, cid: Cid) -> BTreeSet<Cid> {
        let mut edges = BTreeMap::<Cid, Vec<Cid>>::new();
        for row in self.rows.values() {
            if let Some(origin) = row.origin {
                edges.entry(origin.parent_cid).or_default().push(row.cid);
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

    pub(super) fn affected(&self, certificates: BTreeSet<Cid>) -> Removal {
        let generations = self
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
