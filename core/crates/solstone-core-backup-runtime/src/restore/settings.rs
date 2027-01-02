// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Recover only from authenticated journal settings, before retention tags
//! can change the IDs. Never return settings through normal tool diagnostics.

use super::*;
use crate::restore_catalog::JournalSnapshot;
use crate::runner::{ToolOutput, ToolRequest, ToolRunner};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, MAX_BOUND_CONFIG_BYTES, mutate_journal_config_checked,
};
use std::cell::RefCell;

type Config = Map<String, Value>;

struct ReadSettings<'a> {
    runner: &'a dyn ToolRunner,
    settings: RefCell<Option<Config>>,
}

impl ToolRunner for ReadSettings<'_> {
    fn run(&self, request: &ToolRequest<'_>) -> std::io::Result<ToolOutput> {
        let result = self.runner.run(request)?;
        // Only `dump` answers with settings.
        if request.argv.first().is_none_or(|command| command != "dump") {
            return Ok(result);
        }
        if result.returncode == 0 && result.stdout.len() <= MAX_BOUND_CONFIG_BYTES {
            self.settings
                .replace(serde_json::from_slice(&result.stdout).ok());
        }
        Ok(ToolOutput {
            returncode: result.returncode,
            stdout: vec![],
            // The settings only ever come on stdout. What a failed read says
            // about itself goes through the cleaner like any other.
            stderr: if result.returncode == 0 {
                vec![]
            } else {
                result.stderr
            },
        })
    }
}

