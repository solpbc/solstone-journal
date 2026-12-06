// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Overlap and normalization helpers for journal folders.
//!
//! Pure safe `std` Rust so `solstone-core`, `solstone-core-setup`, and
//! `solstone-core-journal-app` share one definition across Linux, macOS,
//! Windows, and embedded targets.

use std::ffi::OsString;
use std::io;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
enum PathFlavor {
    WindowsDrive(char),
    WindowsDriveRelative(char),
    WindowsUnc(String, String),
    WindowsRelative,
    PosixAbsolute,
    PosixRelative,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct NormalizedPath {
    flavor: PathFlavor,
    components: Vec<String>,
}

fn looks_like_windows_path(raw: &str) -> bool {
    if raw.starts_with(r"\\") {
        return true;
    }
    let bytes = raw.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn strip_extended_unc_prefix(raw: &str) -> Option<&str> {
    let prefix = raw.get(..8)?;
    if prefix.eq_ignore_ascii_case(r"\\?\UNC\") {
        raw.get(8..)
    } else {
        None
    }
}

fn collapse_components<'a>(parts: impl Iterator<Item = &'a str>, rooted: bool) -> Vec<String> {
    let mut components: Vec<String> = Vec::new();
    for part in parts {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            if rooted || components.last().is_some_and(|last| last != "..") {
                components.pop();
            } else {
                components.push("..".to_owned());
            }
        } else {
            components.push(part.to_owned());
        }
    }
    components
}

fn parse_windows_path(raw: &str) -> NormalizedPath {
    if let Some(rest) = strip_extended_unc_prefix(raw) {
        let folded = rest.replace('/', "\\");
        let mut parts = folded.split('\\').filter(|p| !p.is_empty());
        let server = parts.next().unwrap_or("").to_owned();
        let share = parts.next().unwrap_or("").to_owned();
        let components = collapse_components(parts, true);
        return NormalizedPath {
            flavor: PathFlavor::WindowsUnc(server, share),
            components,
        };
    }

    let raw = raw.strip_prefix(r"\\?\").unwrap_or(raw);
    let folded = raw.replace('/', "\\");

    if let Some(rest) = folded.strip_prefix(r"\\") {
        let mut parts = rest.split('\\').filter(|p| !p.is_empty());
        let server = parts.next().unwrap_or("").to_owned();
        let share = parts.next().unwrap_or("").to_owned();
        let components = collapse_components(parts, true);
        return NormalizedPath {
            flavor: PathFlavor::WindowsUnc(server, share),
            components,
        };
    }

    let bytes = folded.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = (bytes[0] as char).to_ascii_uppercase();
        let rest = &folded[2..];
        let is_rooted = rest.starts_with('\\');
        let components = collapse_components(rest.split('\\'), is_rooted);
        let flavor = if is_rooted {
            PathFlavor::WindowsDrive(drive)
        } else {
            PathFlavor::WindowsDriveRelative(drive)
        };
        return NormalizedPath { flavor, components };
    }

    NormalizedPath {
        flavor: PathFlavor::WindowsRelative,
        components: collapse_components(folded.split('\\'), false),
    }
}

fn parse_posix_path(raw: &str) -> NormalizedPath {
    let rooted = raw.starts_with('/');
    let components = collapse_components(raw.split('/'), rooted);
    NormalizedPath {
        flavor: if rooted {
            PathFlavor::PosixAbsolute
        } else {
            PathFlavor::PosixRelative
        },
        components,
    }
}

fn parse_auto(path: &Path, force_windows: bool) -> NormalizedPath {
    let raw = path.to_string_lossy();
    if force_windows || cfg!(windows) || looks_like_windows_path(&raw) {
        parse_windows_path(&raw)
    } else {
        parse_posix_path(&raw)
    }
}

fn unicode_eq_ignore_case(left: &str, right: &str) -> bool {
    if left.is_ascii() && right.is_ascii() {
        left.eq_ignore_ascii_case(right)
    } else {
        left.to_lowercase() == right.to_lowercase()
    }
}

fn is_prefix_of(prefix: &[String], full: &[String], case_sensitive: bool) -> bool {
    if prefix.len() > full.len() {
        return false;
    }
    prefix.iter().zip(full.iter()).all(|(p, f)| {
        if case_sensitive {
            p == f
        } else {
            unicode_eq_ignore_case(p, f)
        }
    })
}

