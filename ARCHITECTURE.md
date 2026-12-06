# Zen Pulse Architecture

High-signal architecture overview for contributors. Zen Pulse is a
multi-rate system telemetry and health-monitoring platform written in pure
Rust `std` (zero external crates in core).

## 1. Design goals

* **Event-driven, zero busy-waiting** — the scheduler sleeps until the next
  tier deadline; no spin-polling.
* **Multi-rate Nyquist tiers** — sample each metric at the slowest rate that
  still captures its signal, avoiding wasted wakeups.
* **EMA smoothing** — jitter-resistant metrics with bounded alpha.
* **Hard performance budgets** — CPU and RSS ceilings enforced in CI.
* **Pluggable platform telemetry** — `PlatformTelemetryProvider` trait lets
  you swap in real OS backends per platform.

## 2. Multi-rate Nyquist tiers

| Tier | Interval | Config range | Purpose |
|------|----------|--------------|---------|
| Fast | 1500 ms | 1–2000 ms | CPU, RAM, network (fast-changing) |
| Medium | 4000 ms | 3000–5000 ms | Thermal, fan, battery |
| Slow | 120 s | 60–300 s | Storage/drive health |
| Event | 0 Hz (no polling) | n/a | Device connect/disconnect/display change |

The fast tier throttles to 10 s when the system is idle/locked.

### Nyquist rationale

Each tier is set at roughly 2× the fastest meaningful change frequency of
its metrics, so no signal is aliased while wakeups are minimized. Sampling
CPU at 1500 ms captures sub-second spikes without waking every 100 ms.

## 3. 0 Hz event hooks

Device lifecycle events (`DeviceEvent::Connected`, `Disconnected`,
`DisplayChanged`) are **not polled**. They are pushed into the scheduler via
`push_device_event()`, which sets a `dirty` flag. On the next tick the
scheduler forces a redraw (`should_redraw = true`) and clears the flag.

This means the event tier costs exactly 0 CPU when nothing changes — true
0 Hz.

## 4. EMA smoothing

`EmaFilter` applies `S_t = alpha * X_t + (1 - alpha) * S_{t-1}` with `alpha`
clamped to `[0.15, 0.30]` (default `0.22`). Each metric (cpu, ram, net_rx,
net_tx, temp, fan, battery) has its own filter in `SmoothedTelemetry`.

Smoothing removes jitter so the UI doesn't flicker on every sample, while
still tracking real trends within a few samples.

## 5. Crate map

```
Zen Pulse workspace
├── crates/core-telemetry      # Metrics types, PlatformTelemetryProvider,
│                             # MockTelemetryProvider, EmaFilter,
│                             # SmoothedTelemetry, MultiRateScheduler
├── crates/bench-harness       # Stage 1B: event-driven bench measuring
│                             # its own process telemetry via Win32 FFI
├── crates/device-graph        # (planned) device topology
├── crates/persona-engine      # (planned) persona TOML evaluation
└── crates/ui-overlay          # (planned) in-game/desktop overlay
```

All crates are `edition = "2021"`, pure `std`, zero external dependencies
in core.

## 6. Hard performance budgets

Enforced by `bench-harness` (Stage 1B) and asserted in CI:

| Metric | Budget | Measured by |
|--------|--------|-------------|
| `avg_cpu_percent` | ≤ 0.15 % | `GetProcessTimes` kernel+user / wall |
| `peak_rss_mb` | ≤ 20.0 MB | `K32GetProcessMemoryInfo` PeakWorkingSetSize |
| `wakeups_per_sec` | ≤ ~2 (5 s run) | scheduler tick count / duration |
| Busy-waiting | 0 | `std::thread::sleep` until `next_deadline` |

A run `passes` when `avg_cpu_percent <= 0.15 && peak_rss_mb <= 20.0`.

## 7. Adding a new platform telemetry provider

Implement `core_telemetry::PlatformTelemetryProvider` for your OS (see
`CONTRIBUTING.md` for the 10-minute guide), then construct
`MultiRateScheduler` with your provider instead of `MockTelemetryProvider`.
