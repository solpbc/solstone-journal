// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The experiences sharing screens' routes, in builds with `social-memory-dev`
//! (shipped journals included).
use axum::extract::{Path, Query};
use axum::routing::{delete, post, put};
use axum::{
    Json, Router,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_social_memory::{
    links::{self, Error, Link},
    shares::{self, Address, Selection},
};
use std::path::{Path as FsPath, PathBuf};

const API: &str = "/app/experiences/api/social";

use axum::extract::State;
use solstone_core_social_memory::cli::DashboardAccount;

#[derive(serde::Deserialize, Default)]
struct SignIn {
    #[serde(default)]
    handle: Option<String>,
    #[serde(default)]
    broker_redirect_uri: Option<String>,
}

#[derive(serde::Deserialize)]
struct SignInFinish {
    attempt_id: String,
    callback_url: String,
}

#[derive(serde::Deserialize, Default)]
struct SignInCancel {
    #[serde(default)]
    attempt_id: Option<String>,
}

#[derive(Clone, Copy)]
struct SharingError(&'static str);

fn error_response(status: StatusCode, message: &'static str) -> Response {
    use solstone_core_convey_http::window_catalog::{ENGLISH, text};
    let mut response = (status, Json(json!({"error":text(ENGLISH,message)}))).into_response();
    response.extensions_mut().insert(SharingError(message));
    response
}

async fn localize(request: axum::extract::Request, next: axum::middleware::Next) -> Response {
    use solstone_core_convey_http::{
        coalesce::ResponseLocale,
        window_catalog::{ENGLISH, text},
    };
    let locale = request
        .extensions()
        .get::<ResponseLocale>()
        .map_or(ENGLISH, |l| l.0);
    if matches!(
        *request.method(),
        axum::http::Method::POST | axum::http::Method::PUT | axum::http::Method::DELETE
    ) && request
        .headers()
        .get(crate::activities::ACTOR_HEADER)
        .and_then(|v| v.to_str().ok())
        != Some(crate::activities::ACTOR_OWNER)
    {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({"error": text(locale, "journal.window.facets.experiences.error.finish.request")})),
        )
            .into_response();
    }
    let mut response = next.run(request).await;
    if let Some(message) = response.extensions_mut().remove::<SharingError>() {
        if locale != ENGLISH {
            return (
                response.status(),
                Json(json!({"error":text(locale,message.0)})),
            )
                .into_response();
        }
    } else if matches!(
        response.status(),
        StatusCode::BAD_REQUEST
            | StatusCode::UNPROCESSABLE_ENTITY
            | StatusCode::UNSUPPORTED_MEDIA_TYPE
    ) {
        return (response.status(),Json(json!({"error":text(locale,"journal.window.facets.experiences.error.finish.request")}))).into_response();
    }
    response
}

async fn status(State(account): State<DashboardAccount>) -> Response {
    run(move || account.status()).await
}

async fn signin(State(account): State<DashboardAccount>, Json(body): Json<SignIn>) -> Response {
    run(move || {
        account
            .begin(body.handle.as_deref(), body.broker_redirect_uri.as_deref())
            .map(|started| serde_json::to_value(started).unwrap_or_else(|_| json!({})))
    })
    .await
}

async fn signin_status(
    State(account): State<DashboardAccount>,
    Path(attempt_id): Path<String>,
    request_locale: Option<axum::Extension<solstone_core_convey_http::coalesce::ResponseLocale>>,
) -> Response {
    use solstone_core_convey_http::window_catalog::{ENGLISH, text};
    let locale = request_locale.map_or(ENGLISH, |l| l.0.0);
    run(move || {
        let mut value = account.signin_status(&attempt_id)?;
        if let Some(key) = value
            .get("error_key")
            .and_then(Value::as_str)
            .map(str::to_owned)
            && let Some(obj) = value.as_object_mut()
        {
            obj.remove("error_key");
            obj.insert("error".into(), json!(text(locale, &key)));
        }
        Ok(value)
    })
    .await
}

async fn signin_finish(
    State(account): State<DashboardAccount>,
    Json(body): Json<SignInFinish>,
) -> Response {
    run(move || account.finish_callback(&body.attempt_id, &body.callback_url)).await
}

async fn signin_cancel(
    State(account): State<DashboardAccount>,
    body: Option<Json<SignInCancel>>,
) -> Response {
    let attempt_id = body.and_then(|Json(b)| b.attempt_id);
    run(move || {
        account
            .cancel_signin(attempt_id.as_deref())
            .map(|()| json!({"ok": true}))
    })
    .await
}

