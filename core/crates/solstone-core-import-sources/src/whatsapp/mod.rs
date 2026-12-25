// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One offline Export Chat file. No detector or public registry name until
//! the app's actual share formats have been checked end to end.

mod archive;
mod history;
mod parse;
#[cfg(test)]
mod tests;

use crate::chats::{Message, Place, Selection, pick, place_messages, says, short};
use crate::facebook::pictures::MAX_PER_SEGMENT;
use crate::shared::window_by_offset;
use crate::takeout::plan::ProductPlan;
use history::{Receipt, legacy_key};
use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use solstone_core_format::content::segment_items::WHATSAPP_PREFIX;
use std::collections::{BTreeSet, VecDeque};
use std::io;
use std::path::Path;

pub const SOURCE: &str = "whatsapp";

fn copy(key: &str) -> String {
    solstone_core_cli_copy::text(&format!("journal.cli.importer.{key}"))
}
fn detail(key: &str, value: &str) -> String {
    solstone_core_cli_copy::strings(&format!("journal.cli.importer.{key}"), [("value", value)])
}
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, copy("whatsapp.invalid"))
}

#[derive(Default)]
struct Report {
    notices: usize,
    unknown: usize,
    undated: usize,
    omitted: usize,
    other: usize,
    unusable: usize,
    missing: usize,
    skipped: usize,
    already: usize,
    untimed: usize,
    over: usize,
}

impl Report {
    fn show(&self, plan: &mut ProductPlan) {
        for (key, n) in [
            ("whatsapp.notices", self.notices),
            ("facebook.unrecognized", self.unknown),
            ("facebook.messagesundated", self.undated),
            ("whatsapp.omitted", self.omitted),
            ("mem.files", self.other),
            ("facebook.picturesmissing", self.missing),
            ("facebook.picturesunusable", self.unusable),
            ("whatsapp.skipped", self.skipped),
            ("facebook.messagesalready", self.already),
            ("whatsapp.untimed", self.untimed),
            ("facebook.chatpicturesover", self.over),
            ("facebook.messages", plan.entries),
            ("whatsapp.photos", plan.pictures.len()),
        ] {
            if n > 0 {
                plan.asides.push(detail(key, &n.to_string()));
            }
        }
        plan.skipped = self.already + self.skipped + self.untimed + self.unknown + self.undated;
    }
}

fn option(value: &str, key: &str) -> (String, String) {
    (value.into(), copy(key))
}

fn order(
    parsed: &parse::Parsed,
    lead: &mut ProductPlan,
    choices: &Selection,
) -> io::Result<Option<bool>> {
    if parsed.day_only != parsed.month_only || (!parsed.month_only && parsed.example.is_none()) {
        return Ok(Some(!parsed.month_only));
    }
    if parsed.day_only {
        lead.asides.push(copy("whatsapp.mixed"));
    }
    let example = parsed.example;
    let (d, m) = example.map_or_else(
        || ("DD/MM/YYYY".to_owned(), "MM/DD/YYYY".to_owned()),
        |(d, m)| {
            let raw = d.strftime("%d/%m/%Y");
            (format!("{raw} → {d}"), format!("{raw} → {m}"))
        },
    );
    let value = pick(
        lead,
        choices,
        "order",
        copy("whatsapp.dates"),
        vec![
            option("", "blog.choose"),
            ("day".into(), d),
            ("month".into(), m),
        ],
    )?;
    Ok((!value.is_empty()).then_some(value == "day"))
}

struct Pending {
    message: Message,
    words: Option<String>,
    image: Option<String>,
}

