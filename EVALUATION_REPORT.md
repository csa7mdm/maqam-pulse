# Zen Pulse (`zen-pulse`) — Final Empirical Evaluation Report

> **Experiment:** First-ever end-to-end build of a pure-Rust, zero-bloat Windows system health overlay (`zen-pulse`) orchestrated by **Antigravity (Lead Systems Architect & Verifier)** and executed **strictly by OpenCode (`v2.4.3`) routed through Mizan Cloud (`mizan-cloud`) using `$0.00` free-tier models only**.
> **Audit Date:** 2026-12-06 | **Workspace:** `d:\workspace\Mizan System Health` | **Verified Commit (Stage 1):** `d02a4db`

---

## 1. Final Verdict

### **`HYBRID_OPENCODE_BOILERPLATE_ONLY`**

- **Kill Switch Triggered:** **`ABORT_OPENCODE`** triggered strictly after **Stage 2** under Decision Gate Rule 3:
  - `L_loops = 6` (`>= 2` threshold — Mizan's `loop-guard` halted 6 runaway fix-loop requests in `4ms` at `$0.00`), AND
  - `T_wall = 15.11 min` (`> 12 min` healthy ceiling), leaving 2 minor trait-import / `format!` compile errors in the Stage 2 binaries (`dump-devices.rs`, `bench-harness/src/main.rs`) even though the entire 921-LOC `device-graph` Win32 FFI library compiled cleanly.
- **Why Hybrid (Not Full Abort, Not Full OpenCode):**
  - OpenCode + Mizan + Free `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b` **crushed Stage 1** (`773` verified Rust LOC, `8/8` tests, `0` clippy warnings, `0` orchestrator fixes, **`0.0000%` CPU / `4.45 MB` Peak RSS** over a live 30s release benchmark, **`$0.00` real cost**).
  - Even on Stage 2's brutal raw Win32 FFI stress test, it produced **`921` compiling lines of `device-graph` Win32 code** (`GetSystemTimes`, `GlobalMemoryStatusEx`, `GetSystemPowerStatus`, `GetDiskFreeSpaceExW`, `EnumDisplayMonitors`, `GetRawInputDeviceList`, and a `0 Hz` `HWND_MESSAGE` `WM_DEVICECHANGE` watcher) before degrading into a multi-file trait-import fix-loop once session context crossed `52,000` tokens.
  - **Bottom Line:** Use **OpenCode + Mizan (`$0` Free Tier)** for pure-logic crates, scaffolding, benchmarks, TOML/JSON persona packs, and docs (`~60-70%` of a project's LOC at `$0.00`), and escalate **only** deep OS-native / GPU / >50k-context integration debugging to a frontier executor (Claude Code / Codex).

---

## 2. Stage-by-Stage Empirical Scorecards

### Stage 1: Workspace Scaffold + Multi-Rate Core + Benchmark Harness + Governance Docs
- **Executor:** OpenCode `v2.4.3` -> `mizan-cloud` (`127.0.0.1:8788`) -> `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b` (Free Tier)
- **Deliverables:** `Cargo.toml`, `crates/core-telemetry` (494 LOC, zero external deps), `crates/bench-harness` (279 LOC, raw Win32 FFI), `LICENSE` (AGPL-3.0 + Commercial), `COMMERCIAL.md`, `ARCHITECTURE.md`, `CONTRIBUTING.md`.

| Metric | Value | Threshold (Healthy) | Status |
| :--- | :--- | :--- | :--- |
| **Wall-Clock Time (`T_wall`)** | `9.24 min` (`176.4s` S1A + `378.0s` S1B) | <= 12 min / stage | **PASS** |
| **Compile/Fix Retries (`I_retries`)** | `2` (1 compile fix S1A, 1 clippy lint S1B) | <= 2 | **PASS** |
| **Mizan Loop-Breaker / Thrash Events (`L_loops`)** | `0` | 0 | **PASS** |
| **Tokens & Cost via Mizan (`C_tokens` / `$`)** | `140,390` uncached in / `1,027,632` L2 cached in (**88.0% hit**) / `17,899` out / **`$0.00` real** | Within budget & caching active | **PASS** |
| **First-Pass Quality (`Q_pass`)** | `100%` (`cargo check`, `8/8` tests, `clippy -- -D warnings` 0 warns) | >= 80% clean | **PASS** |
| **Perf Benchmark (`B_perf`)** | **`0.0000%` CPU / `4.45 MB` Peak RSS / `0.93` wakeups/s** (30s release) | <= 0.1% CPU, <= 15MB RAM | **PASS** |
| **Orchestrator Manual Fixes (`H_fixes`)** | `0` (zero lines of app code edited by Antigravity) | <= 1 | **PASS** |
| **Architecture Adherence** | `5 / 5` (pure std core, raw Win32 FFI bench, Nyquist + EMA + dirty-rect) | >= 4 | **PASS** |

- **Stage 1 Gate Verdict:** **`CONTINUE_OPENCODE`**

---

### Stage 2: Native OS Device Graph & 0 Hz Event Hooks (The Real Win32 Stress Test)
- **Executor:** OpenCode `v2.4.3` -> `mizan-cloud` (`127.0.0.1:8788`) -> `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b` (Free Tier)
- **Deliverables Attempted:** `crates/device-graph` (`graph.rs` 197L, `win32_metrics.rs` 368L, `win32_watcher.rs` 301L, `lib.rs` 55L, `bin/dump-devices.rs` 53L) + `bench-harness --live` (+55L).

| Metric | Value | Threshold (Healthy) | Status |
| :--- | :--- | :--- | :--- |
| **Wall-Clock Time (`T_wall`)** | `15.11 min` (`906.5s`, after 1 `TUNE_AND_RETRY_ONCE` modular split) | <= 12 min / stage | **FAIL** |
| **Compile/Fix Retries (`I_retries`)** | `8` `cargo` runs (55 HTTP retries incl. Mizan 120k TPM backoffs) | <= 2 (Kill >= 4) | **FAIL** |
| **Mizan Loop-Breaker / Thrash Events (`L_loops`)** | **`6`** (`mizan-loop-guard` halted 6 loops in `4ms` each at `$0.00`) | 0 (Kill >= 2) | **FAIL (KILL SWITCH)** |
| **Tokens & Cost via Mizan (`C_tokens` / `$`)** | `181,226` uncached in / `2,714,336` L2 cached in (**93.7% hit**) / `29,459` out / **`$0.00` real** | Within budget & caching active | **PASS** |
| **First-Pass Quality (`Q_pass`)** | `~85%` (`device-graph` 921-LOC lib compiles; 2 binaries missing `use PlatformTelemetryProvider;` + 1 `format!` brace escape) | >= 80% clean | **WARN** |
| **Perf Benchmark (`B_perf`)** | Not runnable (blocked by `bench-harness/src/main.rs:194` `format!` brace error) | <= 0.1% CPU, <= 15MB RAM | **FAIL** |
| **Orchestrator Manual Fixes (`H_fixes`)** | `0` (strictly obeyed zero-code-writing rule) | <= 1 | **PASS** |
| **Architecture Adherence** | `4.5 / 5` (raw Win32 FFI, 0 Hz `HWND_MESSAGE` watcher, clean modular split) | >= 4 | **PASS** |

- **Stage 2 Gate Verdict:** **`ABORT_OPENCODE`** -> **Stage 3 Skipped** per Kill Switch protocol.

---

## 3. Aggregated Mizan SQLite WAL Telemetry (`usage_logs`)

Exact numbers queried directly from `d:\workspace\Mizan System Health\_scratch\mizan-data\ledger.db` (`146` total requests):

| Upstream Model (via Mizan Cloud `:8788`) | Reqs | Prompt Tokens | L2 Cached Tokens | Cache Hit % | Output Tokens | Loop-Breaker Trips | Avg Latency | Real Cost |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `nvidia/nvidia/nemotron-3.5-super-vl-120b-a12b` | 113 | 4,297,982 | 3,885,056 | **90.4%** | 108,421 | 0 | 6,634 ms | `$0.00` |
| `nvidia/mistralai/mistral-large-4-1t-a52b` | 13 | 176,949 | 128,768 | **72.8%** | 1,249 | 0 | 20,426 ms | `$0.00` |
| `nvidia/minimaxai/minimax-m3.1-flash` | 7 | 63,657 | 43,681 | **68.6%** | 864 | 0 | 9,702 ms | `$0.00` |
| **`mizan-loop-guard` (Circuit Breaker)** | **6** | **0** | **0** | **N/A** | **0** | **6** | **4 ms** | **`$0.00`** |
| `gemini/gemini-3.5-flash-lite` | 4 | 29,499 | 0 | 0.0% | 35 | 0 | 741 ms | `$0.00` |
| `ollama/qwen2.5-coder:7b` (Local) | 1 | 156 | 0 | 0.0% | 16 | 0 | 11,425 ms | `$0.00` |
| `nvidia/nvidia/nemotron-3.5-lightning-30b-a3b` | 1 | 322 | 0 | 0.0% | 77 | 0 | 726 ms | `$0.00` |
| `nvidia/stepfun-ai/step-5-preview` | 1 | 263 | 0 | 0.0% | 62 | 0 | 3,516 ms | `$0.00` |
| **TOTAL** | **146** | **4,568,828** | **4,057,505** | **88.8%** | **110,724** | **6** | — | **`$0.00`** |

- **Verified Rust Velocity (Stage 1):** `773 LOC` verified in `9.24 min` = **`1.20 min / 100 LOC`** at **`$0.00`**.
- **If run on a commercial frontier baseline (`$3/M` in, `$15/M` out, `$0.30/M` cached):** `4.57M` tokens with Mizan's `88.8%` L2 cache would have cost `~$4.41` (and **without** Mizan's L2 prefix cache: **`~$15.37`** — a **71% cost reduction** from caching alone, and **100% cost reduction** via Mizan's free-tier routing!).

---

## 4. Bottleneck Analysis: Where Free Models Excelled vs. Degraded

1. **Where OpenCode + Mizan Free Models Excelled:**
   - **Pure Rust algorithmic & systems scaffolding (`core-telemetry`, `bench-harness`):** EMA math, multi-rate Nyquist scheduler, dirty-rect gating, raw Win32 `GetProcessTimes` / `K32GetProcessMemoryInfo` FFI, and governance docs compiled cleanly on the first/second try with zero clippy warnings.
   - **Modular file writes (`<= 160` lines/file):** Once Stage 2 was split into 4 modular files (`graph.rs`, `win32_metrics.rs`, `win32_watcher.rs`, `lib.rs`), Nemotron 3.5 Super wrote `921` lines of compiling Win32 FFI with **90.4% L2 prefix cache hit rate**.
2. **Where OpenCode + Free Models Degraded:**
   - **Monolithic large-file generation (`>300` lines in 1 turn):** Both `mistral-large-4` and `nemotron-3.5-super` hit `blank answer` / stream timeouts when asked to emit a 500-line Win32 module in a single tool call.
   - **High-context multi-file repair (`>52k` tokens, `>45` turns):** Once Stage 2's session grew past `52k` tokens, Nemotron lost track of cross-file trait imports (`use core_telemetry::PlatformTelemetryProvider;` in `dump-devices.rs` and `bench-harness/src/main.rs`) and entered a repetitive edit-compile loop — which **Mizan's `loop-guard` caught 6 times in 4ms**.

---

## 5. 10 Real-World Enterprise & AI Gateway Blind Spots Uncovered

These are empirical production failures that almost no enterprise AI gateway benchmark publishes today:

| # | Blind Spot | Exact Empirical Evidence | High-ROI Fix (Mizan / Market) |
| :--- | :--- | :--- | :--- |
| **1** | **Silent `max_tokens` Truncation of Agentic Tool Calls** | `mizan-cloud/src/server.mjs:382` defaulted `body.max_tokens ?? 1024`, ignoring `max_completion_tokens`. Truncated every >100-line `write` tool call into `502 blank answer`. *(Fixed live during experiment to `8192`!)* | Support `max_tokens ?? max_completion_tokens ?? 8192` across all gateways. |
| **2** | **Total-Request Timeout vs. Idle-Stream Timeout** | `llm-client.ts:117` uses `AbortSignal.timeout(60_000)` on the whole request, killing healthy slow-streaming MoE codegen at second 61. | Reset timer on every SSE chunk (**idle-chunk timeout** 30s, total cap 300s). |
| **3** | **Gemini 3.x `thought_signature` Stripping in OpenAI Gateways** | `gemini/gemini-3.5-flash-lite` responded in `424ms` on Turn 1, then failed Turn 2 with `HTTP 400: missing thought_signature` because `llm-client.ts` strips `extra_content` from `delta.tool_calls`. | Pass through unknown fields (`extra_content`) verbatim on `ToolCall` / `ToolCallDelta` in `shared-components/scripts/llm-client` `v0.2.1`. |
| **4** | **TPM Rate-Limiters Over-Counting L2-Cached Prefix Tokens** | `mizan-cloud/src/rate-limit.mjs` counted `52,032` L2-cached prefix tokens at 100% weight against `120k TPM`, triggering 40+ artificial `429` backoffs in Stage 2! | Weight cached prefix tokens at `0.1x` (or exclude cached reads) in gateway TPM limiters. |
| **5** | **Free-Tier Rate-Card Mismatch (`nvidia/*` billed as commercial)** | `router.mjs` only priced `ollama/*` and `*:free` at `$0`; `nvidia/*` (free NIM tier) triggered `402 Insufficient balance` on a `$0` tenant! | Sync `router.mjs` `$0` rate-card directly with `llm-client.ts` `tier === "free"`. |
| **6** | **Stale Default Models (`gemini-2.5-flash` 404, Qwen/Llama 410)** | `gemini-2.5-flash` returned `HTTP 404` for new keys; NVIDIA `qwen2.5-coder-32b` & `llama-3.3-70b` returned `HTTP 410 Gone`. | Add automated daily model-health liveness probes to Mizan's `MODEL-REGISTRY.json`. |
| **7** | **Hidden 13.8k-Token MCP Prefix Tax on Every Single Turn** | A 7-word prompt (`"Reply ONLY with MIZAN_OK"`) sent `13,789` input tokens in OpenCode due to globally enabled MCP tool schemas (`CodeGraphContext` + `brain-hub`). | Auto-run `mizan prepare` / `mizan switchboard` per workspace to prune unused MCP servers before agent launch. |
| **8** | **Windows Headless `opencode run` Stdin EOF Hang** | `opencode run` hangs indefinitely in non-TTY Windows shells unless stdin is redirected from an empty file (`-RedirectStandardInput empty.txt`). | Document & wrap in Mizan's headless OpenCode runner. |
| **9** | **Reasoning-Token Starvation (`blank answer` on small `max_tokens`)** | Reasoning models (`gemini-3.6-flash`, `nemotron-3.5-lightning`, `minimax-m3.1-flash`) consume the entire token budget on hidden reasoning and emit empty `content` -> `502`. | Enforce minimum `max_tokens >= 2048` for reasoning-capable models. |
| **10** | **Local 7B Tool-Calling Schema Gap (`ollama/qwen2.5-coder:7b`)** | Returned raw JSON text (`{"name":"ping",...}`) in `content` instead of structured `tool_calls` (`tool_calls=0`), breaking agent loops. | Gate local 7B models to non-tool single-shot tasks (docs, summaries, distillation) via Mizan's router. |

---

## 6. Recommended Next Move (High-ROI Action Plan)

1. **Fix Stage 2's 2 trivial binary compile errors (5 minutes via Claude Code or surgical edit):**
   - Add `use core_telemetry::PlatformTelemetryProvider;` to `crates/device-graph/src/bin/dump-devices.rs` and `crates/bench-harness/src/main.rs`, and escape `{`/`}` -> `{{`/`}}` on `crates/bench-harness/src/main.rs:194`. Then run `dump-devices` and `bench-harness --duration 30 --live` to lock in Stage 2!
2. **Keep OpenCode + Mizan (`$0` Free Tier) for Stage 3A (`crates/persona-engine` + `packs/personas/*.toml` + `packs/themes/*.toml`):**
   - Pure Rust + TOML/JSON parsing fits Stage 1's sweet spot (`100%` pass rate at `$0.00`).
3. **Route Stage 3B (`crates/ui-overlay` — Win32/Direct2D translucent capsule + hover expansion + dirty-rect rendering) to Claude Code (`--worktree`):**
   - Direct2D/Win32 windowing + GPU presentation is above the free-model complexity cliff we just measured.
4. **Ship the 4 Mizan Cloud Gateway Upgrades immediately:**
   - (a) `max_tokens ?? max_completion_tokens ?? 8192` *(already patched in `E:\Brain\personal\mizan-cloud\src\server.mjs` — commit & deploy to GCP!)*,
   - (b) Idle-chunk stream timeout + `extra_content` (`thought_signature`) pass-through in `shared-components/scripts/llm-client` `v0.2.1`,
   - (c) Cached-token discount in `rate-limit.mjs` TPM accounting,
   - (d) Auto-sync `$0` free-tier pricing for `nvidia/*` and `gemini/*` in `router.mjs`.
