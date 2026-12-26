// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Budget-scoped, read-only Lunch Money source. Only the journal's credential
//! store holds the token. The sync ledger holds coordinates, not transactions.

mod api;
mod landing;

pub use api::AccountInfo;

use crate::source_database;
use rusqlite::{Connection, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_journal_io::{LockError, LockOptions, hold_lock};
use solstone_core_sign_in_custody as custody;
use solstone_core_system::schedule::{ScheduleMutation, mutate_schedule_entries};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    time::Duration,
};

const DIR: &str = "imports/lunchmoney";
const DATABASE: &str = "imports/lunchmoney/source.sqlite3";
const READY: &str = "SELECT COUNT(*) = 4 FROM sqlite_master
    WHERE type='table' AND name IN ('sources','places','moves','dirty')";
const INTERACTIVE_LOCK_TIMEOUT: Duration = Duration::from_millis(250);
const RECONNECT_LOCK_TIMEOUT: Duration = Duration::from_secs(35);

type Selection = BTreeSet<String>;
type Bucket = (String, String);
type Rows = BTreeMap<i64, Row>;

struct Row {
    bucket: Bucket,
    stamp: jiff::Timestamp,
    data: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Storage,
    Token,
    Selection,
    Changed,
    Busy,
    Response,
    Unavailable,
    Limited,
    Timeout,
    Cancelled,
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Storage
    }
}

