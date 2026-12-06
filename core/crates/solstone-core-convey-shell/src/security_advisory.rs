// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The security advisory check, on every desktop journal.
//!
//! Once a day the journal fetches sol pbc's signed security advisory and keeps
//! the last one it verified. Every quarter hour it compares its own version,
//! and each paired desktop solstone app's, with the floors in that advisory.
//! A version below its floor starts one owner notice, pushed once, and the
//! dashboard shows it for as long as it holds. An advisory that cannot be
//! confirmed flags nothing, and ends any notice it had started.
//!
//! The fetch is a bare GET of one public document. Nothing about this journal,
//! its owner or its devices is sent anywhere.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use serde::Serialize;
use serde_json::{Value, json};
use solstone_core_callosum::CallosumOneShotSender;
use solstone_core_sol_link::client_description::current_display_label;
use solstone_core_sol_link::client_description_store::read_descriptions;
use solstone_core_sol_link::ledger::{
    AuthorizationLedger, AuthorizedClientsRead, read_authorized_clients,
};
use solstone_core_update::advisory::{self, Advisory, StoredAdvisoryRecord};

/// The owner-notice family, which is also the push kind.
const FAMILY: &str = "security_update";
/// Where an owner learns more: the dashboard shows the banner and its links.
const NOTICE_OPENS: &str = "/app/home/";
/// The desktop OSes this check runs on. A journal on a phone does not fetch.
const DESKTOP: &[&str] = &["linux", "macos", "windows"];
/// How long a verified fetch stands before the next one.
const FETCH_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// How often the floors are compared, and how soon a failed fetch is retried.
const TICK: Duration = Duration::from_secs(15 * 60);

/// What the status route reads. `None` until the first comparison.
static REPORT: Mutex<Option<Report>> = Mutex::new(None);

/// What the journal knows about security updates right now.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Report {
    /// `confirmed` when a current signed advisory was read, else `unconfirmed`.
    state: &'static str,
    flags: Vec<Flag>,
}

/// One install below its floor.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Flag {
    /// `journal` for this journal, `device` for a paired app.
    subject: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    device: Option<String>,
    version: String,
    fixed_in: String,
    notes: String,
    /// The fixed version is already installed; only a restart is missing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    restart: bool,
    #[serde(skip)]
    key: String,
}

/// A paired device as the journal last heard it describe itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Device {
    pub(crate) cid: String,
    pub(crate) label: String,
    pub(crate) app_id: String,
    pub(crate) app_version: String,
}

fn stored_path(journal: &Path) -> PathBuf {
    journal.join("health/security-advisory.json")
}

/// Start the check once per process, on desktop OSes only.
pub(crate) fn start(journal: PathBuf) {
    if !DESKTOP.contains(&std::env::consts::OS) {
        return;
    }
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let spawned = std::thread::Builder::new()
            .name("security-advisory".to_owned())
            .spawn(move || run(&journal));
        if let Err(error) = spawned {
            log::warn!("security advisory check did not start: {error}");
        }
    });
}

/// The status route's `security` field, on a desktop journal.
pub(crate) fn status() -> Option<Value> {
    if !DESKTOP.contains(&std::env::consts::OS) {
        return None;
    }
    let report = REPORT.lock().unwrap_or_else(|p| p.into_inner()).clone();
    Some(report.map_or_else(
        || json!({"state": "checking", "flags": []}),
        |report| json!(report),
    ))
}

