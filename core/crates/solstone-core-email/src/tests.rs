// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Unit and integration tests for `solstone-core-email`, including an
//! in-memory RFC 3501 + Gmail mock IMAP server and a synthetic labelled
//! extraction corpus proving zero owner-written spans lost.

use std::collections::BTreeSet;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::sync::mpsc;
use std::thread;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;
use tempfile::TempDir;

use crate::choice::{compute_accounting, detect_folder_cap};
use crate::error::EmailError;
use crate::extract::{self, CAP_CHARS, Evidence, cap_text, owner_fallback_text};
use crate::imap::{ImapClient, ImapSource};
use crate::model::{MessageType, RangePreset};
use crate::select::{LeftOutBucket, ParentMatchRule};
use crate::store;
use crate::sync::{self, SyncOptions};
use crate::text::loose;

// ---------------------------------------------------------------------------
// In-memory duplex stream & mock RFC 3501 + Gmail IMAP server
// ---------------------------------------------------------------------------

struct ChannelStream {
    rx: mpsc::Receiver<Vec<u8>>,
    tx: mpsc::Sender<Vec<u8>>,
    buf: Vec<u8>,
    pos: usize,
}

impl Read for ChannelStream {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        while self.pos >= self.buf.len() {
            match self.rx.recv() {
                Ok(chunk) => {
                    self.buf = chunk;
                    self.pos = 0;
                }
                Err(_) => return Ok(0),
            }
        }
        let avail = &self.buf[self.pos..];
        let n = avail.len().min(out.len());
        out[..n].copy_from_slice(&avail[..n]);
        self.pos += n;
        Ok(n)
    }
}

impl Write for ChannelStream {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.tx
            .send(data.to_vec())
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "peer closed"))?;
        Ok(data.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn duplex_streams() -> (ChannelStream, ChannelStream) {
    let (a_tx, b_rx) = mpsc::channel();
    let (b_tx, a_rx) = mpsc::channel();
    (
        ChannelStream {
            rx: a_rx,
            tx: a_tx,
            buf: Vec::new(),
            pos: 0,
        },
        ChannelStream {
            rx: b_rx,
            tx: b_tx,
            buf: Vec::new(),
            pos: 0,
        },
    )
}

#[derive(Clone)]
struct MockMessage {
    uid: u32,
    gm_msgid: String,
    gm_thrid: String,
    labels: Vec<String>,
    flags: Vec<String>,
    internal_date: String,
    bodystructure: String,
    raw_headers: String,
    /// `(part_path, mime_header, body_bytes)`
    parts: Vec<(String, String, String)>,
}

#[derive(Clone)]
struct MockServerConfig {
    expected_user: String,
    expected_pass: String,
    imap_disabled: bool,
    hide_all_mail: bool,
    hide_trash: bool,
    hide_spam: bool,
    uid_validity: u32,
    exists_override: Option<u32>,
    trash_exists_override: Option<u32>,
    messages: Vec<MockMessage>,
    trash_messages: Vec<MockMessage>,
    spam_messages: Vec<MockMessage>,
}

impl MockServerConfig {
    fn spawn(self) -> (ChannelStream, thread::JoinHandle<Vec<String>>) {
        let (client_stream, server_stream) = duplex_streams();
        let handle = thread::spawn(move || serve_mock_imap(server_stream, self));
        (client_stream, handle)
    }
}

fn serve_mock_imap<S: Read + Write>(stream: S, cfg: MockServerConfig) -> Vec<String> {
    let mut reader = BufReader::new(stream);
    let mut commands = Vec::new();
    let send = |r: &mut BufReader<S>, s: &[u8]| {
        let _ = r.get_mut().write_all(s);
        let _ = r.get_mut().flush();
    };
    send(
        &mut reader,
        b"* OK [CAPABILITY IMAP4rev1 X-GM-EXT-1] Gimap ready for requests\r\n",
    );

    let mut selected_mailbox = "[Gmail]/All Mail".to_owned();
    let mut line = String::new();
    loop {
        line.clear();
        let Ok(n) = reader.read_line(&mut line) else {
            break;
        };
        if n == 0 {
            break;
        }
        let trimmed = line.trim_end_matches(['\r', '\n']).to_owned();
        commands.push(trimmed.clone());
        let Some((tag, rest)) = trimmed.split_once(' ') else {
            break;
        };
        let upper = rest.to_ascii_uppercase();
        if upper == "CAPABILITY" {
            send(&mut reader, b"* CAPABILITY IMAP4rev1 X-GM-EXT-1\r\n");
            send(&mut reader, format!("{tag} OK Success\r\n").as_bytes());
        } else if upper.starts_with("LOGIN ") {
            if cfg.imap_disabled {
                send(
                    &mut reader,
                    format!("{tag} NO [ALERT] Your account is not enabled for IMAP use.\r\n")
                        .as_bytes(),
                );
            } else if rest.contains(&cfg.expected_user) && rest.contains(&cfg.expected_pass) {
                send(
                    &mut reader,
                    format!("{tag} OK authenticated (Success)\r\n").as_bytes(),
                );
            } else {
                send(
                    &mut reader,
                    format!("{tag} NO [AUTHENTICATIONFAILED] Invalid credentials (Failure)\r\n")
                        .as_bytes(),
                );
            }
        } else if upper.starts_with("LIST ") {
            send(&mut reader, b"* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n");
            if !cfg.hide_all_mail {
                send(
                    &mut reader,
                    b"* LIST (\\All \\HasNoChildren) \"/\" \"[Gmail]/All Mail\"\r\n",
                );
            }
            if !cfg.hide_trash {
                send(
                    &mut reader,
                    b"* LIST (\\Trash \\HasNoChildren) \"/\" \"[Gmail]/Trash\"\r\n",
                );
            }
            if !cfg.hide_spam {
                send(
                    &mut reader,
                    b"* LIST (\\Junk \\HasNoChildren) \"/\" \"[Gmail]/Spam\"\r\n",
                );
            }
            send(&mut reader, format!("{tag} OK Success\r\n").as_bytes());
        } else if upper.starts_with("EXAMINE ") {
            let target = rest["EXAMINE ".len()..].trim().trim_matches('"');
            selected_mailbox = target.to_owned();
            let active_msgs: &[MockMessage] = if selected_mailbox == "[Gmail]/Trash" {
                &cfg.trash_messages
            } else if selected_mailbox == "[Gmail]/Spam" {
                &cfg.spam_messages
            } else {
                &cfg.messages
            };
            let exists = if selected_mailbox == "[Gmail]/All Mail" {
                cfg.exists_override.unwrap_or(active_msgs.len() as u32)
            } else if selected_mailbox == "[Gmail]/Trash" {
                cfg.trash_exists_override
                    .unwrap_or(active_msgs.len() as u32)
            } else {
                active_msgs.len() as u32
            };
            let uid_next = active_msgs
                .iter()
                .map(|m| m.uid)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            send(&mut reader, format!("* {exists} EXISTS\r\n").as_bytes());
            send(
                &mut reader,
                format!("* OK [UIDVALIDITY {}] UIDs valid.\r\n", cfg.uid_validity).as_bytes(),
            );
            send(
                &mut reader,
                format!("* OK [UIDNEXT {uid_next}] Predicted next UID.\r\n").as_bytes(),
            );
            send(
                &mut reader,
                format!("{tag} OK [READ-ONLY] {selected_mailbox} selected. (Success)\r\n")
                    .as_bytes(),
            );
        } else if upper.starts_with("UID SEARCH ") {
            let active_msgs: &[MockMessage] = if selected_mailbox == "[Gmail]/Trash" {
                &cfg.trash_messages
            } else if selected_mailbox == "[Gmail]/Spam" {
                &cfg.spam_messages
            } else {
                &cfg.messages
            };
            let after = rest["UID SEARCH ".len()..].trim();
            let mut matched: Vec<String> = Vec::new();
            if let Some(id) = after
                .strip_prefix("X-GM-MSGID ")
                .or_else(|| after.strip_prefix("x-gm-msgid "))
            {
                let wanted = id.trim().trim_matches('"');
                for msg in active_msgs {
                    if msg.gm_msgid == wanted {
                        matched.push(msg.uid.to_string());
                    }
                }
            }
            if matched.is_empty() {
                send(&mut reader, b"* SEARCH\r\n");
            } else {
                send(
                    &mut reader,
                    format!("* SEARCH {}\r\n", matched.join(" ")).as_bytes(),
                );
            }
            send(
                &mut reader,
                format!("{tag} OK SEARCH completed\r\n").as_bytes(),
            );
        } else if upper.starts_with("UID FETCH ") {
            let active_msgs: &[MockMessage] = if selected_mailbox == "[Gmail]/Trash" {
                &cfg.trash_messages
            } else if selected_mailbox == "[Gmail]/Spam" {
                &cfg.spam_messages
            } else {
                &cfg.messages
            };
            let after = &rest["UID FETCH ".len()..];
            let (uid_spec, attrs_spec) = after.split_once(' ').unwrap_or((after, ""));
            let matched_uids = parse_mock_uid_spec(uid_spec);
            let attrs_upper = attrs_spec.to_ascii_uppercase();
            let wants_headers = attrs_upper.contains("BODY.PEEK[HEADER.FIELDS");
            let wants_body = attrs_upper.contains("BODY.PEEK[");
            for (idx, msg) in active_msgs.iter().enumerate() {
                if !uid_matches(msg.uid, &matched_uids) {
                    continue;
                }
                let seq = idx + 1;
                let labels = msg
                    .labels
                    .iter()
                    .map(|l| {
                        if l.contains(' ') {
                            format!("\"{l}\"")
                        } else {
                            l.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let flags = msg.flags.join(" ");
                if wants_headers {
                    let hdr_bytes = msg.raw_headers.as_bytes();
                    let prefix = format!(
                        "* {seq} FETCH (UID {} FLAGS ({flags}) INTERNALDATE \"{}\" RFC822.SIZE 1024 X-GM-MSGID {} X-GM-THRID {} X-GM-LABELS ({labels}) BODYSTRUCTURE {} BODY[HEADER.FIELDS (MESSAGE-ID IN-REPLY-TO REFERENCES FROM TO CC DATE SUBJECT AUTO-SUBMITTED LIST-ID)] {{{}}}\r\n",
                        msg.uid,
                        msg.internal_date,
                        msg.gm_msgid,
                        msg.gm_thrid,
                        msg.bodystructure,
                        hdr_bytes.len()
                    );
                    send(&mut reader, prefix.as_bytes());
                    send(&mut reader, hdr_bytes);
                    send(&mut reader, b")\r\n");
                } else if !wants_body {
                    let line = format!(
                        "* {seq} FETCH (UID {} FLAGS ({flags}) X-GM-MSGID {} X-GM-LABELS ({labels}))\r\n",
                        msg.uid, msg.gm_msgid
                    );
                    send(&mut reader, line.as_bytes());
                } else {
                    // Body part fetch: look up requested part number.
                    let mut resp_buf = Vec::new();
                    resp_buf
                        .extend_from_slice(format!("* {seq} FETCH (UID {}", msg.uid).as_bytes());
                    for (part_num, mime_hdr, body_str) in &msg.parts {
                        let peek_mime = format!("BODY.PEEK[{part_num}.MIME]");
                        let peek_body = format!("BODY.PEEK[{part_num}]");
                        if attrs_upper.contains(&peek_mime) {
                            resp_buf.extend_from_slice(
                                format!(" BODY[{part_num}.MIME] {{{}}}\r\n", mime_hdr.len())
                                    .as_bytes(),
                            );
                            resp_buf.extend_from_slice(mime_hdr.as_bytes());
                        }
                        if attrs_upper.contains(&peek_body) {
                            resp_buf.extend_from_slice(
                                format!(" BODY[{part_num}] {{{}}}\r\n", body_str.len()).as_bytes(),
                            );
                            resp_buf.extend_from_slice(body_str.as_bytes());
                        }
                    }
                    resp_buf.extend_from_slice(b")\r\n");
                    send(&mut reader, &resp_buf);
                }
            }
            send(&mut reader, format!("{tag} OK Success\r\n").as_bytes());
        } else if upper.starts_with("LOGOUT") {
            send(&mut reader, b"* BYE LOGOUT Requested\r\n");
            send(&mut reader, format!("{tag} OK 73 good day\r\n").as_bytes());
            break;
        } else {
            send(&mut reader, format!("{tag} BAD unsupported\r\n").as_bytes());
        }
    }
    commands
}

enum UidFilter {
    Single(u32),
    Range(u32, u32),
}

fn parse_mock_uid_spec(spec: &str) -> Vec<UidFilter> {
    spec.split(',')
        .filter_map(|part| {
            if let Some((a, b)) = part.split_once(':') {
                Some(UidFilter::Range(a.parse().ok()?, b.parse().ok()?))
            } else {
                Some(UidFilter::Single(part.parse().ok()?))
            }
        })
        .collect()
}

fn uid_matches(uid: u32, filters: &[UidFilter]) -> bool {
    filters.iter().any(|f| match *f {
        UidFilter::Single(v) => uid == v,
        UidFilter::Range(lo, hi) => uid >= lo && uid <= hi,
    })
}

fn plain_bodystructure(size: usize) -> String {
    format!("(\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" {size} 4 NIL NIL NIL)")
}

fn sample_mailbox_messages() -> Vec<MockMessage> {
    let body1 = "Could we meet on Thursday afternoon to review the agenda?\r\n";
    let body2 = "Yes, the afternoon works.\r\n\r\nI've attached the revised agenda.\r\n\r\nOn Tue, Nov 17, 2026 at 4:20 PM Casey <casey@example.com> wrote:\r\n> Could we meet on Thursday afternoon to review the agenda?\r\n";
    let body3 = "Sending over the venue notes for Saturday.\r\n";
    let body4 = "Looping you in on the room booking.\r\n\r\n---------- Forwarded message ---------\r\nFrom: Jordan <jordan@example.com>\r\nDate: Mon, Nov 16, 2026 at 10:00 AM\r\nSubject: Room schedule\r\nTo: Maya Chen <maya@example.com>\r\n\r\nRoom seven is free at two.\r\n";
    let body5 = "Confirmed via References only — see you at noon.\r\n";
    let body_old = "Old message from two years ago.\r\n";
    vec![
        // UID 1: Incoming message from Casey (answered by UID 2 and UID 5).
        MockMessage {
            uid: 1,
            gm_msgid: "1001".into(),
            gm_thrid: "t1".into(),
            labels: vec!["\\Inbox".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "17-Nov-2026 16:20:00 -0700".into(),
            bodystructure: plain_bodystructure(body1.len()),
            raw_headers: "Message-ID: <parent-1@example.com>\r\nFrom: Casey <casey@example.com>\r\nTo: Maya Chen <maya@example.com>\r\nDate: Tue, 17 Nov 2026 16:20:00 -0700\r\nSubject: Thursday meeting\r\n\r\n".into(),
            parts: vec![("1".into(), "Content-Type: text/plain; charset=utf-8\r\n".into(), body1.into())],
        },
        // UID 2: Owner reply with In-Reply-To + attachment + inline image.
        MockMessage {
            uid: 2,
            gm_msgid: "1002".into(),
            gm_thrid: "t1".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "18-Nov-2026 10:16:00 -0700".into(),
            bodystructure: format!(
                "((\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" {} 5 NIL NIL NIL)(\"APPLICATION\" \"PDF\" (\"NAME\" \"agenda.pdf\") NIL NIL \"BASE64\" 4096 NIL (\"ATTACHMENT\" (\"FILENAME\" \"agenda.pdf\")) NIL)(\"IMAGE\" \"JPEG\" (\"NAME\" \"site-photo.jpg\") \"<img1>\" NIL \"BASE64\" 2048 NIL (\"INLINE\" (\"FILENAME\" \"site-photo.jpg\")) NIL) \"MIXED\" (\"BOUNDARY\" \"b\") NIL NIL)",
                body2.len()
            ),
            raw_headers: "Message-ID: <reply-2@example.com>\r\nIn-Reply-To: <parent-1@example.com>\r\nReferences: <parent-1@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nCc: Lee <lee@example.com>\r\nDate: Wed, 18 Nov 2026 10:16:00 -0700\r\nSubject: Re: Thursday meeting\r\n\r\n".into(),
            parts: vec![("1".into(), "Content-Type: text/plain; charset=utf-8\r\n".into(), body2.into())],
        },
        // UID 3: Owner new message.
        MockMessage {
            uid: 3,
            gm_msgid: "1003".into(),
            gm_thrid: "t3".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "19-Nov-2026 09:00:00 -0700".into(),
            bodystructure: plain_bodystructure(body3.len()),
            raw_headers: "Message-ID: <new-3@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Sam <sam@example.com>\r\nDate: Thu, 19 Nov 2026 09:00:00 -0700\r\nSubject: Venue notes\r\n\r\n".into(),
            parts: vec![("1".into(), "Content-Type: text/plain; charset=utf-8\r\n".into(), body3.into())],
        },
        // UID 4: Owner forward with comment + forwarded body.
        MockMessage {
            uid: 4,
            gm_msgid: "1004".into(),
            gm_thrid: "t4".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "20-Nov-2026 11:30:00 -0700".into(),
            bodystructure: plain_bodystructure(body4.len()),
            raw_headers: "Message-ID: <fwd-4@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Lee <lee@example.com>\r\nDate: Fri, 20 Nov 2026 11:30:00 -0700\r\nSubject: Fwd: Room schedule\r\n\r\n".into(),
            parts: vec![("1".into(), "Content-Type: text/plain; charset=utf-8\r\n".into(), body4.into())],
        },
        // UID 5: Owner reply matched via References only (no In-Reply-To).
        MockMessage {
            uid: 5,
            gm_msgid: "1005".into(),
            gm_thrid: "t1".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "21-Nov-2026 08:15:00 -0700".into(),
            bodystructure: plain_bodystructure(body5.len()),
            raw_headers: "Message-ID: <refonly-5@example.com>\r\nReferences: <older@example.com> <parent-1@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Sat, 21 Nov 2026 08:15:00 -0700\r\nSubject: Re: Thursday meeting\r\n\r\n".into(),
            parts: vec![("1".into(), "Content-Type: text/plain; charset=utf-8\r\n".into(), body5.into())],
        },
        // UID 6: Left out — calendar response.
        MockMessage {
            uid: 6,
            gm_msgid: "1006".into(),
            gm_thrid: "t6".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "21-Nov-2026 09:00:00 -0700".into(),
            bodystructure: "(\"TEXT\" \"CALENDAR\" (\"CHARSET\" \"UTF-8\" \"METHOD\" \"REPLY\") NIL NIL \"7BIT\" 120 4 NIL NIL NIL)".into(),
            raw_headers: "Message-ID: <cal-6@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Sat, 21 Nov 2026 09:00:00 -0700\r\nSubject: Accepted: Standup\r\n\r\n".into(),
            parts: vec![],
        },
        // UID 7: Left out — auto-submitted reply.
        MockMessage {
            uid: 7,
            gm_msgid: "1007".into(),
            gm_thrid: "t7".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "21-Nov-2026 10:00:00 -0700".into(),
            bodystructure: plain_bodystructure(20),
            raw_headers: "Message-ID: <auto-7@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Sat, 21 Nov 2026 10:00:00 -0700\r\nSubject: Out of office\r\nAuto-Submitted: auto-replied\r\n\r\n".into(),
            parts: vec![],
        },
        // UID 8: Left out — draft.
        MockMessage {
            uid: 8,
            gm_msgid: "1008".into(),
            gm_thrid: "t8".into(),
            labels: vec!["\\Draft".into()],
            flags: vec!["\\Draft".into()],
            internal_date: "21-Nov-2026 11:00:00 -0700".into(),
            bodystructure: plain_bodystructure(20),
            raw_headers: "Message-ID: <draft-8@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Sat, 21 Nov 2026 11:00:00 -0700\r\nSubject: Unfinished note\r\n\r\n".into(),
            parts: vec![],
        },
        // UID 9: Left out — delivery report.
        MockMessage {
            uid: 9,
            gm_msgid: "1009".into(),
            gm_thrid: "t9".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "21-Nov-2026 12:00:00 -0700".into(),
            bodystructure: "((\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" 10 1 NIL NIL NIL) \"REPORT\" (\"BOUNDARY\" \"r\") NIL NIL)".into(),
            raw_headers: "Message-ID: <dsn-9@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Sat, 21 Nov 2026 12:00:00 -0700\r\nSubject: Delivery status\r\n\r\n".into(),
            parts: vec![],
        },
        // UID 10: Older sent message (2 years old — outside 30d, inside all).
        MockMessage {
            uid: 10,
            gm_msgid: "1010".into(),
            gm_thrid: "t10".into(),
            labels: vec!["\\Sent".into()],
            flags: vec!["\\Seen".into()],
            internal_date: "15-Mar-2024 14:00:00 -0600".into(),
            bodystructure: plain_bodystructure(body_old.len()),
            raw_headers: "Message-ID: <old-10@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Alex <alex@example.com>\r\nDate: Fri, 15 Mar 2024 14:00:00 -0600\r\nSubject: Spring plans\r\n\r\n".into(),
            parts: vec![("1".into(), "Content-Type: text/plain; charset=utf-8\r\n".into(), body_old.into())],
        },
    ]
}

fn mock_server(messages: Vec<MockMessage>) -> MockServerConfig {
    MockServerConfig {
        expected_user: "maya@example.com".into(),
        expected_pass: "abcd1234efgh5678".into(),
        imap_disabled: false,
        hide_all_mail: false,
        hide_trash: true,
        hide_spam: true,
        uid_validity: 777,
        exists_override: None,
        trash_exists_override: None,
        messages,
        trash_messages: Vec::new(),
        spam_messages: Vec::new(),
    }
}

fn mock_server_with_folders(
    messages: Vec<MockMessage>,
    trash_messages: Vec<MockMessage>,
    spam_messages: Vec<MockMessage>,
) -> MockServerConfig {
    MockServerConfig {
        hide_trash: false,
        hide_spam: false,
        trash_messages,
        spam_messages,
        ..mock_server(messages)
    }
}

fn now_ts() -> Timestamp {
    "2026-11-25T12:00:00-07:00".parse().unwrap()
}

fn denver_tz() -> TimeZone {
    TimeZone::get("America/Denver").unwrap()
}

#[cfg(all(test, feature = "full-tests"))]
mod network_tests {
    use super::*;

    #[test]
    fn imap_connect_authenticates_over_hybrid_and_classical_tls() {
        use rustls::pki_types::PrivatePkcs8KeyDer;
        use std::net::TcpListener;
        use std::sync::Arc;
        use std::time::Duration;

        let identity = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
        for group in [
            rustls::NamedGroup::X25519MLKEM768,
            rustls::NamedGroup::X25519,
        ] {
            let mut provider = rustls::crypto::aws_lc_rs::default_provider();
            if group == rustls::NamedGroup::X25519 {
                provider.kx_groups = vec![rustls::crypto::aws_lc_rs::kx_group::X25519];
            }
            let key = PrivatePkcs8KeyDer::from(identity.key_pair.serialize_der());
            let server = rustls::ServerConfig::builder_with_provider(Arc::new(provider))
                .with_protocol_versions(&[&rustls::version::TLS13])
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(vec![identity.cert.der().clone()], key.into())
                .unwrap();
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let mock = mock_server(Vec::new());
            let mut cfg =
                store::ImapConnectionConfig::gmail(&mock.expected_user, &mock.expected_pass)
                    .unwrap();
            cfg.host = "127.0.0.1".into();
            cfg.port = listener.local_addr().unwrap().port();
            cfg.ca_cert_pem = Some(identity.cert.pem());
            let worker = thread::spawn(move || {
                let (socket, _) = listener.accept().unwrap();
                socket
                    .set_read_timeout(Some(Duration::from_secs(10)))
                    .unwrap();
                let conn = rustls::ServerConnection::new(Arc::new(server)).unwrap();
                let mut tls = rustls::StreamOwned::new(conn, socket);
                let commands = serve_mock_imap(&mut tls, mock);
                assert!(commands.iter().any(|command| command.contains("LOGIN")));
                tls.conn.negotiated_key_exchange_group().unwrap().name()
            });
            drop(ImapClient::connect_config(&cfg).unwrap());
            assert_eq!(worker.join().unwrap(), group);
        }
    }
}

#[test]
fn typed_imap_errors_classify_auth_all_mail_and_disabled() {
    // Wrong password -> AuthFailed
    let (stream, handle) = mock_server(vec![]).spawn();
    let err = ImapClient::from_stream(stream, "maya@example.com", "wrongpassword9999").err();
    assert!(matches!(err, Some(EmailError::AuthFailed)), "{err:?}");
    let _ = handle.join();

    // All Mail hidden -> AllMailHidden
    let mut cfg = mock_server(vec![]);
    cfg.hide_all_mail = true;
    let (stream, handle) = cfg.spawn();
    let err = ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").err();
    assert!(matches!(err, Some(EmailError::AllMailHidden)), "{err:?}");
    let _ = handle.join();

    // IMAP disabled -> ImapDisabled
    let mut cfg = mock_server(vec![]);
    cfg.imap_disabled = true;
    let (stream, handle) = cfg.spawn();
    let err = ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").err();
    assert!(matches!(err, Some(EmailError::ImapDisabled)), "{err:?}");
    let _ = handle.join();
}

#[test]
fn late_open_and_preopened_mail_are_bound_to_the_connection() {
    use solstone_core_sign_in_custody::Tier;
    for mode in ["success", "failure", "preopened"] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let now = now_ts();
        let (stream, handle) = mock_server(sample_mailbox_messages()).spawn();
        let mut client =
            ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
        sync::connect_and_verify(
            root,
            "maya@example.com",
            "abcd1234efgh5678",
            &mut client,
            now,
        )
        .unwrap();
        client.logout().unwrap();
        handle.join().unwrap();
        let sync::LiveStart::Open(connection) =
            sync::live_start(root, true, Tier::Hardware, false).unwrap()
        else {
            panic!("not admitted")
        };
        let switch = || {
            sync::disconnect(root, now).unwrap();
            let (stream, handle) = mock_server(sample_mailbox_messages()).spawn();
            let mut next =
                ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
            sync::connect_and_verify(
                root,
                "second@example.com",
                "abcd1234efgh5678",
                &mut next,
                now,
            )
            .unwrap();
            next.logout().unwrap();
            handle.join().unwrap();
            store::request_cancel(root).unwrap();
        };
        let (stream, handle) = mock_server(sample_mailbox_messages()).spawn();
        let mut source: Option<Box<dyn ImapSource + Send>> = Some(Box::new(
            ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap(),
        ));
        let initial = if mode == "preopened" {
            switch();
            source.take()
        } else {
            None
        };
        let source = std::cell::RefCell::new(source);
        let result = connection.run(
            root,
            initial,
            |_| {
                switch();
                if mode == "failure" {
                    Err(EmailError::AuthFailed)
                } else {
                    Ok(source.borrow_mut().take().unwrap())
                }
            },
            std::time::Duration::ZERO,
            |e| sync::record_sync_failure(root, e).unwrap(),
            |reader| sync::run_header_scan(root, reader, now, &denver_tz(), true),
        );
        assert!(matches!(result, Err(EmailError::Cancelled)));
        drop(source);
        let commands = handle.join().unwrap();
        // The client verifies read-only access once during open.
        assert_eq!(commands.iter().filter(|s| s.contains("EXAMINE")).count(), 1);
        assert!(!commands.iter().any(|s| s.contains("FETCH")));
        if mode != "failure" {
            assert!(commands.iter().any(|s| s.contains("LOGOUT")));
        }
        assert!(store::is_cancel_requested(root));
        assert!(!store::header_cache_path(root).exists());
        assert!(store::read_state(root).unwrap().attention_reason.is_none());
        assert_eq!(
            store::read_account(root).unwrap().unwrap().account,
            "second@example.com"
        );
        let (stream, handle) = mock_server(sample_mailbox_messages()).spawn();
        let mut next =
            ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
        sync::run_header_scan(root, &mut next, now, &denver_tz(), false).unwrap();
        next.logout().unwrap();
        handle.join().unwrap();
    }
}

#[test]
fn edited_choices_keep_the_confirmed_boundary_for_messages_and_files() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let tz = denver_tz();
    let now = now_ts();
    let later = "2026-12-25T12:00:00-07:00".parse().unwrap();
    let (stream, handle) = mock_server(sample_mailbox_messages()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut client,
        now,
    )
    .unwrap();
    sync::run_header_scan(root, &mut client, now, &tz, false).unwrap();
    let month = RangePreset::Last30d;
    let preview =
        |r, types: &[MessageType], at| sync::choice_preview(root, r, types, at, &tz).unwrap();
    assert_eq!(
        preview(month, &MessageType::ALL, later).selected_messages,
        0
    );
    let first = sync::save_choice(root, month, vec![MessageType::NewMessages], now, &tz)
        .unwrap()
        .0;
    let all = MessageType::ALL;
    let estimate = preview(month, &all, later);
    let all_ranges = preview(RangePreset::All, &all, later);
    assert_eq!(all_ranges.ranges.last_30d, estimate.selected_messages);
    assert_eq!(all_ranges.range_deltas.last_30d, estimate.delta_messages);
    assert_eq!(estimate.ranges.last_30d, 4);
    assert_eq!(estimate.types_in_selected_range.forwards, 1);
    assert_eq!(estimate.delta_messages, 4);
    assert_eq!(estimate.delta_estimate.days, 4);
    assert_eq!(preview(month, &[], later).selected_messages, 0);
    assert!(sync::save_choice(root, month, vec![], later, &tz).is_err());
    let (choice, saved) = sync::save_choice(root, month, all.to_vec(), later, &tz).unwrap();
    assert_eq!(saved, estimate);
    assert_eq!(choice.since_ms, first.since_ms);
    let files =
        crate::attachment_sync::preview(root, &choice, &store::read_decisions(root).unwrap())
            .unwrap();
    assert!(files.sent.files > 0);
    let report = sync::run_sync(root, &mut client, later, &tz, SyncOptions::default()).unwrap();
    assert_eq!(report.landed_messages, estimate.delta_messages);
    assert_eq!(preview(month, &all, later).delta_messages, 0);
    let mut decisions = store::read_decisions(root).unwrap();
    let forward = decisions
        .iter_mut()
        .find(|d| d.message_type == Some(MessageType::Forwards))
        .unwrap();
    forward.sent_ms = Some(first.confirmed_at_ms);
    store::write_decisions(root, &decisions).unwrap();
    let none = preview(RangePreset::None, &all, later);
    assert_eq!(none.selected_messages, 1);
    assert_eq!(none.ranges.none, 1);
    assert_eq!(none.delta_messages, 0);
    let (choice, saved) =
        sync::save_choice(root, RangePreset::None, all.to_vec(), later, &tz).unwrap();
    assert_eq!(none, saved);
    assert_eq!(choice.confirmed_at_ms, first.confirmed_at_ms);
    assert_eq!(preview(month, &all, later).selected_messages, 1);
    client.logout().unwrap();
    handle.join().unwrap();
}

#[test]
fn end_to_end_read_only_scan_choice_sync_widen_tombstone_delete_and_rebuild() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();

    // 1. Connect & header scan: 0 body reads, strictly read-only wire log.
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd 1234 efgh 5678",
        &mut client,
        now,
    )
    .unwrap();
    let scan = sync::run_header_scan(root, &mut client, now, &tz, false).unwrap();
    assert!(scan.complete);
    assert_eq!(scan.checked, 10);
    assert_eq!(scan.eligible_sent, 5);
    assert_eq!(scan.left_out_total, 4);
    assert_eq!(scan.earliest_month.as_deref(), Some("march 2024"));
    assert_eq!(
        scan.wire.body_section_requests, 0,
        "scan must read 0 bodies"
    );
    assert!(scan.wire.read_only_acks >= 1);
    client.logout().unwrap();
    let wire_cmds = handle.join().unwrap();
    assert!(
        wire_cmds
            .iter()
            .all(|c| !c.contains("SELECT") && !c.contains("STORE") && !c.contains("EXPUNGE")),
        "mutating command sent: {wire_cmds:?}"
    );

    // Verify status awaiting_choice & zero landed exchanges before owner chooses (AC 2).
    let status = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(status.state, "setting_up");
    assert_eq!(status.phase, "awaiting_choice");
    assert_eq!(status.accounting.sent_total, 9);
    assert_eq!(status.accounting.in_journal, 0);
    assert_eq!(status.accounting.outside_choice, 5);
    assert_eq!(status.accounting.left_out.total, 4);
    assert_eq!(status.accounting.left_out.calendar_responses, 1);
    assert_eq!(status.accounting.left_out.automatic_replies, 1);
    assert_eq!(status.accounting.left_out.drafts, 1);
    assert_eq!(status.accounting.left_out.delivery_reports, 1);

    // Verify choice preview for 30d vs all (0 bodies read, 3-unit estimate).
    let preview_30d =
        sync::choice_preview(root, RangePreset::Last30d, &MessageType::ALL, now, &tz).unwrap();
    assert_eq!(preview_30d.ranges.last_30d, 4);
    assert_eq!(preview_30d.ranges.all, 5);
    assert_eq!(preview_30d.types_in_selected_range.replies, 2);
    assert_eq!(preview_30d.types_in_selected_range.new_messages, 1);
    assert_eq!(preview_30d.types_in_selected_range.forwards, 1);
    assert_eq!(preview_30d.estimate.segments, 4);
    assert_eq!(preview_30d.estimate.days, 4);
    assert!(preview_30d.estimate.thoughts >= 4);

    // 2. Owner chooses last 30 days, all 3 types; simulate interrupt after 2 messages then resume (AC 15).
    sync::save_choice(
        root,
        RangePreset::Last30d,
        MessageType::ALL.to_vec(),
        now,
        &tz,
    )
    .unwrap();
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let part1 = sync::run_sync(
        root,
        &mut client,
        now,
        &tz,
        SyncOptions {
            max_messages: Some(2),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(part1.landed_messages, 2);
    assert!(
        !store::bodies_dir(root).exists(),
        "transient bodies must be deleted"
    );
    client.logout().unwrap();
    let _ = handle.join();

    // Resume sync -> lands remaining 2 without duplicating the first 2.
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let part2 = sync::run_sync(root, &mut client, now, &tz, SyncOptions::default()).unwrap();
    assert_eq!(part2.landed_messages, 2);
    assert_eq!(part2.skipped_already_landed, 2);
    assert!(!store::bodies_dir(root).exists());
    client.logout().unwrap();
    let _ = handle.join();

    // Check landed exchange content for reply_to (both in_reply_to & references_only),
    // forwarded text, and named attachments (never reading attachment bytes).
    let landed = store::read_landed(root).unwrap();
    assert_eq!(landed.len(), 4);
    let mut saw_in_reply_to = false;
    let mut saw_references_only = false;
    let mut saw_forwarded = false;
    for rec in &landed {
        let p = root
            .join("chronicle")
            .join(&rec.segment_rel)
            .join("conversation_transcript.jsonl");
        let text = std::fs::read_to_string(&p).unwrap();
        let row: Value = serde_json::from_str(text.lines().nth(1).unwrap()).unwrap();
        let row_map = row.as_object().unwrap();

        // Cross-crate roundtrip check: every landed exchange must read cleanly
        // through solstone-core-format's conversation reader and search indexer.
        let item = solstone_core_format::content::conversation::conversation_item(
            root,
            &rec.segment_rel,
            "conversation_transcript.jsonl",
        )
        .expect("conversation_item must recognize landed import.email segment");
        assert_eq!(item.source, Some("email"));
        assert_eq!(item.content_kind, Some("messages"));
        assert!(
            item.first_sent_at.is_some() && item.last_sent_at.is_some(),
            "header line must carry first_sent_at and last_sent_at"
        );
        let projected = solstone_core_format::content::conversation::message_fields(
            "import.email",
            "conversation_transcript.jsonl",
            0,
            row_map,
            false,
        )
        .expect("message_fields must project landed email row");
        let indexed = solstone_core_format::content::conversation::indexed_message(row_map)
            .expect("indexed_message must index landed email row");

        if rec.key == "gm:1002" {
            saw_in_reply_to = true;
            assert!(
                row["text"]
                    .as_str()
                    .unwrap()
                    .contains("Yes, the afternoon works.")
            );
            assert!(!row["text"].as_str().unwrap().contains("Could we meet"));
            assert_eq!(row["email"]["parent_match_rule"], "in_reply_to");
            assert_eq!(projected["reply_to"]["author"], "Casey");
            assert!(
                projected["reply_to"]["text"]
                    .as_str()
                    .unwrap()
                    .contains("Thursday afternoon")
            );
            assert_eq!(projected["attachments"][0]["name"], "agenda.pdf");
            assert_eq!(projected["attachments"][1]["name"], "site-photo.jpg");
            assert_eq!(row["attachments"][1]["inline"], true);
            assert_eq!(
                projected["attachments"][1],
                serde_json::json!({"name":"site-photo.jpg"})
            );
            assert!(indexed.contains("Thursday afternoon"));
            assert!(indexed.contains("Yes, the afternoon works."));
        }
        if rec.key == "gm:1005" {
            saw_references_only = true;
            assert_eq!(row["email"]["parent_match_rule"], "references_only");
            assert_eq!(projected["reply_to"]["author"], "Casey");
        }
        if rec.key == "gm:1004" {
            saw_forwarded = true;
            assert!(row["text"].as_str().unwrap().contains("Looping you in"));
            assert_eq!(projected["forwarded"][0]["subject"], "Room schedule");
            assert!(
                projected["forwarded"][0]["text"]
                    .as_str()
                    .unwrap()
                    .contains("Room seven is free")
            );
            assert!(indexed.contains("Room seven is free"));
        }
    }
    assert!(saw_in_reply_to && saw_references_only && saw_forwarded);

    // 3. Delete one synced exchange in the journal (tombstone) -> accounting moves to removed_by_owner
    //    and re-sync NEVER brings it back (AC 17).
    let deleted_rec = landed.iter().find(|r| r.key == "gm:1003").unwrap().clone();
    std::fs::write(
        root.join("chronicle")
            .join(&deleted_rec.segment_rel)
            .join("tombstone.json"),
        b"{}",
    )
    .unwrap();
    let st_after_del = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(st_after_del.accounting.in_journal, 3);
    assert_eq!(st_after_del.accounting.removed_by_owner, 1);
    assert_eq!(st_after_del.accounting.outside_choice, 1);
    assert_eq!(st_after_del.accounting.left_out.total, 4);
    assert_eq!(
        st_after_del.accounting.sent_total,
        st_after_del.accounting.in_journal
            + st_after_del.accounting.removed_by_owner
            + st_after_del.accounting.outside_choice
            + st_after_del.accounting.left_out.total
    );

    // 4. Widen choice from 30d to `all`, untick `forwards` (future-only; landed forward stays!),
    //    and delete gm:1002 from the mock server to verify AC 18 (deleted-in-mailbox exchange stays).
    sync::save_choice(
        root,
        RangePreset::All,
        vec![MessageType::Replies, MessageType::NewMessages],
        now,
        &tz,
    )
    .unwrap();
    let mut reduced_msgs = msgs.clone();
    reduced_msgs.retain(|m| m.uid != 2);
    // Also append a brand-new sent message (UID 11) to verify incremental live sync (AC 16).
    let body11 = "Fresh message sent after setup.\r\n";
    reduced_msgs.push(MockMessage {
        uid: 11,
        gm_msgid: "1011".into(),
        gm_thrid: "t11".into(),
        labels: vec!["\\Sent".into()],
        flags: vec!["\\Seen".into()],
        internal_date: "25-Nov-2026 11:45:00 -0700".into(),
        bodystructure: plain_bodystructure(body11.len()),
        raw_headers: "Message-ID: <fresh-11@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Sam <sam@example.com>\r\nDate: Wed, 25 Nov 2026 11:45:00 -0700\r\nSubject: Lunch today\r\n\r\n".into(),
        parts: vec![("1".into(), "Content-Type: text/plain; charset=utf-8\r\n".into(), body11.into())],
    });
    let (stream, handle) = mock_server(reduced_msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let widened = sync::run_sync(root, &mut client, now, &tz, SyncOptions::default()).unwrap();
    // Should land ONLY gm:1010 (older) + gm:1011 (new), NOT gm:1003 (deleted by owner) or already-landed ones!
    assert_eq!(widened.landed_messages, 2);
    client.logout().unwrap();
    let _ = handle.join();

    // Verify gm:1002 (deleted from server) and gm:1004 (forward landed before unticking) BOTH remain live!
    let landed_after = store::read_landed(root).unwrap();
    let live = store::live_landed_map(root, &landed_after);
    assert_eq!(live.get("gm:1002"), Some(&true));
    assert_eq!(live.get("gm:1004"), Some(&true));
    assert_eq!(live.get("gm:1003"), Some(&false));
    assert_eq!(live.get("gm:1010"), Some(&true));
    assert_eq!(live.get("gm:1011"), Some(&true));

    // 5. Cache delete & rebuild produces identical decisions (AC 14).
    let decisions_before = store::read_decisions(root).unwrap();
    std::fs::remove_file(store::header_cache_path(root)).unwrap();
    let (stream, handle) = mock_server(reduced_msgs).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::run_header_scan(root, &mut client, now, &tz, false).unwrap();
    client.logout().unwrap();
    let _ = handle.join();
    let decisions_after = store::read_decisions(root).unwrap();
    assert_eq!(decisions_before, decisions_after);

    // 6. Disconnect removes credentials while keeping exchanges and landed ledger.
    sync::disconnect(root, now).unwrap();
    assert!(store::read_credentials(root).unwrap().is_none());
    let disconnected = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(disconnected.state, "off");
    assert_eq!(disconnected.phase, "disconnected");
    assert_eq!(disconnected.accounting.in_journal, 5);
}

fn scan_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let index = store::header_cache_path(root);
    vec![
        index.clone(),
        std::path::PathBuf::from(format!("{}-wal", index.display())),
        std::path::PathBuf::from(format!("{}-shm", index.display())),
        store::cache_dir(root).join("gmail-uids.json"),
        store::cache_dir(root).join("microsoft-uids.json"),
        store::config_dir(root).join("choice.json"),
    ]
}

/// After a disconnect, `decisions.jsonl` holds only rows for landed messages.
fn assert_decisions_only_for_landed(root: &std::path::Path) {
    let landed = store::landed_key_set(&store::read_landed(root).unwrap());
    let kept = store::read_decisions(root).unwrap();
    assert!(!kept.is_empty());
    assert!(kept.iter().all(|d| landed.contains(&d.key)), "{kept:?}");
    assert_eq!(kept.len(), landed.len());
}

fn email_segment_count(root: &std::path::Path) -> usize {
    let mut n = 0;
    for day in std::fs::read_dir(root.join("chronicle")).unwrap().flatten() {
        let stream = day.path().join(store::EMAIL_STREAM);
        if let Ok(segs) = std::fs::read_dir(stream) {
            n += segs.count();
        }
    }
    n
}

fn imap_round(msgs: &[MockMessage], f: impl FnOnce(&mut ImapClient<ChannelStream>)) {
    let (stream, handle) = mock_server(msgs.to_vec()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    f(&mut client);
    client.logout().unwrap();
    let _ = handle.join();
}

#[test]
fn mailbox_cleanup_retries_the_last_write_only_until_pruned() {
    use std::fs;
    for failure in ["write", "recovery"] {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        let now = now_ts();
        let tz = denver_tz();
        imap_round(&sample_mailbox_messages(), |client| {
            sync::connect_and_verify(root, "maya@example.com", "abcd1234efgh5678", client, now)
                .unwrap();
            sync::run_header_scan(root, client, now, &tz, false).unwrap();
            sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
            sync::run_sync(root, client, now, &tz, SyncOptions::default()).unwrap();
        });
        let landed = store::read_landed(root).unwrap();
        let removed = root
            .join("chronicle")
            .join(&landed[0].segment_rel)
            .join("tombstone.json");
        fs::write(&removed, b"{}").unwrap();
        let path = store::decisions_path(root);
        let before = fs::read(&path).unwrap();
        let intent = store::config_dir(root).join("landing.json");
        if failure == "write" {
            store::FAIL_DECISION_WRITE.set(true);
        } else {
            fs::write(&intent, b"{").unwrap();
        }
        assert!(sync::disconnect(root, now).is_err());
        assert!(!store::FAIL_DECISION_WRITE.get());
        assert_eq!(store::read_state(root).unwrap().phase, "disconnected");
        assert!(!store::mailbox_scan_present(root));
        assert_eq!(fs::read(&path).unwrap(), before);
        if failure == "recovery" {
            assert!(sync::drop_scan_left_by_disconnect(root).is_err());
            assert_eq!(fs::read(&path).unwrap(), before);
            fs::remove_file(intent).unwrap();
        }
        fs::write(&path, b"{").unwrap();
        assert!(sync::drop_scan_left_by_disconnect(root).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"{");
        fs::write(&path, before).unwrap();
        assert!(sync::drop_scan_left_by_disconnect(root).unwrap());
        assert_decisions_only_for_landed(root);
        assert_eq!(store::read_landed(root).unwrap(), landed);
        assert!(removed.is_file());
        let state = store::config_dir(root).join("state.json");
        for file in [&path, &state] {
            fs::OpenOptions::new()
                .write(true)
                .open(file)
                .unwrap()
                .set_modified(std::time::UNIX_EPOCH)
                .unwrap();
        }
        assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());
        for file in [&path, &state] {
            assert_eq!(
                fs::metadata(file).unwrap().modified().unwrap(),
                std::time::UNIX_EPOCH
            );
        }
    }
}

#[test]
fn mailbox_file_estimate_reads_live_headers_without_schema_changes() {
    use std::fs;
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let now = now_ts();
    let zone = denver_tz();
    imap_round(&sample_mailbox_messages(), |client| {
        sync::connect_and_verify(root, "maya@example.com", "abcd1234efgh5678", client, now)
            .unwrap();
        sync::run_header_scan(root, client, now, &zone, false).unwrap();
    });
    let (choice, _) = sync::save_choice(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        now,
        &zone,
    )
    .unwrap();
    let decisions = store::read_decisions(root).unwrap();
    let estimate = || crate::attachment_sync::preview(root, &choice, &decisions);
    let files = estimate().unwrap().sent.files;
    assert!(files > 0);
    let path = store::header_cache_path(root);
    let db = rusqlite::Connection::open(&path).unwrap();
    db.execute_batch(
        "PRAGMA wal_autocheckpoint=0;
        ALTER TABLE messages RENAME TO saved;
        CREATE TABLE messages AS SELECT * FROM saved WHERE 0;
        DELETE FROM pending_decisions;
        INSERT INTO header_retries VALUES ('Sent',1,42,3,NULL);
        PRAGMA wal_checkpoint(TRUNCATE);
        INSERT INTO messages SELECT * FROM saved;",
    )
    .unwrap();
    let optional = store::config_dir(root).join("attachment-state.sqlite");
    rusqlite::Connection::open(optional).unwrap();
    assert_eq!(estimate().unwrap().sent.files, files);
    let count = |table: &str| {
        db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap()
    };
    assert_eq!(count("pending_decisions"), 0);
    assert_eq!(count("header_retries"), 1);
    db.execute_batch("DROP TABLE pending_decisions; DROP TABLE header_retries;")
        .unwrap();
    assert_eq!(estimate().unwrap().sent.files, files);
    let exists = |table: &str| {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name=?1)",
            [table],
            |r| r.get::<_, bool>(0),
        )
        .unwrap()
    };
    assert!(!exists("pending_decisions"));
    assert!(!exists("header_retries"));
    db.execute_batch("DROP TABLE messages;").unwrap();
    assert!(estimate().is_err());
    assert!(!exists("messages"));
    drop(db);
    fs::write(&path, b"not a database").unwrap();
    assert!(estimate().is_err());
    fs::remove_file(&path).unwrap();
    assert_eq!(estimate().unwrap().sent.files, 0);
    assert!(!path.exists());
}

