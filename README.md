<div align="center">
  <img src="assets/zen-pulse-icon.svg" width="88" height="88" alt="Maqam Pulse" />
  <h1>Maqam Pulse <small>(مقام بلس · ونيس)</small></h1>
  <p><strong>Ultra-lightweight, zero-bloat, pure-Rust desktop companion — System Health, 1-Call &lt;60ms MCP 2.0 Diagnostics, Pomodoro Focus DSP, and Wanis (ونيس) Friendly Mode for everyone.</strong></p>
  <p>
    <code>~548 KB GUI</code> · <code>~395 KB MCP</code> · <code>0.00% Idle CPU</code> · <code>5.8 MB RAM</code> · <code>Zero Electron</code> · <code>Zero External Crates</code>
  </p>
</div>

---

## Why Maqam Pulse?

Most desktop monitors either eat **250+ MB of RAM** (Electron) or scream at you with jarring alerts and cryptic tech jargon.

**Maqam Pulse** is built for **two worlds at once** — elite developers AND zero-technical everyday people (parents, grandparents, neighbors, friends):
- **Peripheral Calm Capsule (Win11 Native DWM Acrylic):** Floats quietly anywhere on your screen with a live **Nile Pulse Sparkline** and **EMA-smoothed** metrics (`75%` fewer redraws).
- **Wanis Companion Mode (`ونيس`):** Inspired by Tamagotchi/Finch gentle digital companionship — zero scary jargon, warm mood feedback, and a **1-click WhatsApp Care Card** (`--wanis` or Right-Click -> *Wanis Companion*) so nobody ever has to take a blurry phone photo of an error screen again.
- **1-Call Pure-Rust Full Diagnostic & MCP 2.0 (`zen-pulse-mcp.exe`):** Run `zen-pulse-mcp --diagnose` or connect via `scripts\connect-mcp.ps1` to **Claude Desktop/Code, Antigravity, Cursor, OpenCode (`stdio`)**, and **ChatGPT Apps (`--http` fail-closed Bearer)**. Returns a `0–100` health score + 2-Phase Plan-Then-Approve remediation (`dry_run: true` by default).
- **Glass-Box Privacy Pledge:** 100% local-only by default (`0` outbound packets). Inspect the exact ~200-byte zero-PII JSON anytime via `zen-pulse-mcp --preview-trends`.
- **Focus & Procedural Soundscapes:** Built-in 25m Pomodoro (`Ctrl+Alt+P`) + pure-Rust procedural **Brown/Pink Noise & 10/14/40 Hz Binaural Beats** (`0%` CPU when off).
- **Modular Theme & Charm Studio (`studio/index.html`):** Ships with **4 WCAG AAA W3C Design Token themes** (`Nile Dusk`, `Siwa Linen`, `Washi Dark`, `Cairo Sand`) + **3 Personas** (`Egyptian Zen — عربي مصري`, `Kyoto Calm`, `Pure Data`) + an interactive browser Studio to design & export your own 15-line `.toml` packs!

---

## Quick Start (Windows x64)

### Option A — 1-Click Installer (Recommended)
1. Download `zen-pulse-v0.7.0-windows-x64-installer.zip` from [Releases](https://github.com/csa7mdm/maqam-pulse/releases).
2. Extract and double-click **`INSTALL.cmd`** (no Admin/UAC prompt required).
3. Installs cleanly, adds **Start Menu** & **Desktop** shortcuts, adds `zen-pulse-mcp` to `PATH`, and launches **Maqam Pulse** + **Studio**!

### Option B — Portable Edition (USB / Zero Install)
1. Download `zen-pulse-v0.7.0-windows-x64-portable.zip`, extract anywhere, and double-click **`zen-pulse.exe`**.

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
