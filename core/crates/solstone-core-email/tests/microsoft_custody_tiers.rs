// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Process-isolated sign-in custody tier tests for Microsoft Graph sign-in
//! (hardware sealing, `.renewal` crash recovery, `Loaded::Unavailable` vs
//! `Loaded::Unopenable`, and desktop private-file refresh).
//!
//! Kept in an integration test binary so mutating `set_host_source_for_tests`
//! never races with parallel unit tests inside `solstone-core-email`.

use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use jiff::Timestamp;
use serde_json::json;
use solstone_core_email::error::EmailError;
use solstone_core_email::imap::ImapSource;
use solstone_core_email::microsoft::{
    CustodyMicrosoftTokenStore, MICROSOFT_MAILBOX_NAME, MicrosoftClient, MicrosoftGraphSource,
    MicrosoftTokenStore, RetrySleeper, StoredMicrosoftTokens,
};
use solstone_core_email::sign_in::{
    MICROSOFT_SIGN_IN_REL, MICROSOFT_SIGN_IN_RENEWAL_REL, Presence, presence, presence_error,
};
use solstone_core_email::store::AuthMode;
use solstone_core_oauth::oidc::JwksCache;
use solstone_core_oauth::ssrf::{HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError};
use solstone_core_sign_in_custody::{
    self as custody, GuardError, KeyGuard, Loaded, MemoryTierPolicy, Tier,
};

static SERIAL: Mutex<()> = Mutex::new(());
static MACHINE: AtomicU8 = AtomicU8::new(1);
static LOCKED: AtomicBool = AtomicBool::new(false);
static UNAVAILABLE: AtomicBool = AtomicBool::new(false);

struct TestGuard(Tier);

impl KeyGuard for TestGuard {
    fn mechanism(&self) -> &'static str {
        "test-hw"
    }

    fn tier(&self) -> Tier {
        self.0
    }

    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        if LOCKED.load(Ordering::SeqCst) {
            return Err(GuardError::Locked);
        }
        if UNAVAILABLE.load(Ordering::SeqCst) {
            return Err(GuardError::Unavailable("keyring locked".into()));
        }
        let m = MACHINE.load(Ordering::SeqCst);
        let mut out = vec![m];
        out.extend(key.iter().map(|b| b ^ m ^ (label.len() as u8)));
        Ok(out)
    }

    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        if LOCKED.load(Ordering::SeqCst) {
            return Err(GuardError::Locked);
        }
        if UNAVAILABLE.load(Ordering::SeqCst) {
            return Err(GuardError::Unavailable("keyring locked".into()));
        }
        let m = MACHINE.load(Ordering::SeqCst);
        if blob.first() != Some(&m) || blob.len() != 33 {
            return Err(GuardError::Refused("different machine".into()));
        }
        let mut key = [0u8; 32];
        for (idx, b) in blob[1..].iter().enumerate() {
            key[idx] = b ^ m ^ (label.len() as u8);
        }
        Ok(key)
    }
}

fn hw_host() -> Vec<Box<dyn KeyGuard>> {
    vec![Box::new(TestGuard(Tier::Hardware))]
}

fn bare_host() -> Vec<Box<dyn KeyGuard>> {
    Vec::new()
}

struct ResetGuard;
impl Drop for ResetGuard {
    fn drop(&mut self) {
        LOCKED.store(false, Ordering::SeqCst);
        UNAVAILABLE.store(false, Ordering::SeqCst);
        MACHINE.store(1, Ordering::SeqCst);
        custody::set_host_source_for_tests(None);
    }
}

struct NoopSleeper;
impl RetrySleeper for NoopSleeper {
    fn sleep(&self, _dur: std::time::Duration) {}
}

struct ScriptedHttp {
    responses: Mutex<VecDeque<Result<HttpResponse, SsrfFetchError>>>,
    requests: Mutex<Vec<HttpRequest>>,
}