impl Error {
    pub fn code(self) -> &'static str {
        match self {
            Self::Token => "token",
            Self::Selection => "selection",
            Self::Changed => "changed",
            Self::Busy => "busy",
            Self::Response => "response",
            Self::Unavailable => "unavailable",
            Self::Limited => "limited",
            Self::Timeout => "timeout",
            Self::Cancelled => "cancelled",
            Self::Storage => "storage",
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EstimateProgress {
    pub windows_done: usize,
    pub windows_total: usize,
    pub current_year: Option<i32>,
    pub transactions: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SyncProgress {
    pub phase: &'static str,
    pub transactions: usize,
    pub current_year: Option<i32>,
    pub oldest_year: Option<i32>,
}

pub struct StagedHistory {
    budget_id: i64,
    selected: Selection,
    fetched_at: i64,
    rows: Rows,
}

impl StagedHistory {
    pub fn matches(&self, budget_id: i64, selected: &Selection) -> bool {
        self.budget_id == budget_id && &self.selected == selected
    }

    pub fn transaction_count(&self) -> usize {
        self.rows.len()
    }
}

pub struct EstimateOutput {
    pub summary: Value,
    pub staged: Option<StagedHistory>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Source {
    id: i64,
    name: String,
    accounts: BTreeMap<String, String>,
    connected: bool,
    paused: bool,
    generation: u64,
    checked: Option<i64>,
    error: Option<String>,
    #[serde(default)]
    backfill_before: Option<String>,
    #[serde(default)]
    backfill_started: Option<i64>,
    #[serde(default)]
    backfill_windows_done: bool,
}

fn open(root: &Path) -> Result<Connection> {
    source_database::open(
        &root.join(DATABASE),
        READY,
        "CREATE TABLE IF NOT EXISTS sources(id INTEGER PRIMARY KEY, data TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS places(budget INTEGER, id INTEGER, day TEXT, segment TEXT, stamp TEXT, PRIMARY KEY(budget,id));
            CREATE TABLE IF NOT EXISTS moves(budget INTEGER,id INTEGER,day TEXT,segment TEXT,stamp TEXT,PRIMARY KEY(budget,id));
            CREATE TABLE IF NOT EXISTS dirty(budget INTEGER,day TEXT,segment TEXT,PRIMARY KEY(budget,day,segment))",
    )
    .map_err(|_| Error::Storage)
}

fn save(db: &Connection, s: &Source) -> Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO sources VALUES (?,?)",
        params![s.id, serde_json::to_string(s).map_err(|_| Error::Storage)?],
    )?;
    Ok(())
}

fn sources(db: &Connection) -> Result<Vec<Source>> {
    db.prepare("SELECT data FROM sources ORDER BY id")?
        .query_map([], |r| r.get::<_, String>(0))?
        .map(|s| serde_json::from_str(&s?).map_err(|_| Error::Storage))
        .collect()
}

fn read_only(root: &Path) -> Result<Option<Connection>> {
    source_database::open_read_only(&root.join(DATABASE), READY).map_err(|_| Error::Storage)
}

fn configured(root: &Path) -> Result<Vec<Source>> {
    match read_only(root)? {
        Some(db) => sources(&db),
        None => Ok(vec![]),
    }
}

pub fn status(root: &Path) -> Result<Value> {
    let mut list = vec![];
    for s in configured(root)? {
        list.push(json!({
            "id": s.id,
            "name": s.name,
            "accounts": s.accounts,
            "connected": s.connected,
            "paused": s.paused,
            "checked": s.checked,
            "error": s.error,
            "backfill_before": s.backfill_before,
            "backfill_incomplete": s.connected && s.checked.is_none(),
        }));
    }
    Ok(json!({"budgets": list}))
}

/// Probes whether another process currently holds a budget's sync lock without
/// creating `imports/lunchmoney` or any new lock files on fresh/idle journals.
pub fn is_budget_locked(root: &Path, id: i64) -> bool {
    let lock_file = root.join(DIR).join(format!("{id}.lock"));
    if !lock_file.exists() {
        return false;
    }
    matches!(
        hold_lock(
            root.join(DIR).join(id.to_string()),
            LockOptions {
                timeout: Duration::ZERO,
                ..Default::default()
            },
        ),
        Err(LockError::Timeout(_))
    )
}

fn credential(id: i64) -> String {
    format!("config/lunchmoney-{id}-sign-in.json")
}

fn schedule(root: &Path, on: bool) -> Result<()> {
    mutate_schedule_entries(&root.join("config/schedules.json"), |entries| {
        let key = "sync:lunchmoney";
        let changed = if on {
            let entry = json!({
                "cmd": ["solstone","journal","importer","--sync","lunchmoney","--save","--scheduled"],
                "every": "hourly"
            });
            entries.insert(key.into(), entry.clone()).as_ref() != Some(&entry)
        } else {
            entries.remove(key).is_some()
        };
        ScheduleMutation { value: (), changed }
    })
    .map_err(|_| Error::Storage)?;
    Ok(())
}

pub fn preview(token: &str) -> Result<Value> {
    let client = api::Client::live(token)?;
    preview_with_client(&client, &|| Ok(()))
}

fn preview_with_client(
    client: &api::Client,
    check: &(dyn Fn() -> Result<()> + Sync),
) -> Result<Value> {
    let (id, name) = client.budget(check)?;
    let items = client.accounts_detailed(check)?;
    let accounts: BTreeMap<String, String> = items
        .iter()
        .map(|a| (a.key.clone(), a.name.clone()))
        .collect();
    log::info!(
        "lunchmoney: preview succeeded budget_id={id} accounts={}",
        items.len()
    );
    Ok(json!({
        "id": id,
        "name": name,
        "accounts": accounts,
        "account_items": items,
    }))
}

fn verify(
    client: &api::Client,
    id: i64,
    selected: &Selection,
    check: &(dyn Fn() -> Result<()> + Sync),
) -> Result<(String, BTreeMap<String, String>, Vec<AccountInfo>)> {
    let (actual, name) = client.budget(check)?;
    if actual != id {
        return Err(Error::Changed);
    }
    let all_items = client.accounts_detailed(check)?;
    let mut accounts: BTreeMap<String, String> = all_items
        .iter()
        .map(|a| (a.key.clone(), a.name.clone()))
        .collect();
    accounts.retain(|k, _| selected.contains(k));
    if accounts.is_empty() || accounts.len() != selected.len() {
        return Err(Error::Selection);
    }
    Ok((name, accounts, all_items))
}

pub fn estimate_budget(
    root: &Path,
    token: &str,
    id: i64,
    selected: &Selection,
    check: &(dyn Fn() -> Result<()> + Sync),
    on_progress: &(dyn Fn(EstimateProgress) + Sync),
) -> Result<EstimateOutput> {
    let client = api::Client::live(token)?;
    estimate_with_client(
        root,
        &client,
        id,
        selected,
        api::DEFAULT_STAGE_THRESHOLD,
        check,
        on_progress,
    )
}

fn date_span(rows: &Rows) -> (Option<String>, Option<String>) {
    let mut oldest: Option<&str> = None;
    let mut newest: Option<&str> = None;
    for r in rows.values() {
        if let Some(d) = r.data["date"].as_str() {
            if oldest.is_none_or(|o| d < o) {
                oldest = Some(d);
            }
            if newest.is_none_or(|n| d > n) {
                newest = Some(d);
            }
        }
    }
    (oldest.map(str::to_owned), newest.map(str::to_owned))
}

fn today_utc() -> jiff::civil::Date {
    jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .date()
}

fn review_exact(root: &Path, id: i64, rows: &Rows) -> Result<Value> {
    let (segments, days) = landing::estimate(root, id, rows)?;
    let work = crate::size::BulkReviewWork {
        changed_segments: segments,
        attachment_thoughts: 0,
    };
    let policy = crate::size::thinking_settings(root).map_err(|_| Error::Storage)?;
    let (oldest_date, newest_date) = date_span(rows);
    Ok(json!({
        "segments": segments,
        "days": days,
        "thoughts": work.estimated_thoughts(),
        "transactions": rows.len(),
        "oldest_date": oldest_date,
        "newest_date": newest_date,
        "approximate": false,
        "unknown": false,
        "paused": policy.backfill_paused,
    }))
}

enum FilterApprox {
    Estimated {
        transactions: usize,
        segments: usize,
        days: usize,
        oldest: Option<String>,
        newest: Option<String>,
    },
    Unknown,
}

#[allow(clippy::too_many_arguments)]
fn estimate_large_filter(
    root: &Path,
    budget_id: i64,
    client: &api::Client,
    filter: api::AccountFilter,
    page0_items: &[Value],
    selection: &Selection,
    categories: &BTreeMap<i64, String>,
    tags: &BTreeMap<i64, String>,
    threshold: usize,
    check: &(dyn Fn() -> Result<()> + Sync),
) -> Result<FilterApprox> {
    let est_total = client.estimate_stream_total_approx(filter, threshold, check)?;
    let offsets = [est_total / 4, est_total / 2, (est_total * 3) / 4];
    let slices = client.sample_slices_parallel(filter, &offsets, check)?;

    let mut seen_raw_ids = BTreeSet::new();
    let mut matched = Rows::new();
    for item in page0_items.iter().chain(slices.iter().flatten()) {
        let n = api::id(&item["id"])?;
        if !seen_raw_ids.insert(n) {
            continue;
        }
        if !api::account(item)?.is_some_and(|a| selection.contains(&a)) {
            continue;
        }
        let (projected, _) =
            api::project_items(std::slice::from_ref(item), selection, categories, tags)?;
        api::merge_rows(&mut matched, projected);
    }

    if matched.is_empty() && filter == api::AccountFilter::All && est_total > 0 {
        return Ok(FilterApprox::Unknown);
    }

    let sample_raw_count = seen_raw_ids.len().max(1);
    let scale = (est_total as f64 / sample_raw_count as f64).max(1.0);
    let (sample_segments, sample_days) = landing::estimate(root, budget_id, &matched)?;
    let (oldest, newest) = date_span(&matched);

    let est_txns = ((matched.len() as f64) * scale).round() as usize;
    let est_segments = ((sample_segments as f64) * scale).round() as usize;
    let mut est_days = if est_segments == 0 {
        0
    } else {
        let scaled = ((sample_days as f64) * scale).round() as usize;
        scaled.max(1).min(est_segments)
    };
    if let (Some(o), Some(n)) = (oldest.as_deref(), newest.as_deref())
        && let (Ok(od), Ok(nd)) = (api::parse_date(o), api::parse_date(n))
        && nd >= od
    {
        let span_days = od
            .until(nd)
            .ok()
            .map(|span| span.get_days().max(0) as usize + 1)
            .unwrap_or(est_days);
        est_days = est_days.min(span_days.max(sample_days));
    }

    Ok(FilterApprox::Estimated {
        transactions: est_txns,
        segments: est_segments,
        days: est_days,
        oldest,
        newest,
    })
}

fn estimate_with_client(
    root: &Path,
    client: &api::Client,
    id: i64,
    selected: &Selection,
    stage_threshold: usize,
    check: &(dyn Fn() -> Result<()> + Sync),
    on_progress: &(dyn Fn(EstimateProgress) + Sync),
) -> Result<EstimateOutput> {
    let started = std::time::Instant::now();
    check()?;
    let (_name, _accounts, all_items) = verify(client, id, selected, check)?;
    let fetched_at = jiff::Timestamp::now().as_second();
    check()?;
    let categories = client.names("categories", check)?;
    check()?;
    let tags = client.names("tags", check)?;
    let names = api::LookupNames {
        categories: &categories,
        tags: &tags,
    };
    let filters = api::filter_plan(selected, Some(&all_items));
    log::info!(
        "lunchmoney: estimate started budget_id={id} selected={} filters={}",
        selected.len(),
        filters.len()
    );

    let mut exact_rows = Rows::new();
    let mut windows_to_fetch: Vec<(api::AccountFilter, String, String, i32)> = Vec::new();
    let mut unordered_filters: Vec<api::AccountFilter> = Vec::new();
    let mut large_filters: Vec<(api::AccountFilter, Vec<Value>)> = Vec::new();

    for &filter in &filters {
        check()?;
        let (page0, _) = client.get_transactions_page(
            api::PageQuery {
                filter,
                date_range: None,
                since: None,
                limit: 2000,
                offset: 0,
                include_metadata: true,
            },
            check,
        )?;
        let items = api::array(&page0["transactions"])?;
        let more = page0["has_more"].as_bool().ok_or(Error::Response)?;
        if more && items.is_empty() {
            return Err(Error::Response);
        }
        let (projected, max_raw_date) = api::project_items(items, selected, &categories, &tags)?;
        if !more {
            api::merge_rows(&mut exact_rows, projected);
            on_progress(EstimateProgress {
                windows_done: 0,
                windows_total: 0,
                current_year: max_raw_date.map(|d| i32::from(d.year())),
                transactions: exact_rows.len(),
            });
            continue;
        }
        if client.probe_has_offset(filter, stage_threshold, check)? {
            large_filters.push((filter, items.to_vec()));
            on_progress(EstimateProgress {
                windows_done: 0,
                windows_total: 0,
                current_year: max_raw_date.map(|d| i32::from(d.year())),
                transactions: exact_rows.len() + projected.len(),
            });
            continue;
        }
        api::merge_rows(&mut exact_rows, projected);
        on_progress(EstimateProgress {
            windows_done: 0,
            windows_total: 0,
            current_year: max_raw_date.map(|d| i32::from(d.year())),
            transactions: exact_rows.len(),
        });
        let upper = match max_raw_date {
            Some(d) if d > today_utc() => d,
            _ => today_utc(),
        };
        match client.discover_oldest_date(filter, upper, check)? {
            api::DateBounds::Empty => (),
            api::DateBounds::Exact(oldest) => {
                windows_to_fetch.extend(api::build_year_windows(filter, oldest, upper));
            }
            api::DateBounds::Unordered => {
                unordered_filters.push(filter);
            }
        }
    }

    // Complete all non-large filters before combining or returning exact results.
    if !windows_to_fetch.is_empty() {
        exact_rows = client.fetch_windows_parallel(
            &windows_to_fetch,
            selected,
            names,
            exact_rows,
            check,
            on_progress,
        )?;
    }
    if !unordered_filters.is_empty() {
        let fallback = client.fetch_all_offset(&unordered_filters, selected, names, check)?;
        api::merge_rows(&mut exact_rows, fallback);
    }

    if large_filters.is_empty() {
        let summary = review_exact(root, id, &exact_rows)?;
        log::info!(
            "lunchmoney: estimate finished budget_id={id} mode=exact txns={} segments={} days={} elapsed_ms={}",
            exact_rows.len(),
            summary["segments"],
            summary["days"],
            started.elapsed().as_millis()
        );
        return Ok(EstimateOutput {
            summary,
            staged: Some(StagedHistory {
                budget_id: id,
                selected: selected.clone(),
                fetched_at,
                rows: exact_rows,
            }),
        });
    }

    // Approximate O(log N) path: combine complete smaller exact filters with large-filter approximations.
    let (mut total_segments, mut total_days) = if !exact_rows.is_empty() {
        landing::estimate(root, id, &exact_rows)?
    } else {
        (0, 0)
    };
    let mut total_txns = exact_rows.len();
    let (mut oldest_all, mut newest_all) = date_span(&exact_rows);
    let mut any_unknown = false;

    for (filter, page0_items) in &large_filters {
        match estimate_large_filter(
            root,
            id,
            client,
            *filter,
            page0_items,
            selected,
            &categories,
            &tags,
            stage_threshold,
            check,
        )? {
            FilterApprox::Unknown => {
                any_unknown = true;
            }
            FilterApprox::Estimated {
                transactions,
                segments,
                days,
                oldest,
                newest,
            } => {
                total_txns = total_txns.saturating_add(transactions);
                total_segments = total_segments.saturating_add(segments);
                total_days = total_days.saturating_add(days).min(total_segments);
                if let Some(o) = oldest
                    && oldest_all.as_deref().is_none_or(|cur| o.as_str() < cur)
                {
                    oldest_all = Some(o);
                }
                if let Some(n) = newest
                    && newest_all.as_deref().is_none_or(|cur| n.as_str() > cur)
                {
                    newest_all = Some(n);
                }
            }
        }
    }

    let policy = crate::size::thinking_settings(root).map_err(|_| Error::Storage)?;
    let summary = if any_unknown && total_segments == 0 {
        json!({
            "segments": Value::Null,
            "days": Value::Null,
            "thoughts": Value::Null,
            "transactions": Value::Null,
            "oldest_date": oldest_all,
            "newest_date": newest_all,
            "approximate": true,
            "unknown": true,
            "paused": policy.backfill_paused,
        })
    } else {
        let work = crate::size::BulkReviewWork {
            changed_segments: total_segments,
            attachment_thoughts: 0,
        };
        json!({
            "segments": total_segments,
            "days": total_days,
            "thoughts": work.estimated_thoughts(),
            "transactions": total_txns,
            "oldest_date": oldest_all,
            "newest_date": newest_all,
            "approximate": true,
            "unknown": false,
            "paused": policy.backfill_paused,
        })
    };
    log::info!(
        "lunchmoney: estimate finished budget_id={id} mode=approximate unknown={any_unknown} elapsed_ms={}",
        started.elapsed().as_millis()
    );
    Ok(EstimateOutput {
        summary,
        staged: None,
    })
}

pub fn connect(root: &Path, token: &str, id: i64, selected: &Selection) -> Result<()> {
    let client = api::Client::live(token)?;
    connect_with_client(root, &client, token, id, selected)
}

fn connect_with_client(
    root: &Path,
    client: &api::Client,
    token: &str,
    id: i64,
    selected: &Selection,
) -> Result<()> {
    let (name, accounts, _) = verify(client, id, selected, &|| Ok(()))?;
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let old = sources(&tx)?.into_iter().find(|s| s.id == id);
    let s = Source {
        id,
        name,
        accounts,
        connected: true,
        paused: false,
        generation: old.map_or(1, |s| s.generation + 1),
        checked: None,
        error: None,
        backfill_before: None,
        backfill_started: None,
        backfill_windows_done: false,
    };
    save(&tx, &s)?;
    schedule(root, true)?;
    custody::store(root, &credential(id), token.as_bytes()).map_err(|_| Error::Storage)?;
    tx.commit()?;
    log::info!(
        "lunchmoney: connected budget_id={id} accounts={} generation={}",
        s.accounts.len(),
        s.generation
    );
    Ok(())
}

pub fn configure(root: &Path, id: i64, action: &str) -> Result<()> {
    let mut db = open(root)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut s = sources(&tx)?
        .into_iter()
        .find(|s| s.id == id && s.connected)
        .ok_or(Error::Selection)?;
    s.generation += 1;
    match action {
        "pause" => s.paused = true,
        "resume" => s.paused = false,
        "disconnect" => {
            s.connected = false;
            s.paused = false;
            s.error = None;
            s.backfill_before = None;
            s.backfill_started = None;
            s.backfill_windows_done = false;
            s.accounts.clear();
        }
        _ => return Err(Error::Selection),
    }
    save(&tx, &s)?;
    schedule(root, sources(&tx)?.iter().any(|s| s.connected))?;
    if !s.connected {
        custody::remove(root, &credential(id)).map_err(|_| Error::Storage)?;
    }
    tx.commit()?;
    log::info!("lunchmoney: configured budget_id={id} action={action}");
    landing::repair_moves(root, &mut db, id)
}

fn fence(db: &Connection, source: &Source) -> Result<()> {
    if crate::work_continues()
        && sources(db)?.iter().any(|s| {
            s.id == source.id && s.connected && !s.paused && s.generation == source.generation
        })
    {
        Ok(())
    } else {
        Err(Error::Busy)
    }
}

fn load_live_client(root: &Path, s: &Source) -> Result<api::Client> {
    let custody::Loaded::Present(token) =
        custody::load(root, &credential(s.id)).map_err(|_| Error::Storage)?
    else {
        return Err(Error::Token);
    };
    let text = std::str::from_utf8(&token).map_err(|_| Error::Token)?;
    api::Client::live(text)
}

fn commit_checkpoint(db: &mut Connection, s: &Source) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    fence(&tx, s)?;
    save(&tx, s)?;
    tx.commit()?;
    Ok(())
}

fn partition_rows_by_year(rows: Rows) -> BTreeMap<i32, Rows> {
    let mut by_year: BTreeMap<i32, Rows> = BTreeMap::new();
    for (id, row) in rows {
        let year = row
            .bucket
            .0
            .get(..4)
            .and_then(|y| y.parse::<i32>().ok())
            .unwrap_or(0);
        by_year.entry(year).or_default().insert(id, row);
    }
    by_year
}

#[cfg(all(test, feature = "full-tests"))]
fn sync_budget_with_client(
    root: &Path,
    db: &mut Connection,
    s: &mut Source,
    client: &api::Client,
    staged: Option<StagedHistory>,
    on_progress: &(dyn Fn(SyncProgress) + Sync),
) -> Result<()> {
    let deferred =
        crate::publish::DeferredDrainOperations::new(crate::publish::NativePublicationOperations);
    let result =
        sync_budget_with_client_and_operations(root, db, s, client, staged, on_progress, &deferred);
    deferred.flush();
    result
}

fn sync_budget_with_client_and_operations(
    root: &Path,
    db: &mut Connection,
    s: &mut Source,
    client: &api::Client,
    staged: Option<StagedHistory>,
    on_progress: &(dyn Fn(SyncProgress) + Sync),
    ops: &dyn crate::publish::PublicationOperations,
) -> Result<()> {
    let selection: Selection = s.accounts.keys().cloned().collect();
    // Check whether db has changed after each API call without holding a non-Sync borrow across threads.
    let check_sync = || fence(db, s);
    check_sync()?;
    if client.budget(&check_sync)?.0 != s.id {
        return Err(Error::Changed);
    }
    let categories = client.names("categories", &check_sync)?;
    let tags = client.names("tags", &check_sync)?;
    let names = api::LookupNames {
        categories: &categories,
        tags: &tags,
    };
    let all_accounts = if (2..=3).contains(&selection.len()) {
        Some(client.accounts_detailed(&check_sync)?)
    } else {
        None
    };
    let filters = api::filter_plan(&selection, all_accounts.as_deref());

    // Steady-state incremental sync once initial backfill completed.
    if let Some(checked) = s.checked
        && !s.backfill_windows_done
        && s.backfill_before.is_none()
    {
        let started = jiff::Timestamp::now().as_second();
        on_progress(SyncProgress {
            phase: "checking",
            transactions: 0,
            current_year: None,
            oldest_year: None,
        });
        let since = jiff::Timestamp::from_second(checked - 300)
            .map(|t| t.to_string())
            .map_err(|_| Error::Storage)?;
        let rows = client.fetch_since(&filters, &selection, &since, names, &|| fence(db, s))?;
        let count = rows.len();
        landing::apply_with_operations(root, db, s, rows, ops)?;
        s.checked = Some(started.max(checked));
        s.error = None;
        commit_checkpoint(db, s)?;
        log::info!(
            "lunchmoney: incremental sync complete budget_id={} rows={count}",
            s.id
        );
        return Ok(());
    }

    // Backfill path (staged handoff or checkpointed newest-first yearly windows).
    let matching_staged = staged.filter(|st| st.matches(s.id, &selection));
    if !s.backfill_windows_done
        && s.backfill_before.is_none()
        && let Some(staged) = matching_staged
    {
        s.backfill_started = Some(staged.fetched_at);
        commit_checkpoint(db, s)?;
        let by_year = partition_rows_by_year(staged.rows);
        let oldest_year = by_year.keys().next().copied();
        let mut landed = 0usize;
        for (year, chunk) in by_year.into_iter().rev() {
            fence(db, s)?;
            landed += chunk.len();
            on_progress(SyncProgress {
                phase: "landing",
                transactions: landed,
                current_year: Some(year),
                oldest_year,
            });
            landing::apply_with_operations(root, db, s, chunk, ops)?;
            if year > 1900 {
                s.backfill_before = Some(format!("{:04}-12-31", year - 1));
                commit_checkpoint(db, s)?;
            }
        }
        s.backfill_windows_done = true;
        s.backfill_before = None;
        commit_checkpoint(db, s)?;
        log::info!(
            "lunchmoney: staged backfill windows landed budget_id={} rows={landed}",
            s.id
        );
    }

    if !s.backfill_windows_done {
        if s.backfill_started.is_none() {
            s.backfill_started = Some(jiff::Timestamp::now().as_second());
            commit_checkpoint(db, s)?;
        }
        let upper_date = if let Some(before) = s.backfill_before.as_deref() {
            api::parse_date(before)?
        } else {
            let mut top = today_utc();
            for &filter in &filters {
                if let Some(d) = client.probe_newest_date(filter, &|| fence(db, s))?
                    && d > top
                {
                    top = d;
                }
            }
            top
        };
        let mut oldest_found: Option<jiff::civil::Date> = None;
        let mut unordered = false;
        for &filter in &filters {
            match client.discover_oldest_date(filter, upper_date, &|| fence(db, s))? {
                api::DateBounds::Empty => (),
                api::DateBounds::Exact(d) => {
                    oldest_found = Some(match oldest_found {
                        Some(cur) if cur <= d => cur,
                        _ => d,
                    });
                }
                api::DateBounds::Unordered => {
                    unordered = true;
                    break;
                }
            }
        }

        if unordered {
            on_progress(SyncProgress {
                phase: "fetching",
                transactions: 0,
                current_year: None,
                oldest_year: None,
            });
            let rows = client.fetch_all_offset(&filters, &selection, names, &|| fence(db, s))?;
            landing::apply_with_operations(root, db, s, rows, ops)?;
            s.backfill_windows_done = true;
            s.backfill_before = None;
            commit_checkpoint(db, s)?;
        } else if let Some(oldest) = oldest_found {
            let oldest_year = i32::from(oldest.year());
            let upper_year = i32::from(upper_date.year());
            let mut total_landed = 0usize;
            for year in (oldest_year..=upper_year).rev() {
                fence(db, s)?;
                let start = if year == oldest_year {
                    oldest.to_string()
                } else {
                    format!("{year:04}-01-01")
                };
                let end = if year == upper_year {
                    upper_date.to_string()
                } else {
                    format!("{year:04}-12-31")
                };
                on_progress(SyncProgress {
                    phase: "fetching",
                    transactions: total_landed,
                    current_year: Some(year),
                    oldest_year: Some(oldest_year),
                });
                let mut year_rows = Rows::new();
                for &filter in &filters {
                    let chunk = client.fetch_pages(
                        filter,
                        Some((&start, &end)),
                        None,
                        &selection,
                        names,
                        &|| fence(db, s),
                    )?;
                    api::merge_rows(&mut year_rows, chunk);
                }
                total_landed += year_rows.len();
                on_progress(SyncProgress {
                    phase: "landing",
                    transactions: total_landed,
                    current_year: Some(year),
                    oldest_year: Some(oldest_year),
                });
                landing::apply_with_operations(root, db, s, year_rows, ops)?;
                if year > oldest_year {
                    s.backfill_before = Some(format!("{:04}-12-31", year - 1));
                    commit_checkpoint(db, s)?;
                }
            }
            s.backfill_windows_done = true;
            s.backfill_before = None;
            commit_checkpoint(db, s)?;
        } else {
            s.backfill_windows_done = true;
            s.backfill_before = None;
            commit_checkpoint(db, s)?;
        }
    }

    // Final delta catch-up covering any edits while backfill ran.
    let delta_started = jiff::Timestamp::now().as_second();
    on_progress(SyncProgress {
        phase: "checking",
        transactions: 0,
        current_year: None,
        oldest_year: None,
    });
    if let Some(started_at) = s.backfill_started {
        let since = jiff::Timestamp::from_second(started_at - 300)
            .map(|t| t.to_string())
            .map_err(|_| Error::Storage)?;
        let delta_rows =
            client.fetch_since(&filters, &selection, &since, names, &|| fence(db, s))?;
        landing::apply_with_operations(root, db, s, delta_rows, ops)?;
    }
    s.checked = Some(delta_started.max(s.checked.unwrap_or(0)));
    s.backfill_before = None;
    s.backfill_started = None;
    s.backfill_windows_done = false;
    s.error = None;
    commit_checkpoint(db, s)?;
    log::info!(
        "lunchmoney: backfill complete budget_id={} checked={:?}",
        s.id,
        s.checked
    );
    Ok(())
}

#[cfg(all(test, feature = "full-tests"))]
fn sync_one(
    root: &Path,
    snapshot: Source,
    lock_timeout: Duration,
    run_sync: impl FnOnce(&Path, &mut Connection, &mut Source) -> Result<()>,
) -> Result<()> {
    sync_one_with_operations(
        root,
        snapshot,
        lock_timeout,
        &crate::publish::NativePublicationOperations,
        |root, db, s, _ops| run_sync(root, db, s),
    )
}

fn sync_one_with_operations(
    root: &Path,
    snapshot: Source,
    lock_timeout: Duration,
    ops: &dyn crate::publish::PublicationOperations,
    run_sync: impl FnOnce(
        &Path,
        &mut Connection,
        &mut Source,
        &dyn crate::publish::PublicationOperations,
    ) -> Result<()>,
) -> Result<()> {
    let deferred = crate::publish::DeferredDrainOperations::new(ops);
    let run_lock = hold_lock(
        root.join(DIR).join(snapshot.id.to_string()),
        LockOptions {
            timeout: lock_timeout,
            ..Default::default()
        },
    )
    .map_err(|_| Error::Busy)?;
    let mut db = open(root)?;
    // A manual check may have committed after the scheduler enumerated the
    // budgets. Use its cursor even if this run fails or the clock went back.
    fence(&db, &snapshot)?;
    let mut s = sources(&db)?
        .into_iter()
        .find(|s| s.id == snapshot.id && s.generation == snapshot.generation)
        .ok_or(Error::Busy)?;
    landing::repair_moves_with_operations(root, &mut db, s.id, &deferred)?;
    fence(&db, &s)?;
    let result = run_sync(root, &mut db, &mut s, &deferred);
    let outcome = match result {
        Ok(()) => {
            fence(&db, &s)?;
            Ok(())
        }
        Err(Error::Busy | Error::Cancelled) => result,
        Err(e) => {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            fence(&tx, &s)?;
            // Reload latest persisted checkpoints so we don't clobber committed progress.
            if let Some(mut latest) = sources(&tx)?
                .into_iter()
                .find(|cur| cur.id == s.id && cur.generation == s.generation)
            {
                latest.error = Some(e.code().into());
                save(&tx, &latest)?;
                tx.commit()?;
            }
            Err(e)
        }
    };
    drop(db);
    drop(run_lock);
    deferred.flush();
    outcome
}

pub fn sync_budget(
    root: &Path,
    id: i64,
    staged: Option<StagedHistory>,
    wait_for_fence: bool,
    on_progress: &(dyn Fn(SyncProgress) + Sync),
) -> Result<()> {
    let target = configured(root)?
        .into_iter()
        .find(|s| s.id == id && s.connected && !s.paused)
        .ok_or(Error::Selection)?;
    let timeout = if wait_for_fence {
        RECONNECT_LOCK_TIMEOUT
    } else {
        INTERACTIVE_LOCK_TIMEOUT
    };
    sync_one_with_operations(
        root,
        target,
        timeout,
        &crate::publish::NativePublicationOperations,
        |root, db, s, ops| {
            let client = load_live_client(root, s)?;
            sync_budget_with_client_and_operations(root, db, s, &client, staged, on_progress, ops)
        },
    )
}

pub fn sync(root: &Path, id: Option<i64>) -> Result<()> {
    let mut result = Ok(());
    let lock_timeout = if id.is_some() {
        INTERACTIVE_LOCK_TIMEOUT
    } else {
        Duration::ZERO
    };
    for s in configured(root)? {
        if !s.connected
            || s.paused
            || id.is_some_and(|n| s.id != n)
            || (id.is_none() && matches!(s.error.as_deref(), Some("token" | "changed")))
        {
            continue;
        }
        let outcome = sync_one_with_operations(
            root,
            s,
            lock_timeout,
            &crate::publish::NativePublicationOperations,
            |root, db, s, ops| {
                let client = load_live_client(root, s)?;
                sync_budget_with_client_and_operations(root, db, s, &client, None, &|_| (), ops)
            },
        );
        if let Err(e) = outcome {
            if id.is_none() && e == Error::Busy {
                log::debug!("lunchmoney: scheduled sync skipped locked budget");
                continue;
            }
            result = Err(e);
        }
    }
    result
}

#[cfg(test)]
mod unit_tests {
    use super::api::Transport;
    use super::api::test_support::*;
    use super::*;
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    pub(super) fn base_transport(txns: Vec<Value>, unordered_date_probe: bool) -> Arc<FnTransport> {
        let txns = Arc::new(txns);
        Arc::new(FnTransport::new(move |path, query| match path {
            "me" => Ok(ok_json(
                json!({"account_id": 42, "budget_name": "Household"}),
            )),
            "plaid_accounts" => Ok(ok_json(json!({
                "plaid_accounts": [
                    {"id": 1, "institution_name": "Cedar", "name": "Cedar Checking", "display_name": "Cedar Cedar Checking", "status": "active"},
                    {"id": 2, "institution_name": "Harbor", "name": "Harbor Card", "display_name": "Harbor Card", "status": "active"},
                    {"id": 3, "institution_name": "Cedar", "name": "Cedar Savings", "display_name": "Cedar Cedar Savings", "status": "inactive"}
                ]
            }))),
            "manual_accounts" => Ok(ok_json(json!({"manual_accounts": []}))),
            "categories" => Ok(ok_json(json!({"categories": []}))),
            "tags" => Ok(ok_json(json!({"tags": []}))),
            "transactions" => {
                let plaid_f =
                    query_val(query, "plaid_account_id").and_then(|s| s.parse::<i64>().ok());
                let manual_f =
                    query_val(query, "manual_account_id").and_then(|s| s.parse::<i64>().ok());
                let start = query_val(query, "start_date");
                let end = query_val(query, "end_date");
                let since = query_val(query, "updated_since");
                let limit: usize = query_val(query, "limit").unwrap().parse().unwrap();
                let offset: usize = query_val(query, "offset").unwrap().parse().unwrap();

                let mut filtered: Vec<Value> = txns
                    .iter()
                    .filter(|t| {
                        let p = t["plaid_account_id"].as_i64();
                        let m = t["manual_account_id"].as_i64();
                        let acct_ok = match (plaid_f, manual_f) {
                            (Some(0), Some(0)) => p.is_none() && m.is_none(),
                            (Some(pid), None) => p == Some(pid),
                            (None, Some(mid)) => m == Some(mid),
                            _ => true,
                        };
                        let d = t["date"].as_str().unwrap();
                        let date_ok = start.is_none_or(|s| d >= s) && end.is_none_or(|e| d <= e);
                        let since_ok = since.is_none_or(|s| t["updated_at"].as_str().unwrap() >= s);
                        acct_ok && date_ok && since_ok
                    })
                    .cloned()
                    .collect();

                if start.is_some() && end.is_some() && !unordered_date_probe {
                    filtered.sort_by(|a, b| {
                        a["date"]
                            .as_str()
                            .cmp(&b["date"].as_str())
                            .then_with(|| a["id"].as_i64().cmp(&b["id"].as_i64()))
                    });
                } else {
                    filtered.sort_by(|a, b| {
                        b["date"]
                            .as_str()
                            .cmp(&a["date"].as_str())
                            .then_with(|| b["id"].as_i64().cmp(&a["id"].as_i64()))
                    });
                }

                let slice: Vec<Value> = filtered.iter().skip(offset).take(limit).cloned().collect();
                let has_more = offset + slice.len() < filtered.len();
                Ok(ok_json(
                    json!({"has_more": has_more, "transactions": slice}),
                ))
            }
            _ => Err(TransportError::Unavailable),
        }))
    }

