// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Structurally read-only narrow IMAP4rev1/IMAP4rev2 client over workspace `rustls`.
//!
//! Every outgoing wire frame passes through [`AuditedStream`], which enforces a
//! 4-state framing guard (`CommandLine`, `LiteralBytes`, `CommandTail`,
//! `SaslContinuation`) and permits only strictly read-only verbs via
//! [`checked_command`]. Nothing that can mark mail read, move, label, append,
//! expunge, delete, or send is expressible or allowed on the wire.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use rustls::pki_types::ServerName;
use rustls::{ClientConnection, StreamOwned};
use serde::{Deserialize, Serialize};

use crate::attachment_parts::HARD_LIMIT;
use crate::error::{EmailError, Result};
use crate::folders::{
    FolderRole, FolderStatus, ListedFolder, NamespaceEntry, Namespaces, RawListedFolder,
    classify_folders, plan_scan_folders,
};
use crate::headers;
use crate::model::{Header, Location, Part};
use crate::store::{AuthMode, ImapConnectionConfig, TlsMode};
use crate::tls::{self, base64_encode_standard};

pub const GMAIL_IMAP_HOST: &str = "imap.gmail.com";
pub const GMAIL_IMAP_PORT: u16 = 993;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const IO_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_COMMAND_BYTES: usize = 65_536;
const MAX_CLIENT_LITERAL_BYTES: usize = 16_384;
const MAX_SASL_LINE_BYTES: usize = 8_192;
const MAX_LITERAL_BYTES: usize = 32 * 1024 * 1024;
const MAX_UID_CMD_BYTES: usize = 960;
const MSN_UID_BATCH: u32 = 2_000;
const PARTIAL_PAGE_SIZE: u32 = 500;

/// Content-free wire audit recorded for every IMAP session.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WireAudit {
    pub commands: u64,
    pub verbs: BTreeMap<String, u64>,
    pub received_bytes: u64,
    pub read_only_acks: u64,
    pub header_requests: u64,
    pub body_section_requests: u64,
}

impl WireAudit {
    pub fn merge_from(&mut self, other: &Self) {
        self.commands = self.commands.saturating_add(other.commands);
        for (verb, count) in &other.verbs {
            *self.verbs.entry(verb.clone()).or_default() += *count;
        }
        self.received_bytes = self.received_bytes.saturating_add(other.received_bytes);
        self.read_only_acks = self.read_only_acks.saturating_add(other.read_only_acks);
        self.header_requests = self.header_requests.saturating_add(other.header_requests);
        self.body_section_requests = self
            .body_section_requests
            .saturating_add(other.body_section_requests);
    }
}

/// Mailbox metadata returned by `EXAMINE` or `LIST-STATUS`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct MailboxInfo {
    pub name: String,
    pub uid_validity: u32,
    /// Predicted next UID (`0` if the server omitted `UIDNEXT`).
    pub uid_next: u32,
    pub exists: u32,
    #[serde(default)]
    pub role: FolderRole,
    #[serde(default)]
    pub is_gmail_all_mail: bool,
}

/// Authoritative remote liveness status for a tracked message key on a healthy,
/// uncapped read-only check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoteMessageStatus {
    /// Confirmed still live in the mailbox (including ordinary moves / archives / Spam).
    Live,
    /// Authoritatively confirmed moved to provider Trash (or marked `\Deleted`
    /// with no surviving copy).
    InProviderTrash,
    /// Authoritatively confirmed permanently deleted across the full uncapped scope.
    PermanentlyDeleted,
    /// Provider cannot prove deletion (cap active, hidden folder, partial view,
    /// unsupported probe, or error): local evidence MUST be preserved.
    Unknown,
}

impl RemoteMessageStatus {
    #[must_use]
    pub fn is_deleted(self) -> bool {
        matches!(self, Self::InProviderTrash | Self::PermanentlyDeleted)
    }
}

/// Minimal identity + last known physical locators needed to verify whether a
/// previously processed message is still live in the remote mailbox.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackedMessage {
    pub key: String,
    pub locations: Vec<Location>,
    pub gm_msgid: Option<String>,
    pub email_id: Option<String>,
    pub message_id: Option<String>,
}

/// Validate a single tagged IMAP command line against the strict read-only allowlist.
pub fn checked_command(line: &str) -> Result<&'static str> {
    if line.contains(['\r', '\n']) {
        return Err(EmailError::ReadOnlyGuard(
            "command must be a single line".into(),
        ));
    }
    let (tag, command) = line
        .split_once(' ')
        .ok_or_else(|| EmailError::ReadOnlyGuard("command has no tag".into()))?;
    if tag.is_empty()
        || !tag
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(EmailError::ReadOnlyGuard("invalid IMAP command tag".into()));
    }
    let upper = command.to_ascii_uppercase();
    let mut words = upper.split_whitespace();
    let verb = words.next().unwrap_or("");
    let canonical: &'static str = match verb {
        "CAPABILITY" => "CAPABILITY",
        "STARTTLS" => {
            if words.next().is_some() {
                return Err(EmailError::ReadOnlyGuard(
                    "STARTTLS must not take arguments".into(),
                ));
            }
            "STARTTLS"
        }
        "AUTHENTICATE" => {
            let mech = words.next().unwrap_or("");
            if !matches!(mech, "PLAIN" | "LOGIN" | "OAUTHBEARER" | "XOAUTH2") {
                return Err(EmailError::ReadOnlyGuard(format!(
                    "refused AUTHENTICATE mechanism: {mech}"
                )));
            }
            // Allow optional single SASL-IR token (strictly base64 or `=`), never extra args.
            if let Some(ir) = words.next() {
                if ir.len() > MAX_SASL_LINE_BYTES {
                    return Err(EmailError::ReadOnlyGuard(
                        "SASL-IR argument exceeds safety bound".into(),
                    ));
                }
                if ir != "=" && !is_valid_sasl_b64(ir) {
                    return Err(EmailError::ReadOnlyGuard(
                        "refused non-base64 SASL-IR argument".into(),
                    ));
                }
                if words.next().is_some() {
                    return Err(EmailError::ReadOnlyGuard(
                        "AUTHENTICATE must not carry extra tokens".into(),
                    ));
                }
            }
            "AUTHENTICATE"
        }
        "LOGIN" => "LOGIN",
        "ID" => "ID",
        "ENABLE" => {
            let mut any = false;
            for cap in words {
                any = true;
                if !matches!(cap, "UTF8=ACCEPT" | "UIDONLY" | "IMAP4REV2") {
                    return Err(EmailError::ReadOnlyGuard(format!(
                        "refused ENABLE capability: {cap}"
                    )));
                }
            }
            if !any {
                return Err(EmailError::ReadOnlyGuard(
                    "ENABLE requires at least one allowlisted capability".into(),
                ));
            }
            "ENABLE"
        }
        "NAMESPACE" => {
            if words.next().is_some() {
                return Err(EmailError::ReadOnlyGuard(
                    "NAMESPACE must not take arguments".into(),
                ));
            }
            "NAMESPACE"
        }
        "LIST" => "LIST",
        "XLIST" => "XLIST",
        "STATUS" => "STATUS",
        "EXAMINE" => "EXAMINE",
        "UNSELECT" => {
            if words.next().is_some() {
                return Err(EmailError::ReadOnlyGuard(
                    "UNSELECT must not take arguments".into(),
                ));
            }
            "UNSELECT"
        }
        "LOGOUT" => "LOGOUT",
        "NOOP" => "NOOP",
        "FETCH" => {
            // Dense sequence-number `FETCH <seqset> (UID)` is strictly read-only
            // and never touches flags or body parts. Refuse every other FETCH form.
            let seq = words.next().unwrap_or("");
            let items = words.next().unwrap_or("");
            if seq.is_empty()
                || !seq
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b':' | b',' | b'*'))
                || items != "(UID)"
                || words.next().is_some()
            {
                return Err(EmailError::ReadOnlyGuard(
                    "refused non-UID sequence FETCH".into(),
                ));
            }
            "FETCH"
        }
        "UID" if upper.starts_with("UID FETCH ") => "UID FETCH",
        "UID"
            if upper.starts_with("UID SEARCH RETURN (")
                || upper.starts_with("UID SEARCH X-GM-MSGID ")
                || upper.starts_with("UID SEARCH EMAILID ")
                || upper.starts_with("UID SEARCH HEADER MESSAGE-ID ") =>
        {
            "UID SEARCH"
        }
        _ => {
            return Err(EmailError::ReadOnlyGuard(format!(
                "refused non-read-only verb: {verb}"
            )));
        }
    };
    // Look for the word on its own: a quoted Message-ID or an email id can
    // have "save" in it. Return options are never quoted.
    if canonical == "UID SEARCH"
        && (upper.starts_with("UID SEARCH RETURN (") && upper.contains('"')
            || upper
                .replace("\\\\", "")
                .replace("\\\"", "")
                .split('"')
                .step_by(2)
                .flat_map(|part| {
                    part.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_'))
                })
                .any(|tok| tok == "SAVE"))
    {
        return Err(EmailError::ReadOnlyGuard(
            "refused mutating UID SEARCH SAVE".into(),
        ));
    }
    if canonical == "UID FETCH"
        && (upper.contains("BODY[")
            || upper.contains("BINARY[")
            || upper.contains("RFC822 ")
            || upper.contains("RFC822)")
            || upper.ends_with("RFC822")
            || upper.contains("RFC822.TEXT")
            || upper.contains("RFC822.HEADER"))
    {
        return Err(EmailError::ReadOnlyGuard(
            "refused non-PEEK body fetch".into(),
        ));
    }
    Ok(canonical)
}

fn gs2_escape_authzid(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '=' => out.push_str("=3D"),
            ',' => out.push_str("=2C"),
            other => out.push(other),
        }
    }
    out
}

/// Build the base64-encoded RFC 7628 `OAUTHBEARER` initial client response
/// including `host` and `port` per `draft-ietf-mailmaint-oauth-public`.
pub(crate) fn build_oauthbearer_sasl(
    username: &str,
    host: &str,
    port: u16,
    access_token: &str,
) -> String {
    let authzid = if username.trim().is_empty() {
        String::new()
    } else {
        format!("a={}", gs2_escape_authzid(username.trim()))
    };
    let raw =
        format!("n,{authzid},\x01host={host}\x01port={port}\x01auth=Bearer {access_token}\x01\x01");
    base64_encode_standard(raw.as_bytes())
}

/// Build the base64-encoded `XOAUTH2` initial client response.
pub(crate) fn build_xoauth2_sasl(username: &str, access_token: &str) -> String {
    let raw = format!(
        "user={}\x01auth=Bearer {access_token}\x01\x01",
        username.trim()
    );
    base64_encode_standard(raw.as_bytes())
}

fn is_valid_sasl_b64(s: &str) -> bool {
    s.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WriteState {
    CommandLine,
    LiteralBytes { remaining: usize },
    CommandTail,
    SaslContinuation,
}

/// Transport wrapper that enforces the 4-state read-only framing guard on every
/// outgoing byte and counts wire verbs, bytes, and `[READ-ONLY]` acknowledgments.
pub struct AuditedStream<S> {
    inner: S,
    pending: Vec<u8>,
    tail: Vec<u8>,
    state: WriteState,
    audit: Arc<Mutex<WireAudit>>,
}

impl<S> AuditedStream<S> {
    pub fn new(inner: S) -> (Self, Arc<Mutex<WireAudit>>) {
        let audit = Arc::new(Mutex::new(WireAudit::default()));
        (
            Self {
                inner,
                pending: Vec::new(),
                tail: Vec::new(),
                state: WriteState::CommandLine,
                audit: Arc::clone(&audit),
            },
            audit,
        )
    }

    fn with_audit(inner: S, audit: Arc<Mutex<WireAudit>>) -> Self {
        Self {
            inner,
            pending: Vec::new(),
            tail: Vec::new(),
            state: WriteState::CommandLine,
            audit,
        }
    }

    /// Exit SASL continuation mode after the server sends a tagged completion
    /// for an `AUTHENTICATE` exchange.
    pub(crate) fn finish_sasl(&mut self) {
        if self.state == WriteState::SaslContinuation {
            self.state = WriteState::CommandLine;
        }
    }

    fn into_inner(self) -> S {
        self.inner
    }
}

impl<S: Read> Read for AuditedStream<S> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0 {
            let mut w = self.audit.lock().unwrap_or_else(|e| e.into_inner());
            w.received_bytes += n as u64;
            self.tail.extend_from_slice(&buf[..n]);
            let acks = self
                .tail
                .windows(11)
                .filter(|win| win.eq_ignore_ascii_case(b"[READ-ONLY]"))
                .count() as u64;
            if acks > 0 {
                w.read_only_acks += acks;
                self.tail.clear();
            } else if self.tail.len() > 64 {
                let keep_from = self.tail.len() - 16;
                self.tail.drain(..keep_from);
            }
        }
        Ok(n)
    }
}

