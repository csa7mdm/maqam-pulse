<div align="center">

[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/csa7mdm/maqam-pulse/badge)](https://scorecard.dev/viewer/?uri=github.com/csa7mdm/maqam-pulse)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/18984/badge)](https://www.bestpractices.dev/projects/18984)
[![Maqam Pulse MCP server](https://glama.ai/mcp/servers/csa7mdm/maqam-pulse/badges/score.svg)](https://glama.ai/mcp/servers/csa7mdm/maqam-pulse)
  <img src="assets/zen-pulse-icon.svg" width="76" height="76" alt="Maqam Pulse Icon" />
  <h1>Maqam Pulse <small>(مقام بلس · ونيس)</small></h1>
  <p><strong>A 548 KB pure-Rust desktop companion: calm system health, 58ms local MCP 2.0 diagnostics for AI agents, and Wanis (ونيس) zero-jargon mode for everyone.</strong></p>

  <p>
    <strong>🇬🇧 English</strong> · <a href="README.ar.md">🇪🇬 العربية (Arabic)</a>
  </p>

  <p>
    <a href="https://github.com/csa7mdm/maqam-pulse/releases/latest"><img src="https://img.shields.io/github/v/release/csa7mdm/maqam-pulse?style=flat-square&color=0ea5e9" alt="Latest Release" /></a>
    <a href="https://github.com/csa7mdm/maqam-pulse/releases"><img src="https://img.shields.io/github/downloads/csa7mdm/maqam-pulse/total?style=flat-square&color=0f766e&label=downloads" alt="Downloads" /></a>
    <a href="https://github.com/csa7mdm/maqam-pulse/stargazers"><img src="https://img.shields.io/github/stars/csa7mdm/maqam-pulse?style=flat-square&color=eab308&logo=github" alt="GitHub stars" /></a>
    <a href="https://github.com/csa7mdm/maqam-pulse/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/csa7mdm/maqam-pulse/ci.yml?style=flat-square" alt="CI Status" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0%20%2B%20Commercial-E5C07B?style=flat-square" alt="License" /></a>
    <img src="https://img.shields.io/badge/Dependencies-0%20External%20Crates-2DD4BF?style=flat-square" alt="Zero Dependencies" />
    <img src="https://img.shields.io/badge/Idle%20CPU-0.00%25-22C55E?style=flat-square" alt="0% Idle CPU" />
  </p>

  <br />
  <img src="assets/maqam-pulse-hero.svg" alt="Maqam Pulse Hero — Developer MCP Mode & Wanis Companion Mode" width="100%" />
</div>

---

## 🎬 Live Desktop Capture

Real unedited frames captured directly from `zen-pulse.exe` running on Windows 11 (Native DWM Acrylic across `Nile Dusk`, `Siwa Linen`, and `Cairo Sand` Egyptian Arabic themes + live Pomodoro):

<p align="center">
  <img src="assets/maqam-pulse-demo.gif" alt="Maqam Pulse Live Desktop Demo GIF" width="460" />
</p>

---

## ⚡ 30-Second Quick Start (Windows x64)

**Option 1 — 1-Click Installer (No Admin/UAC required):**
1. Download [`zen-pulse-v1.0.0-windows-x64-installer.zip`](https://github.com/csa7mdm/maqam-pulse/releases/latest)
2. Extract and double-click **`INSTALL.cmd`** -> launches **Maqam Pulse** + **Theme Studio** and adds `zen-pulse-mcp` to `PATH`.

**Option 2 — 1-Click Claude Desktop Extension (`.mcpb`, 209 KB, zero JSON):**
Download [`maqam-pulse-v1.0.0.mcpb`](https://github.com/csa7mdm/maqam-pulse/releases/latest) and drag-and-drop into **Claude Desktop -> Settings -> Extensions**.

**Option 3 — Portable Edition (Zero install / USB-ready):**
Download [`zen-pulse-v1.0.0-windows-x64-portable.zip`](https://github.com/csa7mdm/maqam-pulse/releases/latest), unzip anywhere, and double-click **`zen-pulse.exe`**.

> **Running Maqam Pulse or `zen-pulse-mcp` on Windows 11?** If the 58ms local diagnostic or desktop widget earned a spot on your taskbar, a [GitHub star](https://github.com/csa7mdm/maqam-pulse/stargazers) helps other builders find it (and [open an issue](https://github.com/csa7mdm/maqam-pulse/issues/new) if a hardware sensor misreads).

**Option 4 — Instant CLI Diagnostic, Network Doctor & Bluetooth Bridge:**
```powershell
# 1-call full PC diagnostic (~58ms local Rust scan, real-time 60ms CPU delta)
zen-pulse-mcp --diagnose

# Deep Network Doctor (Router vs ISP vs DNS + offline MAQAM-RESCUE code)
zen-pulse-mcp --net-doctor

# Bluetooth Offline Rescue Bridge status (pure Win32, <5ms)
zen-pulse-mcp --bluetooth

# Friendly Wanis (ونيس) WhatsApp care card for non-technical users
zen-pulse-mcp --wanis

# Auto-detect & wire Claude Desktop, Cursor, and Antigravity (dry-run preview first!)
pwsh -File scripts\connect-mcp.ps1
pwsh -File scripts\connect-mcp.ps1 -Apply
```

---

## 📊 Why Maqam Pulse? (Verified Benchmarks vs Alternatives)

Most system monitors either ship an entire Chromium browser (**150–400 MB RAM** just to tell you your RAM is full) or expose raw terminal jargon that terrifies non-technical users.

| Metric | Electron Utilities | Windows Task Manager | Terminal Monitors (`btop`/`bottom`) | **Maqam Pulse (`v0.7.0`)** |
|---|---:|---:|---:|---:|
| **Binary Size** | 120–180 MB | OS Built-in | 3–8 MB | **`548 KB` GUI / `395 KB` MCP** |
| **Peak RAM (Live)** | 150–400 MB | 35–80 MB | 10–25 MB | **`5.84 MB`** |
| **Idle CPU (30s Live)** | 1.5–4.0% | 1.0–3.0% | 0.5–1.5% | **`0.0000%`** (`0.93` wakeups/s) |
| **External Dependencies** | 800+ npm pkgs | Closed OS | 30–90 crates | **`0` external crates** (Pure `std` + OS FFI) |
| **Native AI MCP 2.0 Server** | No | No | No | **Yes (`<60ms` 1-call `full_diagnostic`)** |
| **Non-Technical Mode** | No | No | No | **Yes (`Wanis / ونيس` + 1-click WhatsApp Card)** |
| **Default Outbound Network** | Telemetry | Telemetry | None | **`0` packets (Glass-Box Opt-In Preview)** |

---

## 🏛️ How It Works (Zero-Bloat Architecture)

```mermaid
flowchart LR
    subgraph OS["Native OS Layer (0 External Crates)"]
        K1["Win32 Metrics<br/>CPU · RAM · Battery · Drives"]
        K2["0 Hz Device Hooks<br/>WM_DEVICECHANGE"]
        K3["Win32 Diagnostics<br/>Processes · TCP Ports · Net"]
    end

    subgraph CORE["Pure-Rust Workspace (7 Crates)"]
        S["Nyquist Scheduler +<br/>EMA Smoother (alpha=0.22)"]
        D["full_diagnostic()<br/>0-100 Score + 2-Phase Plan"]
        P["Persona & W3C DTCG<br/>4 WCAG AAA Themes"]
        A["Procedural DSP Audio<br/>Brown/Pink/Binaural"]
    end

    subgraph SURFACES["Two-World Experience"]
        UI["Win11 DWM Acrylic Capsule<br/>548 KB · System Tray · Studio"]
        W["Wanis Companion (ونيس)<br/>0% Jargon · WhatsApp Card"]
        MCP["MCP 2.0 Server (395 KB)<br/>Claude · Cursor · Antigravity"]
    end

    K1 --> S --> UI
    K2 --> UI
    P --> UI
    A --> UI
    K3 --> D --> MCP
    D --> W
```

---

## 🌍 Built for Two Worlds

### 1. For Developers & AI Agents
- **1-Call `full_diagnostic` (`<60ms` local scan):** Returns `health_score (0–100)`, top RAM consumers, listening TCP ports, internet latency, reclaimable `%TEMP%`, and a **2-Phase Plan-Then-Approve** remediation plan (`dry_run: true` by default; mutating tools disabled unless started with `--allow-actions`).
- **CIA-Grade Hardened Local HTTP (`--http`):** Fail-closed `--token >= 12` with constant-time comparison, loopback-only bind enforcement (`0.0.0.0` refused), DNS rebinding `Host` + CSRF `Origin` `403` guards, Slowloris timeouts, and append-only `mcp-audit.jsonl`.
- **Peripheral Calm + Focus DSP:** Win11 Native DWM Acrylic capsule with Nile Pulse sparkline, 25m Pomodoro (`Ctrl+Alt+P`), and pure-Rust procedural Brown/Pink noise & Binaural beats (`0%` CPU when muted).
- **Embedded Theme & Charm Studio:** Right-click -> *Open Theme & Charm Studio* (opens natively via Win32 `ShellExecuteW`, zero black cmd flash) to craft & export 15-line `.toml` packs.

### 2. For Everyone Else — Wanis Companion Mode (`ونيس`)
Inspired by classic digital companions (**Tamagotchi / Finch**), **Wanis** turns intimidating PC troubleshooting into a warm, friendly experience for parents, grandparents, neighbors, and non-technical friends:
- **Zero Jargon, Zero Panic:** Friendly mood & calm advice (*"ونيسك رايق ومبسوط"* or *"ونيسك حاسس بشوية زحمة ومحتاج ياخد نفس"*).
- **1-Click WhatsApp Care Card:** Right-click -> **`Wanis Companion: Copy Care Card for WhatsApp (ونيس)`** copies a crystal-clear Arabic status + compact technical footer straight to the clipboard — no more blurry phone photos of error screens!

---

## 🔍 Glass-Box Privacy Pledge

Maqam Pulse sends **zero network packets by default**. All feature counters stay 100% local in `%LOCALAPPDATA%\zen-pulse\interactions.jsonl` with **zero PII** (no IPs, no hostnames, no usernames, no file paths, no process names).

Inspect the exact allowlisted JSON anytime before ever sharing anything:
```powershell
zen-pulse-mcp --preview-trends
```

---

## 🛠️ CLI & MCP Tool Reference

| Command / MCP Tool | What It Does |
|---|---|
| `zen-pulse-mcp --diagnose` / `full_diagnostic` | **Recommended first call:** 1-call full PC diagnostic + 0–100 score + safe remediation plan |
| `zen-pulse-mcp --wanis` / `wanis_companion_card` | Friendly Arabic/EN Wanis Companion WhatsApp care card |
| `zen-pulse-mcp --preview-trends` / `trends_preview` | Inspect exact allowlisted zero-PII trends JSON (`network_sent: false`) |
| `top_processes` / `port_audit` / `net_pulse` / `storage_doctor` | Sub-10ms targeted Win32 diagnostics |
| `focus_session` | Control Pomodoro timer (`status \| start \| pause \| stop`) |
| `kill_user_process` / `clean_temp_safe` | Guarded Phase-2 actions (requires `--allow-actions`, defaults to `dry_run: true`) |

---

## 🤝 Build from Source & Contribute (3 Seconds!)

Zero external crates means `cargo build --release` works completely offline in ~3 seconds:
```powershell
git clone https://github.com/csa7mdm/maqam-pulse.git
cd maqam-pulse
cargo test --workspace
cargo build --release
```

Want to contribute a **Theme**, **Persona**, or **Soundscape**? Drop a 15-line `.toml` in [`packs/`](packs/) or publish directly on the live [**Central Zen Marketplace (`/market`)**](https://maqam-pulse-relay.safy-eg.workers.dev/market) (YouTube, Spotify & Anghami official embeds + community D1 ratings + Web Audio ambient mixer). See [CONTRIBUTING.md](CONTRIBUTING.md), [ARCHITECTURE.md](ARCHITECTURE.md), [ROADMAP_LIVING_COMPANION.md](ROADMAP_LIVING_COMPANION.md), and [SECURITY.md](SECURITY.md).

### 🎵 Founding Audio Contributors
- **MOODFORM ([`@MOODFORMsound`](https://www.youtube.com/@MOODFORMsound))** — Founding Focus Audio Contributor (*Deep Focus Pomodoro Vol. 01*, neuro-safe `-16 LUFS` studio flow stems & live YouTube sanctuary sessions).

---

## 📄 License
Dual-licensed under **AGPL-3.0** (free for personal & open-source use) and a **Commercial License** ([COMMERCIAL.md](COMMERCIAL.md)). Crafted with care by **Maqam (مقام)**.

---

## Maqam & Mizan Open-Source Ecosystem

Part of the zero-bloat, production-hardened AI infrastructure suite built by [Ahmed Mustafa (`csa7mdm`)](https://github.com/csa7mdm):

| Project | Role | Measured Proof |
|---|---|---|
| [**a2a-gateway**](https://github.com/csa7mdm/a2a-gateway) | Rust A2A v1.0 + MCP 2.0 edge gateway | `973.6 RPS` in `13.5 MB` RAM · OpenSSF Scorecard |
| [**langextract-core**](https://github.com/csa7mdm/langextract-core) | Zero-unsafe Rust/PyO3 drop-in for `google/langextract` | `153.8x` faster (`15.35s -> 99.8ms`) · `360 KB` |
| [**maqam-proof**](https://github.com/csa7mdm/maqam-proof) | Zero-knowledge RFC 3161 / OTS / C2PA proof engine | `55,944 RPS` SQLite WAL · `92.4 KB` WASM |
| [**mizan (`mizan-os`)**](https://github.com/csa7mdm/mizan) | Local-first 5-agent control plane & SQLite FTS5 MCP hub | `94%` prefix token cut · `1,142` npm/wk |
| [**maqam-pulse**](https://github.com/csa7mdm/maqam-pulse) | Pure-Rust zero-dep Windows monitor + Cloudflare MCP hub | `565 KB` binary (`0` crates) |
| [**DotNetDevMCP**](https://github.com/csa7mdm/DotNetDevMCP) | Roslyn compiler-level MCP server for .NET solutions | `1,564` NuGet downloads · `.NET 10` |
| [**Safy**](https://claude.ai/directory/connectors/safy) | Official Claude Connector + RTL budgeting PWA | `#16 / 3,055` Finance MCPs on Serverdex |

<!-- maqam-suite:start -->
---

## Part of the Maqam Local-First Suite

> If **`maqam-pulse`** saved you time, tokens, or debugging hours, a **Star** helps other engineers discover it.

| Tool | What It Solves | Quickstart |
| :--- | :--- | :--- |
| [mizan](https://github.com/csa7mdm/mizan) | 94% fewer prefix tokens across 5 AI coding agents (Node 24 + SQLite FTS5 MCP) | `npx mizan-os` |
| [a2a-gateway](https://github.com/csa7mdm/a2a-gateway) | 973.6 RPS in 13.5 MB RAM Rust A2A v1.0 + MCP 2.0 edge gateway | `cargo install a2a-gateway` |
| [DotNetDevMCP](https://github.com/csa7mdm/DotNetDevMCP) | 32 Roslyn compiler-backed .NET 10 tools for AI coding agents | `dotnet tool install -g DotNetDevMCP` |
| [langextract-core](https://github.com/csa7mdm/langextract-core) | 153x faster zero-unsafe Rust source grounding (Arabic + CJK) | `pip install langextract-core` |
| [maqam-proof](https://github.com/csa7mdm/maqam-proof) | Offline zero-knowledge Proof-of-Creation (Rust + WASM + RFC 3161) | [maqam.dev](https://maqam.dev) |
| [maqam-pulse](https://github.com/csa7mdm/maqam-pulse) *(this repo)* | 801 KB pure-Rust zero-crate Win11 calm monitor & WASAPI spectrum | [Releases](https://github.com/csa7mdm/maqam-pulse/releases) |
| [rust-dev-mcp](https://github.com/csa7mdm/rust-dev-mcp) | 331.5 KB pure-Rust zero-dep MCP server for Rust codebases | `cargo install rust-dev-mcp` |

Built in Cairo by [Ahmed Mustafa](https://github.com/csa7mdm) · [maqam.dev](https://maqam.dev)
<!-- maqam-suite:end -->
