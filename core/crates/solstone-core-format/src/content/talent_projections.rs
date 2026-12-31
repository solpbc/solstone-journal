// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Component, Path};

use crate::agent_memory::{Coordinate, Origin, SourceKey, validate_coordinate, validate_origin};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TalentTextProjection {
    pub key: String,
    pub stem: String,
    pub relative_path: String,
    pub text: String,
    pub sources: Vec<ConsumedOriginal>,
}

/// One trusted original consumed by a talent derivative.
#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct ConsumedOriginal {
    pub coordinate: Coordinate,
    pub origin: Origin,
}

/// One note as it is on disk. Its words and what it was made from are read
/// apart, so damage to one note, or only to its sources, doesn't cost another.
#[derive(Debug)]
pub struct TalentNote {
    pub key: String,
    pub stem: String,
    pub relative_path: String,
    pub text: io::Result<String>,
    sources: io::Result<Vec<ConsumedOriginal>>,
}

impl TalentNote {
    /// The note with everything it was made from, or what was damaged. A reader
    /// that passes a note on has to be able to say where it came from.
    fn accounted_for(self) -> io::Result<TalentTextProjection> {
        Ok(TalentTextProjection {
            key: self.key,
            stem: self.stem,
            relative_path: self.relative_path,
            text: self.text?,
            sources: self.sources?,
        })
    }
}

/// Return one text projection per Markdown talent companion under `talents_dir`,
/// or an error when any one of them can't be read or accounted for.
///
/// JSON talent artifacts and any sibling `shape.json` sidecar (valid or
/// malformed) are ignored so segment tabs and talent `load.talents` assembly
/// keep reading the Markdown companions (`activity.md`, `sense.md`, `topics.md`,
/// `objects.md`, `screen_text.md`) verbatim, alongside their `.md.sources.json`
/// provenance sidecars.
pub fn project_talent_markdown(
    talents_dir: &Path,
    stem_filter: Option<&dyn Fn(&str) -> bool>,
) -> io::Result<Vec<TalentTextProjection>> {
    read_talent_notes(talents_dir, stem_filter)?
        .into_iter()
        .map(TalentNote::accounted_for)
        .collect()
}

/// The same companions for a reader that shows them to their owner: every note,
/// each with its own outcome.
pub fn read_talent_notes(
    talents_dir: &Path,
    stem_filter: Option<&dyn Fn(&str) -> bool>,
) -> io::Result<Vec<TalentNote>> {
    if !talents_dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut keys = BTreeSet::new();
    collect_keys(talents_dir, talents_dir, &mut keys)?;

    let mut notes = Vec::new();
    for key in keys {
        let stem = key
            .rsplit('/')
            .next()
            .expect("nonempty talent projection key");
        if stem_filter.is_some_and(|filter| !filter(stem)) {
            continue;
        }
        notes.extend(read_note(talents_dir, &key, stem));
    }
    Ok(notes)
}

/// `None` for a note with nothing in it.
fn read_note(talents_dir: &Path, key: &str, stem: &str) -> Option<TalentNote> {
    let md_path = talents_dir.join(format!("{key}.md"));
    if !md_path.is_file() {
        return None;
    }
    let text = fs::read_to_string(&md_path).map(|text| text.trim().to_string());
    if text.as_ref().is_ok_and(String::is_empty) {
        return None;
    }
    Some(TalentNote {
        key: key.to_string(),
        stem: stem.to_string(),
        relative_path: format!("{key}.md"),
        text,
        sources: read_sources(&md_path),
    })
}

