// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Forget every snapshot in an owner's own restic repository, under the original
//! teardown budget and the same coverage checks as operated storage.

#[cfg(not(target_os = "ios"))]
use std::collections::BTreeMap;
#[cfg(not(target_os = "ios"))]
use std::io;
use std::path::Path;
use std::time::Duration;

#[cfg(any(target_os = "android", target_os = "ios"))]
use solstone_core_backup::archive_admission::ArchiveCancellation;
#[cfg(not(target_os = "ios"))]
use solstone_core_backup::lock_wait::repository_lock_wait;

use super::{
    RemoteTeardownDisposition, RemoteTeardownPhase, TeardownOperation, TeardownRemoteRefusal,
};
#[cfg(not(target_os = "ios"))]
use crate::repo::listed_ids;
#[cfg(not(target_os = "ios"))]
use crate::restore_catalog::is_full_lower_hex_id;
#[cfg(not(target_os = "ios"))]
use crate::runner::{
    ResticResult, ToolOutput, ToolRequest, ToolRunner, reason_for_returncode, run_restic,
};
use crate::teardown_admission::{CarrierTeardownAdmission, TeardownReader};

const RETENTION_CHECK_TIMEOUT: Duration = Duration::from_secs(30);
#[cfg(not(target_os = "ios"))]
const ID_TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// Snapshot ids one `forget` names. Offload makes a snapshot per recording, and
/// the shortest command line, Windows', holds about 500 full ids.
#[cfg(not(target_os = "ios"))]
const FORGET_BATCH: usize = 256;
/// How long a delete waits for another user of the repository. This computer's
/// own jobs are kept out, so it can only be another computer, and the owner is
/// waiting to see backup turned off.
#[cfg(not(target_os = "ios"))]
const RETRY_LOCK: Duration = Duration::from_secs(5 * 60);

#[cfg(any(target_os = "android", target_os = "ios"))]
struct RetentionTransport<'a>(&'a TeardownOperation);

#[cfg(any(target_os = "android", target_os = "ios"))]
impl crate::hosted_runtime::HttpTransport for RetentionTransport<'_> {
    fn execute(
        &self,
        request: &crate::hosted_runtime::HttpRequest,
    ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError> {
        self.0
            .request(request.clone())
            .map_err(|_| crate::hosted_runtime::HttpError::Other)
    }

    fn execute_cancellable(
        &self,
        request: &crate::hosted_runtime::HttpRequest,
        cancellation: &ArchiveCancellation,
    ) -> Result<crate::hosted_runtime::HttpResponse, crate::hosted_runtime::HttpError> {
        if cancellation.is_cancelled() {
            return Err(crate::hosted_runtime::HttpError::Other);
        }
        self.execute(request)
    }
}

/// Every restic child honours the teardown's cancellation where the platform can stop it.
#[cfg(not(target_os = "ios"))]
struct Cancellable<'a> {
    operation: &'a TeardownOperation,
    #[cfg(feature = "test-support")]
    repository: &'a str,
}
#[cfg(not(target_os = "ios"))]
impl ToolRunner for Cancellable<'_> {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if self.operation.cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "teardown cancelled",
            ));
        }
        #[cfg(target_os = "android")]
        let bounded_request = {
            use solstone_core_spp_attest::android_service_tools::{
                AndroidServiceToolRole, resolve_admitted_android_service_tool,
                revalidate_installed_android_service_tools,
            };
            revalidate_installed_android_service_tools().map_err(|error| {
                io::Error::new(io::ErrorKind::PermissionDenied, error.to_string())
            })?;
            let admitted = resolve_admitted_android_service_tool(AndroidServiceToolRole::Restic)
                .map_err(|error| {
                    io::Error::new(io::ErrorKind::PermissionDenied, error.to_string())
                })?;
            if request.program != admitted.as_os_str() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "unadmitted teardown executable",
                ));
            }
            let mut bounded = request.clone();
            // Admission hashing must not renew the original child's end.
            let remaining = self.operation.remaining().map_err(|_| {
                io::Error::new(io::ErrorKind::Interrupted, "teardown budget exhausted")
            })?;
            bounded.timeout = Some(bounded.timeout.unwrap_or(remaining).min(remaining));
            bounded
        };
        #[cfg(target_os = "android")]
        let request = &bounded_request;
        #[cfg(feature = "test-support")]
        if let Some(stand_in) = crate::test_support::teardown_restic_for(self.repository) {
            return stand_in.run(request);
        }
        crate::runner::SystemToolRunner.run_cancellable(request, &self.operation.cancellation)
    }
}

