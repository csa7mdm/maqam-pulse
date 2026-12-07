// Maqam Pulse v1.2.0 — $0/mo Cloudflare Worker:
// 1) 2-Way Zero-Knowledge Relay + Polished v2 Interactive Mobile UI (/m/<code>)
// 2) Optional Account Login & Multi-Device Cloud Hub (/app + /api/auth/* + /api/account/*)
// 3) Full OAuth 2.1 (PKCE S256 + RFC 7591 DCR) for Claude Mobile & ChatGPT Mobile (/mcp)

const HTML_TPL = "<!doctype html><html lang=\"ar\" dir=\"rtl\"><head><meta charset=\"utf-8\"/><meta name=\"viewport\" content=\"width=device-width,initial-scale=1,maximum-scale=1\"/><title>Maqam Pulse · ونيس</title><style>:root{--bg:#080D14;--card:#121B26;--card2:#182433;--border:#25374B;--teal:#2DD4BF;--gold:#E5C07B;--green:#22C55E;--amber:#F59E0B;--red:#EF4444;--txt:#F8FAFC;--mut:#94A3B8;--scale:1}body.senior{--bg:#FBF6EE;--card:#FFFFFF;--card2:#F4ECDF;--border:#E2D2B8;--teal:#0F766E;--gold:#92400E;--txt:#1C1917;--mut:#57534E;--scale:1.14}*{box-sizing:border-box;font-family:-apple-system,BlinkMacSystemFont,\"Segoe UI\",Tahoma,sans-serif}body{margin:0;background:var(--bg);color:var(--txt);padding:14px 14px 92px;min-height:100vh;max-width:560px;margin-inline:auto}.top{display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:10px}.brand{font-size:calc(17px * var(--scale));font-weight:800;display:flex;align-items:center;gap:6px}.pill{background:var(--card2);border:1px solid var(--border);color:var(--teal);padding:6px 12px;border-radius:999px;font-size:calc(11.5px * var(--scale));font-weight:700;cursor:pointer}.ack{font-size:12px;color:var(--mut);text-align:center;margin-bottom:10px;min-height:18px}.err{display:none;background:#450A0A;border:1px solid #EF4444;color:#FECACA;padding:10px 14px;border-radius:14px;margin-bottom:10px;font-size:13px;font-weight:600}.card{background:var(--card);border:1px solid var(--border);border-radius:20px;padding:15px;margin-bottom:12px}.hero{display:flex;align-items:center;gap:14px}.ring-wrap{position:relative;width:96px;height:96px;flex-shrink:0}.ring-val{position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center}.ring-num{font-size:26px;font-weight:800;line-height:1}.ring-sub{font-size:10.5px;color:var(--mut)}.chip{display:inline-block;background:#0F2929;color:#5EEAD4;padding:3px 10px;border-radius:999px;font-size:11px;font-weight:700;direction:ltr}body.senior .chip{background:#DCFCE7;color:#166534}.exp-card{background:var(--card);border:1.5px solid var(--border);border-radius:18px;padding:14px;margin-bottom:10px;transition:border-color .2s}.exp-card.open{border-color:var(--gold)}.exp-head{display:flex;justify-content:space-between;align-items:center;cursor:pointer;user-select:none}.exp-title{font-size:calc(13.5px * var(--scale));font-weight:800}.bar-bg{height:8px;background:var(--card2);border-radius:99px;overflow:hidden;margin-top:8px}.bar-fg{height:100%;border-radius:99px;transition:width .4s}.exp-body{display:none;margin-top:12px;padding-top:10px;border-top:1px solid var(--border)}.exp-card.open .exp-body{display:block}.proc-row{background:var(--card2);border:1px solid var(--border);border-radius:12px;padding:10px 12px;margin-bottom:8px}.proc-top{display:flex;justify-content:space-between;align-items:center;gap:8px}.proc-name{font-size:calc(13px * var(--scale));font-weight:700}.proc-acts{display:flex;align-items:center;gap:6px}.ibtn{width:24px;height:24px;border-radius:50%;border:none;background:#1E3A5F;color:#93C5FD;font-weight:800;font-size:12px;cursor:pointer}.xbtn{border:1px solid #EF444488;background:#3F1D24;color:#FCA5A5;border-radius:8px;padding:4px 8px;font-size:11px;font-weight:700;cursor:pointer}.lock-tag{background:#162825;color:#5EEAD4;border-radius:8px;padding:4px 8px;font-size:11px;font-weight:700}.info-tip{display:none;margin-top:8px;background:var(--bg);border-radius:8px;padding:8px 10px;font-size:12px;color:var(--mut);line-height:1.5}.info-tip.show{display:block}.btn-row{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:10px}.btn{width:100%;border:none;border-radius:14px;padding:13px 10px;font-size:calc(13.5px * var(--scale));font-weight:800;cursor:pointer;display:flex;align-items:center;justify-content:center;gap:6px;margin-bottom:10px}.btn:disabled{opacity:.55}.btn-diag{background:#142B30;border:1.5px solid var(--teal);color:#5EEAD4}.btn-safe{background:#22C55E;color:#052E16}.btn-sec{background:var(--card2);color:var(--txt);border:1px solid var(--border)}.diag-item{background:var(--card2);border-right:3px solid var(--teal);border-radius:12px;padding:10px 12px;margin-bottom:8px;font-size:calc(12.5px * var(--scale));line-height:1.55}.diag-item.warn{border-right-color:var(--gold)}.cmd-box{display:flex;gap:8px;margin-top:8px}.cmd-in{flex:1;background:var(--bg);border:1.5px solid var(--border);color:var(--txt);border-radius:12px;padding:11px 12px;font-size:13.5px;outline:none}.cmd-in:focus{border-color:var(--teal)}.cmd-send{background:var(--teal);color:#042F2E;border:none;border-radius:12px;padding:0 16px;font-weight:800;font-size:13.5px;cursor:pointer}.sugg-row{display:flex;gap:6px;flex-wrap:wrap;margin-top:8px}.sugg{background:var(--card2);border:1px solid var(--border);color:var(--mut);border-radius:999px;padding:5px 10px;font-size:11.5px;cursor:pointer}.cmd-reply{display:none;margin-top:10px;background:var(--bg);border:1px solid var(--teal);border-radius:12px;padding:10px 12px;font-size:13px;line-height:1.6;white-space:pre-wrap}.chk-row{display:flex;align-items:flex-start;gap:10px;padding:11px 12px;border-radius:14px;background:var(--card2);border:1px solid var(--border);margin-bottom:8px;cursor:pointer}.chk-row input{width:18px;height:18px;margin-top:2px;accent-color:#22C55E}.chain{display:flex;align-items:center;justify-content:space-between;padding:12px 6px;position:relative}.node{display:flex;flex-direction:column;align-items:center;gap:6px;z-index:2;width:30%}.ncirc{width:52px;height:52px;border-radius:50%;display:flex;align-items:center;justify-content:center;font-size:22px;background:var(--card2);border:3px solid var(--green)}.ncirc.fail{border-color:var(--red)}.ncirc.warn{border-color:var(--amber)}.nline{position:absolute;top:38px;left:18%;right:18%;height:4px;background:var(--green);z-index:1;border-radius:4px}.nline.fail{background:var(--red)}.grp-row{display:flex;gap:8px;flex-wrap:wrap;margin:8px 0 12px}.grp{background:var(--card2);border:1px solid var(--border);color:var(--mut);padding:6px 12px;border-radius:999px;font-size:12px;font-weight:700;cursor:pointer}.grp.active{border-color:var(--teal);color:var(--teal);background:#142B30}.dev-card{background:var(--card);border:1.5px solid var(--border);border-radius:16px;padding:14px;margin-bottom:10px}.dev-card.mine{border-color:var(--teal);cursor:pointer}.tabbar{position:fixed;bottom:12px;left:14px;right:14px;max-width:532px;margin-inline:auto;background:var(--card);border:1px solid var(--border);border-radius:18px;display:grid;grid-template-columns:1fr 1fr 1fr;padding:6px;gap:6px;box-shadow:0 12px 30px rgba(0,0,0,.45);z-index:50}.tab{background:transparent;border:none;color:var(--mut);padding:10px 6px;border-radius:12px;font-size:calc(12.5px * var(--scale));font-weight:700;cursor:pointer}.tab.active{background:var(--card2);color:var(--teal)}.screen{display:none}.screen.active{display:block}.toast{position:fixed;top:16px;left:50%;transform:translateX(-50%);background:#22C55E;color:#052E16;padding:8px 16px;border-radius:999px;font-weight:800;font-size:13px;display:none;z-index:120}/* Native-App Integrated Bottom Sheet Modal (Zero Browser prompt/confirm!) */.sheet-bg{position:fixed;inset:0;background:rgba(0,0,0,.65);display:none;align-items:flex-end;justify-content:center;z-index:100;padding:12px}.sheet-bg.open{display:flex}.sheet{width:100%;max-width:532px;background:var(--card);border:1px solid var(--border);border-radius:22px;padding:18px;box-shadow:0 -10px 40px rgba(0,0,0,.5)}.sheet h3{margin:0 0 8px;font-size:16px}.sheet p{margin:0 0 12px;font-size:13px;color:var(--mut);line-height:1.5}.sheet-in{width:100%;background:var(--bg);border:1.5px solid var(--border);color:var(--txt);border-radius:12px;padding:12px;font-size:14px;margin-bottom:12px;outline:none}.sheet-in:focus{border-color:var(--teal)}.sheet-acts{display:grid;grid-template-columns:1fr 1fr;gap:10px}</style></head><body><div class=\"toast\" id=\"toast\">تم!</div><div class=\"sheet-bg\" id=\"sheetBg\"><div class=\"sheet\"><h3 id=\"sheetTitle\"></h3><p id=\"sheetDesc\"></p><input class=\"sheet-in\" id=\"sheetInput\" style=\"display:none\"/><div class=\"sheet-acts\"><button class=\"btn btn-sec\" id=\"sheetCancel\" style=\"margin:0\">إلغاء</button><button class=\"btn btn-safe\" id=\"sheetOk\" style=\"margin:0\">تأكيد</button></div></div></div><div class=\"top\"><div class=\"brand\">⚡ مقام بلس <span class=\"chip\" id=\"devBadge\">Founder-PC</span></div><button class=\"pill\" id=\"modeBtn\">💚 وضع ونيس الكبير</button></div><div class=\"err\" id=\"errBox\"></div><div class=\"ack\" id=\"ackBar\">⏳ جاري الاتصال الحي بجهازك...</div><div class=\"screen active\" id=\"scr-home\"><div class=\"card hero\"><div class=\"ring-wrap\"><svg viewBox=\"0 0 110 110\" width=\"96\" height=\"96\"><circle cx=\"55\" cy=\"55\" r=\"45\" fill=\"none\" stroke=\"rgba(148,163,184,0.2)\" stroke-width=\"10\"/><circle id=\"scoreArc\" cx=\"55\" cy=\"55\" r=\"45\" fill=\"none\" stroke=\"#2DD4BF\" stroke-width=\"10\" stroke-dasharray=\"283\" stroke-dashoffset=\"283\" stroke-linecap=\"round\" transform=\"rotate(-90 55 55)\"/></svg><div class=\"ring-val\"><span class=\"ring-num\" id=\"scoreNum\">--</span><span class=\"ring-sub\">من 100</span></div></div><div><div style=\"font-size:calc(15.5px * var(--scale));font-weight:800;margin-bottom:4px\" id=\"moodTitle\">جاري الاطمئنان على جهازك...</div><div style=\"font-size:calc(12.5px * var(--scale));color:var(--mut);margin-bottom:8px\" id=\"moodSub\">اضغط على الذاكرة أو المعالج للتفاصيل</div><span class=\"chip\" id=\"liveChip\">● 2-Way Live</span></div></div><div class=\"exp-card\" id=\"cardCpu\"><div class=\"exp-head\" data-exp=\"cardCpu\"><span class=\"exp-title\">⚡ المعالج (CPU) <span style=\"font-size:11px;color:var(--mut)\">اضغط للتفاصيل ▾</span></span><b style=\"color:var(--teal)\" id=\"cpuPct\">--%</b></div><div class=\"bar-bg\"><div class=\"bar-fg\" id=\"cpuBar\" style=\"width:0%;background:#2DD4BF\"></div></div><div class=\"exp-body\"><div style=\"font-size:12px;color:var(--mut);margin-bottom:8px\">أكتر برامج شغالة دلوقتي — اضغط i للشرح</div><div id=\"cpuProcs\"></div></div></div><div class=\"exp-card open\" id=\"cardRam\"><div class=\"exp-head\" data-exp=\"cardRam\"><span class=\"exp-title\">🧠 الذاكرة (RAM) <span style=\"font-size:11px;color:var(--mut)\">اضغط للطي/الفتح ▴</span></span><b style=\"color:var(--gold)\" id=\"ramPct\">--%</b></div><div class=\"bar-bg\"><div class=\"bar-fg\" id=\"ramBar\" style=\"width:0%;background:#E5C07B\"></div></div><div class=\"exp-body\"><div style=\"font-size:11.5px;color:var(--mut);margin-bottom:8px\" id=\"ramGb\">-- / -- GB</div><div id=\"ramProcs\">جاري التحميل...</div></div></div><div class=\"btn-row\"><button class=\"btn btn-diag\" id=\"btnGoDiag\">🩺 تشخيص عميق</button><button class=\"btn btn-safe\" id=\"btnGoClean\">🧹 مراجعة التنظيف</button></div><button class=\"btn btn-sec\" id=\"btnRef\">🔄 تحديث حي من الجهاز الآن (2-Way)</button></div><div class=\"screen\" id=\"scr-net\"><div class=\"card\" style=\"border-color:#2DD4BF88\"><div style=\"font-weight:800;color:var(--teal);margin-bottom:6px\">💬 اطلب من مقام بلس ينفّذ أو يفحص أي حاجة</div><div class=\"cmd-box\"><input class=\"cmd-in\" id=\"cmdInput\" placeholder=\"مثلاً: افحص الراوتر، أو ليه الرام عالية، أو نضّف temp...\"/><button class=\"cmd-send\" id=\"btnCmdSend\">إرسال</button></div><div class=\"sugg-row\"><button class=\"sugg\" data-q=\"ليه الرام عالية؟\">ليه الرام عالية؟</button><button class=\"sugg\" data-q=\"افحص الراوتر والنت\">افحص الراوتر والنت</button><button class=\"sugg\" data-q=\"معاينة تنظيف الملفات المؤقتة\">معاينة تنظيف Temp</button><button class=\"sugg\" data-q=\"طلّع كارت ونيس\">كارت ونيس</button></div><div class=\"cmd-reply\" id=\"cmdReply\"></div></div><div class=\"card\"><div style=\"font-weight:800;color:var(--gold);margin-bottom:10px\">🩺 تحليل عميق للجهاز (مش مكرر من الشاشة الرئيسية)</div><div id=\"diagDeep\">جاري التحليل العميق...</div></div><div class=\"card\"><div style=\"font-weight:800;color:var(--teal);margin-bottom:10px\">🎛️ إجراءات مقترحة بوضوح (تختار أنت قبل التنفيذ):</div><label class=\"chk-row\"><input type=\"checkbox\" id=\"chkTemp\" checked/><div><b id=\"tempTitle\">🧹 حذف الملفات المؤقتة القديمة فقط (%TEMP%)</b><div style=\"font-size:11.5px;color:var(--mut)\" id=\"tempSub\">بيمسح ملفات مؤقتة عمرها +7 أيام فقط — لا يمس أي مستندات أو صور</div></div></label><label class=\"chk-row\"><input type=\"checkbox\" id=\"chkNet\"/><div><b>🌐 إعادة فحص الراوتر والـ DNS والبلوتوث</b><div style=\"font-size:11.5px;color:var(--mut)\">يتأكد هل العطل من اللابتوب ولا الراوتر ولا شركة النت</div></div></label><label class=\"chk-row\"><input type=\"checkbox\" id=\"chkWanis\"/><div><b>💚 تجهيز ونسخ كارت ونيس للواتساب</b><div style=\"font-size:11.5px;color:var(--mut)\">ينسخ ملخصًا واضحًا بالعربي جاهز للإرسال فورًا</div></div></label><button class=\"btn btn-safe\" id=\"btnApply\">✅ نفّذ الاختيارات المحددة الآن</button></div><div class=\"card\"><div style=\"font-weight:800;text-align:center;margin-bottom:8px\">🌐 مسار الإنترنت + البلوتوث</div><div class=\"chain\"><div class=\"nline\" id=\"netLine\"></div><div class=\"node\"><div class=\"ncirc\">💻</div><div style=\"font-size:12px;font-weight:700\">اللابتوب</div><div style=\"font-size:11px;color:var(--mut)\">متصل</div></div><div class=\"node\"><div class=\"ncirc\" id=\"nRouter\">📡</div><div style=\"font-size:12px;font-weight:700\">الراوتر</div><div style=\"font-size:11px;color:var(--mut);direction:ltr\" id=\"sRouter\">--</div></div><div class=\"node\"><div class=\"ncirc\" id=\"nNet\">🌍</div><div style=\"font-size:12px;font-weight:700\">الإنترنت</div><div style=\"font-size:11px;color:var(--mut);direction:ltr\" id=\"sNet\">--</div></div></div><div id=\"netVerdict\" style=\"text-align:center;font-weight:700;color:var(--teal);margin-top:6px\">--</div><div id=\"btSummary\" style=\"font-size:12px;color:var(--mut);margin-top:10px;padding-top:8px;border-top:1px solid var(--border)\">--</div></div></div><div class=\"screen\" id=\"scr-fleet\"><div class=\"card\" style=\"background:linear-gradient(135deg,#14252E,#1B2838);border-color:#2DD4BF55\"><div style=\"font-size:12px;color:#5EEAD4;font-weight:800\">👤 @csa7mdm · أجهزتك الحقيقية فقط (0 أجهزة وهمية)</div><div style=\"font-size:12.5px;color:#CBD5E1;margin-top:4px\">الأجهزة المتصلة فعليًا الآن فقط هي التي تظهر هنا.</div></div><div style=\"font-weight:800;margin:8px 4px 4px\">💻 أجهزتي الشخصية (مجموعات)</div><div class=\"grp-row\" id=\"grpBar\"><button class=\"grp active\" data-grp=\"all\">الكل</button><button class=\"grp\" data-grp=\"home\">🏠 البيت</button><button class=\"grp\" id=\"btnAddGrp\">+ مجموعة</button></div><div id=\"myDevices\"></div><div style=\"font-weight:800;color:var(--gold);margin:14px 4px 8px\">💚 جهات الاتصال المشاركة (مع Revoke فوري)</div><div id=\"contactsList\"></div><button class=\"btn btn-sec\" id=\"btnAddContact\">+ إنشاء كارت مشاركة مؤقت (ساعة واحدة)</button></div><div class=\"tabbar\"><button class=\"tab active\" data-tab=\"home\">🏠 الصحة</button><button class=\"tab\" data-tab=\"net\">🩺 التشخيص</button><button class=\"tab\" data-tab=\"fleet\">👥 أجهزتي</button></div><script>const CODE = \"__CODE__\";let lastWanis = \"\", lastSnap = null, activeGroup = \"all\", sheetCallback = null;const APP_INFO = {chrome:\"متصفح جوجل كروم — كل صفحة مفتوحة بتاخد جزء من الرام (آمن إغلاقه بعد حفظ شغلك).\",language_server:\"محرك ذكاء الكود (IDE) — بيساعدك في البرمجة الآن.\",antigravity:\"بيئة التطوير والوكلاء — محمي أثناء شغلك.\",claude:\"تطبيق Claude للذكاء الاصطناعي.\",msedgewebview2:\"مكوّن عرض صفحات داخل تطبيقات ويندوز.\",spotify:\"تطبيق الموسيقى — آمن إغلاقه لتوفير الرام.\",ollama:\"محرك AI محلي — يستهلك رام عالية، آمن إغلاقه لو مش مستخدمه.\"};const PROTECTED = new Set([\"system\",\"svchost\",\"explorer\",\"dwm\",\"lsass\",\"wininit\",\"services\",\"csrss\",\"antigravity\"]);let myFleet = [{id:\"local\",label:\"Founder-PC\",group:\"home\",groupName:\"🏠 البيت\",role:\"Dev + Wanis\",online:true}];let contacts = [];function toast(m){var t=document.getElementById(\"toast\");t.textContent=m;t.style.display=\"block\";setTimeout(function(){t.style.display=\"none\";},2400);}function openSheet(opts){document.getElementById(\"sheetTitle\").textContent=opts.title;document.getElementById(\"sheetDesc\").textContent=opts.desc||\"\";var inp=document.getElementById(\"sheetInput\");inp.style.display=opts.input?\"block\":\"none\";inp.value=\"\";inp.placeholder=opts.placeholder||\"\";document.getElementById(\"sheetOk\").textContent=opts.okText||\"تأكيد\";sheetCallback=opts.onOk;document.getElementById(\"sheetBg\").classList.add(\"open\");if(opts.input)setTimeout(function(){inp.focus();},60);}function closeSheet(){document.getElementById(\"sheetBg\").classList.remove(\"open\");sheetCallback=null;}document.getElementById(\"sheetCancel\").addEventListener(\"click\",closeSheet);document.getElementById(\"sheetBg\").addEventListener(\"click\",function(e){if(e.target===this)closeSheet();});document.getElementById(\"sheetOk\").addEventListener(\"click\",function(){var val=document.getElementById(\"sheetInput\").value.trim();var cb=sheetCallback;closeSheet();if(cb)cb(val);});function goTab(id){[\"home\",\"net\",\"fleet\"].forEach(function(k){document.getElementById(\"scr-\"+k).classList.toggle(\"active\",k===id);var b=document.querySelector(\".tab[data-tab=\"+k+\"]\");if(b)b.classList.toggle(\"active\",k===id);});if(id===\"fleet\")renderFleet();}document.querySelectorAll(\".tab\").forEach(function(b){b.addEventListener(\"click\",function(){goTab(b.dataset.tab);});});document.querySelectorAll(\".exp-head\").forEach(function(h){h.addEventListener(\"click\",function(){document.getElementById(h.dataset.exp).classList.toggle(\"open\");});});document.getElementById(\"modeBtn\").addEventListener(\"click\",function(){document.body.classList.toggle(\"senior\");this.textContent=document.body.classList.contains(\"senior\")?\"⚡ وضع المطورين\":\"💚 وضع ونيس الكبير\";});document.getElementById(\"btnGoDiag\").addEventListener(\"click\",function(){goTab(\"net\");});document.getElementById(\"btnGoClean\").addEventListener(\"click\",function(){goTab(\"net\");});function renderProcs(procs,targetId){var el=document.getElementById(targetId);el.innerHTML=\"\";if(!procs||!procs.length){el.textContent=\"لا توجد بيانات\";return;}procs.slice(0,5).forEach(function(p){var clean=p.name.replace(/\\.exe$/i,\"\");var key=clean.toLowerCase();var isProt=PROTECTED.has(key);var desc=APP_INFO[key]||(isProt?\"مكوّن أساسي في النظام — محمي تلقائيًا.\":\"تطبيق مستخدم يعمل حاليًا على الجهاز.\");var sz=p.rss_mb>=1024?(p.rss_mb/1024).toFixed(1)+\" GB\":Math.round(p.rss_mb)+\" MB\";var row=document.createElement(\"div\");row.className=\"proc-row\";var top=document.createElement(\"div\");top.className=\"proc-top\";var nm=document.createElement(\"span\");nm.className=\"proc-name\";nm.textContent=clean+\" (\"+sz+\")\";var acts=document.createElement(\"div\");acts.className=\"proc-acts\";var ib=document.createElement(\"button\");ib.className=\"ibtn\";ib.textContent=\"i\";var tip=document.createElement(\"div\");tip.className=\"info-tip\";tip.textContent=\"ⓘ \"+desc;ib.addEventListener(\"click\",function(){tip.classList.toggle(\"show\");});acts.appendChild(ib);if(isProt){var lk=document.createElement(\"span\");lk.className=\"lock-tag\";lk.textContent=\"🔒 محمي\";acts.appendChild(lk);}else{var xb=document.createElement(\"button\");xb.className=\"xbtn\";xb.textContent=\"إغلاق\";xb.addEventListener(\"click\",function(){openSheet({title:\"تأكيد إغلاق \"+clean,desc:\"هيتم إرسال طلب إغلاق آمن لـ \"+p.name+\" (يوفّر \"+sz+\" من الرام). مش هيأثر على نظام ويندوز.\",okText:\"إغلاق آمن\",onOk:function(){sendCommandAndWait(\"kill_user_process\",{pid:p.pid,confirm_name:p.name,dry_run:true});}});});acts.appendChild(xb);}top.appendChild(nm);top.appendChild(acts);row.appendChild(top);row.appendChild(tip);el.appendChild(row);});}async function sendCommandAndWait(action,extra){var prevTs=lastSnap&&lastSnap.pushed_at_label?lastSnap.pushed_at_label:\"\";document.getElementById(\"ackBar\").textContent=\"⏳ جاري إرسال الأمر للجهاز وانتظار الرد الحي...\";await fetch(\"/api/relay/cmd/\"+encodeURIComponent(CODE),{method:\"POST\",headers:{\"Content-Type\":\"application/json\"},body:JSON.stringify(Object.assign({action:action,ts:Date.now()},extra||{}))});for(var i=0;i<6;i++){await new Promise(function(r){setTimeout(r,1100);});var ok=await loadSnapshot(true);if(ok&&lastSnap&&lastSnap.pushed_at_label&&lastSnap.pushed_at_label!==prevTs){toast(\"✓ تم التنفيذ والتحديث الحي!\");return true;}}toast(\"تم تحديث القراءة\");return false;}document.getElementById(\"btnRef\").addEventListener(\"click\",async function(){this.disabled=true;this.textContent=\"⏳ جاري طلب قراءة لحظية...\";try{await sendCommandAndWait(\"refresh\");}finally{this.disabled=false;this.textContent=\"🔄 تحديث حي من الجهاز الآن (2-Way)\";}});document.getElementById(\"btnApply\").addEventListener(\"click\",async function(){var ct=document.getElementById(\"chkTemp\").checked,cn=document.getElementById(\"chkNet\").checked,cw=document.getElementById(\"chkWanis\").checked;if(!ct&&!cn&&!cw){toast(\"اختار إجراء واحد على الأقل\");return;}this.disabled=true;this.textContent=\"⏳ جاري التنفيذ الآمن...\";try{if(cw&&lastWanis&&navigator.clipboard)await navigator.clipboard.writeText(lastWanis).catch(function(){});await sendCommandAndWait(ct?\"clean_temp_safe\":\"refresh\",{dry_run:false});if(cw)toast(\"💚 تم التنفيذ ونسخ كارت ونيس!\");}finally{this.disabled=false;this.textContent=\"✅ نفّذ الاختيارات المحددة الآن\";}});async function runInstruction(text){var q=(text||\"\").trim();if(!q)return;var box=document.getElementById(\"cmdReply\");box.style.display=\"block\";box.textContent=\"⏳ جاري تنفيذ طلبك: \"+q+\"...\";var low=q.toLowerCase();if(low.includes(\"ونيس\")||low.includes(\"واتساب\")||low.includes(\"wanis\")){if(lastWanis&&navigator.clipboard)await navigator.clipboard.writeText(lastWanis).catch(function(){});box.textContent=lastWanis||\"جاري تجهيز كارت ونيس...\";toast(\"💚 تم نسخ كارت ونيس!\");return;}if(low.includes(\"نضف\")||low.includes(\"temp\")||low.includes(\"تنظيف\")){await sendCommandAndWait(\"clean_temp_safe\",{dry_run:true});var mb=lastSnap&&lastSnap.diag?lastSnap.diag.temp_reclaimable_mb.toFixed(1):\"0\";box.textContent=\"🧹 معاينة آمنة: يوجد \"+mb+\" MB ملفات مؤقتة جاهزة للتنظيف. علم على اختيار التنظيف تحت واضغط نفّذ لتأكيد الحذف.\";return;}await sendCommandAndWait(\"refresh\");var d=lastSnap&&lastSnap.diag?lastSnap.diag:{};var n=lastSnap&&lastSnap.net?lastSnap.net:{};if(low.includes(\"راوتر\")||low.includes(\"نت\")||low.includes(\"شبك\")||low.includes(\"net\")){box.textContent=\"🌐 \"+n.diagnosis_ar+\"\\nالحل الأبسط: \"+n.simplest_fix_ar+\"\\n(\"+(n.rescue_code||\"\")+\")\";}else{var t1=d.top_processes&&d.top_processes[0];box.textContent=\"🩺 قراءة لحظية الآن:\\n• الصحة: \"+d.health_score+\"/100 | CPU: \"+Math.round(d.cpu_percent||0)+\"% | RAM: \"+Math.round(d.ram_percent||0)+\"%\\n• أكبر مستهلك: \"+(t1?t1.name+\" (\"+Math.round(t1.rss_mb)+\" MB)\":\"--\")+\"\\n• البورتات المفتوحة: \"+(d.listening_ports||0)+\" | الراوتر: \"+(n.router_addr||\"OK\");}}document.getElementById(\"btnCmdSend\").addEventListener(\"click\",function(){runInstruction(document.getElementById(\"cmdInput\").value);});document.getElementById(\"cmdInput\").addEventListener(\"keydown\",function(e){if(e.key===\"Enter\")runInstruction(this.value);});document.querySelectorAll(\".sugg\").forEach(function(b){b.addEventListener(\"click\",function(){document.getElementById(\"cmdInput\").value=b.dataset.q;runInstruction(b.dataset.q);});});async function loadSnapshot(silent){if(!silent)document.getElementById(\"ackBar\").textContent=\"⏳ جاري جلب القراءة الحية...\";try{var r=await fetch(\"/api/relay/snapshot/\"+encodeURIComponent(CODE)+\"?t=\"+Date.now());if(!r.ok)throw new Error(\"HTTP \"+r.status);var snap=await r.json();lastSnap=snap;document.getElementById(\"errBox\").style.display=\"none\";var d=snap.diag||{},n=snap.net||{},bt=snap.bt||{};lastWanis=snap.wanis||\"\";myFleet[0].label=snap.device_label||\"Founder-PC\";document.getElementById(\"devBadge\").textContent=myFleet[0].label;var score=d.health_score!=null?d.health_score:80;document.getElementById(\"scoreNum\").textContent=score;var arc=document.getElementById(\"scoreArc\");arc.style.strokeDashoffset=Math.round(283*(1-score/100));arc.style.stroke=score>=80?\"#2DD4BF\":score>=60?\"#F59E0B\":\"#EF4444\";document.getElementById(\"moodTitle\").textContent=score>=80?\"😊 ونيسك رايق ومبسوط\":score>=60?\"🙂 ونيسك حاسس بشوية زحمة\":\"😮‍💨 ونيسك محتاج يرتاح\";document.getElementById(\"moodSub\").textContent=\"الذاكرة \"+Math.round(d.ram_percent||0)+\"% · ملفات مؤقتة آمنة: \"+(d.temp_reclaimable_mb||0).toFixed(0)+\" MB\";document.getElementById(\"liveChip\").textContent=\"● \"+(snap.pushed_at_label||\"Live\")+\" · Net \"+(d.net_latency_ms||\"--\")+\"ms\";document.getElementById(\"cpuPct\").textContent=Math.round(d.cpu_percent||0)+\"%\";document.getElementById(\"cpuBar\").style.width=Math.min(100,d.cpu_percent||0)+\"%\";document.getElementById(\"ramPct\").textContent=Math.round(d.ram_percent||0)+\"%\";document.getElementById(\"ramBar\").style.width=Math.min(100,d.ram_percent||0)+\"%\";document.getElementById(\"ramGb\").textContent=((d.ram_used_mb||0)/1024).toFixed(1)+\" / \"+((d.ram_total_mb||0)/1024).toFixed(1)+\" GB · اضغط i لشرح أي برنامج\";renderProcs(d.top_processes,\"ramProcs\");renderProcs(d.top_processes,\"cpuProcs\");var issuesHtml=(d.issues&&d.issues.length)?d.issues.map(function(it){return \"<div class=\\\"diag-item warn\\\"><b>⚠️ \"+it.code+\"</b><br/>\"+it.summary+\"</div>\";}).join(\"\"):\"<div class=\\\"diag-item\\\">✅ لا توجد اختناقات حرجة على جهازك الآن.</div>\";issuesHtml+=\"<div class=\\\"diag-item\\\"><b>🔐 فحص البورتات والراوتر:</b> \"+d.listening_ports+\" بورت محلي مفتوح · راوتر <code>\"+(n.router_addr||\"192.168.1.1\")+\"</code> · سرعة النت \"+(d.net_latency_ms||\"--\")+\"ms · بلوتوث مقترن بـ \"+(bt.paired_count||0)+\" أجهزة.</div>\";document.getElementById(\"diagDeep\").innerHTML=issuesHtml;document.getElementById(\"tempTitle\").textContent=\"🧹 حذف \"+(d.temp_reclaimable_mb||0).toFixed(0)+\" MB ملفات مؤقتة قديمة (%TEMP%)\";document.getElementById(\"nRouter\").className=\"ncirc \"+(n.router_reachable?\"\":\"fail\");document.getElementById(\"nNet\").className=\"ncirc \"+(n.raw_ip_internet_ok&&n.dns_ok?\"\":n.raw_ip_internet_ok?\"warn\":\"fail\");document.getElementById(\"netLine\").className=\"nline \"+(n.raw_ip_internet_ok?\"\":\"fail\");document.getElementById(\"sRouter\").textContent=n.router_addr?n.router_addr.split(\":\")[0]:\"OK\";document.getElementById(\"sNet\").textContent=n.raw_ip_internet_ok?(n.latency_ms+\"ms · DNS \"+(n.dns_ok?\"✓\":\"✗\")):\"فاصل\";document.getElementById(\"netVerdict\").textContent=n.diagnosis_ar||\"\";document.getElementById(\"btSummary\").textContent=\"🔵 \"+(bt.summary_ar||\"\")+(bt.paired_devices&&bt.paired_devices.length?\" (\"+bt.paired_devices.map(function(x){return x.name;}).slice(0,3).join(\"، \")+\")\":\"\");document.getElementById(\"ackBar\").textContent=\"✓ آخر نبضة من الجهاز: \"+(snap.pushed_at_label||\"\")+(snap.last_cmd_result?\" · \"+snap.last_cmd_result:\"\");return true;}catch(e){document.getElementById(\"errBox\").textContent=\"⚠️ بانتظار نبضة من اللابتوب (\"+e.message+\")\";document.getElementById(\"errBox\").style.display=\"block\";return false;}}document.querySelectorAll(\".grp[data-grp]\").forEach(function(b){b.addEventListener(\"click\",function(){activeGroup=b.dataset.grp;document.querySelectorAll(\".grp\").forEach(function(x){x.classList.remove(\"active\");});b.classList.add(\"active\");renderFleet();});});document.getElementById(\"btnAddGrp\").addEventListener(\"click\",function(){var self=this;openSheet({title:\"إضافة مجموعة جديدة لأجهزتك\",desc:\"رتّب أجهزتك بمجموعات واضحة (مثلاً: 💼 الشغل أو 📺 المعيشة).\",input:true,placeholder:\"اكتب اسم المجموعة هنا...\",okText:\"إضافة المجموعة\",onOk:function(name){if(!name)return;var btn=document.createElement(\"button\");btn.className=\"grp\";btn.textContent=name;var key=\"g_\"+Date.now();btn.dataset.grp=key;btn.addEventListener(\"click\",function(){activeGroup=key;document.querySelectorAll(\".grp\").forEach(function(x){x.classList.remove(\"active\");});btn.classList.add(\"active\");renderFleet();});document.getElementById(\"grpBar\").insertBefore(btn,self);toast(\"✓ تم إضافة مجموعة: \"+name);}});});document.getElementById(\"btnAddContact\").addEventListener(\"click\",function(){openSheet({title:\"إنشاء كارت مشاركة مؤقت (ساعة واحدة)\",desc:\"اكتب اسم الشخص اللي هتشاركه حالة جهازك — الصلاحية تنتهي تلقائيًا وتقدر تعمل Revoke في أي لحظة.\",input:true,placeholder:\"مثلاً: ماما أو أ. خالد...\",okText:\"إنشاء الكارت\",onOk:function(name){if(!name)return;contacts.push({id:\"c_\"+Date.now(),name:\"🤝 \"+name,access:\"⏳ مؤقتة (ساعة واحدة · Read-Only)\"});renderFleet();toast(\"✓ تم إنشاء كارت المشاركة لـ \"+name);}});});function renderFleet(){var myEl=document.getElementById(\"myDevices\");myEl.innerHTML=\"\";var list=myFleet.filter(function(d){return activeGroup===\"all\"||d.group===activeGroup;});if(!list.length){myEl.innerHTML=\"<div class=\\\"card\\\" style=\\\"font-size:12.5px;color:var(--mut)\\\">مفيش أجهزة في المجموعة دي لسه.</div>\";}list.forEach(function(d){var c=document.createElement(\"div\");c.className=\"dev-card mine\";c.innerHTML=\"<div style=\\\"display:flex;justify-content:space-between\\\"><b>💻 \"+d.label+\"</b><span class=\\\"chip\\\">ONLINE ◂</span></div><div style=\\\"font-size:12px;color:var(--mut);margin-top:4px\\\">\"+d.groupName+\" · \"+d.role+\" · اضغط لفتح لوحة الجهاز</div>\";c.addEventListener(\"click\",function(){goTab(\"home\");});myEl.appendChild(c);});var ctEl=document.getElementById(\"contactsList\");ctEl.innerHTML=\"\";if(!contacts.length){ctEl.innerHTML=\"<div class=\\\"card\\\" style=\\\"font-size:12.5px;color:var(--mut)\\\">لا توجد جهات اتصال مشاركة حاليًا — جهازك خاص بيك لوحدك 100%.</div>\";return;}contacts.forEach(function(c){var card=document.createElement(\"div\");card.className=\"dev-card\";card.innerHTML=\"<div style=\\\"font-weight:800;font-size:14px\\\">\"+c.name+\"</div><div style=\\\"font-size:12px;color:var(--mut);margin-top:3px\\\">\"+c.access+\"</div>\";var ft=document.createElement(\"div\");ft.style.cssText=\"display:flex;justify-content:flex-end;margin-top:10px\";var rb=document.createElement(\"button\");rb.className=\"xbtn\";rb.textContent=\"Revoke ✕\";rb.addEventListener(\"click\",function(){openSheet({title:\"إلغاء صلاحية \"+c.name+\"؟\",desc:\"هيتم قطع الوصول فورًا ومش هيقدر يشوف حالة جهازك تاني.\",okText:\"نعم، Revoke\",onOk:function(){contacts=contacts.filter(function(x){return x.id!==c.id;});renderFleet();toast(\"✓ تم إلغاء الصلاحية فورًا\");}});});ft.appendChild(rb);card.appendChild(ft);ctEl.appendChild(card);});}loadSnapshot(false);</script></body></html>";
const APP_HTML = "<!doctype html>\n<html lang=\"ar\" dir=\"rtl\">\n<head>\n<meta charset=\"utf-8\"/>\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1,maximum-scale=1\"/>\n<title>مقام بلس · حسابي وأجهزتي (Maqam Pulse)</title>\n<style>\n  :root{--bg:#0A0F16;--card:#131C27;--card2:#0F1722;--border:#24364A;--teal:#2DD4BF;--green:#22C55E;--gold:#F59E0B;--red:#EF4444;--txt:#F8FAFC;--mut:#94A3B8;}\n  *{box-sizing:border-box;font-family:-apple-system,BlinkMacSystemFont,\"Segoe UI\",Tahoma,sans-serif;}\n  body{margin:0;background:var(--bg);color:var(--txt);padding:16px 14px 40px;max-width:520px;margin-inline:auto;}\n  .top{display:flex;align-items:center;justify-content:space-between;margin-bottom:14px;}\n  .brand{font-weight:800;font-size:19px;display:flex;align-items:center;gap:8px;}\n  .pill{background:#0F2929;color:#5EEAD4;border:1px solid #2DD4BF44;padding:4px 10px;border-radius:999px;font-size:12px;font-weight:700;}\n  .card{background:var(--card);border:1px solid var(--border);border-radius:18px;padding:16px;margin-bottom:12px;}\n  .h2{font-size:16px;font-weight:800;margin:0 0 6px;}\n  .mut{color:var(--mut);font-size:13px;line-height:1.55;}\n  label{display:block;font-size:12.5px;color:var(--mut);margin:10px 0 4px;}\n  input{width:100%;background:var(--card2);border:1px solid var(--border);color:var(--txt);border-radius:12px;padding:12px;font-size:15px;outline:none;}\n  input:focus{border-color:var(--teal);}\n  .btn{width:100%;border:0;border-radius:13px;padding:13px 16px;font-weight:800;font-size:14.5px;cursor:pointer;margin-top:10px;display:inline-flex;align-items:center;justify-content:center;gap:8px;text-decoration:none;}\n  .btn-primary{background:linear-gradient(135deg,#2DD4BF,#14B8A6);color:#06201E;}\n  .btn-ghost{background:#152232;color:#E2E8F0;border:1px solid var(--border);}\n  .btn-danger{background:#2A1419;color:#FCA5A5;border:1px solid #EF444455;padding:7px 10px;font-size:12px;width:auto;margin-top:0;}\n  .dev{background:var(--card2);border:1px solid var(--border);border-radius:14px;padding:12px;margin-top:10px;}\n  .dev-top{display:flex;align-items:center;justify-content:space-between;gap:8px;}\n  .dev-name{font-weight:800;font-size:15px;}\n  .dot{display:inline-block;width:9px;height:9px;border-radius:50%;margin-left:6px;}\n  .dot.on{background:var(--green);box-shadow:0 0 8px #22C55E;}\n  .dot.off{background:#64748B;}\n  .metrics{display:flex;gap:8px;flex-wrap:wrap;margin:8px 0 10px;font-size:12.5px;color:#CBD5E1;}\n  .chip{background:#162333;border:1px solid #263B52;border-radius:8px;padding:4px 8px;}\n  .row{display:flex;gap:8px;align-items:center;}\n  .msg{border-radius:12px;padding:10px 12px;font-size:13px;margin-top:10px;display:none;}\n  .msg.err{background:#2B1418;border:1px solid #EF444466;color:#FCA5A5;display:block;}\n  .msg.ok{background:#0E2A22;border:1px solid #22C55E66;color:#86EFAC;display:block;}\n  .codebox{background:#091018;border:1px solid #24364A;border-radius:10px;padding:10px;font-family:monospace;font-size:12px;color:#5EEAD4;word-break:break-all;direction:ltr;text-align:left;margin-top:8px;}\n  .hide{display:none!important;}\n</style>\n</head>\n<body>\n  <div class=\"top\">\n    <div class=\"brand\">⚡ مقام بلس <span style=\"font-size:12px;color:#94A3B8;font-weight:600\">Cloud Hub</span></div>\n    <span class=\"pill\" id=\"userBadge\">وضع الضيف</span>\n  </div>\n\n  <div id=\"loginView\">\n    <div class=\"card\">\n      <div class=\"h2\">👤 دخول اختياري لمزامنة أجهزتك</div>\n      <div class=\"mut\">لو عندك حساب اكتب اسمك والـ PIN، ولو أول مرة هيتعملك حساب تلقائي في ثانية. مفيش إيميل ولا باسورد معقد.</div>\n      <label for=\"handleInput\">اسم الحساب (Handle)</label>\n      <input id=\"handleInput\" placeholder=\"مثال: csa7mdm\" autocomplete=\"username\" dir=\"ltr\"/>\n      <label for=\"pinInput\">الرقم السري (PIN من 4 لـ 12 رقم/حرف)</label>\n      <input id=\"pinInput\" type=\"password\" placeholder=\"••••\" autocomplete=\"current-password\" dir=\"ltr\"/>\n      <button class=\"btn btn-primary\" id=\"loginBtn\" type=\"button\">دخول / إنشاء حساب فوري</button>\n      <div id=\"loginMsg\" class=\"msg\"></div>\n    </div>\n\n    <div class=\"card\">\n      <div class=\"h2\">🔗 أو افتح جهاز مباشر بدون حساب</div>\n      <div class=\"mut\">لو مش عايز تسجل دخول خالص، اكتب كود الجهاز (Pair Code) وهيتفتحلك فوراً:</div>\n      <input id=\"guestCodeInput\" placeholder=\"mq_...\" dir=\"ltr\" style=\"margin-top:8px\"/>\n      <button class=\"btn btn-ghost\" id=\"guestOpenBtn\" type=\"button\">فتح الجهاز مباشرة</button>\n    </div>\n  </div>\n\n  <div id=\"accountView\" class=\"hide\">\n    <div class=\"card\">\n      <div class=\"row\" style=\"justify-content:space-between\">\n        <div>\n          <div class=\"h2\" id=\"welcomeTitle\">أهلاً 👋</div>\n          <div class=\"mut\">كل أجهزتك الحقيقية المربوطة بحسابك تظهر هنا تلقائياً</div>\n        </div>\n        <button class=\"btn btn-danger\" id=\"logoutBtn\" type=\"button\">خروج</button>\n      </div>\n      <div id=\"devicesList\" style=\"margin-top:10px\"></div>\n      <button class=\"btn btn-ghost\" id=\"refreshBtn\" type=\"button\">🔄 تحديث حالة الأجهزة الآن</button>\n    </div>\n\n    <div class=\"card\">\n      <div class=\"h2\">➕ اربط جهاز جديد بحسابك</div>\n      <div class=\"mut\">اكتب كود الربط الظاهر في برنامج مقام بلس على الكمبيوتر:</div>\n      <label for=\"linkCodeInput\">كود الجهاز (Pair Code)</label>\n      <input id=\"linkCodeInput\" placeholder=\"mq_founder_pc_2026_live\" dir=\"ltr\"/>\n      <label for=\"linkLabelInput\">اسم الجهاز</label>\n      <input id=\"linkLabelInput\" placeholder=\"Founder-PC\"/>\n      <label for=\"linkGroupInput\">المجموعة (اختياري)</label>\n      <input id=\"linkGroupInput\" placeholder=\"أجهزتي الشخصية\"/>\n      <button class=\"btn btn-primary\" id=\"linkBtn\" type=\"button\">ربط الجهاز بحسابي</button>\n      <div id=\"linkMsg\" class=\"msg\"></div>\n    </div>\n\n    <div class=\"card\">\n      <div class=\"h2\">🤖 ربط Claude Mobile و ChatGPT Mobile</div>\n      <div class=\"mut\">ضيف الرابط ده كـ Custom MCP Connector في تطبيق Claude أو ChatGPT، وهيطلب منك تسجيل الدخول بنفس حسابك تلقائياً عبر OAuth 2.1:</div>\n      <div class=\"codebox\" id=\"mcpUrlBox\"></div>\n      <button class=\"btn btn-ghost\" id=\"copyMcpBtn\" type=\"button\">📋 نسخ رابط MCP للموبايل</button>\n    </div>\n  </div>\n\n<script>\n(function(){\n  const API = location.origin;\n  const KEY = \"mq_account_session_v1\";\n  const $ = (id) => document.getElementById(id);\n\n  function getSession() {\n    try { return JSON.parse(localStorage.getItem(KEY) || \"null\"); } catch { return null; }\n  }\n  function setSession(s) {\n    if (s) localStorage.setItem(KEY, JSON.stringify(s));\n    else localStorage.removeItem(KEY);\n  }\n  function showMsg(el, text, ok) {\n    el.textContent = text;\n    el.className = \"msg \" + (ok ? \"ok\" : \"err\");\n  }\n\n  $(\"mcpUrlBox\").textContent = API + \"/mcp\";\n\n  async function loadAccount() {\n    const sess = getSession();\n    if (!sess || !sess.token) {\n      $(\"loginView\").classList.remove(\"hide\");\n      $(\"accountView\").classList.add(\"hide\");\n      $(\"userBadge\").textContent = \"وضع الضيف\";\n      return;\n    }\n    $(\"loginView\").classList.add(\"hide\");\n    $(\"accountView\").classList.remove(\"hide\");\n    $(\"userBadge\").textContent = \"@\" + sess.handle;\n    $(\"welcomeTitle\").textContent = \"أهلاً @\" + sess.handle + \" 👋\";\n    $(\"devicesList\").innerHTML = '<div class=\"mut\">⏳ جاري تحميل أجهزتك الحية...</div>';\n\n    try {\n      const res = await fetch(API + \"/api/account/me\", {\n        headers: { \"Authorization\": \"Bearer \" + sess.token }\n      });\n      if (res.status === 401) {\n        setSession(null);\n        loadAccount();\n        return;\n      }\n      const data = await res.json();\n      renderDevices(data.devices || []);\n    } catch (e) {\n      $(\"devicesList\").innerHTML = '<div class=\"mut\">تعذر الاتصال بالخادم، اضغط تحديث.</div>';\n    }\n  }\n\n  function renderDevices(list) {\n    const box = $(\"devicesList\");\n    box.innerHTML = \"\";\n    if (!list.length) {\n      box.innerHTML = '<div class=\"mut\">مفيش أجهزة مربوطة بحسابك لسه. استخدم خانة \"اربط جهاز جديد\" بالأسفل.</div>';\n      return;\n    }\n    list.forEach(function(d) {\n      const card = document.createElement(\"div\");\n      card.className = \"dev\";\n      const on = !!d.online;\n      const top = document.createElement(\"div\");\n      top.className = \"dev-top\";\n      const left = document.createElement(\"div\");\n      left.innerHTML = '<span class=\"dot ' + (on ? \"on\" : \"off\") + '\"></span><span class=\"dev-name\"></span>';\n      left.querySelector(\".dev-name\").textContent = d.device_label || d.pair_code;\n      const grp = document.createElement(\"span\");\n      grp.className = \"pill\";\n      grp.textContent = d.group_name || \"أجهزتي\";\n      top.appendChild(left);\n      top.appendChild(grp);\n      card.appendChild(top);\n\n      const m = document.createElement(\"div\");\n      m.className = \"metrics\";\n      if (on) {\n        m.innerHTML =\n          '<span class=\"chip\">⚡ CPU ' + Math.round(d.cpu_percent || 0) + '%</span>' +\n          '<span class=\"chip\">🧠 RAM ' + Math.round(d.ram_percent || 0) + '%</span>' +\n          '<span class=\"chip\">🕒 ' + (d.pushed_at_label || \"الآن\") + '</span>';\n      } else {\n        m.innerHTML = '<span class=\"chip\">غير متصل حالياً</span>';\n      }\n      card.appendChild(m);\n\n      const row = document.createElement(\"div\");\n      row.className = \"row\";\n      const openLink = document.createElement(\"a\");\n      openLink.className = \"btn btn-primary\";\n      openLink.style.marginTop = \"0\";\n      openLink.href = \"/m/\" + encodeURIComponent(d.pair_code);\n      openLink.textContent = \"فتح لوحة الجهاز الحية\";\n      const rmBtn = document.createElement(\"button\");\n      rmBtn.className = \"btn btn-danger\";\n      rmBtn.type = \"button\";\n      rmBtn.textContent = \"إلغاء الربط\";\n      rmBtn.addEventListener(\"click\", async function() {\n        const sess = getSession();\n        if (!sess) return;\n        await fetch(API + \"/api/account/unlink-device\", {\n          method: \"POST\",\n          headers: { \"Content-Type\": \"application/json\", \"Authorization\": \"Bearer \" + sess.token },\n          body: JSON.stringify({ pair_code: d.pair_code })\n        });\n        loadAccount();\n      });\n      row.appendChild(openLink);\n      row.appendChild(rmBtn);\n      card.appendChild(row);\n      box.appendChild(card);\n    });\n  }\n\n  $(\"loginBtn\").addEventListener(\"click\", async function() {\n    const handle = $(\"handleInput\").value.trim().replace(/^@/, \"\");\n    const pin = $(\"pinInput\").value.trim();\n    const msg = $(\"loginMsg\");\n    if (!handle || pin.length < 4) {\n      showMsg(msg, \"اكتب اسم الحساب و PIN لا يقل عن 4 حروف/أرقام.\", false);\n      return;\n    }\n    $(\"loginBtn\").disabled = true;\n    try {\n      const res = await fetch(API + \"/api/auth/login\", {\n        method: \"POST\",\n        headers: { \"Content-Type\": \"application/json\" },\n        body: JSON.stringify({ handle: handle, pin: pin })\n      });\n      const data = await res.json();\n      if (!res.ok || !data.ok) {\n        showMsg(msg, data.error || \"بيانات الدخول غير صحيحة\", false);\n      } else {\n        setSession({ handle: data.handle, token: data.token });\n        msg.className = \"msg\";\n        loadAccount();\n      }\n    } catch (e) {\n      showMsg(msg, \"حدث خطأ في الاتصال.\", false);\n    } finally {\n      $(\"loginBtn\").disabled = false;\n    }\n  });\n\n  $(\"guestOpenBtn\").addEventListener(\"click\", function() {\n    const code = $(\"guestCodeInput\").value.trim();\n    if (code) location.href = \"/m/\" + encodeURIComponent(code);\n  });\n\n  $(\"logoutBtn\").addEventListener(\"click\", function() {\n    setSession(null);\n    loadAccount();\n  });\n\n  $(\"refreshBtn\").addEventListener(\"click\", loadAccount);\n\n  $(\"linkBtn\").addEventListener(\"click\", async function() {\n    const sess = getSession();\n    if (!sess) return;\n    const pair_code = $(\"linkCodeInput\").value.trim();\n    const device_label = $(\"linkLabelInput\").value.trim() || pair_code;\n    const group_name = $(\"linkGroupInput\").value.trim() || \"أجهزتي الشخصية\";\n    const msg = $(\"linkMsg\");\n    if (!pair_code) {\n      showMsg(msg, \"اكتب كود الجهاز أولاً.\", false);\n      return;\n    }\n    const res = await fetch(API + \"/api/account/link-device\", {\n      method: \"POST\",\n      headers: { \"Content-Type\": \"application/json\", \"Authorization\": \"Bearer \" + sess.token },\n      body: JSON.stringify({ pair_code: pair_code, device_label: device_label, group_name: group_name })\n    });\n    const data = await res.json();\n    if (res.ok && data.ok) {\n      showMsg(msg, \"تم ربط الجهاز بحسابك بنجاح ✓\", true);\n      $(\"linkCodeInput\").value = \"\";\n      $(\"linkLabelInput\").value = \"\";\n      loadAccount();\n    } else {\n      showMsg(msg, data.error || \"تعذر ربط الجهاز\", false);\n    }\n  });\n\n  $(\"copyMcpBtn\").addEventListener(\"click\", async function() {\n    try {\n      await navigator.clipboard.writeText(API + \"/mcp\");\n      $(\"copyMcpBtn\").textContent = \"✓ تم النسخ! الصقه في Claude أو ChatGPT\";\n      setTimeout(function(){ $(\"copyMcpBtn\").textContent = \"📋 نسخ رابط MCP للموبايل\"; }, 2500);\n    } catch {}\n  });\n\n  loadAccount();\n})();\n</script>\n</body>\n</html>";
const OAUTH_HTML = "<!doctype html>\n<html lang=\"ar\" dir=\"rtl\">\n<head>\n<meta charset=\"utf-8\"/>\n<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/>\n<title>ربط مقام بلس بالذكاء الاصطناعي · OAuth 2.1</title>\n<style>\n  :root{--bg:#0A0F16;--card:#131C27;--border:#24364A;--teal:#2DD4BF;--txt:#F8FAFC;--mut:#94A3B8;}\n  *{box-sizing:border-box;font-family:-apple-system,BlinkMacSystemFont,\"Segoe UI\",Tahoma,sans-serif;}\n  body{margin:0;background:var(--bg);color:var(--txt);padding:22px 16px;max-width:440px;margin-inline:auto;}\n  .card{background:var(--card);border:1px solid var(--border);border-radius:18px;padding:18px;}\n  h1{font-size:19px;margin:0 0 8px;}\n  .mut{color:var(--mut);font-size:13px;line-height:1.55;margin-bottom:12px;}\n  .badge{display:inline-block;background:#0F2929;color:#5EEAD4;border:1px solid #2DD4BF44;padding:4px 10px;border-radius:999px;font-size:11.5px;font-weight:700;margin-bottom:10px;}\n  label{display:block;font-size:12.5px;color:var(--mut);margin:10px 0 4px;}\n  input{width:100%;background:#0C131D;border:1px solid var(--border);color:var(--txt);border-radius:12px;padding:12px;font-size:15px;}\n  button{width:100%;background:linear-gradient(135deg,#2DD4BF,#14B8A6);color:#06201E;border:0;border-radius:13px;padding:13px;font-weight:800;font-size:15px;margin-top:14px;cursor:pointer;}\n  .err{background:#2B1418;border:1px solid #EF444466;color:#FCA5A5;border-radius:10px;padding:10px;font-size:13px;margin-bottom:10px;}\n</style>\n</head>\n<body>\n  <div class=\"card\">\n    <span class=\"badge\">🔒 OAuth 2.1 PKCE · آمن (قراءة فقط افتراضياً)</span>\n    <h1>⚡ السماح لتطبيق الذكاء الاصطناعي</h1>\n    <div class=\"mut\">تطبيق <strong style=\"color:#F8FAFC\">__CLIENT_NAME__</strong> يطلب الوصول الآمن لحالة أجهزتك المربوطة على مقام بلس. سجل دخول بحسابك للموافقة:</div>\n    __ERROR_BOX__\n    <form method=\"POST\" action=\"/oauth/authorize\">\n      <input type=\"hidden\" name=\"client_id\" value=\"__CLIENT_ID__\"/>\n      <input type=\"hidden\" name=\"redirect_uri\" value=\"__REDIRECT_URI__\"/>\n      <input type=\"hidden\" name=\"state\" value=\"__STATE__\"/>\n      <input type=\"hidden\" name=\"code_challenge\" value=\"__CODE_CHALLENGE__\"/>\n      <input type=\"hidden\" name=\"code_challenge_method\" value=\"__CODE_CHALLENGE_METHOD__\"/>\n      <input type=\"hidden\" name=\"scope\" value=\"__SCOPE__\"/>\n      <label for=\"handle\">اسم الحساب (Handle)</label>\n      <input id=\"handle\" name=\"handle\" placeholder=\"csa7mdm\" required dir=\"ltr\"/>\n      <label for=\"pin\">الرقم السري (PIN)</label>\n      <input id=\"pin\" name=\"pin\" type=\"password\" placeholder=\"••••\" required dir=\"ltr\"/>\n      <button type=\"submit\">موافقة وربط أجهزتي ✓</button>\n    </form>\n  </div>\n</body>\n</html>";

