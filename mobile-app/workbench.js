(() => {
  "use strict";
  const $ = (id) => document.getElementById(id);
  const esc = (s) => String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
  const show = (node, html) => { node.innerHTML = html; node.classList.add("show"); };
  async function api(command) {
    const response = await fetch("/api/v1", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(command)
    });
    const result = await response.json();
    if (!response.ok) throw new Error(result.error || ("HTTP " + response.status));
    return result;
  }
  const hexInput = $("hexFile"), hexOutput = $("hexOutput");
  hexInput?.addEventListener("change", async () => {
    const file = hexInput.files?.[0]; if (!file) return;
    show(hexOutput, "جارٍ إرسال محتوى الملف إلى محرك Rust…");
    try {
      const result = await api({command:"inspect_intel_hex",content:await file.text()});
      if (result.result !== "intel_hex_summary") throw new Error("استجابة غير متوقعة من المحرك");
      show(hexOutput, "<b>فحص Rust اكتمل</b><br>بايتات البيانات: "+result.data_bytes.toLocaleString()+
        "<br>أول عنوان: <code>"+(result.first_address == null ? "—" : "0x"+result.first_address.toString(16).toUpperCase())+
        "</code><br>آخر عنوان: <code>"+(result.last_address == null ? "—" : "0x"+result.last_address.toString(16).toUpperCase())+
        "</code><br>عنوان البدء: <code>"+(result.start_address == null ? "—" : "0x"+result.start_address.toString(16).toUpperCase())+"</code>");
    } catch(e) { show(hexOutput, "<b style='color:var(--red)'>فشل فحص المحرك</b><br>"+esc(e.message)); }
  });
  $("runDiff")?.addEventListener("click", async () => {
    const a=$("binA").files?.[0], b=$("binB").files?.[0], out=$("diffOutput");
    if(!a||!b){show(out,"اختر الملفين أولاً.");return;}
    if(a.size>4*1024*1024||b.size>4*1024*1024||a.size+b.size>8*1024*1024){show(out,"الحد الأقصى 4 MiB لكل ملف و8 MiB للمجموع.");return;}
    show(out,"جارٍ إرسال الملفين إلى محرك Rust…");
    try {
      const [ab,bb]=await Promise.all([a.arrayBuffer(),b.arrayBuffer()]);
      const hex = bytes => [...new Uint8Array(bytes)].map(v=>v.toString(16).padStart(2,"0")).join("");
      const result=await api({command:"compare_binary_hex",before_hex:hex(ab),after_hex:hex(bb)});
      show(out,"<b>"+(result.differing_bytes===0?"لا توجد اختلافات":"تم العثور على اختلافات")+"</b><br>حجم A: "+result.before_bytes+
        " bytes<br>حجم B: "+result.after_bytes+" bytes<br>البايتات المختلفة: "+result.differing_bytes+
        "<br>مناطق الاختلاف: "+result.changed_regions.length+
        (result.changed_regions.length?"<br>أول منطقة تبدأ عند <code>0x"+result.changed_regions[0].start.toString(16).toUpperCase()+"</code>":""));
    } catch(e){show(out,"تعذر إكمال المقارنة عبر المحرك: "+esc(e.message));}
  });
  $("decodeDtcs")?.addEventListener("click", async () => {
    const out=$("dtcOutput"), data=$("dtcBytes")?.value?.trim();
    if(!data){show(out,"أدخل بايتات DTC بالصيغة الست عشرية.");return;}
    try{
      const result=await api({command:"decode_obd_trouble_codes",data_hex:data});
      show(out,result.codes.length?"<b>الأكواد المستخرجة من محرك Rust</b><br>"+result.codes.map(esc).join(" · "):"لم تُكتشف أكواد أعطال في البيانات المدخلة.");
    }catch(e){show(out,"تعذر فك الترميز: "+esc(e.message));}
  });
  $("decodePid")?.addEventListener("click", async () => {
    const out=$("pidOutput"), pid=Number.parseInt($("pidSelect")?.value||"",16), data=$("pidBytes")?.value?.trim();
    if(!data){show(out,"أدخل بايتات PID بالصيغة الست عشرية.");return;}
    try{
      const result=await api({command:"decode_obd_pid",pid,data_hex:data});
      show(out,"<b>"+esc(result.name)+"</b><br><code>"+result.value+" "+esc(result.unit)+"</code>");
    }catch(e){show(out,"تعذر فك الترميز: "+esc(e.message));}
  });
  api({command:"get_status"}).then(result=>{
    const node=$("engineStatus");
    if(node) node.textContent="محرك Rust متصل · API "+result.api_version+" · "+result.mode;
  }).catch(()=>{
    const node=$("engineStatus");
    if(node) node.textContent="محرك Rust غير متصل — شغّل تطبيق OAE Platform المحلي.";
  });
})();