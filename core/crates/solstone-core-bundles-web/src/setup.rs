// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Picking a drive to save to.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use jiff::Timestamp;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_backup::{adopt_recovery_key, is_recovery_key, parse_recovery_key};
use solstone_core_bundles::{
    Ask, DriveKind, KEPT_FAILING, KnownPlace, NoPlace, NotOpened, OwnKey, Sealed, ShownDrive, Tone,
    Typed, WhoseKey, WorkError, by_hand, stars,
};

use crate::Archive;
use crate::answer::{Answer, No, act, body, code_of, done, failed, read};
use crate::bundles::{Records, in_list, last};
use crate::key::{refused, unreadable};
use crate::owner::{Picked, name};

/// How long a drive has to say something about itself.
pub(crate) const DRIVE: Duration = Duration::from_secs(3);

/// The same, when its owner has just typed its recovery key and waits for that.
const TYPED: Duration = Duration::from_secs(20);

/// A drive that was listed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Seen {
    pub(crate) folder: PathBuf,
    pub(crate) volume: Option<String>,
}

impl Seen {
    /// The volume that's there, unless it's another one than the owner saw. One
    /// that doesn't say is taken for the same.
    pub(crate) fn still(&self, now: Option<String>) -> Answer<Option<String>> {
        match (&self.volume, now) {
            (Some(was), Some(now)) if *was != now => Err(No::now("drive_gone")),
            (was, now) => Ok(now.or_else(|| was.clone())),
        }
    }
}

impl Archive {
    /// What a drive is called in an answer. It's the same as the last time for
    /// the same drive, also when it's somewhere else now. One that didn't say
    /// what it is goes by where it is.
    fn drive_number(&self, folder: &Path, volume: Option<String>) -> String {
        let there = self.workspace().drives();
        let mut seen = self.seen();
        let is_same = |drive: &Seen| match (&volume, &drive.volume) {
            (Some(volume), Some(was)) => volume == was,
            _ => drive.folder == folder,
        };
        let is_here = |drive: &Seen| drive.folder == folder && is_same(drive);
        // Two can say the same of themselves, like cards from one camera. One
        // that's still where it was is another one.
        let was_moved = |drive: &Seen| is_same(drive) && !there.contains(&drive.folder);
        let n = seen.iter().rposition(is_here);
        let n = n.or_else(|| seen.iter().rposition(was_moved));
        let n = n.unwrap_or_else(|| {
            let folder = folder.to_path_buf();
            seen.push(Seen {
                folder,
                volume: None,
            });
            seen.len() - 1
        });
        seen[n].folder = folder.to_path_buf();
        if volume.is_some() {
            seen[n].volume = volume;
        }
        format!("d{}-{}", n + 1, self.run)
    }

    fn seen(&self) -> std::sync::MutexGuard<'_, Vec<Seen>> {
        let seen = self.seen.lock();
        seen.unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// What isn't where it was any more is nowhere, until it's seen again.
    fn forget_moved(&self, now: &[(PathBuf, Option<Option<ShownDrive>>)]) {
        for drive in &mut *self.seen() {
            let here = now.iter().find(|(folder, _)| *folder == drive.folder);
            let is_gone = match here {
                Some((_, Some(None))) => true,
                Some((_, Some(Some(here)))) => {
                    let both = here.volume.as_ref().zip(drive.volume.as_ref());
                    both.is_some_and(|(now, was)| now != was)
                }
                Some((_, None)) | None => false,
            };
            if is_gone {
                drive.folder = PathBuf::new();
            }
        }
    }

    /// What more than one of the drives that are plugged in say of themselves.
    /// It doesn't tell them apart.
    pub(crate) fn twins(&self) -> Vec<String> {
        let there = self.workspace().drives();
        let seen = self.seen();
        let here = seen.iter().filter(|drive| there.contains(&drive.folder));
        let mut all: Vec<_> = here.filter_map(|drive| drive.volume.as_ref()).collect();
        all.sort();
        let twins = all.windows(2).filter(|two| two[0] == two[1]);
        twins.map(|two| two[0].clone()).collect()
    }

