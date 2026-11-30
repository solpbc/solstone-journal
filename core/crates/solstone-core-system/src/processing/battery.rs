// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Cached, fail-open host power-source inspection for `pause_on_battery`.

#[cfg(any(target_os = "linux", test))]
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BatteryStatus {
    pub has_battery: bool,
    pub on_battery: bool,
}

/// Observe whether this computer has a battery and is currently running on it.
/// Cached briefly so 1-second supervisor ticks and queue checks do not spam OS
/// power-management probes. Unknown states fail open (`on_battery: false`).
pub fn observe_battery() -> BatteryStatus {
    static CACHE: Mutex<Option<(Instant, BatteryStatus)>> = Mutex::new(None);
    let mut cache = CACHE.lock().expect("battery status cache");
    if let Some((read_at, value)) = *cache
        && read_at.elapsed() < CACHE_TTL
    {
        return value;
    }
    let value = read_native_battery_status();
    *cache = Some((Instant::now(), value));
    value
}

#[cfg(target_os = "linux")]
fn read_native_battery_status() -> BatteryStatus {
    parse_linux_power_supply_dir(Path::new("/sys/class/power_supply"))
}

#[cfg(any(target_os = "linux", test))]
pub(crate) fn parse_linux_power_supply_dir(root: &Path) -> BatteryStatus {
    let Ok(entries) = std::fs::read_dir(root) else {
        return BatteryStatus::default();
    };
    let mut has_battery = false;
    let mut any_ac_online = false;
    let mut any_battery_discharging = false;

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = std::fs::read_to_string(path.join("type")) else {
            continue;
        };
        match kind.trim() {
            "Battery" => {
                // Ignore HID peripheral batteries (e.g. Bluetooth mice/keyboards)
                // when sysfs tags their scope as Device.
                if let Ok(scope) = std::fs::read_to_string(path.join("scope"))
                    && scope.trim().eq_ignore_ascii_case("Device")
                {
                    continue;
                }
                has_battery = true;
                if let Ok(status) = std::fs::read_to_string(path.join("status"))
                    && status.trim().eq_ignore_ascii_case("Discharging")
                {
                    any_battery_discharging = true;
                }
            }
            "Mains" | "USB" | "USB_PD" | "USB_C" | "USB_ACA" | "USB_CDP" | "USB_DCP" => {
                if let Ok(online) = std::fs::read_to_string(path.join("online"))
                    && online.trim() == "1"
                {
                    any_ac_online = true;
                }
            }
            _ => {}
        }
    }

    BatteryStatus {
        has_battery,
        on_battery: has_battery && !any_ac_online && any_battery_discharging,
    }
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
fn read_native_battery_status() -> BatteryStatus {
    use std::ffi::{c_char, c_void};

    #[link(name = "IOKit", kind = "framework")]
    unsafe extern "C" {
        fn IOServiceMatching(name: *const c_char) -> *mut c_void;
        fn IOServiceGetMatchingService(main_port: u32, matching: *mut c_void) -> u32;
        fn IORegistryEntryCreateCFProperty(
            entry: u32,
            key: *const c_void,
            allocator: *const c_void,
            options: u32,
        ) -> *const c_void;
        fn IOObjectRelease(object: u32) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(
            allocator: *const c_void,
            value: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFGetTypeID(value: *const c_void) -> usize;
        fn CFBooleanGetTypeID() -> usize;
        fn CFBooleanGetValue(boolean: *const c_void) -> u8;
        fn CFRelease(value: *const c_void);
    }
    const UTF8: u32 = 0x0800_0100;

    // SAFETY: each Create/Get result is null-checked and released once;
    // IOServiceGetMatchingService consumes the matching dictionary.
    unsafe {
        let matching = IOServiceMatching(c"AppleSmartBattery".as_ptr());
        if matching.is_null() {
            return BatteryStatus::default();
        }
        let service = IOServiceGetMatchingService(0, matching);
        if service == 0 {
            // Desktop Macs (Mac mini, Mac Studio, iMac, Mac Pro) have no AppleSmartBattery.
            return BatteryStatus::default();
        }
        let key = CFStringCreateWithCString(std::ptr::null(), c"ExternalConnected".as_ptr(), UTF8);
        if key.is_null() {
            IOObjectRelease(service);
            return BatteryStatus {
                has_battery: true,
                on_battery: false,
            };
        }
        let property = IORegistryEntryCreateCFProperty(service, key, std::ptr::null(), 0);
        CFRelease(key);
        IOObjectRelease(service);
        if property.is_null() {
            return BatteryStatus {
                has_battery: true,
                on_battery: false,
            };
        }
        let external_connected = if CFGetTypeID(property) == CFBooleanGetTypeID() {
            Some(CFBooleanGetValue(property) != 0)
        } else {
            None
        };
        CFRelease(property);
        battery_status_from_macos_smart_battery(true, external_connected)
    }
}

#[cfg(any(target_os = "macos", test))]
pub(crate) fn battery_status_from_macos_smart_battery(
    has_smart_battery: bool,
    external_connected: Option<bool>,
) -> BatteryStatus {
    if !has_smart_battery {
        return BatteryStatus::default();
    }
    BatteryStatus {
        has_battery: true,
        on_battery: external_connected == Some(false),
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn read_native_battery_status() -> BatteryStatus {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

    let mut status = SYSTEM_POWER_STATUS {
        ACLineStatus: 255,
        BatteryFlag: 255,
        BatteryLifePercent: 255,
        SystemStatusFlag: 0,
        BatteryLifeTime: u32::MAX,
        BatteryFullLifeTime: u32::MAX,
    };
    // SAFETY: `status` is a valid mutable SYSTEM_POWER_STATUS struct.
    let ok = unsafe { GetSystemPowerStatus(&raw mut status) };
    if ok == 0 {
        return BatteryStatus::default();
    }
    battery_status_from_win32(status.ACLineStatus, status.BatteryFlag)
}

#[cfg(any(windows, test))]
pub(crate) fn battery_status_from_win32(ac_line_status: u8, battery_flag: u8) -> BatteryStatus {
    // Win32 BatteryFlag: 128 = no system battery, 255 = unknown.
    let has_battery = battery_flag != 128 && battery_flag != 255 && (battery_flag & 128) == 0;
    // Win32 ACLineStatus: 0 = offline (battery), 1 = online (AC), 255 = unknown.
    let on_battery = has_battery && ac_line_status == 0;
    BatteryStatus {
        has_battery,
        on_battery,
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn read_native_battery_status() -> BatteryStatus {
    BatteryStatus::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linux_power_supply_distinguishes_desktop_ac_battery_and_hid_devices() {
        let dir = tempfile::tempdir().unwrap();
        // Desktop: no batteries.
        assert_eq!(
            parse_linux_power_supply_dir(dir.path()),
            BatteryStatus {
                has_battery: false,
                on_battery: false,
            }
        );

        // Peripheral Bluetooth mouse battery must be ignored.
        let hid = dir.path().join("hidpp_battery_0");
        std::fs::create_dir_all(&hid).unwrap();
        std::fs::write(hid.join("type"), "Battery\n").unwrap();
        std::fs::write(hid.join("scope"), "Device\n").unwrap();
        std::fs::write(hid.join("status"), "Discharging\n").unwrap();
        assert_eq!(
            parse_linux_power_supply_dir(dir.path()),
            BatteryStatus {
                has_battery: false,
                on_battery: false,
            }
        );

        // Laptop on battery.
        let bat = dir.path().join("BAT0");
        let ac = dir.path().join("AC");
        std::fs::create_dir_all(&bat).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        std::fs::write(bat.join("type"), "Battery\n").unwrap();
        std::fs::write(bat.join("scope"), "System\n").unwrap();
        std::fs::write(bat.join("status"), "Discharging\n").unwrap();
        std::fs::write(ac.join("type"), "Mains\n").unwrap();
        std::fs::write(ac.join("online"), "0\n").unwrap();
        assert_eq!(
            parse_linux_power_supply_dir(dir.path()),
            BatteryStatus {
                has_battery: true,
                on_battery: true,
            }
        );

        // Laptop plugged in.
        std::fs::write(ac.join("online"), "1\n").unwrap();
        assert_eq!(
            parse_linux_power_supply_dir(dir.path()),
            BatteryStatus {
                has_battery: true,
                on_battery: false,
            }
        );
    }

    #[test]
    fn macos_and_windows_battery_decoders_fail_open_on_unknown() {
        assert_eq!(
            battery_status_from_macos_smart_battery(false, None),
            BatteryStatus {
                has_battery: false,
                on_battery: false,
            }
        );
        assert_eq!(
            battery_status_from_macos_smart_battery(true, Some(false)),
            BatteryStatus {
                has_battery: true,
                on_battery: true,
            }
        );
        assert_eq!(
            battery_status_from_macos_smart_battery(true, Some(true)),
            BatteryStatus {
                has_battery: true,
                on_battery: false,
            }
        );
        assert_eq!(
            battery_status_from_macos_smart_battery(true, None),
            BatteryStatus {
                has_battery: true,
                on_battery: false,
            }
        );

        assert_eq!(
            battery_status_from_win32(0, 1),
            BatteryStatus {
                has_battery: true,
                on_battery: true,
            }
        );
        assert_eq!(
            battery_status_from_win32(1, 8),
            BatteryStatus {
                has_battery: true,
                on_battery: false,
            }
        );
        assert_eq!(
            battery_status_from_win32(1, 128),
            BatteryStatus {
                has_battery: false,
                on_battery: false,
            }
        );
        assert_eq!(
            battery_status_from_win32(255, 1),
            BatteryStatus {
                has_battery: true,
                on_battery: false,
            }
        );
    }
}
