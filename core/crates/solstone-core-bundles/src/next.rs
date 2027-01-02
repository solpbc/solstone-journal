// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What there is to do, going by what's on record and nothing else. No drive
//! is asked for it, so it can be asked as often as anybody likes.
//!
//! Every state has its own line here. A new one doesn't compile until somebody
//! has decided what follows from it.

use std::collections::HashSet;

use jiff::{SignedDuration, Timestamp};

use crate::join::Coming;
use crate::out::{OutRest, OutWait};
use crate::place::Checks;
use crate::workspace::{Pause, Rest, Saving, Since, Wait};

pub(crate) const DAY: SignedDuration = SignedDuration::from_hours(24);
/// How long after everything on a place was read it's read again.
const CHECK_AFTER: i32 = 90;
/// How long one that ended for good is left alone.
const NO_CHECK_FOR: i32 = 30;

/// What's true right now, and not on record.
#[derive(Debug, Clone, Copy)]
pub struct Facts {
    pub now: Timestamp,
    pub since: Since,
}

/// What's on record.
#[derive(Debug, Clone, Default)]
pub struct Records {
    /// The bundles in the workspace, oldest first.
    pub bundles: Vec<OnWay>,
    /// Oldest first.
    pub places: Vec<OnRecord>,
    /// Files that are to be imported, and the bundles they're in.
    pub imports: Vec<(String, u64)>,
    /// Bundles, listed or saved, that nobody knows what can be imported from.
    pub unsorted: Vec<String>,
    /// Saved bundles without a search file that could have one.
    pub unsearched: Vec<String>,
    /// What's being taken out, oldest first.
    pub outs: Vec<OnWayOut>,
    /// The owner typed in the recovery key of now.
    pub is_typed_in: bool,
}

/// Something that's being taken out.
#[derive(Debug, Clone)]
pub struct OnWayOut {
    pub id: String,
    /// It's about many bundles, and can take days.
    pub is_many: bool,
    /// All that's left is to clear up. That needs no place.
    pub is_clearing: bool,
    pub rest: OutRest,
    pub since: Option<Since>,
}

/// A bundle that isn't saved yet.
#[derive(Debug, Clone)]
pub struct OnWay {
    pub id: String,
    pub rest: Rest,
    pub since: Option<Since>,
    pub saving: Option<Saving>,
    pub replaces: Option<String>,
}

/// A place.
#[derive(Debug, Clone, Default)]
pub struct OnRecord {
    pub id: String,
    pub off: bool,
    /// The owner turned it off. That's only one of the reasons for `off`.
    pub turned_off: bool,
    /// That's why it's off. A save to it begins anew on another one.
    pub is_lost: bool,
    /// There's something on it that can be removed, or this copy of the journal
    /// never looked at it.
    pub has_left: bool,
    /// Something on it got another name since that was last written there.
    pub has_new_names: bool,
    /// It has a bundle that the journal has too.
    pub holds_any: bool,
    /// It was lost and found again, and not all of it was read since.
    pub holds_stale: bool,
    pub added: String,
    pub checks: Checks,
    pub gone_at: Option<u64>,
    /// An earlier recovery key opens it. Nothing is saved there until it's the
    /// one of now.
    pub is_behind: bool,
    /// Something there is, or may be, for an earlier one. That's also so as long
    /// as it's behind.
    pub needs_earlier: bool,
    /// It has bundles that the journal doesn't. Nothing there is checked before
    /// that's over.
    pub coming: Option<Coming>,
    /// It has some that no whole list names, and they're read piece by piece.
    pub reading: Option<Coming>,
}

