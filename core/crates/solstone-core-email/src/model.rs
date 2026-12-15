// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Header-only email models, MIME part tree, and owner choice types.
//!
//! A header-only scan records identity, reply headers, addresses, dates,
//! and the MIME part tree — never message bodies or attachment bytes.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::folders::FolderRole;

/// One RFC 5322 address header entry.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Addr {
    pub name: Option<String>,
    pub address: Option<String>,
}

impl Addr {
    #[must_use]
    pub fn lower(&self) -> Option<String> {
        self.address
            .as_ref()
            .map(|a| a.trim().to_ascii_lowercase())
            .filter(|a| !a.is_empty())
    }

    #[must_use]
    pub fn label(&self) -> String {
        self.name
            .as_deref()
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                self.address
                    .as_deref()
                    .map(str::trim)
                    .filter(|a| !a.is_empty())
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| "Unknown".to_owned())
    }
}

/// One node of the MIME tree, numbered the IMAP way (`1`, `1.2`, ...).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Part {
    pub path: Vec<u32>,
    /// `type/subtype`, lowercased.
    pub mime: String,
    pub charset: Option<String>,
    pub format: Option<String>,
    pub delsp: Option<String>,
    pub method: Option<String>,
    pub start: Option<String>,
    pub content_id: Option<String>,
    pub encoding: Option<String>,
    pub disposition: Option<String>,
    pub filename: Option<String>,
    /// Provider-native attachment identifier (e.g. Microsoft Graph attachment id),
    /// allowing direct `/$value` fetch without downloading full raw MIME.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_part_id: Option<String>,
    /// Encoded octets, as the server reports them.
    pub size: u64,
    pub children: Vec<Part>,
}

impl Part {
    #[must_use]
    pub fn is_multipart(&self) -> bool {
        self.mime.starts_with("multipart/")
    }

    #[must_use]
    pub fn is_attachment(&self) -> bool {
        self.filename.is_some()
            || self
                .disposition
                .as_deref()
                .is_some_and(|d| d.eq_ignore_ascii_case("attachment"))
    }

    pub fn walk<'a>(&'a self, out: &mut Vec<&'a Part>) {
        out.push(self);
        for child in &self.children {
            child.walk(out);
        }
    }
}

/// Where a message sits in the scanned mailbox.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Location {
    pub mailbox: String,
    pub uid_validity: u32,
    pub uid: u32,
}

/// A named attachment or inline image (never fetched or stored in phase 1).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct NamedAttachment {
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inline: bool,
}

/// Header-only representation of one scanned message.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Header {
    /// Stable immutable logical identity within the account:
    /// 1. `gm:<X-GM-MSGID>` on Gmail
    /// 2. `oid:<EMAILID|OBJECTID>` on RFC 8474 / `OBJECTID+` servers
    /// 3. `mid:<sha256_16(canonical_message_id)>` when Message-ID is present
    /// 4. `fp:<sha256_16(from|to|date_sec|subject|size)>` header fingerprint
    pub key: String,
    pub location: Location,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alternate_locations: Vec<Location>,
    pub gm_msgid: Option<String>,
    pub gm_thrid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_id: Option<String>,
    #[serde(default)]
    pub mailbox_role: FolderRole,
    pub labels: Vec<String>,
    pub flags: Vec<String>,
    pub internal_date_ms: Option<i64>,
    pub size: u64,
    pub message_id: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alternate_message_ids: Vec<String>,
    pub in_reply_to: Vec<String>,
    pub references: Vec<String>,
    pub from: Vec<Addr>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<Addr>,
    pub to: Vec<Addr>,
    pub cc: Vec<Addr>,
    pub date_ms: Option<i64>,
    pub subject: Option<String>,
    pub auto_submitted: Option<String>,
    pub list_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precedence: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub auth_spoof_fail: bool,
    pub tree: Part,
    /// Older header caches predate RFC 2231 filename decoding.
    #[serde(default)]
    pub attachment_names_checked: bool,
}

impl Header {
    #[must_use]
    pub fn is_sent(&self) -> bool {
        self.labels.iter().any(|l| l.eq_ignore_ascii_case("\\Sent"))
            || self.mailbox_role == FolderRole::Sent
    }

    #[must_use]
    pub fn is_draft(&self) -> bool {
        self.labels
            .iter()
            .any(|l| l.eq_ignore_ascii_case("\\Draft"))
            || self.flags.iter().any(|f| f.eq_ignore_ascii_case("\\Draft"))
            || self.mailbox_role == FolderRole::Drafts
    }

    #[must_use]
    pub fn is_deleted(&self) -> bool {
        self.flags
            .iter()
            .any(|f| f.eq_ignore_ascii_case("\\Deleted"))
    }

    #[must_use]
    pub fn is_trash(&self) -> bool {
        self.labels
            .iter()
            .any(|l| l.eq_ignore_ascii_case("\\Trash"))
            || self.mailbox_role == FolderRole::Trash
    }

    #[must_use]
    pub fn is_junk(&self) -> bool {
        self.labels
            .iter()
            .any(|l| l.eq_ignore_ascii_case("\\Junk") || l.eq_ignore_ascii_case("\\Spam"))
            || self.mailbox_role == FolderRole::Junk
    }