fn run(journal: &Path) {
    let key = match advisory::platform_key() {
        Ok(key) => Some(key),
        Err(_) => {
            log::error!("security advisory key in this build is unreadable");
            None
        }
    };
    let mut fetched_at: Option<SystemTime> = None;
    loop {
        let now = SystemTime::now();
        let now_unix = solstone_core_update::auth::current_now_unix();
        let can_refetch_unconfirmed = can_cache_advisory();
        let current = key.as_ref().and_then(|key| {
            resolve_tick(
                &mut fetched_at,
                now,
                can_refetch_unconfirmed,
                || refresh(journal, key, now_unix),
                || current(journal, key, now_unix),
            )
        });
        let mut report = compare(
            current.as_ref(),
            std::env::consts::OS,
            env!("CARGO_PKG_VERSION"),
            &paired_devices(journal),
        );
        mark_installed_fix(&mut report, installed_journal().as_deref());
        reconcile(journal, &report, &send);
        *REPORT.lock().unwrap_or_else(|p| p.into_inner()) = Some(report);
        std::thread::sleep(TICK);
    }
}

/// A clock set back past the last fetch counts as due.
fn fetch_due(fetched_at: Option<SystemTime>, now: SystemTime) -> bool {
    fetched_at.is_none_or(|at| {
        now.duration_since(at)
            .map_or(true, |age| age >= FETCH_EVERY)
    })
}