/// The package's restic, for a turn-off of the backup at `repository`.
#[cfg(not(target_os = "ios"))]
pub fn resolve_restic(repository: &str) -> Option<std::path::PathBuf> {
    let executable = std::env::current_exe().ok()?;
    #[cfg(all(feature = "test-support", not(target_os = "android")))]
    if crate::test_support::teardown_restic_for(repository).is_some() {
        return Some(executable);
    }
    let _ = repository;
    crate::resolve_restic_member(&executable).ok()
}

/// A backup's repository and the package's restic, for one turn-off.
#[cfg(not(target_os = "ios"))]
pub(super) struct Repository {
    restic: std::path::PathBuf,
    location: String,
    password: String,
    /// Opens it too, and may be the only key a delete that was cut short left.
    recovery: String,
    env: BTreeMap<String, Option<String>>,
}

#[cfg(not(target_os = "ios"))]
impl Repository {
    pub(super) fn of(
        destination: &solstone_core_backup::Destination,
        keys: &solstone_core_backup::BackupKeys,
        restic: &Path,
    ) -> Option<Self> {
        Some(Self {
            restic: restic.to_owned(),
            location: destination.repository.clone(),
            password: keys.daily_key.clone(),
            recovery: keys.recovery_key.clone(),
            env: crate::engine::value_env(destination)?,
        })
    }

    pub(super) fn run(
        &self,
        operation: &TeardownOperation,
        args: &[String],
        json: bool,
        limit: Option<Duration>,
    ) -> Result<ResticResult, TeardownRemoteRefusal> {
        self.run_with(&self.password, operation, args, json, limit)
    }

    fn run_with(
        &self,
        password: &str,
        operation: &TeardownOperation,
        args: &[String],
        json: bool,
        limit: Option<Duration>,
    ) -> Result<ResticResult, TeardownRemoteRefusal> {
        let remaining = operation
            .remaining()
            .map_err(TeardownRemoteRefusal::Operation)?;
        let result = run_restic(
            &Cancellable {
                operation,
                #[cfg(feature = "test-support")]
                repository: &self.location,
            },
            args,
            &self.location,
            password,
            self.restic.as_path(),
            Some(&self.env),
            json,
            None,
            Some(limit.map_or(remaining, |limit| limit.min(remaining))),
            &[],
        );
        operation
            .remaining()
            .map_err(TeardownRemoteRefusal::Operation)?;
        result.map_err(|_| TeardownRemoteRefusal::Restic {
            reason: "failed",
            said: None,
        })
    }

    /// The repository's own id, which only something that opens it can read.
    pub(super) fn id(&self, operation: &TeardownOperation) -> Option<String> {
        let args = ["cat".into(), "config".into(), "--no-lock".into()];
        [&self.password, &self.recovery]
            .into_iter()
            .find_map(|key| {
                let read = self.run_with(key, operation, &args, true, Some(ID_TIMEOUT));
                let config = succeeded(read.ok()?).ok()?.json?;
                let id = config.get("id")?.as_str()?;
                is_full_lower_hex_id(id).then(|| id.to_owned())
            })
    }

