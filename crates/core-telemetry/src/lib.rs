//! Zen Pulse Stage 1A: core telemetry types, provider trait, EMA smoothing,
//! and a multi-rate scheduler. Pure `std`, zero external dependencies.

use std::time::Instant;

/// Fast-sampled system metrics.
#[derive(Debug, Clone, PartialEq)]
pub struct FastMetrics {
    pub cpu_percent: f32,
    pub ram_used_mb: f32,
    pub ram_total_mb: f32,
    pub net_rx_kbps: f32,
    pub net_tx_kbps: f32,
}

/// Thermal metrics sampled at a slower rate.
#[derive(Debug, Clone, PartialEq)]
pub struct ThermalMetrics {
    pub cpu_temp_c: Option<f32>,
    pub fan_rpm: Option<u32>,
    pub battery_percent: Option<f32>,
    pub on_ac_power: bool,
}

/// Health information for a single drive.
#[derive(Debug, Clone, PartialEq)]
pub struct DriveHealth {
    pub name: String,
    pub used_gb: f32,
    pub total_gb: f32,
    pub health_status: String,
}

/// Storage metrics across all drives.
#[derive(Debug, Clone, PartialEq)]
pub struct StorageMetrics {
    pub drives: Vec<DriveHealth>,
}

/// Identifying information for a connected device.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
}

/// Device lifecycle / display events.
#[derive(Debug, Clone, PartialEq)]
pub enum DeviceEvent {
    Connected(DeviceInfo),
    Disconnected(String),
    DisplayChanged,
}

/// Platform telemetry provider trait.
pub trait PlatformTelemetryProvider {
    fn sample_fast(&self) -> FastMetrics;
    fn sample_thermal(&self) -> ThermalMetrics;
    fn sample_storage(&self) -> StorageMetrics;
}

/// Deterministic mock provider for tests and benchmarking.
#[derive(Debug, Clone)]
pub struct MockTelemetryProvider {
    pub cpu_percent: f32,
    pub ram_used_mb: f32,
    pub ram_total_mb: f32,
    pub net_rx_kbps: f32,
    pub net_tx_kbps: f32,
    pub cpu_temp_c: Option<f32>,
    pub fan_rpm: Option<u32>,
    pub battery_percent: Option<f32>,
    pub on_ac_power: bool,
    pub drives: Vec<DriveHealth>,
}

impl Default for MockTelemetryProvider {
    fn default() -> Self {
        Self {
            cpu_percent: 42.0,
            ram_used_mb: 4096.0,
            ram_total_mb: 16384.0,
            net_rx_kbps: 100.0,
            net_tx_kbps: 50.0,
            cpu_temp_c: Some(55.0),
            fan_rpm: Some(2000),
            battery_percent: Some(78.0),
            on_ac_power: true,
            drives: vec![DriveHealth {
                name: "C:".to_string(),
                used_gb: 120.0,
                total_gb: 500.0,
                health_status: "healthy".to_string(),
            }],
        }
    }
}

impl PlatformTelemetryProvider for MockTelemetryProvider {
    fn sample_fast(&self) -> FastMetrics {
        FastMetrics {
            cpu_percent: self.cpu_percent,
            ram_used_mb: self.ram_used_mb,
            ram_total_mb: self.ram_total_mb,
            net_rx_kbps: self.net_rx_kbps,
            net_tx_kbps: self.net_tx_kbps,
        }
    }

    fn sample_thermal(&self) -> ThermalMetrics {
        ThermalMetrics {
            cpu_temp_c: self.cpu_temp_c,
            fan_rpm: self.fan_rpm,
            battery_percent: self.battery_percent,
            on_ac_power: self.on_ac_power,
        }
    }

    fn sample_storage(&self) -> StorageMetrics {
        StorageMetrics {
            drives: self.drives.clone(),
        }
    }
}

/// Exponential moving average filter.
///
/// `S_t = alpha * X_t + (1 - alpha) * S_{t-1}`. `alpha` is clamped to
/// `[0.15, 0.30]`; default is `0.22`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmaFilter {
    alpha: f32,
    state: Option<f32>,
}

impl EmaFilter {
    pub const DEFAULT_ALPHA: f32 = 0.22;
    pub const ALPHA_MIN: f32 = 0.15;
    pub const ALPHA_MAX: f32 = 0.30;

    pub fn new(alpha: f32) -> Self {
        Self {
            alpha: alpha.clamp(Self::ALPHA_MIN, Self::ALPHA_MAX),
            state: None,
        }
    }

    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    /// Apply the filter to a new sample `x`, returning the smoothed value.
    pub fn next(&mut self, x: f32) -> f32 {
        let prev = self.state.unwrap_or(x);
        let s = self.alpha * x + (1.0 - self.alpha) * prev;
        self.state = Some(s);
        s
    }

    pub fn reset(&mut self) {
        self.state = None;
    }
}

impl Default for EmaFilter {
    fn default() -> Self {
        Self::new(Self::DEFAULT_ALPHA)
    }
}

