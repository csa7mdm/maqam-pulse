// Maqam Pulse v1.5.0 — Central Zen Focus Sanctuary & Marketplace (/market + /api/market/*)
// Zero-bloat Cloudflare Edge + D1 (RELAY_DB, $0/mo) module.
// Supports Official YouTube (MOODFORM), Spotify Embed, Anghami Embed, Local Flow WAV, and JSON Themes.

export function sanitizeMarketUrl(rawUrl, source) {
  const s = String(rawUrl || "").trim();
  if (!s) return null;
  if (source === "local" && s.startsWith("local://")) return s;
  if (source === "theme" && s.startsWith("theme://")) return s;
  let u;
  try { u = new URL(s); } catch { return null; }
  if (u.protocol !== "https:" && u.protocol !== "http:") return null;
  const host = u.hostname.toLowerCase();
  if (host === "youtube.com" || host === "www.youtube.com" || host === "m.youtube.com" || host === "youtu.be" || host === "music.youtube.com") {
    return { source: "youtube", url: u.toString() };
  }
  if (host === "open.spotify.com") {
    return { source: "spotify", url: u.toString() };
  }
  if (host === "play.anghami.com" || host === "widget.anghami.com" || host === "anghami.com" || host === "www.anghami.com") {
    return { source: "anghami", url: u.toString() };
  }
  return null;
}

