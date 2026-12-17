// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure rendering and managed-unit verification primitives for Solstone launchd and systemd service units.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

mod env;
mod plist;
mod plist_managed;
mod systemd;
mod windows_action;
mod windows_switch;
mod windows_task;
mod windows_task_readback;
mod windows_task_reason;
mod windows_update;

pub use env::build_service_environment;
pub use plist::{
    is_exact_legacy_launchd_plist, launchd_plist_port, launchd_plist_start_program,
    render_launchd_plist,
};
pub use plist_managed::{
    SERVICE_UNIT_BYTE_LIMIT, expected_service_launchers, is_managed_launchd_plist,
    managed_service_command_tail,
};
pub use systemd::{
    SERVICE_STOP_TIMEOUT_SECONDS, is_exact_legacy_systemd_unit, render_systemd_unit,
    systemd_unit_port, systemd_unit_start_program,
};
pub use windows_task::{
    WINDOWS_TASK_RECOVERY_INTERVAL, WindowsRegistrationProfile, WindowsTaskInput,
    WindowsTaskProfile, render_windows_task_xml, windows_registration_profile,
};

pub use windows_action::{
    WINDOWS_COMMAND_LINE_LIMIT, WindowsServiceAction, decode_windows_task_arguments,
    encode_windows_task_arguments, powershell_encoded_length, powershell_wire_script,
};

pub use windows_switch::{
    WindowsRunState, WindowsRunWait, WindowsSwitchNamed, WindowsSwitchQuiesce, WindowsSwitchRecord,
    WindowsSwitchSide, WindowsSwitchUndo, WindowsSwitchUndoSteps, windows_switch_undo,
    windows_wait_ready_or_ended,
};

pub use windows_task_readback::{
    WindowsTaskDefinition, decode_windows_task_xml, encode_windows_task_xml,
    parse_windows_task_xml, windows_registration_is_current,
};

pub use windows_task_reason::{
    WINDOWS_TASK_FAILURE_SCHEMA, windows_task_failure_reason, windows_task_supplied_reason,
};

pub use windows_update::{
    OwnerRunIntent, WINDOWS_UPDATE_INTENT_SCHEMA, WindowsRegistrationUpdateSteps,
    WindowsServiceUpdatePlan, WindowsUpdateQuiesce, WindowsUpdateRestore,
    parse_windows_update_intent, windows_service_update_plan, windows_update_intent_bytes,
    windows_update_present_registration, windows_update_quiesce, windows_update_restore,
    windows_update_stop_failure_restore,
};
