// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline readers for dated posts and attributed replies in blog exports.
mod archive;
mod blogger;
mod history;
mod plan;
mod review;
pub use archive::{AssetReader, claims_blogger, plan_blogger_group, plan_standalone};
mod markup;
mod monthly;
mod tumblr;
mod wordpress;
mod xml;

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::nofollow_open::open_regular_file;
use xml::{Layout, Node};

const MAX_EXPORT_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ENTRIES: usize = 100_000;

fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub kind: String,
    pub parent: String,
    pub post: String,
    pub author: String,
    pub date: String,
    pub local_date: String,
    pub created: String,
    pub modified: String,
    pub title: String,
    pub body: String,
    pub link: String,
    pub status: String,
    pub tags: Vec<String>,
    pub media: Vec<String>,
    pub linked_attachments: Vec<LinkedAttachment>,
    pub fields: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinkedAttachment {
    pub id: String,
    pub url: String,
    pub title: String,
    pub caption: String,
    pub alt: String,
}

#[derive(Default, Debug)]
pub struct Blog {
    pub platform: &'static str,
    pub id: String,
    pub title: String,
    pub entries: Vec<Entry>,
    pub omitted: BTreeMap<String, usize>,
    pub attachments: BTreeMap<String, Vec<LinkedAttachment>>,
    recognized: bool,
}

impl Blog {
    fn push(&mut self, e: Entry) -> io::Result<()> {
        if self.entries.len() >= MAX_ENTRIES {
            return Err(invalid("too many blog entries"));
        }
        self.entries.push(e);
        Ok(())
    }
    fn omit(&mut self, kind: &str) {
        let key = if self.omitted.len() >= 64 && !self.omitted.contains_key(kind) {
            "other"
        } else {
            kind
        };
        *self.omitted.entry(key.to_owned()).or_default() += 1;
    }
}

/// Parse the contents of a standalone XML export or a single Blogger feed.
pub fn read_xml<R: BufRead>(reader: R) -> io::Result<Blog> {
    let mut blog = Blog::default();
    let mut input = reader.take(MAX_EXPORT_BYTES + 1);
    let layout = xml::stream(&mut input, |layout, child| match layout {
        Layout::Wxr => wordpress::read(&mut blog, child),
        Layout::Blogger => blogger::read(&mut blog, child),
        Layout::Monthly => monthly::read(&mut blog, child),
        Layout::Tumblr => Err(invalid("Tumblr post XML belongs inside its archive")),
    })?;
    if input.limit() == 0 {
        return Err(invalid("blog export exceeds size limit"));
    }
    blog.platform = match layout {
        Layout::Wxr => "wordpress",
        Layout::Blogger => "blogger",
        Layout::Monthly => "livejournal",
        Layout::Tumblr => return Err(invalid("unexpected Tumblr XML")),
    };
    if !blog.recognized {
        return Err(invalid("unrecognized blog export format"));
    }
    if blog.platform == "blogger" {
        blogger::resolve_pages(&mut blog);
    }
    Ok(blog)
}

pub fn read_file(path: &Path) -> io::Result<Blog> {
    let mut reader = BufReader::new(open_regular_file(path)?);
    let size = reader.get_ref().metadata()?.len();
    let prefix = reader.fill_buf()?;
    if prefix.starts_with(b"PK\x03\x04") {
        if size > 4 * 1024 * 1024 * 1024 {
            return Err(invalid("Tumblr archive exceeds size limit"));
        }
        return tumblr::archive(reader.into_inner());
    }
    if size > MAX_EXPORT_BYTES {
        return Err(invalid("blog file exceeds size limit"));
    }
    let prefix = prefix
        .strip_prefix(&[0xef, 0xbb, 0xbf])
        .unwrap_or(prefix)
        .trim_ascii_start();
    if prefix.starts_with(b"<") {
        return read_xml(reader);
    }
    let line = prefix.split(|b| *b == b'\n').next().unwrap_or_default();
    if !line.contains(&b',') || !line.windows(6).any(|w| w == b"itemid") {
        return Err(invalid("unrecognized blog export"));
    }
    monthly::csv(reader)
}

fn nonempty(a: String, b: String) -> String {
    if a.trim().is_empty() { b } else { a }
}

fn html(s: &str) -> io::Result<String> {
    use solstone_core_doc_extract::{ExtractLimits, ExtractOutcome, extract_bytes};
    if s.trim().is_empty() || !s.contains('<') {
        return Ok(s.to_owned());
    }
    let result = extract_bytes(s.as_bytes(), Some("post.html"), &ExtractLimits::default())
        .map_err(invalid)?;
    match result {
        ExtractOutcome::Extracted(doc) if !doc.truncated => Ok(doc.markdown),
        ExtractOutcome::Empty { .. } => Ok(String::new()),
        _ => Err(invalid("unreadable or oversized blog HTML")),
    }
}

#[cfg(test)]
mod tests;

/// Detect a supported payload before binding the upload to bulk review.
pub fn claims_path(path: &Path) -> bool {
    read_file(path).is_ok_and(|blog| !blog.entries.is_empty())
}
