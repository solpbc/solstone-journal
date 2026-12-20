// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Only these read operations are available to the journal. The personal
//! token could write, so neither the caller nor a redirect chooses the URL.

use super::*;
use std::{
    io::Read,
    time::{Duration, Instant},
};

const PAGE: usize = 500;
const MAX_BODY: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy)]
enum ReadOp<'a> {
    Budget,
    Manual,
    Synced,
    Tags,
    Categories,
    Transactions {
        offset: usize,
        since: Option<&'a str>,
    },
}

impl ReadOp<'_> {
    fn path(self) -> &'static str {
        match self {
            Self::Budget => "me",
            Self::Manual => "manual_accounts",
            Self::Synced => "plaid_accounts",
            Self::Tags => "tags",
            Self::Categories => "categories",
            Self::Transactions { .. } => "transactions",
        }
    }
}

pub(super) struct Reader<'a> {
    agent: ureq::Agent,
    token: &'a str,
    last: Option<Instant>,
}

impl<'a> Reader<'a> {
    pub fn new(token: &'a str) -> Result<Self> {
        if token.is_empty() || token.len() > 4096 || !token.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(Error::Token);
        }
        let config = solstone_core_https::agent_config()
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        Ok(Self {
            agent: ureq::Agent::new_with_config(config),
            token,
            last: None,
        })
    }

    fn get(&mut self, op: ReadOp<'_>) -> Result<Value> {
        if let Some(last) = self.last
            && let Some(wait) = Duration::from_millis(625).checked_sub(last.elapsed())
        {
            std::thread::sleep(wait);
        }
        if !crate::work_continues() {
            return Err(Error::Busy);
        }
        self.last = Some(Instant::now());
        let mut request = self
            .agent
            .get(format!("https://api.lunchmoney.dev/v2/{}", op.path()))
            .header("Authorization", format!("Bearer {}", self.token))
            .header("Accept", "application/json");
        match op {
            ReadOp::Transactions { offset, since } => {
                request = request
                    .query("include_pending", "true")
                    .query("include_group_children", "true")
                    .query("include_split_parents", "true")
                    .query("include_metadata", "true")
                    .query("limit", PAGE.to_string())
                    .query("offset", offset.to_string());
                if let Some(t) = since {
                    request = request.query("updated_since", t);
                }
            }
            ReadOp::Categories => request = request.query("format", "flattened"),
            _ => (),
        }
        let response = request.call().map_err(|_| Error::Unavailable)?;
        match response.status().as_u16() {
            200 => (),
            401 | 403 => return Err(Error::Token),
            429 => return Err(Error::Limited),
            _ => return Err(Error::Unavailable),
        }
        let mut bytes = Vec::new();
        response
            .into_body()
            .into_reader()
            .take(MAX_BODY + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Error::Unavailable)?;
        if bytes.len() as u64 > MAX_BODY {
            return Err(Error::Response);
        }
        serde_json::from_slice(&bytes).map_err(|_| Error::Response)
    }

    pub fn budget(&mut self) -> Result<(i64, String)> {
        let me = self.get(ReadOp::Budget)?;
        Ok((id(&me["account_id"])?, text(&me["budget_name"])?.to_owned()))
    }

    pub fn accounts(&mut self) -> Result<BTreeMap<String, String>> {
        let mut values = BTreeMap::from([("cash".into(), String::new())]);
        for (op, kind) in [(ReadOp::Synced, "synced"), (ReadOp::Manual, "manual")] {
            let data = self.get(op)?;
            for a in array(&data[op.path()])? {
                let label = a["display_name"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| a["name"].as_str())
                    .ok_or(Error::Response)?;
                values.insert(format!("{kind}.{}", id(&a["id"])?), label.to_owned());
            }
        }
        Ok(values)
    }

    fn names(&mut self, op: ReadOp<'_>) -> Result<BTreeMap<i64, String>> {
        let data = self.get(op)?;
        array(&data[op.path()])?
            .iter()
            .map(|v| Ok((id(&v["id"])?, text(&v["name"])?.to_owned())))
            .collect()
    }

    pub fn fetch(
        &mut self,
        selection: &Selection,
        since: Option<&str>,
        check: impl Fn() -> Result<()>,
    ) -> Result<Rows> {
        check()?;
        let categories = self.names(ReadOp::Categories)?;
        check()?;
        let tags = self.names(ReadOp::Tags)?;
        pages(selection, &categories, &tags, |offset| {
            check()?;
            self.get(ReadOp::Transactions { offset, since })
        })
    }
}

fn id(v: &Value) -> Result<i64> {
    v.as_i64().filter(|v| *v > 0).ok_or(Error::Response)
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or(Error::Response)
}
fn array(v: &Value) -> Result<&[Value]> {
    v.as_array().map(Vec::as_slice).ok_or(Error::Response)
}