    #[test]
    fn estimate_handles_empty_small_multi_year_unordered_and_large_approx_modes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let clock = Arc::new(FakeClock::new(1_700_000_000));

        // 1. 0-transaction selection
        let client_empty = api::Client::with_parts(base_transport(vec![], false), clock.clone());
        let out_empty = estimate_with_client(
            root,
            &client_empty,
            42,
            &Selection::from(["cash".into()]),
            100,
            &|| Ok(()),
            &|_| (),
        )
        .unwrap();
        assert_eq!(out_empty.summary["segments"], 0);
        assert_eq!(out_empty.summary["days"], 0);
        assert_eq!(out_empty.summary["thoughts"], 0);
        assert_eq!(out_empty.summary["transactions"], 0);
        assert!(out_empty.summary["oldest_date"].is_null());
        assert!(out_empty.summary["newest_date"].is_null());
        assert_eq!(out_empty.summary["approximate"], false);

        // 2. Small selection (<= 2000, !has_more): exact + staged in 1 page
        let small_rows = vec![
            synth_item(1, "2026-01-10", Some(1), None),
            synth_item(2, "2026-01-10", Some(1), None),
            synth_item(3, "2025-05-03", Some(2), None),
        ];
        let client_small =
            api::Client::with_parts(base_transport(small_rows.clone(), false), clock.clone());
        let out_small = estimate_with_client(
            root,
            &client_small,
            42,
            &Selection::from(["synced.1".into()]),
            100,
            &|| Ok(()),
            &|_| (),
        )
        .unwrap();
        assert_eq!(out_small.summary["transactions"], 2);
        assert_eq!(out_small.summary["segments"], 1);
        assert_eq!(out_small.summary["days"], 1);
        assert_eq!(out_small.summary["oldest_date"], "2026-01-10");
        assert_eq!(out_small.summary["newest_date"], "2026-01-10");
        assert_eq!(out_small.summary["approximate"], false);
        assert_eq!(out_small.staged.unwrap().transaction_count(), 2);

