#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::upper_case_acronyms)]
//! Zen Pulse v0.3.1 (`zen-pulse`): Pure-Rust Native Win32 Zen Overlay + Focus Instrument.
//!
//! - Zero black terminal window in release builds (`windows_subsystem = "windows"`).
//! - Drag anywhere on screen (remembers position across expand/collapse).
//! - Right-click opens a full native context menu (never accidentally exits!).
//! - Clickable rounded pill buttons: `[Focus]`, `[Audio]`, `[Theme]`, `[Pin]`, `[Studio]`, `[?]`.
//! - First-run Onboarding Guide explaining controls + Claude/Antigravity/ChatGPT MCP setup.

#[cfg(windows)]
use core_telemetry::{DeviceEvent, DeviceInfo, MultiRateScheduler, SmoothedTelemetry};
use core_telemetry::PlatformTelemetryProvider;
#[cfg(windows)]
use device_graph::{net_pulse, top_processes, DeviceEventWatcher, DeviceGraph};
use device_graph::WindowsTelemetryProvider;
#[cfg(windows)]
use focus_audio::{PomodoroPhase, PomodoroTimer, SoundscapePlayer};
use focus_audio::SoundscapePreset;
#[cfg(windows)]
use persona_engine::HealthState;
use persona_engine::{PersonaPack, ThemePack};
use std::env;
use std::fs;
use std::path::PathBuf;

#[cfg(windows)]
const EMBED_STUDIO_HTML: &str = include_str!("../../../studio/index.html");

struct CliConfig {
    persona_id: String,
    theme_id: String,
    soundscape_id: String,
    start_focus: bool,
    enable_audio: bool,
    start_pinned: bool,
    duration_secs: Option<u64>,
    packs_root: Option<PathBuf>,
    share_card_path: Option<PathBuf>,
}

fn parse_cli() -> CliConfig {
    let args: Vec<String> = env::args().collect();
    let mut cfg = CliConfig {
        persona_id: "egyptian-zen".to_string(),
        theme_id: "nile-dusk".to_string(),
        soundscape_id: "deep-brown".to_string(),
        start_focus: false,
        enable_audio: false,
        start_pinned: false,
        duration_secs: None,
        packs_root: Some(PathBuf::from("packs")),
        share_card_path: None,
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--persona" if i + 1 < args.len() => {
                i += 1;
                cfg.persona_id = args[i].clone();
            }
            "--theme" if i + 1 < args.len() => {
                i += 1;
                cfg.theme_id = args[i].clone();
            }
            "--soundscape" if i + 1 < args.len() => {
                i += 1;
                cfg.soundscape_id = args[i].clone();
                cfg.enable_audio = true;
            }
            "--focus" => cfg.start_focus = true,
            "--pinned" => cfg.start_pinned = true,
            "--duration" if i + 1 < args.len() => {
                i += 1;
                cfg.duration_secs = args[i].parse::<u64>().ok();
            }
            "--packs" if i + 1 < args.len() => {
                i += 1;
                cfg.packs_root = Some(PathBuf::from(&args[i]));
            }
            "--share-card" => {
                let path = if i + 1 < args.len() && !args[i + 1].starts_with("--") {
                    i += 1;
                    PathBuf::from(&args[i])
                } else {
                    PathBuf::from("zen-pulse-card.svg")
                };
                cfg.share_card_path = Some(path);
            }
            _ => {}
        }
        i += 1;
    }
    cfg
}

fn rgb_hex(c: persona_engine::Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

fn write_share_card(path: &PathBuf, persona: &PersonaPack, theme: &ThemePack, soundscape: &str) {
    let provider = WindowsTelemetryProvider;
    let fast = provider.sample_fast();
    let ram_pct = if fast.ram_total_mb > 0.0 {
        fast.ram_used_mb / fast.ram_total_mb * 100.0
    } else {
        0.0
    };
    let (st, copy) = persona.resolve(fast.cpu_percent, ram_pct, None, false);
    let devices = provider.enumerate_connected_devices().len();
    let accent = rgb_hex(theme.accent_for(st));
    let bg = rgb_hex(theme.background);
    let surface = rgb_hex(theme.surface);
    let border = rgb_hex(theme.border);
    let fg = rgb_hex(theme.text_primary);
    let muted = rgb_hex(theme.text_muted);

    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="760" height="194" viewBox="0 0 760 194">
  <rect x="1" y="1" width="758" height="192" rx="22" fill="{bg}" stroke="{border}" stroke-width="1.5"/>
  <circle cx="34" cy="40" r="9" fill="{accent}" fill-opacity="0.25"/>
  <circle cx="34" cy="40" r="5" fill="{accent}"/>
  <text x="54" y="46" fill="{fg}" font-family="Segoe UI, sans-serif" font-size="18" font-weight="700">Zen Pulse — {persona_name}</text>
  <rect x="516" y="24" width="220" height="28" rx="14" fill="{surface}" stroke="{border}" stroke-width="1"/>
  <text x="626" y="42" text-anchor="middle" fill="{accent}" font-family="Segoe UI, sans-serif" font-size="11.5" font-weight="600">Pure Rust · 0.00% CPU · Zero Electron</text>
  <rect x="24" y="68" width="712" height="60" rx="14" fill="{surface}" stroke="{border}" stroke-width="1"/>
  <text x="42" y="93" fill="{muted}" font-family="Segoe UI, sans-serif" font-size="12.5">CPU {cpu:.1}%   ·   RAM {ram_used:.1} / {ram_tot:.1} GB ({ram_pct:.0}%)   ·   {devices} Devices</text>
  <text x="42" y="116" fill="{fg}" font-family="Segoe UI, sans-serif" font-size="13" font-weight="600">Theme: {theme_id}   ·   Soundscape: {soundscape}</text>
  <text x="716" y="106" text-anchor="end" fill="{accent}" font-family="Segoe UI, sans-serif" font-size="17" font-weight="700">{copy}</text>
  <rect x="24" y="142" width="712" height="34" rx="10" fill="{bg}" stroke="{border}" stroke-width="1"/>
  <text x="40" y="163" fill="{accent}" font-family="Consolas, monospace" font-size="12">$ zen-pulse --persona {persona_id} --theme {theme_id} --soundscape {soundscape}</text>
</svg>
"##,
        bg = bg,
        border = border,
        accent = accent,
        fg = fg,
        muted = muted,
        surface = surface,
        persona_name = xml_escape(&persona.name),
        persona_id = xml_escape(&persona.id),
        theme_id = xml_escape(&theme.id),
        copy = xml_escape(copy),
        cpu = fast.cpu_percent,
        ram_used = fast.ram_used_mb / 1024.0,
        ram_tot = fast.ram_total_mb / 1024.0,
        ram_pct = ram_pct,
        devices = devices,
        soundscape = xml_escape(soundscape)
    );

    let _ = fs::write(path, svg);
}

fn main() {
    let cfg = parse_cli();
    let persona = PersonaPack::load_by_id(&cfg.persona_id, cfg.packs_root.as_deref());
    let theme = ThemePack::load_by_id(&cfg.theme_id, cfg.packs_root.as_deref());

    if let Some(card_path) = &cfg.share_card_path {
        write_share_card(card_path, &persona, &theme, &cfg.soundscape_id);
        return;
    }

    let soundscape = SoundscapePreset::from_id(&cfg.soundscape_id, cfg.packs_root.as_deref());

    #[cfg(windows)]
    win32_overlay::run(
        persona,
        theme,
        soundscape,
        cfg.start_focus,
        cfg.enable_audio,
        cfg.start_pinned,
        cfg.duration_secs,
    );

    #[cfg(not(windows))]
    {
        let _ = (
            persona,
            theme,
            soundscape,
            cfg.start_focus,
            cfg.enable_audio,
            cfg.start_pinned,
            cfg.duration_secs,
        );
    }
}

#[cfg(windows)]
mod win32_overlay {
    use super::*;
    use std::cell::RefCell;
    use std::ffi::c_void;
    use std::mem;
    use std::ptr;
    use std::time::{Duration, Instant};

    type HWND = *mut c_void;
    type HDC = *mut c_void;
    type HINSTANCE = *mut c_void;
    type HICON = *mut c_void;
    type HBRUSH = *mut c_void;
    type HPEN = *mut c_void;
    type HFONT = *mut c_void;
    type HGDIOBJ = *mut c_void;
    type HCURSOR = *mut c_void;
    type HMENU = *mut c_void;
    type WPARAM = usize;
    type LPARAM = isize;
    type LRESULT = isize;
    type ATOM = u16;
    type BOOL = i32;

    const WS_POPUP: u32 = 0x8000_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_EX_TOPMOST: u32 = 0x0000_0008;
    const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
    const WS_EX_LAYERED: u32 = 0x0008_0000;
    const LWA_ALPHA: u32 = 0x0000_0002;
    const SM_CXSCREEN: i32 = 0;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const HWND_TOPMOST: HWND = (-1isize) as HWND;

    const WM_DESTROY: u32 = 0x0002;
    const WM_PAINT: u32 = 0x000F;
    const WM_ERASEBKGND: u32 = 0x0014;
    const WM_NCLBUTTONDOWN: u32 = 0x00A1;
    const WM_KEYDOWN: u32 = 0x0100;
    const WM_TIMER: u32 = 0x0113;
    const WM_MOUSEMOVE: u32 = 0x0200;
    const WM_LBUTTONDOWN: u32 = 0x0201;
    const WM_LBUTTONUP: u32 = 0x0202;
    const WM_RBUTTONUP: u32 = 0x0205;
    const WM_MOUSEWHEEL: u32 = 0x020A;
    const WM_MOUSELEAVE: u32 = 0x02A3;
    const WM_HOTKEY: u32 = 0x0312;
    const WM_TRAYICON: u32 = 0x8001; // WM_APP + 1

    const NIM_ADD: u32 = 0x0000_0000;
    const NIM_DELETE: u32 = 0x0000_0002;
    const NIF_MESSAGE: u32 = 0x0000_0001;
    const NIF_ICON: u32 = 0x0000_0002;
    const NIF_TIP: u32 = 0x0000_0004;
    const SW_HIDE: i32 = 0;
    const SW_SHOWNORMAL: i32 = 1;
    const IDI_APPLICATION: usize = 32512;
    // Windows 11 DWM Modern Material Constants
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
    const DWMWCP_ROUND: u32 = 2;
    const DWMSBT_TRANSIENTWINDOW: u32 = 3; // Win11 Native Acrylic Frosted Glass
    const SRCCOPY: u32 = 0x00CC_0020;
    const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;

    const HTCAPTION: WPARAM = 2;
    const VK_ESCAPE: usize = 0x1B;
    const MOD_ALT: u32 = 0x0001;
    const MOD_CONTROL: u32 = 0x0002;
    const HOTKEY_TOGGLE: i32 = 1;
    const HOTKEY_POMODORO: i32 = 2;
    const TIMER_TICK: usize = 1;
    const TIMER_EXIT: usize = 2;
    const TIMER_SPECTRUM: usize = 3;
    const VK_MEDIA_NEXT_TRACK: u8 = 0xB0;
    const VK_MEDIA_PREV_TRACK: u8 = 0xB1;
    const VK_MEDIA_PLAY_PAUSE: u8 = 0xB3;
    const KEYEVENTF_KEYUP: u32 = 0x0002;

    const MF_STRING: u32 = 0x0000_0000;
    const MF_POPUP: u32 = 0x0000_0010;
    const MF_SEPARATOR: u32 = 0x0000_0800;
    const MIIM_BITMAP: u32 = 0x0000_0080;
    const DIB_RGB_COLORS: u32 = 0;
    const BI_RGB: u32 = 0;
    const TPM_RETURNCMD: u32 = 0x0100;
    const TPM_NONOTIFY: u32 = 0x0080;

    const CMD_PIN: i32 = 101;
    const CMD_FOCUS: i32 = 102;
    const CMD_AUDIO: i32 = 103;
    const CMD_BIO_MUSIC: i32 = 104;
    const CMD_OPEN_AUDIO_CACHE: i32 = 105;
    const CMD_OPEN_MOODFORM: i32 = 106;
    const CMD_OPEN_MARKET: i32 = 107;
    const CMD_TOGGLE_WIDE: i32 = 108;
    const CMD_EDIT_LAYOUT: i32 = 109;
    const CMD_OPEN_WEB_MARKET: i32 = 113;
    const CMD_SRC_SEQ: i32 = 110;
    const CMD_SRC_BROWN: i32 = 111;
    const CMD_SRC_PINK: i32 = 112;
    const CMD_VOL_20: i32 = 120;
    const CMD_VOL_40: i32 = 121;
    const CMD_VOL_60: i32 = 122;
    const CMD_VOL_80: i32 = 123;
    const CMD_VOL_100: i32 = 124;
    const CMD_CHECK_UPDATE: i32 = 408;
    const CMD_THEME_NILE: i32 = 201;
    const CMD_THEME_SIWA: i32 = 202;
    const CMD_THEME_WASHI: i32 = 203;
    const CMD_THEME_CAIRO: i32 = 204;
    const CMD_PERSONA_EG: i32 = 301;
    const CMD_PERSONA_KYOTO: i32 = 302;
    const CMD_PERSONA_DATA: i32 = 303;
    const CMD_STUDIO: i32 = 401;
    const CMD_GUIDE: i32 = 402;
    const CMD_MCP_SETUP: i32 = 403;
    const CMD_HELP: i32 = 404;
    const CMD_WANIS_CARD: i32 = 405;
    const CMD_NET_RESCUE: i32 = 406;
    const CMD_CLOUD_APP: i32 = 407;
    const CMD_EXIT: i32 = 999;

    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;

    const TME_LEAVE: u32 = 0x0000_0002;
    const TRANSPARENT: i32 = 1;
    const PS_SOLID: i32 = 0;
    const DT_SINGLELINE: u32 = 0x0020;
    const DT_VCENTER: u32 = 0x0004;
    const DT_CENTER: u32 = 0x0001;
    const DT_RIGHT: u32 = 0x0002;
    const DT_LEFT: u32 = 0x0000;
    const DT_END_ELLIPSIS: u32 = 0x0000_8000;
    const DT_RTLREADING: u32 = 0x0002_0000;
    const FW_SEMIBOLD: i32 = 600;
    const FW_NORMAL: i32 = 400;
    const DEFAULT_CHARSET: u32 = 1;
    const CLEARTYPE_QUALITY: u32 = 5;

    const CALM_W: i32 = 292;
    const CALM_H: i32 = 44;
    const EXPANDED_W: i32 = 368;
    const WIDE_W: i32 = 668;
    const EXPANDED_H: i32 = 296;
    const PS_DASH: i32 = 1;
    const MARGIN_TOP: i32 = 20;
    const MARGIN_RIGHT: i32 = 22;
    const VISUAL_DEADBAND_PCT: f32 = 2.0;

    #[repr(C)]
    struct WNDCLASSW {
        style: u32,
        lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: HINSTANCE,
        h_icon: *mut c_void,
        h_cursor: HCURSOR,
        hbr_background: HBRUSH,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
    }

    #[repr(C)]
    struct POINT {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct RECT {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct MSG {
        hwnd: HWND,
        message: u32,
        w_param: WPARAM,
        l_param: LPARAM,
        time: u32,
        pt: POINT,
    }

    #[repr(C)]
    struct PAINTSTRUCT {
        hdc: HDC,
        f_erase: BOOL,
        rc_paint: RECT,
        f_restore: BOOL,
        f_inc_update: BOOL,
        rgb_reserved: [u8; 32],
    }

    #[repr(C)]
    struct TRACKMOUSEEVENT {
        cb_size: u32,
        dw_flags: u32,
        hwnd_track: HWND,
        dw_hover_time: u32,
    }

    #[repr(C)]
    struct NOTIFYICONDATAW {
        cb_size: u32,
        hwnd: HWND,
        u_id: u32,
        u_flags: u32,
        u_callback_message: u32,
        h_icon: HICON,
        sz_tip: [u16; 128],
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: HWND,
            dw_attribute: u32,
            pv_attribute: *const c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NOTIFYICONDATAW) -> BOOL;
        fn ShellExecuteW(
            hwnd: HWND,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
        fn LoadLibraryW(lp_lib_file_name: *const u16) -> HINSTANCE;
        fn GetProcAddress(h_module: HINSTANCE, lp_proc_name: *const u8) -> *const c_void;
    }

    #[repr(C)]
    struct MENUITEMINFOW {
        cb_size: u32,
        f_mask: u32,
        f_type: u32,
        f_state: u32,
        w_id: u32,
        h_sub_menu: HMENU,
        hbmp_checked: HGDIOBJ,
        hbmp_unchecked: HGDIOBJ,
        dw_item_data: usize,
        dw_type_data: *mut u16,
        cch: u32,
        hbmp_item: HGDIOBJ,
    }

