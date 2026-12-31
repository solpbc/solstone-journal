// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether the paired-device door listens on the local network or only on
//! this computer.
//!
//! Windows lets only an administrator allow an app to take connections from
//! the network, and it asks the moment a program first listens on one. So on
//! Windows the door listens only on this computer until the owner chooses
//! something that needs the network: pairing a device over the network, or the
//! LAN agent door. Same-computer pairing and the relay
//! both reach the door over loopback, so neither needs the network.
//!
//! The choice is `pairing.local_network` in `config/journal.json`. Without one,
//! macOS and Linux keep listening on the network, as they always have. On
//! Windows a journal that already reached past this computer — a device paired
//! from elsewhere, or the LAN agent door on — keeps the network, and the
//! carried-over answer is saved the first time the door starts, so nothing
//! flips later when the ledger changes.
//!
//! The LAN agent door also needs the door open, so while it is on the door
//! counts as open too, whatever is saved;
//! a watcher rebinds the door when either changes.
//!
//! Status is readable from paired devices too. The writes sit on the loopback
//! listener alone: opening the network raises a prompt on this computer's
//! screen, so a paired device cannot ask for it.

use crate::window_catalog;
use solstone_core_convey_http::coalesce::ResponseLocale;
use std::path::Path;
use std::sync::Arc;

use axum::extract::Extension;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{Value, json};
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
pub(crate) use solstone_core_sol_link::local_network::{
    CONFIG_KEY, LocalNetworkState, lan_door_on, platform_default_open, resolve, resolve_choice,
    with_agents_on_network,
};
#[cfg(test)]
pub(crate) use solstone_core_sol_link::local_network::{
    LocalNetworkSource, resolve_with, saved_choice,
};

use crate::door::DoorLifecycle;
use crate::network::{NETWORK_ROUTE_PREFIXES, refusal};

/// Resolve for a door start, saving a Windows answer the first time so a later
/// ledger change cannot flip it. A failed save still returns the answer.
pub(crate) fn resolve_for_door(journal_root: &Path) -> LocalNetworkState {
    resolve_for_door_with(journal_root, platform_default_open())
}

fn resolve_for_door_with(journal_root: &Path, default_open: bool) -> LocalNetworkState {
    let choice = resolve_choice(journal_root, default_open);
    if choice.source != solstone_core_sol_link::local_network::LocalNetworkSource::Saved
        && !default_open
        && let Err(error) = save(journal_root, choice.open)
    {
        log::warn!("paired-device door could not save its local-network answer: {error}");
    }
    with_agents_on_network(journal_root, choice)
}

/// Save the owner's choice. Returns whether the saved value changed.
pub(crate) fn save(
    journal_root: &Path,
    open: bool,
) -> Result<bool, solstone_core_journal_config_write::ConfigMutationError> {
    save_recording_previous(journal_root, open).map(|(changed, _)| changed)
}

fn save_recording_previous(
    journal_root: &Path,
    open: bool,
) -> Result<(bool, Option<bool>), solstone_core_journal_config_write::ConfigMutationError> {
    mutate_journal_config(journal_root, Default::default(), |config| {
        let previous = config
            .get("pairing")
            .and_then(Value::as_object)
            .and_then(|pairing| pairing.get(CONFIG_KEY))
            .and_then(Value::as_bool);
        let changed = previous != Some(open);
        if changed {
            if !config.get("pairing").is_some_and(Value::is_object) {
                config.insert("pairing".to_owned(), Value::Object(Default::default()));
            }
            config
                .get_mut("pairing")
                .and_then(Value::as_object_mut)
                .expect("pairing object inserted")
                .insert(CONFIG_KEY.to_owned(), Value::Bool(open));
        }
        JournalConfigMutation {
            changed,
            value: (changed, previous),
        }
    })
    .map(|transaction| transaction.value)
}

fn restore_saved_choice(
    journal_root: &Path,
    previous: Option<bool>,
) -> Result<(), solstone_core_journal_config_write::ConfigMutationError> {
    mutate_journal_config(journal_root, Default::default(), |config| {
        let changed = match previous {
            Some(open) => {
                let current = config
                    .get("pairing")
                    .and_then(Value::as_object)
                    .and_then(|pairing| pairing.get(CONFIG_KEY))
                    .and_then(Value::as_bool);
                let changed = current != Some(open);
                if changed {
                    if !config.get("pairing").is_some_and(Value::is_object) {
                        config.insert("pairing".to_owned(), Value::Object(Default::default()));
                    }
                    config
                        .get_mut("pairing")
                        .and_then(Value::as_object_mut)
                        .expect("pairing object inserted")
                        .insert(CONFIG_KEY.to_owned(), Value::Bool(open));
                }
                changed
            }
            None => {
                let removed = config
                    .get_mut("pairing")
                    .and_then(Value::as_object_mut)
                    .and_then(|pairing| pairing.remove(CONFIG_KEY))
                    .is_some();
                if config
                    .get("pairing")
                    .and_then(Value::as_object)
                    .is_some_and(serde_json::Map::is_empty)
                {
                    config.remove("pairing");
                }
                removed
            }
        };
        JournalConfigMutation { changed, value: () }
    })
    .map(|_| ())
}