fn can_cache_advisory() -> bool {
    #[cfg(target_os = "linux")]
    {
        solstone_core_update::owner_data_dir().is_some()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

/// Resolve one comparison tick without double-fetching when the daily fetch is
/// already due, keeping a valid unexpired cache when a due refresh fails, and
/// attempting one immediate refresh when a non-due cache can no longer be
/// confirmed (re-reading `current` afterward even if `refresh` returned `false`
/// after persisting the shared lane cache).
fn resolve_tick(
    fetched_at: &mut Option<SystemTime>,
    now: SystemTime,
    can_refetch_unconfirmed: bool,
    refresh: impl Fn() -> bool,
    current: impl Fn() -> Option<Advisory>,
) -> Option<Advisory> {
    let due = fetch_due(*fetched_at, now);
    if due && refresh() {
        *fetched_at = Some(now);
    }
    match current() {
        Some(advisory) => Some(advisory),
        None if !due && can_refetch_unconfirmed => {
            if refresh() {
                *fetched_at = Some(now);
            }
            current()
        }
        None => None,
    }
}

/// Fetch, verify and keep a newer advisory. Returns whether one verified.
#[cfg(target_os = "linux")]
fn refresh(journal: &Path, key: &advisory::PublicKey, now_unix: u64) -> bool {
    let data_dir = solstone_core_update::owner_data_dir();
    let lane = linux_advisory_lane(data_dir.as_deref());
    let accepted = data_dir.as_deref().and_then(|dir| {
        current_linux_in(journal, dir, &lane, key, now_unix).map(|adv| adv.sequence)
    });
    let verified = match advisory::fetch_and_verify_pq_for_linux(
        &lane,
        data_dir.as_deref(),
        key,
        now_unix,
        accepted,
    ) {
        Ok(verified) => verified,
        Err((code, detail)) => {
            log::warn!("linux security advisory refresh refused ({code}): {detail}");
            return false;
        }
    };
    let (Ok(document), Ok(signature)) = (
        String::from_utf8(verified.document),
        String::from_utf8(verified.signature),
    ) else {
        return false;
    };
    write_stored(
        journal,
        &StoredAdvisoryRecord {
            document,
            signature,
            pq_verified: true,
            lane: Some(verified.lane),
            advisory_path: Some(verified.advisory_path),
            offer_sha256: Some(verified.offer_sha256),
            offer_sequence: Some(verified.offer_sequence),
            offer_hex: Some(solstone_core_update::auth::hex(&verified.offer_bytes)),
        },
    )
}

#[cfg(target_os = "linux")]
fn linux_advisory_lane(data_dir: Option<&Path>) -> String {
    let (Some(data_dir), Ok(executable)) = (data_dir, std::env::current_exe()) else {
        return "release".to_owned();
    };
    match solstone_core_update::classify_ownership(
        &executable,
        data_dir,
        Path::new("/etc"),
        &solstone_core_update::RealPackageProbe,
    ) {
        solstone_core_update::OwnershipResult::Positive(pos) => pos.lane,
        _ => "release".to_owned(),
    }
}

#[cfg(target_os = "linux")]
fn current_linux_in(
    journal: &Path,
    data_dir: &Path,
    expected_lane: &str,
    key: &advisory::PublicKey,
    now_unix: u64,
) -> Option<Advisory> {
    let stored_bytes = std::fs::read(stored_path(journal)).ok();
    advisory::resolve_cached_pq_advisory(
        data_dir,
        expected_lane,
        key,
        now_unix,
        stored_bytes.as_deref(),
    )
    .ok()
}

/// Fetch, verify and keep a newer advisory. Returns whether one verified.
#[cfg(not(target_os = "linux"))]
fn refresh(journal: &Path, key: &advisory::PublicKey, now_unix: u64) -> bool {
    let accepted = read_stored(journal).and_then(|stored| {
        serde_json::from_str::<Value>(&stored.document)
            .ok()?
            .get("sequence")?
            .as_u64()
    });
    let Ok((document, signature)) = advisory::fetch() else {
        return false;
    };
    if advisory::verify(&document, &signature, key, now_unix, accepted).is_err() {
        return false;
    }
    let (Ok(document), Ok(signature)) = (String::from_utf8(document), String::from_utf8(signature))
    else {
        return false;
    };
    write_stored(
        journal,
        &StoredAdvisoryRecord {
            document,
            signature,
            pq_verified: false,
            lane: None,
            advisory_path: None,
            offer_sha256: None,
            offer_sequence: None,
            offer_hex: None,
        },
    )
}

/// The kept advisory, while it is still current. On Linux, cached advisories
/// resolve from the authenticated lane cache under `update-auth/cache/` first
/// (falling back to the stored record only when the lane cache is absent) and
/// are re-authenticated against the persisted `update-auth/` trust policy
/// (catching expiry and leaf revocation), lane watermarks, and the minisign
/// signature; anything less returns `None` (`unconfirmed`).
#[cfg(target_os = "linux")]
fn current(journal: &Path, key: &advisory::PublicKey, now_unix: u64) -> Option<Advisory> {
    let data_dir = solstone_core_update::owner_data_dir()?;
    let lane = linux_advisory_lane(Some(&data_dir));
    current_linux_in(journal, &data_dir, &lane, key, now_unix)
}

#[cfg(not(target_os = "linux"))]
fn current(journal: &Path, key: &advisory::PublicKey, now_unix: u64) -> Option<Advisory> {
    let stored = read_stored(journal)?;
    advisory::verify(
        stored.document.as_bytes(),
        stored.signature.as_bytes(),
        key,
        now_unix,
        None,
    )
    .ok()
}

#[cfg(not(target_os = "linux"))]
fn read_stored(journal: &Path) -> Option<StoredAdvisoryRecord> {
    std::fs::read(stored_path(journal))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}

fn write_stored(journal: &Path, stored: &StoredAdvisoryRecord) -> bool {
    let _ = std::fs::create_dir_all(journal.join("health"));
    solstone_core_journal_io::write_json(
        stored_path(journal),
        stored,
        solstone_core_journal_io::JsonWriteOptions {
            mode: Some(0o600),
            ..solstone_core_journal_io::JsonWriteOptions::default()
        },
    )
    .is_ok()
}

/// The paired devices that have described their app to this journal.
fn paired_devices(journal: &Path) -> Vec<Device> {
    let ledger = AuthorizationLedger::new(journal);
    let AuthorizedClientsRead::Present(clients) =
        read_authorized_clients(ledger.authorized_clients_path())
    else {
        return Vec::new();
    };
    let descriptions = read_descriptions(journal).unwrap_or_default();
    clients
        .iter()
        .filter_map(|entry| {
            let stored = descriptions.get(&entry.fingerprint)?;
            let reported = stored.reported.as_ref()?;
            Some(Device {
                cid: entry.fingerprint.clone(),
                label: current_display_label(entry, Some(stored)),
                app_id: reported.app_id.clone()?,
                app_version: reported.app_version.clone()?,
            })
        })
        .collect()
}

/// Compare this journal and its paired devices with `advisory`.
pub(crate) fn compare(
    advisory: Option<&Advisory>,
    os: &str,
    journal_version: &str,
    devices: &[Device],
) -> Report {
    let Some(advisory) = advisory else {
        return Report {
            state: "unconfirmed",
            flags: Vec::new(),
        };
    };
    let mut flags = Vec::new();
    if let Some(floor) = advisory.journal.get(os)
        && advisory::is_below(journal_version, &floor.fixed_in)
    {
        flags.push(Flag {
            subject: "journal",
            device: None,
            version: journal_version.to_owned(),
            fixed_in: floor.fixed_in.clone(),
            notes: floor.notes.clone(),
            restart: false,
            key: format!("{FAMILY}:journal:{journal_version}"),
        });
    }
    for device in devices {
        let Some(floor) = advisory.clients.get(&device.app_id) else {
            continue;
        };
        let Some(version) = advisory::version_of(&device.app_version) else {
            continue;
        };
        if advisory::is_below(version, &floor.fixed_in) {
            flags.push(Flag {
                subject: "device",
                device: Some(device.label.clone()),
                version: version.to_owned(),
                fixed_in: floor.fixed_in.clone(),
                notes: floor.notes.clone(),
                restart: false,
                key: format!("{FAMILY}:device:{}:{version}", device.cid),
            });
        }
    }
    Report {
        state: "confirmed",
        flags,
    }
}

/// A newer journal an update installed beside this running one, on Linux.
fn installed_journal() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let executable = std::env::current_exe().ok()?;
        let data_dir = solstone_core_update::owner_data_dir()?;
        solstone_core_update::pending_restart(&executable, &data_dir, env!("CARGO_PKG_VERSION"))
    }
    #[cfg(not(target_os = "linux"))]
    None
}

