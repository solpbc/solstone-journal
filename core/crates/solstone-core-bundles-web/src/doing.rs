// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner can do with one bundle.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::USER_AGENT;
use axum::response::Response;
use jiff::{SignedDuration, Timestamp};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_bundles::{
    Ask, Bundle, Handed, KnownPlace, Looks, Rest, Saved, Wait, WorkError, new_id,
};
use solstone_core_bundles_journal::{Bundles, Import, Parts, Skipped};
use solstone_core_removals::{OperationId, Page, Surface};

use crate::Archive;
use crate::answer::{Answer, Named, No, act, body, done, read};
use crate::bring::{Source, file_name};
use crate::bundles::{Records, importer_names, is_locked, kept_parts, last, locale, whole};
use crate::places::said;

impl Records {
    /// What's to take this one's place, as long as that's only asked for.
    fn instead_of(&self, id: &str) -> Option<&Handed> {
        self.asks.iter().find_map(|ask| match ask {
            Ask::TakeOn(handed) if handed.replaces.as_deref() == Some(id) => Some(handed),
            _ => None,
        })
    }

    /// A bundle that isn't saved yet, and was taken on.
    pub(crate) fn on_way_called(&self, id: &str) -> Answer<&Bundle> {
        if let Some(bundle) = self.on_way.iter().find(|bundle| bundle.id == id) {
            return Ok(bundle);
        }
        if self.is_saved(id) {
            return Err(No::now("already_saved"));
        }
        match self.queued().any(|handed| handed.id == id) {
            true => Err(No::now("not_now")),
            false => Err(self.no_such(id)),
        }
    }

    pub(crate) fn saved_called(&self, id: &str) -> Answer<&Saved> {
        let saved = self.saved.iter().find(|saved| saved.id == id);
        saved.ok_or_else(|| match self.is_there(id) {
            true => No::now(if self.is_saved(id) {
                "damaged"
            } else {
                "not_saved"
            }),
            false => self.no_such(id),
        })
    }
}

/// Does something about one bundle, and nobody else does anything meanwhile.
async fn about(
    archive: Arc<Archive>,
    what: impl FnOnce(&Arc<Archive>, &Records) -> Answer<Value> + Send + 'static,
) -> Response {
    act(archive, move |archive| {
        archive.is_on()?;
        let _writing = archive.writing();
        let records = Records::of(archive)?;
        what(archive, &records)
    })
    .await
}

pub(crate) async fn name(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    bytes: Bytes,
) -> Response {
    about(archive, move |archive, records| {
        let name = said(&bytes)?;
        if !records.is_there(&id) {
            return Err(records.no_such(&id));
        }
        archive.says(|owner| owner.bundles.entry(id).or_default().name = Some(name))?;
        Ok(done())
    })
    .await
}

/// The owner has seen why something couldn't be done. One that was never taken
/// on is gone with that.
pub(crate) async fn seen(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        archive.workspace().seen(&id)?;
        if !records.is_there(&id) {
            archive.says(|owner| owner.bundles.remove(&id))?;
        }
        Ok(done())
    })
    .await
}

pub(crate) async fn stop(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        if records.is_saved(&id) {
            return Err(No::now("already_saved"));
        }
        if !records.is_there(&id) {
            return Err(records.no_such(&id));
        }
        archive.wants(&Ask::Stop { bundle: id })?;
        Ok(done())
    })
    .await
}

pub(crate) async fn try_again(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        let bundle = records.on_way_called(&id)?.id.clone();
        archive.wants(&Ask::GoOn {
            bundle,
            without: None,
        })?;
        Ok(done())
    })
    .await
}

#[derive(Deserialize)]
struct Without {
    left: String,
}

/// For good. So it's only for the very list that the owner saw.
pub(crate) async fn finish_without(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    bytes: Bytes,
) -> Response {
    about(archive, move |archive, records| {
        let without: Without = body(&bytes)?;
        let bundle = records.on_way_called(&id)?;
        let saving = bundle.saving.as_ref();
        let left = saving.and_then(|saving| saving.left.as_ref()?.id.as_ref());
        if left != Some(&without.left) {
            return Err(No::now("left_changed"));
        }
        archive.wants(&Ask::GoOn {
            bundle: bundle.id.clone(),
            without: Some(without.left),
        })?;
        Ok(done())
    })
    .await
}

