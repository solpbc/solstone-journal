// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::Extension;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_convey_shell::authorization_gate::authorized_router;
use solstone_core_convey_shell::{ConveyServeOptions, router, serve};
use solstone_core_sol_link::DeviceDoorAuthorization;
use solstone_core_sol_link::ledger::AuthorizedClientsRead;
use tokio::sync::watch;
use tower::ServiceExt;

static SEQUENCE: AtomicU64 = AtomicU64::new(0);
const ESTABLISHED_DEFERRED: [&str; 0] = [];

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock is after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "solstone-convey-shell-{name}-{}-{nanos}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("temporary journal creates");
        Self(path)
    }

    fn write_config(&self, bytes: &[u8]) {
        fs::create_dir_all(self.0.join("config")).expect("config directory creates");
        fs::write(self.0.join("config/journal.json"), bytes).expect("config writes");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn corpus() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/convey_shell_corpus.json"))
        .expect("corpus parses")
}

/// Permanent documented divergence, introduced 2026-08-14, with no expiry
/// condition: the frozen corpus permanently records the deleted reference's
/// `reflections` app, which was dropped by ruling and whose Python surface no
/// longer exists. The corpus CANNOT be regenerated -- its generator needs a
/// runnable reference tree and this wave removes it -- so the fixture is a
/// frozen record and the divergence is absorbed here instead. Because this
/// cannot expire, narrowness is the safeguard: it is keyed to the one dropped
/// entry and removes exactly that element. Never generalize this into a rule
/// over app names, and never retire it.
fn apply_permanent_reflections_drop_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter()
            .filter(|app| app["name"] == "reflections")
            .count(),
        1,
        "frozen shell contains exactly one reflections app"
    );
    apps.retain(|app| app["name"] != "reflections");
}

/// Permanent documented divergence, introduced 2026-10-11, with no expiry
/// condition: the `map` app is the first app added after the corpus froze, so
/// the frozen record cannot hold it. The corpus CANNOT be regenerated -- its
/// generator needs a runnable reference tree that no longer exists -- so the
/// one added entry is taken out of the live payload before the comparison.
/// Narrowness is the safeguard: it is keyed to that one name and removes
/// exactly that element. Never generalize this into a rule over app names.
fn strip_permanent_map_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "map").count(),
        1,
        "the live shell contains exactly one map app"
    );
    apps.retain(|app| app["name"] != "map");
}

/// Permanent documented divergence, introduced 2026-08-15, with no expiry
/// condition: the frozen corpus permanently records the deleted reference's
/// `tokens` app, which was removed by ruling once its usage surface moved
/// natively under `stats`. The corpus CANNOT be regenerated -- its generator
/// needs a runnable reference tree and this wave removes it -- so the
/// fixture is a frozen record and the divergence is absorbed here instead.
/// Because this cannot expire, narrowness is the safeguard: it is keyed to
/// the one removed entry and removes exactly that element. Never generalize
/// this into a rule over app names, and never retire it.
fn apply_permanent_tokens_removal_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "tokens").count(),
        1,
        "frozen shell contains exactly one tokens app"
    );
    apps.retain(|app| app["name"] != "tokens");
}

/// Permanent documented divergence, introduced 2026-08-15, with no expiry
/// condition: the frozen corpus permanently records the deleted reference's
/// `sol` app, whose identity mutations moved natively under Thinking. The
/// corpus CANNOT be regenerated -- its generator needs a runnable reference
/// tree and this wave removes it -- so the fixture is a frozen record and the
/// divergence is absorbed here instead. Because this cannot expire,
/// narrowness is the safeguard: it is keyed to the one dropped entry and
/// removes exactly that element. Never generalize this into a rule over app
/// names, and never retire it.
fn apply_permanent_sol_removal_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "sol").count(),
        1,
        "frozen shell contains exactly one sol app"
    );
    apps.retain(|app| app["name"] != "sol");
}

/// Permanent documented divergence, introduced 2026-08-20, with no expiry
/// condition: the frozen corpus permanently records the deleted reference's
/// `chat` app and `chat_bar` object, whose Convey chrome this wave removes. The
/// corpus CANNOT be regenerated -- its generator needs a runnable reference
/// tree and this wave removes it -- so the fixture is a frozen record and the
/// divergence is absorbed here instead. Because this cannot expire,
/// narrowness is the safeguard: it is keyed to the one dropped app row and
/// the chat_bar object and removes exactly those elements. Never generalize
/// this into a rule over app names, and never retire it.
fn apply_permanent_chat_removal_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "chat").count(),
        1,
        "frozen shell contains exactly one chat app"
    );
    apps.retain(|app| app["name"] != "chat");
    assert!(
        expected.get("chat_bar").is_some_and(Value::is_object),
        "frozen shell contains a chat_bar object"
    );
    expected
        .as_object_mut()
        .expect("shell payload is an object")
        .remove("chat_bar");
}

/// Permanent documented divergence, introduced 2026-10-19, with no expiry
/// condition: the frozen corpus permanently records the `news` app, which was
/// removed when facet newsletters stopped being produced and shown. The corpus
/// CANNOT be regenerated -- its generator needs a runnable reference tree that
/// no longer exists -- so the one removed entry is taken out of the frozen
/// record before the comparison. Narrowness is the safeguard: it is keyed to
/// that one name and removes exactly that element. Never generalize this into
/// a rule over app names, and never retire it.
fn apply_permanent_news_removal_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "news").count(),
        1,
        "frozen shell contains exactly one news app"
    );
    apps.retain(|app| app["name"] != "news");
}

/// Permanent narrow divergence introduced by the 2026-09-10 support-client
/// excision. Support remains an app, but its single frozen background route
/// is gone. Require exactly that one row and route before clearing it.
fn apply_permanent_support_background_removal_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    let mut support = apps
        .iter_mut()
        .filter(|app| app["name"] == "support")
        .collect::<Vec<_>>();
    assert_eq!(support.len(), 1, "frozen shell contains one support app");
    assert_eq!(
        support[0]["background_url"],
        Value::String("/app/support/background".to_owned()),
        "frozen support app contains the retired background route"
    );
    support[0]["background_url"] = Value::Null;
}

#[test]
fn permanent_chat_removal_divergence_requires_exactly_one_chat_row() {
    for (case, mut expected) in [
        ("zero", json!({"apps": [], "chat_bar": {}})),
        (
            "two",
            json!({"apps": [{"name": "chat"}, {"name": "chat"}], "chat_bar": {}}),
        ),
    ] {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                apply_permanent_chat_removal_divergence(&mut expected);
            }))
            .is_err(),
            "{case} chat rows must fail the narrow divergence"
        );
    }
}

