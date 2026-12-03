// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Blog, Entry, Node, markup, nonempty};
use std::io;

pub(super) fn read(blog: &mut Blog, node: Node) -> io::Result<()> {
    match node.name.as_str() {
        "atom:id" => blog.id = node.text,
        "atom:title" => blog.title = node.text,
        "atom:entry" => {
            let legacy = node
                .all("atom:category")
                .find_map(|c| {
                    if c.attr("scheme") != "http://schemas.google.com/g/2005#kind" {
                        return None;
                    }
                    c.attr("term")
                        .strip_prefix("http://schemas.google.com/blogger/2008/kind#")
                })
                .unwrap_or("");
            let kind = nonempty(node.value("blogger:type"), legacy.to_owned()).to_ascii_lowercase();
            if kind.is_empty() {
                return Ok(());
            }
            blog.recognized = true;
            if !matches!(kind.as_str(), "post" | "page" | "comment") {
                blog.omit(&kind);
                return Ok(());
            }
            let status = nonempty(
                node.value("blogger:status"),
                if node
                    .all("app:control")
                    .any(|c| c.value("app:draft") == "yes")
                {
                    "draft".into()
                } else {
                    String::new()
                },
            );
            let created = node.value("blogger:created");
            let published = node.value("atom:published");
            let date = if status.eq_ignore_ascii_case("draft") {
                nonempty(created.clone(), published.clone())
            } else {
                nonempty(published.clone(), created.clone())
            };
            let post = nonempty(
                node.value("blogger:parent"),
                node.all("thr:in-reply-to")
                    .next()
                    .map(|n| n.attr("ref").to_owned())
                    .unwrap_or_default(),
            );
            let (media, body) = match node.all("atom:content").next() {
                Some(n) if matches!(n.attr("type"), "html" | "xhtml") => {
                    markup::media_and_text(&n.text)?
                }
                Some(n) => (vec![], n.text.clone()),
                None => (vec![], String::new()),
            };
            let mut entry = Entry {
                id: node.value("atom:id"),
                kind,
                post,
                parent: node.value("blogger:inReplyTo"),
                created,
                date,
                modified: node.value("atom:updated"),
                title: node.value("atom:title"),
                body,
                media,
                author: node
                    .all("atom:author")
                    .map(|a| a.value("atom:name"))
                    .collect::<Vec<_>>()
                    .join(", "),
                link: node
                    .all("atom:link")
                    .find(|n| n.attr("rel") == "alternate")
                    .map(|n| n.attr("href").to_owned())
                    .unwrap_or_default(),
                tags: node
                    .all("atom:category")
                    .filter(|c| c.attr("scheme") != "http://schemas.google.com/g/2005#kind")
                    .map(|c| c.attr("term").to_owned())
                    .collect(),
                status,
                ..Entry::default()
            };
            if let Some(link) = node.all("atom:link").find(|n| n.attr("rel") == "related") {
                entry
                    .fields
                    .insert("related".into(), link.attr("href").to_owned());
            }
            if entry.link.is_empty() {
                entry.link = node.value("atom:link");
            }
            if let Some(location) = node.all("blogger:location").next() {
                for c in &location.children {
                    if !c.text.is_empty() {
                        entry.fields.insert(c.name.clone(), c.text.clone());
                    }
                }
            }
            if !published.is_empty() {
                entry.fields.insert("published".into(), published);
            }
            for key in ["location", "trashed", "filename"] {
                let value = node.value(&format!("blogger:{key}"));
                if !value.is_empty() {
                    entry.fields.insert(key.to_owned(), value);
                }
            }
            blog.push(entry)?;
        }
        _ => {}
    }
    Ok(())
}

/// Some backups use a post-shaped parent reference for replies to pages.
pub(super) fn resolve_pages(blog: &mut Blog) {
    use std::collections::BTreeSet;
    let posts: BTreeSet<_> = blog
        .entries
        .iter()
        .filter(|e| e.kind != "comment")
        .map(|e| e.id.clone())
        .collect();
    for entry in blog
        .entries
        .iter_mut()
        .filter(|e| e.kind == "comment" && !posts.contains(&e.post))
    {
        let Some((base, id)) = entry.post.rsplit_once(".post-") else {
            continue;
        };
        if !base.starts_with("tag:blogger.com,1999:blog-")
            || id.is_empty()
            || !id.bytes().all(|v| v.is_ascii_digit())
        {
            continue;
        }
        let page = format!("{base}.page-{id}");
        if posts.contains(&page) {
            entry.fields.insert(
                "source_parent".into(),
                std::mem::replace(&mut entry.post, page),
            );
        }
    }
}