    #[must_use]
    pub fn is_trash_or_junk(&self) -> bool {
        self.is_trash() || self.is_junk()
    }

    /// All known physical locations for this logical message (primary first).
    pub fn all_locations(&self) -> impl Iterator<Item = &Location> {
        std::iter::once(&self.location).chain(self.alternate_locations.iter())
    }

    /// All known canonical Message-IDs for this message (primary + original/provider IDs).
    pub fn all_message_ids(&self) -> impl Iterator<Item = &str> {
        self.message_id
            .as_deref()
            .into_iter()
            .chain(self.alternate_message_ids.iter().map(String::as_str))
    }

    /// Compute the 4-tier immutable logical message key:
    /// `gm:` -> `oid:` -> `mid:` -> `fp:`.
    /// Never falls back to a mutable folder/UID locator.
    #[must_use]
    pub fn compute_stable_key(&self) -> String {
        if let Some(gm) = self
            .gm_msgid
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return format!("gm:{gm}");
        }
        if let Some(oid) = self
            .email_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return format!("oid:{oid}");
        }
        // Prefer an original pre-rewrite Message-ID (e.g. Exchange
        // X-Microsoft-Original-Message-ID) when present, otherwise primary Message-ID.
        let canonical_mid = self
            .alternate_message_ids
            .first()
            .or(self.message_id.as_ref())
            .map(|s| s.trim().trim_matches(['<', '>']).to_ascii_lowercase())
            .filter(|s| !s.is_empty());
        if let Some(mid) = canonical_mid {
            return format!("mid:{}", short_sha256(mid.as_bytes()));
        }
        // Tier 4: immutable header fingerprint (survives folder moves and UIDVALIDITY resets).
        let from = self.from.first().and_then(Addr::lower).unwrap_or_default();
        let to: Vec<String> = self.to.iter().filter_map(Addr::lower).collect();
        let date_sec = self.when_ms().unwrap_or(0) / 1000;
        let subject = self
            .subject
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_ascii_lowercase();
        let material = format!("{from}|{}|{date_sec}|{subject}|{}", to.join(","), self.size);
        format!("fp:{}", short_sha256(material.as_bytes()))
    }

    #[must_use]
    pub fn when_ms(&self) -> Option<i64> {
        self.date_ms.or(self.internal_date_ms)
    }

    #[must_use]
    pub fn is_calendar_message(&self) -> bool {
        fn calendar_body(part: &Part) -> bool {
            match part.mime.as_str() {
                "text/calendar" => true,
                // A calendar representation offered as the message body (often
                // beside a generated plain/HTML rendering) is a scheduling email.
                "multipart/alternative" => part.children.iter().any(calendar_body),
                "multipart/related" => part
                    .start
                    .as_deref()
                    .and_then(|start| {
                        part.children.iter().find(|p| {
                            p.content_id.as_deref().is_some_and(|id| {
                                id.trim_matches(['<', '>']) == start.trim_matches(['<', '>'])
                            })
                        })
                    })
                    .or_else(|| part.children.first())
                    .is_some_and(calendar_body),
                // A calendar client may also enclose a duplicate invite or
                // its cryptographic signature. Preserve a personal note or
                // other independent file wherever it occurs in a mixed mail.
                "multipart/mixed" => part.children.split_first().is_some_and(|(body, rest)| {
                    calendar_body(body)
                        && rest.iter().all(|p| {
                            matches!(
                                p.mime.as_str(),
                                "text/calendar"
                                    | "application/ics"
                                    | "application/pgp-signature"
                                    | "application/pkcs7-signature"
                                    | "application/x-pkcs7-signature"
                            )
                        })
                }),
                "multipart/signed" => part.children.first().is_some_and(calendar_body),
                _ => false,
            }
        }
        calendar_body(&self.tree)
    }

    #[must_use]
    pub fn is_report(&self) -> bool {
        self.tree.mime == "multipart/report"
    }

    /// Whether the message carries a forwarded `message/rfc822` MIME part.
    #[must_use]
    pub fn has_forwarded_rfc822(&self) -> bool {
        let mut all = Vec::new();
        self.tree.walk(&mut all);
        all.iter().any(|p| p.mime == "message/rfc822")
    }

    /// Non-inline file attachment names, including typed, unnamed files.
    #[must_use]
    pub fn attachment_names(&self) -> Vec<String> {
        self.named_attachments()
            .into_iter()
            .filter(|a| !a.inline)
            .map(|a| a.name)
            .collect()
    }

    /// Inline resources, including those held for the owner's choice.
    #[must_use]
    pub fn embedded_names(&self) -> Vec<String> {
        self.named_attachments()
            .into_iter()
            .filter(|a| a.inline)
            .map(|a| a.name)
            .collect()
    }

    #[must_use]
    pub fn named_attachments(&self) -> Vec<NamedAttachment> {
        crate::attachment_parts::candidates(self, None)
            .into_iter()
            .map(|p| NamedAttachment {
                name: p.name,
                inline: p.inline,
            })
            .collect()
    }
}

