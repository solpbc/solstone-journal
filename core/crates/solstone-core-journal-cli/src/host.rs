// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;

use crate::Outcome;
use crate::layout::{inspect_journal_days, resolve_current_journal, resolve_project_root};

const EXIT_IOERR: u8 = 74;
const EXIT_TEMPFAIL: u8 = 75;

const IDENTITY_FILES: &[&str] = &[
    "link/ca/cert.pem",
    "link/ca/private.pem",
    "link/state.json",
    "link/ca/state.json",
];

pub(crate) fn is_help_only(args: &[std::ffi::OsString]) -> bool {
    args.len() == 1 && (args[0] == "--help" || args[0] == "-h")
}

pub(crate) fn path() -> Outcome {
    let journal = match resolve_current_journal() {
        Ok(journal) => journal,
        Err(error) => return resolution_failure(error),
    };
    let Some(path) = journal.path.to_str() else {
        return Outcome::LocalFailure {
            stdout: String::new(),
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.host.path.utf8",
                    &[]
                )
            ),
            exit: EXIT_TEMPFAIL,
        };
    };
    Outcome::LocalSuccess {
        stdout: format!("{path}\n"),
        stderr: String::new(),
    }
}

pub(crate) fn status() -> Outcome {
    let journal = match resolve_current_journal() {
        Ok(journal) => journal,
        Err(error) => return resolution_failure(error),
    };
    let Some(path) = journal.path.to_str() else {
        return Outcome::LocalFailure {
            stdout: String::new(),
            stderr: format!(
                "{}\n",
                solstone_core_cli_copy::render_for(
                    crate::terminal_language(),
                    "journal.cli.journal.host.status.utf8",
                    &[]
                )
            ),
            exit: EXIT_TEMPFAIL,
        };
    };

    let exists = match fs::metadata(&journal.path) {
        Ok(metadata) if metadata.is_dir() => true,
        Ok(_) => {
            return Outcome::LocalFailure {
                stdout: String::new(),
                stderr: format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.host.status.directory",
                        [("path", &path)]
                    )
                ),
                exit: EXIT_IOERR,
            };
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => {
            return Outcome::LocalFailure {
                stdout: String::new(),
                stderr: format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.host.status.inspect",
                        [("path", &path), ("error", &error)]
                    )
                ),
                exit: EXIT_TEMPFAIL,
            };
        }
    };
    let days = match inspect_journal_days(&journal.path) {
        Ok(Some(days)) => days,
        Ok(None) => 0,
        Err(error) => {
            return Outcome::LocalFailure {
                stdout: String::new(),
                stderr: format!(
                    "{}\n",
                    solstone_core_cli_copy::display_for(
                        crate::terminal_language(),
                        "journal.cli.journal.host.status.inspect",
                        [("path", &path), ("error", &error)]
                    )
                ),
                exit: EXIT_TEMPFAIL,
            };
        }
    };
    let locale = crate::terminal_language();
    let source = journal.source;
    let base = solstone_core_cli_copy::display_for(
        locale,
        if exists {
            "journal.cli.journal.host.status.exists"
        } else {
            "journal.cli.journal.host.status.absent"
        },
        [("path", &path), ("source", &source), ("days", &days)],
    );
    let mark_line = render_mark_line(&journal.path, exists, locale);
    Outcome::LocalSuccess {
        stdout: format!("{base}\n{mark_line}\n"),
        stderr: String::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum DiskMark {
    Committed(String),
    Uncommitted,
    Unavailable,
}

fn any_identity_artifact_present(journal_root: &Path) -> Result<bool, std::io::Error> {
    for rel in IDENTITY_FILES {
        match fs::symlink_metadata(journal_root.join(rel)) {
            Ok(_) => return Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(false)
}

fn inspect_disk_mark(journal_root: &Path, exists: bool) -> DiskMark {
    if !exists {
        return DiskMark::Uncommitted;
    }
    match any_identity_artifact_present(journal_root) {
        Ok(false) => return DiskMark::Uncommitted,
        Ok(true) => {}
        Err(_) => return DiskMark::Unavailable,
    }
    #[cfg(not(target_os = "ios"))]
    {
        let Ok(identity) = solstone_core_sol_link::committed::load_committed_identity(journal_root)
        else {
            return DiskMark::Unavailable;
        };
        let Ok(mark) = solstone_core_sol_client::mark_text::mark_from_jid(identity.instance_id())
        else {
            return DiskMark::Unavailable;
        };
        DiskMark::Committed(solstone_core_sol_client::mark_text::spoken_mark(
            &mark.to_render_spec(),
        ))
    }
    #[cfg(target_os = "ios")]
    {
        DiskMark::Unavailable
    }
}

fn render_mark_line(journal_root: &Path, exists: bool, locale: &str) -> String {
    let value = match inspect_disk_mark(journal_root, exists) {
        DiskMark::Committed(spoken) => spoken,
        DiskMark::Uncommitted => {
            solstone_core_cli_copy::render_for(locale, "journal.cli.client.network.mark.none", &[])
        }
        DiskMark::Unavailable => solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.journal.host.status.mark.unavailable",
            &[],
        ),
    };
    solstone_core_cli_copy::display_for(
        locale,
        "journal.cli.journal.host.status.mark",
        [("mark", &value)],
    )
}

pub(crate) fn root() -> Outcome {
    match resolve_project_root() {
        Ok(root) => Outcome::LocalSuccess {
            stdout: format!("{}\n", root.display()),
            stderr: String::new(),
        },
        Err(error) => Outcome::LocalFailure {
            stdout: String::new(),
            stderr: format!("{}\n", error.render(crate::terminal_language())),
            exit: EXIT_TEMPFAIL,
        },
    }
}

pub(crate) fn resolution_failure(error: crate::layout::JournalResolutionError) -> Outcome {
    Outcome::LocalFailure {
        stdout: String::new(),
        stderr: format!("{}\n", error.native_message(crate::terminal_language())),
        exit: EXIT_TEMPFAIL,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    static COUNTER: AtomicU64 = AtomicU64::new(1);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "solstone-host-mark-{label}-{}-{id}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create temp dir");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn disk_mark_reports_uncommitted_for_absent_or_empty_journal() {
        let temp = TempDir::new("empty");
        assert_eq!(
            inspect_disk_mark(&temp.path.join("missing"), false),
            DiskMark::Uncommitted
        );
        assert_eq!(inspect_disk_mark(&temp.path, true), DiskMark::Uncommitted);
    }

    #[test]
    fn disk_mark_reports_unavailable_for_incomplete_or_corrupt_identity() {
        let incomplete = TempDir::new("incomplete");
        fs::create_dir_all(incomplete.path.join("link/ca")).expect("mkdir");
        fs::write(incomplete.path.join("link/ca/private.pem"), "stub").expect("write");
        assert_eq!(
            inspect_disk_mark(&incomplete.path, true),
            DiskMark::Unavailable
        );

        let corrupt = TempDir::new("corrupt");
        fs::create_dir_all(corrupt.path.join("link/ca")).expect("mkdir");
        fs::write(corrupt.path.join("link/ca/cert.pem"), "not a pem").expect("write");
        fs::write(corrupt.path.join("link/ca/private.pem"), "not a key").expect("write");
        assert_eq!(
            inspect_disk_mark(&corrupt.path, true),
            DiskMark::Unavailable
        );
    }

    #[cfg(not(target_os = "ios"))]
    #[test]
    fn disk_mark_formats_committed_identity_in_canonical_spoken_order_and_catches_mismatch() {
        let temp = TempDir::new("committed");
        let snapshot =
            solstone_core_sol_link::establish::ensure_mark_snapshot(&temp.path).expect("propose");
        let proposal_id = snapshot.proposal_id.expect("proposal_id");
        let committed =
            solstone_core_sol_link::establish::commit_proposal(&temp.path, &proposal_id)
                .expect("commit");
        let expected_mark =
            solstone_core_sol_client::mark_text::mark_from_jid(&committed.instance_id)
                .expect("mark")
                .to_render_spec();
        let expected_spoken = solstone_core_sol_client::mark_text::spoken_mark(&expected_mark);

        assert_eq!(
            inspect_disk_mark(&temp.path, true),
            DiskMark::Committed(expected_spoken.clone())
        );
        let line = render_mark_line(&temp.path, true, solstone_core_cli_copy::ENGLISH);
        assert!(line.contains(&expected_spoken), "{line}");
        assert!(line.contains(" · "), "{line}");

        // Tamper state instance_id so it disagrees with the CA public key.
        let state_path = temp.path.join("link/ca/state.json");
        let state_target = if state_path.exists() {
            state_path
        } else {
            temp.path.join("link/state.json")
        };
        fs::write(
            &state_target,
            r#"{"instance_id":"00000000-0000-8000-8000-000000000000","home_label":"x","locked_at":1}"#,
        )
        .expect("overwrite state");
        assert_eq!(inspect_disk_mark(&temp.path, true), DiskMark::Unavailable);
    }
}
