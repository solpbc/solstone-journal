// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Service startup under adopted installation and independent restore authority.

use super::{linked, removal};
use nix::unistd::{fsync, geteuid};
use solstone_core_installation_identity as install;
use solstone_core_journal::resolve_identity_root_from_executable_dir as installation_root;
use solstone_core_journal_io::{
    FlatDirectory, JournalRoot,
    whole_journal_restore::{begin_target_use_bound, whole_journal_restore_blocks},
};
use solstone_core_sol_link::committed::load_committed_identity_bound;
use solstone_core_sol_link::generations::{Denied, HomeFiles};
use solstone_core_system::lifecycle::PreReadySupervisorLifecycle;
use std::{
    collections::BTreeMap,
    ffi::{OsStr, OsString},
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::Arc,
};

const LINEAGE: &str = "spl-lineage";
const WITNESS: &str = "spl-witness";
const OFF: Denied = Denied::Unavailable;
type StartupResult<T> = Result<T, Denied>;

/// The caller verifies the managed wrapper, committed journal selection
/// and restore disposition independently of the service environment.
pub(super) struct UnixStartupEvidence {
    pub installation: install::GuardFields,
    pub jid: String,
    pub first_upgrade: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct UnixDesktop {
    pub(super) owner: install::OwnerBase,
    pub(super) exe_dir: PathBuf,
    pub(super) guard: install::GuardFields,
    #[cfg(test)]
    fixture: bool,
}

pub(super) fn inherited(
    env: impl Fn(&str) -> Option<OsString>,
) -> StartupResult<install::GuardFields> {
    let mut fields = BTreeMap::new();
    for key in [
        "SOLSTONE_INSTALLATION_NAMESPACE",
        "SOLSTONE_INSTALLATION_ID",
        "SOLSTONE_INSTALLATION_GENERATION",
        "SOLSTONE_INSTALLATION_JOURNAL_TOKEN",
    ] {
        fields.insert(
            key.into(),
            env(key).ok_or(OFF)?.into_string().map_err(|_| OFF)?,
        );
    }
    install::parse_service_guard_environment(&fields)
        .ok()
        .flatten()
        .ok_or(OFF)
}

/// Only an offline installer selecting a fresh or verified pre-upgrade
/// journal can request first installation. No listener is returned.
/// Supply the existing coordinator's previous-generation cleanup grant
/// after bootstrap and before launching application children. On refusal
/// the supervisor retains responsibility for pre-ready abort cleanup.
pub fn install_managed_link_store(
    lifecycle: &PreReadySupervisorLifecycle,
    journal: &Path,
    expected_jid: &str,
    cleanup_complete: &dyn Fn() -> bool,
) -> Result<(), Denied> {
    let desktop = UnixDesktop::current()?;
    let home = PathBuf::from(std::env::var_os("HOME").ok_or(OFF)?);
    desktop.initialize(lifecycle, &home, journal, expected_jid, cleanup_complete)
}

impl UnixDesktop {
    pub(super) fn current() -> StartupResult<Self> {
        Ok(Self {
            owner: install::owner_base().map_err(|_| OFF)?,
            exe_dir: std::env::current_exe()
                .map_err(|_| OFF)?
                .parent()
                .ok_or(OFF)?
                .to_owned(),
            guard: inherited(|key| std::env::var_os(key))?,
            #[cfg(test)]
            fixture: false,
        })
    }

    fn unchanged(&self) -> bool {
        #[cfg(test)]
        if self.fixture {
            return true;
        }
        Self::current().is_ok_and(|c| c == *self)
    }

    // Compare the service launch fields to the actual managed wrapper and
    // the installation registry. Never bootstrap from inherited fields.
    pub(super) fn reopen(
        &self,
        home: &Path,
        journal: &Path,
        expected: &str,
        previous: Option<&Arc<linked::Service>>,
        running: &dyn Fn() -> bool,
    ) -> StartupResult<Arc<linked::Service>> {
        let root = Arc::new(retain(journal)?);
        let _usage = begin_target_use_bound(root.clone()).map_err(|_| OFF)?;
        self.managed(home, &root, expected, previous, running, false)
    }

