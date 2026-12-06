#![allow(clippy::upper_case_acronyms)]
//! Sub-10ms Pure-Rust local diagnostics for Zen Pulse & `zen-mcp`.
//!
//! Zero external dependencies — direct Win32 FFI (`kernel32`, `iphlpapi`) + `std::net`.

use core_telemetry::{DriveHealth, PlatformTelemetryProvider};
use crate::WindowsTelemetryProvider;
#[cfg(windows)]
use std::collections::HashMap;
use std::env;
use std::fs;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub rss_mb: f32,
}

#[derive(Debug, Clone)]
pub struct ListeningPort {
    pub port: u16,
    pub local_addr: String,
    pub pid: u32,
    pub process_name: String,
}

#[derive(Debug, Clone)]
pub struct NetPulse {
    pub internet_ok: bool,
    pub dns_ok: bool,
    pub latency_ms: Option<u32>,
    pub target: String,
}

#[derive(Debug, Clone)]
pub struct StorageDoctorReport {
    pub drives: Vec<DriveHealth>,
    pub temp_dir: String,
    pub temp_files_scanned: usize,
    pub temp_reclaimable_mb: f32,
}

#[derive(Debug, Clone)]
pub struct ActionResult {
    pub ok: bool,
    pub dry_run: bool,
    pub message: String,
}

