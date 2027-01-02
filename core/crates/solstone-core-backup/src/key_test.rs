// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal remembers of its owner showing that they have their
//! recovery key: when they last typed it, and when it was last on a screen.
//!
//! That's kept in the backup settings beside the key, with a mark of the key
//! it's about. So it says nothing about any other key, however that came in.

use std::collections::BTreeMap;
use std::path::Path;

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::Sha256;

use crate::keys::fold;
use crate::state::{get_backup_config, mutate_backup_section};
use crate::{BackupError, confirm_recovery_key, format_recovery_key_display};

pub(crate) const FIELD: &str = "recovery_key_test";
/// The key is read and typed in this many groups.
pub const KEY_GROUPS: u8 = 16;
const IN_A_GROUP: usize = 4;

const DAY: i64 = 24 * 60 * 60;
/// A key that was on a screen this lately may have been copied from there.
const JUST_BEFORE: i64 = DAY;
/// So it's asked for again this soon, and otherwise once a year.
const SOON: i64 = 14 * DAY;
const YEAR: i64 = 365 * DAY;
/// How long the owner has for it.
const WHILE_DUE: i64 = 90 * DAY;

/// All times are in seconds since 1970.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Kept {
    /// A mark of the key. The key itself can't be had from it.
    key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    shown: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tested: Option<i64>,
    /// It was on a screen just before that test.
    #[serde(default)]
    was_on_screen: bool,
}

fn mac(key: &str, about: &str) -> [u8; 32] {
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes()).expect("any length will do");
    mac.update(about.as_bytes());
    mac.finalize().into_bytes().into()
}

fn mark(key: &str) -> String {
    let mark = &mac(key, "recovery-key-test-v1")[..16];
    mark.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The key that its owner said they have.
fn confirmed(backup: &Map<String, Value>) -> Option<&str> {
    let is_confirmed = backup.get("confirmed_recovery_key") == Some(&Value::Bool(true));
    let key = backup.get("recovery_key").and_then(Value::as_str);
    key.filter(|key| is_confirmed && format_recovery_key_display(key).is_ok())
}

impl Kept {
    /// What's known of this key. Anything else there is about another one.
    fn of(backup: &Map<String, Value>, key: &str) -> Self {
        let kept = backup.get(FIELD).cloned();
        let kept: Option<Self> = kept.and_then(|kept| serde_json::from_value(kept).ok());
        let key = mark(key);
        kept.filter(|kept| kept.key == key).unwrap_or(Self {
            key,
            ..Self::default()
        })
    }

    fn test(&self) -> Option<KeyTest> {
        let at = self.tested?;
        let due = at + if self.was_on_screen { SOON } else { YEAR };
        Some(KeyTest {
            at,
            due,
            stops: due + WHILE_DUE,
            was_on_screen: self.was_on_screen,
        })
    }

    fn keep(&self, backup: &mut Map<String, Value>) -> bool {
        let kept = serde_json::to_value(self).expect("this is plain JSON");
        let changed = backup.get(FIELD) != Some(&kept);
        backup.insert(FIELD.to_owned(), kept);
        changed
    }

    /// The owner typed what they were asked for.
    fn was_typed(&mut self, now: i64) {
        // A clock that was set back says nothing about how long ago it was.
        let just_before = |shown| now - shown < JUST_BEFORE;
        self.was_on_screen = self.shown.is_some_and(just_before);
        self.tested = Some(now);
    }
}

/// A test that the owner passed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyTest {
    pub at: i64,
    /// When they're asked again.
    pub due: i64,
    /// From then on it doesn't count any more.
    pub stops: i64,
    /// The key was on a screen just before, so they may have copied it from
    /// there without having it anywhere else.
    pub was_on_screen: bool,
}

impl KeyTest {
    /// Whether there's nothing to ask yet. A test from a day that hasn't come
    /// was made with a wrong clock, and would never be due.
    pub fn holds(&self, now: i64) -> bool {
        now < self.due && self.at <= now + DAY
    }
}

/// What the owner has to type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAsk {
    All,
    /// These two of the sixteen, counted from one.
    Groups([u8; 2]),
}

