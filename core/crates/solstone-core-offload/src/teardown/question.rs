// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner is asked before a turn-off deletes a backup. The record says
//! what offload uploaded, and it can be short of a line without showing it, so
//! what is in the backup is held against it. An upload it doesn't name, and a
//! copy it no longer checks whose file isn't here, may be the only one there is.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use solstone_core_backup::teardown_configuration::TeardownConfiguration;
use solstone_core_backup::{TurnOffProof, backup_setup_fingerprint};
use solstone_core_backup_runtime::JournalChange;
use solstone_core_backup_runtime::erase_paths::pattern_for;
use solstone_core_backup_runtime::teardown::owned::{
    BackupLook, LookRefusal, Snapshot, SnapshotKind, StoredFiles, Take, TeardownOperation,
};
use solstone_core_journal_io::JournalRoot;
use solstone_core_retention::archive_moves::current_archive_id;
use solstone_core_retention::brought_back::{BroughtBack, Line};
use solstone_core_retention::layout::content_rel_with_layout;
use solstone_core_retention::let_go::Digests;
use solstone_core_trash::backup_erase::pattern_in_trash;

use super::{
    Amount, Observed, Reading, TeardownQuestion, TeardownRunRefusal, observe_coverage, passes_over,
};

/// How long telling uploads apart by their stored pieces may take. Past it, the
/// owner is asked about every upload the record doesn't name, and every named one
/// that can't be told from those by its size.
const COMPARING: Duration = Duration::from_secs(5 * 60);

/// How long looking for uploaded files that aren't here may take. Without an
/// answer the turn-off is refused.
const SEARCHING: Duration = Duration::from_secs(30 * 60);

/// What a turn-off rests on. Its reader checks it again before each step.
#[derive(Default)]
pub(super) struct Basis {
    /// Everything in the backup was accounted for or asked about, so a record that
    /// is short of a line is no reason to refuse.
    pub looked: bool,
    copies: Option<Copies>,
    /// Uploaded files that aren't here and that the storage doesn't have either.
    pub gone: BTreeSet<String>,
    /// What shows that, for a hosted turn-off to save before it deletes anything.
    pub proof: Option<TurnOffProof>,
}

#[derive(Default)]
struct Copies {
    /// Every line the look went by. A record that has lost one since can't say
    /// what else is only in the backup.
    lines: BTreeSet<String>,
    /// Copies that may be missing here: the owner said yes to them, or the
    /// backup doesn't hold them either.
    settled: BTreeSet<String>,
    /// Copies whose files are why the owner wasn't asked.
    relied_on: BTreeSet<String>,
}

impl Basis {
    pub(super) fn still_holds(
        &self,
        root: &Arc<JournalRoot>,
        observed: &Observed,
    ) -> Result<(), JournalChange> {
        let Some(copies) = &self.copies else {
            return Ok(());
        };
        let journal = brought_back(root, observed, &self.gone);
        let (looked, now) = (
            copies.lines.len(),
            copies.lines.intersection(&ids(&journal)).count(),
        );
        if now < looked {
            return Err(JournalChange::Record { looked, now });
        }
        let missing = journal.missing();
        let new = missing
            .iter()
            .filter(|line| !copies.settled.contains(line.id()))
            .count();
        if new > 0 {
            return Err(JournalChange::Missing { new });
        }
        let looked = copies.relied_on.len();
        let now = journal
            .lines()
            .filter(|line| copies.relied_on.contains(line.id()) && journal.holds(line))
            .count();
        if now != looked {
            return Err(JournalChange::Here { looked, now });
        }
        Ok(())
    }
}

