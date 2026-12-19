// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

use super::*;

static SERIAL: Mutex<()> = Mutex::new(());
/// Which "computer" the fake hardware guard is on.
static MACHINE: AtomicU8 = AtomicU8::new(1);

/// Wraps by XOR with a per-machine pad: a blob made on one machine is refused on another.
struct FakeGuard(Tier);

impl KeyGuard for FakeGuard {
    fn mechanism(&self) -> &'static str {
        "fake"
    }
    fn tier(&self) -> Tier {
        self.0
    }
    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        let m = MACHINE.load(Ordering::SeqCst);
        let mut out = vec![m];
        out.extend(key.iter().map(|b| b ^ m ^ (label.len() as u8)));
        Ok(out)
    }
    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        let m = MACHINE.load(Ordering::SeqCst);
        if m == 3 {
            MACHINE.store(1, Ordering::SeqCst);
            return Err(GuardError::Unavailable("retry".into()));
        }
        if m == 0 {
            return Err(GuardError::Locked);
        }
        if blob.first() != Some(&m) {
            return Err(GuardError::Refused("made on another machine".into()));
        }
        let key: Vec<u8> = blob[1..]
            .iter()
            .map(|b| b ^ m ^ (label.len() as u8))
            .collect();
        guard::key_from_slice(&key)
    }
}

fn hardware_host() -> Vec<Box<dyn KeyGuard>> {
    vec![Box::new(FakeGuard(Tier::Hardware))]
}

fn bare_host() -> Vec<Box<dyn KeyGuard>> {
    Vec::new()
}

fn with_host<T>(source: HostSource, holder: bool, f: impl FnOnce() -> T) -> T {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    MACHINE.store(1, Ordering::SeqCst);
    set_host_source_for_tests(Some(source));
    HOLDER.store(holder, Ordering::SeqCst);
    let out = f();
    HOLDER.store(false, Ordering::SeqCst);
    set_host_source_for_tests(None);
    out
}

const DOC: &[u8] = br#"{"tokens":{"access_token":"at-secret","refresh_token":"rt-secret"}}"#;

fn on_disk(journal: &Path, rel: &str) -> Option<Vec<u8>> {
    fs::read(journal.join(rel)).ok()
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn a_sign_in_is_sealed_at_its_own_path_and_reads_back() {
    with_host(hardware_host, false, || {
        let dir = tempfile::tempdir().unwrap();
        store(dir.path(), "config/plaud-sign-in.json", DOC).unwrap();
        let raw = on_disk(dir.path(), "config/plaud-sign-in.json").unwrap();
        assert!(!contains(&raw, b"rt-secret"), "no token in the file");
        assert!(dir.path().join(KEY_FILE).exists());
        assert_eq!(
            load(dir.path(), "config/plaud-sign-in.json").unwrap(),
            Loaded::Present(DOC.to_vec())
        );
        assert_eq!(status(dir.path()).tier, Tier::Hardware);
    });
}

#[test]
fn a_plain_sign_in_from_before_the_upgrade_keeps_working_and_the_plain_file_goes() {
    with_host(hardware_host, false, || {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("config")).unwrap();
        fs::write(dir.path().join("config/email-sign-in.json"), DOC).unwrap();
        fs::write(dir.path().join("config/email-sign-in.json.renewal"), DOC).unwrap();
        fs::write(
            dir.path().join("config/chatgpt-sign-in.json.unreadable-5"),
            DOC,
        )
        .unwrap();
        let swept = seal_existing(dir.path()).unwrap();
        assert_eq!(swept.len(), 3);
        for name in ["email-sign-in.json", "email-sign-in.json.renewal"] {
            let raw = on_disk(dir.path(), &format!("config/{name}")).unwrap();
            assert!(!contains(&raw, b"rt-secret"), "{name} still plain");
        }
        assert!(
            !dir.path()
                .join("config/chatgpt-sign-in.json.unreadable-5")
                .exists()
        );
        assert_eq!(
            load(dir.path(), "config/email-sign-in.json").unwrap(),
            Loaded::Present(DOC.to_vec())
        );
    });
}

#[test]
fn a_plain_file_read_on_a_key_host_is_sealed_on_first_read() {
    with_host(hardware_host, false, || {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("config")).unwrap();
        fs::write(dir.path().join("config/chatgpt-sign-in.json"), DOC).unwrap();
        assert_eq!(
            load(dir.path(), "config/chatgpt-sign-in.json").unwrap(),
            Loaded::Present(DOC.to_vec())
        );
        let raw = on_disk(dir.path(), "config/chatgpt-sign-in.json").unwrap();
        assert!(!contains(&raw, b"rt-secret"));
    });
}

