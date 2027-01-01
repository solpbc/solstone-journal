// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::sync_channel;
use std::thread;

use solstone_core_cli_copy::{ENGLISH, MessageDetail};
use solstone_core_sol_link::http::{
    RecoveryRefusal, SetupDownloads, SetupHost, SetupProgressError, SetupRetryError,
    localized_setup_downloads, packaged_speech_retry_for_locale,
    read_setup_downloads_with_packaged_speech,
};
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
use solstone_core_sol_link::http::{
    SetupDownloadError, SetupDownloadTask, read_setup_downloads_with_speech,
};
use solstone_core_thinking_copy::{
    DownloadMember, SetupCatalogFacts, current_setup_facts, sum_download_bytes,
};

/// App-owned setup evidence. Implementations bind the actual packaged model
/// source, verify pinned bytes, and invalidate changed or retired sources.
pub trait PackagedSpeechSetup: Send + Sync {
    fn status(&self) -> Result<(), String>;
    fn retry(&self) -> Result<(), String>;
}

pub(crate) struct ConveySetupHost {
    backup: solstone_core_backup_web::BackupWebDeps,
    executor: Option<tokio::runtime::Handle>,
    packaged_speech: Option<Arc<dyn PackagedSpeechSetup>>,
}

impl ConveySetupHost {
    pub(crate) fn new(backup: solstone_core_backup_web::BackupWebDeps) -> Self {
        Self {
            backup,
            executor: tokio::runtime::Handle::try_current().ok(),
            packaged_speech: None,
        }
    }

    pub(crate) fn with_packaged_speech(
        mut self,
        speech: Option<Arc<dyn PackagedSpeechSetup>>,
    ) -> Self {
        self.packaged_speech = speech;
        self
    }

    fn packaged_speech(
        &self,
        journal: &Path,
        locale: &str,
    ) -> Result<&Arc<dyn PackagedSpeechSetup>, String> {
        if journal != self.backup.journal_root {
            return Err(solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.host.journal.binding.changed",
                &[],
            ));
        }
        self.packaged_speech.as_ref().ok_or_else(|| {
            solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.setup.host.packaged.speech.unavailable",
                &[],
            )
        })
    }

    fn start_local_for_key(&self, journal: &Path, key: &str) -> Result<(), String> {
        self.start_local_detail(journal, key)
            .map_err(|error| error.to_string())
    }

    fn start_local_detail(&self, journal: &Path, key: &str) -> Result<(), MessageDetail> {
        if solstone_core_local::embedded::supports_key(key) {
            let root = self
                .backup
                .retained_root()
                .map_err(|error| error.to_string())?;
            if root.canonical_path() != journal {
                return Err(MessageDetail::message(
                    "journal.cli.setup.host.journal.binding.changed",
                    [],
                ));
            }
            crate::thinking_install::start_mobile(root, "local/qwen3.5-4b", false)
                .map(|_| ())
                .map_err(MessageDetail::from)
        } else {
            crate::thinking_install::start_detail(journal, "local/qwen3.5-4b").map(|_| ())
        }
    }
}

impl SetupHost for ConveySetupHost {
    fn start_local(&self, journal_root: &Path) -> Result<(), String> {
        self.start_local_for_key(
            journal_root,
            &solstone_core_local::install::pins::platform_key(),
        )
    }

    fn start_local_for_locale(&self, journal: &Path, locale: &str) -> Result<(), String> {
        self.start_local_detail(journal, &solstone_core_local::install::pins::platform_key())
            .map_err(|error| error.render_for_response(locale))
    }

    fn cancel_local(&self, journal_root: &Path, attempt_id: &str) -> Result<(), String> {
        crate::thinking_install::cancel(journal_root, attempt_id).map(|_| ())
    }

