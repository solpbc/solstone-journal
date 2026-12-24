// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Messages of every size: which land, which wait, and what waiting leaves behind.

use jiff::tz::TimeZone;
use solstone_core_format::content::segment_items;
use solstone_core_oauth::ssrf::{HttpsAttemptIo, send_with_io};
use tempfile::TempDir;

use super::*;
use crate::attachment_sync;
use crate::choice::AttachmentScope;
use crate::model::{MessageType, RangePreset};
use crate::sync::{self, SyncOptions, SyncReport};

const ACCOUNT: &str = "maya@example.com";
const OVER: usize = MESSAGE_MAX_BYTES + 1;

/// Mail from the owner, newest first by `minute`, with an optional answered
/// message and an optional attached file (`inline` puts it in the HTML).
struct Mail<'a> {
    id: &'a str,
    minute: u32,
    from: &'a str,
    text: String,
    answers: Option<&'a str>,
    file: Option<(&'a [u8], bool)>,
}

fn mail<'a>(id: &'a str, minute: u32) -> Mail<'a> {
    Mail {
        id,
        minute,
        from: ACCOUNT,
        text: format!("Note {id}."),
        answers: None,
        file: None,
    }
}

fn fixture(mail: &Mail<'_>) -> GmailFixture {
    let Mail {
        id, minute, from, ..
    } = mail;
    let to = if *from == ACCOUNT {
        "casey@example.com"
    } else {
        ACCOUNT
    };
    let mut raw = format!(
        "Message-ID: <{id}@example.com>\r\nFrom: {from}\r\nTo: {to}\r\n\
         Date: Wed, 18 Nov 2026 10:{minute:02}:00 -0700\r\nSubject: Note {id}\r\n"
    );
    if let Some(parent) = mail.answers {
        raw.push_str(&format!(
            "In-Reply-To: <{parent}@example.com>\r\nReferences: <{parent}@example.com>\r\n"
        ));
    }
    match mail.file {
        None => raw.push_str(&format!(
            "Content-Type: text/plain; charset=utf-8\r\n\r\n{}\r\n",
            mail.text
        )),
        Some((bytes, inline)) => {
            let encoded = solstone_core_oauth::base64_url_no_pad(bytes)
                .replace('-', "+")
                .replace('_', "/");
            let padded = format!("{encoded}{}", "=".repeat((4 - encoded.len() % 4) % 4));
            let (mixed, kind, name, place, cid) = if inline {
                (
                    "related",
                    "image/png",
                    "photo.png",
                    "inline",
                    "Content-ID: <photo@example.com>\r\n",
                )
            } else {
                ("mixed", "application/pdf", "a.pdf", "attachment", "")
            };
            raw.push_str(&format!(
                "MIME-Version: 1.0\r\nContent-Type: multipart/{mixed}; boundary=\"b\"\r\n\r\n\
                 --b\r\nContent-Type: text/html; charset=utf-8\r\n\r\n\
                 <p>{} <img src=\"cid:photo@example.com\"></p>\r\n\
                 --b\r\nContent-Type: {kind}; name=\"{name}\"\r\n\
                 Content-Disposition: {place}; filename=\"{name}\"\r\n\
                 {cid}Content-Transfer-Encoding: base64\r\n\r\n{padded}\r\n--b--\r\n",
                mail.text
            ));
        }
    }
    GmailFixture {
        hex_id: msgid_hex(id).unwrap(),
        thread_hex: "aa".into(),
        label_ids: vec![if *from == ACCOUNT { "SENT" } else { "INBOX" }.into()],
        internal_ms: format!("2026-11-18T10:{minute:02}:00-07:00")
            .parse::<Timestamp>()
            .unwrap()
            .as_millisecond(),
        raw,
        place: "all",
    }
}

struct Gmail {
    dir: TempDir,
    reader: GmailApiSource<ScriptedHttp, MemoryGmailTokenStore>,
    now: Timestamp,
}

