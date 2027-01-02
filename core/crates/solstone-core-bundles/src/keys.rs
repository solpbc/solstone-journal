// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The list of keys. Without it nothing sealed can be opened again, so nothing
//! here takes one away but [`Keys::leave_out`].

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
pub(crate) struct Keys(BTreeMap<(String, [u8; 32]), Pair>);

#[derive(Clone)]
struct Pair {
    key: SecretString,
    /// The print of the secret it was made under. That never changes. Whoever
    /// had an earlier one can have this key, so nothing new is sealed with it.
    under: Option<String>,
}

impl Keys {
    fn add(&mut self, bundle: &str, key: SecretString, under: Option<&str>) {
        let print = Sha256::digest(key.expose_secret()).into();
        let under = under.map(str::to_owned);
        self.0
            .insert((bundle.to_owned(), print), Pair { key, under });
    }

    /// Makes one for a bundle.
    pub(crate) fn make(&mut self, bundle: &str, secret: &Secret) {
        self.add(bundle, Key::new().text(), Some(&secret.print()));
    }

    pub(crate) fn extend(&mut self, others: &Self) {
        let others = others.0.iter();
        self.0
            .extend(others.map(|(at, pair)| (at.clone(), pair.clone())));
    }

    /// Without the ones of a bundle that nothing is left of.
    pub(crate) fn leave_out(&mut self, is_gone: impl Fn(&str) -> bool) {
        self.0.retain(|(bundle, _), _| !is_gone(bundle));
    }

    /// Every bundle that has one.
    pub(crate) fn bundles(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(|(bundle, _)| bundle.as_str())
    }

    pub(crate) fn holds(&self, others: &Self) -> bool {
        others.0.keys().all(|at| self.0.contains_key(at))
    }

    pub(crate) fn has(&self, bundle: &str) -> bool {
        self.0.keys().any(|(id, _)| id == bundle)
    }

    /// Every key, with the bundle that it opens. One that nobody knows the
    /// bundle of has none.
    pub(crate) fn each(&self) -> Vec<(String, Key)> {
        let keys = self.0.iter();
        keys.filter_map(|((bundle, _), pair)| Some((bundle.clone(), pair.key()?)))
            .collect()
    }

    /// The keys of one bundle.
    pub(crate) fn of(&self, bundle: &str) -> Vec<Key> {
        let own = self.0.iter().filter(|((id, _), _)| id == bundle);
        own.filter_map(|(_, pair)| pair.key()).collect()
    }

    /// The keys of one bundle, and all the others.
    pub(crate) fn apart(&self, bundle: &str) -> (Vec<Key>, Vec<Key>) {
        let (own, others): (Vec<_>, Vec<_>) =
            self.each().into_iter().partition(|(id, _)| id == bundle);
        let keys = |some: Vec<(String, Key)>| some.into_iter().map(|(_, key)| key).collect();
        (keys(own), keys(others))
    }

    /// The one that a bundle is sealed with from now on.
    pub(crate) fn to_seal(&self, bundle: &str, secret: &Secret) -> Option<Key> {
        let now = secret.print();
        let mut own = self.0.iter().filter(|((id, _), _)| id == bundle);
        own.find(|(_, pair)| pair.under.as_ref() == Some(&now))?
            .1
            .key()
    }

    pub(crate) fn all(&self) -> Vec<Key> {
        self.0.values().filter_map(Pair::key).collect()
    }

    /// As the official program reads it.
    pub(crate) fn lock(&self, secret: &Secret) -> io::Result<Vec<u8>> {
        // Room for all of it at once, so that no copy is left behind growing.
        let mut text = String::with_capacity(self.0.len() * 256);
        for ((bundle, _), pair) in &self.0 {
            let under = pair.under.as_deref().unwrap_or_default();
            let key = pair.key.expose_secret();
            writeln!(text, "# bundle {bundle} {under}\n{key}").map_err(io::Error::other)?;
        }
        let sealed = secret.lock(&text.into())?;
        match sealed.len() as u64 <= LONGEST {
            true => Ok(sealed),
            // Nobody would read it back.
            false => Err(io::Error::other("there are too many keys")),
        }
    }