/// When the journal's fix is already installed and waits for the next start,
/// its flag asks for a restart instead of an update, as its own episode.
pub(crate) fn mark_installed_fix(report: &mut Report, installed: Option<&str>) {
    let Some(installed) = installed else {
        return;
    };
    for flag in report
        .flags
        .iter_mut()
        .filter(|flag| flag.subject == "journal")
    {
        if !advisory::is_below(installed, &flag.fixed_in) {
            flag.restart = true;
            flag.key = format!("{FAMILY}:journal-restart:{}", flag.version);
        }
    }
}

/// Start a notice for each flag not already announced, and end, without a
/// word, each one whose flag no longer holds.
fn reconcile(journal: &Path, report: &Report, send: &dyn Fn(&Path, &Value)) {
    let active: BTreeSet<String> = solstone_core_push::owner_notice::active_keys(journal, FAMILY)
        .into_iter()
        .collect();
    let wanted: BTreeSet<&str> = report.flags.iter().map(|flag| flag.key.as_str()).collect();
    for flag in &report.flags {
        if !active.contains(&flag.key) {
            send(journal, &raise(flag));
        }
    }
    for key in active.iter().filter(|key| !wanted.contains(key.as_str())) {
        send(
            journal,
            &json!({"tract": "owner_notice", "event": "clear", "key": key}),
        );
    }
}

fn raise(flag: &Flag) -> Value {
    use crate::window_catalog::{ENGLISH, strings, text};

    let (title, message) = match flag.device.as_deref().map(notice_name) {
        None if flag.restart => (
            text(ENGLISH, "journal.window.security.notice.restart.title"),
            text(
                ENGLISH,
                "journal.window.shared.status.pane.visible.text.a.security.update.is.installed.restart",
            ),
        ),
        None => (
            text(ENGLISH, "journal.window.security.notice.journal.title"),
            strings(
                ENGLISH,
                "journal.window.home.security.journal",
                [("version", flag.fixed_in.as_str())],
            ),
        ),
        Some(name) => (
            match name {
                Some(name) => strings(
                    ENGLISH,
                    "journal.window.security.notice.device.named.title",
                    [("device_name", name)],
                ),
                None => text(
                    ENGLISH,
                    "journal.window.security.notice.device.unnamed.title",
                ),
            },
            strings(
                ENGLISH,
                "journal.window.security.notice.device.body",
                [("version", flag.fixed_in.as_str())],
            ),
        ),
    };
    json!({
        "tract": "owner_notice",
        "event": "raise",
        "key": flag.key,
        "title": title,
        "message": message,
        "action": NOTICE_OPENS,
    })
}

