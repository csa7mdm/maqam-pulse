# Maqam Pulse `v1.2.0` — Mizan End-to-End Execution Benchmark & Hang Diagnosis

> **Task Scope:** Ship optional `@handle` + PIN multi-device sync (`/app`), full OAuth 2.1 (`PKCE S256` + RFC 7591 DCR) for Claude Mobile & ChatGPT Mobile (`/mcp`), desktop widget & relay account-linking (`v1.2.0`), full 12-check live E2E verification, Rust test/clippy/release pipeline, and consolidated Mizan background-task hang diagnosis.

## 1. End-to-End Execution Benchmark (Mizan Suite Input)

| Metric | Measured Value | Evidence / Notes |
| --- | ---: | --- |
| **Wall-Clock Start (`T0`)** | `1796608848458` ms | `_scratch/v12_t0.txt` |
| **Wall-Clock End (`T1`)** | `1796609423617` ms | Measured after deploy + E2E + Rust release |
| **Total Wall-Clock Duration** | **575.2 s** (~9.6 min) | Includes 1 context compaction + 1 Worker deploy recovery + 1 Rust brace fix |
| **Live Cloudflare Worker Deploy** | **3.0 s** (`68,037` B) | `maqam-pulse-relay.safy-eg.workers.dev`, KV `RELAY_KV` bound |
| **Live E2E Verification Suite** | **12 / 12 PASS** (`3,109.5` ms total HTTP) | Zero-token Python script `_scratch/verify_v12_e2e.py` |
| **Live Client JS Syntax Gate** | **2 / 2 PASS** (`node --check RC=0`) | Verified on live `GET /app` and `GET /m/mq_founder_pc_2026_live` |
| **Rust Workspace Tests** | **28 / 28 PASS** (`0` failed) | `cargo test --workspace` (`0` external crates.io deps) |
| **Rust Clippy Gate** | **0 warnings** (`-D warnings`) | `cargo clippy --workspace --all-targets -- -D warnings` |
| **Release Desktop Binary** | **556 KB** (`569,856` B) | `zen-pulse.exe` built via `_scratch/release_target` |

### Live OAuth 2.1 + Account Hub E2E Latency Breakdown

| # | Check | Result | Latency (ms) |
| ---: | --- | --- | ---: |
| 1 | `html_js_check:/app` (`node --check`) | PASS | 219.7 |
| 2 | `html_js_check:/m/mq_founder_pc_2026_live` (`node --check`) | PASS | 232.6 |
| 3 | `GET /.well-known/oauth-authorization-server` | PASS | 201.6 |
| 4 | `GET /.well-known/oauth-protected-resource` | PASS | 203.5 |
| 5 | `POST /mcp` unauthenticated -> `401` + `WWW-Authenticate` | PASS | 196.7 |
| 6 | `POST /oauth/register` (RFC 7591 DCR -> `201`) | PASS | 254.7 |
| 7 | `POST /api/auth/login` (auto-create + SHA-256 salted PIN) | PASS | 411.0 |
| 8 | `POST /api/account/link-device` (`Founder-PC`) | PASS | 268.3 |
| 9 | `POST /oauth/authorize` (PKCE S256 code grant) | PASS | 261.5 |
| 10 | `POST /oauth/token` (PKCE S256 verifier check -> Bearer) | PASS | 431.3 |
| 11 | `POST /mcp` `fleet_devices` (Bearer, zero `pair_code`) | PASS | 220.6 |
| 12 | `POST /mcp` `full_diagnostic` (Bearer, live `Founder-PC`) | PASS | 208.0 |

---

## 2. Deep Background Task & Hang Diagnosis (Consolidated for Mizan)

### A. What Was Actually Running in This Session?
1. **Antigravity Background Task `task-1248` (HEALTHY — NOT HUNG):**
   - Command: `pwsh -NoProfile -ExecutionPolicy Bypass -File scripts\start-relay.ps1 -PairCode "mq_founder_pc_2026_live" -DeviceLabel "Founder-PC"`
   - Flag: `isDaemon: true`
   - **Root cause of perceived hang:** The UI shows `isDaemon: true` tasks as "running" indefinitely, indistinguishable from a stalled one-shot command. In reality, `task-1248` is intentionally pushing live telemetry every 30s and polling 2-Way mobile commands every 2.2s so `Founder-PC` stays online on `/m/mq_founder_pc_2026_live` and `/app`.
2. **Lingering User-Started Host Processes Observed (Left Untouched per Policy):**
   - `Get-Process` observed 6× `OpenCode` processes plus `opencode-cli` (`678s CPU, 109 MB`) and `opencode-pty` (`108s CPU`). These are user/IDE-spawned processes (not Antigravity background tasks) and were intentionally left untouched.

### B. The 5 Root Causes of Real Hangs Across Mizan Agent Sessions & Concrete Fixes

| # | Hang Pattern Observed | Root Cause | Mizan Prevention Rule (Actionable Fix) |
| ---: | --- | --- | --- |
| 1 | **Daemon vs Hung UI Ambiguity** (`task-1248`) | Long-lived relays/dev servers (`IsDaemon: true`) look identical to stuck commands in task lists. | Tag daemon summaries with `[DAEMON]` and always confirm with the user at session end whether to keep or stop each daemon. |
| 2 | **Interactive CLI Stdin EOF Stall** (`opencode`, `npx`, `wrangler`) | Subprocess waits for interactive TTY input or npm registry prompt when spawned non-interactively. | Always pass `--no-install` / non-interactive flags, close/redirect stdin (`< NUL`), and set `NotificationTimeoutSeconds` (never leave unbounded). |
| 3 | **Throttled PowerShell `Invoke-WebRequest`** (`cloudflared` 53 MB download) | PS 5.1 progress bar + single-stream buffering stalls downloads to ~30 KB/s without timeout. | Ban `Invoke-WebRequest` for binary downloads; standardize on `curl.exe -fsSL --max-time 30` with explicit hard timeout. |
| 4 | **Free Tunnel Subdomain Rotation / Silent Drop** (`localhost.run`) | Free SSH reverse tunnels silently drop or rotate hostnames mid-session while the SSH client stays open. | Replaced with `$0/mo` Cloudflare Worker + KV 2-Way Relay (`maqam-pulse-relay.safy-eg.workers.dev`) + optional Tailscale Direct. |
| 5 | **Windows Locked Release Binary (`os error 5`)** | `zen-pulse-mcp.exe` is held open by the active MCP host; `cargo build --release` fails or retries indefinitely. | Always build release artifacts with `CARGO_TARGET_DIR="_scratch/release_target"` and stage updates when the GUI widget is running. |

### C. Mizan Efficiency Takeaways
- **Zero-Token Verification First:** Running `_scratch/verify_v12_e2e.py` validated 12 live production endpoints + 2 client-side JS bundles in **3.1 seconds** using a single command turn instead of multi-turn browser polling.
- **Deterministic Extraction Over Regex:** Replacing ad-hoc regex extraction with `indexOf` + `JSON.parse()` pre-flight verification eliminated Worker `PUT` syntax failures completely.
