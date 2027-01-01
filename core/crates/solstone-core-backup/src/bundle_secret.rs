// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the recovery key has to do with sealed bundles. Their keys are in lists
//! that a secret opens, and that's worked out from the recovery key, one way.
//! When the recovery key is replaced, the secret of the one before is written
//! down with the new key, in the same write. A drive that was away then still
//! has its lists under the old one.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::BackupError;
use crate::state::get_backup_config;

pub(crate) const FIELD: &str = "earlier_bundle_secrets";
/// The line that says what the secret is for. The word `trial` keeps anything
/// sealed now from opening under the final recipe.
const PURPOSE: &str = "solstone archive trial 1";

/// Takes a recovery key as the journal keeps it: 64 characters, nothing between
/// them. The steps can be done by hand.
pub fn bundle_secret(recovery_key: &str) -> String {
    let mut said = Sha256::new();
    for part in [PURPOSE, "\n", recovery_key, "\n"] {
        said.update(part);
    }
    said.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The secret of a recovery key that was replaced.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarlierSecret {
    /// When that was, in seconds since 1970.
    pub until: i64,
    pub secret: String,
}

fn earlier(backup: &Map<String, Value>) -> Result<Vec<EarlierSecret>, BackupError> {
    match backup.get(FIELD) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(kept) => serde_json::from_value(kept.clone()).map_err(|_| BackupError::StoredKeys),
    }
}

/// Everything that opened bundles before the recovery key there is now.
pub fn earlier_bundle_secrets(journal: &Path) -> Result<Vec<EarlierSecret>, BackupError> {
    earlier(&get_backup_config(journal)?)
}

/// Writes down what these had, whatever is there already. What's there and
/// can't be read is never written over.
pub(crate) fn remember(
    backup: &mut Map<String, Value>,
    secrets: impl IntoIterator<Item = EarlierSecret>,
) -> Result<(), BackupError> {
    let mut all = earlier(backup)?;
    let before = all.len();
    for secret in secrets {
        if all.iter().all(|one| one.secret != secret.secret) {
            all.push(secret);
        }
    }
    if all.len() > before {
        let all = serde_json::to_value(all).expect("this is plain JSON");
        backup.insert(FIELD.to_owned(), all);
    }
    Ok(())
}

/// The same for what another copy of these settings had.
pub fn keep_earlier_bundle_secrets(
    backup: &mut Map<String, Value>,
    from: &Map<String, Value>,
) -> Result<(), BackupError> {
    remember(backup, earlier(from)?)
}

/// Puts a new recovery key in the place of the one there is. Its owner hasn't
/// said yet that they have it. `opens_bundles` is for a journal that has
/// bundles and doesn't say so in its settings.
pub fn replace_recovery_key(
    backup: &mut Map<String, Value>,
    new: &str,
    now: i64,
    opens_bundles: bool,
) -> Result<(), BackupError> {
    let old = backup.get("recovery_key").and_then(Value::as_str);
    if let Some(old) = old.filter(|old| *old != new)
        && (opens_bundles || backup.contains_key("bundles_recovery_bound"))
    {
        let secret = bundle_secret(old);
        remember(backup, [EarlierSecret { until: now, secret }])?;
    }
    backup.insert("recovery_key".to_owned(), new.into());
    backup.insert("confirmed_recovery_key".to_owned(), false.into());
    Ok(())
}

