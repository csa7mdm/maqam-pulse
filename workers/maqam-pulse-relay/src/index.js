// Maqam Pulse — $0/mo Cloudflare Worker Hub, Glass-Box Public Trends & Creator Live Tracker
// Zero PII: accepts ONLY strict allowlisted bucket counts; stores zero IPs, hostnames, or user IDs.

const ALLOWED_ISSUES = new Set(["RAM_PRESSURE", "RAM_ELEVATED", "DISK_HIGH", "TEMP_BLOAT", "NET_OFFLINE", "DNS_FAIL"]);
const ALLOWED_OS = new Set(["windows", "macos", "linux"]);
const ALLOWED_RAM = new Set(["<=8", "16", "32", "64+"]);

// Lightweight in-memory edge counters (zero-cost starter; bind KV/D1 for multi-region persistence)
const trendState = {
  submissions: 0,
  by_os: { windows: 0, macos: 0, linux: 0 },
  by_issue: {},
  started_at: new Date().toISOString(),
};

const DASHBOARD_HTML = `<!doctype html>
<html lang="ar" dir="rtl">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Maqam Pulse · Creator Live Hub & Public Trends</title>
<style>
  :root { --bg:#0A0F16; --card:#131C27; --border:#24364A; --teal:#2DD4BF; --gold:#E5C07B; --txt:#F8FAFC; --mut:#94A3B8; }
  * { box-sizing:border-box; font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Tahoma,sans-serif; }
  body { margin:0; background:var(--bg); color:var(--txt); padding:20px; max-width:920px; margin-inline:auto; }
  h1 { margin:0 0 6px; font-size:26px; }
  .sub { color:var(--mut); margin-bottom:20px; font-size:14px; }
  .grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(200px,1fr)); gap:12px; margin-bottom:18px; }
  .kpi { background:var(--card); border:1px solid var(--border); border-radius:16px; padding:16px; }
  .kpi .lbl { color:var(--mut); font-size:12px; }
  .kpi .val { font-size:28px; font-weight:800; color:var(--teal); margin-top:4px; }
  .card { background:var(--card); border:1px solid var(--border); border-radius:18px; padding:18px; margin-bottom:14px; }
  a.btn { display:inline-block; background:#142730; border:1px solid #2DD4BF66; color:#5EEAD4; text-decoration:none; padding:10px 14px; border-radius:12px; font-weight:700; font-size:13px; margin:4px; }
  .badge { display:inline-block; background:#0F2929; color:#5EEAD4; padding:3px 10px; border-radius:999px; font-size:11px; font-weight:700; }
</style>
</head>
<body>
  <span class="badge">● Maqam Pulse v1.0.0 · Live Creator Hub</span>
  <h1>⚡ مقام بلس (Maqam Pulse · ونيس)</h1>
  <div class="sub">لوحة المتابعة الحية للمؤسس (@csa7mdm) + تريندات المجتمع الشفافة (Zero-PII Glass-Box)</div>

  <div class="grid">
    <div class="kpi"><div class="lbl">GitHub Stars (Live)</div><div class="val" id="stars">--</div></div>
    <div class="kpi"><div class="lbl">GitHub Forks</div><div class="val" id="forks">--</div></div>
    <div class="kpi"><div class="lbl">Latest Release Downloads</div><div class="val" id="dls">--</div></div>
    <div class="kpi"><div class="lbl">Glass-Box Trend Pings</div><div class="val" id="pings">--</div></div>
  </div>

  <div class="card">
    <div style="font-weight:800;margin-bottom:10px">🚀 روابط المتابعة المباشرة (1-Click Tracking)</div>
    <a class="btn" href="https://github.com/csa7mdm/maqam-pulse" target="_blank">📦 GitHub Repo</a>
    <a class="btn" href="https://github.com/csa7mdm/maqam-pulse/graphs/traffic" target="_blank">📈 GitHub Traffic &amp; Views</a>
    <a class="btn" href="https://github.com/csa7mdm/maqam-pulse/releases/tag/v1.0.0" target="_blank">🏷️ Release v1.0.0 (.mcpb)</a>
    <a class="btn" href="https://github.com/punkpeye/awesome-mcp-servers/pull/21951" target="_blank">PR: awesome-mcp (98k ⭐)</a>
    <a class="btn" href="https://github.com/rust-unofficial/awesome-rust/pull/3164" target="_blank">PR: awesome-rust (61k ⭐)</a>
    <a class="btn" href="https://github.com/TaKO8Ki/awesome-alternatives-in-rust/pull/177" target="_blank">PR: alternatives-rust (4.1k ⭐)</a>
    <a class="btn" href="https://github.com/ruanyf/weekly/issues/14399" target="_blank">Issue: ruanyf/weekly (109k ⭐)</a>
  </div>

  <div class="card">
    <div style="font-weight:800;margin-bottom:8px">🔍 Glass-Box Privacy Pledge</div>
    <div style="color:var(--mut);font-size:13.5px;line-height:1.6">
      هذا الهب لا يخزن أي عنوان IP أو اسم جهاز أو مسار ملف. يستقبل فقط عدادات اختيارية مشروحة عبر <code>zen-pulse-mcp --preview-trends</code>.
    </div>
  </div>

<script>
async function loadLive() {
  try {
    const [repo, rel, trends] = await Promise.all([
      fetch('https://api.github.com/repos/csa7mdm/maqam-pulse').then(r=>r.json()),
      fetch('https://api.github.com/repos/csa7mdm/maqam-pulse/releases/latest').then(r=>r.json()),
      fetch('/api/trends').then(r=>r.json()).catch(()=>({submissions:0}))
    ]);
    document.getElementById('stars').textContent = repo.stargazers_count ?? 0;
    document.getElementById('forks').textContent = repo.forks_count ?? 0;
    const totalDl = (rel.assets || []).reduce((s, a) => s + (a.download_count || 0), 0);
    document.getElementById('dls').textContent = totalDl;
    document.getElementById('pings').textContent = trends.submissions ?? 0;
  } catch {}
}
loadLive();
</script>
</body>
</html>`;

