// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What sharing remembers by facet, and taking it along when a facet merges.
//!
//! What the owner shared is kept under `social/sent`, apart from the facet folders.
//! A share names its Experience by facet, and by facet each activity the owner left
//! out, looked over, or wasn't shown. An Experience row names an activity of another
//! facet the same way. ⛔ Both change in one merge or neither does: a row that found an
//! activity again while its share still left out the old name would send it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use solstone_core_format::content::experiences::{ActivityRef, ExperienceRecord};
use solstone_core_journal_io::{
    AtomicWriteError, AtomicWriteOptions, FileLock, JsonWriteOptions, LockOptions,
    MalformedDataError, ReadError, atomic_replace, hold_lock, read_text, serialize_json_bytes,
};

use super::super::paths::{FacetContentKind, content_file_path};
use super::{ExperienceStoreError, get_experience, load_experiences};

/// Held while who an Experience is shared with, or what they were sent, changes.
/// Taken before [`activity_shares_lock`], and after facet trust.
#[must_use]
pub fn experience_shares_lock(root: &Path) -> PathBuf {
    root.join("social").join("experiences")
}

/// Held while the share of a single activity changes.
#[must_use]
pub fn activity_shares_lock(root: &Path) -> PathBuf {
    root.join("social").join("sent").join("activity-sends")
}

fn experience_shares_path(root: &Path) -> PathBuf {
    root.join("social")
        .join("sent")
        .join("experience-shares.json")
}

fn activity_shares_path(root: &Path) -> PathBuf {
    root.join("social").join("sent").join("shares.json")
}

/// The Experiences of `facet`'s day that a share names, each with the latest revision
/// the owner looked over for any of its shares. `None` when the share record exists but
/// can't be read.
pub(super) fn shares_of_day(
    root: &Path,
    facet: &str,
    anchor_day: &str,
) -> Option<BTreeMap<String, u64>> {
    let bytes = match std::fs::read(experience_shares_path(root)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Some(BTreeMap::new());
        }
        Err(_) => return None,
    };
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    let shares = value
        .as_array()
        .or_else(|| value.get("shares").and_then(Value::as_array))?;
    let mut out = BTreeMap::new();
    for share in shares {
        let Some(address) = share.get("address") else {
            continue;
        };
        let is = |part, name| address.get(part).and_then(Value::as_str) == Some(name);
        if is("facet", facet)
            && is("anchor_day", anchor_day)
            && let Some(id) = address.get("exp_id").and_then(Value::as_str)
        {
            let reviewed = share.get("reviewed_revision").and_then(Value::as_u64);
            let latest = out.entry(id.to_owned()).or_insert(0);
            *latest = reviewed.unwrap_or(0).max(*latest);
        }
    }
    Some(out)
}

/// The share records of a journal, as they will read once `source` is merged into
/// `destination`, with sharing held still until this is dropped.
#[must_use]
#[derive(Debug, Default)]
pub struct SharesMove {
    changed: Vec<ChangedFile>,
    saved: usize,
    _locks: Vec<FileLock>,
}

#[derive(Debug)]
struct ChangedFile {
    path: PathBuf,
    was: Vec<u8>,
    now: Vec<u8>,
}

impl SharesMove {
    /// Work out what changes, before the merge touches either facet, and write nothing.
    ///
    /// Only what names `source` changes. A share an earlier merge left behind stays as it
    /// is: the copy was taken back then, and sending it again is the owner's to ask for.
    ///
    /// # Errors
    ///
    /// When a share record, or a row one rests on, can't be read, or a share is being
    /// changed for longer than the lock waits. The merge must not go on: what is shared
    /// would be taken back.
    pub fn prepare(
        root: &Path,
        source: &str,
        destination: &str,
    ) -> Result<Self, ExperienceStoreError> {
        Self::prepare_with(root, source, destination, LockOptions::default())
    }

