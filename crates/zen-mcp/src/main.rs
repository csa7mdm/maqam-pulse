//! Zen Pulse MCP (`zen-pulse-mcp`): Sub-10ms Pure-Rust Local System Health & Focus MCP Server.
//!
//! Zero external crates. Supports:
//! - Default `stdio` JSON-RPC 2.0 transport (Claude Desktop/Code, Antigravity, Cursor, OpenCode, Codex)
//! - `--http 127.0.0.1:7422 --token <secret>` Streamable HTTP MCP transport (ChatGPT Apps / Connectors)
//! - `--allow-actions` opt-in flag to expose guarded local actions (`kill_user_process`, `clean_temp_safe`)
//! - MCP 2.0 metadata hints (`_meta.ttlMs`, `_meta.cacheScope = "local"`).

use core_telemetry::PlatformTelemetryProvider;
use device_graph::{
    clean_temp_safe, kill_user_process, net_pulse, port_audit, storage_doctor, top_processes,
    DeviceGraph, WindowsTelemetryProvider,
};
use focus_audio::{PomodoroPhase, PomodoroTimer};
use persona_engine::PersonaPack;
use std::env;
use std::io::{self, BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

struct McpConfig {
    http_addr: Option<String>,
    bearer_token: Option<String>,
    allow_actions: bool,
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
        allow_actions: false,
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
            "--allow-actions" => cfg.allow_actions = true,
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

    if let Some(addr) = cfg.http_addr {
        run_http(&addr, cfg.bearer_token.as_deref(), state);
    } else {
        run_stdio(state);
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

fn run_http(addr: &str, token: Option<&str>, state: Arc<Mutex<ServerState>>) {
    let listener = match TcpListener::bind(addr) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("zen-pulse-mcp: failed to bind {addr}: {e}");
            std::process::exit(1);
        }
    };
    eprintln!("zen-pulse-mcp HTTP listening on http://{addr} (POST /mcp | GET /health)");
    for stream in listener.incoming().flatten() {
        handle_http_conn(stream, token, &state);
    }
}

fn handle_http_conn(mut stream: TcpStream, expected_token: Option<&str>, state: &Arc<Mutex<ServerState>>) {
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

    if method == "GET" && path == "/health" {
        let body = r#"{"ok":true,"service":"zen-pulse-mcp","version":"0.2.0"}"#;
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        return;
    }

    if let Some(tok) = expected_token {
        let expected_hdr = format!("authorization: bearer {}", tok.to_ascii_lowercase());
        let authorized = req
            .lines()
            .any(|l| l.trim().to_ascii_lowercase() == expected_hdr);
        if !authorized {
            let body = r#"{"error":"Unauthorized: Bearer token required"}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            return;
        }
    }

    if method == "POST" && path == "/mcp" {
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("").trim();
        let resp = handle_jsonrpc(body, state)
            .unwrap_or_else(|| r#"{"jsonrpc":"2.0","id":null,"result":{}}"#.to_string());
        let _ = write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            resp.len(),
            resp
        );
    } else {
        let body = r#"{"error":"Not Found"}"#;
        let _ = write!(
            stream,
            "HTTP/1.1 404 Not Found\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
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
            r#"{"protocolVersion":"2025-06-18","capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"zen-pulse-mcp","version":"0.2.0"},"_meta":{"mcpSpec":"2.0-compatible","cacheScope":"local","ttlMs":5000}}"#.to_string()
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
        r#"{"name":"health_snapshot","description":"Instant (<5ms) local PC health snapshot: CPU%, RAM MB, battery/AC, drives, and Zen persona status.","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":1500,"cacheScope":"local"}}"#,
        r#"{"name":"top_processes","description":"Instant (<8ms) Win32 list of top N memory-consuming processes on this PC.","inputSchema":{"type":"object","properties":{"limit":{"type":"integer","default":8}}},"_meta":{"ttlMs":2000,"cacheScope":"local"}}"#,
        r#"{"name":"port_audit","description":"Instant (<3ms) Win32 TCP listening port table with owning PID and process name (solves port-in-use).","inputSchema":{"type":"object","properties":{"port":{"type":"integer"}}},"_meta":{"ttlMs":2000,"cacheScope":"local"}}"#,
        r#"{"name":"net_pulse","description":"Fast local internet + DNS reachability and latency check (answers: is Wi-Fi down or just a site?).","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":5000,"cacheScope":"local"}}"#,
        r#"{"name":"device_graph","description":"Live connected displays, USB/HID inputs, and storage volumes.","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":10000,"cacheScope":"local"}}"#,
        r#"{"name":"storage_doctor","description":"Drive fill percentages and read-only %TEMP% reclaimable space estimate.","inputSchema":{"type":"object","properties":{}},"_meta":{"ttlMs":30000,"cacheScope":"local"}}"#,
        r#"{"name":"focus_session","description":"Control or inspect Zen Pulse Pomodoro focus timer (action: status|start|pause|stop, minutes, soundscape).","inputSchema":{"type":"object","properties":{"action":{"type":"string"},"minutes":{"type":"integer"},"soundscape":{"type":"string"}}}}"#,
    ];
    if allow_actions {
        tools.push(r#"{"name":"kill_user_process","description":"Guarded user-process termination (refuses protected Windows system processes; requires pid + confirm_name; defaults to dry_run=true).","inputSchema":{"type":"object","properties":{"pid":{"type":"integer"},"confirm_name":{"type":"string"},"dry_run":{"type":"boolean","default":true}},"required":["pid","confirm_name"]}}"#);
        tools.push(r#"{"name":"clean_temp_safe","description":"Guarded %TEMP% cleanup for files older than min_age_days (defaults to dry_run=true).","inputSchema":{"type":"object","properties":{"min_age_days":{"type":"integer","default":7},"dry_run":{"type":"boolean","default":true}}}}"#);
    }
    format!(r#"{{"tools":[{}]}}"#, tools.join(","))
}

fn dispatch_tool(name: &str, raw_req: &str, state: &Arc<Mutex<ServerState>>) -> String {
    match name {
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
}