#[test]
fn disconnect_drops_the_mailbox_index_and_a_reconnect_scans_again_without_duplicates() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();

    imap_round(&msgs, |client| {
        sync::connect_and_verify(root, "maya@example.com", "abcd 1234 efgh 5678", client, now)
            .unwrap();
        sync::run_header_scan(root, client, now, &tz, false).unwrap();
    });
    sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
    imap_round(&msgs, |client| {
        sync::run_sync(root, client, now, &tz, SyncOptions::default()).unwrap();
    });
    let landed_before = store::read_landed(root).unwrap();
    assert_eq!(landed_before.len(), 5);
    let segments_before = email_segment_count(root);
    // The owner deletes one exchange in the journal.
    let deleted = landed_before.iter().find(|r| r.key == "gm:1003").unwrap();
    std::fs::write(
        root.join("chronicle")
            .join(&deleted.segment_rel)
            .join("tombstone.json"),
        b"{}",
    )
    .unwrap();
    // A sign-in or password that stops working is not a disconnect: the index stays.
    sync::record_attention(root, "auth").unwrap();
    assert!(store::header_cache_path(root).is_file());
    assert!(store::decisions_path(root).is_file());
    // The WAL side files are part of the index too.
    for side in ["-wal", "-shm"] {
        let p = format!("{}{side}", store::header_cache_path(root).display());
        std::fs::write(&p, b"side").unwrap();
    }

    let in_journal_before = sync::status_snapshot(root, &tz)
        .unwrap()
        .accounting
        .in_journal;
    assert_eq!(in_journal_before, 4);
    assert!(store::read_decisions(root).unwrap().len() > landed_before.len());
    // A scan opened before the disconnect, still holding its connection.
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut stale =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();

    sync::disconnect(root, now).unwrap();
    for p in scan_files(root) {
        assert!(!p.exists(), "{} survived the disconnect", p.display());
    }
    assert_decisions_only_for_landed(root);
    assert_eq!(store::read_landed(root).unwrap(), landed_before);
    // The stale scan and a stale tab's choice find nothing connected.
    assert!(matches!(
        sync::run_header_scan(root, &mut stale, now, &tz, false),
        Err(EmailError::NotConnected)
    ));
    assert!(matches!(
        sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz),
        Err(EmailError::NotConnected)
    ));
    for p in scan_files(root) {
        assert!(
            !p.exists(),
            "{} came back after the disconnect",
            p.display()
        );
    }
    let _ = stale.logout();
    let _ = handle.join();
    assert_eq!(email_segment_count(root), segments_before);
    let state = store::read_state(root).unwrap();
    assert_eq!(state.phase, "disconnected");
    assert!(!state.scan_complete);
    let disconnected = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(disconnected.phase, "disconnected");
    assert_eq!(disconnected.accounting.in_journal, in_journal_before);
    assert_eq!(disconnected.accounting.removed_by_owner, 1);
    // Nothing left behind for the start-of-journal sweep.
    assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());

    // Reconnecting the same mailbox scans it again and asks for a choice.
    imap_round(&msgs, |client| {
        sync::connect_and_verify(root, "maya@example.com", "abcd 1234 efgh 5678", client, now)
            .unwrap();
        let state = store::read_state(root).unwrap();
        assert_eq!(state.phase, "scanning");
        assert!(!state.scan_complete);
        let scan = sync::run_header_scan(root, client, now, &tz, false).unwrap();
        assert!(scan.complete);
        assert_eq!(scan.checked, 10);
    });
    let rescanned = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(rescanned.phase, "awaiting_choice");
    assert_eq!(rescanned.accounting.in_journal, 4);
    assert_eq!(rescanned.accounting.removed_by_owner, 1);
    sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
    imap_round(&msgs, |client| {
        let report = sync::run_sync(root, client, now, &tz, SyncOptions::default()).unwrap();
        assert_eq!(report.landed_messages, 0, "nothing comes in twice");
    });
    let landed_after = store::read_landed(root).unwrap();
    assert_eq!(landed_after.len(), landed_before.len());
    assert_eq!(email_segment_count(root), segments_before);
    let live = store::live_landed_map(root, &landed_after);
    assert_eq!(
        live.get("gm:1003"),
        Some(&false),
        "the owner's deletion holds"
    );
    assert_eq!(live.values().filter(|v| **v).count(), 4);
}

#[test]
fn a_mailbox_disconnected_by_an_earlier_version_loses_its_index_at_start() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();
    imap_round(&msgs, |client| {
        sync::connect_and_verify(root, "maya@example.com", "abcd 1234 efgh 5678", client, now)
            .unwrap();
        sync::run_header_scan(root, client, now, &tz, false).unwrap();
    });
    sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
    imap_round(&msgs, |client| {
        sync::run_sync(root, client, now, &tz, SyncOptions::default()).unwrap();
    });
    let landed = store::read_landed(root).unwrap();

    // Connected, or stopped and asking for attention: the sweep keeps the index.
    assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());
    sync::record_attention(root, "auth").unwrap();
    assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());
    // Credentials saved but phase `disconnected`: not a disconnect either.
    let mut odd = store::read_state(root).unwrap();
    odd.phase = "disconnected".to_owned();
    store::write_state(root, &odd).unwrap();
    assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());
    assert!(store::header_cache_path(root).is_file());

    // What an earlier version's disconnect left: no credentials, phase
    // `disconnected`, a completed scan and the whole index still on disk.
    store::write_credentials(root, None).unwrap();
    let mut state = store::read_state(root).unwrap();
    state.phase = "disconnected".to_owned();
    state.attention_reason = None;
    store::write_state(root, &state).unwrap();
    assert!(state.scan_complete);
    // No credentials but phase not `disconnected` (for example a restored
    // journal waiting for its sign-in): kept.
    let mut restored = state.clone();
    restored.phase = "steady".to_owned();
    store::write_state(root, &restored).unwrap();
    assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());
    store::write_state(root, &state).unwrap();
    // A scan or sync holding the lock: skipped, tried again next start.
    {
        let _busy = store::hold_sync_lock(root).unwrap();
        assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());
    }
    assert!(store::header_cache_path(root).is_file());

    assert!(sync::drop_scan_left_by_disconnect(root).unwrap());
    for p in scan_files(root) {
        assert!(!p.exists(), "{} survived the start sweep", p.display());
    }
    assert!(!store::read_state(root).unwrap().scan_complete);
    assert_decisions_only_for_landed(root);
    assert_eq!(store::read_landed(root).unwrap(), landed);
    assert_eq!(
        sync::status_snapshot(root, &tz)
            .unwrap()
            .accounting
            .in_journal,
        5
    );
    assert!(!sync::drop_scan_left_by_disconnect(root).unwrap());
}

#[test]
fn a_file_that_cannot_be_removed_is_reported_and_never_strands_a_switch() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();
    imap_round(&msgs, |client| {
        sync::connect_and_verify(root, "maya@example.com", "abcd 1234 efgh 5678", client, now)
            .unwrap();
        sync::run_header_scan(root, client, now, &tz, false).unwrap();
        sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
        sync::run_sync(root, client, now, &tz, SyncOptions::default()).unwrap();
    });
    let choice_before = store::read_choice(root).unwrap();
    let decisions_before = store::read_decisions(root).unwrap();
    assert!(choice_before.is_some() && !decisions_before.is_empty());
    // A directory where a UID map would be cannot be removed as a file.
    let blocker = store::cache_dir(root).join("gmail-uids.json");
    std::fs::create_dir_all(&blocker).unwrap();

    // Switching to another mailbox fails before the new credentials are saved.
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut other =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    assert!(
        sync::connect_and_verify(
            root,
            "sam@example.com",
            "zzzz 1111 yyyy 2222",
            &mut other,
            now
        )
        .is_err()
    );
    let _ = other.logout();
    let _ = handle.join();
    assert_eq!(
        store::read_credentials(root).unwrap().unwrap().account,
        "maya@example.com"
    );
    assert_eq!(
        store::read_account(root).unwrap().unwrap().account,
        "maya@example.com"
    );
    // The mailbox that stays connected keeps its choice and decisions, and
    // since its index went, it scans again rather than claiming a full scan.
    assert_eq!(store::read_choice(root).unwrap(), choice_before);
    assert_eq!(store::read_decisions(root).unwrap(), decisions_before);
    assert!(!store::header_cache_path(root).exists());
    assert!(!store::read_state(root).unwrap().scan_complete);

    // Disconnect still disconnects, removes everything it can, and says what it could not.
    assert!(sync::disconnect(root, now).is_err());
    assert!(store::read_credentials(root).unwrap().is_none());
    let state = store::read_state(root).unwrap();
    assert_eq!(state.phase, "disconnected");
    assert!(!state.scan_complete);
    assert!(!store::header_cache_path(root).exists());
    // The owner was told they choose again, so the choice goes even here.
    assert!(store::read_choice(root).unwrap().is_none());
    assert_decisions_only_for_landed(root);
    // Once it can be removed, the next journal start finishes the job.
    std::fs::remove_dir(&blocker).unwrap();
    std::fs::write(&blocker, b"{}").unwrap();
    assert!(sync::drop_scan_left_by_disconnect(root).unwrap());
    assert!(!blocker.exists());
    assert!(store::read_choice(root).unwrap().is_none());
    assert_decisions_only_for_landed(root);
}

#[test]
fn versioned_rereach_adds_newly_qualified_skipped_mail_without_touching_landed() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let tz = denver_tz();
    let now = now_ts();
    let msgs = sample_mailbox_messages();

    // Initial connect, scan, choose all, sync.
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut client,
        now,
    )
    .unwrap();
    sync::run_header_scan(root, &mut client, now, &tz, false).unwrap();
    sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
    sync::run_sync(root, &mut client, now, &tz, SyncOptions::default()).unwrap();
    client.logout().unwrap();
    let _ = handle.join();

    // Simulate an older release (rules_version=RULES_VERSION) having left out UID 10 (gm:1010)
    // and never having landed it, while gm:1002 is already landed at that version.
    let current_rules = crate::select::RULES_VERSION;
    let next_rules = current_rules + 1;
    let mut decisions = store::read_decisions(root).unwrap();
    for d in &mut decisions {
        if d.key == "gm:1010" {
            d.outcome = "left_out".into();
            d.message_type = None;
            d.reason = Some("legacy_skip".into());
            d.left_out_bucket = Some(LeftOutBucket::AutomaticReplies);
            d.rules_version = current_rules;
        }
    }
    store::write_decisions(root, &decisions).unwrap();
    let mut landed = store::read_landed(root).unwrap();
    let gm1002_before = landed.iter().find(|r| r.key == "gm:1002").unwrap().clone();
    landed.retain(|r| r.key != "gm:1010");
    store::write_landed(root, &landed).unwrap();

    // At current stale_before (no upgrade), gm:1010 remains skipped.
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let no_upgrade = sync::run_sync(root, &mut client, now, &tz, SyncOptions::default()).unwrap();
    assert_eq!(no_upgrade.landed_messages, 0);
    client.logout().unwrap();
    let _ = handle.join();

    // Release bumps rules_version & stale_before_version -> gm:1010 re-evaluated and lands,
    // while gm:1002 is untouched.
    let (stream, handle) = mock_server(msgs).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let upgraded = sync::run_sync(
        root,
        &mut client,
        now,
        &tz,
        SyncOptions {
            rules_version: Some(next_rules),
            stale_before_version: Some(next_rules),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(upgraded.landed_messages, 1);
    client.logout().unwrap();
    let _ = handle.join();

    let landed_after = store::read_landed(root).unwrap();
    assert!(landed_after.iter().any(|r| r.key == "gm:1010"));
    let gm1002_after = landed_after.iter().find(|r| r.key == "gm:1002").unwrap();
    assert_eq!(gm1002_before, *gm1002_after);
}

#[test]
fn cap_text_follows_paragraph_line_word_hard_order_and_folder_cap_detection() {
    let para = format!("{}\n\n{}", "a".repeat(15_000), "b".repeat(10_000));
    let c = cap_text(&para, CAP_CHARS);
    assert!(c.truncated);
    assert_eq!(c.cut_at, Some("paragraph"));
    assert_eq!(c.text.len(), 15_000);
    assert_eq!(c.cut_chars, para.chars().count() - 15_000);

    let lines = format!("{}\n{}", "a".repeat(15_000), "b".repeat(10_000));
    let c = cap_text(&lines, CAP_CHARS);
    assert_eq!(c.cut_at, Some("line"));

    let words = format!("{} {}", "a".repeat(15_000), "b".repeat(10_000));
    let c = cap_text(&words, CAP_CHARS);
    assert_eq!(c.cut_at, Some("word"));

    let solid = "x".repeat(25_000);
    let c = cap_text(&solid, CAP_CHARS);
    assert_eq!(c.cut_at, Some("hard"));
    assert_eq!(c.text.len(), CAP_CHARS);
    assert_eq!(c.cut_chars, 5_000);

    assert_eq!(detect_folder_cap(1_000), Some(1_000));
    assert_eq!(detect_folder_cap(10_000), Some(10_000));
    assert_eq!(detect_folder_cap(10_001), None);

    assert_eq!(owner_fallback_text(1, 0, false), "sent with an attachment");
    assert_eq!(owner_fallback_text(2, 0, false), "sent with attachments");
    assert_eq!(owner_fallback_text(0, 1, false), "sent with an image");
    assert_eq!(owner_fallback_text(0, 3, false), "sent with images");
    assert_eq!(
        owner_fallback_text(1, 1, false),
        "sent with an attachment and an image"
    );
    assert_eq!(
        owner_fallback_text(1, 2, false),
        "sent with an attachment and images"
    );
    assert_eq!(
        owner_fallback_text(2, 1, false),
        "sent with attachments and an image"
    );
    assert_eq!(
        owner_fallback_text(2, 2, false),
        "sent with attachments and images"
    );
    assert_eq!(owner_fallback_text(0, 0, true), "forwarded without comment");
    assert_eq!(owner_fallback_text(0, 0, false), "sent with no text");
}

#[test]
fn synthetic_labelled_extraction_corpus_loses_zero_owner_spans() {
    struct Case {
        name: &'static str,
        plain: Option<&'static str>,
        flowed: Option<bool>,
        html: Option<&'static str>,
        parent: Option<&'static str>,
        is_reply: bool,
        owner_spans: &'static [&'static str],
        quoted_spans: &'static [&'static str],
        expect_uncertain: bool,
        expect_forwarded: Option<&'static str>,
    }

    let sigs = BTreeSet::from([loose("Maya Chen\nLead Architect")]);
    let cases = [
        Case {
            name: "gmail_standard_reply",
            plain: Some(
                "Sounds good, let's lock Tuesday at 3.\n\nOn Mon, Nov 16, 2026 at 10:00 AM Casey <casey@example.com> wrote:\n> Can we lock Tuesday at 3 for the workshop?\n",
            ),
            flowed: None,
            html: None,
            parent: Some("Can we lock Tuesday at 3 for the workshop?"),
            is_reply: true,
            owner_spans: &["Sounds good, let's lock Tuesday at 3."],
            quoted_spans: &["Can we lock Tuesday at 3 for the workshop?"],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "wrapped_attribution_two_lines",
            plain: Some(
                "I'll bring the samples.\n\nOn Tue, Nov 17, 2026 at 2:15 PM Alex Rivera <\nalex@example.com> wrote:\n> Please remember to bring the tile samples tomorrow.\n",
            ),
            flowed: None,
            html: None,
            parent: Some("Please remember to bring the tile samples tomorrow."),
            is_reply: true,
            owner_spans: &["I'll bring the samples."],
            quoted_spans: &["Please remember to bring the tile samples tomorrow."],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "inline_interleaved_reply_keeps_owner_between_quotes",
            plain: Some(
                "On Mon, Nov 16, 2026 at 9:00 AM Sam <sam@example.com> wrote:\n> Should we ship the draft tonight?\nYes, push it once the tests turn green.\n\n> And what about the blog post?\nHold the blog post until Thursday morning.\n",
            ),
            flowed: None,
            html: None,
            parent: Some("Should we ship the draft tonight?\n\nAnd what about the blog post?"),
            is_reply: true,
            owner_spans: &[
                "Yes, push it once the tests turn green.",
                "Hold the blog post until Thursday morning.",
            ],
            quoted_spans: &[
                "Should we ship the draft tonight?",
                "And what about the blog post?",
            ],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "parent_veto_protects_owner_quoting_third_party",
            plain: Some(
                "Here is what the lease says:\n\n> Tenant shall maintain quiet hours after ten pm.\n\nWe should ask them to clarify that clause.\n",
            ),
            flowed: None,
            html: None,
            parent: Some("Did you get a chance to read the new office lease?"),
            is_reply: true,
            owner_spans: &[
                "Here is what the lease says:",
                "Tenant shall maintain quiet hours after ten pm.",
                "We should ask them to clarify that clause.",
            ],
            quoted_spans: &[],
            expect_uncertain: true,
            expect_forwarded: None,
        },
        Case {
            name: "outlook_reply_with_bottom_owner_note_and_parent",
            plain: Some(
                "Got it, thanks!\n\n________________________________\nFrom: Jordan <jordan@example.com>\nSent: Monday, November 16, 2026 9:00 AM\nTo: Maya <maya@example.com>\nSubject: Budget\n\nPlease review the attached quarterly numbers before Friday.\n\nActually one more thing: let's add travel.\n",
            ),
            flowed: None,
            html: None,
            parent: Some("Please review the attached quarterly numbers before Friday."),
            is_reply: true,
            owner_spans: &[
                "Got it, thanks!",
                "Actually one more thing: let's add travel.",
            ],
            quoted_spans: &["Please review the attached quarterly numbers before Friday."],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "apple_mail_forward_keeps_comment_and_forwarded_body",
            plain: Some(
                "Sharing this itinerary for next week.\n\nBegin forwarded message:\n\nFrom: Airline <flights@example.com>\nDate: November 15, 2026 at 8:00 AM\nSubject: Flight 402 confirmed\n\nDepart Denver 08:15, arrive Seattle 10:05.\n",
            ),
            flowed: None,
            html: None,
            parent: None,
            is_reply: false,
            owner_spans: &["Sharing this itinerary for next week."],
            quoted_spans: &[],
            expect_uncertain: false,
            expect_forwarded: Some("Depart Denver 08:15, arrive Seattle 10:05."),
        },
        Case {
            name: "recurring_sig_and_mobile_footer_stripped",
            plain: Some(
                "Leaving for the airport now.\n\n-- \nMaya Chen\nLead Architect\n\nSent from my iPhone\n",
            ),
            flowed: None,
            html: None,
            parent: None,
            is_reply: false,
            owner_spans: &["Leaving for the airport now."],
            quoted_spans: &["Maya Chen"],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "owner_saying_here_is_what_i_wrote_is_not_attribution",
            plain: Some("Here is what I wrote:\n\nWe will open the studio at nine sharp.\n"),
            flowed: None,
            html: None,
            parent: None,
            is_reply: false,
            owner_spans: &[
                "Here is what I wrote:",
                "We will open the studio at nine sharp.",
            ],
            quoted_spans: &[],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "html_outlook_interleaved_note",
            plain: None,
            flowed: None,
            html: Some(
                r#"<div>I'll join on Saturday.</div><div id="divRplyFwdMsg">From: Lee</div><div>Are you joining the trail run on Saturday?</div><div>Bring the red shoes too.</div><div id="Signature">Maya Chen</div>"#,
            ),
            parent: Some("Are you joining the trail run on Saturday?"),
            is_reply: true,
            owner_spans: &["I'll join on Saturday.", "Bring the red shoes too."],
            quoted_spans: &["Are you joining the trail run on Saturday?", "Maya Chen"],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "html_only_gmail_quote_and_signature_stripped",
            plain: None,
            flowed: None,
            html: Some(
                "<div>Count me in for Saturday morning.</div><div class=\"gmail_signature\">Maya Chen</div><div class=\"gmail_quote\"><div class=\"gmail_attr\">On Wed, Nov 18, 2026 at 9:00 AM Lee &lt;lee@example.com&gt; wrote:</div><blockquote class=\"gmail_quote\">Are you joining the trail run on Saturday?</blockquote></div>",
            ),
            parent: Some("Are you joining the trail run on Saturday?"),
            is_reply: true,
            owner_spans: &["Count me in for Saturday morning."],
            quoted_spans: &["Are you joining the trail run on Saturday?"],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "rfc3676_flowed_unwrapping",
            plain: Some(
                "We decided to keep the timber beams exposed \nacross the whole ceiling.\n",
            ),
            flowed: Some(false),
            html: None,
            parent: None,
            is_reply: false,
            owner_spans: &["We decided to keep the timber beams exposed across the whole ceiling."],
            quoted_spans: &[],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "german_attribution_reply",
            plain: Some(
                "Klingt perfekt, bis Freitag.\n\nAm 18.11.2026 um 14:00 schrieb Lukas <lukas@example.de>:\n> Passt dir Freitag um zehn Uhr?\n",
            ),
            flowed: None,
            html: None,
            parent: Some("Passt dir Freitag um zehn Uhr?"),
            is_reply: true,
            owner_spans: &["Klingt perfekt, bis Freitag."],
            quoted_spans: &["Passt dir Freitag um zehn Uhr?"],
            expect_uncertain: false,
            expect_forwarded: None,
        },
        Case {
            name: "japanese_unprefixed_attribution",
            plain: Some(
                "承知しました、明日送ります。\n\n2026年11月18日 15:30 佐藤 <sato@example.jp>:\n> 仕様書の最新版を共有していただけますか？\n",
            ),
            flowed: None,
            html: None,
            parent: Some("仕様書の最新版を共有していただけますか？"),
            is_reply: true,
            owner_spans: &["承知しました、明日送ります。"],
            quoted_spans: &["仕様書の最新版を共有していただけますか？"],
            expect_uncertain: false,
            expect_forwarded: None,
        },
    ];

    let mut owner_total = 0usize;
    let mut owner_lost = 0usize;
    let mut quoted_total = 0usize;
    let mut quoted_left_in = 0usize;

    for c in &cases {
        let ev = Evidence {
            parent: c.parent,
            recurring_signatures: &sigs,
        };
        let ex = extract::extract(c.plain, c.flowed, c.html, c.is_reply, &ev);
        let hay = loose(&ex.text);
        for span in c.owner_spans {
            owner_total += 1;
            if !hay.contains(&loose(span)) {
                owner_lost += 1;
                eprintln!(
                    "case {} lost owner span {:?}; extracted: {:?}",
                    c.name, span, ex.text
                );
            }
        }
        for span in c.quoted_spans {
            quoted_total += 1;
            if hay.contains(&loose(span)) {
                quoted_left_in += 1;
            }
        }
        if c.expect_uncertain {
            assert!(
                !ex.uncertain_spans.is_empty(),
                "case {} expected uncertain_spans",
                c.name
            );
            for sp in &ex.uncertain_spans {
                assert!(sp.start < sp.end && sp.end <= ex.text.len());
                assert!(ex.text.is_char_boundary(sp.start) && ex.text.is_char_boundary(sp.end));
            }
        }
        if let Some(want_fwd) = c.expect_forwarded {
            let got_fwd = ex.forwarded.first().map(|f| f.text.as_str()).unwrap_or("");
            assert!(
                got_fwd.contains(want_fwd),
                "case {} expected forwarded {:?}, got {:?}",
                c.name,
                want_fwd,
                got_fwd
            );
        }
    }
    assert_eq!(owner_lost, 0, "0 of {owner_total} owner spans may be lost");
    assert_eq!(
        quoted_left_in, 0,
        "0 of {quoted_total} two-signal quoted spans should remain"
    );
}

