// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared, argv-sensitive restore fixtures for dependent crate tests.

use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde_json::Value;
use solstone_core_backup::BackupError;

use crate::engine::RestoreRecorder;
use crate::runner::{ToolOutput, ToolRequest, ToolRunner};

const RESTIC_VERSION: &str = "0.19.0";

const REFUSED_LATEST_EXIT: i32 = 97;
const REFUSED_UNEXPECTED_EXIT: i32 = 98;

/// A startup-only lookup fixture for an exact test in a fresh Android process.
/// The production permanent owner, busy slot, deadline and transport remain in use.
#[cfg(target_os = "android")]
pub fn android_dns_lookup_before_start(
    lookup: fn(&str, u16, ureq::config::IpFamily) -> io::Result<Vec<std::net::SocketAddr>>,
) -> Result<(), &'static str> {
    crate::controlled_http::android_dns::fixture_lookup_before_start(lookup)
}

#[cfg(target_os = "android")]
pub fn android_dns_lookup_idle() -> bool {
    crate::controlled_http::android_dns::fixture_idle()
}

type TeardownRestic = std::sync::Arc<dyn ToolRunner + Send + Sync>;
static TEARDOWN_RESTIC: Mutex<std::collections::BTreeMap<String, TeardownRestic>> =
    Mutex::new(std::collections::BTreeMap::new());

/// Answers a turn-off's restic calls for one repository until dropped. HTTP, the
/// operation budget, coverage, locks and local effects stay in production, and
/// Android still admits its real tool first.
#[must_use]
pub struct TeardownResticFixture(String);

pub fn teardown_restic(
    repository: &str,
    runner: impl ToolRunner + Send + Sync + 'static,
) -> TeardownResticFixture {
    let replaced = TEARDOWN_RESTIC
        .lock()
        .unwrap()
        .insert(repository.to_owned(), std::sync::Arc::new(runner));
    assert!(replaced.is_none(), "one stand-in per repository");
    TeardownResticFixture(repository.to_owned())
}

impl Drop for TeardownResticFixture {
    fn drop(&mut self) {
        TEARDOWN_RESTIC.lock().unwrap().remove(&self.0);
    }
}

/// An owner's storage with one upload in it that no record of the journal names,
/// until a turn-off forgets it.
#[derive(Default)]
pub struct UnnamedUpload(std::sync::atomic::AtomicBool);

impl ToolRunner for UnnamedUpload {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        use std::sync::atomic::Ordering;
        let id = "b".repeat(64);
        let gone = self.0.load(Ordering::SeqCst);
        let words: Vec<_> = request.argv.iter().map(|word| word.to_str()).collect();
        let stdout = match words[..] {
            [Some("list"), Some("snapshots"), ..] if !gone => id,
            [Some("snapshots"), ..] if !gone => serde_json::json!([{
                "id":id, "time":"2026-03-02T12:00:00Z", "tags":["solstone-archive"],
                "paths":["/stage/audio.flac"],
                "summary":{"total_files_processed":1, "total_bytes_processed":12_000_000},
            }])
            .to_string(),
            [Some("forget"), ..] => {
                self.0.store(true, Ordering::SeqCst);
                String::new()
            }
            _ => String::new(),
        };
        Ok(ToolOutput {
            returncode: 0,
            stdout: stdout.into_bytes(),
            stderr: Vec::new(),
        })
    }
}

pub(crate) fn teardown_restic_for(repository: &str) -> Option<TeardownRestic> {
    TEARDOWN_RESTIC.lock().unwrap().get(repository).cloned()
}

/// Whether a stand-in answers for a repository on this server.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn teardown_restic_at(host: &str, port: u16) -> bool {
    let server = format!("s3:http://{host}:{port}/");
    let stand_ins = TEARDOWN_RESTIC.lock().unwrap();
    stand_ins.keys().any(|key| key.starts_with(&server))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
static LOOPBACK: Mutex<std::collections::BTreeSet<std::net::SocketAddr>> =
    Mutex::new(std::collections::BTreeSet::new());

