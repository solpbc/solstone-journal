// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The restored journal can legitimately lack its authorization lock
//! and (for a legacy image) the protected directory. Record each observed
//! identity before moving on. Never recreate an observed prerequisite.

use super::*;

const SIDECAR: &str = "authorized_clients.json.lock";
type Native = [u64; 2];

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub link: Digest,
    pub sidecar: Option<Native>,
    pub protected: Option<Native>,
}

impl Layout {
    fn read(dir: &FlatDirectory) -> Result<Self> {
        let identity = |name: &str| {
            dir.observe(OsStr::new(name))
                .map_err(|_| BAD)
                .map(|entry| entry.map(|e| [e.device, e.inode]))
        };
        let sidecar = identity(SIDECAR)?;
        if let Some([device, inode]) = sidecar {
            let f = check_file(dir, SIDECAR)?.ok_or(BAD)?;
            let meta = f.metadata().map_err(|_| BAD)?;
            if meta.dev() != device || meta.ino() != inode || meta.len() != 0 {
                return Err(BAD);
            }
        }
        let protected = identity(PRIVATE)?;
        if protected.is_some() {
            child(dir, PRIVATE, false)?;
            if identity(PRIVATE)? != protected {
                return Err(BAD);
            }
        }
        Ok(Self {
            link: sha256(dir.identity().observation_id().as_bytes()),
            sidecar,
            protected,
        })
    }

    pub(super) fn verify(self, dir: &FlatDirectory) -> Result<()> {
        if self != Self::read(dir)? {
            return Err(BAD);
        }
        Ok(())
    }

    fn introduced(self, prior: Self, dir: &FlatDirectory) -> Result<()> {
        if prior.link != self.link
            || prior.protected.is_some() && prior.protected != self.protected
            || prior.sidecar.is_some() && prior.sidecar != self.sidecar
        {
            return Err(BAD);
        }
        if prior.protected.is_none() && self.protected.is_some() {
            let private = child(dir, PRIVATE, false)?;
            if !io::list_flat_directory(&private, 1)
                .map_err(|_| BAD)?
                .ok_or(BAD)?
                .is_empty()
            {
                return Err(BAD);
            }
        }
        Ok(())
    }
}

impl Lease<'_> {
    pub(super) fn prepare_layout(
        &mut self,
        plan: Plan,
        image: &Image<'_>,
        home: &HomeFiles,
        hold: &TargetRestoreHold,
    ) -> Result<Layout> {
        let d = self.destination;
        let Intent::Stage(_, digest) = plan.intent(Action::Reconcile)? else {
            return Err(BAD);
        };
        let link = home.check_identity()?;
        let target = || {
            let held = hold.drained_root().map_err(|_| BAD)?;
            if held.identity() != d.journal.identity()
                || held.canonical_path() != d.journal.canonical_path()
                || !home.owns_journal(d.journal)
                || home.root.canonical_path() != held.canonical_path()
                || home.check_identity()?.identity() != link.identity()
                || home.external.canonical_path() != d.profile.canonical_path().join("spl-lineage")
            {
                return Err(BAD);
            }
            Ok(())
        };
        target()?;
        // At most one creation of each prerequisite, then verification.
        let mut created = None;
        for _ in 0..3 {
            let seen = Layout::read(&link)?;
            if created.is_some_and(|expected| expected != seen) {
                return Err(BAD);
            }
            if let Some(prior) = self.archive.layout {
                seen.introduced(prior, &link)?;
            }
            if seen.protected.is_none() && !matches!(image.backup, Backup::VerifiedLegacy) {
                return Err(BAD);
            }
            let check = || {
                d.check(Intent::Prerequisites(digest, seen))?;
                if !(image.attested)(image) {
                    return Err(BAD);
                }
                target()?;
                seen.verify(&link)
            };
            self.current()?;
            check()?;
            self.verify_storage()?;
            if let Some(f) = check_file(&link, SIDECAR)? {
                f.sync_all().map_err(|_| BAD)?;
            }
            if seen.protected.is_some() {
                sync(&child(&link, PRIVATE, false)?)?;
            }
            sync(&link)?;
            if self.archive.layout != Some(seen) {
                self.archive.layout = Some(seen);
                self.write_checked(Phase::Pending(plan.incoming.operation), &check)?;
            }
            check()?;
            self.verify_storage()?;
            if seen.sidecar.is_none() {
                let file = link
                    .create_file(OsStr::new(SIDECAR), 0o600)
                    .map_err(|_| BAD)?;
                file.sync_all().map_err(|_| BAD)?;
                let meta = file.metadata().map_err(|_| BAD)?;
                created = Some(Layout {
                    sidecar: Some([meta.dev(), meta.ino()]),
                    ..seen
                });
            } else if seen.protected.is_none() {
                let dir = link
                    .create_child(OsStr::new(PRIVATE), 0o700)
                    .map_err(|_| BAD)?;
                directory(&dir, true)?;
                sync(&dir)?;
                let meta = File::from(dir.as_fd().try_clone_to_owned().map_err(|_| BAD)?)
                    .metadata()
                    .map_err(|_| BAD)?;
                created = Some(Layout {
                    protected: Some([meta.dev(), meta.ino()]),
                    ..seen
                });
            } else {
                return Ok(seen);
            }
            sync(&link)?;
        }
        Err(BAD)
    }
}
