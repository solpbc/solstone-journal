// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a note's Markdown says once it no longer sits beside its files.

use std::ops::Range;

use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};

use super::archive::plain;

/// A link to something in the export, or to Mem itself.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Link {
    /// The file's path below the export's folder. `None` for a `mem://` link.
    pub path: Option<String>,
    pub words: String,
}

/// Drop a first line that only repeats the title.
pub(super) fn without_title<'a>(text: &'a str, title: &str) -> &'a str {
    let text = text.trim_start_matches(['\u{feff}', '\r', '\n']);
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let mut said = String::new();
    let mut letters = first
        .trim()
        .trim_start_matches('#')
        .trim()
        .chars()
        .peekable();
    while let Some(letter) = letters.next() {
        if letter == '\\' && letters.peek().is_some_and(char::is_ascii_punctuation) {
            continue;
        }
        said.push(letter);
    }
    if !title.is_empty() && said == title {
        rest
    } else {
        text
    }
}

/// Where a link in the note at `note` leads, if that is inside the export.
fn target(note: &str, link: &str) -> Option<String> {
    if link.is_empty() || link.starts_with(['#', '?']) || link.starts_with("//") {
        return None;
    }
    if link
        .split('/')
        .next()
        .is_some_and(|start| start.contains(':'))
    {
        return None;
    }
    let link = link.split(['#', '?']).next().unwrap_or(link);
    let link = percent_decode_str(link).decode_utf8().ok()?;
    let mut parts: Vec<&str> = if link.starts_with('/') {
        Vec::new()
    } else {
        note.split('/').collect::<Vec<_>>()
    };
    parts.pop();
    for part in link.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    (!parts.is_empty()).then(|| plain(&parts.join("/")))
}

/// The note's text with each link into the export reduced to its words, and
/// those links. Links to the web stay as they are.
pub(super) fn detach(note: &str, text: &str) -> (String, Vec<Link>) {
    let mut links: Vec<Link> = Vec::new();
    let mut cuts: Vec<(Range<usize>, String)> = Vec::new();
    // Every link and picture open here, with where it leads if that is local.
    let mut open: Vec<(Range<usize>, Option<Option<String>>, String)> = Vec::new();
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        match event {
            Event::Start(
                Tag::Link {
                    link_type,
                    dest_url,
                    ..
                }
                | Tag::Image {
                    link_type,
                    dest_url,
                    ..
                },
            ) => {
                // "[Sam]: Yes." reads as a link's definition, so anything that
                // leans on one is left as the owner wrote it.
                let local = if !matches!(link_type, LinkType::Inline | LinkType::Autolink) {
                    None
                } else if dest_url.starts_with("mem://") {
                    Some(None)
                } else {
                    target(note, &dest_url).map(Some)
                };
                open.push((range, local, String::new()));
            }
            Event::Text(words) | Event::Code(words) => {
                for (_, _, said) in &mut open {
                    said.push_str(&words);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                for (_, _, said) in &mut open {
                    said.push(' ');
                }
            }
            Event::End(TagEnd::Link | TagEnd::Image) => {
                let Some((range, Some(path), mut words)) = open.pop() else {
                    continue;
                };
                if words.trim().is_empty()
                    && let Some(path) = &path
                {
                    words = path.rsplit('/').next().unwrap_or(path).to_owned();
                }
                // A picture inside a link goes with the link around it.
                cuts.retain(|(inner, _)| inner.start < range.start || inner.end > range.end);
                cuts.push((range, words.clone()));
                links.push(Link { path, words });
            }
            _ => {}
        }
    }
    cuts.sort_by_key(|(range, _)| range.start);
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (range, words) in cuts {
        out.push_str(&text[at..range.start]);
        out.push_str(&words);
        at = range.end;
    }
    out.push_str(&text[at..]);
    (out, links)
}
