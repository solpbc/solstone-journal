// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::journal_root::JournalEntryKind;

/// Lossless no-follow entry observation. Equality includes native change stamps.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaEntry {
    pub name: OsString,
    pub kind: JournalEntryKind,
    pub identity: MediaIdentity,
    pub size: u64,
    pub(super) stamp: platform::Stamp,
}

impl MediaEntry {
    /// A descriptive change revision, including the private native stamp.
    /// Comparing it supplies no IO or settlement capability.
    pub fn observation_revision(&self) -> io::Result<String> {
        let bytes = serde_json::to_vec(&serde_json::json!({
            "name":self.name.to_str().ok_or_else(changed)?,
            "kind":self.kind.revision_token(),"identity":self.identity,
            "size":self.size,"native_stamp":self.stamp,
        }))
        .map_err(io::Error::other)?;
        Ok(format!("{:x}", Sha256::digest(bytes)))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MediaRead {
    pub entry: MediaEntry,
    pub bytes: Vec<u8>,
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CensusClass {
    Evidence,
    Entered,
    Ordinary,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CensusEntry {
    Evidence(MediaEntry),
    Entered(MediaEntry),
    Ordinary {
        name: OsString,
        kind: JournalEntryKind,
        identity: MediaIdentity,
    },
}

impl CensusEntry {
    pub(crate) fn name(&self) -> &OsStr {
        match self {
            Self::Evidence(entry) | Self::Entered(entry) => entry.name.as_os_str(),
            Self::Ordinary { name, .. } => name.as_os_str(),
        }
    }

    pub(crate) fn kind(&self) -> JournalEntryKind {
        match self {
            Self::Evidence(entry) | Self::Entered(entry) => entry.kind,
            Self::Ordinary { kind, .. } => *kind,
        }
    }

    pub(crate) fn identity(&self) -> MediaIdentity {
        match self {
            Self::Evidence(entry) | Self::Entered(entry) => entry.identity,
            Self::Ordinary { identity, .. } => *identity,
        }
    }

    fn same_pass_entry(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Evidence(left), Self::Evidence(right)) => left == right,
            (Self::Evidence(_), _) | (_, Self::Evidence(_)) => false,
            _ => {
                self.name() == other.name()
                    && self.kind() == other.kind()
                    && self.identity() == other.identity()
            }
        }
    }
}

pub(crate) fn same_census_pass(first: &[CensusEntry], second: &[CensusEntry]) -> bool {
    first.len() == second.len()
        && first
            .iter()
            .zip(second)
            .all(|(left, right)| left.same_pass_entry(right))
}

pub(crate) fn census_after_first_enumeration() -> io::Result<()> {
    step(MediaPrimitive::AfterFirstEnumeration)
}

/// Thread-local counters recorded while tracing read-only census walks.
#[cfg(any(test, feature = "test-hooks"))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CensusTrace {
    pub walks: usize,
    pub root_revalidations: usize,
    pub directory_passes: usize,
    pub entry_stats: usize,
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    static CENSUS_TRACE: std::cell::RefCell<Option<CensusTrace>> = const { std::cell::RefCell::new(None) };
}

/// Run `operation` while counting census walks, canonical root checks,
/// directory enumeration passes, and per-entry stat/open calls on this thread.
#[cfg(any(test, feature = "test-hooks"))]
pub fn run_with_census_trace<T>(operation: impl FnOnce() -> T) -> (T, CensusTrace) {
    CENSUS_TRACE.with(|slot| {
        assert!(slot.borrow().is_none(), "nested census trace");
        *slot.borrow_mut() = Some(CensusTrace::default());
    });
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            CENSUS_TRACE.with(|slot| {
                slot.borrow_mut().take();
            });
        }
    }
    let _guard = Guard;
    let result = operation();
    let trace = CENSUS_TRACE.with(|slot| slot.borrow_mut().take().unwrap_or_default());
    (result, trace)
}

#[inline]
pub(crate) fn record_census_walk() {
    #[cfg(any(test, feature = "test-hooks"))]
    CENSUS_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            trace.walks = trace.walks.saturating_add(1);
        }
    });
}

#[inline]
pub(crate) fn record_root_revalidation() {
    #[cfg(any(test, feature = "test-hooks"))]
    CENSUS_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            trace.root_revalidations = trace.root_revalidations.saturating_add(1);
        }
    });
}

