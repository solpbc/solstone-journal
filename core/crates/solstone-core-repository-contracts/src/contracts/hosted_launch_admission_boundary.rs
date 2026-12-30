// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Hosted-generation service descendants may enter the process boundary only
//! through provenance-aware authority launch APIs. This intentionally scans
//! the closed service-like inventory rather than one-shot implementation
//! helpers owned by an already-admitted descendant.

use std::collections::BTreeSet;

const CORE_MAIN: &str = include_str!("../../../solstone-core/src/main.rs");
const SUPERVISOR_MOD: &str = include_str!("../../../solstone-core/src/supervisor/mod.rs");
const CORTEX_MOD: &str = include_str!("../../../solstone-core-cortex/src/lib.rs");
const SENSE_MOD: &str = include_str!("../../../solstone-core-sense/src/lib.rs");
const CONVEY_SHELL: &str = include_str!("../../../solstone-core-convey-shell/src/lib.rs");
const SPL_MOD: &str = include_str!("../../../solstone-core-spl/src/lib.rs");

// Keep this complete with the direct module declarations in the crate roots
// above. The coverage test below is deliberately bidirectional: a new module
// cannot silently become a hosted-launch blind spot.
const SCANNED_MODULE_SOURCES: &[(&str, &str, &str)] = &[
    // Extracted discovery keeps its no-process-launch boundary.
    (
        "think-cli",
        "planner",
        include_str!("../../../solstone-core-think-cli/src/planner.rs"),
    ),
    (
        "core",
        "brain_owner",
        include_str!("../../../solstone-core/src/brain_owner.rs"),
    ),
    (
        "core",
        "check",
        include_str!("../../../solstone-core/src/check.rs"),
    ),
    (
        "core",
        "config",
        include_str!("../../../solstone-core/src/config.rs"),
    ),
    (
        "core",
        "contract",
        include_str!("../../../solstone-core/src/contract/mod.rs"),
    ),
    (
        "core",
        "experiences_cli",
        include_str!("../../../solstone-core/src/experiences_cli.rs"),
    ),
    (
        "core",
        "facet_candidates",
        include_str!("../../../solstone-core/src/facet_candidates.rs"),
    ),
    (
        "core",
        "health",
        include_str!("../../../solstone-core/src/health.rs"),
    ),
    (
        "core",
        "health_logs",
        include_str!("../../../solstone-core/src/health_logs.rs"),
    ),
    (
        "core",
        "heartbeat",
        include_str!("../../../solstone-core/src/heartbeat.rs"),
    ),
    (
        "core",
        "heartbeat_pid_windows",
        include_str!("../../../solstone-core/src/heartbeat_pid_windows.rs"),
    ),
    (
        "core",
        "host_copy",
        include_str!("../../../solstone-core/src/host_copy.rs"),
    ),
    (
        "core",
        "importer_desktop",
        include_str!("../../../solstone-core/src/importer_desktop.rs"),
    ),
    (
        "core",
        "install_models",
        include_str!("../../../solstone-core/src/install_models.rs"),
    ),
    (
        "core",
        "install_provider",
        include_str!("../../../solstone-core/src/install_provider.rs"),
    ),
    (
        "core",
        "journal_route",
        include_str!("../../../solstone-core/src/journal_route/mod.rs"),
    ),
    (
        "core",
        "mcp_connect",
        include_str!("../../../solstone-core/src/mcp_connect.rs"),
    ),
    (
        "core",
        "navigate",
        include_str!("../../../solstone-core/src/navigate.rs"),
    ),
    (
        "core",
        "open",
        include_str!("../../../solstone-core/src/open.rs"),
    ),
    (
        "core",
        "service",
        include_str!("../../../solstone-core/src/service.rs"),
    ),
    (
        "core",
        "service_capture",
        include_str!("../../../solstone-core/src/service_capture.rs"),
    ),
    (
        "core",
        "service_capture_windows",
        include_str!("../../../solstone-core/src/service_capture_windows.rs"),
    ),
    (
        "core",
        "service_logs",
        include_str!("../../../solstone-core/src/service_logs.rs"),
    ),
    (
        "core",
        "service_windows",
        include_str!("../../../solstone-core/src/service_windows.rs"),
    ),
    (
        "core",
        "settings",
        include_str!("../../../solstone-core/src/settings.rs"),
    ),
    (
        "core",
        "thinking",
        include_str!("../../../solstone-core/src/thinking.rs"),
    ),
    (
        "core",
        "talent_preview",
        include_str!("../../../solstone-core/src/talent_preview.rs"),
    ),
    (
        "core",
        "warm",
        include_str!("../../../solstone-core/src/warm.rs"),
    ),
    (
        "supervisor",
        "admitted_boot",
        include_str!("../../../solstone-core/src/supervisor/admitted_boot.rs"),
    ),
    (
        "supervisor",
        "bus",
        include_str!("../../../solstone-core/src/supervisor/bus.rs"),
    ),
    (
        "supervisor",
        "config",
        include_str!("../../../solstone-core/src/supervisor/config.rs"),
    ),
    (
        "supervisor",
        "disk_space",
        include_str!("../../../solstone-core/src/supervisor/disk_space.rs"),
    ),
    (
        "supervisor",
        "host",
        include_str!("../../../solstone-core/src/supervisor/host.rs"),
    ),
    (
        "supervisor",
        "receipt",
        include_str!("../../../solstone-core/src/supervisor/receipt.rs"),
    ),
    (
        "supervisor",
        "runtime",
        include_str!("../../../solstone-core/src/supervisor/runtime.rs"),
    ),
    (
        "supervisor",
        "shutdown",
        include_str!("../../../solstone-core/src/supervisor/shutdown.rs"),
    ),
    (
        "supervisor",
        "test_support",
        include_str!("../../../solstone-core/src/supervisor/test_support.rs"),
    ),
    (
        "supervisor",
        "tick",
        include_str!("../../../solstone-core/src/supervisor/tick.rs"),
    ),
    (
        "supervisor",
        "user_skill_refresh",
        include_str!("../../../solstone-core/src/supervisor/user_skill_refresh.rs"),
    ),
    (
        "cortex",
        "embedded_renewal",
        include_str!("../../../solstone-core-cortex/src/embedded_renewal.rs"),
    ),
    (
        "cortex",
        "process",
        include_str!("../../../solstone-core-cortex/src/process.rs"),
    ),
    (
        "cortex",
        "renewal",
        include_str!("../../../solstone-core-cortex/src/renewal.rs"),
    ),
    (
        "cortex",
        "service",
        include_str!("../../../solstone-core-cortex/src/service.rs"),
    ),
    (
        "cortex",
        "state",
        include_str!("../../../solstone-core-cortex/src/state.rs"),
    ),
    (
        "cortex",
        "storage",
        include_str!("../../../solstone-core-cortex/src/storage.rs"),
    ),
    (
        "cortex",
        "test_hooks",
        include_str!("../../../solstone-core-cortex/src/test_hooks.rs"),
    ),
    (
        "sense",
        "archive",
        include_str!("../../../solstone-core-sense/src/archive.rs"),
    ),
    (
        "sense",
        "batch",
        include_str!("../../../solstone-core-sense/src/batch.rs"),
    ),
    (
        "sense",
        "beacon",
        include_str!("../../../solstone-core-sense/src/beacon.rs"),
    ),
    (
        "sense",
        "config",
        include_str!("../../../solstone-core-sense/src/config.rs"),
    ),
    (
        "sense",
        "dispatch",
        include_str!("../../../solstone-core-sense/src/dispatch.rs"),
    ),
    (
        "sense",
        "events",
        include_str!("../../../solstone-core-sense/src/events.rs"),
    ),
    (
        "sense",
        "lease",
        include_str!("../../../solstone-core-sense/src/lease.rs"),
    ),
    (
        "sense",
        "memory",
        include_str!("../../../solstone-core-sense/src/memory.rs"),
    ),
    (
        "sense",
        "registry",
        include_str!("../../../solstone-core-sense/src/registry.rs"),
    ),
    (
        "sense",
        "service",
        include_str!("../../../solstone-core-sense/src/service.rs"),
    ),
    (
        "sense",
        "work",
        include_str!("../../../solstone-core-sense/src/work.rs"),
    ),
    (
        "convey",
        "agents_enable",
        include_str!("../../../solstone-core-convey-shell/src/agents_enable.rs"),
    ),
    (
        "convey",
        "atmosphere",
        include_str!("../../../solstone-core-convey-shell/src/atmosphere.rs"),
    ),
    (
        "convey",
        "asset_cache",
        include_str!("../../../solstone-core-convey-shell/src/asset_cache.rs"),
    ),
    (
        "convey",
        "asset_references",
        include_str!("../../../solstone-core-convey-shell/src/asset_references.rs"),
    ),
    (
        "convey",
        "assets",
        include_str!("../../../solstone-core-convey-shell/src/assets.rs"),
    ),
    (
        "convey",
        "authorization_gate",
        include_str!("../../../solstone-core-convey-shell/src/authorization_gate.rs"),
    ),
    (
        "convey",
        "backup_answer_places_tests",
        include_str!("../../../solstone-core-convey-shell/src/backup_answer_places_tests.rs"),
    ),
    (
        "convey",
        "badges",
        include_str!("../../../solstone-core-convey-shell/src/badges.rs"),
    ),
    (
        "convey",
        "body",
        include_str!("../../../solstone-core-convey-shell/src/body.rs"),
    ),
    (
        "convey",
        "browser_access",
        include_str!("../../../solstone-core-convey-shell/src/browser_access.rs"),
    ),
    (
        "convey",
        "change_once",
        include_str!("../../../solstone-core-convey-shell/src/change_once.rs"),
    ),
    (
        "convey",
        "clients",
        include_str!("../../../solstone-core-convey-shell/src/clients.rs"),
    ),
    (
        "convey",
        "dashboard_lock",
        include_str!("../../../solstone-core-convey-shell/src/dashboard_lock.rs"),
    ),
    (
        "convey",
        "device_migration",
        include_str!("../../../solstone-core-convey-shell/src/device_migration.rs"),
    ),
    (
        "convey",
        "devices_source_retired",
        include_str!("../../../solstone-core-convey-shell/src/devices_source_retired.rs"),
    ),
    (
        "convey",
        "door",
        include_str!("../../../solstone-core-convey-shell/src/door.rs"),
    ),
    (
        "convey",
        "embedded_producer_tests",
        include_str!("../../../solstone-core-convey-shell/src/embedded_producer_tests.rs"),
    ),
    (
        "convey",
        "entities",
        include_str!("../../../solstone-core-convey-shell/src/entities.rs"),
    ),
    (
        "convey",
        "export",
        include_str!("../../../solstone-core-convey-shell/src/export/mod.rs"),
    ),
    (
        "convey",
        "folder_segments",
        include_str!("../../../solstone-core-convey-shell/src/folder_segments.rs"),
    ),
    (
        "convey",
        "folders_source",
        include_str!("../../../solstone-core-convey-shell/src/folders_source.rs"),
    ),
    (
        "convey",
        "form_body_guard",
        include_str!("../../../solstone-core-convey-shell/src/form_body_guard.rs"),
    ),
    (
        "convey",
        "kept_answer",
        include_str!("../../../solstone-core-convey-shell/src/kept_answer.rs"),
    ),
    (
        "convey",
        "last_change",
        include_str!("../../../solstone-core-convey-shell/src/last_change.rs"),
    ),
    (
        "convey",
        "link_health_cache",
        include_str!("../../../solstone-core-convey-shell/src/link_health_cache.rs"),
    ),
    (
        "convey",
        "local_endpoint",
        include_str!("../../../solstone-core-convey-shell/src/local_endpoint.rs"),
    ),
    (
        "convey",
        "local_network",
        include_str!("../../../solstone-core-convey-shell/src/local_network.rs"),
    ),
    (
        "convey",
        "loopback_guard",
        include_str!("../../../solstone-core-convey-shell/src/loopback_guard.rs"),
    ),
    (
        "convey",
        "message_parts_tests",
        include_str!("../../../solstone-core-convey-shell/src/message_parts_tests.rs"),
    ),
    (
        "convey",
        "network",
        include_str!("../../../solstone-core-convey-shell/src/network.rs"),
    ),
    (
        "convey",
        "network_forget_tests",
        include_str!("../../../solstone-core-convey-shell/src/network_forget_tests.rs"),
    ),
    (
        "convey",
        "network_status",
        include_str!("../../../solstone-core-convey-shell/src/network_status.rs"),
    ),
    (
        "convey",
        "network_writes",
        include_str!("../../../solstone-core-convey-shell/src/network_writes.rs"),
    ),
    (
        "convey",
        "open_link",
        include_str!("../../../solstone-core-convey-shell/src/open_link.rs"),
    ),
    (
        "convey",
        "owner_notices",
        include_str!("../../../solstone-core-convey-shell/src/owner_notices.rs"),
    ),
    (
        "convey",
        "pair_window_manager",
        include_str!("../../../solstone-core-convey-shell/src/pair_window_manager.rs"),
    ),
    (
        "convey",
        "paired_device",
        include_str!("../../../solstone-core-convey-shell/src/paired_device.rs"),
    ),
    (
        "convey",
        "photos_library",
        include_str!("../../../solstone-core-convey-shell/src/photos_library.rs"),
    ),
    (
        "convey",
        "pinned",
        include_str!("../../../solstone-core-convey-shell/src/pinned.rs"),
    ),
    (
        "convey",
        "pinned_write",
        include_str!("../../../solstone-core-convey-shell/src/pinned_write.rs"),
    ),
    (
        "convey",
        "recovery_drain",
        include_str!("../../../solstone-core-convey-shell/src/recovery_drain.rs"),
    ),
    (
        "convey",
        "recovery_watch",
        include_str!("../../../solstone-core-convey-shell/src/recovery_watch.rs"),
    ),
    (
        "convey",
        "registry",
        include_str!("../../../solstone-core-convey-shell/src/registry.rs"),
    ),
    (
        "convey",
        "relay_access",
        include_str!("../../../solstone-core-convey-shell/src/relay_access.rs"),
    ),
    (
        "convey",
        "relay_admission",
        include_str!("../../../solstone-core-convey-shell/src/relay_admission.rs"),
    ),
    (
        "convey",
        "security_advisory",
        include_str!("../../../solstone-core-convey-shell/src/security_advisory.rs"),
    ),
    (
        "convey",
        "service_handoffs",
        include_str!("../../../solstone-core-convey-shell/src/service_handoffs.rs"),
    ),
    (
        "convey",
        "session",
        include_str!("../../../solstone-core-convey-shell/src/session.rs"),
    ),
    (
        "convey",
        "shared_sources",
        include_str!("../../../solstone-core-convey-shell/src/shared_sources.rs"),
    ),
    (
        "convey",
        "session_gate",
        include_str!("../../../solstone-core-convey-shell/src/session_gate.rs"),
    ),
    (
        "convey",
        "source_link",
        include_str!("../../../solstone-core-convey-shell/src/source_link.rs"),
    ),
    (
        "convey",
        "sources_catalog",
        include_str!("../../../solstone-core-convey-shell/src/sources_catalog.rs"),
    ),
    (
        "convey",
        "tiles_absent_tests",
        include_str!("../../../solstone-core-convey-shell/src/tiles_absent_tests.rs"),
    ),
    (
        "convey",
        "tiles_routes",
        include_str!("../../../solstone-core-convey-shell/src/tiles_routes.rs"),
    ),
    (
        "convey",
        "speakers",
        include_str!("../../../solstone-core-convey-shell/src/speakers.rs"),
    ),
    (
        "speaker-resolve",
        "discovery_helper",
        include_str!("../../../solstone-core-speaker-resolve/src/discovery_helper.rs"),
    ),
    (
        "convey",
        "speakers_attribution",
        include_str!("../../../solstone-core-convey-shell/src/speakers_attribution.rs"),
    ),
    (
        "convey",
        "speakers_calendar",
        include_str!("../../../solstone-core-convey-shell/src/speakers_calendar.rs"),
    ),
    (
        "convey",
        "speakers_cli_discovery",
        include_str!("../../../solstone-core-convey-shell/src/speakers_cli_discovery.rs"),
    ),
    (
        "convey",
        "speakers_cli_entities",
        include_str!("../../../solstone-core-convey-shell/src/speakers_cli_entities.rs"),
    ),
    (
        "convey",
        "speakers_cli_maintenance",
        include_str!("../../../solstone-core-convey-shell/src/speakers_cli_maintenance.rs"),
    ),
    (
        "convey",
        "speakers_cli_owner",
        include_str!("../../../solstone-core-convey-shell/src/speakers_cli_owner.rs"),
    ),
    (
        "convey",
        "speakers_cli_reads",
        include_str!("../../../solstone-core-convey-shell/src/speakers_cli_reads.rs"),
    ),
    (
        "convey",
        "speakers_discovery",
        include_str!("../../../solstone-core-convey-shell/src/speakers_discovery.rs"),
    ),
    (
        "convey",
        "speakers_discovery_write",
        include_str!("../../../solstone-core-convey-shell/src/speakers_discovery_write.rs"),
    ),
    (
        "convey",
        "speakers_dismissals",
        include_str!("../../../solstone-core-convey-shell/src/speakers_dismissals.rs"),
    ),
    (
        "convey",
        "speakers_known",
        include_str!("../../../solstone-core-convey-shell/src/speakers_known.rs"),
    ),
    (
        "convey",
        "speakers_media",
        include_str!("../../../solstone-core-convey-shell/src/speakers_media.rs"),
    ),
    (
        "convey",
        "speakers_npz",
        include_str!("../../../solstone-core-convey-shell/src/speakers_npz.rs"),
    ),
    (
        "convey",
        "speakers_owner",
        include_str!("../../../solstone-core-convey-shell/src/speakers_owner.rs"),
    ),
    (
        "convey",
        "speakers_owner_write",
        include_str!("../../../solstone-core-convey-shell/src/speakers_owner_write.rs"),
    ),
    (
        "convey",
        "speakers_quality",
        include_str!("../../../solstone-core-convey-shell/src/speakers_quality.rs"),
    ),
    (
        "convey",
        "speakers_review",
        include_str!("../../../solstone-core-convey-shell/src/speakers_review.rs"),
    ),
    (
        "convey",
        "speakers_source",
        include_str!("../../../solstone-core-convey-shell/src/speakers_source.rs"),
    ),
    (
        "speaker-resolve",
        "segment_catalog",
        include_str!("../../../solstone-core-speaker-resolve/src/segment_catalog.rs"),
    ),
    (
        "convey",
        "setup_host",
        include_str!("../../../solstone-core-convey-shell/src/setup_host.rs"),
    ),
    (
        "convey",
        "shell_bundle_tests",
        include_str!("../../../solstone-core-convey-shell/src/shell_bundle_tests.rs"),
    ),
    (
        "convey",
        "sse",
        include_str!("../../../solstone-core-convey-shell/src/sse.rs"),
    ),
    (
        "convey",
        "status_mark",
        include_str!("../../../solstone-core-convey-shell/src/status_mark.rs"),
    ),
    (
        "convey",
        "system",
        include_str!("../../../solstone-core-convey-shell/src/system.rs"),
    ),
    (
        "convey",
        "thinking",
        include_str!("../../../solstone-core-convey-shell/src/thinking.rs"),
    ),
    (
        "convey",
        "thinking_chatgpt_route_tests",
        include_str!("../../../solstone-core-convey-shell/src/thinking_chatgpt_route_tests.rs"),
    ),
    (
        "convey",
        "thinking_install",
        include_str!("../../../solstone-core-convey-shell/src/thinking_install.rs"),
    ),
    (
        "convey",
        "thinking_pace",
        include_str!("../../../solstone-core-convey-shell/src/thinking_pace.rs"),
    ),
    (
        "convey",
        "thinking_sol_reads",
        include_str!("../../../solstone-core-convey-shell/src/thinking_sol_reads.rs"),
    ),
    (
        "convey",
        "thinking_sol_reads_contract",
        include_str!("../../../solstone-core-convey-shell/src/thinking_sol_reads_contract.rs"),
    ),
    (
        "convey",
        "timing",
        include_str!("../../../solstone-core-convey-shell/src/timing.rs"),
    ),
    (
        "convey",
        "weekly_heads_up",
        include_str!("../../../solstone-core-convey-shell/src/weekly_heads_up.rs"),
    ),
    (
        "convey",
        "window_catalog",
        include_str!("../../../solstone-core-convey-shell/src/window_catalog.rs"),
    ),
    (
        "convey",
        "windows_firewall",
        include_str!("../../../solstone-core-convey-shell/src/windows_firewall.rs"),
    ),
    (
        "convey",
        "items",
        include_str!("../../../solstone-core-convey-shell/src/items.rs"),
    ),
    (
        "convey",
        "year",
        include_str!("../../../solstone-core-convey-shell/src/year.rs"),
    ),
    (
        "convey",
        "year_threads",
        include_str!("../../../solstone-core-convey-shell/src/year_threads.rs"),
    ),
    (
        "convey",
        "notifications",
        include_str!("../../../solstone-core-convey-shell/src/notifications.rs"),
    ),
    (
        "spl",
        "admission",
        include_str!("../../../solstone-core-spl/src/admission.rs"),
    ),
    (
        "spl",
        "callosum",
        include_str!("../../../solstone-core-spl/src/callosum.rs"),
    ),
    (
        "spl",
        "health",
        include_str!("../../../solstone-core-spl/src/health.rs"),
    ),
    (
        "spl",
        "link_state_files",
        include_str!("../../../solstone-core-spl/src/link_state_files.rs"),
    ),
    (
        "spl",
        "loopback_pipe",
        include_str!("../../../solstone-core-spl/src/loopback_pipe.rs"),
    ),
    (
        "spl",
        "pair_window_client",
        include_str!("../../../solstone-core-spl/src/pair_window_client.rs"),
    ),
    (
        "spl",
        "posture_gate",
        include_str!("../../../solstone-core-spl/src/posture_gate.rs"),
    ),
    (
        "spl",
        "private_link",
        include_str!("../../../solstone-core-spl/src/private_link.rs"),
    ),
    (
        "spl",
        "reconnect_backoff",
        include_str!("../../../solstone-core-spl/src/reconnect_backoff.rs"),
    ),
    (
        "spl",
        "relay_access",
        include_str!("../../../solstone-core-spl/src/relay_access.rs"),
    ),
    (
        "spl",
        "relay_client",
        include_str!("../../../solstone-core-spl/src/relay_client.rs"),
    ),
    (
        "spl",
        "relay_control",
        include_str!("../../../solstone-core-spl/src/relay_control.rs"),
    ),
    (
        "spl",
        "relay_health",
        include_str!("../../../solstone-core-spl/src/relay_health.rs"),
    ),
    (
        "spl",
        "relay_status_failure",
        include_str!("../../../solstone-core-spl/src/relay_status_failure.rs"),
    ),
    (
        "spl",
        "relay_websocket",
        include_str!("../../../solstone-core-spl/src/relay_websocket.rs"),
    ),
    (
        "spl",
        "service",
        include_str!("../../../solstone-core-spl/src/service.rs"),
    ),
    (
        "spl",
        "service_process",
        include_str!("../../../solstone-core-spl/src/service_process.rs"),
    ),
    (
        "spl",
        "service_shutdown",
        include_str!("../../../solstone-core-spl/src/service_shutdown.rs"),
    ),
    (
        "spl",
        "service_token_renewal",
        include_str!("../../../solstone-core-spl/src/service_token_renewal.rs"),
    ),
    (
        "spl",
        "service_token_write",
        include_str!("../../../solstone-core-spl/src/service_token_write.rs"),
    ),
    (
        "spl",
        "service_transition",
        include_str!("../../../solstone-core-spl/src/service_transition.rs"),
    ),
    (
        "spl",
        "services_credential",
        include_str!("../../../solstone-core-spl/src/services_credential.rs"),
    ),
    (
        "spl",
        "tunnel_route",
        include_str!("../../../solstone-core-spl/src/tunnel_route.rs"),
    ),
    (
        "spl",
        "ws_buffer",
        include_str!("../../../solstone-core-spl/src/ws_buffer.rs"),
    ),
    (
        "spl",
        "ws_sink",
        include_str!("../../../solstone-core-spl/src/ws_sink.rs"),
    ),
];