    fn prepare_with(
        root: &Path,
        source: &str,
        destination: &str,
        lock: LockOptions,
    ) -> Result<Self, ExperienceStoreError> {
        let mut planned = Self::default();
        if !root.join("social").is_dir() {
            return Ok(planned);
        }
        let held = hold_lock(experience_shares_lock(root), lock)?;
        planned._locks.push(held);
        if !root.join("social").join("sent").is_dir() {
            return Ok(planned);
        }
        let held = hold_lock(activity_shares_lock(root), lock)?;
        planned._locks.push(held);

        let experiences = read_stored::<Vec<Map<String, Value>>>(experience_shares_path(root))?;
        let activities = read_stored::<StoredActivityShares>(activity_shares_path(root))?;
        if experiences.is_none() && activities.is_none() {
            return Ok(planned);
        }
        let merge = Merge {
            root,
            source,
            destination,
            replaced: RefCell::default(),
        };
        if let Some((path, was, mut shares)) = experiences {
            merge.experience_shares(&mut shares)?;
            planned.change(path, was, &shares)?;
        }
        if let Some((path, was, mut stored)) = activities {
            merge.activity_shares(&mut stored.shares)?;
            planned.change(path, was, &stored)?;
        }
        Ok(planned)
    }

    fn change<T: Serialize + DeserializeOwned>(
        &mut self,
        path: PathBuf,
        was: Vec<u8>,
        now: &T,
    ) -> Result<(), ExperienceStoreError> {
        let before: T = serde_json::from_slice(&was)?;
        let now = serde_json::to_value(now)?;
        if serde_json::to_value(before)? == now {
            return Ok(());
        }
        // As sharing itself writes them.
        let options = JsonWriteOptions {
            mode: Some(0o600),
            indent: Some(2),
            sort_keys: true,
        };
        let now = serialize_json_bytes(&now, options)?;
        self.changed.push(ChangedFile { path, was, now });
        Ok(())
    }

    /// Write what changed. On an error the caller must [`undo`](Self::undo).
    pub fn save(&mut self) -> Result<(), AtomicWriteError> {
        for file in &self.changed[self.saved..] {
            replace(&file.path, &file.now)?;
            self.saved += 1;
        }
        Ok(())
    }

    /// Put back what [`save`](Self::save) wrote.
    pub fn undo(&self) -> Result<(), AtomicWriteError> {
        let saved = &self.changed[..self.saved];
        let undone = saved.iter().map(|file| replace(&file.path, &file.was));
        // Each is tried, even when another can't be put back.
        undone.fold(Ok(()), Result::and)
    }
}

fn replace(path: &Path, bytes: &[u8]) -> Result<(), AtomicWriteError> {
    atomic_replace(path, bytes, AtomicWriteOptions { mode: Some(0o600) })
}

#[derive(Serialize, Deserialize)]
struct StoredActivityShares {
    shares: Vec<Map<String, Value>>,
    #[serde(flatten)]
    rest: Map<String, Value>,
}

type Stored<T> = Option<(PathBuf, Vec<u8>, T)>;

/// A share record as it is stored, with every field this doesn't know. A damaged one is
/// an error: it says something is shared, and not what.
fn read_stored<T: DeserializeOwned>(path: PathBuf) -> Result<Stored<T>, ReadError> {
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(ReadError::Io { path, source }),
    };
    match serde_json::from_slice(&bytes) {
        Ok(value) => Ok(Some((path, bytes, value))),
        Err(source) => Err(ReadError::Malformed(MalformedDataError {
            path,
            line: None,
            source,
        })),
    }
}

struct Merge<'a> {
    root: &'a Path,
    source: &'a str,
    destination: &'a str,
    /// For each day looked at, the ids that name another activity once the facets are one.
    replaced: RefCell<BTreeMap<String, BTreeSet<String>>>,
}