impl<S: Write> Write for AuditedStream<S> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut offset = 0usize;
        while offset < buf.len() {
            match self.state {
                WriteState::LiteralBytes { remaining } => {
                    let take = remaining.min(buf.len() - offset);
                    self.inner.write_all(&buf[offset..offset + take])?;
                    offset += take;
                    let left = remaining - take;
                    self.state = if left == 0 {
                        WriteState::CommandTail
                    } else {
                        WriteState::LiteralBytes { remaining: left }
                    };
                }
                WriteState::CommandLine
                | WriteState::CommandTail
                | WriteState::SaslContinuation => {
                    self.pending.push(buf[offset]);
                    offset += 1;
                    let limit = if self.state == WriteState::SaslContinuation {
                        MAX_SASL_LINE_BYTES
                    } else {
                        MAX_COMMAND_BYTES
                    };
                    if self.pending.len() > limit {
                        self.pending.clear();
                        return Err(io::Error::other(
                            "read-only IMAP guard: outgoing line exceeds safety bound",
                        ));
                    }
                    if self.pending.ends_with(b"\r\n") {
                        let frame = std::mem::take(&mut self.pending);
                        let line_bytes = &frame[..frame.len() - 2];
                        let line = std::str::from_utf8(line_bytes).map_err(|_| {
                            io::Error::other("read-only IMAP guard: non-UTF-8 command line")
                        })?;
                        match self.state {
                            WriteState::CommandLine => {
                                let trailing_lit = parse_trailing_literal_len(line_bytes);
                                let check_str = match trailing_lit {
                                    Some((prefix_end, len)) => {
                                        if len > MAX_CLIENT_LITERAL_BYTES {
                                            return Err(io::Error::other(
                                                "read-only IMAP guard: client literal exceeds bound",
                                            ));
                                        }
                                        std::str::from_utf8(&line_bytes[..prefix_end])
                                            .map_err(io::Error::other)?
                                            .trim_end()
                                    }
                                    None => line,
                                };
                                let verb = checked_command(check_str)
                                    .map_err(|e| io::Error::other(e.to_string()))?;
                                // Client literals are only permitted on safe metadata/auth verbs.
                                if let Some((_, len)) = trailing_lit {
                                    if !matches!(
                                        verb,
                                        "LOGIN" | "EXAMINE" | "LIST" | "XLIST" | "STATUS"
                                    ) {
                                        return Err(io::Error::other(format!(
                                            "read-only IMAP guard: client literal refused for {verb}"
                                        )));
                                    }
                                    self.state = if len == 0 {
                                        WriteState::CommandTail
                                    } else {
                                        WriteState::LiteralBytes { remaining: len }
                                    };
                                } else if verb == "AUTHENTICATE" {
                                    // Enter SASL continuation mode for both 2-step exchanges and
                                    // SASL-IR exchanges (RFC 7628 OAUTHBEARER and XOAUTH2 may
                                    // still emit a `+ <error>` challenge after SASL-IR that
                                    // requires an `AQ==` or empty-line dismissal). Caller invokes
                                    // `finish_sasl()` immediately on tagged completion.
                                    self.state = WriteState::SaslContinuation;
                                }
                                self.inner.write_all(&frame)?;
                                let upper = line.to_ascii_uppercase();
                                let mut w = self.audit.lock().unwrap_or_else(|e| e.into_inner());
                                w.commands += 1;
                                *w.verbs.entry(verb.to_owned()).or_default() += 1;
                                if upper.contains("BODY.PEEK[HEADER") {
                                    w.header_requests += 1;
                                }
                                if upper.contains("BODY.PEEK[")
                                    && !upper.contains("BODY.PEEK[HEADER")
                                {
                                    w.body_section_requests += 1;
                                }
                            }
                            WriteState::CommandTail => {
                                if line.contains(['\r', '\n']) {
                                    return Err(io::Error::other(
                                        "read-only IMAP guard: newline in literal tail",
                                    ));
                                }
                                if let Some((_, len)) = parse_trailing_literal_len(line_bytes) {
                                    if len > MAX_CLIENT_LITERAL_BYTES {
                                        return Err(io::Error::other(
                                            "read-only IMAP guard: client literal exceeds bound",
                                        ));
                                    }
                                    // Tail before next literal must be empty or whitespace + literal marker only.
                                    let prefix = &line_bytes
                                        [..parse_trailing_literal_len(line_bytes).unwrap().0];
                                    if !prefix.iter().all(|b| *b == b' ') {
                                        return Err(io::Error::other(
                                            "read-only IMAP guard: unexpected tokens before literal",
                                        ));
                                    }
                                    self.state = if len == 0 {
                                        WriteState::CommandTail
                                    } else {
                                        WriteState::LiteralBytes { remaining: len }
                                    };
                                } else {
                                    // Command tail after the final literal of LOGIN/EXAMINE/LIST/STATUS:
                                    // permit empty tail or strictly non-mutating parameter continuation
                                    // (e.g. ` (MESSAGES UIDVALIDITY UIDNEXT)`), never a new tagged verb.
                                    let trimmed = line.trim();
                                    if !trimmed.is_empty()
                                        && !trimmed.starts_with('(')
                                        && !trimmed.starts_with('"')
                                        && !trimmed.to_ascii_uppercase().starts_with("RETURN (")
                                    {
                                        return Err(io::Error::other(
                                            "read-only IMAP guard: unexpected literal command tail",
                                        ));
                                    }
                                    self.state = WriteState::CommandLine;
                                }
                                self.inner.write_all(&frame)?;
                            }
                            WriteState::SaslContinuation => {
                                // Strict RFC 4616/4959 wire check: pure base64 or `*` cancel,
                                // zero whitespace, so no tagged IMAP verb can ever be smuggled.
                                if line != "*" && !is_valid_sasl_b64(line) {
                                    return Err(io::Error::other(
                                        "read-only IMAP guard: invalid SASL continuation line",
                                    ));
                                }
                                if line == "*" {
                                    self.state = WriteState::CommandLine;
                                }
                                self.inner.write_all(&frame)?;
                            }
                            WriteState::LiteralBytes { .. } => unreachable!(),
                        }
                    }
                }
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// Abstract read-only mail source used by scan and sync engines (backed by
/// [`ImapClient`] in production and an in-memory IMAP server in tests).
pub trait ImapSource {
    /// A stateless HTTP reader can retry each request without reopening
    /// and replaying the whole page or batch.
    fn retries_requests(&self) -> bool {
        false
    }

    /// Discover and return the ordered list of selectable mailboxes to scan.
    fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>>;

    /// `EXAMINE` a specific mailbox read-only and return its current metadata.
    fn examine_mailbox(&mut self, name: &str, role: FolderRole) -> Result<MailboxInfo>;

    /// Return all sorted ascending UIDs `>= min_uid` present in `mailbox`.
    /// Uses capability-tiered discovery (`UIDONLY`+`PARTIAL` -> `ESEARCH` -> dense
    /// `FETCH seq (UID)`) so sparse UIDs and omitted `UIDNEXT` never stall scans.
    fn discover_uids(&mut self, mailbox: &MailboxInfo, min_uid: u32) -> Result<Vec<u32>> {
        if mailbox.exists == 0 {
            return Ok(Vec::new());
        }
        if mailbox.uid_next <= 1 {
            return Ok(Vec::new());
        }
        let hi = mailbox.uid_next.saturating_sub(1);
        if min_uid > hi {
            return Ok(Vec::new());
        }
        let rows = self.scan_page(mailbox, min_uid, hi)?;
        let mut uids: Vec<u32> = rows.into_iter().map(|h| h.location.uid).collect();
        uids.sort_unstable();
        uids.dedup();
        Ok(uids)
    }

    fn scan_page(&mut self, mailbox: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>>;

    /// Read only the requested UIDs in `mailbox`.
    fn scan_uids(&mut self, mailbox: &MailboxInfo, uids: &[u32]) -> Result<Vec<Header>> {
        let mut rows = Vec::new();
        for &uid in uids {
            rows.extend(self.scan_page(mailbox, uid, uid)?);
        }
        Ok(rows)
    }

    /// A page and the individual UIDs the server explicitly refused as
    /// unavailable. Only the scanner can persist gaps before advancing.
    fn scan_uid_batch(
        &mut self,
        mailbox: &MailboxInfo,
        uids: &[u32],
    ) -> Result<(Vec<Header>, Vec<u32>)> {
        Ok((self.scan_uids(mailbox, uids)?, Vec::new()))
    }

    fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>>;

    /// Whether [`Self::fetch_texts`] left this message out because it is too large
    /// or didn't arrive whole. It is still in the mailbox, so a later sync asks again.
    fn left_out(&self, _header: &Header) -> bool {
        false
    }

    /// Fetch one selected leaf from the message's mailbox (or alternate copies).
    /// `Ok(None)` means the message is gone or its durable identity no longer matches.
    fn fetch_attachment(
        &mut self,
        _header: &Header,
        _part: &Part,
        _max_encoded: usize,
        _max_decoded: usize,
    ) -> Result<Option<Vec<u8>>> {
        Err(EmailError::InvalidInput(
            "attachment fetch is unavailable".into(),
        ))
    }

    /// Lazily refresh inline attachment metadata onto `header.tree` after a chosen
    /// message's HTML body is fetched (for providers such as Microsoft Graph where
    /// `hasAttachments` can be `false` on inline-only `cid:` messages). Returns `true`
    /// when `header.tree` was updated and should be persisted to the header cache.
    fn refresh_inline_attachments(&mut self, _header: &mut Header, _html: &str) -> Result<bool> {
        Ok(false)
    }

    /// Authoritatively check whether previously processed messages are still
    /// live, moved to provider Trash, or permanently deleted.
    ///
    /// Default fails closed (empty map => `RemoteMessageStatus::Unknown` =>
    /// preserve all local evidence) for sources that cannot prove deletion.
    fn verify_live_messages(
        &mut self,
        _mailboxes: &[MailboxInfo],
        _tracked: &[TrackedMessage],
        _folder_cap_active: bool,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        Ok(HashMap::new())
    }

    /// Header retries are unknown even if a move search discovers their new location.
    fn verify_with_header_retries(
        &mut self,
        mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        folder_cap_active: bool,
        _gaps: &BTreeSet<(String, u32, u32)>,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        self.verify_live_messages(mailboxes, tracked, folder_cap_active)
    }

    fn wire_audit(&self) -> WireAudit;
    fn logout(&mut self) -> Result<()>;
}

/// Default maximum consecutive reconnect retries per failed IMAP page/batch.
pub const DEFAULT_RECONNECT_RETRIES: usize = 3;
/// Default base backoff between reconnect attempts on live connections.
pub const DEFAULT_RECONNECT_BACKOFF: Duration = Duration::from_secs(2);

/// Reconnecting wrapper around any read-only [`ImapSource`] opener.
///
/// On a transient [`EmailError::Unreachable`], [`EmailError::Protocol`], or
/// [`EmailError::RateLimited`] error, opens a fresh read-only IMAP session,
/// verifies the target mailbox's `UIDVALIDITY` if pinned, and retries up to
/// `max_retries` times while preserving cumulative [`WireAudit`].
pub struct ReconnectingImapSource<F>
where
    F: FnMut() -> Result<Box<dyn ImapSource + Send>>,
{
    inner: Option<Box<dyn ImapSource + Send>>,
    open: F,
    max_retries: usize,
    backoff: Duration,
    prior_audit: WireAudit,
}

impl<F> ReconnectingImapSource<F>
where
    F: FnMut() -> Result<Box<dyn ImapSource + Send>>,
{
    pub fn new(open: F, max_retries: usize, backoff: Duration) -> Self {
        Self {
            inner: None,
            open,
            max_retries,
            backoff,
            prior_audit: WireAudit::default(),
        }
    }

    pub fn with_initial(
        initial: Box<dyn ImapSource + Send>,
        open: F,
        max_retries: usize,
        backoff: Duration,
    ) -> Self {
        Self {
            inner: Some(initial),
            open,
            max_retries,
            backoff,
            prior_audit: WireAudit::default(),
        }
    }

    fn drop_inner(&mut self) {
        if let Some(src) = self.inner.take() {
            self.prior_audit.merge_from(&src.wire_audit());
        }
    }

    fn ensure_connected(&mut self) -> Result<&mut (dyn ImapSource + Send)> {
        if self.inner.is_none() {
            self.inner = Some((self.open)()?);
        }
        Ok(self
            .inner
            .as_deref_mut()
            .expect("connection opened immediately above"))
    }

    fn reconnect(
        &mut self,
        attempt: usize,
        expected_mailbox: Option<(&str, FolderRole, u32)>,
    ) -> std::result::Result<(), (EmailError, bool)> {
        self.drop_inner();
        if !self.backoff.is_zero() {
            let factor = u32::try_from(attempt.max(1)).unwrap_or(1);
            std::thread::sleep(self.backoff.saturating_mul(factor));
        }
        let mut fresh = (self.open)().map_err(|e| {
            let retryable = e.is_transient();
            (e, retryable)
        })?;
        if let Some((name, role, expected_uv)) = expected_mailbox {
            let mb = match fresh.examine_mailbox(name, role) {
                Ok(mb) => mb,
                Err(e) => {
                    self.prior_audit.merge_from(&fresh.wire_audit());
                    let retryable = e.is_transient();
                    return Err((e, retryable));
                }
            };
            if mb.uid_validity != expected_uv {
                self.prior_audit.merge_from(&fresh.wire_audit());
                return Err((
                    EmailError::Protocol(format!(
                        "mailbox UIDVALIDITY changed across reconnect ({expected_uv} -> {})",
                        mb.uid_validity
                    )),
                    false,
                ));
            }
        }
        self.inner = Some(fresh);
        Ok(())
    }

    fn call_with_reconnect<T, Op>(
        &mut self,
        expected_mailbox: Option<(&str, FolderRole, u32)>,
        mut op: Op,
    ) -> Result<T>
    where
        Op: FnMut(&mut (dyn ImapSource + Send)) -> Result<T>,
    {
        self.call_with_retry_budget(expected_mailbox, |src, _| op(src))
    }

    fn call_with_retry_budget<T, Op>(
        &mut self,
        expected_mailbox: Option<(&str, FolderRole, u32)>,
        mut op: Op,
    ) -> Result<T>
    where
        Op: FnMut(&mut (dyn ImapSource + Send), bool) -> Result<T>,
    {
        let mut retries = 0usize;
        loop {
            let may_retry = retries < self.max_retries;
            let err = match self.ensure_connected() {
                Ok(src) => {
                    let can_reopen = may_retry && !src.retries_requests();
                    match op(src, can_reopen) {
                        Ok(value) => return Ok(value),
                        Err(err) => err,
                    }
                }
                Err(err) => err,
            };
            if !err.is_transient()
                || retries >= self.max_retries
                || self.inner.as_ref().is_some_and(|s| s.retries_requests())
            {
                return Err(err);
            }
            retries += 1;
            let mut reopen_err: Option<EmailError> = None;
            while retries <= self.max_retries {
                match self.reconnect(retries, expected_mailbox) {
                    Ok(()) => {
                        reopen_err = None;
                        break;
                    }
                    Err((r_err, retryable)) => {
                        if !retryable || retries >= self.max_retries {
                            return Err(r_err);
                        }
                        reopen_err = Some(r_err);
                        retries += 1;
                    }
                }
            }
            if let Some(final_err) = reopen_err {
                return Err(final_err);
            }
        }
    }
}

impl<F> ImapSource for ReconnectingImapSource<F>
where
    F: FnMut() -> Result<Box<dyn ImapSource + Send>>,
{
    fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
        self.call_with_reconnect(None, |src| src.list_mailboxes())
    }

    fn examine_mailbox(&mut self, name: &str, role: FolderRole) -> Result<MailboxInfo> {
        self.call_with_reconnect(None, |src| src.examine_mailbox(name, role))
    }

    fn discover_uids(&mut self, mailbox: &MailboxInfo, min_uid: u32) -> Result<Vec<u32>> {
        let pin = (mailbox.name.as_str(), mailbox.role, mailbox.uid_validity);
        self.call_with_reconnect(Some(pin), |src| src.discover_uids(mailbox, min_uid))
    }

    fn scan_page(&mut self, mailbox: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
        let pin = (mailbox.name.as_str(), mailbox.role, mailbox.uid_validity);
        self.call_with_reconnect(Some(pin), |src| src.scan_page(mailbox, lo, hi))
    }

    fn scan_uids(&mut self, mailbox: &MailboxInfo, uids: &[u32]) -> Result<Vec<Header>> {
        let pin = (mailbox.name.as_str(), mailbox.role, mailbox.uid_validity);
        self.call_with_reconnect(Some(pin), |src| src.scan_uids(mailbox, uids))
    }

    fn scan_uid_batch(
        &mut self,
        mailbox: &MailboxInfo,
        uids: &[u32],
    ) -> Result<(Vec<Header>, Vec<u32>)> {
        let pin = (mailbox.name.as_str(), mailbox.role, mailbox.uid_validity);
        self.call_with_retry_budget(Some(pin), |src, can_reopen| {
            let page = src.scan_uid_batch(mailbox, uids)?;
            if can_reopen && !page.1.is_empty() {
                return Err(EmailError::Unreachable(
                    "message temporarily unavailable".into(),
                ));
            }
            Ok(page)
        })
    }

    fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
        let pin = reqs
            .first()
            .filter(|(first, _)| {
                reqs.iter()
                    .all(|(h, _)| h.location.mailbox == first.location.mailbox)
            })
            .map(|(h, _)| {
                (
                    h.location.mailbox.as_str(),
                    h.mailbox_role,
                    h.location.uid_validity,
                )
            });
        self.call_with_reconnect(pin, |src| src.fetch_texts(reqs))
    }

    fn retries_requests(&self) -> bool {
        self.inner
            .as_ref()
            .is_some_and(|src| src.retries_requests())
    }

    fn left_out(&self, header: &Header) -> bool {
        self.inner.as_ref().is_some_and(|src| src.left_out(header))
    }

    fn fetch_attachment(
        &mut self,
        header: &Header,
        part: &Part,
        max_encoded: usize,
        max_decoded: usize,
    ) -> Result<Option<Vec<u8>>> {
        let pin = (
            header.location.mailbox.as_str(),
            header.mailbox_role,
            header.location.uid_validity,
        );
        let mut interrupted = false;
        let result = self.call_with_reconnect(Some(pin), |src| {
            let result = src.fetch_attachment(header, part, max_encoded, max_decoded);
            interrupted |= result.is_err();
            result
        })?;
        // A reconnect repeats the same locations. After a move they can all
        // be stale until the next header scan discovers the new UID.
        if interrupted && result.is_none() {
            return Err(EmailError::Unreachable(
                "attachment fetch interrupted".into(),
            ));
        }
        Ok(result)
    }

    fn refresh_inline_attachments(&mut self, header: &mut Header, html: &str) -> Result<bool> {
        let mb_name = header.location.mailbox.clone();
        let pin = (
            mb_name.as_str(),
            header.mailbox_role,
            header.location.uid_validity,
        );
        self.call_with_reconnect(Some(pin), |src| {
            src.refresh_inline_attachments(header, html)
        })
    }

    fn verify_live_messages(
        &mut self,
        mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        folder_cap_active: bool,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        self.call_with_reconnect(None, |src| {
            src.verify_live_messages(mailboxes, tracked, folder_cap_active)
        })
    }

    fn verify_with_header_retries(
        &mut self,
        mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        folder_cap_active: bool,
        gaps: &BTreeSet<(String, u32, u32)>,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        self.call_with_reconnect(None, |src| {
            src.verify_with_header_retries(mailboxes, tracked, folder_cap_active, gaps)
        })
    }

    fn wire_audit(&self) -> WireAudit {
        let mut merged = self.prior_audit.clone();
        if let Some(src) = &self.inner {
            merged.merge_from(&src.wire_audit());
        }
        merged
    }

    fn logout(&mut self) -> Result<()> {
        if let Some(mut src) = self.inner.take() {
            let res = src.logout();
            self.prior_audit.merge_from(&src.wire_audit());
            res
        } else {
            Ok(())
        }
    }
}

/// Narrow, structurally read-only IMAP4rev1/rev2 client over any `Read + Write` stream.
pub struct ImapClient<S: Read + Write> {
    reader: BufReader<AuditedStream<S>>,
    audit: Arc<Mutex<WireAudit>>,
    tag_seq: u64,
    command_in_flight: bool,
    config: ImapConnectionConfig,
    caps: BTreeSet<String>,
    utf8_enabled: bool,
    uidonly_enabled: bool,
    namespaces: Namespaces,
    planned_folders: Vec<ListedFolder>,
    trash_folders: Vec<String>,
    inferred_trash: bool,
    spam_folders: Vec<String>,
    verification_only: Vec<(String, FolderRole)>,
    examined: Option<MailboxInfo>,
}

pub type TlsImapStream = StreamOwned<ClientConnection, TcpStream>;

impl ImapClient<TlsImapStream> {
    /// Connect over implicit TLS to `imap.gmail.com:993` with a Gmail app password.
    pub fn connect_gmail(email: &str, app_password: &str) -> Result<Self> {
        let cfg = ImapConnectionConfig::gmail(email, app_password)?;
        Self::connect_config(&cfg)
    }

    /// Connect to any Gmail or general IMAP server using a validated [`ImapConnectionConfig`].
    /// Supports implicit TLS (port 993) and `STARTTLS` (port 143 / 1143) with
    /// plaintext-injection defense and loopback-only custom CA / SHA-256 cert pinning.
    pub fn connect_config(cfg: &ImapConnectionConfig) -> Result<Self> {
        let tcp = dial_tcp(&cfg.host, cfg.port)?;
        let (tls_config, fp_slot) = tls::build_tls_config(cfg)?;
        let server_name = ServerName::try_from(cfg.host.clone())
            .map_err(|e| EmailError::TlsFailed(e.to_string()))?;

        match cfg.tls_mode {
            TlsMode::ImplicitTls => {
                let conn = ClientConnection::new(tls_config, server_name)
                    .map_err(|e| EmailError::TlsFailed(e.to_string()))?;
                let mut tls = StreamOwned::new(conn, tcp);
                tls.conn
                    .complete_io(&mut tls.sock)
                    .map_err(|e| tls::map_tls_io_error(e, &cfg.host, &fp_slot))?;
                Self::from_stream_with_config(tls, cfg.clone())
            }
            TlsMode::StartTls => {
                let (tcp_stream, pre_audit, tag_seq) = perform_starttls_negotiation(tcp)?;
                let conn = ClientConnection::new(tls_config, server_name)
                    .map_err(|e| EmailError::TlsFailed(e.to_string()))?;
                let mut tls = StreamOwned::new(conn, tcp_stream);
                tls.conn
                    .complete_io(&mut tls.sock)
                    .map_err(|e| tls::map_tls_io_error(e, &cfg.host, &fp_slot))?;
                Self::from_post_starttls_stream(tls, cfg.clone(), pre_audit, tag_seq)
            }
        }
    }
}

fn dial_tcp(host: &str, port: u16) -> Result<TcpStream> {
    let mut addrs = (host, port)
        .to_socket_addrs()
        .map_err(|e| EmailError::Unreachable(e.to_string()))?;
    let mut last_err = None;
    let mut connected = None;
    for addr in addrs.by_ref() {
        match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            Ok(stream) => {
                connected = Some(stream);
                break;
            }
            Err(e) => last_err = Some(e),
        }
    }
    let tcp = connected.ok_or_else(|| {
        EmailError::Unreachable(
            last_err
                .map(|e| e.to_string())
                .unwrap_or_else(|| format!("no addresses resolved for {host}:{port}")),
        )
    })?;
    tcp.set_read_timeout(Some(IO_TIMEOUT))
        .map_err(|e| EmailError::Unreachable(e.to_string()))?;
    tcp.set_write_timeout(Some(IO_TIMEOUT))
        .map_err(|e| EmailError::Unreachable(e.to_string()))?;
    Ok(tcp)
}

/// Run the pre-TLS greeting, `CAPABILITY`, and `STARTTLS` upgrade over a
/// temporary [`AuditedStream`], enforcing CVE-2021-33560 zero trailing buffered
/// plaintext bytes before returning the raw stream for `rustls` handshake.
fn perform_starttls_negotiation<S: Read + Write>(
    stream: S,
) -> Result<(S, Arc<Mutex<WireAudit>>, u64)> {
    let (audited, audit) = AuditedStream::new(stream);
    let mut reader = BufReader::new(audited);
    let mut tag_seq = 0u64;

    let mut remaining = usize::MAX;
    let greeting = read_frame_from(&mut reader, &mut remaining, MAX_LITERAL_BYTES)?;
    let greeting_text = greeting.head_str();
    if !greeting_text.to_ascii_uppercase().starts_with("* OK") {
        return Err(classify_imap_error(&greeting_text, ErrorContext::Greeting));
    }
    let mut caps = BTreeSet::new();
    parse_capabilities_from_line(&greeting_text, &mut caps);
    if !caps.contains("STARTTLS") {
        tag_seq += 1;
        let tag = format!("s{tag_seq}");
        write_raw_line(reader.get_mut(), &format!("{tag} CAPABILITY"))?;
        let resp = read_command_response(&mut reader, &tag, usize::MAX, MAX_LITERAL_BYTES)?;
        if resp.ok {
            for frame in &resp.untagged {
                parse_capabilities_from_line(&frame.head_str(), &mut caps);
            }
            parse_capabilities_from_line(&resp.status_line, &mut caps);
        }
    }
    if !caps.contains("STARTTLS") {
        return Err(EmailError::TlsFailed(
            "mail server does not advertise STARTTLS".into(),
        ));
    }

    tag_seq += 1;
    let tag = format!("s{tag_seq}");
    write_raw_line(reader.get_mut(), &format!("{tag} STARTTLS"))?;
    let resp = read_command_response(&mut reader, &tag, usize::MAX, MAX_LITERAL_BYTES)?;
    if !resp.ok {
        return Err(EmailError::TlsFailed(format!(
            "STARTTLS rejected by server: {}",
            resp.status_line
        )));
    }
    // CVE-2021-33560 defense: refuse any pre-TLS pipelined plaintext trailing
    // bytes buffered immediately after `STARTTLS OK\r\n`.
    if !reader.buffer().is_empty() {
        return Err(EmailError::TlsFailed(
            "STARTTLS plaintext injection detected (trailing bytes before TLS handshake)".into(),
        ));
    }

    let inner = reader.into_inner().into_inner();
    Ok((inner, audit, tag_seq))
}

impl<S: Read + Write> ImapClient<S> {
    /// Authenticate and prepare a read-only Gmail session over an already-connected
    /// stream (primarily used by unit tests and mock servers).
    pub fn from_stream(stream: S, email: &str, app_password: &str) -> Result<Self> {
        let cfg = ImapConnectionConfig {
            provider: crate::store::PROVIDER_GMAIL.to_owned(),
            account: email.trim().to_owned(),
            account_subject: None,
            username: email.trim().to_owned(),
            password: app_password.to_owned(),
            auth_mode: AuthMode::Password,
            oauth_access_token: None,
            oauth_provider_id: None,
            oauth_issuer: None,
            host: GMAIL_IMAP_HOST.to_owned(),
            port: GMAIL_IMAP_PORT,
            tls_mode: TlsMode::ImplicitTls,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        };
        Self::from_stream_with_config(stream, cfg)
    }

    /// Authenticate and prepare a read-only session over an already-TLS stream.
    pub fn from_stream_with_config(stream: S, config: ImapConnectionConfig) -> Result<Self> {
        let (audited, audit) = AuditedStream::new(stream);
        let mut client = Self {
            reader: BufReader::new(audited),
            audit,
            tag_seq: 0,
            command_in_flight: false,
            config,
            caps: BTreeSet::new(),
            utf8_enabled: false,
            uidonly_enabled: false,
            namespaces: Namespaces::default(),
            planned_folders: Vec::new(),
            trash_folders: Vec::new(),
            inferred_trash: false,
            spam_folders: Vec::new(),
            verification_only: Vec::new(),
            examined: None,
        };
        let greeting = client.read_response_frame()?;
        let greeting_text = greeting.head_str();
        if !greeting_text.to_ascii_uppercase().starts_with("* OK") {
            return Err(classify_imap_error(&greeting_text, ErrorContext::Greeting));
        }
        parse_capabilities_from_line(&greeting_text, &mut client.caps);
        client.bootstrap_authenticated_session()?;
        Ok(client)
    }

    /// Continue a session right after a verified `STARTTLS` upgrade: discards all
    /// pre-TLS capabilities and queries fresh post-TLS `CAPABILITY` before auth.
    fn from_post_starttls_stream(
        stream: S,
        config: ImapConnectionConfig,
        audit: Arc<Mutex<WireAudit>>,
        tag_seq: u64,
    ) -> Result<Self> {
        let audited = AuditedStream::with_audit(stream, Arc::clone(&audit));
        let mut client = Self {
            reader: BufReader::new(audited),
            audit,
            tag_seq,
            command_in_flight: false,
            config,
            caps: BTreeSet::new(),
            utf8_enabled: false,
            uidonly_enabled: false,
            namespaces: Namespaces::default(),
            planned_folders: Vec::new(),
            trash_folders: Vec::new(),
            inferred_trash: false,
            spam_folders: Vec::new(),
            verification_only: Vec::new(),
            examined: None,
        };
        client.bootstrap_authenticated_session()?;
        Ok(client)
    }

    fn bootstrap_authenticated_session(&mut self) -> Result<()> {
        // Always ensure we have fresh pre-auth capabilities (especially after STARTTLS).
        if self.caps.is_empty() {
            self.refresh_capabilities_best_effort()?;
        }

        // Authenticate using the capability-appropriate SASL or LOGIN ladder.
        self.authenticate()?;

        // Always refresh post-auth capabilities: servers hide extensions before login
        // (e.g. Comcast Dovecot, Cyrus) and load-balanced nodes can differ.
        self.refresh_capabilities_best_effort()?;

        // RFC 2971 ID: required by NetEase (163.com/126.com) before EXAMINE/SELECT.
        if self.has_cap("ID") && !self.config.is_gmail() {
            let _ = self.run_command("ID (\"name\" \"solstone\" \"version\" \"2\")");
        }

        // RFC 5161 ENABLE: negotiate UTF8=ACCEPT (avoids mUTF-7) and Yahoo's
        // UIDONLY (only when PARTIAL is also advertised so paged UID discovery works).
        let mut to_enable = Vec::new();
        if self.has_cap("ENABLE") {
            if self.has_cap("UTF8=ACCEPT") && !self.config.is_gmail() {
                to_enable.push("UTF8=ACCEPT");
            }
            if self.has_cap("UIDONLY") && self.has_cap("PARTIAL") && !self.config.is_gmail() {
                to_enable.push("UIDONLY");
            }
        }
        if !to_enable.is_empty()
            && let Ok(resp) = self.run_command(&format!("ENABLE {}", to_enable.join(" ")))
            && resp.ok
        {
            for frame in &resp.untagged {
                let upper = frame.head_str().to_ascii_uppercase();
                if let Some(rest) = upper.strip_prefix("* ENABLED") {
                    for tok in rest.split_whitespace() {
                        if tok == "UTF8=ACCEPT" {
                            self.utf8_enabled = true;
                        } else if tok == "UIDONLY" {
                            self.uidonly_enabled = true;
                        }
                    }
                }
            }
        }

        // RFC 2342 NAMESPACE: isolate personal folders from shared/team mailboxes.
        if self.has_cap("NAMESPACE") && !self.config.is_gmail() {
            self.query_namespace_best_effort()?;
        }

        // Discover and plan mailboxes immediately so connect verifies mailbox reachability.
        let plan = self.discover_planned_folders()?;
        self.planned_folders = plan;

        // On Gmail, immediately EXAMINE `\All` so connect verifies read-only access upfront.
        if let Some(first) = self.planned_folders.first().cloned() {
            self.examine_mailbox(&first.wire_name, first.role)?;
        }
        Ok(())
    }

    #[must_use]
    fn has_cap(&self, name: &str) -> bool {
        self.caps.contains(&name.to_ascii_uppercase())
    }

    /// Each message has an `EMAILID` that SEARCH can find.
    fn has_email_ids(&self) -> bool {
        self.has_cap("OBJECTID") || self.has_cap("OBJECTID+")
    }

    fn is_gmail_ext(&self) -> bool {
        self.has_cap("X-GM-EXT-1") || self.config.is_gmail()
    }

    fn refresh_capabilities_best_effort(&mut self) -> Result<()> {
        let resp = self.run_command("CAPABILITY")?;
        if resp.ok {
            let mut fresh = BTreeSet::new();
            for frame in &resp.untagged {
                parse_capabilities_from_line(&frame.head_str(), &mut fresh);
            }
            parse_capabilities_from_line(&resp.status_line, &mut fresh);
            if !fresh.is_empty() {
                self.caps = fresh;
            }
        }
        Ok(())
    }

    fn authenticate(&mut self) -> Result<()> {
        if self.config.auth_mode.is_oauth() || self.config.oauth_access_token.is_some() {
            let token = self
                .config
                .oauth_access_token
                .as_deref()
                .filter(|t| !t.is_empty())
                .ok_or(EmailError::OAuthRequired)?
                .to_owned();
            return self.authenticate_oauth(&token);
        }

        let login_disabled = self.has_cap("LOGINDISABLED");
        let has_plain = self.has_cap("AUTH=PLAIN");
        let has_login_sasl = self.has_cap("AUTH=LOGIN");
        let has_oauth = self.has_cap("AUTH=XOAUTH2") || self.has_cap("AUTH=OAUTHBEARER");

        if login_disabled && !has_plain && !has_login_sasl {
            if has_oauth {
                return Err(EmailError::OAuthRequired);
            }
            return Err(EmailError::TlsFailed(
                "server disabled LOGIN and advertises no supported password mechanism".into(),
            ));
        }

        // Prefer two-step AUTHENTICATE PLAIN when advertised (works universally
        // without SASL-IR on Dovecot, Cyrus/Fastmail, GMX, WEB.DE, Yandex, and
        // cleanly carries UTF-8, hyphens, quotes, and spaces).
        if has_plain {
            match self.authenticate_plain() {
                Ok(()) => return Ok(()),
                Err(EmailError::Protocol(_)) if !login_disabled => {
                    // Fall through to LOGIN if server answered BAD to AUTHENTICATE PLAIN.
                }
                Err(err) => return Err(err),
            }
        }

        if has_login_sasl && (login_disabled || !is_plain_ascii_quotable(&self.config.password)) {
            return self.authenticate_login_sasl();
        }

        if login_disabled {
            return Err(EmailError::AuthFailed);
        }

        self.login_command()
    }