/// One thing to do, with the id it's about.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Todo {
    /// Another bundle is instead of this one.
    Clear(String),
    Import {
        bundle: String,
        file: u64,
    },
    List(String),
    /// Finds out what can be imported.
    Sort(String),
    Save {
        bundle: String,
        place: String,
    },
    /// Has the recovery key of now open a place, and not the one before.
    Renew(String),
    /// Takes in what's on a place and not in the journal.
    TakeIn(String),
    /// Reads the bundles there that have no whole list, and makes one.
    ReadRest(String),
    /// Removes what's left on a place of bundles that are gone, and has it know
    /// what the others are called by now.
    Tidy(String),
    /// Makes its search file.
    Index(String),
    Check(String),
    /// Goes on with something that's being taken out.
    Out(String),
}

impl Records {
    /// All of it, in the order it's done in.
    pub fn next(&self, facts: &Facts) -> Vec<Todo> {
        let here: HashSet<_> = self.bundles.iter().map(|bundle| &bundle.id).collect();
        let replaced = self.bundles.iter().filter_map(|new| new.replaces.as_ref());
        let replaced: HashSet<_> = replaced.filter(|old| here.contains(old)).collect();
        let bundles = || {
            let bundles = self.bundles.iter();
            bundles.filter(|bundle| !replaced.contains(&bundle.id))
        };
        let places = || self.places.iter().filter(|place| !place.off);
        let ready = || places().filter(|place| !place.is_behind);
        let clear = self.bundles.iter().filter(|old| replaced.contains(&old.id));
        let imports = self.imports.iter().cloned();
        let imports = imports.map(|(bundle, file)| Todo::Import { bundle, file });
        // What's away or lost is for the one that's going on to say. What was
        // stopped is cleared up all the same, or it would stay there unsealed.
        let is_on = self.places.iter().any(|place| !place.turned_off);
        let out = |is_many: bool| {
            let outs = self.outs.iter().filter(move |out| is_on || out.is_clearing);
            let outs = outs.filter(move |out| out.is_many == is_many);
            let outs = outs.filter(|out| out_goes_on(&out.rest, out.since.as_ref(), facts));
            outs.map(|out| Todo::Out(out.id.clone()))
        };
        let list = bundles().filter(|bundle| goes_on(&bundle.rest, bundle.since.as_ref(), facts));
        let sort = self.unsorted.iter().filter(|id| !replaced.contains(id));
        let is_lost = |saving: &Saving| {
            let mut places = self.places.iter();
            places.any(|place| place.is_lost && place.id == saving.place)
        };
        let save = bundles().filter_map(|bundle| {
            let place = match &bundle.saving {
                _ if bundle.rest != Rest::Listed => return None,
                None => ready().next()?,
                Some(saving) if is_lost(saving) => ready().next()?,
                Some(saving) => {
                    let goes_on = goes_on(&saving.rest, saving.since.as_ref(), facts);
                    ready().find(|place| goes_on && place.id == saving.place)?
                }
            };
            Some(Todo::Save {
                bundle: bundle.id.clone(),
                place: place.id.clone(),
            })
        });
        // One that was away then can only be back if something was mounted.
        let usable = || {
            let places = places();
            places.filter(|place| place.gone_at.is_none_or(|then| then != facts.since.mounts))
        };
        let take_in = usable().filter(|place| {
            let coming = place.coming.as_ref();
            coming.is_some_and(|coming| goes_on(&coming.rest, coming.since.as_ref(), facts))
        });
        let read_rest = usable().filter(|place| {
            let far = place.reading.as_ref().filter(|_| place.coming.is_none());
            far.is_some_and(|far| goes_on(&far.rest, far.since.as_ref(), facts))
        });
        let renew = usable().filter(|place| self.is_typed_in && place.needs_earlier);
        // Nothing is sealed for the recovery key before. The next one brings them.
        let has_new_names = |place: &OnRecord| place.has_new_names && !place.is_behind;
        let tidy = usable().filter(|place| place.has_left || has_new_names(place));
        let check = usable().filter(|place| wants_check(place, facts.now));
        clear
            .map(|old| Todo::Clear(old.id.clone()))
            .chain(imports)
            // Somebody waits for these.
            .chain(out(false))
            // So do whoever just picked that drive.
            .chain(take_in.map(|place| Todo::TakeIn(place.id.clone())))
            .chain(list.map(|bundle| Todo::List(bundle.id.clone())))
            .chain(sort.cloned().map(Todo::Sort))
            // That takes minutes, and a save can take days.
            .chain(self.unsearched.iter().cloned().map(Todo::Index))
            // Saves wait for it, and so does a key that somebody else may have.
            .chain(renew.map(|place| Todo::Renew(place.id.clone())))
            .chain(save)
            .chain(out(true))
            // It can take days too, and nobody's waiting for it.
            .chain(read_rest.map(|place| Todo::ReadRest(place.id.clone())))
            .chain(tidy.map(|place| Todo::Tidy(place.id.clone())))
            .chain(check.map(|place| Todo::Check(place.id.clone())))
            .collect()
    }
}

