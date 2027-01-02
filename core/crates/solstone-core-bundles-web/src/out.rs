// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Taking things out again, into a folder that the owner picks.

use std::sync::Arc;
use std::time::Instant;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_bundles::{
    Ask, Behind, Ended, Goal, NoGoal, NotIn, Out, OutAsked, OutRest, OutWait, Saved, TakeOut,
    new_id, usual,
};

use crate::Archive;
use crate::answer::{Answer, Asked, Named, No, act, body, code_of, done, read};
use crate::bring::{LOOK_MOST, absolute, file_name, left};
use crate::bundles::{Page, Records, last, locale, why_closed, with_next};
use crate::setup::Seen;

/// What to take out, and where to.
#[derive(Debug, Deserialize)]
struct Wanted {
    bundle: Option<String>,
    /// By its number in that bundle's list.
    file: Option<u64>,
    #[serde(default)]
    everything: bool,
    /// Everything that was only on this lost drive.
    lost: Option<String>,
    drive: Option<String>,
    path: Option<String>,
}

impl Wanted {
    fn what(&self) -> Answer<TakeOut> {
        let all = (self.bundle.clone(), self.file, &self.lost, self.everything);
        Ok(match all {
            (Some(bundle), Some(file), None, false) => TakeOut::File { bundle, file },
            (Some(bundle), None, None, false) => TakeOut::Bundle { bundle },
            (None, None, Some(place), false) => TakeOut::Lost {
                place: place.clone(),
            },
            (None, None, None, true) => TakeOut::Everything,
            _ => return Err(No::wrong()),
        })
    }
}

/// What it comes to.
struct Ready {
    what: TakeOut,
    name: String,
    bundles: Vec<(String, String)>,
    not_in: Vec<NotIn>,
    files: u64,
    bytes: u64,
    /// What a file is in comes out too, for a moment.
    around: u64,
    /// How many were never saved.
    missing: u64,
    /// How many were lost on a drive that had no whole list of their bundle.
    damaged: u64,
    /// There's such a bundle in it, so nobody knows whether this is all.
    no_list: bool,
    /// A drive to plug in first.
    away: Option<String>,
}

/// Where it goes, and how much fits there.
struct Target {
    goal: Goal,
    room: u64,
    /// A place is on that drive, or one was that's lost. What comes out there
    /// can't be brought in from there.
    on_a_place: bool,
}

impl Archive {
    /// Where things are to go. None when that drive says nothing.
    fn target(self: &Arc<Self>, wanted: &Wanted) -> Answer<Option<Target>> {
        let drive = wanted.drive.as_deref().map(|id| self.drive(id));
        let drive: Option<Seen> = drive.transpose()?;
        let path = match (&wanted.path, &drive) {
            (Some(path), _) => absolute(path)?,
            (None, Some(drive)) => drive.folder.clone(),
            (None, None) => return Err(No::wrong()),
        };
        let until = Instant::now() + LOOK_MOST;
        let Some((folder, line)) = self.really(&path, until) else {
            return Ok(None);
        };
        let on_a_place = self.workspace().place_around(&folder)?.is_some();
        let volume = line.clone();
        let target = self.of_drive(&line, left(until), move |workspace| {
            let goal = workspace.can_go_to(&folder).map_err(|no| {
                No::now(match no {
                    NoGoal::NotThere => "target_not_there",
                    NoGoal::InJournal => "target_in_journal",
                    NoGoal::InArchive => "target_in_archive",
                    NoGoal::CannotWrite => "cannot_write",
                })
            })?;
            let room = workspace.room_for_out(&folder)?;
            let on_a_place = on_a_place || workspace.has_a_lost_place(&volume)?;
            Ok::<_, No>(Target {
                goal,
                room,
                on_a_place,
            })
        });
        let Some(target) = target.transpose()? else {
            return Ok(None);
        };
        if let Some(drive) = drive {
            if target.goal.mount != drive.folder {
                return Err(No::now("drive_gone"));
            }
            drive.still(target.goal.volume.clone())?;
        }
        Ok(Some(target))
    }

