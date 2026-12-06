# Security Policy & Threat Model — Zen Pulse by Maqam (`مقام`)

Zen Pulse is engineered with **zero third-party crate dependencies** and **CIA-grade local sovereignty**.

## 1. Supply-Chain Security (Zero External Crates)
- Every crate in this workspace (`core-telemetry`, `device-graph`, `persona-engine`, `focus-audio`, `zen-mcp`, `ui-overlay`, `bench-harness`) compiles with **Rust `std` + direct OS APIs only** — **0 crates from crates.io**, meaning **0 transitive supply-chain CVE exposure**.
- All official release binaries are built reproducibly via **GitHub Actions** (`.github/workflows/release.yml`) with published **`SHA256SUMS.txt`** checksums.
- Windows release binaries are designed for **Azure Trusted Signing** (Eliminates Windows SmartScreen warnings with verifiable publisher identity).

## 2. Zero-Trust Local MCP Hardening (`zen-pulse-mcp`)
1. **Read-Only by Default:** Guarded local actions (`kill_user_process`, `clean_temp_safe`) are **hidden and refused** unless `--allow-actions` is explicitly passed at startup. Even when enabled, `dry_run` defaults to `true`, and `kill_user_process` enforces a hard protected-process denylist (`System`, `lsass.exe`, `csrss.exe`, `svchost.exe`, `dwm.exe`, etc.) plus exact PID + process-name confirmation.
2. **Fail-Closed HTTP Authentication:** `--http` mode refuses to start without a Bearer token (`--token` or `ZEN_MCP_TOKEN`, minimum 12 characters).
3. **Constant-Time Token Comparison:** Bearer tokens are verified with constant-time byte XOR (`const_time_eq`) to prevent timing side-channels.
4. **Loopback-Only Binding:** Refuses binding to `0.0.0.0` or external interfaces unless `--unsafe-bind-all` is explicitly passed.
5. **DNS Rebinding & CSRF Defense:** Every HTTP request validates the `Host` header (`127.0.0.1` / `localhost` / `[::1]`) and rejects cross-origin `Origin` headers with `403 Forbidden`.
6. **Slowloris & Memory DoS Caps:** Strict 2-second socket read/write timeouts and 32 KB max request buffer.
7. **Append-Only Sanitized Audit Log:** Every Tier 2 action call is logged to `%LOCALAPPDATA%\zen-pulse\mcp-audit.jsonl` (zero secrets logged).

## 3. UI & Community Pack Safety
- **Zero Telemetry Phoning Home:** Zen Pulse sends **zero analytics or usage pings**. The only outbound check is the explicit local `net_pulse` TCP/DNS probe to `1.1.1.1:443`.
- **XSS / SVG Injection Defense:** All dynamic fields in `--share-card` SVG exports pass through strict `xml_escape()`.
- **No Arbitrary Code in Packs:** Community packs (`packs/`) are declarative `.toml` data files only — zero executable scripts, DLLs, or macros.

## 4. Reporting a Vulnerability
Please report security issues privately via GitHub Security Advisories or `security@maqam.dev`. We acknowledge within 24 hours and ship fixes with full credit.