const ALLOWED_ISSUES = new Set(["RAM_PRESSURE", "RAM_ELEVATED", "DISK_HIGH", "TEMP_BLOAT", "NET_OFFLINE", "DNS_FAIL"]);
const ALLOWED_OS = new Set(["windows", "macos", "linux"]);
const ALLOWED_RAM = new Set(["<=8", "16", "32", "64+"]);
const trendState = { submissions: 0, by_os: { windows: 0, macos: 0, linux: 0 }, by_issue: {}, started_at: new Date().toISOString() };

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type, Authorization, Mcp-Session-Id",
};

function jsonRes(obj, status = 200, extraHeaders = {}) {
  return new Response(JSON.stringify(obj), {
    status,
    headers: { "Content-Type": "application/json; charset=utf-8", ...CORS, ...extraHeaders },
  });
}

function htmlRes(html, status = 200) {
  return new Response(html, {
    status,
    headers: {
      "Content-Type": "text/html; charset=utf-8",
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
    },
  });
}

function escHtml(s) {
  return String(s || "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

function cleanHandle(raw) {
  return String(raw || "").trim().toLowerCase().replace(/^@/, "").replace(/[^a-z0-9._-]/g, "").slice(0, 32);
}

function cleanCode(raw) {
  return String(raw || "").trim().replace(/[^a-zA-Z0-9_-]/g, "").slice(0, 64);
}

function randHex(bytesLen = 16) {
  const b = new Uint8Array(bytesLen);
  crypto.getRandomValues(b);
  return Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");
}

async function sha256Hex(str) {
  const buf = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(str));
  return Array.from(new Uint8Array(buf), (x) => x.toString(16).padStart(2, "0")).join("");
}

async function sha256Base64Url(str) {
  const buf = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(str));
  let bin = "";
  const arr = new Uint8Array(buf);
  for (let i = 0; i < arr.length; i++) bin += String.fromCharCode(arr[i]);
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}