#[test]
fn accounting_reconciles_every_bucket_identically() {
    let mut decisions = Vec::new();
    let mut live = std::collections::BTreeMap::new();
    for i in 0..5 {
        let key = format!("gm:{i}");
        decisions.push(crate::select::Decision {
            key: key.clone(),
            reference: crate::model::Reference::default(),
            outcome: "selected".into(),
            message_type: Some(MessageType::Replies),
            reason: None,
            left_out_bucket: None,
            parent: crate::select::ParentOutcome {
                outcome: "certain".into(),
                parent_match_rule: Some(ParentMatchRule::InReplyTo),
                ..Default::default()
            },
            sent_ms: Some(1_700_000_000_000),
            rules_version: 1,
        });
        if i < 2 {
            live.insert(key, true);
        } else if i == 2 {
            live.insert(key, false);
        }
    }
    decisions.push(crate::select::Decision {
        key: "gm:draft".into(),
        reference: crate::model::Reference::default(),
        outcome: "left_out".into(),
        message_type: None,
        reason: Some("draft".into()),
        left_out_bucket: Some(LeftOutBucket::Drafts),
        parent: Default::default(),
        sent_ms: Some(1_700_000_000_000),
        rules_version: 1,
    });
    let acc = compute_accounting(&decisions, &live, None);
    assert_eq!(acc.sent_total, 6);
    assert_eq!(acc.in_journal, 2);
    assert_eq!(acc.removed_by_owner, 1);
    assert_eq!(acc.outside_choice, 2);
    assert_eq!(acc.left_out.total, 1);
    assert_eq!(
        acc.sent_total,
        acc.in_journal + acc.removed_by_owner + acc.outside_choice + acc.left_out.total
    );
}

#[test]
fn from_alias_recovers_unlabelled_sent_mail_without_trash_junk_or_echo_dupes() {
    use crate::model::{Addr, Header, Location, Part};
    use crate::select::{RULES_VERSION, evaluate_decisions};
    use std::collections::HashMap;

    let make_hdr =
        |key: &str, uid: u32, from: &str, labels: &[&str], msg_id: Option<&str>, subject: &str| {
            Header {
                key: key.to_owned(),
                location: Location {
                    mailbox: "[Gmail]/All Mail".into(),
                    uid_validity: 1,
                    uid,
                },
                labels: labels.iter().map(|s| (*s).to_owned()).collect(),
                message_id: msg_id.map(str::to_owned),
                from: vec![Addr {
                    name: Some("Maya".into()),
                    address: Some(from.to_owned()),
                }],
                to: vec![Addr {
                    name: Some("Sam".into()),
                    address: Some("sam@example.com".into()),
                }],
                date_ms: Some(1_760_000_000_000 + i64::from(uid) * 1_000),
                subject: Some(subject.to_owned()),
                tree: Part {
                    path: vec![1],
                    mime: "text/plain".into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        };

    let aliases = vec!["maya@example.com".to_owned(), "maya@work.org".to_owned()];
    let headers = vec![
        // Standard \Sent message
        make_hdr(
            "gm:1",
            1,
            "maya@example.com",
            &["\\Sent"],
            Some("<m1@example.com>"),
            "Normal sent",
        ),
        // Mailing-list echo without \Sent sharing Message-ID with gm:1 -> must dedupe
        make_hdr(
            "gm:2",
            2,
            "maya@example.com",
            &["\\Inbox"],
            Some("<m1@example.com>"),
            "Normal sent",
        ),
        // Unlabelled owner-from message (primary address) -> must recover
        make_hdr(
            "gm:3",
            3,
            "maya@example.com",
            &[],
            Some("<m3@example.com>"),
            "Archived sent",
        ),
        // Unlabelled owner-from message (secondary alias) -> must recover
        make_hdr(
            "gm:4",
            4,
            "maya@work.org",
            &[],
            Some("<m4@work.org>"),
            "Alias sent",
        ),
        // Duplicate unlabelled copy sharing Message-ID with gm:4 -> must dedupe
        make_hdr(
            "gm:5",
            5,
            "maya@work.org",
            &[],
            Some("<m4@work.org>"),
            "Alias sent",
        ),
        // Unlabelled owner-from in \Trash -> must exclude
        make_hdr(
            "gm:6",
            6,
            "maya@example.com",
            &["\\Trash"],
            Some("<m6@example.com>"),
            "Trashed",
        ),
        // Unlabelled owner-from in \Junk -> must exclude
        make_hdr(
            "gm:7",
            7,
            "maya@example.com",
            &["\\Junk"],
            Some("<m7@example.com>"),
            "Junked",
        ),
        // Non-owner inbound message -> must exclude
        make_hdr(
            "gm:8",
            8,
            "sam@example.com",
            &["\\Inbox"],
            Some("<m8@example.com>"),
            "Inbound",
        ),
        // Owner draft -> left_out (Drafts), not selected
        make_hdr(
            "gm:9",
            9,
            "maya@example.com",
            &["\\Draft"],
            Some("<m9@example.com>"),
            "Draft",
        ),
    ];

    let decisions = evaluate_decisions(
        "maya@example.com",
        &aliases,
        &headers,
        &HashMap::new(),
        &BTreeSet::new(),
        RULES_VERSION,
        RULES_VERSION,
    );
    let selected_keys: BTreeSet<&str> = decisions
        .iter()
        .filter(|d| d.outcome == "selected")
        .map(|d| d.key.as_str())
        .collect();
    assert_eq!(
        selected_keys,
        BTreeSet::from(["gm:1", "gm:3", "gm:4"]),
        "expected standard sent + unlabelled primary + unlabelled alias without dupes/trash/junk"
    );
    let draft = decisions.iter().find(|d| d.key == "gm:9").expect("draft");
    assert_eq!(draft.outcome, "left_out");
    assert_eq!(draft.left_out_bucket, Some(LeftOutBucket::Drafts));
    assert!(
        !decisions
            .iter()
            .any(|d| matches!(d.key.as_str(), "gm:2" | "gm:5" | "gm:6" | "gm:7" | "gm:8")),
        "echo dupes, trash/junk, and inbound mail must not enter decisions"
    );
}

#[test]
fn reconnecting_imap_source_recovers_transient_drops_and_stops_on_auth_error() {
    use crate::imap::{MailboxInfo, ReconnectingImapSource, WireAudit};
    use crate::model::{Header, Part};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    struct FlakySource {
        fail_scan: Arc<Mutex<usize>>,
        fail_fetch: Arc<Mutex<usize>>,
        fail_auth: bool,
        uid_validity: u32,
        inner: Option<Box<dyn ImapSource + Send>>,
    }

    impl ImapSource for FlakySource {
        fn list_mailboxes(&mut self) -> crate::error::Result<Vec<MailboxInfo>> {
            if self.fail_auth {
                return Err(EmailError::AuthFailed);
            }
            let mut mb = match self.inner.as_mut() {
                Some(inner) => inner.list_mailboxes()?.into_iter().next().unwrap(),
                None => MailboxInfo {
                    name: "[Gmail]/All Mail".to_owned(),
                    uid_validity: self.uid_validity,
                    uid_next: 10,
                    exists: 1,
                    role: crate::folders::FolderRole::All,
                    is_gmail_all_mail: true,
                },
            };
            mb.uid_validity = self.uid_validity;
            Ok(vec![mb])
        }

        fn examine_mailbox(
            &mut self,
            name: &str,
            role: crate::folders::FolderRole,
        ) -> crate::error::Result<MailboxInfo> {
            if self.fail_auth {
                return Err(EmailError::AuthFailed);
            }
            let mut mb = match self.inner.as_mut() {
                Some(inner) => inner.examine_mailbox(name, role)?,
                None => MailboxInfo {
                    name: name.to_owned(),
                    uid_validity: self.uid_validity,
                    uid_next: 10,
                    exists: 1,
                    role,
                    is_gmail_all_mail: true,
                },
            };
            mb.uid_validity = self.uid_validity;
            Ok(mb)
        }

        fn discover_uids(
            &mut self,
            mailbox: &MailboxInfo,
            min_uid: u32,
        ) -> crate::error::Result<Vec<u32>> {
            match self.inner.as_mut() {
                Some(inner) => inner.discover_uids(mailbox, min_uid),
                None => Ok((min_uid..mailbox.uid_next).collect()),
            }
        }

        fn scan_page(
            &mut self,
            mailbox: &MailboxInfo,
            lo: u32,
            hi: u32,
        ) -> crate::error::Result<Vec<Header>> {
            let mut rem = self.fail_scan.lock().unwrap();
            if *rem > 0 {
                *rem -= 1;
                return Err(EmailError::Unreachable("simulated TLS EOF".into()));
            }
            drop(rem);
            self.inner.as_mut().unwrap().scan_page(mailbox, lo, hi)
        }

        fn fetch_texts(
            &mut self,
            reqs: &[(&Header, &Part)],
        ) -> crate::error::Result<Vec<Option<String>>> {
            let mut rem = self.fail_fetch.lock().unwrap();
            if *rem > 0 {
                *rem -= 1;
                return Err(EmailError::Protocol("simulated BYE timeout".into()));
            }
            drop(rem);
            self.inner.as_mut().unwrap().fetch_texts(reqs)
        }

        fn wire_audit(&self) -> WireAudit {
            self.inner
                .as_ref()
                .map_or_else(WireAudit::default, |s| s.wire_audit())
        }

        fn logout(&mut self) -> crate::error::Result<()> {
            if let Some(s) = self.inner.as_mut() {
                s.logout()?;
            }
            Ok(())
        }
    }

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();

    let opens = Arc::new(Mutex::new(0usize));
    let fail_scan = Arc::new(Mutex::new(1usize));
    let fail_fetch = Arc::new(Mutex::new(1usize));
    let handles = Arc::new(Mutex::new(Vec::new()));

    let open_session = {
        let msgs = msgs.clone();
        let opens = Arc::clone(&opens);
        let fail_scan = Arc::clone(&fail_scan);
        let fail_fetch = Arc::clone(&fail_fetch);
        let handles = Arc::clone(&handles);
        move || -> crate::error::Result<Box<dyn ImapSource + Send>> {
            *opens.lock().unwrap() += 1;
            let (stream, handle) = mock_server(msgs.clone()).spawn();
            handles.lock().unwrap().push(handle);
            let client = ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678")?;
            let uid_validity = 777;
            Ok(Box::new(FlakySource {
                fail_scan: Arc::clone(&fail_scan),
                fail_fetch: Arc::clone(&fail_fetch),
                fail_auth: false,
                uid_validity,
                inner: Some(Box::new(client)),
            }))
        }
    };

    let mut source = ReconnectingImapSource::new(open_session, 3, Duration::ZERO);
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd 1234 efgh 5678",
        &mut source,
        now,
    )
    .unwrap();
    let scan = sync::run_header_scan(root, &mut source, now, &tz, false).unwrap();
    assert!(scan.complete);
    assert_eq!(scan.eligible_sent, 5);

    sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
    let report = sync::run_sync(root, &mut source, now, &tz, SyncOptions::default()).unwrap();
    assert_eq!(report.landed_messages, 5);
    assert_eq!(
        *opens.lock().unwrap(),
        3,
        "initial open + 1 reconnect on scan drop + 1 reconnect on fetch drop"
    );
    assert!(report.wire.commands > 0);
    source.logout().unwrap();
    for h in handles.lock().unwrap().drain(..) {
        let _ = h.join();
    }

    // Permanent AuthFailed error must never be retried.
    let auth_opens = Arc::new(Mutex::new(0usize));
    let auth_opens_c = Arc::clone(&auth_opens);
    let mut auth_src = ReconnectingImapSource::new(
        move || -> crate::error::Result<Box<dyn ImapSource + Send>> {
            *auth_opens_c.lock().unwrap() += 1;
            Err(EmailError::AuthFailed)
        },
        3,
        Duration::ZERO,
    );
    let err = auth_src.list_mailboxes().unwrap_err();
    assert!(matches!(err, EmailError::AuthFailed));
    assert_eq!(*auth_opens.lock().unwrap(), 1);

    // UIDVALIDITY change across reconnect must fail immediately without burning retries.
    let uv_opens = Arc::new(Mutex::new(0usize));
    let uv_opens_c = Arc::clone(&uv_opens);
    let mut uv_src = ReconnectingImapSource::new(
        move || -> crate::error::Result<Box<dyn ImapSource + Send>> {
            let mut n = uv_opens_c.lock().unwrap();
            *n += 1;
            let attempt = *n;
            Ok(Box::new(FlakySource {
                fail_scan: Arc::new(Mutex::new(usize::from(attempt == 1))),
                fail_fetch: Arc::new(Mutex::new(0)),
                fail_auth: false,
                uid_validity: if attempt == 1 { 4242 } else { 9999 },
                inner: None,
            }))
        },
        3,
        Duration::ZERO,
    );
    let mb = MailboxInfo {
        name: "[Gmail]/All Mail".to_owned(),
        uid_validity: 4242,
        uid_next: 10,
        exists: 1,
        role: crate::folders::FolderRole::All,
        is_gmail_all_mail: true,
    };
    let uv_err = uv_src.scan_page(&mb, 1, 10).unwrap_err();
    assert!(matches!(uv_err, EmailError::Protocol(ref m) if m.contains("UIDVALIDITY")));
    assert_eq!(
        *uv_opens.lock().unwrap(),
        2,
        "UIDVALIDITY mismatch must stop on the first reconnect instead of burning retries"
    );
}

#[test]
fn fetch_error_clears_fetching_phase_and_stale_worker_state_reconciles() {
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Header, Part};

    struct FailOnFetch(Box<dyn ImapSource + Send>);
    impl ImapSource for FailOnFetch {
        fn list_mailboxes(&mut self) -> crate::error::Result<Vec<MailboxInfo>> {
            self.0.list_mailboxes()
        }
        fn examine_mailbox(
            &mut self,
            name: &str,
            role: crate::folders::FolderRole,
        ) -> crate::error::Result<MailboxInfo> {
            self.0.examine_mailbox(name, role)
        }
        fn discover_uids(
            &mut self,
            mailbox: &MailboxInfo,
            min_uid: u32,
        ) -> crate::error::Result<Vec<u32>> {
            self.0.discover_uids(mailbox, min_uid)
        }
        fn scan_page(
            &mut self,
            mailbox: &MailboxInfo,
            lo: u32,
            hi: u32,
        ) -> crate::error::Result<Vec<Header>> {
            self.0.scan_page(mailbox, lo, hi)
        }
        fn fetch_texts(
            &mut self,
            _reqs: &[(&Header, &Part)],
        ) -> crate::error::Result<Vec<Option<String>>> {
            Err(EmailError::Unreachable("network dropped".into()))
        }
        fn wire_audit(&self) -> WireAudit {
            self.0.wire_audit()
        }
        fn logout(&mut self) -> crate::error::Result<()> {
            self.0.logout()
        }
    }

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();

    let (stream, handle) = mock_server(msgs).spawn();
    let client = ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let mut failing = FailOnFetch(Box::new(client));
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd 1234 efgh 5678",
        &mut failing,
        now,
    )
    .unwrap();
    sync::run_header_scan(root, &mut failing, now, &tz, false).unwrap();
    sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();

    let err = sync::run_sync(root, &mut failing, now, &tz, SyncOptions::default()).unwrap_err();
    assert!(matches!(err, EmailError::Unreachable(_)));
    let _ = failing.logout();
    let _ = handle.join();

    // After transient fetch failure, persisted state must NOT remain stuck in "fetching".
    let state = store::read_state(root).unwrap();
    assert!(!state.fetching_active);
    assert_eq!(state.phase, "steady");

    // Simulate a process crash leaving stale "fetching" or "scanning" in state.json.
    let mut crashed_fetch = state.clone();
    crashed_fetch.fetching_active = true;
    crashed_fetch.phase = "fetching".to_owned();
    store::write_state(root, &crashed_fetch).unwrap();

    let dead_fetch = sync::status_snapshot_with_activity(root, &tz, false).unwrap();
    assert_eq!(dead_fetch.phase, "steady");
    assert!(!dead_fetch.syncing);
    assert!(!dead_fetch.sync.active);

    let live_fetch = sync::status_snapshot_with_activity(root, &tz, true).unwrap();
    assert_eq!(live_fetch.phase, "fetching");
    assert!(live_fetch.syncing);
    assert!(live_fetch.sync.active);

    let mut crashed_scan = state;
    crashed_scan.scan_complete = false;
    crashed_scan.scan_paused = false;
    crashed_scan.phase = "scanning".to_owned();
    store::write_state(root, &crashed_scan).unwrap();

    let dead_scan = sync::status_snapshot_with_activity(root, &tz, false).unwrap();
    assert_eq!(dead_scan.phase, "scan_paused");
    assert!(dead_scan.scan.paused);
    assert!(!dead_scan.syncing);

    let live_scan = sync::status_snapshot_with_activity(root, &tz, true).unwrap();
    assert_eq!(live_scan.phase, "scanning");
    assert!(!live_scan.scan.paused);
    assert!(live_scan.syncing);
}

#[test]
fn syncs_that_keep_stopping_raise_attention_without_pausing_and_a_completed_sync_clears_it() {
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Header, Part};
    use solstone_core_sign_in_custody::Tier;
    use std::sync::{Arc, Mutex};

    struct Faulty {
        inner: Box<dyn ImapSource + Send>,
        fault: Arc<Mutex<Option<EmailError>>>,
    }
    impl ImapSource for Faulty {
        fn list_mailboxes(&mut self) -> crate::error::Result<Vec<MailboxInfo>> {
            if let Some(err) = self.fault.lock().unwrap().take() {
                return Err(err);
            }
            self.inner.list_mailboxes()
        }
        fn examine_mailbox(
            &mut self,
            name: &str,
            role: crate::folders::FolderRole,
        ) -> crate::error::Result<MailboxInfo> {
            self.inner.examine_mailbox(name, role)
        }
        fn discover_uids(
            &mut self,
            mailbox: &MailboxInfo,
            min_uid: u32,
        ) -> crate::error::Result<Vec<u32>> {
            self.inner.discover_uids(mailbox, min_uid)
        }
        fn scan_page(
            &mut self,
            mailbox: &MailboxInfo,
            lo: u32,
            hi: u32,
        ) -> crate::error::Result<Vec<Header>> {
            self.inner.scan_page(mailbox, lo, hi)
        }
        fn fetch_texts(
            &mut self,
            reqs: &[(&Header, &Part)],
        ) -> crate::error::Result<Vec<Option<String>>> {
            self.inner.fetch_texts(reqs)
        }
        fn wire_audit(&self) -> WireAudit {
            self.inner.wire_audit()
        }
        fn logout(&mut self) -> crate::error::Result<()> {
            self.inner.logout()
        }
    }

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let tz = denver_tz();
    let now = now_ts();
    let (stream, handle) = mock_server(sample_mailbox_messages()).spawn();
    let client = ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let fault = Arc::new(Mutex::new(None));
    let mut source = Faulty {
        inner: Box::new(client),
        fault: Arc::clone(&fault),
    };
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd 1234 efgh 5678",
        &mut source,
        now,
    )
    .unwrap();
    sync::run_header_scan(root, &mut source, now, &tz, false).unwrap();
    sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();

    let mut faulted_sync = |err: EmailError| {
        *fault.lock().unwrap() = Some(err);
        sync::run_sync(root, &mut source, now, &tz, SyncOptions::default()).unwrap_err();
        sync::status_snapshot(root, &tz).unwrap()
    };
    let scheduled_sync_opens = || {
        matches!(
            sync::live_start(root, true, Tier::Hardware, false).unwrap(),
            sync::LiveStart::Open(_)
        )
    };

    // Transient unreachable / server protocol blips keep Email calm `on` while scheduled syncs keep retrying.
    let once = faulted_sync(EmailError::Unreachable("connection dropped".into()));
    assert_eq!(once.attention_reason, None);
    assert_eq!(once.state, "on");
    assert!(!sync::needs_attention(root));

    let twice = faulted_sync(EmailError::Unreachable("connection dropped".into()));
    assert_eq!(twice.attention_reason, None);
    assert_eq!(twice.state, "on");
    assert!(!sync::needs_attention(root));
    assert!(scheduled_sync_opens());

    let refused = faulted_sync(EmailError::Protocol("NO [SERVERBUG] try later".into()));
    assert_eq!(refused.attention_reason, None);
    assert_eq!(refused.state, "on");
    assert!(!sync::needs_attention(root));
    assert!(scheduled_sync_opens());

    // A local Storage or Sqlite fault raised during `run_sync` immediately persists `"storage"` attention.
    let storage_fault = faulted_sync(EmailError::Storage("disk full".into()));
    assert_eq!(storage_fault.attention_reason.as_deref(), Some("storage"));
    assert_eq!(storage_fault.state, "needs_attention");
    assert!(sync::needs_attention(root));
    assert!(!scheduled_sync_opens());

    // Recover by updating password (also clears any accumulated transient `sync_fault` telemetry).
    let (stream2, handle2) = mock_server(sample_mailbox_messages()).spawn();
    let mut client2 =
        ImapClient::from_stream(stream2, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::update_password(root, "abcd1234efgh5678", &mut client2).unwrap();
    let _ = client2.logout();
    let _ = handle2.join();
    let st_after_pw = store::read_state(root).unwrap();
    assert_eq!(st_after_pw.attention_reason, None);
    assert_eq!(st_after_pw.failed_syncs, 0);
    assert_eq!(st_after_pw.sync_fault, None);

    // Sqlite faults during `run_sync` also persist `"storage"` attention, and updating password clears them.
    let sqlite_fault = faulted_sync(EmailError::Sqlite(rusqlite::Error::InvalidQuery));
    assert_eq!(sqlite_fault.attention_reason.as_deref(), Some("storage"));
    assert_eq!(sqlite_fault.state, "needs_attention");
    assert!(sync::needs_attention(root));
    let (stream3, handle3) = mock_server(sample_mailbox_messages()).spawn();
    let mut client3 =
        ImapClient::from_stream(stream3, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::update_password(root, "abcd1234efgh5678", &mut client3).unwrap();
    let _ = client3.logout();
    let _ = handle3.join();

    // Completing a sync keeps everything clean.
    let report = sync::run_sync(root, &mut source, now, &tz, SyncOptions::default()).unwrap();
    assert!(report.landed_messages > 0);
    let recovered = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(recovered.attention_reason, None);
    assert_eq!(recovered.state, "on");
    assert!(!sync::needs_attention(root));

    // A Storage fault during top-level `run_header_scan` (the web-UI scan chokepoint)
    // must also persist `"storage"` attention instead of silently landing in `scan_paused`.
    *fault.lock().unwrap() = Some(EmailError::Storage("header cache disk full".into()));
    sync::run_header_scan(root, &mut source, now, &tz, false).unwrap_err();
    let scan_fault = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(scan_fault.attention_reason.as_deref(), Some("storage"));
    assert_eq!(scan_fault.state, "needs_attention");
    assert!(sync::needs_attention(root));

    let _ = source.logout();
    let _ = handle.join();

    // Corrupt `state.json` must surface Attention("storage") in catalog_summary & needs_attention, never green Connected.
    std::fs::write(root.join("config/email/state.json"), b"{corrupt").unwrap();
    let corrupt_summary = sync::catalog_summary(root);
    assert_eq!(corrupt_summary.state, sync::EmailCatalogState::Attention);
    assert_eq!(corrupt_summary.attention_reason.as_deref(), Some("storage"));
    assert!(sync::needs_attention(root));
}

#[test]
fn steady_noop_scan_skips_decision_rewrite_until_rules_or_uid_changes() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();

    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd 1234 efgh 5678",
        &mut client,
        now,
    )
    .unwrap();
    sync::run_header_scan(root, &mut client, now, &tz, false).unwrap();
    client.logout().unwrap();
    let _ = handle.join();

    // Marker line appended to decisions.jsonl: a no-op tick must not rewrite the file.
    let decisions_file = store::decisions_path(root);
    let orig = std::fs::read_to_string(&decisions_file).unwrap();
    let with_blank = format!("{orig}\n");
    std::fs::write(&decisions_file, &with_blank).unwrap();

    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let later = Timestamp::from_second(now.as_second() + 3600).unwrap();
    let noop = sync::run_header_scan(root, &mut client, later, &tz, false).unwrap();
    assert!(noop.complete);
    assert_eq!(noop.eligible_sent, 5);
    client.logout().unwrap();
    let _ = handle.join();
    assert_eq!(
        std::fs::read_to_string(&decisions_file).unwrap(),
        with_blank,
        "0-new-mail tick at current rules_version must skip rewriting decisions.jsonl"
    );

    // Simulating an upgrade from an earlier rules_version must force re-evaluation.
    let mut st = store::read_state(root).unwrap();
    st.last_rules_version = 1;
    store::write_state(root, &st).unwrap();
    let (stream, handle) = mock_server(msgs).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::run_header_scan(root, &mut client, later, &tz, false).unwrap();
    client.logout().unwrap();
    let _ = handle.join();
    assert_eq!(
        std::fs::read_to_string(&decisions_file).unwrap(),
        orig,
        "older last_rules_version must trigger full decision re-evaluation"
    );
    assert_eq!(
        store::read_state(root).unwrap().last_rules_version,
        crate::select::RULES_VERSION
    );
}

