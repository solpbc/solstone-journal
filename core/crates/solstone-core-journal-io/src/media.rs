// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Operation-owned, bounded media I/O. No pathname constitutes cleanup authority.
//!
//! Helper completion is deliberately a caller obligation: only the adapter that
//! proves its actual writer has exited may call `prepare_after_successful_helper`
//! or `cleanup_after_helper_quiescence`. A generic runner success or process-group
//! signal is insufficient. Unknown completion retains the entire owned target.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::JournalRoot;

mod activity_carrier;
mod stage_retirement;
#[cfg(target_os = "android")]
pub(crate) use activity_carrier::android_process_name;
pub use stage_retirement::{StageRemovalEffect, StageRetirement, StageRetirementReceipt};
#[cfg(unix)]
pub mod teardown_preparation;
#[cfg(any(test, feature = "test-hooks"))]
pub use activity_carrier::with_shared_storage;
pub use activity_carrier::{
    ActivityCarrierPreparationFailure, ActivityCarrierPreparationReceipt,
    ActivityCarrierRetirement, ActivityCarrierRetirementEffect, ActivityCarrierRetirementReceipt,
    RootActivityCarrier, RootCarrierObservation, RootTeardownCarrier,
    TeardownCarrierPreparationFailure, exclusive_local_activity, qualify_android_container,
    qualify_ios_container, retire_orphan_root_carriers, retire_orphan_root_carriers_for_teardown,
    retire_recorded_stage, retire_unrecorded_stage, retire_unrecorded_stage_where,
};
mod observation;
pub(crate) use observation::{
    CensusClass, CensusEntry, census_after_first_enumeration, record_census_stat,
    record_census_walk, record_root_revalidation, same_census_pass,
};
#[cfg(any(test, feature = "test-hooks"))]
pub use observation::{CensusTrace, run_with_census_trace};
pub use observation::{MediaEntry, MediaRead};
mod retained_read;
pub use retained_read::RetainedMediaFile;
mod removal;
pub use removal::{
    InterruptedOriginal, InterruptedOriginalDecision, InterruptedRemovalRecord,
    InterruptedRemovalResolution, MediaRemoval, OriginalName, REMOVAL_ORIGINAL_LEAF,
    REMOVAL_RECORD_LEAF, RemovalEffect, RemovalFailure, RemovalPhase, RemovalReceipt,
    StageObservation, resolve_interrupted_removal,
};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
use unix as platform;
#[cfg(unix)]
pub use unix::{publish_directory_noreplace, publish_directory_noreplace_bound};
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as platform;
#[cfg(windows)]
pub use windows::{cacheable_file_version, publish_directory_noreplace};

const BUFFER_BYTES: usize = 64 * 1024;

/// Narrow mutation/observation barriers for native fault evidence.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MediaPrimitive {
    StageCreated,
    CarrierStageSync,
    CarrierRootSync,
    CarrierConfirmation,
    CarrierRetirementRootSync,
    CarrierRetirementConfirmation,
    NativeDirectoryRemoveCut,
    CapacityQuery,
    PreparationRead,
    PreparationWrite,
    FileSync,
    BeforePublish,
    AfterPublish,
    ParentSync,
    StageUnlink,
    StageRemove,
    Completion,
    ArchiveAccessGap,
    AfterChildOpen,
    AfterChildObservation,
    AfterFirstEnumeration,
    BeforeEntryObservation,
    BeforePrefixRead,
    AfterPrefixRead,
    BeforeRemovalClaim,
    NativeClaimCut,
    AfterRemovalClaim,
    BeforeClaimRead,
    BeforeClaimDelete,
    AfterClaimDelete,
    RemovalSourceSync,
    RemovalClaimSync,
    RemovalParentSync,
    RemovalCompletion,
    ClaimAppliedError,
    DeleteAppliedError,
    TeardownBeforePublish,
    TeardownPublishApplied,
    TeardownSourceSync,
    TeardownDestinationSync,
}

#[cfg(any(test, feature = "test-hooks"))]
type Hook = (MediaPrimitive, usize, Box<dyn FnOnce() -> io::Result<()>>);
#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static HOOK: std::cell::RefCell<Option<Hook>> = const { std::cell::RefCell::new(None) };
}

#[cfg(any(test, feature = "test-hooks"))]
pub fn run_with_media_hook<T>(
    primitive: MediaPrimitive,
    hook: impl FnOnce() -> io::Result<()> + 'static,
    operation: impl FnOnce() -> T,
) -> (T, bool) {
    run_with_nth_media_hook(primitive, 1, hook, operation)
}

/// The same, the `nth` time `primitive` is reached, counting from 1.
#[cfg(any(test, feature = "test-hooks"))]
pub fn run_with_nth_media_hook<T>(
    primitive: MediaPrimitive,
    nth: usize,
    hook: impl FnOnce() -> io::Result<()> + 'static,
    operation: impl FnOnce() -> T,
) -> (T, bool) {
    HOOK.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = Some((primitive, nth, Box::new(hook)));
    });
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            HOOK.with(|slot| {
                slot.borrow_mut().take();
            });
        }
    }
    let _guard = Guard;
    let result = operation();
    let consumed = HOOK.with(|slot| slot.borrow().is_none());
    (result, consumed)
}

