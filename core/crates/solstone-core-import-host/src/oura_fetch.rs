// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Asking Oura for a range of days, page by page, into a run's staging.
//!
//! The fetch is the first phase of an Oura run (`body_segments.rs`). It writes
//! the staged format the scan reads (`solstone-core-import-sources/src/oura_run.rs`):
//! each page lands whole under `pages/<endpoint>/<chunk>-<n>.json`, and only then
//! is it added to `pages/index.json`. A run killed while fetching carries on from
//! the page after the last one the index names.
//!
//! The transport, its retries on 429 and 5xx, the reading of a 403 and the token
//! refresh are `solstone-core-import`'s `oura_http`.
//! Tokens are the journal's Oura sign-in. They are read when the fetch starts, and
//! a 401 is answered by taking the token lock, reading them again, and either
//! using a refresh the other path just made or making the one refresh this run
//! may make. A 401 after that ends the run.
//!
//! What was asked, and how each endpoint ended, is kept in the run state, so a run
//! resumed on a later day asks for the same days and reports the same results.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::civil::{Date, Time};
use jiff::tz::{Offset, TimeZone};
use jiff::{SignedDuration, Timestamp, ToSpan as _, ZonedDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use solstone_core_import::oura_http::{
    API_BASE, HttpResponse, LiveOuraHttp, OuraHttp, OuraSettings, ResponseClass, classify_response,
    encode_form, refresh, request_with_retry, settings,
};
use solstone_core_import::{BodyIngestError, BodyIngestErrorKind};
use solstone_core_import_sources::oura::ENDPOINTS;
use solstone_core_journal_io::{
    AtomicWriteOptions, LockError, LockOptions, atomic_replace, hold_lock,
};

use crate::body_segments::Stop;
use crate::oura_coverage::{Claim, Coverage};

/// Sent with every request: Oura refuses requests without one.
pub const USER_AGENT: &str = concat!("solstone-journal/", env!("CARGO_PKG_VERSION"));
/// The token lock, held here only around a token refresh. It is a sidecar beside
/// the cursor an earlier sync left, whose bytes this path never reads.
const OLD_SYNC_LOCK: &str = "imports/oura.json";
/// How long a refresh waits for the token lock: the lock's own default.
pub const OLD_LOCK_TIMEOUT: Duration = solstone_core_journal_io::DEFAULT_LOCK_TIMEOUT;
const HEARTRATE: &str = "heartrate";
/// Oura documents no longest range for date endpoints; a year at a time is what
/// the earlier sync asked.
const DATE_CHUNK_DAYS: i64 = 364;
/// Oura refuses a heartrate span whose dates are more than 30 apart.
const HEARTRATE_CHUNK_DAYS: i64 = 30;
const MOST_HEARTRATE_DATES: i64 = 30;
const MOST_PAGES_PER_CHUNK: usize = 1_000;
/// How many times one run answers a 401, adopting another path's refresh or
/// making its own, before it stops.
const MOST_RENEWALS: u32 = 4;
/// A run with no range asks again from this many days before what it last covered.
const TRAILING_DAYS: i64 = 7;
/// The first day a run with no range asks about.
const HISTORY_FLOOR: (i16, i8, i8) = (2015, 1, 1);
const INDEX_FILE: &str = "index.json";
const PRIVATE: AtomicWriteOptions = AtomicWriteOptions { mode: Some(0o600) };
/// Oura's scopes, as its API names them.
const SCOPES: [&str; 9] = [
    "email",
    "personal",
    "daily",
    "heartrate",
    "workout",
    "tag",
    "session",
    "spo2",
    "heart_health",
];

/// Whose tokens a fetch sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OuraAuth {
    /// The journal's own Oura sign-in, refreshed as Oura asks.
    Journal,
    /// None: for a transport that serves recorded responses.
    None,
}

/// Why a whole run stopped before writing anything, each with what to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OuraStop {
    /// A 401 after the one refresh a run makes, or a refresh Oura refused.
    Authorization,
    /// Oura says the account's membership isn't active.
    Membership,
    /// Something holds the token lock past the wait.
    AnotherSync,
}

impl OuraStop {
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Authorization => "Oura's authorization needs renewing: connect Oura again.",
            Self::Membership => {
                "Oura says this account has no active membership, so it shares no data. Run this again once the membership is active."
            }
            Self::AnotherSync => "Another Oura sync is running; run this again when it finishes.",
        }
    }
}

/// How an Oura import ended short.
#[derive(Debug, PartialEq, Eq)]
pub enum OuraImportError {
    Stop(OuraStop),
    Failed(String),
}

impl fmt::Display for OuraImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stop(stop) => formatter.write_str(stop.words()),
            Self::Failed(error) => formatter.write_str(error),
        }
    }
}

/// How one endpoint ended: exactly one of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultKind {
    Read,
    Empty,
    Refused,
    RefusedPartWay,
    FailedPartWay,
    Failed,
}

impl ResultKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Empty => "empty",
            Self::Refused => "refused",
            Self::RefusedPartWay => "refused part-way",
            Self::FailedPartWay => "failed part-way",
            Self::Failed => "failed",
        }
    }
}

/// One endpoint's result, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndpointReport {
    pub endpoint: String,
    pub kind: ResultKind,
    pub words: String,
}

impl EndpointReport {
    /// The line the entry prints and the summary holds.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "- {}: {}: {}",
            solstone_core_import_sources::apple_health::name_words(&self.endpoint),
            self.kind.as_str(),
            self.words
        )
    }
}

/// Why Oura refused an endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Refusal {
    /// The scopes Oura's own answer names.
    Named { scopes: Vec<String> },
    /// The scope Oura documents for this endpoint, or its description implies.
    Documented { scope: String },
    /// Oura maps this endpoint to no scope, and its answer named none.
    NotNamed,
    /// A 403 that names neither a scope nor a membership: what Oura said.
    Said { detail: String },
}