const RAW_BYPASS_EXEMPT_SOURCES: &[(&str, &str)] = &[
    // These top-level CLI helpers launch ordinary operator commands, not
    // hosted-generation services. Their module declarations remain scanned so
    // a new core module cannot escape the inventory.
    ("core", "brain_owner"),
    ("core", "config"),
    ("core", "open"),
    ("core", "service"),
    ("core", "service_logs"),
    ("core", "warm"),
    // This entire module is a full-tests startup subprocess fixture. Its
    // test-only declaration is checked below before exempting raw launches.
    ("supervisor", "user_skill_refresh"),
    // This full-tests module runs the pages' scripts in Node. Its test-only
    // declaration is checked below too.
    ("convey", "backup_answer_places_tests"),
    // The one-shot Sense memory helper is explicitly outside the service-like
    // generation boundary; it remains enumerated so new modules cannot evade
    // the inventory check.
    ("sense", "memory"),
    // This module contains source-code examples for its own contract, not
    // production command construction.
    ("convey", "thinking_sol_reads_contract"),
];

fn declared_modules(source: &str) -> BTreeSet<&str> {
    source
        .lines()
        .map(str::trim)
        .filter_map(|line| {
            line.strip_prefix("pub mod ")
                .or_else(|| line.strip_prefix("mod "))
                .and_then(|rest| rest.strip_suffix(';'))
        })
        .collect()
}