impl ScriptedHttp {
    fn new(responses: Vec<Result<HttpResponse, SsrfFetchError>>) -> Self {
        Self {
            responses: Mutex::new(VecDeque::from(responses)),
            requests: Mutex::new(Vec::new()),
        }
    }

    fn ok_json(v: serde_json::Value) -> Result<HttpResponse, SsrfFetchError> {
        Ok(HttpResponse {
            status: 200,
            headers: vec![],
            body: v.to_string().into_bytes(),
        })
    }
}

impl OAuthHttpClient for ScriptedHttp {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, SsrfFetchError> {
        self.requests.lock().unwrap().push(request.clone());
        self.responses
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or(Err(SsrfFetchError::Connect))
    }
}

fn sample_tokens(access: &str, refresh: &str, expires_at_ms: i64) -> StoredMicrosoftTokens {
    StoredMicrosoftTokens {
        access_token: access.to_owned(),
        refresh_token: Some(refresh.to_owned()),
        expires_at_ms: Some(expires_at_ms),
        account: "maya@outlook.com".to_owned(),
        subject: "sub-custody-001".to_owned(),
    }
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn config_entries(root: &Path) -> Vec<String> {
    let dir = root.join("config");
    let Ok(rd) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn persistent_tier_seals_tokens_recovers_renewal_and_distinguishes_unavailable_vs_unopenable() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let _reset = ResetGuard;
    MACHINE.store(1, Ordering::SeqCst);
    UNAVAILABLE.store(false, Ordering::SeqCst);
    custody::set_host_source_for_tests(Some(hw_host));

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let store = CustodyMicrosoftTokenStore::new(root);

    // 1. Sealed on disk: zero plaintext access/refresh token bytes, fails JSON parse directly.
    let now_ms = Timestamp::now().as_millisecond();
    let tok = sample_tokens(
        "secret-access-token-xyz",
        "secret-refresh-token-abc",
        now_ms + 3_600_000,
    );
    store.store(&tok).unwrap();
    let disk_bytes = fs::read(root.join(MICROSOFT_SIGN_IN_REL)).unwrap();
    assert!(root.join(custody::KEY_FILE).exists());
    assert!(!contains_bytes(&disk_bytes, b"secret-access-token-xyz"));
    assert!(!contains_bytes(&disk_bytes, b"secret-refresh-token-abc"));
    assert!(!contains_bytes(&disk_bytes, b"sub-custody-001"));
    if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&disk_bytes) {
        assert!(v.get("access_token").is_none());
        assert!(v.get("refresh_token").is_none());
        assert!(v.get("subject").is_none());
    }

    // 2. Crash-recovery `.renewal` sidecar: primary still holds spent `rt-1` while `.renewal`
    //    holds rotated `rt-2`/`at-2` -> promotes without invoking network refresh.
    let spent = sample_tokens("at-expired", "rt-spent-1", now_ms - 10_000);
    store.store(&spent).unwrap();
    let held = json!({
        "version": 1,
        "spent_refresh_token": "rt-spent-1",
        "doc": {
            "version": 1,
            "account": "maya@outlook.com",
            "subject": "sub-custody-001",
            "access_token": "at-recovered-2",
            "refresh_token": "rt-recovered-2",
            "expires_at_ms": now_ms + 3_600_000,
        }
    });
    custody::store(
        root,
        MICROSOFT_SIGN_IN_RENEWAL_REL,
        held.to_string().as_bytes(),
    )
    .unwrap();

    let mut refresh_called = false;
    let recovered = store
        .locked_refresh("sub-custody-001", false, now_ms, &mut |_| {
            refresh_called = true;
            unreachable!("crash recovery should satisfy refresh from .renewal without network");
        })
        .unwrap();
    assert!(!refresh_called);
    assert_eq!(recovered.access_token, "at-recovered-2");
    assert_eq!(recovered.refresh_token.as_deref(), Some("rt-recovered-2"));
    assert_eq!(
        custody::load(root, MICROSOFT_SIGN_IN_RENEWAL_REL).unwrap(),
        Loaded::Absent
    );

    // 3. Stale/corrupt `.renewal` sidecar is cleaned cleanly when primary is valid.
    custody::store(root, MICROSOFT_SIGN_IN_RENEWAL_REL, b"{corrupt-renewal").unwrap();
    let still_fresh = store
        .locked_refresh("sub-custody-001", false, now_ms, &mut |_| {
            unreachable!("token is still fresh");
        })
        .unwrap();
    assert_eq!(still_fresh.access_token, "at-recovered-2");
    assert_eq!(
        custody::load(root, MICROSOFT_SIGN_IN_RENEWAL_REL).unwrap(),
        Loaded::Absent
    );

    // 4. Transiently locked keyring (`Loaded::Unavailable`) maps to transient
    //    `SignInStoreUnavailable` (`attention_reason == None`) and NEVER deletes `.renewal`.
    custody::store(
        root,
        MICROSOFT_SIGN_IN_RENEWAL_REL,
        held.to_string().as_bytes(),
    )
    .unwrap();
    custody::set_host_source_for_tests(Some(hw_host)); // clears open key cache
    UNAVAILABLE.store(true, Ordering::SeqCst);
    let err = store.load().unwrap_err();
    assert!(matches!(err, EmailError::SignInStoreUnavailable));
    assert_eq!(err.attention_reason(), None);
    assert!(err.is_transient());
    assert_eq!(
        presence(root, AuthMode::MicrosoftGraph),
        Some(Presence::StoreUnavailable)
    );
    assert!(root.join(MICROSOFT_SIGN_IN_RENEWAL_REL).exists());

    // 5. Moved/restored journal (different machine key -> `Loaded::Unopenable`) maps to
    //    `MicrosoftSignInNeeded` (`attention_reason == Some("microsoft_sign_in_needed")`).
    UNAVAILABLE.store(false, Ordering::SeqCst);
    MACHINE.store(2, Ordering::SeqCst);
    custody::set_host_source_for_tests(Some(hw_host)); // clears open key cache
    let err = store.load().unwrap_err();
    assert!(matches!(err, EmailError::MicrosoftSignInNeeded));
    assert_eq!(err.attention_reason(), Some("microsoft_sign_in_needed"));
    assert_eq!(
        presence_error(AuthMode::MicrosoftGraph, Presence::Needed)
            .unwrap()
            .attention_reason(),
        Some("microsoft_sign_in_needed")
    );
}