    /// The ids of every one of `what` the repository holds. `restic snapshots`
    /// exits 0 with an empty list when the listing failed, and leaves out a
    /// snapshot it can't read. `restic list` does neither. It takes no lock, so
    /// one that a killed delete left behind doesn't stop it.
    pub(super) fn list(
        &self,
        operation: &TeardownOperation,
        what: &str,
    ) -> Result<Vec<String>, TeardownRemoteRefusal> {
        let args = ["list".into(), what.into(), "--no-lock".into()];
        let listing = succeeded(self.run(operation, &args, false, None)?)?;
        listed_ids(&listing.stdout).ok_or(TeardownRemoteRefusal::Protocol(
            super::TeardownProtocolRefusal::Malformed,
        ))
    }

    /// Run one call that deletes. It counts as an attempt unless restic answered
    /// that it never got in: the repository was locked, or isn't there.
    fn delete(
        &self,
        operation: &mut TeardownOperation,
        mut args: Vec<String>,
    ) -> Result<(), TeardownRemoteRefusal> {
        let left = operation
            .remaining()
            .map_err(TeardownRemoteRefusal::Operation)?;
        args.extend(delete_retry_lock(left));
        operation.report.phase = RemoteTeardownPhase::Deleting;
        let result = self.run(operation, &args, false, None);
        if !matches!(&result, Ok(done) if matches!(done.returncode, 10 | 11)) {
            operation.report.delete_attempts += 1;
        }
        succeeded(result?)?;
        operation.report.delete_confirmations += 1;
        Ok(())
    }
}

#[cfg(not(target_os = "ios"))]
fn delete_retry_lock(left: Duration) -> [String; 2] {
    let wait = repository_lock_wait(left).min(RETRY_LOCK);
    ["--retry-lock".into(), format!("{}s", wait.as_secs())]
}

#[cfg(not(target_os = "ios"))]
pub(super) fn succeeded(result: ResticResult) -> Result<ResticResult, TeardownRemoteRefusal> {
    match result.returncode {
        0 => Ok(result),
        code => Err(TeardownRemoteRefusal::Restic {
            reason: reason_for_returncode(code),
            said: result.error_text,
        }),
    }
}

impl TeardownOperation {
    /// Operated storage runs the hosted wipe; own storage, with the package's restic,
    /// forgets every snapshot in the owner's repository.
    pub fn run_remote_for(
        &mut self,
        admission: &CarrierTeardownAdmission,
        reader: &mut TeardownReader<'_>,
        version: &str,
        own_storage_restic: Option<&Path>,
    ) -> Result<RemoteTeardownDisposition, TeardownRemoteRefusal> {
        match own_storage_restic {
            Some(restic) => self.run_remote_own_storage(admission, reader, restic),
            None => self.run_remote(admission, reader, version),
        }
    }