/// Whether a list or a save that ended like this goes on without being asked.
fn goes_on(rest: &Rest, then: Option<&Since>, facts: &Facts) -> bool {
    let now = facts.since;
    let something_was_mounted = || then.is_some_and(|then| then.mounts != now.mounts);
    match rest {
        // It was interrupted, cut off, or never begun.
        Rest::Paused(Pause::Stopped) => true,
        Rest::Paused(Pause::NoRoom { free_up }) => then.is_some_and(|then| {
            let more = i64::try_from(*free_up).unwrap_or(i64::MAX);
            now.room >= then.room.saturating_add(more)
        }),
        Rest::Waiting(wait) => match wait {
            Wait::SourceGone
            | Wait::UnreadZips { .. }
            | Wait::PlaceGone
            | Wait::PlaceFull { .. }
            | Wait::PlaceFailing => something_was_mounted(),
            // The owner has to do or say something.
            Wait::Locked
            | Wait::UnknownLock
            | Wait::LockedWithOthers { .. }
            | Wait::MissingPart { .. }
            | Wait::SourceChanged
            | Wait::NothingSaved
            | Wait::CouldNotRead
            | Wait::FoldersClosed
            | Wait::Failed { .. } => false,
        },
        Rest::Listed | Rest::Damaged => false,
    }
}

/// The same for what's being taken out.
fn out_goes_on(rest: &OutRest, then: Option<&Since>, facts: &Facts) -> bool {
    let something_was_mounted = || then.is_some_and(|then| then.mounts != facts.since.mounts);
    match rest {
        OutRest::GoesOn => true,
        OutRest::Waits(wait) => match wait {
            OutWait::NoRoom { free_up } => then.is_some_and(|then| {
                let more = i64::try_from(*free_up).unwrap_or(i64::MAX);
                facts.since.room >= then.room.saturating_add(more)
            }),
            OutWait::PlaceGone { .. } | OutWait::TargetGone | OutWait::TargetFull { .. } => {
                something_was_mounted()
            }
            OutWait::PlaceLocked | OutWait::Failed { .. } => false,
        },
        OutRest::Done | OutRest::Stopped => false,
    }
}

fn wants_check(place: &OnRecord, now: Timestamp) -> bool {
    let checks = &place.checks;
    if !place.holds_any || place.coming.is_some() {
        return false;
    }
    let is_past = |when: &str, days: i32| {
        let when: Option<Timestamp> = when.parse().ok();
        // A date from the future would never come.
        when.is_none_or(|when| now.duration_since(when).abs() >= DAY * days)
    };
    let last = checks.whole.as_deref().unwrap_or(&place.added);
    let is_due = || place.holds_stale || is_past(last, CHECK_AFTER);
    let left_alone = || {
        let ended = checks.ended.as_deref();
        ended.is_some_and(|ended| !is_past(ended, NO_CHECK_FOR))
    };
    checks.wanted || is_due() && !left_alone()
}

#[cfg(test)]
mod tests {
    use std::slice;

    use super::*;

    const ROOM: i64 = 1000;
    const MOUNTS: u64 = 7;