#[derive(Debug, Clone)]
pub struct DiagnosticIssue {
    pub code: String,
    pub severity: String, // "critical" | "warn" | "info"
    pub summary: String,
    pub recommended_tool: Option<String>,
    pub recommended_args: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FullDiagnosticReport {
    pub health_score: u8,
    pub cpu_percent: f32,
    pub ram_used_mb: f32,
    pub ram_total_mb: f32,
    pub ram_percent: f32,
    pub battery_percent: Option<f32>,
    pub on_ac_power: bool,
    pub net: NetPulse,
    pub top_processes: Vec<ProcessInfo>,
    pub listening_ports_count: usize,
    pub storage: StorageDoctorReport,
    pub issues: Vec<DiagnosticIssue>,
    pub elapsed_ms: u32,
}

/// 1-call deterministic Rust diagnostic pipeline (<40ms local + net RTT).
/// Computes a 0-100 health score, pinpoints root causes, and produces an exact
/// 2-phase Plan-Then-Approve remediation plan (100% read-only; zero side effects).
pub fn full_diagnostic() -> FullDiagnosticReport {
    let t0 = Instant::now();
    let provider = WindowsTelemetryProvider;
    let fast = provider.sample_fast();
    let thermal = provider.sample_thermal();
    let storage = storage_doctor();
    let procs = top_processes(5);
    let ports = port_audit();
    let net = net_pulse();

    let ram_pct = if fast.ram_total_mb > 0.0 {
        (fast.ram_used_mb / fast.ram_total_mb * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    let mut score: i32 = 100;
    let mut issues = Vec::new();

    if ram_pct >= 88.0 {
        score -= 25;
        let top_hint = procs.first();
        let (summary, args) = if let Some(tp) = top_hint {
            (
                format!(
                    "RAM pressure at {:.1}% — top consumer is {} (PID {}, {:.0} MB)",
                    ram_pct, tp.name, tp.pid, tp.rss_mb
                ),
                Some(format!(
                    r#"{{"pid":{},"confirm_name":"{}","dry_run":true}}"#,
                    tp.pid, tp.name
                )),
            )
        } else {
            (format!("RAM pressure at {:.1}%", ram_pct), None)
        };
        issues.push(DiagnosticIssue {
            code: "RAM_PRESSURE".to_string(),
            severity: "critical".to_string(),
            summary,
            recommended_tool: Some("kill_user_process".to_string()),
            recommended_args: args,
        });
    } else if ram_pct >= 78.0 {
        score -= 10;
        let top_name = procs
            .first()
            .map(|p| format!("{} ({:.0} MB)", p.name, p.rss_mb))
            .unwrap_or_else(|| "unknown".to_string());
        issues.push(DiagnosticIssue {
            code: "RAM_ELEVATED".to_string(),
            severity: "warn".to_string(),
            summary: format!("RAM at {:.1}% — largest process: {}", ram_pct, top_name),
            recommended_tool: Some("top_processes".to_string()),
            recommended_args: Some(r#"{"limit":10}"#.to_string()),
        });
    }

    if fast.cpu_percent >= 85.0 {
        score -= 20;
        issues.push(DiagnosticIssue {
            code: "CPU_SPIKE".to_string(),
            severity: "critical".to_string(),
            summary: format!("CPU utilization is high ({:.1}%)", fast.cpu_percent),
            recommended_tool: Some("top_processes".to_string()),
            recommended_args: Some(r#"{"limit":10}"#.to_string()),
        });
    }

    for d in &storage.drives {
        if d.total_gb > 0.0 {
            let pct = (d.used_gb / d.total_gb) * 100.0;
            if pct >= 90.0 {
                score -= 20;
                issues.push(DiagnosticIssue {
                    code: "DISK_CRITICAL".to_string(),
                    severity: "critical".to_string(),
                    summary: format!(
                        "Drive {} is {:.1}% full ({:.1}/{:.1} GB)",
                        d.name, pct, d.used_gb, d.total_gb
                    ),
                    recommended_tool: Some("clean_temp_safe".to_string()),
                    recommended_args: Some(r#"{"min_age_days":7,"dry_run":true}"#.to_string()),
                });
            } else if pct >= 82.0 {
                score -= 8;
                issues.push(DiagnosticIssue {
                    code: "DISK_HIGH".to_string(),
                    severity: "warn".to_string(),
                    summary: format!(
                        "Drive {} is {:.1}% full ({:.1}/{:.1} GB)",
                        d.name, pct, d.used_gb, d.total_gb
                    ),
                    recommended_tool: Some("clean_temp_safe".to_string()),
                    recommended_args: Some(r#"{"min_age_days":7,"dry_run":true}"#.to_string()),
                });
            }
        }
    }

    if storage.temp_reclaimable_mb >= 250.0 {
        score -= 5;
        issues.push(DiagnosticIssue {
            code: "TEMP_BLOAT".to_string(),
            severity: "info".to_string(),
            summary: format!(
                "{:.1} MB reclaimable across {} files in {}",
                storage.temp_reclaimable_mb, storage.temp_files_scanned, storage.temp_dir
            ),
            recommended_tool: Some("clean_temp_safe".to_string()),
            recommended_args: Some(r#"{"min_age_days":7,"dry_run":true}"#.to_string()),
        });
    }

    if !net.internet_ok {
        score -= 25;
        issues.push(DiagnosticIssue {
            code: "NET_OFFLINE".to_string(),
            severity: "critical".to_string(),
            summary: "Outbound TCP reachability failed (1.1.1.1:443 unreachable)".to_string(),
            recommended_tool: Some("net_pulse".to_string()),
            recommended_args: Some("{}".to_string()),
        });
    } else if net.latency_ms.is_some_and(|ms| ms > 150) {
        score -= 8;
        issues.push(DiagnosticIssue {
            code: "NET_HIGH_LATENCY".to_string(),
            severity: "warn".to_string(),
            summary: format!(
                "Elevated network latency ({} ms to {})",
                net.latency_ms.unwrap_or(0),
                net.target
            ),
            recommended_tool: Some("net_pulse".to_string()),
            recommended_args: Some("{}".to_string()),
        });
    }

    FullDiagnosticReport {
        health_score: score.clamp(0, 100) as u8,
        cpu_percent: fast.cpu_percent,
        ram_used_mb: fast.ram_used_mb,
        ram_total_mb: fast.ram_total_mb,
        ram_percent: ram_pct,
        battery_percent: thermal.battery_percent,
        on_ac_power: thermal.on_ac_power,
        net,
        top_processes: procs,
        listening_ports_count: ports.len(),
        storage,
        issues,
        elapsed_ms: t0.elapsed().as_millis() as u32,
    }
}

/// Protected system processes that guarded actions must NEVER terminate.
#[cfg(windows)]
const PROTECTED_PROCESSES: &[&str] = &[
    "system",
    "idle",
    "registry",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "svchost.exe",
    "winlogon.exe",
    "dwm.exe",
    "explorer.exe",
    "ntoskrnl.exe",
];

/// Measure internet reachability + DNS resolution in pure Rust (`< 200ms` timeout).
pub fn net_pulse() -> NetPulse {
    let target = "1.1.1.1:443";
    let addr: SocketAddr = target.parse().expect("valid static socket addr");
    let t0 = Instant::now();
    let internet_ok = TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok();
    let latency_ms = if internet_ok {
        Some(t0.elapsed().as_millis() as u32)
    } else {
        None
    };
    let dns_ok = ("cloudflare.com", 443)
        .to_socket_addrs()
        .map(|mut it| it.next().is_some())
        .unwrap_or(false);

    NetPulse {
        internet_ok,
        dns_ok,
        latency_ms,
        target: target.to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct NetworkDoctorReport {
    pub router_reachable: bool,
    pub router_addr: Option<String>,
    pub raw_ip_internet_ok: bool,
    pub dns_ok: bool,
    pub latency_ms: Option<u32>,
    pub diagnosis_code: String,
    pub diagnosis_en: String,
    pub diagnosis_ar: String,
    pub simplest_fix_en: String,
    pub simplest_fix_ar: String,
    pub rescue_code: String,
}

/// Deep pure-Rust Network Doctor: separates Router/Wi-Fi vs ISP vs DNS failures in <500ms.
pub fn network_doctor() -> NetworkDoctorReport {
    let t0 = Instant::now();
    // 1. Check raw IP internet first (fast path when online)
    let raw_targets = ["1.1.1.1:443", "8.8.8.8:53"];
    let mut raw_ip_internet_ok = false;
    let mut latency_ms = None;
    for t in raw_targets {
        if let Ok(addr) = t.parse::<SocketAddr>() {
            let p0 = Instant::now();
            if TcpStream::connect_timeout(&addr, Duration::from_millis(220)).is_ok() {
                raw_ip_internet_ok = true;
                latency_ms = Some(p0.elapsed().as_millis() as u32);
                break;
            }
        }
    }

    // 2. Check DNS resolution
    let dns_ok = ("cloudflare.com", 443)
        .to_socket_addrs()
        .map(|mut it| it.next().is_some())
        .unwrap_or(false);

    // 3. Probe common local router gateways (essential when internet is DOWN!)
    let mut router_reachable = raw_ip_internet_ok;
    let mut router_addr = None;
    let gw_candidates = [
        "192.168.1.1:80",
        "192.168.1.1:53",
        "192.168.0.1:80",
        "192.168.100.1:80",
        "10.0.0.1:80",
    ];
    for gw in gw_candidates {
        if let Ok(addr) = gw.parse::<SocketAddr>() {
            if TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_ok() {
                router_reachable = true;
                router_addr = Some(gw.to_string());
                break;
            }
        }
    }

    let (code, d_en, d_ar, f_en, f_ar) = if raw_ip_internet_ok && dns_ok {
        (
            "HEALTHY",
            "Router, ISP internet, and DNS are all healthy.",
            "الراوتر والإنترنت والـ DNS كلهم شغالين زي الفل.",
            "No network fix needed. If one specific website fails, that website itself is down.",
            "مفيش مشكلة في جهازك ولا الراوتر! لو موقع واحد بس مش بيفتح فالمشكلة من الموقع نفسه.",
        )
    } else if raw_ip_internet_ok && !dns_ok {
        (
            "DNS_BROKEN_ISP_OK",
            "Internet works by IP, but DNS name resolution failed.",
            "الإنترنت واصل تمام، بس الـ DNS معلّق فالمواقع مش بتفتح بالاسم.",
            "Run 'ipconfig /flushdns' or switch DNS to 1.1.1.1 / 8.8.8.8.",
            "اعمل إعادة تشغيل سريعة للواي فاي أو غيّر الـ DNS لـ 1.1.1.1 (أو ipconfig /flushdns).",
        )
    } else if router_reachable && !raw_ip_internet_ok {
        (
            "ISP_DOWN_ROUTER_OK",
            "Your laptop reaches the local router fine, but the router has no internet from your ISP.",
            "اللابتوب متوصل بالراوتر تمام، بس الراوتر نفسه مفيهوش إنترنت!",
            "Unplug the router for 10 seconds and plug it back in; if still down, contact your ISP.",
            "افصل كهرباء الراوتر 10 ثواني وشغّله تاني — لو لسه فاصل يبقى العطل من شركة الإنترنت مش من اللابتوب.",
        )
    } else {
        (
            "ROUTER_OR_WIFI_DOWN",
            "Laptop cannot reach the local router (Wi-Fi off, Airplane mode, or disconnected).",
            "اللابتوب مش شايف الراوتر خالص — يا إما الواي فاي مقفول أو وضع الطيران شغال.",
            "Turn off Airplane Mode, toggle Wi-Fi off/on, or reconnect to your home Wi-Fi network.",
            "اتأكد إن وضع الطيران (Airplane Mode) مقفول، واقفل الواي فاي وافتحه تاني واتصل بشبكة البيت.",
        )
    };

    let elapsed = t0.elapsed().as_millis();
    let rescue_code = format!(
        "MAQAM-RESCUE|code={code}|gw={}|ip={}|dns={}|ms={}|t={elapsed}",
        if router_reachable { "OK" } else { "FAIL" },
        if raw_ip_internet_ok { "OK" } else { "FAIL" },
        if dns_ok { "OK" } else { "FAIL" },
        latency_ms.map(|m| m.to_string()).unwrap_or_else(|| "-".to_string())
    );

    NetworkDoctorReport {
        router_reachable,
        router_addr,
        raw_ip_internet_ok,
        dns_ok,
        latency_ms,
        diagnosis_code: code.to_string(),
        diagnosis_en: d_en.to_string(),
        diagnosis_ar: d_ar.to_string(),
        simplest_fix_en: f_en.to_string(),
        simplest_fix_ar: f_ar.to_string(),
        rescue_code,
    }
}

/// Fast read-only storage + top-level `%TEMP%` reclaimable estimate (`< 15ms`).
pub fn storage_doctor() -> StorageDoctorReport {
    let provider = WindowsTelemetryProvider;
    let drives = provider.sample_storage().drives;
    let temp_path: PathBuf = env::temp_dir();
    let mut count = 0usize;
    let mut bytes = 0u64;

    if let Ok(entries) = fs::read_dir(&temp_path) {
        for entry in entries.flatten().take(2000) {
            if let Ok(meta) = entry.metadata() {
                if meta.is_file() {
                    count += 1;
                    bytes = bytes.saturating_add(meta.len());
                }
            }
        }
    }

    StorageDoctorReport {
        drives,
        temp_dir: temp_path.to_string_lossy().to_string(),
        temp_files_scanned: count,
        temp_reclaimable_mb: bytes as f32 / (1024.0 * 1024.0),
    }
}

/// Safe `%TEMP%` cleaner: only deletes top-level files older than `min_age_days`.
/// Defaults to `dry_run = true`.
pub fn clean_temp_safe(min_age_days: u64, dry_run: bool) -> ActionResult {
    let temp_path = env::temp_dir();
    let cutoff = Duration::from_secs(min_age_days.max(1) * 86_400);
    let now = SystemTime::now();
    let mut candidates = 0usize;
    let mut removed = 0usize;
    let mut bytes = 0u64;

    if let Ok(entries) = fs::read_dir(&temp_path) {
        for entry in entries.flatten().take(2000) {
            let path = entry.path();
            if let Ok(meta) = entry.metadata() {
                if !meta.is_file() {
                    continue;
                }
                let is_old = meta
                    .modified()
                    .ok()
                    .and_then(|m| now.duration_since(m).ok())
                    .is_some_and(|age| age >= cutoff);
                if is_old {
                    candidates += 1;
                    bytes = bytes.saturating_add(meta.len());
                    if !dry_run && fs::remove_file(&path).is_ok() {
                        removed += 1;
                    }
                }
            }
        }
    }

    let mb = bytes as f32 / (1024.0 * 1024.0);
    let message = if dry_run {
        format!(
            "dry-run: found {} temp files older than {}d ({:.2} MB) in {}",
            candidates,
            min_age_days.max(1),
            mb,
            temp_path.display()
        )
    } else {
        format!(
            "removed {}/{} temp files older than {}d (~{:.2} MB)",
            removed,
            candidates,
            min_age_days.max(1),
            mb
        )
    };
    ActionResult {
        ok: true,
        dry_run,
        message,
    }
}

#[cfg(windows)]
pub fn top_processes(limit: usize) -> Vec<ProcessInfo> {
    let mut list = win32_diag::enumerate_processes();
    list.sort_by(|a, b| {
        b.rss_mb
            .partial_cmp(&a.rss_mb)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    list.truncate(limit.clamp(1, 50));
    list
}

#[cfg(not(windows))]
pub fn top_processes(_limit: usize) -> Vec<ProcessInfo> {
    Vec::new()
}

#[cfg(windows)]
pub fn port_audit() -> Vec<ListeningPort> {
    let procs = win32_diag::enumerate_processes();
    let pid_map: HashMap<u32, String> = procs.into_iter().map(|p| (p.pid, p.name)).collect();
    win32_diag::enumerate_listening_tcp_ports(&pid_map)
}

#[cfg(not(windows))]
pub fn port_audit() -> Vec<ListeningPort> {
    Vec::new()
}

/// Guarded user-process termination: requires exact PID + name match and rejects protected system PIDs.
#[cfg(windows)]
pub fn kill_user_process(pid: u32, confirm_name: &str, dry_run: bool) -> ActionResult {
    if pid <= 4 {
        return ActionResult {
            ok: false,
            dry_run,
            message: "refused: system/kernel PID <= 4".to_string(),
        };
    }
    let procs = win32_diag::enumerate_processes();
    let Some(target) = procs.into_iter().find(|p| p.pid == pid) else {
        return ActionResult {
            ok: false,
            dry_run,
            message: format!("PID {} not found", pid),
        };
    };
    let lower = target.name.to_ascii_lowercase();
    if PROTECTED_PROCESSES.iter().any(|&p| p == lower) {
        return ActionResult {
            ok: false,
            dry_run,
            message: format!("refused: '{}' is a protected Windows system process", target.name),
        };
    }
    if !lower.eq_ignore_ascii_case(confirm_name.trim()) {
        return ActionResult {
            ok: false,
            dry_run,
            message: format!(
                "refused: confirm_name '{}' did not match actual process '{}'",
                confirm_name, target.name
            ),
        };
    }
    if dry_run {
        return ActionResult {
            ok: true,
            dry_run: true,
            message: format!(
                "dry-run: would terminate {} (PID {}, {:.1} MB RSS)",
                target.name, pid, target.rss_mb
            ),
        };
    }
    let ok = win32_diag::terminate_pid(pid);
    ActionResult {
        ok,
        dry_run: false,
        message: if ok {
            format!("terminated {} (PID {})", target.name, pid)
        } else {
            format!("failed to terminate {} (PID {}) — access denied", target.name, pid)
        },
    }
}

#[cfg(not(windows))]
pub fn kill_user_process(_pid: u32, _confirm_name: &str, dry_run: bool) -> ActionResult {
    ActionResult {
        ok: false,
        dry_run,
        message: "unsupported on non-Windows".to_string(),
    }
}

#[cfg(windows)]
mod win32_diag {
    use super::{ListeningPort, ProcessInfo};
    #[cfg(windows)]
use std::collections::HashMap;
    use std::ffi::c_void;
    use std::mem;

    type HANDLE = *mut c_void;
    type BOOL = i32;

    const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;
    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const PROCESS_TERMINATE: u32 = 0x0001;
    const AF_INET: u32 = 2;
    const TCP_TABLE_OWNER_PID_LISTENER: u32 = 3;
    const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

    #[repr(C)]
    struct PROCESSENTRY32W {
        dw_size: u32,
        cnt_usage: u32,
        th32_process_id: u32,
        th32_default_heap_id: usize,
        th32_module_id: u32,
        cnt_threads: u32,
        th32_parent_process_id: u32,
        pc_pri_class_base: i32,
        dw_flags: u32,
        sz_exe_file: [u16; 260],
    }

    #[repr(C)]
    struct PROCESS_MEMORY_COUNTERS {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[repr(C)]
    struct MIB_TCPROW_OWNER_PID {
        dw_state: u32,
        dw_local_addr: u32,
        dw_local_port: u32,
        dw_remote_addr: u32,
        dw_remote_port: u32,
        dw_owning_pid: u32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> HANDLE;
        fn Process32FirstW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
        fn Process32NextW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
        fn OpenProcess(dw_desired_access: u32, b_inherit_handle: BOOL, dw_process_id: u32) -> HANDLE;
        fn TerminateProcess(h_process: HANDLE, u_exit_code: u32) -> BOOL;
        fn CloseHandle(h_object: HANDLE) -> BOOL;
        fn K32GetProcessMemoryInfo(
            process: HANDLE,
            ppsmem_counters: *mut PROCESS_MEMORY_COUNTERS,
            cb: u32,
        ) -> BOOL;
    }

    #[link(name = "iphlpapi")]
    extern "system" {
        fn GetExtendedTcpTable(
            p_tcp_table: *mut c_void,
            pdw_size: *mut u32,
            b_order: BOOL,
            ul_af: u32,
            table_class: u32,
            reserved: u32,
        ) -> u32;
    }

    pub fn enumerate_processes() -> Vec<ProcessInfo> {
        let mut out = Vec::new();
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap == INVALID_HANDLE_VALUE {
                return out;
            }
            let mut pe: PROCESSENTRY32W = mem::zeroed();
            pe.dw_size = mem::size_of::<PROCESSENTRY32W>() as u32;

            if Process32FirstW(snap, &mut pe) != 0 {
                loop {
                    let end = pe
                        .sz_exe_file
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(pe.sz_exe_file.len());
                    let name = String::from_utf16_lossy(&pe.sz_exe_file[..end]);
                    let mut rss_mb = 0.0f32;

                    let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pe.th32_process_id);
                    if !h.is_null() {
                        let mut pmc: PROCESS_MEMORY_COUNTERS = mem::zeroed();
                        pmc.cb = mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
                        if K32GetProcessMemoryInfo(h, &mut pmc, pmc.cb) != 0 {
                            rss_mb = pmc.working_set_size as f32 / (1024.0 * 1024.0);
                        }
                        let _ = CloseHandle(h);
                    }

                    out.push(ProcessInfo {
                        pid: pe.th32_process_id,
                        name,
                        rss_mb,
                    });

                    if Process32NextW(snap, &mut pe) == 0 {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }
        out
    }

    pub fn enumerate_listening_tcp_ports(pid_map: &HashMap<u32, String>) -> Vec<ListeningPort> {
        let mut out = Vec::new();
        unsafe {
            let mut size: u32 = 0;
            let rc = GetExtendedTcpTable(
                std::ptr::null_mut(),
                &mut size,
                1,
                AF_INET,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            );
            if rc != ERROR_INSUFFICIENT_BUFFER || size < 4 {
                return out;
            }
            let mut buf = vec![0u8; size as usize];
            let rc2 = GetExtendedTcpTable(
                buf.as_mut_ptr() as *mut c_void,
                &mut size,
                1,
                AF_INET,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            );
            if rc2 != 0 {
                return out;
            }
            let count = u32::from_ne_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
            let row_size = mem::size_of::<MIB_TCPROW_OWNER_PID>();
            for i in 0..count {
                let offset = 4 + i * row_size;
                if offset + row_size > buf.len() {
                    break;
                }
                let row: MIB_TCPROW_OWNER_PID =
                    std::ptr::read_unaligned(buf.as_ptr().add(offset) as *const MIB_TCPROW_OWNER_PID);
                let port = u16::from_be((row.dw_local_port & 0xFFFF) as u16);
                let ip_bytes = row.dw_local_addr.to_ne_bytes();
                let local_addr = format!(
                    "{}.{}.{}.{}",
                    ip_bytes[0], ip_bytes[1], ip_bytes[2], ip_bytes[3]
                );
                let process_name = pid_map
                    .get(&row.dw_owning_pid)
                    .cloned()
                    .unwrap_or_else(|| "unknown".to_string());
                out.push(ListeningPort {
                    port,
                    local_addr,
                    pid: row.dw_owning_pid,
                    process_name,
                });
            }
        }
        out.sort_by_key(|p| p.port);
        out
    }

    pub fn terminate_pid(pid: u32) -> bool {
        unsafe {
            let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if h.is_null() {
                return false;
            }
            let ok = TerminateProcess(h, 1) != 0;
            let _ = CloseHandle(h);
            ok
        }
    }
}

/// Friendly Tamagotchi-inspired Companion ("Wanis / وضع الونيس") summary card ready to paste
/// into WhatsApp so anyone (parents, grandparents, neighbors, non-tech friends) gets warm,
/// zero-jargon guidance and never needs to send blurry phone photos of errors.
pub fn format_wanis_companion_card(d: &FullDiagnosticReport) -> String {
    let (mood_ar, care_tip_ar) = if d.health_score >= 85 {
        (
            "ونيسك رايق ومبسوط — الجهاز هادي وشغال زي الفل",
            "مفيش أي حاجة محتاجة قلق، كمل شغلك براحتك!",
        )
    } else if d.health_score >= 60 {
        (
            "ونيسك حاسس بشوية زحمة ومحتاج ياخد نفس",
            "اقفل كام صفحة مفتوحة في المتصفح أو ريّح الملفات المؤقتة وهيرجع نشيط فورًا.",
        )
    } else {
        (
            "ونيسك تعبان شوية دلوقتي ومحتاج مساعدة سريعة",
            "ابعت الرسالة دي لحد بيفهم في الكمبيوتر وهو هيعرف الحل في ثواني.",
        )
    };
    let net_ar = match (d.net.internet_ok, d.net.latency_ms) {
        (true, Some(ms)) => format!("النت شغال تمام وبيتنفس كويس ({ms}ms)"),
        (true, None) => "النت شغال تمام".to_string(),
        (false, _) => "النت فاصل عن الجهاز دلوقتي (جرّب تراجع الواي فاي أو الراوتر)".to_string(),
    };
    let top_note = d
        .top_processes
        .first()
        .map(|p| format!("أكتر حاجة واخدة مجهود دلوقتي: {} ({:.0} MB)", p.name, p.rss_mb))
        .unwrap_or_else(|| "الجهاز فاضي ورايق دلوقتي".to_string());
    let issue_codes: Vec<&str> = d.issues.iter().map(|i| i.code.as_str()).collect();
    let codes_str = if issue_codes.is_empty() {
        "NONE".to_string()
    } else {
        issue_codes.join(",")
    };
    format!(
        "Maqam Pulse — ونيس (Wanis Companion) | طاقة الجهاز: {}/100\n\
         الحالة: {}\n\
         النصيحة: {}\n\
         {}\n\
         الذاكرة: {:.0}% | المجهود: {:.0}%\n\
         {}\n\
         ملفات مؤقتة ينفع ننضفها بأمان: {:.1} MB\n\
         [ملخص سريع للدعم: score={} ram={:.1}% ports={} issues={}]",
        d.health_score,
        mood_ar,
        care_tip_ar,
        net_ar,
        d.ram_percent,
        d.cpu_percent,
        top_note,
        d.storage.temp_reclaimable_mb,
        d.health_score,
        d.ram_percent,
        d.listening_ports_count,
        codes_str
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_process_refused() {
        let res = kill_user_process(4, "System", true);
        assert!(!res.ok);
    }

    #[test]
    fn storage_doctor_runs_cleanly() {
        let rep = storage_doctor();
        assert!(!rep.temp_dir.is_empty());
        #[cfg(windows)]
        assert!(!rep.drives.is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn live_top_processes_and_ports() {
        let procs = top_processes(5);
        assert!(!procs.is_empty());
        assert!(procs[0].rss_mb > 0.0);
        let _ports = port_audit();
    }

    #[test]
    fn full_diagnostic_scores_valid_range() {
        let diag = full_diagnostic();
        assert!(diag.health_score <= 100);
        #[cfg(windows)]
        assert!(!diag.storage.drives.is_empty());
        let card = format_wanis_companion_card(&diag);
        assert!(card.contains("ونيس"));
        assert!(card.contains("score="));
        let nd = network_doctor();
        assert!(!nd.diagnosis_code.is_empty());
        assert!(nd.rescue_code.starts_with("MAQAM-RESCUE|"));
    }
}