/// Telemetry smoothed with per-metric EMA filters.
#[derive(Debug, Clone)]
pub struct SmoothedTelemetry {
    pub cpu: EmaFilter,
    pub ram: EmaFilter,
    pub net_rx: EmaFilter,
    pub net_tx: EmaFilter,
    pub temp: EmaFilter,
    pub fan: EmaFilter,
    pub battery: EmaFilter,
}

impl SmoothedTelemetry {
    pub fn new() -> Self {
        Self {
            cpu: EmaFilter::default(),
            ram: EmaFilter::default(),
            net_rx: EmaFilter::default(),
            net_tx: EmaFilter::default(),
            temp: EmaFilter::default(),
            fan: EmaFilter::default(),
            battery: EmaFilter::default(),
        }
    }

    /// Smooth a fast sample, returning the smoothed `FastMetrics`.
    pub fn smooth_fast(&mut self, m: &FastMetrics) -> FastMetrics {
        FastMetrics {
            cpu_percent: self.cpu.next(m.cpu_percent),
            ram_used_mb: self.ram.next(m.ram_used_mb),
            net_rx_kbps: self.net_rx.next(m.net_rx_kbps),
            net_tx_kbps: self.net_tx.next(m.net_tx_kbps),
            ram_total_mb: m.ram_total_mb,
        }
    }

    /// Smooth a thermal sample, returning the smoothed `ThermalMetrics`.
    pub fn smooth_thermal(&mut self, m: &ThermalMetrics) -> ThermalMetrics {
        ThermalMetrics {
            cpu_temp_c: m.cpu_temp_c.map(|v| self.temp.next(v)),
            fan_rpm: m.fan_rpm.map(|v| self.fan.next(v as f32) as u32),
            battery_percent: m.battery_percent.map(|v| self.battery.next(v)),
            on_ac_power: m.on_ac_power,
        }
    }
}

impl Default for SmoothedTelemetry {
    fn default() -> Self {
        Self::new()
    }
}

/// Outcome of a scheduler tick.
#[derive(Debug, Clone, PartialEq)]
pub struct TickOutcome {
    pub should_redraw: bool,
    pub fast_sampled: bool,
    pub thermal_sampled: bool,
    pub storage_sampled: bool,
}

/// Multi-rate scheduler with dirty-rect gating.
///
/// Tiers:
/// - Fast: 1500ms (configurable 1..=2s), throttles to 10s when idle/locked.
/// - Medium: 4000ms (configurable 3..=5s).
/// - Slow: 120s (configurable 60..=300s).
/// - Event: 0 Hz polling; `push_device_event` marks `dirty = true`.
#[derive(Debug, Clone)]
pub struct MultiRateScheduler {
    fast_interval: std::time::Duration,
    medium_interval: std::time::Duration,
    slow_interval: std::time::Duration,
    idle_fast_interval: std::time::Duration,
    last_fast: Option<Instant>,
    last_medium: Option<Instant>,
    last_slow: Option<Instant>,
    dirty: bool,
    is_idle: bool,
}

impl MultiRateScheduler {
    pub const DEFAULT_FAST_MS: u64 = 1500;
    pub const DEFAULT_MEDIUM_MS: u64 = 4000;
    pub const DEFAULT_SLOW_MS: u64 = 120_000;
    pub const IDLE_FAST_MS: u64 = 10_000;

    pub fn new() -> Self {
        Self {
            fast_interval: std::time::Duration::from_millis(Self::DEFAULT_FAST_MS),
            medium_interval: std::time::Duration::from_millis(Self::DEFAULT_MEDIUM_MS),
            slow_interval: std::time::Duration::from_millis(Self::DEFAULT_SLOW_MS),
            idle_fast_interval: std::time::Duration::from_millis(Self::IDLE_FAST_MS),
            last_fast: None,
            last_medium: None,
            last_slow: None,
            dirty: false,
            is_idle: false,
        }
    }

    pub fn set_fast_interval(&mut self, ms: u64) {
        assert!((1..=2000).contains(&ms), "fast interval must be 1..=2000ms");
        self.fast_interval = std::time::Duration::from_millis(ms);
    }

    pub fn set_medium_interval(&mut self, ms: u64) {
        assert!((3000..=5000).contains(&ms), "medium interval must be 3000..=5000ms");
        self.medium_interval = std::time::Duration::from_millis(ms);
    }

    pub fn set_slow_interval(&mut self, ms: u64) {
        assert!((60_000..=300_000).contains(&ms), "slow interval must be 60000..=300000ms");
        self.slow_interval = std::time::Duration::from_millis(ms);
    }

    pub fn set_idle(&mut self, is_idle: bool) {
        self.is_idle = is_idle;
    }