    #[repr(C)]
    struct BITMAPINFOHEADER {
        bi_size: u32,
        bi_width: i32,
        bi_height: i32,
        bi_planes: u16,
        bi_bit_count: u16,
        bi_compression: u32,
        bi_size_image: u32,
        bi_x_pels_per_meter: i32,
        bi_y_pels_per_meter: i32,
        bi_clr_used: u32,
        bi_clr_important: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassW(lp_wnd_class: *const WNDCLASSW) -> ATOM;
        fn CreateWindowExW(
            dw_ex_style: u32,
            lp_class_name: *const u16,
            lp_window_name: *const u16,
            dw_style: u32,
            x: i32,
            y: i32,
            n_width: i32,
            n_height: i32,
            h_wnd_parent: HWND,
            h_menu: *mut c_void,
            h_instance: HINSTANCE,
            lp_param: *mut c_void,
        ) -> HWND;
        fn SetLayeredWindowAttributes(hwnd: HWND, cr_key: u32, b_alpha: u8, dw_flags: u32) -> BOOL;
        fn SetWindowPos(
            hwnd: HWND,
            h_wnd_insert_after: HWND,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> BOOL;
        fn GetWindowRect(hwnd: HWND, lp_rect: *mut RECT) -> BOOL;
        fn GetSystemMetrics(n_index: i32) -> i32;
        fn DefWindowProcW(hwnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
        fn GetMessageW(lp_msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> BOOL;
        fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
        fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
        fn PostQuitMessage(n_exit_code: i32);
        fn DestroyWindow(hwnd: HWND) -> BOOL;
        fn InvalidateRect(hwnd: HWND, lp_rect: *const RECT, b_erase: BOOL) -> BOOL;
        fn BeginPaint(hwnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
        fn EndPaint(hwnd: HWND, lp_paint: *const PAINTSTRUCT) -> BOOL;
        fn FillRect(hdc: HDC, lprc: *const RECT, hbr: HBRUSH) -> i32;
        fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut RECT, format: u32) -> i32;
        fn SetTimer(hwnd: HWND, id: usize, elapse_ms: u32, timer_func: *mut c_void) -> usize;
        fn KillTimer(hwnd: HWND, id: usize) -> BOOL;
        fn TrackMouseEvent(lp_event_track: *mut TRACKMOUSEEVENT) -> BOOL;
        fn RegisterHotKey(hwnd: HWND, id: i32, fs_modifiers: u32, vk: u32) -> BOOL;
        fn UnregisterHotKey(hwnd: HWND, id: i32) -> BOOL;
        fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
        fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
        fn SetProcessDpiAwarenessContext(value: isize) -> BOOL;
        fn ReleaseCapture() -> BOOL;
        fn SendMessageW(hwnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
        fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
        fn SetForegroundWindow(hwnd: HWND) -> BOOL;
        fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> BOOL;
        fn IsWindowVisible(hwnd: HWND) -> BOOL;
        fn CreatePopupMenu() -> HMENU;
        fn AppendMenuW(hmenu: HMENU, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
        fn SetMenuItemInfoW(
            hmenu: HMENU,
            item: u32,
            f_by_position: BOOL,
            lpmii: *const MENUITEMINFOW,
        ) -> BOOL;
        fn TrackPopupMenu(
            hmenu: HMENU,
            u_flags: u32,
            x: i32,
            y: i32,
            n_reserved: i32,
            hwnd: HWND,
            prc_rect: *const RECT,
        ) -> i32;
        fn DestroyMenu(hmenu: HMENU) -> BOOL;
        fn OpenClipboard(hwnd_new_owner: HWND) -> BOOL;
        fn EmptyClipboard() -> BOOL;
        fn SetClipboardData(u_format: u32, h_mem: *mut c_void) -> *mut c_void;
        fn CloseClipboard() -> BOOL;
        fn keybd_event(b_vk: u8, b_scan: u8, dw_flags: u32, dw_extra_info: usize);
        fn EnumWindows(lp_enum_func: unsafe extern "system" fn(HWND, LPARAM) -> BOOL, l_param: LPARAM) -> BOOL;
        fn GetWindowTextW(hwnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
        fn GetWindowThreadProcessId(hwnd: HWND, lpdw_process_id: *mut u32) -> u32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(dw_desired_access: u32, b_inherit_handle: BOOL, dw_process_id: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(h_process: *mut c_void, dw_flags: u32, lp_exe_name: *mut u16, lpdw_size: *mut u32) -> BOOL;
        fn CloseHandle(h_object: *mut c_void) -> BOOL;
    }

    #[repr(C)]
    struct GUID {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(pv_reserved: *mut c_void, dw_co_init: u32) -> i32;
        fn CoCreateInstance(
            rclsid: *const GUID,
            p_unk_outer: *mut c_void,
            dw_cls_context: u32,
            riid: *const GUID,
            ppv: *mut *mut c_void,
        ) -> i32;
    }

    static LIVE_AUDIO_PEAK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    /// Pure-Rust Windows Core Audio Master Peak Reader (IAudioMeterInformation::GetPeakValue).
    /// Captures real-time speaker output from Spotify, Anghami, Chrome, VLC, and Maqam Flow (0 external crates!).
    fn spawn_wasapi_peak_thread() {
        std::thread::spawn(|| unsafe {
            const CLSID_MM_DEVICE_ENUMERATOR: GUID = GUID {
                data1: 0xBCDE0395, data2: 0xE52F, data3: 0x467C,
                data4: [0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E],
            };
            const IID_IMM_DEVICE_ENUMERATOR: GUID = GUID {
                data1: 0xA95664D2, data2: 0x9614, data3: 0x4F35,
                data4: [0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6],
            };
            const IID_IAUDIO_METER_INFORMATION: GUID = GUID {
                data1: 0xC02216F6, data2: 0x8C67, data3: 0x4B5B,
                data4: [0x9D, 0x00, 0xD0, 0x08, 0xE7, 0x3E, 0x00, 0x64],
            };
            let _ = CoInitializeEx(ptr::null_mut(), 0);
            let mut enumerator: *mut c_void = ptr::null_mut();
            let hr = CoCreateInstance(
                &CLSID_MM_DEVICE_ENUMERATOR,
                ptr::null_mut(),
                0x17, // CLSCTX_ALL
                &IID_IMM_DEVICE_ENUMERATOR,
                &mut enumerator,
            );
            if hr < 0 || enumerator.is_null() {
                return;
            }
            // IMMDeviceEnumerator::GetDefaultAudioEndpoint is vtable index 4
            let enum_vtbl = *(enumerator as *const *const *const c_void);
            let get_default: unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32 =
                mem::transmute(*enum_vtbl.add(4));
            let mut device: *mut c_void = ptr::null_mut();
            if get_default(enumerator, 0 /* eRender */, 0 /* eConsole */, &mut device) < 0 || device.is_null() {
                return;
            }
            // IMMDevice::Activate is vtable index 3
            let dev_vtbl = *(device as *const *const *const c_void);
            let activate: unsafe extern "system" fn(*mut c_void, *const GUID, u32, *mut c_void, *mut *mut c_void) -> i32 =
                mem::transmute(*dev_vtbl.add(3));
            let mut meter: *mut c_void = ptr::null_mut();
            if activate(device, &IID_IAUDIO_METER_INFORMATION, 0x17, ptr::null_mut(), &mut meter) < 0 || meter.is_null() {
                return;
            }
            // IAudioMeterInformation::GetPeakValue is vtable index 3
            let meter_vtbl = *(meter as *const *const *const c_void);
            let get_peak: unsafe extern "system" fn(*mut c_void, *mut f32) -> i32 =
                mem::transmute(*meter_vtbl.add(3));
            loop {
                let mut peak: f32 = 0.0;
                if get_peak(meter, &mut peak) >= 0 {
                    LIVE_AUDIO_PEAK.store(peak.clamp(0.0, 1.0).to_bits(), std::sync::atomic::Ordering::Relaxed);
                }
                std::thread::sleep(Duration::from_millis(55));
            }
        });
    }

    unsafe fn send_media_key(vk: u8) {
        keybd_event(vk, 0, 0, 0);
        keybd_event(vk, 0, KEYEVENTF_KEYUP, 0);
    }

    /// Detects active external media players (Spotify Desktop, Anghami, YouTube, VLC) via zero-cost Win32 EnumWindows + Process Image Name.
    fn detect_external_media() -> Option<(String, String)> {
        unsafe fn process_exe_lower(hwnd: HWND) -> String {
            let mut pid: u32 = 0;
            let _ = GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return String::new();
            }
            const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return String::new();
            }
            let mut buf = [0u16; 260];
            let mut sz: u32 = 260;
            let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut sz);
            let _ = CloseHandle(h);
            if ok != 0 && sz > 0 {
                String::from_utf16_lossy(&buf[..sz as usize]).to_lowercase()
            } else {
                String::new()
            }
        }
        unsafe extern "system" fn enum_cb(hwnd: HWND, l_param: LPARAM) -> BOOL {
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), 256);
            if len <= 2 {
                return 1;
            }
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            let lower = title.to_lowercase();
            let exe = process_exe_lower(hwnd);
            // 1. Spotify Desktop (even when minimized to tray or title is purely "Artist - Song" without "Spotify"!)
            let found = if exe.ends_with("\\spotify.exe") && title.contains(" - ") {
                Some(("Spotify".to_string(), title.trim().to_string()))
            } else if (exe.ends_with("\\anghami.exe") || lower.contains("anghami")) && title.contains(" - ") {
                Some(("Anghami".to_string(), title.replace(" - Anghami", "").trim().to_string()))
            } else if IsWindowVisible(hwnd) != 0 && (lower.ends_with(" - youtube") || lower.contains("youtube music")) {
                Some(("YouTube".to_string(), title.replace(" - YouTube", "").replace(" - Google Chrome", "").replace(" - Microsoft\u{200b} Edge", "").trim().to_string()))
            } else if lower.contains(" - vlc media player") {
                Some(("VLC".to_string(), title.replace(" - VLC media player", "").trim().to_string()))
            } else {
                None
            };
            if let Some(res) = found {
                let out = &mut *(l_param as *mut Option<(String, String)>);
                *out = Some(res);
                return 0;
            }
            1
        }
        let mut result: Option<(String, String)> = None;
        unsafe {
            let _ = EnumWindows(enum_cb, &mut result as *mut _ as LPARAM);
        }
        result
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> *mut c_void;
        fn GlobalLock(h_mem: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(h_mem: *mut c_void) -> BOOL;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> HBRUSH;
        fn CreatePen(i_style: i32, c_width: i32, color: u32) -> HPEN;
        fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
        fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, w: i32, h: i32) -> BOOL;
        fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
        fn DeleteObject(ho: HGDIOBJ) -> BOOL;
        fn SetBkMode(hdc: HDC, mode: i32) -> i32;
        fn SetTextColor(hdc: HDC, color: u32) -> u32;
        fn MoveToEx(hdc: HDC, x: i32, y: i32, lppt: *mut POINT) -> BOOL;
        fn LineTo(hdc: HDC, x: i32, y: i32) -> BOOL;
        fn CreateCompatibleDC(hdc: HDC) -> HDC;
        fn CreateCompatibleBitmap(hdc: HDC, cx: i32, cy: i32) -> HGDIOBJ;
        fn CreateDIBSection(
            hdc: HDC,
            pbmi: *const BITMAPINFOHEADER,
            usage: u32,
            ppv_bits: *mut *mut c_void,
            h_section: *mut c_void,
            offset: u32,
        ) -> HGDIOBJ;
        fn BitBlt(
            hdc: HDC,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            hdc_src: HDC,
            x1: i32,
            y1: i32,
            rop: u32,
        ) -> BOOL;
        fn DeleteDC(hdc: HDC) -> BOOL;
        fn CreateFontW(
            c_height: i32,
            c_width: i32,
            c_escapement: i32,
            c_orientation: i32,
            c_weight: i32,
            b_italic: u32,
            b_underline: u32,
            b_strike_out: u32,
            i_char_set: u32,
            i_out_precision: u32,
            i_clip_precision: u32,
            i_quality: u32,
            i_pitch_and_family: u32,
            psz_face_name: *const u16,
        ) -> HFONT;
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum ActiveView {
        Pulse,
        Sound,
        Themes,
        Guide,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum WidgetBlock {
        CpuRam,
        SoundStrip,
        Disks,
        DevicesFocus,
        MarketPick,
    }

    impl WidgetBlock {
        fn as_key(self) -> &'static str {
            match self {
                WidgetBlock::CpuRam => "cpu_ram",
                WidgetBlock::SoundStrip => "sound_strip",
                WidgetBlock::Disks => "disks",
                WidgetBlock::DevicesFocus => "devices_focus",
                WidgetBlock::MarketPick => "market_pick",
            }
        }
        fn from_key(k: &str) -> Option<Self> {
            match k.trim() {
                "cpu_ram" => Some(WidgetBlock::CpuRam),
                "sound_strip" => Some(WidgetBlock::SoundStrip),
                "disks" => Some(WidgetBlock::Disks),
                "devices_focus" => Some(WidgetBlock::DevicesFocus),
                "market_pick" => Some(WidgetBlock::MarketPick),
                _ => None,
            }
        }
        fn label(self) -> &'static str {
            match self {
                WidgetBlock::CpuRam => "CPU & RAM Telemetry",
                WidgetBlock::SoundStrip => "Now Playing & Volume",
                WidgetBlock::Disks => "Storage Disks",
                WidgetBlock::DevicesFocus => "Devices & Focus Timer",
                WidgetBlock::MarketPick => "Marketplace Top Pick",
            }
        }
        fn all() -> [Self; 5] {
            [
                WidgetBlock::CpuRam,
                WidgetBlock::SoundStrip,
                WidgetBlock::Disks,
                WidgetBlock::DevicesFocus,
                WidgetBlock::MarketPick,
            ]
        }
    }

    #[derive(Clone)]
    struct MarketCardItem {
        title: String,
        subtitle: String,
        source: String,
        url: String,
    }

    fn default_market_items() -> Vec<MarketCardItem> {
        vec![
            MarketCardItem {
                title: "MOODFORM · Deep Focus Vol. 01".to_string(),
                subtitle: "★ 4.9 · Founding · Local 6h + YouTube".to_string(),
                source: "local".to_string(),
                url: "https://www.youtube.com/@MOODFORMsound".to_string(),
            },
            MarketCardItem {
                title: "Ambient Coding · Minimal Piano".to_string(),
                subtitle: "★ 4.8 · Spotify Focus Playlist".to_string(),
                source: "spotify".to_string(),
                url: "https://open.spotify.com/playlist/37i9dQZF1DX4sWSpwq3LiO".to_string(),
            },
            MarketCardItem {
                title: "Midnight Oud & Warm Rain".to_string(),
                subtitle: "★ 4.9 · Anghami MENA Zen".to_string(),
                source: "anghami".to_string(),
                url: "https://play.anghami.com/playlist/182361868".to_string(),
            },
        ]
    }

    fn layout_config_path() -> PathBuf {
        let base = env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| env::temp_dir());
        base.join("ZenPulse").join("layout.json")
    }

    fn load_layout_blocks() -> (Vec<WidgetBlock>, bool) {
        let p = layout_config_path();
        if let Ok(raw) = fs::read_to_string(&p) {
            let wide = raw.contains("\"wide\":true");
            let mut out = Vec::new();
            for token in ["cpu_ram", "sound_strip", "disks", "devices_focus", "market_pick"] {
                let _ = token;
            }
            if let Some(start) = raw.find("\"blocks\":[") {
                let rest = &raw[start + 10..];
                if let Some(end) = rest.find(']') {
                    for part in rest[..end].split(',') {
                        let k = part.trim().trim_matches('"');
                        if let Some(b) = WidgetBlock::from_key(k) {
                            if !out.contains(&b) {
                                out.push(b);
                            }
                        }
                    }
                }
            }
            if !out.is_empty() {
                return (out, wide);
            }
        }
        (
            vec![
                WidgetBlock::CpuRam,
                WidgetBlock::Disks,
                WidgetBlock::SoundStrip,
                WidgetBlock::DevicesFocus,
            ],
            false,
        )
    }

    fn save_layout_blocks(blocks: &[WidgetBlock], wide: bool) {
        let p = layout_config_path();
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let keys: Vec<String> = blocks.iter().map(|b| format!("\"{}\"", b.as_key())).collect();
        let json = format!("{{\"wide\":{},\"blocks\":[{}]}}\n", wide, keys.join(","));
        let _ = fs::write(&p, json);
    }

    fn spawn_market_fetch(store: std::sync::Arc<std::sync::Mutex<Vec<MarketCardItem>>>) {
        std::thread::spawn(move || {
            let out = std::process::Command::new("curl.exe")
                .args(["-fsSL", "--max-time", "6", "https://maqam-pulse-relay.safy-eg.workers.dev/api/market/items"])
                .output();
            if let Ok(o) = out {
                if o.status.success() {
                    let body = String::from_utf8_lossy(&o.stdout);
                    let mut parsed = Vec::new();
                    for chunk in body.split("{\"id\":\"").skip(1) {
                        let extract = |key: &str| -> String {
                            let pat = format!("\"{key}\":\"");
                            if let Some(i) = chunk.find(&pat) {
                                let r = &chunk[i + pat.len()..];
                                if let Some(j) = r.find('"') {
                                    return r[..j].replace("\\u00b7", "·");
                                }
                            }
                            String::new()
                        };
                        let kind = extract("kind");
                        if kind != "soundscape" {
                            continue;
                        }
                        let title = extract("title");
                        let source = extract("source");
                        let creator = extract("creator_handle");
                        let url = extract("url");
                        if !title.is_empty() && !url.is_empty() {
                            parsed.push(MarketCardItem {
                                title,
                                subtitle: format!("★ 4.9 · {} · {}", creator, source.to_uppercase()),
                                source,
                                url,
                            });
                        }
                        if parsed.len() >= 4 {
                            break;
                        }
                    }
                    if !parsed.is_empty() {
                        if let Ok(mut guard) = store.lock() {
                            *guard = parsed;
                        }
                    }
                }
            }
        });
    }

    struct OverlayState {
        persona: PersonaPack,
        theme: ThemePack,
        scheduler: MultiRateScheduler,
        smoother: SmoothedTelemetry,
        provider: WindowsTelemetryProvider,
        watcher: Option<DeviceEventWatcher>,
        graph: DeviceGraph,
        pomodoro: PomodoroTimer,
        soundscape: SoundscapePreset,
        audio_enabled: bool,
        player: SoundscapePlayer,
        expanded: bool,
        pinned_expanded: bool,
        wide_deck: bool,
        active_view: ActiveView,
        edit_mode: bool,
        dragging_block: Option<usize>,
        blocks: Vec<WidgetBlock>,
        market_items: std::sync::Arc<std::sync::Mutex<Vec<MarketCardItem>>>,
        active_track_idx: usize,
        sound_list_mode: u8, // 0 = Playlist (active tracks), 1 = Online Market (D1)
        external_media: Option<(String, String)>, // (AppName: Spotify/Anghami/YouTube/VLC, TrackTitle)
        spectrum_bars: [f32; 16],
        spectrum_peaks: [f32; 16],
        spectrum_phase: f32,
        menu_open: bool,
        show_onboarding: bool,
        tracking_mouse: bool,
        pos_x: i32,
        pos_y: i32,
        calm_streak_ticks: u32,
        current_alpha: u8,
        redraw_count: u64,
        cpu_pct: f32,
        ram_pct: f32,
        cpu_history: [f32; 16],
        last_drawn_cpu: f32,
        last_drawn_ram: f32,
        ram_used_gb: f32,
        ram_total_gb: f32,
        battery_pct: Option<f32>,
        on_ac: bool,
        drives: Vec<(String, f32, f32, bool)>,
        top_ram_label: String,
        net_ok: bool,
        net_label: String,
        tick_counter: u64,
        health_state: HealthState,
        status_text: String,
    }

    thread_local! {
        static STATE: RefCell<Option<OverlayState>> = const { RefCell::new(None) };
    }

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn first_run_marker_path() -> PathBuf {
        let base = env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| env::temp_dir());
        base.join("zen-pulse").join(".onboarded")
    }

    fn mark_onboarded() {
        let p = first_run_marker_path();
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(p, "1");
    }

    fn log_line(msg: &str) {
        let p = first_run_marker_path()
            .parent()
            .map(|d| d.join("zen-pulse.log"))
            .unwrap_or_else(|| env::temp_dir().join("zen-pulse.log"));
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) {
            use std::io::Write;
            let _ = writeln!(f, "{msg}");
        }
    }