impl Refusal {
    fn words(&self) -> String {
        match self {
            Self::Named { scopes } => format!(
                "Oura says this needs the {} permission; to bring it in, connect Oura again and allow it",
                scopes
                    .iter()
                    .map(|scope| format!("\"{scope}\""))
                    .collect::<Vec<_>>()
                    .join(" and ")
            ),
            Self::Documented { scope } => format!(
                "this needs the \"{scope}\" permission; to bring it in, connect Oura again and allow it"
            ),
            Self::NotNamed => "Oura didn't say which permission this needs".to_owned(),
            Self::Said { detail } => format!("Oura said: {detail}"),
        }
    }
}

/// How an endpoint's fetch ended. `whole` is how many of its chunks arrived whole
/// before the one that didn't.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub(crate) enum Outcome {
    Read { count: u64 },
    Empty,
    Refused { whole: usize, why: Refusal },
    Failed { whole: usize, error: String },
}

/// One endpoint's part of a fetch: the owner days asked, its chunks exactly as
/// sent, and how it ended once it has.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct EndpointPlan {
    pub(crate) from: String,
    pub(crate) to: String,
    /// A date endpoint's Oura days, first and last; heartrate's instants, the
    /// first and the one after the last, with the fixed zone's offset.
    pub(crate) chunks: Vec<[String; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) result: Option<Outcome>,
}

impl EndpointPlan {
    /// How many of its chunks arrived whole.
    fn whole(&self) -> usize {
        match &self.result {
            Some(Outcome::Read { .. } | Outcome::Empty) => self.chunks.len(),
            Some(Outcome::Refused { whole, .. } | Outcome::Failed { whole, .. }) => *whole,
            None => 0,
        }
    }
}

/// A run's fetch, kept in its state.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FetchState {
    /// The range the request named, first and last owner day. `None` for a run
    /// that worked its range out from coverage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) asked: Option<[String; 2]>,
    pub(crate) endpoints: BTreeMap<String, EndpointPlan>,
}

/// What a run's request says about its fetch, for the writer.
pub(crate) struct FetchInput<'a> {
    pub(crate) range: Option<(Date, Date)>,
    pub(crate) transport: RefCell<&'a mut dyn OuraHttp>,
    pub(crate) auth: OuraAuth,
    pub(crate) old_lock_timeout: Duration,
}

fn day_text(date: Date) -> String {
    date.strftime("%Y-%m-%d").to_string()
}

fn parse_day(text: &str) -> Option<Date> {
    Date::strptime("%Y-%m-%d", text).ok()
}

fn parse_instant(text: &str) -> Option<Timestamp> {
    solstone_core_time::parse_rfc3339(text)
        .ok()
        .map(|instant| instant.timestamp())
}

/// The first instant of an owner day on the fixed zone, which a zone that skips
/// midnight starts later.
fn start_of_day(date: Date, zone: &TimeZone) -> ZonedDateTime {
    (0..24)
        .find_map(|hour| {
            let wall = date.to_datetime(Time::new(hour, 0, 0, 0).ok()?);
            solstone_core_time::from_local(zone, wall).earliest()
        })
        .unwrap_or_else(|| {
            Offset::UTC
                .to_timestamp(date.to_datetime(Time::midnight()))
                .unwrap_or(Timestamp::MIN)
                .to_zoned_datetime(zone.clone())
        })
}

fn instant_text(instant: &ZonedDateTime) -> String {
    solstone_core_time::zoned_rfc3339(instant, solstone_core_time::Precision::Secs, false)
}

/// How many dates apart two instants are, as written with their offsets and in
/// UTC, whichever is more: Oura's documentation doesn't say which it counts.
fn dates_apart(from: &ZonedDateTime, to: &ZonedDateTime) -> i64 {
    let days = |from: Date, to: Date| from.duration_until(to).as_hours() / 24;
    let utc = |instant: &ZonedDateTime| Offset::UTC.to_datetime(instant.timestamp()).date();
    let written = days(from.date(), to.date());
    written.max(days(utc(from), utc(to)))
}

/// Heartrate's chunks over owner days `from` to `to`: instants from `from` 00:00
/// to `to` 24:00 on the fixed zone, in half-open spans of 30 days that meet end to
/// start, each a day shorter where a change of offset would put its ends more than
/// 30 dates apart.
fn heartrate_chunks(from: Date, to: Date, zone: &TimeZone) -> Vec<[String; 2]> {
    let mut chunks = Vec::new();
    let end = to + 1.day();
    let mut day = from;
    while day < end {
        let mut next = (day + HEARTRATE_CHUNK_DAYS.days()).min(end);
        while next > day + 1.day()
            && dates_apart(&start_of_day(day, zone), &start_of_day(next, zone))
                > MOST_HEARTRATE_DATES
        {
            next -= 1.day();
        }
        chunks.push([
            instant_text(&start_of_day(day, zone)),
            instant_text(&start_of_day(next, zone)),
        ]);
        day = next;
    }
    chunks
}

/// A date endpoint's chunks over Oura days `from` to `to`, a year at a time.
fn date_chunks(from: Date, to: Date) -> Vec<[String; 2]> {
    let mut chunks = Vec::new();
    let mut first = from;
    while first <= to {
        let last = (first + (DATE_CHUNK_DAYS - 1).days()).min(to);
        chunks.push([day_text(first), day_text(last)]);
        first = last + 1.day();
    }
    chunks
}

