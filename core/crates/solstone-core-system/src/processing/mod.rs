// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The owner's deferred-analysis policy, shared by execution and reporting.

use jiff::Timestamp;
use solstone_core_journal_config::{owner_zone, read_journal_config};
use std::path::Path;

mod battery;
mod display;
mod wake;
pub use battery::{BatteryStatus, observe_battery};
pub use display::{publish_display_snapshot, read_display_snapshot};

pub use solstone_core_journal_config::processing::*;

/// Why background processing is currently held on this host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessingHoldReason {
    Restore,
    DarkWake,
    PausedOnBattery,
    DeferredWindowClosed,
    UnreadablePolicy,
}

/// Whether this host is currently in a macOS dark wake (brief background wake).
pub fn in_dark_wake() -> bool {
    wake::in_dark_wake()
}

/// Whether display-sleep detection is supported on this host OS.
pub const fn display_powersave_supported() -> bool {
    cfg!(any(target_os = "macos", target_os = "linux"))
}

/// Whether the owner has enabled `pause_on_battery` and the host is currently
/// running on battery power.
pub fn paused_on_battery(config: &serde_json::Map<String, serde_json::Value>) -> bool {
    processing_settings(config)
        .is_ok_and(|settings| settings.pause_on_battery && battery::observe_battery().on_battery)
}

/// Evaluate why background analysis is currently held, using explicit
/// observations so callers and tests share one deterministic policy.
pub fn evaluate_processing_hold(
    journal: &Path,
    now: Timestamp,
    battery_status: BatteryStatus,
    dark_wake: bool,
) -> Option<ProcessingHoldReason> {
    if solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks(journal) {
        return Some(ProcessingHoldReason::Restore);
    }
    if dark_wake {
        return Some(ProcessingHoldReason::DarkWake);
    }
    match policy_at(journal, now) {
        Ok((settings, gate)) => {
            if settings.pause_on_battery && battery_status.on_battery {
                Some(ProcessingHoldReason::PausedOnBattery)
            } else if settings.deferred && !gate.open {
                Some(ProcessingHoldReason::DeferredWindowClosed)
            } else {
                None
            }
        }
        Err(error) => {
            log::warn!("processing is held: {error}");
            Some(ProcessingHoldReason::UnreadablePolicy)
        }
    }
}

/// Live host hold reason for background analysis and local model standby.
pub fn processing_hold_reason(journal: &Path) -> Option<ProcessingHoldReason> {
    evaluate_processing_hold(
        journal,
        Timestamp::now(),
        battery::observe_battery(),
        wake::in_dark_wake(),
    )
}

/// An unreadable policy cannot authorize background analysis, a Mac's dark wake
/// holds it until the Mac fully wakes, and `pause_on_battery` holds it on battery.
pub fn processing_allowed(journal: &Path) -> bool {
    processing_hold_reason(journal).is_none()
}

pub fn policy_at(
    journal: &Path,
    now: Timestamp,
) -> Result<(ProcessingSettings, GateState), String> {
    let config = read_journal_config(journal)
        .map_err(|e| e.to_string())?
        .config
        .unwrap_or_default();
    let settings = processing_settings(&config)?;
    let reading = if settings.gate.display_powersave.enabled {
        display::observe_display()
    } else {
        DisplayPowersaveReading::UNAVAILABLE
    };
    Ok((
        settings,
        evaluate_drain_gate(
            settings,
            now.to_zoned_datetime(owner_zone(journal)).time(),
            reading,
        ),
    ))
}

