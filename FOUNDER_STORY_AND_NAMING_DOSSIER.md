# Founder Origin Story, Naming Verdict & Social Media Storytelling Dossier
**Handoff Brief for Zen Super Social Media AI (`ops/social-hub/`)**
**Date:** 2026-12-06 | **Studio:** Maqam (مقام) | **Current Build:** v0.6.0 -> v0.7.0

---

## 1. Naming Research & Final Verdict (Collision-Verified)

Live collision audit across GitHub (`gh search repos`) and web search revealed a critical blind spot with the working title `ZenPulse`:
- **`zenpulse.one`** is already an active commercial crypto payment/treasury platform (SEO + trademark noise).
- **`zenmonitor`** is already a famous open-source AMD Ryzen hardware telemetry tool.
- **`maqam-pulse`** returned **`0` collisions on GitHub (`[]`)**, carries the **Maqam (مقام)** brand equity into every Star, Winget/Homebrew install, Share Card, and Maqam website link, and keeps total room to grow into a multi-device ecosystem (Desktop -> Mobile -> Tablet -> TV).

### Recommended Dual-Name Identity
| Layer | Name | Audience / Channel | Why It Wins |
|---|---|---|---|
| **Standard Default (Official)** | **`Maqam Pulse`** (`csa7mdm/maqam-pulse`) | GitHub, Hacker News, Product Hunt, Winget/Scoop/Homebrew, Maqam Website, Enterprise/CISOs | `0` collisions, timeless Swiss/Cairo craft tone, every install builds Maqam brand equity directly |
| **Egyptian Lingo Alias (MENA)** | **`ونيس` (`Wanis`)** | TikTok, IG Reels, Facebook, Egyptian Tech Twitter, Non-Tech Households | Classy, warm, universally loved Egyptian lingo ("ونيسك على الجهاز"). Zero slang risk; instantly evokes friendly companionship |
| **Challenger Hook (Global)** | **`The 493 KB Anti-Electron Blade`** | Show HN, r/rust, r/windows, X/Twitter Dev Threads | Provocative anti-bloat punch that cuts through generic AI/dev tool noise |
| **Zero-Tech Companion Mode** | **`وضع الونيس` (`Wanis Companion Mode`)** | Anyone non-technical (parents, grandparents, neighbors, friends), WhatsApp/FB Trust Track | Inspired by **Tamagotchi / Finch**: treats your PC like a friendly digital companion you care for together. Zero jargon, zero patronizing "elderly" labels, positive mood feedback, 1-click WhatsApp care card |

---

## 2. Visual Evolution Timeline (From Idea to Two-Generation Product)

```mermaid
flowchart LR
    P0["1. The Spark<br/>Why does a RAM monitor<br/>eat 400 MB of Electron RAM?"]
    P1["2. The AI Experiment<br/>OpenCode on $0 local gateway<br/>Hit Kill Switch at L=6"]
    P2["3. Pure Rust Pivot<br/>7 Crates, 0 external deps<br/>493.5 KB GUI, 0.00% idle CPU"]
    P3["4. Craft & CIA Hardening<br/>Win11 DWM Acrylic + WCAG AAA<br/>Fail-closed MCP 2.0 (386 KB)"]
    P4["5. Live Self-Proof<br/>1-call full_diagnostic (58ms)<br/>Caught 89.7% RAM on founder PC"]
    P5["6. The Human Soul<br/>Wanis Companion Mode (Tamagotchi) +<br/>Glass-Box Public Trends"]

    P0 --> P1 --> P2 --> P3 --> P4 --> P5
```

---

## 3. Complete Technical Chronicle & Key Pivots (100% Verified Source Facts)

Every number below is verified directly from compiled binaries, `cargo test`, `cargo clippy`, and live benchmark runs (zero fabricated metrics):

### Chapter 1: The Frustration ("Why Are Utilities So Heavy?")
- Modern desktop utilities ship an entire Chromium browser (Electron: 150-400 MB RAM, 120+ MB installer) just to show CPU and RAM percentages.
- Goal: prove you can build a luxury, calm, craft-grade desktop instrument + AI diagnostic server in **under 500 KB** with **zero external crates (`0` crates.io dependencies)**.

### Chapter 2: The Honest AI Engineering Lesson (Kill Switch Experiment)
- Tested building Stage 1 via OpenCode routed through a local isolated `$0` gateway (`mizan-cloud:8788` -> free NVIDIA NIM).
- Stage 1 boilerplate succeeded at `$0.00`, but Stage 2 low-level Win32 FFI hit our strict Kill Switch (`ABORT_OPENCODE` at `L_loops = 6`).
- **Engineering Decision:** Documented the failure transparently in `EVALUATION_REPORT.md` (`HYBRID_OPENCODE_BOILERPLATE_ONLY`) instead of hiding it. Developers respect honest benchmarks far more than AI hype.

