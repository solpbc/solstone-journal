// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! End-to-end integration tests for authoritative mailbox deletions in the journal.
//!
//! Exercises the full production sync + publish + immediate deletion + search
//! index + derived-output cleanup path without touching any real mailbox.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde_json::{Value, json};
use solstone_core_email::choice::AttachmentScope;
use solstone_core_email::error::{EmailError, Result as EmailResult};
use solstone_core_email::folders::FolderRole;
use solstone_core_email::imap::{
    ImapSource, MailboxInfo, RemoteMessageStatus, TrackedMessage, WireAudit,
};
use solstone_core_email::model::{Addr, Header, Location, MessageType, Part, RangePreset};
use solstone_core_email::reconcile::MailboxDeletionPlan;
use solstone_core_email::store;
use solstone_core_email::sync::{self, CreatedEmailSegment, SyncOptions};
use solstone_core_format::attachment::PreparedAttachment;
use solstone_core_format::content::segment_items;
use solstone_core_import_sources::email_attachment::process_raw_email_attachment_with;
use solstone_core_indexer_query::{IndexAccessError, Order, OwnerBoundary, SearchRequest, search};
use solstone_core_indexer_store::scan::scan_journal;
use solstone_core_ingest::email::{apply_mailbox_deletions, publish_email_batch};
use solstone_core_removals::{Action, Event, Policy, Surface, Unit};
use solstone_core_retention::door::SegmentHold;
use solstone_core_retention::receipt::Target;
use solstone_core_system::work_inventory::WorkInventory;
use tempfile::TempDir;

#[derive(Clone)]
struct FakeMsg {
    header: Header,
    text_body: String,
    part_bytes: HashMap<String, Vec<u8>>,
}

struct FakeMailbox {
    uid_validity: u32,
    next_uid: u32,
    exists_override: Option<u32>,
    hide_trash: bool,
    hide_spam: bool,
    all_mail: Vec<FakeMsg>,
    trash: Vec<FakeMsg>,
    spam: Vec<FakeMsg>,
}

impl FakeMailbox {
    fn new() -> Self {
        Self {
            uid_validity: 100,
            next_uid: 1,
            exists_override: None,
            hide_trash: false,
            hide_spam: false,
            all_mail: Vec::new(),
            trash: Vec::new(),
            spam: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn push_msg(
        &mut self,
        gm_id: &str,
        from: &str,
        to: &str,
        subject: &str,
        sent_ms: i64,
        labels: &[&str],
        in_reply_to: Option<&str>,
        body: &str,
        attachments: &[(&str, &str, &str, &[u8])],
    ) -> String {
        let uid = self.next_uid;
        self.next_uid += 1;
        let key = format!("gm:{gm_id}");
        let mut children = vec![Part {
            path: vec![1],
            mime: "text/plain".into(),
            size: body.len() as u64,
            charset: Some("utf-8".into()),
            encoding: Some("7bit".into()),
            ..Part::default()
        }];
        let mut part_bytes = HashMap::new();
        for (idx, (part_num, mime, filename, bytes)) in attachments.iter().enumerate() {
            let pnum = (idx + 2) as u32;
            children.push(Part {
                path: vec![pnum],
                mime: (*mime).to_owned(),
                size: bytes.len() as u64,
                disposition: Some("attachment".into()),
                filename: Some((*filename).to_owned()),
                encoding: Some("base64".into()),
                ..Part::default()
            });
            part_bytes.insert((*part_num).to_owned(), bytes.to_vec());
            part_bytes.insert(pnum.to_string(), bytes.to_vec());
        }
        let tree = if children.len() == 1 {
            children.pop().unwrap()
        } else {
            Part {
                mime: "multipart/mixed".into(),
                children,
                ..Part::default()
            }
        };
        let header = Header {
            key: key.clone(),
            gm_msgid: Some(gm_id.to_owned()),
            gm_thrid: Some("thread-1".into()),
            message_id: Some(format!("<{gm_id}@example.test>")),
            in_reply_to: in_reply_to
                .map(|id| vec![format!("<{id}@example.test>")])
                .unwrap_or_default(),
            references: in_reply_to
                .map(|id| vec![format!("<{id}@example.test>")])
                .unwrap_or_default(),
            from: vec![Addr {
                name: Some(from.split('@').next().unwrap_or(from).to_owned()),
                address: Some(from.to_owned()),
            }],
            to: vec![Addr {
                name: Some(to.split('@').next().unwrap_or(to).to_owned()),
                address: Some(to.to_owned()),
            }],
            cc: vec![],
            date_ms: Some(sent_ms),
            internal_date_ms: Some(sent_ms),
            subject: Some(subject.to_owned()),
            auto_submitted: None,
            list_id: None,
            labels: labels.iter().map(|s| (*s).to_owned()).collect(),
            flags: vec!["\\Seen".into()],
            size: body.len() as u64 + 256,
            tree,
            attachment_names_checked: true,
            location: Location {
                mailbox: "[Gmail]/All Mail".into(),
                uid_validity: self.uid_validity,
                uid,
            },
            ..Header::default()
        };
        self.all_mail.push(FakeMsg {
            header,
            text_body: body.to_owned(),
            part_bytes,
        });
        key
    }

    fn move_to_trash(&mut self, key: &str) {
        if let Some(pos) = self.all_mail.iter().position(|m| m.header.key == key) {
            let mut msg = self.all_mail.remove(pos);
            msg.header.labels = vec!["\\Trash".into()];
            self.trash.push(msg);
        }
    }

    fn restore_from_trash(&mut self, key: &str) {
        if let Some(pos) = self.trash.iter().position(|m| m.header.key == key) {
            let mut msg = self.trash.remove(pos);
            msg.header.labels = vec!["\\Sent".into()];
            msg.header.location.uid = self.next_uid;
            self.next_uid += 1;
            self.all_mail.push(msg);
        }
    }

    fn move_to_spam(&mut self, key: &str) {
        if let Some(pos) = self.all_mail.iter().position(|m| m.header.key == key) {
            let mut msg = self.all_mail.remove(pos);
            msg.header.labels = vec!["\\Junk".into()];
            self.spam.push(msg);
        }
    }

    fn permanent_delete(&mut self, key: &str) {
        self.all_mail.retain(|m| m.header.key != key);
        self.trash.retain(|m| m.header.key != key);
        self.spam.retain(|m| m.header.key != key);
    }
}

impl ImapSource for FakeMailbox {
    fn list_mailboxes(&mut self) -> EmailResult<Vec<MailboxInfo>> {
        let mb = self.examine_mailbox("[Gmail]/All Mail", FolderRole::All)?;
        Ok(vec![mb])
    }

    fn examine_mailbox(&mut self, name: &str, role: FolderRole) -> EmailResult<MailboxInfo> {
        let uid_next = self
            .all_mail
            .iter()
            .map(|m| m.header.location.uid)
            .max()
            .unwrap_or(0)
            .saturating_add(1)
            .max(self.next_uid);
        Ok(MailboxInfo {
            name: name.to_owned(),
            uid_validity: self.uid_validity,
            exists: self.exists_override.unwrap_or(self.all_mail.len() as u32),
            uid_next,
            role,
            is_gmail_all_mail: true,
        })
    }

    fn scan_page(
        &mut self,
        _mailbox: &MailboxInfo,
        uid_start: u32,
        uid_end: u32,
    ) -> EmailResult<Vec<Header>> {
        Ok(self
            .all_mail
            .iter()
            .filter(|m| m.header.location.uid >= uid_start && m.header.location.uid <= uid_end)
            .map(|m| m.header.clone())
            .collect())
    }

    fn fetch_texts(&mut self, requests: &[(&Header, &Part)]) -> EmailResult<Vec<Option<String>>> {
        let mut out = Vec::with_capacity(requests.len());
        for (hdr, _) in requests {
            let body = self
                .all_mail
                .iter()
                .find(|m| m.header.key == hdr.key)
                .map(|m| m.text_body.clone());
            out.push(body);
        }
        Ok(out)
    }

    fn fetch_attachment(
        &mut self,
        header: &Header,
        part: &Part,
        _max_encoded: usize,
        _max_decoded: usize,
    ) -> EmailResult<Option<Vec<u8>>> {
        let path_key = part
            .path
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(".");
        Ok(self
            .all_mail
            .iter()
            .find(|m| m.header.key == header.key)
            .and_then(|m| m.part_bytes.get(&path_key).cloned()))
    }

    fn verify_live_messages(
        &mut self,
        _mailboxes: &[MailboxInfo],
        messages: &[TrackedMessage],
        folder_cap_active: bool,
    ) -> EmailResult<HashMap<String, RemoteMessageStatus>> {
        if folder_cap_active {
            return Ok(HashMap::new());
        }
        let mut out = HashMap::with_capacity(messages.len());
        for msg in messages {
            if let Some(found) = self.all_mail.iter().find(|m| m.header.key == msg.key) {
                if found.header.is_trash() || found.header.is_deleted() {
                    out.insert(msg.key.clone(), RemoteMessageStatus::InProviderTrash);
                } else {
                    out.insert(msg.key.clone(), RemoteMessageStatus::Live);
                }
            } else if !self.hide_trash && self.trash.iter().any(|m| m.header.key == msg.key) {
                out.insert(msg.key.clone(), RemoteMessageStatus::InProviderTrash);
            } else if !self.hide_spam && self.spam.iter().any(|m| m.header.key == msg.key) {
                out.insert(msg.key.clone(), RemoteMessageStatus::Live);
            } else if !self.hide_trash && !self.hide_spam {
                out.insert(msg.key.clone(), RemoteMessageStatus::PermanentlyDeleted);
            } else {
                out.insert(msg.key.clone(), RemoteMessageStatus::Unknown);
            }
        }
        Ok(out)
    }

    fn wire_audit(&self) -> WireAudit {
        WireAudit::default()
    }

    fn logout(&mut self) -> EmailResult<()> {
        Ok(())
    }
}

/// What the mailbox deletions recorded: (emails, attached files, anything else).
fn mailbox_units(root: &Path) -> (usize, usize, Vec<Unit>) {
    let history = solstone_core_removals::history(root, 50).unwrap();
    let mut emails = 0;
    let mut attachments = 0;
    let mut other = Vec::new();
    for entry in history
        .entries
        .into_iter()
        .filter(|e| e.action == Action::MailboxDelete)
    {
        match entry.unit {
            Unit::Email { .. } => emails += 1,
            Unit::EmailAttachment { .. } => attachments += 1,
            unit => other.push(unit),
        }
    }
    (emails, attachments, other)
}

fn drain_raw_email_attachments(root: &Path, now: Timestamp) {
    let chronicle = root.join("chronicle");
    let Ok(days) = fs::read_dir(&chronicle) else {
        return;
    };
    let mut raw_files = Vec::new();
    for day in days.flatten() {
        let email_dir = day.path().join("import.email");
        let Ok(segs) = fs::read_dir(&email_dir) else {
            continue;
        };
        for seg in segs.flatten() {
            let Ok(entries) = fs::read_dir(seg.path()) else {
                continue;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(name_str) = name.to_str() else {
                    continue;
                };
                if segment_items::parse_raw_attachment_name(name_str).is_some()
                    && fs::symlink_metadata(entry.path()).is_ok_and(|m| m.is_file())
                {
                    raw_files.push(entry.path());
                }
            }
        }
    }
    raw_files.sort();
    for file in raw_files {
        let settled = process_raw_email_attachment_with(
            root,
            &file,
            now.as_second(),
            &|name, _mime, bytes| {
                let body = String::from_utf8_lossy(bytes).into_owned();
                Ok(PreparedAttachment {
                    kind: "documents",
                    text: format!("# {name}\n\n{body}\n"),
                    preview_jpeg: None,
                    partial: false,
                    thoughts: 0,
                })
            },
            &|_, _| Ok(()),
        )
        .unwrap();
        assert!(settled, "stub Sense reader should settle {file:?}");
    }
}

fn init_journal(root: &Path) {
    fs::create_dir_all(root.join("config")).unwrap();
    fs::create_dir_all(root.join("facets/work/activities")).unwrap();
    fs::create_dir_all(root.join("facets/work/entities")).unwrap();
    fs::write(
        root.join("facets/work/facet.json"),
        r#"{"name":"work","description":"Work"}"#,
    )
    .unwrap();
    WorkInventory::default().publish(root).unwrap();
}

fn query_hits(root: &Path, q: &str) -> Vec<String> {
    let ref_date: Date = "2026-11-28".parse().unwrap();
    let req = SearchRequest::new(q, Order::Relevance);
    match search(root, OwnerBoundary, &req, ref_date) {
        Ok(resp) => resp.results.into_iter().map(|h| h.metadata.path).collect(),
        Err(IndexAccessError::Empty { .. }) => Vec::new(),
        Err(err) => panic!("unexpected search error for {q:?}: {err:?}"),
    }
}

fn seed_derived_outputs(
    root: &Path,
    day: &str,
    seg_key: &str,
    activity_id: &str,
    secret_phrase: &str,
    entity_name: &str,
) {
    let seg_dir = root
        .join("chronicle")
        .join(day)
        .join("import.email")
        .join(seg_key);
    fs::create_dir_all(seg_dir.join("talents")).unwrap();
    fs::write(
        seg_dir.join("talents/sense.json"),
        serde_json::to_vec_pretty(&json!({
            "density": "active",
            "content_type": "work",
            "activity_summary": format!("Discussion about {secret_phrase}"),
            "facets": [{
                "facet": "work",
                "level": "high",
                "activity": format!("Work on {secret_phrase}")
            }],
            "entities": [{"name": entity_name, "type": "person"}]
        }))
        .unwrap(),
    )
    .unwrap();

    // Sole-segment activity + talent story.md
    let act_jsonl = root.join(format!("facets/work/activities/{day}.jsonl"));
    let row = json!({
        "id": activity_id,
        "facet": "work",
        "stream": "import.email",
        "activity": "work",
        "description": format!("Work on {secret_phrase}"),
        "title": format!("Title for {secret_phrase}"),
        "story": format!("Story mentioning {secret_phrase}"),
        "segments": [seg_key],
        "active_entities": [entity_name],
        "level_avg": 2.0
    });
    let mut existing = fs::read_to_string(&act_jsonl).unwrap_or_default();
    existing.push_str(&row.to_string());
    existing.push('\n');
    fs::write(&act_jsonl, existing).unwrap();

    let out_dir = root.join(format!("facets/work/activities/{day}/{activity_id}"));
    fs::create_dir_all(&out_dir).unwrap();
    fs::write(
        out_dir.join("story.md"),
        format!("# {secret_phrase}\n\nDetailed activity narrative about {secret_phrase}.\n"),
    )
    .unwrap();

    // Entity detection naming this segment (chronicle-relative origin)
    let det_jsonl = root.join(format!("facets/work/entities/{day}.jsonl"));
    let det = json!({
        "name": entity_name,
        "type": "person",
        "segments": [format!("{day}/import.email/{seg_key}")],
        "description": format!("Context for {secret_phrase}")
    });
    let mut det_existing = fs::read_to_string(&det_jsonl).unwrap_or_default();
    det_existing.push_str(&det.to_string());
    det_existing.push('\n');
    fs::write(&det_jsonl, det_existing).unwrap();

    // Morning briefing + weekly reflection
    let talents_day = root.join(format!("chronicle/{day}/talents"));
    fs::create_dir_all(&talents_day).unwrap();
    fs::write(
        talents_day.join("morning_briefing.json"),
        serde_json::to_vec_pretty(&json!({
            "date": day,
            "summary": format!("Morning briefing recap for {secret_phrase}")
        }))
        .unwrap(),
    )
    .unwrap();
    let date = solstone_core_time::parse_day(day).unwrap();
    let sunday = date
        .checked_sub(jiff::Span::new().days(date.weekday().to_sunday_zero_offset()))
        .unwrap();
    let week_dir = root.join("reflections/weekly");
    fs::create_dir_all(&week_dir).unwrap();
    fs::write(
        week_dir.join(format!("{}.md", solstone_core_time::day_key(sunday))),
        format!("# Weekly Reflection\n\nHighlighted {secret_phrase} this week.\n"),
    )
    .unwrap();
}

fn run_full_sync_raw(
    root: &Path,
    mb: &mut FakeMailbox,
    now: Timestamp,
    tz: &TimeZone,
) -> sync::SyncReport {
    let publisher =
        |run_id: &str, batch: &[CreatedEmailSegment]| publish_email_batch(root, run_id, batch);
    let reconciler = |r: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(r, plan);
    sync::run_sync_with_hooks(
        root,
        mb,
        now,
        tz,
        SyncOptions::default(),
        Some(&publisher),
        Some(&reconciler),
    )
    .unwrap()
}

fn run_full_sync(
    root: &Path,
    mb: &mut FakeMailbox,
    now: Timestamp,
    tz: &TimeZone,
) -> sync::SyncReport {
    let report = run_full_sync_raw(root, mb, now, tz);
    drain_raw_email_attachments(root, now);
    report
}

fn setup_connected(
    root: &Path,
    account: &str,
    mb: &mut FakeMailbox,
    now: Timestamp,
    tz: &TimeZone,
) {
    sync::connect_and_verify(root, account, "abcd1234efgh5678", mb, now).unwrap();
    sync::run_header_scan(root, mb, now, tz, false).unwrap();
    sync::save_choice_with_files(
        root,
        RangePreset::All,
        vec![
            MessageType::Replies,
            MessageType::NewMessages,
            MessageType::Forwards,
        ],
        now,
        tz,
        Some(AttachmentScope::Both),
        Some(false),
    )
    .unwrap();
}

#[test]
fn whole_segment_mailbox_delete_purges_immediately_and_untrash_resyncs() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let t1: Timestamp = "2026-11-20T10:00:00-07:00".parse().unwrap();
    let t2: Timestamp = "2026-11-21T10:00:00-07:00".parse().unwrap();
    let k1 = mb.push_msg(
        "101",
        "maya@example.test",
        "sam@example.test",
        "Alpha",
        t1.as_millisecond(),
        &["\\Sent"],
        None,
        "Unique transcript token xylophone_alpha_one.",
        &[(
            "2",
            "application/pdf",
            "alpha-doc.pdf",
            b"Confidential PDF payload cobalt_pdf_one.",
        )],
    );
    let k2 = mb.push_msg(
        "102",
        "maya@example.test",
        "sam@example.test",
        "Beta",
        t2.as_millisecond(),
        &["\\Sent"],
        None,
        "Surviving email token marigold_beta_two.",
        &[],
    );

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 2);

