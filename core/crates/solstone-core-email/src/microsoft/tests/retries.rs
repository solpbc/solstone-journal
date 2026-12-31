// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the Graph reader asks for again, how often, and what it leaves alone.

use super::*;
use crate::sync::MailboxConnection;

const ACCOUNT: &str = "maya@outlook.com";
const SUBJECT: &str = "sub-retries";
const LIST: &str = "/v1.0/me/messages?$select=";
const CHECK: &str = "?$select=id,parentFolderId";
const FOREVER: usize = usize::MAX;
const HOUR: i64 = 60 * 60;

fn seconds(sleeper: &RecordingSleeper) -> Vec<u64> {
    let sleeps = sleeper.sleeps.lock().unwrap();
    sleeps.iter().map(Duration::as_secs).collect()
}

fn sent(id: &str) -> MockGraphMessage {
    MockGraphMessage::new(
        id,
        "F-SENT",
        ACCOUNT,
        "alex@example.com",
        "A note",
        "<p>Hello</p>",
    )
}

fn file(id: &str, cid: Option<&str>) -> MockAttachment {
    MockAttachment {
        id: id.into(),
        odata_type: "#microsoft.graph.fileAttachment".into(),
        name: if cid.is_some() { "photo.png" } else { "a.pdf" }.into(),
        content_type: if cid.is_some() {
            "image/png"
        } else {
            "application/pdf"
        }
        .into(),
        size: 16,
        is_inline: cid.is_some(),
        content_id: cid.map(str::to_owned),
        bytes: b"%PDF-1.4 a file!".to_vec(),
        force_body_cap_when_limit_below: None,
    }
}

struct Outlook {
    dir: TempDir,
    http: MockGraphHttp,
    sleeper: RecordingSleeper,
    start: Timestamp,
    opened: Arc<Mutex<usize>>,
}