/// Look at the backup once and decide what a turn-off may delete. `Err` is the
/// question, or why the storage couldn't be asked. A record that refuses by
/// itself is left to the reader, and then the storage is never asked.
pub(super) fn decide(
    operation: &mut TeardownOperation,
    root: &Arc<JournalRoot>,
    configuration: &TeardownConfiguration,
    version: &str,
    answer: Option<&str>,
) -> Result<Basis, TeardownRunRefusal> {
    let digests = Digests::default();
    // The reader finds the same again, and gives its own reason.
    let left_to_the_reader = || Basis {
        looked: true,
        ..Basis::default()
    };
    let reading = Reading::new(true, &digests);
    let Ok(observed) = observe_coverage(root, configuration, None, &reading) else {
        return Ok(left_to_the_reader());
    };
    let short = super::record_incomplete(root, &observed.catalog, configuration);
    let never_offloaded = observed.catalog.days.is_empty() && !short;
    let hosted = configuration.binding().is_some();
    if !observed.absent.is_empty() && (short || !passes_over()) {
        return Ok(left_to_the_reader());
    }
    let look = operation.look(configuration, version);
    // Files that aren't here come before any question: no answer stands in for
    // seeing that the storage doesn't have them either.
    let mut lost = Lost::default();
    if !observed.absent.is_empty() {
        let seen = look
            .as_ref()
            .ok()
            .and_then(|look| lost_everywhere(operation, look, root, configuration, &observed));
        match seen {
            Some(seen) => lost = seen,
            None => return Ok(left_to_the_reader()),
        }
    }
    let Lost {
        gone,
        proof,
        snapshots: listed,
    } = lost;
    let look = match look {
        Ok(look) => look,
        // It has nothing of this journal's to delete any more.
        Err(LookRefusal::TakenOver) => return Ok(Basis::default()),
        Err(LookRefusal::Unreached(_)) if never_offloaded && hosted => {
            operation.may_take(Take::Everything);
            return Ok(Basis::default());
        }
        Err(LookRefusal::Unreached(refusal)) if short => {
            return Err(TeardownRunRefusal::BackupUnread(refusal.cause()));
        }
        Err(LookRefusal::Unreached(refusal)) => return Err(TeardownRunRefusal::Remote(refusal)),
    };
    operation.may_take(Take::These(look.names.clone()));
    let journal = brought_back(root, &observed, &gone);
    let missing = journal.missing();
    let ask = |question: TeardownQuestion| {
        Err(TeardownRunRefusal::Question(Box::new(TeardownQuestion {
            changed: answer.is_some(),
            ..question
        })))
    };
    // A yes to the widest question is a yes to any that could follow from
    // reading more, so an answer doesn't depend on how far this got last time.
    let unchecked = question(Some(&look.names), &[], &missing);
    let yes_to_all = Basis {
        looked: true,
        copies: Some(Copies {
            lines: ids(&journal),
            settled: missing.iter().map(|line| line.id().to_owned()).collect(),
            ..Copies::default()
        }),
        gone: gone.clone(),
        proof,
    };
    if !short && answer == Some(&unchecked.code) {
        return Ok(yes_to_all);
    }
    let snapshots = match listed.map_or_else(|| operation.snapshots(&look), Ok) {
        Ok(snapshots) => snapshots,
        Err(cause) if short => return Err(TeardownRunRefusal::BackupUnread(cause)),
        Err(_) if never_offloaded && hosted => return Ok(Basis::default()),
        Err(cause) => {
            return ask(TeardownQuestion {
                unread: Some(cause),
                ..unchecked
            });
        }
    };
    let record = Record::new(&journal);
    let uploads = snapshots
        .iter()
        .filter(|one| one.kind != SnapshotKind::Journal)
        .collect::<Vec<_>>();
    let (named, unnamed): (Vec<&Snapshot>, Vec<&Snapshot>) =
        uploads.into_iter().partition(|upload| record.names(upload));
    // A copy the backup doesn't hold is lost whether or not it's deleted, and one
    // in an upload that is asked about whole is asked about there.
    let held: BTreeSet<&str> = named
        .iter()
        .flat_map(|upload| record.lines_naming(upload))
        .map(|line| line.id())
        .collect();
    let missing: Vec<_> = missing
        .into_iter()
        .filter(|line| held.contains(line.id()))
        .collect();
    let whole_here: Vec<_> = named
        .into_iter()
        .filter(|upload| {
            let mut lines = record.lines_naming(upload).into_iter();
            lines.all(|line| {
                journal.holds(&line) && !missing.iter().any(|missing| missing.id() == line.id())
            })
        })
        .collect();
    let doubtful = whole_here
        .iter()
        .filter(|named| unnamed.iter().any(|upload| alike(upload, named)));
    let widest: Vec<_> = unnamed.iter().chain(doubtful).copied().collect();
    let widest = question(None, &widest, &missing);
    if unnamed.is_empty() && missing.is_empty() || answer == Some(&widest.code) {
        return Ok(yes_to_all);
    }
    let Some((same, replaced)) = compare(operation, &look, &unnamed, &whole_here) else {
        return ask(widest);
    };
    let left: Vec<_> = unnamed
        .into_iter()
        .filter(|upload| !same.contains_key(&upload.id))
        .chain(replaced.into_values())
        .collect();
    let narrowed = question(None, &left, &missing);
    if (!left.is_empty() || !missing.is_empty()) && answer != Some(&narrowed.code) {
        return ask(narrowed);
    }
    let relied_on = same
        .values()
        .flat_map(|named| record.lines_naming(named))
        .map(|line| line.id().to_owned())
        .collect();
    Ok(Basis {
        looked: true,
        copies: yes_to_all.copies.map(|copies| Copies {
            relied_on,
            ..copies
        }),
        gone: yes_to_all.gone,
        proof: yes_to_all.proof,
    })
}

