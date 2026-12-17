// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Revoke the forward closure selected under the authorization guard.
//! A retry joins existing cancellations without renewing tombstones.

use super::*;

#[derive(Clone, Copy)]
pub enum Authority {
    Local,
    Legacy(Cid),
    Keyed(Cid),
}

pub struct Selection {
    pub authority: Authority,
    pub cid: Cid,
    pub listed: bool,
    pub current_only: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Forbidden,
    Missing,
    Unavailable,
}

impl Generations {
    pub(crate) fn removed(&self, cid: Cid) -> bool {
        self.rows.values().any(|row| {
            row.cid == cid && matches!(row.phase, Phase::Retired(Retirement::Revoked, _))
        })
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn revoked_certificates(&self) -> Removal {
        let cids = self
            .rows
            .values()
            .filter_map(|row| {
                matches!(row.phase, Phase::Retired(Retirement::Revoked, _)).then_some(row.cid)
            })
            .collect();
        self.affected(cids)
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    pub(crate) fn moved_parents(&self) -> impl Iterator<Item = Cid> + '_ {
        self.rows
            .values()
            .filter_map(|row| row.origin.filter(|o| o.promoted).map(|o| o.parent_cid))
    }

    fn current_target(&self, cid: Cid) -> bool {
        !self.removed(cid)
            && !self.rows.values().any(|row| {
                row.cid == cid && matches!(row.phase, Phase::Retired(Retirement::Replaced, _))
            })
    }

    fn selected(&self, request: Selection) -> std::result::Result<Removal, Refusal> {
        let Selection {
            authority,
            cid,
            listed,
            current_only,
        } = request;
        let authorized = match authority {
            Authority::Local => true,
            Authority::Legacy(c) => self.may_choose(c, false),
            Authority::Keyed(c) => self.may_choose(c, true),
        };
        if !authorized {
            return Err(Refusal::Forbidden);
        }
        if !self.removed(cid)
            && ((current_only && (!listed || !self.current_target(cid)))
                || (!listed && self.fresh_cid(cid).is_ok()))
        {
            return Err(Refusal::Missing);
        }
        let affected = self.affected(self.descendants(cid));
        if matches!(authority, Authority::Legacy(_))
            && affected.generations.iter().any(|id| self.rows[id].floor)
        {
            return Err(Refusal::Forbidden);
        }
        Ok(affected)
    }
}

/// The caller has verified the ledger and instance under restore and
/// authorization guards. Signal synchronously here, wait only after unlock.
pub fn revoke_selected(
    store: &mut impl LockedRecords,
    view: &ProofView,
    request: Selection,
    now: u64,
    active: impl Fn() -> bool,
    fence: impl FnOnce(&Removal),
) -> std::result::Result<Removal, Refusal> {
    let off = Refusal::Unavailable;
    view::current(store, view, now).map_err(|_| off)?;
    let (mut home, now) = recover(store, now, false).map_err(|_| off)?;
    let affected = match home.selected(request) {
        Ok(set) => set,
        Err(error) => {
            store.clock().refresh(home);
            return Err(error);
        }
    };
    if !active() {
        store.clock().refresh(home);
        return Err(off);
    }
    let changed = home.revoke_set(&affected, now).map_err(|_| off)?;
    if changed && let Err(error) = publish(store, &home, now) {
        if error == Failure::Uncertain {
            fence(&affected);
        }
        return Err(off);
    }
    fence(&affected);
    store.clock().refresh(home);
    Ok(affected)
}
