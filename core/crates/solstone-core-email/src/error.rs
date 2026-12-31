// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Typed errors for the email source, aligned with RFC 5530 IMAP response codes.

use thiserror::Error;

/// Failure modes surfaced by the email source and its read-only IMAP client.
#[derive(Debug, Error)]
pub enum EmailError {
    /// The mail server rejected the username or password.
    #[error("the mail server rejected the username or password")]
    AuthFailed,
    /// The account requires an application-specific password instead of its main password.
    #[error("this account requires an app password instead of its regular password")]
    AppPasswordRequired,
    /// The provider requires a web sign-in before allowing IMAP access.
    #[error("sign in to your email provider on the web to approve this connection")]
    WebLoginRequired,
    /// The password or app password has expired.
    #[error("the email password or app password has expired")]
    PasswordExpired,
    /// The server disabled password login and advertises only OAuth mechanisms.
    #[error("this mail server requires OAuth sign-in rather than password sign-in over IMAP")]
    OAuthRequired,
    /// Google refused or revoked the view-only sign-in (`invalid_grant`).
    /// Already synced mail stays; the owner can use an app password.
    #[error("Google stopped this sign-in")]
    GmailSignInStopped,
    /// A Gmail API mailbox whose sign-in is not held here, or is held under
    /// a key this computer cannot open (a moved or restored journal).
    #[error("this journal needs a fresh Google sign-in")]
    GmailSignInNeeded,
    /// Microsoft refused or revoked the view-only sign-in (`invalid_grant` / AADSTS).
    /// Already synced mail stays; the owner must sign in with Microsoft again.
    #[error("Microsoft stopped this sign-in")]
    MicrosoftSignInStopped,
    /// A Microsoft mailbox whose sign-in is not held here, or is held under
    /// a key this computer cannot open (a moved or restored journal).
    #[error("this journal needs a fresh Microsoft sign-in")]
    MicrosoftSignInNeeded,
    /// The signed-in Microsoft account has no Outlook.com mailbox.
    #[error("this Microsoft account does not have an Outlook.com mailbox")]
    MicrosoftNoMailbox,
    /// An open-provider sign-in mailbox whose sign-in is not held here, or is
    /// held under a key this computer cannot open.
    #[error("this journal needs a fresh sign-in with the mail provider")]
    MailSignInNeeded,
    /// The key store that opens sign-ins is not reachable right now (for
    /// example a keyring still locked before login). Sync tries again later.
    #[error("the sign-in key store is unavailable right now")]
    SignInStoreUnavailable,
    /// This computer keeps mail sign-ins only in the running journal's
    /// memory, so another process cannot use them.
    #[error("this computer keeps mail sign-ins only in the running journal")]
    SignInHeldByJournal,
    /// Gmail authenticated, but no `\All` (All Mail) folder is exposed over IMAP.
    #[error("All Mail is not exposed over IMAP")]
    AllMailHidden,
    /// IMAP access is disabled for the account (provider setting or admin policy).
    #[error("IMAP access is disabled for this account")]
    ImapDisabled,
    /// Server temporarily limited connections or throttled requests.
    #[error("the mail server is temporarily limiting connections: {0}")]
    RateLimited(String),
    /// Loopback server presented an untrusted or self-signed TLS certificate.
    #[error("the local mail server certificate is not trusted yet: {detail}")]
    TlsUntrustedCert {
        /// Lowercase hex SHA-256 fingerprint of the presented leaf certificate.
        fingerprint: String,
        /// Human-readable TLS verification detail.
        detail: String,
    },
    /// TLS handshake or STARTTLS security contract failed.
    #[error("could not establish a secure TLS connection: {0}")]
    TlsFailed(String),
    /// Could not reach or maintain a connection to the mail server.
    #[error("could not reach the mail server: {0}")]
    Unreachable(String),
    /// One message's reply was over the size limit. The rest of the mailbox can still be read.
    #[error("a message is too large to read")]
    MessageTooLarge,
    /// One message was cut off or ran out of time, although the server still answers.
    #[error("a message did not arrive whole")]
    MessageIncomplete,
    /// Server response violated the expected read-only IMAP protocol contract.
    #[error("unexpected IMAP response: {0}")]
    Protocol(String),
    /// The read-only wire guard refused a command that could mutate the mailbox.
    #[error("read-only IMAP guard refused command: {0}")]
    ReadOnlyGuard(String),
    /// Invalid owner input (email address, host, port, password, range, or message types).
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// Email source is not connected.
    #[error("email source is not connected")]
    NotConnected,
    /// Another email scan or sync operation holds the source lock.
    #[error("another email scan or sync is already running")]
    Busy,
    /// Scan or sync was cancelled by the owner.
    #[error("cancelled")]
    Cancelled,
    /// SQLite header cache failure.
    #[error("header cache error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// Something else in the journal held what this needed. The rest is kept for the next
    /// sync, which runs on its own.
    #[error("your journal was busy, so the next sync does the rest: {0}")]
    JournalBusy(String),
    /// Local storage or durable file write failure.
    #[error("storage error: {0}")]
    Storage(String),
}