/// Uploaded files that are nowhere.
#[derive(Default)]
struct Lost {
    gone: BTreeSet<String>,
    proof: Option<TurnOffProof>,
    /// What the storage lists, when it had to be asked.
    snapshots: Option<Vec<Snapshot>>,
}

/// Whether the storage has none of the uploaded files that aren't here. Then
/// deleting it loses nothing of them. `None` when it has one, or can't be sure.
fn lost_everywhere(
    operation: &TeardownOperation,
    look: &BackupLook,
    root: &Arc<JournalRoot>,
    configuration: &TeardownConfiguration,
    observed: &Observed,
) -> Option<Lost> {
    let hosted = configuration.binding();
    let setup = backup_setup_fingerprint(configuration.backup(), hosted);
    let Some(storage) = operation.storage_id(look) else {
        // Only the end of a turn-off that saw it before leaves so little.
        let saved = TurnOffProof::saved(root, setup.as_ref().filter(|_| hosted.is_some())?)?;
        let ends = saved.gone().is_superset(&observed.absent) && operation.nothing_opens(look);
        return (ends && look.names.is_empty()).then(|| Lost {
            gone: observed.absent.clone(),
            proof: Some(saved),
            snapshots: Some(Vec::new()),
        });
    };
    let until = Instant::now() + SEARCHING;
    let snapshots = operation.snapshots(look).ok()?;
    let segments = observed.catalog.days.iter().flat_map(|day| &day.segments);
    let lines = segments.flat_map(|segment| {
        let active = segment.active.iter();
        active.map(move |witness| Line { segment, witness })
    });
    let mut places = BTreeSet::new();
    let mut read = BTreeMap::<&str, StoredFiles>::new();
    for line in lines.filter(|line| observed.absent.contains(line.id())) {
        let (segment, witness) = (line.segment, line.witness);
        if witness.repository_id.as_ref() != Some(&storage) {
            return None;
        }
        // An erase that took something out of an upload gave it a new id. Both can
        // be there, if it stopped before it was done.
        let recorded = witness.snapshot_id.as_str();
        let current = current_archive_id(root.canonical_path(), recorded);
        for upload in snapshots.iter().filter(|one| {
            one.id == current || one.id == recorded || one.original.as_deref() == Some(recorded)
        }) {
            if !read.contains_key(upload.id.as_str()) {
                let limit = until.checked_duration_since(Instant::now())?;
                read.insert(&upload.id, operation.stored_files(look, upload, limit)?);
            }
            if read[upload.id.as_str()].contains_key(&witness.file.name) {
                return None;
            }
        }
        places.insert(content_rel_with_layout(
            &segment.day,
            &segment.stream,
            witness.segment_dir.as_ref()?,
            &witness.file.name,
            witness.layout?,
        ));
    }
    // A backup of the journal can still have one of them, where it was or in an
    // item in the trash.
    let patterns: Vec<_> = places
        .iter()
        .map(|place| pattern_for(place))
        .flat_map(|place| [pattern_in_trash(&place), place])
        .collect();
    let limit = until.checked_duration_since(Instant::now())?;
    if operation.in_a_backup(look, &snapshots, &patterns, limit)? {
        return None;
    }
    let gone = observed.absent.clone();
    let proof = match hosted {
        Some(_) => Some(TurnOffProof::new(root, setup?, storage, gone.clone())?),
        None => None,
    };
    Some(Lost {
        gone,
        proof,
        snapshots: Some(snapshots),
    })
}

