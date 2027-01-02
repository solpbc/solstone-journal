// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The text that lies in a folder that was taken out, when something is
//! missing from it. It's read years later, maybe without a journal, so every
//! sentence stands alone.

use std::io::{self, Write};

use jiff::Timestamp;
use jiff::tz::TimeZone;
use solstone_core_bundles::{Behind, MissingOne, NotIn, NotOut, Told, What, Words};
use solstone_core_window_catalog::{figure, packaged_locale, strings, text};

/// From the journal's messages.
pub(crate) struct Catalog;

type Belongs = fn(&MissingOne) -> bool;

/// Each part of it, in this order, and what belongs there.
const PARTS: [(&str, Belongs); 9] = [
    ("journal.window.archive.text.why.damaged", |one| {
        one.why == NotOut::Damaged
    }),
    ("journal.window.archive.text.why.not.saved", |one| {
        one.why == NotOut::NotSaved && one.what != What::Folder
    }),
    ("journal.window.archive.text.why.never.opened", |one| {
        one.why == NotOut::NotSaved && one.what == What::Folder
    }),
    ("journal.window.archive.text.why.place.gone", |one| {
        one.why == NotOut::PlaceGone
    }),
    ("journal.window.archive.text.why.in.trash", |one| {
        one.why == NotOut::InTrash
    }),
    ("journal.window.archive.text.why.too.large", |one| {
        one.why == NotOut::TooLargeThere
    }),
    ("journal.window.archive.text.why.cannot.write", |one| {
        one.why == NotOut::CannotWriteThere
    }),
    ("journal.window.archive.text.why.no.links", |one| {
        one.why == NotOut::NoLinksThere
    }),
    ("journal.window.archive.text.why.ended.early", |one| {
        one.why == NotOut::EndedEarly
    }),
];

impl Words for Catalog {
    fn write(&self, told: &Told<'_>, to: &mut dyn Write) -> io::Result<()> {
        let locale = packaged_locale(Some(told.locale));
        let number = |count: u64| figure(locale, &grouped(count));
        let of = |id, out: u64, all: u64| {
            strings(locale, id, [("out", &number(out)), ("all", &number(all))])
        };
        let count = |id, count: u64| strings(locale, id, [("count", &number(count))]);
        let title = "journal.window.archive.text.title";
        writeln!(to, "{}\n", strings(locale, title, [("name", told.name)]))?;
        let date = date(told.at, locale);
        let copy = "journal.window.archive.text.copy";
        writeln!(to, "{}", strings(locale, copy, [("date", &date)]))?;
        let missing = told.missing;
        if told.is_many {
            let id = "journal.window.archive.text.bundles";
            let line = of(id, told.bundles, told.of_bundles);
            writeln!(to, "{line}")?;
            if missing.files > 0 {
                let id = "journal.window.archive.text.bundles.files";
                writeln!(to, "{}", count(id, missing.files))?;
            }
        } else {
            let line = of("journal.window.archive.text.files", told.files, told.of);
            writeln!(to, "{line}")?;
            if missing.files > 0 {
                let id = "journal.window.archive.text.files.missing";
                writeln!(to, "{}", count(id, missing.files))?;
            }
        }
        for (id, number) in [
            (
                "journal.window.archive.text.folders.missing",
                missing.folders,
            ),
            ("journal.window.archive.text.links.missing", missing.links),
        ] {
            if number > 0 {
                writeln!(to, "{}", count(id, number))?;
            }
        }
        if !told.not_in.is_empty() {
            let id = "journal.window.archive.text.behind";
            writeln!(to, "\n{}", text(locale, id))?;
            for one in told.not_in {
                writeln!(to, "  {}", behind(one, locale))?;
            }
        }
        for (id, is_in) in PARTS {
            let mut is_first = true;
            for one in told.missing()? {
                let one = one?;
                if !is_in(&one) {
                    continue;
                }
                if std::mem::take(&mut is_first) {
                    writeln!(to, "\n{}", text(locale, id))?;
                }
                writeln!(to, "  {}", path(one.bundle.as_deref(), &one.path))?;
            }
        }
        let from = "journal.window.archive.text.from";
        writeln!(to, "\n{}", text(locale, from))?;
        let mut is_first = true;
        for one in told.renamed()? {
            let one = one?;
            if std::mem::take(&mut is_first) {
                let id = "journal.window.archive.text.renamed";
                writeln!(to, "\n{}", text(locale, id))?;
            }
            let was = path(one.bundle.as_deref(), &one.path);
            let args = [("path", was.as_str()), ("now", &on_a_line(&one.now))];
            let id = "journal.window.archive.text.renamed.one";
            writeln!(to, "  {}", strings(locale, id, args))?;
        }
        Ok(())
    }
}

fn behind(one: &NotIn, locale: &str) -> String {
    let name = on_a_line(&one.name);
    let id = match (one.why, &one.place) {
        (Behind::OnItsWay, _) => "journal.window.archive.text.behind.on.its.way",
        (Behind::Damaged, _) => "journal.window.archive.text.behind.damaged",
        (Behind::InTrash, _) => "journal.window.archive.text.behind.in.trash",
        (Behind::NoList, place) => {
            let drive = place.as_deref().map(on_a_line).unwrap_or_default();
            let id = "journal.window.archive.text.behind.no.list";
            return strings(locale, id, [("drive", &drive)]);
        }
        (Behind::OnlyOnLost, place) => {
            let drive = place.as_deref().map(on_a_line).unwrap_or_default();
            return strings(
                locale,
                "journal.window.archive.text.behind.only.on.lost",
                [("name", &name), ("drive", &drive)],
            );
        }
    };
    strings(locale, id, [("name", &name)])
}

fn path(bundle: Option<&str>, path: &str) -> String {
    match bundle {
        Some(bundle) => on_a_line(&format!("{bundle}/{path}")),
        None => on_a_line(path),
    }
}

/// A name can have anything in it, also the end of a line.
fn on_a_line(name: &str) -> String {
    name.replace(char::is_control, "\u{fffd}")
}

fn grouped(count: u64) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (at, digit) in digits.char_indices() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// The day it began, as this computer has it.
fn date(at: &str, locale: &str) -> String {
    const MONTHS: [&str; 12] = [
        "journal.window.shared.date.nav.months.label.january",
        "journal.window.shared.date.nav.months.label.february",
        "journal.window.shared.date.nav.months.label.march",
        "journal.window.shared.date.nav.months.label.april",
        "journal.window.shared.date.nav.months.label.may",
        "journal.window.shared.date.nav.months.label.june",
        "journal.window.shared.date.nav.months.label.july",
        "journal.window.shared.date.nav.months.label.august",
        "journal.window.shared.date.nav.months.label.september",
        "journal.window.shared.date.nav.months.label.october",
        "journal.window.shared.date.nav.months.label.november",
        "journal.window.shared.date.nav.months.label.december",
    ];
    let at = at.parse().unwrap_or_else(|_| Timestamp::now());
    let day = TimeZone::system().to_datetime(at).date();
    let month = usize::try_from(day.month() - 1).unwrap_or_default();
    strings(
        locale,
        "journal.window.body.date.full",
        [
            ("month", &text(locale, MONTHS[month]).to_lowercase()),
            ("day", &day.day().to_string()),
            ("year", &day.year().to_string()),
        ],
    )
}
