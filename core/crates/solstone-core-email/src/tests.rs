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

    // One sync a blip stopped says nothing.
    let once = faulted_sync(EmailError::Unreachable("connection dropped".into()));
    assert_eq!(once.attention_reason, None);
    assert_eq!(once.state, "on");
    assert!(!sync::needs_attention(root));

    // A second in a row says so, and scheduled syncs keep running.
    let twice = faulted_sync(EmailError::Unreachable("connection dropped".into()));
    assert_eq!(twice.attention_reason.as_deref(), Some("unreachable"));
    assert_eq!(twice.state, "needs_attention");
    assert!(sync::needs_attention(root));
    assert!(scheduled_sync_opens());

    // A server that answers but refuses names the sync, not the connection.
    let refused = faulted_sync(EmailError::Protocol("NO [SERVERBUG] try later".into()));
    assert_eq!(refused.attention_reason.as_deref(), Some("sync_incomplete"));
    assert!(scheduled_sync_opens());

    // The next sync that completes clears it.
    let report = sync::run_sync(root, &mut source, now, &tz, SyncOptions::default()).unwrap();
    assert!(report.landed_messages > 0);
    let recovered = sync::status_snapshot(root, &tz).unwrap();
    assert_eq!(recovered.attention_reason, None);
    assert_eq!(recovered.state, "on");
    assert!(!sync::needs_attention(root));
    let _ = source.logout();
    let _ = handle.join();

    // A sync that cannot open the mailbox counts the same way; an owner
    // cancel or a sync already running does not count at all.
    let unreachable = EmailError::Unreachable("no route to host".into());
    sync::record_sync_failure(root, &unreachable).unwrap();
    sync::record_sync_failure(root, &EmailError::Cancelled).unwrap();
    sync::record_sync_failure(root, &EmailError::Busy).unwrap();
    assert_eq!(
        sync::status_snapshot(root, &tz).unwrap().attention_reason,
        None
    );
    sync::record_sync_failure(root, &unreachable).unwrap();
    assert_eq!(
        sync::status_snapshot(root, &tz)
            .unwrap()
            .attention_reason
            .as_deref(),
        Some("unreachable")
    );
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
    use crate::attachment_prepare::{PrepareFailure, PreparedAttachment};
    use crate::choice::AttachmentScope;
    use crate::error::Result;
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Addr, Header, Location, Part};

    struct Mail {
        headers: Vec<Header>,
        downloads: Vec<(String, Vec<u32>)>,
        damaged: bool,
    }
    impl ImapSource for Mail {
        fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
            Ok(vec![MailboxInfo {
                name: "All Mail".into(),
                uid_validity: 1,
                uid_next: self.headers.len() as u32 + 1,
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
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: 1,
                uid_next: self.headers.len() as u32 + 1,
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
            Ok(reqs.iter().map(|_|Some(r#"<p>Here it is <img src="cid:sketch"></p><div class="gmail_signature"><img src="cid:logo"></div>"#.into())).collect())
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
        ],
    );
    let reply = message(3, true, Some("m1@example.com"), vec![body]);
    let mut mail = Mail {
        headers: vec![parent, sent, reply],
        damaged: true,
        downloads: vec![],
    };
    let prepare = |_: &str,
                   mime: &str,
                   bytes: &[u8]|
     -> std::result::Result<PreparedAttachment, PrepareFailure> {
        let image = mime == "image/png";
        Ok(PreparedAttachment {
            kind: if image { "photos" } else { "documents" },
            text: String::from_utf8(bytes.to_vec()).unwrap(),
            partial: false,
            thoughts: usize::from(image),
            preview_jpeg: image.then(|| vec![1, 2, 3]),
        })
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
        sync::run_sync_with_attachments(
            root,
            mail,
            base,
            &zone,
            Default::default(),
            None,
            Some(&prepare),
        )
        .unwrap()
    };
    set(AttachmentScope::Names, false);
    assert_eq!(run(&mut mail).landed_messages, 2);
    assert!(mail.downloads.is_empty());
    let journal_config = root.join("config/journal.json");
    let set_paused = |paused: bool| {
        let mut config: Value =
            serde_json::from_slice(&std::fs::read(&journal_config).unwrap()).unwrap();
        config["timezone"] = "UTC".into();
        config["processing"]["backfill_paused"] = paused.into();
        std::fs::write(&journal_config, serde_json::to_vec(&config).unwrap()).unwrap();
    };
    set_paused(true);
    set(AttachmentScope::Both, false);
    let preview = crate::attachment_sync::preview(
        root,
        &store::read_choice(root).unwrap().unwrap(),
        &store::read_decisions(root).unwrap(),
        false,
    )
    .unwrap();
    assert_eq!(preview.sent.remaining_images, 2);
    assert_eq!(
        preview.sent.remaining_files, 2,
        "inline images count before the message context is available"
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
    assert_eq!(run(&mut mail).landed_messages, 1);
    assert_eq!(mail.downloads, vec![("gm:4".into(), vec![2])]);
    let history = || store::read_state(root).unwrap();
    assert_eq!(
        (history().file_history_done, history().file_history_total),
        (0, 2)
    );
    set_paused(false);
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
    assert!(sync::needs_attention(root));
    assert!(!sync::file_history_needs_owner(root, &history()));
    let mut inventory = solstone_core_system::work_inventory::WorkInventory::default();
    inventory.bands[0].eligible = 1;
    inventory.publish(root).unwrap();
    run(&mut mail);
    assert_eq!(
        mail.downloads.len(),
        1,
        "higher-priority live work waits ahead of historical attachments"
    );
    inventory.bands[0].eligible = 0;
    inventory.publish(root).unwrap();
    let limited = sync::run_sync_with_attachments(
        root,
        &mut mail,
        base,
        &zone,
        SyncOptions {
            attachment_pdf_unavailable: true,
            ..Default::default()
        },
        None,
        Some(&prepare),
    )
    .unwrap();
    assert_eq!(limited.landed_messages, 0);
    assert!(
        mail.downloads
            .iter()
            .all(|(k, p)| k == "gm:4" || (k == "gm:2" && p == &[4]))
    );
    let landed = store::read_landed(root).unwrap();
    let rec = landed.iter().find(|r| r.key == "gm:2").unwrap();
    let segment = root.join("chronicle").join(&rec.segment_rel);
    let read_turn = || {
        let lines = std::fs::read_to_string(segment.join("conversation_transcript.jsonl")).unwrap();
        serde_json::from_str::<Value>(lines.lines().nth(1).unwrap()).unwrap()
    };
    let limited_turn = read_turn();
    assert_eq!(
        limited_turn["attachments"][0]["state"],
        "reader_unavailable"
    );
    assert_eq!(limited_turn["attachments"][2]["state"], "ready");
    assert_eq!(run(&mut mail).landed_messages, 0);
    let row = read_turn();
    let list = row["attachments"].as_array().unwrap();
    assert_eq!(list[0]["name"], list[1]["name"]);
    assert_ne!(list[0]["item_ref"], list[1]["item_ref"]);
    for (index, section) in [(0, 2), (1, 3)] {
        let dir = segment
            .join("items")
            .join(list[index]["item_ref"].as_str().unwrap());
        assert!(
            std::fs::read_to_string(dir.join("document_transcript.md"))
                .unwrap()
                .contains(&format!("gm:2 [{section}]"))
        );
        assert!(!dir.join("original.bin").exists());
    }
    assert_eq!(list[2]["state"], "ready");
    assert_eq!(list[3]["state"], "decorative");
    assert_eq!(list[4]["state"], "failed");
    assert_eq!(list[5]["state"], "unsupported");
    assert_eq!(list[6]["state"], "too_large");
    assert_eq!(list[7]["state"], "over_limit");
    assert!(
        crate::attachment_sync::queue_item(
            root,
            &rec.day,
            &rec.segment,
            list[7]["attachment_id"].as_str().unwrap()
        )
        .is_err()
    );
    assert!(!mail.downloads.iter().any(|(_, p)| p == &[8] || p == &[9]));
    assert_eq!(
        row["reply_to"]["attachments"][0]["sender"],
        "casey@example.com"
    );
    assert_eq!(
        mail.downloads.iter().filter(|(k, _)| k == "gm:1").count(),
        1
    );
    assert!(!mail.downloads.iter().any(|(_, p)| p == &[5] || p == &[7]));
    let progress = sync::status_snapshot(root, &zone)
        .unwrap()
        .file_progress
        .unwrap();
    assert_eq!(
        (progress.estimated_thoughts, progress.actual_thoughts),
        (2, 1),
        "the live photograph arrived after the estimate and belongs outside its comparison"
    );
    assert_eq!(progress.exchanges_done, progress.exchanges_total);
    // Power loss after recording a staged item but before publishing the directory and turn.
    let staged_id = list[0]["item_ref"].as_str().unwrap();
    let item_dir = segment.join("items").join(staged_id);
    std::fs::rename(
        &item_dir,
        segment.join("items").join(format!(".{staged_id}.tmp")),
    )
    .unwrap();
    let recovery_db =
        rusqlite::Connection::open(store::config_dir(root).join("attachment-state.sqlite"))
            .unwrap();
    recovery_db
        .execute("UPDATE items SET installing=1 WHERE id=?1", [staged_id])
        .unwrap();
    recovery_db
        .execute("DELETE FROM checked WHERE key=?1", [&rec.key])
        .unwrap();
    drop(recovery_db);
    let before = mail.downloads.len();
    run(&mut mail);
    assert_eq!(mail.downloads.len(), before);
    assert!(item_dir.join("document_transcript.md").is_file());
    set_paused(true);
    crate::attachment_sync::queue_item(
        root,
        &rec.day,
        &rec.segment,
        list[6]["attachment_id"].as_str().unwrap(),
    )
    .unwrap();
    run(&mut mail);
    assert_eq!(mail.downloads.last().unwrap(), &("gm:2".into(), vec![8]));
    assert_eq!(read_turn()["attachments"][6]["state"], "ready");
    assert_eq!(mail.downloads.len(), before + 1);
    set_paused(false);
    set(AttachmentScope::Both, true);
    mail.damaged = false;
    crate::attachment_sync::queue_item(
        root,
        &rec.day,
        &rec.segment,
        list[4]["attachment_id"].as_str().unwrap(),
    )
    .unwrap();
    run(&mut mail);
    assert_eq!(mail.downloads.len(), before + 2);
    assert_eq!(read_turn()["attachments"][4]["state"], "ready");
    let file_dir = segment
        .join("items")
        .join(list[1]["item_ref"].as_str().unwrap());
    std::fs::remove_dir_all(&file_dir).unwrap();
    set(AttachmentScope::Sent, false);
    run(&mut mail);
    assert!(!file_dir.exists());
    assert_eq!(read_turn()["attachments"][1]["state"], "removed");
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
    let retrieved = segment
        .join("items")
        .join(list[4]["attachment_id"].as_str().unwrap());
    mail.headers.clear();
    sync::disconnect(root, base).unwrap();
    assert_eq!(
        std::fs::read(retrieved.join("original.bin")).unwrap(),
        b"contents for gm:2 [6]"
    );
    assert!(retrieved.join("document_transcript.md").is_file());
    // A mailbox deletion can remove the last landed exchange.
    crate::attachment_sync::enrich(
        root,
        &mut mail,
        "maya@example.com",
        &store::read_choice(root).unwrap().unwrap(),
        &[],
        &[],
        &prepare,
        false,
        None,
    )
    .unwrap();
    assert_eq!(
        (history().file_history_done, history().file_history_total),
        (0, 0)
    );
}

#[test]
fn document_attachments_publish_on_mobile_without_pdf_and_upgrade_cleanly_from_v1_policy() {
    use crate::attachment_prepare::{PrepareFailure, PreparedAttachment};
    use crate::choice::AttachmentScope;
    use crate::error::Result;
    use crate::imap::{MailboxInfo, WireAudit};
    use crate::model::{Addr, Header, Location, Part};

    struct DocMail {
        headers: Vec<Header>,
        downloads: Vec<(String, Vec<u32>)>,
    }
    impl ImapSource for DocMail {
        fn list_mailboxes(&mut self) -> Result<Vec<MailboxInfo>> {
            Ok(vec![MailboxInfo {
                name: "All Mail".into(),
                uid_validity: 1,
                uid_next: self.headers.len() as u32 + 1,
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
            Ok(MailboxInfo {
                name: name.to_owned(),
                uid_validity: 1,
                uid_next: self.headers.len() as u32 + 1,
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
    let prepare = |name: &str,
                   mime: &str,
                   bytes: &[u8]|
     -> std::result::Result<PreparedAttachment, PrepareFailure> {
        if mime == "application/pdf" {
            panic!("PDF reader must not be invoked when pdf_unavailable is true");
        }
        let kind = if name.ends_with(".txt") {
            "notes"
        } else {
            "documents"
        };
        Ok(PreparedAttachment {
            kind,
            text: String::from_utf8(bytes.to_vec()).unwrap(),
            partial: false,
            thoughts: 0,
            preview_jpeg: None,
        })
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

    // 1. Preview with pdf_reader_available = false still counts brief.docx + text files
    //    as remaining_files (3) while keeping pdfs = 1 and remaining_images = 0.
    let preview = crate::attachment_sync::preview(
        root,
        &store::read_choice(root).unwrap().unwrap(),
        &store::read_decisions(root).unwrap(),
        false,
    )
    .unwrap();
    assert_eq!(preview.sent.pdfs, 1);
    assert_eq!(preview.sent.remaining_images, 0);
    assert_eq!(preview.sent.remaining_files, 3);

    // 2. Mobile sync (attachment_pdf_unavailable = true) skips scan.pdf as reader_unavailable
    //    while publishing brief.docx as ready (kind == "documents", thoughts == 0).
    let res = sync::run_sync_with_attachments(
        root,
        &mut mail,
        base,
        &zone,
        SyncOptions {
            attachment_pdf_unavailable: true,
            ..Default::default()
        },
        None,
        Some(&prepare),
    )
    .unwrap();
    assert_eq!(res.landed_messages, 1);
    assert!(
        !mail.downloads.iter().any(|(_, p)| p == &[2]),
        "PDF part must not be fetched when pdf_unavailable = true"
    );
    assert!(mail.downloads.iter().any(|(_, p)| p == &[3]));

    let landed = store::read_landed(root).unwrap();
    let rec = landed.iter().find(|r| r.key == "gm:1").unwrap();
    let segment = root.join("chronicle").join(&rec.segment_rel);
    let transcript_path = segment.join("conversation_transcript.jsonl");
    let read_turn = || {
        let raw = std::fs::read_to_string(&transcript_path).unwrap();
        serde_json::from_str::<Value>(raw.lines().nth(1).unwrap()).unwrap()
    };

    let mobile_turn = read_turn();
    let atts = mobile_turn["attachments"].as_array().unwrap();
    assert_eq!(atts[0]["state"], "reader_unavailable");
    assert_eq!(atts[1]["state"], "ready");
    assert_eq!(atts[1]["kind"], "documents");
    assert_eq!(atts[1]["thoughts"], 0);
    assert_eq!(atts[2]["state"], "ready");
    assert_eq!(atts[3]["state"], "ready");

    // 3. Simulate a pre-upgrade v1 journal state:
    //    - Erase deleted.txt on disk so it becomes a tombstoned "removed" item.
    //    - Remove brief.docx from items table + disk and rewrite its turn row to real v1 shape
    //      ("state": "unsupported", NO "attempted" key).
    //    - Rewrite checked.policy from "v2-..." to "v1-...".
    let docx_id = atts[1]["attachment_id"].as_str().unwrap().to_owned();
    let deleted_id = atts[3]["attachment_id"].as_str().unwrap().to_owned();
    std::fs::remove_dir_all(segment.join("items").join(&docx_id)).unwrap();
    std::fs::remove_dir_all(segment.join("items").join(&deleted_id)).unwrap();
    {
        let raw = std::fs::read_to_string(&transcript_path).unwrap();
        let mut lines: Vec<String> = raw.lines().map(str::to_owned).collect();
        let mut turn: Value = serde_json::from_str(&lines[1]).unwrap();
        let docx_row = turn["attachments"][1].as_object_mut().unwrap();
        docx_row.insert("state".into(), Value::String("unsupported".into()));
        docx_row.remove("attempted");
        docx_row.remove("item_ref");
        docx_row.remove("item_day");
        docx_row.remove("item_segment");
        docx_row.remove("kind");
        docx_row.remove("partial");
        docx_row.remove("thoughts");
        lines[1] = turn.to_string();
        std::fs::write(&transcript_path, format!("{}\n", lines.join("\n"))).unwrap();
    }
    {
        let db =
            rusqlite::Connection::open(store::config_dir(root).join("attachment-state.sqlite"))
                .unwrap();
        db.execute("DELETE FROM items WHERE id=?1", [&docx_id])
            .unwrap();
        db.execute(
            "UPDATE checked SET policy = REPLACE(policy, 'v2-', 'v1-')",
            [],
        )
        .unwrap();
    }

    // 4. Re-running sync upgrades under v2 policy:
    //    - Extracts newly-supported brief.docx (single IMAP fetch for part [3]).
    //    - Performs ZERO IMAP downloads for already-ready note.txt ([4]) or removed deleted.txt ([5]).
    //    - Preserves deleted.txt as "removed" (never resurrects erased items).
    mail.downloads.clear();
    sync::run_sync_with_attachments(
        root,
        &mut mail,
        base,
        &zone,
        SyncOptions {
            attachment_pdf_unavailable: true,
            ..Default::default()
        },
        None,
        Some(&prepare),
    )
    .unwrap();
    assert_eq!(mail.downloads, vec![("gm:1".to_owned(), vec![3])]);

    let upgraded_turn = read_turn();
    let upgraded_atts = upgraded_turn["attachments"].as_array().unwrap();
    assert_eq!(upgraded_atts[0]["state"], "reader_unavailable");
    assert_eq!(upgraded_atts[1]["state"], "ready");
    assert_eq!(upgraded_atts[1]["kind"], "documents");
    assert_eq!(upgraded_atts[1]["thoughts"], 0);
    assert_eq!(upgraded_atts[2]["state"], "ready");
    assert_eq!(upgraded_atts[3]["state"], "removed");
    assert!(
        segment
            .join("items")
            .join(&docx_id)
            .join("document_transcript.md")
            .is_file()
    );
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
fn objectid_and_stalwart_objectid_plus_populate_immutable_oid_keys() {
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
                send(&mut reader, format!("{tag} OK list done\r\n").as_bytes());
            } else if upper.starts_with("EXAMINE ") {
                selected = rest["EXAMINE ".len()..].trim().trim_matches('"').to_owned();
                let (exists, uv, unext) = match selected.as_str() {
                    "Sent" => (2, 10, 5),
                    "Archive" => (1, 20, 5),
                    "Trash" => (1, 30, 5),
                    "Junk" => (1, 40, 5),
                    _ => (0, 50, 1),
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
                        send(&mut reader, b"* 1 FETCH (UID 10 FLAGS (\\Seen))\r\n");
                    }
                    _ => {}
                }
                send(&mut reader, format!("{tag} OK fetch done\r\n").as_bytes());
            } else if upper.starts_with("UID SEARCH HEADER MESSAGE-ID ") {
                let wanted = rest["UID SEARCH HEADER MESSAGE-ID ".len()..]
                    .trim()
                    .trim_matches('"');
                let hit = match (selected.as_str(), wanted) {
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
    let tracked = vec![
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

    let statuses = client.verify_live_messages(&mbs, &tracked, false).unwrap();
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
    assert_eq!(imap_row["attachments"], api_row["attachments"]);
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
fn a_memory_only_computer_leaves_a_sign_in_mailbox_to_the_running_journal() {
    use solstone_core_sign_in_custody::Tier;
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    scan_api(root, parity_mail().api);
    keep_gmail_sign_in(root);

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
    sync::update_password(root, "abcd 1234 efgh 5678", &mut client).unwrap();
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
    sync::disconnect(root, now_ts()).unwrap();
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
    scan_imap(root, parity_mail().imap);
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
}