fn has_containment(left: &[String], right: &[String], case_sensitive: bool) -> bool {
    is_prefix_of(left, right, case_sensitive) || is_prefix_of(right, left, case_sensitive)
}

fn normalized_overlap(left: &NormalizedPath, right: &NormalizedPath) -> bool {
    match (&left.flavor, &right.flavor) {
        (PathFlavor::WindowsDrive(d1), PathFlavor::WindowsDrive(d2)) => {
            d1 == d2 && has_containment(&left.components, &right.components, false)
        }
        (PathFlavor::WindowsDriveRelative(d1), PathFlavor::WindowsDriveRelative(d2)) => {
            d1 == d2 && has_containment(&left.components, &right.components, false)
        }
        (PathFlavor::WindowsUnc(s1, sh1), PathFlavor::WindowsUnc(s2, sh2)) => {
            unicode_eq_ignore_case(s1, s2)
                && unicode_eq_ignore_case(sh1, sh2)
                && has_containment(&left.components, &right.components, false)
        }
        (PathFlavor::WindowsRelative, PathFlavor::WindowsRelative) => {
            has_containment(&left.components, &right.components, false)
        }
        (PathFlavor::PosixAbsolute, PathFlavor::PosixAbsolute)
        | (PathFlavor::PosixRelative, PathFlavor::PosixRelative) => {
            has_containment(&left.components, &right.components, true)
        }
        _ => false,
    }
}

/// Whether `left` and `right` are equal or one contains the other lexically.
///
/// Uses Windows case-insensitive normalization when running on Windows or when
/// either path uses Windows drive/UNC syntax; otherwise uses strict POSIX rules.
#[must_use]
pub fn lexical_paths_overlap(left: &Path, right: &Path) -> bool {
    let left_raw = left.to_string_lossy();
    let right_raw = right.to_string_lossy();
    let force_windows =
        cfg!(windows) || looks_like_windows_path(&left_raw) || looks_like_windows_path(&right_raw);
    let norm_left = parse_auto(left, force_windows);
    let norm_right = parse_auto(right, force_windows);
    normalized_overlap(&norm_left, &norm_right)
}

/// Strict POSIX lexical overlap: backslashes are ordinary filename bytes and
/// leading `//` stays a POSIX root rather than a Windows UNC share.
#[must_use]
pub fn posix_lexical_paths_overlap(left: &Path, right: &Path) -> bool {
    let norm_left = parse_posix_path(&left.to_string_lossy());
    let norm_right = parse_posix_path(&right.to_string_lossy());
    normalized_overlap(&norm_left, &norm_right)
}

/// Stable comparison key for deduplicating and excluding remembered folder paths.
///
/// Strips trailing separators and `\\?\` prefixes and folds Unicode case on
/// Windows-flavor paths.
#[must_use]
pub fn normalized_path_key(path: &Path) -> String {
    let norm = parse_auto(path, false);
    match norm.flavor {
        PathFlavor::WindowsDrive(d) => {
            let lower: Vec<String> = norm.components.iter().map(|c| c.to_lowercase()).collect();
            if lower.is_empty() {
                format!("{}:\\", d.to_ascii_lowercase())
            } else {
                format!("{}:\\{}", d.to_ascii_lowercase(), lower.join("\\"))
            }
        }
        PathFlavor::WindowsDriveRelative(d) => {
            let lower: Vec<String> = norm.components.iter().map(|c| c.to_lowercase()).collect();
            format!("{}:{}", d.to_ascii_lowercase(), lower.join("\\"))
        }
        PathFlavor::WindowsUnc(server, share) => {
            let lower: Vec<String> = norm.components.iter().map(|c| c.to_lowercase()).collect();
            if lower.is_empty() {
                format!("\\\\{}\\{}", server.to_lowercase(), share.to_lowercase())
            } else {
                format!(
                    "\\\\{}\\{}\\{}",
                    server.to_lowercase(),
                    share.to_lowercase(),
                    lower.join("\\")
                )
            }
        }
        PathFlavor::WindowsRelative => norm
            .components
            .iter()
            .map(|c| c.to_lowercase())
            .collect::<Vec<_>>()
            .join("\\"),
        PathFlavor::PosixAbsolute => {
            if norm.components.is_empty() {
                "/".to_owned()
            } else {
                format!("/{}", norm.components.join("/"))
            }
        }
        PathFlavor::PosixRelative => norm.components.join("/"),
    }
}