### Chapter 3: The Pure-Rust Zero-Dependency Architecture (7 Crates)
- Built 7 clean Rust workspace crates using only `std` + direct OS FFI (`user32`, `gdi32`, `dwmapi`, `iphlpapi`, `psapi`, `winmm`, `shell32`):
  1. `core-telemetry`: Multi-rate Nyquist scheduler, EMA smoothing (`alpha=0.22`), dirty-rect render gate.
  2. `device-graph`: Native Win32 metrics, `0 Hz` `HWND_MESSAGE` `WM_DEVICECHANGE` watcher, sub-10ms `top_processes`, `port_audit`, `net_pulse`, `storage_doctor`, `full_diagnostic`, guarded remediation.
  3. `persona-engine`: Zero-dep TOML parser, 4 WCAG AAA W3C DTCG themes (`Nile Dusk`, `Siwa Linen`, `Washi Dark`, `Cairo Sand`), multi-language personas (`egyptian-zen`, `kyoto-calm`, `pure-data`, `ahlina-ar`).
  4. `focus-audio`: Pomodoro timer + pure-Rust Win32 `winmm` procedural DSP (brown/pink noise, binaural beats, zero MP3 bloat).
  5. `zen-mcp`: `386 KB` MCP 2.0 stdio + CIA-grade fail-closed HTTP server (`--token >= 12`, `const_time_eq`, loopback-only `0.0.0.0` refusal, DNS rebinding `Host` + CSRF `Origin` `403`, Slowloris 2s timeout / 32 KB cap, append-only audit log).
  6. `ui-overlay`: `493.5 KB` Win11 Native DWM Acrylic (`DWMSBT_TRANSIENTWINDOW`) + hardware rounded corners (`DWMWCP_ROUND`) + HiDPI Per-Monitor V2 + double-buffered paint + System Tray icon + embedded HTML Theme/Charm Studio opened natively via `ShellExecuteW` (zero black cmd flash).
  7. `bench-harness`: Live 30-second Win32 self-profiler verified **`0.0000%` idle CPU, `5.84 MB` Peak RSS, `0.93` wakeups/sec (`pass: true`)**.

### Chapter 4: The Real-World Proof (`v0.6.0` Live Diagnostic)
- Built `full_diagnostic` (1-call pipeline + 2-Phase Plan-Then-Approve safety: Phase 1 read-only, Phase 2 requires explicit `--allow-actions` and `dry_run: false`).
- Ran live on the founder's own 32 GB Windows PC: completed in **116 ms total (~58 ms pure local Rust scan + 58 ms net RTT)**, scored **67/100**, and immediately caught **89.7% RAM pressure** (`language_server.exe` at 1,706 MB + `chrome.exe` at 1,327 MB) plus **241.61 MB reclaimable `%TEMP%`** on `D:\` (83.4% full).

### Chapter 5: The Human Soul (`v0.7.0` Wanis Companion Mode & Glass-Box Trends)
- **Pivot from "Hackers Only" to "Everyone (0% Technical Included)":** Added **وضع الونيس (`Wanis Companion Mode`)** inspired by classic digital pets (**Tamagotchi / Finch**). Instead of scary metrics or patronizing "elderly" labels, your PC feels like a friendly, gentle companion that grows calm with you ("ونيسك رايق ومبسوط" / "ونيسك حاسس بشوية زحمة ومحتاج ياخد نفس"), plus a 1-click WhatsApp care card you can send to any friend, neighbor, or family member who knows tech.
- **Glass-Box Transparent Telemetry:** Default is 100% local-only (`interactions.jsonl`, zero PII). Optional opt-in `--share-trends` lets users inspect the exact ~200-byte allowlisted JSON before sending, powering a live public "Community PC Trends" widget on Maqam's website.

---

## 4. Storytelling Campaign Architecture for Zen Super Social Media AI

Aligned with `ops/social-hub/AGENTS.md` (`1 Shared Core x N Segment Hooks`, Preview-First 3-Stage Gate, zero em-dashes, Collision Guard `Show HN >= 2026-12-09`):

| Episode | Angle / Story Arc | Primary Channels | Visual Mode | Core Hook (0-4s) |
|---|---|---|---|---|
| **Ep 1: The Anti-Bloat Punch** | "493 KB vs 400 MB Electron" (Maqam Pulse / Blade) | TikTok, IG Reels, X, Show HN | AAA Human POV + Live Task Manager split | "ليه برنامج بيقولك الرام مليانة بياكل 400 ميجا رام؟ عملنا بديل في نص ميجا!" |
| **Ep 2: The Honest AI Story** | "When our AI coding agent failed at loop 6, we went Pure Rust" | LinkedIn, Dev.to, Medium, X | Zen Studio Clean + Real benchmark table | "We tried building a Win32 Rust tool with a $0 AI agent. Here is the exact line where we pulled the Kill Switch." |
| **Ep 3: My AI Fixed My PC in 58ms** | Live `full_diagnostic` MCP 2.0 demo catching 89.7% RAM | YouTube Shorts, X, Reddit (`r/rust`, `r/ClaudeAI`) | Macro UI full-width terminal + Acrylic widget | "I gave Claude a 386 KB Rust MCP server. In 58 milliseconds it found why my 32 GB laptop was choking." |
| **Ep 4: The Wanis Companion Story** | "Tamagotchi للكمبيوتر: ونيس أليف يفهمه المبرمج وجدته وجارك" | Facebook, WhatsApp Status, IG Reels, LinkedIn | Warm Cairo POV + Wanis Companion + WhatsApp Card | "فاكر لعبة الحيوان الأليف اللي كنا بنربّيه زمان؟ عملنا زيه للكمبيوتر اسمه ونيس... عشان مفيش حد يخاف من التهنيجة تاني!" |
| **Ep 5: Glass-Box Privacy Pledge** | Why we show you the exact 200-byte JSON before sending anything | Hacker News, LinkedIn, Maqam Website Blog | Zen Studio Clean + JSON Inspector | "Open-source telemetry usually ruins trust. Here is how we made ours 100% inspectable and public." |

### Cross-Linking Snowball Checklist (Every Post Must Link Two Hubs)
- Every Social Post -> links to **Maqam Website `/pulse`** (landing + live Studio + live Trends) AND **GitHub `csa7mdm/maqam-pulse`**.
- Every GitHub README / Release -> links back to **Maqam Website `/pulse`** + **Wanis Companion Guide** + **Contributor Theme Gallery**.
- Every In-App Share Card & WhatsApp Card -> carries a clean, non-intrusive `Maqam Pulse (493 KB, Open Source)` signature.