fn step(primitive: MediaPrimitive) -> io::Result<()> {
    #[cfg(any(test, feature = "test-hooks"))]
    {
        let callback = HOOK.with(|slot| {
            let mut slot = slot.borrow_mut();
            let (_, nth, _) = slot
                .as_mut()
                .filter(|(candidate, ..)| *candidate == primitive)?;
            *nth = nth.saturating_sub(1);
            if *nth > 0 {
                return None;
            }
            slot.take().map(|(.., callback)| callback)
        });
        if let Some(callback) = callback {
            return callback();
        }
    }
    let _ = primitive;
    Ok(())
}

/// Lossless physical identity. Persisted witnesses never grant cleanup authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "platform", rename_all = "snake_case", deny_unknown_fields)]
pub enum MediaIdentity {
    Unix { device: u64, inode: u64 },
    Windows { volume: u64, file_id: [u8; 16] },
}

impl MediaIdentity {
    /// Whether a flat-directory observation names this object. Windows flat
    /// entries carry the volume serial and a folded 128-bit file id.
    pub fn matches_flat_entry(self, entry: &crate::FlatDirectoryEntry) -> bool {
        match self {
            Self::Unix { device, inode } => entry.device == device && entry.inode == inode,
            Self::Windows { volume, file_id } => {
                let (first, second) = file_id.split_at(8);
                let fold = u64::from_le_bytes(first.try_into().expect("8 bytes"))
                    ^ u64::from_le_bytes(second.try_into().expect("8 bytes"));
                entry.device == volume && entry.inode == fold
            }
        }
    }

    fn same_volume(self, other: Self) -> bool {
        match (self, other) {
            (Self::Unix { device: a, .. }, Self::Unix { device: b, .. }) => a == b,
            (Self::Windows { volume: a, .. }, Self::Windows { volume: b, .. }) => a == b,
            _ => false,
        }
    }
}

/// Size and SHA256, without retained content bytes.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MediaDigest {
    pub size: u64,
    pub sha256: String,
}

/// Hash a reader with one fixed buffer. Interrupted reads are retried.
pub fn digest_reader(reader: &mut impl Read) -> io::Result<MediaDigest> {
    stream(reader, &mut io::sink(), None)
}

fn stream(
    reader: &mut impl Read,
    writer: &mut impl Write,
    maximum: Option<u64>,
) -> io::Result<MediaDigest> {
    let mut buffer = [0u8; BUFFER_BYTES];
    let mut size = 0u64;
    let mut hash = Sha256::new();
    loop {
        let count = match reader.read(&mut buffer) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            other => other?,
        };
        if count == 0 {
            break;
        }
        size = checked_length(size, count as u64)?;
        if maximum.is_some_and(|maximum| size > maximum) {
            return Err(differs("media exceeds expected size"));
        }
        writer.write_all(&buffer[..count])?;
        hash.update(&buffer[..count]);
    }
    Ok(MediaDigest {
        size,
        sha256: format!("{:x}", hash.finalize()),
    })
}

fn checked_length(current: u64, count: u64) -> io::Result<u64> {
    current
        .checked_add(count)
        .ok_or_else(|| invalid("media length overflow"))
}

/// Native identity and change stamp of the descriptor used for a paged read.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FileReadVersion {
    identity: MediaIdentity,
    stamp: platform::Stamp,
}

#[cfg(windows)]
impl FileReadVersion {
    /// Time of the latest native change or write, in 100 ns intervals since
    /// 1601, the same units as Windows MetadataExt::last_write_time.
    pub fn last_change_ticks(&self) -> u64 {
        u64::try_from(self.stamp.1.max(self.stamp.2)).unwrap_or_default()
    }
}

/// Existing-only directory with its entire admitted chain retained.
pub struct MediaDirectory {
    inner: platform::Directory,
}

impl MediaDirectory {
    /// Admit an existing relative directory; never creates any component.
    pub fn open(root: Arc<JournalRoot>, relative: &Path) -> io::Result<Arc<Self>> {
        let names = components(relative)?;
        Ok(Arc::new(Self {
            inner: platform::Directory::open(root, &names)?,
        }))
    }

    pub fn identity(&self) -> MediaIdentity {
        self.inner.identity()
    }

    /// Lossless identity of this admitted directory for equality with other
    /// retained native capabilities. This does not perform fresh validation.
    pub fn object_identity(&self) -> crate::journal_root::ObjectIdentity {
        match self.identity() {
            #[cfg(unix)]
            MediaIdentity::Unix { device, inode } => {
                crate::journal_root::ObjectIdentity::from_device_inode(device, inode)
            }
            #[cfg(windows)]
            MediaIdentity::Windows { volume, file_id } => {
                crate::journal_root::ObjectIdentity::from_volume_and_file_id(volume, file_id)
            }
            #[allow(unreachable_patterns)]
            _ => unreachable!("retained native directory has the current platform identity"),
        }
    }

    /// Diagnostic spelling only, unsuitable for helper targets or cleanup.
    pub fn diagnostic_path(&self) -> &Path {
        self.inner.path()
    }

    pub fn revalidate(&self) -> io::Result<()> {
        self.inner.revalidate()
    }

