// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NativeProcessSpec {
    pub(crate) token: &'static str,
    pub(crate) binary: &'static str,
    pub(crate) preset_argv: &'static [&'static str],
}

/// Forwarded `solstone journal <cmd>` process verbs and their sibling native
/// binary and fixed argument prefix. Order in this table sets the order shown
/// under `service and pipeline commands:` in `solstone journal --help`.
pub(crate) const NATIVE_PROCESS_SPECS: &[NativeProcessSpec] = &[
    NativeProcessSpec {
        token: "backup",
        binary: "solstone-core",
        preset_argv: &["backup"],
    },
    NativeProcessSpec {
        token: "importer",
        binary: "solstone-core",
        preset_argv: &["importer"],
    },
    NativeProcessSpec {
        token: "think",
        binary: "solstone-core",
        preset_argv: &["think"],
    },
    NativeProcessSpec {
        token: "start",
        binary: "solstone-core",
        preset_argv: &["start"],
    },
    NativeProcessSpec {
        token: "supervisor",
        binary: "solstone-core",
        preset_argv: &["supervisor"],
    },
    NativeProcessSpec {
        token: "schedule",
        binary: "solstone-core",
        preset_argv: &["schedule"],
    },
    NativeProcessSpec {
        token: "maintenance",
        binary: "solstone-core",
        preset_argv: &["maintenance"],
    },
    NativeProcessSpec {
        token: "top",
        binary: "solstone-core",
        preset_argv: &["top"],
    },
    NativeProcessSpec {
        token: "health",
        binary: "solstone-core",
        preset_argv: &["health"],
    },
    NativeProcessSpec {
        token: "doctor",
        binary: "solstone-core",
        preset_argv: &["doctor"],
    },
    NativeProcessSpec {
        token: "check",
        binary: "solstone-core",
        preset_argv: &["check"],
    },
    NativeProcessSpec {
        token: "contract",
        binary: "solstone-core",
        preset_argv: &["contract"],
    },
    NativeProcessSpec {
        token: "config",
        binary: "solstone-core",
        preset_argv: &["config"],
    },
    NativeProcessSpec {
        token: "install-models",
        binary: "solstone-core",
        preset_argv: &["install-models"],
    },
    NativeProcessSpec {
        token: "install-provider",
        binary: "solstone-core",
        preset_argv: &["install-provider"],
    },
    NativeProcessSpec {
        token: "thinking",
        binary: "solstone-core",
        preset_argv: &["thinking"],
    },
    NativeProcessSpec {
        token: "settings",
        binary: "solstone-core",
        preset_argv: &["settings"],
    },
    NativeProcessSpec {
        token: "streams",
        binary: "solstone-core",
        preset_argv: &["streams"],
    },
    NativeProcessSpec {
        token: "segment",
        binary: "solstone-core",
        preset_argv: &["segment"],
    },
    NativeProcessSpec {
        token: "journal-stats",
        binary: "solstone-core",
        preset_argv: &["journal-stats"],
    },
    NativeProcessSpec {
        token: "reprocess",
        binary: "solstone-core",
        preset_argv: &["reprocess"],
    },
    NativeProcessSpec {
        token: "backfill-processing-records",
        binary: "solstone-core",
        preset_argv: &["backfill-processing-records"],
    },
    NativeProcessSpec {
        token: "backfill-facet-ids",
        binary: "solstone-core",
        preset_argv: &["backfill-facet-ids"],
    },
    NativeProcessSpec {
        token: "transcribe",
        binary: "solstone-core",
        preset_argv: &["transcribe"],
    },
    NativeProcessSpec {
        token: "describe",
        binary: "solstone-core-describe",
        preset_argv: &["--describe"],
    },
    NativeProcessSpec {
        token: "depict",
        binary: "solstone-core-depict",
        preset_argv: &[],
    },
    NativeProcessSpec {
        token: "sense",
        binary: "solstone-core",
        preset_argv: &["sense"],
    },
    NativeProcessSpec {
        token: "grab",
        binary: "solstone-core",
        preset_argv: &["grab"],
    },
    NativeProcessSpec {
        token: "brain",
        binary: "solstone-core",
        preset_argv: &["\u{1f}solstone-journal-brain-owner-v1", "brain"],
    },
    NativeProcessSpec {
        token: "facet-candidates",
        binary: "solstone-core",
        preset_argv: &["facet-candidates"],
    },
    NativeProcessSpec {
        token: "cortex",
        binary: "solstone-core",
        preset_argv: &["cortex"],
    },
    NativeProcessSpec {
        token: "talent",
        binary: "solstone-core",
        preset_argv: &["talent"],
    },
    NativeProcessSpec {
        token: "share",
        binary: "solstone-core",
        preset_argv: &["share"],
    },
    NativeProcessSpec {
        token: "experiences",
        binary: "solstone-core",
        preset_argv: &["experiences"],
    },
    NativeProcessSpec {
        token: "spl",
        binary: "solstone-core",
        preset_argv: &["spl", "service"],
    },
    NativeProcessSpec {
        token: "mcp",
        binary: "solstone-core",
        preset_argv: &["mcp"],
    },
    NativeProcessSpec {
        token: "navigate",
        binary: "solstone-core",
        preset_argv: &["navigate"],
    },
    NativeProcessSpec {
        token: "open",
        binary: "solstone-core",
        preset_argv: &["open"],
    },
    NativeProcessSpec {
        token: "heartbeat",
        binary: "solstone-core",
        preset_argv: &["heartbeat"],
    },
    NativeProcessSpec {
        token: "convey",
        binary: "solstone-core",
        preset_argv: &["convey"],
    },
    NativeProcessSpec {
        token: "service",
        binary: "solstone-core",
        preset_argv: &["service"],
    },
    NativeProcessSpec {
        token: "setup",
        binary: "solstone-core",
        preset_argv: &["setup"],
    },
    NativeProcessSpec {
        token: "up",
        binary: "solstone-core",
        preset_argv: &["up"],
    },
    NativeProcessSpec {
        token: "down",
        binary: "solstone-core",
        preset_argv: &["down"],
    },
];

pub(crate) fn native_process_spec_for(token: &str) -> Option<&'static NativeProcessSpec> {
    NATIVE_PROCESS_SPECS.iter().find(|spec| spec.token == token)
}

pub(crate) fn process_tokens() -> impl Iterator<Item = &'static str> {
    NATIVE_PROCESS_SPECS.iter().map(|spec| spec.token)
}
