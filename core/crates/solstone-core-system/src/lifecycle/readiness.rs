// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;

#[cfg(any(target_os = "linux", target_os = "macos"))]
use super::LifecycleError;

/// Shared with Python readiness validation.
pub const START_TIME_TOLERANCE_SECONDS: f64 = 1.5;

pub(super) const WINDOWS_PROCESS_INSTANCE_FIELD: &str = "windows_process_instance";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReadinessMarker {
    pub pid: u32,
    pub ready_at: f64,
    pub start_time: f64,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

#[cfg(any(target_os = "linux", target_os = "macos", windows, test))]
pub fn parse_marker(bytes: &[u8]) -> Option<ReadinessMarker> {
    serde_json::from_slice(bytes)
        .ok()
        .and_then(|marker: ReadinessMarker| {
            (marker.ready_at.is_finite() && marker.start_time.is_finite()).then_some(marker)
        })
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn wait_ready_with(
    journal: &Path,
    timeout: Duration,
    now: impl Fn() -> Duration,
    poll: impl FnMut(),
) -> Option<ReadinessMarker> {
    wait_ready_with_start_time(
        journal,
        timeout,
        now,
        poll,
        super::state::process_start_time_epoch_seconds,
    )
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn wait_ready_with_start_time(
    journal: &Path,
    timeout: Duration,
    now: impl Fn() -> Duration,
    mut poll: impl FnMut(),
    process_start_time: impl Fn(u32) -> Result<f64, LifecycleError>,
) -> Option<ReadinessMarker> {
    let start = now();
    loop {
        if readiness_is_valid_with_start_time(journal, &process_start_time) {
            return std::fs::read(journal.join("health/supervisor.ready"))
                .ok()
                .and_then(|bytes| parse_marker(&bytes));
        }
        if now().saturating_sub(start) >= timeout {
            return None;
        }
        poll();
    }
}

/// Readiness is unsupported on Android and iOS.
#[cfg(any(target_os = "android", target_os = "ios"))]
pub fn wait_ready(
    _journal: &Path,
    _timeout: Duration,
    _poll_interval: Duration,
) -> Option<ReadinessMarker> {
    log::debug!("supervisor readiness is unsupported on this platform");
    None
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn wait_ready(
    journal: &Path,
    timeout: Duration,
    poll_interval: Duration,
) -> Option<ReadinessMarker> {
    let start = std::time::Instant::now();
    wait_ready_with(
        journal,
        timeout,
        || start.elapsed(),
        || std::thread::sleep(poll_interval),
    )
}

#[cfg(windows)]
pub fn wait_ready(
    journal: &Path,
    timeout: Duration,
    poll_interval: Duration,
) -> Option<ReadinessMarker> {
    let start = std::time::Instant::now();
    loop {
        if readiness_is_valid(journal) {
            return std::fs::read(journal.join("health/supervisor.ready"))
                .ok()
                .and_then(|bytes| parse_marker(&bytes));
        }
        if start.elapsed() >= timeout {
            return None;
        }
        std::thread::sleep(poll_interval);
    }
}

/// The verdict on the supervisor process this journal's resident recorded at
/// boot in `health/supervisor.process_instance`: is that exact process alive?
///
/// This is the liveness answer for a caller outside the resident. ⛔ On
/// Windows it is the only one: the resident serves Callosum on a named pipe and
/// never creates `health/callosum.sock`, so testing that path reports "nothing
/// running" on every healthy install. A missing or unreadable record means no
/// resident has booted since the journal was last cleanly stopped.
pub fn recorded_supervisor_verdict(journal: impl AsRef<Path>) -> crate::process::InstanceVerdict {
    use crate::process::{InstanceVerdict, ProcessInstanceSource, SystemProcessInstanceSource};
    let path = journal
        .as_ref()
        .join("health")
        .join("supervisor.process_instance");
    let Ok(bytes) = std::fs::read(path) else {
        return InstanceVerdict::NotSameOrExited;
    };
    let Ok(instance) = serde_json::from_slice::<crate::process::ProcessInstance>(&bytes) else {
        return InstanceVerdict::NotSameOrExited;
    };
    SystemProcessInstanceSource.observe(&instance)
}

/// This journal's resident, as its boot record names it and as its own sync
/// heartbeat describes it: the host it runs on, its pid, and when it started.
///
/// A caller outside the resident uses this to tell the resident's heartbeat
/// apart from every other one. It exists only while the recorded process is
/// verifiably the one alive now, so a reused pid never stands in for it.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedResident {
    hostname: String,
    pid: u32,
    started_at: f64,
}

impl RecordedResident {
    /// The host name the resident writes into its heartbeat.
    pub fn hostname(&self) -> &str {
        &self.hostname
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    /// The resident's start, in epoch seconds.
    pub fn started_at(&self) -> f64 {
        self.started_at
    }

    /// The one heartbeat among `peers` that this resident wrote, if exactly
    /// one qualifies.
    ///
    /// A heartbeat qualifies when it is an authoritative v2 record naming
    /// this host and this pid, stamped no earlier than the resident started.
    /// From that start onward only the resident holds its pid on this host,
    /// so no other process here can have written such a record. Another
    /// machine that shares the host name and happens to share the pid is the
    /// one case these fields cannot rule out; it would also match, and when
    /// more than one heartbeat qualifies none is claimed.
    pub fn own_heartbeat<'a>(
        &self,
        peers: &'a [super::sync::SyncPeerObservation],
    ) -> Option<&'a std::ffi::OsStr> {
        let mut matching = peers.iter().filter(|peer| self.wrote(peer));
        let own = matching.next()?;
        matching
            .next()
            .is_none()
            .then_some(own.source_filename.as_os_str())
    }

    fn wrote(&self, peer: &super::sync::SyncPeerObservation) -> bool {
        let super::sync::HeartbeatClassification::SchemaV2(heartbeat) = &peer.classification else {
            return false;
        };
        heartbeat.pid == self.pid
            && heartbeat.hostname == self.hostname
            && heartbeat.wall_time.parse::<f64>().is_ok_and(|written| {
                written.is_finite() && written + START_TIME_TOLERANCE_SECONDS >= self.started_at
            })
    }
}

/// The resident this journal recorded at boot, if that exact process is alive.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn recorded_live_resident(journal: impl AsRef<Path>) -> Option<RecordedResident> {
    let health = journal.as_ref().join("health");
    let pid = std::fs::read_to_string(health.join("supervisor.pid"))
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()?;
    let recorded = std::fs::read_to_string(health.join("supervisor.start_time"))
        .ok()?
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())?;
    let actual = super::state::process_start_time_epoch_seconds(pid).ok()?;
    ((recorded - actual).abs() <= START_TIME_TOLERANCE_SECONDS).then(|| RecordedResident {
        hostname: super::hostname(),
        pid,
        started_at: actual,
    })
}