#[test]
fn upgrading_recovers_selected_mixed_calendar_mail_and_legacy_opaque_filenames_without_body_reads()
{
    let d = TempDir::new().unwrap();
    let root = d.path();
    let mut mail = sample_mailbox_messages();
    let mixed = concat!(
        r#"(("TEXT" "PLAIN" NIL NIL NIL "7BIT" 40 1 NIL NIL NIL)"#,
        r#"("TEXT" "CALENDAR" ( "NAME" "event.ics") NIL NIL "7BIT" 90 4 NIL ("ATTACHMENT" ("FILENAME" "event.ics")) NIL)"#,
        r#"("APPLICATION" "OCTET-STREAM" NIL NIL NIL "BASE64" 40 NIL ("ATTACHMENT" ("FILENAME*" "utf-8''caf%C3%A9.pdf")) NIL) "MIXED" NIL NIL NIL)"#
    );
    // The fixture's owner note was rejected by the old presence-of-ICS rule.
    mail.iter_mut().find(|m| m.uid == 6).unwrap().bodystructure = mixed.into();
    let (stream, handle) = mock_server(mail).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut client,
        now_ts(),
    )
    .unwrap();
    sync::run_header_scan(root, &mut client, now_ts(), &denver_tz(), false).unwrap();

    let db = rusqlite::Connection::open(store::header_cache_path(root)).unwrap();
    db.execute("UPDATE messages SET json=json_remove(json_set(json,'$.tree.children[2].filename',null),'$.attachment_names_checked') WHERE key='gm:1006'", []).unwrap();
    let mut previous = store::read_decisions(root).unwrap();
    let item = previous.iter_mut().find(|d| d.key == "gm:1006").unwrap();
    item.rules_version = 2;
    item.outcome = "left_out".into();
    item.reason = Some("calendar_part".into());
    item.left_out_bucket = Some(LeftOutBucket::CalendarResponses);
    item.message_type = None;
    store::write_decisions(root, &previous).unwrap();
    let mut state = store::read_state(root).unwrap();
    state.last_rules_version = 2;
    store::write_state(root, &state).unwrap();

    let prior = client.wire_audit();
    sync::run_header_scan(root, &mut client, now_ts(), &denver_tz(), false).unwrap();
    let corrected = client.wire_audit();
    assert_eq!(corrected.body_section_requests, 0);
    assert_eq!(corrected.header_requests, prior.header_requests + 1);
    let h = crate::cache::HeaderCache::open(&store::header_cache_path(root))
        .unwrap()
        .get("gm:1006")
        .unwrap()
        .unwrap();
    assert_eq!(h.tree.children[2].filename.as_deref(), Some("café.pdf"));
    assert!(h.attachment_names_checked);
    assert_eq!(
        store::read_decisions(root)
            .unwrap()
            .iter()
            .find(|d| d.key == "gm:1006")
            .unwrap()
            .outcome,
        "selected"
    );
    sync::run_header_scan(root, &mut client, now_ts(), &denver_tz(), false).unwrap();
    assert_eq!(
        client.wire_audit().header_requests,
        corrected.header_requests
    );
    client.logout().unwrap();
    let log = handle.join().unwrap();
    assert!(
        log.iter()
            .any(|line| line.contains("UID FETCH 6 (") && line.contains("BODYSTRUCTURE"))
    );
}

#[test]
fn attachment_choice_enriches_existing_exchanges_and_retries_one_occurrence() {
    use std::collections::HashSet;

    use crate::choice::AttachmentScope;
    use crate::error::Result;
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Addr, Header, Location, Part};
    use solstone_core_format::content::segment_items::{self, AttachmentStateRecord};

    struct Mail {
        headers: Vec<Header>,
        downloads: Vec<(String, Vec<u32>)>,
        damaged: bool,
    }
    impl ImapSource for Mail {
        fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(vec![MailboxInfo {
                name: "All Mail".into(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role: crate::folders::FolderRole::All,
                is_gmail_all_mail: true,
            }])
        }
        fn examine_mailbox(
            &mut self,
            name: &str,
            role: crate::folders::FolderRole,
        ) -> Result<MailboxInfo> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role,
                is_gmail_all_mail: true,
            })
        }
        fn scan_page(&mut self, _: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
            Ok(self
                .headers
                .iter()
                .filter(|h| (lo..=hi).contains(&h.location.uid))
                .cloned()
                .collect())
        }
        fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
            Ok(reqs.iter().map(|(h,_)| Some(match h.key.as_str() {
                "gm:1" => "<div>Original question</div>",
                "gm:2" => r#"<div>Start</div><div id="divRplyFwdMsg">From: Casey</div><div>Original question</div><div><img src="cid:quoted"></div><div>Here it is <img src="cid:sketch"></div><div class="gmail_signature"><img src="cid:logo"></div>"#,
                _ => r#"<p>Here it is <img src="cid:sketch"></p><div class="gmail_signature"><img src="cid:logo"></div>"#,
            }.into())).collect())
        }
        fn fetch_attachment(
            &mut self,
            h: &Header,
            p: &Part,
            encoded: usize,
            decoded: usize,
        ) -> Result<Option<Vec<u8>>> {
            assert!(p.size <= encoded as u64);
            assert!(decoded <= crate::attachment_parts::HARD_LIMIT);
            self.downloads.push((h.key.clone(), p.path.clone()));
            if self.damaged && p.filename.as_deref() == Some("retry.pdf") {
                return Err(crate::error::EmailError::Unreachable(
                    "temporary read failure".into(),
                ));
            }
            Ok(Some(
                format!("contents for {} {:?}", h.key, p.path).into_bytes(),
            ))
        }
        fn wire_audit(&self) -> WireAudit {
            WireAudit::default()
        }
        fn logout(&mut self) -> Result<()> {
            Ok(())
        }
    }
    let base = Timestamp::now();
    let zone = TimeZone::UTC;
    let part = |n, mime: &str, name: Option<&str>, cid: Option<&str>| Part {
        path: vec![n],
        mime: mime.into(),
        size: 42,
        filename: name.map(str::to_owned),
        content_id: cid.map(str::to_owned),
        disposition: name.map(|_| "attachment".into()),
        ..Default::default()
    };
    let message = |uid: u32, owner: bool, parent: Option<&str>, children| {
        let sender = if owner {
            "maya@example.com"
        } else {
            "casey@example.com"
        };
        Header {
            key: format!("gm:{uid}"),
            gm_msgid: Some(uid.to_string()),
            message_id: Some(format!("m{uid}@example.com")),
            from: vec![Addr {
                address: Some(sender.into()),
                name: None,
            }],
            labels: if owner { vec!["\\Sent".into()] } else { vec![] },
            in_reply_to: parent.into_iter().map(str::to_owned).collect(),
            date_ms: Some(base.as_millisecond() - 3 * 86_400_000 - (4 - i64::from(uid)) * 600_000),
            tree: Part {
                mime: "multipart/mixed".into(),
                children,
                ..Default::default()
            },
            attachment_names_checked: true,
            location: Location {
                mailbox: "All Mail".into(),
                uid_validity: 1,
                uid,
            },
            ..Default::default()
        }
    };
    let body = part(1, "text/html", None, None);
    let parent = message(
        1,
        false,
        None,
        vec![
            body.clone(),
            part(2, "application/pdf", Some("parent.pdf"), None),
        ],
    );
    let sent = message(
        2,
        true,
        Some("m1@example.com"),
        vec![
            body.clone(),
            part(2, "application/pdf", Some("match.pdf"), None),
            part(3, "application/pdf", Some("match.pdf"), None),
            part(4, "image/png", None, Some("sketch")),
            part(5, "image/png", None, Some("logo")),
            part(6, "application/pdf", Some("retry.pdf"), None),
            part(7, "text/calendar", Some("invite.ics"), None),
            Part {
                size: crate::attachment_parts::AUTO_ENCODED_LIMIT as u64 + 1,
                ..part(8, "application/pdf", Some("large.pdf"), None)
            },
            Part {
                size: crate::attachment_parts::HARD_LIMIT as u64 + 1,
                ..part(9, "application/pdf", Some("oversize.pdf"), None)
            },
            part(10, "image/png", None, Some("quoted")),
        ],
    );
    let reply = message(3, true, Some("m1@example.com"), vec![body]);
    let mut mail = Mail {
        headers: vec![parent, sent, reply],
        damaged: true,
        downloads: vec![],
    };
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut mail,
        base,
    )
    .unwrap();
    sync::run_header_scan(root, &mut mail, base, &zone, false).unwrap();
    let set = |scope, keep_originals| {
        sync::save_choice_with_files(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            base,
            &zone,
            Some(scope),
            Some(keep_originals),
        )
        .unwrap()
    };
    let run = |mail: &mut Mail| {
        sync::run_sync_with_hooks(root, mail, base, &zone, Default::default(), None, None).unwrap()
    };
    set(AttachmentScope::Names, false);
    assert_eq!(run(&mut mail).landed_messages, 2);
    assert!(mail.downloads.is_empty());

    let landed_initial = store::read_landed(root).unwrap();
    let rec = landed_initial
        .iter()
        .find(|r| r.key == "gm:2")
        .unwrap()
        .clone();
    let segment = root.join("chronicle").join(&rec.segment_rel);
    let transcript_path = segment.join("conversation_transcript.jsonl");
    let transcript_before = std::fs::read(&transcript_path).unwrap();

    // Sync never waits on Sense: backfill_paused and higher-priority WorkInventory
    // do NOT hold back raw attachment landing.
    let journal_config = root.join("config/journal.json");
    let set_paused = |paused: bool| {
        let mut config: Value =
            serde_json::from_slice(&std::fs::read(&journal_config).unwrap()).unwrap();
        config["identity"]["timezone"] = "UTC".into();
        config["processing"]["backfill_paused"] = paused.into();
        std::fs::write(&journal_config, serde_json::to_vec(&config).unwrap()).unwrap();
    };
    set_paused(true);
    let mut inventory = solstone_core_system::work_inventory::WorkInventory::default();
    inventory.bands[0].eligible = 1;
    inventory.publish(root).unwrap();
    set(AttachmentScope::Both, false);

    let preview = crate::attachment_sync::preview(
        root,
        &store::read_choice(root).unwrap().unwrap(),
        &store::read_decisions(root).unwrap(),
    )
    .unwrap();
    assert_eq!(preview.sent.remaining_images, 3);
    assert_eq!(preview.sent.pdfs, 3);
    assert_eq!(
        preview.sent.remaining_files, 6,
        "PDFs and inline images are all counted without checking reader availability"
    );

    let mut live = message(
        4,
        true,
        None,
        vec![
            part(1, "text/html", None, None),
            part(2, "image/png", Some("live.png"), None),
        ],
    );
    live.date_ms = Some(base.as_millisecond());
    mail.headers.push(live);

    let noticed = std::cell::RefCell::new(Vec::<(String, String, Vec<String>, bool)>::new());
    {
        let on_batch = |_run_id: &str, batch: &[sync::CreatedEmailSegment]| {
            for seg in batch {
                noticed.borrow_mut().push((
                    seg.day.clone(),
                    seg.segment.clone(),
                    seg.attachment_files
                        .iter()
                        .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_owned))
                        .collect(),
                    seg.transcript_created,
                ));
            }
            // The files landed but the supervisor was unavailable.
            Ok(false)
        };
        let report = sync::run_sync_with_hooks(
            root,
            &mut mail,
            base,
            &zone,
            Default::default(),
            Some(&on_batch),
            None,
        )
        .unwrap();
        assert_eq!(report.landed_messages, 1);
    }
    let noticed = noticed.into_inner();
    // Live exchange announced its attachment in the initial batch (transcript_created = true),
    // and historical exchanges landed despite backfill_paused + live inventory work
    // with transcript_created = false (late landing).
    assert!(
        noticed
            .iter()
            .any(|(_, _, files, created)| *created && files.len() == 1),
        "live batch should include its raw att_* before on_batch"
    );
    assert!(
        noticed
            .iter()
            .any(|(_, _, files, created)| !*created && !files.is_empty()),
        "historical late-landing emits transcript_created = false"
    );

    let retried = std::cell::RefCell::new(BTreeSet::new());
    let retry = |_: &str, batch: &[sync::CreatedEmailSegment]| {
        for seg in batch {
            assert!(!seg.transcript_created);
            for path in &seg.attachment_files {
                assert!(path.is_file());
                assert!(retried.borrow_mut().insert(path.clone()));
            }
        }
        Ok(true)
    };
    for _ in 0..2 {
        crate::attachment_sync::replay_notices(root, Some(&retry)).unwrap();
    }
    assert!(!retried.into_inner().is_empty());
    // conversation_transcript.jsonl is immutable across attachment enrichment.
    assert_eq!(std::fs::read(&transcript_path).unwrap(), transcript_before);

    let history = || store::read_state(root).unwrap();
    let row: Value = serde_json::from_str(
        std::str::from_utf8(&transcript_before)
            .unwrap()
            .lines()
            .nth(1)
            .unwrap(),
    )
    .unwrap();
    let list = row["attachments"].as_array().unwrap();
    let derive =
        |v: &Value| segment_items::derive_attachment_state(root, &rec.day, &rec.segment, v, None);
    let id0 = list[0]["attachment_id"].as_str().unwrap();
    let id1 = list[1]["attachment_id"].as_str().unwrap();
    let id2 = list[2]["attachment_id"].as_str().unwrap();
    let id4 = list[4]["attachment_id"].as_str().unwrap();
    let id6 = list[6]["attachment_id"].as_str().unwrap();
    let id7 = list[7]["attachment_id"].as_str().unwrap();
    assert_eq!(list[0]["name"], list[1]["name"]);
    assert_ne!(id0, id1);
    for (id, section) in [(id0, 2), (id1, 3)] {
        let raw = segment_items::find_raw_attachment(&segment, id).unwrap();
        assert_eq!(
            std::fs::read(&raw).unwrap(),
            format!("contents for gm:2 [{section}]").into_bytes()
        );
        let input = segment_items::read_input(&segment, id).unwrap();
        assert_eq!(input.mime, "application/pdf");
        assert!(!input.keep_original);
    }
    assert_eq!(derive(&list[0])["state"], "pending");
    assert_eq!(derive(&list[1])["state"], "pending");
    assert_eq!(derive(&list[2])["state"], "pending");
    assert!(segment_items::find_raw_attachment(&segment, id2).is_some());
    assert_eq!(list[2]["inline_context"], "authored");
    assert_eq!(list[2]["state"], "names_only");
    assert_ne!(list[8]["inline_context"], "authored");
    assert!(!mail.downloads.iter().any(|(_, p)| p == &[10]));
    assert_eq!(derive(&list[3])["state"], "decorative");
    // retry.pdf hit transient Unreachable -> no raw file, no state.json, exchange left unchecked.
    assert!(segment_items::find_raw_attachment(&segment, id4).is_none());
    assert!(segment_items::read_state(&segment, id4).is_none());
    assert_eq!(derive(&list[5])["state"], "unsupported");
    assert_eq!(derive(&list[6])["state"], "too_large");
    assert_eq!(derive(&list[7])["state"], "over_limit");
    assert!(crate::attachment_sync::queue_item(root, &rec.day, &rec.segment, id7).is_err());
    assert!(!mail.downloads.iter().any(|(_, p)| p == &[8] || p == &[9]));
    assert_eq!(
        row["reply_to"]["attachments"][0]["sender"],
        "casey@example.com"
    );
    assert_eq!(
        mail.downloads.iter().filter(|(k, _)| k == "gm:1").count(),
        1,
        "shared parent attachment downloaded once"
    );
    assert!(!mail.downloads.iter().any(|(_, p)| p == &[5] || p == &[7]));

    // Fresh-account reports upsert produces Some(FileProgress) without record_estimate.
    let progress = sync::status_snapshot(root, &zone)
        .unwrap()
        .file_progress
        .unwrap();
    assert!(progress.exchanges_total >= 2);

    // Auth vs offline attention helper checks remain accurate while history has unchecked items.
    sync::record_sync_failure(root, &crate::error::EmailError::AuthFailed).unwrap();
    assert!(sync::file_history_needs_owner(root, &history()));
    sync::update_password(root, "abcd1234efgh5678", &mut mail).unwrap();
    for _ in 0..2 {
        sync::record_sync_failure(
            root,
            &crate::error::EmailError::Unreachable("offline".into()),
        )
        .unwrap();
    }
    assert!(!sync::needs_attention(root));
    assert!(!sync::file_history_needs_owner(root, &history()));

    // Simulate Sense settling id0 and id1 (with !keep_original unlinking raw), then simulate
    // crash recovery for `installing = 1` AFTER Sense already unlinked id0's raw file.
    let settle_doc = |id: &str, keep: bool| {
        let dir = segment.join("items").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        let st = AttachmentStateRecord {
            state: "ready".into(),
            settled: true,
            kind: Some("documents".into()),
            partial: Some(false),
            keep_original: Some(keep),
            ..Default::default()
        };
        std::fs::write(dir.join("state.json"), serde_json::to_vec(&st).unwrap()).unwrap();
        std::fs::write(dir.join("document_transcript.md"), format!("# doc {id}\n")).unwrap();
        if !keep && let Some(raw) = segment_items::find_raw_attachment(&segment, id) {
            std::fs::remove_file(raw).unwrap();
        }
        let _ = std::fs::remove_file(dir.join("input.json"));
    };
    settle_doc(id0, false);
    settle_doc(id1, false);
    {
        let db =
            rusqlite::Connection::open(store::config_dir(root).join("attachment-state.sqlite"))
                .unwrap();
        db.execute("UPDATE items SET installing=1 WHERE id=?1", [id0])
            .unwrap();
    }
    let downloads_before_retry = mail.downloads.len();
    mail.damaged = false;
    set(AttachmentScope::Both, true);
    run(&mut mail);
    // Only retry.pdf ([6]) was downloaded — zero re-fetches for id0 (settled while installing=1)!
    assert_eq!(
        &mail.downloads[downloads_before_retry..],
        &[("gm:2".to_owned(), vec![6])]
    );
    assert_eq!(derive(&list[4])["state"], "pending");
    assert!(
        segment_items::read_input(&segment, id4)
            .unwrap()
            .keep_original
    );
    let progress_done = sync::status_snapshot(root, &zone)
        .unwrap()
        .file_progress
        .unwrap();
    assert_eq!(progress_done.exchanges_done, progress_done.exchanges_total);

    // Manual pick for too_large attachment works even while paused.
    let before_pick = mail.downloads.len();
    crate::attachment_sync::queue_item(root, &rec.day, &rec.segment, id6).unwrap();
    // The selection can narrow, or the only reply to a parent can disappear,
    // between queuing and the next pass. Neither may spin under sync.lock.
    for _ in 0..2 {
        let mut seen = std::collections::HashSet::new();
        let before = mail.downloads.len();
        crate::attachment_sync::enrich(
            root,
            &mut mail,
            &store::AccountIdentity::from_account("maya@example.com"),
            &store::read_choice(root).unwrap().unwrap(),
            &[],
            &[],
            None,
            &mut seen,
            &Default::default(),
        )
        .unwrap();
        assert!(
            !crate::attachment_sync::has_unattempted_requests(
                root,
                &store::AccountIdentity::from_account("maya@example.com").storage_key(),
                &seen
            )
            .unwrap()
        );
        assert!(
            crate::attachment_sync::has_unattempted_requests(
                root,
                &store::AccountIdentity::from_account("maya@example.com").storage_key(),
                &Default::default()
            )
            .unwrap()
        );
        assert_eq!(mail.downloads.len(), before);
    }
    run(&mut mail);
    assert_eq!(
        &mail.downloads[before_pick..],
        &[("gm:2".to_owned(), vec![8])]
    );
    assert_eq!(derive(&list[6])["state"], "pending");

    // Simulate power loss after writing staged .att_<id>.pdf.tmp before rename.
    let raw6 = segment_items::find_raw_attachment(&segment, id6).unwrap();
    let raw6_name = raw6.file_name().unwrap().to_str().unwrap().to_owned();
    let staged_tmp = segment.join(format!(".{raw6_name}.tmp"));
    std::fs::rename(&raw6, &staged_tmp).unwrap();
    {
        let db =
            rusqlite::Connection::open(store::config_dir(root).join("attachment-state.sqlite"))
                .unwrap();
        db.execute("UPDATE items SET installing=1 WHERE id=?1", [id6])
            .unwrap();
        db.execute("DELETE FROM checked WHERE key=?1", [&rec.key])
            .unwrap();
    }
    let before_recover = mail.downloads.len();
    run(&mut mail);
    assert_eq!(mail.downloads.len(), before_recover);
    assert!(segment_items::find_raw_attachment(&segment, id6).is_some());

    // Removing a settled item dir stays absent and is never re-fetched on re-sync.
    let file_dir = segment.join("items").join(id1);
    std::fs::remove_dir_all(&file_dir).unwrap();
    set(AttachmentScope::Sent, false);
    let before_narrow = mail.downloads.len();
    run(&mut mail);
    assert_eq!(mail.downloads.len(), before_narrow);
    assert!(!file_dir.exists());
    assert_eq!(store::read_landed(root).unwrap().len(), 3);

    // Settled item with keep_original = true keeps its raw att_* byte-identical across disconnect.
    settle_doc(id4, true);
    mail.headers.clear();
    let choice = store::read_choice(root).unwrap().unwrap();
    sync::disconnect(root, base).unwrap();
    let orig = segment_items::original_path(&segment, id4).unwrap();
    assert_eq!(std::fs::read(orig).unwrap(), b"contents for gm:2 [6]");
    assert!(
        segment
            .join("items")
            .join(id4)
            .join("document_transcript.md")
            .is_file()
    );
    assert_eq!(std::fs::read(&transcript_path).unwrap(), transcript_before);

    // A mailbox deletion can remove the last landed exchange.
    let mut attempted = HashSet::new();
    crate::attachment_sync::enrich(
        root,
        &mut mail,
        &store::AccountIdentity::from_account("maya@example.com"),
        &choice,
        &[],
        &[],
        None,
        &mut attempted,
        &Default::default(),
    )
    .unwrap();
    assert_eq!(
        (history().file_history_done, history().file_history_total),
        (0, 0)
    );
}

#[test]
fn document_attachments_land_raw_without_pdf_check_and_upgrade_cleanly_from_v1_policy() {
    use crate::choice::AttachmentScope;
    use crate::error::Result;
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Addr, Header, Location, Part};
    use solstone_core_format::content::segment_items::{self, AttachmentStateRecord};

    struct DocMail {
        headers: Vec<Header>,
        downloads: Vec<(String, Vec<u32>)>,
    }
    impl ImapSource for DocMail {
        fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(vec![MailboxInfo {
                name: "All Mail".into(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role: crate::folders::FolderRole::All,
                is_gmail_all_mail: true,
            }])
        }
        fn examine_mailbox(
            &mut self,
            name: &str,
            role: crate::folders::FolderRole,
        ) -> Result<MailboxInfo> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role,
                is_gmail_all_mail: true,
            })
        }
        fn scan_page(&mut self, _: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
            Ok(self
                .headers
                .iter()
                .filter(|h| (lo..=hi).contains(&h.location.uid))
                .cloned()
                .collect())
        }
        fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
            Ok(reqs
                .iter()
                .map(|_| Some("<p>Attached files.</p>".into()))
                .collect())
        }
        fn fetch_attachment(
            &mut self,
            h: &Header,
            p: &Part,
            _: usize,
            _: usize,
        ) -> Result<Option<Vec<u8>>> {
            self.downloads.push((h.key.clone(), p.path.clone()));
            Ok(Some(
                format!("payload for {} {:?}", h.key, p.filename).into_bytes(),
            ))
        }
        fn wire_audit(&self) -> WireAudit {
            WireAudit::default()
        }
        fn logout(&mut self) -> Result<()> {
            Ok(())
        }
    }

    let base = Timestamp::now();
    let zone = TimeZone::UTC;
    let part = |n, mime: &str, name: Option<&str>| Part {
        path: vec![n],
        mime: mime.into(),
        size: 64,
        filename: name.map(str::to_owned),
        disposition: name.map(|_| "attachment".into()),
        ..Default::default()
    };
    let docx_mime = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let sent = Header {
        key: "gm:1".into(),
        gm_msgid: Some("1".into()),
        message_id: Some("m1@example.com".into()),
        from: vec![Addr {
            address: Some("maya@example.com".into()),
            name: None,
        }],
        labels: vec!["\\Sent".into()],
        date_ms: Some(base.as_millisecond()),
        tree: Part {
            mime: "multipart/mixed".into(),
            children: vec![
                part(1, "text/html", None),
                part(2, "application/pdf", Some("scan.pdf")),
                part(3, docx_mime, Some("brief.docx")),
                part(4, "text/plain", Some("note.txt")),
                part(5, "text/plain", Some("deleted.txt")),
            ],
            ..Default::default()
        },
        attachment_names_checked: true,
        location: Location {
            mailbox: "All Mail".into(),
            uid_validity: 1,
            uid: 1,
        },
        ..Default::default()
    };

    let mut mail = DocMail {
        headers: vec![sent],
        downloads: vec![],
    };
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut mail,
        base,
    )
    .unwrap();
    sync::run_header_scan(root, &mut mail, base, &zone, false).unwrap();
    sync::save_choice_with_files(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Both),
        Some(false),
    )
    .unwrap();

    // 1. Preview counts all 4 eligible files (including scan.pdf) without PDF reader gating.
    let preview = crate::attachment_sync::preview(
        root,
        &store::read_choice(root).unwrap().unwrap(),
        &store::read_decisions(root).unwrap(),
    )
    .unwrap();
    assert_eq!(preview.sent.pdfs, 1);
    assert_eq!(preview.sent.remaining_images, 0);
    assert_eq!(preview.sent.remaining_files, 4);

    // 2. Sync lands all 4 eligible attachments as raw files (no reader check at landing).
    let res = sync::run_sync_with_hooks(
        root,
        &mut mail,
        base,
        &zone,
        SyncOptions::default(),
        None,
        None,
    )
    .unwrap();
    assert_eq!(res.landed_messages, 1);
    assert_eq!(mail.downloads.len(), 4);

    let landed = store::read_landed(root).unwrap();
    let rec = landed.iter().find(|r| r.key == "gm:1").unwrap();
    let segment = root.join("chronicle").join(&rec.segment_rel);
    let transcript_path = segment.join("conversation_transcript.jsonl");
    let read_turn = || {
        let raw = std::fs::read_to_string(&transcript_path).unwrap();
        serde_json::from_str::<Value>(raw.lines().nth(1).unwrap()).unwrap()
    };
    let turn = read_turn();
    let atts = turn["attachments"].as_array().unwrap();
    let pdf_id = atts[0]["attachment_id"].as_str().unwrap().to_owned();
    let docx_id = atts[1]["attachment_id"].as_str().unwrap().to_owned();
    let note_id = atts[2]["attachment_id"].as_str().unwrap().to_owned();
    let deleted_id = atts[3]["attachment_id"].as_str().unwrap().to_owned();
    for id in [&pdf_id, &docx_id, &note_id, &deleted_id] {
        assert!(segment_items::find_raw_attachment(&segment, id).is_some());
    }

    // 3. Simulate a pre-upgrade v1/v2 journal state:
    //    - note.txt already published as ready (raw removed).
    //    - deleted.txt erased on disk with legacy item_ref (tombstoned "removed").
    //    - scan.pdf legacy "reader_unavailable" without items row.
    //    - brief.docx legacy v1 "unsupported" (NO "attempted" key) without items row.
    //    - checked.policy rewritten from "v3-..." to "v1-...".
    for id in [&pdf_id, &docx_id, &note_id, &deleted_id] {
        if let Some(raw) = segment_items::find_raw_attachment(&segment, id) {
            std::fs::remove_file(raw).unwrap();
        }
        let item_dir = segment.join("items").join(id);
        if item_dir.exists() {
            std::fs::remove_dir_all(&item_dir).unwrap();
        }
    }
    let note_dir = segment.join("items").join(&note_id);
    std::fs::create_dir_all(&note_dir).unwrap();
    std::fs::write(note_dir.join("note_transcript.md"), "# note\n").unwrap();
    std::fs::write(
        note_dir.join("state.json"),
        serde_json::to_vec(&AttachmentStateRecord {
            state: "ready".into(),
            settled: true,
            kind: Some("notes".into()),
            partial: Some(false),
            keep_original: Some(false),
            ..Default::default()
        })
        .unwrap(),
    )
    .unwrap();
    {
        let raw = std::fs::read_to_string(&transcript_path).unwrap();
        let mut lines: Vec<String> = raw.lines().map(str::to_owned).collect();
        let mut t: Value = serde_json::from_str(&lines[1]).unwrap();
        t["attachments"][0]["state"] = Value::String("reader_unavailable".into());
        let docx_row = t["attachments"][1].as_object_mut().unwrap();
        docx_row.insert("state".into(), Value::String("unsupported".into()));
        docx_row.remove("attempted");
        t["attachments"][2]["state"] = Value::String("ready".into());
        t["attachments"][2]["item_ref"] = Value::String(note_id.clone());
        t["attachments"][3]["state"] = Value::String("ready".into());
        t["attachments"][3]["item_ref"] = Value::String(deleted_id.clone());
        lines[1] = t.to_string();
        std::fs::write(&transcript_path, format!("{}\n", lines.join("\n"))).unwrap();
    }
    {
        let db =
            rusqlite::Connection::open(store::config_dir(root).join("attachment-state.sqlite"))
                .unwrap();
        db.execute(
            "DELETE FROM items WHERE id IN (?1, ?2)",
            [&pdf_id, &docx_id],
        )
        .unwrap();
        db.execute(
            "UPDATE checked SET policy = REPLACE(policy, 'v3-', 'v1-')",
            [],
        )
        .unwrap();
    }

    // 4. Re-running sync upgrades under v3 policy:
    //    - Re-lands scan.pdf ([2], legacy reader_unavailable) and brief.docx ([3], legacy v1 unsupported).
    //    - Performs ZERO downloads for already-ready note.txt ([4]) or erased deleted.txt ([5]).
    mail.downloads.clear();
    sync::run_sync_with_hooks(
        root,
        &mut mail,
        base,
        &zone,
        SyncOptions::default(),
        None,
        None,
    )
    .unwrap();
    assert_eq!(
        mail.downloads,
        vec![("gm:1".to_owned(), vec![2]), ("gm:1".to_owned(), vec![3])]
    );

    let upgraded_turn = read_turn();
    let upgraded_atts = upgraded_turn["attachments"].as_array().unwrap();
    let derive =
        |v: &Value| segment_items::derive_attachment_state(root, &rec.day, &rec.segment, v, None);
    assert_eq!(derive(&upgraded_atts[0])["state"], "pending");
    assert_eq!(derive(&upgraded_atts[1])["state"], "pending");
    assert_eq!(derive(&upgraded_atts[2])["state"], "ready");
    assert_eq!(derive(&upgraded_atts[2])["kind"], "notes");
    let deleted_derived = derive(&upgraded_atts[3]);
    assert_eq!(deleted_derived["state"], "removed");
    assert!(deleted_derived.get("item_ref").is_none());
    assert!(segment_items::find_raw_attachment(&segment, &pdf_id).is_some());
    assert!(segment_items::find_raw_attachment(&segment, &docx_id).is_some());
    assert!(!segment.join("items").join(&deleted_id).exists());
}

// ---------------------------------------------------------------------------
// General IMAP (Slices 1-3): multi-folder scan, cross-folder pairing, spoof
// guards, UIDVALIDITY reset, sparse UIDs, Yahoo/OBJECTID, and auth ladder
// ---------------------------------------------------------------------------

struct ScriptedReplay {
    input: io::Cursor<Vec<u8>>,
    output: Vec<u8>,
}

impl ScriptedReplay {
    fn new(replies: &str) -> Self {
        Self {
            input: io::Cursor::new(replies.as_bytes().to_vec()),
            output: Vec::new(),
        }
    }
}

impl Read for ScriptedReplay {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.input.read(buf)
    }
}