#[test]
fn permanent_sol_removal_divergence_requires_exactly_one_sol_row() {
    for (case, mut expected) in [
        ("zero", json!({"apps": []})),
        ("two", json!({"apps": [{"name": "sol"}, {"name": "sol"}]})),
    ] {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                apply_permanent_sol_removal_divergence(&mut expected);
            }))
            .is_err(),
            "{case} sol rows must fail the narrow divergence"
        );
    }
}

/// Permanent documented divergence, introduced 2026-08-13, with no expiry
/// condition: the frozen corpus permanently records the deleted reference's
/// `observer` app, which was dropped by ruling once its capture-device
/// registry moved natively under Network. The corpus CANNOT be regenerated --
/// its generator needs a runnable reference tree and this wave removes it --
/// so the fixture is a frozen record and the divergence is absorbed here
/// instead. Because this cannot expire, narrowness is the safeguard: it is
/// keyed to the one dropped entry and removes exactly that element. Never
/// generalize this into a rule over app names, and never retire it.
fn apply_permanent_devices_shell_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "observer").count(),
        1,
        "frozen shell contains exactly one observer app"
    );
    apps.retain(|app| app["name"] != "observer");
}

/// The security advisory check's report, a native addition on a desktop
/// journal. Before the check first compares, it says it is checking.
fn strip_permanent_status_security_addition_from_actual(actual: &mut Value) {
    let Some(security) = actual
        .as_object_mut()
        .expect("system status is an object")
        .remove("security")
    else {
        return;
    };
    assert!(
        matches!(
            security["state"].as_str(),
            Some("checking" | "confirmed" | "unconfirmed")
        ) && security["flags"].is_array(),
        "system status reports the security advisory check: {security}"
    );
}

/// Permanent documented divergence, introduced 2026-10-20, with no expiry
/// condition: the status answer now lists what the journal understands from a
/// linked device, which the frozen record predates. The corpus CANNOT be
/// regenerated, so the one added member is taken out of the live payload after
/// checking it names calendar notes. Narrowness is the safeguard: it removes
/// exactly that member and nothing else.
fn strip_permanent_status_capabilities_addition_from_actual(actual: &mut Value) {
    let capabilities = actual
        .as_object_mut()
        .expect("system status is an object")
        .remove("capabilities")
        .expect("system status lists its capabilities");
    assert!(
        capabilities
            .as_array()
            .is_some_and(|names| names.iter().any(|name| name == "calendar_notes")
                && names.iter().any(|name| name == "resumable_import_uploads")),
        "system status lists calendar notes and resumable import uploads"
    );
}

/// The shared-source revision token, a native addition to system status that
/// the frozen corpus predates. On a healthy established journal it is a
/// non-empty opaque string; validate it before stripping it from the replay.
fn strip_permanent_status_sources_rev_addition_from_actual(actual: &mut Value) {
    let sources_rev = actual
        .as_object_mut()
        .expect("system status is an object")
        .remove("sources_rev")
        .expect("system status reports sources_rev");
    assert!(
        sources_rev.as_str().is_some_and(|rev| !rev.is_empty()),
        "system status reports a non-empty sources_rev token: {sources_rev}"
    );
}

fn strip_permanent_status_integrity_addition_from_actual(actual: &mut Value) {
    let integrity = actual
        .as_object_mut()
        .expect("system status is an object")
        .remove("integrity")
        .expect("system status reports integrity summary");
    assert!(integrity["state"].is_string());
    assert!(integrity["urgent_count"].is_u64());
    assert!(integrity["incomplete"].is_boolean());
    assert!(integrity["unavailable"].is_boolean());
    assert!(integrity["disk_low"].is_boolean());
    assert!(integrity.get("checked_at_ms").is_some());
}

/// Status names the tiles state when `tiles-dev` is on, as in released journals.
fn strip_tiles_status_addition_from_actual(actual: &mut Value) {
    let status = actual.as_object_mut().expect("system status is an object");
    let pins = status.remove("tiles_pins_rev");
    let lock = status.remove("dashboard_lock_revision");
    if cfg!(feature = "tiles-dev") {
        assert!(
            pins.as_ref()
                .and_then(Value::as_str)
                .is_some_and(|rev| !rev.is_empty()),
            "system status reports a tiles_pins_rev token: {pins:?}"
        );
        assert_eq!(lock, Some(json!("off")));
    } else {
        assert_eq!((pins, lock), (None, None));
    }
}

fn strip_permanent_speakers_quality_attribution_states_addition_from_actual(actual: &mut Value) {
    let states = actual
        .as_object_mut()
        .expect("speakers quality is an object")
        .remove("attribution_states")
        .expect("speakers quality reports attribution states");
    // The established corpus journal has no labelled speech.
    assert_eq!(states, json!({"matched": 0, "maybe": 0, "unknown": 0}));
}

fn apply_client_capture_projection_rename(expected: &mut Value) {
    #[cfg(target_os = "linux")]
    {
        let data_dir = solstone_core_update::owner_data_dir();
        let hold_state = data_dir
            .as_deref()
            .map(solstone_core_update::read_hold_state)
            .unwrap_or(solstone_core_update::HoldState::Unknown);
        let hold_str = match hold_state {
            solstone_core_update::HoldState::Held => "held",
            solstone_core_update::HoldState::Unheld => "unheld",
            solstone_core_update::HoldState::Unknown => "unknown",
        };
        expected["version"] = json!({
            "availability": "unknown",
            "current": env!("CARGO_PKG_VERSION"),
            "platform_version": null,
            "latest": null,
            "latest_platform_version": null,
            "lane": null,
            "route": null,
            "hold": hold_str,
            "target": null,
            "code": "source-checkout",
            "message": "this copy is a source checkout. install the released journal to update it.",
            "components": null,
        });
        // Automatic updates: a source checkout is never eligible and updates
        // no app; the owner's choice and the run state are read from disk.
        if let Some(dir) = data_dir {
            expected["version"]["automatic"] =
                json!(solstone_core_update::automatic::status(None, &dir));
        }
    }

    #[cfg(not(target_os = "linux"))]
    {
        let version = expected["version"]
            .as_object_mut()
            .expect("frozen system status contains version");
        for field in ["current", "latest"] {
            assert_eq!(
                version.get(field),
                Some(&Value::String("1.0.22".to_owned())),
                "frozen system status contains the v1.0.22 {field} projection"
            );
            version.insert(
                field.to_owned(),
                Value::String(env!("CARGO_PKG_VERSION").to_owned()),
            );
        }
    }
    let capture = expected["capture"]
        .as_object_mut()
        .expect("frozen system status contains capture");
    let observers = capture
        .remove("observers")
        .expect("frozen system status contains observers");
    capture.insert("clients".to_owned(), observers);
    capture.insert("status".to_owned(), Value::String("no_clients".to_owned()));
    capture.insert("unassessed".to_owned(), Value::Array(Vec::new()));
    capture.insert(
        "registry".to_owned(),
        Value::String("registry_empty".to_owned()),
    );
}

