// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Entry-derived titles for photos and other attachments imported from journals
//! whose media assets are named by generated IDs (Apple Journal UUIDs, Day One
//! MD5 hashes).
//!
//! Stored headings and inline link labels are rendered in canonical `ENGLISH`
//! matching the other `journal.window.stored.image.*` transcript lines on disk.

use solstone_core_window_catalog::{ENGLISH, Value as CatalogValue};

/// Maximum Unicode scalar values retained when deriving a photo title from
/// an untitled entry's opening prose line.
pub const MAX_PROSE_TITLE_CHARS: usize = 72;

const MIN_WORD_BREAK_CHARS: usize = 40;

const APPLE_JOURNAL_SOURCE_KEY: &str = "journal.window.import.source.apple.journal.name";
const DAY_ONE_SOURCE_KEY: &str = "journal.window.import.source.day.one.name";
const UNTITLED_ENTRY_KEY: &str = "journal.window.stored.image.entry.untitled";
const NUMBERED_ENTRY_KEY: &str = "journal.window.stored.image.entry.numbered";

#[must_use]
pub const fn apple_journal_source_key() -> &'static str {
    APPLE_JOURNAL_SOURCE_KEY
}

#[must_use]
pub const fn day_one_source_key() -> &'static str {
    DAY_ONE_SOURCE_KEY
}

/// Collapse all runs of Unicode whitespace (including newlines and tabs) into
/// single ASCII spaces and trim both ends.
#[must_use]
pub fn sanitize_single_line(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Sanitize an explicit entry title without altering owner casing or word content.
#[must_use]
pub fn clean_explicit_title(raw: &str) -> Option<String> {
    let cleaned = sanitize_single_line(raw);
    (!cleaned.is_empty()).then_some(cleaned)
}

/// Format an `YYYYMMDD` day key as `YYYY-MM-DD`, passing through values that
/// are already hyphenated or non-8-digit.
#[must_use]
pub fn format_iso_day(day: &str) -> String {
    if day.len() == 8 && day.bytes().all(|b| b.is_ascii_digit()) {
        format!("{}-{}-{}", &day[0..4], &day[4..6], &day[6..8])
    } else {
        day.to_owned()
    }
}

/// Fallback photo title when an entry has neither an explicit title nor prose text.
#[must_use]
pub fn untitled_photo_title(source_key: &str, iso_date: &str) -> String {
    let source = solstone_core_window_catalog::text(ENGLISH, source_key);
    solstone_core_window_catalog::render(
        ENGLISH,
        UNTITLED_ENTRY_KEY,
        &[
            ("source", CatalogValue::String(&source)),
            ("date", CatalogValue::String(iso_date)),
        ],
    )
}

/// Disambiguate multiple photos from the same entry that share a base title.
#[must_use]
pub fn numbered_photo_title(base: &str, index: usize) -> String {
    numbered_attachment_title(AttachmentKind::Photo, base, index)
}

/// The kinds of attachment a journal entry can carry, each numbered in its own words.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttachmentKind {
    Photo,
    Pdf,
    Recording,
    Video,
}

impl AttachmentKind {
    /// The importer's media kind (`image`, `pdf`, `audio`, `video`); any other kind has none.
    #[must_use]
    pub fn from_media_kind(kind: &str) -> Option<Self> {
        match kind {
            "image" => Some(Self::Photo),
            "pdf" => Some(Self::Pdf),
            "audio" => Some(Self::Recording),
            "video" => Some(Self::Video),
            _ => None,
        }
    }

    const fn numbered_key(self) -> &'static str {
        match self {
            Self::Photo => NUMBERED_ENTRY_KEY,
            Self::Pdf => "journal.window.stored.attachment.entry.numbered.pdf",
            Self::Recording => "journal.window.stored.attachment.entry.numbered.audio",
            Self::Video => "journal.window.stored.attachment.entry.numbered.video",
        }
    }
}