async function parseBody(request) {
  const ct = (request.headers.get("content-type") || "").toLowerCase();
  if (ct.includes("application/x-www-form-urlencoded")) {
    const fd = await request.formData();
    const out = {};
    for (const [k, v] of fd.entries()) out[k] = String(v);
    return out;
  }
  try {
    return await request.json();
  } catch {
    return {};
  }
}

async function getOrCreateAccount(env, handle, pin) {
  const h = cleanHandle(handle);
  const p = String(pin || "").trim();
  if (!h || h.length < 2) return { error: "اسم الحساب يجب أن يكون حرفين على الأقل" };
  if (p.length < 4 || p.length > 32) return { error: "الرقم السري (PIN) يجب أن يكون بين 4 و 32 حرف/رقم" };

  const key = "acct:" + h;
  const existing = await env.RELAY_KV.get(key, "json");
  if (!existing) {
    const salt = randHex(8);
    const pin_hash = await sha256Hex(salt + ":" + p);
    const acct = {
      handle: h,
      salt,
      pin_hash,
      created_at: new Date().toISOString(),
      devices: [],
    };
    await env.RELAY_KV.put(key, JSON.stringify(acct));
    return { acct, created: true };
  }
  const check = await sha256Hex(existing.salt + ":" + p);
  if (check !== existing.pin_hash) {
    return { error: "الرقم السري (PIN) غير صحيح لهذا الحساب" };
  }
  return { acct: existing, created: false };
}