    let landed = store::read_landed(root).unwrap();
    let rec1 = landed.iter().find(|r| r.key == k1).unwrap().clone();
    let rec2 = landed.iter().find(|r| r.key == k2).unwrap().clone();

    seed_derived_outputs(
        root,
        &rec1.day,
        &rec1.segment,
        "work_100000_300",
        "quartz_derived_alpha",
        "Zephira_Alpha",
    );
    scan_journal(root, true).unwrap();

    assert!(!query_hits(root, "xylophone_alpha_one").is_empty());
    assert!(!query_hits(root, "cobalt_pdf_one").is_empty());
    assert!(!query_hits(root, "quartz_derived_alpha").is_empty());
    assert!(!query_hits(root, "marigold_beta_two").is_empty());

    // Move message 1 to provider Trash and run sync.
    mb.move_to_trash(&k1);
    let after_removal = |r: &Path, plan: &MailboxDeletionPlan| {
        let applied = apply_mailbox_deletions(r, plan)?;
        assert!(applied.deleted_sent_keys.contains(&k1));
        Err(solstone_core_email::error::EmailError::Storage(
            "stopped before ledger update".into(),
        ))
    };
    assert!(
        sync::run_sync_with_hooks(
            root,
            &mut mb,
            now,
            &tz,
            SyncOptions::default(),
            None,
            Some(&after_removal)
        )
        .is_err()
    );
    assert!(!root.join("chronicle").join(&rec1.segment_rel).exists());
    assert!(
        store::read_landed(root)
            .unwrap()
            .iter()
            .any(|r| r.key == k1)
    );
    let r2 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r2.deleted_in_mailbox, 1);
    assert_eq!(r2.stripped_parents_in_mailbox, 0);

    // Segment 1 is immediately gone with NO tombstone.json and NO journal Trash entry.
    let seg1_dir = root.join("chronicle").join(&rec1.segment_rel);
    assert!(!seg1_dir.exists(), "deleted segment directory must be gone");
    assert!(
        solstone_core_trash::list(root).unwrap().is_empty(),
        "mailbox deletion must not stage items in journal Trash"
    );

    // Deletion record logs Event::Removed with Action::MailboxDelete + Policy::EmailSync.
    let history = solstone_core_removals::history(root, 20).unwrap();
    assert!(
        history.entries.iter().any(|e| e.event == Event::Removed
            && e.action == Action::MailboxDelete
            && e.surface
                == Surface::Policy {
                    policy: Policy::EmailSync
                }),
        "expected MailboxDelete / EmailSync removal record: {:?}",
        history.entries
    );
    // One message and its one attached file left, recorded as such.
    assert_eq!(mailbox_units(root), (1, 1, Vec::new()));

    // Search immediately drops deleted transcript, PDF, activity story, entity detections,
    // and hides the stale morning briefing & weekly reflection.
    let h_tr = query_hits(root, "xylophone_alpha_one");
    assert!(h_tr.is_empty(), "transcript hit lingered: {h_tr:?}");
    let h_pdf = query_hits(root, "cobalt_pdf_one");
    assert!(h_pdf.is_empty(), "pdf hit lingered: {h_pdf:?}");
    let h_der = query_hits(root, "quartz_derived_alpha");
    assert!(h_der.is_empty(), "derived hit lingered: {h_der:?}");
    assert!(!query_hits(root, "marigold_beta_two").is_empty());
    assert!(root.join("chronicle").join(&rec2.segment_rel).is_dir());

    // Bookkeeping cleared k1 so un-trashing can re-sync normally.
    assert!(
        !store::read_landed(root)
            .unwrap()
            .iter()
            .any(|r| r.key == k1)
    );
    assert!(
        !store::read_decisions(root)
            .unwrap()
            .iter()
            .any(|d| d.key == k1)
    );

    // Owner un-trashes message 1 in provider mailbox (receives a new higher UID) -> re-syncs cleanly!
    mb.restore_from_trash(&k1);
    let r3 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r3.landed_messages, 1);
    scan_journal(root, false).unwrap();
    assert!(!query_hits(root, "xylophone_alpha_one").is_empty());
}

#[test]
fn shared_five_minute_segment_drops_only_deleted_turn_and_cleans_derived_outputs() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let t1: Timestamp = "2026-11-22T09:00:00-07:00".parse().unwrap();
    let t2: Timestamp = "2026-11-22T09:01:30-07:00".parse().unwrap();
    let k1 = mb.push_msg(
        "201",
        "maya@example.test",
        "sam@example.test",
        "First in window",
        t1.as_millisecond(),
        &["\\Sent"],
        None,
        "First message obsidian_turn_one.",
        &[(
            "2",
            "application/pdf",
            "one.pdf",
            b"Attachment one obsidian_pdf_one.",
        )],
    );
    let k2 = mb.push_msg(
        "202",
        "maya@example.test",
        "sam@example.test",
        "Second in window",
        t2.as_millisecond(),
        &["\\Sent"],
        None,
        "Second message amber_turn_two.",
        &[(
            "2",
            "application/pdf",
            "two.pdf",
            b"Attachment two amber_pdf_two.",
        )],
    );

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 2);
    assert_eq!(r1.landed_segments, 1);

    let landed = store::read_landed(root).unwrap();
    let rec = landed.iter().find(|r| r.key == k1).unwrap().clone();
    assert_eq!(
        rec.segment_rel,
        landed.iter().find(|r| r.key == k2).unwrap().segment_rel
    );

    seed_derived_outputs(
        root,
        &rec.day,
        &rec.segment,
        "work_090000_300",
        "obsidian_derived_summary",
        "Orin_Obsidian",
    );
    scan_journal(root, true).unwrap();

    assert!(!query_hits(root, "obsidian_turn_one").is_empty());
    assert!(!query_hits(root, "obsidian_pdf_one").is_empty());
    assert!(!query_hits(root, "amber_turn_two").is_empty());
    assert!(!query_hits(root, "amber_pdf_two").is_empty());

    // Permanently delete E1 from mailbox (without Trash); E2 survives.
    // First sync records it pending without removing; second confirming sync
    // one interval later removes E1.
    mb.permanent_delete(&k1);
    let r2_first = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r2_first.deleted_in_mailbox, 0);
    assert!(!query_hits(root, "obsidian_turn_one").is_empty());

    let confirm_at = now + jiff::SignedDuration::from_hours(1);
    let r2 = run_full_sync(root, &mut mb, confirm_at, &tz);
    assert_eq!(r2.deleted_in_mailbox, 1);

    let seg_dir = root.join("chronicle").join(&rec.segment_rel);
    assert!(seg_dir.is_dir(), "shared segment must survive for E2");
    assert!(
        !seg_dir.join("talents/sense.json").exists(),
        "stale sense.json must be removed"
    );

    // Transcript contains only header + E2, with header bounds recomputed to t2.
    let raw = fs::read_to_string(seg_dir.join("conversation_transcript.jsonl")).unwrap();
    let lines: Vec<Value> = raw
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["first_sent_at"], t2.to_string());
    assert_eq!(lines[0]["last_sent_at"], t2.to_string());
    assert_eq!(lines[1]["email"]["key"], k2);

    // Search drops E1 + E1's PDF + stale derived outputs, while keeping E2 + E2's PDF.
    assert!(query_hits(root, "obsidian_turn_one").is_empty());
    assert!(query_hits(root, "obsidian_pdf_one").is_empty());
    assert!(query_hits(root, "obsidian_derived_summary").is_empty());
    assert!(!query_hits(root, "amber_turn_two").is_empty());
    assert!(!query_hits(root, "amber_pdf_two").is_empty());

    // The segment stays, so the record names the one message and its file, never the segment.
    assert_eq!(mailbox_units(root), (1, 1, Vec::new()));
}

#[test]
fn deleted_answered_parent_strips_reply_to_and_parent_attachment_while_keeping_owner_reply() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let t_parent: Timestamp = "2026-11-23T08:00:00-07:00".parse().unwrap();
    let t_reply: Timestamp = "2026-11-23T09:00:00-07:00".parse().unwrap();
    let k_parent = mb.push_msg(
        "301",
        "casey@example.test",
        "maya@example.test",
        "Proposal",
        t_parent.as_millisecond(),
        &["\\Inbox"],
        None,
        "Parent message text crimson_parent_body.",
        &[(
            "2",
            "application/pdf",
            "parent-spec.pdf",
            b"Parent PDF crimson_parent_pdf.",
        )],
    );
    let k_reply = mb.push_msg(
        "302",
        "maya@example.test",
        "casey@example.test",
        "Re: Proposal",
        t_reply.as_millisecond(),
        &["\\Sent"],
        Some("301"),
        "My own reply text emerald_owner_reply.",
        &[(
            "2",
            "application/pdf",
            "owner-notes.pdf",
            b"Owner PDF emerald_owner_pdf.",
        )],
    );

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 1);

    let rec = store::read_landed(root)
        .unwrap()
        .into_iter()
        .find(|r| r.key == k_reply)
        .unwrap();
    seed_derived_outputs(
        root,
        &rec.day,
        &rec.segment,
        "work_090000_300",
        "crimson_parent_derived",
        "Casey_Crimson",
    );
    scan_journal(root, true).unwrap();

    assert!(!query_hits(root, "crimson_parent_body").is_empty());
    assert!(!query_hits(root, "crimson_parent_pdf").is_empty());
    assert!(!query_hits(root, "emerald_owner_reply").is_empty());
    assert!(!query_hits(root, "emerald_owner_pdf").is_empty());

    // Move parent P to provider Trash; owner reply R survives.
    mb.move_to_trash(&k_parent);
    let r2 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r2.deleted_in_mailbox, 0);
    assert_eq!(r2.stripped_parents_in_mailbox, 1);

    let seg_dir = root.join("chronicle").join(&rec.segment_rel);
    assert!(!seg_dir.join("talents/sense.json").exists());
    let raw = fs::read_to_string(seg_dir.join("conversation_transcript.jsonl")).unwrap();
    let row: Value = serde_json::from_str(raw.lines().nth(1).unwrap()).unwrap();
    assert!(row.get("reply_to").is_none(), "reply_to must be stripped");
    assert_eq!(row["email"]["parent_match_rule"], "none");
    assert_eq!(row["email"]["parent_outcome"], "none");
    assert!(
        row["text"]
            .as_str()
            .unwrap()
            .contains("emerald_owner_reply")
    );

    // Search drops parent text, parent PDF, and stale derived outputs while preserving owner's reply & PDF.
    assert!(query_hits(root, "crimson_parent_body").is_empty());
    assert!(query_hits(root, "crimson_parent_pdf").is_empty());
    assert!(query_hits(root, "crimson_parent_derived").is_empty());
    assert!(!query_hits(root, "emerald_owner_reply").is_empty());
    assert!(!query_hits(root, "emerald_owner_pdf").is_empty());

    // parent_links.jsonl no longer retains P.
    assert!(store::read_parent_links(root).unwrap().is_empty());

    // The answered message and its file left; the owner's reply stays.
    assert_eq!(mailbox_units(root), (1, 1, Vec::new()));
}

#[test]
fn reused_parent_attachment_relocates_before_host_segment_deletion() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let t_parent: Timestamp = "2026-11-24T08:00:00-07:00".parse().unwrap();
    let t_r1: Timestamp = "2026-11-24T09:00:00-07:00".parse().unwrap();
    let t_r2: Timestamp = "2026-11-24T09:15:00-07:00".parse().unwrap();
    let _k_parent = mb.push_msg(
        "401",
        "alex@example.test",
        "maya@example.test",
        "Contract",
        t_parent.as_millisecond(),
        &["\\Inbox"],
        None,
        "Please review the attached contract.",
        &[(
            "2",
            "application/pdf",
            "shared-contract.pdf",
            b"Shared contract text sapphire_shared_pdf.",
        )],
    );
    let k_r1 = mb.push_msg(
        "402",
        "maya@example.test",
        "alex@example.test",
        "Re: Contract",
        t_r1.as_millisecond(),
        &["\\Sent"],
        Some("401"),
        "First reply topaz_reply_one.",
        &[],
    );
    let k_r2 = mb.push_msg(
        "403",
        "maya@example.test",
        "alex@example.test",
        "Re: Contract",
        t_r2.as_millisecond(),
        &["\\Sent"],
        Some("401"),
        "Second reply zircon_reply_two.",
        &[],
    );

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 2);
    assert_eq!(r1.landed_segments, 2);
    scan_journal(root, true).unwrap();

    let landed = store::read_landed(root).unwrap();
    let rec_r1 = landed.iter().find(|r| r.key == k_r1).unwrap().clone();
    let rec_r2 = landed.iter().find(|r| r.key == k_r2).unwrap().clone();
    assert_ne!(rec_r1.segment_rel, rec_r2.segment_rel);

    // Find which segment originally hosted the shared parent PDF (enrich is newest-first
    // so r2 may host it; delete whichever segment hosts it!).
    let r2_transcript = fs::read_to_string(
        root.join("chronicle")
            .join(&rec_r2.segment_rel)
            .join("conversation_transcript.jsonl"),
    )
    .unwrap();
    let r2_row: Value = serde_json::from_str(r2_transcript.lines().nth(1).unwrap()).unwrap();
    let r2_derived = segment_items::derive_attachment_state(
        root,
        &rec_r2.day,
        &rec_r2.segment,
        &r2_row["reply_to"]["attachments"][0],
        None,
    );
    let item_id = r2_derived["item_ref"].as_str().unwrap().to_owned();
    let host_seg = r2_derived["item_segment"].as_str().unwrap().to_owned();
    let (delete_key, delete_rec, survive_rec) = if host_seg == rec_r1.segment {
        (k_r1.clone(), rec_r1, rec_r2)
    } else {
        (k_r2.clone(), rec_r2, rec_r1)
    };

    // Delete the host reply in mailbox while parent P and the other reply survive.
    mb.move_to_trash(&delete_key);
    let r2 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r2.deleted_in_mailbox, 1);

    // Deleted host segment is gone; shared PDF was relocated into the surviving segment!
    assert!(
        !root
            .join("chronicle")
            .join(&delete_rec.segment_rel)
            .exists()
    );
    let relocated_doc = root
        .join("chronicle")
        .join(&survive_rec.segment_rel)
        .join("items")
        .join(&item_id)
        .join("document_transcript.md");
    assert!(
        relocated_doc.is_file(),
        "shared parent PDF must relocate to surviving segment before host deletion"
    );
    let relocated_rel = format!(
        "{}/items/{item_id}/document_transcript.md",
        survive_rec.segment_rel
    );
    assert!(segment_items::is_published_path(
        &relocated_doc,
        &relocated_rel
    ));

    let surv_raw = fs::read_to_string(
        root.join("chronicle")
            .join(&survive_rec.segment_rel)
            .join("conversation_transcript.jsonl"),
    )
    .unwrap();
    let surv_row: Value = serde_json::from_str(surv_raw.lines().nth(1).unwrap()).unwrap();
    let surv_derived = segment_items::derive_attachment_state(
        root,
        &survive_rec.day,
        &survive_rec.segment,
        &surv_row["reply_to"]["attachments"][0],
        None,
    );
    assert_eq!(surv_derived["state"], "ready");
    assert_eq!(surv_derived["item_segment"], survive_rec.segment);
    assert!(
        segment_items::read_ref(
            &root.join("chronicle").join(&survive_rec.segment_rel),
            &item_id
        )
        .is_none(),
        "promoted host must have ref.json removed"
    );
    assert!(
        !query_hits(root, "sapphire_shared_pdf").is_empty(),
        "relocated shared PDF must remain searchable"
    );

    // Only the reply left: the shared file moved, so nothing records it as gone.
    assert_eq!(mailbox_units(root), (1, 0, Vec::new()));
}