impl EmailError {
    /// Stable machine-readable code for HTTP responses and persisted attention state.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::AuthFailed => "auth_failed",
            Self::AppPasswordRequired => "auth_app_password_required",
            Self::WebLoginRequired => "auth_web_login_required",
            Self::PasswordExpired => "auth_password_expired",
            Self::OAuthRequired => "auth_oauth_required",
            Self::GmailSignInStopped => "gmail_sign_in_stopped",
            Self::GmailSignInNeeded => "gmail_sign_in_needed",
            Self::MicrosoftSignInStopped => "microsoft_sign_in_stopped",
            Self::MicrosoftSignInNeeded => "microsoft_sign_in_needed",
            Self::MicrosoftNoMailbox => "no_mailbox",
            Self::MailSignInNeeded => "mail_sign_in_needed",
            Self::SignInStoreUnavailable => "sign_in_store_unavailable",
            Self::SignInHeldByJournal => "sign_in_held_by_journal",
            Self::AllMailHidden => "all_mail_hidden",
            Self::ImapDisabled => "imap_disabled",
            Self::RateLimited(_) => "rate_limited",
            Self::TlsUntrustedCert { .. } => "tls_untrusted_cert",
            Self::TlsFailed(_) => "tls_failed",
            Self::Unreachable(_) => "unreachable",
            Self::MessageTooLarge => "message_too_large",
            Self::MessageIncomplete => "message_incomplete",
            Self::Protocol(_) => "protocol",
            Self::ReadOnlyGuard(_) => "read_only_guard",
            Self::InvalidInput(_) => "invalid_input",
            Self::NotConnected => "not_connected",
            Self::Busy => "busy",
            Self::Cancelled => "cancelled",
            Self::JournalBusy(_) => "sync_incomplete",
            Self::Sqlite(_) | Self::Storage(_) => "storage",
        }
    }

    /// Whether this error puts the source into `needs_attention` and pauses
    /// automatic scheduled syncs until the owner fixes it. An Outlook mailbox
    /// stopped by `storage` is still tried each hour (`sync::live_start`).
    #[must_use]
    pub fn attention_reason(&self) -> Option<&'static str> {
        match self {
            Self::AuthFailed => Some("password_rejected"),
            Self::AppPasswordRequired => Some("auth_app_password_required"),
            Self::PasswordExpired => Some("auth_password_expired"),
            Self::WebLoginRequired => Some("auth_web_login_required"),
            Self::OAuthRequired => Some("auth_oauth_required"),
            Self::GmailSignInStopped => Some("gmail_sign_in_stopped"),
            Self::GmailSignInNeeded => Some("gmail_sign_in_needed"),
            Self::MicrosoftSignInStopped => Some("microsoft_sign_in_stopped"),
            Self::MicrosoftSignInNeeded => Some("microsoft_sign_in_needed"),
            Self::MailSignInNeeded => Some("mail_sign_in_needed"),
            Self::AllMailHidden => Some("all_mail_hidden"),
            Self::ImapDisabled => Some("imap_disabled"),
            Self::TlsUntrustedCert { .. } => Some("tls_untrusted_cert"),
            Self::TlsFailed(_) => Some("tls_failed"),
            Self::Storage(_) | Self::Sqlite(_) => Some("storage"),
            _ => None,
        }
    }

    /// The reason a sync that stopped on this error leaves behind when it
    /// fails again: a fault no owner action fixes and the next sync retries
    /// on its own. `None` for an error that already asks for attention, an
    /// owner cancel, a sync already running, or a key store that is down.
    #[must_use]
    pub fn sync_fault_reason(&self) -> Option<&'static str> {
        if self.attention_reason().is_some() {
            return None;
        }
        match self {
            Self::NotConnected
            | Self::Busy
            | Self::Cancelled
            | Self::SignInStoreUnavailable
            | Self::SignInHeldByJournal => None,
            Self::Unreachable(_) => Some("unreachable"),
            _ => Some("sync_incomplete"),
        }
    }

    /// Whether retrying with a fresh connection is safe and expected to recover.
    #[must_use]
    pub fn is_transient(&self) -> bool {
        matches!(
            self,
            Self::Unreachable(_)
                | Self::Protocol(_)
                | Self::RateLimited(_)
                | Self::MessageIncomplete
                | Self::SignInStoreUnavailable
        )
    }
}

pub type Result<T> = std::result::Result<T, EmailError>;
