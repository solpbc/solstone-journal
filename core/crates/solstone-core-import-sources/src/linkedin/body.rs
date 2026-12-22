// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What a message says, without the markup some of them are written in.

/// Tags LinkedIn's own editor and mail written in it are known to use. Anything
/// else in angle brackets is something the sender typed.
pub(super) const TAGS: &[&str] = &[
    "a",
    "b",
    "blockquote",
    "body",
    "br",
    "center",
    "code",
    "div",
    "em",
    "font",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "hr",
    "html",
    "i",
    "img",
    "li",
    "ol",
    "p",
    "pre",
    "small",
    "span",
    "strong",
    "table",
    "tbody",
    "td",
    "th",
    "tr",
    "u",
    "ul",
];
/// These stand alone; any other has to be closed to be markup.
const ALONE: &[&str] = &["br", "hr", "img"];
/// Wide enough that no line is broken by it.
const WIDTH: usize = 1_000_000;

/// The tag that starts at `rest`, which begins with `<`.
fn tag(rest: &str) -> Option<String> {
    let inner = rest[1..].strip_prefix('/').unwrap_or(&rest[1..]);
    let name: String = inner
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    let after = &inner[name.len()..];
    let name = name.to_ascii_lowercase();
    if !TAGS.contains(&name.as_str()) {
        return None;
    }
    let attribute = |text: &str| {
        let text = text.trim_start();
        let end = text
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':')))
            .unwrap_or(text.len());
        end > 0 && text[end..].trim_start().starts_with('=')
    };
    let ends = after.trim_start().starts_with("/>") || after.starts_with('>');
    (ends || (after.starts_with(char::is_whitespace) && attribute(after) && after.contains('>')))
        .then_some(name)
}

fn tags(text: &str) -> impl Iterator<Item = (usize, Option<String>)> + '_ {
    text.match_indices('<')
        .map(|(at, _)| (at, tag(&text[at..])))
}

fn is_markup(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    tags(text).any(|(_, name)| {
        name.is_some_and(|name| {
            ALONE.contains(&name.as_str()) || lower.contains(&format!("</{name}>"))
        })
    })
}

/// Plain text, whatever it was written in. What cannot be read as markup is
/// kept as it came: a message is never lost to this.
pub(super) fn plain(text: &str) -> String {
    if !is_markup(text) {
        return text.to_owned();
    }
    let mut safe = String::with_capacity(text.len());
    let mut from = 0;
    for (at, name) in tags(text) {
        safe.push_str(&text[from..at]);
        from = at + 1;
        match name.as_deref() {
            None => safe.push_str("&lt;"),
            // The reader drops whatever a numbered list holds outside its items.
            Some("ol") => {
                let end = text[from..].starts_with('/');
                safe.push_str(if end { "</ul" } else { "<ul" });
                from += usize::from(end) + "ol".len();
            }
            Some(_) => safe.push('<'),
        }
    }
    safe.push_str(&text[from..]);
    let read = html2text::config::with_decorator(html2text::render::TrivialDecorator::new())
        .raw_mode(true)
        .allow_width_overflow()
        .string_from_read(safe.as_bytes(), WIDTH);
    match read {
        Ok(plain) if !plain.trim().is_empty() => plain
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_owned(),
        _ => text.to_owned(),
    }
}
