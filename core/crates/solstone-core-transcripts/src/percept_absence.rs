// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Absence is stronger than an empty rendered transcript: unreadable or empty
//! inputs must never turn a conditional talent skip into a completion receipt.

use solstone_core_journal_io::{
    FlatDirectoryEntry, JournalEntryKind, JournalRoot, UnmatchedEntryPolicy, paths::Segment,
};
use solstone_core_processing_record::{MediaKind, media_kind};
use std::ffi::OsStr;
use std::path::{Component, Path};

#[cfg(unix)]
use solstone_core_journal_io::{
    FlatDirectory as Directory, list_flat_directory_checked as list_checked,
    open_flat_directory_bound as open,
};
#[cfg(windows)]
use solstone_core_journal_io::{
    WindowsFlatDirectory as Directory, list_windows_flat_directory_checked as list_checked,
    open_windows_flat_directory_bound as open,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PerceptFamily {
    Screen,
    Browser,
    ProtectedVideo,
    DesktopActivity,
}

/// A file holding what the owner saw rather than heard: a screen description,
/// browser pages, window titles or a protected-video note.
pub fn is_seen_input(name: &str) -> bool {
    [
        PerceptFamily::Screen,
        PerceptFamily::Browser,
        PerceptFamily::ProtectedVideo,
        PerceptFamily::DesktopActivity,
    ]
    .into_iter()
    .any(|family| family.matches(name))
}

impl PerceptFamily {
    pub(crate) fn matches(self, name: &str) -> bool {
        use solstone_core_format::content::{
            Family, FileFormat, RawPerceptFamily, SegmentReader, segment_file_offers,
        };
        let expected = match self {
            Self::Screen => FileFormat::Raw(RawPerceptFamily::RawScreen),
            Self::Browser => FileFormat::Content(Family::Browser),
            Self::ProtectedVideo => FileFormat::Content(Family::ProtectedVideo),
            Self::DesktopActivity => FileFormat::Content(Family::DesktopActivity),
        };
        segment_file_offers(name, SegmentReader::Talents, Default::default())
            .iter()
            .any(|offer| offer.format == expected)
    }
}

fn acquire(root: &JournalRoot, relative: &Path) -> Result<Directory, String> {
    root.revalidate().map_err(|e| e.to_string())?;
    let mut parent: Option<Directory> = None;
    let mut diagnostic = root.canonical_path().to_path_buf();
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err("invalid segment path".into());
        };
        let next = match &parent {
            Some(parent) => open(parent, name, &diagnostic),
            None => open(root, name, &diagnostic),
        }
        .map_err(|e| e.to_string())?
        .ok_or("segment disappeared")?;
        parent = Some(next);
        diagnostic.push(name);
    }
    parent.ok_or("segment path is empty".into())
}

fn identity(directory: &Directory) -> solstone_core_journal_io::ObjectIdentity {
    #[cfg(unix)]
    {
        directory.identity()
    }
    #[cfg(windows)]
    {
        directory.object_identity()
    }
}

/// Establish genuine absence of all source families loaded as screen percepts.
/// Raw video also prevents absence: its Describe projection may still be owed.
/// Uses bound no-follow directories, bounded listings and a reopened path check.
pub fn screen_inputs_absent(journal: &Path, segment: &Segment) -> Result<bool, String> {
    checked_absence(journal, segment, || {})
}

fn is_screen_input_or_video(name: &str) -> bool {
    // Rendering keeps its exact names. Absence is conservative about native
    // case aliases, including Unicode capitals of the known ASCII names.
    let folded = name.to_uppercase().to_ascii_lowercase();
    [
        PerceptFamily::Screen,
        PerceptFamily::Browser,
        PerceptFamily::ProtectedVideo,
        PerceptFamily::DesktopActivity,
    ]
    .into_iter()
    .any(|family| family.matches(&folded))
        || Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .and_then(media_kind)
            == Some(MediaKind::Video)
}

fn is_strict_segment_entry(name: &OsStr) -> bool {
    name.to_str().is_none_or(is_screen_input_or_video)
}

fn inspect_segment_entries(
    entries: Vec<FlatDirectoryEntry>,
) -> Result<Vec<FlatDirectoryEntry>, String> {
    let mut relevant = Vec::new();
    for entry in entries {
        let name = entry
            .name
            .to_str()
            .ok_or("segment inventory name is not UTF-8")?;
        let matches = is_screen_input_or_video(name);
        if !matches!(
            entry.kind,
            JournalEntryKind::RegularFile | JournalEntryKind::Directory
        ) {
            return Err("segment inventory contains a nonregular entry".into());
        }
        if matches {
            relevant.push(entry);
        }
    }
    Ok(relevant)
}

