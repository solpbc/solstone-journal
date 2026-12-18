// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The tile vocabulary shares local readers with the endpoint. Nothing here
//! invokes tools, reads a connection grant or writes an agent audit entry.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_indexer_query::{AdmittedCategory, ConnectionScope};
use solstone_core_tiles::envelope::{
    Coverage, EnvelopeError as Error, EnvelopeErrorCode as Code, PageResult,
    TileOpContext as Context, TileOpHandler,
};
use solstone_core_tiles::{DEFAULT_PAGE_BYTES, TileRecordTarget as Target};

use crate::{dispatch, permissions::ConnectionReadSnapshot as Policy};
mod directory;
mod indexed;
mod timeline;

pub struct Journal;
pub const OPS: &[&str] = &[
    "journal.v1.facets",
    "journal.v1.speakers",
    "journal.v1.bodyDays",
    "journal.v1.places",
    "journal.v1.photos",
    "journal.v1.entities",
    "journal.v1.entity",
    "journal.v1.media",
    "journal.v1.activities",
    "journal.v1.activityRollup",
    "journal.v1.coPresence",
    "journal.v1.search",
    "journal.v1.transcriptLines",
    #[cfg(feature = "glow-dev")]
    "journal.v1.glows",
];

type Read<T> = Result<T, Error>;
fn error(code: Code) -> Error {
    Error::new(code, code.as_wire())
}
fn invalid() -> Error {
    error(Code::Invalid)
}
fn missing() -> Error {
    error(Code::NotAvailable)
}
fn failed<T>(_: T) -> Error {
    error(Code::TemporaryFailure)
}
fn policy() -> Policy {
    use AdmittedCategory::*;
    Policy {
        categories: [
            Transcripts,
            Messages,
            Entities,
            Facets,
            Body,
            Notes,
            Documents,
            Calendar,
            Places,
            Photos,
            ProfilePics,
            Screenshots,
        ]
        .into_iter()
        .collect(),
        scope: ConnectionScope::WholeJournal,
        generation: 1,
        places_precision: Some(solstone_core_format::content::kinds::PlacesPrecision::Full),
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct Query {
    op: String,
    from: String,
    to: String,
    facet: Option<String>,
    q: Option<String>,
    entity: Option<String>,
    group_by: Option<String>,
}
impl Query {
    fn parse(ctx: &Context<'_>, op: &str, p: &Map<String, Value>) -> Read<Self> {
        let range = !matches!(op, "facets" | "entities" | "entity");
        for (k, v) in p {
            let allowed = match k.as_str() {
                "limit" => {
                    if !matches!(v.as_u64(), Some(1..=100)) {
                        return Err(invalid());
                    }
                    continue;
                }
                "cursor" => true,
                "from" | "to" => range,
                "facet" => matches!(
                    op,
                    "entities"
                        | "activities"
                        | "activityRollup"
                        | "coPresence"
                        | "search"
                        | "photos"
                        | "speakers"
                        | "transcriptLines"
                ),
                "q" => matches!(op, "search" | "photos" | "entities"),
                "entity" => matches!(op, "photos" | "activities" | "activityRollup"),
                "ref" => op == "entity",
                "group_by" => op == "activityRollup",
                _ => false,
            };
            if !allowed
                || v.as_str().is_none_or(|s| {
                    s.trim().is_empty()
                        || s.len()
                            > if matches!(k.as_str(), "cursor" | "ref") {
                                8192
                            } else {
                                256
                            }
                })
            {
                return Err(invalid());
            }
        }
        let get = |k: &str| p.get(k).and_then(Value::as_str).map(str::to_owned);
        let mut query = Self {
            op: op.to_string(),
            facet: get("facet"),
            q: get("q"),
            entity: get("entity"),
            group_by: get("group_by"),
            ..Self::default()
        };
        if range {
            let date = |k: &str| -> Read<jiff::civil::Date> {
                let raw = get(k).ok_or_else(invalid)?;
                let d = raw.parse::<jiff::civil::Date>().map_err(|_| invalid())?;
                if raw != d.to_string() || d.year() < 1 {
                    return Err(invalid());
                }
                Ok(d)
            };
            let (a, b) = (date("from")?, date("to")?);
            let today = ctx
                .now
                .to_zoned_datetime(solstone_core_journal_config::owner_zone(ctx.journal_root))
                .date();
            if a > b || b > today || a.until(b).map_err(|_| invalid())?.get_days() > 365 {
                return Err(invalid());
            }
            query.from = solstone_core_time::day_key(a);
            query.to = solstone_core_time::day_key(b);
        }
        if op == "search" && query.q.is_none()
            || op == "activityRollup"
                && !matches!(
                    query.group_by.as_deref(),
                    Some("month" | "day" | "hour" | "facet" | "activity" | "person")
                )
        {
            return Err(invalid());
        }
        if op == "entity" {
            let ticket = reference(ctx, get("ref").as_deref().ok_or_else(invalid)?)?;
            if ticket.query.op != "entities" {
                return Err(missing());
            }
            query.facet = ticket.query.facet.clone();
            query.entity = Some(
                resolve(ctx, &ticket)?.fields["id"]
                    .as_str()
                    .ok_or_else(missing)?
                    .to_owned(),
            );
        }
        Ok(query)
    }
    fn days(&self) -> Read<Vec<String>> {
        let mut d = solstone_core_time::parse_day(&self.from).ok_or_else(invalid)?;
        let mut days = vec![self.from.clone()];
        while days.last() != Some(&self.to) {
            d = d.tomorrow().map_err(failed)?;
            days.push(solstone_core_time::day_key(d));
        }
        Ok(days)
    }
    fn matches(&self, facet: &str) -> bool {
        self.facet.as_deref().is_none_or(|f| f == facet)
    }
}
fn iso(day: &str) -> Read<String> {
    Ok(solstone_core_time::parse_day(day)
        .ok_or_else(missing)?
        .to_string())
}
fn compact(mut value: Value) -> Value {
    if let Some(map) = value.as_object_mut() {
        map.retain(|_, v| !v.is_null())
    }
    value
}

#[derive(Serialize, Default)]
struct Row {
    fields: Value,
    target: Option<Target>,
    source: Option<Source>,
    proof: Option<[u8; 32]>,
}
#[derive(Serialize)]
enum Source {
    Photo(
        String,
        Option<solstone_core_journal_io::media::FileReadVersion>,
    ),
    Person(Option<(String, String, [u8; 32])>),
    Screen {
        day: String,
        stream: String,
        segment: String,
        offset: u32,
        display: String,
        version: solstone_core_journal_io::media::FileReadVersion,
    },
}
impl Row {
    fn new(fields: Value) -> Self {
        Self {
            fields: compact(fields),
            ..Self::default()
        }
    }
    fn open(mut self, target: Target) -> Self {
        self.target = Some(target);
        self
    }
    fn day(self, day: &str) -> Self {
        self.open(Target::Day {
            day: day.to_owned(),
        })
    }
    fn source(mut self, source: Source) -> Self {
        self.source = Some(source);
        self
    }
}
#[derive(Default, Serialize)]
struct Batch {
    rows: Vec<Row>,
    partial: bool,
    detail: Option<Value>,
}
impl Batch {
    fn push(&mut self, row: Row) {
        if self.rows.len() >= 10_000 {
            self.partial = true
        } else {
            self.rows.push(row)
        }
    }
}
fn check(ctx: &Context<'_>) -> Read<()> {
    if (ctx.cancelled)() {
        Err(error(Code::TemporaryFailure))
    } else {
        Ok(())
    }
}
fn collect(ctx: &Context<'_>, q: &Query) -> Read<Batch> {
    check(ctx)?;
    let policy = policy();
    match q.op.as_str() {
        #[cfg(feature = "glow-dev")]
        "glows" => timeline::glows(ctx, q, policy),
        "speakers" | "bodyDays" | "places" | "transcriptLines" => timeline::read(ctx, q, &policy),
        "facets" | "entities" | "entity" | "activities" | "activityRollup" | "coPresence" => {
            directory::read(ctx, q, &policy)
        }
        "search" | "photos" => indexed::read(ctx, q, &policy),
        _ => Err(invalid()),
    }
}
fn digest(v: &impl Serialize) -> Read<[u8; 32]> {
    Ok(Sha256::digest(serde_json::to_vec(v).map_err(failed)?).into())
}
#[derive(Serialize, Deserialize)]
struct Ticket {
    query: Query,
    hash: [u8; 32],
}
fn reference(ctx: &Context<'_>, token: &str) -> Read<Ticket> {
    ctx.codec
        .open_reference(ctx.session, token)
        .ok_or_else(missing)
}
fn resolve(ctx: &Context<'_>, t: &Ticket) -> Read<Row> {
    for row in collect(ctx, &t.query)?.rows {
        check(ctx)?;
        if digest(&row)? == t.hash {
            return Ok(row);
        }
    }
    Err(missing())
}

impl TileOpHandler for Journal {
    fn ops(&self) -> &[&'static str] {
        OPS
    }
    fn record(&self, ctx: &Context<'_>, token: &str) -> Option<Target> {
        let ticket = ctx.codec.open_proof(ctx.session, token)?;
        resolve(ctx, &ticket).ok()?.target
    }
    fn handle(&self, ctx: &Context<'_>, op: &str, params: &Map<String, Value>) -> Read<Value> {
        let op = op.strip_prefix("journal.v1.").ok_or_else(invalid)?;
        if op == "media" {
            return indexed::media(ctx, params);
        }
        let query = Query::parse(ctx, op, params)?;
        let data = collect(ctx, &query)?;
        let revision = digest(&data)?;
        let result = page(ctx, &query, &data, revision, params)?;
        // Never release a derived fact if its inputs ceased to be visible.
        if revision != digest(&collect(ctx, &query)?)? {
            return Err(missing());
        }
        Ok(result)
    }
}

fn project(ctx: &Context<'_>, query: &Query, row: &Row) -> Read<Value> {
    let ticket = Ticket {
        query: query.clone(),
        hash: digest(row)?,
    };
    let mut item = row.fields.clone();
    if row.target.is_some() {
        let key = if query.op == "speakers" {
            "latest_open_handle"
        } else {
            "open_handle"
        };
        item[key] = json!(ctx.codec.seal_proof(ctx.session, &ticket).map_err(failed)?);
    }
    if matches!(
        query.op.as_str(),
        "photos" | "entities" | "activities" | "search"
    ) || row.source.is_some()
    {
        let key = if query.op == "transcriptLines" {
            "screen_ref"
        } else {
            "ref"
        };
        item[key] = json!(
            ctx.codec
                .seal_reference(ctx.session, &ticket)
                .map_err(failed)?
        );
    }
    Ok(item)
}

// Reserve the fixed envelope plus a maximally escaped 128-byte id.
const BUDGET: usize = DEFAULT_PAGE_BYTES - 1024;
fn size(v: &Value) -> Read<usize> {
    Ok(serde_json::to_vec(v).map_err(failed)?.len())
}
fn shorten(item: &mut Value) -> bool {
    if let Some(rows) = item.as_array_mut() {
        if rows.is_empty() {
            return false;
        }
        rows.truncate(rows.len() / 2);
        return true;
    }
    let Some(map) = item.as_object_mut() else {
        return false;
    };
    let candidate = map
        .iter_mut()
        .filter(|(k, _)| {
            matches!(
                k.as_str(),
                "text"
                    | "title"
                    | "description"
                    | "snippet"
                    | "name"
                    | "participants"
                    | "movement"
                    | "readings"
                    | "nights"
                    | "facets"
                    | "speaker"
                    | "speaker_candidate"
                    | "area"
            )
        })
        .max_by_key(|(_, v)| {
            v.as_str()
                .map_or_else(|| v.as_array().map_or(0, Vec::len), str::len)
        });
    match candidate {
        Some((_, Value::String(s))) if !s.is_empty() => {
            s.truncate(s.floor_char_boundary(s.len() / 2))
        }
        Some((k, Value::Array(a))) if !a.is_empty() => {
            let length = a.len() / 2;
            a.truncate(length);
            if k == "participants"
                && let Some(ids) = item["participant_ids"].as_array_mut()
            {
                ids.truncate(length);
            }
        }
        _ => return false,
    }
    item["truncated"] = json!(true);
    true
}
fn page(
    ctx: &Context<'_>,
    q: &Query,
    b: &Batch,
    revision: [u8; 32],
    params: &Map<String, Value>,
) -> Read<Value> {
    let s = ctx.session;
    let hash = digest(q)?;
    let expired = || error(Code::ExpiredContinuation);
    let start = if let Some(token) = params.get("cursor").and_then(Value::as_str) {
        let (rev, at): ([u8; 32], usize) = ctx
            .codec
            .open_cursor(&s.tile_id, &s.session_id, &s.manifest_cid, &hash, token)
            .ok_or_else(expired)?;
        if rev != revision || at >= b.rows.len() {
            return Err(expired());
        }
        at
    } else {
        0
    };
    let limit = params.get("limit").and_then(Value::as_u64).unwrap_or(50) as usize;
    let mut items = vec![];
    let mut bytes = 0;
    let mut coverage = if b.partial {
        Coverage::Partial
    } else if b.rows.is_empty() {
        Coverage::NoData
    } else {
        Coverage::Exact
    };
    let mut detail = b.detail.clone();
    if q.op == "entity" {
        let d = detail.as_mut().ok_or_else(missing)?;
        let token = params["ref"].as_str().ok_or_else(invalid)?;
        let ticket = reference(ctx, token)?;
        d["open_handle"] = json!(ctx.codec.seal_proof(ctx.session, &ticket).map_err(failed)?);
        d["ref"] = json!(token);
    }
    let mut budget = BUDGET - 1024;
    if let Some(d) = detail.as_mut() {
        while size(d)? > 8192 {
            if !shorten(d) {
                return Err(error(Code::Quota));
            }
            coverage = Coverage::Partial;
        }
        budget -= size(d)?;
    }
    for row in b.rows.iter().skip(start).take(limit) {
        let mut item = project(ctx, q, row)?;
        if !items.is_empty() && bytes + size(&item)? + 1 > budget {
            break;
        }
        while size(&item)? + 1 > budget {
            if !shorten(&mut item) {
                return Err(error(Code::Quota));
            }
            coverage = Coverage::Partial;
        }
        bytes += size(&item)? + 1;
        items.push(item);
    }
    let end = start + items.len();
    let more = end < b.rows.len();
    let cursor = if more {
        Some(
            ctx.codec
                .seal_cursor(
                    &s.tile_id,
                    &s.session_id,
                    &s.manifest_cid,
                    &hash,
                    &(revision, end),
                )
                .map_err(failed)?,
        )
    } else {
        None
    };
    let mut result = json!(PageResult {
        returned: items.len(),
        items,
        has_more: more,
        next_cursor: cursor,
        coverage
    });
    match q.op.as_str() {
        "entity" => {
            let mut d = detail.ok_or_else(missing)?;
            d["notes_page"] = result;
            result = d;
        }
        "activityRollup" => {
            result["groups"] = result["items"].take();
            result.as_object_mut().unwrap().remove("items");
            result["total"] = detail.unwrap_or_default();
        }
        "coPresence" => {
            result["edges"] = result["items"].take();
            result.as_object_mut().unwrap().remove("items");
            result["people"] = detail.unwrap_or_else(|| json!([]));
        }
        "places" => result["places"] = detail.unwrap_or_else(|| json!([])),
        _ => {}
    }
    if size(&result)? > BUDGET {
        return Err(error(Code::Quota));
    }
    Ok(result)
}

#[cfg(all(test, feature = "full-tests"))]
mod contract_tests;