#[test]
fn desktop_without_a_store_keeps_private_rotated_tokens_across_restart() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let _reset = ResetGuard;
    custody::become_memory_holder();
    custody::set_host_source_for_tests(Some(bare_host));

    assert_eq!(
        custody::memory_tier_policy(MICROSOFT_SIGN_IN_REL),
        MemoryTierPolicy::PlainFile
    );
    assert_eq!(
        custody::memory_tier_policy(MICROSOFT_SIGN_IN_RENEWAL_REL),
        MemoryTierPolicy::PlainFile
    );

    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let store = CustodyMicrosoftTokenStore::new(root);

    // Store an expired token so the first Graph call forces a real token refresh.
    let expired_ms = Timestamp::now().as_millisecond() - 60_000;
    store
        .store(&sample_tokens("at-old", "rt-old", expired_ms))
        .unwrap();
    assert!(config_entries(root).contains(&"microsoft-sign-in.json".to_owned()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(root.join(MICROSOFT_SIGN_IN_REL))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }

    let http = ScriptedHttp::new(vec![
        // Refresh POST returns rotated tokens.
        ScriptedHttp::ok_json(json!({
            "access_token": "at-rotated-ram",
            "refresh_token": "rt-rotated-ram",
            "token_type": "Bearer",
            "expires_in": 3600,
            "scope": "https://graph.microsoft.com/Mail.Read openid"
        })),
        // Folder probes for examine_mailbox / resolve_folders (8 roles).
        ScriptedHttp::ok_json(json!({"id": "f-sent", "displayName": "Sent", "totalItemCount": 0})),
        ScriptedHttp::ok_json(
            json!({"id": "f-drafts", "displayName": "Drafts", "totalItemCount": 0}),
        ),
        ScriptedHttp::ok_json(
            json!({"id": "f-del", "displayName": "Deleted", "totalItemCount": 0}),
        ),
        ScriptedHttp::ok_json(json!({"id": "f-junk", "displayName": "Junk", "totalItemCount": 0})),
        ScriptedHttp::ok_json(
            json!({"id": "f-arch", "displayName": "Archive", "totalItemCount": 0}),
        ),
        ScriptedHttp::ok_json(
            json!({"id": "f-inbox", "displayName": "Inbox", "totalItemCount": 0}),
        ),
        ScriptedHttp::ok_json(
            json!({"id": "f-recdel", "displayName": "Deletions", "totalItemCount": 0}),
        ),
        ScriptedHttp::ok_json(
            json!({"id": "f-recpurge", "displayName": "Purges", "totalItemCount": 0}),
        ),
    ]);

    let mut source = MicrosoftGraphSource::with_dependencies(
        http,
        CustodyMicrosoftTokenStore::new(root),
        root,
        "maya@outlook.com",
        "sub-custody-001",
        MicrosoftClient {
            id: "00000000-0000-4000-8000-000000000001".to_owned(),
        },
        Arc::new(JwksCache::new()),
        Arc::new(NoopSleeper),
    )
    .unwrap();
    let mb = source
        .examine_mailbox(
            MICROSOFT_MAILBOX_NAME,
            solstone_core_email::folders::FolderRole::All,
        )
        .unwrap();
    assert_eq!(mb.name, MICROSOFT_MAILBOX_NAME);

    custody::set_host_source_for_tests(Some(bare_host));
    assert!(!root.join(MICROSOFT_SIGN_IN_RENEWAL_REL).exists());
    let loaded = CustodyMicrosoftTokenStore::new(root)
        .load()
        .unwrap()
        .expect("saved tokens");
    assert_eq!(loaded.access_token, "at-rotated-ram");
    assert_eq!(loaded.refresh_token.as_deref(), Some("rt-rotated-ram"));
}