fn scanned_modules(crate_name: &str) -> BTreeSet<&str> {
    SCANNED_MODULE_SOURCES
        .iter()
        .filter(|(owner, _, _)| *owner == crate_name)
        .map(|(_, module, _)| *module)
        .collect()
}

fn raw_launch_surface(source: &str) -> Option<&'static str> {
    [
        "Command::new",
        "std::process::Command",
        "tokio::process::Command",
        "ManagedProcess::spawn",
        "ManagedProcess::spawn_exact",
    ]
    .into_iter()
    .find(|forbidden| source.contains(forbidden))
}

fn production_source(source: &str) -> &str {
    source
        .split_once("mod tests")
        .map_or(source, |(production, _)| production)
}

fn raw_bypass_exempt(owner: &str, module: &str) -> bool {
    RAW_BYPASS_EXEMPT_SOURCES.contains(&(owner, module))
}

#[test]
fn scan_covers_every_declared_hosted_launch_module() {
    for (owner, root) in [
        ("core", CORE_MAIN),
        ("supervisor", SUPERVISOR_MOD),
        ("cortex", CORTEX_MOD),
        ("sense", SENSE_MOD),
        ("convey", CONVEY_SHELL),
        ("spl", SPL_MOD),
    ] {
        assert_eq!(
            declared_modules(root),
            scanned_modules(owner),
            "{owner} crate-root declarations and hosted-launch scan diverged"
        );
    }
}

