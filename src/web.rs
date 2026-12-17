//! Trilingual page for ARA 1383 (EN default, PT, ES) — lilac kinship network.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1383 — Cultural Genealogy Explorer</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#4c1d95,transparent),radial-gradient(820px 520px at 112% 112%,#701a75,transparent),#140a20;color:#f5f0ff}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(216,180,254,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e9d5ff;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#c084fc,#e879f9);color:#3b0764}
h1{font-size:clamp(30px,5vw,52px);margin:18px 0 4px}.sub{color:#d8c7f5;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(216,180,254,.28);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(300px,1fr));gap:18px}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px}
.stat{border-radius:22px;padding:18px;background:rgba(192,132,252,.12);border:1px solid rgba(216,180,254,.3)}
.stat b{font-size:38px;display:block;background:linear-gradient(90deg,#e9d5ff,#f0abfc);-webkit-background-clip:text;background-clip:text;color:transparent}
.stat span{color:#cdbcf0;font-size:14px}
svg.net{width:100%;height:auto;display:block}
svg.net line{stroke:rgba(196,181,253,.45);stroke-width:.45}
svg.net line.path{stroke:#f0abfc;stroke-width:1.1;filter:drop-shadow(0 0 2px #e879f9)}
svg.net circle{fill:#a78bfa;stroke:#f3e8ff;stroke-width:.4;cursor:pointer}
svg.net circle.sel{fill:#e879f9;stroke:#fff;stroke-width:.7}
svg.net text{fill:#ede9fe;font-size:2.7px;text-anchor:middle;pointer-events:none}
.chip{display:inline-block;border-radius:999px;padding:5px 12px;margin:3px;background:rgba(192,132,252,.18);border:1px solid rgba(216,180,254,.4);font-size:14px}
.pathline{font-size:18px;line-height:1.9}.pathline .arrow{color:#f0abfc;font-weight:800}
.cur{display:flex;flex-wrap:wrap;gap:12px}.cur div{flex:1 1 230px;border-radius:20px;padding:16px;background:rgba(255,255,255,.06);border-left:5px solid #c084fc;line-height:1.5}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(216,180,254,.4);background:#1b0f2e;color:#f5f0ff;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#c084fc,#e879f9);color:#3b0764;cursor:pointer;margin-top:12px}
.note{color:#c9b8ec;font-size:14px;line-height:1.55;margin-top:16px}
.detail b{font-size:26px}.detail p{color:#d8c7f5;line-height:1.6}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1383</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="network"></h2><p class="note" data-i18n="clickhint"></p>
<div class="grid"><div id="net"></div>
<div class="detail" id="detail"></div></div></section>
<section class="card"><h2 data-i18n="stats"></h2><div class="stats" id="stats"></div>
<h3 data-i18n="path"></h3><p class="pathline" id="pathline"></p>
<p><strong data-i18n="common"></strong>: <span id="common"></span></p>
<p><strong data-i18n="shared"></strong>: <span id="shared"></span></p></section>
<section class="card"><h2 data-i18n="curiosities"></h2><div class="cur" id="cur"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="explore"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Cultural Genealogy Explorer",subtitle:"A lilac kinship web of traditions, movements and genres: who influenced whom, the shortest family path between two cultures, common ancestors and curiosities — private and offline.",network:"Kinship network",clickhint:"Click a node to inspect its lineage. The glowing thread is the shortest path between the two queried cultures.",stats:"Family in numbers",nodes:"cultures",links:"influence links",span:"years of span",hub:"family hub",chain:"longest lineage chain",components:"separate families",path:"Shortest kinship path",common:"Common ancestors",shared:"Shared themes",curiosities:"Curiosities",try:"Explore your own network",tryhint:"Paste JSON with nodes, links and a query (like the example) and explore locally.",explore:"Explore",limits:"Honest limits: a playful local explorer over links you provide — cultural influence is debated and simplified here; it does not replace historians or cultural research.",ancestors:"ancestors",descendants:"descendants",degree:"kinship links",year:"since",region:"region",tradition:"tradition",movement:"movement",genre:"genre",technology:"technology",influenced:"influenced",fused_with:"fused with",revived:"revived",sampled:"sampled",none:"none",ok:"Network updated.",err:"Invalid JSON or network.",oldest_root:"The oldest root is {a}, from {v}.",hub_c:"{a} is the family hub, with {v} kinship links.",span_c:"From {a} to {b}: {v} years of cultural family history.",longest_chain_c:"The longest lineage chain runs through {v} generations of influence.",components_c:"The web holds {v} separate family/families with no links between them.",path_steps:"{a} and {b} are cousins {v} steps apart.",unrelated:"{a} and {b} have no kinship path in this web — yet.",shared_themes:"Shared themes across the centuries: {a}.",common_ancestors_c:"Common ancestors found: {a}."},
pt:{title:"Explorador de Genealogia Cultural",subtitle:"Uma rede lilás de parentesco entre tradições, movimentos e gêneros: quem influenciou quem, o caminho familiar mais curto entre duas culturas, ancestrais comuns e curiosidades — privado e offline.",network:"Rede de parentesco",clickhint:"Clique num nó para inspecionar sua linhagem. O fio brilhante é o caminho mais curto entre as duas culturas consultadas.",stats:"A família em números",nodes:"culturas",links:"elos de influência",span:"anos de arco",hub:"centro da família",chain:"maior cadeia de linhagem",components:"famílias separadas",path:"Caminho de parentesco mais curto",common:"Ancestrais comuns",shared:"Temas compartilhados",curiosities:"Curiosidades",try:"Explore sua própria rede",tryhint:"Cole JSON com nodes, links e uma query (como o exemplo) e explore localmente.",explore:"Explorar",limits:"Limites honestos: explorador local e lúdico sobre elos que você fornece — influência cultural é debatida e aqui simplificada; não substitui historiadores nem pesquisa cultural.",ancestors:"ancestrais",descendants:"descendentes",degree:"elos de parentesco",year:"desde",region:"região",tradition:"tradição",movement:"movimento",genre:"gênero",technology:"tecnologia",influenced:"influenciou",fused_with:"fundiu-se com",revived:"reviveu",sampled:"sampleou",none:"nenhum",ok:"Rede atualizada.",err:"JSON ou rede inválidos.",oldest_root:"A raiz mais antiga é {a}, de {v}.",hub_c:"{a} é o centro da família, com {v} elos de parentesco.",span_c:"De {a} a {b}: {v} anos de história da família cultural.",longest_chain_c:"A maior cadeia de linhagem atravessa {v} gerações de influência.",components_c:"A rede guarda {v} família(s) separada(s), sem elos entre si.",path_steps:"{a} e {b} são primos a {v} passos de distância.",unrelated:"{a} e {b} ainda não têm caminho de parentesco nesta rede.",shared_themes:"Temas compartilhados através dos séculos: {a}.",common_ancestors_c:"Ancestrais comuns encontrados: {a}."},
es:{title:"Explorador de Genealogía Cultural",subtitle:"Una red lila de parentesco entre tradiciones, movimientos y géneros: quién influyó a quién, el camino familiar más corto entre dos culturas, ancestros comunes y curiosidades — privado y sin conexión.",network:"Red de parentesco",clickhint:"Haz clic en un nodo para inspeccionar su linaje. El hilo brillante es el camino más corto entre las dos culturas consultadas.",stats:"La familia en números",nodes:"culturas",links:"vínculos de influencia",span:"años de arco",hub:"centro de la familia",chain:"cadena de linaje más larga",components:"familias separadas",path:"Camino de parentesco más corto",common:"Ancestros comunes",shared:"Temas compartidos",curiosities:"Curiosidades",try:"Explora tu propia red",tryhint:"Pega JSON con nodes, links y una query (como el ejemplo) y explora localmente.",explore:"Explorar",limits:"Límites honestos: explorador local y lúdico sobre vínculos que aportas — la influencia cultural se debate y aquí se simplifica; no sustituye a historiadores ni a la investigación cultural.",ancestors:"ancestros",descendants:"descendientes",degree:"vínculos de parentesco",year:"desde",region:"región",tradition:"tradición",movement:"movimiento",genre:"género",technology:"tecnología",influenced:"influyó",fused_with:"se fusionó con",revived:"revivió",sampled:"sampleó",none:"ninguno",ok:"Red actualizada.",err:"JSON o red no válidos.",oldest_root:"La raíz más antigua es {a}, de {v}.",hub_c:"{a} es el centro de la familia, con {v} vínculos de parentesco.",span_c:"De {a} a {b}: {v} años de historia de la familia cultural.",longest_chain_c:"La cadena de linaje más larga atraviesa {v} generaciones de influencia.",components_c:"La red guarda {v} familia(s) separada(s), sin vínculos entre sí.",path_steps:"{a} y {b} son primos a {v} pasos de distancia.",unrelated:"{a} y {b} aún no tienen camino de parentesco en esta red.",shared_themes:"Temas compartidos a través de los siglos: {a}.",common_ancestors_c:"Ancestros comunes encontrados: {a}."}};
let lang=localStorage.getItem("ara1383-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=null;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;"}[c]));
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang]; if(!sel)sel=data.query.from;
 const pos={}; data.nodes.forEach(n=>pos[n.name]=n);
 const onpath=new Set(); for(let i=0;i+1<data.path.length;i++){onpath.add(data.path[i]+"|"+data.path[i+1]);onpath.add(data.path[i+1]+"|"+data.path[i]);}
 let svg='<svg class="net" viewBox="0 0 100 100" role="img">';
 data.links.forEach(l=>{const a=pos[l.from],b=pos[l.to];
  svg+='<line class="'+(onpath.has(l.from+"|"+l.to)?"path":"")+'" x1="'+a.x+'" y1="'+a.y+'" x2="'+b.x+'" y2="'+b.y+'"/>';});
 data.nodes.forEach(n=>{svg+='<circle data-name="'+esc(n.name)+'" class="'+(n.name===sel?"sel":"")+'" cx="'+n.x+'" cy="'+n.y+'" r="'+(2.2+n.degree*0.55)+'"/>'
  +'<text x="'+n.x+'" y="'+(n.y-3.6-n.degree*0.4)+'">'+esc(n.name)+'</text>';});
 document.getElementById("net").innerHTML=svg+"</svg>";
 document.querySelectorAll("circle[data-name]").forEach(c=>c.onclick=()=>{sel=c.dataset.name;render();});
 const n=pos[sel]||data.nodes[0];
 document.getElementById("detail").innerHTML="<b>"+esc(n.name)+"</b><p>"+esc(t[n.kind]||n.kind)+" · "+t.year+" "+n.year+" · "+t.region+": "+esc(n.region)+"</p><p>"
  +n.degree+" "+t.degree+" · "+n.ancestors+" "+t.ancestors+" · "+n.descendants+" "+t.descendants+"</p><p>"
  +n.tags.map(x=>'<span class="chip">'+esc(x)+"</span>").join("")+"</p>";
 const stats=[[data.count,t.nodes],[data.link_count,t.links],[data.span_years,t.span],[esc(data.hub),t.hub+" ("+data.hub_degree+")"],[data.longest_chain,t.chain],[data.components,t.components]];
 document.getElementById("stats").innerHTML=stats.map(s=>'<div class="stat"><b>'+s[0]+"</b><span>"+s[1]+"</span></div>").join("");
 document.getElementById("pathline").innerHTML=data.path.length?data.path.map(esc).join(' <span class="arrow">→</span> '):t.none;
 document.getElementById("common").innerHTML=data.common_ancestors.length?data.common_ancestors.map(x=>'<span class="chip">'+esc(x)+"</span>").join(""):t.none;
 document.getElementById("shared").innerHTML=data.shared_tags.length?data.shared_tags.map(x=>'<span class="chip">'+esc(x)+"</span>").join(""):t.none;
 document.getElementById("cur").innerHTML=data.curiosities.map(c=>{
  const key=c.code==="hub"?"hub_c":c.code==="span"?"span_c":c.code==="longest_chain"?"longest_chain_c":c.code==="components"?"components_c":c.code==="common_ancestors"?"common_ancestors_c":c.code;
  const txt=(t[key]||c.code).replace("{a}",esc(c.a)).replace("{b}",esc(c.b)).replace("{v}",Math.round(c.value));
  return "<div>"+txt+"</div>";}).join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1383-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/explore",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=data.query.from; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({nodes:[{name:"Samba",kind:"genre",year:1917,region:"Brazil",tags:"rhythm,dance"},{name:"Bossa nova",kind:"genre",year:1958,region:"Brazil",tags:"harmony,melody"},{name:"Jazz",kind:"genre",year:1900,region:"United States",tags:"harmony,improvisation"}],links:[{from:"Samba",to:"Bossa nova",relation:"fused_with",strength:0.9},{from:"Jazz",to:"Bossa nova",relation:"fused_with",strength:0.8}],query:{from:"Samba",to:"Jazz"}},null,2);
apply();
</script></body></html>
"##;