    fn cancel_local_for_locale(
        &self,
        journal: &Path,
        attempt: &str,
        locale: &str,
    ) -> Result<(), String> {
        crate::thinking_install::cancel_for_locale(journal, attempt, locale).map(|_| ())
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn prepare_speech(&self, journal: &Path, setup_language: &str, languages: &[String]) {
        use solstone_core_system::speech_routing::{JournalSpeech, prepare_setup_speech};
        if self.packaged_speech.is_some() {
            return;
        }
        let speech = prepare_setup_speech(journal, setup_language, languages);
        // Windows carries Parakeet in its package. Elsewhere starting it can take seconds, and the
        // owner is waiting for the next step.
        if cfg!(windows)
            || !matches!(speech, JournalSpeech::Parakeet)
            || solstone_core_system::speech_routing::parakeet_installed_here(
                journal,
                std::env::consts::OS,
                std::env::consts::ARCH,
            )
        {
            return;
        }
        let journal = journal.to_path_buf();
        let spawned = thread::Builder::new()
            .name("setup-speech".into())
            .spawn(move || {
                // One that is already running answers as pending.
                if let Err(error) = start_parakeet(&journal, ENGLISH)
                    && error.code != "speech_admission_pending"
                {
                    log::warn!("setup speech download did not start: {}", error.code);
                }
            });
        if let Err(error) = spawned {
            log::warn!("setup speech download did not start: {error}");
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    fn settle_speech(&self, journal: &Path) {
        if self.packaged_speech.is_none() {
            solstone_core_system::speech_routing::setup_speech_is_settled(journal);
        }
    }

    fn retry_speech(&self, journal_root: &Path) -> Result<(), SetupRetryError> {
        self.retry_speech_for_locale(journal_root, ENGLISH)
    }

    fn retry_speech_for_locale(
        &self,
        journal_root: &Path,
        locale: &str,
    ) -> Result<(), SetupRetryError> {
        if self.packaged_speech.is_some() || cfg!(any(target_os = "android", target_os = "ios")) {
            return packaged_speech_retry_for_locale(
                self.packaged_speech(journal_root, locale)
                    .and_then(|speech| speech.retry()),
                locale,
            );
        }
        #[cfg(any(target_os = "linux", target_os = "macos", windows))]
        {
            use solstone_core_system::speech_routing::{
                JournalSpeech, ask_for_journal_pack, journal_speech,
            };
            match journal_speech(journal_root, locale) {
                JournalSpeech::Parakeet => {}
                JournalSpeech::Pack { demand, .. } => {
                    ask_for_journal_pack(journal_root, &demand);
                    return Ok(());
                }
                JournalSpeech::NothingToFetch => return Ok(()),
            }
        }
        start_parakeet(journal_root, locale)
    }

    fn project_downloads(&self, journal_root: &Path) -> Result<SetupDownloads, SetupProgressError> {
        self.localized_downloads(
            journal_root,
            solstone_core_convey_http::window_catalog::ENGLISH,
        )
    }

    fn localized_downloads(
        &self,
        journal_root: &Path,
        locale: &str,
    ) -> Result<SetupDownloads, SetupProgressError> {
        if self.packaged_speech.is_some() || cfg!(any(target_os = "android", target_os = "ios")) {
            read_setup_downloads_with_packaged_speech(
                journal_root,
                self.packaged_speech(journal_root, locale)
                    .and_then(|speech| speech.status()),
                locale,
            )
        } else {
            #[cfg(any(target_os = "linux", target_os = "macos", windows))]
            {
                use solstone_core_system::speech_routing::{JournalSpeech, journal_speech};
                let speech = match journal_speech(journal_root, locale) {
                    JournalSpeech::Parakeet => {
                        return localized_setup_downloads(journal_root, locale);
                    }
                    JournalSpeech::Pack {
                        demand,
                        snapshot,
                        parakeet_stands_in,
                    } => pack_download(&demand.language_tag, &snapshot, parakeet_stands_in, locale),
                    JournalSpeech::NothingToFetch => speech_task("idle", 0, None),
                };
                read_setup_downloads_with_speech(journal_root, speech, locale)
            }
            #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
            localized_setup_downloads(journal_root, locale)
        }
    }

    fn thinking_download_bytes(&self, journal: &Path) -> Option<u64> {
        let rows = solstone_core_local::install::local_thinking_catalog_plan(journal, None)?;
        let members: Vec<DownloadMember> = rows
            .into_iter()
            .map(|row| {
                if row.packaged {
                    DownloadMember::Packaged
                } else {
                    DownloadMember::Catalog {
                        unit: row.unit,
                        platform: row.platform,
                        backend: None,
                        filename: row.filename,
                    }
                }
            })
            .collect();
        sum_download_bytes(&members)
    }

    fn catalog_facts(&self) -> SetupCatalogFacts {
        current_setup_facts()
    }

    fn refresh_brain(&self, journal_root: &Path) {
        if !crate::thinking::send_brain_refresh_request(journal_root) {
            log::warn!("setup: thinking check after the setup choice was not queued");
        }
    }

    fn init_restore<'a>(
        &'a self,
        journal_root: &'a Path,
        op: String,
        body: axum::body::Bytes,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = axum::response::Response> + Send + 'a>>
    {
        Box::pin(async move {
            use axum::response::IntoResponse;
            if journal_root != self.backup.journal_root {
                return axum::http::StatusCode::CONFLICT.into_response();
            }
            let root = match self.backup.retained_root() {
                Ok(root) => root,
                Err(_) => return axum::http::StatusCode::CONFLICT.into_response(),
            };
            let drain: solstone_core_backup_web::init_restore::Drain = Box::new(move || {
                crate::recovery_drain::pause_admitted_work(std::sync::Arc::clone(&root)).map(
                    |paused| Box::new(paused) as Box<dyn solstone_core_backup_web::PausedRestore>,
                )
            });
            solstone_core_backup_web::init_restore::api(self.backup.clone(), op, body, drain).await
        })
    }

    fn recover_whole_journal(
        &self,
        journal_root: &Path,
        body: &[u8],
    ) -> Result<(), RecoveryRefusal> {
        if journal_root != self.backup.journal_root {
            return Err("recovery host is bound to a different journal".into());
        }
        let executor = self
            .executor
            .as_ref()
            .ok_or("restore controls are unavailable")?;
        if solstone_core_backup_web::recorded_journal_recovery_active(&self.backup, executor)? {
            return Err("restore is still stopping".into());
        }
        let root = self.backup.retained_root().map_err(|e| e.to_string())?;
        solstone_core_backup_web::recover_recorded_journal_with(&self.backup, body, &mut || {
            crate::recovery_drain::pause_admitted_work(std::sync::Arc::clone(&root))
                .map(|paused| Box::new(paused) as Box<dyn solstone_core_backup_web::PausedRestore>)
        })
        .map_err(|refusal| RecoveryRefusal {
            reason: refusal.reason,
            error_text: refusal.error_text,
            guidance: refusal
                .guidance
                .as_deref()
                .and_then(solstone_core_backup_web::guidance_message),
        })
    }

    fn stop_for_recovery(&self, journal_root: &Path) -> Result<(), String> {
        if journal_root != self.backup.journal_root {
            return Err("recovery host is bound to a different journal".into());
        }
        let executor = self
            .executor
            .as_ref()
            .ok_or("restore controls are unavailable")?;
        solstone_core_backup_web::stop_recorded_journal(&self.backup, executor)?;
        let root = self.backup.retained_root().map_err(|e| e.to_string())?;
        let paused = crate::recovery_drain::pause_admitted_work(root)?;
        drop(paused);
        Ok(())
    }

    fn recovery_in_progress(&self, journal_root: &Path) -> Option<bool> {
        self.executor
            .as_ref()
            .filter(|_| journal_root == self.backup.journal_root)
            .and_then(|executor| {
                solstone_core_backup_web::recorded_journal_recovery_active(&self.backup, executor)
                    .ok()
            })
    }

    /// What a restore couldn't settle is on the backup page, so that comes first.
    fn opens_on(&self, journal_root: &Path) -> &'static str {
        if solstone_core_backup_web::restore_left_open(journal_root) {
            "/app/backup/"
        } else {
            "/app/home"
        }
    }
}

/// Start fetching Parakeet, or say why it can't be fetched.
fn start_parakeet(journal: &Path, locale: &str) -> Result<(), SetupRetryError> {
    #[cfg(target_os = "windows")]
    let work = SpeechWork::WindowsPackage(
        solstone_core_local::install::parakeet_readiness::verified_windows_parakeet_package()
            .map(|_| ()),
    );

    #[cfg(target_os = "macos")]
    let work = SpeechWork::Coreml;

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let work = SpeechWork::Linux {
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    };

    retry_speech_for(journal, work, std::time::Duration::from_secs(5), locale)
}

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn speech_task(state: &str, bytes_done: u64, bytes_total: Option<u64>) -> SetupDownloadTask {
    SetupDownloadTask {
        state: state.into(),
        attempt_id: None,
        bytes_done,
        bytes_total,
        error: None,
    }
}

/// Setup's speech row for a journal whose language uses a speech pack. While Parakeet stands in,
/// speech already works, so only a download that is running is worth a row.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn pack_download(
    language: &str,
    snapshot: &solstone_core_system::speech_routing::HostPackSnapshot,
    parakeet_stands_in: bool,
    locale: &str,
) -> SetupDownloadTask {
    use solstone_core_system::speech_routing::HostPackReadinessState as State;

    let transfer = snapshot.transfer.clone().normalized();
    let total = transfer
        .bytes_total
        .or(transfer.incremental_bytes)
        .or(transfer.model_bytes);
    let done = transfer.bytes_received.unwrap_or(transfer.resumable_bytes);
    if snapshot.usable_now() {
        return speech_task("complete", 0, Some(0));
    }
    let held = |code: &str, detail: String| SetupDownloadTask {
        error: Some(SetupDownloadError {
            code: code.into(),
            detail,
        }),
        ..speech_task("error", done, total)
    };
    match snapshot.state {
        State::Downloading => speech_task("downloading", done, total),
        State::Verifying => speech_task("downloading", total.unwrap_or(done), total),
        _ if parakeet_stands_in => speech_task("complete", 0, Some(0)),
        State::OfflineRetrying => held(
            "speech_pack_offline",
            crate::window_catalog::text(
                locale,
                "journal.window.health.speech.packs.explanation.offline.zero.saved",
            ),
        ),
        State::MeteredHold => held(
            "speech_pack_metered",
            crate::window_catalog::text(
                locale,
                "journal.window.transcripts.speech.wait.metered.heading",
            ),
        ),
        State::LowDisk => held(
            "speech_pack_low_disk",
            crate::window_catalog::strings(
                locale,
                "journal.window.settings.speech.packs.error.low.disk",
                [(
                    "language",
                    solstone_core_journal_config::speech_language::speech_language_autonym(
                        language,
                    )
                    .unwrap_or(language),
                )],
            ),
        ),
        _ => speech_task("idle", 0, total),
    }
}

#[allow(dead_code)]
pub(crate) enum SpeechWork {
    WindowsPackage(Result<(), String>),
    Coreml,
    Linux {
        os: &'static str,
        arch: &'static str,
    },
    #[cfg(all(test, feature = "full-tests"))]
    Hold {
        before_admission: Option<std::sync::mpsc::Receiver<()>>,
        release: std::sync::mpsc::Receiver<()>,
        done: std::sync::mpsc::Sender<()>,
        fail: bool,
    },
}

struct AdmitDropGuard {
    tx: Option<std::sync::mpsc::SyncSender<Result<(), SetupRetryError>>>,
}

impl Drop for AdmitDropGuard {
    fn drop(&mut self) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.send(Err(SetupRetryError {
                code: "speech_admission_pending",
                message_id: "journal.setup.speech.starting",
                detail: crate::window_catalog::text(
                    crate::window_catalog::ENGLISH,
                    "journal.setup.speech.check.progress",
                ),
            }));
        }
    }
}