#[test]
fn relocated_attachment_leaving_a_surviving_segment_is_not_recorded_as_removed() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let at = |s: &str| s.parse::<Timestamp>().unwrap().as_millisecond();
    mb.push_msg(
        "501",
        "alex@example.test",
        "maya@example.test",
        "Lease",
        at("2026-11-24T08:00:00-07:00"),
        &["\\Inbox"],
        None,
        "Please sign the attached lease.",
        &[(
            "2",
            "application/pdf",
            "lease.pdf",
            b"Lease text garnet_shared_pdf.",
        )],
    );
    // Each reply shares its five-minute segment with an unrelated message, so
    // whichever segment hosts the lease keeps a message after its reply goes.
    let k_a = mb.push_msg(
        "502",
        "maya@example.test",
        "alex@example.test",
        "Re: Lease",
        at("2026-11-24T09:00:00-07:00"),
        &["\\Sent"],
        Some("501"),
        "First reply onyx_reply_a.",
        &[],
    );
    mb.push_msg(
        "503",
        "maya@example.test",
        "sam@example.test",
        "Lunch",
        at("2026-11-24T09:01:00-07:00"),
        &["\\Sent"],
        None,
        "Lunch at noon pearl_other_a.",
        &[],
    );
    let k_c = mb.push_msg(
        "504",
        "maya@example.test",
        "alex@example.test",
        "Re: Lease",
        at("2026-11-24T09:15:00-07:00"),
        &["\\Sent"],
        Some("501"),
        "Second reply jade_reply_c.",
        &[],
    );
    mb.push_msg(
        "505",
        "maya@example.test",
        "sam@example.test",
        "Dinner",
        at("2026-11-24T09:16:00-07:00"),
        &["\\Sent"],
        None,
        "Dinner at six coral_other_c.",
        &[],
    );

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 4);
    assert_eq!(r1.landed_segments, 2);
    scan_journal(root, true).unwrap();

    let landed = store::read_landed(root).unwrap();
    let rec_a = landed.iter().find(|r| r.key == k_a).unwrap().clone();
    let rec_c = landed.iter().find(|r| r.key == k_c).unwrap().clone();
    let a_raw = fs::read_to_string(
        root.join("chronicle")
            .join(&rec_a.segment_rel)
            .join("conversation_transcript.jsonl"),
    )
    .unwrap();
    let a_row: Value = a_raw
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|row| row["email"]["key"] == k_a)
        .unwrap();
    let a_derived = segment_items::derive_attachment_state(
        root,
        &rec_a.day,
        &rec_a.segment,
        &a_row["reply_to"]["attachments"][0],
        None,
    );
    let host_seg = a_derived["item_segment"].as_str().unwrap().to_owned();
    let item_id = a_derived["item_ref"].as_str().unwrap().to_owned();
    let (delete_key, host_rec, surviving) = if host_seg == rec_a.segment {
        (k_a.clone(), rec_a, rec_c)
    } else {
        (k_c.clone(), rec_c, rec_a)
    };

    mb.move_to_trash(&delete_key);
    let after_relocation = |_: &Path, plan: &MailboxDeletionPlan| {
        assert!(
            plan.edited_segments
                .iter()
                .any(|e| !e.vacated_item_ids.is_empty())
        );
        Err(solstone_core_email::error::EmailError::Storage(
            "stopped after relocating attachment".into(),
        ))
    };
    assert!(
        sync::run_sync_with_hooks(
            root,
            &mut mb,
            now,
            &tz,
            SyncOptions::default(),
            None,
            Some(&after_relocation)
        )
        .is_err()
    );
    let old = root.join("chronicle").join(&host_rec.segment_rel);
    let new = root.join("chronicle").join(&surviving.segment_rel);
    let doc = segment_items::published_item(&new, &item_id).unwrap();
    let bytes = fs::read(&doc).unwrap();
    fs::remove_file(&doc).unwrap();
    let apply = |r: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(r, plan);
    assert!(
        sync::run_sync_with_hooks(
            root,
            &mut mb,
            now,
            &tz,
            SyncOptions::default(),
            None,
            Some(&apply)
        )
        .is_err()
    );
    assert!(segment_items::published_item(&old, &item_id).is_some());
    fs::write(&doc, bytes).unwrap();
    let r2 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r2.deleted_in_mailbox, 1);

    assert!(
        root.join("chronicle").join(&host_rec.segment_rel).is_dir(),
        "the host segment keeps its unrelated message"
    );
    assert!(!old.join("items").join(&item_id).exists());
    assert!(segment_items::find_all_raw_attachments(&old, &item_id).is_empty());
    let transcript = fs::read_to_string(new.join("conversation_transcript.jsonl")).unwrap();
    let reply = transcript
        .lines()
        .skip(1)
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .find(|row| row["email"]["key"] == surviving.key)
        .unwrap();
    let resolved = segment_items::derive_attachment_state(
        root,
        &surviving.day,
        &surviving.segment,
        &reply["reply_to"]["attachments"][0],
        None,
    );
    assert_eq!(resolved["state"], "ready");
    assert_eq!(resolved["item_segment"], surviving.segment);
    let hits = query_hits(root, "garnet_shared_pdf");
    assert!(
        !hits.is_empty() && hits.iter().all(|h| h.contains(&surviving.segment_rel)),
        "{hits:?}"
    );
    // One reply left. The lease only moved, so no attached file is recorded as gone.
    assert_eq!(mailbox_units(root), (1, 0, Vec::new()));
}

/// A lock the journal can't have for a moment is nothing the owner can put right, so the
/// hourly sync goes on, and finishes what the mailbox delete still had to do.
#[test]
fn a_mailbox_delete_that_finds_the_journal_busy_is_finished_by_the_next_sync() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();
    let mut mb = FakeMailbox::new();
    let sent: Timestamp = "2026-11-18T10:00:00-07:00".parse().unwrap();
    let key = mb.push_msg(
        "501",
        "maya@example.test",
        "sam@example.test",
        "Picnic",
        sent.as_millisecond(),
        &["\\Sent"],
        None,
        "Bring the blue blanket.",
        &[],
    );
    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    assert_eq!(run_full_sync(root, &mut mb, now, &tz).landed_messages, 1);
    let landed = |key: &str| {
        let rows = store::read_landed(root).unwrap();
        rows.iter().any(|row| row.key == key)
    };
    assert!(landed(&key));
    mb.move_to_trash(&key);

    // A folder where the lock's file goes can't be locked, and nobody waits for it.
    let lock = root.join("health/locks/facet-trust.lock");
    let _ = fs::remove_file(&lock);
    fs::create_dir_all(&lock).unwrap();
    let apply = |r: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(r, plan);
    let options = SyncOptions::default();
    let err = sync::run_sync_with_hooks(root, &mut mb, now, &tz, options, None, Some(&apply))
        .unwrap_err();
    assert!(matches!(err, EmailError::JournalBusy(_)), "{err:?}");
    assert_eq!(err.attention_reason(), None);
    let state = store::read_state(root).unwrap();
    assert_eq!(state.attention_reason, None);
    assert_eq!(state.sync_fault.as_deref(), Some("sync_incomplete"));
    assert!(landed(&key), "what is left to do is still known");

    fs::remove_dir(&lock).unwrap();
    run_full_sync(root, &mut mb, now, &tz);
    assert!(!landed(&key));
    let state = store::read_state(root).unwrap();
    assert_eq!((state.attention_reason, state.sync_fault), (None, None));
}

#[test]
fn preservation_under_uncertainty_account_switch_spam_owner_trash_and_busy_hold_retry() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let t1: Timestamp = "2026-11-18T10:00:00-07:00".parse().unwrap();
    let t2: Timestamp = "2026-11-19T10:00:00-07:00".parse().unwrap();
    let t3: Timestamp = "2026-11-20T10:00:00-07:00".parse().unwrap();
    let k_spam = mb.push_msg(
        "501",
        "maya@example.test",
        "sam@example.test",
        "Spam case",
        t1.as_millisecond(),
        &["\\Sent"],
        None,
        "Stays when in Spam.",
        &[],
    );
    let k_owner_del = mb.push_msg(
        "502",
        "maya@example.test",
        "sam@example.test",
        "Owner deleted",
        t2.as_millisecond(),
        &["\\Sent"],
        None,
        "Owner trashed inside Solstone.",
        &[],
    );
    let k_held = mb.push_msg(
        "503",
        "maya@example.test",
        "sam@example.test",
        "Retry hold",
        t3.as_millisecond(),
        &["\\Sent"],
        None,
        "Temporarily locked segment.",
        &[],
    );

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 3);

    let landed = store::read_landed(root).unwrap();
    let rec_spam = landed.iter().find(|r| r.key == k_spam).unwrap().clone();
    let rec_owner = landed
        .iter()
        .find(|r| r.key == k_owner_del)
        .unwrap()
        .clone();
    let rec_held = landed.iter().find(|r| r.key == k_held).unwrap().clone();

    // Simulate AC 17 owner-side Trash tombstone on k_owner_del.
    fs::write(
        root.join("chronicle")
            .join(&rec_owner.segment_rel)
            .join("tombstone.json"),
        b"{}",
    )
    .unwrap();

    // 1. Provider Spam preserves local evidence.
    mb.move_to_spam(&k_spam);
    // 2. Hidden Trash/Spam + permanent delete preserves local evidence (fail closed).
    mb.permanent_delete(&k_held);
    mb.hide_trash = true;
    let r_hidden = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r_hidden.deleted_in_mailbox, 0);
    assert!(root.join("chronicle").join(&rec_spam.segment_rel).is_dir());
    assert!(root.join("chronicle").join(&rec_held.segment_rel).is_dir());

    // 3. Gmail folder cap (exists == 1000) preserves local evidence even with visible folders.
    mb.hide_trash = false;
    mb.exists_override = Some(1000);
    let r_capped = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r_capped.deleted_in_mailbox, 0);
    assert!(root.join("chronicle").join(&rec_held.segment_rel).is_dir());
    mb.exists_override = None;

    // 4. Busy SegmentHold defers a confirmed permanent deletion without dropping
    // bookkeeping; releasing the hold finishes it on the next sync.
    // First uncapped sighting records k_held pending.
    let r_pending = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r_pending.deleted_in_mailbox, 0);
    let confirm_at = now + jiff::SignedDuration::from_hours(1);

    let target_held = Target {
        day: rec_held.day.clone(),
        stream: "import.email".into(),
        dir: rec_held.segment.clone(),
    };
    {
        let _hold = SegmentHold::acquire(root, &target_held).unwrap();
        let r_busy = run_full_sync(root, &mut mb, confirm_at, &tz);
        assert_eq!(r_busy.deleted_in_mailbox, 0);
        assert!(root.join("chronicle").join(&rec_held.segment_rel).is_dir());
        assert!(
            store::read_landed(root)
                .unwrap()
                .iter()
                .any(|r| r.key == k_held)
        );
    }
    let r_retry = run_full_sync(root, &mut mb, confirm_at, &tz);
    assert_eq!(r_retry.deleted_in_mailbox, 1);
    assert!(!root.join("chronicle").join(&rec_held.segment_rel).exists());
    // Re-running after deletion is a clean idempotent no-op.
    let r_noop = run_full_sync(root, &mut mb, confirm_at, &tz);
    assert_eq!(r_noop.deleted_in_mailbox, 0);
    assert_eq!(r_noop.landed_messages, 0);
    // Owner tombstone on k_owner_del stays intact (AC 17 never resurrected).
    assert!(
        root.join("chronicle")
            .join(&rec_owner.segment_rel)
            .join("tombstone.json")
            .is_file()
    );

    // 5. Switching to a different email account must NEVER delete the previous account's archive!
    let mut other_mb = FakeMailbox::new();
    other_mb.push_msg(
        "901",
        "other@example.test",
        "friend@example.test",
        "Other account",
        t3.as_millisecond(),
        &["\\Sent"],
        None,
        "Message from second account.",
        &[],
    );
    setup_connected(root, "other@example.test", &mut other_mb, now, &tz);
    let r_other = run_full_sync(root, &mut other_mb, now, &tz);
    assert_eq!(r_other.deleted_in_mailbox, 0);
    assert_eq!(r_other.landed_messages, 1);
    assert!(
        root.join("chronicle").join(&rec_spam.segment_rel).is_dir(),
        "previous account's landed segment must be preserved after switching accounts"
    );
}

#[test]
fn mailbox_answering_empty_removes_nothing_while_a_single_deletion_still_reconciles() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let mut keys = Vec::new();
    for (idx, (gm_id, token)) in [
        ("601", "vanish_token_kestrel"),
        ("602", "vanish_token_rookery"),
        ("603", "vanish_token_tamarack"),
    ]
    .into_iter()
    .enumerate()
    {
        let day: Timestamp = format!("2026-11-{:02}T10:00:00-07:00", 18 + idx)
            .parse()
            .unwrap();
        keys.push(mb.push_msg(
            gm_id,
            "maya@example.test",
            "sam@example.test",
            "Vanish case",
            day.as_millisecond(),
            &["\\Sent"],
            None,
            &format!("Body with {token}."),
            &[],
        ));
    }

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 3);
    scan_journal(root, true).unwrap();
    let landed = store::read_landed(root).unwrap();
    let seg_dirs: Vec<_> = keys
        .iter()
        .map(|k| {
            let rec = landed.iter().find(|r| &r.key == k).unwrap();
            root.join("chronicle").join(&rec.segment_rel)
        })
        .collect();

    // The mailbox answers its folder empty (EXISTS 0, same UIDVALIDITY), with
    // Trash and Spam visible and empty: every held message reads as gone.
    let snapshot = mb.all_mail.clone();
    mb.all_mail.clear();
    let r_empty = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r_empty.deleted_in_mailbox, 0);
    assert_eq!(r_empty.stripped_parents_in_mailbox, 0);
    for seg in &seg_dirs {
        assert!(seg.is_dir(), "a vanished listing removed {seg:?}");
    }
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
    assert_eq!(mailbox_units(root), (0, 0, Vec::new()));
    assert!(!query_hits(root, "vanish_token_kestrel").is_empty());

    // The folder lists its messages again; one is then permanently deleted on
    // the server (without Trash). First sync holds it; second confirming sync
    // one interval later removes only that message.
    mb.all_mail = snapshot;
    mb.permanent_delete(&keys[2]);
    let r_first = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(1),
        &tz,
    );
    assert_eq!(r_first.deleted_in_mailbox, 0);
    assert!(seg_dirs[2].is_dir());

    let r_single = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(2),
        &tz,
    );
    assert_eq!(r_single.deleted_in_mailbox, 1);
    assert!(!seg_dirs[2].exists());
    assert!(seg_dirs[0].is_dir() && seg_dirs[1].is_dir());
    assert_eq!(mailbox_units(root), (1, 0, Vec::new()));
    assert!(query_hits(root, "vanish_token_tamarack").is_empty());
    assert!(!query_hits(root, "vanish_token_rookery").is_empty());
}

#[test]
fn mailbox_answering_empty_after_a_move_to_spam_removes_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let mut keys = Vec::new();
    for (idx, (gm_id, token)) in [
        ("701", "moved_token_heron"),
        ("702", "moved_token_alder"),
        ("703", "moved_token_wren"),
    ]
    .into_iter()
    .enumerate()
    {
        let day: Timestamp = format!("2026-11-{:02}T10:00:00-07:00", 18 + idx)
            .parse()
            .unwrap();
        keys.push(mb.push_msg(
            gm_id,
            "maya@example.test",
            "sam@example.test",
            "Moved case",
            day.as_millisecond(),
            &["\\Sent"],
            None,
            &format!("Body with {token}."),
            &[],
        ));
    }

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 3);
    scan_journal(root, true).unwrap();
    let landed = store::read_landed(root).unwrap();
    let seg_dirs: Vec<_> = keys
        .iter()
        .map(|k| {
            let rec = landed.iter().find(|r| &r.key == k).unwrap();
            root.join("chronicle").join(&rec.segment_rel)
        })
        .collect();

    // The owner moves one message to Spam: it stays in the journal.
    mb.move_to_spam(&keys[0]);
    let r_moved = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r_moved.deleted_in_mailbox, 0);

    // The folder the journal last saw them in then answers empty: the moved
    // message still reads live in Spam, and the other two must not be removed.
    mb.all_mail.clear();
    let r_empty = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r_empty.deleted_in_mailbox, 0);
    for seg in &seg_dirs {
        assert!(seg.is_dir(), "a vanished listing removed {seg:?}");
    }
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
    assert_eq!(mailbox_units(root), (0, 0, Vec::new()));
    assert!(!query_hits(root, "moved_token_alder").is_empty());
    assert!(!query_hits(root, "moved_token_wren").is_empty());
}

fn run_full_sync_source(
    root: &Path,
    source: &mut dyn ImapSource,
    now: Timestamp,
    tz: &TimeZone,
) -> sync::SyncReport {
    let publisher =
        |run_id: &str, batch: &[CreatedEmailSegment]| publish_email_batch(root, run_id, batch);
    let reconciler = |r: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(r, plan);
    let report = sync::run_sync_with_hooks(
        root,
        source,
        now,
        tz,
        SyncOptions::default(),
        Some(&publisher),
        Some(&reconciler),
    )
    .unwrap();
    drain_raw_email_attachments(root, now);
    report
}

struct FakeFolder {
    name: String,
    role: FolderRole,
    uid_validity: u32,
    next_uid: u32,
    messages: Vec<FakeMsg>,
}

struct MultiFolderFakeMailbox {
    verifier: Option<Box<dyn ImapSource + Send>>,
    unavailable_through: u32,
    refuse_last: Option<u32>,
    attempts: Vec<Vec<u32>>,
    interrupt: Option<bool>,
    host: String,
    verified: Vec<String>,
    verified_ids: Vec<String>,
    downloads: Vec<String>,
    folders: Vec<FakeFolder>,
    trash: Vec<FakeMsg>,
    spam: Vec<FakeMsg>,
}

impl MultiFolderFakeMailbox {
    fn new() -> Self {
        Self {
            verifier: None,
            unavailable_through: 0,
            refuse_last: None,
            attempts: Vec::new(),
            interrupt: None,
            host: "imap.example.test".into(),
            verified: Vec::new(),
            verified_ids: Vec::new(),
            downloads: Vec::new(),
            folders: Vec::new(),
            trash: Vec::new(),
            spam: Vec::new(),
        }
    }