    /// The drive that had this id, if something is still mounted there.
    pub(crate) fn drive(&self, id: &str) -> Answer<Seen> {
        let number = id.strip_prefix('d').and_then(|id| id.split_once('-'));
        let number = number.filter(|(_, run)| *run == self.run);
        let n: Option<usize> = number.and_then(|(n, _)| n.parse().ok());
        let seen = self.seen();
        let drive = n.and_then(|n| seen.get(n.checked_sub(1)?)).cloned();
        let drive = drive.ok_or_else(|| No::now("drive_gone"))?;
        drop(seen);
        match self.workspace().drives().contains(&drive.folder) {
            true => Ok(drive),
            false => Err(No::now("drive_gone")),
        }
    }

    /// The drives that are plugged in. A drive that says nothing is there too,
    /// and nothing else is known about it.
    fn plugged_in(self: &Arc<Self>) -> Vec<(PathBuf, Option<Option<ShownDrive>>)> {
        let folders = self.workspace().drives();
        std::thread::scope(|scope| {
            let asked: Vec<_> = folders
                .into_iter()
                .map(|folder| {
                    let of = folder.clone();
                    let ask = move || {
                        let on = of.clone();
                        self.of_drive(&of, DRIVE, move |workspace| workspace.drive(&on))
                    };
                    (folder, scope.spawn(ask))
                })
                .collect();
            let told = asked.into_iter();
            told.map(|(folder, asked)| (folder, asked.join().unwrap_or(None)))
                .collect()
        })
    }
}

fn no_place(why: NoPlace) -> &'static str {
    match why {
        NoPlace::JournalsOwn => "journals_own",
        NoPlace::CantTell => "cant_tell",
        NoPlace::NotOurs => "not_ours",
        NoPlace::OneDrive => "one_drive",
        NoPlace::CantWrite => "cant_write",
    }
}

pub(crate) async fn drives(State(archive): State<Arc<Archive>>) -> Response {
    read(archive, |archive| {
        let plugged_in = archive.plugged_in();
        archive.forget_moved(&plugged_in);
        let mut drives = Vec::new();
        for (folder, told) in plugged_in {
            let Some(drive) = told else {
                let number = archive.drive_number(&folder, None);
                drives.push((number, Err(last(&folder))));
                continue;
            };
            // There's nothing to say about it, or it went in the meantime.
            let Some(drive) = drive else { continue };
            let number = archive.drive_number(&drive.folder, drive.volume.clone());
            drives.push((number, Ok(drive)));
        }
        // Only now it's known which of them say the same.
        let records = Records::of(archive)?;
        let drives = drives.into_iter().map(|(number, drive)| match drive {
            Ok(drive) => shown(number, &records, drive),
            Err(name) => json!({"drive": number, "name": name, "quiet": true}),
        });
        Ok(json!({"drives": drives.collect::<Vec<_>>()}))
    })
    .await
}

