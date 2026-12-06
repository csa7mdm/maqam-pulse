#![allow(clippy::upper_case_acronyms)]
//! Zen Pulse Stage 2: Windows telemetry provider.
//!
//! `WindowsTelemetryProvider` implements `core_telemetry::PlatformTelemetryProvider`
//! using raw Win32 FFI (kernel32 + user32). Zero external crates. Includes a
//! non-Windows stub and `enumerate_connected_devices() -> Vec<DeviceNode>`.

use core_telemetry::{FastMetrics, PlatformTelemetryProvider, StorageMetrics, ThermalMetrics};
#[cfg(windows)]
use crate::graph::DeviceKind;
use crate::graph::DeviceNode;

/// Windows telemetry provider backed by raw Win32 FFI.
pub struct WindowsTelemetryProvider;

impl Default for WindowsTelemetryProvider {
    fn default() -> Self {
        Self
    }
}

impl PlatformTelemetryProvider for WindowsTelemetryProvider {
    fn sample_fast(&self) -> FastMetrics {
        sample_fast_win32()
    }

    fn sample_thermal(&self) -> ThermalMetrics {
        sample_thermal_win32()
    }

    fn sample_storage(&self) -> StorageMetrics {
        sample_storage_win32()
    }
}

impl WindowsTelemetryProvider {
    /// Enumerate currently connected devices as `DeviceNode`s.
    pub fn enumerate_connected_devices(&self) -> Vec<DeviceNode> {
        enumerate_connected_devices_win32()
    }
}

// ---------------------------------------------------------------------------
// Fast metrics (CPU + RAM) via GetSystemTimes + GlobalMemoryStatusEx.
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn sample_fast_win32() -> FastMetrics {
    use std::mem;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemTimes(
            lp_idle_time: *mut FILETIME,
            lp_kernel_time: *mut FILETIME,
            lp_user_time: *mut FILETIME,
        ) -> i32;
        fn GlobalMemoryStatusEx(lp_buffer: *mut MEMORYSTATUSEX) -> i32;
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct FILETIME {
        dw_low_date_time: u32,
        dw_high_date_time: u32,
    }

    impl FILETIME {
        fn as_100ns(self) -> u64 {
            (self.dw_high_date_time as u64) << 32 | (self.dw_low_date_time as u64)
        }
    }

    #[repr(C)]
    struct MEMORYSTATUSEX {
        dw_length: u32,
        dw_memory_load: u32,
        ull_total_phys: u64,
        ull_avail_phys: u64,
        ull_total_page_file: u64,
        ull_avail_page_file: u64,
        ull_total_virtual: u64,
        ull_avail_virtual: u64,
        ull_avail_extended_virtual: u64,
    }

    unsafe {
        use std::sync::Mutex;
        static PREV_CPU: Mutex<Option<(u64, u64)>> = Mutex::new(None);

        let read_times = || -> Option<(u64, u64)> {
            let mut idle = FILETIME { dw_low_date_time: 0, dw_high_date_time: 0 };
            let mut kernel = FILETIME { dw_low_date_time: 0, dw_high_date_time: 0 };
            let mut user = FILETIME { dw_low_date_time: 0, dw_high_date_time: 0 };
            if GetSystemTimes(&mut idle, &mut kernel, &mut user) != 0 {
                Some((idle.as_100ns(), kernel.as_100ns() + user.as_100ns()))
            } else {
                None
            }
        };

        let cpu = if let Some((idle_now, total_now)) = read_times() {
            let mut guard = PREV_CPU.lock().ok();
            let prev = guard.as_deref().copied().flatten();
            let (idle_prev, total_prev, idle_cur, total_cur) = if let Some((pi, pt)) = prev {
                if total_now > pt {
                    (pi, pt, idle_now, total_now)
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(60));
                    let (i2, t2) = read_times().unwrap_or((idle_now, total_now));
                    (idle_now, total_now, i2, t2)
                }
            } else {
                // First call (e.g. one-shot CLI/MCP): take a real 60ms delta instead of boot-time average!
                std::thread::sleep(std::time::Duration::from_millis(60));
                let (i2, t2) = read_times().unwrap_or((idle_now, total_now));
                (idle_now, total_now, i2, t2)
            };
            if let Some(ref mut g) = guard {
                **g = Some((idle_cur, total_cur));
            }
            let d_total = total_cur.saturating_sub(total_prev);
            let d_idle = idle_cur.saturating_sub(idle_prev);
            if d_total > 0 {
                (100.0 * (1.0 - d_idle as f64 / d_total as f64) as f32).clamp(0.0, 100.0)
            } else {
                0.0
            }
        } else {
            0.0
        };

        let mut mem = MEMORYSTATUSEX {
            dw_length: mem::size_of::<MEMORYSTATUSEX>() as u32,
            dw_memory_load: 0,
            ull_total_phys: 0,
            ull_avail_phys: 0,
            ull_total_page_file: 0,
            ull_avail_page_file: 0,
            ull_total_virtual: 0,
            ull_avail_virtual: 0,
            ull_avail_extended_virtual: 0,
        };
        let (ram_used_mb, ram_total_mb) =
            if GlobalMemoryStatusEx(&mut mem) != 0 && mem.ull_total_phys > 0 {
                let total = mem.ull_total_phys as f64 / (1024.0 * 1024.0);
                let used = (mem.ull_total_phys - mem.ull_avail_phys) as f64 / (1024.0 * 1024.0);
                (used as f32, total as f32)
            } else {
                (0.0, 0.0)
            };

        FastMetrics {
            cpu_percent: cpu,
            ram_used_mb,
            ram_total_mb,
            net_rx_kbps: 0.0,
            net_tx_kbps: 0.0,
        }
    }
}