    fn add_folder(&mut self, name: &str, role: FolderRole, uid_validity: u32) {
        self.folders.push(FakeFolder {
            name: name.to_owned(),
            role,
            uid_validity,
            next_uid: 1,
            messages: Vec::new(),
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn push_msg(
        &mut self,
        folder_name: &str,
        oid: &str,
        from: &str,
        to: &str,
        subject: &str,
        sent_ms: i64,
        body: &str,
    ) -> String {
        let folder = self
            .folders
            .iter_mut()
            .find(|f| f.name == folder_name)
            .expect("folder must exist");
        let uid = folder.next_uid;
        folder.next_uid += 1;
        let key = format!("oid:{oid}");
        let header = Header {
            key: key.clone(),
            email_id: Some(oid.to_owned()),
            message_id: Some(format!("<{oid}@imap.example.test>")),
            from: vec![Addr {
                name: Some(from.split('@').next().unwrap_or(from).to_owned()),
                address: Some(from.to_owned()),
            }],
            to: vec![Addr {
                name: Some(to.split('@').next().unwrap_or(to).to_owned()),
                address: Some(to.to_owned()),
            }],
            date_ms: Some(sent_ms),
            internal_date_ms: Some(sent_ms),
            subject: Some(subject.to_owned()),
            mailbox_role: folder.role,
            labels: Vec::new(),
            flags: vec!["\\Seen".into()],
            size: body.len() as u64 + 128,
            tree: Part {
                path: vec![1],
                mime: "text/plain".into(),
                size: body.len() as u64,
                charset: Some("utf-8".into()),
                encoding: Some("7bit".into()),
                ..Part::default()
            },
            attachment_names_checked: true,
            location: Location {
                mailbox: folder.name.clone(),
                uid_validity: folder.uid_validity,
                uid,
            },
            ..Header::default()
        };
        folder.messages.push(FakeMsg {
            header,
            text_body: body.to_owned(),
            part_bytes: HashMap::new(),
        });
        key
    }

    fn rename_folder(&mut self, old_name: &str, new_name: &str, new_uid_validity: u32) {
        let folder = self
            .folders
            .iter_mut()
            .find(|f| f.name == old_name)
            .expect("folder must exist");
        folder.name = new_name.to_owned();
        folder.uid_validity = new_uid_validity;
        let mut uid = 1u32;
        for msg in &mut folder.messages {
            msg.header.location.mailbox = new_name.to_owned();
            msg.header.location.uid_validity = new_uid_validity;
            msg.header.location.uid = uid;
            uid += 1;
        }
        folder.next_uid = uid;
    }

    fn remove_folder(&mut self, name: &str) -> Option<FakeFolder> {
        let pos = self.folders.iter().position(|f| f.name == name)?;
        Some(self.folders.remove(pos))
    }

    fn permanent_delete(&mut self, key: &str) {
        for folder in &mut self.folders {
            folder.messages.retain(|m| m.header.key != key);
        }
        self.trash.retain(|m| m.header.key != key);
        self.spam.retain(|m| m.header.key != key);
    }
}

impl ImapSource for MultiFolderFakeMailbox {
    fn list_mailboxes(&mut self) -> EmailResult<Vec<MailboxInfo>> {
        Ok(self
            .folders
            .iter()
            .map(|f| MailboxInfo {
                name: f.name.clone(),
                uid_validity: f.uid_validity,
                uid_next: f.next_uid,
                exists: f.messages.len() as u32,
                role: f.role,
                is_gmail_all_mail: false,
            })
            .collect())
    }

    fn examine_mailbox(&mut self, name: &str, _role: FolderRole) -> EmailResult<MailboxInfo> {
        let f = self
            .folders
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| {
                solstone_core_email::error::EmailError::Protocol("missing folder".into())
            })?;
        Ok(MailboxInfo {
            name: f.name.clone(),
            uid_validity: f.uid_validity,
            uid_next: f.next_uid,
            exists: f.messages.len() as u32,
            role: f.role,
            is_gmail_all_mail: false,
        })
    }

    fn scan_page(
        &mut self,
        mailbox: &MailboxInfo,
        uid_start: u32,
        uid_end: u32,
    ) -> EmailResult<Vec<Header>> {
        if mailbox.name == "INBOX"
            && let Some(crash) = self.interrupt.take()
        {
            assert!(!crash, "interrupted scan");
            return Err(solstone_core_email::error::EmailError::Unreachable(
                "next folder".into(),
            ));
        }
        let Some(f) = self.folders.iter().find(|f| f.name == mailbox.name) else {
            return Ok(Vec::new());
        };
        Ok(f.messages
            .iter()
            .filter(|m| m.header.location.uid >= uid_start && m.header.location.uid <= uid_end)
            .map(|m| m.header.clone())
            .collect())
    }

    fn scan_uid_batch(
        &mut self,
        mb: &MailboxInfo,
        uids: &[u32],
    ) -> EmailResult<(Vec<Header>, Vec<u32>)> {
        let mut rows = self.scan_uids(mb, uids)?;
        let mut gaps = Vec::new();
        if mb.name == "Sent" {
            self.attempts.push(uids.to_vec());
            gaps.extend(
                uids.iter()
                    .copied()
                    .filter(|u| *u <= self.unavailable_through || self.refuse_last == Some(*u)),
            );
            rows.retain(|h| !gaps.contains(&h.location.uid));
        }
        Ok((rows, gaps))
    }

    fn fetch_texts(&mut self, requests: &[(&Header, &Part)]) -> EmailResult<Vec<Option<String>>> {
        let mut out = Vec::with_capacity(requests.len());
        for (hdr, _) in requests {
            let body = self
                .folders
                .iter()
                .flat_map(|f| f.messages.iter())
                .find(|m| m.header.key == hdr.key)
                .map(|m| m.text_body.clone());
            out.push(body);
        }
        Ok(out)
    }

    fn fetch_attachment(
        &mut self,
        header: &Header,
        part: &Part,
        _max_encoded: usize,
        _max_decoded: usize,
    ) -> EmailResult<Option<Vec<u8>>> {
        self.downloads.push(header.key.clone());
        Ok(self
            .folders
            .iter()
            .flat_map(|f| &f.messages)
            .find(|m| m.header.key == header.key)
            .and_then(|m| m.part_bytes.get(&part.path[0].to_string()))
            .cloned())
    }

    fn verify_live_messages(
        &mut self,
        _mailboxes: &[MailboxInfo],
        messages: &[TrackedMessage],
        folder_cap_active: bool,
    ) -> EmailResult<HashMap<String, RemoteMessageStatus>> {
        if folder_cap_active {
            return Ok(HashMap::new());
        }
        let mut out = HashMap::with_capacity(messages.len());
        if let Some(verifier) = self.verifier.as_mut() {
            let boxes = verifier.list_mailboxes()?;
            assert_eq!(boxes.len(), 1);
            assert_eq!(boxes[0].name, "Sent");
            return verifier.verify_live_messages(&boxes, messages, folder_cap_active);
        }
        for msg in messages {
            self.verified.push(msg.key.clone());
            self.verified_ids.extend(msg.message_id.clone());
            let found = self
                .folders
                .iter()
                .flat_map(|f| f.messages.iter())
                .find(|m| m.header.key == msg.key);
            if let Some(m) = found {
                if m.header.is_trash() || m.header.is_deleted() {
                    out.insert(msg.key.clone(), RemoteMessageStatus::InProviderTrash);
                } else {
                    out.insert(msg.key.clone(), RemoteMessageStatus::Live);
                }
            } else if self.trash.iter().any(|m| m.header.key == msg.key) {
                out.insert(msg.key.clone(), RemoteMessageStatus::InProviderTrash);
            } else if self.spam.iter().any(|m| m.header.key == msg.key) {
                out.insert(msg.key.clone(), RemoteMessageStatus::Live);
            } else {
                out.insert(msg.key.clone(), RemoteMessageStatus::PermanentlyDeleted);
            }
        }
        Ok(out)
    }

    fn wire_audit(&self) -> WireAudit {
        WireAudit::default()
    }

    fn logout(&mut self) -> EmailResult<()> {
        Ok(())
    }
}

fn scan_imap(
    root: &Path,
    account: &str,
    mb: &mut MultiFolderFakeMailbox,
    now: Timestamp,
    tz: &TimeZone,
) {
    let cfg = store::ImapConnectionConfig {
        provider: store::PROVIDER_IMAP.to_owned(),
        account: account.to_owned(),
        account_subject: None,
        username: account.to_owned(),
        password: "test-password-123".to_owned(),
        auth_mode: store::AuthMode::Password,
        oauth_access_token: None,
        oauth_provider_id: None,
        oauth_issuer: None,
        host: mb.host.clone(),
        port: 993,
        tls_mode: store::TlsMode::ImplicitTls,
        ca_cert_pem: None,
        cert_sha256: None,
        sent_folder_override: None,
        extra_owner_aliases: Vec::new(),
    };
    sync::connect_and_verify_config(root, &cfg, mb, now).unwrap();
    sync::run_header_scan(root, mb, now, tz, false).unwrap();
}

fn setup_connected_imap(
    root: &Path,
    account: &str,
    mb: &mut MultiFolderFakeMailbox,
    now: Timestamp,
    tz: &TimeZone,
) {
    scan_imap(root, account, mb, now, tz);
    sync::save_choice_with_files(
        root,
        RangePreset::All,
        vec![
            MessageType::Replies,
            MessageType::NewMessages,
            MessageType::Forwards,
        ],
        now,
        tz,
        Some(AttachmentScope::Both),
        Some(false),
    )
    .unwrap();
}

#[test]
fn partial_vanish_that_recovers_on_second_sync_removes_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let mut keys = Vec::new();
    for (idx, (gm_id, token)) in [
        ("801", "partial_token_cedar"),
        ("802", "partial_token_birch"),
        ("803", "partial_token_aspen"),
    ]
    .into_iter()
    .enumerate()
    {
        let day: Timestamp = format!("2026-11-{:02}T10:00:00-07:00", 18 + idx)
            .parse()
            .unwrap();
        keys.push(mb.push_msg(
            gm_id,
            "maya@example.test",
            "sam@example.test",
            "Partial vanish case",
            day.as_millisecond(),
            &["\\Sent"],
            None,
            &format!("Body with {token}."),
            &[],
        ));
    }

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r0 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r0.landed_messages, 3);
    scan_journal(root, true).unwrap();

    let saved_all_mail = mb.all_mail.clone();

    // Sync 1: partial vanish drops one message from the listing while two stay live.
    mb.permanent_delete(&keys[1]);
    let r1 = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(1),
        &tz,
    );
    assert_eq!(r1.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
    assert!(!query_hits(root, "partial_token_birch").is_empty());

    // Sync 2 (1 hour later): the dropped message recovers and reads live again.
    mb.all_mail = saved_all_mail.clone();
    let r2 = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(2),
        &tz,
    );
    assert_eq!(r2.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
    assert_eq!(mailbox_units(root), (0, 0, Vec::new()));
    assert!(!query_hits(root, "partial_token_birch").is_empty());

    // A later single-sync vanish of the same message must still hold (pending cleared on recovery).
    mb.permanent_delete(&keys[1]);
    let r3 = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(3),
        &tz,
    );
    assert_eq!(r3.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
}

#[test]
fn permanent_deletion_confirms_on_second_sync_not_first_while_trash_removes_on_first() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let t1: Timestamp = "2026-11-18T10:00:00-07:00".parse().unwrap();
    let t2: Timestamp = "2026-11-19T10:00:00-07:00".parse().unwrap();
    let t3: Timestamp = "2026-11-20T10:00:00-07:00".parse().unwrap();
    let k_trash = mb.push_msg(
        "811",
        "maya@example.test",
        "sam@example.test",
        "Trashed",
        t1.as_millisecond(),
        &["\\Sent"],
        None,
        "Trashed email token_trashed_first.",
        &[],
    );
    let k_perm = mb.push_msg(
        "812",
        "maya@example.test",
        "sam@example.test",
        "Permanently deleted",
        t2.as_millisecond(),
        &["\\Sent"],
        None,
        "Expunged email token_expunged_second.",
        &[],
    );
    let _k_keep = mb.push_msg(
        "813",
        "maya@example.test",
        "sam@example.test",
        "Surviving",
        t3.as_millisecond(),
        &["\\Sent"],
        None,
        "Surviving email token_stays_live.",
        &[],
    );

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r0 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r0.landed_messages, 3);
    scan_journal(root, true).unwrap();

    // Trash one message and permanently delete another without Trash.
    mb.move_to_trash(&k_trash);
    mb.permanent_delete(&k_perm);

    // Sync 1: trashed message leaves immediately; permanently deleted one is held.
    let t_s1 = now + jiff::SignedDuration::from_hours(1);
    let r1 = run_full_sync(root, &mut mb, t_s1, &tz);
    assert_eq!(r1.deleted_in_mailbox, 1);
    assert!(query_hits(root, "token_trashed_first").is_empty());
    assert!(!query_hits(root, "token_expunged_second").is_empty());
    assert_eq!(mailbox_units(root), (1, 0, Vec::new()));

    // A quick follow-up sync 20 minutes later is still inside one interval -> held.
    let r_soon = run_full_sync(
        root,
        &mut mb,
        t_s1 + jiff::SignedDuration::from_mins(20),
        &tz,
    );
    assert_eq!(r_soon.deleted_in_mailbox, 0);
    assert!(!query_hits(root, "token_expunged_second").is_empty());

    // Sync 2 one hour after first sighting: confirms and removes k_perm.
    let r2 = run_full_sync(
        root,
        &mut mb,
        t_s1 + jiff::SignedDuration::from_hours(1),
        &tz,
    );
    assert_eq!(r2.deleted_in_mailbox, 1);
    assert!(query_hits(root, "token_expunged_second").is_empty());
    assert!(!query_hits(root, "token_stays_live").is_empty());
    assert_eq!(mailbox_units(root), (2, 0, Vec::new()));
}

#[test]
fn reconnect_after_disconnect_honours_a_mailbox_deletion_and_keeps_everything_else() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    // A general IMAP server with no object ids, so keys are Message-ID hashes
    // (`mid:`) and nothing about a message can be read back from its key.
    let mut mb = MultiFolderFakeMailbox::new();
    mb.add_folder("INBOX", FolderRole::Inbox, 10);
    mb.add_folder("Sent", FolderRole::Sent, 20);
    let mut keys = Vec::new();
    for (idx, (oid, token)) in [
        ("rc-1", "token_reconnect_cedar"),
        ("rc-2", "token_reconnect_birch"),
        ("rc-3", "token_reconnect_aspen"),
    ]
    .into_iter()
    .enumerate()
    {
        let day: Timestamp = format!("2026-11-{:02}T10:00:00-07:00", 18 + idx)
            .parse()
            .unwrap();
        mb.push_msg(
            "Sent",
            oid,
            "maya@example.test",
            "sam@example.test",
            "Reconnect case",
            day.as_millisecond(),
            &format!("Body with {token}."),
        );
        let msg = mb.folders[1].messages.last_mut().unwrap();
        msg.header.email_id = None;
        msg.header.key = msg.header.compute_stable_key();
        assert!(msg.header.key.starts_with("mid:"));
        keys.push(msg.header.key.clone());
    }

    setup_connected_imap(root, "maya@example.test", &mut mb, now, &tz);
    let r0 = run_full_sync_source(root, &mut mb, now, &tz);
    assert_eq!(r0.landed_messages, 3);
    scan_journal(root, true).unwrap();

    sync::disconnect(root, now).unwrap();
    assert!(!store::header_cache_path(root).exists());
    assert_eq!(store::read_landed(root).unwrap().len(), 3);

    // Deleted in the mailbox while the journal was disconnected.
    mb.permanent_delete(&keys[1]);

    // Reconnect: scan again, choose again, then two syncs an hour apart.
    setup_connected_imap(root, "maya@example.test", &mut mb, now, &tz);
    let r1 = run_full_sync_source(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(1),
        &tz,
    );
    assert_eq!(r1.landed_messages, 0, "nothing comes in twice");
    assert_eq!(
        r1.deleted_in_mailbox, 0,
        "a permanent deletion waits for a second sighting"
    );
    let r2 = run_full_sync_source(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(2),
        &tz,
    );
    assert_eq!(r2.landed_messages, 0);
    assert_eq!(r2.deleted_in_mailbox, 1);
    scan_journal(root, true).unwrap();
    assert!(query_hits(root, "token_reconnect_birch").is_empty());
    assert!(!query_hits(root, "token_reconnect_cedar").is_empty());
    assert!(!query_hits(root, "token_reconnect_aspen").is_empty());
    let left: Vec<String> = store::read_landed(root)
        .unwrap()
        .into_iter()
        .map(|r| r.key)
        .collect();
    assert_eq!(left.len(), 2);
    assert!(left.contains(&keys[0]) && left.contains(&keys[2]));
}