/// The same occurrence at the same wall time can have words in one export
/// and both words and an image in another. Reserve them independently.
fn place(
    at: &Place<'_>,
    stream: &str,
    title: String,
    owner: &str,
    people: BTreeSet<String>,
    entries: Vec<Pending>,
    report: &mut Report,
) -> io::Result<ProductPlan> {
    let mut messages = Vec::new();
    let mut keys = VecDeque::new();
    let timed = entries
        .into_iter()
        .map(|entry| {
            Timestamp::from_millisecond(entry.message.at)
                .map(|time| (time, entry))
                .map_err(io::Error::other)
        })
        .collect::<io::Result<Vec<_>>>()?;
    // The chat writer repeats these fields in every segment. Bound their
    // combined size before expanding even a small file into a large plan.
    let windows = window_by_offset(timed, at.zone);
    let repeated = serde_json::to_vec(&(&title, &people))?.len();
    if repeated.saturating_mul(windows.len()) > 64 * 1024 * 1024 {
        return Err(invalid());
    }
    for window in windows {
        let mut taken = 0;
        for (_, mut p) in window.items {
            if p.image.is_some() {
                if taken >= MAX_PER_SEGMENT {
                    report.over += 1;
                    p.message.pictures.clear();
                    p.image = None;
                } else {
                    taken += 1;
                }
            }
            if p.words.is_some() || p.image.is_some() {
                keys.push_back((p.words, p.image));
                messages.push(p.message);
            }
        }
    }
    let (mut product, counts) = place_messages(SOURCE, stream, title, owner, people, messages, at)?;
    if counts.over != 0 {
        return Err(invalid());
    }
    let mut receipts = Vec::new();
    for file in &product.files {
        let mut placed = Vec::new();
        for _ in 0..file.units {
            let (words, image) = keys.pop_front().ok_or_else(invalid)?;
            placed.extend(words);
            placed.extend(image);
        }
        receipts.push(Receipt {
            identity: stream.to_owned(),
            import_id: at.import_id.to_owned(),
            day: file.day.clone(),
            segment: file.segment.clone(),
            keys: placed,
        });
    }
    if !keys.is_empty() {
        return Err(invalid());
    }
    product.records = serde_json::to_value(receipts)?;
    Ok(product)
}