async fn signout(State(account): State<DashboardAccount>) -> Response {
    run(move || account.sign_out().map(|()| json!({"ok": true}))).await
}

pub(crate) fn routes(journal: std::path::PathBuf) -> Router {
    let router = Router::new().route(
        "/app/experiences/static/sharing.js",
        get(|| async { crate::assets::experiences_sharing_js() }),
    );
    let accounts = Router::new()
        .route("/status", get(status))
        .route("/signin", axum::routing::post(signin))
        .route("/signin/status/{attempt_id}", get(signin_status))
        .route("/signin/finish", axum::routing::post(signin_finish))
        .route("/signin/cancel", axum::routing::post(signin_cancel))
        .route("/signout", axum::routing::post(signout))
        .with_state(DashboardAccount::new(journal.clone()));
    let sharing = Router::new()
        .route("/links", get(all_links))
        .route("/links/join", post(join))
        .route("/received", get(received_items))
        .route("/received/{id}/hide", post(hide))
        .route("/received/{id}/unhide", post(unhide))
        .route("/received/{id}/media/{cid}", get(media))
        .route("/links/person", post(person))
        .route("/links/group", post(group))
        .route("/links/{id}", delete(close))
        .route("/links/{id}/leave", post(leave))
        .route("/links/{id}/members", post(add_members))
        .route("/links/{id}/members/{handle}", delete(remove_member))
        .route("/experience/{day}/{exp}/shares", get(all_shares))
        .route("/experience/{day}/{exp}/record", post(record))
        .route(
            "/experience/{day}/{exp}/shares/{link}",
            put(put_share).delete(delete_share),
        )
        .with_state(journal);
    router.nest(
        API,
        accounts
            .merge(sharing)
            .layer(axum::middleware::from_fn(localize)),
    )
}

async fn run(f: impl FnOnce() -> Result<Value, Error> + Send + 'static) -> Response {
    match tokio::task::spawn_blocking(f).await {
        Ok(Ok(body)) => Json(body).into_response(),
        Ok(Err(Error(code, message))) => error_response(
            StatusCode::from_u16(code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
            message,
        ),
        Err(_) => error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "journal.window.facets.experiences.error.finish.request",
        ),
    }
}

#[derive(Deserialize)]
struct Person {
    handle: String,
    share_back: bool,
}
#[derive(Deserialize)]
struct Group {
    name: String,
    handles: Vec<String>,
}
#[derive(Deserialize)]
struct Handles {
    handles: Vec<String>,
}
#[derive(Deserialize)]
struct Facet {
    facet: String,
}
#[derive(Deserialize)]
struct RecordFor {
    facet: String,
    link: Option<String>,
}

#[derive(Default)]
struct Counts {
    sent: std::collections::BTreeMap<String, usize>,
    received: std::collections::BTreeMap<String, usize>,
}

impl Counts {
    fn load(root: &FsPath) -> Result<Self, Error> {
        let mut counts = Self::default();
        for s in shares::list(root)? {
            if s.is_live_sent() {
                *counts.sent.entry(s.link_id).or_default() += 1;
            }
        }
        let visibility = received::Visibility::load(root).map_err(receive_error)?;
        for i in received::list(root).map_err(receive_error)? {
            if !i.hidden && visibility.allows(&i) {
                *counts.received.entry(i.link_id).or_default() += 1;
            }
        }
        Ok(counts)
    }

    fn view(&self, link: &Link) -> Value {
        let mut out = json!({"id":link.id,"kind":link.kind,"name":link.name,"handle":link.handle,"role":link.role,
            "members":link.members,"invited_at":link.invited_at,
            "sent":self.sent.get(&link.id).copied().unwrap_or_default(),
            "received":self.received.get(&link.id).copied().unwrap_or_default()});
        if link.role == "authority" {
            out["invite"] = invite(link);
        }
        out
    }
}

fn invite(link: &Link) -> Value {
    json!({"space_ref":link.space,"url":format!("https://solstone.app/join#{}",link.space)})
}
fn view(root: &FsPath, l: &Link) -> Result<Value, Error> {
    Ok(Counts::load(root)?.view(l))
}
fn created(root: &FsPath, l: Link) -> Result<Value, Error> {
    let inv = invite(&l);
    Ok(json!({"link":view(root,&l)?,"invite":inv}))
}

