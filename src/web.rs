//! UI-objeto do ARA 524: uma pasta de portfólio de papel kraft com
//! divisórias (Currículo · Vagas · Funil · Entrevista), folhas pautadas
//! e clipes. Servidor HTTP mínimo só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{analisar_curriculo, compatibilidade, VERSAO};

pub const PORTA_PADRAO: u16 = 5240;

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 524 — Carreira · pasta de portfólio</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;
background:radial-gradient(ellipse at 50% 25%,#6b5a43,#453826 78%);color:#3d2c18;
min-height:100vh;padding:26px 14px 42px}
h1{color:#f5ecd7;text-align:center;margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#ddd0ae;text-align:center;margin:6px 0 20px;font-style:italic}
.pasta{max-width:880px;margin:0 auto;background:linear-gradient(#c8a06a,#b3894f);
border:3px solid #7a5a30;border-radius:6px 14px 14px 14px;padding:16px 20px 20px;
box-shadow:0 18px 42px rgba(0,0,0,.5);position:relative}
.pasta:before{content:"";position:absolute;top:-22px;left:-3px;width:300px;height:24px;
background:#c8a06a;border:3px solid #7a5a30;border-bottom:none;border-radius:10px 22px 0 0}
.etiqueta{background:#f5ecd7;border:1px dashed #7a5a30;text-align:center;
padding:6px;font-variant:small-caps;letter-spacing:3px;font-weight:bold;
margin-bottom:14px;transform:rotate(-.4deg)}
.divisorias{display:flex;gap:6px;flex-wrap:wrap}
.aba{font:inherit;font-size:15px;padding:8px 18px 11px;cursor:pointer;
border:2px solid #8a6a3d;border-bottom:none;border-radius:10px 10px 0 0;
background:#e3c896;color:#5d4429}
.aba.ativa{background:#fffaf0;font-weight:bold;transform:translateY(2px)}
.folha{background:repeating-linear-gradient(#fffaf0 0 27px,#e8dfc8 27px 28px);
border:2px solid #8a6a3d;border-radius:3px;padding:24px 28px 20px;position:relative;
box-shadow:3px 4px 0 rgba(0,0,0,.2);min-height:380px}
.clipe{position:absolute;top:-14px;right:44px;width:20px;height:52px;
border:4px solid #9aa3ab;border-radius:12px;background:transparent;
box-shadow:inset 0 0 0 3px #fffaf0}
.folha h2{margin:0 0 12px;font-variant:small-caps;letter-spacing:2px;font-size:20px}
textarea{width:100%;height:220px;font:14px/1.5 Georgia,serif;padding:10px;
border:1px solid #c9b586;border-radius:3px;background:rgba(255,255,255,.65)}
button.acao{font:inherit;font-size:15px;padding:8px 18px;margin-top:10px;cursor:pointer;
background:#2e6f5e;color:#fff;border:2px solid #1f4d40;border-radius:20px}
.nota{font-size:44px;font-weight:bold;color:#2e6f5e}
.linha{display:flex;justify-content:space-between;gap:14px;
border-bottom:1px dashed #c9b586;padding:6px 2px;font-size:15px}
.carimbo{display:inline-block;border:3px solid #b3402e;color:#b3402e;font-weight:bold;
padding:2px 10px;transform:rotate(-4deg);border-radius:4px;letter-spacing:2px}
.barra{background:#e8dfc8;border:1px solid #c9b586;height:18px;border-radius:9px;
overflow:hidden;flex:1}.barra i{display:block;height:100%;background:#2e6f5e}
.vaga{display:flex;align-items:center;gap:12px;padding:8px 0;
border-bottom:1px dashed #c9b586}
.vaga .quem{width:250px}.vaga b{width:64px;text-align:right}
.chips{display:flex;gap:7px;flex-wrap:wrap;margin:8px 0 14px}
.chip{font:inherit;font-size:13px;padding:4px 12px;border-radius:14px;cursor:pointer;
border:2px solid #8a6a3d;background:#f5ecd7;color:#5d4429}
.chip.tem{background:#2e6f5e;color:#fff;border-color:#1f4d40}
table{width:100%;border-collapse:collapse;font-size:15px}
td,th{padding:6px 8px;border-bottom:1px dashed #c9b586;text-align:left}
.alerta{color:#b3402e;font-weight:bold}
.check{display:block;padding:7px 2px;border-bottom:1px dashed #c9b586;font-size:15px;
cursor:pointer}.check input{margin-right:9px;transform:scale(1.25)}
.rodape{text-align:center;color:#d8c69c;margin-top:20px;font-size:13px;font-style:italic}
.oculta{display:none}
</style></head><body>
<h1>ARA 524 — Carreira</h1>
<p class="sub">sua pasta de portfólio: currículo, vagas e entrevistas em ordem ·
100% local</p>
<div class="pasta">
  <div class="etiqueta">Pasta de Portfólio · uso pessoal · não circular</div>
  <div class="divisorias" id="abas"></div>
  <div class="folha"><div class="clipe"></div><div id="conteudo">abrindo a pasta…</div></div>
</div>
<p class="rodape">nenhuma vaga “ao vivo”, nenhuma IA fingida: os dados são os seus,
guardados nesta máquina</p>
<script>
let dados=null, aba="Currículo", habilidades=new Set();
const $=id=>document.getElementById(id);
const pct=v=>String(v).replace(".",",")+"%";
async function carregar(){
  dados=await (await fetch("/api/demo")).json();
  habilidades=new Set(dados.habilidades);
  montarAbas(); mostrar();
}
function montarAbas(){
  $("abas").innerHTML=["Currículo","Vagas","Funil","Entrevista"].map(a=>
    `<button class="aba ${a===aba?"ativa":""}" data-aba="${a}">${a}</button>`).join("");
  document.querySelectorAll(".aba").forEach(b=>b.onclick=()=>{
    aba=b.dataset.aba; montarAbas(); mostrar();});
}
function mostrar(){
  if(aba==="Currículo") folhaCurriculo(dados.curriculo, dados.curriculo_texto);
  else if(aba==="Vagas") folhaVagas();
  else if(aba==="Funil") folhaFunil();
  else folhaEntrevista();
}
function folhaCurriculo(a, texto){
  $("conteudo").innerHTML=`<h2>Currículo — análise honesta</h2>
  <div style="display:flex;gap:26px;align-items:center">
    <div class="nota">${String(a.nota).replace(".",",")}</div>
    <div><div class="linha"><span>palavras</span><b>${a.palavras}</b></div>
    <div class="linha"><span>itens quantificados</span>
      <b>${a.itens_quantificados}/${a.itens} (${pct(a.pct_quantificado)})</b></div>
    <div class="linha"><span>verbos de ação distintos</span><b>${a.verbos_acao}</b></div>
    <div class="linha"><span>seções</span><b>${a.secoes_presentes.join(", ")}</b></div>
    ${a.secoes_faltantes.length?`<p><span class="carimbo">FALTA: ${
      a.secoes_faltantes.join(", ").toUpperCase()}</span></p>`:""}
    </div></div>
  <h2 style="margin-top:16px">Sugestões da pasta</h2>
  ${a.sugestoes.map(s=>`<div class="linha"><span>✎ ${s}</span></div>`).join("")}
  <h2 style="margin-top:16px">Cole o seu currículo e analise aqui mesmo</h2>
  <textarea id="texto">${texto.replace(/</g,"&lt;")}</textarea>
  <button class="acao" id="analisar">Analisar nesta máquina</button>`;
  $("analisar").onclick=async()=>{
    const r=await (await fetch("/api/curriculo",{method:"POST",
      headers:{"Content-Type":"application/json"},
      body:JSON.stringify({texto:$("texto").value})})).json();
    folhaCurriculo(r, $("texto").value);
  };
}
async function folhaVagas(){
  const todas=[...new Set([...dados.habilidades,
    ...dados.vagas.flatMap(v=>[...v.tem,...v.faltam])])].sort();
  let html=`<h2>Vagas guardadas na pasta</h2>
  <p>Toque nas suas habilidades para ligar/desligar e veja a cobertura mudar:</p>
  <div class="chips">${todas.map(h=>
    `<button class="chip ${habilidades.has(h)?"tem":""}" data-h="${h}">${h}</button>`
    ).join("")}</div><div id="lista-vagas"></div>`;
  $("conteudo").innerHTML=html;
  document.querySelectorAll(".chip").forEach(c=>c.onclick=()=>{
    habilidades.has(c.dataset.h)?habilidades.delete(c.dataset.h)
      :habilidades.add(c.dataset.h);
    folhaVagas();});
  const linhas=[];
  for(const v of dados.vagas){
    const r=await (await fetch("/api/match",{method:"POST",
      headers:{"Content-Type":"application/json"},
      body:JSON.stringify({empresa:v.empresa,cargo:v.cargo,
        requisitos:[...v.tem,...v.faltam],habilidades:[...habilidades]})})).json();
    linhas.push(`<div class="vaga"><span class="quem"><b>${r.empresa}</b><br>${
      r.cargo}<br><small>falta: ${r.faltam.join(", ")||"nada 🎉"}</small></span>
      <span class="barra"><i style="width:${r.cobertura_pct}%"></i></span>
      <b>${pct(r.cobertura_pct)}</b></div>`);
  }
  $("lista-vagas").innerHTML=linhas.join("");
}
function folhaFunil(){
  const f=dados.funil;
  $("conteudo").innerHTML=`<h2>Funil de candidaturas (${f.total})</h2>
  ${f.alcancaram.map(e=>`<div class="vaga"><span class="quem">${e.etapa}</span>
    <span class="barra"><i style="width:${100*e.candidaturas/f.total}%"></i></span>
    <b>${e.candidaturas}</b></div>`).join("")}
  <div class="linha"><span>taxa de resposta (chegou à triagem)</span>
    <b>${pct(f.taxa_resposta_pct)}</b></div>
  <div class="linha"><span>conversões</span><b>${
    f.conversao_pct.map(c=>c.passo+" "+pct(c.pct)).join(" · ")}</b></div>
  <div class="linha"><span>ativas / rejeitadas / ofertas</span>
    <b>${f.ativas} / ${f.rejeitadas} / ${f.ofertas}</b></div>
  <h2 style="margin-top:16px">Follow-ups vencidos (&gt; 7 dias de silêncio)</h2>
  ${f.follow_ups.length?f.follow_ups.map(u=>
    `<div class="linha"><span class="alerta">☎ ${u.empresa}</span>
     <b>${u.dias_sem_contato} dias sem contato</b></div>`).join("")
    :"<p>nenhum — pasta em dia.</p>"}
  <h2 style="margin-top:16px">Candidaturas</h2>
  <table><tr><th>empresa</th><th>cargo</th><th>etapa</th><th>status</th></tr>
  ${dados.candidaturas.map(c=>`<tr><td>${c.empresa}</td><td>${c.cargo}</td>
    <td>${c.etapa}</td><td>${c.status}</td></tr>`).join("")}</table>`;
}
function folhaEntrevista(){
  const v=dados.vagas[0];
  $("conteudo").innerHTML=`<h2>Preparação — ${v.empresa}</h2>
  <p>${v.cargo} · cobertura atual <b>${pct(v.cobertura_pct)}</b>${
    v.faltam.length?` · estudar: ${v.faltam.join(", ")}`:""}</p>
  ${dados.plano_entrevista.map(i=>
    `<label class="check"><input type="checkbox">${i}</label>`).join("")}`;
}
carregar();
</script></body></html>
"#;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 { "200 OK" } else if codigo == 404 { "404 Not Found" } else { "400 Bad Request" };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    // lê cabeçalhos e corpo conforme Content-Length
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream, 200, "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ARA 524 Carreira\",\"versao\":{}}}", escapar(VERSAO)),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/curriculo") => match json::analisar(corpo)
            .and_then(|v| {
                v.get("texto")
                    .and_then(|t| t.texto())
                    .map(str::to_string)
                    .ok_or_else(|| "informe {\"texto\": \"...\"}".to_string())
            }) {
            Ok(texto_cv) => responder(
                &mut stream, 200, "application/json; charset=utf-8",
                &analisar_curriculo(&texto_cv).json(),
            ),
            Err(e) => responder(
                &mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", escapar(&e)),
            ),
        },
        ("POST", "/api/match") => match json::analisar(corpo) {
            Ok(v) => {
                let empresa = v.get("empresa").and_then(|x| x.texto()).unwrap_or("?");
                let cargo = v.get("cargo").and_then(|x| x.texto()).unwrap_or("?");
                let requisitos = v.get("requisitos").map(|r| r.textos()).unwrap_or_default();
                let habilidades = v.get("habilidades").map(|h| h.textos()).unwrap_or_default();
                responder(
                    &mut stream, 200, "application/json; charset=utf-8",
                    &compatibilidade(empresa, cargo, &requisitos, &habilidades).json(),
                );
            }
            Err(e) => responder(
                &mut stream, 400, "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", escapar(&e)),
            ),
        },
        _ => responder(
            &mut stream, 404, "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 524 Carreira em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
