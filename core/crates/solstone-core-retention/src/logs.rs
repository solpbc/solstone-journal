// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Operational log and cache retention: one scanner over a table of classes.
//!
//! # Eleven bespoke functions, or one table
//!
//! The reference has a separate scanner per class. Four of them already delegate to a
//! shared one, and reading the other six shows why: every class is the same operation
//! parameterised three ways — *where to look*, *how to date an entry*, and *what kind
//! of entry to remove*. So this is a table, and adding a class is a row.
//!
//! That is not tidiness. A per-class function is a per-class place to forget the
//! containment check, the symlink check, or the exemption — and the reference has
//! eleven of them, one of which forgot something (below).
//!
//! # 🔴 The subsystem that prunes logs did not prune its own
//!
//! `health/pruning-runs/<day>.jsonl` is a pre-oplog raw-media audit location. New
//! offload audits use canonical leaves under `chronicle/<day>/health/`, but this
//! separate **row in the table below** still ages out historical root-level files.
//!
//! ⚠ `health/retention.log` is a historical append-only file rather than a set of
//! dated ones, so any pre-migration content needs line-date compaction rather than
//! deletion. It remains a [`Compactable`] below for that deferred cleanup.
//!
//! # ⛔ Two classes reach inside the chronicle
//!
//! `chronicle_health_logs` prunes `chronicle/<day>/health/`, which sits beside the
//! owner's streams. A glob that walked one directory too far would delete recordings,
//! and the only thing standing between those two outcomes is that `health` is a
//! reserved name a stream cannot take. So this module refuses to remove anything it
//! cannot place under a declared class root, and a test asserts that a plan over a
//! journal holding real segments names none of their files.

use std::path::{Path, PathBuf};

use jiff::civil::Date;
use jiff::tz::Offset;
use jiff::{Span, Timestamp};
use solstone_core_journal_io::paths::{DirEntryKind, is_day_key, list_dir_entries};

/// Where a class's entries live, relative to the journal root.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Location {
    /// Entries directly inside one fixed directory.
    Fixed(&'static str),
    /// Entries inside `<base>/<*>[/<tail>]`, one level of expansion.
    ///
    /// ⛔ Exactly one level. A recursive walk is how a log pruner reaches content it
    /// was never meant to see.
    Expand {
        base: &'static str,
        tail: Option<&'static str>,
    },
}

/// How an entry's day is determined.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DatedBy {
    /// The expanded directory component, as `YYYYMMDD`.
    ExpandedDir,
    /// The filename stem, as `YYYYMMDD`.
    Stem,
    /// The filename stem, as epoch milliseconds.
    StemEpochMillis,
    /// The stem's leading `YYYYMMDD`, when the stem is exactly that or goes on
    /// with `.`: a day file and the side file a shared append moves a cut-short
    /// line into (`<day>.wedged-<stamp>-line-<n>.jsonl`) age together.
    StemDayPrefix,
    /// The entry's own modification time.
    ///
    /// ⚠ The weakest dating available, and used only where there is nothing else: a
    /// cache directory whose name carries no date. A restored copy reads as young,
    /// which keeps it.
    Mtime,
}

/// What kind of entry a class removes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    File,
    Directory,
}

/// Which leaves in a class root are eligible for retention.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeafMatcher {
    /// Extensions an entry must carry, or empty for any extension.
    ///
    /// ⚠ Extensions rather than glob patterns: every existing pattern is `*.<ext>`,
    /// and a glob engine here would be a second place for a path to be interpreted.
    Extensions(&'static [&'static str]),
    /// A finite set of exact leaf names.
    Exact(&'static [&'static str]),
    /// Exact leaves plus numbered rotated backups.
    ExactAndNumberedBackups {
        exact: &'static [&'static str],
        numbered_prefix: &'static str,
    },
}

impl LeafMatcher {
    fn matches(self, name: &str, extension: Option<&str>) -> bool {
        match self {
            Self::Extensions(extensions) => {
                extensions.is_empty()
                    || extension.is_some_and(|extension| {
                        extensions
                            .iter()
                            .any(|wanted| wanted.eq_ignore_ascii_case(extension))
                    })
            }
            Self::Exact(names) => names.contains(&name),
            Self::ExactAndNumberedBackups {
                exact,
                numbered_prefix,
            } => {
                exact.contains(&name)
                    || name.strip_prefix(numbered_prefix).is_some_and(|suffix| {
                        !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
                    })
            }
        }
    }

