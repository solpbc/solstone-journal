// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use solstone_core_format::segment::segment_key;
use thiserror::Error;

#[cfg(windows)]
const DISPATCHER_FILE_NAME: &str = "solstone.exe";
#[cfg(not(windows))]
const DISPATCHER_FILE_NAME: &str = "solstone-core-journal";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandlerSpec {
    pub name: &'static str,
    pub patterns: &'static [&'static str],
    pub command: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub(crate) enum DispatcherResolveError {
    #[error("dispatcher missing: {path}")]
    Missing { path: PathBuf },
    #[error("dispatcher not a file: {path}")]
    NonRegular { path: PathBuf },
    #[error("dispatcher not executable: {path}")]
    NonExecutable { path: PathBuf },
    #[error("dispatcher current_exe failed: {message}")]
    CurrentExe { message: String },
}

pub fn default_registry(describe_jobs: usize) -> Vec<HandlerSpec> {
    vec![
        HandlerSpec {
            name: "transcribe",
            patterns: &[".flac", ".opus", ".ogg", ".m4a", ".mp3", ".wav"],
            command: vec!["transcribe".into(), "{file}".into()],
        },
        HandlerSpec {
            name: "describe",
            patterns: &[".webm", ".mp4", ".mov"],
            command: vec![
                "describe".into(),
                "{file}".into(),
                "-j".into(),
                describe_jobs.to_string(),
            ],
        },
        HandlerSpec {
            name: "depict",
            patterns: &[
                ".png", ".jpg", ".jpeg", ".heic", ".heif", ".gif", ".webp", ".tiff",
            ],
            command: vec!["depict".into(), "{file}".into()],
        },
    ]
}

pub(crate) fn resolve_dispatcher_in(dir: &Path) -> Result<PathBuf, DispatcherResolveError> {
    let candidate = dir.join(DISPATCHER_FILE_NAME);
    match fs::metadata(&candidate) {
        Ok(metadata) if metadata.is_file() => {
            if dispatcher_is_executable(&metadata) {
                Ok(candidate)
            } else {
                Err(DispatcherResolveError::NonExecutable { path: candidate })
            }
        }
        Ok(_) => Err(DispatcherResolveError::NonRegular { path: candidate }),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Err(DispatcherResolveError::Missing { path: candidate })
        }
        Err(_) => Err(DispatcherResolveError::NonExecutable { path: candidate }),
    }
}

fn dispatcher_is_executable(metadata: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        true
    }
}

pub fn match_handler(journal: &Path, path: &Path, registry: &[HandlerSpec]) -> Option<HandlerSpec> {
    if path.file_name()?.to_str()?.starts_with('.') {
        return None;
    }
    let root = journal.join("chronicle");
    let relative = path
        .strip_prefix(&root)
        .or_else(|_| path.strip_prefix(journal))
        .ok()?;
    let parts: Vec<_> = relative.components().collect();
    let (day, _segment, _file) = match parts.as_slice() {
        [day, segment, file]
            if segment
                .as_os_str()
                .to_str()
                .is_some_and(|value| segment_key(value).as_deref() == Some(value)) =>
        {
            (day, segment, file)
        }
        [day, _stream, _segment, file] => (day, _segment, file),
        _ => return None,
    };
    let day = day.as_os_str().to_str()?;
    if day.len() != 8 || !day.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if is_library_photo_raw(path) {
        if !is_journal_library_photo(journal, path) {
            return None;
        }
        // The source-specific reader shares the still-image worker capacity.
        let mut spec = registry.iter().find(|spec| spec.name == "depict")?.clone();
        spec.command = vec!["sense".into(), "--library-photo".into(), "{file}".into()];
        return Some(spec);
    }
    if is_email_attachment_raw(path) {
        if !is_journal_email_attachment(journal, path) {
            return None;
        }
        // Bounded email attachment reads (PDF 30s, OCR <= 8 pages, single vision call)
        // share the depict still-item pool without inventing a fourth pool.
        let mut spec = registry.iter().find(|spec| spec.name == "depict")?.clone();
        spec.command = vec!["sense".into(), "--email-attachment".into(), "{file}".into()];
        return Some(spec);
    }
    // A screenshot is read the way a screen is, not depicted as a photo.
    if path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(solstone_core_format::screenshots::is_screen_still_file_name)
    {
        return registry
            .iter()
            .find(|spec| spec.name == "describe")
            .cloned();
    }
    if solstone_core_segment::glow::is_input(path) {
        let name = solstone_core_segment::glow::handler(path)?;
        return registry.iter().find(|spec| spec.name == name).cloned();
    }
    let suffix = path.extension()?.to_str()?.to_ascii_lowercase();
    registry
        .iter()
        .find(|spec| {
            spec.patterns
                .iter()
                .any(|pattern| *pattern == format!(".{suffix}"))
        })
        .cloned()
}

