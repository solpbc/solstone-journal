// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Ordered publication under durable restore exclusion. Retry consumes
//! only the authenticated original image and an exact surviving prefix.

use super::super::super::{
    Entry, HistoryFile, KeyFile, encode, parse, publication as tx,
    restore_import::{
        Backup, History,
        ledger::{Image, Proposed},
    },
};
use super::*;
use io::whole_journal_restore::TargetRestoreHold;
use serde::{Deserialize, Serialize};

mod layout;
pub use layout::Layout;
type Digest = [u8; 32];
const LEDGER: &str = "authorized_clients.json";

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Files {
    keys: Option<Digest>,
    history: Option<Digest>,
    ledger: Option<Digest>,
}

fn digest(record: &Option<Held>) -> Option<Digest> {
    record.as_ref().map(|r| sha256(&r.observed.bytes))
}

impl Files {
    fn current(s: &UnixRecords<'_>, ledger: &Option<Held>) -> Result<Self> {
        Ok(Self {
            keys: digest(&s.protected_read),
            history: digest(&s.history_read),
            ledger: digest(ledger),
        })
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Writing {
    decision: Digest,
    before: Files,
    after: Files,
    observed: u64,
}

impl Writing {
    fn accepts(self, current: Files) -> bool {
        let mut prefix = self.before;
        if current == prefix {
            return true;
        }
        prefix.keys = self.after.keys;
        if current == prefix {
            return true;
        }
        prefix.history = self.after.history;
        current == prefix || current == self.after
    }
}

/// Keep this value local. The installer must independently verify the
/// exact files, decision and cleanup before granting this intent.
#[derive(Clone, Copy, Serialize, PartialEq, Eq)]
pub struct PublishedSet {
    target: Digest,
    plan: Plan,
    decision: Digest,
    layout: Layout,
    files: Files,
    observed: u64,
    expires: Option<u64>,
}

impl PublishedSet {
    pub fn intent(&self) -> Result<Intent> {
        Ok(Intent::PublishedSet(sha256(&encode(&(
            "spl-return-v1",
            self,
        ))?)))
    }

    pub fn matches(
        &self,
        decision: Digest,
        keys: &[u8],
        history: &[u8],
        ledger: Option<&[u8]>,
    ) -> bool {
        self.decision == decision
            && self.files
                == Files {
                    keys: Some(sha256(keys)),
                    history: Some(sha256(history)),
                    ledger: ledger.map(sha256),
                }
    }

    pub(super) fn current(self, target: Digest, clock: &Watermark) -> Result<()> {
        let high = stage::observe_time(target, clock.advance(self.observed))?;
        let high = clock.advance(high);
        if self.target != target || self.expires.is_some_and(|e| high >= e) {
            return Err(BAD);
        }
        Ok(())
    }
}

impl CopyLease<'_> {
    /// Recompute from the independently verified original files, including
    /// on retries after an interrupted replacement. No ordinary startup.
    pub fn publish_returning(
        &mut self,
        plan: Plan,
        image: &Image<'_>,
        home: &HomeFiles,
        hold: &TargetRestoreHold,
    ) -> Result<PublishedSet> {
        let result = self.returning(plan, image, home, hold);
        if let Ok(proof) = result {
            self.0.produced = Some(proof);
        } else {
            self.0.failed.set(true);
        }
        result
    }

    fn returning(
        &mut self,
        plan: Plan,
        image: &Image<'_>,
        home: &HomeFiles,
        hold: &TargetRestoreHold,
    ) -> Result<PublishedSet> {
        let dest = self.0.destination;
        let History::Surviving { target, committed } = plan.history else {
            return Err(BAD);
        };
        if dest.expected_target != target
            || image.target != target
            || image.binding != plan.incoming
            || image.history != plan.history
            || home.jid != plan.incoming.jid
            || self.0.produced.is_some()
            || self.0.archive.pending != Some(plan)
            || !home.owns_journal(dest.journal)
            || home.external.canonical_path() != dest.profile.canonical_path().join("spl-lineage")
            || hold.drained_root().map_err(|_| BAD)?.identity() != dest.journal.identity()
            || !(image.attested)(image)
        {
            return Err(BAD);
        }
        // Learn both authenticated clock bounds before the copied
        // receipt can be written, even if a later prerequisite refuses.
        let high = home
            .watermark
            .advance(image.now.max(image.high_water).max(self.0.archive.observed));
        home.watermark.advance(stage::observe_time(target, high)?);
        let decision = image
            .reconcile(self.for_reconciliation(plan)?.ok_or(BAD)?)?
            .decision();
        self.0.install_settings(plan, image, decision, hold)?;
        let saved = self.for_reconciliation(plan)?.ok_or(BAD)?;
        self.publish_files(plan, image, home, hold, Some(committed), |fresh| {
            let proposal = fresh.reconcile(saved)?;
            if proposal.decision() != decision {
                return Err(BAD);
            }
            Ok(proposal)
        })
    }

    pub(super) fn publish_files(
        &mut self,
        plan: Plan,
        image: &Image<'_>,
        home: &HomeFiles,
        hold: &TargetRestoreHold,
        committed: Option<Digest>,
        compute: impl FnOnce(&Image<'_>) -> Result<Proposed>,
    ) -> Result<PublishedSet> {
        let dest = self.0.destination;
        let target = dest.expected_target;
        let lease = &mut self.0;
        let intent = plan.intent(Action::Reconcile)?;
        lease.checkpoint = Some(intent);
        let layout = lease.prepare_layout(plan, image, home, hold)?;
        let original = source::Original { home, hold };
        let mut ledger = None;
        let mut proof = None;
        original.locked(dest, intent, &|| Ok(()), |s, valid| {
            s.history()?;
            s.protected()?;
            ledger = Held::capture(&s.link, LEDGER)?;
            let check = |s: &UnixRecords<'_>, ledger: &Option<Held>| {
                if !(image.attested)(image) {
                    return Err(BAD);
                }
                valid()?;
                layout.verify(&s.link)?;
                s.authority()?;
                Held::verify(ledger, &s.link, LEDGER)
            };
            check(s, &ledger)?;
            let clock = stage::observe_time(
                target,
                lease.archive.observed.max(image.now).max(image.high_water),
            )?;
            let high = tx::offline_clock(s, clock);
            let high = stage::observe_time(target, high)?;
            let fresh = Image {
                high_water: high,
                ..*image
            };
            let proposed = compute(&fresh)?;
            let output = Output::new(home.jid, &proposed)?;
            let before = Files::current(s, &ledger)?;
            match lease.archive.writing {
                Some(prior)
                    if prior.decision == proposed.decision()
                        && prior.observed <= high
                        && prior.accepts(before) => {}
                Some(_) => return Err(BAD),
                None => {
                    let history = s.history()?;
                    if history
                        .as_deref()
                        .map(|bytes| tx::prior_commit(home.jid, bytes))
                        .transpose()?
                        != committed
                        || before.keys
                            != match image.backup {
                                Backup::VerifiedLegacy => None,
                                Backup::Protected(bytes) => Some(sha256(bytes)),
                            }
                        || before.ledger != image.ledger.map(sha256)
                    {
                        return Err(BAD);
                    }
                }
            }
            confirm_files(s, &ledger)?;
            check(s, &ledger)?;
            lease.archive.writing = Some(Writing {
                before,
                after: output.files,
                observed: high,
                decision: proposed.decision(),
            });
            lease.write_checked(Phase::Pending(plan.incoming.operation), &|| {
                check(s, &ledger)
            })?;
            let checkpoint = |s: &UnixRecords<'_>, ledger: &Option<Held>| {
                lease.current()?;
                check(s, ledger)?;
                lease.verify_storage()
            };
            output.install(s, &mut ledger, &checkpoint)?;
            confirm_files(s, &ledger)?;
            checkpoint(s, &ledger)?;
            let published = PublishedSet {
                target,
                plan,
                decision: proposed.decision(),
                layout,
                files: output.files,
                observed: output.observed,
                expires: output.expires,
            };
            published.current(target, &home.watermark)?;
            proof = Some(published);
            Ok(())
        })?;
        lease.verify_storage()?;
        let link = home.check_identity()?;
        layout.verify(&link)?;
        Held::verify(&ledger, &link, LEDGER)?;
        let published = proof.ok_or(BAD)?;
        published.current(target, &home.watermark)?;
        lease.generation_clock = Some(home.watermark.clone());
        lease.checkpoint = None;
        Ok(published)
    }