#[cfg(all(test, feature = "full-tests"))]
pub(crate) fn retry_speech_with(journal: &Path, work: SpeechWork) -> Result<(), SetupRetryError> {
    retry_speech_with_timeout(journal, work, std::time::Duration::from_secs(5))
}

#[cfg(all(test, feature = "full-tests"))]
fn retry_speech_with_timeout(
    journal: &Path,
    work: SpeechWork,
    admission_timeout: std::time::Duration,
) -> Result<(), SetupRetryError> {
    retry_speech_for(journal, work, admission_timeout, ENGLISH)
}

fn retry_speech_for(
    journal: &Path,
    work: SpeechWork,
    admission_timeout: std::time::Duration,
    locale: &str,
) -> Result<(), SetupRetryError> {
    if let SpeechWork::WindowsPackage(verified) = work {
        return packaged_speech_retry_for_locale(verified, locale);
    }

    let observed = solstone_core_local::install::status::read_observed_status(journal, "parakeet")
        .map_err(|error| SetupRetryError {
            code: "status_unreadable",
            message_id: "journal.setup.speech.cannot.start",
            detail: error.into_detail().render_for_response(locale),
        })?;
    let lease = match solstone_core_local::install::lease::acquire(journal, "parakeet") {
        Ok(Some(lease)) => lease,
        Ok(None) => {
            // An exclusive lease alone cannot identify the attempt. In
            // particular, it can precede replacement of abandoned history.
            return Err(SetupRetryError {
                code: "speech_admission_pending",
                message_id: "journal.setup.speech.starting",
                detail: crate::window_catalog::text(locale, "journal.setup.speech.check.progress"),
            });
        }
        Err(error) => {
            return Err(SetupRetryError {
                code: "lease_unavailable",
                message_id: "journal.setup.speech.cannot.start",
                detail: solstone_core_local::install::io_detail(error).render_for_response(locale),
            });
        }
    };
    let config = if matches!(work, SpeechWork::Coreml) {
        match solstone_core_journal_config::read_journal_config(journal) {
            Ok(config) => Some(config),
            Err(error) => {
                drop(lease);
                return Err(persist_speech_refusal(
                    journal,
                    &observed,
                    "config_unreadable",
                    error.diagnostic(),
                    locale,
                ));
            }
        }
    } else {
        None
    };

    let (tx, rx) = sync_channel::<Result<(), SetupRetryError>>(1);
    let journal_buf = journal.to_path_buf();
    let worker_locale = locale.to_owned();
    let worker_observed = observed.clone();

    let spawn_res = thread::Builder::new()
        .name("speech-install".into())
        .spawn(move || {
            let mut worker_lease = Some(lease);
            let mut guard = AdmitDropGuard { tx: Some(tx) };
            let on_admitted = |_status: &solstone_core_local::install::status::InstallStatus| {
                if let Some(tx) = guard.tx.take() {
                    let _ = tx.send(Ok(()));
                }
            };
            let result = match work {
                SpeechWork::WindowsPackage(_) => Ok(()),
                SpeechWork::Coreml => {
                    let lease = worker_lease.take().expect("speech worker owns the lease");
                    let home = std::env::home_dir().unwrap_or_default();
                    solstone_core_local::install::coreml_install::run_coreml_parakeet_attempt(
                        &journal_buf,
                        &lease,
                        &home,
                        config.as_ref().expect("CoreML config was read"),
                        false,
                        on_admitted,
                    )
                    .map(|_| ())
                    .map_err(|error| (error.reason_code.clone(), error.into_detail()))
                }
                SpeechWork::Linux { os, arch } => {
                    let lease = worker_lease.take().expect("speech worker owns the lease");
                    solstone_core_local::install::install_parakeet_with_lease_admitted(
                        &journal_buf,
                        os,
                        arch,
                        lease,
                        on_admitted,
                    )
                    .map(|_| ())
                    .map_err(|error| {
                        let code = error
                            .envelope
                            .error
                            .as_ref()
                            .map_or("install_failed", |error| error.reason_code.as_str())
                            .to_owned();
                        (code, error.into_detail())
                    })
                }
                #[cfg(all(test, feature = "full-tests"))]
                SpeechWork::Hold {
                    before_admission,
                    release,
                    done,
                    fail,
                } => {
                    let lease = worker_lease.take().expect("speech worker owns the lease");
                    if let Some(before_admission) = before_admission {
                        let _ = before_admission.recv();
                    }
                    if let Ok(written) = solstone_core_local::install::status::begin_or_replace(
                        &journal_buf,
                        "parakeet",
                        r#"{"catalog_version":"test","provider":"parakeet","variant":"coreml"}"#
                            .to_string(),
                        "test-fingerprint".to_string(),
                        None,
                        "downloading",
                        None,
                    ) {
                        let mut on_admitted = on_admitted;
                        on_admitted(&written);
                        if release.recv().is_ok() {
                            if fail {
                                if let Ok(next) = solstone_core_local::install::status::transition(
                                    written,
                                    "failed",
                                    Some("failed".into()),
                                    Some("publication_failed".into()),
                                ) {
                                    let _ = solstone_core_local::install::status::write_status(
                                        &journal_buf,
                                        next,
                                    );
                                }
                            } else {
                                if let Ok(next) = solstone_core_local::install::status::transition(
                                    written,
                                    "installed",
                                    None,
                                    None,
                                ) {
                                    let _ = solstone_core_local::install::status::write_status(
                                        &journal_buf,
                                        next,
                                    );
                                }
                            }
                            drop(lease);
                            let _ = done.send(());
                        }
                    }
                    Ok(())
                }
            };
            drop(worker_lease);
            if let Err((code, detail)) = result
                && let Some(tx) = guard.tx.take()
            {
                let error = persist_speech_refusal(
                    &journal_buf,
                    &worker_observed,
                    "speech_admission_failed",
                    detail.context_with(
                        "journal.cli.transcribe.installation.coded",
                        [("code", &code)],
                    ),
                    &worker_locale,
                );
                let _ = tx.send(Err(error));
            }
        });

    if let Err(e) = spawn_res {
        return Err(persist_speech_refusal(
            journal,
            &observed,
            "install_start_failed",
            e.to_string().into(),
            locale,
        ));
    }

    match rx.recv_timeout(admission_timeout) {
        Ok(res) => res,
        Err(_) => Err(SetupRetryError {
            code: "speech_admission_pending",
            message_id: "journal.setup.speech.starting",
            detail: crate::window_catalog::text(locale, "journal.setup.speech.check.progress"),
        }),
    }
}

