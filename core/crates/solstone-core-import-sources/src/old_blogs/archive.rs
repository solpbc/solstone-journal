// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::plan::Planner;
use super::review::Selection;
use super::{MAX_EXPORT_BYTES, invalid, read_file, read_xml, tumblr};
use crate::nofollow_open::open_regular_file;
use crate::takeout::keep::{Attachment, MAX_ATTACHMENT, Media};
use crate::takeout::plan::{PlannedAsset, ProductPlan};
use crate::takeout::{Archive, Member};
use jiff::{civil::Date, tz::TimeZone};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;
use zip::ZipArchive;

fn feeds(archive: &Archive) -> Vec<(String, Member)> {
    archive
        .members("Blogger")
        .into_iter()
        .flatten()
        .filter_map(|(name, member)| {
            let group = name.strip_prefix("Blogs/")?.strip_suffix("/feed.atom")?;
            (!group.is_empty() && !group.contains('/')).then(|| (group.to_owned(), member.clone()))
        })
        .collect()
}
pub fn claims_blogger(archive: &mut Archive) -> bool {
    feeds(archive).into_iter().any(|(_, m)| {
        archive
            .read(&m, MAX_EXPORT_BYTES)
            .ok()
            .and_then(|b| read_xml(&b[..]).ok())
            .is_some_and(|b| b.platform == "blogger" && !b.entries.is_empty())
    })
}

fn asset(file: &str, member: &Member, bytes: &[u8]) -> Option<Attachment> {
    let media = if image::guess_format(bytes).is_ok() {
        Media::Image
    } else if (bytes.starts_with(b"ID3")
        || bytes.starts_with(b"OggS")
        || bytes.starts_with(b"fLaC")
        || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE"))
        || bytes.get(4..8) == Some(b"ftyp"))
        && file.rsplit_once('.').is_some_and(|(_, ext)| {
            ["mp3", "ogg", "flac", "wav", "m4a"].contains(&ext.to_ascii_lowercase().as_str())
        })
    {
        Media::Audio
    } else {
        return None;
    };
    Some(Attachment {
        file_name: file.rsplit('/').next()?.to_owned(),
        member: member.clone(),
        digest: format!("{:x}", Sha256::digest(bytes)),
        media,
    })
}

/// The only eligible local bytes are under this product's own media directory.
/// A link carrying an external host remains a link, even if a basename matches.
pub(super) fn tumblr_file(reference: &str) -> Option<&str> {
    let path = reference
        .strip_prefix("../../")
        .or_else(|| reference.strip_prefix("../"))
        .unwrap_or(reference);
    let leaf = path.strip_prefix("media/")?;
    if leaf.is_empty() || leaf.contains(['/', '\\', '\0', '?', '#']) || matches!(leaf, "." | "..") {
        return None;
    }
    Some(path)
}

pub fn plan_blogger_group(
    archive: &mut Archive,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
) -> io::Result<ProductPlan> {
    let feeds = feeds(archive);
    let mut planner = Planner::new(journal, selection, zone, today)?;
    if super::review::option(
        &mut planner.plan,
        selection,
        "blog_product",
        "Blogger".into(),
        &["yes", "no"],
    )? == "no"
    {
        return planner.finish();
    }
    let members = archive.members("Blogger").cloned().unwrap_or_default();
    let mut budget = MAX_EXPORT_BYTES;
    let mut groups = BTreeSet::new();
    for (name, member) in &feeds {
        let data = archive.read(member, budget.min(MAX_EXPORT_BYTES))?;
        budget -= data.len() as u64;
        let blog = match read_xml(&data[..]) {
            Ok(b) if b.platform == "blogger" && !b.entries.is_empty() => b,
            _ => {
                planner.omit(name, 1);
                continue;
            }
        };
        if !blog.id.is_empty() && !groups.insert(blog.id.trim_end_matches(".archive").to_owned()) {
            return Err(invalid("more than one Blogger feed names the same blog"));
        }
        let base = format!("Blogs/{name}/");
        let mut cache = BTreeMap::new();
        planner.add(blog, name, feeds.len() > 1, |reference| {
            let relative = reference.strip_prefix("./").unwrap_or(reference);
            if relative.contains([':', '\\', '\0', '?', '#'])
                || relative.split('/').any(|s| matches!(s, "" | "." | ".."))
            {
                return Ok(None);
            }
            let path = format!("{base}{relative}");
            let Some(member) = members.get(&path) else {
                return Ok(None);
            };
            if !cache.contains_key(&path) {
                let bytes = archive.read(member, MAX_ATTACHMENT)?;
                cache.insert(path.clone(), asset(&path, member, &bytes));
            }
            Ok(cache.get(&path).cloned().flatten())
        })?;
    }
    planner.finish()
}

pub type AssetReader = Box<dyn FnMut(&PlannedAsset) -> io::Result<Vec<u8>>>;
pub fn plan_standalone(
    path: &Path,
    journal: &Path,
    selection: &Selection,
    zone: &TimeZone,
    today: Date,
) -> io::Result<(Vec<ProductPlan>, AssetReader)> {
    let blog = read_file(path)?;
    let mut planner = Planner::new(journal, selection, zone, today)?;
    let platform = blog.platform;
    if platform != "tumblr" {
        planner.add(blog, platform, false, |_| Ok(None))?;
        return Ok((
            vec![planner.finish()?],
            Box::new(|_| Err(invalid("blog export has no local attachment"))),
        ));
    }
    let (mut zip, members) =
        tumblr::names(ZipArchive::new(open_regular_file(path)?).map_err(invalid)?)?;
    let mut cache = BTreeMap::new();
    let mut remaining = 4 * 1024 * 1024 * 1024u64;
    planner.add(blog, platform, false, |reference| {
        let Some(path) = tumblr_file(reference) else {
            return Ok(None);
        };
        let Some(index) = members.get(path) else {
            return Ok(None);
        };
        if !cache.contains_key(path) {
            let bytes = tumblr::bytes(&mut zip, *index, remaining.min(MAX_ATTACHMENT))?;
            remaining -= bytes.len() as u64;
            cache.insert(
                path.to_owned(),
                asset(
                    path,
                    &Member::from_index(*index, bytes.len() as u64),
                    &bytes,
                ),
            );
        }
        Ok(cache.get(path).cloned().flatten())
    })?;
    let reader = move |a: &PlannedAsset| {
        let bytes = tumblr::bytes(&mut zip, a.member.index(), MAX_ATTACHMENT)?;
        if bytes.len() as u64 != a.member.size
            || format!("{:x}", Sha256::digest(&bytes)) != a.digest
        {
            return Err(invalid("reviewed Tumblr attachment changed"));
        }
        Ok(bytes)
    };
    Ok((vec![planner.finish()?], Box::new(reader)))
}