fn account(v: &Value) -> Result<Option<String>> {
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
    let parsed = date
        .parse::<jiff::civil::Date>()
        .map_err(|_| Error::Response)?;
    if parsed.to_string() != date || date.len() != 10 {
        return Err(Error::Response);
    }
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

fn pages(
    selection: &Selection,
    categories: &BTreeMap<i64, String>,
    tags: &BTreeMap<i64, String>,
    mut fetch: impl FnMut(usize) -> Result<Value>,
) -> Result<Rows> {
    let mut rows = Rows::new();
    let mut offset = 0usize;
    let mut seen = BTreeSet::new();
    loop {
        let page = fetch(offset)?;
        let items = array(&page["transactions"])?;
        let more = page["has_more"].as_bool().ok_or(Error::Response)?;
        if items.len() > PAGE || (more && items.is_empty()) {
            return Err(Error::Response);
        }
        let before = seen.len();
        for item in items {
            let n = id(&item["id"])?;
            seen.insert(n);
            if !account(item)?.is_some_and(|a| selection.contains(&a)) {
                continue;
            }
            let next = project(item, categories, tags)?;
            if rows.get(&n).is_none_or(|old| old.stamp <= next.stamp) {
                rows.insert(n, next);
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    fn item(n: i64) -> Value {
        json!({"id":n,"is_group_parent":false,"date":"2026-12-15","updated_at":"2026-12-16T01:02:03Z",
            "payee":"Cafe","amount":"4.7500","currency":"usd","is_pending":true,"manual_account_id":null,"plaid_account_id":null})
    }
    #[test]
    fn failed_page_retries_from_start_with_sparse_and_out_of_order_records() {
        let selection = Selection::from(["cash".into()]);
        let names = BTreeMap::new();
        let mut newer = item(1);
        newer["updated_at"] = json!("2026-12-17T04:05:06Z");
        newer["payee"] = json!("Bakery");
        let mut historic = item(3);
        historic["date"] = json!("2013-04-16");
        let first = json!({"has_more":true,"transactions":[newer]});
        let second = json!({"has_more":false,"transactions":[item(1),item(2),historic]});
        let run = |fail| {
            pages(&selection, &names, &names, |offset| match offset {
                0 => Ok(first.clone()),
                1 if fail => Err(Error::Limited),
                1 => Ok(second.clone()),
                _ => panic!("unexpected offset"),
            })
        };
        assert!(matches!(run(true), Err(Error::Limited)));
        let got = run(false).unwrap();
        assert_eq!(got.len(), 3);
        assert_eq!(got[&1].data["payee"], "Bakery");
        assert_eq!(got[&1].bucket, got[&2].bucket);
        assert_eq!(got[&3].bucket.0, "20130416");
        assert!(matches!(
            pages(&selection, &names, &names, |_| Ok(first.clone())),
            Err(Error::Response)
        ));
    }

    #[test]
    fn selected_rows_across_pages_keep_their_clocks_and_only_their_own_evidence() {
        let mut parent = item(2);
        parent["is_group_parent"] = json!(true);
        let mut child = item(3);
        child["plaid_account_id"] = json!(7);
        child["group_parent_id"] = json!(2);
        child["plaid_metadata"] = json!({"authorized_datetime":"2026-12-15T09:49:03-07:00","location":{"lat":3,"lon":4,"address":"excluded"}});
        child["children"] = json!([{"notes":"excluded"}]);
        let mut sibling = item(4);
        sibling["manual_account_id"] = json!(7);
        let mut split = item(5);
        split["split_parent_id"] = json!(1);
        let pages = [
            json!({"has_more":true,"transactions":[item(1),parent,child,sibling]}),
            json!({"has_more":false,"transactions":[split]}),
        ];
        let got = super::pages(
            &Selection::from(["cash".into(), "synced.7".into()]),
            &BTreeMap::new(),
            &BTreeMap::new(),
            |offset| Ok(pages[usize::from(offset == 4)].clone()),
        )
        .unwrap();
        assert_eq!(got.keys().copied().collect::<Vec<_>>(), vec![1, 3, 5]);
        assert_eq!(got[&1].bucket.1, "120000_300");
        assert!(got[&1].data["time"].is_null());
        assert_eq!(got[&3].bucket.1, "094500_300");
        assert_eq!(got[&3].data["time"], "09:49:03");
        assert_eq!(got[&3].data["amount"], "4.7500");
        assert_eq!(got[&3].data["location"], json!({"lat":3.0,"lon":4.0}));
        assert!(!got[&3].data.to_string().contains("excluded"));
        assert!(account(&json!({"is_group_parent":false})).is_err());
    }
}