/// What a new run asks for: the range named, or for each endpoint every stretch
/// since the floor that coverage doesn't hold, and its trailing week.
pub(crate) fn plan(
    range: Option<(Date, Date)>,
    coverage: &Coverage,
    today: Date,
    zone: &TimeZone,
) -> Result<FetchState, String> {
    if let Some((from, to)) = range
        && from > to
    {
        return Err(format!(
            "the range ends on {}, before it starts on {}: put the earlier date first",
            day_text(to),
            day_text(from)
        ));
    }
    let mut endpoints = BTreeMap::new();
    for endpoint in ENDPOINTS {
        let spans = match range {
            Some(span) => vec![span],
            None => unheld_spans(coverage, endpoint, today, zone)?,
        };
        let from = spans.first().map_or(today, |span| span.0);
        let to = spans.last().map_or(today, |span| span.1);
        let chunks = spans
            .into_iter()
            .flat_map(|(from, to)| {
                if endpoint == HEARTRATE {
                    heartrate_chunks(from, to, zone)
                } else {
                    date_chunks(from, to)
                }
            })
            .collect();
        endpoints.insert(
            endpoint.to_owned(),
            EndpointPlan {
                from: day_text(from),
                to: day_text(to),
                chunks,
                result: None,
            },
        );
    }
    Ok(FetchState {
        asked: range.map(|(from, to)| [day_text(from), day_text(to)]),
        endpoints,
    })
}

/// What a run with no range asks an endpoint for: every span from the floor to
/// today that coverage doesn't hold, and the trailing week, which Oura can revise.
fn unheld_spans(
    coverage: &Coverage,
    endpoint: &str,
    today: Date,
    zone: &TimeZone,
) -> Result<Vec<(Date, Date)>, String> {
    let (year, month, day) = HISTORY_FLOOR;
    let floor = Date::new(year, month, day).map_err(|_| "the floor isn't a day")?;
    let trailing = (today - TRAILING_DAYS.days()).max(floor);
    coverage.unheld_spans(endpoint, floor, trailing, today, zone)
}

