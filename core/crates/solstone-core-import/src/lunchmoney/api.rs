// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Only these read operations are available to the journal. The personal
//! token could write, so neither the caller nor a redirect chooses the URL.

use super::*;
use std::{
    collections::VecDeque,
    io::Read,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

const PRODUCTION_BASE_URL: &str = "https://api.lunchmoney.dev/v2";
const DEFAULT_PAGE: usize = 2000;
const MIN_PAGE: usize = 250;
const MAX_BODY: u64 = 32 * 1024 * 1024;
const MAX_RETRY_WAIT: Duration = Duration::from_secs(65);
const MAX_RATE_RETRIES: usize = 2;
const WORKER_COUNT: usize = 3;
const LOW_REMAINING_THRESHOLD: u64 = 10;
const SLEEP_SLICE: Duration = Duration::from_millis(100);
const TRANSIENT_BACKOFF: Duration = Duration::from_millis(500);
const MAX_OFFSET_PROBE: usize = 2_000_000;
const SAMPLE_LIMIT: usize = 200;
const EPOCH_THRESHOLD: u64 = 1_000_000_000;
pub(super) const DEFAULT_STAGE_THRESHOLD: usize = 40_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccountInfo {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum AccountFilter {
    All,
    Cash,
    Synced(i64),
    Manual(i64),
}

impl AccountFilter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Cash => "cash",
            Self::Synced(_) => "synced",
            Self::Manual(_) => "manual",
        }
    }

    fn apply_query(self, query: &mut Vec<(&'static str, String)>) {
        match self {
            Self::All => (),
            Self::Cash => {
                query.push(("plaid_account_id", "0".into()));
                query.push(("manual_account_id", "0".into()));
            }
            Self::Synced(id) => query.push(("plaid_account_id", id.to_string())),
            Self::Manual(id) => query.push(("manual_account_id", id.to_string())),
        }
    }
}

pub(super) fn filter_plan(
    selected: &Selection,
    all_accounts: Option<&[AccountInfo]>,
) -> Vec<AccountFilter> {
    if selected.is_empty() || selected.len() > 3 {
        return vec![AccountFilter::All];
    }
    if let Some(accounts) = all_accounts {
        let active_non_cash: Vec<&str> = accounts
            .iter()
            .filter(|a| a.active && a.key != "cash")
            .map(|a| a.key.as_str())
            .collect();
        if active_non_cash.len() >= 2 && active_non_cash.iter().all(|key| selected.contains(*key)) {
            return vec![AccountFilter::All];
        }
    }
    let mut filters = Vec::with_capacity(selected.len());
    for key in selected {
        if key == "cash" {
            filters.push(AccountFilter::Cash);
        } else if let Some(rest) = key.strip_prefix("synced.")
            && let Ok(id) = rest.parse::<i64>()
            && id > 0
        {
            filters.push(AccountFilter::Synced(id));
        } else if let Some(rest) = key.strip_prefix("manual.")
            && let Ok(id) = rest.parse::<i64>()
            && id > 0
        {
            filters.push(AccountFilter::Manual(id));
        } else {
            return vec![AccountFilter::All];
        }
    }
    filters
}

#[derive(Clone, Copy)]
pub(super) struct PageQuery<'a> {
    pub filter: AccountFilter,
    pub date_range: Option<(&'a str, &'a str)>,
    pub since: Option<&'a str>,
    pub limit: usize,
    pub offset: usize,
    pub include_metadata: bool,
}

#[derive(Clone, Copy)]
pub(super) struct LookupNames<'a> {
    pub categories: &'a BTreeMap<i64, String>,
    pub tags: &'a BTreeMap<i64, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DateBounds {
    Empty,
    Exact(jiff::civil::Date),
    Unordered,
}

#[derive(Debug)]
pub(super) struct RawResponse {
    pub status: u16,
    pub body: Vec<u8>,
    pub remaining: Option<u64>,
    pub reset: Option<u64>,
    pub retry_after: Option<Duration>,
    pub too_large: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TransportError {
    Timeout,
    Unavailable,
}

pub(super) trait Transport: Send + Sync {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> std::result::Result<RawResponse, TransportError>;
}

pub(super) trait Clock: Send + Sync {
    fn now(&self) -> Instant;
    fn unix_now(&self) -> i64;
    fn sleep(&self, d: Duration);
}

struct RealClock;

impl Clock for RealClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn unix_now(&self) -> i64 {
        jiff::Timestamp::now().as_second()
    }

    fn sleep(&self, d: Duration) {
        std::thread::sleep(d);
    }
}

struct PacerState {
    next_allowed: Option<Instant>,
}

pub(super) struct RatePacer {
    clock: Arc<dyn Clock>,
    state: Mutex<PacerState>,
}

impl RatePacer {
    pub(super) fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            clock,
            state: Mutex::new(PacerState { next_allowed: None }),
        }
    }

    fn wait_turn(&self, check: &dyn Fn() -> Result<()>) -> Result<()> {
        loop {
            if !crate::work_continues() {
                return Err(Error::Busy);
            }
            check()?;
            let deadline = self.state.lock().map_err(|_| Error::Storage)?.next_allowed;
            let Some(until) = deadline else {
                return Ok(());
            };
            let now = self.clock.now();
            if now >= until {
                return Ok(());
            }
            let step = (until - now).min(SLEEP_SLICE);
            self.clock.sleep(step);
        }
    }

    fn sleep_checked(&self, total: Duration, check: &dyn Fn() -> Result<()>) -> Result<()> {
        let end = self.clock.now() + total;
        loop {
            if !crate::work_continues() {
                return Err(Error::Busy);
            }
            check()?;
            let now = self.clock.now();
            if now >= end {
                return Ok(());
            }
            self.clock.sleep((end - now).min(SLEEP_SLICE));
        }
    }

    fn push_deadline(&self, wait: Duration) -> Result<()> {
        let target = self.clock.now() + wait;
        let mut guard = self.state.lock().map_err(|_| Error::Storage)?;
        guard.next_allowed = Some(match guard.next_allowed {
            Some(prev) if prev > target => prev,
            _ => target,
        });
        Ok(())
    }

    fn secs_from_reset(&self, reset: u64) -> u64 {
        if reset > EPOCH_THRESHOLD {
            let now = self.clock.unix_now();
            (reset as i64 - now).max(1) as u64
        } else {
            reset.max(1)
        }
    }

    fn record_headers(&self, remaining: Option<u64>, reset: Option<u64>) -> Result<()> {
        let Some(rem) = remaining else {
            return Ok(());
        };
        if rem > LOW_REMAINING_THRESHOLD {
            return Ok(());
        }
        let reset_secs = reset.map(|r| self.secs_from_reset(r)).unwrap_or(15);
        let delay_ms = (reset_secs.saturating_mul(1000) / (rem.max(1) + 1)).clamp(200, 5_000);
        self.push_deadline(Duration::from_millis(delay_ms))
    }

    fn record_rate_limit(
        &self,
        retry_after: Option<Duration>,
        reset: Option<u64>,
    ) -> Result<Duration> {
        let wait = if let Some(after) = retry_after {
            after
        } else if let Some(r) = reset {
            Duration::from_secs(self.secs_from_reset(r))
        } else {
            Duration::from_secs(15)
        };
        if wait > MAX_RETRY_WAIT {
            return Err(Error::Limited);
        }
        let bounded = wait.max(Duration::from_secs(1));
        self.push_deadline(bounded)?;
        Ok(bounded)
    }
}