#[cfg(not(windows))]
fn sample_fast_win32() -> FastMetrics {
    FastMetrics {
        cpu_percent: 0.0,
        ram_used_mb: 0.0,
        ram_total_mb: 0.0,
        net_rx_kbps: 0.0,
        net_tx_kbps: 0.0,
    }
}

// ---------------------------------------------------------------------------
// Thermal metrics (battery / AC) via GetSystemPowerStatus.
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn sample_thermal_win32() -> ThermalMetrics {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemPowerStatus(lp_system_power_status: *mut SYSTEM_POWER_STATUS) -> i32;
    }

    #[repr(C)]
    struct SYSTEM_POWER_STATUS {
        ac_line_status: u8,
        battery_flag: u8,
        battery_life_percent: u8,
        reserved1: u8,
        battery_life_time: u32,
        battery_full_life_time: u32,
    }

    unsafe {
        let mut status = SYSTEM_POWER_STATUS {
            ac_line_status: 0,
            battery_flag: 0,
            battery_life_percent: 0,
            reserved1: 0,
            battery_life_time: 0,
            battery_full_life_time: 0,
        };
        if GetSystemPowerStatus(&mut status) != 0 {
            ThermalMetrics {
                cpu_temp_c: None,
                fan_rpm: None,
                battery_percent: Some(status.battery_life_percent as f32),
                on_ac_power: status.ac_line_status == 1,
            }
        } else {
            ThermalMetrics {
                cpu_temp_c: None,
                fan_rpm: None,
                battery_percent: None,
                on_ac_power: false,
            }
        }
    }
}

#[cfg(not(windows))]
fn sample_thermal_win32() -> ThermalMetrics {
    ThermalMetrics {
        cpu_temp_c: None,
        fan_rpm: None,
        battery_percent: None,
        on_ac_power: false,
    }
}

// ---------------------------------------------------------------------------
// Storage metrics via GetLogicalDriveStringsW + GetDiskFreeSpaceExW.
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn sample_storage_win32() -> StorageMetrics {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLogicalDriveStringsW(n_buffer_length: u32, lp_buffer: *mut u16) -> u32;
        fn GetDiskFreeSpaceExW(
            lp_directory_name: *const u16,
            lp_free_bytes_available: *mut u64,
            lp_total_number_of_bytes: *mut u64,
            lp_total_number_of_free_bytes: *mut u64,
        ) -> i32;
    }

    unsafe {
        let mut buf = [0u16; 4096];
        let len = GetLogicalDriveStringsW(buf.len() as u32, buf.as_mut_ptr());
        if len == 0 || len as usize > buf.len() {
            return StorageMetrics { drives: vec![] };
        }

        let mut drives = vec![];
        let mut i = 0;
        while i < len as usize {
            let end = buf[i..].iter().position(|&c| c == 0).unwrap_or(buf.len() - i);
            let name = String::from_utf16_lossy(&buf[i..i + end]);
            if !name.is_empty() {
                let mut free_avail: u64 = 0;
                let mut total: u64 = 0;
                let mut _free_total: u64 = 0;
                let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
                if GetDiskFreeSpaceExW(
                    wide.as_ptr(),
                    &mut free_avail,
                    &mut total,
                    &mut _free_total,
                ) != 0 && total > 0
                {
                    let used_gb = (total - free_avail) as f64 / (1024.0 * 1024.0 * 1024.0);
                    let total_gb = total as f64 / (1024.0 * 1024.0 * 1024.0);
                    drives.push(core_telemetry::DriveHealth {
                        name,
                        used_gb: used_gb as f32,
                        total_gb: total_gb as f32,
                        health_status: "healthy".to_string(),
                    });
                }
            }
            i += end + 1;
        }
        StorageMetrics { drives }
    }
}

