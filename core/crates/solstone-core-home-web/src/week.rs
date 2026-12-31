// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{
    Extension, Json, Router,
    routing::{get, post},
};
use jiff::Timestamp;
use jiff::civil::Date;
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::cant_open::cant_open_response_for;
use solstone_core_convey_http::coalesce::ResponseLocale;
use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_response};
use solstone_core_convey_http::window_catalog::response_locale;
use solstone_core_convey_http::window_catalog::text;
use solstone_core_format::content::week_left_out::{
    LeftOut, WeekPageKeys, left_out_bytes_keeping, left_out_path, read_left_out,
    read_week_page_keys,
};
use solstone_core_home::weekly::{Said, TrustedWeek, WeekJudgment, WeekView, judge, week_day};
use solstone_core_time::{covering_week_starts, day_key, week_start};

use crate::Clock;

fn owner_today(journal: &Path, now: Timestamp) -> Date {
    solstone_core_home::HomeContext::new(journal, now).local_date()
}

#[derive(Deserialize)]
pub struct LeaveOutRequest {
    pub key: String,
    #[serde(default)]
    pub undo: bool,
}

#[derive(Clone, Copy)]
enum Mode {
    Saved,
    Calendar,
}

impl Mode {
    fn resolve(self, journal: &Path, date: Date) -> WeekView {
        match self {
            Mode::Saved => WeekView::Saved(date),
            Mode::Calendar => WeekView::Calendar(week_start(
                date,
                solstone_core_journal_config::owner_week_start(journal),
            )),
        }
    }
}

pub fn routes(clock: &Clock, is_moment: fn(&str) -> bool) -> Router<PathBuf> {
    let mut router = Router::new();
    for (route, mode) in [("week", Mode::Saved), ("weeks", Mode::Calendar)] {
        let api_clock = clock.clone();
        let write_clock = clock.clone();
        let api = format!("/app/home/api/{route}/{{week}}");
        router = router
            .route(
                &format!("/app/home/{route}/{{week}}"),
                get(
                    move |State(shell_root): State<PathBuf>,
                          week: AxumPath<String>,
                          locale: Option<Extension<ResponseLocale>>| {
                        week_shell(week, shell_root, mode, response_locale(locale))
                    },
                ),
            )
            .route(
                &api,
                get(
                    move |State(api_root): State<PathBuf>,
                          week: AxumPath<String>,
                          locale: Option<Extension<ResponseLocale>>| {
                        week_api(
                            week,
                            api_root,
                            api_clock,
                            mode,
                            is_moment,
                            response_locale(locale),
                        )
                    },
                ),
            )
            .route(
                &format!("{api}/leave-out"),
                post(
                    move |State(write_root): State<PathBuf>,
                          week: AxumPath<String>,
                          locale: Option<Extension<ResponseLocale>>,
                          req: Json<LeaveOutRequest>| {
                        week_leave_out(
                            week,
                            write_root,
                            write_clock,
                            mode,
                            is_moment,
                            response_locale(locale),
                            req,
                        )
                    },
                ),
            );
    }
    router
}

async fn week_shell(
    AxumPath(week): AxumPath<String>,
    journal_root: PathBuf,
    mode: Mode,
    locale: &'static str,
) -> Response {
    if week_day(&week).is_none() {
        return cant_open_response_for(
            locale,
            StatusCode::BAD_REQUEST,
            &text(locale, "journal.window.link.invalid"),
        );
    }

    if matches!(mode, Mode::Calendar) {
        return crate::assets::shell().await;
    }
    spawn_blocking_response(OwnerReadRole::HomeWeek, move || {
        match judge(&journal_root, &week) {
            WeekJudgment::Page(_) => crate::assets::shell_page(),
            WeekJudgment::Absent
                if solstone_core_home::weekly::has_factual_week_data(&journal_root, &week) =>
            {
                crate::assets::shell_page()
            }
            WeekJudgment::Absent => cant_open_response_for(
                locale,
                StatusCode::NOT_FOUND,
                &text(locale, "journal.window.link.absent"),
            ),
            WeekJudgment::CantShow | WeekJudgment::Untrusted => cant_open_response_for(
                locale,
                StatusCode::NOT_FOUND,
                &text(locale, "journal.window.link.unsupported"),
            ),
            WeekJudgment::CouldntCheck => cant_open_response_for(
                locale,
                StatusCode::INTERNAL_SERVER_ERROR,
                &text(locale, "journal.window.link.read.error"),
            ),
        }
    })
    .await
}