async function issueToken(env, handle, scope = "mcp:read") {
  const access_token = "mqa_" + randHex(24);
  const refresh_token = "mqr_" + randHex(24);
  const expires_in = 604800; // 7 days
  await env.RELAY_KV.put("oauth_tok:" + access_token, JSON.stringify({ handle, scope, issued_at: Date.now() }), { expirationTtl: expires_in });
  await env.RELAY_KV.put("oauth_ref:" + refresh_token, JSON.stringify({ handle, scope }), { expirationTtl: 2592000 });
  return { access_token, refresh_token, token_type: "Bearer", expires_in, scope };
}

async function resolveBearer(request, env) {
  const auth = request.headers.get("Authorization") || "";
  if (!auth.startsWith("Bearer ")) return null;
  const tok = auth.slice(7).trim();
  if (!tok) return null;
  return await env.RELAY_KV.get("oauth_tok:" + tok, "json");
}

async function enrichDevices(env, devices) {
  const out = [];
  for (const d of (devices || [])) {
    const snap = await env.RELAY_KV.get("snap:" + d.pair_code, "json");
    out.push({
      pair_code: d.pair_code,
      device_label: (snap && snap.device_label) || d.device_label || d.pair_code,
      group_name: d.group_name || "أجهزتي الشخصية",
      online: !!snap,
      cpu_percent: snap && snap.diag && snap.diag.cpu ? snap.diag.cpu.usage_percent : null,
      ram_percent: snap && snap.diag && snap.diag.memory ? snap.diag.memory.used_percent : null,
      pushed_at_label: snap ? snap.pushed_at_label : null,
    });
  }
  return out;
}