#[cfg(not(windows))]
fn sample_storage_win32() -> StorageMetrics {
    StorageMetrics { drives: vec![] }
}

// ---------------------------------------------------------------------------
// Connected device enumeration via EnumDisplayMonitors + GetRawInputDeviceList.
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn enumerate_connected_devices_win32() -> Vec<DeviceNode> {
    use std::mem;
    use std::ptr;

    #[link(name = "user32")]
    extern "system" {
        fn EnumDisplayMonitors(
            hdc: *mut std::ffi::c_void,
            lprc_clip: *mut std::ffi::c_void,
            lpfn_enum: MONITORENUMPROC,
            dw_data: usize,
        ) -> i32;
        fn GetRawInputDeviceList(
            p_raw_input_device_list: *mut RAWINPUTDEVICELIST,
            p_num_devices: *mut u32,
            cb_size: u32,
        ) -> u32;
    }

    type MONITORENUMPROC =
        unsafe extern "system" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, *mut std::ffi::c_void, usize) -> i32;

    #[repr(C)]
    struct RAWINPUTDEVICELIST {
        h_device: *mut std::ffi::c_void,
        dw_type: u32,
    }

    const RIM_TYPEMOUSE: u32 = 0;
    const RIM_TYPEKEYBOARD: u32 = 1;
    const RIM_TYPEHID: u32 = 2;

    let mut nodes: Vec<DeviceNode> = Vec::new();

    // Displays via EnumDisplayMonitors.
    unsafe {
        let _ = EnumDisplayMonitors(
            ptr::null_mut(),
            ptr::null_mut(),
            enum_monitors_callback,
            &mut nodes as *mut Vec<DeviceNode> as usize,
        );
    }

    // Raw input devices (keyboard/mouse/HID).
    unsafe {
        let mut num: u32 = 0;
        let _ = GetRawInputDeviceList(
            ptr::null_mut(),
            &mut num,
            mem::size_of::<RAWINPUTDEVICELIST>() as u32,
        );
        if num > 0 {
            let mut list: Vec<RAWINPUTDEVICELIST> = (0..num as usize)
                .map(|_| RAWINPUTDEVICELIST {
                    h_device: ptr::null_mut(),
                    dw_type: 0,
                })
                .collect();
            let got = GetRawInputDeviceList(
                list.as_mut_ptr(),
                &mut num,
                mem::size_of::<RAWINPUTDEVICELIST>() as u32,
            );
            if got > 0 {
                for dev in list.iter().take(num as usize) {
                    let kind = match dev.dw_type {
                        RIM_TYPEMOUSE => DeviceKind::Input,
                        RIM_TYPEKEYBOARD => DeviceKind::Input,
                        RIM_TYPEHID => DeviceKind::Input,
                        _ => DeviceKind::Other,
                    };
                    nodes.push(DeviceNode::new(
                        format!("rawinput-{:p}", dev.h_device),
                        "Raw Input Device",
                        kind,
                    ));
                }
            }
        }
    }

    nodes
}

#[cfg(windows)]
unsafe extern "system" fn enum_monitors_callback(
    _hmonitor: *mut std::ffi::c_void,
    _hdc: *mut std::ffi::c_void,
    _lprc_rect: *mut std::ffi::c_void,
    dw_data: usize,
) -> i32 {
    let nodes = dw_data as *mut Vec<DeviceNode>;
    (*nodes).push(DeviceNode::new(
        format!("display-{}", (*nodes).len()),
        "Display Monitor",
        DeviceKind::Display,
    ));
    1
}

#[cfg(not(windows))]
fn enumerate_connected_devices_win32() -> Vec<DeviceNode> {
    Vec::new()
}
