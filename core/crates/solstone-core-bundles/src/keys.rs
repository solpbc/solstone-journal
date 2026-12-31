// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The list of keys. Without it nothing sealed can be opened again, so every
//! change here only ever adds to it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io;

use age::secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};

use crate::seal::{Key, Secret};
use crate::workspace::is_id;

/// The longest list that's read. It has room for 80,000 bundles.
pub(crate) const LONGEST: u64 = 16 << 20;

/// Every key there is, by the bundle it opens and its own fingerprint.
#[derive(Clone, Default)]
pub(crate) struct Keys(BTreeMap<(String, [u8; 32]), SecretString>);

impl Keys {
    pub(crate) fn add(&mut self, bundle: &str, key: &SecretString) {
        let print = Sha256::digest(key.expose_secret()).into();
        self.0.insert((bundle.to_owned(), print), key.clone());
    }

    pub(crate) fn extend(&mut self, others: &Self) {
        let others = others.0.iter();
        self.0
            .extend(others.map(|(at, key)| (at.clone(), key.clone())));
    }

    pub(crate) fn holds(&self, others: &Self) -> bool {
        others.0.keys().all(|at| self.0.contains_key(at))
    }

    pub(crate) fn has(&self, bundle: &str) -> bool {
        self.0.keys().any(|(id, _)| id == bundle)
    }

    /// The keys of one bundle.
    pub(crate) fn of(&self, bundle: &str) -> Vec<Key> {
        let own = self.0.iter().filter(|((id, _), _)| id == bundle);
        own.filter_map(|(_, key)| Key::parse(key.expose_secret()))
            .collect()
    }

    pub(crate) fn all(&self) -> Vec<Key> {
        let keys = self.0.values();
        keys.filter_map(|key| Key::parse(key.expose_secret()))
            .collect()
    }

    /// As the official program reads it.
    pub(crate) fn lock(&self, secret: &Secret) -> io::Result<Vec<u8>> {
        // Room for all of it at once, so that no copy is left behind growing.
        let mut text = String::with_capacity(self.0.len() * 256);
        for ((bundle, _), key) in &self.0 {
            let key = key.expose_secret();
            writeln!(text, "# bundle {bundle}\n{key}").map_err(io::Error::other)?;
        }
        secret.lock(&text.into())
    }

    /// None when the secret doesn't open it, or it isn't whole.
    pub(crate) fn unlock(secret: &Secret, sealed: &[u8]) -> Option<Self> {
        let text = secret.unlock(sealed)?;
        let (mut keys, mut bundle) = (Self::default(), "");
        for line in text.expose_secret().lines() {
            if let Some(id) = line.strip_prefix("# bundle ") {
                // A key that nobody knows the bundle of is still a key.
                bundle = if is_id(id) { id } else { "" };
            } else if !line.starts_with('#') && Key::parse(line).is_some() {
                keys.add(bundle, &line.to_owned().into());
            }
        }
        Some(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_comes_back_whole() {
        let secret = Secret::new("a recovery key");
        let ids = ["0".repeat(32), "1".repeat(32), "1".repeat(32)];
        let mut keys = Keys::default();
        for id in &ids {
            keys.add(id, &Key::new().text());
        }
        assert_eq!((keys.of(&ids[0]).len(), keys.of(&ids[1]).len()), (1, 2));
        let locked = keys.lock(&secret).unwrap();
        let again = Keys::unlock(&secret, &locked).unwrap();
        assert!(again.holds(&keys) && keys.holds(&again));
        assert_eq!(again.all().len(), 3);
        assert!(Keys::unlock(&Secret::new("another"), &locked).is_none());

        let mut more = keys.clone();
        more.add(&ids[0], &Key::new().text());
        assert!(more.holds(&keys) && !keys.holds(&more));
        keys.extend(&more);
        assert!(keys.holds(&more));
    }

    #[test]
    fn a_key_with_no_bundle_is_kept() {
        let secret = Secret::new("a recovery key");
        let (one, other) = (Key::new().text(), Key::new().text());
        let text = format!(
            "# made by hand\n{}\n# bundle ../..\n{}\nnot a key\n",
            one.expose_secret(),
            other.expose_secret()
        );
        let locked = secret.lock(&text.into()).unwrap();
        let keys = Keys::unlock(&secret, &locked).unwrap();
        assert_eq!((keys.all().len(), keys.of("").len()), (2, 2));
    }
}