impl Gmail {
    fn new(messages: &[Mail<'_>], files: AttachmentScope) -> Self {
        let dir = TempDir::new().unwrap();
        let now = "2026-12-01T12:00:00Z".parse().unwrap();
        let fixtures = messages.iter().map(fixture).collect();
        let mut reader = open_fixture(dir.path(), ACCOUNT, fixtures).unwrap();
        let cfg = ImapConnectionConfig::gmail_api(ACCOUNT).unwrap();
        sync::connect_and_verify_config(dir.path(), &cfg, &mut reader, now).unwrap();
        sync::run_header_scan(dir.path(), &mut reader, now, &TimeZone::UTC, false).unwrap();
        let mut gmail = Self { dir, reader, now };
        gmail.choose(files);
        gmail
    }

    fn choose(&mut self, files: AttachmentScope) {
        sync::save_choice_with_files(
            self.dir.path(),
            RangePreset::All,
            MessageType::ALL.to_vec(),
            self.now,
            &TimeZone::UTC,
            Some(files),
            Some(false),
        )
        .unwrap();
    }

    fn sync(&mut self) -> Result<SyncReport> {
        self.reader.http.urls.lock().unwrap().clear();
        sync::run_sync(
            self.dir.path(),
            &mut self.reader,
            self.now,
            &TimeZone::UTC,
            SyncOptions::default(),
        )
    }

    fn trouble(&self) -> std::sync::MutexGuard<'_, ScriptedTrouble> {
        self.reader.http.trouble.lock().unwrap()
    }

    fn raw_reads(&self, id: &str) -> usize {
        let path = format!("/messages/{}?format=raw", msgid_hex(id).unwrap());
        let urls = self.reader.http.urls.lock().unwrap();
        urls.iter().filter(|url| url.ends_with(&path)).count()
    }

    /// Every landed row by message id.
    fn landed(&self) -> Vec<(String, Value)> {
        let mut rows = Vec::new();
        let mut segments: Vec<String> = store::read_landed(self.dir.path())
            .unwrap()
            .into_iter()
            .map(|r| r.segment_rel)
            .collect();
        segments.sort();
        segments.dedup();
        for segment in segments {
            let path = self.dir.path().join("chronicle").join(segment);
            let text = std::fs::read_to_string(path.join("conversation_transcript.jsonl")).unwrap();
            for line in text.lines().skip(1) {
                let row: Value = serde_json::from_str(line).unwrap();
                let key = row.pointer("/email/key").and_then(Value::as_str).unwrap();
                rows.push((key.replace("gm:", ""), row));
            }
        }
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    }

    fn landed_ids(&self) -> Vec<String> {
        self.landed().into_iter().map(|(id, _)| id).collect()
    }

    /// The first landed file: its day, segment, id, state and whether its bytes are here.
    fn file(&self) -> (String, String, String, String, bool) {
        let rec = store::read_landed(self.dir.path()).unwrap().remove(0);
        let (_, row) = self.landed().remove(0);
        let file = &row["attachments"][0];
        let id = file["attachment_id"].as_str().unwrap().to_owned();
        let state = segment_items::derive_attachment_state(
            self.dir.path(),
            &rec.day,
            &rec.segment,
            file,
            None,
        );
        let segment = self.dir.path().join("chronicle").join(&rec.segment_rel);
        let here = segment_items::find_raw_attachment(&segment, &id).is_some();
        let state = state["state"].as_str().unwrap_or_default().to_owned();
        (rec.day, rec.segment, id, state, here)
    }
}

#[test]
fn an_ordinary_message_over_the_generic_limit_lands() {
    let mut long = mail("1001", 1);
    long.text = "Fifty kilobytes. ".repeat(3_100);
    assert!(long.text.len() > 50 * 1024);
    let mut gmail = Gmail::new(&[long], AttachmentScope::Names);
    let report = gmail.sync().unwrap();
    assert_eq!(report.landed_messages, 1);
    assert_eq!(gmail.landed_ids(), ["1001"]);
}

#[test]
fn oversized_mail_waits_alone_and_lands_whole_once_it_can_be_read() {
    let mut long = mail("1002", 2);
    long.text = "Fifty kilobytes. ".repeat(3_100);
    let mut asked = mail("1004", 4);
    asked.from = "casey@example.com";
    let mut reply = mail("1005", 5);
    reply.answers = Some("1004");
    let messages = [mail("1001", 1), long, mail("1003", 3), asked, reply];
    let mut gmail = Gmail::new(&messages, AttachmentScope::Names);
    for id in ["1003", "1004"] {
        gmail
            .trouble()
            .raw_bytes
            .insert(msgid_hex(id).unwrap(), OVER);
    }

    for landed_now in [2, 0] {
        let report = gmail.sync().unwrap();
        assert_eq!(report.landed_messages, landed_now);
        assert_eq!(report.left_out_in_mailbox, 2);
        assert_eq!(report.missing_in_mailbox, 0);
        assert_eq!(gmail.raw_reads("1003"), 1);
        assert_eq!(gmail.raw_reads("1004"), 1);
        assert_eq!(gmail.landed_ids(), ["1001", "1002"]);
    }

    gmail.trouble().raw_bytes.clear();
    let report = gmail.sync().unwrap();
    assert_eq!(report.landed_messages, 2);
    assert_eq!(report.left_out_in_mailbox, 0);
    let landed = gmail.landed();
    let ids: Vec<_> = landed.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(ids, ["1001", "1002", "1003", "1005"]);
    assert_eq!(landed[3].1["reply_to"]["text"], "Note 1004.");
}