/// Permanent documented divergence, introduced 2026-08-24, with no expiry
/// condition: the frozen corpus preserves the deleted reference's per-app
/// `starred` preference, while the native shell has no backing route for it.
/// The corpus CANNOT be regenerated -- its generator needs a runnable
/// reference tree and this wave removes it -- so the fixture is a frozen
/// record and the divergence is absorbed here instead. Because this cannot
/// expire, narrowness is the safeguard: it removes exactly the obsolete key
/// from every frozen app row. Never generalize this into a rule over app
/// fields, and never retire it.
fn apply_permanent_starred_removal_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    let starred_count = apps
        .iter()
        .filter(|app| app.get("starred").is_some_and(Value::is_boolean))
        .count();
    assert_eq!(
        starred_count,
        apps.len(),
        "frozen shell contains boolean starred on every app row"
    );
    for app in apps {
        app.as_object_mut()
            .expect("shell app is an object")
            .remove("starred")
            .expect("frozen shell app contains starred");
    }
}

/// The frozen corpus predates removal of the global shell facet contract.
/// Validate every frozen field before removing it, so the final equality check
/// proves the native shell no longer publishes the contract.
fn apply_permanent_global_facet_contract_removal_divergence(expected: &mut Value) {
    let root = expected.as_object_mut().expect("frozen shell is an object");
    assert!(
        matches!(root.remove("facets"), Some(Value::Array(_))),
        "frozen shell contains an array facets field"
    );
    assert!(
        matches!(
            root.remove("selected_facet"),
            Some(Value::Null | Value::String(_))
        ),
        "frozen shell contains a null or string selected_facet field"
    );
    let apps = root
        .get_mut("apps")
        .and_then(Value::as_array_mut)
        .expect("shell apps are an array");
    for app in apps {
        app.as_object_mut()
            .expect("shell app is an object")
            .remove("facets_enabled")
            .filter(Value::is_boolean)
            .expect("frozen shell app contains boolean facets_enabled");
    }
}

fn strip_permanent_app_metadata_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    for app in apps {
        let object = app.as_object_mut().expect("shell app is an object");
        let name = object
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("<unnamed>")
            .to_owned();

        assert!(
            object.get("pinnable").is_some_and(Value::is_boolean),
            "actual shell app {name} has no boolean pinnable"
        );
        assert!(
            object.get("description").is_some_and(Value::is_string),
            "actual shell app {name} has no string description"
        );
        assert!(
            object.get("source").is_some_and(Value::is_string),
            "actual shell app {name} has no string source"
        );
        match object.get("keywords") {
            Some(Value::Array(keywords)) if keywords.iter().all(Value::is_string) => {}
            _ => panic!("actual shell app {name} has no string-array keywords"),
        }
        match object.get("focus") {
            Some(Value::Null) => assert_eq!(name, "more", "only more may omit focus"),
            Some(Value::Object(focus)) => {
                let group = focus
                    .get("group")
                    .and_then(Value::as_str)
                    .unwrap_or_else(|| panic!("actual shell app {name} has no focus group"));
                assert!(
                    matches!(group, "keeps" | "shape" | "runs"),
                    "actual shell app {name} has invalid focus group {group:?}"
                );
                assert!(
                    focus.get("rank").is_some_and(Value::is_u64),
                    "actual shell app {name} has no non-negative integer focus rank"
                );
            }
            _ => panic!("actual shell app {name} has no focus object or null"),
        }
        match object.get("rail_group") {
            Some(Value::Null) => {}
            Some(Value::String(group)) if group == "management" => {}
            Some(Value::String(group)) => {
                panic!("actual shell app {name} has invalid rail_group {group:?}")
            }
            Some(_) => panic!("actual shell app {name} has no string or null rail_group"),
            None => panic!("actual shell app {name} has no rail_group"),
        }
        assert!(
            object.get("rail_rank").is_some_and(Value::is_u64),
            "actual shell app {name} has no non-negative integer rail_rank"
        );
        if name == "curation" {
            assert_eq!(
                object.get("label").and_then(Value::as_str),
                Some("suggestions"),
                "curation's display label is suggestions"
            );
            object.insert("label".to_owned(), Value::String("curation".to_owned()));
        }
        if name == "health" {
            assert!(
                object
                    .get("label")
                    .and_then(Value::as_str)
                    .is_some_and(|label| !label.is_empty() && label != "health"),
                "health's display label diverged from the frozen corpus slug"
            );
            object.insert("label".to_owned(), Value::String("health".to_owned()));
        }
        if name == "home" {
            assert!(
                object
                    .get("label")
                    .and_then(Value::as_str)
                    .is_some_and(|label| !label.is_empty() && label != "home"),
                "home's display label diverged from the frozen corpus slug"
            );
            object.insert("label".to_owned(), Value::String("home".to_owned()));
        }
        if name != "more" {
            assert!(
                !object
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .is_empty(),
                "actual shell app {name} has an empty description"
            );
        }

        for field in [
            "pinnable",
            "focus",
            "description",
            "source",
            "keywords",
            "rail_group",
            "rail_rank",
        ] {
            object
                .remove(field)
                .unwrap_or_else(|| panic!("validated app metadata {field} exists on {name}"));
        }
    }
}

/// Permanent documented divergence: `more` is served with the shell and is not
/// in the frozen corpus. Remove that one app after its metadata has been
/// validated.
/// The app definitions and settings now ship in the shell's script bundle, and
/// `/api/shell` names the served apps. Rejoin the two as a page does, so the
/// capture compares against what the shell sees.
fn rejoin_permanent_shipped_app_table(actual: &mut Value) {
    let table = serde_json::to_value(solstone_core_convey_shell::registry::shell_registry())
        .expect("app table serializes");
    let object = actual.as_object_mut().expect("shell object");
    let names = object
        .remove("app_names")
        .expect("the live shell names its served apps");
    let apps: Vec<Value> = names
        .as_array()
        .expect("app names are an array")
        .iter()
        .map(|name| {
            table["apps"]
                .as_array()
                .unwrap()
                .iter()
                .find(|app| app["name"] == *name)
                .cloned()
                .unwrap_or_else(|| panic!("{name} is in the shipped table"))
        })
        .collect();
    object.insert("apps".to_owned(), Value::Array(apps));
    object.insert("settings".to_owned(), table["settings"].clone());
}

fn strip_permanent_more_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "more").count(),
        1,
        "the live shell contains exactly one more app"
    );
    apps.retain(|app| app["name"] != "more");
}