    fn authenticate_oauth(&mut self, access_token: &str) -> Result<()> {
        if self.command_in_flight {
            return Err(EmailError::Unreachable(
                "IMAP connection needs to be reopened".into(),
            ));
        }
        let has_oauthbearer = self.has_cap("AUTH=OAUTHBEARER");
        let has_xoauth2 = self.has_cap("AUTH=XOAUTH2");
        let (mech, payload_b64, error_dismissal) = if has_oauthbearer {
            (
                "OAUTHBEARER",
                build_oauthbearer_sasl(
                    &self.config.username,
                    &self.config.host,
                    self.config.port,
                    access_token,
                ),
                "AQ==",
            )
        } else if has_xoauth2 {
            (
                "XOAUTH2",
                build_xoauth2_sasl(&self.config.username, access_token),
                "",
            )
        } else {
            return Err(EmailError::AuthFailed);
        };

        let use_sasl_ir = self.has_cap("SASL-IR");
        self.command_in_flight = true;
        let tag = self.next_tag();
        if use_sasl_ir {
            self.write_line(&format!("{tag} AUTHENTICATE {mech} {payload_b64}"))?;
        } else {
            self.write_line(&format!("{tag} AUTHENTICATE {mech}"))?;
        }

        let tag_prefix = format!("{tag} ");
        let mut remaining = usize::MAX;
        let mut payload_sent = use_sasl_ir;
        let mut dismissed_error = false;
        let mut untagged: Vec<String> = Vec::new();
        loop {
            let frame = self.read_bounded_frame(&mut remaining, MAX_LITERAL_BYTES)?;
            let head = frame.head_str();
            if head.starts_with('+') {
                if !payload_sent {
                    self.write_line(&payload_b64)?;
                    payload_sent = true;
                } else if !dismissed_error {
                    // RFC 7628 §3.2.2 (OAUTHBEARER) requires `\x01` (`AQ==`),
                    // XOAUTH2 requires an empty line, to elicit the tagged `NO`.
                    self.write_line(error_dismissal)?;
                    dismissed_error = true;
                } else {
                    self.write_line("*")?;
                }
                continue;
            }
            if let Some(rest) = head.strip_prefix(&tag_prefix) {
                self.reader.get_mut().finish_sasl();
                self.command_in_flight = false;
                if rest.to_ascii_uppercase().starts_with("OK") {
                    parse_capabilities_from_line(rest, &mut self.caps);
                    for u in &untagged {
                        parse_capabilities_from_line(u, &mut self.caps);
                    }
                    return Ok(());
                }
                let classified = classify_imap_error(rest, ErrorContext::Auth);
                return Err(match classified {
                    EmailError::RateLimited(_) | EmailError::ImapDisabled => classified,
                    _ => EmailError::AuthFailed,
                });
            }
            untagged.push(head.to_owned());
        }
    }

    fn authenticate_plain(&mut self) -> Result<()> {
        if self.command_in_flight {
            return Err(EmailError::Unreachable(
                "IMAP connection needs to be reopened".into(),
            ));
        }
        self.command_in_flight = true;
        let tag = self.next_tag();
        self.write_line(&format!("{tag} AUTHENTICATE PLAIN"))?;

        let mut remaining = usize::MAX;
        let tag_prefix = format!("{tag} ");
        loop {
            let frame = self.read_bounded_frame(&mut remaining, MAX_LITERAL_BYTES)?;
            let head = frame.head_str();
            if head.starts_with('+') {
                break;
            }
            if let Some(rest) = head.strip_prefix(&tag_prefix) {
                self.reader.get_mut().finish_sasl();
                self.command_in_flight = false;
                if rest.to_ascii_uppercase().starts_with("OK") {
                    parse_capabilities_from_line(rest, &mut self.caps);
                    return Ok(());
                }
                return Err(classify_imap_error(rest, ErrorContext::Auth));
            }
        }

        let mut sasl_raw =
            Vec::with_capacity(self.config.username.len() + self.config.password.len() + 2);
        sasl_raw.push(0);
        sasl_raw.extend_from_slice(self.config.username.as_bytes());
        sasl_raw.push(0);
        sasl_raw.extend_from_slice(self.config.password.as_bytes());
        let encoded = base64_encode_standard(&sasl_raw);
        self.write_line(&encoded)?;

        let resp = read_command_response(&mut self.reader, &tag, usize::MAX, MAX_LITERAL_BYTES)?;
        self.reader.get_mut().finish_sasl();
        self.command_in_flight = false;
        if !resp.ok {
            return Err(classify_imap_error(&resp.status_line, ErrorContext::Auth));
        }
        parse_capabilities_from_line(&resp.status_line, &mut self.caps);
        for frame in &resp.untagged {
            parse_capabilities_from_line(&frame.head_str(), &mut self.caps);
        }
        Ok(())
    }

    fn authenticate_login_sasl(&mut self) -> Result<()> {
        if self.command_in_flight {
            return Err(EmailError::Unreachable(
                "IMAP connection needs to be reopened".into(),
            ));
        }
        self.command_in_flight = true;
        let tag = self.next_tag();
        self.write_line(&format!("{tag} AUTHENTICATE LOGIN"))?;

        let steps = [
            base64_encode_standard(self.config.username.as_bytes()),
            base64_encode_standard(self.config.password.as_bytes()),
        ];
        let tag_prefix = format!("{tag} ");
        for payload in steps {
            let mut remaining = usize::MAX;
            loop {
                let frame = self.read_bounded_frame(&mut remaining, MAX_LITERAL_BYTES)?;
                let head = frame.head_str();
                if head.starts_with('+') {
                    self.write_line(&payload)?;
                    break;
                }
                if let Some(rest) = head.strip_prefix(&tag_prefix) {
                    self.reader.get_mut().finish_sasl();
                    self.command_in_flight = false;
                    if rest.to_ascii_uppercase().starts_with("OK") {
                        parse_capabilities_from_line(rest, &mut self.caps);
                        return Ok(());
                    }
                    return Err(classify_imap_error(rest, ErrorContext::Auth));
                }
            }
        }

        let resp = read_command_response(&mut self.reader, &tag, usize::MAX, MAX_LITERAL_BYTES)?;
        self.reader.get_mut().finish_sasl();
        self.command_in_flight = false;
        if !resp.ok {
            return Err(classify_imap_error(&resp.status_line, ErrorContext::Auth));
        }
        parse_capabilities_from_line(&resp.status_line, &mut self.caps);
        Ok(())
    }

    fn login_command(&mut self) -> Result<()> {
        let user = self.config.username.clone();
        let pass = self.config.password.clone();
        if is_plain_ascii_quotable(&user) && is_plain_ascii_quotable(&pass) {
            let cmd = format!("LOGIN {} {}", imap_quote(&user), imap_quote(&pass));
            let resp = self.run_command(&cmd)?;
            if !resp.ok {
                return Err(classify_imap_error(&resp.status_line, ErrorContext::Auth));
            }
            parse_capabilities_from_line(&resp.status_line, &mut self.caps);
            for frame in &resp.untagged {
                parse_capabilities_from_line(&frame.head_str(), &mut self.caps);
            }
            return Ok(());
        }

        // Non-ASCII or literal-requiring LOGIN using RFC 3501 synchronizing
        // literals (or non-synchronizing `{N+}` when LITERAL+/LITERAL- is advertised).
        if self.command_in_flight {
            return Err(EmailError::Unreachable(
                "IMAP connection needs to be reopened".into(),
            ));
        }
        self.command_in_flight = true;
        let tag = self.next_tag();
        let non_sync = self.has_cap("LITERAL+")
            || (self.has_cap("LITERAL-") && user.len() <= 4096 && pass.len() <= 4096);
        let plus = if non_sync { "+" } else { "" };

        self.write_line(&format!("{tag} LOGIN {{{}{plus}}}", user.len()))?;
        if !non_sync {
            self.wait_for_continuation(&tag)?;
        }
        {
            let inner = self.reader.get_mut();
            inner
                .write_all(user.as_bytes())
                .map_err(map_transport_error)?;
            inner
                .write_all(format!(" {{{}{plus}}}\r\n", pass.len()).as_bytes())
                .map_err(map_transport_error)?;
            inner.flush().map_err(map_transport_error)?;
        }
        if !non_sync {
            self.wait_for_continuation(&tag)?;
        }
        {
            let inner = self.reader.get_mut();
            inner
                .write_all(pass.as_bytes())
                .map_err(map_transport_error)?;
            inner.write_all(b"\r\n").map_err(map_transport_error)?;
            inner.flush().map_err(map_transport_error)?;
        }

        let resp = read_command_response(&mut self.reader, &tag, usize::MAX, MAX_LITERAL_BYTES)?;
        self.command_in_flight = false;
        if !resp.ok {
            return Err(classify_imap_error(&resp.status_line, ErrorContext::Auth));
        }
        parse_capabilities_from_line(&resp.status_line, &mut self.caps);
        Ok(())
    }

    fn wait_for_continuation(&mut self, tag: &str) -> Result<()> {
        let tag_prefix = format!("{tag} ");
        let mut remaining = usize::MAX;
        loop {
            let frame = self.read_bounded_frame(&mut remaining, MAX_LITERAL_BYTES)?;
            let head = frame.head_str();
            if head.starts_with('+') {
                return Ok(());
            }
            if let Some(rest) = head.strip_prefix(&tag_prefix) {
                self.command_in_flight = false;
                return Err(classify_imap_error(rest, ErrorContext::Auth));
            }
        }
    }

    fn query_namespace_best_effort(&mut self) -> Result<()> {
        let resp = self.run_command("NAMESPACE")?;
        if !resp.ok {
            return Ok(());
        }
        for frame in &resp.untagged {
            if let Some(ns) = parse_namespace_frame(frame) {
                self.namespaces = ns;
                break;
            }
        }
        Ok(())
    }

    fn discover_planned_folders(&mut self) -> Result<Vec<ListedFolder>> {
        let mut raw_by_name: BTreeMap<String, RawListedFolder> = BTreeMap::new();

        if self.config.is_gmail() {
            let resp = self.run_command("LIST \"\" \"*\"")?;
            if !resp.ok {
                return Err(classify_imap_error(
                    &resp.status_line,
                    ErrorContext::General,
                ));
            }
            collect_list_and_status_frames(&resp.untagged, &mut raw_by_name);
            let mut classified = classify_folders(
                raw_by_name.values().cloned().collect(),
                &Namespaces::default(),
                self.utf8_enabled,
                Some(&self.config.host),
                self.config.sent_folder_override.as_deref(),
            );
            if plan_scan_folders(&classified, true).is_err()
                && self.has_cap("XLIST")
                && let Ok(xresp) = self.run_command("XLIST \"\" \"*\"")
                && xresp.ok
            {
                collect_list_and_status_frames(&xresp.untagged, &mut raw_by_name);
                classified = classify_folders(
                    raw_by_name.into_values().collect(),
                    &Namespaces::default(),
                    self.utf8_enabled,
                    Some(&self.config.host),
                    self.config.sent_folder_override.as_deref(),
                );
            }
            self.record_special_folders(&classified);
            return plan_scan_folders(&classified, true);
        }

        // General IMAP: enumerate personal namespace(s), explicitly including
        // INBOX when personal prefixes are non-empty (e.g. `INBOX.`).
        let mut refs: Vec<String> = self
            .namespaces
            .personal
            .iter()
            .map(|n| n.prefix.clone())
            .collect();
        if refs.is_empty() {
            refs.push(String::new());
        }
        let need_explicit_inbox = refs.iter().all(|r| !r.is_empty());

        for prefix in &refs {
            self.run_list_with_fallback(prefix, "*", &mut raw_by_name)?;
        }
        if need_explicit_inbox && !raw_by_name.keys().any(|k| k.eq_ignore_ascii_case("INBOX")) {
            self.run_list_with_fallback("", "INBOX", &mut raw_by_name)?;
        }

        // If no `\Sent` attribute appeared and server advertises XLIST (Zoho, Yandex),
        // also query XLIST and merge its special-use flags.
        let has_sent_attr = raw_by_name
            .values()
            .any(|f| f.attrs.iter().any(|a| a.eq_ignore_ascii_case("\\Sent")));
        if !has_sent_attr && self.has_cap("XLIST") {
            for prefix in &refs {
                let cmd = format!("XLIST {} \"*\"", imap_quote(prefix));
                if let Ok(xresp) = self.run_command(&cmd)
                    && xresp.ok
                {
                    collect_list_and_status_frames(&xresp.untagged, &mut raw_by_name);
                }
            }
        }

        let classified = classify_folders(
            raw_by_name.into_values().collect(),
            &self.namespaces,
            self.utf8_enabled,
            Some(&self.config.host),
            self.config.sent_folder_override.as_deref(),
        );
        self.record_special_folders(&classified);
        plan_scan_folders(&classified, false)
    }

    fn record_special_folders(&mut self, classified: &[ListedFolder]) {
        // Names such as Bin or Notes can belong to ordinary personal
        // folders. Check moves there without expanding the import plan.
        self.inferred_trash = !self.config.is_gmail()
            && !classified.iter().any(|f| {
                f.selectable
                    && f.role == FolderRole::Trash
                    && f.role_source == crate::folders::RoleSource::SpecialUse
            });
        let check_as_trash = |f: &ListedFolder| {
            f.role == FolderRole::Trash
                && (self.config.is_gmail()
                    || self.inferred_trash
                    || f.role_source == crate::folders::RoleSource::SpecialUse)
        };
        self.verification_only = classified
            .iter()
            .filter(|f| {
                f.selectable
                    && !check_as_trash(f)
                    && matches!(
                        f.role,
                        FolderRole::Trash
                            | FolderRole::Drafts
                            | FolderRole::NonMail
                            | FolderRole::All
                            | FolderRole::Important
                            | FolderRole::Flagged
                    )
            })
            .map(|f| (f.wire_name.clone(), f.role))
            .collect();
        self.trash_folders = classified
            .iter()
            .filter(|f| f.selectable && check_as_trash(f))
            .map(|f| f.wire_name.clone())
            .collect();
        self.spam_folders = classified
            .iter()
            .filter(|f| f.selectable && f.role == FolderRole::Junk)
            .map(|f| f.wire_name.clone())
            .collect();
    }

    /// Issue `LIST` with ImapFlow's staged fallback ladder, ALWAYS requesting
    /// `SPECIAL-USE` inside `RETURN (...)` so servers like Dovecot 2.4 never
    /// strip `\Sent`/`\Drafts`/`\Trash`/`\Junk` when `LIST-STATUS` is active.
    fn run_list_with_fallback(
        &mut self,
        prefix: &str,
        pattern: &str,
        out: &mut BTreeMap<String, RawListedFolder>,
    ) -> Result<()> {
        let q_prefix = imap_quote(prefix);
        let q_pattern = imap_quote(pattern);
        let use_extended = self.has_cap("LIST-EXTENDED") || self.has_cap("IMAP4REV2");
        let use_special_use = self.has_cap("SPECIAL-USE") || self.has_cap("IMAP4REV2");
        let use_list_status = self.has_cap("LIST-STATUS") || self.has_cap("IMAP4REV2");

        let mut candidates = Vec::new();
        if use_extended && use_special_use && use_list_status {
            candidates.push(format!(
                "LIST {q_prefix} {q_pattern} RETURN (SPECIAL-USE STATUS (MESSAGES UIDVALIDITY UIDNEXT))"
            ));
        }
        if use_extended && use_special_use {
            candidates.push(format!("LIST {q_prefix} {q_pattern} RETURN (SPECIAL-USE)"));
        }
        candidates.push(format!("LIST {q_prefix} {q_pattern}"));

        for (idx, cmd) in candidates.iter().enumerate() {
            let resp = self.run_command(cmd)?;
            if resp.ok {
                collect_list_and_status_frames(&resp.untagged, out);
                return Ok(());
            }
            let is_bad = resp.status_line.to_ascii_uppercase().starts_with("BAD");
            if !is_bad || idx + 1 == candidates.len() {
                return Err(classify_imap_error(
                    &resp.status_line,
                    ErrorContext::General,
                ));
            }
        }
        Ok(())
    }

    fn next_tag(&mut self) -> String {
        self.tag_seq += 1;
        format!("s{}", self.tag_seq)
    }

    fn write_line(&mut self, line: &str) -> Result<()> {
        write_raw_line(self.reader.get_mut(), line)
    }

    fn read_response_frame(&mut self) -> Result<ResponseFrame> {
        let mut remaining = usize::MAX;
        self.read_bounded_frame(&mut remaining, MAX_LITERAL_BYTES)
    }

    fn read_bounded_frame(
        &mut self,
        remaining: &mut usize,
        max_literal: usize,
    ) -> Result<ResponseFrame> {
        read_frame_from(&mut self.reader, remaining, max_literal)
    }

    fn run_command(&mut self, command: &str) -> Result<CommandResponse> {
        self.run_bounded_command(command, usize::MAX, MAX_LITERAL_BYTES)
    }

    fn run_bounded_command(
        &mut self,
        command: &str,
        remaining: usize,
        max_literal: usize,
    ) -> Result<CommandResponse> {
        if self.command_in_flight {
            return Err(EmailError::Unreachable(
                "IMAP connection needs to be reopened".into(),
            ));
        }
        self.command_in_flight = true;
        let tag = self.next_tag();
        self.write_line(&format!("{tag} {command}"))?;
        let resp = read_command_response(&mut self.reader, &tag, remaining, max_literal)?;
        self.command_in_flight = false;
        Ok(resp)
    }

    fn ensure_examined(&mut self, mailbox: &MailboxInfo) -> Result<MailboxInfo> {
        if let Some(cur) = &self.examined
            && cur.name == mailbox.name
        {
            return Ok(cur.clone());
        }
        self.examine_mailbox(&mailbox.name, mailbox.role)
    }

    fn scan_uid_set_raw(
        &mut self,
        mb: &MailboxInfo,
        uids: &str,
        requested: impl Fn(u32) -> bool,
        unavailable: Option<&mut Vec<u32>>,
    ) -> Result<Vec<Header>> {
        self.ensure_examined(mb)?;
        let fields = headers::SCAN_FIELDS.join(" ");
        let mut fetch_attrs = String::from("UID FLAGS INTERNALDATE RFC822.SIZE");
        if self.is_gmail_ext() {
            fetch_attrs.push_str(" X-GM-MSGID X-GM-THRID X-GM-LABELS");
        } else if self.has_cap("OBJECTID") {
            fetch_attrs.push_str(" EMAILID THREADID");
        } else if self.has_cap("OBJECTID+") {
            fetch_attrs.push_str(" OBJECTID");
        }
        fetch_attrs.push_str(&format!(
            " BODYSTRUCTURE BODY.PEEK[HEADER.FIELDS ({fields})]"
        ));

        let cmd = format!("UID FETCH {uids} ({fetch_attrs})");
        let resp = self.run_command(&cmd)?;
        if !resp.ok {
            if let Some(gaps) = unavailable
                && !self.config.is_gmail()
                && let Ok(single) = uids.parse::<u32>()
                && extract_response_code(&resp.status_line).as_deref() == Some("UNAVAILABLE")
            {
                gaps.push(single);
                return Ok(Vec::new());
            }
            return Err(classify_imap_error(
                &resp.status_line,
                ErrorContext::General,
            ));
        }
        let mut out = Vec::new();
        for frame in &resp.untagged {
            let Some((uid_hint, items)) = parse_fetch_items(frame) else {
                continue;
            };
            let Some(uid) = find_u32(&items, "UID").or(uid_hint) else {
                continue;
            };
            if !requested(uid) {
                continue;
            }
            let mut h = Header {
                location: Location {
                    mailbox: mb.name.clone(),
                    uid_validity: mb.uid_validity,
                    uid,
                },
                mailbox_role: mb.role,
                ..Header::default()
            };
            if let Some(flags) = find_list(&items, "FLAGS") {
                h.flags = flags.iter().filter_map(ImapVal::as_string_lossy).collect();
            }
            if let Some(idate) = find_str(&items, "INTERNALDATE") {
                h.internal_date_ms = parse_internaldate_ms(&idate);
            }
            if let Some(sz) = find_u64(&items, "RFC822.SIZE") {
                h.size = sz;
            }
            if let Some(mid) = find_str(&items, "X-GM-MSGID") {
                h.gm_msgid = Some(mid);
            }
            if let Some(tid) = find_str(&items, "X-GM-THRID") {
                h.gm_thrid = Some(tid);
            }
            if let Some(labels) = find_list(&items, "X-GM-LABELS") {
                h.labels = labels.iter().filter_map(ImapVal::as_string_lossy).collect();
            }
            if let Some(eid) = object_id(&items, "EMAILID") {
                h.email_id = Some(eid);
            }
            if let Some(thrid) = object_id(&items, "THREADID") {
                h.thread_id = Some(thrid);
            }
            if let Some(bs) = find_value(&items, "BODYSTRUCTURE") {
                h.tree = parse_bodystructure(bs, Vec::new());
                h.attachment_names_checked = true;
            }
            if let Some(raw_hdr) = find_body_header_bytes(&items) {
                headers::fill_from_raw_headers(&mut h, raw_hdr);
            }
            h.key = h.compute_stable_key();
            out.push(h);
        }
        // Always sort ascending (handles Yahoo/AOL descending UID response order).
        out.sort_by_key(|h| h.location.uid);
        Ok(out)
    }

    fn verify_attachment_identity(
        &mut self,
        header: &Header,
        uid: u32,
        overhead: usize,
    ) -> Result<Option<AttachmentVerifyMode>> {
        if self.is_gmail_ext()
            && let Some(gm_id) = header.gm_msgid.as_deref()
        {
            let resp = self.run_bounded_command(
                &format!("UID FETCH {uid} (UID X-GM-MSGID)"),
                overhead,
                overhead,
            )?;
            if !resp.ok {
                return Err(classify_imap_error(
                    &resp.status_line,
                    ErrorContext::General,
                ));
            }
            let ok = resp
                .untagged
                .iter()
                .filter_map(parse_fetch_items)
                .any(|(hint, items)| {
                    find_u32(&items, "UID").or(hint) == Some(uid)
                        && find_str(&items, "X-GM-MSGID").as_deref() == Some(gm_id)
                });
            return Ok(ok.then(|| AttachmentVerifyMode::Gmail(gm_id.to_owned())));
        }

        if let Some(oid) = header.email_id.as_deref() {
            let item_name = if self.has_cap("OBJECTID") {
                Some("EMAILID")
            } else if self.has_cap("OBJECTID+") {
                Some("OBJECTID")
            } else {
                None
            };
            if let Some(item_name) = item_name {
                let resp = self.run_bounded_command(
                    &format!("UID FETCH {uid} (UID {item_name})"),
                    overhead,
                    overhead,
                )?;
                if !resp.ok {
                    return Err(classify_imap_error(
                        &resp.status_line,
                        ErrorContext::General,
                    ));
                }
                let ok = resp
                    .untagged
                    .iter()
                    .filter_map(parse_fetch_items)
                    .any(|(hint, items)| {
                        find_u32(&items, "UID").or(hint) == Some(uid)
                            && object_id(&items, "EMAILID").as_deref() == Some(oid)
                    });
                return Ok(ok.then(|| AttachmentVerifyMode::ObjectId(item_name, oid.to_owned())));
            }
        }

        // Standard IMAP fallback: verify UID + RFC822.SIZE + Message-ID header.
        let resp = self.run_bounded_command(
            &format!("UID FETCH {uid} (UID RFC822.SIZE BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)])"),
            overhead,
            overhead,
        )?;
        if !resp.ok {
            return Err(classify_imap_error(
                &resp.status_line,
                ErrorContext::General,
            ));
        }
        let ok = resp
            .untagged
            .iter()
            .filter_map(parse_fetch_items)
            .any(|(hint, items)| {
                if find_u32(&items, "UID").or(hint) != Some(uid) {
                    return false;
                }
                if header.size > 0
                    && let Some(sz) = find_u64(&items, "RFC822.SIZE")
                    && sz != header.size
                {
                    return false;
                }
                if let Some(expected_mid) = header.message_id.as_deref() {
                    let Some(raw) = find_body_header_bytes(&items) else {
                        return false;
                    };
                    let mut tmp = Header::default();
                    headers::fill_from_raw_headers(&mut tmp, raw);
                    return tmp
                        .message_id
                        .as_deref()
                        .is_some_and(|m| m.eq_ignore_ascii_case(expected_mid));
                }
                true
            });
        Ok(ok.then_some(AttachmentVerifyMode::Standard))
    }

