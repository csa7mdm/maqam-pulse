//! Zen Pulse Stage 2: Native OS Device Graph & 0 Hz Event Hooks.
//!
//! Pure `std`, zero external crates. Depends only on `core_telemetry`.

pub mod bluetooth;
pub mod diagnostics;
pub mod graph;
pub mod win32_metrics;
pub mod win32_watcher;

pub use bluetooth::{bluetooth_bridge_status, BluetoothBridgeReport, BluetoothPeer};

pub use diagnostics::{
    clean_temp_safe, format_wanis_companion_card, full_diagnostic, kill_user_process, net_pulse,
    network_doctor, port_audit, storage_doctor, top_processes, ActionResult, DiagnosticIssue,
    FullDiagnosticReport, ListeningPort, NetPulse, NetworkDoctorReport, ProcessInfo,
    StorageDoctorReport,
};
pub use graph::{DeviceGraph, DeviceKind, DeviceNode};
pub use win32_metrics::WindowsTelemetryProvider;
pub use win32_watcher::DeviceEventWatcher;

#[cfg(test)]
mod tests {
    use super::*;
    use core_telemetry::PlatformTelemetryProvider;

    #[cfg(windows)]
    #[test]
    fn live_windows_provider_smoke() {
        let provider = WindowsTelemetryProvider;
        let fast = provider.sample_fast();
        assert!(fast.cpu_percent >= 0.0);
        assert!(fast.ram_total_mb >= 0.0);
        let thermal = provider.sample_thermal();
        let storage = provider.sample_storage();
        let _ = (thermal, storage);
        let nodes = provider.enumerate_connected_devices();
        let _ = nodes;
    }

    #[cfg(windows)]
    #[test]
    fn watcher_start_and_drop() {
        let watcher = DeviceEventWatcher::start().expect("watcher should start");
        // Drop immediately; must not panic or hang.
        drop(watcher);
    }

    #[cfg(not(windows))]
    #[test]
    fn live_windows_provider_smoke() {
        // Non-Windows stub smoke test.
        let provider = WindowsTelemetryProvider;
        let fast = provider.sample_fast();
        assert_eq!(fast.cpu_percent, 0.0);
        let _ = provider.enumerate_connected_devices();
    }

    #[cfg(not(windows))]
    #[test]
    fn watcher_start_and_drop() {
        let watcher = DeviceEventWatcher::start().expect("watcher should start");
        drop(watcher);
    }
}