    fn ready(&self, records: &Records, what: TakeOut) -> Answer<Ready> {
        let mut ready = Ready {
            name: format!("archive {}", records.day_of(records.now)),
            bundles: Vec::new(),
            not_in: Vec::new(),
            files: 0,
            bytes: 0,
            around: 0,
            missing: 0,
            damaged: 0,
            no_list: false,
            away: None,
            what,
        };
        match &ready.what {
            TakeOut::File { bundle, file } => {
                let saved = records.saved_called(bundle)?;
                let to = self.workspace().to_take_out(&saved.id, Some(*file))?;
                let found = self.workspace().seek(&saved.id, &[*file].into())?;
                let entry = found.get(file).and_then(|found| found.file());
                if entry.is_some_and(|entry| entry.behind_password) && !saved.has_password {
                    return Err(No::now("needs_password"));
                }
                let name = entry.map(|entry| file_name(&entry.path).to_owned());
                ready.name = name.unwrap_or_default();
                (ready.files, ready.bytes) = (to.tally.files, to.tally.bytes);
                ready.around = to.around;
                ready.bundles = vec![(saved.id.clone(), records.called(saved))];
            }
            TakeOut::Bundle { bundle } => {
                let saved = records.saved_called(bundle)?;
                if saved.is_only_a_name() {
                    return Err(No::now("damaged"));
                }
                ready.name = records.called(saved);
                ready.adds(saved, records);
            }
            TakeOut::Lost { place } => {
                let place = records.place_called(place)?.id.clone();
                if !records.lost.iter().any(|lost| lost.id == place) {
                    return Err(No::now("not_lost"));
                }
                let is_there = |id: &str| {
                    let lost = records.lost_with(id);
                    lost.is_some_and(|lost| lost.id == place) && !records.is_going(id)
                };
                let saved = records.saved.iter().filter(|saved| is_there(&saved.id));
                saved.for_each(|saved| ready.adds(saved, records));
                let no_record = records.no_record.iter().filter(|id| is_there(id));
                no_record.for_each(|id| ready.stays(records, id, "", Behind::Damaged));
            }
            TakeOut::Everything => {
                for saved in &records.saved {
                    match records.lost_with(&saved.id) {
                        _ if records.is_going(&saved.id) => {}
                        None => ready.adds(saved, records),
                        Some(_) => {
                            ready.stays(records, &saved.id, &saved.name, Behind::OnlyOnLost);
                        }
                    }
                }
                let no_record = records.no_record.iter().map(|id| (id, "", Behind::Damaged));
                let on_way = records.on_way.iter();
                let on_way = on_way.map(|one| (&one.id, one.name.as_str(), Behind::OnItsWay));
                let queued = records.queued().map(|one| (&one.id, "", Behind::OnItsWay));
                for (id, name, why) in no_record.chain(on_way).chain(queued) {
                    if !records.is_going(id) {
                        ready.stays(records, id, name, why);
                    }
                }
                for place in records.unlisted() {
                    // What they're called is in the list that isn't there.
                    let of_it = |_: &String| NotIn {
                        name: String::new(),
                        why: Behind::NoList,
                        place: Some(records.owner.place_name(place)),
                    };
                    ready.not_in.extend(place.unlisted.keys().map(of_it));
                }
            }
        }
        ready.away = records.away(&ready.bundles);
        Ok(ready)
    }
}

impl Ready {
    /// What has to go from there before it fits.
    fn lacks(&self, target: &Target) -> Option<u64> {
        let needs = self.bytes.saturating_add(self.around);
        needs.checked_sub(target.room).filter(|more| *more > 0)
    }

    fn adds(&mut self, saved: &Saved, records: &Records) {
        if saved.is_only_a_name() {
            return self.stays(records, &saved.id, &saved.name, Behind::Damaged);
        }
        self.files += saved.files;
        self.bytes += saved.bytes;
        match saved.no_list {
            Some(_) => {
                self.damaged += saved.not_saved;
                self.no_list = true;
            }
            None => self.missing += saved.not_saved,
        }
        self.bundles.push((saved.id.clone(), records.called(saved)));
    }

    fn stays(&mut self, records: &Records, id: &str, name: &str, why: Behind) {
        let lost = records.lost_with(id).filter(|_| why == Behind::OnlyOnLost);
        self.not_in.push(NotIn {
            name: records.owner.bundle_name(id, name),
            why,
            place: lost.map(|place| records.owner.place_name(place)),
        });
    }
}

impl Records {
    fn called(&self, saved: &Saved) -> String {
        self.owner.bundle_name(&saved.id, &saved.name)
    }

    /// The drive to plug in, when none of it can be read as it is. That's no
    /// help with one that has a newer recovery key than this journal, or that
    /// another journal uses.
    fn away(&self, bundles: &[(String, String)]) -> Option<String> {
        let places = || self.places.iter().chain(&self.lost);
        let mut holds = bundles
            .iter()
            .flat_map(|(id, _)| places().filter(move |place| place.holds.contains_key(id)))
            .filter(|place| !place.is_out_of_reach());
        let first = holds.next()?;
        let is_away = !first.there && holds.all(|place| !place.there);
        is_away.then(|| first.id.clone())
    }

