// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The drives that bundles are saved to, and checking them.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::response::Response;
use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_bundles::{Ask, DriveKind, KnownPlace, WhichKey, ages};

use crate::Archive;
use crate::answer::{Answer, Named, No, act, body, code_of, done, read};
use crate::bundles::{Records, whole};
use crate::key::KeyState;
use crate::setup::DRIVE;

pub(crate) async fn all(State(archive): State<Arc<Archive>>) -> Response {
    read(archive, |archive| {
        let records = Records::of(archive)?;
        let places = records.places.iter().chain(&records.lost);
        let places = places.map(|place| records.place(archive, place));
        Ok(json!({"places": places.collect::<Vec<_>>()}))
    })
    .await
}

pub(crate) async fn one(State(archive): State<Arc<Archive>>, Named(id): Named<String>) -> Response {
    read(archive, move |archive| {
        let records = Records::of(archive)?;
        let place = records.place_called(&id)?;
        let mut out = records.place(archive, place);
        out["found"] = records.found(archive, place)?;
        Ok(out)
    })
    .await
}

impl Records {
    /// One that's lost has a name and a record too.
    pub(crate) fn place_called(&self, id: &str) -> Answer<&KnownPlace> {
        let mut places = self.places.iter().chain(&self.lost);
        let place = places.find(|place| place.id == id);
        place.ok_or_else(|| No::missing("no_such_place"))
    }

    fn place(&self, archive: &Arc<Archive>, place: &KnownPlace) -> Value {
        let kind = self.owner.kind(place);
        let is_whole = |id: &&String| whole(place, id).is_some();
        let full = place.holds.keys().filter(is_whole).count();
        let saved = self.saved.iter().filter(|saved| !self.is_lost(&saved.id));
        let no_record = self.no_record.iter().filter(|id| !self.is_lost(id));
        let of = saved.count() + no_record.count();
        let mut out = json!({
            "id": place.id,
            "name": self.owner.place_name(place),
            "kind": kind,
            "there": place.there,
            "added": self.day(&place.added),
            "seen": place.seen,
            "holds": full,
            "lacks": of.saturating_sub(full),
            "still_there": place.left,
            "elsewhere": place.elsewhere,
        });
        if let Some(key) = self.key_of(place) {
            out["key"] = key;
        }
        if let Some(lost) = &place.lost {
            // Nothing more is asked of it, and how old its copies are doesn't
            // matter.
            (out["state"], out["since"]) = ("lost".into(), lost.clone().into());
            return out;
        }
        if place.another {
            out["why"] = "another".into();
        }
        if let Some(top) = place.top.clone().filter(|_| place.there) {
            let disks = Arc::clone(&archive.tools.disks);
            let on = top.clone();
            let ask = move || Some((disks.size(&on).ok()?, disks.free(&on).ok()?));
            match archive.lines.ask(&top, DRIVE, ask) {
                None => out["quiet"] = true.into(),
                Some(None) => {}
                Some(Some((size, free))) => {
                    (out["size"], out["free"]) = (size.into(), free.into());
                }
            }
        }
        if let Some(checked) = self.checked(place) {
            let (amber, red) = ages(kind);
            let after = |days: i32| {
                let at = checked.checked_add(SignedDuration::from_hours(24 * i64::from(days)));
                at.ok().map(|at| self.day_of(at))
            };
            out["checked"] = self.day_of(checked).into();
            out["amber"] = after(amber).into();
            out["red"] = after(red).into();
        }
        if let Some(check) = self.check(place) {
            out["check"] = check;
        }
        let ended = self.ended.get(&place.id);
        let ended = ended.and_then(|ended| Some((&ended.ask, ended.code.as_ref()?, &ended.at)));
        if let Some((ask, code, at)) = ended {
            out["last"] = json!({"ask": ask, "code": code_of(code), "at": at});
        } else if let (Some(code), Some(at)) = (&place.checks.code, &place.checks.ended) {
            out["last"] = json!({"ask": "check", "code": code_of(code), "at": at});
        }
        out
    }

