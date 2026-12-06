# Privacy Policy — Maqam Pulse (مقام بلس · ونيس)

**Effective Date:** December 6, 2026  
**Publisher:** Maqam (`csa7mdm`, https://github.com/csa7mdm/maqam-pulse)

## 1. Local-First & Zero-PII Guarantee
Maqam Pulse is designed as a **100% local-first** desktop utility and Model Context Protocol (MCP) server:
- **Zero outbound telemetry by default:** Fresh installations send `0` network packets to any Maqam server.
- **Local storage only:** Feature interaction counts (`interactions.jsonl`), optional local profiles (`profile.json`), device fleet labels (`fleet.jsonl`), and audit logs (`mcp-audit.jsonl`) remain strictly on your device in `%LOCALAPPDATA%\zen-pulse\`.
- **No PII collected:** Maqam Pulse never collects, transmits, or stores IP addresses, usernames, hostnames, file paths, process names, or personal documents in any telemetry payload.

## 2. Optional Glass-Box Public Trends (`--preview-trends`)
If you explicitly choose to share anonymous community trends, you can inspect the exact ~200-byte allowlisted JSON payload before sending via `zen-pulse-mcp --preview-trends`. Only coarse bucket counts (`app_version`, `os_family`, `ram_tier_gb`, `health_bucket`, `issue_buckets`) are accepted; all other fields are rejected.

## 3. Optional Remote Relay (Cloudflare Zero-Knowledge / Tailscale Direct)
- **Cloudflare Relay (Default for Mobile):** Acts strictly as a stateless/ephemeral transport relay between your paired phone/AI client and your online PC. It does not persist PC diagnostic payloads or user data.
- **Tailscale Direct (Pro Opt-In):** Connects peer-to-peer over your own private WireGuard Tailnet with zero third-party relay.

## 4. Safety & Read-Only Default
All diagnostic MCP tools (`full_diagnostic`, `network_doctor`, `bluetooth_bridge_status`, `wanis_companion_card`, `fleet_devices`, `port_audit`, `top_processes`) are **100% read-only**. Mutating local tools are disabled by default and require explicit `--allow-actions` plus `dry_run: false` confirmation.

## 5. Contact & Data Requests
Because Maqam Pulse stores no personal data on remote servers, deleting `%LOCALAPPDATA%\zen-pulse\` removes 100% of local state. For privacy inquiries, open an issue at https://github.com/csa7mdm/maqam-pulse/issues or see [SUPPORT.md](SUPPORT.md).