/// The resident this journal recorded at boot, if that exact process is alive.
#[cfg(windows)]
pub fn recorded_live_resident(journal: impl AsRef<Path>) -> Option<RecordedResident> {
    use crate::process::{InstanceVerdict, ProcessInstanceSource, SystemProcessInstanceSource};
    let bytes = std::fs::read(
        journal
            .as_ref()
            .join("health")
            .join(super::windows::SUPERVISOR_PROCESS_INSTANCE),
    )
    .ok()?;
    let instance = serde_json::from_slice::<crate::process::ProcessInstance>(&bytes).ok()?;
    let started_at = instance.birth.epoch_seconds()?;
    matches!(
        SystemProcessInstanceSource.observe(&instance),
        InstanceVerdict::SameLive { .. }
    )
    .then(|| RecordedResident {
        hostname: super::windows::hostname(),
        pid: instance.pid,
        started_at,
    })
}

/// No resident identity can be verified on this platform.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn recorded_live_resident(_journal: impl AsRef<Path>) -> Option<RecordedResident> {
    None
}

/// The journal's own live heartbeat filename among `peers`, for read-only
/// diagnostic reporting in `doctor`.
///
/// On Linux, verifies the active nonterminal parent-loss generation against
/// the live process's kernel boot ID, PID, start ticks and recorded v2
/// heartbeat filename so wall-clock jumps do not make `doctor` misreport the
/// journal's own supervisor as another writer. Where no exact ledger record
/// ever existed and no evidence conflicts, falls back to
/// [`recorded_live_resident`]. Conflicting or ambiguous evidence never falls
/// back to positive proof.
///
/// Strictly read-only: never creates files, directories or locks.
pub fn doctor_own_heartbeat(
    journal: impl AsRef<Path>,
    peers: &[super::sync::SyncPeerObservation],
) -> Option<&std::ffi::OsStr> {
    #[cfg(target_os = "linux")]
    {
        doctor_own_heartbeat_linux(
            journal.as_ref(),
            peers,
            &crate::process::SystemProcessInstanceSource,
            || recorded_live_resident(journal.as_ref()),
        )
    }
    #[cfg(not(target_os = "linux"))]
    {
        recorded_live_resident(journal.as_ref()).and_then(|resident| resident.own_heartbeat(peers))
    }
}

#[cfg(any(target_os = "linux", all(test, unix)))]
#[derive(Debug, PartialEq, Eq)]
enum LinuxDoctorResidentEvidence {
    Exact {
        pid: u32,
        filename: String,
        writer_id: super::sync::WriterId,
        run_id: super::sync::RunId,
    },
    LegacyFallback,
    Rejected,
}

#[cfg(any(target_os = "linux", all(test, unix)))]
fn classify_absent_active_generation(
    ledger: &super::parent_loss_ledger::ParentLossLedger,
) -> LinuxDoctorResidentEvidence {
    match std::fs::read_dir(ledger.root_path().join("generations")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            LinuxDoctorResidentEvidence::LegacyFallback
        }
        Ok(mut entries) => match entries.next() {
            None => LinuxDoctorResidentEvidence::LegacyFallback,
            Some(_) => LinuxDoctorResidentEvidence::Rejected,
        },
        Err(_) => LinuxDoctorResidentEvidence::Rejected,
    }
}

#[cfg(any(target_os = "linux", all(test, unix)))]
fn classify_linux_doctor_resident(
    journal: &Path,
    source: &dyn crate::process::ProcessInstanceSource,
) -> LinuxDoctorResidentEvidence {
    use super::parent_loss_ledger::{
        PARENT_LOSS_LEDGER_SCHEMA_V1, ParentLossLedger, ParentLossPhase,
    };

    let Ok(ledger) = ParentLossLedger::open(journal) else {
        return LinuxDoctorResidentEvidence::Rejected;
    };
    let active = match ledger.active_generation() {
        Ok(Some(active)) => active,
        Ok(None) => return classify_absent_active_generation(&ledger),
        Err(_) => return LinuxDoctorResidentEvidence::Rejected,
    };

    if active.schema != PARENT_LOSS_LEDGER_SCHEMA_V1
        || !matches!(
            active.phase,
            ParentLossPhase::Allocated
                | ParentLossPhase::Admitting
                | ParentLossPhase::RetiringAcknowledged
        )
    {
        return LinuxDoctorResidentEvidence::Rejected;
    }

    let Ok(Some(record)) = ledger.record(active.generation) else {
        return LinuxDoctorResidentEvidence::Rejected;
    };
    if record.schema != PARENT_LOSS_LEDGER_SCHEMA_V1
        || record.generation != active.generation
        || record.terminal.is_some()
        || record.closure.is_some()
        || record.sealed_ledger_digest.is_some()
    {
        return LinuxDoctorResidentEvidence::Rejected;
    }

    if active.supervisor.pid != record.supervisor.pid {
        return LinuxDoctorResidentEvidence::Rejected;
    }
    let Some((active_ticks, active_btime, active_clk_tck)) = active.supervisor.birth.linux_parts()
    else {
        return LinuxDoctorResidentEvidence::Rejected;
    };
    let Some((rec_ticks, rec_btime, rec_clk_tck)) = record.supervisor.birth.linux_parts() else {
        return LinuxDoctorResidentEvidence::Rejected;
    };
    let active_boot = active.supervisor.birth.linux_boot();
    let rec_boot = record.supervisor.birth.linux_boot();
    if active_ticks != rec_ticks
        || active_btime != rec_btime
        || active_clk_tck != rec_clk_tck
        || active_boot != rec_boot
    {
        return LinuxDoctorResidentEvidence::Rejected;
    }

    let pid = active.supervisor.pid;
    match std::fs::read_to_string(
        ledger
            .canonical_root()
            .join("health")
            .join("supervisor.pid"),
    ) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Ok(text) => {
            if text.trim().parse::<u32>().ok() != Some(pid) {
                return LinuxDoctorResidentEvidence::Rejected;
            }
        }
        Err(_) => return LinuxDoctorResidentEvidence::Rejected,
    }

    let crate::process::InspectResult::Present { instance: live, .. } = source.inspect(pid) else {
        return LinuxDoctorResidentEvidence::Rejected;
    };
    if live.pid != pid {
        return LinuxDoctorResidentEvidence::Rejected;
    }
    let Some((live_ticks, live_btime, live_clk_tck)) = live.birth.linux_parts() else {
        return LinuxDoctorResidentEvidence::Rejected;
    };
    if live_ticks != rec_ticks || live_clk_tck != rec_clk_tck {
        return LinuxDoctorResidentEvidence::Rejected;
    }

    // Never use `ProcessBirth::eq` here: it falls back to `btime` when either
    // side lacks a boot ID. Exact proof requires matching `Some(boot_id)` on
    // both sides (ignoring `btime` across clock steps); legacy boot-less
    // records without `supervisor_heartbeat` still require matching `btime`.
    match (rec_boot, live.birth.linux_boot()) {
        (Some(recorded), Some(observed)) if recorded == observed => {}
        (Some(_), _) => return LinuxDoctorResidentEvidence::Rejected,
        (None, _) => {
            if record.supervisor_heartbeat.is_some() || live_btime != rec_btime {
                return LinuxDoctorResidentEvidence::Rejected;
            }
        }
    }

    let Some(filename) = record.supervisor_heartbeat else {
        return LinuxDoctorResidentEvidence::LegacyFallback;
    };
    let Ok((writer_id, run_id)) = super::sync::parse_v2_heartbeat_filename(&filename) else {
        return LinuxDoctorResidentEvidence::Rejected;
    };
    LinuxDoctorResidentEvidence::Exact {
        pid,
        filename,
        writer_id,
        run_id,
    }
}

