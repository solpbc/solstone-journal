// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Letters are drawn one by one, each at its own place. This tells from the
//! places where a word ends, a column and a line, and puts a line in the order
//! it's read in.

use unicode_normalization::UnicodeNormalization;

/// A letter, or a few that are drawn as one. All of it in the page's space.
pub(crate) struct Drawn<'a> {
    pub(crate) text: &'a str,
    pub(crate) at: (f64, f64),
    /// Which way the line goes, one long.
    pub(crate) along: (f64, f64),
    pub(crate) height: f64,
    pub(crate) width: f64,
}

/// Where the last one ended.
struct End {
    at: (f64, f64),
    along: (f64, f64),
    height: f64,
    width: f64,
}

pub(crate) struct Layout {
    text: String,
    /// The line that's being drawn, and where in it each piece begins. One
    /// piece is what one glyph stands for.
    line: String,
    pieces: Vec<usize>,
    /// How many letters that are read from right to left were drawn after the
    /// one before, and how many before it.
    after: u32,
    before: u32,
    /// How many more characters there's room for.
    left: usize,
    /// Something didn't fit.
    pub(crate) is_full: bool,
    /// How many pieces there were on all lines.
    pub(crate) drawn: u64,
    last: Option<End>,
}

fn is_right_to_left(text: &str) -> bool {
    let is = |letter: char| {
        let is = matches!(letter, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}'
            | '\u{fe70}'..='\u{fefe}' | '\u{10800}'..='\u{10fff}' | '\u{1e800}'..='\u{1efff}');
        is && !letter.is_numeric()
    };
    text.chars().any(is)
}

fn is_left_to_right(text: &str) -> bool {
    text.contains(char::is_alphanumeric) && !is_right_to_left(text)
}

/// What an accent is called when it's drawn over the letter that comes next.
fn over_the_next(accent: &str) -> Option<char> {
    Some(match accent {
        "`" => '\u{300}',
        "´" => '\u{301}',
        "ˆ" => '\u{302}',
        "˜" => '\u{303}',
        "¯" => '\u{304}',
        "˘" => '\u{306}',
        "˙" => '\u{307}',
        "¨" => '\u{308}',
        "˚" => '\u{30a}',
        "˝" => '\u{30b}',
        "ˇ" => '\u{30c}',
        "¸" => '\u{327}',
        _ => return None,
    })
}

type Is = fn(&str) -> bool;

/// A line was drawn from left to right, and some of it is read the other way.
fn in_reading_order(pieces: &mut [&str]) {
    let count = |is: Is| {
        let letters = pieces.iter().filter(|piece| is(piece));
        let letters = letters.flat_map(|piece| piece.chars());
        letters.filter(|letter| letter.is_alphabetic()).count()
    };
    let is_mostly = count(is_right_to_left) >= count(is_left_to_right);
    // The ones that go against the rest, with what's between them.
    let (against, rest): (Is, Is) = match is_mostly {
        true => (is_left_to_right, is_right_to_left),
        false => (is_right_to_left, is_left_to_right),
    };
    if is_mostly {
        pieces.reverse();
    }
    let mut left = pieces;
    while let Some(from) = left.iter().position(|piece| against(piece)) {
        left = &mut left[from..];
        let to = left.iter().position(|piece| rest(piece));
        let run = &left[..to.unwrap_or(left.len())];
        let to = run.iter().rposition(|piece| against(piece)).unwrap_or(0) + 1;
        left[..to].reverse();
        left = &mut left[to..];
    }
}

impl Layout {
    pub(crate) fn new(longest: usize) -> Self {
        Self {
            text: String::new(),
            line: String::new(),
            pieces: Vec::new(),
            after: 0,
            before: 0,
            left: longest,
            is_full: false,
            drawn: 0,
            last: None,
        }
    }

    pub(crate) fn into_text(mut self) -> String {
        self.finish_line();
        self.text
    }

    /// Only what comes after it is told where it was.
    pub(crate) fn pass(&mut self, drawn: &Drawn<'_>) {
        let (along, width) = (drawn.along, drawn.width);
        self.last = Some(End {
            at: (drawn.at.0 + along.0 * width, drawn.at.1 + along.1 * width),
            along,
            height: drawn.height,
            width,
        });
    }