    /// Only the exact result from this lease can complete. On restart,
    /// verify a surviving prefix and republish under a new lease first.
    pub fn confirm_installed(&mut self, proof: PublishedSet) -> Result<()> {
        if self.0.produced != Some(proof) {
            return Err(BAD);
        }
        self.0.verified = Some(proof);
        self.confirm_publication(proof.plan)
    }
}

fn confirm_files(s: &UnixRecords<'_>, ledger: &Option<Held>) -> Result<()> {
    for record in [&s.history_read, &s.protected_read, ledger]
        .into_iter()
        .flatten()
    {
        record.file.sync_all().map_err(|_| BAD)?;
    }
    for dir in [&s.lineage, &s.protected, &s.link] {
        sync(dir)?;
    }
    s.authority()?;
    Held::verify(ledger, &s.link, LEDGER)
}

struct Output<'a> {
    keys: &'a [u8],
    history: Vec<u8>,
    ledger: Option<&'a [u8]>,
    observed: u64,
    expires: Option<u64>,
    files: Files,
}

impl<'a> Output<'a> {
    fn new(jid: Id, proposal: &'a Proposed) -> Result<Self> {
        let records = proposal.records();
        let history = tx::restored_manifest(jid, records)?;
        let keys = &records.protected;
        let ledger = proposal.ledger();
        let observed = HistoryFile::read(jid, &records.history)?.observed;
        let expires = parse::<KeyFile>(keys)?
            .entries
            .into_iter()
            .filter_map(|(_, e)| match e {
                Entry::Tombstone { expires, .. } => Some(expires),
                _ => None,
            })
            .min();
        let files = Files {
            history: Some(sha256(&history)),
            keys: Some(sha256(keys)),
            ledger: ledger.map(sha256),
        };
        Ok(Self {
            keys,
            history,
            ledger,
            observed,
            expires,
            files,
        })
    }

