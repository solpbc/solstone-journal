// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Linux without `systemd-creds --user`: the desktop's Secret Service keyring
//! (GNOME Keyring, KWallet, KeePassXC), used only when it opens silently.
//!
//! The data key is kept as an item in the session's **default** collection,
//! found by its attributes. What the journal saves beside it is only a
//! reference to that item, so a journal copied to another computer finds no
//! item there and its key is refused.
//!
//! Never asks the owner anything: this guard never calls `Unlock`, never
//! calls a `Prompt`, never creates a collection, and never starts a keyring
//! that is not already running. It uses the default collection only when it
//! exists and is already unlocked; a method that answers with a prompt is
//! abandoned without calling it. The secret travels in the `plain` session
//! algorithm, which only crosses the local session bus.

use std::time::Duration;

use super::dbus::{Bus, CallError, Value, byte_array};
use crate::guard::{GuardError, KeyGuard, Tier, key_from_slice};

pub(in crate::platform) const MECHANISM: &str = "secret-service";

const TIMEOUT: Duration = Duration::from_secs(5);
const SERVICE: &str = "org.freedesktop.secrets";
const SERVICE_PATH: &str = "/org/freedesktop/secrets";
const SERVICE_IFACE: &str = "org.freedesktop.Secret.Service";
const COLLECTION_IFACE: &str = "org.freedesktop.Secret.Collection";
const ITEM_IFACE: &str = "org.freedesktop.Secret.Item";
const PROPERTIES_IFACE: &str = "org.freedesktop.DBus.Properties";
/// The object path meaning "no prompt needed" (and "no such collection").
const NONE: &str = "/";

const APPLICATION: &str = "solstone-journal";
const PURPOSE: &str = "sign-in-key";
const ITEM_LABEL: &str = "solstone journal sign-in key";
const BLOB_PREFIX: &str = "secret-service v1 ";

pub(in crate::platform) struct SecretService;

