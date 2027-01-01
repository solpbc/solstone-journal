// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the owner can do with one bundle.

use std::collections::BTreeMap;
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
use solstone_core_bundles::{Ask, Bundle, Handed, KnownPlace, Saved, new_id};
use solstone_core_bundles_journal::{Bundles, Import, Parts, Skipped};
use solstone_core_removals::{OperationId, Page, Surface};

use crate::Archive;
use crate::answer::{Answer, Named, No, act, body, done, read};
use crate::bring::{Source, file_name};
use crate::bundles::{Records, importer_names, is_locked, kept_parts, locale, whole};
use crate::places::said;

impl Records {
    /// A bundle that isn't saved yet, and was taken on.
    fn on_way_called(&self, id: &str) -> Answer<&Bundle> {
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

/// Lists it again from the start, as another bundle that takes its place.
fn instead(
    archive: &Archive,
    records: &Records,
    id: &str,
    more: Vec<(PathBuf, Option<String>)>,
    as_is: bool,
) -> Answer<Value> {
    let bundle = records.on_way_called(id)?;
    let volumes = bundle
        .volumes
        .iter()
        .cloned()
        .chain(std::iter::repeat(None));
    let mut all: BTreeMap<_, _> = bundle.paths.iter().cloned().zip(volumes).collect();
    for (path, volume) in more {
        all.entry(path).or_insert(volume);
    }
    let (paths, volumes): (Vec<_>, Vec<_>) = all.into_iter().unzip();
    let asked = records.asks.iter().find_map(|ask| match ask {
        Ask::TakeOn(handed) if handed.replaces.as_deref() == Some(id) => Some(handed),
        _ => None,
    });
    if let Some(new) = asked {
        return match new.paths == paths && new.as_is == as_is {
            true => Ok(json!({"id": new.id})),
            // Something else was asked for first, and its turn comes.
            false => Err(No::now("not_now")),
        };
    }
    let name = records.owner.bundle_name(id, &bundle.name);
    let handed = Handed {
        id: new_id()?,
        paths,
        name: Some(name.clone()),
        as_is,
        replaces: Some(id.to_owned()),
        volumes,
    };
    let own = records.owner.bundles.get(id);
    let instead_of = own.map(|own| own.instead_of.clone()).unwrap_or_default();
    archive.hands(handed, name, bundle.from, instead_of)
}

pub(crate) async fn start_over(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        // What the owner agreed to once still goes.
        let as_is = records.on_way_called(&id)?.as_is.is_empty();
        instead(archive, records, &id, Vec::new(), !as_is)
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
        let more = looked.paths.into_iter().zip(looked.volumes).collect();
        let _writing = archive.writing();
        instead(archive, &Records::of(archive)?, &id, more, false)
    })
    .await
}

pub(crate) async fn go_on_without(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    about(archive, move |archive, records| {
        instead(archive, records, &id, Vec::new(), true)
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
        let all = parts.parts.iter().map(|part| {
            let mut out = json!({
                "file": part.file, "name": file_name(&part.path), "path": part.path,
                "inside": part.around, "size": part.size, "importer": part.importer,
            });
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
        let places = self.places.iter().chain(&self.lost).filter(has_any);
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
        let bytes = match records.is_lost(&id) {
            // Nobody gets to that drive.
            true => 0,
            false => records.saved_called(&id)?.bytes,
        };
        let workspace = archive.workspace();
        let imports = Bundles::new(archive.journal.clone(), &workspace).imports()?;
        let is_from = |import: &&Import| import.from.as_ref().is_some_and(|(of, _)| *of == id);
        let holds = records
            .places
            .iter()
            .filter(|place| place.holds.contains_key(&id));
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
        if let Some((again, true)) = records.brought_again(&id).filter(|_| records.is_lost(&id)) {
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
