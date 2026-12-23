// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an owner's own storage is to this journal, and turning backup on there.
//!
//! Turning a backup off deletes what it held and keeps the repository, whose
//! recovery key this journal still has. Turning it on again makes a new daily
//! key, so the recovery key is what opens the storage then.
//!
//! **That the recovery key opens it doesn't mean nobody else uses it.** A copy of
//! this journal on another computer has the same key, and may be backing up
//! there. So a repository with a backup in it is joined only when the owner says
//! so, and no key in it is ever removed.
//!
//! Every call here has a limit: restic goes on trying a bucket that doesn't
//! exist for about 15 minutes.

use std::io;
use std::time::Duration;

use solstone_core_backup::{BackupError, Destination};

use crate::destination::{DestinationStatus, open_repository, status_for};
use crate::repo::{
    RepoError, ResticKeyError, add_key_from, backend, create_repository, ensure_recovery_key,
    listed_ids,
};
use crate::runner::{ResticInvocation, ResticResult, RunnerError, ToolRunner, run_restic};

/// For a call that only reads.
pub const LOOK_LIMIT: Duration = Duration::from_secs(60);
/// For a call that writes. Longer, because a set-up cut short between its key
/// and its config leaves a folder restic won't set up again (`HalfMade`).
const WRITE_LIMIT: Duration = Duration::from_secs(300);

/// This journal's saved keys. Either may be missing.
#[derive(Clone, Copy, Default)]
pub struct OwnKeys<'a> {
    pub daily: Option<&'a str>,
    pub recovery: Option<&'a str>,
}

/// An owner's own storage, as this journal's keys find it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnRepository {
    /// Reached, with no repository in it.
    Missing(DestinationStatus),
    /// The daily key opens it.
    Open(DestinationStatus),
    /// Only the recovery key opens it: it belongs to this journal or a copy of it.
    Ours { backups: bool },
    /// Neither key opens it.
    KeysRefused,
    /// Nothing was learned about whose it is.
    Unknown(DestinationStatus),
}

impl OwnRepository {
    /// What the owner is told about the destination.
    pub fn status(&self) -> DestinationStatus {
        match self {
            Self::Missing(status) | Self::Open(status) | Self::Unknown(status) => status.clone(),
            Self::Ours { backups: false } => DestinationStatus {
                reachable: true,
                repo_exists: true,
                reason_code: "repo_exists",
                message_id: "journal.window.backup.response.destination.result.message.backup.repository.is.reachable",
            },
            Self::Ours { backups: true } => DestinationStatus {
                reachable: true,
                repo_exists: true,
                reason_code: "existing_backup",
                message_id: "journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup",
            },
            // The restic linked on iPhone gives storage that refuses the credentials
            // the same answer, so what's said there covers both.
            Self::KeysRefused if cfg!(target_os = "ios") => DestinationStatus {
                reachable: true,
                repo_exists: true,
                reason_code: "auth_failed",
                message_id: "journal.window.backup.response.destination.result.message.repository.password.was.rejected",
            },
            Self::KeysRefused => DestinationStatus {
                reachable: true,
                repo_exists: true,
                reason_code: "repository_key_refused",
                message_id: "journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open",
            },
        }
    }
}

/// Whether a destination with this result can be saved in first setup. One that
/// can't be used isn't, so a mistyped bucket never replaces a working one.
pub fn destination_usable(reason_code: &str) -> bool {
    !matches!(
        reason_code,
        "unreachable" | "timeout" | "bucket_not_found" | "auth_failed" | "repository_key_refused"
    )
}

/// Look at an owner's own storage. Writes nothing. An error means restic never
/// started, so nothing was learned about the destination.
pub fn own_repository<'invocation>(
    runner: &dyn ToolRunner,
    destination: &Destination,
    keys: OwnKeys<'_>,
    restic: impl Into<ResticInvocation<'invocation>>,
) -> Result<OwnRepository, BackupError> {
    let restic = restic.into();
    // A journal with no key yet still learns whether the storage is there and
    // empty, by a key that opens nothing.
    let unused;
    let first = match keys.daily.or(keys.recovery) {
        Some(key) => key,
        None => {
            unused = solstone_core_backup::generate_daily_key()?;
            &unused
        }
    };
    let look = |key: &str| {
        answered(open_repository(
            runner,
            destination,
            key,
            restic,
            Some(LOOK_LIMIT),
        )?)
        .map(|answer| status_for(destination, answer.returncode, &answer.stderr))
    };
    let status = look(first)?;
    if status.reason_code == "repo_exists" && keys.daily.is_some() {
        return Ok(OwnRepository::Open(status));
    }
    let recovered = match (status.reason_code, keys.daily, keys.recovery) {
        ("repo_missing", ..) => return Ok(OwnRepository::Missing(status)),
        ("repo_exists", ..) => status,
        // Credentials the storage itself refuses are the same word, with no
        // repository seen. (Not on iPhone: see `status`.)
        ("auth_failed", ..) if !status.repo_exists => return Ok(OwnRepository::Unknown(status)),
        ("auth_failed", Some(_), Some(recovery)) => look(recovery)?,
        ("auth_failed", ..) => return Ok(OwnRepository::KeysRefused),
        _ => return Ok(OwnRepository::Unknown(status)),
    };
    let Some(recovery) = keys.recovery else {
        return Ok(OwnRepository::KeysRefused);
    };
    match recovered.reason_code {
        "repo_exists" => match holds_backups(runner, destination, recovery, restic)? {
            Ok(backups) => Ok(OwnRepository::Ours { backups }),
            Err(status) => Ok(OwnRepository::Unknown(status)),
        },
        "auth_failed" if recovered.repo_exists => Ok(OwnRepository::KeysRefused),
        _ => Ok(OwnRepository::Unknown(recovered)),
    }
}

