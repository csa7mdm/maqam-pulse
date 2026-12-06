<div align="center" dir="rtl">
  <img src="assets/zen-pulse-icon.svg" width="76" height="76" alt="شعار مقام بلس" />
  <h1>مقام بلس <small>(Maqam Pulse · ونيس)</small></h1>
  <p><strong>أداة سطح مكتب فائقة الخفة بحجم 548 كيلوبايت بلغة Rust النقية — صحة الجهاز بهدوء، تشخيص ذكي عبر MCP 2.0 في 58 مللي ثانية، ووضع «ونيس» الأليف لكل شخص بدون أي مصطلحات معقدة.</strong></p>

  <p>
    <a href="README.md">🇬🇧 English</a> · <strong>🇪🇬 العربية</strong>
  </p>

  <p>
    <a href="https://github.com/csa7mdm/maqam-pulse/releases/latest"><img src="https://img.shields.io/github/v/release/csa7mdm/maqam-pulse?style=flat-square&color=0ea5e9" alt="آخر إصدار" /></a>
    <a href="https://github.com/csa7mdm/maqam-pulse/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/csa7mdm/maqam-pulse/ci.yml?style=flat-square" alt="حالة الاختبارات" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-AGPL--3.0%20%2B%20Commercial-E5C07B?style=flat-square" alt="الرخصة" /></a>
    <img src="https://img.shields.io/badge/Dependencies-0%20External%20Crates-2DD4BF?style=flat-square" alt="صفر مكتبات خارجية" />
    <img src="https://img.shields.io/badge/Idle%20CPU-0.00%25-22C55E?style=flat-square" alt="استهلاك معالج 0%" />
  </p>

  <br />
  <img src="assets/maqam-pulse-hero.svg" alt="مقام بلس — وضع المطورين والذكاء الاصطناعي بجانب وضع ونيس الأليف" width="100%" />
</div>

---

<div dir="rtl">

## 🎬 عرض حي على سطح المكتب (Live Desktop Capture)

لقطة حقيقية من `zen-pulse.exe` وهو شغال على Windows 11 بخلفية DWM Acrylic الأصلية (ثيمات `Nile Dusk` و `Siwa Linen` و `Cairo Sand` بالعربي المصري + مؤقت Pomodoro):

<p align="center">
  <img src="assets/maqam-pulse-demo.gif" alt="عرض حي لبرنامج مقام بلس على سطح مكتب ويندوز" width="460" />
</p>

---

## ⚡ ابدأ في 30 ثانية (Windows x64)