    /// Sync this retained directory, bracketing native IO with binding checks.
    /// Success reports durability only, never cleanup or writer settlement.
    pub fn sync(&self) -> io::Result<()> {
        self.revalidate()?;
        step(MediaPrimitive::ParentSync)?;
        self.inner.sync()?;
        self.revalidate()
    }

    /// Available bytes on this retained directory's filesystem, with checked
    /// arithmetic and binding validation surrounding the native query.
    pub fn available_bytes(&self) -> io::Result<u64> {
        self.revalidate()?;
        step(MediaPrimitive::CapacityQuery)?;
        let available = self.inner.available_bytes()?;
        self.revalidate()?;
        Ok(available)
    }

    /// Bind a seekable read to one ordinary child. Validate both the retained
    /// directory chain and the file's name and change stamp before returning.
    pub fn read_versioned<T>(
        &self,
        name: &OsStr,
        read: impl FnOnce(&mut File, FileReadVersion) -> T,
    ) -> io::Result<T> {
        plain_name(name)?;
        self.revalidate()?;
        let mut file = platform::open_plain(&self.inner, name)?.ok_or(io::ErrorKind::NotFound)?;
        let version = FileReadVersion {
            identity: platform::identity(&file)?,
            stamp: platform::stamp(&file)?,
        };
        let result = read(&mut file, version);
        if platform::stamp(&file)? != version.stamp {
            return Err(changed());
        }
        platform::check_leaf(&self.inner, name, version.identity)?;
        self.revalidate()?;
        Ok(result)
    }