    /// The same that somebody asked for already, and that isn't over.
    fn under_way(&self, what: &TakeOut, goal: &Goal) -> Option<&str> {
        let is_it = |asked: &&OutAsked| {
            asked.what == *what && asked.to.folder == goal.folder && !self.is_stopped(&asked.id)
        };
        let known = self.outs.iter().filter(|out| !out.is_over());
        let mut all = known.map(|out| &out.asked).chain(self.asked_out());
        all.find(is_it).map(|asked| asked.id.as_str())
    }

    /// What was asked for, and nobody has begun with.
    fn asked_out(&self) -> impl Iterator<Item = &OutAsked> {
        self.asks.iter().filter_map(|ask| match ask {
            Ask::TakeOut(asked) if self.outs.iter().all(|out| out.asked.id != asked.id) => {
                Some(asked)
            }
            _ => None,
        })
    }

    /// The ones that couldn't be begun with, and nobody has seen that yet.
    fn refused_outs(&self) -> impl Iterator<Item = (&OutAsked, &Ended)> {
        let is_asked = |id: &str| self.asked_out().any(|asked| asked.id == id);
        let all = self.ended.values().filter_map(|ended| {
            let asked = ended.out.as_deref()?;
            (ended.ask == "take_out").then_some((asked, ended))
        });
        all.filter(move |(asked, _)| !is_asked(&asked.id))
    }

    fn is_refused(&self, id: &str) -> bool {
        self.refused_outs().any(|(asked, _)| asked.id == id)
    }

    fn is_stopped(&self, id: &str) -> bool {
        let is_it = |ask: &Ask| matches!(ask, Ask::StopOut { id: of } if of == id);
        self.asks.iter().any(is_it)
    }

    /// What one waits for, unless the owner has done something about it.
    fn out_waits(&self, out: &Out) -> Option<Value> {
        let OutRest::Waits(wait) = &out.rest else {
            return None;
        };
        let id = &out.asked.id;
        let is_on = |ask: &Ask| match ask {
            Ask::StopOut { id: of } | Ask::FinishOut { id: of } | Ask::TryOutAgain { id: of } => {
                of == id
            }
            _ => false,
        };
        if self.asks.iter().any(is_on) {
            return None;
        }
        let target = || last(&out.asked.to.mount);
        let mut can = vec!["try_again", "finish"];
        let mut waits = match wait {
            OutWait::PlaceGone { place } => {
                let mut waits = json!({"why": "plug_in_place", "place": place});
                if let Ok(known) = self.place_called(place) {
                    waits["place_name"] = self.owner.place_name(known).into();
                    if let Some(why) = why_closed(known) {
                        // Plugging it in doesn't change that, and nor does
                        // trying again.
                        waits["why"] = why.into();
                        can.retain(|can| *can != "try_again");
                    }
                }
                waits
            }
            OutWait::PlaceLocked => json!({"why": "failed", "code": "place_locked"}),
            OutWait::TargetGone => {
                let mut waits = json!({"why": "plug_in_target", "target": target()});
                if out.is_target_there {
                    waits["there"] = true.into();
                }
                waits
            }
            OutWait::TargetFull { free_up } => {
                json!({"why": "make_room", "target": target(), "free_up": free_up})
            }
            OutWait::NoRoom { free_up } => {
                json!({"why": "make_room", "on": "journal", "free_up": free_up})
            }
            OutWait::Failed { code } => json!({"why": "failed", "code": code_of(code)}),
        };
        waits["can"] = json!(can);
        Some(waits)
    }

    fn out(&self, out: &Out) -> Value {
        let mut shown = asked_for(&out.asked);
        let is_stopped = self.is_stopped(&out.asked.id);
        let waits = self.out_waits(out);
        shown["state"] = match &out.rest {
            OutRest::Done => "done",
            OutRest::Stopped => "stopped",
            _ if is_stopped => "stopping",
            _ if waits.is_some() => "waits",
            _ if out.now || out.done.bytes > 0 => "working",
            _ => "queued",
        }
        .into();
        if let Some(waits) = waits {
            shown["waits"] = waits;
        }
        if self.quiet && out.now {
            shown["quiet"] = true.into();
        }
        shown["done"] = json!({"files": out.done.files, "bytes": out.done.bytes});
        shown["of"] = json!({"files": out.of.files, "bytes": out.of.bytes});
        let missing = out.missing;
        shown["missing"] = json!({
            "files": missing.files, "folders": missing.folders, "links": missing.links,
        });
        shown["renamed"] = out.renamed.into();
        if out.no_list {
            shown["no_list"] = true.into();
        }
        if let Some(name) = &out.called {
            shown["name"] = name.clone().into();
        }
        if let Some(part) = &out.part {
            // That one is still there when it couldn't be removed.
            let name = if out.is_over() { "left" } else { "part" };
            shown[name] = part.clone().into();
        }
        if let Some(ended) = &out.ended {
            shown["ended"] = ended.clone().into();
        }
        let is_back = matches!(out.asked.what, TakeOut::Lost { .. }) && out.rest == OutRest::Done;
        if is_back {
            shown["instead_of"] = json!(self.still_to_come_again(&out.came));
        }
        shown
    }

