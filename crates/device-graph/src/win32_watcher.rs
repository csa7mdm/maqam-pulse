//! Zen Pulse Stage 2: Win32 device event watcher.
//!
//! `DeviceEventWatcher` spawns ONE background thread hosting a Win32
//! message-only window (`HWND_MESSAGE`). It blocks on `GetMessageW` (0 Hz
//! polling / 0.00% CPU) and pushes `DeviceEvent`s into an
//! `mpsc::Receiver<DeviceEvent>`. `Drop` posts `WM_QUIT` and joins the thread.
//! Pure `std`, zero external crates. Non-Windows stub included.

use core_telemetry::DeviceEvent;
use std::sync::mpsc;

/// A `Send` + `Sync` wrapper around a raw HWND pointer (Windows only).
#[cfg(windows)]
#[derive(Clone, Copy)]
struct Hwnd(*mut std::ffi::c_void);
#[cfg(windows)]
unsafe impl Send for Hwnd {}
#[cfg(windows)]
unsafe impl Sync for Hwnd {}

/// Non-Windows placeholder so the struct type is uniform across platforms.
#[cfg(not(windows))]
#[derive(Clone, Copy)]
struct Hwnd;

/// Background watcher for OS device events.
pub struct DeviceEventWatcher {
    _thread_id: std::thread::ThreadId,
    #[allow(dead_code)]
    join_handle: Option<std::thread::JoinHandle<std::thread::ThreadId>>,
    #[allow(dead_code)]
    hwnd: std::sync::Arc<std::sync::Mutex<Option<Hwnd>>>,
    receiver: mpsc::Receiver<DeviceEvent>,
}

impl DeviceEventWatcher {
    /// Start the watcher thread.
    pub fn start() -> std::io::Result<Self> {
        #[cfg(windows)]
        return start_windows();
        #[cfg(not(windows))]
        return start_stub();
    }

    /// Receive the next device event (blocks until one arrives or the watcher
    /// is dropped).
    pub fn recv(&self) -> Option<DeviceEvent> {
        self.receiver.recv().ok()
    }
}

impl Drop for DeviceEventWatcher {
    fn drop(&mut self) {
        #[cfg(windows)]
        drop_windows(&self.hwnd, self.join_handle.take());
        #[cfg(not(windows))]
        drop_stub();
    }
}

// ---------------------------------------------------------------------------
// Windows implementation.
// ---------------------------------------------------------------------------

#[cfg(windows)]
#[allow(clippy::upper_case_acronyms)]
mod ffi {
    use std::os::raw::c_void;