    /// Observe one no-follow plain file with bounded streaming. Non-files refuse.
    pub fn observe_file(&self, name: &OsStr) -> io::Result<Option<MediaObservation>> {
        plain_name(name)?;
        self.revalidate()?;
        let Some(mut file) = platform::open_plain(&self.inner, name)? else {
            return Ok(None);
        };
        let identity = platform::identity(&file)?;
        let before = platform::stamp(&file)?;
        let maximum = file.metadata()?.len();
        let digest = stream(&mut file, &mut io::sink(), Some(maximum))?;
        if before != platform::stamp(&file)? || platform::identity(&file)? != identity {
            return Err(changed());
        }
        platform::check_leaf(&self.inner, name, identity)?;
        self.revalidate()?;
        Ok(Some(MediaObservation { identity, digest }))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaObservation {
    pub identity: MediaIdentity,
    pub digest: MediaDigest,
}

/// An error carrying the owned object even after a partial mutation.
pub struct OwnedMediaFailure<T> {
    pub error: io::Error,
    pub owned: T,
}

impl<T> OwnedMediaFailure<T> {
    /// The content was read, and isn't what was expected.
    pub fn differs(&self) -> bool {
        let source = self.error.get_ref();
        source.is_some_and(|source| source.is::<MediaDiffers>())
    }
}

impl<T> std::fmt::Debug for OwnedMediaFailure<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OwnedMediaFailure")
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

struct Leaf {
    name: OsString,
    file: File,
    identity: Option<MediaIdentity>,
    #[cfg(windows)]
    mutation_access: bool,
}

#[derive(Clone)]
enum StageLease {
    Activity(Arc<crate::activity::ActivityLease>),
    Teardown(Arc<crate::activity::TeardownLease>),
}

impl StageLease {
    fn journal_root(&self) -> &Arc<JournalRoot> {
        match self {
            Self::Activity(lease) => lease.journal_root(),
            Self::Teardown(lease) => lease.journal_root(),
        }
    }

    fn revalidate(&self) -> Result<(), crate::activity::ActivityAdmissionError> {
        match self {
            Self::Activity(lease) => lease.revalidate(),
            Self::Teardown(lease) => lease.revalidate(),
        }
    }
}

/// Exactly one private sibling stage. Drop only closes handles, never unlinks.
pub struct MediaStage {
    parent: Arc<MediaDirectory>,
    name: OsString,
    directory: Option<Arc<MediaDirectory>>,
    leaf: Option<Box<Leaf>>,
    removed: bool,
    // A successful no-replace rename consumed the private leaf name. The open
    // file then owns live destination content and cleanup must never unlink it.
    published: bool,
    /// Why its last clean-up failed.
    cleanup_error: Option<io::Error>,
    #[cfg(windows)]
    payload_delete_pending: Option<Box<OsStr>>,
    #[cfg(windows)]
    directory_delete_pending: bool,
    // Native close can complete a pending deletion; release exclusion last.
    activity: StageLease,
}

impl MediaStage {
    /// Create a unique `.tmp-offload-` sibling. Failures after creation retain
    /// the reservation, even when its identity could not be established.
    pub fn create(
        parent: Arc<MediaDirectory>,
        activity: Arc<crate::activity::ActivityLease>,
    ) -> Result<Self, OwnedMediaFailure<Option<Self>>> {
        Self::create_with_lease(parent, StageLease::Activity(activity))
    }

    // The teardown variant is used only by the opaque empty root carrier.
    fn create_with_lease(
        parent: Arc<MediaDirectory>,
        activity: StageLease,
    ) -> Result<Self, OwnedMediaFailure<Option<Self>>> {
        let mut stage = None;
        match Self::create_into(&mut stage, parent, activity) {
            Ok(()) => stage.ok_or_else(|| OwnedMediaFailure {
                error: changed(),
                owned: None,
            }),
            Err(error) => Err(OwnedMediaFailure {
                error,
                owned: stage,
            }),
        }
    }

    /// `created` holds the stage from just before its folder is made.
    fn create_into(
        created: &mut Option<Self>,
        parent: Arc<MediaDirectory>,
        activity: StageLease,
    ) -> io::Result<()> {
        platform::supported_mutation()?;
        if !Arc::ptr_eq(parent.inner.journal_root(), activity.journal_root()) {
            return Err(invalid("stage belongs to another activity root"));
        }
        activity
            .revalidate()
            .map_err(crate::activity::ActivityAdmissionError::into_io)?;
        parent.revalidate()?;
        let mut random = [0u8; 16];
        getrandom::fill(&mut random).map_err(|error| io::Error::other(error.to_string()))?;
        let stage = created.insert(Self {
            parent,
            activity,
            name: OsString::from(format!(".tmp-offload-{:032x}", u128::from_le_bytes(random))),
            directory: None,
            leaf: None,
            removed: false,
            published: false,
            cleanup_error: None,
            #[cfg(windows)]
            payload_delete_pending: None,
            #[cfg(windows)]
            directory_delete_pending: false,
        });
        stage.revalidate_activity()?;
        let inner = platform::create_directory(&stage.parent.inner, &stage.name)?;
        stage.directory = Some(Arc::new(MediaDirectory { inner }));
        step(MediaPrimitive::StageCreated)?;
        stage.directory.as_ref().ok_or_else(changed)?.revalidate()?;
        stage.revalidate_activity()
    }

    pub fn diagnostic_path(&self) -> PathBuf {
        self.parent.diagnostic_path().join(&self.name)
    }

    fn revalidate_activity(&self) -> io::Result<()> {
        self.activity
            .revalidate()
            .map_err(crate::activity::ActivityAdmissionError::into_io)
    }

    pub fn available_bytes(&self) -> io::Result<u64> {
        self.directory
            .as_ref()
            .ok_or_else(changed)?
            .available_bytes()
    }

    /// Create the sole fresh, empty, offset-zero payload and transfer stage ownership.
    pub fn create_target(self) -> Result<OwnedMediaTarget, OwnedMediaFailure<Self>> {
        self.create_named_target(OsStr::new("payload"))
    }

    /// Create a fresh target retaining the original archive basename.
    pub fn create_named_target(
        mut self,
        name: &OsStr,
    ) -> Result<OwnedMediaTarget, OwnedMediaFailure<Self>> {
        let result = (|| {
            plain_name(name)?;
            self.revalidate_activity()?;
            let directory = self.directory.as_ref().ok_or_else(changed)?;
            directory.revalidate()?;
            let file = platform::create_file(&directory.inner, name)?;
            self.leaf = Some(Box::new(Leaf {
                name: name.to_owned(),
                file,
                identity: None,
                #[cfg(windows)]
                mutation_access: true,
            }));
            let leaf = self.leaf.as_mut().expect("created leaf retained");
            leaf.identity = Some(platform::identity(&leaf.file)?);
            if leaf.file.metadata()?.len() != 0 || leaf.file.stream_position()? != 0 {
                return Err(invalid("media target is not fresh"));
            }
            directory.revalidate()
        })();
        match result {
            Ok(()) => {
                let identity = self
                    .leaf
                    .as_ref()
                    .and_then(|leaf| leaf.identity)
                    .expect("admitted target identity");
                Ok(OwnedMediaTarget {
                    stage: Box::new(self),
                    identity,
                    helper_taken: false,
                })
            }
            Err(error) => Err(OwnedMediaFailure { error, owned: self }),
        }
    }

    /// Cleanup of an unlaunched stage only; launched targets hide this stage.
    pub fn cleanup(&mut self) -> Cleanup {
        self.cleanup_error = self.cleanup_exact().err();
        match &self.cleanup_error {
            None => Cleanup::Complete,
            Some(error) if error.kind() == io::ErrorKind::InvalidData => Cleanup::Refused,
            Some(_) => Cleanup::Pending,
        }
    }

    /// Why its last clean-up failed, if it did.
    pub fn cleanup_error(&self) -> Option<&io::Error> {
        self.cleanup_error.as_ref()
    }

    #[cfg(unix)]
    pub(super) fn cleanup_exact(&mut self) -> io::Result<()> {
        self.revalidate_activity()?;
        if self.removed {
            return Ok(());
        }
        self.parent.revalidate()?;
        let directory = self.directory.as_ref().ok_or_else(changed)?;
        directory.revalidate()?;
        if !self.published
            && let Some(leaf) = &self.leaf
        {
            let identity = leaf.identity.ok_or_else(changed)?;
            platform::check_leaf(&directory.inner, &leaf.name, identity)?;
            step(MediaPrimitive::StageUnlink)?;
            self.revalidate_activity()?;
            platform::check_leaf(&directory.inner, &leaf.name, identity)?;
            platform::remove_leaf(&directory.inner, &leaf.name, &leaf.file)?;
            self.leaf = None;
        }
        step(MediaPrimitive::StageRemove)?;
        self.revalidate_activity()?;
        directory.revalidate()?;
        platform::remove_directory(&self.parent.inner, &self.name, &directory.inner)?;
        self.removed = true;
        Ok(())
    }

    #[cfg(windows)]
    pub(super) fn cleanup_exact(&mut self) -> io::Result<()> {
        self.revalidate_activity()?;
        if self.removed {
            return Ok(());
        }
        self.parent.revalidate()?;
        if self.directory_delete_pending {
            platform::ensure_absent(&self.parent.inner, &self.name)?;
            self.removed = true;
            return Ok(());
        }
        let directory = self.directory.as_ref().ok_or_else(changed)?;
        directory.revalidate()?;
        // A successful rename made this handle live destination content. Keep
        // it retained; cleanup must never set its delete disposition.
        if !self.published {
            if let Some(leaf) = &mut self.leaf {
                let identity = leaf.identity.ok_or_else(changed)?;
                if !leaf.mutation_access {
                    platform::transition_access(&mut leaf.file, true)?;
                    leaf.mutation_access = true;
                }
                platform::check_leaf(&directory.inner, &leaf.name, identity)?;
                step(MediaPrimitive::StageUnlink)?;
                // The mutable leaf borrow is used only after lease validation.
                self.activity
                    .revalidate()
                    .map_err(crate::activity::ActivityAdmissionError::into_io)?;
                platform::check_leaf(&directory.inner, &leaf.name, identity)?;
                platform::mark_delete(&leaf.file)?;
                self.payload_delete_pending = Some(leaf.name.as_os_str().into());
                self.leaf = None; // Close our owned handle before confirming absence.
            }
            if let Some(name) = &self.payload_delete_pending {
                platform::ensure_absent(&directory.inner, name)?;
                self.payload_delete_pending = None;
            }
        }
        step(MediaPrimitive::StageRemove)?;
        self.revalidate_activity()?;
        directory.revalidate()?;
        platform::mark_delete(directory.inner.file())?;
        self.directory_delete_pending = true;
        self.directory = None; // Delete-pending acceptance alone is not completion.
        platform::ensure_absent(&self.parent.inner, &self.name)?;
        self.removed = true;
        Ok(())
    }
}

/// One invocation's target; no writable file or live pathname accessor exists.
pub struct OwnedMediaTarget {
    stage: Box<MediaStage>,
    identity: MediaIdentity,
    helper_taken: bool,
}

#[cfg(unix)]
pub struct HelperTransport<'a> {
    pub target: PathBuf,
    pub descriptor: std::os::fd::BorrowedFd<'a>,
}

impl OwnedMediaTarget {
    #[cfg(windows)]
    pub fn retain_for_helper(&self) -> io::Result<MediaHelperHold> {
        Ok(MediaHelperHold {
            _directory: Arc::clone(self.stage.directory.as_ref().ok_or_else(changed)?),
            _file: self
                .stage
                .leaf
                .as_ref()
                .ok_or_else(changed)?
                .file
                .try_clone()?,
        })
    }
    /// Actual retained destination root; observations do not mint this handle.
    pub fn journal_root(&self) -> &Arc<JournalRoot> {
        self.stage.parent.inner.journal_root()
    }