/// A test's own server on this machine, which requests may reach until this is
/// dropped. The package's resolver is the one part of a request left out.
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[must_use]
pub struct LoopbackAddress(std::net::SocketAddr);

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn hold_loopback_address(address: std::net::SocketAddr) -> LoopbackAddress {
    assert!(address.ip().is_loopback(), "{address} is not this machine");
    LOOPBACK.lock().unwrap().insert(address);
    LoopbackAddress(address)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl Drop for LoopbackAddress {
    fn drop(&mut self) {
        LOOPBACK.lock().unwrap().remove(&self.0);
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn loopback_address_held(host: &str, port: u16) -> bool {
    host.parse().is_ok_and(|address| {
        LOOPBACK
            .lock()
            .unwrap()
            .contains(&std::net::SocketAddr::new(address, port))
    })
}

/// Install the actual packaged closure for a native libtest process. This uses
/// the same immutable pin, manifest, receipt and load-closure checks as startup.
#[cfg(target_os = "android")]
pub fn install_packaged_android_test_tools(native: &Path, assets: &Path) {
    solstone_core_spp_attest::android_service_tools::install_android_service_tools(
        native,
        &assets.join("resources"),
        &std::fs::read(assets.join("manifest.json")).unwrap(),
        &std::fs::read(assets.join("mobile-native-build.json")).unwrap(),
    )
    .unwrap();
}

type OwnedReadAdmissionHook = Box<dyn FnOnce()>;
thread_local! {
    static OWNED_READ_ADMISSION_HOOK: std::cell::RefCell<Option<OwnedReadAdmissionHook>> =
        const { std::cell::RefCell::new(None) };
}

/// Run on the admission thread; the cut follows its real Version/Config children.
pub fn run_with_owned_read_admission_hook<T>(
    hook: impl FnOnce() + 'static,
    operation: impl FnOnce() -> T,
) -> (T, bool) {
    OWNED_READ_ADMISSION_HOOK.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = Some(Box::new(hook));
    });
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            OWNED_READ_ADMISSION_HOOK.with(|slot| {
                slot.borrow_mut().take();
            });
        }
    }
    let _guard = Guard;
    let result = operation();
    let consumed = OWNED_READ_ADMISSION_HOOK.with(|slot| slot.borrow().is_none());
    (result, consumed)
}

pub(crate) fn after_owned_read_admission() {
    let hook = OWNED_READ_ADMISSION_HOOK.with(|slot| slot.borrow_mut().take());
    if let Some(hook) = hook {
        hook();
    }
}

#[cfg(test)]
mod owned_read_admission_hook_tests {
    use super::{after_owned_read_admission, run_with_owned_read_admission_hook};

    #[test]
    fn unwind_clears_the_hook_before_the_next_admission() {
        let panic = std::panic::catch_unwind(|| {
            run_with_owned_read_admission_hook(
                || panic!("actual admission-cut unwind"),
                after_owned_read_admission,
            );
        });
        assert!(panic.is_err());
        let observed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let captured = std::sync::Arc::clone(&observed);
        let ((), consumed) = run_with_owned_read_admission_hook(
            move || captured.store(true, std::sync::atomic::Ordering::SeqCst),
            after_owned_read_admission,
        );
        assert!(consumed);
        assert!(observed.load(std::sync::atomic::Ordering::SeqCst));

        let unused = std::panic::catch_unwind(|| {
            run_with_owned_read_admission_hook(
                || panic!("unused callback must be cleared"),
                || panic!("before admission"),
            );
        });
        assert!(unused.is_err());
        after_owned_read_admission();
    }
}

pub fn dumped_settings(request: &ToolRequest<'_>) -> Option<ToolOutput> {
    let mut args = request.argv.iter().skip_while(|arg| *arg != "dump");
    args.next()?;
    if args.next()? != "snap" {
        return None;
    }
    let path = args.next()?.to_str()?;
    #[cfg(windows)]
    let path = format!("{}:{}", &path[1..2], &path[2..]);
    Some(ToolOutput {
        returncode: 0,
        stdout: std::fs::read(path).unwrap(),
        stderr: vec![],
    })
}

pub struct ArgvResticFixture {
    catalog: String,
    settings: Option<Vec<u8>>,
    restore: ToolOutput,
    check: ToolOutput,
    calls: Mutex<Vec<Vec<String>>>,
    refusals: Mutex<Vec<Vec<String>>>,
}

impl ArgvResticFixture {
    pub fn new(catalog: impl Into<String>, restore: ToolOutput, check: ToolOutput) -> Self {
        Self {
            catalog: catalog.into(),
            settings: None,
            restore,
            check,
            calls: Mutex::new(vec![]),
            refusals: Mutex::new(vec![]),
        }
    }

    pub fn with_settings(mut self, settings: Vec<u8>) -> Self {
        self.settings = Some(settings);
        self
    }

    pub fn calls(&self) -> Vec<Vec<String>> {
        self.calls.lock().expect("fixture calls lock").clone()
    }

