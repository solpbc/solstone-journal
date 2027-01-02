// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How safe everything is, in one answer: the stars, why there aren't more, and
//! one thing to do next. All of it is worked out from the records each time.

use std::sync::Arc;

use axum::extract::State;
use axum::response::Response;
use jiff::{SignedDuration, Timestamp};
use serde::Serialize;
use serde_json::{Value, json};
use solstone_core_bundles::{DriveKind, KnownPlace, Saved, Tone};

use crate::Archive;
use crate::answer::{code_of, read};
use crate::bundles::{Records, Waits, is_locked, last, reason_of_key, whole};
use crate::key::KeyState;
use crate::places::Coming;

/// Something new doesn't pull the stars down for this long.
const TWO_WEEKS: SignedDuration = SignedDuration::from_hours(14 * 24);

/// A bundle, as far as the strip goes.
struct Item {
    id: String,
    name: String,
    bytes: u64,
    added: Option<Timestamp>,
    /// Some place holds it, whole or not.
    is_held: bool,
    /// Some place has all of it.
    is_full: bool,
    /// It was only on a lost drive.
    lost: Option<Again>,
    /// Some of it is damaged, and no place has all of it.
    damaged: Option<Again>,
    stars: u8,
    waits: Option<Waits>,
    /// What it came from, for the ones that need it again.
    source: Option<String>,
}

/// How far it is to being replaced, in the order that the owner hears of it.
/// The ones that take one more tap come first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Again {
    Here,
    NotYet,
    OnItsWay,
}

impl Item {
    fn counts_from(&self) -> Option<Timestamp> {
        self.added?.checked_add(TWO_WEEKS).ok()
    }

    /// Whether it's old enough. Nobody knows when a damaged one was added, and
    /// one that's lost doesn't have to be.
    fn counts(&self, now: Timestamp) -> bool {
        self.lost.is_some() || self.counts_from().is_none_or(|from| from <= now)
    }

    fn is_waiting(&self, now: Timestamp) -> bool {
        self.lost.is_none() && (!self.is_held || self.is_full && !self.counts(now))
    }

    /// It's too new to count, and something's wrong with its copy already. That
    /// doesn't get better by waiting.
    fn is_broken_early(&self, now: Timestamp) -> bool {
        self.lost.is_none() && self.is_held && !self.is_full && !self.counts(now)
    }

    /// What the owner has to do for it.
    fn step(&self) -> Option<Value> {
        let waits = self.waits.as_ref()?;
        let mut next = json!({"do": waits.why, "bundle": self.id});
        if let Some(on) = &waits.on {
            next["on"] = on.clone().into();
        }
        if let Some(free_up) = waits.free_up {
            next["free_up"] = free_up.into();
        }
        if let Some(place) = &waits.place {
            next["place"] = place.clone().into();
        }
        if let Some(source) = &self.source {
            next["source"] = source.clone().into();
        }
        Some(next)
    }
}

#[derive(Debug, Default, Serialize)]
struct Bar {
    place: String,
    name: String,
    kind: Option<DriveKind>,
    there: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    checked: Option<String>,
    fresh: u64,
    amber: u64,
    red: u64,
    writing: u64,
    unreadable: u64,
}

pub(crate) async fn now(State(archive): State<Arc<Archive>>) -> Response {
    read(archive, |archive| Ok(Records::of(archive)?.strip())).await
}

impl Records {
    fn items(&self) -> Vec<Item> {
        let time = |at: &str| at.parse().ok();
        let held = |id: &str| {
            let mut places = self.places.iter();
            let is_held = self.places.iter().any(|place| place.holds.contains_key(id));
            (is_held, places.any(|place| whole(place, id).is_some()))
        };
        let again = |id: &str| match self.brought_again(id) {
            None => Again::NotYet,
            Some((_, false)) => Again::OnItsWay,
            Some((_, true)) => Again::Here,
        };
        let lost = |id: &str| self.is_lost(id).then(|| again(id));
        // One that the owner has just removed isn't asked about again.
        let saved = self.saved.iter();
        let saved =
            saved.filter(|saved| !(self.is_to_come_again(&saved.id) && self.is_going(&saved.id)));
        let saved = saved.map(|saved| Item {
            source: saved.paths.first().map(|path| last(path)),
            lost: lost(&saved.id),
            damaged: self.is_damaged(&saved.id).then(|| again(&saved.id)),
            id: saved.id.clone(),
            name: self.owner.bundle_name(&saved.id, &saved.name),
            bytes: saved.bytes,
            added: time(&saved.added),
            is_held: held(&saved.id).0,
            is_full: held(&saved.id).1,
            stars: self.stars(&saved.id),
            waits: None,
        });
        let no_record = self.no_record.iter();
        let no_record = no_record.filter(|id| !(self.is_lost(id) && self.is_going(id)));
        let no_record = no_record.map(|id| Item {
            id: id.clone(),
            name: self.owner.bundle_name(id, ""),
            bytes: 0,
            added: None,
            is_held: held(id).0,
            is_full: held(id).1,
            stars: self.stars(id),
            lost: lost(id),
            damaged: None,
            waits: None,
            source: None,
        });
        let on_way = self.on_way.iter().map(|bundle| {
            let waits = self.waits(bundle);
            let is_drive = bundle.from == solstone_core_bundles::Looks::Drive;
            let is_away = waits
                .as_ref()
                .is_some_and(|waits| waits.why == "plug_in_source");
            let source = bundle.paths.first().filter(|_| is_drive && is_away);
            Item {
                id: bundle.id.clone(),
                name: self.owner.bundle_name(&bundle.id, &bundle.name),
                bytes: bundle.counts.bytes,
                added: time(&bundle.added),
                is_held: false,
                is_full: false,
                lost: None,
                damaged: None,
                stars: 0,
                waits,
                source: source.map(|path| last(path)),
            }
        });
        let queued = self.queued().map(|handed| {
            let own = self.owner.bundles.get(&handed.id);
            let asked = own.and_then(|own| own.asked.as_deref()).and_then(time);
            Item {
                id: handed.id.clone(),
                name: self.owner.bundle_name(&handed.id, ""),
                bytes: 0,
                added: asked.or(Some(self.now)),
                is_held: false,
                is_full: false,
                lost: None,
                damaged: None,
                stars: 0,
                waits: None,
                source: None,
            }
        });
        let all = saved.chain(no_record).chain(on_way).chain(queued);
        let mut items: Vec<_> = all.collect();
        items.sort_by(|a, b| (a.added, &a.id).cmp(&(b.added, &b.id)));
        items
    }