/// Something that was handed over, and the volume it was on.
type On = (PathBuf, Option<String>);

/// What a bundle came from.
fn came_from(bundle: &Bundle) -> impl Iterator<Item = On> {
    let volumes = bundle.volumes.iter().cloned();
    let volumes = volumes.chain(std::iter::repeat(None));
    bundle.paths.iter().cloned().zip(volumes)
}

/// Lists this from the start, as another bundle that takes its place.
fn instead(
    archive: &Archive,
    records: &Records,
    id: &str,
    of: impl IntoIterator<Item = On>,
    as_is: bool,
) -> Answer<Value> {
    let bundle = records.on_way_called(id)?;
    let mut seen = BTreeSet::new();
    let of = of.into_iter().filter(|(path, _)| seen.insert(path.clone()));
    let (paths, volumes): (Vec<_>, Vec<_>) = of.unzip();
    if let Some(new) = records.instead_of(id) {
        return match new.paths == paths && new.as_is == as_is {
            true => Ok(json!({"id": new.id})),
            // Something else was asked for first, and its turn comes.
            false => Err(No::now("not_now")),
        };
    }
    // Without a name from its owner, it's called what's in the new one.
    let own = records.owner.bundles.get(id).cloned().unwrap_or_default();
    let is_given = bundle.paths.first().map(|path| last(path)) != Some(bundle.name.clone());
    let name = own.name.or_else(|| is_given.then(|| bundle.name.clone()));
    let looked = paths.first().map(|path| last(path)).unwrap_or_default();
    let mut lost = own.instead_of;
    lost.extend(records.to_come_again_from(&paths, &volumes, bundle.from));
    let handed = Handed {
        id: new_id()?,
        paths,
        name,
        as_is,
        replaces: Some(id.to_owned()),
        volumes,
    };
    archive.hands(handed, looked, bundle.from, lost)
}

pub(crate) async fn start_over(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        // What the owner agreed to once still goes.
        let bundle = records.on_way_called(&id)?;
        let as_is = !bundle.as_is.is_empty();
        instead(archive, records, &id, came_from(bundle), as_is)
    })
    .await
}

/// Brings each locked zip of several things in by itself, where it waits for
/// its own password, and the rest without them. Nothing happens to the one that
/// had them all until the rest is taken on. So it can be asked for again, and a
/// zip that's there by itself already isn't brought in twice.
pub(crate) async fn apart(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        let bundle = records.on_way_called(&id)?;
        let Rest::Waiting(Wait::LockedWithOthers { at }) = &bundle.rest else {
            return Err(No::now("not_now"));
        };
        let (locked, rest): (Vec<_>, Vec<_>) = came_from(bundle)
            .enumerate()
            .partition(|(number, _)| at.contains(number));
        let only = |of: Vec<(usize, On)>| of.into_iter().map(|(_, one)| one).collect::<Vec<_>>();
        let (locked, mut rest) = (only(locked), only(rest));
        if records.is_going(&id) {
            // Asked twice, it's the same. Anything else was there first, and
            // has all of them.
            let new = records.instead_of(&id);
            let new = new.filter(|new| new.paths.len() < bundle.paths.len());
            return new.map_or_else(|| Err(No::now("not_now")), |new| Ok(json!({"id": new.id})));
        }
        let (mut there, mut others) = (None, Vec::new());
        for (path, volume) in locked {
            let (paths, volumes) = ([path.clone()], [volume.clone()]);
            let came = |new: &str| records.came_since(new, bundle);
            match records.same_as(&paths, &volumes, Looks::Files, came) {
                Some(id) => there = there.or(Some(id)),
                None => others.push((path, volume)),
            }
        }
        if rest.is_empty() && others.is_empty() {
            archive.wants(&Ask::Stop { bundle: id })?;
            return Ok(json!({"id": there}));
        }
        if rest.is_empty() {
            // One of them takes its place then.
            rest.push(others.remove(0));
        }
        for (path, volume) in others {
            let looked = last(&path);
            let (paths, volumes) = (vec![path], vec![volume]);
            let lost = records.to_come_again_from(&paths, &volumes, Looks::Files);
            let zip = Handed {
                id: new_id()?,
                paths,
                as_is: true,
                volumes,
                ..Handed::default()
            };
            archive.hands(zip, looked, Looks::Files, lost)?;
        }
        // Whatever was missing, its owner has said already what to do about it.
        instead(archive, records, &id, rest, true)
    })
    .await
}