    fn ago(days: i32) -> String {
        (now() - DAY * days).to_string()
    }

    fn now() -> Timestamp {
        "2027-06-01T12:00:00Z".parse().unwrap()
    }

    fn facts(mounts: u64, room: i64) -> Facts {
        Facts {
            now: now(),
            since: Since { mounts, room },
        }
    }

    /// Every way to rest there is. The `match` is for whoever adds one.
    fn rests() -> Vec<Rest> {
        let code = || "workspace_failed".to_owned();
        let all = vec![
            Rest::Paused(Pause::Stopped),
            Rest::Paused(Pause::NoRoom { free_up: 50 }),
            Rest::Waiting(Wait::Locked),
            Rest::Waiting(Wait::UnknownLock),
            Rest::Waiting(Wait::LockedWithOthers { at: Vec::new() }),
            Rest::Waiting(Wait::UnreadZips { names: Vec::new() }),
            Rest::Waiting(Wait::MissingPart { names: Vec::new() }),
            Rest::Waiting(Wait::SourceGone),
            Rest::Waiting(Wait::SourceChanged),
            Rest::Waiting(Wait::PlaceGone),
            Rest::Waiting(Wait::PlaceFull { free_up: 50 }),
            Rest::Waiting(Wait::PlaceFailing),
            Rest::Waiting(Wait::NothingSaved),
            Rest::Waiting(Wait::CouldNotRead),
            Rest::Waiting(Wait::FoldersClosed),
            Rest::Waiting(Wait::Failed { code: code() }),
            Rest::Listed,
            Rest::Damaged,
        ];
        for rest in &all {
            match rest {
                Rest::Paused(Pause::Stopped | Pause::NoRoom { .. })
                | Rest::Listed
                | Rest::Damaged
                | Rest::Waiting(
                    Wait::Locked
                    | Wait::UnknownLock
                    | Wait::LockedWithOthers { .. }
                    | Wait::UnreadZips { .. }
                    | Wait::MissingPart { .. }
                    | Wait::SourceGone
                    | Wait::SourceChanged
                    | Wait::PlaceGone
                    | Wait::PlaceFull { .. }
                    | Wait::PlaceFailing
                    | Wait::NothingSaved
                    | Wait::CouldNotRead
                    | Wait::FoldersClosed
                    | Wait::Failed { .. },
                ) => {}
            }
        }
        all
    }

    /// The code of a state, as it's written down.
    fn named(rest: &Rest) -> String {
        let rest = serde_json::to_value(rest).unwrap();
        let reason = &rest["reason"];
        let reason = reason.as_object().map_or_else(
            || reason.as_str().map(str::to_owned),
            |reason| reason.keys().next().cloned(),
        );
        reason.unwrap_or_else(|| rest["state"].as_str().unwrap().to_owned())
    }

    fn on_way(id: &str, rest: Rest) -> OnWay {
        let since = Since {
            mounts: MOUNTS,
            room: ROOM,
        };
        OnWay {
            id: id.into(),
            rest,
            since: Some(since),
            saving: None,
            replaces: None,
        }
    }

    fn saving(id: &str, rest: Rest) -> OnWay {
        let listed = on_way(id, Rest::Listed);
        let saving = Saving {
            place: "p".into(),
            now: false,
            rest,
            since: listed.since,
            done: crate::workspace::Progress::default(),
            left: None,
            agreed: None,
        };
        OnWay {
            saving: Some(saving),
            ..listed
        }
    }

    fn place() -> OnRecord {
        OnRecord {
            id: "p".into(),
            holds_any: true,
            added: ago(1),
            ..OnRecord::default()
        }
    }