    /// Privacy-first local-only zero-PII UI interaction counter (same file read by `telemetry_summary`).
    fn record_ui_interaction(event: &str) {
        let p = first_run_marker_path()
            .parent()
            .map(|d| d.join("interactions.jsonl"))
            .unwrap_or_else(|| env::temp_dir().join("interactions.jsonl"));
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) {
            use std::io::Write;
            let safe: String = event
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | ':'))
                .collect();
            let _ = writeln!(f, r#"{{"ts":{ts},"event":"{safe}"}}"#);
        }
    }

    /// Always resolves a guaranteed space-free local `studio.html` (embedded fallback works
    /// even if `zen-pulse.exe` is copied alone to Desktop/USB!).
    pub(crate) fn ensure_studio_html() -> PathBuf {
        let dir = first_run_marker_path()
            .parent()
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let _ = fs::create_dir_all(&dir);
        let out = dir.join("studio.html");
        let _ = fs::write(&out, EMBED_STUDIO_HTML);
        out
    }

    /// Native Win32 Unicode Clipboard copy (zero external crates, zero black cmd window).
    fn copy_text_to_clipboard(hwnd: HWND, text: &str) -> bool {
        let wide = to_wide(text);
        let bytes = wide.len() * std::mem::size_of::<u16>();
        unsafe {
            if OpenClipboard(hwnd) == 0 {
                return false;
            }
            let _ = EmptyClipboard();
            let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if hmem.is_null() {
                let _ = CloseClipboard();
                return false;
            }
            let dst = GlobalLock(hmem);
            if !dst.is_null() {
                ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, dst as *mut u8, bytes);
                let _ = GlobalUnlock(hmem);
                let _ = SetClipboardData(CF_UNICODETEXT, hmem);
            }
            let _ = CloseClipboard();
            true
        }
    }

    /// Native Win32 ShellExecuteW — ZERO black cmd window, opens directly in default browser!
    fn open_studio_native(hwnd: HWND, section: &str) {
        let path = ensure_studio_html();
        let target_str = path.to_string_lossy().to_string();
        let op = to_wide("open");
        let target = to_wide(&target_str);
        let rc = unsafe {
            ShellExecuteW(
                hwnd,
                op.as_ptr(),
                target.as_ptr(),
                ptr::null(),
                ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        log_line(&format!(
            "open_studio_native(section='{section}', path='{target_str}') -> rc={rc}"
        ));
        record_ui_interaction(&format!("ui_studio:{section}"));
    }

    fn local_pair_code_and_label() -> (String, String) {
        let label = std::env::var("COMPUTERNAME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "My-PC".to_string());
        let dir = std::env::var("LOCALAPPDATA")
            .map(|p| std::path::PathBuf::from(p).join("ZenPulse"))
            .unwrap_or_else(|_| std::env::temp_dir());
        let path = dir.join("pair_code.txt");
        if let Ok(raw) = std::fs::read_to_string(&path) {
            let trimmed = raw.trim().to_string();
            if !trimmed.is_empty() {
                return (trimmed, label);
            }
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1);
        let code = format!("mq_{:x}", nanos & 0xFFFF_FFFF_FFFF_FFFF);
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(&path, &code);
        (code, label)
    }

    fn cloud_sign_in_url() -> String {
        let (code, label) = local_pair_code_and_label();
        let safe_label: String = label
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
            .collect();
        format!(
            "https://maqam-pulse-relay.safy-eg.workers.dev/app?pair={code}&label={safe_label}"
        )
    }

    fn cleanup_old_shadow_binary() {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let old = dir.join("zen-pulse.old.exe");
                if old.exists() {
                    let _ = std::fs::remove_file(&old);
                }
            }
        }
    }

    fn run_1click_updater(hwnd: HWND) {
        record_ui_interaction("ui_check_update");
        STATE.with(|cell| {
            if let Some(s) = cell.borrow_mut().as_mut() {
                s.status_text = "جاري فحص التحديثات (v1.7.0)...".to_string();
            }
        });
        unsafe {
            let _ = InvalidateRect(hwnd, ptr::null(), 0);
        }
        let script = r#"
$ErrorActionPreference='Stop'
Add-Type -AssemblyName PresentationFramework
try {
  $cur='v1.7.0'
  $rel=Invoke-RestMethod -Uri 'https://api.github.com/repos/csa7mdm/maqam-pulse/releases/latest' -Headers @{'User-Agent'='MaqamPulse-Updater/1.7'} -TimeoutSec 15
  $curVer = [version]($cur.TrimStart('v'))
  $relVer = [version]($rel.tag_name.TrimStart('v'))
  if ($relVer -le $curVer) {
    [System.Windows.MessageBox]::Show("You are already on the latest Maqam Pulse ($cur)!", "Maqam Pulse Updater", 'OK', 'Information') | Out-Null
    exit 0
  }
  $ans = [System.Windows.MessageBox]::Show("New version $($rel.tag_name) is available (current: $cur). Install with Zero-Downtime Shadow-Swap now?", "Maqam Pulse Updater", 'YesNo', 'Question')
  if ($ans -ne 'Yes') { exit 0 }
  $zipAsset = $rel.assets | Where-Object { $_.name -like '*portable*.zip' } | Select-Object -First 1
  if (-not $zipAsset) { Start-Process $rel.html_url; exit 0 }
  $tmp = Join-Path $env:TEMP ("maqam_update_" + $rel.tag_name)
  New-Item -ItemType Directory -Path $tmp -Force | Out-Null
  $zipPath = Join-Path $tmp $zipAsset.name
  curl.exe -fsSL --max-time 60 $zipAsset.browser_download_url -o $zipPath
  $sumAsset = $rel.assets | Where-Object { $_.name -like '*SHA256*' } | Select-Object -First 1
  if ($sumAsset) {
    $sumTxt = (Invoke-WebRequest -Uri $sumAsset.browser_download_url -UseBasicParsing -TimeoutSec 15).Content
    $actual = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLower()
    if ($sumTxt.ToLower() -notmatch $actual) { throw "SHA256 mismatch! Update aborted for safety." }
  }
  Expand-Archive -Path $zipPath -DestinationPath $tmp -Force
  $newExe = Get-ChildItem -Path $tmp -Filter 'zen-pulse.exe' -Recurse | Select-Object -First 1
  if (-not $newExe) { throw "zen-pulse.exe not found in archive" }

  # Windows Atomic Shadow-Swap (Chrome / VS Code / Discord Pattern — Zero-Downtime!)
  $dst = Join-Path $env:LOCALAPPDATA 'ZenPulse\zen-pulse.exe'
  $old = Join-Path $env:LOCALAPPDATA 'ZenPulse\zen-pulse.old.exe'
  $oldPids = @(Get-Process -Name 'zen-pulse' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Id)
  if (Test-Path $old) { Remove-Item $old -Force -ErrorAction SilentlyContinue }
  if (Test-Path $dst) { Move-Item -Path $dst -Destination $old -Force }
  try {
    Copy-Item -Path $newExe.FullName -Destination $dst -Force
    # Launch NEW instance with --pinned BEFORE stopping old PIDs!
    Start-Process -FilePath $dst -ArgumentList '--pinned'
    $started = $false
    for ($i = 0; $i -lt 15; $i++) {
      Start-Sleep -Milliseconds 250
      $nowPids = @(Get-Process -Name 'zen-pulse' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Id)
      if ($nowPids | Where-Object { $oldPids -notcontains $_ }) { $started = $true; break }
    }
    if (-not $started) { throw "New instance did not come up; keeping old version alive." }
    foreach ($opid in $oldPids) { Stop-Process -Id $opid -Force -ErrorAction SilentlyContinue }
  } catch {
    # Rollback atomically if anything failed — user's old app stays running!
    if ((Test-Path $old) -and -not (Test-Path $dst)) { Move-Item -Path $old -Destination $dst -Force -ErrorAction SilentlyContinue }
    throw
  }
} catch {
  [System.Windows.MessageBox]::Show("Could not complete update right now:`n$($_.Exception.Message)`n`nCurrent version: v1.7.0 (still running safely)", "Maqam Pulse Updater", 'OK', 'Warning') | Out-Null
}
"#;
        let encoded_path = std::env::temp_dir().join("maqam_pulse_updater.ps1");
        if std::fs::write(&encoded_path, script).is_ok() {
            let op = to_wide("open");
            let exe = to_wide("powershell.exe");
            let args = to_wide(&format!(
                "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File \"{}\"",
                encoded_path.display()
            ));
            let _ = unsafe {
                ShellExecuteW(hwnd, op.as_ptr(), exe.as_ptr(), args.as_ptr(), ptr::null(), 0)
            };
        } else {
            open_url_native(hwnd, "https://github.com/csa7mdm/maqam-pulse/releases/latest");
        }
    }

    /// Opens /market as a sleek, zero-tab, zero-address-bar 440x680 Companion Drawer
    /// docked right beside the widget (uses Win11 built-in Edge App Mode — 0 KB bloat, 0 MB idle RAM).
    #[allow(dead_code)]
    fn open_zen_drawer_native(hwnd: HWND, url: &str) {
        let mut rect = RECT { left: 100, top: 100, right: 320, bottom: 180 };
        unsafe {
            let _ = GetWindowRect(hwnd, &mut rect);
        }
        let drawer_w = 450;
        let drawer_h = 700;
        let pos_x = if rect.left > drawer_w + 16 { rect.left - drawer_w - 12 } else { rect.right + 12 };
        let pos_y = (rect.top - 40).max(24);
        let profile_dir = std::env::var("LOCALAPPDATA")
            .map(|p| std::path::PathBuf::from(p).join("ZenPulse").join("drawer_profile"))
            .unwrap_or_else(|_| std::env::temp_dir().join("ZenPulseDrawer"));
        let _ = std::fs::create_dir_all(&profile_dir);

        let edge_candidates = [
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        ];
        let mut launched = false;
        for cand in edge_candidates {
            if std::path::Path::new(cand).exists() {
                let op = to_wide("open");
                let exe = to_wide(cand);
                let args = to_wide(&format!(
                    "--app=\"{url}\" --window-size={drawer_w},{drawer_h} --window-position={pos_x},{pos_y} --user-data-dir=\"{}\"",
                    profile_dir.display()
                ));
                let rc = unsafe {
                    ShellExecuteW(hwnd, op.as_ptr(), exe.as_ptr(), args.as_ptr(), ptr::null(), SW_SHOWNORMAL)
                };
                if rc > 32 {
                    launched = true;
                    break;
                }
            }
        }
        if !launched {
            open_url_native(hwnd, url);
        }
        record_ui_interaction("ui_zen_drawer");
    }

    fn list_cached_flow_wavs() -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        let Ok(local) = std::env::var("LOCALAPPDATA") else {
            return out;
        };
        let dir = std::path::PathBuf::from(local).join("ZenPulse").join("audio_cache");
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.eq_ignore_ascii_case("wav"))
                    .unwrap_or(false)
                {
                    out.push(p);
                }
            }
        }
        out.sort();
        out
    }

    fn open_audio_cache_dir(hwnd: HWND) {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let dir = std::path::PathBuf::from(local).join("ZenPulse").join("audio_cache");
            let _ = std::fs::create_dir_all(&dir);
            open_url_native(hwnd, &dir.to_string_lossy());
        }
    }

    fn open_url_native(hwnd: HWND, url: &str) {
        let op = to_wide("open");
        let target = to_wide(url);
        let rc = unsafe {
            ShellExecuteW(
                hwnd,
                op.as_ptr(),
                target.as_ptr(),
                ptr::null(),
                ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        log_line(&format!("open_url_native(url='{url}') -> rc={rc}"));
        record_ui_interaction("ui_cloud_app");
    }

    unsafe fn load_app_icon() -> HICON {
        let hinst = GetModuleHandleW(ptr::null());
        let custom = LoadIconW(hinst, std::ptr::without_provenance::<u16>(1));
        if !custom.is_null() {
            custom
        } else {
            LoadIconW(ptr::null_mut(), IDI_APPLICATION as *const u16)
        }
    }

    unsafe fn add_tray_icon(hwnd: HWND) {
        let mut nid: NOTIFYICONDATAW = mem::zeroed();
        nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.u_callback_message = WM_TRAYICON;
        nid.h_icon = load_app_icon();
        let tip = "Zen Pulse by Maqam — Click to Show/Pin, Right-Click for Menu";
        for (i, ch) in tip.encode_utf16().take(127).enumerate() {
            nid.sz_tip[i] = ch;
        }
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }

    unsafe fn remove_tray_icon(hwnd: HWND) {
        let mut nid: NOTIFYICONDATAW = mem::zeroed();
        nid.cb_size = mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    impl OverlayState {
        fn new(
            persona: PersonaPack,
            theme: ThemePack,
            soundscape: SoundscapePreset,
            start_focus: bool,
            audio_enabled: bool,
            start_pinned: bool,
        ) -> Self {
            let provider = WindowsTelemetryProvider;
            let mut graph = DeviceGraph::new();
            for node in provider.enumerate_connected_devices() {
                graph.apply_event(DeviceEvent::Connected(DeviceInfo {
                    id: node.id,
                    name: node.name,
                    kind: node.kind.to_string(),
                }));
            }
            let watcher = DeviceEventWatcher::start().ok();
            let alpha = theme.opacity;
            let mut pomodoro = PomodoroTimer::new(25, 5);
            let mut player = SoundscapePlayer::new();
            if start_focus {
                pomodoro.start_focus(Instant::now());
                if audio_enabled {
                    player.start(soundscape.clone(), 0.14);
                }
            }
            let (saved_blocks, saved_wide) = load_layout_blocks();
            let market_items = std::sync::Arc::new(std::sync::Mutex::new(default_market_items()));
            spawn_market_fetch(std::sync::Arc::clone(&market_items));
            let first_run = !first_run_marker_path().exists();
            let open_pinned = start_pinned || first_run;
            let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
            let init_w = if open_pinned {
                if saved_wide { WIDE_W } else { EXPANDED_W }
            } else {
                CALM_W
            };
            let pos_x = (screen_w - init_w - MARGIN_RIGHT).max(16);

            let mut s = Self {
                persona,
                theme,
                scheduler: MultiRateScheduler::new(),
                smoother: SmoothedTelemetry::new(),
                provider,
                watcher,
                graph,
                pomodoro,
                soundscape,
                audio_enabled,
                player,
                expanded: open_pinned,
                pinned_expanded: open_pinned,
                wide_deck: saved_wide,
                active_view: if open_pinned { ActiveView::Guide } else { ActiveView::Pulse },
                edit_mode: false,
                dragging_block: None,
                blocks: saved_blocks,
                market_items,
                active_track_idx: 0,
                sound_list_mode: 0,
                external_media: None,
                spectrum_bars: [0.0; 16],
                spectrum_peaks: [0.0; 16],
                spectrum_phase: 0.0,
                menu_open: false,
                show_onboarding: open_pinned,
                tracking_mouse: false,
                pos_x,
                pos_y: MARGIN_TOP,
                calm_streak_ticks: 0,
                current_alpha: alpha,
                redraw_count: 0,
                cpu_pct: 0.0,
                ram_pct: 0.0,
                cpu_history: [12.0; 16],
                last_drawn_cpu: -10.0,
                last_drawn_ram: -10.0,
                ram_used_gb: 0.0,
                ram_total_gb: 0.0,
                battery_pct: None,
                on_ac: true,
                drives: Vec::new(),
                top_ram_label: String::new(),
                net_ok: true,
                net_label: "NET ...".to_string(),
                tick_counter: 0,
                health_state: HealthState::Calm,
                status_text: String::new(),
            };
            s.refresh_tick(Instant::now());
            s
        }

        fn toggle_pomodoro(&mut self) {
            record_ui_interaction("ui_focus");
            let now = Instant::now();
            self.pomodoro.toggle(now);
            if self.pomodoro.phase == PomodoroPhase::Focus {
                // Auto-start gentle soundscape on Focus start so user hears immediate calm feedback
                self.audio_enabled = true;
                self.player.start(self.soundscape.clone(), 0.14);
            } else {
                self.audio_enabled = false;
                self.player.stop();
            }
        }

        fn start_flow_sequencer(&mut self) {
            self.play_playlist_track(self.active_track_idx);
        }

        fn play_playlist_track(&mut self, idx: usize) {
            let mut wavs = list_cached_flow_wavs();
            let vol = self.player.volume().clamp(0.10, 1.0);
            if !wavs.is_empty() {
                let target = idx % wavs.len();
                self.active_track_idx = target;
                wavs.rotate_left(target);
                self.soundscape = SoundscapePreset::FlowSequencer(wavs);
                self.audio_enabled = true;
                self.player.start(self.soundscape.clone(), vol);
            } else {
                self.soundscape = SoundscapePreset::BrownNoise;
                self.audio_enabled = true;
                self.player.start(self.soundscape.clone(), vol.min(0.25));
            }
        }

        fn set_source(&mut self, preset: SoundscapePreset) {
            record_ui_interaction("ui_sound_source");
            let vol = self.player.volume().clamp(0.10, 1.0);
            let applied_vol = match preset {
                SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_) => vol,
                _ => (vol * 0.35).clamp(0.05, 0.35),
            };
            self.soundscape = preset;
            self.audio_enabled = true;
            self.player.start(self.soundscape.clone(), applied_vol);
        }

        fn adjust_volume(&mut self, delta: f32) {
            let cur = self.player.volume();
            let next = (cur + delta).clamp(0.05, 1.0);
            self.player.set_volume(next);
        }

        fn toggle_audio(&mut self) {
            record_ui_interaction("ui_sound");
            if !self.audio_enabled {
                self.start_flow_sequencer();
            } else if matches!(
                self.soundscape,
                SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_)
            ) {
                self.set_source(SoundscapePreset::BrownNoise);
            } else {
                self.audio_enabled = false;
                self.player.stop();
            }
        }

        fn toggle_bio_music(&mut self) {
            record_ui_interaction("ui_bio_music");
            if self.audio_enabled
                && matches!(
                    self.soundscape,
                    SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_)
                )
            {
                self.audio_enabled = false;
                self.player.stop();
            } else {
                self.start_flow_sequencer();
            }
        }

        fn normalized_load(&self) -> f32 {
            (0.55 * (self.cpu_pct / 100.0) + 0.45 * (self.ram_pct / 100.0)).clamp(0.0, 1.0)
        }

        fn set_theme(&mut self, id: &str) {
            record_ui_interaction(&format!("ui_theme:{id}"));
            self.theme = ThemePack::load_by_id(id, Some(std::path::Path::new("packs")));
        }

        fn set_persona(&mut self, id: &str) {
            record_ui_interaction(&format!("ui_lang:{id}"));
            self.persona = PersonaPack::load_by_id(id, Some(std::path::Path::new("packs")));
        }

        fn refresh_tick(&mut self, now: Instant) -> bool {
            self.tick_counter += 1;
            let mut device_changed = false;
            if let Some(w) = &self.watcher {
                while let Some(ev) = w.recv() {
                    if self.graph.apply_event(ev.clone()) {
                        device_changed = true;
                    }
                    self.scheduler.push_device_event(ev);
                }
            }

            let pomo_changed = self.pomodoro.tick(now);
            if pomo_changed && self.pomodoro.phase != PomodoroPhase::Focus {
                self.player.stop();
            }

            let outcome = self.scheduler.tick(now, &self.provider);
            let mut cpu_temp_c = None;

            if outcome.fast_sampled || self.ram_total_gb <= 0.1 {
                let raw_fast = self.provider.sample_fast();
                let smoothed = self.smoother.smooth_fast(&raw_fast);
                self.cpu_pct = smoothed.cpu_percent.clamp(0.0, 100.0);
                self.cpu_history.rotate_left(1);
                self.cpu_history[15] = self.cpu_pct;
                self.ram_used_gb = smoothed.ram_used_mb / 1024.0;
                self.ram_total_gb = (smoothed.ram_total_mb / 1024.0).max(0.1);
                self.ram_pct = ((smoothed.ram_used_mb / smoothed.ram_total_mb.max(1.0)) * 100.0)
                    .clamp(0.0, 100.0);
                if self.audio_enabled {
                    self.player.set_system_load(self.normalized_load());
                }
            }

            if outcome.thermal_sampled || self.battery_pct.is_none() {
                let raw_th = self.provider.sample_thermal();
                let smoothed = self.smoother.smooth_thermal(&raw_th);
                self.battery_pct = smoothed.battery_percent;
                self.on_ac = smoothed.on_ac_power;
                cpu_temp_c = smoothed.cpu_temp_c;
            }

            if outcome.storage_sampled || self.drives.is_empty() {
                let st = self.provider.sample_storage();
                self.drives = st
                    .drives
                    .into_iter()
                    .take(3)
                    .map(|d| {
                        let pct = if d.total_gb > 0.0 {
                            (d.used_gb / d.total_gb) * 100.0
                        } else {
                            0.0
                        };
                        (d.name, d.used_gb, d.total_gb, pct >= 90.0)
                    })
                    .collect();
            }

            if self.expanded || self.top_ram_label.is_empty() {
                if let Some(top) = top_processes(1).into_iter().next() {
                    self.top_ram_label = format!("Top: {} ({:.0} MB)", top.name, top.rss_mb);
                }
            }

            let mut net_changed = false;
            if self.tick_counter == 1 || self.tick_counter.is_multiple_of(10) {
                let np = net_pulse();
                let new_label = match (np.internet_ok, np.latency_ms) {
                    (true, Some(ms)) => format!("NET OK ({ms}ms)"),
                    (true, None) => "NET OK".to_string(),
                    (false, _) => "NET OFFLINE".to_string(),
                };
                if self.net_ok != np.internet_ok || self.net_label != new_label {
                    self.net_ok = np.internet_ok;
                    self.net_label = new_label;
                    net_changed = true;
                }
            }

            let low_storage = self.drives.iter().any(|d| d.3);
            let (st, base_txt) = self
                .persona
                .resolve(self.cpu_pct, self.ram_pct, cpu_temp_c, low_storage);

            let display_txt = match self.pomodoro.phase {
                PomodoroPhase::Focus => {
                    if self.persona.rtl {
                        format!("في الزون  {}", self.pomodoro.remaining_mm_ss())
                    } else {
                        format!("focus  {}", self.pomodoro.remaining_mm_ss())
                    }
                }
                PomodoroPhase::ShortBreak => {
                    if self.persona.rtl {
                        format!("خدلك نفس  {}", self.pomodoro.remaining_mm_ss())
                    } else {
                        format!("breathe  {}", self.pomodoro.remaining_mm_ss())
                    }
                }
                _ => base_txt.to_string(),
            };

            let text_changed = self.health_state != st || self.status_text != display_txt;
            self.health_state = st;
            self.status_text = display_txt;

            if matches!(st, HealthState::Calm | HealthState::Steady) && !self.expanded {
                self.calm_streak_ticks = self.calm_streak_ticks.saturating_add(1);
            } else {
                self.calm_streak_ticks = 0;
            }

            let metric_visual_delta = (self.cpu_pct - self.last_drawn_cpu).abs()
                >= VISUAL_DEADBAND_PCT
                || (self.ram_pct - self.last_drawn_ram).abs() >= VISUAL_DEADBAND_PCT;

            let active_pomo = matches!(
                self.pomodoro.phase,
                PomodoroPhase::Focus | PomodoroPhase::ShortBreak
            );
            metric_visual_delta || device_changed || text_changed || net_changed || active_pomo
        }
    }

    unsafe fn sync_quiet_fade(hwnd: HWND, s: &mut OverlayState) {
        let target_alpha = if s.expanded || s.calm_streak_ticks < 40 {
            s.theme.opacity
        } else {
            s.theme.opacity.min(188)
        };
        if s.current_alpha != target_alpha {
            s.current_alpha = target_alpha;
            let _ = SetLayeredWindowAttributes(hwnd, 0, target_alpha, LWA_ALPHA);
        }
    }

    unsafe fn capture_current_pos(hwnd: HWND, s: &mut OverlayState) {
        let mut rc: RECT = mem::zeroed();
        if GetWindowRect(hwnd, &mut rc) != 0 {
            s.pos_x = rc.left;
            s.pos_y = rc.top;
        }
    }

    unsafe fn apply_dwm_luxury_surface(hwnd: HWND, theme: &ThemePack) {
        let dark_mode: i32 = if theme.background.relative_luminance() < 0.4 { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_mode as *const i32 as *const c_void,
            mem::size_of::<i32>() as u32,
        );
        // Hardware-antialiased rounded corners + native Win11 drop shadow (replaces jagged GDI Rgn!)
        let corner: u32 = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const u32 as *const c_void,
            mem::size_of::<u32>() as u32,
        );
        // Native Win11 Acrylic Frosted Glass backdrop (0% CPU, GPU-composited by DWM)
        let backdrop: u32 = DWMSBT_TRANSIENTWINDOW;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const u32 as *const c_void,
            mem::size_of::<u32>() as u32,
        );
        // Crisp 1px Milanese hairline border matching the active theme
        let border_col: u32 = theme.border.to_colorref();
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border_col as *const u32 as *const c_void,
            mem::size_of::<u32>() as u32,
        );
    }

    fn current_window_dims(s: &OverlayState) -> (i32, i32) {
        if !s.expanded {
            (CALM_W, CALM_H)
        } else if s.wide_deck {
            (WIDE_W, EXPANDED_H)
        } else {
            (EXPANDED_W, EXPANDED_H)
        }
    }

    unsafe fn apply_window_geometry(hwnd: HWND, s: &mut OverlayState) {
        let (w, h) = current_window_dims(s);
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let mut cur = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(hwnd, &mut cur) != 0 {
            let old_w = cur.right - cur.left;
            if old_w > 0 && old_w != w {
                // Edge-anchored morph: stay glued to the nearest screen edge (right half -> pin right edge; left half -> pin left edge)
                let center_x = (cur.left + cur.right) / 2;
                if center_x >= screen_w / 2 {
                    s.pos_x = cur.right - w;
                } else {
                    s.pos_x = cur.left;
                }
            }
        }
        let x = s.pos_x.min(screen_w - w - 8).max(8);
        let y = s.pos_y.max(8);
        s.pos_x = x;
        s.pos_y = y;
        let _ = SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        apply_dwm_luxury_surface(hwnd, &s.theme);
    }

    unsafe fn draw_hairline_bar(
        hdc: HDC,
        rc: RECT,
        pct: f32,
        track_color: u32,
        fill_color: u32,
    ) {
        let track_brush = CreateSolidBrush(track_color);
        let _ = FillRect(hdc, &rc, track_brush);
        let _ = DeleteObject(track_brush);

        let w = rc.right - rc.left;
        let fill_w = ((w as f32) * (pct.clamp(0.0, 100.0) / 100.0)).round() as i32;
        if fill_w > 0 {
            let fill_rc = RECT {
                left: rc.left,
                top: rc.top,
                right: rc.left + fill_w.min(w),
                bottom: rc.bottom,
            };
            let fill_brush = CreateSolidBrush(fill_color);
            let _ = FillRect(hdc, &fill_rc, fill_brush);
            let _ = DeleteObject(fill_brush);
        }
    }

    unsafe fn draw_pill_btn(
        hdc: HDC,
        rc: RECT,
        label: &str,
        fill_color: u32,
        border_color: u32,
        text_color: u32,
    ) {
        let b = CreateSolidBrush(fill_color);
        let p = CreatePen(PS_SOLID, 1, border_color);
        let ob = SelectObject(hdc, b);
        let op = SelectObject(hdc, p);
        let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, 14, 14);
        SelectObject(hdc, ob);
        SelectObject(hdc, op);
        let _ = DeleteObject(b);
        let _ = DeleteObject(p);

        let _ = SetTextColor(hdc, text_color);
        let mut trc = rc;
        let lw = to_wide(label);
        let _ = DrawTextW(
            hdc,
            lw.as_ptr(),
            -1,
            &mut trc,
            DT_SINGLELINE | DT_VCENTER | DT_CENTER,
        );
    }

    unsafe fn paint(hwnd: HWND, s: &mut OverlayState) {
        s.redraw_count += 1;
        s.last_drawn_cpu = s.cpu_pct;
        s.last_drawn_ram = s.ram_pct;
        let mut ps: PAINTSTRUCT = mem::zeroed();
        let screen_hdc = BeginPaint(hwnd, &mut ps);
        if screen_hdc.is_null() {
            return;
        }

        let (w, h) = current_window_dims(s);

        // Flicker-free double-buffered offscreen DC
        let mem_dc = CreateCompatibleDC(screen_hdc);
        let mem_bmp = CreateCompatibleBitmap(screen_hdc, w, h);
        let old_bmp = if !mem_dc.is_null() && !mem_bmp.is_null() {
            SelectObject(mem_dc, mem_bmp)
        } else {
            ptr::null_mut()
        };
        let hdc = if !mem_dc.is_null() && !mem_bmp.is_null() {
            mem_dc
        } else {
            screen_hdc
        };

        let bg = s.theme.background.to_colorref();
        let border = s.theme.border.to_colorref();
        let surface = s.theme.surface.to_colorref();
        let fg = s.theme.text_primary.to_colorref();
        let muted = s.theme.text_muted.to_colorref();
        let accent = s.theme.accent_for(s.health_state).to_colorref();
        let warn_c = s.theme.accent_warn.to_colorref();

        let full_rc = RECT { left: 0, top: 0, right: w, bottom: h };
        let bg_brush = CreateSolidBrush(bg);
        let _ = FillRect(hdc, &full_rc, bg_brush);
        let _ = DeleteObject(bg_brush);

        // Pulse status dot
        let dot_color = if !s.net_ok { warn_c } else { accent };
        let dot_brush = CreateSolidBrush(dot_color);
        let dot_pen = CreatePen(PS_SOLID, 1, dot_color);
        let ob = SelectObject(hdc, dot_brush);
        let op = SelectObject(hdc, dot_pen);
        let _ = Ellipse(hdc, 15, 17, 25, 27);
        SelectObject(hdc, ob);
        SelectObject(hdc, op);
        let _ = DeleteObject(dot_brush);
        let _ = DeleteObject(dot_pen);

        // Live real-time 16-point Nile Pulse Sparkline right next to the status dot
        let wave_pen = CreatePen(PS_SOLID, 2, dot_color);
        let owp = SelectObject(hdc, wave_pen);
        let x0 = 32;
        let step = 4; // 15 * 4 = 60px wide (x = 32..92)
        for (i, &val) in s.cpu_history.iter().enumerate() {
            let px = x0 + (i as i32) * step;
            let norm = (val.clamp(0.0, 100.0) / 100.0) * 18.0;
            let py = 30 - norm.round() as i32; // y in [12..30]
            if i == 0 {
                let _ = MoveToEx(hdc, px, py, ptr::null_mut());
            } else {
                let _ = LineTo(hdc, px, py);
            }
        }
        SelectObject(hdc, owp);
        let _ = DeleteObject(wave_pen);

        if s.pomodoro.phase != PomodoroPhase::Idle {
            draw_hairline_bar(
                hdc,
                RECT { left: 18, top: CALM_H - 4, right: w - 18, bottom: CALM_H - 2 },
                s.pomodoro.progress_pct(),
                surface,
                accent,
            );
        }

        let _ = SetBkMode(hdc, TRANSPARENT);
        let font_name = to_wide("Segoe UI");
        let font_main = CreateFontW(
            -13,
            0,
            0,
            0,
            FW_SEMIBOLD,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            font_name.as_ptr(),
        );
        let font_sub = CreateFontW(
            -11,
            0,
            0,
            0,
            FW_NORMAL,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            font_name.as_ptr(),
        );

        let old_font = SelectObject(hdc, font_main);
        let _ = SetTextColor(hdc, fg);
        let headline = if s.status_text.is_empty() {
            format!("CPU {:>2.0}%  RAM {:>2.0}%", s.cpu_pct, s.ram_pct)
        } else {
            s.status_text.clone()
        };
        let mut head_rc = RECT {
            left: 98,
            top: 9,
            right: if s.expanded {
                if s.edit_mode { w - 162 } else { w - 92 }
            } else {
                w - 16
            },
            bottom: 35,
        };
        let head_w = to_wide(&headline);
        let align = if s.persona.rtl && !s.status_text.is_empty() {
            DT_SINGLELINE | DT_VCENTER | DT_RIGHT | DT_RTLREADING
        } else {
            DT_SINGLELINE | DT_VCENTER | DT_LEFT
        };
        let _ = DrawTextW(hdc, head_w.as_ptr(), -1, &mut head_rc, align);

        // Top-Right Controls when expanded: [Edit] [>>/<<] [×] (or [+ Block][Done][×] in Edit Mode)
        if s.expanded {
            SelectObject(hdc, font_sub);
            if s.edit_mode {
                draw_pill_btn(
                    hdc,
                    RECT { left: w - 156, top: 10, right: w - 92, bottom: 32 },
                    "+ Block",
                    surface,
                    accent,
                    accent,
                );
                draw_pill_btn(
                    hdc,
                    RECT { left: w - 88, top: 10, right: w - 34, bottom: 32 },
                    "Done",
                    accent,
                    accent,
                    bg,
                );
            } else {
                let zen_teal_hdr: u32 = 0x00D4_EA5E; // Calm Sage-Teal (never alarm-red!)
                draw_pill_btn(
                    hdc,
                    RECT { left: w - 88, top: 10, right: w - 58, bottom: 32 },
                    "Edit",
                    surface,
                    border,
                    muted,
                );
                // Crisp macOS/Linear-style Vector Sidebar/Deck Toggle Icon (zero ugly "<<" / ">>" text!)
                let bx1 = w - 54;
                let by1 = 10;
                let bx2 = w - 30;
                let by2 = 32;
                let btn_border = if s.wide_deck { zen_teal_hdr } else { border };
                let btn_icon = if s.wide_deck { zen_teal_hdr } else { fg };
                let b_bg = CreateSolidBrush(surface);
                let p_bg = CreatePen(PS_SOLID, 1, btn_border);
                let ob = SelectObject(hdc, b_bg);
                let op = SelectObject(hdc, p_bg);
                let _ = RoundRect(hdc, bx1, by1, bx2, by2, 10, 10);
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                let _ = DeleteObject(b_bg);
                let _ = DeleteObject(p_bg);

                // Inner sleek dock glyph (12x10): outer frame + left panel (filled when Wide Deck is open)
                let ix1 = bx1 + 6;
                let iy1 = by1 + 6;
                let ix2 = bx2 - 6;
                let iy2 = by2 - 6;
                let p_ic = CreatePen(PS_SOLID, 1, btn_icon);
                let b_ic_bg = CreateSolidBrush(surface);
                let oib = SelectObject(hdc, b_ic_bg);
                let oip = SelectObject(hdc, p_ic);
                let _ = RoundRect(hdc, ix1, iy1, ix2, iy2, 3, 3);
                // Vertical divider inside dock icon
                let _ = MoveToEx(hdc, ix1 + 4, iy1 + 1, ptr::null_mut());
                let _ = LineTo(hdc, ix1 + 4, iy2 - 1);
                SelectObject(hdc, oib);
                SelectObject(hdc, oip);
                let _ = DeleteObject(b_ic_bg);
                let _ = DeleteObject(p_ic);

                if s.wide_deck {
                    let b_fill = CreateSolidBrush(zen_teal_hdr);
                    let r_left = RECT { left: ix1 + 1, top: iy1 + 1, right: ix1 + 4, bottom: iy2 - 1 };
                    let _ = FillRect(hdc, &r_left, b_fill);
                    let _ = DeleteObject(b_fill);
                }
            }
            SelectObject(hdc, font_main);
            let mut xrc = RECT { left: w - 28, top: 10, right: w - 8, bottom: 32 };
            let _ = SetTextColor(hdc, muted);
            let xw = to_wide("×");
            let _ = DrawTextW(hdc, xw.as_ptr(), -1, &mut xrc, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
        }

        if s.expanded {
            SelectObject(hdc, font_sub);
            let main_x0 = if s.wide_deck { 324 } else { 14 };
            let main_x1 = w - 14;

            // Isolated Neuro-Calm Sanctuary Palette (NEVER turns alarm-red when RAM/CPU spikes!)
            let zen_teal: u32 = 0x00D4_EA5E; // RGB(94, 234, 212) — calm Sage-Teal
            let zen_orb_bg: u32 = 0x002B_2B12; // RGB(18, 43, 43)
            let zen_row_bg: u32 = 0x0025_2113; // RGB(19, 33, 37)
            let zen_purple: u32 = 0x00F7_55A8; // RGB(168, 85, 247) — Anghami dot
            let zen_green: u32 = 0x0054_B91D;  // RGB(29, 185, 84)  — Spotify dot

            // Helper: paint Neuro-Calm Borderless Sound & Market Sanctuary inside [lx0..lx1]
            let paint_sound_panel = |hdc: HDC, lx0: i32, lx1: i32| {
                let lw = lx1 - lx0;

                // 1. Breathing Circular Play/Pause Orb (Left: lx0+2..lx0+40, y=50..88)
                let orb_x1 = lx0 + 2;
                let orb_y1 = 50;
                let orb_x2 = lx0 + 40;
                let orb_y2 = 88;
                let b_orb = CreateSolidBrush(if s.audio_enabled { zen_orb_bg } else { surface });
                let p_orb = CreatePen(PS_SOLID, 2, zen_teal);
                let ob = SelectObject(hdc, b_orb);
                let op = SelectObject(hdc, p_orb);
                let _ = Ellipse(hdc, orb_x1, orb_y1, orb_x2, orb_y2);
                SelectObject(hdc, ob);
                SelectObject(hdc, op);
                let _ = DeleteObject(b_orb);
                let _ = DeleteObject(p_orb);

                // Vector Pause bars or Play glyph inside Orb
                let b_ic = CreateSolidBrush(zen_teal);
                if s.audio_enabled {
                    let r1 = RECT { left: orb_x1 + 13, top: orb_y1 + 12, right: orb_x1 + 17, bottom: orb_y2 - 12 };
                    let r2 = RECT { left: orb_x1 + 21, top: orb_y1 + 12, right: orb_x1 + 25, bottom: orb_y2 - 12 };
                    let _ = FillRect(hdc, &r1, b_ic);
                    let _ = FillRect(hdc, &r2, b_ic);
                } else {
                    let _ = SetTextColor(hdc, zen_teal);
                    let mut rp = RECT { left: orb_x1 + 2, top: orb_y1, right: orb_x2, bottom: orb_y2 };
                    let pw = to_wide("▶");
                    let _ = DrawTextW(hdc, pw.as_ptr(), -1, &mut rp, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                }
                let _ = DeleteObject(b_ic);

                // Clean 2-Line Poetic Title (shows actual active Playlist track!)
                let cached_wavs = list_cached_flow_wavs();
                let pretty_track_name = |p: &std::path::Path| -> String {
                    let stem = p.file_stem().and_then(|x| x.to_str()).unwrap_or("Flow Track");
                    stem.replace(['-', '_'], " ")
                        .split_whitespace()
                        .map(|w| {
                            let mut cs = w.chars();
                            match cs.next() {
                                None => String::new(),
                                Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
                            }
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                SelectObject(hdc, font_main);
                let _ = SetTextColor(hdc, fg);
                let has_ext = !s.audio_enabled && s.external_media.is_some();
                let (np_title, np_sub): (String, String) = if let Some((app, track)) = &s.external_media {
                    if !s.audio_enabled {
                        (track.clone(), format!("● {app} · Captured Live (⏮ ❚❚ ⏭)"))
                    } else {
                        let t = cached_wavs
                            .get(s.active_track_idx)
                            .map(|p| pretty_track_name(p))
                            .unwrap_or_else(|| "Deep Focus Vol. 01".to_string());
                        (t, "MOODFORM · Seamless Playlist".to_string())
                    }
                } else {
                    match &s.soundscape {
                        SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_) => {
                            let t = cached_wavs
                                .get(s.active_track_idx)
                                .map(|p| pretty_track_name(p))
                                .unwrap_or_else(|| "Deep Focus Vol. 01".to_string());
                            (t, "MOODFORM · Seamless Playlist".to_string())
                        }
                        SoundscapePreset::BrownNoise => ("Warm Brown Noise".to_string(), "Neuro-Safe · Deep Calm".to_string()),
                        SoundscapePreset::PinkNoise => ("Soft Pink Noise".to_string(), "Gentle Ambient Layer".to_string()),
                        SoundscapePreset::BioPerformanceMaqam => ("Maqam Bio-Flow".to_string(), "Machine-Synced Calm Harmony".to_string()),
                        _ => ("Calm Focus Sanctuary".to_string(), "Maqam Pulse Audio".to_string()),
                    }
                };
                let mut r_nt = RECT { left: lx0 + 48, top: 50, right: lx1 - 46, bottom: 68 };
                let ntw = to_wide(&np_title);
                let _ = DrawTextW(hdc, ntw.as_ptr(), -1, &mut r_nt, DT_SINGLELINE | DT_LEFT | DT_END_ELLIPSIS);

                // Prev / Next micro transport buttons on top-right of Hero (x = lx1-44..lx1)
                SelectObject(hdc, font_sub);
                let _ = SetTextColor(hdc, muted);
                let mut r_pv = RECT { left: lx1 - 44, top: 52, right: lx1 - 24, bottom: 72 };
                let pvw = to_wide("⏮");
                let _ = DrawTextW(hdc, pvw.as_ptr(), -1, &mut r_pv, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                let mut r_nx = RECT { left: lx1 - 22, top: 52, right: lx1 - 2, bottom: 72 };
                let nxw = to_wide("⏭");
                let _ = DrawTextW(hdc, nxw.as_ptr(), -1, &mut r_nx, DT_SINGLELINE | DT_VCENTER | DT_CENTER);

                let _ = SetTextColor(hdc, if s.audio_enabled || has_ext { zen_teal } else { muted });
                let mut r_ns = RECT { left: lx0 + 48, top: 68, right: lx1 - 4, bottom: 85 };
                let nsw = to_wide(&np_sub);
                let _ = DrawTextW(hdc, nsw.as_ptr(), -1, &mut r_ns, DT_SINGLELINE | DT_LEFT | DT_END_ELLIPSIS);

                // 1.5 Neuro-Calm Modern Winamp 16-Bar Real-Time Spectrum (y = 90..118, FLAT when silent!)
                let sp_y1 = 90;
                let sp_y2 = 118;
                let b_sp = CreateSolidBrush(bg);
                let p_sp = CreatePen(PS_SOLID, 1, border);
                let ospb = SelectObject(hdc, b_sp);
                let ospp = SelectObject(hdc, p_sp);
                let _ = RoundRect(hdc, lx0, sp_y1, lx1, sp_y2, 8, 8);
                SelectObject(hdc, ospb);
                SelectObject(hdc, ospp);
                let _ = DeleteObject(b_sp);
                let _ = DeleteObject(p_sp);

                let bar_area_w = (lx1 - lx0 - 16).max(32);
                let step = bar_area_w / 16;
                let bw = (step - 3).max(4);
                let b_bar = CreateSolidBrush(zen_teal);
                let b_pk = CreateSolidBrush(warn_c);
                for i in 0..16 {
                    let bx = lx0 + 8 + (i as i32) * step;
                    let val = s.spectrum_bars[i].clamp(0.0, 1.0);
                    let bh = (val * 20.0).round() as i32;
                    if bh > 0 {
                        let r_bar = RECT { left: bx, top: sp_y2 - 4 - bh, right: bx + bw, bottom: sp_y2 - 4 };
                        let _ = FillRect(hdc, &r_bar, b_bar);
                    }
                    let pk = s.spectrum_peaks[i].clamp(0.0, 1.0);
                    let ph = (pk * 20.0).round() as i32;
                    if ph > 1 {
                        let r_pk = RECT { left: bx, top: sp_y2 - 5 - ph, right: bx + bw, bottom: sp_y2 - 3 - ph };
                        let _ = FillRect(hdc, &r_pk, b_pk);
                    }
                }
                let _ = DeleteObject(b_bar);
                let _ = DeleteObject(b_pk);

                // 2. Rounded Tactile Volume Scrubber (y = 122..138)
                let vol_pct = (s.player.volume() * 100.0).round() as i32;
                let _ = SetTextColor(hdc, muted);
                let mut r_vl = RECT { left: lx0 + 2, top: 122, right: lx0 + 48, bottom: 138 };
                let vlw = to_wide("Volume");
                let _ = DrawTextW(hdc, vlw.as_ptr(), -1, &mut r_vl, DT_SINGLELINE | DT_VCENTER | DT_LEFT);

                let tr_x1 = lx0 + 52;
                let tr_x2 = lx1 - 36;
                let tr_w = (tr_x2 - tr_x1).max(20);
                let fill_x = tr_x1 + (tr_w * vol_pct.clamp(0, 100) / 100);
                let b_trk = CreateSolidBrush(surface);
                let p_trk = CreatePen(PS_SOLID, 1, surface);
                let otb = SelectObject(hdc, b_trk);
                let otp = SelectObject(hdc, p_trk);
                let _ = RoundRect(hdc, tr_x1, 127, tr_x2, 134, 6, 6);
                SelectObject(hdc, otb);
                SelectObject(hdc, otp);
                let _ = DeleteObject(b_trk);
                let _ = DeleteObject(p_trk);

                let b_fil = CreateSolidBrush(zen_teal);
                let p_fil = CreatePen(PS_SOLID, 1, zen_teal);
                let ofb = SelectObject(hdc, b_fil);
                let ofp = SelectObject(hdc, p_fil);
                if fill_x > tr_x1 + 3 {
                    let _ = RoundRect(hdc, tr_x1, 127, fill_x, 134, 6, 6);
                }
                SelectObject(hdc, ofb);
                SelectObject(hdc, ofp);
                let _ = DeleteObject(b_fil);
                let _ = DeleteObject(p_fil);

                let b_th = CreateSolidBrush(fg);
                let p_th = CreatePen(PS_SOLID, 2, zen_teal);
                let othb = SelectObject(hdc, b_th);
                let othp = SelectObject(hdc, p_th);
                let tx = fill_x.clamp(tr_x1 + 5, tr_x2 - 5);
                let _ = Ellipse(hdc, tx - 5, 125, tx + 5, 135);
                SelectObject(hdc, othb);
                SelectObject(hdc, othp);
                let _ = DeleteObject(b_th);
                let _ = DeleteObject(p_th);

                let _ = SetTextColor(hdc, zen_teal);
                let mut r_vp = RECT { left: lx1 - 32, top: 122, right: lx1, bottom: 138 };
                let vpw = to_wide(&format!("{vol_pct}%"));
                let _ = DrawTextW(hdc, vpw.as_ptr(), -1, &mut r_vp, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);

                // 3. Borderless Segmented Source Capsule (y = 142..164)
                let b_seg = CreateSolidBrush(bg);
                let p_seg = CreatePen(PS_SOLID, 1, border);
                let osb = SelectObject(hdc, b_seg);
                let osp = SelectObject(hdc, p_seg);
                let _ = RoundRect(hdc, lx0, 142, lx1, 164, 12, 12);
                SelectObject(hdc, osb);
                SelectObject(hdc, osp);
                let _ = DeleteObject(b_seg);
                let _ = DeleteObject(p_seg);

                let third = (lw - 6) / 3;
                let is_flow = matches!(s.soundscape, SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_));
                let is_brown = s.soundscape == SoundscapePreset::BrownNoise;
                let is_pink = s.soundscape == SoundscapePreset::PinkNoise;
                let segs = [
                    (0, if is_flow { "● Flow" } else { "Flow" }, is_flow),
                    (1, if is_brown { "● Brown" } else { "Warm Brown" }, is_brown),
                    (2, if is_pink { "● Pink" } else { "Soft Pink" }, is_pink),
                ];
                for (si, lbl, active) in segs {
                    let sx1 = lx0 + 3 + si * third;
                    let sx2 = if si == 2 { lx1 - 3 } else { sx1 + third };
                    if active {
                        let ba = CreateSolidBrush(zen_orb_bg);
                        let pa = CreatePen(PS_SOLID, 1, zen_orb_bg);
                        let oab = SelectObject(hdc, ba);
                        let oap = SelectObject(hdc, pa);
                        let _ = RoundRect(hdc, sx1, 144, sx2, 162, 10, 10);
                        SelectObject(hdc, oab);
                        SelectObject(hdc, oap);
                        let _ = DeleteObject(ba);
                        let _ = DeleteObject(pa);
                    }
                    let _ = SetTextColor(hdc, if active { zen_teal } else { muted });
                    let mut rs = RECT { left: sx1, top: 143, right: sx2, bottom: 163 };
                    let sw = to_wide(lbl);
                    let _ = DrawTextW(hdc, sw.as_ptr(), -1, &mut rs, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
                }

                // 4. Interactive Playlist / Online Market Switcher Header (y = 169..183)
                let _ = SetTextColor(hdc, if s.sound_list_mode == 0 { zen_teal } else { muted });
                let mut r_pl = RECT { left: lx0 + 4, top: 169, right: lx0 + 96, bottom: 183 };
                let plw = to_wide(&format!("Playlist ({})", cached_wavs.len()));
                let _ = DrawTextW(hdc, plw.as_ptr(), -1, &mut r_pl, DT_SINGLELINE | DT_LEFT);

                let _ = SetTextColor(hdc, if s.sound_list_mode == 1 { zen_teal } else { muted });
                let mut r_mk = RECT { left: lx0 + 98, top: 169, right: lx0 + 188, bottom: 183 };
                let mkw = to_wide("Market (D1)");
                let _ = DrawTextW(hdc, mkw.as_ptr(), -1, &mut r_mk, DT_SINGLELINE | DT_LEFT);

                let _ = SetTextColor(hdc, warn_c);
                let mut r_om = RECT { left: lx1 - 74, top: 169, right: lx1 - 2, bottom: 183 };
                let omw = to_wide("Studio ↗");
                let _ = DrawTextW(hdc, omw.as_ptr(), -1, &mut r_om, DT_SINGLELINE | DT_RIGHT);

                if s.sound_list_mode == 0 && !cached_wavs.is_empty() {
                    for (idx, p) in cached_wavs.iter().take(3).enumerate() {
                        let cy1 = 186 + (idx as i32) * 24;
                        let cy2 = cy1 + 21;
                        let is_act = idx == s.active_track_idx && s.audio_enabled && matches!(s.soundscape, SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_));
                        if is_act {
                            let bc = CreateSolidBrush(zen_row_bg);
                            let pc = CreatePen(PS_SOLID, 1, zen_row_bg);
                            let obc = SelectObject(hdc, bc);
                            let opc = SelectObject(hdc, pc);
                            let _ = RoundRect(hdc, lx0, cy1, lx1, cy2, 7, 7);
                            SelectObject(hdc, obc);
                            SelectObject(hdc, opc);
                            let _ = DeleteObject(bc);
                            let _ = DeleteObject(pc);
                        }
                        let dot_c = if is_act { zen_teal } else { border };
                        let bd = CreateSolidBrush(dot_c);
                        let pd = CreatePen(PS_SOLID, 1, dot_c);
                        let odb = SelectObject(hdc, bd);
                        let odp = SelectObject(hdc, pd);
                        let _ = Ellipse(hdc, lx0 + 8, cy1 + 7, lx0 + 15, cy1 + 14);
                        SelectObject(hdc, odb);
                        SelectObject(hdc, odp);
                        let _ = DeleteObject(bd);
                        let _ = DeleteObject(pd);

                        let _ = SetTextColor(hdc, if is_act { fg } else { muted });
                        let mut rt = RECT { left: lx0 + 22, top: cy1, right: lx1 - 48, bottom: cy2 };
                        let tw = to_wide(&pretty_track_name(p));
                        let _ = DrawTextW(hdc, tw.as_ptr(), -1, &mut rt, DT_SINGLELINE | DT_VCENTER | DT_LEFT | DT_END_ELLIPSIS);

                        let _ = SetTextColor(hdc, if is_act { zen_teal } else { muted });
                        let mut ra = RECT { left: lx1 - 46, top: cy1, right: lx1 - 6, bottom: cy2 };
                        let aw = to_wide(if is_act { "Playing" } else { "▶" });
                        let _ = DrawTextW(hdc, aw.as_ptr(), -1, &mut ra, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
                    }
                } else {
                    let items_snap = s.market_items.lock().map(|g| g.clone()).unwrap_or_default();
                    for (idx, it) in items_snap.iter().take(2).enumerate() {
                        let cy1 = 186 + (idx as i32) * 35;
                        let cy2 = cy1 + 31;
                        if idx == 0 {
                            let bc = CreateSolidBrush(zen_row_bg);
                            let pc = CreatePen(PS_SOLID, 1, zen_row_bg);
                            let obc = SelectObject(hdc, bc);
                            let opc = SelectObject(hdc, pc);
                            let _ = RoundRect(hdc, lx0, cy1, lx1, cy2, 9, 9);
                            SelectObject(hdc, obc);
                            SelectObject(hdc, opc);
                            let _ = DeleteObject(bc);
                            let _ = DeleteObject(pc);
                        }
                        let dot_c = match it.source.as_str() {
                            "spotify" => zen_green,
                            "anghami" => zen_purple,
                            _ => zen_teal,
                        };
                        let bd = CreateSolidBrush(dot_c);
                        let pd = CreatePen(PS_SOLID, 1, dot_c);
                        let odb = SelectObject(hdc, bd);
                        let odp = SelectObject(hdc, pd);
                        let _ = Ellipse(hdc, lx0 + 10, cy1 + 12, lx0 + 17, cy1 + 19);
                        SelectObject(hdc, odb);
                        SelectObject(hdc, odp);
                        let _ = DeleteObject(bd);
                        let _ = DeleteObject(pd);

                        let _ = SetTextColor(hdc, if idx == 0 { fg } else { muted });
                        let mut rt = RECT { left: lx0 + 24, top: cy1 + 2, right: lx1 - 52, bottom: cy1 + 16 };
                        let tw = to_wide(&it.title);
                        let _ = DrawTextW(hdc, tw.as_ptr(), -1, &mut rt, DT_SINGLELINE | DT_LEFT | DT_END_ELLIPSIS);

                        let _ = SetTextColor(hdc, muted);
                        let mut rs = RECT { left: lx0 + 24, top: cy1 + 16, right: lx1 - 52, bottom: cy2 - 1 };
                        let sw = to_wide(&it.subtitle);
                        let _ = DrawTextW(hdc, sw.as_ptr(), -1, &mut rs, DT_SINGLELINE | DT_LEFT | DT_END_ELLIPSIS);

                        let _ = SetTextColor(hdc, if idx == 0 && s.audio_enabled { zen_teal } else { muted });
                        let mut ra = RECT { left: lx1 - 50, top: cy1, right: lx1 - 8, bottom: cy2 };
                        let act_lbl = if idx == 0 && s.audio_enabled { "Playing" } else { "▶" };
                        let aw = to_wide(act_lbl);
                        let _ = DrawTextW(hdc, aw.as_ptr(), -1, &mut ra, DT_SINGLELINE | DT_VCENTER | DT_RIGHT);
                    }
                }
            };

            if s.wide_deck {
                paint_sound_panel(hdc, 14, 308);
                let p_div = CreatePen(PS_SOLID, 1, border);
                let od = SelectObject(hdc, p_div);
                let _ = MoveToEx(hdc, 316, 46, ptr::null_mut());
                let _ = LineTo(hdc, 316, EXPANDED_H - 16);
                SelectObject(hdc, od);
                let _ = DeleteObject(p_div);
            }

            if s.active_view == ActiveView::Guide || s.show_onboarding {
                let cards: [(&str, &str, &str, bool); 3] = [
                    ("1", "3-State Morph & Reorder", "Click '>>' for Wide Deck · 'Edit' to drag-drop blocks", false),
                    ("2", "Sign In & Sync Phone / AI", "Monitor PC on mobile + ask Claude & ChatGPT live", true),
                    ("3", "Native Sound & Themes", "Tap [Sound] or [Themes] below — zero browser needed", false),
                ];
                let card_ys = [(48, 106), (114, 176), (184, 242)];
                for (i, (num, title, desc, highlight)) in cards.iter().enumerate() {
                    let (y1, y2) = card_ys[i];
                    let card_border = if *highlight { accent } else { border };
                    let b_card = CreateSolidBrush(surface);
                    let p_card = CreatePen(PS_SOLID, 1, card_border);
                    let ob = SelectObject(hdc, b_card);
                    let op = SelectObject(hdc, p_card);
                    let _ = RoundRect(hdc, main_x0, y1, main_x1, y2, 12, 12);
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    let _ = DeleteObject(b_card);
                    let _ = DeleteObject(p_card);

                    let cy = (y1 + y2) / 2;
                    let b_num = CreateSolidBrush(if *highlight { accent } else { bg });
                    let p_num = CreatePen(PS_SOLID, 1, accent);
                    let obn = SelectObject(hdc, b_num);
                    let opn = SelectObject(hdc, p_num);
                    let _ = Ellipse(hdc, main_x0 + 10, cy - 12, main_x0 + 34, cy + 12);
                    SelectObject(hdc, obn);
                    SelectObject(hdc, opn);
                    let _ = DeleteObject(b_num);
                    let _ = DeleteObject(p_num);

                    SelectObject(hdc, font_main);
                    let _ = SetTextColor(hdc, if *highlight { bg } else { accent });
                    let mut r_num = RECT { left: main_x0 + 10, top: cy - 12, right: main_x0 + 34, bottom: cy + 12 };
                    let nw = to_wide(num);
                    let _ = DrawTextW(hdc, nw.as_ptr(), -1, &mut r_num, DT_SINGLELINE | DT_VCENTER | DT_CENTER);

                    let _ = SetTextColor(hdc, if *highlight { accent } else { fg });
                    let mut r_t = RECT { left: main_x0 + 44, top: y1 + 8, right: main_x1 - 8, bottom: y1 + 28 };
                    let tw = to_wide(title);
                    let _ = DrawTextW(hdc, tw.as_ptr(), -1, &mut r_t, DT_SINGLELINE | DT_LEFT);

                    SelectObject(hdc, font_sub);
                    let _ = SetTextColor(hdc, muted);
                    let mut r_d = RECT { left: main_x0 + 44, top: y1 + 30, right: main_x1 - 8, bottom: y2 - 6 };
                    let dw = to_wide(desc);
                    let _ = DrawTextW(hdc, dw.as_ptr(), -1, &mut r_d, DT_SINGLELINE | DT_LEFT);
                }
            } else if s.active_view == ActiveView::Sound && !s.wide_deck {
                paint_sound_panel(hdc, main_x0, main_x1);
            } else if s.active_view == ActiveView::Themes {
                let themes_grid: [(&str, &str, &str, u32, u32); 4] = [
                    ("nile-dusk", "Nile Dusk", "Default Obsidian", 0x002A_170F, 0x00BF_D42D),
                    ("siwa-linen", "Siwa Linen", "Daytime Stone", 0x00E6_F0F5, 0x006E_760F),
                    ("washi-dark", "Washi Dark", "Kyoto Calm", 0x0017_191C, 0x0006_77D9),
                    ("cairo-sand", "Cairo Sand", "Warm Brass", 0x001B_2129, 0x0087_B8E2),
                ];
                let gw = (main_x1 - main_x0 - 10) / 2;
                for (i, (tid, name, sub, c_bg, c_acc)) in themes_grid.iter().enumerate() {
                    let col = (i % 2) as i32;
                    let row = (i / 2) as i32;
                    let x1 = main_x0 + col * (gw + 10);
                    let y1 = 52 + row * 94;
                    let x2 = x1 + gw;
                    let y2 = y1 + 84;
                    let is_act = s.theme.id == *tid;
                    let b_t = CreateSolidBrush(surface);
                    let p_t = CreatePen(PS_SOLID, if is_act { 2 } else { 1 }, if is_act { accent } else { border });
                    let ob = SelectObject(hdc, b_t);
                    let op = SelectObject(hdc, p_t);
                    let _ = RoundRect(hdc, x1, y1, x2, y2, 12, 12);
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    let _ = DeleteObject(b_t);
                    let _ = DeleteObject(p_t);

                    let bs1 = CreateSolidBrush(*c_bg);
                    let ps1 = CreatePen(PS_SOLID, 1, border);
                    let obs = SelectObject(hdc, bs1);
                    let ops = SelectObject(hdc, ps1);
                    let _ = Ellipse(hdc, x1 + 12, y1 + 16, x1 + 36, y1 + 40);
                    SelectObject(hdc, obs);
                    SelectObject(hdc, ops);
                    let _ = DeleteObject(bs1);
                    let _ = DeleteObject(ps1);

                    let bs2 = CreateSolidBrush(*c_acc);
                    let ps2 = CreatePen(PS_SOLID, 1, *c_acc);
                    let obs2 = SelectObject(hdc, bs2);
                    let ops2 = SelectObject(hdc, ps2);
                    let _ = Ellipse(hdc, x1 + 26, y1 + 24, x1 + 44, y1 + 42);
                    SelectObject(hdc, obs2);
                    SelectObject(hdc, ops2);
                    let _ = DeleteObject(bs2);
                    let _ = DeleteObject(ps2);

                    SelectObject(hdc, font_main);
                    let _ = SetTextColor(hdc, if is_act { accent } else { fg });
                    let mut rn = RECT { left: x1 + 52, top: y1 + 16, right: x2 - 8, bottom: y1 + 36 };
                    let nw = to_wide(name);
                    let _ = DrawTextW(hdc, nw.as_ptr(), -1, &mut rn, DT_SINGLELINE | DT_LEFT);

                    SelectObject(hdc, font_sub);
                    let _ = SetTextColor(hdc, muted);
                    let mut rs = RECT { left: x1 + 52, top: y1 + 38, right: x2 - 8, bottom: y1 + 56 };
                    let sw = to_wide(if is_act { "● Active" } else { sub });
                    let _ = DrawTextW(hdc, sw.as_ptr(), -1, &mut rs, DT_SINGLELINE | DT_LEFT);
                }
            } else if s.edit_mode {
                let row_h = 44;
                for (idx, blk) in s.blocks.iter().take(4).enumerate() {
                    let y1 = 48 + (idx as i32) * (row_h + 6);
                    let y2 = y1 + row_h;
                    let is_drag = s.dragging_block == Some(idx);
                    let b_c = CreateSolidBrush(surface);
                    let p_c = CreatePen(if is_drag { PS_SOLID } else { PS_DASH }, if is_drag { 2 } else { 1 }, if is_drag { accent } else { warn_c });
                    let ob = SelectObject(hdc, b_c);
                    let op = SelectObject(hdc, p_c);
                    let _ = RoundRect(hdc, main_x0, y1, main_x1, y2, 10, 10);
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    let _ = DeleteObject(b_c);
                    let _ = DeleteObject(p_c);

                    SelectObject(hdc, font_main);
                    let _ = SetTextColor(hdc, if is_drag { accent } else { warn_c });
                    let mut rg = RECT { left: main_x0 + 10, top: y1, right: main_x0 + 30, bottom: y2 };
                    let gw = to_wide("::");
                    let _ = DrawTextW(hdc, gw.as_ptr(), -1, &mut rg, DT_SINGLELINE | DT_VCENTER | DT_LEFT);

                    let _ = SetTextColor(hdc, fg);
                    let mut rt = RECT { left: main_x0 + 34, top: y1, right: main_x1 - 36, bottom: y2 };
                    let tw = to_wide(&format!("{}  (Drag ↑↓)", blk.label()));
                    let _ = DrawTextW(hdc, tw.as_ptr(), -1, &mut rt, DT_SINGLELINE | DT_VCENTER | DT_LEFT);

                    draw_pill_btn(hdc, RECT { left: main_x1 - 30, top: y1 + 10, right: main_x1 - 8, bottom: y2 - 10 }, "×", bg, border, warn_c);
                }
            } else {
                let mut cur_y = 48;
                let max_y = EXPANDED_H - 52;
                let mw = main_x1 - main_x0;
                for blk in s.blocks.iter() {
                    if cur_y + 34 > max_y {
                        break;
                    }
                    match blk {
                        WidgetBlock::CpuRam => {
                            let half = (mw - 10) / 2;
                            let b_tile = CreateSolidBrush(surface);
                            let p_tile = CreatePen(PS_SOLID, 1, border);
                            let ob2 = SelectObject(hdc, b_tile);
                            let op2 = SelectObject(hdc, p_tile);
                            let _ = RoundRect(hdc, main_x0, cur_y, main_x0 + half, cur_y + 56, 12, 12);
                            let _ = RoundRect(hdc, main_x0 + half + 10, cur_y, main_x1, cur_y + 56, 12, 12);
                            SelectObject(hdc, ob2);
                            SelectObject(hdc, op2);
                            let _ = DeleteObject(b_tile);
                            let _ = DeleteObject(p_tile);

                            let bat = match s.battery_pct {
                                Some(b) => format!("{:.0}% {}", b, if s.on_ac { "AC" } else { "BAT" }),
                                None => "AC".to_string(),
                            };
                            let _ = SetTextColor(hdc, fg);
                            let mut r_cpu = RECT { left: main_x0 + 8, top: cur_y + 6, right: main_x0 + half - 8, bottom: cur_y + 22 };
                            let t_cpu = to_wide(&format!("CPU {:.0}% · {}", s.cpu_pct, bat));
                            let _ = DrawTextW(hdc, t_cpu.as_ptr(), -1, &mut r_cpu, DT_SINGLELINE | DT_LEFT);
                            draw_hairline_bar(hdc, RECT { left: main_x0 + 8, top: cur_y + 26, right: main_x0 + half - 8, bottom: cur_y + 30 }, s.cpu_pct, bg, accent);
                            let _ = SetTextColor(hdc, muted);
                            let mut r_net = RECT { left: main_x0 + 8, top: cur_y + 36, right: main_x0 + half - 8, bottom: cur_y + 52 };
                            let t_net = to_wide(&s.net_label);
                            let _ = DrawTextW(hdc, t_net.as_ptr(), -1, &mut r_net, DT_SINGLELINE | DT_LEFT);

                            let rx = main_x0 + half + 18;
                            let _ = SetTextColor(hdc, fg);
                            let mut r_ram = RECT { left: rx, top: cur_y + 6, right: main_x1 - 8, bottom: cur_y + 22 };
                            let t_ram = to_wide(&format!("RAM {:.1}/{:.0}G ({:.0}%)", s.ram_used_gb, s.ram_total_gb, s.ram_pct));
                            let _ = DrawTextW(hdc, t_ram.as_ptr(), -1, &mut r_ram, DT_SINGLELINE | DT_LEFT);
                            draw_hairline_bar(hdc, RECT { left: rx, top: cur_y + 26, right: main_x1 - 8, bottom: cur_y + 30 }, s.ram_pct, bg, warn_c);
                            let _ = SetTextColor(hdc, warn_c);
                            let mut r_top = RECT { left: rx, top: cur_y + 36, right: main_x1 - 8, bottom: cur_y + 52 };
                            let t_top = to_wide(&s.top_ram_label);
                            let _ = DrawTextW(hdc, t_top.as_ptr(), -1, &mut r_top, DT_SINGLELINE | DT_LEFT | DT_END_ELLIPSIS);
                            cur_y += 64;
                        }
                        WidgetBlock::Disks => {
                            let _ = SetTextColor(hdc, muted);
                            let drive_limit = if s.wide_deck { 3 } else { 2 };
                            for (name, used, total, is_low) in s.drives.iter().take(drive_limit) {
                                let pct = (*used / total.max(0.1)) * 100.0;
                                let row = format!("{} {:.0}/{:.0} GB", name, used, total);
                                let mut rc = RECT { left: main_x0 + 2, top: cur_y, right: main_x0 + 136, bottom: cur_y + 16 };
                                let rw = to_wide(&row);
                                let _ = DrawTextW(hdc, rw.as_ptr(), -1, &mut rc, DT_SINGLELINE | DT_LEFT);
                                let bar_color = if *is_low { s.theme.accent_alert.to_colorref() } else { zen_teal };
                                draw_hairline_bar(hdc, RECT { left: main_x0 + 140, top: cur_y + 6, right: main_x1, bottom: cur_y + 10 }, pct, surface, bar_color);
                                cur_y += 19;
                            }
                            cur_y += 8;
                        }
                        WidgetBlock::SoundStrip => {
                            // Zero redundancy: skip duplicate SoundStrip on right when Wide Deck already shows the full Zen Sanctuary on the left!
                            if s.wide_deck {
                                continue;
                            }
                            let b_s = CreateSolidBrush(surface);
                            let p_s = CreatePen(PS_SOLID, 1, if s.audio_enabled { zen_teal } else { border });
                            let obs = SelectObject(hdc, b_s);
                            let ops = SelectObject(hdc, p_s);
                            let _ = RoundRect(hdc, main_x0, cur_y, main_x1, cur_y + 34, 10, 10);
                            SelectObject(hdc, obs);
                            SelectObject(hdc, ops);
                            let _ = DeleteObject(b_s);
                            let _ = DeleteObject(p_s);

                            let vol_pct = (s.player.volume() * 100.0).round() as u32;
                            let lbl = if s.audio_enabled {
                                format!("♪ Flow Active · Vol {vol_pct}% (Scroll ±5%)")
                            } else {
                                format!("♪ Sound Ready · Vol {vol_pct}% · Click Sound Tab")
                            };
                            let _ = SetTextColor(hdc, if s.audio_enabled { zen_teal } else { fg });
                            let mut rs = RECT { left: main_x0 + 10, top: cur_y, right: main_x1 - 10, bottom: cur_y + 34 };
                            let sw = to_wide(&lbl);
                            let _ = DrawTextW(hdc, sw.as_ptr(), -1, &mut rs, DT_SINGLELINE | DT_VCENTER | DT_LEFT | DT_END_ELLIPSIS);
                            cur_y += 40;
                        }
                        WidgetBlock::DevicesFocus => {
                            let mut summary = format!("Devices ({}):", s.graph.len());
                            for (kind, cnt) in s.graph.count_by_kind().iter().take(3) {
                                summary.push_str(&format!(" {} {}", cnt, kind));
                            }
                            let mut dev_rc = RECT { left: main_x0 + 2, top: cur_y, right: main_x1, bottom: cur_y + 16 };
                            let dw = to_wide(&summary);
                            let _ = SetTextColor(hdc, fg);
                            let _ = DrawTextW(hdc, dw.as_ptr(), -1, &mut dev_rc, DT_SINGLELINE | DT_LEFT);

                            let pomo_txt = format!(
                                "Focus: {} ({}) · MCP Ready",
                                match s.pomodoro.phase {
                                    PomodoroPhase::Idle => "idle",
                                    PomodoroPhase::Focus => "active",
                                    PomodoroPhase::ShortBreak => "break",
                                    PomodoroPhase::Paused => "paused",
                                },
                                s.pomodoro.remaining_mm_ss()
                            );
                            let mut prc = RECT { left: main_x0 + 2, top: cur_y + 18, right: main_x1, bottom: cur_y + 34 };
                            let pw = to_wide(&pomo_txt);
                            let _ = SetTextColor(hdc, muted);
                            let _ = DrawTextW(hdc, pw.as_ptr(), -1, &mut prc, DT_SINGLELINE | DT_LEFT);
                            cur_y += 40;
                        }
                        WidgetBlock::MarketPick => {
                            let items_snap = s.market_items.lock().map(|g| g.clone()).unwrap_or_default();
                            if let Some(first) = items_snap.first() {
                                let b_m = CreateSolidBrush(surface);
                                let p_m = CreatePen(PS_SOLID, 1, warn_c);
                                let obm = SelectObject(hdc, b_m);
                                let opm = SelectObject(hdc, p_m);
                                let _ = RoundRect(hdc, main_x0, cur_y, main_x1, cur_y + 34, 10, 10);
                                SelectObject(hdc, obm);
                                SelectObject(hdc, opm);
                                let _ = DeleteObject(b_m);
                                let _ = DeleteObject(p_m);
                                let _ = SetTextColor(hdc, warn_c);
                                let mut rm = RECT { left: main_x0 + 10, top: cur_y, right: main_x1 - 10, bottom: cur_y + 34 };
                                let mw_txt = to_wide(&format!("★ {}", first.title));
                                let _ = DrawTextW(hdc, mw_txt.as_ptr(), -1, &mut rm, DT_SINGLELINE | DT_VCENTER | DT_LEFT);
                                cur_y += 40;
                            }
                        }
                    }
                }
            }

            // Bottom Multi-View Navigation Row (y = EXPANDED_H - 44 .. EXPANDED_H - 14)
            let by1 = EXPANDED_H - 44;
            let by2 = EXPANDED_H - 14;
            if s.active_view == ActiveView::Guide || s.show_onboarding {
                let split = main_x0 + (main_x1 - main_x0) * 62 / 100;
                draw_pill_btn(hdc, RECT { left: main_x0, top: by1, right: split - 4, bottom: by2 }, "Sign In / Cloud Hub", surface, accent, accent);
                draw_pill_btn(hdc, RECT { left: split + 4, top: by1, right: main_x1, bottom: by2 }, "Got it", surface, border, fg);
            } else if s.wide_deck {
                // Wide Deck: 4 clean airy tabs on the right (no duplicate Sound pill!)
                let bw = (main_x1 - main_x0 - 18) / 4;
                let tabs: [(&str, bool, bool); 4] = [
                    ("Pulse", s.active_view == ActiveView::Pulse, false),
                    ("Themes", s.active_view == ActiveView::Themes, false),
                    (if s.pomodoro.phase == PomodoroPhase::Focus { "Pause" } else { "Focus" }, s.pomodoro.phase == PomodoroPhase::Focus, true),
                    ("Guide", s.active_view == ActiveView::Guide, false),
                ];
                for (i, (lbl, is_act, is_warm)) in tabs.iter().enumerate() {
                    let bx1 = main_x0 + (i as i32) * (bw + 6);
                    let bx2 = if i == 3 { main_x1 } else { bx1 + bw };
                    let bcol = if *is_act { if *is_warm { warn_c } else { zen_teal } } else { border };
                    let tcol = if *is_act { if *is_warm { warn_c } else { zen_teal } } else { fg };
                    draw_pill_btn(hdc, RECT { left: bx1, top: by1, right: bx2, bottom: by2 }, lbl, surface, bcol, tcol);
                }
            } else {
                let bw = (main_x1 - main_x0 - 24) / 5;
                let tabs: [(&str, bool, bool); 5] = [
                    ("Pulse", s.active_view == ActiveView::Pulse, false),
                    (if s.audio_enabled { "Sound ●" } else { "Sound" }, s.active_view == ActiveView::Sound, false),
                    ("Themes", s.active_view == ActiveView::Themes, false),
                    (if s.pomodoro.phase == PomodoroPhase::Focus { "Pause" } else { "Focus" }, s.pomodoro.phase == PomodoroPhase::Focus, true),
                    ("Guide", s.active_view == ActiveView::Guide, false),
                ];
                for (i, (lbl, is_act, is_warm)) in tabs.iter().enumerate() {
                    let bx1 = main_x0 + (i as i32) * (bw + 6);
                    let bx2 = if i == 4 { main_x1 } else { bx1 + bw };
                    let bcol = if *is_act { if *is_warm { warn_c } else { zen_teal } } else { border };
                    let tcol = if *is_act { if *is_warm { warn_c } else { zen_teal } } else { fg };
                    draw_pill_btn(hdc, RECT { left: bx1, top: by1, right: bx2, bottom: by2 }, lbl, surface, bcol, tcol);
                }
            }
        }

        SelectObject(hdc, old_font);
        let _ = DeleteObject(font_main);
        let _ = DeleteObject(font_sub);

        if !mem_dc.is_null() && !mem_bmp.is_null() {
            let _ = BitBlt(screen_hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(mem_bmp);
            let _ = DeleteDC(mem_dc);
        }
        let _ = EndPaint(hwnd, &ps);
    }

    /// Enables Windows 11 Native Dark Rounded Context Menus via uxtheme.dll ordinals 135 & 136.
    /// Gracefully no-ops on older Windows builds; zero external dependencies.
    unsafe fn enable_win11_dark_menus() {
        static INIT: std::sync::Once = std::sync::Once::new();
        INIT.call_once(|| {
            let dll = to_wide("uxtheme.dll");
            let h = LoadLibraryW(dll.as_ptr());
            if h.is_null() {
                return;
            }
            let p_mode = GetProcAddress(h, std::ptr::without_provenance::<u8>(135));
            if !p_mode.is_null() {
                let set_preferred_app_mode: extern "system" fn(i32) -> i32 =
                    mem::transmute(p_mode);
                let _ = set_preferred_app_mode(2); // ForceDark to match Dark Acrylic widget
            }
            let p_flush = GetProcAddress(h, std::ptr::without_provenance::<u8>(136));
            if !p_flush.is_null() {
                let flush_menu_themes: extern "system" fn() = mem::transmute(p_flush);
                flush_menu_themes();
            }
        });
    }

    /// Creates a 16x16 premultiplied 32-bit ARGB DIB icon for native Win11 dark menus.
    unsafe fn make_menu_icon(kind: u8, rgb: (u8, u8, u8)) -> HGDIOBJ {
        let bmi = BITMAPINFOHEADER {
            bi_size: mem::size_of::<BITMAPINFOHEADER>() as u32,
            bi_width: 16,
            bi_height: -16, // top-down
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: BI_RGB,
            bi_size_image: 16 * 16 * 4,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        };
        let mut bits: *mut c_void = ptr::null_mut();
        let hbmp = CreateDIBSection(ptr::null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if hbmp.is_null() || bits.is_null() {
            return ptr::null_mut();
        }
        let buf = std::slice::from_raw_parts_mut(bits as *mut u32, 256);
        buf.fill(0);
        let (r, g, b) = rgb;
        let px = |buf: &mut [u32], x: i32, y: i32, a: u8| {
            if (0..16).contains(&x) && (0..16).contains(&y) {
                let af = a as u32;
                let pr = ((r as u32) * af) / 255;
                let pg = ((g as u32) * af) / 255;
                let pb = ((b as u32) * af) / 255;
                buf[(y * 16 + x) as usize] = (af << 24) | (pr << 16) | (pg << 8) | pb;
            }
        };
        let line = |buf: &mut [u32], x0: i32, y0: i32, x1: i32, y1: i32| {
            let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
            for i in 0..=steps {
                let x = x0 + (x1 - x0) * i / steps;
                let y = y0 + (y1 - y0) * i / steps;
                px(buf, x, y, 245);
            }
        };
        let ring = |buf: &mut [u32], cx: f32, cy: f32, rad: f32, fill_right: bool| {
            for y in 0..16 {
                for x in 0..16 {
                    let dx = x as f32 + 0.5 - cx;
                    let dy = y as f32 + 0.5 - cy;
                    let d = (dx * dx + dy * dy).sqrt();
                    if (d - rad).abs() <= 0.85 {
                        px(buf, x, y, 240);
                    } else if fill_right && d < rad && dx >= 0.0 {
                        px(buf, x, y, 210);
                    }
                }
            }
        };
        match kind {
            0 => {
                // Sign In: user head + shoulders
                ring(buf, 8.0, 5.2, 2.7, false);
                for x in 3..=12 {
                    let dx = x as f32 - 7.5;
                    let y = (10.5 + (dx * dx) * 0.14).round() as i32;
                    px(buf, x, y, 240);
                    px(buf, x, y + 1, 180);
                }
            }
            1 => {
                // Pin
                line(buf, 5, 3, 10, 3);
                line(buf, 5, 3, 6, 8);
                line(buf, 10, 3, 9, 8);
                line(buf, 4, 9, 11, 9);
                line(buf, 7, 9, 7, 14);
                line(buf, 8, 9, 8, 14);
            }
            2 => {
                // Focus & Soundscape: 5-bar soundwave
                line(buf, 2, 7, 2, 9);
                line(buf, 5, 4, 5, 11);
                line(buf, 8, 2, 8, 13);
                line(buf, 11, 5, 11, 10);
                line(buf, 14, 7, 14, 9);
            }
            3 => {
                // Appearance: half-filled contrast circle
                ring(buf, 8.0, 8.0, 5.3, true);
            }
            4 => {
                // Language: minimal globe
                ring(buf, 8.0, 8.0, 5.5, false);
                line(buf, 3, 8, 13, 8);
                line(buf, 8, 3, 8, 13);
            }
            5 => {
                // Wanis & Cloud: heartbeat pulse
                line(buf, 1, 8, 4, 8);
                line(buf, 4, 8, 6, 3);
                line(buf, 6, 3, 9, 13);
                line(buf, 9, 13, 11, 8);
                line(buf, 11, 8, 14, 8);
            }
            6 => {
                // Guide & Studio: clean card
                line(buf, 3, 3, 12, 3);
                line(buf, 3, 12, 12, 12);
                line(buf, 3, 3, 3, 12);
                line(buf, 12, 3, 12, 12);
                line(buf, 5, 6, 10, 6);
                line(buf, 5, 9, 9, 9);
            }
            8 => {
                // Marketplace / AI 4-point star sparkle
                line(buf, 8, 2, 8, 14);
                line(buf, 2, 8, 14, 8);
                line(buf, 5, 5, 11, 11);
                line(buf, 11, 5, 5, 11);
            }
            9 => {
                // Play triangle (Flow / YouTube)
                for y in 4i32..=12i32 {
                    let span = (4 - (y - 8).abs()).max(0);
                    for x in 5..=(5 + span * 2) {
                        px(buf, x, y, 240);
                    }
                }
            }
            10 => {
                // Pomodoro clock
                ring(buf, 8.0, 8.5, 5.0, false);
                line(buf, 8, 8, 8, 5);
                line(buf, 8, 8, 11, 8);
                line(buf, 6, 2, 10, 2);
            }
            11 => {
                // Folder (Audio Cache)
                line(buf, 2, 4, 6, 4);
                line(buf, 6, 4, 8, 6);
                line(buf, 8, 6, 13, 6);
                line(buf, 2, 4, 2, 12);
                line(buf, 13, 6, 13, 12);
                line(buf, 2, 12, 13, 12);
            }
            12 => {
                // Active glowing indicator dot
                ring(buf, 8.0, 8.0, 4.8, false);
                for y in 6..=10 {
                    for x in 6..=10 {
                        px(buf, x, y, 245);
                    }
                }
            }
            13 => {
                // Network / Wi-Fi arcs
                ring(buf, 8.0, 12.0, 1.4, false);
                for x in 4..=12 {
                    let dx = (x - 8) as f32;
                    let y = (8.5 + dx * dx * 0.08).round() as i32;
                    px(buf, x, y, 235);
                }
                for x in 2..=14 {
                    let dx = (x - 8) as f32;
                    let y = (5.0 + dx * dx * 0.06).round() as i32;
                    px(buf, x, y, 220);
                }
            }
            14 => {
                // 1-Click Update arrow
                line(buf, 8, 2, 8, 11);
                line(buf, 5, 8, 8, 11);
                line(buf, 11, 8, 8, 11);
                line(buf, 3, 13, 13, 13);
            }
            15 => {
                // Care Card / WhatsApp bubble
                ring(buf, 8.0, 7.5, 4.8, false);
                line(buf, 4, 12, 2, 14);
                line(buf, 2, 14, 6, 13);
            }
            _ => {
                // Exit: door + right arrow
                line(buf, 3, 3, 7, 3);
                line(buf, 3, 3, 3, 12);
                line(buf, 3, 12, 7, 12);
                line(buf, 7, 8, 13, 8);
                line(buf, 10, 5, 13, 8);
                line(buf, 10, 11, 13, 8);
            }
        }
        hbmp
    }

    /// Dual-tone 16x16 rounded palette swatch chip for Theme submenu (Arc / Raycast style).
    unsafe fn make_theme_swatch(bg: (u8, u8, u8), accent: (u8, u8, u8), active: bool) -> HGDIOBJ {
        let bmi = BITMAPINFOHEADER {
            bi_size: mem::size_of::<BITMAPINFOHEADER>() as u32,
            bi_width: 16,
            bi_height: -16,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: BI_RGB,
            bi_size_image: 16 * 16 * 4,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        };
        let mut bits: *mut c_void = ptr::null_mut();
        let hbmp = CreateDIBSection(ptr::null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if hbmp.is_null() || bits.is_null() {
            return ptr::null_mut();
        }
        let buf = std::slice::from_raw_parts_mut(bits as *mut u32, 256);
        buf.fill(0);
        let put = |buf: &mut [u32], x: i32, y: i32, c: (u8, u8, u8), a: u8| {
            let af = a as u32;
            let pr = ((c.0 as u32) * af) / 255;
            let pg = ((c.1 as u32) * af) / 255;
            let pb = ((c.2 as u32) * af) / 255;
            buf[(y * 16 + x) as usize] = (af << 24) | (pr << 16) | (pg << 8) | pb;
        };
        for y in 0..16 {
            for x in 0..16 {
                let dx = x as f32 + 0.5 - 8.0;
                let dy = y as f32 + 0.5 - 8.0;
                let d = (dx * dx + dy * dy).sqrt();
                if d <= 5.2 {
                    let col = if dx + dy <= 0.0 { bg } else { accent };
                    put(buf, x, y, col, 245);
                } else if d <= 6.8 && active {
                    put(buf, x, y, (94, 234, 212), 240);
                } else if d <= 6.2 {
                    put(buf, x, y, (148, 163, 184), 140);
                }
            }
        }
        hbmp
    }

    /// 5 ascending volume micro-bars (level 1..=5) with active Sage-Teal highlight.
    unsafe fn make_vol_bars(level: u8, active: bool) -> HGDIOBJ {
        let bmi = BITMAPINFOHEADER {
            bi_size: mem::size_of::<BITMAPINFOHEADER>() as u32,
            bi_width: 16,
            bi_height: -16,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: BI_RGB,
            bi_size_image: 16 * 16 * 4,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        };
        let mut bits: *mut c_void = ptr::null_mut();
        let hbmp = CreateDIBSection(ptr::null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
        if hbmp.is_null() || bits.is_null() {
            return ptr::null_mut();
        }
        let buf = std::slice::from_raw_parts_mut(bits as *mut u32, 256);
        buf.fill(0);
        let lit = if active { (94u8, 234u8, 212u8) } else { (226u8, 232u8, 240u8) };
        let dim = (71u8, 85u8, 105u8);
        for i in 0..5u8 {
            let x0 = 2 + (i as i32) * 3;
            let h = 3 + (i as i32) * 2;
            let col = if i < level { lit } else { dim };
            let a = if i < level { 245u32 } else { 150u32 };
            let pr = ((col.0 as u32) * a) / 255;
            let pg = ((col.1 as u32) * a) / 255;
            let pb = ((col.2 as u32) * a) / 255;
            let pxv = (a << 24) | (pr << 16) | (pg << 8) | pb;
            for y in (14 - h)..14 {
                buf[(y * 16 + x0) as usize] = pxv;
                buf[(y * 16 + x0 + 1) as usize] = pxv;
            }
        }
        hbmp
    }

    unsafe fn show_context_menu(hwnd: HWND) {
        enable_win11_dark_menus();
        let hmenu = CreatePopupMenu();
        if hmenu.is_null() {
            return;
        }
        let mut icons: Vec<HGDIOBJ> = Vec::with_capacity(40);
        let mut set_menu_bmp = |menu: HMENU, pos: u32, bmp: HGDIOBJ| {
            if !bmp.is_null() {
                icons.push(bmp);
                let mii = MENUITEMINFOW {
                    cb_size: mem::size_of::<MENUITEMINFOW>() as u32,
                    f_mask: MIIM_BITMAP,
                    f_type: 0,
                    f_state: 0,
                    w_id: 0,
                    h_sub_menu: ptr::null_mut(),
                    hbmp_checked: ptr::null_mut(),
                    hbmp_unchecked: ptr::null_mut(),
                    dw_item_data: 0,
                    dw_type_data: ptr::null_mut(),
                    cch: 0,
                    hbmp_item: bmp,
                };
                let _ = SetMenuItemInfoW(menu, pos, 1, &mii);
            }
        };
        let add_to = |menu: HMENU, id: i32, text: &str| {
            let w = to_wide(text);
            let _ = AppendMenuW(menu, MF_STRING, id as usize, w.as_ptr());
        };
        let add_sub = |parent: HMENU, sub: HMENU, text: &str| {
            let w = to_wide(text);
            let _ = AppendMenuW(parent, MF_POPUP, sub as usize, w.as_ptr());
        };
        let sep = |menu: HMENU| {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
        };

        let (pinned, focus_on, _audio_on, bio_on, vol_pct, active_src, active_theme, active_persona) = STATE.with(|c| {
            c.borrow()
                .as_ref()
                .map(|s| {
                    let src_id = match s.soundscape {
                        SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_) => 0u8,
                        SoundscapePreset::BrownNoise => 1u8,
                        SoundscapePreset::PinkNoise => 2u8,
                        _ => 3u8,
                    };
                    (
                        s.pinned_expanded,
                        s.pomodoro.phase == PomodoroPhase::Focus,
                        s.audio_enabled,
                        s.audio_enabled
                            && matches!(
                                s.soundscape,
                                SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_)
                            ),
                        (s.player.volume() * 100.0).round() as i32,
                        src_id,
                        s.theme.id.clone(),
                        s.persona.id.clone(),
                    )
                })
                .unwrap_or((false, false, false, false, 60, 0, String::from("nile-dusk"), String::from("egyptian-zen")))
        });

        let teal = (94, 234, 212);
        let warm = (226, 184, 135);
        let rose = (244, 114, 182);
        let silver = (226, 232, 240);
        let coral = (252, 165, 165);

        // Pos 0: Top-level Sign In (never buried!)
        add_to(hmenu, CMD_CLOUD_APP, "Sign In — Sync Phone && AI");
        set_menu_bmp(hmenu, 0, make_menu_icon(0, teal));
        sep(hmenu); // Pos 1

        // Pos 2: Pin toggle
        add_to(hmenu, CMD_PIN, if pinned { "Unpin (Auto-Collapse)" } else { "Pin Open (Expanded)" });
        set_menu_bmp(hmenu, 2, make_menu_icon(1, if pinned { teal } else { silver }));

        // Pos 3: Focus & Soundscape submenu (full visual craft + active indicators)
        let sub_focus = CreatePopupMenu();
        add_to(sub_focus, CMD_FOCUS, if focus_on { "Pause 25m Focus  ● Active" } else { "Start 25m Pomodoro Focus" });
        set_menu_bmp(sub_focus, 0, make_menu_icon(10, if focus_on { teal } else { silver }));
        add_to(
            sub_focus,
            CMD_BIO_MUSIC,
            if bio_on {
                "Stop Seamless Flow Music  ● Playing"
            } else {
                "Play Seamless Flow Music (6h Crossfade)"
            },
        );
        set_menu_bmp(sub_focus, 1, make_menu_icon(9, if bio_on { teal } else { warm }));
        add_to(sub_focus, CMD_OPEN_MARKET, "Browse Zen Marketplace (/market · YouTube / Spotify / Anghami)");
        set_menu_bmp(sub_focus, 2, make_menu_icon(8, teal));
        sep(sub_focus); // Pos 3

        let sub_vol = CreatePopupMenu();
        let vol_items = [
            (CMD_VOL_20, 1u8, 20, "20% — Quiet Background"),
            (CMD_VOL_40, 2u8, 40, "40% — Soft Focus"),
            (CMD_VOL_60, 3u8, 60, "60% — Balanced (Default)"),
            (CMD_VOL_80, 4u8, 80, "80% — Rich Immersion"),
            (CMD_VOL_100, 5u8, 100, "100% — Full Studio"),
        ];
        for (idx, (id, lvl, target, lbl)) in vol_items.iter().enumerate() {
            let is_act = (vol_pct - *target).abs() <= 10;
            let text = if is_act { format!("{lbl}  ●") } else { (*lbl).to_string() };
            add_to(sub_vol, *id, &text);
            set_menu_bmp(sub_vol, idx as u32, make_vol_bars(*lvl, is_act));
        }
        add_sub(sub_focus, sub_vol, &format!("Volume ({vol_pct}% · or Scroll on Widget)"));
        set_menu_bmp(sub_focus, 4, make_vol_bars(((vol_pct / 20).clamp(1, 5)) as u8, true));

        let sub_src = CreatePopupMenu();
        let cached_count = list_cached_flow_wavs().len();
        add_to(
            sub_src,
            CMD_SRC_SEQ,
            &format!("Seamless Flow Sequencer ({cached_count} stems){}", if active_src == 0 { "  ●" } else { "" }),
        );
        set_menu_bmp(sub_src, 0, make_menu_icon(2, if active_src == 0 { teal } else { silver }));
        add_to(sub_src, CMD_SRC_BROWN, if active_src == 1 { "Calm Brown Noise  ●" } else { "Calm Brown Noise" });
        set_menu_bmp(sub_src, 1, make_menu_icon(12, if active_src == 1 { teal } else { warm }));
        add_to(sub_src, CMD_SRC_PINK, if active_src == 2 { "Soft Pink Noise  ●" } else { "Soft Pink Noise" });
        set_menu_bmp(sub_src, 2, make_menu_icon(12, if active_src == 2 { teal } else { rose }));
        sep(sub_src); // Pos 3
        add_to(sub_src, CMD_OPEN_MARKET, "Central Marketplace (/market · Live Embeds && Ratings)");
        set_menu_bmp(sub_src, 4, make_menu_icon(8, teal));
        add_to(sub_src, CMD_OPEN_AUDIO_CACHE, "Open Music Cache Folder (Add Custom .wav)");
        set_menu_bmp(sub_src, 5, make_menu_icon(11, silver));
        add_to(sub_src, CMD_OPEN_MOODFORM, "MOODFORM Official YouTube (@MOODFORMsound)");
        set_menu_bmp(sub_src, 6, make_menu_icon(9, warm));
        add_sub(sub_focus, sub_src, "Sound Source && Library");
        set_menu_bmp(sub_focus, 5, make_menu_icon(11, silver));

        add_sub(hmenu, sub_focus, "Focus && Soundscape");
        set_menu_bmp(hmenu, 3, make_menu_icon(2, if bio_on || focus_on { teal } else { silver }));
        sep(hmenu); // Pos 4

        // Pos 5: Appearance submenu (4 Dual-Tone Swatch Chips + Active Ring!)
        let sub_theme = CreatePopupMenu();
        let themes = [
            (CMD_THEME_NILE, "nile-dusk", "Nile Dusk (Default Dark)", (15, 23, 42), (45, 212, 191)),
            (CMD_THEME_SIWA, "siwa-linen", "Siwa Linen (Daytime Light)", (245, 240, 230), (15, 118, 110)),
            (CMD_THEME_WASHI, "washi-dark", "Washi Dark (Japanese)", (28, 25, 23), (217, 119, 6)),
            (CMD_THEME_CAIRO, "cairo-sand", "Cairo Sand (Warm)", (41, 33, 27), (226, 184, 135)),
        ];
        for (idx, (id, tid, lbl, c1, c2)) in themes.iter().enumerate() {
            let is_act = active_theme == *tid;
            let text = if is_act { format!("{lbl}  ●") } else { (*lbl).to_string() };
            add_to(sub_theme, *id, &text);
            set_menu_bmp(sub_theme, idx as u32, make_theme_swatch(*c1, *c2, is_act));
        }
        add_sub(hmenu, sub_theme, "Appearance");
        set_menu_bmp(hmenu, 5, make_menu_icon(3, silver));

        // Pos 6: Language submenu (Active indicator dots)
        let sub_lang = CreatePopupMenu();
        let langs = [
            (CMD_PERSONA_EG, "egyptian-zen", "Arabic / Egyptian"),
            (CMD_PERSONA_KYOTO, "kyoto-calm", "English — Kyoto Calm"),
            (CMD_PERSONA_DATA, "pure-data", "Numbers Only — Pure Data"),
        ];
        for (idx, (id, pid, lbl)) in langs.iter().enumerate() {
            let is_act = active_persona == *pid;
            let text = if is_act { format!("{lbl}  ●") } else { (*lbl).to_string() };
            add_to(sub_lang, *id, &text);
            set_menu_bmp(sub_lang, idx as u32, make_menu_icon(if is_act { 12 } else { 4 }, if is_act { teal } else { silver }));
        }
        add_sub(hmenu, sub_lang, "Language");
        set_menu_bmp(hmenu, 6, make_menu_icon(4, silver));

        // Pos 7: Wanis & Cloud submenu (Custom icons per action)
        let sub_cloud = CreatePopupMenu();
        add_to(sub_cloud, CMD_WANIS_CARD, "Copy Wanis Care Card for WhatsApp");
        set_menu_bmp(sub_cloud, 0, make_menu_icon(15, teal));
        add_to(sub_cloud, CMD_NET_RESCUE, "Network Rescue — Wi-Fi / Router / DNS");
        set_menu_bmp(sub_cloud, 1, make_menu_icon(13, warm));
        sep(sub_cloud); // Pos 2
        add_to(sub_cloud, CMD_CLOUD_APP, "Mobile Cloud Hub (/app)");
        set_menu_bmp(sub_cloud, 3, make_menu_icon(0, teal));
        add_to(sub_cloud, CMD_MCP_SETUP, "Connect AI / MCP (Claude, ChatGPT)");
        set_menu_bmp(sub_cloud, 4, make_menu_icon(8, teal));
        add_sub(hmenu, sub_cloud, "Wanis && Cloud");
        set_menu_bmp(hmenu, 7, make_menu_icon(5, teal));
        sep(hmenu); // Pos 8

        // Pos 9: Studio, Guide & Help submenu + Pos 10: Exit
        let sub_help = CreatePopupMenu();
        add_to(sub_help, CMD_STUDIO, "Open Themes Gallery (Inside Widget)");
        set_menu_bmp(sub_help, 0, make_menu_icon(3, warm));
        add_to(sub_help, CMD_EDIT_LAYOUT, "Customize Layout (Drag && Drop Blocks)");
        set_menu_bmp(sub_help, 1, make_menu_icon(8, teal));
        add_to(sub_help, CMD_TOGGLE_WIDE, "Toggle Wide Deck (Compact <-> Expanded)");
        set_menu_bmp(sub_help, 2, make_menu_icon(1, silver));
        add_to(sub_help, CMD_GUIDE, "Show Quick Guide Inside Card");
        set_menu_bmp(sub_help, 3, make_menu_icon(6, silver));
        add_to(sub_help, CMD_CHECK_UPDATE, "Check for Updates (v1.7.0 · 1-Click SHA256)");
        set_menu_bmp(sub_help, 4, make_menu_icon(14, teal));
        add_to(sub_help, CMD_HELP, "Help, Shortcuts && Support");
        set_menu_bmp(sub_help, 5, make_menu_icon(15, silver));
        add_sub(hmenu, sub_help, "Studio, Guide && Help");
        set_menu_bmp(hmenu, 9, make_menu_icon(6, silver));
        add_to(hmenu, CMD_EXIT, "Exit Maqam Pulse");
        set_menu_bmp(hmenu, 10, make_menu_icon(7, coral));

        let mut pt: POINT = mem::zeroed();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        STATE.with(|c| {
            if let Some(s) = c.borrow_mut().as_mut() {
                s.menu_open = true;
            }
        });
        let cmd = TrackPopupMenu(hmenu, TPM_RETURNCMD | TPM_NONOTIFY, pt.x, pt.y, 0, hwnd, ptr::null());
        STATE.with(|c| {
            if let Some(s) = c.borrow_mut().as_mut() {
                s.menu_open = false;
            }
        });
        let _ = DestroyMenu(hmenu);
        for bmp in icons {
            let _ = DeleteObject(bmp);
        }

        if cmd == CMD_EXIT {
            let _ = DestroyWindow(hwnd);
            return;
        }
        if cmd == CMD_STUDIO {
            STATE.with(|cell| {
                if let Some(s) = cell.borrow_mut().as_mut() {
                    capture_current_pos(hwnd, s);
                    s.pinned_expanded = true;
                    s.expanded = true;
                    s.show_onboarding = false;
                    s.edit_mode = false;
                    s.active_view = ActiveView::Themes;
                    apply_window_geometry(hwnd, s);
                }
            });
            let _ = InvalidateRect(hwnd, ptr::null(), 0);
            return;
        }
        if cmd == CMD_MCP_SETUP {
            open_studio_native(hwnd, "mcp");
            return;
        }
        if cmd == CMD_CLOUD_APP {
            let url = cloud_sign_in_url();
            open_url_native(hwnd, &url);
            return;
        }
        if cmd == CMD_HELP {
            open_studio_native(hwnd, "help");
            return;
        }
        if cmd == CMD_CHECK_UPDATE {
            run_1click_updater(hwnd);
            return;
        }
        if cmd == CMD_OPEN_AUDIO_CACHE {
            open_audio_cache_dir(hwnd);
            return;
        }
        if cmd == CMD_OPEN_MOODFORM {
            open_url_native(hwnd, "https://www.youtube.com/@MOODFORMsound");
            return;
        }
        if cmd == CMD_OPEN_MARKET {
            open_url_native(hwnd, "https://maqam-pulse-relay.safy-eg.workers.dev/market");
            return;
        }
        if cmd == CMD_OPEN_WEB_MARKET {
            open_url_native(hwnd, "https://maqam-pulse-relay.safy-eg.workers.dev/market");
            return;
        }
        if cmd == CMD_TOGGLE_WIDE {
            STATE.with(|cell| {
                if let Some(s) = cell.borrow_mut().as_mut() {
                    capture_current_pos(hwnd, s);
                    s.pinned_expanded = true;
                    s.expanded = true;
                    s.wide_deck = !s.wide_deck;
                    save_layout_blocks(&s.blocks, s.wide_deck);
                    apply_window_geometry(hwnd, s);
                }
            });
            let _ = InvalidateRect(hwnd, ptr::null(), 0);
            return;
        }
        if cmd == CMD_EDIT_LAYOUT {
            STATE.with(|cell| {
                if let Some(s) = cell.borrow_mut().as_mut() {
                    capture_current_pos(hwnd, s);
                    s.pinned_expanded = true;
                    s.expanded = true;
                    s.show_onboarding = false;
                    s.active_view = ActiveView::Pulse;
                    s.edit_mode = !s.edit_mode;
                    s.dragging_block = None;
                    if !s.edit_mode {
                        save_layout_blocks(&s.blocks, s.wide_deck);
                    }
                    apply_window_geometry(hwnd, s);
                }
            });
            let _ = InvalidateRect(hwnd, ptr::null(), 0);
            return;
        }

        let mut need_geom = false;
        let mut need_paint = false;
        STATE.with(|cell| {
            if let Some(s) = cell.borrow_mut().as_mut() {
                match cmd {
                    CMD_PIN => {
                        capture_current_pos(hwnd, s);
                        s.pinned_expanded = !s.pinned_expanded;
                        s.expanded = s.pinned_expanded;
                        need_geom = true;
                        need_paint = true;
                    }
                    CMD_FOCUS => {
                        s.toggle_pomodoro();
                        need_paint = true;
                    }
                    CMD_AUDIO => {
                        s.toggle_audio();
                        need_paint = true;
                    }
                    CMD_BIO_MUSIC => {
                        s.toggle_bio_music();
                        need_paint = true;
                    }
                    CMD_SRC_SEQ => {
                        s.start_flow_sequencer();
                        need_paint = true;
                    }
                    CMD_SRC_BROWN => {
                        s.set_source(SoundscapePreset::BrownNoise);
                        need_paint = true;
                    }
                    CMD_SRC_PINK => {
                        s.set_source(SoundscapePreset::PinkNoise);
                        need_paint = true;
                    }
                    CMD_VOL_20 => {
                        s.player.set_volume(0.20);
                        need_paint = true;
                    }
                    CMD_VOL_40 => {
                        s.player.set_volume(0.40);
                        need_paint = true;
                    }
                    CMD_VOL_60 => {
                        s.player.set_volume(0.60);
                        need_paint = true;
                    }
                    CMD_VOL_80 => {
                        s.player.set_volume(0.80);
                        need_paint = true;
                    }
                    CMD_VOL_100 => {
                        s.player.set_volume(1.00);
                        need_paint = true;
                    }
                    CMD_THEME_NILE => { s.set_theme("nile-dusk"); apply_dwm_luxury_surface(hwnd, &s.theme); need_paint = true; }
                    CMD_THEME_SIWA => { s.set_theme("siwa-linen"); apply_dwm_luxury_surface(hwnd, &s.theme); need_paint = true; }
                    CMD_THEME_WASHI => { s.set_theme("washi-dark"); apply_dwm_luxury_surface(hwnd, &s.theme); need_paint = true; }
                    CMD_THEME_CAIRO => { s.set_theme("cairo-sand"); apply_dwm_luxury_surface(hwnd, &s.theme); need_paint = true; }
                    CMD_PERSONA_EG => { s.set_persona("egyptian-zen"); need_paint = true; }
                    CMD_PERSONA_KYOTO => { s.set_persona("kyoto-calm"); need_paint = true; }
                    CMD_PERSONA_DATA => { s.set_persona("pure-data"); need_paint = true; }
                    CMD_WANIS_CARD => {
                        record_ui_interaction("ui_wanis_card");
                        let diag = device_graph::full_diagnostic();
                        let card = device_graph::format_wanis_companion_card(&diag);
                        let copied = copy_text_to_clipboard(hwnd, &card);
                        s.status_text = if copied {
                            "تم نسخ كارت ونيس! ابعته على واتساب".to_string()
                        } else {
                            "تعذر النسخ — جرّب تاني".to_string()
                        };
                        need_paint = true;
                    }
                    CMD_NET_RESCUE => {
                        record_ui_interaction("ui_net_rescue");
                        let nd = device_graph::network_doctor();
                        let msg = format!(
                            "Maqam Pulse — تشخيص الشبكة (ونيس)\n{}\nالحل الأبسط: {}\n[{}]",
                            nd.diagnosis_ar, nd.simplest_fix_ar, nd.rescue_code
                        );
                        let _ = copy_text_to_clipboard(hwnd, &msg);
                        s.status_text = format!("{} (تم النسخ)", nd.diagnosis_ar);
                        need_paint = true;
                    }
                    CMD_GUIDE => {
                        capture_current_pos(hwnd, s);
                        s.pinned_expanded = true;
                        s.expanded = true;
                        s.show_onboarding = !s.show_onboarding;
                        if !s.show_onboarding {
                            mark_onboarded();
                        }
                        need_geom = true;
                        need_paint = true;
                    }
                    _ => {}
                }
                if need_geom {
                    apply_window_geometry(hwnd, s);
                }
                if need_paint {
                    sync_quiet_fade(hwnd, s);
                }
            }
        });
        if need_paint {
            let _ = InvalidateRect(hwnd, ptr::null(), 0);
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        paint(hwnd, s);
                    }
                });
                0
            }
            WM_TIMER => {
                if w_param == TIMER_EXIT {
                    let _ = DestroyWindow(hwnd);
                    return 0;
                }
                if w_param == TIMER_TICK {
                    let should_redraw = STATE.with(|cell| {
                        cell.borrow_mut()
                            .as_mut()
                            .map(|s| {
                                s.external_media = detect_external_media();
                                let dirty = s.refresh_tick(Instant::now());
                                sync_quiet_fade(hwnd, s);
                                dirty
                            })
                            .unwrap_or(false)
                    });
                    if should_redraw {
                        let _ = InvalidateRect(hwnd, ptr::null(), 0);
                    }
                }
                if w_param == TIMER_SPECTRUM {
                    let peak = f32::from_bits(LIVE_AUDIO_PEAK.load(std::sync::atomic::Ordering::Relaxed));
                    let should_redraw = STATE.with(|cell| {
                        cell.borrow_mut()
                            .as_mut()
                            .map(|s| {
                                if !s.expanded || (!s.wide_deck && s.active_view != ActiveView::Sound) {
                                    return false;
                                }
                                let active_energy = if peak >= 0.004 {
                                    (peak * 1.45).clamp(0.0, 1.0)
                                } else if s.audio_enabled {
                                    (s.player.volume() * 0.45).clamp(0.08, 0.85)
                                } else {
                                    0.0
                                };
                                let mut any_changed = false;
                                s.spectrum_phase += 0.24;
                                for i in 0..16 {
                                    let target = if active_energy > 0.003 {
                                        let fi = i as f32;
                                        let shape = 0.55 + 0.45 * ((s.spectrum_phase * (0.7 + fi * 0.13) + fi * 0.65).sin()).abs();
                                        let bell = 1.0 - ((fi - 6.5).abs() / 12.0).min(0.55);
                                        (active_energy * shape * bell).clamp(0.04, 1.0)
                                    } else {
                                        0.0
                                    };
                                    let prev = s.spectrum_bars[i];
                                    let next = if target > prev {
                                        prev + (target - prev) * 0.45
                                    } else {
                                        (prev - 0.07).max(target)
                                    };
                                    if (next - prev).abs() > 0.008 {
                                        any_changed = true;
                                    }
                                    s.spectrum_bars[i] = next;
                                    let pk_prev = s.spectrum_peaks[i];
                                    let pk_next = if next >= pk_prev { next } else { (pk_prev - 0.025).max(0.0) };
                                    if (pk_next - pk_prev).abs() > 0.008 {
                                        any_changed = true;
                                    }
                                    s.spectrum_peaks[i] = pk_next;
                                }
                                any_changed
                            })
                            .unwrap_or(false)
                    });
                    if should_redraw {
                        let _ = InvalidateRect(hwnd, ptr::null(), 0);
                    }
                }
                0
            }
            WM_LBUTTONDOWN => {
                let x = (l_param & 0xFFFF) as i16 as i32;
                let y = ((l_param >> 16) & 0xFFFF) as i16 as i32;
                let (w, _h) = STATE.with(|c| c.borrow().as_ref().map(current_window_dims).unwrap_or((CALM_W, CALM_H)));
                let is_close_x = STATE.with(|c| {
                    c.borrow().as_ref().map(|s| s.expanded && x >= w - 30 && y <= 34).unwrap_or(false)
                });
                if is_close_x {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    return 0;
                }
                // Check if clicking interactive controls (top-right buttons, bottom tabs, Sound/Themes view, or Edit Mode drag!)
                let mut handled_interactive = false;
                let mut need_geom = false;
                let mut need_paint = false;
                STATE.with(|c| {
                    if let Some(s) = c.borrow_mut().as_mut() {
                        if !s.expanded {
                            return;
                        }
                        let main_x0 = if s.wide_deck { 324 } else { 14 };
                        let main_x1 = w - 14;
                        // Top-right buttons
                        if y <= 34 && x >= w - 160 {
                            handled_interactive = true;
                            if s.edit_mode {
                                if x >= w - 158 && x <= w - 90 {
                                    // + Block: add next missing block
                                    if let Some(missing) = WidgetBlock::all().into_iter().find(|b| !s.blocks.contains(b)) {
                                        s.blocks.push(missing);
                                        save_layout_blocks(&s.blocks, s.wide_deck);
                                        s.status_text = format!("Added: {}", missing.label());
                                    } else {
                                        s.status_text = "All blocks already added ✓".to_string();
                                    }
                                    need_paint = true;
                                } else if x >= w - 88 && x < w - 30 {
                                    s.edit_mode = false;
                                    s.dragging_block = None;
                                    save_layout_blocks(&s.blocks, s.wide_deck);
                                    s.status_text = "Layout saved & locked ✓".to_string();
                                    need_paint = true;
                                }
                            } else if x >= w - 88 && x <= w - 58 {
                                s.edit_mode = true;
                                s.show_onboarding = false;
                                s.active_view = ActiveView::Pulse;
                                s.pinned_expanded = true;
                                s.status_text = "Edit Mode — Drag blocks ↑↓".to_string();
                                need_paint = true;
                            } else if x >= w - 58 && x < w - 30 {
                                capture_current_pos(hwnd, s);
                                s.wide_deck = !s.wide_deck;
                                s.pinned_expanded = true;
                                save_layout_blocks(&s.blocks, s.wide_deck);
                                need_geom = true;
                                need_paint = true;
                            }
                            return;
                        }
                        // Edit Mode: Drag & Drop or Remove (x) on blocks
                        if s.edit_mode && x >= main_x0 && x <= main_x1 && (46..EXPANDED_H - 48).contains(&y) {
                            handled_interactive = true;
                            let idx = ((y - 48) / 50).max(0) as usize;
                            if idx < s.blocks.len() && idx < 4 {
                                if x >= main_x1 - 34 {
                                    if s.blocks.len() > 1 {
                                        s.blocks.remove(idx);
                                        save_layout_blocks(&s.blocks, s.wide_deck);
                                        need_paint = true;
                                    }
                                } else {
                                    s.dragging_block = Some(idx);
                                    need_paint = true;
                                }
                            }
                            return;
                        }
                        // Interactive regions (don't hijack into window drag)
                        let in_sound_wing = s.wide_deck && x <= 312 && (44..EXPANDED_H - 12).contains(&y);
                        let in_interactive_view = s.active_view == ActiveView::Sound
                            || s.active_view == ActiveView::Themes
                            || s.active_view == ActiveView::Guide
                            || s.show_onboarding;
                        if y >= EXPANDED_H - 48 || in_sound_wing || (in_interactive_view && y >= 44) {
                            handled_interactive = true;
                        }
                    }
                });
                if need_geom {
                    STATE.with(|c| {
                        if let Some(s) = c.borrow_mut().as_mut() {
                            apply_window_geometry(hwnd, s);
                        }
                    });
                }
                if need_paint {
                    let _ = InvalidateRect(hwnd, ptr::null(), 0);
                }
                if !handled_interactive {
                    let _ = ReleaseCapture();
                    let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
                    STATE.with(|c| {
                        if let Some(s) = c.borrow_mut().as_mut() {
                            capture_current_pos(hwnd, s);
                        }
                    });
                }
                0
            }
            WM_LBUTTONUP => {
                let x = (l_param & 0xFFFF) as i16 as i32;
                let y = ((l_param >> 16) & 0xFFFF) as i16 as i32;
                let (w, _h) = STATE.with(|c| c.borrow().as_ref().map(current_window_dims).unwrap_or((CALM_W, CALM_H)));
                let mut changed = false;
                let mut open_url: Option<String> = None;
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        if !s.expanded {
                            return;
                        }
                        if s.dragging_block.is_some() {
                            s.dragging_block = None;
                            save_layout_blocks(&s.blocks, s.wide_deck);
                            changed = true;
                            return;
                        }
                        let main_x0 = if s.wide_deck { 324 } else { 14 };
                        let main_x1 = w - 14;

                        // Helper: handle click inside Neuro-Calm Sound Sanctuary [lx0..lx1]
                        let handle_sound_click = |s: &mut OverlayState, lx0: i32, lx1: i32, cx: i32, cy: i32, open_url: &mut Option<String>| -> bool {
                            let lw = lx1 - lx0;
                            // 1. Play/Pause Circular Orb (left) OR Prev/Next Transport (top-right)
                            if (48..=88).contains(&cy) {
                                if cx <= lx0 + 48 {
                                    if !s.audio_enabled && s.external_media.is_some() {
                                        send_media_key(VK_MEDIA_PLAY_PAUSE);
                                    } else if s.audio_enabled {
                                        s.audio_enabled = false;
                                        s.player.stop();
                                    } else {
                                        s.play_playlist_track(s.active_track_idx);
                                    }
                                    return true;
                                }
                                if cx >= lx1 - 46 && cx < lx1 - 24 {
                                    if !s.audio_enabled && s.external_media.is_some() {
                                        send_media_key(VK_MEDIA_PREV_TRACK);
                                    } else {
                                        let len = list_cached_flow_wavs().len().max(1);
                                        s.play_playlist_track((s.active_track_idx + len - 1) % len);
                                    }
                                    return true;
                                }
                                if cx >= lx1 - 24 {
                                    if !s.audio_enabled && s.external_media.is_some() {
                                        send_media_key(VK_MEDIA_NEXT_TRACK);
                                    } else {
                                        s.play_playlist_track(s.active_track_idx + 1);
                                    }
                                    return true;
                                }
                            }
                            // 2. Rounded Volume Scrubber (y = 120..140)
                            if (120..=140).contains(&cy) && cx >= lx0 + 48 {
                                let tr_x1 = lx0 + 52;
                                let tr_x2 = lx1 - 36;
                                let ratio = ((cx - tr_x1) as f32 / ((tr_x2 - tr_x1).max(1) as f32)).clamp(0.05, 1.0);
                                s.player.set_volume(ratio);
                                return true;
                            }
                            // 3. Segmented Capsule (y = 141..166)
                            if (141..=166).contains(&cy) {
                                let third = (lw - 6) / 3;
                                if cx < lx0 + 3 + third {
                                    s.play_playlist_track(s.active_track_idx);
                                } else if cx < lx0 + 3 + third * 2 {
                                    s.set_source(SoundscapePreset::BrownNoise);
                                } else {
                                    s.set_source(SoundscapePreset::PinkNoise);
                                }
                                return true;
                            }
                            // 4. Playlist / Market / Studio ↗ header bar (y = 167..184)
                            if (167..=184).contains(&cy) {
                                if cx >= lx1 - 76 {
                                    *open_url = Some("https://maqam-pulse-relay.safy-eg.workers.dev/market".to_string());
                                } else if cx < lx0 + 96 {
                                    s.sound_list_mode = 0;
                                } else {
                                    s.sound_list_mode = 1;
                                }
                                return true;
                            }
                            // 5. Playlist Track Selector OR Curated Market Rows (y = 185..260)
                            if (185..=260).contains(&cy) {
                                if s.sound_list_mode == 0 {
                                    let idx = ((cy - 186) / 24).max(0) as usize;
                                    let count = list_cached_flow_wavs().len();
                                    if idx < count {
                                        s.play_playlist_track(idx);
                                        return true;
                                    }
                                } else {
                                    let idx = ((cy - 186) / 35).max(0) as usize;
                                    let item = s.market_items.lock().ok().and_then(|g| g.get(idx).cloned());
                                    if let Some(it) = item {
                                        if it.source == "local" {
                                            s.play_playlist_track(0);
                                        } else {
                                            *open_url = Some(it.url);
                                        }
                                        return true;
                                    }
                                }
                            }
                            false
                        };

                        if s.wide_deck && x <= 312 && (44..EXPANDED_H - 12).contains(&y) {
                            if handle_sound_click(s, 14, 308, x, y, &mut open_url) {
                                changed = true;
                            }
                            return;
                        }

                        if s.active_view == ActiveView::Guide || s.show_onboarding {
                            let split = main_x0 + (main_x1 - main_x0) * 62 / 100;
                            if (114..=176).contains(&y) || (y >= EXPANDED_H - 48 && x >= main_x0 && x < split) {
                                open_url = Some(cloud_sign_in_url());
                            } else if y >= EXPANDED_H - 48 && x >= split {
                                mark_onboarded();
                                s.show_onboarding = false;
                                s.active_view = ActiveView::Pulse;
                                changed = true;
                            }
                            return;
                        }

                        if y >= EXPANDED_H - 48 && x >= main_x0 {
                            let rel = x - main_x0;
                            if s.wide_deck {
                                let bw = (main_x1 - main_x0 - 18) / 4;
                                if rel < bw + 3 {
                                    s.active_view = ActiveView::Pulse;
                                    s.show_onboarding = false;
                                } else if rel < (bw + 6) * 2 {
                                    s.active_view = ActiveView::Themes;
                                    s.edit_mode = false;
                                } else if rel < (bw + 6) * 3 {
                                    s.toggle_pomodoro();
                                } else {
                                    s.active_view = ActiveView::Guide;
                                    s.show_onboarding = true;
                                    s.edit_mode = false;
                                }
                                changed = true;
                                return;
                            }
                            let bw = (main_x1 - main_x0 - 24) / 5;
                            if rel < bw + 3 {
                                s.active_view = ActiveView::Pulse;
                                s.show_onboarding = false;
                                changed = true;
                            } else if rel < (bw + 6) * 2 {
                                s.active_view = ActiveView::Sound;
                                s.edit_mode = false;
                                changed = true;
                            } else if rel < (bw + 6) * 3 {
                                s.active_view = ActiveView::Themes;
                                s.edit_mode = false;
                                changed = true;
                            } else if rel < (bw + 6) * 4 {
                                s.toggle_pomodoro();
                                changed = true;
                            } else {
                                s.active_view = ActiveView::Guide;
                                s.show_onboarding = true;
                                s.edit_mode = false;
                                changed = true;
                            }
                            return;
                        }

                        if s.active_view == ActiveView::Sound && !s.wide_deck && y >= 44 {
                            if handle_sound_click(s, main_x0, main_x1, x, y, &mut open_url) {
                                changed = true;
                            }
                            return;
                        }

                        if s.active_view == ActiveView::Themes && (48..=240).contains(&y) && x >= main_x0 {
                            let mid_x = (main_x0 + main_x1) / 2;
                            let col = if x < mid_x { 0 } else { 1 };
                            let row = if y < 142 { 0 } else { 1 };
                            let tid = match (row, col) {
                                (0, 0) => "nile-dusk",
                                (0, 1) => "siwa-linen",
                                (1, 0) => "washi-dark",
                                _ => "cairo-sand",
                            };
                            s.set_theme(tid);
                            apply_dwm_luxury_surface(hwnd, &s.theme);
                            changed = true;
                        }
                    }
                });
                if let Some(u) = open_url {
                    open_url_native(hwnd, &u);
                }
                if changed {
                    let _ = InvalidateRect(hwnd, ptr::null(), 0);
                }
                0
            }
            WM_MOUSEWHEEL => {
                let delta = ((w_param >> 16) as u16) as i16;
                let step = if delta > 0 { 0.05 } else { -0.05 };
                let mut repaint = false;
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        if s.audio_enabled {
                            s.adjust_volume(step);
                            repaint = true;
                        }
                    }
                });
                if repaint {
                    let _ = InvalidateRect(hwnd, ptr::null(), 0);
                }
                0
            }
            WM_MOUSEMOVE => {
                let y = ((l_param >> 16) & 0xFFFF) as i16 as i32;
                let mut need_repaint = false;
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        if let Some(from) = s.dragging_block {
                            if s.edit_mode && !s.blocks.is_empty() {
                                let max_idx = s.blocks.len().min(4) - 1;
                                let to = (((y - 48) / 50).clamp(0, max_idx as i32)) as usize;
                                if to != from {
                                    s.blocks.swap(from, to);
                                    s.dragging_block = Some(to);
                                    need_repaint = true;
                                }
                            }
                            return;
                        }
                        if !s.tracking_mouse {
                            let mut tme = TRACKMOUSEEVENT {
                                cb_size: mem::size_of::<TRACKMOUSEEVENT>() as u32,
                                dw_flags: TME_LEAVE,
                                hwnd_track: hwnd,
                                dw_hover_time: 0,
                            };
                            let _ = TrackMouseEvent(&mut tme);
                            s.tracking_mouse = true;
                        }
                        if !s.expanded {
                            capture_current_pos(hwnd, s);
                            s.expanded = true;
                            sync_quiet_fade(hwnd, s);
                            apply_window_geometry(hwnd, s);
                            need_repaint = true;
                        }
                    }
                });
                if need_repaint {
                    let _ = InvalidateRect(hwnd, ptr::null(), 0);
                }
                0
            }
            WM_MOUSELEAVE => {
                let mut need_resize = false;
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        s.tracking_mouse = false;
                        if s.expanded && !s.pinned_expanded && !s.menu_open {
                            capture_current_pos(hwnd, s);
                            s.expanded = false;
                            apply_window_geometry(hwnd, s);
                            need_resize = true;
                        }
                    }
                });
                if need_resize {
                    let _ = InvalidateRect(hwnd, ptr::null(), 0);
                }
                0
            }
            WM_HOTKEY if w_param as i32 == HOTKEY_TOGGLE => {
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        capture_current_pos(hwnd, s);
                        s.pinned_expanded = !s.pinned_expanded;
                        s.expanded = s.pinned_expanded;
                        sync_quiet_fade(hwnd, s);
                        apply_window_geometry(hwnd, s);
                    }
                });
                let _ = InvalidateRect(hwnd, ptr::null(), 0);
                0
            }
            WM_HOTKEY if w_param as i32 == HOTKEY_POMODORO => {
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        s.toggle_pomodoro();
                    }
                });
                let _ = InvalidateRect(hwnd, ptr::null(), 0);
                0
            }
            WM_RBUTTONUP => {
                show_context_menu(hwnd);
                0
            }
            WM_TRAYICON => {
                let ev = (l_param & 0xFFFF) as u32;
                if ev == WM_RBUTTONUP {
                    show_context_menu(hwnd);
                } else if ev == WM_LBUTTONUP {
                    let was_hidden = IsWindowVisible(hwnd) == 0;
                    if was_hidden {
                        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
                    }
                    STATE.with(|cell| {
                        if let Some(s) = cell.borrow_mut().as_mut() {
                            capture_current_pos(hwnd, s);
                            if was_hidden {
                                s.pinned_expanded = true;
                                s.expanded = true;
                            } else {
                                s.pinned_expanded = !s.pinned_expanded;
                                s.expanded = s.pinned_expanded;
                            }
                            sync_quiet_fade(hwnd, s);
                            apply_window_geometry(hwnd, s);
                        }
                    });
                    let _ = SetForegroundWindow(hwnd);
                    let _ = InvalidateRect(hwnd, ptr::null(), 0);
                }
                0
            }
            WM_KEYDOWN if w_param == VK_ESCAPE => {
                let _ = DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                remove_tray_icon(hwnd);
                let _ = KillTimer(hwnd, TIMER_TICK);
                let _ = KillTimer(hwnd, TIMER_EXIT);
                let _ = UnregisterHotKey(hwnd, HOTKEY_TOGGLE);
                let _ = UnregisterHotKey(hwnd, HOTKEY_POMODORO);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, w_param, l_param),
        }
    }

    pub fn run(
        persona: PersonaPack,
        theme: ThemePack,
        soundscape: SoundscapePreset,
        start_focus: bool,
        audio_enabled: bool,
        start_pinned: bool,
        duration_secs: Option<u64>,
    ) {
        cleanup_old_shadow_binary();
        spawn_wasapi_peak_thread();
        let opacity = theme.opacity;
        STATE.with(|cell| {
            *cell.borrow_mut() = Some(OverlayState::new(
                persona,
                theme,
                soundscape,
                start_focus,
                audio_enabled,
                start_pinned,
            ));
        });

        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let hinst = GetModuleHandleW(ptr::null());
            let class_name = to_wide("ZenPulseOverlayClass");
            let wc = WNDCLASSW {
                style: 0,
                lpfn_wnd_proc: Some(wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: load_app_icon(),
                h_cursor: LoadCursorW(ptr::null_mut(), 32512 as *const u16),
                hbr_background: ptr::null_mut(),
                lpsz_menu_name: ptr::null(),
                lpsz_class_name: class_name.as_ptr(),
            };
            let _ = RegisterClassW(&wc);

            let title = to_wide("Zen Pulse");
            let (init_w, init_h) = if start_pinned {
                (EXPANDED_W, EXPANDED_H)
            } else {
                (CALM_W, CALM_H)
            };
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                0,
                0,
                init_w,
                init_h,
                ptr::null_mut(),
                ptr::null_mut(),
                hinst,
                ptr::null_mut(),
            );
            if hwnd.is_null() {
                return;
            }

            let _ = SetLayeredWindowAttributes(hwnd, 0, opacity, LWA_ALPHA);
            add_tray_icon(hwnd);
            STATE.with(|c| {
                if let Some(s) = c.borrow_mut().as_mut() {
                    apply_window_geometry(hwnd, s);
                    let (w, h) = current_window_dims(s);
                    log_line(&format!(
                        "overlay_started pid={} hwnd={:?} pos=({},{}) size={}x{} expanded={} wide={}",
                        std::process::id(),
                        hwnd,
                        s.pos_x,
                        s.pos_y,
                        w,
                        h,
                        s.expanded,
                        s.wide_deck
                    ));
                }
            });
            let _ = RegisterHotKey(hwnd, HOTKEY_TOGGLE, MOD_CONTROL | MOD_ALT, 'Z' as u32);
            let _ = RegisterHotKey(hwnd, HOTKEY_POMODORO, MOD_CONTROL | MOD_ALT, 'P' as u32);
            let _ = SetTimer(hwnd, TIMER_TICK, 1500, ptr::null_mut());
            let _ = SetTimer(hwnd, TIMER_SPECTRUM, 75, ptr::null_mut());
            if let Some(secs) = duration_secs {
                let ms = Duration::from_secs(secs).as_millis().min(u32::MAX as u128) as u32;
                let _ = SetTimer(hwnd, TIMER_EXIT, ms.max(100), ptr::null_mut());
            }

            let mut msg: MSG = mem::zeroed();
            while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
                let _ = TranslateMessage(&msg);
                let _ = DispatchMessageW(&msg);
            }
        }

        STATE.with(|cell| {
            if let Some(mut s) = cell.borrow_mut().take() {
                s.player.stop();
            }
        });
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::win32_overlay;
    use std::fs;

    #[test]
    fn embedded_studio_extracts_cleanly() {
        let path = win32_overlay::ensure_studio_html();
        assert!(path.is_file(), "studio.html must exist at {:?}", path);
        let html = fs::read_to_string(&path).expect("readable studio.html");
        assert!(html.contains("id=\"mcp\""));
        assert!(html.contains("id=\"help\""));
        assert!(html.contains("Nile Dusk"));
    }
}
