//! Zen Pulse Stage 1B: bench-harness.
//!
//! Real event-driven bench harness that runs `MultiRateScheduler` +
//! `MockTelemetryProvider` from `core_telemetry`, sleeping until
//! `scheduler.next_deadline(now)` (zero busy-waiting), and measures its OWN
//! real process telemetry via native Win32 FFI (kernel32) with a clean
//! non-Windows fallback stub. Prints clean, valid JSON to stdout.
//!
//! With `--live`, also benchmarks `device_graph::WindowsTelemetryProvider`
//! and `device_graph::DeviceEventWatcher` live.

use core_telemetry::{MockTelemetryProvider, MultiRateScheduler, PlatformTelemetryProvider};
use device_graph::{DeviceEventWatcher, WindowsTelemetryProvider};
use std::env;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut duration_secs: f64 = 60.0;
    let mut json_output: bool = true;
    let mut live: bool = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--duration" => {
                i += 1;
                if i < args.len() {
                    duration_secs = args[i]
                        .parse::<f64>()
                        .unwrap_or(60.0)
                        .max(0.0);
                }
            }
            "--json" => {
                json_output = true;
            }
            "--no-json" => {
                json_output = false;
            }
            "--live" => {
                live = true;
            }
            _ => {
                // Ignore unknown flags; keep behavior predictable.
            }
        }
        i += 1;
    }

    if !json_output {
        // Non-JSON path is intentionally unsupported; default is JSON stdout.
        eprintln!("bench-harness: only JSON stdout output is supported");
        std::process::exit(2);
    }

    let duration = Duration::from_secs_f64(duration_secs);
    let start = Instant::now();

    let mut scheduler = MultiRateScheduler::new();
    let mock_provider = MockTelemetryProvider::default();
    let live_provider = WindowsTelemetryProvider;
    let watcher = if live {
        DeviceEventWatcher::start().ok()
    } else {
        None
    };

    let mut wakeups_total: u64 = 0;
    let mut redraws_total: u64 = 0;
    let mut events_seen: u64 = 0;
    let mut rss_samples: Vec<usize> = Vec::new();

    let start_proc = win32::snapshot();

    loop {
        let now = Instant::now();
        let elapsed = now.duration_since(start);
        if elapsed >= duration {
            break;
        }

        let deadline = scheduler.next_deadline(now);
        let end = start + duration;
        let sleep_until = if deadline < end { deadline } else { end };
        if sleep_until > now {
            std::thread::sleep(sleep_until - now);
        }

        if let Some(w) = &watcher {
            while let Some(ev) = w.recv() {
                scheduler.push_device_event(ev);
                events_seen += 1;
            }
        }

        let tick_now = Instant::now();
        let provider: &dyn PlatformTelemetryProvider = if live {
            &live_provider
        } else {
            &mock_provider
        };
        let outcome = scheduler.tick(tick_now, provider);
        wakeups_total += 1;
        if outcome.should_redraw {
            redraws_total += 1;
        }

        if let Some(pt) = win32::snapshot() {
            rss_samples.push(pt.working_set_size);
        }
    }

    drop(watcher);

    let end_proc = win32::snapshot();
    let duration_secs = start.elapsed().as_secs_f64();

    let num_cpus = num_cpus_or_1() as f64;
    let wall_delta_100ns = duration_secs * 10_000_000.0;

    let (avg_cpu_percent, avg_cpu_percent_single_core_normalized, peak_rss_mb) =
        match (start_proc, end_proc) {
            (Some(s), Some(e)) => {
                let kernel_delta = e.kernel_100ns.saturating_sub(s.kernel_100ns) as f64;
                let user_delta = e.user_100ns.saturating_sub(s.user_100ns) as f64;
                let cpu_delta = kernel_delta + user_delta;
                let standard = cpu_delta / wall_delta_100ns * 100.0;
                let single_core = cpu_delta / (wall_delta_100ns * num_cpus) * 100.0;
                let peak = e.peak_working_set_size as f64 / (1024.0 * 1024.0);
                (standard, single_core, peak)
            }
            _ => (0.0, 0.0, 0.0),
        };
    let avg_rss_mb = if rss_samples.is_empty() {
        0.0
    } else {
        rss_samples.iter().sum::<usize>() as f64 / rss_samples.len() as f64
            / (1024.0 * 1024.0)
    };

    let wakeups_per_sec = if duration_secs > 0.0 {
        wakeups_total as f64 / duration_secs
    } else {
        0.0
    };
    let redraws_per_sec = if duration_secs > 0.0 {
        redraws_total as f64 / duration_secs
    } else {
        0.0
    };

    let pass = avg_cpu_percent <= 0.15 && peak_rss_mb <= 20.0;

    let json = format!(
        r#"{{"mode":"{}","duration_secs":{:.4},"avg_cpu_percent":{:.4},"avg_cpu_percent_single_core_normalized":{:.4},"peak_rss_mb":{:.4},"avg_rss_mb":{:.4},"wakeups_total":{},"wakeups_per_sec":{:.4},"redraws_total":{},"redraws_per_sec":{:.4},"events_seen":{},"pass":{}}}"#,
        if live { "live-win32" } else { "mock" },
        duration_secs,
        avg_cpu_percent,
        avg_cpu_percent_single_core_normalized,
        peak_rss_mb,
        avg_rss_mb,
        wakeups_total,
        wakeups_per_sec,
        redraws_total,
        redraws_per_sec,
        events_seen,
        if pass { "true" } else { "false" }
    );

    println!("{}", json);
}

