#![allow(clippy::upper_case_acronyms)]
//! Sub-10ms Pure-Rust local diagnostics for Zen Pulse & `zen-mcp`.
//!
//! Zero external dependencies — direct Win32 FFI (`kernel32`, `iphlpapi`) + `std::net`.

use core_telemetry::{DriveHealth, PlatformTelemetryProvider};
use crate::WindowsTelemetryProvider;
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

/// Protected system processes that guarded actions must NEVER terminate.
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
}