/// The same for settings that an older copy of the journal had, when it's put
/// back. `newest` is what they were the last time, with the key that there is
/// now. Its owner has just typed that one.
pub fn take_over_recovery_key(
    backup: &mut Map<String, Value>,
    newest: &Map<String, Value>,
    now: i64,
) -> Result<(), BackupError> {
    keep_earlier_bundle_secrets(backup, newest)?;
    let was_confirmed = backup.get("confirmed_recovery_key").cloned();
    let opens_bundles = newest.contains_key("bundles_recovery_bound");
    let key = newest.get("recovery_key").and_then(Value::as_str);
    let key = key.ok_or(BackupError::StoredKeys)?;
    replace_recovery_key(backup, key, now, opens_bundles)?;
    if let Some(was_confirmed) = was_confirmed {
        backup.insert("confirmed_recovery_key".to_owned(), was_confirmed);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const KEY: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZZYXWVTSRQPNMKJHGFEDCBA9876543210";

    fn settings(settings: Value) -> Map<String, Value> {
        settings.as_object().unwrap().clone()
    }

    fn secrets(backup: &Map<String, Value>) -> Vec<(i64, String)> {
        let all = earlier(backup).unwrap().into_iter();
        all.map(|one| (one.until, one.secret)).collect()
    }

    #[test]
    fn a_key_that_bundles_need_leaves_its_secret_behind() {
        let mut backup = settings(json!({
            "recovery_key": KEY, "confirmed_recovery_key": true, "bundles_recovery_bound": true,
            "mode": "byo",
        }));
        replace_recovery_key(&mut backup, "second", 1, false).unwrap();
        assert_eq!(backup["recovery_key"], "second");
        assert_eq!(backup["confirmed_recovery_key"], false);
        assert_eq!(backup["mode"], "byo");
        let first = (1, bundle_secret(KEY));
        assert_eq!(secrets(&backup), std::slice::from_ref(&first));

        // The same one again, as after a change that was cut off.
        replace_recovery_key(&mut backup, "second", 2, false).unwrap();
        assert_eq!(secrets(&backup), std::slice::from_ref(&first));

        replace_recovery_key(&mut backup, "third", 2, false).unwrap();
        let second = (2, bundle_secret("second"));
        assert_eq!(secrets(&backup), [first, second]);
        assert!(!serde_json::to_string(&backup).unwrap().contains(KEY));
    }

    #[test]
    fn a_key_that_no_bundle_needs_leaves_nothing() {
        for (opens_bundles, all) in [(false, 0), (true, 1)] {
            let mut backup = settings(json!({"recovery_key": KEY}));
            replace_recovery_key(&mut backup, "second", 1, opens_bundles).unwrap();
            assert_eq!(secrets(&backup).len(), all);
            assert_eq!(backup.contains_key(FIELD), opens_bundles);
        }
    }

    #[test]
    fn an_older_copy_of_the_journal_gets_what_opened_its_bundles() {
        let (bound, second) = (json!(true), bundle_secret("second"));
        let mut newest = settings(json!({
            "recovery_key": KEY, "confirmed_recovery_key": true, "bundles_recovery_bound": bound,
        }));
        replace_recovery_key(&mut newest, "second", 1, false).unwrap();
        replace_recovery_key(&mut newest, "third", 2, false).unwrap();

        let mut old = settings(json!({
            "recovery_key": KEY, "confirmed_recovery_key": true, "bundles_recovery_bound": bound,
        }));
        take_over_recovery_key(&mut old, &newest, 3).unwrap();
        assert_eq!(old["recovery_key"], "third");
        assert_eq!(old["confirmed_recovery_key"], true);
        let all = [(1, bundle_secret(KEY)), (2, second)];
        assert_eq!(secrets(&old), all);

        // Nothing of it for a journal without bundles.
        let mut old = settings(json!({"recovery_key": KEY}));
        let newest = settings(json!({"recovery_key": "second"}));
        take_over_recovery_key(&mut old, &newest, 3).unwrap();
        assert_eq!(
            old,
            settings(json!({"recovery_key": "second", "confirmed_recovery_key": false}))
        );
    }

    #[test]
    fn what_cant_be_read_isnt_written_over() {
        let mut backup = settings(json!({
            "recovery_key": KEY, "bundles_recovery_bound": true, "earlier_bundle_secrets": "?",
        }));
        let before = backup.clone();
        assert!(replace_recovery_key(&mut backup, "second", 1, false).is_err());
        assert_eq!(backup, before);
    }

    /// Done by hand: `printf 'solstone archive trial 1\n%s\n' KEY | sha256sum`.
    #[test]
    fn the_secret_is_what_the_instructions_say() {
        assert_eq!(
            bundle_secret(KEY),
            "24a54ae30b2bf8aed1d71ec0b1db53b51b940bda295bb69c86d6b2b1ba445a05"
        );
    }
}
