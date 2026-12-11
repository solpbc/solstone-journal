// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_oauth::atproto_client::{ResolvedIdentity, is_atproto_did, xrpc_url};
use solstone_core_oauth::ssrf::{HttpRequest, OAuthHttpClient};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Post,
    Article,
    Like,
    Repost,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Post, Self::Article, Self::Like, Self::Repost];

    pub const fn word(self) -> &'static str {
        match self {
            Self::Post => "post",
            Self::Article => "article",
            Self::Like => "like",
            Self::Repost => "repost",
        }
    }
    pub const fn collection(self) -> &'static str {
        match self {
            Self::Post => "app.bsky.feed.post",
            Self::Article => "site.standard.document",
            Self::Like => "app.bsky.feed.like",
            Self::Repost => "app.bsky.feed.repost",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ReadError {
    Unavailable,
    Throttled { retry_after_seconds: Option<u64> },
    InvalidResponse,
}

#[derive(Debug, Deserialize)]
pub struct Page {
    pub records: Vec<Value>,
    pub cursor: Option<String>,
}

pub struct Repository<'a> {
    pub http: &'a dyn OAuthHttpClient,
    pub identity: &'a ResolvedIdentity,
}

impl Repository<'_> {
    fn get<T: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        query: &[(&str, &str)],
    ) -> Result<T, ReadError> {
        let url = xrpc_url(&self.identity.pds, method, query);
        // Request only a bounded page. AT records can approach one MiB each.
        let req = HttpRequest::get(url).with_max_body_bytes(10 * 1024 * 1024);
        let response = self.http.send(&req).map_err(|_| ReadError::Unavailable)?;
        match response.status {
            200 => serde_json::from_slice(&response.body).map_err(|_| ReadError::InvalidResponse),
            429 => Err(ReadError::Throttled {
                retry_after_seconds: response.header("Retry-After").and_then(|s| s.parse().ok()),
            }),
            _ => Err(ReadError::Unavailable),
        }
    }

    pub fn head(&self) -> Result<String, ReadError> {
        #[derive(Deserialize)]
        struct Head {
            cid: String,
        }
        let result: Head = self.get(
            "com.atproto.sync.getLatestCommit",
            &[("did", &self.identity.did)],
        )?;
        if result.cid.is_empty() {
            return Err(ReadError::InvalidResponse);
        }
        Ok(result.cid)
    }

    pub fn collections(&self) -> Result<BTreeSet<String>, ReadError> {
        #[derive(Deserialize)]
        struct Description {
            did: String,
            collections: BTreeSet<String>,
        }
        let response: Description = self.get(
            "com.atproto.repo.describeRepo",
            &[("repo", &self.identity.did)],
        )?;
        if response.did != self.identity.did {
            return Err(ReadError::InvalidResponse);
        }
        Ok(response.collections)
    }

    /// Resolve a document's publication record. The journal never follows an
    /// article URL to scrape a web page.
    pub fn publication(&self, uri: &str) -> Option<(String, Option<String>)> {
        let (did, rest) = uri.strip_prefix("at://")?.split_once('/')?;
        let key = rest.strip_prefix("site.standard.publication/")?;
        if !is_atproto_did(did) || !valid_key(key) {
            return None;
        }
        let publisher;
        let repo = if did == self.identity.did {
            Repository {
                http: self.http,
                identity: self.identity,
            }
        } else {
            use solstone_core_oauth::atproto_client::{
                DEFAULT_PLC_DIRECTORY, SystemHandleDns, resolve_identity,
            };
            publisher =
                resolve_identity(self.http, &SystemHandleDns, did, DEFAULT_PLC_DIRECTORY).ok()?;
            Repository {
                http: self.http,
                identity: &publisher,
            }
        };
        let row: Value = repo
            .get(
                "com.atproto.repo.getRecord",
                &[
                    ("repo", did),
                    ("collection", "site.standard.publication"),
                    ("rkey", key),
                ],
            )
            .ok()?;
        let value = &row["value"];
        if row["uri"] != uri || value["$type"] != "site.standard.publication" {
            return None;
        }
        let url = value["url"].as_str()?;
        solstone_core_oauth::ssrf::validate_https_url(url).ok()?;
        Some((url.to_owned(), value["name"].as_str().map(str::to_owned)))
    }

    pub fn list(&self, kind: Kind, cursor: Option<&str>) -> Result<Page, ReadError> {
        let mut query = vec![
            ("repo", self.identity.did.as_str()),
            ("collection", kind.collection()),
            ("limit", "8"),
        ];
        if let Some(cursor) = cursor {
            query.push(("cursor", cursor));
        }
        let page: Page = self.get("com.atproto.repo.listRecords", &query)?;
        if page
            .cursor
            .as_deref()
            .is_some_and(|next| next.is_empty() || Some(next) == cursor)
        {
            return Err(ReadError::InvalidResponse);
        }
        Ok(page)
    }
}