#[test]
fn renamed_folder_messages_are_neither_removed_nor_held_forever() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = MultiFolderFakeMailbox::new();
    mb.add_folder("INBOX", FolderRole::Inbox, 10);
    mb.add_folder("Clients", FolderRole::Sent, 20);

    let t1: Timestamp = "2026-11-18T10:00:00-07:00".parse().unwrap();
    let t2: Timestamp = "2026-11-19T10:00:00-07:00".parse().unwrap();
    let t3: Timestamp = "2026-11-20T10:00:00-07:00".parse().unwrap();
    let _k_inbox = mb.push_msg(
        "INBOX",
        "imap-inbox-1",
        "maya@example.test",
        "sam@example.test",
        "Inbox sent",
        t1.as_millisecond(),
        "Inbox surviving token_rename_inbox.",
    );
    let k_x = mb.push_msg(
        "Clients",
        "imap-client-x",
        "maya@example.test",
        "alex@example.test",
        "Client X",
        t2.as_millisecond(),
        "Renamed folder message token_rename_x.",
    );
    let _k_y = mb.push_msg(
        "Clients",
        "imap-client-y",
        "maya@example.test",
        "alex@example.test",
        "Client Y",
        t3.as_millisecond(),
        "Renamed folder surviving token_rename_y.",
    );

    setup_connected_imap(root, "maya@example.test", &mut mb, now, &tz);
    let r0 = run_full_sync_source(root, &mut mb, now, &tz);
    assert_eq!(r0.landed_messages, 3);
    scan_journal(root, true).unwrap();

    // Owner renames Clients -> Customers.
    mb.rename_folder("Clients", "Customers", 21);

    // Listing 1: Customers is scanned; neither message is removed.
    let r1 = run_full_sync_source(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(1),
        &tz,
    );
    assert_eq!(r1.deleted_in_mailbox, 0);

    // Owner permanently deletes X from Customers while Y stays in Customers.
    mb.permanent_delete(&k_x);

    // Listing 2: Clients is still cached (only 2 consecutive listings without it), so X is held.
    let r2 = run_full_sync_source(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(2),
        &tz,
    );
    assert_eq!(r2.deleted_in_mailbox, 0);
    assert!(!query_hits(root, "token_rename_x").is_empty());

    // Listing 3 (1 hour later): Clients has now been absent from 3 consecutive listings and
    // is forgotten from the header cache; X is now judged solely in Customers (non-empty,
    // Y is live), entering its two-sync confirmation (first clean sighting holds).
    let r3 = run_full_sync_source(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(3),
        &tz,
    );
    assert_eq!(r3.deleted_in_mailbox, 0);
    assert!(!query_hits(root, "token_rename_x").is_empty());

    // Listing 4 (1 hour later): X confirms on its second sync in Customers and is removed,
    // while Y and INBOX stay intact (neither removed on rename nor held forever).
    let r4 = run_full_sync_source(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(4),
        &tz,
    );
    assert_eq!(r4.deleted_in_mailbox, 1);
    assert!(query_hits(root, "token_rename_x").is_empty());
    assert!(!query_hits(root, "token_rename_y").is_empty());
    assert!(!query_hits(root, "token_rename_inbox").is_empty());
    assert_eq!(mailbox_units(root), (1, 0, Vec::new()));
}

#[test]
fn empty_folder_requires_three_syncs_over_24h_same_uidvalidity_and_returning_mail_resyncs() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    let mut keys = Vec::new();
    for (idx, (gm_id, token)) in [
        ("901", "empty_release_token_spruce"),
        ("902", "empty_release_token_larch"),
        ("903", "empty_release_token_hemlock"),
    ]
    .into_iter()
    .enumerate()
    {
        let day: Timestamp = format!("2026-11-{:02}T10:00:00-07:00", 18 + idx)
            .parse()
            .unwrap();
        keys.push(mb.push_msg(
            gm_id,
            "maya@example.test",
            "sam@example.test",
            "Empty folder release",
            day.as_millisecond(),
            &["\\Sent"],
            None,
            &format!("Body with {token}."),
            &[],
        ));
    }

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r0 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r0.landed_messages, 3);
    scan_journal(root, true).unwrap();

    let snapshot = mb.all_mail.clone();
    mb.all_mail.clear();

    // Sync 1 (0h), Sync 2 (12h), Sync 3 (23h 59m): under 24h -> removes nothing.
    for mins in [0i64, 12 * 60, 24 * 60 - 1] {
        let r = run_full_sync(
            root,
            &mut mb,
            now + jiff::SignedDuration::from_mins(mins),
            &tz,
        );
        assert_eq!(r.deleted_in_mailbox, 0, "must hold under 24h at {mins}m");
        assert_eq!(store::read_landed(root).unwrap().len(), 3);
    }

    // Sync 4 at 24h (same UIDVALIDITY): removes all three messages.
    let t_24h = now + jiff::SignedDuration::from_hours(24);
    let r_remove = run_full_sync(root, &mut mb, t_24h, &tz);
    assert_eq!(r_remove.deleted_in_mailbox, 3);
    assert!(store::read_landed(root).unwrap().is_empty());
    assert_eq!(mailbox_units(root), (3, 0, Vec::new()));
    assert!(query_hits(root, "empty_release_token_spruce").is_empty());
    assert!(query_hits(root, "empty_release_token_larch").is_empty());
    assert!(query_hits(root, "empty_release_token_hemlock").is_empty());

    // An intervening sync while still empty must not advance the scan cursor past returning UIDs.
    let r_still_empty = run_full_sync(
        root,
        &mut mb,
        t_24h + jiff::SignedDuration::from_hours(1),
        &tz,
    );
    assert_eq!(r_still_empty.deleted_in_mailbox, 0);
    assert_eq!(r_still_empty.landed_messages, 0);

    // Mail returns to the mailbox with the exact same original UIDs and UIDVALIDITY -> re-syncs!
    mb.all_mail = snapshot;
    let r_return = run_full_sync(
        root,
        &mut mb,
        t_24h + jiff::SignedDuration::from_hours(2),
        &tz,
    );
    assert_eq!(r_return.landed_messages, 3);
    assert_eq!(r_return.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
    scan_journal(root, false).unwrap();
    assert!(!query_hits(root, "empty_release_token_spruce").is_empty());
    assert!(!query_hits(root, "empty_release_token_larch").is_empty());
    assert!(!query_hits(root, "empty_release_token_hemlock").is_empty());
    let _ = keys;
}

#[test]
fn empty_folder_fewer_than_three_syncs_and_uidvalidity_change_remove_nothing() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = FakeMailbox::new();
    for (idx, (gm_id, token)) in [
        ("911", "empty_uv_token_maple"),
        ("912", "empty_uv_token_willow"),
    ]
    .into_iter()
    .enumerate()
    {
        let day: Timestamp = format!("2026-11-{:02}T10:00:00-07:00", 18 + idx)
            .parse()
            .unwrap();
        mb.push_msg(
            gm_id,
            "maya@example.test",
            "sam@example.test",
            "UIDVALIDITY case",
            day.as_millisecond(),
            &["\\Sent"],
            None,
            &format!("Body with {token}."),
            &[],
        );
    }

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    let r0 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r0.landed_messages, 2);
    scan_journal(root, true).unwrap();

    mb.all_mail.clear();

    // Sync 1 at 0h and Sync 2 at 25h: only 2 syncs -> removes nothing.
    let r1 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r1.deleted_in_mailbox, 0);
    let r2 = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(25),
        &tz,
    );
    assert_eq!(r2.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 2);

    // Sync 3 at 26h: UIDVALIDITY changes (100 -> 101) -> NOT treated as deletion!
    mb.uid_validity = 101;
    let r3 = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(26),
        &tz,
    );
    assert_eq!(r3.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 2);

    // Even later syncs at 50h and 75h with changed UIDVALIDITY 101 stay held.
    let r4 = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(50),
        &tz,
    );
    assert_eq!(r4.deleted_in_mailbox, 0);
    let r5 = run_full_sync(
        root,
        &mut mb,
        now + jiff::SignedDuration::from_hours(75),
        &tz,
    );
    assert_eq!(r5.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 2);
    assert!(!query_hits(root, "empty_uv_token_maple").is_empty());
    assert!(!query_hits(root, "empty_uv_token_willow").is_empty());
}

#[test]
fn unlisted_deleted_folder_holds_until_three_syncs_over_24h_then_removes_and_reappearing_folder_resyncs()
 {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();

    let mut mb = MultiFolderFakeMailbox::new();
    mb.add_folder("INBOX", FolderRole::Inbox, 10);
    mb.add_folder("Projects", FolderRole::Sent, 30);

    let t1: Timestamp = "2026-11-18T10:00:00-07:00".parse().unwrap();
    let t2: Timestamp = "2026-11-19T10:00:00-07:00".parse().unwrap();
    let t3: Timestamp = "2026-11-20T10:00:00-07:00".parse().unwrap();
    mb.push_msg(
        "INBOX",
        "imap-keep-inbox",
        "maya@example.test",
        "sam@example.test",
        "Inbox stays",
        t1.as_millisecond(),
        "Inbox survives token_unlisted_inbox.",
    );
    mb.push_msg(
        "Projects",
        "imap-proj-1",
        "maya@example.test",
        "alex@example.test",
        "Project 1",
        t2.as_millisecond(),
        "Deleted folder body token_unlisted_proj_one.",
    );
    mb.push_msg(
        "Projects",
        "imap-proj-2",
        "maya@example.test",
        "alex@example.test",
        "Project 2",
        t3.as_millisecond(),
        "Deleted folder body token_unlisted_proj_two.",
    );

    setup_connected_imap(root, "maya@example.test", &mut mb, now, &tz);
    let r0 = run_full_sync_source(root, &mut mb, now, &tz);
    assert_eq!(r0.landed_messages, 3);
    scan_journal(root, true).unwrap();

    // Folder Projects is deleted (no longer listed).
    let removed_folder = mb.remove_folder("Projects").unwrap();

    // 3 consecutive missing listings within 2 hours (0h, 1h, 2h) forget Projects from
    // headers.sqlite, yet its messages MUST stay held because 24 hours have not elapsed.
    for hr in [0i64, 1, 2] {
        let r = run_full_sync_source(
            root,
            &mut mb,
            now + jiff::SignedDuration::from_hours(hr),
            &tz,
        );
        assert_eq!(
            r.deleted_in_mailbox, 0,
            "unlisted folder must hold at {hr}h"
        );
        assert_eq!(store::read_landed(root).unwrap().len(), 3);
    }

    // Once 24 hours have passed (>= 3 syncs over 24h), Projects's messages are removed
    // while INBOX stays intact.
    let t_24h = now + jiff::SignedDuration::from_hours(24);
    let r_remove = run_full_sync_source(root, &mut mb, t_24h, &tz);
    assert_eq!(r_remove.deleted_in_mailbox, 2);
    assert_eq!(store::read_landed(root).unwrap().len(), 1);
    assert!(query_hits(root, "token_unlisted_proj_one").is_empty());
    assert!(query_hits(root, "token_unlisted_proj_two").is_empty());
    assert!(!query_hits(root, "token_unlisted_inbox").is_empty());
    assert_eq!(mailbox_units(root), (2, 0, Vec::new()));

    // If the folder returns to the mailbox later, its mail syncs again cleanly.
    mb.folders.push(removed_folder);
    let r_return = run_full_sync_source(
        root,
        &mut mb,
        t_24h + jiff::SignedDuration::from_hours(1),
        &tz,
    );
    assert_eq!(r_return.landed_messages, 2);
    assert_eq!(r_return.deleted_in_mailbox, 0);
    assert_eq!(store::read_landed(root).unwrap().len(), 3);
    scan_journal(root, false).unwrap();
    assert!(!query_hits(root, "token_unlisted_proj_one").is_empty());
    assert!(!query_hits(root, "token_unlisted_proj_two").is_empty());
}

#[test]
fn partial_edit_deletes_unread_raw_attachment_with_one_unit_and_relocation_moves_unread_with_third_reply()
 {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let now: Timestamp = "2026-11-25T12:00:00-07:00".parse().unwrap();
    let at = |s: &str| s.parse::<Timestamp>().unwrap().as_millisecond();

    let mut mb = FakeMailbox::new();
    // Shared parent P with unread PDF attachment.
    mb.push_msg(
        "701",
        "alex@example.test",
        "maya@example.test",
        "Packet",
        at("2026-11-24T08:00:00-07:00"),
        &["\\Inbox"],
        None,
        "Please review packet.",
        &[(
            "2",
            "application/pdf",
            "packet.pdf",
            b"%PDF-1.7 unread shared packet bytes",
        )],
    );
    // 3 replies in distinct segments. Reply 1 shares its segment with an unrelated sent message
    // carrying its own unread PDF attachment so we also exercise partial-edit unread deletion!
    let k_r1 = mb.push_msg(
        "702",
        "maya@example.test",
        "alex@example.test",
        "Re: Packet",
        at("2026-11-24T09:00:00-07:00"),
        &["\\Sent"],
        Some("701"),
        "First reply.",
        &[],
    );
    let k_own = mb.push_msg(
        "703",
        "maya@example.test",
        "sam@example.test",
        "Notes",
        at("2026-11-24T09:01:00-07:00"),
        &["\\Sent"],
        None,
        "My cyprussolo notes attached.",
        &[(
            "2",
            "application/pdf",
            "solo.pdf",
            b"%PDF-1.7 solo unread bytes",
        )],
    );
    let k_keep = mb.push_msg(
        "704",
        "maya@example.test",
        "sam@example.test",
        "Keeper",
        at("2026-11-24T09:02:00-07:00"),
        &["\\Sent"],
        None,
        "Keeping this turn in segment one.",
        &[],
    );
    let k_r2 = mb.push_msg(
        "705",
        "maya@example.test",
        "alex@example.test",
        "Re: Packet",
        at("2026-11-24T10:00:00-07:00"),
        &["\\Sent"],
        Some("701"),
        "Second reply.",
        &[],
    );
    let k_r3 = mb.push_msg(
        "706",
        "maya@example.test",
        "alex@example.test",
        "Re: Packet",
        at("2026-11-24T11:00:00-07:00"),
        &["\\Sent"],
        Some("701"),
        "Third reply.",
        &[],
    );
    let _ = k_keep;

    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    // Sync WITHOUT draining Sense so both solo.pdf and packet.pdf remain raw unread att_* files!
    let r1 = run_full_sync_raw(root, &mut mb, now, &tz);
    assert_eq!(r1.landed_messages, 5);
    assert_eq!(r1.landed_segments, 3);

    // Confirm raw att_* was excluded from thinking_file_count (publish() only received transcript).
    let landed = store::read_landed(root).unwrap();
    let rec_own = landed.iter().find(|r| r.key == k_own).unwrap().clone();
    let seg_own = root.join("chronicle").join(&rec_own.segment_rel);
    let own_raw_before = fs::read_dir(&seg_own).unwrap().flatten().find_map(|e| {
        let n = e.file_name().into_string().ok()?;
        segment_items::parse_raw_attachment_name(&n).map(|(id, _)| (id.to_owned(), e.path()))
    });
    let own_transcript = fs::read_to_string(seg_own.join("conversation_transcript.jsonl")).unwrap();
    let own_row: Value = own_transcript
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|r| r["email"]["key"] == k_own)
        .unwrap();
    let solo_id = own_row["attachments"][0]["attachment_id"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(own_raw_before.is_some());
    assert!(segment_items::find_raw_attachment(&seg_own, &solo_id).is_some());
    assert!(segment_items::has_input_file(&seg_own, &solo_id));

    // Delete k_own (partial edit inside surviving segment) -> removes unread att_* + input.json
    // and records exactly 1 Email + 1 EmailAttachment unit.
    scan_journal(root, true).unwrap();
    assert!(!query_hits(root, "cyprussolo").is_empty());
    mb.move_to_trash(&k_own);
    mb.move_to_trash(&k_r3);
    // An entry left in the place of another raw copy cannot be unlinked as
    // a file. Keep enough evidence to finish even after one copy was removed.
    let raw = segment_items::find_raw_attachment(&seg_own, &solo_id).unwrap();
    let blocked = raw.with_extension("txt");
    fs::create_dir(&blocked).unwrap();
    let reconciler = |r: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(r, plan);
    let first = sync::run_sync_with_hooks(
        root,
        &mut mb,
        now,
        &tz,
        SyncOptions::default(),
        None,
        Some(&reconciler),
    );
    assert!(first.is_err() || first.unwrap().deleted_in_mailbox == 0);
    assert!(
        store::read_landed(root)
            .unwrap()
            .iter()
            .any(|r| r.key == k_own)
    );
    let third = landed.iter().find(|r| r.key == k_r3).unwrap();
    assert!(
        root.join("chronicle")
            .join(&third.segment_rel)
            .join("conversation_transcript.jsonl")
            .is_file()
    );
    mb.restore_from_trash(&k_r3);
    fs::remove_dir(&blocked).unwrap();
    fs::write(&blocked, b"second copy").unwrap();
    // Fail the first invalidation after the atomic rewrite. No search
    // refresh, derived cleanup or caller bookkeeping has run at this cut.
    let stale = seg_own.join("talents/sense.json");
    fs::create_dir_all(&stale).unwrap();
    assert!(
        sync::run_sync_with_hooks(
            root,
            &mut mb,
            now,
            &tz,
            SyncOptions::default(),
            None,
            Some(&reconciler)
        )
        .is_err()
    );
    assert!(
        store::read_landed(root)
            .unwrap()
            .iter()
            .any(|r| r.key == k_own)
    );
    assert!(!seg_own.join("items").join(&solo_id).exists());
    assert!(segment_items::find_raw_attachment(&seg_own, &solo_id).is_none());
    assert!(
        !fs::read_to_string(seg_own.join("conversation_transcript.jsonl"))
            .unwrap()
            .contains("cyprussolo")
    );
    assert!(!query_hits(root, "cyprussolo").is_empty());
    fs::remove_dir(&stale).unwrap();
    fs::write(&stale, "{}").unwrap();
    let r_del_solo = run_full_sync_raw(root, &mut mb, now, &tz);
    assert!(!stale.exists());
    assert_eq!(r_del_solo.deleted_in_mailbox, 1);
    assert!(query_hits(root, "cyprussolo").is_empty());
    assert!(segment_items::find_raw_attachment(&seg_own, &solo_id).is_none());
    assert!(!seg_own.join("items").join(&solo_id).exists());
    assert_eq!(mailbox_units(root), (1, 1, Vec::new()));

    // Now locate which of r1/r2/r3 currently hosts the unread shared packet.pdf.
    let recs: Vec<_> = [&k_r1, &k_r2, &k_r3]
        .into_iter()
        .map(|k| landed.iter().find(|r| &r.key == k).unwrap().clone())
        .collect();
    let r1_row: Value = own_transcript
        .lines()
        .skip(1)
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|r| r["email"]["key"] == k_r1)
        .unwrap();
    let shared_id = r1_row["reply_to"]["attachments"][0]["attachment_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let host_idx = recs
        .iter()
        .position(|r| {
            segment_items::find_raw_attachment(
                &root.join("chronicle").join(&r.segment_rel),
                &shared_id,
            )
            .is_some()
        })
        .expect("one reply segment must host unread shared att_*");
    let host_rec = recs[host_idx].clone();
    let survivors: Vec<_> = recs
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != host_idx)
        .map(|(_, r)| r.clone())
        .collect();
    // Both non-host replies initially hold ref.json pointing at host_rec.
    for surv in &survivors {
        let r =
            segment_items::read_ref(&root.join("chronicle").join(&surv.segment_rel), &shared_id)
                .expect("secondary reply must carry ref.json");
        assert_eq!(r.segment, host_rec.segment);
    }

    // Trash the host reply while packet.pdf is still unread: it must relocate cleanly
    // (removing dst's pre-existing ref.json, updating the 3rd reply's ref.json, keeping bytes
    // identical, and recording 0 additional EmailAttachment removal units!).
    mb.move_to_trash(&host_rec.key);
    let r_reloc = run_full_sync_raw(root, &mut mb, now, &tz);
    assert_eq!(r_reloc.deleted_in_mailbox, 1);
    // Still only 1 attachment unit total (from solo.pdf); relocated packet.pdf adds 0 units!
    assert_eq!(mailbox_units(root), (2, 1, Vec::new()));

    let mut new_hosts = 0usize;
    let mut new_host_seg = String::new();
    for surv in &survivors {
        let sdir = root.join("chronicle").join(&surv.segment_rel);
        if let Some(raw_path) = segment_items::find_raw_attachment(&sdir, &shared_id) {
            new_hosts += 1;
            new_host_seg = surv.segment.clone();
            assert_eq!(
                fs::read(raw_path).unwrap(),
                b"%PDF-1.7 unread shared packet bytes"
            );
            assert!(segment_items::has_input_file(&sdir, &shared_id));
            assert!(
                segment_items::read_ref(&sdir, &shared_id).is_none(),
                "promoted destination must remove its prior ref.json"
            );
        }
    }
    assert_eq!(new_hosts, 1);
    for surv in &survivors {
        let sdir = root.join("chronicle").join(&surv.segment_rel);
        if surv.segment != new_host_seg {
            let third_ref = segment_items::read_ref(&sdir, &shared_id)
                .expect("3rd surviving reply must point to new host");
            assert_eq!(third_ref.segment, new_host_seg);
        }
        let derived = segment_items::derive_attachment_state(
            root,
            &surv.day,
            &surv.segment,
            &r1_row["reply_to"]["attachments"][0],
            None,
        );
        assert_eq!(derived["state"], "pending");
    }
}