fn persist_speech_refusal(
    journal: &Path,
    observed: &solstone_core_local::install::status::InstallStatus,
    code: &'static str,
    detail: MessageDetail,
    locale: &str,
) -> SetupRetryError {
    match solstone_core_local::install::status::record_terminal_refusal_detail_if_unchanged(
        journal,
        "parakeet",
        observed.attempt_id.as_deref(),
        observed.revision,
        code,
        &detail,
    ) {
        Ok(_) => SetupRetryError {
            code,
            message_id: "journal.setup.speech.cannot.start",
            detail: detail.render_for_response(locale),
        },
        Err(error) => SetupRetryError {
            code: "status_write_failed",
            message_id: "journal.setup.speech.cannot.start",
            detail: error.into_detail().render_for_response(locale),
        },
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;
    use axum::{
        Extension,
        body::{Body, to_bytes},
        http::Request,
    };
    use solstone_core_convey_http::identity::AccessBasis;
    use tempfile::TempDir;
    use tower::ServiceExt;

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn setup_shows_the_pack_it_is_fetching_and_why_one_waits() {
        use solstone_core_system::speech_routing::{
            HostPackReadinessState as State, HostPackSnapshot,
        };
        let row = |state, parakeet_stands_in| {
            let mut snapshot = HostPackSnapshot::dark_unsupported(Some(1_000));
            snapshot.state = state;
            snapshot.transfer.bytes_received = Some(250);
            snapshot.transfer.bytes_total = Some(1_000);
            pack_download("en-US", &snapshot, parakeet_stands_in, ENGLISH)
        };
        for stands_in in [false, true] {
            let downloading = row(State::Downloading, stands_in);
            assert_eq!(downloading.state, "downloading");
            assert_eq!(
                (downloading.bytes_done, downloading.bytes_total),
                (250, Some(1_000))
            );
            assert_eq!(row(State::Verifying, stands_in).bytes_done, 1_000);
        }
        for (state, code, says) in [
            (
                State::OfflineRetrying,
                "speech_pack_offline",
                "updates.solstone.app",
            ),
            (State::MeteredHold, "speech_pack_metered", "unmetered"),
            (State::LowDisk, "speech_pack_low_disk", "English"),
        ] {
            let held = row(state, false);
            assert_eq!(held.state, "error", "{state:?}");
            let error = held.error.unwrap();
            assert_eq!(error.code, code);
            assert!(error.detail.contains(says), "{}", error.detail);
            // Speech already works with Parakeet, so setup has nothing to say.
            assert_eq!(row(state, true).state, "complete", "{state:?}");
        }
        assert_eq!(row(State::NotInstalledAuto, false).state, "idle");
    }

    #[test]
    fn setup_hands_over_to_what_a_restore_left_open() {
        let root = TempDir::new().unwrap();
        let opened = solstone_core_journal_io::JournalRoot::open(root.path()).unwrap();
        let deps = solstone_core_backup_web::BackupWebDeps::with_root(Arc::new(opened)).unwrap();
        let host = ConveySetupHost::new(deps);
        assert_eq!(host.opens_on(root.path()), "/app/home");
        let id = "0123456789abcdef".repeat(2);
        let aside = format!("health/offload/tmp-offload-{id}.wedged-1770000000-1");
        std::fs::create_dir_all(root.path().join(&aside)).unwrap();
        std::fs::write(root.path().join(&aside).join("audio.flac"), b"raw").unwrap();
        assert_eq!(host.opens_on(root.path()), "/app/backup/");
    }

    #[tokio::test]
    async fn home_and_init_share_the_same_packaged_speech_proof() {
        use std::sync::{
            Mutex,
            atomic::{AtomicUsize, Ordering},
        };

        struct FixtureSpeech {
            result: Mutex<Result<(), String>>,
            reads: AtomicUsize,
        }
        impl PackagedSpeechSetup for FixtureSpeech {
            fn status(&self) -> Result<(), String> {
                self.reads.fetch_add(1, Ordering::Relaxed);
                self.result.lock().unwrap().clone()
            }
            fn retry(&self) -> Result<(), String> {
                self.status()
            }
        }
        async fn read(app: axum::Router, uri: &str) -> serde_json::Value {
            let response = app
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), axum::http::StatusCode::OK, "{uri}");
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap()
        }

        let directory = TempDir::new().unwrap();
        let root = Arc::new(solstone_core_journal_io::JournalRoot::open(directory.path()).unwrap());
        let path = root.canonical_path().to_owned();
        std::fs::create_dir(path.join("config")).unwrap();
        std::fs::write(path.join("config/journal.json"), serde_json::json!({
            "setup": {"completed_at": jiff::Timestamp::now().as_millisecond(), "thinking_choice": "later"}
        }).to_string()).unwrap();
        solstone_core_local::install::status::record_terminal_refusal_if_unchanged(
            &path,
            "parakeet",
            None,
            0,
            "fixture_desktop_unavailable",
            "desktop source is unavailable",
        )
        .unwrap();
        let proof = Arc::new(FixtureSpeech {
            result: Mutex::new(Ok(())),
            reads: AtomicUsize::new(0),
        });
        let app = crate::router_with_roots(
            path,
            None,
            None,
            None,
            Some(solstone_core_backup_web::BackupWebDeps::with_root(root).unwrap()),
            None,
            Some(proof.clone()),
        )
        .layer(Extension(AccessBasis::Localhost));
        for (name, result, expected) in [
            ("verified", Ok(()), "complete"),
            ("failed", Err("fixture verification failed".into()), "error"),
            (
                "unbound",
                Err("packaged speech has not been configured".into()),
                "error",
            ),
            (
                "retired",
                Err("speech processing is stopped".into()),
                "error",
            ),
        ] {
            *proof.result.lock().unwrap() = result;
            let init = read(app.clone(), "/init/api/state").await;
            let home = read(app.clone(), "/app/home/api/first-minutes").await;
            let init_speech = &init["downloads"]["speech"];
            let home_speech = &home["setup"]["downloads"]["speech"];
            assert_eq!(init_speech["state"], expected, "{name}");
            assert_eq!(
                home_speech, init_speech,
                "{name}: Home and init must use the same proof"
            );
        }
        assert_eq!(proof.reads.load(Ordering::Relaxed), 8);
    }

    #[tokio::test]
    async fn embedded_speech_init_status_and_retry_use_the_app_proof_not_desktop_manifests() {
        use axum::{
            Extension,
            body::{Body, to_bytes},
            http::Request,
        };
        use solstone_core_convey_http::identity::AccessBasis;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use tower::ServiceExt;

        struct FixtureSpeech {
            model: std::path::PathBuf,
            retries: AtomicUsize,
        }
        impl PackagedSpeechSetup for FixtureSpeech {
            fn status(&self) -> Result<(), String> {
                if std::fs::read(&self.model).unwrap() == b"verified fixture" {
                    Ok(())
                } else {
                    Err("fixture model corrupt".into())
                }
            }
            fn retry(&self) -> Result<(), String> {
                self.retries.fetch_add(1, Ordering::Relaxed);
                self.status()
            }
        }
        let directory = TempDir::new().unwrap();
        let root = Arc::new(solstone_core_journal_io::JournalRoot::open(directory.path()).unwrap());
        let path = root.canonical_path().to_owned();
        let model = path.join("fixture-model");
        std::fs::write(&model, b"verified fixture").unwrap();
        let proof = Arc::new(FixtureSpeech {
            model: model.clone(),
            retries: AtomicUsize::new(0),
        });
        let legacy = path.join("health/providers/parakeet.json");
        std::fs::create_dir_all(legacy.parent().unwrap()).unwrap();
        std::fs::write(&legacy, b"invalid desktop install history").unwrap();
        let host = Arc::new(
            ConveySetupHost::new(solstone_core_backup_web::BackupWebDeps::with_root(root).unwrap())
                .with_packaged_speech(Some(proof.clone())),
        );
        let app = solstone_core_sol_link::http::init_router_with_host(&path, host)
            .layer(Extension(AccessBasis::Localhost));
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/init/api/state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let value: serde_json::Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(value["downloads"]["speech"]["state"], "complete");
        for (bytes, expected) in [
            (
                b"corrupt fixture".as_slice(),
                axum::http::StatusCode::CONFLICT,
            ),
            (b"verified fixture".as_slice(), axum::http::StatusCode::OK),
        ] {
            std::fs::write(&model, bytes).unwrap();
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/init/api/action")
                        .header("content-type", "application/json")
                        .body(Body::from(r#"{"action":"retry_speech_download"}"#))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
        }
        assert_eq!(proof.retries.load(Ordering::Relaxed), 2);
        assert_eq!(
            std::fs::read(legacy).unwrap(),
            b"invalid desktop install history"
        );
        // The fixture proves the host's route composition, not a signed model/native package.
    }

    #[tokio::test]
    async fn a_retry_that_cannot_run_the_backup_tool_says_what_and_how_to_fix_it() {
        use solstone_core_journal_io::whole_journal_restore::{
            WholeJournalRestoreSource, publish_whole_journal_restore,
        };
        let directory = TempDir::new().unwrap();
        let root = Arc::new(solstone_core_journal_io::JournalRoot::open(directory.path()).unwrap());
        let path = root.canonical_path().to_owned();
        let source = WholeJournalRestoreSource::Byo {
            repository: "s3:storage.example/bucket".into(),
            backend: "s3".into(),
        };
        publish_whole_journal_restore(&path, &source, &"ab".repeat(32), "/original").unwrap();
        let mut deps = solstone_core_backup_web::BackupWebDeps::with_root(root).unwrap();
        deps.executable = path.join("nowhere/bin/solstone");
        let app = solstone_core_sol_link::http::init_router_with_host(
            &path,
            Arc::new(ConveySetupHost::new(deps)),
        )
        .layer(Extension(AccessBasis::Localhost));
        let ask = |uri: &'static str, body: serde_json::Value| {
            let app = app.clone();
            async move {
                let request = Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_string()))
                    .unwrap();
                let response = app.oneshot(request).await.unwrap();
                let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
                serde_json::from_slice::<serde_json::Value>(&bytes).unwrap()
            }
        };
        let key = "ABCDEFGHJKMNPQRSTVWXYZ0123456789ABCDEFGHJKMNPQRSTVWXYZ0123456789";
        let refused = ask(
            "/init/api/recovery/retry",
            serde_json::json!({
                "recovery_key": key,
                "kind": "byo",
                "repository": "s3:storage.example/bucket",
                "backend": "s3",
                "credentials": {"access_key_id": "synthetic", "secret_access_key": "synthetic-secret"},
            }),
        )
        .await;
        assert_eq!(refused["reason_code"], "restore_failed", "{refused}");
        assert_eq!(refused["detail"], "restic_unavailable", "{refused}");
        let said = refused["error_text"].as_str().expect("what went wrong");
        assert!(!said.is_empty());
        let step = refused["guidance"].as_str().expect("a step");
        assert!(!step.is_empty() && !step.starts_with("journal."), "{step}");
        // A page loaded since reads the same from the operation.
        let kept = ask("/init/api/restore/status", serde_json::json!({})).await;
        assert_eq!(
            kept["operation"]["reason_code"], "restic_unavailable",
            "{kept}"
        );
        assert_eq!(kept["operation"]["error_text"], refused["error_text"]);
        assert_eq!(kept["operation"]["guidance"], refused["guidance"]);
        for answer in [refused, kept] {
            let text = answer.to_string();
            assert!(!text.contains(key) && !text.contains("synthetic-secret"));
        }
    }

    #[test]
    fn mobile_first_run_uses_the_retained_installer_instead_of_a_sibling_executable() {
        for key in ["aarch64-android", "aarch64-ios"] {
            let directory = TempDir::new().unwrap();
            let root = std::sync::Arc::new(
                solstone_core_journal_io::JournalRoot::open(directory.path()).unwrap(),
            );
            let path = root.canonical_path().to_owned();
            let host = ConveySetupHost::new(
                solstone_core_backup_web::BackupWebDeps::with_root(root).unwrap(),
            );
            crate::thinking_install::prepare_mobile_local_installer(&path).unwrap();
            crate::thinking_install::request_stop_mobile_local_installer(&path);
            assert_eq!(
                host.start_local_for_key(&path, key).unwrap_err(),
                "local installer is stopped"
            );
            crate::thinking_install::prepare_mobile_local_installer(&path).unwrap();
            // The ordinary host test has no registered native mobile factory.
            // Reach the real retained worker and fail closed before any model fetch.
            assert_eq!(
                host.start_local_for_key(&path, key).unwrap_err(),
                "the journal app does not provide this local runtime"
            );
            crate::thinking_install::stop_mobile_local_installer(&path).unwrap();
            assert!(!path.join("cache/providers/local").exists());
        }
    }

    #[test]
    fn mobile_first_run_refuses_a_journal_other_than_its_retained_owner() {
        let directory = TempDir::new().unwrap();
        let other = TempDir::new().unwrap();
        let root = std::sync::Arc::new(
            solstone_core_journal_io::JournalRoot::open(directory.path()).unwrap(),
        );
        let host =
            ConveySetupHost::new(solstone_core_backup_web::BackupWebDeps::with_root(root).unwrap());
        assert_eq!(
            host.start_local_for_key(other.path(), "aarch64-android")
                .unwrap_err(),
            "journal binding changed"
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn recovery_stop_drains_original_admitted_writer_before_lost_root_refusal() {
        use std::io::Write;
        use std::sync::Arc;
        use std::time::Duration;

        let mut observations = Vec::new();
        for replace_root in [false, true] {
            let temp = TempDir::new().unwrap();
            // The host compares the retained canonical path even after replacement.
            // macOS can supply a temporary directory through /var -> /private/var.
            let path = temp.path().canonicalize().unwrap().join("journal");
            std::fs::create_dir(&path).unwrap();
            let root = Arc::new(solstone_core_journal_io::JournalRoot::open(&path).unwrap());
            let deps = solstone_core_backup_web::BackupWebDeps::with_root(root).unwrap();
            let host = ConveySetupHost::new(deps.clone());
            let admitted = solstone_core_backup_web::admit_write(
                &deps.operations,
                solstone_core_backup_web::AdmitWrite::DuringOperation,
            )
            .unwrap();
            let mut output = std::fs::File::create(path.join("native-writer-finished")).unwrap();
            let (release, released) = std::sync::mpsc::channel();
            let (entered, observing) = tokio::sync::oneshot::channel();
            let writer = std::thread::spawn(move || {
                let _admitted = admitted;
                entered.send(()).unwrap();
                released.recv_timeout(Duration::from_secs(5)).unwrap();
                output
                    .write_all(b"original admitted writer joined")
                    .unwrap();
                output.sync_all().unwrap();
            });
            observing.await.unwrap();
            let original = if replace_root {
                let original = temp.path().join("original");
                std::fs::rename(&path, &original).unwrap();
                std::fs::create_dir(&path).unwrap();
                std::fs::write(path.join("sentinel"), b"replacement owner").unwrap();
                original
            } else {
                path.clone()
            };
            let stopped_path = path.clone();
            let mut stopping =
                tokio::task::spawn_blocking(move || host.stop_for_recovery(&stopped_path));
            let early = tokio::time::timeout(Duration::from_millis(30), &mut stopping).await;
            let returned_early = early.is_ok();
            release.send(()).unwrap();
            writer.join().unwrap();
            let result = match early {
                Ok(result) => result.unwrap(),
                Err(_) => tokio::time::timeout(Duration::from_secs(5), stopping)
                    .await
                    .unwrap()
                    .unwrap(),
            };
            assert!(result.is_err(), "fixture has no resumable owner hooks");
            assert_eq!(
                std::fs::read(original.join("native-writer-finished")).unwrap(),
                b"original admitted writer joined"
            );
            if replace_root {
                assert_eq!(
                    std::fs::read(path.join("sentinel")).unwrap(),
                    b"replacement owner"
                );
                assert_eq!(std::fs::read_dir(&path).unwrap().count(), 1);
            }
            observations.push((replace_root, returned_early));
        }
        eprintln!("setup host Stop original-writer observations={observations:?}");
        assert!(
            observations.iter().all(|(_, early)| !early),
            "root refusal bypassed original admitted writer drain: {observations:?}"
        );
    }

    #[test]
    fn held_fetch_retry_returns_after_admit_and_second_retry_observes_same_attempt() {
        let temp = TempDir::new().expect("tempdir");
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let (done_tx, done_rx) = std::sync::mpsc::channel();

        let work = SpeechWork::Hold {
            before_admission: None,
            release: release_rx,
            done: done_tx,
            fail: false,
        };

        let res1 = retry_speech_with(temp.path(), work);
        assert!(
            res1.is_ok(),
            "first retry_speech_with must return Ok after admit"
        );

        let status = solstone_core_local::install::status::read_status(temp.path(), "parakeet")
            .expect("read status");
        assert_eq!(status.install_state, "downloading");
        assert!(
            solstone_core_local::install::lease::is_held(temp.path(), "parakeet").unwrap_or(false)
        );
        let attempt_id = status.attempt_id.clone();
        assert!(attempt_id.is_some());

        let res2 = retry_speech_with(
            temp.path(),
            SpeechWork::Linux {
                os: "linux",
                arch: "x86_64",
            },
        );
        assert_eq!(res2.unwrap_err().code, "speech_admission_pending");

        let status2 = solstone_core_local::install::status::read_status(temp.path(), "parakeet")
            .expect("read status 2");
        assert_eq!(
            status2.attempt_id, attempt_id,
            "attempt id must not change on join"
        );

        release_tx.send(()).expect("send release");
        done_rx.recv().expect("recv done");

        let released =
            solstone_core_local::install::lease::acquire(temp.path(), "parakeet").unwrap();
        assert!(
            released.is_some(),
            "finished speech must release the worker lease"
        );
        drop(released);
        let final_status =
            solstone_core_local::install::status::read_status(temp.path(), "parakeet")
                .expect("final read status");
        assert_eq!(final_status.install_state, "installed");
    }

    #[test]
    fn retry_during_pre_admit_returns_speech_admission_pending() {
        let temp = TempDir::new().expect("tempdir");
        let downloading = solstone_core_local::install::status::begin_or_replace(
            temp.path(),
            "parakeet",
            r#"{"catalog_version":"test"}"#.to_string(),
            "test-hash".to_string(),
            None,
            "downloading",
            None,
        )
        .expect("begin downloading");
        let status = downloading;
        let expected_attempt_id = status.attempt_id.clone();
        let expected_revision = status.revision;

        let held = solstone_core_local::install::lease::acquire(temp.path(), "parakeet")
            .expect("acquire lease")
            .expect("got lease");

        let err = retry_speech_with(
            temp.path(),
            SpeechWork::Linux {
                os: "linux",
                arch: "x86_64",
            },
        )
        .expect_err("must error during pre-admit");
        assert_eq!(err.code, "speech_admission_pending");

        let status_after =
            solstone_core_local::install::status::read_status(temp.path(), "parakeet")
                .expect("re-read status");
        assert_eq!(status_after.attempt_id, expected_attempt_id);
        assert_eq!(status_after.install_state, "downloading");
        assert_eq!(status_after.revision, expected_revision);

        drop(held);
    }

    #[test]
    fn admission_timeout_leaves_the_single_worker_alive() {
        let temp = TempDir::new().unwrap();
        let (before_tx, before_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let error = retry_speech_with_timeout(
            temp.path(),
            SpeechWork::Hold {
                before_admission: Some(before_rx),
                release: release_rx,
                done: done_tx,
                fail: false,
            },
            std::time::Duration::from_millis(20),
        )
        .unwrap_err();
        assert_eq!(error.code, "speech_admission_pending");
        assert_eq!(
            solstone_core_local::install::status::read_status(temp.path(), "parakeet")
                .unwrap()
                .install_state,
            "idle"
        );
        assert!(solstone_core_local::install::lease::is_held(temp.path(), "parakeet").unwrap());
        before_tx.send(()).unwrap();
        release_tx.send(()).unwrap();
        done_rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap();
        assert_eq!(
            solstone_core_local::install::status::read_status(temp.path(), "parakeet")
                .unwrap()
                .install_state,
            "installed"
        );
    }

    #[test]
    fn structured_speech_refusals_preserve_the_source_english_count() {
        let source = "download size mismatch: expected 1 bytes, got 0";
        let code = "download_size_mismatch";
        let full_source = format!("{code}: {source}");
        for request in ["en-US", "en-XA", "unshipped"] {
            let root = TempDir::new().unwrap();
            let current =
                solstone_core_local::install::status::read_status(root.path(), "parakeet").unwrap();
            let locale = solstone_core_cli_copy::packaged_locale(Some(request));
            let cause = MessageDetail::cardinal(
                "journal.cli.install.archive.size",
                [("quantity", 1)],
                source.into(),
                [("expected", &1), ("actual", &0)],
            )
            .context_with(
                "journal.cli.transcribe.installation.coded",
                [("code", &code)],
            );
            let expected = if locale == ENGLISH {
                full_source.clone()
            } else {
                cause.render(locale)
            };
            let error = persist_speech_refusal(
                root.path(),
                &current,
                "speech_admission_failed",
                cause,
                locale,
            );
            assert_eq!(error.detail, expected);
            let state =
                solstone_core_local::install::status::read_status(root.path(), "parakeet").unwrap();
            assert_eq!(state.install_error.as_ref(), Some(&full_source));
            assert_eq!(
                solstone_core_local::install::status::display_error(root.path(), &state, locale),
                Some(expected)
            );
        }
    }

    #[test]
    fn speech_admission_config_error_is_readable_in_the_requesting_locale() {
        let root = TempDir::new().unwrap();
        let config = root.path().join("config");
        std::fs::create_dir(&config).unwrap();
        std::fs::write(config.join("journal.json"), b"[").unwrap();
        let source = solstone_core_journal_config::read_journal_config(root.path())
            .unwrap_err()
            .diagnostic();
        let locale = solstone_core_cli_copy::packaged_locale(Some("en-XA"));
        let refused = retry_speech_for(
            root.path(),
            SpeechWork::Coreml,
            std::time::Duration::from_secs(1),
            locale,
        )
        .unwrap_err();
        let status =
            solstone_core_local::install::status::read_status(root.path(), "parakeet").unwrap();
        assert_eq!(refused.code, "config_unreadable");
        assert_eq!(refused.detail, source.render_for_response(locale));
        assert_eq!(status.install_error, Some(source.to_string()));
        assert_eq!(
            solstone_core_local::install::status::display_error(root.path(), &status, locale),
            Some(refused.detail)
        );
    }

    #[test]
    fn unsupported_speech_target_refusal_survives_the_retry_response() {
        let temp = TempDir::new().unwrap();
        let result = retry_speech_with(
            temp.path(),
            SpeechWork::Linux {
                os: "linux",
                arch: "unsupported",
            },
        );
        assert!(result.is_err());
        let status =
            solstone_core_local::install::status::read_observed_status(temp.path(), "parakeet")
                .unwrap();
        assert_eq!(status.install_state, "failed");
        assert_eq!(status.error_code.as_deref(), Some("unsupported_platform"));
        assert!(!solstone_core_local::install::lease::is_held(temp.path(), "parakeet").unwrap());
    }

    #[test]
    fn windows_package_ok_projects_complete_without_fetch() {
        // Windows native qualification belongs to the caller. This injection is not signed-package proof.
        let temp = TempDir::new().expect("tempdir");
        let res = retry_speech_with(temp.path(), SpeechWork::WindowsPackage(Ok(())));
        assert!(res.is_ok());

        let parakeet_json = temp
            .path()
            .join("health")
            .join("providers")
            .join("parakeet.json");
        assert!(!parakeet_json.exists());

        let res2 = retry_speech_with(temp.path(), SpeechWork::WindowsPackage(Ok(())));
        assert!(res2.is_ok());

        let proj = solstone_core_sol_link::setup_progress::project_speech(None, false, true, None);
        assert_eq!(proj.state, "complete");
    }

    #[test]
    fn windows_package_err_is_stable() {
        // Windows native qualification belongs to the caller. This injection is not signed-package proof.
        let temp = TempDir::new().expect("tempdir");
        for _ in 0..2 {
            let err = retry_speech_with(
                temp.path(),
                SpeechWork::WindowsPackage(Err("different".into())),
            )
            .expect_err("must fail");
            assert_eq!(err.code, "speech_package_unavailable");
            assert_eq!(
                err.detail,
                "repair or reinstall the journal app, then restart your journal."
            );
        }
        let parakeet_json = temp
            .path()
            .join("health")
            .join("providers")
            .join("parakeet.json");
        assert!(!parakeet_json.exists());
    }

    #[tokio::test]
    async fn save_thinking_and_finalize_preserve_an_existing_local_refusal() {
        use axum::Extension;
        use axum::body::{Body, to_bytes};
        use axum::http::{Method, Request, StatusCode};
        use solstone_core_convey_http::identity::AccessBasis;
        use std::sync::Arc;
        use tower::ServiceExt;

        let temp = TempDir::new().expect("tempdir");
        let make_request = |method: Method, uri: &'static str, body: Option<serde_json::Value>| {
            let journal = temp.path();
            let app = solstone_core_sol_link::http::init_router_with_host(
                journal,
                Arc::new(ConveySetupHost::new(
                    solstone_core_backup_web::BackupWebDeps::new(journal.to_path_buf()),
                )),
            )
            .layer(Extension(AccessBasis::Localhost));
            async move {
                let mut builder = Request::builder().method(method).uri(uri);
                let body_payload = if let Some(val) = body {
                    builder = builder.header("content-type", "application/json");
                    Body::from(val.to_string())
                } else {
                    Body::empty()
                };
                let resp = app
                    .oneshot(builder.body(body_payload).unwrap())
                    .await
                    .unwrap();
                let status = resp.status();
                let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
                let json: serde_json::Value =
                    serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
                (status, json)
            }
        };

        let _ = ConveySetupHost::new(solstone_core_backup_web::BackupWebDeps::new(
            temp.path().to_path_buf(),
        ))
        .start_local(temp.path());
        let (status, _) = make_request(
            Method::POST,
            "/init/api/action",
            Some(serde_json::json!({"action": "save_thinking", "choice": "later"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, state) = make_request(Method::GET, "/init/api/state", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(state["downloads"]["thinking"]["state"], "error");
        let err_code = state["downloads"]["thinking"]["error"]["code"]
            .as_str()
            .unwrap();
        assert!(err_code == "installer_missing" || err_code == "installer_launch_failed");
        assert_eq!(state["thinking"]["choice"], "later");

        // 4. Before finalize, establish::current_candidate then establish::lock_in
        let _ = solstone_core_sol_link::establish::current_candidate(temp.path());
        let _ = solstone_core_sol_link::establish::lock_in(temp.path());

        // 5. POST /init/finalize with body {"lane":"later","name":"Ada"}. Response JSON success is true.
        let (status, fin_json) = make_request(
            Method::POST,
            "/init/finalize",
            Some(serde_json::json!({"lane": "later", "name": "Ada"})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(fin_json["success"], true);

        // 6. GET again: same error code, choice still "local".
        let (status, state2) = make_request(Method::GET, "/init/api/state", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(state2["downloads"]["thinking"]["error"]["code"], err_code);
        assert_eq!(state2["thinking"]["choice"], "later");
    }
}
