# Zen Pulse — Public Community Roadmap

Zen Pulse is built as a modular, 100-year desktop platform where **visual charms** and **functional micro-widgets** snap cleanly onto a `0.00%` idle-CPU Rust core.

## Shipped (`v0.1` – `v0.4`)
- [x] Pure-Rust multi-rate Nyquist core + EMA smoothing (`core-telemetry`)
- [x] Native Win32 telemetry + `0 Hz` `WM_DEVICECHANGE` kernel watcher (`device-graph`)
- [x] Sub-10ms local diagnostics (`top_processes`, `port_audit`, `net_pulse`, `storage_doctor`)
- [x] Pure-Rust MCP 2.0 Server (`stdio` + Bearer `--http`) for Claude, Antigravity, Cursor, ChatGPT (`zen-mcp`)
- [x] Pomodoro + procedural Win32 `winmm` Binaural/Brown/Pink DSP (`focus-audio`)
- [x] 4 W3C Design Token themes (`Nile Dusk`, `Siwa Linen`, `Washi Dark`, `Cairo Sand`) + 3 Personas + standalone **Theme & Charm Studio** (`studio/index.html`)
- [x] Dual Windows packaging: Portable ZIP + 1-click User Installer with System Tray & App Icon

## Open for Community Contributors (`Good First Issues`)
- [ ] **Quick Notes Micro-Widget (`crates/notes-charm`):** 1-click scratchpad drawer saved as plain local Markdown (`~/.zen-pulse/notes.md`).
- [ ] **Windows Native SMTC Media Bar:** Optional Now-Playing + Play/Pause/Next for Spotify, Anghami, YouTube Music, and Chrome (zero OAuth!).
- [ ] **Magnetic Side-Charms Renderer:** Render community SVG/vector charms (Cairo Cat, Geometric Fanoos, Lotus, Audio Wave) snapped onto the left/right/top edges of the capsule.
- [ ] **Local Rolling Baseline Rhythm (`rhythm.json`):** Learn your machine's normal hourly CPU/RAM baseline and alert only on true anomalies.
- [ ] **macOS Provider (`PlatformTelemetryProvider` + Menu Bar)**
- [ ] **Linux Provider (`PlatformTelemetryProvider` + Wayland/X11 layer-shell)**
- [ ] **Signed Releases (Azure Trusted Signing)** for zero Windows SmartScreen warnings.