    /// Existing extension classes explicitly allow file symlinks so the removal door
    /// can unlink the leaf without following it. Exact legacy-log classes retain every
    /// symlink: only a real regular file can be an old whole-file log.
    fn permits_file_symlink(self) -> bool {
        matches!(self, Self::Extensions(_))
    }
}

/// One class of prunable operational data.
#[derive(Clone, Copy, Debug)]
pub struct Class {
    pub name: &'static str,
    pub location: Location,
    pub leaf: LeafMatcher,
    pub dated_by: DatedBy,
    pub entry: EntryKind,
    /// Stem suffixes never pruned, however old.
    pub exempt_stem_suffixes: &'static [&'static str],
    /// Leaf prefixes never pruned, however old.
    pub exempt_leaf_prefixes: &'static [&'static str],
    /// The longest this class is kept, in days, whatever the journal's window.
    /// A shorter window still wins.
    pub max_days: Option<u32>,
}

/// Every class, mirroring the reference's `CLASS_NAMES` plus legacy whole-file logs.
///
/// The count matters only because a plan asserts it covered every row.
pub const CLASSES: &[Class] = &[
    Class {
        name: "root_task_log",
        location: Location::Fixed(""),
        leaf: LeafMatcher::Exact(&["task_log.txt"]),
        dated_by: DatedBy::Mtime,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "health_diagnostic_logs",
        location: Location::Fixed("health"),
        leaf: LeafMatcher::Exact(&[
            "retention.log",
            "heartbeat.log",
            "steward.log",
            "service.log",
        ]),
        dated_by: DatedBy::Mtime,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "supervisor_logs",
        location: Location::Fixed(""),
        leaf: LeafMatcher::ExactAndNumberedBackups {
            exact: &["supervisor.log"],
            numbered_prefix: "supervisor.",
        },
        dated_by: DatedBy::Mtime,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "chronicle_task_log",
        location: Location::Expand {
            base: "chronicle",
            tail: None,
        },
        leaf: LeafMatcher::Exact(&["task_log.txt"]),
        dated_by: DatedBy::ExpandedDir,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "chronicle_health_logs",
        location: Location::Expand {
            base: "chronicle",
            tail: Some("health"),
        },
        leaf: LeafMatcher::Extensions(&["log", "jsonl"]),
        dated_by: DatedBy::ExpandedDir,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        // Canonical oplogs require a descriptor-bound lease probe before removal;
        // `oplog_retention` owns that separate liveness-gated pass.
        exempt_leaf_prefixes: &["oplog--"],
        max_days: None,
    },
    Class {
        name: "talent_run_logs",
        location: Location::Expand {
            base: "talents",
            tail: None,
        },
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::StemEpochMillis,
        entry: EntryKind::File,
        // ⛔ A live run's log. Deleting it truncates a talent mid-run.
        exempt_stem_suffixes: &["_active"],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "talent_day_index",
        location: Location::Fixed("talents"),
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::Stem,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "cogitate_history_cache",
        location: Location::Fixed(".cache/cogitate-history"),
        leaf: LeafMatcher::Extensions(&[]),
        dated_by: DatedBy::Mtime,
        entry: EntryKind::Directory,
        // ⚠ A cache session may be a symlink, but the contained removal door
        // resolves and refuses such a link instead of unlinking it. Keep it out
        // of this class until the door can offer an explicit link-only primitive.
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "tokens",
        location: Location::Fixed("tokens"),
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::Stem,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "local_inference",
        location: Location::Fixed("health/local-inference"),
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::Stem,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "awareness_logs",
        location: Location::Fixed("awareness"),
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::Stem,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "config_actions",
        location: Location::Fixed("config/actions"),
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::Stem,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    Class {
        name: "facet_logs",
        location: Location::Expand {
            base: "facets",
            tail: Some("logs"),
        },
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::Stem,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
    // The start and end of JSON answers a model never finished. They hold what
    // the model wrote about the owner's day, so they go after about a week
    // whatever the journal's log window.
    Class {
        name: "incomplete_answers",
        location: Location::Fixed("health/incomplete-answers"),
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::StemDayPrefix,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: Some(7),
    },
    // Historical root-level pruning audit files, retained for deferred cleanup.
    Class {
        name: "pruning_runs",
        location: Location::Fixed("health/pruning-runs"),
        leaf: LeafMatcher::Extensions(&["jsonl"]),
        dated_by: DatedBy::Stem,
        entry: EntryKind::File,
        exempt_stem_suffixes: &[],
        exempt_leaf_prefixes: &[],
        max_days: None,
    },
];

/// A log entry the planner has judged prunable.
///
/// ⛔ Only this module can build one, and only from a class's declared location, so
/// the removal verb cannot be handed a path that no class produced. The chronicle
/// sits under one of those locations, which is why the guarantee is structural rather
/// than a check at the call site.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogTarget {
    class: &'static str,
    rel: String,
    kind: EntryKind,
    day: Date,
    bytes: u64,
}

impl LogTarget {
    pub fn class(&self) -> &'static str {
        self.class
    }
    pub fn rel(&self) -> &str {
        &self.rel
    }
    pub fn kind(&self) -> EntryKind {
        self.kind
    }
    pub fn day(&self) -> Date {
        self.day
    }
    pub fn bytes(&self) -> u64 {
        self.bytes
    }
}