/// Read-only routes shared by the owner listener and the paired-device door.
/// The door installs these before its authorization and pairing-confinement gates.
pub(crate) fn status_routes() -> Router {
    let mut router = Router::new();
    for prefix in NETWORK_ROUTE_PREFIXES {
        router = router.route(&format!("{prefix}/api/local-network"), get(door_status));
    }
    router
}

/// Loopback-only routes, on both network prefixes.
pub(crate) fn routes(door: Arc<DoorLifecycle>) -> Router {
    let mut router = Router::new();
    for prefix in NETWORK_ROUTE_PREFIXES {
        router = router
            .route(&format!("{prefix}/api/local-network"), get(status))
            .route(&format!("{prefix}/local-network/open"), post(open))
            .route(&format!("{prefix}/local-network/close"), post(close));
    }
    crate::form_body_guard::apply_layer(router.layer(Extension(door)))
}

fn resolved_locale(
    locale: Option<axum::Extension<ResponseLocale>>,
    headers: &HeaderMap,
) -> &'static str {
    locale
        .map(|Extension(value)| value.0)
        .unwrap_or_else(|| window_catalog::request_locale(headers))
}

async fn door_status(
    locale: Option<axum::Extension<ResponseLocale>>,
    headers: HeaderMap,
    Extension(door): Extension<std::sync::Weak<DoorLifecycle>>,
) -> Response {
    let locale = resolved_locale(locale, &headers);
    match door.upgrade() {
        Some(door) => {
            let mut body = status_body(&door, None).await;
            body["can_change"] = Value::Bool(false);
            Json(body).into_response()
        }
        None => refusal(
            "service_unavailable",
            &window_catalog::text(
                locale,
                "journal.window.network.error.the.journal.is.stopping",
            ),
            StatusCode::SERVICE_UNAVAILABLE,
        ),
    }
}

async fn status(Extension(door): Extension<Arc<DoorLifecycle>>) -> Response {
    Json(status_body(&door, None).await).into_response()
}

async fn open(
    locale: Option<axum::Extension<ResponseLocale>>,
    headers: HeaderMap,
    Extension(door): Extension<Arc<DoorLifecycle>>,
) -> Response {
    let locale = resolved_locale(locale, &headers);
    set_and_rebind(locale, &door, true).await
}

async fn close(
    locale: Option<axum::Extension<ResponseLocale>>,
    headers: HeaderMap,
    Extension(door): Extension<Arc<DoorLifecycle>>,
) -> Response {
    let locale = resolved_locale(locale, &headers);
    set_and_rebind(locale, &door, false).await
}

/// How often the door rechecks the choice and agents on your network. The
/// agents app turns that switch on by writing the config, not through here.
pub(crate) const WATCH_INTERVAL: std::time::Duration = std::time::Duration::from_secs(2);

/// Rebind the door whenever the effective choice and the live bind disagree.
pub(crate) async fn watch(door: Arc<DoorLifecycle>) {
    loop {
        tokio::time::sleep(WATCH_INTERVAL).await;
        if door.is_stopped() {
            return;
        }
        let _ = watch_step(&door).await;
    }
}

/// Run one watcher check. Skips when an explicit change is in flight and never
/// rebinds a `BindFailed` or withheld door on a timer, so an occupied port
/// cannot spin in a background retry loop.
async fn watch_step(door: &DoorLifecycle) -> bool {
    let Ok(_change) = door.try_lock_local_network_change() else {
        return false;
    };
    let want = resolve(door.journal_root()).open;
    if door.listening_on_network().is_some_and(|have| have != want) {
        return door.rebind().await;
    }
    false
}