    fn fetch_attachment_at_location(
        &mut self,
        header: &Header,
        loc: &Location,
        part: &Part,
        max_encoded: usize,
        max_decoded: usize,
    ) -> Result<Option<Vec<u8>>> {
        const BLOCK: usize = 256 * 1024;
        const OVERHEAD: usize = 64 * 1024;

        let effective_max = max_encoded.min(HARD_LIMIT);
        let max_decoded = max_decoded.min(HARD_LIMIT);
        if effective_max == 0
            || max_decoded == 0
            || part.path.is_empty()
            || part.path.contains(&0)
            || part.is_multipart()
        {
            return Err(EmailError::InvalidInput(
                "invalid attachment section or decoded budget".into(),
            ));
        }
        if part.size > effective_max as u64 {
            return Err(EmailError::InvalidInput(
                "attachment exceeds encoded budget".into(),
            ));
        }
        if loc.uid == 0 {
            return Ok(None);
        }

        let target_mb = MailboxInfo {
            name: loc.mailbox.clone(),
            uid_validity: loc.uid_validity,
            uid_next: 0,
            exists: 0,
            role: header.mailbox_role,
            is_gmail_all_mail: self.config.is_gmail(),
        };
        let examined = match self.ensure_examined(&target_mb) {
            Ok(mb) => mb,
            Err(EmailError::Protocol(msg))
                if extract_response_code(&msg).as_deref() == Some("SERVERBUG") =>
            {
                return Err(EmailError::Protocol(msg));
            }
            Err(EmailError::Protocol(_)) => return Ok(None),
            Err(err) => return Err(err),
        };
        if examined.uid_validity != loc.uid_validity {
            return Ok(None);
        }

        let Some(verify_mode) = self.verify_attachment_identity(header, loc.uid, OVERHEAD)? else {
            return Ok(None);
        };

        let section = part
            .path
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".");

        // Gmail X-GM-EXT-1 exact-size boundary verification (preserves strict Gmail guarantees).
        if let AttachmentVerifyMode::Gmail(ref gm_id) = verify_mode
            && part.size > 0
        {
            let length = usize::try_from(part.size).map_err(|_| {
                EmailError::InvalidInput("attachment exceeds encoded budget".into())
            })?;
            let mut bytes = Vec::with_capacity(length);
            while bytes.len() < length {
                let offset = bytes.len();
                let expected = BLOCK.min(length - offset);
                let count = expected + usize::from(offset + expected == length);
                let key = format!("BODY[{section}]<{offset}>");
                let cmd = format!(
                    "UID FETCH {} (UID X-GM-MSGID BODY.PEEK[{section}]<{offset}.{count}>)",
                    loc.uid
                );
                let reply = self.run_bounded_command(&cmd, count + OVERHEAD, count)?;
                if !reply.ok {
                    return Err(classify_imap_error(
                        &reply.status_line,
                        ErrorContext::General,
                    ));
                }
                let mut matched = false;
                for (hint, items) in reply.untagged.iter().filter_map(parse_fetch_items) {
                    if find_u32(&items, "UID").or(hint) != Some(loc.uid) {
                        continue;
                    }
                    if find_str(&items, "X-GM-MSGID").as_deref() != Some(gm_id.as_str()) {
                        continue;
                    }
                    let Some(value) = find_bytes(&items, &key) else {
                        continue;
                    };
                    if matched || value.len() != expected {
                        return Err(EmailError::Protocol(
                            "attachment range did not match its requested length".into(),
                        ));
                    }
                    bytes.extend_from_slice(value);
                    matched = true;
                }
                if !matched {
                    return Ok(None);
                }
            }
            return headers::decode_attachment_bytes(part.encoding.as_deref(), bytes, max_decoded)
                .map(Some);
        }

        // General IMAP resilient chunked/unchunked fetch:
        // tolerates +/-N BODYSTRUCTURE byte-size drift (Cyrus/Exchange) and
        // unchunked full-part replies (Exchange partial fetch bug) under a strict
        // independent `effective_max` byte cap.
        let mut bytes =
            Vec::with_capacity(usize::try_from(part.size).unwrap_or(0).min(effective_max));
        loop {
            let offset = bytes.len();
            if offset > effective_max {
                return Err(EmailError::InvalidInput(
                    "attachment exceeds encoded budget".into(),
                ));
            }
            let remaining_cap = effective_max - offset;
            // Request up to BLOCK bytes, or `remaining_cap + 1` at the cap boundary
            // so an oversized part is caught and refused without reading past the cap.
            let count = BLOCK.min(remaining_cap.saturating_add(1));
            if count == 0 {
                break;
            }
            let range_key = format!("BODY[{section}]<{offset}>");
            let unchunked_key = format!("BODY[{section}]");
            let extra_id_item = match &verify_mode {
                AttachmentVerifyMode::Gmail(_) => " X-GM-MSGID",
                AttachmentVerifyMode::ObjectId(item, _) => {
                    if *item == "EMAILID" {
                        " EMAILID"
                    } else {
                        " OBJECTID"
                    }
                }
                AttachmentVerifyMode::Standard => "",
            };
            let cmd = format!(
                "UID FETCH {} (UID{extra_id_item} BODY.PEEK[{section}]<{offset}.{count}>)",
                loc.uid
            );
            let max_lit = effective_max.max(count);
            let reply = self.run_bounded_command(&cmd, max_lit + OVERHEAD, max_lit)?;
            if !reply.ok {
                return Err(classify_imap_error(
                    &reply.status_line,
                    ErrorContext::General,
                ));
            }

            let mut chunk_val: Option<(Vec<u8>, bool)> = None;
            for (hint, items) in reply.untagged.iter().filter_map(parse_fetch_items) {
                if fetch_uid(hint, &items) != Some(loc.uid) {
                    continue;
                }
                match &verify_mode {
                    AttachmentVerifyMode::Gmail(gm)
                        if find_str(&items, "X-GM-MSGID").as_deref() != Some(gm.as_str()) =>
                    {
                        continue;
                    }
                    AttachmentVerifyMode::ObjectId(_, oid)
                        if object_id(&items, "EMAILID").as_deref() != Some(oid.as_str()) =>
                    {
                        continue;
                    }
                    _ => {}
                }
                if let Some(v) = find_bytes(&items, &range_key) {
                    chunk_val = Some((v.to_vec(), false));
                    break;
                }
                if offset == 0
                    && let Some(v) = find_bytes(&items, &unchunked_key)
                {
                    chunk_val = Some((v.to_vec(), true));
                    break;
                }
            }

            let Some((chunk, unchunked)) = chunk_val else {
                if offset == 0 {
                    return Ok(None);
                }
                return Err(EmailError::Unreachable(
                    "incomplete attachment range".into(),
                ));
            };
            if bytes.len().saturating_add(chunk.len()) > effective_max {
                return Err(EmailError::InvalidInput(
                    "attachment exceeds encoded budget".into(),
                ));
            }
            if chunk.is_empty() {
                if offset == 0 {
                    return Ok(None);
                }
                break;
            }
            bytes.extend_from_slice(&chunk);
            if unchunked || chunk.len() < count {
                break;
            }
        }

        if bytes.is_empty() {
            return Ok(None);
        }
        headers::decode_attachment_bytes(part.encoding.as_deref(), bytes, max_decoded).map(Some)
    }

    fn fetch_uid_liveness_gmail(&mut self, uids: &[u32]) -> Result<HashMap<u32, GmailLivenessRow>> {
        const LIVENESS_BATCH: usize = 500;
        let mut out = HashMap::new();
        for chunk in uids.chunks(LIVENESS_BATCH) {
            let set = compress_uid_set(chunk);
            let resp = self.run_command(&format!(
                "UID FETCH {set} (UID FLAGS X-GM-MSGID X-GM-LABELS)"
            ))?;
            if !resp.ok {
                return Err(classify_imap_error(
                    &resp.status_line,
                    ErrorContext::General,
                ));
            }
            for (hint, items) in resp.untagged.iter().filter_map(parse_fetch_items) {
                let Some(uid) = find_u32(&items, "UID").or(hint) else {
                    continue;
                };
                let gm_msgid = find_str(&items, "X-GM-MSGID");
                let flags = find_list(&items, "FLAGS")
                    .map(|l| l.iter().filter_map(ImapVal::as_string_lossy).collect())
                    .unwrap_or_default();
                let labels = find_list(&items, "X-GM-LABELS")
                    .map(|l| l.iter().filter_map(ImapVal::as_string_lossy).collect())
                    .unwrap_or_default();
                out.insert(
                    uid,
                    GmailLivenessRow {
                        gm_msgid,
                        flags,
                        labels,
                    },
                );
            }
        }
        Ok(out)
    }

    fn fetch_uid_liveness_general(
        &mut self,
        uids: &[u32],
        verify_id: bool,
    ) -> Result<HashMap<u32, GeneralLivenessRow>> {
        const LIVENESS_BATCH: usize = 500;
        let id_attr = if self.has_cap("OBJECTID") {
            Some("EMAILID")
        } else if self.has_cap("OBJECTID+") {
            Some("OBJECTID")
        } else {
            None
        };
        let mut out = HashMap::new();
        for chunk in uids.chunks(LIVENESS_BATCH) {
            let set = compress_uid_set(chunk);
            let mut attrs = match id_attr {
                Some(a) => format!("UID FLAGS {a}"),
                None => "UID FLAGS".to_owned(),
            };
            if verify_id {
                attrs.push_str(" BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)]");
            }
            let resp = self.run_command(&format!("UID FETCH {set} ({attrs})"))?;
            if !resp.ok {
                return Err(classify_imap_error(
                    &resp.status_line,
                    ErrorContext::General,
                ));
            }
            for (hint, items) in resp.untagged.iter().filter_map(parse_fetch_items) {
                let Some(uid) = fetch_uid(hint, &items) else {
                    if !verify_id {
                        return Err(EmailError::Protocol("ambiguous UID reply".into()));
                    }
                    continue;
                };
                if !chunk.contains(&uid) {
                    continue;
                }
                let flags = find_list(&items, "FLAGS").and_then(|l| {
                    l.iter()
                        .map(ImapVal::as_string_lossy)
                        .collect::<Option<Vec<_>>>()
                });
                let email_id = id_attr.and_then(|_| object_id(&items, "EMAILID"));
                let message_id = find_body_header_bytes(&items).and_then(|raw| {
                    let mut h = Header::default();
                    headers::fill_from_raw_headers(&mut h, raw);
                    h.message_id
                });
                out.insert(
                    uid,
                    GeneralLivenessRow {
                        incomplete: flags.is_none(),
                        email_id,
                        flags: flags.unwrap_or_default(),
                        message_id,
                    },
                );
            }
        }
        Ok(out)
    }

    fn uid_search_gm_msgid(&mut self, gm_msgid: &str) -> Result<Option<Vec<u32>>> {
        if gm_msgid.is_empty() || !gm_msgid.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(None);
        }
        let resp = self.run_command(&format!("UID SEARCH X-GM-MSGID {gm_msgid}"))?;
        if !resp.ok {
            return Ok(None);
        }
        Ok(Some(parse_search_uids(&resp.untagged)))
    }

    /// The UIDs found, and whether the search was by Message-ID.
    fn uid_search_general_item(
        &mut self,
        item: &TrackedMessage,
        gaps: &BTreeSet<(String, u32, u32)>,
    ) -> Result<Option<(Vec<u32>, bool)>> {
        let checked = |frames: &[ResponseFrame], examined: Option<&MailboxInfo>| {
            let uids = checked_search_uids(frames)?;
            if !gaps.is_empty() {
                let mb = examined?;
                if uids
                    .iter()
                    .any(|uid| gaps.contains(&(mb.name.clone(), mb.uid_validity, *uid)))
                {
                    return None;
                }
            }
            Some(uids)
        };
        if self.has_email_ids()
            && let Some(oid) = item.email_id.as_deref()
            && !oid.is_empty()
            && oid
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            let resp = self.run_command(&format!("UID SEARCH EMAILID {oid}"))?;
            if resp.ok {
                let uids = checked(&resp.untagged, self.examined.as_ref());
                return Ok(uids.map(|uids| (uids, false)));
            }
        }
        let Some(mid) = item
            .message_id
            .as_deref()
            .map(|s| s.trim().trim_matches(['<', '>']))
            .filter(|s| !s.is_empty())
        else {
            return Ok(None);
        };
        if !mid.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
            return Ok(None);
        }
        let resp =
            self.run_command(&format!("UID SEARCH HEADER MESSAGE-ID {}", imap_quote(mid)))?;
        if !resp.ok {
            return Ok(None);
        }
        let uids = checked(&resp.untagged, self.examined.as_ref());
        Ok(uids.map(|uids| (uids, true)))
    }

    /// Whether a Message-ID search that finds nothing in the open folder means
    /// the message isn't there. Some servers leave headers out of their search
    /// index (Stalwart by default) and answer every such search with nothing, so
    /// the search first has to find the newest message that has a Message-ID.
    fn message_id_miss_counts(&mut self, open: &MailboxInfo) -> Result<bool> {
        let recent = match open.uid_next {
            0 => "*".to_owned(),
            next => format!("{}:*", next.saturating_sub(50).max(1)),
        };
        let resp = self.run_command(&format!(
            "UID FETCH {recent} (UID BODY.PEEK[HEADER.FIELDS (MESSAGE-ID)])"
        ))?;
        let ids: BTreeMap<u32, String> = resp
            .untagged
            .iter()
            .filter_map(parse_fetch_items)
            .filter_map(|(hint, items)| {
                let mut h = Header::default();
                headers::fill_from_raw_headers(&mut h, find_body_header_bytes(&items)?);
                let mid = h.message_id.unwrap_or_default();
                let mid = mid.trim().trim_matches(['<', '>']).to_owned();
                Some((fetch_uid(hint, &items)?, mid))
            })
            .collect();
        // Anyone can choose a Message-ID. Skip one no header line could hold.
        let Some((uid, mid)) = ids.iter().rev().find(|(_, mid)| {
            (1..=998).contains(&mid.len()) && mid.bytes().all(|b| (0x20..=0x7e).contains(&b))
        }) else {
            // If nothing in the whole folder has one, the message isn't there.
            return Ok(resp.ok
                && u32::try_from(ids.len()) == Ok(open.exists)
                && ids.values().all(String::is_empty));
        };
        let resp =
            self.run_command(&format!("UID SEARCH HEADER MESSAGE-ID {}", imap_quote(mid)))?;
        Ok(resp.ok && checked_search_uids(&resp.untagged).is_some_and(|uids| uids.contains(uid)))
    }

    fn verify_live_messages_gmail(
        &mut self,
        mailbox: &MailboxInfo,
        tracked: &[TrackedMessage],
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        let mut statuses = HashMap::new();
        self.ensure_examined(mailbox)?;

        let mut uids_to_fetch: Vec<u32> = Vec::new();
        for item in tracked {
            if item.gm_msgid.is_some()
                && let Some(loc) = item.locations.iter().find(|l| {
                    l.uid > 0 && l.mailbox == mailbox.name && l.uid_validity == mailbox.uid_validity
                })
            {
                uids_to_fetch.push(loc.uid);
            }
        }
        uids_to_fetch.sort_unstable();
        uids_to_fetch.dedup();
        let fetched = if uids_to_fetch.is_empty() {
            HashMap::new()
        } else {
            self.fetch_uid_liveness_gmail(&uids_to_fetch)?
        };

        let mut missing_from_all_mail: Vec<&TrackedMessage> = Vec::new();
        for item in tracked {
            let Some(expected_mid) = item.gm_msgid.as_deref() else {
                statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                continue;
            };
            let matched = item.locations.iter().find_map(|loc| {
                if loc.mailbox == mailbox.name && loc.uid_validity == mailbox.uid_validity {
                    fetched
                        .get(&loc.uid)
                        .filter(|row| row.gm_msgid.as_deref() == Some(expected_mid))
                } else {
                    None
                }
            });
            if let Some(row) = matched {
                let in_trash_or_deleted =
                    row.labels.iter().any(|l| l.eq_ignore_ascii_case("\\Trash"))
                        || row
                            .flags
                            .iter()
                            .any(|f| f.eq_ignore_ascii_case("\\Deleted"));
                statuses.insert(
                    item.key.clone(),
                    if in_trash_or_deleted {
                        RemoteMessageStatus::InProviderTrash
                    } else {
                        RemoteMessageStatus::Live
                    },
                );
            } else {
                missing_from_all_mail.push(item);
            }
        }

        if missing_from_all_mail.is_empty() {
            return Ok(statuses);
        }

        let mut absent_from_all_mail: Vec<&TrackedMessage> = Vec::new();
        for item in missing_from_all_mail {
            let Some(gm_id) = item.gm_msgid.as_deref() else {
                statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                continue;
            };
            match self.uid_search_gm_msgid(gm_id)? {
                None => {
                    statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                }
                Some(uids) if !uids.is_empty() => {
                    let live_rows = self.fetch_uid_liveness_gmail(&uids)?;
                    let is_trash_or_deleted = !live_rows.is_empty()
                        && live_rows.values().all(|row| {
                            row.labels.iter().any(|l| l.eq_ignore_ascii_case("\\Trash"))
                                || row
                                    .flags
                                    .iter()
                                    .any(|f| f.eq_ignore_ascii_case("\\Deleted"))
                        });
                    statuses.insert(
                        item.key.clone(),
                        if is_trash_or_deleted {
                            RemoteMessageStatus::InProviderTrash
                        } else {
                            RemoteMessageStatus::Live
                        },
                    );
                }
                Some(_) => {
                    absent_from_all_mail.push(item);
                }
            }
        }

        if absent_from_all_mail.is_empty() {
            return Ok(statuses);
        }

        let mut remaining: Vec<&TrackedMessage> = absent_from_all_mail;
        let mut switched_folder = false;
        let mut trash_checked = false;
        let mut spam_checked = false;

        let check_folders_res: Result<()> = (|| {
            let trash_boxes = self.trash_folders.clone();
            if !trash_boxes.is_empty() {
                let mut all_ok = true;
                for trash_box in trash_boxes {
                    match self.examine_mailbox(&trash_box, FolderRole::Trash) {
                        Ok(trash_info) => {
                            switched_folder = true;
                            if crate::choice::detect_folder_cap(u64::from(trash_info.exists))
                                .is_some()
                            {
                                all_ok = false;
                            }
                            let mut next_remaining = Vec::new();
                            for item in remaining.drain(..) {
                                let Some(gm_id) = item.gm_msgid.as_deref() else {
                                    statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                                    continue;
                                };
                                match self.uid_search_gm_msgid(gm_id)? {
                                    Some(uids) if !uids.is_empty() => {
                                        statuses.insert(
                                            item.key.clone(),
                                            RemoteMessageStatus::InProviderTrash,
                                        );
                                    }
                                    Some(_) => next_remaining.push(item),
                                    None => {
                                        all_ok = false;
                                        statuses
                                            .insert(item.key.clone(), RemoteMessageStatus::Unknown);
                                    }
                                }
                            }
                            remaining = next_remaining;
                        }
                        Err(err @ (EmailError::Unreachable(_) | EmailError::Protocol(_))) => {
                            return Err(err);
                        }
                        Err(_) => {
                            all_ok = false;
                        }
                    }
                    if remaining.is_empty() {
                        break;
                    }
                }
                trash_checked = all_ok;
            }

            let spam_boxes = self.spam_folders.clone();
            if !remaining.is_empty() && !spam_boxes.is_empty() {
                let mut all_ok = true;
                for spam_box in spam_boxes {
                    match self.examine_mailbox(&spam_box, FolderRole::Junk) {
                        Ok(spam_info) => {
                            switched_folder = true;
                            if crate::choice::detect_folder_cap(u64::from(spam_info.exists))
                                .is_some()
                            {
                                all_ok = false;
                            }
                            let mut next_remaining = Vec::new();
                            for item in remaining.drain(..) {
                                let Some(gm_id) = item.gm_msgid.as_deref() else {
                                    statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                                    continue;
                                };
                                match self.uid_search_gm_msgid(gm_id)? {
                                    Some(uids) if !uids.is_empty() => {
                                        statuses
                                            .insert(item.key.clone(), RemoteMessageStatus::Live);
                                    }
                                    Some(_) => next_remaining.push(item),
                                    None => {
                                        all_ok = false;
                                        statuses
                                            .insert(item.key.clone(), RemoteMessageStatus::Unknown);
                                    }
                                }
                            }
                            remaining = next_remaining;
                        }
                        Err(err @ (EmailError::Unreachable(_) | EmailError::Protocol(_))) => {
                            return Err(err);
                        }
                        Err(_) => {
                            all_ok = false;
                        }
                    }
                    if remaining.is_empty() {
                        break;
                    }
                }
                spam_checked = all_ok;
            }
            Ok(())
        })();

        if switched_folder && self.examine_mailbox(&mailbox.name, mailbox.role).is_err() {
            self.examined = None;
        }
        check_folders_res?;

        for item in remaining {
            statuses.insert(
                item.key.clone(),
                if trash_checked && spam_checked {
                    RemoteMessageStatus::PermanentlyDeleted
                } else {
                    RemoteMessageStatus::Unknown
                },
            );
        }
        Ok(statuses)
    }

    // SEARCH HEADER is a substring match. Treat a hit as destructive
    // evidence only with a complete, matching FETCH for every returned UID.
    fn general_search_status(
        &mut self,
        item: &TrackedMessage,
        trash: bool,
        gaps: &BTreeSet<(String, u32, u32)>,
    ) -> Result<Option<RemoteMessageStatus>> {
        use RemoteMessageStatus::{InProviderTrash, Live, Unknown};
        let Some((uids, _)) = self.uid_search_general_item(item, gaps)? else {
            return Ok(Some(Unknown));
        };
        if uids.is_empty() {
            return Ok(None);
        }
        // Bound each move check to one batch, even on a broad substring match.
        if uids.len() > 500 || compress_uid_set(&uids).len() > MAX_UID_CMD_BYTES {
            return Ok(Some(Unknown));
        }
        let rows = self.fetch_uid_liveness_general(&uids, true)?;
        for uid in uids {
            let Some(row) = rows.get(&uid) else {
                return Ok(Some(Unknown));
            };
            if row.incomplete {
                return Ok(Some(Unknown));
            }
            if !trash
                && !row
                    .flags
                    .iter()
                    .any(|f| f.eq_ignore_ascii_case("\\Deleted"))
            {
                return Ok(Some(Live));
            }
            let exact = match (&item.email_id, &row.email_id) {
                (Some(expected), Some(actual)) => !expected.is_empty() && actual == expected,
                _ => item
                    .message_id
                    .as_deref()
                    .zip(row.message_id.as_deref())
                    .is_some_and(|(a, b)| {
                        a.trim().trim_matches(['<', '>']) == b.trim().trim_matches(['<', '>'])
                    }),
            };
            if !exact {
                return Ok(Some(Unknown));
            }
        }
        Ok(Some(InProviderTrash))
    }

    fn verify_live_messages_general(
        &mut self,
        mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        gaps: &BTreeSet<(String, u32, u32)>,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        let mut statuses = HashMap::new();
        let mb_by_name: HashMap<&str, &MailboxInfo> =
            mailboxes.iter().map(|m| (m.name.as_str(), m)).collect();

        // Step 1: check known live locations grouped by folder (batched UID FETCH).
        let mut by_folder: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
        for item in tracked {
            for loc in &item.locations {
                if let Some(&mb) = mb_by_name.get(loc.mailbox.as_str())
                    && loc.uid > 0
                    && loc.uid_validity == mb.uid_validity
                {
                    by_folder.entry(mb.name.as_str()).or_default().push(loc.uid);
                }
            }
        }
        let mut fetched_by_folder: HashMap<String, HashMap<u32, GeneralLivenessRow>> =
            HashMap::new();
        for (mb_name, mut uids) in by_folder {
            let Some(&mb) = mb_by_name.get(mb_name) else {
                continue;
            };
            uids.sort_unstable();
            uids.dedup();
            self.ensure_examined(mb)?;
            let rows = self.fetch_uid_liveness_general(&uids, false)?;
            fetched_by_folder.insert(mb.name.clone(), rows);
        }

        let mut unresolved: Vec<&TrackedMessage> = Vec::new();
        let mut saw_deleted: BTreeSet<String> = BTreeSet::new();
        for item in tracked {
            let mut incomplete = false;
            let mut found_live = false;
            let mut found_deleted = false;
            for loc in &item.locations {
                let Some(&mb) = mb_by_name.get(loc.mailbox.as_str()) else {
                    continue;
                };
                if loc.uid_validity != mb.uid_validity {
                    continue;
                }
                if let Some(row) = fetched_by_folder
                    .get(&mb.name)
                    .and_then(|rows| rows.get(&loc.uid))
                {
                    if row.incomplete {
                        incomplete = true;
                        continue;
                    }
                    if let (Some(exp), Some(got)) =
                        (item.email_id.as_deref(), row.email_id.as_deref())
                        && exp != got
                    {
                        // A UID keeps its message, but a server can give the
                        // message a new id (Stalwart does when threads merge).
                        // Searching for the old one would find nothing.
                        incomplete = true;
                        continue;
                    }
                    if row
                        .flags
                        .iter()
                        .any(|f| f.eq_ignore_ascii_case("\\Deleted"))
                    {
                        found_deleted = true;
                    } else {
                        found_live = true;
                        break;
                    }
                }
            }
            if found_live {
                statuses.insert(item.key.clone(), RemoteMessageStatus::Live);
            } else {
                if incomplete {
                    statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                    continue;
                }
                if found_deleted {
                    saw_deleted.insert(item.key.clone());
                }
                unresolved.push(item);
            }
        }

        if unresolved.is_empty() {
            return Ok(statuses);
        }

        // Step 2: search across all live folders, then Trash, then Spam/Junk.
        let mut remaining: Vec<&TrackedMessage> = Vec::new();
        for item in unresolved {
            let has_id = (self.has_email_ids() && item.email_id.is_some())
                || item
                    .message_id
                    .as_deref()
                    .is_some_and(|s| !s.trim().is_empty());
            if !has_id {
                // Without an email id or Message-ID we cannot prove the message
                // wasn't copied/moved to another folder before `\Deleted` was set.
                statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
            } else {
                remaining.push(item);
            }
        }
        if remaining.is_empty() {
            return Ok(statuses);
        }

        let mut all_scopes_clean = true;
        // 2a. Check every live folder (preserves ordinary folder moves / archives).
        for mb in mailboxes {
            if remaining.is_empty() {
                break;
            }
            if crate::choice::detect_folder_cap(u64::from(mb.exists)).is_some() {
                all_scopes_clean = false;
            }
            match self.ensure_examined(mb) {
                Ok(_) => {
                    let mut next_remaining = Vec::new();
                    for item in remaining.drain(..) {
                        match self.general_search_status(item, false, gaps)? {
                            None => next_remaining.push(item),
                            Some(RemoteMessageStatus::InProviderTrash) => {
                                saw_deleted.insert(item.key.clone());
                                next_remaining.push(item);
                            }
                            Some(status) => {
                                statuses.insert(item.key.clone(), status);
                            }
                        }
                    }
                    remaining = next_remaining;
                }
                Err(err @ (EmailError::Unreachable(_) | EmailError::Protocol(_))) => {
                    return Err(err);
                }
                Err(_) => {
                    all_scopes_clean = false;
                }
            }
        }

        // 2b. A name alone needs confirmation. In both cases keep looking for live copies.
        let mut saw_inferred = BTreeSet::new();
        for trash_box in self.trash_folders.clone() {
            if remaining.is_empty() {
                break;
            }
            match self.examine_mailbox(&trash_box, FolderRole::Trash) {
                Ok(info) => {
                    if crate::choice::detect_folder_cap(u64::from(info.exists)).is_some() {
                        all_scopes_clean = false;
                    }
                    let mut next_remaining = Vec::new();
                    for item in remaining.drain(..) {
                        match self.general_search_status(item, true, gaps)? {
                            None => next_remaining.push(item),
                            Some(RemoteMessageStatus::InProviderTrash) => {
                                if self.inferred_trash {
                                    saw_inferred.insert(item.key.clone());
                                } else {
                                    saw_deleted.insert(item.key.clone());
                                }
                                next_remaining.push(item);
                            }
                            Some(status) => {
                                statuses.insert(item.key.clone(), status);
                            }
                        }
                    }
                    remaining = next_remaining;
                }
                Err(err @ (EmailError::Unreachable(_) | EmailError::Protocol(_))) => {
                    return Err(err);
                }
                Err(_) => {
                    all_scopes_clean = false;
                }
            }
        }

        // 2c. Check Spam/Junk folders (positive sighting => Live / preserved).
        let mut preserved = self.verification_only.clone();
        preserved.extend(
            self.spam_folders
                .iter()
                .map(|name| (name.clone(), FolderRole::Junk)),
        );
        for (spam_box, role) in preserved {
            if remaining.is_empty() {
                break;
            }
            match self.examine_mailbox(&spam_box, role) {
                Ok(info) => {
                    if crate::choice::detect_folder_cap(u64::from(info.exists)).is_some() {
                        all_scopes_clean = false;
                    }
                    let mut next_remaining = Vec::new();
                    let mut missed_by_message_id = Vec::new();
                    for item in remaining.drain(..) {
                        match self.uid_search_general_item(item, gaps)? {
                            Some((uids, _)) if !uids.is_empty() => {
                                statuses.insert(item.key.clone(), RemoteMessageStatus::Live);
                            }
                            Some((_, true)) => missed_by_message_id.push(item),
                            Some((_, false)) => next_remaining.push(item),
                            None => {
                                statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                            }
                        }
                    }
                    // The header scan never reads these folders, so nothing else
                    // would notice a message this search failed to find.
                    if missed_by_message_id.is_empty()
                        || info.exists == 0
                        || self.message_id_miss_counts(&info)?
                    {
                        next_remaining.extend(missed_by_message_id);
                    } else {
                        log::warn!(
                            "email sync: keeping {} message(s) this server's search can't show are gone",
                            missed_by_message_id.len()
                        );
                        for item in missed_by_message_id {
                            statuses.insert(item.key.clone(), RemoteMessageStatus::Unknown);
                        }
                    }
                    remaining = next_remaining;
                }
                Err(err @ (EmailError::Unreachable(_) | EmailError::Protocol(_))) => {
                    return Err(err);
                }
                Err(_) => {
                    all_scopes_clean = false;
                }
            }
        }

        // If a name-only Trash hit disappears before confirmation and
        // Junk is hidden, preserve it. A purge and a move to Junk look alike.
        let can_infer_absence = !self.trash_folders.is_empty() && !self.spam_folders.is_empty();
        for item in remaining {
            let status = if !all_scopes_clean || mailboxes.is_empty() {
                RemoteMessageStatus::Unknown
            } else if saw_deleted.contains(&item.key) {
                RemoteMessageStatus::InProviderTrash
            } else if saw_inferred.contains(&item.key) || can_infer_absence {
                RemoteMessageStatus::PermanentlyDeleted
            } else {
                RemoteMessageStatus::Unknown
            };
            statuses.insert(item.key.clone(), status);
        }

        Ok(statuses)
    }
}

