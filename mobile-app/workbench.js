(() => {
  "use strict";
  const $ = (id) => document.getElementById(id);
  const esc = (s) => String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
  const show = (node, html) => { node.innerHTML = html; node.classList.add("show"); };
  async function api(command) {
    const payload = JSON.stringify(command);
    const nativeInvoke = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
    if (typeof nativeInvoke === "function") {
      const raw = await nativeInvoke("dispatch_api", { input: payload });
      return typeof raw === "string" ? JSON.parse(raw) : raw;
    }
    const response = await fetch("/api/v1", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: payload
    });
    const result = await response.json();
    if (!response.ok) throw new Error(result.error || ("HTTP " + response.status));
    return result;
  }
  window.oaeApi = api;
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
        "<br>مناطق الاختلاف المعروضة: "+result.changed_regions.length+
        (result.truncated_regions?" (القائمة مختصرة لحماية الذاكرة؛ عدد البايتات المختلفة يشمل الملف كاملاً)":"")+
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

  const dbcSelect = $("dbcDatabase");
  if (dbcSelect) {
    api({command:"list_can_databases"}).then(result => {
      if (result.result !== "can_database_catalog") throw new Error("استجابة فهرس DBC غير متوقعة");
      dbcSelect.innerHTML = '<option value="">اختر قاعدة DBC</option>' + result.databases.map(db =>
        '<option value="' + esc(db.id) + '">' + esc(db.filename) + '</option>'
      ).join("");
      dbcSelect.dataset.loaded = "true";
    }).catch(error => { dbcSelect.innerHTML = '<option value="">تعذر تحميل فهرس DBC: ' + esc(error.message) + '</option>'; });
  }
  $("decodeCanFrame")?.addEventListener("click", async () => {
    const out=$("dbcOutput"), database_id=$("dbcDatabase")?.value;
    const rawId=$("dbcFrameId")?.value?.trim(), data_hex=$("dbcFrameData")?.value?.trim();
    if(!database_id || !rawId || !data_hex){show(out,"اختر قاعدة DBC وأدخل CAN ID والبايتات.");return;}
    const frame_id=/^0x[0-9a-f]+$/i.test(rawId)?Number.parseInt(rawId,16):Number.parseInt(rawId,10);
    if(!Number.isSafeInteger(frame_id)||frame_id<0||frame_id>0xffffffff){show(out,"رقم CAN ID غير صالح.");return;}
    show(out,"جارٍ تحليل تعريف DBC وفك الإشارات داخل محرك Rust…");
    try {
      const result=await api({command:"decode_can_frame",database_id,frame_id,data_hex});
      if(result.result!=="can_frame_decoded") throw new Error("استجابة غير متوقعة من محرك DBC");
      const frame=result.frame;
      const rows=frame.signals.map(signal =>
        '<div style="padding:9px 0;border-bottom:1px solid #263750"><b>'+esc(signal.name)+'</b><br><code>'+signal.physical+' '+esc(signal.unit)+'</code><small style="display:block;color:var(--muted)">Raw: '+signal.raw+' · Range: '+signal.minimum+' … '+signal.maximum+(signal.value_description?' · '+esc(signal.value_description):'')+'</small></div>'
      ).join("");
      show(out,'<b>'+esc(frame.message_name)+'</b><br>Database: <code>'+esc(frame.database)+'</code><br>CAN ID: <code>0x'+frame.message_id.toString(16).toUpperCase()+'</code> · '+frame.actual_length+' bytes<br><br>'+ (rows||"لا توجد إشارات فعالة في هذا الإطار."));
    } catch(e) { show(out,"فشل فك إطار CAN: "+esc(e.message)); }
  });

  const vehicleSearch = $("vehicleCatalogSearch");
  const vehicleStatus = $("vehicleCatalogStatus");
  const vehicleResults = $("vehicleCatalogResults");
  if (vehicleSearch && vehicleStatus && vehicleResults) {
    fetch("./assets/opendbc-vehicle-catalog.json")
      .then(response => {
        if (!response.ok) throw new Error("HTTP " + response.status);
        return response.json();
      })
      .then(catalog => {
        if (catalog.schema_version !== 1 || catalog.source?.repository !== "commaai/opendbc" || !Array.isArray(catalog.entries)) {
          throw new Error("صيغة فهرس المركبات غير متوقعة");
        }
        const entries = catalog.entries;
        const renderVehicleCatalog = () => {
          const query = vehicleSearch.value.trim().toLocaleLowerCase();
          const matches = entries.filter(entry => entry.label.toLocaleLowerCase().includes(query));
          const shown = matches.slice(0, 30);
          vehicleStatus.textContent = matches.length
            ? `مطابقات: ${matches.length.toLocaleString()} · المعروض: ${shown.length.toLocaleString()} · OpenDBC ${catalog.source.commit.slice(0, 8)}`
            : "لا توجد تسميات مطابقة في فهرس OpenDBC.";
          vehicleResults.replaceChildren(...shown.map(entry => {
            const card = document.createElement("div");
            card.className = "feature";
            const title = document.createElement("b");
            title.textContent = entry.label;
            const detail = document.createElement("p");
            detail.textContent = "تسمية مصدرية فقط — لا تثبت توافق OAE. المصدر: " + entry.source_path;
            card.append(title, detail);
            return card;
          }));
        };
        vehicleSearch.addEventListener("input", renderVehicleCatalog);
        renderVehicleCatalog();
      })
      .catch(error => {
        vehicleStatus.textContent = "تعذر تحميل فهرس المركبات: " + error.message;
      });
  }

  const canAdapterSelect=$("canAdapterSelect");
  async function refreshCanAdapters(){
    const out=$("canCaptureOutput");
    show(out,"جارٍ البحث عن واجهات Linux SocketCAN…");
    try{
      const result=await api({command:"list_can_adapters"});
      if(result.result!=="can_adapter_catalog")throw new Error("استجابة غير متوقعة");
      const devices=result.devices||[];
      canAdapterSelect.innerHTML='<option value="">اختر واجهة CAN</option>'+devices.map(device=>
        '<option value="'+esc(device.id)+'">'+esc(device.id)+' — '+esc(device.model||"SocketCAN")+'</option>'
      ).join("");
      show(out,devices.length?"تم العثور على "+devices.length+" واجهة. اضبط bitrate في Linux قبل الالتقاط.":"لا توجد واجهات SocketCAN ظاهرة. هذه الوظيفة تعمل على Linux فقط.");
    }catch(e){show(out,"فشل اكتشاف واجهات CAN: "+esc(e.message));}
  }
  $("refreshCanAdapters")?.addEventListener("click",refreshCanAdapters);
  $("captureCanFrame")?.addEventListener("click",async()=>{
    const interface_name=canAdapterSelect?.value;
    const nominal_bitrate=Number.parseInt($("canBitrate")?.value||"500000",10);
    const out=$("canCaptureOutput");
    if(!interface_name){show(out,"اكتشف واختر واجهة CAN أولاً.");return;}
    show(out,"بانتظار إطار CAN واحد بوضع استقبال فقط…");
    try{
      const result=await api({command:"read_can_frame",interface_name,nominal_bitrate,timeout_ms:5000});
      if(result.result!=="can_frame_read")throw new Error("استجابة غير متوقعة");
      const frame=result.frame;
      const hex=frame.data.map(b=>b.toString(16).padStart(2,"0").toUpperCase()).join("");
      $("dbcFrameId").value="0x"+frame.id.toString(16).toUpperCase();
      $("dbcFrameData").value=hex;
      show(out,"تم التقاط إطار "+(frame.format==="extended"?"Extended":"Standard")+" CAN ID 0x"+frame.id.toString(16).toUpperCase()+" · "+frame.data.length+" bytes. جارٍ فك الإشارات إذا اخترت قاعدة DBC.");
      if($("dbcDatabase")?.value)$("decodeCanFrame")?.click();
    }catch(e){show(out,"فشل التقاط CAN: "+esc(e.message));}
  });
  const obdAdapterSelect = $("obdAdapterSelect");
  async function refreshObdAdapters() {
    const output=$("livePidOutput");
    show(output,"جارٍ فحص منافذ Serial وUSB…");
    try {
      const result=await api({command:"list_obd_adapters"});
      if(result.result!=="obd_adapter_catalog") throw new Error("استجابة غير متوقعة");
      const devices=result.devices||[];
      obdAdapterSelect.innerHTML='<option value="">اختر محول OBD</option>'+devices.map(device=>
        '<option value="'+esc(device.id)+'">'+esc(device.model||"Serial OBD adapter")+' — '+esc(device.id)+'</option>'
      ).join("");
      show(output,devices.length?"تم اكتشاف "+devices.length+" منفذ. اسم المحول لا يثبت توافقه حتى ينجح الاتصال.":"لم يتم العثور على منافذ تسلسلية.");
    } catch(e) { show(output,"فشل اكتشاف المحولات: "+esc(e.message)); }
  }
  $("refreshObdAdapters")?.addEventListener("click",refreshObdAdapters);
  $("readLivePid")?.addEventListener("click",async()=>{
    const port_name=obdAdapterSelect?.value;
    const pid=Number.parseInt($("pidSelect")?.value||"",16);
    const baud_rate=Number.parseInt($("obdBaudRate")?.value||"38400",10);
    const output=$("livePidOutput");
    if(!port_name){show(output,"اختر منفذ ELM327 أولاً.");return;}
    if(!Number.isInteger(pid)){show(output,"اختر PID قياسياً صالحاً.");return;}
    show(output,"جارٍ تهيئة ELM327 وإرسال طلب OBD-II…");
    try{
      const result=await api({command:"read_obd_pid",port_name,baud_rate,pid,timeout_ms:8000});
      if(result.result!=="obd_pid_read")throw new Error("استجابة غير متوقعة");
      const raw=result.raw_data.map(b=>b.toString(16).padStart(2,"0").toUpperCase()).join(" ");
      const extra=(result.obdb_signals||[]).map(signal=>'<div style="padding:7px 0;border-top:1px solid #263750"><b>'+esc(signal.name)+'</b><br>'+(signal.mapped_value?esc(signal.mapped_value):signal.value===null?'قيمة غير صالحة':signal.value+' '+esc(signal.unit||''))+(signal.description?'<small style="display:block;color:var(--muted)">'+esc(signal.description)+'</small>':'')+'</div>').join("");
      show(output,"<b>PID 0x"+result.pid.toString(16).toUpperCase()+"</b><br>"+(result.value===null?"تم الاستلام دون decoder مدمج لهذا PID.":result.value+" "+esc(result.unit||""))+"<br><small>Raw: <code>"+esc(raw)+"</code></small>"+(extra?"<br><b>OBDb signals</b>"+extra:""));
    }catch(e){show(output,"فشل الاتصال/القراءة: "+esc(e.message));}
  });
  api({command:"get_knowledge_status"}).then(result=>{
    const node=$("knowledgeStatus");
    if(node && result.result==="knowledge_status"){
      node.textContent="Schema v"+result.schema_version+" · "+result.table_count+" tables · "+result.source_artifact_count+" source records · "+result.evidence_event_count+" evidence events";
    }
  }).catch(error=>{const node=$("knowledgeStatus");if(node)node.textContent="قاعدة المعرفة غير متاحة: "+error.message;});
  api({command:"get_status"}).then(result=>{
    const node=$("engineStatus");
    if(node) node.textContent="محرك Rust متصل · API "+result.api_version+" · "+result.mode;
  }).catch(()=>{
    const node=$("engineStatus");
    if(node) node.textContent="محرك Rust غير متصل — شغّل تطبيق OAE Platform المحلي.";
  });
})();