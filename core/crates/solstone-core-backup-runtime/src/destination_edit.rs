// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Change an own-storage destination while backup stays on.
//!
//! The new destination is checked before anything is saved. New credentials
//! for the same repository must open the existing backup. A different
//! repository needs the owner's confirmation first, because the snapshots in
//! the current one stay there and this journal stops using them; and a second
//! one when it already holds a backup only this journal's recovery key opens
//! (`own_repository`). Nothing is deleted on either path.

use std::path::Path;

use solstone_core_backup::{
    BackupError, Destination, destination_from_config, get_backup_config, get_keys, set_destination,
};

use crate::destination::{DestinationStatus, validate_destination};
use crate::own_repository::{
    LOOK_LIMIT, OwnKeys, OwnRepository, OwnSetupRefusal, own_repository, prepare_found,
};
use crate::runner::{ResticInvocation, ToolRunner};

/// What an edit changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DestinationChange {
    /// New credentials for the repository already in use.
    Credentials,
    /// A different repository (or backend).
    Repository,
}

impl DestinationChange {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Credentials => "credentials",
            Self::Repository => "repository",
        }
    }
}

#[derive(Debug)]
pub enum DestinationEditRefusal {
    /// Backup isn't on with own storage, so there is nothing to edit.
    NotEditable,
    /// The new destination is the one already saved.
    Unchanged,
    /// A different repository needs the owner's confirmation first.
    NeedsConfirmation,
    /// The new destination can't be used, or holds a backup the owner hasn't said
    /// to use. Nothing was saved.
    Unusable(DestinationStatus),
    /// Starting a backup at the new repository failed. Nothing was saved.
    SetupFailed {
        reason: &'static str,
        error_text: Option<String>,
    },
    Config(BackupError),
}

/// Classify an edit against the destination currently saved.
pub fn destination_change(current: &Destination, next: &Destination) -> DestinationChange {
    if current.repository == next.repository && current.backend == next.backend {
        DestinationChange::Credentials
    } else {
        DestinationChange::Repository
    }
}

/// What the owner has agreed to in the request that makes the edit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditConfirmations {
    /// Back up to a different repository from now on.
    pub new_repository: bool,
    /// Go on from the backup already there.
    pub existing_backup: bool,
}