struct LiveTransport {
    agent: ureq::Agent,
    base_url: String,
    token: String,
}

impl LiveTransport {
    fn new(token: &str, base_url: &str) -> Result<Self> {
        validate_token(token)?;
        let config = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        Ok(Self {
            agent: ureq::Agent::new_with_config(config),
            base_url: base_url.trim_end_matches('/').to_owned(),
            token: token.to_owned(),
        })
    }
}

impl Drop for LiveTransport {
    fn drop(&mut self) {
        // SAFETY: clearing memory in-place without unsafe via replace + zero.
        let mut owned = std::mem::take(&mut self.token).into_bytes();
        owned.fill(0);
    }
}

fn header_u64(headers: &ureq::http::HeaderMap, names: &[&str]) -> Option<u64> {
    for name in names {
        if let Some(v) = headers.get(*name).and_then(|h| h.to_str().ok())
            && let Ok(parsed) = v.trim().parse::<u64>()
        {
            return Some(parsed);
        }
    }
    None
}

impl Transport for LiveTransport {
    fn get(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> std::result::Result<RawResponse, TransportError> {
        let mut request = self
            .agent
            .get(format!("{}/{path}", self.base_url))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Accept", "application/json");
        for (k, v) in query {
            request = request.query(*k, v.as_str());
        }
        let response = request.call().map_err(|err| match err {
            ureq::Error::Timeout(_) => TransportError::Timeout,
            ureq::Error::Io(ref io_err)
                if matches!(
                    io_err.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                TransportError::Timeout
            }
            _ => TransportError::Unavailable,
        })?;
        let status = response.status().as_u16();
        let headers = response.headers();
        let remaining = header_u64(headers, &["x-ratelimit-remaining", "ratelimit-remaining"]);
        let reset = header_u64(headers, &["x-ratelimit-reset", "ratelimit-reset"]);
        let retry_after = header_u64(headers, &["retry-after"]).map(Duration::from_secs);
        let mut bytes = Vec::new();
        response
            .into_body()
            .into_reader()
            .take(MAX_BODY + 1)
            .read_to_end(&mut bytes)
            .map_err(|io_err| {
                if io_err.kind() == std::io::ErrorKind::TimedOut {
                    TransportError::Timeout
                } else {
                    TransportError::Unavailable
                }
            })?;
        let too_large = bytes.len() as u64 > MAX_BODY;
        if too_large {
            bytes.clear();
        }
        Ok(RawResponse {
            status,
            body: bytes,
            remaining,
            reset,
            retry_after,
            too_large,
        })
    }
}

pub(super) fn validate_token(token: &str) -> Result<()> {
    if token.is_empty() || token.len() > 4096 || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(Error::Token);
    }
    Ok(())
}

#[derive(Clone)]
pub(super) struct Client {
    transport: Arc<dyn Transport>,
    pacer: Arc<RatePacer>,
    page_limit: Arc<AtomicUsize>,
    clock: Arc<dyn Clock>,
}

impl Client {
    pub(super) fn live(token: &str) -> Result<Self> {
        let transport = Arc::new(LiveTransport::new(token, PRODUCTION_BASE_URL)?);
        let clock: Arc<dyn Clock> = Arc::new(RealClock);
        Ok(Self::with_parts(transport, clock))
    }

    pub(super) fn with_parts(transport: Arc<dyn Transport>, clock: Arc<dyn Clock>) -> Self {
        let pacer = Arc::new(RatePacer::new(Arc::clone(&clock)));
        Self {
            transport,
            pacer,
            page_limit: Arc::new(AtomicUsize::new(DEFAULT_PAGE)),
            clock,
        }
    }

    fn current_page_limit(&self) -> usize {
        self.page_limit
            .load(Ordering::Acquire)
            .clamp(MIN_PAGE, DEFAULT_PAGE)
    }

    fn get_json(
        &self,
        path: &str,
        query: &[(&str, String)],
        check: &dyn Fn() -> Result<()>,
        allow_too_large: bool,
    ) -> Result<Option<Value>> {
        let mut rate_retries = 0usize;
        let mut transient_retried = false;
        loop {
            self.pacer.wait_turn(check)?;
            let started = self.clock.now();
            match self.transport.get(path, query) {
                Ok(raw) => {
                    let elapsed_ms = started.elapsed().as_millis();
                    if raw.status != 429 {
                        let _ = self.pacer.record_headers(raw.remaining, raw.reset);
                    }
                    match raw.status {
                        200 => {
                            if raw.too_large {
                                log::warn!(
                                    "lunchmoney: path={path} status=200 body_exceeded_cap elapsed_ms={elapsed_ms}"
                                );
                                if allow_too_large {
                                    return Ok(None);
                                }
                                return Err(Error::Response);
                            }
                            let parsed: Value =
                                serde_json::from_slice(&raw.body).map_err(|_| {
                                    log::warn!(
                                        "lunchmoney: path={path} status=200 invalid_json bytes={}",
                                        raw.body.len()
                                    );
                                    Error::Response
                                })?;
                            log::debug!(
                                "lunchmoney: path={path} status=200 bytes={} elapsed_ms={elapsed_ms} remaining={:?}",
                                raw.body.len(),
                                raw.remaining
                            );
                            return Ok(Some(parsed));
                        }
                        401 | 403 => {
                            log::warn!(
                                "lunchmoney: path={path} status={} rejected elapsed_ms={elapsed_ms}",
                                raw.status
                            );
                            return Err(Error::Token);
                        }
                        429 => {
                            if rate_retries >= MAX_RATE_RETRIES {
                                log::warn!(
                                    "lunchmoney: path={path} status=429 retries_exhausted elapsed_ms={elapsed_ms}"
                                );
                                return Err(Error::Limited);
                            }
                            rate_retries += 1;
                            let wait = self.pacer.record_rate_limit(raw.retry_after, raw.reset)?;
                            log::warn!(
                                "lunchmoney: path={path} status=429 retry={rate_retries}/{MAX_RATE_RETRIES} wait_secs={}",
                                wait.as_secs()
                            );
                        }
                        500 | 502 | 503 | 504 if !transient_retried => {
                            transient_retried = true;
                            log::warn!(
                                "lunchmoney: path={path} status={} retrying_once elapsed_ms={elapsed_ms}",
                                raw.status
                            );
                            self.pacer.sleep_checked(TRANSIENT_BACKOFF, check)?;
                        }
                        status => {
                            log::warn!(
                                "lunchmoney: path={path} status={status} unavailable elapsed_ms={elapsed_ms}"
                            );
                            return Err(Error::Unavailable);
                        }
                    }
                }
                Err(err) => {
                    let elapsed_ms = started.elapsed().as_millis();
                    if !transient_retried {
                        transient_retried = true;
                        log::warn!(
                            "lunchmoney: path={path} transport={err:?} retrying_once elapsed_ms={elapsed_ms}"
                        );
                        self.pacer.sleep_checked(TRANSIENT_BACKOFF, check)?;
                        continue;
                    }
                    log::warn!(
                        "lunchmoney: path={path} transport={err:?} failed elapsed_ms={elapsed_ms}"
                    );
                    return Err(match err {
                        TransportError::Timeout => Error::Timeout,
                        TransportError::Unavailable => Error::Unavailable,
                    });
                }
            }
        }
    }