fn checked_absence(
    journal: &Path,
    segment: &Segment,
    after_list: impl FnOnce(),
) -> Result<bool, String> {
    let root = JournalRoot::open(journal).map_err(|e| e.to_string())?;
    let relative = segment
        .path()
        .strip_prefix(journal)
        .map_err(|e| e.to_string())?;
    let directory = acquire(&root, relative)?;
    let entries = list_checked(
        &directory,
        1024,
        is_strict_segment_entry,
        UnmatchedEntryPolicy::InspectToleratingDisappearance,
    )
    .map_err(|e| e.to_string())?
    .ok_or("segment inventory exceeds absence budget")?;
    let relevant = inspect_segment_entries(entries)?;
    let absent = relevant.is_empty();
    after_list();
    let rebound = acquire(&root, relative)?;
    if identity(&rebound) != identity(&directory) {
        return Err("segment inventory changed during absence observation".into());
    }
    let dir_entries = list_checked(
        &directory,
        1024,
        is_strict_segment_entry,
        UnmatchedEntryPolicy::InspectToleratingDisappearance,
    )
    .map_err(|e| e.to_string())?
    .ok_or("segment inventory exceeds absence budget")?;
    let rebound_entries = list_checked(
        &rebound,
        1024,
        is_strict_segment_entry,
        UnmatchedEntryPolicy::InspectToleratingDisappearance,
    )
    .map_err(|e| e.to_string())?
    .ok_or("segment inventory exceeds absence budget")?;
    let dir_relevant = inspect_segment_entries(dir_entries)?;
    let rebound_relevant = inspect_segment_entries(rebound_entries)?;
    if dir_relevant != relevant || rebound_relevant != relevant {
        return Err("segment inventory changed during absence observation".into());
    }
    root.revalidate().map_err(|e| e.to_string())?;
    Ok(absent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn fixture() -> (tempfile::TempDir, Segment) {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(
            root.path()
                .join("chronicle")
                .join("20260101")
                .join("notes")
                .join("090000_1"),
        )
        .unwrap();
        let segment = Segment::resolve_exact(root.path(), "20260101", "notes", "090000_1")
            .unwrap()
            .unwrap();
        (root, segment)
    }

    #[test]
    fn absence_requires_no_percept_family_or_unprocessed_video() {
        let (root, segment) = fixture();
        fs::create_dir(segment.path().join("talents")).unwrap();
        for name in ["audio.jsonl", "photo.png", "audio.wav"] {
            fs::write(segment.path().join(name), "input").unwrap();
        }
        assert_eq!(screen_inputs_absent(root.path(), &segment), Ok(true));
        for name in [
            "screen.jsonl",
            "xscreen.jsonl",
            "XSCREEN.JSONL",
            "xſcreen.JSONL",
            "browser_a.jsonl",
            "BROWSER_a.JSONL",
            "x_protected_video.jsonl",
            "x_desktop_activity.jsonl",
            "raw.MP4",
            "raw.mov",
            "raw.webm",
        ] {
            let path = segment.path().join(name);
            for bytes in ["", "malformed"] {
                fs::write(&path, bytes).unwrap();
                assert_eq!(
                    screen_inputs_absent(root.path(), &segment),
                    Ok(false),
                    "{name}"
                );
            }
            fs::remove_file(&path).unwrap();
            fs::create_dir(&path).unwrap();
            assert_eq!(
                screen_inputs_absent(root.path(), &segment),
                Ok(false),
                "{name}"
            );
            fs::remove_dir(path).unwrap();
        }
    }

    #[test]
    fn absence_refuses_inventory_and_path_replacement() {
        for replace in [false, true] {
            let (root, segment) = fixture();
            let result = checked_absence(root.path(), &segment, || {
                if replace {
                    fs::rename(segment.path(), segment.path().with_file_name("old")).unwrap();
                    fs::create_dir(segment.path()).unwrap();
                } else {
                    fs::write(segment.path().join("browser_new.jsonl"), "").unwrap();
                }
            });
            assert!(result.is_err());
        }
    }

    #[test]
    #[cfg(unix)]
    fn absence_refuses_aliases_and_invalid_names() {
        use std::os::unix::{ffi::OsStrExt, fs::symlink};
        let (root, segment) = fixture();
        let path = segment.path().join("alias");
        symlink("missing", &path).unwrap();
        assert!(screen_inputs_absent(root.path(), &segment).is_err());
        fs::remove_file(path).unwrap();
        match fs::write(
            segment
                .path()
                .join(std::ffi::OsStr::from_bytes(b"invalid\xff")),
            "",
        ) {
            Ok(()) => assert!(screen_inputs_absent(root.path(), &segment).is_err()),
            // APFS stores only valid UTF-8 names and refuses this one with
            // EILSEQ, so the case cannot be set up there.
            Err(error) if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) => {}
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn absence_tolerates_benign_concurrent_segment_churn() {
        for existing in [None, Some("screen.jsonl"), Some("raw.MP4")] {
            let (root, segment) = fixture();
            let talents = segment.path().join("talents");
            fs::create_dir(&talents).unwrap();
            let events = segment.path().join("events.jsonl");
            let audio = segment.path().join("audio.jsonl");
            let lock = segment.path().join("raw.jsonl.lock");
            fs::write(&events, b"{\"event\":\"a\"}\n").unwrap();
            fs::write(&audio, b"v1").unwrap();
            fs::write(&lock, b"lock").unwrap();
            if let Some(name) = existing {
                fs::write(segment.path().join(name), b"seen").unwrap();
            }

            let seg_path = segment.path().to_path_buf();
            let mut fired = false;
            let result = checked_absence(root.path(), &segment, || {
                fired = true;
                fs::write(
                    &events,
                    b"{\"event\":\"a\"}\n{\"event\":\"talent_started\"}\n",
                )
                .unwrap();
                fs::write(talents.join("publication.json"), b"{\"ok\":true}").unwrap();
                fs::write(&audio, b"v2-longer-audio-update").unwrap();
                fs::remove_file(&lock).unwrap();
                fs::write(seg_path.join(".depict.tmp"), b"scratch").unwrap();
            });
            assert!(fired, "existing={existing:?}");
            assert_eq!(result, Ok(existing.is_none()), "existing={existing:?}");
        }
    }

    #[test]
    fn absence_refuses_adversarial_mutations_during_after_list() {
        // 1. Creating any seen-input or video file during after_list fails closed.
        for created in [
            "browser_new.jsonl",
            "screen.jsonl",
            "XSCREEN.JSONL",
            "raw.MP4",
        ] {
            let (root, segment) = fixture();
            let mut fired = false;
            let result = checked_absence(root.path(), &segment, || {
                fired = true;
                fs::write(segment.path().join(created), b"payload").unwrap();
            });
            assert!(fired, "{created}");
            assert!(result.is_err(), "{created}: {result:?}");
        }

        // 2. Deleting or modifying (different byte length) an existing seen-input fails closed.
        for modify in [false, true] {
            let (root, segment) = fixture();
            let seen = segment.path().join("screen.jsonl");
            fs::write(&seen, b"v1").unwrap();
            let mut fired = false;
            let result = checked_absence(root.path(), &segment, || {
                fired = true;
                if modify {
                    fs::write(&seen, b"v2-longer-screen-input").unwrap();
                } else {
                    fs::remove_file(&seen).unwrap();
                }
            });
            assert!(fired, "modify={modify}");
            assert!(result.is_err(), "modify={modify}: {result:?}");
        }

        // 3. Exceeding >1024 unrelated entries during after_list fails closed.
        {
            let (root, segment) = fixture();
            let mut fired = false;
            let result = checked_absence(root.path(), &segment, || {
                fired = true;
                for idx in 0..1026 {
                    fs::write(segment.path().join(format!("pad_{idx:04}.txt")), b"x").unwrap();
                }
            });
            assert!(fired);
            assert!(result.is_err());
        }

        // 4. Planting a symlink or non-UTF-8 entry during after_list fails closed (Unix).
        #[cfg(unix)]
        {
            use std::os::unix::{ffi::OsStrExt, fs::symlink};
            let (root, segment) = fixture();
            let mut fired = false;
            let result = checked_absence(root.path(), &segment, || {
                fired = true;
                symlink("missing", segment.path().join("alias")).unwrap();
            });
            assert!(fired);
            assert!(result.is_err());

            let (root, segment) = fixture();
            let mut fired = false;
            let mut skipped_apfs = false;
            let result = checked_absence(root.path(), &segment, || {
                fired = true;
                match fs::write(segment.path().join(OsStr::from_bytes(b"invalid\xff")), b"x") {
                    Ok(()) => {}
                    Err(error) if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) => {
                        skipped_apfs = true;
                    }
                    Err(error) => panic!("{error}"),
                }
            });
            assert!(fired);
            if !skipped_apfs {
                assert!(result.is_err());
            }
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(windows)]
mod windows_reparse_tests {
    use std::fs;
    use std::process::Command;

    use super::*;

    fn fixture() -> (tempfile::TempDir, Segment) {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(
            root.path()
                .join("chronicle")
                .join("20260101")
                .join("notes")
                .join("090000_1"),
        )
        .unwrap();
        let segment = Segment::resolve_exact(root.path(), "20260101", "notes", "090000_1")
            .unwrap()
            .unwrap();
        (root, segment)
    }

    fn create_directory_junction(link: &Path, target: &Path) {
        let output = Command::new("cmd")
            .args(["/d", "/c", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .expect("launch cmd.exe for directory junction fixture");
        assert!(
            output.status.success(),
            "create directory junction {} -> {}: status={} stdout={} stderr={}",
            link.display(),
            target.display(),
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }

    #[test]
    fn absence_refuses_surviving_and_concurrent_windows_directory_junction() {
        // 1. Surviving directory junction on pass 1 fails closed.
        let (root, segment) = fixture();
        let target = root.path().join("outside");
        fs::create_dir(&target).unwrap();
        let alias = segment.path().join("alias");
        create_directory_junction(&alias, &target);
        assert!(screen_inputs_absent(root.path(), &segment).is_err());

        // 2. Directory junction planted during after_list fails closed on pass 2.
        fs::remove_dir(&alias).unwrap();
        let mut fired = false;
        let result = checked_absence(root.path(), &segment, || {
            fired = true;
            create_directory_junction(&alias, &target);
        });
        assert!(fired);
        assert!(result.is_err());
    }
}