/// One surviving record. Preserve the source representation for reader fidelity,
/// including ordered embeds, UTF-8 facet offsets, language, bylines and strong refs.
/// The account is always the publisher/actor. A contributor is attributed separately.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub uri: String,
    pub cid: String,
    pub did: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle: Option<String>,
    pub kind: Kind,
    pub time: String,
    pub value: Value,
}

impl Record {
    pub fn read(did: &str, kind: Kind, row: Value) -> Result<Self, ReadError> {
        let mut row = row;
        let invalid = ReadError::InvalidResponse;
        let uri = row["uri"].as_str().ok_or(ReadError::InvalidResponse)?;
        let prefix = format!("at://{did}/{}/", kind.collection());
        let key = uri
            .strip_prefix(&prefix)
            .ok_or(ReadError::InvalidResponse)?;
        if !is_atproto_did(did)
            || !valid_key(key)
            || row["value"]["$type"].as_str() != Some(kind.collection())
        {
            return Err(invalid);
        }
        let uri = uri.to_owned();
        let cid = row["cid"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or(ReadError::InvalidResponse)?
            .to_owned();
        let value = row["value"].take();
        let date_field = if kind == Kind::Article {
            "publishedAt"
        } else {
            "createdAt"
        };
        let time = value[date_field]
            .as_str()
            .ok_or(ReadError::InvalidResponse)?
            .to_owned();
        solstone_core_time::parse_rfc3339(&time).map_err(|_| ReadError::InvalidResponse)?;
        match kind {
            Kind::Post if !value["text"].is_string() => return Err(invalid),
            Kind::Article if !value["title"].is_string() => return Err(invalid),
            Kind::Repost | Kind::Like
                if !value["subject"]["uri"].is_string() || !value["subject"]["cid"].is_string() =>
            {
                return Err(invalid);
            }
            _ => {}
        }
        Ok(Self {
            did: did.to_owned(),
            handle: None,
            uri,
            cid,
            kind,
            time,
            value,
        })
    }

    pub(super) fn article_body(&self) -> Option<&str> {
        let value = &self.value;
        if let Some(body) = value["textContent"]
            .as_str()
            .filter(|text| !text.trim().is_empty())
        {
            return Some(body);
        }
        let content = &value["content"];
        let text = &content["text"];
        if content["$type"] == "at.markpub.markdown" && text["$type"] == "at.markpub.text" {
            return text["markdown"]
                .as_str()
                .filter(|body| !body.trim().is_empty());
        }
        None
    }

    /// Text used in journal search and historical processing. Target posts
    /// aren't copied into reactions. A local preview is resolved at read time.
    pub fn passage(&self) -> String {
        let record = &self.value;
        let kind = match self.kind {
            Kind::Post if record["reply"].is_object() => "reply",
            Kind::Post => "post",
            Kind::Article => "article",
            Kind::Like => "like",
            Kind::Repost => "repost",
        };
        let mut lines = vec![
            format!("{kind} · {} · {}", self.did, self.time),
            self.uri.clone(),
        ];
        if let Some(handle) = &self.handle {
            lines.push(format!("@{handle}"));
        }
        match self.kind {
            Kind::Post => {
                if let Some(text) = record["text"].as_str() {
                    lines.push(text.to_owned());
                }
                for facet in record["facets"].as_array().into_iter().flatten() {
                    for feature in facet["features"].as_array().into_iter().flatten() {
                        for field in ["uri", "did", "tag"] {
                            if let Some(value) = feature[field].as_str() {
                                lines.push(value.to_owned());
                            }
                        }
                    }
                }
                for role in ["parent", "root"] {
                    append_reference(role, &record["reply"][role], &mut lines);
                }
                append_embed(&record["embed"], &mut lines);
            }
            Kind::Article => {
                lines.push(format!("publishing account: {}", self.did));
                for field in ["title", "description"] {
                    if let Some(text) = record[field].as_str() {
                        lines.push(text.to_owned());
                    }
                }
                if let Some(body) = self.article_body() {
                    lines.push(body.to_owned());
                }
                for contributor in record["contributors"].as_array().into_iter().flatten() {
                    let did = contributor["did"].as_str().unwrap_or_default();
                    let name = contributor["displayName"].as_str().unwrap_or(did);
                    let role = contributor["role"].as_str().unwrap_or("contributor");
                    lines.push(format!("{role}: {name} ({did})"));
                }
            }
            Kind::Repost | Kind::Like => {
                let subject = &record["subject"];
                lines.push(format!("acting account: {}", self.did));
                append_reference("subject", subject, &mut lines);
            }
        }
        lines.join("\n\n")
    }
}

pub(super) fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 512
        && key != "."
        && key != ".."
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_~:".contains(&b))
}