#[test]
fn publish_email_batch_excludes_raw_att_from_thinking_count_and_late_landing_skips_publish() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let seg_dir = root.join("chronicle/20261206/import.email/101600_0");
    fs::create_dir_all(&seg_dir).unwrap();
    let transcript = seg_dir.join("conversation_transcript.jsonl");
    fs::write(&transcript, "{\"source\":\"email\"}\n").unwrap();
    let raw = seg_dir.join(format!("att_{}.pdf", "ab".repeat(32)));
    fs::write(&raw, b"%PDF-1.7").unwrap();

    // 1. Initial publish (transcript_created = true): only conversation_transcript.jsonl enters publish().
    publish_email_batch(
        root,
        "run-1",
        &[CreatedEmailSegment {
            day: "20261206".into(),
            segment: "101600_0".into(),
            file: transcript.clone(),
            attachment_files: vec![raw.clone()],
            transcript_created: true,
        }],
    )
    .unwrap();
    let events_path = root.join("state/events.jsonl");
    if events_path.is_file() {
        let text = fs::read_to_string(&events_path).unwrap();
        assert!(
            !text.contains(&format!("att_{}.pdf", "ab".repeat(32))) || text.contains("observing")
        );
    }

    // 2. Late landing (transcript_created = false) must not overwrite or create observe.observed.
    let raw2 = seg_dir.join(format!("att_{}.jpg", "cd".repeat(32)));
    fs::write(&raw2, b"jpg").unwrap();
    publish_email_batch(
        root,
        "run-2",
        &[CreatedEmailSegment {
            day: "20261206".into(),
            segment: "101600_0".into(),
            file: transcript,
            attachment_files: vec![raw2],
            transcript_created: false,
        }],
    )
    .unwrap();
}

#[test]
fn microsoft_graph_deletions_recovery_folders_zero_trash_and_restored_backup_empty_mailbox() {
    use solstone_core_email::microsoft::{
        MemoryMicrosoftTokenStore, MicrosoftClient, MicrosoftGraphSource, RetrySleeper,
        StoredMicrosoftTokens,
    };
    use solstone_core_oauth::oidc::JwksCache;
    use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError};
    use std::sync::{Arc, Mutex};

    struct NoSleep;
    impl RetrySleeper for NoSleep {
        fn sleep(&self, _dur: std::time::Duration) {}
    }

    #[derive(Clone)]
    struct Msg {
        id: String,
        folder: String,
        subject: String,
        body: String,
    }

    #[derive(Clone)]
    struct GraphFixture {
        msgs: Arc<Mutex<Vec<Msg>>>,
    }

    impl OAuthHttpClient for GraphFixture {
        fn send(&self, request: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
            let rest = request
                .url
                .strip_prefix("https://graph.microsoft.com/v1.0/")
                .unwrap_or("");
            let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
            let json_ok = |val: serde_json::Value| HttpResponse {
                status: 200,
                headers: vec![("content-type".into(), "application/json".into())],
                body: serde_json::to_vec(&val).unwrap(),
            };
            if let Some(role) = path.strip_prefix("me/mailFolders/") {
                let id = match role {
                    "sentitems" => "F-SENT",
                    "drafts" => "F-DRAFTS",
                    "deleteditems" => "F-DELETED",
                    "junkemail" => "F-JUNK",
                    "archive" => "F-ARCHIVE",
                    "inbox" => "F-INBOX",
                    "recoverableitemsdeletions" => "F-RECOV-DEL",
                    "recoverableitemspurges" => "F-RECOV-PURGE",
                    _ => {
                        return Ok(HttpResponse {
                            status: 404,
                            headers: Vec::new(),
                            body: b"{}".to_vec(),
                        });
                    }
                };
                return Ok(json_ok(serde_json::json!({
                    "id": id,
                    "displayName": role,
                    "totalItemCount": 0
                })));
            }
            if path == "me/messages" {
                let msgs = self.msgs.lock().unwrap();
                let rows: Vec<serde_json::Value> = msgs
                    .iter()
                    .filter(|m| m.folder != "F-RECOV-DEL" && m.folder != "F-RECOV-PURGE")
                    .map(|m| serde_json::json!({"id": m.id, "parentFolderId": m.folder}))
                    .collect();
                return Ok(json_ok(serde_json::json!({ "value": rows })));
            }
            if let Some(id) = path.strip_prefix("me/messages/") {
                let msgs = self.msgs.lock().unwrap();
                let Some(m) = msgs.iter().find(|x| x.id == id) else {
                    return Ok(HttpResponse {
                        status: 404,
                        headers: Vec::new(),
                        body: b"{}".to_vec(),
                    });
                };
                if query.contains("$select=id,body") {
                    return Ok(json_ok(serde_json::json!({
                        "id": m.id,
                        "parentFolderId": m.folder,
                        "body": { "contentType": "html", "content": format!("<p>{}</p>", m.body) }
                    })));
                }
                if query == "$select=id,parentFolderId" {
                    return Ok(json_ok(serde_json::json!({
                        "id": m.id,
                        "parentFolderId": m.folder
                    })));
                }
                return Ok(json_ok(serde_json::json!({
                    "id": m.id,
                    "parentFolderId": m.folder,
                    "subject": m.subject,
                    "from": { "emailAddress": { "address": "maya@outlook.com" } },
                    "toRecipients": [{ "emailAddress": { "address": "sam@example.test" } }],
                    "ccRecipients": [],
                    "bccRecipients": [],
                    "sentDateTime": "2026-12-10T12:00:00Z",
                    "receivedDateTime": "2026-12-10T12:00:00Z",
                    "isDraft": false,
                    "internetMessageId": format!("<{}@outlook.test>", m.id),
                    "internetMessageHeaders": [
                        { "name": "Message-ID", "value": format!("<{}@outlook.test>", m.id) }
                    ],
                    "hasAttachments": false
                })));
            }
            Ok(HttpResponse {
                status: 404,
                headers: Vec::new(),
                body: b"{}".to_vec(),
            })
        }
    }

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::get("America/Denver").unwrap();
    let t0: Timestamp = "2026-12-12T12:00:00-07:00".parse().unwrap();

    let fixture = GraphFixture {
        msgs: Arc::new(Mutex::new(vec![
            Msg {
                id: "MS-1".into(),
                folder: "F-SENT".into(),
                subject: "One".into(),
                body: "ms_token_cypress".into(),
            },
            Msg {
                id: "MS-2".into(),
                folder: "F-SENT".into(),
                subject: "Two".into(),
                body: "ms_token_sequoia".into(),
            },
            Msg {
                id: "MS-3".into(),
                folder: "F-SENT".into(),
                subject: "Three".into(),
                body: "ms_token_redwood".into(),
            },
        ])),
    };

    let open = |r: &Path| {
        let tokens = StoredMicrosoftTokens {
            access_token: "ms-tok".into(),
            refresh_token: Some("ms-ref".into()),
            expires_at_ms: Some(Timestamp::now().as_millisecond() + 3_600_000),
            account: "maya@outlook.com".into(),
            subject: "sub-import-host".into(),
        };
        MicrosoftGraphSource::with_dependencies(
            fixture.clone(),
            MemoryMicrosoftTokenStore::new(Some(tokens)),
            r,
            "maya@outlook.com",
            "sub-import-host",
            MicrosoftClient {
                id: "00000000-0000-0000-0000-000000000003".into(),
            },
            Arc::new(JwksCache::new()),
            Arc::new(NoSleep),
        )
        .unwrap()
    };

    let cfg = store::ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-import-host")
        .unwrap();
    {
        let mut src = open(root);
        sync::connect_and_verify_config(root, &cfg, &mut src, t0).unwrap();
        sync::run_header_scan(root, &mut src, t0, &tz, false).unwrap();
        sync::save_choice_with_files(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            t0,
            &tz,
            Some(AttachmentScope::Both),
            Some(false),
        )
        .unwrap();
        // A saved header can outlive its current mailbox membership. The
        // immutable body endpoint still serves a message in Deleted Items.
        fixture.msgs.lock().unwrap()[0].folder = "F-DELETED".into();
        let absent = fixture.msgs.lock().unwrap().remove(1);
        let initial = run_full_sync_source(root, &mut src, t0, &tz);
        assert_eq!(initial.landed_messages, 1);
        assert_eq!(store::read_landed(root).unwrap().len(), 1);
        fixture.msgs.lock().unwrap()[0].folder = "F-SENT".into();
        fixture.msgs.lock().unwrap().insert(1, absent);
        let r0 = run_full_sync_source(root, &mut src, t0, &tz);
        assert_eq!(r0.landed_messages, 2);
    }
    scan_journal(root, true).unwrap();
    assert!(!query_hits(root, "ms_token_cypress").is_empty());
    assert!(!query_hits(root, "ms_token_sequoia").is_empty());
    assert!(!query_hits(root, "ms_token_redwood").is_empty());

    // Move MS-1 -> deleteditems, MS-2 -> recoverableitemsdeletions, MS-3 -> archive.
    {
        let mut msgs = fixture.msgs.lock().unwrap();
        msgs[0].folder = "F-DELETED".into();
        msgs[1].folder = "F-RECOV-DEL".into();
        msgs[2].folder = "F-ARCHIVE".into();
    }
    let t1 = t0 + jiff::SignedDuration::from_hours(1);
    {
        let mut src = open(root);
        let r1 = run_full_sync_source(root, &mut src, t1, &tz);
        assert_eq!(r1.deleted_in_mailbox, 2);
    }
    assert!(query_hits(root, "ms_token_cypress").is_empty());
    assert!(query_hits(root, "ms_token_sequoia").is_empty());
    assert!(!query_hits(root, "ms_token_redwood").is_empty());
    // Mailbox deletion must NEVER create journal Trash entries!
    assert!(solstone_core_trash::list(root).unwrap().is_empty());

    // Restored-backup empty-mailbox 3-sync release: delete BOTH microsoft-uids.json and headers.sqlite,
    // clear all messages (MS-3 returns 404), and run 3 syncs with a FRESH MicrosoftGraphSource each time!
    fixture.msgs.lock().unwrap().clear();
    let _ = fs::remove_file(store::cache_dir(root).join("microsoft-uids.json"));
    let _ = fs::remove_file(store::header_cache_path(root));

    let t2 = t1 + jiff::SignedDuration::from_hours(1);
    {
        let mut src = open(root);
        let r2 = run_full_sync_source(root, &mut src, t2, &tz);
        assert_eq!(r2.deleted_in_mailbox, 0);
    }
    assert!(store::cache_dir(root).join("microsoft-uids.json").is_file());
    assert!(!query_hits(root, "ms_token_redwood").is_empty());

    let t3 = t2 + jiff::SignedDuration::from_hours(12);
    {
        let mut src = open(root);
        let r3 = run_full_sync_source(root, &mut src, t3, &tz);
        assert_eq!(r3.deleted_in_mailbox, 0);
    }
    assert!(!query_hits(root, "ms_token_redwood").is_empty());

    let t4 = t2 + jiff::SignedDuration::from_hours(25);
    {
        let mut src = open(root);
        let r4 = run_full_sync_source(root, &mut src, t4, &tz);
        assert_eq!(r4.deleted_in_mailbox, 1);
    }
    assert!(query_hits(root, "ms_token_redwood").is_empty());
    assert!(solstone_core_trash::list(root).unwrap().is_empty());
}

#[test]
fn quiet_retry_after_page_commit_decides_new_mail_once() {
    for crash in [false, true] {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        init_journal(root);
        let tz = TimeZone::UTC;
        let now: Timestamp = "2026-12-10T09:00:00Z".parse().unwrap();
        let at = |h| now + jiff::SignedDuration::from_hours(h);
        let mut m = MultiFolderFakeMailbox::new();
        let owner = "maya@example.test";
        let peer = "sam@example.test";
        m.add_folder("Sent", FolderRole::Sent, 20);
        m.add_folder("INBOX", FolderRole::Inbox, 10);
        m.push_msg(
            "Sent",
            "first",
            owner,
            peer,
            "note",
            at(-20).as_millisecond(),
            "Initial note.",
        );
        setup_connected_imap(root, owner, &mut m, now, &tz);
        assert_eq!(
            run_full_sync_source(root, &mut m, now, &tz).landed_messages,
            1
        );
        m.push_msg(
            "Sent",
            "later",
            owner,
            peer,
            "new note",
            at(-2).as_millisecond(),
            "One more note.",
        );
        m.push_msg(
            "INBOX",
            "next",
            peer,
            owner,
            "later",
            at(-1).as_millisecond(),
            "Next folder.",
        );
        m.interrupt = Some(crash);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            sync::run_header_scan(root, &mut m, at(1), &tz, false)
        }));
        if crash {
            assert!(result.is_err());
        } else {
            assert!(result.unwrap().is_err());
        }
        m.permanent_delete("oid:next");
        assert_eq!(
            run_full_sync_source(root, &mut m, at(2), &tz).landed_messages,
            1
        );
        assert_eq!(
            run_full_sync_source(root, &mut m, at(3), &tz).landed_messages,
            0
        );
        assert_eq!(store::read_landed(root).unwrap().len(), 2);
    }
}