async fn all_links(State(root): State<PathBuf>) -> Response {
    run(move || {
        let counts = Counts::load(&root)?;
        let links = links::list(&root)?
            .iter()
            .filter(|l| !l.pending)
            .map(|l| counts.view(l))
            .collect::<Vec<_>>();
        Ok(json!({"links":links}))
    })
    .await
}
async fn person(State(root): State<PathBuf>, Json(p): Json<Person>) -> Response {
    run(move || {
        created(
            &root,
            links::create(&root, None, &[p.handle], p.share_back)?,
        )
    })
    .await
}
async fn group(State(root): State<PathBuf>, Json(g): Json<Group>) -> Response {
    run(move || {
        created(
            &root,
            links::create(&root, Some(&g.name), &g.handles, true)?,
        )
    })
    .await
}
async fn add_members(
    State(root): State<PathBuf>,
    Path(id): Path<String>,
    Json(p): Json<Handles>,
) -> Response {
    run(move || Ok(json!({"link":view(&root,&links::edit_members(&root,&id,&p.handles,false)?)?})))
        .await
}
async fn remove_member(
    State(root): State<PathBuf>,
    Path((id, handle)): Path<(String, String)>,
) -> Response {
    run(move || Ok(json!({"link":view(&root,&links::edit_members(&root,&id,&[handle],true)?)?})))
        .await
}
async fn close(State(root): State<PathBuf>, Path(id): Path<String>) -> Response {
    run(move || links::close(&root, &id, false).map(|()| json!({"ok":true}))).await
}
async fn leave(State(root): State<PathBuf>, Path(id): Path<String>) -> Response {
    run(move || links::close(&root, &id, true).map(|()| json!({"ok":true}))).await
}
async fn all_shares(
    State(root): State<PathBuf>,
    Path((anchor_day, exp_id)): Path<(String, String)>,
    Query(q): Query<Facet>,
) -> Response {
    run(move || {
        let address = Address {
            facet: q.facet,
            anchor_day,
            exp_id,
        };
        Ok(json!({"shares":shares::views(&root,&address)?}))
    })
    .await
}
async fn put_share(
    State(root): State<PathBuf>,
    Path((anchor_day, exp_id, id)): Path<(String, String, String)>,
    Query(q): Query<Facet>,
    Json(choice): Json<Selection>,
) -> Response {
    run(move || {
        Ok(json!({
            "share": shares::put(
                &root,
                Address {
                    facet: q.facet,
                    anchor_day,
                    exp_id,
                },
                &id,
                choice,
            )?
        }))
    })
    .await
}
async fn record(
    State(root): State<PathBuf>,
    Path((anchor_day, exp_id)): Path<(String, String)>,
    Query(q): Query<RecordFor>,
    Json(choice): Json<Selection>,
) -> Response {
    run(move || {
        let address = Address {
            facet: q.facet,
            anchor_day,
            exp_id,
        };
        Ok(json!({"record": shares::record(&root, address, q.link.as_deref(), choice)?}))
    })
    .await
}
async fn delete_share(
    State(root): State<PathBuf>,
    Path((anchor_day, exp_id, id)): Path<(String, String, String)>,
    Query(q): Query<Facet>,
) -> Response {
    run(move || {
        shares::delete(
            &root,
            &Address {
                facet: q.facet,
                anchor_day,
                exp_id,
            },
            &id,
        )
        .map(|()| json!({"ok":true}))
    })
    .await
}

#[derive(Deserialize)]
struct Join {
    space_ref: String,
}
#[derive(Deserialize)]
struct Page {
    limit: Option<usize>,
    before: Option<String>,
}

use solstone_core_social_memory::{
    received::{self, ReceivedExperience},
    sync,
};

async fn join(State(root): State<PathBuf>, Json(body): Json<Join>) -> Response {
    run(move || Ok(json!({"link":view(&root,&sync::join(&root,&body.space_ref)?)?}))).await
}

fn receive_error(_: std::io::Error) -> Error {
    Error(
        500,
        "journal.window.facets.experiences.error.read.received.memories",
    )
}

fn clock_fields(record: &Value) -> Value {
    json!({"started_at":record["startedAt"],"ended_at":record["endedAt"],"summary":record["summary"],"title":record["title"]})
}

