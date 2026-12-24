// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Credential trait and error types for ChatGPT token consumers.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Closed outcomes for ChatGPT sign-in attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClosedOutcome {
    SignedIn,
    Denied,
    CallbackInvalid,
    PlanUsageNotGranted,
    AccountMismatch,
    RegistrationRefused,
    ExchangeFailed,
    Superseded,
    Busy,
    /// The saved sign-in is damaged, or the new one couldn't be saved.
    Storage,
    /// The saved sign-in couldn't be read just then, which may pass.
    ReadFailed,
    /// The key store can't be reached right now.
    StoreUnavailable,
    Cancelled,
    Expired,
}

impl ClosedOutcome {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::SignedIn => "signed_in",
            Self::Denied => "denied",
            Self::CallbackInvalid => "callback_invalid",
            Self::PlanUsageNotGranted => "plan_usage_not_granted",
            Self::AccountMismatch => "account_mismatch",
            Self::RegistrationRefused => "registration_refused",
            Self::ExchangeFailed => "exchange_failed",
            Self::Superseded => "superseded",
            Self::Busy => "busy",
            Self::Storage => "storage",
            Self::ReadFailed => "read_failed",
            Self::StoreUnavailable => "store_unavailable",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
        }
    }
}

impl fmt::Display for ClosedOutcome {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Credential errors for ChatGPT operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialError {
    SignInRequired,
    Busy,
    Storage(PathBuf),
    /// The key store that holds the sign-in can't be reached right now. Not to
    /// be confused with `Unavailable`, which is ChatGPT's own outage.
    StoreUnavailable,
    Io(String),
    GrantNotSaved,
    Network,
    Unavailable,
    Refused(Option<String>),
    Malformed(Option<String>),
    NotEligible,
}

impl fmt::Display for CredentialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SignInRequired => formatter.write_str(
                "ChatGPT sign-in required: run 'solstone journal thinking chatgpt sign-in'",
            ),
            Self::Busy => formatter.write_str("ChatGPT credential store is busy"),
            Self::Storage(path) => write!(
                formatter,
                "{}: credential storage is unreadable or corrupted; run 'solstone journal thinking chatgpt sign-out --forget'",
                path.display()
            ),
            Self::StoreUnavailable => formatter.write_str(
                "ChatGPT sign-in can't be opened right now: try again, and check the key store on your journal's computer",
            ),
            Self::Io(msg) => write!(formatter, "I/O error during credential operation: {msg}"),
            Self::GrantNotSaved => formatter.write_str(
                "ChatGPT token grant was received from the server but could not be saved to disk",
            ),
            Self::Network => {
                formatter.write_str("network error communicating with ChatGPT auth servers")
            }
            Self::Unavailable => {
                formatter.write_str("ChatGPT auth server is temporarily unavailable (429 or 5xx)")
            }
            Self::Refused(Some(code)) => write!(formatter, "ChatGPT request was refused: {code}"),
            Self::Refused(None) => {
                formatter.write_str("ChatGPT request was refused by the auth server")
            }
            Self::Malformed(Some(field)) => write!(
                formatter,
                "ChatGPT server returned malformed payload (missing or invalid {field})"
            ),
            Self::Malformed(None) => {
                formatter.write_str("ChatGPT server returned malformed payload")
            }
            Self::NotEligible => formatter.write_str("this ChatGPT account isn't eligible"),
        }
    }
}

impl std::error::Error for CredentialError {}

impl CredentialError {
    /// The reason code a thinking request or provider choice reports for this
    /// error. The detail beside it is each caller's own.
    pub fn generate_reason_code(&self) -> &'static str {
        match self {
            Self::SignInRequired => "chatgpt_sign_in_required",
            Self::NotEligible => "chatgpt_not_eligible",
            Self::Network => "network_unreachable",
            Self::Unavailable => "provider_unavailable",
            Self::Busy
            | Self::Io(_)
            | Self::GrantNotSaved
            | Self::Storage(_)
            | Self::StoreUnavailable => "pipeline_unavailable",
            Self::Refused(Some(code)) => {
                // Newer refusals carry a version in the middle or at the end.
                match code.replace("_v2_", "_").replace("_v2", "").as_str() {
                    "subscription_sharing_invalid_user" => "chatgpt_sign_in_required",
                    "subscription_sharing_user_not_eligible"
                    | "subscription_sharing_client_not_enabled"
                    | "subscription_sharing_unsupported_capability" => "chatgpt_not_eligible",
                    "usage_limit_reached" | "rate_limit_exceeded" => "chatgpt_usage_limit",
                    _ => "provider_response_invalid",
                }
            }
            Self::Refused(None) | Self::Malformed(_) => "provider_response_invalid",
        }
    }
}

