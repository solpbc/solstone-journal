// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The GPU a Linux provider may launch on, looked at again at each observation.
//!
//! Many Linux systems let only the account at the screen open a GPU. Permission is
//! checked when a program opens it, so a provider that is already running keeps the
//! GPU when its owner logs out, and only a new launch has to wait for the next login.

use std::sync::{Mutex, PoisonError};

use crate::vulkan_observe::VulkanObservation;

#[derive(Clone)]
pub(super) struct GpuSight {
    pub(super) vulkan: VulkanObservation,
    /// The computer has a GPU, and this account can't open it now.
    pub(super) closed: bool,
}

pub(super) struct GpuAccess {
    look: Box<dyn Fn() -> GpuSight + Send + Sync>,
    known: Mutex<VulkanObservation>,
}

impl GpuAccess {
    pub(super) fn new(
        known: VulkanObservation,
        look: impl Fn() -> GpuSight + Send + Sync + 'static,
    ) -> Self {
        Self {
            look: Box::new(look),
            known: Mutex::new(known),
        }
    }

    pub(super) fn of_this_computer(known: VulkanObservation) -> Self {
        Self::new(known, || GpuSight {
            vulkan: crate::vulkan_observe::observe_vulkan_devices(),
            closed: solstone_core_local::gpu_is_closed(),
        })
    }

    /// The GPUs to plan with. A failed look says nothing, so the last good one stands.
    pub(super) fn look(&self, running: bool) -> GpuSight {
        let seen = (self.look)();
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        let lost_while_running = running && gpus(&seen.vulkan) < gpus(&known);
        if seen.vulkan.succeeded && !lost_while_running {
            *known = seen.vulkan;
        }
        GpuSight {
            vulkan: known.clone(),
            closed: seen.closed,
        }
    }
}

fn gpus(vulkan: &VulkanObservation) -> usize {
    let hardware = |device: &&_| solstone_core_local::is_hardware_device(device);
    vulkan.devices.iter().filter(hardware).count()
}

/// A GPU a test opens, closes and fails to look at.
#[cfg(all(test, feature = "full-tests"))]
#[derive(Clone)]
pub(super) struct TestGpu(std::sync::Arc<Mutex<GpuSight>>);

#[cfg(all(test, feature = "full-tests"))]
impl TestGpu {
    pub(super) fn closed() -> Self {
        Self(std::sync::Arc::new(Mutex::new(GpuSight {
            vulkan: VulkanObservation {
                devices: Vec::new(),
                succeeded: true,
            },
            closed: true,
        })))
    }

    pub(super) fn access(&self) -> Option<std::sync::Arc<GpuAccess>> {
        let sight = self.0.clone();
        let known = sight.lock().unwrap().vulkan.clone();
        Some(std::sync::Arc::new(GpuAccess::new(known, move || {
            sight.lock().unwrap().clone()
        })))
    }

    fn set(&self, devices: Vec<solstone_core_local::VulkanDevice>, succeeded: bool, closed: bool) {
        *self.0.lock().unwrap() = GpuSight {
            vulkan: VulkanObservation { devices, succeeded },
            closed,
        };
    }

    pub(super) fn open(&self) {
        self.set(
            vec![solstone_core_local::VulkanDevice {
                index: 0,
                name: "discrete".into(),
                device_type: Some(2),
                vram_mib: 24_576,
            }],
            true,
            false,
        );
    }

    pub(super) fn close(&self) {
        self.set(Vec::new(), true, true);
    }

    pub(super) fn fail(&self) {
        self.set(Vec::new(), false, false);
    }
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use super::*;

    #[test]
    fn a_running_provider_keeps_a_gpu_that_closes_beside_one_that_stays_open() {
        let gpu = |index| solstone_core_local::VulkanDevice {
            index,
            name: format!("gpu {index}"),
            device_type: Some(2),
            vram_mib: 8_192,
        };
        let vulkan = |devices| VulkanObservation {
            devices,
            succeeded: true,
        };
        let one = vulkan(vec![gpu(0)]);
        let both = vulkan(vec![gpu(0), gpu(1)]);
        let left = one.clone();
        let access = GpuAccess::new(both.clone(), move || GpuSight {
            vulkan: left.clone(),
            closed: false,
        });
        assert_eq!(access.look(true).vulkan, both);
        assert_eq!(access.look(false).vulkan, one);
        assert_eq!(access.look(true).vulkan, one);
    }
}