/// What a run would ask Oura for, in words, from what the journal holds. It
/// writes nothing and asks Oura nothing.
pub(crate) fn endpoint_plan_lines(
    journal: &Path,
    range: Option<(Date, Date)>,
    today: Date,
    zone: &TimeZone,
) -> Result<String, String> {
    let coverage = crate::oura_coverage::read_coverage(journal)?;
    plan(range, &coverage, today, zone)?;
    let mut lines = String::from("this would ask Oura for:\n");
    for endpoint in ENDPOINTS {
        let spans = match range {
            Some(span) => vec![span],
            None => unheld_spans(&coverage, endpoint, today, zone)?,
        };
        let days = spans
            .iter()
            .map(|(from, to)| {
                if from == to {
                    day_text(*from)
                } else {
                    format!("{} to {}", day_text(*from), day_text(*to))
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let name = solstone_core_import_sources::apple_health::name_words(endpoint);
        let _ = writeln!(lines, "  {name}: {days}");
    }
    lines.push_str("nothing was saved. add --save to bring it in.\n");
    Ok(lines)
}

impl FetchState {
    /// Whether a request carries this fetch on: one naming no range carries on
    /// whatever the stopped run asked; one naming a range, only the same range.
    pub(crate) fn resumed_by(&self, range: Option<(Date, Date)>) -> bool {
        range.is_none_or(|(from, to)| self.asked == Some([day_text(from), day_text(to)]))
    }

    /// What each endpoint fetched whole.
    pub(crate) fn claims(&self) -> BTreeMap<String, Vec<Claim>> {
        let mut claims = BTreeMap::new();
        for (endpoint, plan) in &self.endpoints {
            let chunks: Vec<Claim> = plan.chunks[..plan.whole()]
                .iter()
                .filter_map(|[from, to]| {
                    if endpoint == HEARTRATE {
                        Some(Claim::Instants(parse_instant(from)?, parse_instant(to)?))
                    } else {
                        Some(Claim::Days(parse_day(from)?, parse_day(to)?))
                    }
                })
                .collect();
            claims.insert(endpoint.clone(), chunks);
        }
        claims
    }

    /// Whether `pages` still holds every page of each chunk an endpoint finished,
    /// as the index recorded it. A restore carries the state and leaves the pages
    /// out, and a fetch skips an endpoint it has finished, so without them its
    /// documents would never be written and its days would still be claimed.
    pub(crate) fn staged_whole(&self, pages: &Path) -> bool {
        if !self.endpoints.is_empty()
            && self.endpoints.values().all(|plan| plan.result.is_some())
            && !pages.join(INDEX_FILE).is_file()
        {
            return false;
        }
        let Ok(index) = read_index(pages) else {
            return false;
        };
        self.endpoints.iter().all(|(endpoint, plan)| {
            (0..plan.whole()).all(|chunk| {
                let mut staged = index
                    .pages
                    .iter()
                    .filter(|entry| entry.endpoint == *endpoint && entry.chunk == chunk)
                    .peekable();
                staged.peek().is_some()
                    && staged.all(|entry| {
                        fs::read(pages.join(&entry.file))
                            .is_ok_and(|bytes| sha256_hex(&bytes) == entry.sha256)
                    })
            })
        })
    }

    /// Endpoints Oura refused or that failed, which make the import partly failed.
    pub(crate) fn not_read(&self) -> Vec<String> {
        self.endpoints
            .iter()
            .filter(|(_, plan)| {
                matches!(
                    plan.result,
                    Some(Outcome::Refused { .. } | Outcome::Failed { .. })
                )
            })
            .map(|(endpoint, _)| endpoint.clone())
            .collect()
    }

    /// Each endpoint's result, in the order Oura is asked.
    pub(crate) fn reports(&self, zone: &TimeZone) -> Vec<EndpointReport> {
        ENDPOINTS
            .iter()
            .filter_map(|endpoint| {
                let plan = self.endpoints.get(*endpoint)?;
                Some(report(endpoint, plan, plan.result.as_ref()?, zone))
            })
            .collect()
    }

    /// Append this fetch's results section onto a stored Markdown summary document.
    pub(crate) fn push_summary_section(
        &self,
        doc: &mut solstone_core_format::stored_markdown::Document,
        zone: &TimeZone,
    ) {
        use solstone_core_format::stored_markdown::body_summary::{
            Copy, MetricLabel, OuraRefusalCopy,
        };

        doc.push_body_summary(Copy::SectionFromOura);
        doc.push_str("\n\n");
        for endpoint in ENDPOINTS {
            let Some(plan) = self.endpoints.get(endpoint) else {
                continue;
            };
            let Some(outcome) = plan.result.as_ref() else {
                continue;
            };
            let label = MetricLabel::from_raw(
                endpoint,
                solstone_core_import_sources::apple_health::name_words(endpoint),
            );
            let heartrate = endpoint == HEARTRATE;
            let through_value = |whole: usize| {
                if heartrate {
                    chunk_last_day(endpoint, &plan.chunks[whole - 1], zone)
                } else {
                    plan.chunks[whole - 1][1].clone()
                }
            };
            let refusal_copy = |why: &Refusal| match why {
                Refusal::Named { scopes } => OuraRefusalCopy::Named {
                    scopes: scopes
                        .iter()
                        .map(|scope| format!("\"{scope}\""))
                        .collect::<Vec<_>>()
                        .join(" and "),
                },
                Refusal::Documented { scope } => OuraRefusalCopy::Documented {
                    scope: scope.clone(),
                },
                Refusal::NotNamed => OuraRefusalCopy::NotNamed,
                Refusal::Said { detail } => OuraRefusalCopy::Said {
                    detail: detail.clone(),
                },
            };
            let copy = match outcome {
                Outcome::Read { count } => Copy::OuraReadLine {
                    endpoint: label,
                    heartrate,
                    count: *count,
                    from: plan.from.clone(),
                    to: plan.to.clone(),
                },
                Outcome::Empty => Copy::OuraEmptyLine {
                    endpoint: label,
                    heartrate,
                    from: plan.from.clone(),
                    to: plan.to.clone(),
                },
                Outcome::Refused { whole: 0, why } => Copy::OuraRefusedLine {
                    endpoint: label,
                    why: refusal_copy(why),
                },
                Outcome::Refused { whole, why } => Copy::OuraRefusedPartWayLine {
                    endpoint: label,
                    heartrate,
                    through: through_value(*whole),
                    why: refusal_copy(why),
                },
                Outcome::Failed { whole: 0, error } => Copy::OuraFailedLine {
                    endpoint: label,
                    error: error.clone(),
                },
                Outcome::Failed { whole, error } => Copy::OuraFailedPartWayLine {
                    endpoint: label,
                    heartrate,
                    through: through_value(*whole),
                    error: error.clone(),
                },
            };
            doc.push_body_summary(copy);
            doc.push_str("\n");
        }
        doc.push_str("\n");
    }
}

/// The last day a chunk asked for, as its result names it.
fn chunk_last_day(endpoint: &str, chunk: &[String; 2], zone: &TimeZone) -> String {
    if endpoint == HEARTRATE {
        parse_instant(&chunk[1])
            .map(|end| {
                day_text(
                    (end - SignedDuration::from_secs(1))
                        .to_zoned_datetime(zone.clone())
                        .date(),
                )
            })
            .unwrap_or_else(|| chunk[1].clone())
    } else {
        format!("Oura's day {}", chunk[1])
    }
}

fn report(
    endpoint: &str,
    plan: &EndpointPlan,
    outcome: &Outcome,
    zone: &TimeZone,
) -> EndpointReport {
    let days = if endpoint == HEARTRATE {
        format!("{} to {}", plan.from, plan.to)
    } else {
        format!("Oura's days {} to {}", plan.from, plan.to)
    };
    let through = |whole: usize| chunk_last_day(endpoint, &plan.chunks[whole - 1], zone);
    let (kind, words) = match outcome {
        Outcome::Read { count } => {
            let noun = match (endpoint == HEARTRATE, *count == 1) {
                (true, true) => "reading",
                (true, false) => "readings",
                (false, true) => "entry",
                (false, false) => "entries",
            };
            (ResultKind::Read, format!("{count} {noun} for {days}"))
        }
        Outcome::Empty => (ResultKind::Empty, format!("nothing for {days}")),
        Outcome::Refused { whole: 0, why } => (ResultKind::Refused, why.words()),
        Outcome::Refused { whole, why } => (
            ResultKind::RefusedPartWay,
            format!(
                "read in full through {}, then {}",
                through(*whole),
                why.words()
            ),
        ),
        Outcome::Failed { whole: 0, error } => (ResultKind::Failed, error.clone()),
        Outcome::Failed { whole, error } => (
            ResultKind::FailedPartWay,
            format!("read in full through {}, then {error}", through(*whole)),
        ),
    };
    EndpointReport {
        endpoint: endpoint.to_owned(),
        kind,
        words,
    }
}

/// The scope an endpoint needs, where Oura documents it or its scope's
/// description says so. Oura maps the rest to none.
fn documented_scope(endpoint: &str) -> Option<&'static str> {
    Some(match endpoint {
        "daily_readiness" | "daily_sleep" | "daily_activity" | "sleep" => "daily",
        "daily_spo2" => "spo2",
        "heartrate" => "heartrate",
        "workout" => "workout",
        "session" => "session",
        "enhanced_tag" => "tag",
        _ => return None,
    })
}

/// What a 403's body says, as text.
fn detail_of(body: &str) -> String {
    let detail = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value.get("detail")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| body.trim().to_owned());
    detail.chars().take(300).collect()
}

/// The scopes a 403's detail names, as whole words.
fn named_scopes(detail: &str) -> Vec<String> {
    let lower = detail.to_ascii_lowercase();
    let words: BTreeSet<&str> = lower
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    SCOPES
        .iter()
        .filter(|scope| words.contains(**scope))
        .map(|scope| (*scope).to_owned())
        .collect()
}

fn refusal(endpoint: &str, permission: bool, body: &str) -> Refusal {
    let detail = detail_of(body);
    if !permission {
        return Refusal::Said { detail };
    }
    let scopes = named_scopes(&detail);
    if !scopes.is_empty() {
        return Refusal::Named { scopes };
    }
    match documented_scope(endpoint) {
        Some(scope) => Refusal::Documented {
            scope: scope.to_owned(),
        },
        None => Refusal::NotNamed,
    }
}

/// An error the transport, its retries or Oura's answer gave, in words.
fn failure_words(stage: &str) -> String {
    match stage {
        "api_retry_exhausted" => "Oura was busy or unavailable each time it was asked".to_owned(),
        "http_get" | "http_post" => "Oura couldn't be reached".to_owned(),
        "http_read" => "Oura's answer was cut off".to_owned(),
        "http_response_too_large" => {
            "Oura's answer was larger than the journal reads at once".to_owned()
        }
        "http_utf8" | "api_json" | "api_object" | "api_data" => {
            "Oura's answer couldn't be read".to_owned()
        }
        other => format!("Oura's answer couldn't be used ({other})"),
    }
}

/// One staged page, as the index names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct IndexEntry {
    endpoint: String,
    chunk: usize,
    n: usize,
    file: String,
    sha256: String,
    /// A heartrate chunk's instants, so the scan reads only its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    to: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Index {
    pages: Vec<IndexEntry>,
}