/// Why an entry was examined and kept.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Kept {
    /// Inside the retention window.
    TooYoung(Date),
    /// Exempt whatever its age.
    Exempt,
    /// ⚠ Could not be dated. Kept, and named: an undateable log is not an old one.
    Undateable,
    /// Not the kind of entry this class removes, or not a matching extension.
    NotAMatch,
    /// An old-named talent index was empty, or at least one row was still recent.
    ContentNotFullyOld,
    /// An old-named talent index could not be read at all.
    ContentUnreadable { day: Date, detail: String },
}

/// One examined-and-kept entry.
#[derive(Clone, Debug)]
pub struct Retained {
    pub class: &'static str,
    pub rel: String,
    pub reason: Kept,
}

/// What a log-retention pass would do, before it does anything.
#[derive(Clone, Debug, Default)]
pub struct LogPlan {
    pub prunable: Vec<LogTarget>,
    pub retained: Vec<Retained>,
    /// Classes whose root does not exist. ⚠ Ordinary, and reported so a plan that
    /// found nothing can be told apart from a journal laid out differently.
    pub absent_classes: Vec<&'static str>,
}

impl LogPlan {
    pub fn examined(&self) -> usize {
        self.prunable.len().saturating_add(self.retained.len())
    }

    pub fn bytes(&self) -> u64 {
        self.prunable
            .iter()
            .map(LogTarget::bytes)
            .fold(0u64, u64::saturating_add)
    }

    /// Prunable entries of one class.
    pub fn by_class(&self, class: &str) -> Vec<&LogTarget> {
        self.prunable
            .iter()
            .filter(|target| target.class == class)
            .collect()
    }
}

/// The configured log-retention window.
#[derive(Clone, Copy, Debug, Default)]
pub struct LogPolicy {
    pub days: u32,
    /// 🔴 Off unless explicitly armed, like the media policy.
    pub enabled: bool,
}

// ⛔ `Default` is derived, and both defaults matter: `enabled: false` keeps the
// destructive path off, and `days: 0` is an unset window that keeps rather than a
// zero-day window that prunes everything. `plan` enforces the second.

/// Parse a `YYYYMMDD` component.
/// The leading `YYYYMMDD` of a stem that is exactly a day or goes on with `.`.
fn parse_day_prefix(stem: &str) -> Option<Date> {
    let (day, rest) = stem.split_at_checked(8)?;
    (rest.is_empty() || rest.starts_with('.'))
        .then(|| parse_day(day))
        .flatten()
}

fn parse_day(text: &str) -> Option<Date> {
    solstone_core_time::parse_day(text)
}

/// The UTC day of an instant counted in `units` since the epoch.
///
/// A count past the last representable instant is later than any cutoff, so it
/// dates as the last representable day; one before the first is undateable.
pub(crate) fn utc_day_since_epoch(
    units: i64,
    to_instant: impl FnOnce(i64) -> Result<Timestamp, jiff::Error>,
) -> Option<Date> {
    match to_instant(units) {
        Ok(when) => Some(Offset::UTC.to_datetime(when).date()),
        Err(_) if units > 0 => Some(Date::MAX),
        Err(_) => None,
    }
}

