// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Blog, Entry, html, invalid, markup, xml};
use jiff::civil::DateTime;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Cursor, Read, Seek};
use zip::ZipArchive;

const MAX_INNER: u64 = 128 * 1024 * 1024;
const MAX_PAGE: u64 = 4 * 1024 * 1024;

pub(super) fn names<R: Read + Seek>(
    zip: ZipArchive<R>,
) -> io::Result<(ZipArchive<R>, BTreeMap<String, usize>)> {
    if zip.len() > 100_000 {
        return Err(invalid("too many Tumblr ZIP members"));
    }
    let (mut zip, members) = crate::zip_names::prove_open_zip(zip).map_err(invalid)?;
    let mut names = BTreeMap::new();
    for (i, n) in members.into_iter().enumerate() {
        // Some native posts.zip files include this one unused absolute stylesheet.
        if n == "/style.css" {
            continue;
        }
        if n.contains(['\\', '\0'])
            || n.strip_suffix('/')
                .unwrap_or(&n)
                .split('/')
                .any(|p| matches!(p, "" | "." | ".."))
        {
            return Err(invalid("invalid Tumblr ZIP member"));
        }
        let f = zip.by_index(i).map_err(invalid)?;
        if f.is_dir() {
            continue;
        }
        if f.unix_mode()
            .is_some_and(|m| !matches!(m & 0o170000, 0 | 0o100000))
            || names.insert(n, i).is_some()
        {
            return Err(invalid("ambiguous Tumblr ZIP member"));
        }
    }
    Ok((zip, names))
}

pub(super) fn bytes<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    index: usize,
    limit: u64,
) -> io::Result<Vec<u8>> {
    let member = zip.by_index(index).map_err(invalid)?;
    let size = member.size();
    if size > limit {
        return Err(invalid("Tumblr ZIP member exceeds limit"));
    }
    let mut buf = Vec::new();
    member.take(size + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 != size {
        return Err(invalid("inconsistent Tumblr ZIP member size"));
    }
    Ok(buf)
}

fn post_id(name: &str) -> Option<&str> {
    let (dir, file) = name.rsplit_once('/')?;
    if !matches!(dir, "html" | "posts" | "posts/html") {
        return None;
    }
    file.strip_suffix(".html")
        .filter(|id| !id.is_empty() && id.len() <= 24 && id.bytes().all(|b| b.is_ascii_digit()))
}

fn footer_date(value: &str) -> String {
    let parts: Vec<_> = value.split_whitespace().collect();
    if parts.len() != 4 {
        return String::new();
    }
    let d = parts[1]
        .trim_end_matches(',')
        .trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let raw = format!(
        "{} {d} {} {}",
        parts[0],
        parts[2],
        parts[3].to_ascii_uppercase()
    );
    DateTime::strptime("%B %d %Y %I:%M%p", raw)
        .map(|d| d.to_string())
        .unwrap_or_default()
}

fn page(id: &str, raw: &str) -> io::Result<Option<Entry>> {
    html(raw)?;
    let dom = html2text::config::plain()
        .parse_html(raw.as_bytes())
        .map_err(invalid)?;
    let all = markup::elements(&dom.document)?;
    let Some(body) = all
        .iter()
        .find(|n| n.element_name().as_deref() == Some("body"))
    else {
        return Ok(None);
    };
    // Native chrome is a direct child of body. A footer quoted in a reblog is content.
    let Some(footer) = body
        .children
        .borrow()
        .iter()
        .rev()
        .find(|n| markup::attr(n, "id") == "footer")
        .cloned()
    else {
        return Ok(None);
    };
    let nodes = markup::elements(&footer)?;
    let Some(stamp) = nodes.iter().find(|n| markup::attr(n, "id") == "timestamp") else {
        return Ok(None);
    };
    let credits: Vec<_> = all
        .iter()
        .map(|n| markup::attr(n, "data-tumblr-attribution"))
        .filter(|s| !s.is_empty())
        .collect();
    let local_date = footer_date(html(&markup::serialize(stamp)?)?.trim());
    let tags = nodes
        .iter()
        .filter(|n| {
            markup::attr(n, "class")
                .split_whitespace()
                .any(|s| s == "tag")
        })
        .map(|n| html(&markup::serialize(n)?))
        .collect::<io::Result<_>>()?;
    markup::remove(&footer);
    let title = if let Some(h) = body
        .children
        .borrow()
        .iter()
        .find(|n| n.element_name().as_deref() == Some("h1"))
        .cloned()
    {
        let t = html(&markup::serialize(&h)?)?
            .trim_start_matches('#')
            .trim()
            .to_owned();
        Some((h, t))
    } else {
        None
    };
    let title = title
        .map(|(h, t)| {
            markup::remove(&h);
            t
        })
        .unwrap_or_default();
    let (media, text) = markup::media_and_text(&markup::serialize(body)?)?;
    Ok(Some(Entry {
        id: id.to_owned(),
        kind: "post".into(),
        local_date,
        fields: if credits.is_empty() {
            BTreeMap::new()
        } else {
            BTreeMap::from([("media_attribution".into(), credits.join("\n"))])
        },
        body: text,
        title,
        media,
        tags,
        ..Entry::default()
    }))
}

fn post_files<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    members: &BTreeMap<String, usize>,
    blog: &mut Blog,
) -> io::Result<()> {
    let mut indices = BTreeMap::new();
    if let Some(index) = members
        .get("posts.xml")
        .or_else(|| members.get("posts/posts.xml"))
    {
        let data = bytes(zip, *index, MAX_INNER)?;
        if xml::stream(&data[..], |layout, n| {
            if layout != xml::Layout::Tumblr || n.name != "post" {
                return Ok(());
            }
            let id = n.attr("id").to_owned();
            if id.is_empty() || indices.insert(id.clone(), blog.entries.len()).is_some() {
                return Err(invalid("ambiguous Tumblr post identity"));
            }
            let mut body = Vec::new();
            let mut media = Vec::new();
            for c in &n.children {
                match c.name.as_str() {
                    "tag" | "photo-url" | "regular-title" => {}
                    _ if !c.text.trim().is_empty() => {
                        let (refs, text) = markup::media_and_text(&c.text)?;
                        media.extend(refs);
                        body.push(text);
                    }
                    _ => {}
                }
            }
            if let Some(photo) = n
                .all("photo-url")
                .max_by_key(|n| n.attr("max-width").parse::<u32>().unwrap_or(0))
            {
                media.push(photo.text.clone());
            }
            for photo in n.all("photoset").flat_map(|set| set.all("photo")) {
                if let Some(original) = photo
                    .all("photo-url")
                    .max_by_key(|v| v.attr("max-width").parse::<u32>().unwrap_or(0))
                {
                    media.push(original.text.clone());
                }
            }
            let date = n
                .attr("unix-timestamp")
                .parse::<i64>()
                .ok()
                .and_then(|s| jiff::Timestamp::from_second(s).ok())
                .map(|t| t.to_string())
                .or_else(|| {
                    jiff::fmt::rfc2822::parse(n.attr("date-gmt"))
                        .ok()
                        .map(|z| z.timestamp().to_string())
                })
                .unwrap_or_default();
            if blog.id.is_empty() {
                blog.id = n.attr("tumblelog").to_owned();
            }
            blog.push(Entry {
                id,
                kind: "post".into(),
                fields: n.attrs.clone(),
                date,
                title: n.value("regular-title"),
                body: body.join("\n\n"),
                media,
                link: n.attr("url").to_owned(),
                status: n.attr("state").to_owned(),
                tags: n.all("tag").map(|c| c.text.clone()).collect(),
                ..Entry::default()
            })
        })? != xml::Layout::Tumblr
        {
            return Err(invalid("unsupported Tumblr post XML"));
        }
    }
    let mut remaining = MAX_INNER;
    for (name, index) in members {
        let Some(id) = post_id(name) else { continue };
        let data = bytes(zip, *index, remaining.min(MAX_PAGE))?;
        remaining -= data.len() as u64;
        match page(id, std::str::from_utf8(&data).map_err(invalid)?)? {
            Some(e) => {
                if let Some(&index) = indices.get(id) {
                    let primary = &mut blog.entries[index];
                    if primary.body.is_empty() {
                        primary.body = e.body;
                    }
                    if primary.title.is_empty() {
                        primary.title = e.title;
                    }
                    if primary.local_date.is_empty() {
                        primary.local_date = e.local_date;
                    }
                    primary.media.extend(e.media);
                    primary.fields.extend(e.fields);
                    primary.tags.extend(e.tags);
                } else {
                    indices.insert(id.to_owned(), blog.entries.len());
                    blog.push(e)?;
                }
            }
            None => blog.omit("unrecognized post pages"),
        }
    }
    Ok(())
}

