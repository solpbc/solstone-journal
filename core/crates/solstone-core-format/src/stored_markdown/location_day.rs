// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Presentation of the visible lines in a day's location document. Text slots
//! become ranges in the source Markdown when the writer serializes the receipt.

use std::{collections::HashMap, ops::Range, path::Path, sync::LazyLock};

use jiff::civil::Date;
use regex::Regex;
use serde::{Deserialize, Serialize};
use solstone_core_window_catalog::{Value, list, render, strings, text};

use crate::calendar::{MONTHS, WEEKDAYS};

/// The same opaque link for an indexed location and its current map row.
/// Match the stored words, never a translated excerpt or a row number.
pub fn search_key(day: &str, line: &str) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::new()
            .chain_update(day)
            .chain_update(line)
            .finalize()
    )
}

impl Copy<String> {
    /// Compare exactly what a bullet contributes to the Markdown index.
    pub fn indexed_key(self, day: &str) -> Option<String> {
        let message = super::Message::LocationDay {
            copy: Box::new(self),
        };
        let line = super::normalize_for_index(&message, &message.render(super::ENGLISH))?;
        Some(search_key(day, &line))
    }
}

fn month_name(month: i8, locale: &str) -> String {
    month
        .checked_sub(1)
        .and_then(|month| MONTHS.get(month as usize))
        .map(|id| text(locale, id))
        .unwrap_or_default()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceWord<T> {
    Watch,
    AndroidTablet,
    AndroidPhone,
    Tablet,
    Phone,
    Literal(T),
}

impl DeviceWord<String> {
    pub fn from_source(word: &str) -> Self {
        match word {
            "watch" => Self::Watch,
            "android tablet" => Self::AndroidTablet,
            "android phone" => Self::AndroidPhone,
            "tablet" => Self::Tablet,
            "phone" => Self::Phone,
            _ => Self::Literal(word.to_owned()),
        }
    }

    pub fn render(&self, locale: &str) -> String {
        let id = match self {
            Self::Watch => "journal.window.sources.source.or.date.unit.label.watch",
            Self::AndroidTablet => "journal.window.map.device.android.tablet",
            Self::AndroidPhone => "journal.window.map.device.android.phone",
            Self::Tablet => "journal.window.map.device.tablet",
            Self::Phone => "journal.window.map.device.phone",
            Self::Literal(word) => return word.clone(),
        };
        text(locale, id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device<T> {
    pub word: DeviceWord<T>,
    pub name: Option<T>,
}

impl Device<String> {
    pub fn render(&self, locale: &str) -> String {
        let word = self.word.render(locale);
        match &self.name {
            Some(name) => strings(
                locale,
                "journal.window.map.device.possessive.named",
                [("device", &word), ("name", name)],
            ),
            None => strings(
                locale,
                "journal.window.map.device.possessive",
                [("device", &word)],
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Area<T> {
    Inside(T),
    Near(T),
    NoTown(T),
}

impl Area<String> {
    fn render(&self, locale: &str) -> String {
        match self {
            Self::Inside(place) => strings(
                locale,
                "journal.window.map.area.label.inside",
                [("place", place)],
            ),
            Self::Near(name) => strings(
                locale,
                "journal.window.map.area.label.near.place",
                [("name", name)],
            ),
            Self::NoTown(area) => strings(
                locale,
                "journal.window.location.day.area.unnamed",
                [("area", area)],
            ),
        }
    }
}

/// The pack's visible landmark and nearby names in source order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Landmarks<T> {
    pub at: Option<(T, Option<T>)>,
    pub near: Vec<T>,
}

fn with_context(locale: &str, specific: &str, broader: &str) -> String {
    strings(
        locale,
        "journal.window.location.day.place.context",
        [("specific", specific), ("broader", broader)],
    )
}

impl Landmarks<String> {
    fn render(&self, locale: &str) -> String {
        let at = self.at.as_ref().map(|(place, inside)| match inside {
            Some(inside) => strings(
                locale,
                "journal.window.location.day.place.inside",
                [("place", place), ("inside", inside)],
            ),
            None => strings(
                locale,
                "journal.window.map.area.label.at.place",
                [("name", place)],
            ),
        });
        let near = match self.near.as_slice() {
            [] => None,
            [place] => Some(strings(
                locale,
                "journal.window.map.area.label.near.place",
                [("name", place)],
            )),
            [leading @ .., last] => Some(strings(
                locale,
                "journal.window.location.day.nearby.list",
                [("leading", &list(locale, leading)), ("last", last)],
            )),
        };
        match (at, near) {
            (Some(at), Some(near)) => with_context(locale, &at, &near),
            (Some(words), None) | (None, Some(words)) => words,
            (None, None) => String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OwnerName<T> {
    Literal(T),
    Home,
    Work,
}

impl OwnerName<String> {
    fn render(&self, locale: &str) -> String {
        match self {
            Self::Literal(name) => name.clone(),
            Self::Home => text(locale, "journal.window.map.option.label.home"),
            Self::Work => text(locale, "journal.window.map.option.label.work"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Location<T> {
    pub area: Area<T>,
    pub landmarks: Option<Landmarks<T>>,
    pub owner_name: Option<OwnerName<T>>,
    /// A digest of the visible place id, only when a literal and a Map alias
    /// can produce identical source bytes. It carries no name or coordinates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place_key: Option<String>,
}

impl Location<String> {
    fn render(&self, locale: &str) -> String {
        let mut location = self.area.render(locale);
        if let Some(landmarks) = &self.landmarks {
            location = with_context(locale, &landmarks.render(locale), &location);
        }
        if let Some(owner_name) = &self.owner_name {
            location = strings(
                locale,
                "journal.window.location.day.place.named",
                [
                    ("owner_name", &owner_name.render(locale)),
                    ("location", &location),
                ],
            );
        }
        location
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moment<T> {
    pub month_day: Option<(i8, i8)>,
    pub clock: T,
}

impl Moment<String> {
    fn render(&self, locale: &str) -> String {
        let Some((month, day)) = self.month_day else {
            return self.clock.clone();
        };
        let date = strings(
            locale,
            "journal.window.map.date.short",
            [
                ("month", &month_name(month, locale)),
                ("day", &day.to_string()),
            ],
        );
        strings(
            locale,
            "journal.window.location.day.moment",
            [("date", &date), ("clock", &self.clock)],
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Copy<T = String> {
    Heading {
        date: Date,
    },
    HeadingLiteral {
        day: T,
    },
    Empty,
    /// Some of the day couldn't be read.
    Unread,
    Readings {
        area: Option<Area<T>>,
        first: Moment<T>,
        last: Option<Moment<T>>,
        count: usize,
        approximate: bool,
        device: Device<T>,
    },
    Visit {
        location: Location<T>,
        arrival: Option<Moment<T>>,
        departure: Option<Moment<T>>,
        device: Device<T>,
    },
    CheckIn {
        location: Location<T>,
        time: Moment<T>,
    },
    Stay {
        location: Location<T>,
        count: usize,
        first: Moment<T>,
        last: Moment<T>,
        device: Device<T>,
    },
}

impl Copy<String> {
    pub fn render(&self, locale: &str) -> String {
        match self {
            Self::Heading { date } => {
                let date = strings(
                    locale,
                    "journal.window.calendar.note.date",
                    [
                        (
                            "weekday",
                            &text(
                                locale,
                                WEEKDAYS[date.weekday().to_monday_zero_offset() as usize],
                            ),
                        ),
                        ("month", &month_name(date.month(), locale)),
                        ("day", &date.day().to_string()),
                        ("year", &format!("{:04}", date.year())),
                    ],
                );
                strings(
                    locale,
                    "journal.window.location.day.heading",
                    [("date", &date)],
                )
            }
            Self::HeadingLiteral { day } => strings(
                locale,
                "journal.window.location.day.heading",
                [("date", day)],
            ),
            Self::Empty => text(locale, "journal.window.location.day.empty"),
            Self::Unread => text(
                locale,
                "journal.window.map.window.explanation.your.journal.couldn.t.read.part",
            ),
            Self::Readings {
                area,
                first,
                last,
                count,
                approximate,
                device,
            } => {
                let first = first.render(locale);
                let when = match last {
                    Some(last) => strings(
                        locale,
                        "journal.window.map.date.time.range",
                        [("first", &first), ("last", &last.render(locale))],
                    ),
                    None => strings(
                        locale,
                        "journal.window.location.day.instant",
                        [("time", &first)],
                    ),
                };
                let area = area.as_ref().map(|area| area.render(locale));
                let id = match (area.is_some(), approximate) {
                    (true, false) => "journal.window.location.day.readings.area",
                    (true, true) => "journal.window.location.day.readings.area.approximate",
                    (false, false) => "journal.window.location.day.readings.unlocated",
                    (false, true) => "journal.window.location.day.readings.unlocated.approximate",
                };
                let device = device.render(locale);
                let digits = count.to_string();
                let quantity = i32::try_from(*count).unwrap_or(i32::MAX);
                let mut args = vec![
                    ("quantity", Value::Cardinal(i64::from(quantity))),
                    ("count", Value::String(&digits)),
                    ("when", Value::String(&when)),
                    ("device", Value::String(&device)),
                ];
                if let Some(area) = area.as_ref() {
                    args.push(("area", Value::String(area)));
                }
                render(locale, id, &args)
            }
            Self::CheckIn { location, time } => strings(
                locale,
                "journal.window.location.day.checkin",
                [
                    ("location", &location.render(locale)),
                    ("time", &time.render(locale)),
                ],
            ),
            Self::Visit {
                arrival,
                departure,
                device,
                location,
            } => {
                let arrival = match arrival {
                    Some(time) => strings(
                        locale,
                        "journal.window.map.entry.time.arrival",
                        [("time", &time.render(locale))],
                    ),
                    None => text(locale, "journal.window.map.entry.time.missing.arrival"),
                };
                let departure = match departure {
                    Some(time) => strings(
                        locale,
                        "journal.window.map.entry.time.departure",
                        [("time", &time.render(locale))],
                    ),
                    None => text(locale, "journal.window.map.entry.time.missing.departure"),
                };
                strings(
                    locale,
                    "journal.window.location.day.visit",
                    [
                        ("device", &device.render(locale)),
                        ("location", &location.render(locale)),
                        ("arrival", &arrival),
                        ("departure", &departure),
                    ],
                )
            }
            Self::Stay {
                location,
                count,
                first,
                last,
                device,
            } => strings(
                locale,
                "journal.window.location.day.stay",
                [
                    ("count", &count.to_string()),
                    ("device", &device.render(locale)),
                    ("location", &location.render(locale)),
                    ("first", &first.render(locale)),
                    ("last", &last.render(locale)),
                ],
            ),
        }
    }
}

/// A line of a day's location document, taken apart by the English sentence it is
/// saved as. Only where one of its sentences puts a place or a time: the name of
/// a place or a device can have words and digits like one.
struct Sentence<'a> {
    readings: bool,
    place: Option<&'a str>,
    /// Each time, and whether it is given a date of its own.
    times: Vec<(Range<usize>, bool)>,
}

fn sentence(line: &str) -> Option<Sentence<'_>> {
    // Each has its place first, then a date and a time for each time it gives.
    static SENTENCES: LazyLock<[Regex; 4]> = LazyLock::new(|| {
        let at = r"([A-Z][a-z]+ \d{1,2} at )?(\d{2}:\d{2})";
        let device = r"your [^(]*?(?: \(.*?\))?";
        [
            format!(r"readings(?: (.*))?, (?:at {at}|{at} to {at}): \d+ (?:approximate )?readings? from .*\."),
            format!(r"a visit .*? reported (.*): (?:arrived {at}|arrival not known), (?:left {at}|no departure reported)\."),
            format!(r"a check-in (.*), posted {at}\."),
            format!(r"a stay your journal worked out from \d+ readings from {device} ((?:at|in|near|with) .*): first reading {at}, last {at}\."),
        ]
        .map(|sentence| Regex::new(&format!("^(?:- )?{sentence}$")).expect("a valid pattern"))
    });
    SENTENCES.iter().enumerate().find_map(|(at, sentence)| {
        let found = sentence.captures(line)?;
        Some(Sentence {
            readings: at == 0,
            place: found.get(1).map(|place| place.as_str()),
            times: (2..found.len())
                .step_by(2)
                .filter_map(|date| Some((found.get(date + 1)?.range(), found.get(date).is_some())))
                .collect(),
        })
    })
}

/// Where a line of a day's location document says a time, in the English it is
/// saved in.
#[must_use]
pub fn clock_times(line: &str) -> Vec<Range<usize>> {
    sentence(line)
        .into_iter()
        .flat_map(|sentence| sentence.times)
        .map(|(time, _)| time)
        .collect()
}

/// Where and when an entry of a day's location document was, read back from the
/// English line it is saved as.
pub struct Whereabouts<'a> {
    /// The same for every entry that names the same place, and for no other.
    pub place: String,
    /// The first time it gives on the day itself.
    pub clock: &'a str,
    /// What the place of a run of readings is called. Any other entry says what
    /// happened there too.
    pub read_in: Option<&'a str>,
}

/// Nothing for a line in any other words, and for one with no place or no time
/// on the day. What is near a town and what is in it are both that town. A spot
/// there that has a name is a place of its own, and so is a stretch with no town.
#[must_use]
pub fn whereabouts(line: &str) -> Option<Whereabouts<'_>> {
    let Sentence {
        readings,
        place,
        times,
    } = sentence(line)?;
    let (spot, area) = place?.rsplit_once("; ").unwrap_or(("", place?));
    let (name, town) = if let Some(name) = area.strip_prefix("in ") {
        (name, name.to_owned())
    } else if let Some(name) = area.strip_prefix("near ") {
        (name, without_ascii_spelling(name))
    } else {
        let name = area.strip_prefix("with no named town nearby (")?;
        (name.strip_suffix(')')?, area.to_owned())
    };
    // The owner's own name for a spot says which it is, whatever is around it.
    let place = match spot.split_once(" (a place you named)") {
        Some((named, _)) => named.to_owned(),
        None => format!("{spot}; {town}"),
    };
    let (time, _) = times.into_iter().find(|(_, dated)| !dated)?;
    Some(Whereabouts {
        place,
        clock: &line[time],
        read_in: readings.then_some(name),
    })
}

/// "near" spells a town's name in ASCII after it when it has other letters, and
/// "in" doesn't: `Łódź (Lodz), Poland`.
fn without_ascii_spelling(name: &str) -> String {
    name.split_once(" (")
        .and_then(|(town, rest)| Some((town, rest.split_once(')')?)))
        .filter(|(town, (spelling, _))| !town.is_ascii() && spelling.is_ascii())
        .map_or_else(
            || name.to_owned(),
            |(town, (_, rest))| format!("{town}{rest}"),
        )
}

fn optional<T, U>(value: &Option<T>, f: impl FnOnce(&T) -> Option<U>) -> Option<Option<U>> {
    match value {
        Some(value) => Some(Some(f(value)?)),
        None => Some(None),
    }
}

impl<T> Area<T> {
    fn map_text<U>(&self, f: &mut impl FnMut(&T) -> Option<U>) -> Option<Area<U>> {
        Some(match self {
            Self::Inside(v) => Area::Inside(f(v)?),
            Self::Near(v) => Area::Near(f(v)?),
            Self::NoTown(v) => Area::NoTown(f(v)?),
        })
    }
}

impl<T> Device<T> {
    fn map_text<U>(&self, f: &mut impl FnMut(&T) -> Option<U>) -> Option<Device<U>> {
        let word = match &self.word {
            DeviceWord::Watch => DeviceWord::Watch,
            DeviceWord::AndroidTablet => DeviceWord::AndroidTablet,
            DeviceWord::AndroidPhone => DeviceWord::AndroidPhone,
            DeviceWord::Tablet => DeviceWord::Tablet,
            DeviceWord::Phone => DeviceWord::Phone,
            DeviceWord::Literal(v) => DeviceWord::Literal(f(v)?),
        };
        Some(Device {
            word,
            name: optional(&self.name, f)?,
        })
    }
}

impl<T> Location<T> {
    fn map_text<U>(&self, f: &mut impl FnMut(&T) -> Option<U>) -> Option<Location<U>> {
        let landmarks = optional(&self.landmarks, |landmarks| {
            Some(Landmarks {
                at: optional(&landmarks.at, |(place, inside)| {
                    Some((f(place)?, optional(inside, &mut *f)?))
                })?,
                near: landmarks
                    .near
                    .iter()
                    .map(&mut *f)
                    .collect::<Option<Vec<_>>>()?,
            })
        })?;
        Some(Location {
            area: self.area.map_text(f)?,
            landmarks,
            place_key: self.place_key.clone(),
            owner_name: optional(&self.owner_name, |owner| {
                Some(match owner {
                    OwnerName::Home => OwnerName::Home,
                    OwnerName::Work => OwnerName::Work,
                    OwnerName::Literal(value) => OwnerName::Literal(f(value)?),
                })
            })?,
        })
    }
}

impl<T> Moment<T> {
    fn map_text<U>(&self, f: &mut impl FnMut(&T) -> Option<U>) -> Option<Moment<U>> {
        Some(Moment {
            month_day: self.month_day,
            clock: f(&self.clock)?,
        })
    }
}

impl<T> Copy<T> {
    pub(super) fn map_text<U>(&self, mut f: impl FnMut(&T) -> Option<U>) -> Option<Copy<U>> {
        Some(match self {
            Self::Heading { date } => Copy::Heading { date: *date },
            Self::HeadingLiteral { day } => Copy::HeadingLiteral { day: f(day)? },
            Self::Empty => Copy::Empty,
            Self::Unread => Copy::Unread,
            Self::Readings {
                area,
                first,
                last,
                count,
                approximate,
                device,
            } => Copy::Readings {
                area: optional(area, |area| area.map_text(&mut f))?,
                first: first.map_text(&mut f)?,
                last: optional(last, |last| last.map_text(&mut f))?,
                count: *count,
                approximate: *approximate,
                device: device.map_text(&mut f)?,
            },
            Self::CheckIn { location, time } => Copy::CheckIn {
                location: location.map_text(&mut f)?,
                time: time.map_text(&mut f)?,
            },
            Self::Visit {
                location,
                arrival,
                departure,
                device,
            } => Copy::Visit {
                location: location.map_text(&mut f)?,
                arrival: optional(arrival, |time| time.map_text(&mut f))?,
                departure: optional(departure, |time| time.map_text(&mut f))?,
                device: device.map_text(&mut f)?,
            },
            Self::Stay {
                location,
                count,
                first,
                last,
                device,
            } => Copy::Stay {
                location: location.map_text(&mut f)?,
                count: *count,
                first: first.map_text(&mut f)?,
                last: last.map_text(&mut f)?,
                device: device.map_text(&mut f)?,
            },
        })
    }
}

/// Check only stamped, visible names. Older documents have no name-source
/// dependency and keep their original English when the catalog changes.
pub fn name_origins_current(
    root: &Path,
    path: &Path,
    literal_names: &HashMap<String, bool>,
) -> bool {
    if literal_names.is_empty() {
        return true;
    }
    let Some(retained) = super::directory(root, path) else {
        return true;
    };
    let Some((_, receipt)) = super::read_document(root, retained, path, 32 * 1024 * 1024, None)
    else {
        return true;
    };
    receipt.spans.iter().all(|span| {
        let super::Message::LocationDay { copy } = &span.copy else {
            return true;
        };
        let (Copy::Stay { location, .. }
        | Copy::Visit { location, .. }
        | Copy::CheckIn { location, .. }) = copy.as_ref()
        else {
            return true;
        };
        let Some(key) = &location.place_key else {
            return true;
        };
        literal_names.get(key).copied()
            == Some(matches!(location.owner_name, Some(OwnerName::Literal(_))))
    })
}

#[cfg(test)]
mod tests {
    use super::super::ENGLISH;
    use super::*;

    const TOWN: &str = "Fernhollow, Oregon, United States";

    fn at(clock: &str) -> Moment<String> {
        Moment {
            month_day: None,
            clock: clock.to_owned(),
        }
    }

    fn iphone(name: Option<&str>) -> Device<String> {
        Device {
            word: DeviceWord::from_source("iphone"),
            name: name.map(str::to_owned),
        }
    }

    fn readings(area: Option<Area<String>>) -> String {
        Copy::Readings {
            area,
            first: at("01:04"),
            last: Some(at("01:20")),
            count: 3,
            approximate: false,
            device: iphone(None),
        }
        .render(ENGLISH)
    }

    fn location(area: Area<String>, cafe: bool, owner: Option<&str>) -> Location<String> {
        Location {
            area,
            landmarks: cafe.then(|| Landmarks {
                at: Some(("Corner Cafe".into(), None)),
                near: vec!["Mill Park (park)".into()],
            }),
            owner_name: owner.map(|name| OwnerName::Literal(name.into())),
            place_key: None,
        }
    }

    fn stay(location: Location<String>) -> String {
        Copy::Stay {
            location,
            count: 9,
            first: at("09:00"),
            last: at("10:30"),
            device: iphone(Some("Ada at work")),
        }
        .render(ENGLISH)
    }

    fn visit(
        location: Location<String>,
        arrival: Option<Moment<String>>,
        departure: Option<Moment<String>>,
    ) -> String {
        Copy::Visit {
            location,
            arrival,
            departure,
            device: iphone(Some("Ada at work")),
        }
        .render(ENGLISH)
    }

    fn place(line: &str) -> String {
        whereabouts(line).unwrap_or_else(|| panic!("{line}")).place
    }

    #[test]
    fn in_and_near_a_town_are_that_town_and_a_named_spot_is_its_own_place() {
        let inside = || Area::Inside(TOWN.to_owned());
        let town = place(&readings(Some(inside())));
        for same in [
            readings(Some(Area::Near(TOWN.into()))),
            stay(location(Area::Near(TOWN.into()), false, None)),
            visit(location(inside(), false, None), None, Some(at("11:00"))),
            Copy::CheckIn {
                location: location(inside(), false, None),
                time: at("12:00"),
            }
            .render(ENGLISH),
        ] {
            assert_eq!(place(&same), town, "{same}");
        }
        let cafe = place(&stay(location(inside(), true, None)));
        let home = place(&stay(location(inside(), false, Some("the mill"))));
        let others = [
            town,
            cafe,
            home.clone(),
            place(&readings(Some(Area::Inside(
                "Fernhollow, Idaho, United States".into(),
            )))),
            place(&readings(Some(Area::Inside(
                "Oregon, United States".into(),
            )))),
            place(&readings(Some(Area::NoTown(
                "Oregon, United States".into(),
            )))),
        ];
        let distinct: std::collections::BTreeSet<_> = others.iter().collect();
        assert_eq!(distinct.len(), others.len(), "{others:?}");
        // What is listed around a spot the owner named can change in a day.
        let again = stay(location(Area::Near(TOWN.into()), true, Some("the mill")));
        assert_eq!(place(&again), home);
    }

    #[test]
    fn a_name_in_other_letters_is_the_same_with_and_without_its_ascii_spelling() {
        let near = |name: &str| place(&readings(Some(Area::Near(name.into()))));
        let inside = |name: &str| place(&readings(Some(Area::Inside(name.into()))));
        assert_eq!(near("Łąkowo (Lakowo), Poland"), inside("Łąkowo, Poland"));
        // Brackets that are part of a name stay in it.
        for name in ["Milltown (East), Oregon", "Łąkowo (East), Poland"] {
            let plain = name.replace(" (East)", "");
            assert_ne!(inside(name), inside(&plain), "{name}");
        }
        assert_ne!(near("Milltown (East), Oregon"), near("Milltown, Oregon"));
    }

    #[test]
    fn an_entry_gives_its_first_time_on_the_day_and_only_readings_their_name() {
        let read = readings(Some(Area::Near(TOWN.into())));
        let read = whereabouts(&read).unwrap();
        assert_eq!((read.clock, read.read_in), ("01:04", Some(TOWN)));

        let there = || location(Area::Near(TOWN.into()), false, None);
        let yesterday = |clock| {
            Some(Moment {
                month_day: Some((2, 1)),
                clock: String::from(clock),
            })
        };
        let overnight = visit(there(), yesterday("22:10"), Some(at("08:00")));
        let overnight = whereabouts(&overnight).unwrap();
        assert_eq!((overnight.clock, overnight.read_in), ("08:00", None));
        for line in [
            visit(there(), yesterday("22:10"), yesterday("23:10")),
            visit(there(), None, None),
            readings(None),
            "a visit your iphone reported at a place you named.".to_owned(),
            format!("lunch in {TOWN}, at 01:04."),
            "a visit your iphone reported at Corner Cafe: arrived 09:00, left 10:00.".to_owned(),
        ] {
            assert!(whereabouts(&line).is_none(), "{line}");
        }
    }
}