impl Write for ScriptedReplay {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.output.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn test_imap_cfg(username: &str, password: &str) -> store::ImapConnectionConfig {
    store::ImapConnectionConfig {
        provider: store::PROVIDER_IMAP.to_owned(),
        account: "maya@example.org".to_owned(),
        account_subject: None,
        username: username.to_owned(),
        password: password.to_owned(),
        auth_mode: store::AuthMode::Password,
        oauth_access_token: None,
        oauth_provider_id: None,
        oauth_issuer: None,
        host: "imap.example.org".to_owned(),
        port: 993,
        tls_mode: store::TlsMode::ImplicitTls,
        ca_cert_pem: None,
        cert_sha256: None,
        sent_folder_override: None,
        extra_owner_aliases: vec!["maya@work.org".to_owned()],
    }
}

#[test]
fn general_imap_auth_ladder_supports_plain_login_literal_id_and_oauth_detection() {
    // 1. 2-step AUTHENTICATE PLAIN with hyphenated password, quotes, UTF-8, and non-email username + ID.
    let plain_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 AUTH=PLAIN ID] dovecot\r\n",
        "+ \r\n",
        "s1 OK [CAPABILITY IMAP4rev1 ID] Logged in\r\n",
        "* CAPABILITY IMAP4rev1 ID\r\n",
        "s2 OK cap\r\n",
        "* ID (\"name\" \"Dovecot\")\r\n",
        "s3 OK ID completed\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s4 OK list\r\n",
        "* 0 EXISTS\r\n* OK [UIDVALIDITY 1] ok\r\ns5 OK [READ-ONLY] examined\r\n",
    );
    let cfg = test_imap_cfg("jdoe", "ab-cd \"café\"");
    let client = ImapClient::from_stream_with_config(ScriptedReplay::new(plain_replies), cfg)
        .expect("AUTHENTICATE PLAIN succeeds");
    assert_eq!(client.wire_audit().commands, 5);

    // 2. AUTHENTICATE LOGIN fallback when AUTH=PLAIN is absent.
    let login_sasl_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 AUTH=LOGIN] legacy\r\n",
        "+ VXNlcm5hbWU6\r\n",
        "+ UGFzc3dvcmQ6\r\n",
        "s1 OK Logged in\r\n",
        "* CAPABILITY IMAP4rev1\r\n",
        "s2 OK cap\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s3 OK list\r\n",
        "* 0 EXISTS\r\n* OK [UIDVALIDITY 1] ok\r\ns4 OK [READ-ONLY] examined\r\n",
    );
    let cfg = test_imap_cfg("jdoe", "pass-with-hyphens");
    ImapClient::from_stream_with_config(ScriptedReplay::new(login_sasl_replies), cfg)
        .expect("AUTHENTICATE LOGIN succeeds");

    // 3. Synchronizing literal LOGIN fallback for non-ASCII passwords without SASL.
    let literal_login_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1] old\r\n",
        "+ ready for user\r\n",
        "+ ready for pass\r\n",
        "s1 OK Logged in\r\n",
        "* CAPABILITY IMAP4rev1\r\n",
        "s2 OK cap\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s3 OK list\r\n",
        "* 0 EXISTS\r\n* OK [UIDVALIDITY 1] ok\r\ns4 OK [READ-ONLY] examined\r\n",
    );
    let cfg = test_imap_cfg("jdoe", "café-pass");
    ImapClient::from_stream_with_config(ScriptedReplay::new(literal_login_replies), cfg)
        .expect("literal LOGIN succeeds");

    // 4. LOGINDISABLED + AUTH=XOAUTH2 -> typed OAuthRequired without sending password.
    let oauth_replies = "* OK [CAPABILITY IMAP4rev1 LOGINDISABLED AUTH=XOAUTH2] outlook\r\n";
    let cfg = test_imap_cfg("maya@outlook.com", "secret");
    let err = ImapClient::from_stream_with_config(ScriptedReplay::new(oauth_replies), cfg)
        .err()
        .expect("must return OAuthRequired");
    assert!(matches!(err, EmailError::OAuthRequired), "got {err:?}");
}

#[test]
fn sparse_uid_discovery_uses_esearch_or_dense_seq_fetch_and_handles_yahoo_uidonly_partial() {
    // 1. ESEARCH discovers 2 sparse UIDs out of UIDNEXT=50000 in 1 command.
    let esearch_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 ESEARCH] fastmail\r\n",
        "s1 OK login\r\n",
        "* CAPABILITY IMAP4rev1 ESEARCH\r\n",
        "s2 OK cap\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s3 OK list\r\n",
        "* 2 EXISTS\r\n* OK [UIDVALIDITY 10] ok\r\n* OK [UIDNEXT 50000] ok\r\ns4 OK [READ-ONLY] done\r\n",
        "* ESEARCH (TAG \"s5\") UID ALL 12,49999\r\n",
        "s5 OK search\r\n",
    );
    let mut c = ImapClient::from_stream_with_config(
        ScriptedReplay::new(esearch_replies),
        test_imap_cfg("maya@example.org", "secret"),
    )
    .unwrap();
    let mb = c.list_mailboxes().unwrap().remove(0);
    let uids = c.discover_uids(&mb, 1).unwrap();
    assert_eq!(uids, vec![12, 49999]);

    // 2. Dense FETCH 1:EXISTS (UID) when ESEARCH absent AND UIDNEXT == 0.
    let dense_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1] minimal\r\n",
        "s1 OK login\r\n",
        "* CAPABILITY IMAP4rev1\r\n",
        "s2 OK cap\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s3 OK list\r\n",
        "* 3 EXISTS\r\n* OK [UIDVALIDITY 11] ok\r\ns4 OK [READ-ONLY] done\r\n",
        "* 1 FETCH (UID 5)\r\n* 2 FETCH (UID 100)\r\n* 3 FETCH (UID 9000)\r\n",
        "s5 OK fetch\r\n",
    );
    let mut c = ImapClient::from_stream_with_config(
        ScriptedReplay::new(dense_replies),
        test_imap_cfg("maya@example.org", "secret"),
    )
    .unwrap();
    let mb = c.list_mailboxes().unwrap().remove(0);
    assert_eq!(mb.uid_next, 0);
    assert_eq!(c.discover_uids(&mb, 50).unwrap(), vec![100, 9000]);

    // 3. Yahoo UIDONLY + PARTIAL + descending UID FETCH + single-part 1.MIME skip.
    let yahoo_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 UIDONLY PARTIAL ENABLE] yahoo\r\n",
        "s1 OK login\r\n",
        "* CAPABILITY IMAP4rev1 UIDONLY PARTIAL ENABLE\r\n",
        "s2 OK cap\r\n",
        "* ENABLED UIDONLY\r\ns3 OK enable\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s4 OK list\r\n",
        "* 2 EXISTS\r\n* OK [UIDVALIDITY 20] ok\r\ns5 OK [READ-ONLY] done\r\n",
        "* 50 UIDFETCH (UID 50)\r\n* 10 UIDFETCH (UID 10)\r\n",
        "s6 OK fetch\r\n",
        "* 50 UIDFETCH (UID 50 INTERNALDATE \"18-Nov-2026 10:00:00 +0000\" RFC822.SIZE 100 FLAGS (\\Seen) BODYSTRUCTURE (\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" 20 1) BODY[HEADER.FIELDS (MESSAGE-ID IN-REPLY-TO REFERENCES SUBJECT FROM TO CC DATE LIST-ID AUTO-SUBMITTED SENDER RETURN-PATH PRECEDENCE AUTHENTICATION-RESULTS ARC-AUTHENTICATION-RESULTS X-MICROSOFT-ORIGINAL-MESSAGE-ID X-GOOGLE-ORIGINAL-MESSAGE-ID X-PM-INTERNAL-ID)] {64}\r\nMessage-ID: <m50@y.test>\r\nFrom: maya@example.org\r\nSubject: Hi\r\n\r\n)\r\n",
        "* 10 UIDFETCH (UID 10 INTERNALDATE \"17-Nov-2026 10:00:00 +0000\" RFC822.SIZE 100 FLAGS (\\Seen) BODYSTRUCTURE (\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" 20 1) BODY[HEADER.FIELDS (MESSAGE-ID IN-REPLY-TO REFERENCES SUBJECT FROM TO CC DATE LIST-ID AUTO-SUBMITTED SENDER RETURN-PATH PRECEDENCE AUTHENTICATION-RESULTS ARC-AUTHENTICATION-RESULTS X-MICROSOFT-ORIGINAL-MESSAGE-ID X-GOOGLE-ORIGINAL-MESSAGE-ID X-PM-INTERNAL-ID)] {64}\r\nMessage-ID: <m10@y.test>\r\nFrom: maya@example.org\r\nSubject: Yo\r\n\r\n)\r\n",
        "s7 OK fetch\r\n",
        "* 10 UIDFETCH (UID 10 BODY[1] \"Hello from Yahoo\")\r\n",
        "s8 OK body\r\n",
    );
    let mut c = ImapClient::from_stream_with_config(
        ScriptedReplay::new(yahoo_replies),
        test_imap_cfg("maya@example.org", "secret"),
    )
    .unwrap();
    let mb = c.list_mailboxes().unwrap().remove(0);
    let uids = c.discover_uids(&mb, 1).unwrap();
    assert_eq!(
        uids,
        vec![10, 50],
        "descending PARTIAL UIDs normalized ascending"
    );
    let headers = c.scan_uids(&mb, &uids).unwrap();
    assert_eq!(headers.len(), 2);
    assert_eq!(headers[0].location.uid, 10);
    assert_eq!(headers[1].location.uid, 50);
    // Single-part fetch_texts on non-Gmail must NOT request 1.MIME.
    let texts = c.fetch_texts(&[(&headers[0], &headers[0].tree)]).unwrap();
    assert_eq!(texts, vec![Some("Hello from Yahoo".to_owned())]);
}

#[test]
fn rfc8474_objectid_items_populate_immutable_oid_keys() {
    let replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 OBJECTID] stalwart\r\n",
        "s1 OK login\r\n",
        "* CAPABILITY IMAP4rev1 OBJECTID\r\n",
        "s2 OK cap\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s3 OK list\r\n",
        "* 1 EXISTS\r\n* OK [UIDVALIDITY 30] ok\r\ns4 OK [READ-ONLY] done\r\n",
        "* 1 FETCH (UID 1 EMAILID (M-abc123) THREADID (T-xyz789) INTERNALDATE \"18-Nov-2026 10:00:00 +0000\" RFC822.SIZE 100 FLAGS (\\Seen) BODYSTRUCTURE (\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" 20 1) BODY[HEADER.FIELDS (MESSAGE-ID IN-REPLY-TO REFERENCES SUBJECT FROM TO CC DATE LIST-ID AUTO-SUBMITTED SENDER RETURN-PATH PRECEDENCE AUTHENTICATION-RESULTS ARC-AUTHENTICATION-RESULTS X-MICROSOFT-ORIGINAL-MESSAGE-ID X-GOOGLE-ORIGINAL-MESSAGE-ID X-PM-INTERNAL-ID)] {66}\r\nMessage-ID: <oid1@ex.test>\r\nFrom: maya@example.org\r\nSubject: Hi\r\n\r\n)\r\n",
        "s5 OK fetch\r\n",
    );
    let mut c = ImapClient::from_stream_with_config(
        ScriptedReplay::new(replies),
        test_imap_cfg("maya@example.org", "secret"),
    )
    .unwrap();
    let mb = c.list_mailboxes().unwrap().remove(0);
    let hdrs = c.scan_uids(&mb, &[1]).unwrap();
    assert_eq!(hdrs.len(), 1);
    assert_eq!(hdrs[0].email_id.as_deref(), Some("M-abc123"));
    assert_eq!(hdrs[0].thread_id.as_deref(), Some("T-xyz789"));
    assert_eq!(hdrs[0].key, "oid:M-abc123");
}

const OBJECTID_PLUS_HEADER_ITEM: &str = "BODY[HEADER.FIELDS (MESSAGE-ID IN-REPLY-TO REFERENCES SUBJECT FROM TO CC DATE LIST-ID AUTO-SUBMITTED SENDER RETURN-PATH PRECEDENCE AUTHENTICATION-RESULTS ARC-AUTHENTICATION-RESULTS X-MICROSOFT-ORIGINAL-MESSAGE-ID X-GOOGLE-ORIGINAL-MESSAGE-ID X-PM-INTERNAL-ID)]";

fn objectid_plus_fetch(seq: u32, uid: u32, objectid: &str, msgid: &str, subject: &str) -> String {
    let headers =
        format!("Message-ID: <{msgid}>\r\nFrom: maya@example.org\r\nSubject: {subject}\r\n\r\n");
    format!(
        "* {seq} FETCH (UID {uid} FLAGS (\\Seen) INTERNALDATE \"18-Nov-2026 10:0{uid}:00 +0000\" RFC822.SIZE 100 {objectid} BODYSTRUCTURE (\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" 20 1) {OBJECTID_PLUS_HEADER_ITEM} {{{}}}\r\n{headers})\r\n",
        headers.len()
    )
}

const OBJECTID_PLUS_SESSION: &str = concat!(
    "* OK [CAPABILITY IMAP4rev1 OBJECTID+] stalwart\r\n",
    "s1 OK login\r\n",
    "* CAPABILITY IMAP4rev1 OBJECTID+\r\n",
    "s2 OK cap\r\n",
    "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
    "s3 OK list\r\n",
    "* 3 EXISTS\r\n* OK [UIDVALIDITY 30] ok\r\ns4 OK [READ-ONLY] done\r\n",
);

#[test]
fn objectid_plus_compound_ids_give_each_message_its_own_key_past_an_untagged_enabled() {
    let mut replies = OBJECTID_PLUS_SESSION.to_owned();
    replies.push_str("* ENABLED OBJECTID+\r\n");
    replies.push_str(&objectid_plus_fetch(
        1,
        1,
        "OBJECTID (EMAILID Ma1 THREADID Ta)",
        "one@ex.test",
        "First",
    ));
    replies.push_str(&objectid_plus_fetch(
        2,
        2,
        "OBJECTID (THREADID Ta EMAILID Mb2 MAILBOXID Fx)",
        "two@ex.test",
        "Second",
    ));
    replies.push_str(&objectid_plus_fetch(
        3,
        3,
        "OBJECTID (EMAILID Mc3)",
        "three@ex.test",
        "Third",
    ));
    replies.push_str("s5 OK fetch\r\n");
    let mut c = ImapClient::from_stream_with_config(
        ScriptedReplay::new(&replies),
        test_imap_cfg("maya@example.org", "secret"),
    )
    .unwrap();
    let mb = c.list_mailboxes().unwrap().remove(0);
    let hdrs = c.scan_uids(&mb, &[1, 2, 3]).unwrap();
    let got: Vec<_> = hdrs
        .iter()
        .map(|h| {
            (
                h.key.as_str(),
                h.thread_id.as_deref(),
                h.message_id.as_deref(),
                h.subject.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("oid:Ma1", Some("Ta"), Some("one@ex.test"), Some("First")),
            ("oid:Mb2", Some("Ta"), Some("two@ex.test"), Some("Second")),
            ("oid:Mc3", None, Some("three@ex.test"), Some("Third")),
        ]
    );
}

#[test]
fn objectid_plus_liveness_reads_the_compound_email_id() {
    let mut replies = OBJECTID_PLUS_SESSION.to_owned();
    replies.push_str("* ENABLED OBJECTID+\r\n");
    replies.push_str("* 1 FETCH (UID 1 FLAGS (\\Seen) OBJECTID (EMAILID Ma1 THREADID Ta))\r\n");
    replies.push_str("s5 OK fetch\r\n");
    let mut c = ImapClient::from_stream_with_config(
        ScriptedReplay::new(&replies),
        test_imap_cfg("maya@example.org", "secret"),
    )
    .unwrap();
    let mb = c.list_mailboxes().unwrap().remove(0);
    let tracked = crate::imap::TrackedMessage {
        key: "oid:Ma1".to_owned(),
        locations: vec![crate::model::Location {
            mailbox: "Sent".to_owned(),
            uid_validity: 30,
            uid: 1,
        }],
        gm_msgid: None,
        email_id: Some("Ma1".to_owned()),
        message_id: Some("one@ex.test".to_owned()),
    };
    // A different id at the same UID proves neither that the message is
    // there nor that it is gone.
    let other = crate::imap::TrackedMessage {
        key: "oid:Mz9".to_owned(),
        email_id: Some("Mz9".to_owned()),
        message_id: None,
        ..tracked.clone()
    };
    let statuses = c
        .verify_live_messages(std::slice::from_ref(&mb), &[tracked, other], false)
        .unwrap();
    assert_eq!(
        statuses.get("oid:Ma1"),
        Some(&crate::imap::RemoteMessageStatus::Live)
    );
    assert_eq!(
        statuses.get("oid:Mz9"),
        Some(&crate::imap::RemoteMessageStatus::Unknown)
    );
}

#[test]
fn a_cache_merged_under_the_objectid_key_name_rescans_under_real_ids() {
    use crate::cache::HeaderCache;
    use crate::folders::FolderRole;
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Header, Location, Part};

    struct OneFolder {
        headers: Vec<Header>,
        scan_calls: usize,
    }
    impl OneFolder {
        fn mailbox(&self) -> MailboxInfo {
            MailboxInfo {
                name: "Sent".to_owned(),
                uid_validity: 30,
                uid_next: 4,
                exists: 3,
                role: FolderRole::Sent,
                is_gmail_all_mail: false,
            }
        }
    }
    impl ImapSource for OneFolder {
        fn list_mailboxes(&mut self) -> crate::error::Result<Vec<MailboxInfo>> {
            Ok(vec![self.mailbox()])
        }
        fn examine_mailbox(
            &mut self,
            _name: &str,
            _role: FolderRole,
        ) -> crate::error::Result<MailboxInfo> {
            Ok(self.mailbox())
        }
        fn scan_page(
            &mut self,
            _mb: &MailboxInfo,
            lo: u32,
            hi: u32,
        ) -> crate::error::Result<Vec<Header>> {
            self.scan_calls += 1;
            Ok(self
                .headers
                .iter()
                .filter(|h| (lo..=hi).contains(&h.location.uid))
                .cloned()
                .collect())
        }
        fn fetch_texts(
            &mut self,
            reqs: &[(&Header, &Part)],
        ) -> crate::error::Result<Vec<Option<String>>> {
            Ok(vec![None; reqs.len()])
        }
        fn wire_audit(&self) -> WireAudit {
            WireAudit::default()
        }
        fn logout(&mut self) -> crate::error::Result<()> {
            Ok(())
        }
    }

    let header = |uid: u32, email_id: &str| {
        let mut h = Header {
            location: Location {
                mailbox: "Sent".to_owned(),
                uid_validity: 30,
                uid,
            },
            mailbox_role: FolderRole::Sent,
            email_id: Some(email_id.to_owned()),
            message_id: Some(format!("m{uid}@ex.test")),
            subject: Some(format!("Note {uid}")),
            size: 100,
            attachment_names_checked: true,
            ..Header::default()
        };
        h.key = h.compute_stable_key();
        h
    };
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let base = Timestamp::from_second(1_795_000_000).unwrap();
    let mut source = OneFolder {
        headers: vec![header(1, "Ma1"), header(2, "Mb2"), header(3, "Mc3")],
        scan_calls: 0,
    };
    sync::connect_and_verify_config(
        root,
        &test_imap_cfg("maya@example.org", "secret"),
        &mut source,
        base,
    )
    .unwrap();
    sync::run_header_scan(root, &mut source, base, &TimeZone::UTC, false).unwrap();

    // What an earlier version left: every message merged under the key name.
    let mut merged = header(1, "EMAILID");
    assert_eq!(merged.key, "oid:EMAILID");
    merged.alternate_locations = vec![header(2, "x").location, header(3, "x").location];
    {
        let mut cache = HeaderCache::open(&store::header_cache_path(root)).unwrap();
        cache.clear_all().unwrap();
        cache.put_page("Sent", 30, 3, 3, true, &[merged]).unwrap();
    }

    sync::run_header_scan(root, &mut source, base, &TimeZone::UTC, false).unwrap();
    let keys = |root: &std::path::Path| -> BTreeSet<String> {
        HeaderCache::open(&store::header_cache_path(root))
            .unwrap()
            .all()
            .unwrap()
            .into_iter()
            .map(|h| h.key)
            .collect()
    };
    let healed = BTreeSet::from(["oid:Ma1".into(), "oid:Mb2".into(), "oid:Mc3".into()]);
    assert_eq!(keys(root), healed);

    // A healthy cache is never started over.
    let calls = source.scan_calls;
    sync::run_header_scan(root, &mut source, base, &TimeZone::UTC, false).unwrap();
    assert_eq!(source.scan_calls, calls);
    assert_eq!(keys(root), healed);
}

#[test]
fn multi_folder_general_imap_skips_drafts_pairs_cross_folder_collapses_dupes_and_survives_uidvalidity_move()
 {
    use crate::folders::{
        FolderRole, Namespaces, RawListedFolder, classify_folders, plan_scan_folders,
    };
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Addr, Header, Location, Part};
    use std::collections::HashMap;

    struct MultiFolderMock {
        mailboxes: Vec<RawListedFolder>,
        uid_validities: HashMap<String, u32>,
        headers_by_mb: HashMap<String, Vec<Header>>,
        bodies_by_key: HashMap<String, String>,
        examined: Vec<String>,
    }

    impl ImapSource for MultiFolderMock {
        fn list_mailboxes(&mut self) -> crate::error::Result<Vec<MailboxInfo>> {
            let classified = classify_folders(
                self.mailboxes.clone(),
                &Namespaces::default(),
                false,
                Some("imap.example.org"),
                None,
            );
            let plan = plan_scan_folders(&classified, false)?;
            let mut out = Vec::new();
            for folder in plan {
                out.push(self.examine_mailbox(&folder.wire_name, folder.role)?);
            }
            Ok(out)
        }

        fn examine_mailbox(
            &mut self,
            name: &str,
            role: FolderRole,
        ) -> crate::error::Result<MailboxInfo> {
            self.examined.push(name.to_owned());
            let uv = *self.uid_validities.get(name).unwrap_or(&1);
            let rows = self.headers_by_mb.get(name).cloned().unwrap_or_default();
            let max_uid = rows.iter().map(|h| h.location.uid).max().unwrap_or(0);
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: uv,
                uid_next: max_uid + 1,
                exists: rows.len() as u32,
                role,
                is_gmail_all_mail: false,
            })
        }

        fn scan_page(
            &mut self,
            mb: &MailboxInfo,
            lo_uid: u32,
            hi_uid: u32,
        ) -> crate::error::Result<Vec<Header>> {
            Ok(self
                .headers_by_mb
                .get(&mb.name)
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|h| h.location.uid >= lo_uid && h.location.uid <= hi_uid)
                .collect())
        }

        fn fetch_texts(
            &mut self,
            requests: &[(&Header, &Part)],
        ) -> crate::error::Result<Vec<Option<String>>> {
            Ok(requests
                .iter()
                .map(|(h, _)| self.bodies_by_key.get(&h.key).cloned())
                .collect())
        }

        fn wire_audit(&self) -> WireAudit {
            WireAudit::default()
        }

        fn logout(&mut self) -> crate::error::Result<()> {
            Ok(())
        }
    }

    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    let base = Timestamp::from_second(1_795_000_000).unwrap();
    let zone = TimeZone::UTC;

    let make_hdr = |mb: &str,
                    uv: u32,
                    uid: u32,
                    role: FolderRole,
                    msgid: &str,
                    from: &str,
                    to: &str,
                    subject: &str,
                    in_reply_to: Option<&str>,
                    offset_s: i64| {
        let mut h = Header {
            location: Location {
                mailbox: mb.to_owned(),
                uid_validity: uv,
                uid,
            },
            mailbox_role: role,
            message_id: Some(msgid.to_owned()),
            in_reply_to: in_reply_to.into_iter().map(str::to_owned).collect(),
            subject: Some(subject.to_owned()),
            from: vec![Addr {
                name: None,
                address: Some(from.to_owned()),
            }],
            to: vec![Addr {
                name: None,
                address: Some(to.to_owned()),
            }],
            date_ms: Some((base.as_second() + offset_s) * 1000),
            internal_date_ms: Some((base.as_second() + offset_s) * 1000),
            flags: vec!["\\Seen".to_owned()],
            labels: if role == FolderRole::Sent {
                vec!["\\Sent".to_owned()]
            } else {
                Vec::new()
            },
            tree: Part {
                path: vec![1],
                mime: "text/plain".to_owned(),
                size: 64,
                charset: Some("utf-8".to_owned()),
                encoding: Some("7bit".to_owned()),
                ..Default::default()
            },
            size: 128,
            attachment_names_checked: true,
            ..Default::default()
        };
        h.key = h.compute_stable_key();
        h
    };

    // Parent exists in BOTH INBOX and Archive (duplicate folder copy -> must collapse, not fail!).
    let parent_inbox = make_hdr(
        "INBOX",
        100,
        10,
        FolderRole::Inbox,
        "parent1@ex.test",
        "sam@ex.test",
        "maya@example.org",
        "Trail plan",
        None,
        -3600,
    );
    let parent_archive = make_hdr(
        "Archive",
        200,
        5,
        FolderRole::Archive,
        "parent1@ex.test",
        "sam@ex.test",
        "maya@example.org",
        "Trail plan",
        None,
        -3600,
    );
    // Reply in Sent -> pairs across folders with parent1@ex.test.
    let reply_sent = make_hdr(
        "Sent",
        300,
        1,
        FolderRole::Sent,
        "reply1@ex.test",
        "maya@example.org",
        "sam@ex.test",
        "Re: Trail plan",
        Some("parent1@ex.test"),
        -1800,
    );
    // Unexpunged \Deleted message in Sent -> must be excluded.
    let mut deleted_sent = make_hdr(
        "Sent",
        300,
        2,
        FolderRole::Sent,
        "del1@ex.test",
        "maya@example.org",
        "sam@ex.test",
        "Deleted note",
        None,
        -1700,
    );
    deleted_sent.flags.push("\\Deleted".to_owned());

    // Archived sent mail with + subaddress -> recovered via alias_sent.
    let archived_subaddr = make_hdr(
        "Archive",
        200,
        6,
        FolderRole::Archive,
        "sub1@ex.test",
        "maya+trips@example.org",
        "sam@ex.test",
        "Gear list",
        None,
        -1200,
    );
    // Spoofed mail in INBOX with dmarc=fail -> MUST NOT be recovered via alias_sent.
    let mut spoofed = make_hdr(
        "INBOX",
        100,
        11,
        FolderRole::Inbox,
        "spoof1@ex.test",
        "maya@example.org",
        "maya@example.org",
        "Fake bank alert",
        None,
        -900,
    );
    spoofed.auth_spoof_fail = true;
    // Delegated send in INBOX with third-party Sender -> MUST NOT be recovered via alias_sent.
    let mut delegated = make_hdr(
        "INBOX",
        100,
        12,
        FolderRole::Inbox,
        "deleg1@ex.test",
        "maya@example.org",
        "sam@ex.test",
        "Admin notice",
        None,
        -800,
    );
    delegated.sender = Some(Addr {
        name: None,
        address: Some("assistant@other.org".to_owned()),
    });
    // Bounce in INBOX with null Return-Path -> MUST NOT be recovered via alias_sent.
    let mut bounce = make_hdr(
        "INBOX",
        100,
        13,
        FolderRole::Inbox,
        "bounce1@ex.test",
        "maya@example.org",
        "sam@ex.test",
        "Undelivered",
        None,
        -700,
    );
    bounce.return_path = Some(String::new());

    let mut bodies = HashMap::new();
    bodies.insert(parent_inbox.key.clone(), "Meet at 7am?".to_owned());
    bodies.insert(reply_sent.key.clone(), "Yes, 7am works!".to_owned());
    bodies.insert(
        archived_subaddr.key.clone(),
        "Bringing poles and stove.".to_owned(),
    );

    let raw_mb = |name: &str, attrs: &[&str]| RawListedFolder {
        wire_name: name.to_owned(),
        delimiter: Some('/'),
        attrs: attrs.iter().map(|s| (*s).to_owned()).collect(),
        status: Default::default(),
    };

    let mut mock = MultiFolderMock {
        mailboxes: vec![
            raw_mb("Sent", &["\\Sent"]),
            raw_mb("INBOX", &[]),
            raw_mb("Archive", &["\\Archive"]),
            raw_mb("Drafts", &["\\Drafts"]),
            raw_mb("Trash", &["\\Trash"]),
            raw_mb("Junk", &["\\Junk"]),
            raw_mb("All Mail", &["\\All"]),
        ],
        uid_validities: HashMap::from([
            ("Sent".into(), 300),
            ("INBOX".into(), 100),
            ("Archive".into(), 200),
        ]),
        headers_by_mb: HashMap::from([
            ("Sent".into(), vec![reply_sent.clone(), deleted_sent]),
            (
                "INBOX".into(),
                vec![parent_inbox.clone(), spoofed, delegated, bounce],
            ),
            (
                "Archive".into(),
                vec![parent_archive, archived_subaddr.clone()],
            ),
        ]),
        bodies_by_key: bodies,
        examined: Vec::new(),
    };

    let cfg = test_imap_cfg("maya@example.org", "secret");
    sync::connect_and_verify_config(root, &cfg, &mut mock, base).unwrap();
    mock.examined.clear();

    let scan = sync::run_header_scan(root, &mut mock, base, &zone, false).unwrap();
    // Drafts, Trash, Junk, and non-Gmail All Mail must NEVER be examined.
    assert!(
        !mock.examined.iter().any(|m| m == "Drafts"),
        "Drafts must be skipped"
    );
    assert!(!mock.examined.iter().any(|m| m == "Trash"));
    assert!(!mock.examined.iter().any(|m| m == "Junk"));
    assert!(!mock.examined.iter().any(|m| m == "All Mail"));
    assert!(scan.complete);
    assert!(scan.folder_cap_warning.is_none());

    // Only reply_sent + archived_subaddr are selected (spoofed, delegated, bounce, deleted excluded!).
    let decisions = store::read_decisions(root).unwrap();
    let find_dec = |key: &str| decisions.iter().find(|d| d.key == key);
    let reply_dec = find_dec(&reply_sent.key).expect("reply decision");
    assert_eq!(reply_dec.outcome, "selected");
    assert_eq!(
        reply_dec.parent.parent_key.as_deref(),
        Some(parent_inbox.key.as_str())
    );
    let sub_dec = find_dec(&archived_subaddr.key).expect("archived subaddress decision");
    assert_eq!(sub_dec.outcome, "selected");
    assert_eq!(sub_dec.message_type, Some(MessageType::NewMessages));
    assert_eq!(
        decisions.len(),
        2,
        "spoofed/delegated/bounce/deleted must not be selected: {decisions:?}"
    );

    sync::save_choice(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        base,
        &zone,
    )
    .unwrap();
    let sync1 = sync::run_sync(root, &mut mock, base, &zone, SyncOptions::default()).unwrap();
    assert_eq!(sync1.landed_messages, 2);

    // Simulate INBOX UIDVALIDITY reset + parent moved out of INBOX into Archive with new UID.
    mock.uid_validities.insert("INBOX".into(), 101);
    mock.headers_by_mb.insert("INBOX".into(), Vec::new());
    let moved_parent = make_hdr(
        "Archive",
        200,
        99,
        FolderRole::Archive,
        "parent1@ex.test",
        "sam@ex.test",
        "maya@example.org",
        "Trail plan",
        None,
        -3600,
    );
    mock.headers_by_mb.insert(
        "Archive".into(),
        vec![moved_parent, archived_subaddr.clone()],
    );

    let sync2 = sync::run_sync(root, &mut mock, base, &zone, SyncOptions::default()).unwrap();
    assert_eq!(
        sync2.landed_messages, 0,
        "UIDVALIDITY reset and folder move must not duplicate landed exchanges"
    );
    assert_eq!(store::read_landed(root).unwrap().len(), 2);
}

#[test]
fn general_imap_accepts_icloud_read_write_examine_status_while_staying_read_only() {
    let icloud_replies = concat!(
        "* OK [CAPABILITY XAPPLEPUSHSERVICE IMAP4 IMAP4rev1 SASL-IR AUTH=PLAIN] iscream\r\n",
        "+ \r\n",
        "s1 OK login\r\n",
        "* CAPABILITY XAPPLEPUSHSERVICE IMAP4 IMAP4rev1 NAMESPACE UIDPLUS UNSELECT ESEARCH ID LIST-STATUS\r\n",
        "s2 OK cap\r\n",
        "* ID NIL\r\n",
        "s3 OK id\r\n",
        "* NAMESPACE ((\"\" \"/\")) NIL NIL\r\n",
        "s4 OK ns\r\n",
        "* LIST (\\Noinferiors) \"/\" \"INBOX\"\r\n",
        "s5 OK list\r\n",
        "* 1 EXISTS\r\n",
        "* 0 RECENT\r\n",
        "* OK [UNSEEN 1]\r\n",
        "* OK [UIDVALIDITY 1]\r\n",
        "* OK [UIDNEXT 2]\r\n",
        "s6 OK [READ-WRITE] EXAMINE completed\r\n",
    );
    let mut c = ImapClient::from_stream_with_config(
        ScriptedReplay::new(icloud_replies),
        test_imap_cfg("maya@icloud.com", "abcd-efgh-ijkl-mnop"),
    )
    .unwrap();
    let mailboxes = c.list_mailboxes().unwrap();
    assert_eq!(mailboxes.len(), 1);
    assert_eq!(mailboxes[0].name, "INBOX");
    assert_eq!(mailboxes[0].uid_validity, 1);
    assert_eq!(mailboxes[0].exists, 1);
    let audit = c.wire_audit();
    assert_eq!(audit.verbs.get("EXAMINE").copied().unwrap_or(0), 1);
    assert_eq!(audit.verbs.get("SELECT").copied().unwrap_or(0), 0);
    assert_eq!(audit.verbs.get("STORE").copied().unwrap_or(0), 0);
}