async fn set_and_rebind(locale: &str, door: &DoorLifecycle, open: bool) -> Response {
    let _change = door.lock_local_network_change().await;
    let was_listening = door.listening_on_network();
    let (mut changed, previous_saved) = match save_recording_previous(door.journal_root(), open) {
        Ok(saved) => saved,
        Err(error) => {
            log::warn!("local-network choice was not saved: {error}");
            return refusal(
                "service_operation_failed",
                &window_catalog::text(
                    locale,
                    "journal.window.network.error.the.choice.couldn.t.be.saved.nothing.changed",
                ),
                StatusCode::INTERNAL_SERVER_ERROR,
            );
        }
    };
    let want = resolve(door.journal_root()).open;
    // Closing is saved, but agents on your network keeps the door open until
    // the owner turns that off in agents. Never rebind a BindFailed door to
    // the network on a close request.
    if !open && want {
        if door.listening_on_network().is_some_and(|have| have != want) {
            door.rebind().await;
        }
        let mut body = status_body(door, Some(changed)).await;
        body["reason_code"] = Value::String("agents_on_network".to_owned());
        body["detail"] = Value::String(window_catalog::text(
            locale,
            "journal.window.network.local.network.agents.on",
        ));
        return (StatusCode::CONFLICT, Json(body)).into_response();
    }
    let should_rebind =
        door.bind_failed() || door.listening_on_network().is_some_and(|have| have != want);
    let mut rebind_failed = false;
    if should_rebind && !door.rebind().await {
        rebind_failed = true;
        // Only roll back a failed open: never re-open the network door after
        // an explicit close failed to bind loopback.
        if open {
            if changed {
                match restore_saved_choice(door.journal_root(), previous_saved) {
                    Ok(()) => changed = false,
                    Err(error) => {
                        log::warn!(
                            "local-network choice could not be rolled back after bind failure: {error}"
                        );
                    }
                }
            }
            if was_listening == Some(false)
                && door.listening_on_network() != Some(false)
                && !door.is_stopped()
                && !resolve(door.journal_root()).open
            {
                door.rebind().await;
            }
        }
    }
    let body = status_body(door, Some(changed)).await;
    // A withheld door (setup not finished) just keeps the choice for its first
    // start; any requested rebind that did not succeed, or a door still in
    // BindFailed, is a failure here.
    if rebind_failed || door.bind_failed() {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response();
    }
    Json(body).into_response()
}

