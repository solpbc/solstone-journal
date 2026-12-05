// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::history::{History, Record, SOURCE, STREAM, coordinate, hash, history};
use super::review::{Placement, Selection, absolute, copy, detail, input, option, time};
use super::{Blog, Entry, invalid};
use crate::save::SegmentFile;
use crate::takeout::keep::Attachment;
use crate::takeout::plan::{LiveMedia, PlannedAsset, ProductPlan, live_media};
use jiff::{Timestamp, civil::Date, tz::TimeZone};
use serde_json::json;
use solstone_core_format::obsidian::{NOTE_TRANSCRIPT_FILE, NoteEntry, render_transcript_document};
use solstone_core_format::stored_markdown::Document;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

struct Write {
    entry: Entry,
    blog: String,
    name: String,
    platform: &'static str,
    record: Record,
    revision: bool,
    undated: bool,
    media_digests: BTreeMap<String, String>,
}

pub(super) struct Planner<'a> {
    pub plan: ProductPlan,
    journal: &'a Path,
    zone: &'a TimeZone,
    today: Date,
    pub selection: &'a Selection,
    previous: History,
    media: LiveMedia,
    writes: Vec<(Timestamp, Write)>,
    omissions: BTreeMap<String, usize>,
    assets: Vec<Record>,
}
impl<'a> Planner<'a> {
    pub fn new(
        journal: &'a Path,
        selection: &'a Selection,
        zone: &'a TimeZone,
        today: Date,
    ) -> io::Result<Self> {
        Ok(Self {
            plan: ProductPlan::new(SOURCE),
            journal,
            zone,
            today,
            selection,
            previous: history(journal)?,
            media: live_media(journal, SOURCE)?,
            writes: vec![],
            omissions: BTreeMap::new(),
            assets: vec![],
        })
    }
    pub fn omit(&mut self, reason: &str, n: usize) {
        *self.omissions.entry(reason.to_owned()).or_default() += n;
    }
    pub fn add(
        &mut self,
        mut blog: Blog,
        group: &str,
        selectable: bool,
        mut attachment: impl FnMut(&str) -> io::Result<Option<Attachment>>,
    ) -> io::Result<()> {
        let group_key = &hash(&(blog.platform, group))?[..20];
        let field = |s: &str| format!("blog_{group_key}_{s}");
        let mut title = if blog.title.is_empty() {
            group
        } else {
            &blog.title
        }
        .to_owned();
        if selectable
            && option(
                &mut self.plan,
                self.selection,
                &field("include"),
                title.clone(),
                &["yes", "no"],
            )? == "no"
        {
            return Ok(());
        }
        if blog.platform == "livejournal" {
            let choice = option(
                &mut self.plan,
                self.selection,
                &field("platform"),
                copy("platform"),
                &["choose", "livejournal", "dreamwidth", "other"],
            )?;
            match choice.as_str() {
                "livejournal" => {}
                "dreamwidth" => blog.platform = "dreamwidth",
                "other" => blog.platform = "journal",
                _ => self.plan.ready = false,
            }
        }
        if blog.platform == "wordpress" {
            blog.id = super::normalize_wordpress_id(&blog.id);
        }
        if blog.id.is_empty() {
            blog.id = input(
                &mut self.plan,
                self.selection,
                &field("name"),
                copy("name"),
                "",
            );
            if blog.id.is_empty() || blog.id.len() > 256 || blog.id.chars().any(char::is_control) {
                self.plan.ready = false;
                return Ok(());
            }
        }
        if blog.title.is_empty() && !selectable {
            title.clone_from(&blog.id);
        }
        if blog.platform == "blogger" {
            blog.id = blog.id.trim_end_matches(".archive").to_owned();
        }
        if blog.platform == "wordpress" {
            blog.id = super::normalize_wordpress_id(&blog.id);
        }
        if blog.entries.iter().any(|e| e.kind == "comment")
            && option(
                &mut self.plan,
                self.selection,
                &field("comments"),
                copy("comments"),
                &["yes", "no"],
            )? == "no"
        {
            blog.entries.retain(|e| e.kind != "comment");
        }
        let mut zone = self.zone.clone();
        if blog.entries.iter().any(|e| {
            absolute(&e.date).is_none() && (!e.local_date.is_empty() || !e.date.is_empty())
        }) {
            let name = input(
                &mut self.plan,
                self.selection,
                &field("zone"),
                copy("zone"),
                self.zone.iana_name().unwrap_or("UTC"),
            );
            match solstone_core_time::zone(&name) {
                Some(z) => zone = z,
                None => {
                    self.plan.ready = false;
                    return Ok(());
                }
            }
        }
        let has_media = blog
            .entries
            .iter()
            .any(|e| e.media.iter().any(|s| !s.contains("://")))
            && matches!(blog.platform, "tumblr" | "blogger");
        let originals = has_media
            && option(
                &mut self.plan,
                self.selection,
                &field("originals"),
                copy("originals"),
                &["no", "yes"],
            )? == "yes";
        for (kind, n) in &blog.omitted {
            self.omit(kind, *n);
        }
        let has_fold = blog
            .entries
            .iter()
            .any(|e| matches!(time(e, &zone, self.zone), Placement::Fold(..)));
        let fold = if has_fold {
            let choice = option(
                &mut self.plan,
                self.selection,
                &field("clock"),
                copy("clock"),
                &["choose", "earlier", "later"],
            )?;
            if choice == "choose" {
                self.plan.ready = false;
            }
            choice
        } else {
            String::new()
        };
        let stamp = |e: &Entry| match time(e, &zone, self.zone) {
            Placement::Known(t) => Some(t),
            Placement::Fold(a, b) => match fold.as_str() {
                "earlier" => Some(a),
                "later" => Some(b),
                _ => None,
            },
            Placement::Missing => None,
        };
        // A malformed or merged export can reuse an ID. Review its alternatives
        // before computing parents and times; never take whichever arrived first.
        let mut variants = BTreeMap::<(String, String), BTreeMap<String, String>>::new();
        for entry in &blog.entries {
            if entry.id.is_empty() {
                continue;
            }
            let fingerprint = hash(entry)?;
            let label = format!(
                "{} · {} · {}",
                entry.title,
                entry.modified,
                entry.body.chars().take(80).collect::<String>()
            );
            variants
                .entry((entry.kind.clone(), entry.id.clone()))
                .or_default()
                .insert(fingerprint, label);
        }
        let mut picks = BTreeMap::new();
        for (id, options) in variants
            .into_iter()
            .filter(|(_, options)| options.len() > 1)
        {
            let key = format!(
                "blog_variant_{}",
                &hash(&(blog.platform, &blog.id, &id))?[..24]
            );
            let selected = self
                .selection
                .get(&key)
                .map(String::as_str)
                .unwrap_or("choose");
            let mut choices = vec![
                json!({"value":"choose","label":copy("choose")}),
                json!({"value":"skip","label":copy("skip")}),
            ];
            choices.extend(
                options
                    .iter()
                    .map(|(value, label)| json!({"value":value,"label":label})),
            );
            if selected != "choose" && selected != "skip" && !options.contains_key(selected) {
                return Err(invalid("unknown blog entry version"));
            }
            self.plan
                .choices
                .push(json!({"key":key,"label":id.1,"options":choices,"selected":selected}));
            if selected == "choose" {
                self.plan.ready = false;
            }
            picks.insert(id, selected.to_owned());
        }
        if !picks.is_empty() {
            let mut chosen = Vec::new();
            for e in std::mem::take(&mut blog.entries) {
                if let Some(value) = picks.get(&(e.kind.clone(), e.id.clone()))
                    && *value != hash(&e)?
                {
                    self.plan.skipped += 1;
                    continue;
                }
                chosen.push(e);
            }
            blog.entries = chosen;
        }
        let posts: BTreeMap<_, _> = blog
            .entries
            .iter()
            .filter(|e| e.kind != "comment" && !e.id.is_empty())
            .map(|e| (e.id.clone(), stamp(e)))
            .collect();
        for items in blog.attachments.values_mut() {
            items.sort();
            items.dedup();
        }
        let mut matched_attachments = BTreeSet::new();
        let mut seen = BTreeMap::new();
        let mut links = 0;
        let mut orphans = 0;
        for mut entry in blog.entries {
            if entry.id.is_empty() {
                self.omit(&copy("missingid"), 1);
                continue;
            }
            if entry.kind != "comment"
                && let Some(media) = blog.attachments.get(&entry.id)
            {
                matched_attachments.insert(entry.id.clone());
                entry.media.extend(media.iter().map(|m| m.url.clone()));
                entry.linked_attachments = media.clone();
            }
            let mut parent = posts.get(&entry.post).copied();
            if entry.kind == "comment" && parent.is_none() && !entry.post.is_empty() {
                for kind in ["post", "page"] {
                    let key = hash(&(blog.platform, &blog.id, kind, &entry.post))?;
                    if let Some(r) = self
                        .previous
                        .get(&key)
                        .and_then(|rows| rows.iter().find(|r| r.placement_us.is_some()))
                    {
                        parent = Some(
                            r.placement_us
                                .and_then(|us| Timestamp::from_microsecond(us).ok()),
                        );
                        break;
                    }
                }
            }
            let own_date = stamp(&entry);
            let undated =
                entry.kind == "comment" && entry.date.is_empty() && entry.local_date.is_empty();
            if entry.kind == "comment" && parent.is_none() {
                orphans += 1;
            }
            let Some(at) = own_date.or_else(|| if undated { parent.flatten() } else { None })
            else {
                self.omit(&copy("missingdate"), 1);
                continue;
            };
            if at.to_zoned_datetime(self.zone.clone()).date() > self.today {
                self.omit(&copy("future"), 1);
                continue;
            }
            entry.tags.sort();
            entry.tags.dedup();
            entry.media.sort();
            entry.media.dedup();
            let identity = hash(&(blog.platform, &blog.id, &entry.kind, &entry.id))?;
            let revision = hash(&entry)?;
            if let Some(prior) = seen.insert(identity.clone(), revision.clone()) {
                if prior == revision {
                    self.plan.skipped += 1;
                    continue;
                }
                return Err(invalid(
                    "two different entries have the same blog identity in this export",
                ));
            }
            let prior = self
                .previous
                .get(&identity)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let matching = prior.iter().find(|r| r.revision == revision);
            let modified = absolute(&entry.modified).map(|t| t.as_microsecond());
            if matching.is_none() && !prior.is_empty() {
                let newest = prior.iter().filter_map(|r| r.modified).max();
                if matches!((modified,newest),(Some(a),Some(b)) if a<b) {
                    self.plan.skipped += 1;
                    continue;
                }
                if !(matches!((modified,newest),(Some(a),Some(b)) if a>b)
                    && prior.iter().all(|r| r.modified.is_some()))
                {
                    let key = format!("blog_conflict_{}", &identity[..24]);
                    let choice = option(
                        &mut self.plan,
                        self.selection,
                        &key,
                        detail(
                            "conflict",
                            if entry.title.is_empty() {
                                &entry.id
                            } else {
                                &entry.title
                            },
                        ),
                        &["choose", "skip", "revision"],
                    )?;
                    if choice == "choose" {
                        self.plan.ready = false;
                        continue;
                    }
                    if choice == "skip" {
                        self.plan.skipped += 1;
                        continue;
                    }
                }
            }
            let mut record = Record {
                identity,
                revision,
                modified,
                placement_us: Some(at.as_microsecond()),
                day: String::new(),
                segment: String::new(),
                assets: BTreeSet::new(),
                originals: BTreeSet::new(),
            };
            let mut media_digests = BTreeMap::new();
            for name in &entry.media {
                let Some(asset) = attachment(name)? else {
                    links += 1;
                    continue;
                };
                media_digests.insert(name.clone(), asset.digest.clone());
                let process = self
                    .media
                    .processed
                    .insert((at.as_microsecond(), asset.digest.clone()));
                let retain = originals && self.media.originals.insert(asset.digest.clone());
                if process {
                    record.assets.insert(asset.digest.clone());
                }
                if retain {
                    record.originals.insert(asset.digest.clone());
                }
                if process || retain {
                    self.plan.assets.push(PlannedAsset {
                        member: asset.member,
                        file_name: asset.file_name,
                        digest: asset.digest,
                        at,
                        media: asset.media,
                        keep_original: retain,
                        process,
                    });
                }
            }
            if let Some(existing) = matching {
                if !record.assets.is_empty() || !record.originals.is_empty() {
                    record.day.clone_from(&existing.day);
                    record.segment.clone_from(&existing.segment);
                    self.assets.push(record);
                }
                self.plan.skipped += 1;
                continue;
            }
            self.writes.push((
                at,
                Write {
                    entry,
                    blog: blog.id.clone(),
                    platform: blog.platform,
                    name: title.clone(),
                    record,
                    revision: !prior.is_empty(),
                    undated,
                    media_digests,
                },
            ));
        }
        if links > 0 {
            self.plan.lines.push(detail("links", &links.to_string()));
        }
        if orphans > 0 {
            self.plan
                .lines
                .push(detail("orphans", &orphans.to_string()));
        }
        let unplaced: usize = blog
            .attachments
            .iter()
            .filter(|(parent, _)| !matched_attachments.contains(*parent))
            .map(|(_, items)| items.len())
            .sum();
        if unplaced > 0 {
            self.omit(&copy("unplacedmedia"), unplaced);
        }
        Ok(())
    }
    pub fn finish(mut self) -> io::Result<ProductPlan> {
        let mut reserved = BTreeSet::new();
        self.writes
            .sort_by(|a, b| (a.0, &a.1.record.identity).cmp(&(b.0, &b.1.record.identity)));
        for window in crate::shared::window_by_offset(self.writes, self.zone) {
            let key = coordinate(
                self.journal,
                &window.day,
                &window.segment_key,
                &mut reserved,
            )?;
            let mut notes = Vec::new();
            for (at, mut write) in window.items {
                let e = &write.entry;
                let title = if e.title.is_empty() {
                    if e.kind == "comment" {
                        copy("reply")
                    } else {
                        copy("untitled")
                    }
                } else {
                    e.title.clone()
                };
                let mut body = Vec::new();
                if !e.author.is_empty() {
                    body.push(detail("by", &e.author));
                }
                if e.kind == "comment" && !e.post.is_empty() {
                    body.push(detail("on", &e.post));
                }
                if write.undated {
                    body.push(copy("undated"));
                }
                if write.revision {
                    body.push(copy("revised"));
                }
                body.push(e.body.clone());
                if !e.tags.is_empty() {
                    body.push(e.tags.join(", "));
                }
                for linked in &e.linked_attachments {
                    for text in [&linked.caption, &linked.alt] {
                        if !text.is_empty() {
                            body.push(text.clone());
                        }
                    }
                }
                body.extend(e.media.iter().cloned());
                for key in ["current_music", "current_mood"] {
                    if let Some(value) = e.fields.get(key).filter(|v| !v.is_empty()) {
                        body.push(detail(&key.replace('_', "."), value));
                    }
                }
                let folder = if write.name.is_empty() {
                    &write.blog
                } else {
                    &write.name
                };
                let blog_text = body.join("\n\n");
                notes.push(NoteEntry {
                    path: format!(
                        "{}/{}.md",
                        folder.replace(['/', '\n', '\r'], " "),
                        title.replace(['/', '\n', '\r'], " ")
                    ),
                    status: None,
                    body: Document::plain(blog_text.clone()),
                });
                let source_us = (!write.undated && e.local_date.len() != 10 && e.date.len() != 10)
                    .then(|| at.as_microsecond());
                self.plan.items.push(json!({
                    "id": write.record.identity, "title":title, "type":e.kind, "date":window.day,
                    "preview": e.body.chars().take(200).collect::<String>(),
                    "segments":[{"day":window.day,"key":key,"stream":STREAM}],
                    "platform":write.platform, "blog":write.blog, "entry":e,
                    "source_us":source_us, "undated_reply":write.undated, "revision":write.revision,
                    "media_digests":write.media_digests, "blog_text":blog_text
                }));
                write.record.day.clone_from(&window.day);
                write.record.segment.clone_from(&key);
                self.assets.push(write.record);
            }
            let doc = render_transcript_document(&notes);
            let display_receipt = doc.display_receipt_bytes().map_err(io::Error::other)?;
            self.plan.files.push(SegmentFile {
                day: window.day,
                segment: key,
                name: NOTE_TRANSCRIPT_FILE.to_owned(),
                contents: doc.into_text(),
                units: notes.len() as u64,
                calendar: false,
                display_receipt,
            });
        }
        self.plan.records = serde_json::to_value(self.assets)?;
        self.plan.entries = self.plan.items.len();
        if !self.omissions.is_empty() {
            for (reason, count) in self.omissions {
                self.plan.lines.push(format!("{reason} ({count})"));
            }
            self.plan.ready &= option(
                &mut self.plan,
                self.selection,
                "blog_partial",
                copy("partial"),
                &["no", "yes"],
            )? == "yes";
        }
        if self.plan.skipped > 0 {
            self.plan
                .lines
                .push(detail("skipped", &self.plan.skipped.to_string()));
        }
        Ok(self.plan)
    }
}
