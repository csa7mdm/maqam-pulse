# Official Store Submission Pack — Anthropic Claude, OpenAI ChatGPT & MCP Registries

## 1. Compliance Prerequisites (Verified Ready)
- [x] **Public GitHub Repo & 3-OS Green CI:** https://github.com/csa7mdm/maqam-pulse
- [x] **Official `server.json` (`io.github.csa7mdm/maqam-pulse`):** [server.json](server.json)
- [x] **1-Click `.mcpb` Claude Desktop Extension:** Attached to Release `v1.0.0` (`maqam-pulse-v1.0.0.mcpb`)
- [x] **MCP 2.0 (`2025-06-18`) Tool Annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`):** Implemented on all tools in `zen-mcp`
- [x] **Public Privacy Policy URL:** https://github.com/csa7mdm/maqam-pulse/blob/master/PRIVACY.md
- [x] **Public Support URL:** https://github.com/csa7mdm/maqam-pulse/blob/master/SUPPORT.md
- [x] **Permanent HTTPS Remote Endpoint + OAuth 2.1 Discovery (`/.well-known/oauth-protected-resource`):** `https://maqam-pulse-relay.safy-eg.workers.dev`

---

## 2. Store-by-Store Submission Playbook

| Store | Submission Path | Auth / Scope Strategy | Est. Review |
|---|---|---|---|
| **Official MCP Registry** | Run `mcp-publisher publish` with repo `server.json` (GitHub OAuth) | Automated ownership check via `csa7mdm` | ~5 mins |
| **Glama & MCP.so** | Submit `https://github.com/csa7mdm/maqam-pulse` on `glama.ai/mcp/servers` & `mcp.so` | Free, auto-grades CI + license + annotations | Minutes–24h |
| **Anthropic Claude Connectors** | `claude.com/connectors` developer portal | Submit **Read-Only + Wanis** profile (`readOnlyHint: true`, zero destructive tools) + `PRIVACY.md` + `SUPPORT.md` + `https://maqam-pulse-relay.safy-eg.workers.dev/mcp` | 2–4 weeks |
| **OpenAI ChatGPT Apps / Connectors** | OpenAI Developer Portal (MCP Apps) | Same Read-Only remote HTTPS endpoint + OAuth 2.1 PKCE discovery + Privacy/Support URLs | 2–6 weeks |
| **Cursor Marketplace** | `cursor.com/marketplace` publisher form | Open-source `stdio` / `.mcpb` listing | 1–2 weeks |

---

## 3. Ready-to-Paste Store Listing Copy
- **Name:** `Maqam Pulse (ونيس)`
- **Tagline:** `558 KB pure-Rust desktop health monitor, 70ms Router-vs-ISP-vs-DNS Network Doctor, Bluetooth Offline Bridge, and Wanis zero-jargon care mode.`
- **Category:** `Developer Tools` / `Monitoring` / `Productivity`
- **Privacy Policy URL:** `https://github.com/csa7mdm/maqam-pulse/blob/master/PRIVACY.md`
- **Support URL:** `https://github.com/csa7mdm/maqam-pulse/blob/master/SUPPORT.md`
- **Permissions Rationale (for Claude/OpenAI Reviewers):** *All default tools are strictly read-only (`readOnlyHint: true`, `destructiveHint: false`). No personal files, browsing history, or PII are read or transmitted. Optional local remediation is disabled unless the user manually passes `--allow-actions` locally and confirms `dry_run: false`.*