/// Permanent documented divergence, introduced 2026-11-09, with no expiry
/// condition: `sources` is served with the shell and is not in the frozen
/// corpus. The corpus cannot be regenerated, so this one added entry is taken
/// out of the live payload after its metadata has been validated. Narrowness
/// is the safeguard: it is keyed to that one name and removes exactly that
/// element. Never generalize this into a rule over app names.
fn strip_permanent_sources_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "sources").count(),
        1,
        "the live shell contains exactly one sources app"
    );
    apps.retain(|app| app["name"] != "sources");
}

/// Permanent documented divergence, introduced 2026-11-17, with no expiry
/// condition: `year` is served with the shell and is not in the frozen
/// corpus. As with `sources`, this is keyed to that one name and removes
/// exactly that element after its metadata has been validated.
fn strip_permanent_year_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "year").count(),
        1,
        "the live shell contains exactly one year app"
    );
    apps.retain(|app| app["name"] != "year");
}

/// Permanent documented divergence, introduced 2026-12-19, with no expiry
/// condition: `memories` is served with the shell and is not in the frozen
/// corpus. As with `sources`, this is keyed to that one name and removes
/// exactly that element after its metadata has been validated.
fn strip_permanent_memories_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "memories").count(),
        1,
        "the live shell contains exactly one memories app"
    );
    apps.retain(|app| app["name"] != "memories");
}

/// Permanent documented divergence, introduced 2026-12-24, with no expiry
/// condition: `memories` took the place of `transcripts`, which the frozen
/// corpus still lists. This removes exactly that element.
fn apply_permanent_transcripts_removal_divergence(expected: &mut Value) {
    let apps = expected["apps"]
        .as_array_mut()
        .expect("corpus apps are an array");
    assert_eq!(
        apps.iter()
            .filter(|app| app["name"] == "transcripts")
            .count(),
        1,
        "the corpus contains exactly one transcripts app"
    );
    apps.retain(|app| app["name"] != "transcripts");
}

/// Permanent documented divergence, introduced 2026-11-25, with no expiry
/// condition: `experiences` is served with the shell and is not in the frozen
/// corpus. As with `year`, this is keyed to that one name and removes
/// exactly that element after its metadata has been validated.
fn strip_permanent_experiences_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter()
            .filter(|app| app["name"] == "experiences")
            .count(),
        1,
        "the live shell contains exactly one experiences app"
    );
    apps.retain(|app| app["name"] != "experiences");
}

/// Permanent documented divergence, introduced 2026-11-26, with no expiry
/// condition: `export` is served with the shell and is not in the frozen
/// corpus. As with `experiences`, this is keyed to that one name and removes
/// exactly that element after its metadata has been validated.
fn strip_permanent_export_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "export").count(),
        1,
        "the live shell contains exactly one export app"
    );
    apps.retain(|app| app["name"] != "export");
}

/// Permanent documented divergence, introduced 2026-12-02, with no expiry
/// condition: `items` is served with the shell and is not in the frozen
/// corpus. As with `export`, this is keyed to that one name and removes
/// exactly that element after its metadata has been validated.
fn strip_permanent_items_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "items").count(),
        1,
        "the live shell contains exactly one items app"
    );
    apps.retain(|app| app["name"] != "items");
}

/// `tiles` is served with the shell when `tiles-dev` is on, as in released
/// journals, and is not in the frozen corpus.
fn strip_tiles_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter().filter(|app| app["name"] == "tiles").count(),
        usize::from(cfg!(feature = "tiles-dev")),
        "the live shell contains the tiles app exactly when it is built in"
    );
    apps.retain(|app| app["name"] != "tiles");
}

/// Permanent documented divergence, introduced 2026-12-13, with no expiry
/// condition: `notifications` is served with the shell and is not in the
/// frozen corpus. As with `items`, this is keyed to that one name and removes
/// exactly that element after its metadata has been validated.
fn strip_permanent_notifications_addition_from_actual(actual: &mut Value) {
    let apps = actual["apps"]
        .as_array_mut()
        .expect("shell apps are an array");
    assert_eq!(
        apps.iter()
            .filter(|app| app["name"] == "notifications")
            .count(),
        1,
        "the live shell contains exactly one notifications app"
    );
    apps.retain(|app| app["name"] != "notifications");
}

fn strip_permanent_pinned_from_actual(actual: &mut Value) {
    let pinned = actual
        .get("pinned")
        .unwrap_or_else(|| panic!("actual shell has no pinned list"));
    assert!(
        pinned
            .as_array()
            .is_some_and(|items| items.iter().all(Value::is_string)),
        "actual shell pinned list must be an array of strings"
    );
    actual
        .as_object_mut()
        .expect("shell object")
        .remove("pinned");
}

fn strip_permanent_pin_offers_seen_from_actual(actual: &mut Value) {
    let seen = actual
        .get("pin_offers_seen")
        .unwrap_or_else(|| panic!("actual shell has no pin_offers_seen list"));
    assert!(
        seen.as_array()
            .is_some_and(|items| items.iter().all(Value::is_string)),
        "actual shell pin_offers_seen list must be an array of strings"
    );
    actual
        .as_object_mut()
        .expect("shell object")
        .remove("pin_offers_seen");
}

fn strip_permanent_portal_language_from_actual(actual: &mut Value) {
    let language = actual
        .get("portal_language")
        .unwrap_or_else(|| panic!("actual shell has no portal_language field"));
    assert!(
        language.is_null() || language.is_string(),
        "actual shell portal_language must be null or a string"
    );
    actual
        .as_object_mut()
        .expect("shell object")
        .remove("portal_language");
}

#[test]
fn permanent_starred_removal_divergence_requires_starred_on_every_app_row() {
    let mut expected = json!({
        "apps": [
            {"name": "home", "starred": false},
            {"name": "search"}
        ]
    });
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            apply_permanent_starred_removal_divergence(&mut expected);
        }))
        .is_err(),
        "missing starred must fail the narrow divergence"
    );
}

#[test]
fn global_facet_contract_divergence_rejects_missing_or_malformed_fields_before_row_removal() {
    let fixture = || {
        json!({
            "facets": [],
            "selected_facet": null,
            "apps": [
                {"name": "home", "facets_enabled": false},
                {"name": "sol", "facets_enabled": true}
            ]
        })
    };
    for name in ["home", "sol"] {
        for value in [None, Some(Value::String("true".to_owned()))] {
            let mut expected = fixture();
            let app = expected["apps"]
                .as_array_mut()
                .expect("apps are an array")
                .iter_mut()
                .find(|app| app["name"] == name)
                .expect("named app exists")
                .as_object_mut()
                .expect("app object");
            match value {
                Some(value) => {
                    app.insert("facets_enabled".to_owned(), value);
                }
                None => {
                    app.remove("facets_enabled");
                }
            }
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    apply_permanent_global_facet_contract_removal_divergence(&mut expected);
                }))
                .is_err(),
                "{name} must be validated before later row removal"
            );
        }
    }
    for (field, malformed) in [
        ("facets", Value::Bool(false)),
        ("selected_facet", Value::Array(Vec::new())),
    ] {
        let mut expected = fixture();
        expected
            .as_object_mut()
            .expect("shell object")
            .insert(field.to_owned(), malformed);
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                apply_permanent_global_facet_contract_removal_divergence(&mut expected);
            }))
            .is_err(),
            "malformed {field} must fail"
        );
    }
}