// An OK tag alone, a result in another syntax or a partial list is
// insufficient evidence for either absence or a move to Trash.
fn checked_search_uids(frames: &[ResponseFrame]) -> Option<Vec<u32>> {
    let mut answer = None;
    for frame in frames {
        let line = frame.head_str();
        let mut words = line.split_ascii_whitespace();
        if words.next() != Some("*") {
            continue;
        }
        let Some(verb) = words.next() else {
            continue;
        };
        if verb.eq_ignore_ascii_case("ESEARCH") {
            return None;
        }
        if !verb.eq_ignore_ascii_case("SEARCH") {
            continue;
        }
        if answer.is_some() {
            return None;
        }
        let mut uids = Vec::new();
        for word in words {
            if word.starts_with('0') || !word.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            uids.push(word.parse::<u32>().ok()?);
        }
        answer = Some(uids);
    }
    answer
}

fn parse_search_uids(frames: &[ResponseFrame]) -> Vec<u32> {
    let mut uids = Vec::new();
    for frame in frames {
        let line = frame.head_str();
        let trimmed = line.trim();
        if trimmed.len() >= 8
            && trimmed[..8].eq_ignore_ascii_case("* SEARCH")
            && (trimmed.len() == 8 || trimmed.as_bytes()[8].is_ascii_whitespace())
        {
            for tok in trimmed[8..].split_whitespace() {
                if let Ok(uid) = tok.parse::<u32>() {
                    uids.push(uid);
                }
            }
        }
    }
    uids
}

struct GmailLivenessRow {
    gm_msgid: Option<String>,
    flags: Vec<String>,
    labels: Vec<String>,
}

fn fetch_uid(hint: Option<u32>, items: &[(String, ImapVal)]) -> Option<u32> {
    match (hint, find_u32(items, "UID")) {
        (Some(outer), Some(inner)) if outer != inner => None,
        (outer, inner) => inner.or(outer),
    }
}

struct GeneralLivenessRow {
    incomplete: bool,
    message_id: Option<String>,
    email_id: Option<String>,
    flags: Vec<String>,
}

enum AttachmentVerifyMode {
    Gmail(String),
    ObjectId(&'static str, String),
    Standard,
}

impl<S: Read + Write> ImapSource for ImapClient<S> {
    fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
        if self.planned_folders.is_empty() {
            self.planned_folders = self.discover_planned_folders()?;
        }
        let mut out = Vec::with_capacity(self.planned_folders.len());
        let folders = self.planned_folders.clone();
        for f in folders {
            if let Some(ex) = &self.examined
                && ex.name == f.wire_name
            {
                out.push(ex.clone());
                continue;
            }
            if let Some(st) = f.status
                && let (Some(uv), Some(ex)) = (st.uid_validity, st.exists)
            {
                out.push(MailboxInfo {
                    name: f.wire_name,
                    uid_validity: uv,
                    uid_next: st.uid_next.unwrap_or(0),
                    exists: ex,
                    role: f.role,
                    is_gmail_all_mail: self.config.is_gmail() && f.role == FolderRole::All,
                });
                continue;
            }
            let mb = self.examine_mailbox(&f.wire_name, f.role)?;
            out.push(mb);
        }
        Ok(out)
    }

    fn examine_mailbox(&mut self, name: &str, role: FolderRole) -> Result<MailboxInfo> {
        if let Some(cur) = &self.examined
            && cur.name != name
            && self.has_cap("UNSELECT")
        {
            let _ = self.run_command("UNSELECT");
            self.examined = None;
        }
        let acks_before = self.wire_audit().read_only_acks;
        let resp = self.run_command(&format!("EXAMINE {}", imap_quote(name)))?;
        if !resp.ok {
            self.examined = None;
            return Err(classify_imap_error(
                &resp.status_line,
                if self.config.is_gmail() {
                    ErrorContext::GmailExamine
                } else {
                    ErrorContext::General
                },
            ));
        }
        let acks_after = self.wire_audit().read_only_acks;
        // Gmail reliably acknowledges `[READ-ONLY]` on `EXAMINE`; keep that
        // check strict for Gmail. Some general IMAP servers (notably Apple
        // iCloud Mail) reply `OK [READ-WRITE] EXAMINE completed` even though
        // the command was `EXAMINE`. Read-only safety on the wire is still
        // enforced unconditionally by `AuditedStream` (`EXAMINE`-only and
        // `BODY.PEEK`-only; no mutating verbs can ever be written).
        if self.config.is_gmail()
            && acks_after <= acks_before
            && !resp
                .status_line
                .to_ascii_uppercase()
                .contains("[READ-ONLY]")
        {
            return Err(EmailError::Protocol(
                "server did not acknowledge [READ-ONLY] on EXAMINE".into(),
            ));
        }
        let mut exists: u32 = 0;
        let mut uid_validity: Option<u32> = None;
        let mut uid_next: Option<u32> = None;
        for frame in &resp.untagged {
            let line = frame.head_str();
            let upper = line.to_ascii_uppercase();
            if let Some(rest) = upper.strip_prefix("* ") {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if parts.len() == 2
                    && parts[1] == "EXISTS"
                    && let Ok(n) = parts[0].parse::<u32>()
                {
                    exists = n;
                }
                if let Some(uv) = extract_bracket_u32(&upper, "UIDVALIDITY ") {
                    uid_validity = Some(uv);
                }
                if let Some(un) = extract_bracket_u32(&upper, "UIDNEXT ") {
                    uid_next = Some(un);
                }
            }
        }
        let info = MailboxInfo {
            name: name.to_owned(),
            uid_validity: uid_validity
                .ok_or_else(|| EmailError::Protocol("EXAMINE omitted UIDVALIDITY".into()))?,
            uid_next: uid_next.unwrap_or(0),
            exists,
            role,
            is_gmail_all_mail: self.config.is_gmail() && role == FolderRole::All,
        };
        self.examined = Some(info.clone());
        Ok(info)
    }

    fn discover_uids(&mut self, mailbox: &MailboxInfo, min_uid: u32) -> Result<Vec<u32>> {
        let mb = self.ensure_examined(mailbox)?;
        if mb.exists == 0 {
            return Ok(Vec::new());
        }
        let min_uid = min_uid.max(1);
        if mb.uid_next > 1 && min_uid >= mb.uid_next {
            return Ok(Vec::new());
        }

        // Tier 1: RFC 9586 UIDONLY + RFC 9394 PARTIAL (Yahoo 1k/10k cap bypass).
        if self.uidonly_enabled && self.has_cap("PARTIAL") {
            let mut uids = Vec::new();
            let mut start = 1u32;
            loop {
                let end = start.saturating_add(PARTIAL_PAGE_SIZE - 1);
                let cmd = format!("UID FETCH {min_uid}:* (UID) (PARTIAL {start}:{end})");
                let resp = self.run_command(&cmd)?;
                if !resp.ok {
                    return Err(classify_imap_error(
                        &resp.status_line,
                        ErrorContext::General,
                    ));
                }
                let mut page_count = 0u32;
                for frame in &resp.untagged {
                    if let Some((hint, items)) = parse_fetch_items(frame)
                        && let Some(uid) = find_u32(&items, "UID").or(hint)
                        && uid >= min_uid
                    {
                        uids.push(uid);
                        page_count += 1;
                    }
                }
                if page_count < PARTIAL_PAGE_SIZE {
                    break;
                }
                start = end.saturating_add(1);
            }
            uids.sort_unstable();
            uids.dedup();
            return Ok(uids);
        }

        // Tier 2: RFC 4731 ESEARCH / IMAP4rev2 (`UID SEARCH RETURN (ALL) UID <min>:*`).
        if (self.has_cap("ESEARCH") || self.has_cap("IMAP4REV2")) && !self.config.is_gmail() {
            let cmd = format!("UID SEARCH RETURN (ALL) UID {min_uid}:*");
            if let Ok(resp) = self.run_command(&cmd)
                && resp.ok
            {
                let mut uids = Vec::new();
                let mut saw_esearch = false;
                for frame in &resp.untagged {
                    if let Some(parsed) = parse_esearch_all(&frame.head_str()) {
                        saw_esearch = true;
                        uids.extend(parsed.into_iter().filter(|&u| u >= min_uid));
                    }
                }
                if saw_esearch {
                    uids.sort_unstable();
                    uids.dedup();
                    return Ok(uids);
                }
            }
        }

        // Tier 3: Standard RFC 3501 dense sequence-number `FETCH 1:N (UID)`.
        // Works on every server, never wastes pages on sparse UIDs, and works
        // even when `UIDNEXT` was omitted (e.g. NetEase).
        if !self.config.is_gmail() {
            let mut uids = Vec::new();
            let mut seq_lo = 1u32;
            while seq_lo <= mb.exists {
                let seq_hi = seq_lo.saturating_add(MSN_UID_BATCH - 1).min(mb.exists);
                let cmd = format!("FETCH {seq_lo}:{seq_hi} (UID)");
                let resp = self.run_command(&cmd)?;
                if !resp.ok {
                    // If a server refuses MSN FETCH (rare), fall back cleanly below.
                    uids.clear();
                    break;
                }
                for frame in &resp.untagged {
                    if let Some((hint, items)) = parse_fetch_items(frame)
                        && let Some(uid) = find_u32(&items, "UID").or(hint)
                        && uid >= min_uid
                    {
                        uids.push(uid);
                    }
                }
                seq_lo = seq_hi.saturating_add(1);
            }
            if !uids.is_empty() || mb.uid_next == 0 {
                uids.sort_unstable();
                uids.dedup();
                return Ok(uids);
            }
        }

        // Gmail fast path: direct UID range paging (compact contiguous Gmail UIDs).
        if mb.uid_next > 1 {
            let hi = mb.uid_next.saturating_sub(1);
            if min_uid <= hi {
                return Ok((min_uid..=hi).collect());
            }
        }
        Ok(Vec::new())
    }

    fn scan_page(&mut self, mb: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
        if lo == 0 || lo > hi {
            return Ok(Vec::new());
        }
        self.scan_uid_set_raw(
            mb,
            &format!("{lo}:{hi}"),
            |uid| (lo..=hi).contains(&uid),
            None,
        )
    }

    fn scan_uids(&mut self, mailbox: &MailboxInfo, uids: &[u32]) -> Result<Vec<Header>> {
        let (rows, gaps) = self.scan_uid_batch(mailbox, uids)?;
        if !gaps.is_empty() {
            return Err(EmailError::Unreachable(
                "message temporarily unavailable".into(),
            ));
        }
        Ok(rows)
    }

    fn scan_uid_batch(
        &mut self,
        mailbox: &MailboxInfo,
        uids: &[u32],
    ) -> Result<(Vec<Header>, Vec<u32>)> {
        let mut gaps = Vec::new();
        if uids.is_empty() {
            return Ok((Vec::new(), gaps));
        }
        let mut sorted = uids.to_vec();
        sorted.sort_unstable();
        sorted.dedup();

        let mut out = Vec::new();
        for batch in chunk_uid_sets(&sorted, MAX_UID_CMD_BYTES) {
            let set_str = compress_uid_set(&batch);
            match self.scan_uid_set_raw(
                mailbox,
                &set_str,
                |uid| batch.binary_search(&uid).is_ok(),
                Some(&mut gaps),
            ) {
                Ok(rows) => out.extend(rows),
                Err(EmailError::Unreachable(_)) if batch.len() > 1 => {
                    // Yahoo intermittent `NO [UNAVAILABLE]` on multi-UID fetch:
                    // isolate any single UID that needs retry across scans.
                    for sub in batch.chunks((batch.len() / 2).max(1)) {
                        let sub_str = compress_uid_set(sub);
                        match self.scan_uid_set_raw(
                            mailbox,
                            &sub_str,
                            |uid| sub.binary_search(&uid).is_ok(),
                            Some(&mut gaps),
                        ) {
                            Ok(rows) => out.extend(rows),
                            Err(EmailError::Unreachable(_)) if sub.len() > 1 => {
                                for &single in sub {
                                    out.extend(self.scan_uid_set_raw(
                                        mailbox,
                                        &single.to_string(),
                                        |uid| uid == single,
                                        Some(&mut gaps),
                                    )?);
                                }
                            }
                            Err(err) => return Err(err),
                        }
                    }
                }
                Err(err) => return Err(err),
            }
        }
        out.sort_by_key(|h| h.location.uid);
        Ok((out, gaps))
    }

    fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
        // Group strictly by (mailbox, uid_validity, part_path, is_multipart) so
        // UIDs from different folders are NEVER mixed in one `UID FETCH` command,
        // and single-part messages never request `1.MIME` (UW-IMAP quirk).
        type GroupKey = (String, u32, Vec<u32>, bool);
        let mut groups: BTreeMap<GroupKey, Vec<usize>> = BTreeMap::new();
        for (idx, (header, part)) in reqs.iter().enumerate() {
            let path = if part.path.is_empty() {
                vec![1]
            } else {
                part.path.clone()
            };
            groups
                .entry((
                    header.location.mailbox.clone(),
                    header.location.uid_validity,
                    path,
                    header.tree.is_multipart(),
                ))
                .or_default()
                .push(idx);
        }