    pub(crate) fn strip(&self) -> Value {
        let about_keys = |out: &mut Value| {
            for (name, all) in [
                ("keep_key", self.keys_to_keep()),
                ("newer_key", self.with_a_newer_key()),
                ("unused", self.not_used()),
            ] {
                if !all.is_empty() {
                    out[name] = all.into();
                }
            }
            let named = |place: &KnownPlace| {
                let name = self.owner.place_name(place);
                json!({"place": place.id, "name": name})
            };
            let unread = self.unread().map(|(place, _)| named(place));
            for (name, all) in [
                (
                    "taken_over",
                    self.taken_over().map(named).collect::<Vec<_>>(),
                ),
                ("unread", unread.collect()),
                ("unlisted", self.still_unlisted().map(named).collect()),
            ] {
                if !all.is_empty() {
                    out[name] = all.into();
                }
            }
        };
        if self.places.is_empty() && self.lost.is_empty() {
            let mut out = json!({"archive": "can_turn_on", "key": self.key});
            about_keys(&mut out);
            if let Some(was) = self.was_on() {
                out["was"] = was;
            }
            return out;
        }
        let items = self.items();
        let counted: Vec<_> = items.iter().filter(|item| item.counts(self.now)).collect();
        let lowest = counted.iter().min_by_key(|item| (item.stars, item.added));
        let early = items.iter().filter(|item| item.is_broken_early(self.now));
        let early = self.broken(&early.collect::<Vec<_>>());
        // It doesn't take the stars, and only comes before what's left to do
        // when there are some.
        let early = early.filter(|_| lowest.is_none_or(|lowest| lowest.stars > 0));
        let reason = self
            .lost_drive(&items)
            .or(early)
            .or_else(|| lowest.and_then(|lowest| self.reason(&counted, lowest)));
        let mut out = json!({
            "archive": "on",
            "bundles": items.len(),
            "next": self.next(&items, reason.as_ref()),
            "bar": self.bar(&items),
            "key": self.key,
        });
        if let Some(lowest) = lowest {
            out["stars"] = lowest.stars.into();
            if counted.iter().any(|item| item.stars > lowest.stars) {
                out["lowest"] = json!({"id": lowest.id, "name": lowest.name});
            }
        }
        if let Some(reason) = reason {
            out["reason"] = reason.shown();
            let lost = items.iter().filter(|item| item.lost.is_some());
            if reason.code == "lost_drive" {
                out["reason"]["bytes"] = lost.clone().map(|item| item.bytes).sum::<u64>().into();
                out["reason"]["count"] = lost.clone().count().into();
                // It's in no part of the bar, so this is the only name for it.
                // None when something of it was only on another one.
                let had_all = |place: &&KnownPlace| {
                    let mut lost = lost.clone();
                    lost.all(|item| place.holds.contains_key(&item.id))
                };
                if let Some(place) = reason.place.filter(had_all) {
                    out["reason"]["place_name"] = self.owner.place_name(place).into();
                }
            }
        }
        if let Some(waiting) = self.waiting(&items) {
            out["waiting"] = waiting;
        }
        about_keys(&mut out);
        if let Some(place) = self.is_renewed() {
            out["doing"] = json!({"what": "renew", "place": place.id});
        }
        if let Some(waits) = self.out_for_owner() {
            out["out"] = waits;
        }
        out
    }

    /// The last one that was turned off, when nothing is on. What's on it is
    /// still there.
    fn was_on(&self) -> Option<Value> {
        let off = self.unused.iter().filter(|place| place.lost.is_none());
        let place = off.max_by_key(|place| (&place.off_at, place.holds.len()))?;
        let mut out = self.with_all_on(place);
        if let Some(at) = &place.off_at {
            out["since"] = self.day(at).into();
        }
        if let Some(key) = self.key_of(place) {
            out["key"] = key;
        }
        Some(out)
    }

    /// A place, and how much it has all of.
    pub(crate) fn with_all_on(&self, place: &KnownPlace) -> Value {
        let is_whole = |saved: &&Saved| whole(place, &saved.id).is_some();
        let all = self.saved.iter().filter(is_whole);
        let bytes = all.clone().map(|saved| saved.bytes).sum::<u64>();
        let name = self.owner.place_name(place);
        json!({"place": place.id, "name": name, "bundles": all.count(), "bytes": bytes})
    }

    /// A drive that's lost comes before everything else, for as long as there's
    /// no other or something was only there.
    fn lost_drive<'a>(&'a self, items: &'a [Item]) -> Option<Reason<'a>> {
        let lost = items.iter().filter(|item| item.lost.is_some());
        let first = lost.min_by_key(|item| (item.lost, std::cmp::Reverse(item.bytes), &item.id));
        let place = match first {
            Some(item) => self.lost_with(&item.id),
            None if self.places.is_empty() => self.lost.last(),
            None => None,
        };
        Some(Reason {
            code: "lost_drive",
            bundle: first,
            place: Some(place?),
            is_first: false,
        })
    }