#[test]
fn only_a_confirmed_lock_with_a_saved_choice_records_a_missed_scheduled_sync() {
    use solstone_core_email::{
        model::{MessageType, RangePreset},
        store, sync,
    };
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let _reset = ResetGuard;
    custody::set_host_source_for_tests(Some(hw_host));
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let creds = store::ImapConnectionConfig::microsoft_graph("maya@outlook.com", "sub-custody-001")
        .unwrap()
        .to_credentials();
    store::write_credentials(root, Some(&creds)).unwrap();
    custody::store(root, MICROSOFT_SIGN_IN_REL, b"fixture").unwrap();
    custody::set_host_source_for_tests(Some(hw_host));
    let zone = solstone_core_journal_config::owner_zone(root);
    let reason = || sync::status_snapshot(root, &zone).unwrap().attention_reason;
    UNAVAILABLE.store(true, Ordering::SeqCst);
    assert_eq!(reason(), None);
    LOCKED.store(true, Ordering::SeqCst);
    assert_eq!(reason().as_deref(), Some("keyring_locked"));
    sync::sync_live_email_with_hooks(root, true, None, None).unwrap();
    assert!(!store::read_state(root).unwrap().missed_for_lock);
    sync::save_choice(
        root,
        RangePreset::All,
        MessageType::ALL.to_vec(),
        Timestamp::now(),
        &zone,
    )
    .unwrap();
    assert!(matches!(
        sync::sync_live_email_with_hooks(root, true, None, None),
        Err(EmailError::SignInStoreUnavailable)
    ));
    let state = store::read_state(root).unwrap();
    assert!(state.missed_for_lock);
    assert!(state.attention_reason.is_none());
    LOCKED.store(false, Ordering::SeqCst);
    UNAVAILABLE.store(false, Ordering::SeqCst);
    assert_eq!(reason(), None);
}