        let mut out: Vec<Option<String>> = vec![None; reqs.len()];
        for ((mailbox, uid_validity, path, is_multipart), idxs) in groups {
            let role = reqs[idxs[0]].0.mailbox_role;
            let mb = MailboxInfo {
                name: mailbox,
                uid_validity,
                uid_next: 0,
                exists: 0,
                role,
                is_gmail_all_mail: self.config.is_gmail(),
            };
            let examined = self.ensure_examined(&mb)?;
            if uid_validity != 0 && examined.uid_validity != uid_validity {
                continue;
            }
            let part_str = path
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(".");
            let mime_key = format!("BODY[{part_str}.MIME]");
            let body_key = format!("BODY[{part_str}]");
            let request_mime = is_multipart || self.is_gmail_ext();

            for chunk in idxs.chunks(50) {
                let mut uids: Vec<u32> = chunk.iter().map(|&i| reqs[i].0.location.uid).collect();
                uids.sort_unstable();
                uids.dedup();
                let uid_set = compress_uid_set(&uids);
                let cmd = if request_mime {
                    format!(
                        "UID FETCH {uid_set} (UID BODY.PEEK[{part_str}.MIME] BODY.PEEK[{part_str}])"
                    )
                } else {
                    format!("UID FETCH {uid_set} (UID BODY.PEEK[{part_str}])")
                };
                let resp = self.run_command(&cmd)?;
                if !resp.ok {
                    return Err(classify_imap_error(
                        &resp.status_line,
                        ErrorContext::General,
                    ));
                }
                type FetchedPartPair = (Option<Vec<u8>>, Option<Vec<u8>>);
                let mut by_uid: HashMap<u32, FetchedPartPair> = HashMap::new();
                for frame in &resp.untagged {
                    let Some((hint, items)) = parse_fetch_items(frame) else {
                        continue;
                    };
                    let Some(uid) = find_u32(&items, "UID").or(hint) else {
                        continue;
                    };
                    let mime_bytes = find_bytes(&items, &mime_key).map(ToOwned::to_owned);
                    let body_bytes = find_bytes(&items, &body_key).map(ToOwned::to_owned);
                    let entry = by_uid.entry(uid).or_insert((None, None));
                    if mime_bytes.is_some() {
                        entry.0 = mime_bytes;
                    }
                    if body_bytes.is_some() {
                        entry.1 = body_bytes;
                    }
                }
                for &i in chunk {
                    let uid = reqs[i].0.location.uid;
                    if let Some((mime, Some(body))) = by_uid.get(&uid) {
                        out[i] = headers::decode_fetched_part(reqs[i].1, mime.as_deref(), body);
                    }
                }
            }
        }
        Ok(out)
    }

    fn fetch_attachment(
        &mut self,
        header: &Header,
        part: &Part,
        max_encoded: usize,
        max_decoded: usize,
    ) -> Result<Option<Vec<u8>>> {
        let mut last_err = None;
        for loc in header.all_locations() {
            match self.fetch_attachment_at_location(header, loc, part, max_encoded, max_decoded) {
                Ok(Some(bytes)) => return Ok(Some(bytes)),
                Ok(None) => continue,
                Err(err) => {
                    last_err = Some(err);
                    // Validation / budget errors are fatal; don't hide them across locations.
                    if matches!(
                        last_err,
                        Some(EmailError::InvalidInput(_) | EmailError::ReadOnlyGuard(_))
                    ) {
                        return Err(last_err.unwrap());
                    }
                }
            }
        }
        if let Some(err) = last_err {
            Err(err)
        } else {
            Ok(None)
        }
    }

    fn verify_live_messages(
        &mut self,
        mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        folder_cap_active: bool,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        self.verify_with_header_retries(mailboxes, tracked, folder_cap_active, &BTreeSet::new())
    }

    fn verify_with_header_retries(
        &mut self,
        mailboxes: &[MailboxInfo],
        tracked: &[TrackedMessage],
        folder_cap_active: bool,
        gaps: &BTreeSet<(String, u32, u32)>,
    ) -> Result<HashMap<String, RemoteMessageStatus>> {
        if tracked.is_empty() || folder_cap_active {
            return Ok(HashMap::new());
        }
        if self.planned_folders.is_empty() {
            self.planned_folders = self.discover_planned_folders()?;
        }
        if self.config.is_gmail() {
            let Some(all_mail) = mailboxes
                .iter()
                .find(|m| m.is_gmail_all_mail)
                .or_else(|| mailboxes.first())
            else {
                return Ok(HashMap::new());
            };
            self.verify_live_messages_gmail(all_mail, tracked)
        } else {
            self.verify_live_messages_general(mailboxes, tracked, gaps)
        }
    }

    fn wire_audit(&self) -> WireAudit {
        self.audit.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn logout(&mut self) -> Result<()> {
        // Tolerate abrupt TLS EOF without `close_notify` after sending LOGOUT
        // (Yandex, Charter/Spectrum quirk).
        let _ = self.run_command("LOGOUT");
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Low-level frame I/O, UID set compression, wire encoding & RFC 5530 errors
// ---------------------------------------------------------------------------

fn write_raw_line<W: Write>(writer: &mut W, line: &str) -> Result<()> {
    writer
        .write_all(line.as_bytes())
        .map_err(map_transport_error)?;
    writer.write_all(b"\r\n").map_err(map_transport_error)?;
    writer.flush().map_err(map_transport_error)?;
    Ok(())
}

fn read_frame_from<R: BufRead>(
    reader: &mut R,
    remaining: &mut usize,
    max_literal: usize,
) -> Result<ResponseFrame> {
    let mut segments: Vec<Segment> = Vec::new();
    loop {
        let mut line = Vec::new();
        let n = reader
            .by_ref()
            .take(remaining.saturating_add(1) as u64)
            .read_until(b'\n', &mut line)
            .map_err(map_transport_error)?;
        if n == 0 {
            return Err(EmailError::Unreachable(
                "connection closed by server".into(),
            ));
        }
        *remaining = remaining
            .checked_sub(n)
            .ok_or_else(|| EmailError::Protocol("IMAP response exceeds byte budget".into()))?;
        if line.ends_with(b"\n") {
            line.pop();
        }
        if line.ends_with(b"\r") {
            line.pop();
        }
        let literal_len = parse_trailing_literal_len(&line);
        if let Some((prefix_end, len)) = literal_len {
            if len > max_literal || len > *remaining {
                return Err(EmailError::Protocol(format!(
                    "IMAP literal {len} exceeds maximum bound"
                )));
            }
            line.truncate(prefix_end);
            segments.push(Segment::Line(line));
            *remaining -= len;
            let mut lit = vec![0u8; len];
            reader.read_exact(&mut lit).map_err(map_transport_error)?;
            segments.push(Segment::Literal(lit));
        } else {
            segments.push(Segment::Line(line));
            break;
        }
    }
    Ok(ResponseFrame { segments })
}

fn read_command_response<R: BufRead>(
    reader: &mut R,
    tag: &str,
    mut remaining: usize,
    max_literal: usize,
) -> Result<CommandResponse> {
    let mut untagged = Vec::new();
    let tag_prefix = format!("{tag} ");
    loop {
        let frame = read_frame_from(reader, &mut remaining, max_literal)?;
        let head = frame.head_str();
        if let Some(rest) = head.strip_prefix(&tag_prefix) {
            let upper = rest.to_ascii_uppercase();
            let ok = upper.starts_with("OK");
            return Ok(CommandResponse {
                ok,
                status_line: rest.to_owned(),
                untagged,
            });
        }
        // Gracefully handle server-initiated `* BYE` before tagged response.
        if head.to_ascii_uppercase().starts_with("* BYE") {
            untagged.push(frame);
            continue;
        }
        untagged.push(frame);
    }
}

/// Compress a sorted slice of UIDs into compact RFC 3501 sequence ranges (`1:4,9,12:15`).
#[must_use]
pub(crate) fn compress_uid_set(sorted_uids: &[u32]) -> String {
    if sorted_uids.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let mut start = sorted_uids[0];
    let mut prev = start;
    for &uid in &sorted_uids[1..] {
        if uid == prev {
            continue;
        }
        if uid == prev.saturating_add(1) {
            prev = uid;
            continue;
        }
        if !out.is_empty() {
            out.push(',');
        }
        if start == prev {
            out.push_str(&start.to_string());
        } else {
            out.push_str(&format!("{start}:{prev}"));
        }
        start = uid;
        prev = uid;
    }
    if !out.is_empty() {
        out.push(',');
    }
    if start == prev {
        out.push_str(&start.to_string());
    } else {
        out.push_str(&format!("{start}:{prev}"));
    }
    out
}

/// Split sorted UIDs into slices whose compressed sequence-set wire length stays
/// within `max_bytes` (RFC 2683 §3.2.1.5 recommends keeping commands under 1 KB).
#[must_use]
fn chunk_uid_sets(sorted_uids: &[u32], max_bytes: usize) -> Vec<Vec<u32>> {
    let mut batches = Vec::new();
    let mut cur = Vec::new();
    for &uid in sorted_uids {
        cur.push(uid);
        if cur.len() >= 250 || compress_uid_set(&cur).len() > max_bytes {
            if cur.len() == 1 {
                batches.push(std::mem::take(&mut cur));
            } else {
                let last = cur.pop().unwrap();
                batches.push(std::mem::take(&mut cur));
                cur.push(last);
            }
        }
    }
    if !cur.is_empty() {
        batches.push(cur);
    }
    batches
}

fn is_plain_ascii_quotable(s: &str) -> bool {
    s.bytes().all(|b| (0x20..=0x7E).contains(&b))
}

fn imap_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        if ch == '\\' || ch == '"' {
            out.push('\\');
        }
        if ch != '\r' && ch != '\n' {
            out.push(ch);
        }
    }
    out.push('"');
    out
}

fn map_transport_error(err: io::Error) -> EmailError {
    let msg = err.to_string();
    if msg.contains("read-only IMAP guard") {
        EmailError::ReadOnlyGuard(msg)
    } else {
        EmailError::Unreachable(msg)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ErrorContext {
    Greeting,
    Auth,
    GmailExamine,
    General,
}

/// Extract the RFC 5530 `[RESPONSE-CODE ...]` token name from a status line.
fn extract_response_code(status: &str) -> Option<String> {
    let open = status.find('[')?;
    let rest = &status[open + 1..];
    let close = rest.find(']')?;
    let inside = rest[..close].trim();
    let code = inside.split_whitespace().next()?;
    Some(code.to_ascii_uppercase())
}

/// RFC 5530 `[CODE]`-first error classifier with conservative scrubbed text fallbacks.
fn classify_imap_error(status: &str, ctx: ErrorContext) -> EmailError {
    let lower = status.to_ascii_lowercase();
    let code = extract_response_code(status);

    // 1. Authoritative RFC 5530 response codes first.
    if let Some(ref c) = code {
        match c.as_str() {
            "AUTHENTICATIONFAILED" | "AUTHORIZATIONFAILED" => {
                if lower.contains("application-specific password")
                    || lower.contains("app-specific password")
                    || lower.contains("app password")
                {
                    return EmailError::AppPasswordRequired;
                }
                return EmailError::AuthFailed;
            }
            "WEBALERT" => return EmailError::WebLoginRequired,
            "EXPIRED" => return EmailError::PasswordExpired,
            "PRIVACYREQUIRED" => {
                return EmailError::TlsFailed("server requires TLS encryption".into());
            }
            "LIMIT" => return EmailError::RateLimited("server connection or rate limit".into()),
            "UNAVAILABLE" | "INUSE" => {
                return EmailError::Unreachable(format!("server temporarily unavailable ({c})"));
            }
            "SERVERBUG" => {
                return EmailError::Protocol(status.trim().to_owned());
            }
            "CONTACTADMIN" => {
                if ctx == ErrorContext::Auth || lower.contains("imap") {
                    return EmailError::ImapDisabled;
                }
            }
            "NONEXISTENT" if ctx == ErrorContext::GmailExamine => {
                return EmailError::AllMailHidden;
            }
            _ => {}
        }
    }

    // 2. Conservative scrubbed text fallbacks for well-known provider diagnostics.
    if lower.contains("imap access is disabled")
        || lower.contains("not enabled for imap")
        || lower.contains("imap is disabled")
        || lower.contains("authenticated but not connected")
    {
        return EmailError::ImapDisabled;
    }
    if lower.contains("application-specific password")
        || lower.contains("app-specific password required")
    {
        return EmailError::AppPasswordRequired;
    }
    if lower.contains("please log in via your web browser")
        || lower.contains("#mbr1240")
        || lower.contains("web login required")
    {
        return EmailError::WebLoginRequired;
    }
    if lower.contains("too many simultaneous connections")
        || lower.contains("request is throttled")
        || lower.contains("rate limit")
        || lower.contains("maximum number of connections")
    {
        return EmailError::RateLimited("mail server connection limit reached".into());
    }
    if ctx == ErrorContext::GmailExamine
        && (lower.contains("nonexistent") || lower.contains("unknown mailbox"))
    {
        return EmailError::AllMailHidden;
    }
    if ctx == ErrorContext::Auth {
        if lower.contains("invalid credentials")
            || lower.contains("authentication failed")
            || lower.contains("login failed")
            || lower.starts_with("no")
        {
            return EmailError::AuthFailed;
        }
        return EmailError::Protocol(status.to_owned());
    }
    if lower.contains("authenticationfailed") || lower.contains("invalid credentials") {
        return EmailError::AuthFailed;
    }
    if ctx == ErrorContext::Greeting && lower.starts_with("* bye") {
        return EmailError::Unreachable("server closed connection at greeting".into());
    }
    EmailError::Protocol(status.to_owned())
}

fn parse_capabilities_from_line(line: &str, out: &mut BTreeSet<String>) {
    let upper = line.to_ascii_uppercase();
    let cap_slice = if let Some(pos) = upper.find("[CAPABILITY ") {
        let rest = &upper[pos + "[CAPABILITY ".len()..];
        rest.split(']').next().unwrap_or(rest)
    } else if let Some(rest) = upper.strip_prefix("* CAPABILITY ") {
        rest
    } else {
        return;
    };
    let tokens: Vec<&str> = cap_slice.split_whitespace().collect();
    let mut i = 0;
    while i < tokens.len() {
        let tok = tokens[i];
        // Tolerate malformed space-split `LITERAL +` (observed live on Infomaniak).
        if tok == "LITERAL" && tokens.get(i + 1) == Some(&"+") {
            out.insert("LITERAL+".to_owned());
            i += 2;
            continue;
        }
        if !tok.is_empty() && tok != "+" {
            out.insert(tok.to_owned());
        }
        i += 1;
    }
}

fn extract_bracket_u32(upper_line: &str, key: &str) -> Option<u32> {
    let pos = upper_line.find(key)? + key.len();
    let num: String = upper_line[pos..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    num.parse().ok()
}

/// Parse `* ESEARCH (TAG "s5") UID ALL 1:4,10,20:22` into a vector of UIDs.
fn parse_esearch_all(line: &str) -> Option<Vec<u32>> {
    let upper = line.to_ascii_uppercase();
    if !upper.starts_with("* ESEARCH") {
        return None;
    }
    let tokens: Vec<&str> = upper.split_whitespace().collect();
    let all_idx = tokens.iter().position(|&t| t == "ALL")?;
    let seq = tokens.get(all_idx + 1)?;
    let mut out = Vec::new();
    for part in seq.split(',') {
        if let Some((a, b)) = part.split_once(':') {
            let (Ok(lo), Ok(hi)) = (a.parse::<u32>(), b.parse::<u32>()) else {
                continue;
            };
            let (lo, hi) = if lo <= hi { (lo, hi) } else { (hi, lo) };
            // Guard against malformed huge ranges from a hostile server.
            if hi.saturating_sub(lo) > 5_000_000 {
                return None;
            }
            out.extend(lo..=hi);
        } else if let Ok(v) = part.parse::<u32>() {
            out.push(v);
        }
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// Response frame & recursive-descent IMAP S-expression parser
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum Segment {
    Line(Vec<u8>),
    Literal(Vec<u8>),
}

#[derive(Debug)]
struct ResponseFrame {
    segments: Vec<Segment>,
}

impl ResponseFrame {
    fn head_str(&self) -> String {
        match self.segments.first() {
            Some(Segment::Line(bytes)) => String::from_utf8_lossy(bytes).into_owned(),
            _ => String::new(),
        }
    }
}

struct CommandResponse {
    ok: bool,
    status_line: String,
    untagged: Vec<ResponseFrame>,
}

/// Parse trailing `{N}`, `{N+}`, or RFC 3516 `literal8` `~{N}` / `~{N+}`.
fn parse_trailing_literal_len(line: &[u8]) -> Option<(usize, usize)> {
    if !line.ends_with(b"}") {
        return None;
    }
    let open = line.iter().rposition(|&b| b == b'{')?;
    let inner = std::str::from_utf8(&line[open + 1..line.len() - 1]).ok()?;
    let inner = inner.strip_suffix('+').unwrap_or(inner);
    if inner.is_empty() || !inner.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let len = inner.parse::<usize>().ok()?;
    let prefix_end = if open > 0 && line[open - 1] == b'~' {
        open - 1
    } else {
        open
    };
    Some((prefix_end, len))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ImapVal {
    Atom(String),
    Bytes(Vec<u8>),
    Nil,
    List(Vec<ImapVal>),
}

impl ImapVal {
    fn as_string_lossy(&self) -> Option<String> {
        match self {
            Self::Atom(s) => Some(s.clone()),
            Self::Bytes(b) => Some(String::from_utf8_lossy(b).into_owned()),
            Self::Nil | Self::List(_) => None,
        }
    }

    fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Bytes(b) => Some(b.as_slice()),
            Self::Atom(s) => Some(s.as_bytes()),
            Self::Nil | Self::List(_) => None,
        }
    }

    fn as_list(&self) -> Option<&[ImapVal]> {
        match self {
            Self::List(l) => Some(l.as_slice()),
            _ => None,
        }
    }
}

#[derive(Debug)]
enum Tok {
    LParen,
    RParen,
    Atom(String),
    Bytes(Vec<u8>),
}

fn tokenize_frame(frame: &ResponseFrame) -> Vec<Tok> {
    let mut toks = Vec::new();
    for seg in &frame.segments {
        match seg {
            Segment::Literal(bytes) => toks.push(Tok::Bytes(bytes.clone())),
            Segment::Line(bytes) => tokenize_line_bytes(bytes, &mut toks),
        }
    }
    toks
}

fn tokenize_line_bytes(bytes: &[u8], out: &mut Vec<Tok>) {
    let mut i = 0;
    let n = bytes.len();
    while i < n {
        let b = bytes[i];
        if b == b' ' || b == b'\t' {
            i += 1;
            continue;
        }
        if b == b'(' {
            out.push(Tok::LParen);
            i += 1;
            continue;
        }
        if b == b')' {
            out.push(Tok::RParen);
            i += 1;
            continue;
        }
        if b == b'"' {
            i += 1;
            let mut val = Vec::new();
            while i < n {
                if bytes[i] == b'\\' && i + 1 < n {
                    val.push(bytes[i + 1]);
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    val.push(bytes[i]);
                    i += 1;
                }
            }
            out.push(Tok::Bytes(val));
            continue;
        }
        let start = i;
        let mut bracket_depth = 0usize;
        while i < n {
            let c = bytes[i];
            if c == b'[' {
                bracket_depth += 1;
                i += 1;
            } else if c == b']' && bracket_depth > 0 {
                bracket_depth -= 1;
                i += 1;
            } else if bracket_depth == 0 && (c == b' ' || c == b'\t' || c == b'(' || c == b')') {
                break;
            } else {
                i += 1;
            }
        }
        let atom = String::from_utf8_lossy(&bytes[start..i]).into_owned();
        if !atom.is_empty() {
            out.push(Tok::Atom(atom));
        }
    }
}

fn parse_values(toks: &[Tok], pos: &mut usize) -> Vec<ImapVal> {
    let mut vals = Vec::new();
    while *pos < toks.len() {
        match &toks[*pos] {
            Tok::RParen => break,
            _ => {
                if let Some(v) = parse_one(toks, pos) {
                    vals.push(v);
                } else {
                    break;
                }
            }
        }
    }
    vals
}

fn parse_one(toks: &[Tok], pos: &mut usize) -> Option<ImapVal> {
    let tok = toks.get(*pos)?;
    *pos += 1;
    match tok {
        Tok::LParen => {
            let inner = parse_values(toks, pos);
            if matches!(toks.get(*pos), Some(Tok::RParen)) {
                *pos += 1;
            }
            Some(ImapVal::List(inner))
        }
        Tok::RParen => None,
        Tok::Bytes(b) => Some(ImapVal::Bytes(b.clone())),
        Tok::Atom(a) => {
            if a.eq_ignore_ascii_case("NIL") {
                Some(ImapVal::Nil)
            } else {
                Some(ImapVal::Atom(a.clone()))
            }
        }
    }
}

fn parse_namespace_list(val: &ImapVal) -> Vec<NamespaceEntry> {
    let Some(list) = val.as_list() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in list {
        if let Some(pair) = entry.as_list()
            && let Some(prefix) = pair.first().and_then(ImapVal::as_string_lossy)
        {
            let delim = pair
                .get(1)
                .and_then(ImapVal::as_string_lossy)
                .and_then(|s| s.chars().next());
            out.push(NamespaceEntry {
                prefix,
                delimiter: delim,
            });
        }
    }
    out
}

fn parse_namespace_frame(frame: &ResponseFrame) -> Option<Namespaces> {
    let toks = tokenize_frame(frame);
    let mut pos = 0;
    let vals = parse_values(&toks, &mut pos);
    // Expected: * NAMESPACE <personal> <other_users> <shared>
    if vals.len() < 5 {
        return None;
    }
    if vals[0].as_string_lossy().as_deref() != Some("*") {
        return None;
    }
    if !vals[1]
        .as_string_lossy()
        .is_some_and(|s| s.eq_ignore_ascii_case("NAMESPACE"))
    {
        return None;
    }
    Some(Namespaces {
        personal: parse_namespace_list(&vals[2]),
        other_users: parse_namespace_list(&vals[3]),
        shared: parse_namespace_list(&vals[4]),
    })
}

fn parse_list_frame(frame: &ResponseFrame) -> Option<RawListedFolder> {
    let toks = tokenize_frame(frame);
    let mut pos = 0;
    let vals = parse_values(&toks, &mut pos);
    // Expected: * LIST|XLIST (<attrs>) "<delim>"|NIL <mailbox-name>
    if vals.len() < 5 {
        return None;
    }
    if vals[0].as_string_lossy().as_deref() != Some("*") {
        return None;
    }
    if !vals[1]
        .as_string_lossy()
        .is_some_and(|s| s.eq_ignore_ascii_case("LIST") || s.eq_ignore_ascii_case("XLIST"))
    {
        return None;
    }
    let attrs: Vec<String> = vals[2]
        .as_list()?
        .iter()
        .filter_map(ImapVal::as_string_lossy)
        .collect();
    let delimiter = vals[3].as_string_lossy().and_then(|s| s.chars().next());
    let wire_name = vals[4].as_string_lossy()?;
    Some(RawListedFolder {
        wire_name,
        delimiter,
        attrs,
        status: None,
    })
}

fn parse_status_frame(frame: &ResponseFrame) -> Option<(String, FolderStatus)> {
    let toks = tokenize_frame(frame);
    let mut pos = 0;
    let vals = parse_values(&toks, &mut pos);
    // Expected: * STATUS <mailbox> (MESSAGES n UIDNEXT n UIDVALIDITY n)
    if vals.len() < 4 {
        return None;
    }
    if vals[0].as_string_lossy().as_deref() != Some("*") {
        return None;
    }
    if !vals[1]
        .as_string_lossy()
        .is_some_and(|s| s.eq_ignore_ascii_case("STATUS"))
    {
        return None;
    }
    let name = vals[2].as_string_lossy()?;
    let list = vals[3].as_list()?;
    let mut st = FolderStatus::default();
    let mut i = 0;
    while i + 1 < list.len() {
        if let (Some(k), Some(v)) = (
            list[i].as_string_lossy(),
            list[i + 1]
                .as_string_lossy()
                .and_then(|s| s.parse::<u32>().ok()),
        ) {
            match k.to_ascii_uppercase().as_str() {
                "MESSAGES" => st.exists = Some(v),
                "UIDVALIDITY" => st.uid_validity = Some(v),
                "UIDNEXT" => st.uid_next = Some(v),
                _ => {}
            }
        }
        i += 2;
    }
    Some((name, st))
}

fn collect_list_and_status_frames(
    frames: &[ResponseFrame],
    out: &mut BTreeMap<String, RawListedFolder>,
) {
    let mut statuses: HashMap<String, FolderStatus> = HashMap::new();
    for frame in frames {
        if let Some(listed) = parse_list_frame(frame) {
            out.entry(listed.wire_name.clone())
                .and_modify(|existing| {
                    for attr in &listed.attrs {
                        if !existing.attrs.iter().any(|a| a.eq_ignore_ascii_case(attr)) {
                            existing.attrs.push(attr.clone());
                        }
                    }
                    if existing.delimiter.is_none() {
                        existing.delimiter = listed.delimiter;
                    }
                })
                .or_insert(listed);
        } else if let Some((name, st)) = parse_status_frame(frame) {
            statuses.insert(name, st);
        }
    }
    for (name, st) in statuses {
        if let Some(entry) = out.get_mut(&name) {
            entry.status = Some(st);
        }
    }
}

type ParsedFetchItems = (Option<u32>, Vec<(String, ImapVal)>);

/// Parse `* <seq> FETCH (...)` OR RFC 9586 `* <uid> UIDFETCH (...)`.
/// Returns `(uid_hint_if_uidfetch, key_val_pairs)`.
fn parse_fetch_items(frame: &ResponseFrame) -> Option<ParsedFetchItems> {
    let toks = tokenize_frame(frame);
    let mut pos = 0;
    let vals = parse_values(&toks, &mut pos);
    if vals.len() < 4 {
        return None;
    }
    if vals[0].as_string_lossy().as_deref() != Some("*") {
        return None;
    }
    let verb = vals[2].as_string_lossy()?;
    let is_uidfetch = verb.eq_ignore_ascii_case("UIDFETCH");
    if !verb.eq_ignore_ascii_case("FETCH") && !is_uidfetch {
        return None;
    }
    let uid_hint = if is_uidfetch {
        vals[1]
            .as_string_lossy()
            .and_then(|s| s.parse::<u32>().ok())
    } else {
        None
    };
    let list = vals[3].as_list()?;
    let mut pairs = Vec::with_capacity(list.len() / 2);
    let mut idx = 0;
    while idx + 1 < list.len() {
        if let Some(key) = list[idx].as_string_lossy() {
            pairs.push((key.to_ascii_uppercase(), list[idx + 1].clone()));
        }
        idx += 2;
    }
    Some((uid_hint, pairs))
}

fn find_value<'a>(items: &'a [(String, ImapVal)], key: &str) -> Option<&'a ImapVal> {
    items
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
}

fn find_str(items: &[(String, ImapVal)], key: &str) -> Option<String> {
    find_value(items, key).and_then(ImapVal::as_string_lossy)
}

/// Read the `EMAILID` or `THREADID` object id from one FETCH item list.
///
/// RFC 8474 servers send each id as its own item: `EMAILID (id)`. `OBJECTID+`
/// servers send one `OBJECTID` item holding key-value pairs in any order, such
/// as `OBJECTID (EMAILID id THREADID id)`, and unknown keys are ignored. A
/// single-value `OBJECTID (id)` or bare atom still reads as the email id.
fn object_id(items: &[(String, ImapVal)], name: &str) -> Option<String> {
    let non_empty = |v: &ImapVal| v.as_string_lossy().filter(|s| !s.is_empty());
    if let Some(val) = find_value(items, name) {
        return match val.as_list() {
            Some(list) => list.first().and_then(non_empty),
            None => non_empty(val),
        };
    }
    let val = find_value(items, "OBJECTID")?;
    let Some(list) = val.as_list() else {
        return if name == "EMAILID" {
            non_empty(val)
        } else {
            None
        };
    };
    if list.len() == 1 {
        return if name == "EMAILID" {
            non_empty(&list[0])
        } else {
            None
        };
    }
    list.chunks_exact(2)
        .find(|pair| {
            pair[0]
                .as_string_lossy()
                .is_some_and(|key| key.eq_ignore_ascii_case(name))
        })
        .and_then(|pair| non_empty(&pair[1]))
}

fn find_u32(items: &[(String, ImapVal)], key: &str) -> Option<u32> {
    find_str(items, key)?.parse().ok()
}

fn find_u64(items: &[(String, ImapVal)], key: &str) -> Option<u64> {
    find_str(items, key)?.parse().ok()
}

fn find_list<'a>(items: &'a [(String, ImapVal)], key: &str) -> Option<&'a [ImapVal]> {
    find_value(items, key).and_then(ImapVal::as_list)
}