impl Outlook {
    /// A connected mailbox with a saved choice and nothing landed yet.
    fn new(messages: Vec<MockGraphMessage>) -> Self {
        let mut state = MockGraphState::standard(ACCOUNT);
        state.messages = messages;
        let outlook = Self {
            dir: TempDir::new().unwrap(),
            http: MockGraphHttp::new(state),
            sleeper: RecordingSleeper::default(),
            start: Timestamp::from_second(1_796_900_000).unwrap(),
            opened: Arc::default(),
        };
        let cfg = ImapConnectionConfig::microsoft_graph(ACCOUNT, SUBJECT).unwrap();
        let mut source = outlook.open();
        sync::connect_and_verify_config(outlook.root(), &cfg, &mut source, outlook.start).unwrap();
        outlook.choose(AttachmentScope::Both);
        outlook.http.clear_requests();
        outlook
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn choose(&self, files: AttachmentScope) {
        sync::run_header_scan(
            self.root(),
            &mut self.open(),
            self.start,
            &TimeZone::UTC,
            false,
        )
        .unwrap();
        sync::save_choice_with_files(
            self.root(),
            RangePreset::All,
            MessageType::ALL.to_vec(),
            self.start,
            &TimeZone::UTC,
            Some(files),
            Some(false),
        )
        .unwrap();
    }

    fn open(&self) -> MicrosoftGraphSource<MockGraphHttp, MemoryMicrosoftTokenStore> {
        open_mock_source(
            self.root(),
            self.http.clone(),
            ACCOUNT,
            SUBJECT,
            self.sleeper.clone(),
        )
    }

    /// One sync the way the page and the scheduled command run it.
    fn sync_with(
        &self,
        preopened: Option<Box<dyn ImapSource + Send>>,
        now: Timestamp,
    ) -> Result<sync::SyncReport> {
        let hook = |r: &Path, plan: &crate::reconcile::MailboxDeletionPlan| {
            test_apply_mailbox_deletions(r, plan)
        };
        MailboxConnection::current(self.root()).unwrap().run(
            self.root(),
            preopened,
            |_| {
                *self.opened.lock().unwrap() += 1;
                Ok(Box::new(self.open()) as Box<dyn ImapSource + Send>)
            },
            Duration::ZERO,
            |_| {},
            |client| {
                sync::run_sync_with_hooks(
                    self.root(),
                    client,
                    now,
                    &TimeZone::UTC,
                    SyncOptions {
                        lock_held: true,
                        ..SyncOptions::default()
                    },
                    None,
                    Some(&hook),
                )
            },
        )
    }

    fn sync(&self) -> Result<sync::SyncReport> {
        self.sync_with(None, self.start)
    }

    fn sync_after(&self, seconds: i64) -> Result<sync::SyncReport> {
        self.sync_with(None, self.start + jiff::SignedDuration::from_secs(seconds))
    }

    fn fail(&self, path: &'static str, tail: &'static str, left: usize, fault: Fault) {
        self.http.state.lock().unwrap().faults.push(ScriptedFault {
            path,
            tail,
            left,
            fault,
        });
    }

    fn heal(&self) {
        self.http.state.lock().unwrap().faults.clear();
        self.http.clear_requests();
        self.sleeper.sleeps.lock().unwrap().clear();
    }

    fn asked(&self, path: &str, tail: &str) -> usize {
        self.http
            .requests()
            .iter()
            .filter(|r| r.url.contains(path) && r.url.ends_with(tail))
            .count()
    }

    fn landed(&self) -> Vec<String> {
        let mut keys: Vec<String> = store::read_landed(self.root())
            .unwrap()
            .into_iter()
            .filter(|r| self.root().join("chronicle").join(&r.segment_rel).is_dir())
            .map(|r| r.key.replace("oid:", ""))
            .collect();
        keys.sort();
        keys
    }

    fn vanish(&self, ids: &[&str]) {
        let mut state = self.http.state.lock().unwrap();
        state.messages.retain(|m| !ids.contains(&m.id.as_str()));
    }

    /// The first saved message's row, and the raw bytes of its first file.
    fn first_row(&self) -> (PathBuf, Value) {
        let landed = store::read_landed(self.root()).unwrap();
        let segment = self.root().join("chronicle").join(&landed[0].segment_rel);
        let text = fs::read_to_string(segment.join("conversation_transcript.jsonl")).unwrap();
        let row = serde_json::from_str(text.lines().nth(1).unwrap()).unwrap();
        (segment, row)
    }

    fn has_file(&self) -> bool {
        let (segment, row) = self.first_row();
        row["attachments"][0]["attachment_id"]
            .as_str()
            .is_some_and(|id| segment_items::find_raw_attachment(&segment, id).is_some())
    }
}

#[test]
fn a_refused_list_is_asked_four_times_and_the_reader_is_not_reopened() {
    for (fault, waits) in [
        (Fault::SlowDown("2"), vec![2, 2, 2]),
        (Fault::Status(503), vec![1, 2, 4]),
        (Fault::Drop, vec![2, 4, 6]),
    ] {
        for preopened in [false, true] {
            let outlook = Outlook::new(vec![sent("IMM-1")]);
            outlook.sync().unwrap();
            outlook.heal();
            *outlook.opened.lock().unwrap() = 0;
            outlook.fail(LIST, "", FOREVER, fault);

            let source = preopened.then(|| Box::new(outlook.open()) as Box<dyn ImapSource + Send>);
            let err = outlook.sync_with(source, outlook.start).unwrap_err();

            match fault {
                Fault::SlowDown(_) => assert!(matches!(err, EmailError::RateLimited(_))),
                _ => assert!(matches!(err, EmailError::Unreachable(_))),
            }
            assert_eq!(outlook.asked(LIST, ""), 4);
            assert_eq!(seconds(&outlook.sleeper), waits);
            assert_eq!(*outlook.opened.lock().unwrap(), usize::from(!preopened));
            assert_eq!(outlook.landed(), ["IMM-1"]);
        }
    }
}

#[test]
fn a_dropped_link_recovers_at_every_kind_of_request() {
    // (what the URL holds, how it ends, whether giving up stops the whole check)
    for (path, tail, stops) in [
        ("/mailFolders/drafts", "", true),
        (LIST, "", true),
        ("/messages/IMM-1", "%29", true),
        ("/messages/IMM-1", "$select=id,body,parentFolderId", true),
        ("/messages/IMM-1", CHECK, false),
        ("/messages/IMM-1", "/$value", false),
    ] {
        let mut message = sent("IMM-1");
        message.has_attachments = true;
        message.attachments.push(file("ATT-1", None));

        // A header is read once, so its case starts from an empty header index.
        let fresh = || {
            let outlook = Outlook::new(vec![message.clone()]);
            let _ = fs::remove_file(store::header_cache_path(outlook.root()));
            outlook
        };
        let outlook = fresh();
        outlook.fail(path, tail, 3, Fault::Drop);
        assert_eq!(outlook.sync().unwrap().landed_messages, 1, "{path} {tail}");
        assert!(outlook.has_file(), "{path} {tail}");
        assert_eq!(outlook.asked(path, tail), 4, "{path} {tail}");
        assert_eq!(seconds(&outlook.sleeper), [2, 4, 6], "{path} {tail}");
        assert_eq!(*outlook.opened.lock().unwrap(), 1);

        let outlook = fresh();
        outlook.fail(path, tail, FOREVER, Fault::Drop);
        assert_eq!(outlook.sync().is_err(), stops, "{path} {tail}");
        assert_eq!(outlook.asked(path, tail), 4, "{path} {tail}");
        assert_eq!(*outlook.opened.lock().unwrap(), 1);
        assert!(stops || !outlook.has_file(), "{path} {tail}");

        // Giving up settled nothing.
        outlook.heal();
        outlook.sync().unwrap();
        assert!(outlook.has_file(), "{path} {tail}");
    }
}

#[test]
fn slowdowns_and_dropped_links_have_separate_retries() {
    let outlook = Outlook::new(vec![sent("IMM-1")]);
    for fault in [
        Fault::Status(429),
        Fault::Drop,
        Fault::Status(503),
        Fault::Status(500),
        Fault::SlowDown("7"),
        Fault::Status(408),
    ] {
        outlook.fail(LIST, "", 1, fault);
    }
    outlook.open().list_mailboxes().unwrap();
    assert_eq!(outlook.asked(LIST, ""), 7);
    assert_eq!(seconds(&outlook.sleeper), [1, 2, 2, 4, 7, 6]);

    outlook.heal();
    outlook.fail(LIST, "", 2, Fault::Drop);
    outlook.fail(LIST, "", FOREVER, Fault::Status(429));
    let err = outlook.open().list_mailboxes().unwrap_err();
    assert!(matches!(err, EmailError::RateLimited(_)));
    assert_eq!(outlook.asked(LIST, ""), 6);
}

#[test]
fn retry_after_counts_only_as_a_number_and_within_limits() {
    let outlook = Outlook::new(vec![]);
    for (after, waited) in [("0", 1), ("9999", 30), ("Thu, 24 Dec 2026 10:00:00 GMT", 1)] {
        outlook.heal();
        outlook.fail(LIST, "", 1, Fault::SlowDown(after));
        outlook.open().list_mailboxes().unwrap();
        assert_eq!(seconds(&outlook.sleeper), [waited], "{after}");
    }
}

#[test]
fn a_renewal_that_drops_is_tried_again_and_a_second_refusal_stops() {
    let outlook = Outlook::new(vec![]);
    outlook.fail(LIST, "", 1, Fault::Status(401));
    outlook.fail(TOKEN_URL, "", 2, Fault::Drop);
    outlook.open().list_mailboxes().unwrap();
    assert_eq!(outlook.asked(LIST, ""), 2);
    assert_eq!(outlook.asked(TOKEN_URL, ""), 3);

    outlook.heal();
    outlook.fail(LIST, "", 1, Fault::Status(401));
    outlook.fail(TOKEN_URL, "", FOREVER, Fault::Status(429));
    let err = outlook.open().list_mailboxes().unwrap_err();
    assert!(matches!(err, EmailError::RateLimited(_)));
    assert_eq!(outlook.asked(TOKEN_URL, ""), 4);
    assert_eq!(seconds(&outlook.sleeper), [1, 2, 4]);

    outlook.heal();
    outlook.fail(LIST, "", FOREVER, Fault::Status(401));
    let err = outlook.open().list_mailboxes().unwrap_err();
    assert!(matches!(err, EmailError::MicrosoftSignInStopped));
    assert_eq!(outlook.asked(LIST, ""), 2);
}

#[test]
fn a_listing_that_fails_on_its_second_page_forgets_and_removes_nothing() {
    let outlook = Outlook::new(vec![sent("IMM-1"), sent("IMM-2")]);
    outlook.sync().unwrap();
    let ids = || fs::read(uid_map_path(outlook.root())).unwrap();
    let before = ids();
    outlook.vanish(&["IMM-2"]);
    outlook.heal();
    outlook.http.state.lock().unwrap().inject_hijacked_next_link = Some(
        "https://graph.microsoft.com/v1.0/me/messages?$select=id,parentFolderId&$skiptoken=2"
            .into(),
    );
    outlook.fail("$skiptoken=2", "", FOREVER, Fault::Drop);
    outlook.sync().unwrap_err();
    assert_eq!(outlook.asked("$skiptoken=2", ""), 4);
    assert_eq!(ids(), before);
    assert_eq!(outlook.landed(), ["IMM-1", "IMM-2"]);
}

#[test]
fn an_outage_ends_the_deletion_checks_after_six_requests() {
    let ids = ["IMM-1", "IMM-2", "IMM-3", "IMM-4", "IMM-5", "IMM-6"];
    let outlook = Outlook::new(ids.iter().map(|id| sent(id)).collect());
    outlook.sync().unwrap();
    outlook.vanish(&ids[..5]);
    for fault in [Fault::Status(429), Fault::Status(503), Fault::Drop] {
        outlook.heal();
        outlook.fail("/messages/IMM-", CHECK, FOREVER, fault);
        for hours in [1, 2] {
            outlook.http.clear_requests();
            outlook.sync_after(hours * HOUR).unwrap();
            assert_eq!(outlook.asked("/messages/IMM-", CHECK), 6);
            assert_eq!(outlook.landed(), ids);
        }
    }
}

#[test]
fn a_message_without_an_answer_keeps_a_whole_mailbox_from_going_early() {
    for fault in [Fault::Status(503), Fault::Status(400), Fault::Drop] {
        let ids = ["IMM-1", "IMM-2", "IMM-3"];
        let mut messages: Vec<_> = ids.iter().map(|id| sent(id)).collect();
        // Never saved, so the listing isn't empty.
        messages.push(MockGraphMessage::new(
            "OTHER",
            "F-INBOX",
            "alex@example.com",
            ACCOUNT,
            "Hi",
            "<p>Hi</p>",
        ));
        let outlook = Outlook::new(messages);
        outlook.sync().unwrap();
        outlook.vanish(&ids);
        outlook.fail("/messages/IMM-3", CHECK, FOREVER, fault);
        for hours in [1, 2, 3] {
            outlook.sync_after(hours * HOUR).unwrap();
            assert_eq!(outlook.landed(), ids);
        }
        // With every answer in, the guard's own day-long wait applies.
        outlook.heal();
        for hours in [4, 16] {
            outlook.sync_after(hours * HOUR).unwrap();
            assert_eq!(outlook.landed(), ids);
        }
        outlook.sync_after(29 * HOUR).unwrap();
        assert!(outlook.landed().is_empty());
    }
}

#[test]
fn one_message_that_never_answers_does_not_block_the_others() {
    for fault in [Fault::Status(500), Fault::Status(503)] {
        let outlook = Outlook::new(vec![sent("IMM-1"), sent("IMM-2"), sent("IMM-3")]);
        outlook.sync().unwrap();
        outlook.vanish(&["IMM-1", "IMM-2"]);
        outlook.fail("/messages/IMM-1", CHECK, FOREVER, fault);
        outlook.sync_after(HOUR).unwrap();
        assert_eq!(outlook.landed(), ["IMM-1", "IMM-2", "IMM-3"]);
        outlook.sync_after(2 * HOUR).unwrap();
        assert_eq!(outlook.landed(), ["IMM-1", "IMM-3"]);
    }
}

#[test]
fn a_cancel_during_a_wait_sends_nothing_more_and_settles_nothing() {
    for (path, tail) in [
        (LIST, ""),
        ("/messages/IMM-1", "%29"),
        ("/messages/IMM-1", "$select=id,body,parentFolderId"),
        // The body names an inline file the header scan could not see.
        ("/messages/IMM-1/attachments?", ""),
        ("/messages/IMM-1", "/$value"),
    ] {
        let mut message = sent("IMM-1");
        message.body_content = r#"<p>Look: <img src="cid:photo@ms"></p>"#.into();
        message.attachments.push(file("ATT-1", Some("photo@ms")));
        let mut outlook = Outlook::new(vec![message]);
        let _ = fs::remove_file(store::header_cache_path(outlook.root()));
        outlook.sleeper.cancels = Some(outlook.root().to_path_buf());
        outlook.fail(path, tail, FOREVER, Fault::Drop);
        let err = outlook.sync().unwrap_err();
        assert!(matches!(err, EmailError::Cancelled), "{path} {tail}: {err}");
        assert_eq!(outlook.asked(path, tail), 1, "{path} {tail}");
        let state = store::read_state(outlook.root()).unwrap();
        assert!(!state.fetching_active, "{path} {tail}");
        assert_eq!(state.failed_syncs, 0, "{path} {tail}");

        outlook.heal();
        outlook.sync().unwrap();
        assert_eq!(outlook.landed(), ["IMM-1"], "{path} {tail}");
        assert!(outlook.has_file(), "{path} {tail}");
    }

    let mut outlook = Outlook::new(vec![sent("IMM-1"), sent("IMM-2"), sent("IMM-3")]);
    outlook.sync().unwrap();
    outlook.vanish(&["IMM-1", "IMM-2"]);
    outlook.sleeper.cancels = Some(outlook.root().to_path_buf());
    outlook.fail("/messages/IMM-", CHECK, FOREVER, Fault::Drop);
    let err = outlook.sync_after(HOUR).unwrap_err();
    assert!(matches!(err, EmailError::Cancelled));
    assert_eq!(outlook.asked("/messages/IMM-", CHECK), 1);
    assert_eq!(outlook.landed(), ["IMM-1", "IMM-2", "IMM-3"]);
}

#[test]
fn a_cancel_while_catching_up_older_files_leaves_them_to_the_next_check() {
    // An older mailbox index doesn't know the inline file; an older row
    // doesn't say what the file was for. Each asks the server once more.
    for (path, tail) in [
        ("/messages/IMM-1/attachments?", ""),
        ("/messages/IMM-1", "$select=id,body,parentFolderId"),
    ] {
        let mut message = sent("IMM-1");
        message.body_content = r#"<p>Look: <img src="cid:photo@ms"></p>"#.into();
        message.attachments.push(file("ATT-1", Some("photo@ms")));
        let mut outlook = Outlook::new(vec![message]);
        outlook.choose(AttachmentScope::Names);
        outlook.sync().unwrap();
        if tail.is_empty() {
            fs::remove_file(store::header_cache_path(outlook.root())).unwrap();
        } else {
            let (segment, _) = outlook.first_row();
            let transcript = segment.join("conversation_transcript.jsonl");
            let text = fs::read_to_string(&transcript).unwrap();
            assert!(text.contains(r#""inline_context":"authored","#));
            fs::write(
                &transcript,
                text.replace(r#""inline_context":"authored","#, ""),
            )
            .unwrap();
        }
        outlook.choose(AttachmentScope::Both);
        outlook.heal();
        outlook.sleeper.cancels = Some(outlook.root().to_path_buf());
        outlook.fail(path, tail, FOREVER, Fault::Drop);
        let err = outlook.sync().unwrap_err();
        assert!(matches!(err, EmailError::Cancelled), "{path} {tail}: {err}");
        assert_eq!(outlook.asked(path, tail), 1);
        assert!(!outlook.has_file());

        outlook.heal();
        outlook.sync().unwrap();
        assert!(outlook.has_file(), "{path} {tail}");
    }
}

#[test]
fn an_outlook_mailbox_stopped_as_a_storage_fault_starts_again_on_schedule() {
    let scheduled = |outlook: &Outlook| {
        sync::live_start(
            outlook.root(),
            true,
            solstone_core_sign_in_custody::Tier::Hardware,
            false,
        )
        .unwrap()
    };
    let state = |outlook: &Outlook| store::read_state(outlook.root()).unwrap();

    let outlook = Outlook::new(vec![sent("IMM-1")]);
    outlook.sync().unwrap();
    // What every sync on Journal 2.0.126 recorded.
    let no_client = EmailError::Storage("this build does not offer sign in with Microsoft".into());
    sync::record_sync_failure(outlook.root(), &no_client).unwrap();
    assert_eq!(state(&outlook).attention_reason.as_deref(), Some("storage"));
    outlook
        .http
        .state
        .lock()
        .unwrap()
        .messages
        .push(sent("IMM-2"));

    // The connection drops partway through the first try: no reason is left, so
    // the mailbox must not say it needs attention.
    assert!(matches!(scheduled(&outlook), sync::LiveStart::Open(_)));
    outlook.fail("/v1.0/me/messages/IMM-2?", "", FOREVER, Fault::Drop);
    assert!(matches!(outlook.sync(), Err(EmailError::Unreachable(_))));
    assert_eq!(state(&outlook).attention_reason, None);
    assert_eq!(state(&outlook).phase, "steady");
    outlook.heal();

    sync::record_sync_failure(outlook.root(), &no_client).unwrap();
    assert!(matches!(scheduled(&outlook), sync::LiveStart::Open(_)));
    assert_eq!(outlook.sync().unwrap().landed_messages, 1);
    assert_eq!(outlook.landed(), ["IMM-1", "IMM-2"]);
    assert_eq!(state(&outlook).attention_reason, None);
    assert_eq!(state(&outlook).phase, "steady");

    // A sign-in Microsoft ended still waits for its owner.
    sync::record_sync_failure(outlook.root(), &EmailError::MicrosoftSignInStopped).unwrap();
    assert!(matches!(scheduled(&outlook), sync::LiveStart::Skip(_)));
}