fn read_index(pages: &Path) -> Result<Index, String> {
    let path = pages.join(INDEX_FILE);
    match fs::read(&path) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes).map_err(|error| format!("{}: {error}", path.display()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Index::default()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

fn save_index(pages: &Path, index: &Index) -> Result<(), String> {
    let bytes = serde_json::to_vec(index).map_err(|error| error.to_string())?;
    atomic_replace(pages.join(INDEX_FILE), &bytes, PRIVATE).map_err(|error| error.to_string())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A page's `data`, or `None` when the answer isn't a page.
fn page_data(body: &str) -> Option<(Vec<Value>, Option<String>)> {
    let Value::Object(mut page) = serde_json::from_str::<Value>(body).ok()? else {
        return None;
    };
    let Value::Array(data) = page.remove("data")? else {
        return None;
    };
    let next = page
        .get("next_token")
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
        .map(str::to_owned);
    Some((data, next))
}

/// How a request ended short.
enum Fault {
    /// The run stops.
    Stop(OuraStop),
    /// The run can't go on, for every endpoint alike.
    Run(String),
    /// This endpoint can't go on.
    Endpoint(String),
}

impl From<Fault> for Stop {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Stop(stop) => Stop::Oura(stop),
            Fault::Run(words) | Fault::Endpoint(words) => Stop::Failed(words),
        }
    }
}

const TOKEN_STORE_WORDS: &str =
    "Oura renewed its authorization and the journal couldn't save it: connect Oura again.";

const SIGN_IN_UNAVAILABLE: &str = "the journal couldn't reach your computer's key store to open its Oura sign-in: run this again.";

/// The journal's tokens, as its Oura sign-in holds them.
fn load_settings(journal: &Path) -> Result<OuraSettings, Fault> {
    settings(journal).map_err(|error| match error.stage() {
        "oura_config_missing" | "authorization_needed" | "journal_config_missing" => {
            Fault::Run("Oura isn't connected to this journal: connect Oura first.".to_owned())
        }
        "journal_config" => Fault::Run("the journal's settings couldn't be read".to_owned()),
        "sign_in_unavailable" => Fault::Run(SIGN_IN_UNAVAILABLE.to_owned()),
        "sign_in_storage" => Fault::Run(
            "the journal couldn't read its saved Oura sign-in: check storage and try again."
                .to_owned(),
        ),
        _ => Fault::Stop(OuraStop::Authorization),
    })
}

/// The tokens a fetch sends, and how it answers a 401.
struct Tokens<'j> {
    journal: &'j Path,
    auth: OuraAuth,
    settings: OuraSettings,
    /// This run made its one refresh.
    refreshed: bool,
    renewals: u32,
    lock_timeout: Duration,
}

impl<'j> Tokens<'j> {
    fn load(journal: &'j Path, input: &FetchInput<'_>, zone: &TimeZone) -> Result<Self, Fault> {
        let (settings, refreshed) = match input.auth {
            OuraAuth::Journal => (load_settings(journal)?, false),
            // Nothing to renew: a 401 from a recorded answer ends the run.
            OuraAuth::None => (
                OuraSettings {
                    client_id: String::new(),
                    client_secret: None,
                    access_token: "none".to_owned(),
                    refresh_token: String::new(),
                    token_type: "Bearer".to_owned(),
                    timezone: zone.iana_name().unwrap_or_default().to_owned(),
                },
                true,
            ),
        };
        Ok(Self {
            journal,
            auth: input.auth,
            settings,
            refreshed,
            renewals: 0,
            lock_timeout: input.old_lock_timeout,
        })
    }