/// Disambiguate attachments from the same entry that share a base title.
#[must_use]
pub fn numbered_attachment_title(kind: AttachmentKind, base: &str, index: usize) -> String {
    let idx = index.to_string();
    solstone_core_window_catalog::render(
        ENGLISH,
        kind.numbered_key(),
        &[
            ("title", CatalogValue::String(base)),
            ("index", CatalogValue::String(&idx)),
        ],
    )
}

/// Extract a concise single-line title from the first qualifying prose line of
/// markdown/plain entry text. Skips Day One moment embeds, empty lines, and
/// punctuation-only dividers.
#[must_use]
pub fn extract_prose_title(text: &str, unescape_markdown_punct: bool) -> Option<String> {
    for raw_line in text.lines() {
        let mut line = strip_day_one_moment_embeds(raw_line);
        line = unwrap_markdown_links_and_images(&line);
        if unescape_markdown_punct {
            line = unescape_ascii_markdown_punct(&line);
        }
        line = strip_leading_block_markers(&line);
        line = strip_inline_emphasis(&line);
        let cleaned = sanitize_single_line(&line);
        if cleaned.is_empty() || !cleaned.chars().any(char::is_alphanumeric) {
            continue;
        }
        return Some(truncate_title(&cleaned, MAX_PROSE_TITLE_CHARS));
    }
    None
}

/// Strip `![...](dayone-moment:...)` embeds, covering both `dayone-moment://...`
/// and single-slash forms like `dayone-moment:/audio/...`.
fn strip_day_one_moment_embeds(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(bang) = rest.find("![") {
        let after_bang = &rest[bang + 2..];
        let Some(close_bracket) = after_bang.find("](") else {
            out.push_str(&rest[..bang + 2]);
            rest = after_bang;
            continue;
        };
        let target_start = &after_bang[close_bracket + 2..];
        let Some(close_paren) = target_start.find(')') else {
            out.push_str(&rest[..bang + 2]);
            rest = after_bang;
            continue;
        };
        let target = target_start[..close_paren].trim();
        if target.starts_with("dayone-moment:") {
            out.push_str(&rest[..bang]);
            out.push(' ');
            rest = &target_start[close_paren + 1..];
        } else {
            let end = bang + 2 + close_bracket + 2 + close_paren + 1;
            out.push_str(&rest[..end]);
            rest = &rest[end..];
        }
    }
    out.push_str(rest);
    out
}