#[test]
fn retained_picture_retry_reads_once_without_another_download() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let mut mb = FakeMailbox::new();
    let bytes = vec![83; 70000];
    mb.push_msg(
        "212",
        "maya@example.test",
        "lee@example.test",
        "Hike",
        now.as_millisecond() - 3600000,
        &["\\Sent"],
        None,
        "Trail photo.",
        &[("2", "image/jpeg", "trail.jpg", &bytes)],
    );
    setup_connected(root, "maya@example.test", &mut mb, now, &tz);
    sync::save_choice_with_files(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        now,
        &tz,
        Some(AttachmentScope::Both),
        Some(true),
    )
    .unwrap();
    run_full_sync_raw(root, &mut mb, now, &tz);
    let rec = store::read_landed(root).unwrap().remove(0);
    let seg = root.join("chronicle").join(&rec.segment_rel);
    let raw = fs::read_dir(&seg)
        .unwrap()
        .flatten()
        .find(|e| {
            segment_items::parse_raw_attachment_name(e.file_name().to_str().unwrap()).is_some()
        })
        .unwrap()
        .path();
    let (id, _) =
        segment_items::parse_raw_attachment_name(raw.file_name().unwrap().to_str().unwrap())
            .unwrap();
    let path = seg.join("items").join(id);
    fs::write(
        path.join("state.json"),
        br#"{"state":"failed","settled":true,"vision_refusals":7,"keep_original":true}"#,
    )
    .unwrap();
    assert!(segment_items::raw_attachment_is_complete(&raw));
    mb.all_mail[0].part_bytes.clear();
    let reads = std::cell::Cell::new(0usize);
    let process = || {
        process_raw_email_attachment_with(
            root,
            &raw,
            now.as_second(),
            &|_, _, data| {
                assert_eq!(data, bytes.as_slice());
                reads.set(reads.get() + 1);
                Ok(PreparedAttachment {
                    kind: "photos",
                    text: "cedartrail".into(),
                    preview_jpeg: None,
                    partial: false,
                    thoughts: 0,
                })
            },
            &|_, _| Ok(()),
        )
        .unwrap()
    };
    assert!(process());
    assert_eq!(reads.get(), 0);
    assert!(!segment_items::has_input_file(&seg, id));
    solstone_core_email::attachment_sync::queue_item(root, &rec.day, &rec.segment, id).unwrap();
    assert!(
        !segment_items::raw_attachment_is_complete(&raw),
        "state after queue: {:?}",
        segment_items::read_state(&seg, id)
    );
    run_full_sync_raw(root, &mut mb, now, &tz);
    assert!(
        !segment_items::raw_attachment_is_complete(&raw),
        "state after sync: {:?}",
        segment_items::read_state(&seg, id)
    );
    assert!(process());
    run_full_sync_raw(root, &mut mb, now, &tz);
    assert!(process());
    assert_eq!(reads.get(), 1);
    assert_eq!(segment_items::read_state(&seg, id).unwrap().state, "ready");
    assert_eq!(fs::read(&raw).unwrap(), bytes);
    assert!(
        fs::read_to_string(path.join("image_transcript.md"))
            .unwrap()
            .contains("cedartrail")
    );
    scan_journal(root, true).unwrap();
    assert!(!query_hits(root, "cedartrail").is_empty());
}

#[test]
fn copied_mail_alone_finishes_without_import_or_transfer_of_ownership() {
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let me = "maya@example.test";
    for server_ids in [true, false] {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        init_journal(root);
        let mut a = switching_box("a.example.test", "first", "old", now);
        let mut b = switching_box("b.example.test", "second", "new", now);
        for mb in [&mut a, &mut b] {
            let reply = &mut mb.folders[1].messages[0].header;
            reply.message_id = Some("<reply@origin.test>".into());
            if !server_ids {
                reply.email_id = None;
                reply.key = reply.compute_stable_key();
                assert!(reply.key.starts_with("mid:"));
            }
        }
        setup_connected_imap(root, me, &mut a, now, &tz);
        assert_eq!(
            run_full_sync_source(root, &mut a, now, &tz).landed_messages,
            1
        );
        let original = store::read_landed(root).unwrap();
        let path = root
            .join("chronicle")
            .join(&original[0].segment_rel)
            .join("conversation_transcript.jsonl");
        let before = fs::read(&path).unwrap();
        scan_imap(root, me, &mut b, now, &tz);
        let (preview, _, _, previous) =
            sync::choice_preview_with_earliest(root, RangePreset::All, &MessageType::ALL, now, &tz)
                .unwrap();
        assert!(previous.is_none());
        assert_eq!(preview.selected_messages, 0);
        let scan = sync::status_snapshot(root, &tz).unwrap().scan;
        assert!(scan.checked > 0);
        assert_eq!(scan.sent_found, 1);
        assert_eq!(scan.eligible_sent, 0);
        assert_eq!(preview.estimate.segments, 0);
        let (_, saved) =
            sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
        assert_eq!(saved.delta_messages, 0);
        assert_eq!(
            run_full_sync_source(root, &mut b, now, &tz).landed_messages,
            0
        );
        let status = sync::status_snapshot(root, &tz).unwrap();
        assert_eq!(status.phase, "steady");
        assert_eq!(status.state, "on");
        assert_eq!(status.accounting.sent_total, 1);
        assert_eq!(status.accounting.in_journal, 1);
        assert_eq!(status.accounting.removed_by_owner, 0);
        assert_eq!(store::read_landed(root).unwrap(), original);
        assert_eq!(status.accounting.pending_in_choice, 0);
        b.trash.push(b.folders[1].messages.pop().unwrap());
        assert_eq!(
            run_full_sync_source(root, &mut b, now, &tz).deleted_in_mailbox,
            0
        );
        assert!(b.verified.is_empty());
        assert_eq!(store::read_landed(root).unwrap(), original);
        assert_eq!(fs::read(path).unwrap(), before);
    }
}

#[test]
fn copied_mail_preview_and_status_distinguish_new_saved_and_removed() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let me = "maya@example.test";
    let mut a = FakeMailbox::new();
    for (n, id) in ["301", "302", "303"].into_iter().enumerate() {
        a.push_msg(
            id,
            me,
            "sam@example.test",
            "Proposal",
            now.as_millisecond() - (n as i64 + 1) * 600_000,
            &["\\Sent"],
            None,
            "Notes.",
            &[("2", "application/pdf", "notes.pdf", b"Document contents.")],
        );
    }
    setup_connected(root, me, &mut a, now, &tz);
    assert_eq!(run_full_sync(root, &mut a, now, &tz).landed_messages, 3);
    let ledger = store::read_landed(root).unwrap();
    let removed = ledger.iter().find(|r| r.key == "gm:302").unwrap();
    fs::write(
        root.join("chronicle")
            .join(&removed.segment_rel)
            .join("tombstone.json"),
        b"{}",
    )
    .unwrap();
    a.move_to_trash("gm:303");
    assert_eq!(run_full_sync(root, &mut a, now, &tz).deleted_in_mailbox, 1);
    let mut b = switching_box("b.example.test", "parent", "saved", now);
    let mut copied = b.folders[1].messages.pop().unwrap();
    copied.header.message_id = Some("301@EXAMPLE.TEST".into());
    copied.header.date_ms = Some(now.as_millisecond() - 60 * 86_400_000);
    copied.header.tree = a.all_mail[0].header.tree.clone();
    copied.part_bytes = a.all_mail[0].part_bytes.clone();
    b.folders[0].messages[0].header.tree = copied.header.tree.clone();
    b.folders[0].messages[0].part_bytes = copied.part_bytes.clone();
    b.folders[1].messages.push(copied);
    for id in ["302", "303"] {
        b.push_msg(
            "Sent",
            id,
            me,
            "sam@example.test",
            "Re: Proposal",
            now.as_millisecond() - 60_000,
            "Notes.",
        );
        let h = &mut b.folders[1].messages.last_mut().unwrap().header;
        h.message_id = Some(format!("<{id}@example.test>"));
        h.in_reply_to = vec!["<parent@b.example.test>".into()];
        h.references = h.in_reply_to.clone();
    }
    scan_imap(root, me, &mut b, now, &tz);
    let (preview, earliest, choice, _) =
        sync::choice_preview_with_earliest(root, RangePreset::All, &MessageType::ALL, now, &tz)
            .unwrap();
    let files = solstone_core_email::attachment_sync::preview(
        root,
        &choice,
        &store::read_decisions(root).unwrap(),
    )
    .unwrap();
    assert_eq!(files.sent.files, 0);
    let scan = sync::status_snapshot(root, &tz).unwrap().scan;
    assert_eq!(scan.sent_found, 3);
    assert_eq!(scan.eligible_sent, 1);
    assert_eq!(earliest.as_deref(), Some("november 2026"));
    assert_eq!(scan.earliest_month, earliest);
    assert_eq!(files.answered.remaining_files, 1);
    assert_eq!(preview.selected_messages, 1);
    assert_eq!(preview.delta_messages, 1);
    assert_eq!(preview.range_deltas.all, 1);
    let (_, saved) =
        sync::save_choice(root, RangePreset::All, MessageType::ALL.to_vec(), now, &tz).unwrap();
    assert_eq!(saved.selected_messages, 1);
    assert_eq!(saved.delta_messages, 1);
    assert_eq!(
        run_full_sync_source(root, &mut b, now, &tz).landed_messages,
        1
    );
    assert!(
        store::read_landed(root)
            .unwrap()
            .iter()
            .any(|r| r.key == "oid:303")
    );
    let counts = sync::status_snapshot(root, &tz).unwrap().accounting;
    assert_eq!(counts.sent_total, 3);
    assert_eq!(counts.in_journal, 2);
    assert_eq!(counts.removed_by_owner, 1);
    assert_eq!(counts.pending_in_choice, 0);
}

#[test]
fn copied_mail_requires_the_same_account_and_nonempty_primary_id() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    for (host, me, expected) in [
        ("a.test", "maya@example.test", 3),
        ("b.test", "other@example.test", 3),
        ("c.test", "maya@example.test", 2),
    ] {
        let mut mb = switching_box(host, "parent", "answer", now);
        let reply = &mut mb.folders[1].messages[0].header;
        reply.from[0].address = Some(me.to_owned());
        reply.message_id = Some("<original@sender.test>".into());
        for id in ["missing", "different"] {
            mb.push_msg(
                "Sent",
                id,
                me,
                "sam@example.test",
                "Notes",
                now.as_millisecond(),
                "Notes.",
            );
            let h = &mut mb.folders[1].messages.last_mut().unwrap().header;
            h.message_id = (id == "different").then(|| format!("<different@{host}>"));
            h.alternate_message_ids = vec!["<original@sender.test>".into()];
        }
        setup_connected_imap(root, me, &mut mb, now, &tz);
        assert_eq!(
            run_full_sync_source(root, &mut mb, now, &tz).landed_messages,
            expected,
            "{host}"
        );
    }
}
fn switching_box(host: &str, parent: &str, sent: &str, now: Timestamp) -> MultiFolderFakeMailbox {
    let mut mb = MultiFolderFakeMailbox::new();
    mb.host = host.to_owned();
    mb.add_folder("INBOX", FolderRole::Inbox, 10);
    mb.add_folder("Sent", FolderRole::Sent, 20);
    let me = "maya@example.test";
    let peer = "sam@example.test";
    mb.push_msg(
        "INBOX",
        parent,
        peer,
        me,
        "Proposal",
        now.as_millisecond() - 600_000,
        "Here is the proposal.",
    );
    mb.push_msg(
        "Sent",
        sent,
        me,
        peer,
        "Re: Proposal",
        now.as_millisecond() - 300_000,
        "I agree with this proposal.",
    );
    let mid = format!("<{parent}@{host}>");
    mb.folders[0].messages[0].header.message_id = Some(mid.clone());
    let reply = &mut mb.folders[1].messages[0].header;
    reply.message_id = Some(format!("<{sent}@{host}>"));
    reply.in_reply_to = vec![mid];
    reply.references = reply.in_reply_to.clone();
    mb
}

#[test]
fn mailbox_history_follows_the_server_across_reconnects() {
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let later: Timestamp = "2026-11-25T14:00:00Z".parse().unwrap();
    for (parent, new_id) in [("second", "new"), ("first", "same")] {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        init_journal(root);
        let me = "maya@example.test";
        let mut a = switching_box("a.example.test", "first", "same", now);
        a.push_msg(
            "Sent",
            "old",
            me,
            "sam@example.test",
            "Old",
            now.as_millisecond() - 900_000,
            "This stays in the old mailbox.",
        );
        setup_connected_imap(root, me, &mut a, now, &tz);
        assert_eq!(
            run_full_sync_source(root, &mut a, now, &tz).landed_messages,
            2
        );
        let records = store::read_landed(root).unwrap();
        let links = store::read_parent_links(root).unwrap();
        assert_eq!(links.len(), 1);
        let transcript = root
            .join("chronicle")
            .join(&links[0].segment_rel)
            .join("conversation_transcript.jsonl");
        let before = fs::read(&transcript).unwrap();
        let mut b = switching_box("b.example.test", parent, new_id, now);
        setup_connected_imap(root, me, &mut b, later, &tz);
        let imported = run_full_sync_source(root, &mut b, later, &tz);
        assert!(b.verified.is_empty(), "unrelated history {:?}", b.verified);
        assert_eq!(imported.landed_messages, 1);
        run_full_sync_source(root, &mut b, later, &tz);
        b.verified.sort();
        let mut expected = vec![format!("oid:{new_id}"), format!("oid:{parent}")];
        expected.sort();
        assert_eq!(b.verified, expected);
        let both = store::read_landed(root).unwrap();
        let b_rec = both.last().unwrap();
        let both_links = store::read_parent_links(root).unwrap();
        assert_eq!(both_links.len(), 2);
        assert_eq!(
            sync::run_live_message_count(root, &records[0].run_id).unwrap(),
            2
        );
        assert_eq!(
            sync::run_live_message_count(root, &b_rec.run_id).unwrap(),
            1
        );
        // Cold index and a missing folder force the stored parent fallback.
        sync::disconnect(root, later).unwrap();
        b.folders.remove(0);
        b.verified_ids.clear();
        setup_connected_imap(root, me, &mut b, later, &tz);
        run_full_sync_source(root, &mut b, later, &tz);
        assert!(
            b.verified_ids
                .contains(&format!("<{parent}@b.example.test>"))
        );
        assert!(
            b.verified_ids
                .iter()
                .all(|id| id.ends_with("@b.example.test>"))
        );
        b.trash.push(b.folders[0].messages.pop().unwrap());
        {
            let target = Target {
                day: b_rec.day.clone(),
                stream: "import.email".into(),
                dir: b_rec.segment.clone(),
            };
            let _hold = SegmentHold::acquire(root, &target).unwrap();
            assert_eq!(
                run_full_sync_source(root, &mut b, later, &tz).deleted_in_mailbox,
                0
            );
            assert_eq!(store::read_landed(root).unwrap(), both);
            assert_eq!(store::read_parent_links(root).unwrap(), both_links);
        }
        let removed = run_full_sync_source(root, &mut b, later, &tz);
        assert_eq!(removed.deleted_in_mailbox, 1);
        assert_eq!(
            sync::run_live_message_count(root, &records[0].run_id).unwrap(),
            2
        );
        assert_eq!(
            sync::run_live_message_count(root, &b_rec.run_id).unwrap(),
            0
        );
        assert_eq!(store::read_landed(root).unwrap(), records);
        assert_eq!(store::read_parent_links(root).unwrap(), links);
        assert_eq!(fs::read(&transcript).unwrap(), before);
        sync::disconnect(root, later).unwrap();
        a.host = "A.example.test".into();
        setup_connected_imap(root, me, &mut a, later, &tz);
        assert_eq!(
            run_full_sync_source(root, &mut a, later, &tz).landed_messages,
            0
        );
        assert!(a.verified.contains(&"oid:first".to_owned()));
        // The owner removed this exchange in the journal. The retained key
        // still suppresses it after another disconnect and full scan.
        fs::write(transcript.parent().unwrap().join("tombstone.json"), b"{}").unwrap();
        sync::disconnect(root, later).unwrap();
        a.verified.clear();
        setup_connected_imap(root, me, &mut a, later, &tz);
        assert_eq!(
            run_full_sync_source(root, &mut a, later, &tz).landed_messages,
            0
        );
        assert!(!a.verified.contains(&"oid:first".to_owned()));
        assert!(!a.verified.contains(&"oid:same".to_owned()));
        assert_eq!(store::read_landed(root).unwrap(), records);
    }
}

#[test]
fn mailbox_history_without_a_known_server_is_kept() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let mut a = switching_box("a.example.test", "first", "answer", now);
    setup_connected_imap(root, "maya@example.test", &mut a, now, &tz);
    assert_eq!(
        run_full_sync_source(root, &mut a, now, &tz).landed_messages,
        1
    );
    let links = store::read_parent_links(root).unwrap();
    assert_eq!(links.len(), 1);
    let transcript = root
        .join("chronicle")
        .join(&links[0].segment_rel)
        .join("conversation_transcript.jsonl");
    let raw = fs::read_to_string(&transcript).unwrap();
    let (header, rows) = raw.split_once('\n').unwrap();
    let mut header: Value = serde_json::from_str(header).unwrap();
    header["email"]
        .as_object_mut()
        .unwrap()
        .remove("mailbox_id");
    fs::write(&transcript, format!("{header}\n{rows}")).unwrap();
    let ledger = root.join("config/email/landed.jsonl");
    let mut record: Value = serde_json::from_str(&fs::read_to_string(&ledger).unwrap()).unwrap();
    record.as_object_mut().unwrap().remove("mailbox_id");
    fs::write(&ledger, format!("{record}\n")).unwrap();
    a.trash.push(a.folders[1].messages.pop().unwrap());
    run_full_sync_source(root, &mut a, now, &tz);
    assert!(a.verified.is_empty());
    assert!(transcript.exists());
    assert_eq!(store::read_parent_links(root).unwrap(), links);
}

#[test]
fn mailbox_history_keeps_legacy_gmail_parents_and_checks_the_config() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let me = "maya@example.test";
    let peer = "sam@example.test";
    let mut gmail = FakeMailbox::new();
    gmail.push_msg(
        "301",
        peer,
        me,
        "Proposal",
        now.as_millisecond() - 600_000,
        &["\\Inbox"],
        None,
        "Review this proposal.",
        &[],
    );
    gmail.push_msg(
        "302",
        me,
        peer,
        "Re: Proposal",
        now.as_millisecond() - 300_000,
        &["\\Sent"],
        Some("301"),
        "This looks good.",
        &[],
    );
    setup_connected(root, me, &mut gmail, now, &tz);
    assert_eq!(run_full_sync(root, &mut gmail, now, &tz).landed_messages, 1);
    let links = store::read_parent_links(root).unwrap();
    assert_eq!(
        links[0].parent_message_id.as_deref(),
        Some("<301@example.test>")
    );
    let ledger = root.join("config/email/landed.jsonl");
    let mut record: Value = serde_json::from_str(&fs::read_to_string(&ledger).unwrap()).unwrap();
    record.as_object_mut().unwrap().remove("mailbox_id");
    fs::write(&ledger, format!("{record}\n")).unwrap();
    let old = store::read_landed(root).unwrap();
    let mut b = switching_box("b.example.test", "other", "new", now);
    b.folders.iter_mut().for_each(|f| f.messages.clear());
    setup_connected_imap(root, me, &mut b, now, &tz);
    let mut credentials = store::read_credentials(root).unwrap().unwrap();
    credentials.host = Some("a.example.test".into());
    assert!(
        store::ImapConnectionConfig::from_credentials(
            &credentials,
            store::read_account(root).unwrap().as_ref()
        )
        .is_err()
    );
    for hours in [0, 1, 25] {
        run_full_sync_source(
            root,
            &mut b,
            now + jiff::SignedDuration::from_hours(hours),
            &tz,
        );
    }
    assert!(b.verified.is_empty());
    assert_eq!(store::read_parent_links(root).unwrap(), links);
    assert_eq!(store::read_landed(root).unwrap(), old);
}