pub(super) fn archive(file: File) -> io::Result<Blog> {
    let (mut zip, members) = names(ZipArchive::new(file).map_err(invalid)?)?;
    let mut blog = Blog {
        platform: "tumblr",
        ..Blog::default()
    };
    if let Some(index) = members.get("posts.zip") {
        let data = bytes(&mut zip, *index, MAX_INNER)?;
        let (mut inner, inner_members) =
            names(ZipArchive::new(Cursor::new(data)).map_err(invalid)?)?;
        post_files(&mut inner, &inner_members, &mut blog)?;
    } else {
        post_files(&mut zip, &members, &mut blog)?;
    }
    if blog.entries.is_empty() {
        return Err(invalid("no recognized Tumblr posts"));
    }
    let referenced: BTreeSet<_> = blog
        .entries
        .iter()
        .flat_map(|e| e.media.iter())
        .filter_map(|s| super::archive::tumblr_file(s))
        .map(str::to_owned)
        .collect();
    for name in members.keys() {
        if name.starts_with("media/") && !referenced.contains(name) {
            blog.omit("unreferenced media");
        }
        if name.starts_with("messages") {
            blog.omit("message files");
        }
        if name.ends_with(".csv") {
            blog.omit("CSV files");
        }
    }
    Ok(blog)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_outer_post_date_and_its_exact_media_reference() {
        let post = page("44", r#"<html><body><h1>Trip</h1><blockquote><div id="footer"><span id="timestamp">June 1st, 2010 1:00pm</span></div></blockquote><img src="../../media/44_0.gif"><div id="footer"><span id="timestamp"> June 15th, 2026 10:57pm </span></div></body></html>"#).unwrap().unwrap();
        assert_eq!(post.title, "Trip");
        assert!(post.local_date.starts_with("2026-06-15T22:57"));
        assert_eq!(post.media, ["../../media/44_0.gif"]);
        assert!(post.body.contains("2010"));
        assert!(!post.body.contains("2026"));
    }
}