    /// One request, through `oura_http`'s retries. That function refreshes on a
    /// 401 by itself, without the lock and without reading the tokens again, so it is
    /// never let to: asked not to persist, it says a refresh is needed instead, and
    /// this answers that under the lock. After this run's refresh, it hands back a
    /// 401 as it is, which ends the run.
    fn get(
        &mut self,
        http: &mut dyn OuraHttp,
        endpoint: &str,
        query: &BTreeMap<String, String>,
    ) -> Result<HttpResponse, Fault> {
        loop {
            match request_with_retry(
                http,
                endpoint,
                query,
                &mut self.settings,
                &mut self.refreshed,
                self.journal,
                false,
            ) {
                Err(error) if error.stage() == "authorization_refresh_requires_save" => {
                    self.renew(http)?;
                }
                Err(error) => return Err(Fault::Endpoint(failure_words(error.stage()))),
                // Not a permission: the authorization itself.
                Ok(response) if response.status == 401 => {
                    return Err(Fault::Stop(OuraStop::Authorization));
                }
                Ok(response) => return Ok(response),
            }
        }
    }

    /// Oura answered with a page, so the sign-in and the membership both hold. Only
    /// that ends a warning an earlier stop left, and only for the journal's own
    /// sign-in: a run can finish without Oura ever answering.
    fn answered(&self) {
        if self.auth == OuraAuth::Journal {
            solstone_core_import::oura_http::clear_sync_attention(self.journal);
        }
    }

    /// Answer a 401: under the old sync's lock, read the tokens again, and use
    /// them if another path changed them; otherwise make this run's one refresh,
    /// which writes the rotated tokens to the sign-in.
    fn renew(&mut self, http: &mut dyn OuraHttp) -> Result<(), Fault> {
        self.renewals += 1;
        if self.renewals > MOST_RENEWALS {
            return Err(Fault::Stop(OuraStop::AnotherSync));
        }
        let _old_sync = hold_lock(
            self.journal.join(OLD_SYNC_LOCK),
            LockOptions {
                timeout: self.lock_timeout,
                mode: Some(0o600),
                ..LockOptions::default()
            },
        )
        .map_err(|error| match error {
            LockError::Timeout(_) => Fault::Stop(OuraStop::AnotherSync),
            other => Fault::Run(format!("the Oura sync lock couldn't be taken: {other}")),
        })?;
        solstone_core_import::oura_http::apply_held_renewal(self.journal)
            .map_err(|_| Fault::Run(TOKEN_STORE_WORDS.to_owned()))?;
        let mut current = load_settings(self.journal)?;
        if current.access_token != self.settings.access_token
            || current.refresh_token != self.settings.refresh_token
        {
            self.settings = current;
            return Ok(());
        }
        refresh(http, &mut current, self.journal, true).map_err(|error| match error.stage() {
            "sign_in_unavailable" => Fault::Run(SIGN_IN_UNAVAILABLE.to_owned()),
            "authorization_refresh" => Fault::Stop(OuraStop::Authorization),
            "token_store" => Fault::Run(TOKEN_STORE_WORDS.to_owned()),
            _ => Fault::Run(
                "Oura couldn't be reached to renew its authorization; run this again.".to_owned(),
            ),
        })?;
        self.refreshed = true;
        self.settings = current;
        Ok(())
    }
}

fn chunk_query(endpoint: &str, chunk: &[String; 2]) -> BTreeMap<String, String> {
    if endpoint == HEARTRATE {
        BTreeMap::from([
            ("start_datetime".to_owned(), chunk[0].clone()),
            ("end_datetime".to_owned(), chunk[1].clone()),
        ])
    } else {
        // One day past the chunk's last: right whether Oura reads the end as
        // inclusive or not, since a document seen twice is read once.
        let end =
            parse_day(&chunk[1]).map_or_else(|| chunk[1].clone(), |last| day_text(last + 1.day()));
        BTreeMap::from([
            ("start_date".to_owned(), chunk[0].clone()),
            ("end_date".to_owned(), end),
        ])
    }
}

/// How many documents an endpoint's staged pages hold, each id once, or how many
/// readings fall in their chunks.
fn staged_count(endpoint: &str, index: &Index, pages: &Path) -> Result<u64, String> {
    let mut ids = BTreeSet::new();
    let mut readings = 0_u64;
    for entry in index
        .pages
        .iter()
        .filter(|entry| entry.endpoint == endpoint)
    {
        let path = pages.join(&entry.file);
        let body =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let Some((data, _)) = page_data(&body) else {
            continue;
        };
        for item in data {
            if endpoint == HEARTRATE {
                let at = item
                    .get("timestamp")
                    .and_then(Value::as_str)
                    .and_then(parse_instant);
                let from = entry.from.as_deref().and_then(parse_instant);
                let to = entry.to.as_deref().and_then(parse_instant);
                if let (Some(at), Some(from), Some(to)) = (at, from, to)
                    && (at < from || at >= to)
                {
                    continue;
                }
                readings += 1;
            } else if let Some(id) = item.get("id").and_then(Value::as_str) {
                ids.insert(id.to_owned());
            }
        }
    }
    Ok(if endpoint == HEARTRATE {
        readings
    } else {
        ids.len() as u64
    })
}

/// What one fetch needs from the run it is part of.
pub(crate) struct FetchRun<'r> {
    pub(crate) journal: &'r Path,
    pub(crate) pages: PathBuf,
    pub(crate) zone: &'r TimeZone,
    /// Called at each named point; the run stops there when it says so.
    pub(crate) point: &'r dyn Fn(&str) -> Result<(), Stop>,
}