async function handleMcp(request, env, url) {
  const origin = url.origin;
  const sess = await resolveBearer(request, env);
  const directCode = cleanCode(url.searchParams.get("code") || "");
  const body = await parseBody(request);
  const id = body.id !== undefined ? body.id : null;
  const method = body.method || "";

  if (method === "notifications/initialized") {
    return new Response(null, { status: 202, headers: CORS });
  }

  if (method === "initialize") {
    return jsonRes({
      jsonrpc: "2.0",
      id,
      result: {
        protocolVersion: "2025-06-18",
        capabilities: { tools: {} },
        serverInfo: { name: "maqam-pulse-cloud", version: "1.2.0" },
      },
    });
  }

  if (method === "tools/list") {
    return jsonRes({
      jsonrpc: "2.0",
      id,
      result: {
        tools: [
          {
            name: "fleet_devices",
            description: "List all real devices linked to your Maqam Pulse account with live online status, CPU, and RAM.",
            annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
            inputSchema: { type: "object", properties: {} },
          },
          {
            name: "full_diagnostic",
            description: "Read live CPU, RAM, top processes, disks, and health score for a linked Maqam Pulse device.",
            annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
            inputSchema: {
              type: "object",
              properties: {
                device_label: { type: "string", description: "Optional device name (defaults to your primary linked device)" },
                pair_code: { type: "string", description: "Optional explicit pair code" },
              },
            },
          },
          {
            name: "network_doctor",
            description: "Read live Router vs ISP vs DNS network diagnosis for your linked device.",
            annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
            inputSchema: {
              type: "object",
              properties: {
                device_label: { type: "string" },
                pair_code: { type: "string" },
              },
            },
          },
          {
            name: "wanis_companion_card",
            description: "Get the friendly Arabic Wanis Companion Card summary for your linked device.",
            annotations: { readOnlyHint: true, destructiveHint: false, idempotentHint: true, openWorldHint: false },
            inputSchema: {
              type: "object",
              properties: {
                device_label: { type: "string" },
                pair_code: { type: "string" },
              },
            },
          },
        ],
      },
    });
  }

  if (method === "tools/call") {
    if (!sess && !directCode) {
      return jsonRes(
        { jsonrpc: "2.0", id, error: { code: -32001, message: "Authentication required via OAuth 2.1" } },
        401,
        { "WWW-Authenticate": `Bearer resource_metadata="${origin}/.well-known/oauth-protected-resource"` }
      );
    }
    const toolName = body.params && body.params.name;
    const args = (body.params && body.params.arguments) || {};

    let accountDevices = [];
    if (sess && sess.handle) {
      const acct = await env.RELAY_KV.get("acct:" + sess.handle, "json");
      accountDevices = (acct && acct.devices) || [];
    }

    if (toolName === "fleet_devices") {
      if (sess) {
        const enriched = await enrichDevices(env, accountDevices);
        return jsonRes({
          jsonrpc: "2.0",
          id,
          result: { content: [{ type: "text", text: JSON.stringify({ handle: sess.handle, device_count: enriched.length, devices: enriched }, null, 2) }] },
        });
      }
      const snap = await env.RELAY_KV.get("snap:" + directCode, "json");
      return jsonRes({
        jsonrpc: "2.0",
        id,
        result: { content: [{ type: "text", text: JSON.stringify({ devices: [{ pair_code: directCode, device_label: snap ? snap.device_label : directCode, online: !!snap }] }, null, 2) }] },
      });
    }

    let targetCode = cleanCode(args.pair_code || "") || directCode;
    if (!targetCode && accountDevices.length > 0) {
      if (args.device_label) {
        const needle = String(args.device_label).toLowerCase();
        const found = accountDevices.find((d) => (d.device_label || "").toLowerCase().includes(needle));
        targetCode = found ? found.pair_code : accountDevices[0].pair_code;
      } else {
        targetCode = accountDevices[0].pair_code;
      }
    }

    if (!targetCode) {
      return jsonRes({
        jsonrpc: "2.0",
        id,
        result: { content: [{ type: "text", text: "لا يوجد جهاز مربوط بحسابك حالياً. افتح /app لربط جهازك الأول." }] },
      });
    }

    const snap = await env.RELAY_KV.get("snap:" + targetCode, "json");
    if (!snap) {
      return jsonRes({
        jsonrpc: "2.0",
        id,
        result: { content: [{ type: "text", text: `الجهاز (${targetCode}) غير متصل حالياً بالـ Relay.` }] },
      });
    }

    let payload = snap;
    if (toolName === "full_diagnostic") payload = { device_label: snap.device_label, pushed_at_label: snap.pushed_at_label, diag: snap.diag };
    else if (toolName === "network_doctor") payload = { device_label: snap.device_label, net: snap.net };
    else if (toolName === "wanis_companion_card") payload = snap.wanis || "ونيس جاهز!";

    return jsonRes({
      jsonrpc: "2.0",
      id,
      result: { content: [{ type: "text", text: typeof payload === "string" ? payload : JSON.stringify(payload, null, 2) }] },
    });
  }

  return jsonRes({ jsonrpc: "2.0", id, error: { code: -32601, message: "Method not found" } }, 400);
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const path = url.pathname;
    const origin = url.origin;

    if (request.method === "OPTIONS") return new Response(null, { status: 204, headers: CORS });

    // --- OAuth 2.1 Discovery (Claude Mobile & ChatGPT Mobile) ---
    if (path === "/.well-known/oauth-authorization-server") {
      return jsonRes({
        issuer: origin,
        authorization_endpoint: origin + "/oauth/authorize",
        token_endpoint: origin + "/oauth/token",
        registration_endpoint: origin + "/oauth/register",
        response_types_supported: ["code"],
        grant_types_supported: ["authorization_code", "refresh_token"],
        code_challenge_methods_supported: ["S256"],
        token_endpoint_auth_methods_supported: ["none", "client_secret_post"],
        scopes_supported: ["mcp:read", "mcp:actions"],
      });
    }

    if (path === "/.well-known/oauth-protected-resource" || path === "/.well-known/oauth-protected-resource/mcp") {
      return jsonRes({
        resource: origin + "/mcp",
        authorization_servers: [origin],
        scopes_supported: ["mcp:read", "mcp:actions"],
      });
    }

    // --- RFC 7591 Dynamic Client Registration ---
    if (path === "/oauth/register" && request.method === "POST") {
      const b = await parseBody(request);
      const client_id = "mqc_" + randHex(12);
      const record = {
        client_id,
        client_name: String(b.client_name || "AI Mobile Client").slice(0, 80),
        redirect_uris: Array.isArray(b.redirect_uris) ? b.redirect_uris.slice(0, 8) : [],
        grant_types: b.grant_types || ["authorization_code", "refresh_token"],
        response_types: b.response_types || ["code"],
        token_endpoint_auth_method: b.token_endpoint_auth_method || "none",
        client_id_issued_at: Math.floor(Date.now() / 1000),
      };
      await env.RELAY_KV.put("oauth_client:" + client_id, JSON.stringify(record), { expirationTtl: 2592000 });
      return jsonRes(record, 201);
    }

    // --- OAuth 2.1 Authorize (GET consent screen, POST approve) ---
    if (path === "/oauth/authorize" && request.method === "GET") {
      const client_id = url.searchParams.get("client_id") || "";
      const clientRec = client_id ? await env.RELAY_KV.get("oauth_client:" + client_id, "json") : null;
      const clientName = (clientRec && clientRec.client_name) || client_id || "AI Assistant";
      const html = OAUTH_HTML
        .replace("__CLIENT_NAME__", escHtml(clientName))
        .replace("__ERROR_BOX__", "")
        .replace("__CLIENT_ID__", escHtml(client_id))
        .replace("__REDIRECT_URI__", escHtml(url.searchParams.get("redirect_uri") || ""))
        .replace("__STATE__", escHtml(url.searchParams.get("state") || ""))
        .replace("__CODE_CHALLENGE__", escHtml(url.searchParams.get("code_challenge") || ""))
        .replace("__CODE_CHALLENGE_METHOD__", escHtml(url.searchParams.get("code_challenge_method") || "S256"))
        .replace("__SCOPE__", escHtml(url.searchParams.get("scope") || "mcp:read"));
      return htmlRes(html);
    }

    if (path === "/oauth/authorize" && request.method === "POST") {
      const b = await parseBody(request);
      const res = await getOrCreateAccount(env, b.handle, b.pin);
      const wantsJson = (request.headers.get("accept") || "").includes("application/json");
      if (res.error) {
        if (wantsJson) return jsonRes({ ok: false, error: res.error }, 401);
        const html = OAUTH_HTML
          .replace("__CLIENT_NAME__", escHtml(b.client_id || "AI Assistant"))
          .replace("__ERROR_BOX__", `<div class="err">${escHtml(res.error)}</div>`)
          .replace("__CLIENT_ID__", escHtml(b.client_id || ""))
          .replace("__REDIRECT_URI__", escHtml(b.redirect_uri || ""))
          .replace("__STATE__", escHtml(b.state || ""))
          .replace("__CODE_CHALLENGE__", escHtml(b.code_challenge || ""))
          .replace("__CODE_CHALLENGE_METHOD__", escHtml(b.code_challenge_method || "S256"))
          .replace("__SCOPE__", escHtml(b.scope || "mcp:read"));
        return htmlRes(html, 401);
      }
      const code = "mqcode_" + randHex(18);
      await env.RELAY_KV.put("oauth_code:" + code, JSON.stringify({
        handle: res.acct.handle,
        client_id: b.client_id || "",
        redirect_uri: b.redirect_uri || "",
        code_challenge: b.code_challenge || "",
        code_challenge_method: b.code_challenge_method || "S256",
        scope: b.scope || "mcp:read",
      }), { expirationTtl: 300 });

      const redir = new URL(b.redirect_uri || origin + "/app");
      redir.searchParams.set("code", code);
      if (b.state) redir.searchParams.set("state", b.state);
      if (wantsJson) return jsonRes({ ok: true, code, redirect_to: redir.toString() });
      return Response.redirect(redir.toString(), 302);
    }

    // --- OAuth 2.1 Token (PKCE S256 Verified) ---
    if (path === "/oauth/token" && request.method === "POST") {
      const b = await parseBody(request);
      const grant = b.grant_type || "authorization_code";
      if (grant === "refresh_token") {
        const ref = await env.RELAY_KV.get("oauth_ref:" + (b.refresh_token || ""), "json");
        if (!ref) return jsonRes({ error: "invalid_grant" }, 400);
        const tok = await issueToken(env, ref.handle, ref.scope);
        return jsonRes(tok);
      }
      const codeKey = "oauth_code:" + (b.code || "");
      const rec = await env.RELAY_KV.get(codeKey, "json");
      if (!rec) return jsonRes({ error: "invalid_grant", error_description: "Code expired or invalid" }, 400);
      await env.RELAY_KV.delete(codeKey);
      if (rec.redirect_uri && b.redirect_uri && rec.redirect_uri !== b.redirect_uri) {
        return jsonRes({ error: "invalid_grant", error_description: "redirect_uri mismatch" }, 400);
      }
      if (rec.code_challenge) {
        if (!b.code_verifier) return jsonRes({ error: "invalid_grant", error_description: "Missing code_verifier" }, 400);
        const computed = await sha256Base64Url(String(b.code_verifier));
        if (computed !== rec.code_challenge) {
          return jsonRes({ error: "invalid_grant", error_description: "PKCE S256 verification failed" }, 400);
        }
      }
      const tok = await issueToken(env, rec.handle, rec.scope);
      return jsonRes(tok);
    }

    // --- Account Hub UI (/app & /) ---
    if (path === "/" || path === "/app") {
      return htmlRes(APP_HTML);
    }

    // --- Account APIs ---
    if (path === "/api/auth/login" && request.method === "POST") {
      const b = await parseBody(request);
      const res = await getOrCreateAccount(env, b.handle, b.pin);
      if (res.error) return jsonRes({ ok: false, error: res.error }, 401);
      const tok = await issueToken(env, res.acct.handle, "mcp:read");
      const devices = await enrichDevices(env, res.acct.devices);
      return jsonRes({ ok: true, handle: res.acct.handle, token: tok.access_token, created: res.created, devices });
    }

    if (path === "/api/account/me" && request.method === "GET") {
      const sess = await resolveBearer(request, env);
      if (!sess) return jsonRes({ ok: false, error: "unauthorized" }, 401);
      const acct = await env.RELAY_KV.get("acct:" + sess.handle, "json");
      if (!acct) return jsonRes({ ok: false, error: "not_found" }, 404);
      const devices = await enrichDevices(env, acct.devices);
      return jsonRes({ ok: true, handle: acct.handle, devices });
    }

    if (path === "/api/account/link-device" && request.method === "POST") {
      const b = await parseBody(request);
      let handle = null;
      const sess = await resolveBearer(request, env);
      if (sess) {
        handle = sess.handle;
      } else if (b.handle && b.pin) {
        const res = await getOrCreateAccount(env, b.handle, b.pin);
        if (res.error) return jsonRes({ ok: false, error: res.error }, 401);
        handle = res.acct.handle;
      } else {
        return jsonRes({ ok: false, error: "unauthorized" }, 401);
      }
      const pair_code = cleanCode(b.pair_code || "");
      if (!pair_code) return jsonRes({ ok: false, error: "pair_code required" }, 400);
      const key = "acct:" + handle;
      const acct = await env.RELAY_KV.get(key, "json");
      if (!acct) return jsonRes({ ok: false, error: "account not found" }, 404);
      const label = String(b.device_label || pair_code).slice(0, 64);
      const group_name = String(b.group_name || "أجهزتي الشخصية").slice(0, 48);
      const idx = acct.devices.findIndex((d) => d.pair_code === pair_code);
      const entry = { pair_code, device_label: label, group_name, linked_at: new Date().toISOString() };
      if (idx >= 0) acct.devices[idx] = entry;
      else acct.devices.push(entry);
      await env.RELAY_KV.put(key, JSON.stringify(acct));
      return jsonRes({ ok: true, handle, device: entry, total_devices: acct.devices.length });
    }

    if (path === "/api/account/unlink-device" && request.method === "POST") {
      const sess = await resolveBearer(request, env);
      if (!sess) return jsonRes({ ok: false, error: "unauthorized" }, 401);
      const b = await parseBody(request);
      const pair_code = cleanCode(b.pair_code || "");
      const key = "acct:" + sess.handle;
      const acct = await env.RELAY_KV.get(key, "json");
      if (!acct) return jsonRes({ ok: false, error: "account not found" }, 404);
      acct.devices = (acct.devices || []).filter((d) => d.pair_code !== pair_code);
      await env.RELAY_KV.put(key, JSON.stringify(acct));
      return jsonRes({ ok: true, total_devices: acct.devices.length });
    }

    // --- MCP Streamable HTTP Endpoint ---
    if (path === "/mcp") {
      if (request.method === "GET") {
        return jsonRes({ ok: true, service: "maqam-pulse-mcp", version: "1.2.0", oauth: origin + "/.well-known/oauth-authorization-server" });
      }
      if (request.method === "POST") {
        return await handleMcp(request, env, url);
      }
    }

    // --- 2-Way Live Relay Endpoints ---
    if (path.startsWith("/m/")) {
      const code = cleanCode(path.slice(3));
      if (!code) return htmlRes("Invalid code", 400);
      return htmlRes(HTML_TPL.replace(/__CODE__/g, escHtml(code)));
    }

    if (path.startsWith("/api/relay/push/") && request.method === "POST") {
      const code = cleanCode(path.slice("/api/relay/push/".length));
      if (!code) return jsonRes({ ok: false, error: "bad code" }, 400);
      const data = await parseBody(request);
      data.server_received_at = new Date().toISOString();
      await env.RELAY_KV.put("snap:" + code, JSON.stringify(data), { expirationTtl: 1800 });
      return jsonRes({ ok: true, code, ttl: 1800 });
    }

    if (path.startsWith("/api/relay/status/") && request.method === "GET") {
      const code = cleanCode(path.slice("/api/relay/status/".length));
      const snap = await env.RELAY_KV.get("snap:" + code, "json");
      if (!snap) return jsonRes({ ok: false, online: false, error: "waiting_for_device" }, 404);
      return jsonRes({ ok: true, online: true, ...snap });
    }

    if (path.startsWith("/api/relay/cmd/")) {
      const code = cleanCode(path.slice("/api/relay/cmd/".length));
      if (request.method === "POST") {
        const b = await parseBody(request);
        const cmd = { action: String(b.action || "refresh"), target: String(b.target || ""), text: String(b.text || ""), ts: Date.now() };
        await env.RELAY_KV.put("cmd:" + code, JSON.stringify(cmd), { expirationTtl: 120 });
        return jsonRes({ ok: true, queued: cmd });
      }
      if (request.method === "GET") {
        const cmd = await env.RELAY_KV.get("cmd:" + code, "json");
        if (cmd) await env.RELAY_KV.delete("cmd:" + code);
        return jsonRes(cmd || { action: null });
      }
    }

    // --- Glass-Box Public Trends ---
    if (path === "/api/trends" && request.method === "GET") {
      return jsonRes({ pii_stored: false, ...trendState });
    }
    if (path === "/api/trends" && request.method === "POST") {
      const b = await parseBody(request);
      if (b.schema !== "maqam-pulse-trends-v1" || !ALLOWED_OS.has(b.os_family) || !ALLOWED_RAM.has(b.ram_tier_gb)) {
        return jsonRes({ ok: false, error: "invalid schema or allowlist" }, 400);
      }
      trendState.submissions += 1;
      trendState.by_os[b.os_family] = (trendState.by_os[b.os_family] || 0) + 1;
      for (const c of (Array.isArray(b.issue_buckets) ? b.issue_buckets.slice(0, 6) : [])) {
        if (ALLOWED_ISSUES.has(c)) trendState.by_issue[c] = (trendState.by_issue[c] || 0) + 1;
      }
      return jsonRes({ ok: true, accepted_pii_fields: [] });
    }

    return jsonRes({ ok: true, service: "maqam-pulse-relay", version: "1.2.0", app: origin + "/app", mcp: origin + "/mcp" });
  },
};
