// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Looking inside a saved bundle, and finding things in all of them. No drive
//! is asked for any of it.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use solstone_core_bundles::{Found, Kind};
use solstone_core_bundles_search::{NotSearched, Open, Query as Sought, Search, SearchError};

use crate::Archive;
use crate::answer::{Answer, Asked, Named, No, failed, read, why_not};
use crate::bundles::Records;
use crate::owner::Owner;

const PAGE: u64 = 200;
const HITS: u64 = 50;
const MOST: u64 = 1000;
/// The characters of a file's text that are shown with it. There can be
/// megabytes more.
const TEXT: usize = 2000;

/// Nobody stops a search. Each one ends by itself.
static GOES_ON: AtomicBool = AtomicBool::new(false);

impl Archive {
    /// Only in what's ready. Making it ready can take minutes, and the work in
    /// the background does that.
    fn search(&self) -> Search<'_> {
        Search::new(&self.journal, &*self.tools.room, &GOES_ON).only_ready()
    }

    /// Why one bundle has nothing to look at, when it has nothing.
    fn in_one<T>(&self, id: &str, found: Result<T, SearchError>) -> Answer<T> {
        match found {
            Err(SearchError::NoSuchBundle) => {
                let records = Records::of(self)?;
                Err(match records.is_there(id) {
                    true => No::now("not_saved_yet"),
                    false => records.no_such(id),
                })
            }
            found => Ok(found?),
        }
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct In {
    r#in: Option<String>,
    #[serde(default)]
    after: u64,
    limit: Option<u64>,
}

fn limit(said: Option<u64>, otherwise: u64) -> u64 {
    said.unwrap_or(otherwise).clamp(1, MOST)
}

pub(crate) async fn files(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    Asked(at): Asked<In>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let open: Option<Open> = at
            .r#in
            .as_deref()
            .map(str::parse)
            .transpose()
            .map_err(|()| No::wrong())?;
        let limit = limit(at.limit, PAGE);
        let inside = archive.in_one(&id, archive.search().inside(&id, open, at.after, limit))?;
        let mut out = json!(inside);
        let entries = out["entries"].as_array_mut().into_iter().flatten();
        let mut locked = entries
            .filter_map(Value::as_object_mut)
            .filter(|entry| entry.contains_key("behind_password"))
            .peekable();
        if locked.peek().is_some() {
            let records = Records::of(archive)?;
            locked.for_each(|entry| records.says_what_is_locked(&id, entry));
        }
        Ok(out)
    })
    .await
}

pub(crate) async fn file(
    State(archive): State<Arc<Archive>>,
    Named((id, file)): Named<(String, u64)>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let mut about = archive.in_one(&id, archive.search().about(&id, file))?;
        let found = about.found.take().map(|found| shown(&found));
        let not_searched = not_searched(&about.not_searched);
        let mut out = with(archive, json!(about), not_searched)?;
        if let Some(out) = out.as_object_mut() {
            out.extend(found.into_iter().flatten());
            if out.contains_key("behind_password") {
                Records::of(archive)?.says_what_is_locked(&id, out);
            }
        }
        Ok(out)
    })
    .await
}

/// What's known of what's in a file.
fn shown(found: &Found) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(text) = &found.text {
        let some: String = text.chars().take(TEXT).collect();
        if found.text_cut || some.len() < text.len() {
            out.insert("text_more".into(), true.into());
        }
        out.insert("text".into(), some.into());
    }
    if let Some(taken) = &found.taken {
        out.insert("taken".into(), taken.clone().into());
    }
    if let Some((north, east)) = found.at {
        out.insert("where".into(), json!([north, east]));
    }
    if let (Some(width), Some(height)) = (found.width, found.height) {
        out.insert("pixels".into(), json!([width, height]));
    }
    out
}