#[test]
fn a_message_that_never_arrives_whole_waits_alone() {
    for err in [SsrfFetchError::Deadline, SsrfFetchError::MalformedResponse] {
        let messages = [mail("1001", 1), mail("1002", 2), mail("1003", 3)];
        let mut gmail = Gmail::new(&messages, AttachmentScope::Names);
        let broken = msgid_hex("1003").unwrap();
        gmail.trouble().broken.insert(broken.clone(), err);
        let report = gmail.sync().unwrap();
        assert_eq!(report.landed_messages, 2);
        assert_eq!(report.left_out_in_mailbox, 1);
        assert_eq!(report.missing_in_mailbox, 0);
        assert_eq!(gmail.raw_reads("1003"), 1);
        assert!(matches!(
            gmail.reader.fetch_message(&broken),
            Err(EmailError::MessageIncomplete)
        ));
        gmail.trouble().broken.clear();
        assert_eq!(gmail.sync().unwrap().landed_messages, 1);
        assert_eq!(gmail.landed_ids(), ["1001", "1002", "1003"]);
    }
}

#[test]
fn a_message_in_the_trash_is_gone_even_if_it_never_arrives_whole() {
    let mut gmail = Gmail::new(&[mail("1001", 1)], AttachmentScope::Names);
    let id = msgid_hex("1001").unwrap();
    gmail.reader.http.fixtures[0].label_ids = vec!["TRASH".into()];
    gmail
        .trouble()
        .broken
        .insert(id.clone(), SsrfFetchError::Deadline);
    assert!(gmail.reader.fetch_message(&id).unwrap().is_none());
    assert!(gmail.reader.left_out.is_empty());
}

#[cfg(feature = "full-tests")]
#[test]
fn a_lost_link_stops_the_check_and_blames_no_message() {
    let mut gmail = Gmail::new(&[mail("1001", 1)], AttachmentScope::Names);
    gmail.trouble().offline = true;
    assert!(matches!(gmail.sync(), Err(EmailError::Unreachable(_))));
    assert!(gmail.reader.left_out.is_empty());
    gmail.trouble().offline = false;
    assert_eq!(gmail.sync().unwrap().landed_messages, 1);
}

#[cfg(feature = "full-tests")]
#[test]
fn a_raw_read_that_fails_once_is_tried_again() {
    let mut gmail = Gmail::new(&[mail("1001", 1)], AttachmentScope::Names);
    gmail.trouble().raw_statuses = vec![503];
    assert_eq!(gmail.sync().unwrap().landed_messages, 1);
    assert_eq!(gmail.raw_reads("1001"), 2);
}

#[test]
fn both_reads_around_a_renewal_have_the_same_limits_and_report_the_same_size() {
    let id = msgid_hex("1001").unwrap();
    for renewed in [false, true] {
        let gmail = Gmail::new(&[mail("1001", 1)], AttachmentScope::Names);
        gmail.trouble().raw_bytes.insert(id.clone(), OVER);
        if renewed {
            gmail.trouble().raw_statuses = vec![401];
        }
        let mut reader = gmail.reader;
        assert!(matches!(
            reader.fetch_message(&id),
            Err(EmailError::MessageTooLarge)
        ));
        let limits = reader.http.raw_limits.lock().unwrap().clone();
        assert_eq!(limits.len(), 1 + usize::from(renewed));
        assert!(
            limits
                .iter()
                .all(|limit| *limit == (MESSAGE_MAX_BYTES, RAW_MESSAGE_TIMEOUT))
        );
    }
}

#[test]
fn an_oversized_token_reply_is_not_an_oversized_message() {
    struct Capped;
    impl OAuthHttpClient for Capped {
        fn send(&self, _: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            Err(SsrfFetchError::BodyCap)
        }
    }
    for (request, too_large) in [
        (token_refresh_request(&client(), "refresh"), false),
        (gmail_get("/gmail/v1/users/me/profile", "token"), false),
        (
            message_get("/gmail/v1/users/me/messages/a1?format=raw", "token"),
            true,
        ),
    ] {
        let err = send_with_backoff(&Capped, &mut WireAudit::default(), request, |_| {
            panic!("waited to repeat an oversized reply")
        })
        .unwrap_err();
        assert_eq!(matches!(err, EmailError::MessageTooLarge), too_large);
        assert_eq!(matches!(err, EmailError::Unreachable(_)), !too_large);
    }
}