        // 3. Multi-year exact staged (> 2000 rows forces has_more=true on page0, <= threshold)
        // Also includes an unselected account with older/newer dates to prove provenance isolation.
        let mut multi_rows = Vec::new();
        for i in 0..2100_i64 {
            let year = 2023 + (i % 4);
            let month = 1 + ((i / 4) % 12);
            let day = 1 + ((i / 48) % 28);
            multi_rows.push(synth_item(
                i + 1,
                &format!("{year:04}-{month:02}-{day:02}"),
                Some(1),
                None,
            ));
        }
        multi_rows.push(synth_item(9001, "2018-01-01", Some(2), None));
        multi_rows.push(synth_item(9002, "2027-06-01", Some(2), None));
        let client_multi =
            api::Client::with_parts(base_transport(multi_rows.clone(), false), clock.clone());
        let progress_seen = Arc::new(Mutex::new(Vec::new()));
        let progress_seen_c = Arc::clone(&progress_seen);
        let out_multi = estimate_with_client(
            root,
            &client_multi,
            42,
            &Selection::from(["synced.1".into()]),
            5000,
            &|| Ok(()),
            &move |p| progress_seen_c.lock().unwrap().push(p),
        )
        .unwrap();
        assert_eq!(out_multi.summary["transactions"], 2100);
        assert_eq!(out_multi.summary["oldest_date"], "2023-01-01");
        assert_eq!(out_multi.summary["newest_date"], "2026-12-28");
        assert_eq!(out_multi.summary["approximate"], false);
        assert!(out_multi.staged.is_some());
        assert!(!progress_seen.lock().unwrap().is_empty());