impl Merge<'_> {
    fn experience_shares(
        &self,
        shares: &mut [Map<String, Value>],
    ) -> Result<(), ExperienceStoreError> {
        let already: BTreeSet<_> = shares
            .iter()
            .filter(|share| address_part(share, "facet") == Some(self.destination))
            .map(same_link_and_experience)
            .collect();
        for share in shares {
            let part = |name| address_part(share, name).unwrap_or_default().to_owned();
            let (facet, day, id) = (part("facet"), part("anchor_day"), part("exp_id"));
            let moves = facet == self.source;
            let row = get_experience(self.root, &facet, &day, &id)?;
            // An Experience's id is made from its facet's name, so both facets hold one
            // only when a facet folder was copied. The destination's row is kept, and one
            // the owner didn't look over must not go out as the one they did. Two shares
            // of one row to one link would leave a copy that can't be taken back.
            if moves
                && (already.contains(&same_link_and_experience(share))
                    || self.other_row(row.as_ref(), &day, &id)?)
            {
                continue;
            }
            let owner = if moves { self.destination } else { &facet };
            let unseen = row
                .as_ref()
                .map(|row| self.unseen(row, owner))
                .transpose()?;
            let mut now = Value::Object(share.clone());
            rename_facet(&mut now, self.source, self.destination, owner);
            if moves {
                now["address"]["facet"] = self.destination.into();
            }
            if let (Some(row), Some(unseen)) = (row, unseen.filter(|refs| !refs.is_empty())) {
                let mut unlisted: BTreeSet<ActivityRef> = match now.get("unlisted") {
                    Some(known) if !known.is_null() => serde_json::from_value(known.clone())?,
                    // An older journal saved it without saying, and saying only the new
                    // ones would mean the owner was shown all the others.
                    _ => self.not_shown(row, owner),
                };
                unlisted.extend(unseen);
                now["unlisted"] = serde_json::to_value(unlisted)?;
            }
            if let Value::Object(now) = now {
                *share = now;
            }
        }
        Ok(())
    }

    /// Whether the destination has another row under the id of the one that moves.
    fn other_row(
        &self,
        moved: Option<&ExperienceRecord>,
        day: &str,
        id: &str,
    ) -> Result<bool, ExperienceStoreError> {
        let there = load_experiences(self.root, self.destination, day, true)?;
        let Some(mut there) = there.into_iter().find(|row| row.id == id) else {
            return Ok(false);
        };
        Ok(moved.is_none_or(|moved| {
            there.primary_facet.clone_from(&moved.primary_facet);
            there.destination_id.clone_from(&moved.destination_id);
            there != *moved
        }))
    }

    /// The activities of `row` that will be another one under the same name, as it will
    /// name them in `owner`'s row. Not one it holds from the destination already.
    fn unseen(
        &self,
        row: &ExperienceRecord,
        owner: &str,
    ) -> Result<Vec<ActivityRef>, ExperienceStoreError> {
        let of = |act: &ActivityRef, facet: &str| act.effective_facet(&row.primary_facet) == facet;
        let mut unseen = Vec::new();
        for act in row.activities.iter().filter(|act| of(act, self.source)) {
            let held = row.activities.iter().any(|other| {
                of(other, self.destination)
                    && (&other.day, &other.stream, &other.id) == (&act.day, &act.stream, &act.id)
            });
            if !held && self.is_replaced(&act.day, &act.id)? {
                unseen.push(ActivityRef {
                    facet: (owner != self.destination).then(|| self.destination.to_owned()),
                    ..act.clone()
                });
            }
        }
        Ok(unseen)
    }

    /// Whether the source's activity `id` will be another one: the destination has a row
    /// by that id, and the source has none that reads the same. An id is a kind of
    /// activity and when it began, so one recording filed under two facets gives each its
    /// own row by the same id, and the merge keeps the destination's. ⛔ So does one the
    /// source no longer has: what was missing would come back as the destination's.
    fn is_replaced(&self, day: &str, id: &str) -> Result<bool, ExperienceStoreError> {
        if let Some(ids) = self.replaced.borrow().get(day) {
            return Ok(ids.contains(id));
        }
        let had = activity_rows(self.root, self.source, day)?;
        let mut ids = BTreeSet::new();
        for (id, kept) in activity_rows(self.root, self.destination, day)? {
            if had.get(&id) != Some(&kept) {
                ids.insert(id);
            }
        }
        let replaced = ids.contains(id);
        self.replaced.borrow_mut().insert(day.to_owned(), ids);
        Ok(replaced)
    }

    /// The activities of `row` the owner can't be shown now, as `owner`'s row will name
    /// them.
    fn not_shown(&self, row: ExperienceRecord, owner: &str) -> BTreeSet<ActivityRef> {
        let primary = row.primary_facet.clone();
        crate::hydrate_experience(self.root, row, Some(false))
            .hydrated
            .activities
            .into_iter()
            .filter(|act| act.missing || act.hidden)
            .map(|act| {
                let facet = match act.ref_item.effective_facet(&primary) {
                    facet if facet == self.source => self.destination,
                    facet => facet,
                };
                let facet = (facet != owner).then(|| facet.to_owned());
                ActivityRef {
                    facet,
                    ..act.ref_item
                }
            })
            .collect()
    }

    fn activity_shares(
        &self,
        shares: &mut [Map<String, Value>],
    ) -> Result<(), ExperienceStoreError> {
        let key = |share: &Map<String, Value>| {
            let part = |name| {
                let activity = share.get("activity").and_then(|act| act.get(name));
                activity
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned()
            };
            (part("facet"), part("day"), part("id"))
        };
        let already: BTreeSet<_> = shares
            .iter()
            .filter(|share| key(share).0 == self.destination)
            .map(|share| {
                (
                    share.get("space").map(Value::to_string),
                    key(share).1,
                    key(share).2,
                )
            })
            .collect();
        for share in shares {
            let (facet, day, id) = key(share);
            let space = share.get("space").map(Value::to_string);
            // The activity it was made from is gone when the destination's is kept.
            if facet == self.source
                && !self.is_replaced(&day, &id)?
                && !already.contains(&(space, day, id))
                && let Some(activity) = share.get_mut("activity")
            {
                activity["facet"] = self.destination.into();
            }
        }
        Ok(())
    }
}

