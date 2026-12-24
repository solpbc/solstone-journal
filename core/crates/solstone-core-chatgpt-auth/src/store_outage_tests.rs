// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A key store that is down is not a damaged sign-in: nothing is spent, moved or replaced, and
//! the same sign-in works once the store is back.

use std::cell::{Cell, RefCell};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::json;

use crate::attempt::{
    SignInAttempt, account_identity, attempt_status, begin_brokered_sign_in, finish_sign_in_noting,
    get_status, registration, set_active_attempt, sign_out,
};
use crate::callback::CallbackCopy;
use crate::credential::{ChatGptCredential, ClosedOutcome, CredentialError};
use crate::refresh::ChatGptAuthManager;
use crate::seam_tests::{
    FakeOpenAi, TEST_CLIENT, TEST_REDIRECT_URI, TEST_SUBJECT, begin_attempt_elsewhere, file_bytes,
    finish_pasted, hold_attempt_registry, journal_dir, pasted_callback, read_doc, write_signed_in,
};
use crate::store::{
    CREDENTIAL_FILE, LoadResult, credential_path, load_credential_file, with_test_now_secs,
};
use crate::test_support::{
    before_next_refresh_lock, bring_test_key_store_back, fail_next_change_after,
    take_test_key_store_down,
};

const EXPIRED: u64 = 100;
const FUTURE: u64 = 4_000_000_000;

fn auth(journal: &Path, fake: &Arc<FakeOpenAi>) -> ChatGptAuthManager {
    ChatGptAuthManager::new(journal.to_path_buf(), fake.clone())
}

fn moved_aside(journal: &Path) -> Vec<PathBuf> {
    fs::read_dir(journal.join("config"))
        .expect("config dir")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.to_string_lossy().contains(".unreadable-"))
        .collect()
}

/// Replace a sealed sign-in with the plain file an older journal would have left.
fn as_plain_file(journal: &Path) {
    let plain = serde_json::to_vec(&read_doc(journal)).expect("document serializes");
    fs::write(credential_path(journal), plain).expect("plain file writes");
}

fn lock_keyring(journal: &Path) {
    fs::write(journal.join(".test-locked-keyring"), b"").expect("keyring locks");
}

fn unlock_keyring(journal: &Path) {
    fs::remove_file(journal.join(".test-locked-keyring")).expect("keyring unlocks");
}

#[test]
fn every_use_reports_a_store_that_is_down_and_the_sign_in_survives_it() {
    type Switch = fn(&Path);
    let outages: [(Switch, Switch); 2] = [
        (take_test_key_store_down, bring_test_key_store_back),
        (lock_keyring, unlock_keyring),
    ];
    for (down, back) in outages {
        let dir = journal_dir();
        let journal = dir.path();
        write_signed_in(journal, "tok-a", "rt-a", EXPIRED);
        let before = file_bytes(journal);
        assert!(!String::from_utf8_lossy(&before).contains("rt-a"), "sealed");
        let fake = FakeOpenAi::new(journal);
        let auth = auth(journal, &fake);
        down(journal);

        let down_error = CredentialError::StoreUnavailable;
        assert_eq!(load_credential_file(journal), LoadResult::Unavailable);
        assert_eq!(get_status(journal).err(), Some(down_error.clone()));
        assert_eq!(registration(journal).err(), Some(down_error.clone()));
        assert_eq!(account_identity(journal).err(), Some(down_error.clone()));
        assert_eq!(auth.access_token().err(), Some(down_error.clone()));
        assert_eq!(
            auth.access_token_after_rejection("tok-a").err(),
            Some(down_error.clone())
        );
        assert_eq!(
            auth.mark_token_rejected("tok-a").err(),
            Some(down_error.clone())
        );
        assert_eq!(
            begin_brokered_sign_in(journal, TEST_REDIRECT_URI).err(),
            Some(down_error.clone())
        );
        for forget in [false, true] {
            assert_eq!(
                sign_out(journal, fake.as_ref(), forget).err(),
                Some(down_error.clone()),
                "forget: {forget}"
            );
        }
        assert!(fake.urls().is_empty(), "nothing was spent or revoked");
        assert!(moved_aside(journal).is_empty());
        assert_eq!(file_bytes(journal), before);

        back(journal);
        assert!(get_status(journal).expect("status").signed_in);
        assert_eq!(auth.access_token().as_deref(), Ok("tok-refreshed-1"));
        assert_eq!(fake.refreshes()[0]["refresh_token"], "rt-a");
        assert_eq!(
            sign_out(journal, fake.as_ref(), true).map(|done| done.revoked),
            Ok(true)
        );
        assert!(read_doc(journal).registration.is_none());
    }
}