        // 4. Negative control: unordered date probe falls back to full offset paging without losing older years!
        let client_unordered =
            api::Client::with_parts(base_transport(multi_rows.clone(), true), clock.clone());
        let out_unordered = estimate_with_client(
            root,
            &client_unordered,
            42,
            &Selection::from(["synced.1".into()]),
            5000,
            &|| Ok(()),
            &|_| (),
        )
        .unwrap();
        assert_eq!(out_unordered.summary["transactions"], 2100);
        assert_eq!(out_unordered.summary["oldest_date"], "2023-01-01");

        // 5. Large budget exceeding parameterized threshold (2050) switches to O(log N) approximate mode.
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_c = Arc::clone(&calls);
        let inner = base_transport(multi_rows.clone(), false);
        let counted = Arc::new(FnTransport::new(move |p, q| {
            if p == "transactions" {
                calls_c.fetch_add(1, Ordering::AcqRel);
            }
            inner.get(p, q)
        }));
        let client_large = api::Client::with_parts(counted, clock.clone());
        let out_large = estimate_with_client(
            root,
            &client_large,
            42,
            &Selection::from(["synced.1".into(), "synced.2".into()]),
            2050,
            &|| Ok(()),
            &|_| (),
        )
        .unwrap();
        assert_eq!(out_large.summary["approximate"], true);
        assert_eq!(out_large.summary["unknown"], false);
        assert!(out_large.staged.is_none());
        let segs = out_large.summary["segments"].as_u64().unwrap();
        let days = out_large.summary["days"].as_u64().unwrap();
        assert!(segs > 0);
        assert!(days <= segs);
        assert!(
            calls.load(Ordering::Acquire) < 25,
            "O(log N) path must stay bounded"
        );

        // 5b. Mixed small (>2000, <=threshold) + large (>threshold) per-account filters:
        // must neither double-count large filter's page0 nor truncate the smaller filter.
        let mut mixed_rows = Vec::new();
        for i in 0..2200_i64 {
            let year = 2024 + (i % 3);
            let month = 1 + ((i / 3) % 12);
            let day = 1 + ((i / 36) % 28);
            mixed_rows.push(synth_item(
                i + 1,
                &format!("{year:04}-{month:02}-{day:02}"),
                Some(1),
                None,
            ));
        }
        for i in 0..2100_i64 {
            let year = 2023 + (i % 4);
            let month = 1 + ((i / 4) % 12);
            let day = 1 + ((i / 48) % 28);
            mixed_rows.push(synth_item(
                10_000 + i + 1,
                &format!("{year:04}-{month:02}-{day:02}"),
                Some(2),
                None,
            ));
        }
        // Third active account (unselected) with extreme dates to prove per-account filtering & provenance.
        mixed_rows.push(synth_item(99_001, "2015-01-01", None, Some(5)));
        mixed_rows.push(synth_item(99_002, "2028-01-01", None, Some(5)));
        let mixed_txns = Arc::new(mixed_rows);
        let mixed_transport = Arc::new(FnTransport::new(move |path, query| match path {
            "me" => Ok(ok_json(
                json!({"account_id": 42, "budget_name": "Household"}),
            )),
            "plaid_accounts" => Ok(ok_json(json!({
                "plaid_accounts": [
                    {"id": 1, "institution_name": "A", "name": "A", "display_name": "A", "status": "active"},
                    {"id": 2, "institution_name": "B", "name": "B", "display_name": "B", "status": "active"}
                ]
            }))),
            "manual_accounts" => Ok(ok_json(json!({
                "manual_accounts": [
                    {"id": 5, "institution_name": "C", "name": "C", "display_name": "C", "status": "active", "closed_on": null}
                ]
            }))),
            "categories" => Ok(ok_json(json!({"categories": []}))),
            "tags" => Ok(ok_json(json!({"tags": []}))),
            "transactions" => {
                let plaid_f =
                    query_val(query, "plaid_account_id").and_then(|s| s.parse::<i64>().ok());
                let manual_f =
                    query_val(query, "manual_account_id").and_then(|s| s.parse::<i64>().ok());
                let start = query_val(query, "start_date");
                let end = query_val(query, "end_date");
                let limit: usize = query_val(query, "limit").unwrap().parse().unwrap();
                let offset: usize = query_val(query, "offset").unwrap().parse().unwrap();
                let mut filtered: Vec<Value> = mixed_txns
                    .iter()
                    .filter(|t| {
                        let p = t["plaid_account_id"].as_i64();
                        let m = t["manual_account_id"].as_i64();
                        let acct_ok = match (plaid_f, manual_f) {
                            (Some(0), Some(0)) => p.is_none() && m.is_none(),
                            (Some(pid), None) => p == Some(pid),
                            (None, Some(mid)) => m == Some(mid),
                            _ => true,
                        };
                        let d = t["date"].as_str().unwrap();
                        acct_ok && start.is_none_or(|s| d >= s) && end.is_none_or(|e| d <= e)
                    })
                    .cloned()
                    .collect();
                if start.is_some() && end.is_some() {
                    filtered.sort_by(|a, b| a["date"].as_str().cmp(&b["date"].as_str()));
                } else {
                    filtered.sort_by(|a, b| b["date"].as_str().cmp(&a["date"].as_str()));
                }
                let slice: Vec<Value> = filtered.iter().skip(offset).take(limit).cloned().collect();
                let has_more = offset + slice.len() < filtered.len();
                Ok(ok_json(
                    json!({"has_more": has_more, "transactions": slice}),
                ))
            }
            _ => Err(TransportError::Unavailable),
        }));
        let client_mixed = api::Client::with_parts(mixed_transport, clock.clone());
        let out_mixed = estimate_with_client(
            root,
            &client_mixed,
            42,
            &Selection::from(["synced.1".into(), "synced.2".into()]),
            2150,
            &|| Ok(()),
            &|_| (),
        )
        .unwrap();
        assert_eq!(out_mixed.summary["approximate"], true);
        let mixed_txns_est = out_mixed.summary["transactions"].as_u64().unwrap();
        assert!(
            (4000..=4600).contains(&mixed_txns_est),
            "expected ~4300 without double-count or truncation, got {mixed_txns_est}"
        );
        assert_eq!(out_mixed.summary["oldest_date"], "2023-01-01");
        assert_eq!(out_mixed.summary["newest_date"], "2026-12-28");

        // 6. Unfiltered sparse selection in large budget returns unknown=true instead of false zero.
        let mut sparse_rows = Vec::new();
        for i in 0..2060_i64 {
            sparse_rows.push(synth_item(i + 1, "2026-01-15", Some(1), None));
        }
        let client_sparse = api::Client::with_parts(base_transport(sparse_rows, false), clock);
        let out_sparse = estimate_with_client(
            root,
            &client_sparse,
            42,
            &Selection::from([
                "synced.1".into(),
                "synced.2".into(),
                "synced.3".into(),
                "cash".into(),
            ]),
            2050,
            &|| Ok(()),
            &|_| (),
        )
        .unwrap();
        assert_eq!(out_sparse.summary["approximate"], true);
        assert_eq!(out_sparse.summary["unknown"], false);

        // Now force 0 matched rows in unfiltered >threshold stream (e.g. 4 accounts selected where only an unselected manual account has rows).
        let mut only_unselected = Vec::new();
        for i in 0..2060_i64 {
            only_unselected.push(synth_item(i + 1, "2026-01-15", None, Some(99)));
        }
        let client_zero_sample = api::Client::with_parts(
            base_transport(only_unselected, false),
            Arc::new(FakeClock::new(1_700_000_000)),
        );
        let out_unknown = estimate_with_client(
            root,
            &client_zero_sample,
            42,
            &Selection::from([
                "synced.1".into(),
                "synced.2".into(),
                "synced.3".into(),
                "cash".into(),
            ]),
            2050,
            &|| Ok(()),
            &|_| (),
        )
        .unwrap();
        assert_eq!(out_unknown.summary["approximate"], true);
        assert_eq!(out_unknown.summary["unknown"], true);
        assert!(out_unknown.summary["segments"].is_null());
    }

