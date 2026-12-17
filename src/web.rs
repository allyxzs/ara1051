//! Trilingual page for ARA 1051 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1051 — Waste Guide</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,"Segoe UI",sans-serif;background:radial-gradient(900px 520px at 10% -10%,#365314,transparent),radial-gradient(820px 520px at 112% 112%,#1a2e05,transparent),#0b1206;color:#f2fbe4}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#f2fbe4;font-weight:700;cursor:pointer}
.pill button.on{background:#b6f34c;color:#101408}
h1{font-size:clamp(32px,5.4vw,56px);margin:20px 0 4px;letter-spacing:-.02em}
h1 .acc{color:#b6f34c}
.sub{color:#b9cfa0;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.chips{display:flex;flex-wrap:wrap;gap:8px;margin:10px 0}
.chip{border:1px solid rgba(255,255,255,.2);background:rgba(255,255,255,.05);color:#f2fbe4;border-radius:999px;padding:9px 15px;font-weight:650;cursor:pointer}
.chip.on{background:#b6f34c;color:#101408;border-color:#b6f34c}
.big{font-size:clamp(34px,5vw,54px);font-weight:850;letter-spacing:-.02em}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden;margin-top:8px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#4ade80,#b6f34c);border-radius:99px;transition:width .35s}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(215px,1fr));gap:14px}
.mini{border-radius:20px;padding:17px;background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.11)}
.mini b{font-size:30px;display:block;margin-top:6px}
.note{color:#b9cfa0;font-size:14px;line-height:1.55;margin-top:16px}
textarea{width:100%;min-height:118px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(0,0,0,.35);color:#f2fbe4;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:#b6f34c;color:#101408;cursor:pointer;margin-top:12px}
ul{line-height:1.65;padding-left:20px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px;margin-top:16px}
.kpi{border-radius:20px;padding:16px;background:rgba(255,255,255,.055);border:1px solid rgba(255,255,255,.11)}
.kpi b{font-size:34px;display:block;color:#b6f34c}

</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1051</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1><span data-i18n="title"></span> <span class="acc">·</span></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="hero"></h2>
<p class="note" data-i18n="step_material"></p><div class="chips" id="materials"></div>
<p class="note" data-i18n="step_condition"></p><div class="chips" id="conditions"></div>
<div class="mini" style="margin-top:14px"><span data-i18n="result"></span><div class="big" id="dest">–</div>
<div class="grid" style="margin-top:10px"><div><strong data-i18n="prep"></strong><ul id="prep"></ul></div>
<div><strong data-i18n="alerts"></strong><ul id="alerts"></ul></div></div></div>
<div class="kpis" id="kpis"></div></section>
<section class="card"><h2 data-i18n="cascade"></h2><div class="grid" id="cascade"></div></section>
<section class="card"><h2 data-i18n="tryit"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en":{"title":"Waste Guide","subtitle":"A dark sorting desk that decides with you: pick a material and its condition and get the right destination, how to prepare it and what to watch out for — private and offline.","hero":"Sorting decision tree","step_material":"1 · What is it made of?","step_condition":"2 · What condition is it in?","result":"Right destination","prep":"How to prepare","alerts":"Watch out","cascade":"Demo items, decided","tryit":"Decide your items","tryhint":"Paste JSON like the example ({\"items\":[...]}) with material, condition (clean/dirty/broken) and kg.","analyze":"Decide","ok":"Decisions updated.","err":"Invalid JSON, material or condition.","limits":"Honest limits: practical guidance based on the material and condition you describe. Local collection rules vary — it does not replace your municipality, the official collection calendar or a licensed hazardous-waste handler. Never put batteries, medicine or chemicals in regular trash.","diversion":"diverted from landfill","total":"total kg","diverted":"diverted kg","items":"items","cond_clean":"Clean","cond_dirty":"Dirty / soiled","cond_broken":"Broken","mat_plastic":"Plastic","mat_paper":"Paper & cardboard","mat_glass":"Glass","mat_metal":"Metal","mat_organic":"Organic / food","mat_electronics":"Electronics","mat_battery":"Batteries","mat_chemical":"Chemicals & oil","mat_textile":"Textiles","mat_wood":"Wood & rubble","dest_recycling":"Recycling bin","dest_compost":"Composting","dest_hazardous":"Hazardous collection point","dest_donation":"Donation / reuse","dest_textile":"Textile recycling","dest_rubble":"Rubble / bulky collection","dest_landfill":"Regular trash (landfill)","dest_reuse":"Reuse at home","prep_rinse":"Rinse and dry before binning","prep_flatten":"Flatten to save space","prep_separate":"Keep separate from regular trash","prep_wrap":"Wrap sharp edges in paper","prep_bag":"Bag it closed, no loose scraps","prep_remove_food":"Remove food leftovers first","prep_tape_terminals":"Tape battery terminals","prep_keep_label":"Keep the original label on","prep_wash_dry":"Wash and dry completely","prep_no_mix":"Do not mix with other materials","prep_schedule":"Schedule the bulky pickup","alert_never_trash":"Never in regular trash or drains","alert_sharp":"Sharp — handle with care","alert_food_contamination":"Food-soiled paper cannot be recycled","alert_fire":"Fire risk if crushed or wet","alert_leak":"Leak risk — keep upright and sealed","alert_none":"No special alert"},"pt":{"title":"Guia de Resíduos","subtitle":"Central de triagem escura que decide com você: escolha o material e a condição e receba o destino correto, como preparar e os alertas — privado e offline.","hero":"Árvore de decisão da triagem","step_material":"1 · De que material é?","step_condition":"2 · Em que condição está?","result":"Destino correto","prep":"Como preparar","alerts":"Fique atento","cascade":"Itens da demo, decididos","tryit":"Decida seus itens","tryhint":"Cole JSON como o exemplo ({\"items\":[...]}) com material, condition (clean/dirty/broken) e kg.","analyze":"Decidir","ok":"Decisões atualizadas.","err":"JSON, material ou condição inválidos.","limits":"Limites honestos: orientação prática a partir do material e da condição que você descreve. As regras locais de coleta variam — não substitui a prefeitura, o calendário oficial de coleta nem empresa licenciada de resíduos perigosos. Nunca jogue pilhas, remédios ou químicos no lixo comum.","diversion":"desviado do aterro","total":"kg no total","diverted":"kg desviados","items":"itens","cond_clean":"Limpo","cond_dirty":"Sujo / contaminado","cond_broken":"Quebrado","mat_plastic":"Plástico","mat_paper":"Papel e papelão","mat_glass":"Vidro","mat_metal":"Metal","mat_organic":"Orgânico / comida","mat_electronics":"Eletrônicos","mat_battery":"Pilhas e baterias","mat_chemical":"Químicos e óleo","mat_textile":"Têxteis","mat_wood":"Madeira e entulho","dest_recycling":"Coleta seletiva (reciclagem)","dest_compost":"Compostagem","dest_hazardous":"Ponto de coleta de perigosos","dest_donation":"Doação / reuso","dest_textile":"Reciclagem têxtil","dest_rubble":"Coleta de entulho / volumosos","dest_landfill":"Lixo comum (aterro)","dest_reuse":"Reuso em casa","prep_rinse":"Enxágue e seque antes de descartar","prep_flatten":"Amasse para economizar espaço","prep_separate":"Mantenha separado do lixo comum","prep_wrap":"Envolva as bordas cortantes em papel","prep_bag":"Ensacque fechado, sem restos soltos","prep_remove_food":"Retire os restos de comida antes","prep_tape_terminals":"Isole os polos da bateria com fita","prep_keep_label":"Mantenha o rótulo original","prep_wash_dry":"Lave e seque completamente","prep_no_mix":"Não misture com outros materiais","prep_schedule":"Agende a coleta de volumosos","alert_never_trash":"Nunca no lixo comum nem no ralo","alert_sharp":"Cortante — manuseie com cuidado","alert_food_contamination":"Papel com comida não pode ser reciclado","alert_fire":"Risco de fogo se amassado ou molhado","alert_leak":"Risco de vazamento — mantenha em pé e vedado","alert_none":"Sem alerta especial"},"es":{"title":"Guía de Residuos","subtitle":"Central de clasificación oscura que decide contigo: elige un material y su condición y obtén el destino correcto, cómo prepararlo y las alertas — privado y sin conexión.","hero":"Árbol de decisión de clasificación","step_material":"1 · ¿De qué material es?","step_condition":"2 · ¿En qué condición está?","result":"Destino correcto","prep":"Cómo preparar","alerts":"Ten cuidado","cascade":"Ítems de la demo, decididos","tryit":"Decide tus ítems","tryhint":"Pega JSON como el ejemplo ({\"items\":[...]}) con material, condition (clean/dirty/broken) y kg.","analyze":"Decidir","ok":"Decisiones actualizadas.","err":"JSON, material o condición no válidos.","limits":"Límites honestos: orientación práctica a partir del material y la condición que describes. Las reglas locales de recolección varían — no sustituye a tu municipio, el calendario oficial de recolección ni una empresa autorizada de residuos peligrosos. Nunca pongas pilas, medicamentos ni químicos en la basura común.","diversion":"desviado del vertedero","total":"kg en total","diverted":"kg desviados","items":"ítems","cond_clean":"Limpio","cond_dirty":"Sucio / contaminado","cond_broken":"Roto","mat_plastic":"Plástico","mat_paper":"Papel y cartón","mat_glass":"Vidrio","mat_metal":"Metal","mat_organic":"Orgánico / comida","mat_electronics":"Electrónicos","mat_battery":"Pilas y baterías","mat_chemical":"Químicos y aceite","mat_textile":"Textiles","mat_wood":"Madera y escombros","dest_recycling":"Contenedor de reciclaje","dest_compost":"Compostaje","dest_hazardous":"Punto de recolección de peligrosos","dest_donation":"Donación / reutilización","dest_textile":"Reciclaje textil","dest_rubble":"Recolección de escombros / voluminosos","dest_landfill":"Basura común (vertedero)","dest_reuse":"Reutilizar en casa","prep_rinse":"Enjuaga y seca antes de tirar","prep_flatten":"Aplasta para ahorrar espacio","prep_separate":"Mantén separado de la basura común","prep_wrap":"Envuelve los bordes cortantes en papel","prep_bag":"Embólsalo cerrado, sin restos sueltos","prep_remove_food":"Retira los restos de comida primero","prep_tape_terminals":"Aísla los polos de la batería con cinta","prep_keep_label":"Mantén la etiqueta original","prep_wash_dry":"Lava y seca por completo","prep_no_mix":"No mezcles con otros materiales","prep_schedule":"Programa la recolección de voluminosos","alert_never_trash":"Nunca en la basura común ni en desagües","alert_sharp":"Cortante — manipula con cuidado","alert_food_contamination":"El papel con comida no se puede reciclar","alert_fire":"Riesgo de fuego si se aplasta o se moja","alert_leak":"Riesgo de fuga — mantén vertical y sellado","alert_none":"Sin alerta especial"}};
let lang=localStorage.getItem("ara1051-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function t(){return I18N[lang];}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=t()[e.dataset.i18n]||e.dataset.i18n);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1051-lang",lang);apply();});

let selMat="plastic", selCond="clean";
function render(){const T=t();const mats=[...new Set(data.catalog.map(c=>c.material))];
 document.getElementById("materials").innerHTML=mats.map(m=>'<button class="chip'+(m===selMat?" on":"")+'" data-m="'+m+'">'+T["mat_"+m]+'</button>').join("");
 document.getElementById("conditions").innerHTML=["clean","dirty","broken"].map(c=>'<button class="chip'+(c===selCond?" on":"")+'" data-c="'+c+'">'+T["cond_"+c]+'</button>').join("");
 document.querySelectorAll("[data-m]").forEach(b=>b.onclick=()=>{selMat=b.dataset.m;render();});
 document.querySelectorAll("[data-c]").forEach(b=>b.onclick=()=>{selCond=b.dataset.c;render();});
 const hit=data.catalog.find(c=>c.material===selMat&&c.condition===selCond);
 if(hit){document.getElementById("dest").textContent=T["dest_"+hit.destination];
  document.getElementById("prep").innerHTML=hit.prep.map(p=>"<li>"+T["prep_"+p]+"</li>").join("");
  document.getElementById("alerts").innerHTML=hit.alerts.map(p=>"<li>"+T["alert_"+p]+"</li>").join("");}
 document.getElementById("kpis").innerHTML=
  '<div class="kpi"><b>'+data.diversion_pct.toFixed(1)+'%</b>'+T.diversion+'</div>'+
  '<div class="kpi"><b>'+data.total_kg.toFixed(1)+'</b>'+T.total+'</div>'+
  '<div class="kpi"><b>'+data.diverted_kg.toFixed(1)+'</b>'+T.diverted+'</div>'+
  '<div class="kpi"><b>'+data.count+'</b>'+T.items+'</div>';
 document.getElementById("cascade").innerHTML=data.decisions.map((d,i)=>
  '<div class="mini" style="transform:translateY('+(i%3)*10+'px)"><strong>'+d.name+'</strong><br><span class="note">'+T["mat_"+d.material]+' · '+T["cond_"+d.condition]+' · '+d.kg.toFixed(1)+' kg</span><b style="font-size:21px;color:var(--x,#b6f34c)">'+T["dest_"+d.destination]+'</b><div class="bar"><i style="width:'+(d.diverted?100:12)+'%"></i></div></div>').join("");}
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/guide",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; const d=await r.json(); d.catalog=data.catalog; data=d; render(); document.getElementById("msg").textContent=t().ok;}
 catch(e){document.getElementById("msg").textContent=t().err;}};
document.getElementById("input").value=JSON.stringify({items:[{name:"PET bottles",material:"plastic",condition:"dirty",kg:1.2},{name:"AA batteries",material:"battery",condition:"clean",kg:0.4}]},null,2);

fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"#;
