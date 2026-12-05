// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Stream one direct child of the blog container at a time. Extension names
//! are resolved by URI, so alternate prefixes keep their original meaning.
use quick_xml::NsReader;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::ResolveResult;
use std::collections::BTreeMap;
use std::io::{self, BufRead};

use super::invalid;

const MAX_DEPTH: usize = 64;
const MAX_NODES: usize = 40_000;
pub(super) const MAX_RECORD_BYTES: usize = 8 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Node {
    pub name: String,
    pub text: String,
    pub attrs: BTreeMap<String, String>,
    pub children: Vec<Node>,
}

impl Node {
    pub fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> {
        self.children.iter().filter(move |n| n.name == name)
    }
    pub fn value(&self, name: &str) -> String {
        self.children
            .iter()
            .find(|n| n.name == name)
            .map(|n| n.text.trim().to_owned())
            .unwrap_or_default()
    }
    pub fn attr(&self, name: &str) -> &str {
        self.attrs.get(name).map(String::as_str).unwrap_or("")
    }
}

fn name(ns: ResolveResult<'_>, local: &[u8]) -> io::Result<String> {
    let prefix = match ns {
        ResolveResult::Unbound => "",
        ResolveResult::Unknown(_) => return Err(invalid("unbound XML prefix")),
        ResolveResult::Bound(uri) => match uri.as_ref() {
            b"http://www.w3.org/2005/Atom" => "atom:",
            b"https://wordpress.org/export/1.0/"
            | b"https://wordpress.org/export/1.1/"
            | b"https://wordpress.org/export/1.2/"
            | b"http://wordpress.org/export/1.0/"
            | b"http://wordpress.org/export/1.1/"
            | b"http://wordpress.org/export/1.2/" => "wp:",
            b"http://wordpress.org/export/1.0/excerpt/"
            | b"http://wordpress.org/export/1.1/excerpt/"
            | b"http://wordpress.org/export/1.2/excerpt/"
            | b"https://wordpress.org/export/1.2/excerpt/" => "excerpt:",
            b"http://purl.org/rss/1.0/modules/content/" => "content:",
            b"http://purl.org/dc/elements/1.1/" => "dc:",
            b"http://purl.org/syndication/thread/1.0" => "thr:",
            b"http://purl.org/atom/app#" | b"http://www.w3.org/2007/app" => "app:",
            b"http://schemas.google.com/blogger/2018" => "blogger:",
            _ => "other:",
        },
    };
    let local = std::str::from_utf8(local).map_err(invalid)?;
    Ok(format!("{prefix}{local}"))
}