fn ids(journal: &BroughtBack<'_>) -> BTreeSet<String> {
    journal.lines().map(|line| line.id().to_owned()).collect()
}

/// The record beside the recordings that are here now, at the sizes already
/// measured.
fn brought_back<'a>(
    root: &'a Arc<JournalRoot>,
    observed: &'a Observed,
    gone: &BTreeSet<String>,
) -> BroughtBack<'a> {
    let sizes: BTreeMap<_, _> = observed
        .local
        .files
        .iter()
        .map(|file| {
            let key = &file.key;
            (
                (
                    key.day.as_str(),
                    key.stream.as_str(),
                    key.layout,
                    key.segment_dir.as_str(),
                    key.name.as_str(),
                ),
                file.bytes,
            )
        })
        .collect();
    BroughtBack::new(root, &observed.catalog, move |line, layout, folder| {
        let (day, stream) = (line.segment.day.as_str(), line.segment.stream.as_str());
        let name = line.witness.file.name.as_str();
        sizes.get(&(day, stream, layout, folder, name)).copied()
    })
    .without(gone | &observed.let_go)
}

/// The record's lines by the upload they name.
struct Record<'a> {
    lines: BTreeMap<&'a str, Vec<Line<'a>>>,
    /// Older lines give the first characters of an id.
    lengths: BTreeSet<usize>,
}

impl<'a> Record<'a> {
    fn new(journal: &BroughtBack<'a>) -> Self {
        let mut lines = BTreeMap::<_, Vec<_>>::new();
        for line in journal.lines() {
            let id = line.witness.snapshot_id.as_str();
            if id.len() >= 8 {
                lines.entry(id).or_default().push(line);
            }
        }
        Self {
            lengths: lines.keys().map(|id| id.len()).collect(),
            lines,
        }
    }

    fn lines_naming(&self, upload: &Snapshot) -> Vec<Line<'a>> {
        // An erase that took something out of an upload gave it a new id.
        let ids = [Some(&upload.id), upload.original.as_ref()];
        ids.into_iter()
            .flatten()
            .flat_map(|id| self.lengths.iter().filter_map(|length| id.get(..*length)))
            .filter_map(|id| self.lines.get(id))
            .flatten()
            .copied()
            .collect()
    }

    /// Whether the record says what all of an upload is.
    fn names(&self, upload: &Snapshot) -> bool {
        let lines = self.lines_naming(upload);
        let files: BTreeSet<_> = lines.iter().map(Line::content).collect();
        let mut names: Vec<&str> = files.iter().map(|file| file.3).collect();
        let all_named = upload.paths.iter().all(|path| {
            let name = path.rsplit(['/', '\\']).next();
            let at = names.iter().position(|named| Some(*named) == name);
            at.map(|at| names.swap_remove(at)).is_some()
        });
        // With a file erased, only the names of what it held are left.
        let whole = upload.files == Some(upload.paths.len() as u64);
        let bytes: u64 = files.iter().map(|file| file.4).sum();
        !upload.paths.is_empty()
            && all_named
            && (!whole || upload.bytes.is_none_or(|stored| stored == bytes))
    }
}

