// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an upload's changes to notes amount to.
//!
//! A vault and a watched folder both send a note's text when it changes. The
//! journal holds the latest text of each note, so what it writes is only what
//! is new: a whole note at first sight, then each net change, a new name, or
//! that the note is gone. This is the one place that works that out.
//!
//! The caller applies its events in time order, reads the notes the journal
//! holds, and saves what comes out once the memory is durable. Nothing here
//! writes.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use solstone_core_format::obsidian::{
    KnownRename, NoteEntry, only_link_rewrites, render_edit_document, render_transcript_document,
};
use solstone_core_format::stored_markdown::{Document, Message};

/// How long a rename stays known, so the edits an app makes to keep links
/// working can be folded into it when they arrive in a later window.
const RENAME_MEMORY_MS: i64 = 24 * 60 * 60 * 1_000;

/// A note's latest text, as the journal saves it.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct NoteState {
    pub(crate) path: String,
    pub(crate) text: String,
    /// The hash the note was sent with. For a folder that is the file's bytes,
    /// which need not be UTF-8, so it can't be worked out from `text`.
    pub(crate) content_hash: String,
    pub(crate) changed_at_ms: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct StoredRename {
    from: String,
    to: String,
    at_ms: i64,
}

/// Add an upload's renames to the ones held, and let go of those too old to
/// explain an edit.
pub(crate) fn remember_renames(held: &mut Vec<StoredRename>, new: Vec<StoredRename>) {
    held.extend(new);
    if let Some(latest) = held.iter().map(|rename| rename.at_ms).max() {
        held.retain(|rename| latest - rename.at_ms <= RENAME_MEMORY_MS);
    }
}

/// A note's vault or folder, and its path there.
pub(crate) type NoteKey = (String, String);

fn key(place: &str, path: &str) -> NoteKey {
    (place.to_owned(), path.to_owned())
}

/// One note's net change across the events of an upload.
struct Slot {
    place: String,
    /// Where the note was when the upload began.
    start_path: String,
    /// Where it is now.
    path: String,
    /// What the journal held before the upload, or `None` at first sight.
    base: Option<String>,
    renamed: bool,
    deleted: bool,
    text: String,
    at_ms: i64,
}

/// What became of a rename.
pub(crate) enum Renamed {
    /// The journal had the old path. `false` is a rename older than the note.
    Applied(bool),
    /// It didn't, and the note comes back for the caller to place.
    NotHeld(NoteState),
}

/// The changes an upload has made so far. `R` reads a note the journal holds,
/// given its place and path.
pub(crate) struct NoteChanges<R> {
    read: R,
    /// Notes read and not changed yet.
    unchanged: HashMap<NoteKey, Option<NoteState>>,
    /// Notes to save, or to delete where `None`.
    pub(crate) notes: HashMap<NoteKey, Option<NoteState>>,
    /// New renames in each place.
    pub(crate) renames: BTreeMap<String, Vec<StoredRename>>,
    slots: Vec<Slot>,
    slot_at: HashMap<NoteKey, usize>,
}

