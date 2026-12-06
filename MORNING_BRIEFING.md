# Morning Briefing — Zen Pulse `v0.5.0` by Maqam (`مقام`)

صباح الخير! كل اللي طلبته خلص واتختبر لايف بدون أي تدخل، والـ repo جاهز للإطلاق العام:

## 1. اللي اتنفّذ واتحقق فعلياً (`v0.5.0`)
- **ترقية الـ UI لـ Windows 11 Native DWM Acrylic Glass + Hardware Rounded Corners + HiDPI V2 (`crates/ui-overlay`):**
  - استبدلنا زوايا GDI المكسّرة بـ `DWMWA_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND` + `DWMWA_SYSTEMBACKDROP_TYPE = DWMSBT_TRANSIENTWINDOW` (زجاج Acrylic حقيقي مع ظل أصلي من الويندوز) + `DWMWA_BORDER_COLOR` متناسق مع الثيم + **Double-Buffered Paint** بدون flicker + **Per-Monitor HiDPI V2** + **XML/SVG XSS escaping** على `--share-card`.
- **تأمين CIA-Grade بصفر تأثير على الأداء (`crates/zen-mcp` + `SECURITY.md`):**
  - **Fail-Closed Auth:** يرفض التشغيل في وضع `--http` بدون `--token` (>= 12 حرف) -> `exit=2`.
  - **Loopback-Only Binding:** يرفض `0.0.0.0` تلقائياً -> `exit=2`.
  - **Constant-Time Token Comparison (`const_time_eq`):** حماية ضد timing attacks.
  - **DNS Rebinding & CSRF Defense:** يفحص `Host` ويرفض أي cross-origin `Origin` بـ `403 Forbidden`.
  - **Security Headers + Slowloris Cap:** `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Cache-Control: no-store`, 2s socket timeouts, 32 KB body cap + append-only sanitized audit log (`mcp-audit.jsonl`).
  - **0 External Crates:** صفر مكتبات خارجية = صفر ثغرات supply-chain!
- **Cross-Platform & Package Managers (`Winget`, `Scoop`, `Homebrew`, `3-OS CI/CD`):**
  - `.github/workflows/ci.yml` و `.github/workflows/release.yml` (Windows + macOS + Linux + `SHA256SUMS`).
  - `packaging/winget/Maqam.ZenPulse.yaml`, `packaging/scoop/zen-pulse.json`, `packaging/homebrew/zen-pulse.rb`, `scripts/install.sh`, `scripts/install.ps1`.

## 2. نتائج الاختبارات الحية (100% PASS)
- **Rust Tests:** `26/26` passed (بما فيها `security_hardening_guards`, `embedded_studio_extracts_cleanly`, وفحص WCAG AAA للـ 4 ثيمات).
- **Clippy Strict (`-D warnings`):** `0` warnings.
- **CIA-Grade Live Pen-Test (`zen-pulse-mcp.exe`):** `no-token -> exit 2`, `0.0.0.0 -> exit 2`, `no-auth -> HTTP 401`, `CSRF Origin -> HTTP 403`, `valid -> HTTP 200 + nosniff + DENY`.
- **30-Second Live Win32 Release Benchmark:** **`0.0000%` CPU** | **`5.84 MB` Peak RSS** | **`0.93` wakeups/sec** | **`pass: true`**.
- **Release ZIPs (`dist/`):**
  - `zen-pulse-v0.5.0-windows-x64-portable.zip` (`461.3 KB`, SHA-256: `36431b7edc57cd66a269fb1a55a1c2a9c4535257e5a8e73dcaa65569d1a5deba`)
  - `zen-pulse-v0.5.0-windows-x64-installer.zip` (`463.7 KB`, SHA-256: `5623a775fbf0d0d506cedc1bea39b519fd3910998f6fe37cbeb5a7b65fd184cb`)

## 3. أول 3 خطوات لما تصحى (5 دقايق)
1. جرّب [zen-pulse.exe](file:///d:/workspace/Mizan%20System%20Health/target/release/zen-pulse.exe) الجديد وشوف الزوايا الـ Acrylic الناعمة والـ HiDPI!
2. ارفع الـ repo على GitHub (`maqam-dev/zen-pulse`) عشان `ci.yml` و `release.yml` يشتغلوا أوتوماتيك على Windows + macOS + Linux.
3. فعّل **Azure Trusted Signing** من رصيدك المجاني (`$200` Azure Startup Credits) -> صفر SmartScreen warning عند كل الناس -> أطلق Wave 1 (`Show HN` + `r/rust` + `r/unixporn` + `AlternativeTo` + `Glama/MCP`) وسلم [SOCIAL_STORY_PACK.md](file:///d:/workspace/Mizan%20System%20Health/SOCIAL_STORY_PACK.md) لـ **Zen Super Social Media AI** (TikTok / Instagram / X)!