    /// Why nothing could be brought back from the copies of these. None of them
    /// has a whole one.
    fn broken<'a>(&'a self, items: &[&'a Item]) -> Option<Reason<'a>> {
        let on = |code, is_it: &dyn Fn(&KnownPlace, &Item) -> bool| {
            items.iter().find_map(|item| {
                let place = self.places.iter().find(|place| is_it(place, item))?;
                Some(Reason {
                    code,
                    bundle: (code == "unreadable").then_some(*item),
                    place: Some(place),
                    is_first: true,
                })
            })
        };
        let is_short = |place: &KnownPlace, item: &Item| {
            let held = place.holds.get(&item.id);
            held.is_some_and(|held| !held.full && !held.stale)
        };
        // It was lost and found again, or emptied, and nobody has read it since.
        let is_stale = |place: &KnownPlace, item: &Item| {
            place.holds.get(&item.id).is_some_and(|held| held.stale)
        };
        let is_behind = |place: &KnownPlace, item: &Item| {
            place.is_behind() && place.holds.contains_key(&item.id)
        };
        // That's over, and only its owner can take it back.
        let is_taken = |place: &KnownPlace, item: &Item| {
            place.taken_over && place.holds.contains_key(&item.id)
        };
        let behind = on("earlier_key", &is_behind);
        let behind = behind.map(|reason| Reason {
            code: reason.place.map_or(reason.code, reason_of_key),
            ..reason
        });
        on("taken_over", &is_taken)
            .or(behind)
            .or_else(|| on("place_locked", &|place, item| is_locked(place, &item.id)))
            .or_else(|| {
                // What the owner can do something about comes first.
                let stages = [Again::Here, Again::NotYet, Again::OnItsWay].into_iter();
                let mut stages = stages.map(Some).chain([None]);
                stages.find_map(|stage| {
                    on("unreadable", &|place, item| {
                        item.damaged == stage && is_short(place, item)
                    })
                })
            })
            .or_else(|| on("not_checked", &is_stale))
    }

    /// The first that's true. None at five stars.
    fn reason<'a>(&'a self, counted: &[&'a Item], lowest: &Item) -> Option<Reason<'a>> {
        let about = |code, bundle, place| {
            Some(Reason {
                code,
                bundle,
                place,
                is_first: lowest.stars == 0,
            })
        };
        match self.key.state {
            KeyState::None | KeyState::Untested => return about("key_untested", None, None),
            KeyState::Overdue => return about("key_overdue", None, None),
            KeyState::Tested | KeyState::Due => {}
        }
        let mut items = counted.iter().copied();
        if let Some(item) = items.find(|item| !item.is_held) {
            return about("nowhere", Some(item), None);
        }
        if lowest.stars == 0 {
            let none = counted.iter().filter(|item| item.stars == 0);
            return self.broken(&none.copied().collect::<Vec<_>>());
        }
        let on = |is_it: &dyn Fn(&KnownPlace, &Item) -> bool| {
            let mut all = counted.iter().filter(|item| item.stars == lowest.stars);
            all.find_map(|item| {
                let place = self.places.iter().find(|place| is_it(place, item))?;
                Some((*item, place))
            })
        };
        let is_red = |place: &KnownPlace, item: &Item| {
            let mut copies = self.copies(&item.id);
            copies.any(|(on, _, tone)| on.id == place.id && tone == Tone::Red)
        };
        if let Some((_, place)) = on(&is_red) {
            return about("not_checked", None, Some(place));
        }
        // More than one place brings more reasons.
        let has_it = |place: &KnownPlace, item: &Item| {
            self.copies(&item.id).any(|(on, _, _)| on.id == place.id)
        };
        match lowest.stars {
            5.. => None,
            _ => about("only_copy", None, on(&has_it).map(|(_, place)| place)),
        }
    }

    /// One step. What would bring the first stars back comes first, then what
    /// waits for the owner, then the yearly check, then the rest.
    fn next(&self, items: &[Item], reason: Option<&Reason<'_>>) -> Value {
        let step = |what: &str| json!({"do": what});
        // All that's on it is still coming in, and nothing is read back before
        // that.
        let to_take_in = |place: &KnownPlace, coming: &Coming| {
            let mut next = step(match coming.waits {
                _ if coming.code.is_some() => "take_in",
                Some("room") => "take_in",
                Some(_) => "plug_in",
                None => return step("wait"),
            });
            next["place"] = place.id.clone().into();
            next
        };
        let to_place = |reason: &Reason<'_>| {
            let place = reason.place;
            if let Some(place) = place
                && let Some(coming) = self.coming(place)
            {
                return to_take_in(place, &coming);
            }
            let is_there = place.is_some_and(|place| place.there);
            if is_there && place.is_some_and(|place| self.is_checked_now(place)) {
                return step("wait");
            }
            let mut next = step(if is_there { "check_place" } else { "plug_in" });
            next["place"] = place.map(|place| place.id.clone()).into();
            next
        };
        // Plugging it in is all that the owner can do for that.
        let to_renew = |place: &KnownPlace| {
            let key = place.key.as_ref();
            let code = key.and_then(|key| key.code.as_deref());
            let mut next = step(match code {
                _ if reason_of_key(place) == "newer_key" => "newer_key",
                _ if !place.there => "plug_in",
                Some(_) => "renew_failed",
                None => return step("wait"),
            });
            next["place"] = place.id.clone().into();
            if let Some(code) = code.filter(|_| next["do"] == "renew_failed") {
                next["code"] = code_of(code).into();
            }
            next
        };
        let is_lost = reason.is_some_and(|reason| reason.code == "lost_drive");
        if is_lost && self.places.is_empty() {
            return step("add_drive");
        }
        if let Some(item) = reason.and_then(|reason| reason.bundle) {
            let what = match item.lost {
                Some(Again::Here) => Some("remove_lost"),
                Some(Again::NotYet) => Some("bring_in_again"),
                Some(Again::OnItsWay) | None => None,
            };
            if let Some(what) = what {
                let mut next = step(what);
                next["bundle"] = item.id.clone().into();
                if let (Some(Again::NotYet), Some(source)) = (item.lost, &item.source) {
                    next["source"] = source.clone().into();
                }
                return next;
            }
        }
        match reason {
            Some(reason) if reason.is_first => {
                return match reason.code {
                    "nowhere" => reason
                        .bundle
                        .and_then(Item::step)
                        .unwrap_or_else(|| step("wait")),
                    "place_locked" | "not_checked" => to_place(reason),
                    "earlier_key" | "newer_key" => {
                        reason.place.map_or_else(|| step("wait"), to_renew)
                    }
                    "taken_over" => {
                        let mut next = step("taken_over");
                        next["place"] = reason.place.map(|place| place.id.clone()).into();
                        next
                    }
                    "unreadable" => {
                        let mut next = match reason.bundle.and_then(|item| item.damaged) {
                            Some(Again::Here) => step("remove_damaged"),
                            Some(Again::OnItsWay) => {
                                let mut steps = items.iter().filter_map(Item::step);
                                return steps.next().unwrap_or_else(|| step("wait"));
                            }
                            Some(Again::NotYet) | None => step("see_files"),
                        };
                        next["bundle"] = reason.bundle.map(|item| item.id.clone()).into();
                        next["place"] = reason.place.map(|place| place.id.clone()).into();
                        next
                    }
                    _ => step("test_key"),
                };
            }
            _ if !self.key.counts() => return step("test_key"),
            _ => {}
        }
        if let Some(place) = self.behind() {
            return to_renew(place);
        }
        let coming = self.unread().next();
        let coming = coming.map(|(place, coming)| to_take_in(place, &coming));
        if let Some(next) = coming.as_ref().filter(|next| next["do"] != "wait") {
            return next.clone();
        }
        // Nothing can be saved there, and nothing was yet.
        if let Some(place) = self.places.iter().find(|place| place.taken_over) {
            let mut next = step("taken_over");
            next["place"] = place.id.clone().into();
            return next;
        }
        if let Some(next) = items.iter().find_map(Item::step) {
            return next;
        }
        if self.key.state == KeyState::Due {
            let mut next = step("test_key");
            next["by"] = self.key.stops.clone().into();
            return next;
        }
        match reason {
            Some(reason) if reason.code == "not_checked" => to_place(reason),
            Some(_) if !is_lost => step("keep_originals"),
            Some(_) => step("wait"),
            None if items.is_empty() => coming.unwrap_or_else(|| step("bring_in")),
            None => step("wait"),
        }
    }

    fn bar(&self, items: &[Item]) -> Value {
        let parts = self.places.iter().map(|place| {
            let kind = self.owner.kind(place);
            let mut bar = Bar {
                place: place.id.clone(),
                name: self.owner.place_name(place),
                kind: Some(kind),
                there: place.there,
                checked: self.checked(place).map(|at| self.day_of(at)),
                ..Bar::default()
            };
            for item in items {
                let Some(held) = place.holds.get(&item.id) else {
                    continue;
                };
                // Sealed, it takes a little more.
                let unreadable = match is_locked(place, &item.id) {
                    true => item.bytes,
                    false => held.unreadable.min(item.bytes),
                };
                bar.unreadable += unreadable;
                *match self.tone(place, held) {
                    Tone::Fresh => &mut bar.fresh,
                    Tone::Amber => &mut bar.amber,
                    Tone::Red => &mut bar.red,
                } += item.bytes - unreadable;
            }
            let saving = self
                .on_way
                .iter()
                .filter_map(|bundle| bundle.saving.as_ref());
            let here = saving.filter(|saving| saving.place == place.id);
            bar.writing = here.map(|saving| saving.done.bytes).sum();
            json!(bar)
        });
        let of: u64 = items.iter().map(|item| item.bytes).sum();
        json!({"of": of, "parts": parts.collect::<Vec<_>>()})
    }

    /// When the copy there was read back that's the longest ago. None when
    /// there's one that has to be read again before that says anything.
    pub(crate) fn checked(&self, place: &KnownPlace) -> Option<Timestamp> {
        let mut held = place.holds.values();
        if held.clone().any(|held| held.stale) {
            return None;
        }
        held.by_ref().map(|held| &held.checked).min()?.parse().ok()
    }

    fn waiting(&self, items: &[Item]) -> Option<Value> {
        let all: Vec<_> = items
            .iter()
            .filter(|item| item.is_waiting(self.now))
            .collect();
        let first = all
            .iter()
            .find(|item| item.waits.is_some())
            .or(all.first())?;
        let bytes =
            |items: &mut dyn Iterator<Item = &&Item>| items.map(|item| item.bytes).sum::<u64>();
        let is_saved = |item: &&&Item| item.is_full;
        let mut shown = json!({
            "id": first.id, "name": first.name, "why": "on_its_way", "place_has_it": first.is_full,
        });
        if let Some(waits) = &first.waits {
            shown["why"] = waits.why.into();
            if let Some(code) = &waits.code {
                shown["code"] = code.clone().into();
            }
            if let Some(free_up) = waits.free_up {
                shown["free_up"] = free_up.into();
            }
            if let Some(on) = &waits.on {
                shown["on"] = on.clone().into();
            }
        }
        if let Some(added) = first.added {
            shown["since"] = added.to_string().into();
        }
        if let Some(from) = first.counts_from() {
            shown["counts_from"] = self.day_of(from).into();
        }
        Some(json!({
            "count": all.len(),
            "bytes": bytes(&mut all.iter()),
            "needs_you": all.iter().filter(|item| item.waits.is_some()).count(),
            "saved": {
                "count": all.iter().filter(is_saved).count(),
                "bytes": bytes(&mut all.iter().filter(is_saved)),
            },
            "first": shown,
        }))
    }
}

struct Reason<'a> {
    code: &'static str,
    bundle: Option<&'a Item>,
    place: Option<&'a KnownPlace>,
    /// What to do about it comes before anything else.
    is_first: bool,
}