fn app_metadata(name: &str) -> Value {
    json!({
        "name": name,
        "label": match name {
            "curation" => "suggestions",
            "home" => "today",
            other => other,
        },
        "pinnable": name != "more" && name != "home",
        "focus": if name == "more" {
            Value::Null
        } else {
            json!({"group": "keeps", "rank": 0})
        },
        "description": if name == "more" { "" } else { "shows something" },
        "source": "",
        "keywords": ["one"],
        "rail_group": if name == "import" { json!("management") } else { Value::Null },
        "rail_rank": 0
    })
}

#[test]
fn permanent_app_metadata_strip_requires_valid_fields_on_every_app() {
    let mut actual = json!({
        "apps": [
            app_metadata("home"),
            {
                "name": "body",
                "other_key": "unchanged",
                "label": "body",
                "pinnable": true,
                "focus": {"group": "keeps", "rank": 4},
                "description": "shows something",
                "source": "from somewhere",
                "keywords": ["a", "b"],
                "rail_group": null,
                "rail_rank": 0
            },
            app_metadata("curation")
        ]
    });
    strip_permanent_app_metadata_from_actual(&mut actual);
    assert_eq!(
        actual,
        json!({
            "apps": [
                {"name": "home", "label": "home"},
                {"name": "body", "other_key": "unchanged", "label": "body"},
                {"name": "curation", "label": "curation"}
            ]
        }),
        "metadata stripping preserves all other app keys"
    );

    for (case, mut broken) in [
        (
            "missing field",
            json!({"apps": [{
                "name": "home",
                "label": "today",
                "pinnable": false,
                "focus": {"group": "keeps", "rank": 0},
                "description": "shows something",
                "source": "",
                "keywords": [],
                "rail_group": null
            }]}),
        ),
        (
            "wrong type",
            json!({"apps": [{
                "name": "home",
                "label": "today",
                "pinnable": "no",
                "focus": {"group": "keeps", "rank": 0},
                "description": "shows something",
                "source": "",
                "keywords": [],
                "rail_group": null,
                "rail_rank": 0
            }]}),
        ),
        (
            "unknown group",
            json!({"apps": [{
                "name": "home",
                "label": "today",
                "pinnable": false,
                "focus": {"group": "primary", "rank": 0},
                "description": "shows something",
                "source": "",
                "keywords": [],
                "rail_group": "primary",
                "rail_rank": 0
            }]}),
        ),
        (
            "curation label",
            json!({"apps": [{
                "name": "curation",
                "label": "curation",
                "pinnable": true,
                "focus": {"group": "shape", "rank": 2},
                "description": "shows something",
                "source": "",
                "keywords": [],
                "rail_group": null,
                "rail_rank": 0
            }]}),
        ),
        (
            "home label",
            json!({"apps": [{
                "name": "home",
                "label": "home",
                "pinnable": false,
                "focus": {"group": "keeps", "rank": 0},
                "description": "shows something",
                "source": "",
                "keywords": [],
                "rail_group": null,
                "rail_rank": 0
            }]}),
        ),
        (
            "home empty label",
            json!({"apps": [{
                "name": "home",
                "label": "",
                "pinnable": false,
                "focus": {"group": "keeps", "rank": 0},
                "description": "shows something",
                "source": "",
                "keywords": [],
                "rail_group": null,
                "rail_rank": 0
            }]}),
        ),
    ] {
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                strip_permanent_app_metadata_from_actual(&mut broken);
            }))
            .is_err(),
            "{case} app metadata must fail validation"
        );
    }
}

#[test]
fn strip_permanent_more_addition_requires_exactly_one_more_app() {
    for actual in [
        json!({"apps": []}),
        json!({"apps": [{"name": "more"}, {"name": "more"}]}),
    ] {
        let mut actual = actual;
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                strip_permanent_more_addition_from_actual(&mut actual);
            }))
            .is_err()
        );
    }
    let mut actual = json!({"apps": [{"name": "home"}, {"name": "more"}]});
    strip_permanent_more_addition_from_actual(&mut actual);
    assert_eq!(actual, json!({"apps": [{"name": "home"}]}));
}

#[test]
fn strip_permanent_year_addition_requires_exactly_one_year_app() {
    for actual in [
        json!({"apps": []}),
        json!({"apps": [{"name": "year"}, {"name": "year"}]}),
    ] {
        let mut actual = actual;
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                strip_permanent_year_addition_from_actual(&mut actual);
            }))
            .is_err()
        );
    }
    let mut actual = json!({"apps": [{"name": "transcripts"}, {"name": "year"}]});
    strip_permanent_year_addition_from_actual(&mut actual);
    assert_eq!(actual, json!({"apps": [{"name": "transcripts"}]}));
}

#[test]
fn strip_permanent_sources_addition_requires_exactly_one_sources_app() {
    for actual in [
        json!({"apps": []}),
        json!({"apps": [{"name": "sources"}, {"name": "sources"}]}),
    ] {
        let mut actual = actual;
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                strip_permanent_sources_addition_from_actual(&mut actual);
            }))
            .is_err()
        );
    }
    let mut actual =
        json!({"apps": [{"name": "settings"}, {"name": "sources"}, {"name": "speakers"}]});
    strip_permanent_sources_addition_from_actual(&mut actual);
    assert_eq!(
        actual,
        json!({"apps": [{"name": "settings"}, {"name": "speakers"}]})
    );
}

#[test]
fn strip_permanent_pinned_requires_a_string_array() {
    for actual in [
        json!({}),
        json!({"pinned": [1]}),
        json!({"pinned": "search"}),
    ] {
        let mut actual = actual;
        assert!(
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                strip_permanent_pinned_from_actual(&mut actual);
            }))
            .is_err()
        );
    }
    let mut actual = json!({"pinned": ["search"], "version": "x"});
    strip_permanent_pinned_from_actual(&mut actual);
    assert_eq!(actual, json!({"version": "x"}));
}

