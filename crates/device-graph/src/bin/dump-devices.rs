//! Zen Pulse Stage 2: dump-devices binary.
//!
//! Prints live `WindowsTelemetryProvider` fast/thermal/storage metrics plus
//! connected `DeviceGraph` nodes.

use core_telemetry::PlatformTelemetryProvider;
use device_graph::{DeviceGraph, WindowsTelemetryProvider};

fn main() {
    let provider = WindowsTelemetryProvider;

    let fast = provider.sample_fast();
    println!("=== Fast Metrics ===");
    println!("cpu_percent: {:.2}", fast.cpu_percent);
    println!("ram_used_mb: {:.2}", fast.ram_used_mb);
    println!("ram_total_mb: {:.2}", fast.ram_total_mb);
    println!("net_rx_kbps: {:.2}", fast.net_rx_kbps);
    println!("net_tx_kbps: {:.2}", fast.net_tx_kbps);

    let thermal = provider.sample_thermal();
    println!("\n=== Thermal Metrics ===");
    println!("cpu_temp_c: {:?}", thermal.cpu_temp_c);
    println!("fan_rpm: {:?}", thermal.fan_rpm);
    println!("battery_percent: {:?}", thermal.battery_percent);
    println!("on_ac_power: {}", thermal.on_ac_power);

    let storage = provider.sample_storage();
    println!("\n=== Storage Metrics ===");
    for d in &storage.drives {
        println!(
            "  {}: used={:.2} GB / total={:.2} GB ({})",
            d.name, d.used_gb, d.total_gb, d.health_status
        );
    }

    let nodes = provider.enumerate_connected_devices();
    let mut graph = DeviceGraph::new();
    for n in &nodes {
        graph.apply_event(core_telemetry::DeviceEvent::Connected(core_telemetry::DeviceInfo {
            id: n.id.clone(),
            name: n.name.clone(),
            kind: n.kind.to_string(),
        }));
    }
    println!("\n=== Connected Devices ===");
    for n in graph.snapshot() {
        println!("  {} [{}] ({})", n.id, n.name, n.kind);
    }
    println!("total: {}", graph.len());
    let counts = graph.count_by_kind();
    for (kind, count) in counts {
        println!("  {}: {}", kind, count);
    }
}