    pub(crate) fn draw(&mut self, drawn: &Drawn<'_>) {
        self.drawn += 1;
        let mut accent = None;
        if let Some(last) = &self.last {
            let (x, y) = (drawn.at.0 - last.at.0, drawn.at.1 - last.at.1);
            let ahead = x * last.along.0 + y * last.along.1;
            let aside = (y * last.along.0 - x * last.along.1).abs();
            let turned = drawn.along.0 * last.along.0 + drawn.along.1 * last.along.1;
            let height = last.height.max(drawn.height).max(1e-6);
            let before = self.pieces.last().map_or("", |at| &self.line[*at..]);
            // From right to left, each letter can be put where it's read.
            let widths = last.width + drawn.width;
            let between = -ahead - widths;
            // The one before can be long, and many without text can follow it.
            let are_both =
                drawn.width > 0.0 && [drawn.text, before].into_iter().all(is_right_to_left);
            let goes_back = are_both && between > -widths / 2.0 && between < height;
            let gap = if goes_back { between } else { ahead };
            let is_on_it = !(aside > 0.5 * height || gap < -1.5 * height || turned < 0.9);
            if are_both && is_on_it {
                self.before += u32::from(goes_back);
                self.after += u32::from(!goes_back);
            }
            if !is_on_it && aside > 1.9 * height {
                self.new_part();
            } else if !is_on_it {
                self.end('\n');
            } else if gap > height {
                self.end('\t');
            } else if gap > 0.17 * height {
                self.end(' ');
            } else if ahead < -0.4 * last.width && drawn.text.starts_with(char::is_alphabetic) {
                accent = over_the_next(before);
            }
        }
        if accent.is_some()
            && let Some(at) = self.pieces.pop()
        {
            self.line.truncate(at);
            self.left += 1;
        }
        if !drawn.text.is_empty() {
            self.pieces.push(self.line.len());
        }
        for letter in drawn.text.chars() {
            match (letter, accent.take()) {
                (letter, Some(accent)) => {
                    let letter = match letter {
                        'ı' => 'i',
                        'ȷ' => 'j',
                        letter => letter,
                    };
                    [letter, accent]
                        .into_iter()
                        .nfc()
                        .for_each(|all| self.push(all));
                }
                // Other ways to write the same letters. A search for the
                // plain ones has to find these. Not wide commas and such:
                // plain ones would look like a table's.
                (
                    '\u{fb00}'..='\u{fdff}'
                    | '\u{fe70}'..='\u{fefe}'
                    | '\u{2f00}'..='\u{2fdf}'
                    | '\u{f900}'..='\u{faff}'
                    | '\u{ff10}'..='\u{ff19}'
                    | '\u{ff21}'..='\u{ff3a}'
                    | '\u{ff41}'..='\u{ff5a}'
                    | '\u{ff66}'..='\u{ffdc}',
                    None,
                ) => std::iter::once(letter)
                    .nfkc()
                    .for_each(|plain| self.push(plain)),
                (letter, None) => self.push(letter),
            }
        }
        self.pass(drawn);
    }

    /// Text that isn't drawn anywhere, on lines of its own.
    pub(crate) fn write(&mut self, text: &str) {
        self.new_line();
        self.drawn += 1;
        self.pieces.push(0);
        for letter in text.trim().chars() {
            self.push(if letter == '\r' { '\n' } else { letter });
        }
        self.new_line();
    }

    /// Whatever comes next isn't on the same line.
    pub(crate) fn new_line(&mut self) {
        self.last = None;
        self.end('\n');
    }

    /// What comes next isn't a part of what was before. An empty line says so,
    /// and lets a table be seen as one wherever it is.
    pub(crate) fn new_part(&mut self) {
        self.new_line();
        if self.left > 0 && !self.text.is_empty() && !self.text.ends_with("\n\n") {
            self.left -= 1;
            self.text.push('\n');
        }
    }

    fn end(&mut self, with: char) {
        if with == '\n' && self.line.trim().is_empty() {
            self.line.clear();
            self.pieces.clear();
        }
        let before = match self.line.is_empty() {
            true => &self.text,
            false => &self.line,
        };
        let is_ended = before.is_empty() || before.ends_with([' ', '\t', '\n']);
        if with != ' ' && self.line.ends_with([' ', '\t']) {
            // What's there is a part of the gap.
            self.line.pop();
            self.line.push(with);
        } else if !is_ended {
            self.pieces.push(self.line.len());
            self.push(with);
        }
        if with == '\n' {
            self.finish_line();
        }
    }

    fn finish_line(&mut self) {
        let is_drawn_backwards = self.after > self.before;
        (self.after, self.before) = (0, 0);
        if is_drawn_backwards {
            let line = self.line.trim_end_matches('\n');
            let ends = self.pieces.iter().skip(1).copied();
            let ends = ends.chain([line.len()]).map(|end| end.min(line.len()));
            let pieces = self.pieces.iter().zip(ends);
            let mut pieces: Vec<_> = pieces
                .filter_map(|(from, to)| line.get(*from..to))
                .collect();
            in_reading_order(&mut pieces);
            self.text.extend(pieces);
            self.text.push_str(&self.line[line.len()..]);
        } else {
            self.text.push_str(&self.line);
        }
        self.line.clear();
        self.pieces.clear();
    }