fn journal_for_phase(phase: &str) -> TempDir {
    let journal = TempDir::new(phase);
    match phase {
        "unestablished" => {}
        "established" => {
            journal.write_config(br#"{"setup":{"completed_at":1767225600}}"#);
            let principal = journal.0.join("entities/principal");
            fs::create_dir_all(&principal).expect("principal directory creates");
            fs::write(
                principal.join("entity.json"),
                br#"{"id":"principal","name":"Corpus Owner","type":"Person","is_principal":true}"#,
            )
            .expect("principal identity writes");
        }
        "corrupt" => journal.write_config(br#"{"setup":{"completed_at":17672256"#),
        _ => panic!("unknown corpus phase {phase}"),
    }
    journal
}

async fn get(app: axum::Router, path: &str) -> (StatusCode, String, Option<String>, Vec<u8>) {
    let response = app
        .oneshot(
            Request::get(path)
                .body(Body::empty())
                .expect("request builds"),
        )
        .await
        .expect("router responds");
    let status = response.status();
    let content_type = response
        .headers()
        .get("content-type")
        .expect("response content type")
        .to_str()
        .expect("content type is text")
        .to_owned();
    let location = response
        .headers()
        .get("location")
        .map(|value| value.to_str().expect("location is text").to_owned());
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("response body reads")
        .to_vec();
    (status, content_type, location, body)
}

fn normalize(value: &mut Value, journal_root: &str, path: &str) {
    match value {
        Value::Object(object) => {
            for (key, item) in object {
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                normalize(item, journal_root, &next);
            }
        }
        Value::Array(items) => {
            for item in items {
                normalize(item, journal_root, path);
            }
        }
        Value::String(text) => {
            if text.contains(journal_root) {
                *text = text.replace(journal_root, "<JOURNAL_ROOT>");
            } else if text.len() == 8 && text.bytes().all(|byte| byte.is_ascii_digit()) {
                *text = "<TODAY>".to_owned();
            } else if path == "version" && text.as_bytes().first().is_some_and(u8::is_ascii_digit) {
                *text = "<VERSION>".to_owned();
            }
        }
        _ => {}
    }
}

fn normalize_body_root(body: &[u8], journal_root: &str) -> Vec<u8> {
    let needle = journal_root.as_bytes();
    let replacement = b"<JOURNAL_ROOT>";
    let mut normalized = Vec::with_capacity(body.len());
    let mut remaining = body;
    while let Some(index) = remaining
        .windows(needle.len())
        .position(|window| window == needle)
    {
        normalized.extend_from_slice(&remaining[..index]);
        normalized.extend_from_slice(replacement);
        remaining = &remaining[index + needle.len()..];
    }
    normalized.extend_from_slice(remaining);
    normalized
}

#[tokio::test]
async fn corpus_gate_and_converted_surface_match_all_non_deferred_cases() {
    let corpus = corpus();
    let phases = corpus["phases"].as_object().expect("phases are object");
    let mut established_asserted = 0;
    let mut established_deferred = 0;

    for (phase, cases) in phases {
        let journal = journal_for_phase(phase);
        let (_, authorization) = watch::channel(DeviceDoorAuthorization::from(
            AuthorizedClientsRead::Missing,
        ));
        let app = authorized_router(journal.0.clone(), authorization)
            .into_inner()
            .layer(Extension(AccessBasis::Localhost));
        for case in cases.as_array().expect("phase cases are array") {
            let path = case["path"].as_str().expect("case path");
            if phase == "established" && ESTABLISHED_DEFERRED.contains(&path) {
                established_deferred += 1;
                continue;
            }
            if phase == "established" {
                established_asserted += 1;
            }
            let (status, content_type, location, body) = get(app.clone(), path).await;
            assert_eq!(
                status.as_u16(),
                case["status"].as_u64().unwrap() as u16,
                "{phase} {path}"
            );
            assert_eq!(
                content_type,
                solstone_core_convey_shell::assets::served_type(
                    path,
                    status.as_u16(),
                    case["content_type"].as_str().unwrap()
                ),
                "{phase} {path}"
            );
            assert_eq!(
                location.as_deref(),
                case.get("location").and_then(Value::as_str),
                "{phase} {path}"
            );

            if let Some(expected_json) = case.get("json") {
                let mut actual: Value =
                    serde_json::from_slice(&body).expect("JSON response parses");
                let mut expected = expected_json.clone();
                if phase == "established" && path == "/api/shell" {
                    apply_permanent_global_facet_contract_removal_divergence(&mut expected);
                    apply_permanent_devices_shell_divergence(&mut expected);
                    apply_permanent_reflections_drop_divergence(&mut expected);
                    apply_permanent_tokens_removal_divergence(&mut expected);
                    apply_permanent_sol_removal_divergence(&mut expected);
                    apply_permanent_chat_removal_divergence(&mut expected);
                    apply_permanent_news_removal_divergence(&mut expected);
                    apply_permanent_support_background_removal_divergence(&mut expected);
                    apply_permanent_starred_removal_divergence(&mut expected);
                    rejoin_permanent_shipped_app_table(&mut actual);
                    strip_permanent_app_metadata_from_actual(&mut actual);
                    strip_permanent_map_addition_from_actual(&mut actual);
                    strip_permanent_more_addition_from_actual(&mut actual);
                    strip_permanent_sources_addition_from_actual(&mut actual);
                    strip_permanent_year_addition_from_actual(&mut actual);
                    strip_permanent_memories_addition_from_actual(&mut actual);
                    apply_permanent_transcripts_removal_divergence(&mut expected);
                    strip_permanent_experiences_addition_from_actual(&mut actual);
                    strip_permanent_export_addition_from_actual(&mut actual);
                    strip_permanent_items_addition_from_actual(&mut actual);
                    strip_tiles_addition_from_actual(&mut actual);
                    strip_permanent_notifications_addition_from_actual(&mut actual);
                    strip_permanent_pinned_from_actual(&mut actual);
                    strip_permanent_pin_offers_seen_from_actual(&mut actual);
                    strip_permanent_portal_language_from_actual(&mut actual);
                    actual.as_object_mut().unwrap().remove("clock");
                }
                if phase == "established" && path == "/api/system/status" {
                    apply_client_capture_projection_rename(&mut expected);
                    strip_permanent_status_capabilities_addition_from_actual(&mut actual);
                    strip_permanent_status_security_addition_from_actual(&mut actual);
                    strip_permanent_status_sources_rev_addition_from_actual(&mut actual);
                    strip_permanent_status_integrity_addition_from_actual(&mut actual);
                    strip_tiles_status_addition_from_actual(&mut actual);
                }
                if phase == "established" && path == "/app/speakers/api/quality" {
                    strip_permanent_speakers_quality_attribution_states_addition_from_actual(
                        &mut actual,
                    );
                }
                if phase == "established" && path == "/app/speakers/api/state" {
                    // The corpus checks the state contract, not the evolving
                    // product copy, as the speakers corpus does.
                    assert!(
                        actual["speaker_copy"]
                            .as_object()
                            .is_some_and(|copy| !copy.is_empty()),
                        "speakers state carries its copy"
                    );
                    actual.as_object_mut().unwrap().remove("speaker_copy");
                    expected.as_object_mut().unwrap().remove("speaker_copy");
                }
                normalize(&mut actual, &journal.0.display().to_string(), "");
                normalize(&mut expected, &journal.0.display().to_string(), "");
                assert_eq!(actual, expected, "{phase} {path}");
            } else {
                let body = if case.get("body_normalized").is_some() {
                    normalize_body_root(&body, &journal.0.display().to_string())
                } else {
                    body
                };
                // A record with no `body_sha256` is deliberately not body-asserted: served
                // frontend assets (html/js/css) carry status, content type and disposition
                // only. See the corpus_maintenance note in the fixture.
                if let Some(recorded) = case.get("body_sha256").and_then(Value::as_str) {
                    let digest = format!("{:x}", Sha256::digest(&body));
                    assert_eq!(digest, recorded, "{phase} {path}");
                }
            }
        }
    }

    assert_eq!(
        established_asserted, 18,
        "all 18 established probes are asserted"
    );
    assert_eq!(established_deferred, 0);
}

#[tokio::test]
async fn shell_api_clock_is_fresh_per_request_without_rebuilding_router() {
    let journal = journal_for_phase("established");
    let (_, authorization) = watch::channel(DeviceDoorAuthorization::from(
        AuthorizedClientsRead::Missing,
    ));
    let app = authorized_router(journal.0.clone(), authorization)
        .into_inner()
        .layer(Extension(AccessBasis::Localhost));

    for (region, first) in [("ES", 1), ("EG", 6), ("MV", 5), ("US", 0)] {
        let config = json!({
            "setup": {"completed_at": 1767225600},
            "identity": {"timezone": "Asia/Tokyo", "region": region}
        });
        journal.write_config(config.to_string().as_bytes());
        let (status, _, _, body) = get(app.clone(), "/api/shell").await;
        assert_eq!(status, StatusCode::OK);
        let shell: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(shell["clock"]["week_start"], first, "{region}");
    }

    // 1. Asia/Tokyo -> Tokyo
    journal.write_config(
        br#"{"setup":{"completed_at":1767225600},"identity":{"timezone":"Asia/Tokyo"}}"#,
    );
    let (status, _, _, body) = get(app.clone(), "/api/shell").await;
    assert_eq!(status, StatusCode::OK);
    let shell1: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(shell1["clock"]["tz"], "Asia/Tokyo");
    assert_eq!(shell1["clock"]["label"], "Tokyo");

    // 2. UTC -> UTC
    journal.write_config(br#"{"setup":{"completed_at":1767225600},"identity":{"timezone":"UTC"}}"#);
    let (status, _, _, body) = get(app.clone(), "/api/shell").await;
    assert_eq!(status, StatusCode::OK);
    let shell2: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(shell2["clock"]["tz"], "UTC");
    assert_eq!(shell2["clock"]["label"], "UTC");

    // 3. Etc/GMT-9 -> UTC+9
    journal.write_config(
        br#"{"setup":{"completed_at":1767225600},"identity":{"timezone":"Etc/GMT-9"}}"#,
    );
    let (status, _, _, body) = get(app.clone(), "/api/shell").await;
    assert_eq!(status, StatusCode::OK);
    let shell3: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(shell3["clock"]["tz"], "Etc/GMT-9");
    assert_eq!(shell3["clock"]["label"], "UTC+9");

    // Assert second differs from first without rebuilding the router
    assert_ne!(shell1["clock"], shell2["clock"]);

    // 4. A zone on a different date from this computer's -> that zone's today
    let before = jiff::Timestamp::now();
    let host_day = before
        .to_zoned_datetime(solstone_core_journal_config::host_zone())
        .date();
    let zone = ["Pacific/Kiritimati", "Etc/GMT+12"]
        .into_iter()
        .map(|name| solstone_core_time::zone(name).expect("zone"))
        .find(|zone| before.to_zoned_datetime(zone.clone()).date() != host_day)
        .expect("UTC+14 and UTC-12 never share a date");
    journal.write_config(
        format!(
            r#"{{"setup":{{"completed_at":1767225600}},"identity":{{"timezone":"{}"}}}}"#,
            zone.iana_name().expect("named zone")
        )
        .as_bytes(),
    );
    let (status, _, _, body) = get(app.clone(), "/api/shell").await;
    let after = jiff::Timestamp::now();
    assert_eq!(status, StatusCode::OK);
    let shell4: Value = serde_json::from_slice(&body).expect("json");
    let today = shell4["clock"]["today"].as_str().expect("today");
    assert!(
        [before, after].iter().any(|instant| instant
            .to_zoned_datetime(zone.clone())
            .strftime("%Y%m%d")
            .to_string()
            == today),
        "{today}"
    );
}

#[tokio::test]
async fn speakers_state_uses_the_owner_zone_today_semantics() {
    let journal = journal_for_phase("established");
    let (_, _, _, body) = get(router(journal.0.clone()), "/app/speakers/api/state").await;
    let state: Value = serde_json::from_slice(&body).expect("speakers state parses");
    let zone = solstone_core_journal_config::owner_zone(&journal.0);
    assert_eq!(
        state["today"],
        Value::String(
            jiff::Timestamp::now()
                .to_zoned_datetime(zone)
                .strftime("%Y%m%d")
                .to_string()
        )
    );
}

#[tokio::test]
async fn registry_contract_is_stable() {
    let journal = journal_for_phase("established");
    let (_, _, _, shell_body) = get(router(journal.0.clone()), "/api/shell").await;
    let shell: Value = serde_json::from_slice(&shell_body).expect("shell parses");
    assert!(shell.get("chat_bar").is_none());
    // `/api/shell` names the served apps; their definitions ship with the code.
    let names = shell["app_names"].as_array().expect("app names");
    assert_eq!(names.len(), 24 + usize::from(cfg!(feature = "tiles-dev")));
    // The archive is hidden until its setting says otherwise.
    let apps: Vec<_> = solstone_core_convey_shell::registry::shell_payload()
        .apps
        .into_iter()
        .filter(|app| app.name != "archive")
        .collect();
    assert_eq!(
        names
            .iter()
            .map(|name| name.as_str().unwrap())
            .collect::<Vec<_>>(),
        apps.iter().map(|app| app.name).collect::<Vec<_>>()
    );
    for app in &apps {
        let encoded = serde_json::to_value(app).unwrap();
        assert_eq!(encoded.as_object().unwrap().len(), 15);
        assert!(encoded["icon_svg"].is_string());
    }
    assert!(apps.iter().all(|app| app.background_url.is_none()));
}

#[tokio::test]
async fn sol_cut_uses_unknown_app_404_across_methods_without_session_gate_change() {
    let journal = journal_for_phase("established");
    let app = router(journal.0.clone());
    let mut first_404_body = None;
    for path in ["/app/sol", "/app/sol/", "/app/sol/background"] {
        let (status, content_type, location, body) = get(app.clone(), path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(content_type, "text/html; charset=utf-8", "{path}");
        assert!(location.is_none(), "{path}");
        if let Some(expected) = &first_404_body {
            assert_eq!(&body, expected, "{path}");
        } else {
            first_404_body = Some(body);
        }
    }

    for path in ["/app/sol/api/set-owner", "/app/sol/api/sol-init"] {
        let response = app
            .clone()
            .oneshot(
                Request::post(path)
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
        assert!(response.headers().get("location").is_none(), "{path}");
    }

    for phase in ["unestablished", "corrupt"] {
        let journal = journal_for_phase(phase);
        let app = router(journal.0.clone());
        let (status, _content_type, location, _body) = get(app.clone(), "/app/sol/").await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{phase}");
        assert!(location.is_none(), "{phase}");

        let response = app
            .oneshot(
                Request::post("/app/sol/api/set-owner")
                    .body(Body::empty())
                    .expect("request builds"),
            )
            .await
            .expect("router responds");
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{phase}");
        assert!(response.headers().get("location").is_none(), "{phase}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn unestablished_loopback_serves_the_init_wizard() {
    let journal = journal_for_phase("unestablished");
    let handle = serve(ConveyServeOptions {
        journal_root: journal.0.clone(),
        loopback_port: 0,
        door_port: 0,
        handshake_timeout: Duration::from_secs(2),
        stream_stall_timeout: Duration::from_secs(2),
        router: router(journal.0.clone()),
        carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
        handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
    })
    .await
    .expect("loopback serve");
    let port = handle.loopback_ipv4_addr().port();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("read timeout");
    stream
        .write_all(b"GET /init HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .expect("write");
    let mut body = String::new();
    stream.read_to_string(&mut body).expect("read");
    handle.shutdown();
    assert!(
        body.starts_with("HTTP/1.1 200"),
        "expected 200 from /init, got:\n{body}"
    );
    assert!(
        body.contains("/init/api/action"),
        "expected wizard HTML, got:\n{body}"
    );
}

#[tokio::test]
async fn sse_is_gated_and_exposes_a_heartbeat_after_establishment() {
    let unestablished = journal_for_phase("unestablished");
    let (status, _, location, _) = get(router(unestablished.0.clone()), "/sse/events").await;
    assert_eq!(status, StatusCode::FOUND);
    assert_eq!(location.as_deref(), Some("/init"));

    let established = journal_for_phase("established");
    let response = router(established.0.clone())
        .oneshot(Request::get("/sse/events").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.headers()["content-type"], "text/event-stream");
    // The live stream depends on the journal and the moment, so nothing stores it.
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert_eq!(response.headers()["x-accel-buffering"], "no");
}

#[cfg(unix)]
mod live_sse {
    use super::*;
    use futures_util::StreamExt;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{UnixListener, UnixStream};
    use tokio::time::{Duration, timeout};

    async fn frame(body: &mut axum::body::BodyDataStream) -> String {
        let bytes = timeout(Duration::from_secs(3), body.next())
            .await
            .expect("SSE must make progress")
            .expect("SSE remains open")
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    async fn until(body: &mut axum::body::BodyDataStream, needle: &str) -> String {
        timeout(Duration::from_secs(4), async {
            loop {
                let frame = frame(body).await;
                if frame.contains(needle) {
                    return frame;
                }
            }
        })
        .await
        .expect("expected SSE frame")
    }

    async fn open() -> (
        TempDir,
        UnixListener,
        UnixStream,
        axum::body::BodyDataStream,
    ) {
        let journal = journal_for_phase("established");
        std::fs::create_dir_all(journal.0.join("health")).unwrap();
        let listener = UnixListener::bind(journal.0.join("health/callosum.sock")).unwrap();
        let response = router(journal.0.clone())
            .oneshot(Request::get("/sse/events").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let mut body = response.into_body().into_data_stream();
        let (socket, _) = timeout(Duration::from_secs(3), listener.accept())
            .await
            .unwrap()
            .unwrap();
        assert!(
            until(&mut body, "\"connected\"")
                .await
                .starts_with("event: continuity\n")
        );
        (journal, listener, socket, body)
    }

    #[tokio::test]
    async fn envelopes_reach_the_browser_and_body_drop_closes_the_socket() {
        let (_journal, _listener, mut socket, mut body) = open().await;
        let envelope = serde_json::json!({"tract":"supervisor", "event":"status", "ts":123,
            "services":[{"name":"sense"}], "extension":{"line":"one\ntwo"}});
        socket
            .write_all(format!("{envelope}\n").as_bytes())
            .await
            .unwrap();
        let data = until(&mut body, "\"supervisor\"").await;
        assert!(!data.contains("event: continuity"));
        let payload = data.strip_prefix("data: ").unwrap().trim();
        assert_eq!(serde_json::from_str::<Value>(payload).unwrap(), envelope);
        drop(body);
        let mut byte = [0];
        assert_eq!(
            timeout(Duration::from_secs(3), socket.read(&mut byte))
                .await
                .unwrap()
                .unwrap(),
            0
        );
    }

    #[tokio::test]
    async fn broker_disconnect_is_visible_before_fresh_reconnected_data() {
        let (_journal, listener, socket, mut body) = open().await;
        drop(socket);
        let gap = until(&mut body, "\"gapped\"").await;
        assert!(gap.starts_with("event: continuity\n"));
        let (mut replacement, _) = timeout(Duration::from_secs(3), listener.accept())
            .await
            .unwrap()
            .unwrap();
        until(&mut body, "\"connected\"").await;
        replacement
            .write_all(b"{\"tract\":\"cortex\",\"event\":\"status\",\"running_uses\":1}\n")
            .await
            .unwrap();
        assert!(
            until(&mut body, "\"cortex\"")
                .await
                .contains("\"running_uses\":1")
        );
    }

    #[tokio::test]
    async fn malformed_frame_reports_gap_and_never_becomes_browser_data() {
        let (_journal, _listener, mut socket, mut body) = open().await;
        socket.write_all(b"this is not json\n").await.unwrap();
        until(&mut body, "\"gapped\"").await;
        until(&mut body, "\"connected\"").await;
        socket
            .write_all(b"{\"tract\":\"observe\",\"event\":\"status\"}\n")
            .await
            .unwrap();
        assert!(until(&mut body, "\"observe\"").await.starts_with("data: "));
    }
}