    /// List, recheck coverage, forget every snapshot, prune, and confirm that no
    /// snapshot and no data remain. The prune always runs: an empty list is also
    /// what an upload that never finished leaves, and a delete that was cut short.
    /// Its exit code isn't enough: restic exits 0 when it couldn't delete a data
    /// file. The repository itself (config and keys) is left in place.
    pub fn run_remote_own_storage(
        &mut self,
        admission: &CarrierTeardownAdmission,
        reader: &mut TeardownReader<'_>,
        restic_path: &Path,
    ) -> Result<RemoteTeardownDisposition, TeardownRemoteRefusal> {
        if self.report.phase != RemoteTeardownPhase::NotStarted {
            return Err(TeardownRemoteRefusal::AlreadyAttempted);
        }
        self.remaining().map_err(TeardownRemoteRefusal::Operation)?;
        admission
            .check(reader)
            .map_err(TeardownRemoteRefusal::Admission)?;
        #[cfg(target_os = "ios")]
        {
            let _ = restic_path;
            Err(TeardownRemoteRefusal::DestinationUnavailable)
        }
        #[cfg(not(target_os = "ios"))]
        {
            let configuration = admission.configuration();
            if configuration.binding().is_some() {
                return Err(TeardownRemoteRefusal::DestinationUnavailable);
            }
            let (Some(destination), Some(keys)) =
                (configuration.destination(), configuration.keys())
            else {
                return Err(TeardownRemoteRefusal::DestinationUnavailable);
            };
            let repository = Repository::of(destination, keys, restic_path)
                .ok_or(TeardownRemoteRefusal::DestinationUnavailable)?;
            self.report.phase = RemoteTeardownPhase::Inventory;
            // First, so that storage that can't be reached is found out only once.
            let ids = repository.list(self, "snapshots")?;
            self.only_what_it_may_take(ids.iter().map(String::as_str))?;
            // Clears only locks whose owner is gone, never a live one. A delete that
            // was killed leaves one behind. If this fails, the calls below say why.
            let _ = repository.run(
                self,
                &["unlock".into()],
                false,
                Some(Duration::from_secs(crate::engine::UNLOCK_TIMEOUT_SECONDS)),
            );
            // Read-only and never a refusal: the answer goes to the owner, not the gate.
            let check = self
                .remaining()
                .map_err(TeardownRemoteRefusal::Operation)?
                .min(RETENTION_CHECK_TIMEOUT);
            let amz_date = jiff::Timestamp::new(self.clock.now_unix(), 0)
                .map_err(|_| TeardownRemoteRefusal::Timestamp)?
                .strftime("%Y%m%dT%H%M%SZ")
                .to_string();
            #[cfg(target_os = "android")]
            let retention_transport = RetentionTransport(self);
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            let retention_transport = crate::hosted_runtime::UreqHttpTransport;
            self.report.storage_retention = Some(super::retention::observe(
                destination,
                &retention_transport,
                &self.cancellation,
                check,
                &amz_date,
            ));
            self.remaining().map_err(TeardownRemoteRefusal::Operation)?;
            for batch in ids.chunks(FORGET_BATCH) {
                admission
                    .check(reader)
                    .map_err(TeardownRemoteRefusal::Admission)?;
                let mut args = vec!["forget".to_owned()];
                args.extend_from_slice(batch);
                repository.delete(self, args)?;
            }
            admission
                .check(reader)
                .map_err(TeardownRemoteRefusal::Admission)?;
            repository.delete(self, vec!["prune".into()])?;
            admission
                .check(reader)
                .map_err(TeardownRemoteRefusal::Admission)?;
            self.report.phase = RemoteTeardownPhase::Confirming;
            for what in ["snapshots", "packs"] {
                if !repository.list(self, what)?.is_empty() {
                    return Err(TeardownRemoteRefusal::Residual);
                }
            }
            self.report.objects_empty = true;
            self.report.uploads_empty = true;
            self.report.phase = RemoteTeardownPhase::Wiped;
            Ok(RemoteTeardownDisposition::Wiped)
        }
    }

    #[cfg(target_os = "ios")]
    pub fn observe_ios_retention(
        &mut self,
        destination: &solstone_core_backup::Destination,
    ) -> Result<(), TeardownRemoteRefusal> {
        let check = self
            .remaining()
            .map_err(TeardownRemoteRefusal::Operation)?
            .min(RETENTION_CHECK_TIMEOUT);
        let amz_date = jiff::Timestamp::new(self.clock.now_unix(), 0)
            .map_err(|_| TeardownRemoteRefusal::Timestamp)?
            .strftime("%Y%m%dT%H%M%SZ")
            .to_string();
        let retention_transport = RetentionTransport(self);
        self.report.storage_retention = Some(super::retention::observe(
            destination,
            &retention_transport,
            &self.cancellation,
            check,
            &amz_date,
        ));
        Ok(())
    }
}

#[cfg(all(test, not(target_os = "ios")))]
mod tests {
    use super::*;

    #[test]
    fn a_delete_waits_five_minutes_and_always_less_than_turning_off_has_left() {
        for (left, wait) in [(7200, "300s"), (600, "300s"), (180, "90s"), (1, "0s")] {
            assert_eq!(
                delete_retry_lock(Duration::from_secs(left)),
                ["--retry-lock", wait]
            );
        }
    }
}
