// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::nofollow_open::open_regular_file;
use serde::Deserializer;
use serde::de::{DeserializeSeed, Error as _, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek};
use std::path::{Component, Path};
use zip::ZipArchive;

const MANIFEST_LIMIT: u64 = 128 << 20;
pub(super) const ENTRY_LIMIT: usize = 4 << 20;
const MAX_EXPANDED: u64 = 4 << 30;
const MAX_FILES: usize = 50_000;
fn smaller() -> String {
    super::message("journal.window.import.day.one.size")
}
pub(super) type Archive = ZipArchive<File>;

pub(super) fn open(path: &Path) -> Result<(Archive, Vec<String>), String> {
    let f = open_regular_file(path).map_err(|e| e.to_string())?;
    let zip = ZipArchive::new(f).map_err(|e| e.to_string())?;
    if zip.len() > MAX_FILES {
        return Err(smaller());
    }
    let (mut zip, names) = crate::zip_names::prove_open_zip(zip).map_err(|e| e.to_string())?;
    let mut seen = HashSet::new();
    let mut total = 0_u64;
    for name in &names {
        let f = zip.by_name(name).map_err(|e| e.to_string())?;
        if name.contains(['\\', ':', '\0'])
            || Path::new(name)
                .components()
                .any(|c| !matches!(c, Component::Normal(_)))
            || f.is_symlink()
            || !seen.insert(name.to_lowercase())
        {
            return Err(super::message("journal.window.import.day.one.files"));
        }
        total = total.checked_add(f.size()).ok_or_else(smaller)?;
        if total > MAX_EXPANDED {
            return Err(smaller());
        }
    }
    Ok((zip, names))
}

pub(super) fn manifest_name(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".json")
        && !name
            .split('/')
            .any(|p| p.starts_with('.') || p == "__MACOSX" || media_dir(p))
}
fn media_dir(s: &str) -> bool {
    matches!(
        s,
        "photos" | "audios" | "videos" | "pdfs" | "related" | "attachments"
    )
}
pub(super) fn assets(names: &[String]) -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::<_, Vec<_>>::new();
    for name in names {
        let path = Path::new(name);
        if path
            .parent()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .is_some_and(media_dir)
            && let Some(stem) = path.file_stem().and_then(|p| p.to_str())
        {
            out.entry(stem.to_ascii_lowercase())
                .or_default()
                .push(name.clone());
        }
    }
    out
}

/// Decode each entry before moving on. Large journals spill their identity index to
/// temporary storage; no vector proportional to the manifest's JSON size is needed.
struct Entries<'a, F>(&'a mut F);
impl<'de, F: FnMut(Value) -> Result<(), String>> DeserializeSeed<'de> for Entries<'_, F> {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}
impl<'de, F: FnMut(Value) -> Result<(), String>> Visitor<'de> for Entries<'_, F> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("an array of entries")
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<(), A::Error> {
        while let Some(entry) = seq.next_element::<Value>()? {
            (self.0)(entry).map_err(A::Error::custom)?;
        }
        Ok(())
    }
}
struct Envelope<'a, F>(&'a mut F);
impl<'de, F: FnMut(Value) -> Result<(), String>> Visitor<'de> for Envelope<'_, F> {
    type Value = (Option<String>, bool);
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a Day One journal")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
        let mut version = None;
        let mut entries = false;
        while let Some(key) = m.next_key::<String>()? {
            match key.as_str() {
                "metadata" => {
                    let meta: Value = m.next_value()?;
                    version = meta["version"].as_str().map(str::to_owned);
                }
                "entries" if !entries => {
                    m.next_value_seed(Entries(self.0))?;
                    entries = true;
                }
                "entries" => return Err(A::Error::custom("duplicate entries field")),
                _ => {
                    m.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok((version, entries))
    }
}

pub(super) fn manifest<F: FnMut(Value) -> Result<(), String>>(
    zip: &mut Archive,
    name: &str,
    mut visit: F,
) -> Result<(Option<String>, bool), String> {
    let member = zip.by_name(name).map_err(|e| e.to_string())?;
    if member.size() > MANIFEST_LIMIT {
        return Err(smaller());
    }
    let mut reader = std::io::BufReader::new(member.take(MANIFEST_LIMIT + 1));
    let mut de = serde_json::Deserializer::from_reader(&mut reader);
    // Keep source/resource errors from the visitor. Syntax failures belong to
    // the export as a whole; parser positions and field names are diagnostics.
    let mut source_error = None;
    let result = (&mut de)
        .deserialize_map(Envelope(&mut |value| {
            visit(value).inspect_err(|e| source_error = Some(e.clone()))
        }))
        .and_then(|result| de.end().map(|()| result))
        .map_err(|_| {
            source_error.unwrap_or_else(|| super::message("journal.window.import.day.one.invalid"))
        })?;
    Ok(result)
}

pub(super) fn evidence(v: &Value) -> bool {
    v["uuid"].is_string()
        && v.get("creationDate").is_some()
        && [
            "richText",
            "creationDevice",
            "creationOSName",
            "isAllDay",
            "isPinned",
            "editingTime",
            "starred",
            "photos",
        ]
        .iter()
        .any(|k| v.get(k).is_some())
}

pub fn claims_path(path: &Path) -> bool {
    let Ok((mut zip, names)) = open(path) else {
        return false;
    };
    for name in names.iter().filter(|n| manifest_name(n)) {
        let Ok(file) = zip.by_name(name) else {
            continue;
        };
        let size = file.size();
        let probe_limit = (ENTRY_LIMIT as u64) * 2;
        let reader = std::io::BufReader::new(file.take(probe_limit));
        let mut de = serde_json::Deserializer::from_reader(reader);
        let mut witnessed = false;
        let decoded = (&mut de).deserialize_map(Envelope(&mut |v| {
            witnessed |= evidence(&v);
            if witnessed && size > probe_limit {
                return Err(String::new());
            }
            Ok(())
        }));
        if witnessed
            && (decoded.is_ok_and(|(version, entries)| version.is_some() && entries)
                || size > probe_limit)
        {
            return true;
        }
    }
    false
}

/// Hash the same decompressed bytes at review and import. A review discards
/// the stream, while the installer supplies an output buffer for one attachment.
pub(super) fn verified_media<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    name: &str,
    expected_md5: &str,
    limit: u64,
    mut output: impl std::io::Write,
) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut file = zip.by_name(name).map_err(|e| e.to_string())?;
    if file.size() > limit {
        return Err(smaller());
    }
    let mut read = 0_u64;
    let mut md5 = md5::Context::new();
    let mut sha = Sha256::new();
    let mut buf = [0_u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        read += n as u64;
        if read > limit {
            return Err(smaller());
        }
        md5.consume(&buf[..n]);
        sha.update(&buf[..n]);
        output.write_all(&buf[..n]).map_err(|e| e.to_string())?;
    }
    if read != file.size() || format!("{:x}", md5.finalize()) != expected_md5 {
        return Err(super::message("journal.window.import.day.one.verify"));
    }
    Ok(format!("{:x}", sha.finalize()))
}