async fn week_api(
    AxumPath(week): AxumPath<String>,
    journal_root: PathBuf,
    clock: Clock,
    mode: Mode,
    is_moment: fn(&str) -> bool,
    locale: &'static str,
) -> Response {
    let Some(date) = week_day(&week) else {
        return cant_open_response_for(
            locale,
            StatusCode::BAD_REQUEST,
            &text(locale, "journal.window.link.invalid"),
        );
    };

    spawn_blocking_response(OwnerReadRole::HomeWeek, move || {
        let now = clock.now();
        let today = owner_today(&journal_root, now);
        let view = mode.resolve(&journal_root, date);
        if matches!(mode, Mode::Calendar) && view.start() > today {
            return cant_open_response_for(
                locale,
                StatusCode::NOT_FOUND,
                &text(locale, "journal.window.link.absent"),
            );
        }
        match view.model(&journal_root, today, &is_moment, locale) {
            Ok(model) => Json(model).into_response(),
            Err(WeekJudgment::Absent) => cant_open_response_for(
                locale,
                StatusCode::NOT_FOUND,
                &text(locale, "journal.window.link.absent"),
            ),
            Err(WeekJudgment::CantShow) | Err(WeekJudgment::Untrusted) => cant_open_response_for(
                locale,
                StatusCode::NOT_FOUND,
                &text(locale, "journal.window.link.unsupported"),
            ),
            Err(WeekJudgment::CouldntCheck) | Err(WeekJudgment::Page(_)) => cant_open_response_for(
                locale,
                StatusCode::INTERNAL_SERVER_ERROR,
                &text(locale, "journal.window.link.read.error"),
            ),
        }
    })
    .await
}

async fn week_leave_out(
    AxumPath(week): AxumPath<String>,
    journal_root: PathBuf,
    clock: Clock,
    mode: Mode,
    is_moment: fn(&str) -> bool,
    locale: &'static str,
    Json(req): Json<LeaveOutRequest>,
) -> Response {
    let Some(date) = week_day(&week) else {
        return cant_open_response_for(
            locale,
            StatusCode::BAD_REQUEST,
            &text(locale, "journal.window.link.invalid"),
        );
    };

    let join_fail_msg = if req.undo {
        "journal.window.home.week.leave.out.undo.failed"
    } else {
        "journal.window.home.week.leave.out.apply.failed"
    };

    let res = tokio::task::spawn_blocking(move || {
        let now = clock.now();
        let today = owner_today(&journal_root, now);
        let view = mode.resolve(&journal_root, date);
        let page = view.read(&journal_root);
        let day = match &page {
            WeekJudgment::Page(trusted) => key_day(trusted, &req.key),
            _ => None,
        };
        let saved = if !matches!(page, WeekJudgment::Page(_))
            || (!req.undo && day.is_none())
            || (matches!(mode, Mode::Calendar) && day.unwrap_or(view.start()) > today)
        {
            Err((StatusCode::BAD_REQUEST, join_fail_msg))
        } else {
            save_left_out(&journal_root, &req).and_then(|()| {
                view.model(&journal_root, today, &is_moment, locale)
                    .map_err(|_| {
                        (
                            StatusCode::INTERNAL_SERVER_ERROR,
                            "journal.window.link.read.error",
                        )
                    })
            })
        };
        // A retry must repair a lost search update even if the key already changed.
        let queued = queue_affected_pages(&journal_root, view, day, &req.key);
        (saved, queued)
    })
    .await;

    match res {
        Ok((Ok(mut model), queued)) => {
            if let Value::Object(fields) = &mut model {
                fields.insert("search_queued".to_owned(), Value::Bool(queued));
            }
            Json(model).into_response()
        }
        Ok((Err((status, msg)), _)) => {
            (status, Json(json!({ "error": text(locale, msg) }))).into_response()
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": text(locale, join_fail_msg) })),
        )
            .into_response(),
    }
}