    pub fn refusals(&self) -> Vec<Vec<String>> {
        self.refusals.lock().expect("fixture refusals lock").clone()
    }

    fn refuse(&self, argv: Vec<String>, code: i32) -> io::Result<ToolOutput> {
        self.refusals
            .lock()
            .expect("fixture refusals lock")
            .push(argv);
        Ok(ToolOutput {
            returncode: code,
            stdout: vec![],
            stderr: vec![],
        })
    }
}

/// The excludes a restore adds for what backups omit, beyond the ones it
/// names itself.
fn rooted_copy_excludes() -> Vec<String> {
    let named: Vec<String> = crate::restore::RESTORE_KEEPS_LOCAL
        .iter()
        .map(|pattern| (*pattern).to_owned())
        .chain([
            "/health/whole-journal-restore.json".to_owned(),
            "/health/!solstone-claim-00000000-*".to_owned(),
        ])
        .collect();
    solstone_core_journal_io::copy_excludes::COPY_EXCLUDES
        .iter()
        .map(|pattern| format!("/{pattern}"))
        .filter(|pattern| !named.contains(pattern))
        .collect()
}

/// `argv` without the excludes every restore passes for what backups omit.
/// [`ArgvResticFixture`] checks those are there; a test comparing a restore's
/// argv reads what is specific to it.
pub fn without_copy_excludes(argv: &[String]) -> Vec<String> {
    let mut rooted = rooted_copy_excludes();
    // The configuration comes from the separate, verified dump.
    rooted.push("/config/journal.json".to_owned());
    let mut kept = Vec::with_capacity(argv.len());
    let mut arguments = argv.iter();
    while let Some(argument) = arguments.next() {
        if argument == "--exclude" {
            match arguments.next() {
                Some(pattern) if rooted.contains(pattern) => {}
                Some(pattern) => kept.extend([argument.clone(), pattern.clone()]),
                None => kept.push(argument.clone()),
            }
        } else if argument == "--exclude-file" {
            // Its contents and lifetime are checked by the runner while the
            // child is active; the generated path is not stable across calls.
            assert!(arguments.next().is_some(), "missing exclusion file path");
        } else {
            kept.push(argument.clone());
        }
    }
    kept
}

/// The answer to a restore's dry-run report, when `request` is one. A fake
/// restore names no files, so there is nothing to set aside.
pub fn dry_run_report(request: &ToolRequest<'_>) -> Option<ToolOutput> {
    if let Some(config) = snapshot_config(request) {
        return Some(config);
    }
    request
        .argv
        .iter()
        .any(|arg| arg == "--dry-run")
        .then(|| ToolOutput {
            returncode: 0,
            stdout: b"{\"message_type\":\"summary\"}\n".to_vec(),
            stderr: vec![],
        })
}

pub fn snapshot_config(request: &ToolRequest<'_>) -> Option<ToolOutput> {
    if request.argv.first()?.to_str()? != "dump" {
        return None;
    }
    let key = request
        .env
        .get(std::ffi::OsStr::new("RESTIC_PASSWORD"))?
        .to_str()?;
    Some(ToolOutput {
        returncode: 0,
        stdout: serde_json::to_vec(&serde_json::json!({"backup":{"recovery_key":key}})).unwrap(),
        stderr: vec![],
    })
}