    /// The list alone.
    #[cfg(test)]
    fn unlock(secret: &Secret, sealed: &[u8]) -> Option<Self> {
        Some(Self::opened(secret, sealed)?.0)
    }

    /// The list, and the print of the secret that opened it. None when this
    /// doesn't open it, or it isn't whole.
    pub(crate) fn opened(secret: &Secret, sealed: &[u8]) -> Option<(Self, String)> {
        let (text, print) = secret.opened(sealed)?;
        let (mut keys, mut bundle, mut under) = (Self::default(), "", None);
        for line in text.expose_secret().lines() {
            if let Some(line) = line.strip_prefix("# bundle ") {
                let (id, print) = line.split_once(' ').unwrap_or((line, ""));
                // A key that nobody knows the bundle of is still a key.
                bundle = if is_id(id) { id } else { "" };
                under = Some(print).filter(|print| is_id(print));
            } else if !line.starts_with('#') && Key::parse(line).is_some() {
                keys.add(bundle, line.to_owned().into(), under);
            }
        }
        Some((keys, print))
    }
}

impl Pair {
    fn key(&self) -> Option<Key> {
        Key::parse(self.key.expose_secret())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_backup::{EarlierSecret, bundle_secret};

    #[test]
    fn a_list_comes_back_whole() {
        let secret = Secret::new("a recovery key");
        let ids = ["0".repeat(32), "1".repeat(32), "1".repeat(32)];
        let mut keys = Keys::default();
        for id in &ids {
            keys.make(id, &secret);
        }
        assert_eq!((keys.of(&ids[0]).len(), keys.of(&ids[1]).len()), (1, 2));
        let locked = keys.lock(&secret).unwrap();
        let again = Keys::unlock(&secret, &locked).unwrap();
        assert!(again.holds(&keys) && keys.holds(&again));
        assert_eq!(again.all().len(), 3);
        assert!(Keys::unlock(&Secret::new("another"), &locked).is_none());

        let mut more = keys.clone();
        more.make(&ids[0], &secret);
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

    /// Nothing would read it again.
    #[test]
    fn a_list_thats_too_long_isnt_made() {
        let (secret, mut keys) = (Secret::new("a recovery key"), Keys::default());
        let long = "x".repeat(LONGEST as usize);
        keys.add("", long.into(), None);
        assert!(keys.lock(&secret).is_err());
    }

    /// What was made under an earlier key opens, and isn't sealed with again.
    /// That's so for a list that was put together from both, too.
    #[test]
    fn a_pair_keeps_what_it_was_made_under() {
        let (before, now) = (Secret::new("before"), Secret::new("now"));
        let is_sealed_with = |keys: &Keys, secret: &Secret| {
            let text = keys.to_seal(ID, secret).map(|key| key.text());
            text.map(|text| text.expose_secret().to_owned())
        };
        const ID: &str = "00000000000000000000000000000000";
        let mut old = Keys::default();
        old.make(ID, &before);
        let locked = old.lock(&before).unwrap();

        let until = EarlierSecret {
            until: 7,
            secret: bundle_secret("before"),
        };
        let both = now.clone().after(vec![until]);
        let (mut keys, print) = Keys::opened(&both, &locked).unwrap();
        assert_eq!(print, before.print());
        assert!(Keys::opened(&now, &locked).is_none());
        assert!(is_sealed_with(&keys, &both).is_none());
        assert!(is_sealed_with(&keys, &before).is_some());

        keys.make(ID, &both);
        keys.extend(&old);
        let (again, print) = Keys::opened(&both, &keys.lock(&both).unwrap()).unwrap();
        assert_eq!((again.of(ID).len(), print), (2, now.print()));
        let fresh = is_sealed_with(&again, &both).unwrap();
        assert_eq!(Some(&fresh), is_sealed_with(&again, &now).as_ref());
        assert_ne!(Some(fresh), is_sealed_with(&old, &before));
    }
}