#[inline]
pub(crate) fn record_census_pass() {
    #[cfg(any(test, feature = "test-hooks"))]
    CENSUS_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            trace.directory_passes = trace.directory_passes.saturating_add(1);
        }
    });
}

#[inline]
pub(crate) fn record_census_stat() {
    #[cfg(any(test, feature = "test-hooks"))]
    CENSUS_TRACE.with(|slot| {
        if let Some(trace) = slot.borrow_mut().as_mut() {
            trace.entry_stats = trace.entry_stats.saturating_add(1);
        }
    });
}

impl MediaDirectory {
    /// Validate only the retained relative ancestor chain below the journal root.
    /// Callers must bracket the overall read-only walk with canonical root revalidation.
    pub(crate) fn revalidate_chain(&self) -> io::Result<()> {
        self.inner.revalidate_chain()
    }

    pub(crate) fn stamp(&self) -> io::Result<platform::Stamp> {
        self.inner.stamp()
    }

    /// Existing-only child open for the read-only census walk. Preserves portable
    /// name admission and relative chain checks without re-walking ancestors above root.
    pub(crate) fn open_child_in_census(&self, name: &OsStr) -> io::Result<Option<Arc<Self>>> {
        plain_name(name)?;
        Ok(self
            .inner
            .open_child_in_census(name)?
            .map(|inner| Arc::new(Self { inner })))
    }

    pub(crate) fn census_pass(
        &self,
        maximum: usize,
        classify: &dyn Fn(&OsStr, JournalEntryKind) -> CensusClass,
    ) -> io::Result<Option<Vec<CensusEntry>>> {
        record_census_pass();
        platform::census_entries(&self.inner, maximum, classify)
    }

    /// Two guarded census enumeration passes using relative chain checks and
    /// skipping stat/open calls on ordinary entries.
    pub(crate) fn census_entries_in_walk(
        &self,
        maximum: usize,
        classify: &dyn Fn(&OsStr, JournalEntryKind) -> CensusClass,
    ) -> io::Result<Option<Vec<CensusEntry>>> {
        self.revalidate_chain()?;
        let before = self.inner.stamp()?;
        let Some(first) = self.census_pass(maximum, classify)? else {
            self.revalidate_chain()?;
            return Ok(None);
        };
        step(MediaPrimitive::AfterFirstEnumeration)?;
        self.revalidate_chain()?;
        if self.inner.stamp()? != before {
            return Err(changed());
        }
        let Some(second) = self.census_pass(maximum, classify)? else {
            return Err(changed());
        };
        self.revalidate_chain()?;
        if !same_census_pass(&first, &second) || self.inner.stamp()? != before {
            return Err(changed());
        }
        Ok(Some(second))
    }

    /// Existing-only child admission retaining the entire actual parent chain.
    pub fn open_child(&self, name: &OsStr) -> io::Result<Option<Arc<Self>>> {
        plain_name(name)?;
        self.revalidate()?;
        let child = self
            .inner
            .open_child(name)?
            .map(|inner| Arc::new(Self { inner }));
        self.revalidate()?;
        Ok(child)
    }

    /// Two guarded complete walks. None means the limit was exceeded, never
    /// empty coverage. This does not freeze writers or mint destructive authority.
    pub fn entries(&self, maximum: usize) -> io::Result<Option<Vec<MediaEntry>>> {
        self.listed(maximum, platform::entries, |first, second| first == second)
    }

    /// `entries`, keeping UTF-8 names the portable rules refuse, such as old
    /// logs named with a colon. A name that is not UTF-8 still refuses. Only
    /// for an observer that classifies every name itself: such a name still
    /// cannot be opened or read through this type.
    pub fn entries_keeping_any_name(&self, maximum: usize) -> io::Result<Option<Vec<MediaEntry>>> {
        self.listed(
            maximum,
            platform::entries_keeping_any_name,
            |first, second| first == second,
        )
    }