impl ToolRunner for ArgvResticFixture {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        let argv = request
            .argv
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        if let Some(mut config) = snapshot_config(request) {
            if let Some(settings) = &self.settings {
                config.stdout.clone_from(settings);
            }
            return Ok(config);
        }
        // A restore's reports are its own business; `calls` is what ran.
        if !argv.iter().any(|argument| argument == "--dry-run") {
            self.calls
                .lock()
                .expect("fixture calls lock")
                .push(argv.clone());
        }
        match argv.first().map(String::as_str) {
            Some("version") if argv == ["version"] => Ok(ToolOutput {
                returncode: 0,
                stdout: format!("restic {RESTIC_VERSION}\n").into_bytes(),
                stderr: vec![],
            }),
            Some("snapshots") if argv.iter().any(|argument| argument == "latest") => {
                self.refuse(argv, REFUSED_LATEST_EXIT)
            }
            Some("snapshots") if argv == ["snapshots", "--json"] => Ok(ToolOutput {
                returncode: 0,
                stdout: self.catalog.as_bytes().to_vec(),
                stderr: vec![],
            }),
            Some("restore") if argv.iter().any(|argument| argument == "--dry-run") => {
                let plain = argv
                    .iter()
                    .filter(|argument| {
                        !matches!(argument.as_str(), "--dry-run" | "-v" | "--delete")
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                if admitted_restore_argv(&plain, true) {
                    Ok(ToolOutput {
                        returncode: 0,
                        stdout: b"{\"message_type\":\"summary\"}\n".to_vec(),
                        stderr: vec![],
                    })
                } else {
                    self.refuse(argv, REFUSED_UNEXPECTED_EXIT)
                }
            }
            Some("restore") if admitted_restore_argv(&argv, false) => Ok(self.restore.clone()),
            Some("check") if argv == ["check"] => Ok(self.check.clone()),
            _ => self.refuse(argv, REFUSED_UNEXPECTED_EXIT),
        }
    }

    fn run_cancellable(
        &self,
        request: &ToolRequest<'_>,
        _cancellation: &solstone_core_backup::archive_admission::ArchiveCancellation,
    ) -> io::Result<ToolOutput> {
        self.run(request)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RestoreRecord {
    pub status: String,
    pub time: Value,
    pub reason: Value,
    pub scope: String,
    pub day: Value,
    pub segments_selected: Value,
    pub segments_restored: Value,
    pub files_expected: Value,
    pub files_restored: Value,
    pub bytes_expected: Value,
    pub bytes_restored: Value,
}

pub struct RestoreRecorderSpy {
    fail: bool,
    calls: Mutex<Vec<RestoreRecord>>,
}

impl RestoreRecorderSpy {
    pub fn new() -> Self {
        Self {
            fail: false,
            calls: Mutex::new(vec![]),
        }
    }

    pub fn failing() -> Self {
        Self {
            fail: true,
            calls: Mutex::new(vec![]),
        }
    }

    pub fn calls(&self) -> Vec<RestoreRecord> {
        self.calls.lock().expect("restore recorder lock").clone()
    }
}

impl Default for RestoreRecorderSpy {
    fn default() -> Self {
        Self::new()
    }
}

impl RestoreRecorder for RestoreRecorderSpy {
    fn record(
        &self,
        _: &Path,
        status: &str,
        time: Value,
        reason: Value,
        scope: &str,
        day: Value,
        segments_selected: Value,
        segments_restored: Value,
        files_expected: Value,
        files_restored: Value,
        bytes_expected: Value,
        bytes_restored: Value,
    ) -> Result<(), BackupError> {
        self.calls
            .lock()
            .expect("restore recorder lock")
            .push(RestoreRecord {
                status: status.to_owned(),
                time,
                reason,
                scope: scope.to_owned(),
                day,
                segments_selected,
                segments_restored,
                files_expected,
                files_restored,
                bytes_expected,
                bytes_restored,
            });
        if self.fail {
            Err(BackupError::InvalidRestoreStatus)
        } else {
            Ok(())
        }
    }
}

/// A restore argv as the journal builds it: the snapshot tree onto a target,
/// keeping this machine's resident identity, then the optional lock exclude.
fn admitted_restore_argv(argv: &[String], dry_run: bool) -> bool {
    // The private restore log file is generated per call and retained through
    // the runner. Validate its readability, then compare the stable policy.
    let mut stable = Vec::new();
    let mut index = 0;
    while index < argv.len() {
        if argv[index] == "--exclude-file" {
            let Some(path) = argv.get(index + 1) else {
                return false;
            };
            if std::fs::read(path).is_err() {
                return false;
            }
            index += 2;
        } else {
            stable.push(argv[index].clone());
            index += 1;
        }
    }
    let argv = stable.as_slice();
    let [command, snapshot, target, _, rest @ ..] = argv else {
        return false;
    };
    if command != "restore" || !snapshot.contains(':') || target != "--target" {
        return false;
    }
    let mut expected: Vec<&str> = crate::restore::RESTORE_KEEPS_LOCAL
        .iter()
        .flat_map(|pattern| ["--exclude", *pattern])
        .collect();
    expected.extend(["--exclude", "/health/whole-journal-restore.json"]);
    expected.extend(["--exclude", "/health/!solstone-claim-00000000-*"]);
    let rooted = rooted_copy_excludes();
    expected.extend(
        rooted
            .iter()
            .flat_map(|pattern| ["--exclude", pattern.as_str()]),
    );
    let mut with_lock = expected.clone();
    with_lock.extend(["--exclude", "backup-activity.lock"]);
    for args in [&mut expected, &mut with_lock] {
        if !dry_run {
            args.extend(["--exclude", "/config/journal.json"]);
        }
        args.push("--json");
    }
    rest == expected.as_slice() || rest == with_lock.as_slice()
}
