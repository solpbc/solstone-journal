// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared local-network choice resolution for paired devices and the LAN agent door.
//!
//! The owner's choice lives at `pairing.local_network` in `config/journal.json`.
//! Without a saved value, macOS and Linux default to open; Windows defaults to
//! closed unless the journal already reached past this computer (a device paired
//! from elsewhere, the LAN agent door on, or an unreadable ledger).

use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_journal_config::{lan_door_enabled, read_journal_config};

use crate::ledger::{AuthorizedClientsRead, read_authorized_clients};

/// The `pairing` key that holds the owner's choice.
pub const CONFIG_KEY: &str = "local_network";
/// The ledger's mark for a device paired from this same computer.
const SAME_MACHINE_NETWORK: &str = "home";

/// Where a resolved answer came from.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalNetworkSource {
    /// The owner's saved choice, including a saved carried-over answer.
    Saved,
    /// Nothing saved, so the platform default applies.
    Default,
    /// Nothing saved, and this journal already reached past this computer.
    CarriedOver,
    /// Agents on your network is on, which opens the door whatever is saved.
    AgentsOnNetwork,
}

impl LocalNetworkSource {
    pub fn as_wire(self) -> &'static str {
        match self {
            Self::Saved => "saved",
            Self::Default => "default",
            Self::CarriedOver => "carried_over",
            Self::AgentsOnNetwork => "agents_on_network",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalNetworkState {
    pub open: bool,
    pub source: LocalNetworkSource,
}

/// Whether the door listens on the network when nothing is saved.
pub const fn platform_default_open() -> bool {
    !cfg!(windows)
}

/// Read the effective choice without writing anything.
pub fn resolve(journal_root: &Path) -> LocalNetworkState {
    resolve_with(journal_root, platform_default_open())
}

pub fn resolve_with(journal_root: &Path, default_open: bool) -> LocalNetworkState {
    with_agents_on_network(journal_root, resolve_choice(journal_root, default_open))
}

/// Agents on your network keeps the door open while it is on.
pub fn with_agents_on_network(journal_root: &Path, state: LocalNetworkState) -> LocalNetworkState {
    if !state.open && lan_door_on(journal_root) {
        return LocalNetworkState {
            open: true,
            source: LocalNetworkSource::AgentsOnNetwork,
        };
    }
    state
}

pub fn lan_door_on(journal_root: &Path) -> bool {
    read_journal_config(journal_root)
        .map(|read| lan_door_enabled(&read))
        .unwrap_or(false)
}

/// Whether `mcp_endpoint.lan_door` is explicitly enabled in an already-loaded config map.
pub fn lan_door_on_config(config: Option<&Map<String, Value>>) -> bool {
    config
        .and_then(|map| map.get("mcp_endpoint"))
        .and_then(Value::as_object)
        .and_then(|endpoint| endpoint.get("lan_door"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// Read the saved `pairing.local_network` boolean from an already-loaded config map.
pub fn saved_choice_from_config(config: Option<&Map<String, Value>>) -> Option<bool> {
    config?
        .get("pairing")?
        .as_object()?
        .get(CONFIG_KEY)?
        .as_bool()
}

pub fn saved_choice(journal_root: &Path) -> Option<bool> {
    let read = read_journal_config(journal_root).ok()?;
    saved_choice_from_config(read.config.as_ref())
}

/// The owner's choice, or the default it stands in for, before agents on your
/// network is considered, evaluated from an already-loaded config map.
pub fn resolve_choice_from_config(
    journal_root: &Path,
    config: Option<&Map<String, Value>>,
    default_open: bool,
) -> LocalNetworkState {
    if let Some(open) = saved_choice_from_config(config) {
        return LocalNetworkState {
            open,
            source: LocalNetworkSource::Saved,
        };
    }
    if default_open {
        return LocalNetworkState {
            open: true,
            source: LocalNetworkSource::Default,
        };
    }
    if reached_past_this_computer_with_config(journal_root, config) {
        LocalNetworkState {
            open: true,
            source: LocalNetworkSource::CarriedOver,
        }
    } else {
        LocalNetworkState {
            open: false,
            source: LocalNetworkSource::Default,
        }
    }
}

/// The owner's choice, or the default it stands in for, before agents on your
/// network is considered.
pub fn resolve_choice(journal_root: &Path, default_open: bool) -> LocalNetworkState {
    let config = read_journal_config(journal_root)
        .ok()
        .and_then(|read| read.config);
    resolve_choice_from_config(journal_root, config.as_ref(), default_open)
}

/// A device paired from elsewhere, or the LAN agent door on. An unreadable
/// ledger counts too: never cut a live owner off on a guess.
fn reached_past_this_computer_with_config(
    journal_root: &Path,
    config: Option<&Map<String, Value>>,
) -> bool {
    if lan_door_on_config(config) {
        return true;
    }
    match read_authorized_clients(&journal_root.join("link/authorized_clients.json")) {
        AuthorizedClientsRead::Present(entries) => entries
            .iter()
            .any(|entry| entry.network.as_deref() != Some(SAME_MACHINE_NETWORK)),
        AuthorizedClientsRead::Missing => false,
        AuthorizedClientsRead::Unreadable
        | AuthorizedClientsRead::Malformed
        | AuthorizedClientsRead::DuplicateCid => true,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::{Map, Value, json};

    use super::*;

    fn map_from(value: Value) -> Map<String, Value> {
        value.as_object().expect("json object").clone()
    }

    fn client(fingerprint: &str, network: Option<&str>) -> Value {
        let mut value = json!({
            "fingerprint": fingerprint,
            "device_label": "device",
            "paired_at": "2026-09-30T00:00:00Z",
            "instance_id": "i",
            "role": "",
            "kind": "cert",
        });
        if let Some(network) = network {
            value["network"] = json!(network);
        }
        value
    }

    #[test]
    fn resolve_choice_from_config_honors_saved_and_defaults() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(dir.path().join("link")).expect("link dir");

        let saved_false_with_lan = map_from(json!({
            "pairing": {"local_network": false},
            "mcp_endpoint": {"lan_door": true},
        }));
        assert_eq!(
            resolve_choice_from_config(dir.path(), Some(&saved_false_with_lan), true),
            LocalNetworkState {
                open: false,
                source: LocalNetworkSource::Saved,
            }
        );

        let saved_true = map_from(json!({"pairing": {"local_network": true}}));
        assert_eq!(
            resolve_choice_from_config(dir.path(), Some(&saved_true), false),
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::Saved,
            }
        );

        assert_eq!(
            resolve_choice_from_config(dir.path(), None, true),
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::Default,
            }
        );

        assert_eq!(
            resolve_choice_from_config(dir.path(), None, false),
            LocalNetworkState {
                open: false,
                source: LocalNetworkSource::Default,
            }
        );

        fs::write(
            dir.path().join("link/authorized_clients.json"),
            json!([client("a", Some("home"))]).to_string(),
        )
        .expect("same-machine ledger");
        assert_eq!(
            resolve_choice_from_config(dir.path(), None, false),
            LocalNetworkState {
                open: false,
                source: LocalNetworkSource::Default,
            }
        );

        fs::write(
            dir.path().join("link/authorized_clients.json"),
            json!([client("a", Some("home")), client("b", None)]).to_string(),
        )
        .expect("remote ledger");
        assert_eq!(
            resolve_choice_from_config(dir.path(), None, false),
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::CarriedOver,
            }
        );

        fs::write(dir.path().join("link/authorized_clients.json"), "{").expect("bad ledger");
        assert_eq!(
            resolve_choice_from_config(dir.path(), None, false),
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::CarriedOver,
            }
        );
    }

    #[test]
    fn resolve_choice_from_config_reads_in_memory_lan_door_carryover_not_disk() {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(dir.path().join("config")).expect("config dir");
        fs::create_dir_all(dir.path().join("link")).expect("link dir");
        fs::write(
            dir.path().join("config/journal.json"),
            json!({"mcp_endpoint": {"lan_door": false}}).to_string(),
        )
        .expect("on-disk config");

        let in_memory_on = map_from(json!({"mcp_endpoint": {"lan_door": true}}));
        assert_eq!(
            resolve_choice_from_config(dir.path(), Some(&in_memory_on), false),
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::CarriedOver,
            }
        );

        // Distinct values: on-disk lan_door=true must not override passed in-memory lan_door=false.
        fs::write(
            dir.path().join("config/journal.json"),
            json!({"mcp_endpoint": {"lan_door": true}}).to_string(),
        )
        .expect("on-disk config true");
        let in_memory_off = map_from(json!({"mcp_endpoint": {"lan_door": false}}));
        assert_eq!(
            resolve_choice_from_config(dir.path(), Some(&in_memory_off), false),
            LocalNetworkState {
                open: false,
                source: LocalNetworkSource::Default,
            }
        );
    }

    #[test]
    fn lan_door_on_config_matches_journal_config_semantics() {
        assert!(!lan_door_on_config(None));
        assert!(!lan_door_on_config(Some(&map_from(json!({})))));
        assert!(!lan_door_on_config(Some(&map_from(
            json!({"mcp_endpoint": {"lan_door": false}})
        ))));
        assert!(!lan_door_on_config(Some(&map_from(
            json!({"mcp_endpoint": {"lan_door": "yes"}})
        ))));
        assert!(!lan_door_on_config(Some(&map_from(
            json!({"mcp_endpoint": "bad"})
        ))));
        assert!(lan_door_on_config(Some(&map_from(
            json!({"mcp_endpoint": {"lan_door": true}})
        ))));
    }
}