async fn status_body(door: &DoorLifecycle, changed: Option<bool>) -> Value {
    let state = resolve(door.journal_root());
    let bound = door.bound_addr();
    let listening_on = match bound {
        Some(address) if address.ip().is_loopback() => "this_pc",
        Some(_) => "local_network",
        None => "not_listening",
    };
    let mut body = json!({
        "open": state.open,
        "can_change": true,
        "source": state.source.as_wire(),
        "listening_on": listening_on,
        "bind_failed": door.bind_failed(),
        "port": bound.map(|address| address.port()),
        "windows_asks": cfg!(windows),
        "host_capabilities": solstone_core_system::owner_host::capabilities(),
        "agents_on_network": lan_door_on(door.journal_root()),
        "windows_firewall_blocked": if listening_on == "local_network" {
            crate::windows_firewall::app_blocked().await
        } else {
            None
        },
    });
    if let Some(changed) = changed {
        body["changed"] = Value::Bool(changed);
    }
    body
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;

    struct Temp(std::path::PathBuf);

    impl Temp {
        fn new() -> Self {
            // Tests run in parallel threads of one process, and the clock alone
            // can hand two of them the same tick, so a counter keeps each
            // journal its own.
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "local-network-{}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("clock")
                    .as_nanos()
            ));
            fs::create_dir_all(path.join("config")).expect("config dir");
            fs::create_dir_all(path.join("link")).expect("link dir");
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
        fn config(&self, value: Value) {
            fs::write(self.0.join("config/journal.json"), value.to_string()).expect("config");
        }
        fn clients(&self, value: Value) {
            fs::write(
                self.0.join("link/authorized_clients.json"),
                value.to_string(),
            )
            .expect("clients");
        }
        fn saved(&self) -> Option<bool> {
            saved_choice(&self.0)
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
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
    fn unix_default_keeps_the_network_and_saves_nothing() {
        let journal = Temp::new();
        journal.config(json!({"setup": {"completed_at": 1}}));
        let state = resolve_for_door_with(journal.path(), true);
        assert_eq!(
            state,
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::Default
            }
        );
        assert_eq!(journal.saved(), None);
    }

    #[test]
    fn windows_default_is_this_computer_and_is_saved() {
        let journal = Temp::new();
        journal.config(json!({"setup": {"completed_at": 1}}));
        journal.clients(json!([client("a", Some("home"))]));
        let state = resolve_for_door_with(journal.path(), false);
        assert_eq!(
            state,
            LocalNetworkState {
                open: false,
                source: LocalNetworkSource::Default
            }
        );
        assert_eq!(journal.saved(), Some(false));
        // Pairing a device from elsewhere later does not flip a saved answer.
        journal.clients(json!([client("a", Some("home")), client("b", None)]));
        assert!(!resolve_with(journal.path(), false).open);
    }

    #[test]
    fn windows_device_paired_from_elsewhere_carries_the_network_over() {
        let journal = Temp::new();
        journal.config(json!({"setup": {"completed_at": 1}}));
        journal.clients(json!([client("a", Some("home")), client("b", None)]));
        let state = resolve_for_door_with(journal.path(), false);
        assert_eq!(
            state,
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::CarriedOver
            }
        );
        assert_eq!(journal.saved(), Some(true));
        assert_eq!(
            resolve_with(journal.path(), false).source,
            LocalNetworkSource::Saved
        );
    }

    #[test]
    fn agents_on_your_network_keeps_a_closed_door_open_without_saving_it() {
        let journal = Temp::new();
        journal.config(json!({"setup": {"completed_at": 1}, "pairing": {"local_network": false}, "mcp_endpoint": {"lan_door": true}}));
        assert_eq!(
            resolve_for_door_with(journal.path(), false),
            LocalNetworkState {
                open: true,
                source: LocalNetworkSource::AgentsOnNetwork
            }
        );
        assert_eq!(journal.saved(), Some(false));
        journal.config(json!({"setup": {"completed_at": 1}, "pairing": {"local_network": false}, "mcp_endpoint": {"lan_door": false}}));
        assert!(!resolve_with(journal.path(), false).open);
    }

    #[test]
    fn windows_lan_agent_door_carries_the_network_over() {
        let journal = Temp::new();
        journal.config(json!({"setup": {"completed_at": 1}, "mcp_endpoint": {"lan_door": true}}));
        assert_eq!(
            resolve_with(journal.path(), false).source,
            LocalNetworkSource::CarriedOver
        );
    }

    #[test]
    fn windows_unreadable_ledger_never_cuts_an_owner_off() {
        let journal = Temp::new();
        journal.config(json!({"setup": {"completed_at": 1}}));
        fs::write(journal.path().join("link/authorized_clients.json"), "{").expect("bad ledger");
        assert!(resolve_with(journal.path(), false).open);
    }

    #[test]
    fn a_fresh_journal_listens_on_this_computer_only_on_windows() {
        let journal = Temp::new();
        journal.config(json!({"setup": {"completed_at": 1}}));
        assert_eq!(resolve(journal.path()).open, !cfg!(windows));
    }

    #[test]
    fn a_saved_choice_wins_on_every_platform() {
        let journal = Temp::new();
        journal.config(json!({"pairing": {"local_network": false}}));
        assert!(!resolve_with(journal.path(), true).open);
        journal.config(json!({"pairing": {"local_network": true}}));
        assert!(resolve_with(journal.path(), false).open);
    }

    #[test]
    fn save_reports_change_and_keeps_other_pairing_keys() {
        let journal = Temp::new();
        journal.config(json!({"pairing": {"direct_port": 7657}}));
        assert!(save(journal.path(), true).expect("save"));
        assert!(!save(journal.path(), true).expect("save again"));
        let written: Value = serde_json::from_slice(
            &fs::read(journal.path().join("config/journal.json")).expect("read"),
        )
        .expect("json");
        assert_eq!(written["pairing"]["direct_port"], 7657);
        assert_eq!(written["pairing"]["local_network"], true);
    }

    #[test]
    fn restore_saved_choice_restores_bool_or_removes_key_preserving_siblings() {
        let journal = Temp::new();
        journal.config(json!({"pairing": {"direct_port": 7657}}));
        let (changed, previous) = save_recording_previous(journal.path(), true).expect("save");
        assert!(changed);
        assert_eq!(previous, None);
        restore_saved_choice(journal.path(), previous).expect("restore none with sibling");
        let written: Value = serde_json::from_slice(
            &fs::read(journal.path().join("config/journal.json")).expect("read"),
        )
        .expect("json");
        assert_eq!(written["pairing"]["direct_port"], 7657);
        assert!(written["pairing"].get(CONFIG_KEY).is_none());

        let bare = Temp::new();
        bare.config(json!({"setup": {"completed_at": 1}}));
        let (changed, previous) = save_recording_previous(bare.path(), true).expect("save");
        assert!(changed);
        assert_eq!(previous, None);
        restore_saved_choice(bare.path(), previous).expect("restore none removing empty pairing");
        let written: Value = serde_json::from_slice(
            &fs::read(bare.path().join("config/journal.json")).expect("read"),
        )
        .expect("json");
        assert!(written.get("pairing").is_none());

        let saved_false = Temp::new();
        saved_false.config(json!({"pairing": {"local_network": false}}));
        let (changed, previous) = save_recording_previous(saved_false.path(), true).expect("save");
        assert!(changed);
        assert_eq!(previous, Some(false));
        restore_saved_choice(saved_false.path(), previous).expect("restore false");
        assert_eq!(saved_false.saved(), Some(false));
    }

    #[tokio::test]
    async fn door_status_resolves_locale_from_headers_without_cache_middleware() {
        use axum::body::{Body, to_bytes};
        use axum::http::Request;
        use tower::ServiceExt;

        let weak = std::sync::Weak::<DoorLifecycle>::new();
        let app = status_routes().layer(Extension(weak));
        let response = app
            .oneshot(
                Request::get("/app/network/api/local-network")
                    .header("x-solstone-locale", "en-XA")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        let expected_locale = window_catalog::packaged_locale(Some("en-XA"));
        assert_eq!(
            body["detail"],
            window_catalog::text(
                expected_locale,
                "journal.window.network.error.the.journal.is.stopping",
            )
        );
    }

    #[cfg(all(test, feature = "full-tests"))]
    mod lifecycle_tests {
        use std::net::{Ipv4Addr, TcpListener};
        use std::sync::atomic::AtomicU64;
        use std::time::Duration;

        use axum::body::{Body, to_bytes};
        use axum::http::{Method, Request};
        use solstone_core_sol_link::DeviceDoorAuthorization;
        use solstone_core_sol_link::ca::{generate_ca, jid_from_spki};
        use solstone_core_sol_link::ledger::AuthorizedClientsRead;
        use tokio::sync::watch;
        use tower::ServiceExt;

        use super::*;
        use crate::door::DoorStartOptions;
        use crate::relay_admission::RelayAdmissionRegistry;

        fn setup_journal_with_ca(config: Value) -> tempfile::TempDir {
            let journal = tempfile::TempDir::new_in(std::env::temp_dir()).expect("journal creates");
            let root = journal.path();
            let ca = generate_ca().expect("CA");
            fs::create_dir_all(root.join("link/ca")).expect("CA directory");
            fs::write(root.join("link/ca/cert.pem"), ca.certificate_pem()).expect("CA cert");
            fs::write(root.join("link/ca/private.pem"), ca.private_key_pem()).expect("CA key");
            fs::write(
                root.join("link/state.json"),
                json!({
                    "instance_id": jid_from_spki(ca.spki_der()).expect("JID"),
                    "home_label": "Home"
                })
                .to_string(),
            )
            .expect("state");
            fs::create_dir_all(root.join("config")).expect("config directory");
            fs::write(root.join("config/journal.json"), config.to_string()).expect("config");
            journal
        }

        fn free_wildcard_port() -> u16 {
            TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0))
                .and_then(|probe| probe.local_addr())
                .expect("free port")
                .port()
        }

        fn selective_open_conflict_setup() -> (Option<Ipv4Addr>, Ipv4Addr) {
            #[cfg(not(any(target_vendor = "apple", windows)))]
            {
                (None, Ipv4Addr::new(127, 0, 0, 2))
            }
            #[cfg(any(target_vendor = "apple", windows))]
            {
                use solstone_core_sol_link::pairing::addresses::{
                    RawInterfaceSource, SystemInterfaceSource,
                };
                // Darwin BSD sockets and Windows Winsock allow 0.0.0.0:port to bind
                // alongside a specific-IP listener without SO_EXCLUSIVEADDRUSE, so
                // target a real non-loopback IPv4 interface whose exact address
                // conflicts deterministically while 127.0.0.1 stays free.
                let ip = SystemInterfaceSource
                    .enumerate()
                    .expect("local interfaces")
                    .into_iter()
                    .find_map(|entry| match entry.address {
                        std::net::IpAddr::V4(ip) if !ip.is_loopback() && !ip.is_unspecified() => {
                            TcpListener::bind((ip, 0)).ok().map(|_| ip)
                        }
                        _ => None,
                    })
                    .expect("host fixture needs a bindable non-loopback IPv4 interface");
                (Some(ip), ip)
            }
        }

        fn make_door(root: &Path, port: u16) -> Arc<DoorLifecycle> {
            make_door_with_network(root, port, None)
        }

        fn make_door_with_network(
            root: &Path,
            port: u16,
            network_ipv4: Option<Ipv4Addr>,
        ) -> Arc<DoorLifecycle> {
            let (authorization_sender, _) = watch::channel(DeviceDoorAuthorization::from(
                AuthorizedClientsRead::Missing,
            ));
            DoorLifecycle::new(DoorStartOptions {
                journal_root: root.to_path_buf(),
                port,
                network_ipv4,
                handshake_timeout: Duration::from_secs(1),
                stream_stall_timeout: Duration::from_secs(1),
                router: Router::new(),
                carrier_loop_iterations: Arc::new(AtomicU64::new(0)),
                handshake_authorization_read_ticks: Arc::new(AtomicU64::new(0)),
                authorization_sender,
                relay_admissions: Arc::new(RelayAdmissionRegistry::new()),
            })
        }

        #[tokio::test]
        async fn local_network_changes_use_the_shared_body_policy() {
            for prefix in NETWORK_ROUTE_PREFIXES {
                for (action, open) in [("open", true), ("close", false)] {
                    for (kind, body, allowed) in [
                        (Some("application/x-www-form-urlencoded"), "a=b", false),
                        (Some("application/json"), "{}", true),
                        (None, "", true),
                    ] {
                        let journal = setup_journal_with_ca(json!({
                            "setup": {"completed_at": 1},
                            "pairing": {"local_network": !open}
                        }));
                        let app = routes(make_door(journal.path(), 0));
                        let mut request = Request::post(format!("{prefix}/local-network/{action}"));
                        if let Some(kind) = kind {
                            request = request.header("content-type", kind);
                        }
                        let response = app
                            .oneshot(request.body(Body::from(body)).unwrap())
                            .await
                            .unwrap();
                        let status = response.status();
                        let data: Value = serde_json::from_slice(
                            &to_bytes(response.into_body(), usize::MAX).await.unwrap(),
                        )
                        .unwrap();
                        if allowed {
                            assert_eq!(status, StatusCode::OK, "{data}");
                            assert_eq!(data["open"], open);
                            assert_eq!(data["changed"], true);
                        } else {
                            assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
                            assert_eq!(data["reason_code"], "unsupported_media_type");
                        }
                        assert_eq!(
                            saved_choice(journal.path()),
                            Some(if allowed { open } else { !open })
                        );
                    }
                }
            }
        }

        async fn call_route(
            door: &Arc<DoorLifecycle>,
            method: Method,
            path: &str,
        ) -> (StatusCode, Value) {
            let app = routes(Arc::clone(door));
            let request = Request::builder()
                .method(method)
                .uri(path)
                .body(Body::empty())
                .expect("request");
            let response = app.oneshot(request).await.expect("response");
            let status = response.status();
            let bytes = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body bytes");
            let body: Value = serde_json::from_slice(&bytes).expect("JSON body");
            (status, body)
        }

        fn read_direct_door_state(root: &Path) -> String {
            let value: Value = serde_json::from_slice(
                &fs::read(root.join("health/direct-door.json")).expect("direct-door record"),
            )
            .expect("direct-door JSON");
            value["state"].as_str().expect("state string").to_owned()
        }

        #[tokio::test]
        async fn selective_open_bind_failure_rolls_back_restores_loopback_and_recovers_on_retry() {
            let journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": false}
            }));
            let port = free_wildcard_port();
            let (network_ipv4, blocker_ip) = selective_open_conflict_setup();
            let door = make_door_with_network(journal.path(), port, network_ipv4);
            assert!(door.ensure_started().await, "starts bound on loopback");
            door.publish_record().expect("initial record");
            assert_eq!(door.listening_on_network(), Some(false));

            // Occupy a distinct local IPv4 address on the same port so opening to the
            // network fails while 127.0.0.1:port remains bindable for loopback restore.
            let blocker = TcpListener::bind((blocker_ip, port))
                .expect("distinct local IPv4 binds alongside 127.0.0.1");

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/open").await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "body: {body}");
            assert_eq!(body["open"], false);
            assert_eq!(body["changed"], false);
            assert_eq!(body["listening_on"], "this_pc");
            assert_eq!(body["bind_failed"], false);
            assert_eq!(saved_choice(journal.path()), Some(false));
            tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
                .await
                .expect("restored loopback listener accepts connections");

            drop(blocker);

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/open").await;
            assert_eq!(status, StatusCode::OK, "body: {body}");
            assert_eq!(body["open"], true);
            assert_eq!(body["changed"], true);
            assert_eq!(body["listening_on"], "local_network");
            assert_eq!(body["bind_failed"], false);
            assert_eq!(saved_choice(journal.path()), Some(true));
            tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
                .await
                .expect("reopened listener accepts connections");
            assert_eq!(read_direct_door_state(journal.path()), "bound");

            door.shutdown();
        }

        #[tokio::test]
        async fn direct_bind_failed_recovers_on_open_and_close_and_respects_agents_on_network() {
            // Case 1: Boot-time BindFailed (open=true) recovers on explicit POST /open.
            let journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": true}
            }));
            let port = free_wildcard_port();
            let blocker = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).expect("blocker binds");
            let door = make_door(journal.path(), port);
            assert!(!door.ensure_started().await, "initial bind fails");
            door.publish_record().expect("initial bind_failed record");
            assert!(door.bind_failed());
            assert_eq!(read_direct_door_state(journal.path()), "bind_failed");

            let (status, body) =
                call_route(&door, Method::GET, "/app/network/api/local-network").await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(body["listening_on"], "not_listening");
            assert_eq!(body["bind_failed"], true);

            drop(blocker);

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/open").await;
            assert_eq!(status, StatusCode::OK, "body: {body}");
            assert_eq!(body["open"], true);
            assert_eq!(body["listening_on"], "local_network");
            assert_eq!(body["bind_failed"], false);
            tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
                .await
                .expect("recovered open listener accepts connections");
            assert_eq!(read_direct_door_state(journal.path()), "bound");
            door.shutdown();

            // Case 2: Boot-time BindFailed (open=true) recovers on explicit POST /close.
            let journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": true}
            }));
            let port = free_wildcard_port();
            let blocker = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).expect("blocker binds");
            let door = make_door(journal.path(), port);
            assert!(!door.ensure_started().await, "initial bind fails");
            assert!(door.bind_failed());

            drop(blocker);

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/close").await;
            assert_eq!(status, StatusCode::OK, "body: {body}");
            assert_eq!(body["open"], false);
            assert_eq!(body["listening_on"], "this_pc");
            assert_eq!(body["bind_failed"], false);
            tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
                .await
                .expect("recovered closed listener accepts loopback connections");
            door.shutdown();

            // Case 3 (negative twin): POST /close under agents_on_network never rebinds
            // a BindFailed door to 0.0.0.0 even once the port is free.
            let journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": false},
                "mcp_endpoint": {"lan_door": true}
            }));
            let port = free_wildcard_port();
            let blocker = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).expect("blocker binds");
            let door = make_door(journal.path(), port);
            assert!(!door.ensure_started().await, "initial bind fails");
            assert!(door.bind_failed());

            drop(blocker);

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/close").await;
            assert_eq!(status, StatusCode::CONFLICT, "body: {body}");
            assert_eq!(body["reason_code"], "agents_on_network");
            assert_eq!(body["bind_failed"], true);
            assert_eq!(body["listening_on"], "not_listening");
            door.shutdown();
            assert!(!door.bind_failed(), "stopped door clears bind_failed");
        }

        #[tokio::test]
        async fn failed_close_stays_fail_closed_and_recovers_on_retry() {
            let journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": true}
            }));
            let port = free_wildcard_port();
            let (network_ipv4, blocker_ip) = selective_open_conflict_setup();
            let net_blocker =
                TcpListener::bind((blocker_ip, port)).expect("network conflict blocker");
            let lo_blocker =
                TcpListener::bind((Ipv4Addr::LOCALHOST, port)).expect("loopback blocker");
            let door = make_door_with_network(journal.path(), port, network_ipv4);
            assert!(!door.ensure_started().await, "initial bind fails");
            assert!(door.bind_failed());

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/close").await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "body: {body}");
            assert_eq!(body["open"], false);
            assert_eq!(body["changed"], true);
            assert_eq!(body["listening_on"], "not_listening");
            assert_eq!(body["bind_failed"], true);
            assert_eq!(
                saved_choice(journal.path()),
                Some(false),
                "failed close must never roll back to open=true"
            );

            drop((lo_blocker, net_blocker));

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/close").await;
            assert_eq!(status, StatusCode::OK, "body: {body}");
            assert_eq!(body["open"], false);
            assert_eq!(body["changed"], false);
            assert_eq!(body["listening_on"], "this_pc");
            assert_eq!(body["bind_failed"], false);
            tokio::net::TcpStream::connect((Ipv4Addr::LOCALHOST, port))
                .await
                .expect("recovered loopback listener accepts connections");
            door.shutdown();
        }

        #[tokio::test]
        async fn non_bind_failed_rebind_failure_fails_closed_and_rolls_back() {
            let journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": false}
            }));
            let port = free_wildcard_port();
            let door = make_door(journal.path(), port);
            assert!(door.ensure_started().await, "starts on loopback");

            door.set_recovery_paused_for_test(true);
            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/open").await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "body: {body}");
            assert_eq!(body["open"], false);
            assert_eq!(body["changed"], false);
            assert_eq!(body["listening_on"], "this_pc");
            assert_eq!(body["bind_failed"], false);
            assert_eq!(saved_choice(journal.path()), Some(false));

            door.set_recovery_paused_for_test(false);
            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/open").await;
            assert_eq!(status, StatusCode::OK, "body: {body}");
            assert_eq!(body["listening_on"], "local_network");
            assert_eq!(body["bind_failed"], false);
            door.shutdown();
        }

        #[tokio::test]
        async fn open_rollback_skips_loopback_restore_when_effective_config_stays_open() {
            let journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": false}
            }));
            let port = free_wildcard_port();
            let (network_ipv4, blocker_ip) = selective_open_conflict_setup();
            let door = make_door_with_network(journal.path(), port, network_ipv4);
            assert!(door.ensure_started().await, "starts on loopback");

            // Simulate agents_on_network flipping true before POST /open while a
            // distinct local IPv4 blocker prevents binding the network address.
            fs::write(
                journal.path().join("config/journal.json"),
                json!({
                    "setup": {"completed_at": 1},
                    "pairing": {"local_network": false},
                    "mcp_endpoint": {"lan_door": true}
                })
                .to_string(),
            )
            .expect("config update");
            let blocker = TcpListener::bind((blocker_ip, port))
                .expect("distinct local IPv4 binds alongside 127.0.0.1");

            let (status, body) =
                call_route(&door, Method::POST, "/app/network/local-network/open").await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "body: {body}");
            assert_eq!(body["open"], true);
            assert_eq!(body["source"], "agents_on_network");
            assert_eq!(body["changed"], false);
            assert_eq!(body["listening_on"], "not_listening");
            assert_eq!(body["bind_failed"], true);
            assert_eq!(saved_choice(journal.path()), Some(false));

            drop(blocker);
            door.shutdown();
        }

        #[tokio::test]
        async fn withheld_door_is_untouched_and_watch_step_does_not_loop_on_bind_failed() {
            // Setup-time withheld door: POST /open and POST /close save without binding.
            let withheld_journal = setup_journal_with_ca(json!({"setup": {}}));
            let withheld_port = free_wildcard_port();
            let withheld_door = make_door(withheld_journal.path(), withheld_port);
            assert!(!withheld_door.ensure_started().await, "door is withheld");
            assert!(!withheld_door.bind_failed());

            let (status, body) = call_route(
                &withheld_door,
                Method::POST,
                "/app/network/local-network/open",
            )
            .await;
            assert_eq!(status, StatusCode::OK, "body: {body}");
            assert_eq!(body["listening_on"], "not_listening");
            assert_eq!(body["bind_failed"], false);

            let (status, body) = call_route(
                &withheld_door,
                Method::POST,
                "/app/network/local-network/close",
            )
            .await;
            assert_eq!(status, StatusCode::OK, "body: {body}");
            assert_eq!(body["listening_on"], "not_listening");
            assert_eq!(body["bind_failed"], false);
            withheld_door.shutdown();

            // BindFailed door: even after the port frees, watch_step stays out of it.
            let failed_journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": true}
            }));
            let failed_port = free_wildcard_port();
            let blocker =
                TcpListener::bind((Ipv4Addr::UNSPECIFIED, failed_port)).expect("blocker binds");
            let failed_door = make_door(failed_journal.path(), failed_port);
            assert!(!failed_door.ensure_started().await, "initial bind fails");
            assert!(failed_door.bind_failed());
            drop(blocker);

            assert!(
                !watch_step(&failed_door).await,
                "watcher must not rebind a BindFailed door"
            );
            assert!(failed_door.bind_failed());
            assert_eq!(failed_door.listening_on_network(), None);
            failed_door.shutdown();

            // Negative twin: a live loopback door whose config disagrees DOES rebind.
            let live_journal = setup_journal_with_ca(json!({
                "setup": {"completed_at": 1},
                "pairing": {"local_network": false}
            }));
            let live_port = free_wildcard_port();
            let live_door = make_door(live_journal.path(), live_port);
            assert!(live_door.ensure_started().await, "starts on loopback");
            assert_eq!(live_door.listening_on_network(), Some(false));
            save(live_journal.path(), true).expect("external open save");

            assert!(
                watch_step(&live_door).await,
                "watcher rebinds live loopback door when choice opens"
            );
            assert_eq!(live_door.listening_on_network(), Some(true));
            live_door.shutdown();
        }
    }
}