fn simple_mock_msg(uid: u32, gm_msgid: &str, labels: &[&str], flags: &[&str]) -> MockMessage {
    let body = format!("Body for {gm_msgid}\r\n");
    MockMessage {
        uid,
        gm_msgid: gm_msgid.to_owned(),
        gm_thrid: format!("t-{gm_msgid}"),
        labels: labels.iter().map(|s| (*s).to_owned()).collect(),
        flags: flags.iter().map(|s| (*s).to_owned()).collect(),
        internal_date: "20-Nov-2026 10:00:00 -0700".into(),
        bodystructure: plain_bodystructure(body.len()),
        raw_headers: format!(
            "Message-ID: <m-{gm_msgid}@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Fri, 20 Nov 2026 10:00:00 -0700\r\nSubject: Note {gm_msgid}\r\n\r\n"
        ),
        parts: vec![(
            "1".into(),
            "Content-Type: text/plain; charset=utf-8\r\n".into(),
            body,
        )],
    }
}

#[test]
fn gmail_imap_verify_live_messages_classifies_live_trash_spam_and_permanent_delete() {
    use crate::imap::{ImapClient, RemoteMessageStatus, TrackedMessage};
    use crate::model::Location;

    let all_mail = vec![
        simple_mock_msg(1, "2001", &["\\Sent"], &["\\Seen"]),
        simple_mock_msg(2, "2002", &["\\Sent", "Archive/Projects"], &["\\Seen"]),
        simple_mock_msg(3, "2003", &["\\Sent", "\\Trash"], &["\\Seen"]),
        simple_mock_msg(4, "2004", &["\\Sent"], &["\\Seen", "\\Deleted"]),
        simple_mock_msg(9, "2007", &["\\Sent"], &["\\Seen"]),
    ];
    let trash_mail = vec![simple_mock_msg(50, "2005", &["\\Trash"], &["\\Seen"])];
    let spam_mail = vec![simple_mock_msg(60, "2006", &["\\Junk"], &["\\Seen"])];

    let (stream, handle) = mock_server_with_folders(all_mail, trash_mail, spam_mail).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let mbs = client.list_mailboxes().unwrap();
    let mb = &mbs[0];

    let tracked_item = |id: &str, uid: u32, uv: u32| TrackedMessage {
        key: format!("gm:{id}"),
        locations: vec![Location {
            mailbox: mb.name.clone(),
            uid_validity: uv,
            uid,
        }],
        gm_msgid: Some(id.to_owned()),
        email_id: None,
        message_id: None,
    };
    let tracked = vec![
        tracked_item("2001", 1, mb.uid_validity),
        tracked_item("2002", 2, mb.uid_validity),
        tracked_item("2003", 3, mb.uid_validity),
        tracked_item("2004", 4, mb.uid_validity),
        tracked_item("2005", 5, mb.uid_validity),
        tracked_item("2006", 6, mb.uid_validity),
        // Stale UIDVALIDITY forces UID SEARCH X-GM-MSGID fallback.
        tracked_item("2007", 7, mb.uid_validity + 1),
        tracked_item("2008", 8, mb.uid_validity),
    ];

    let statuses = client.verify_live_messages(&mbs, &tracked, false).unwrap();
    assert_eq!(statuses.get("gm:2001"), Some(&RemoteMessageStatus::Live));
    assert_eq!(statuses.get("gm:2002"), Some(&RemoteMessageStatus::Live));
    assert_eq!(
        statuses.get("gm:2003"),
        Some(&RemoteMessageStatus::InProviderTrash)
    );
    assert_eq!(
        statuses.get("gm:2004"),
        Some(&RemoteMessageStatus::InProviderTrash)
    );
    assert_eq!(
        statuses.get("gm:2005"),
        Some(&RemoteMessageStatus::InProviderTrash)
    );
    assert_eq!(statuses.get("gm:2006"), Some(&RemoteMessageStatus::Live));
    assert_eq!(statuses.get("gm:2007"), Some(&RemoteMessageStatus::Live));
    assert_eq!(
        statuses.get("gm:2008"),
        Some(&RemoteMessageStatus::PermanentlyDeleted)
    );

    let wire = client.wire_audit();
    assert_eq!(wire.body_section_requests, 0);
    assert!(wire.read_only_acks >= 3);
    assert!(wire.verbs.contains_key("UID SEARCH"));
    for verb in wire.verbs.keys() {
        assert!(
            matches!(
                verb.as_str(),
                "CAPABILITY"
                    | "LOGIN"
                    | "LIST"
                    | "EXAMINE"
                    | "UID FETCH"
                    | "UID SEARCH"
                    | "LOGOUT"
                    | "NOOP"
            ),
            "unexpected verb in wire audit: {verb}"
        );
    }
    client.logout().unwrap();
    let cmds = handle.join().unwrap();
    assert!(
        cmds.iter().any(|c| c.contains("UID SEARCH X-GM-MSGID")),
        "expected read-only X-GM-MSGID search on wire: {cmds:?}"
    );
}

#[test]
fn gmail_imap_verify_live_messages_fails_closed_on_hidden_folders_and_folder_cap() {
    use crate::imap::{ImapClient, RemoteMessageStatus, TrackedMessage};
    use crate::model::Location;

    let tracked_missing = |mb: &crate::imap::MailboxInfo| {
        vec![TrackedMessage {
            key: "gm:9999".into(),
            locations: vec![Location {
                mailbox: mb.name.clone(),
                uid_validity: mb.uid_validity,
                uid: 99,
            }],
            gm_msgid: Some("9999".into()),
            email_id: None,
            message_id: None,
        }]
    };

    // 1. Hidden [Gmail]/Trash fails closed to Unknown.
    let mut cfg_no_trash = mock_server_with_folders(vec![], vec![], vec![]);
    cfg_no_trash.hide_trash = true;
    let (stream, handle) = cfg_no_trash.spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let mbs = client.list_mailboxes().unwrap();
    let statuses = client
        .verify_live_messages(&mbs, &tracked_missing(&mbs[0]), false)
        .unwrap();
    assert_eq!(statuses.get("gm:9999"), Some(&RemoteMessageStatus::Unknown));
    client.logout().unwrap();
    let _ = handle.join();

    // 2. Hidden [Gmail]/Spam fails closed to Unknown.
    let mut cfg_no_spam = mock_server_with_folders(vec![], vec![], vec![]);
    cfg_no_spam.hide_spam = true;
    let (stream, handle) = cfg_no_spam.spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let mbs = client.list_mailboxes().unwrap();
    let statuses = client
        .verify_live_messages(&mbs, &tracked_missing(&mbs[0]), false)
        .unwrap();
    assert_eq!(statuses.get("gm:9999"), Some(&RemoteMessageStatus::Unknown));
    client.logout().unwrap();
    let _ = handle.join();

    // 3. Gmail All Mail folder cap active fails closed (empty map = preserve all).
    let mut cfg_capped = mock_server_with_folders(vec![], vec![], vec![]);
    cfg_capped.exists_override = Some(1000);
    let (stream, handle) = cfg_capped.spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let mbs = client.list_mailboxes().unwrap();
    let statuses = client
        .verify_live_messages(&mbs, &tracked_missing(&mbs[0]), true)
        .unwrap();
    assert!(statuses.is_empty());
    client.logout().unwrap();
    let _ = handle.join();

    // 4. Capped [Gmail]/Trash (exists == 1000): positive sighting in Trash STILL classifies
    //    as InProviderTrash, while absence stays Unknown (never PermanentlyDeleted).
    let mut cfg_capped_trash = mock_server_with_folders(
        vec![],
        vec![simple_mock_msg(55, "8888", &["\\Trash"], &["\\Seen"])],
        vec![],
    );
    cfg_capped_trash.trash_exists_override = Some(1000);
    let (stream, handle) = cfg_capped_trash.spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let mbs = client.list_mailboxes().unwrap();
    let tracked_both = vec![
        TrackedMessage {
            key: "gm:8888".into(),
            locations: vec![Location {
                mailbox: mbs[0].name.clone(),
                uid_validity: mbs[0].uid_validity,
                uid: 88,
            }],
            gm_msgid: Some("8888".into()),
            email_id: None,
            message_id: None,
        },
        TrackedMessage {
            key: "gm:9999".into(),
            locations: vec![Location {
                mailbox: mbs[0].name.clone(),
                uid_validity: mbs[0].uid_validity,
                uid: 99,
            }],
            gm_msgid: Some("9999".into()),
            email_id: None,
            message_id: None,
        },
    ];
    let statuses = client
        .verify_live_messages(&mbs, &tracked_both, false)
        .unwrap();
    assert_eq!(
        statuses.get("gm:8888"),
        Some(&RemoteMessageStatus::InProviderTrash)
    );
    assert_eq!(statuses.get("gm:9999"), Some(&RemoteMessageStatus::Unknown));
    client.logout().unwrap();
    let _ = handle.join();
}

#[test]
fn general_imap_verify_live_messages_classifies_moves_trash_junk_deleted_and_purge() {
    use crate::imap::{ImapClient, RemoteMessageStatus, TrackedMessage};
    use crate::model::Location;
    use crate::store::{ImapConnectionConfig, PROVIDER_IMAP, TlsMode};

    // Minimal multi-folder generic IMAP server (Sent, Archive, Trash, Junk).
    let (client_stream, server_stream) = duplex_streams();
    let handle = thread::spawn(move || {
        let mut reader = BufReader::new(server_stream);
        let send = |r: &mut BufReader<ChannelStream>, s: &[u8]| {
            let _ = r.get_mut().write_all(s);
            let _ = r.get_mut().flush();
        };
        send(
            &mut reader,
            b"* OK [CAPABILITY IMAP4rev1 SPECIAL-USE] Dovecot ready\r\n",
        );
        let mut selected = String::new();
        let mut line = String::new();
        loop {
            line.clear();
            let Ok(n) = reader.read_line(&mut line) else {
                break;
            };
            if n == 0 {
                break;
            }
            let trimmed = line.trim_end_matches(['\r', '\n']).to_owned();
            let Some((tag, rest)) = trimmed.split_once(' ') else {
                break;
            };
            let upper = rest.to_ascii_uppercase();
            if upper == "CAPABILITY" {
                send(&mut reader, b"* CAPABILITY IMAP4rev1 SPECIAL-USE\r\n");
                send(&mut reader, format!("{tag} OK done\r\n").as_bytes());
            } else if upper.starts_with("LOGIN ") {
                send(&mut reader, format!("{tag} OK logged in\r\n").as_bytes());
            } else if upper.starts_with("LIST ") {
                send(&mut reader, b"* LIST (\\Sent) \"/\" \"Sent\"\r\n");
                send(&mut reader, b"* LIST (\\Archive) \"/\" \"Archive\"\r\n");
                send(&mut reader, b"* LIST (\\Trash) \"/\" \"Trash\"\r\n");
                send(&mut reader, b"* LIST (\\Junk) \"/\" \"Junk\"\r\n");
                send(
                    &mut reader,
                    b"* LIST () \"/\" \"Bin\"\r\n* LIST () \"/\" \"Notes\"\r\n",
                );
                send(&mut reader, format!("{tag} OK list done\r\n").as_bytes());
            } else if upper.starts_with("EXAMINE ") {
                selected = rest["EXAMINE ".len()..].trim().trim_matches('"').to_owned();
                let (exists, uv, unext) = match selected.as_str() {
                    "Sent" => (2, 10, 5),
                    "Archive" => (1, 20, 5),
                    "Trash" => (1, 30, 5),
                    "Junk" => (1, 40, 5),
                    _ => (4, 50, 12),
                };
                send(&mut reader, format!("* {exists} EXISTS\r\n").as_bytes());
                send(
                    &mut reader,
                    format!("* OK [UIDVALIDITY {uv}] ok\r\n").as_bytes(),
                );
                send(
                    &mut reader,
                    format!("* OK [UIDNEXT {unext}] ok\r\n").as_bytes(),
                );
                send(
                    &mut reader,
                    format!("{tag} OK [READ-ONLY] examined {selected}\r\n").as_bytes(),
                );
            } else if upper.starts_with("UID FETCH ") {
                let spec = rest["UID FETCH ".len()..]
                    .split_whitespace()
                    .next()
                    .unwrap_or("");
                let uids = parse_mock_uid_spec(spec);
                if let Some((uid, mid)) = match selected.as_str() {
                    "Junk" => Some((30, "spam")),
                    "Bin" => Some((4, "bin")),
                    "Notes" => Some((3, "notes")),
                    _ => None,
                } && spec.ends_with('*')
                {
                    let raw = format!("Message-ID: <{mid}@example.org>\r\n\r\n");
                    send(&mut reader, format!("* 1 FETCH (UID {uid} BODY[HEADER.FIELDS (MESSAGE-ID)] {{{}}}\r\n{raw})\r\n", raw.len()).as_bytes());
                }
                if selected == "Sent" && uid_matches(18, &uids) {
                    send(&mut reader, b"* 18 UIDFETCH (RFC822.SIZE 42)\r\n");
                }
                if selected == "Archive" && uid_matches(12, &uids) {
                    send(&mut reader, b"* 3 FETCH (UID 12)\r\n");
                }
                if selected == "Archive" && uid_matches(13, &uids) {
                    send(&mut reader, b"* 4 FETCH (UID 71 FLAGS (\\Deleted))\r\n");
                }
                if let Some((uid, mid)) = match selected.as_str() {
                    "Trash" if uid_matches(20, &uids) => Some((20, "trashed")),
                    "Trash" if uid_matches(21, &uids) => Some((21, "unrelated")),
                    "Trash" if uid_matches(22, &uids) => Some((22, "conflict")),
                    "Archive" if uid_matches(14, &uids) => Some((14, "deleted")),
                    "Archive" if uid_matches(16, &uids) => Some((16, "partial")),
                    _ => None,
                } {
                    let raw = format!("Message-ID: <{mid}@example.org>\r\n\r\n");
                    send(&mut reader,format!("* 1 FETCH (UID {uid} FLAGS (\\Deleted) BODY[HEADER.FIELDS (MESSAGE-ID)] {{{}}}\r\n{raw})\r\n",raw.len()).as_bytes());
                }
                match selected.as_str() {
                    "Sent" => {
                        if uid_matches(1, &uids) {
                            send(&mut reader, b"* 1 FETCH (UID 1 FLAGS (\\Seen))\r\n");
                        }
                        if uid_matches(2, &uids) {
                            send(
                                &mut reader,
                                b"* 2 FETCH (UID 2 FLAGS (\\Seen \\Deleted))\r\n",
                            );
                        }
                    }
                    "Archive" if uid_matches(10, &uids) => {
                        send(&mut reader, b"* 10 UIDFETCH (FLAGS (\\Seen))\r\n");
                    }
                    _ => {}
                }
                send(&mut reader, format!("{tag} OK fetch done\r\n").as_bytes());
            } else if upper.starts_with("UID SEARCH HEADER MESSAGE-ID ") {
                let wanted = rest["UID SEARCH HEADER MESSAGE-ID ".len()..]
                    .trim()
                    .trim_matches('"');
                if selected == "Archive" && wanted == "unrecognized@example.org" {
                    send(
                        &mut reader,
                        format!("* ESEARCH BAD\r\n{tag} OK done\r\n").as_bytes(),
                    );
                    continue;
                }
                let hit = match (selected.as_str(), wanted) {
                    ("Archive", "empty@example.org") => Some("11"),
                    ("Archive", "noflags@example.org") => Some("12"),
                    ("Archive", "wrong@example.org") => Some("13"),
                    ("Archive", "partial@example.org") => Some("16 17"),
                    ("Archive", "deleted@example.org") => Some("14"),
                    ("Archive", "malformed@example.org") => Some("oops"),
                    ("Trash", "related@example.org") => Some("21"),
                    ("Trash", "conflict@example.org") => Some("22"),
                    ("Junk", "conflict@example.org") => Some("31"),
                    ("Bin", "bin@example.org") => Some("4"),
                    ("Notes", "notes@example.org") => Some("3"),
                    ("Archive", "moved@example.org") => Some("10"),
                    ("Trash", "trashed@example.org") => Some("20"),
                    ("Junk", "spam@example.org") => Some("30"),
                    _ => None,
                };
                if let Some(u) = hit {
                    send(&mut reader, format!("* SEARCH {u}\r\n").as_bytes());
                } else {
                    send(&mut reader, b"* SEARCH\r\n");
                }
                send(&mut reader, format!("{tag} OK search done\r\n").as_bytes());
            } else if upper.starts_with("LOGOUT") {
                send(&mut reader, b"* BYE\r\n");
                send(&mut reader, format!("{tag} OK bye\r\n").as_bytes());
                break;
            } else {
                send(&mut reader, format!("{tag} BAD unsupported\r\n").as_bytes());
            }
        }
    });

    let cfg = ImapConnectionConfig {
        provider: PROVIDER_IMAP.into(),
        account: "maya@example.org".into(),
        account_subject: None,
        username: "maya@example.org".into(),
        password: "secret".into(),
        auth_mode: store::AuthMode::Password,
        oauth_access_token: None,
        oauth_provider_id: None,
        oauth_issuer: None,
        host: "mail.example.org".into(),
        port: 993,
        tls_mode: TlsMode::ImplicitTls,
        ca_cert_pem: None,
        cert_sha256: None,
        sent_folder_override: None,
        extra_owner_aliases: vec![],
    };
    let mut client = ImapClient::from_stream_with_config(client_stream, cfg).unwrap();
    let mbs = client.list_mailboxes().unwrap();
    let sent_loc = |uid: u32| Location {
        mailbox: "Sent".into(),
        uid_validity: 10,
        uid,
    };
    let mut tracked = vec![
        // Still live in Sent (UID 1)
        TrackedMessage {
            key: "mid:live".into(),
            locations: vec![sent_loc(1)],
            gm_msgid: None,
            email_id: None,
            message_id: Some("live@example.org".into()),
        },
        // Still in Sent (UID 2) but marked \Deleted -> InProviderTrash
        TrackedMessage {
            key: "mid:flagged-del".into(),
            locations: vec![sent_loc(2)],
            gm_msgid: None,
            email_id: None,
            message_id: Some("flagged@example.org".into()),
        },
        // Moved from Sent to Archive -> Live (preserved!)
        TrackedMessage {
            key: "mid:moved".into(),
            locations: vec![sent_loc(3)],
            gm_msgid: None,
            email_id: None,
            message_id: Some("moved@example.org".into()),
        },
        // Moved from Sent to Trash -> InProviderTrash
        TrackedMessage {
            key: "mid:trashed".into(),
            locations: vec![sent_loc(4)],
            gm_msgid: None,
            email_id: None,
            message_id: Some("trashed@example.org".into()),
        },
        // Moved from Sent to Junk -> Live (preserved!)
        TrackedMessage {
            key: "mid:spam".into(),
            locations: vec![sent_loc(5)],
            gm_msgid: None,
            email_id: None,
            message_id: Some("spam@example.org".into()),
        },
        // Absent from Sent, Archive, Trash, and Junk -> PermanentlyDeleted
        TrackedMessage {
            key: "mid:purged".into(),
            locations: vec![sent_loc(6)],
            gm_msgid: None,
            email_id: None,
            message_id: Some("purged@example.org".into()),
        },
        // Missing message_id / email_id -> Unknown (fail closed!)
        TrackedMessage {
            key: "fp:no-id".into(),
            locations: vec![sent_loc(7)],
            gm_msgid: None,
            email_id: None,
            message_id: None,
        },
    ];

    assert!(mbs.iter().all(|m| m.name != "Notes" && m.name != "Bin"));
    use RemoteMessageStatus::{InProviderTrash, Live, Unknown};
    let checks = [
        ("empty", Unknown),
        ("prior", Unknown),
        ("noflags", Unknown),
        ("partial", Unknown),
        ("wrong", Unknown),
        ("deleted", InProviderTrash),
        ("bin", Live),
        ("notes", Live),
        ("malformed", Unknown),
        ("unrecognized", Unknown),
        ("related", Unknown),
        ("conflict", Live),
    ];
    tracked.extend(checks.iter().map(|(key, _)| TrackedMessage {
        key: key.to_string(),
        locations: vec![sent_loc(if *key == "prior" { 18 } else { 19 })],
        gm_msgid: None,
        email_id: None,
        message_id: Some(format!("{key}@example.org")),
    }));
    let statuses = client.verify_live_messages(&mbs, &tracked, false).unwrap();
    let wrong: Vec<_> = checks
        .into_iter()
        .filter(|(k, v)| statuses.get(*k) != Some(v))
        .map(|(k, v)| (k, v, statuses.get(k)))
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert_eq!(statuses.get("mid:live"), Some(&RemoteMessageStatus::Live));
    assert_eq!(
        statuses.get("mid:flagged-del"),
        Some(&RemoteMessageStatus::InProviderTrash)
    );
    assert_eq!(statuses.get("mid:moved"), Some(&RemoteMessageStatus::Live));
    assert_eq!(
        statuses.get("mid:trashed"),
        Some(&RemoteMessageStatus::InProviderTrash)
    );
    assert_eq!(statuses.get("mid:spam"), Some(&RemoteMessageStatus::Live));
    assert_eq!(
        statuses.get("mid:purged"),
        Some(&RemoteMessageStatus::PermanentlyDeleted)
    );
    assert_eq!(
        statuses.get("fp:no-id"),
        Some(&RemoteMessageStatus::Unknown)
    );
    client.logout().unwrap();
    handle.join().unwrap();
}

/// Stalwart by default leaves headers out of its search index, so a search by
/// Message-ID finds nothing, even for a message in the open folder.
#[test]
fn general_imap_search_that_misses_mail_is_not_proof_of_deletion() {
    use crate::imap::{
        ImapClient,
        RemoteMessageStatus::{InProviderTrash, Live, PermanentlyDeleted, Unknown},
        TrackedMessage,
    };
    use crate::model::Location;

    // (folder, UID, name, flags). The server holds no "purged".
    const MAIL: [(&str, u32, &str, &str); 5] = [
        ("Sent", 1, "kept", "\\Seen"),
        ("Sent", 2, "flagged", "\\Deleted"),
        ("Sent", 3, "rethreaded", "\\Seen"),
        ("Trash", 21, "trashed", "\\Seen"),
        ("Junk", 31, "junk-save", "\\Seen"),
    ];
    const NAMES: [&str; 6] = [
        "kept",
        "flagged",
        "rethreaded",
        "trashed",
        "junk-save",
        "purged",
    ];

    let run = |email_ids: bool, header_search: bool, junk_exists: usize, junk_has_id: bool| {
        let caps = if email_ids {
            "IMAP4rev1 SPECIAL-USE OBJECTID+"
        } else {
            "IMAP4rev1 SPECIAL-USE"
        };
        let (client_stream, server_stream) = duplex_streams();
        let handle = thread::spawn(move || {
            let mut reader = BufReader::new(server_stream);
            let mut searches = BTreeSet::new();
            let mut open = String::new();
            let _ = reader
                .get_mut()
                .write_all(format!("* OK [CAPABILITY {caps}] ready\r\n").as_bytes());
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 0) {
                let (tag, rest) = line.trim_end().split_once(' ').unwrap();
                let here: Vec<_> = MAIL
                    .iter()
                    .filter(|m| m.0 == open && (m.0 != "Junk" || junk_exists > 0))
                    .collect();
                let mut reply = String::new();
                if rest == "CAPABILITY" {
                    reply = format!("* CAPABILITY {caps}\r\n");
                } else if rest.starts_with("LIST ") {
                    for name in ["Sent", "Trash", "Junk"] {
                        reply += &format!("* LIST (\\{name}) \"/\" \"{name}\"\r\n");
                    }
                } else if let Some(name) = rest.strip_prefix("EXAMINE ") {
                    open = name.trim_matches('"').to_owned();
                    let exists = match open.as_str() {
                        "Junk" => junk_exists,
                        _ => MAIL.iter().filter(|m| m.0 == open).count(),
                    };
                    reply = format!(
                        "* {exists} EXISTS\r\n* OK [UIDVALIDITY 7] ok\r\n* OK [UIDNEXT 40] ok\r\n"
                    );
                } else if let Some(args) = rest.strip_prefix("UID FETCH ") {
                    let spec = args.split(' ').next().unwrap();
                    let uids = parse_mock_uid_spec(spec);
                    for (_, uid, name, flags) in here {
                        if !spec.ends_with('*') && !uid_matches(*uid, &uids) {
                            continue;
                        }
                        reply += &format!("* 1 FETCH (UID {uid} FLAGS ({flags})");
                        if args.contains("OBJECTID") {
                            reply += &format!(" OBJECTID (THREADID T1 EMAILID M{name})");
                        }
                        if args.contains("HEADER.FIELDS") {
                            let raw = if open == "Junk" && !junk_has_id {
                                "\r\n".to_owned()
                            } else {
                                format!("Message-ID: <{name}@example.org>\r\n\r\n")
                            };
                            reply += &format!(
                                " BODY[HEADER.FIELDS (MESSAGE-ID)] {{{}}}\r\n{raw}",
                                raw.len()
                            );
                        }
                        reply += ")\r\n";
                    }
                } else if let Some(args) = rest.strip_prefix("UID SEARCH ") {
                    searches.insert(args.split(' ').next().unwrap().to_owned());
                    reply = "* SEARCH".to_owned();
                    for (_, uid, name, _) in here {
                        if args == format!("EMAILID M{name}")
                            || (header_search
                                && args == format!("HEADER MESSAGE-ID \"{name}@example.org\""))
                        {
                            reply += &format!(" {uid}");
                        }
                    }
                    reply += "\r\n";
                }
                reply += &format!("{tag} OK [READ-ONLY] done\r\n");
                let _ = reader.get_mut().write_all(reply.as_bytes());
                if rest == "LOGOUT" {
                    break;
                }
                line.clear();
            }
            searches
        });
        let mut client = ImapClient::from_stream_with_config(
            client_stream,
            test_imap_cfg("maya@example.org", "secret"),
        )
        .unwrap();
        let mbs = client.list_mailboxes().unwrap();
        assert_eq!(mbs.len(), 1, "{mbs:?}");
        let tracked: Vec<TrackedMessage> = NAMES
            .iter()
            .zip(1..)
            .map(|(name, uid)| TrackedMessage {
                key: (*name).into(),
                locations: vec![Location {
                    mailbox: "Sent".into(),
                    uid_validity: 7,
                    uid,
                }],
                gm_msgid: None,
                email_id: email_ids.then(|| match *name {
                    "rethreaded" => "Mbefore".to_owned(),
                    name => format!("M{name}"),
                }),
                message_id: Some(format!("{name}@example.org")),
            })
            .collect();
        let statuses = client.verify_live_messages(&mbs, &tracked, false).unwrap();
        client.logout().unwrap();
        (NAMES.map(|n| statuses[n]), handle.join().unwrap())
    };

    // Ids answer for every message, except one whose id changed in place.
    let (statuses, searches) = run(true, false, 1, true);
    assert_eq!(
        statuses,
        [
            Live,
            InProviderTrash,
            Unknown,
            InProviderTrash,
            Live,
            PermanentlyDeleted
        ]
    );
    assert_eq!(searches, BTreeSet::from(["EMAILID".to_owned()]));
    // Without ids, a Message-ID search that works answers for them all.
    assert_eq!(
        run(false, true, 1, true).0,
        [
            Live,
            InProviderTrash,
            Live,
            InProviderTrash,
            Live,
            PermanentlyDeleted
        ]
    );
    // One that misses the mail in Junk can't say what else is there, and
    // neither can a look at one message of many.
    for (junk_exists, junk_has_id) in [(1, true), (60, false)] {
        assert_eq!(
            run(false, false, junk_exists, junk_has_id).0,
            [Live, Unknown, Live, Unknown, Unknown, Unknown]
        );
    }
    // Junk that is empty, or holds nothing with a Message-ID, hides nothing.
    for (junk_exists, junk_has_id) in [(0, true), (1, false)] {
        assert_eq!(
            run(false, false, junk_exists, junk_has_id).0,
            [
                Live,
                InProviderTrash,
                Live,
                PermanentlyDeleted,
                PermanentlyDeleted,
                PermanentlyDeleted
            ]
        );
    }
}

#[test]
fn header_cache_put_page_replaces_labels_and_flags_instead_of_unioning() {
    let dir = TempDir::new().unwrap();
    let cache_path = dir.path().join("headers.sqlite");
    let mut cache = crate::cache::HeaderCache::open(&cache_path).unwrap();

    let mut hdr = crate::model::Header {
        key: "gm:42".into(),
        gm_msgid: Some("42".into()),
        gm_thrid: Some("t42".into()),
        message_id: Some("42@example.com".into()),
        from: vec![crate::model::Addr {
            name: Some("Maya".into()),
            address: Some("maya@example.com".into()),
        }],
        date_ms: Some(1_763_650_000_000),
        internal_date_ms: Some(1_763_650_000_000),
        subject: Some("Hello".into()),
        labels: vec!["\\Sent".into(), "Work".into()],
        flags: vec!["\\Seen".into()],
        size: 128,
        attachment_names_checked: true,
        location: crate::model::Location {
            mailbox: "[Gmail]/All Mail".into(),
            uid_validity: 7,
            uid: 10,
        },
        ..crate::model::Header::default()
    };
    cache
        .put_page("[Gmail]/All Mail", 7, 10, 1, true, &[hdr.clone()])
        .unwrap();

    hdr.labels = vec!["\\Trash".into()];
    hdr.flags = vec!["\\Seen".into(), "\\Deleted".into()];
    cache
        .put_page("[Gmail]/All Mail", 7, 10, 1, true, &[hdr])
        .unwrap();

    let fetched = cache.get("gm:42").unwrap().unwrap();
    assert_eq!(fetched.labels, vec!["\\Trash".to_owned()]);
    assert_eq!(
        fetched.flags,
        vec!["\\Seen".to_owned(), "\\Deleted".to_owned()]
    );

    cache.delete_keys(&["gm:42".to_owned()]).unwrap();
    assert!(cache.get("gm:42").unwrap().is_none());
}

#[test]
fn select_excludes_trashed_and_deleted_sent_messages() {
    use std::collections::HashMap;

    let make_sent = |id: &str, labels: Vec<String>, flags: Vec<String>| crate::model::Header {
        key: format!("gm:{id}"),
        gm_msgid: Some(id.to_owned()),
        gm_thrid: Some(format!("t{id}")),
        message_id: Some(format!("{id}@example.com")),
        from: vec![crate::model::Addr {
            name: Some("Maya".into()),
            address: Some("maya@example.com".into()),
        }],
        to: vec![crate::model::Addr {
            name: Some("Sam".into()),
            address: Some("sam@example.com".into()),
        }],
        date_ms: Some(1_763_650_000_000),
        internal_date_ms: Some(1_763_650_000_000),
        subject: Some("Hi".into()),
        labels,
        flags,
        size: 128,
        attachment_names_checked: true,
        location: crate::model::Location {
            mailbox: "[Gmail]/All Mail".into(),
            uid_validity: 1,
            uid: 1,
        },
        ..crate::model::Header::default()
    };

    let headers = vec![
        make_sent("1", vec!["\\Sent".into()], vec!["\\Seen".into()]),
        make_sent(
            "2",
            vec!["\\Sent".into(), "\\Trash".into()],
            vec!["\\Seen".into()],
        ),
        make_sent(
            "3",
            vec!["\\Sent".into()],
            vec!["\\Seen".into(), "\\Deleted".into()],
        ),
        make_sent(
            "4",
            vec!["\\Sent".into(), "\\Junk".into()],
            vec!["\\Seen".into()],
        ),
    ];

    let decisions = crate::select::evaluate_decisions(
        "maya@example.com",
        &["maya@example.com".into()],
        &headers,
        &HashMap::new(),
        &BTreeSet::new(),
        crate::select::RULES_VERSION,
        crate::select::STALE_SKIP_BEFORE_VERSION,
    );
    let keys: Vec<&str> = decisions.iter().map(|d| d.key.as_str()).collect();
    assert_eq!(keys, vec!["gm:1"]);
}

