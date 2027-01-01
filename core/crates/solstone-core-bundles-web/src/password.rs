// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The password of a locked zip: giving it, and what its owner can do with one
//! that they wanted to have in the archive too. It's only ever in the body of a
//! request, and in one answer.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use axum::body::Bytes;
use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use axum::response::Response;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_backup::{backup_set_up, get_backup_config};
use solstone_core_bundles::{Ask, ExposeSecret, Password, Rest, Wait, WorkError};

use crate::Archive;
use crate::answer::{Answer, Named, No, act, body, done, read};
use crate::bring::{LOOK_MOST, left};
use crate::bundles::Records;

impl Records {
    /// The zip that waits for its password.
    fn locked_zip(&self, id: &str) -> Answer<PathBuf> {
        let bundle = self.on_way_called(id)?;
        let is_given = |ask: &Ask| matches!(ask, Ask::Unlock { bundle, .. } if bundle == id);
        let waits = bundle.rest == Rest::Waiting(Wait::Locked);
        let zip = bundle.paths.first().filter(|_| waits);
        let zip = zip.filter(|_| !self.asks.iter().any(is_given));
        zip.cloned().ok_or_else(|| No::now("not_waiting"))
    }

    /// Whether the password was saved with a bundle, and where there still is
    /// one that has to go. None when there's nothing to say.
    pub(crate) fn password_of(&self, archive: &Archive, id: &str) -> Option<Value> {
        let is_saved = self.has_password(id);
        let all = self.places.iter().chain(&self.lost).chain(&self.unused);
        let still = all.filter(|place| place.passwords_to_go.iter().any(|of| of == id));
        let still = still.map(|place| {
            let mut shown = self.named_place(place);
            shown["lost"] = place.lost.is_some().into();
            shown
        });
        let still: Vec<_> = still.collect();
        // Backups from before it was removed still have it. When nobody can tell
        // whether there are any, there can be.
        let backup = get_backup_config(&archive.journal);
        let has_backup = backup.map_or(true, |backup| backup_set_up(&backup));
        let is_going = |ask: &Ask| matches!(ask, Ask::RemovePassword { bundle } if bundle == id);
        let mut out = json!({"saved": is_saved, "backup": has_backup});
        if !still.is_empty() {
            out["still_on"] = json!(still);
        }
        if self.asks.iter().any(is_going) {
            out["removing"] = true.into();
        }
        (is_saved || !still.is_empty()).then_some(out)
    }

    fn has_password(&self, id: &str) -> bool {
        let saved = self.saved.iter().find(|saved| saved.id == id);
        saved.is_some_and(|saved| saved.has_password)
    }

    /// Until it's saved, a locked zip has its password.
    pub(crate) fn needs_password(&self, id: &str) -> bool {
        self.is_saved(id) && !self.has_password(id)
    }

    /// What's locked says so, unless its password was saved.
    pub(crate) fn says_what_is_locked(&self, id: &str, file: &mut Map<String, Value>) {
        if file.remove("behind_password").is_some() && !self.has_password(id) {
            file.insert("needs_password".into(), true.into());
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    password: String,
    /// Keep it in the archive too.
    #[serde(default)]
    save: bool,
}

/// Whether it's the right one, and then the zip goes on.
pub(crate) async fn gives(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    bytes: Bytes,
) -> Response {
    act(archive, move |archive| {
        archive.is_on()?;
        let Given { password, save } = body(&bytes)?;
        let password = Password::new(password.into());
        let zip = Records::of(archive)?.locked_zip(&id)?;
        let until = Instant::now() + LOOK_MOST;
        let quiet = || No::now("quiet");
        let (_, line) = archive.really(&zip, until).ok_or_else(quiet)?;
        let is_right = archive.of_drive(&line, left(until), {
            let id = id.clone();
            move |workspace| workspace.is_its_password(&id, &password)
        });
        let Some(password) = is_right.ok_or_else(quiet)?? else {
            return Ok(json!({"right": false}));
        };
        let sealed = archive.workspace().seal_password(&password)?;
        let _writing = archive.writing();
        Records::of(archive)?.locked_zip(&id)?;
        archive.wants(&Ask::Unlock {
            bundle: id,
            save,
            sealed,
        })?;
        Ok(json!({"right": true}))
    })
    .await
}

pub(crate) async fn shows(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    let mut answer = read(archive, move |archive| {
        archive.is_on()?;
        let records = Records::of(archive)?;
        let id = &records.saved_called(&id)?.id;
        let password = match archive.workspace().saved_password(id) {
            // A check of a drive that has it brings it back.
            Err(WorkError::NeedsPassword) => Err(No::now("unreadable")),
            password => Ok(password?),
        }?;
        let password = password.ok_or_else(|| No::missing("no_password"))?;
        Ok(json!({"password": password.expose_secret()}))
    })
    .await;
    let headers = answer.headers_mut();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    answer
}

pub(crate) async fn removes(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
) -> Response {
    act(archive, move |archive| {
        archive.is_on()?;
        let _writing = archive.writing();
        let records = Records::of(archive)?;
        if !records.is_there(&id) {
            return Err(records.no_such(&id));
        }
        archive.wants(&Ask::RemovePassword { bundle: id })?;
        Ok(done())
    })
    .await
}
