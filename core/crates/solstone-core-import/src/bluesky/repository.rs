// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_oauth::atproto_client::{ResolvedIdentity, is_atproto_did, xrpc_url};
use solstone_core_oauth::ssrf::{HttpRequest, OAuthHttpClient};
use std::collections::BTreeSet;

pub const STANDARD_DOCUMENT_COLLECTION: &str = "site.standard.document";
pub const WHITEWIND_ENTRY_COLLECTION: &str = "com.whtwnd.blog.entry";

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
    pub const fn collections(self) -> &'static [&'static str] {
        match self {
            Self::Post => &["app.bsky.feed.post"],
            Self::Article => &[STANDARD_DOCUMENT_COLLECTION, WHITEWIND_ENTRY_COLLECTION],
            Self::Like => &["app.bsky.feed.like"],
            Self::Repost => &["app.bsky.feed.repost"],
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

    pub fn list(&self, collection: &str, cursor: Option<&str>) -> Result<Page, ReadError> {
        let mut query = vec![
            ("repo", self.identity.did.as_str()),
            ("collection", collection),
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
    pub fn collection(&self) -> &str {
        self.value["$type"]
            .as_str()
            .filter(|collection| !collection.is_empty())
            .or_else(|| {
                self.uri
                    .strip_prefix("at://")
                    .and_then(|rest| rest.split('/').nth(1))
                    .filter(|collection| !collection.is_empty())
            })
            .unwrap_or_else(|| self.kind.collections()[0])
    }

    pub fn read(
        did: &str,
        kind: Kind,
        collection: &str,
        row: Value,
    ) -> Result<Option<Self>, ReadError> {
        let mut row = row;
        let invalid = ReadError::InvalidResponse;
        if !kind.collections().contains(&collection) {
            return Err(invalid);
        }
        let uri = row["uri"].as_str().ok_or(ReadError::InvalidResponse)?;
        let prefix = format!("at://{did}/{collection}/");
        let key = uri
            .strip_prefix(&prefix)
            .ok_or(ReadError::InvalidResponse)?;
        if !is_atproto_did(did)
            || !valid_key(key)
            || row["value"]["$type"].as_str() != Some(collection)
        {
            return Err(invalid);
        }
        let key = key.to_owned();
        let uri = uri.to_owned();
        let cid = row["cid"]
            .as_str()
            .filter(|s| !s.is_empty())
            .ok_or(ReadError::InvalidResponse)?
            .to_owned();
        let value = row["value"].take();
        if collection == WHITEWIND_ENTRY_COLLECTION {
            let visibility = match value.get("visibility") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) => Some(s.as_str()),
                Some(_) => return Err(invalid),
            };
            let is_draft = match value.get("isDraft") {
                None | Some(Value::Null) => false,
                Some(Value::Bool(b)) => *b,
                Some(_) => return Err(invalid),
            };
            if is_draft || visibility.is_some_and(|v| v != "public") {
                return Ok(None);
            }
            if !value["content"].is_string() {
                return Err(invalid);
            }
            for optional_text in ["title", "subtitle"] {
                if !matches!(
                    value.get(optional_text),
                    None | Some(Value::Null | Value::String(_))
                ) {
                    return Err(invalid);
                }
            }
            let created_at = match value.get("createdAt") {
                None | Some(Value::Null) => None,
                Some(Value::String(s)) => Some(s.as_str()),
                Some(_) => return Err(invalid),
            };
            let time = match created_at.filter(|s| !s.trim().is_empty()) {
                Some(raw) => {
                    solstone_core_time::parse_rfc3339(raw)
                        .map_err(|_| ReadError::InvalidResponse)?;
                    raw.to_owned()
                }
                None => tid_timestamp(&key).ok_or(invalid)?,
            };
            return Ok(Some(Self {
                did: did.to_owned(),
                handle: None,
                uri,
                cid,
                kind,
                time,
                value,
            }));
        }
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
        Ok(Some(Self {
            did: did.to_owned(),
            handle: None,
            uri,
            cid,
            kind,
            time,
            value,
        }))
    }

    pub(super) fn article_body(&self) -> Option<&str> {
        let value = &self.value;
        if self.collection() == WHITEWIND_ENTRY_COLLECTION {
            return value["content"]
                .as_str()
                .filter(|body| !body.trim().is_empty());
        }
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
                for field in ["title", "subtitle", "description"] {
                    if let Some(text) = record[field].as_str().filter(|s| !s.trim().is_empty()) {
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

fn tid_timestamp(key: &str) -> Option<String> {
    const ALPHABET: &[u8] = b"234567abcdefghijklmnopqrstuvwxyz";
    let bytes = key.as_bytes();
    if bytes.len() != 13 {
        return None;
    }
    let mut value: u64 = 0;
    for (index, &byte) in bytes.iter().enumerate() {
        let digit = ALPHABET.iter().position(|&c| c == byte)? as u64;
        // Top bit of the 64-bit TID integer is always 0 (first char in 234567ab).
        if index == 0 && digit >= 8 {
            return None;
        }
        value = (value << 5) | digit;
    }
    let micros = i64::try_from(value >> 10).ok()?;
    let timestamp = jiff::Timestamp::from_microsecond(micros).ok()?;
    Some(timestamp.to_string())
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
        let collection = kind.collections()[0];
        value["$type"] = json!(collection);
        json!({"uri":format!("at://{ACCOUNT}/{collection}/same"), "cid":"bafysample", "value":value})
    }

    fn whitewind_row(key: &str, mut value: Value) -> Value {
        value["$type"] = json!(WHITEWIND_ENTRY_COLLECTION);
        json!({"uri":format!("at://{ACCOUNT}/{WHITEWIND_ENTRY_COLLECTION}/{key}"), "cid":"bafywhitewind", "value":value})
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
        assert!(
            Record::read(
                "did:plc:another",
                Kind::Post,
                Kind::Post.collections()[0],
                post.clone()
            )
            .is_err()
        );
        assert!(
            Record::read(
                ACCOUNT,
                Kind::Post,
                Kind::Post.collections()[0],
                article.clone()
            )
            .is_err()
        );
        let post = Record::read(ACCOUNT, Kind::Post, Kind::Post.collections()[0], post)
            .unwrap()
            .unwrap();
        let article = Record::read(
            ACCOUNT,
            Kind::Article,
            STANDARD_DOCUMENT_COLLECTION,
            article,
        )
        .unwrap()
        .unwrap();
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
            let record = Record::read(
                ACCOUNT,
                Kind::Article,
                STANDARD_DOCUMENT_COLLECTION,
                article,
            )
            .unwrap()
            .unwrap();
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
        let record = Record::read(ACCOUNT, Kind::Like, Kind::Like.collections()[0], action)
            .unwrap()
            .unwrap();
        assert!(record.passage().contains("bafyold"));
        assert!(!record.passage().contains("unattributed target prose"));
    }

    #[test]
    fn whitewind_public_visibility_tid_fallback_and_validation() {
        // Explicit public and omitted visibility both parse with title, subtitle, and Markdown body.
        let explicit = whitewind_row(
            "3lfeqtf6fh23e",
            json!({
                "title": "Field Notes",
                "subtitle": "Winter observations",
                "content": "# Heading\n\nBody text.",
                "createdAt": "2025-01-10T08:15:30.5Z",
                "visibility": "public",
                "isDraft": false
            }),
        );
        let parsed = Record::read(ACCOUNT, Kind::Article, WHITEWIND_ENTRY_COLLECTION, explicit)
            .unwrap()
            .unwrap();
        assert_eq!(parsed.kind, Kind::Article);
        assert_eq!(parsed.collection(), WHITEWIND_ENTRY_COLLECTION);
        assert_eq!(parsed.time, "2025-01-10T08:15:30.5Z");
        assert_eq!(parsed.article_body(), Some("# Heading\n\nBody text."));
        let passage = parsed.passage();
        assert!(passage.contains("Field Notes"));
        assert!(passage.contains("Winter observations"));
        assert!(passage.contains("# Heading\n\nBody text."));

        // Omitted visibility, title, and createdAt fall back to strict ATProto TID timestamp.
        let omitted = whitewind_row(
            "3modbzhieg22b",
            json!({"content": "Plain markdown without title"}),
        );
        let parsed_tid = Record::read(ACCOUNT, Kind::Article, WHITEWIND_ENTRY_COLLECTION, omitted)
            .unwrap()
            .unwrap();
        assert_eq!(parsed_tid.time, "2026-06-15T12:30:45.123456Z");
        assert_eq!(
            parsed_tid.article_body(),
            Some("Plain markdown without title")
        );

        // Blank title and empty createdAt also fall back to TID.
        let blank_created = whitewind_row(
            "3lfeqtf6fh23e",
            json!({"title": "   ", "createdAt": "  ", "content": "Note"}),
        );
        let parsed_blank = Record::read(
            ACCOUNT,
            Kind::Article,
            WHITEWIND_ENTRY_COLLECTION,
            blank_created,
        )
        .unwrap()
        .unwrap();
        assert_eq!(parsed_blank.time, "2025-01-10T08:15:30.5Z");

        // Standard.site still rejects missing title.
        let untitled_standard = row(
            Kind::Article,
            json!({"publishedAt": "2026-05-02T06:58:00Z", "textContent": "Body"}),
        );
        assert!(
            Record::read(
                ACCOUNT,
                Kind::Article,
                STANDARD_DOCUMENT_COLLECTION,
                untitled_standard
            )
            .is_err()
        );

        // Non-public records and drafts (including visibility: "public" + isDraft: true) are excluded cleanly.
        for excluded in [
            json!({"content": "Unlisted", "visibility": "url", "createdAt": "2026-05-02T06:58:00Z"}),
            json!({"content": "Author draft", "visibility": "author", "createdAt": "2026-05-02T06:58:00Z"}),
            json!({"content": "Future private", "visibility": "followers", "createdAt": "2026-05-02T06:58:00Z"}),
            json!({"content": "Legacy draft", "isDraft": true, "createdAt": "2026-05-02T06:58:00Z"}),
            json!({"content": "Public flag + draft", "visibility": "public", "isDraft": true, "createdAt": "2026-05-02T06:58:00Z"}),
        ] {
            let res = Record::read(
                ACCOUNT,
                Kind::Article,
                WHITEWIND_ENTRY_COLLECTION,
                whitewind_row("3lfeqtf6fh23e", excluded),
            );
            assert!(matches!(res, Ok(None)), "expected clean exclusion: {res:?}");
        }

        // Malformed field types and bad dates/TIDs fail as InvalidResponse.
        for bad in [
            whitewind_row("3lfeqtf6fh23e", json!({"content": "x", "visibility": 42})),
            whitewind_row("3lfeqtf6fh23e", json!({"content": "x", "isDraft": "yes"})),
            whitewind_row("3lfeqtf6fh23e", json!({"content": "x", "createdAt": 12345})),
            whitewind_row(
                "3lfeqtf6fh23e",
                json!({"content": "x", "createdAt": "not-a-date"}),
            ),
            whitewind_row("3lfeqtf6fh23e", json!({"content": "x", "title": ["bad"]})),
            whitewind_row(
                "3lfeqtf6fh23e",
                json!({"content": "x", "subtitle": {"bad": 1}}),
            ),
            whitewind_row("3lfeqtf6fh23e", json!({"title": "missing content"})),
            whitewind_row("3lfeqtf6fh23e", json!({"content": 999})),
            // Non-TID rkeys without createdAt: wrong length, invalid alphabet, top bit set (first char >= 'c').
            whitewind_row("custom-slug", json!({"content": "no date"})),
            whitewind_row("3lfeqtf6fh23", json!({"content": "too short"})),
            whitewind_row("3lfeqtf6fh231", json!({"content": "bad char 1"})),
            whitewind_row("c222222222222", json!({"content": "top bit set"})),
            whitewind_row("jzzzzzzzzzzzz", json!({"content": "top bit set j"})),
        ] {
            assert!(Record::read(ACCOUNT, Kind::Article, WHITEWIND_ENTRY_COLLECTION, bad).is_err());
        }
    }
}