fn received_view(root: &FsPath, item: &ReceivedExperience, link: &Link) -> Value {
    let v = &item.record;
    let mut out = clock_fields(v);
    let id = item.id();
    out["id"] = id.clone().into();
    out["link_id"] = item.link_id.clone().into();
    out["by"] = json!({"name":item.author.name.as_deref().unwrap_or(&item.author.handle),"handle":item.author.handle});
    if link.kind == "group" {
        out["group"] = link.name.clone().into();
    }
    out["timezone"] = v["timezone"].clone();
    for group in ["people", "about"] {
        out[group] = json!(
            v[group]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| p["name"].as_str())
                .collect::<Vec<_>>()
        );
    }
    // Where it happened, by name alone: any other kind of location is left out.
    out["locations"] = json!(
        v["locations"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|place| place["$type"] == "app.solstone.memory.defs#placeName")
            .filter_map(|place| place["name"].as_str())
            .filter(|name| !name.trim().is_empty())
            .collect::<Vec<_>>()
    );
    out["moments"] = json!(
        v["moments"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|m| {
                let mut moment = clock_fields(m);
                moment["media"] = json!(
                    m["media"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|m| m["$type"] == "app.solstone.memory.defs#image")
                        .map(|image| {
                            let url = image["blob"]["ref"]["$link"].as_str().and_then(|cid| {
                                sync::blob_path(&item.space, cid)
                                    .filter(|p| root.join(p).is_file())
                                    .map(|_| format!("{API}/received/{id}/media/{cid}"))
                            });
                            json!({"alt":image["alt"],"url":url})
                        })
                        .collect::<Vec<_>>()
                );
                moment
            })
            .collect::<Vec<_>>()
    );
    out["made_from"] = json!(
        v["activities"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| {
                let mut activity = clock_fields(a);
                activity["segments"] = json!(
                    a["segments"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(clock_fields)
                        .collect::<Vec<_>>()
                );
                activity
            })
            .collect::<Vec<_>>()
    );
    out
}

async fn received_items(State(root): State<PathBuf>, Query(page): Query<Page>) -> Response {
    run(move||{
        let links=links::list(&root)?;
        let mut items=received::list(&root).map_err(receive_error)?;
        let visibility=received::Visibility::load(&root).map_err(receive_error)?;
        items.retain(|i|!i.hidden && visibility.allows(i));
        items.sort_by_cached_key(|i|std::cmp::Reverse((i.record["startedAt"].as_str().and_then(|s|s.parse::<jiff::Timestamp>().ok()),i.id())));
        let start = match page.before.as_deref().filter(|s| !s.is_empty()) {
            Some(id) => items
                .iter()
                .position(|i| i.id() == id)
                .map(|n| n + 1)
                .ok_or(Error(
                    400,
                    "journal.window.facets.experiences.error.page.shared.memories.no.longer.available",
                ))?,
            None => 0,
        };
        let rows=items.iter().skip(start).take(page.limit.unwrap_or(30).clamp(1,100)).filter_map(|i|links.iter().find(|l|l.id==i.link_id)
            .map(|link|received_view(&root,i,link))).collect::<Vec<_>>();
        Ok(json!({"items":rows,"access_lost":links.iter().filter(|l|l.access_lost).map(|l|&l.id).collect::<Vec<_>>()}))
    }).await
}