/// The UTC day of a count of whole seconds since the epoch.
pub(crate) fn utc_day_from_seconds(seconds: i64) -> Option<Date> {
    utc_day_since_epoch(seconds, |seconds| Timestamp::new(seconds, 0))
}

/// `today` less `days` calendar days, or `None` past the representable calendar.
pub(crate) fn days_before(today: Date, days: u64) -> Option<Date> {
    let span = Span::new().try_days(i64::try_from(days).ok()?).ok()?;
    today.checked_sub(span).ok()
}

/// Valid direct Chronicle day directories, without following a replaced root or day.
pub(crate) fn chronicle_days(journal: &Path) -> Vec<Date> {
    let chronicle = journal.join("chronicle");
    if !is_real_directory(&chronicle) {
        return Vec::new();
    }
    let Ok(entries) = list_dir_entries(&chronicle) else {
        return Vec::new();
    };
    entries
        .into_iter()
        .filter(|entry| entry.kind == DirEntryKind::Directory)
        .filter_map(|entry| entry.name.into_string().ok())
        .filter(|name| is_day_key(name))
        .filter_map(|name| parse_day(&name))
        .collect()
}

/// Whether `path` is an actual directory rather than a symlink to one.
fn is_real_directory(path: &Path) -> bool {
    matches!(path.symlink_metadata(), Ok(metadata) if metadata.file_type().is_dir())
}

/// Parse an epoch-millisecond stem into a UTC date.
///
/// ⚠ The reference reads this in local time. This reads UTC, which can differ by one
/// day near midnight — always in the direction of the file appearing to belong to a
/// different day, never of an in-window file falling out of the window by more than
/// that day. Recorded rather than hidden.
fn parse_epoch_millis(text: &str) -> Option<Date> {
    let millis: i64 = text.parse().ok()?;
    utc_day_since_epoch(millis, Timestamp::from_millisecond)
}

/// The stem and extension of a filename.
fn split_name(name: &str) -> (&str, Option<&str>) {
    match name.rsplit_once('.') {
        // A leading-dot name is a hidden file, not an extension.
        Some((stem, extension)) if !stem.is_empty() => (stem, Some(extension)),
        _ => (name, None),
    }
}

/// Bytes reclaimed by removing a real cache directory, without following symlinks.
fn directory_bytes(path: &Path) -> u64 {
    let own = path.symlink_metadata().map_or(0, |meta| meta.len());
    let Ok(entries) = list_dir_entries(path) else {
        return own;
    };
    entries.into_iter().fold(own, |total, entry| {
        let bytes = if entry.kind == DirEntryKind::Directory {
            directory_bytes(&entry.path)
        } else {
            entry.path.symlink_metadata().map_or(0, |meta| meta.len())
        };
        total.saturating_add(bytes)
    })
}

fn entry_bytes(path: &Path, kind: EntryKind) -> u64 {
    match kind {
        EntryKind::File => path
            .symlink_metadata()
            .map_or(0, |meta| if meta.is_file() { meta.len() } else { 0 }),
        EntryKind::Directory => directory_bytes(path),
    }
}

/// Whether an old-named talent day index is safe to remove.
///
/// An index is a denormalized view across talent runs, so its filename is only a
/// first filter. Every row that carries an epoch-millisecond `ts` must fall on a
/// UTC day outside the window before the index can go.
///
/// A line that is not such a row is skipped, not a reason to keep the file. Rows
/// from talents finishing together could interleave into torn lines, and every
/// reader of the index skips a line it cannot parse, so a torn line holds nothing
/// to protect. Counting one as a reason to keep would hold the index, and report
/// it, forever.
fn talent_day_index_is_fully_old(path: &Path, cutoff: Date) -> Result<bool, String> {
    let contents =
        std::fs::read(path).map_err(|error| format!("could not read talent day-index: {error}"))?;
    let mut lines = 0usize;
    for line in contents.split(|byte| *byte == b'\n') {
        if line.trim_ascii().is_empty() {
            continue;
        }
        lines = lines.saturating_add(1);
        let row_day = serde_json::from_slice::<serde_json::Value>(line)
            .ok()
            .and_then(|row| row.get("ts").and_then(serde_json::Value::as_i64))
            .and_then(|millis| utc_day_since_epoch(millis, Timestamp::from_millisecond));
        if row_day.is_some_and(|day| day >= cutoff) {
            return Ok(false);
        }
    }
    Ok(lines > 0)
}

