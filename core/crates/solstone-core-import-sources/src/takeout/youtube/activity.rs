// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Activity cards contain several unrelated actions, even in watch history.

use super::{Count, Entry, Export, Kind, invalid};
use crate::gemini::unescape_html;
use jiff::{Timestamp, civil::DateTime, tz::Offset};
use serde::Deserializer;
use serde::de::{SeqAccess, Visitor};
use serde_json::Value;
use std::io;

fn video(link: &str) -> Option<&str> {
    let path = link.strip_prefix("https://")?;
    let path = ["www.youtube.com/", "youtube.com/", "m.youtube.com/"]
        .iter()
        .find_map(|host| path.strip_prefix(host))?;
    let id = path
        .strip_prefix("shorts/")
        .map(|id| id.split(['?', '#']).next().unwrap_or_default())
        .or_else(|| {
            path.strip_prefix("watch?")?
                .split('#')
                .next()?
                .split('&')
                .find_map(|p| p.strip_prefix("v="))
        })?;
    (!id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')))
    .then_some(id)
}

fn action(header: &str, title: &str, url: &str, ads: bool) -> Result<String, Count> {
    if ads {
        return Err(Count::Ads);
    }
    if header == "YouTube Music" || url.starts_with("https://music.youtube.com/") {
        return Err(Count::Music);
    }
    if header != "YouTube" {
        return Err(Count::UnknownRows);
    }
    if title.starts_with("Viewed ") || url.contains("youtube.com/post/") {
        return Err(Count::Posts);
    }
    if title.starts_with("Searched for ") || url.contains("youtube.com/results?") {
        return Err(Count::Searches);
    }
    if !(title.starts_with("Watched ") || title.starts_with("Tittade på ")) {
        return Err(Count::UnknownRows);
    }
    video(url).map(str::to_owned).ok_or(Count::UnknownRows)
}

fn json_row(row: Value) -> Result<Entry, Count> {
    let header = row["header"].as_str().unwrap_or_default();
    let title = row["title"].as_str().unwrap_or_default();
    let link = row["titleUrl"].as_str().unwrap_or_default();
    let ads = row["details"].to_string().contains("Google Ads") || header == "Ads";
    let id = action(header, title, link, ads)?;
    if row["activityControls"]
        .to_string()
        .contains("search history")
    {
        return Err(Count::Searches);
    }
    if row["products"]
        .as_array()
        .is_some_and(|items| items.iter().any(|p| p != "YouTube"))
    {
        return Err(Count::UnknownRows);
    }
    let at = row["time"]
        .as_str()
        .and_then(|v| v.parse().ok())
        .ok_or(Count::UnknownRows)?;
    let words = title
        .strip_prefix("Watched ")
        .or_else(|| title.strip_prefix("Tittade på "))
        .ok_or(Count::UnknownRows)?;
    Ok(Entry {
        at,
        id,
        kind: Kind::Json,
        words: words.to_owned(),
        context: row["subtitles"][0]["name"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
    })
}

// Decode one card at a time. Retaining a DOM for years of activity is expensive.
pub(super) fn json(bytes: &[u8], out: &mut Export) -> io::Result<()> {
    struct Cards<'a>(&'a mut Export);
    impl<'de> Visitor<'de> for Cards<'_> {
        type Value = ();
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("activity array")
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut rows: A) -> Result<(), A::Error> {
            while let Some(row) = rows.next_element()? {
                match json_row(row) {
                    Ok(e) => self.0.push(e).map_err(serde::de::Error::custom)?,
                    Err(c) => self.0.count(c),
                }
            }
            Ok(())
        }
    }
    let mut d =
        serde_json::Deserializer::from_slice(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes));
    d.deserialize_seq(Cards(out))?;
    d.end()?;
    Ok(())
}

