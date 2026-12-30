// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::PathBuf;

use axum::{
    Extension, Json, Router,
    body::Body,
    extract::RawQuery,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_convey_http::window_catalog::{redirect_body, response_locale};
use solstone_core_home::HomeContext;
use solstone_core_home::first_minutes::SetupProgressReader;

mod assets;
mod clock;
mod language_note;
mod removals;
mod week;

pub use clock::Clock;

/// Router-owned search check shared with the navigation badge.
pub type SearchProblemReader =
    std::sync::Arc<dyn Fn(jiff::Timestamp, &'static str) -> Option<String> + Send + Sync>;

pub fn routes_with_backup_deps(
    deps: solstone_core_backup_web::BackupWebDeps,
    clock: Clock,
    is_moment: fn(&str) -> bool,
) -> Router {
    routes_with_backup_deps_and_speech(
        deps,
        clock,
        is_moment,
        solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
    )
}

pub fn routes_with_backup_deps_and_speech(
    deps: solstone_core_backup_web::BackupWebDeps,
    clock: Clock,
    is_moment: fn(&str) -> bool,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
) -> Router {
    routes_with_speech(deps.journal_root.clone(), clock, is_moment, catalog).layer(Extension(deps))
}

pub fn routes(journal_root: PathBuf, clock: Clock, is_moment: fn(&str) -> bool) -> Router {
    routes_with_speech(
        journal_root,
        clock,
        is_moment,
        solstone_core_journal_config::speech_language::ReleaseCatalog::default(),
    )
}

pub fn routes_with_speech(
    journal_root: PathBuf,
    clock: Clock,
    is_moment: fn(&str) -> bool,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
) -> Router {
    let pulse_root = journal_root.clone();
    let pulse_clock = clock.clone();
    let pulse_catalog = catalog;
    let first_minutes_root = journal_root.clone();
    let first_minutes_clock = clock.clone();
    let briefing_root = journal_root.clone();
    let removal_clock = clock.clone();
    let week_shell_root = journal_root.clone();
    let week_api_root = journal_root.clone();
    let week_api_clock = clock.clone();
    let week_leave_out_root = journal_root.clone();
    let week_leave_out_clock = clock.clone();
    Router::new()
        .route("/app/home/", get(assets::shell))
        .route("/app/home", get(shell_redirect))
        .route("/app/home/originals/", get(assets::shell))
        .route("/app/home/workspace", get(assets::workspace))
        .route("/app/home/static/home.js", get(assets::home_js))
        .route("/app/home/static/removals.js", get(assets::removals_js))
        .route("/app/home/static/week.js", get(assets::week_js))
        .route("/app/home/static/week.css", get(assets::week_css))
        .route(
            "/app/home/week/{week}",
            get(move |week: axum::extract::Path<String>, locale: Option<Extension<ResponseLocale>>| {
                week::week_shell(week, week_shell_root.clone(), response_locale(locale))
            }),
        )
        .route(
            "/app/home/api/week/{week}",
            get(move |week: axum::extract::Path<String>, locale: Option<Extension<ResponseLocale>>| {
                week::week_api(
                    week,
                    week_api_root.clone(),
                    week_api_clock.clone(),
                    is_moment,
                    response_locale(locale),
                )
            }),
        )
        .route(
            "/app/home/api/week/{week}/leave-out",
            post(
                move |week: axum::extract::Path<String>, locale: Option<Extension<ResponseLocale>>, req: Json<week::LeaveOutRequest>| {
                    week::week_leave_out(
                        week,
                        week_leave_out_root.clone(),
                        week_leave_out_clock.clone(),
                        is_moment,
                        response_locale(locale),
                        req,
                    )
                },
            ),
        )
        .route("/app/home/api/language-note", axum::routing::put(language_note::dismiss))
        .route("/app/home/api/removals", get(removals::list))
        .route("/app/home/api/removals/group", get(removals::group))
        .route("/app/home/api/removals/review", post(removals::review))
        .route("/app/home/api/removals/selection", post(removals::selection))
        .route("/app/home/api/approve", post(removals::approve))
        .route(
            "/app/home/api/approve/{generation}",
            get(removals::approval_status),
        )
        .route(
            "/app/home/api/approve/{generation}/cancel",
            post(removals::cancel_approval).layer(axum::extract::DefaultBodyLimit::max(1024)),
        )
        .route("/app/home/api/decline", post(removals::decline))
        .route("/app/home/api/recover", post(removals::recover))
        .route(
            "/app/home/api/pulse",
            get(
                move |RawQuery(query): RawQuery,
                      locale: Option<Extension<ResponseLocale>>,
                      search: Option<Extension<SearchProblemReader>>,
                      deps: Option<Extension<solstone_core_backup_web::BackupWebDeps>>| {
                    pulse(
                        pulse_root.clone(),
                        pulse_clock.clone(),
                        pulse_catalog.clone(),
                        query,
                        deps.map(|Extension(deps)| deps),
                        search.map(|Extension(reader)| reader),
                        response_locale(locale),
                    )
                },
            ),
        )
        .route(
            "/app/home/api/first-minutes",
            get(
                move |basis: Option<Extension<AccessBasis>>,
                      setup_reader: Option<Extension<SetupProgressReader>>,
                      locale: Option<Extension<ResponseLocale>>| {
                    first_minutes(
                        first_minutes_root.clone(),
                        first_minutes_clock.clone(),
                        basis.map(|Extension(basis)| basis),
                        setup_reader.map(|Extension(reader)| reader),
                        response_locale(locale),
                    )
                },
            ),
        )
        .route(
            "/app/home/api/briefing",
            get(move |RawQuery(query): RawQuery, locale: Option<Extension<ResponseLocale>>| {
                briefing(briefing_root.clone(), clock.clone(), query, response_locale(locale))
            }),
        )
        .layer(Extension(removal_clock))
        .with_state(journal_root)
}

async fn first_minutes(
    journal_root: PathBuf,
    clock: Clock,
    basis: Option<AccessBasis>,
    setup_reader: Option<SetupProgressReader>,
    locale: &'static str,
) -> Response {
    let now = clock.now();
    // Setup actions answer only on the journal's own computer, the same rule
    // `/init/api/action` applies; a linked device sees progress and no action.
    let setup_actions = matches!(basis, Some(AccessBasis::Localhost));
    spawn_blocking_response(OwnerReadRole::HomeFirstMinutes, move || {
        let context = solstone_core_home::HomeContext::new(journal_root, now).with_locale(locale);
        let value = match setup_reader {
            Some(reader) => solstone_core_home::first_minutes::read_first_minutes_with(
                &context,
                setup_actions,
                |journal| reader(journal),
            ),
            None => solstone_core_home::first_minutes::read_first_minutes(&context, setup_actions),
        };
        Json(value).into_response()
    })
    .await
}

#[allow(clippy::too_many_arguments)]
async fn pulse(
    journal_root: PathBuf,
    clock: Clock,
    catalog: solstone_core_journal_config::speech_language::ReleaseCatalog,
    query: Option<String>,
    backup: Option<solstone_core_backup_web::BackupWebDeps>,
    search: Option<SearchProblemReader>,
    locale: &'static str,
) -> Response {
    let now = clock.now();
    spawn_blocking_response(OwnerReadRole::HomePulse, move || {
        let originals_total = removals::originals_total(&journal_root);
        let facets = home_facet_marks(&journal_root);
        let language_note = language_note::pulse_value_with(&journal_root, locale, &catalog);
        let context = HomeContext::new(journal_root, now).with_locale(locale);
        let account_time = requested_account_time(&context, query.as_deref());
        let mut payload = match search {
            Some(reader) => {
                let issue =
                    reader(now, locale).map(solstone_core_home::health_glance::search_issue);
                solstone_core_home::pulse::pulse_payload_with_search(&context, account_time, issue)
            }
            None => solstone_core_home::pulse::pulse_payload_at(&context, account_time),
        };
        payload["originals_total"] = originals_total;
        payload["facets"] = facets;
        payload["language_note"] = language_note;
        if let Some(deps) = backup {
            payload["backup"] = solstone_core_backup_web::home_backup_observation(&deps);
        }
        Json(payload).into_response()
    })
    .await
}

fn home_facet_marks(journal_root: &std::path::Path) -> serde_json::Value {
    let mut map = serde_json::Map::new();
    for name in solstone_core_facets::list_declared_facet_names(journal_root).unwrap_or_default() {
        if let Ok(Some(d)) = solstone_core_facets::observe_facet_declaration(journal_root, &name) {
            let title = if d.title.trim().is_empty() {
                name.clone()
            } else {
                d.title
            };
            let icon = d.icon.as_deref().unwrap_or("");
            map.insert(
                name,
                serde_json::json!({
                    "title": title,
                    "color": d.color,
                    "emoji": d.emoji,
                    "icon": icon,
                    "icon_svg": solstone_core_convey_http::icons::svg(d.icon.as_deref()),
                    "muted": d.muted.unwrap_or(false),
                }),
            );
        }
    }
    serde_json::Value::Object(map)
}

async fn briefing(
    journal_root: PathBuf,
    clock: Clock,
    query: Option<String>,
    locale: &'static str,
) -> Response {
    let now = clock.now();
    spawn_blocking_response(OwnerReadRole::HomeBriefing, move || {
        let context = HomeContext::new(journal_root, now).with_locale(locale);
        let account_time = requested_account_time(&context, query.as_deref());
        Json(solstone_core_home::pulse::briefing_payload_at(
            &context,
            account_time,
        ))
        .into_response()
    })
    .await
}

fn requested_account_time(context: &HomeContext, query: Option<&str>) -> Option<jiff::Timestamp> {
    // The Home fragment sends one literal wall time in the journal's zone.
    const FORMAT: &str = "%Y-%m-%dT%H:%M";
    let value = query?.strip_prefix("today=")?;
    if value.len() != 16 {
        return None;
    }
    let wall_time = jiff::civil::DateTime::strptime(FORMAT, value).ok()?;
    if wall_time.strftime(FORMAT).to_string() != value {
        return None;
    }
    let instant = solstone_core_time::from_local(context.zone(), wall_time)
        .single()?
        .timestamp();
    (instant <= context.now_utc).then_some(instant)
}

async fn shell_redirect(locale: Option<Extension<ResponseLocale>>) -> Response {
    let location = "/app/home/";
    Response::builder()
        .status(StatusCode::PERMANENT_REDIRECT)
        .header(header::LOCATION, location)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(redirect_body(location, response_locale(locale))))
        .expect("redirect response builds")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use axum::{
        Router,
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use serde_json::{Value, json};
    use tempfile::TempDir;
    use tower::ServiceExt;

    fn established_root() -> TempDir {
        let root = TempDir::new().expect("temporary journal");
        fs::create_dir_all(root.path().join("config")).expect("config directory");
        fs::write(
            root.path().join("config/journal.json"),
            br#"{"setup":{"completed_at":1700000000000}}"#,
        )
        .expect("established config");
        root
    }

    fn corrupt_root() -> TempDir {
        let root = TempDir::new().expect("temporary journal");
        fs::create_dir_all(root.path().join("config")).expect("config directory");
        fs::write(
            root.path().join("config/journal.json"),
            b"{\"setup\":{\"completed_at\":1",
        )
        .expect("corrupt config");
        root
    }

    fn shell_router(root: &Path) -> Router {
        solstone_core_convey_shell::router(root.to_path_buf())
    }

    fn copy_tree(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).expect("destination creates");
        for entry in fs::read_dir(source).expect("source reads") {
            let entry = entry.expect("directory entry");
            let target = destination.join(entry.file_name());
            let kind = entry.file_type().expect("entry type");
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).expect("file copies");
            }
        }
    }

    fn seed_client_activity(
        root: &Path,
        last_seen_at: &str,
        last_accepted_ingest_at: Option<&str>,
    ) {
        fs::create_dir_all(root.join("link")).expect("link directory");
        fs::write(
            root.join("link/authorized_clients.json"),
            r#"[{"fingerprint":"cid","device_label":"desk","paired_at":"2026-01-01T00:00:00Z","instance_id":"instance","kind":"cert"}]"#,
        )
        .expect("authorized client");
        let mut activity = json!({"cid": {"last_seen_at": last_seen_at}});
        if let Some(last_accepted_ingest_at) = last_accepted_ingest_at {
            activity["cid"]["last_accepted_ingest_at"] = last_accepted_ingest_at.into();
        }
        fs::write(root.join("link/devices.json"), activity.to_string()).expect("client activity");
    }

    async fn get(router: Router, path: &str) -> (StatusCode, String, Option<String>, Vec<u8>) {
        let response = router
            .oneshot(Request::get(path).body(Body::empty()).expect("request"))
            .await
            .expect("response");
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body")
            .to_vec();
        (status, content_type, location, body)
    }

    async fn post(router: Router, path: &str, body: &'static str) -> (StatusCode, Option<String>) {
        let response = router
            .oneshot(
                Request::post(path)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .expect("request"),
            )
            .await
            .expect("response");
        let status = response.status();
        let location = response
            .headers()
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        (status, location)
    }

    #[tokio::test]
    async fn home_routes_match_assets_and_session_gate() {
        let paths: [(&str, &str, &[u8]); 6] = [
            (
                "/app/home/",
                "text/html; charset=utf-8; solstone-continuity=1; solstone-window=1",
                include_bytes!("../../solstone-core-convey-shell/assets/static/shell.html"),
            ),
            (
                "/app/home/originals/",
                "text/html; charset=utf-8; solstone-continuity=1; solstone-window=1",
                include_bytes!("../../solstone-core-convey-shell/assets/static/shell.html"),
            ),
            (
                "/app/home/workspace",
                "text/html; charset=utf-8",
                include_bytes!("../assets/workspace.html"),
            ),
            (
                "/app/home/static/home.js",
                "text/javascript; charset=utf-8",
                include_bytes!("../assets/home.js"),
            ),
            (
                "/app/home/static/removals.js",
                "text/javascript; charset=utf-8",
                include_bytes!("../assets/removals.js"),
            ),
            (
                "/app/home/static/week.css",
                "text/css; charset=utf-8",
                include_bytes!("../assets/week.css"),
            ),
        ];

        let established = established_root();
        let router = shell_router(established.path());
        for (path, content_type, expected_body) in paths {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::OK, "{path}");
            assert_eq!(response.1, content_type, "{path}");
            assert_eq!(
                response.3,
                solstone_core_convey_shell::assets::served_from_source(expected_body),
                "{path}"
            );
        }

        let unestablished = TempDir::new().expect("temporary journal");
        let router = shell_router(unestablished.path());
        for (path, _, _) in paths {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::FOUND, "{path}");
            assert_eq!(response.2.as_deref(), Some("/init"), "{path}");
        }

        let corrupt = corrupt_root();
        let router = shell_router(corrupt.path());
        for (path, _, _) in paths {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
            assert_eq!(response.1, "text/plain; charset=utf-8", "{path}");
        }
    }

    #[tokio::test]
    async fn bare_home_path_redirects_to_the_trailing_slash() {
        let established = established_root();
        let response = get(shell_router(established.path()), "/app/home").await;
        assert_eq!(response.0, StatusCode::PERMANENT_REDIRECT);
        assert_eq!(response.1, "text/html; charset=utf-8");
        assert_eq!(response.2.as_deref(), Some("/app/home/"));
    }

    #[tokio::test]
    async fn home_api_routes_are_served_natively() {
        // Home API routes are served natively by this crate.
        let established = established_root();
        let router = shell_router(established.path());
        for (path, keys) in [
            ("/app/home/api/pulse", pulse_keys()),
            ("/app/home/api/briefing", briefing_keys()),
        ] {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::OK, "{path}");
            assert_eq!(response.1, "application/json", "{path}");
            assert_json_key_set(&response.3, &keys, path);
        }

        let response = get(router.clone(), "/app/home/api/first-minutes").await;
        assert_eq!(response.0, StatusCode::OK);
        assert_eq!(response.1, "application/json");
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        assert_eq!(body, json!({"window_open": false}));
    }

    /// Robin, who owns the journal, met Ada and Cara. One connection to Cara is
    /// saved by id and one can only be found by name.
    fn connected_root() -> TempDir {
        let established = established_root();
        let root = established.path();
        let write = |path: &str, text: String| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().expect("parent")).expect("directory");
            fs::write(path, text).expect("file");
        };
        write("facets/work/facet.json", r#"{"title":"Work"}"#.to_owned());
        for (id, name, owner) in [
            ("robin", "Robin Vale", true),
            ("ada", "Ada Lovelace", false),
            ("cara", "Cara Quill", false),
        ] {
            write(
                &format!("entities/{id}/entity.json"),
                json!({"id": id, "name": name, "type": "Person", "is_principal": owner})
                    .to_string(),
            );
            write(
                &format!("facets/work/entities/{id}/entity.json"),
                json!({"entity_id": id}).to_string(),
            );
        }
        let attendee = |id: &str| json!({"entity_id": id, "role": "attendee"});
        write(
            "facets/work/activities/20260501.jsonl",
            format!(
                "{}\n",
                json!({
                    "id": "planning", "activity": "meeting", "title": "Planning",
                    "participation": [attendee("robin"), attendee("ada"), attendee("cara")],
                })
            ),
        );
        let named =
            |name: &str| json!({"type": "Person", "name": name, "segments": ["090000_300"]});
        write(
            "facets/work/entities/20260502.jsonl",
            format!("{}\n{}\n", named("Robin Vale"), named("Cara Quill")),
        );
        solstone_core_indexer_store::scan::scan_journal(root, true).expect("scan");
        established
    }

    async fn connections_card(router: &Router) -> Value {
        let response = get(router.clone(), "/app/home/api/pulse").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        body["connections"].clone()
    }

    /// Hidden and unhidden through their page, with the index catching up after
    /// each.
    #[tokio::test]
    async fn the_connections_card_leaves_out_a_person_once_they_are_hidden() {
        let established = connected_root();
        let root = established.path();
        let index_catches_up = || {
            let options = solstone_core_indexer_store::todo::DrainOptions {
                force: true,
                ..Default::default()
            };
            solstone_core_indexer_store::todo::drain(root, options).expect("index update");
        };
        let router = shell_router(root).layer(axum::Extension(
            solstone_core_convey_http::identity::AccessBasis::Localhost,
        ));
        let card = || connections_card(&router);
        let set = async |id: &str, action: &str| {
            let path = format!("/app/entities/api/journal/entity/{id}/{action}");
            assert_eq!(post(router.clone(), &path, "{}").await.0, StatusCode::OK);
        };
        let names = |card: &Value| -> Vec<String> {
            card["neighbors"]
                .as_array()
                .expect("neighbors")
                .iter()
                .map(|row| row["name"].as_str().expect("name").to_owned())
                .collect()
        };
        index_catches_up();
        let before = card().await;
        assert_eq!(names(&before), ["Cara Quill", "Ada Lovelace"], "{before}");

        set("cara", "block").await;
        for _ in 0..2 {
            let hidden = card().await;
            assert_eq!(names(&hidden), ["Ada Lovelace"], "{hidden}");
            assert_eq!(hidden["total"], 1);
            index_catches_up();
        }
        set("ada", "block").await;
        assert_eq!(card().await, json!({"state": "empty"}));

        for id in ["ada", "cara"] {
            set(id, "unblock").await;
        }
        assert_eq!(card().await["total"], 2);
        index_catches_up();
        assert_eq!(card().await, before);
    }

    /// Nobody can say then who is hidden, so the card names no one.
    #[cfg(unix)]
    #[tokio::test]
    async fn the_connections_card_is_unavailable_when_entities_cannot_be_read() {
        let established = connected_root();
        let root = established.path();
        let router = shell_router(root);
        assert_eq!(connections_card(&router).await["total"], 2);

        let outside = TempDir::new().expect("outside the journal");
        let moved = outside.path().join("entities");
        fs::rename(root.join("entities"), &moved).expect("moved out");
        std::os::unix::fs::symlink(&moved, root.join("entities")).expect("link");
        assert_eq!(
            connections_card(&router).await,
            json!({"state": "unavailable"})
        );
    }

    #[tokio::test]
    async fn dismissing_the_language_note_is_saved_once_for_the_journal() {
        let established = established_root();
        let router = shell_router(established.path());
        let pulse = get(router.clone(), "/app/home/api/pulse").await;
        let body: Value = serde_json::from_slice(&pulse.3).expect("JSON");
        assert_eq!(body["language_note"], Value::Null);
        for _ in 0..2 {
            let response = router
                .clone()
                .oneshot(
                    Request::put("/app/home/api/language-note")
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::OK);
        }
        let stored: Value = serde_json::from_slice(
            &fs::read(established.path().join("config/journal.json")).expect("config"),
        )
        .expect("config JSON");
        assert_eq!(stored["convey"]["language_note_seen"], json!(true));
    }

    #[tokio::test]
    async fn account_time_changes_only_the_requested_home_reads() {
        let root = TempDir::new().unwrap();
        fs::create_dir(root.path().join("config")).unwrap();
        fs::write(
            root.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"Europe/London"}}"#,
        )
        .unwrap();
        let weekly = root.path().join("reflections/weekly");
        fs::create_dir_all(&weekly).unwrap();
        for (start, generated_at) in [
            (12, Some("2025-10-18T22:00:00Z")),
            (19, Some("2025-10-23T00:00:00.000001+01:00")),
            (26, None),
        ] {
            let days: Vec<_> = (start..start + 7)
                .map(|day| {
                    let date = jiff::civil::date(2025, 10, 1)
                        .checked_add(jiff::Span::new().days(day - 1))
                        .unwrap();
                    json!({"day": solstone_core_time::day_key(date), "state": "nothing_shared"})
                })
                .collect();
            fs::write(
                weekly.join(format!("202510{start}.json")),
                json!({"version": 1, "generated_at": generated_at, "days": days}).to_string(),
            )
            .unwrap();
        }
        let now = "2026-08-14T09:00:00Z".parse().unwrap();
        let router = super::routes(root.path().to_path_buf(), super::Clock::fixed(now), |_| {
            false
        });
        let read = |endpoint: &str, query: &str| {
            let router = router.clone();
            let path = format!("/app/home/api/{endpoint}{query}");
            async move {
                let (status, _, _, body) = get(router, &path).await;
                assert_eq!(status, StatusCode::OK, "{path}");
                serde_json::from_slice::<Value>(&body).unwrap()
            }
        };
        let live_pulse = read("pulse", "").await;
        let demo_pulse = read("pulse", "?today=2025-10-22T00:30").await;
        assert_eq!(demo_pulse["today"], "20251022");
        assert_eq!(demo_pulse["now"], "2025-10-22T00:30:00.000000");
        assert_eq!(demo_pulse["briefing_analysis_day"], "20251021");
        let current_week = |pulse: &Value| pulse["latest_weekly_reflection"]["url"].clone();
        assert_eq!(current_week(&live_pulse), "/app/home/week/20251026");
        assert_eq!(current_week(&demo_pulse), "/app/home/week/20251012");
        assert_eq!(
            current_week(&read("pulse", "?today=2025-10-23T00:00").await),
            "/app/home/week/20251012"
        );
        assert_eq!(
            current_week(&read("pulse", "?today=2025-10-23T00:01").await),
            "/app/home/week/20251019"
        );
        assert_eq!(
            current_week(&read("pulse", "?today=2025-10-27T00:00").await),
            "/app/home/week/20251019"
        );
        for field in [
            "capture_health",
            "health_glance",
            "journal_age_days",
            "connections",
        ] {
            assert_eq!(demo_pulse[field], live_pulse[field], "{field}");
        }
        assert_eq!(read("pulse", "").await, live_pulse);
        let live_briefing = read("briefing", "").await;
        assert_eq!(live_briefing["analysis_day"], "20260813");
        assert_eq!(
            read("briefing", "?today=2025-10-22T00:30").await["analysis_day"],
            "20251021"
        );
        for query in [
            "?today=2025-02-30T15:30",
            "?today=2025-03-30T01:30",
            "?today=2025-10-26T01:30",
            "?today=2026-08-14T10:01",
        ] {
            assert_eq!(read("pulse", query).await, live_pulse, "{query}");
            assert_eq!(read("briefing", query).await, live_briefing, "{query}");
        }
    }

    // An open window reads setup progress, which probes this computer.
    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn first_minutes_without_host_reader_preserves_the_default_setup_projection() {
        let root = TempDir::new().unwrap();
        fs::create_dir(root.path().join("config")).unwrap();
        let completed_at = 1_700_000_000_000i64;
        fs::write(
            root.path().join("config/journal.json"),
            json!({
                "setup": {"completed_at": completed_at, "thinking_choice": "byo"}
            })
            .to_string(),
        )
        .unwrap();
        let now = jiff::Timestamp::from_millisecond(completed_at + 86_400_000).unwrap();
        let context = solstone_core_home::HomeContext::new(root.path(), now);
        let expected = solstone_core_home::first_minutes::read_first_minutes(&context, false);
        let response = get(
            super::routes(root.path().to_path_buf(), super::Clock::fixed(now), |_| {
                false
            }),
            "/app/home/api/first-minutes",
        )
        .await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).unwrap();
        assert_eq!(body["setup"], expected["setup"]);
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn first_minutes_route_window_timing() {
        let root = TempDir::new().expect("temporary journal");
        let config_dir = root.path().join("config");
        fs::create_dir_all(&config_dir).unwrap();
        let completed_at = 1_700_000_000_000i64;
        fs::write(
            config_dir.join("journal.json"),
            json!({"setup": {"completed_at": completed_at}}).to_string(),
        )
        .unwrap();

        // 1. Open: 1 day after completed_at
        let open_time = jiff::Timestamp::from_millisecond(completed_at + 86_400_000).unwrap();
        let router = super::routes(
            root.path().to_path_buf(),
            super::Clock::fixed(open_time),
            |_| false,
        );
        let response = get(router, "/app/home/api/first-minutes").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        assert_eq!(body["window_open"], true);
        // No access basis is no setup action.
        assert_eq!(body["setup"]["actions"], false);

        // 2. Just under 7 days: 604_799_999 ms after completed_at
        let just_under_time =
            jiff::Timestamp::from_millisecond(completed_at + 604_799_999).unwrap();
        let router = super::routes(
            root.path().to_path_buf(),
            super::Clock::fixed(just_under_time),
            |_| false,
        );
        let response = get(router, "/app/home/api/first-minutes").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        assert_eq!(body["window_open"], true);

        // 3. Exactly 7 days: 604_800_000 ms after completed_at -> closed
        let exact_7d_time = jiff::Timestamp::from_millisecond(completed_at + 604_800_000).unwrap();
        let router = super::routes(
            root.path().to_path_buf(),
            super::Clock::fixed(exact_7d_time),
            |_| false,
        );
        let response = get(router, "/app/home/api/first-minutes").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        assert_eq!(body, json!({"window_open": false}));
    }

    #[tokio::test]
    async fn unregistered_home_paths_are_converted_not_found_responses() {
        let established = established_root();
        let router = shell_router(established.path());
        for path in [
            "/app/home/background",
            "/app/home/static/anything-else.js",
            "/app/home/nonexistent",
        ] {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::NOT_FOUND, "{path}");
            assert_eq!(response.1, "text/html; charset=utf-8", "{path}");
        }
    }

    #[tokio::test]
    async fn home_api_routes_follow_the_session_gate_for_both_payloads() {
        let established = established_root();
        let router = shell_router(established.path());
        for (path, key, expected) in [
            ("/app/home/api/pulse", "home_state", json!("welcome")),
            ("/app/home/api/briefing", "exists", json!(false)),
            ("/app/home/api/first-minutes", "window_open", json!(false)),
        ] {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::OK, "{path}");
            let body: Value = serde_json::from_slice(&response.3).expect("handler JSON");
            assert_eq!(body[key], expected, "{path}");
        }

        let unestablished = TempDir::new().expect("temporary journal");
        let router = shell_router(unestablished.path());
        for path in [
            "/app/home/api/pulse",
            "/app/home/api/briefing",
            "/app/home/api/first-minutes",
        ] {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::FOUND, "{path}");
            assert_eq!(response.2.as_deref(), Some("/init"), "{path}");
        }

        let corrupt = corrupt_root();
        let router = shell_router(corrupt.path());
        for path in [
            "/app/home/api/pulse",
            "/app/home/api/briefing",
            "/app/home/api/first-minutes",
        ] {
            let response = get(router.clone(), path).await;
            assert_eq!(response.0, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
            assert_eq!(response.1, "application/json", "{path}");
            let body: Value = serde_json::from_slice(&response.3).expect("corrupt API JSON");
            assert_eq!(body["reason_code"], "corrupt_config", "{path}");
        }
    }

    #[tokio::test]
    async fn recover_write_follows_the_session_gate() {
        let unestablished = TempDir::new().expect("temporary journal");
        let router = shell_router(unestablished.path());
        let (status, location) = post(router, "/app/home/api/recover", "{}").await;
        assert_eq!(status, StatusCode::FOUND);
        assert_eq!(location.as_deref(), Some("/init"));
    }

    #[tokio::test]
    async fn home_pulse_request_does_not_create_awareness_in_the_empty_fixture() {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/convey_home_empty_journal");
        let before = tree_entries(&root);
        let router = super::routes(
            root.clone(),
            super::Clock::fixed(
                jiff::tz::Offset::UTC
                    .to_timestamp(jiff::civil::date(2026, 8, 14).at(22, 28, 35, 430_840_000))
                    .unwrap(),
            ),
            |_| false,
        );
        let response = get(router, "/app/home/api/pulse").await;
        assert_eq!(response.0, StatusCode::OK);
        assert_eq!(tree_entries(&root), before);
        assert!(!root.join("awareness").exists());
    }

    #[tokio::test]
    async fn demo_journal_fixture_serves_assessed_device_pulse() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/journal");
        let copy = TempDir::new().expect("temporary journal");
        copy_tree(&source, copy.path());
        let router = super::routes(copy.path().to_path_buf(), super::Clock::system(), |_| false);
        let response = get(router, "/app/home/api/pulse").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        let clients = body["capture_health"]["clients"]
            .as_array()
            .expect("clients array");
        assert!(!clients.is_empty(), "{body}");
    }

    #[tokio::test]
    async fn pulse_projects_the_completed_search_check_and_briefing_skips_it() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };

        let calls = Arc::new(AtomicUsize::new(0));
        let observed = Arc::clone(&calls);
        let reader: super::SearchProblemReader = Arc::new(move |_, _| {
            observed.fetch_add(1, Ordering::Relaxed);
            Some("search check result".to_owned())
        });
        let root = established_root();
        let router = super::routes(root.path().to_path_buf(), super::Clock::system(), |_| false)
            .layer(axum::Extension(reader));
        let pulse = get(router.clone(), "/app/home/api/pulse").await;
        assert_eq!(pulse.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&pulse.3).unwrap();
        assert!(
            body["health_glance"]["issues"]
                .as_array()
                .unwrap()
                .iter()
                .any(|issue| issue["text"] == "search check result")
        );
        assert_eq!(
            get(router, "/app/home/api/briefing").await.0,
            StatusCode::OK
        );
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }

    #[tokio::test]
    async fn pulse_carries_the_originals_total_the_list_reports() {
        let now = jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 8, 14).at(22, 28, 35, 0))
            .unwrap();
        for root in [
            TempDir::new().expect("temporary journal"),
            established_root(),
        ] {
            let router = super::routes(root.path().to_path_buf(), super::Clock::fixed(now), |_| {
                false
            });
            let pulse = get(router.clone(), "/app/home/api/pulse").await;
            let list = get(router, "/app/home/api/removals?offset=0").await;
            let pulse: Value = serde_json::from_slice(&pulse.3).expect("pulse JSON");
            let list: Value = serde_json::from_slice(&list.3).expect("list JSON");
            // What home showed before pulse carried it: an empty first page is
            // none, a readable page is its total, anything else is unknown.
            let expected = match list["state"].as_str() {
                Some("list.empty") => json!(0),
                Some("list.ready" | "list.review_too_large") => list["total_rows"].clone(),
                _ => Value::Null,
            };
            assert_eq!(pulse["originals_total"], expected, "{list}");
        }
    }

    #[tokio::test]
    async fn pulse_handler_returns_capture_health_for_a_seeded_client() {
        let root = TempDir::new().expect("temporary journal");
        let now = jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 8, 14).at(22, 28, 35, 0))
            .unwrap();
        let last_seen = solstone_core_time::utc_rfc3339(now - jiff::SignedDuration::from_secs(1));
        seed_client_activity(root.path(), &last_seen, Some(&last_seen));
        let router = super::routes(root.path().to_path_buf(), super::Clock::fixed(now), |_| {
            false
        });
        let response = get(router, "/app/home/api/pulse").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        assert_eq!(
            body["capture_health"],
            json!({
                "status": "active",
                "clients": [{
                    "name": "desk",
                    "disambiguated_label": "desk",
                    "cid": "cid",
                    "cid_short": "cid",
                    // F-8: the same two fields health reads, so both surfaces
                    // decide "failing" and "quietest first" from one source.
                    "failing": false,
                    "capture_elapsed_ms": 1000,
                    "last_seen": last_seen,
                    "last_accepted_ingest_at": last_seen,
                    "last_accepted_segment": null,
                    "status": "active",
                    "reach": "active"
                }],
                "unassessed": [],
                "registry": "registry_complete"
            })
        );
    }

    #[tokio::test]
    async fn pulse_handler_reports_never_delivered_as_unassessed() {
        let root = TempDir::new().expect("temporary journal");
        let now = jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 8, 14).at(22, 28, 35, 0))
            .unwrap();
        let last_seen = solstone_core_time::utc_rfc3339(now - jiff::SignedDuration::from_secs(1));
        seed_client_activity(root.path(), &last_seen, None);
        let router = super::routes(root.path().to_path_buf(), super::Clock::fixed(now), |_| {
            false
        });
        let response = get(router, "/app/home/api/pulse").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        assert_eq!(
            body["capture_health"],
            json!({
                "status": "no_clients",
                "clients": [],
                "unassessed": [{
                    "name": "desk",
                    "disambiguated_label": "desk",
                    "cid": "cid",
                    "cid_short": "cid",
                    "reason": "awaiting_first_delivery",
                    "reach": "active"
                }],
                "registry": "registry_complete"
            })
        );
    }

    #[tokio::test]
    async fn pulse_handler_reports_empty_client_ledger_as_registry_empty() {
        let root = TempDir::new().expect("temporary journal");
        let now = jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 8, 14).at(22, 28, 35, 0))
            .unwrap();
        let router = super::routes(root.path().to_path_buf(), super::Clock::fixed(now), |_| {
            false
        });
        let response = get(router, "/app/home/api/pulse").await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("JSON");
        assert_eq!(
            body["capture_health"],
            json!({
                "status": "no_clients",
                "clients": [],
                "unassessed": [],
                "registry": "registry_empty"
            })
        );
    }

    fn pulse_keys() -> BTreeSet<String> {
        [
            "today",
            "now",
            "health_glance",
            "integrity",
            "backup",
            "capture_health",
            "attention",
            "segment_count",
            "facet_data",
            "narrative_content",
            "narrative_updated_at",
            "narrative_source",
            "narrative_window",
            "narrative_run",
            "narrative_header",
            "pulse_needs",
            "flow_content",
            "flow_updated_at",
            "activities",
            "needs_you_items",
            "briefing_sections",
            "briefing_body",
            "briefing_experiences",
            "briefing_meta",
            "briefing_phase",
            "briefing_saved_lane",
            "briefing_lateness",
            "briefing_exists",
            "briefing_run",
            "briefing_analysis_day",
            "latest_weekly_reflection",
            "yesterday_processing",
            "connections",
            "journal_age_days",
            "possible_duplicates_count",
            "pin_candidates",
            "home_state",
            "welcome_framing",
            "originals_total",
            "facets",
            "language_note",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    }

    fn briefing_keys() -> BTreeSet<String> {
        [
            "exists",
            "phase",
            "saved_lane",
            "analysis_day",
            "meta",
            "sections",
            "body",
            "experiences",
            "run",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    }

    fn assert_json_key_set(bytes: &[u8], expected: &BTreeSet<String>, path: &str) {
        let body: Value = serde_json::from_slice(bytes).expect("API JSON");
        let keys = body
            .as_object()
            .expect("API object")
            .keys()
            .cloned()
            .collect::<BTreeSet<_>>();
        assert_eq!(&keys, expected, "{path}");
    }

    fn tree_entries(root: &Path) -> Vec<String> {
        let mut entries =
            fs::read_dir(root)
                .expect("fixture root")
                .filter_map(Result::ok)
                .flat_map(|entry| {
                    let path = entry.path();
                    let mut entries = vec![path.strip_prefix(root).unwrap().display().to_string()];
                    if path.is_dir() {
                        entries.extend(tree_entries(&path).into_iter().map(|child| {
                            format!("{}/{}", entry.file_name().to_string_lossy(), child)
                        }));
                    }
                    entries
                })
                .collect::<Vec<_>>();
        entries.sort();
        entries
    }
}