fn shown(number: String, records: &Records, drive: ShownDrive) -> Value {
    let mut out = Map::new();
    out.insert("drive".into(), number.into());
    out.insert("name".into(), in_list(&drive.name, &drive.folder).into());
    out.insert("size".into(), drive.size.into());
    out.insert("free".into(), drive.free.into());
    out.insert("used".into(), drive.size.saturating_sub(drive.free).into());
    out.insert(
        "kind".into(),
        json!(drive.kind.map_or(json!("unknown"), |kind| json!(kind))),
    );
    if let Some(why) = drive.refused {
        out.insert("refused".into(), no_place(why).into());
    } else if let Some(kind) = drive.kind {
        out.insert("stars".into(), stars([(kind, Tone::Fresh)]).into());
    }
    if let Some(there) = drive.archive {
        let whose = match there.key {
            WhoseKey::Same => "same_key",
            WhoseKey::Newer => "newer_key",
            WhoseKey::Other => "other",
        };
        out.insert("archive".into(), whose.into());
        if let Some(own) = there.own {
            out.insert("own".into(), json!(own));
        }
    }
    let places = records.places.iter().chain(&records.lost);
    let mut places = places.chain(&records.unused);
    let place = places.find(|place| Some(&place.id) == drive.place.as_ref());
    // The same as for a look at it. One that's off is only a drive.
    if place.is_some_and(|place| !place.off || place.lost.is_some()) {
        out.insert("source_refused".into(), "a_place".into());
    } else if !drive.opens {
        out.insert("source_refused".into(), "cannot_open".into());
    }
    // One that's lost, with nothing on it, isn't shown anywhere.
    let is_lost = |place: &KnownPlace| records.lost.iter().any(|lost| lost.id == place.id);
    if let Some(place) = place.filter(|place| place.lost.is_none() || is_lost(place)) {
        out.insert("already".into(), place.id.clone().into());
    }
    if let Some(bundle) = records.brought_from(&drive.folder, drive.volume) {
        out.insert("brought_in".into(), bundle.into());
    }
    out.into()
}

/// The keys are as their owner typed them. They go no further than the request
/// they came with, and no drive is asked anything by whoever has them.
#[derive(Deserialize)]
struct Pick {
    drive: String,
    kind: DriveKind,
    name: Option<String>,
    #[serde(default)]
    internal_ok: bool,
    /// The recovery key of the archive that's on the drive.
    key: Option<String>,
    /// The journal's own, when it was typed in too long ago.
    own_key: Option<String>,
    /// The owner was told that this journal takes the key for its own. It does
    /// when it has none, and then it's in the next backup too.
    #[serde(default)]
    becomes_own: bool,
}

/// Has a drive tried out. It's the only place once that worked.
pub(crate) async fn add(State(archive): State<Arc<Archive>>, bytes: Bytes) -> Response {
    act(archive, move |archive| {
        let pick: Pick = body(&bytes)?;
        let own = pick.name.as_deref().map(name).transpose()?;
        let has_a_key = archive.workspace().has_a_key()?;
        // One that nobody confirmed is a key too.
        let has_none = !has_a_key && archive.tools.recovery.key()?.is_none();
        if !has_a_key && !(has_none && pick.key.is_some()) {
            return Err(No::now("no_recovery_key"));
        }
        if pick.key.is_some() && pick.becomes_own != has_none {
            // The page is from before that changed, and said something else.
            return Err(No::now("not_told"));
        }
        let seen = archive.drive(&pick.drive)?;
        let of = seen.folder.clone();
        let is_typed = pick.key.is_some();
        let told = archive.of_drive(&of, if is_typed { TYPED } else { DRIVE }, {
            let of = of.clone();
            move |workspace| {
                let drive = workspace.drive(&of);
                let is_wanted = is_typed && drive.as_ref().is_some_and(|on| on.archive.is_some());
                let sealed = is_wanted.then(|| workspace.sealed_on(&of));
                (drive, sealed)
            }
        });
        if told.is_none() && is_typed {
            return Err(No::now("drive_quiet"));
        }
        // One that says nothing right now gets its time in the background.
        let (mut kind, mut volume) = (pick.kind, seen.volume.clone());
        let mut name = last(&of);
        let (mut joins, mut goes_on, mut with) = (false, false, None);
        if let Some((told, sealed)) = told {
            let drive = told.ok_or_else(|| No::now("drive_gone"))?;
            volume = seen.still(drive.volume)?;
            name = drive.name;
            if let Some(why) = drive.refused {
                return Err(No::now(no_place(why)));
            }
            if is_typed && !drive.goes_on {
                // The one that the key is for was unplugged, and this is another.
                return Err(No::now("drive_gone"));
            }
            // The owner only says it when the computer can't.
            kind = drive.kind.unwrap_or(kind);
            (joins, goes_on) = (drive.archive.is_some(), drive.goes_on);
            let there = drive.archive.filter(|there| there.key != WhoseKey::Same);
            with = there.map(|there| (there.own, sealed));
        }
        if kind == DriveKind::Internal && !pick.internal_ok {
            return Err(No::now("internal_needs_yes"));
        }
        if with.is_none() && !has_a_key {
            return Err(No::now("no_recovery_key"));
        }
        let typed = match with {
            None => None,
            Some((own, sealed)) => {
                let key = pick.key.ok_or_else(|| No::now("needs_key"))?;
                // It went between the two questions.
                let sealed = sealed.ok_or_else(|| No::now("drive_gone"))?;
                let sealed = sealed.map_err(|error| match error {
                    WorkError::PlaceGone => No::now("drive_gone"),
                    error => error.into(),
                })?;
                let sealed = sealed.ok_or_else(|| No::now("drive_gone"))?;
                match has_a_key {
                    true => archive.opened_with(&sealed, &key, own, pick.own_key.as_deref())?,
                    false => archive.becomes_own(&sealed, &key)?,
                }
            }
        };
        let _writing = archive.writing();
        let number = archive.picks(|number| Picked {
            number,
            name: own.unwrap_or(name),
            kind,
            folder: of.clone(),
            volume: volume.clone(),
            settled: false,
            joins,
            place: None,
        })?;
        archive.wants(&Ask::Place {
            folder: of,
            kind,
            volume,
            number,
            typed,
            joins: goes_on,
        })?;
        Ok(json!({"try": number}))
    })
    .await
}