/// The text leaves phase 1 reads: at most one native plain and one HTML leaf.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct BodyChoice {
    pub plain: Option<Part>,
    pub html: Option<Part>,
    pub skipped_attachments: usize,
}

/// Choose the body leaves from the MIME tree without descending into
/// attachments or nested `message/rfc822` parts.
#[must_use]
pub fn choose_body(tree: &Part) -> BodyChoice {
    let mut choice = BodyChoice::default();
    choose(tree, &mut choice);
    let mut all = Vec::new();
    tree.walk(&mut all);
    choice.skipped_attachments = all
        .iter()
        .filter(|p| !p.is_multipart() && (p.is_attachment() || p.mime == "message/rfc822"))
        .count();
    choice
}

fn choose(part: &Part, out: &mut BodyChoice) {
    if part.is_attachment() || part.mime == "message/rfc822" {
        return;
    }
    match part.mime.as_str() {
        "text/plain" => {
            if out.plain.is_none() {
                out.plain = Some(leaf(part));
            }
        }
        "text/html" => {
            if out.html.is_none() {
                out.html = Some(leaf(part));
            }
        }
        "multipart/alternative" => {
            // The last representation of each kind is the richest the client sent.
            let mut plain = None;
            let mut html = None;
            for child in &part.children {
                let mut sub = BodyChoice::default();
                choose(child, &mut sub);
                if sub.plain.is_some() {
                    plain = sub.plain;
                }
                if sub.html.is_some() {
                    html = sub.html;
                }
            }
            if out.plain.is_none() {
                out.plain = plain;
            }
            if out.html.is_none() {
                out.html = html;
            }
        }
        "multipart/related" => {
            let root = part
                .start
                .as_deref()
                .map(|s| s.trim_matches(['<', '>']))
                .and_then(|start| {
                    part.children.iter().find(|c| {
                        c.content_id
                            .as_deref()
                            .map(|id| id.trim_matches(['<', '>']))
                            == Some(start)
                    })
                })
                .or_else(|| part.children.first());
            if let Some(root) = root {
                choose(root, out);
            }
        }
        m if m.starts_with("multipart/") => {
            for child in &part.children {
                if child.is_attachment() || child.mime == "message/rfc822" {
                    continue;
                }
                choose(child, out);
                if out.plain.is_some() || out.html.is_some() {
                    break;
                }
            }
        }
        _ => {}
    }
}

fn leaf(part: &Part) -> Part {
    Part {
        children: Vec::new(),
        ..part.clone()
    }
}

/// Content-free reference back to the message in the mailbox.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Reference {
    pub account: String,
    pub message_id: Option<String>,
    pub gm_msgid: Option<String>,
    pub gm_thrid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_id: Option<String>,
    pub mailbox: String,
    pub uid_validity: u32,
    pub uid: u32,
}

impl Reference {
    #[must_use]
    pub fn of(account: &str, h: &Header) -> Self {
        Self {
            account: account.to_owned(),
            message_id: h.message_id.clone(),
            gm_msgid: h.gm_msgid.clone(),
            gm_thrid: h.gm_thrid.clone(),
            email_id: h.email_id.clone(),
            mailbox: h.location.mailbox.clone(),
            uid_validity: h.location.uid_validity,
            uid: h.location.uid,
        }
    }
}

fn short_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(32);
    for b in &digest[..16] {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

/// The three phase-1 message types the owner can tick or untick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageType {
    Replies,
    NewMessages,
    Forwards,
}

impl MessageType {
    pub const ALL: [Self; 3] = [Self::Replies, Self::NewMessages, Self::Forwards];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Replies => "replies",
            Self::NewMessages => "new_messages",
            Self::Forwards => "forwards",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "replies" => Some(Self::Replies),
            "new_messages" => Some(Self::NewMessages),
            "forwards" => Some(Self::Forwards),
            _ => None,
        }
    }
}

/// Canonical range presets shared across selective-sync sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RangePreset {
    #[serde(rename = "30d")]
    Last30d,
    #[serde(rename = "6m")]
    Last6m,
    #[serde(rename = "1y")]
    Last1y,
    #[serde(rename = "all")]
    All,
    #[serde(rename = "none")]
    None,
}

impl RangePreset {
    pub const ALL_PRESETS: [Self; 5] = [
        Self::Last30d,
        Self::Last6m,
        Self::Last1y,
        Self::All,
        Self::None,
    ];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Last30d => "30d",
            Self::Last6m => "6m",
            Self::Last1y => "1y",
            Self::All => "all",
            Self::None => "none",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "30d" => Some(Self::Last30d),
            "6m" => Some(Self::Last6m),
            "1y" => Some(Self::Last1y),
            "all" => Some(Self::All),
            "none" => Some(Self::None),
            _ => None,
        }
    }

    /// Rank for widening comparisons (`none` < `30d` < `6m` < `1y` < `all`).
    #[must_use]
    pub fn rank(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Last30d => 1,
            Self::Last6m => 2,
            Self::Last1y => 3,
            Self::All => 4,
        }
    }
}