    /// Refusal evidence only: true never establishes helper quiescence.
    pub fn helper_transport_issued(&self) -> bool {
        self.helper_taken
    }

    pub fn identity(&self) -> MediaIdentity {
        self.identity
    }

    pub fn available_bytes(&self) -> io::Result<u64> {
        self.stage.available_bytes()
    }

    #[cfg(unix)]
    pub fn helper_transport(&mut self) -> io::Result<HelperTransport<'_>> {
        use std::os::fd::{AsFd, AsRawFd};
        if self.helper_taken {
            return Err(invalid("media target already used by a helper"));
        }
        self.revalidate()?;
        let file = &self.stage.leaf.as_ref().expect("target leaf").file;
        if file.metadata()?.len() != 0 {
            return Err(invalid("helper target is not empty"));
        }
        self.helper_taken = true;
        #[cfg(any(target_os = "linux", target_os = "android"))]
        let target = PathBuf::from(format!("/proc/self/fd/{}", file.as_raw_fd()));
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let target = PathBuf::from(format!("/dev/fd/{}", file.as_raw_fd()));
        Ok(HelperTransport {
            target,
            descriptor: file.as_fd(),
        })
    }

    /// Windows path-helper containment has not been qualified. Refuse prelaunch.
    #[cfg(windows)]
    pub fn helper_transport(&mut self) -> io::Result<()> {
        Err(unsupported())
    }

    /// Issue the empty stage file for direct Windows helper streaming.
    #[cfg(windows)]
    pub fn issue_stage_file(&mut self) -> io::Result<std::fs::File> {
        if self.helper_taken {
            return Err(invalid("media target already used by a helper"));
        }
        self.revalidate()?;
        let file = &self.stage.leaf.as_ref().expect("target leaf").file;
        if file.metadata()?.len() != 0 {
            return Err(invalid("helper target is not empty"));
        }
        self.helper_taken = true;
        file.try_clone()
    }

    /// Caller must prove the actual helper writer has quiesced with successful
    /// execution. No runner status or supplied boolean grants that proof here.
    pub fn prepare_after_successful_helper(
        self,
        expected: &MediaDigest,
    ) -> Result<PreparedMedia, OwnedMediaFailure<Self>> {
        if !self.helper_taken {
            return Err(OwnedMediaFailure {
                error: invalid("helper target was not issued"),
                owned: self,
            });
        }
        self.prepare(expected)
    }

