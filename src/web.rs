pub const PAGE: &str = r#"<!doctype html>
<html lang="en">
<head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1351 — Dance Guide</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 500px at 15% -10%,#f472b633,transparent),radial-gradient(800px 500px at 100% 110%,#fbbf242e,transparent),#1a0a12;color:#f5f2ff;min-height:100vh}
.wrap{max-width:1180px;margin:0 auto;padding:22px 18px 44px}
.top{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.18);border-radius:999px;padding:10px 18px;font-weight:700;backdrop-filter:blur(10px)}
.langs{display:flex;gap:8px;flex-wrap:wrap}.langs button{border:1px solid rgba(255,255,255,.25);background:rgba(255,255,255,.07);color:#fff;border-radius:999px;padding:9px 16px;font-weight:800;cursor:pointer}
.langs button.on{background:#f472b6;color:#14101c;border-color:transparent}
h1{font-size:clamp(30px,5vw,52px);margin:26px 0 6px;line-height:1.05}.sub{color:#cfc8e8;font-size:18px;max-width:760px}
.grid{display:grid;grid-template-columns:minmax(0,1.35fr) minmax(0,1fr);gap:18px;margin-top:24px}
@media(max-width:820px){.grid{grid-template-columns:minmax(0,1fr)}}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.16);border-radius:26px;padding:22px;backdrop-filter:blur(12px);box-shadow:0 18px 50px rgba(0,0,0,.35)}
.hero-num{font-size:clamp(52px,9vw,92px);font-weight:900;line-height:1;background:linear-gradient(90deg,#f472b6,#fbbf24);-webkit-background-clip:text;background-clip:text;color:transparent}
.label{text-transform:uppercase;letter-spacing:.14em;font-size:12px;color:#f472b6;font-weight:800}
textarea{width:100%;min-height:190px;background:rgba(0,0,0,.35);color:#f5f2ff;border:1px solid rgba(255,255,255,.2);border-radius:16px;padding:14px;font-family:ui-monospace,monospace;font-size:13px}
.btn{background:linear-gradient(90deg,#f472b6,#fbbf24);color:#14101c;border:0;border-radius:999px;padding:13px 24px;font-weight:900;cursor:pointer;margin-top:14px}
.btn.ghost{background:rgba(255,255,255,.09);color:#fff;border:1px solid rgba(255,255,255,.25);margin-left:8px}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:12px;margin-top:16px}
.metric{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:20px;padding:16px}
.metric b{font-size:34px;display:block}.items{margin-top:16px;display:grid;gap:10px}
.item{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;align-items:center;background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.12);border-radius:16px;padding:13px 16px}
.item .v{font-weight:900;color:#f472b6;font-size:20px}.item small{color:#cfc8e8;display:block}
.warn{margin-top:12px;color:#ffd166;font-weight:700}.foot{color:#a99fc4;margin-top:26px;font-size:14px}
.barre{margin:26px 4px 4px}.barre .rail{height:10px;border-radius:99px;background:linear-gradient(90deg,#f472b6,#fbbf24);position:relative}.barre .rail i{position:absolute;top:-11px;width:32px;height:32px;border-radius:50%;background:#1a0a12;border:4px solid #f472b6}.barre .legs{display:flex;justify-content:space-between;padding:0 40px}.barre .legs i{width:6px;height:54px;background:rgba(255,255,255,.35);display:block}.timeline .item{border-left:5px solid #f472b6}
</style></head>
<body><div class="wrap">
<div class="top"><div class="pill">ARA 1351 — Dance Guide</div>
<div class="langs" role="group" aria-label="Language">
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div></div>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="barre" aria-hidden="true"><div class="rail"><i style="left:6%"></i><i style="left:34%"></i><i style="left:62%"></i><i style="left:88%"></i></div><div class="legs"><i></i><i></i></div></div>
<div class="grid">
<section class="card"><div class="label" data-i18n="heroLabel"></div>
<div class="hero-num" id="heroValue">—</div>
<div class="metrics" id="metrics"></div>
<div class="items timeline" id="items"></div>
<div class="warn" id="warnings"></div></section>
<section class="card"><div class="label" data-i18n="inputLabel"></div>
<textarea id="input" spellcheck="false">{
 "title": "Moonlit Rehearsal",
 "style": "ballet",
 "acts": [
  {
   "name": "Opening at the barre",
   "minutes": 8,
   "mood": "calm",
   "steps": [
    "plié",
    "tendu",
    "port de bras"
   ]
  },
  {
   "name": "The Letter",
   "minutes": 12,
   "mood": "tension",
   "steps": [
    "arabesque",
    "pirouette",
    "fall"
   ]
  },
  {
   "name": "Storm Duet",
   "minutes": 15,
   "mood": "climax",
   "steps": [
    "lift",
    "fouetté",
    "leap",
    "canon"
   ]
  },
  {
   "name": "Dawn Finale",
   "minutes": 10,
   "mood": "joy",
   "steps": [
    "bourrée",
    "bow",
    "ensemble"
   ]
  }
 ]
}</textarea>
<button class="btn" id="run" data-i18n="run"></button><button class="btn ghost" id="demoBtn" data-i18n="demoBtn"></button>
<p class="foot" data-i18n="hint"></p></section>
</div>
<p class="foot" data-i18n="footer"></p>
</div>
<script>
const I18N={"en": {"run": "Run analysis", "demoBtn": "Load demo", "inputLabel": "Your JSON input", "hint": "Everything runs locally on 127.0.0.1 — nothing leaves this machine.", "footer": "Local and private · standard library only · EN / PT / ES with saved preference.", "badJson": "Invalid JSON — check the input and try again.", "title": "Dance Guide", "subtitle": "Turn an idea into a dance story and a step-by-step script: acts, moods, duration and narrative arc.", "heroLabel": "Total minutes on stage", "m_totalMinutes": "Total minutes", "m_actCount": "Acts", "m_stepCount": "Steps", "m_arcScore": "Arc score", "w_long_act": "An act runs over 20 minutes — consider splitting it.", "w_no_climax": "No climax act yet — the story needs a peak.", "w_single_mood": "Only one mood — vary the emotional arc.", "w_long_show": "Over 90 minutes — plan an intermission."}, "pt": {"run": "Executar análise", "demoBtn": "Carregar demo", "inputLabel": "Seu JSON de entrada", "hint": "Tudo roda localmente em 127.0.0.1 — nada sai desta máquina.", "footer": "Local e privado · só biblioteca padrão · EN / PT / ES com preferência salva.", "badJson": "JSON inválido — confira a entrada e tente de novo.", "title": "Guia de Dança", "subtitle": "Transforme uma ideia em história e roteiro de dança: atos, climas, duração e arco narrativo.", "heroLabel": "Minutos totais no palco", "m_totalMinutes": "Minutos totais", "m_actCount": "Atos", "m_stepCount": "Passos", "m_arcScore": "Nota do arco", "w_long_act": "Um ato passa de 20 minutos — considere dividi-lo.", "w_no_climax": "Ainda não há ato de clímax — a história pede um pico.", "w_single_mood": "Um único clima — varie o arco emocional.", "w_long_show": "Mais de 90 minutos — planeje um intervalo."}, "es": {"run": "Ejecutar análisis", "demoBtn": "Cargar demo", "inputLabel": "Tu JSON de entrada", "hint": "Todo se ejecuta localmente en 127.0.0.1 — nada sale de esta máquina.", "footer": "Local y privado · solo biblioteca estándar · EN / PT / ES con preferencia guardada.", "badJson": "JSON inválido — revisa la entrada e inténtalo de nuevo.", "title": "Guía de Danza", "subtitle": "Convierte una idea en historia y guion de danza: actos, ambientes, duración y arco narrativo.", "heroLabel": "Minutos totales en escena", "m_totalMinutes": "Minutos totales", "m_actCount": "Actos", "m_stepCount": "Pasos", "m_arcScore": "Nota del arco", "w_long_act": "Un acto supera los 20 minutos — considera dividirlo.", "w_no_climax": "Aún no hay acto de clímax — la historia necesita un pico.", "w_single_mood": "Un solo ambiente — varía el arco emocional.", "w_long_show": "Más de 90 minutos — planea un intermedio."}};
const METRICS=["totalMinutes", "actCount", "stepCount", "arcScore"];
let lang=localStorage.getItem("ara1351-lang") || "en";
if(!I18N[lang]) lang="en";
let last=null;
function t(){return I18N[lang];}
function fmt(v){return (typeof v==="number")? (Math.round(v*10)/10).toString() : v;}
function render(){
  document.documentElement.lang = lang==="pt" ? "pt-BR" : lang;
  document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t()[el.getAttribute("data-i18n")]||"";});
  document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.getAttribute("data-lang")===lang);});
  if(!last) return;
  document.getElementById("heroValue").textContent=fmt(last.metrics[METRICS[0]]);
  document.getElementById("metrics").innerHTML=METRICS.map(function(k){
    return '<div class="metric"><span class="label">'+(t()["m_"+k]||k)+'</span><b>'+fmt(last.metrics[k])+'</b></div>';}).join("");
  document.getElementById("items").innerHTML=last.items.map(function(it){
    return '<div class="item"><div><strong>'+it.name+'</strong><small>'+it.detail+'</small></div><span class="v">'+fmt(it.value)+'</span></div>';}).join("");
  document.getElementById("warnings").textContent=last.warnings.map(function(c){return "⚠ "+(t()["w_"+c]||c);}).join("  ");
}
document.querySelectorAll("[data-lang]").forEach(function(b){b.addEventListener("click",function(){
  lang=b.getAttribute("data-lang"); localStorage.setItem("ara1351-lang",lang); render();});});
function loadDemo(){fetch("/api/demo").then(function(r){return r.json();}).then(function(d){last=d;render();});}
document.getElementById("demoBtn").addEventListener("click",loadDemo);
document.getElementById("run").addEventListener("click",function(){
  let payload; try{payload=JSON.parse(document.getElementById("input").value);}
  catch(e){document.getElementById("warnings").textContent="⚠ "+t().badJson;return;}
  fetch("/api/script",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(payload)})
    .then(function(r){return r.json();}).then(function(d){
      if(d.error){document.getElementById("warnings").textContent="⚠ "+d.error;return;}
      last=d;render();});
});
render(); loadDemo();
</script></body></html>
"#;
