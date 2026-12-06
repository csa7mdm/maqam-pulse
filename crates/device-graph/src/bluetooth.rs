#![allow(clippy::upper_case_acronyms, non_camel_case_types)]
//! Pure-Rust Win32 Bluetooth Radio & Paired Device Bridge Scanner (zero external crates).
//!
//! Powers the Wanis Offline Rescue Bridge: discovers local Bluetooth radios and paired phones
//! so Maqam Pulse can relay offline network diagnostics when the home Wi-Fi/Router is down.

#[derive(Debug, Clone)]
pub struct BluetoothPeer {
    pub name: String,
    pub connected: bool,
    pub authenticated: bool,
    pub remembered: bool,
}

#[derive(Debug, Clone)]
pub struct BluetoothBridgeReport {
    pub radio_present: bool,
    pub paired_devices: Vec<BluetoothPeer>,
    pub bridge_ready: bool,
    pub summary_en: String,
    pub summary_ar: String,
}

/// Inspect local Bluetooth radio and paired peers for Offline Rescue Bridge readiness.
pub fn bluetooth_bridge_status() -> BluetoothBridgeReport {
    #[cfg(windows)]
    {
        win32_bt::scan_bluetooth()
    }
    #[cfg(not(windows))]
    {
        BluetoothBridgeReport {
            radio_present: false,
            paired_devices: Vec::new(),
            bridge_ready: false,
            summary_en: "Bluetooth bridge probe is Windows-native in v1.0; use Air-Gapped Auto-QR on this OS.".to_string(),
            summary_ar: "فحص البلوتوث المباشر يعمل على ويندوز؛ استخدم كود الإنقاذ QR على هذا النظام.".to_string(),
        }
    }
}

#[cfg(windows)]
mod win32_bt {
    use super::{BluetoothBridgeReport, BluetoothPeer};
    use std::ffi::c_void;
    use std::mem;

    type HANDLE = *mut c_void;
    type HBLUETOOTH_RADIO_FIND = *mut c_void;
    type HBLUETOOTH_DEVICE_FIND = *mut c_void;
    type BOOL = i32;

    #[repr(C)]
    struct BLUETOOTH_FIND_RADIO_PARAMS {
        dw_size: u32,
    }

    #[repr(C)]
    struct BLUETOOTH_DEVICE_SEARCH_PARAMS {
        dw_size: u32,
        f_return_authenticated: BOOL,
        f_return_remembered: BOOL,
        f_return_unknown: BOOL,
        f_return_connected: BOOL,
        f_issue_inquiry: BOOL,
        c_timeout_multiplier: u8,
        h_radio: HANDLE,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct SYSTEMTIME {
        w_year: u16,
        w_month: u16,
        w_day_of_week: u16,
        w_day: u16,
        w_hour: u16,
        w_minute: u16,
        w_second: u16,
        w_milliseconds: u16,
    }

    #[repr(C)]
    struct BLUETOOTH_DEVICE_INFO {
        dw_size: u32,
        address: u64,
        ul_class_of_device: u32,
        f_connected: BOOL,
        f_remembered: BOOL,
        f_authenticated: BOOL,
        st_last_seen: SYSTEMTIME,
        st_last_used: SYSTEMTIME,
        sz_name: [u16; 248],
    }

    #[link(name = "bthprops")]
    extern "system" {
        fn BluetoothFindFirstRadio(
            pbtfrp: *const BLUETOOTH_FIND_RADIO_PARAMS,
            ph_radio: *mut HANDLE,
        ) -> HBLUETOOTH_RADIO_FIND;
        fn BluetoothFindRadioClose(h_find: HBLUETOOTH_RADIO_FIND) -> BOOL;
        fn BluetoothFindFirstDevice(
            pbtsp: *const BLUETOOTH_DEVICE_SEARCH_PARAMS,
            pbtdi: *mut BLUETOOTH_DEVICE_INFO,
        ) -> HBLUETOOTH_DEVICE_FIND;
        fn BluetoothFindNextDevice(
            h_find: HBLUETOOTH_DEVICE_FIND,
            pbtdi: *mut BLUETOOTH_DEVICE_INFO,
        ) -> BOOL;
        fn BluetoothFindDeviceClose(h_find: HBLUETOOTH_DEVICE_FIND) -> BOOL;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CloseHandle(h: HANDLE) -> BOOL;
    }