impl Reason<'_> {
    fn shown(&self) -> Value {
        let mut out = json!({"code": self.code});
        if let Some(place) = self.place {
            out["place"] = place.id.clone().into();
        }
        if let Some(bundle) = self.bundle {
            out["bundle"] = bundle.id.clone().into();
            out["name"] = bundle.name.clone().into();
        }
        out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use solstone_core_bundles::{
        Bundle, Checks, Counts, Held, LeftThere, Looks, Nothing, PlaceKey, Rest, Saved, WhichKey,
        Years,
    };
    use solstone_core_journal_config::TimeZone;

    use crate::key::Key;
    use crate::owner::Owner;

    use DriveKind::{External, Internal};

    fn now() -> Timestamp {
        "2027-06-01T12:00:00Z".parse().unwrap()
    }

    fn ago(days: i64) -> String {
        (now() - SignedDuration::from_hours(24 * days)).to_string()
    }

    /// A drive that read everything back this many days ago.
    pub(crate) fn drive(id: &str, kind: DriveKind, days: i64, bundles: &[&str]) -> KnownPlace {
        let held = Held {
            full: true,
            checked: ago(days),
            unreadable: 0,
            stale: false,
        };
        KnownPlace {
            id: id.to_owned(),
            kind,
            added: ago(400),
            seen: ago(days),
            off: false,
            off_at: None,
            lost: None,
            there: true,
            another: false,
            checks: Checks::default(),
            check: None,
            holds: bundles
                .iter()
                .map(|id| ((*id).to_owned(), held.clone()))
                .collect(),
            top: Some(format!("/drives/{id}").into()),
            elsewhere: 0,
            in_use: true,
            left: LeftThere::default(),
            passwords_to_go: Vec::new(),
            key: None,
            taken_over: false,
            needs_key: false,
            coming: None,
            unlisted: BTreeMap::new(),
            reading: None,
            unknown_pieces: 0,
            other_keys: false,
        }
    }

    pub(crate) fn bundle(id: &str, days: i64) -> Saved {
        Saved {
            id: id.to_owned(),
            name: format!("bundle {id}"),
            added: ago(days),
            saved: ago(days),
            files: 10,
            bytes: 100,
            changed: 0,
            not_saved: 0,
            left_out_journal: false,
            as_is: Vec::new(),
            counts: Counts::default(),
            nothing: Nothing::default(),
            years: Years::default(),
            shown: Vec::new(),
            from: Looks::Folder,
            paths: Vec::new(),
            volumes: Vec::new(),
            places: Vec::new(),
            no_list: None,
            has_password: false,
        }
    }

    fn tested() -> Key {
        Key {
            state: KeyState::Tested,
            ..Key::default()
        }
    }

    pub(crate) fn records(bundles: &[&str], places: Vec<KnownPlace>) -> Records {
        Records {
            asks: Vec::new(),
            on_way: Vec::new(),
            saved: bundles.iter().map(|id| bundle(id, 100)).collect(),
            no_record: Vec::new(),
            ended: BTreeMap::new(),
            places,
            lost: Vec::new(),
            unused: Vec::new(),
            outs: Vec::new(),
            owner: Owner::default(),
            key: tested(),
            now: now(),
            twins: Vec::new(),
            quiet: false,
            zone: TimeZone::UTC,
        }
    }

    /// The stars, the reason and the next step.
    fn said(records: &Records) -> (Value, Value, Value) {
        let strip = records.strip();
        let of = |name: &str| strip.get(name).cloned().unwrap_or_default();
        (
            of("stars"),
            of("reason")["code"].clone(),
            of("next")["do"].clone(),
        )
    }

    const ALL: [&str; 3] = ["a", "b", "c"];

    /// The worked examples that only take drives at home.
    #[test]
    fn what_drives_are_worth() {
        for (places, stars, reason) in [
            (vec![drive("p", External, 1, &ALL)], 2, "only_copy"),
            (vec![drive("p", Internal, 1, &ALL)], 1, "only_copy"),
            (vec![drive("p", External, 365, &ALL)], 1, "not_checked"),
            // It's amber, and that only changes the bar.
            (vec![drive("p", External, 364, &ALL)], 2, "only_copy"),
            (vec![drive("p", Internal, 90, &ALL)], 1, "not_checked"),
            (vec![drive("p", External, 1, &ALL[..2])], 0, "nowhere"),
        ] {
            let (said, code, _) = said(&records(&ALL, places));
            assert_eq!((said, code), (stars.into(), reason.into()));
        }
        let two = |one, other| {
            let records = records(&ALL, vec![one, other]);
            records.strip()["stars"].clone()
        };
        assert_eq!(
            two(drive("p", External, 1, &ALL), drive("q", External, 1, &ALL)),
            4
        );
        assert_eq!(
            two(drive("p", External, 1, &ALL), drive("q", Internal, 1, &ALL)),
            3
        );
        // Half on one, half on the other, and nothing else.
        assert_eq!(
            two(
                drive("p", External, 1, &["a", "b"]),
                drive("q", External, 1, &["c"])
            ),
            2
        );
    }

    /// What the owner's key doesn't open is no copy, and isn't shown as one.
    #[test]
    fn a_copy_that_doesnt_open() {
        let mut records = records(&ALL, vec![drive("p", External, 1, &ALL)]);
        records.places[0].checks.no_key = vec!["b".to_owned()];
        assert_eq!(
            said(&records),
            (0.into(), "place_locked".into(), "check_place".into())
        );
        let strip = records.strip();
        let bar = &strip["bar"]["parts"][0];
        assert_eq!(
            (&bar["fresh"], &bar["unreadable"]),
            (&json!(200), &json!(100))
        );
    }

    fn key(is: WhichKey, before: &[&str]) -> Option<PlaceKey> {
        Some(PlaceKey {
            is,
            before: before.iter().map(|at| Some((*at).to_owned())).collect(),
            is_behind: is == WhichKey::Earlier,
            since: None,
            code: None,
        })
    }

    /// Stars say that the recovery key its owner has now brings everything back.
    #[test]
    fn a_drive_that_only_an_earlier_key_opens() {
        let mut records = records(&ALL, vec![drive("p", External, 1, &ALL)]);
        records.places[0].key = key(WhichKey::Earlier, &["2027-01-15T08:00:00Z"]);
        records.places[0].there = false;
        let wants = |records: &Records, code: &str, next: &str| {
            assert_eq!(said(records), (0.into(), code.into(), next.into()));
            records.strip()
        };
        let strip = wants(&records, "earlier_key", "plug_in");
        assert_eq!(
            (&strip["reason"]["place"], &strip["next"]["place"]),
            (&json!("p"), &json!("p"))
        );
        assert!(strip.get("doing").is_none());
        let original = records.original(&records.saved[0]);
        assert_eq!(original, json!({"is": "keep", "why": "earlier_key"}));
        // The test comes first, wherever the drive is.
        records.key.state = KeyState::None;
        wants(&records, "key_untested", "test_key");
        records.places[0].there = true;
        records.key.state = KeyState::Tested;
        let strip = wants(&records, "earlier_key", "wait");
        assert_eq!(strip["doing"], json!({"what": "renew", "place": "p"}));
        records.places[0].key.as_mut().unwrap().code = Some("place_full".to_owned());
        let strip = wants(&records, "earlier_key", "renew_failed");
        assert_eq!(strip["next"]["code"], "place_full");
        assert!(strip.get("doing").is_none());

        let newer = key(WhichKey::Newer, &[]);
        records.places[0].key = newer;
        let strip = wants(&records, "newer_key", "newer_key");
        assert!(strip.get("keep_key").is_none());
        // What's to be saved there never goes on by itself.
        let waiting = Bundle {
            id: "w".to_owned(),
            name: String::new(),
            added: ago(1),
            reading: false,
            rest: Rest::Listed,
            left_out_journal: false,
            as_is: Vec::new(),
            counts: Counts::default(),
            saving: None,
            from: Looks::Folder,
            paths: Vec::new(),
            volumes: Vec::new(),
            replaces: None,
        };
        let why = |records: &Records| records.waits(&waiting).map(|waits| waits.why);
        assert_eq!(why(&records), Some("newer_key"));
        records.places[0].key = key(WhichKey::Earlier, &["2027-01-15T08:00:00Z"]);
        assert_eq!(why(&records), Some("new_key"));

        // Another drive that opens still counts.
        records.places.push(drive("q", Internal, 1, &ALL));
        assert_eq!(said(&records).0, 1);

        // The one of now opens it by now, so it has all its stars. Something for
        // the earlier one is still there, and can't be read.
        records.places.pop();
        let key = records.places[0].key.as_mut().unwrap();
        (key.is_behind, key.code) = (false, Some("place_failing".to_owned()));
        records.key.is_to_be_done_again = true;
        assert_eq!(
            said(&records),
            (2.into(), "only_copy".into(), "keep_originals".into())
        );
        assert!(records.strip().get("doing").is_none());
        let strip = records.strip();
        assert_eq!(strip["keep_key"][0]["places"][0]["opens"], true);
        let key = records.key_of(&records.places[0]).unwrap();
        assert_eq!(
            (&key["is"], &key["code"], &key["opens"]),
            (&json!("earlier"), &json!("place_failing"), &json!(true))
        );
        // Asked to, it's tried again. How long the one of now had been on a
        // screen says nothing about that.
        records.places[0].key.as_mut().unwrap().code = None;
        let strip = records.strip();
        assert_eq!(strip["doing"], json!({"what": "renew", "place": "p"}));
    }

    /// Each has to be kept for as long as something only opens with it, used
    /// or not.
    #[test]
    fn which_earlier_keys_have_to_be_kept() {
        let (first, second) = ("2027-01-15T08:00:00Z", "2027-01-15T17:30:00Z");
        let with = |id: &str, of: Option<PlaceKey>| {
            let mut place = drive(id, External, 1, &["a"]);
            place.key = of;
            place
        };
        let mut all = records(&["a"], vec![with("new", None)]);
        assert!(all.strip().get("keep_key").is_none());
        let mut rest = with("rest", key(WhichKey::Earlier, &[second]));
        rest.key.as_mut().unwrap().is_behind = false;
        all.places.push(rest);
        all.places
            .push(with("behind", key(WhichKey::Earlier, &[second])));
        let mut lost = with("lost", key(WhichKey::Earlier, &[first]));
        lost.lost = Some(ago(3));
        all.lost.push(lost);
        let mut off = with("off", key(WhichKey::Earlier, &[second, first]));
        off.off = true;
        all.unused.push(off);
        let mut empty = with("empty", key(WhichKey::Earlier, &[first]));
        (empty.off, empty.holds) = (true, BTreeMap::new());
        all.unused.push(empty);
        let named = |strip: &Value| {
            let all = strip["keep_key"].as_array().unwrap().iter();
            let all = all.map(|one| {
                let places = one["places"].as_array().unwrap().iter();
                let places = places.map(|place| {
                    let state = place["state"].as_str().unwrap_or("used");
                    format!("{} {state}", place["place"].as_str().unwrap())
                });
                let places = places.collect::<Vec<_>>();
                (one["before"].as_str().unwrap().to_owned(), places)
            });
            all.collect::<Vec<_>>()
        };
        let wants = |before: &str, places: &[&str]| {
            let places = places.iter().map(|place| (*place).to_owned());
            (before.to_owned(), places.collect::<Vec<_>>())
        };
        // Also where the one of now opens everything that there's a key for.
        let strip = all.strip();
        let opens = |at: usize| strip["keep_key"][0]["places"][at].get("opens");
        assert_eq!((opens(0), opens(1)), (Some(&json!(true)), None));
        let of_first = wants(first, &["lost lost", "off off"]);
        let of_second = wants(second, &["rest used", "behind used", "off off"]);
        assert_eq!(named(&strip), [of_second, of_first]);
        // Nothing is turned on, and the drives still lie in a drawer.
        all.places.clear();
        all.lost.clear();
        let strip = all.strip();
        assert_eq!(strip["archive"], "can_turn_on");
        assert_eq!(
            named(&strip),
            [wants(second, &["off off"]), wants(first, &["off off"])]
        );
    }

    /// Whatever comes first in what's said about the archive, and also when
    /// nothing is turned on.
    #[test]
    fn every_drive_with_a_newer_key_is_named() {
        let with = |id: &str, is: WhichKey| {
            let mut place = drive(id, External, 1, &["a"]);
            (place.key, place.there) = (key(is, &[]), is != WhichKey::Newer);
            place
        };
        let mut all = records(&["a"], vec![with("behind", WhichKey::Earlier)]);
        assert!(all.strip().get("newer_key").is_none());
        all.places.push(with("used", WhichKey::Newer));
        let mut lost = with("lost", WhichKey::Newer);
        lost.lost = Some(ago(3));
        all.lost.push(lost);
        let mut off = with("off", WhichKey::Newer);
        off.off = true;
        all.unused.push(off);
        all.key.state = KeyState::None;
        let strip = all.strip();
        assert_eq!(strip["reason"]["code"], "key_untested");
        let name = |id: &str| {
            let mut places = all.places.iter().chain(&all.lost).chain(&all.unused);
            all.owner
                .place_name(places.find(|place| place.id == id).unwrap())
        };
        let wants = json!([
            {"place": "used", "name": name("used"), "there": false},
            {"place": "lost", "name": name("lost"), "there": false, "state": "lost"},
            {"place": "off", "name": name("off"), "there": false, "state": "off"},
        ]);
        assert_eq!(strip["newer_key"], wants);

        all.places.clear();
        all.lost.clear();
        let strip = all.strip();
        assert_eq!(strip["archive"], "can_turn_on");
        assert_eq!(strip["newer_key"], json!([wants[2]]));
    }

    #[test]
    fn nothing_counts_without_a_key_that_was_tested() {
        let on = || records(&ALL, vec![drive("p", External, 1, &ALL)]);
        for (state, stars, code, next) in [
            (KeyState::Untested, 0, "key_untested", "test_key"),
            (KeyState::Overdue, 0, "key_overdue", "test_key"),
            // The stars stay, and the check is what's next.
            (KeyState::Due, 2, "only_copy", "test_key"),
            (KeyState::Tested, 2, "only_copy", "keep_originals"),
        ] {
            let mut records = on();
            records.key.state = state;
            records.key.stops = Some("2027-08-30".to_owned());
            assert_eq!(said(&records), (stars.into(), code.into(), next.into()));
            let by = &records.strip()["next"]["by"];
            assert_eq!(by.is_string(), state == KeyState::Due);
        }
    }

    /// What's new doesn't pull the stars down for two weeks, and then it does.
    #[test]
    fn two_weeks_on_a_line_of_its_own() {
        let mut records = records(&ALL, vec![drive("p", External, 1, &ALL)]);
        records.saved.push(bundle("new", 13));
        let strip = records.strip();
        assert_eq!(
            (&strip["stars"], &strip["waiting"]["count"]),
            (&json!(2), &json!(1))
        );
        assert_eq!(strip["waiting"]["first"]["counts_from"], "2027-06-02");
        assert_eq!(strip["bar"]["of"], 400);
        records.saved[3].added = ago(14);
        let strip = records.strip();
        assert_eq!(strip["stars"], 0);
        assert_eq!(
            strip["reason"],
            json!({"code": "nowhere", "bundle": "new", "name": "bundle new"})
        );
        assert_eq!(strip["lowest"]["id"], "new");
        // It isn't all on a drive, so it's still waiting too.
        assert_eq!(strip["waiting"]["count"], 1);
    }

    #[test]
    fn only_new_things_have_no_stars_yet() {
        let mut records = records(&[], vec![drive("p", External, 1, &["new"])]);
        assert_eq!(
            said(&records),
            (Value::Null, Value::Null, "bring_in".into())
        );
        records.saved.push(bundle("new", 1));
        assert_eq!(said(&records), (Value::Null, Value::Null, "wait".into()));
        assert_eq!(
            records.strip()["waiting"]["saved"],
            json!({"count": 1, "bytes": 100})
        );
        records.key.state = KeyState::Untested;
        assert_eq!(
            said(&records),
            (Value::Null, Value::Null, "test_key".into())
        );
    }

    #[test]
    fn what_could_not_be_read_back() {
        let mut short = drive("p", External, 1, &ALL);
        let held = short.holds.get_mut("b").unwrap();
        (held.full, held.unreadable) = (false, 30);
        let records_now = records(&ALL, vec![short]);
        let strip = records_now.strip();
        let reason = json!({"code": "unreadable", "place": "p", "bundle": "b", "name": "bundle b"});
        assert_eq!((&strip["stars"], &strip["reason"]), (&json!(0), &reason));
        assert_eq!(
            strip["next"],
            json!({"do": "see_files", "bundle": "b", "place": "p"})
        );
        let part = &strip["bar"]["parts"][0];
        assert_eq!(
            (&part["fresh"], &part["unreadable"]),
            (&json!(270), &json!(30))
        );

        let mut locked = drive("p", External, 1, &ALL);
        locked.checks.no_key = ALL.map(str::to_owned).to_vec();
        locked.there = false;
        let locked = records(&ALL, vec![locked]);
        assert_eq!(
            said(&locked),
            (0.into(), "place_locked".into(), "plug_in".into())
        );
    }

    /// From then on, it's about the next one that nobody has done anything about.
    #[test]
    fn what_was_damaged_and_brought_in_again() {
        let mut short = drive("p", External, 1, &ALL);
        for id in ["a", "b"] {
            let held = short.holds.get_mut(id).unwrap();
            (held.full, held.unreadable) = (false, 30);
        }
        let mut all = records(&ALL, vec![short]);
        assert!(all.is_damaged("a") && !all.is_damaged("c"));
        // With a whole one somewhere else, nobody has to bring it in again.
        all.places.push(drive("q", External, 1, &["a"]));
        assert!(!all.is_damaged("a") && all.is_damaged("b"));
        all.places.pop();
        let next = |all: &Records| {
            let strip = all.strip();
            assert_eq!(
                (&strip["stars"], &strip["reason"]["code"]),
                (&json!(0), &json!("unreadable"))
            );
            strip["next"].clone()
        };
        let see = |id: &str| json!({"do": "see_files", "bundle": id, "place": "p"});
        let remove = |id: &str| json!({"do": "remove_damaged", "bundle": id, "place": "p"});
        assert_eq!(next(&all), see("a"));
        for id in ["a", "b"] {
            let (new, mut own) = (format!("new {id}"), crate::owner::OwnBundle::default());
            own.instead_of = vec![id.to_owned()];
            all.owner.bundles.insert(new.clone(), own);
            all.saved.push(bundle(&new, 1));
            assert_eq!(
                next(&all),
                if id == "a" {
                    see("b")
                } else {
                    json!({"do": "wait"})
                }
            );
        }
        let whole = all.places[0].holds["c"].clone();
        all.places[0]
            .holds
            .insert("new b".to_owned(), whole.clone());
        assert_eq!(next(&all), remove("b"));
        // The new one can be damaged too, and then it's no help.
        let hurt = all.places[0].holds.get_mut("new b").unwrap();
        (hurt.full, hurt.unreadable) = (false, 30);
        assert_eq!(next(&all), see("b"));
        all.places[0].holds.insert("new a".to_owned(), whole);
        assert_eq!(next(&all), remove("a"));
        all.asks.push(solstone_core_bundles::Ask::Remove {
            bundle: "a".to_owned(),
            item: "i".to_owned(),
            from: Value::Null,
        });
        assert_eq!(next(&all), see("b"));
    }

    /// It couldn't be read because the journal's key or record of it is damaged.
    /// The pieces can be fine, so nobody is told to bring it in again.
    #[test]
    fn what_nobody_could_read_isnt_damaged() {
        let mut all = records(&ALL, vec![drive("p", External, 1, &ALL)]);
        let held = all.places[0].holds.get_mut("a").unwrap();
        held.full = false;
        assert!(!all.is_to_come_again("a"));
        all.places[0].holds.get_mut("a").unwrap().unreadable = 30;
        assert!(all.is_to_come_again("a"));
        all.no_record.push(all.saved.remove(0).id);
        assert!(!all.is_to_come_again("a"));
    }

    /// Names of damaged files aren't files, and one whole file is one.
    #[test]
    fn what_has_no_file_comes_again() {
        let mut all = records(&ALL, vec![drive("p", External, 1, &ALL)]);
        let of = all.saved.iter_mut().find(|saved| saved.id == "a").unwrap();
        (of.files, of.not_saved, of.counts.entries) = (0, 1, 1);
        assert!(!all.is_to_come_again("a"));
        let of = all.saved.iter_mut().find(|saved| saved.id == "a").unwrap();
        of.no_list = Some(solstone_core_bundles::NoList { broken_pieces: 0 });
        assert!(!of.is_only_a_name());
        assert!(all.is_to_come_again("a"));
        let of = all.saved.iter_mut().find(|saved| saved.id == "a").unwrap();
        of.files = 1;
        assert!(!all.is_to_come_again("a"));
    }

    /// It's as damaged on its first day, and nobody has to wait two weeks to
    /// hear it. The stars stay with the others until then.
    #[test]
    fn a_new_one_that_could_not_be_read_back() {
        let mut short = drive("p", External, 1, &["a", "b", "c", "new"]);
        let held = short.holds.get_mut("new").unwrap();
        (held.full, held.unreadable) = (false, 30);
        for others in [&ALL[..], &[]] {
            let mut records = records(others, vec![short.clone()]);
            records.saved.push(bundle("new", 1));
            let strip = records.strip();
            let stars = (!others.is_empty()).then_some(2);
            assert_eq!(strip.get("stars"), stars.map(Value::from).as_ref());
            assert_eq!(
                strip["reason"],
                json!({"code": "unreadable", "place": "p", "bundle": "new", "name": "bundle new"})
            );
            assert_eq!(
                strip["next"],
                json!({"do": "see_files", "bundle": "new", "place": "p"})
            );
            assert!(strip.get("waiting").is_none(), "{strip}");

            // And when nobody knows what's there.
            let held = records.places[0].holds.get_mut("new").unwrap();
            held.stale = true;
            let (_, code, next) = said(&records);
            assert_eq!((code, next), ("not_checked".into(), "check_place".into()));
        }
        // What has no stars at all comes first.
        let mut records = records(&["a", "d"], vec![short]);
        records.saved.push(bundle("new", 1));
        assert_eq!(records.strip()["reason"]["bundle"], "d");
    }

    #[test]
    fn a_drive_nobody_has_seen_for_a_year() {
        let mut place = drive("p", External, 400, &ALL);
        place.there = false;
        let strip = records(&ALL, vec![place]).strip();
        assert_eq!(
            strip["reason"],
            json!({"code": "not_checked", "place": "p"})
        );
        assert_eq!(strip["next"], json!({"do": "plug_in", "place": "p"}));
        let part = &strip["bar"]["parts"][0];
        assert_eq!((&part["red"], &part["fresh"]), (&json!(300), &json!(0)));
        assert!(strip.get("lowest").is_none() && strip.get("waiting").is_none());
    }

    /// What was only on a lost drive comes before everything else, however new
    /// it is, and the key can wait.
    #[test]
    fn a_drive_that_is_lost() {
        let gone = || KnownPlace {
            lost: Some(ago(1)),
            ..drive("p", External, 1, &ALL)
        };
        let mut all = records(&ALL, Vec::new());
        all.saved[1].bytes = 900;
        all.saved[2].added = ago(1);
        all.lost = vec![gone()];
        all.key.state = KeyState::Untested;
        let strip = all.strip();
        assert_eq!(
            (&strip["archive"], &strip["stars"]),
            (&json!("on"), &json!(0))
        );
        let reason = json!({
            "code": "lost_drive", "place": "p", "bundle": "b", "name": "bundle b",
            "count": 3, "bytes": 1100, "place_name": "p",
        });
        assert_eq!(strip["reason"], reason);
        assert_eq!(strip["next"], json!({"do": "add_drive"}));
        assert!(strip.get("waiting").is_none());
        assert_eq!(strip["bar"], json!({"of": 1100, "parts": []}));
        // With a second one it's named only when it had all of them.
        for (held, place, name) in [("a", "p", Some("p")), ("b", "q", None)] {
            all.lost.push(KnownPlace {
                lost: Some(ago(1)),
                ..drive("q", External, 1, &[held])
            });
            let reason = all.strip()["reason"].take();
            assert_eq!(reason["place"], place);
            let named = reason.get("place_name").and_then(Value::as_str);
            assert_eq!(named, name, "{reason}");
            all.lost.pop();
        }

        // One drive later, the largest comes first.
        all.places = vec![drive("q", External, 1, &["new"])];
        assert_eq!(
            all.strip()["next"],
            json!({"do": "bring_in_again", "bundle": "b"})
        );
        let instead = crate::owner::OwnBundle {
            instead_of: vec!["b".to_owned()],
            ..Default::default()
        };
        all.owner.bundles.insert("new".to_owned(), instead);
        // That isn't anywhere yet, so it doesn't count.
        assert_eq!(all.strip()["next"]["bundle"], "b");
        all.saved.push(bundle("new", 1));
        let strip = all.strip();
        assert_eq!(strip["next"], json!({"do": "remove_lost", "bundle": "b"}));
        // On its way, it's the next one's turn.
        all.places[0].holds.clear();
        let strip = all.strip();
        assert_eq!(
            strip["next"],
            json!({"do": "bring_in_again", "bundle": "a"})
        );
        assert_eq!(strip["reason"]["bundle"], "a");
        for id in ["a", "c"] {
            let (new, mut own) = (format!("new {id}"), crate::owner::OwnBundle::default());
            own.instead_of = vec![id.to_owned()];
            all.owner.bundles.insert(new.clone(), own);
            all.saved.push(bundle(&new, 1));
        }
        assert_eq!(all.strip()["next"], json!({"do": "test_key"}));
        all.key.state = KeyState::Tested;
        assert_eq!(all.strip()["next"], json!({"do": "wait"}));
        // None of them is asked about once it's to go.
        for id in ALL {
            all.asks.push(solstone_core_bundles::Ask::Remove {
                bundle: id.to_owned(),
                item: "i".to_owned(),
                from: Value::Null,
            });
        }
        assert!(all.strip()["reason"]["code"] != "lost_drive");
    }

    /// The page says which drive still has everything, and since when nobody
    /// uses it.
    #[test]
    fn what_was_on_before_it_was_turned_off() {
        let mut all = records(&["a", "b", "c"], Vec::new());
        assert!(all.strip().get("was").is_none());
        let off = |id: &str, days: i64, bundles: &[&str]| {
            let mut place = drive(id, External, 20, bundles);
            (place.off, place.off_at) = (true, Some(ago(days)));
            place
        };
        // Some of `b` is damaged there, so it isn't one of those.
        let mut last = off("last", 3, &["a", "b"]);
        last.holds.get_mut("b").unwrap().full = false;
        let mut lost = off("lost", 1, &["a", "b", "c"]);
        lost.lost = Some(ago(2));
        all.unused = vec![off("first", 9, &["a", "b", "c"]), last, lost];
        let strip = all.strip();
        assert_eq!(strip["archive"], "can_turn_on");
        let since = all.day(&ago(3));
        assert_eq!(
            strip["was"],
            json!({"place": "last", "name": "last", "bundles": 1, "bytes": 100, "since": since})
        );
        // Turning it on again brings nothing when it has a newer key.
        all.unused[1].key = key(WhichKey::Newer, &[]);
        assert_eq!(
            all.strip()["was"]["key"],
            json!({"is": "newer", "waits_for": null})
        );
        // With one in use it's only an old drive.
        all.places = vec![drive("p", External, 1, &["a"])];
        assert!(all.strip().get("was").is_none());
    }

    /// Nobody thinks of a drive in a drawer before the recovery key is changed,
    /// and after that only the one before opens it.
    #[test]
    fn what_else_the_recovery_key_opens() {
        let mut all = records(&["a"], vec![drive("p", External, 1, &["a"])]);
        assert!(all.strip().get("unused").is_none());
        let off = |id: &str, of: Option<PlaceKey>| {
            let mut place = drive(id, External, 20, &["a"]);
            (place.off, place.there, place.key) = (true, false, of);
            place
        };
        let mut lost = drive("lost", External, 20, &["a"]);
        (lost.lost, lost.there) = (Some(ago(3)), false);
        all.lost = vec![lost];
        let mut empty = off("empty", None);
        empty.holds.clear();
        let before = key(WhichKey::Earlier, &["2027-01-15T08:00:00Z"]);
        all.unused = vec![off("same", None), off("before", before), empty];
        let wants = json!([
            {"place": "lost", "name": "lost", "there": false, "state": "lost", "opens": true},
            {"place": "same", "name": "same", "there": false, "state": "off", "opens": true},
            {"place": "before", "name": "before", "there": false, "state": "off"},
        ]);
        assert_eq!(all.strip()["unused"], wants);
        // There's no recovery key here, so it opens nothing.
        let state = std::mem::take(&mut all.key.state);
        let opens = |one: &Value| one.get("opens").is_some();
        assert!(!all.strip()["unused"].as_array().unwrap().iter().any(opens));
        all.key.state = state;
        // With nothing on it's the same.
        all.places.clear();
        all.lost.clear();
        let strip = all.strip();
        assert_eq!(strip["archive"], "can_turn_on");
        assert_eq!(strip["unused"], json!([wants[1], wants[2]]));
    }

    /// With nothing on it, all that's missing is another one.
    #[test]
    fn an_empty_drive_that_is_lost() {
        let mut all = records(&[], Vec::new());
        all.lost = vec![drive("p", External, 1, &[])];
        let strip = all.strip();
        let reason = json!({
            "code": "lost_drive", "place": "p", "count": 0, "bytes": 0, "place_name": "p",
        });
        assert_eq!(
            (&strip["reason"], &strip["next"]),
            (&reason, &json!({"do": "add_drive"}))
        );
        assert!(strip.get("stars").is_none());
    }

    /// Found again, nothing on it counts until it was read once more.
    #[test]
    fn a_drive_that_is_found_again() {
        let mut place = drive("p", External, 1, &ALL);
        for held in place.holds.values_mut() {
            held.stale = true;
        }
        let mut all = records(&ALL, vec![place]);
        assert_eq!(
            said(&all),
            (0.into(), "not_checked".into(), "check_place".into())
        );
        assert_eq!(all.strip()["bar"]["parts"][0]["red"], 300);
        all.places[0].checks.wanted = true;
        assert_eq!(said(&all).2, "wait");
        all.places[0].there = false;
        assert_eq!(said(&all).2, "plug_in");
        for held in all.places[0].holds.values_mut() {
            held.stale = false;
        }
        assert_eq!(said(&all).0, 2);
    }

    /// The same records say the same thing, whatever order they're in.
    #[test]
    fn a_damaged_record_still_counts() {
        let mut records = records(&ALL, vec![drive("p", External, 1, &ALL)]);
        records.no_record.push(records.saved.remove(1).id);
        assert_eq!(said(&records).0, 2);
        records.places[0].holds.remove("b");
        let strip = records.strip();
        assert_eq!(
            (&strip["stars"], &strip["reason"]["bundle"]),
            (&json!(0), &json!("b"))
        );
    }
}