    pub fn push_device_event(&mut self, _ev: DeviceEvent) {
        self.dirty = true;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Current fast interval, accounting for idle throttling.
    fn effective_fast_interval(&self) -> std::time::Duration {
        if self.is_idle {
            self.idle_fast_interval
        } else {
            self.fast_interval
        }
    }

    /// Tick the scheduler. Returns whether a redraw is needed and which tiers
    /// were sampled this tick.
    pub fn tick(
        &mut self,
        now: Instant,
        provider: &dyn PlatformTelemetryProvider,
    ) -> TickOutcome {
        let mut outcome = TickOutcome {
            should_redraw: false,
            fast_sampled: false,
            thermal_sampled: false,
            storage_sampled: false,
        };

        let fast_interval = self.effective_fast_interval();

        let fast_due = self.last_fast.is_none_or(|t| now.duration_since(t) >= fast_interval);
        let medium_due = self
            .last_medium
            .is_none_or(|t| now.duration_since(t) >= self.medium_interval);
        let slow_due = self.last_slow.is_none_or(|t| now.duration_since(t) >= self.slow_interval);

        if fast_due {
            let _ = provider.sample_fast();
            self.last_fast = Some(now);
            outcome.fast_sampled = true;
        }
        if medium_due {
            let _ = provider.sample_thermal();
            self.last_medium = Some(now);
            outcome.thermal_sampled = true;
        }
        if slow_due {
            let _ = provider.sample_storage();
            self.last_slow = Some(now);
            outcome.storage_sampled = true;
        }

        outcome.should_redraw = self.dirty || fast_due || medium_due || slow_due;
        self.dirty = false;
        outcome
    }

    /// Instant of the next tier deadline; callers sleep until this instant.
    pub fn next_deadline(&self, now: Instant) -> Instant {
        let mut next = now + self.slow_interval;

        let fast_interval = self.effective_fast_interval();
        if let Some(t) = self.last_fast {
            let deadline = t + fast_interval;
            if deadline < next {
                next = deadline;
            }
        } else {
            next = now;
        }

        if let Some(t) = self.last_medium {
            let deadline = t + self.medium_interval;
            if deadline < next {
                next = deadline;
            }
        } else {
            next = now;
        }

        if let Some(t) = self.last_slow {
            let deadline = t + self.slow_interval;
            if deadline < next {
                next = deadline;
            }
        } else {
            next = now;
        }

        next
    }
}

impl Default for MultiRateScheduler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn ema_default_alpha() {
        let f = EmaFilter::default();
        assert!(approx(f.alpha(), 0.22));
    }

    #[test]
    fn ema_alpha_clamped_low() {
        let f = EmaFilter::new(0.05);
        assert!(approx(f.alpha(), 0.15));
    }

    #[test]
    fn ema_alpha_clamped_high() {
        let f = EmaFilter::new(0.50);
        assert!(approx(f.alpha(), 0.30));
    }

    #[test]
    fn ema_math() {
        let mut f = EmaFilter::new(0.25);
        let s1 = f.next(10.0);
        assert!(approx(s1, 10.0)); // state None -> returns x
        let s2 = f.next(20.0);
        assert!(approx(s2, 0.25 * 20.0 + 0.75 * 10.0));
    }

    #[test]
    fn multi_rate_interval_separation() {
        let mut sched = MultiRateScheduler::new();
        let now = Instant::now();
        let provider = MockTelemetryProvider::default();

        // First tick: all tiers due.
        let o = sched.tick(now, &provider);
        assert!(o.fast_sampled);
        assert!(o.thermal_sampled);
        assert!(o.storage_sampled);

        // Immediately after, nothing is due (except dirty is false).
        let o2 = sched.tick(now, &provider);
        assert!(!o2.fast_sampled);
        assert!(!o2.thermal_sampled);
        assert!(!o2.storage_sampled);
        assert!(!o2.should_redraw);
    }

    #[test]
    fn idle_throttling() {
        let mut sched = MultiRateScheduler::new();
        sched.set_idle(true);
        let now = Instant::now();
        let provider = MockTelemetryProvider::default();

        let o = sched.tick(now, &provider);
        assert!(o.fast_sampled);

        // Next fast deadline should be the idle interval (10s), not 1500ms.
        let deadline = sched.next_deadline(now);
        let expected = now + std::time::Duration::from_millis(10_000);
        assert!((deadline - expected).as_secs_f32().abs() < 0.01);
    }

    #[test]
    fn device_event_dirty_flag() {
        let mut sched = MultiRateScheduler::new();
        let now = Instant::now();
        let provider = MockTelemetryProvider::default();

        sched.push_device_event(DeviceEvent::DisplayChanged);
        assert!(sched.is_dirty());

        let o = sched.tick(now, &provider);
        assert!(o.should_redraw);
        assert!(!sched.is_dirty());
    }

    #[test]
    fn zero_redraw_when_unchanged() {
        let mut sched = MultiRateScheduler::new();
        let now = Instant::now();
        let provider = MockTelemetryProvider::default();

        // Consume the initial due tick.
        let _ = sched.tick(now, &provider);

        // Advance just under the fast interval; nothing due, not dirty.
        let later = now + std::time::Duration::from_millis(1400);
        let o = sched.tick(later, &provider);
        assert!(!o.should_redraw);
    }
}