fn queue_affected_pages(root: &Path, view: WeekView, day: Option<Date>, key: &str) -> bool {
    // Undo also accepts a stale key whose day is no longer on the page.
    // In that case consider every possible original intersecting the view.
    let first = day.unwrap_or(view.start());
    let last = day.unwrap_or_else(|| first.saturating_add(jiff::Span::new().days(6)));
    let mut queued = true;
    let earlier = covering_week_starts(first).skip(1);
    for date in earlier.chain(covering_week_starts(last).take_while(|d| *d >= first)) {
        let stem = day_key(date);
        let affected = matches!(view, WeekView::Saved(start) if date == start)
            || match read_week_page_keys(root, &stem) {
                WeekPageKeys::Keys(keys) => keys.contains(key),
                WeekPageKeys::Unreadable => true,
                WeekPageKeys::Absent => false,
            };
        if affected {
            queued &= queue_week_page(root, &stem);
        }
    }
    queued
}

/// Queue the week's page for search, which leaves out a page with anything
/// left out. Whether it was queued.
fn queue_week_page(journal_root: &Path, week: &str) -> bool {
    // A journal that isn't there has no page to read, and queueing would make
    // its folder.
    if !journal_root.is_dir() {
        return false;
    }
    // Search names a file with forward slashes on every system.
    let page = format!("reflections/weekly/{week}.md");
    match solstone_core_indexer_todo::enqueue_path(journal_root, Path::new(&page)) {
        Ok(()) => true,
        Err(error) => {
            log::warn!(
                target: "solstone::indexer",
                "week page not queued after a leave-out week={week} cause={error}"
            );
            false
        }
    }
}

fn key_day(trusted: &TrustedWeek, key: &str) -> Option<Date> {
    if let Some(memory) = trusted.memories.iter().find(|memory| memory.key == key) {
        return week_day(&memory.day);
    }
    match &trusted.said {
        Said::Entries(entries) => week_day(&entries.iter().find(|entry| entry.key == key)?.day),
        Said::Unreadable => None,
    }
}

fn save_left_out(
    journal_root: &Path,
    req: &LeaveOutRequest,
) -> Result<(), (StatusCode, &'static str)> {
    let fail_msg = if req.undo {
        "journal.window.home.week.leave.out.undo.failed"
    } else {
        "journal.window.home.week.leave.out.apply.failed"
    };

    let target_path = left_out_path(journal_root);

    let guard = match solstone_core_journal_io::hold_lock(
        &target_path,
        solstone_core_journal_io::LockOptions::default(),
    ) {
        Ok(g) => g,
        Err(_) => return Err((StatusCode::INTERNAL_SERVER_ERROR, fail_msg)),
    };

    let left_out = read_left_out(journal_root);
    // What a later version wrote in the store is kept and written back.
    let (mut keys, unread) = match left_out {
        LeftOut::Unreadable => {
            drop(guard);
            return Err((StatusCode::INTERNAL_SERVER_ERROR, fail_msg));
        }
        LeftOut::Keys(k) => (k, None),
        LeftOut::Partly(k, unread) => (k, Some(unread)),
        LeftOut::None => (BTreeSet::new(), None),
    };

    if req.undo {
        keys.remove(&req.key);
    } else {
        keys.insert(req.key.clone());
    }

    let bytes = left_out_bytes_keeping(&keys, unread.as_ref());

    if solstone_core_journal_io::atomic_replace(
        &target_path,
        &bytes,
        solstone_core_journal_io::AtomicWriteOptions::default(),
    )
    .is_err()
    {
        drop(guard);
        return Err((StatusCode::INTERNAL_SERVER_ERROR, fail_msg));
    }

    drop(guard);

    Ok(())
}
