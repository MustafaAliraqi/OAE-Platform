(() => {
  "use strict";
  const $ = (id) => document.getElementById(id);
  const show = (node, html) => { node.innerHTML = html; node.classList.add("show"); };
  const esc = (s) => String(s).replace(/[&<>"']/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
  const hexInput = $("hexFile"), hexOutput = $("hexOutput");
  hexInput?.addEventListener("change", async () => {
    const file = hexInput.files?.[0]; if (!file) return;
    show(hexOutput, "جارٍ فحص الملف محلياً…");
    try {
      const text = await file.text();
      const lines = text.replace(/^\uFEFF/, "").split(/\r?\n/).filter(x => x.trim().length);
      let bytes = 0, records = 0, eof = false, base = 0, min = Infinity, max = -1;
      const occupied = new Map(), types = new Map();
      for (let i=0;i<lines.length;i++) {
        const line=lines[i].trim();
        if (!line.startsWith(":") || (line.length-1)%2 || line.length<11) throw Error("السطر "+(i+1)+": صيغة سجل غير صحيحة");
        const raw=line.slice(1); if (!/^[0-9a-fA-F]+$/.test(raw)) throw Error("السطر "+(i+1)+": يحتوي محارف غير hex");
        const arr=raw.match(/../g).map(x=>parseInt(x,16)), len=arr[0], addr=(arr[1]<<8)|arr[2], type=arr[3];
        if (arr.length!==len+5) throw Error("السطر "+(i+1)+": طول البيانات لا يطابق Byte Count");
        if ((arr.reduce((a,b)=>a+b,0)&255)!==0) throw Error("السطر "+(i+1)+": checksum غير صحيح");
        if (eof) throw Error("السطر "+(i+1)+": توجد بيانات بعد سجل EOF");
        records++; types.set(type,(types.get(type)||0)+1);
        if ([2,3,4,5].includes(type) && addr!==0) throw Error("السطر "+(i+1)+": عنوان سجل التحكم يجب أن يكون صفراً");
        if (type===0) {
          for(let j=0;j<len;j++){const a=base+addr+j,v=arr[4+j]; if(occupied.has(a)&&occupied.get(a)!==v) throw Error("السطر "+(i+1)+": تداخل بعناوين متعارضة"); occupied.set(a,v);}
          if(len){bytes+=len;min=Math.min(min,base+addr);max=Math.max(max,base+addr+len-1);}
        } else if(type===1){if(len!==0||addr!==0)throw Error("سجل EOF غير صالح");eof=true;}
        else if(type===2){if(len!==2)throw Error("سجل Extended Segment Address يجب أن يحمل بايتين");base=((arr[4]<<8)|arr[5])<<4;}
        else if(type===4){if(len!==2)throw Error("سجل Extended Linear Address يجب أن يحمل بايتين");base=((arr[4]<<8)|arr[5])<<16;}
        else if(type===3||type===5){if(len!==4)throw Error("سجل Start Address يجب أن يحمل أربعة بايتات");}
        else throw Error("نوع سجل غير مدعوم: "+type);
      }
      if(!eof) throw Error("سجل EOF مفقود");
      const ranges=occupied.size?("0x"+min.toString(16).toUpperCase()+" – 0x"+max.toString(16).toUpperCase()):"لا توجد بيانات";
      show(hexOutput,"<b>النتيجة: الملف سليم بنيوياً</b><br>السجلات: "+records+"<br>بايتات البيانات: "+bytes+"<br>العناوين: <code>"+ranges+"</code><br>أنواع السجلات: "+[...types].map(([k,v])=>k.toString(16).padStart(2,"0").toUpperCase()+": "+v).join(" · "));
    } catch(e) { show(hexOutput,"<b style='color:var(--red)'>فشل الفحص</b><br>"+esc(e.message)); }
  });
  $("runDiff")?.addEventListener("click", async () => {
    const a=$("binA").files?.[0], b=$("binB").files?.[0], out=$("diffOutput");
    if(!a||!b){show(out,"اختر الملفين أولاً.");return;}
    if(a.size+b.size>128*1024*1024){show(out,"الحد الأقصى لمجموع الملفين هو 128 MiB لتجنب استهلاك الذاكرة.");return;}
    show(out,"جارٍ قراءة الملفين وحساب SHA-256…");
    try{
      const [ab,bb]=await Promise.all([a.arrayBuffer(),b.arrayBuffer()]);
      const x=new Uint8Array(ab),y=new Uint8Array(bb),n=Math.min(x.length,y.length);
      let different=0;const first=[];
      for(let i=0;i<n;i++)if(x[i]!==y[i]){different++;if(first.length<12)first.push("0x"+i.toString(16).toUpperCase().padStart(8,"0"));}
      const extra=Math.abs(x.length-y.length), [ha,hb]=await Promise.all([crypto.subtle.digest("SHA-256",ab),crypto.subtle.digest("SHA-256",bb)]);
      const hash=h=>[...new Uint8Array(h)].map(v=>v.toString(16).padStart(2,"0")).join("");
      show(out,"<b>"+(different===0&&extra===0?"الملفان متطابقان":"تم العثور على اختلافات")+"</b><br>الحجم الأول: "+x.length.toLocaleString()+" bytes<br>الحجم الثاني: "+y.length.toLocaleString()+" bytes<br>بايتات مختلفة ضمن الحجم المشترك: "+different.toLocaleString()+"<br>فرق الطول: "+extra.toLocaleString()+" bytes<br>أول المواقع: <code>"+(first.join(", ")||"لا يوجد")+"</code><br>SHA-256 A: <code>"+hash(ha)+"</code><br>SHA-256 B: <code>"+hash(hb)+"</code>");
    }catch(e){show(out,"تعذر إكمال المقارنة: "+esc(e.message));}
  });
})();