#[test]
fn hosted_service_sources_reject_raw_process_launches() {
    assert!(SUPERVISOR_MOD.contains(
        "#[cfg(all(test, feature = \"full-tests\"))]\n#[cfg(unix)]\nmod user_skill_refresh;"
    ));
    assert!(
        CONVEY_SHELL.contains(
            "#[cfg(all(test, feature = \"full-tests\"))]\nmod backup_answer_places_tests;"
        )
    );
    assert!(raw_launch_surface(production_source(CORE_MAIN)).is_none());
    for (owner, module, source) in SCANNED_MODULE_SOURCES {
        if raw_bypass_exempt(owner, module) {
            continue;
        }
        let source = production_source(source);
        assert!(
            raw_launch_surface(source).is_none(),
            "{owner}/{module} bypasses the hosted launch admission boundary with {}",
            raw_launch_surface(source).expect("rejected source identifies its raw surface")
        );
    }
}

#[test]
fn every_service_like_hosted_launch_selects_provenance() {
    let source = |owner, module| {
        SCANNED_MODULE_SOURCES
            .iter()
            .find_map(|(source_owner, source_module, source)| {
                (*source_owner == owner && *source_module == module).then_some(*source)
            })
            .expect("hosted launch source is scanned")
    };
    let supervisor_runtime = production_source(source("supervisor", "runtime"));
    let cortex_process = production_source(source("cortex", "process"));
    let sense_dispatch = production_source(source("sense", "dispatch"));
    let speaker_discovery_helper = production_source(source("speaker-resolve", "discovery_helper"));
    let spl_service_process = production_source(source("spl", "service_process"));

    assert!(supervisor_runtime.contains("launch_managed_hosted("));
    assert!(supervisor_runtime.contains("HostedLaunchProvenance {"));
    assert!(cortex_process.contains("process::launch_command_hosted("));
    assert!(cortex_process.contains("child_launch_provenance("));
    assert!(sense_dispatch.contains("launch_managed_hosted("));
    assert!(sense_dispatch.contains("child_launch_provenance("));
    assert!(speaker_discovery_helper.contains("launch_command_hosted("));
    assert!(speaker_discovery_helper.contains("child_launch_provenance("));

    // SPL has no service-like child-launch boundary in the closed inventory.
    for forbidden in ["launch_command", "launch_managed", "CommandLaunchRequest"] {
        assert!(
            !spl_service_process.contains(forbidden),
            "SPL unexpectedly gained a child launch path: {forbidden}"
        );
    }
}

#[test]
fn raw_launch_rejection_is_load_bearing() {
    assert_eq!(
        raw_launch_surface("Command::new(\"child\")"),
        Some("Command::new")
    );
}