/// Fetch every endpoint the state hasn't finished, into the run's staging. `save`
/// keeps the state each time an endpoint ends.
pub(crate) fn fetch(
    run: &FetchRun<'_>,
    state: &mut FetchState,
    input: &FetchInput<'_>,
    save: &mut dyn FnMut(&FetchState) -> Result<(), String>,
) -> Result<(), Stop> {
    let pending: Vec<&str> = ENDPOINTS
        .iter()
        .copied()
        .filter(|endpoint| {
            state
                .endpoints
                .get(*endpoint)
                .is_some_and(|plan| plan.result.is_none())
        })
        .collect();
    if pending.is_empty() {
        return Ok(());
    }
    fs::create_dir_all(&run.pages).map_err(|error| error.to_string())?;
    let mut index = read_index(&run.pages)?;
    if !run.pages.join(INDEX_FILE).exists() {
        save_index(&run.pages, &index)?;
    }
    let mut http = input.transport.borrow_mut();
    let mut tokens = Tokens::load(run.journal, input, run.zone)?;
    for endpoint in pending {
        let plan = state.endpoints[endpoint].clone();
        let outcome = fetch_endpoint(run, endpoint, &plan, &mut index, &mut tokens, &mut **http)?;
        if let Some(plan) = state.endpoints.get_mut(endpoint) {
            plan.result = Some(outcome);
        }
        save(state)?;
    }
    Ok(())
}

fn fetch_endpoint(
    run: &FetchRun<'_>,
    endpoint: &str,
    plan: &EndpointPlan,
    index: &mut Index,
    tokens: &mut Tokens<'_>,
    http: &mut dyn OuraHttp,
) -> Result<Outcome, Stop> {
    let pages = run.pages.as_path();
    for (chunk, span) in plan.chunks.iter().enumerate() {
        // Where a stopped run left this chunk: whole, or a page to go on from.
        let staged: Vec<IndexEntry> = index
            .pages
            .iter()
            .filter(|entry| entry.endpoint == endpoint && entry.chunk == chunk)
            .cloned()
            .collect();
        let mut next = match staged.last() {
            Some(last) => {
                let path = pages.join(&last.file);
                let body = fs::read_to_string(&path)
                    .map_err(|error| format!("{}: {error}", path.display()))?;
                match page_data(&body) {
                    Some((_, None)) => continue,
                    Some((_, token)) => token,
                    None => return Err(Stop::Failed(format!("{}: not a page", path.display()))),
                }
            }
            None => None,
        };
        let mut n = staged.len();
        let mut restarted = false;
        loop {
            if n >= MOST_PAGES_PER_CHUNK {
                return Ok(Outcome::Failed {
                    whole: chunk,
                    error: "Oura sent more pages than the journal reads for one request".to_owned(),
                });
            }
            let mut query = chunk_query(endpoint, span);
            if let Some(token) = &next {
                query.insert("next_token".to_owned(), token.clone());
            }
            let response = match tokens.get(http, endpoint, &query) {
                Ok(response) => response,
                Err(Fault::Endpoint(error)) => {
                    return Ok(Outcome::Failed {
                        whole: chunk,
                        error,
                    });
                }
                Err(fault) => return Err(fault.into()),
            };
            // A page token Oura no longer takes: this chunk starts again from its
            // first page, so every document and reading in it comes from one
            // fetch of it.
            if next.is_some() && matches!(response.status, 400 | 422) && !restarted {
                restarted = true;
                let (dropped, kept): (Vec<IndexEntry>, Vec<IndexEntry>) =
                    std::mem::take(&mut index.pages)
                        .into_iter()
                        .partition(|entry| entry.endpoint == endpoint && entry.chunk == chunk);
                index.pages = kept;
                save_index(pages, index)?;
                for entry in dropped {
                    let _ = fs::remove_file(pages.join(&entry.file));
                }
                (run.point)("token-discarded")?;
                next = None;
                n = 0;
                continue;
            }
            match response.status {
                200 => {
                    let Some((_, token)) = page_data(&response.body) else {
                        return Ok(Outcome::Failed {
                            whole: chunk,
                            error: failure_words("api_data"),
                        });
                    };
                    // Before the page is kept: a resumed run never asks for it again.
                    tokens.answered();
                    let file = format!("{endpoint}/{chunk}-{n}.json");
                    let path = pages.join(&file);
                    fs::create_dir_all(path.parent().expect("a page has a folder"))
                        .map_err(|error| error.to_string())?;
                    atomic_replace(&path, response.body.as_bytes(), PRIVATE)
                        .map_err(|error| error.to_string())?;
                    (run.point)("page-landed")?;
                    let heartrate = endpoint == HEARTRATE;
                    index.pages.push(IndexEntry {
                        endpoint: endpoint.to_owned(),
                        chunk,
                        n,
                        file,
                        sha256: sha256_hex(response.body.as_bytes()),
                        from: heartrate.then(|| span[0].clone()),
                        to: heartrate.then(|| span[1].clone()),
                    });
                    save_index(pages, index)?;
                    n += 1;
                    next = token;
                    if next.is_none() {
                        break;
                    }
                }
                403 => {
                    let permission = match classify_response(endpoint, &response) {
                        Ok(ResponseClass::Permission) => true,
                        Err(error) if error.stage() == "membership_lost" => {
                            return Err(Stop::Oura(OuraStop::Membership));
                        }
                        Ok(ResponseClass::Page(_)) | Err(_) => false,
                    };
                    return Ok(Outcome::Refused {
                        whole: chunk,
                        why: refusal(endpoint, permission, &response.body),
                    });
                }
                status => {
                    return Ok(Outcome::Failed {
                        whole: chunk,
                        error: format!("Oura answered with error {status}"),
                    });
                }
            }
        }
    }
    let count = staged_count(endpoint, index, pages)?;
    Ok(if count == 0 {
        Outcome::Empty
    } else {
        Outcome::Read { count }
    })
}

/// Oura over the network, as the old sync reaches it, sending a User-Agent.
pub struct LiveOuraTransport {
    agent: ureq::Agent,
}