/// The key as it's meant, when it opens what's on the drive.
fn opens(sealed: &Sealed, key: &str) -> Answer<String> {
    let key = parse_recovery_key(key).map_err(|_| No::now("wrong_recovery_key"))?;
    match sealed.open(&key) {
        Ok(()) => Ok(key),
        Err(NotOpened::WrongKey) => Err(No::now("wrong_recovery_key")),
        Err(NotOpened::Damaged) => Err(No::now("keys_damaged")),
        Err(NotOpened::NewerVersion) => Err(No::now("place_newer_version")),
    }
}

impl Archive {
    /// What opens a drive that another journal used, for the work in the
    /// background.
    fn opened_with(
        &self,
        sealed: &Sealed,
        key: &str,
        own: Option<OwnKey>,
        own_key: Option<&str>,
    ) -> Answer<Option<Typed>> {
        let key = opens(sealed, key)?;
        match (own, own_key) {
            (None, _) => {}
            (Some(OwnKey::Change), _) => return Err(No::now("own_key_first")),
            (Some(OwnKey::Type), None) => return Err(No::now("own_key_needed")),
            (Some(OwnKey::Type), Some(own)) => {
                let now = Timestamp::now().as_second();
                let is_it = is_recovery_key(&self.journal, own, now).map_err(unreadable)?;
                if !is_it.map_err(refused)? {
                    return Err(No::now("wrong_own_key"));
                }
            }
        }
        Ok(Some(self.workspace().typed(sealed, &key)?))
    }

    /// This journal has no key, and takes the drive's for its own. Nothing else
    /// has to be kept then.
    fn becomes_own(&self, sealed: &Sealed, key: &str) -> Answer<Option<Typed>> {
        let (key, now) = (opens(sealed, key)?, Timestamp::now().as_second());
        // Any other list there could be for a key that came after this one.
        let is_taken = sealed.is_all_for(&key)
            && adopt_recovery_key(&self.journal, &key, now).map_err(unreadable)?;
        match is_taken {
            true => Ok(None),
            false => Err(No::now("no_recovery_key")),
        }
    }
}

