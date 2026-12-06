<div align="center">
  <img src="assets/zen-pulse-icon.svg" width="88" height="88" alt="Zen Pulse by Maqam" />
  <h1>Zen Pulse <small>by Maqam (مقام)</small></h1>
  <p><strong>Ultra-lightweight, zero-bloat, pure-Rust desktop calm instrument — System Health, 0 Hz Device Graph, Pomodoro Focus DSP, and Sub-10ms Local MCP Server.</strong></p>
  <p>
    <code>~490 KB Binary</code> · <code>0.00% Idle CPU</code> · <code>5.8 MB RAM</code> · <code>Zero Electron</code> · <code>Zero External Crates</code>
  </p>
</div>

---

## Why Zen Pulse?

Most desktop monitors either eat **250+ MB of RAM** (Electron) or scream at you with jarring alerts that break your flow state (costing **23+ minutes** per interruption).

**Zen Pulse** is built as a **100-year desktop companion**:
- **Peripheral Calm Capsule:** Floats quietly anywhere on your screen with a live **Nile Pulse Sparkline** and **EMA-smoothed** metrics (`75%` fewer redraws).
- **Zero-Polling OS Architecture:** Multi-rate Nyquist sampling (`1.5s` CPU/RAM, `4s` battery/thermals, `120s` storage) + **`0 Hz` Win32 kernel hooks** (`WM_DEVICECHANGE` / `WM_DISPLAYCHANGE`).
- **Focus & Procedural Soundscapes:** Built-in 25m Pomodoro (`Ctrl+Alt+P`) + pure-Rust procedural **Brown/Pink Noise & 10/14/40 Hz Binaural Beats** (`0%` CPU when off).
- **Sub-10ms Local AI Plug (`zen-pulse-mcp.exe`):** Plugs directly into **Claude Desktop/Code, Antigravity, Cursor, OpenCode (`stdio`)**, and **ChatGPT Apps (`--http` Bearer)** so your AI can answer *"What's eating my RAM?"*, *"Who's blocking port 3000?"*, or *"Is Wi-Fi down?"* in milliseconds.
- **Modular Soul & Theme Studio (`studio/index.html`):** Ships with **4 WCAG AAA W3C Design Token themes** (`Nile Dusk`, `Siwa Linen`, `Washi Dark`, `Cairo Sand`) + **3 Personas** (`Egyptian Zen — عربي مصري`, `Kyoto Calm`, `Pure Data`) + an interactive browser Studio to design & export your own 15-line `.toml` packs!

---

## Quick Start (Windows x64)

### Option A — 1-Click Installer (Recommended)
1. Download `zen-pulse-v0.4.0-windows-x64-installer.zip` from Releases.
2. Extract and double-click **`INSTALL.cmd`** (no Admin/UAC prompt required).
3. Installs to `%LOCALAPPDATA%\ZenPulse`, adds **Start Menu** & **Desktop** shortcuts, adds `zen-pulse-mcp` to `PATH`, and launches **Zen Pulse** + **Studio**!

### Option B — Portable Edition (USB / Zero Install)
1. Download `zen-pulse-v0.4.0-windows-x64-portable.zip`, extract anywhere, and double-click **`zen-pulse.exe`**.

### Option C — Build from Source (3 seconds, zero external crates!)
```powershell
cargo build --release --workspace
.\target\release\zen-pulse.exe
```

---

## Plug Into Your AI (Claude / Antigravity / Cursor / ChatGPT)

Add `zen-pulse-mcp.exe` to your MCP config:
```json
{
  "mcpServers": {
    "zen-pulse": {
      "command": "%LOCALAPPDATA%\\ZenPulse\\zen-pulse-mcp.exe",
      "args": ["--persona", "egyptian-zen"]
    }
  }
}
```
For **ChatGPT Apps / Remote HTTP**:
```powershell
zen-pulse-mcp.exe --http 127.0.0.1:7422 --token YOUR_SECRET
```
*(Optional guarded local actions like `kill_user_process` and `clean_temp_safe` are disabled by default — pass `--allow-actions` to opt in.)*

---

## Verified Performance Receipts (30s Live Win32 Release Benchmark)

| Metric | Hard Ceiling | **Zen Pulse Verified** |
| :--- | :--- | :--- |
| **Idle CPU %** | `<= 0.15%` | **`0.0000%`** |
| **Memory (Peak RSS)** | `<= 20.0 MB` | **`5.84 MB`** |
| **Wakeups / sec** | Event-driven | **`0.93 / sec`** |
| **Binary Size** | Ultra-thin | **`~500 KB` (Zero external crates!)** |
| **MCP 7-Call Roundtrip** | `< 500ms` | **`291 ms` total (incl. live internet RTT)** |

Run it yourself anytime: `cargo run --release -p bench-harness -- --duration 30 --live`

---

## Build With Us! (10-Minute Contributions Welcome)

Zen Pulse is designed so **designers, indie hackers, Rust beginners, and systems engineers** can all ship something meaningful in 10 minutes:

- **Designers & Creatives (No Rust Needed!):** Open [studio/index.html](studio/index.html), craft a new Theme, Egyptian/Global Persona, or Magnetic Charm (`.toml` / SVG), and submit a PR to `packs/` with your `@handle`!
- **Rust Beginners:** Help add new micro-widgets & charms from [ROADMAP.md](ROADMAP.md) (Quick Notes charm, Battery Wear check, Custom `.wav` soundscape packs).
- **Systems Engineers:** Implement `PlatformTelemetryProvider` for **macOS (Menu Bar)** or **Linux (Wayland/X11)** — see [ARCHITECTURE.md](ARCHITECTURE.md) & [CONTRIBUTING.md](CONTRIBUTING.md).

---

## Support & Licensing

- **Sponsor Open-Source Craft:** If Zen Pulse saves your RAM and your focus, consider sponsoring via `.github/FUNDING.yml` (GitHub Sponsors) or starring the repo!
- **Dual License:** Open-source under **AGPL-3.0-or-later** ([LICENSE](LICENSE)), with a clean Commercial License option ([COMMERCIAL.md](COMMERCIAL.md)) for proprietary/enterprise embedding.

*Crafted with calm precision by **Maqam (`مقام`)**.*