#[test]
fn a_store_that_goes_down_before_the_lock_spends_no_refresh_token() {
    let dir = journal_dir();
    let journal = dir.path();
    write_signed_in(journal, "tok-a", "rt-a", EXPIRED);
    let before = file_bytes(journal);
    let fake = FakeOpenAi::new(journal);
    {
        let journal = journal.to_path_buf();
        before_next_refresh_lock(move || take_test_key_store_down(&journal));
    }

    assert_eq!(
        auth(journal, &fake).access_token(),
        Err(CredentialError::StoreUnavailable)
    );
    assert!(fake.urls().is_empty());
    bring_test_key_store_back(journal);
    assert_eq!(file_bytes(journal), before);
}

#[test]
fn a_plain_sign_in_is_read_but_never_spent_or_moved_while_the_store_is_down() {
    let dir = journal_dir();
    let journal = dir.path();
    write_signed_in(journal, "tok-a", "rt-a", FUTURE);
    as_plain_file(journal);
    let fake = FakeOpenAi::new(journal);
    let auth = auth(journal, &fake);
    take_test_key_store_down(journal);

    assert_eq!(auth.access_token().as_deref(), Ok("tok-a"));
    assert!(get_status(journal).expect("status").signed_in);
    assert_eq!(
        auth.access_token_after_rejection("tok-a"),
        Err(CredentialError::StoreUnavailable)
    );
    assert_eq!(
        begin_brokered_sign_in(journal, TEST_REDIRECT_URI).err(),
        Some(CredentialError::StoreUnavailable)
    );
    let before = file_bytes(journal);
    for forget in [false, true] {
        assert_eq!(
            sign_out(journal, fake.as_ref(), forget).err(),
            Some(CredentialError::StoreUnavailable),
            "forget: {forget}"
        );
    }
    assert_eq!(file_bytes(journal), before);
    assert!(moved_aside(journal).is_empty());
    assert!(fake.urls().is_empty());

    // Damaged as well: the only copy still stays where it is, and isn't moved for a moment
    // either, since a crash then would lose its place.
    fs::write(credential_path(journal), b"not a sign-in").expect("damage");
    fail_next_change_after(|| panic!("the file was moved to make way for a new one"));
    assert_eq!(
        sign_out(journal, fake.as_ref(), true).err(),
        Some(CredentialError::StoreUnavailable)
    );
    assert_eq!(file_bytes(journal), b"not a sign-in");
    assert!(moved_aside(journal).is_empty());
}

#[test]
fn with_no_sign_in_only_a_new_one_needs_the_store() {
    let dir = journal_dir();
    let journal = dir.path();
    let fake = FakeOpenAi::new(journal);
    let auth = auth(journal, &fake);
    take_test_key_store_down(journal);

    assert!(!get_status(journal).expect("status").signed_in);
    assert_eq!(auth.access_token(), Err(CredentialError::SignInRequired));
    assert_eq!(auth.mark_token_rejected("tok-a"), Ok(()));
    for forget in [false, true] {
        assert_eq!(
            sign_out(journal, fake.as_ref(), forget).map(|done| done.revoked),
            Ok(true)
        );
    }
    assert_eq!(
        begin_brokered_sign_in(journal, TEST_REDIRECT_URI).err(),
        Some(CredentialError::StoreUnavailable)
    );
    assert_eq!(load_credential_file(journal), LoadResult::Absent);
    assert!(fake.urls().is_empty());
}