async fn hide(State(root): State<PathBuf>, Path(id): Path<String>) -> Response {
    visibility(root, id, true).await
}
async fn unhide(State(root): State<PathBuf>, Path(id): Path<String>) -> Response {
    visibility(root, id, false).await
}
async fn visibility(root: PathBuf, id: String, hidden: bool) -> Response {
    run(move || {
        let found = match received::load(&root, &id) {
            Ok(Some(_)) => true,
            Ok(None) => false,
            Err(err) if err.kind() == std::io::ErrorKind::InvalidData => false,
            Err(err) => return Err(receive_error(err)),
        };
        if !found {
            return Err(Error(
                404,
                "journal.window.facets.experiences.error.find.shared.memory",
            ));
        }
        received::set_hidden(&root, &id, hidden).map_err(receive_error)?;
        Ok(json!({"ok":true}))
    })
    .await
}
async fn media(State(root): State<PathBuf>, Path((id, cid)): Path<(String, String)>) -> Response {
    let result = tokio::task::spawn_blocking(move || {
        let item = received::load(&root, &id).ok()??;
        if item.hidden
            || !received::Visibility::load(&root).ok()?.allows(&item)
            || !sync::images(&item.record).any(|m| m["blob"]["ref"]["$link"] == cid)
        {
            return None;
        }
        let path = sync::blob_path(&item.space, &cid)?;
        let handle = solstone_core_journal_io::JournalRoot::open(&root).ok()?;
        let bytes = solstone_core_journal_io::read_relative_file_bounded(&handle, &path, 5_000_000)
            .ok()??
            .bytes;
        if !sync::matches_blob(&cid, &bytes) {
            return None;
        }
        let mime = if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            "image/jpeg"
        } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            "image/png"
        } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
            "image/webp"
        } else {
            return None;
        };
        Some(
            (
                [
                    ("content-type", mime),
                    ("content-security-policy", "default-src 'none'; sandbox"),
                    ("x-content-type-options", "nosniff"),
                    ("cache-control", "private, no-store"),
                ],
                bytes,
            )
                .into_response(),
        )
    })
    .await;
    result.ok().flatten().unwrap_or_else(|| {
        error_response(
            StatusCode::NOT_FOUND,
            "journal.window.facets.experiences.error.photo.available",
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, header},
    };
    use tower::ServiceExt;

    fn app() -> (tempfile::TempDir, Router) {
        let dir = tempfile::TempDir::new().expect("journal");
        let router = crate::routes(dir.path().to_path_buf(), crate::Clock::owner(dir.path()));
        (dir, router)
    }

    async fn call(router: &Router, method: &str, uri: &str) -> (StatusCode, String, Vec<u8>) {
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("x-solstone-actor", "owner")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(if method == "GET" { "" } else { "{}" }))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_owned();
        let body = to_bytes(response.into_body(), 4 * 1024 * 1024)
            .await
            .expect("body")
            .to_vec();
        (status, content_type, body)
    }

    #[tokio::test]
    async fn fresh_journal_is_signed_out_with_empty_links_and_received_memories() {
        let (_dir, router) = app();
        for (path, expected) in [
            ("status", json!({"built":true,"signed_in":false})),
            ("links", json!({"links":[]})),
            ("received", json!({"items":[],"access_lost":[]})),
        ] {
            let (status, _, body) = call(&router, "GET", &format!("{API}/{path}")).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), expected);
        }
    }

    #[test]
    fn a_received_experience_names_where_it_happened_apart_from_what_it_was_about() {
        let item: ReceivedExperience = serde_json::from_value(json!({
            "author":{"did":"did:plc:sender","handle":"sender.test"},
            "space":"at:space/did:plc:authority/app.solstone.memory.shared/3n2wamhgx6k2n",
            "link_id":"link-one","cid":"unread","rkey":"3n2wamhgx6k2o","hidden":false,
            "record":{"$type":"app.solstone.memory.experience",
                "startedAt":"2026-11-20T12:00:00Z","createdAt":"2026-11-20T12:00:00Z",
                "about":[{"name":"Mantua"}],
                "locations":[
                    {"$type":"app.solstone.memory.defs#placeName","name":"Friar's Coffee"},
                    {"$type":"app.solstone.memory.defs#later","name":"Elsewhere","latitude":"1"},
                    {"$type":"app.solstone.memory.defs#placeName","name":" "}
                ]}
        }))
        .unwrap();
        let link: Link = serde_json::from_value(json!({"id":"link-one","account":"did:plc:owner","space":item.space,"kind":"group","name":"Garden","role":"writer","members":[],"pending":false})).unwrap();
        let view = received_view(FsPath::new("/nonexistent"), &item, &link);
        assert_eq!(view["locations"], json!(["Friar's Coffee"]));
        assert_eq!(view["about"], json!(["Mantua"]));
    }

    #[tokio::test]
    async fn local_hide_and_restore_are_visible_on_the_received_route() {
        let (dir, router) = app();
        let item:ReceivedExperience=serde_json::from_value(json!({
            "author":{"did":"did:plc:sender","handle":"sender.test"},
            "space":"at:space/did:plc:authority/app.solstone.memory.shared/3n2wamhgx6k2n",
            "link_id":"link-one","cid":"bafyreigzgrhazmmij5kv2t4g5mbs3z2dpuufjvbf3ix7e4liphntcntog4",
            "rkey":"3n2wamhgx6k2o","hidden":false,
            "record":{"$type":"app.solstone.memory.experience","startedAt":"2026-11-20T12:00:00Z","createdAt":"2026-11-20T12:00:00Z","futureField":{"foo":"bar"}}
        })).unwrap();
        received::store_verified(dir.path(), &item).unwrap();
        let visible = || async {
            let (status, _, body) = call(&router, "GET", &format!("{API}/received")).await;
            assert_eq!(status, StatusCode::OK);
            serde_json::from_slice::<Value>(&body).unwrap()["items"]
                .as_array()
                .unwrap()
                .len()
        };
        assert_eq!(visible().await, 0);
        let link = json!({"id":item.link_id,"account":"did:plc:owner","space":item.space,"kind":"group","name":"Garden","role":"writer","members":[],"pending":false});
        std::fs::write(
            dir.path().join("social/links.json"),
            serde_json::to_vec(&json!([link])).unwrap(),
        )
        .unwrap();
        assert_eq!(visible().await, 1);
        for (action, count) in [("hide", 0), ("unhide", 1)] {
            let (status, _, _) = call(
                &router,
                "POST",
                &format!("{API}/received/{}/{action}", item.id()),
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(visible().await, count);
        }
        let (status, _, body) = call(&router, "POST", &format!("{API}/links/join")).await;
        assert!(status.is_client_error());
        let body: Value = serde_json::from_slice(&body).unwrap();
        assert!(
            !body["error"]
                .as_str()
                .unwrap()
                .starts_with("journal.window.")
        );
        let (status, _, _) = call(
            &router,
            "GET",
            &format!("{API}/received/{}/media/absent", item.id()),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        // Malformed received ID returns 404, not 500; empty before cursor returns 200.
        let (status, _, _) = call(&router, "POST", &format!("{API}/received/bad-id/hide")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let (status, _, _) = call(&router, "GET", &format!("{API}/received?before=")).await;
        assert_eq!(status, StatusCode::OK);

        // Mutations without x-solstone-actor: owner are refused with 403.
        let forbidden = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("{API}/received/{}/hide", item.id()))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from("{}"))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(forbidden.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn the_sharing_script_is_served_and_the_page_loads_it_first() {
        let (_dir, router) = app();
        let (status, content_type, script) =
            call(&router, "GET", "/app/experiences/static/sharing.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(
            content_type.starts_with("text/javascript"),
            "{content_type}"
        );
        assert!(!script.is_empty());

        let (status, _, page) = call(&router, "GET", "/app/experiences/workspace").await;
        assert_eq!(status, StatusCode::OK);
        let page = String::from_utf8(page).expect("page is UTF-8");
        let tag = page
            .find("<script src=\"/app/experiences/static/sharing.js\"></script>")
            .expect("the page loads the sharing script");
        let own = page.find("\n<script>\n").expect("the page's own script");
        assert!(tag < own, "the sharing script loads before the page's own");

        // The dashboard serves the same bytes it hashed.
        let record =
            solstone_core_convey_shell::assets::record("/app/experiences/static/sharing.js")
                .expect("the dashboard records the sharing script");
        assert!(record.hashed.is_some());
        let page_record = solstone_core_convey_shell::assets::record("/app/experiences/workspace")
            .expect("the dashboard records the page");
        assert_eq!(page_record.byte_len, page.len());
    }

    #[tokio::test]
    async fn signin_broker_routes_validate_inputs_and_enforce_owner_actor() {
        let (_dir, router) = app();

        let (status, _, body) = call(
            &router,
            "GET",
            "/app/experiences/api/social/signin/status/unknown",
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let value: serde_json::Value = serde_json::from_slice(&body).expect("status JSON");
        assert_eq!(value["state"], "expired");

        let bad_redirect = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/app/experiences/api/social/signin")
                    .header("x-solstone-actor", "owner")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"broker_redirect_uri":"https://evil.example/callback"}"#,
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(bad_redirect.status(), StatusCode::BAD_REQUEST);

        let unauth_cancel = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/app/experiences/api/social/signin/cancel")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from("{}"))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(unauth_cancel.status(), StatusCode::FORBIDDEN);

        let (status, _, body) =
            call(&router, "POST", "/app/experiences/api/social/signin/cancel").await;
        assert_eq!(status, StatusCode::OK);
        let value: serde_json::Value = serde_json::from_slice(&body).expect("cancel JSON");
        assert_eq!(value["ok"], true);
    }

    #[tokio::test]
    async fn shares_route_exposes_pending_review_contract_and_rejects_future_reviewed_revision() {
        use solstone_core_facets::{
            ActivityRef, ComposedExperienceUpdate, ExperienceMoment, append_activity_record,
            apply_composed_experience, create_facet, upsert_detected_experience,
        };

        let (dir, router) = app();
        let root = dir.path();
        create_facet(
            root, "personal", "Personal", "Personal", "#6366f1", "p", None,
        )
        .unwrap();
        for (id, title, seg) in [
            ("act_one", "Coffee", "090000_1800"),
            ("act_two", "Errand", "110000_1800"),
        ] {
            let mut row = serde_json::Map::new();
            row.insert("id".into(), json!(id));
            row.insert("stream".into(), json!("watch"));
            row.insert("activity".into(), json!("social"));
            row.insert("title".into(), json!(title));
            row.insert("description".into(), json!(""));
            row.insert("segments".into(), json!([seg]));
            let _ = append_activity_record(root, "personal", "20261120", row).unwrap();
            std::fs::create_dir_all(root.join("chronicle/20261120/watch").join(seg)).unwrap();
        }
        let a1 = ActivityRef {
            day: "20261120".into(),
            stream: "watch".into(),
            id: "act_one".into(),
            facet: None,
        };
        let a2 = ActivityRef {
            day: "20261120".into(),
            stream: "watch".into(),
            id: "act_two".into(),
            facet: None,
        };
        let exp = upsert_detected_experience(
            root,
            "personal",
            "20261120",
            None,
            "Coffee",
            None,
            vec![a1.clone()],
            "2026-11-20T09:00:00",
            "2026-11-20T09:30:00",
            "2026-11-20T10:00:00Z",
        )
        .unwrap()
        .unwrap();

        std::fs::create_dir_all(root.join("social/sent")).unwrap();
        std::fs::write(
            root.join("social/links.json"),
            serde_json::to_vec(&json!([{
                "id": "link-1",
                "account": "did:plc:owner",
                "space": "at:space/did:plc:owner/app.solstone.memory.shared/3n2wamhgx6k2a",
                "kind": "person",
                "name": "alice.test",
                "handle": "alice.test",
                "role": "authority",
                "members": [],
                "invited_at": null,
                "pending": false
            }]))
            .unwrap(),
        )
        .unwrap();
        std::fs::write(
            root.join("social/sent/experience-shares.json"),
            serde_json::to_vec(&json!([{
                "address": {"facet": "personal", "anchor_day": "20261120", "exp_id": exp.id},
                "link_id": "link-1",
                "rkey": "3n2wamhgx6k2o",
                "tier": "full",
                "mask": {},
                "approved": {"activities": [], "segments": {}},
                "created_at": "2026-11-20T10:00:00Z",
                "updated_at": "2026-11-20T10:00:00Z",
                "state": "up_to_date",
                "digest": "abc",
                "remove": false,
                "reviewed_revision": 0
            }]))
            .unwrap(),
        )
        .unwrap();

        // Detection adds a2 and detection-triggered recompose adds m2.
        upsert_detected_experience(
            root,
            "personal",
            "20261120",
            Some(&exp.id),
            "Coffee",
            None,
            vec![a1.clone(), a2.clone()],
            "2026-11-20T09:00:00",
            "2026-11-20T11:30:00",
            "2026-11-20T12:00:00Z",
        )
        .unwrap()
        .unwrap();
        apply_composed_experience(
            root,
            &solstone_core_facets::get_experience(root, "personal", "20261120", &exp.id)
                .unwrap()
                .unwrap(),
            ComposedExperienceUpdate {
                title: "Coffee and Errand".into(),
                summary: "Went for coffee and ran an errand.".into(),
                locations: vec![],
                entity_refs: vec![],
                moments: vec![ExperienceMoment {
                    id: "m2".into(),
                    started_at: "2026-11-20T11:00:00".into(),
                    ended_at: "2026-11-20T11:30:00".into(),
                    summary: "Ran an errand.".into(),
                    activity_refs: vec![a2.clone()],
                    segment_refs: vec![],
                    media_refs: vec![],
                }],
                started_at: None,
                ended_at: None,
            },
            "2026-11-20T12:01:00Z",
        )
        .unwrap()
        .unwrap();

        let (status, _, body) = call(
            &router,
            "GET",
            &format!("{API}/experience/20261120/{}/shares?facet=personal", exp.id),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let parsed: Value = serde_json::from_slice(&body).unwrap();
        let share = &parsed["shares"][0];
        assert_eq!(share["link_id"], "link-1");
        assert_eq!(share["revision"], 2);
        assert_eq!(share["pending"]["since_revision"], 0);
        assert_eq!(share["pending"]["activities"][0]["ref"]["id"], "act_two");
        assert_eq!(share["pending"]["activities"][0]["title"], "Errand");
        // Written at revision 2, so no earlier moment can have had its id.
        assert_eq!(share["pending"]["moments"][0]["id"], "m2_1");
        assert_eq!(share["pending"]["moments"][0]["summary"], "Ran an errand.");

        let version = share["share_version"].as_str().unwrap();
        let stored = root.join("social/sent/experience-shares.json");
        let before = std::fs::read(&stored).unwrap();
        for (method, path) in [
            ("PUT", "shares/link-1?facet=personal"),
            ("POST", "record?facet=personal&link=link-1"),
        ] {
            for (seen, code) in [
                (None, StatusCode::PRECONDITION_REQUIRED),
                (Some("new"), StatusCode::PRECONDITION_FAILED),
                (Some(version), StatusCode::PRECONDITION_REQUIRED),
            ] {
                let mut choice = json!({"tier":"full","mask":{}});
                if let Some(token) = seen {
                    choice["share_version"] = token.into();
                }
                let response = router
                    .clone()
                    .oneshot(
                        Request::builder()
                            .method(method)
                            .uri(format!("{API}/experience/20261120/{}/{path}", exp.id))
                            .header("x-solstone-actor", "owner")
                            .header(header::CONTENT_TYPE, "application/json")
                            .body(Body::from(choice.to_string()))
                            .unwrap(),
                    )
                    .await
                    .unwrap();
                assert_eq!(response.status(), code);
                let body = axum::body::to_bytes(response.into_body(), 8192)
                    .await
                    .unwrap();
                let error: Value = serde_json::from_slice(&body).unwrap();
                assert!(!error["error"].as_str().unwrap().is_empty());
                assert_eq!(std::fs::read(&stored).unwrap(), before);
            }
        }
        // A future reviewed_revision beyond the current experience revision is rejected with 409.
        let future_put = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!(
                        "{API}/experience/20261120/{}/shares/link-1?facet=personal",
                        exp.id
                    ))
                    .header("x-solstone-actor", "owner")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        json!({"tier":"full","mask":{},"listed":[],"reviewed_revision":999,"share_version":version}).to_string(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(future_put.status(), StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn links_route_includes_invite_for_authority_links_only() {
        let (dir, router) = app();
        let root = dir.path();
        std::fs::create_dir_all(root.join("social")).unwrap();
        let authority_space = "at:space/did:plc:owner/app.solstone.memory.shared/3n2wamhgx6k2a";
        let member_space = "at:space/did:plc:other/app.solstone.memory.shared/3n2wamhgx6k2b";
        std::fs::write(
            root.join("social/links.json"),
            serde_json::to_vec(&json!([
                {
                    "id": "link-auth",
                    "account": "did:plc:owner",
                    "space": authority_space,
                    "kind": "group",
                    "name": "Trail club",
                    "handle": null,
                    "role": "authority",
                    "members": [],
                    "invited_at": "2026-11-20T10:00:00Z",
                    "pending": false
                },
                {
                    "id": "link-member",
                    "account": "did:plc:owner",
                    "space": member_space,
                    "kind": "person",
                    "name": "bob.test",
                    "handle": "bob.test",
                    "role": "writer",
                    "members": [],
                    "invited_at": null,
                    "pending": false
                }
            ]))
            .unwrap(),
        )
        .unwrap();

        let (status, _, body) = call(&router, "GET", &format!("{API}/links")).await;
        assert_eq!(status, StatusCode::OK);
        let parsed: Value = serde_json::from_slice(&body).unwrap();
        let links = parsed["links"].as_array().unwrap();
        assert_eq!(links.len(), 2);
        let auth = links.iter().find(|l| l["id"] == "link-auth").unwrap();
        assert_eq!(auth["invite"]["space_ref"], authority_space);
        assert_eq!(
            auth["invite"]["url"],
            format!("https://solstone.app/join#{authority_space}")
        );
        let member = links.iter().find(|l| l["id"] == "link-member").unwrap();
        assert!(member.get("invite").is_none());
    }
}
