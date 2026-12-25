// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Export Chat writes local wall times. The same digits can name two dates.

use jiff::civil::{Date, DateTime, Time};
use solstone_core_import::triage::{BIDI_MARKS, whatsapp_notice, whatsapp_row};

use super::Report;

pub(super) struct Row {
    pub day_first: Option<DateTime>,
    pub month_first: Option<DateTime>,
    pub sender: String,
    pub body: String,
}

fn ascii_digit(c: char) -> char {
    for start in ['٠', '۰', '०'] {
        if let Some(d) = (c as u32).checked_sub(start as u32).filter(|d| *d < 10) {
            return char::from_digit(d, 10).unwrap();
        }
    }
    c
}

fn clock(raw: &str) -> Option<Time> {
    let s: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    let s = s.to_ascii_lowercase();
    let suffix = s
        .find(|c: char| !c.is_ascii_digit() && !matches!(c, ':' | '.'))
        .unwrap_or(s.len());
    let mut parts = s[..suffix].split([':', '.']);
    let mut h: i8 = parts.next()?.parse().ok()?;
    let m = parts.next()?.parse().ok()?;
    let sec = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    match s[suffix..].replace('.', "").as_str() {
        "" => (),
        "am" | "ص" if (1..=12).contains(&h) => h %= 12,
        "pm" | "م" if (1..=12).contains(&h) => h = h % 12 + 12,
        _ => return None,
    }
    Time::new(h, m, sec, 0).ok()
}

fn dates(stamp: &str) -> Option<(Option<DateTime>, Option<DateTime>)> {
    let stamp = stamp
        .trim_start_matches('[')
        .trim_end_matches([' ', '\t', '-', ']', ':']);
    let (raw, rest) = stamp.split_once(char::is_whitespace)?;
    let mut parts = raw.trim_end_matches([',', '،']).split(['/', '-', '.']);
    let a = parts.next()?;
    let b = parts.next()?.parse::<i8>().ok()?;
    let c = parts.next()?;
    let rest = rest.trim_start();
    let time = clock(
        rest.trim_start_matches("BE")
            .trim_start_matches([',', '،'])
            .trim_start()
            .trim_start_matches("klo"),
    )?;
    let make = |year: i16, month, day| {
        let year = if rest.starts_with("BE") {
            year - 543
        } else {
            year
        };
        (year >= 2009)
            .then(|| {
                Date::new(year, month, day)
                    .ok()
                    .map(|d| d.to_datetime(time))
            })
            .flatten()
    };
    if a.len() == 4 {
        let value = make(a.parse().ok()?, b, c.parse().ok()?);
        return Some((value, value));
    }
    let year = c.parse::<i16>().ok()?
        + match c.len() {
            2 => 2000,
            4 => 0,
            _ => return None,
        };
    let a = a.parse().ok()?;
    Some((make(year, b, a), make(year, a, b)))
}

#[derive(Default)]
pub(super) struct Parsed {
    pub rows: Vec<Row>,
    pub day_only: bool,
    pub month_only: bool,
    pub example: Option<(Date, Date)>,
}

pub(super) fn parse(text: &str, report: &mut Report) -> Parsed {
    let mut parsed = Parsed::default();
    let mut continuing = false;
    for original in text.trim_start_matches('\u{feff}').lines() {
        let line = original.trim_start_matches(BIDI_MARKS);
        let bracket = line.starts_with('[');
        // Remove formatting controls and normalize digits only for reading the header.
        let normalized: String = line
            .chars()
            .take(96)
            .filter(|c| !BIDI_MARKS.contains(c))
            .map(ascii_digit)
            .collect();
        let Some(body) = whatsapp_row(&normalized, bracket) else {
            let prefix = normalized.trim_start_matches('[');
            let token = prefix.split_whitespace().next().unwrap_or_default();
            let looks_dated = token.starts_with(|c: char| c.is_ascii_digit())
                && (token.matches(['/', '-', '.']).count() >= 2
                    || (token.contains(['/', '-', '.'])
                        && normalized.contains(':')
                        && (normalized.contains("] ") || normalized.contains(" - "))))
                && (bracket || normalized.contains(" - ") || normalized.contains(": "));
            if continuing && !looks_dated {
                let last = parsed.rows.last_mut().unwrap();
                last.body.push('\n');
                last.body.push_str(original);
            } else if !line.trim().is_empty() {
                continuing = false;
                report.unknown += 1;
            }
            continue;
        };
        continuing = false;
        let stamp = &normalized[..normalized.len() - body.len()];
        let n = stamp.chars().count();
        let Some(start) = line
            .char_indices()
            .filter(|(_, c)| !BIDI_MARKS.contains(c))
            .nth(n)
            .map(|(i, _)| i)
        else {
            report.unknown += 1;
            continue;
        };
        let row = &line[start..];
        let (day_first, month_first) = dates(stamp).unwrap_or_default();
        match (day_first, month_first) {
            (None, None) => {
                report.undated += 1;
                continue;
            }
            (Some(_), None) => parsed.day_only = true,
            (None, Some(_)) => parsed.month_only = true,
            (Some(d), Some(m)) if d != m => {
                parsed.example.get_or_insert((d.date(), m.date()));
            }
            _ => (),
        }
        let Some((sender, words)) = row.split_once([':', '：']) else {
            report.notices += 1;
            continue;
        };
        let sender = sender.trim().trim_matches(BIDI_MARKS).trim();
        let words = words
            .strip_prefix(' ')
            .unwrap_or(words)
            .trim_start_matches(BIDI_MARKS);
        if sender.is_empty() || words.starts_with("//") {
            report.unknown += 1;
            continue;
        }
        if whatsapp_notice(words)
            || words.starts_with("Nachrichten und Anrufe sind Ende-zu-Ende-verschlüsselt")
        {
            report.notices += 1;
            continue;
        }
        parsed.rows.push(Row {
            day_first,
            month_first,
            sender: sender.to_owned(),
            body: words.to_owned(),
        });
        continuing = true;
    }
    parsed
}

/// Split a media line from its optional caption. Never treat it as a local path.
pub(super) fn media(body: &str) -> (Option<&str>, &str) {
    let (line, caption) = body.split_once('\n').unwrap_or((body, ""));
    let line = line.trim().trim_matches(BIDI_MARKS);
    if let Some((tag, name)) = line
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .and_then(|s| s.split_once(':'))
        && matches!(
            tag,
            "attached"
                | "Anhang"
                | "adjunto"
                | "pièce jointe"
                | "anexado"
                | "allegato"
                | "bijgevoegd"
                | "مرفق"
        )
    {
        return (Some(name.trim()), caption);
    }
    if let Some((name, tag)) = line.strip_suffix(')').and_then(|s| s.rsplit_once(" ("))
        && matches!(
            tag,
            "file attached"
                | "Datei angehängt"
                | "archivo adjunto"
                | "fichier joint"
                | "bestand bijgevoegd"
                | "arquivo anexado"
                | "ファイル添付"
        )
    {
        return (Some(name.trim()), caption);
    }
    if matches!(
        line.to_ascii_lowercase().as_str(),
        "<media omitted>"
            | "<media weggelaten>"
            | "<medien ausgeschlossen>"
            | "<médias omis>"
            | "<メディアなし>"
            | "image omitted"
            | "video omitted"
            | "audio omitted"
            | "sticker omitted"
            | "document omitted"
            | "gif omitted"
            | "voice message omitted"
    ) {
        return (Some(""), caption);
    }
    (None, body)
}