/// Trait implemented by ChatGPT credential providers.
///
/// Consumers should call [`ChatGptCredential::access_token_after_rejection`] at most once
/// per failed request. If the resulting token is also rejected, they must call
/// [`ChatGptCredential::mark_token_rejected`] and stop retrying. Under worst-case contention
/// and retry conditions, this accounts for at most two credential calls totaling up to 150s.
pub trait ChatGptCredential: Send + Sync {
    /// Retrieve a valid access token.
    ///
    /// If an unexpired token with at least 5 minutes of remaining lifetime is available,
    /// it is returned lock-free. Otherwise, a single token refresh is attempted under the lock.
    /// Bound: up to 75s (45s lock wait + 30s network timeout).
    /// If an unknown HTTP response status is received during refresh, the owner remains signed in.
    fn access_token(&self) -> Result<String, CredentialError>;

    /// Attempt recovery after an access token was rejected (e.g. 401 Unauthorized).
    ///
    /// Refreshes if the file still holds `rejected`. If the stored token differs from
    /// `rejected` and has at least 5 minutes of lifetime remaining, it returns that token
    /// without refreshing.
    fn access_token_after_rejection(&self, rejected: &str) -> Result<String, CredentialError>;

    /// Mark an access token as rejected, clearing stored tokens if the file still holds `rejected`.
    fn mark_token_rejected(&self, rejected: &str) -> Result<(), CredentialError>;
}

#[cfg(test)]
mod tests {
    use super::CredentialError;

    #[test]
    fn every_error_has_one_reason_code() {
        for (error, reason_code) in [
            (CredentialError::SignInRequired, "chatgpt_sign_in_required"),
            (CredentialError::NotEligible, "chatgpt_not_eligible"),
            (CredentialError::Network, "network_unreachable"),
            (CredentialError::Unavailable, "provider_unavailable"),
            (CredentialError::Busy, "pipeline_unavailable"),
            (CredentialError::Io("kind".into()), "pipeline_unavailable"),
            (CredentialError::GrantNotSaved, "pipeline_unavailable"),
            (CredentialError::StoreUnavailable, "pipeline_unavailable"),
            (
                CredentialError::Storage("/test/path".into()),
                "pipeline_unavailable",
            ),
            (CredentialError::Refused(None), "provider_response_invalid"),
            (
                CredentialError::Malformed(None),
                "provider_response_invalid",
            ),
            (
                CredentialError::Malformed(Some("field".into())),
                "provider_response_invalid",
            ),
        ] {
            assert_eq!(error.generate_reason_code(), reason_code, "{error:?}");
        }
    }

    #[test]
    fn refusal_codes_read_the_same_with_and_without_a_version() {
        for (codes, reason_code) in [
            (
                [
                    "subscription_sharing_invalid_user",
                    "subscription_sharing_v2_invalid_user",
                    "subscription_sharing_invalid_user_v2",
                ],
                "chatgpt_sign_in_required",
            ),
            (
                [
                    "subscription_sharing_user_not_eligible",
                    "subscription_sharing_v2_user_not_eligible",
                    "subscription_sharing_user_not_eligible_v2",
                ],
                "chatgpt_not_eligible",
            ),
            (
                [
                    "subscription_sharing_client_not_enabled",
                    "subscription_sharing_v2_client_not_enabled",
                    "subscription_sharing_client_not_enabled_v2",
                ],
                "chatgpt_not_eligible",
            ),
            (
                [
                    "subscription_sharing_unsupported_capability",
                    "subscription_sharing_v2_unsupported_capability",
                    "subscription_sharing_unsupported_capability_v2",
                ],
                "chatgpt_not_eligible",
            ),
            (
                [
                    "usage_limit_reached",
                    "usage_v2_limit_reached",
                    "usage_limit_reached_v2",
                ],
                "chatgpt_usage_limit",
            ),
            (
                [
                    "rate_limit_exceeded",
                    "rate_v2_limit_exceeded",
                    "rate_limit_exceeded_v2",
                ],
                "chatgpt_usage_limit",
            ),
            (
                ["", "invalid_grant", "subscription_sharing_v3_invalid_user"],
                "provider_response_invalid",
            ),
        ] {
            for code in codes {
                assert_eq!(
                    CredentialError::Refused(Some(code.into())).generate_reason_code(),
                    reason_code,
                    "{code:?}"
                );
            }
        }
    }
}