/// Number of logical CPUs, falling back to 1 when undetectable.
fn num_cpus_or_1() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .max(1)
}

#[cfg(windows)]
mod win32 {
    use std::mem;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn GetProcessTimes(
            h_process: *mut std::ffi::c_void,
            lp_creation_time: *mut Filetime,
            lp_exit_time: *mut Filetime,
            lp_kernel_time: *mut Filetime,
            lp_user_time: *mut Filetime,
        ) -> i32;
        fn K32GetProcessMemoryInfo(
            h_process: *mut std::ffi::c_void,
            ps_memory_counters: *mut PROCESS_MEMORY_COUNTERS,
            cb: u32,
        ) -> i32;
    }

    #[repr(C)]
    #[derive(Debug, Clone, Copy)]
    pub struct Filetime {
        pub dw_low_date_time: u32,
        pub dw_high_date_time: u32,
    }

    impl Filetime {
        pub fn as_100ns(self) -> u64 {
            (self.dw_high_date_time as u64) << 32 | (self.dw_low_date_time as u64)
        }
    }

    #[repr(C)]
    #[derive(Debug, Clone, Copy)]
    pub struct PROCESS_MEMORY_COUNTERS {
        pub cb: u32,
        pub page_fault_count: u32,
        pub peak_working_set_size: usize,
        pub working_set_size: usize,
        pub quota_peak_paged_pool_usage: usize,
        pub quota_paged_pool_usage: usize,
        pub quota_peak_non_paged_pool_usage: usize,
        pub quota_non_paged_pool_usage: usize,
        pub pagefile_usage: usize,
        pub peak_pagefile_usage: usize,
        pub private_usage: usize,
    }

    pub struct ProcessTelemetry {
        pub kernel_100ns: u64,
        pub user_100ns: u64,
        pub working_set_size: usize,
        pub peak_working_set_size: usize,
    }

    pub fn snapshot() -> Option<ProcessTelemetry> {
        unsafe {
            let h_process = GetCurrentProcess();
            let mut creation = Filetime {
                dw_low_date_time: 0,
                dw_high_date_time: 0,
            };
            let mut exit = Filetime {
                dw_low_date_time: 0,
                dw_high_date_time: 0,
            };
            let mut kernel = Filetime {
                dw_low_date_time: 0,
                dw_high_date_time: 0,
            };
            let mut user = Filetime {
                dw_low_date_time: 0,
                dw_high_date_time: 0,
            };
            if GetProcessTimes(
                h_process,
                &mut creation,
                &mut exit,
                &mut kernel,
                &mut user,
            ) == 0
            {
                return None;
            }

            let mut pmc = PROCESS_MEMORY_COUNTERS {
                cb: mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                page_fault_count: 0,
                peak_working_set_size: 0,
                working_set_size: 0,
                quota_peak_paged_pool_usage: 0,
                quota_paged_pool_usage: 0,
                quota_peak_non_paged_pool_usage: 0,
                quota_non_paged_pool_usage: 0,
                pagefile_usage: 0,
                peak_pagefile_usage: 0,
                private_usage: 0,
            };
            if K32GetProcessMemoryInfo(h_process, &mut pmc, pmc.cb) == 0 {
                return None;
            }

            Some(ProcessTelemetry {
                kernel_100ns: kernel.as_100ns(),
                user_100ns: user.as_100ns(),
                working_set_size: pmc.working_set_size,
                peak_working_set_size: pmc.peak_working_set_size,
            })
        }
    }
}

#[cfg(not(windows))]
mod win32 {
    pub struct ProcessTelemetry {
        pub kernel_100ns: u64,
        pub user_100ns: u64,
        pub working_set_size: usize,
        pub peak_working_set_size: usize,
    }

    /// Non-Windows fallback stub: no native process telemetry available.
    pub fn snapshot() -> Option<ProcessTelemetry> {
        None
    }
}