    pub(super) fn budget(&self, check: &dyn Fn() -> Result<()>) -> Result<(i64, String)> {
        let me = self
            .get_json("me", &[], check, false)?
            .ok_or(Error::Response)?;
        Ok((id(&me["account_id"])?, text(&me["budget_name"])?.to_owned()))
    }

    pub(super) fn accounts_detailed(
        &self,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<Vec<AccountInfo>> {
        let mut active_items = Vec::new();
        let mut inactive_items = Vec::new();
        for (path, kind) in [("plaid_accounts", "synced"), ("manual_accounts", "manual")] {
            let data = self
                .get_json(path, &[], check, false)?
                .ok_or(Error::Response)?;
            for a in array(&data[path])? {
                let raw_label = a["display_name"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| a["name"].as_str())
                    .ok_or(Error::Response)?;
                let inst = a["institution_name"].as_str();
                let name = clean_account_label(raw_label, inst);
                let active = if kind == "synced" {
                    matches!(a["status"].as_str(), Some("active" | "syncing") | None)
                } else {
                    let status_ok = matches!(a["status"].as_str(), Some("active") | None);
                    let closed = a.get("closed_on").is_some_and(|v| !v.is_null());
                    status_ok && !closed
                };
                let info = AccountInfo {
                    key: format!("{kind}.{}", id(&a["id"])?),
                    name,
                    kind: kind.to_owned(),
                    active,
                };
                if active {
                    active_items.push(info);
                } else {
                    inactive_items.push(info);
                }
            }
        }
        active_items.push(AccountInfo {
            key: "cash".into(),
            name: String::new(),
            kind: "cash".into(),
            active: true,
        });
        active_items.extend(inactive_items);
        Ok(active_items)
    }

    pub(super) fn names(
        &self,
        path: &'static str,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<BTreeMap<i64, String>> {
        let mut query = Vec::new();
        if path == "categories" {
            query.push(("format", "flattened".into()));
        }
        let data = self
            .get_json(path, &query, check, false)?
            .ok_or(Error::Response)?;
        array(&data[path])?
            .iter()
            .map(|v| Ok((id(&v["id"])?, text(&v["name"])?.to_owned())))
            .collect()
    }

    pub(super) fn get_transactions_page(
        &self,
        params: PageQuery<'_>,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<(Value, usize)> {
        let mut active_limit = params.limit;
        loop {
            let mut query: Vec<(&'static str, String)> = vec![
                ("include_pending", "true".into()),
                ("include_group_children", "true".into()),
                ("include_split_parents", "true".into()),
                ("limit", active_limit.to_string()),
                ("offset", params.offset.to_string()),
            ];
            if params.include_metadata {
                query.push(("include_metadata", "true".into()));
            }
            if let Some((start, end)) = params.date_range {
                query.push(("start_date", start.to_owned()));
                query.push(("end_date", end.to_owned()));
            }
            if let Some(t) = params.since {
                query.push(("updated_since", t.to_owned()));
            }
            params.filter.apply_query(&mut query);
            match self.get_json("transactions", &query, check, active_limit > MIN_PAGE)? {
                Some(page) => return Ok((page, active_limit)),
                None => {
                    active_limit = (active_limit / 2).max(MIN_PAGE);
                    self.page_limit.fetch_min(active_limit, Ordering::AcqRel);
                    log::warn!(
                        "lunchmoney: lowering transaction page limit to {active_limit} after body cap (filter={} offset={})",
                        params.filter.label(),
                        params.offset
                    );
                }
            }
        }
    }

    pub(super) fn probe_newest_date(
        &self,
        filter: AccountFilter,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<Option<jiff::civil::Date>> {
        let (page, _) = self.get_transactions_page(
            PageQuery {
                filter,
                date_range: None,
                since: None,
                limit: 1,
                offset: 0,
                include_metadata: false,
            },
            check,
        )?;
        let items = array(&page["transactions"])?;
        let Some(first) = items.first() else {
            return Ok(None);
        };
        Ok(Some(parse_date(text(&first["date"])?)?))
    }

    pub(super) fn discover_oldest_date(
        &self,
        filter: AccountFilter,
        upper_date: jiff::civil::Date,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<DateBounds> {
        let min_date = jiff::civil::date(1900, 1, 1);
        if upper_date < min_date {
            return Ok(DateBounds::Empty);
        }
        let upper_str = upper_date.to_string();
        let (probe, _) = self.get_transactions_page(
            PageQuery {
                filter,
                date_range: Some(("1900-01-01", &upper_str)),
                since: None,
                limit: 1,
                offset: 0,
                include_metadata: false,
            },
            check,
        )?;
        let items = array(&probe["transactions"])?;
        let more = probe["has_more"].as_bool().ok_or(Error::Response)?;
        let Some(first) = items.first() else {
            if more {
                return Err(Error::Response);
            }
            return Ok(DateBounds::Empty);
        };
        let d1 = parse_date(text(&first["date"])?)?;
        if d1 > upper_date {
            log::warn!(
                "lunchmoney: date probe returned date beyond upper bound; falling back to offset paging"
            );
            return Ok(DateBounds::Unordered);
        }
        if !more || d1 == min_date {
            return Ok(DateBounds::Exact(d1));
        }
        let prev = d1.yesterday().map_err(|_| Error::Response)?;
        let prev_str = prev.to_string();
        let (verify, _) = self.get_transactions_page(
            PageQuery {
                filter,
                date_range: Some(("1900-01-01", &prev_str)),
                since: None,
                limit: 1,
                offset: 0,
                include_metadata: false,
            },
            check,
        )?;
        let verify_items = array(&verify["transactions"])?;
        let verify_more = verify["has_more"].as_bool().ok_or(Error::Response)?;
        if verify_items.is_empty() && !verify_more {
            Ok(DateBounds::Exact(d1))
        } else {
            log::warn!(
                "lunchmoney: date probe was not oldest-first (filter={}); falling back to offset paging",
                filter.label()
            );
            Ok(DateBounds::Unordered)
        }
    }

    pub(super) fn fetch_pages(
        &self,
        filter: AccountFilter,
        date_range: Option<(&str, &str)>,
        since: Option<&str>,
        selection: &Selection,
        names: LookupNames<'_>,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<Rows> {
        let mut rows = Rows::new();
        let mut offset = 0usize;
        let mut seen = BTreeSet::new();
        loop {
            check()?;
            let limit = self.current_page_limit();
            let (page, used_limit) = self.get_transactions_page(
                PageQuery {
                    filter,
                    date_range,
                    since,
                    limit,
                    offset,
                    include_metadata: true,
                },
                check,
            )?;
            let items = array(&page["transactions"])?;
            let more = page["has_more"].as_bool().ok_or(Error::Response)?;
            if items.len() > used_limit || (more && items.is_empty()) {
                return Err(Error::Response);
            }
            let before = seen.len();
            for item in items {
                let n = id(&item["id"])?;
                seen.insert(n);
                if !account(item)?.is_some_and(|a| selection.contains(&a)) {
                    continue;
                }
                let next = project(item, names.categories, names.tags)?;
                insert_newer(&mut rows, n, next);
            }
            if !more {
                return Ok(rows);
            }
            if seen.len() == before {
                return Err(Error::Response);
            }
            offset = offset.checked_add(items.len()).ok_or(Error::Response)?;
        }
    }

    pub(super) fn fetch_since(
        &self,
        filters: &[AccountFilter],
        selection: &Selection,
        since: &str,
        names: LookupNames<'_>,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<Rows> {
        let mut merged = Rows::new();
        for &filter in filters {
            let chunk = self.fetch_pages(filter, None, Some(since), selection, names, check)?;
            merge_rows(&mut merged, chunk);
        }
        Ok(merged)
    }

    pub(super) fn fetch_all_offset(
        &self,
        filters: &[AccountFilter],
        selection: &Selection,
        names: LookupNames<'_>,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<Rows> {
        let mut merged = Rows::new();
        for &filter in filters {
            let chunk = self.fetch_pages(filter, None, None, selection, names, check)?;
            merge_rows(&mut merged, chunk);
        }
        Ok(merged)
    }

    pub(super) fn fetch_windows_parallel(
        &self,
        windows: &[(AccountFilter, String, String, i32)],
        selection: &Selection,
        names: LookupNames<'_>,
        initial: Rows,
        check: &(dyn Fn() -> Result<()> + Sync),
        on_progress: &(dyn Fn(EstimateProgress) + Sync),
    ) -> Result<Rows> {
        if windows.is_empty() {
            return Ok(initial);
        }
        let inherited_stop = crate::installed_stop();
        let total = windows.len();
        let next_idx = AtomicUsize::new(0);
        let completed = AtomicUsize::new(0);
        let aborted = AtomicBool::new(false);
        let first_err: Mutex<Option<Error>> = Mutex::new(None);
        let merged: Mutex<Rows> = Mutex::new(initial);
        let workers = WORKER_COUNT.min(total);

        std::thread::scope(|scope| {
            for _ in 0..workers {
                let client = self.clone();
                let stop_ref = inherited_stop.clone();
                let next_idx = &next_idx;
                let completed = &completed;
                let aborted = &aborted;
                let first_err = &first_err;
                let merged = &merged;

                scope.spawn(move || {
                    let worker_check = || {
                        if aborted.load(Ordering::Acquire) {
                            return Err(Error::Cancelled);
                        }
                        if stop_ref.as_ref().is_some_and(crate::WorkStop::is_requested) {
                            aborted.store(true, Ordering::Release);
                            return Err(Error::Busy);
                        }
                        if let Err(e) = check() {
                            aborted.store(true, Ordering::Release);
                            return Err(e);
                        }
                        Ok(())
                    };

                    loop {
                        if worker_check().is_err() {
                            break;
                        }
                        let idx = next_idx.fetch_add(1, Ordering::AcqRel);
                        if idx >= total {
                            break;
                        }
                        let (filter, ref start, ref end, year) = windows[idx];
                        match client.fetch_pages(
                            filter,
                            Some((start.as_str(), end.as_str())),
                            None,
                            selection,
                            names,
                            &worker_check,
                        ) {
                            Ok(rows) => {
                                let total_rows = {
                                    let mut guard = match merged.lock() {
                                        Ok(g) => g,
                                        Err(_) => {
                                            aborted.store(true, Ordering::Release);
                                            if let Ok(mut e) = first_err.lock() {
                                                e.get_or_insert(Error::Storage);
                                            }
                                            break;
                                        }
                                    };
                                    merge_rows(&mut guard, rows);
                                    guard.len()
                                };
                                let done = completed.fetch_add(1, Ordering::AcqRel) + 1;
                                on_progress(EstimateProgress {
                                    windows_done: done,
                                    windows_total: total,
                                    current_year: Some(year),
                                    transactions: total_rows,
                                });
                            }
                            Err(e) => {
                                aborted.store(true, Ordering::Release);
                                record_worker_error(first_err, e);
                                break;
                            }
                        }
                    }
                });
            }
        });

        if inherited_stop
            .as_ref()
            .is_some_and(crate::WorkStop::is_requested)
        {
            return Err(Error::Busy);
        }
        check()?;
        if let Some(err) = first_err.into_inner().map_err(|_| Error::Storage)? {
            return Err(err);
        }
        merged.into_inner().map_err(|_| Error::Storage)
    }

    pub(super) fn probe_has_offset(
        &self,
        filter: AccountFilter,
        offset: usize,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<bool> {
        let (page, _) = self.get_transactions_page(
            PageQuery {
                filter,
                date_range: None,
                since: None,
                limit: 1,
                offset,
                include_metadata: false,
            },
            check,
        )?;
        let items = array(&page["transactions"])?;
        Ok(!items.is_empty())
    }

    pub(super) fn estimate_stream_total_approx(
        &self,
        filter: AccountFilter,
        known_non_empty_offset: usize,
        check: &dyn Fn() -> Result<()>,
    ) -> Result<usize> {
        let mut lo = known_non_empty_offset.max(1);
        let mut hi = lo.saturating_mul(2).min(MAX_OFFSET_PROBE);
        while hi < MAX_OFFSET_PROBE && self.probe_has_offset(filter, hi, check)? {
            lo = hi;
            hi = hi.saturating_mul(2).min(MAX_OFFSET_PROBE);
        }
        if hi == MAX_OFFSET_PROBE && self.probe_has_offset(filter, hi, check)? {
            return Ok(MAX_OFFSET_PROBE);
        }
        while hi > lo && (hi - lo).saturating_mul(100) > hi.saturating_mul(3) {
            let mid = lo + (hi - lo) / 2;
            if mid == lo {
                break;
            }
            if self.probe_has_offset(filter, mid, check)? {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Ok(lo + (hi - lo) / 2)
    }

    pub(super) fn sample_slices_parallel(
        &self,
        filter: AccountFilter,
        offsets: &[usize],
        check: &(dyn Fn() -> Result<()> + Sync),
    ) -> Result<Vec<Vec<Value>>> {
        let inherited_stop = crate::installed_stop();
        let aborted = AtomicBool::new(false);
        let first_err: Mutex<Option<Error>> = Mutex::new(None);
        let results: Mutex<Vec<Vec<Value>>> = Mutex::new(Vec::new());

        std::thread::scope(|scope| {
            for &offset in offsets {
                let client = self.clone();
                let stop_ref = inherited_stop.clone();
                let aborted = &aborted;
                let first_err = &first_err;
                let results = &results;
                scope.spawn(move || {
                    let worker_check = || {
                        if aborted.load(Ordering::Acquire) {
                            return Err(Error::Cancelled);
                        }
                        if stop_ref.as_ref().is_some_and(crate::WorkStop::is_requested) {
                            aborted.store(true, Ordering::Release);
                            return Err(Error::Busy);
                        }
                        if let Err(e) = check() {
                            aborted.store(true, Ordering::Release);
                            return Err(e);
                        }
                        Ok(())
                    };
                    match client.get_transactions_page(
                        PageQuery {
                            filter,
                            date_range: None,
                            since: None,
                            limit: SAMPLE_LIMIT,
                            offset,
                            include_metadata: true,
                        },
                        &worker_check,
                    ) {
                        Ok((page, _)) => match array(&page["transactions"]) {
                            Ok(items) => {
                                if let Ok(mut guard) = results.lock() {
                                    guard.push(items.to_vec());
                                }
                            }
                            Err(e) => {
                                aborted.store(true, Ordering::Release);
                                record_worker_error(first_err, e);
                            }
                        },
                        Err(e) => {
                            aborted.store(true, Ordering::Release);
                            record_worker_error(first_err, e);
                        }
                    }
                });
            }
        });

        if inherited_stop
            .as_ref()
            .is_some_and(crate::WorkStop::is_requested)
        {
            return Err(Error::Busy);
        }
        check()?;
        if let Some(err) = first_err.into_inner().map_err(|_| Error::Storage)? {
            return Err(err);
        }
        results.into_inner().map_err(|_| Error::Storage)
    }
}

fn record_worker_error(first_err: &Mutex<Option<Error>>, e: Error) {
    if let Ok(mut slot) = first_err.lock() {
        let replace = match *slot {
            None => true,
            Some(Error::Cancelled) if e != Error::Cancelled => true,
            _ => false,
        };
        if replace {
            *slot = Some(e);
        }
    }
}

pub(super) fn project_items(
    items: &[Value],
    selection: &Selection,
    categories: &BTreeMap<i64, String>,
    tags: &BTreeMap<i64, String>,
) -> Result<(Rows, Option<jiff::civil::Date>)> {
    let mut rows = Rows::new();
    let mut max_raw_date: Option<jiff::civil::Date> = None;
    for item in items {
        let d = parse_date(text(&item["date"])?)?;
        max_raw_date = Some(match max_raw_date {
            Some(prev) if prev >= d => prev,
            _ => d,
        });
        let n = id(&item["id"])?;
        if !account(item)?.is_some_and(|a| selection.contains(&a)) {
            continue;
        }
        let next = project(item, categories, tags)?;
        insert_newer(&mut rows, n, next);
    }
    Ok((rows, max_raw_date))
}

pub(super) fn insert_newer(rows: &mut Rows, n: i64, next: Row) {
    if rows.get(&n).is_none_or(|old| old.stamp <= next.stamp) {
        rows.insert(n, next);
    }
}

pub(super) fn merge_rows(into: &mut Rows, from: Rows) {
    for (n, row) in from {
        insert_newer(into, n, row);
    }
}

pub(super) fn build_year_windows(
    filter: AccountFilter,
    oldest: jiff::civil::Date,
    upper: jiff::civil::Date,
) -> Vec<(AccountFilter, String, String, i32)> {
    let mut windows = Vec::new();
    let oldest_year = i32::from(oldest.year());
    let upper_year = i32::from(upper.year());
    if oldest_year > upper_year {
        return windows;
    }
    for year in (oldest_year..=upper_year).rev() {
        let start = if year == oldest_year {
            oldest.to_string()
        } else {
            format!("{year:04}-01-01")
        };
        let end = if year == upper_year {
            upper.to_string()
        } else {
            format!("{year:04}-12-31")
        };
        windows.push((filter, start, end, year));
    }
    windows
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let mut s_chars = s.char_indices();
    let mut p_lower = prefix.chars().flat_map(char::to_lowercase);
    let mut s_lower_buf = VecDeque::new();
    let mut end_byte = 0usize;
    for pc in p_lower.by_ref() {
        if s_lower_buf.is_empty() {
            let (idx, sc) = s_chars.next()?;
            end_byte = idx + sc.len_utf8();
            s_lower_buf.extend(sc.to_lowercase());
        }
        if s_lower_buf.pop_front()? != pc {
            return None;
        }
    }
    if !s_lower_buf.is_empty() {
        return None;
    }
    Some(&s[end_byte..])
}

pub(super) fn clean_account_label(display_name: &str, institution_name: Option<&str>) -> String {
    let trimmed = display_name.trim();
    let Some(inst) = institution_name.map(str::trim).filter(|s| !s.is_empty()) else {
        return trimmed.to_owned();
    };
    if let Some(after_first) = strip_prefix_ci(trimmed, inst) {
        let rest = after_first.trim_start();
        if rest.len() < after_first.len()
            && let Some(after_second) = strip_prefix_ci(rest, inst)
            && (after_second.is_empty() || after_second.starts_with(char::is_whitespace))
        {
            return rest.to_owned();
        }
    }
    trimmed.to_owned()
}

pub(super) fn parse_date(date: &str) -> Result<jiff::civil::Date> {
    let parsed = date
        .parse::<jiff::civil::Date>()
        .map_err(|_| Error::Response)?;
    if parsed.to_string() != date || date.len() != 10 {
        return Err(Error::Response);
    }
    Ok(parsed)
}

pub(super) fn id(v: &Value) -> Result<i64> {
    v.as_i64().filter(|v| *v > 0).ok_or(Error::Response)
}
pub(super) fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or(Error::Response)
}
pub(super) fn array(v: &Value) -> Result<&[Value]> {
    v.as_array().map(Vec::as_slice).ok_or(Error::Response)
}

pub(super) fn account(v: &Value) -> Result<Option<String>> {
    // Group parents aggregate across accounts and have no account themselves.
    // The selected children are separate top-level transactions.
    if v["is_group_parent"].as_bool().ok_or(Error::Response)? {
        return Ok(None);
    }
    let manual = v.get("manual_account_id").ok_or(Error::Response)?;
    let synced = v.get("plaid_account_id").ok_or(Error::Response)?;
    Ok(Some(match (manual, synced) {
        (Value::Null, Value::Null) => "cash".into(),
        (_, Value::Null) => format!("manual.{}", id(manual)?),
        (Value::Null, _) => format!("synced.{}", id(synced)?),
        _ => return Err(Error::Response),
    }))
}

fn purchase_time(metadata: &Value, date: &str) -> Option<String> {
    // A posting timestamp and the time a record changed are not evidence of
    // a purchase clock. Keep the transaction's own civil date authoritative.
    let stamp = metadata["authorized_datetime"].as_str()?;
    let clock = stamp.strip_prefix(date)?.strip_prefix('T')?;
    stamp.parse::<jiff::Timestamp>().ok()?;
    let part = clock.get(..8)?;
    part.parse::<jiff::civil::Time>().ok()?;
    Some(part.to_owned())
}

fn project(
    v: &Value,
    categories: &BTreeMap<i64, String>,
    tags: &BTreeMap<i64, String>,
) -> Result<Row> {
    let date = text(&v["date"])?;
    let parsed = parse_date(date)?;
    let metadata = &v["plaid_metadata"];
    let time = purchase_time(metadata, date);
    let updated = text(&v["updated_at"])?;
    let stamp = updated
        .parse::<jiff::Timestamp>()
        .map_err(|_| Error::Response)?;
    let mut row = json!({
        "id":id(&v["id"])?, "date":date, "time":time, "payee":text(&v["payee"])?,
        "amount":text(&v["amount"])?, "currency":text(&v["currency"])?,
        "manual_account_id":v["manual_account_id"],"plaid_account_id":v["plaid_account_id"],
        "is_pending":v["is_pending"].as_bool().ok_or(Error::Response)?, "updated_at":updated,
    });
    for key in ["original_name", "notes"] {
        if v[key].is_string() {
            row[key] = v[key].clone()
        }
    }
    for key in ["split_parent_id", "group_parent_id"] {
        if v[key].is_i64() {
            row[key] = v[key].clone()
        }
    }
    if v["is_split_parent"] == true {
        row["is_split_parent"] = json!(true)
    }
    if let Some(name) = v["category_id"].as_i64().and_then(|n| categories.get(&n)) {
        row["category"] = json!(name)
    }
    if let Some(ids) = v["tag_ids"].as_array() {
        row["tags"] = json!(
            ids.iter()
                .filter_map(|i| tags.get(&i.as_i64()?))
                .collect::<Vec<_>>()
        );
    }
    let loc = &metadata["location"];
    if let (Some(lat), Some(lon)) = (loc["lat"].as_f64(), loc["lon"].as_f64())
        && lat.abs() <= 90.0
        && lon.abs() <= 180.0
    {
        row["location"] = json!({"lat":lat,"lon":lon});
    }
    let clock = time
        .as_deref()
        .unwrap_or("12:00:00")
        .parse::<jiff::civil::Time>()
        .map_err(|_| Error::Response)?;
    let key = format!("{:02}{:02}00_300", clock.hour(), clock.minute() / 5 * 5);
    Ok(Row {
        bucket: (solstone_core_time::day_key(parsed), key),
        stamp,
        data: row,
    })
}

#[cfg(test)]
pub(in crate::lunchmoney) mod test_support {
    use super::*;

    pub(in crate::lunchmoney) use super::TransportError;

    pub(in crate::lunchmoney) struct FakeClock {
        base: Instant,
        elapsed: Mutex<Duration>,
        unix: Mutex<i64>,
        sleeps: Mutex<Vec<Duration>>,
    }

    impl FakeClock {
        pub(in crate::lunchmoney) fn new(unix: i64) -> Self {
            Self {
                base: Instant::now(),
                elapsed: Mutex::new(Duration::ZERO),
                unix: Mutex::new(unix),
                sleeps: Mutex::new(Vec::new()),
            }
        }

        pub(in crate::lunchmoney) fn total_slept(&self) -> Duration {
            self.sleeps.lock().unwrap().iter().copied().sum()
        }

        pub(in crate::lunchmoney) fn sleep_calls(&self) -> usize {
            self.sleeps.lock().unwrap().len()
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            self.base + *self.elapsed.lock().unwrap()
        }

        fn unix_now(&self) -> i64 {
            *self.unix.lock().unwrap()
        }

        fn sleep(&self, d: Duration) {
            self.sleeps.lock().unwrap().push(d);
            *self.elapsed.lock().unwrap() += d;
            *self.unix.lock().unwrap() += d.as_secs() as i64;
        }
    }

    pub(in crate::lunchmoney) type HandlerFn = dyn Fn(&str, &[(&str, String)]) -> std::result::Result<RawResponse, TransportError>
        + Send
        + Sync;

    pub(in crate::lunchmoney) struct FnTransport {
        handler: Box<HandlerFn>,
    }

    impl FnTransport {
        pub(in crate::lunchmoney) fn new(
            f: impl Fn(&str, &[(&str, String)]) -> std::result::Result<RawResponse, TransportError>
            + Send
            + Sync
            + 'static,
        ) -> Self {
            Self {
                handler: Box::new(f),
            }
        }
    }

    impl Transport for FnTransport {
        fn get(
            &self,
            path: &str,
            query: &[(&str, String)],
        ) -> std::result::Result<RawResponse, TransportError> {
            (self.handler)(path, query)
        }
    }

    pub(in crate::lunchmoney) fn ok_json(v: Value) -> RawResponse {
        RawResponse {
            status: 200,
            body: serde_json::to_vec(&v).unwrap(),
            remaining: Some(90),
            reset: Some(1_700_000_060),
            retry_after: None,
            too_large: false,
        }
    }

    pub(in crate::lunchmoney) fn query_val<'a>(
        query: &'a [(&str, String)],
        key: &str,
    ) -> Option<&'a str> {
        query
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.as_str())
    }

    pub(in crate::lunchmoney) fn synth_item(
        n: i64,
        date: &str,
        plaid: Option<i64>,
        manual: Option<i64>,
    ) -> Value {
        json!({
            "id": n,
            "is_group_parent": false,
            "date": date,
            "updated_at": format!("{date}T01:02:03Z"),
            "payee": format!("Merchant {n}"),
            "amount": "4.7500",
            "currency": "usd",
            "is_pending": false,
            "manual_account_id": manual,
            "plaid_account_id": plaid
        })
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use super::*;
    use std::sync::Barrier;

    fn item(n: i64) -> Value {
        json!({"id":n,"is_group_parent":false,"date":"2026-12-15","updated_at":"2026-12-16T01:02:03Z",
            "payee":"Cafe","amount":"4.7500","currency":"usd","is_pending":true,"manual_account_id":null,"plaid_account_id":null})
    }

    #[test]
    fn clean_account_label_strips_doubled_institution_safely_including_unicode() {
        assert_eq!(
            clean_account_label("Cedar Cedar Checking", Some("Cedar")),
            "Cedar Checking"
        );
        assert_eq!(clean_account_label("Cedar Cedar", Some("Cedar")), "Cedar");
        assert_eq!(
            clean_account_label("cedar CEDAR Checking", Some("Cedar")),
            "CEDAR Checking"
        );
        assert_eq!(clean_account_label("Harbor", Some("Harbor")), "Harbor");
        assert_eq!(
            clean_account_label("North Bank EVERYDAY CHECKING ...0000", Some("North Bank")),
            "North Bank EVERYDAY CHECKING ...0000"
        );
        assert_eq!(
            clean_account_label("İstanbul İstanbul Hesap", Some("İstanbul")),
            "İstanbul Hesap"
        );
        assert_eq!(
            clean_account_label("A\u{0130} A\u{0130} Savings", Some("A\u{0130}")),
            "A\u{0130} Savings"
        );
    }

    #[test]
    fn accounts_detailed_marks_active_and_inactive_and_cleans_labels() {
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let transport = Arc::new(FnTransport::new(|path, _| match path {
            "plaid_accounts" => Ok(ok_json(json!({
                "plaid_accounts": [
                    {"id": 10, "institution_name": "Cedar", "name": "Cedar Checking", "display_name": "Cedar Cedar Checking", "status": "active"},
                    {"id": 11, "institution_name": "Cedar", "name": "Cedar Savings", "display_name": "Cedar Cedar Savings", "status": "inactive"},
                    {"id": 12, "institution_name": "Harbor", "name": "Card", "display_name": "Card", "status": "syncing"},
                    {"id": 13, "institution_name": "Old", "name": "Closed", "display_name": "Old Old Closed", "status": "revoked"}
                ]
            }))),
            "manual_accounts" => Ok(ok_json(json!({
                "manual_accounts": [
                    {"id": 20, "institution_name": "Wallet", "name": "Reserve", "display_name": "Reserve", "status": "active", "closed_on": null},
                    {"id": 21, "institution_name": "Old", "name": "Archive", "display_name": "Archive", "status": "closed", "closed_on": "2024-01-01"}
                ]
            }))),
            _ => Err(TransportError::Unavailable),
        }));
        let client = Client::with_parts(transport, clock);
        let items = client.accounts_detailed(&|| Ok(())).unwrap();
        let by_key: BTreeMap<_, _> = items.iter().map(|a| (a.key.as_str(), a)).collect();
        assert_eq!(by_key["synced.10"].name, "Cedar Checking");
        assert!(by_key["synced.10"].active);
        assert_eq!(by_key["synced.11"].name, "Cedar Savings");
        assert!(!by_key["synced.11"].active);
        assert!(by_key["synced.12"].active);
        assert_eq!(by_key["synced.13"].name, "Old Closed");
        assert!(!by_key["synced.13"].active);
        assert!(by_key["manual.20"].active);
        assert!(!by_key["manual.21"].active);
        assert!(by_key["cash"].active);
    }

    #[test]
    fn filter_plan_selects_server_filters_for_subsets_and_unfiltered_for_large_or_all() {
        let all = vec![
            AccountInfo {
                key: "synced.1".into(),
                name: "A".into(),
                kind: "synced".into(),
                active: true,
            },
            AccountInfo {
                key: "synced.2".into(),
                name: "B".into(),
                kind: "synced".into(),
                active: true,
            },
            AccountInfo {
                key: "manual.3".into(),
                name: "C".into(),
                kind: "manual".into(),
                active: true,
            },
            AccountInfo {
                key: "synced.4".into(),
                name: "D".into(),
                kind: "synced".into(),
                active: false,
            },
            AccountInfo {
                key: "cash".into(),
                name: "".into(),
                kind: "cash".into(),
                active: true,
            },
        ];
        assert_eq!(
            filter_plan(&Selection::from(["synced.1".into()]), Some(&all)),
            vec![AccountFilter::Synced(1)]
        );
        assert_eq!(
            filter_plan(
                &Selection::from(["manual.3".into(), "cash".into()]),
                Some(&all)
            ),
            vec![AccountFilter::Cash, AccountFilter::Manual(3)]
        );
        assert_eq!(
            filter_plan(
                &Selection::from(["synced.1".into(), "synced.2".into(), "manual.3".into()]),
                Some(&all)
            ),
            vec![AccountFilter::All]
        );
        assert_eq!(
            filter_plan(
                &Selection::from([
                    "synced.1".into(),
                    "synced.2".into(),
                    "manual.3".into(),
                    "synced.4".into()
                ]),
                Some(&all)
            ),
            vec![AccountFilter::All]
        );
    }

    #[test]
    fn pagination_halves_limit_on_body_cap_and_enforces_client_selection_guard() {
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let seen_limits = Arc::new(Mutex::new(Vec::new()));
        let seen_limits_c = Arc::clone(&seen_limits);
        let transport = Arc::new(FnTransport::new(move |path, query| {
            assert_eq!(path, "transactions");
            let limit: usize = query_val(query, "limit").unwrap().parse().unwrap();
            let offset: usize = query_val(query, "offset").unwrap().parse().unwrap();
            assert_eq!(query_val(query, "plaid_account_id"), Some("7"));
            seen_limits_c.lock().unwrap().push((offset, limit));
            if limit == 2000 {
                return Ok(RawResponse {
                    status: 200,
                    body: Vec::new(),
                    remaining: Some(80),
                    reset: Some(1_700_000_060),
                    retry_after: None,
                    too_large: true,
                });
            }
            if offset == 0 {
                let mut parent = item(2);
                parent["is_group_parent"] = json!(true);
                let mut child = item(3);
                child["plaid_account_id"] = json!(7);
                child["group_parent_id"] = json!(2);
                child["plaid_metadata"] = json!({"authorized_datetime":"2026-12-15T09:49:03-07:00","location":{"lat":3,"lon":4,"address":"excluded"}});
                let mut unselected = item(4);
                unselected["manual_account_id"] = json!(99);
                Ok(ok_json(json!({
                    "has_more": true,
                    "transactions": [parent, child, unselected]
                })))
            } else {
                let mut next = item(5);
                next["plaid_account_id"] = json!(7);
                Ok(ok_json(json!({
                    "has_more": false,
                    "transactions": [next]
                })))
            }
        }));
        let client = Client::with_parts(transport, clock);
        let empty = BTreeMap::new();
        let got = client
            .fetch_pages(
                AccountFilter::Synced(7),
                None,
                None,
                &Selection::from(["synced.7".into()]),
                LookupNames {
                    categories: &empty,
                    tags: &empty,
                },
                &|| Ok(()),
            )
            .unwrap();
        assert_eq!(
            seen_limits.lock().unwrap().as_slice(),
            &[(0, 2000), (0, 1000), (3, 1000)]
        );
        assert_eq!(got.keys().copied().collect::<Vec<_>>(), vec![3, 5]);
        assert_eq!(got[&3].bucket.1, "094500_300");
        assert!(!got[&3].data.to_string().contains("excluded"));
    }

    #[test]
    fn rate_pacer_skips_sleep_when_comfortable_retries_429_and_rejects_excessive_retry_after() {
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_c = Arc::clone(&calls);
        let transport = Arc::new(FnTransport::new(move |_, _| {
            let n = calls_c.fetch_add(1, Ordering::AcqRel);
            match n {
                0 => Ok(RawResponse {
                    status: 200,
                    body: serde_json::to_vec(&json!({"account_id": 1, "budget_name": "B"}))
                        .unwrap(),
                    remaining: Some(85),
                    reset: Some(1_700_000_060),
                    retry_after: None,
                    too_large: false,
                }),
                1 => Ok(RawResponse {
                    status: 429,
                    body: Vec::new(),
                    remaining: Some(0),
                    reset: Some(1_700_000_005),
                    retry_after: Some(Duration::from_secs(3)),
                    too_large: false,
                }),
                2 => Ok(ok_json(json!({"account_id": 1, "budget_name": "B"}))),
                _ => Ok(RawResponse {
                    status: 429,
                    body: Vec::new(),
                    remaining: Some(0),
                    reset: None,
                    retry_after: Some(Duration::from_secs(120)),
                    too_large: false,
                }),
            }
        }));
        let client = Client::with_parts(transport, Arc::clone(&clock) as Arc<dyn Clock>);
        assert_eq!(client.budget(&|| Ok(())).unwrap().0, 1);
        assert_eq!(clock.total_slept(), Duration::ZERO);

        assert_eq!(client.budget(&|| Ok(())).unwrap().0, 1);
        assert!(clock.total_slept() >= Duration::from_secs(3));
        let slept_before = clock.total_slept();

        assert_eq!(client.budget(&|| Ok(())), Err(Error::Limited));
        assert_eq!(clock.total_slept(), slept_before);
    }

    #[test]
    fn rate_pacer_gates_sibling_workers_and_aborts_immediately_on_cancel() {
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let pacer = Arc::new(RatePacer::new(Arc::clone(&clock) as Arc<dyn Clock>));
        let barrier = Arc::new(Barrier::new(2));
        let cancel = Arc::new(AtomicBool::new(false));

        // Low remaining with delta reset pushes shared deadline for siblings.
        pacer.record_headers(Some(2), Some(6)).unwrap();
        let b1 = Arc::clone(&barrier);
        let p1 = Arc::clone(&pacer);
        let h1 = std::thread::spawn(move || {
            b1.wait();
            p1.wait_turn(&|| Ok(())).unwrap();
        });
        barrier.wait();
        pacer.wait_turn(&|| Ok(())).unwrap();
        h1.join().unwrap();
        assert!(clock.total_slept() >= Duration::from_secs(2));

        // Cancel trips during a long 429 wait before finishing all slices.
        pacer
            .record_rate_limit(Some(Duration::from_secs(30)), None)
            .unwrap();
        let ticks = AtomicUsize::new(0);
        let err = pacer.wait_turn(&|| {
            if ticks.fetch_add(1, Ordering::AcqRel) >= 2 {
                cancel.store(true, Ordering::Release);
            }
            if cancel.load(Ordering::Acquire) {
                Err(Error::Cancelled)
            } else {
                Ok(())
            }
        });
        assert_eq!(err, Err(Error::Cancelled));
        assert!(clock.sleep_calls() < 100);
    }

    #[test]
    fn transient_5xx_and_timeout_retry_once_and_distinguish_timeout_from_unavailable() {
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_c = Arc::clone(&calls);
        let transport = Arc::new(FnTransport::new(move |_, _| {
            match calls_c.fetch_add(1, Ordering::AcqRel) {
                0 => Ok(RawResponse {
                    status: 503,
                    body: Vec::new(),
                    remaining: Some(90),
                    reset: None,
                    retry_after: None,
                    too_large: false,
                }),
                1 => Ok(ok_json(json!({"account_id": 7, "budget_name": "OK"}))),
                2 | 3 => Err(TransportError::Timeout),
                _ => Ok(RawResponse {
                    status: 502,
                    body: Vec::new(),
                    remaining: Some(90),
                    reset: None,
                    retry_after: None,
                    too_large: false,
                }),
            }
        }));
        let client = Client::with_parts(transport, clock);
        assert_eq!(client.budget(&|| Ok(())).unwrap().0, 7);
        assert_eq!(client.budget(&|| Ok(())), Err(Error::Timeout));
        assert_eq!(client.budget(&|| Ok(())), Err(Error::Unavailable));
    }

    #[test]
    fn discover_oldest_date_detects_unordered_server_via_verify_probe() {
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let transport = Arc::new(FnTransport::new(|_, query| {
            let end = query_val(query, "end_date").unwrap();
            // Simulate a server returning newest-first even with start_date/end_date.
            if end == "2026-12-20" {
                Ok(ok_json(json!({
                    "has_more": true,
                    "transactions": [synth_item(10, "2026-12-20", Some(1), None)]
                })))
            } else {
                Ok(ok_json(json!({
                    "has_more": true,
                    "transactions": [synth_item(9, "2026-12-19", Some(1), None)]
                })))
            }
        }));
        let client = Client::with_parts(transport, clock);
        let got = client
            .discover_oldest_date(AccountFilter::All, jiff::civil::date(2026, 12, 20), &|| {
                Ok(())
            })
            .unwrap();
        assert_eq!(got, DateBounds::Unordered);
    }

    #[test]
    fn work_stop_guard_cancels_spawned_parallel_window_workers() {
        let stop = crate::WorkStop::new();
        let _guard = crate::WorkStopGuard::install(&stop);
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let stop_trigger = stop.clone();
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_c = Arc::clone(&hits);
        let transport = Arc::new(FnTransport::new(move |_, _| {
            let n = hits_c.fetch_add(1, Ordering::AcqRel);
            if n == 0 {
                stop_trigger.request();
            }
            Ok(ok_json(json!({"has_more": false, "transactions": []})))
        }));
        let client = Client::with_parts(transport, clock);
        let windows = build_year_windows(
            AccountFilter::All,
            jiff::civil::date(2015, 1, 1),
            jiff::civil::date(2026, 12, 31),
        );
        let empty = BTreeMap::new();
        let err = client.fetch_windows_parallel(
            &windows,
            &Selection::from(["cash".into()]),
            LookupNames {
                categories: &empty,
                tags: &empty,
            },
            Rows::new(),
            &|| Ok(()),
            &|_| (),
        );
        assert_eq!(err.err(), Some(Error::Busy));
        assert!(hits.load(Ordering::Acquire) < windows.len());
    }

    #[test]
    fn header_u64_reads_both_x_ratelimit_and_ratelimit_headers() {
        let mut h1 = ureq::http::HeaderMap::new();
        h1.insert("x-ratelimit-remaining", "42".parse().unwrap());
        h1.insert("x-ratelimit-reset", "1797809720".parse().unwrap());
        assert_eq!(
            header_u64(&h1, &["x-ratelimit-remaining", "ratelimit-remaining"]),
            Some(42)
        );
        assert_eq!(
            header_u64(&h1, &["x-ratelimit-reset", "ratelimit-reset"]),
            Some(1_797_809_720)
        );

        let mut h2 = ureq::http::HeaderMap::new();
        h2.insert("ratelimit-remaining", "7".parse().unwrap());
        h2.insert("ratelimit-reset", "12".parse().unwrap());
        assert_eq!(
            header_u64(&h2, &["x-ratelimit-remaining", "ratelimit-remaining"]),
            Some(7)
        );
        assert_eq!(
            header_u64(&h2, &["x-ratelimit-reset", "ratelimit-reset"]),
            Some(12)
        );
    }

    #[test]
    fn duplicate_older_rows_loop_guard_account_validation_and_evidence_projection_invariants() {
        let clock = Arc::new(FakeClock::new(1_700_000_000));
        let mut newer = item(1);
        newer["updated_at"] = json!("2026-12-17T04:05:06Z");
        newer["payee"] = json!("Bakery");
        let mut child = item(3);
        child["plaid_account_id"] = json!(7);
        child["group_parent_id"] = json!(2);
        child["plaid_metadata"] = json!({
            "authorized_datetime": "2026-12-15T09:49:03-07:00",
            "location": {"lat": 3, "lon": 4, "address": "excluded"}
        });
        child["children"] = json!([{"notes": "excluded"}]);
        let mut split = item(5);
        split["split_parent_id"] = json!(1);
        let mut historic = item(6);
        historic["date"] = json!("2013-04-16");

        let p0 = json!({"has_more": true, "transactions": [newer.clone(), child]});
        let p1 = json!({"has_more": false, "transactions": [item(1), split, historic]});
        let p0_c = p0.clone();
        let transport = Arc::new(FnTransport::new(move |_, query| {
            let offset: usize = query_val(query, "offset").unwrap().parse().unwrap();
            if offset == 0 {
                Ok(ok_json(p0_c.clone()))
            } else {
                Ok(ok_json(p1.clone()))
            }
        }));
        let client = Client::with_parts(transport, clock.clone());
        let empty = BTreeMap::new();
        let got = client
            .fetch_pages(
                AccountFilter::All,
                None,
                None,
                &Selection::from(["cash".into(), "synced.7".into()]),
                LookupNames {
                    categories: &empty,
                    tags: &empty,
                },
                &|| Ok(()),
            )
            .unwrap();
        assert_eq!(got.keys().copied().collect::<Vec<_>>(), vec![1, 3, 5, 6]);
        // Newer updated_at wins over older duplicate on a later page.
        assert_eq!(got[&1].data["payee"], "Bakery");
        assert_eq!(got[&1].bucket.1, "120000_300");
        assert!(got[&1].data["time"].is_null());
        assert_eq!(got[&3].bucket.1, "094500_300");
        assert_eq!(got[&3].data["time"], "09:49:03");
        assert_eq!(got[&3].data["location"], json!({"lat": 3.0, "lon": 4.0}));
        assert!(!got[&3].data.to_string().contains("excluded"));
        assert_eq!(got[&5].data["split_parent_id"], 1);
        assert_eq!(got[&6].bucket.0, "20130416");

        // Infinite pagination loop guard rejects repeating IDs with has_more=true.
        let stuck_transport = Arc::new(FnTransport::new(move |_, _| Ok(ok_json(p0.clone()))));
        let stuck_client = Client::with_parts(stuck_transport, clock);
        assert_eq!(
            stuck_client
                .fetch_pages(
                    AccountFilter::All,
                    None,
                    None,
                    &Selection::from(["cash".into()]),
                    LookupNames {
                        categories: &empty,
                        tags: &empty,
                    },
                    &|| Ok(()),
                )
                .err(),
            Some(Error::Response)
        );

        // account() rejects missing account IDs and transactions with both IDs set.
        assert!(account(&json!({"is_group_parent": false})).is_err());
        assert!(
            account(&json!({
                "is_group_parent": false,
                "manual_account_id": 1,
                "plaid_account_id": 2
            }))
            .is_err()
        );
    }
}