fn read_sources(output_path: &Path) -> io::Result<Vec<ConsumedOriginal>> {
    let mut sidecar_name = output_path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing output filename"))?
        .to_os_string();
    sidecar_name.push(".sources.json");
    let sidecar = output_path.with_file_name(sidecar_name);
    let metadata = match fs::symlink_metadata(&sidecar) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "talent source sidecar is not a regular file",
        ));
    }
    let sources: Vec<ConsumedOriginal> = serde_json::from_slice(&fs::read(sidecar)?)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    for source in &sources {
        let source_key = SourceKey::parse(source.origin.source_key.as_str().to_owned())
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        validate_coordinate(&source.coordinate, &source_key)
            .and_then(|()| validate_origin(&source.origin, &source_key))
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if source.origin.coordinate(source.coordinate.day.clone()) != source.coordinate {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "talent source sidecar origin does not match coordinate",
            ));
        }
    }
    Ok(sources)
}

fn collect_keys(root: &Path, directory: &Path, keys: &mut BTreeSet<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            collect_keys(root, &path, keys)?;
            continue;
        }
        let markdown = path.extension().and_then(|suffix| suffix.to_str()) == Some("md");
        if !file_type.is_file() || !markdown {
            continue;
        }

        let relative = path
            .strip_prefix(root)
            .expect("walked talent file must be rooted under talents directory")
            .with_extension("");
        keys.insert(posix_relative_path(&relative)?);
    }
    Ok(())
}