    /// Caller must independently prove actual writer quiescence, including on
    /// nonzero exit. Unknown writer lifetime must retain this object instead.
    pub fn cleanup_after_helper_quiescence(&mut self) -> Cleanup {
        self.stage.cleanup()
    }

    /// Copy one retained no-follow plain source into this fresh target, streaming.
    pub fn copy_from(
        mut self,
        source: &MediaDirectory,
        name: &OsStr,
        expected: &MediaDigest,
    ) -> Result<PreparedMedia, OwnedMediaFailure<Self>> {
        let result = (|| {
            if self.helper_taken {
                return Err(invalid("helper target cannot be reused"));
            }
            plain_name(name)?;
            self.revalidate()?;
            source.revalidate()?;
            let mut input = platform::open_source(&source.inner, name)?
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
            let identity = platform::identity(&input)?;
            let before = platform::stamp(&input)?;
            let output = &mut self.stage.leaf.as_mut().expect("target leaf").file;
            if output.metadata()?.len() != 0 || output.stream_position()? != 0 {
                return Err(invalid("local copy target is not fresh"));
            }
            step(MediaPrimitive::PreparationWrite)?;
            let digest = stream(&mut input, output, Some(expected.size))?;
            if before != platform::stamp(&input)? || digest != *expected {
                return Err(changed());
            }
            platform::check_leaf(&source.inner, name, identity)?;
            source.revalidate()
        })();
        if let Err(error) = result {
            return Err(OwnedMediaFailure { error, owned: self });
        }
        self.prepare(expected)
    }

    fn revalidate(&self) -> io::Result<()> {
        self.stage.revalidate_activity()?;
        let directory = self.stage.directory.as_ref().ok_or_else(changed)?;
        directory.revalidate()?;
        let leaf = self.stage.leaf.as_ref().ok_or_else(changed)?;
        if platform::identity(&leaf.file)? != self.identity() {
            return Err(changed());
        }
        platform::check_leaf(&directory.inner, &leaf.name, self.identity())
    }

    fn prepare(mut self, expected: &MediaDigest) -> Result<PreparedMedia, OwnedMediaFailure<Self>> {
        let result = (|| {
            self.revalidate()?;
            let file = &mut self.stage.leaf.as_mut().expect("target leaf").file;
            let before = platform::stamp(file)?;
            file.seek(SeekFrom::Start(0))?;
            step(MediaPrimitive::PreparationRead)?;
            let digest = stream(file, &mut io::sink(), Some(expected.size))?;
            if digest != *expected {
                return Err(differs("media size or SHA256 mismatch"));
            }
            if before != platform::stamp(file)? {
                return Err(changed());
            }
            step(MediaPrimitive::FileSync)?;
            file.sync_all()?;
            if before != platform::stamp(file)? {
                return Err(changed());
            }
            self.revalidate()?;
            Ok((digest, before))
        })();
        match result {
            Ok((digest, stamp)) => Ok(PreparedMedia {
                target: self,
                digest,
                stamp,
            }),
            Err(error) => Err(OwnedMediaFailure { error, owned: self }),
        }
    }
}

/// A quiescent, independently hashed and file-synced owned source.
pub struct PreparedMedia {
    target: OwnedMediaTarget,
    digest: MediaDigest,
    stamp: platform::Stamp,
}

/// Read-only helper input borrowed from an immutable prepared source. The
/// caller brackets the actual archive/readback operation with revalidation.
pub struct ArchiveSource<'a> {
    prepared: &'a PreparedMedia,
    path: PathBuf,
}

#[cfg(windows)]
pub struct MediaHelperHold {
    _directory: Arc<MediaDirectory>,
    _file: File,
}

impl ArchiveSource<'_> {
    #[cfg(windows)]
    pub fn retain_for_helper(&self) -> io::Result<MediaHelperHold> {
        self.prepared.target.retain_for_helper()
    }
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> &OsStr {
        &self
            .prepared
            .target
            .stage
            .leaf
            .as_ref()
            .expect("prepared leaf")
            .name
    }

    pub fn digest(&self) -> &MediaDigest {
        self.prepared.digest()
    }

    pub fn identity(&self) -> MediaIdentity {
        self.prepared.identity()
    }

    /// Pass this exact descriptor through the existing helper pass_fds adapter.
    #[cfg(unix)]
    pub fn descriptor(&self) -> Option<std::os::fd::BorrowedFd<'_>> {
        #[cfg(any(target_os = "linux", target_os = "android"))]
        {
            use std::os::fd::AsFd;
            Some(
                self.prepared
                    .target
                    .stage
                    .directory
                    .as_ref()
                    .expect("prepared stage")
                    .inner
                    .as_fd(),
            )
        }
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        {
            None
        }
    }

    /// Directory descriptor for a linked archive. The path string is not authority.
    #[cfg(target_os = "ios")]
    pub fn stage_directory(&self) -> std::os::fd::BorrowedFd<'_> {
        use std::os::fd::AsFd;
        self.prepared
            .target
            .stage
            .directory
            .as_ref()
            .expect("prepared stage")
            .inner
            .as_fd()
    }

    /// macOS can't traverse a directory descriptor by path, so the helper is
    /// started inside this held stage parent and reads `path()` relative to it.
    #[cfg(target_os = "macos")]
    pub fn anchor(&self) -> std::os::fd::BorrowedFd<'_> {
        use std::os::fd::AsFd;
        self.prepared.target.stage.parent.inner.as_fd()
    }

    pub fn revalidate(&self) -> io::Result<()> {
        self.prepared.revalidate_source()
    }
}

