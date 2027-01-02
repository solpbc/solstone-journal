// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::json;
use sha2::{Digest, Sha256};
use solstone_core_bundles::{
    Disks, DriveKind, NotBound, Recovery, Rest, Room, ThisComputer, Workspace,
};
use solstone_core_bundles_journal::{Bundles, Parts};
use tempfile::TempDir;
use zip::unstable::write::FileOptionsExt as _;
use zip::write::{SimpleFileOptions, ZipWriter};

pub const KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub struct Plenty;

impl Room for Plenty {
    fn spare(&self) -> io::Result<i64> {
        Ok(1 << 40)
    }
}

/// A key, and a drive that isn't the journal's.
pub struct Another;

impl Recovery for Another {
    fn key(&self) -> io::Result<Option<String>> {
        Ok(Some(KEY.to_owned()))
    }

    fn typed_at(&self) -> io::Result<Option<i64>> {
        Ok(Some(0))
    }

    fn bind(&self) -> Result<String, NotBound> {
        Ok(KEY.to_owned())
    }
}

impl Disks for Another {
    fn share(&self, _: &Path, _: &Path) -> Option<bool> {
        Some(false)
    }

    fn free(&self, folder: &Path) -> io::Result<u64> {
        ThisComputer.free(folder)
    }

    fn volumes(&self) -> Vec<PathBuf> {
        Vec::new()
    }
}

/// A journal, a drive, and what's put into a bundle.
pub struct Desk {
    pub journal: TempDir,
    pub drive: TempDir,
    pub source: TempDir,
}

impl Desk {
    pub fn new() -> Self {
        // A Mac's own folder for them is behind a link, and a place's path isn't.
        let within = std::env::temp_dir().canonicalize().unwrap();
        let folder = || tempfile::tempdir_in(&within).unwrap();
        Self {
            journal: folder(),
            drive: folder(),
            source: folder(),
        }
    }

    pub fn with(files: &[(&str, &[u8])]) -> (Self, String) {
        let desk = Self::new();
        for (path, contents) in files {
            desk.put(path, contents);
        }
        let id = desk.list();
        (desk, id)
    }

    pub fn put(&self, path: &str, contents: impl AsRef<[u8]>) {
        let path = self.source.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    pub fn workspace(&self) -> Workspace<'_> {
        Workspace::new(self.journal.path(), &Plenty, Arc::default())
            .with_places(&Another, &Another)
            .in_pieces_of(128 << 10, 16 << 10, 20)
    }

    pub fn list(&self) -> String {
        let source = [self.source.path().to_path_buf()];
        let bundle = self.workspace().add(&source, None, false).unwrap();
        assert_eq!(bundle.rest, Rest::Listed);
        bundle.id
    }

    /// Saves it, and what it was made from goes.
    pub fn save(&self, id: &str) {
        let workspace = self.workspace();
        let place = workspace.add_place(self.drive.path(), DriveKind::External);
        workspace.save_to(id, &place.unwrap().id).unwrap();
        assert_eq!(workspace.saved_bundles().unwrap().saved.len(), 1);
        fs::remove_dir_all(self.source.path()).unwrap();
    }

    pub fn parts(&self, id: &str) -> Parts {
        let workspace = self.workspace();
        Bundles::new(self.journal.path(), &workspace)
            .parts(id)
            .unwrap()
    }

    /// Forgets what was found out, so that it's asked again.
    pub fn asked_again(&self, id: &str) -> Parts {
        fs::remove_file(self.kept(id)).unwrap();
        self.parts(id)
    }

    pub fn kept(&self, id: &str) -> PathBuf {
        let folder = self.journal.path().join("indexer/bundle-parts");
        folder.join(format!("{id}.json"))
    }

    pub fn assert_nothing_taken(&self) {
        let taken = self.journal.path().join("bundles/.workspace/taken");
        assert!(!taken.exists());
    }
}

/// The path of each, what's around it, and whose it is.
pub fn found(parts: &Parts) -> Vec<(String, String)> {
    let line = |part: &solstone_core_bundles_journal::Part| {
        let mut path = part.around.clone();
        path.push(part.path.clone());
        (path.join(" > "), part.importer.clone())
    };
    let mut found: Vec<_> = parts.parts.iter().map(line).collect();
    found.sort();
    found
}