#[test]
fn a_journal_copied_to_another_computer_cannot_open_its_sign_in_and_a_new_one_replaces_it() {
    with_host(hardware_host, false, || {
        let dir = tempfile::tempdir().unwrap();
        store(dir.path(), "config/email-sign-in.json", DOC).unwrap();
        // The same folder, now on machine 2.
        MACHINE.store(2, Ordering::SeqCst);
        set_host_source_for_tests(Some(hardware_host));
        assert_eq!(
            load(dir.path(), "config/email-sign-in.json").unwrap(),
            Loaded::Unopenable
        );
        assert!(status(dir.path()).saved_key_unopenable);
        // Signing in again makes a key this computer can open.
        store(dir.path(), "config/email-sign-in.json", b"{\"fresh\":1}").unwrap();
        assert_eq!(
            load(dir.path(), "config/email-sign-in.json").unwrap(),
            Loaded::Present(b"{\"fresh\":1}".to_vec())
        );
        assert!(!status(dir.path()).saved_key_unopenable);
    });
}

#[test]
fn a_sealed_file_cannot_be_moved_to_another_sign_in_name() {
    with_host(hardware_host, false, || {
        let dir = tempfile::tempdir().unwrap();
        store(dir.path(), "config/plaud-sign-in.json", DOC).unwrap();
        fs::copy(
            dir.path().join("config/plaud-sign-in.json"),
            dir.path().join("config/email-sign-in.json"),
        )
        .unwrap();
        assert_eq!(
            load(dir.path(), "config/email-sign-in.json").unwrap(),
            Loaded::Unopenable
        );
    });
}

#[test]
fn only_google_mail_stays_in_memory_without_protected_storage() {
    with_host(bare_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        store(dir.path(), "config/email-sign-in.json", DOC).unwrap();
        store(dir.path(), "config/gmail-sign-in.json", DOC).unwrap();
        store(dir.path(), "config/microsoft-sign-in.json", DOC).unwrap();
        assert_eq!(
            on_disk(dir.path(), "config/email-sign-in.json").unwrap(),
            DOC
        );
        assert!(!dir.path().join("config/gmail-sign-in.json").exists());
        assert_eq!(
            on_disk(dir.path(), "config/microsoft-sign-in.json").unwrap(),
            DOC
        );
        assert!(!dir.path().join(KEY_FILE).exists());
        assert_eq!(
            load(dir.path(), "config/email-sign-in.json").unwrap(),
            Loaded::Present(DOC.to_vec())
        );
        assert_eq!(
            load(dir.path(), "config/microsoft-sign-in.json").unwrap(),
            Loaded::Present(DOC.to_vec())
        );
        assert_eq!(status(dir.path()).tier, Tier::MemoryOnly);
    });
}

#[test]
fn on_a_memory_only_host_plaud_and_chatgpt_keep_their_files() {
    with_host(bare_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        store(dir.path(), "config/plaud-sign-in.json", DOC).unwrap();
        assert_eq!(
            on_disk(dir.path(), "config/plaud-sign-in.json").unwrap(),
            DOC
        );
        fs::write(dir.path().join("config/chatgpt-sign-in.json"), DOC).unwrap();
        let swept = seal_existing(dir.path()).unwrap();
        assert!(swept.iter().all(|e| e.outcome.starts_with("plain")));
        assert_eq!(
            on_disk(dir.path(), "config/chatgpt-sign-in.json").unwrap(),
            DOC
        );
    });
}

#[test]
fn on_a_memory_only_host_the_running_journal_adopts_a_plain_mail_sign_in() {
    with_host(bare_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("config")).unwrap();
        fs::write(dir.path().join("config/gmail-sign-in.json"), DOC).unwrap();
        let swept = seal_existing(dir.path()).unwrap();
        assert_eq!(swept[0].outcome, "moved to memory");
        assert!(!dir.path().join("config/gmail-sign-in.json").exists());
        assert_eq!(
            load(dir.path(), "config/gmail-sign-in.json").unwrap(),
            Loaded::Present(DOC.to_vec())
        );
    });
}