#[test]
fn absent_damaged_and_unreadable_files_stay_apart() {
    let dir = journal_dir();
    let journal = dir.path();
    let fake = FakeOpenAi::new(journal);
    let auth = auth(journal, &fake);

    assert_eq!(load_credential_file(journal), LoadResult::Absent);
    assert!(!get_status(journal).expect("status").signed_in);
    assert_eq!(auth.access_token(), Err(CredentialError::SignInRequired));
    assert_eq!(auth.mark_token_rejected("tok-a"), Ok(()));
    assert_eq!(
        sign_out(journal, fake.as_ref(), true).map(|done| done.revoked),
        Ok(true)
    );

    fs::write(credential_path(journal), b"not a sign-in").expect("damage");
    let damaged = CredentialError::Storage(credential_path(journal));
    assert_eq!(load_credential_file(journal), LoadResult::Unreadable);
    assert_eq!(get_status(journal).err(), Some(damaged.clone()));
    assert_eq!(auth.access_token(), Err(damaged.clone()));
    assert_eq!(
        begin_brokered_sign_in(journal, TEST_REDIRECT_URI).err(),
        Some(damaged.clone())
    );
    assert_eq!(sign_out(journal, fake.as_ref(), false).err(), Some(damaged));

    // A file that can't be read at all: a folder stands in for one.
    fs::remove_file(credential_path(journal)).expect("damage goes");
    fs::create_dir(credential_path(journal)).expect("folder");
    let failed = get_status(journal).expect_err("read fails");
    assert!(
        matches!(&failed, CredentialError::Io(detail) if detail.starts_with(CREDENTIAL_FILE)),
        "{failed:?}"
    );
    assert!(!failed.to_string().contains(&*journal.to_string_lossy()));
    assert_eq!(auth.access_token(), Err(failed));

    assert_eq!(
        sign_out(journal, fake.as_ref(), true).map(|done| done.revoked),
        Ok(false)
    );
    assert_eq!(moved_aside(journal).len(), 1);
    assert!(!get_status(journal).expect("status").signed_in);
}

/// A sign-in that opens and makes no sense, and its bytes once the first read has sealed it.
fn write_damaged(journal: &Path) -> Vec<u8> {
    fs::write(credential_path(journal), b"not a sign-in").expect("damage");
    assert_eq!(load_credential_file(journal), LoadResult::Unreadable);
    file_bytes(journal)
}

#[test]
fn a_forget_that_cannot_save_puts_the_original_back() {
    let dir = journal_dir();
    let journal = dir.path();
    let fake = FakeOpenAi::new(journal);
    let damaged = write_damaged(journal);
    fail_next_change_after(|| {});

    assert!(matches!(
        sign_out(journal, fake.as_ref(), true),
        Err(CredentialError::Io(_))
    ));
    assert_eq!(file_bytes(journal), damaged);
    assert!(moved_aside(journal).is_empty());

    assert!(sign_out(journal, fake.as_ref(), true).is_ok());
    assert_eq!(moved_aside(journal).len(), 1);
}

#[test]
fn a_forget_that_cannot_move_the_original_leaves_it_there() {
    let dir = journal_dir();
    let journal = dir.path();
    let fake = FakeOpenAi::new(journal);
    let damaged = write_damaged(journal);
    // A file can't be moved onto a folder. The name it goes to ends in the second it is moved.
    fs::create_dir(journal.join(format!("{CREDENTIAL_FILE}.unreadable-1000"))).expect("name taken");

    assert!(matches!(
        with_test_now_secs(1000, || sign_out(journal, fake.as_ref(), true)),
        Err(CredentialError::Io(_))
    ));
    assert_eq!(file_bytes(journal), damaged);
}