fn find_bytes<'a>(items: &'a [(String, ImapVal)], key: &str) -> Option<&'a [u8]> {
    find_value(items, key).and_then(ImapVal::as_bytes)
}

fn find_body_header_bytes(items: &[(String, ImapVal)]) -> Option<&[u8]> {
    items
        .iter()
        .find(|(k, _)| k.starts_with("BODY[HEADER"))
        .and_then(|(_, v)| v.as_bytes())
}

// ---------------------------------------------------------------------------
// BODYSTRUCTURE -> Part tree parser
// ---------------------------------------------------------------------------

fn param_map(val: Option<&ImapVal>) -> Vec<(String, String)> {
    let Some(list) = val.and_then(ImapVal::as_list) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < list.len() {
        if let (Some(k), Some(v)) = (list[i].as_string_lossy(), list[i + 1].as_string_lossy()) {
            out.push((k.to_ascii_lowercase(), v));
        }
        i += 2;
    }
    out
}

fn lookup_param(params: &[(String, String)], key: &str) -> Option<String> {
    params
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.clone())
}

fn extended_filename(params: &[(String, String)], name: &str) -> Option<String> {
    let prefix = format!("{name}*");
    let mut pieces = BTreeMap::new();
    for (key, value) in params {
        let Some(suffix) = key.strip_prefix(&prefix) else {
            continue;
        };
        let encoded = suffix.is_empty() || suffix.ends_with('*');
        let digits = suffix.strip_suffix('*').unwrap_or(suffix);
        let index: usize = if suffix.is_empty() {
            0
        } else {
            digits.parse().ok()?
        };
        if pieces.insert(index, (value.as_str(), encoded)).is_some() {
            return None;
        }
    }
    if pieces.is_empty() {
        return None;
    }
    let mut bytes = Vec::new();
    let mut charset = "utf-8";
    for (n, (index, (mut piece, encoded))) in pieces.into_iter().enumerate() {
        if n != index {
            return None;
        }
        if index == 0 && encoded {
            let (declared, tail) = piece.split_once('\'')?;
            let (_, value) = tail.split_once('\'')?;
            if !declared.is_empty() {
                charset = declared;
            }
            piece = value;
        }
        if encoded {
            bytes.extend(headers::percent_decoded(piece)?);
        } else {
            bytes.extend_from_slice(piece.as_bytes());
        }
    }
    let decoded =
        if charset.eq_ignore_ascii_case("utf-8") || charset.eq_ignore_ascii_case("us-ascii") {
            String::from_utf8(bytes).ok()?
        } else {
            mail_parser::decoders::charsets::map::charset_decoder(charset.as_bytes())?(&bytes)
        };
    (!decoded.is_empty() && !decoded.chars().any(char::is_control)).then_some(decoded)
}

/// Dovecot 2.4 folds RFC 2231 `filename*0*=utf-8''caf%C3; filename*1*=%A9.pdf`
/// into a plain `"filename"` parameter containing raw percent-escapes
/// (`"caf%C3%A9.pdf"`). Decode those cleanly while leaving literal ASCII `%`
/// filenames (e.g. `"100% done.pdf"`) untouched.
fn decode_dovecot_percent_filename(raw: &str) -> Option<String> {
    if !raw.contains('%') {
        return None;
    }
    // Strip optional RFC 2231 `charset'lang'` prefix if present.
    let value = if let Some((charset, tail)) = raw.split_once('\'')
        && let Some((_, rest)) = tail.split_once('\'')
        && (charset.eq_ignore_ascii_case("utf-8") || charset.is_empty())
    {
        rest
    } else {
        raw
    };
    let bytes = headers::percent_decoded(value)?;
    let decoded = String::from_utf8(bytes).ok()?;
    // Only substitute when percent-decoding actually produced non-ASCII UTF-8
    // without control characters (protects ordinary `"50%off.pdf"` filenames).
    if decoded != raw && !decoded.is_ascii() && !decoded.chars().any(char::is_control) {
        Some(decoded)
    } else {
        None
    }
}

fn filename_param(params: &[(String, String)], name: &str) -> Option<String> {
    if let Some(ext) = extended_filename(params, name) {
        return Some(ext);
    }
    let plain = lookup_param(params, name)?;
    if let Some(rfc2047) = headers::decode_rfc2047_word(&plain) {
        return Some(rfc2047);
    }
    if let Some(folded) = decode_dovecot_percent_filename(&plain) {
        return Some(folded);
    }
    Some(plain)
}

fn parse_disposition(val: Option<&ImapVal>) -> (Option<String>, Option<String>) {
    let Some(list) = val.and_then(ImapVal::as_list) else {
        return (None, None);
    };
    let disp = list
        .first()
        .and_then(ImapVal::as_string_lossy)
        .map(|s| s.to_ascii_lowercase());
    let params = param_map(list.get(1));
    let filename = filename_param(&params, "filename");
    (disp, filename)
}

fn parse_bodystructure(val: &ImapVal, path: Vec<u32>) -> Part {
    let Some(list) = val.as_list() else {
        return Part::default();
    };
    if list.is_empty() {
        return Part::default();
    }
    if list[0].as_list().is_some() {
        let mut child_vals = Vec::new();
        let mut idx = 0;
        while idx < list.len() && list[idx].as_list().is_some() {
            child_vals.push(&list[idx]);
            idx += 1;
        }
        let subtype = list
            .get(idx)
            .and_then(ImapVal::as_string_lossy)
            .unwrap_or_else(|| "mixed".into())
            .to_ascii_lowercase();
        let params = param_map(list.get(idx + 1));
        let (disposition, disp_filename) = parse_disposition(list.get(idx + 2));
        let mut out = Part {
            path: path.clone(),
            mime: format!("multipart/{subtype}"),
            start: lookup_param(&params, "start"),
            disposition,
            filename: disp_filename.or_else(|| filename_param(&params, "name")),
            ..Part::default()
        };
        for (i, child) in child_vals.into_iter().enumerate() {
            let mut p = path.clone();
            p.push(i as u32 + 1);
            out.children.push(parse_bodystructure(child, p));
        }
        return out;
    }

    let ctype = list
        .first()
        .and_then(ImapVal::as_string_lossy)
        .unwrap_or_else(|| "text".into())
        .to_ascii_lowercase();
    let subtype = list
        .get(1)
        .and_then(ImapVal::as_string_lossy)
        .unwrap_or_else(|| "plain".into())
        .to_ascii_lowercase();
    let params = param_map(list.get(2));
    let content_id = list.get(3).and_then(ImapVal::as_string_lossy);
    let encoding = list
        .get(5)
        .and_then(ImapVal::as_string_lossy)
        .map(|s| s.to_ascii_lowercase());
    let size = list
        .get(6)
        .and_then(ImapVal::as_string_lossy)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let disp_idx = if ctype == "text" {
        9
    } else if ctype == "message" && subtype == "rfc822" {
        11
    } else {
        8
    };
    let (disposition, disp_filename) = parse_disposition(list.get(disp_idx));
    Part {
        path: if path.is_empty() { vec![1] } else { path },
        mime: format!("{ctype}/{subtype}"),
        charset: lookup_param(&params, "charset"),
        format: lookup_param(&params, "format"),
        delsp: lookup_param(&params, "delsp"),
        method: lookup_param(&params, "method"),
        start: None,
        content_id,
        encoding,
        disposition,
        filename: disp_filename.or_else(|| filename_param(&params, "name")),
        provider_part_id: None,
        size,
        children: Vec::new(),
    }
}

/// Parse an RFC 3501 `INTERNALDATE` (`"18-Nov-2026 10:16:00 -0700"`) into Unix ms.
#[must_use]
pub fn parse_internaldate_ms(raw: &str) -> Option<i64> {
    let trimmed = raw.trim();
    if let Ok(ts) = Timestamp::strptime("%d-%b-%Y %H:%M:%S %z", trimmed) {
        return Some(ts.as_millisecond());
    }
    if let Ok(ts) = Timestamp::strptime("%e-%b-%Y %H:%M:%S %z", trimmed) {
        return Some(ts.as_millisecond());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_only_guard_refuses_mutating_and_non_peek_commands() {
        for bad in [
            "s1 SELECT INBOX",
            "s1 UID STORE 1 +FLAGS (\\Seen)",
            "s1 STORE 1 +FLAGS (\\Deleted)",
            "s1 CLOSE",
            "s1 EXPUNGE",
            "s1 UID EXPUNGE 1:2",
            "s1 APPEND INBOX {5}",
            "s1 DELETE Trash",
            "s1 COPY 1:2 Archive",
            "s1 MOVE 1:2 Archive",
            "s1 CREATE Hack",
            "s1 RENAME INBOX Other",
            "s1 UID SEARCH ALL",
            "s1 UID SEARCH RETURN (SAVE) ALL",
            "s1 UID SEARCH RETURN (\"SAVE\") ALL",
            "s1 UID SEARCH RETURN (ALL \"SAVE\") ALL",
            "s1 UID SEARCH SAVE ALL",
            "s1 UID SEARCH HEADER MESSAGE-ID \"x\" SAVE",
            "s1 UID SEARCH HEADER MESSAGE-ID \"x\\\\\" SAVE",
            "s1 FETCH 1:5 (FLAGS)",
            "s1 FETCH 1:5 (BODY[1])",
            "s1 UID FETCH 1 BODY[]",
            "s1 UID FETCH 1 (BODY[1])",
            "s1 UID FETCH 1 (BINARY[1])",
            "s1 UID FETCH 1 (RFC822)",
            "s1 UID FETCH 1 (RFC822.TEXT)",
            "s1 AUTHENTICATE EXTERNAL =",
            "s1 ENABLE CONDSTORE",
            "s1 STARTTLS extra",
            "s1 NOOP\r\ns2 EXPUNGE",
        ] {
            assert!(checked_command(bad).is_err(), "expected refusal for: {bad}");
        }
        assert_eq!(
            checked_command(
                "s1 UID FETCH 1:250 (UID FLAGS BODYSTRUCTURE BODY.PEEK[HEADER.FIELDS (FROM TO)])"
            )
            .unwrap(),
            "UID FETCH"
        );
        assert_eq!(checked_command("s2 LIST \"\" \"*\"").unwrap(), "LIST");
        assert_eq!(checked_command("s2 XLIST \"\" \"*\"").unwrap(), "XLIST");
        assert_eq!(checked_command("s2 NAMESPACE").unwrap(), "NAMESPACE");
        assert_eq!(checked_command("s2 STARTTLS").unwrap(), "STARTTLS");
        assert_eq!(
            checked_command("s2 AUTHENTICATE PLAIN").unwrap(),
            "AUTHENTICATE"
        );
        assert_eq!(
            checked_command("s2 ENABLE UTF8=ACCEPT UIDONLY").unwrap(),
            "ENABLE"
        );
        assert_eq!(checked_command("s2 FETCH 1:2000 (UID)").unwrap(), "FETCH");
        assert_eq!(
            checked_command("s2 UID SEARCH RETURN (ALL) UID 1:*").unwrap(),
            "UID SEARCH"
        );
        assert_eq!(
            checked_command("s2 UID SEARCH X-GM-MSGID 123456789").unwrap(),
            "UID SEARCH"
        );
        assert_eq!(
            checked_command("s2 UID SEARCH EMAILID M-save_1").unwrap(),
            "UID SEARCH"
        );
        assert_eq!(
            checked_command("s2 UID SEARCH HEADER MESSAGE-ID \"1.save\\\"2@save.example.org\"")
                .unwrap(),
            "UID SEARCH"
        );
        assert_eq!(
            checked_command("s2 UID SEARCH HEADER MESSAGE-ID \"<abc@example.com>\"").unwrap(),
            "UID SEARCH"
        );
        assert_eq!(
            checked_command("s3 EXAMINE \"[Gmail]/All Mail\"").unwrap(),
            "EXAMINE"
        );
        assert_eq!(checked_command("s4 UNSELECT").unwrap(), "UNSELECT");
    }

    #[test]
    fn audited_stream_blocks_smuggling_in_sasl_and_literal_tails() {
        let (mut stream, _) = AuditedStream::new(Vec::<u8>::new());
        stream.write_all(b"s1 AUTHENTICATE PLAIN\r\n").unwrap();
        // Valid pure base64 SASL continuation passes.
        stream.write_all(b"AGFsaWNlAHNlY3JldA==\r\n").unwrap();
        // Any command smuggling inside SASL continuation is rejected.
        assert!(stream.write_all(b"s2 EXPUNGE\r\n").is_err());
        assert!(
            stream
                .write_all(b"s2 STORE 1 +FLAGS (\\Deleted)\r\n")
                .is_err()
        );
        stream.finish_sasl();

        // Synchronizing literal LOGIN passes exact payload bytes safely.
        let (mut lit_stream, _) = AuditedStream::new(Vec::<u8>::new());
        lit_stream.write_all(b"s1 LOGIN {5}\r\n").unwrap();
        lit_stream.write_all(b"alice").unwrap();
        lit_stream.write_all(b" {6}\r\n").unwrap();
        lit_stream.write_all(b"s-ecrt").unwrap();
        lit_stream.write_all(b"\r\n").unwrap();
        // Smuggled verb in literal tail is refused.
        let (mut bad_tail, _) = AuditedStream::new(Vec::<u8>::new());
        bad_tail.write_all(b"s1 LOGIN {5}\r\n").unwrap();
        bad_tail.write_all(b"alice").unwrap();
        assert!(bad_tail.write_all(b" EXPUNGE\r\n").is_err());
    }

    #[test]
    fn starttls_rejects_trailing_plaintext_injection() {
        let injected =
            b"* OK [CAPABILITY IMAP4rev1 STARTTLS] ready\r\ns1 OK Begin TLS\r\n* OK injected\r\n";
        #[derive(Debug)]
        struct BufSock<'a>(&'a [u8], usize);
        impl Read for BufSock<'_> {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                let avail = &self.0[self.1..];
                let n = avail.len().min(buf.len());
                buf[..n].copy_from_slice(&avail[..n]);
                self.1 += n;
                Ok(n)
            }
        }
        impl Write for BufSock<'_> {
            fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
                Ok(buf.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let err = perform_starttls_negotiation(BufSock(injected, 0)).unwrap_err();
        assert!(matches!(err, EmailError::TlsFailed(_)), "got {err:?}");
    }

    #[test]
    fn parses_bodystructure_multipart_with_inline_and_attachment() {
        let line = b"* 1 FETCH (UID 42 BODYSTRUCTURE (((\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\" \"FORMAT\" \"flowed\") NIL NIL \"QUOTED-PRINTABLE\" 120 4 NIL NIL NIL)(\"TEXT\" \"HTML\" (\"CHARSET\" \"UTF-8\") NIL NIL \"QUOTED-PRINTABLE\" 340 8 NIL NIL NIL) \"ALTERNATIVE\" (\"BOUNDARY\" \"alt\") NIL NIL)(\"APPLICATION\" \"PDF\" (\"NAME\" \"agenda.pdf\") NIL NIL \"BASE64\" 8192 NIL (\"ATTACHMENT\" (\"FILENAME\" \"agenda.pdf\")) NIL)(\"IMAGE\" \"PNG\" (\"NAME\" \"chart.png\") \"<cid1>\" NIL \"BASE64\" 2048 NIL (\"INLINE\" (\"FILENAME\" \"chart.png\")) NIL) \"MIXED\" (\"BOUNDARY\" \"mix\") NIL NIL))";
        let frame = ResponseFrame {
            segments: vec![Segment::Line(line.to_vec())],
        };
        let (_, items) = parse_fetch_items(&frame).expect("fetch items");
        assert_eq!(find_u32(&items, "UID"), Some(42));
        let tree = parse_bodystructure(find_value(&items, "BODYSTRUCTURE").unwrap(), Vec::new());
        assert_eq!(tree.mime, "multipart/mixed");
        assert_eq!(tree.children.len(), 3);
        let choice = crate::model::choose_body(&tree);
        assert_eq!(choice.plain.as_ref().unwrap().path, vec![1, 1]);
        assert_eq!(
            choice.plain.as_ref().unwrap().format.as_deref(),
            Some("flowed")
        );
        assert_eq!(choice.html.as_ref().unwrap().path, vec![1, 2]);
        assert_eq!(choice.skipped_attachments, 2);
        let h = Header {
            tree,
            ..Header::default()
        };
        assert_eq!(h.attachment_names(), vec!["agenda.pdf"]);
        assert_eq!(h.embedded_names(), vec!["chart.png"]);
    }

    #[test]
    fn classifies_rfc5530_and_provider_errors() {
        assert!(matches!(
            classify_imap_error(
                "NO [AUTHENTICATIONFAILED] Invalid credentials",
                ErrorContext::Auth
            ),
            EmailError::AuthFailed
        ));
        assert!(matches!(
            classify_imap_error(
                "NO [AUTHENTICATIONFAILED] Application-specific password required",
                ErrorContext::Auth
            ),
            EmailError::AppPasswordRequired
        ));
        assert!(matches!(
            classify_imap_error(
                "NO [WEBALERT https://example.com] Please log in via your web browser",
                ErrorContext::Auth
            ),
            EmailError::WebLoginRequired
        ));
        assert!(matches!(
            classify_imap_error("NO [EXPIRED] password expired", ErrorContext::Auth),
            EmailError::PasswordExpired
        ));
        assert!(matches!(
            classify_imap_error("NO [LIMIT] Too many connections", ErrorContext::General),
            EmailError::RateLimited(_)
        ));
        assert!(matches!(
            classify_imap_error("BAD Request is throttled.", ErrorContext::General),
            EmailError::RateLimited(_)
        ));
        assert!(matches!(
            classify_imap_error("NO [PRIVACYREQUIRED] TLS required", ErrorContext::Auth),
            EmailError::TlsFailed(_)
        ));
        let unavailable =
            classify_imap_error("NO [UNAVAILABLE] Temporary failure", ErrorContext::General);
        assert!(matches!(unavailable, EmailError::Unreachable(_)));
        assert_eq!(unavailable.sync_fault_reason(), Some("unreachable"));
        for (label, ctx) in [
            ("General", ErrorContext::General),
            ("Auth", ErrorContext::Auth),
        ] {
            let serverbug = classify_imap_error("NO [SERVERBUG] internal server error", ctx);
            assert!(
                matches!(serverbug, EmailError::Protocol(_)),
                "SERVERBUG in {label} should map to Protocol, got {serverbug:?}"
            );
            assert_eq!(serverbug.sync_fault_reason(), Some("sync_incomplete"));
            assert_eq!(serverbug.attention_reason(), None);
        }
        assert!(matches!(
            classify_imap_error(
                "NO User is authenticated but not connected.",
                ErrorContext::General
            ),
            EmailError::ImapDisabled
        ));
    }

    #[test]
    fn parses_literal8_quoted_body_and_uidfetch() {
        assert_eq!(parse_trailing_literal_len(b"BODY[1] ~{12}"), Some((8, 12)));
        assert_eq!(parse_trailing_literal_len(b"BODY[1] {12+}"), Some((8, 12)));
        let frame = ResponseFrame {
            segments: vec![Segment::Line(
                b"* 77 UIDFETCH (BODY[1] \"Hello quoted Yahoo\")".to_vec(),
            )],
        };
        let (hint, items) = parse_fetch_items(&frame).unwrap();
        assert_eq!(hint, Some(77));
        assert_eq!(
            find_bytes(&items, "BODY[1]"),
            Some(b"Hello quoted Yahoo".as_slice())
        );
    }

    #[test]
    fn compresses_uid_sets_and_parses_esearch() {
        assert_eq!(compress_uid_set(&[1, 2, 3, 5, 7, 8, 9]), "1:3,5,7:9");
        assert_eq!(
            parse_esearch_all("* ESEARCH (TAG \"s4\") UID ALL 1:3,10,500:501"),
            Some(vec![1, 2, 3, 10, 500, 501])
        );
    }

    #[test]
    fn parses_internaldate_rfc3501() {
        let ms = parse_internaldate_ms("18-Nov-2026 10:16:00 -0700").expect("timestamp");
        let ts = Timestamp::from_millisecond(ms).unwrap();
        assert_eq!(ts.to_string(), "2026-11-18T17:16:00Z");
    }
}

#[cfg(test)]
mod attachment_tests {
    use super::*;
    use std::io::Cursor;