    fn install(
        &self,
        s: &mut UnixRecords<'_>,
        ledger: &mut Option<Held>,
        check: &dyn Fn(&UnixRecords<'_>, &Option<Held>) -> Result<()>,
    ) -> Result<()> {
        for (name, bytes) in [
            (KEYS, Some(self.keys)),
            (HISTORY, Some(self.history.as_slice())),
            (LEDGER, self.ledger),
        ] {
            let Some(bytes) = bytes else {
                continue;
            };
            check(s, ledger)?;
            let dir = match name {
                HISTORY => &s.lineage,
                KEYS => &s.protected,
                _ => &s.link,
            };
            let staging = if name == LEDGER { &s.protected } else { dir };
            let result = io::atomic_replace_from_bound_stage_checked(
                dir,
                staging,
                OsStr::new(name),
                bytes,
                0o600,
                &|| check(s, ledger).map_err(|_| String::new()),
            )
            .map_err(|_| BAD)?;
            let BoundAtomicOutcome::Published { observation } = result else {
                return Err(BAD);
            };
            let new = Held::capture(dir, name)?.ok_or(BAD)?;
            if observation != new.observed || new.observed.bytes != bytes {
                return Err(BAD);
            }
            match name {
                HISTORY => s.history_read = Some(new),
                KEYS => s.protected_read = Some(new),
                _ => *ledger = Some(new),
            }
            check(s, ledger)?;
        }
        if Files::current(s, ledger)? != self.files {
            return Err(BAD);
        }
        s.barrier()
    }
}
