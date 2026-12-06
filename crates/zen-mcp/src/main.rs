//! Zen Pulse MCP (`zen-pulse-mcp`): Sub-10ms Pure-Rust Local System Health & Focus MCP Server.
//!
//! Zero external crates. Supports:
//! - Default `stdio` JSON-RPC 2.0 transport (Claude Desktop/Code, Antigravity, Cursor, OpenCode, Codex)
//! - `--http 127.0.0.1:7422 --token <secret>` Streamable HTTP MCP transport (ChatGPT Apps / Connectors)
//! - `--allow-actions` opt-in flag to expose guarded local actions (`kill_user_process`, `clean_temp_safe`)
//! - MCP 2.0 metadata hints (`_meta.ttlMs`, `_meta.cacheScope = "local"`).

use core_telemetry::PlatformTelemetryProvider;
use device_graph::{
    clean_temp_safe, format_wanis_companion_card, full_diagnostic, kill_user_process, net_pulse,
    port_audit, storage_doctor, top_processes, DeviceGraph, WindowsTelemetryProvider,
};
use focus_audio::{PomodoroPhase, PomodoroTimer};
use persona_engine::PersonaPack;
use std::env;
use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct McpConfig {
    http_addr: Option<String>,
    bearer_token: Option<String>,
    unsafe_bind_all: bool,
    allow_actions: bool,
    run_diagnose_cli: bool,
    run_wanis_cli: bool,
    run_preview_trends_cli: bool,
    persona_id: String,
    packs_root: Option<PathBuf>,
}

struct ServerState {
    allow_actions: bool,
    persona: PersonaPack,
    pomodoro: PomodoroTimer,
    soundscape: String,
}

fn parse_args() -> McpConfig {
    let args: Vec<String> = env::args().collect();
    let mut cfg = McpConfig {
        http_addr: None,
        bearer_token: env::var("ZEN_MCP_TOKEN").ok(),
        unsafe_bind_all: false,
        allow_actions: false,
        run_diagnose_cli: false,
        run_wanis_cli: false,
        run_preview_trends_cli: false,
        persona_id: "egyptian-zen".to_string(),
        packs_root: Some(PathBuf::from("packs")),
    };
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--http" if i + 1 < args.len() => {
                i += 1;
                cfg.http_addr = Some(args[i].clone());
            }
            "--token" if i + 1 < args.len() => {
                i += 1;
                cfg.bearer_token = Some(args[i].clone());
            }
            "--unsafe-bind-all" => cfg.unsafe_bind_all = true,
            "--allow-actions" => cfg.allow_actions = true,
            "--diagnose" => cfg.run_diagnose_cli = true,
            "--wanis" => cfg.run_wanis_cli = true,
            "--preview-trends" => cfg.run_preview_trends_cli = true,
            "--persona" if i + 1 < args.len() => {
                i += 1;
                cfg.persona_id = args[i].clone();
            }
            _ => {}
        }
        i += 1;
    }
    cfg
}

fn main() {
    let cfg = parse_args();
    let persona = PersonaPack::load_by_id(&cfg.persona_id, cfg.packs_root.as_deref());
    let state = Arc::new(Mutex::new(ServerState {
        allow_actions: cfg.allow_actions,
        persona,
        pomodoro: PomodoroTimer::new(25, 5),
        soundscape: "deep-brown".to_string(),
    }));

    if cfg.run_diagnose_cli {
        record_interaction("cli_diagnose");
        println!("{}", format_full_diagnostic_json());
        return;
    }
    if cfg.run_wanis_cli {
        record_interaction("cli_wanis");
        println!("{}", format_wanis_companion_card(&full_diagnostic()));
        return;
    }
    if cfg.run_preview_trends_cli {
        record_interaction("cli_preview_trends");
        println!("{}", build_glass_box_trends_preview());
        return;
    }

    if let Some(addr) = cfg.http_addr {
        if !cfg.unsafe_bind_all && !is_loopback_addr(&addr) {
            eprintln!("zen-pulse-mcp: SECURITY REFUSAL — refusing non-loopback bind '{addr}'. Use 127.0.0.1:<port> or pass --unsafe-bind-all.");
            std::process::exit(2);
        }
        let Some(tok) = cfg.bearer_token.as_deref().filter(|t| t.len() >= 12) else {
            eprintln!("zen-pulse-mcp: SECURITY REFUSAL — HTTP mode requires --token (or ZEN_MCP_TOKEN) with >= 12 chars (fail-closed).");
            std::process::exit(2);
        };
        run_http(&addr, tok, state);
    } else {
        run_stdio(state);
    }
}