    #[link(name = "user32")]
    extern "system" {
        pub fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            h_wnd_parent: *mut c_void,
            h_menu: *mut c_void,
            h_instance: *mut c_void,
            lp_param: *mut c_void,
        ) -> *mut c_void;
        pub fn DefWindowProcW(
            h_wnd: *mut c_void,
            msg: u32,
            w_param: usize,
            l_param: isize,
        ) -> isize;
        pub fn RegisterClassW(lp_wnd_class: *const super::WNDCLASSW) -> u16;
        pub fn GetMessageW(
            lp_msg: *mut super::MSG,
            h_wnd: *mut c_void,
            w_msg_filter_min: u32,
            w_msg_filter_max: u32,
        ) -> i32;
        pub fn TranslateMessage(lp_msg: *const super::MSG) -> i32;
        pub fn DispatchMessageW(lp_msg: *const super::MSG) -> isize;
        pub fn PostMessageW(
            h_wnd: *mut c_void,
            msg: u32,
            w_param: usize,
            l_param: isize,
        ) -> i32;
        pub fn SetWindowLongPtrW(
            h_wnd: *mut c_void,
            n_index: i32,
            dw_new_long: isize,
        ) -> isize;
        pub fn GetWindowLongPtrW(h_wnd: *mut c_void, n_index: i32) -> isize;
        pub fn RegisterDeviceNotificationW(
            h_recipient: *mut c_void,
            lp_notification_filter: *mut c_void,
            flags: u32,
        ) -> *mut c_void;
    }

    pub const HWND_MESSAGE: *mut c_void = -3isize as *mut c_void;
    pub const WM_DEVICECHANGE: u32 = 0x0219;
    pub const WM_DISPLAYCHANGE: u32 = 0x007E;
    pub const WM_QUIT: u32 = 0x0012;
    pub const GWLP_USERDATA: i32 = -21;
    pub const DBT_DEVICEARRIVAL: u32 = 0x8000;
    pub const DBT_DEVICEREMOVECOMPLETE: u32 = 0x8004;
    pub const DEVICE_NOTIFY_WINDOW_HANDLE: u32 = 0x00000000;

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct WNDCLASSW {
        pub style: u32,
        pub lpfn_wnd_proc: usize,
        pub h_instance: *mut c_void,
        pub h_icon: *mut c_void,
        pub h_cursor: *mut c_void,
        pub hbr_background: *mut c_void,
        pub lpsz_menu_name: *const u16,
        pub lpsz_class_name: *const u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct MSG {
        pub h_wnd: *mut c_void,
        pub message: u32,
        pub w_param: usize,
        pub l_param: isize,
        pub time: u32,
        pub pt: POINT,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct POINT {
        pub x: i32,
        pub y: i32,
    }
}

#[cfg(windows)]
use ffi::*;

#[cfg(windows)]
fn start_windows() -> std::io::Result<DeviceEventWatcher> {
    use std::ptr;
    use std::sync::{Arc, Mutex};
    use std::thread;

    let class_name: Vec<u16> = "ZenPulseWatcher\0".encode_utf16().collect();

    let hwnd_shared: Arc<Mutex<Option<Hwnd>>> = Arc::new(Mutex::new(None));
    let hwnd_shared_clone = hwnd_shared.clone();

    let (tx, rx) = mpsc::channel::<DeviceEvent>();

    let thread = thread::spawn(move || {
        let thread_id = std::thread::current().id();
        unsafe {
            let wnd_class = WNDCLASSW {
                style: 0,
                lpfn_wnd_proc: wnd_proc as *const () as usize,
                h_instance: ptr::null_mut(),
                h_icon: ptr::null_mut(),
                h_cursor: ptr::null_mut(),
                hbr_background: ptr::null_mut(),
                lpsz_menu_name: ptr::null(),
                lpsz_class_name: class_name.as_ptr(),
            };
            if RegisterClassW(&wnd_class) == 0 {
                return thread_id;
            }
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                ptr::null(),
                0,
                0, 0, 0, 0,
                HWND_MESSAGE,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            if hwnd.is_null() {
                return thread_id;
            }
            {
                let mut guard = hwnd_shared_clone.lock().unwrap();
                *guard = Some(Hwnd(hwnd));
            }

            let tx_ptr = Box::into_raw(Box::new(tx)) as isize;
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, tx_ptr);

            let _ = RegisterDeviceNotificationW(
                hwnd,
                ptr::null_mut(),
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );

            let mut msg = MSG {
                h_wnd: ptr::null_mut(),
                message: 0,
                w_param: 0,
                l_param: 0,
                time: 0,
                pt: POINT { x: 0, y: 0 },
            };
            loop {
                let result = GetMessageW(&mut msg, hwnd, 0, 0);
                if result <= 0 {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let _ = Box::from_raw(tx_ptr as *mut mpsc::Sender<DeviceEvent>);
        }
        thread_id
    });

    let thread_id = thread.thread().id();

    Ok(DeviceEventWatcher {
        _thread_id: thread_id,
        join_handle: Some(thread),
        hwnd: hwnd_shared,
        receiver: rx,
    })
}

#[cfg(windows)]
extern "system" fn wnd_proc(
    h_wnd: *mut std::ffi::c_void,
    msg: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    if msg == WM_DEVICECHANGE || msg == WM_DISPLAYCHANGE {
        unsafe {
            let ptr = GetWindowLongPtrW(h_wnd, GWLP_USERDATA);
            if ptr != 0 {
                let tx = &*(ptr as *const mpsc::Sender<DeviceEvent>);
                let event = if msg == WM_DISPLAYCHANGE {
                    DeviceEvent::DisplayChanged
                } else {
                    match w_param as u32 {
                        DBT_DEVICEARRIVAL => DeviceEvent::Connected(
                            core_telemetry::DeviceInfo {
                                id: "device".to_string(),
                                name: "Device".to_string(),
                                kind: "other".to_string(),
                            },
                        ),
                        DBT_DEVICEREMOVECOMPLETE => {
                            DeviceEvent::Disconnected("device".to_string())
                        }
                        _ => return DefWindowProcW(h_wnd, msg, w_param, l_param),
                    }
                };
                let _ = tx.send(event);
            }
        }
    }
    unsafe { DefWindowProcW(h_wnd, msg, w_param, l_param) }
}

#[cfg(windows)]
fn drop_windows(
    hwnd: &std::sync::Arc<std::sync::Mutex<Option<Hwnd>>>,
    join_handle: Option<std::thread::JoinHandle<std::thread::ThreadId>>,
) {
    unsafe {
        if let Some(Hwnd(h)) = hwnd.lock().unwrap().take() {
            let _ = PostMessageW(h, WM_QUIT, 0, 0);
        }
    }
    if let Some(handle) = join_handle {
        let _ = handle.join();
    }
}

#[cfg(not(windows))]
fn start_stub() -> std::io::Result<DeviceEventWatcher> {
    let (_tx, rx) = mpsc::channel::<DeviceEvent>();
    Ok(DeviceEventWatcher {
        _thread_id: std::thread::current().id(),
        join_handle: None,
        hwnd: std::sync::Arc::new(std::sync::Mutex::new(None)),
        receiver: rx,
    })
}

#[cfg(not(windows))]
fn drop_stub() {
    let _ = ();
}