/// Every directory a class's entries are found in, with the expanded component.
fn class_roots(journal: &Path, class: &Class) -> Option<Vec<(PathBuf, Option<String>)>> {
    match class.location {
        Location::Fixed(rel) => {
            let path = journal.join(rel);
            is_real_directory(&path).then(|| vec![(path, None)])
        }
        Location::Expand { base, tail } => {
            let base_path = journal.join(base);
            if !is_real_directory(&base_path) {
                return None;
            }
            let entries = list_dir_entries(&base_path).ok()?;
            let mut roots = Vec::new();
            for entry in entries {
                // ⛔ Directories only, and never a symlink: `DirEntryKind` reports
                // kinds without following links, so a link out of the journal
                // cannot become a pruning root.
                if entry.kind != DirEntryKind::Directory {
                    continue;
                }
                let Some(name) = entry.name.to_str() else {
                    continue;
                };
                let path = match tail {
                    Some(tail) => entry.path.join(tail),
                    None => entry.path.clone(),
                };
                if is_real_directory(&path) {
                    roots.push((path, Some(name.to_owned())));
                }
            }
            (!roots.is_empty()).then_some(roots)
        }
    }
}

/// Decide what a log-retention pass would remove. **Reads only.**
pub fn plan(journal: &Path, policy: &LogPolicy, today: Date) -> LogPlan {
    let mut built = LogPlan::default();
    if !policy.enabled || policy.days == 0 {
        // ⛔ `days: 0` is not "prune everything". An unset window keeps.
        return built;
    }
    let Some(window_cutoff) = days_before(today, u64::from(policy.days)) else {
        return built;
    };

    for class in CLASSES {
        let cutoff = match class.max_days {
            Some(max_days) if max_days < policy.days => {
                match days_before(today, u64::from(max_days)) {
                    Some(capped) => capped,
                    None => continue,
                }
            }
            _ => window_cutoff,
        };
        let Some(roots) = class_roots(journal, class) else {
            built.absent_classes.push(class.name);
            continue;
        };
        for (root, expanded) in roots {
            let Ok(entries) = list_dir_entries(&root) else {
                continue;
            };
            for entry in entries {
                let Some(name) = entry.name.to_str() else {
                    continue;
                };
                // A journal rel is `/`-separated on every platform; Windows
                // would otherwise spell it with backslashes, which callers
                // matching journal keys never see and removal cannot contain.
                let rel = match entry.path.strip_prefix(journal) {
                    Ok(rel) => rel
                        .components()
                        .map(|component| component.as_os_str().to_string_lossy())
                        .collect::<Vec<_>>()
                        .join("/"),
                    Err(_) => continue,
                };
                let retained = |reason| Retained {
                    class: class.name,
                    rel: rel.clone(),
                    reason,
                };

                let wanted = match class.entry {
                    EntryKind::File => DirEntryKind::File,
                    EntryKind::Directory => DirEntryKind::Directory,
                };
                let matches_file_symlink = class.entry == EntryKind::File
                    && class.leaf.permits_file_symlink()
                    && entry.kind == DirEntryKind::Other
                    && matches!(entry.path.symlink_metadata(), Ok(meta) if meta.file_type().is_symlink())
                    // A link to a directory is not a file target. Keep the directory
                    // case closed until the door has a link-only removal primitive.
                    && !entry.path.is_dir();
                if entry.kind != wanted && !matches_file_symlink {
                    built.retained.push(retained(Kept::NotAMatch));
                    continue;
                }
                let (stem, extension) = split_name(name);
                if !class.leaf.matches(name, extension) {
                    built.retained.push(retained(Kept::NotAMatch));
                    continue;
                }
                if class
                    .exempt_stem_suffixes
                    .iter()
                    .any(|suffix| stem.ends_with(suffix))
                {
                    built.retained.push(retained(Kept::Exempt));
                    continue;
                }
                if class
                    .exempt_leaf_prefixes
                    .iter()
                    .any(|prefix| name.starts_with(prefix))
                {
                    built.retained.push(retained(Kept::Exempt));
                    continue;
                }

                let day = match class.dated_by {
                    DatedBy::ExpandedDir => expanded.as_deref().and_then(parse_day),
                    DatedBy::Stem => parse_day(stem),
                    DatedBy::StemEpochMillis => parse_epoch_millis(stem),
                    DatedBy::StemDayPrefix => parse_day_prefix(stem),
                    DatedBy::Mtime => entry
                        .path
                        .symlink_metadata()
                        .ok()
                        .and_then(|meta| meta.modified().ok())
                        .and_then(|when| {
                            let seconds =
                                when.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
                            utc_day_from_seconds(i64::try_from(seconds).ok()?)
                        }),
                };
                // ⛔ Fail closed. An entry that cannot be dated is kept and named.
                let Some(day) = day else {
                    built.retained.push(retained(Kept::Undateable));
                    continue;
                };
                if day >= cutoff {
                    built.retained.push(retained(Kept::TooYoung(day)));
                    continue;
                }
                if class.name == "talent_day_index" {
                    match talent_day_index_is_fully_old(&entry.path, cutoff) {
                        Ok(true) => {}
                        Ok(false) => {
                            built.retained.push(retained(Kept::ContentNotFullyOld));
                            continue;
                        }
                        Err(detail) => {
                            built
                                .retained
                                .push(retained(Kept::ContentUnreadable { day, detail }));
                            continue;
                        }
                    }
                }
                let bytes = entry_bytes(&entry.path, class.entry);
                built.prunable.push(LogTarget {
                    class: class.name,
                    rel,
                    kind: class.entry,
                    day,
                    bytes,
                });
            }
        }
    }
    built
}