pub(crate) async fn add_part(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    bytes: Bytes,
) -> Response {
    act(archive, move |archive| {
        archive.is_on()?;
        let source: Source = body(&bytes)?;
        Records::of(archive)?.on_way_called(&id)?;
        // A drive that hangs holds up nobody else.
        let looked = archive.look(archive.picked(&source)?, Duration::ZERO)?;
        let looked = looked.ok_or_else(|| No::now("quiet"))?;
        let more = looked.paths.into_iter().zip(looked.volumes);
        let _writing = archive.writing();
        let records = Records::of(archive)?;
        let all = came_from(records.on_way_called(&id)?).chain(more);
        instead(archive, &records, &id, all, false)
    })
    .await
}

pub(crate) async fn go_on_without(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        let all = came_from(records.on_way_called(&id)?);
        instead(archive, records, &id, all, true)
    })
    .await
}

/// The import that has this file already.
fn import_of<'a>(imports: &'a [Import], id: &str, file: u64, sha256: &str) -> Option<&'a Import> {
    let is_it = |import: &&Import| {
        let is_from_here = |(bundle, of): &(String, u64)| bundle == id && *of == file;
        import.from.as_ref().is_some_and(is_from_here) || import.sha256.as_deref() == Some(sha256)
    };
    imports.iter().find(is_it)
}

fn sorted(archive: &Archive, records: &Records, id: &str) -> Answer<Parts> {
    if !records.is_there(id) {
        return Err(records.no_such(id));
    }
    kept_parts(archive, id).ok_or_else(|| No::now("getting_ready"))
}

pub(crate) async fn parts(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    headers: HeaderMap,
) -> Response {
    let locale = locale(&headers);
    read(archive, move |archive| {
        archive.is_on()?;
        let records = Records::of(archive)?;
        let parts = sorted(archive, &records, &id)?;
        let workspace = archive.workspace();
        let bundles = Bundles::new(archive.journal.clone(), &workspace);
        let (imports, wanted) = (bundles.imports()?, bundles.wanted_imports()?);
        let is_wanted = |file: u64| {
            let asked = |ask: &Ask| matches!(ask, Ask::Import { bundle, file: of } if *bundle == id && *of == file);
            wanted.contains(&(id.clone(), file)) || records.asks.iter().any(asked)
        };
        let needs_password = records.needs_password(&id);
        let all = parts.parts.iter().map(|part| {
            let mut out = json!({
                "file": part.file, "name": file_name(&part.path), "path": part.path,
                "inside": part.around, "size": part.size, "importer": part.importer,
            });
            if part.behind_password && needs_password {
                out["needs_password"] = true.into();
            }
            if let Some(import) = import_of(&imports, &id, part.file, &part.sha256) {
                out["import"] = import.id.clone().into();
            } else if is_wanted(part.file) {
                out["bringing"] = true.into();
            }
            out
        });
        let skipped = |skipped: &Skipped| {
            json!({"file": skipped.file, "name": file_name(&skipped.path), "why": skipped.why})
        };
        let not_asked = &parts.not_asked;
        let first: Vec<_> = not_asked.first.iter().map(skipped).collect();
        Ok(json!({
            "parts": all.collect::<Vec<_>>(),
            "names": importer_names(locale, parts.parts.iter().map(|part| &part.importer)),
            "not_asked": {"count": not_asked.count, "first": first},
            "from": records.comes_from(&id),
        }))
    })
    .await
}

impl Records {
    /// Where a file would be taken from.
    fn comes_from(&self, id: &str) -> Value {
        if !self.is_saved(id) {
            return json!({"is": "source"});
        }
        // One that can't read all of it back still has the rest.
        let has_any = |place: &&KnownPlace| place.holds.contains_key(id) && !is_locked(place, id);
        // A lost one that shows up again still gives things back.
        let places = self.places.iter().filter(|place| !place.taken_over);
        let places = places.chain(&self.lost).filter(has_any);
        let mut places: Vec<_> = places.collect();
        places.sort_by_key(|place| (!place.there, whole(place, id).is_none()));
        match places.first() {
            Some(place) => json!({"is": "place", "place": place.id, "there": place.there}),
            None => json!({"is": "place", "there": false}),
        }
    }
}