#[test]
fn a_process_that_does_not_hold_sign_ins_never_sees_or_writes_memory_mail() {
    with_host(bare_host, false, || {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("config")).unwrap();
        fs::write(dir.path().join("config/gmail-sign-in.json"), DOC).unwrap();
        assert_eq!(
            load(dir.path(), "config/gmail-sign-in.json").unwrap(),
            Loaded::Absent
        );
        assert!(store(dir.path(), "config/gmail-sign-in.json", DOC).is_err());
        // The plain file waits for the running journal to adopt it.
        assert!(dir.path().join("config/gmail-sign-in.json").exists());
    });
}

#[test]
fn the_memory_tier_policy_covers_mail_only() {
    assert_eq!(
        memory_tier_policy("config/email-sign-in.json"),
        MemoryTierPolicy::PlainFile
    );
    assert_eq!(
        memory_tier_policy("config/email-sign-in.json.renewal"),
        MemoryTierPolicy::PlainFile
    );
    assert_eq!(
        memory_tier_policy("config/gmail-sign-in.json"),
        MemoryTierPolicy::Memory
    );
    assert_eq!(
        memory_tier_policy("config/microsoft-sign-in.json"),
        MemoryTierPolicy::PlainFile
    );
    assert_eq!(
        memory_tier_policy("config/microsoft-sign-in.json.renewal"),
        MemoryTierPolicy::PlainFile
    );
    assert_eq!(
        memory_tier_policy("config/plaud-sign-in.json"),
        MemoryTierPolicy::PlainFile
    );
    assert_eq!(
        memory_tier_policy("config/chatgpt-sign-in.json"),
        MemoryTierPolicy::PlainFile
    );
}

#[test]
fn a_journal_moved_to_a_host_with_no_key_store_falls_to_memory_for_mail() {
    with_host(hardware_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        store(dir.path(), "config/gmail-sign-in.json", DOC).unwrap();
        // Same folder, now on a host with no key store at all.
        set_host_source_for_tests(Some(bare_host));
        assert_eq!(
            load(dir.path(), "config/gmail-sign-in.json").unwrap(),
            Loaded::Unopenable
        );
        store(dir.path(), "config/gmail-sign-in.json", b"{\"fresh\":1}").unwrap();
        assert!(dir.path().join(KEY_FILE).exists());
        assert!(!dir.path().join("config/gmail-sign-in.json").exists());
        assert_eq!(
            load(dir.path(), "config/gmail-sign-in.json").unwrap(),
            Loaded::Present(b"{\"fresh\":1}".to_vec())
        );
        assert_eq!(status(dir.path()).tier, Tier::MemoryOnly);
    });
}
#[test]
fn a_key_removed_after_this_process_opened_it_reads_as_unopenable() {
    with_host(hardware_host, false, || {
        let dir = tempfile::tempdir().unwrap();
        store(dir.path(), "config/email-sign-in.json", DOC).unwrap();
        // This process holds the opened key; the key file then goes away.
        fs::remove_file(dir.path().join(KEY_FILE)).unwrap();
        assert_eq!(
            load(dir.path(), "config/email-sign-in.json").unwrap(),
            Loaded::Unopenable
        );
        assert!(!status(dir.path()).saved_key_unopenable);
    });
}

#[test]
fn promotion_verifies_a_fresh_unwrap_and_never_revives_a_forgotten_sign_in() {
    with_host(bare_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rel = "config/gmail-sign-in.json";
        store(root, rel, DOC).unwrap();
        *HOST_SOURCE.lock().unwrap() = Some(hardware_host);
        *HOST.get().unwrap().lock().unwrap() = None;
        MACHINE.store(0, Ordering::SeqCst);
        assert!(promote(root, rel).is_err());
        assert!(in_memory(root, rel));
        assert_eq!(load(root, rel).unwrap(), Loaded::Present(DOC.to_vec()));
        remove(root, rel).unwrap();
        promote(root, rel).unwrap();
        assert!(!root.join(rel).exists());
    });
}