    /// The one it was going to is lost, and there's another by now.
    #[test]
    fn a_save_to_a_lost_drive() {
        let lost = OnRecord {
            off: true,
            is_lost: true,
            ..place()
        };
        let other = OnRecord {
            id: "q".into(),
            ..place()
        };
        for rest in [Rest::Paused(Pause::Stopped), Rest::Waiting(Wait::PlaceGone)] {
            let mut records = Records {
                bundles: vec![saving("a", rest)],
                places: vec![lost.clone()],
                ..Records::default()
            };
            assert_eq!(records.next(&facts(MOUNTS, ROOM)), []);
            records.places.push(other.clone());
            let save = Todo::Save {
                bundle: "a".into(),
                place: "q".into(),
            };
            assert_eq!(records.next(&facts(MOUNTS, ROOM)), [save]);
        }
    }

    /// What was lost and found again is read, whenever the last time was.
    #[test]
    fn what_was_found_again_is_read() {
        let mut found = OnRecord {
            holds_stale: true,
            ..place()
        };
        assert!(wants_check(&found, now()));
        found.checks.ended = Some(ago(0));
        assert!(!wants_check(&found, now()));
        found.holds_stale = false;
        found.checks.ended = None;
        assert!(!wants_check(&found, now()));
    }

    /// Bundles without a whole list wait for the ones that have one, and for
    /// whatever is saved.
    #[test]
    fn what_has_no_list_is_read_last() {
        let reading = |rest| {
            Some(Coming {
                rest,
                ..Coming::default()
            })
        };
        let mut records = Records {
            bundles: vec![on_way("b", Rest::Listed)],
            places: vec![OnRecord {
                reading: reading(Rest::Paused(Pause::Stopped)),
                coming: Some(Coming::default()),
                has_left: true,
                ..place()
            }],
            ..Records::default()
        };
        let here = facts(MOUNTS, ROOM);
        let (take_in, tidy) = (Todo::TakeIn("p".into()), Todo::Tidy("p".into()));
        let read = Todo::ReadRest("p".into());
        assert_eq!(records.next(&here), [take_in, save("b"), tidy.clone()]);
        records.places[0].coming = None;
        assert_eq!(records.next(&here), [save("b"), read, tidy.clone()]);
        let code = "kept_failing".to_owned();
        records.places[0].reading = reading(Rest::Waiting(Wait::Failed { code }));
        assert_eq!(records.next(&here), [save("b"), tidy]);
    }

    fn save(id: &str) -> Todo {
        Todo::Save {
            bundle: id.into(),
            place: "p".into(),
        }
    }

    /// What goes on by itself: always, with more room, with something mounted,
    /// or never.
    #[test]
    fn what_follows_from_every_state() {
        let (same, room) = (facts(MOUNTS, ROOM), facts(MOUNTS, ROOM + 50));
        let (less, mounted) = (facts(MOUNTS, ROOM + 49), facts(MOUNTS + 1, ROOM));
        for rest in rests() {
            let name = named(&rest);
            let goes: [bool; 4] = match name.as_str() {
                "stopped" => [true; 4],
                "no_room" => [false, false, true, false],
                "source_gone" | "unread_zips" | "place_gone" | "place_full" | "place_failing" => {
                    [false, false, false, true]
                }
                "locked" | "unknown_lock" | "locked_with_others" | "missing_part"
                | "source_changed" | "nothing_saved" | "could_not_read" | "folders_closed"
                | "failed" | "listed" | "damaged" => [false; 4],
                other => panic!("{other}"),
            };
            for (facts, goes) in [same, less, room, mounted].iter().zip(goes) {
                let todo = |bundle| {
                    let records = Records {
                        bundles: vec![bundle],
                        places: vec![place()],
                        ..Records::default()
                    };
                    records.next(facts)
                };
                let wanted = |todo| if goes { vec![todo] } else { Vec::new() };
                let listing = match name.as_str() {
                    // With a place, the save is next.
                    "listed" => vec![save("b")],
                    _ => wanted(Todo::List("b".into())),
                };
                assert_eq!(todo(on_way("b", rest.clone())), listing, "{name}");
                assert_eq!(todo(saving("b", rest.clone())), wanted(save("b")), "{name}");
                // Nobody knows what there was then, so it's the owner's.
                let mut unknown = saving("b", rest.clone());
                unknown.saving.as_mut().unwrap().since = None;
                let wanted = if name == "stopped" {
                    vec![save("b")]
                } else {
                    Vec::new()
                };
                assert_eq!(todo(unknown), wanted, "{name}");
            }
        }
    }