    /// What it can be brought in for: the ones that came out, are lost, and that
    /// nothing was brought in for since.
    fn still_to_come_again<'a>(&self, came: &'a [String]) -> Vec<&'a str> {
        let all = came.iter().map(String::as_str);
        all.filter(|id| self.is_lost(id) && self.brought_again(id).is_none())
            .collect()
    }

    /// The first one that waits for the owner.
    pub(crate) fn out_for_owner(&self) -> Option<Value> {
        self.outs.iter().find_map(|out| {
            let mut waits = self.out_waits(out)?;
            // What can be done is on its own page.
            waits.as_object_mut()?.remove("can");
            waits["id"] = out.asked.id.clone().into();
            waits["name"] = out.asked.name.clone().into();
            Some(waits)
        })
    }

    fn out_called(&self, id: &str) -> Answer<()> {
        let known = self.outs.iter().map(|out| &out.asked);
        let refused = self.refused_outs().map(|(asked, _)| asked);
        let mut all = known.chain(self.asked_out()).chain(refused);
        match all.any(|asked| asked.id == id) {
            true => Ok(()),
            false => Err(No::missing("no_such_out")),
        }
    }
}

/// What everybody knows of it, also before it begins.
fn asked_for(asked: &OutAsked) -> Value {
    let folder = &asked.to.folder;
    let mut shown = json!({
        "id": asked.id, "name": asked.name, "state": "queued", "since": asked.at,
        "to": {"path": usual(folder).to_string_lossy(), "folder": last(folder)},
        "bundles": asked.bundles.len(), "not_in": not_in(&asked.not_in),
    });
    let what = json!(asked.what);
    for (name, value) in what.as_object().into_iter().flatten() {
        shown[name] = value.clone();
    }
    shown
}

fn not_in(all: &[NotIn]) -> Value {
    json!(all)
}

/// What it comes to, before anything starts.
pub(crate) async fn look(State(archive): State<Arc<Archive>>, bytes: Bytes) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let wanted: Wanted = body(&bytes)?;
        let ready = archive.ready(&Records::of(archive)?, wanted.what()?)?;
        let mut out = json!({
            "name": ready.name, "files": ready.files, "bytes": ready.bytes,
            "missing": ready.missing, "bundles": ready.bundles.len(),
            "not_in": not_in(&ready.not_in),
        });
        if ready.damaged > 0 {
            out["damaged"] = ready.damaged.into();
        }
        if ready.no_list {
            out["no_list"] = true.into();
        }
        if let Some(place) = &ready.away {
            out["away"] = place.clone().into();
        }
        if wanted.drive.is_none() && wanted.path.is_none() {
            return Ok(out);
        }
        match archive.target(&wanted)? {
            None => out["quiet"] = true.into(),
            Some(target) => {
                let fits = ready.lacks(&target).is_none();
                out["room"] = json!({"free": target.room, "fits": fits});
                if target.on_a_place {
                    out["a_place"] = true.into();
                }
            }
        }
        Ok(out)
    })
    .await
}