**الطريقة الأولى — التثبيت بضغطة واحدة (موصى بها · بدون صلاحيات Admin):**
1. نزّل [`zen-pulse-v1.0.0-windows-x64-installer.zip`](https://github.com/csa7mdm/maqam-pulse/releases/latest).
2. فك الضغط واضغط مرتين على **`INSTALL.cmd`** ← هيتسطب فورًا، يضيف اختصار لقائمة Start وسطح المكتب، ويفتح البرنامج واستوديو الثيمات.

**الطريقة الثانية — إضافة Claude Desktop بضغطة واحدة (`.mcpb` · 209 KB بدون JSON):**
نزّل [`maqam-pulse-v1.0.0.mcpb`](https://github.com/csa7mdm/maqam-pulse/releases/latest) واسحبه داخل **Claude Desktop ← Settings ← Extensions**.

**الطريقة الثالثة — النسخة المحمولة (Portable بدون تثبيت):**
نزّل [`zen-pulse-v1.0.0-windows-x64-portable.zip`](https://github.com/csa7mdm/maqam-pulse/releases/latest)، فك الضغط في أي مكان، وشغّل **`zen-pulse.exe`**.

**الطريقة الثالثة — الفحص الفوري وربط الذكاء الاصطناعي (MCP 2.0):**

</div>

```powershell
# فحص شامل للجهاز في ~58 مللي ثانية بلغة Rust
zen-pulse-mcp --diagnose

# استخراج كارت «ونيس» الجاهز للواتساب بدون أي مصطلحات تقنية
zen-pulse-mcp --wanis

# ربط تلقائي وآمن مع Claude Desktop و Cursor و Antigravity
pwsh -File scripts\connect-mcp.ps1          # معاينة آمنة بدون تعديل
pwsh -File scripts\connect-mcp.ps1 -Apply   # دمج آمن مع نسخة احتياطية .bak
```

---

<div dir="rtl">

## 📊 ليه مقام بلس؟ (مقارنة حقيقية بالأرقام)

أغلب برامج مراقبة الجهاز بتشغّل متصفح كامل (Electron) وتاكل **150 إلى 400 ميجابايت RAM** بس عشان تقولك إن الرام مليانة!

| المعيار | برامج Electron | مدير مهام ويندوز | أدوات الطرفية (`btop`/`bottom`) | **مقام بلس (`v0.7.0`)** |
|---|---:|---:|---:|---:|
| **حجم الملف** | 120–180 MB | مدمج | 3–8 MB | **`548 KB` للواجهة / `395 KB` للـ MCP** |
| **استهلاك الرام (قياس حي)** | 150–400 MB | 35–80 MB | 10–25 MB | **`5.84 MB`** |
| **المعالج وقت السكون (30 ثانية)** | 1.5–4.0% | 1.0–3.0% | 0.5–1.5% | **`0.0000%`** |
| **المكتبات الخارجية** | 800+ حزمة | مغلق المصدر | 30–90 مكتبة | **`0` مكتبة خارجية** (`std` + OS FFI فقط) |
| **سيرفر MCP 2.0 للذكاء الاصطناعي** | لا | لا | لا | **نعم (`full_diagnostic` في `<60ms`)** |
| **وضع أليف لغير التقنيين** | لا | لا | لا | **نعم (`ونيس / Wanis` + كارت واتساب بضغطة)** |
| **الخصوصية الافتراضية** | تتبع | تتبع | محلي | **`0` اتصال خارجي (معاينة Glass-Box قبل أي مشاركة)** |

---

## 🌍 منتج واحد.. لعالمين مختلفين

### 1. للمطورين ووكلاء الذكاء الاصطناعي
- **تشخيص فوري في نداء واحد (`full_diagnostic`):** يرجّع تقييم صحة الجهاز (`0–100`)، أعلى البرامج استهلاكًا للرام، البورتات المفتوحة، سرعة الإنترنت، ومساحة `%TEMP%` القابلة للتنظيف، مع خطة إصلاح آمنة على مرحلتين (`dry_run: true` افتراضيًا).
- **أمان محلي بمستوى عالٍ (`--http`):** ربط محلي فقط (`127.0.0.1`)، مقارنة توكن ثابتة الزمن (`const_time_eq`)، حماية ضد DNS Rebinding و CSRF، وسجل تدقيق محلي لا يُحذف (`mcp-audit.jsonl`).
- **هدوء وتركيز (Pomodoro + DSP):** مؤقت بومودورو مدمج (`Ctrl+Alt+P`) مع أصوات تركيز مولّدة رياضيًا بـ Rust (ضوضاء بنية ووردية وموجات Binaural بدون ملفات MP3).
- **استوديو الثيمات والتمائم المدمج:** كليك يمين ← *Open Theme & Charm Studio* لتصميم وتصدير ثيماتك الخاصة في ملف `.toml` من 15 سطرًا فقط.

### 2. لكل الناس (بدون أي خبرة تقنية) — وضع «ونيس» (`Wanis Companion`)
مستوحى من فكرة الرفيق الرقمي الأليف (زي **Tamagotchi** و **Finch**) عشان جدتك وبابا وماما وجارك وصاحبك ماحدش يخاف من شاشات الخطأ تاني:
- **لغة دافئة وبسيطة 100%:** بدل الأرقام المرعبة يقولك *"ونيسك رايق ومبسوط — الجهاز هادي وشغال زي الفل"* أو *"ونيسك حاسس بشوية زحمة ومحتاج ياخد نفس"*.
- **كارت الواتساب بضغطة واحدة:** كليك يمين ← **`Wanis Companion: Copy Care Card for WhatsApp (ونيس)`** ينسخ ملخصًا لطيفًا بالعربي + سطر تقني مختصر في آخره عشان تبعته لأي حد بيفهم في الكمبيوتر بدون صور شاشة مهزوزة!

---

## 🔍 عهد الخصوصية الشفافة (Glass-Box Privacy)

**مقام بلس لا يرسل أي بيانات للإنترنت افتراضيًا (`0` باكت).** كل عدّادات الاستخدام تبقى على جهازك فقط في `%LOCALAPPDATA%\zen-pulse\interactions.jsonl` بدون أي IP أو اسم جهاز أو أسماء ملفات أو أسماء برامج. وتقدر تراجع الـ JSON بالبايت في أي وقت بالأمر:

</div>

```powershell
zen-pulse-mcp --preview-trends
```

---

<div dir="rtl">

## 🤝 ساهم معنا في إثراء المجتمع العربي مفتوح المصدر!

المشروع يبني من المصدر في **3 ثواني بدون إنترنت** لأنه لا يعتمد على أي مكتبات خارجية:

</div>

```powershell
git clone https://github.com/csa7mdm/maqam-pulse.git
cd maqam-pulse
cargo test --workspace
cargo build --release
```

<div dir="rtl">

تحب تضيف **ثيم عربي/مصري جديد** أو **شخصية (Persona)** أو **صوت تركيز**؟ أضف ملف `.toml` من 15 سطرًا داخل مجلد [`packs/`](packs/) وافتح Pull Request — اسمك وحسابك هيتوثقوا بشكل دائم في المستودع ومعرض الاستوديو! راجع [CONTRIBUTING.md](CONTRIBUTING.md) و [ARCHITECTURE.md](ARCHITECTURE.md) و [SECURITY.md](SECURITY.md).

---

## 📄 الرخصة
مرخص برخصة مزدوجة **AGPL-3.0** (مجاني تمامًا للاستخدام الشخصي ومفتوح المصدر) + رخصة تجارية ([COMMERCIAL.md](COMMERCIAL.md)). صُنع بحب وإتقان في **مقام (Maqam)**.

</div>