/// Unwrap markdown `[label](url)` links to `label` and `![alt](url)` images to `alt`.
fn unwrap_markdown_links_and_images(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let is_image = bytes[i] == b'!' && i + 1 < bytes.len() && bytes[i + 1] == b'[';
        let bracket_start = if is_image { i + 1 } else { i };
        if bytes[bracket_start] == b'[' {
            let after_open = &input[bracket_start + 1..];
            if let Some(close_bracket) = after_open.find("](") {
                let label = &after_open[..close_bracket];
                if !label.contains('[') {
                    let after_mid = &after_open[close_bracket + 2..];
                    if let Some(close_paren) = after_mid.find(')') {
                        out.push_str(label);
                        i = bracket_start + 1 + close_bracket + 2 + close_paren + 1;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// Unescape backslash-escaped ASCII punctuation produced by Day One markdown
/// exports (e.g. `1\.`, `\-`, `\!`, `\(`, `\)`).
fn unescape_ascii_markdown_punct(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\'
            && let Some(&next) = chars.peek()
            && next.is_ascii_punctuation()
        {
            out.push(next);
            chars.next();
            continue;
        }
        out.push(ch);
    }
    out
}

/// Strip leading markdown heading `#`, blockquote `>`, unordered bullets, and
/// ordered list prefixes (`1. `, `2) `).
fn strip_leading_block_markers(input: &str) -> String {
    let mut s = input.trim_start();
    loop {
        let before = s;
        if let Some(rest) = s.strip_prefix('#') {
            s = rest.trim_start_matches('#').trim_start();
        } else if let Some(rest) = s.strip_prefix('>') {
            s = rest.trim_start();
        } else if let Some(rest) = s
            .strip_prefix("- ")
            .or_else(|| s.strip_prefix("* "))
            .or_else(|| s.strip_prefix("+ "))
        {
            s = rest.trim_start();
        } else if let Some(rest) = strip_ordered_list_prefix(s) {
            s = rest.trim_start();
        }
        if s == before {
            break;
        }
    }
    s.to_owned()
}

fn strip_ordered_list_prefix(s: &str) -> Option<&str> {
    let digits_len = s.bytes().take_while(u8::is_ascii_digit).count();
    if digits_len == 0 || digits_len > 4 {
        return None;
    }
    let after_digits = &s[digits_len..];
    after_digits
        .strip_prefix(". ")
        .or_else(|| after_digits.strip_prefix(") "))
}

/// Remove inline markdown emphasis markers (`**`, `__`, `` ` ``, and flanking
/// single `*` or `_`) while preserving internal underscores in words.
fn strip_inline_emphasis(input: &str) -> String {
    let no_double = input.replace("**", "").replace("__", "").replace('`', "");
    let chars: Vec<char> = no_double.chars().collect();
    let mut out = String::with_capacity(no_double.len());
    for (idx, &ch) in chars.iter().enumerate() {
        if ch == '*' || ch == '_' {
            let prev = idx.checked_sub(1).map(|p| chars[p]);
            let next = chars.get(idx + 1).copied();
            let prev_alnum = prev.is_some_and(char::is_alphanumeric);
            let next_alnum = next.is_some_and(char::is_alphanumeric);
            // Keep internal underscores (e.g. `snake_case`); strip flanking emphasis.
            if ch == '_' && prev_alnum && next_alnum {
                out.push(ch);
                continue;
            }
            if prev_alnum != next_alnum || (!prev_alnum && !next_alnum) {
                continue;
            }
        }
        out.push(ch);
    }
    out
}

fn truncate_title(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let budget = max_chars.saturating_sub(1);
    let prefix: String = text.chars().take(budget).collect();
    let cut = if let Some(space_byte) = prefix.rfind(' ') {
        let candidate = &prefix[..space_byte];
        if candidate.chars().count() >= MIN_WORD_BREAK_CHARS {
            candidate
        } else {
            prefix.as_str()
        }
    } else {
        prefix.as_str()
    };
    let trimmed = cut.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':'));
    format!("{trimmed}…")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prose_title_skips_day_one_embeds_and_dividers_and_strips_emphasis() {
        assert_eq!(
            extract_prose_title(
                "![](dayone-moment:/audio/A1)\n---\n**Sunday hike** by the river\nSecond line",
                true
            ),
            Some("Sunday hike by the river".to_owned())
        );
        assert_eq!(extract_prose_title("![](dayone-moment://p1)", true), None);
        assert_eq!(
            extract_prose_title("1\\. Coffee \\- downtown\n![](dayone-moment://p1)", true),
            Some("Coffee - downtown".to_owned())
        );
        assert_eq!(
            extract_prose_title("one ![](dayone-moment://p1)", true),
            Some("one".to_owned())
        );
        assert_eq!(
            extract_prose_title(
                "See [trail map](https://example.com) for `snake_case`",
                false
            ),
            Some("See trail map for snake_case".to_owned())
        );
    }

    #[test]
    fn prose_title_truncates_on_word_boundary_with_ellipsis() {
        let long = "Walked down to the river before breakfast and saw the early fog lifting over the cottonwoods";
        let title = extract_prose_title(long, false).unwrap();
        assert!(title.ends_with('…'), "{title}");
        assert!(title.chars().count() <= MAX_PROSE_TITLE_CHARS, "{title}");
        assert!(title.starts_with("Walked down to the river"), "{title}");
        assert!(!title.contains("cottonwoods"), "{title}");
    }

    #[test]
    fn catalog_untitled_and_numbered_titles_render_expected_english() {
        assert_eq!(
            untitled_photo_title(apple_journal_source_key(), "2026-11-18"),
            "Apple Journal · 2026-11-18"
        );
        assert_eq!(
            untitled_photo_title(day_one_source_key(), "2025-01-01"),
            "Day One · 2025-01-01"
        );
        assert_eq!(
            numbered_photo_title("Morning Walk", 2),
            "Morning Walk (photo 2)"
        );
    }
}