    #[test]
    fn legacy_source_json_without_backfill_fields_deserializes_cleanly() {
        let legacy = r#"{"id":23,"name":"budget","accounts":{"cash":""},"connected":true,"paused":false,"generation":2,"checked":1700000000,"error":null}"#;
        let parsed: Source = serde_json::from_str(legacy).unwrap();
        assert_eq!(parsed.id, 23);
        assert_eq!(parsed.backfill_before, None);
        assert_eq!(parsed.backfill_started, None);
        assert!(!parsed.backfill_windows_done);
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::api::test_support::*;
    use super::*;
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    fn make_source(id: i64, checked: Option<i64>) -> Source {
        Source {
            id,
            name: "budget".into(),
            accounts: BTreeMap::from([("cash".into(), String::new())]),
            connected: true,
            paused: false,
            generation: 1,
            checked,
            error: None,
            backfill_before: None,
            backfill_started: None,
            backfill_windows_done: false,
        }
    }

    #[test]
    fn budget_controls_fence_inflight_publication_and_remove_only_their_credential() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let mut db = open(root).unwrap();
        let s = make_source(23, Some(1500));
        let other = make_source(24, Some(1500));
        for src in [&s, &other] {
            save(&db, src).unwrap();
        }
        schedule(root, true).unwrap();
        let config = root.join("config/schedules.json");
        let entries = || serde_json::from_slice::<Value>(&std::fs::read(&config).unwrap()).unwrap();
        assert_eq!(
            entries()["sync:lunchmoney"]["cmd"],
            json!([
                "solstone",
                "journal",
                "importer",
                "--sync",
                "lunchmoney",
                "--save",
                "--scheduled"
            ])
        );
        for src in [&s, &other] {
            std::fs::write(root.join(credential(src.id)), b"synthetic-secret").unwrap();
        }
        assert!(
            !status(root)
                .unwrap()
                .to_string()
                .contains("synthetic-secret")
        );
        // A failure on any page cannot consume the prior checkpoint.
        assert_eq!(
            sync_one(root, s.clone(), Duration::ZERO, |_, _, _| Err(
                Error::Limited
            )),
            Err(Error::Limited)
        );
        assert_eq!(configured(root).unwrap()[0].checked, Some(1500));
        assert_eq!(
            configured(root).unwrap()[0].error.as_deref(),
            Some("limited")
        );

        // A slower response finishes after the owner pauses the source; Busy never persists into error.
        let mut clean = configured(root).unwrap().remove(0);
        clean.error = None;
        save(&db, &clean).unwrap();
        let delayed = sync_one(root, clean.clone(), Duration::ZERO, |_, _, _| {
            configure(root, 23, "pause")?;
            Ok(())
        });
        assert_eq!(delayed, Err(Error::Busy));
        assert_eq!(configured(root).unwrap()[0].error, None);
        configure(root, 23, "resume").unwrap();
        assert_eq!(
            landing::apply(root, &mut db, &s, Rows::new()),
            Err(Error::Busy)
        );
        let current = configured(root).unwrap().remove(0);
        assert_eq!(current.checked, Some(1500));
        configure(root, 23, "disconnect").unwrap();
        assert_eq!(
            landing::apply(root, &mut db, &current, Rows::new()),
            Err(Error::Busy)
        );
        assert!(!root.join(credential(23)).exists());
        assert!(root.join(credential(24)).exists());
        assert!(entries()["sync:lunchmoney"].is_object());
        fence(&db, &other).unwrap();
        sync_one(root, other.clone(), Duration::ZERO, |_, db, src| {
            src.checked = Some(jiff::Timestamp::now().as_second());
            src.error = None;
            commit_checkpoint(db, src)
        })
        .unwrap();
        let checked = configured(root).unwrap()[1].checked.unwrap();
        assert!(checked > 1500);
        assert_eq!(
            sync_one(root, other, Duration::ZERO, |_, _, fresh| {
                assert_eq!(fresh.checked, Some(checked));
                Err(Error::Limited)
            }),
            Err(Error::Limited)
        );
        assert_eq!(configured(root).unwrap()[1].checked, Some(checked));
        configure(root, 24, "disconnect").unwrap();
        assert!(entries().get("sync:lunchmoney").is_none());
    }

    #[test]
    fn staged_handoff_lands_newest_first_catches_delta_edits_and_recovers_from_delta_failure() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let db = open(root).unwrap();
        let s = make_source(23, None);
        save(&db, &s).unwrap();

        let staged_rows = vec![
            synth_item(1, "2024-03-01", None, None),
            synth_item(2, "2026-02-01", None, None),
        ];
        let mut edited = synth_item(2, "2026-02-01", None, None);
        edited["payee"] = json!("Edited After Estimate");
        edited["updated_at"] = json!("2026-12-20T12:00:00Z");

        let fail_delta_attempts = Arc::new(AtomicUsize::new(0));
        let fail_delta_c = Arc::clone(&fail_delta_attempts);
        let since_calls = Arc::new(AtomicUsize::new(0));
        let since_calls_c = Arc::clone(&since_calls);
        let edited_c = edited.clone();
        let transport = Arc::new(FnTransport::new(move |path, query| match path {
            "me" => Ok(ok_json(json!({"account_id": 23, "budget_name": "B"}))),
            "plaid_accounts" => Ok(ok_json(json!({"plaid_accounts": []}))),
            "manual_accounts" => Ok(ok_json(json!({"manual_accounts": []}))),
            "categories" => Ok(ok_json(json!({"categories": []}))),
            "tags" => Ok(ok_json(json!({"tags": []}))),
            "transactions" => {
                if query_val(query, "updated_since").is_some() {
                    since_calls_c.fetch_add(1, Ordering::AcqRel);
                    // Fail twice so the client's retry-once also fails on the first sync run.
                    if fail_delta_c.fetch_add(1, Ordering::AcqRel) < 2 {
                        return Err(TransportError::Timeout);
                    }
                    return Ok(ok_json(
                        json!({"has_more": false, "transactions": [edited_c.clone()]}),
                    ));
                }
                panic!("staged handoff should not re-fetch historical windows");
            }
            _ => Err(TransportError::Unavailable),
        }));
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let client = api::Client::with_parts(transport, clock);

        let (projected, _) = api::project_items(
            &staged_rows,
            &Selection::from(["cash".into()]),
            &BTreeMap::new(),
            &BTreeMap::new(),
        )
        .unwrap();
        let staged = StagedHistory {
            budget_id: 23,
            selected: Selection::from(["cash".into()]),
            fetched_at: 1_700_000_000,
            rows: projected,
        };

        // First attempt lands all staged years durably, marks backfill_windows_done=true, then fails delta with Timeout.
        let err = sync_one(root, s.clone(), Duration::ZERO, |root, db, src| {
            sync_budget_with_client(root, db, src, &client, Some(staged), &|_| ())
        });
        assert_eq!(err, Err(Error::Timeout));
        let after_fail = configured(root).unwrap().remove(0);
        assert!(after_fail.checked.is_none());
        assert!(after_fail.backfill_windows_done);
        assert_eq!(after_fail.error.as_deref(), Some("timeout"));
        assert!(
            root.join("chronicle/20260201/lunchmoney.23/120000_300/transaction_rows.jsonl")
                .exists()
        );
        assert!(
            root.join("chronicle/20240301/lunchmoney.23/120000_300/transaction_rows.jsonl")
                .exists()
        );

