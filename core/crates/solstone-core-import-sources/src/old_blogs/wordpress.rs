// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Blog, Entry, Node, invalid, markup, nonempty};
use std::io;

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