    pub fn scan_bluetooth() -> BluetoothBridgeReport {
        unsafe {
            let rparams = BLUETOOTH_FIND_RADIO_PARAMS {
                dw_size: mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
            };
            let mut h_radio: HANDLE = std::ptr::null_mut();
            let h_find_radio = BluetoothFindFirstRadio(&rparams, &mut h_radio);
            if h_find_radio.is_null() {
                return BluetoothBridgeReport {
                    radio_present: false,
                    paired_devices: Vec::new(),
                    bridge_ready: false,
                    summary_en: "No active Bluetooth radio detected. Air-Gapped Auto-QR Rescue remains available.".to_string(),
                    summary_ar: "مفيش بلوتوث شغال حاليًا على الجهاز — كود الإنقاذ QR شغال معاك كبديل فوري.".to_string(),
                };
            }

            let sp = BLUETOOTH_DEVICE_SEARCH_PARAMS {
                dw_size: mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32,
                f_return_authenticated: 1,
                f_return_remembered: 1,
                f_return_unknown: 0,
                f_return_connected: 1,
                f_issue_inquiry: 0, // instant cached lookup (<5ms), zero radio blocking!
                c_timeout_multiplier: 0,
                h_radio,
            };

            let mut info: BLUETOOTH_DEVICE_INFO = mem::zeroed();
            info.dw_size = mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;

            let mut peers = Vec::new();
            let h_find_dev = BluetoothFindFirstDevice(&sp, &mut info);
            if !h_find_dev.is_null() {
                loop {
                    let len = info.sz_name.iter().position(|&c| c == 0).unwrap_or(248);
                    let name = String::from_utf16_lossy(&info.sz_name[..len]).trim().to_string();
                    if !name.is_empty() {
                        peers.push(BluetoothPeer {
                            name,
                            connected: info.f_connected != 0,
                            authenticated: info.f_authenticated != 0,
                            remembered: info.f_remembered != 0,
                        });
                    }
                    if peers.len() >= 16 {
                        break;
                    }
                    if BluetoothFindNextDevice(h_find_dev, &mut info) == 0 {
                        break;
                    }
                }
                let _ = BluetoothFindDeviceClose(h_find_dev);
            }

            if !h_radio.is_null() {
                let _ = CloseHandle(h_radio);
            }
            let _ = BluetoothFindRadioClose(h_find_radio);

            let paired_count = peers.len();
            let bridge_ready = paired_count > 0;
            let summary_en = if bridge_ready {
                format!("Bluetooth radio active with {paired_count} paired device(s). Ready for Wanis Offline Rescue Bridge.")
            } else {
                "Bluetooth radio active, but no paired phone yet. Pair a phone in Windows Settings to enable Offline Rescue Bridge.".to_string()
            };
            let summary_ar = if bridge_ready {
                format!("البلوتوث شغال ومتسجل عليه {paired_count} جهاز مقترن — جاهز لجسر الإنقاذ الأوفلاين (ونيس) لو الراوتر فصل!")
            } else {
                "البلوتوث شغال بس لسه مفيش موبايل مقترن — اربط موبايلك بالبلوتوث مرة واحدة عشان جسر الإنقاذ يشتغل لو النت فصل.".to_string()
            };

            BluetoothBridgeReport {
                radio_present: true,
                paired_devices: peers,
                bridge_ready,
                summary_en,
                summary_ar,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bluetooth_probe_does_not_panic() {
        let rep = bluetooth_bridge_status();
        assert!(!rep.summary_en.is_empty());
        assert!(!rep.summary_ar.is_empty());
    }
}
