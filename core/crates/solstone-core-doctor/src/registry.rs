// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
use crate::{
    checks,
    context::CheckContext,
    vocabulary::{Check, Platform, RunnerResult, Severity},
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Battery {
    Journal,
    JournalReadiness,
}

pub type Runner = fn(&CheckContext, Check) -> RunnerResult;

#[derive(Clone, Copy)]
pub struct RegistryEntry {
    pub check: Check,
    pub runner: Runner,
}

/// Every platform the journal runs on. A check whose question has no answer
/// on one of them says so in its own row rather than being gated here.
const ALL: &[Platform] = &[Platform::Linux, Platform::Darwin, Platform::Windows];
const DARWIN: &[Platform] = &[Platform::Darwin];

#[cfg(any(unix, windows))]
const CHECK_STORAGE_PRIVACY: Check = Check {
    name: "storage_privacy",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_BACKUP_STATUS: Check = Check {
    name: "backup_status",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_CONFIG: Check = Check {
    name: "config_dir_readable",
    severity: Severity::Blocker,
    platforms: ALL,
};
const CHECK_WRITABLE: Check = Check {
    name: "journal_dir_writable",
    severity: Severity::Blocker,
    platforms: ALL,
};
const CHECK_SERVICE: Check = Check {
    name: "service_running",
    severity: Severity::Blocker,
    platforms: ALL,
};
const CHECK_CONFLICT: Check = Check {
    name: "supervisor_conflict",
    severity: Severity::Blocker,
    platforms: DARWIN,
};
const CHECK_PLIST: Check = Check {
    name: "launchd_stale_plist",
    severity: Severity::Advisory,
    platforms: DARWIN,
};
const CHECK_DISK_SPACE: Check = Check {
    name: "disk_space",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_JOURNAL_DISK_SPACE: Check = Check {
    name: "journal_disk_space",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_SERVICE_IDENTITY: Check = Check {
    name: "service_identity",
    severity: Severity::Blocker,
    platforms: ALL,
};
// A mac has no `solstone` on its PATH by design: the journal app's admin terminal
// provides the commands, and nothing writes ~/.local/bin there.
const CHECK_LOCAL_BIN_SOLSTONE_REACHABLE: Check = Check {
    name: "local_bin_solstone_reachable",
    severity: Severity::Advisory,
    platforms: &[Platform::Linux, Platform::Windows],
};
const CHECK_SYNC: Check = Check {
    name: "journal_sync",
    severity: Severity::Blocker,
    platforms: ALL,
};
const CHECK_CAUGHT_UP: Check = Check {
    name: "journal_caught_up",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_SOURCES_READABLE: Check = Check {
    name: "journal_sources_readable",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_TASK_PACE: Check = Check {
    name: "task_pace",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_SENSE_DISPATCH: Check = Check {
    name: "sense_dispatch",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_BRAIN: Check = Check {
    name: "brain",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_CAPTURE: Check = Check {
    name: "capture_health",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_CLIENT_BINDING: Check = Check {
    name: "client_binding",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_CLIENT_DELIVERY: Check = Check {
    name: "client_delivery_stall",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_CLIENT_INGEST: Check = Check {
    name: "client_ingest_health",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_DEVICE_DAY_LISTING: Check = Check {
    name: "device_day_listing",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_FACET_ROUTING: Check = Check {
    name: "facet_routing",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_CLIENT_TRANSPORT_REFUSAL: Check = Check {
    name: "client_transport_refusal",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_ORPHAN: Check = Check {
    name: "orphan_segment_pdf",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_DEFAULT_STT: Check = Check {
    name: "default_stt_ready",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_CPP_STT: Check = Check {
    name: "parakeet_cpp_stt_ready",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_SPEAKERS: Check = Check {
    name: "speakers_analyze_installation",
    severity: Severity::Blocker,
    platforms: ALL,
};
const CHECK_VAD_RUNTIME: Check = Check {
    name: "vad_runtime_ready",
    severity: Severity::Blocker,
    platforms: ALL,
};
const CHECK_SKILLS: Check = Check {
    name: "skill_state",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_UNRETRYABLE_TRANSCRIBE_INPUT: Check = Check {
    name: "unretryable_transcribe_input",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_JOURNAL_DURABILITY: Check = Check {
    name: "journal_durability",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_SEARCH_INDEX: Check = Check {
    name: "search_index",
    severity: Severity::Advisory,
    platforms: ALL,
};
const CHECK_TASK_QUEUE_HOLDS: Check = Check {
    name: "task_queue_holds",
    severity: Severity::Advisory,
    platforms: ALL,
};

pub static JOURNAL: &[RegistryEntry] = &[
    #[cfg(any(unix, windows))]
    RegistryEntry {
        check: CHECK_STORAGE_PRIVACY,
        runner: checks::storage_privacy::run,
    },
    RegistryEntry {
        check: CHECK_BACKUP_STATUS,
        runner: checks::backup_status::run,
    },
    RegistryEntry {
        check: CHECK_DISK_SPACE,
        runner: checks::disk_space::run,
    },
    RegistryEntry {
        check: CHECK_JOURNAL_DISK_SPACE,
        runner: checks::journal_disk_space::run,
    },
    RegistryEntry {
        check: CHECK_CONFIG,
        runner: checks::config_dir_readable::run,
    },
    RegistryEntry {
        check: CHECK_WRITABLE,
        runner: checks::journal_dir_writable::journal,
    },
    RegistryEntry {
        check: CHECK_CONFLICT,
        runner: checks::supervisor_conflict::run,
    },
    RegistryEntry {
        check: CHECK_SERVICE_IDENTITY,
        runner: checks::service_identity::run,
    },
    RegistryEntry {
        check: CHECK_SERVICE,
        runner: checks::service_running::run,
    },
    RegistryEntry {
        check: CHECK_SYNC,
        runner: checks::journal_sync::run,
    },
    RegistryEntry {
        check: CHECK_CAUGHT_UP,
        runner: checks::journal_caught_up::run,
    },
    RegistryEntry {
        check: CHECK_SOURCES_READABLE,
        runner: checks::journal_sources_readable::run,
    },
    RegistryEntry {
        check: CHECK_TASK_PACE,
        runner: checks::task_pace::run,
    },
    RegistryEntry {
        check: CHECK_SENSE_DISPATCH,
        runner: checks::sense_dispatch::run,
    },
    RegistryEntry {
        check: CHECK_BRAIN,
        runner: checks::brain::run,
    },
    RegistryEntry {
        check: CHECK_CAPTURE,
        runner: checks::capture_health::run,
    },
    RegistryEntry {
        check: CHECK_CLIENT_BINDING,
        runner: checks::client_binding::run,
    },
    RegistryEntry {
        check: CHECK_CLIENT_DELIVERY,
        runner: checks::client_delivery_stall::run,
    },
    RegistryEntry {
        check: CHECK_CLIENT_INGEST,
        runner: checks::client_ingest_health::run,
    },
    RegistryEntry {
        check: CHECK_DEVICE_DAY_LISTING,
        runner: checks::device_day_listing::run,
    },
    RegistryEntry {
        check: CHECK_FACET_ROUTING,
        runner: checks::facet_routing::run,
    },
    RegistryEntry {
        check: CHECK_CLIENT_TRANSPORT_REFUSAL,
        runner: checks::client_transport_refusal::run,
    },
    RegistryEntry {
        check: CHECK_ORPHAN,
        runner: checks::orphan_segment_pdf::run,
    },
    RegistryEntry {
        check: CHECK_PLIST,
        runner: checks::launchd_stale_plist::run,
    },
    RegistryEntry {
        check: CHECK_DEFAULT_STT,
        runner: checks::default_stt_ready::run,
    },
    RegistryEntry {
        check: CHECK_CPP_STT,
        runner: checks::parakeet_cpp_stt_ready::run,
    },
    RegistryEntry {
        check: CHECK_SPEAKERS,
        runner: checks::speakers_analyze_installation::run,
    },
    RegistryEntry {
        check: CHECK_VAD_RUNTIME,
        runner: checks::vad_runtime_ready::run,
    },
    RegistryEntry {
        check: CHECK_SKILLS,
        runner: checks::skill_state::run,
    },
    RegistryEntry {
        check: CHECK_UNRETRYABLE_TRANSCRIBE_INPUT,
        runner: checks::unretryable_transcribe_input::run,
    },
    RegistryEntry {
        check: CHECK_JOURNAL_DURABILITY,
        runner: checks::journal_durability::run,
    },
    RegistryEntry {
        check: CHECK_SEARCH_INDEX,
        runner: checks::search_index::run,
    },
    RegistryEntry {
        check: CHECK_TASK_QUEUE_HOLDS,
        runner: checks::task_queue_holds::run,
    },
];

pub static READINESS: &[RegistryEntry] = &[
    RegistryEntry {
        check: CHECK_LOCAL_BIN_SOLSTONE_REACHABLE,
        runner: checks::local_bin_solstone_reachable::run,
    },
    RegistryEntry {
        check: CHECK_DISK_SPACE,
        runner: checks::disk_space::run,
    },
    RegistryEntry {
        check: CHECK_WRITABLE,
        runner: checks::journal_dir_writable::readiness,
    },
    RegistryEntry {
        check: CHECK_DEFAULT_STT,
        runner: checks::default_stt_ready::run,
    },
    RegistryEntry {
        check: CHECK_CPP_STT,
        runner: checks::parakeet_cpp_stt_ready::run,
    },
    RegistryEntry {
        check: CHECK_SPEAKERS,
        runner: checks::speakers_analyze_installation::run,
    },
    RegistryEntry {
        check: CHECK_VAD_RUNTIME,
        runner: checks::vad_runtime_ready::run,
    },
];

pub fn entries(battery: Battery) -> &'static [RegistryEntry] {
    match battery {
        Battery::Journal => JOURNAL,
        Battery::JournalReadiness => READINESS,
    }
}

pub fn lookup(b: Battery, name: &str) -> Option<&'static RegistryEntry> {
    entries(b).iter().find(|e| e.check.name == name)
}

pub fn union_names() -> BTreeSet<&'static str> {
    JOURNAL
        .iter()
        .chain(READINESS)
        .map(|e| e.check.name)
        .collect()
}
