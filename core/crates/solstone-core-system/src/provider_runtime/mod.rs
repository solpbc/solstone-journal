// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Provider runtime reconciliation primitives without supervisor wiring.

mod admission;
mod embedded;
mod events;
mod gate;
#[cfg(target_os = "linux")]
mod gpu_access;
mod launch;
mod local_follow;
mod local_install_blocker;
mod local_standby;
mod mlx_recycle;
mod model;
mod parakeet;
mod parakeet_follow;
mod parakeet_truth;
mod parakeet_truth_seam;
mod placement;
mod readiness;
mod reconcile;
mod results;
mod retry;
mod seams;
mod stop;
mod store;
mod wedge;

pub use admission::{
    AvailableBytesReader, ParakeetAdmissionInput, ParakeetAdmissionLatch, admission_retry_epoch,
    bump_admission_retry_epoch, parakeet_stt_admission_latch,
};
pub use events::{ProviderRuntimeEvent, ProviderRuntimeEventSink, VecEventSink};
pub use gate::ProviderStartupGate;
pub use launch::{
    LocalHost, LocalLaunchCommon, LocalLaunchConfig, LocalLifecycleSeam, LocalProbeSeam,
    LocalTruthConfig, LocalTruthSeam, ReservedPort,
};
pub use local_follow::LocalInstallerLauncher;
pub use local_standby::{IDLE_UNLOAD_SECONDS, LocalStandbyHandle};
pub use model::*;
#[cfg(any(target_os = "linux", windows))]
#[doc(hidden)]
pub use parakeet::run_parakeet_test_child_ipc_server;
pub use parakeet::{
    PARAKEET_SERVER_PROCESS_NAME, ParakeetLaunchConfig, ParakeetLifecycleSeam, ParakeetPlacement,
    ParakeetProbeSeam, ParakeetRuntimeShared, probe_parakeet_cpp_server,
};
pub(crate) use parakeet_follow::inspect_parakeet_manifests;
pub use parakeet_truth::{
    admission_blocked_observation, admission_not_desired_observation, parakeet_platform_can_host,
    platform_cannot_host_not_desired,
};
pub use parakeet_truth_seam::{
    ParakeetTruthConfig, ParakeetTruthSeam, parakeet_physical_thread_count,
    resolve_parakeet_backend,
};
pub use placement::{
    CO_FIT_MARGIN_MIB, PARAKEET_WORST_CASE_MIB, ParakeetPlacementDecision,
    decide_parakeet_auto_placement, parakeet_placement_for_devices,
};
pub use readiness::{
    PARAKEET_CPP_PROBE_TIMEOUT, ParakeetCppArtifacts, ParakeetCppReadiness,
    check_parakeet_coreml_cache, check_parakeet_coreml_cache_in, check_parakeet_cpp_files,
    check_parakeet_cpp_files_in, classify_parakeet_cpp_probe_failure, parakeet_cpp_artifacts,
    parakeet_cpp_artifacts_in, parakeet_cpp_artifacts_with_bin_dir_in, probe_parakeet_cpp_backend,
    probe_parakeet_cpp_binary,
};
pub use reconcile::{ProviderRuntimeCoordinator, ReconcileContext};
pub use results::ProviderResults;
pub use retry::{schedule_cleanup_retry, schedule_launch_retry};
pub use seams::{
    InMemoryRuntimeStore, LifecycleSeam, NoopWorkers, ProbeSeam, RetryToken, RuntimeStore,
    RuntimeStoreError, TruthObservationSeam, store_error_phase,
};
pub use stop::{
    cancel_start, cancel_stop, defer_target_stop, duplicate_owned_process_request,
    stop_before_replace_request,
};
pub use store::{
    ConfirmedProviderExit, FenceKey, FileRuntimeStore, LocalReadySideEffect, LocalRuntimeShared,
    ReadyProcess, ReadyProcessLookup, RuntimeClock, SystemRuntimeClock, read_current_detail,
};
pub(crate) use store::{RuntimeHealthObservation, observe_runtime_health};
pub use wedge::{CortexEventKind, CortexOutcomeEvent, WedgeState, observe_cortex_outcome};