    pub(super) fn initialize(
        &self,
        lifecycle: &PreReadySupervisorLifecycle,
        home: &Path,
        journal: &Path,
        expected: &str,
        live: &dyn Fn() -> bool,
    ) -> StartupResult<()> {
        use solstone_core_journal_io::{
            activity::ActivityLease, activity_obligations::observe_obligations,
        };
        let root = Arc::new(retain(journal)?);
        if !lifecycle.holds_startup_for(&root) || !live() {
            return Err(OFF);
        }
        let _usage = begin_target_use_bound(root.clone()).map_err(|_| OFF)?;
        let activity = ActivityLease::try_acquire(root.clone()).map_err(|_| OFF)?;
        let current = || {
            live()
                && lifecycle.holds_startup_for(&root)
                && activity.revalidate().is_ok()
                && FlatDirectory::open(&root, Path::new("config")).is_ok_and(|dir| {
                    dir.observe(OsStr::new("backup-origins.json"))
                        .is_ok_and(|entry| entry.is_none())
                })
        };
        if !current()
            || !observe_obligations(&root)
                .map_err(|_| OFF)?
                .entries()
                .is_empty()
        {
            return Err(OFF);
        }
        let service = self.managed(home, &root, expected, None, &current, true)?;
        service.stop();
        current().then_some(()).ok_or(OFF)
    }

    fn managed(
        &self,
        home: &Path,
        root: &Arc<JournalRoot>,
        expected: &str,
        previous: Option<&Arc<linked::Service>>,
        running: &dyn Fn() -> bool,
        first: bool,
    ) -> StartupResult<Arc<linked::Service>> {
        use solstone_core_setup::wrapper::{WrapperCommand, parse_wrapper, wrapper_paths};
        let journal = root.canonical_path();
        let wrapper = wrapper_paths(home).solstone;
        let inspect = || {
            let m = fs::symlink_metadata(&wrapper).ok()?;
            if !m.is_file()
                || m.uid() != geteuid().as_raw()
                || m.mode() & 0o022 != 0
                || m.len() > 65536
            {
                return None;
            }
            let content = fs::read_to_string(&wrapper).ok()?;
            let parsed = parse_wrapper(WrapperCommand::Solstone, &content)?;
            if Path::new(&parsed.journal) != journal
                || parsed.sol_bin.canonicalize().ok()? != self.exe_dir.join("solstone")
            {
                return None;
            }
            parsed.guard
        };
        let evidence = UnixStartupEvidence {
            installation: inspect().ok_or(OFF)?,
            jid: expected.to_owned(),
            first_upgrade: first,
        };
        let current =
            |e: &UnixStartupEvidence| running() && inspect().as_ref() == Some(&e.installation);
        self.install(root, &evidence, &current, previous, first)
    }

    pub(super) fn profile(&self) -> StartupResult<PathBuf> {
        Ok(self
            .owner
            .path()
            .parent()
            .and_then(Path::parent)
            .ok_or(OFF)?
            .to_owned())
    }

    /// The caller retains desktop restore exclusion before entering.
    /// All callbacks are synchronous and must not take installation locks.
    #[cfg(test)]
    pub(super) fn start(
        &self,
        root: &Arc<JournalRoot>,
        evidence: &UnixStartupEvidence,
        live: &dyn Fn(&UnixStartupEvidence) -> bool,
    ) -> StartupResult<Arc<linked::Service>> {
        self.install(root, evidence, live, None, false)
    }