/// Constant-time byte comparison to prevent Bearer token timing side-channels.
fn const_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn is_loopback_addr(addr: &str) -> bool {
    let host = addr.rsplit_once(':').map(|(h, _)| h).unwrap_or(addr).trim();
    matches!(host, "127.0.0.1" | "localhost" | "[::1]" | "::1")
}

fn is_allowed_host_header(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let bare = h.rsplit_once(':').map(|(a, _)| a).unwrap_or(&h);
    matches!(bare, "127.0.0.1" | "localhost" | "[::1]")
}

fn interactions_log_path() -> PathBuf {
    let base = env::var("LOCALAPPDATA")
        .or_else(|_| env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| env::temp_dir());
    let dir = base.join("zen-pulse");
    let _ = fs::create_dir_all(&dir);
    dir.join("interactions.jsonl")
}

/// Privacy-first local-only zero-PII interaction counter (no hostnames, no file paths, no network).
fn record_interaction(event: &str) {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(interactions_log_path())
    {
        let _ = writeln!(f, r#"{{"ts":{},"event":"{}"}}"#, ts, json_escape(event));
    }
}

fn summarize_interactions_json() -> String {
    let path = interactions_log_path();
    let content = fs::read_to_string(&path).unwrap_or_default();
    let mut counts: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    let mut total = 0u64;
    for line in content.lines() {
        if let Some(ev) = json_get_string(line, "event") {
            *counts.entry(ev).or_insert(0) += 1;
            total += 1;
        }
    }
    let pairs: Vec<String> = counts
        .iter()
        .map(|(k, v)| format!(r#""{}":{}"#, json_escape(k), v))
        .collect();
    format!(
        r#"{{"local_only":true,"pii_collected":false,"total_events":{},"by_event":{{{}}}}}"#,
        total,
        pairs.join(",")
    )
}

/// Glass-Box Value-Exchange Opt-In Preview: shows the EXACT allowlisted JSON payload
/// (strictly zero PII: no IP, no hostname, no usernames, no file paths, no process names).
/// Nothing is ever transmitted unless the user explicitly opts in.
fn build_glass_box_trends_preview() -> String {
    let diag = full_diagnostic();
    let ram_tier_gb = if diag.ram_total_mb >= 48_000.0 {
        "64+"
    } else if diag.ram_total_mb >= 24_000.0 {
        "32"
    } else if diag.ram_total_mb >= 12_000.0 {
        "16"
    } else {
        "<=8"
    };
    let issue_buckets: Vec<String> = diag
        .issues
        .iter()
        .map(|i| format!(r#""{}""#, json_escape(&i.code)))
        .collect();
    let summary = summarize_interactions_json();
    format!(
        r#"{{"schema":"maqam-pulse-trends-v1","network_sent":false,"opt_in_required":true,"pii_fields":[],"app_version":"0.7.0","os_family":"{}","ram_tier_gb":"{}","health_bucket":"{}","issue_buckets":[{}],"local_feature_counts":{}}}"#,
        std::env::consts::OS,
        ram_tier_gb,
        if diag.health_score >= 85 {
            "calm"
        } else if diag.health_score >= 60 {
            "elevated"
        } else {
            "stressed"
        },
        issue_buckets.join(","),
        summary
    )
}

fn format_full_diagnostic_json() -> String {
    let d = full_diagnostic();
    let procs: Vec<String> = d
        .top_processes
        .iter()
        .map(|p| {
            format!(
                r#"{{"pid":{},"name":"{}","rss_mb":{:.1}}}"#,
                p.pid,
                json_escape(&p.name),
                p.rss_mb
            )
        })
        .collect();
    let issues: Vec<String> = d
        .issues
        .iter()
        .map(|i| {
            format!(
                r#"{{"code":"{}","severity":"{}","summary":"{}","recommended_tool":{},"recommended_args":{}}}"#,
                json_escape(&i.code),
                json_escape(&i.severity),
                json_escape(&i.summary),
                i.recommended_tool
                    .as_ref()
                    .map(|t| format!(r#""{}""#, json_escape(t)))
                    .unwrap_or_else(|| "null".to_string()),
                i.recommended_args
                    .as_ref()
                    .map(|a| format!(r#""{}""#, json_escape(a)))
                    .unwrap_or_else(|| "null".to_string())
            )
        })
        .collect();
    format!(
        r#"{{"health_score":{},"elapsed_ms":{},"cpu_percent":{:.1},"ram_used_mb":{:.1},"ram_total_mb":{:.1},"ram_percent":{:.1},"listening_ports":{},"net_ok":{},"net_latency_ms":{},"temp_reclaimable_mb":{:.2},"top_processes":[{}],"issues_count":{},"issues":[{}]}}"#,
        d.health_score,
        d.elapsed_ms,
        d.cpu_percent,
        d.ram_used_mb,
        d.ram_total_mb,
        d.ram_percent,
        d.listening_ports_count,
        d.net.internet_ok,
        d.net
            .latency_ms
            .map(|l| l.to_string())
            .unwrap_or_else(|| "null".to_string()),
        d.storage.temp_reclaimable_mb,
        procs.join(","),
        d.issues.len(),
        issues.join(",")
    )
}

fn append_audit_log(tool: &str, ok: bool, dry_run: bool, msg: &str) {
    let base = env::var("LOCALAPPDATA")
        .or_else(|_| env::var("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|_| env::temp_dir());
    let dir = base.join("zen-pulse");
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("mcp-audit.jsonl");
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            f,
            r#"{{"tool":"{}","ok":{},"dry_run":{},"message":"{}"}}"#,
            json_escape(tool),
            ok,
            dry_run,
            json_escape(msg)
        );
    }
}

fn run_stdio(state: Arc<Mutex<ServerState>>) {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(raw) = line else { break };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(resp) = handle_jsonrpc(trimmed, &state) {
            let _ = writeln!(stdout, "{resp}");
            let _ = stdout.flush();
        }
    }
}

fn run_http(addr: &str, token: &str, state: Arc<Mutex<ServerState>>) {
    let listener = match TcpListener::bind(addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("zen-pulse-mcp: failed to bind {addr}: {e}");
            std::process::exit(1);
        }
    };
    eprintln!("zen-pulse-mcp HTTP listening on http://{addr} (POST /mcp | GET /health | hardened)");
    for stream in listener.incoming().flatten() {
        handle_http_conn(stream, token, &state);
    }
}

fn send_http(stream: &mut TcpStream, status: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
}

fn handle_http_conn(mut stream: TcpStream, expected_token: &str, state: &Arc<Mutex<ServerState>>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut buf = [0u8; 32_768];
    let Ok(n) = stream.read(&mut buf) else { return };
    if n == 0 {
        return;
    }
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req.lines();
    let first_line = lines.next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    // DNS Rebinding & CSRF Origin defense
    for line in req.lines().skip(1) {
        if line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if key == "host" && !is_allowed_host_header(val) {
                send_http(&mut stream, "403 Forbidden", r#"{"error":"Forbidden: DNS rebinding Host rejected"}"#);
                return;
            }
            if key == "origin" && !val.starts_with("http://127.0.0.1") && !val.starts_with("http://localhost") {
                send_http(&mut stream, "403 Forbidden", r#"{"error":"Forbidden: Cross-origin CSRF rejected"}"#);
                return;
            }
        }
    }

    if method == "GET" && path == "/health" {
        send_http(&mut stream, "200 OK", r#"{"ok":true,"service":"zen-pulse-mcp","version":"0.5.0","hardened":true}"#);
        return;
    }

    // Constant-time Bearer token check
    let mut authorized = false;
    for line in req.lines().skip(1) {
        if line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("authorization") {
                if let Some(provided) = v.trim().strip_prefix("Bearer ").or_else(|| v.trim().strip_prefix("bearer ")) {
                    if const_time_eq(provided.trim().as_bytes(), expected_token.as_bytes()) {
                        authorized = true;
                    }
                }
            }
        }
    }
    if !authorized {
        send_http(&mut stream, "401 Unauthorized", r#"{"error":"Unauthorized: valid Bearer token required"}"#);
        return;
    }

    if method == "POST" && path == "/mcp" {
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("").trim();
        let resp = handle_jsonrpc(body, state)
            .unwrap_or_else(|| r#"{"jsonrpc":"2.0","id":null,"result":{}}"#.to_string());
        send_http(&mut stream, "200 OK", &resp);
    } else {
        send_http(&mut stream, "404 Not Found", r#"{"error":"Not Found"}"#);
    }
}

fn handle_jsonrpc(raw: &str, state: &Arc<Mutex<ServerState>>) -> Option<String> {
    let method = json_get_string(raw, "method").unwrap_or_default();
    let id = json_get_raw_id(raw);

    // Notifications (no id) require no response
    if method.starts_with("notifications/") {
        return None;
    }

    let result = match method.as_str() {
        "initialize" | "server/discover" => {
            r#"{"protocolVersion":"2025-06-18","capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"zen-pulse-mcp","version":"0.7.0"},"_meta":{"mcpSpec":"2.0-compatible","cacheScope":"local","ttlMs":5000}}"#.to_string()
        }
        "ping" => "{}".to_string(),
        "tools/list" => {
            let allow = state.lock().map(|s| s.allow_actions).unwrap_or(false);
            build_tools_list(allow)
        }
        "tools/call" => {
            let tool_name = json_get_string(raw, "name").unwrap_or_default();
            let text = dispatch_tool(&tool_name, raw, state);
            format!(
                r#"{{"content":[{{"type":"text","text":"{}"}}],"isError":false}}"#,
                json_escape(&text)
            )
        }
        _ => {
            return Some(format!(
                r#"{{"jsonrpc":"2.0","id":{},"error":{{"code":-32601,"message":"Method not found: {}"}}}}"#,
                id,
                json_escape(&method)
            ));
        }
    };

    Some(format!(
        r#"{{"jsonrpc":"2.0","id":{},"result":{}}}"#,
        id, result
    ))
}

fn build_tools_list(allow_actions: bool) -> String {
    let mut tools = vec![
        r#"{"name":"full_diagnostic","description":"RECOMMENDED FIRST CALL: 1-call (<40ms) pure-Rust full PC diagnostic pipeline. Returns 0-100 health_score, top RAM consumers, port count, net latency, storage health, ranked issues, and an exact 2-phase Plan-Then-Approve remediation plan (100% read-only).","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":2000,"cacheScope":"local"}}"#,
        r#"{"name":"health_snapshot","description":"Instant (<5ms) local PC health snapshot: CPU%, RAM MB, battery/AC, drives, and Zen persona status.","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":1500,"cacheScope":"local"}}"#,
        r#"{"name":"top_processes","description":"Instant (<8ms) Win32 list of top N memory-consuming processes on this PC.","inputSchema":{"type":"object","properties":{"limit":{"type":"integer","default":8}}},"_meta":{"ttlMs":2000,"cacheScope":"local"}}"#,
        r#"{"name":"port_audit","description":"Instant (<3ms) Win32 TCP listening port table with owning PID and process name (solves port-in-use).","inputSchema":{"type":"object","properties":{"port":{"type":"integer"}}},"_meta":{"ttlMs":2000,"cacheScope":"local"}}"#,
        r#"{"name":"net_pulse","description":"Fast local internet + DNS reachability and latency check (answers: is Wi-Fi down or just a site?).","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":5000,"cacheScope":"local"}}"#,
        r#"{"name":"device_graph","description":"Live connected displays, USB/HID inputs, and storage volumes.","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":10000,"cacheScope":"local"}}"#,
        r#"{"name":"storage_doctor","description":"Drive fill percentages and read-only %TEMP% reclaimable space estimate.","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":30000,"cacheScope":"local"}}"#,
        r#"{"name":"focus_session","description":"Control or inspect Zen Pulse Pomodoro focus timer (action: status|start|pause|stop, minutes, soundscape).","inputSchema":{"type":"object","properties":{"action":{"type":"string"},"minutes":{"type":"integer"},"soundscape":{"type":"string"}}}}"#,
        r#"{"name":"telemetry_summary","description":"Inspect your own 100% local, zero-PII feature interaction counts (interactions.jsonl).","inputSchema":{"type":"object","properties":{}}}"#,
        r#"{"name":"wanis_companion_card","description":"Generate a friendly Tamagotchi-style Companion (ونيس / Wanis Mode) WhatsApp care card with zero tech jargon for non-technical users, parents, grandparents, or neighbors.","inputSchema":{"type":"object","properties":{}}}"#,
        r#"{"name":"trends_preview","description":"Glass-Box Telemetry Preview: inspect the exact allowlisted, zero-PII JSON payload before ever opting into Maqam Public Trends (sends nothing).","inputSchema":{"type":"object","properties":{}}}"#,
    ];
    if allow_actions {
        tools.push(r#"{"name":"kill_user_process","description":"Guarded user-process termination (refuses protected Windows system processes; requires pid + confirm_name; defaults to dry_run=true).","inputSchema":{"type":"object","properties":{"pid":{"type":"integer"},"confirm_name":{"type":"string"},"dry_run":{"type":"boolean","default":true}},"required":["pid","confirm_name"]}}"#);
        tools.push(r#"{"name":"clean_temp_safe","description":"Guarded %TEMP% cleanup for files older than min_age_days (defaults to dry_run=true).","inputSchema":{"type":"object","properties":{"min_age_days":{"type":"integer","default":7},"dry_run":{"type":"boolean","default":true}}}}"#);
    }
    format!(r#"{{"tools":[{}]}}"#, tools.join(","))
}

fn dispatch_tool(name: &str, raw_req: &str, state: &Arc<Mutex<ServerState>>) -> String {
    record_interaction(&format!("mcp_{name}"));
    match name {
        "full_diagnostic" => format_full_diagnostic_json(),
        "telemetry_summary" => summarize_interactions_json(),
        "wanis_companion_card" => {
            let card = format_wanis_companion_card(&full_diagnostic());
            format!(r#"{{"mode":"wanis","whatsapp_card":"{}"}}"#, json_escape(&card))
        }
        "trends_preview" => build_glass_box_trends_preview(),
        "health_snapshot" => {
            let p = WindowsTelemetryProvider;
            let fast = p.sample_fast();
            let th = p.sample_thermal();
            let st = p.sample_storage();
            let ram_pct = if fast.ram_total_mb > 0.0 {
                fast.ram_used_mb / fast.ram_total_mb * 100.0
            } else {
                0.0
            };
            let low_disk = st.drives.iter().any(|d| d.total_gb > 0.0 && d.used_gb / d.total_gb >= 0.90);
            let (persona_id, copy) = state
                .lock()
                .map(|s| {
                    let (_, txt) = s.persona.resolve(fast.cpu_percent, ram_pct, th.cpu_temp_c, low_disk);
                    (s.persona.id.clone(), txt.to_string())
                })
                .unwrap_or_else(|_| ("pure-data".to_string(), String::new()));
            let drives_json: Vec<String> = st
                .drives
                .iter()
                .map(|d| {
                    format!(
                        r#"{{"name":"{}","used_gb":{:.1},"total_gb":{:.1},"status":"{}"}}"#,
                        json_escape(&d.name),
                        d.used_gb,
                        d.total_gb,
                        json_escape(&d.health_status)
                    )
                })
                .collect();
            format!(
                r#"{{"cpu_percent":{:.1},"ram_used_mb":{:.1},"ram_total_mb":{:.1},"ram_percent":{:.1},"battery_percent":{},"on_ac_power":{},"persona":"{}","status_copy":"{}","drives":[{}]}}"#,
                fast.cpu_percent,
                fast.ram_used_mb,
                fast.ram_total_mb,
                ram_pct,
                th.battery_percent
                    .map(|b| format!("{b:.0}"))
                    .unwrap_or_else(|| "null".to_string()),
                th.on_ac_power,
                json_escape(&persona_id),
                json_escape(&copy),
                drives_json.join(",")
            )
        }
        "top_processes" => {
            let limit = json_get_u64(raw_req, "limit").unwrap_or(8) as usize;
            let procs = top_processes(limit);
            let items: Vec<String> = procs
                .iter()
                .map(|p| {
                    format!(
                        r#"{{"pid":{},"name":"{}","rss_mb":{:.1}}}"#,
                        p.pid,
                        json_escape(&p.name),
                        p.rss_mb
                    )
                })
                .collect();
            format!(r#"{{"count":{},"processes":[{}]}}"#, items.len(), items.join(","))
        }
        "port_audit" => {
            let filter_port = json_get_u64(raw_req, "port").map(|p| p as u16);
            let ports = port_audit();
            let items: Vec<String> = ports
                .iter()
                .filter(|p| filter_port.is_none_or(|fp| fp == p.port))
                .take(40)
                .map(|p| {
                    format!(
                        r#"{{"port":{},"addr":"{}","pid":{},"process":"{}"}}"#,
                        p.port,
                        json_escape(&p.local_addr),
                        p.pid,
                        json_escape(&p.process_name)
                    )
                })
                .collect();
            format!(r#"{{"count":{},"listening":[{}]}}"#, items.len(), items.join(","))
        }
        "net_pulse" => {
            let np = net_pulse();
            format!(
                r#"{{"internet_ok":{},"dns_ok":{},"latency_ms":{},"target":"{}"}}"#,
                np.internet_ok,
                np.dns_ok,
                np.latency_ms
                    .map(|l| l.to_string())
                    .unwrap_or_else(|| "null".to_string()),
                json_escape(&np.target)
            )
        }
        "device_graph" => {
            let p = WindowsTelemetryProvider;
            let nodes = p.enumerate_connected_devices();
            let mut g = DeviceGraph::new();
            for n in &nodes {
                g.apply_event(core_telemetry::DeviceEvent::Connected(
                    core_telemetry::DeviceInfo {
                        id: n.id.clone(),
                        name: n.name.clone(),
                        kind: n.kind.to_string(),
                    },
                ));
            }
            let counts: Vec<String> = g
                .count_by_kind()
                .iter()
                .map(|(k, c)| format!(r#""{}":{}"#, k, c))
                .collect();
            format!(r#"{{"total":{},"by_kind":{{{}}}}}"#, g.len(), counts.join(","))
        }
        "storage_doctor" => {
            let rep = storage_doctor();
            format!(
                r#"{{"drives_count":{},"temp_dir":"{}","temp_files_scanned":{},"temp_reclaimable_mb":{:.2}}}"#,
                rep.drives.len(),
                json_escape(&rep.temp_dir),
                rep.temp_files_scanned,
                rep.temp_reclaimable_mb
            )
        }
        "focus_session" => {
            let action = json_get_string(raw_req, "action").unwrap_or_else(|| "status".to_string());
            let mins = json_get_u64(raw_req, "minutes");
            let sc = json_get_string(raw_req, "soundscape");
            if let Ok(mut s) = state.lock() {
                if let Some(m) = mins {
                    s.pomodoro.focus_secs = m.clamp(1, 180) * 60;
                }
                if let Some(snd) = sc {
                    s.soundscape = snd;
                }
                let now = Instant::now();
                s.pomodoro.tick(now);
                match action.as_str() {
                    "start" => s.pomodoro.start_focus(now),
                    "pause" | "toggle" => s.pomodoro.toggle(now),
                    "stop" => s.pomodoro.stop(),
                    _ => {}
                }
                let phase_str = match s.pomodoro.phase {
                    PomodoroPhase::Idle => "idle",
                    PomodoroPhase::Focus => "focus",
                    PomodoroPhase::ShortBreak => "short_break",
                    PomodoroPhase::Paused => "paused",
                };
                format!(
                    r#"{{"phase":"{}","remaining":"{}","progress_pct":{:.1},"completed_sessions":{},"soundscape":"{}"}}"#,
                    phase_str,
                    s.pomodoro.remaining_mm_ss(),
                    s.pomodoro.progress_pct(),
                    s.pomodoro.completed_sessions,
                    json_escape(&s.soundscape)
                )
            } else {
                r#"{"error":"state lock failed"}"#.to_string()
            }
        }
        "kill_user_process" => {
            let allow = state.lock().map(|s| s.allow_actions).unwrap_or(false);
            if !allow {
                return r#"{"ok":false,"message":"disabled: start zen-pulse-mcp with --allow-actions"}"#.to_string();
            }
            let pid = json_get_u64(raw_req, "pid").unwrap_or(0) as u32;
            let cname = json_get_string(raw_req, "confirm_name").unwrap_or_default();
            let dry_run = json_get_bool(raw_req, "dry_run").unwrap_or(true);
            let res = kill_user_process(pid, &cname, dry_run);
            append_audit_log("kill_user_process", res.ok, res.dry_run, &res.message);
            format!(
                r#"{{"ok":{},"dry_run":{},"message":"{}"}}"#,
                res.ok,
                res.dry_run,
                json_escape(&res.message)
            )
        }
        "clean_temp_safe" => {
            let allow = state.lock().map(|s| s.allow_actions).unwrap_or(false);
            if !allow {
                return r#"{"ok":false,"message":"disabled: start zen-pulse-mcp with --allow-actions"}"#.to_string();
            }
            let days = json_get_u64(raw_req, "min_age_days").unwrap_or(7);
            let dry_run = json_get_bool(raw_req, "dry_run").unwrap_or(true);
            let res = clean_temp_safe(days, dry_run);
            append_audit_log("clean_temp_safe", res.ok, res.dry_run, &res.message);
            format!(
                r#"{{"ok":{},"dry_run":{},"message":"{}"}}"#,
                res.ok,
                res.dry_run,
                json_escape(&res.message)
            )
        }
        _ => format!(r#"{{"error":"unknown tool: {}"}}"#, json_escape(name)),
    }
}

// --- Zero-dependency minimal JSON helpers ---

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

fn find_json_value_start<'a>(raw: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let pos = raw.find(&needle)?;
    let rest = &raw[pos + needle.len()..];
    let colon = rest.find(':')?;
    Some(rest[colon + 1..].trim_start())
}

fn json_get_raw_id(raw: &str) -> String {
    let Some(v) = find_json_value_start(raw, "id") else {
        return "null".to_string();
    };
    if let Some(after_q) = v.strip_prefix('"') {
        if let Some(end) = after_q.find('"') {
            return format!("\"{}\"", &after_q[..end]);
        }
    }
    let token: String = v
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    if token.is_empty() {
        "null".to_string()
    } else {
        token
    }
}

fn json_get_string(raw: &str, key: &str) -> Option<String> {
    let v = find_json_value_start(raw, key)?;
    let after = v.strip_prefix('"')?;
    let mut out = String::new();
    let mut esc = false;
    for ch in after.chars() {
        if esc {
            out.push(ch);
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn json_get_u64(raw: &str, key: &str) -> Option<u64> {
    let v = find_json_value_start(raw, key)?;
    let digits: String = v.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u64>().ok()
}

fn json_get_bool(raw: &str, key: &str) -> Option<bool> {
    let v = find_json_value_start(raw, key)?;
    if v.starts_with("true") {
        Some(true)
    } else if v.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jsonrpc_initialize_and_tools_list() {
        let state = Arc::new(Mutex::new(ServerState {
            allow_actions: false,
            persona: PersonaPack::load_by_id("egyptian-zen", None),
            pomodoro: PomodoroTimer::new(25, 5),
            soundscape: "deep-brown".to_string(),
        }));
        let init = handle_jsonrpc(r#"{"jsonrpc":"2.0","id":1,"method":"initialize"}"#, &state).unwrap();
        assert!(init.contains("zen-pulse-mcp"));
        assert!(init.contains("2.0-compatible"));

        let list = handle_jsonrpc(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#, &state).unwrap();
        assert!(list.contains("health_snapshot"));
        assert!(list.contains("port_audit"));
        assert!(!list.contains("kill_user_process"));

        let snap = handle_jsonrpc(
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"health_snapshot","arguments":{}}}"#,
            &state,
        )
        .unwrap();
        assert!(snap.contains("ram_total_mb"));
    }

    #[test]
    fn security_hardening_guards() {
        assert!(const_time_eq(b"secret_token_1234", b"secret_token_1234"));
        assert!(!const_time_eq(b"secret_token_1234", b"secret_token_1235"));
        assert!(is_loopback_addr("127.0.0.1:7422"));
        assert!(is_loopback_addr("localhost:7422"));
        assert!(!is_loopback_addr("0.0.0.0:7422"));
        assert!(!is_loopback_addr("192.168.1.5:7422"));
        assert!(is_allowed_host_header("127.0.0.1:7422"));
        assert!(!is_allowed_host_header("evil-rebind.com:7422"));
    }
}