/// A device names itself, so a name too long or odd to read as one is left
/// out of the push.
fn notice_name(label: &str) -> Option<&str> {
    let label = label.trim();
    (!label.is_empty() && label.chars().count() <= 48 && !label.chars().any(char::is_control))
        .then_some(label)
}

fn send(journal: &Path, row: &Value) {
    let sender =
        CallosumOneShotSender::new(journal.join("health/callosum.sock"), Duration::from_secs(1));
    if sender.send_line(&format!("{row}\n")).is_err() {
        log::debug!("security advisory owner notice unavailable");
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use solstone_core_update::advisory::Floor;
    use time::OffsetDateTime;

    use super::*;

    fn advisory() -> Advisory {
        let floor = |fixed_in: &str| Floor {
            fixed_in: fixed_in.to_owned(),
            notes: format!("https://solstone.app/notes/{fixed_in}"),
        };
        Advisory {
            schema_version: 1,
            sequence: 3,
            issued_unix: 1,
            expires_unix: 2,
            journal: BTreeMap::from([
                ("linux".to_owned(), floor("2.0.66")),
                ("macos".to_owned(), floor("2.0.66")),
                ("windows".to_owned(), floor("2.0.71")),
            ]),
            clients: BTreeMap::from([
                ("app.solstone.observer".to_owned(), floor("2.0.64")),
                ("solstone-linux".to_owned(), floor("2.0.38")),
                ("app.solstone.windows".to_owned(), floor("2.0.45")),
            ]),
        }
    }

    fn device(cid: &str, label: &str, app_id: &str, app_version: &str) -> Device {
        Device {
            cid: cid.to_owned(),
            label: label.to_owned(),
            app_id: app_id.to_owned(),
            app_version: app_version.to_owned(),
        }
    }

    #[test]
    fn each_desktop_journal_compares_with_its_own_os_floor() {
        let advisory = advisory();
        for (os, version, flagged) in [
            ("linux", "2.0.65", true),
            ("linux", "2.0.66", false),
            ("macos", "2.0.65", true),
            ("windows", "2.0.70", true),
            ("windows", "2.0.71", false),
            ("freebsd", "1.0.0", false),
        ] {
            let report = compare(Some(&advisory), os, version, &[]);
            assert_eq!(report.state, "confirmed");
            assert_eq!(report.flags.len(), usize::from(flagged), "{os} {version}");
            if flagged {
                assert_eq!(report.flags[0].subject, "journal");
                assert_eq!(
                    report.flags[0].key,
                    format!("security_update:journal:{version}")
                );
            }
        }
    }

    #[test]
    fn a_paired_desktop_app_below_its_floor_is_named_and_others_are_not() {
        let devices = [
            device(
                "sha256:a",
                "studio mac",
                "app.solstone.observer",
                "2.0.63 (144)",
            ),
            device(
                "sha256:b",
                "laptop",
                "app.solstone.observer",
                "2.0.64 (145)",
            ),
            device("sha256:c", "desk", "app.solstone.windows", "2.0.44"),
            device("sha256:d", "phone", "app.solstone.swift", "2.0.1 (100)"),
            device("sha256:e", "box", "solstone-linux", "unknown"),
        ];
        let report = compare(Some(&advisory()), "linux", "2.0.74", &devices);
        let named: Vec<_> = report
            .flags
            .iter()
            .map(|flag| {
                (
                    flag.device.as_deref(),
                    flag.version.as_str(),
                    flag.key.as_str(),
                )
            })
            .collect();
        assert_eq!(
            named,
            [
                (
                    Some("studio mac"),
                    "2.0.63",
                    "security_update:device:sha256:a:2.0.63"
                ),
                (
                    Some("desk"),
                    "2.0.44",
                    "security_update:device:sha256:c:2.0.44"
                ),
            ]
        );
        let body = json!(report);
        assert_eq!(body["flags"][0]["device"], "studio mac");
        assert_eq!(
            body["flags"][0]["notes"],
            "https://solstone.app/notes/2.0.64"
        );
        assert!(body["flags"][0].get("key").is_none());
    }

    #[test]
    fn an_unconfirmed_advisory_flags_nothing() {
        let devices = [device("sha256:a", "mac", "app.solstone.observer", "1.0.0")];
        let report = compare(None, "linux", "0.0.1", &devices);
        assert_eq!(report.state, "unconfirmed");
        assert!(report.flags.is_empty());
    }

    /// Records each announcement and applies it the way the journal's
    /// owner-notice listener does, so episodes persist as they would.
    fn applying(journal: &Path, sent: &RefCell<Vec<Value>>) -> impl Fn(&Path, &Value) {
        move |_: &Path, row: &Value| {
            sent.borrow_mut().push(row.clone());
            let envelope: solstone_core_callosum::CallosumEnvelope =
                serde_json::from_value(row.clone()).unwrap();
            crate::owner_notices::handle(journal, "", &envelope, OffsetDateTime::UNIX_EPOCH);
        }
    }

    #[test]
    fn a_flag_notifies_once_and_ends_when_the_install_is_no_longer_below() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let sent = RefCell::new(Vec::new());
        let apply = applying(journal, &sent);
        let advisory = advisory();
        let devices = [device(
            "sha256:a",
            "studio mac",
            "app.solstone.observer",
            "2.0.60",
        )];

        let flagged = compare(Some(&advisory), "macos", "2.0.65", &devices);
        reconcile(journal, &flagged, &apply);
        reconcile(journal, &flagged, &apply);
        let raised: Vec<_> = sent
            .borrow()
            .iter()
            .map(|row| row["event"].clone())
            .collect();
        assert_eq!(raised, ["raise", "raise"]);
        assert_eq!(
            sent.borrow()[0]["title"],
            "a security update is ready for your journal"
        );
        assert_eq!(
            sent.borrow()[1]["title"],
            "a security update is ready for the solstone app on \"studio mac\""
        );
        assert_eq!(sent.borrow()[1]["action"], "/app/home/");

        // The journal updated; the mac did not.
        let updated = compare(Some(&advisory), "macos", "2.0.66", &devices);
        reconcile(journal, &updated, &apply);
        assert_eq!(sent.borrow().len(), 3);
        assert_eq!(sent.borrow()[2]["event"], "clear");
        assert_eq!(sent.borrow()[2]["key"], "security_update:journal:2.0.65");
        assert_eq!(
            solstone_core_push::owner_notice::active_keys(journal, FAMILY),
            ["security_update:device:sha256:a:2.0.60"]
        );

        // An advisory that can no longer be confirmed ends what is left.
        reconcile(journal, &compare(None, "macos", "2.0.66", &devices), &apply);
        assert_eq!(sent.borrow().len(), 4);
        assert!(solstone_core_push::owner_notice::active_keys(journal, FAMILY).is_empty());
    }

    #[test]
    fn an_installed_fix_asks_for_a_restart_as_its_own_notice() {
        let flagged = || compare(Some(&advisory()), "linux", "2.0.60", &[]);
        let floor = flagged().flags[0].fixed_in.clone();

        let mut waiting = flagged();
        mark_installed_fix(&mut waiting, Some(&floor));
        let flag = &waiting.flags[0];
        assert!(flag.restart);
        assert_eq!(flag.key, "security_update:journal-restart:2.0.60");
        assert_eq!(raise(flag)["title"], "restart to finish a security update");

        // Installed but still below the floor, or nothing installed: the
        // update notice stays as it was.
        for installed in [Some("2.0.61"), None] {
            let mut report = flagged();
            mark_installed_fix(&mut report, installed);
            assert!(!report.flags[0].restart);
            assert_eq!(report.flags[0].key, "security_update:journal:2.0.60");
        }
    }

    #[test]
    fn a_long_or_odd_device_name_stays_out_of_the_push() {
        let flag = |label: &str| Flag {
            subject: "device",
            device: Some(label.to_owned()),
            version: "2.0.1".to_owned(),
            fixed_in: "2.0.2".to_owned(),
            notes: "https://solstone.app/n".to_owned(),
            restart: false,
            key: "security_update:device:x:2.0.1".to_owned(),
        };
        assert_eq!(
            raise(&flag(&"x".repeat(60)))["title"],
            "a security update is ready for the solstone app on one of your devices"
        );
        assert_eq!(
            raise(&flag("a\u{7}b"))["title"],
            "a security update is ready for the solstone app on one of your devices"
        );
    }

    #[test]
    fn the_fetch_is_due_daily_and_on_a_clock_set_back() {
        let at = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000);
        assert!(fetch_due(None, at));
        assert!(!fetch_due(
            Some(at),
            at + FETCH_EVERY - Duration::from_secs(1)
        ));
        assert!(fetch_due(Some(at), at + FETCH_EVERY));
        assert!(fetch_due(Some(at), at - Duration::from_secs(1)));
    }

    #[test]
    fn resolve_tick_preserves_offline_cache_and_refetches_when_unconfirmed() {
        use std::cell::Cell;

        let t0 = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let non_due = t0 + Duration::from_secs(60);
        let due = t0 + FETCH_EVERY;
        let old_adv = advisory();
        let mut new_adv = advisory();
        new_adv.sequence = 4;
        new_adv.journal.insert(
            "linux".to_owned(),
            Floor {
                fixed_in: "2.0.102".to_owned(),
                notes: "https://solstone.app/notes/2.0.102".to_owned(),
            },
        );

        // 1. due == true, refresh fails, valid unexpired cache stays confirmed offline.
        let mut fetched_at = Some(t0);
        let calls = Cell::new(0);
        let got = resolve_tick(
            &mut fetched_at,
            due,
            true,
            || {
                calls.set(calls.get() + 1);
                false
            },
            || Some(old_adv.clone()),
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(fetched_at, Some(t0));
        assert_eq!(got.as_ref().map(|a| a.sequence), Some(3));
        assert_eq!(
            compare(got.as_ref(), "linux", "2.0.102", &[]).state,
            "confirmed"
        );

        // 2. due == true, refresh fails, no valid cache -> unconfirmed, single refresh (no double-fetch).
        let mut fetched_at = Some(t0);
        let calls = Cell::new(0);
        let got = resolve_tick(
            &mut fetched_at,
            due,
            true,
            || {
                calls.set(calls.get() + 1);
                false
            },
            || None,
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(fetched_at, Some(t0));
        assert!(got.is_none());
        assert_eq!(
            compare(got.as_ref(), "linux", "2.0.102", &[]).state,
            "unconfirmed"
        );

        // 3. !due, cache present -> zero refreshes, fetched_at unchanged.
        let mut fetched_at = Some(t0);
        let calls = Cell::new(0);
        let got = resolve_tick(
            &mut fetched_at,
            non_due,
            true,
            || {
                calls.set(calls.get() + 1);
                true
            },
            || Some(old_adv.clone()),
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(fetched_at, Some(t0));
        assert_eq!(got.as_ref().map(|a| a.sequence), Some(3));

        // 4. !due, cache unconfirmed (e.g. superseded), refresh succeeds -> immediate confirmed with new floor.
        let mut fetched_at = Some(t0);
        let calls = Cell::new(0);
        let cached: RefCell<Option<Advisory>> = RefCell::new(None);
        let got = resolve_tick(
            &mut fetched_at,
            non_due,
            true,
            || {
                calls.set(calls.get() + 1);
                *cached.borrow_mut() = Some(new_adv.clone());
                true
            },
            || cached.borrow().clone(),
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(fetched_at, Some(non_due));
        assert_eq!(got.as_ref().map(|a| a.sequence), Some(4));
        let up_to_date = compare(got.as_ref(), "linux", "2.0.102", &[]);
        assert_eq!(up_to_date.state, "confirmed");
        assert!(up_to_date.flags.is_empty());
        let behind = compare(got.as_ref(), "linux", "2.0.101", &[]);
        assert_eq!(behind.state, "confirmed");
        assert_eq!(behind.flags.len(), 1);
        assert_eq!(behind.flags[0].fixed_in, "2.0.102");

        // 5. !due, cache unconfirmed, refresh fails and cache stays None -> unconfirmed, single attempt.
        let mut fetched_at = Some(t0);
        let calls = Cell::new(0);
        let got = resolve_tick(
            &mut fetched_at,
            non_due,
            true,
            || {
                calls.set(calls.get() + 1);
                false
            },
            || None,
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(fetched_at, Some(t0));
        assert!(got.is_none());

        // 6. !due, cache unconfirmed, refresh commits lane cache then returns false (legacy write failed)
        // -> re-reads current() and stays confirmed without flashing unconfirmed.
        let mut fetched_at = Some(t0);
        let calls = Cell::new(0);
        let cached: RefCell<Option<Advisory>> = RefCell::new(None);
        let got = resolve_tick(
            &mut fetched_at,
            non_due,
            true,
            || {
                calls.set(calls.get() + 1);
                *cached.borrow_mut() = Some(new_adv.clone());
                false
            },
            || cached.borrow().clone(),
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(fetched_at, Some(t0));
        assert_eq!(got.as_ref().map(|a| a.sequence), Some(4));
        assert_eq!(
            compare(got.as_ref(), "linux", "2.0.102", &[]).state,
            "confirmed"
        );

        // 7. !due, cache unconfirmed, can_refetch_unconfirmed == false -> zero refreshes.
        let mut fetched_at = Some(t0);
        let calls = Cell::new(0);
        let got = resolve_tick(
            &mut fetched_at,
            non_due,
            false,
            || {
                calls.set(calls.get() + 1);
                true
            },
            || None,
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(fetched_at, Some(t0));
        assert!(got.is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_current_refuses_legacy_ed_only_or_forged_pq_provenance_flags() {
        let journal = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let key = advisory::platform_key().unwrap();
        let now = 2_000_000_000_u64;
        let legacy = StoredAdvisoryRecord {
            document: r#"{"schema_version":1,"sequence":4}"#.to_owned(),
            signature: "sig".to_owned(),
            pq_verified: false,
            lane: None,
            advisory_path: None,
            offer_sha256: None,
            offer_sequence: None,
            offer_hex: None,
        };
        assert!(write_stored(journal.path(), &legacy));
        assert!(current_linux_in(journal.path(), data.path(), "release", &key, now).is_none());

        // Mere bool/path/hash presence without a verifiable signed offer and trust state is unconfirmed.
        let forged_flags = StoredAdvisoryRecord {
            document: legacy.document.clone(),
            signature: legacy.signature.clone(),
            pq_verified: true,
            lane: Some("release".to_owned()),
            advisory_path: Some(format!("security/advisories/{}.json", "a".repeat(64))),
            offer_sha256: Some("b".repeat(64)),
            offer_sequence: Some(1),
            offer_hex: Some("deadbeef".to_owned()),
        };
        assert!(write_stored(journal.path(), &forged_flags));
        assert!(current_linux_in(journal.path(), data.path(), "release", &key, now).is_none());
    }
}