/// The real HTTP client reading one canned reply.
struct Wire(String);

struct WireStream(std::io::Cursor<Vec<u8>>);

impl std::io::Read for WireStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl std::io::Write for WireStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl HttpsAttemptIo for &Wire {
    type Stream = WireStream;

    fn resolve(&mut self, _: &str, port: u16) -> std::io::Result<Vec<std::net::SocketAddr>> {
        Ok(vec![([8, 8, 8, 8], port).into()])
    }

    fn connect_tls(
        &mut self,
        _: std::net::SocketAddr,
        _: &str,
        _: Duration,
        _: Duration,
    ) -> std::result::Result<WireStream, SsrfFetchError> {
        Ok(WireStream(std::io::Cursor::new(self.0.clone().into())))
    }
}

impl OAuthHttpClient for Wire {
    fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
        send_with_io(request, &mut &*self)
    }
}

#[test]
fn the_real_client_tells_an_oversized_message_from_an_incomplete_one() {
    let sized = |bytes: usize| format!("HTTP/1.1 200 OK\r\nContent-Length: {bytes}\r\n\r\n");
    let chunked = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n";
    for (reply, too_large) in [
        (sized(OVER), true),
        (format!("{chunked}{OVER:x}\r\n"), true),
        // The client allows only so much chunk framing, however small the body.
        (
            format!("{chunked}{}0\r\n\r\n", "1\r\na\r\n".repeat(5_000)),
            false,
        ),
        (format!("{}cut off", sized(100)), false),
    ] {
        let request = message_get("/gmail/v1/users/me/messages/a1?format=raw", "token");
        let err = send_with_backoff(&Wire(reply), &mut WireAudit::default(), request, |_| {
            panic!("waited to repeat a reply that was too large or cut off")
        })
        .unwrap_err();
        assert_eq!(matches!(err, EmailError::MessageTooLarge), too_large);
        assert_eq!(matches!(err, EmailError::MessageIncomplete), !too_large);
    }
}

#[test]
fn a_message_with_very_many_recipients_does_not_stop_the_scan() {
    let mut fixture = fixture(&mail("1001", 1));
    let many: String = (0..3_000)
        .map(|n| format!("person{n}@example.com, "))
        .collect();
    fixture.raw = fixture.raw.replace(
        "Subject:",
        &format!("Cc: {many}last@example.com\r\nSubject:"),
    );
    let dir = TempDir::new().unwrap();
    let mut reader = open_fixture(dir.path(), ACCOUNT, vec![fixture]).unwrap();
    let mailbox = reader.list_mailboxes().unwrap().remove(0);
    let headers = reader.scan_page(&mailbox, 1, mailbox.uid_next - 1).unwrap();
    assert_eq!(headers.len(), 1);
}

#[test]
fn a_chosen_file_in_an_oversized_message_can_be_chosen_again() {
    let mut with_file = mail("1001", 1);
    with_file.file = Some((b"%PDF-1.4 a file!", false));
    let mut gmail = Gmail::new(&[with_file], AttachmentScope::Names);
    gmail.sync().unwrap();
    let (day, segment, id, _, here) = gmail.file();
    assert!(!here);
    let hex = msgid_hex("1001").unwrap();
    gmail.trouble().raw_bytes.insert(hex, OVER);
    attachment_sync::queue_item(gmail.dir.path(), &day, &segment, &id).unwrap();
    gmail.sync().unwrap();
    assert_eq!(gmail.file().3, "too_large");
    gmail.sync().unwrap();
    assert_eq!(gmail.raw_reads("1001"), 0, "the request was not finished");

    gmail.trouble().raw_bytes.clear();
    attachment_sync::queue_item(gmail.dir.path(), &day, &segment, &id).unwrap();
    gmail.sync().unwrap();
    assert!(gmail.file().4);
}

#[test]
fn a_file_in_a_message_that_never_arrives_whole_is_brought_in_later() {
    let mut with_file = mail("1001", 1);
    with_file.file = Some((b"%PDF-1.4 a file!", false));
    let mut gmail = Gmail::new(&[with_file], AttachmentScope::Names);
    gmail.sync().unwrap();
    let before = gmail.file().3;
    gmail.choose(AttachmentScope::Both);
    gmail.trouble().broken.insert(
        msgid_hex("1001").unwrap(),
        SsrfFetchError::MalformedResponse,
    );
    gmail.sync().unwrap();
    assert_eq!(gmail.raw_reads("1001"), 1);
    assert_eq!((gmail.file().3, gmail.file().4), (before, false));
    gmail.trouble().broken.clear();
    gmail.sync().unwrap();
    assert!(gmail.file().4);
}

