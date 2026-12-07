# Maqam Pulse (`مقام بلس · ونيس`) — Living Companion Design Guidelines & Implementation Roadmap

> **Grounded In:**
> - **Mizan Demo Super-Research (`211` sourced companies, `5,000`-run Monte Carlo):** `P4` Workspace Habitability (`4.72×` failure skew), `P5` On-Platform Gravity / Anti-Leakage (`3.78×` failure skew), `P1` Spatial Orientation (`41.2%` of cases), and `13.41×` compounding lift from Clinical → Habitable Warm Zen.
> - **Maqam Pulse Forensic Audit (`100` historical competitors, `1984–2026`):** `0/100` combine Mobile + AI/MCP + Zero-Bloat + Human Companion UX; `Hybrid Google Sign-In + 4-Digit Action PIN` wins TOPSIS (`0.9792`).
> - **Founder Philosophy:** Not a "toothbrush" utility you glance at twice a day — a **Living Extension of You ("إيدك ورجلك")** that reacts to your rhythm, grows and evolves with you over months, delegates chores safely, and stays effortlessly dignified for Egyptian older adults (40+ / 60+) with **zero cringe**.

---

## Part 1 — The 6 Non-Negotiable Guidelines (Interactive + Creative + Dignified for Older Adults)

| # | Guideline | Research Evidence | How It Looks in Maqam Pulse (Zero Cringe) |
| :-: | --- | --- | --- |
| **1** | **Living Rhythm, Not Cartoon Mascot** | `P4` Habitability (`4.72×`) + `13.41×` Warm Zen lift | No bouncy Clippy or childish eyes. Instead, the **breathing pulse aura & subtle waveform** changes organically with *your* state: calm breathing teal in flow, warm amber hug when RAM/tabs pile up, deep indigo night-mode hush after 11 PM, gentle dawn greeting in the morning. |
| **2** | **Co-Evolution ("بيكبروا ويتغيروا مع بعض")** | Psychometric Hexad (`Achiever + Philanthropist + Socialiser`) | **Silent Earned Craftsmanship (Patina):** As you spend weeks/months together (focus sessions, crises rescued, family devices cared for), your widget subtly matures — unlocking refined **Egyptian/Kyoto Craft Themes** (e.g., *Nile Brass*, *Siwa Clay*, *Mashrabiya Gold*), smarter baseline memory ("أنا عارف إن Chrome بياخد عندك 2 GB الصبح عادي، مش هقلقك"), and personalized quiet hours. |
| **3** | **Anti-Leakage Delegation ("إيدك ورجلك")** | `P5` Workspace Gravity (`3.78×` failure skew) | Never tell a non-tech user *"Open Task Manager and kill PID 4120"*. Every diagnosis ends with a **1-Tap Safe Delegation** (Plain Arabic explanation of *exactly* what will happen + what stays protected) OR **Voice/Text Delegation** (*"رتّب الجهاز، اقفل التابات التقيلة، وسيب واتساب وزووم"*). |
| **4** | **40+ / 60+ Presbyopia & Egypt-First Ergonomics** | `P1` Spatial Orientation (`41.2%`) + TOPSIS Auth (`0.9792`) | **One primary focus card at a time (`≥36px` tap targets)**, `IBM Plex Sans Arabic` (`line-height: 1.75`, `0` letter-spacing), high-contrast Warm Stone / Nile Dusk palettes, **1-Tap Google Sign-In** (zero unrecoverable handle), and **InstaPay-style 4-digit PIN** only for sensitive actions (Revoke / Clean). |
| **5** | **100ms Warmth-First Micro-Interactions** | Egyptian trust-first psychology | Every interaction gives immediate calm tactile feedback: smooth height morphing (no jarring browser popups), Win11 Native Dark Rounded Menu (6 clean items, never 17 flat rows), and Warm Empty States ("جهازك رايق ومفيش أي قلق دلوقتي"). |
| **6** | **Glass-Box Trust & Sovereign Control** | `Security/Privacy` (`2.76×`) + `Bloat/Adware` (`4.11×`) | Default **Read-Only**, `0` ads/upsells, `<1 MB` pure Rust (`0` crates), and **Instant PIN-Protected Revoke** (kill any linked device or AI session in 1 second). |

---

## Part 2 — Phased Implementation Roadmap (`v1.3` → `v3.0`)

```mermaid
flowchart LR
  V13["v1.3.0 (Now)<br/>Trust, Dark Menu & Revoke"] --> V14["v1.4.0 (Next)<br/>Hybrid Google Auth & Living Rhythm"]
  V14 --> V20["v2.0.0 (Growth)<br/>Co-Evolution & Voice Delegation"]
  V20 --> V30["v3.0.0 (Companion OS)<br/>Family Care Circle & Proactive Autopilot"]
```