/// The reserved input name has meaning only in a library photo's own stream.
pub fn is_library_photo_raw(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|n| n == solstone_core_format::content::LIBRARY_PHOTO_RAW)
        && path
            .parent()
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .is_some_and(|n| n == "photos")
}

/// Resolve a private handler invocation to the exact raw media role below this journal.
pub fn is_journal_library_photo(journal: &Path, file: &Path) -> bool {
    let Ok(relative) = file.strip_prefix(journal.join("chronicle")) else {
        return false;
    };
    let mut parts = relative.components();
    let Some(std::path::Component::Normal(day)) = parts.next() else {
        return false;
    };
    let Some(std::path::Component::Normal(stream)) = parts.next() else {
        return false;
    };
    let Some(std::path::Component::Normal(segment)) = parts.next() else {
        return false;
    };
    let Some(std::path::Component::Normal(name)) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && day
            .to_str()
            .is_some_and(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()))
        && stream == "photos"
        && segment
            .to_str()
            .is_some_and(|s| segment_key(s).as_deref() == Some(s))
        && name == solstone_core_format::content::LIBRARY_PHOTO_RAW
}

pub fn is_historical_library_photo(journal: &Path, file: &Path) -> bool {
    is_library_photo_raw(file)
        && file
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .is_some_and(|day| {
                solstone_core_system::daily_coverage::is_past_day(
                    journal,
                    day,
                    jiff::Timestamp::now(),
                )
            })
}

/// Recheck processing policy when a queued library read actually starts.
pub fn library_photo_held(journal: &Path, file: &Path) -> bool {
    !solstone_core_system::processing::processing_allowed(journal)
        || (is_historical_library_photo(journal, file)
            && !solstone_core_system::work_policy::WorkPolicy::read(journal)
                .is_ok_and(|p| !p.backfill_paused))
}

/// The reserved `att_<64hex>.<ext>` input name has meaning only in `import.email`.
pub fn is_email_attachment_raw(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
        solstone_core_format::content::segment_items::parse_raw_attachment_name(n).is_some()
    }) && path
        .parent()
        .and_then(Path::parent)
        .and_then(Path::file_name)
        .and_then(|n| n.to_str())
        .is_some_and(solstone_core_format::content::segment_items::attachment_stream)
}

/// Resolve an email-attachment handler invocation to the exact raw media path under this journal.
pub fn is_journal_email_attachment(journal: &Path, file: &Path) -> bool {
    let Ok(relative) = file.strip_prefix(journal.join("chronicle")) else {
        return false;
    };
    let mut parts = relative.components();
    let Some(std::path::Component::Normal(day)) = parts.next() else {
        return false;
    };
    let Some(std::path::Component::Normal(stream)) = parts.next() else {
        return false;
    };
    let Some(std::path::Component::Normal(segment)) = parts.next() else {
        return false;
    };
    let Some(std::path::Component::Normal(name)) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && day
            .to_str()
            .is_some_and(|s| s.len() == 8 && s.bytes().all(|b| b.is_ascii_digit()))
        && stream
            .to_str()
            .is_some_and(solstone_core_format::content::segment_items::attachment_stream)
        && segment
            .to_str()
            .is_some_and(|s| segment_key(s).as_deref() == Some(s))
        && name.to_str().is_some_and(|n| {
            solstone_core_format::content::segment_items::parse_raw_attachment_name(n).is_some()
        })
}

pub fn is_historical_email_attachment(journal: &Path, file: &Path) -> bool {
    is_email_attachment_raw(file)
        && file
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .is_some_and(|day| {
                solstone_core_system::daily_coverage::is_past_day(
                    journal,
                    day,
                    jiff::Timestamp::now(),
                )
            })
}