export const MARKET_HTML = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Maqam Pulse · Zen Focus Sanctuary & Marketplace (/market)</title>
<style>
  :root{
    --bg:#090C10;--card:#111720;--card2:#0D131B;--border:#1E2A38;
    --teal:#5EEAD4;--teal-dim:#132A29;--warm:#E2B887;--txt:#F1F5F9;--mut:#94A3B8;
    --green:#1DB954;--purple:#A855F7;
  }
  *{box-sizing:border-box;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Inter,system-ui,sans-serif;}
  body{
    margin:0;min-height:100vh;color:var(--txt);
    background:radial-gradient(circle at 28% 24%,rgba(45,212,191,.10),transparent 42%),
               radial-gradient(circle at 78% 18%,rgba(226,184,135,.07),transparent 38%),
               var(--bg);
    padding:20px 18px 44px;
  }
  .wrap{max-width:1220px;margin:0 auto;}
  .top{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;margin-bottom:20px;}
  .brand{display:flex;align-items:center;gap:10px;font-weight:700;letter-spacing:.4px;font-size:16px;}
  .dot-ring{width:22px;height:22px;border-radius:50%;border:2px solid var(--teal);display:grid;place-items:center;}
  .dot-core{width:7px;height:7px;border-radius:50%;background:var(--teal);animation:breathe 6s ease-in-out infinite;}
  @keyframes breathe{0%,100%{opacity:.55;transform:scale(.92)}50%{opacity:1;transform:scale(1.12)}}
  @media (prefers-reduced-motion:reduce){.dot-core,.aura-ring{animation:none!important;}}
  .intents{display:flex;flex-wrap:wrap;gap:8px;}
  .pill{background:#131A23;border:1px solid var(--border);color:var(--mut);padding:7px 14px;border-radius:999px;font-size:12.5px;font-weight:600;cursor:pointer;transition:.18s;}
  .pill:hover{border-color:#334155;color:var(--txt);}
  .pill.active{background:var(--teal-dim);border-color:var(--teal);color:var(--teal);}
  .badge{background:#101720;border:1px solid var(--border);padding:6px 12px;border-radius:999px;font-size:11.5px;color:#CBD5E1;display:flex;align-items:center;gap:7px;}
  .badge i{width:7px;height:7px;border-radius:50%;background:#34D399;display:inline-block;}
  .grid{display:grid;grid-template-columns:1.55fr 1fr;gap:18px;}
  @media(max-width:960px){.grid{grid-template-columns:1fr;}}
  .card{background:linear-gradient(180deg,rgba(21,28,36,.94),rgba(15,21,28,.97));border:1px solid var(--border);border-radius:20px;padding:20px;box-shadow:0 14px 36px rgba(0,0,0,.38);}
  .kicker{font-size:11px;font-weight:700;letter-spacing:1px;color:#64748B;text-transform:uppercase;margin-bottom:10px;}
  .src-row{display:flex;flex-wrap:wrap;gap:8px;margin-bottom:14px;}
  .src-btn{background:#121821;border:1px solid #243040;color:#CBD5E1;padding:7px 12px;border-radius:10px;font-size:12px;font-weight:600;cursor:pointer;display:inline-flex;align-items:center;gap:6px;}
  .src-btn.active{background:var(--teal-dim);border-color:var(--teal);color:var(--teal);}
  .stage{background:#0B1016;border:1px solid #1E2B38;border-radius:16px;padding:18px;margin-bottom:16px;min-height:240px;display:flex;flex-direction:column;justify-content:space-between;gap:12px;}
  .stage-head{display:flex;align-items:flex-start;justify-content:space-between;gap:12px;flex-wrap:wrap;}
  .founding{display:inline-flex;align-items:center;gap:6px;background:#1C2430;border:1px solid rgba(226,184,135,.45);color:var(--warm);font-size:10.5px;font-weight:700;padding:4px 10px;border-radius:999px;margin-bottom:8px;}
  .title{font-size:20px;font-weight:700;margin:0 0 4px;}
  .sub{font-size:12.5px;color:var(--mut);margin:0;}
  .embed-box{width:100%;border-radius:12px;overflow:hidden;background:#080C11;border:1px solid #1B2735;min-height:152px;display:flex;align-items:center;justify-content:center;}
  .embed-box iframe{width:100%;border:0;display:block;}
  .paste-row{display:none;gap:8px;margin-bottom:12px;}
  .paste-row.show{display:flex;}
  .inp{flex:1;background:#0B1016;border:1px solid #263446;color:var(--txt);border-radius:10px;padding:9px 12px;font-size:12.5px;outline:none;}
  .inp:focus{border-color:var(--teal);}
  .btn-teal{background:var(--teal);color:#061717;border:0;border-radius:10px;padding:9px 14px;font-size:12.5px;font-weight:700;cursor:pointer;}
  .btn-ghost{background:#151E28;color:#CBD5E1;border:1px solid #283647;border-radius:10px;padding:7px 12px;font-size:12px;font-weight:600;cursor:pointer;text-decoration:none;display:inline-flex;align-items:center;gap:6px;}
  .mixer{display:grid;grid-template-columns:repeat(3,1fr);gap:10px;margin-top:8px;}
  @media(max-width:640px){.mixer{grid-template-columns:1fr;}}
  .mix-tile{background:#10161F;border:1px solid #1E293B;border-radius:14px;padding:12px;}
  .mix-top{display:flex;justify-content:space-between;align-items:center;font-size:12.5px;font-weight:600;margin-bottom:8px;}
  .mix-val{color:var(--teal);font-variant-numeric:tabular-nums;}
  input[type=range]{width:100%;accent-color:#5EEAD4;cursor:pointer;}
  .tabs{display:flex;gap:8px;margin-bottom:14px;}
  .m-list{display:flex;flex-direction:column;gap:10px;max-height:460px;overflow:auto;padding-right:2px;}
  .m-item{background:#0F151D;border:1px solid #1E2A38;border-radius:14px;padding:13px;transition:.16s;}
  .m-item.active{border-color:rgba(94,234,212,.6);background:#111E23;}
  .m-head{display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:4px;}
  .m-title{font-size:13.5px;font-weight:700;}
  .m-meta{font-size:11.5px;color:var(--mut);margin-bottom:8px;line-height:1.45;}
  .m-foot{display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;}
  .stars{display:inline-flex;gap:2px;align-items:center;}
  .star{background:none;border:0;color:#475569;font-size:14px;cursor:pointer;padding:1px 2px;}
  .star.on{color:var(--warm);}
  .swatch{width:14px;height:14px;border-radius:50%;display:inline-block;border:1px solid rgba(255,255,255,.25);}
  .modal-bg{position:fixed;inset:0;background:rgba(0,0,0,.68);display:none;align-items:center;justify-content:center;padding:16px;z-index:60;}
  .modal-bg.open{display:flex;}
  .modal{width:100%;max-width:440px;background:#121923;border:1px solid #28384A;border-radius:18px;padding:18px;}
  .modal label{display:block;font-size:12px;color:var(--mut);margin:10px 0 4px;}
  .modal select,.modal textarea{width:100%;background:#0B1016;border:1px solid #263446;color:var(--txt);border-radius:10px;padding:9px 11px;font-size:12.5px;}
  .toast{position:fixed;top:16px;left:50%;transform:translateX(-50%);background:#132A29;border:1px solid var(--teal);color:var(--teal);padding:8px 16px;border-radius:999px;font-size:12.5px;font-weight:700;display:none;z-index:90;}
  .footer-bar{margin-top:16px;display:flex;flex-wrap:wrap;justify-content:space-between;align-items:center;gap:10px;font-size:12px;color:#64748B;border-top:1px solid #18222F;padding-top:14px;}
  .footer-bar a{color:var(--teal);text-decoration:none;}
</style>
</head>
<body>
<div class="toast" id="toast"></div>
<div class="wrap">
  <div class="top">
    <div class="brand">
      <span class="dot-ring"><span class="dot-core"></span></span>
      <span>MAQAM PULSE</span>
      <span style="color:#64748B;font-weight:500;font-size:13px">· /market · Zen Focus Sanctuary</span>
    </div>
    <div class="intents" id="intentBar">
      <button class="pill active" data-intent="all">All Flows</button>
      <button class="pill" data-intent="focus">Deep Focus</button>
      <button class="pill" data-intent="flow">Creative Flow</button>
      <button class="pill" data-intent="calm">Calm Reset</button>
      <button class="pill" data-intent="night">Night Drift</button>
    </div>
    <div class="badge"><i></i>Desktop Widget: 608 KB · &lt;10 MB RAM</div>
  </div>

  <div class="grid">
    <!-- LEFT: LIVING ZEN PLAYER + AMBIENT LAYER MIXER -->
    <div class="card">
      <div class="kicker">Universal Zero-Bloat Sound Source</div>
      <div class="src-row" id="srcBar">
        <button class="src-btn active" data-src="youtube">▶ YouTube Live</button>
        <button class="src-btn" data-src="spotify"><span class="swatch" style="background:#1DB954"></span>Spotify Embed</button>
        <button class="src-btn" data-src="anghami"><span class="swatch" style="background:#A855F7"></span>Anghami Embed</button>
        <button class="src-btn" data-src="local">∞ Local Flow WAV</button>
        <button class="src-btn" id="btnTogglePaste">+ Paste Any URL</button>
      </div>

      <div class="paste-row" id="pasteRow">
        <input class="inp" id="pasteInput" placeholder="Paste YouTube, Spotify, or Anghami link (https://...)"/>
        <button class="btn-teal" id="btnLoadPaste">Play Live</button>
      </div>

      <div class="stage">
        <div class="stage-head">
          <div>
            <div class="founding" id="stageBadge">★ FOUNDING CONTRIBUTOR · MOODFORM</div>
            <h1 class="title" id="stageTitle">MOODFORM · Deep Focus Pomodoro Vol. 01</h1>
            <p class="sub" id="stageSub">@MOODFORMsound · Official Live URL (100% Organic Reach)</p>
          </div>
          <div style="display:flex;gap:8px;flex-wrap:wrap">
            <a class="btn-ghost" id="stageOpenExt" href="https://www.youtube.com/@MOODFORMsound" target="_blank" rel="noopener">↗ Open Original</a>
          </div>
        </div>
        <div class="embed-box" id="embedBox"></div>
        <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;font-size:12px;color:var(--mut)">
          <span id="stagePolicy">✓ Live URL mode counts 100% organic creator views · Zero artificial bots</span>
          <span>Neuro-Safe · 0 Strobe · OLED Calm</span>
        </div>
      </div>

      <div class="kicker">Ambient Texture Layer Mixer (Web Audio · 0 KB Download · Blend Over Any Source)</div>
      <div class="mixer">
        <div class="mix-tile">
          <div class="mix-top"><span>Soft Rain</span><span class="mix-val" id="valRain">0%</span></div>
          <input type="range" id="rngRain" min="0" max="100" value="0"/>
        </div>
        <div class="mix-tile">
          <div class="mix-top"><span>Warm Brown Noise</span><span class="mix-val" id="valBrown">0%</span></div>
          <input type="range" id="rngBrown" min="0" max="100" value="0"/>
        </div>
        <div class="mix-tile">
          <div class="mix-top"><span>Distant Cafe Hum</span><span class="mix-val" id="valCafe">0%</span></div>
          <input type="range" id="rngCafe" min="0" max="100" value="0"/>
        </div>
      </div>
    </div>

    <!-- RIGHT: COMMUNITY MARKETPLACE (D1 BACKED) -->
    <div class="card">
      <div class="kicker">Central Marketplace · Cloudflare D1 ($0/mo)</div>
      <div class="tabs">
        <button class="pill active" data-kind="soundscape">Soundscapes</button>
        <button class="pill" data-kind="theme">Widget Themes</button>
        <button class="pill" id="btnOpenSubmit" style="color:var(--warm);border-color:rgba(226,184,135,.4)">+ Submit</button>
      </div>
      <div class="m-list" id="marketList"><div class="sub">Loading curated flows from D1...</div></div>
    </div>
  </div>

  <div class="footer-bar">
    <div>Founding Audio Contributor: <a href="https://www.youtube.com/@MOODFORMsound" target="_blank" rel="noopener">MOODFORM (@MOODFORMsound)</a> · Pure-Rust Desktop Widget stays 608 KB / &lt;10 MB RAM</div>
    <div><a href="/app">Cloud Hub (/app)</a> · <a href="/mcp">AI / MCP (/mcp)</a></div>
  </div>
</div>

<!-- Submit Modal -->
<div class="modal-bg" id="submitModal">
  <div class="modal">
    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:6px">
      <b style="font-size:15px">Submit a Soundscape or Theme</b>
      <button class="btn-ghost" id="btnCloseSubmit">✕</button>
    </div>
    <p class="sub">Only official YouTube, Spotify, or Anghami URLs are accepted (100% policy-safe live playback).</p>
    <label>Type</label>
    <select id="subKind"><option value="soundscape">Soundscape (YouTube / Spotify / Anghami)</option><option value="theme">Widget Theme Palette</option></select>
    <label>Focus Intent</label>
    <select id="subIntent"><option value="focus">Deep Focus</option><option value="flow">Creative Flow</option><option value="calm">Calm Reset</option><option value="night">Night Drift</option></select>
    <label>Title</label>
    <input class="inp" id="subTitle" placeholder="e.g. Late Night Cairo Lo-Fi" style="width:100%"/>
    <label>Creator / Handle</label>
    <input class="inp" id="subCreator" placeholder="e.g. @MOODFORMsound" style="width:100%"/>
    <label>Official URL (YouTube / Spotify / Anghami)</label>
    <input class="inp" id="subUrl" placeholder="https://open.spotify.com/playlist/... or https://www.youtube.com/watch?v=..." style="width:100%"/>
    <label>Short Note</label>
    <textarea id="subDesc" rows="2" placeholder="Why this helps deep focus..."></textarea>
    <div style="display:flex;gap:8px;justify-content:flex-end;margin-top:14px">
      <button class="btn-ghost" id="btnCancelSubmit">Cancel</button>
      <button class="btn-teal" id="btnDoSubmit">Publish to /market</button>
    </div>
  </div>
</div>

<script>
(function(){
  const $ = (id) => document.getElementById(id);
  let items = [];
  let activeKind = "soundscape";
  let activeIntent = "all";
  let activeItemId = "";

  function toast(msg){
    const t = $("toast");
    t.textContent = msg;
    t.style.display = "block";
    clearTimeout(t._tm);
    t._tm = setTimeout(() => { t.style.display = "none"; }, 2600);
  }

  function esc(s){
    return String(s || "").replace(/[&<>"']/g, (c) => ({"&":"&amp;","<":"&lt;",">":"&gt;","\\"":"&quot;","'":"&#39;"}[c]));
  }

  function buildEmbedHtml(url, source){
    const s = String(url || "").trim();
    if(source === "local" || s.startsWith("local://")){
      return '<div style="padding:22px;text-align:center"><div style="color:#5EEAD4;font-weight:700;font-size:14px;margin-bottom:6px">∞ Local Zero-Seam Flow Sequencer Ready</div><div style="color:#94A3B8;font-size:12.5px;line-height:1.6">Right-click your desktop Maqam Pulse widget → <b>Focus &amp; Soundscape → Play Seamless Flow Music</b>.<br/>Scroll your mouse wheel over the pill to adjust volume ±5% live (0% browser CPU).</div></div>';
    }
    if(source === "youtube"){
      let vid = "", list = "";
      try {
        const u = new URL(s);
        if(u.hostname.includes("youtu.be")) vid = u.pathname.replace(/^\\//,"").split("/")[0];
        else {
          vid = u.searchParams.get("v") || "";
          list = u.searchParams.get("list") || "";
          if(!vid && u.pathname.startsWith("/embed/")) vid = u.pathname.split("/")[2] || "";
        }
      } catch {}
      if(vid){
        const src = "https://www.youtube-nocookie.com/embed/" + encodeURIComponent(vid) + "?rel=0&modestbranding=1";
        return '<iframe height="210" src="' + src + '" allow="autoplay; encrypted-media; picture-in-picture" allowfullscreen></iframe>';
      }
      if(list){
        const src = "https://www.youtube-nocookie.com/embed/videoseries?list=" + encodeURIComponent(list);
        return '<iframe height="210" src="' + src + '" allow="autoplay; encrypted-media; picture-in-picture" allowfullscreen></iframe>';
      }
      return '<div style="padding:22px;text-align:center"><div style="color:#E2B887;font-weight:700;font-size:14px;margin-bottom:8px">MOODFORM Official Channel (@MOODFORMsound)</div><div style="color:#94A3B8;font-size:12.5px;margin-bottom:12px">Open a session on YouTube or paste any MOODFORM video link above to stream inside this Sanctuary with Rain / Brown Noise mixing.</div><a class="btn-teal" style="text-decoration:none;display:inline-block" href="' + esc(s) + '" target="_blank" rel="noopener">▶ Open @MOODFORMsound on YouTube</a></div>';
    }
    if(source === "spotify"){
      try {
        const u = new URL(s);
        const parts = u.pathname.split("/").filter(Boolean);
        const idx = parts.findIndex((p) => ["track","playlist","album","episode"].includes(p));
        if(idx >= 0 && parts[idx+1]){
          const src = "https://open.spotify.com/embed/" + parts[idx] + "/" + encodeURIComponent(parts[idx+1]) + "?utm_source=generator&theme=0";
          return '<iframe height="152" src="' + src + '" allow="autoplay; clipboard-write; encrypted-media; fullscreen; picture-in-picture" loading="lazy"></iframe>';
        }
      } catch {}
    }
    if(source === "anghami"){
      try {
        const u = new URL(s);
        const parts = u.pathname.split("/").filter(Boolean);
        const idx = parts.findIndex((p) => ["song","playlist","album"].includes(p));
        if(idx >= 0 && parts[idx+1]){
          const src = "https://widget.anghami.com/" + parts[idx] + "/" + encodeURIComponent(parts[idx+1]) + "/?theme=dark&layout=list&lang=en";
          return '<iframe height="180" src="' + src + '" allow="autoplay; encrypted-media" loading="lazy"></iframe>';
        }
      } catch {}
    }
    return '<div style="padding:22px;text-align:center"><a class="btn-teal" style="text-decoration:none" href="' + esc(s) + '" target="_blank" rel="noopener">↗ Open Live Stream</a></div>';
  }

  function selectItem(it, countPlay){
    if(!it) return;
    activeItemId = it.id;
    $("stageBadge").style.display = it.is_founding ? "inline-flex" : "none";
    $("stageBadge").textContent = it.is_founding ? "★ FOUNDING CONTRIBUTOR · " + it.creator.toUpperCase() : "";
    $("stageTitle").textContent = it.title;
    $("stageSub").textContent = it.creator_handle + " · " + it.description;
    $("stageOpenExt").href = it.url.startsWith("http") ? it.url : "https://www.youtube.com/@MOODFORMsound";
    $("embedBox").innerHTML = buildEmbedHtml(it.url, it.source);
    document.querySelectorAll("#srcBar .src-btn[data-src]").forEach((b) => {
      b.classList.toggle("active", b.dataset.src === it.source);
    });
    renderList();
    if(countPlay && it.id && !it.id.startsWith("custom-")){
      fetch("/api/market/play", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({id:it.id})}).catch(()=>{});
    }
  }

  function renderList(){
    const box = $("marketList");
    const filtered = items.filter((it) => {
      if(it.kind !== activeKind) return false;
      if(activeIntent !== "all" && it.intent !== activeIntent) return false;
      return true;
    });
    if(!filtered.length){
      box.innerHTML = '<div class="sub" style="padding:12px">No items match this filter yet. Click "+ Submit" to add one!</div>';
      return;
    }
    box.innerHTML = "";
    filtered.forEach((it) => {
      const avg = it.rating_count > 0 ? (it.rating_sum / it.rating_count).toFixed(1) : "5.0";
      const div = document.createElement("div");
      div.className = "m-item" + (it.id === activeItemId ? " active" : "");
      let swatchHtml = "";
      if(it.theme_json){
        try {
          const t = JSON.parse(it.theme_json);
          swatchHtml = '<span class="swatch" style="background:linear-gradient(135deg,' + esc(t.bg) + ' 50%,' + esc(t.accent) + ' 50%)"></span> ';
        } catch {}
      }
      div.innerHTML =
        '<div class="m-head">' +
          '<span class="m-title">' + swatchHtml + esc(it.title) + '</span>' +
          '<span style="font-size:11px;color:#E2B887;font-weight:700">★ ' + avg + '</span>' +
        '</div>' +
        '<div class="m-meta">' + esc(it.creator_handle) + ' · ' + esc(it.source.toUpperCase()) + ' · ' + (it.plays || 0) + ' flows' + (it.is_founding ? ' · <span style="color:#5EEAD4">Founding</span>' : '') + '</div>' +
        '<div class="m-foot">' +
          '<button class="btn-teal btn-play" style="padding:6px 11px;font-size:11.5px">' + (it.kind === "theme" ? "Preview Theme" : (it.id === activeItemId ? "● Active" : "▶ Play Live")) + '</button>' +
          '<div class="stars" data-id="' + esc(it.id) + '">' + [1,2,3,4,5].map((n) => '<button class="star' + (n <= Math.round(Number(avg)) ? ' on' : '') + '" data-star="' + n + '" title="Rate ' + n + ' stars">★</button>').join("") + '</div>' +
        '</div>';
      div.querySelector(".btn-play").addEventListener("click", () => {
        if(it.kind === "theme"){
          toast("Right-click Desktop Widget → Appearance to apply " + it.title);
        } else {
          selectItem(it, true);
          toast("Loaded " + it.title);
        }
      });
      div.querySelectorAll(".star").forEach((sb) => {
        sb.addEventListener("click", async () => {
          const stars = Number(sb.dataset.star);
          const r = await fetch("/api/market/rate", {
            method:"POST", headers:{"Content-Type":"application/json"},
            body:JSON.stringify({id:it.id, stars})
          });
          if(r.ok){
            toast("Rated " + stars + "★ — thank you!");
            await loadItems(false);
          }
        });
      });
      box.appendChild(div);
    });
  }

  async function loadItems(selectFirst){
    try {
      const r = await fetch("/api/market/items");
      const data = await r.json();
      items = data.items || [];
      renderList();
      if(selectFirst && items.length){
        const first = items.find((x) => x.kind === "soundscape") || items[0];
        selectItem(first, false);
      }
    } catch {
      $("marketList").innerHTML = '<div class="sub">Could not load D1 marketplace. Refresh to retry.</div>';
    }
  }

  // Filters & Source buttons
  document.querySelectorAll("#intentBar .pill").forEach((b) => {
    b.addEventListener("click", () => {
      activeIntent = b.dataset.intent;
      document.querySelectorAll("#intentBar .pill").forEach((x) => x.classList.toggle("active", x === b));
      renderList();
    });
  });
  document.querySelectorAll(".tabs .pill[data-kind]").forEach((b) => {
    b.addEventListener("click", () => {
      activeKind = b.dataset.kind;
      document.querySelectorAll(".tabs .pill[data-kind]").forEach((x) => x.classList.toggle("active", x === b));
      renderList();
    });
  });
  document.querySelectorAll("#srcBar .src-btn[data-src]").forEach((b) => {
    b.addEventListener("click", () => {
      const match = items.find((x) => x.source === b.dataset.src && x.kind === "soundscape");
      if(match) selectItem(match, true);
      else toast("Paste any " + b.dataset.src + " link using + Paste Any URL!");
    });
  });
  $("btnTogglePaste").addEventListener("click", () => {
    $("pasteRow").classList.toggle("show");
    if($("pasteRow").classList.contains("show")) $("pasteInput").focus();
  });
  $("btnLoadPaste").addEventListener("click", () => {
    const raw = $("pasteInput").value.trim();
    if(!raw) return;
    let src = "youtube";
    if(raw.includes("spotify.com")) src = "spotify";
    else if(raw.includes("anghami.com")) src = "anghami";
    selectItem({
      id: "custom-" + Date.now(), kind: "soundscape", intent: "focus", source: src,
      title: "Custom " + src.toUpperCase() + " Live Session", creator: "You",
      creator_handle: "@live-url", is_founding: 0, url: raw,
      description: "Live user-pasted URL blended with your Ambient Texture Mixer."
    }, false);
    toast("Live stream loaded!");
  });

  // Submit Modal
  const closeMod = () => $("submitModal").classList.remove("open");
  $("btnOpenSubmit").addEventListener("click", () => $("submitModal").classList.add("open"));
  $("btnCloseSubmit").addEventListener("click", closeMod);
  $("btnCancelSubmit").addEventListener("click", closeMod);
  $("btnDoSubmit").addEventListener("click", async () => {
    const payload = {
      kind: $("subKind").value,
      intent: $("subIntent").value,
      title: $("subTitle").value.trim(),
      creator: $("subCreator").value.trim() || "Community",
      url: $("subUrl").value.trim(),
      description: $("subDesc").value.trim() || "Community curated focus session."
    };
    const r = await fetch("/api/market/items", {
      method:"POST", headers:{"Content-Type":"application/json"}, body:JSON.stringify(payload)
    });
    const res = await r.json();
    if(!r.ok){ toast(res.error || "Invalid URL — use YouTube, Spotify, or Anghami"); return; }
    closeMod();
    toast("Published to /market!");
    await loadItems(false);
  });

  // Zero-Download Web Audio Ambient Texture Mixer (Soft Rain / Warm Brown / Distant Cafe)
  let actx = null;
  const gains = { rain: null, brown: null, cafe: null };
  function ensureAudio(){
    if(actx) { if(actx.state === "suspended") actx.resume(); return; }
    const AC = window.AudioContext || window.webkitAudioContext;
    if(!AC) return;
    actx = new AC();
    const len = actx.sampleRate * 4;
    const makeNoise = (type, freq, q) => {
      const buf = actx.createBuffer(1, len, actx.sampleRate);
      const data = buf.getChannelData(0);
      let last = 0;
      for(let i=0;i<len;i++){
        const w = Math.random()*2 - 1;
        if(type === "brown"){ last = (last + 0.02 * w) / 1.02; data[i] = last * 3.2; }
        else { last = 0.72 * last + 0.28 * w; data[i] = last * 0.9; }
      }
      const src = actx.createBufferSource();
      src.buffer = buf; src.loop = true;
      const flt = actx.createBiquadFilter();
      flt.type = type === "brown" ? "lowpass" : "bandpass";
      flt.frequency.value = freq; flt.Q.value = q;
      const g = actx.createGain();
      g.gain.value = 0;
      src.connect(flt); flt.connect(g); g.connect(actx.destination);
      src.start();
      return g;
    };
    gains.rain = makeNoise("rain", 1450, 0.7);
    gains.brown = makeNoise("brown", 420, 0.5);
    gains.cafe = makeNoise("cafe", 520, 1.4);
  }

  [["rngRain","valRain","rain",0.22],["rngBrown","valBrown","brown",0.28],["rngCafe","valCafe","cafe",0.18]].forEach(([rid,vid,key,scale]) => {
    $(rid).addEventListener("input", () => {
      const v = Number($(rid).value);
      $(vid).textContent = v + "%";
      if(v > 0) ensureAudio();
      if(gains[key] && actx) gains[key].gain.setTargetAtTime((v / 100) * scale, actx.currentTime, 0.08);
    });
  });

  loadItems(true);
})();
</script>
</body>
</html>`;

export async function handleMarketRoute(request, env, url) {
  const path = url.pathname;
  const cors = { "Access-Control-Allow-Origin": "*", "Access-Control-Allow-Methods": "GET,POST,OPTIONS", "Access-Control-Allow-Headers": "Content-Type" };
  if (request.method === "OPTIONS" && path.startsWith("/api/market/")) {
    return new Response(null, { status: 204, headers: cors });
  }
  if (path === "/market" && request.method === "GET") {
    return new Response(MARKET_HTML, {
      status: 200,
      headers: { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "public, max-age=60" }
    });
  }
  if (path === "/api/market/items" && request.method === "GET") {
    const res = await env.RELAY_DB.prepare(
      "SELECT id,kind,intent,source,title,creator,creator_handle,is_founding,url,description,theme_json,rating_sum,rating_count,plays FROM market_items ORDER BY is_founding DESC, plays DESC LIMIT 60"
    ).all();
    return new Response(JSON.stringify({ ok: true, items: res.results || [] }), {
      headers: { ...cors, "Content-Type": "application/json", "Cache-Control": "public, max-age=30" }
    });
  }
  if (path === "/api/market/items" && request.method === "POST") {
    let body;
    try { body = await request.json(); } catch { return new Response(JSON.stringify({ error: "Invalid JSON" }), { status: 400, headers: cors }); }
    const kind = body.kind === "theme" ? "theme" : "soundscape";
    const intent = ["focus", "flow", "calm", "night"].includes(body.intent) ? body.intent : "focus";
    const title = String(body.title || "").trim().slice(0, 80);
    const creator = String(body.creator || "Community").trim().slice(0, 40);
    const handle = creator.startsWith("@") ? creator : "@" + creator.toLowerCase().replace(/[^a-z0-9_]/g, "").slice(0, 24);
    const desc = String(body.description || "Community focus session.").trim().slice(0, 180);
    if (title.length < 3) return new Response(JSON.stringify({ error: "Title must be at least 3 characters." }), { status: 400, headers: cors });
    let normSource = "theme";
    let normUrl = "theme://custom_" + Date.now();
    if (kind === "soundscape") {
      const checked = sanitizeMarketUrl(body.url, "soundscape");
      if (!checked) return new Response(JSON.stringify({ error: "Only official YouTube, Spotify, or Anghami URLs are allowed." }), { status: 400, headers: cors });
      normSource = checked.source;
      normUrl = checked.url;
    }
    const id = "usr-" + Date.now().toString(36) + "-" + Math.random().toString(36).slice(2, 6);
    const now = Math.floor(Date.now() / 1000);
    await env.RELAY_DB.prepare(
      "INSERT INTO market_items (id,kind,intent,source,title,creator,creator_handle,is_founding,url,description,theme_json,rating_sum,rating_count,plays,created_at) VALUES (?,?,?,?,?,?,?,0,?,?,NULL,5,1,1,?)"
    ).bind(id, kind, intent, normSource, title, creator, handle, normUrl, desc, now).run();
    return new Response(JSON.stringify({ ok: true, id }), { status: 201, headers: { ...cors, "Content-Type": "application/json" } });
  }
  if (path === "/api/market/rate" && request.method === "POST") {
    let body;
    try { body = await request.json(); } catch { return new Response(JSON.stringify({ error: "Invalid JSON" }), { status: 400, headers: cors }); }
    const id = String(body.id || "").trim();
    const stars = Math.max(1, Math.min(5, Math.round(Number(body.stars) || 0)));
    if (!id || stars < 1 || stars > 5) return new Response(JSON.stringify({ error: "Invalid rating" }), { status: 400, headers: cors });
    const ip = request.headers.get("CF-Connecting-IP") || "anon";
    const enc = new TextEncoder().encode(ip + ":" + id);
    const dig = await crypto.subtle.digest("SHA-256", enc);
    const voterHash = Array.from(new Uint8Array(dig)).slice(0, 12).map((b) => b.toString(16).padStart(2, "0")).join("");
    const prev = await env.RELAY_DB.prepare("SELECT stars FROM market_ratings WHERE item_id=? AND voter_hash=?").bind(id, voterHash).first();
    const now = Math.floor(Date.now() / 1000);
    if (prev) {
      const diff = stars - Number(prev.stars);
      await env.RELAY_DB.prepare("UPDATE market_ratings SET stars=?, updated_at=? WHERE item_id=? AND voter_hash=?").bind(stars, now, id, voterHash).run();
      await env.RELAY_DB.prepare("UPDATE market_items SET rating_sum = rating_sum + ? WHERE id=?").bind(diff, id).run();
    } else {
      await env.RELAY_DB.prepare("INSERT INTO market_ratings (item_id,voter_hash,stars,updated_at) VALUES (?,?,?,?)").bind(id, voterHash, stars, now).run();
      await env.RELAY_DB.prepare("UPDATE market_items SET rating_sum = rating_sum + ?, rating_count = rating_count + 1 WHERE id=?").bind(stars, id).run();
    }
    return new Response(JSON.stringify({ ok: true, id, stars }), { headers: { ...cors, "Content-Type": "application/json" } });
  }
  if (path === "/api/market/play" && request.method === "POST") {
    let body;
    try { body = await request.json(); } catch { return new Response(JSON.stringify({ error: "Invalid JSON" }), { status: 400, headers: cors }); }
    const id = String(body.id || "").trim();
    if (!id) return new Response(JSON.stringify({ error: "Missing id" }), { status: 400, headers: cors });
    await env.RELAY_DB.prepare("UPDATE market_items SET plays = plays + 1 WHERE id=?").bind(id).run();
    return new Response(JSON.stringify({ ok: true }), { headers: { ...cors, "Content-Type": "application/json" } });
  }
  return null;
}