#[derive(Deserialize)]
struct Files {
    files: Vec<u64>,
}

pub(crate) async fn import(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    bytes: Bytes,
) -> Response {
    about(archive, move |archive, records| {
        let Files { files } = body(&bytes)?;
        let parts = sorted(archive, records, &id)?;
        let workspace = archive.workspace();
        let imports = Bundles::new(archive.journal.clone(), &workspace).imports()?;
        let locked = parts
            .parts
            .iter()
            .map(|part| (part.file, part.behind_password));
        let others = parts.not_asked.first.iter();
        let mut locked = locked.chain(others.map(|one| (one.file, one.behind_password)));
        if records.needs_password(&id) && locked.any(|(of, is)| is && files.contains(&of)) {
            return Err(No::now("needs_password"));
        }
        for file in &files {
            let part = parts.parts.iter().find(|part| part.file == *file);
            let part = part.ok_or_else(|| No::missing("no_such_file"))?;
            if let Some(import) = import_of(&imports, &id, *file, &part.sha256) {
                return Err(No::now("already_imported").and("import", import.id.clone()));
            }
        }
        if records.comes_from(&id)["there"] == false {
            return Err(No::now("place_gone"));
        }
        if files.is_empty() {
            return Err(No::wrong());
        }
        for file in files {
            let bundle = id.clone();
            archive.wants(&Ask::Import { bundle, file })?;
        }
        Ok(done())
    })
    .await
}

/// What the owner is asked to say yes to.
pub(crate) async fn before_removing(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let records = Records::of(archive)?;
        let workspace = archive.workspace();
        let bytes = match records.is_lost(&id) {
            // Nobody gets to that drive.
            true => 0,
            false => match records.saved_called(&id)? {
                // Its pieces can have much more than the files that are whole.
                saved if saved.no_list.is_some() => match workspace.sealed_bytes(&id) {
                    // It can be removed all the same.
                    Err(WorkError::Damaged) => saved.bytes,
                    bytes => bytes?,
                },
                saved => saved.bytes,
            },
        };
        let imports = Bundles::new(archive.journal.clone(), &workspace).imports()?;
        let is_from = |import: &&Import| import.from.as_ref().is_some_and(|(of, _)| *of == id);
        // Nothing goes from a drive that another journal uses.
        let places = records.places.iter().filter(|place| !place.taken_over);
        let holds = places.filter(|place| place.holds.contains_key(&id));
        let days = solstone_core_trash::erase_after_days(&archive.journal);
        let erased = records.now + SignedDuration::from_hours(24 * i64::from(days));
        let mut out = json!({
            "frees": bytes,
            "erased_at": records.day_of(erased),
            "places": holds.map(|place| &place.id).collect::<Vec<_>>(),
            "imports_stay": imports.iter().filter(is_from).count(),
        });
        // From the same place isn't always the same: a camera's card is used
        // again and again.
        let again = records.brought_again(&id);
        if let Some((again, true)) = again.filter(|_| records.is_to_come_again(&id)) {
            out["again"] = again.into();
            match archive.lacking(&records, &id, again)? {
                Some(lacking) => out["not_in_it"] = lacking.len().into(),
                None => out["cannot_compare"] = true.into(),
            }
        }
        Ok(out)
    })
    .await
}

pub(crate) async fn remove(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    headers: HeaderMap,
) -> Response {
    about(archive, move |archive, records| {
        // Also one that nothing else can be done about: it was only on a lost
        // drive, and the journal's record of it is damaged.
        let bundle = match records.is_lost(&id) {
            true => id.clone(),
            false => records.saved_called(&id)?.id.clone(),
        };
        let is_it = |ask: &Ask| matches!(ask, Ask::Remove { bundle: of, .. } if *of == bundle);
        if records.asks.iter().any(is_it) {
            return Ok(done());
        }
        let agent = headers
            .get(USER_AGENT)
            .and_then(|agent| agent.to_str().ok());
        archive.wants(&Ask::Remove {
            bundle,
            item: OperationId::fresh(Timestamp::now()).to_string(),
            from: json!(Surface::of_request(Page::Archive, agent)),
        })?;
        Ok(done())
    })
    .await
}