    /// Which recovery keys open it. None when it's only the one of now.
    pub(crate) fn key_of(&self, place: &KnownPlace) -> Option<Value> {
        let key = place.key.as_ref()?;
        let mut out = json!({"is": key.is, "waits_for": self.key_waits_for(place)});
        if let Some(Some(before)) = key.before.first() {
            out["before"] = before.clone().into();
        }
        if let Some(since) = &key.since {
            out["since"] = since.clone().into();
        }
        if key.is == WhichKey::Both && key.passwords {
            out["passwords"] = true.into();
        }
        // Then the one of now may not open everything, and may never do. Where
        // something went wrong too, that comes first while it can be tried again.
        let stays = key.is == WhichKey::Both && key.may_be_last;
        if let Some(code) = key.code.as_ref().filter(|_| place.there || !stays) {
            out["code"] = code_of(code).into();
        } else if stays {
            out["code"] = "old_key_stays".into();
        }
        if self.is_ending(place) {
            out["ending"] = true.into();
        }
        Some(out)
    }

    /// The owner wants no earlier recovery key to open it.
    fn is_ending(&self, place: &KnownPlace) -> bool {
        let is_it = |ask: &Ask| matches!(ask, Ask::NoEarlierKey { place: of } if *of == place.id);
        place.key.as_ref().is_some_and(|key| key.is_ending) || self.asks.iter().any(is_it)
    }