pub(crate) async fn preview(
    State(archive): State<Arc<Archive>>,
    Named((id, file)): Named<(String, u64)>,
) -> Response {
    let preview = tokio::task::spawn_blocking(move || {
        archive.is_on()?;
        archive.in_one(&id, archive.search().preview(&id, file))
    });
    match preview.await {
        // It never changes, and it's only for whoever asked.
        Ok(Ok(picture)) => {
            let headers = [
                (CONTENT_TYPE, "image/jpeg"),
                (CACHE_CONTROL, "private, max-age=86400"),
                (X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ];
            (headers, picture).into_response()
        }
        Ok(Err(no)) => no.into_response(),
        Err(_) => failed(),
    }
}

/// The ones that weren't searched, each with its reason.
fn not_searched(all: &[NotSearched]) -> Value {
    let all = all.iter().map(|not| {
        let (why, free_up) = why_not(not.why);
        let mut out = json!({"bundle": not.bundle, "why": why});
        if let Some(free_up) = free_up {
            out["free_up"] = free_up.into();
        }
        out
    });
    all.collect()
}

/// The ids of every bundle that's named in an answer.
fn ids(of: &Value, into: &mut BTreeSet<String>) {
    match of {
        Value::Array(all) => all.iter().for_each(|one| ids(one, into)),
        Value::Object(all) => {
            for (field, value) in all {
                match value.as_str() {
                    Some(id) if matches!(field.as_str(), "bundle" | "first" | "later") => {
                        into.insert(id.to_owned());
                    }
                    _ => ids(value, into),
                }
            }
        }
        _ => {}
    }
}

/// An answer about several bundles has the name of each, and the ones that
/// weren't searched with their reasons.
fn with(archive: &Archive, mut out: Value, not_searched: Value) -> Answer<Value> {
    match not_searched.as_array().is_some_and(|all| !all.is_empty()) {
        true => out["not_searched"] = not_searched,
        false => drop(
            out.as_object_mut()
                .and_then(|out| out.remove("not_searched")),
        ),
    }
    let mut named = BTreeSet::new();
    ids(&out, &mut named);
    if !named.is_empty() {
        let workspace = archive.workspace();
        let (owner, saved) = (Owner::of(&workspace)?, workspace.saved_bundles()?);
        let recorded = |id: &String| saved.saved.iter().find(|saved| saved.id == *id);
        let names = named.iter().map(|id| {
            let recorded = recorded(id).map_or("", |saved| saved.name.as_str());
            (id.clone(), owner.bundle_name(id, recorded).into())
        });
        out["names"] = Value::Object(names.collect());
    }
    Ok(out)
}

#[derive(Debug, Deserialize)]
pub(crate) struct Words {
    q: Option<String>,
    bundle: Option<String>,
    kind: Option<Kind>,
    not_saved: Option<String>,
    #[serde(default)]
    after: u64,
    limit: Option<u64>,
}

pub(crate) async fn search(
    State(archive): State<Arc<Archive>>,
    Asked(words): Asked<Words>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let sought = Sought {
            words: words.q.unwrap_or_default(),
            bundle: words.bundle,
            kind: words.kind,
            not_saved: words.not_saved.as_deref() == Some("1"),
            after: words.after,
            limit: limit(words.limit, HITS),
        };
        let hits = archive.search().find(&sought);
        let hits = match &sought.bundle {
            Some(id) => archive.in_one(id, hits)?,
            None => hits?,
        };
        let not_searched = not_searched(&hits.not_searched);
        with(archive, json!(hits), not_searched)
    })
    .await
}

#[derive(Debug, Deserialize)]
pub(crate) struct Part {
    #[serde(default)]
    after: u64,
    limit: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct Of {
    bundle: Option<String>,
    #[serde(default)]
    after: u64,
    limit: Option<u64>,
}

pub(crate) async fn shared(State(archive): State<Arc<Archive>>, Asked(of): Asked<Of>) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let (only, limit) = (of.bundle.as_deref(), limit(of.limit, HITS));
        let shared = archive.search().shared(only, of.after, limit);
        let shared = match only {
            Some(id) => archive.in_one(id, shared)?,
            None => shared?,
        };
        let not_searched = not_searched(&shared.not_searched);
        with(archive, json!(shared), not_searched)
    })
    .await
}

pub(crate) async fn copies(
    State(archive): State<Arc<Archive>>,
    Named(id): Named<String>,
    Asked(part): Asked<Part>,
) -> Response {
    read(archive, move |archive| {
        archive.is_on()?;
        let limit = limit(part.limit, HITS);
        let copies = archive.in_one(&id, archive.search().copies(&id, part.after, limit))?;
        let not_searched = not_searched(&copies.not_searched);
        with(archive, json!(copies), not_searched)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_much_of_a_file_as_is_shown() {
        let of = |text: String, text_cut| {
            shown(&Found {
                text: Some(text),
                text_cut,
                ..Found::default()
            })
        };
        let all = of("é".repeat(TEXT), false);
        assert_eq!(json!(all), json!({"text": "é".repeat(TEXT)}));
        for some in [of("é".repeat(TEXT + 1), false), of("é".repeat(TEXT), true)] {
            let is = json!({"text": "é".repeat(TEXT), "text_more": true});
            assert_eq!(json!(some), is);
        }
        let photo = Found {
            taken: Some("2019-07-04T14:02:11".into()),
            at: Some((52.5, -4.25)),
            width: Some(4032),
            height: Some(3024),
            preview: Some((0, 9)),
            ..Found::default()
        };
        let is = json!({
            "taken": "2019-07-04T14:02:11", "where": [52.5, -4.25], "pixels": [4032, 3024],
        });
        assert_eq!(json!(shown(&photo)), is);
    }
}
