// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether a mailbox's provider sign-in is held where this process can use it.
//!
//! Sign-ins live in the sign-in custody store, never in `journal.json`. On a
//! computer with no key store a Google sign-in is held only in the memory of
//! the running journal, so another process (the hourly scheduled child, a
//! command line sync) cannot see it and must not treat it as missing.

use std::path::Path;

use serde::{Deserialize, Serialize};
use solstone_core_sign_in_custody::{self as custody, Loaded, Tier};

use crate::error::EmailError;
use crate::store::AuthMode;

/// Journal-relative path of the view-only Gmail sign-in.
pub const GMAIL_SIGN_IN_REL: &str = "config/gmail-sign-in.json";
/// Journal-relative path of the view-only Microsoft Graph sign-in.
pub const MICROSOFT_SIGN_IN_REL: &str = "config/microsoft-sign-in.json";
/// Journal-relative path of the Microsoft Graph rotating-refresh crash sidecar.
pub const MICROSOFT_SIGN_IN_RENEWAL_REL: &str = "config/microsoft-sign-in.json.renewal";
/// Journal-relative path of an open-provider mail sign-in.
pub const MAIL_SIGN_IN_REL: &str = "config/email-sign-in.json";

/// Where a mailbox's sign-in stands for this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presence {
    /// Held and opens here.
    Held,
    /// Absent, or held under a key this computer cannot open.
    Needed,
    /// The key store is not reachable right now; try again later.
    StoreUnavailable,
    /// Held in the running journal's memory, out of this process's reach.
    HeldByJournal,
}

/// The sign-in file a mailbox signed in with `mode` uses, if any.
#[must_use]
pub fn sign_in_rel(mode: AuthMode) -> Option<&'static str> {
    match mode {
        AuthMode::Password => None,
        AuthMode::OAuth => Some(MAIL_SIGN_IN_REL),
        AuthMode::GmailApi => Some(GMAIL_SIGN_IN_REL),
        AuthMode::MicrosoftGraph => Some(MICROSOFT_SIGN_IN_REL),
    }
}

/// Whether a `mode` mailbox's sign-in lives in another process's memory: a
/// memory-only computer, and this process is not the running journal.
#[must_use]
pub fn held_by_running_journal(mode: AuthMode, tier: Tier, memory_holder: bool) -> bool {
    mode.is_gmail_api() && tier == Tier::MemoryOnly && !memory_holder
}

/// Read where a `mode` mailbox's sign-in stands. `None` for a password mailbox.
#[must_use]
pub fn presence(root: &Path, mode: AuthMode) -> Option<Presence> {
    let rel = sign_in_rel(mode)?;
    if held_by_running_journal(mode, custody::host_tier().0, custody::is_memory_holder())
        && !root.join(rel).exists()
    {
        return Some(Presence::HeldByJournal);
    }
    if mode.is_gmail_api() {
        use crate::gmail::{CustodyGmailTokenStore, GmailTokenStore};
        return Some(match CustodyGmailTokenStore::new(root).load() {
            Ok(Some(_)) => Presence::Held,
            Ok(None) | Err(EmailError::GmailSignInNeeded) => Presence::Needed,
            Err(_) => Presence::StoreUnavailable,
        });
    }
    Some(match custody::load(root, rel) {
        Ok(loaded) => presence_of(&loaded),
        Err(err) => {
            log::warn!("could not read the sign-in at {rel}: {err}");
            Presence::StoreUnavailable
        }
    })
}

/// How a custody read result reads for a mailbox.
#[must_use]
pub fn presence_of(loaded: &Loaded) -> Presence {
    match loaded {
        Loaded::Present(_) => Presence::Held,
        Loaded::Absent | Loaded::Unopenable => Presence::Needed,
        Loaded::Unavailable => Presence::StoreUnavailable,
    }
}

/// The error a `mode` mailbox reports when its sign-in stands at `presence`.
/// `None` when the sign-in is held.
#[must_use]
pub fn presence_error(mode: AuthMode, presence: Presence) -> Option<EmailError> {
    match presence {
        Presence::Held => None,
        Presence::Needed => Some(match mode {
            AuthMode::GmailApi => EmailError::GmailSignInNeeded,
            AuthMode::MicrosoftGraph => EmailError::MicrosoftSignInNeeded,
            AuthMode::OAuth | AuthMode::Password => EmailError::MailSignInNeeded,
        }),
        Presence::StoreUnavailable => Some(EmailError::SignInStoreUnavailable),
        Presence::HeldByJournal => Some(EmailError::SignInHeldByJournal),
    }
}

/// Check a `mode` mailbox's sign-in before opening it.
pub fn require(root: &Path, mode: AuthMode) -> crate::error::Result<()> {
    match presence(root, mode).and_then(|p| presence_error(mode, p)) {
        Some(err) => Err(err),
        None => Ok(()),
    }
}

/// Attention a connected `mode` mailbox needs because of its sign-in alone.
#[must_use]
pub fn attention(root: &Path, mode: AuthMode) -> Option<&'static str> {
    presence(root, mode)
        .and_then(|p| presence_error(mode, p))
        .and_then(|err| err.attention_reason())
}

/// Forget the Gmail sign-in, wherever it is held.
pub fn remove_gmail(root: &Path) -> crate::error::Result<()> {
    custody::remove(root, GMAIL_SIGN_IN_REL).map_err(|err| EmailError::Storage(err.to_string()))
}

