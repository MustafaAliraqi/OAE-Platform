const $ = (id) => document.getElementById(id);
const tools = [
  ["about", "حول المنصة"],
  ["simulate_vin", "محاكي ECU"],
  ["safety_check", "سياسة الأمان"],
  ["validate_profile", "فحص ملف سيارة", ["ملف JSON"]],
  ["validate_plugin", "فحص ملف إضافة", ["ملف JSON"]],
  ["inspect_hex", "فحص Intel HEX", ["ملف HEX"]],
  ["diff_bin", "مقارنة ملفين", ["الملف الأصلي", "الملف الجديد"]],
];
let current;

function select([id, name, files = []], button) {
  current = { id, files };
  document.querySelectorAll("nav button").forEach((b) => b.setAttribute("aria-current", b === button));
  $("title").textContent = name;
  $("out").textContent = "";
  $("inputs").replaceChildren(...files.map((text) => {
    const label = document.createElement("label");
    const input = document.createElement("input");
    input.type = "file";
    label.append(text + " ", input);
    return label;
  }));
}

$("run").onclick = async () => {
  const out = $("out");
  const { id } = current;
  try {
    const files = [...document.querySelectorAll("#inputs input")].map((i) => i.files[0]);
    if (files.some((f) => !f)) throw "اختر الملف أولاً";
    if (files.some((f) => f.size > 4 * 1024 * 1024)) throw "الحد الأقصى للملف 4 MiB";
    let args = {};
    if (id === "diff_bin") {
      const [before, after] = await Promise.all(files.map(async (f) => Array.from(new Uint8Array(await f.arrayBuffer()))));
      args = { before, after };
    } else if (files.length) {
      args = { text: await files[0].text() };
    }
    const result = await window.__TAURI__.core.invoke(id, args);
    if (current.id === id) out.textContent = result;
  } catch (e) {
    if (current.id === id) out.textContent = "خطأ: " + e;
  }
};

tools.forEach((tool, index) => {
  const button = document.createElement("button");
  button.textContent = tool[1];
  button.onclick = () => select(tool, button);
  $("nav").append(button);
  if (index === 0) select(tool, button);
});
