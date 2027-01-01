// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How safe something is, from 0 to 5. It's worked out whenever somebody asks,
//! and never written down: the same record on the same day gives the same.
//!
//! A full copy on a drive that can be unplugged is worth two, and one that's
//! built in is worth one. So is any that nobody has read back for too long.
//! They add up to four. Five takes one on a drive at home and one somewhere
//! else, each worth two, so nothing here gives it yet.

use jiff::Timestamp;
use serde::Serialize;

use crate::next::DAY;
use crate::place::DriveKind;

/// The most that adding up gives.
const MOST: u8 = 4;

/// This many days ahead, a date is still taken for what it says.
const AHEAD: i32 = 7;

/// How long ago a copy was read back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Fresh,
    Amber,
    Red,
}

/// The days after which a copy turns amber, and then red.
pub fn ages(kind: DriveKind) -> (i32, i32) {
    match kind {
        DriveKind::External => (90, 365),
        // It's always there, so it's read more often.
        DriveKind::Internal => (30, 90),
    }
}

/// A date that nobody can read was too long ago. So was one that's further
/// ahead than a clock goes wrong by: nobody knows when that really was.
pub fn tone(kind: DriveKind, checked: &str, now: Timestamp) -> Tone {
    let Ok(checked) = checked.parse::<Timestamp>() else {
        return Tone::Red;
    };
    let (amber, red) = ages(kind);
    let age = now.duration_since(checked);
    if age >= DAY * red || age <= -(DAY * AHEAD) {
        Tone::Red
    } else if age >= DAY * amber {
        Tone::Amber
    } else {
        Tone::Fresh
    }
}

/// What full copies are worth, each on a drive of its own. One with anything
/// that couldn't be read back isn't full.
pub fn stars(copies: impl IntoIterator<Item = (DriveKind, Tone)>) -> u8 {
    let worth = copies.into_iter().map(|copy| match copy {
        (_, Tone::Red) | (DriveKind::Internal, _) => 1,
        (DriveKind::External, _) => 2,
    });
    worth
        .fold(0, |sum: u8, one| sum.saturating_add(one))
        .min(MOST)
}

#[cfg(test)]
mod tests {
    use super::*;
    use DriveKind::{External, Internal};
    use Tone::{Amber, Fresh, Red};

    #[test]
    fn what_copies_are_worth() {
        for (copies, worth) in [
            (&[][..], 0),
            (&[(External, Fresh)], 2),
            (&[(External, Amber)], 2),
            (&[(External, Red)], 1),
            (&[(Internal, Fresh)], 1),
            (&[(Internal, Red)], 1),
            (&[(External, Fresh), (Internal, Fresh)], 3),
            (&[(External, Fresh), (External, Fresh)], 4),
            (&[(External, Red), (External, Fresh)], 3),
            // Everything's at home.
            (&[(External, Fresh); 3], 4),
            (&[(Internal, Fresh); 9], 4),
        ] {
            assert_eq!(stars(copies.iter().copied()), worth, "{copies:?}");
        }
    }

    #[test]
    fn when_a_copy_gets_old() {
        let now: Timestamp = "2027-06-01T12:00:00Z".parse().unwrap();
        for (kind, days, is) in [
            (External, 0, Fresh),
            (External, 89, Fresh),
            (External, 90, Amber),
            (External, 364, Amber),
            (External, 365, Red),
            (Internal, 29, Fresh),
            (Internal, 30, Amber),
            (Internal, 89, Amber),
            (Internal, 90, Red),
            // The clock was ahead then.
            (External, -3, Fresh),
            (External, -7, Red),
            (Internal, -400, Red),
        ] {
            let checked = (now - DAY * days).to_string();
            assert_eq!(tone(kind, &checked, now), is, "{kind:?} {days}");
        }
        assert_eq!(tone(External, "", now), Red);
    }
}
