// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Local-model runtime primitives with explicit process-boundary records.

pub mod admission;
pub mod bind;
pub mod connect;
pub mod embedded;
pub mod endpoint;
mod fixture;
pub mod generate;
mod idle_wake;
pub mod install;
pub mod nvidia;
pub mod plan;
#[cfg(test)]
mod test_support;
pub(crate) mod tier;
pub mod vulkan;

pub use bind::LoopbackAddr;
pub use connect::{
    ConnectInput, ConnectOutcome, LocalInferenceAuthority, bundled_parallel_slots,
    bundled_parallel_slots_with_authority, connect, connect_with_authority,
};
pub use endpoint::{
    ByoEndpoint, LocalEndpointResolution, active_provider_is_local, bundled_local_model_holds_gpu,
    resolve_local_endpoint, served_window_from_models_response,
};
pub use fixture::local_generate_input_schema;
pub use generate::{
    ContextWindow, ExactTextCount, GenerateControl, GenerateError, GenerateFailure, GenerateInput,
    GenerateResult, GenerateSuccess, GenerateTransport, HttpResponse, Inference, InputBudget,
    PreparedRequest, RequestBudget, ServerInference, UreqTransport, Usage, build_messages,
    build_request_body, count_image_parts, count_input_tokens, fit_contents,
    fit_contents_with_overflow, generate, generate_through_idle_wake, generate_with,
    generate_with_authority, generate_with_authority_control, inspect_exact_text_admission,
    normalize_finish_reason, parse_response, prepare_bundled_request, prepare_exact_text_request,
    prepare_local_schema, serialized_message_text,
};
pub use idle_wake::await_engine;
pub use install::apple_memory::{
    APPLE_SILICON_TOTAL_MEMORY_MIN_BYTES, AppleTotalMemoryVerdict, apple_physical_memory_bytes,
    apple_total_memory_verdict,
};
pub use install::{
    DispatchError as InstallDispatchError, InstallEnvelope, InstallVerb, LocalHardwareAdmission,
    dispatch as dispatch_install, run_local_with_gpu_admission,
};
pub use nvidia::{
    ArtifactTrust, Backend, BackendChoice, BackendSelection, CUDA_EMBEDDED_ARCH_SET,
    CUDA_MIN_DRIVER_VERSION, MemorySource, NvidiaProbe, hardware_backend_rejection,
    probe_nvidia_gpu, select_local_backend,
};
pub use plan::{LaunchPlan, PlanInput, PlanOutcome, Platform, VulkanDevice, plan};
pub use vulkan::{
    CPU_PLACEMENT_COPY, GPU_DEVICE_LOCAL_MIN_BYTES, GpuDeviceLocalVerdict, VulkanProbeConfig,
    VulkanProbeProgram, classify, cpu_placement_suffix, detect_gpus, discrete_hardware_gpu_count,
    enumerate_gpus, gpu_device_local_verdict, gpu_is_closed, gpu_probe_ok, is_discrete,
    is_hardware_device, select_device, vulkan_probe_snapshot,
};

#[cfg(test)]
#[test]
fn fetch_set_selectors_request_only_that_targets_local_units() {
    install::tests::fetch_set_selectors_request_only_that_targets_local_units();
}