pub fn sha256(bytes: &[u8]) -> String {
    let is = Sha256::digest(bytes);
    is.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn zip_of(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, contents) in members {
        let plain = SimpleFileOptions::default();
        zip.start_file(*name, plain).unwrap();
        zip.write_all(contents).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Locked with this password.
pub fn locked_zip_of(password: &str, members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, contents) in members {
        let locked = SimpleFileOptions::default().with_deprecated_encryption(password.as_bytes());
        zip.start_file(*name, locked.unwrap()).unwrap();
        zip.write_all(contents).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub fn tar_of(members: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar = tar::Builder::new(Vec::new());
    for (name, contents) in members {
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o644);
        tar.append_data(&mut header, name, *contents).unwrap();
    }
    tar.into_inner().unwrap()
}

pub fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    packed.write_all(bytes).unwrap();
    packed.finish().unwrap()
}

pub fn chatgpt() -> Vec<u8> {
    let of = |role: &str, text: &str| json!({"author": {"role": role}, "content": {"parts": [text]}, "create_time": 1773230400.0});
    let talk = json!([{
        "mapping": {
            "root": {"message": of("user", "Hello"), "parent": null},
            "leaf": {"message": of("assistant", "Hi"), "parent": "root"},
        },
        "current_node": "leaf",
    }]);
    zip_of(&[("conversations.json", talk.to_string().as_bytes())])
}

pub fn claude() -> Vec<u8> {
    let at = "2026-03-11T12:00:00";
    let talk = json!([{
        "created_at": at,
        "chat_messages": [
            {"sender": "human", "text": "Hello", "created_at": at},
            {"sender": "assistant", "text": "Hi", "created_at": at},
        ],
    }]);
    zip_of(&[("conversations.json", talk.to_string().as_bytes())])
}

pub fn gemini() -> Vec<u8> {
    let talk = json!([{
        "time": "2026-03-11T12:02:00Z",
        "subtitles": [{"name": "Hello"}],
        "safeHtmlItem": [{"html": "<p>Hi</p>"}],
        "products": ["Gemini"],
        "header": "Gemini",
    }]);
    let name = "Takeout/My Activity/Gemini Apps/MyActivity.json";
    zip_of(&[(name, talk.to_string().as_bytes())])
}

/// With notes, which is what the journal takes from one.
pub fn takeout() -> Vec<u8> {
    let note = json!({
        "title": "Milk",
        "textContent": "and bread",
        "createdTimestampUsec": 1_773_230_400_000_000_u64,
        "isPinned": false,
        "isArchived": false,
        "isTrashed": false,
    });
    zip_of(&[
        ("Takeout/Keep/Milk.json", note.to_string().as_bytes()),
        ("Takeout/archive_browser.html", b"<html></html>"),
    ])
}

pub fn calendar(title: &str) -> Vec<u8> {
    [
        "BEGIN:VCALENDAR",
        "VERSION:2.0",
        "PRODID:-//made up//EN",
        "BEGIN:VEVENT",
        "UID:1@example.com",
        "DTSTAMP:20260311T120000Z",
        "DTSTART:20260311T120000Z",
        "DTEND:20260311T130000Z",
        &format!("SUMMARY:{title}"),
        "END:VEVENT",
        "END:VCALENDAR",
        "",
    ]
    .join("\r\n")
    .into_bytes()
}

pub fn evernote() -> Vec<u8> {
    let head = r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE en-export SYSTEM "http://xml.evernote.com/pub/evernote-export4.dtd">"#;
    let note = "<en-export><note><title>Milk</title></note></en-export>";
    format!("{head}{note}").into_bytes()
}

pub fn strava() -> Vec<u8> {
    let list = b"Activity ID,Activity Date,Activity Name\n1,\"Mar 11, 2026, 12:00:00 PM\",Run\n";
    zip_of(&[
        ("activities.csv", list),
        ("profile.csv", b"Athlete ID\n1\n"),
    ])
}

pub fn apple_health() -> Vec<u8> {
    let export =
        br#"<?xml version="1.0" encoding="UTF-8"?><HealthData locale="en_US"></HealthData>"#;
    zip_of(&[("apple_health_export/export.xml", export)])
}

/// One of each kind that a journal takes from a single file, and whose it is.
pub fn every_kind() -> Vec<(&'static str, Vec<u8>, &'static str)> {
    let posts = "your_facebook_activity/posts/your_posts_1.json";
    let people = b"First Name,Last Name,URL,Connected On\n\
        Theo,Park,https://www.linkedin.com/in/theo-park,05 Jan 2023\n";
    let at = "2026-03-02T04:30:00+00:00";
    let mem = json!({
        "status": "Complete",
        "notes": [{"path": "notes/Milk.md", "title": "Milk", "collections": [], "created_at": at, "modified_at": at}],
        "issues": [],
        "captured_at": at,
        "attachments": [],
    });
    let day_one = json!({
        "metadata": {"version": "1.0"},
        "entries": [{
            "uuid": "00000000000000000000000000000001",
            "creationDate": "2026-03-02T04:30:00Z",
            "modifiedDate": "2026-03-02T04:30:00Z",
            "isPinned": false,
            "text": "Milk",
        }],
    });
    let blogger = br#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:b="http://schemas.google.com/blogger/2018"><id>tag:blogger.com,1999:blog-100</id><entry><id>tag:blogger.com,1999:blog-100.post-3</id><b:type>POST</b:type><b:status>LIVE</b:status><b:created>2008-04-02T01:00:00Z</b:created><published>2008-04-03T01:00:00Z</published><content type="text">hello</content></entry></feed>"#;
    let wordpress = br#"<rss xmlns:w="https://wordpress.org/export/1.2/" xmlns:content="http://purl.org/rss/1.0/modules/content/"><channel><w:wxr_version>1.2</w:wxr_version><w:base_blog_url>https://example.org</w:base_blog_url><item><w:post_type>post</w:post_type><w:post_id>7</w:post_id><title>camp</title><content:encoded><![CDATA[<p>ferry home</p>]]></content:encoded><w:post_date_gmt>2008-04-01 00:01:00</w:post_date_gmt><w:status>publish</w:status></item></channel></rss>"#;
    let monthly = b"itemid,eventtime,event,current_mood\n123,2004-04-12 12:00:00,ferry,cheerful\n";
    let journal = br#"{"solstone_version":"2","exported_at":"today"}"#;
    let entry = br#"<!DOCTYPE html><html><body><div class="pageContainer"><div class="pageHeader">Tuesday, December 1, 2026</div><div class="title">Milk</div><div class='bodyText'><p class="p1"><span class="s1">and bread</span></p></div></div></body></html>"#;
    let entries =
        br#"<html><body><a href="Entries/2026-12-01_Milk.html">Dec 1, 2026</a></body></html>"#;
    vec![
        ("chatgpt.zip", chatgpt(), "chatgpt"),
        ("claude.zip", claude(), "claude"),
        ("gemini.zip", gemini(), "gemini"),
        ("takeout.zip", takeout(), "google_takeout"),
        ("notes.enex", evernote(), "evernote"),
        ("dates.ics", calendar("Lunch"), "ics"),
        ("strava.zip", strava(), "strava"),
        ("export.zip", apple_health(), "apple_health"),
        (
            "AppleJournalEntries.zip",
            zip_of(&[
                ("AppleJournalEntries/index.html", entries),
                ("AppleJournalEntries/Entries/2026-12-01_Milk.html", entry),
            ]),
            "apple_journal",
        ),
        ("facebook.zip", zip_of(&[(posts, b"[]")]), "facebook"),
        (
            "linkedin.zip",
            zip_of(&[("Connections.csv", people)]),
            "linkedin",
        ),
        (
            "mem.zip",
            zip_of(&[
                ("manifest.json", mem.to_string().as_bytes()),
                ("notes/Milk.md", b"# Milk\n"),
            ]),
            "mem",
        ),
        (
            "Field notes.zip",
            zip_of(&[("Field notes.json", day_one.to_string().as_bytes())]),
            "day_one",
        ),
        ("feed.atom", blogger.to_vec(), "old_blogs"),
        ("blog.xml", wordpress.to_vec(), "old_blogs"),
        ("2004-04.csv", monthly.to_vec(), "old_blogs"),
        (
            "journal.zip",
            zip_of(&[("_export.json", journal)]),
            "journal_archive",
        ),
    ]
}
