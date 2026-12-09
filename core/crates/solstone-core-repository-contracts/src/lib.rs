// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

pub mod advisory_audit;
pub mod ci;
#[cfg(test)]
mod payload_inventory;
pub mod prebuilt;
pub mod release_manifest;
pub mod windows_crosscheck;
pub mod windows_landing;
pub mod windows_package;
pub mod windows_suite;

#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/single_index_writer.rs"]
mod single_index_writer;

#[cfg(test)]
#[path = "contracts/device_migration_contract.rs"]
mod device_migration_contract;
#[cfg(test)]
#[path = "contracts/mobile_import_contract.rs"]
mod mobile_import_contract;

#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/authorization_ledger_remove_bounded.rs"]
mod authorization_ledger_remove_bounded;
#[cfg(test)]
#[path = "contracts/ci_gate_purity.rs"]
mod ci_gate_purity;
#[cfg(test)]
#[path = "contracts/client_description_contract_bundle.rs"]
mod client_description_contract_bundle;
#[cfg(test)]
#[path = "contracts/client_ingest_contract_bundle.rs"]
mod client_ingest_contract_bundle;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/convey_shell_assets.rs"]
mod convey_shell_assets;
#[cfg(test)]
#[path = "contracts/distribution_install_archive_refusals.rs"]
mod distribution_install_archive_refusals;
#[cfg(test)]
#[path = "contracts/distribution_install_basename.rs"]
mod distribution_install_basename;
#[cfg(test)]
#[path = "contracts/distribution_install_tmpdir.rs"]
mod distribution_install_tmpdir;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/distribution_lane_dlopen_purity.rs"]
mod distribution_lane_dlopen_purity;
#[cfg(test)]
#[path = "contracts/distribution_launchers.rs"]
mod distribution_launchers;
#[cfg(test)]
#[path = "contracts/distribution_model_digests.rs"]
mod distribution_model_digests;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/distribution_no_independent_resolvers.rs"]
mod distribution_no_independent_resolvers;
#[cfg(test)]
#[path = "contracts/distribution_payload.rs"]
mod distribution_payload;
#[cfg(test)]
#[path = "contracts/distribution_workspace_bins.rs"]
mod distribution_workspace_bins;
#[cfg(test)]
#[path = "contracts/entity_facet_file_names.rs"]
mod entity_facet_file_names;
#[cfg(test)]
#[path = "contracts/facet_link_layout.rs"]
mod facet_link_layout;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/facet_read_purity.rs"]
mod facet_read_purity;
#[cfg(test)]
#[path = "contracts/generated_native_inventory.rs"]
mod generated_native_inventory;
#[cfg(test)]
#[path = "contracts/windows_onnx_operators.rs"]
mod windows_onnx_operators;
// Routine: it reads a closed list of named sources at compile time and walks
// nothing, so a new crate-root module fails `make ci` in the landing.
#[cfg(test)]
#[path = "contracts/hosted_launch_admission_boundary.rs"]
mod hosted_launch_admission_boundary;
#[cfg(test)]
#[path = "contracts/installation_binding_admission_surface.rs"]
mod installation_binding_admission_surface;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/journal_artifact_durability.rs"]
mod journal_artifact_durability;
// Walks and parses every production source, so it runs in the full gate.
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/journal_trash_hidden.rs"]
mod journal_trash_hidden;
#[cfg(test)]
#[path = "contracts/journal_web_host_contract.rs"]
mod journal_web_host_contract;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/mcp_audit_boundary.rs"]
mod mcp_audit_boundary;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/mcp_endpoint_gate_purity.rs"]
mod mcp_endpoint_gate_purity;
#[cfg(test)]
#[path = "contracts/native_process_launch_admission.rs"]
mod native_process_launch_admission;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/owner_line_label_containment.rs"]
mod owner_line_label_containment;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/paired_stream_allocator_governance.rs"]
mod paired_stream_allocator_governance;
#[cfg(test)]
#[path = "contracts/pairing_contract_bundle.rs"]
mod pairing_contract_bundle;
#[cfg(test)]
#[path = "contracts/tiles_contract.rs"]
mod tiles_contract;

#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/bound_read_race_closure.rs"]
mod bound_read_race_closure;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/mcp_endpoint_production_source_purity.rs"]
mod mcp_endpoint_production_source_purity;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/operational_diagnostic_cutover.rs"]
mod operational_diagnostic_cutover;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/retention_client_contracts.rs"]
mod retention_client_contracts;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/retention_projection_architecture.rs"]
mod retention_projection_architecture;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/rust_solstone_compile_inputs.rs"]
mod rust_solstone_compile_inputs;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/schedule_read_only_architecture.rs"]
mod schedule_read_only_architecture;
#[cfg(test)]
#[path = "contracts/speaker_native_routes.rs"]
mod speaker_native_routes;
#[cfg(test)]
#[path = "contracts/spl_source_coherence.rs"]
mod spl_source_coherence;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/stats_dispatch_audit.rs"]
mod stats_dispatch_audit;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/stream_name_identity_consumers.rs"]
mod stream_name_identity_consumers;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/talent_config_reader_architecture.rs"]
mod talent_config_reader_architecture;
#[cfg(all(test, feature = "full-tests"))]
#[path = "contracts/workspace_reachability.rs"]
mod workspace_reachability;

#[cfg(test)]
#[path = "contracts/owner_origin_host.rs"]
mod owner_origin_host;

#[cfg(test)]
#[path = "contracts/brain_observation_vocabulary.rs"]
mod brain_observation_vocabulary;
