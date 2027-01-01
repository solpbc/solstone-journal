// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The drives that bundles are saved to, and checking them.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::response::Response;
use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_bundles::{Ask, DriveKind, KnownPlace, ages};

use crate::Archive;
use crate::answer::{Answer, Named, No, act, body, code_of, done, read};
use crate::bundles::{Records, whole};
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
