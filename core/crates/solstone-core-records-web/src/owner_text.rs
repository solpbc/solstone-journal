// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Stored words put as their owner reads them on the search page. The index and
//! an agent's search keep the words as they are stored.

use solstone_core_format::stored_markdown::location_day::clock_times;

/// Stands for the colon of a time inside an entry's words. The page writes the
/// time on its own clock, which only it knows. One byte, as the colon is, so a
/// place in the marked words is the same place in the plain ones.
pub(crate) const CLOCK: char = '\u{1}';

/// Whether `path` is the document of where a day was spent.
pub(crate) fn is_location_day(path: &str) -> bool {
    path.strip_prefix("chronicle/")
        .unwrap_or(path)
        .split_once('/')
        .is_some_and(|(day, name)| {
            solstone_core_journal_io::is_day_key(day) && name == "location.md"
        })
}

/// Whether `path` is what the journal wrote about a moment's screen.
pub(crate) fn is_screen_account(path: &str) -> bool {
    path.ends_with("/screen.md") || path.ends_with("/screen.json")
}

/// The words shown for a day's places, with its times marked. They are found in
/// the English the entry is saved in, where each has its own place.
pub(crate) fn with_clocks(english: &str, shown: &str) -> String {
    if english.lines().count() != shown.lines().count() {
        return shown.to_owned();
    }
    english
        .lines()
        .zip(shown.lines())
        .map(|(english, shown)| {
            let times = clock_times(english);
            let places = if english == shown {
                times
            } else {
                // Another language can put them in another order, so they are
                // told by their digits, and only when nothing else has such.
                let words = |text: &str, places: &[std::ops::Range<usize>]| {
                    let mut words = places
                        .iter()
                        .map(|place| text[place.clone()].to_owned())
                        .collect::<Vec<_>>();
                    words.sort();
                    words
                };
                let places = like_times(shown);
                let said = words(english, &times);
                if said == words(english, &like_times(english)) && said == words(shown, &places) {
                    places
                } else {
                    Vec::new()
                }
            };
            let mut line = shown.to_owned();
            for place in places {
                line.replace_range(place.start + 2..place.start + 3, &CLOCK.to_string());
            }
            line
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Everything in `text` that is written like `21:46`.
fn like_times(text: &str) -> Vec<std::ops::Range<usize>> {
    text.match_indices(':')
        .filter_map(|(colon, _)| {
            let time = digits_around(text, colon)?;
            let beside = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit() || c == ':');
            (!beside(text[..time.start].chars().next_back())
                && !beside(text[time.end..].chars().next()))
            .then_some(time)
        })
        .collect()
}

/// The place of a time whose colon is at `colon`: two digits on each side of it.
fn digits_around(text: &str, colon: usize) -> Option<std::ops::Range<usize>> {
    let (start, end) = (colon.checked_sub(2)?, colon + 3);
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    (digits(text.get(start..colon)?) && digits(text.get(colon + 1..end)?)).then_some(start..end)
}

/// Matched words that touch part of a marked time take all of it, so the page
/// can write it as one. Stored text can hold the mark's character too, and
/// anything may be beside it there, so it counts only between a time's digits.
pub(crate) fn take_whole_times(text: &str, matches: &mut [(usize, usize)]) {
    for (colon, _) in text.match_indices(CLOCK) {
        let Some(time) = digits_around(text, colon) else {
            continue;
        };
        for (start, end) in matches.iter_mut() {
            if *start < time.end && *end > time.start {
                *start = (*start).min(time.start);
                *end = (*end).max(time.end);
            }
        }
    }
}

/// Text in which each line that was stored as an escaped JSON string reads as
/// the words that string holds. Any other line stays exactly as it is.
pub(crate) fn unescaped(text: &str) -> String {
    text.split('\n')
        .map(|line| unescaped_line(line).unwrap_or_else(|| line.to_owned()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The words of a line that is clearly a JSON string's, alone or as the value of
/// a field. Every backslash in it is one of JSON's escapes, which a path or a
/// pattern soon breaks, and it has line breaks and a few words. Then it says
/// something code doesn't: a character by its number, or a quotation.
fn unescaped_line(line: &str) -> Option<String> {
    const LINE_BREAKS: usize = 2;
    const WORDS: usize = 6;
    if !line.contains("\\n") {
        return None;
    }
    let parts = between_quotes(line);
    let inside = parts.iter().position(|part| part.contains('\\'))? % 2;
    let mut shown = String::with_capacity(line.len());
    let mut words = String::new();
    for (at, part) in parts.iter().enumerate() {
        if at > 0 {
            shown.push('"');
        }
        if at % 2 == inside {
            // It refuses an unknown escape, half a character and a raw tab.
            let said = serde_json::from_str::<String>(&format!("\"{part}\"")).ok()?;
            if said.contains(|c: char| c.is_control() && !matches!(c, '\n' | '\r' | '\t')) {
                return None;
            }
            shown.push_str(&said);
            if part.contains('\\') {
                words.push_str(&said);
                words.push('\n');
            }
        } else if part.contains(['\\', '=', '(', ')', ';', '<', '>', '+', '$', '|']) {
            // What stands around a string in code.
            return None;
        } else {
            shown.push_str(part);
        }
    }
    let before = line.split('\\').next().unwrap_or_default();
    let quoted_in_code = parts.len() == 1
        && before
            .match_indices(['\'', '`'])
            .any(|(at, _)| before[..at].trim_end().ends_with(['=', '(', ',', '[']));
    let by_number = |c: char| !c.is_ascii() && !line.contains(c);
    let quotation = line.contains("\\\"")
        && !words.contains(['{', '}', '[', ']', '=', ';', '<', '>', '|', '\\']);
    (!quoted_in_code
        && words.trim_end().matches('\n').count() >= LINE_BREAKS
        && words.split_whitespace().count() >= WORDS
        && (words.contains(by_number) || quotation))
        .then_some(shown)
}

/// A line split at the quotation marks that no backslash stands before.
fn between_quotes(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut escaped = false;
    for (at, c) in line.char_indices() {
        if c == '"' && !escaped {
            parts.push(&line[start..at]);
            start = at + 1;
        }
        escaped = c == '\\' && !escaped;
    }
    parts.push(&line[start..]);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_line_that_is_an_escaped_string_turns_back_into_words() {
        let words = "\"Welcome back!\"\n\u{2022} \"Two for one today\"\n\u{2022} C:\\menu";
        let stored = r#"\"Welcome back!\"\n\u2022 \"Two for one today\"\n\u2022 C:\\menu"#;
        assert_eq!(unescaped(stored), words);
        assert_eq!(
            unescaped(&format!(
                "## Screen\n\n```json\n  \"text\": \"{stored}\",\n```"
            )),
            format!("## Screen\n\n```json\n  \"text\": \"{words}\",\n```")
        );
        // A long line is indexed in pieces.
        assert_eq!(
            unescaped(&format!("{stored}\", \"app\": \"Porch (menu)\"}}")),
            format!("{words}\", \"app\": \"Porch (menu)\"}}")
        );
        assert_eq!(
            unescaped(r#"She said \"yes, on Friday\".\nThen lunch.\nThen the porch."#),
            "She said \"yes, on Friday\".\nThen lunch.\nThen the porch."
        );
        for kept in [
            r"Open C:\new\users and C:\temp\notes, then C:\nightly\news for the rest",
            r"C:\new\notes\n1 and C:\new\table\bin\n2 are the two folders to copy",
            r"The pattern ^\d+\n\s*\u00e9+$ matches a number\n and the line that comes after",
            r#"\"([^\"]+)\"\n\"([^\"]+)\"\n is how the two quoted names are found here"#,
            r#"print("First\n\u2022 one of the things\n\u2022 another of the things")"#,
            r#"const menu = "First\n\u2022 one of the things\n\u2022 another of them";"#,
            r"const menu = 'First\n\u2022 one of the things\n\u2022 another of them';",
            r"menu(`First\n\u2022 one of the things\n\u2022 another of them`)",
            r"A line break is written \n in the file and a bullet \u2022 there",
            r"red \u001b[31m and then\n back to plain \u2022 and on\n to the next line",
            r"half a character \ud83d is left\n in this line \u2022 of words\n and stays",
            "Two\nreal lines with \"quotes\" and \u{2022} bullets\nand nothing escaped",
        ] {
            assert_eq!(unescaped(kept), kept);
        }
    }

    #[test]
    fn a_time_is_marked_where_the_day_says_one_and_nowhere_else() {
        let visit = "- a visit your phone reported at Cafe 21:15; near Gate 12:30: arrived 21:46, left October 3 at 00:10.";
        let marked = with_clocks(visit, visit);
        assert_eq!(marked.replace(CLOCK, ":"), visit);
        assert!(marked.contains(
            "Cafe 21:15; near Gate 12:30: arrived 21\u{1}46, left October 3 at 00\u{1}10."
        ));
        for line in [
            "location on Friday, October 2, 2026",
            "- a visit your phone reported near Golden: arrival not known, no departure reported.",
            "- lunch at 12:30, posted at 13:00 by Ada Example.",
        ] {
            assert_eq!(with_clocks(line, line), line);
        }
        // In another language, by its digits, unless a name has digits like one.
        let english = "- a check-in at Cafe, posted 21:46.";
        assert_eq!(
            with_clocks(english, "- 21:46 publicado en Cafe."),
            "- 21\u{1}46 publicado en Cafe."
        );
        assert_eq!(
            with_clocks(visit, "- Cafe 21:15, Gate 12:30, 21:46, 00:10."),
            "- Cafe 21:15, Gate 12:30, 21:46, 00:10."
        );
    }
}