impl<R, E> NoteChanges<R>
where
    R: Fn(&str, &str) -> Result<Option<NoteState>, E>,
{
    pub(crate) fn new(read: R) -> Self {
        Self {
            read,
            unchanged: HashMap::new(),
            notes: HashMap::new(),
            renames: BTreeMap::new(),
            slots: Vec::new(),
            slot_at: HashMap::new(),
        }
    }

    /// A note as this upload has left it so far, or as the journal holds it.
    pub(crate) fn held(&mut self, key: &NoteKey) -> Result<Option<NoteState>, E> {
        if let Some(held) = self.notes.get(key).or_else(|| self.unchanged.get(key)) {
            return Ok(held.clone());
        }
        let held = (self.read)(&key.0, &key.1)?;
        self.unchanged.insert(key.clone(), held.clone());
        Ok(held)
    }

    fn open(&mut self, slot: Slot) {
        self.slot_at
            .insert(key(&slot.place, &slot.path), self.slots.len());
        self.slots.push(slot);
    }

    pub(crate) fn removed(&mut self, place: &str, path: &str, at_ms: i64) -> Result<(), E> {
        let key = key(place, path);
        if let Some(index) = self.slot_at.remove(&key) {
            self.slots[index].deleted = true;
        } else {
            let Some(held) = self.held(&key)? else {
                return Ok(());
            };
            self.open(Slot {
                place: place.to_owned(),
                start_path: path.to_owned(),
                path: path.to_owned(),
                base: Some(held.text),
                renamed: false,
                deleted: true,
                text: String::new(),
                at_ms,
            });
        }
        self.notes.insert(key, None);
        Ok(())
    }

    /// Take a note as written, joining a change this upload already made to it.
    /// Says whether it changed anything.
    pub(crate) fn written(&mut self, place: &str, note: NoteState) -> Result<bool, E> {
        let key = key(place, &note.path);
        let Some(&index) = self.slot_at.get(&key) else {
            return self.compared(place, note);
        };
        let slot = &mut self.slots[index];
        slot.text.clone_from(&note.text);
        // Removed and written again within one upload.
        slot.deleted = false;
        self.notes.insert(key, Some(note));
        Ok(true)
    }

    /// Take a note as a change of its own, measured against the text held for
    /// its path. Says whether it changed anything.
    pub(crate) fn compared(&mut self, place: &str, note: NoteState) -> Result<bool, E> {
        let key = key(place, &note.path);
        let held = self.held(&key)?;
        if let Some(held) = &held
            && (held.content_hash == note.content_hash || note.changed_at_ms < held.changed_at_ms)
        {
            return Ok(false);
        }
        self.open(Slot {
            place: place.to_owned(),
            start_path: note.path.clone(),
            path: note.path.clone(),
            base: held.map(|held| held.text),
            renamed: false,
            deleted: false,
            text: note.text.clone(),
            at_ms: note.changed_at_ms,
        });
        self.notes.insert(key, Some(note));
        Ok(true)
    }

    /// Take a note as moved from `from`, with the text it has now.
    pub(crate) fn renamed(
        &mut self,
        place: &str,
        from: &str,
        note: NoteState,
    ) -> Result<Renamed, E> {
        let (old, new) = (key(place, from), key(place, &note.path));
        if let Some(index) = self.slot_at.remove(&old) {
            let slot = &mut self.slots[index];
            slot.path.clone_from(&note.path);
            slot.renamed = true;
            slot.deleted = false;
            slot.text.clone_from(&note.text);
            self.slot_at.insert(new.clone(), index);
        } else {
            let Some(held) = self.held(&old)? else {
                return Ok(Renamed::NotHeld(note));
            };
            if note.changed_at_ms < held.changed_at_ms {
                return Ok(Renamed::Applied(false));
            }
            self.open(Slot {
                place: place.to_owned(),
                start_path: from.to_owned(),
                path: note.path.clone(),
                base: Some(held.text),
                renamed: true,
                deleted: false,
                text: note.text.clone(),
                at_ms: note.changed_at_ms,
            });
        }
        self.renames
            .entry(place.to_owned())
            .or_default()
            .push(StoredRename {
                from: from.to_owned(),
                to: note.path.clone(),
                at_ms: note.changed_at_ms,
            });
        // In this order: a note can be renamed to the path it has.
        self.notes.insert(old, None);
        self.notes.insert(new, Some(note));
        Ok(Renamed::Applied(true))
    }

    /// Keep a change in this upload open at its new name. The activity
    /// already records the move, so this does not start a transcript.
    pub(crate) fn move_open(&mut self, place: &str, from: &str, to: &str) {
        if let Some(index) = self.slot_at.remove(&key(place, from)) {
            self.slots[index].path = to.to_owned();
            self.slot_at.insert(key(place, to), index);
        }
    }

    /// A path-only move has its own activity. A later write to either
    /// name must compare with what is there now, not an earlier open slot.
    pub(crate) fn detach(&mut self, place: &str, path: &str) {
        self.slot_at.remove(&key(place, path));
        self.forget(place, path);
    }

    /// Delete a note's saved text and say nothing, because the journal keeps it
    /// as something else now. A change already made to it here stays open.
    pub(crate) fn forget(&mut self, place: &str, path: &str) {
        self.notes.insert(key(place, path), None);
    }

    /// The upload's memory, or `None` when there is nothing to say. `known`
    /// gives the renames a place had before, and `gone` is said of a note that
    /// was removed.
    pub(crate) fn transcript<'a>(
        &self,
        known: impl Fn(&str) -> &'a [StoredRename],
        gone: &Message,
    ) -> Option<Document> {
        let mut entries = Vec::new();
        for slot in &self.slots {
            let new = self.renames.get(&slot.place).into_iter().flatten();
            let renames = known(&slot.place)
                .iter()
                .chain(new)
                .filter(|rename| (slot.at_ms - rename.at_ms).abs() <= RENAME_MEMORY_MS)
                .map(|rename| KnownRename {
                    from: rename.from.clone(),
                    to: rename.to.clone(),
                })
                .collect::<Vec<_>>();
            if let Some(entry) = slot.entry(&renames, gone) {
                entries.push((slot.at_ms, entry));
            }
        }
        // The sort is stable, so a tie keeps the order the changes began in.
        entries.sort_by(|(left_ms, left), (right_ms, right)| {
            left_ms
                .cmp(right_ms)
                .then_with(|| left.path.cmp(&right.path))
        });
        let entries = entries
            .into_iter()
            .map(|(_, entry)| entry)
            .collect::<Vec<_>>();
        (!entries.is_empty()).then(|| render_transcript_document(&entries))
    }
}

impl Slot {
    fn entry(&self, renames: &[KnownRename], gone: &Message) -> Option<NoteEntry<Document>> {
        let entry = |path: &str, status: Option<Message>, body| NoteEntry {
            path: path.to_owned(),
            status: status.map(|message| {
                let mut said = Document::default();
                said.push_message(message);
                said
            }),
            body,
        };
        let Some(base) = &self.base else {
            // Seen and gone within one upload leaves nothing to say.
            return (!self.deleted && !self.text.trim().is_empty())
                .then(|| entry(&self.path, None, Document::plain(self.text.clone())));
        };
        if self.deleted {
            return Some(entry(
                &self.start_path,
                Some(gone.clone()),
                Document::default(),
            ));
        }
        if self.renamed {
            let from = Message::NoteRenamed {
                path: self.start_path.clone(),
            };
            let body = render_edit_document(base, &self.text).unwrap_or_default();
            return Some(entry(&self.path, Some(from), body));
        }
        if only_link_rewrites(base, &self.text, renames) {
            return None;
        }
        render_edit_document(base, &self.text)
            .map(|body| entry(&self.path, Some(Message::NoteEdited), body))
    }
}

#[cfg(test)]
#[path = "note_changes_tests.rs"]
mod tests;
