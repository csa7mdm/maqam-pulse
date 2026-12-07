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
use focus_audio::{bio_music_bpm, PomodoroPhase, PomodoroTimer, SoundscapePlayer};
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
    const DT_RTLREADING: u32 = 0x0002_0000;
    const FW_SEMIBOLD: i32 = 600;
    const FW_NORMAL: i32 = 400;
    const DEFAULT_CHARSET: u32 = 1;
    const CLEARTYPE_QUALITY: u32 = 5;

    const CALM_W: i32 = 292;
    const CALM_H: i32 = 44;
    const EXPANDED_W: i32 = 368;
    const EXPANDED_H: i32 = 296;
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

    fn run_1click_updater(hwnd: HWND) {
        record_ui_interaction("ui_check_update");
        STATE.with(|cell| {
            if let Some(s) = cell.borrow_mut().as_mut() {
                s.status_text = "جاري فحص التحديثات (v1.5.0)...".to_string();
            }
        });
        unsafe {
            let _ = InvalidateRect(hwnd, ptr::null(), 0);
        }
        let script = r#"
$ErrorActionPreference='Stop'
Add-Type -AssemblyName PresentationFramework
try {
  $cur='v1.5.0'
  $rel=Invoke-RestMethod -Uri 'https://api.github.com/repos/csa7mdm/maqam-pulse/releases/latest' -Headers @{'User-Agent'='MaqamPulse-Updater/1.5'} -TimeoutSec 15
  $curVer = [version]($cur.TrimStart('v'))
  $relVer = [version]($rel.tag_name.TrimStart('v'))
  if ($relVer -le $curVer) {
    [System.Windows.MessageBox]::Show("You are already on the latest Maqam Pulse ($cur)!", "Maqam Pulse Updater", 'OK', 'Information') | Out-Null
    exit 0
  }
  $ans = [System.Windows.MessageBox]::Show("New version $($rel.tag_name) is available (current: $cur). Download and install now?", "Maqam Pulse Updater", 'YesNo', 'Question')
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
  $dst = Join-Path $env:LOCALAPPDATA 'ZenPulse\zen-pulse.exe'
  Get-Process -Name 'zen-pulse' -ErrorAction SilentlyContinue | Stop-Process -Force
  Start-Sleep -Milliseconds 450
  Copy-Item $newExe.FullName $dst -Force
  Start-Process -FilePath $dst
} catch {
  [System.Windows.MessageBox]::Show("Could not check updates right now:`n$($_.Exception.Message)`n`nCurrent version: v1.5.0", "Maqam Pulse Updater", 'OK', 'Warning') | Out-Null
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
            let first_run = !first_run_marker_path().exists();
            let open_pinned = start_pinned || first_run;
            let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
            let init_w = if open_pinned { EXPANDED_W } else { CALM_W };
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
            let wavs = list_cached_flow_wavs();
            let vol = self.player.volume().clamp(0.10, 1.0);
            if !wavs.is_empty() {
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

    unsafe fn apply_window_geometry(hwnd: HWND, s: &mut OverlayState) {
        let (w, h) = if s.expanded {
            (EXPANDED_W, EXPANDED_H)
        } else {
            (CALM_W, CALM_H)
        };
        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let x = s.pos_x.min(screen_w - w - 8).max(8);
        let y = s.pos_y.max(8);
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

        let (w, h) = if s.expanded {
            (EXPANDED_W, EXPANDED_H)
        } else {
            (CALM_W, CALM_H)
        };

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
            right: if s.expanded { w - 34 } else { w - 16 },
            bottom: 35,
        };
        let head_w = to_wide(&headline);
        let align = if s.persona.rtl && !s.status_text.is_empty() {
            DT_SINGLELINE | DT_VCENTER | DT_RIGHT | DT_RTLREADING
        } else {
            DT_SINGLELINE | DT_VCENTER | DT_LEFT
        };
        let _ = DrawTextW(hdc, head_w.as_ptr(), -1, &mut head_rc, align);

        // Visible OS-standard Close (×) button on top-right when expanded
        if s.expanded {
            let mut xrc = RECT { left: w - 28, top: 10, right: w - 8, bottom: 32 };
            let _ = SetTextColor(hdc, muted);
            let xw = to_wide("×");
            let _ = DrawTextW(hdc, xw.as_ptr(), -1, &mut xrc, DT_SINGLELINE | DT_VCENTER | DT_CENTER);
        }

        if s.expanded {
            SelectObject(hdc, font_sub);

            if s.show_onboarding {
                // Habitable Warm Zen 3-Card Visual Guide (Miller's Law + Direct Sign In CTA)
                let cards: [(&str, &str, &str, bool); 3] = [
                    ("1", "Glance & Right-Click Anywhere", "Drag top bar to move · Right-click for themes & care", false),
                    ("2", "Sign In & Sync Phone / AI", "Monitor PC on mobile + ask Claude & ChatGPT live", true),
                    ("3", "Bio-Music, Focus & Wi-Fi Rescue", "Tap [Sound] for Maqam Pulse Music synced to PC load", false),
                ];
                let card_ys = [(48, 106), (114, 176), (184, 242)];
                for (i, (num, title, desc, highlight)) in cards.iter().enumerate() {
                    let (y1, y2) = card_ys[i];
                    let card_border = if *highlight { accent } else { border };
                    let b_card = CreateSolidBrush(surface);
                    let p_card = CreatePen(PS_SOLID, 1, card_border);
                    let ob = SelectObject(hdc, b_card);
                    let op = SelectObject(hdc, p_card);
                    let _ = RoundRect(hdc, 14, y1, w - 14, y2, 12, 12);
                    SelectObject(hdc, ob);
                    SelectObject(hdc, op);
                    let _ = DeleteObject(b_card);
                    let _ = DeleteObject(p_card);

                    // Number badge circle
                    let cy = (y1 + y2) / 2;
                    let b_num = CreateSolidBrush(if *highlight { accent } else { bg });
                    let p_num = CreatePen(PS_SOLID, 1, accent);
                    let obn = SelectObject(hdc, b_num);
                    let opn = SelectObject(hdc, p_num);
                    let _ = Ellipse(hdc, 24, cy - 12, 48, cy + 12);
                    SelectObject(hdc, obn);
                    SelectObject(hdc, opn);
                    let _ = DeleteObject(b_num);
                    let _ = DeleteObject(p_num);

                    SelectObject(hdc, font_main);
                    let _ = SetTextColor(hdc, if *highlight { bg } else { accent });
                    let mut r_num = RECT { left: 24, top: cy - 12, right: 48, bottom: cy + 12 };
                    let nw = to_wide(num);
                    let _ = DrawTextW(hdc, nw.as_ptr(), -1, &mut r_num, DT_SINGLELINE | DT_VCENTER | DT_CENTER);

                    // Card title + description
                    let _ = SetTextColor(hdc, if *highlight { accent } else { fg });
                    let mut r_t = RECT { left: 58, top: y1 + 8, right: w - 20, bottom: y1 + 28 };
                    let tw = to_wide(title);
                    let _ = DrawTextW(hdc, tw.as_ptr(), -1, &mut r_t, DT_SINGLELINE | DT_LEFT);

                    SelectObject(hdc, font_sub);
                    let _ = SetTextColor(hdc, muted);
                    let mut r_d = RECT { left: 58, top: y1 + 30, right: w - 20, bottom: y2 - 6 };
                    let dw = to_wide(desc);
                    let _ = DrawTextW(hdc, dw.as_ptr(), -1, &mut r_d, DT_SINGLELINE | DT_LEFT);
                }
            } else {
                // 2-Column Stat Tiles
                let b_tile = CreateSolidBrush(surface);
                let p_tile = CreatePen(PS_SOLID, 1, border);
                let ob2 = SelectObject(hdc, b_tile);
                let op2 = SelectObject(hdc, p_tile);
                let _ = RoundRect(hdc, 14, 48, 178, 108, 12, 12);
                let _ = RoundRect(hdc, 188, 48, w - 14, 108, 12, 12);
                SelectObject(hdc, ob2);
                SelectObject(hdc, op2);
                let _ = DeleteObject(b_tile);
                let _ = DeleteObject(p_tile);

                let bat = match s.battery_pct {
                    Some(b) => format!("{:.0}% {}", b, if s.on_ac { "AC" } else { "BAT" }),
                    None => "AC".to_string(),
                };
                let _ = SetTextColor(hdc, fg);
                let mut r_cpu = RECT { left: 22, top: 54, right: 170, bottom: 72 };
                let t_cpu = to_wide(&format!("CPU  {:.1}%  ·  {}", s.cpu_pct, bat));
                let _ = DrawTextW(hdc, t_cpu.as_ptr(), -1, &mut r_cpu, DT_SINGLELINE | DT_LEFT);
                draw_hairline_bar(
                    hdc,
                    RECT { left: 22, top: 76, right: 170, bottom: 80 },
                    s.cpu_pct,
                    bg,
                    accent,
                );
                let _ = SetTextColor(hdc, muted);
                let mut r_net = RECT { left: 22, top: 86, right: 170, bottom: 102 };
                let t_net = to_wide(&s.net_label);
                let _ = DrawTextW(hdc, t_net.as_ptr(), -1, &mut r_net, DT_SINGLELINE | DT_LEFT);

                let _ = SetTextColor(hdc, fg);
                let mut r_ram = RECT { left: 196, top: 54, right: w - 22, bottom: 72 };
                let t_ram = to_wide(&format!("RAM  {:.1}/{:.0}G ({:.0}%)", s.ram_used_gb, s.ram_total_gb, s.ram_pct));
                let _ = DrawTextW(hdc, t_ram.as_ptr(), -1, &mut r_ram, DT_SINGLELINE | DT_LEFT);
                draw_hairline_bar(
                    hdc,
                    RECT { left: 196, top: 76, right: w - 22, bottom: 80 },
                    s.ram_pct,
                    bg,
                    warn_c,
                );
                let _ = SetTextColor(hdc, warn_c);
                let mut r_top = RECT { left: 196, top: 86, right: w - 22, bottom: 102 };
                let t_top = to_wide(&s.top_ram_label);
                let _ = DrawTextW(hdc, t_top.as_ptr(), -1, &mut r_top, DT_SINGLELINE | DT_LEFT);

                // Drives
                let mut y = 118;
                let _ = SetTextColor(hdc, muted);
                for (name, used, total, is_low) in s.drives.iter().take(3) {
                    let pct = (*used / total.max(0.1)) * 100.0;
                    let row = format!("{}  {:.0}/{:.0} GB", name, used, total);
                    let mut rc = RECT { left: 16, top: y, right: 160, bottom: y + 16 };
                    let rw = to_wide(&row);
                    let _ = DrawTextW(hdc, rw.as_ptr(), -1, &mut rc, DT_SINGLELINE | DT_LEFT);
                    let bar_color = if *is_low {
                        s.theme.accent_alert.to_colorref()
                    } else {
                        accent
                    };
                    draw_hairline_bar(
                        hdc,
                        RECT { left: 162, top: y + 6, right: w - 16, bottom: y + 10 },
                        pct,
                        surface,
                        bar_color,
                    );
                    y += 19;
                }

                // Connected Devices
                y += 6;
                let mut summary = format!("Devices ({}):", s.graph.len());
                for (kind, cnt) in s.graph.count_by_kind().iter().take(3) {
                    summary.push_str(&format!("  {} {}", cnt, kind));
                }
                let mut dev_rc = RECT { left: 16, top: y, right: w - 16, bottom: y + 18 };
                let dw = to_wide(&summary);
                let _ = SetTextColor(hdc, fg);
                let _ = DrawTextW(hdc, dw.as_ptr(), -1, &mut dev_rc, DT_SINGLELINE | DT_LEFT);

                let pomo_txt = if s.audio_enabled {
                    let vol_pct = (s.player.volume() * 100.0).round() as u32;
                    match &s.soundscape {
                        SoundscapePreset::FlowSequencer(v) => {
                            format!("Flow Sequencer ({} stems) · Vol {}% (Scroll to adjust)", v.len(), vol_pct)
                        }
                        SoundscapePreset::WavFile(_) => {
                            format!("Flow Music: Zero-Seam Loop · Vol {}% (Scroll)", vol_pct)
                        }
                        SoundscapePreset::BioPerformanceMaqam => {
                            let bpm = bio_music_bpm(s.normalized_load());
                            format!("Bio-Music: {} BPM · Vol {}% (Scroll)", bpm, vol_pct)
                        }
                        _ => format!("Calm Noise ON · Vol {}% (Scroll to adjust)", vol_pct),
                    }
                } else {
                    format!(
                        "Focus: {} ({})  ·  MCP: Ready (R-click to Connect AI)",
                        match s.pomodoro.phase {
                            PomodoroPhase::Idle => "idle",
                            PomodoroPhase::Focus => "active",
                            PomodoroPhase::ShortBreak => "break",
                            PomodoroPhase::Paused => "paused",
                        },
                        s.pomodoro.remaining_mm_ss()
                    )
                };
                let mut prc = RECT { left: 16, top: y + 20, right: w - 16, bottom: y + 36 };
                let pw = to_wide(&pomo_txt);
                let _ = SetTextColor(hdc, muted);
                let _ = DrawTextW(hdc, pw.as_ptr(), -1, &mut prc, DT_SINGLELINE | DT_LEFT);
            }

            // Clickable Rounded Pill Buttons Row (y = 252..282)
            let by1 = EXPANDED_H - 44;
            let by2 = EXPANDED_H - 14;
            if s.show_onboarding {
                draw_pill_btn(
                    hdc,
                    RECT { left: 14, top: by1, right: 230, bottom: by2 },
                    "Sign In / Cloud Hub",
                    surface,
                    accent,
                    accent,
                );
                draw_pill_btn(
                    hdc,
                    RECT { left: 238, top: by1, right: w - 14, bottom: by2 },
                    "Got it",
                    surface,
                    border,
                    fg,
                );
            } else {
            let focus_lbl = if s.pomodoro.phase == PomodoroPhase::Focus { "Pause" } else { "Focus" };
            let audio_lbl = if !s.audio_enabled {
                "Sound"
            } else if matches!(
                s.soundscape,
                SoundscapePreset::FlowSequencer(_) | SoundscapePreset::WavFile(_)
            ) {
                "Flow ON"
            } else if s.soundscape == SoundscapePreset::BioPerformanceMaqam {
                "Pulse ON"
            } else {
                "Brown ON"
            };
            let theme_lbl = match s.theme.id.as_str() {
                "nile-dusk" => "Nile >",
                "siwa-linen" => "Siwa >",
                "washi-dark" => "Washi >",
                _ => "Cairo >",
            };
            let pin_lbl = if s.pinned_expanded { "Pinned" } else { "Pin Open" };
            let guide_lbl = "Guide";

            draw_pill_btn(
                hdc,
                RECT { left: 14, top: by1, right: 76, bottom: by2 },
                focus_lbl,
                surface,
                if s.pomodoro.phase == PomodoroPhase::Focus { accent } else { border },
                accent,
            );
            draw_pill_btn(
                hdc,
                RECT { left: 82, top: by1, right: 154, bottom: by2 },
                audio_lbl,
                surface,
                if s.audio_enabled { accent } else { border },
                fg,
            );
            draw_pill_btn(
                hdc,
                RECT { left: 160, top: by1, right: 222, bottom: by2 },
                theme_lbl,
                surface,
                border,
                fg,
            );
            draw_pill_btn(
                hdc,
                RECT { left: 228, top: by1, right: 296, bottom: by2 },
                pin_lbl,
                surface,
                if s.pinned_expanded { warn_c } else { border },
                if s.pinned_expanded { warn_c } else { fg },
            );
            draw_pill_btn(
                hdc,
                RECT { left: 302, top: by1, right: w - 14, bottom: by2 },
                guide_lbl,
                surface,
                border,
                accent,
            );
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
        add_to(sub_help, CMD_STUDIO, "Open Theme && Charm Studio");
        set_menu_bmp(sub_help, 0, make_menu_icon(3, warm));
        add_to(sub_help, CMD_GUIDE, "Show Quick Guide Inside Card");
        set_menu_bmp(sub_help, 1, make_menu_icon(6, silver));
        add_to(sub_help, CMD_CHECK_UPDATE, "Check for Updates (v1.5.0 · 1-Click SHA256)");
        set_menu_bmp(sub_help, 2, make_menu_icon(14, teal));
        add_to(sub_help, CMD_HELP, "Help, Shortcuts && Support");
        set_menu_bmp(sub_help, 3, make_menu_icon(15, silver));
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
            open_zen_drawer_native(hwnd, "https://maqam-pulse-relay.safy-eg.workers.dev/market?drawer=1&tab=theme");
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
            open_zen_drawer_native(hwnd, "https://maqam-pulse-relay.safy-eg.workers.dev/market?drawer=1");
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
                0
            }
            WM_LBUTTONDOWN => {
                let x = (l_param & 0xFFFF) as i16 as i32;
                let y = ((l_param >> 16) & 0xFFFF) as i16 as i32;
                let is_close_x = STATE.with(|c| {
                    c.borrow()
                        .as_ref()
                        .map(|s| s.expanded && x >= EXPANDED_W - 32 && y <= 34)
                        .unwrap_or(false)
                });
                if is_close_x {
                    // OS-standard widget UX: `×` hides cleanly to System Tray (1 click restores it!)
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    return 0;
                }
                let is_button_row = STATE.with(|c| {
                    c.borrow()
                        .as_ref()
                        .map(|s| s.expanded && y >= EXPANDED_H - 48)
                        .unwrap_or(false)
                });
                if !is_button_row {
                    // Drag the capsule smoothly anywhere on any monitor!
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
                let mut changed = false;
                let mut open_cloud_app = false;
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
                        if s.expanded && s.show_onboarding {
                            if (114..=176).contains(&y) || (y >= EXPANDED_H - 48 && x < 234) {
                                open_cloud_app = true;
                            } else if y >= EXPANDED_H - 48 && x >= 234 {
                                mark_onboarded();
                                s.show_onboarding = false;
                                changed = true;
                            }
                        } else if s.expanded && y >= EXPANDED_H - 48 {
                            if x < 82 {
                                s.toggle_pomodoro();
                                changed = true;
                            } else if x < 162 {
                                s.toggle_audio();
                                changed = true;
                            } else if x < 228 {
                                let next = match s.theme.id.as_str() {
                                    "nile-dusk" => "siwa-linen",
                                    "siwa-linen" => "washi-dark",
                                    "washi-dark" => "cairo-sand",
                                    _ => "nile-dusk",
                                };
                                s.set_theme(next);
                                apply_dwm_luxury_surface(hwnd, &s.theme);
                                changed = true;
                            } else if x < 298 {
                                s.pinned_expanded = !s.pinned_expanded;
                                record_ui_interaction("ui_pin");
                                changed = true;
                            } else {
                                s.show_onboarding = true;
                                changed = true;
                            }
                        }
                    }
                });
                if open_cloud_app {
                    let url = cloud_sign_in_url();
                    open_url_native(hwnd, &url);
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
                let mut need_resize = false;
                STATE.with(|cell| {
                    if let Some(s) = cell.borrow_mut().as_mut() {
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
                            need_resize = true;
                        }
                    }
                });
                if need_resize {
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
                }
            });
            let _ = RegisterHotKey(hwnd, HOTKEY_TOGGLE, MOD_CONTROL | MOD_ALT, 'Z' as u32);
            let _ = RegisterHotKey(hwnd, HOTKEY_POMODORO, MOD_CONTROL | MOD_ALT, 'P' as u32);
            let _ = SetTimer(hwnd, TIMER_TICK, 1500, ptr::null_mut());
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