/// The attributes that find this journal key's item.
fn attributes(label: &str) -> [(&'static str, String); 3] {
    [
        ("application", APPLICATION.to_owned()),
        ("purpose", PURPOSE.to_owned()),
        ("label", label.to_owned()),
    ]
}

fn attribute_map(label: &str) -> Value {
    Value::Array(
        "{ss}".into(),
        attributes(label)
            .into_iter()
            .map(|(key, value)| {
                Value::Entry(
                    Box::new(Value::Str(key.into())),
                    Box::new(Value::Str(value)),
                )
            })
            .collect(),
    )
}

/// The saved "wrapped key": a reference to the item, never the key.
fn blob_for(label: &str) -> Vec<u8> {
    format!("{BLOB_PREFIX}{label}").into_bytes()
}

fn label_in(blob: &[u8]) -> Option<&str> {
    std::str::from_utf8(blob).ok()?.strip_prefix(BLOB_PREFIX)
}

fn unavailable(what: &str, err: impl std::fmt::Display) -> GuardError {
    GuardError::Unavailable(format!("secret service {what}: {err}"))
}

/// A connection with the default collection open and a plain session.
struct Open {
    bus: Bus,
    collection: String,
    session: String,
}

impl Open {
    fn connect() -> Result<Self, GuardError> {
        let mut bus = Bus::session(TIMEOUT).map_err(|err| unavailable("session bus", err))?;
        let reply = bus
            .call(
                SERVICE,
                SERVICE_PATH,
                SERVICE_IFACE,
                "ReadAlias",
                &[Value::Str("default".into())],
            )
            .map_err(|err| unavailable("default keyring", err))?;
        let collection = match reply.first().and_then(Value::as_path) {
            Some(NONE) | None => {
                return Err(GuardError::Unavailable(
                    "secret service has no default keyring".into(),
                ));
            }
            Some(path) => path.to_owned(),
        };
        let reply = bus
            .call(
                SERVICE,
                &collection,
                PROPERTIES_IFACE,
                "Get",
                &[
                    Value::Str(COLLECTION_IFACE.into()),
                    Value::Str("Locked".into()),
                ],
            )
            .map_err(|err| unavailable("default keyring", err))?;
        match reply.first() {
            Some(Value::Variant(locked)) if **locked == Value::Bool(false) => {}
            Some(Value::Variant(locked)) if **locked == Value::Bool(true) => {
                return Err(GuardError::Unavailable(
                    "the default keyring is locked".into(),
                ));
            }
            _ => {
                return Err(GuardError::Unavailable(
                    "secret service did not say whether it is locked".into(),
                ));
            }
        }
        let reply = bus
            .call(
                SERVICE,
                SERVICE_PATH,
                SERVICE_IFACE,
                "OpenSession",
                &[
                    Value::Str("plain".into()),
                    Value::Variant(Box::new(Value::Str(String::new()))),
                ],
            )
            .map_err(|err| unavailable("session", err))?;
        let session = reply
            .get(1)
            .and_then(Value::as_path)
            .ok_or_else(|| GuardError::Unavailable("secret service opened no session".into()))?
            .to_owned();
        Ok(Self {
            bus,
            collection,
            session,
        })
    }

    fn call(
        &mut self,
        path: &str,
        interface: &str,
        member: &str,
        args: &[Value],
    ) -> Result<Vec<Value>, CallError> {
        self.bus.call(SERVICE, path, interface, member, args)
    }

    /// This key's items in the default collection.
    fn find(&mut self, label: &str) -> Result<Vec<String>, GuardError> {
        let collection = self.collection.clone();
        let reply = self
            .call(
                &collection,
                COLLECTION_IFACE,
                "SearchItems",
                &[attribute_map(label)],
            )
            .map_err(|err| unavailable("search", err))?;
        match reply.first() {
            Some(Value::Array(_, items)) => Ok(items
                .iter()
                .filter_map(Value::as_path)
                .map(str::to_owned)
                .collect()),
            _ => Err(GuardError::Unavailable(
                "secret service search gave no list".into(),
            )),
        }
    }
}

impl KeyGuard for SecretService {
    fn mechanism(&self) -> &'static str {
        MECHANISM
    }

    fn tier(&self) -> Tier {
        Tier::OsStore
    }

    fn wrap(&self, label: &str, key: &[u8; 32]) -> Result<Vec<u8>, GuardError> {
        let mut open = Open::connect()?;
        let properties = Value::Array(
            "{sv}".into(),
            vec![
                Value::Entry(
                    Box::new(Value::Str(format!("{ITEM_IFACE}.Label"))),
                    Box::new(Value::Variant(Box::new(Value::Str(ITEM_LABEL.into())))),
                ),
                Value::Entry(
                    Box::new(Value::Str(format!("{ITEM_IFACE}.Attributes"))),
                    Box::new(Value::Variant(Box::new(attribute_map(label)))),
                ),
            ],
        );
        let secret = Value::Struct(vec![
            Value::Path(open.session.clone()),
            byte_array(&[]),
            byte_array(key),
            Value::Str("application/octet-stream".into()),
        ]);
        let collection = open.collection.clone();
        let reply = open
            .call(
                &collection,
                COLLECTION_IFACE,
                "CreateItem",
                &[properties, secret, Value::Bool(true)],
            )
            .map_err(|err| unavailable("store", err))?;
        match (
            reply.first().and_then(Value::as_path),
            reply.get(1).and_then(Value::as_path),
        ) {
            (Some(item), Some(NONE)) if item != NONE => Ok(blob_for(label)),
            (_, Some(NONE)) => Err(GuardError::Unavailable(
                "secret service stored no item".into(),
            )),
            // It wants to ask the owner; we never show that.
            _ => Err(GuardError::Unavailable(
                "secret service wanted to ask; not asked".into(),
            )),
        }
    }

    fn unwrap(&self, label: &str, blob: &[u8]) -> Result<[u8; 32], GuardError> {
        if label_in(blob) != Some(label) {
            return Err(GuardError::Refused(
                "saved reference names another key".into(),
            ));
        }
        let mut open = Open::connect()?;
        let Some(item) = open.find(label)?.into_iter().next() else {
            return Err(GuardError::Refused(
                "no saved key in this computer's default keyring".into(),
            ));
        };
        let session = Value::Path(open.session.clone());
        let reply = open
            .call(&item, ITEM_IFACE, "GetSecret", &[session])
            .map_err(|err| unavailable("read", err))?;
        let Some(Value::Struct(parts)) = reply.first() else {
            return Err(GuardError::Unavailable(
                "secret service returned no secret".into(),
            ));
        };
        let value = parts
            .get(2)
            .and_then(Value::as_bytes)
            .ok_or_else(|| GuardError::Unavailable("secret service returned no secret".into()))?;
        key_from_slice(&value)
    }

    fn forget(&self, label: &str) {
        let Ok(mut open) = Open::connect() else {
            return;
        };
        let Ok(items) = open.find(label) else { return };
        for item in items {
            match open.call(&item, ITEM_IFACE, "Delete", &[]) {
                Ok(reply) if reply.first().and_then(Value::as_path) == Some(NONE) => {}
                // A prompt or an error: leave it, never ask.
                _ => return,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saved_reference_names_the_item_and_never_holds_the_key() {
        let label = "solstone-sign-in-0123456789abcdef01234567";
        let blob = blob_for(label);
        assert_eq!(
            blob,
            b"secret-service v1 solstone-sign-in-0123456789abcdef01234567"
        );
        assert_eq!(label_in(&blob), Some(label));
        assert_eq!(label_in(b"secret-service v2 x"), None);
        assert_eq!(label_in(&[0xff, 0xfe]), None);
        // A reference for another key is refused before the keyring is asked.
        let refused = SecretService.unwrap("solstone-sign-in-other", &blob);
        assert!(
            matches!(refused, Err(GuardError::Refused(_))),
            "{refused:?}"
        );
    }

    #[test]
    fn the_item_is_found_by_application_purpose_and_label() {
        let Value::Array(elem, entries) = attribute_map("solstone-sign-in-abc") else {
            panic!("not an array");
        };
        assert_eq!(elem, "{ss}");
        let pairs: Vec<(String, String)> = entries
            .into_iter()
            .map(|entry| match entry {
                Value::Entry(key, value) => match (*key, *value) {
                    (Value::Str(key), Value::Str(value)) => (key, value),
                    other => panic!("{other:?}"),
                },
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            pairs,
            [
                ("application".to_owned(), "solstone-journal".to_owned()),
                ("purpose".to_owned(), "sign-in-key".to_owned()),
                ("label".to_owned(), "solstone-sign-in-abc".to_owned()),
            ]
        );
    }
}

/// Against this session's real keyring. Skips unless the default collection
/// exists and is already unlocked; never unlocks or prompts.
#[cfg(all(test, feature = "full-tests"))]
mod host_tests {
    use super::*;

    #[test]
    fn a_key_round_trips_through_an_unlocked_default_keyring() {
        if let Err(err) = Open::connect() {
            eprintln!("skipped: {err}");
            return;
        }
        let mut id = [0u8; 12];
        getrandom::fill(&mut id).unwrap();
        let label = format!("solstone-sign-in-test-{}", crate::seal::hex_encode(&id));
        let mut key = [0u8; 32];
        getrandom::fill(&mut key).unwrap();
        let blob = SecretService.wrap(&label, &key).unwrap();
        assert!(
            !blob.windows(key.len()).any(|w| w == key),
            "the key is not in the reference"
        );
        assert_eq!(SecretService.unwrap(&label, &blob).unwrap(), key);
        SecretService.forget(&label);
        let gone = SecretService.unwrap(&label, &blob);
        assert!(matches!(gone, Err(GuardError::Refused(_))), "{gone:?}");
    }
}