/// What they typed.
pub enum KeyAnswer {
    All(String),
    Groups(BTreeMap<u8, String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyTestRefusal {
    /// There's no key that the owner said they have.
    NoKey,
    /// The last test still holds, or something else is asked for.
    NotAsked,
}

/// The same two until they were typed, and nobody without the key can know
/// them beforehand.
fn groups(key: &str, test: &KeyTest) -> [u8; 2] {
    let about = format!("recovery-key-groups-v1 {}", test.at);
    let random = mac(key, &about);
    let first = random[0] % KEY_GROUPS;
    let second = random[1] % (KEY_GROUPS - 1);
    let second = second + u8::from(second >= first);
    [first.min(second) + 1, first.max(second) + 1]
}

fn asked(key: &str, kept: &Kept, now: i64) -> Result<KeyAsk, KeyTestRefusal> {
    match kept.test() {
        None => Ok(KeyAsk::All),
        Some(test) if test.holds(now) => Err(KeyTestRefusal::NotAsked),
        Some(test) => Ok(KeyAsk::Groups(groups(key, &test))),
    }
}

fn is_right(key: &str, typed: &KeyAnswer) -> bool {
    match typed {
        KeyAnswer::All(typed) => confirm_recovery_key(typed, key),
        KeyAnswer::Groups(typed) => typed.iter().all(|(group, typed)| {
            let at = usize::from(group - 1) * IN_A_GROUP;
            fold(typed) == key[at..at + IN_A_GROUP]
        }),
    }
}

/// The last test of the key that the journal has now.
pub fn recovery_key_test(journal: &Path) -> Result<Option<KeyTest>, BackupError> {
    let backup = get_backup_config(journal)?;
    Ok(confirmed(&backup).and_then(|key| Kept::of(&backup, key).test()))
}

/// What the owner is asked for now.
pub fn recovery_key_ask(
    journal: &Path,
    now: i64,
) -> Result<Result<KeyAsk, KeyTestRefusal>, BackupError> {
    let backup = get_backup_config(journal)?;
    Ok(match confirmed(&backup) {
        None => Err(KeyTestRefusal::NoKey),
        Some(key) => asked(key, &Kept::of(&backup, key), now),
    })
}

/// Whether the owner typed what they were asked for. That's kept when it's
/// right, and nothing is when it isn't.
pub fn try_recovery_key(
    journal: &Path,
    typed: &KeyAnswer,
    now: i64,
) -> Result<Result<bool, KeyTestRefusal>, BackupError> {
    mutate_backup_section(journal, |backup| {
        let Some(key) = confirmed(backup).map(str::to_owned) else {
            return Ok((false, Err(KeyTestRefusal::NoKey)));
        };
        let mut kept = Kept::of(backup, &key);
        let is_that = match (asked(&key, &kept, now), typed) {
            (Ok(KeyAsk::All), KeyAnswer::All(_)) => true,
            (Ok(KeyAsk::Groups(asked)), KeyAnswer::Groups(typed)) => typed.keys().eq(&asked),
            _ => false,
        };
        if !is_that {
            return Ok((false, Err(KeyTestRefusal::NotAsked)));
        }
        if !is_right(&key, typed) {
            return Ok((false, Ok(false)));
        }
        kept.was_typed(now);
        Ok((kept.keep(backup), Ok(true)))
    })
}

/// The owner typed all of the key on one of the journal's own pages, without
/// being asked by a test. That's as good as one, unless the last one still
/// holds. Says whether the settings changed.
pub fn recovery_key_was_typed(backup: &mut Map<String, Value>, now: i64) -> bool {
    let Some(key) = confirmed(backup).map(str::to_owned) else {
        return false;
    };
    let mut kept = Kept::of(backup, &key);
    if kept.test().is_some_and(|test| test.holds(now)) {
        return false;
    }
    kept.was_typed(now);
    kept.keep(backup)
}

/// Whether this is all of the key that the journal has. When it is, its owner
/// has just typed it, like on any other page.
pub fn is_recovery_key(
    journal: &Path,
    typed: &str,
    now: i64,
) -> Result<Result<bool, KeyTestRefusal>, BackupError> {
    mutate_backup_section(journal, |backup| {
        let Some(key) = confirmed(backup) else {
            return Ok((false, Err(KeyTestRefusal::NoKey)));
        };
        if !confirm_recovery_key(typed, key) {
            return Ok((false, Ok(false)));
        }
        Ok((recovery_key_was_typed(backup, now), Ok(true)))
    })
}

/// A journal without a recovery key takes this one for its own. Its owner has
/// just typed all of it, so they have it, and that's its first test. False, and
/// nothing is changed, when there's one already, whatever it is.
pub fn adopt_recovery_key(journal: &Path, key: &str, now: i64) -> Result<bool, BackupError> {
    format_recovery_key_display(key)?;
    mutate_backup_section(journal, |backup| {
        if backup.get("recovery_key").is_some_and(|key| !key.is_null()) {
            return Ok((false, false));
        }
        backup.insert("recovery_key".to_owned(), key.into());
        backup.insert("confirmed_recovery_key".to_owned(), true.into());
        recovery_key_was_typed(backup, now);
        Ok((true, true))
    })
}

/// The key is about to be on a screen. Says whether the settings changed.
pub fn recovery_key_is_shown(backup: &mut Map<String, Value>, now: i64) -> bool {
    let Some(key) = backup.get("recovery_key").and_then(Value::as_str) else {
        return false;
    };
    let mut kept = Kept::of(backup, key);
    kept.shown = Some(now);
    kept.keep(backup)
}

/// The same, for whoever doesn't have the settings open.
pub fn note_recovery_key_shown(journal: &Path, now: i64) -> Result<(), BackupError> {
    mutate_backup_section(journal, |backup| {
        Ok((recovery_key_is_shown(backup, now), ()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    use crate::{clear_backup_config, get_backup_config};

    const KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZZYXWVTSRQPNMKJHGFEDCBA9876543210";
    const OTHER: &str = "ZZZZ456789ABCDEFGHJKMNPQRSTVWXYZZYXWVTSRQPNMKJHGFEDCBA9876543210";
    /// Some day in 2026.
    const NOW: i64 = 1_798_000_000;

    fn journal(key: &str, confirmed: bool) -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        std::fs::create_dir(journal.path().join("config")).unwrap();
        set(journal.path(), key, confirmed);
        journal
    }

    fn set(journal: &Path, key: &str, confirmed: bool) {
        mutate_backup_section(journal, |backup| {
            backup.insert("recovery_key".into(), key.into());
            backup.insert("confirmed_recovery_key".into(), confirmed.into());
            Ok((true, ()))
        })
        .unwrap();
    }

    fn ask(journal: &Path, now: i64) -> Result<KeyAsk, KeyTestRefusal> {
        recovery_key_ask(journal, now).unwrap()
    }

    fn all(journal: &Path, typed: &str, now: i64) -> Result<bool, KeyTestRefusal> {
        try_recovery_key(journal, &KeyAnswer::All(typed.to_owned()), now).unwrap()
    }

    fn some(journal: &Path, typed: &[(u8, &str)], now: i64) -> Result<bool, KeyTestRefusal> {
        let typed = typed
            .iter()
            .map(|(group, typed)| (*group, (*typed).to_owned()));
        try_recovery_key(journal, &KeyAnswer::Groups(typed.collect()), now).unwrap()
    }

    fn group(group: u8) -> &'static str {
        let at = usize::from(group - 1) * 4;
        &KEY[at..at + 4]
    }

    /// Types the two groups that are asked for, and gives their numbers.
    fn right_groups(journal: &Path, now: i64) -> [u8; 2] {
        let Ok(KeyAsk::Groups([one, other])) = ask(journal, now) else {
            panic!("no groups are asked for");
        };
        let typed = [(one, group(one)), (other, group(other))];
        assert_eq!(some(journal, &typed, now), Ok(true));
        [one, other]
    }

    fn typed_in_settings(journal: &Path, now: i64) {
        mutate_backup_section(journal, |backup| {
            Ok((recovery_key_was_typed(backup, now), ()))
        })
        .unwrap();
    }

    #[test]
    fn a_journal_without_a_key_takes_the_typed_one() {
        let empty = tempfile::tempdir().unwrap();
        let empty = empty.path();
        std::fs::create_dir(empty.join("config")).unwrap();
        assert_eq!(
            is_recovery_key(empty, KEY, NOW).unwrap(),
            Err(KeyTestRefusal::NoKey)
        );
        assert!(adopt_recovery_key(empty, &KEY[1..], NOW).is_err());
        assert!(get_backup_config(empty).unwrap()["recovery_key"].is_null());
        assert!(adopt_recovery_key(empty, KEY, NOW).unwrap());
        let backup = get_backup_config(empty).unwrap();
        assert_eq!(backup["recovery_key"], KEY);
        assert_eq!(backup["confirmed_recovery_key"], true);
        assert_eq!(backup["enabled"], false);
        let test = recovery_key_test(empty).unwrap().unwrap();
        assert_eq!((test.at, test.was_on_screen), (NOW, false));

        // One that's there stays, also when nobody said that they have it.
        for is_confirmed in [true, false] {
            let journal = journal(OTHER, is_confirmed);
            let before = get_backup_config(journal.path()).unwrap();
            assert!(!adopt_recovery_key(journal.path(), KEY, NOW).unwrap());
            assert_eq!(get_backup_config(journal.path()).unwrap(), before);
        }
    }

    #[test]
    fn typed_for_something_else_it_counts_too() {
        let journal = journal(KEY, true);
        let journal = journal.path();
        assert_eq!(is_recovery_key(journal, OTHER, NOW).unwrap(), Ok(false));
        assert_eq!(recovery_key_test(journal).unwrap(), None);
        let typed = format_recovery_key_display(KEY).unwrap().to_lowercase();
        assert_eq!(is_recovery_key(journal, &typed, NOW).unwrap(), Ok(true));
        assert_eq!(recovery_key_test(journal).unwrap().unwrap().at, NOW);
        // Nobody would be asked for it now, and it's right all the same.
        assert_eq!(is_recovery_key(journal, KEY, NOW + DAY).unwrap(), Ok(true));
        assert_eq!(recovery_key_test(journal).unwrap().unwrap().at, NOW);
        set(journal, KEY, false);
        assert_eq!(
            is_recovery_key(journal, KEY, NOW).unwrap(),
            Err(KeyTestRefusal::NoKey)
        );
    }

    #[test]
    fn all_of_it_first_and_then_two_groups_a_year() {
        let journal = journal(KEY, true);
        let journal = journal.path();
        assert_eq!(recovery_key_test(journal).unwrap(), None);
        assert_eq!(ask(journal, NOW), Ok(KeyAsk::All));
        assert_eq!(all(journal, OTHER, NOW), Ok(false));
        assert_eq!(all(journal, &KEY[1..], NOW), Ok(false));
        assert_eq!(
            some(journal, &[(1, group(1)), (2, group(2))], NOW),
            Err(KeyTestRefusal::NotAsked)
        );
        assert_eq!(recovery_key_test(journal).unwrap(), None);
        // As somebody types it.
        let typed = format_recovery_key_display(KEY)
            .unwrap()
            .to_lowercase()
            .replace('0', "o");
        assert_eq!(all(journal, &typed, NOW), Ok(true));
        let test = recovery_key_test(journal).unwrap().unwrap();
        assert_eq!((test.at, test.due), (NOW, NOW + YEAR));
        assert_eq!(
            (test.stops, test.was_on_screen),
            (NOW + YEAR + 90 * DAY, false)
        );
        assert_eq!(ask(journal, NOW + YEAR - 1), Err(KeyTestRefusal::NotAsked));
        assert_eq!(all(journal, KEY, NOW + 1), Err(KeyTestRefusal::NotAsked));

        let due = NOW + YEAR;
        let Ok(KeyAsk::Groups([one, other])) = ask(journal, due) else {
            panic!("no groups are asked for");
        };
        assert!(1 <= one && one < other && other <= KEY_GROUPS);
        // It stays the same pair, and only that will do.
        assert_eq!(
            ask(journal, due + 200 * DAY),
            Ok(KeyAsk::Groups([one, other]))
        );
        assert_eq!(
            some(journal, &[(one, group(one)), (other, "!!!!")], due),
            Ok(false)
        );
        assert_eq!(
            some(journal, &[(one, group(one))], due),
            Err(KeyTestRefusal::NotAsked)
        );
        assert_eq!(all(journal, KEY, due), Err(KeyTestRefusal::NotAsked));
        assert_eq!(recovery_key_test(journal).unwrap(), Some(test));
        assert_eq!(right_groups(journal, due), [one, other]);
        assert_eq!(recovery_key_test(journal).unwrap().unwrap().due, due + YEAR);
    }

    /// Typing what's on the screen shows little, so two weeks later it's asked
    /// for again. Seeing it in between doesn't help.
    #[test]
    fn a_key_that_was_just_on_a_screen() {
        let journal = journal(KEY, true);
        let journal = journal.path();
        note_recovery_key_shown(journal, NOW).unwrap();
        assert_eq!(all(journal, KEY, NOW + DAY - 1), Ok(true));
        let test = recovery_key_test(journal).unwrap().unwrap();
        assert_eq!((test.due, test.was_on_screen), (test.at + 14 * DAY, true));
        assert_eq!(test.stops, test.due + 90 * DAY);
        // Typing all of it somewhere else before then changes nothing.
        typed_in_settings(journal, test.due - 1);
        assert_eq!(recovery_key_test(journal).unwrap(), Some(test));

        note_recovery_key_shown(journal, test.due - 1).unwrap();
        right_groups(journal, test.due);
        let again = recovery_key_test(journal).unwrap().unwrap();
        assert_eq!((again.at, again.was_on_screen), (test.due, true));
        right_groups(journal, again.due);
        let last = recovery_key_test(journal).unwrap().unwrap();
        assert_eq!((last.due, last.was_on_screen), (last.at + YEAR, false));
        // Seeing it later takes nothing away from that.
        note_recovery_key_shown(journal, last.at + 5).unwrap();
        typed_in_settings(journal, last.at + 6);
        assert_eq!(recovery_key_test(journal).unwrap(), Some(last));
    }

    #[test]
    fn all_of_it_typed_in_the_settings_counts() {
        let journal = journal(KEY, true);
        let journal = journal.path();
        typed_in_settings(journal, NOW);
        let test = recovery_key_test(journal).unwrap().unwrap();
        assert_eq!((test.at, test.was_on_screen), (NOW, false));
        typed_in_settings(journal, test.due);
        assert_eq!(recovery_key_test(journal).unwrap().unwrap().at, test.due);
    }

    #[test]
    fn another_key_was_never_tested() {
        let journal = journal(KEY, true);
        let journal = journal.path();
        assert_eq!(all(journal, KEY, NOW), Ok(true));
        set(journal, OTHER, true);
        assert_eq!(recovery_key_test(journal).unwrap(), None);
        assert_eq!(ask(journal, NOW), Ok(KeyAsk::All));
        // Nor was one that nobody said they have.
        set(journal, KEY, false);
        assert_eq!(recovery_key_test(journal).unwrap(), None);
        assert_eq!(ask(journal, NOW), Err(KeyTestRefusal::NoKey));
        assert_eq!(all(journal, KEY, NOW), Err(KeyTestRefusal::NoKey));
        set(journal, KEY, true);
        assert!(recovery_key_test(journal).unwrap().is_some());
    }

    #[test]
    fn turning_backup_off_keeps_it() {
        let journal = journal(KEY, true);
        let journal = journal.path();
        assert_eq!(all(journal, KEY, NOW), Ok(true));
        let test = recovery_key_test(journal).unwrap();
        clear_backup_config(journal).unwrap();
        assert_eq!(recovery_key_test(journal).unwrap(), test);
    }

    /// A clock that was ahead for a day, or settings that somebody wrote in.
    #[test]
    fn what_makes_no_sense_is_asked_again() {
        let journal = journal(KEY, true);
        let journal = journal.path();
        assert_eq!(all(journal, KEY, NOW + 1000 * DAY), Ok(true));
        assert!(matches!(ask(journal, NOW), Ok(KeyAsk::Groups(_))));
        right_groups(journal, NOW);
        assert_eq!(recovery_key_test(journal).unwrap().unwrap().at, NOW);
        for kept in [
            json!(5),
            json!({"key": 3}),
            json!({"key": mark(KEY), "tested": "x"}),
        ] {
            mutate_backup_section(journal, |backup| {
                backup.insert(FIELD.into(), kept);
                Ok((true, ()))
            })
            .unwrap();
            assert_eq!(ask(journal, NOW), Ok(KeyAsk::All));
        }
    }

    #[test]
    fn the_settings_never_say_more_than_they_did() {
        let journal = journal(KEY, true);
        note_recovery_key_shown(journal.path(), NOW).unwrap();
        let kept = get_backup_config(journal.path()).unwrap()[FIELD].to_string();
        for group in KEY.as_bytes().chunks(4) {
            assert!(
                !kept.contains(std::str::from_utf8(group).unwrap()),
                "{kept}"
            );
        }
    }

    #[test]
    fn every_pair_of_groups_can_come() {
        let mut seen = std::collections::BTreeSet::new();
        for at in 0..4000 {
            let test = KeyTest {
                at,
                due: 0,
                stops: 0,
                was_on_screen: false,
            };
            seen.insert(groups(KEY, &test));
        }
        assert_eq!(seen.len(), 16 * 15 / 2);
    }
}
