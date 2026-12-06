# Contributing to Zen Pulse

10-minute guide to add a **persona TOML**, a **theme TOML**, or a new OS
`PlatformTelemetryProvider`.

Zen Pulse is pure Rust `std` (zero external crates in core). All crates use
edition 2021.

## Prerequisites

* Rust toolchain (stable). Install: https://rustup.rs/
* From the repo root: `cargo check --workspace`, `cargo test --workspace`,
  `cargo clippy --workspace --all-targets -- -D warnings` must all pass.

## Repo layout

```
crates/core-telemetry   # metrics types, provider trait, EMA, scheduler
crates/bench-harness    # Stage 1B bench (own-process telemetry via Win32 FFI)
```

## 1. Add a persona TOML (10 minutes)

Personas define which metrics a given user role cares about and at what
rates.

1. Create `crates/persona-engine/personas/<name>.toml` (or the planned
   personas directory once `crates/persona-engine` exists).
2. Example schema:

```toml
name = "gamer"
description = "Prioritize CPU, GPU temp, and frame-time metrics"
fast_interval_ms = 1500
medium_interval_ms = 4000
slow_interval_ms = 120000
tracked_metrics = ["cpu_percent", "ram_used_mb", "cpu_temp_c", "fan_rpm"]
```

3. Wire the loader into `crates/persona-engine/src/lib.rs` (parse with a
   TOML crate or hand-rolled minimal parser — keep it `std`-only if
   possible).
4. Add a unit test in `crates/persona-engine/src/lib.rs` that loads your
   TOML and asserts the expected fields.
5. Run `cargo test --workspace` and `cargo clippy --workspace --all-targets
   -- -D warnings`.

## 2. Add a theme TOML (10 minutes)

Themes drive the overlay colors and glyphs.

1. Create `crates/ui-overlay/themes/<name>.toml` (planned directory).
2. Example schema:

```toml
name = "midnight"
background = "#0b0c10"
foreground = "#c5cdd9"
accent = "#66fcf1"
warn = "#ff9f43"
error = "#ff6b6b"
font = "Consolas"
font_size_px = 14
```

3. Add a loader + unit test in `crates/ui-overlay/src/lib.rs`.
4. Run `cargo test --workspace` and clippy.

## 3. Add a new OS `PlatformTelemetryProvider` (10 minutes)

`PlatformTelemetryProvider` lives in `crates/core-telemetry/src/lib.rs`:

```rust
pub trait PlatformTelemetryProvider {
    fn sample_fast(&self) -> FastMetrics;
    fn sample_thermal(&self) -> ThermalMetrics;
    fn sample_storage(&self) -> StorageMetrics;
}
```

To add a new OS backend:

1. Create a new struct, e.g. `LinuxTelemetryProvider`, in
   `crates/core-telemetry/src/lib.rs` (or a new module gated by
   `#[cfg(target_os = "linux")]`).
2. Implement `PlatformTelemetryProvider` for it, reading real OS counters
   (`/proc/stat`, `/proc/meminfo`, etc. on Linux; `sysctl` on macOS;
   Win32 FFI on Windows — see `crates/bench-harness/src/main.rs` for the
   Win32 FFI pattern).
3. Add a `#[cfg(test)]` module with a test that constructs your provider
   and asserts each sample returns well-formed values (ranges, not
   nonsense).
4. In `crates/bench-harness/src/main.rs` (or your app entry), construct
   `MultiRateScheduler::new()` and pass `&your_provider` to
   `scheduler.tick(now, &your_provider)`.
5. Run `cargo test --workspace` and clippy.

## 4. General rules

* **Zero external crates in `core-telemetry`.** Prefer `std`. If you must
  add a dependency, discuss it first.
* **No busy-waiting.** Always sleep until `scheduler.next_deadline(now)`.
* **Performance budgets:** `avg_cpu_percent <= 0.15` and `peak_rss_mb <=
  20.0` (see `ARCHITECTURE.md`).
* **Clippy clean:** `cargo clippy --workspace --all-targets -- -D warnings`
  must pass with zero warnings.
* **Tests:** every new public item needs a unit test.

## 5. Submitting

1. Fork the branch, make your change, run the verification commands above.
2. Open a pull request describing the change and any performance impact.
3. A maintainer will review and run the bench-harness to confirm budgets.

Questions? Open an issue or contact a maintainer.