/// The cutoff a window implies, for a caller that wants to explain a plan.
pub fn cutoff(policy: &LogPolicy, today: Date) -> Option<Date> {
    (policy.enabled && policy.days > 0)
        .then(|| days_before(today, u64::from(policy.days)))
        .flatten()
}

/// The day a target's name encodes, formatted the way the journal writes days.
pub fn day_key(day: Date) -> String {
    format!("{:04}{:02}{:02}", day.year(), day.month(), day.day())
}

// ---------------------------------------------------------------------------
// Append-only logs, which are compacted rather than deleted
// ---------------------------------------------------------------------------

/// How a line in an append-only log carries its date.
///
/// The historical `health/retention.log` is **JSONL despite its extension**, carrying
/// an ISO-8601 `timestamp`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineDate {
    /// A JSON object with an ISO-8601 `timestamp` field.
    JsonTimestampField,
}

/// An append-only log that is compacted by line date rather than deleted.
#[derive(Clone, Copy, Debug)]
pub struct Compactable {
    pub name: &'static str,
    pub rel: &'static str,
    pub line_date: LineDate,
}

/// Every append-only log this pass compacts.
pub const COMPACTABLE: &[Compactable] = &[Compactable {
    name: "retention_log",
    rel: "health/retention.log",
    line_date: LineDate::JsonTimestampField,
}];

/// A proposed rewrite of one append-only log.
///
/// ⛔ Carries the bytes it would write. The caller performing it does not re-read or
/// re-decide, so what is written is what was shown — the same contract the media plan
/// has, and it matters more here because a rewrite is not reversible by re-running.
#[derive(Clone, Debug)]
pub struct Compaction {
    name: &'static str,
    rel: String,
    contents: Vec<u8>,
    pub lines_total: usize,
    pub lines_dropped: usize,
    /// ⚠ Lines kept because they could not be dated. Never dropped.
    pub undateable_kept: usize,
    pub bytes_before: u64,
    pub bytes_after: u64,
}

impl Compaction {
    pub fn name(&self) -> &'static str {
        self.name
    }
    pub fn rel(&self) -> &str {
        &self.rel
    }
    pub fn contents(&self) -> &[u8] {
        &self.contents
    }
    pub fn lines_kept(&self) -> usize {
        self.lines_total.saturating_sub(self.lines_dropped)
    }
}

