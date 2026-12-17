pub const I18N_JSON: &str = r#"{"en": {"title": "Oral Health Diary", "subtitle": "A diary per tooth: symptoms, intensity and evolution over time — so you and your dentist see the story, not just today.", "heroTitle": "Numbered dental map (FDI)", "heroText": "Tap a tooth. Demo heat: tooth 36 reached intensity 7 — that is a 'see a dentist' story, not a wait-and-see one.", "legUpper": "Upper arch 18–28", "legLower": "Lower arch 48–38", "selected": "Selected tooth", "intensity": "intensity", "stat1": "Entries", "stat2": "Teeth tracked", "stat3": "Max intensity", "stat4": "Teeth worsening", "tryTitle": "Analyze your diary", "tryText": "Paste entries as JSON: date, tooth (FDI 11–48), symptom, intensity 0–10.", "analyze": "Analyze diary", "runDemo": "Run demo", "result": "Result", "disclaimer": "Not medical advice. Pain ≥7, swelling, fever, trauma or bleeding that does not stop: see a dentist promptly.", "footer": "ARA 1147 · Local & private · 127.0.0.1:11470 · No account, no telemetry, no cloud."}, "pt": {"title": "Diário de Saúde Bucal", "subtitle": "Um diário por dente: sintomas, intensidade e evolução ao longo do tempo — para você e seu dentista verem a história, não só o hoje.", "heroTitle": "Mapa dental numerado (FDI)", "heroText": "Toque em um dente. Calor da demo: o dente 36 chegou à intensidade 7 — isso é história de 'procure um dentista', não de esperar.", "legUpper": "Arcada superior 18–28", "legLower": "Arcada inferior 48–38", "selected": "Dente selecionado", "intensity": "intensidade", "stat1": "Registros", "stat2": "Dentes acompanhados", "stat3": "Intensidade máxima", "stat4": "Dentes piorando", "tryTitle": "Analise seu diário", "tryText": "Cole registros em JSON: date, tooth (FDI 11–48), symptom, intensity 0–10.", "analyze": "Analisar diário", "runDemo": "Rodar demo", "result": "Resultado", "disclaimer": "Não é aconselhamento médico. Dor ≥7, inchaço, febre, trauma ou sangramento que não para: procure um dentista prontamente.", "footer": "ARA 1147 · Local e privado · 127.0.0.1:11470 · Sem conta, sem telemetria, sem nuvem."}, "es": {"title": "Diario de Salud Bucal", "subtitle": "Un diario por diente: síntomas, intensidad y evolución en el tiempo — para que tú y tu dentista vean la historia, no solo el hoy.", "heroTitle": "Mapa dental numerado (FDI)", "heroText": "Toca un diente. Calor de la demo: el diente 36 llegó a intensidad 7 — eso es historia de 'acude a un dentista', no de esperar.", "legUpper": "Arcada superior 18–28", "legLower": "Arcada inferior 48–38", "selected": "Diente seleccionado", "intensity": "intensidad", "stat1": "Registros", "stat2": "Dientes seguidos", "stat3": "Intensidad máxima", "stat4": "Dientes empeorando", "tryTitle": "Analiza tu diario", "tryText": "Pega registros en JSON: date, tooth (FDI 11–48), symptom, intensity 0–10.", "analyze": "Analizar diario", "runDemo": "Ejecutar demo", "result": "Resultado", "disclaimer": "No es consejo médico. Dolor ≥7, hinchazón, fiebre, trauma o sangrado que no se detiene: acude pronto a un dentista.", "footer": "ARA 1147 · Local y privado · 127.0.0.1:11470 · Sin cuenta, sin telemetría, sin nube."}}"#;
pub fn pagina() -> &'static str { r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1147 · Oral Health Diary</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,'Segoe UI',sans-serif;background:radial-gradient(900px 500px at 15% -10%,#2b1b4d,#0d0a1f 60%);color:#eef6f5;min-height:100vh}
.wrap{max-width:1120px;margin:0 auto;padding:22px 18px 40px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:flex-start;justify-content:space-between}
h1{font-size:clamp(28px,5vw,46px);margin:4px 0;line-height:1.05}h1 .n{color:#a78bfa}
.sub{color:#b9cdc9;max-width:640px;line-height:1.5;margin:6px 0}
.langs{display:flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);padding:5px;border-radius:999px;backdrop-filter:blur(8px)}
.langs button{border:0;background:transparent;color:#cfe3df;padding:7px 14px;border-radius:999px;cursor:pointer;font-weight:700}
.langs button.on{background:#a78bfa;color:#06231f}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:16px;margin-top:18px}
.card{background:linear-gradient(160deg,rgba(255,255,255,.09),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.13);border-radius:22px;padding:20px;box-shadow:0 18px 40px rgba(0,0,0,.35)}
.big{font-size:44px;font-weight:800;color:#a78bfa;line-height:1}
.lbl{color:#a9c2bd;font-size:13px;text-transform:uppercase;letter-spacing:.08em;margin-top:6px}
button.act{background:linear-gradient(90deg,#a78bfa,#f472b6);color:#052723;border:0;border-radius:999px;padding:12px 22px;font-weight:800;cursor:pointer;font-size:15px}
button.ghost{background:rgba(255,255,255,.08);color:#eef6f5;border:1px solid rgba(255,255,255,.2);border-radius:999px;padding:11px 18px;font-weight:700;cursor:pointer}
textarea{width:100%;min-height:170px;background:rgba(0,0,0,.35);color:#dff3ef;border:1px solid rgba(255,255,255,.18);border-radius:14px;padding:12px;font-family:ui-monospace,monospace;font-size:13px}
pre{white-space:pre-wrap;word-break:break-word;background:rgba(0,0,0,.35);border-radius:14px;padding:14px;font-size:13px;max-height:380px;overflow:auto}
.warn{border-left:4px solid #ffb454;background:rgba(255,180,84,.1);padding:12px 16px;border-radius:12px;line-height:1.5}
.pill{display:inline-block;padding:5px 12px;border-radius:999px;background:rgba(255,255,255,.09);border:1px solid rgba(255,255,255,.16);margin:3px;font-size:13px}
footer{color:#8fa8a3;font-size:13px;margin-top:26px;line-height:1.6}
.mapwrap{margin-top:18px}.arches{display:grid;gap:12px}
.archrow{display:grid;grid-template-columns:repeat(16,1fr);gap:6px}
@media(max-width:760px){.archrow{grid-template-columns:repeat(8,1fr)}}
.tbtn{border:1px solid rgba(167,139,250,.4);background:rgba(255,255,255,.06);color:#efeaff;border-radius:12px 12px 16px 16px;padding:12px 2px;font-weight:800;cursor:pointer}
.tbtn.hot{background:linear-gradient(#f472b6,#a78bfa);color:#1d0b33}
.tbtn.sel{outline:3px solid #a78bfa}
.legend{display:flex;flex-wrap:wrap;gap:8px;margin-top:12px}
</style></head><body><div class="wrap">
<header><div><div class="pill">ARA 1147 · 11xx · 127.0.0.1:11470</div>
<h1><span class="n">1147</span> <span data-i="title"></span></h1>
<p class="sub" data-i="subtitle"></p></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<section class="card mapwrap"><h2 data-i="heroTitle"></h2><p class="sub" data-i="heroText"></p>
<div class="arches" id="arches"></div>
<div class="legend"><span class="pill" data-i="legUpper"></span><span class="pill" data-i="legLower"></span><span class="pill" id="selTooth"></span></div></section>
<section class="grid">
<div class="card"><div class="big" id="s1">—</div><div class="lbl" data-i="stat1"></div></div>
<div class="card"><div class="big" id="s2">—</div><div class="lbl" data-i="stat2"></div></div>
<div class="card"><div class="big" id="s3">—</div><div class="lbl" data-i="stat3"></div></div>
<div class="card"><div class="big" id="s4">—</div><div class="lbl" data-i="stat4"></div></div>
</section>
<section class="grid" style="grid-template-columns:repeat(auto-fit,minmax(300px,1fr))">
<div class="card"><h2 data-i="tryTitle"></h2><p class="sub" data-i="tryText"></p>
<textarea id="input" aria-label="JSON"></textarea>
<p><button class="act" id="run" data-i="analyze"></button> <button class="ghost" id="demoBtn" data-i="runDemo"></button></p></div>
<div class="card"><h2 data-i="result"></h2><pre id="out">…</pre></div>
</section>
<p class="warn" data-i="disclaimer"></p>
<footer data-i="footer"></footer>
</div>
<script>
const I18N={"en": {"title": "Oral Health Diary", "subtitle": "A diary per tooth: symptoms, intensity and evolution over time — so you and your dentist see the story, not just today.", "heroTitle": "Numbered dental map (FDI)", "heroText": "Tap a tooth. Demo heat: tooth 36 reached intensity 7 — that is a 'see a dentist' story, not a wait-and-see one.", "legUpper": "Upper arch 18–28", "legLower": "Lower arch 48–38", "selected": "Selected tooth", "intensity": "intensity", "stat1": "Entries", "stat2": "Teeth tracked", "stat3": "Max intensity", "stat4": "Teeth worsening", "tryTitle": "Analyze your diary", "tryText": "Paste entries as JSON: date, tooth (FDI 11–48), symptom, intensity 0–10.", "analyze": "Analyze diary", "runDemo": "Run demo", "result": "Result", "disclaimer": "Not medical advice. Pain ≥7, swelling, fever, trauma or bleeding that does not stop: see a dentist promptly.", "footer": "ARA 1147 · Local & private · 127.0.0.1:11470 · No account, no telemetry, no cloud."}, "pt": {"title": "Diário de Saúde Bucal", "subtitle": "Um diário por dente: sintomas, intensidade e evolução ao longo do tempo — para você e seu dentista verem a história, não só o hoje.", "heroTitle": "Mapa dental numerado (FDI)", "heroText": "Toque em um dente. Calor da demo: o dente 36 chegou à intensidade 7 — isso é história de 'procure um dentista', não de esperar.", "legUpper": "Arcada superior 18–28", "legLower": "Arcada inferior 48–38", "selected": "Dente selecionado", "intensity": "intensidade", "stat1": "Registros", "stat2": "Dentes acompanhados", "stat3": "Intensidade máxima", "stat4": "Dentes piorando", "tryTitle": "Analise seu diário", "tryText": "Cole registros em JSON: date, tooth (FDI 11–48), symptom, intensity 0–10.", "analyze": "Analisar diário", "runDemo": "Rodar demo", "result": "Resultado", "disclaimer": "Não é aconselhamento médico. Dor ≥7, inchaço, febre, trauma ou sangramento que não para: procure um dentista prontamente.", "footer": "ARA 1147 · Local e privado · 127.0.0.1:11470 · Sem conta, sem telemetria, sem nuvem."}, "es": {"title": "Diario de Salud Bucal", "subtitle": "Un diario por diente: síntomas, intensidad y evolución en el tiempo — para que tú y tu dentista vean la historia, no solo el hoy.", "heroTitle": "Mapa dental numerado (FDI)", "heroText": "Toca un diente. Calor de la demo: el diente 36 llegó a intensidad 7 — eso es historia de 'acude a un dentista', no de esperar.", "legUpper": "Arcada superior 18–28", "legLower": "Arcada inferior 48–38", "selected": "Diente seleccionado", "intensity": "intensidad", "stat1": "Registros", "stat2": "Dientes seguidos", "stat3": "Intensidad máxima", "stat4": "Dientes empeorando", "tryTitle": "Analiza tu diario", "tryText": "Pega registros en JSON: date, tooth (FDI 11–48), symptom, intensity 0–10.", "analyze": "Analizar diario", "runDemo": "Ejecutar demo", "result": "Resultado", "disclaimer": "No es consejo médico. Dolor ≥7, hinchazón, fiebre, trauma o sangrado que no se detiene: acude pronto a un dentista.", "footer": "ARA 1147 · Local y privado · 127.0.0.1:11470 · Sin cuenta, sin telemetría, sin nube."}};
const EXAMPLE={
  "entries": [
    {
      "date": "2026-12-10",
      "tooth": 36,
      "symptom": "sensitivity",
      "intensity": 4
    },
    {
      "date": "2026-12-12",
      "tooth": 36,
      "symptom": "sensitivity",
      "intensity": 5
    },
    {
      "date": "2026-12-14",
      "tooth": 36,
      "symptom": "pain",
      "intensity": 6
    },
    {
      "date": "2026-12-11",
      "tooth": 11,
      "symptom": "bleeding",
      "intensity": 2
    },
    {
      "date": "2026-12-15",
      "tooth": 11,
      "symptom": "bleeding",
      "intensity": 1
    },
    {
      "date": "2026-12-13",
      "tooth": 46,
      "symptom": "sensitivity",
      "intensity": 3
    },
    {
      "date": "2026-12-16",
      "tooth": 46,
      "symptom": "sensitivity",
      "intensity": 2
    },
    {
      "date": "2026-12-17",
      "tooth": 36,
      "symptom": "pain",
      "intensity": 7
    }
  ]
};
let lang=localStorage.getItem("ara1147-lang")||"en";
if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k}
function apply(){
 document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i]").forEach(e=>e.textContent=t(e.dataset.i));
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(window.onLang)window.onLang();
}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1147-lang",lang);apply();});
document.getElementById("input").value=JSON.stringify(EXAMPLE,null,2);
async function show(url,opts){
 const r=await fetch(url,opts);const d=await r.json();
 document.getElementById("out").textContent=JSON.stringify(d,null,2);
 const s=d.summary||d;
 ["s1","s2","s3","s4"].forEach((id,i)=>{const v=s["stat"+(i+1)];if(v!==undefined)document.getElementById(id).textContent=v;});
 return d;
}
document.getElementById("run").onclick=()=>show("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
document.getElementById("demoBtn").onclick=()=>show("/api/demo");
const upper=[18,17,16,15,14,13,12,11,21,22,23,24,25,26,27,28];
const lower=[48,47,46,45,44,43,42,41,31,32,33,34,35,36,37,38];
const hot={36:7,11:2,46:3};let sel=36;
const arches=document.getElementById("arches");
[upper,lower].forEach(row=>{const d=document.createElement("div");d.className="archrow";
 row.forEach(n=>{const b=document.createElement("button");b.className="tbtn"+(hot[n]>=6?" hot":"");b.textContent=n;b.dataset.tooth=n;
  b.onclick=()=>{sel=n;paintMap()};d.appendChild(b)});arches.appendChild(d)});
function paintMap(){document.querySelectorAll(".tbtn").forEach(b=>b.classList.toggle("sel",+b.dataset.tooth===sel));
 document.getElementById("selTooth").textContent=t("selected")+" "+sel+(hot[sel]?" · "+t("intensity")+" "+hot[sel]+"/10":"");}
window.onLang=paintMap;
apply();show("/api/demo");
</script></body></html>
"# }