pub use solstone_core_format::content::segment_items::PendingRawAttachment;

/// A capability change only wakes files waiting for that capability.
pub fn attachment_wakes(
    item: &PendingRawAttachment,
    thinking: impl FnOnce() -> bool,
    pdf: impl FnOnce() -> bool,
) -> bool {
    (item.wait.as_deref() == Some("blocked") && item.thinking_off && thinking())
        || (item.wait.as_deref() == Some("reader") && item.pdf_worker_missing && pdf())
}

/// Recheck processing policy when a queued email attachment read actually starts.
pub fn email_attachment_held(journal: &Path, file: &Path) -> bool {
    !solstone_core_system::processing::processing_allowed(journal)
        || (is_historical_email_attachment(journal, file)
            && !solstone_core_system::work_policy::WorkPolicy::read(journal)
                .is_ok_and(|p| !p.backfill_paused))
}

pub fn command_for(
    spec: &HandlerSpec,
    program: &Path,
    file: &Path,
    verbose: bool,
    debug: bool,
) -> Vec<String> {
    let mut command = Vec::with_capacity(spec.command.len() + 2);
    command.push(program.display().to_string());
    if program
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            name.eq_ignore_ascii_case("solstone") || name.eq_ignore_ascii_case("solstone.exe")
        })
    {
        command.push("journal".into());
    }
    for arg in &spec.command {
        command.push(if arg == "{file}" {
            file.display().to_string()
        } else {
            arg.clone()
        });
    }
    if debug {
        command.push("-d".into());
    } else if verbose {
        command.push("-v".into());
    }
    command
}

/// The arguments of a [`command_for`] command: what follows the handler's own name.
pub fn command_arguments(spec: &HandlerSpec, command: &[String]) -> Vec<String> {
    command
        .iter()
        .skip_while(|argument| Some(*argument) != spec.command.first())
        .skip(1)
        .cloned()
        .collect()
}

