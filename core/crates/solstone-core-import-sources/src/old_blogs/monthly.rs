// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::{Blog, Entry, Node, invalid, markup};
use std::collections::BTreeMap;
use std::io::{self, Read};

const FIELDS: &[&str] = &[
    "itemid",
    "eventtime",
    "logtime",
    "subject",
    "event",
    "security",
    "allowmask",
    "current_music",
    "current_mood",
];

fn add(blog: &mut Blog, mut fields: BTreeMap<String, String>) -> io::Result<()> {
    let mut take = |key: &str| fields.remove(key).unwrap_or_default();
    let (media, body) = markup::media_and_text(&take("event"))?;
    let entry = Entry {
        id: take("itemid"),
        kind: "post".into(),
        local_date: take("eventtime").replace(' ', "T"),
        title: take("subject"),
        body,
        media,
        status: take("security"),
        fields,
        ..Entry::default()
    };
    blog.push(entry)
}

pub(super) fn read(blog: &mut Blog, node: Node) -> io::Result<()> {
    if node.name != "entry" {
        return Ok(());
    }
    if node
        .children
        .iter()
        .any(|n| matches!(n.name.as_str(), "comment" | "taglist"))
    {
        return Err(invalid("converted journal dump is not a monthly export"));
    }
    let fields: BTreeMap<_, _> = node
        .children
        .into_iter()
        .filter(|n| FIELDS.contains(&n.name.as_str()))
        .map(|n| (n.name, n.text))
        .collect();
    if fields.contains_key("eventtime") && fields.contains_key("event") {
        blog.recognized = true;
    }
    add(blog, fields)
}

pub(super) fn csv(reader: impl Read) -> io::Result<Blog> {
    let mut parser = csv::ReaderBuilder::new().from_reader(reader);
    let headers = parser.headers().map_err(invalid)?.clone();
    if !headers.iter().all(|h| FIELDS.contains(&h))
        || !["itemid", "eventtime", "event"]
            .iter()
            .all(|key| headers.iter().filter(|h| h == key).count() == 1)
    {
        return Err(invalid("unrecognized monthly CSV header"));
    }
    let mut blog = Blog {
        platform: "livejournal",
        recognized: true,
        ..Blog::default()
    };
    for row in parser.records() {
        let row = row.map_err(invalid)?;
        if row.as_slice().len() > 8 * 1024 * 1024 {
            return Err(invalid("oversized monthly CSV entry"));
        }
        add(
            &mut blog,
            headers
                .iter()
                .zip(row.iter())
                .map(|(h, v)| (h.to_owned(), v.to_owned()))
                .collect(),
        )?;
    }
    Ok(blog)
}