    /// What has to happen before the recovery key of now is the only one that
    /// opens it. None when that's being done, or when nothing here can do it.
    fn key_waits_for(&self, place: &KnownPlace) -> Option<&'static str> {
        let is = place.key.as_ref()?.is;
        let test = match self.key.state {
            KeyState::None | KeyState::Untested => true,
            // It was typed right off a screen, so the one before stays for now.
            _ => is == WhichKey::Both && self.key.is_to_be_done_again && !self.is_ending(place),
        };
        match is {
            WhichKey::Newer => None,
            _ if place.off || place.lost.is_some() => Some("off"),
            _ if test => Some("test"),
            _ if !place.there => Some("drive"),
            _ => None,
        }
    }

    /// The one that's moved on to the recovery key of now at the moment.
    pub(crate) fn is_renewed(&self) -> Option<&KnownPlace> {
        let is_it = |place: &&KnownPlace| {
            let key = place.key.as_ref();
            let can_be = key
                .is_some_and(|key| key.is != WhichKey::Newer && key.code.is_none() && !key.is_all);
            can_be && self.key_waits_for(place).is_none()
        };
        self.places.iter().find(is_it)
    }

    /// The earlier recovery keys that the owner has to keep, by when each was
    /// replaced, the last one first, and what for. Also for drives that are
    /// lost or aren't used any more.
    pub(crate) fn keys_to_keep(&self) -> Vec<Value> {
        let mut all: BTreeMap<Reverse<Option<&str>>, Vec<Value>> = BTreeMap::new();
        for place in self.places.iter().chain(&self.lost).chain(&self.unused) {
            let has_any = !place.holds.is_empty() || place.elsewhere > 0;
            let Some(key) = place.key.as_ref().filter(|_| has_any) else {
                continue;
            };
            // The one of now opens it too, and the owner has that, or wants no
            // other. What's damaged may still be all that's left of a key.
            let has_now = match self.key.state {
                KeyState::None | KeyState::Untested => false,
                _ => !self.key.is_to_be_done_again,
            };
            let is_enough = key.is == WhichKey::Both && !key.may_be_last;
            if is_enough && (has_now || self.is_ending(place)) {
                continue;
            }
            for before in &key.before {
                let shown = self.named_with_state(place);
                all.entry(Reverse(before.as_deref()))
                    .or_default()
                    .push(shown);
            }
        }
        let all = all.into_iter();
        all.map(|(Reverse(before), places)| json!({"before": before, "places": places}))
            .collect()
    }

    /// The drives that have a newer recovery key than this journal, used or not.
    /// The one of now opens nothing there.
    pub(crate) fn with_a_newer_key(&self) -> Vec<Value> {
        let all = self.places.iter().chain(&self.lost).chain(&self.unused);
        let newer = all.filter(|place| place.has_newer_key());
        newer.map(|place| self.named_with_state(place)).collect()
    }

    fn named_with_state(&self, place: &KnownPlace) -> Value {
        let mut shown = self.named_place(place);
        if place.lost.is_some() {
            shown["state"] = "lost".into();
        } else if place.off {
            shown["state"] = "off".into();
        }
        shown
    }

    /// Whether it's being read again, or is about to be.
    pub(crate) fn is_checked_now(&self, place: &KnownPlace) -> bool {
        let asked = self.asks.iter().rev().find_map(|ask| match ask {
            Ask::Check { place: of } if *of == place.id => Some(true),
            Ask::StopCheck { place: of } if *of == place.id => Some(false),
            _ => None,
        });
        asked.unwrap_or(place.checks.wanted)
    }

    /// The check that's going on or is about to, or was cut off.
    fn check(&self, place: &KnownPlace) -> Option<Value> {
        let state = match self.is_checked_now(place) {
            true => "running",
            false if place.check.is_some() => "cut_off",
            false => return None,
        };
        let mut out = json!({"state": state});
        if let Some(far) = place.check {
            (out["done"], out["of"]) = (far.done.into(), far.of.into());
        }
        Some(out)
    }

    /// What was found out about what's on it.
    fn found(&self, archive: &Archive, place: &KnownPlace) -> Answer<Value> {
        let workspace = archive.workspace();
        let mut unreadable = Vec::new();
        for (bundle, held) in &place.holds {
            if !held.full && !held.stale {
                // Of a damaged record, nobody can say which files.
                let files = workspace.unreadable_files(bundle, &place.id).ok();
                let mut of = json!({"bundle": bundle});
                if let Some(files) = files {
                    of["files"] = files.len().into();
                }
                unreadable.push(of);
            }
        }
        let checks = &place.checks;
        let mut out = json!({
            "unreadable": unreadable, "no_key": checks.no_key,
            "no_record": checks.no_record, "unknown": checks.unknown,
        });
        if let Some(whole) = &checks.whole {
            out["at"] = self.day(whole).into();
        }
        let of = |list: &Value| {
            let ids = list.as_array().into_iter().flatten();
            let id = |one: &Value| one.as_str().or(one["bundle"].as_str()).map(str::to_owned);
            ids.filter_map(id).collect::<Vec<_>>()
        };
        let all = ["unreadable", "no_key", "no_record"].map(|list| of(&out[list]));
        let names = all.into_iter().flatten().filter_map(|id| {
            let saved = self.saved.iter().find(|saved| saved.id == id);
            let name = saved.map_or("", |saved| saved.name.as_str());
            let name = self.owner.bundle_name(&id, name);
            (!name.is_empty()).then(|| (id, name.into()))
        });
        let names: serde_json::Map<_, _> = names.collect();
        if !names.is_empty() {
            out["names"] = names.into();
        }
        Ok(out)
    }
}

/// Writes down something about one place.
async fn about(
    archive: Arc<Archive>,
    id: String,
    what: impl FnOnce(&Arc<Archive>, &KnownPlace) -> Answer<()> + Send + 'static,
) -> Response {
    act(archive, move |archive| {
        let records = Records::of(archive)?;
        what(archive, records.place_called(&id)?)?;
        Ok(done())
    })
    .await
}

/// Nothing is done with one that's lost.
fn used(place: &KnownPlace) -> Answer<&str> {
    match place.lost {
        Some(_) => Err(No::now("place_lost")),
        None => Ok(&place.id),
    }
}