impl Default for LiveOuraTransport {
    fn default() -> Self {
        let timeout = Duration::from_secs(30);
        let config = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .timeout_connect(Some(timeout))
            .timeout_recv_response(Some(timeout))
            .timeout_recv_body(Some(timeout))
            .timeout_global(Some(Duration::from_secs(90)))
            .user_agent(USER_AGENT)
            .build();
        Self {
            agent: ureq::Agent::new_with_config(config),
        }
    }
}

fn transport_failure(stage: &'static str) -> BodyIngestError {
    BodyIngestError::new(BodyIngestErrorKind::Source, stage)
}

impl OuraHttp for LiveOuraTransport {
    fn get(
        &mut self,
        endpoint: &str,
        query: &BTreeMap<String, String>,
        authorization: &str,
    ) -> Result<HttpResponse, BodyIngestError> {
        let url = format!("{API_BASE}/{endpoint}?{}", encode_form(query));
        let response = self
            .agent
            .get(&url)
            .header("Authorization", authorization)
            .header("Accept", "application/json")
            .call()
            .map_err(|_| transport_failure("http_get"))?;
        LiveOuraHttp::response(response)
    }

    fn post_form(
        &mut self,
        url: &str,
        form: &BTreeMap<String, String>,
    ) -> Result<HttpResponse, BodyIngestError> {
        let response = self
            .agent
            .post(url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .send(encode_form(form))
            .map_err(|_| transport_failure("http_post"))?;
        LiveOuraHttp::token_response(response)
    }
}

/// The documents of `endpoint` a query asks for, as Oura's sandbox answers: date
/// endpoints by Oura's `day` (a tag's `start_day`) from `start_date` up to, not
/// including, `end_date`; heartrate by instant from `start_datetime` up to, not
/// including, `end_datetime`.
pub(crate) fn asked_documents<'d>(
    endpoint: &str,
    query: &BTreeMap<String, String>,
    documents: &'d [Value],
) -> Vec<&'d Value> {
    if endpoint == HEARTRATE {
        let bound = |key: &str| query.get(key).and_then(|text| parse_instant(text));
        let (Some(from), Some(to)) = (bound("start_datetime"), bound("end_datetime")) else {
            return Vec::new();
        };
        documents
            .iter()
            .filter(|document| {
                document
                    .get("timestamp")
                    .and_then(Value::as_str)
                    .and_then(parse_instant)
                    .is_some_and(|at| from <= at && at < to)
            })
            .collect()
    } else {
        let bound = |key: &str| query.get(key).and_then(|text| parse_day(text));
        let (Some(from), Some(to)) = (bound("start_date"), bound("end_date")) else {
            return Vec::new();
        };
        let key = if endpoint == "enhanced_tag" {
            "start_day"
        } else {
            "day"
        };
        documents
            .iter()
            .filter(|document| {
                document
                    .get(key)
                    .and_then(Value::as_str)
                    .and_then(parse_day)
                    .is_some_and(|day| from <= day && day < to)
            })
            .collect()
    }
}

/// A folder of recorded responses, in the staged format, served as Oura would
/// answer each request: every recorded document the query asks for, on one page.
pub struct RecordedOura {
    documents: BTreeMap<String, Vec<Value>>,
}

impl RecordedOura {
    /// Read every page the folder's index names.
    pub fn open(folder: &Path) -> Result<Self, String> {
        let index = read_index(folder)?;
        if index.pages.is_empty() && !folder.join(INDEX_FILE).is_file() {
            return Err(format!("{}: no {INDEX_FILE}", folder.display()));
        }
        let mut documents: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for entry in &index.pages {
            let path = folder.join(&entry.file);
            let body = fs::read_to_string(&path)
                .map_err(|error| format!("{}: {error}", path.display()))?;
            let (data, _) =
                page_data(&body).ok_or_else(|| format!("{}: not a page", path.display()))?;
            documents
                .entry(entry.endpoint.clone())
                .or_default()
                .extend(data);
        }
        Ok(Self { documents })
    }
}

impl OuraHttp for RecordedOura {
    fn get(
        &mut self,
        endpoint: &str,
        query: &BTreeMap<String, String>,
        _authorization: &str,
    ) -> Result<HttpResponse, BodyIngestError> {
        let documents = self.documents.get(endpoint).map_or(&[][..], Vec::as_slice);
        let data: Vec<&Value> = asked_documents(endpoint, query, documents);
        Ok(HttpResponse {
            status: 200,
            body: serde_json::json!({"data": data, "next_token": null}).to_string(),
        })
    }

    fn post_form(
        &mut self,
        _url: &str,
        _form: &BTreeMap<String, String>,
    ) -> Result<HttpResponse, BodyIngestError> {
        Err(transport_failure("http_post"))
    }

    fn backoff(&mut self, _attempt: u32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_request_sends_the_journals_user_agent() {
        let transport = LiveOuraTransport::default();
        match transport.agent.config().user_agent() {
            ureq::config::AutoHeaderValue::Provided(agent) => {
                assert!(agent.starts_with("solstone-journal/"), "{agent}");
            }
            other => panic!("no user agent of its own: {other:?}"),
        }
    }

    #[test]
    fn a_scope_is_read_from_oura_s_words_only_as_a_whole_word() {
        assert_eq!(
            named_scopes("Missing scope: heartrate. Your token needs heartrate."),
            ["heartrate"]
        );
        assert!(named_scopes("daily_sleep is not allowed").is_empty());
        assert_eq!(
            refusal(
                "daily_stress",
                true,
                r#"{"detail": "Missing Scope Permission"}"#
            ),
            Refusal::NotNamed
        );
        assert_eq!(
            refusal("sleep", true, r#"{"detail": "Missing Scope Permission"}"#),
            Refusal::Documented {
                scope: "daily".to_owned()
            }
        );
    }
}