pub fn is_deferred(journal: &Path) -> Result<bool, String> {
    let config = read_journal_config(journal)
        .map_err(|e| e.to_string())?
        .config
        .unwrap_or_default();
    Ok(processing_settings(&config)?.deferred)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processing_policy_uses_owner_zone_including_dst_and_ignores_provider() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("config")).unwrap();
        for provider in ["local", "openai", "google"] {
            std::fs::write(root.path().join("config/journal.json"), serde_json::json!({
                "identity":{"timezone":"America/Denver"}, "providers":{"active":{"provider":provider}},
                "processing":{"mode":"deferred","gate":{"time_window":{"start":"01:00","end":"02:00"}}}
            }).to_string()).unwrap();
            // Both occurrences of 01:30 during the fall fold are permitted.
            for (stamp, expected) in [
                ("2026-11-01T06:59:00Z", false),
                ("2026-11-01T07:30:00Z", true),
                ("2026-11-01T08:30:00Z", true),
                ("2026-11-01T09:00:00Z", false),
                ("2026-03-08T08:30:00Z", true),
                ("2026-03-08T09:00:00Z", false),
            ] {
                let (settings, gate) = policy_at(root.path(), stamp.parse().unwrap()).unwrap();
                assert!(settings.deferred);
                assert_eq!(gate.open, expected, "{stamp}, {provider}");
            }
        }
        std::fs::write(root.path().join("config/journal.json"), "{").unwrap();
        assert!(!processing_allowed(root.path()));
        assert!(is_deferred(root.path()).is_err());
    }

    #[test]
    fn pending_restore_holds_processing_and_clearing_it_restores_the_policy() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("config")).unwrap();
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::json!({
                "identity": {"timezone": "UTC"},
                "processing": {"mode": "normal"}
            })
            .to_string(),
        )
        .unwrap();
        let before = processing_allowed(root.path());
        let source =
            solstone_core_journal_io::whole_journal_restore::WholeJournalRestoreSource::Byo {
                repository: "repo".into(),
                backend: "s3".into(),
            };
        #[cfg(unix)]
        let record =
            solstone_core_journal_io::whole_journal_restore::publish_whole_journal_restore(
                root.path(),
                &source,
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                "/journal",
            )
            .expect("obligation");
        #[cfg(windows)]
        {
            // Seed reader state independently of the Unix mobile writer.
            use solstone_core_journal_io::whole_journal_restore::{
                WholeJournalRestore, WholeJournalRestoreReadiness, read_whole_journal_restore,
            };
            let bound = solstone_core_journal_io::JournalRoot::open(root.path()).unwrap();
            let record = WholeJournalRestore {
                settings_lineage: Vec::new(),
                v: 1,
                attempt: 1,
                root: bound.canonical_path().to_string_lossy().into_owned(),
                root_identity: bound.identity().observation_id(),
                source,
                snapshot_id: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
                    .into(),
                subtree: "/journal".into(),
            };
            std::fs::create_dir_all(root.path().join("health")).unwrap();
            std::fs::write(
                root.path()
                    .join("health")
                    .join("whole-journal-restore.json"),
                serde_json::to_vec(&record).unwrap(),
            )
            .unwrap();
            assert!(matches!(
                read_whole_journal_restore(root.path()),
                WholeJournalRestoreReadiness::Pending(_)
            ));
        }
        assert!(!processing_allowed(root.path()));
        #[cfg(unix)]
        solstone_core_journal_io::whole_journal_restore::clear_whole_journal_restore(
            root.path(),
            &record,
        )
        .expect("clear");
        #[cfg(windows)]
        std::fs::remove_file(
            root.path()
                .join("health")
                .join("whole-journal-restore.json"),
        )
        .unwrap();
        assert_eq!(processing_allowed(root.path()), before);
    }

    #[test]
    fn pause_on_battery_holds_processing_only_when_enabled_and_on_battery() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("config")).unwrap();
        let now: Timestamp = "2026-11-30T19:00:00Z".parse().unwrap();
        let on_batt = BatteryStatus {
            has_battery: true,
            on_battery: true,
        };
        let plugged_in = BatteryStatus {
            has_battery: true,
            on_battery: false,
        };

        // Default (pause_on_battery: false) allows processing on battery.
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::json!({
                "identity": {"timezone": "UTC"},
                "processing": {"mode": "realtime"}
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(
            evaluate_processing_hold(root.path(), now, on_batt, false),
            None
        );

        // Enabled: holds on battery, allows when plugged in.
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::json!({
                "identity": {"timezone": "UTC"},
                "processing": {"mode": "realtime", "pause_on_battery": true}
            })
            .to_string(),
        )
        .unwrap();
        assert_eq!(
            evaluate_processing_hold(root.path(), now, on_batt, false),
            Some(ProcessingHoldReason::PausedOnBattery)
        );
        assert_eq!(
            evaluate_processing_hold(root.path(), now, plugged_in, false),
            None
        );
    }
}