#[test]
fn putting_the_original_back_never_replaces_a_newer_sign_in() {
    let dir = journal_dir();
    let journal = dir.path();
    let fake = FakeOpenAi::new(journal);
    let damaged = write_damaged(journal);
    {
        let journal = journal.to_path_buf();
        fail_next_change_after(move || write_signed_in(&journal, "tok-new", "rt-new", FUTURE));
    }

    assert!(matches!(
        sign_out(journal, fake.as_ref(), true),
        Err(CredentialError::Io(_))
    ));
    assert_eq!(
        read_doc(journal)
            .tokens
            .expect("newer sign-in")
            .access_token,
        "tok-new"
    );
    let kept = moved_aside(journal);
    assert_eq!(kept.len(), 1);
    assert_eq!(fs::read(&kept[0]).expect("original"), damaged);
}

fn finish(journal: &Path, fake: &FakeOpenAi, attempt: &SignInAttempt) -> Result<(), ClosedOutcome> {
    finish_pasted(
        journal,
        fake,
        attempt,
        "ac_1",
        Some(TEST_CLIENT),
        TEST_SUBJECT,
    )
    .map(|_| ())
}

#[test]
fn a_store_that_goes_down_between_begin_and_finish_spends_no_code() {
    let _registry = hold_attempt_registry();
    for plain in [false, true] {
        let dir = journal_dir();
        let journal = dir.path();
        write_signed_in(journal, "tok-a", "rt-a", FUTURE);
        let fake = FakeOpenAi::new(journal);
        let attempt = begin_attempt_elsewhere(journal);
        set_active_attempt(attempt.clone());
        if plain {
            as_plain_file(journal);
        }
        take_test_key_store_down(journal);
        let before = file_bytes(journal);

        assert_eq!(
            finish(journal, &fake, &attempt),
            Err(ClosedOutcome::StoreUnavailable)
        );
        assert_eq!(
            attempt_status(&attempt.attempt_id).reason,
            Some(ClosedOutcome::StoreUnavailable)
        );
        assert!(fake.urls().is_empty());
        assert_eq!(file_bytes(journal), before);

        bring_test_key_store_back(journal);
        let again = begin_attempt_elsewhere(journal);
        assert_eq!(finish(journal, &fake, &again), Ok(()));
    }
}

#[test]
fn a_store_that_goes_down_during_the_exchange_gives_the_new_grant_back() {
    let dir = journal_dir();
    let journal = dir.path().to_path_buf();
    write_signed_in(&journal, "tok-a", "rt-a", FUTURE);
    let before = file_bytes(&journal);
    let fake = FakeOpenAi::new(&journal);
    let attempt = begin_attempt_elsewhere(&journal);
    {
        let journal = journal.clone();
        fake.during_next_exchange(move || take_test_key_store_down(&journal));
    }

    assert_eq!(
        finish(&journal, &fake, &attempt),
        Err(ClosedOutcome::StoreUnavailable)
    );
    let revokes = fake.revokes();
    assert_eq!(revokes.len(), 1);
    assert_eq!(revokes[0].token, format!("rt-{TEST_CLIENT}-ac_1"));
    assert!(revokes[0].lock_was_free);
    bring_test_key_store_back(&journal);
    assert_eq!(
        file_bytes(&journal),
        before,
        "the older sign-in is untouched"
    );
}

#[test]
fn a_finish_tells_damage_a_failed_read_and_a_removed_sign_in_apart() {
    type Interference = fn(&Path);
    fn damage(journal: &Path) {
        fs::write(credential_path(journal), b"not a sign-in").expect("damage");
    }
    fn remove(journal: &Path) {
        fs::remove_file(credential_path(journal)).expect("removed");
    }
    fn block(journal: &Path) {
        remove(journal);
        fs::create_dir(credential_path(journal)).expect("folder");
    }
    let cases: [(Interference, ClosedOutcome); 3] = [
        (damage, ClosedOutcome::Storage),
        (block, ClosedOutcome::ReadFailed),
        (remove, ClosedOutcome::Superseded),
    ];
    for (interfere, outcome) in cases {
        for during_exchange in [false, true] {
            let dir = journal_dir();
            let journal = dir.path().to_path_buf();
            write_signed_in(&journal, "tok-a", "rt-a", FUTURE);
            let fake = FakeOpenAi::new(&journal);
            let attempt = begin_attempt_elsewhere(&journal);
            if during_exchange {
                let journal = journal.clone();
                fake.during_next_exchange(move || interfere(&journal));
            } else {
                interfere(&journal);
            }

            assert_eq!(finish(&journal, &fake, &attempt), Err(outcome));
            let spent = usize::from(during_exchange);
            assert_eq!(fake.exchanges().len(), spent);
            assert_eq!(fake.revokes().len(), spent);
        }
    }
}