/// Whether two uploads may hold the same, or two versions of one recording, by
/// what the listing says.
fn alike(upload: &Snapshot, named: &Snapshot) -> bool {
    upload.kind == SnapshotKind::Upload
        && upload.folder().is_some()
        && named.folder().is_some()
        && upload.files.is_some()
        && upload.bytes.is_some()
        && (upload.files, upload.bytes) == (named.files, named.bytes)
}

type ById<'a> = BTreeMap<String, &'a Snapshot>;

/// Of `unnamed`, the uploads that hold just what one of `here` holds, by the
/// stored pieces their files are made of. And those of `here` that differ from an
/// unnamed one only in the pieces: a file's size is all that's known of what is
/// here, so what's here may be the other one, and these no longer count as here.
/// `None` if that couldn't be finished.
///
/// Whole uploads are compared, so with several files in one, another version of
/// only one of them isn't seen. The unnamed upload is asked about all the same,
/// and the count can be one short.
fn compare<'a>(
    operation: &TeardownOperation,
    look: &BackupLook,
    unnamed: &[&Snapshot],
    here: &[&'a Snapshot],
) -> Option<(ById<'a>, ById<'a>)> {
    let until = Instant::now() + COMPARING;
    let mut read = BTreeMap::<String, StoredFiles>::new();
    let mut stored = |upload: &Snapshot| {
        if let Some(files) = read.get(&upload.id) {
            return Some(files.clone());
        }
        let limit = until.checked_duration_since(Instant::now())?;
        let files = operation.stored_files(look, upload, limit)?;
        read.insert(upload.id.clone(), files.clone());
        Some(files)
    };
    let sizes = |files: &StoredFiles| -> Vec<(String, u64)> {
        let sizes = files.iter().map(|(name, (size, _))| (name.clone(), *size));
        sizes.collect()
    };
    let (mut same, mut replaced) = (ById::new(), ById::new());
    for upload in unnamed {
        let mut versions = ById::new();
        for named in here.iter().filter(|named| alike(upload, named)) {
            let (files, named_files) = (stored(upload)?, stored(named)?);
            if files == named_files {
                same.insert(upload.id.clone(), *named);
                versions.clear();
                break;
            }
            if sizes(&files) == sizes(&named_files) {
                versions.insert(named.id.clone(), *named);
            }
        }
        replaced.append(&mut versions);
    }
    same.retain(|_, named| !replaced.contains_key(&named.id));
    Some((same, replaced))
}

/// What the owner is asked about `uploads` and `missing`, or, given the `names`
/// in a backup that couldn't be looked into, about all of it.
fn question(
    names: Option<&BTreeSet<String>>,
    uploads: &[&Snapshot],
    missing: &[Line<'_>],
) -> TeardownQuestion {
    let mut parts: Vec<(&str, &str)> = uploads
        .iter()
        .map(|upload| ("upload", upload.id.as_str()))
        .chain(missing.iter().map(|line| ("copy", line.id())))
        .chain(
            names
                .into_iter()
                .flatten()
                .map(|name| ("name", name.as_str())),
        )
        .collect();
    parts.sort_unstable();
    let mut digest = Sha256::new();
    digest.update(if names.is_none() {
        "looked"
    } else {
        "not looked"
    });
    for (kind, id) in parts {
        digest.update(format!("\0{kind}\0{id}"));
    }
    let mut copies = Amount::default();
    let mut others = Amount::default();
    for upload in uploads {
        let (amount, count) = match upload.kind {
            SnapshotKind::Upload => (
                &mut copies,
                upload.files.unwrap_or(upload.paths.len() as u64),
            ),
            _ => (&mut others, 1),
        };
        amount.add(count, upload.bytes, upload.made);
    }
    for line in missing {
        let mut former = line.segment.former.iter();
        let uploaded = former
            .find(|copy| copy.witness.witness_id == line.id())
            .and_then(|copy| i64::try_from(copy.uploaded).ok());
        copies.add(1, Some(line.witness.file.bytes), uploaded);
    }
    TeardownQuestion {
        code: format!("{:x}", digest.finalize())[..16].to_owned(),
        changed: false,
        unread: None,
        copies,
        others,
    }
}