fn node<R: BufRead>(reader: &NsReader<R>, tag: &BytesStart<'_>) -> io::Result<Node> {
    let (ns, local) = reader.resolver().resolve_element(tag.name());
    let mut result = Node {
        name: name(ns, local.as_ref())?,
        ..Node::default()
    };
    for attr in tag.attributes() {
        let attr = attr.map_err(invalid)?;
        if result.attrs.len() >= 64 {
            return Err(invalid("too many XML attributes"));
        }
        let key = std::str::from_utf8(attr.key.as_ref())
            .map_err(invalid)?
            .to_owned();
        let value = attr
            .decoded_and_normalized_value(quick_xml::XmlVersion::Explicit1_0, reader.decoder())
            .map_err(invalid)?;
        result.attrs.insert(key, value.into_owned());
    }
    Ok(result)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layout {
    Wxr,
    Blogger,
    Monthly,
    Tumblr,
}

impl Layout {
    fn container_depth(self) -> usize {
        match self {
            Self::Wxr | Self::Tumblr => 2,
            Self::Blogger | Self::Monthly => 1,
        }
    }
}

pub(super) fn root_layout<R: BufRead>(input: R) -> io::Result<Layout> {
    let mut reader = NsReader::from_reader(input);
    let mut buf = Vec::new();
    loop {
        let event = reader.read_event_into(&mut buf).map_err(invalid)?;
        match event {
            Event::Start(tag) | Event::Empty(tag) => {
                if tag.len() > MAX_RECORD_BYTES {
                    return Err(invalid("invalid or oversized blog XML"));
                }
                let root = node(&reader, &tag)?;
                return match root.name.as_str() {
                    "rss" => Ok(Layout::Wxr),
                    "atom:feed" => Ok(Layout::Blogger),
                    "livejournal" => Ok(Layout::Monthly),
                    "tumblr" => Ok(Layout::Tumblr),
                    _ => Err(invalid("unrecognized blog XML root")),
                };
            }
            Event::Text(value) => {
                let txt = value.xml10_content().map_err(invalid)?;
                if !txt.trim().is_empty() {
                    return Err(invalid("unexpected text outside XML root"));
                }
            }
            Event::DocType(_) => return Err(invalid("blog XML cannot contain a document type")),
            Event::Decl(d) => {
                if let Some(encoding) = d.encoding() {
                    let enc = encoding.map_err(invalid)?;
                    if !enc.eq_ignore_ascii_case(b"utf-8") && !enc.eq_ignore_ascii_case(b"us-ascii")
                    {
                        return Err(invalid("unsupported blog XML encoding"));
                    }
                }
            }
            Event::Eof => return Err(invalid("incomplete blog XML")),
            Event::Comment(_) | Event::PI(_) => {}
            _ => return Err(invalid("unexpected content outside XML root")),
        }
        buf.clear();
    }
}

pub(super) fn stream<R: BufRead>(
    input: R,
    mut accept: impl FnMut(Layout, Node) -> io::Result<()>,
) -> io::Result<Layout> {
    let mut reader = NsReader::from_reader(input);
    reader.config_mut().expand_empty_elements = true;
    let mut buf = Vec::new();
    let mut stack: Vec<Node> = Vec::new();
    let mut layout = None;
    let mut complete = false;
    let mut xhtml: Option<(usize, String)> = None;
    let mut nodes = 0;
    let mut record_start = 0;
    loop {
        let before = reader.buffer_position();
        let event = reader.read_event_into(&mut buf).map_err(invalid)?;
        let depth = stack.len();
        if let Some(active) = layout
            && depth > Layout::container_depth(active)
            && reader.buffer_position().saturating_sub(record_start) > MAX_RECORD_BYTES as u64
        {
            return Err(invalid("blog XML entry exceeds the size limit"));
        }
        match event {
            Event::Start(tag) => {
                if complete || depth >= MAX_DEPTH || tag.len() > MAX_RECORD_BYTES {
                    return Err(invalid("invalid or oversized blog XML"));
                }
                let child = node(&reader, &tag)?;
                if child.name == "atom:content" && child.attr("type") == "xhtml" && xhtml.is_none()
                {
                    xhtml = Some((depth, String::new()));
                } else if let Some((_, html)) = &mut xhtml {
                    let local = tag.local_name();
                    let name = std::str::from_utf8(local.as_ref()).map_err(invalid)?;
                    html.push('<');
                    html.push_str(name);
                    for (attr, value) in &child.attrs {
                        if matches!(attr.as_str(), "href" | "src" | "alt" | "title") {
                            html.push(' ');
                            html.push_str(attr);
                            html.push_str("=\"");
                            html.push_str(&quick_xml::escape::escape(value.as_str()));
                            html.push('"');
                        }
                    }
                    html.push('>');
                }
                if depth == 0 {
                    layout = Some(match child.name.as_str() {
                        "rss" => Layout::Wxr,
                        "atom:feed" => Layout::Blogger,
                        "livejournal" => Layout::Monthly,
                        "tumblr" => Layout::Tumblr,
                        _ => return Err(invalid("unrecognized blog XML root")),
                    });
                }
                let active = layout.expect("root established");
                if depth == 1 && active == Layout::Wxr && child.name != "channel" {
                    return Err(invalid("invalid WXR channel"));
                }
                if depth == active.container_depth() {
                    nodes = 0;
                    record_start = before;
                }
                nodes += 1;
                if nodes > MAX_NODES {
                    return Err(invalid("blog XML entry has too many nodes"));
                }
                stack.push(child);
            }
            Event::End(tag) => {
                let mut finished = stack.pop().ok_or_else(|| invalid("invalid XML close"))?;
                if let Some((start, html)) = &mut xhtml {
                    if stack.len() == *start {
                        finished.text = std::mem::take(html);
                        xhtml = None;
                    } else {
                        let local = tag.local_name();
                        html.push_str("</");
                        html.push_str(std::str::from_utf8(local.as_ref()).map_err(invalid)?);
                        html.push('>');
                    }
                }
                let active = layout.ok_or_else(|| invalid("missing blog root"))?;
                if stack.len() == active.container_depth() {
                    // Tumblr also has a blog metadata sibling of posts.
                    if active != Layout::Tumblr || stack.last().is_some_and(|n| n.name == "posts") {
                        accept(active, finished)?;
                    }
                } else if stack.len() > active.container_depth() {
                    stack
                        .last_mut()
                        .expect("parent exists")
                        .children
                        .push(finished);
                }
                if stack.is_empty() {
                    complete = true;
                }
            }
            Event::Text(value) => {
                let txt = value.xml10_content().map_err(invalid)?;
                if let Some((_, html)) = &mut xhtml {
                    html.push_str(&quick_xml::escape::escape(txt.as_ref()));
                }
                if let Some(entry) = stack.last_mut() {
                    if entry.text.len() + txt.len() > MAX_RECORD_BYTES {
                        return Err(invalid("oversized blog XML field"));
                    }
                    entry.text.push_str(&txt);
                } else if !txt.trim().is_empty() {
                    return Err(invalid("unexpected text outside XML root"));
                }
            }
            Event::CData(value) => {
                let txt = value.xml10_content().map_err(invalid)?;
                if let Some((_, html)) = &mut xhtml {
                    html.push_str(&quick_xml::escape::escape(txt.as_ref()));
                }
                let entry = stack
                    .last_mut()
                    .ok_or_else(|| invalid("CDATA outside XML root"))?;
                if entry.text.len() + txt.len() > MAX_RECORD_BYTES {
                    return Err(invalid("oversized blog XML field"));
                }
                entry.text.push_str(&txt);
            }
            Event::GeneralRef(r) => {
                if let Some((_, html)) = &mut xhtml {
                    html.push('&');
                    html.push_str(&r.decode().map_err(invalid)?);
                    html.push(';');
                }
                let entry = stack
                    .last_mut()
                    .ok_or_else(|| invalid("reference outside XML root"))?;
                if let Some(ch) = r.resolve_char_ref().map_err(invalid)? {
                    entry.text.push(ch)
                } else {
                    let entity = r.decode().map_err(invalid)?;
                    entry.text.push_str(
                        quick_xml::escape::resolve_predefined_entity(&entity)
                            .ok_or_else(|| invalid("unknown XML entity"))?,
                    );
                }
            }
            Event::DocType(_) => return Err(invalid("blog XML cannot contain a document type")),
            Event::Decl(d) => {
                if let Some(encoding) = d.encoding() {
                    let enc = encoding.map_err(invalid)?;
                    if !enc.eq_ignore_ascii_case(b"utf-8") && !enc.eq_ignore_ascii_case(b"us-ascii")
                    {
                        return Err(invalid("unsupported blog XML encoding"));
                    }
                }
            }
            Event::Eof => {
                return layout
                    .filter(|_| complete && stack.is_empty())
                    .ok_or_else(|| invalid("incomplete blog XML"));
            }
            _ => {}
        }
        buf.clear();
    }
}
