// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fmt;

pub const LOCAL_TARGET_UNAVAILABLE_MESSAGE: &str = "couldn't reach the selected journal. make sure your journal is running (run 'solstone journal up', open the journal app, or check 'solstone journal doctor'), or set SOLSTONE_CONVEY_PORT to select a TCP port. to connect a coding agent, run 'solstone mcp'.";
pub const UNREACHABLE_MESSAGE: &str = "couldn't reach your journal over HTTP. make sure your journal is running (run 'solstone journal up', open the journal app, or check 'solstone journal doctor'). to connect a coding agent, run 'solstone mcp'.";
pub const TIMEOUT_MESSAGE: &str = "The journal didn't answer in time.";
pub const SERVICE_DOWN_MESSAGE: &str =
    "journal isn't running. start it with 'solstone journal up' and retry.";
pub const MALFORMED_RESPONSE_MESSAGE: &str = "the journal response couldn't be read.";
pub const SERVER_ERROR_MESSAGE: &str = "The journal returned an unreadable error.";
pub const NOT_SET_UP_MESSAGE: &str = "your journal isn't set up yet. finish setup, then try again.";
pub const LOCAL_CONVEY_TIMEOUT_REASON: &str = "local_convey_timeout";

#[derive(Debug, Clone, PartialEq)]
pub enum ClientError {
    LocalTargetUnavailable,
    LocalAccessClosed,
    Unreachable {
        detail: Option<String>,
    },
    Timeout {
        detail: Option<String>,
        presentation: Option<solstone_core_cli_copy::Diagnostic>,
    },
    MalformedSuccess {
        status: Option<u16>,
    },
    UnreadableServerError {
        status: Option<u16>,
    },
    /// The journal sent the call to its first-run setup page.
    NotSetUp {
        status: u16,
    },
    ReasonRejected {
        status: u16,
        error: String,
        reason_code: Option<String>,
        detail: Option<String>,
        payload: Box<serde_json::Value>,
    },
}

pub fn service_down_for(locale: &str) -> String {
    solstone_core_cli_copy::render_for(locale, "journal.cli.streams.supervisor", &[])
}

impl ClientError {
    #[must_use]
    pub fn message_for(&self, locale: &str) -> String {
        let id = match self {
            ClientError::LocalAccessClosed => "journal.cli.client.error.port.closed",
            ClientError::LocalTargetUnavailable => "journal.cli.client.error.target.unavailable.v2",
            ClientError::Unreachable { .. } => "journal.cli.client.error.unreachable.v2",
            ClientError::Timeout { .. } => "journal.cli.client.error.timeout",
            ClientError::MalformedSuccess { .. } => "journal.cli.client.error.malformed",
            ClientError::UnreadableServerError { .. } => "journal.cli.client.error.unreadable",
            ClientError::NotSetUp { .. } => "journal.cli.client.error.not.set.up",
            ClientError::ReasonRejected { error, .. } => return error.to_owned(),
        };
        solstone_core_cli_copy::render_for(locale, id, &[])
    }

    #[must_use]
    pub fn unreachable(detail: impl Into<Option<String>>) -> Self {
        Self::Unreachable {
            detail: detail.into(),
        }
    }

    #[must_use]
    pub fn timeout(detail: impl Into<Option<String>>) -> Self {
        Self::Timeout {
            detail: detail.into(),
            presentation: None,
        }
    }

    #[must_use]
    pub fn message(&self) -> &str {
        match self {
            ClientError::LocalAccessClosed => {
                static ENGLISH: std::sync::OnceLock<String> = std::sync::OnceLock::new();
                ENGLISH.get_or_init(|| self.message_for("en-US"))
            }
            ClientError::LocalTargetUnavailable => LOCAL_TARGET_UNAVAILABLE_MESSAGE,
            ClientError::Unreachable { .. } => UNREACHABLE_MESSAGE,
            ClientError::Timeout { .. } => TIMEOUT_MESSAGE,
            ClientError::MalformedSuccess { .. } => MALFORMED_RESPONSE_MESSAGE,
            ClientError::UnreadableServerError { .. } => SERVER_ERROR_MESSAGE,
            ClientError::NotSetUp { .. } => NOT_SET_UP_MESSAGE,
            ClientError::ReasonRejected { error, .. } => error,
        }
    }

    #[must_use]
    pub fn reason_code(&self) -> Option<&str> {
        match self {
            ClientError::Timeout { .. } => Some(LOCAL_CONVEY_TIMEOUT_REASON),
            ClientError::ReasonRejected { reason_code, .. } => reason_code.as_deref(),
            _ => None,
        }
    }

    #[must_use]
    pub fn detail(&self) -> Option<&str> {
        match self {
            ClientError::Unreachable { detail }
            | ClientError::Timeout { detail, .. }
            | ClientError::ReasonRejected { detail, .. } => detail.as_deref(),
            ClientError::LocalTargetUnavailable
            | ClientError::LocalAccessClosed
            | ClientError::MalformedSuccess { .. }
            | ClientError::UnreadableServerError { .. }
            | ClientError::NotSetUp { .. } => None,
        }
    }

    #[must_use]
    pub fn detail_for(&self, locale: &str) -> Option<String> {
        match self {
            Self::Timeout {
                presentation: Some(message),
                ..
            } => Some(message.render(locale)),
            _ => self.detail().map(str::to_owned),
        }
    }

    #[must_use]
    pub fn status(&self) -> Option<u16> {
        match self {
            ClientError::MalformedSuccess { status }
            | ClientError::UnreadableServerError { status } => *status,
            ClientError::ReasonRejected { status, .. } | ClientError::NotSetUp { status } => {
                Some(*status)
            }
            ClientError::LocalTargetUnavailable
            | ClientError::LocalAccessClosed
            | ClientError::Unreachable { .. }
            | ClientError::Timeout { .. } => None,
        }
    }

    #[must_use]
    pub fn payload(&self) -> Option<&serde_json::Value> {
        match self {
            ClientError::ReasonRejected { payload, .. } => Some(payload),
            _ => None,
        }
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl std::error::Error for ClientError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reachability_errors_stay_aligned_between_message_and_english_catalog() {
        assert_eq!(
            ClientError::LocalTargetUnavailable.message(),
            ClientError::LocalTargetUnavailable.message_for("en-US")
        );
        let unreachable = ClientError::unreachable(None);
        assert_eq!(unreachable.message(), unreachable.message_for("en-US"));
    }
}