export default {
  async fetch(request) {
    const url = new URL(request.url);
    const cors = {
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
      "Access-Control-Allow-Headers": "Content-Type",
    };
    if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: cors });

    if (url.pathname === "/" || url.pathname === "/pulse") {
      return new Response(DASHBOARD_HTML, {
        headers: { "Content-Type": "text/html; charset=utf-8", "X-Content-Type-Options": "nosniff" },
      });
    }

    if (url.pathname === "/api/trends" && request.method === "GET") {
      return Response.json({ pii_stored: false, ...trendState }, { headers: cors });
    }

    if (url.pathname === "/api/trends" && request.method === "POST") {
      try {
        const body = await request.json();
        if (body.schema !== "maqam-pulse-trends-v1") {
          return Response.json({ ok: false, error: "invalid schema" }, { status: 400, headers: cors });
        }
        const os = ALLOWED_OS.has(body.os_family) ? body.os_family : null;
        const ram = ALLOWED_RAM.has(body.ram_tier_gb) ? body.ram_tier_gb : null;
        if (!os || !ram) {
          return Response.json({ ok: false, error: "invalid allowlist field" }, { status: 400, headers: cors });
        }
        trendState.submissions += 1;
        trendState.by_os[os] = (trendState.by_os[os] || 0) + 1;
        if (Array.isArray(body.issue_buckets)) {
          for (const code of body.issue_buckets.slice(0, 6)) {
            if (ALLOWED_ISSUES.has(code)) {
              trendState.by_issue[code] = (trendState.by_issue[code] || 0) + 1;
            }
          }
        }
        return Response.json({ ok: true, accepted_pii_fields: [] }, { headers: cors });
      } catch {
        return Response.json({ ok: false, error: "bad json" }, { status: 400, headers: cors });
      }
    }

    return Response.json({ ok: true, service: "maqam-pulse-hub", version: "1.0.0" }, { headers: cors });
  },
};
