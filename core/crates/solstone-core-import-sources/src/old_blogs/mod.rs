// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Offline readers for dated posts and attributed replies in blog exports.
mod archive;
mod blogger;
mod history;
mod plan;
mod review;
pub use archive::{AssetReader, claims_blogger, plan_blogger_group, plan_standalone};
pub(crate) mod markup;
mod monthly;
mod tumblr;
mod wordpress;
mod xml;

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read, Seek};
use std::path::Path;

use serde::{Deserialize, Serialize};
use zip::ZipArchive;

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

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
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
        self.push_with_limit(e, MAX_ENTRIES)
    }
    pub(super) fn push_with_limit(&mut self, e: Entry, limit: usize) -> io::Result<()> {
        if self.entries.len() >= limit {
            return Err(invalid("too many blog entries"));
        }
        self.entries.push(e);
        Ok(())
    }
    fn omit(&mut self, kind: &str) {
        self.omit_many(kind, 1);
    }
    pub(super) fn omit_many(&mut self, kind: &str, count: usize) {
        if count == 0 {
            return;
        }
        let key = if self.omitted.len() >= 64 && !self.omitted.contains_key(kind) {
            "other"
        } else {
            kind
        };
        *self.omitted.entry(key.to_owned()).or_default() += count;
    }
}

pub(super) fn normalize_wordpress_id(value: &str) -> String {
    value.trim().trim_end_matches('/').to_owned()
}

fn safe_zip_name(name: &str) -> bool {
    let trimmed = name.strip_suffix('/').unwrap_or(name);
    let raw = trimmed.as_bytes();
    let drive_path = raw.first().is_some_and(u8::is_ascii_alphabetic) && raw.get(1) == Some(&b':');
    !drive_path
        && !name.contains(['\\', '\0'])
        && !name.chars().any(char::is_control)
        && trimmed
            .split('/')
            .all(|part| !matches!(part, "" | "." | ".."))
}

pub(super) fn open_zip_names<R: Read + Seek>(
    zip: ZipArchive<R>,
    allow_root_style_css: bool,
) -> io::Result<(ZipArchive<R>, BTreeMap<String, usize>, bool)> {
    if zip.len() > MAX_ENTRIES {
        return Err(invalid("too many blog ZIP members"));
    }
    let (mut zip, members) = crate::zip_names::prove_open_zip(zip).map_err(invalid)?;
    let mut names = BTreeMap::new();
    let mut saw_root_style_css = false;
    for (i, n) in members.into_iter().enumerate() {
        // Some native Tumblr posts.zip files include this one unused absolute stylesheet.
        if n == "/style.css" {
            if allow_root_style_css {
                saw_root_style_css = true;
                continue;
            }
            return Err(invalid("invalid blog ZIP member"));
        }
        if !safe_zip_name(&n) {
            return Err(invalid("invalid blog ZIP member"));
        }
        let f = zip.by_index(i).map_err(invalid)?;
        if f.is_dir() {
            if f.unix_mode()
                .is_some_and(|m| !matches!(m & 0o170000, 0 | 0o040000))
            {
                return Err(invalid("invalid blog ZIP member"));
            }
            continue;
        }
        if f.unix_mode()
            .is_some_and(|m| !matches!(m & 0o170000, 0 | 0o100000))
            || names.insert(n, i).is_some()
        {
            return Err(invalid("ambiguous blog ZIP member"));
        }
    }
    Ok((zip, names, saw_root_style_css))
}

pub(super) fn read_zip_bytes<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    index: usize,
    limit: u64,
) -> io::Result<Vec<u8>> {
    let member = zip.by_index(index).map_err(invalid)?;
    let size = member.size();
    if size > limit {
        return Err(invalid("blog ZIP member exceeds limit"));
    }
    let mut buf = Vec::new();
    member
        .take(size.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(invalid)?;
    if buf.len() as u64 != size {
        return Err(invalid("inconsistent blog ZIP member size"));
    }
    Ok(buf)
}

fn peek_zip_xml_root<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    index: usize,
    max_bytes: u64,
) -> io::Result<Layout> {
    let member = zip.by_index(index).map_err(invalid)?;
    let limit = member
        .size()
        .min(max_bytes)
        .min(xml::MAX_RECORD_BYTES as u64);
    let mut limited = member.take(limit);
    let mut head = [0u8; 3];
    let mut n = 0;
    while n < 3 {
        let got = limited.read(&mut head[n..]).map_err(invalid)?;
        if got == 0 {
            break;
        }
        n += got;
    }
    let prefix = if head[..n] == [0xef, 0xbb, 0xbf] {
        &[][..]
    } else {
        &head[..n]
    };
    xml::root_layout(BufReader::new(prefix.chain(limited)))
}

pub(super) fn read_zip_with_limits<R: Read + Seek>(
    reader: R,
    max_bytes: u64,
    max_entries: usize,
) -> io::Result<Blog> {
    let (mut zip, members, saw_root_style_css) =
        open_zip_names(ZipArchive::new(reader).map_err(invalid)?, true)?;
    let has_tumblr_marker = members.contains_key("posts.zip")
        || members.keys().any(|name| tumblr::post_id(name).is_some())
        || match members
            .get("posts.xml")
            .or_else(|| members.get("posts/posts.xml"))
        {
            Some(&index) => matches!(
                peek_zip_xml_root(&mut zip, index, max_bytes),
                Ok(Layout::Tumblr)
            ),
            None => false,
        };
    if has_tumblr_marker {
        return tumblr::archive_from(zip, members);
    }
    if saw_root_style_css {
        return Err(invalid("invalid blog ZIP member"));
    }
    wordpress::read_zip_with_limits(&mut zip, &members, max_bytes, max_entries)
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
            return Err(invalid("blog archive exceeds size limit"));
        }
        return read_zip_with_limits(reader.into_inner(), MAX_EXPORT_BYTES, MAX_ENTRIES);
    }
    if size > MAX_EXPORT_BYTES {
        return Err(invalid("blog file exceeds size limit"));
    }
    let has_bom = prefix.starts_with(&[0xef, 0xbb, 0xbf]);
    let prefix = prefix
        .strip_prefix(&[0xef, 0xbb, 0xbf])
        .unwrap_or(prefix)
        .trim_ascii_start();
    if prefix.starts_with(b"<") {
        if has_bom {
            reader.consume(3);
        }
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

pub(crate) fn html(s: &str) -> io::Result<String> {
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