/// Review one selected text file or ZIP. Confirmation recomputes this plan
/// under the shared publication lock before comparing the review digest.
pub fn plan(
    path: &Path,
    journal: &Path,
    choices: &Selection,
    zone: &TimeZone,
    today: Date,
    import_id: &str,
) -> io::Result<Vec<ProductPlan>> {
    let (text, mut media) = archive::open(path)?;
    let mut report = Report::default();
    let parsed = parse::parse(&text, &mut report);
    let mut lead = ProductPlan::new(SOURCE);
    lead.asides.push(copy("whatsapp.partial"));
    let zone_name = zone
        .iana_name()
        .map(str::to_owned)
        .unwrap_or_else(|| zone.to_offset(Timestamp::UNIX_EPOCH).to_string());
    lead.asides.push(detail("whatsapp.zone", &zone_name));
    let day_first = order(&parsed, &mut lead, choices)?;
    let names: BTreeSet<_> = parsed.rows.iter().map(|r| r.sender.as_str()).collect();
    if names.is_empty() {
        report.other += media.unused();
        report.show(&mut lead);
        return Ok(vec![lead]);
    }
    let options = std::iter::once(option("", "facebook.whochoose"))
        .chain(names.iter().map(|name| (short(&[name]), name.to_string())))
        .collect();
    let selected = pick(&mut lead, choices, "you", copy("whatsapp.who"), options)?;
    let owner = names
        .iter()
        .find(|name| short(&[name]) == selected)
        .copied()
        .unwrap_or("")
        .to_owned();
    let range = pick(
        &mut lead,
        choices,
        "chats",
        copy("facebook.reachchoose"),
        vec![
            option("", "facebook.reachchoose"),
            option("1", "facebook.reachone"),
            option("3", "facebook.reachthree"),
            option("5", "facebook.reachfive"),
            option("all", "facebook.reachall"),
        ],
    )?;
    let from = range
        .parse::<i64>()
        .ok()
        .map(|n| today.checked_sub(n.years()))
        .transpose()
        .map_err(io::Error::other)?;
    let mut with_defaults = choices.clone();
    with_defaults
        .entry("pictures".into())
        .or_insert_with(|| "yes".into());
    let include = pick(
        &mut lead,
        &with_defaults,
        "pictures",
        copy("facebook.picturechoicechats"),
        vec![
            option("yes", "facebook.picturesposts"),
            option("no", "facebook.picturesnone"),
        ],
    )? == "yes";
    let title = names
        .iter()
        .filter(|s| **s != owner)
        .copied()
        .take(4)
        .collect::<Vec<_>>()
        .join(", ");
    let title = if title.is_empty() {
        owner.clone()
    } else {
        title
    };
    let mut existing = history::chats(journal)?;
    let mut stream = format!("{WHATSAPP_PREFIX}{}", short(&[SOURCE, import_id]));
    if !existing.is_empty() {
        let mut options = vec![
            option("", "blog.choose"),
            option("new", "facebook.heldseparate"),
        ];
        options.extend(existing.iter().map(|(key, prior)| {
            (
                key[WHATSAPP_PREFIX.len()..].into(),
                detail("facebook.heldthat", &prior.label),
            )
        }));
        let chosen = pick(
            &mut lead,
            choices,
            "chat",
            detail("whatsapp.held", &title),
            options,
        )?;
        if chosen.is_empty() {
            lead.ready = false;
        } else if chosen != "new" {
            stream = format!("{WHATSAPP_PREFIX}{chosen}");
        } else if existing.contains_key(&stream) {
            return Err(invalid());
        }
    }
    let mut prior = existing.remove(&stream).unwrap_or_default();
    let legacy_keys = parsed
        .rows
        .iter()
        .filter(|r| !parse::media(&r.body).1.is_empty())
        .map(|r| legacy_key(&r.sender, &r.body))
        .collect::<Vec<_>>();
    let old = history::legacy(journal, &legacy_keys)?;
    let mut omit = 0..0;
    if !old.is_empty() {
        let mut options = vec![
            option("", "blog.choose"),
            option("no", "facebook.heldseparate"),
        ];
        options.extend(
            old.iter()
                .map(|(key, (label, _))| (key.clone(), detail("facebook.heldthat", label))),
        );
        let chosen = pick(
            &mut lead,
            choices,
            "legacy",
            copy("whatsapp.legacy"),
            options,
        )?;
        if chosen.is_empty() {
            lead.ready = false;
        }
        omit = old
            .get(&chosen)
            .map_or(0..0, |(_, interval)| interval.clone());
    }
    lead.ready &= !owner.is_empty() && !range.is_empty() && day_first.is_some();
    let at = Place {
        journal,
        selection: choices,
        zone,
        today,
        from,
        through: Some(today),
        import_id,
    };
    let mut people = std::mem::take(&mut prior.people);
    people.extend(
        names
            .into_iter()
            .filter(|s| *s != owner && !crate::chats::nobody(s))
            .map(str::to_owned),
    );
    people.remove(&owner);
    let mut word_index = 0;
    let mut incoming = Vec::new();
    for row in parsed.rows {
        let (file, body) = parse::media(&row.body);
        let was_text = !body.is_empty() && omit.contains(&word_index);
        word_index += usize::from(!body.is_empty());
        let Some(day_first) = day_first else { continue };
        let wall = if day_first {
            row.day_first
        } else {
            row.month_first
        };
        let Some((day, time)) = wall.and_then(|d| {
            zone.to_ambiguous_timestamp(d)
                .unambiguous()
                .ok()
                .map(|t| (d.date(), t))
        }) else {
            report.undated += 1;
            continue;
        };
        if day > today || from.is_some_and(|d| day < d) {
            report.skipped += 1;
            continue;
        }
        let stamp = time.as_millisecond().to_string();
        let key = |kind: &str, part: &str| String::from(says(&[kind, &stamp, &row.sender, part]));
        let mut words = None;
        if !body.is_empty() {
            let k = key("text", body);
            if was_text {
                report.untimed += 1;
            } else if prior.take(&k) {
                report.already += 1;
            } else {
                words = Some(k);
            }
        } else if file.is_none() {
            report.unknown += 1;
        }
        let mut image = None;
        let mut pictures = Vec::new();
        if let Some(name) = file
            && let Some((picture, digest)) = media.picture(name, include, &mut report)?
        {
            let k = key("picture", &digest);
            if !prior.take(&k) {
                image = Some(k);
                pictures.push(picture);
            } else if body.is_empty() {
                report.already += 1;
            }
        }
        if words.is_some() || image.is_some() {
            let message = Message {
                at: time.as_millisecond(),
                sender: row.sender,
                words: if words.is_some() {
                    body.into()
                } else {
                    String::new()
                },
                pictures,
                ..Message::default()
            };
            incoming.push(Pending {
                message,
                words,
                image,
            });
        }
    }
    report.other += media.unused();
    if lead.ready && !incoming.is_empty() {
        let mut placed = place(&at, &stream, title, &owner, people, incoming, &mut report)?;
        placed.choices = lead.choices;
        placed.asides = lead.asides;
        lead = placed;
    }
    report.show(&mut lead);
    Ok(vec![lead])
}
