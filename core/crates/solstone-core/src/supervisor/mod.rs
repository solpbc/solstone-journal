// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

mod admitted_boot;
mod bus;
mod config;
mod disk_space;
mod host;
mod imports;
pub mod receipt;
mod runtime;
/// Every hosted app service the supervisor can own, regardless of optional
/// compile-time feature flags.
pub const HOSTED_APP_SERVICE_COUNT: usize =
    solstone_core_system::lifecycle::HostedServiceKind::ALL.len();
mod shutdown;
#[cfg(test)]
mod test_support;
mod tick;
#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
mod user_skill_refresh;

pub use solstone_core_think_cli::planner::WorkDiscovery;

pub use host::{
    ALREADY_RUNNING_COPY, InstallationBindingRefusal, LifecycleBootError, ShutdownCause,
    SiblingBinaryResolutionError, SupervisorBootRefusal, SupervisorHostOutcome, SupervisorSignal,
    SyncFailureKind, run_hosted, run_hosted_in,
};
pub use solstone_core_system::lifecycle::ShutdownDisposition;