    struct Replay {
        input: Cursor<Vec<u8>>,
        output: Vec<u8>,
    }
    impl Read for Replay {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.input.read(buf)
        }
    }
    impl Write for Replay {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.output.write(buf)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn connected(replies: &[u8]) -> (ImapClient<Replay>, Header, Part) {
        let mut input = b"* OK [CAPABILITY IMAP4rev1 X-GM-EXT-1] synthetic\r\ns1 OK [CAPABILITY IMAP4rev1 X-GM-EXT-1] login\r\n* CAPABILITY IMAP4rev1 X-GM-EXT-1\r\ns2 OK caps\r\n* LIST (\\All) \"/\" \"All Mail\"\r\ns3 OK list\r\n* 3 EXISTS\r\n* OK [UIDVALIDITY 42] fixture\r\ns4 OK [READ-ONLY] done\r\n".to_vec();
        input.extend_from_slice(replies);
        let client = ImapClient::from_stream(
            Replay {
                input: Cursor::new(input),
                output: vec![],
            },
            "test@example.invalid",
            "fixture",
        )
        .unwrap();
        let part = Part {
            mime: "application/pdf".into(),
            path: vec![2, 1],
            encoding: Some("base64".into()),
            size: 8,
            ..Part::default()
        };
        let header = Header {
            key: "gm:123".into(),
            gm_msgid: Some("123".into()),
            location: Location {
                uid: 17,
                uid_validity: 42,
                mailbox: "All Mail".into(),
            },
            tree: part.clone(),
            ..Header::default()
        };
        (client, header, part)
    }

    const IDENT: &str = "* 2 FETCH (UID 17 X-GM-MSGID 123)\r\ns5 OK checked\r\n";
    fn fetch_reply(item: &str) -> Vec<u8> {
        format!("{IDENT}* 2 FETCH (UID 17 X-GM-MSGID 123 {item})\r\ns6 OK read\r\n").into_bytes()
    }

    #[test]
    fn fetch_attachment_uses_one_exact_peek_and_preserves_binary_bytes() {
        let input = fetch_reply("BODY[2.1]<0> {8}\r\nAP8QgA==");
        let (mut client, h, p) = connected(&input);
        assert_eq!(
            client.fetch_attachment(&h, &p, 8, 4).unwrap().unwrap(),
            [0, 255, 16, 128]
        );
        assert_eq!(client.wire_audit().body_section_requests, 1);
        let sent = String::from_utf8(client.reader.get_ref().inner.output.clone()).unwrap();
        assert!(sent.ends_with(
            "s5 UID FETCH 17 (UID X-GM-MSGID)\r\ns6 UID FETCH 17 (UID X-GM-MSGID BODY.PEEK[2.1]<0.9>)\r\n"
        ));
    }

    #[test]
    fn fetches_multiple_ranges_in_order_and_requires_the_final_boundary() {
        let block = 256 * 1024;
        let mut input =
            format!("{IDENT}* 2 FETCH (UID 17 X-GM-MSGID 123 BODY[2.1]<0> {{{block}}}\r\n")
                .into_bytes();
        input.resize(input.len() + block, b'a');
        input.extend_from_slice(
            format!(
                ")\r\ns6 OK block\r\n* 2 FETCH (UID 17 X-GM-MSGID 123 BODY[2.1]<{block}> {{3}}\r\nend)\r\ns7 OK tail\r\n"
            )
            .as_bytes(),
        );
        let (mut client, h, mut p) = connected(&input);
        p.size = (block + 3) as u64;
        p.encoding = Some("binary".into());
        let data = client
            .fetch_attachment(&h, &p, block + 3, block + 3)
            .unwrap()
            .unwrap();
        assert_eq!(data.len(), block + 3);
        assert_eq!(&data[block..], b"end");
        let cmds = std::str::from_utf8(&client.reader.get_ref().inner.output).unwrap();
        assert!(cmds.contains("BODY.PEEK[2.1]<0.262144>"));
        assert!(cmds.contains("BODY.PEEK[2.1]<262144.4>"));
    }

    #[test]
    fn verifies_identity_and_budgets_before_requesting_bytes() {
        let (mut client, mut h, p) =
            connected(b"* 2 FETCH (UID 17 X-GM-MSGID 999)\r\ns5 OK checked\r\n");
        let cmds_before = client.wire_audit().commands;
        assert!(client.fetch_attachment(&h, &p, 7, 8).is_err());
        assert_eq!(client.wire_audit().commands, cmds_before);
        h.location.uid_validity = 43;
        assert!(client.fetch_attachment(&h, &p, 8, 8).unwrap().is_none());
        h.location.uid_validity = 42;
        assert!(client.fetch_attachment(&h, &p, 8, 8).unwrap().is_none());
        assert_eq!(client.wire_audit().body_section_requests, 0);
    }

    #[test]
    fn rejects_overlong_short_or_wrong_offset_and_bad_decoding() {
        for item in [
            "BODY[2.1]<0> {9}\r\nAP8QgA==Z",
            "BODY[2.1]<0> {4}\r\nAP8Q",
            "BODY[2.1]<0> {8}\r\ndx@xxA==",
            "BODY[2.1]<99> {8}\r\nAP8QgA==",
            "BODY[2.2]<0> {8}\r\nAP8QgA==",
            "BODY[2.1]<0> {4294967295}\r\n",
        ] {
            let (mut c, h, p) = connected(&fetch_reply(item));
            assert!(
                !matches!(c.fetch_attachment(&h, &p, 8, 8), Ok(Some(_))),
                "{item}"
            );
        }
        let (mut c, h, p) = connected(&fetch_reply("BODY[2.1]<0> {8}\r\nAP8QgA=="));
        assert!(c.fetch_attachment(&h, &p, 8, 3).is_err());
    }

    fn general_replay(after_examine: &str) -> ImapClient<Replay> {
        let cfg = ImapConnectionConfig {
            provider: crate::store::PROVIDER_IMAP.to_owned(),
            account: "alice@example.org".into(),
            account_subject: None,
            username: "alice@example.org".into(),
            password: "secret".into(),
            auth_mode: AuthMode::Password,
            oauth_access_token: None,
            oauth_provider_id: None,
            oauth_issuer: None,
            host: "imap.example.org".into(),
            port: 993,
            tls_mode: TlsMode::ImplicitTls,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        };
        let replies = concat!(
            "* OK [CAPABILITY IMAP4rev1] dovecot\r\n",
            "s1 OK login\r\n",
            "* CAPABILITY IMAP4rev1\r\n",
            "s2 OK caps\r\n",
            "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
            "s3 OK list\r\n",
            "* 1 EXISTS\r\n* OK [UIDVALIDITY 77] ok\r\ns4 OK [READ-ONLY] examined\r\n",
        );
        let replies = format!("{replies}{after_examine}");
        ImapClient::from_stream_with_config(
            Replay {
                input: Cursor::new(replies.as_bytes().to_vec()),
                output: vec![],
            },
            cfg,
        )
        .unwrap()
    }

    #[test]
    fn moved_to_unavailable_header_does_not_fetch_or_delete() {
        let mut client = general_replay(
            "* SEARCH 7\r\ns5 OK moved\r\ns6 NO [UNAVAILABLE] still unavailable\r\n",
        );
        let boxes = client.list_mailboxes().unwrap();
        let tracked = super::TrackedMessage {
            key: "moved".into(),
            locations: vec![],
            gm_msgid: None,
            email_id: None,
            message_id: Some("<moved@example.org>".into()),
        };
        let before = client.wire_audit().commands;
        let checks = client
            .verify_with_header_retries(
                &boxes,
                &[tracked],
                false,
                &[("Sent".to_string(), 77, 7)].into(),
            )
            .unwrap();
        assert_eq!(checks["moved"], super::RemoteMessageStatus::Unknown);
        assert_eq!(client.wire_audit().commands - before, 1);
    }
    #[test]
    fn general_imap_needs_complete_answers_before_deletion() {
        use super::RemoteMessageStatus::{InProviderTrash, Live, PermanentlyDeleted, Unknown};
        for (search, fetch, trash, status, count) in [
            ("* SEARCH", None, "* SEARCH", PermanentlyDeleted, 7),
            ("* SEARCH", None, "* SEARCH 4", InProviderTrash, 8),
            (
                "* SEARCH 7",
                Some("* 3 FETCH (UID 7 FLAGS (\\Deleted))"),
                "* SEARCH",
                InProviderTrash,
                8,
            ),
            (
                "* SEARCH 7",
                Some("* 3 FETCH (UID 7 FLAGS ())"),
                "* SEARCH",
                Live,
                2,
            ),
            ("* SEARCH 7", Some(""), "* SEARCH", Unknown, 2),
            (
                "* SEARCH 7",
                Some("* 3 FETCH (UID 8 FLAGS (\\Deleted))"),
                "* SEARCH",
                Unknown,
                2,
            ),
            (
                "* SEARCH 7 8",
                Some("* 3 FETCH (UID 7 FLAGS (\\Deleted))"),
                "* SEARCH",
                Unknown,
                2,
            ),
            (
                "* SEARCH 7",
                Some("* 3 FETCH (UID 7)"),
                "* SEARCH",
                Unknown,
                2,
            ),
            ("* ESEARCH ALL 7", None, "* SEARCH", Unknown, 1),
            ("* SEARCH malformed", None, "* SEARCH", Unknown, 1),
            ("* SEARCH 0", None, "* SEARCH", Unknown, 1),
            ("* SEARCH", None, "* SEARCH 4 ?", Unknown, 3),
        ] {
            let mut replies = String::new();
            let mut tag = 5;
            let mut add = |line: &str| {
                if !line.is_empty() {
                    replies.push_str(line);
                    replies.push_str("\r\n");
                }
                replies.push_str(&format!("s{tag} OK [READ-ONLY] ok\r\n"));
                tag += 1;
            };
            let raw = "Message-ID: <id@example.org>\r\n\r\n";
            let exact = |uid| {
                format!(
                    "* 3 FETCH (UID {uid} FLAGS (\\Deleted) BODY[HEADER.FIELDS (MESSAGE-ID)] {{{}}}\r\n{raw})",
                    raw.len()
                )
            };
            add(search);
            if let Some(row) = fetch {
                if row.contains("UID 7 FLAGS (\\Deleted)") {
                    add(&exact(7));
                } else {
                    add(row);
                }
            }
            for result in [trash, "* SEARCH"] {
                add("* 1 EXISTS\r\n* OK [UIDVALIDITY 77] ok");
                add(result);
                if result == "* SEARCH 4" {
                    add(&exact(4));
                }
            }
            // Junk holds a message, so the search has to find it.
            add(&exact(9));
            add("* SEARCH 9");
            let mut client = general_replay(&replies);
            let boxes = client.list_mailboxes().unwrap();
            client.trash_folders = vec!["Trash".into()];
            client.inferred_trash = false;
            client.spam_folders = vec!["Junk".into()];
            let tracked = super::TrackedMessage {
                key: "sample".into(),
                locations: vec![],
                gm_msgid: None,
                email_id: None,
                message_id: Some("<id@example.org>".into()),
            };
            let before = client.wire_audit().commands;
            let result = client
                .verify_live_messages(&boxes, &[tracked], false)
                .unwrap();
            assert_eq!(result["sample"], status, "{search} {fetch:?} {trash}");
            assert_eq!(
                client.wire_audit().commands - before,
                count,
                "{search} {fetch:?} {trash}"
            );
        }
    }

    #[test]
    fn general_imap_failed_single_fetch_is_not_an_expunge() {
        for fail in [false, true] {
            let last = if fail {
                "NO [UNAVAILABLE] later"
            } else {
                "OK expunged"
            };
            let mut client = general_replay(&format!(
                "s5 NO [UNAVAILABLE] later\r\ns6 NO [UNAVAILABLE] later\r\ns7 {last}\r\ns8 OK empty\r\ns9 OK empty\r\n"
            ));
            let mb = client.list_mailboxes().unwrap().remove(0);
            let mut batch = general_replay(&format!(
                "s5 NO [UNAVAILABLE] later\r\ns6 NO [UNAVAILABLE] later\r\ns7 {last}\r\ns8 OK empty\r\ns9 OK empty\r\n"
            ));
            let pin = batch.list_mailboxes().unwrap().remove(0);
            let (_, gaps) = batch.scan_uid_batch(&pin, &[1, 2, 3, 4]).unwrap();
            assert_eq!(gaps, if fail { vec![1] } else { vec![] });
            let result = client.scan_uids(&mb, &[1, 2, 3, 4]);
            if fail {
                assert!(
                    matches!(result, Err(EmailError::Unreachable(_))),
                    "{result:?}"
                );
            } else {
                assert!(result.unwrap().is_empty());
            }
        }
    }

    #[test]
    fn general_imap_missing_part_after_a_full_chunk_retries() {
        let block = 256 * 1024;
        let tail = "b".repeat(44 * 1024);
        let prefix = "a".repeat(block);
        let part = Part {
            mime: "text/plain".into(),
            path: vec![2],
            encoding: Some("7bit".into()),
            size: 300 * 1024,
            ..Part::default()
        };
        let header = Header {
            key: "mid:abc".into(),
            message_id: Some("m1@example.org".into()),
            size: 512,
            mailbox_role: FolderRole::Sent,
            location: Location {
                uid: 9,
                uid_validity: 77,
                mailbox: "Sent".into(),
            },
            tree: part.clone(),
            ..Header::default()
        };
        for (response, expected) in [
            (
                format!(
                    "* 1 FETCH (UID 9 BODY[2]<{block}> {{{}}}\r\n{tail})\r\n",
                    tail.len()
                ),
                Some(format!("{prefix}{tail}")),
            ),
            (
                format!("* 1 FETCH (UID 9 BODY[2]<{block}> {{0}}\r\n)\r\n"),
                Some(prefix.clone()),
            ),
            (
                format!("* 9 UIDFETCH (BODY[2]<{block}> {{1}}\r\nx)\r\n"),
                Some(format!("{prefix}x")),
            ),
            (
                format!("* 9 UIDFETCH (UID 10 BODY[2]<{block}> {{1}}\r\nx)\r\n"),
                None,
            ),
            (format!("* 9 FETCH (BODY[2]<{block}> {{1}}\r\nx)\r\n"), None),
            (String::new(), None),
            (
                format!("* 1 FETCH (UID 10 BODY[2]<{block}> {{1}}\r\nx)\r\n"),
                None,
            ),
            ("* 1 FETCH (UID 9 BODY[2]<0> {1}\r\nx)\r\n".into(), None),
        ] {
            let first = general_replay(&format!(
                "* 1 FETCH (UID 9 RFC822.SIZE 512 BODY[HEADER.FIELDS (MESSAGE-ID)] {{31}}\r\nMessage-ID: <m1@example.org>\r\n\r\n)\r\ns5 OK ident\r\n* 1 FETCH (UID 9 BODY[2]<0> {{{block}}}\r\n{prefix})\r\ns6 OK body\r\n{response}s7 OK body\r\n"
            ));
            let mut client = super::ReconnectingImapSource::with_initial(
                Box::new(first),
                || Ok(Box::new(general_replay("s5 OK gone\r\n"))),
                1,
                std::time::Duration::ZERO,
            );
            let result = client.fetch_attachment(&header, &part, 400 * 1024, 400 * 1024);
            if let Some(bytes) = expected {
                assert_eq!(result.unwrap().unwrap().as_slice(), bytes.as_bytes());
            } else {
                assert!(
                    result.is_err(),
                    "missing range after prefix must be retryable"
                );
            }
        }
    }

    #[test]
    fn general_imap_fetches_attachment_without_gm_msgid_tolerating_size_drift_and_unchunked() {
        // Non-Gmail IMAP server: no X-GM-EXT-1, no OBJECTID, verifies via Message-ID + size,
        // and returns 8 wire bytes when BODYSTRUCTURE announced 6 (size drift), plus unchunked reply.
        let mut client = general_replay(concat!(
            "* 1 FETCH (UID 9 RFC822.SIZE 512 BODY[HEADER.FIELDS (MESSAGE-ID)] {31}\r\nMessage-ID: <m1@example.org>\r\n\r\n)\r\n",
            "s5 OK ident\r\n",
            "* 1 FETCH (UID 9 BODY[2] {8}\r\nAP8QgA==)\r\n",
            "s6 OK body\r\n"
        ));
        let part = Part {
            mime: "application/pdf".into(),
            path: vec![2],
            encoding: Some("base64".into()),
            size: 6, // intentionally drifted from actual 8 wire bytes
            ..Part::default()
        };
        let header = Header {
            key: "mid:abc".into(),
            message_id: Some("m1@example.org".into()),
            size: 512,
            mailbox_role: FolderRole::Sent,
            location: Location {
                uid: 9,
                uid_validity: 77,
                mailbox: "Sent".into(),
            },
            tree: part.clone(),
            ..Header::default()
        };
        assert_eq!(
            client
                .fetch_attachment(&header, &part, 64, 64)
                .unwrap()
                .unwrap(),
            [0, 255, 16, 128]
        );
    }

    #[test]
    fn objectid_plus_compound_id_verifies_attachment_identity_and_rejects_another_message() {
        let fetch = |ident_id: &str| {
            let cfg = ImapConnectionConfig {
                provider: crate::store::PROVIDER_IMAP.to_owned(),
                account: "alice@example.org".into(),
                account_subject: None,
                username: "alice@example.org".into(),
                password: "secret".into(),
                auth_mode: AuthMode::Password,
                oauth_access_token: None,
                oauth_provider_id: None,
                oauth_issuer: None,
                host: "imap.example.org".into(),
                port: 993,
                tls_mode: TlsMode::ImplicitTls,
                ca_cert_pem: None,
                cert_sha256: None,
                sent_folder_override: None,
                extra_owner_aliases: Vec::new(),
            };
            let replies = format!(
                concat!(
                    "* OK [CAPABILITY IMAP4rev1 OBJECTID+] stalwart\r\n",
                    "s1 OK login\r\n",
                    "* CAPABILITY IMAP4rev1 OBJECTID+\r\n",
                    "s2 OK caps\r\n",
                    "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
                    "s3 OK list\r\n",
                    "* 1 EXISTS\r\n* OK [UIDVALIDITY 77] ok\r\ns4 OK [READ-ONLY] examined\r\n",
                    "* ENABLED OBJECTID+\r\n",
                    "* 1 FETCH (UID 9 OBJECTID (THREADID T1 EMAILID {}))\r\n",
                    "s5 OK ident\r\n",
                    "* 1 FETCH (UID 9 OBJECTID (EMAILID Ma1 THREADID T1) BODY[2] {{8}}\r\nAP8QgA==)\r\n",
                    "s6 OK body\r\n"
                ),
                ident_id
            );
            let mut client = ImapClient::from_stream_with_config(
                Replay {
                    input: Cursor::new(replies.into_bytes()),
                    output: vec![],
                },
                cfg,
            )
            .unwrap();
            let part = Part {
                mime: "application/pdf".into(),
                path: vec![2],
                encoding: Some("base64".into()),
                size: 8,
                ..Part::default()
            };
            let header = Header {
                key: "oid:Ma1".into(),
                email_id: Some("Ma1".into()),
                size: 512,
                mailbox_role: FolderRole::Sent,
                location: Location {
                    uid: 9,
                    uid_validity: 77,
                    mailbox: "Sent".into(),
                },
                tree: part.clone(),
                ..Header::default()
            };
            let bytes = client.fetch_attachment(&header, &part, 64, 64).unwrap();
            let sent = String::from_utf8(client.reader.get_ref().inner.output.clone()).unwrap();
            (bytes, sent)
        };
        let (bytes, sent) = fetch("Ma1");
        assert_eq!(bytes.unwrap(), [0, 255, 16, 128]);
        assert!(sent.ends_with(
            "s5 UID FETCH 9 (UID OBJECTID)\r\ns6 UID FETCH 9 (UID OBJECTID BODY.PEEK[2]<0.65>)\r\n"
        ));
        assert!(!sent.contains("EMAILID"));
        assert_eq!(fetch("Mz9").0, None);
    }

    #[test]
    fn fetch_attachment_propagates_serverbug_on_examine_but_treats_missing_mailbox_as_none() {
        let make_cfg = || ImapConnectionConfig {
            provider: crate::store::PROVIDER_IMAP.to_owned(),
            account: "alice@example.org".into(),
            account_subject: None,
            username: "alice@example.org".into(),
            password: "secret".into(),
            auth_mode: AuthMode::Password,
            oauth_access_token: None,
            oauth_provider_id: None,
            oauth_issuer: None,
            host: "imap.example.org".into(),
            port: 993,
            tls_mode: TlsMode::ImplicitTls,
            ca_cert_pem: None,
            cert_sha256: None,
            sent_folder_override: None,
            extra_owner_aliases: Vec::new(),
        };
        let part = Part {
            mime: "application/pdf".into(),
            path: vec![2],
            encoding: Some("base64".into()),
            size: 8,
            ..Part::default()
        };
        let header = Header {
            key: "mid:abc".into(),
            message_id: Some("m1@example.org".into()),
            size: 512,
            mailbox_role: FolderRole::Archive,
            location: Location {
                uid: 9,
                uid_validity: 77,
                mailbox: "Archive".into(),
            },
            tree: part.clone(),
            ..Header::default()
        };

        let serverbug_replies = concat!(
            "* OK [CAPABILITY IMAP4rev1] dovecot\r\n",
            "s1 OK login\r\n",
            "* CAPABILITY IMAP4rev1\r\n",
            "s2 OK caps\r\n",
            "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
            "s3 OK list\r\n",
            "* 1 EXISTS\r\n* OK [UIDVALIDITY 77] ok\r\ns4 OK [READ-ONLY] examined\r\n",
            "s5 NO [SERVERBUG] temporary backend failure\r\n",
        );
        let mut serverbug_client = ImapClient::from_stream_with_config(
            Replay {
                input: Cursor::new(serverbug_replies.as_bytes().to_vec()),
                output: vec![],
            },
            make_cfg(),
        )
        .unwrap();
        let err = serverbug_client
            .fetch_attachment(&header, &part, 64, 64)
            .expect_err("NO [SERVERBUG] during EXAMINE must propagate rather than drop attachment");
        assert!(matches!(err, EmailError::Protocol(_)), "got {err:?}");
        assert_eq!(err.sync_fault_reason(), Some("sync_incomplete"));

        let missing_replies = concat!(
            "* OK [CAPABILITY IMAP4rev1] dovecot\r\n",
            "s1 OK login\r\n",
            "* CAPABILITY IMAP4rev1\r\n",
            "s2 OK caps\r\n",
            "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
            "s3 OK list\r\n",
            "* 1 EXISTS\r\n* OK [UIDVALIDITY 77] ok\r\ns4 OK [READ-ONLY] examined\r\n",
            "s5 NO [NONEXISTENT] Mailbox doesn't exist\r\n",
        );
        let mut missing_client = ImapClient::from_stream_with_config(
            Replay {
                input: Cursor::new(missing_replies.as_bytes().to_vec()),
                output: vec![],
            },
            make_cfg(),
        )
        .unwrap();
        assert!(
            missing_client
                .fetch_attachment(&header, &part, 64, 64)
                .expect("missing mailbox should return Ok(None)")
                .is_none()
        );
    }

    #[test]
    fn extended_names_dovecot_folded_percent_and_rfc2047_decode_from_bodystructure() {
        for (params, expected) in [
            (r#""FILENAME*" "utf-8''caf%C3%A9.pdf""#, "café.pdf"),
            (
                r#""FILENAME*1*" "%A9.pdf" "FILENAME*0*" "utf-8''caf%C3""#,
                "café.pdf",
            ),
            // Dovecot 2.4 folded RFC 2231 continuation inside plain "FILENAME"
            (r#""FILENAME" "caf%C3%A9.pdf""#, "café.pdf"),
            // RFC 2047 encoded-word inside plain "FILENAME"
            (r#""FILENAME" "=?UTF-8?B?Y2Fmw6kucGRm?=""#, "café.pdf"),
            // Literal ASCII `%` must NOT be corrupted.
            (r#""FILENAME" "100% done.pdf""#, "100% done.pdf"),
        ] {
            let line = format!(
                r#"* 1 FETCH (UID 42 BODYSTRUCTURE ("APPLICATION" "OCTET-STREAM" NIL NIL NIL "BASE64" 8192 NIL ("ATTACHMENT" ({params})) NIL))"#
            );
            let frame = ResponseFrame {
                segments: vec![Segment::Line(line.into_bytes())],
            };
            let (_, items) = parse_fetch_items(&frame).unwrap();
            let part = parse_bodystructure(find_value(&items, "BODYSTRUCTURE").unwrap(), vec![]);
            assert_eq!(part.filename.as_deref(), Some(expected), "params={params}");
        }
    }
}