#[test]
fn imap_oauthbearer_and_xoauth2_support_sasl_ir_two_step_and_error_dismissal_under_readonly_guard()
{
    use crate::imap::{build_oauthbearer_sasl, build_xoauth2_sasl, checked_command};

    // 1. Read-only guard allowlists OAUTHBEARER and XOAUTH2 with valid base64 SASL-IR,
    // and still refuses unknown mechanisms or extra tokens.
    let ob_payload = build_oauthbearer_sasl("maya@fastmail.com", "imap.fastmail.com", 993, "tok-1");
    let xo_payload = build_xoauth2_sasl("maya@soverin.net", "tok-2");
    assert_eq!(
        checked_command(&format!("s1 AUTHENTICATE OAUTHBEARER {ob_payload}")).unwrap(),
        "AUTHENTICATE"
    );
    assert_eq!(
        checked_command(&format!("s1 AUTHENTICATE XOAUTH2 {xo_payload}")).unwrap(),
        "AUTHENTICATE"
    );
    assert!(checked_command("s1 AUTHENTICATE OAUTHBEARER not base64").is_err());
    assert!(checked_command("s1 AUTHENTICATE CRAM-MD5").is_err());

    // 2. Live SASL-IR AUTHENTICATE OAUTHBEARER (Fastmail/Stalwart style).
    let ob_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 SASL-IR AUTH=OAUTHBEARER AUTH=XOAUTH2 SPECIAL-USE] fastmail\r\n",
        "s1 OK [CAPABILITY IMAP4rev1 SPECIAL-USE] Authenticated\r\n",
        "* CAPABILITY IMAP4rev1 SPECIAL-USE\r\n",
        "s2 OK cap\r\n",
        "* LIST (\\Sent) \"/\" \"Sent\"\r\n",
        "s3 OK list\r\n",
        "* 1 EXISTS\r\n* OK [UIDVALIDITY 42] ok\r\ns4 OK [READ-ONLY] examined\r\n"
    );
    let ob_cfg = store::ImapConnectionConfig::oauth(
        "maya@fastmail.com",
        None,
        "imap.fastmail.com",
        993,
        store::TlsMode::ImplicitTls,
        "tok-1",
        Some("fastmail"),
        Some("https://api.fastmail.com"),
    )
    .unwrap();
    let stream = ScriptedReplay::new(ob_replies);
    let client = ImapClient::from_stream_with_config(stream, ob_cfg).unwrap();
    let audit = client.wire_audit();
    assert_eq!(audit.verbs.get("AUTHENTICATE"), Some(&1));
    assert!(!audit.verbs.contains_key("LOGIN"));
    assert_eq!(audit.verbs.get("EXAMINE"), Some(&1));
    assert_eq!(audit.read_only_acks, 1);

    // 3. Two-step AUTHENTICATE XOAUTH2 (when SASL-IR is omitted) + error dismissal (`+ <err>` -> empty line -> tagged NO).
    let xo_fail_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 AUTH=XOAUTH2] server\r\n",
        "+ \r\n",
        "+ eyJzdGF0dXMiOiI0MDEifQ==\r\n",
        "s1 NO [AUTHENTICATIONFAILED] invalid token\r\n"
    );
    let xo_cfg = store::ImapConnectionConfig::oauth(
        "maya@soverin.net",
        None,
        "imap.soverin.net",
        993,
        store::TlsMode::ImplicitTls,
        "expired-tok",
        Some("soverin"),
        Some("https://soverin.net"),
    )
    .unwrap();
    let fail_stream = ScriptedReplay::new(xo_fail_replies);
    let err = match ImapClient::from_stream_with_config(fail_stream, xo_cfg) {
        Ok(_) => panic!("expected AuthFailed on expired OAuth token"),
        Err(err) => err,
    };
    assert!(matches!(err, EmailError::AuthFailed));

    // 4. OAUTHBEARER SASL-IR failure challenge (`+ <json>`) sends RFC 7628 `AQ==` dismissal and receives tagged NO.
    let ob_fail_replies = concat!(
        "* OK [CAPABILITY IMAP4rev1 SASL-IR AUTH=OAUTHBEARER] fastmail\r\n",
        "+ eyJzdGF0dXMiOiJpbnZhbGlkX3Rva2VuIn0=\r\n",
        "s1 NO [AUTHENTICATIONFAILED] expired\r\n"
    );
    let ob_fail_cfg = store::ImapConnectionConfig::oauth(
        "maya@fastmail.com",
        None,
        "imap.fastmail.com",
        993,
        store::TlsMode::ImplicitTls,
        "expired-tok",
        Some("fastmail"),
        Some("https://api.fastmail.com"),
    )
    .unwrap();
    let ob_fail_stream = ScriptedReplay::new(ob_fail_replies);
    let err = match ImapClient::from_stream_with_config(ob_fail_stream, ob_fail_cfg) {
        Ok(_) => panic!("expected AuthFailed on OAUTHBEARER error challenge"),
        Err(err) => err,
    };
    assert!(matches!(err, EmailError::AuthFailed));
}

fn parity_plain(headers: &str, body: &str) -> String {
    format!("{headers}\r\n{body}")
}

fn parity_reply_raw(text: &str) -> String {
    format!(
        "Message-ID: <reply-2@example.com>\r\n\
         In-Reply-To: <parent-1@example.com>\r\n\
         References: <parent-1@example.com>\r\n\
         From: Maya Chen <maya@example.com>\r\n\
         To: Casey <casey@example.com>\r\n\
         Date: Wed, 18 Nov 2026 10:16:00 -0700\r\n\
         Subject: Re: Thursday meeting\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: multipart/mixed; boundary=\"b\"\r\n\
         \r\n\
         --b\r\n\
         Content-Type: text/plain; charset=utf-8\r\n\
         \r\n\
         {text}\
         --b\r\n\
         Content-Type: application/pdf; name=\"agenda.pdf\"\r\n\
         Content-Disposition: attachment; filename=\"agenda.pdf\"\r\n\
         Content-Transfer-Encoding: base64\r\n\
         \r\n\
         JVBERi0xLjQK\r\n\
         --b--\r\n"
    )
}

fn parity_reply_structure(text_len: usize) -> String {
    format!(
        "((\"TEXT\" \"PLAIN\" (\"CHARSET\" \"UTF-8\") NIL NIL \"7BIT\" {text_len} 5 NIL NIL NIL)(\"APPLICATION\" \"PDF\" (\"NAME\" \"agenda.pdf\") NIL NIL \"BASE64\" 12 NIL (\"ATTACHMENT\" (\"FILENAME\" \"agenda.pdf\")) NIL) \"MIXED\" (\"BOUNDARY\" \"b\") NIL NIL)"
    )
}

struct ParityPair {
    imap: Vec<MockMessage>,
    api: Vec<crate::gmail::GmailFixture>,
}

fn parity_mail() -> ParityPair {
    let parent_body = "Could we meet on Thursday afternoon to review the agenda?\r\n";
    let reply_body = "Yes, the afternoon works.\r\n\r\nI've attached the revised agenda.\r\n\r\nOn Tue, Nov 17, 2026 at 4:20 PM Casey <casey@example.com> wrote:\r\n> Could we meet on Thursday afternoon to review the agenda?\r\n";
    let auto_body = "Away until Monday.\r\n";
    let draft_body = "Still writing this.\r\n";
    let parent_headers = "Message-ID: <parent-1@example.com>\r\nFrom: Casey <casey@example.com>\r\nTo: Maya Chen <maya@example.com>\r\nDate: Tue, 17 Nov 2026 16:20:00 -0700\r\nSubject: Thursday meeting\r\n";
    let auto_headers = "Message-ID: <auto-7@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Sat, 21 Nov 2026 10:00:00 -0700\r\nSubject: Out of office\r\nAuto-Submitted: auto-replied\r\n";
    let draft_headers = "Message-ID: <draft-8@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Sat, 21 Nov 2026 11:00:00 -0700\r\nSubject: Unfinished note\r\n";

    let spec = [
        (
            "1001",
            "t1",
            1,
            vec!["\\Inbox"],
            vec!["INBOX"],
            vec!["\\Seen"],
            "17-Nov-2026 16:20:00 -0700",
            "2026-11-17T16:20:00-07:00",
            parent_headers,
            parent_body,
            true,
        ),
        (
            "1007",
            "t7",
            7,
            vec!["\\Sent"],
            vec!["SENT"],
            vec!["\\Seen"],
            "21-Nov-2026 10:00:00 -0700",
            "2026-11-21T10:00:00-07:00",
            auto_headers,
            auto_body,
            true,
        ),
        (
            "1008",
            "t8",
            8,
            vec!["\\Draft"],
            vec!["DRAFT"],
            vec!["\\Draft"],
            "21-Nov-2026 11:00:00 -0700",
            "2026-11-21T11:00:00-07:00",
            draft_headers,
            draft_body,
            true,
        ),
    ];

    let mut imap = Vec::new();
    let mut api = Vec::new();
    for (gm, thr, uid, imap_labels, api_labels, flags, internal, instant, headers, body, plain) in
        spec
    {
        let _ = plain;
        imap.push(MockMessage {
            uid,
            gm_msgid: gm.into(),
            gm_thrid: thr.into(),
            labels: imap_labels.iter().map(|s| (*s).to_owned()).collect(),
            flags: flags.iter().map(|s| (*s).to_owned()).collect(),
            internal_date: internal.into(),
            bodystructure: plain_bodystructure(body.len()),
            raw_headers: format!("{headers}\r\n"),
            parts: vec![(
                "1".into(),
                "Content-Type: text/plain; charset=utf-8\r\n".into(),
                body.into(),
            )],
        });
        api.push(crate::gmail::GmailFixture {
            hex_id: crate::gmail::msgid_hex(gm).unwrap(),
            thread_hex: thr.into(),
            label_ids: api_labels.iter().map(|s| (*s).to_owned()).collect(),
            internal_ms: instant.parse::<Timestamp>().unwrap().as_millisecond(),
            raw: parity_plain(headers, body),
            place: "all",
        });
    }

    imap.push(MockMessage {
        uid: 2,
        gm_msgid: "1002".into(),
        gm_thrid: "t1".into(),
        labels: vec!["\\Sent".into()],
        flags: vec!["\\Seen".into()],
        internal_date: "18-Nov-2026 10:16:00 -0700".into(),
        bodystructure: parity_reply_structure(reply_body.len()),
        raw_headers: "Message-ID: <reply-2@example.com>\r\nIn-Reply-To: <parent-1@example.com>\r\nReferences: <parent-1@example.com>\r\nFrom: Maya Chen <maya@example.com>\r\nTo: Casey <casey@example.com>\r\nDate: Wed, 18 Nov 2026 10:16:00 -0700\r\nSubject: Re: Thursday meeting\r\n\r\n".into(),
        parts: vec![(
            "1".into(),
            "Content-Type: text/plain; charset=utf-8\r\n".into(),
            reply_body.into(),
        )],
    });
    api.push(crate::gmail::GmailFixture {
        hex_id: crate::gmail::msgid_hex("1002").unwrap(),
        thread_hex: "t1".into(),
        label_ids: vec!["SENT".into()],
        internal_ms: "2026-11-18T10:16:00-07:00"
            .parse::<Timestamp>()
            .unwrap()
            .as_millisecond(),
        raw: parity_reply_raw(reply_body),
        place: "all",
    });
    ParityPair { imap, api }
}

fn sorted_decisions(root: &std::path::Path) -> Vec<crate::select::Decision> {
    let mut decisions = store::read_decisions(root).unwrap();
    decisions.sort_by(|a, b| a.key.cmp(&b.key));
    decisions
}

fn names_for(root: &std::path::Path, key: &str) -> Vec<String> {
    let cache = crate::cache::HeaderCache::open(&store::header_cache_path(root)).unwrap();
    cache
        .all()
        .unwrap()
        .into_iter()
        .find(|header| header.key == key)
        .unwrap()
        .attachment_names()
}

fn landed_reply(root: &std::path::Path) -> Value {
    let landed = store::read_landed(root).unwrap();
    let rec = landed.iter().find(|row| row.key == "gm:1002").unwrap();
    let text = std::fs::read_to_string(
        root.join("chronicle")
            .join(&rec.segment_rel)
            .join("conversation_transcript.jsonl"),
    )
    .unwrap();
    serde_json::from_str(text.lines().nth(1).unwrap()).unwrap()
}

fn scan_imap(root: &std::path::Path, messages: Vec<MockMessage>) {
    let now = now_ts();
    let (stream, handle) = mock_server(messages).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd 1234 efgh 5678",
        &mut client,
        now,
    )
    .unwrap();
    sync::run_header_scan(root, &mut client, now, &denver_tz(), false).unwrap();
    client.logout().unwrap();
    let _ = handle.join();
}

fn scan_api(root: &std::path::Path, fixtures: Vec<crate::gmail::GmailFixture>) {
    let now = now_ts();
    let cfg = store::ImapConnectionConfig::gmail_api("maya@example.com").unwrap();
    let mut source = crate::gmail::open_fixture(root, "maya@example.com", fixtures).unwrap();
    sync::connect_and_verify_config(root, &cfg, &mut source, now).unwrap();
    let scan = sync::run_header_scan(root, &mut source, now, &denver_tz(), false).unwrap();
    let verbs: Vec<&str> = scan.wire.verbs.keys().map(String::as_str).collect();
    assert!(
        verbs.iter().all(|verb| matches!(
            *verb,
            "GET messages.list" | "GET messages.structure" | "GET profile"
        )),
        "api scan used {verbs:?}"
    );
    assert_eq!(scan.wire.body_section_requests, 0);
    assert!(source.early_body_reads().is_empty());
    source.logout().unwrap();
}

#[test]
fn gmail_api_scan_reads_no_bodies_before_the_choice_is_saved() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let now = now_ts();
    let zone = denver_tz();
    let cfg = store::ImapConnectionConfig::gmail_api("maya@example.com").unwrap();
    let mut source =
        crate::gmail::open_fixture(root, "maya@example.com", parity_mail().api).unwrap();
    sync::connect_and_verify_config(root, &cfg, &mut source, now).unwrap();
    let scan = sync::run_header_scan(root, &mut source, now, &zone, false).unwrap();
    assert!(scan.checked > 0);
    // The scripted server refuses, and records, any body read before the choice.
    assert!(source.early_body_reads().is_empty());
    assert_eq!(
        sync::status_snapshot(root, &zone).unwrap().scan.bodies_read,
        0
    );
    assert!(
        store::read_decisions(root)
            .unwrap()
            .iter()
            .any(|d| d.key == "gm:1002" && d.outcome == "selected")
    );

    sync::save_choice(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        now,
        &zone,
    )
    .unwrap();
    let synced = sync::run_sync(root, &mut source, now, &zone, SyncOptions::default()).unwrap();
    assert_eq!(synced.landed_messages, 1);
    assert!(synced.wire.body_section_requests > 0);
    assert!(source.early_body_reads().is_empty());
}

#[test]
fn gmail_api_reader_matches_imap_reader_on_synthetic_mail() {
    let pair = parity_mail();
    let imap_dir = TempDir::new().unwrap();
    let api_dir = TempDir::new().unwrap();
    scan_imap(imap_dir.path(), pair.imap);
    scan_api(api_dir.path(), pair.api);

    let mut imap_decisions = sorted_decisions(imap_dir.path());
    let mut api_decisions = sorted_decisions(api_dir.path());
    assert!(
        imap_decisions
            .iter()
            .all(|d| d.reference.mailbox == "[Gmail]/All Mail")
    );
    assert!(
        api_decisions
            .iter()
            .all(|d| d.reference.mailbox == "[Gmail]/All Mail")
    );
    // The API reader assigns its own UIDs. The stable id is the Gmail message id.
    for decision in imap_decisions.iter_mut().chain(&mut api_decisions) {
        decision.reference.uid = 0;
        decision.reference.uid_validity = 0;
    }
    assert_eq!(imap_decisions, api_decisions, "selection diverged");
    assert!(
        imap_decisions
            .iter()
            .any(|d| d.key == "gm:1002" && d.outcome == "selected")
    );
    assert!(
        imap_decisions
            .iter()
            .any(|d| d.key == "gm:1007" && d.outcome == "left_out")
    );
    assert!(
        imap_decisions
            .iter()
            .any(|d| d.key == "gm:1008" && d.outcome == "left_out")
    );
    assert_eq!(
        names_for(imap_dir.path(), "gm:1002"),
        vec!["agenda.pdf".to_owned()]
    );
    assert_eq!(
        names_for(api_dir.path(), "gm:1002"),
        vec!["agenda.pdf".to_owned()]
    );

    let now = now_ts();
    let zone = denver_tz();
    for root in [imap_dir.path(), api_dir.path()] {
        sync::save_choice(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now,
            &zone,
        )
        .unwrap();
    }
    let (stream, handle) = mock_server(parity_mail().imap).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let imap_sync = sync::run_sync(
        imap_dir.path(),
        &mut client,
        now,
        &zone,
        SyncOptions::default(),
    )
    .unwrap();
    client.logout().unwrap();
    let _ = handle.join();
    let mut source =
        crate::gmail::open_fixture(api_dir.path(), "maya@example.com", parity_mail().api).unwrap();
    let api_sync = sync::run_sync(
        api_dir.path(),
        &mut source,
        now,
        &zone,
        SyncOptions::default(),
    )
    .unwrap();
    assert_eq!(imap_sync.landed_messages, 1);
    assert_eq!(api_sync.landed_messages, 1);
    let imap_row = landed_reply(imap_dir.path());
    let api_row = landed_reply(api_dir.path());
    assert_eq!(imap_row["text"], api_row["text"]);
    // Mirror the decision parity check above: the API reader assigns synthetic UIDs.
    let normalize_uid = |mut atts: Value| {
        for att in atts.as_array_mut().unwrap() {
            let mref = att["mailbox_reference"].as_object_mut().unwrap();
            assert!(mref.get("uid").and_then(Value::as_u64).is_some());
            assert!(mref.get("uid_validity").and_then(Value::as_u64).is_some());
            mref.insert("uid".into(), serde_json::json!(0));
            mref.insert("uid_validity".into(), serde_json::json!(0));
        }
        atts
    };
    assert_eq!(
        normalize_uid(imap_row["attachments"].clone()),
        normalize_uid(api_row["attachments"].clone())
    );
    assert_eq!(api_row["attachments"][0]["name"], "agenda.pdf");
    assert!(
        api_row["text"]
            .as_str()
            .unwrap()
            .contains("Yes, the afternoon works.")
    );
}

#[test]
fn switching_password_to_gmail_sign_in_keeps_choice_and_does_not_duplicate() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let now = now_ts();
    let zone = denver_tz();
    scan_imap(root, parity_mail().imap);
    sync::save_choice(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        now,
        &zone,
    )
    .unwrap();
    let choice_path = root.join("config/email/choice.json");
    let choice_before = std::fs::read(&choice_path).unwrap();
    let (stream, handle) = mock_server(parity_mail().imap).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::run_sync(root, &mut client, now, &zone, SyncOptions::default()).unwrap();
    client.logout().unwrap();
    let _ = handle.join();
    let landed_before = store::read_landed(root).unwrap().len();

    let cfg = store::ImapConnectionConfig::gmail_api("maya@example.com").unwrap();
    let mut source =
        crate::gmail::open_fixture(root, "maya@example.com", parity_mail().api).unwrap();
    sync::connect_and_verify_config(root, &cfg, &mut source, now).unwrap();
    assert_eq!(std::fs::read(&choice_path).unwrap(), choice_before);
    let creds = store::read_credentials(root).unwrap().unwrap();
    assert!(creds.auth_mode.is_gmail_api());
    assert!(creds.app_password.is_empty());

    let again = sync::run_sync(root, &mut source, now, &zone, SyncOptions::default()).unwrap();
    assert_eq!(store::read_landed(root).unwrap().len(), landed_before);
    assert_eq!(again.landed_messages, 0);
    assert!(again.skipped_already_landed >= 1);
    assert_eq!(std::fs::read(&choice_path).unwrap(), choice_before);
}

#[derive(Default)]
struct OfflineGoogle(std::sync::atomic::AtomicUsize);

impl solstone_core_oauth::ssrf::OAuthHttpClient for OfflineGoogle {
    fn send(
        &self,
        request: &solstone_core_oauth::ssrf::HttpRequest,
    ) -> std::result::Result<
        solstone_core_oauth::ssrf::HttpResponse,
        solstone_core_oauth::ssrf::SsrfFetchError,
    > {
        assert_eq!(request.url, crate::gmail::REVOKE_URL);
        assert_eq!(request.method.as_str(), "POST");
        assert_eq!(
            request.body.as_deref(),
            Some(b"token=fixture-refresh".as_slice())
        );
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Err(solstone_core_oauth::ssrf::SsrfFetchError::Connect)
    }
}

fn keep_gmail_sign_in(root: &std::path::Path) {
    use crate::gmail::GmailTokenStore;
    crate::gmail::CustodyGmailTokenStore::new(root)
        .store(&crate::gmail::StoredGmailTokens {
            access_token: "fixture-access".into(),
            refresh_token: Some("fixture-refresh".into()),
            expires_at_ms: Some(i64::MAX / 4),
            account: "maya@example.com".into(),
        })
        .unwrap();
}

fn gmail_sign_in_held(root: &std::path::Path) -> bool {
    use crate::gmail::GmailTokenStore;
    crate::gmail::CustodyGmailTokenStore::new(root)
        .load()
        .unwrap()
        .is_some()
}

#[test]
fn a_gmail_api_mailbox_without_its_sign_in_asks_for_a_fresh_one() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let zone = denver_tz();
    scan_api(root, parity_mail().api);
    // The fixture reader keeps its token in memory: nothing is in the store.
    let snap = sync::status_snapshot(root, &zone).unwrap();
    assert_eq!(
        snap.attention_reason.as_deref(),
        Some("gmail_sign_in_needed")
    );
    assert_eq!(snap.state, "needs_attention");
    assert!(sync::needs_attention(root));
    assert_eq!(snap.sign_in_custody.tier, "hardware");
    assert!(!snap.gmail_switch_receipt);

    solstone_core_sign_in_custody::store(root, crate::sign_in::GMAIL_SIGN_IN_REL, b"{}").unwrap();
    let malformed = sync::status_snapshot(root, &zone).unwrap();
    assert_eq!(
        malformed.attention_reason.as_deref(),
        Some("gmail_sign_in_needed")
    );
    keep_gmail_sign_in(root);
    let snap = sync::status_snapshot(root, &zone).unwrap();
    assert_eq!(snap.attention_reason, None);
    assert!(!sync::needs_attention(root));
    let json = serde_json::to_value(&snap).unwrap();
    assert_eq!(json["auth_mode"], "gmail_api");
    assert!(json["sign_in_custody"]["mechanism"].is_string());
}

#[test]
fn an_open_provider_mailbox_without_its_sign_in_asks_for_a_fresh_one() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let cfg = store::ImapConnectionConfig::oauth(
        "maya@fastmail.com",
        None,
        "imap.fastmail.com",
        993,
        store::TlsMode::ImplicitTls,
        "unused",
        Some("fastmail"),
        Some("https://api.fastmail.com"),
    )
    .unwrap();
    store::write_credentials(root, Some(&cfg.to_credentials())).unwrap();
    let snap = sync::status_snapshot(root, &denver_tz()).unwrap();
    assert_eq!(
        snap.attention_reason.as_deref(),
        Some("mail_sign_in_needed")
    );
    assert!(sync::needs_attention(root));
}

#[test]
fn temporary_gmail_failures_allow_the_next_scheduled_sync() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    scan_api(root, parity_mail().api);
    keep_gmail_sign_in(root);
    for err in [
        crate::error::EmailError::Unreachable("temporary".into()),
        crate::error::EmailError::RateLimited("quota".into()),
    ] {
        sync::record_sync_failure(root, &err).unwrap();
        assert_eq!(store::read_state(root).unwrap().attention_reason, None);
        assert!(matches!(
            sync::live_start(
                root,
                true,
                solstone_core_sign_in_custody::Tier::Hardware,
                false
            )
            .unwrap(),
            sync::LiveStart::Open(_)
        ));
    }
}

#[test]
fn a_memory_only_computer_leaves_a_sign_in_mailbox_to_the_running_journal() {
    use solstone_core_sign_in_custody::Tier;
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    scan_api(root, parity_mail().api);

    let lock = store::hold_sync_lock(root).unwrap();
    assert!(matches!(
        sync::live_start(root, true, Tier::Hardware, false),
        Err(crate::error::EmailError::Busy)
    ));
    drop(lock);
    // The scheduled child sees protection before the holder does.
    assert!(matches!(
        sync::live_start(root, true, Tier::Hardware, false).unwrap(),
        sync::LiveStart::Skip(_)
    ));
    sync::record_sync_failure(root, &crate::error::EmailError::GmailSignInNeeded).unwrap();
    let skipped = sync::live_start(root, true, Tier::MemoryOnly, false).unwrap();
    let sync::LiveStart::Skip(report) = skipped else {
        panic!("the scheduled child opened a mailbox the running journal holds");
    };
    assert_eq!(report.run_id, None);
    assert_eq!(report.landed_messages, 0);
    assert_eq!(store::read_state(root).unwrap().attention_reason, None);

    let manual = sync::live_start(root, false, Tier::MemoryOnly, false);
    let Err(err) = manual else {
        panic!("another process opened a mailbox the running journal holds");
    };
    assert_eq!(err.code(), "sign_in_held_by_journal");
    assert_eq!(err.attention_reason(), None);
    assert_eq!(store::read_state(root).unwrap().attention_reason, None);

    assert!(matches!(
        sync::live_start(root, true, Tier::MemoryOnly, true).unwrap(),
        sync::LiveStart::Open(_)
    ));
    keep_gmail_sign_in(root);
    // A candidate file is visible but has not passed independent read-back.
    let mut pending = store::read_state(root).unwrap();
    pending.temporary_google = true;
    store::write_state(root, &pending).unwrap();
    assert!(matches!(
        sync::live_start(root, true, Tier::Hardware, false).unwrap(),
        sync::LiveStart::Skip(_)
    ));
    pending.temporary_google = false;
    store::write_state(root, &pending).unwrap();
    assert!(matches!(
        sync::live_start(root, true, Tier::MemoryOnly, false).unwrap(),
        sync::LiveStart::Open(_)
    ));
    assert!(matches!(
        sync::live_start(root, true, Tier::Hardware, false).unwrap(),
        sync::LiveStart::Open(_)
    ));
}

#[test]
fn an_app_password_replaces_a_stopped_google_sign_in_and_reads_over_imap() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    scan_api(root, parity_mail().api);
    keep_gmail_sign_in(root);
    sync::record_attention(root, "gmail_sign_in_stopped").unwrap();

    let (stream, handle) = mock_server(parity_mail().imap).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let google = OfflineGoogle::default();
    let lock = store::hold_sync_lock(root).unwrap();
    sync::update_password_locked(root, "abcd 1234 efgh 5678", &mut client, &google).unwrap();
    drop(lock);
    assert_eq!(google.0.into_inner(), 1);
    client.logout().unwrap();
    let _ = handle.join();

    let creds = store::read_credentials(root).unwrap().unwrap();
    assert!(creds.auth_mode.is_password());
    let cfg = store::ImapConnectionConfig::from_credentials(&creds, None).unwrap();
    assert!(cfg.auth_mode.is_password());
    assert!(!cfg.password.is_empty());
    assert!(!gmail_sign_in_held(root));
    assert!(!root.join(crate::sign_in::GMAIL_SIGN_IN_REL).exists());
    assert_eq!(store::read_state(root).unwrap().attention_reason, None);
}

#[test]
fn disconnecting_a_gmail_api_mailbox_forgets_its_google_sign_in() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    scan_api(root, parity_mail().api);
    keep_gmail_sign_in(root);
    assert!(gmail_sign_in_held(root));
    let now = now_ts();
    let zone = denver_tz();
    sync::save_choice(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        now,
        &zone,
    )
    .unwrap();
    let mut reader =
        crate::gmail::open_fixture(root, "maya@example.com", parity_mail().api).unwrap();
    sync::run_sync(root, &mut reader, now, &zone, SyncOptions::default()).unwrap();
    let before = landed_reply(root);
    let google = OfflineGoogle::default();
    sync::disconnect_with_google(root, now_ts(), &google).unwrap();
    sync::disconnect_with_google(root, now_ts(), &google).unwrap();
    assert_eq!(landed_reply(root), before);
    assert_eq!(google.0.into_inner(), 1);
    assert!(!gmail_sign_in_held(root));
    assert!(!root.join(crate::sign_in::GMAIL_SIGN_IN_REL).exists());
    assert!(store::read_credentials(root).unwrap().is_none());
}

#[test]
fn connecting_with_an_app_password_forgets_a_google_sign_in() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    scan_api(root, parity_mail().api);
    keep_gmail_sign_in(root);
    let google = OfflineGoogle::default();
    let cfg = store::ImapConnectionConfig::gmail("other@example.com", "abcd1234efgh5678").unwrap();
    let mut server = mock_server(parity_mail().imap);
    server.expected_user = cfg.account.clone();
    let (stream, handle) = server.spawn();
    let mut client = ImapClient::from_stream(stream, &cfg.account, &cfg.password).unwrap();
    sync::connect_and_verify_config_with_google(root, &cfg, &mut client, now_ts(), &google)
        .unwrap();
    client.logout().unwrap();
    let _ = handle.join();
    assert_eq!(google.0.into_inner(), 1);
    assert!(!gmail_sign_in_held(root));
    let creds = store::read_credentials(root).unwrap().unwrap();
    assert!(creds.auth_mode.is_password());
}

#[test]
fn gmail_api_verify_matches_imap_on_live_trash_spam_and_gone() {
    use crate::imap::{RemoteMessageStatus, TrackedMessage};
    use crate::model::Location;

    let live = simple_mock_msg(1, "2001", &["\\Sent"], &["\\Seen"]);
    let trashed = simple_mock_msg(3, "2003", &["\\Sent", "\\Trash"], &["\\Seen"]);
    let trash_only = simple_mock_msg(50, "2005", &["\\Trash"], &["\\Seen"]);
    let spam_only = simple_mock_msg(60, "2006", &["\\Junk"], &["\\Seen"]);
    let (stream, handle) =
        mock_server_with_folders(vec![live, trashed], vec![trash_only], vec![spam_only]).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    let mailboxes = client.list_mailboxes().unwrap();
    let mb = &mailboxes[0];
    let mut tracked_imap = ["2001", "2003", "2005", "2006", "2008"]
        .into_iter()
        .enumerate()
        .map(|(index, id)| TrackedMessage {
            key: format!("gm:{id}"),
            locations: vec![Location {
                mailbox: mb.name.clone(),
                uid_validity: mb.uid_validity,
                uid: u32::try_from(index).unwrap() + 1,
            }],
            gm_msgid: Some(id.to_owned()),
            email_id: None,
            message_id: None,
        })
        .collect::<Vec<_>>();
    // Trash-only, spam-only, and the absent id are not at those All Mail uids.
    tracked_imap[2].locations[0].uid = 0;
    tracked_imap[3].locations[0].uid = 0;
    tracked_imap[4].locations[0].uid = 0;
    let imap_status = client
        .verify_live_messages(&mailboxes, &tracked_imap, false)
        .unwrap();
    client.logout().unwrap();
    let _ = handle.join();

    let fixture = |id: &str, labels: &[&str], place: &'static str| crate::gmail::GmailFixture {
        hex_id: crate::gmail::msgid_hex(id).unwrap(),
        thread_hex: "aa".into(),
        label_ids: labels.iter().map(|s| (*s).to_owned()).collect(),
        internal_ms: 1,
        raw: "Subject: n\r\n\r\nbody\r\n".into(),
        place,
    };
    let dir = TempDir::new().unwrap();
    let mut source = crate::gmail::open_fixture(
        dir.path(),
        "maya@example.com",
        vec![
            fixture("2001", &["SENT"], "all"),
            fixture("2003", &["SENT", "TRASH"], "all"),
            fixture("2005", &["TRASH"], "trash"),
            fixture("2006", &["SPAM"], "spam"),
        ],
    )
    .unwrap();
    let tracked_api = ["2001", "2003", "2005", "2006", "2008"]
        .into_iter()
        .map(|id| TrackedMessage {
            key: format!("gm:{id}"),
            locations: Vec::new(),
            gm_msgid: Some(id.to_owned()),
            email_id: None,
            message_id: None,
        })
        .collect::<Vec<_>>();
    let api_status = source
        .verify_live_messages(&[], &tracked_api, false)
        .unwrap();
    assert_eq!(imap_status.get("gm:2001"), Some(&RemoteMessageStatus::Live));
    assert_eq!(api_status, imap_status);
    // The fake provider refuses raw reads before the local choice.
    std::fs::create_dir_all(crate::store::config_dir(dir.path())).unwrap();
    std::fs::write(
        crate::store::config_dir(dir.path()).join("choice.json"),
        b"{}",
    )
    .unwrap();
    let header = |id: &str| crate::model::Header {
        gm_msgid: Some(id.into()),
        ..Default::default()
    };
    let part = crate::model::Part {
        mime: "text/plain".into(),
        path: vec![1],
        ..Default::default()
    };
    let texts = source
        .fetch_texts(&[
            (&header("2001"), &part),
            (&header("2003"), &part),
            (&header("2005"), &part),
        ])
        .unwrap();
    assert!(texts[0].is_some());
    assert_eq!(&texts[1..], &[None, None]);
    assert!(
        source
            .fetch_attachment(&header("2003"), &part, 1024, 1024)
            .unwrap()
            .is_none()
    );
}