/// Check and, only if usable, save a new destination for an own-storage
/// backup that is on. Returns the change and the destination's status.
pub fn edit_destination<'invocation>(
    runner: &dyn ToolRunner,
    journal: &Path,
    next: &Destination,
    restic: impl Into<ResticInvocation<'invocation>>,
    confirmed: EditConfirmations,
) -> Result<(DestinationChange, DestinationStatus), DestinationEditRefusal> {
    let restic = restic.into();
    let config = get_backup_config(journal).map_err(DestinationEditRefusal::Config)?;
    let current = destination_from_config(&config);
    let keys = get_keys(journal).map_err(DestinationEditRefusal::Config)?;
    let (Some(current), Some(keys)) = (current, keys) else {
        return Err(DestinationEditRefusal::NotEditable);
    };
    if config.get("enabled") != Some(&serde_json::Value::Bool(true))
        || config.get("mode").and_then(serde_json::Value::as_str) != Some("byo")
    {
        return Err(DestinationEditRefusal::NotEditable);
    }
    if current == *next {
        return Err(DestinationEditRefusal::Unchanged);
    }
    let change = destination_change(&current, next);
    if change == DestinationChange::Repository && !confirmed.new_repository {
        return Err(DestinationEditRefusal::NeedsConfirmation);
    }
    let status = match change {
        DestinationChange::Credentials => {
            let mut status =
                validate_destination(runner, next, &keys.daily_key, restic, Some(LOOK_LIMIT))
                    .map_err(DestinationEditRefusal::Config)?;
            // The storage took them. It's this journal's own key that didn't open
            // the backup. (On iPhone storage that refuses them answers the same.)
            if status.reason_code == "auth_failed" && !cfg!(target_os = "ios") {
                status.reason_code = "backup_key_refused";
            }
            if status.reason_code != "repo_exists" {
                return Err(DestinationEditRefusal::Unusable(status));
            }
            status
        }
        DestinationChange::Repository => {
            let found = own_repository(
                runner,
                next,
                OwnKeys {
                    daily: Some(&keys.daily_key),
                    recovery: Some(&keys.recovery_key),
                },
                restic,
            )
            .map_err(DestinationEditRefusal::Config)?;
            crate::own_repository::check_prior_keys(
                &config,
                &found,
                runner,
                next,
                &keys.daily_key,
                &keys.recovery_key,
                restic,
            )
            .map_err(|_| DestinationEditRefusal::SetupFailed {
                reason: "backup_setup_changed",
                error_text: None,
            })?;
            if let Some(note) = config
                .get("pending_key_revocation")
                .or_else(|| config.get("deferred_key_revocation"))
            {
                // Joining with the daily key can silently add the new recovery key
                // beside an old one with a different ID. Check before adding anything.
                let refused = || DestinationEditRefusal::SetupFailed {
                    reason: "backup_setup_changed",
                    error_text: None,
                };
                let pending = solstone_core_backup::PendingKeyRevocation::parse(note)
                    .filter(|p| crate::repo::full_key_id(&p.original_key_id))
                    .ok_or_else(refused)?;
                if !pending.at("byo", next) {
                    let list = |password| {
                        crate::repo::strict_key_list(
                            runner,
                            next,
                            password,
                            restic,
                            Some(LOOK_LIMIT),
                        )
                        .map_err(|_| refused())
                    };
                    let has_original = |rows: &[(String, bool)]| {
                        rows.iter()
                            .any(|(id, current)| id == &pending.original_key_id && !current)
                    };
                    match &found {
                        OwnRepository::Open(_) => {
                            let daily = list(&keys.daily_key)?;
                            if !has_original(&daily)
                                && (daily.len() != 2
                                    || crate::rotation::retry_inventory(
                                        &daily,
                                        &list(&keys.recovery_key)?,
                                        &pending.original_key_id,
                                    ) != Some(false))
                            {
                                return Err(refused());
                            }
                        }
                        OwnRepository::Ours { .. } if !has_original(&list(&keys.recovery_key)?) => {
                            return Err(refused());
                        }
                        _ => {}
                    }
                }
            }
            prepare_found(
                runner,
                next,
                &keys.daily_key,
                &keys.recovery_key,
                restic,
                confirmed.existing_backup,
                found,
            )
            .map_err(|refusal| match refusal {
                OwnSetupRefusal::Found(status) => DestinationEditRefusal::Unusable(status),
                refusal => DestinationEditRefusal::SetupFailed {
                    reason: refusal.reason_code(),
                    error_text: refusal.error_text().map(str::to_owned),
                },
            })?
            .status()
        }
    };
    set_destination(journal, next).map_err(DestinationEditRefusal::Config)?;
    if change == DestinationChange::Repository {
        // A newly initialized repository only has an identity after init.
        // A failed look leaves the edit intact and the location unknown.
        let read = crate::destination::open_repository(
            runner,
            next,
            &keys.daily_key,
            restic,
            Some(LOOK_LIMIT),
        )
        .ok()
        .and_then(Result::ok)
        .filter(|r| r.returncode == 0)
        .and_then(|r| serde_json::from_str::<serde_json::Value>(&r.stdout).ok());
        solstone_core_backup::remember_repository(
            journal,
            &solstone_core_backup::own_storage(&next.repository),
            read.as_ref().and_then(|v| v["id"].as_str()),
        );
    }
    Ok((change, status))
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::io;
    use std::path::Path;

    use serde_json::json;
    use solstone_core_backup::{
        generate_and_store_keys, get_destination, set_destination, set_enabled, set_mode,
    };

    use super::*;
    use crate::runner::{ToolOutput, ToolRequest};

    /// restic as seen by an edit: `cat config` answers `open` until `init` runs.
    struct Restic {
        open: i32,
        stderr: &'static str,
        initialized: Cell<bool>,
        commands: RefCell<Vec<String>>,
    }

    impl Restic {
        fn new(open: i32, stderr: &'static str) -> Self {
            Self {
                open,
                stderr,
                initialized: Cell::new(false),
                commands: RefCell::new(vec![]),
            }
        }
        fn ran(&self, command: &str) -> bool {
            self.commands.borrow().iter().any(|ran| ran == command)
        }
    }

    impl ToolRunner for Restic {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            let argv: Vec<String> = request
                .argv
                .iter()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect();
            let command = ["init", "cat", "key"]
                .into_iter()
                .find(|command| argv.iter().any(|arg| arg == command))
                .unwrap_or("other");
            self.commands.borrow_mut().push(command.to_owned());
            let returncode = match command {
                "init" => {
                    self.initialized.set(true);
                    0
                }
                "cat" if self.initialized.get() => 0,
                "cat" => self.open,
                _ => 0,
            };
            Ok(ToolOutput {
                returncode,
                stdout: json!({"id":"b".repeat(64)}).to_string().into_bytes(),
                stderr: self.stderr.as_bytes().to_vec(),
            })
        }
    }

    fn destination(repository: &str, key: &str) -> Destination {
        Destination {
            repository: repository.into(),
            backend: "s3".into(),
            credentials: serde_json::from_value(
                json!({"access_key_id": key, "secret_access_key": "SECRET"}),
            )
            .unwrap(),
        }
    }

    fn journal_with_backup_on() -> tempfile::TempDir {
        let journal = tempfile::tempdir().unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        set_destination(journal.path(), &destination("s3:host/bucket/old", "OLD")).unwrap();
        set_mode(journal.path(), "byo").unwrap();
        set_enabled(journal.path(), true).unwrap();
        journal
    }

    fn edit(
        journal: &Path,
        restic: &Restic,
        next: &Destination,
        confirm: bool,
    ) -> Result<(DestinationChange, DestinationStatus), DestinationEditRefusal> {
        let confirmed = EditConfirmations {
            new_repository: confirm,
            existing_backup: false,
        };
        edit_destination(
            restic,
            journal,
            next,
            Path::new("/fixture/restic"),
            confirmed,
        )
    }

    #[test]
    fn a_key_rotation_saves_only_when_the_new_key_opens_the_same_backup() {
        let journal = journal_with_backup_on();
        let rotated = destination("s3:host/bucket/old", "NEW");

        let refused = Restic::new(12, "");
        assert!(matches!(
            edit(journal.path(), &refused, &rotated, false),
            Err(DestinationEditRefusal::Unusable(DestinationStatus {
                reason_code: "backup_key_refused",
                ..
            }))
        ));
        assert_eq!(
            get_destination(journal.path())
                .unwrap()
                .unwrap()
                .credentials["access_key_id"],
            "OLD"
        );

        let opens = Restic::new(0, "");
        let (change, _) = edit(journal.path(), &opens, &rotated, false).unwrap();
        assert_eq!(change, DestinationChange::Credentials);
        assert!(!opens.ran("init"));
        assert!(get_destination(journal.path()).unwrap().unwrap() == rotated);
    }

    #[test]
    fn a_different_repository_needs_confirmation_before_any_tool_runs() {
        let journal = journal_with_backup_on();
        let restic = Restic::new(10, "");
        assert!(matches!(
            edit(
                journal.path(),
                &restic,
                &destination("s3:host/bucket/new", "OLD"),
                false
            ),
            Err(DestinationEditRefusal::NeedsConfirmation)
        ));
        assert!(restic.commands.borrow().is_empty());
        assert_eq!(
            get_destination(journal.path()).unwrap().unwrap().repository,
            "s3:host/bucket/old"
        );
    }

    #[test]
    fn a_confirmed_repository_starts_a_backup_there_but_never_creates_a_bucket() {
        let journal = journal_with_backup_on();
        let typo = Destination {
            repository: "b2:typo:journal".into(),
            backend: "b2".into(),
            credentials: serde_json::from_value(json!({"account_id":"ID","account_key":"KEY"}))
                .unwrap(),
        };
        let missing_bucket = Restic::new(
            10,
            "Fatal: repository does not exist at b2:typo:journal: repository does not exist\n",
        );
        assert!(matches!(
            edit(journal.path(), &missing_bucket, &typo, true),
            Err(DestinationEditRefusal::Unusable(DestinationStatus {
                reason_code: "bucket_not_found",
                ..
            }))
        ));
        assert!(!missing_bucket.ran("init"));
        assert_eq!(
            get_destination(journal.path()).unwrap().unwrap().repository,
            "s3:host/bucket/old"
        );

        let empty_bucket = Restic::new(10, "");
        let moved = destination("s3:host/bucket/new", "OLD");
        let (change, _) = edit(journal.path(), &empty_bucket, &moved, true).unwrap();
        assert_eq!(change, DestinationChange::Repository);
        assert!(empty_bucket.ran("init"));
        assert_eq!(
            solstone_core_backup::observed_repository(journal.path()),
            Some("b".repeat(64))
        );
        assert!(get_destination(journal.path()).unwrap().unwrap() == moved);
    }

    /// Only the recovery key opens it, and it holds one snapshot.
    struct Recovered {
        daily: String,
        added: Cell<bool>,
    }
    impl ToolRunner for Recovered {
        fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
            let daily = request
                .env
                .values()
                .any(|value| value.to_string_lossy() == self.daily);
            let ran = |word: &str| request.argv.iter().any(|arg| arg == word);
            self.added.set(self.added.get() || ran("key"));
            assert!(!ran("init"));
            Ok(ToolOutput {
                returncode: if daily && !self.added.get() { 12 } else { 0 },
                stdout: if ran("list") {
                    b"ab12".to_vec()
                } else {
                    vec![]
                },
                stderr: vec![],
            })
        }
    }

    #[test]
    fn a_backup_only_the_recovery_key_opens_needs_its_own_yes() {
        let journal = journal_with_backup_on();
        let restic = Recovered {
            daily: get_keys(journal.path()).unwrap().unwrap().daily_key,
            added: Cell::new(false),
        };
        let next = destination("s3:host/bucket/earlier", "OLD");
        let edit = |existing_backup| {
            edit_destination(
                &restic,
                journal.path(),
                &next,
                Path::new("/fixture/restic"),
                EditConfirmations {
                    new_repository: true,
                    existing_backup,
                },
            )
        };
        assert!(matches!(
            edit(false),
            Err(DestinationEditRefusal::Unusable(DestinationStatus {
                reason_code: "existing_backup",
                ..
            }))
        ));
        assert!(!restic.added.get());
        assert_eq!(
            get_destination(journal.path()).unwrap().unwrap().repository,
            "s3:host/bucket/old"
        );
        edit(true).unwrap();
        assert!(restic.added.get());
        assert!(get_destination(journal.path()).unwrap().unwrap() == next);
    }

    #[test]
    fn nothing_is_edited_unless_own_storage_backup_is_on() {
        let journal = journal_with_backup_on();
        set_enabled(journal.path(), false).unwrap();
        let restic = Restic::new(0, "");
        assert!(matches!(
            edit(
                journal.path(),
                &restic,
                &destination("s3:host/bucket/old", "NEW"),
                false
            ),
            Err(DestinationEditRefusal::NotEditable)
        ));
        set_enabled(journal.path(), true).unwrap();
        set_mode(journal.path(), "operated").unwrap();
        assert!(matches!(
            edit(
                journal.path(),
                &restic,
                &destination("s3:host/bucket/old", "NEW"),
                false
            ),
            Err(DestinationEditRefusal::NotEditable)
        ));
        assert!(restic.commands.borrow().is_empty());
    }

    #[test]
    fn a_backup_this_key_cannot_open_is_never_set_up_over_and_a_no_op_runs_nothing() {
        let journal = journal_with_backup_on();
        let theirs = Restic::new(12, "");
        assert!(matches!(
            edit(
                journal.path(),
                &theirs,
                &destination("s3:host/bucket/theirs", "OLD"),
                true
            ),
            Err(DestinationEditRefusal::Unusable(DestinationStatus {
                reason_code: "repository_key_refused",
                ..
            }))
        ));
        assert!(!theirs.ran("init") && !theirs.ran("key"));
        let restic = Restic::new(0, "");
        assert!(matches!(
            edit(
                journal.path(),
                &restic,
                &destination("s3:host/bucket/old", "OLD"),
                false
            ),
            Err(DestinationEditRefusal::Unchanged)
        ));
        assert!(restic.commands.borrow().is_empty());
    }
}
