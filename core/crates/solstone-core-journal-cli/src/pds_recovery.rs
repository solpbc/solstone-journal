// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::error;
use p256::{
    SecretKey,
    elliptic_curve::{sec1::ToSec1Point, zeroize::Zeroizing},
};
use ring::hkdf::{HKDF_SHA256, Salt};
use solstone_core_backup::{format_recovery_key_display, get_backup_config};
use std::{io, path::Path};

// Creation, display and confirmation belong to the existing journal flow.
// Reading the key and its confirmation in one snapshot avoids splicing two
// generations. A disabled backup destination is fine.
pub(super) fn confirmed(journal: &Path) -> io::Result<Zeroizing<String>> {
    let mut backup =
        get_backup_config(journal).map_err(|_| error("journal_recovery_unavailable"))?;
    if backup
        .get("confirmed_recovery_key")
        .and_then(|v| v.as_bool())
        != Some(true)
    {
        return Err(error("confirm_journal_recovery_key"));
    }
    let Some(serde_json::Value::String(raw)) = backup.remove("recovery_key") else {
        return Err(error("missing_journal_recovery_key"));
    };
    let secret = Zeroizing::new(raw);
    let _display = Zeroizing::new(
        format_recovery_key_display(&secret).map_err(|_| error("invalid_journal_recovery_key"))?,
    );
    Ok(secret)
}

pub(super) fn read_key() -> io::Result<Zeroizing<String>> {
    let input = Zeroizing::new(super::hosted::read_input()?);
    solstone_core_backup::parse_recovery_key(&input)
        .map(Zeroizing::new)
        .map_err(|_| error("invalid_journal_recovery_key"))
}

// Only called after authenticating every frame, the host and recovery
// binding. Never replace a key, including one still awaiting confirmation.
pub(super) fn adopt(journal: &Path, key: &str) -> io::Result<()> {
    use solstone_core_journal_config_write::{
        JournalConfigMutation, LockOptions, mutate_journal_config,
    };
    let daily = solstone_core_backup::generate_daily_key().map_err(|_| error("entropy"))?;
    let result = mutate_journal_config(journal, LockOptions::default(), |config| {
        let backup = config
            .entry("backup")
            .or_insert_with(|| serde_json::json!({}));
        let empty = backup.is_object()
            && backup["recovery_key"].is_null()
            && backup["daily_key"].is_null()
            && matches!(
                backup["confirmed_recovery_key"],
                serde_json::Value::Null | serde_json::Value::Bool(false)
            )
            && backup["enabled"] != true;
        if empty {
            backup["recovery_key"] = key.into();
            backup["daily_key"] = daily.into();
            backup["confirmed_recovery_key"] = true.into();
        }
        JournalConfigMutation {
            changed: empty,
            value: backup["confirmed_recovery_key"] == true && backup["recovery_key"] == key,
        }
    })
    .map_err(|_| error("journal_recovery_unavailable"))?;
    if !result.value {
        return Err(error("journal_recovery_key_conflict"));
    }
    Ok(())
}

pub(super) fn derive(secret: &str, label: &[u8], salt: &[u8]) -> io::Result<Zeroizing<[u8; 32]>> {
    let root = Salt::new(HKDF_SHA256, salt).extract(secret.as_bytes());
    let mut bytes = Zeroizing::new([0u8; 32]);
    root.expand(&[label], HKDF_SHA256)
        .and_then(|key| key.fill(bytes.as_mut()))
        .map_err(|_| error("key_derivation_failed"))?;
    Ok(bytes)
}

// One owner identity per journal. The address and handle may both change.
pub(super) fn identity(secret: &str) -> io::Result<SecretKey> {
    for counter in 0..=u8::MAX {
        let bytes = derive(secret, b"solstone/journal/plc-recovery/p256/v1", &[counter])?;
        if let Ok(key) = SecretKey::from_slice(bytes.as_ref()) {
            return Ok(key);
        }
    }
    Err(error("invalid_scalar"))
}
pub(super) fn public(secret: &str) -> io::Result<String> {
    let point = identity(secret)?.public_key().to_sec1_point(true);
    let value = bs58::encode([&[0x80, 0x24][..], point.as_bytes()].concat()).into_string();
    Ok(format!("did:key:z{value}"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atmosphere_uses_confirmed_backup_material_and_detects_replacement() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        assert!(confirmed(dir).is_err());
        let keys = solstone_core_backup::generate_and_store_keys(dir).unwrap();
        assert!(confirmed(dir).is_err());
        solstone_core_backup::set_recovery_key_confirmed(dir, true).unwrap();
        let id = public(&confirmed(dir).unwrap()).unwrap();
        assert_eq!(id, public(&keys.recovery_key).unwrap());
        let cfg = serde_json::json!({"host":"a.example","recovery":id});
        solstone_core_backup::set_recovery_key(dir, &"Z".repeat(64)).unwrap();
        assert!(
            super::super::binding(
                &cfg,
                "a.example",
                &public(&confirmed(dir).unwrap()).unwrap()
            )
            .is_err()
        );
    }
}
