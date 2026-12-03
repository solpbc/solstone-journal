// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{html, invalid};
use html2text::{Element, Handle};
use std::io;
use std::rc::Rc;

pub(super) fn attr(node: &Handle, key: &str) -> String {
    if let Element { attrs, .. } = &node.data {
        return attrs
            .borrow()
            .iter()
            .find(|a| &*a.name.local == key)
            .map(|a| a.value.to_string())
            .unwrap_or_default();
    }
    String::new()
}

pub(super) fn elements(root: &Handle) -> io::Result<Vec<Handle>> {
    let mut queue = vec![(root.clone(), 0usize)];
    let mut all = Vec::new();
    while let Some((n, depth)) = queue.pop() {
        if depth > 128 || all.len() + queue.len() > 100_000 {
            return Err(invalid("blog HTML exceeds structure limits"));
        }
        if let Some(tag) = n.element_name() {
            if matches!(tag.as_str(), "script" | "style" | "noscript" | "template") {
                continue;
            }
            all.push(n.clone());
        }
        queue.extend(
            n.children
                .borrow()
                .iter()
                .rev()
                .map(|c| (c.clone(), depth + 1)),
        );
    }
    Ok(all)
}

pub(super) fn serialize(n: &Handle) -> io::Result<String> {
    let mut bytes = Vec::new();
    n.serialize(&mut bytes)?;
    String::from_utf8(bytes).map_err(invalid)
}

pub(super) fn remove(n: &Handle) {
    if let Some(parent) = n.get_parent() {
        parent.children.borrow_mut().retain(|c| !Rc::ptr_eq(c, n));
    }
}

pub(super) fn media_and_text(raw: &str) -> io::Result<(Vec<String>, String)> {
    if !raw.contains('<') {
        return Ok((vec![], raw.to_owned()));
    }
    // The journal extractor bounds depth before handing HTML to the DOM parser.
    let rendered = html(raw)?;
    let dom = html2text::config::plain()
        .parse_html(raw.as_bytes())
        .map_err(invalid)?;
    let mut media = Vec::new();
    let mut scrubbed = false;
    for n in elements(&dom.document)? {
        if n.element_name().as_deref() == Some("a")
            && let Element { attrs, .. } = &n.data
        {
            let mut attrs = attrs.borrow_mut();
            let before = attrs.len();
            attrs.retain(|a| {
                if &*a.name.local != "href" {
                    return true;
                }
                let href = a.value.trim().to_ascii_lowercase();
                !href.chars().any(char::is_control)
                    && ["http://", "https://", "mailto:"]
                        .iter()
                        .any(|s| href.starts_with(s))
            });
            scrubbed |= before != attrs.len();
        }
        if matches!(
            n.element_name().as_deref(),
            Some("img" | "audio" | "video" | "source")
        ) {
            let src = attr(&n, "src");
            if !src.is_empty() && !src.starts_with("data:") && !media.contains(&src) {
                media.push(src);
            }
            if media.len() > 1024 {
                return Err(invalid("too many media references on one post"));
            }
        }
    }
    Ok((
        media,
        if scrubbed {
            html(&serialize(&dom.document)?)?
        } else {
            rendered
        },
    ))
}