    #[test]
    fn nothing_is_saved_without_a_place_that_is_on() {
        let off = OnRecord {
            off: true,
            has_left: true,
            added: ago(1000),
            ..place()
        };
        let stopped = Rest::Paused(Pause::Stopped);
        for places in [vec![], vec![off]] {
            let records = Records {
                bundles: vec![on_way("a", Rest::Listed), saving("b", stopped.clone())],
                places,
                ..Records::default()
            };
            assert_eq!(records.next(&facts(MOUNTS, ROOM)), []);
        }
    }

    #[test]
    fn one_thing_after_another() {
        let stopped = || Rest::Paused(Pause::Stopped);
        let mut new = on_way("new", stopped());
        new.replaces = Some("old".into());
        // Long gone, so there's nothing to clear.
        let mut other = saving("other", stopped());
        other.replaces = Some("older".into());
        let records = Records {
            bundles: vec![saving("old", stopped()), other, new],
            places: vec![OnRecord {
                has_left: true,
                added: ago(90),
                ..place()
            }],
            imports: vec![("i".into(), 4)],
            unsorted: vec!["old".into(), "s".into()],
            unsearched: vec!["s".into()],
            outs: Vec::new(),
            is_typed_in: true,
        };
        let all = [
            Todo::Clear("old".into()),
            Todo::Import {
                bundle: "i".into(),
                file: 4,
            },
            Todo::List("new".into()),
            Todo::Sort("s".into()),
            Todo::Index("s".into()),
            save("other"),
            Todo::Tidy("p".into()),
            Todo::Check("p".into()),
        ];
        assert_eq!(records.next(&facts(MOUNTS, ROOM)), all);
    }

    /// Nothing on a drive is changed for a recovery key that nobody typed in.
    #[test]
    fn a_new_key_waits_until_its_typed_in() {
        let with = |is_typed_in: bool| Records {
            places: vec![OnRecord {
                is_behind: true,
                needs_earlier: true,
                ..place()
            }],
            is_typed_in,
            ..Records::default()
        };
        assert_eq!(with(false).next(&facts(MOUNTS, ROOM)), []);
        let renew = Todo::Renew("p".into());
        assert_eq!(with(true).next(&facts(MOUNTS, ROOM)), [renew]);
    }

    /// Nothing is sealed for the key before, and the renewal writes them anyway.
    #[test]
    fn a_new_name_is_reason_enough() {
        let with = |is_behind, gone_at| Records {
            places: vec![OnRecord {
                has_new_names: true,
                is_behind,
                gone_at,
                ..place()
            }],
            ..Records::default()
        };
        let (tidy, now) = ([Todo::Tidy("p".into())], facts(MOUNTS, ROOM));
        assert_eq!(with(false, None).next(&now), tidy);
        assert_eq!(with(true, None).next(&now), []);
        let away = with(false, Some(MOUNTS));
        assert_eq!(away.next(&now), []);
        assert_eq!(away.next(&facts(MOUNTS + 1, ROOM)), tidy);
    }

