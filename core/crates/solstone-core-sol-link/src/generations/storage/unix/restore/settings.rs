// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::super::super::encode;
use super::super::super::restore_import::{Backup, ledger::Image};
use super::*;
use io::whole_journal_restore::TargetRestoreHold;
use serde::{Deserialize, Serialize};

/// The restore owner checks the plan and decision plus exact settings
/// digests independently, including any recovery-key reconciliation.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub grant: [u8; 32],
    pub legacy: bool,
    pub before: [u8; 32],
    pub after: [u8; 32],
}

impl Lease<'_> {
    pub(super) fn install_settings(
        &mut self,
        plan: Plan,
        image: &Image<'_>,
        decision: [u8; 32],
        hold: &TargetRestoreHold,
    ) -> Result<()> {
        if !self.archive.copied || self.archive.pending != Some(plan) || !self.copy_closed {
            return Err(BAD);
        }
        self.checkpoint = Some(plan.intent(Action::Reconcile)?);
        self.current()?;
        let d = self.destination;
        let root = hold.drained_root().map_err(|_| BAD)?;
        let target = || {
            let held = hold.drained_root().map_err(|_| BAD)?;
            if held.identity() != d.journal.identity()
                || held.canonical_path() != d.journal.canonical_path()
                || held.identity() != root.identity()
                || load_committed_identity_bound(&held)
                    .map_err(|_| BAD)?
                    .instance_id()
                    .replace('-', "")
                    != plan
                        .incoming
                        .jid
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
            {
                return Err(BAD);
            }
            Ok(())
        };
        target()?;
        let marker = Marker::read(&root)?;
        let legacy = matches!(image.backup, Backup::VerifiedLegacy);
        let grant = plan.installation(decision)?;
        let expected = Settings {
            grant,
            legacy,
            before: marker.digest(),
            after: marker.after(legacy)?,
        };
        let settings = match self.archive.settings {
            None => expected,
            Some(s) if s == expected && (!self.archive.marked || s.before == s.after) => s,
            Some(s)
                if s.grant == grant
                    && s.legacy == legacy
                    && s.after == expected.before
                    && s.after == expected.after =>
            {
                s
            }
            _ => return Err(BAD),
        };
        let check = || {
            d.check(Intent::Settings(settings))?;
            if !(image.attested)(image) {
                return Err(BAD);
            }
            target()
        };
        check()?;
        if self.archive.settings.is_none() {
            self.archive.settings = Some(settings);
            self.write_checked(Phase::Pending(plan.incoming.operation), &check)?;
        }
        let ready = marker.install(&root, settings.after, &|| {
            self.current()?;
            check()?;
            self.verify_storage()
        })?;
        self.marker = Some((settings, ready));
        self.current()?;
        if !self.archive.marked {
            self.archive.marked = true;
            self.write_checked(Phase::Pending(plan.incoming.operation), &check)?;
        }
        self.current()
    }
}

type Digest = [u8; 32];
impl Plan {
    pub fn installation(&self, decision: Digest) -> Result<Digest> {
        Ok(sha256(&encode(&("spl-first-restore-v1", self, decision))?))
    }
}
