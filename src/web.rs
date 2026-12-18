//! Trilingual page for ARA 1495 (EN default, PT, ES): halo orbit loop hero.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1495 — Lunar Gateway Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 85% -10%,#334155,transparent),radial-gradient(760px 520px at -10% 110%,#0c2a3a,transparent),#070b14;color:#f1f5f9}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(203,213,225,.08);border:1px solid rgba(203,213,225,.22);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#cbd5e1;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#e2e8f0,#94a3b8);color:#0f172a}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px;letter-spacing:-.02em}.sub{color:#cbd5e1;max-width:760px;line-height:1.55}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,340px),1fr));gap:18px;margin-top:18px}
.card{background:rgba(148,163,184,.09);border:1px solid rgba(203,213,225,.2);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.grid .card{margin-top:0}
.loopwrap{position:relative}.loopwrap svg{width:100%;height:auto;display:block}
.node{cursor:pointer}.node circle.core{stroke:#e2e8f0;stroke-width:2}
.node text{fill:#e2e8f0;font:700 13px monospace}
.node.sel circle.core{stroke:#38bdf8;stroke-width:4}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,150px),1fr));gap:12px}
.stat{border-radius:20px;padding:16px;background:rgba(203,213,225,.07);border:1px solid rgba(203,213,225,.16)}
.stat small{color:#94a3b8;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.stat b{display:block;font-size:clamp(26px,4vw,38px);margin-top:6px;color:#f8fafc}
.stat span{color:#cbd5e1;font-size:14px}
.bar{height:12px;border-radius:99px;background:rgba(203,213,225,.15);margin-top:12px;overflow:hidden}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#94a3b8,#e2e8f0,#38bdf8)}
.timeline{display:flex;flex-wrap:wrap;gap:0;align-items:stretch}
.step{flex:1 1 140px;padding:14px;border-top:4px solid #475569;background:rgba(203,213,225,.05)}
.step.docked{border-top-color:#e2e8f0}.step b{display:block;font-size:20px}.step span{color:#cbd5e1;font-size:14px}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(203,213,225,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#38bdf8}
.badge{border-radius:999px;padding:3px 11px;font-size:13px;font-weight:700;background:#334155;color:#e2e8f0}
.badge.on{background:#e2e8f0;color:#0f172a}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(203,213,225,.25);background:#0b1120;color:#f1f5f9;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#e2e8f0,#94a3b8);color:#0f172a;cursor:pointer;margin-top:12px}
.note{color:#a8b6c8;font-size:14px;line-height:1.55;margin-top:16px}
.warn{color:#fbbf24;font-weight:700}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1495 · NRHO</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="grid">
<section class="card"><h2 data-i18n="loop"></h2><p class="note" data-i18n="loop_hint"></p>
<div class="loopwrap"><svg id="loop" viewBox="0 0 640 360" role="img" aria-label="halo orbit loop">
<ellipse cx="320" cy="180" rx="262" ry="112" fill="none" stroke="#cbd5e1" stroke-width="2" stroke-dasharray="7 6" opacity=".75"/>
<ellipse cx="320" cy="180" rx="262" ry="112" fill="none" stroke="#38bdf8" stroke-width="1" opacity=".25" transform="rotate(-8 320 180)"/>
<circle cx="320" cy="180" r="52" fill="#1e293b" stroke="#cbd5e1" stroke-width="2"/>
<circle cx="302" cy="164" r="11" fill="#334155"/><circle cx="340" cy="196" r="8" fill="#334155"/><circle cx="330" cy="156" r="6" fill="#334155"/>
<text x="320" y="186" text-anchor="middle" fill="#cbd5e1" font-family="monospace" font-size="15" font-weight="700">MOON</text>
<g id="nodes"></g><circle id="station" r="7" fill="#38bdf8" stroke="#e0f2fe" stroke-width="2"/>
</svg></div>
<p><strong data-i18n="selected"></strong>: <span id="selname">–</span> · <span id="seldetail"></span></p>
<p class="warn" id="warnings"></p></section>
<section class="card"><h2 data-i18n="orbit"></h2>
<div class="stats">
<div class="stat"><small data-i18n="readiness"></small><b id="st-ready">–</b><span id="st-ready-lvl"></span><div class="bar"><i id="readybar"></i></div></div>
<div class="stat"><small data-i18n="total_mass"></small><b id="st-mass">–</b><span id="st-docked"></span></div>
<div class="stat"><small data-i18n="power_margin"></small><b id="st-power">–</b><span id="st-power-lvl"></span></div>
<div class="stat"><small data-i18n="crew"></small><b id="st-crew">–</b><span id="st-next"></span></div>
<div class="stat"><small data-i18n="period"></small><b id="st-period">–</b><span data-i18n="orbit_note"></span></div>
<div class="stat"><small data-i18n="perilune"></small><b id="st-peri">–</b><span id="st-apo"></span></div>
</div></section>
</div>
<section class="card"><h2 data-i18n="timeline"></h2><div class="timeline" id="timeline"></div>
<div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Lunar Gateway Planner",subtitle:"Plan the lunar Gateway on its halo loop: module mass and power, assembly readiness by docked mass, crew capacity and timeline — private and offline.",loop:"Halo orbit loop",loop_hint:"Each node on the NRHO loop is a station module. Tap a node to inspect it; silver means docked, slate means planned.",readiness:"Readiness",total_mass:"Total mass",docked_mass:"docked",power_margin:"Power margin",crew:"Crew (docked / total)",orbit:"Orbit and station",period:"NRHO period",perilune:"Perilune",apolune:"apolune",timeline:"Assembly timeline",try:"Plan your modules",tryhint:"Paste JSON like the example ({\"modules\":[...]}) with name, mass_kg, power_gen_kw, power_use_kw, crew, year and docked, then plan locally.",analyze:"Plan",limits:"Honest limits: a local planning organizer over numbers you provide, with rounded descriptive NRHO values. It is not flight dynamics, not an ephemeris and not an official NASA/ESA mission tool; demo numbers are fictional examples.",docked:"docked",planned:"planned",year:"year",mass:"mass",power_gen:"generates",power_use:"uses",next:"next",heaviest:"heaviest",early:"early assembly",assembling:"assembling",near_complete:"near complete",complete:"complete",robust:"robust margin",tight:"tight margin",deficit:"power deficit",power_deficit:"Warning: power deficit",low_power_margin:"Warning: low power margin",no_crew_capacity:"Warning: no crew capacity",early_assembly:"Note: early assembly",single_heavy_module:"Warning: one module is over half the mass",nominal:"All checks nominal",ok:"Plan updated.",err:"Invalid JSON or module values.",selected:"Selected module",cumulative:"cumulative",orbit_note:"near-rectilinear halo orbit, polar access"},
pt:{title:"Planejador da Gateway Lunar",subtitle:"Planeje a Gateway lunar no seu loop halo: massa e potência dos módulos, prontidão por massa acoplada, tripulação e linha do tempo — privado e offline.",loop:"Loop da órbita halo",loop_hint:"Cada nó no loop NRHO é um módulo da estação. Toque num nó para inspecionar; prateado é acoplado, ardósia é planejado.",readiness:"Prontidão",total_mass:"Massa total",docked_mass:"acoplada",power_margin:"Margem de potência",crew:"Tripulação (acoplada / total)",orbit:"Órbita e estação",period:"Período NRHO",perilune:"Perilúnio",apolune:"apolúnio",timeline:"Linha do tempo de montagem",try:"Planeje seus módulos",tryhint:"Cole JSON como o exemplo ({\"modules\":[...]}) com name, mass_kg, power_gen_kw, power_use_kw, crew, year e docked, e planeje localmente.",analyze:"Planejar",limits:"Limites honestos: organizador local de planejamento sobre números que você fornece, com valores descritivos arredondados da NRHO. Não é dinâmica de voo, não é efeméride e não é ferramenta oficial da NASA/ESA; os números da demo são exemplos fictícios.",docked:"acoplado",planned:"planejado",year:"ano",mass:"massa",power_gen:"gera",power_use:"usa",next:"próximo",heaviest:"mais pesado",early:"montagem inicial",assembling:"em montagem",near_complete:"quase completa",complete:"completa",robust:"margem robusta",tight:"margem apertada",deficit:"déficit de potência",power_deficit:"Aviso: déficit de potência",low_power_margin:"Aviso: margem de potência baixa",no_crew_capacity:"Aviso: sem capacidade de tripulação",early_assembly:"Nota: montagem inicial",single_heavy_module:"Aviso: um módulo passa de metade da massa",nominal:"Verificações nominais",ok:"Plano atualizado.",err:"JSON ou valores de módulos inválidos.",selected:"Módulo selecionado",cumulative:"acumulada",orbit_note:"órbita halo quase retilínea, acesso polar"},
es:{title:"Planificador de la Gateway Lunar",subtitle:"Planifica la Gateway lunar en su bucle halo: masa y potencia de los módulos, preparación por masa acoplada, tripulación y línea de tiempo — privado y sin conexión.",loop:"Bucle de la órbita halo",loop_hint:"Cada nodo en el bucle NRHO es un módulo de la estación. Toca un nodo para inspeccionarlo; plateado es acoplado, pizarra es planificado.",readiness:"Preparación",total_mass:"Masa total",docked_mass:"acoplada",power_margin:"Margen de potencia",crew:"Tripulación (acoplada / total)",orbit:"Órbita y estación",period:"Periodo NRHO",perilune:"Perilunio",apolune:"apolunio",timeline:"Línea de tiempo de montaje",try:"Planifica tus módulos",tryhint:"Pega JSON como el ejemplo ({\"modules\":[...]}) con name, mass_kg, power_gen_kw, power_use_kw, crew, year y docked, y planifica localmente.",analyze:"Planificar",limits:"Límites honestos: organizador local de planificación sobre números que aportas, con valores descriptivos redondeados de la NRHO. No es dinámica de vuelo, no es una efeméride ni una herramienta oficial de NASA/ESA; los números de la demo son ejemplos ficticios.",docked:"acoplado",planned:"planificado",year:"año",mass:"masa",power_gen:"genera",power_use:"usa",next:"siguiente",heaviest:"más pesado",early:"montaje inicial",assembling:"en montaje",near_complete:"casi completa",complete:"completa",robust:"margen robusto",tight:"margen ajustado",deficit:"déficit de potencia",power_deficit:"Aviso: déficit de potencia",low_power_margin:"Aviso: margen de potencia bajo",no_crew_capacity:"Aviso: sin capacidad de tripulación",early_assembly:"Nota: montaje inicial",single_heavy_module:"Aviso: un módulo supera la mitad de la masa",nominal:"Comprobaciones nominales",ok:"Plan actualizado.",err:"JSON o valores de módulos no válidos.",selected:"Módulo seleccionado",cumulative:"acumulada",orbit_note:"órbita halo casi rectilínea, acceso polar"}};
let lang=localStorage.getItem("ara1495-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang],d=data,m=d.modules[sel];
 document.getElementById("st-ready").textContent=d.readiness_pct.toFixed(1)+"%";
 document.getElementById("st-ready-lvl").textContent=t[d.readiness];
 document.getElementById("readybar").style.width=d.readiness_pct+"%";
 document.getElementById("st-mass").textContent=d.total_mass_kg.toLocaleString()+" kg";
 document.getElementById("st-docked").textContent=d.docked_mass_kg.toLocaleString()+" kg "+t.docked_mass+" · "+d.docked_count+"/"+d.count;
 document.getElementById("st-power").textContent=(d.power_margin_kw>=0?"+":"")+d.power_margin_kw.toFixed(1)+" kW";
 document.getElementById("st-power-lvl").textContent=t[d.power_state]+" · "+d.power_gen_kw+" / "+d.power_use_kw+" kW";
 document.getElementById("st-crew").textContent=d.crew_docked+" / "+d.crew_total;
 document.getElementById("st-next").textContent=(d.next_module?t.next+": "+d.next_module+" ("+d.next_year+") · ":"")+t.heaviest+": "+d.heaviest;
 document.getElementById("st-period").textContent=d.orbit.period_days+" d";
 document.getElementById("st-peri").textContent=d.orbit.perilune_km.toLocaleString()+" km";
 document.getElementById("st-apo").textContent=t.apolune+" "+d.orbit.apolune_km.toLocaleString()+" km";
 document.getElementById("warnings").textContent=d.warnings.map(w=>t[w]).join(" · ");
 document.getElementById("selname").textContent=m.name;
 document.getElementById("seldetail").textContent=t.mass+" "+m.mass_kg.toLocaleString()+" kg · "+t.power_gen+" "+m.power_gen_kw+" kW · "+t.power_use+" "+m.power_use_kw+" kW · "+t.crew.split(" ")[0]+" "+m.crew+" · "+t.year+" "+m.year+" · "+(m.docked?t.docked:t.planned);
 document.getElementById("nodes").innerHTML=d.modules.map((x,i)=>{
  const a=-Math.PI/2+i*2*Math.PI/d.modules.length;
  const cx=320+262*Math.cos(a),cy=180+112*Math.sin(a);
  const r=13+Math.min(14,x.mass_kg/900);
  return '<g class="node'+(i===sel?" sel":"")+'" data-i="'+i+'"><circle class="core" cx="'+cx+'" cy="'+cy+'" r="'+r+'" fill="'+(x.docked?"#cbd5e1":"#334155")+'"/><text x="'+cx+'" y="'+(cy-r-8)+'" text-anchor="middle">'+x.name+'</text></g>';}).join("");
 document.getElementById("timeline").innerHTML=d.timeline.map(s=>'<div class="step'+(s.docked?" docked":"")+'"><span>'+s.year+' · '+(s.docked?t.docked:t.planned)+'</span><b>'+s.name+'</b><span>'+s.mass_kg.toLocaleString()+' kg · '+t.cumulative+' '+s.cumulative_pct.toFixed(1)+'%</span></div>').join("");
 document.getElementById("rows").innerHTML=d.modules.map((x,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+x.name+'</strong><span>'+x.mass_kg.toLocaleString()+' kg · +'+x.power_gen_kw+' / -'+x.power_use_kw+' kW · '+x.year+'</span><span class="badge'+(x.docked?" on":"")+'">'+(x.docked?t.docked:t.planned)+'</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1495-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
let t0=performance.now();
function orbitTick(now){const a=(now-t0)/9000*2*Math.PI;
 const st=document.getElementById("station");
 if(st){st.setAttribute("cx",320+262*Math.cos(a));st.setAttribute("cy",180+112*Math.sin(a));}
 requestAnimationFrame(orbitTick);}
requestAnimationFrame(orbitTick);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({modules:[{name:"PPE",mass_kg:9000,power_gen_kw:50,power_use_kw:12,crew:0,year:2027,docked:true},{name:"HALO",mass_kg:6800,power_gen_kw:2,power_use_kw:8,crew:2,year:2027,docked:true},{name:"I-HAB",mass_kg:10000,power_gen_kw:0,power_use_kw:10,crew:4,year:2028,docked:false}]},null,2);
apply();
</script></body></html>
"##;