enum TrailingSegment {
    Normal(OsString),
    Parent,
}

fn is_windows_drive_relative(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    let raw = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let bytes = raw.as_bytes();
    bytes.len() >= 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && !matches!(bytes.get(2), Some(b'\\' | b'/'))
}

/// Canonicalize the nearest existing ancestor of `path` and re-attach missing
/// trailing components (collapsing `.` and `..` in the missing tail).
pub fn resolve_nearest_ancestor(path: &Path) -> io::Result<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty path"));
    }
    if cfg!(windows) && is_windows_drive_relative(path) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "drive-relative path requires an explicit root",
        ));
    }
    let anchored = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut components: Vec<Component<'_>> = anchored.components().collect();
    let mut trailing: Vec<TrailingSegment> = Vec::new();
    loop {
        if components.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "no existing ancestor found",
            ));
        }
        let current: PathBuf = components.iter().collect();
        match std::fs::symlink_metadata(&current) {
            Ok(_) => {
                let mut resolved = std::fs::canonicalize(&current)?;
                for segment in trailing.into_iter().rev() {
                    match segment {
                        TrailingSegment::Normal(name) => resolved.push(name),
                        TrailingSegment::Parent => {
                            resolved.pop();
                        }
                    }
                }
                return Ok(resolved);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => match components.pop() {
                Some(Component::Normal(name)) => {
                    trailing.push(TrailingSegment::Normal(name.to_os_string()));
                }
                Some(Component::CurDir) => {}
                Some(Component::ParentDir) => trailing.push(TrailingSegment::Parent),
                Some(Component::RootDir | Component::Prefix(_)) | None => {
                    return Err(error);
                }
            },
            Err(error) => return Err(error),
        }
    }
}

/// Strict POSIX overlap check combining lexical comparison and nearest existing
/// ancestor canonicalization (fails closed by returning `Err` on metadata/loop errors).
pub fn posix_folders_overlap(left: &Path, right: &Path) -> io::Result<bool> {
    if posix_lexical_paths_overlap(left, right) {
        return Ok(true);
    }
    let resolved_left = resolve_nearest_ancestor(left)?;
    let resolved_right = resolve_nearest_ancestor(right)?;
    Ok(posix_lexical_paths_overlap(&resolved_left, &resolved_right))
}