// Takeout can use the export date's abbreviation for every row. Interpret it
// as printed, without applying historical daylight rules a second time.
fn instant(raw: &str) -> Option<Timestamp> {
    let normalized = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let (wall, zone) = normalized.rsplit_once(' ')?;
    let hours = match zone {
        "UTC" | "GMT" => 0,
        "PDT" | "MST" => -7,
        "PST" => -8,
        "MDT" => -6,
        "EDT" => -4,
        "EST" | "CDT" => -5,
        "CET" => 1,
        "CEST" => 2,
        _ => {
            let offset = zone
                .strip_prefix("GMT")
                .or_else(|| zone.strip_prefix("UTC"))
                .unwrap_or(zone);
            let sign = match offset.as_bytes().first()? {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            let (h, m) = offset[1..].split_once(':')?;
            let (h, m) = (h.parse::<u8>().ok()?, m.parse::<u8>().ok()?);
            if h > 14 || m >= 60 {
                return None;
            }
            return Offset::from_seconds(sign * (i32::from(h) * 3600 + i32::from(m) * 60))
                .ok()?
                .to_timestamp(clock(wall)?)
                .ok();
        }
    };
    Offset::constant(hours).to_timestamp(clock(wall)?).ok()
}

fn clock(s: &str) -> Option<DateTime> {
    if s.contains(',') {
        return DateTime::strptime("%b %d, %Y, %I:%M:%S %p", s)
            .ok()
            .or_else(|| DateTime::strptime("%b %d, %Y, %H:%M:%S", s).ok());
    }
    let [day, month, year, time]: [&str; 4] =
        s.split_whitespace().collect::<Vec<_>>().try_into().ok()?;
    let n = [
        "jan", "feb", "mars", "apr", "maj", "juni", "juli", "aug", "sep", "okt", "nov", "dec",
    ]
    .iter()
    .position(|m| *m == month.trim_end_matches('.'))?
        + 1;
    DateTime::strptime("%d %m %Y %H:%M:%S", format!("{day} {n} {year} {time}")).ok()
}

fn anchor(line: &str) -> Option<(String, String)> {
    let (url, text) = line.split_once("<a href=\"")?.1.split_once("\">")?;
    Some((
        unescape_html(url),
        unescape_html(text.split_once("</a>")?.0),
    ))
}

fn html_row(cell: &str) -> Result<Entry, Count> {
    let (head, body) = cell
        .split_once("<div class=\"content-cell")
        .ok_or(Count::UnknownRows)?;
    let header = if head.contains(">YouTube Music<") {
        "YouTube Music"
    } else if head.contains(">YouTube<") {
        "YouTube"
    } else {
        return Err(Count::UnknownRows);
    };
    let (body, caption) = body
        .split_once('>')
        .and_then(|(_, s)| s.split_once("</div>"))
        .ok_or(Count::UnknownRows)?;
    let mut lines = body.split("<br>").map(str::trim).filter(|s| !s.is_empty());
    let first = lines.next().ok_or(Count::UnknownRows)?;
    let (url, words) = anchor(first).unwrap_or_default();
    let prefix = unescape_html(first.split("<a ").next().unwrap_or_default());
    let id = action(
        header,
        &format!("{} ", prefix.trim()),
        &url,
        caption.contains("Google Ads"),
    )?;
    let second = lines.next().ok_or(Count::UnknownRows)?;
    let (when, context) = match lines.last() {
        Some(last) => (last, anchor(second).map(|(_, s)| s).unwrap_or_default()),
        None => (second, String::new()),
    };
    let when = instant(when).ok_or(Count::UnknownRows)?;
    Ok(Entry {
        at: when,
        id,
        kind: Kind::Html,
        words,
        context,
    })
}

pub(super) fn html(bytes: &[u8], out: &mut Export) -> io::Result<()> {
    let text = std::str::from_utf8(bytes).map_err(|_| invalid("invalid HTML"))?;
    let mut cells = text.split("<div class=\"outer-cell").skip(1).peekable();
    if cells.peek().is_none() {
        return Err(invalid("unknown activity layout"));
    }
    for cell in cells {
        match html_row(cell) {
            Ok(e) => out.push(e)?,
            Err(c) => out.count(c),
        }
    }
    Ok(())
}