    fn push(&mut self, letter: char) {
        if self.left == 0 {
            self.is_full = true;
            return;
        }
        self.left -= 1;
        self.line.push(letter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_lines() {
        let mut layout = Layout::new(34);
        let mut draw = |text: &str, x: f64, y: f64| {
            layout.draw(&Drawn {
                text,
                at: (x, y),
                along: (1.0, 0.0),
                height: 10.0,
                width: 5.0 * text.len() as f64,
            });
        };
        draw("on", 0.0, 0.0);
        draw("e", 10.5, 0.0);
        draw("word", 18.0, 0.0);
        // A little above is still on the line. So is going back a bit.
        draw("2", 38.0, 4.0);
        draw("*", 33.0, 0.0);
        draw("next ", 0.0, -12.0);
        // Far enough for another column.
        draw("oﬃce", 60.0, -12.0);
        draw("far", 0.0, -12.0);
        // The space at its end is a part of the gap.
        draw(" ", 15.0, -12.0);
        draw("back", 0.0, -24.0);
        // A line with nothing on it isn't one.
        draw(" ", 0.0, -36.0);
        assert!(!layout.is_full);
        layout.write("more");
        assert!(layout.is_full);
        assert_eq!(layout.into_text(), "one word2*\nnext\toffice\nfar\nback\nm");
    }

    /// Nothing is kept for glyphs that nobody knows.
    #[test]
    fn what_has_no_text_takes_no_room() {
        let mut layout = Layout::new(100);
        for number in 0..1_000 {
            let text = if number % 500 == 0 { "a" } else { "" };
            layout.draw(&Drawn {
                text,
                at: (f64::from(number), 0.0),
                along: (1.0, 0.0),
                height: 10.0,
                width: 1.0,
            });
        }
        assert_eq!(layout.pieces.len(), 2);
        assert_eq!(layout.into_text(), "aa");
    }

    #[test]
    fn what_stands_apart() {
        let mut layout = Layout::new(100);
        let mut draw = |text: &str, y: f64| {
            layout.draw(&Drawn {
                text,
                at: (0.0, y),
                along: (1.0, 0.0),
                height: 10.0,
                width: 5.0,
            });
        };
        draw("A title", 0.0);
        draw("two lines", -24.0);
        draw("of text", -38.0);
        layout.new_part();
        layout.new_part();
        layout.write("a note");
        assert_eq!(
            layout.into_text(),
            "A title\n\ntwo lines\nof text\n\na note\n"
        );
        // These commas aren't between columns, and these letters are plain.
        let mut layout = Layout::new(100);
        layout.draw(&Drawn {
            text: "名，Ａ１ｶ",
            at: (0.0, 0.0),
            along: (1.0, 0.0),
            height: 10.0,
            width: 50.0,
        });
        assert_eq!(layout.into_text(), "名，A1カ");
    }

    #[test]
    fn a_line_can_go_up() {
        let mut layout = Layout::new(100);
        for (text, at, along) in [
            ("a", (0.0, 0.0), (0.0, 1.0)),
            ("b", (0.0, 5.0), (0.0, 1.0)),
            ("c", (0.0, 20.0), (0.0, 1.0)),
            ("d", (0.0, 25.0), (1.0, 0.0)),
            // Broken numbers do nothing.
            ("e", (f64::NAN, f64::INFINITY), (f64::NAN, 0.0)),
            ("f", (0.0, 0.0), (1.0, 0.0)),
        ] {
            layout.draw(&Drawn {
                text,
                at,
                along,
                height: 10.0,
                width: 5.0,
            });
        }
        assert_eq!(layout.into_text(), "ab c\ndef");
    }

    /// Draws each one right after the one before, or right before it.
    fn line(pieces: &[&str], is_from_the_right: bool) -> String {
        let (mut layout, mut x) = (Layout::new(1_000), 500.0);
        for piece in pieces {
            let width = 5.0 * piece.chars().count() as f64;
            if is_from_the_right {
                x -= width;
            }
            layout.draw(&Drawn {
                text: piece,
                at: (x, 0.0),
                along: (1.0, 0.0),
                height: 10.0,
                width,
            });
            if !is_from_the_right {
                x += width;
            }
        }
        layout.into_text()
    }

    #[test]
    fn lines_from_right_to_left() {
        // As it looks on the page, from the left. Two of them are one glyph.
        let seen = ["!", "P", "D", "F", " ", "2", "6", " ", "ם", "לו", "ש"];
        assert_eq!(line(&seen, false), "שלום PDF 26!");
        assert_eq!(
            line(&["ש", "לו", "ם", " ", "ט", "ו", "ב"], true),
            "שלום טוב"
        );
        // A word in a line that goes the other way.
        let seen = ["a", " ", "ב", "ו", "ט", " ", "d", "a", "y"];
        assert_eq!(line(&seen, false), "a טוב day");
        // The forms that letters take in a word are the same letters.
        assert_eq!(line(&["ﻡ", "ﻼ", "ﺳ"], false), "سلام");
    }

    #[test]
    fn accents_drawn_by_themselves() {
        let draw = |pieces: &[(&str, f64)]| {
            let mut layout = Layout::new(100);
            for (text, x) in pieces {
                layout.draw(&Drawn {
                    text,
                    at: (*x, 0.0),
                    along: (1.0, 0.0),
                    height: 10.0,
                    width: 5.0,
                });
            }
            layout.into_text()
        };
        assert_eq!(
            draw(&[("f", 0.0), ("´", 5.0), ("e", 5.0), ("s", 10.0)]),
            "fés"
        );
        assert_eq!(draw(&[("¨", 0.5), ("ı", 0.0)]), "ï");
        // This one isn't over anything.
        assert_eq!(draw(&[("a", 0.0), ("´", 5.0), ("b", 10.0)]), "a´b");
    }
}