impl InitRestore<'_> {
    fn settings(&self, id: &str, tree: &str) -> Result<Config, RestoreStop> {
        let reader = ReadSettings {
            runner: self.services.runner,
            settings: RefCell::new(None),
        };
        let services = BackupServices {
            runner: &reader,
            ..*self.services
        };
        let mut args = vec!["dump".to_owned()];
        if self.read_only {
            args.push("--no-lock".into());
        }
        args.extend([
            id.to_owned(),
            format!("{}/config/journal.json", tree.trim_end_matches('/')),
        ]);
        let out = restic(
            &services,
            self.admitted,
            args,
            self.destination,
            self.key,
            self.env,
            false,
            RESTORE_LIST_TIMEOUT_SECONDS,
            self.other_lock,
            "restore_settings_unavailable",
        )?;
        if out.returncode != 0 {
            return Err(RestoreStop::said(&out, "restore_settings_unavailable"));
        }
        let mut cfg = reader.settings.into_inner().ok_or("restore_key_invalid")?;
        let backup = cfg
            .get_mut("backup")
            .and_then(Value::as_object_mut)
            .ok_or("restore_key_missing")?;
        if let Some(note) = backup.remove("pending_key_revocation") {
            let pending = solstone_core_backup::PendingKeyRevocation::parse(&note)
                .filter(|p| crate::repo::full_key_id(&p.original_key_id))
                .ok_or(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING)?;
            // The snapshot predates the final settings write. Check storage
            // itself, with the same admission and read-only policy as dump.
            let mut args = vec!["list".into(), "keys".into()];
            if self.read_only {
                args.push("--no-lock".into());
            }
            let keys = restic(
                self.services,
                self.admitted,
                args,
                self.destination,
                self.key,
                self.env,
                false,
                RESTORE_LIST_TIMEOUT_SECONDS,
                self.other_lock,
                RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING,
            )?;
            let ids = crate::repo::listed_ids(&keys.stdout)
                .ok_or(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING)?;
            if keys.returncode != 0
                || ids.is_empty()
                || ids
                    .iter()
                    .any(|id| !crate::repo::full_key_id(id) || id == &pending.original_key_id)
                || backup.contains_key("deferred_key_revocation")
            {
                return Err(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING.into());
            }
            let mode = backup.get("mode").and_then(Value::as_str).unwrap_or("byo");
            if !pending.at(mode, self.destination) {
                backup.insert("deferred_key_revocation".into(), note);
            }
        }
        let key = backup
            .get("recovery_key")
            .filter(|v| !v.is_null())
            .ok_or("restore_key_missing")?;
        solstone_core_backup::format_recovery_key_display(
            key.as_str().ok_or("restore_key_invalid")?,
        )
        .map_err(|_| "restore_key_invalid")?;
        Ok(cfg)
    }

    // Only the newer key and durable binding cross the snapshot boundary.
    // An absent, tied or unusable latest journal never authorizes a fallback.
    pub(super) fn replacement(
        &self,
        latest: &JournalSnapshot,
        authorities: &[&JournalSnapshot],
        snapshot: &JournalSnapshot,
        already_bound: &[&'static str],
        now: i64,
    ) -> Result<Config, RestoreStop> {
        let mut selected = self.settings(&snapshot.id, self.tree_path)?;
        let donor = if latest.id == snapshot.id {
            None
        } else {
            if latest.time <= snapshot.time {
                return Err(RESTORE_REASON_SNAPSHOT_SELECTION_AMBIGUOUS.into());
            }
            Some(self.settings(
                &latest.id,
                &crate::restic_tree_path(Path::new(&latest.path)),
            )?)
        };
        let current = donor.as_ref().unwrap_or(&selected);
        if current["backup"]["recovery_key"] != self.key {
            return Err("restore_retired_key".into());
        }
        let mut priors = Vec::new();
        let mut bound = already_bound.to_vec();
        bound.extend(recovery_bindings(current["backup"].as_object()));
        for authority in authorities {
            if authority.id == latest.id || authority.id == snapshot.id {
                continue;
            }
            let prior = self.settings(
                &authority.id,
                &crate::restic_tree_path(Path::new(&authority.path)),
            )?;
            if prior["backup"]["recovery_key"] != self.key {
                return Err("restore_retired_key".into());
            }
            bound.extend(recovery_bindings(prior["backup"].as_object()));
            priors.push(prior);
        }
        let history = |b: &Config| {
            solstone_core_backup::abandoned_key_ids(b)
                .ok_or(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING)
        };
        let mut left = history(current["backup"].as_object().ok_or("restore_key_invalid")?)?;
        if selected["backup"]["recovery_key"] != self.key
            && let Some(raw) = selected["backup"].get("deferred_key_revocation")
        {
            let note = solstone_core_backup::PendingKeyRevocation::parse(raw)
                .filter(|note| left.contains(&note.original_key_id))
                .ok_or(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING)?;
            debug_assert!(crate::repo::full_key_id(&note.original_key_id));
            selected["backup"]
                .as_object_mut()
                .ok_or("restore_key_invalid")?
                .remove("deferred_key_revocation");
        }
        let mut deferred = None;
        for cfg in std::iter::once(&selected)
            .chain(donor.iter())
            .chain(priors.iter())
        {
            for id in history(cfg["backup"].as_object().ok_or("restore_key_invalid")?)? {
                if !left.contains(&id) {
                    left.push(id)
                }
            }
            if let Some(note) = cfg["backup"].get("deferred_key_revocation") {
                if cfg["backup"]["recovery_key"] != self.key
                    || solstone_core_backup::PendingKeyRevocation::parse(note)
                        .is_none_or(|p| !crate::repo::full_key_id(&p.original_key_id))
                    || deferred.as_ref().is_some_and(|prior| prior != note)
                {
                    return Err(RESTORE_REASON_RECOVERY_KEY_REVOCATION_PENDING.into());
                }
                deferred = Some(note.clone());
            }
        }
        let backup = selected
            .get_mut("backup")
            .and_then(Value::as_object_mut)
            .ok_or("restore_key_invalid")?;
        if let Some(newest) = donor.as_ref().and_then(|doc| doc["backup"].as_object()) {
            solstone_core_backup::take_over_recovery_key(backup, newest, now)
                .map_err(|_| "restore_key_invalid")?;
        }
        // A newer journal can come without these, as it can without a binding.
        for prior in priors.iter().filter_map(|doc| doc["backup"].as_object()) {
            solstone_core_backup::keep_earlier_bundle_secrets(backup, prior)
                .map_err(|_| "restore_key_invalid")?;
        }
        if !left.is_empty() {
            backup.insert("left_behind_key_ids".into(), serde_json::json!(left));
        }
        if let Some(note) = deferred {
            backup.insert("deferred_key_revocation".into(), note);
        }
        for binding in bound {
            backup.entry(binding).or_insert(Value::Bool(true));
        }
        Ok(selected)
    }

    pub(super) fn install(&self, journal: &Path, mut settings: Config) -> bool {
        mutate_journal_config_checked(
            journal,
            LockOptions::default(),
            &|| {
                self.admitted
                    .revalidate_for_target()
                    .map(|_| ())
                    .map_err(|_| "restore destination changed".to_owned())
            },
            |existing| {
                let backup = existing.get("backup").and_then(Value::as_object);
                let allowed = backup.is_none_or(|b| {
                    !b.contains_key("pending_key_revocation")
                        && b.get("deferred_key_revocation").is_none_or(|note| {
                            settings["backup"].get("deferred_key_revocation") == Some(note)
                        })
                        && b.get("recovery_key")
                            .is_none_or(|v| v.is_null() || v == self.key)
                        && recovery_bindings(Some(b))
                            .iter()
                            .all(|binding| settings["backup"].get(binding).is_some())
                });
                let allowed = allowed
                    && backup.is_none_or(|existing| {
                        let Some(retained) = solstone_core_backup::abandoned_key_ids(existing)
                        else {
                            return false;
                        };
                        let Some(saved) = settings.get_mut("backup").and_then(Value::as_object_mut)
                        else {
                            return false;
                        };
                        let Some(mut left) = solstone_core_backup::abandoned_key_ids(saved) else {
                            return false;
                        };
                        for id in retained {
                            if !left.contains(&id) {
                                left.push(id)
                            }
                        }
                        if !left.is_empty() {
                            saved.insert("left_behind_key_ids".into(), serde_json::json!(left));
                        }
                        true
                    });
                if allowed {
                    *existing = settings;
                }
                JournalConfigMutation {
                    changed: allowed,
                    value: allowed,
                }
            },
        )
        .is_ok_and(|result| result.value && result.written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Dump(i32);
    impl ToolRunner for Dump {
        fn run(&self, _: &ToolRequest<'_>) -> std::io::Result<ToolOutput> {
            Ok(ToolOutput {
                returncode: self.0,
                stdout: br#"{"backup":{"recovery_key":"held-in-settings"}}"#.to_vec(),
                stderr: b"synthetic failure".to_vec(),
            })
        }
    }

    #[test]
    fn a_read_of_the_settings_never_passes_them_on() {
        for (returncode, said) in [(0, ""), (1, "synthetic failure")] {
            let dump = Dump(returncode);
            let reader = ReadSettings {
                runner: &dump,
                settings: RefCell::new(None),
            };
            let output = reader
                .run(&ToolRequest {
                    program: "synthetic".into(),
                    argv: vec!["dump".into()],
                    env: Default::default(),
                    timeout: None,
                    pass_fds: vec![],
                    stdin: None,
                    #[cfg(windows)]
                    resources: Default::default(),
                })
                .unwrap();
            assert!(output.stdout.is_empty());
            assert_eq!(output.stderr, said.as_bytes());
            assert_eq!(reader.settings.borrow().is_some(), returncode == 0);
        }
    }
}