    fn install(
        &self,
        root: &Arc<JournalRoot>,
        evidence: &UnixStartupEvidence,
        live: &dyn Fn(&UnixStartupEvidence) -> bool,
        previous: Option<&Arc<linked::Service>>,
        first: bool,
    ) -> StartupResult<Arc<linked::Service>> {
        if self.guard != evidence.installation || !self.unchanged() || !live(evidence) {
            return Err(OFF);
        }
        let prefix = installation_root(&self.exe_dir).ok_or(OFF)?;
        let executable = retain(&prefix)?;
        let token = install::root_token_from_path(&prefix).map_err(|_| OFF)?;
        install::with_unix_installation_binding(&self.owner, &token, |binding, retained| {
            if self.guard != install::GuardFields::from_binding(binding) {
                return Err(OFF);
            }
            let profile = retain(&self.profile()?)?;
            let bin = retain(&self.exe_dir)?;
            let saved = retain(&binding.journal_token.to_path_buf())?;
            let current = || {
                live(evidence)
                    && self.unchanged()
                    && safe(&profile, false)
                    && saved.identity() == root.identity()
                    && [&saved, root.as_ref(), &profile, &executable, &bin]
                        .iter()
                        .all(|p| p.revalidate_canonical_binding().is_ok())
                    && installation_root(&self.exe_dir).as_ref() == Some(&prefix)
                    && retained()
                    && !whole_journal_restore_blocks(root.canonical_path())
                    && load_committed_identity_bound(root)
                        .is_ok_and(|id| id.instance_id() == evidence.jid)
            };
            if !current() {
                return Err(OFF);
            }
            let usage = begin_target_use_bound(Arc::clone(root)).map_err(|_| OFF)?;
            let census = install::read_installation_journal_census(&self.owner, &token, false)
                .map_err(|_| OFF)?;
            if !census.registry_known || census.root_record.is_none() {
                return Err(OFF);
            }
            let protected = provider_directories(&self.owner)?;
            let clear = || {
                current()
                    && install::read_installation_journal_census(&self.owner, &token, false)
                        .is_ok_and(|now| now == census)
                    && protected
                        .iter()
                        .all(|dir| dir.revalidate_canonical_binding().is_ok())
                    && census.records.iter().all(|row| {
                        let journal = row.journal_token.to_path_buf();
                        [LINEAGE, WITNESS].iter().all(|name| {
                            disjoint(
                                &profile.canonical_path().join(name),
                                &journal,
                                self.owner.platform(),
                            ) == Some(true)
                        })
                    })
            };
            let parent = FlatDirectory::from_root(&profile).map_err(|_| OFF)?;
            let lineage = directory(&profile, &parent, LINEAGE, evidence.first_upgrade, &clear)?;
            let witness = directory(&profile, &parent, WITNESS, evidence.first_upgrade, &clear)?;
            let held = || {
                clear()
                    && safe(&lineage, true)
                    && safe(&witness, true)
                    && distinct(&protected, &lineage, &witness)
                    && lineage.revalidate_canonical_binding().is_ok()
                    && witness.revalidate_canonical_binding().is_ok()
            };
            if !held() {
                return Err(OFF);
            }
            if let Some(service) = previous {
                if evidence.first_upgrade || !service.matches(root, &evidence.jid) {
                    return Err(OFF);
                }
                service.files.recheck_installed(
                    &usage,
                    &lineage,
                    &witness,
                    &service.view,
                    &held,
                )?;
                return Ok(service.clone());
            }
            let files = HomeFiles::open(
                root.canonical_path(),
                lineage.canonical_path(),
                jid(&evidence.jid)?,
            )
            .map_err(|_| OFF)?;
            let recover = |ready: &dyn Fn() -> bool| {
                removal::recover(&files, &usage, ready)
                    .map(drop)
                    .map_err(|_| OFF)
            };
            let view = if first {
                files.install_first(&usage, &witness, &held, recover)?
            } else {
                files.start_installed(&usage, &witness, evidence.first_upgrade, &held, recover)?
            };
            if !held() {
                return Err(OFF);
            }
            Ok(removal::service(files, view))
        })
        .map_err(|_| OFF)?
    }
}

fn jid(value: &str) -> StartupResult<[u8; 16]> {
    let hex = value.replace('-', "");
    if !hex.is_ascii() || hex.len() != 32 {
        return Err(OFF);
    }
    let mut out = [0; 16];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| OFF)?;
    }
    Ok(out)
}

fn retain(path: &Path) -> StartupResult<JournalRoot> {
    let dir = JournalRoot::open_no_follow(path).map_err(|_| OFF)?;
    if dir.canonical_path() != path {
        return Err(OFF);
    }
    Ok(dir)
}

fn safe(dir: &JournalRoot, private: bool) -> bool {
    FlatDirectory::from_root(dir)
        .ok()
        .and_then(|d| d.metadata().ok())
        .is_some_and(|m| {
            m.uid() == geteuid().as_raw()
                && m.mode() & 0o022 == 0
                && (!private || m.mode() & 0o7777 == 0o700)
        })
}

// A mount alias can have a different canonical name yet identify a
// provider directory. Keep even prepared and empty namespaces separate.
pub(super) fn provider_directories(owner: &install::OwnerBase) -> StartupResult<Vec<JournalRoot>> {
    let base = owner.path();
    let registry = base.join("namespaces");
    let mut dirs = vec![
        retain(base.parent().and_then(Path::parent).ok_or(OFF)?)?,
        retain(base.parent().ok_or(OFF)?)?,
        retain(&base)?,
        retain(&registry)?,
    ];
    for entry in fs::read_dir(registry).map_err(|_| OFF)? {
        dirs.push(retain(&entry.map_err(|_| OFF)?.path())?);
    }
    Ok(dirs)
}

pub(super) fn distinct(
    protected: &[JournalRoot],
    lineage: &JournalRoot,
    witness: &JournalRoot,
) -> bool {
    lineage.identity() != witness.identity()
        && protected.iter().all(|held| {
            held.identity() != lineage.identity() && held.identity() != witness.identity()
        })
}