#[test]
fn scope_e_fetch_outcomes_manual_retry_shared_host_tombstone_and_phase1_upgrade() {
    use crate::choice::AttachmentScope;
    use crate::error::{EmailError, Result};
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Addr, Header, Location, Part};
    use solstone_core_format::content::segment_items::{self, AttachmentStateRecord};

    struct OutcomeMail {
        headers: Vec<Header>,
        downloads: Vec<(String, Vec<u32>)>,
        mode: String,
    }
    impl ImapSource for OutcomeMail {
        fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(vec![MailboxInfo {
                name: "All Mail".into(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role: crate::folders::FolderRole::All,
                is_gmail_all_mail: true,
            }])
        }
        fn examine_mailbox(
            &mut self,
            name: &str,
            role: crate::folders::FolderRole,
        ) -> Result<MailboxInfo> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role,
                is_gmail_all_mail: true,
            })
        }
        fn scan_page(&mut self, _: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
            Ok(self
                .headers
                .iter()
                .filter(|h| (lo..=hi).contains(&h.location.uid))
                .cloned()
                .collect())
        }
        fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
            Ok(reqs
                .iter()
                .map(|_| Some("<p>body text</p>".into()))
                .collect())
        }
        fn fetch_attachment(
            &mut self,
            h: &Header,
            p: &Part,
            _: usize,
            _: usize,
        ) -> Result<Option<Vec<u8>>> {
            self.downloads.push((h.key.clone(), p.path.clone()));
            if self.mode == "auth_fail" {
                return Err(EmailError::AuthFailed);
            }
            match p.filename.as_deref() {
                Some("gone.pdf") if self.mode == "initial" => Ok(None),
                Some("bad_enc.pdf") => Err(EmailError::InvalidInput(
                    "unsupported attachment transfer encoding".into(),
                )),
                Some("malformed.pdf") if self.mode == "initial" => {
                    Err(EmailError::InvalidInput("corrupt base64 padding".into()))
                }
                Some("over_auto.pdf") if self.mode == "initial" => Err(EmailError::InvalidInput(
                    "attachment exceeds decoded budget".into(),
                )),
                Some("huge_bytes.pdf") => {
                    Ok(Some(vec![0u8; crate::attachment_parts::HARD_LIMIT + 1]))
                }
                Some("parent.pdf") if self.mode == "initial" => Ok(None),
                _ => Ok(Some(format!("ok:{}:{:?}", h.key, p.path).into_bytes())),
            }
        }
        fn wire_audit(&self) -> WireAudit {
            WireAudit::default()
        }
        fn logout(&mut self) -> Result<()> {
            Ok(())
        }
    }

    let base = Timestamp::now();
    let zone = TimeZone::UTC;
    let part = |n, mime: &str, name: Option<&str>| Part {
        path: vec![n],
        mime: mime.into(),
        size: 64,
        filename: name.map(str::to_owned),
        disposition: name.map(|_| "attachment".into()),
        ..Default::default()
    };
    let mk_hdr = |uid: u32, owner: bool, parent: Option<&str>, offset_min: i64, children| Header {
        key: format!("gm:{uid}"),
        gm_msgid: Some(uid.to_string()),
        message_id: Some(format!("msg{uid}@example.com")),
        from: vec![Addr {
            address: Some(
                if owner {
                    "maya@example.com"
                } else {
                    "alex@example.com"
                }
                .into(),
            ),
            name: None,
        }],
        labels: if owner { vec!["\\Sent".into()] } else { vec![] },
        in_reply_to: parent.into_iter().map(str::to_owned).collect(),
        date_ms: Some(base.as_millisecond() - 2 * 86_400_000 + offset_min * 60_000),
        tree: Part {
            mime: "multipart/mixed".into(),
            children,
            ..Default::default()
        },
        attachment_names_checked: true,
        location: Location {
            mailbox: "All Mail".into(),
            uid_validity: 1,
            uid,
        },
        ..Default::default()
    };
    let html = part(1, "text/html", None);
    let parent = mk_hdr(
        1,
        false,
        None,
        0,
        vec![html.clone(), part(2, "application/pdf", Some("parent.pdf"))],
    );
    let s1 = mk_hdr(
        2,
        true,
        Some("msg1@example.com"),
        10,
        vec![
            html.clone(),
            part(2, "application/pdf", Some("gone.pdf")),
            part(3, "application/pdf", Some("bad_enc.pdf")),
            part(4, "application/pdf", Some("malformed.pdf")),
            part(5, "application/pdf", Some("over_auto.pdf")),
            part(6, "application/pdf", Some("huge_bytes.pdf")),
        ],
    );
    let s2 = mk_hdr(3, true, Some("msg1@example.com"), 30, vec![html.clone()]);
    let s3 = mk_hdr(4, true, Some("msg1@example.com"), 50, vec![html]);

    let mut mail = OutcomeMail {
        headers: vec![parent, s1, s2, s3],
        downloads: vec![],
        mode: "initial".into(),
    };
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut mail,
        base,
    )
    .unwrap();
    sync::run_header_scan(root, &mut mail, base, &zone, false).unwrap();
    // Start with Sent-only so parent.pdf is initially names_only, exercising Sent -> Both upgrade too!
    sync::save_choice_with_files(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Sent),
        Some(false),
    )
    .unwrap();
    sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
        .unwrap();
    assert!(!mail.downloads.iter().any(|(k, _)| k == "gm:1"));

    let landed = store::read_landed(root).unwrap();
    let rec1 = landed.iter().find(|r| r.key == "gm:2").unwrap().clone();
    let rec2 = landed.iter().find(|r| r.key == "gm:3").unwrap().clone();
    let rec3 = landed.iter().find(|r| r.key == "gm:4").unwrap().clone();
    let seg1 = root.join("chronicle").join(&rec1.segment_rel);
    let seg2 = root.join("chronicle").join(&rec2.segment_rel);
    let seg3 = root.join("chronicle").join(&rec3.segment_rel);
    let row1: Value = serde_json::from_str(
        std::fs::read_to_string(seg1.join("conversation_transcript.jsonl"))
            .unwrap()
            .lines()
            .nth(1)
            .unwrap(),
    )
    .unwrap();
    let atts1 = row1["attachments"].as_array().unwrap();
    let d1 = |i: usize| {
        segment_items::derive_attachment_state(root, &rec1.day, &rec1.segment, &atts1[i], None)
    };
    assert_eq!(d1(0)["state"], "unavailable");
    assert_eq!(d1(1)["state"], "unsupported");
    assert_eq!(d1(2)["state"], "failed");
    assert_eq!(d1(3)["state"], "too_large");
    assert_eq!(d1(4)["state"], "over_limit");

    // Re-running sync performs ZERO re-download loops for settled Ok(None) / InvalidInput / over_limit!
    mail.downloads.clear();
    sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
        .unwrap();
    assert!(
        mail.downloads.is_empty(),
        "settled fetch outcomes must not loop"
    );

    // Sent -> Both upgrade downloads parent.pdf once and settles "unavailable".
    sync::save_choice_with_files(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Both),
        Some(false),
    )
    .unwrap();
    sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
        .unwrap();
    assert_eq!(mail.downloads, vec![("gm:1".to_owned(), vec![2])]);

    // Determine authoritative host of parent.pdf among s1/s2/s3 and trigger retry from a SECONDARY!
    let parent_id = row1["reply_to"]["attachments"][0]["attachment_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let host_rec = [&rec1, &rec2, &rec3]
        .into_iter()
        .find(|r| {
            segment_items::read_state(&root.join("chronicle").join(&r.segment_rel), &parent_id)
                .is_some()
        })
        .unwrap()
        .clone();
    let sec_rec = [&rec1, &rec2, &rec3]
        .into_iter()
        .find(|r| r.segment != host_rec.segment)
        .unwrap()
        .clone();

    mail.mode = "ok".into();
    mail.downloads.clear();
    crate::attachment_sync::queue_item(root, &sec_rec.day, &sec_rec.segment, &parent_id).unwrap();
    // The selection can narrow, or the only reply to a parent can disappear,
    // between queuing and the next pass. Neither may spin under sync.lock.
    for _ in 0..2 {
        let mut seen = std::collections::HashSet::new();
        let before = mail.downloads.len();
        crate::attachment_sync::enrich(
            root,
            &mut mail,
            &store::AccountIdentity::from_account("maya@example.com"),
            &store::read_choice(root).unwrap().unwrap(),
            &[],
            &[],
            None,
            &mut seen,
            &Default::default(),
        )
        .unwrap();
        assert!(
            !crate::attachment_sync::has_unattempted_requests(
                root,
                &store::AccountIdentity::from_account("maya@example.com").storage_key(),
                &seen
            )
            .unwrap()
        );
        assert!(
            crate::attachment_sync::has_unattempted_requests(
                root,
                &store::AccountIdentity::from_account("maya@example.com").storage_key(),
                &Default::default()
            )
            .unwrap()
        );
        assert_eq!(mail.downloads.len(), before);
    }
    sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
        .unwrap();
    assert_eq!(mail.downloads, vec![("gm:1".to_owned(), vec![2])]);
    let host_dir = root.join("chronicle").join(&host_rec.segment_rel);
    assert!(
        segment_items::find_raw_attachment(&host_dir, &parent_id).is_some(),
        "secondary retry must install into authoritative live host"
    );
    for (r, s) in [(&rec1, &seg1), (&rec2, &seg2), (&rec3, &seg3)] {
        if r.segment != host_rec.segment {
            assert!(segment_items::find_raw_attachment(s, &parent_id).is_none());
            assert_eq!(
                segment_items::read_ref(s, &parent_id).unwrap().segment,
                host_rec.segment
            );
        }
        let d = segment_items::derive_attachment_state(
            root,
            &r.day,
            &r.segment,
            &row1["reply_to"]["attachments"][0],
            None,
        );
        assert_eq!(d["state"], "pending");
    }

    // Tombstone host_dir -> queuing retry on secondary must trigger 0 fetches (anti-resurrection).
    std::fs::remove_file(segment_items::find_raw_attachment(&host_dir, &parent_id).unwrap())
        .unwrap();
    std::fs::write(host_dir.join("tombstone.json"), b"{}").unwrap();
    mail.downloads.clear();
    let _ = crate::attachment_sync::queue_item(root, &sec_rec.day, &sec_rec.segment, &parent_id);
    sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
        .unwrap();
    assert!(
        mail.downloads.is_empty(),
        "tombstoned host must never resurrect"
    );
    assert_eq!(
        segment_items::derive_attachment_state(
            root,
            &sec_rec.day,
            &sec_rec.segment,
            &row1["reply_to"]["attachments"][0],
            None,
        )["state"],
        "removed"
    );

    // Single-segment retry marks exchange checked, and auth failure records attention & stops.
    let gone_id = atts1[0]["attachment_id"].as_str().unwrap().to_owned();
    let malformed_id = atts1[2]["attachment_id"].as_str().unwrap().to_owned();
    crate::attachment_sync::queue_item(root, &rec1.day, &rec1.segment, &gone_id).unwrap();
    mail.mode = "auth_fail".into();
    let err =
        sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
            .unwrap_err();
    assert!(err.attention_reason().is_some());
    assert!(sync::needs_attention(root));

    mail.mode = "ok".into();
    sync::update_password(root, "abcd1234efgh5678", &mut mail).unwrap();
    mail.downloads.clear();
    sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
        .unwrap();
    assert_eq!(mail.downloads, vec![("gm:2".to_owned(), vec![2])]);
    assert!(segment_items::find_raw_attachment(&seg1, &gone_id).is_some());
    // Request removed and gm:2 marked checked (next sync does 0 downloads).
    mail.downloads.clear();
    sync::run_sync_with_hooks(root, &mut mail, base, &zone, Default::default(), None, None)
        .unwrap();
    assert!(mail.downloads.is_empty());

    // Simulate legacy Phase 1 segment lacking attachment_id, preceded by a blank-named row,
    // and ensure upgrading writes items/index.json mapping the raw array index (1, not 0).
    let p1_tmp = TempDir::new().unwrap();
    let p1_root = p1_tmp.path();
    let mut p1_hdr = mk_hdr(
        10,
        true,
        None,
        5,
        vec![
            part(1, "text/html", None),
            Part {
                size: crate::attachment_parts::AUTO_ENCODED_LIMIT as u64 + 1,
                ..part(2, "application/pdf", Some("big_phase1.pdf"))
            },
        ],
    );
    p1_hdr.to = vec![Addr {
        address: Some("alex@example.com".into()),
        name: None,
    }];
    let mut p1_mail = OutcomeMail {
        headers: vec![p1_hdr],
        downloads: vec![],
        mode: "ok".into(),
    };
    sync::connect_and_verify(
        p1_root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut p1_mail,
        base,
    )
    .unwrap();
    sync::run_header_scan(p1_root, &mut p1_mail, base, &zone, false).unwrap();
    sync::save_choice_with_files(
        p1_root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Names),
        Some(false),
    )
    .unwrap();
    sync::run_sync_with_hooks(
        p1_root,
        &mut p1_mail,
        base,
        &zone,
        Default::default(),
        None,
        None,
    )
    .unwrap();
    let p1_rec = store::read_landed(p1_root).unwrap().pop().unwrap();
    let p1_seg = p1_root.join("chronicle").join(&p1_rec.segment_rel);
    let p1_tpath = p1_seg.join("conversation_transcript.jsonl");
    {
        let raw = std::fs::read_to_string(&p1_tpath).unwrap();
        let mut lines: Vec<String> = raw.lines().map(str::to_owned).collect();
        let mut t: Value = serde_json::from_str(&lines[1]).unwrap();
        // Raw index 0 is blank-named; raw index 1 is legacy Phase 1 {name, inline} without attachment_id!
        t["attachments"] = serde_json::json!([
            {"name": "   ", "inline": false},
            {"name": "big_phase1.pdf", "inline": false}
        ]);
        lines[1] = t.to_string();
        std::fs::write(&p1_tpath, format!("{}\n", lines.join("\n"))).unwrap();
    }
    let p1_before = std::fs::read(&p1_tpath).unwrap();
    sync::save_choice_with_files(
        p1_root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Both),
        Some(false),
    )
    .unwrap();
    sync::run_sync_with_hooks(
        p1_root,
        &mut p1_mail,
        base,
        &zone,
        Default::default(),
        None,
        None,
    )
    .unwrap();
    assert_eq!(std::fs::read(&p1_tpath).unwrap(), p1_before);
    let idx = segment_items::read_phase1_index(&p1_seg);
    let key = segment_items::phase1_index_key("gm:10", false, 1);
    let mapped_id = idx.get(&key).expect("Phase 1 index must map raw_idx 1");
    let st = segment_items::read_state(&p1_seg, mapped_id).unwrap();
    assert_eq!(st.state, "too_large");
    assert!(!st.settled);
    let derived = segment_items::derive_attachment_state(
        p1_root,
        &p1_rec.day,
        &p1_rec.segment,
        &serde_json::json!({"name": "big_phase1.pdf", "inline": false}),
        Some(mapped_id),
    );
    assert_eq!(derived["attachment_id"], *mapped_id);
    assert_eq!(derived["state"], "too_large");
    let _ = (malformed_id, AttachmentStateRecord::default());
}

#[cfg(feature = "full-tests")]
#[test]
fn scope_e_concurrent_choice_widen_queue_item_and_status_during_inflight_sync() {
    use std::sync::{Arc, Barrier, Mutex};

    use crate::choice::AttachmentScope;
    use crate::error::{EmailError, Result};
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Addr, Header, Location, Part};
    use solstone_core_format::content::segment_items;

    type DownloadLog = Arc<Mutex<Vec<(String, Vec<u32>)>>>;

    struct BarrierMail {
        headers: Vec<Header>,
        enter_att: Arc<Barrier>,
        release_att: Arc<Barrier>,
        hit_once: Arc<Mutex<bool>>,
        downloads: DownloadLog,
    }
    impl ImapSource for BarrierMail {
        fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(vec![MailboxInfo {
                name: "All Mail".into(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role: crate::folders::FolderRole::All,
                is_gmail_all_mail: true,
            }])
        }
        fn examine_mailbox(
            &mut self,
            name: &str,
            role: crate::folders::FolderRole,
        ) -> Result<MailboxInfo> {
            let max_uid = self
                .headers
                .iter()
                .map(|h| h.location.uid)
                .max()
                .unwrap_or(0);
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: 1,
                uid_next: max_uid + 1,
                exists: self.headers.len() as u32,
                role,
                is_gmail_all_mail: true,
            })
        }
        fn scan_page(&mut self, _: &MailboxInfo, lo: u32, hi: u32) -> Result<Vec<Header>> {
            Ok(self
                .headers
                .iter()
                .filter(|h| (lo..=hi).contains(&h.location.uid))
                .cloned()
                .collect())
        }
        fn fetch_texts(&mut self, reqs: &[(&Header, &Part)]) -> Result<Vec<Option<String>>> {
            Ok(reqs.iter().map(|_| Some("<p>hello</p>".into())).collect())
        }
        fn fetch_attachment(
            &mut self,
            h: &Header,
            p: &Part,
            _: usize,
            _: usize,
        ) -> Result<Option<Vec<u8>>> {
            self.downloads
                .lock()
                .unwrap()
                .push((h.key.clone(), p.path.clone()));
            let should_wait = {
                let mut g = self.hit_once.lock().unwrap();
                if !*g && h.key == "gm:1" {
                    *g = true;
                    true
                } else {
                    false
                }
            };
            if should_wait {
                self.enter_att.wait();
                self.release_att.wait();
            }
            Ok(Some(b"%PDF-1.7 concurrent".to_vec()))
        }
        fn wire_audit(&self) -> WireAudit {
            WireAudit::default()
        }
        fn logout(&mut self) -> Result<()> {
            Ok(())
        }
    }

    let base = Timestamp::now();
    let zone = TimeZone::UTC;
    let html = Part {
        path: vec![1],
        mime: "text/html".into(),
        size: 16,
        ..Default::default()
    };
    let h_recent = Header {
        key: "gm:1".into(),
        gm_msgid: Some("1".into()),
        message_id: Some("m1@example.com".into()),
        from: vec![Addr {
            address: Some("maya@example.com".into()),
            name: None,
        }],
        to: vec![Addr {
            address: Some("alex@example.com".into()),
            name: None,
        }],
        labels: vec!["\\Sent".into()],
        date_ms: Some(base.as_millisecond() - 2 * 86_400_000),
        tree: Part {
            mime: "multipart/mixed".into(),
            children: vec![
                html.clone(),
                Part {
                    path: vec![2],
                    mime: "application/pdf".into(),
                    size: 64,
                    filename: Some("recent.pdf".into()),
                    disposition: Some("attachment".into()),
                    ..Default::default()
                },
                Part {
                    path: vec![3],
                    mime: "application/pdf".into(),
                    size: crate::attachment_parts::AUTO_ENCODED_LIMIT as u64 + 1,
                    filename: Some("sibling_large.pdf".into()),
                    disposition: Some("attachment".into()),
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
        attachment_names_checked: true,
        location: Location {
            mailbox: "All Mail".into(),
            uid_validity: 1,
            uid: 1,
        },
        ..Default::default()
    };
    let h_older = Header {
        key: "gm:2".into(),
        gm_msgid: Some("2".into()),
        message_id: Some("m2@example.com".into()),
        from: vec![Addr {
            address: Some("maya@example.com".into()),
            name: None,
        }],
        to: vec![Addr {
            address: Some("alex@example.com".into()),
            name: None,
        }],
        labels: vec!["\\Sent".into()],
        date_ms: Some(base.as_millisecond() - 90 * 86_400_000),
        tree: Part {
            mime: "multipart/mixed".into(),
            children: vec![html],
            ..Default::default()
        },
        attachment_names_checked: true,
        location: Location {
            mailbox: "All Mail".into(),
            uid_validity: 1,
            uid: 2,
        },
        ..Default::default()
    };

    let tmp = TempDir::new().unwrap();
    let root = tmp.path().to_path_buf();
    let enter = Arc::new(Barrier::new(2));
    let release = Arc::new(Barrier::new(2));
    let hit_once = Arc::new(Mutex::new(false));
    let downloads = Arc::new(Mutex::new(Vec::new()));
    let mut setup_mail = BarrierMail {
        headers: vec![h_recent.clone(), h_older.clone()],
        enter_att: enter.clone(),
        release_att: release.clone(),
        hit_once: Arc::new(Mutex::new(true)),
        downloads: downloads.clone(),
    };
    sync::connect_and_verify(
        &root,
        "maya@example.com",
        "abcd1234efgh5678",
        &mut setup_mail,
        base,
    )
    .unwrap();
    sync::run_header_scan(&root, &mut setup_mail, base, &zone, false).unwrap();

    // Save initial 30d + Sent choice while state.phase is still "awaiting_choice":
    // save_choice_with_files writes ONLY choice.json (no write_state), yet status/catalog
    // immediately project "steady"/Connected instead of sticking in SettingUp!
    sync::save_choice_with_files(
        &root,
        RangePreset::Last30d,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Sent),
        Some(false),
    )
    .unwrap();
    let snap_before = sync::status_snapshot(&root, &zone).unwrap();
    assert_eq!(snap_before.phase, "steady");

    // Pre-land gm:1 with Names so the next sync enters enrich() with pending.is_empty().
    sync::save_choice_with_files(
        &root,
        RangePreset::Last30d,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Names),
        Some(false),
    )
    .unwrap();
    sync::run_sync_with_hooks(
        &root,
        &mut setup_mail,
        base,
        &zone,
        Default::default(),
        None,
        None,
    )
    .unwrap();
    let rec1 = store::read_landed(&root).unwrap().pop().unwrap();
    let row1: Value = serde_json::from_str(
        std::fs::read_to_string(
            root.join("chronicle")
                .join(&rec1.segment_rel)
                .join("conversation_transcript.jsonl"),
        )
        .unwrap()
        .lines()
        .nth(1)
        .unwrap(),
    )
    .unwrap();
    let sib_id = row1["attachments"][1]["attachment_id"]
        .as_str()
        .unwrap()
        .to_owned();

    // Now enable Sent attachments and start sync in background thread (pending is empty!).
    sync::save_choice_with_files(
        &root,
        RangePreset::Last30d,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Sent),
        Some(false),
    )
    .unwrap();

    let root_bg = root.clone();
    let zone_bg = zone.clone();
    let mut bg_mail = BarrierMail {
        headers: vec![h_recent.clone(), h_older.clone()],
        enter_att: enter.clone(),
        release_att: release.clone(),
        hit_once,
        downloads: downloads.clone(),
    };
    let handle = std::thread::spawn(move || {
        sync::run_sync_with_hooks(
            &root_bg,
            &mut bg_mail,
            base,
            &zone_bg,
            Default::default(),
            None,
            None,
        )
    });

    // Wait until background sync is blocked mid-fetch inside enrich().
    enter.wait();

    // 1. fetching_active stays true through enrich() even when pending.is_empty().
    assert!(store::read_state(&root).unwrap().fetching_active);
    let mid_snap = sync::status_snapshot(&root, &zone).unwrap();
    assert!(mid_snap.sync.active);

    // 2. Concurrent second sync returns EmailError::Busy (sync.lock held for full sync).
    let mut second_mail = BarrierMail {
        headers: vec![h_recent, h_older],
        enter_att: enter,
        release_att: release.clone(),
        hit_once: Arc::new(Mutex::new(true)),
        downloads: downloads.clone(),
    };
    assert!(matches!(
        sync::run_sync_with_hooks(
            &root,
            &mut second_mail,
            base,
            &zone,
            Default::default(),
            None,
            None,
        ),
        Err(EmailError::Busy)
    ));

    // 3. Concurrent save_choice_with_files widening range to All at the SAME timestamp succeeds!
    sync::save_choice_with_files(
        &root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        base,
        &zone,
        Some(AttachmentScope::Sent),
        Some(false),
    )
    .unwrap();

    // 4. Concurrent queue_item on sibling_large.pdf succeeds with 0 SQLite errors and must
    //    NOT be cleared by the in-flight pass's DELETE FROM requests / checked insert!
    crate::attachment_sync::queue_item(&root, &rec1.day, &rec1.segment, &sib_id).unwrap();

    release.wait();
    let report = handle.join().unwrap().unwrap();
    // Outer loop detected the widened range at the same timestamp AND picked up the queued sibling!
    assert_eq!(
        report.landed_messages, 1,
        "older 90d message must land in same sync"
    );
    assert_eq!(store::read_landed(&root).unwrap().len(), 2);
    assert!(
        segment_items::find_raw_attachment(
            &root.join("chronicle").join(&rec1.segment_rel),
            &sib_id
        )
        .is_some(),
        "concurrently queued sibling must be preserved and fetched"
    );
    let final_state = store::read_state(&root).unwrap();
    assert!(!final_state.fetching_active);
    assert!(final_state.file_history_total >= 2);
    assert_eq!(
        final_state.file_history_done,
        final_state.file_history_total
    );
}

#[test]
fn outlook_quote_boundary_requires_the_whole_parent() {
    let html = r#"<div>Start<img src="cid:start"></div><div id="divRplyFwdMsg">From: Lee</div><div>The first part<img src="cid:quote"></div><div>and more</div><div><img src="cid:trailing"></div><div>Later note<img src="cid:later"></div>"#;
    for parent in [None, Some("The first part and still more")] {
        assert!(!crate::html::read(html, parent).text.contains("Later note"));
    }
    let text = crate::html::read(html, Some("The first part and more")).text;
    assert!(text.contains("Later note") && !text.contains("first part"));
    assert!(
        !crate::html::image_regions(html, None)
            .authored
            .contains("later")
    );
    let images = crate::html::image_regions(html, Some("The first part and more"));
    assert!(images.authored.contains("later"));
    assert!(!images.authored.contains("trailing"));
    assert!(!images.authored.contains("quote"));
    assert!(images.authored.contains("start"));
}

#[test]
fn interrupted_rewrite_stays_with_the_installation() {
    check_rewrite_after_change(false);
    check_rewrite_after_change(true);
}

fn check_rewrite_after_change(change_host: bool) {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let msgs = sample_mailbox_messages();
    let tz = denver_tz();
    let now = now_ts();

    // 1. Connect & header scan: 0 body reads, strictly read-only wire log.
    let (stream, handle) = mock_server(msgs.clone()).spawn();
    let mut client =
        ImapClient::from_stream(stream, "maya@example.com", "abcd1234efgh5678").unwrap();
    sync::connect_and_verify(
        root,
        "maya@example.com",
        "abcd 1234 efgh 5678",
        &mut client,
        now,
    )
    .unwrap();
    let scan = sync::run_header_scan(root, &mut client, now, &tz, false).unwrap();
    assert!(scan.complete);
    sync::save_choice(
        root,
        RangePreset::Last30d,
        MessageType::ALL.to_vec(),
        now,
        &tz,
    )
    .unwrap();

    let report = sync::run_sync(root, &mut client, now, &tz, SyncOptions::default()).unwrap();
    assert!(report.landed_messages >= 2);
    let mut landed = store::read_landed(root).unwrap();
    let rec = landed[0].clone();
    let path = root
        .join("chronicle")
        .join(&rec.segment_rel)
        .join("conversation_transcript.jsonl");
    let raw = std::fs::read_to_string(&path).unwrap();
    let another = std::fs::read_to_string(
        root.join("chronicle")
            .join(&landed[1].segment_rel)
            .join("conversation_transcript.jsonl"),
    )
    .unwrap();
    let after = format!(
        "{}\n{}\n",
        raw.lines().next().unwrap(),
        another.lines().nth(1).unwrap()
    );
    crate::reconcile::prepare_rewrite(
        root,
        &rec.segment_rel,
        std::slice::from_ref(&rec.key),
        &[],
        after.as_bytes(),
    )
    .unwrap();
    std::fs::write(&path, &after).unwrap();
    // Neither an unrelated row at these coordinates nor the right message
    // from another run is evidence for clearing its parent or the sent row.
    let mut other = rec.clone();
    other.key = "unrelated".into();
    let mut changed = rec.clone();
    changed.run_id = "email-2".into();
    let identity = store::AccountIdentity::from_meta(&store::read_account(root).unwrap().unwrap());
    let mut decisions = store::read_decisions(root).unwrap();
    for rows in [vec![other.clone()], vec![other, changed]] {
        crate::reconcile::prepare_rewrite(
            root,
            &rec.segment_rel,
            &[],
            &[("parent".into(), rec.key.clone())],
            after.as_bytes(),
        )
        .unwrap();
        let mut local = rows.clone();
        let result = crate::reconcile::reconcile_mailbox_deletions(
            root,
            &mut client,
            &[],
            &Default::default(),
            &identity,
            false,
            now,
            &mut decisions,
            &mut local,
            &|_, _| panic!("unexpected run cleanup"),
        )
        .unwrap();
        assert_eq!(result.stripped_parents, 0);
        assert_eq!(local, rows);
    }
    crate::reconcile::prepare_rewrite(
        root,
        &rec.segment_rel,
        std::slice::from_ref(&rec.key),
        &[],
        after.as_bytes(),
    )
    .unwrap();
    let mut account = store::read_account(root).unwrap().unwrap();
    if change_host {
        account.host = Some("replacement.example.test".into());
    } else {
        account.connected_at = (now + jiff::SignedDuration::from_secs(5)).to_string();
    }
    store::write_account(root, &account).unwrap();
    let identity = store::AccountIdentity::from_meta(&account);
    let mut decisions = store::read_decisions(root).unwrap();
    let cache = crate::cache::HeaderCache::open(&store::header_cache_path(root)).unwrap();
    let db = rusqlite::Connection::open(store::config_dir(root).join("attachment-state.sqlite"))
        .unwrap();
    db.execute(
        "INSERT INTO requests(id,source_key,account) VALUES ('test',?1,?2)",
        rusqlite::params![rec.key, identity.storage_key()],
    )
    .unwrap();
    for pass in 0..2 {
        if pass == 1 {
            let result = crate::reconcile::reconcile_mailbox_deletions(
                root,
                &mut client,
                &[],
                &Default::default(),
                &identity,
                false,
                now,
                &mut decisions,
                &mut landed,
                &|_, _| panic!("unexpected journal change"),
            )
            .unwrap();
            assert_eq!(result.deleted_sent_messages, 0);
        }
        assert!(landed.iter().any(|r| r.key == rec.key));
        assert!(decisions.iter().any(|d| d.key == rec.key));
        assert!(cache.get(&rec.key).unwrap().is_some());
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM requests WHERE id='test' AND source_key=?1",
                [&rec.key],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
    }
    client.logout().unwrap();
    handle.join().unwrap();
}
