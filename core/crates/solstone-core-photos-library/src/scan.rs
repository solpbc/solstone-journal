// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeMap;

use crate::holding::{SCAN_BUSY, SCAN_RESTART};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct ScanOwner {
    pub cid: String,
    pub scan_id: Option<String>,
    last_batch_at: String,
    #[serde(default)]
    counts_from_start: bool,
    #[serde(default)]
    batch_counts: BTreeMap<u32, Option<usize>>,
}

impl ScanOwner {
    pub fn new(cid: &str, scan_id: Option<String>, now: &str) -> Self {
        Self {
            cid: cid.to_owned(),
            scan_id,
            last_batch_at: now.to_owned(),
            counts_from_start: true,
            batch_counts: BTreeMap::new(),
        }
    }

    pub fn active(&self, now: Timestamp) -> bool {
        self.last_batch_at
            .parse::<Timestamp>()
            .is_ok_and(|at| now.duration_since(at).as_secs() < 300)
    }

    // Before overwriting a pre-upgrade batch, checkpoint its contribution with
    // the old counters and lease. Even an unknown count must survive a retry.
    pub fn seed_legacy_batch(
        &mut self,
        index: u32,
        read: impl FnOnce() -> Result<Option<usize>, String>,
    ) -> bool {
        if self.counts_from_start || self.batch_counts.contains_key(&index) {
            return false;
        }
        let previous = match read() {
            Ok(count) => Some(count.unwrap_or(0)),
            Err(err) => {
                log::warn!("Replacing a photo batch with unknown progress: {err}");
                None
            }
        };
        self.batch_counts.insert(index, previous);
        true
    }

    pub fn record_batch(
        &mut self,
        index: u32,
        accepted: usize,
        checked: usize,
        supplied: Option<usize>,
        now: &str,
    ) -> usize {
        self.last_batch_at = now.to_owned();
        let prior = self.batch_counts.insert(index, Some(accepted));
        let previous = prior.unwrap_or(Some(0)).unwrap_or(accepted);
        supplied.unwrap_or_else(|| {
            if accepted >= previous {
                checked.saturating_add(accepted - previous)
            } else {
                checked.saturating_sub(previous - accepted)
            }
        })
    }
}

pub(crate) fn require_scan_owner<'a>(
    active: bool,
    owner: &'a mut Option<ScanOwner>,
    cid: &str,
    scan_id: Option<&str>,
) -> Result<&'a mut ScanOwner, String> {
    owner
        .as_mut()
        .filter(|o| active && o.cid == cid && o.scan_id.as_deref() == scan_id)
        .ok_or_else(|| SCAN_RESTART.to_owned())
}

pub(crate) fn require_finished_scan_batches(
    active: bool,
    owner: Option<&ScanOwner>,
) -> Result<(), String> {
    if !active {
        Ok(())
    } else if owner.is_some_and(|o| o.active(Timestamp::now())) {
        Err(SCAN_BUSY.to_owned())
    } else {
        Err(SCAN_RESTART.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_progress_lease_only_governs_competing_work() {
        let mut owner: Option<ScanOwner> =
            serde_json::from_str(r#"{"cid":"phone","last_batch_at":"2026-01-01T00:00:00Z"}"#)
                .unwrap();
        let o = owner.as_ref().unwrap();
        for (time, valid) in [
            ("2026-01-01T00:04:59Z", true),
            ("2026-01-01T00:05:00Z", false),
            ("2025-12-31T23:59:00Z", true),
        ] {
            assert_eq!(o.active(time.parse().unwrap()), valid);
        }
        owner.as_mut().unwrap().last_batch_at = "bad".into();
        assert_eq!(
            require_finished_scan_batches(true, owner.as_ref()).unwrap_err(),
            SCAN_RESTART
        );
        require_finished_scan_batches(false, owner.as_ref()).unwrap();
        require_scan_owner(true, &mut owner, "phone", None).unwrap();
        for (active, cid, id) in [
            (false, "phone", None),
            (true, "tablet", None),
            (true, "phone", Some("id")),
        ] {
            assert_eq!(
                require_scan_owner(active, &mut owner, cid, id).unwrap_err(),
                SCAN_RESTART
            );
        }
        let mut fresh = ScanOwner::new("phone", Some("a".into()), "2026-01-01T00:00:00Z");
        fresh.record_batch(u32::MAX, 2, 0, None, "2026-01-01T00:00:01Z");
        #[derive(Deserialize)]
        struct OldOwner {
            cid: String,
            scan_id: Option<String>,
            last_batch_at: String,
        }
        let saved = serde_json::to_vec(&fresh).unwrap();
        let old: OldOwner = serde_json::from_slice(&saved).unwrap();
        assert_eq!(
            (old.cid, old.scan_id, old.last_batch_at),
            (fresh.cid, fresh.scan_id, fresh.last_batch_at)
        );
        let mut restored = serde_json::from_slice(&saved).unwrap();
        assert_eq!(
            require_scan_owner(true, &mut restored, "phone", None).unwrap_err(),
            SCAN_RESTART
        );
    }
}
