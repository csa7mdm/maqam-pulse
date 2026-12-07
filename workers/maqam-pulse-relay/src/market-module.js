// Maqam Pulse v1.7.0 — Zen Ambient Soundscape Studio & Creator Marketplace (/market + /api/market/*)
// 8 Procedural Web Audio Layers + True Zero-Seam (cos^2+sin^2=1 Overlap-Add) .WAV Loop Export + D1 Recipe Publishing ($0/mo).

export function sanitizeMarketUrl(rawUrl, source) {
  const s = String(rawUrl || "").trim();
  if (!s) return null;
  if (source === "recipe" && s.startsWith("recipe://")) return { source: "recipe", url: s };
  if (source === "local" && s.startsWith("local://")) return { source: "local", url: s };
  if (source === "theme" && s.startsWith("theme://")) return { source: "theme", url: s };
  let u;
  try { u = new URL(s); } catch { return null; }
  if (u.protocol !== "https:" && u.protocol !== "http:") return null;
  const host = u.hostname.toLowerCase();
  if (host === "youtube.com" || host === "www.youtube.com" || host === "m.youtube.com" || host === "youtu.be" || host === "music.youtube.com") {
    return { source: "youtube", url: u.toString() };
  }
  return null;
}

export const MARKET_HTML = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Maqam Pulse · Zen Ambient Soundscape Studio &amp; Marketplace (/market)</title>
<style>
  :root{--bg:#080B10;--card:#111822;--card2:#0C1219;--border:#1E2B3A;--teal:#5EEAD4;--teal-dim:#122B2B;--warm:#E2B887;--txt:#F1F5F9;--mut:#94A3B8;}
  *{box-sizing:border-box;font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Inter,system-ui,sans-serif;}
  body{margin:0;min-height:100vh;color:var(--txt);background:radial-gradient(circle at 22% 20%,rgba(94,234,212,.09),transparent 42%),radial-gradient(circle at 82% 16%,rgba(226,184,135,.07),transparent 38%),var(--bg);padding:20px 18px 44px;}
  .wrap{max-width:1240px;margin:0 auto;}
  .top{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:12px;margin-bottom:18px;}
  .brand{display:flex;align-items:center;gap:10px;font-weight:700;letter-spacing:.4px;font-size:16px;}
  .dot-ring{width:22px;height:22px;border-radius:50%;border:2px solid var(--teal);display:grid;place-items:center;}
  .dot-core{width:7px;height:7px;border-radius:50%;background:var(--teal);animation:breathe 6s ease-in-out infinite;}
  @keyframes breathe{0%,100%{opacity:.55;transform:scale(.92)}50%{opacity:1;transform:scale(1.12)}}
  @media (prefers-reduced-motion:reduce){.dot-core{animation:none!important;}}
  .presets{display:flex;flex-wrap:wrap;gap:7px;}
  .pill{background:#121923;border:1px solid var(--border);color:var(--mut);padding:7px 13px;border-radius:999px;font-size:12px;font-weight:600;cursor:pointer;transition:.16s;}
  .pill:hover{border-color:#334155;color:var(--txt);}
  .pill.active{background:var(--teal-dim);border-color:var(--teal);color:var(--teal);}
  .badge{background:#101720;border:1px solid var(--border);padding:6px 12px;border-radius:999px;font-size:11.5px;color:#CBD5E1;display:flex;align-items:center;gap:7px;}
  .badge i{width:7px;height:7px;border-radius:50%;background:#34D399;display:inline-block;}
  .grid{display:grid;grid-template-columns:1.68fr 1fr;gap:18px;}
  @media(max-width:980px){.grid{grid-template-columns:1fr;}}
  .card{background:linear-gradient(180deg,rgba(20,28,38,.95),rgba(13,19,27,.98));border:1px solid var(--border);border-radius:20px;padding:20px;box-shadow:0 14px 36px rgba(0,0,0,.38);}
  .kicker{font-size:11px;font-weight:700;letter-spacing:1px;color:#64748B;text-transform:uppercase;margin-bottom:10px;display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;}
  .mixer-grid{display:grid;grid-template-columns:repeat(4,1fr);gap:10px;margin-bottom:16px;}
  @media(max-width:760px){.mixer-grid{grid-template-columns:repeat(2,1fr);}}
  .tile{background:#0E151E;border:1px solid #1C2836;border-radius:14px;padding:12px;transition:.16s;}
  .tile.on{border-color:rgba(94,234,212,.5);background:#101D22;}
  .tile.warm.on{border-color:rgba(226,184,135,.55);background:#191815;}
  .tile-top{display:flex;justify-content:space-between;align-items:center;font-size:12.5px;font-weight:600;margin-bottom:4px;}
  .tile-sub{font-size:10.5px;color:#64748B;margin-bottom:8px;}
  .val{color:var(--teal);font-variant-numeric:tabular-nums;font-size:12px;font-weight:700;}
  .tile.warm .val{color:var(--warm);}
  input[type=range]{width:100%;accent-color:#5EEAD4;cursor:pointer;}
  .tile.warm input[type=range]{accent-color:#E2B887;}
  .action-bar{background:#0B1017;border:1px solid #1E2E3B;border-radius:16px;padding:14px;display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:10px;}
  .inp{background:#0D141D;border:1px solid #263547;color:var(--txt);border-radius:10px;padding:9px 12px;font-size:12.5px;outline:none;}
  .inp:focus{border-color:var(--teal);}
  .btn-teal{background:var(--teal);color:#061717;border:0;border-radius:10px;padding:9px 14px;font-size:12.5px;font-weight:700;cursor:pointer;}
  .btn-teal:disabled{opacity:.5;cursor:wait;}
  .btn-ghost{background:#151F2B;color:#CBD5E1;border:1px solid #2A3A4D;border-radius:10px;padding:8px 13px;font-size:12px;font-weight:600;cursor:pointer;text-decoration:none;display:inline-flex;align-items:center;gap:6px;}
  .btn-orb{width:40px;height:40px;border-radius:50%;background:var(--teal-dim);border:1.8px solid var(--teal);color:var(--teal);font-size:14px;font-weight:800;cursor:pointer;display:grid;place-items:center;}
  .m-list{display:flex;flex-direction:column;gap:10px;max-height:470px;overflow:auto;padding-right:2px;}
  .m-item{background:#0E141D;border:1px solid #1D2937;border-radius:14px;padding:13px;transition:.16s;}
  .m-item.active{border-color:rgba(94,234,212,.6);background:#101D22;}
  .m-head{display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:4px;}
  .m-title{font-size:13.5px;font-weight:700;}
  .m-meta{font-size:11.5px;color:var(--mut);margin-bottom:8px;line-height:1.45;}
  .m-foot{display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;}
  .stars{display:inline-flex;gap:2px;}
  .star{background:none;border:0;color:#475569;font-size:14px;cursor:pointer;padding:1px 2px;}
  .star.on{color:var(--warm);}
  .toast{position:fixed;top:16px;left:50%;transform:translateX(-50%);background:#122B2B;border:1px solid var(--teal);color:var(--teal);padding:8px 16px;border-radius:999px;font-size:12.5px;font-weight:700;display:none;z-index:90;}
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
      <span style="color:#64748B;font-weight:500;font-size:13px">· /market · Zen Ambient Studio</span>
    </div>
    <div class="presets" id="presetBar">
      <button class="pill active" data-preset="cairo">Cairo Rainy Night</button>
      <button class="pill" data-preset="focus">Deep Focus Brown</button>
      <button class="pill" data-preset="ocean">Alexandria Dawn</button>
      <button class="pill" data-preset="cafe">Cozy Study Cafe</button>
      <button class="pill" data-preset="clear">Reset All</button>
    </div>
    <div class="badge"><i></i>Zero-Seam cos²+sin²=1 Loop Export · $0/mo</div>
  </div>

  <div class="grid">
    <!-- LEFT: 8-LAYER PROCEDURAL AMBIENT STUDIO + ZERO-SEAM WAV EXPORT -->
    <div class="card">
      <div class="kicker">
        <span>8-Layer Ambient Soundscape Studio (0 KB Download · Neuro-Safe)</span>
        <span style="color:var(--teal)" id="masterState">Click any slider or ▶ to listen live</span>
      </div>

      <div class="mixer-grid" id="mixerGrid"></div>

      <div class="action-bar">
        <div style="display:flex;align-items:center;gap:10px;flex:1;min-width:240px">
          <button class="btn-orb" id="btnPlayToggle" title="Play / Pause Live Mix">▶</button>
          <input class="inp" id="mixName" value="Cairo Rainy Midnight" placeholder="Name your ambient mix..." style="flex:1;min-width:140px"/>
          <select class="inp" id="exportDur" title="Seamless Loop Length">
            <option value="15">15s Loop</option>
            <option value="30" selected>30s Loop (Recommended)</option>
            <option value="60">60s Loop</option>
          </select>
        </div>
        <div style="display:flex;gap:8px;flex-wrap:wrap">
          <button class="btn-ghost" id="btnExportWav">↓ Export Seamless .WAV</button>
          <button class="btn-teal" id="btnPublishMix">★ Publish to /market</button>
        </div>
      </div>
      <div style="margin-top:10px;font-size:11.5px;color:#64748B;line-height:1.5">
        ✓ <b>Guaranteed Zero-Seam Math:</b> Renders <code>duration + 4s</code> offline and folds the tail into the head with an Equal-Power Cosine Crossfade (<code>cos²+sin²=1</code>) so your ear never hears a click or cut. Drop the exported <code>.wav</code> into <code>%LOCALAPPDATA%\ZenPulse\audio_cache</code> to play inside your Desktop Widget!
      </div>
    </div>

    <!-- RIGHT: COMMUNITY MARKETPLACE (RECIPES + MOODFORM + THEMES ON D1) -->
    <div class="card">
      <div class="kicker">
        <span>Central Marketplace · Cloudflare D1</span>
        <span id="itemCount">Loading...</span>
      </div>
      <div class="presets" style="margin-bottom:12px">
        <button class="pill active" data-kind="all">All Mixes</button>
        <button class="pill" data-kind="recipe">Ambient Recipes</button>
        <button class="pill" data-kind="theme">Widget Themes</button>
      </div>
      <div class="m-list" id="marketList"><div style="color:var(--mut);font-size:12.5px">Loading curated mixes from D1...</div></div>
    </div>
  </div>

  <div class="footer-bar">
    <div>Founding Audio Contributor: <a href="https://www.youtube.com/@MOODFORMsound" target="_blank" rel="noopener">MOODFORM (@MOODFORMsound)</a> · Spotify/Anghami/Local Players are captured natively inside the Desktop Widget!</div>
    <div><a href="/app">Cloud Hub (/app)</a> · <a href="/mcp">AI / MCP (/mcp)</a></div>
  </div>
</div>

<script>
(function(){
  const $ = (id) => document.getElementById(id);
  const LAYERS = [
    { key:"rain",   name:"Soft Rain",    sub:"Gentle window rain",     warm:false, def:38, scale:0.24 },
    { key:"brown",  name:"Warm Brown",   sub:"Deep -6dB/oct calm",     warm:true,  def:28, scale:0.30 },
    { key:"cafe",   name:"Distant Cafe", sub:"Warm low-mid murmur",    warm:false, def:0,  scale:0.20 },
    { key:"fire",   name:"Fireplace",    sub:"Soft hearth crackle",    warm:true,  def:20, scale:0.22 },
    { key:"ocean",  name:"Ocean Waves",  sub:"Slow 0.12Hz surf",       warm:false, def:0,  scale:0.24 },
    { key:"wind",   name:"Night Wind",   sub:"Airy desert breeze",     warm:false, def:0,  scale:0.20 },
    { key:"vinyl",  name:"Vinyl Dust",   sub:"Warm lo-fi warmth",      warm:true,  def:12, scale:0.15 },
    { key:"pad",    name:"Maqam Pad",    sub:"Calm D-Hijaz drone",     warm:false, def:16, scale:0.12 }
  ];
  const PRESETS = {
    cairo: { name:"Cairo Rainy Midnight", vals:{ rain:42, brown:28, cafe:0, fire:22, ocean:0, wind:0, vinyl:14, pad:18 } },
    focus: { name:"Deep Focus Brown",     vals:{ rain:15, brown:55, cafe:0, fire:0, ocean:0, wind:10, vinyl:0, pad:12 } },
    ocean: { name:"Alexandria Dawn",      vals:{ rain:0, brown:20, cafe:0, fire:0, ocean:52, wind:24, vinyl:0, pad:15 } },
    cafe:  { name:"Cozy Study Cafe",      vals:{ rain:24, brown:18, cafe:46, fire:16, ocean:0, wind:0, vinyl:18, pad:0 } },
    clear: { name:"Custom Focus Mix",     vals:{ rain:0, brown:0, cafe:0, fire:0, ocean:0, wind:0, vinyl:0, pad:0 } }
  };

  let state = {};
  LAYERS.forEach((l) => { state[l.key] = l.def; });
  let isPlaying = false, actx = null, liveGains = {}, items = [], activeKind = "all";

  function toast(msg){
    const t = $("toast"); t.textContent = msg; t.style.display = "block";
    clearTimeout(t._tm); t._tm = setTimeout(() => { t.style.display = "none"; }, 2800);
  }
  function esc(s){
    return String(s || "").replace(/[&<>]/g, (c) => ({"&":"&amp;","<":"&lt;",">":"&gt;"}[c])).replace(/"/g, "&quot;").replace(/'/g, "&#39;");
  }

  // Deterministic seeded PRNG so live preview & offline WAV export sound identical!
  function mulberry32(a){
    return function(){
      a |= 0; a = a + 0x6D2B79F5 | 0;
      let t = Math.imul(a ^ a >>> 15, 1 | a);
      t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t;
      return ((t ^ t >>> 14) >>> 0) / 4294967296;
    };
  }

  // Build all 8 procedural layers into ANY AudioContext (live OR OfflineAudioContext!)
  function buildGraph(ctx, durSecs, layerVals){
    const sr = ctx.sampleRate;
    const len = Math.floor(sr * durSecs);
    const rng = mulberry32(1337);
    const outGains = {};

    function mkNoise(kind){
      const buf = ctx.createBuffer(2, len, sr);
      for(let ch = 0; ch < 2; ch++){
        const d = buf.getChannelData(ch);
        let b0 = 0, b1 = 0, last = 0;
        for(let i = 0; i < len; i++){
          const w = rng() * 2 - 1;
          if(kind === "brown"){
            last = (last + 0.02 * w) / 1.02;
            d[i] = last * 3.1;
          } else if(kind === "fire"){
            last = (last + 0.03 * w) / 1.03;
            const crackle = rng() > 0.9992 ? (rng() * 1.4 - 0.7) : 0;
            d[i] = last * 1.8 + crackle;
          } else if(kind === "vinyl"){
            b0 = 0.85 * b0 + 0.15 * w;
            const pop = rng() > 0.9996 ? (rng() * 0.5 - 0.25) : 0;
            d[i] = b0 * 0.35 + pop;
          } else if(kind === "ocean"){
            last = (last + 0.025 * w) / 1.025;
            const wave = 0.55 + 0.45 * Math.sin(2 * Math.PI * 0.12 * (i / sr) + ch * 0.4);
            d[i] = last * 2.8 * wave;
          } else if(kind === "wind"){
            b0 = 0.92 * b0 + 0.08 * w;
            const gust = 0.65 + 0.35 * Math.sin(2 * Math.PI * 0.09 * (i / sr) + ch * 0.7);
            d[i] = b0 * 2.2 * gust;
          } else {
            b0 = 0.78 * b0 + 0.22 * w;
            b1 = 0.94 * b1 + 0.06 * b0;
            d[i] = (b0 * 0.6 + b1 * 0.4) * 1.1;
          }
        }
      }
      const src = ctx.createBufferSource();
      src.buffer = buf;
      src.loop = true;
      return src;
    }

    const specs = [
      { key:"rain",  kind:"rain",  ftype:"bandpass", freq:1450, q:0.65 },
      { key:"brown", kind:"brown", ftype:"lowpass",  freq:420,  q:0.5  },
      { key:"cafe",  kind:"rain",  ftype:"bandpass", freq:520,  q:1.35 },
      { key:"fire",  kind:"fire",  ftype:"lowpass",  freq:1200, q:0.6  },
      { key:"ocean", kind:"ocean", ftype:"lowpass",  freq:620,  q:0.5  },
      { key:"wind",  kind:"wind",  ftype:"bandpass", freq:380,  q:1.1  },
      { key:"vinyl", kind:"vinyl", ftype:"highpass", freq:900,  q:0.7  }
    ];

    specs.forEach((sp) => {
      const l = LAYERS.find((x) => x.key === sp.key);
      const src = mkNoise(sp.kind);
      const flt = ctx.createBiquadFilter();
      flt.type = sp.ftype; flt.frequency.value = sp.freq; flt.Q.value = sp.q;
      const g = ctx.createGain();
      g.gain.value = ((layerVals[sp.key] || 0) / 100) * l.scale;
      src.connect(flt); flt.connect(g); g.connect(ctx.destination);
      src.start(0);
      outGains[sp.key] = g;
    });

    // Layer 8: Calm Warm Maqam Pad (D3 + A3 + Eb4 gentle sine/triangle drone, low-passed at 680Hz)
    const padG = ctx.createGain();
    const padL = LAYERS.find((x) => x.key === "pad");
    padG.gain.value = ((layerVals.pad || 0) / 100) * padL.scale;
    const padFlt = ctx.createBiquadFilter();
    padFlt.type = "lowpass"; padFlt.frequency.value = 680;
    [146.83, 220.0, 293.66].forEach((hz, idx) => {
      const osc = ctx.createOscillator();
      osc.type = idx === 1 ? "triangle" : "sine";
      osc.frequency.value = hz;
      const og = ctx.createGain();
      og.gain.value = idx === 0 ? 0.45 : 0.25;
      osc.connect(og); og.connect(padFlt);
      osc.start(0);
    });
    padFlt.connect(padG); padG.connect(ctx.destination);
    outGains.pad = padG;
    return outGains;
  }

  function ensureLiveAudio(){
    if(!actx){
      const AC = window.AudioContext || window.webkitAudioContext;
      actx = new AC();
      liveGains = buildGraph(actx, 8, state);
    }
    if(actx.state === "suspended") actx.resume();
    isPlaying = true;
    $("btnPlayToggle").textContent = "❚❚";
    $("masterState").textContent = "● Playing Live Mix";
  }

  function pauseLiveAudio(){
    if(actx && actx.state === "running") actx.suspend();
    isPlaying = false;
    $("btnPlayToggle").textContent = "▶";
    $("masterState").textContent = "Paused · Click ▶ to resume";
  }

  function applyStateToUI(){
    LAYERS.forEach((l) => {
      const v = state[l.key] || 0;
      const rng = $("rng_" + l.key);
      const val = $("val_" + l.key);
      const tile = $("tile_" + l.key);
      if(rng) rng.value = v;
      if(val) val.textContent = v + "%";
      if(tile) tile.classList.toggle("on", v > 0);
      if(liveGains[l.key] && actx){
        liveGains[l.key].gain.setTargetAtTime((v / 100) * l.scale, actx.currentTime, 0.06);
      }
    });
  }

  // Render 8 Mixer Tiles
  const grid = $("mixerGrid");
  LAYERS.forEach((l) => {
    const div = document.createElement("div");
    div.id = "tile_" + l.key;
    div.className = "tile" + (l.warm ? " warm" : "") + (state[l.key] > 0 ? " on" : "");
    div.innerHTML = '<div class="tile-top"><span>' + l.name + '</span><span class="val" id="val_' + l.key + '">' + state[l.key] + '%</span></div>' +
      '<div class="tile-sub">' + l.sub + '</div>' +
      '<input type="range" id="rng_' + l.key + '" min="0" max="100" value="' + state[l.key] + '"/>';
    div.querySelector("input").addEventListener("input", (e) => {
      state[l.key] = Number(e.target.value);
      if(state[l.key] > 0 && !isPlaying) ensureLiveAudio();
      applyStateToUI();
    });
    grid.appendChild(div);
  });

  $("btnPlayToggle").addEventListener("click", () => {
    if(isPlaying) pauseLiveAudio(); else ensureLiveAudio();
  });

  // Preset buttons
  document.querySelectorAll("#presetBar .pill").forEach((b) => {
    b.addEventListener("click", () => {
      const p = PRESETS[b.dataset.preset]; if(!p) return;
      document.querySelectorAll("#presetBar .pill").forEach((x) => x.classList.toggle("active", x === b));
      $("mixName").value = p.name;
      Object.assign(state, p.vals);
      applyStateToUI();
      if(b.dataset.preset !== "clear") ensureLiveAudio();
    });
  });

  // TRUE ZERO-SEAM STEREO .WAV EXPORT (cos^2 + sin^2 = 1 Overlap-Add Crossfade!)
  function encodeWav16(channels, sr){
    const numCh = channels.length, len = channels[0].length;
    const buf = new ArrayBuffer(44 + len * numCh * 2);
    const v = new DataView(buf);
    const ws = (off, s) => { for(let i=0;i<s.length;i++) v.setUint8(off+i, s.charCodeAt(i)); };
    ws(0,"RIFF"); v.setUint32(4, 36 + len * numCh * 2, true); ws(8,"WAVE");
    ws(12,"fmt "); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, numCh, true);
    v.setUint32(24, sr, true); v.setUint32(28, sr * numCh * 2, true); v.setUint16(32, numCh * 2, true); v.setUint16(34, 16, true);
    ws(36,"data"); v.setUint32(40, len * numCh * 2, true);
    let off = 44;
    for(let i = 0; i < len; i++){
      for(let c = 0; c < numCh; c++){
        const s = Math.max(-1, Math.min(1, channels[c][i]));
        v.setInt16(off, s < 0 ? s * 0x8000 : s * 0x7FFF, true);
        off += 2;
      }
    }
    return new Blob([buf], { type: "audio/wav" });
  }

  $("btnExportWav").addEventListener("click", async () => {
    const activeSum = LAYERS.reduce((acc, l) => acc + (state[l.key] || 0), 0);
    if(activeSum === 0){ toast("Turn up at least 1 ambient layer first!"); return; }
    const btn = $("btnExportWav");
    btn.disabled = true; btn.textContent = "Rendering Zero-Seam .WAV...";
    try {
      const dur = Number($("exportDur").value) || 30;
      const fadeSec = 4;
      const sr = 44100;
      const totalSec = dur + fadeSec;
      const offCtx = new OfflineAudioContext(2, sr * totalSec, sr);
      buildGraph(offCtx, totalSec, state);
      const rendered = await offCtx.startRendering();
      const outLen = sr * dur;
      const fadeLen = sr * fadeSec;
      const outCh = [new Float32Array(outLen), new Float32Array(outLen)];
      let peak = 0.001;
      for(let c = 0; c < 2; c++){
        const src = rendered.getChannelData(c);
        const dst = outCh[c];
        for(let i = 0; i < outLen; i++){
          if(i < fadeLen){
            // Equal-Power Cosine Overlap-Add: sin^2 + cos^2 = 1 -> ZERO volume dip, ZERO click!
            const t = (i / fadeLen) * (Math.PI * 0.5);
            dst[i] = src[i] * Math.sin(t) + src[outLen + i] * Math.cos(t);
          } else {
            dst[i] = src[i];
          }
          const a = Math.abs(dst[i]); if(a > peak) peak = a;
        }
      }
      // Gentle neuro-safe loudness ceiling (-3 dBFS peak)
      const norm = Math.min(1.0, 0.70 / peak);
      for(let c = 0; c < 2; c++){ for(let i = 0; i < outLen; i++) outCh[c][i] *= norm; }
      const blob = encodeWav16(outCh, sr);
      const slug = ($("mixName").value.trim() || "maqam-ambient").toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = slug + "-" + dur + "s-seamless.wav";
      a.click();
      toast("✓ Exported Zero-Seam " + dur + "s .WAV! Drop it into ZenPulse\\\\audio_cache");
    } catch (e) {
      toast("Export error: " + e.message);
    } finally {
      btn.disabled = false; btn.textContent = "↓ Export Seamless .WAV";
    }
  });

  // Publish Ambient Recipe to Cloudflare D1 /api/market/items!
  $("btnPublishMix").addEventListener("click", async () => {
    const title = $("mixName").value.trim();
    const activeLayers = LAYERS.filter((l) => (state[l.key] || 0) > 0).map((l) => l.name + " " + state[l.key] + "%");
    if(title.length < 3){ toast("Enter a mix name (3+ chars)"); return; }
    if(!activeLayers.length){ toast("Turn up at least 1 layer before publishing"); return; }
    const btn = $("btnPublishMix");
    btn.disabled = true; btn.textContent = "Publishing...";
    try {
      const r = await fetch("/api/market/items", {
        method:"POST", headers:{"Content-Type":"application/json"},
        body:JSON.stringify({
          kind:"recipe", intent:"focus", title, creator:"Community",
          url:"recipe://" + encodeURIComponent(JSON.stringify(state)),
          description:activeLayers.slice(0, 4).join(" · ")
        })
      });
      const res = await r.json();
      if(!r.ok){ toast(res.error || "Publish failed"); return; }
      toast("★ Published '" + title + "' to /market!");
      await loadItems();
    } finally {
      btn.disabled = false; btn.textContent = "★ Publish to /market";
    }
  });

  function renderList(){
    const box = $("marketList");
    const filtered = items.filter((it) => {
      if(activeKind === "theme") return it.kind === "theme";
      if(activeKind === "recipe") return it.source === "recipe" || it.kind === "recipe";
      return it.source !== "spotify" && it.source !== "anghami";
    });
    $("itemCount").textContent = filtered.length + " curated";
    if(!filtered.length){ box.innerHTML = '<div style="color:var(--mut);font-size:12.5px">No items yet — publish your mix on the left!</div>'; return; }
    box.innerHTML = "";
    filtered.forEach((it) => {
      const avg = it.rating_count > 0 ? (it.rating_sum / it.rating_count).toFixed(1) : "5.0";
      const isRecipe = it.source === "recipe" || String(it.url || "").startsWith("recipe://");
      const div = document.createElement("div");
      div.className = "m-item";
      div.innerHTML = '<div class="m-head"><span class="m-title">' + esc(it.title) + '</span><span style="font-size:11px;color:#E2B887;font-weight:700">★ ' + avg + '</span></div>' +
        '<div class="m-meta">' + esc(it.creator_handle) + ' · ' + esc(it.description) + (it.is_founding ? ' · <span style="color:#5EEAD4">Founding</span>' : '') + '</div>' +
        '<div class="m-foot"><button class="btn-teal btn-act" style="padding:6px 11px;font-size:11.5px">' + (isRecipe ? "▶ Load Mix" : (it.kind === "theme" ? "Theme Preset" : "↗ Open")) + '</button>' +
        '<div class="stars">' + [1,2,3,4,5].map((n) => '<button class="star' + (n <= Math.round(Number(avg)) ? ' on' : '') + '" data-star="' + n + '">★</button>').join("") + '</div></div>';
      div.querySelector(".btn-act").addEventListener("click", () => {
        if(isRecipe){
          try {
            const parsed = JSON.parse(decodeURIComponent(it.url.replace("recipe://", "")));
            Object.assign(state, parsed);
            $("mixName").value = it.title;
            applyStateToUI();
            ensureLiveAudio();
            toast("Loaded '" + it.title + "' into Studio!");
          } catch { toast("Could not parse recipe"); }
        } else if(it.kind === "theme"){
          toast("Open Themes tab inside your Desktop Widget to apply " + it.title);
        } else if(it.url && it.url.startsWith("http")){
          window.open(it.url, "_blank", "noopener");
        }
      });
      div.querySelectorAll(".star").forEach((sb) => {
        sb.addEventListener("click", async () => {
          const stars = Number(sb.dataset.star);
          const r = await fetch("/api/market/rate", {method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify({id:it.id,stars})});
          if(r.ok){ toast("Rated " + stars + "★!"); await loadItems(); }
        });
      });
      box.appendChild(div);
    });
  }

  async function loadItems(){
    try {
      const r = await fetch("/api/market/items"); const data = await r.json(); items = data.items || [];
      renderList();
    } catch { $("marketList").innerHTML = '<div style="color:var(--mut)">Failed to load D1 items.</div>'; }
  }

  document.querySelectorAll(".card .presets .pill[data-kind]").forEach((b) => {
    b.addEventListener("click", () => {
      activeKind = b.dataset.kind;
      document.querySelectorAll(".card .presets .pill[data-kind]").forEach((x) => x.classList.toggle("active", x === b));
      renderList();
    });
  });

  loadItems();
})();
</script>
</body>
</html>`;

export async function handleMarketRoute(request, env, url) {
  const path = url.pathname;
  const cors = { "Access-Control-Allow-Origin": "*", "Access-Control-Allow-Methods": "GET,POST,OPTIONS", "Access-Control-Allow-Headers": "Content-Type" };
  if (request.method === "OPTIONS" && path.startsWith("/api/market/")) return new Response(null, { status: 204, headers: cors });
  if (path === "/market" && request.method === "GET") return new Response(MARKET_HTML, { status: 200, headers: { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "public, max-age=30" } });
  if (path === "/api/market/items" && request.method === "GET") {
    const res = await env.RELAY_DB.prepare("SELECT id,kind,intent,source,title,creator,creator_handle,is_founding,url,description,theme_json,rating_sum,rating_count,plays FROM market_items ORDER BY is_founding DESC, plays DESC LIMIT 60").all();
    return new Response(JSON.stringify({ ok: true, items: res.results || [] }), { headers: { ...cors, "Content-Type": "application/json", "Cache-Control": "public, max-age=15" } });
  }
  if (path === "/api/market/items" && request.method === "POST") {
    let body; try { body = await request.json(); } catch { return new Response(JSON.stringify({ error: "Invalid JSON" }), { status: 400, headers: cors }); }
    const kind = body.kind === "theme" ? "theme" : (body.kind === "recipe" ? "recipe" : "soundscape");
    const intent = ["focus", "flow", "calm", "night"].includes(body.intent) ? body.intent : "focus";
    const title = String(body.title || "").trim().slice(0, 80);
    const creator = String(body.creator || "Community").trim().slice(0, 40);
    const handle = creator.startsWith("@") ? creator : "@" + creator.toLowerCase().replace(/[^a-z0-9_]/g, "").slice(0, 24);
    const desc = String(body.description || "Custom Zen Ambient Mix.").trim().slice(0, 180);
    if (title.length < 3) return new Response(JSON.stringify({ error: "Title must be at least 3 characters." }), { status: 400, headers: cors });
    let normSource = "theme", normUrl = "theme://custom_" + Date.now();
    if (kind === "recipe") {
      const checked = sanitizeMarketUrl(body.url, "recipe");
      if (!checked) return new Response(JSON.stringify({ error: "Invalid ambient recipe payload." }), { status: 400, headers: cors });
      normSource = "recipe"; normUrl = checked.url;
    } else if (kind === "soundscape") {
      const checked = sanitizeMarketUrl(body.url, "soundscape");
      if (!checked) return new Response(JSON.stringify({ error: "Only official YouTube URLs or Ambient Recipes are allowed." }), { status: 400, headers: cors });
      normSource = checked.source; normUrl = checked.url;
    }
    const id = "mix-" + Date.now().toString(36) + "-" + Math.random().toString(36).slice(2, 6);
    const now = Math.floor(Date.now() / 1000);
    await env.RELAY_DB.prepare("INSERT INTO market_items (id,kind,intent,source,title,creator,creator_handle,is_founding,url,description,theme_json,rating_sum,rating_count,plays,created_at) VALUES (?,?,?,?,?,?,?,0,?,?,NULL,5,1,1,?)").bind(id, kind, intent, normSource, title, creator, handle, normUrl, desc, now).run();
    return new Response(JSON.stringify({ ok: true, id }), { status: 201, headers: { ...cors, "Content-Type": "application/json" } });
  }
  if (path === "/api/market/rate" && request.method === "POST") {
    let body; try { body = await request.json(); } catch { return new Response(JSON.stringify({ error: "Invalid JSON" }), { status: 400, headers: cors }); }
    const id = String(body.id || "").trim();
    const stars = Math.max(1, Math.min(5, Math.round(Number(body.stars) || 0)));
    if (!id || stars < 1 || stars > 5) return new Response(JSON.stringify({ error: "Invalid rating" }), { status: 400, headers: cors });
    const ip = request.headers.get("CF-Connecting-IP") || "anon";
    const dig = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(ip + ":" + id));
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
    let body; try { body = await request.json(); } catch { return new Response(JSON.stringify({ error: "Invalid JSON" }), { status: 400, headers: cors }); }
    const id = String(body.id || "").trim();
    if (!id) return new Response(JSON.stringify({ error: "Missing id" }), { status: 400, headers: cors });
    await env.RELAY_DB.prepare("UPDATE market_items SET plays = plays + 1 WHERE id=?").bind(id).run();
    return new Response(JSON.stringify({ ok: true }), { headers: { ...cors, "Content-Type": "application/json" } });
  }
  return null;
}