#[test]
fn a_live_sign_in_survives_unlock_and_restart_and_stays_sealed_on_relock() {
    with_host(bare_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rel = "config/gmail-sign-in.json";
        store(root, rel, DOC).unwrap();
        let open = "config/email-sign-in.json";
        store(root, open, DOC).unwrap();
        *HOST_SOURCE.lock().unwrap() = Some(hardware_host);
        *HOST.get().unwrap().lock().unwrap() = None;
        promote(root, rel).unwrap();
        assert!(!in_memory(root, rel));
        store(root, open, b"newer").unwrap();
        seal_plain_in_place(root, open, DOC).unwrap();
        assert_eq!(
            load(root, open).unwrap(),
            Loaded::Present(b"newer".to_vec())
        );
        set_host_source_for_tests(Some(hardware_host));
        MACHINE.store(0, Ordering::SeqCst);
        assert!(needs_unlock(root, rel));
        assert!(status(root).keyring_locked);
        assert_eq!(load(root, rel).unwrap(), Loaded::Unavailable);
        assert!(store(root, open, b"plain").is_err());
        assert!(!is_plain(root, open));
        MACHINE.store(1, Ordering::SeqCst);
        assert_eq!(load(root, rel).unwrap(), Loaded::Present(DOC.to_vec()));
        assert!(!needs_unlock(root, rel));
    });
}

#[test]
fn a_temporary_failure_never_removes_the_shared_key_or_claims_a_plain_file_was_sealed() {
    with_host(hardware_host, true, || {
        let root = tempfile::tempdir().unwrap();
        let j = root.path();
        let rel = "config/microsoft-sign-in.json";
        store(j, rel, DOC).unwrap();
        let key = on_disk(j, KEY_FILE);
        set_host_source_for_tests(Some(hardware_host));
        MACHINE.store(3, Ordering::SeqCst);
        assert!(store(j, rel, b"change").is_err());
        assert_eq!(on_disk(j, KEY_FILE), key);
        assert_eq!(load(j, rel).unwrap(), Loaded::Present(DOC.to_vec()));
        set_host_source_for_tests(Some(hardware_host));
        MACHINE.store(0, Ordering::SeqCst);
        fs::write(j.join("config/email-sign-in.json"), DOC).unwrap();
        let entries = seal_existing(j).unwrap();
        assert!(
            entries
                .iter()
                .any(|e| e.file == "config/email-sign-in.json" && e.outcome.contains("deferred"))
        );
    });
}

#[test]
fn failed_account_replacement_never_publishes_the_rejected_account() {
    with_host(bare_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rel = "config/gmail-sign-in.json";
        store(root, rel, b"first").unwrap();
        *HOST_SOURCE.lock().unwrap() = Some(hardware_host);
        *HOST.get().unwrap().lock().unwrap() = None;
        MACHINE.store(0, Ordering::SeqCst);
        assert!(store(root, rel, b"second").is_err());
        assert_eq!(load(root, rel).unwrap(), Loaded::Present(b"first".to_vec()));
        assert!(!root.join(rel).exists());
        set_host_source_for_tests(Some(hardware_host));
        MACHINE.store(1, Ordering::SeqCst);
        assert_eq!(load(root, rel).unwrap(), Loaded::Absent);
    });
}

#[test]
fn a_locked_key_cannot_help_an_orphaned_malformed_or_foreign_file() {
    with_host(hardware_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rel = "config/microsoft-sign-in.json";
        let renewal = format!("{rel}.renewal");
        store(root, &renewal, DOC).unwrap();
        let sealed = fs::read(root.join(&renewal)).unwrap();
        set_host_source_for_tests(Some(hardware_host));
        MACHINE.store(0, Ordering::SeqCst);
        assert!(!needs_unlock(root, rel));
        fs::write(root.join(rel), DOC).unwrap();
        assert!(needs_unlock(root, rel));
        fs::write(root.join(rel), br#"{"solstone_sealed":1}"#).unwrap();
        assert!(!needs_unlock(root, rel));
        let mut foreign: serde_json::Value = serde_json::from_slice(&sealed).unwrap();
        foreign["key_id"] = "different".into();
        fs::write(root.join(rel), foreign.to_string()).unwrap();
        assert!(!needs_unlock(root, rel));
    });
}

#[test]
fn a_refresh_can_handoff_changed_bytes_and_reopen_them_after_restart() {
    with_host(bare_host, true, || {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let rel = "config/gmail-sign-in.json";
        store(root, rel, b"old").unwrap();
        *HOST_SOURCE.lock().unwrap() = Some(hardware_host);
        *HOST.get().unwrap().lock().unwrap() = None;
        store(root, rel, b"refreshed").unwrap();
        assert!(!in_memory(root, rel));
        set_host_source_for_tests(Some(hardware_host));
        assert_eq!(
            load(root, rel).unwrap(),
            Loaded::Present(b"refreshed".to_vec())
        );
    });
}
