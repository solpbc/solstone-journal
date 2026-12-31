//! How much the files that are read on this thread may still take. Without a
//! call to [`set`], that's as much as they want.
//!
//! Work is counted right where it's done, so it also counts when it leads to
//! nothing and is done again: a byte that a `Reader` goes over, or that's
//! searched, unpacked or decrypted, is one. The data of a stream isn't read to
//! step over it, so that's only a few. Room is bytes of memory, for everything
//! that a file can make longer. A [`Room`] counts for as long as it's kept, and
//! what streams unpack to counts for good. When either runs out, every `Reader`
//! is at its end, so whatever goes through one stops, and [`is_spent`] says so.
//!
//! [`has_missed`] says that a part of the file couldn't be read at all.

use core::cell::Cell;

std::thread_local! {
    static WORK: Cell<usize> = const { Cell::new(usize::MAX) };
    static ROOM: Cell<usize> = const { Cell::new(usize::MAX) };
    static IS_SPENT: Cell<bool> = const { Cell::new(false) };
    static HAS_MISSED: Cell<bool> = const { Cell::new(false) };
}

/// Every read or skip is at least this much work, even of nothing, and a step
/// over some data is no more, however long it is.
pub(crate) const STEP: usize = 16;

/// Starts over with this much.
pub fn set(work: usize, room: usize) {
    WORK.set(work);
    ROOM.set(room);
    IS_SPENT.set(false);
    HAS_MISSED.set(false);
}

/// Whether something wasn't read because one of them ran out.
#[inline]
pub fn is_spent() -> bool {
    IS_SPENT.get()
}

pub(crate) fn spend() {
    IS_SPENT.set(true);
}

/// Whether there was something that's damaged, or too deep.
pub fn has_missed() -> bool {
    HAS_MISSED.get()
}

/// Says that there was.
pub fn miss() {
    HAS_MISSED.set(true);
}

/// Counts work that was done. False when nothing more should be.
#[inline]
pub fn work(bytes: usize) -> bool {
    match WORK.get().checked_sub(bytes) {
        Some(left) => WORK.set(left),
        None => spend(),
    }
    !is_spent()
}

/// Whether there's room for this much, without taking it.
pub(crate) fn has_room(bytes: usize) -> bool {
    if ROOM.get() < bytes {
        spend();
    }
    !is_spent()
}

pub(crate) fn room_left() -> usize {
    ROOM.get()
}

/// Takes room for good. False when there wasn't enough.
pub(crate) fn keep(bytes: usize) -> bool {
    let has_room = has_room(bytes);
    if has_room {
        ROOM.set(ROOM.get() - bytes);
    }
    has_room
}

/// Memory that something takes until this is dropped.
#[derive(Debug, Default)]
pub struct Room(usize);

impl Room {
    /// None when there isn't enough.
    pub fn take(bytes: usize) -> Option<Self> {
        keep(bytes).then_some(Self(bytes))
    }

    /// Takes some more. False when there isn't enough.
    pub fn more(&mut self, bytes: usize) -> bool {
        let has_room = keep(bytes);
        if has_room {
            self.0 += bytes;
        }
        has_room
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        ROOM.set(ROOM.get().saturating_add(self.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::object::Stream;
    use crate::reader::{Reader, ReaderContext, ReaderExt};

    #[test]
    fn whats_kept_counts_until_its_dropped() {
        set(100, 100);
        let mut room = Room::take(60).unwrap();
        assert!(room.more(20) && has_room(20));
        drop(room);
        assert!(keep(90) && work(100) && !is_spent());
        assert!(Room::take(11).is_none() && is_spent());
        set(100, 100);
        assert!(!work(101) && is_spent());
    }

    #[test]
    fn whats_gone_over_counts() {
        let work = |file: &str| {
            set(1_000_000, 1_000_000);
            let mut reader = Reader::new(file.as_bytes());
            let is_one = reader
                .read_indirect::<Stream<'_>>(&ReaderContext::dummy())
                .is_some();
            (is_one, 1_000_000 - WORK.get())
        };
        let long = " ".repeat(50_000);
        // Not its data, when it's as long as it says.
        let (is_one, took) = work(&format!("<</Length 50000>>stream\n{long}\nendstream"));
        assert!(is_one && took < 1_000, "{took}");
        // To look whether it ends there, and then for where it ends.
        let (is_one, took) = work(&format!("<</Length 2>>stream\nab{long}"));
        assert!(!is_one && took > 100_000, "{took}");
    }
}