#[test]
fn a_small_file_in_a_large_message_is_read() {
    let mut with_file = mail("1001", 1);
    with_file.file = Some((b"%PDF-1.4 a file!", false));
    with_file.text = "A long story. ".repeat(200);
    let gmail = Gmail::new(&[with_file], AttachmentScope::Names);
    let mut reader = gmail.reader;
    let mailbox = reader.list_mailboxes().unwrap().remove(0);
    let header = reader.scan_page(&mailbox, 1, 1).unwrap().remove(0);
    let part = &header.tree.children[1];
    let read = |reader: &mut GmailApiSource<_, _>, limit| {
        reader.fetch_attachment(&header, part, limit, limit)
    };
    assert_eq!(
        read(&mut reader, 1024).unwrap().unwrap(),
        b"%PDF-1.4 a file!"
    );
    assert!(matches!(
        read(&mut reader, 8),
        Err(EmailError::InvalidInput(_))
    ));
}

#[test]
fn an_older_inline_file_stays_pending_while_its_message_is_too_large() {
    for by_hand in [false, true] {
        let mut with_photo = mail("1001", 1);
        with_photo.file = Some((b"\x89PNG a photo", true));
        let mut gmail = Gmail::new(&[with_photo], AttachmentScope::Names);
        gmail.sync().unwrap();
        let rec = store::read_landed(gmail.dir.path()).unwrap().remove(0);
        let transcript = gmail
            .dir
            .path()
            .join("chronicle")
            .join(&rec.segment_rel)
            .join("conversation_transcript.jsonl");
        // An older row didn't say what the file was for, so the message is read again.
        let text = std::fs::read_to_string(&transcript).unwrap();
        let context = r#""inline_context":"authored","#;
        assert!(text.contains(context));
        std::fs::write(&transcript, text.replace(context, "")).unwrap();
        let (day, segment, id, before, _) = gmail.file();
        gmail.choose(AttachmentScope::Both);
        gmail
            .trouble()
            .raw_bytes
            .insert(msgid_hex("1001").unwrap(), OVER);
        gmail.sync().unwrap();
        assert_eq!(gmail.raw_reads("1001"), 1);
        assert_eq!((gmail.file().3, gmail.file().4), (before, false));

        // Choosing it by hand says why it can't come in, and ends the request.
        if by_hand {
            attachment_sync::queue_item(gmail.dir.path(), &day, &segment, &id).unwrap();
            gmail.sync().unwrap();
            assert_eq!(gmail.file().3, "too_large");
            gmail.sync().unwrap();
            assert_eq!(gmail.raw_reads("1001"), 0, "the request was not finished");
        }
        gmail.trouble().raw_bytes.clear();
        if by_hand {
            attachment_sync::queue_item(gmail.dir.path(), &day, &segment, &id).unwrap();
        }
        gmail.sync().unwrap();
        assert!(gmail.file().4);
    }
}

#[test]
fn a_cancel_stops_between_messages() {
    let gmail = Gmail::new(&[mail("1001", 1)], AttachmentScope::Names);
    let mut reader = gmail.reader;
    let mailbox = reader.list_mailboxes().unwrap().remove(0);
    let header = reader.scan_page(&mailbox, 1, 1).unwrap().remove(0);
    store::request_cancel(gmail.dir.path()).unwrap();
    assert!(matches!(
        reader.fetch_texts(&[(&header, &header.tree)]),
        Err(EmailError::Cancelled)
    ));
    assert!(reader.http.raw_limits.lock().unwrap().is_empty());
}

#[test]
fn the_raw_cache_stays_within_its_limit_and_serves_the_latest() {
    let mut cache = RawCache::default();
    for (id, len) in [("a", 40), ("b", 50), ("c", 30), ("d", 80), ("e", 100)] {
        assert_eq!(cache.keep(id, vec![0; len], 100).len(), len);
        let held: usize = cache.messages.values().map(|raw| raw.len()).sum();
        assert_eq!(cache.bytes, held);
        assert!(held <= 100);
        assert_eq!(cache.messages[id].len(), len);
    }
    assert_eq!(cache.messages.len(), 1);
}