/// Forget the Microsoft sign-in and any crash-recovery renewal sidecar, wherever
/// they are held. Never unlinks the sidecar `.lock` file.
pub fn remove_microsoft(root: &Path) -> crate::error::Result<()> {
    if !custody::exists(root, MICROSOFT_SIGN_IN_REL)
        && !custody::exists(root, MICROSOFT_SIGN_IN_RENEWAL_REL)
    {
        return Ok(());
    }
    let _refresh = crate::microsoft::refresh_lock(root)?;
    custody::remove(root, MICROSOFT_SIGN_IN_REL)
        .map_err(|err| EmailError::Storage(err.to_string()))?;
    custody::remove(root, MICROSOFT_SIGN_IN_RENEWAL_REL)
        .map_err(|err| EmailError::Storage(err.to_string()))
}

/// How this journal keeps sign-ins, as the pages show it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInCustody {
    /// `hardware`, `os_store` or `memory_only`.
    pub tier: String,
    /// The mechanism serving that tier (`memory` on the memory-only tier).
    pub mechanism: String,
    #[serde(default)]
    pub keyring_locked: bool,
    #[serde(default)]
    pub unavailable: bool,
    #[serde(default)]
    pub temporary_ended: bool,
    #[serde(default)]
    pub temporary_active: bool,
    #[serde(default)]
    pub plain_file: bool,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub system: String,
}

/// How sign-ins are kept for `root` on this computer.
#[must_use]
pub fn custody_status(root: &Path, mode: Option<AuthMode>, temporary: bool) -> SignInCustody {
    let status = custody::status(root);
    let platform = std::env::consts::OS;
    let system = match platform {
        "linux" => linux_release().unwrap_or_else(|| "linux".to_owned()),
        "macos" => "macos".to_owned(),
        "windows" => "windows".to_owned(),
        _ => platform.to_owned(),
    };
    SignInCustody {
        tier: status.tier.as_str().to_owned(),
        mechanism: status.mechanism.to_owned(),
        keyring_locked: status.keyring_locked,
        unavailable: status.saved_key_unavailable,
        temporary_active: mode == Some(AuthMode::GmailApi)
            && custody::in_memory(root, GMAIL_SIGN_IN_REL),
        temporary_ended: temporary
            && mode == Some(AuthMode::GmailApi)
            && custody::is_memory_holder()
            && !custody::in_memory(root, GMAIL_SIGN_IN_REL)
            && !root.join(GMAIL_SIGN_IN_REL).exists(),
        plain_file: mode
            .and_then(sign_in_rel)
            .is_some_and(|rel| custody::is_plain(root, rel)),
        platform: platform.to_owned(),
        system,
    }
}

fn linux_release() -> Option<String> {
    let release = std::fs::read_to_string("/etc/os-release").ok()?;
    let field = |key: &str| {
        release
            .lines()
            .find_map(|line| line.strip_prefix(key))
            .map(|v| v.trim_matches('"'))
    };
    let label = format!(
        "{} {}",
        field("NAME=")?,
        field("VERSION_ID=").unwrap_or_default()
    );
    Some(
        label
            .trim()
            .chars()
            .take(64)
            .collect::<String>()
            .to_lowercase(),
    )
}

#[must_use]
pub fn blocked_by_keyring(root: &Path, mode: AuthMode) -> bool {
    sign_in_rel(mode).is_some_and(|rel| custody::needs_unlock(root, rel))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_or_unopenable_sign_in_asks_for_a_fresh_one_and_names_its_provider() {
        for loaded in [Loaded::Absent, Loaded::Unopenable] {
            let presence = presence_of(&loaded);
            assert_eq!(presence, Presence::Needed);
            let gmail = presence_error(AuthMode::GmailApi, presence).unwrap();
            assert_eq!(gmail.attention_reason(), Some("gmail_sign_in_needed"));
            let microsoft = presence_error(AuthMode::MicrosoftGraph, presence).unwrap();
            assert_eq!(
                microsoft.attention_reason(),
                Some("microsoft_sign_in_needed")
            );
            let open = presence_error(AuthMode::OAuth, presence).unwrap();
            assert_eq!(open.attention_reason(), Some("mail_sign_in_needed"));
        }
    }

    #[test]
    fn a_key_store_that_is_down_is_retried_without_attention() {
        let presence = presence_of(&Loaded::Unavailable);
        for mode in [
            AuthMode::GmailApi,
            AuthMode::MicrosoftGraph,
            AuthMode::OAuth,
        ] {
            let err = presence_error(mode, presence).unwrap();
            assert_eq!(err.code(), "sign_in_store_unavailable");
            assert_eq!(err.attention_reason(), None);
            assert!(err.is_transient());
        }
        assert!(presence_error(AuthMode::GmailApi, Presence::Held).is_none());
        assert!(presence_error(AuthMode::MicrosoftGraph, Presence::Held).is_none());
    }

    #[test]
    fn only_another_process_on_a_memory_only_computer_leaves_a_sign_in_mailbox_alone() {
        for mode in [
            AuthMode::GmailApi,
            AuthMode::MicrosoftGraph,
            AuthMode::OAuth,
        ] {
            assert_eq!(
                held_by_running_journal(mode, Tier::MemoryOnly, false),
                mode.is_gmail_api()
            );
            assert!(!held_by_running_journal(mode, Tier::MemoryOnly, true));
            assert!(!held_by_running_journal(mode, Tier::Hardware, false));
            assert!(!held_by_running_journal(mode, Tier::OsStore, false));
        }
        assert!(!held_by_running_journal(
            AuthMode::Password,
            Tier::MemoryOnly,
            false
        ));
        let err = presence_error(AuthMode::GmailApi, Presence::HeldByJournal).unwrap();
        assert_eq!(err.attention_reason(), None);
    }
}