### Phase A — `v1.3.0` (Immediate Execution — Ready Now)
- **Win11 Native Dark Rounded Context Menu:** `uxtheme` ordinal `135/136` + collapse 17 flat rows into **6 clean top-level items with submenus** (`Appearance ▸`, `Language ▸`, `Wanis & Cloud ▸`) + fix `&` escaping (`&&`) and BiDi parentheses.
- **PIN-Protected Revoke (`unlink-device` + `Revoke All AI Sessions`):** In-app Bottom Sheet PIN confirmation + `token_version++` instant revocation of all Claude/ChatGPT Mobile sessions.
- **Human-Readable `GET /mcp` Landing Page:** Opening `/mcp` in a browser renders a clean Arabic/English 3-step setup card with 1-tap copy (while AI clients still get pure JSON-RPC).
- **Google Sign-In UI Slot Ready in `/app`:** Clean "Continue with Google" primary CTA ready to activate the moment a GCP OAuth Client ID is bound.

### Phase B — `v1.4.0` (Hybrid Egypt-First Auth + Living Daily Rhythm + Bio-Performance Music Mode)
- **Live Google OAuth Sign-In (`Continue with Google`) + Local PC PIN Reset:** Full `0.9792` TOPSIS hybrid auth — 1-tap Google login for seniors, 4-digit Action PIN for Revoke/Actions, recoverable via Google OR physical PC widget.
- **Bio-Performance Music Mode ("نبض المقام" — Nervous-System Calming Performance-Synced Audio):**
  - User-controlled opt-in mode highlighted prominently in **Onboarding** and **Campaigns** (built on our zero-dependency `crates/focus-audio` engine + custom composed stems).
  - **Catchy & Nervous-System Calming Philosophy:** Never harsh alarms or chaotic noise — warm harmonic progressions whose **rhythm/BPM and timbre breathe smoothly with real-time PC load**:
    - *Calm Flow (CPU < 35%, RAM < 65%):* `68 BPM` warm ambient/Maqam harmonic groove for deep calm focus.
    - *Warming Up (65–85% load):* `84 BPM` gentle rhythmic pulse — you *hear* your PC getting busy without checking any numbers.
    - *Instant Sonic Relief:* Tap 1-Click Safe Clean → as RAM/CPU drops, the music smoothly resolves back into calm harmony in real time (signature viral campaign moment).
- **Circadian Living Aura & Adaptive Baseline:** Widget shifts warmth subtly by time-of-day (Morning / Focus / Dusk / Night Hush) and learns your PC's normal idle RAM/CPU over 7 days so it never cries wolf.
- **1-Click Pair & Account Link inside Desktop Widget:** Zero PowerShell scripts for non-tech users; right-click → *"ربط الموبايل بـ QR"* opens an in-app pairing card.

### Phase C — `v2.0.0` (Co-Evolution + Voice & Natural Delegation — "إيدك ورجلك")
- **Egyptian Arabic Voice Mode in `/app` & Widget:** Hold one big mic button and say *"ونيس، الجهاز تقيل، شوف فيه إيه واقفل اللي مش مهم وسيب الشغل"* → translates safely into guarded dry-run plan → 1-tap confirm.
- **Companion Memory & Craft Evolution (Patina):** Local-only JSON journal (`%LOCALAPPDATA%\ZenPulse\companion_memory.json`) tracks milestones (days together, rescues, focus hours, family helped) and organically evolves the widget's subtle craft theme & personal greeting tone — zero childish badges, pure warmth and maturity.
- **Delegation Playbooks (1-Tap Routines):** *"وضع اجتماع (اقفل التقيل واهدّي الإشعارات)"*, *"وضع نوم الجهاز"*, *"فحص سريع للنت قبل المكالمة"*, *"تجهيز اللابتوب للسفر"*.

### Phase D — `v3.0.0` (Family Care Circle & Proactive Autopilot)
- **Family Care Circle (Trusted Revocable Roles):** Let a son/daughter see *"كمبيوتر ماما محتاج تنظيف بسيط أو الراوتر فاصل"* with explicit **Read-Only vs Guarded-Fix** permissions, revocable anytime by PIN.
- **Proactive Micro-Delegation (Opt-In Autopilot):** Learns recurring friction (*"كل خميس المساحة بتقرب تتملي"*) and asks calmly: *"تحب أفضي الملفات المؤقتة تلقائياً كل جمعة الصبح؟"*
- **Cross-OS Native Companions:** Lightweight macOS Menu Bar + Linux Tray apps synced to the exact same `/app` & `/mcp` cloud hub.