pub fn segment_dir(journal: &Path, day: &str, stream: Option<&str>, segment: &str) -> PathBuf {
    match stream {
        Some(stream) => journal
            .join("chronicle")
            .join(day)
            .join(stream)
            .join(segment),
        None => journal.join("chronicle").join(day).join(segment),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    fn write_mode(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::write(path, b"").expect("write candidate");
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("set mode");
    }

    #[test]
    fn dot_prefixed_recording_is_rejected_before_pattern_matching() {
        let root = Path::new("/j");
        let registry = default_registry(10);
        assert!(
            match_handler(
                root,
                Path::new("/j/chronicle/20260101/default/120000_3/.live.webm"),
                &registry
            )
            .is_none()
        );
    }
    #[test]
    fn a_screenshot_is_described_and_any_other_still_is_depicted() {
        let root = Path::new("/j");
        let registry = default_registry(10);
        let handler = |file: &str| {
            match_handler(
                root,
                &Path::new("/j/chronicle/20261103/phone_screenshots/143207_1").join(file),
                &registry,
            )
            .map(|spec| spec.name)
        };
        assert_eq!(handler("screenshot_screen.png"), Some("describe"));
        assert_eq!(handler("screenshot_screen.jpeg"), Some("describe"));
        assert_eq!(handler("photo.png"), Some("depict"));
    }

    #[test]
    fn named_and_default_stream_paths_require_a_valid_day_and_segment() {
        let root = Path::new("/j");
        let registry = default_registry(10);
        assert!(
            match_handler(
                root,
                Path::new("/j/chronicle/no/default/120000_3/a.webm"),
                &registry
            )
            .is_none()
        );
        assert!(
            match_handler(
                root,
                Path::new("/j/chronicle/20260101/default/a.webm"),
                &registry
            )
            .is_none()
        );
    }

    #[test]
    fn three_part_default_stream_segment_path_is_accepted() {
        let root = Path::new("/j");
        let registry = default_registry(10);
        assert_eq!(
            match_handler(
                root,
                Path::new("/j/chronicle/20260101/120000_3/a.webm"),
                &registry
            )
            .expect("default-stream video"),
            default_registry(10)
                .into_iter()
                .find(|spec| spec.name == "describe")
                .expect("describe spec")
        );
    }

    #[test]
    fn default_registry_commands_start_at_the_handler_verb() {
        let registry = default_registry(10);
        let verbs = ["transcribe", "describe", "depict"];
        assert_eq!(registry.len(), verbs.len());
        for (spec, verb) in registry.iter().zip(verbs) {
            assert_eq!(spec.name, verb);
            assert_eq!(spec.command.first().map(String::as_str), Some(verb));
            for arg in &spec.command {
                assert_ne!(arg, "journal");
                assert_ne!(arg, "solstone");
                assert_ne!(arg, "solstone-core-transcribe");
            }
        }
    }

    #[test]
    fn command_for_prepends_the_program_keeps_file_and_debug_flag() {
        let spec = default_registry(4).remove(1);
        let cmd = command_for(
            &spec,
            Path::new("/dispatcher"),
            Path::new("/a.webm"),
            true,
            true,
        );
        assert_eq!(cmd[0], "/dispatcher");
        assert_eq!(cmd[1], "describe");
        assert!(cmd.contains(&"/a.webm".to_string()));
        assert!(!cmd.contains(&"{file}".to_string()));
        assert!(cmd.ends_with(&["-d".to_string()]));
        assert!(!cmd.contains(&"-v".to_string()));
    }

    #[test]
    fn command_for_preserves_the_journal_namespace_with_the_canonical_dispatcher() {
        let spec = default_registry(4).remove(1);
        assert_eq!(
            command_for(
                &spec,
                Path::new("/install/bin/solstone.exe"),
                Path::new("/a.webm"),
                false,
                true
            ),
            [
                "/install/bin/solstone.exe",
                "journal",
                "describe",
                "/a.webm",
                "-j",
                "4",
                "-d"
            ]
            .map(str::to_owned)
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolve_dispatcher_in_returns_the_unix_executable_sibling() {
        let temp = tempfile::tempdir().expect("dir");
        let candidate = temp.path().join("solstone-core-journal");
        write_mode(&candidate, 0o755);
        assert_eq!(
            resolve_dispatcher_in(temp.path()).expect("executable sibling"),
            candidate
        );
    }

    #[cfg(windows)]
    #[test]
    fn resolve_dispatcher_in_returns_the_windows_public_executable_sibling() {
        let temp = tempfile::tempdir().expect("dir");
        let candidate = temp.path().join("solstone.exe");
        fs::write(&candidate, b"").expect("write candidate");
        assert_eq!(
            resolve_dispatcher_in(temp.path()).expect("executable sibling"),
            candidate
        );
    }

    #[test]
    fn resolve_dispatcher_in_reports_missing_without_searching_path() {
        let temp = tempfile::tempdir().expect("dir");
        let reported = resolve_dispatcher_in(temp.path()).expect_err("missing");
        assert_eq!(
            reported,
            DispatcherResolveError::Missing {
                path: temp.path().join(DISPATCHER_FILE_NAME),
            }
        );
    }

    #[test]
    fn resolve_dispatcher_in_rejects_a_non_regular_candidate() {
        let temp = tempfile::tempdir().expect("dir");
        let candidate = temp.path().join(DISPATCHER_FILE_NAME);
        fs::create_dir(&candidate).expect("directory candidate");
        assert_eq!(
            resolve_dispatcher_in(temp.path()).expect_err("non-regular"),
            DispatcherResolveError::NonRegular { path: candidate }
        );
    }

    #[cfg(unix)]
    #[test]
    fn resolve_dispatcher_in_rejects_a_non_executable_regular_file() {
        let temp = tempfile::tempdir().expect("dir");
        let candidate = temp.path().join("solstone-core-journal");
        write_mode(&candidate, 0o644);
        assert_eq!(
            resolve_dispatcher_in(temp.path()).expect_err("non-executable"),
            DispatcherResolveError::NonExecutable { path: candidate }
        );
    }

    #[test]
    fn match_handler_routes_email_attachment_raw_only_in_import_email() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let id = "ab".repeat(32);
        let reg = default_registry(1);
        for ext in ["jpg", "pdf", "docx", "png"] {
            let p = root.join(format!(
                "chronicle/20261206/import.email/101600_0/att_{id}.{ext}"
            ));
            let spec = match_handler(root, &p, &reg)
                .unwrap_or_else(|| panic!("expected handler for {ext}"));
            assert_eq!(spec.name, "depict");
            assert_eq!(spec.command, vec!["sense", "--email-attachment", "{file}"]);
        }

        // Twin: same filename in another stream does NOT route to --email-attachment.
        let other = root.join(format!("chronicle/20261206/photos/101600_0/att_{id}.jpg"));
        let other_spec =
            match_handler(root, &other, &reg).expect("ordinary jpg still routes to depict");
        assert_eq!(other_spec.name, "depict");
        assert_ne!(
            other_spec.command,
            vec!["sense", "--email-attachment", "{file}"]
        );

        let other_pdf = root.join(format!("chronicle/20261206/photos/101600_0/att_{id}.pdf"));
        assert!(match_handler(root, &other_pdf, &reg).is_none());

        // Twin: ordinary jpg elsewhere still matches depict.
        let plain = root.join("chronicle/20261206/photos/101600_0/photo.jpg");
        let plain_spec = match_handler(root, &plain, &reg).expect("plain photo routes");
        assert_eq!(plain_spec.name, "depict");
    }

    #[test]
    fn paused_history_holds_photos_and_attachments_by_the_owners_day() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("config")).unwrap();
        let attachment = format!("att_{}.pdf", "cd".repeat(32));
        // These zones never share a date, so one is always unlike this computer's.
        for zone in ["Pacific/Pago_Pago", "Pacific/Kiritimati"] {
            let today = jiff::Timestamp::now()
                .to_zoned_datetime(jiff::tz::TimeZone::get(zone).unwrap())
                .date();
            let held = |day: jiff::civil::Date| {
                let day = root
                    .join("chronicle")
                    .join(day.strftime("%Y%m%d").to_string());
                let photo = library_photo_held(
                    root,
                    &day.join("photos/101600_0")
                        .join(solstone_core_format::content::LIBRARY_PHOTO_RAW),
                );
                let email = email_attachment_held(
                    root,
                    &day.join("import.email/101600_0").join(&attachment),
                );
                assert_eq!(photo, email);
                photo
            };
            // A pause setting that can't be read holds older days as well.
            for (paused, holds) in [("true", true), ("false", false), ("\"unreadable\"", true)] {
                fs::write(
                    root.join("config/journal.json"),
                    format!(
                        r#"{{"identity":{{"timezone":"{zone}"}},"processing":{{"backfill_paused":{paused}}}}}"#
                    ),
                )
                .unwrap();
                assert_eq!(held(today.yesterday().unwrap()), holds, "{zone} {paused}");
                assert!(!held(today), "{zone} {paused}");
                assert!(!held(today.tomorrow().unwrap()), "{zone} {paused}");
            }
        }
    }

    #[test]
    fn email_attachment_held_honors_global_and_backfill_pause() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("config")).unwrap();
        let id = "cd".repeat(32);
        let today = solstone_core_system::daily_coverage::local_day(root, jiff::Timestamp::now());
        let today_file = root.join(format!(
            "chronicle/{today}/import.email/101600_0/att_{id}.pdf"
        ));
        let hist_file = root.join(format!(
            "chronicle/20200101/import.email/101600_0/att_{id}.pdf"
        ));

        fs::write(
            root.join("config/journal.json"),
            r#"{"timezone":"UTC","processing":{"backfill_paused":false}}"#,
        )
        .unwrap();
        assert!(!email_attachment_held(root, &today_file));
        assert!(!email_attachment_held(root, &hist_file));

        // backfill_paused holds historical while admitting today.
        fs::write(
            root.join("config/journal.json"),
            r#"{"timezone":"UTC","processing":{"backfill_paused":true}}"#,
        )
        .unwrap();
        assert!(!email_attachment_held(root, &today_file));
        assert!(email_attachment_held(root, &hist_file));

        // Closed deferred processing gate holds both today and historical.
        fs::write(
            root.join("config/journal.json"),
            r#"{"timezone":"UTC","processing":{"mode":"deferred","gate":{"time_window":{"enabled":false,"start":"01:00","end":"02:00"},"display_powersave":{"enabled":false}},"backfill_paused":false}}"#,
        )
        .unwrap();
        assert!(email_attachment_held(root, &today_file));
        assert!(email_attachment_held(root, &hist_file));
    }
}