fn append_reference(role: &str, reference: &Value, lines: &mut Vec<String>) {
    if let Some(uri) = reference["uri"].as_str() {
        lines.push(match reference["cid"].as_str() {
            Some(cid) => format!("{role}: {uri} ({cid})"),
            None => format!("{role}: {uri}"),
        });
    }
}

fn append_embed(embed: &Value, lines: &mut Vec<String>) {
    let media = if embed.get("media").is_some() {
        &embed["media"]
    } else {
        embed
    };
    if let Some(reference) = embed.get("record") {
        append_reference("quote", reference.get("record").unwrap_or(reference), lines);
    }
    for image in media["images"].as_array().into_iter().flatten() {
        if let Some(alt) = image["alt"].as_str().filter(|s| !s.is_empty()) {
            lines.push(alt.to_owned());
        }
    }
    for value in [
        &media["alt"],
        &media["external"]["title"],
        &media["external"]["description"],
        &media["external"]["uri"],
    ] {
        if let Some(text) = value.as_str().filter(|s| !s.is_empty()) {
            lines.push(text.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ACCOUNT: &str = "did:plc:publisher";
    fn row(kind: Kind, mut value: Value) -> Value {
        value["$type"] = json!(kind.collection());
        json!({"uri":format!("at://{ACCOUNT}/{}/same",kind.collection()), "cid":"bafysample", "value":value})
    }

    #[test]
    fn colliding_keys_keep_account_and_collection_boundaries() {
        let post = row(
            Kind::Post,
            json!({"text":"a\nb","createdAt":"2026-05-01T23:58:00-07:00"}),
        );
        let article = row(
            Kind::Article,
            json!({"title":"May","publishedAt":"2026-05-02T06:58:00Z","contributors":[{"did":"did:plc:editor","role":"editor","displayName":"Lee"}]}),
        );
        assert!(Record::read("did:plc:another", Kind::Post, post.clone()).is_err());
        assert!(Record::read(ACCOUNT, Kind::Post, article.clone()).is_err());
        let post = Record::read(ACCOUNT, Kind::Post, post).unwrap();
        let article = Record::read(ACCOUNT, Kind::Article, article).unwrap();
        assert_ne!(post.uri, article.uri);
        assert_eq!(post.time, "2026-05-01T23:58:00-07:00");
        assert!(post.passage().contains("a\nb"));
        assert!(article.passage().contains("editor: Lee (did:plc:editor)"));
        assert!(article.value.get("textContent").is_none());
    }

    #[test]
    fn article_body_prefers_supplied_plaintext_and_recognizes_inline_markpub() {
        let inline = json!({"$type":"at.markpub.markdown","text":{"$type":"at.markpub.text","markdown":"# Supplied body"}});
        for (plain, content, expected) in [
            ("Plain body", inline.clone(), Some("Plain body")),
            ("   ", inline, Some("# Supplied body")),
            (
                "",
                json!({"$type":"other.format","text":{"markdown":"invented body"}}),
                None,
            ),
        ] {
            let article = row(
                Kind::Article,
                json!({"title":"Article","textContent":plain,"content":content,"publishedAt":"2026-05-02T06:58:00Z"}),
            );
            let record = Record::read(ACCOUNT, Kind::Article, article).unwrap();
            assert_eq!(record.article_body(), expected);
            if let Some(body) = expected {
                assert!(record.passage().contains(body));
            } else {
                assert!(!record.passage().contains("invented body"));
            }
        }
    }

    #[test]
    fn reactions_keep_the_version_without_importing_target_prose() {
        let action = row(
            Kind::Like,
            json!({"createdAt":"2026-05-02T06:58:00Z","subject":{"uri":"at://did:plc:other/app.bsky.feed.post/t","cid":"bafyold"},"text":"unattributed target prose"}),
        );
        let record = Record::read(ACCOUNT, Kind::Like, action).unwrap();
        assert!(record.passage().contains("bafyold"));
        assert!(!record.passage().contains("unattributed target prose"));
    }
}
