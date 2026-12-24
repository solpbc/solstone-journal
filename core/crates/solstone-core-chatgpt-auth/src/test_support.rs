// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Test support and synchronization hooks for ChatGPT auth testing.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use solstone_core_auth_flow::random_token;
use solstone_core_journal_io::AtomicWriteError;

use crate::store::{
    ChatGptSignInDoc, DIRECT_USE_SCOPE, Registration, Tokens, save_credential_file,
};

pub const REFRESH_MARKERS_ENV: &str = "SOLSTONE_CHATGPT_AUTH_REFRESH_MARKERS";

thread_local! {
    static FAIL_NEXT_GRANT_WRITE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static FAIL_NEXT_CHANGE: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
    static BEFORE_REFRESH_LOCK: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}

/// Fail this thread's next save of a changed sign-in, as a full disk would, after running
/// `action` in its place.
pub fn fail_next_change_after(action: impl FnOnce() + 'static) {
    FAIL_NEXT_CHANGE.with(|slot| *slot.borrow_mut() = Some(Box::new(action)));
}

pub(crate) fn take_fail_next_change() -> bool {
    let action = FAIL_NEXT_CHANGE.with(|slot| slot.borrow_mut().take());
    action.map(|action| action()).is_some()
}

/// Run `action` once on this thread, after a token is found stale and before the credential
/// lock is taken to refresh it.
pub fn before_next_refresh_lock(action: impl FnOnce() + 'static) {
    BEFORE_REFRESH_LOCK.with(|slot| *slot.borrow_mut() = Some(Box::new(action)));
}

pub(crate) fn before_refresh_lock() {
    record_refresh_marker_if_configured();
    let action = BEFORE_REFRESH_LOCK.with(|slot| slot.borrow_mut().take());
    if let Some(action) = action {
        action();
    }
}

pub fn set_fail_next_grant_write(fail: bool) {
    FAIL_NEXT_GRANT_WRITE.with(|c| c.set(fail));
}

pub fn take_fail_next_grant_write() -> bool {
    FAIL_NEXT_GRANT_WRITE.with(|c| c.replace(false))
}

pub fn record_refresh_marker_if_configured() {
    let dir = match std::env::var(REFRESH_MARKERS_ENV) {
        Ok(v) => PathBuf::from(v),
        Err(_) => return,
    };

    if !dir.is_dir() {
        return;
    }
    let pid = std::process::id();
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let rand = random_token(4).unwrap_or_default();
    let marker_path = dir.join(format!("refresh-{pid}-{now}-{rand}.marker"));
    let _ = fs::write(marker_path, b"marker");
}

pub fn write_test_credential(journal: &Path, signed_in: bool) -> Result<(), AtomicWriteError> {
    let now = crate::store::now_secs();
    let doc = ChatGptSignInDoc {
        version: 1,
        host_id: "solstone-test-host".to_string(),
        epoch: 1,
        sign_in_id: if signed_in {
            Some("test-sign-in-id".to_string())
        } else {
            None
        },
        registration: Some(Registration {
            client_id: "oaiapp_test".to_string(),
            client_refused: false,
        }),
        subject: Some("user-sub-123".to_string()),
        email: Some("user@example.com".to_string()),
        plan_usage_declined: false,
        tokens: if signed_in {
            Some(Tokens {
                access_token: "test-access-token".to_string(),
                refresh_token: "test-refresh-token".to_string(),
                expires_at: now.saturating_add(86400),
                scopes: vec![
                    "openid".to_string(),
                    "profile".to_string(),
                    "email".to_string(),
                    DIRECT_USE_SCOPE.to_string(),
                ],
            })
        } else {
            None
        },
    };
    save_credential_file(journal, &doc)
}

pub fn write_expired_test_credential(journal: &Path) -> Result<(), AtomicWriteError> {
    let doc = ChatGptSignInDoc {
        version: 1,
        host_id: "solstone-test-host".to_string(),
        epoch: 1,
        sign_in_id: Some("test-sign-in-id".to_string()),
        registration: Some(Registration {
            client_id: "oaiapp_test".to_string(),
            client_refused: false,
        }),
        subject: Some("user-sub-123".to_string()),
        email: Some("user@example.com".to_string()),
        plan_usage_declined: false,
        tokens: Some(Tokens {
            access_token: "expired-access-token".to_string(),
            refresh_token: "test-refresh-token".to_string(),
            expires_at: 0,
            scopes: vec![
                "openid".to_string(),
                "profile".to_string(),
                "email".to_string(),
                DIRECT_USE_SCOPE.to_string(),
            ],
        }),
    };
    save_credential_file(journal, &doc)
}

pub fn write_unreadable_test_credential(journal: &Path) -> Result<(), std::io::Error> {
    let path = crate::store::credential_path(journal);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, b"not valid json")
}

const KEY_FILE_ASIDE: &str = "test-key-store.held";

/// Make this journal's key store unreachable, as it is before a keyring is unlocked. The saved
/// key can't be read, which the sign-in store answers as a store that is down, on every
/// platform and without touching the computer's own.
pub fn take_test_key_store_down(journal: &Path) {
    let key = journal.join(solstone_core_sign_in_custody::KEY_FILE);
    if key.is_file() {
        fs::rename(&key, journal.join(KEY_FILE_ASIDE)).expect("key file is held");
    }
    fs::create_dir_all(&key).expect("key store goes down");
}

/// Undo [`take_test_key_store_down`].
pub fn bring_test_key_store_back(journal: &Path) {
    let key = journal.join(solstone_core_sign_in_custody::KEY_FILE);
    fs::remove_dir(&key).expect("key store comes back");
    let held = journal.join(KEY_FILE_ASIDE);
    if held.is_file() {
        fs::rename(held, key).expect("key file is put back");
    }
}

/// A sealed sign-in whose key store is down. Its contents are made up, so it never opens.
pub fn write_unreachable_test_credential(journal: &Path) -> Result<(), std::io::Error> {
    let path = crate::store::credential_path(journal);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        path,
        br#"{"solstone_sealed":1,"key_id":"aa","nonce":"aa","ciphertext":"aa"}"#,
    )?;
    take_test_key_store_down(journal);
    Ok(())
}

pub fn write_test_credential_with_identity(
    journal: &Path,
    sign_in_id: Option<&str>,
    subject: Option<&str>,
) -> Result<(), AtomicWriteError> {
    let now = crate::store::now_secs();
    let doc = ChatGptSignInDoc {
        version: 1,
        host_id: "solstone-test-host".to_string(),
        epoch: 1,
        sign_in_id: sign_in_id.map(str::to_string),
        registration: Some(Registration {
            client_id: "oaiapp_test".to_string(),
            client_refused: false,
        }),
        subject: subject.map(str::to_string),
        email: Some("user@example.com".to_string()),
        plan_usage_declined: false,
        tokens: Some(Tokens {
            access_token: "test-access-token".to_string(),
            refresh_token: "test-refresh-token".to_string(),
            expires_at: now.saturating_add(86400),
            scopes: vec![
                "openid".to_string(),
                "profile".to_string(),
                "email".to_string(),
                DIRECT_USE_SCOPE.to_string(),
            ],
        }),
    };
    save_credential_file(journal, &doc)
}