/// What restic answered. A call that was stopped, or went wrong after restic
/// started, or that the restic linked on iPhone refused, is a failed one: nothing
/// says the destination can be used.
fn answered(call: Result<ResticResult, RunnerError>) -> Result<ResticResult, BackupError> {
    let returncode = match call {
        Ok(answer) => return Ok(answer),
        Err(error) if never_started(&error) => return Err(BackupError::InvalidDestinationShape),
        Err(RunnerError::Process(error)) if error.kind() == io::ErrorKind::TimedOut => 124,
        Err(_) => 1,
    };
    Ok(ResticResult {
        returncode,
        stdout: String::new(),
        stderr: String::new(),
        json: None,
        argv: vec![],
    })
}

/// Whether restic could not be run at all. Any error that isn't known to mean
/// that counts as a call that failed.
fn never_started(error: &RunnerError) -> bool {
    let RunnerError::Process(error) = error else {
        return true;
    };
    match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied | io::ErrorKind::InvalidInput => {
            true
        }
        io::ErrorKind::Unsupported => !cfg!(target_os = "ios"),
        _ => false,
    }
}

/// Whether any snapshot is in there, or why that can't be told.
fn holds_backups(
    runner: &dyn ToolRunner,
    destination: &Destination,
    recovery: &str,
    restic: ResticInvocation<'_>,
) -> Result<Result<bool, DestinationStatus>, BackupError> {
    // `restic snapshots` exits 0 with an empty list when the listing itself
    // failed; `restic list` doesn't. The restic linked on iPhone has only the
    // first, and there it fails when the listing does.
    let linked = restic.executable_path().is_none();
    let args: &[&str] = if linked {
        &["snapshots"]
    } else {
        &["list", "snapshots"]
    };
    let listing = answered(run_restic(
        runner,
        &args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(),
        &destination.repository,
        recovery,
        restic,
        Some(&backend(destination)?),
        linked,
        None,
        Some(LOOK_LIMIT),
        &[],
    ))?;
    Ok(match any_listed(&listing, linked) {
        Some(any) => Ok(any),
        None => Err(status_for(
            destination,
            // An answer that can't be read is no better than none.
            if listing.returncode == 0 {
                1
            } else {
                listing.returncode
            },
            &listing.stderr,
        )),
    })
}

/// Whether a listing names a snapshot: a line each, or a catalog. `None` when it
/// failed or isn't one.
fn any_listed(listing: &ResticResult, catalog: bool) -> Option<bool> {
    if listing.returncode != 0 {
        return None;
    }
    if catalog {
        return Some(!listing.json.as_ref()?.as_array()?.is_empty());
    }
    Some(!listed_ids(&listing.stdout)?.is_empty())
}

/// Why a backup in the owner's own storage couldn't be turned on. Nothing the
/// storage held was removed.
#[derive(Debug)]
pub enum OwnSetupRefusal {
    /// The storage as it was found can't be used, or needs the owner's yes.
    Found(DestinationStatus),
    Failed(RepoError),
}

impl From<RepoError> for OwnSetupRefusal {
    fn from(error: RepoError) -> Self {
        Self::Failed(error)
    }
}

impl OwnSetupRefusal {
    pub fn reason_code(&self) -> &'static str {
        match self {
            Self::Found(status) => status.reason_code,
            Self::Failed(RepoError::Unusable(status)) => status.reason_code,
            Self::Failed(RepoError::HalfMade) => "setup_cut_short",
            Self::Failed(RepoError::Key(ResticKeyError { returncode })) => {
                crate::runner::reason_for_returncode(*returncode)
            }
            Self::Failed(_) => "failed",
        }
    }
}

/// Make an owner's own storage ready for this journal's daily key.
///
/// A backup already in there that only the recovery key opens is joined only
/// with `use_existing`, the owner's answer. What is in there is read again here,
/// never taken from an earlier look.
pub fn init_own_repository<'invocation>(
    runner: &dyn ToolRunner,
    destination: &Destination,
    daily: &str,
    recovery: &str,
    restic: impl Into<ResticInvocation<'invocation>>,
    use_existing: bool,
) -> Result<OwnRepository, OwnSetupRefusal> {
    let restic = restic.into();
    let keys = OwnKeys {
        daily: Some(daily),
        recovery: Some(recovery),
    };
    let found = own_repository(runner, destination, keys, restic).map_err(RepoError::from)?;
    match &found {
        OwnRepository::Missing(_) => create_repository(
            runner,
            destination,
            daily,
            recovery,
            restic,
            Some(LOOK_LIMIT),
            Some(WRITE_LIMIT),
        )?,
        OwnRepository::Open(_) => ensure_recovery_key(
            runner,
            destination,
            daily,
            recovery,
            restic,
            Some(LOOK_LIMIT),
            Some(WRITE_LIMIT),
        )?,
        OwnRepository::Ours { backups } if use_existing || !backups => {
            add_key_from(
                runner,
                destination,
                recovery,
                daily,
                restic,
                Some(LOOK_LIMIT),
                Some(WRITE_LIMIT),
            )?;
        }
        _ => return Err(OwnSetupRefusal::Found(found.status())),
    }
    Ok(found)
}

#[cfg(test)]
#[path = "own_repository_tests.rs"]
mod tests;