fn address_part<'a>(share: &'a Map<String, Value>, name: &str) -> Option<&'a str> {
    share.get("address")?.get(name)?.as_str()
}

fn same_link_and_experience(share: &Map<String, Value>) -> (String, String, String) {
    let link = share.get("link_id").and_then(Value::as_str);
    let part = |name| address_part(share, name).unwrap_or_default().to_owned();
    (
        link.unwrap_or_default().to_owned(),
        part("anchor_day"),
        part("exp_id"),
    )
}

/// The activities of one day of `facet`, by id, without the facet id each names.
fn activity_rows(
    root: &Path,
    facet: &str,
    day: &str,
) -> Result<BTreeMap<String, Value>, ExperienceStoreError> {
    let day = format!("{day}.jsonl");
    let path = content_file_path(root, facet, FacetContentKind::Activities, &day)?;
    let mut rows = BTreeMap::new();
    for line in read_text(path, String::new())?.lines() {
        let Ok(Value::Object(mut row)) = serde_json::from_str(line) else {
            continue;
        };
        row.remove("destination_id");
        if let Some(id) = row.get("id").and_then(Value::as_str).map(str::to_owned) {
            rows.entry(id).or_insert(Value::Object(row));
        }
    }
    Ok(rows)
}

/// Rewrite each activity `value` names in `source` as `destination`'s, wherever it is
/// kept, for something that is `owner`'s: an activity of its own facet names none. Says
/// whether anything changed. A list then holds each activity once, or one that held both
/// facets' would name the same activity twice, and send it twice.
pub(super) fn rename_facet(
    value: &mut Value,
    source: &str,
    destination: &str,
    owner: &str,
) -> bool {
    match value {
        Value::Array(items) => {
            let mut renamed = false;
            for item in &mut *items {
                renamed |= rename_facet(item, source, destination, owner);
            }
            if renamed {
                let mut seen = BTreeSet::new();
                items.retain(|item| activity_name(item).is_none_or(|name| seen.insert(name)));
            }
            renamed
        }
        Value::Object(fields) => {
            let mut renamed = false;
            let facet = fields.get("facet").and_then(Value::as_str);
            let named = facet == Some(source) || facet == Some(owner) && owner == destination;
            if named && activity_fields(fields).is_some() {
                if owner == destination {
                    fields.remove("facet");
                } else {
                    fields.insert("facet".to_owned(), destination.into());
                }
                renamed = true;
            }
            for item in fields.values_mut() {
                renamed |= rename_facet(item, source, destination, owner);
            }
            renamed
        }
        _ => false,
    }
}