/// Takes something out as soon as it can be done. Asked twice while it's under
/// way, it's the same one.
pub(crate) async fn take_out(
    State(archive): State<Arc<Archive>>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Response {
    let locale = locale(&headers);
    act(archive, move |archive| {
        archive.is_on()?;
        let wanted: Wanted = body(&bytes)?;
        let what = wanted.what()?;
        let target = archive.target(&wanted)?;
        let target = target.ok_or_else(|| No::now("quiet"))?;
        let _writing = archive.writing();
        let records = Records::of(archive)?;
        if let Some(id) = records.under_way(&what, &target.goal) {
            return Ok(json!({"id": id}));
        }
        let ready = archive.ready(&records, what)?;
        if ready.bundles.is_empty() {
            return Err(No::now("nothing_to_take_out"));
        }
        if let Some(place) = &ready.away {
            return Err(No::now("place_gone").and("place", place.clone()));
        }
        if let Some(free_up) = ready.lacks(&target) {
            return Err(No::now("no_room").and("free_up", free_up));
        }
        let id = new_id()?;
        archive.wants(&Ask::TakeOut(OutAsked {
            id: id.clone(),
            what: ready.what,
            to: target.goal,
            name: ready.name,
            bundles: ready.bundles,
            not_in: ready.not_in,
            at: Timestamp::now().to_string(),
            locale: locale.to_owned(),
        }))?;
        Ok(json!({"id": id}))
    })
    .await
}

/// The ones that were asked for, and how those ended that nobody has seen yet.
/// Newest first.
pub(crate) async fn all(State(archive): State<Arc<Archive>>) -> Response {
    read(archive, |archive| {
        archive.is_on()?;
        let records = Records::of(archive)?;
        let is_seen = |id: &str| {
            let mut asks = records.asks.iter();
            asks.any(|ask| matches!(ask, Ask::ForgetOut { id: of } if of == id))
        };
        let queued = records.asked_out().map(asked_for);
        let mut queued: Vec<_> = queued.collect();
        queued.reverse();
        let begun = records
            .outs
            .iter()
            .map(|out| (&out.asked, records.out(out)));
        let refused = records.refused_outs().map(|(asked, ended)| {
            let mut shown = asked_for(asked);
            shown["state"] = "refused".into();
            shown["code"] = code_of(ended.code.as_deref().unwrap_or_default()).into();
            shown["ended"] = ended.at.clone().into();
            (asked, shown)
        });
        let mut others: Vec<_> = begun.chain(refused).collect();
        others.retain(|(asked, _)| !is_seen(&asked.id));
        others.sort_by(|(a, _), (b, _)| (&b.at, &b.id).cmp(&(&a.at, &a.id)));
        queued.extend(others.into_iter().map(|(_, shown)| shown));
        Ok(json!({"out": queued}))
    })
    .await
}

pub(crate) async fn missing(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    Asked(page): Asked<Page>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let limit = page.limit() + 1;
        let all = archive.workspace().out_missing(&id, page.after, limit);
        Ok(page.cut("missing", all.map_err(no_such_out)?))
    })
    .await
}

pub(crate) async fn renamed(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    Asked(page): Asked<Page>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let limit = page.limit() + 1;
        let all = archive.workspace().out_renamed(&id, page.after, limit);
        Ok(page.cut("renamed", all.map_err(no_such_out)?))
    })
    .await
}

fn no_such_out(error: solstone_core_bundles::WorkError) -> No {
    match error {
        solstone_core_bundles::WorkError::NoSuchBundle => No::missing("no_such_out"),
        error => error.into(),
    }
}

impl Page {
    /// A part of a list that was read up to one more than that.
    fn cut<T: serde::Serialize>(self, name: &str, mut all: Vec<T>) -> Value {
        let next = (all.len() > self.limit()).then_some(self.after + self.limit());
        all.truncate(self.limit());
        with_next(json!({name: all}), next)
    }
}

/// Something the owner wants of one of them.
async fn about(
    archive: Arc<Archive>,
    id: String,
    ask: impl FnOnce(&Records, String) -> Answer<Option<Ask>> + Send + 'static,
) -> Response {
    act(archive, move |archive| {
        archive.is_on()?;
        let _writing = archive.writing();
        let records = Records::of(archive)?;
        records.out_called(&id)?;
        if let Some(ask) = ask(&records, id)?
            && !records.asks.contains(&ask)
        {
            archive.wants(&ask)?;
        }
        Ok(done())
    })
    .await
}

pub(crate) async fn stop(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, id, |records, id| {
        Ok((!records.is_refused(&id)).then_some(Ask::StopOut { id }))
    })
    .await
}

pub(crate) async fn finish(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, id, |records, id| match records.does_wait(&id) {
        true => Ok(Some(Ask::FinishOut { id })),
        false => Err(No::now("not_now")),
    })
    .await
}

pub(crate) async fn try_again(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, id, |records, id| {
        Ok(records.does_wait(&id).then_some(Ask::TryOutAgain { id }))
    })
    .await
}

/// The owner has read how it ended, and it goes from the list.
pub(crate) async fn seen(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, id, |records, id| {
        let mut over = records.outs.iter().filter(|out| out.is_over());
        match records.is_refused(&id) || over.any(|out| out.asked.id == id) {
            true => Ok(Some(Ask::ForgetOut { id })),
            false => Err(No::now("not_now")),
        }
    })
    .await
}

impl Records {
    fn does_wait(&self, id: &str) -> bool {
        let mut outs = self.outs.iter();
        outs.any(|out| out.asked.id == id && matches!(out.rest, OutRest::Waits(_)))
    }
}