/// The date a line carries, or `None` if it carries none this reader understands.
fn line_day(line: &[u8], format: LineDate) -> Option<Date> {
    match format {
        LineDate::JsonTimestampField => {
            let row: serde_json::Value = serde_json::from_slice(line).ok()?;
            let stamped = row.get("timestamp")?.as_str()?;
            // The reference writes a naive local ISO instant; accept an offset too.
            solstone_core_time::parse_rfc3339(stamped)
                .map(|when| when.date())
                .ok()
                .or_else(|| {
                    jiff::civil::DateTime::strptime("%Y-%m-%dT%H:%M:%S%.f", stamped)
                        .map(|when| when.date())
                        .ok()
                })
        }
    }
}

/// Decide how each append-only log would be compacted. **Reads only.**
///
/// Returns an entry only where something would actually change, so a caller cannot
/// rewrite a file to identical bytes and reset its mtime for nothing.
pub fn plan_compactions(
    journal: &Path,
    policy: &LogPolicy,
    today: Date,
    plan: &LogPlan,
) -> Vec<Compaction> {
    let Some(cutoff) = cutoff(policy, today) else {
        return Vec::new();
    };
    let mut planned = Vec::new();
    for log in COMPACTABLE {
        // A planned rel is '/'-separated on every platform.
        if plan
            .prunable
            .iter()
            .any(|target| Path::new(target.rel()) == Path::new(log.rel))
        {
            continue;
        }
        let path = journal.join(log.rel);
        let Ok(original) = std::fs::read(&path) else {
            continue;
        };
        let mut kept: Vec<u8> = Vec::with_capacity(original.len());
        let mut total = 0usize;
        let mut dropped = 0usize;
        let mut undateable = 0usize;
        for line in original.split_inclusive(|byte| *byte == b'\n') {
            total = total.saturating_add(1);
            let bare = line.strip_suffix(b"\n").unwrap_or(line);
            match line_day(bare, log.line_date) {
                Some(day) if day < cutoff => dropped = dropped.saturating_add(1),
                Some(_) => kept.extend_from_slice(line),
                // ⛔ Fail closed. An undateable line is kept, and counted so a
                // receipt can say the compaction did not understand it.
                None => {
                    undateable = undateable.saturating_add(1);
                    kept.extend_from_slice(line);
                }
            }
        }
        if dropped == 0 {
            continue;
        }
        planned.push(Compaction {
            name: log.name,
            rel: log.rel.to_owned(),
            bytes_before: original.len() as u64,
            bytes_after: kept.len() as u64,
            contents: kept,
            lines_total: total,
            lines_dropped: dropped,
            undateable_kept: undateable,
        });
    }
    planned
}

#[cfg(all(test, feature = "full-tests"))]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;

    use super::{LogPolicy, plan};

    #[test]
    fn log_deletion_cancelled_while_blocked_leaves_the_file() {
        let root = tempfile::tempdir().unwrap();
        let journal = root.path();
        let rel = "config/actions/20200101.jsonl";
        let path = journal.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"row\n").unwrap();
        let today = jiff::civil::date(2026, 10, 18);
        let planned = plan(
            journal,
            &LogPolicy {
                days: 1,
                enabled: true,
            },
            today,
        );
        assert!(
            planned
                .prunable
                .iter()
                .any(|target| std::path::Path::new(target.rel()) == std::path::Path::new(rel)),
            "planner did not admit the dated action log"
        );
        let entered = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        let entered_flag = Arc::clone(&entered);
        let release_flag = Arc::clone(&release);
        let journal_path = journal.to_path_buf();
        let targets = planned.prunable;
        let worker = thread::spawn(move || {
            crate::door::remove_logs_checked(&journal_path, &targets, &|| {
                entered_flag.store(true, Ordering::Release);
                while !release_flag.load(Ordering::Acquire) {
                    thread::yield_now();
                }
                Err("stopped".into())
            })
        });
        for _ in 0..1_000_000 {
            if entered.load(Ordering::Acquire) {
                break;
            }
            thread::yield_now();
        }
        assert!(
            entered.load(Ordering::Acquire),
            "deletion checkpoint never started"
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"row\n");
        release.store(true, Ordering::Release);
        let outcome = worker.join().unwrap();
        assert!(outcome.halted.is_some());
        assert_eq!(std::fs::read(&path).unwrap(), b"row\n");
    }
}