/// Whether `candidate` overlaps an already-known journal folder `known`.
///
/// Fails closed (`Err`) when `candidate` itself cannot be resolved (for example
/// a symlink loop, unreadable ancestor, or drive-relative Windows path). When
/// `known` cannot be resolved (for example an unplugged USB drive or offline
/// UNC share), falls back to the lexical overlap result so unreachable entries
/// never block creating a journal on another reachable drive.
pub fn candidate_overlaps_known(candidate: &Path, known: &Path) -> io::Result<bool> {
    if lexical_paths_overlap(candidate, known) {
        return Ok(true);
    }
    let resolved_candidate = resolve_nearest_ancestor(candidate)?;
    if !cfg!(windows) && looks_like_windows_path(&known.to_string_lossy()) {
        return Ok(false);
    }
    match resolve_nearest_ancestor(known) {
        Ok(resolved_known) => Ok(lexical_paths_overlap(&resolved_candidate, &resolved_known)),
        Err(_) => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_lexical_overlap_covers_case_unicode_separators_and_unc() {
        assert!(lexical_paths_overlap(
            Path::new(r"C:\Users\o\journal"),
            Path::new(r"c:/users/O/Journal/")
        ));
        assert!(lexical_paths_overlap(
            Path::new(r"C:\Users\o\Café"),
            Path::new(r"C:\Users\o\café\sub")
        ));
        assert!(lexical_paths_overlap(
            Path::new(r"\\?\C:\Users\o\journal"),
            Path::new(r"C:\Users\o")
        ));
        assert!(lexical_paths_overlap(
            Path::new(r"\\?\unc\NAS\Share\journal"),
            Path::new(r"\\nas\share\journal\nested")
        ));
        assert!(lexical_paths_overlap(
            Path::new(r"\\?\UNC\nas\share\journal"),
            Path::new(r"\\NAS\SHARE\journal")
        ));
        // Sibling with shared prefix must NOT overlap.
        assert!(!lexical_paths_overlap(
            Path::new(r"C:\Users\o\journal"),
            Path::new(r"C:\Users\o\journal-2")
        ));
        // Different drives must NOT overlap.
        assert!(!lexical_paths_overlap(
            Path::new(r"C:\journal"),
            Path::new(r"D:\journal")
        ));
        // Drive-relative C:journal stays distinct from rooted C:\journal.
        assert!(!lexical_paths_overlap(
            Path::new(r"C:journal"),
            Path::new(r"C:\journal")
        ));
    }

    #[test]
    fn posix_strict_parsing_keeps_backslashes_and_double_slash_as_posix() {
        assert!(posix_lexical_paths_overlap(
            Path::new("//home/o/journal"),
            Path::new("/home/o/journal/sub")
        ));
        assert!(!posix_lexical_paths_overlap(
            Path::new(r"/home/o/a\b"),
            Path::new("/home/o/a")
        ));
        assert!(!posix_lexical_paths_overlap(
            Path::new("/home/o/journal"),
            Path::new("/home/o/Journal")
        ));
        assert!(!posix_lexical_paths_overlap(
            Path::new("/home/o/journal"),
            Path::new("/home/o/journal-2")
        ));
        assert!(posix_lexical_paths_overlap(
            Path::new("/home/o/journal"),
            Path::new("/home/o")
        ));
    }

    #[test]
    fn normalized_key_folds_case_and_extended_prefixes() {
        assert_eq!(
            normalized_path_key(Path::new(r"\\?\C:\Users\Owner\Journal\")),
            normalized_path_key(Path::new(r"c:/users/owner/journal"))
        );
        assert_eq!(
            normalized_path_key(Path::new(r"\\?\unc\NAS\Share\Café\")),
            normalized_path_key(Path::new(r"\\nas\share\café"))
        );
        assert_ne!(
            normalized_path_key(Path::new(r"C:journal")),
            normalized_path_key(Path::new(r"C:\journal"))
        );
    }

    #[test]
    fn candidate_overlaps_known_handles_missing_tails_parent_segments_and_unmounted_known() {
        let dir = tempfile::tempdir().unwrap();
        let existing = dir.path().join("journal");
        std::fs::create_dir_all(&existing).unwrap();

        let sibling_via_parent = dir.path().join("missing").join("..").join("journal-2");
        assert!(!candidate_overlaps_known(&sibling_via_parent, &existing).unwrap());

        let nested_via_parent = existing.join("missing").join("..").join("sub");
        assert!(candidate_overlaps_known(&nested_via_parent, &existing).unwrap());

        // An unmounted/unreachable remembered entry must not block a reachable candidate.
        let unreachable_known = Path::new(r"Z:\unplugged\journal");
        assert!(
            !candidate_overlaps_known(&dir.path().join("journal-2"), unreachable_known).unwrap()
        );
        // Lexical child of an unreachable remembered entry is still rejected.
        assert!(
            candidate_overlaps_known(Path::new(r"Z:\unplugged\journal\sub"), unreachable_known)
                .unwrap()
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolve_and_overlap_detect_symlink_and_fail_closed_on_loop() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real-journal");
        std::fs::create_dir_all(&real).unwrap();
        let link = dir.path().join("alias");
        symlink(&real, &link).unwrap();

        assert!(posix_folders_overlap(&link.join("child"), &real).unwrap());
        assert!(candidate_overlaps_known(&link.join("child"), &real).unwrap());

        let loop_a = dir.path().join("loop-a");
        let loop_b = dir.path().join("loop-b");
        symlink(&loop_b, &loop_a).unwrap();
        symlink(&loop_a, &loop_b).unwrap();

        assert!(posix_folders_overlap(&loop_a.join("sub"), &real).is_err());
        assert!(candidate_overlaps_known(&loop_a.join("sub"), &real).is_err());
    }
}