#[cfg(any(target_os = "linux", all(test, unix)))]
fn match_exact_v2_peer<'a>(
    peers: &'a [super::sync::SyncPeerObservation],
    pid: u32,
    filename: &str,
    writer_id: &super::sync::WriterId,
    run_id: &super::sync::RunId,
) -> Option<&'a std::ffi::OsStr> {
    let expected_name = std::ffi::OsStr::new(filename);
    let mut by_name = peers
        .iter()
        .filter(|peer| peer.source_filename.as_os_str() == expected_name);
    let own = by_name.next()?;
    if by_name.next().is_some() {
        return None;
    }
    let super::sync::HeartbeatClassification::SchemaV2(heartbeat) = &own.classification else {
        return None;
    };
    if heartbeat.schema != super::sync::HEARTBEAT_SCHEMA_V2
        || heartbeat.writer_id != *writer_id
        || heartbeat.run_id != *run_id
        || heartbeat.pid != pid
    {
        return None;
    }
    let duplicate_identity = peers.iter().any(|peer| {
        if std::ptr::eq(peer, own) {
            return false;
        }
        match &peer.classification {
            super::sync::HeartbeatClassification::SchemaV2(other)
            | super::sync::HeartbeatClassification::IdentityMismatch(other) => {
                other.writer_id == *writer_id && other.run_id == *run_id
            }
            _ => false,
        }
    });
    (!duplicate_identity).then_some(own.source_filename.as_os_str())
}