fn posix_relative_path(path: &Path) -> io::Result<String> {
    path.components()
        .map(|component| match component {
            Component::Normal(part) => part.to_str().map(str::to_string).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("talent projection path is not UTF-8: {}", path.display()),
                )
            }),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("talent projection path is not relative: {}", path.display()),
            )),
        })
        .collect::<io::Result<Vec<_>>>()
        .map(|parts| parts.join("/"))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::test_support::reserve_temp_path;

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = reserve_temp_path(&format!("solstone-core-format-{name}"));
            fs::create_dir_all(&path).expect("create temporary directory");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn write(path: &Path, text: impl AsRef<[u8]>) {
        fs::create_dir_all(path.parent().expect("file parent")).expect("create file parent");
        fs::write(path, text).expect("write fixture file");
    }

    const SCREEN_SENSE_OBJECT: &str = r#"{"narrative":"09:00 Alice discussed the repo.","content_type":"meeting","activity_summary":"Reviewed launch.","entities":[{"type":"Person","name":"Alice","role":"attendee","context":"Visible"}]}"#;

    fn original(identity: &str, segment: &str) -> ConsumedOriginal {
        use crate::agent_memory::OriginKind;

        let source_key = SourceKey::from_verified_id(identity);
        let origin = Origin {
            kind: OriginKind::AgentMemory,
            stream: format!("agent-memory-{}", source_key.component()),
            source_key,
            creation_label: identity.to_owned(),
            created_at: "2026-08-04T12:00:00Z".parse().unwrap(),
            segment: segment.to_owned(),
            key: None,
        };
        ConsumedOriginal {
            coordinate: origin.coordinate("20260804"),
            origin,
        }
    }

    fn sources_json(sources: &[ConsumedOriginal]) -> String {
        serde_json::to_string(sources).unwrap()
    }

    #[test]
    fn project_talent_markdown_reads_sources_filters_before_reading_and_ignores_json() {
        let temporary = TempDir::new("talent-markdown-only");
        let talents_dir = temporary
            .path
            .join("chronicle/20260804/workstation/120000_60/talents");
        assert!(
            project_talent_markdown(&talents_dir, None)
                .expect("missing talents dir returns empty")
                .is_empty()
        );

        let expected_source = original("source-a", "120000_1");
        write(&talents_dir.join("sub/note.md"), "  Kept note.  \n");
        write(
            &talents_dir.join("sub/note.md.sources.json"),
            sources_json(std::slice::from_ref(&expected_source)),
        );
        write(&talents_dir.join("sub/note.json"), [0xff]);
        write(&talents_dir.join("sub/note.json.sources.json"), "not-json");
        write(&talents_dir.join("blank.md"), "   \n\t\n");
        write(&talents_dir.join("excluded.md"), [0xff]);
        write(&talents_dir.join("excluded.md.sources.json"), "not-json");
        write(&talents_dir.join("sense.json"), SCREEN_SENSE_OBJECT);
        write(
            &talents_dir.join("shape.json"),
            r#"{"sense.json":"Sense","sub/note.json":"Sense"}"#,
        );

        let keep = |stem: &str| stem != "excluded";
        let projections = project_talent_markdown(&talents_dir, Some(&keep))
            .expect("markdown projection ignores JSON, shape.json, and excluded stems");
        assert_eq!(
            projections,
            vec![TalentTextProjection {
                key: "sub/note".to_owned(),
                stem: "note".to_owned(),
                relative_path: "sub/note.md".to_owned(),
                text: "Kept note.".to_owned(),
                sources: vec![expected_source],
            }]
        );
    }

    #[test]
    fn json_and_prose_never_replace_a_markdown_companion_or_its_sources() {
        let temporary = TempDir::new("talent-markdown-companions");
        let talents_dir = temporary
            .path
            .join("chronicle/20260804/workstation/120000_60/talents");
        let consumed = original("source-a", "120000_1");
        // The forged original is written everywhere except a `.md.sources.json`.
        let forged = sources_json(&[original("forged", "120001_1")]);
        write(&talents_dir.join("sense.md"), &forged);
        write(
            &talents_dir.join("sense.md.sources.json"),
            sources_json(std::slice::from_ref(&consumed)),
        );
        write(&talents_dir.join("sense.json"), SCREEN_SENSE_OBJECT);
        write(&talents_dir.join("sense.json.sources.json"), &forged);
        write(&talents_dir.join("screen.md"), &forged);
        write(&talents_dir.join("screen.json"), "[]");

        for shape in [r#"{"sense.json":"Sense","screen.json":"Screen"}"#, "[]"] {
            write(&talents_dir.join("shape.json"), shape);
            let projections = project_talent_markdown(&talents_dir, None)
                .expect("read Markdown beside JSON artifacts");
            let read = projections
                .iter()
                .map(|projection| {
                    (
                        projection.relative_path.as_str(),
                        projection.text.as_str(),
                        projection.sources.as_slice(),
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(
                read,
                [
                    ("screen.md", forged.as_str(), &[][..]),
                    ("sense.md", forged.as_str(), std::slice::from_ref(&consumed)),
                ],
                "{shape}"
            );
        }
    }

    #[test]
    fn invalid_source_metadata_fails_the_whole_read() {
        let temporary = TempDir::new("talent-invalid-sources");
        let talents_dir = temporary.path.join("talents");
        let sidecar = talents_dir.join("note.md.sources.json");
        let good = original("source-a", "120000_1");
        write(&talents_dir.join("other.md"), "a good note");
        write(&talents_dir.join("note.md"), "a note");
        let fails = |label: &str| {
            let error = project_talent_markdown(&talents_dir, None).expect_err(label);
            assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{label}: {error}");
        };

        write(&sidecar, "not-json");
        fails("not JSON");

        // Both halves are valid on their own and share a source.
        let mut mismatched = good.clone();
        mismatched.origin.segment = "120001_1".to_owned();
        write(&sidecar, sources_json(&[good.clone(), mismatched]));
        fails("origin and coordinate name different originals");

        fs::remove_file(&sidecar).unwrap();
        fs::create_dir(&sidecar).unwrap();
        fails("a directory");
        fs::remove_dir(&sidecar).unwrap();

        #[cfg(unix)]
        {
            let elsewhere = temporary.path.join("valid.json");
            write(&elsewhere, sources_json(std::slice::from_ref(&good)));
            std::os::unix::fs::symlink(&elsewhere, &sidecar).unwrap();
            fails("a symlink to a valid file");
            fs::remove_file(&sidecar).unwrap();
        }

        write(&sidecar, sources_json(std::slice::from_ref(&good)));
        let projections = project_talent_markdown(&talents_dir, None).expect("valid metadata");
        assert_eq!(projections[0].sources, [good]);
    }
}