        // Second attempt skips historical windows completely and runs only the delta pass!
        sync_one(root, after_fail, Duration::ZERO, |root, db, src| {
            sync_budget_with_client(root, db, src, &client, None, &|_| ())
        })
        .unwrap();
        let done = configured(root).unwrap().remove(0);
        assert!(done.checked.is_some());
        assert!(!done.backfill_windows_done);
        assert!(done.backfill_before.is_none());
        assert!(done.error.is_none());
        assert_eq!(since_calls.load(Ordering::Acquire), 3);
        let content = std::fs::read_to_string(
            root.join("chronicle/20260201/lunchmoney.23/120000_300/transaction_rows.jsonl"),
        )
        .unwrap();
        assert!(content.contains("Edited After Estimate"));
        drop(db);
    }

    #[test]
    fn unstaged_backfill_checkpoints_newest_first_resumes_after_fault_and_handles_scheduled_busy() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let db = open(root).unwrap();
        let s = make_source(23, None);
        save(&db, &s).unwrap();
        drop(db);

        let all_txns = Arc::new(vec![
            synth_item(1, "2024-06-15", None, None),
            synth_item(2, "2025-06-15", None, None),
            synth_item(3, "2026-06-15", None, None),
        ]);
        let fail_2025_attempts = Arc::new(AtomicUsize::new(0));
        let fail_2025_c = Arc::clone(&fail_2025_attempts);
        let fetched_windows = Arc::new(Mutex::new(Vec::new()));
        let fetched_windows_c = Arc::clone(&fetched_windows);
        let txns_c = Arc::clone(&all_txns);
        let transport = Arc::new(FnTransport::new(move |path, query| match path {
            "me" => Ok(ok_json(json!({"account_id": 23, "budget_name": "B"}))),
            "plaid_accounts" => Ok(ok_json(json!({"plaid_accounts": []}))),
            "manual_accounts" => Ok(ok_json(json!({"manual_accounts": []}))),
            "categories" => Ok(ok_json(json!({"categories": []}))),
            "tags" => Ok(ok_json(json!({"tags": []}))),
            "transactions" => {
                if query_val(query, "updated_since").is_some() {
                    return Ok(ok_json(json!({"has_more": false, "transactions": []})));
                }
                let start = query_val(query, "start_date");
                let end = query_val(query, "end_date");
                let limit: usize = query_val(query, "limit").unwrap().parse().unwrap();
                if limit > 1
                    && let (Some(st), Some(en)) = (start, end)
                {
                    fetched_windows_c
                        .lock()
                        .unwrap()
                        .push((st.to_owned(), en.to_owned()));
                    if st.starts_with("2025-") && fail_2025_c.fetch_add(1, Ordering::AcqRel) < 2 {
                        return Err(TransportError::Unavailable);
                    }
                }
                let mut rows: Vec<Value> = txns_c
                    .iter()
                    .filter(|t| {
                        let d = t["date"].as_str().unwrap();
                        start.is_none_or(|s| d >= s) && end.is_none_or(|e| d <= e)
                    })
                    .cloned()
                    .collect();
                if start.is_some() && end.is_some() {
                    rows.sort_by(|a, b| a["date"].as_str().cmp(&b["date"].as_str()));
                } else {
                    rows.sort_by(|a, b| b["date"].as_str().cmp(&a["date"].as_str()));
                }
                let out: Vec<Value> = rows.iter().take(limit).cloned().collect();
                let more = out.len() < rows.len();
                Ok(ok_json(json!({"has_more": more, "transactions": out})))
            }
            _ => Err(TransportError::Unavailable),
        }));
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let client = api::Client::with_parts(transport, clock);

        // First run lands 2026 durably, commits backfill_before=2025-12-31, then fails on 2025.
        let first = sync_one(root, s, Duration::ZERO, |root, db, src| {
            sync_budget_with_client(root, db, src, &client, None, &|_| ())
        });
        assert_eq!(first, Err(Error::Unavailable));
        let mid = configured(root).unwrap().remove(0);
        assert!(mid.checked.is_none());
        assert_eq!(mid.backfill_before.as_deref(), Some("2025-12-31"));
        assert!(
            root.join("chronicle/20260615/lunchmoney.23/120000_300/transaction_rows.jsonl")
                .exists()
        );
        assert!(
            !root
                .join("chronicle/20250615/lunchmoney.23/120000_300/transaction_rows.jsonl")
                .exists()
        );

        // Holding the budget lock makes scheduled sync(root, None) treat Busy as non-fatal without recording error.
        let db_clear = open(root).unwrap();
        let mut clean_mid = mid.clone();
        clean_mid.error = None;
        save(&db_clear, &clean_mid).unwrap();
        drop(db_clear);
        let held = hold_lock(
            root.join(DIR).join("23"),
            LockOptions {
                timeout: Duration::ZERO,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(is_budget_locked(root, 23));
        assert_eq!(sync(root, None), Ok(()));
        assert_eq!(configured(root).unwrap()[0].error, None);
        drop(held);
        assert!(!is_budget_locked(root, 23));

        // Second run resumes at 2025-12-31 without re-fetching 2026!
        fetched_windows.lock().unwrap().clear();
        sync_one(root, mid, Duration::ZERO, |root, db, src| {
            sync_budget_with_client(root, db, src, &client, None, &|_| ())
        })
        .unwrap();
        let resumed_windows = fetched_windows.lock().unwrap().clone();
        assert!(
            !resumed_windows
                .iter()
                .any(|(st, _)| st.starts_with("2026-"))
        );
        assert!(
            resumed_windows
                .iter()
                .any(|(st, _)| st.starts_with("2025-"))
        );
        assert!(
            resumed_windows
                .iter()
                .any(|(st, _)| st.starts_with("2024-"))
        );
        let done = configured(root).unwrap().remove(0);
        assert!(done.checked.is_some());
        assert!(done.backfill_before.is_none());
        assert!(done.backfill_started.is_none());
        assert!(!done.backfill_windows_done);
        assert!(
            root.join("chronicle/20240615/lunchmoney.23/120000_300/transaction_rows.jsonl")
                .exists()
        );

        // Reconnect clears all prior backfill state.
        let db = open(root).unwrap();
        let mut dirty = configured(root).unwrap().remove(0);
        dirty.backfill_before = Some("2022-12-31".into());
        dirty.backfill_started = Some(100);
        dirty.backfill_windows_done = true;
        save(&db, &dirty).unwrap();
        drop(db);
        connect_with_client(
            root,
            &client,
            "synthetic-token",
            23,
            &Selection::from(["cash".into()]),
        )
        .unwrap();
        let reconnected = configured(root).unwrap().remove(0);
        assert!(reconnected.checked.is_none());
        assert!(reconnected.backfill_before.is_none());
        assert!(reconnected.backfill_started.is_none());
        assert!(!reconnected.backfill_windows_done);
        assert_eq!(
            status(root).unwrap()["budgets"][0]["backfill_incomplete"],
            true
        );
    }

    #[test]
    fn unordered_server_backfill_falls_back_to_complete_offset_paging_without_truncating() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let db = open(root).unwrap();
        let s = make_source(25, None);
        save(&db, &s).unwrap();
        drop(db);

        let all_txns = Arc::new(vec![
            synth_item(1, "2020-02-01", None, None),
            synth_item(2, "2026-02-01", None, None),
        ]);
        let txns_c = Arc::clone(&all_txns);
        let transport = Arc::new(FnTransport::new(move |path, query| match path {
            "me" => Ok(ok_json(json!({"account_id": 25, "budget_name": "B"}))),
            "plaid_accounts" => Ok(ok_json(json!({"plaid_accounts": []}))),
            "manual_accounts" => Ok(ok_json(json!({"manual_accounts": []}))),
            "categories" => Ok(ok_json(json!({"categories": []}))),
            "tags" => Ok(ok_json(json!({"tags": []}))),
            "transactions" => {
                if query_val(query, "updated_since").is_some() {
                    return Ok(ok_json(json!({"has_more": false, "transactions": []})));
                }
                let start = query_val(query, "start_date");
                let end = query_val(query, "end_date");
                let limit: usize = query_val(query, "limit").unwrap().parse().unwrap();
                let offset: usize = query_val(query, "offset").unwrap().parse().unwrap();
                // Always newest-first even with start_date/end_date!
                let mut rows: Vec<Value> = txns_c
                    .iter()
                    .filter(|t| {
                        let d = t["date"].as_str().unwrap();
                        start.is_none_or(|s| d >= s) && end.is_none_or(|e| d <= e)
                    })
                    .cloned()
                    .collect();
                rows.sort_by(|a, b| b["date"].as_str().cmp(&a["date"].as_str()));
                let out: Vec<Value> = rows.iter().skip(offset).take(limit).cloned().collect();
                let more = offset + out.len() < rows.len();
                Ok(ok_json(json!({"has_more": more, "transactions": out})))
            }
            _ => Err(TransportError::Unavailable),
        }));
        let client = api::Client::with_parts(transport, Arc::new(FakeClock::new(1_700_000_000)));
        sync_one(root, s, Duration::ZERO, |root, db, src| {
            sync_budget_with_client(root, db, src, &client, None, &|_| ())
        })
        .unwrap();
        assert!(
            root.join("chronicle/20260201/lunchmoney.25/120000_300/transaction_rows.jsonl")
                .exists()
        );
        assert!(
            root.join("chronicle/20200201/lunchmoney.25/120000_300/transaction_rows.jsonl")
                .exists()
        );
        let done = configured(root).unwrap().remove(0);
        assert!(done.checked.is_some());
    }

    #[test]
    fn sync_coalesces_drain_across_years_and_repair_moves_after_releasing_locks() {
        use crate::publish::{
            CreatedSegment, NativePublicationOperations, PublicationOperations, QueueFileOutcome,
        };
        use solstone_core_segment::{StreamAdvance, UnboundStreamAdvanceError};

        struct RecordingOps {
            drains: Mutex<Vec<String>>,
            lock_available_on_drain: Mutex<Vec<bool>>,
            budget_lock_free_on_drain: Mutex<Vec<bool>>,
            sqlite_tx_available_on_drain: Mutex<Vec<bool>>,
        }
        impl PublicationOperations for RecordingOps {
            fn advance_stream(
                &self,
                journal: &Path,
                segment: &CreatedSegment,
            ) -> std::result::Result<StreamAdvance, UnboundStreamAdvanceError> {
                NativePublicationOperations.advance_stream(journal, segment)
            }
            fn enqueue_path(
                &self,
                journal: &Path,
                path: &Path,
            ) -> std::result::Result<QueueFileOutcome, String> {
                NativePublicationOperations.enqueue_path(journal, path)
            }
            fn touch_stream_health_marker(
                &self,
                journal: &Path,
                day: &str,
            ) -> std::result::Result<(), String> {
                NativePublicationOperations.touch_stream_health_marker(journal, day)
            }
            fn touch_body_marker(
                &self,
                journal: &Path,
                day: &str,
            ) -> std::result::Result<(), String> {
                NativePublicationOperations.touch_body_marker(journal, day)
            }
            fn emit_observed(&self, _: &Path, _: Option<&str>, _: &str, _: &str, _: &str) {}
            fn emit_enrichment_ready(
                &self,
                _: &Path,
                _: Option<&str>,
                _: &str,
                _: &str,
                _: &[String],
                _: u64,
            ) {
            }
            fn emit_drain(&self, journal: &Path, _: Option<&str>, day: &str) {
                // Drain flush must run AFTER per-budget lock, hold_source_mutation, and SQLite tx release.
                let lock_free =
                    solstone_core_segment::hold_source_mutation(journal, "lunchmoney").is_ok();
                let budget_lock_free = !is_budget_locked(journal, 42);
                let sqlite_free = open(journal).ok().is_some_and(|mut conn| {
                    conn.transaction_with_behavior(TransactionBehavior::Immediate)
                        .is_ok()
                });
                self.lock_available_on_drain.lock().unwrap().push(lock_free);
                self.budget_lock_free_on_drain
                    .lock()
                    .unwrap()
                    .push(budget_lock_free);
                self.sqlite_tx_available_on_drain
                    .lock()
                    .unwrap()
                    .push(sqlite_free);
                self.drains.lock().unwrap().push(day.to_owned());
            }
        }

        let new_ops = || RecordingOps {
            drains: Mutex::new(Vec::new()),
            lock_available_on_drain: Mutex::new(Vec::new()),
            budget_lock_free_on_drain: Mutex::new(Vec::new()),
            sqlite_tx_available_on_drain: Mutex::new(Vec::new()),
        };

        // Helper: seed an interrupted move of txn 99 from 20240110 (where sibling txn 100 remains,
        // so retiring 99 rewrites the non-empty old segment and notifies ops) to 20240111.
        let seed_pending_move = |root: &Path| {
            let old_dir = root.join("chronicle/20240110/lunchmoney.42/120000_300");
            let new_dir = root.join("chronicle/20240111/lunchmoney.42/120000_300");
            std::fs::create_dir_all(&old_dir).unwrap();
            std::fs::create_dir_all(&new_dir).unwrap();
            let row_99 = json!({
                "id": 99,
                "date": "2024-01-10",
                "payee": "Moved",
                "amount": "4.00",
                "currency": "usd",
                "account": "Checking",
                "updated_at": "2024-01-10T12:00:00Z"
            });
            let row_100 = json!({
                "id": 100,
                "date": "2024-01-10",
                "payee": "Sibling",
                "amount": "6.00",
                "currency": "usd",
                "account": "Checking",
                "updated_at": "2024-01-10T12:00:00Z"
            });
            std::fs::write(
                old_dir.join("transaction_rows.jsonl"),
                format!("{row_99}\n{row_100}\n"),
            )
            .unwrap();
            std::fs::write(
                new_dir.join("transaction_rows.jsonl"),
                format!("{row_99}\n"),
            )
            .unwrap();
            let db = open(root).unwrap();
            db.execute(
                "INSERT OR REPLACE INTO places VALUES (42, 99, '20240111', '120000_300', '2024-01-11T12:00:00Z')",
                [],
            )
            .unwrap();
            db.execute(
                "INSERT OR REPLACE INTO places VALUES (42, 100, '20240110', '120000_300', '2024-01-10T12:00:00Z')",
                [],
            )
            .unwrap();
            db.execute(
                "INSERT OR REPLACE INTO moves VALUES (42, 99, '20240110', '120000_300', '2024-01-10T12:00:00Z')",
                [],
            )
            .unwrap();
            let pending: i64 = db
                .query_row("SELECT count(*) FROM moves WHERE budget=42", [], |r| {
                    r.get(0)
                })
                .unwrap();
            assert_eq!(pending, 1);
        };

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let txns = vec![
            synth_item(1, "2024-06-15", Some(1), None),
            synth_item(2, "2025-07-10", Some(1), None),
            synth_item(3, "2026-08-20", Some(1), None),
        ];
        let transport = unit_tests::base_transport(txns, false);
        let client = api::Client::with_parts(transport, Arc::new(FakeClock::new(1_700_000_000)));
        let selected: Selection = ["synced.1".to_owned()].into_iter().collect();
        connect_with_client(root, &client, "tok", 42, &selected).unwrap();

        // 0. Prove repair_moves routes through deferred ops (fails if reverted to uncoalesced repair_moves).
        seed_pending_move(root);
        let repair_only_ops = new_ops();
        let snap0 = configured(root).unwrap().into_iter().next().unwrap();
        sync_one_with_operations(
            root,
            snap0,
            Duration::ZERO,
            &repair_only_ops,
            |_, _, _, _| Ok(()),
        )
        .unwrap();
        let remaining0: i64 = open(root)
            .unwrap()
            .query_row("SELECT count(*) FROM moves WHERE budget=42", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(remaining0, 0);
        assert_eq!(*repair_only_ops.drains.lock().unwrap(), ["20240110"]);
        assert_eq!(
            *repair_only_ops.lock_available_on_drain.lock().unwrap(),
            [true]
        );
        assert_eq!(
            *repair_only_ops.budget_lock_free_on_drain.lock().unwrap(),
            [true]
        );
        assert_eq!(
            *repair_only_ops.sqlite_tx_available_on_drain.lock().unwrap(),
            [true]
        );

        // 1. Pending move repair + multi-year backfill (2024, 2025, 2026) coalesce into 1 drain
        // after releasing per-budget lock, hold_source_mutation, and SQLite tx.
        seed_pending_move(root);
        let snapshot = configured(root).unwrap().into_iter().next().unwrap();
        let ops = new_ops();
        sync_one_with_operations(root, snapshot, Duration::ZERO, &ops, |r, db, s, ops| {
            sync_budget_with_client_and_operations(r, db, s, &client, None, &|_| (), ops)
        })
        .unwrap();
        let remaining1: i64 = open(root)
            .unwrap()
            .query_row("SELECT count(*) FROM moves WHERE budget=42", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(remaining1, 0);
        assert_eq!(*ops.drains.lock().unwrap(), ["20260820"]);
        assert_eq!(*ops.lock_available_on_drain.lock().unwrap(), [true]);
        assert_eq!(*ops.budget_lock_free_on_drain.lock().unwrap(), [true]);
        assert_eq!(*ops.sqlite_tx_available_on_drain.lock().unwrap(), [true]);

        // 2. Incremental sync with 0 changed rows emits 0 drains.
        let snapshot2 = configured(root).unwrap().into_iter().next().unwrap();
        let noop_ops = new_ops();
        sync_one_with_operations(
            root,
            snapshot2,
            Duration::ZERO,
            &noop_ops,
            |r, db, s, ops| {
                sync_budget_with_client_and_operations(r, db, s, &client, None, &|_| (), ops)
            },
        )
        .unwrap();
        assert!(noop_ops.drains.lock().unwrap().is_empty());

        // 3. Partial error after landing one year still flushes 1 drain via Drop after locks release.
        let dir2 = tempfile::tempdir().unwrap();
        let root2 = dir2.path();
        let fail_2025 = Arc::new(FnTransport::new(move |path, query| match path {
            "me" => Ok(ok_json(
                json!({"account_id": 42, "budget_name": "Household"}),
            )),
            "plaid_accounts" => Ok(ok_json(json!({
                "plaid_accounts": [
                    {"id": 1, "institution_name": "Cedar", "name": "Checking", "display_name": "Checking", "status": "active"}
                ]
            }))),
            "manual_accounts" => Ok(ok_json(json!({"manual_accounts": []}))),
            "categories" => Ok(ok_json(json!({"categories": []}))),
            "tags" => Ok(ok_json(json!({"tags": []}))),
            "transactions" => {
                let start = query_val(query, "start_date");
                let end = query_val(query, "end_date");
                let limit: usize = query_val(query, "limit")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(500);
                if limit > 1 && start.is_some_and(|s| s.starts_with("2025-")) && end.is_some() {
                    return Err(TransportError::Unavailable);
                }
                let rows = vec![
                    synth_item(10, "2025-05-01", Some(1), None),
                    synth_item(11, "2026-09-01", Some(1), None),
                ];
                let mut filtered: Vec<Value> = rows
                    .into_iter()
                    .filter(|t| {
                        let d = t["date"].as_str().unwrap();
                        start.is_none_or(|s| d >= s) && end.is_none_or(|e| d <= e)
                    })
                    .collect();
                if start.is_some() && end.is_some() {
                    filtered.sort_by(|a, b| a["date"].as_str().cmp(&b["date"].as_str()));
                } else {
                    filtered.sort_by(|a, b| b["date"].as_str().cmp(&a["date"].as_str()));
                }
                let out: Vec<Value> = filtered.iter().take(limit).cloned().collect();
                let more = out.len() < filtered.len();
                Ok(ok_json(json!({"has_more": more, "transactions": out})))
            }
            other => panic!("unexpected path: {other}"),
        }));
        let partial_client =
            api::Client::with_parts(fail_2025, Arc::new(FakeClock::new(1_700_000_000)));
        connect_with_client(root2, &partial_client, "tok", 42, &selected).unwrap();
        let snap_partial = configured(root2).unwrap().into_iter().next().unwrap();
        let partial_ops = new_ops();
        let err = sync_one_with_operations(
            root2,
            snap_partial,
            Duration::ZERO,
            &partial_ops,
            |r, db, s, ops| {
                sync_budget_with_client_and_operations(
                    r,
                    db,
                    s,
                    &partial_client,
                    None,
                    &|_| (),
                    ops,
                )
            },
        )
        .unwrap_err();
        assert_eq!(err, Error::Unavailable);
        assert_eq!(*partial_ops.drains.lock().unwrap(), ["20260901"]);
        assert_eq!(*partial_ops.lock_available_on_drain.lock().unwrap(), [true]);
        assert_eq!(
            *partial_ops.budget_lock_free_on_drain.lock().unwrap(),
            [true]
        );
        assert_eq!(
            *partial_ops.sqlite_tx_available_on_drain.lock().unwrap(),
            [true]
        );
    }
}

#[cfg(test)]
mod init_tests {
    use super::*;

    #[test]
    fn lunchmoney_store_handles_zero_byte_partial_atomic_init_and_corrupt() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        std::fs::create_dir_all(root.join(DIR)).unwrap();
        let db_path = root.join(DATABASE);

        // 1. Zero-byte DB reads cleanly as empty.
        std::fs::write(&db_path, b"").unwrap();
        assert_eq!(status(root).unwrap(), json!({"budgets": []}));
        assert!(configured(root).unwrap().is_empty());

        // 2. Partial DB with a seeded sources row (missing places/moves/dirty) reads cleanly as empty.
        std::fs::remove_file(&db_path).unwrap();
        let sample = Source {
            id: 42,
            name: "Household".into(),
            accounts: BTreeMap::new(),
            connected: true,
            paused: false,
            generation: 1,
            checked: None,
            error: None,
            backfill_before: None,
            backfill_started: None,
            backfill_windows_done: false,
        };
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch("CREATE TABLE sources(id INTEGER PRIMARY KEY, data TEXT NOT NULL);")
                .unwrap();
            save(&db, &sample).unwrap();
        }
        assert!(read_only(root).unwrap().is_none());
        assert_eq!(status(root).unwrap(), json!({"budgets": []}));
        assert!(configured(root).unwrap().is_empty());

        // 3. Corrupt bytes fail closed.
        std::fs::write(&db_path, b"not a sqlite database").unwrap();
        assert!(status(root).is_err());
        assert!(configured(root).is_err());

        // 4. Rollback witness: conflicting index named `dirty` leaves `sources` uncommitted.
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = Connection::open(&db_path).unwrap();
            db.execute_batch("CREATE TABLE dummy(x INT); CREATE INDEX dirty ON dummy(x);")
                .unwrap();
        }
        assert!(open(root).is_err());
        {
            let db = Connection::open(&db_path).unwrap();
            let has_sources: bool = db
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='sources')",
                    [],
                    |r| r.get(0),
                )
                .unwrap();
            assert!(
                !has_sources,
                "partial schema leaked earlier table `sources`"
            );
        }

        // 5. Initialized DB reads the seeded row cleanly and opens under held BEGIN IMMEDIATE.
        std::fs::remove_file(&db_path).unwrap();
        {
            let db = open(root).unwrap();
            save(&db, &sample).unwrap();
        }
        assert!(read_only(root).unwrap().is_some());
        assert_eq!(configured(root).unwrap().len(), 1);
        assert_eq!(status(root).unwrap()["budgets"][0]["id"], 42);
        let mut holder = Connection::open(&db_path).unwrap();
        let tx = holder
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let _reopened = open(root).unwrap();
        drop(tx);
    }
}