/// How the last pick is going, or how it went.
pub(crate) async fn newest(State(archive): State<Arc<Archive>>) -> Response {
    read(archive, |archive| {
        let workspace = archive.workspace();
        let asks = workspace.asks()?;
        let owner = crate::owner::Owner::of(&workspace)?;
        let Some(picked) = owner.picked else {
            return Ok(json!({"state": "none"}));
        };
        let is_it =
            |ask: &Ask| matches!(ask, Ask::Place { number, .. } if *number == picked.number);
        let ended = workspace.place_ended();
        let ended = ended.filter(|ended| ended.number == Some(picked.number));
        let tried = workspace.tried(picked.number);
        let steps = [
            ("wrote", tried.wrote),
            ("read_back", tried.read_back),
            ("matched", tried.matched),
        ];
        let steps = steps.into_iter().filter_map(|(step, ok)| Some((step, ok?)));
        let steps: Vec<_> = steps
            .map(|(step, ok)| json!({"step": step, "ok": ok}))
            .collect();
        let mut out = json!({
            "try": picked.number, "name": picked.name, "kind": picked.kind, "steps": steps,
        });
        if workspace.drives().contains(&picked.folder) {
            out["drive"] = archive.drive_number(&picked.folder, picked.volume).into();
        }
        let (mut state, mut code) = match ended {
            _ if picked.place.is_some() => {
                out["place"] = picked.place.into();
                ("done", None)
            }
            Some(ended) => match ended.code {
                Some(code) => ("failed", Some(code)),
                None => {
                    out["place"] = ended.place.into();
                    ("done", None)
                }
            },
            None if asks.iter().any(|asked| is_it(&asked.ask)) => ("working", None),
            // It never got as far as being asked for.
            None => ("failed", Some(KEPT_FAILING.to_owned())),
        };
        if state == "working" && workspace.waits_for_a_drive() {
            out["quiet"] = true.into();
        }
        if picked.joins {
            out["joins"] = true.into();
            if state == "working" {
                out["step"] = "reading".into();
                if out.get("quiet").is_some() {
                    out["waits"] = "drive".into();
                }
            }
        }
        if let Some(id) = out["place"].as_str() {
            let records = Records::of(archive)?;
            let place = records.places.iter().find(|place| place.id == id);
            if let Some(mut coming) = place.and_then(|place| records.coming(place)) {
                // It's the journal's, and what's on it isn't yet. Nobody may have
                // known that when it was picked.
                out["joins"] = true.into();
                code = coming.code.take();
                state = if code.is_some() { "failed" } else { "working" };
                let coming = json!(coming);
                for (name, value) in coming.as_object().into_iter().flatten() {
                    out[name] = value.clone();
                }
            }
        }
        out["state"] = state.into();
        if code.as_ref() == Some(&WorkError::PlaceInUse.to_string()) {
            // The owner can say that it's lost, also when it's turned off.
            let known = workspace.known_places()?;
            if let Some(place) = known.iter().find(|place| place.in_use) {
                out["in_use"] = Records::of(archive)?.with_all_on(place);
            }
        }
        if let Some(code) = code {
            out["code"] = code_of(&code).into();
        }
        Ok(out)
    })
    .await
}

/// Nothing is done with any drive after this, and what's on them stays.
pub(crate) async fn off(State(archive): State<Arc<Archive>>) -> Response {
    act(archive, |archive| {
        archive.is_on()?;
        archive.wants(&Ask::Off)?;
        Ok(done())
    })
    .await
}

/// From the journal's own program, so that nobody who had the drive can have
/// changed it.
pub(crate) async fn instructions(State(archive): State<Arc<Archive>>) -> Response {
    let headers = [
        (CONTENT_TYPE, "text/plain; charset=utf-8"),
        (
            CONTENT_DISPOSITION,
            "attachment; filename=\"solstone-archive.txt\"",
        ),
    ];
    let text = tokio::task::spawn_blocking(move || by_hand(&archive.journal)).await;
    text.map_or_else(|_| failed(), |text| (headers, text).into_response())
}