/// The day, stream, id and facet `value` names, when all it does is name an activity.
fn activity_name(value: &Value) -> Option<[String; 4]> {
    let fields = value.as_object()?;
    let [day, stream, id] = activity_fields(fields)?;
    let facet = fields.get("facet").and_then(Value::as_str);
    let known = 3 + usize::from(fields.contains_key("facet"));
    (fields.len() == known).then(|| [day, stream, id, facet.unwrap_or_default()].map(str::to_owned))
}

fn activity_fields(fields: &Map<String, Value>) -> Option<[&str; 3]> {
    let field = |name| fields.get(name).and_then(Value::as_str);
    Some([field("day")?, field("stream")?, field("id")?])
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;

    use super::*;

    const DAY: &str = "20260304";

    /// The facets `old`, `new` and `other`, each declared, with their activities.
    fn journal(activities: &[(&str, &[Value])]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for facet in ["old", "new", "other"] {
            let folder = dir.path().join("facets").join(facet);
            std::fs::create_dir_all(folder.join("activities")).unwrap();
            std::fs::write(
                folder.join("facet.json"),
                json!({"title": facet}).to_string(),
            )
            .unwrap();
        }
        for (facet, rows) in activities {
            let day = day_file(dir.path(), facet, "activities");
            let rows: String = rows.iter().map(|row| format!("{row}\n")).collect();
            std::fs::write(day, rows).unwrap();
        }
        dir
    }

    fn day_file(root: &Path, facet: &str, folder: &str) -> PathBuf {
        let day = format!("{DAY}.jsonl");
        root.join("facets").join(facet).join(folder).join(day)
    }

    fn walk(title: &str) -> Value {
        json!({"id": "walk", "stream": "watch", "title": title, "destination_id": title})
    }

    fn act(facet: Option<&str>, id: &str) -> Value {
        let mut act = json!({"day": DAY, "stream": "watch", "id": id});
        if let Some(facet) = facet {
            act["facet"] = facet.into();
        }
        act
    }

    fn write_experience(root: &Path, facet: &str, id: &str, title: &str, activities: &[Value]) {
        let day = day_file(root, facet, "experiences");
        std::fs::create_dir_all(day.parent().unwrap()).unwrap();
        let row = json!({
            "id": id, "primary_facet": facet, "anchor_day": DAY, "title": title,
            "started_at": "2026-03-04 18:00", "ended_at": "2026-03-04 18:05",
            "revision": 3, "activities": activities,
        });
        serde_json::from_value::<ExperienceRecord>(row.clone()).unwrap();
        std::fs::write(day, format!("{row}\n")).unwrap();
    }

    fn share(facet: &str, id: &str, left_out: &[Value]) -> Value {
        json!({
            "link_id": "friend", "mask": {"activities": left_out}, "unlisted": [],
            "address": {"facet": facet, "anchor_day": DAY, "exp_id": id},
        })
    }

    fn write_shares(root: &Path, shares: &[Value]) {
        std::fs::create_dir_all(root.join("social").join("sent")).unwrap();
        std::fs::write(experience_shares_path(root), json!(shares).to_string()).unwrap();
    }

    /// The Experience shares once `old` is merged into `new`.
    fn moved(root: &Path) -> Vec<Value> {
        let mut shares = SharesMove::prepare(root, "old", "new").unwrap();
        shares.save().unwrap();
        serde_json::from_slice(&std::fs::read(experience_shares_path(root)).unwrap()).unwrap()
    }

    #[test]
    fn an_activity_the_owner_wasnt_shown_waits_when_the_merge_gives_it_the_same_name() {
        let (creek, park) = (walk("By the creek"), walk("In the park"));
        let mut filed_twice = creek.clone();
        filed_twice["destination_id"] = "new".into();
        for (case, there, here, waits) in [
            ("only the source has it", Some(&creek), None, false),
            (
                "both have the same",
                Some(&creek),
                Some(&filed_twice),
                false,
            ),
            ("they are different", Some(&creek), Some(&park), true),
            ("the source's is gone", None, Some(&park), true),
            ("neither has it", None, None, false),
        ] {
            let there: Vec<Value> = there.into_iter().cloned().collect();
            let here: Vec<Value> = here.into_iter().cloned().collect();
            let dir = journal(&[("old", &there), ("new", &here)]);
            let root = dir.path();
            write_experience(root, "old", "exp_a", "A walk", &[act(None, "walk")]);
            let across = [act(None, "lunch"), act(Some("old"), "walk")];
            write_experience(root, "other", "exp_b", "Lunch", &across);
            write_shares(
                root,
                &[share("old", "exp_a", &[]), share("other", "exp_b", &[])],
            );

            let shares = moved(root);

            assert_eq!(shares[0]["address"]["facet"], "new", "{case}");
            let expected = |name: Value| if waits { json!([name]) } else { json!([]) };
            assert_eq!(shares[0]["unlisted"], expected(act(None, "walk")), "{case}");
            let across = expected(act(Some("new"), "walk"));
            assert_eq!(shares[1]["unlisted"], across, "{case}");
        }
    }

    #[test]
    fn both_facets_activity_of_one_name_is_one_activity_after_the_merge() {
        let (creek, park) = (walk("By the creek"), walk("In the park"));
        let dir = journal(&[("old", &[creek]), ("new", &[park])]);
        let root = dir.path();
        let both = [
            act(None, "walk"),
            act(Some("new"), "walk"),
            act(None, "talk"),
        ];
        write_experience(root, "old", "exp_a", "A walk", &both);
        write_shares(root, &[share("old", "exp_a", &both[..2])]);

        let shares = moved(root);

        // It held the destination's too, so the owner was shown that one.
        assert_eq!(shares[0]["unlisted"], json!([]));
        assert_eq!(shares[0]["mask"]["activities"], json!([act(None, "walk")]));
        let mut kept = json!(both);
        assert!(rename_facet(&mut kept, "old", "new", "new"));
        assert_eq!(kept, json!([act(None, "walk"), act(None, "talk")]));
    }

    #[test]
    fn a_share_moves_onto_no_other_experience() {
        let dir = journal(&[]);
        let root = dir.path();
        write_experience(root, "old", "exp_a", "A walk", &[act(None, "walk")]);
        write_experience(root, "new", "exp_a", "Somebody else's", &[act(None, "nap")]);
        let shares = [share("old", "exp_a", &[])];
        write_shares(root, &shares);
        assert_eq!(moved(root), shares);

        // A copied folder's is the same one, and is moved unless it is shared there too.
        write_experience(root, "new", "exp_a", "A walk", &[act(None, "walk")]);
        assert_eq!(moved(root), [share("new", "exp_a", &[])]);
        let shares = [share("old", "exp_a", &[]), share("new", "exp_a", &[])];
        write_shares(root, &shares);
        assert_eq!(moved(root), shares);
    }

    #[test]
    fn nothing_moves_while_a_share_is_being_changed() {
        let dir = journal(&[]);
        let root = dir.path();
        write_shares(root, &[share("old", "exp_a", &[])]);
        let wait = LockOptions {
            timeout: Duration::from_millis(20),
            ..LockOptions::default()
        };
        for path in [experience_shares_lock(root), activity_shares_lock(root)] {
            let held = hold_lock(path, LockOptions::default()).unwrap();
            let refused = SharesMove::prepare_with(root, "old", "new", wait).unwrap_err();
            assert!(
                matches!(refused, ExperienceStoreError::Lock(_)),
                "{refused}"
            );
            drop(held);
        }
        assert!(SharesMove::prepare_with(root, "old", "new", wait).is_ok());
    }

    #[test]
    fn a_save_that_stops_half_way_is_put_back() {
        let dir = journal(&[]);
        let root = dir.path();
        write_shares(root, &[share("old", "exp_a", &[])]);
        let older = json!({"shares": [{"space": "s", "activity": act(Some("old"), "walk")}]});
        std::fs::write(activity_shares_path(root), older.to_string()).unwrap();
        let before = std::fs::read(experience_shares_path(root)).unwrap();
        let mut shares = SharesMove::prepare(root, "old", "new").unwrap();
        assert_eq!(shares.changed.len(), 2);
        shares.changed[1].path = root
            .join("facets")
            .join("old")
            .join("facet.json")
            .join("none");

        assert!(shares.save().is_err());

        assert_ne!(std::fs::read(experience_shares_path(root)).unwrap(), before);
        shares.undo().unwrap();
        assert_eq!(std::fs::read(experience_shares_path(root)).unwrap(), before);
    }
}