    /// `entries_keeping_any_name` for the activity census, which decides its own
    /// evidence. Between the two walks an entry `evidence` selects must not change
    /// at all; any other entry must keep its name, kind and identity, but its size
    /// and times may move, because a live journal keeps appending to its logs and
    /// touching its directories while the census runs. The directory's own stamp
    /// still holds, so an entry added, removed or renamed still refuses.
    pub fn census_entries(
        &self,
        maximum: usize,
        evidence: impl Fn(&MediaEntry) -> bool,
    ) -> io::Result<Option<Vec<MediaEntry>>> {
        self.listed(
            maximum,
            platform::entries_keeping_any_name,
            |first, second| {
                first.len() == second.len()
                    && first.iter().zip(second).all(|(left, right)| {
                        if evidence(left) || evidence(right) {
                            left == right
                        } else {
                            left.name == right.name
                                && left.kind == right.kind
                                && left.identity == right.identity
                        }
                    })
            },
        )
    }

    fn listed(
        &self,
        maximum: usize,
        list: fn(&platform::Directory, usize) -> io::Result<Option<Vec<MediaEntry>>>,
        same: impl Fn(&[MediaEntry], &[MediaEntry]) -> bool,
    ) -> io::Result<Option<Vec<MediaEntry>>> {
        self.revalidate()?;
        let before = self.inner.stamp()?;
        let Some(first) = list(&self.inner, maximum)? else {
            self.revalidate()?;
            return Ok(None);
        };
        step(MediaPrimitive::AfterFirstEnumeration)?;
        self.revalidate()?;
        if self.inner.stamp()? != before {
            return Err(changed());
        }
        let Some(second) = list(&self.inner, maximum)? else {
            return Err(changed());
        };
        self.revalidate()?;
        if !same(&first, &second) || self.inner.stamp()? != before {
            return Err(changed());
        }
        Ok(Some(second))
    }

    /// Read one existing regular file by descriptor. Recheck its binding and
    /// change stamp after the reader finishes, before returning its result.
    pub fn with_read_file<T>(
        &self,
        name: &OsStr,
        read: impl FnOnce(File) -> T,
    ) -> io::Result<Option<T>> {
        plain_name(name)?;
        self.revalidate()?;
        let Some(file) = platform::open_source(&self.inner, name)? else {
            return Ok(None);
        };
        let entry = platform::entry_from_file(name, &file)?;
        let result = read(file.try_clone()?);
        if platform::entry_from_file(name, &file)? != entry
            || platform::entry(&self.inner, name)? != Some(entry)
        {
            return Err(changed());
        }
        self.revalidate()?;
        Ok(Some(result))
    }

    /// Read a bounded prefix, allowing files larger than the prefix budget.
    pub fn read_prefix(&self, name: &OsStr, maximum: usize) -> io::Result<Option<MediaRead>> {
        self.read_observed(name, maximum, false)
    }

    /// Read complete bytes, refusing oversize files before allocating a buffer.
    pub fn read_file_bounded(&self, name: &OsStr, maximum: usize) -> io::Result<Option<MediaRead>> {
        self.read_observed(name, maximum, true)
    }

    fn read_observed(
        &self,
        name: &OsStr,
        maximum: usize,
        whole: bool,
    ) -> io::Result<Option<MediaRead>> {
        plain_name(name)?;
        self.revalidate()?;
        let Some(mut file) = platform::open_source(&self.inner, name)? else {
            self.revalidate()?;
            return Ok(None);
        };
        let entry = platform::entry_from_file(name, &file)?;
        if whole && u128::from(entry.size) > maximum as u128 {
            return Err(invalid("observed file exceeds byte limit"));
        }
        let length = usize::try_from(u128::from(entry.size).min(maximum as u128))
            .map_err(|_| invalid("observed prefix exceeds address space"))?;
        let mut bytes = vec![0; length];
        step(MediaPrimitive::BeforePrefixRead)?;
        file.read_exact(&mut bytes).map_err(|error| {
            if error.kind() == io::ErrorKind::UnexpectedEof {
                changed()
            } else {
                error
            }
        })?;
        step(MediaPrimitive::AfterPrefixRead)?;
        if platform::entry_from_file(name, &file)? != entry
            || platform::entry(&self.inner, name)? != Some(entry.clone())
        {
            return Err(changed());
        }
        self.revalidate()?;
        Ok(Some(MediaRead {
            complete: length as u128 == u128::from(entry.size),
            entry,
            bytes,
        }))
    }
}