impl std::fmt::Debug for PreparedMedia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedMedia")
            .field("identity", &self.identity())
            .field("digest", &self.digest)
            .finish()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PublicationEffect {
    NotPublished,
    Published,
    AlreadyPresent,
    Conflict,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confirmation {
    Confirmed,
    Unverified,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Durability {
    Synced,
    Unproven,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cleanup {
    Complete,
    Pending,
    Refused,
}

#[derive(Debug)]
pub struct PublicationReceipt {
    pub effect: PublicationEffect,
    pub confirmation: Confirmation,
    pub file_durability: Durability,
    pub parent_durability: Durability,
    pub cleanup: Cleanup,
    pub identity: Option<MediaIdentity>,
    /// Why its folder couldn't be synced. The file is there all the same.
    pub parent_error: Option<io::Error>,
    pub error: Option<io::Error>,
}

impl PreparedMedia {
    /// Borrow an original-basename read-only input; no writable clone escapes.
    /// A successful helper exit alone does not establish archive recoverability.
    pub fn archive_source(&mut self) -> io::Result<ArchiveSource<'_>> {
        self.check_source_binding()?;
        #[cfg(windows)]
        {
            let leaf = self.target.stage.leaf.as_mut().ok_or_else(changed)?;
            // Even a failed transition may have closed mutation access. Keep
            // that uncertainty until a fresh retained-object admission succeeds.
            leaf.mutation_access = false;
            platform::transition_access(&mut leaf.file, false)?;
        }
        self.revalidate_source()?;
        let directory = self.target.stage.directory.as_ref().ok_or_else(changed)?;
        let leaf = self.target.stage.leaf.as_ref().ok_or_else(changed)?;
        #[cfg(target_os = "macos")]
        let path = {
            let _ = directory;
            Path::new(&self.target.stage.name).join(&leaf.name)
        };
        #[cfg(not(target_os = "macos"))]
        let path = platform::archive_path(&directory.inner, &leaf.name)?;
        Ok(ArchiveSource {
            prepared: self,
            path,
        })
    }

    fn revalidate_source(&self) -> io::Result<()> {
        self.check_source_binding()?;
        let mut reader = &self.target.stage.leaf.as_ref().ok_or_else(changed)?.file;
        reader.seek(SeekFrom::Start(0))?;
        if stream(&mut reader, &mut io::sink(), Some(self.digest.size))? != self.digest {
            return Err(changed());
        }
        self.check_source_binding()
    }

    fn check_source_binding(&self) -> io::Result<()> {
        self.target.revalidate()?;
        let file = &self.target.stage.leaf.as_ref().ok_or_else(changed)?.file;
        if platform::stamp(file)? != self.stamp {
            return Err(changed());
        }
        Ok(())
    }
    pub fn digest(&self) -> &MediaDigest {
        &self.digest
    }
    pub fn identity(&self) -> MediaIdentity {
        self.target.identity()
    }
    pub fn cleanup(&mut self) -> Cleanup {
        self.target.stage.cleanup()
    }
    pub fn cleanup_error(&self) -> Option<&io::Error> {
        self.target.stage.cleanup_error()
    }

    /// Close the file once it's published. Only Windows and Android still hold
    /// it open then, and on Windows no other program can open it while they do.
    pub fn let_go(&mut self) {
        let stage = &mut self.target.stage;
        if stage.published {
            stage.leaf = None;
        }
    }

    /// Create-only publication. Any postmutation failure preserves Published;
    /// receipts keep effect, confirmation, durability and cleanup independent.
    pub fn publish(&mut self, destination: &MediaDirectory, name: &OsStr) -> PublicationReceipt {
        self.publish_using(
            destination,
            name,
            |source, source_name, file, destination, name| {
                platform::publish(source, source_name, file, destination, name)
                    .map(|()| cfg!(any(target_os = "android", windows)))
            },
        )
    }

    fn publish_using(
        &mut self,
        destination: &MediaDirectory,
        name: &OsStr,
        publish: impl FnOnce(
            &platform::Directory,
            &OsStr,
            &File,
            &platform::Directory,
            &OsStr,
        ) -> io::Result<bool>,
    ) -> PublicationReceipt {
        let mut receipt = PublicationReceipt {
            effect: PublicationEffect::NotPublished,
            confirmation: Confirmation::Unverified,
            file_durability: if cfg!(windows) {
                Durability::Unproven
            } else {
                Durability::Synced
            },
            parent_durability: Durability::Unproven,
            cleanup: Cleanup::Pending,
            identity: None,
            parent_error: None,
            error: None,
        };
        let result = (|| {
            plain_name(name)?;
            platform::supported_mutation()?;
            if !Arc::ptr_eq(
                destination.inner.journal_root(),
                self.target.stage.activity.journal_root(),
            ) {
                return Err(invalid("publication belongs to another activity root"));
            }
            self.target.stage.revalidate_activity()?;
            #[cfg(windows)]
            {
                let leaf = self.target.stage.leaf.as_mut().ok_or_else(changed)?;
                if !leaf.mutation_access {
                    platform::transition_access(&mut leaf.file, true)?;
                    leaf.mutation_access = true;
                }
                // The sharing transition briefly permits other writers.
                // ReFS stamps can remain unchanged after a same-size write.
                // Repeat on retries, including after a prior digest refusal.
                self.revalidate_source()?;
                // A same-content rewrite during the bridge can invalidate the
                // preparation flush even when the digest and stamp still match.
                step(MediaPrimitive::FileSync)?;
                self.target
                    .stage
                    .leaf
                    .as_ref()
                    .ok_or_else(changed)?
                    .file
                    .sync_all()?;
                self.check_source_binding()?;
                receipt.file_durability = Durability::Synced;
            }
            self.target.revalidate()?;
            if platform::stamp(&self.target.stage.leaf.as_ref().expect("prepared leaf").file)?
                != self.stamp
            {
                return Err(changed());
            }
            destination.revalidate()?;
            if !self.identity().same_volume(destination.identity()) {
                return Err(invalid("media publication crosses volumes"));
            }
            let directory = self
                .target
                .stage
                .directory
                .as_ref()
                .expect("prepared stage");
            step(MediaPrimitive::BeforePublish)?;
            self.target.revalidate()?;
            if platform::stamp(&self.target.stage.leaf.as_ref().expect("prepared leaf").file)?
                != self.stamp
            {
                return Err(changed());
            }
            destination.revalidate()?;
            match publish(
                &directory.inner,
                &self.target.stage.leaf.as_ref().expect("prepared leaf").name,
                &self.target.stage.leaf.as_ref().expect("prepared leaf").file,
                &destination.inner,
                name,
            ) {
                Ok(consumed_stage_name) => {
                    self.target.stage.published = consumed_stage_name;
                    receipt.effect = PublicationEffect::Published;
                    receipt.identity = Some(self.identity());
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    match destination.observe_file(name) {
                        Ok(Some(observed)) if observed.digest == self.digest => {
                            receipt.effect = PublicationEffect::AlreadyPresent;
                            receipt.file_durability = Durability::Unproven;
                            receipt.identity = Some(observed.identity);
                        }
                        Ok(_) => {
                            receipt.effect = PublicationEffect::Conflict;
                            return Ok(());
                        }
                        Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                            receipt.effect = PublicationEffect::Conflict;
                            return Ok(());
                        }
                        Err(error) => return Err(error),
                    }
                }
                Err(error) => return Err(error),
            }
            step(MediaPrimitive::AfterPublish)?;
            self.target.stage.revalidate_activity()?;
            // Final-name confirmation includes content and retained chain checks.
            let observation = destination.observe_file(name)?.ok_or_else(changed)?;
            if Some(observation.identity) != receipt.identity || observation.digest != self.digest {
                return Err(changed());
            }
            destination.revalidate()?;
            receipt.confirmation = Confirmation::Confirmed;
            match step(MediaPrimitive::ParentSync).and_then(|()| destination.inner.sync()) {
                Ok(()) => receipt.parent_durability = Durability::Synced,
                Err(error) => receipt.parent_error = Some(error),
            }
            receipt.cleanup = self.cleanup();
            // Cleanup/sync are separate effects; confirm again at completion.
            step(MediaPrimitive::Completion)?;
            self.target.stage.revalidate_activity()?;
            let completion = destination.observe_file(name)?.ok_or_else(changed)?;
            if Some(completion.identity) != receipt.identity || completion.digest != self.digest {
                return Err(changed());
            }
            destination.revalidate()?;
            Ok(())
        })();
        if let Err(error) = result {
            receipt.confirmation = Confirmation::Unverified;
            receipt.error = Some(error)
        }
        receipt
    }
}

fn components(relative: &Path) -> io::Result<Vec<OsString>> {
    relative
        .components()
        .map(|component| match component {
            Component::Normal(name) => {
                plain_name(name)?;
                Ok(name.to_os_string())
            }
            _ => Err(invalid("media directory requires a plain relative path")),
        })
        .collect()
}

fn utf8_name(name: &OsStr) -> io::Result<&str> {
    name.to_str()
        .ok_or_else(|| invalid("media name must be portable UTF-8"))
}

fn plain_name(name: &OsStr) -> io::Result<()> {
    let text = utf8_name(name)?;
    crate::name_admission::check_portable_component(text)
        .map_err(|_| invalid("invalid media basename"))
}

#[derive(Debug)]
struct MediaChanged;

impl std::fmt::Display for MediaChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("retained media binding changed")
    }
}

impl std::error::Error for MediaChanged {}

#[derive(Debug)]
struct MediaDiffers(&'static str);

impl std::fmt::Display for MediaDiffers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for MediaDiffers {}

fn differs(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, MediaDiffers(message))
}
fn invalid(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
pub(crate) fn changed() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, MediaChanged)
}
pub(crate) fn is_changed(error: &io::Error) -> bool {
    error
        .get_ref()
        .is_some_and(|source| source.is::<MediaChanged>())
}
#[cfg(windows)]
fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "native media helper containment is unproven",
    )
}

#[cfg(test)]
mod tests;