    /// One file or bundle comes before anything that's brought in, and all of
    /// it after. What waits goes on by itself when it can, and what's over
    /// never does.
    #[test]
    fn what_is_taken_out() {
        let out = |id: &str, is_many, rest| OnWayOut {
            id: id.into(),
            is_many,
            is_clearing: false,
            rest,
            since: Some(Since {
                mounts: MOUNTS,
                room: ROOM,
            }),
        };
        let gone = || OutRest::Waits(OutWait::TargetGone);
        let records = Records {
            bundles: vec![on_way("new", Rest::Paused(Pause::Stopped))],
            places: vec![place()],
            outs: vec![
                out("all", true, OutRest::GoesOn),
                out("one", false, OutRest::GoesOn),
                out("waits", false, gone()),
                out("over", false, OutRest::Done),
                out("stopped", true, OutRest::Stopped),
            ],
            ..Records::default()
        };
        let todo = |id: &str| Todo::Out(id.into());
        let list = Todo::List("new".into());
        let now = records.next(&facts(MOUNTS, ROOM));
        assert_eq!(now, [todo("one"), list.clone(), todo("all")]);
        let mounted = records.next(&facts(MOUNTS + 1, ROOM));
        assert_eq!(
            mounted,
            [todo("one"), todo("waits"), list.clone(), todo("all")]
        );
        // With everything turned off it stays as it is, and one drive is enough
        // to go on. A lost one still has something to say about it.
        let with = |places: Vec<OnRecord>| {
            let records = Records {
                places,
                ..records.clone()
            };
            records.next(&facts(MOUNTS, ROOM))
        };
        let off = OnRecord {
            off: true,
            turned_off: true,
            ..place()
        };
        let lost = OnRecord {
            off: true,
            is_lost: true,
            ..place()
        };
        assert_eq!(with(vec![off.clone()]), slice::from_ref(&list));
        for other in [place(), lost] {
            let now = with(vec![off.clone(), other]);
            assert_eq!(now, [todo("one"), list.clone(), todo("all")]);
        }
        // What was stopped goes from where it was going all the same.
        let stopped = Records {
            places: vec![off],
            outs: vec![
                out("one", false, OutRest::GoesOn),
                OnWayOut {
                    is_clearing: true,
                    ..out("clears", false, OutRest::GoesOn)
                },
            ],
            ..records.clone()
        };
        let now = stopped.next(&facts(MOUNTS, ROOM));
        assert_eq!(now, [todo("clears"), list]);
    }

    #[test]
    fn when_a_place_is_read_again() {
        let checks = |wanted, whole: Option<i32>, ended: Option<i32>| Checks {
            wanted,
            whole: whole.map(ago),
            ended: ended.map(ago),
            ..Checks::default()
        };
        for (added, checks, is_wanted) in [
            (1, checks(false, None, None), false),
            (89, checks(false, None, None), false),
            (90, checks(false, None, None), true),
            (400, checks(false, Some(89), None), false),
            (400, checks(false, Some(90), None), true),
            // Somebody stopped it, or it couldn't be done.
            (400, checks(false, Some(90), Some(29)), false),
            (400, checks(false, Some(90), Some(30)), true),
            // It's wanted, whatever was before.
            (1, checks(true, Some(1), Some(1)), true),
            // The clock was wrong then.
            (400, checks(false, Some(-400), None), true),
            (400, checks(false, Some(-1), None), false),
        ] {
            let one = |place: OnRecord| {
                let places = vec![place];
                Records {
                    places,
                    ..Records::default()
                }
            };
            let place = OnRecord {
                added: ago(added),
                checks: checks.clone(),
                ..place()
            };
            let wanted = match is_wanted {
                true => vec![Todo::Check("p".into())],
                false => Vec::new(),
            };
            let now = facts(MOUNTS, ROOM);
            assert_eq!(one(place.clone()).next(&now), wanted, "{checks:?}");
            // While it's away, nobody runs after it.
            let away = OnRecord {
                gone_at: Some(MOUNTS),
                has_left: true,
                ..place.clone()
            };
            assert_eq!(one(away.clone()).next(&now), []);
            let back = one(away).next(&facts(MOUNTS + 1, ROOM));
            assert_eq!(back.len(), 1 + wanted.len());
            // There's nothing to read.
            let empty = OnRecord {
                holds_any: false,
                ..place
            };
            assert_eq!(one(empty).next(&now), []);
        }
    }
}
