// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The text of a file, for finding it later.

use chardetng::{EncodingDetector, Iso2022JpDetection, Utf8Detection};
use encoding_rs::Encoding;
use solstone_core_doc_extract::{ExtractLimits, ExtractOutcome, extract_bytes};

use crate::insides::Why;
use crate::{kind, secret};

/// How many characters of a file's text are kept.
pub(crate) const LONGEST: usize = 512_000;

/// Files that are nothing but text.
const PLAIN: &[&str] = &[
    "txt",
    "text",
    "md",
    "markdown",
    "rst",
    "org",
    "adoc",
    "tex",
    "bib",
    "log",
    "json",
    "jsonl",
    "ndjson",
    "xml",
    "yaml",
    "yml",
    "toml",
    "ini",
    "cfg",
    "conf",
    "properties",
    "plist",
    "ics",
    "vcf",
    "srt",
    "vtt",
    "lrc",
    "gpx",
    "kml",
    "opml",
    "sql",
    "sh",
    "bat",
    "cmd",
    "ps1",
    "py",
    "ipynb",
    "js",
    "mjs",
    "ts",
    "jsx",
    "tsx",
    "vue",
    "java",
    "kt",
    "c",
    "h",
    "cc",
    "cpp",
    "hpp",
    "cs",
    "go",
    "rs",
    "rb",
    "php",
    "pl",
    "lua",
    "r",
    "swift",
    "m",
    "mm",
    "scala",
    "css",
    "scss",
    "less",
    "svg",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Text {
    pub(crate) text: String,
    /// There was more of it.
    pub(crate) cut: bool,
}

/// Whether a file with this name is read for its text.
pub(crate) fn is_read(path: &str) -> bool {
    let extension = kind::extension(kind::name(path)).unwrap_or_default();
    // Macs add these beside the real files, under the same names.
    !kind::name(path).starts_with("._")
        && (PLAIN.contains(&extension.as_str())
            || solstone_core_doc_extract::is_supported_extension(&extension))
}

/// Its text, which can be none at all, or why it's not here.
pub(crate) fn read(path: &str, bytes: &[u8]) -> Result<Text, Why> {
    let name = kind::name(path);
    let extension = kind::extension(name).unwrap_or_default();
    let (text, cut) = if PLAIN.contains(&extension.as_str()) {
        let text = plain(bytes).ok_or(Why::NotText)?;
        (text, false)
    } else {
        let limits = ExtractLimits {
            max_output_chars: LONGEST,
            ..ExtractLimits::desktop()
        };
        match extract_bytes(bytes, Some(name), &limits) {
            Ok(ExtractOutcome::Extracted(document)) => {
                let title = document.title.filter(|title| {
                    // Most have it in their text already.
                    !document.plain_text.contains(title.as_str())
                });
                let text = match title {
                    Some(title) => format!("{title}\n{}", document.plain_text),
                    None => document.plain_text,
                };
                (text, document.truncated)
            }
            Ok(ExtractOutcome::Empty { .. }) => (String::new(), false),
            Ok(ExtractOutcome::Encrypted) => return Err(Why::Locked),
            // What the error says can have a piece of the file in it.
            Ok(ExtractOutcome::Unsupported) | Err(_) => return Err(Why::Damaged),
        }
    };
    kept(&text, cut)
}

/// What's kept of a text, unless there are secrets in it.
pub(crate) fn kept(text: &str, cut: bool) -> Result<Text, Why> {
    // Before anything is cut, so what's beyond the end counts too.
    if secret::by_contents(text) {
        return Err(Why::HeldBack);
    }
    let is_kept = |c: &char| !c.is_control() || matches!(c, '\n' | '\t');
    let mut kept = text.chars().filter(is_kept);
    let text: String = kept.by_ref().take(LONGEST).collect();
    let cut = cut || kept.next().is_some();
    let text = if text.trim().is_empty() {
        String::new()
    } else {
        text
    };
    Ok(Text { text, cut })
}

/// None when it isn't text, whatever its name says.
fn plain(bytes: &[u8]) -> Option<String> {
    if let Some((encoding, mark)) = Encoding::for_bom(bytes) {
        return as_text(encoding, &bytes[mark..]);
    }
    let guess = || {
        let mut guess = EncodingDetector::new(Iso2022JpDetection::Allow);
        guess.feed(bytes, true);
        guess.guess(None, Utf8Detection::Deny)
    };
    match std::str::from_utf8(bytes) {
        // Old Japanese mail is all ASCII, and says with this what it means.
        Ok(_) if bytes.contains(&0x1b) && guess() == encoding_rs::ISO_2022_JP => {
            as_text(encoding_rs::ISO_2022_JP, bytes)
        }
        Ok(text) => is_text(text).then(|| text.to_owned()),
        // From before everyone wrote UTF-8.
        Err(_) => as_text(guess(), bytes),
    }
}

fn as_text(encoding: &'static Encoding, bytes: &[u8]) -> Option<String> {
    let (text, _) = encoding.decode_without_bom_handling(bytes);
    is_text(&text).then(|| text.into_owned())
}

/// Text has next to nothing in it that can't be shown.
fn is_text(text: &str) -> bool {
    let (mut all, mut odd) = (0_usize, 0_usize);
    for c in text.chars() {
        all += 1;
        odd += match c {
            '\0' => return false,
            '\t' | '\n' | '\r' | '\u{c}' | '\u{1b}' => 0,
            c => usize::from(c.is_control() || c == char::REPLACEMENT_CHARACTER),
        };
    }
    odd * 100 <= all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(path: &str, bytes: &[u8]) -> Option<String> {
        read(path, bytes).ok().map(|text| text.text)
    }

    #[test]
    fn plain_text_in_whatever_it_was_written() {
        let wide = |bytes: fn(u16) -> [u8; 2]| -> Vec<u8> {
            "\u{feff}Müller 山\r\n"
                .encode_utf16()
                .flat_map(bytes)
                .collect()
        };
        let read = Some("Müller 山\n".to_owned());
        assert_eq!(text("a.txt", "Müller 山\r\n".as_bytes()), read);
        assert_eq!(text("a.txt", "\u{feff}Müller 山\n".as_bytes()), read);
        assert_eq!(text("a.txt", &wide(u16::to_le_bytes)), read);
        assert_eq!(text("a.txt", &wide(u16::to_be_bytes)), read);
        assert_eq!(text("a.TXT", b"M\xfcller").as_deref(), Some("Müller"));
        for empty in [b"  \n".as_slice(), b""] {
            assert_eq!(text("a.txt", empty).as_deref(), Some(""));
        }
    }

    #[test]
    fn what_was_written_before_utf_8() {
        for (encoding, whole) in [
            (
                "windows-1251",
                "Мы поехали на пароме и вернулись домой поздно вечером.",
            ),
            (
                "koi8-r",
                "Мы поехали на пароме и вернулись домой поздно вечером.",
            ),
            (
                "shift_jis",
                "フェリーに乗って島へ行きました。とても楽しかったです。",
            ),
            (
                "euc-jp",
                "フェリーに乗って島へ行きました。とても楽しかったです。",
            ),
            (
                "iso-2022-jp",
                "フェリーに乗って島へ行きました。とても楽しかったです。",
            ),
            ("gbk", "我们坐渡轮去了岛上，晚上才回家。"),
            ("big5", "我們坐渡輪去了島上，晚上才回家。"),
            (
                "euc-kr",
                "우리는 배를 타고 섬에 갔다가 저녁에 집에 돌아왔습니다.",
            ),
            (
                "windows-1253",
                "Πήγαμε στο νησί με το πλοίο και γυρίσαμε αργά.",
            ),
            (
                "windows-1252",
                "Wir sind mit der Fähre gefahren und spät zurückgekommen.",
            ),
        ] {
            let bytes = Encoding::for_label(encoding.as_bytes())
                .unwrap()
                .encode(whole)
                .0;
            assert_eq!(text("a.txt", &bytes).as_deref(), Some(whole), "{encoding}");
        }
    }

    #[test]
    fn whatever_its_name_says() {
        let noise = |n: u32| n.wrapping_mul(2_654_435_761).to_le_bytes()[3];
        let noise: Vec<u8> = (0..4000).map(noise).collect();
        let no_zeros: Vec<u8> = noise.iter().copied().filter(|byte| *byte != 0).collect();
        for bytes in [&b"\x7fELF\0\0\x01"[..], &noise, &no_zeros] {
            assert_eq!(read("a.txt", bytes), Err(Why::NotText));
        }
        // One odd character in a long text is still a text.
        let odd = format!("{}\u{1}", "We took the ferry. ".repeat(20));
        assert!(text("a.txt", odd.as_bytes()).is_some());
    }

    #[test]
    fn secrets_are_found_before_the_end_is_cut() {
        let long = format!("{}\n-----BEGIN PRIVATE KEY-----", "a".repeat(2 * LONGEST));
        assert_eq!(read("a.txt", long.as_bytes()), Err(Why::HeldBack));
    }

    #[test]
    fn its_length_has_an_end() {
        let long = "ü".repeat(LONGEST);
        let whole = read("a.txt", long.as_bytes()).unwrap();
        assert_eq!((whole.text.chars().count(), whole.cut), (LONGEST, false));
        for more in [1, 7 * LONGEST] {
            let long = "ü".repeat(LONGEST + more);
            let cut = read("a.txt", long.as_bytes()).unwrap();
            assert_eq!((cut.text.chars().count(), cut.cut), (LONGEST, true));
        }
    }

    #[test]
    fn documents() {
        let page = b"<html><title>Trip</title><body><p>We took the ferry.</p></body></html>";
        assert!(text("a.html", page).unwrap().contains("We took the ferry."));
        let letter = b"{\\rtf1\\ansi We took the ferry.}";
        assert!(
            text("a.rtf", letter)
                .unwrap()
                .contains("We took the ferry.")
        );
        for broken in [b"PK\x03\x04 and nothing more".as_slice(), b""] {
            assert_eq!(read("a.docx", broken), Err(Why::Damaged));
        }
    }

    #[test]
    fn which_ones() {
        for path in ["a/b.txt", "B.MD", "c.docx", "d.eml", "e.csv", "f.rs"] {
            assert!(is_read(path), "{path}");
        }
        for path in ["a.jpg", "txt", "a.zip", "b.pdf", "a/._b.txt", "a.txt/b", ""] {
            assert!(!is_read(path), "{path}");
        }
    }
}
