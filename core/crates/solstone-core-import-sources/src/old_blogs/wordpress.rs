// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{
    Blog, Entry, Node, invalid, markup, nonempty, normalize_wordpress_id, read_xml, read_zip_bytes,
};
use std::collections::BTreeMap;
use std::io::{self, Read, Seek};
use zip::ZipArchive;

fn sql(value: String, utc: bool) -> String {
    if value.starts_with("0000-") || value.is_empty() {
        return String::new();
    }
    let value = value.replace(' ', "T");
    if utc { format!("{value}Z") } else { value }
}

pub(super) fn read(blog: &mut Blog, node: Node) -> io::Result<()> {
    match node.name.as_str() {
        "title" => blog.title = node.text,
        "wp:base_blog_url" => blog.id = node.text,
        "wp:wxr_version" => {
            if !matches!(node.text.trim(), "1.0" | "1.1" | "1.2") {
                return Err(invalid("unsupported WordPress export version"));
            }
            blog.recognized = true;
        }
        "item" => {
            let kind = node.value("wp:post_type");
            if kind == "attachment" {
                let url = node.value("wp:attachment_url");
                if !url.is_empty() {
                    blog.attachments
                        .entry(node.value("wp:post_parent"))
                        .or_default()
                        .push(super::LinkedAttachment {
                            id: node.value("wp:post_id"),
                            url,
                            title: node.value("title"),
                            caption: nonempty(
                                node.value("excerpt:encoded"),
                                node.value("description"),
                            ),
                            alt: node
                                .all("wp:postmeta")
                                .find(|n| n.value("wp:meta_key") == "_wp_attachment_image_alt")
                                .map(|n| n.value("wp:meta_value"))
                                .unwrap_or_default(),
                        });
                }
                return Ok(());
            }
            if !matches!(kind.as_str(), "post" | "page") {
                blog.omit(&kind);
                return Ok(());
            }
            let id = node.value("wp:post_id");
            let (media, body) = markup::media_and_text(&node.value("content:encoded"))?;
            let mut entry = Entry {
                id: id.clone(),
                kind,
                title: node.value("title"),
                body,
                media,
                author: node.value("dc:creator"),
                link: node.value("link"),
                status: node.value("wp:status"),
                date: nonempty(
                    sql(node.value("wp:post_date_gmt"), true),
                    node.value("pubDate"),
                ),
                local_date: sql(node.value("wp:post_date"), false),
                modified: sql(node.value("wp:post_modified_gmt"), true),
                tags: node.all("category").map(|c| c.text.clone()).collect(),
                ..Entry::default()
            };
            if !node.value("wp:post_password").is_empty() {
                entry
                    .fields
                    .insert("password-protected".into(), "true".into());
            }
            blog.push(entry)?;
            for c in node.all("wp:comment") {
                let parent = c.value("wp:comment_parent");
                let fields = [
                    ("type", "wp:comment_type"),
                    ("author_url", "wp:comment_author_url"),
                ]
                .into_iter()
                .map(|(k, source)| (k.to_owned(), c.value(source)))
                .filter(|(_, v)| !v.is_empty())
                .collect();

                let (media, body) = markup::media_and_text(&c.value("wp:comment_content"))?;
                blog.push(Entry {
                    id: c.value("wp:comment_id"),
                    kind: "comment".into(),
                    post: id.clone(),
                    fields,
                    parent: if parent == "0" { String::new() } else { parent },
                    author: c.value("wp:comment_author"),
                    date: sql(c.value("wp:comment_date_gmt"), true),
                    local_date: sql(c.value("wp:comment_date"), false),
                    body,
                    media,
                    status: c.value("wp:comment_approved"),
                    ..Entry::default()
                })?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn is_macos_metadata(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or("");
    let leaf = path.rsplit('/').next().unwrap_or(path);
    first == "__MACOSX" || leaf.eq_ignore_ascii_case(".DS_Store") || leaf.starts_with("._")
}

fn is_xml_member(path: &str) -> bool {
    let leaf = path.rsplit('/').next().unwrap_or(path);
    leaf.rsplit_once('.')
        .is_some_and(|(stem, ext)| !stem.is_empty() && ext.eq_ignore_ascii_case("xml"))
}

pub(super) fn read_zip_with_limits<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    members: &BTreeMap<String, usize>,
    max_bytes: u64,
    max_entries: usize,
) -> io::Result<Blog> {
    let mut xml_members = Vec::new();
    for (name, &index) in members {
        if is_macos_metadata(name) {
            continue;
        }
        if !is_xml_member(name) {
            return Err(invalid("no recognized blog export in ZIP archive"));
        }
        xml_members.push(index);
    }
    if xml_members.is_empty() {
        return Err(invalid("no recognized blog export in ZIP archive"));
    }
    let mut remaining = max_bytes;
    let mut expected_id: Option<String> = None;
    let mut merged = Blog {
        platform: "wordpress",
        recognized: true,
        ..Blog::default()
    };
    for index in xml_members {
        let size = zip.by_index(index).map_err(invalid)?.size();
        if size > remaining {
            return Err(invalid("WordPress export exceeds size limit"));
        }
        remaining -= size;
        let data = read_zip_bytes(zip, index, size)?;
        let slice = data.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&data);
        let part = read_xml(slice)?;
        if part.platform != "wordpress" {
            return Err(invalid("unrecognized WordPress export in ZIP archive"));
        }
        let part_id = normalize_wordpress_id(&part.id);
        match &expected_id {
            None => expected_id = Some(part_id),
            Some(prev) if prev == &part_id => {}
            Some(prev) if !prev.is_empty() && !part_id.is_empty() => {
                return Err(invalid("WordPress export ZIP contains multiple blogs"));
            }
            Some(_) => {
                return Err(invalid(
                    "WordPress export ZIP has inconsistent blog identity",
                ));
            }
        }
        if merged.title.is_empty() {
            let trimmed = part.title.trim();
            if !trimmed.is_empty() {
                merged.title = trimmed.to_owned();
            }
        }
        for entry in part.entries {
            merged.push_with_limit(entry, max_entries)?;
        }
        for (parent, items) in part.attachments {
            merged.attachments.entry(parent).or_default().extend(items);
        }
        for (kind, count) in part.omitted {
            merged.omit_many(&kind, count);
        }
    }
    for items in merged.attachments.values_mut() {
        items.sort();
        items.dedup();
    }
    if merged.entries.is_empty() {
        return Err(invalid("no recognized WordPress posts"));
    }
    merged.id = expected_id.unwrap_or_default();
    Ok(merged)
}