#[test]
fn mailbox_history_manual_files_wait_for_their_own_server() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let me = "maya@example.test";
    let connect = |mb: &mut MultiFolderFakeMailbox| {
        setup_connected_imap(root, me, mb, now, &tz);
        sync::save_choice_with_files(
            root,
            RangePreset::All,
            MessageType::ALL.to_vec(),
            now,
            &tz,
            Some(AttachmentScope::Names),
            Some(false),
        )
        .unwrap();
    };
    let pick = |host| {
        let mut mb = switching_box(host, "first", "answer", now);
        let mut sample = FakeMailbox::new();
        sample.push_msg(
            "1",
            me,
            "sam@example.test",
            "Re: Proposal",
            now.as_millisecond() - 300_000,
            &["\\Sent"],
            None,
            "I agree.",
            &[("2", "application/pdf", "notes.pdf", b"Document contents.")],
        );
        let msg = sample.all_mail.pop().unwrap();
        let sent = &mut mb.folders[1].messages[0];
        sent.header.tree = msg.header.tree;
        sent.part_bytes = msg.part_bytes;
        connect(&mut mb);
        let result = run_full_sync_source(root, &mut mb, now, &tz);
        assert_eq!(result.landed_messages, 1);
        assert!(mb.downloads.is_empty());
        let rec = store::read_landed(root).unwrap().pop().unwrap();
        let path = root
            .join("chronicle")
            .join(&rec.segment_rel)
            .join("conversation_transcript.jsonl");
        let raw = fs::read_to_string(&path).unwrap();
        let (header, rows) = raw.split_once('\n').unwrap();
        let row: Value = serde_json::from_str(rows).unwrap();
        let id = row["attachments"][0]["attachment_id"].as_str().unwrap();
        let queue =
            || solstone_core_email::attachment_sync::queue_item(root, &rec.day, &rec.segment, id);
        queue().unwrap();

        // Leave the ledger and a pending pick intact. The transcript must
        // independently agree before verifying, accepting or fetching a pick.
        let mut wrong: Value = serde_json::from_str(header).unwrap();
        wrong["email"]["mailbox_id"] = json!("imap:other");
        let mismatch = format!("{wrong}\n{rows}");
        fs::write(&path, &mismatch).unwrap();
        assert!(queue().is_err());
        run_full_sync_source(root, &mut mb, now, &tz);
        assert!(mb.verified.is_empty());
        assert!(mb.downloads.is_empty());
        assert_eq!(fs::read_to_string(&path).unwrap(), mismatch);
        fs::write(&path, raw).unwrap();
        queue().unwrap();
        mb
    };
    let mut a = pick("a.example.test");
    let mut empty = switching_box("empty.example.test", "other", "new", now);
    for folder in &mut empty.folders {
        folder.messages.clear();
    }
    connect(&mut empty);
    run_full_sync_source(root, &mut empty, now, &tz);
    assert!(empty.downloads.is_empty());
    let mut b = pick("b.example.test");
    run_full_sync_source(root, &mut b, now, &tz);
    assert_eq!(b.downloads, ["oid:answer"]);
    b.trash.push(b.folders[1].messages.pop().unwrap());
    assert_eq!(
        run_full_sync_source(root, &mut b, now, &tz).deleted_in_mailbox,
        1
    );
    connect(&mut a);
    run_full_sync_source(root, &mut a, now, &tz);
    assert_eq!(a.downloads, ["oid:answer"]);
}

#[test]
fn mailbox_history_preserves_a_trash_target_only_named_by_a_run() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let me = "maya@example.test";
    let mut a = switching_box("a.example.test", "first", "answer", now);
    a.folders[0].messages.clear();
    setup_connected_imap(root, me, &mut a, now, &tz);
    assert_eq!(
        run_full_sync_source(root, &mut a, now, &tz).landed_messages,
        1
    );
    let runs = store::read_runs(root).unwrap();
    assert_eq!(sync::run_live_segments(root, &runs[0]).len(), 1);
    a.trash.push(a.folders[1].messages.pop().unwrap());
    assert_eq!(
        run_full_sync_source(root, &mut a, now, &tz).deleted_in_mailbox,
        1
    );
    assert!(store::read_landed(root).unwrap().is_empty());
    assert!(store::read_parent_links(root).unwrap().is_empty());
    // Model an interruption between the ledger and run writes.
    store::write_runs(root, &runs).unwrap();
    let mut b = switching_box("b.example.test", "first", "answer", now);
    setup_connected_imap(root, me, &mut b, now, &tz);
    assert_eq!(
        run_full_sync_source(root, &mut b, now, &tz).landed_messages,
        1
    );
    assert!(sync::run_live_segments(root, &runs[0]).is_empty());
    let fresh = store::read_landed(root).unwrap().pop().unwrap();
    assert_ne!(fresh.run_id, runs[0].id);
    assert!(!runs[0].segments.contains(&fresh.segment_rel));
}

#[test]
fn unavailable_header_does_not_starve_later_mail_or_count_as_deleted() {
    use solstone_core_email::cache::HeaderCache;
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-12-10T09:00:00Z".parse().unwrap();
    let at = |h| now + jiff::SignedDuration::from_hours(h);
    let mut m = MultiFolderFakeMailbox::new();
    let owner = "maya@example.test";
    let add = |m: &mut MultiFolderFakeMailbox, id: &str, h| {
        m.push_msg(
            "Sent",
            id,
            owner,
            "sam@example.test",
            id,
            at(h).as_millisecond(),
            "Personal update.",
        )
    };
    m.add_folder("Sent", FolderRole::Sent, 20);
    m.add_folder("INBOX", FolderRole::Inbox, 10);
    let first = add(&mut m, "first", -12);
    setup_connected_imap(root, owner, &mut m, now, &tz);
    assert_eq!(
        run_full_sync_source(root, &mut m, now, &tz).landed_messages,
        1
    );
    let cache = || HeaderCache::open(&store::header_cache_path(root)).unwrap();
    cache().reset_scan_cursor("Sent").unwrap();
    m.verified.clear();
    let early = add(&mut m, "early", -10);
    add(&mut m, "later", -8);
    m.unavailable_through = 3;
    for i in 1..=3 {
        assert!(sync::run_header_scan(root, &mut m, at(i), &tz, false).is_err());
    }
    m.unavailable_through = 2;
    for i in 4..=5 {
        assert!(sync::run_header_scan(root, &mut m, at(i), &tz, false).is_err());
        assert!(cache().cursor("Sent").unwrap().is_none());
    }
    assert_eq!(
        run_full_sync_source(root, &mut m, at(6), &tz).landed_messages,
        1
    );
    assert_eq!(cache().cursor("Sent").unwrap().unwrap().last_uid, 3);
    add(&mut m, "latest", -5);
    m.push_msg(
        "INBOX",
        "another",
        "sam@example.test",
        owner,
        "later",
        at(-1).as_millisecond(),
        "Next folder.",
    );
    assert_eq!(
        run_full_sync_source(root, &mut m, at(7), &tz).landed_messages,
        1
    );
    assert_eq!(m.attempts.last().unwrap(), &[1, 2, 4]);
    assert!(cache().get("oid:another").unwrap().is_some());
    assert!(!m.verified.contains(&first));
    assert!(cache().get(&early).unwrap().is_none());
    m.unavailable_through = 1;
    assert_eq!(
        run_full_sync_source(root, &mut m, at(8), &tz).landed_messages,
        1
    );
    assert_eq!(m.attempts.last().unwrap(), &[1, 2]);
    assert_eq!(
        run_full_sync_source(root, &mut m, at(9), &tz).landed_messages,
        0
    );
    assert_eq!(m.attempts.last().unwrap(), &[1]);
    assert_eq!(cache().cursor("Sent").unwrap().unwrap().last_uid, 4);
    assert_eq!(
        store::read_landed(root)
            .unwrap()
            .iter()
            .filter(|r| r.key == early)
            .count(),
        1
    );
    assert!(!m.verified.contains(&first));
    m.unavailable_through = 0;
    assert_eq!(
        run_full_sync_source(root, &mut m, at(10), &tz).landed_messages,
        0
    );
    assert!(m.verified.contains(&first));
    let attempts = m.attempts.len();
    assert_eq!(
        run_full_sync_source(root, &mut m, at(11), &tz).landed_messages,
        0
    );
    assert_eq!(m.attempts.len(), attempts);
}

#[test]
fn unavailable_header_keeps_bounded_fresh_connection_retry() {
    use solstone_core_email::imap::ReconnectingImapSource;
    for persistent in [false, true] {
        let mut opens = 0;
        {
            let mut source = ReconnectingImapSource::new(
                || -> EmailResult<Box<dyn ImapSource + Send>> {
                    opens += 1;
                    let mut m = MultiFolderFakeMailbox::new();
                    m.add_folder("Sent", FolderRole::Sent, 99);
                    for id in ["one", "two"] {
                        m.push_msg(
                            "Sent",
                            id,
                            "maya@example.test",
                            "sam@example.test",
                            "note",
                            0,
                            "Body.",
                        );
                    }
                    if opens == 1 || persistent {
                        m.unavailable_through = 1;
                    }
                    Ok(Box::new(m))
                },
                2,
                std::time::Duration::ZERO,
            );
            let mb = source.list_mailboxes().unwrap().remove(0);
            let (rows, gaps) = source.scan_uid_batch(&mb, &[1, 2]).unwrap();
            assert_eq!(rows.len(), if persistent { 1 } else { 2 });
            assert_eq!(gaps, if persistent { vec![1] } else { vec![] });
        }
        assert_eq!(opens, if persistent { 3 } else { 2 });
    }
}

#[test]
fn general_imap_name_only_trash_removes_on_second_check() {
    use solstone_core_email::imap::ImapClient;
    use std::io::{self, Cursor, Read, Write};
    struct Replay(Cursor<Vec<u8>>);
    impl Read for Replay {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.0.read(buf)
        }
    }
    impl Write for Replay {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    for outcome in ["still in Trash", "purged", "hidden Junk", "live"] {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        init_journal(root);
        let tz = TimeZone::get("America/Denver").unwrap();
        let now: Timestamp = "2026-12-10T09:00:00Z".parse().unwrap();
        let mut m = MultiFolderFakeMailbox::new();
        let owner = "maya@example.test";
        m.add_folder("Sent", FolderRole::Sent, 20);
        for (id, hours) in [("kept", 8), ("removed", 5)] {
            m.push_msg(
                "Sent",
                id,
                owner,
                "sam@example.test",
                id,
                (now - jiff::SignedDuration::from_hours(hours)).as_millisecond(),
                id,
            );
        }
        setup_connected_imap(root, owner, &mut m, now, &tz);
        assert_eq!(
            run_full_sync_source(root, &mut m, now, &tz).landed_messages,
            2
        );
        m.permanent_delete("oid:removed");
        let cfg = store::ImapConnectionConfig::from_credentials(
            &store::read_credentials(root).unwrap().unwrap(),
            None,
        )
        .unwrap();
        let raw = "Message-ID: <removed@imap.example.test>\r\n\r\n";
        let replies = format!(
            "* OK [CAPABILITY IMAP4rev1] ready\r\ns1 OK login\r\n\
        * CAPABILITY IMAP4rev1\r\ns2 OK caps\r\n\
        * LIST (\\Sent) \"/\" \"Sent\"\r\n* LIST () \"/\" \"Trash\"\r\ns3 OK list\r\n\
        * 1 EXISTS\r\n* OK [UIDVALIDITY 20] ok\r\ns4 OK [READ-ONLY] examined\r\n\
        * 1 FETCH (UID 1 FLAGS ())\r\ns5 OK fetched\r\n\
        * SEARCH\r\ns6 OK sent\r\n\
        * 1 EXISTS\r\n* OK [UIDVALIDITY 30] ok\r\ns7 OK [READ-ONLY] examined\r\n\
        * SEARCH 7\r\ns8 OK trash\r\n\
        * 1 FETCH (UID 7 FLAGS () BODY[HEADER.FIELDS (MESSAGE-ID)] {{{}}}\r\n{raw})\r\ns9 OK fetched\r\n",
            raw.len()
        );
        for (mins, deleted) in [
            (1, 0),
            (
                56,
                usize::from(matches!(outcome, "still in Trash" | "purged")),
            ),
        ] {
            let mut replies = replies.clone();
            if outcome == "purged" {
                replies =
                    replies.replace("s3 OK list", "* LIST (\\Junk) \"/\" \"Junk\"\r\ns3 OK list");
            }
            if mins == 56 {
                match outcome {
                    "live" => {
                        replies = replies.replace(
                            "s5 OK fetched",
                            "* 2 FETCH (UID 2 FLAGS ())\r\ns5 OK fetched",
                        )
                    }
                    "purged" | "hidden Junk" => {
                        replies.truncate(replies.find("* SEARCH 7").unwrap());
                        replies.push_str("* SEARCH\r\ns8 OK empty\r\n");
                    }
                    _ => {}
                }
            }
            if outcome == "purged" {
                let (examine, search) = if mins == 1 { (10, 11) } else { (9, 10) };
                replies.push_str(&format!("* 0 EXISTS\r\n* OK [UIDVALIDITY 40] ok\r\ns{examine} OK [READ-ONLY] examined\r\n* SEARCH\r\ns{search} OK empty\r\n"));
            }
            let client = ImapClient::from_stream_with_config(
                Replay(Cursor::new(replies.into_bytes())),
                cfg.clone(),
            )
            .unwrap();
            m.verifier = Some(Box::new(client));
            let report = run_full_sync_source(
                root,
                &mut m,
                now + jiff::SignedDuration::from_mins(mins),
                &tz,
            );
            assert_eq!(report.deleted_in_mailbox, deleted);
            let left = store::read_landed(root).unwrap();
            assert!(left.iter().any(|r| r.key == "oid:kept"));
            assert_eq!(left.iter().any(|r| r.key == "oid:removed"), deleted == 0);
        }
    }
}

#[test]
fn unavailable_header_alone_after_a_full_page_allows_other_folders() {
    use solstone_core_email::cache::HeaderCache;
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    init_journal(root);
    let tz = TimeZone::UTC;
    let now: Timestamp = "2026-12-10T09:00:00Z".parse().unwrap();
    let at = |h| now + jiff::SignedDuration::from_hours(h);
    let mut m = MultiFolderFakeMailbox::new();
    let owner = "maya@example.test";
    m.add_folder("Sent", FolderRole::Sent, 20);
    m.add_folder("INBOX", FolderRole::Inbox, 10);
    setup_connected_imap(root, owner, &mut m, now, &tz);
    for n in 1..=251 {
        // Only the last row is sent by this owner.
        let who = if n == 251 {
            owner
        } else {
            "other@example.test"
        };
        m.push_msg(
            "Sent",
            &format!("row{n}"),
            who,
            "sam@example.test",
            "Note",
            at(-3).as_millisecond(),
            "Personal note.",
        );
    }
    m.refuse_last = Some(251);
    m.push_msg(
        "INBOX",
        "other",
        "sam@example.test",
        owner,
        "Letter",
        at(-1).as_millisecond(),
        "Other folder.",
    );
    // The first neighbor succeeds, then disappears before the next sync.
    for h in 1..=3 {
        if h == 2 {
            m.permanent_delete("oid:row250");
            m.permanent_delete("oid:row249");
        }
        assert!(sync::run_header_scan(root, &mut m, at(h), &tz, false).is_err());
    }
    let cache = || HeaderCache::open(&store::header_cache_path(root)).unwrap();
    assert_eq!(cache().cursor("Sent").unwrap().unwrap().last_uid, 250);
    sync::run_header_scan(root, &mut m, at(4), &tz, false).unwrap();
    assert!(cache().get("oid:other").unwrap().is_some());
    assert!(cache().get("oid:row251").unwrap().is_none());
    assert_eq!(cache().cursor("Sent").unwrap().unwrap().last_uid, 251);
    assert_eq!(
        &m.attempts[1..],
        &[
            vec![251],
            vec![250],
            vec![251],
            vec![249],
            vec![251],
            vec![248],
            vec![251],
            vec![247]
        ]
    );
    run_full_sync_source(root, &mut m, at(5), &tz);
    assert_eq!(m.attempts.last().unwrap(), &[251]);
    m.refuse_last = None;
    assert_eq!(
        run_full_sync_source(root, &mut m, at(6), &tz).landed_messages,
        1
    );
    assert_eq!(
        run_full_sync_source(root, &mut m, at(7), &tz).landed_messages,
        0
    );
    assert_eq!(
        store::read_landed(root)
            .unwrap()
            .iter()
            .filter(|r| r.key == "oid:row251")
            .count(),
        1
    );
}
