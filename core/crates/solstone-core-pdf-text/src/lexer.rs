// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The operands and operators that a page is drawn with. This only ever goes
//! forward, and looks at each byte a fixed number of times.

/// Where the text of a token is in the lexer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    start: usize,
    end: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Token {
    Number(f64),
    Name(Span),
    Text(Span),
    Operator(Span),
}

pub(crate) struct Lexer<'a> {
    contents: &'a [u8],
    at: usize,
    /// The names and texts since the last operator, unescaped.
    texts: Vec<u8>,
}

fn is_space(byte: u8) -> bool {
    matches!(byte, 0 | b'\t' | b'\n' | 12 | b'\r' | b' ')
}

fn is_regular(byte: u8) -> bool {
    !is_space(byte) && !b"()<>[]{}/%".contains(&byte)
}

fn digit(byte: u8) -> Option<u8> {
    char::from(byte)
        .to_digit(16)
        .and_then(|digit| u8::try_from(digit).ok())
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(contents: &'a [u8]) -> Self {
        Self {
            contents,
            at: 0,
            texts: Vec::new(),
        }
    }

    pub(crate) fn text(&self, span: Span) -> &[u8] {
        self.texts.get(span.start..span.end).unwrap_or_default()
    }

    /// Nobody needs the texts so far any more.
    pub(crate) fn forget(&mut self) {
        self.texts.clear();
    }

    /// Nobody needs this one.
    pub(crate) fn drop(&mut self, token: Token) {
        if let Token::Name(span) | Token::Text(span) | Token::Operator(span) = token {
            self.texts.truncate(span.start);
        }
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.contents.get(self.at + ahead).copied()
    }

    fn take_if(&mut self, is_it: impl Fn(u8) -> bool) -> Option<u8> {
        let byte = self.peek(0).filter(|byte| is_it(*byte))?;
        self.at += 1;
        Some(byte)
    }

    pub(crate) fn next(&mut self) -> Option<Token> {
        loop {
            let byte = self.take_if(|_| true)?;
            let start = self.texts.len();
            let kind = match byte {
                b'%' => {
                    while self
                        .take_if(|byte| byte != b'\n' && byte != b'\r')
                        .is_some()
                    {}
                    continue;
                }
                b'(' => {
                    self.string();
                    Token::Text
                }
                // What's in a dictionary comes out as if it weren't in one.
                b'<' if self.take_if(|byte| byte == b'<').is_some() => continue,
                b'<' => {
                    self.hex_string();
                    Token::Text
                }
                b'/' => {
                    self.name();
                    Token::Name
                }
                b'0'..=b'9' | b'+' | b'-' | b'.' => {
                    self.at -= 1;
                    return Some(Token::Number(self.number()));
                }
                _ if is_regular(byte) => {
                    self.texts.push(byte);
                    while let Some(byte) = self.take_if(is_regular) {
                        // No operator is longer than this.
                        if self.texts.len() - start < 8 {
                            self.texts.push(byte);
                        }
                    }
                    Token::Operator
                }
                _ => continue,
            };
            let end = self.texts.len();
            return Some(kind(Span { start, end }));
        }
    }

    fn name(&mut self) {
        while let Some(byte) = self.take_if(is_regular) {
            let digits = (self.peek(0).and_then(digit), self.peek(1).and_then(digit));
            if let (b'#', (Some(high), Some(low))) = (byte, digits) {
                self.texts.push(high << 4 | low);
                self.at += 2;
            } else {
                self.texts.push(byte);
            }
        }
    }

    fn number(&mut self) -> f64 {
        let (mut number, mut unit, mut is_negative) = (0.0, 1.0, false);
        let mut is_fraction = false;
        while let Some(byte) = self.take_if(|byte| matches!(byte, b'0'..=b'9' | b'+' | b'-' | b'.'))
        {
            let digit = f64::from(byte.wrapping_sub(b'0'));
            match byte {
                b'-' => is_negative = true,
                b'+' => {}
                b'.' => is_fraction = true,
                _ if !is_fraction => number = f64::min(number * 10.0 + digit, 1e12),
                _ if unit > 1e-12 => {
                    unit /= 10.0;
                    number += digit * unit;
                }
                _ => {}
            }
        }
        if is_negative { -number } else { number }
    }

    fn string(&mut self) {
        let mut depth = 1_u32;
        while let Some(byte) = self.take_if(|_| true) {
            match byte {
                b'(' => depth += 1,
                b')' if depth == 1 => return,
                b')' => depth -= 1,
                b'\\' => {
                    self.escaped();
                    continue;
                }
                _ => {}
            }
            self.texts.push(byte);
        }
    }

    fn escaped(&mut self) {
        let Some(byte) = self.take_if(|_| true) else {
            return;
        };
        let stands_for = match byte {
            b'n' => b'\n',
            b'r' => b'\r',
            b't' => b'\t',
            b'b' => 8,
            b'f' => 12,
            b'0'..=b'7' => {
                let mut code = byte - b'0';
                for _ in 0..2 {
                    if let Some(byte) = self.take_if(|byte| matches!(byte, b'0'..=b'7')) {
                        code = code.wrapping_mul(8).wrapping_add(byte - b'0');
                    }
                }
                code
            }
            // The line goes on.
            b'\r' => {
                self.take_if(|byte| byte == b'\n');
                return;
            }
            b'\n' => return,
            _ => byte,
        };
        self.texts.push(stands_for);
    }

    fn hex_string(&mut self) {
        let mut high = None;
        while let Some(byte) = self.take_if(|_| true) {
            let digit = match digit(byte) {
                Some(digit) => digit,
                None if byte == b'>' => break,
                None => continue,
            };
            match high.take() {
                Some(high) => self.texts.push(high << 4 | digit),
                None => high = Some(digit),
            }
        }
        self.texts.extend(high.map(|high| high << 4));
    }

    /// Goes on after a picture that's in the middle of all this. Its bytes can
    /// be anything, so its end is an `EI` with what looks like text behind it.
    pub(crate) fn skip_picture(&mut self) {
        let is_text = |byte: &u8| matches!(byte, b'\t' | b'\n' | 12 | b'\r' | b' '..=b'~');
        while let Some([before, e, i, rest @ ..]) = self.contents.get(self.at..) {
            let is_end = [*e, *i] == *b"EI"
                && is_space(*before)
                && rest.first().is_none_or(|byte| is_space(*byte))
                && rest.iter().take(12).all(is_text);
            if is_end {
                self.at += 3;
                return;
            }
            self.at += 1;
        }
        self.at = self.contents.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What's in there, each as text.
    fn all(contents: &[u8]) -> Vec<String> {
        let mut lexer = Lexer::new(contents);
        let mut all = Vec::new();
        while let Some(token) = lexer.next() {
            let text = |span| String::from_utf8_lossy(lexer.text(span)).into_owned();
            all.push(match token {
                Token::Number(number) => format!("{number:.3}"),
                Token::Name(span) => format!("/{}", text(span)),
                Token::Text(span) => format!("({})", text(span)),
                Token::Operator(span) => text(span),
            });
            if all.last().is_some_and(|last| last == "ID") {
                lexer.skip_picture();
            }
        }
        all
    }

    #[test]
    fn what_a_page_is_drawn_with() {
        let cases: &[(&[u8], &[&str])] = &[
            (b"/F1 12 Tf", &["/F1", "12.000", "Tf"]),
            (
                b"-.5 +3 4. --7 1.25",
                &["-0.500", "3.000", "4.000", "-7.000", "1.250"],
            ),
            (b"[(a)-20(b)]TJ", &["(a)", "-20.000", "(b)", "TJ"]),
            (b"(a\\(b\\)(c)\\\\)'", &["(a(b)(c)\\)", "'"]),
            (b"(\\101\\7x\\\r\ny\\n)Tj", &["(A\u{7}xy\n)", "Tj"]),
            (b"<48 6 5 4>Tj", &["(He@)", "Tj"]),
            (b"/A#20b % no (\n/c", &["/A b", "/c"]),
            (
                b"/Span<</ActualText(x)>>BDC",
                &["/Span", "/ActualText", "(x)", "BDC"],
            ),
            (
                b"BI /W 1 ID \x01 EI\x02 EI Q",
                &["BI", "/W", "1.000", "ID", "Q"],
            ),
            (b"BI ID never ends EI\x01", &["BI", "ID"]),
            (b"averylongoperator (cut", &["averylon", "(cut)"]),
            (b"(\\", &["()"]),
            (b"<4", &["(@)"]),
            (b") > ] }", &[]),
        ];
        for (contents, wanted) in cases {
            assert_eq!(&all(contents), wanted, "{}", contents.escape_ascii());
        }
    }
}