#[cfg(any(target_os = "linux", all(test, unix)))]
fn doctor_own_heartbeat_linux<'a, F>(
    journal: &Path,
    peers: &'a [super::sync::SyncPeerObservation],
    source: &dyn crate::process::ProcessInstanceSource,
    legacy_resident: F,
) -> Option<&'a std::ffi::OsStr>
where
    F: FnOnce() -> Option<RecordedResident>,
{
    match classify_linux_doctor_resident(journal, source) {
        LinuxDoctorResidentEvidence::Exact {
            pid,
            filename,
            writer_id,
            run_id,
        } => match_exact_v2_peer(peers, pid, &filename, &writer_id, &run_id),
        LinuxDoctorResidentEvidence::LegacyFallback => {
            legacy_resident().and_then(|resident| resident.own_heartbeat(peers))
        }
        LinuxDoctorResidentEvidence::Rejected => None,
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn readiness_is_valid(journal: impl AsRef<Path>) -> bool {
    readiness_is_valid_with_start_time(journal, super::state::process_start_time_epoch_seconds)
}

#[cfg(windows)]
pub fn readiness_is_valid(journal: impl AsRef<Path>) -> bool {
    let health = journal.as_ref().join("health");
    let Ok(marker_bytes) = std::fs::read(health.join("supervisor.ready")) else {
        return false;
    };
    let Some(marker) = parse_marker(&marker_bytes) else {
        return false;
    };
    let Ok(instance_bytes) = std::fs::read(health.join("supervisor.process_instance")) else {
        return false;
    };
    let Ok(instance) = serde_json::from_slice::<crate::process::ProcessInstance>(&instance_bytes)
    else {
        return false;
    };
    if !windows_marker_matches_instance(&marker, &instance) {
        return false;
    }
    matches!(
        crate::process::ProcessInstanceSource::observe(
            &crate::process::SystemProcessInstanceSource,
            &instance
        ),
        crate::process::InstanceVerdict::SameLive { .. }
    )
}

/// No resident identity can be verified on this platform.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn readiness_is_valid(_journal: impl AsRef<Path>) -> bool {
    false
}

#[cfg(any(windows, test))]
fn windows_marker_matches_instance(
    marker: &ReadinessMarker,
    instance: &crate::process::ProcessInstance,
) -> bool {
    let Some(value) = marker.extra.get(WINDOWS_PROCESS_INSTANCE_FIELD) else {
        return false;
    };
    serde_json::from_value::<crate::process::ProcessInstance>(value.clone()).is_ok_and(|bound| {
        bound.pid == marker.pid && bound == *instance && bound.birth.windows_filetime().is_some()
    })
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn readiness_is_valid_with_start_time(
    journal: impl AsRef<Path>,
    process_start_time: impl Fn(u32) -> Result<f64, LifecycleError>,
) -> bool {
    let health = journal.as_ref().join("health");
    let Ok(marker_bytes) = std::fs::read(health.join("supervisor.ready")) else {
        return false;
    };
    let Some(marker) = parse_marker(&marker_bytes) else {
        return false;
    };
    let Ok(pid) = std::fs::read_to_string(health.join("supervisor.pid")).and_then(|text| {
        text.trim()
            .parse::<u32>()
            .map_err(|_| std::io::Error::other("pid"))
    }) else {
        return false;
    };
    if marker.pid != pid {
        return false;
    }
    let Ok(recorded) =
        std::fs::read_to_string(health.join("supervisor.start_time")).and_then(|text| {
            text.trim()
                .parse::<f64>()
                .map_err(|_| std::io::Error::other("start"))
        })
    else {
        return false;
    };
    let Ok(actual) = process_start_time(pid) else {
        return false;
    };
    // Marker start_time is schema-only; pid-file identity is authoritative.
    (recorded - actual).abs() <= START_TIME_TOLERANCE_SECONDS
}

#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod tests {
    use std::cell::Cell;
    use std::time::Duration;

    use super::{ReadinessMarker, readiness_is_valid_with_start_time, wait_ready_with_start_time};

    #[test]
    fn ac3_ac8_injected_start_time_rejects_reused_pid() {
        let pid = std::process::id();
        let marker = ReadinessMarker {
            pid,
            ready_at: 1.0,
            start_time: 100.0,
            extra: serde_json::Map::new(),
        };
        let root = super::super::state::test_supervisor_journal(
            "readiness-probe",
            pid,
            100.0,
            Some(&marker),
        );
        assert!(readiness_is_valid_with_start_time(&root, |_| Ok(100.0)));
        assert!(!readiness_is_valid_with_start_time(&root, |_| Ok(101.6)));

        let ticks = Cell::new(0_u64);
        assert!(
            wait_ready_with_start_time(
                &root,
                Duration::from_secs(1),
                || Duration::from_secs(ticks.get()),
                || ticks.set(ticks.get() + 1),
                |_| Ok(101.6),
            )
            .is_none()
        );
        super::super::state::remove_test_supervisor_journal(root);
    }
}

#[cfg(test)]
mod windows_marker_identity_tests {
    use super::*;
    use crate::process::{ProcessBirth, ProcessInstance};

    #[test]
    fn exact_windows_birth_binds_readiness_even_when_pid_and_float_time_match() {
        let current = ProcessInstance {
            pid: 42,
            birth: ProcessBirth::windows(134_333_000_000_000_001),
        };
        let stale = ProcessInstance {
            pid: current.pid,
            birth: ProcessBirth::windows(134_333_000_000_000_000),
        };
        let mut marker = ReadinessMarker {
            pid: current.pid,
            ready_at: 2.0,
            start_time: 1.0,
            extra: Default::default(),
        };
        // Missing, malformed and unknown birth never become an unbound ready marker.
        assert!(!windows_marker_matches_instance(&marker, &current));
        marker.extra.insert(
            WINDOWS_PROCESS_INSTANCE_FIELD.into(),
            serde_json::json!("invalid"),
        );
        assert!(!windows_marker_matches_instance(&marker, &current));
        marker.extra.insert(
            WINDOWS_PROCESS_INSTANCE_FIELD.into(),
            serde_json::to_value(stale).unwrap(),
        );
        assert!(!windows_marker_matches_instance(&marker, &current));
        marker.extra.insert(
            WINDOWS_PROCESS_INSTANCE_FIELD.into(),
            serde_json::to_value(current).unwrap(),
        );
        assert!(windows_marker_matches_instance(&marker, &current));
        marker.pid += 1;
        assert!(!windows_marker_matches_instance(&marker, &current));
        marker.pid = current.pid;
        marker.extra.insert(
            WINDOWS_PROCESS_INSTANCE_FIELD.into(),
            serde_json::json!({"pid":current.pid,"birth":{"kind":"unknown"}}),
        );
        assert!(!windows_marker_matches_instance(&marker, &current));
    }
}

#[cfg(test)]
mod resident_heartbeat_tests {
    use std::ffi::{OsStr, OsString};

    use super::RecordedResident;
    use crate::lifecycle::sync::{
        HEARTBEAT_SCHEMA_V1, Heartbeat, HeartbeatClassification, HeartbeatV2, RunId,
        SyncPeerObservation, WriterId,
    };

    const STARTED_AT: f64 = 1_000.0;

    fn resident() -> RecordedResident {
        RecordedResident {
            hostname: "this-host".to_owned(),
            pid: 42,
            started_at: STARTED_AT,
        }
    }

    fn v2(name: &str, run: &str, hostname: &str, pid: u32, wall: f64) -> SyncPeerObservation {
        SyncPeerObservation {
            source_filename: OsString::from(name),
            classification: HeartbeatClassification::SchemaV2(HeartbeatV2::new(
                WriterId::parse("0123456789abcdef0123456789abcdef").unwrap(),
                RunId::parse(run).unwrap(),
                hostname.to_owned(),
                pid,
                wall.to_string(),
                "test".to_owned(),
                15,
                "/journal".to_owned(),
            )),
            heartbeat: None,
            is_live: true,
        }
    }

    const RUN_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const RUN_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn the_residents_own_heartbeat_is_found_among_others() {
        let peers = [
            v2("other.check", RUN_B, "other-host", 42, STARTED_AT + 10.0),
            v2("own.check", RUN_A, "this-host", 42, STARTED_AT + 10.0),
        ];
        assert_eq!(
            resident().own_heartbeat(&peers),
            Some(OsStr::new("own.check"))
        );
    }

    #[test]
    fn nothing_that_could_be_another_writer_is_claimed() {
        let later = STARTED_AT + 10.0;
        // Another machine, another process here, and a record written before
        // the resident started (a previous holder of the same pid).
        for peer in [
            v2("other-host.check", RUN_A, "other-host", 42, later),
            v2("other-pid.check", RUN_A, "this-host", 43, later),
            v2("earlier.check", RUN_A, "this-host", 42, STARTED_AT - 60.0),
        ] {
            assert_eq!(
                resident().own_heartbeat(std::slice::from_ref(&peer)),
                None,
                "{:?}",
                peer.source_filename
            );
        }
        let legacy = SyncPeerObservation {
            source_filename: OsString::from("legacy.check"),
            classification: HeartbeatClassification::SchemaV1(Heartbeat {
                schema: HEARTBEAT_SCHEMA_V1,
                machine_id: "machine".to_owned(),
                hostname: "this-host".to_owned(),
                pid: 42,
                wall_time: later.to_string(),
                solstone_version: "test".to_owned(),
                interval_seconds: 15,
                journal_path: "/journal".to_owned(),
            }),
            heartbeat: None,
            is_live: true,
        };
        assert_eq!(resident().own_heartbeat(&[legacy]), None);
    }

    #[test]
    fn two_candidates_claim_neither() {
        let peers = [
            v2("one.check", RUN_A, "this-host", 42, STARTED_AT + 10.0),
            v2("two.check", RUN_B, "this-host", 42, STARTED_AT + 20.0),
        ];
        assert_eq!(resident().own_heartbeat(&peers), None);
    }
}

#[cfg(all(test, unix))]
mod linux_doctor_own_heartbeat_tests {
    use std::collections::BTreeMap;
    use std::ffi::{OsStr, OsString};
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::{RecordedResident, doctor_own_heartbeat_linux};
    use crate::lifecycle::parent_loss_ledger::{
        ActiveGeneration, BootstrapReservation, PARENT_LOSS_LEDGER_SCHEMA_V1,
        ParentLossGenerationRecord, ParentLossPhase, ParentLossTerminalDisposition,
    };
    use crate::lifecycle::sync::{
        HEARTBEAT_SCHEMA_V1, HEARTBEAT_SCHEMA_V2, Heartbeat, HeartbeatClassification, HeartbeatV2,
        RunId, SyncPeerObservation, WriterId, v2_heartbeat_filename,
    };
    use crate::process::{
        ExecutionState, InspectResult, InstanceCensus, ProcessBirth, ProcessInstance,
        ProcessInstanceSource,
    };

    const BOOT_A: u128 = 0x1111_2222_3333_4444_5555_6666_7777_8888;
    const BOOT_B: u128 = 0x9999_aaaa_bbbb_cccc_dddd_eeee_ffff_0000;
    const PID: u32 = 4242;
    const TICKS: u64 = 123_456;
    const BTIME: u64 = 1_700_000_000;
    const CLK_TCK: u64 = 100;
    const OWN_WRITER: &str = "ffffffffffffffffffffffffffffffff";
    const OWN_RUN: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
    const FOREIGN_WRITER: &str = "0123456789abcdef0123456789abcdef";
    const FOREIGN_RUN: &str = "11111111111111111111111111111111";

    struct FakeSource {
        result: InspectResult,
    }

    impl FakeSource {
        fn present(instance: ProcessInstance) -> Self {
            Self {
                result: InspectResult::Present {
                    instance,
                    uid: 1000,
                    execution: ExecutionState::Running,
                    ppid: Some(1),
                    pgid: Some(instance.pid as i32),
                },
            }
        }
    }

    impl ProcessInstanceSource for FakeSource {
        fn inspect(&self, _pid: u32) -> InspectResult {
            self.result
        }

        fn census(&self) -> InstanceCensus {
            InstanceCensus::Complete(Vec::new())
        }
    }

    fn linux_instance(
        pid: u32,
        ticks: u64,
        btime: u64,
        clk_tck: u64,
        boot: Option<u128>,
    ) -> ProcessInstance {
        ProcessInstance {
            pid,
            birth: ProcessBirth::linux(ticks, btime, clk_tck).on_linux_boot(boot),
        }
    }

    fn own_filename() -> String {
        v2_heartbeat_filename(
            &WriterId::parse(OWN_WRITER).unwrap(),
            &RunId::parse(OWN_RUN).unwrap(),
        )
    }

    fn foreign_filename() -> String {
        v2_heartbeat_filename(
            &WriterId::parse(FOREIGN_WRITER).unwrap(),
            &RunId::parse(FOREIGN_RUN).unwrap(),
        )
    }

    fn v2_peer(
        filename: &str,
        writer: &str,
        run: &str,
        hostname: &str,
        pid: u32,
        wall: f64,
    ) -> SyncPeerObservation {
        SyncPeerObservation {
            source_filename: OsString::from(filename),
            classification: HeartbeatClassification::SchemaV2(HeartbeatV2::new(
                WriterId::parse(writer).unwrap(),
                RunId::parse(run).unwrap(),
                hostname.to_owned(),
                pid,
                wall.to_string(),
                "test".to_owned(),
                15,
                "/journal".to_owned(),
            )),
            heartbeat: None,
            is_live: true,
        }
    }

    fn write_ledger(
        journal: &Path,
        active: &ActiveGeneration,
        record: Option<&ParentLossGenerationRecord>,
    ) {
        let root = journal.join("health/parent-loss");
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("active-generation.json"),
            serde_json::to_vec(active).unwrap(),
        )
        .unwrap();
        if let Some(record) = record {
            let gen_dir = root.join("generations").join(record.generation.to_string());
            fs::create_dir_all(&gen_dir).unwrap();
            fs::write(
                gen_dir.join("record.json"),
                serde_json::to_vec(record).unwrap(),
            )
            .unwrap();
        }
    }

    fn active_and_record(
        supervisor: ProcessInstance,
        phase: ParentLossPhase,
        heartbeat: Option<String>,
    ) -> (ActiveGeneration, ParentLossGenerationRecord) {
        let active = ActiveGeneration {
            schema: PARENT_LOSS_LEDGER_SCHEMA_V1,
            generation: 7,
            coordinator: None,
            supervisor,
            enabled: Vec::new(),
            phase,
            reservation: BootstrapReservation::InitialAdmissionPersisted,
        };
        let record = ParentLossGenerationRecord {
            schema: PARENT_LOSS_LEDGER_SCHEMA_V1,
            generation: 7,
            coordinator: None,
            supervisor,
            sealed_ledger_digest: None,
            terminal: None,
            supervisor_heartbeat: heartbeat,
            closure: None,
        };
        (active, record)
    }

    fn matching_legacy_resident() -> Option<RecordedResident> {
        Some(RecordedResident {
            hostname: "this-host".to_owned(),
            pid: PID,
            started_at: BTIME as f64,
        })
    }

    fn snapshot_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
        fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let rel = path.strip_prefix(base).unwrap().display().to_string();
                if path.is_dir() {
                    out.insert(format!("{rel}/"), Vec::new());
                    walk(base, &path, out);
                } else {
                    out.insert(rel, fs::read(&path).unwrap_or_default());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(root, root, &mut out);
        out
    }

    #[test]
    fn exact_proof_survives_clock_drift_and_stays_read_only() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().join("journal");
        fs::create_dir_all(journal.join("health")).unwrap();
        fs::write(journal.join("health/supervisor.pid"), format!("{PID}\n")).unwrap();

        let recorded = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
        let (active, record) =
            active_and_record(recorded, ParentLossPhase::Admitting, Some(own_filename()));
        write_ledger(&journal, &active, Some(&record));

        // Forward +1 day then backward -1 hour: btime shifted by +82800s while
        // the heartbeat wall_time was stamped earlier than the shifted btime.
        let drifted_live = linux_instance(PID, TICKS, BTIME + 82_800, CLK_TCK, Some(BOOT_A));
        let source = FakeSource::present(drifted_live);
        let peer = v2_peer(
            &own_filename(),
            OWN_WRITER,
            OWN_RUN,
            "this-host",
            PID,
            (BTIME - 3_600) as f64,
        );

        let before = snapshot_tree(&journal);
        let own =
            doctor_own_heartbeat_linux(&journal, std::slice::from_ref(&peer), &source, || {
                panic!("exact match must not call legacy fallback")
            });
        assert_eq!(own, Some(OsStr::new(&own_filename())));
        assert_eq!(
            snapshot_tree(&journal),
            before,
            "helper must be strictly read-only"
        );

        // Also survives backward clock jump (-3600s) and RetiringAcknowledged.
        let backward_live = linux_instance(PID, TICKS, BTIME - 3_600, CLK_TCK, Some(BOOT_A));
        let (retiring_active, retiring_record) = active_and_record(
            recorded,
            ParentLossPhase::RetiringAcknowledged,
            Some(own_filename()),
        );
        write_ledger(&journal, &retiring_active, Some(&retiring_record));
        let own_retiring = doctor_own_heartbeat_linux(
            &journal,
            std::slice::from_ref(&peer),
            &FakeSource::present(backward_live),
            || panic!("exact match must not call legacy fallback"),
        );
        assert_eq!(own_retiring, Some(OsStr::new(&own_filename())));
    }

    #[test]
    fn reboot_and_pid_reuse_reject_without_legacy_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().join("journal");
        fs::create_dir_all(journal.join("health")).unwrap();
        let recorded = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
        let (active, record) =
            active_and_record(recorded, ParentLossPhase::Admitting, Some(own_filename()));
        write_ledger(&journal, &active, Some(&record));

        let peer = v2_peer(
            &own_filename(),
            OWN_WRITER,
            OWN_RUN,
            "this-host",
            PID,
            (BTIME + 50) as f64,
        );

        for (label, live) in [
            (
                "reboot: different boot_id, same pid and start_ticks",
                linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_B)),
            ),
            (
                "pid reuse: same boot_id and pid, different start_ticks",
                linux_instance(PID, TICKS + 1, BTIME, CLK_TCK, Some(BOOT_A)),
            ),
            (
                "clk_tck mismatch",
                linux_instance(PID, TICKS, BTIME, CLK_TCK * 2, Some(BOOT_A)),
            ),
            (
                "live missing boot_id",
                linux_instance(PID, TICKS, BTIME, CLK_TCK, None),
            ),
        ] {
            let legacy_called = AtomicBool::new(false);
            let result = doctor_own_heartbeat_linux(
                &journal,
                std::slice::from_ref(&peer),
                &FakeSource::present(live),
                || {
                    legacy_called.store(true, Ordering::SeqCst);
                    matching_legacy_resident()
                },
            );
            assert_eq!(result, None, "{label}");
            assert!(
                !legacy_called.load(Ordering::SeqCst),
                "{label} must not fall back"
            );
        }
    }

    #[test]
    fn two_writers_with_own_last_excludes_own_and_keeps_foreign() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().join("journal");
        fs::create_dir_all(&journal).unwrap();
        let recorded = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
        let (active, record) =
            active_and_record(recorded, ParentLossPhase::Admitting, Some(own_filename()));
        write_ledger(&journal, &active, Some(&record));

        // Own filename ("ffff...") sorts AFTER foreign ("0123...").
        assert!(own_filename() > foreign_filename());
        let peers = [
            v2_peer(
                &foreign_filename(),
                FOREIGN_WRITER,
                FOREIGN_RUN,
                "foreign-host",
                9_999,
                (BTIME + 10) as f64,
            ),
            v2_peer(
                &own_filename(),
                OWN_WRITER,
                OWN_RUN,
                "this-host",
                PID,
                (BTIME + 10) as f64,
            ),
        ];
        let own = doctor_own_heartbeat_linux(
            &journal,
            &peers,
            &FakeSource::present(linux_instance(
                PID,
                TICKS,
                BTIME + 86_400,
                CLK_TCK,
                Some(BOOT_A),
            )),
            || panic!("exact match must not call legacy fallback"),
        );
        assert_eq!(own, Some(OsStr::new(&own_filename())));
        let remaining: Vec<_> = peers
            .iter()
            .filter(|peer| Some(peer.source_filename.as_os_str()) != own)
            .collect();
        assert_eq!(remaining.len(), 1);
        assert_eq!(
            remaining[0].source_filename,
            OsString::from(foreign_filename())
        );
    }

    #[test]
    fn legacy_absence_and_pre_heartbeat_record_preserve_legacy_without_new_drift_exclusion() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().join("journal");
        fs::create_dir_all(&journal).unwrap();
        let peer = v2_peer(
            &own_filename(),
            OWN_WRITER,
            OWN_RUN,
            "this-host",
            PID,
            (BTIME + 10) as f64,
        );

        // Case A: no parent-loss ledger at all -> delegates to legacy.
        let own = doctor_own_heartbeat_linux(
            &journal,
            std::slice::from_ref(&peer),
            &FakeSource {
                result: InspectResult::Absent,
            },
            matching_legacy_resident,
        );
        assert_eq!(own, Some(OsStr::new(&own_filename())));

        // Missing proof under clock drift (legacy returns None) never authorizes exclusion.
        let drifted = doctor_own_heartbeat_linux(
            &journal,
            std::slice::from_ref(&peer),
            &FakeSource {
                result: InspectResult::Absent,
            },
            || None,
        );
        assert_eq!(drifted, None);

        // Case A with empty generations/ still delegates to legacy.
        fs::create_dir_all(journal.join("health/parent-loss/generations")).unwrap();
        let empty_gens = doctor_own_heartbeat_linux(
            &journal,
            std::slice::from_ref(&peer),
            &FakeSource {
                result: InspectResult::Absent,
            },
            matching_legacy_resident,
        );
        assert_eq!(empty_gens, Some(OsStr::new(&own_filename())));

        // Case B: pre-supervisor_heartbeat nonterminal record with matching live process.
        let recorded_booted = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
        let (active, record) = active_and_record(recorded_booted, ParentLossPhase::Admitting, None);
        write_ledger(&journal, &active, Some(&record));
        let legacy_booted = doctor_own_heartbeat_linux(
            &journal,
            std::slice::from_ref(&peer),
            &FakeSource::present(recorded_booted),
            matching_legacy_resident,
        );
        assert_eq!(legacy_booted, Some(OsStr::new(&own_filename())));
        // Same Case B under clock drift (legacy returns None) -> None.
        let legacy_booted_drift = doctor_own_heartbeat_linux(
            &journal,
            std::slice::from_ref(&peer),
            &FakeSource::present(linux_instance(
                PID,
                TICKS,
                BTIME + 86_400,
                CLK_TCK,
                Some(BOOT_A),
            )),
            || None,
        );
        assert_eq!(legacy_booted_drift, None);

        // Case B with boot-less legacy record and matching btime -> delegates to legacy.
        let recorded_bootless = linux_instance(PID, TICKS, BTIME, CLK_TCK, None);
        let (active_bl, record_bl) =
            active_and_record(recorded_bootless, ParentLossPhase::Admitting, None);
        write_ledger(&journal, &active_bl, Some(&record_bl));
        let legacy_bootless = doctor_own_heartbeat_linux(
            &journal,
            std::slice::from_ref(&peer),
            &FakeSource::present(recorded_bootless),
            matching_legacy_resident,
        );
        assert_eq!(legacy_bootless, Some(OsStr::new(&own_filename())));
    }

    #[test]
    fn conflicts_ambiguity_and_case_a_b_mismatches_reject_without_fallback() {
        let peer = v2_peer(
            &own_filename(),
            OWN_WRITER,
            OWN_RUN,
            "this-host",
            PID,
            (BTIME + 10) as f64,
        );
        let live_ok = FakeSource::present(linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A)));

        let assert_rejected = |label: &str,
                               journal: &Path,
                               peers: &[SyncPeerObservation],
                               source: &dyn ProcessInstanceSource| {
            let called = AtomicBool::new(false);
            let got = doctor_own_heartbeat_linux(journal, peers, source, || {
                called.store(true, Ordering::SeqCst);
                matching_legacy_resident()
            });
            assert_eq!(got, None, "{label}");
            assert!(!called.load(Ordering::SeqCst), "{label} must not fall back");
        };

        // Case A damaged: non-empty generations/ without active-generation.json.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            fs::create_dir_all(journal.join("health/parent-loss/generations/1")).unwrap();
            assert_rejected(
                "non-empty generations without active",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Case A damaged: generations is a regular file (NotADirectory).
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            fs::create_dir_all(journal.join("health/parent-loss")).unwrap();
            fs::write(journal.join("health/parent-loss/generations"), b"not a dir").unwrap();
            assert_rejected(
                "generations regular file",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Corrupt active-generation.json.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            fs::create_dir_all(journal.join("health/parent-loss")).unwrap();
            fs::write(
                journal.join("health/parent-loss/active-generation.json"),
                b"{",
            )
            .unwrap();
            assert_rejected(
                "corrupt active json",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Missing record.json when active-generation.json exists.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let sup = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
            let (active, _) =
                active_and_record(sup, ParentLossPhase::Admitting, Some(own_filename()));
            write_ledger(&journal, &active, None);
            assert_rejected(
                "missing record.json",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Sealed and Terminal phases.
        for phase in [ParentLossPhase::Sealed, ParentLossPhase::Terminal] {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let sup = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
            let (active, record) = active_and_record(sup, phase, Some(own_filename()));
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                &format!("phase {phase:?}"),
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Record carries terminal disposition or sealed digest or non-V1 schema.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let sup = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
            let (active, mut record) = active_and_record(sup, ParentLossPhase::Admitting, None);
            record.terminal = Some(ParentLossTerminalDisposition::RetiredExpected);
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "terminal disposition set on Case B",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );

            record.terminal = None;
            record.sealed_ledger_digest = Some("abc".to_owned());
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "sealed digest set on Case B",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );

            record.sealed_ledger_digest = None;
            record.schema = 99;
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "non-v1 record schema",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Case B asymmetric boot_id between active and record, live missing boot, and bootless btime mismatch.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let booted = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
            let bootless = linux_instance(PID, TICKS, BTIME, CLK_TCK, None);

            let (mut active, mut record) =
                active_and_record(booted, ParentLossPhase::Admitting, None);
            record.supervisor = bootless;
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "active booted vs record bootless",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );

            active.supervisor = bootless;
            record.supervisor = booted;
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "active bootless vs record booted",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );

            active.supervisor = booted;
            record.supervisor = booted;
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "Case B recorded Some(boot) vs live None",
                &journal,
                std::slice::from_ref(&peer),
                &FakeSource::present(bootless),
            );

            active.supervisor = bootless;
            record.supervisor = bootless;
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "Case B bootless stale btime",
                &journal,
                std::slice::from_ref(&peer),
                &FakeSource::present(linux_instance(PID, TICKS, BTIME + 5, CLK_TCK, None)),
            );
        }

        // Modern record (supervisor_heartbeat Some) missing boot_id.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let bootless = linux_instance(PID, TICKS, BTIME, CLK_TCK, None);
            let (active, record) =
                active_and_record(bootless, ParentLossPhase::Admitting, Some(own_filename()));
            write_ledger(&journal, &active, Some(&record));
            assert_rejected(
                "modern record without boot_id",
                &journal,
                std::slice::from_ref(&peer),
                &FakeSource::present(bootless),
            );
        }

        // Conflicting and malformed supervisor.pid.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let sup = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
            let (active, record) =
                active_and_record(sup, ParentLossPhase::Admitting, Some(own_filename()));
            write_ledger(&journal, &active, Some(&record));

            fs::write(journal.join("health/supervisor.pid"), "99999\n").unwrap();
            assert_rejected(
                "conflicting supervisor.pid",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );

            fs::write(journal.join("health/supervisor.pid"), "not-a-pid\n").unwrap();
            assert_rejected(
                "corrupt supervisor.pid",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Inspect Absent / Unverifiable and invalid heartbeat filename.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let sup = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
            let (active, record) =
                active_and_record(sup, ParentLossPhase::Admitting, Some(own_filename()));
            write_ledger(&journal, &active, Some(&record));

            assert_rejected(
                "inspect absent",
                &journal,
                std::slice::from_ref(&peer),
                &FakeSource {
                    result: InspectResult::Absent,
                },
            );
            assert_rejected(
                "inspect unverifiable",
                &journal,
                std::slice::from_ref(&peer),
                &FakeSource {
                    result: InspectResult::Unverifiable,
                },
            );

            let (active_bad, record_bad) = active_and_record(
                sup,
                ParentLossPhase::Admitting,
                Some("not-a-v2-heartbeat.check".to_owned()),
            );
            write_ledger(&journal, &active_bad, Some(&record_bad));
            assert_rejected(
                "invalid supervisor_heartbeat filename",
                &journal,
                std::slice::from_ref(&peer),
                &live_ok,
            );
        }

        // Peer ambiguity and mismatched classifications/fields.
        {
            let dir = tempfile::tempdir().unwrap();
            let journal = dir.path().join("journal");
            let sup = linux_instance(PID, TICKS, BTIME, CLK_TCK, Some(BOOT_A));
            let (active, record) =
                active_and_record(sup, ParentLossPhase::Admitting, Some(own_filename()));
            write_ledger(&journal, &active, Some(&record));

            // Duplicate filename.
            assert_rejected(
                "duplicate filename",
                &journal,
                &[peer.clone(), peer.clone()],
                &live_ok,
            );

            // Second file claiming same (writer_id, run_id) via SchemaV2 and IdentityMismatch.
            let dup_v2 = v2_peer(
                "other.check",
                OWN_WRITER,
                OWN_RUN,
                "this-host",
                PID,
                (BTIME + 10) as f64,
            );
            assert_rejected(
                "duplicate identity SchemaV2",
                &journal,
                &[peer.clone(), dup_v2],
                &live_ok,
            );

            let dup_mismatch = SyncPeerObservation {
                source_filename: OsString::from("other.check"),
                classification: HeartbeatClassification::IdentityMismatch(HeartbeatV2::new(
                    WriterId::parse(OWN_WRITER).unwrap(),
                    RunId::parse(OWN_RUN).unwrap(),
                    "this-host".to_owned(),
                    PID,
                    (BTIME + 10).to_string(),
                    "test".to_owned(),
                    15,
                    "/journal".to_owned(),
                )),
                heartbeat: None,
                is_live: true,
            };
            assert_rejected(
                "duplicate identity IdentityMismatch",
                &journal,
                &[peer.clone(), dup_mismatch],
                &live_ok,
            );

            // Own filename carries IdentityMismatch instead of SchemaV2.
            let own_mismatch = SyncPeerObservation {
                source_filename: OsString::from(own_filename()),
                classification: HeartbeatClassification::IdentityMismatch(HeartbeatV2::new(
                    WriterId::parse(OWN_WRITER).unwrap(),
                    RunId::parse(OWN_RUN).unwrap(),
                    "this-host".to_owned(),
                    PID,
                    (BTIME + 10).to_string(),
                    "test".to_owned(),
                    15,
                    "/journal".to_owned(),
                )),
                heartbeat: None,
                is_live: true,
            };
            assert_rejected(
                "own filename IdentityMismatch",
                &journal,
                &[own_mismatch],
                &live_ok,
            );

            // Own filename carries SchemaV1.
            let own_v1 = SyncPeerObservation {
                source_filename: OsString::from(own_filename()),
                classification: HeartbeatClassification::SchemaV1(Heartbeat {
                    schema: HEARTBEAT_SCHEMA_V1,
                    machine_id: "m".to_owned(),
                    hostname: "this-host".to_owned(),
                    pid: PID,
                    wall_time: (BTIME + 10).to_string(),
                    solstone_version: "test".to_owned(),
                    interval_seconds: 15,
                    journal_path: "/journal".to_owned(),
                }),
                heartbeat: None,
                is_live: true,
            };
            assert_rejected("own filename SchemaV1", &journal, &[own_v1], &live_ok);

            // Wrong pid, wrong run_id, wrong writer_id, wrong schema number.
            let wrong_pid = v2_peer(
                &own_filename(),
                OWN_WRITER,
                OWN_RUN,
                "this-host",
                PID + 1,
                (BTIME + 10) as f64,
            );
            assert_rejected("wrong pid in heartbeat", &journal, &[wrong_pid], &live_ok);

            let wrong_run = v2_peer(
                &own_filename(),
                OWN_WRITER,
                FOREIGN_RUN,
                "this-host",
                PID,
                (BTIME + 10) as f64,
            );
            assert_rejected(
                "wrong run_id in heartbeat",
                &journal,
                &[wrong_run],
                &live_ok,
            );

            let wrong_writer = v2_peer(
                &own_filename(),
                FOREIGN_WRITER,
                OWN_RUN,
                "this-host",
                PID,
                (BTIME + 10) as f64,
            );
            assert_rejected(
                "wrong writer_id in heartbeat",
                &journal,
                &[wrong_writer],
                &live_ok,
            );

            let mut wrong_schema_hb = HeartbeatV2::new(
                WriterId::parse(OWN_WRITER).unwrap(),
                RunId::parse(OWN_RUN).unwrap(),
                "this-host".to_owned(),
                PID,
                (BTIME + 10).to_string(),
                "test".to_owned(),
                15,
                "/journal".to_owned(),
            );
            wrong_schema_hb.schema = HEARTBEAT_SCHEMA_V2 + 1;
            let wrong_schema = SyncPeerObservation {
                source_filename: OsString::from(own_filename()),
                classification: HeartbeatClassification::SchemaV2(wrong_schema_hb),
                heartbeat: None,
                is_live: true,
            };
            assert_rejected(
                "wrong schema in heartbeat",
                &journal,
                &[wrong_schema],
                &live_ok,
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn real_linux_proc_falsifies_legacy_drift_and_passes_production_helper() {
        use super::{doctor_own_heartbeat, recorded_live_resident};
        use crate::process::SystemProcessInstanceSource;

        let pid = std::process::id();
        let InspectResult::Present { instance: live, .. } =
            SystemProcessInstanceSource.inspect(pid)
        else {
            panic!("current Linux process must be inspectable");
        };
        let (ticks, btime, clk_tck) = live.birth.linux_parts().expect("Linux birth parts");
        let boot = live.birth.linux_boot().expect("Linux boot_id");
        let actual_start = crate::lifecycle::state::process_start_time_epoch_seconds(pid)
            .expect("current process start time");

        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path().join("journal");
        let health = journal.join("health");
        fs::create_dir_all(&health).unwrap();
        fs::write(health.join("supervisor.pid"), format!("{pid}\n")).unwrap();
        fs::write(
            health.join("supervisor.start_time"),
            format!("{actual_start:.6}\n"),
        )
        .unwrap();

        let peer = v2_peer(
            &own_filename(),
            OWN_WRITER,
            OWN_RUN,
            &crate::lifecycle::local_hostname(),
            pid,
            actual_start + 30.0,
        );

        // Positive control: unshifted start_time passes legacy recorded_live_resident.
        assert_eq!(
            recorded_live_resident(&journal)
                .and_then(|resident| resident.own_heartbeat(std::slice::from_ref(&peer))),
            Some(OsStr::new(&own_filename()))
        );

        // Now shift wall-clock start_time and ledger btime as on +1d / -1h clock steps.
        for shift in [-86_400_i64, 3_600_i64] {
            let shifted_start = actual_start + shift as f64;
            let shifted_btime = btime.saturating_add_signed(shift);
            fs::write(
                health.join("supervisor.start_time"),
                format!("{shifted_start:.6}\n"),
            )
            .unwrap();
            let recorded = linux_instance(pid, ticks, shifted_btime, clk_tck, Some(boot));
            let (active, record) =
                active_and_record(recorded, ParentLossPhase::Admitting, Some(own_filename()));
            write_ledger(&journal, &active, Some(&record));

            // Baseline falsification: legacy epoch check breaks under the shift.
            assert_eq!(
                recorded_live_resident(&journal),
                None,
                "legacy recorded_live_resident should fail under {shift}s shift"
            );
            // Production doctor_own_heartbeat still proves identity via boot_id + ticks + heartbeat.
            assert_eq!(
                doctor_own_heartbeat(&journal, std::slice::from_ref(&peer)),
                Some(OsStr::new(&own_filename())),
                "doctor_own_heartbeat must survive {shift}s shift"
            );
        }
    }
}
