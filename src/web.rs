//! UI-objeto do ARA 885: a fachada de um prédio à noite virando tela —
//! céu com lua, vizinhos em silhueta, calçada, projetor no chão com o
//! feixe aceso sobre as zonas mapeadas e a tira do storyboard embaixo.
//! Tudo inline, sem CDN; os números vêm da API local.

use crate::nucleo::{self, Fachada, Projetor};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 885 · Projeção Mapeada — o prédio vira tela</title>
<style>
*{box-sizing:border-box}body{margin:0;background:#060d18;color:#e8eef7;
font-family:Georgia,'Times New Roman',serif;padding:18px}
.quadro{max-width:1080px;margin:0 auto}
.letreiro{display:flex;justify-content:space-between;align-items:baseline;flex-wrap:wrap;gap:8px}
.letreiro h1{margin:0;font-size:27px;letter-spacing:2px;color:#f2e3c2}
.letreiro span{color:#93a7c4;font-size:13px;font-style:italic}
.palco{position:relative;height:560px;margin-top:14px;border:3px solid #22314d;
border-radius:10px;overflow:hidden;background:linear-gradient(180deg,#0b1626 0%,#12233d 68%,#1a2436 68.2%,#141e30 100%)}
.estrela{position:absolute;width:2px;height:2px;border-radius:50%;background:#cfe0f4;opacity:.75}
.lua{position:absolute;right:56px;top:34px;width:44px;height:44px;border-radius:50%;
background:#e9e2c8;box-shadow:inset -14px 6px 0 #0b1626,0 0 26px #e9e2c855}
.vizinho{position:absolute;bottom:17.8%;background:#0e1a2c;border-top:3px solid #1c2f4d}
.vizinho i{position:absolute;width:13px;height:17px;background:#1c2f4d}
.vizinho i.acesa{background:#c98f3d}
.predio{position:absolute;left:50%;bottom:17.8%;height:76%;transform:translateX(-50%);
background:#2a3348;border:2px solid #48597a;box-shadow:0 0 44px #000a}
.grade{position:absolute;inset:0;display:grid;padding:4% 6%;gap:3% 5%}
.janela{background:#16233a;border:1px solid #0b1626}
.janela.acesa{background:#e8b34b;box-shadow:0 0 9px #e8b34b88}
.zona{position:absolute;border:2px dashed #fff9;opacity:.55;transition:opacity .6s;
display:flex;align-items:flex-start;padding:3px 6px;font-family:ui-monospace,Menlo,monospace;
font-size:11px;color:#fff;text-shadow:0 1px 2px #000}
.zona.apagada{opacity:.10}
.feixe{position:absolute;inset:0;background:rgba(246,212,136,.15);pointer-events:none;
transition:clip-path .4s}
.calcada{position:absolute;left:0;right:0;bottom:0;height:17.8%;
background:repeating-linear-gradient(100deg,#1a2436 0 86px,#121c2e 86px 90px);
border-top:3px solid #48597a}
.projetor{position:absolute;left:50%;bottom:4.5%;transform:translateX(-50%);text-align:center;z-index:3}
.projetor .corpo{width:96px;height:48px;margin:0 auto;background:#11161f;border:2px solid #93a7c4;
border-radius:8px;position:relative;box-shadow:0 10px 18px #000c}
.projetor .lente{position:absolute;left:50%;top:9px;transform:translateX(-50%);width:30px;height:30px;
border-radius:50%;background:radial-gradient(circle at 42% 42%,#fff6d8,#f6d488 55%,#c98f3d);
box-shadow:0 0 34px 12px #f6d48866}
.projetor .pe{width:70px;height:16px;margin:0 auto;border-left:5px solid #39465e;border-right:5px solid #39465e}
.projetor small{display:block;color:#93a7c4;font-family:ui-monospace,Menlo,monospace;font-size:11px;margin-top:2px}
.legenda-cena{position:absolute;left:16px;top:14px;background:#0b1626cc;border:1px solid #48597a;
border-radius:6px;padding:8px 12px;font-family:ui-monospace,Menlo,monospace;font-size:13px;color:#f2e3c2;z-index:3}
.tira{display:flex;gap:6px;margin-top:12px;background:#0a0f16;border:2px solid #22314d;
border-radius:8px;padding:16px 10px;position:relative}
.tira:before,.tira:after{content:"";position:absolute;left:8px;right:8px;height:7px;
background:repeating-linear-gradient(90deg,#39465e 0 10px,transparent 10px 22px)}
.tira:before{top:4px}.tira:after{bottom:4px}
.quadro-cena{flex:1;border-radius:4px;padding:9px 10px;color:#0b1626;min-height:58px;
font-family:ui-monospace,Menlo,monospace;font-size:12px;opacity:.55;transition:opacity .3s,transform .3s}
.quadro-cena.ativa{opacity:1;transform:translateY(-3px);box-shadow:0 6px 14px #000a}
.quadro-cena b{display:block;font-size:13px}
.caixa{margin-top:12px;background:linear-gradient(180deg,#1c2739,#141e30);border:3px solid #0a0f16;
border-radius:12px;padding:16px 18px;box-shadow:inset 0 2px 0 #ffffff22}
.controles{display:flex;gap:16px;flex-wrap:wrap;align-items:end}
.controles label{font-size:13px;color:#93a7c4;display:flex;flex-direction:column;gap:4px;
font-family:ui-monospace,Menlo,monospace}
.controles output{color:#f2e3c2}
input[type=range]{accent-color:#e8b34b;width:130px}
select{background:#0b1626;color:#f2e3c2;border:1px solid #48597a;border-radius:5px;padding:6px;font:inherit}
button{background:linear-gradient(180deg,#f6d488,#e8b34b);color:#241a08;border:2px solid #0a0f16;
border-radius:8px;padding:10px 16px;font:inherit;font-weight:bold;cursor:pointer;box-shadow:0 4px 0 #0a0f16}
button:active{transform:translateY(3px);box-shadow:0 1px 0 #0a0f16}
button.secundario{background:#22314d;color:#e8eef7}
.placa{background:#f2e3c2;color:#241a08;border-radius:4px;padding:11px 15px;margin-top:14px;
transform:rotate(-.4deg);box-shadow:0 5px 12px #0009;font-family:ui-monospace,Menlo,monospace;font-size:13.5px;line-height:1.55}
.placa .aviso{color:#9a3b12}
.rodape{margin-top:12px;color:#93a7c4;font-size:13px;font-style:italic}
code{font-family:ui-monospace,Menlo,monospace}
</style></head><body>
<div class="quadro">
 <div class="letreiro"><h1>PROJEÇÃO MAPEADA · ARA 885</h1><span>prédios virando tela · 127.0.0.1:8850</span></div>
 <div class="palco" id="palco">
   <div class="lua"></div>
   <div class="vizinho" id="viz-esq" style="left:4%;width:13%;height:46%"></div>
   <div class="vizinho" id="viz-dir" style="right:4%;width:12%;height:56%"></div>
   <div class="predio" id="predio"><div class="grade" id="grade"></div><div id="zonas"></div></div>
   <div class="feixe" id="feixe"></div>
   <div class="calcada"></div>
   <div class="projetor"><div class="corpo"><div class="lente"></div></div><div class="pe"></div>
     <small id="rotulo-projetor">projetor</small></div>
   <div class="legenda-cena" id="legenda">acendendo o projetor…</div>
 </div>
 <div class="tira" id="tira"></div>
 <div class="caixa">
  <div class="controles">
   <label>largura <span><input id="largura" type="range" min="8" max="60" value="20"> <output id="o-largura"></output></span></label>
   <label>altura <span><input id="altura" type="range" min="6" max="60" value="24"> <output id="o-altura"></output></span></label>
   <label>andares <span><input id="andares" type="range" min="2" max="20" value="8"> <output id="o-andares"></output></span></label>
   <label>colunas <span><input id="colunas" type="range" min="2" max="16" value="6"> <output id="o-colunas"></output></span></label>
   <label>lúmens <span><input id="lumens" type="range" min="3000" max="60000" step="1000" value="32000"> <output id="o-lumens"></output></span></label>
   <label>distância <span><input id="distancia" type="range" min="8" max="90" value="32"> <output id="o-distancia"></output></span></label>
   <label>ambiente <select id="ambiente"><option value="noite">noite escura</option>
     <option value="rua">rua iluminada</option><option value="entardecer">entardecer</option></select></label>
   <button id="tocar">▶ TOCAR STORYBOARD</button>
   <button id="parar" class="secundario">■ PARAR</button>
  </div>
  <div class="placa" id="placa">calculando…</div>
  <div class="rodape">as zonas tracejadas são as superfícies mapeadas (cornija, painel, letreiro);
  o feixe sai do projetor na calçada. Projeto completo por arquivo: <code>ara885 projetar exemplo/projeto.json --svg fachada.svg</code></div>
 </div>
</div>
<script>
const $=id=>document.getElementById(id);
let dados=null,timers=[],tocando=false;
for(let i=0;i<70;i++){const e=document.createElement("div");e.className="estrela";
  e.style.left=((i*173+41)%97)+"%";e.style.top=((i*67+23)%52)+"%";$("palco").appendChild(e);}
for(const id of ["viz-esq","viz-dir"]){const v=$(id);
  for(let i=0;i<15;i++){const j=document.createElement("i");
    j.style.left=(12+(i%3)*30)+"%";j.style.top=(8+Math.floor(i/3)*18)+"%";
    if(i%4===0)j.className="acesa";v.appendChild(j);}}
const CORES=["#e8b34b","#2e9e8f","#e2703a","#7fb2e5","#c95d8f","#9ecb6e"];
function desenhar(){
  const f=dados.fachada,p=$("predio");
  p.style.aspectRatio=f.largura_m+" / "+f.altura_m;
  p.style.maxWidth="72%";
  const grade=$("grade");
  grade.style.gridTemplateColumns="repeat("+f.colunas+",1fr)";
  grade.style.gridTemplateRows="repeat("+f.andares+",1fr)";
  grade.innerHTML="";
  for(let andar=f.andares;andar>=1;andar--)for(let col=1;col<=f.colunas;col++){
    const j=document.createElement("div");
    j.className="janela"+(((andar*7+col*3)%5<2)?" acesa":"");grade.appendChild(j);}
  $("zonas").innerHTML=dados.zonas.map(z=>
    `<div class="zona" id="zona-${z.nome}" title="${z.conteudo} (${z.superficie}, ${z.area_m2} m², ${z.px[0]}x${z.px[1]} px)"
      style="left:${z.x/f.largura_m*100}%;bottom:${z.y/f.altura_m*100}%;
      width:${z.largura/f.largura_m*100}%;height:${z.altura/f.altura_m*100}%;
      background:${z.cor}88;border-color:${z.cor}">${z.nome}</div>`).join("");
  $("tira").innerHTML=dados.cenas.map((c,i)=>
    `<div class="quadro-cena" id="cena-${i}" style="background:${CORES[i%CORES.length]};flex-grow:${c.duracao_s}">
      <b>${c.nome}</b>${c.inicio_s}s · ${c.duracao_s}s · ${c.transicao} · ${c.intensidade_pct}%<br>${c.zonas.join(" + ")}</div>`).join("");
  const a=dados.analise;
  $("rotulo-projetor").textContent=dados.projetor.lumens.toLocaleString("pt-BR")+" lm · "+
    dados.projetor.distancia_m+" m · throw "+dados.projetor.throw_ratio;
  $("placa").innerHTML=
    `fachada ${f.largura_m}x${f.altura_m} m · vidro ${f.cobertura_vidro_pct}% · canvas ${f.canvas_px[0]}x${f.canvas_px[1]} px<br>`+
    `área projetada ${a.area_projetada_m2} m² (${a.cobertura_pct}% da fachada) · <b>${a.lux_resultante} lux</b> (alvo ${a.lux_alvo}) · brilho <b>${a.veredito_brilho}</b> · precisa ${a.lumens_necessarios.toLocaleString("pt-BR")} lm<br>`+
    `throw necessário ${a.throw_necessario} · distância ideal ${a.distancia_ideal_m} m (desvio ${a.desvio_distancia_pct}%) · subida ${a.angulo_subida_deg}° · storyboard ${a.duracao_total_s}s`+
    (a.avisos.length?("<br>"+a.avisos.map(v=>`<span class="aviso">⚠ ${v}</span>`).join("<br>")):"");
  requestAnimationFrame(ajustarFeixe);
}
function ajustarFeixe(){
  const palco=$("palco").getBoundingClientRect(),p=$("predio").getBoundingClientRect();
  const x1=(p.left-palco.left)/palco.width*100,x2=(p.right-palco.left)/palco.width*100;
  const y1=(p.top-palco.top)/palco.height*100,y2=(p.bottom-palco.top)/palco.height*100;
  $("feixe").style.clipPath=`polygon(50% 91%, ${x1}% ${y1}%, ${x2}% ${y1}%, ${x2}% ${y2}%, ${x1}% ${y2}%)`;
}
async function recalcular(){
  const corpo={largura_m:+$("largura").value,altura_m:+$("altura").value,
    andares:+$("andares").value,colunas:+$("colunas").value,
    lumens:+$("lumens").value,distancia_m:+$("distancia").value,
    throw_ratio:1.6,ambiente:$("ambiente").value};
  $("o-largura").textContent=corpo.largura_m+" m";$("o-altura").textContent=corpo.altura_m+" m";
  $("o-andares").textContent=corpo.andares;$("o-colunas").textContent=corpo.colunas;
  $("o-lumens").textContent=corpo.lumens.toLocaleString("pt-BR")+" lm";
  $("o-distancia").textContent=corpo.distancia_m+" m";
  const r=await fetch("/api/projetar",{method:"POST",
    headers:{"Content-Type":"application/json"},body:JSON.stringify(corpo)});
  dados=await r.json();desenhar();
  $("legenda").textContent=dados.nome+" · "+dados.cenas.length+" cenas · "+dados.analise.duracao_total_s+"s";
}
function mostrarCena(i){
  const c=dados.cenas[i];
  document.querySelectorAll(".quadro-cena").forEach((el,j)=>el.classList.toggle("ativa",j===i));
  for(const z of dados.zonas){const el=$("zona-"+z.nome);if(!el)continue;
    const ativa=c.zonas.includes(z.nome);
    el.classList.toggle("apagada",!ativa);
    el.style.opacity=ativa?(0.25+0.65*c.intensidade_pct/100):"";}
  $("legenda").textContent="cena "+(i+1)+"/"+dados.cenas.length+" · "+c.nome+
    " ("+c.transicao+", "+c.intensidade_pct+"%) — "+c.zonas.join(" + ");
}
function parar(){tocando=false;timers.forEach(clearTimeout);timers=[];
  document.querySelectorAll(".quadro-cena").forEach(el=>el.classList.remove("ativa"));
  document.querySelectorAll(".zona").forEach(el=>{el.classList.remove("apagada");el.style.opacity="";});}
$("tocar").onclick=()=>{parar();tocando=true;let t=0;
  dados.cenas.forEach((c,i)=>{timers.push(setTimeout(()=>{if(tocando)mostrarCena(i);},t));
    t+=Math.max(1400,c.duracao_s*260);});
  timers.push(setTimeout(()=>{if(tocando){parar();
    $("legenda").textContent="fim do storyboard — o prédio volta a ser prédio.";}},t+400));};
$("parar").onclick=parar;
for(const id of ["largura","altura","andares","colunas","lumens","distancia","ambiente"])
  $(id).addEventListener("input",()=>{parar();recalcular();});
window.addEventListener("resize",ajustarFeixe);
(async()=>{dados=await (await fetch("/api/demo")).json();
  $("largura").value=dados.fachada.largura_m;$("altura").value=dados.fachada.altura_m;
  $("andares").value=dados.fachada.andares;$("colunas").value=dados.fachada.colunas;
  $("lumens").value=dados.projetor.lumens;$("distancia").value=dados.projetor.distancia_m;
  await recalcular();})();
</script></body></html>
"##;

fn num(corpo: &nucleo::Json, chaves: &[&str], padrao: f64) -> f64 {
    chaves.iter().find_map(|c| corpo.get(c).and_then(|v| v.num())).unwrap_or(padrao)
}

/// Aceita o projeto completo (com "zonas") ou os parâmetros simples da
/// página (largura_m, altura_m, andares, colunas, lumens, distancia_m…).
fn projeto_do_corpo(corpo: &str) -> Result<nucleo::Projeto, String> {
    let raiz = nucleo::parse_json(corpo)?;
    if raiz.get("zonas").is_some() {
        return nucleo::projeto_de_json(corpo);
    }
    let fachada = Fachada {
        largura_m: num(&raiz, &["largura_m", "largura"], 20.0),
        altura_m: num(&raiz, &["altura_m", "altura"], 24.0),
        andares: num(&raiz, &["andares"], 8.0) as u32,
        colunas: num(&raiz, &["colunas"], 6.0) as u32,
    };
    let projetor = Projetor {
        lumens: num(&raiz, &["lumens"], 32000.0),
        distancia_m: num(&raiz, &["distancia_m", "distancia"], 32.0),
        throw_ratio: num(&raiz, &["throw_ratio"], 1.6),
        altura_m: num(&raiz, &["altura_projetor_m"], 1.2),
    };
    let ambiente = raiz.get("ambiente").and_then(|v| v.txt()).unwrap_or("noite");
    let projeto = nucleo::projeto_padrao(fachada, projetor, ambiente);
    projeto.validar()?;
    Ok(projeto)
}

/// Roteador puro (testável sem socket): (status, tipo, corpo).
pub fn tratar(metodo: &str, caminho: &str, corpo: &str) -> (u16, &'static str, String) {
    match (metodo, caminho) {
        ("GET", "/") => (200, "text/html; charset=utf-8", PAGINA.to_string()),
        ("GET", "/api/health") => (
            200,
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara885\",\"porta\":8850}".into(),
        ),
        ("GET", "/api/demo") => (
            200,
            "application/json; charset=utf-8",
            nucleo::projeto_json(&nucleo::demo()),
        ),
        ("POST", "/api/projetar") => match projeto_do_corpo(corpo) {
            Ok(p) => (200, "application/json; charset=utf-8", nucleo::projeto_json(&p)),
            Err(e) => (400, "application/json; charset=utf-8",
                       format!("{{\"erro\":\"{}\"}}", nucleo::esc(&e))),
        },
        _ => (404, "application/json; charset=utf-8",
              "{\"erro\":\"rota não encontrada\"}".into()),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 885 Projeção Mapeada em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        let mut fluxo = match fluxo {
            Ok(f) => f,
            Err(_) => continue,
        };
        std::thread::spawn(move || {
            let mut buf = [0u8; 65536];
            let lidos = fluxo.read(&mut buf).unwrap_or(0);
            let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
            let mut linhas = pedido.lines();
            let primeira = linhas.next().unwrap_or("");
            let mut partes = primeira.split_whitespace();
            let metodo = partes.next().unwrap_or("GET");
            let caminho = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
            let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("");
            let (status, tipo, resposta) = tratar(metodo, caminho, corpo);
            let cabecalho = format!(
                "HTTP/1.1 {status} OK\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                resposta.len());
            let _ = fluxo.write_all(cabecalho.as_bytes());
            let _ = fluxo.write_all(resposta.as_bytes());
        });
    }
    Ok(())
}