fn directory(
    profile: &JournalRoot,
    parent: &FlatDirectory,
    name: &str,
    create: bool,
    live: &dyn Fn() -> bool,
) -> StartupResult<JournalRoot> {
    if !live() {
        return Err(OFF);
    }
    let child = if create && parent.observe(OsStr::new(name)).map_err(|_| OFF)?.is_none() {
        if !live() {
            return Err(OFF);
        }
        parent.create_child(OsStr::new(name), 0o700)
    } else {
        parent.descend_normal(Path::new(name))
    }
    .map_err(|_| OFF)?;
    let dir = retain(&profile.canonical_path().join(name))?;
    if child.identity() != dir.identity() || !safe(&dir, true) || !live() {
        return Err(OFF);
    }
    fsync(&child).and_then(|_| fsync(parent)).map_err(|_| OFF)?;
    Ok(dir)
}

// A second registration may point through a different name for a real
// ancestor, with a still-missing leaf. Compare physical ancestors and
// their remaining components, including at the point of first creation.
fn disjoint(a: &Path, b: &Path, platform: install::PlatformTag) -> Option<bool> {
    if install::cleanup_target_overlaps_journal(a, b, platform) {
        return Some(false);
    }
    let aa = ancestry(a)?;
    let bb = ancestry(b)?;
    for (id, x) in aa {
        for (other, y) in &bb {
            if id == *other && (x.starts_with(y) || y.starts_with(&x)) {
                return Some(false);
            }
        }
    }
    Some(true)
}

fn ancestry(path: &Path) -> Option<Vec<((u64, u64), PathBuf)>> {
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return None;
    }
    // Resolve the deepest existing prefix. The lexical parent of an
    // alias can be completely outside its target's physical ancestry.
    let mut nearest = path;
    loop {
        match fs::symlink_metadata(nearest) {
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::NotFound => nearest = nearest.parent()?,
            Err(_) => return None,
        }
    }
    let physical = nearest
        .canonicalize()
        .ok()?
        .join(path.strip_prefix(nearest).ok()?);
    let mut result = Vec::new();
    for path in [path, physical.as_path()] {
        for p in path.ancestors() {
            match fs::metadata(p) {
                Ok(m) if m.is_dir() => {
                    let tail = path.strip_prefix(p).ok()?;
                    #[cfg(target_os = "macos")]
                    let tail = PathBuf::from(tail.to_str()?.to_lowercase());
                    #[cfg(not(target_os = "macos"))]
                    let tail = tail.to_owned();
                    result.push(((m.dev(), m.ino()), tail));
                }
                Err(e)
                    if e.kind() == io::ErrorKind::NotFound
                        && fs::symlink_metadata(p)
                            .is_err_and(|e| e.kind() == io::ErrorKind::NotFound) => {}
                _ => return None,
            }
        }
    }
    Some(result)
}

#[cfg(test)]
impl UnixDesktop {
    #[doc(hidden)]
    pub(super) fn synthetic(home: &Path, journal: &Path) -> (Self, UnixStartupEvidence) {
        let owner =
            install::OwnerBase::at_home(home.to_owned(), install::PlatformTag::current()).unwrap();
        let prefix = home.join("program");
        let exe_dir = prefix.join("versions/one/bin");
        fs::create_dir_all(&exe_dir).unwrap();
        std::os::unix::fs::symlink("versions/one", prefix.join("current")).unwrap();
        let request = install::SetupAdmissionRequest {
            owner: owner.clone(),
            root_token: install::root_token_from_path(&prefix).unwrap(),
            journal_token: install::journal_token_from_path(journal).unwrap(),
            journal_is_explicit: true,
            accept_prepared_retarget: false,
            legacy_manifest: install::LegacyManifestEvidence::Absent,
            artifacts: install::ArtifactBindingEvidence::Fresh,
        };
        let guard =
            install::GuardFields::from_binding(install::admit_setup(request).unwrap().binding());
        let env = install::service_guard_environment(&guard);
        let desktop = Self {
            owner,
            exe_dir,
            guard: inherited(|key| env.get(key).map(OsString::from)).unwrap(),
            fixture: true,
        };
        let installation = install::parse_wrapper_guard(&install::wrapper_guard_lines(&guard))
            .unwrap()
            .unwrap();
        let jid = load_committed_identity_bound(&retain(journal).unwrap())
            .unwrap()
            .instance_id()
            .to_string();
        (
            desktop,
            UnixStartupEvidence {
                installation,
                jid,
                first_upgrade: true,
            },
        )
    }
}