/// The owner says that it's lost or dead. Said twice, it's the same.
pub(crate) async fn lost(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    act(archive, move |archive| {
        // Also one that's turned off. It would be in the way of another.
        let workspace = archive.workspace();
        let known = workspace.known_places()?;
        let place = known.iter().find(|place| place.id == id);
        let place = place.ok_or_else(|| No::missing("no_such_place"))?;
        let is_asked = |ask: &Ask| matches!(ask, Ask::Lost { place, .. } if *place == id);
        let asks = workspace.asks()?;
        if place.lost.is_none() && !asks.iter().any(|asked| is_asked(&asked.ask)) {
            // What went wrong before that is over.
            workspace.seen(&id)?;
            archive.wants(&Ask::Lost {
                place: id.clone(),
                at: Timestamp::now().to_string(),
            })?;
        }
        Ok(done())
    })
    .await
}

pub(crate) async fn check(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, id, |archive, place| {
        let id = used(place)?;
        // What went wrong before that is over.
        archive.workspace().seen(id)?;
        archive.wants(&Ask::Check {
            place: id.to_owned(),
        })
    })
    .await
}

pub(crate) async fn stop(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, id, |archive, place| {
        archive.wants(&Ask::StopCheck {
            place: used(place)?.to_owned(),
        })
    })
    .await
}

/// The owner did something about why it couldn't be moved on to the recovery
/// key of now. When nothing went wrong there's nothing to do.
pub(crate) async fn try_again(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, id, |archive, place| {
        let id = used(place)?;
        let has_failed = place.key.as_ref().is_some_and(|key| key.code.is_some());
        match has_failed && !place.off {
            true => archive.wants(&Ask::TryPlaceAgain {
                place: id.to_owned(),
            }),
            false => Ok(()),
        }
    })
    .await
}

/// From now on, or from when it's there again, no earlier recovery key opens
/// it. Nobody gets that before they've typed in the one of now.
pub(crate) async fn no_earlier_key(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    act(archive, move |archive| {
        let records = Records::of(archive)?;
        let place = records.place_called(&id)?;
        let id = used(place)?;
        match place.key.as_ref().map(|key| key.is) {
            None => return Ok(done()),
            Some(WhichKey::Newer) => return Err(No::now("newer_key")),
            Some(_) => {}
        }
        if matches!(records.key.state, KeyState::None | KeyState::Untested) {
            return Err(No::now("key_untested"));
        }
        if !records.is_ending(place) {
            // What went wrong before that is over.
            archive.workspace().seen(id)?;
            archive.wants(&Ask::NoEarlierKey {
                place: id.to_owned(),
            })?;
        }
        Ok(done())
    })
    .await
}

#[derive(Deserialize)]
struct Name {
    name: String,
}

/// The name in a request.
pub(crate) fn said(bytes: &[u8]) -> Answer<String> {
    let said: Name = body(bytes)?;
    crate::owner::name(&said.name)
}

pub(crate) async fn name(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    bytes: Bytes,
) -> Response {
    about(archive, id, move |archive, place| {
        let name = said(&bytes)?;
        archive.owner_says(|owner| {
            owner.places.entry(place.id.clone()).or_default().name = Some(name);
        })
    })
    .await
}

#[derive(Deserialize)]
struct Is {
    kind: DriveKind,
}

pub(crate) async fn kind(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    bytes: Bytes,
) -> Response {
    about(archive, id, move |archive, place| {
        let is: Is = body(&bytes)?;
        let id = used(place)?;
        // The owner only says it when the computer can't. While it's away,
        // something else can be in its place.
        let top = place.top.clone().filter(|_| place.there);
        let told = top.and_then(|top| {
            let (disks, on) = (Arc::clone(&archive.tools.disks), top.clone());
            let line = archive.volume_of(&top);
            archive.lines.ask(&line, DRIVE, move || disks.kind(&on))?
        });
        archive.owner_says(|owner| {
            let kind = told.unwrap_or(is.kind);
            owner.places.entry(id.to_owned()).or_default().kind = Some(kind);
        })
    })
    .await
}
