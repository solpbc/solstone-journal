// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the app shows for the journal's run state, read from
//! `journal service __app-status` and from whether the journal answers on its
//! loopback port.

use serde::{Deserialize, Serialize};

pub const APP_STATUS_SCHEMA: &str = "solstone-journal-app-status-v1";

/// One reading of `journal service __app-status`.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ServiceStatus {
    pub schema: String,
    /// `None` until a journal is set up on this PC.
    pub journal: Option<String>,
    pub installed: bool,
    /// The owner's run intent, recorded on the scheduled task: a stop clears it.
    pub wants_running: bool,
    /// The scheduled task has a running instance.
    pub running: bool,
    /// The journal's supervisor reports ready.
    pub ready: bool,
    pub starts_at_sign_in: bool,
    pub port: Option<u16>,
    /// Another account on this computer is running its journal.
    #[serde(default)]
    pub other_account_journal: bool,
}

impl ServiceStatus {
    /// Even a disabled task can have a run that status cannot currently see.
    pub fn stop_before_quit(&self) -> bool {
        self.installed || self.running || self.ready || self.wants_running
    }

    /// Parse the last JSON line the command printed.
    pub fn parse(stdout: &str) -> Result<Self, String> {
        let line = stdout
            .lines()
            .rev()
            .find(|line| line.trim_start().starts_with('{'))
            .ok_or_else(|| crate::i18n::text("error.status.missing"))?;
        let status: Self = serde_json::from_str(line).map_err(|error| {
            app_warn!("parsing journal status JSON failed: {error}");
            crate::i18n::text("status.failed")
        })?;
        if status.schema != APP_STATUS_SCHEMA {
            app_warn!("unexpected journal status schema: {}", status.schema);
            return Err(crate::i18n::text("status.failed"));
        }
        Ok(status)
    }

    pub fn is_set_up(&self) -> bool {
        self.journal.is_some() && self.installed
    }
}

/// A private pipe names the running journal. Only explicit TCP mode needs
/// the scheduler's port. Never substitute a port for a failed pipe.
pub fn bound_port(
    pipe: std::io::Result<Option<std::path::PathBuf>>,
    runtime: impl FnOnce() -> Option<u16>,
    scheduled: impl FnOnce() -> Option<u16>,
) -> Option<u16> {
    match pipe.ok()? {
        Some(_) => runtime(),
        None => scheduled(),
    }
}

/// The run state the window shows, in the Mac app's words where they apply.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RunDisplay {
    Starting,
    Running,
    Stopped,
    NotRunning,
    OtherAccount,
}

/// The run state from one reading. An action the window has in flight
/// (starting, stopping) outranks this, and the window tracks that itself.
#[must_use]
pub fn run_display(status: &ServiceStatus, answering: bool) -> RunDisplay {
    if status.other_account_journal {
        RunDisplay::OtherAccount
    } else if answering && status.ready {
        RunDisplay::Running
    } else if status.running || status.ready {
        // The task runs and the journal has not answered yet: it is coming up.
        RunDisplay::Starting
    } else if !status.wants_running {
        RunDisplay::Stopped
    } else {
        RunDisplay::NotRunning
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(wants_running: bool, running: bool, ready: bool) -> ServiceStatus {
        ServiceStatus {
            schema: APP_STATUS_SCHEMA.to_owned(),
            journal: Some(r"C:\Users\owner\journal".to_owned()),
            installed: true,
            wants_running,
            running,
            ready,
            starts_at_sign_in: true,
            port: Some(5015),
            other_account_journal: false,
        }
    }

    #[test]
    fn another_accounts_journal_outranks_every_other_reading() {
        let mut held = status(true, true, true);
        held.other_account_journal = true;
        assert_eq!(run_display(&held, true), RunDisplay::OtherAccount);
        assert_eq!(run_display(&held, false), RunDisplay::OtherAccount);
    }

    #[test]
    fn an_older_journal_that_does_not_say_means_no_other_account() {
        let line = format!(
            r#"{{"schema":"{APP_STATUS_SCHEMA}","journal":null,"installed":false,"wants_running":false,"running":false,"ready":false,"starts_at_sign_in":false,"port":null}}"#
        );
        assert!(!ServiceStatus::parse(&line).unwrap().other_account_journal);
    }

    #[test]
    fn quit_checks_both_live_work_and_restart_intent() {
        let live = status(false, true, false);
        assert!(live.stop_before_quit());
        assert_eq!(run_display(&live, false), RunDisplay::Starting);
        assert!(status(true, false, false).stop_before_quit());
        assert!(status(false, false, true).stop_before_quit());
        assert!(status(false, false, false).stop_before_quit());
        assert!(!ServiceStatus::default().stop_before_quit());
    }

    #[test]
    fn a_ready_journal_that_answers_is_running() {
        assert_eq!(
            run_display(&status(true, true, true), true),
            RunDisplay::Running
        );
    }

    #[test]
    fn a_ready_marker_without_an_answer_is_not_yet_running() {
        assert_eq!(
            run_display(&status(true, true, true), false),
            RunDisplay::Starting
        );
    }

    #[test]
    fn the_owners_stop_reads_as_stopped_and_a_dead_resident_does_not() {
        assert_eq!(
            run_display(&status(false, false, false), false),
            RunDisplay::Stopped
        );
        assert_eq!(
            run_display(&status(true, false, false), false),
            RunDisplay::NotRunning
        );
    }

    #[test]
    fn parses_the_last_json_line_and_refuses_another_schema() {
        let parsed = ServiceStatus::parse(
            "noise\n{\"schema\":\"solstone-journal-app-status-v1\",\"journal\":null,\"installed\":false,\"wants_running\":false,\"running\":false,\"ready\":false,\"starts_at_sign_in\":false,\"port\":null}\n",
        )
        .unwrap();
        assert!(!parsed.is_set_up());
        assert!(ServiceStatus::parse("{\"schema\":\"other\"}").is_err());
        assert!(ServiceStatus::parse("").is_err());
    }

    #[test]
    fn a_live_pipe_never_waits_for_the_scheduler_or_falls_back_to_tcp() {
        let pipe = || Ok(Some("fixture".into()));
        let stalled = || panic!("scheduler queried");
        assert_eq!(bound_port(pipe(), || Some(5016), stalled), Some(5016));
        assert_eq!(bound_port(pipe(), || None, stalled), None);
        assert_eq!(
            bound_port(
                Err(std::io::ErrorKind::PermissionDenied.into()),
                || panic!(),
                stalled
            ),
            None
        );
        assert_eq!(bound_port(Ok(None), || panic!(), || Some(5017)), Some(5017));
    }
}
