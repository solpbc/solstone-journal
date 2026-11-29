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
use solstone_core_email::attachment_prepare::{AttachmentPreparer, PreparedAttachment};
use solstone_core_email::choice::AttachmentScope;
use solstone_core_email::error::Result as EmailResult;
use solstone_core_email::folders::FolderRole;
use solstone_core_email::imap::{
    ImapSource, MailboxInfo, RemoteMessageStatus, TrackedMessage, WireAudit,
};
use solstone_core_email::model::{Addr, Header, Location, MessageType, Part, RangePreset};
use solstone_core_email::reconcile::MailboxDeletionPlan;
use solstone_core_email::store;
use solstone_core_email::sync::{self, CreatedEmailSegment, SyncOptions};
use solstone_core_format::content::segment_items;
use solstone_core_import_host::email_sync::{apply_mailbox_deletions, publish_email_batch};
use solstone_core_indexer_query::{Order, OwnerBoundary, SearchRequest, search};
use solstone_core_indexer_store::scan::scan_journal;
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

fn stub_preparer() -> Box<AttachmentPreparer<'static>> {
    Box::new(|name, _mime, bytes| {
        let body = String::from_utf8_lossy(bytes).into_owned();
        Ok(PreparedAttachment {
            kind: "documents",
            text: format!("# {name}\n\n{body}\n"),
            preview_jpeg: None,
            partial: false,
            thoughts: 0,
        })
    })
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
    search(root, OwnerBoundary, &req, ref_date)
        .unwrap()
        .results
        .into_iter()
        .map(|h| h.metadata.path)
        .collect()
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

fn run_full_sync(
    root: &Path,
    mb: &mut FakeMailbox,
    now: Timestamp,
    tz: &TimeZone,
) -> sync::SyncReport {
    let publisher = |run_id: &str, batch: &[CreatedEmailSegment]| {
        publish_email_batch(root, run_id, batch);
    };
    let reconciler = |r: &Path, plan: &MailboxDeletionPlan| apply_mailbox_deletions(r, plan);
    let prep = stub_preparer();
    sync::run_sync_with_hooks(
        root,
        mb,
        now,
        tz,
        SyncOptions::default(),
        Some(&publisher),
        Some(prep.as_ref()),
        Some(&reconciler),
    )
    .unwrap()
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

    // Permanently delete E1 from mailbox; E2 survives.
    mb.permanent_delete(&k1);
    let r2 = run_full_sync(root, &mut mb, now, &tz);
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
    let item_id = r2_row["reply_to"]["attachments"][0]["item_ref"]
        .as_str()
        .unwrap()
        .to_owned();
    let host_seg = r2_row["reply_to"]["attachments"][0]["item_segment"]
        .as_str()
        .unwrap()
        .to_owned();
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
    assert_eq!(
        surv_row["reply_to"]["attachments"][0]["item_segment"],
        survive_rec.segment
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
    let host_seg = a_row["reply_to"]["attachments"][0]["item_segment"]
        .as_str()
        .unwrap()
        .to_owned();
    let (delete_key, host_rec) = if host_seg == rec_a.segment {
        (k_a.clone(), rec_a)
    } else {
        (k_c.clone(), rec_c)
    };

    mb.move_to_trash(&delete_key);
    let r2 = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r2.deleted_in_mailbox, 1);

    assert!(
        root.join("chronicle").join(&host_rec.segment_rel).is_dir(),
        "the host segment keeps its unrelated message"
    );
    assert!(
        !query_hits(root, "garnet_shared_pdf").is_empty(),
        "the lease moved to the surviving reply and stays searchable"
    );
    // One reply left. The lease only moved, so no attached file is recorded as gone.
    assert_eq!(mailbox_units(root), (1, 0, Vec::new()));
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

    // 4. Busy SegmentHold defers k_held cleanly without dropping bookkeeping; releasing finishes it.
    let target_held = Target {
        day: rec_held.day.clone(),
        stream: "import.email".into(),
        dir: rec_held.segment.clone(),
    };
    {
        let _hold = SegmentHold::acquire(root, &target_held).unwrap();
        let r_busy = run_full_sync(root, &mut mb, now, &tz);
        assert_eq!(r_busy.deleted_in_mailbox, 0);
        assert!(root.join("chronicle").join(&rec_held.segment_rel).is_dir());
        assert!(
            store::read_landed(root)
                .unwrap()
                .iter()
                .any(|r| r.key == k_held)
        );
    }
    let r_retry = run_full_sync(root, &mut mb, now, &tz);
    assert_eq!(r_retry.deleted_in_mailbox, 1);
    assert!(!root.join("chronicle").join(&rec_held.segment_rel).exists());
    // Re-running after deletion is a clean idempotent no-op.
    let r_noop = run_full_sync(root, &mut mb, now, &tz);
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

    // The folder lists its messages again; one is then deleted on the server.
    mb.all_mail = snapshot;
    mb.permanent_delete(&keys[2]);
    let r_single = run_full_sync(root, &mut mb, now, &tz);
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