#[test]
fn a_save_that_fails_during_a_finish_is_storage_not_another_sign_in() {
    let dir = journal_dir();
    let journal = dir.path();
    write_signed_in(journal, "tok-a", "rt-a", FUTURE);
    let fake = FakeOpenAi::new(journal);
    let attempt = begin_attempt_elsewhere(journal);
    fail_next_change_after(|| {});

    assert_eq!(
        finish(journal, &fake, &attempt),
        Err(ClosedOutcome::Storage)
    );
    assert_eq!(fake.revokes().len(), 1);
    assert_eq!(
        read_doc(journal)
            .tokens
            .expect("older sign-in")
            .access_token,
        "tok-a"
    );
}

#[test]
fn a_finish_is_noted_once_before_it_reads_as_finished() {
    let _registry = hold_attempt_registry();
    for (logged, denied, saved_unlogged) in [
        (true, false, false),
        (false, false, true),
        // Nothing was saved, so a missing log line changes nothing.
        (false, true, false),
    ] {
        let dir = journal_dir();
        let journal = dir.path();
        write_signed_in(journal, "tok-a", "rt-a", FUTURE);
        let fake = FakeOpenAi::new(journal);
        let attempt = begin_attempt_elsewhere(journal);
        set_active_attempt(attempt.clone());
        fake.accept_code("ac_1", &attempt.nonce, TEST_SUBJECT);
        let callback = if denied {
            format!(
                "http://127.0.0.1:1455/auth/callback?error=access_denied&state={}",
                attempt.state
            )
        } else {
            pasted_callback(&attempt, "ac_1", Some(TEST_CLIENT))
        };
        let expected = if denied {
            ClosedOutcome::Denied
        } else {
            ClosedOutcome::SignedIn
        };

        let notes = Cell::new(0);
        let seen = RefCell::new(Vec::new());
        let result = finish_sign_in_noting(
            journal,
            fake.as_ref(),
            &attempt,
            Some(&callback),
            Duration::ZERO,
            &CallbackCopy::default(),
            &|outcome| {
                notes.set(notes.get() + 1);
                seen.borrow_mut()
                    .push((outcome, attempt_status(&attempt.attempt_id).reason));
                logged
            },
        );

        assert_eq!(notes.get(), 1);
        assert_eq!(seen.into_inner(), [(expected, None)]);
        assert_eq!(
            result.map(|done| done.saved_unlogged).unwrap_or(false),
            saved_unlogged
        );
        let status = attempt_status(&attempt.attempt_id);
        assert_eq!(status.reason, Some(expected));
        assert_eq!(status.saved_unlogged, saved_unlogged);
        assert_eq!(
            serde_json::to_value(status).expect("status serializes")["saved_unlogged"],
            if saved_unlogged {
                json!(true)
            } else {
                json!(null)
            },
            "the field appears only when it says something"
        );
    }
}

#[test]
fn a_changed_sign_in_that_cannot_be_saved_names_the_store_only_when_it_is_down() {
    let dir = journal_dir();
    let journal = dir.path();
    write_signed_in(journal, "tok-a", "rt-a", FUTURE);
    let fake = FakeOpenAi::new(journal);
    let auth = auth(journal, &fake);

    fail_next_change_after(|| {});
    assert!(matches!(
        auth.mark_token_rejected("tok-a"),
        Err(CredentialError::Io(_))
    ));

    as_plain_file(journal);
    take_test_key_store_down(journal);
    assert_eq!(
        auth.mark_token_rejected("tok-a"),
        Err(CredentialError::StoreUnavailable)
    );
}
