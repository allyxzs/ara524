//! CLI do ARA 524 Carreira: demo, curriculo, vagas, funil, grafico, serve.

use std::process::ExitCode;

use ara524::exemplo::demo_json;
use ara524::grafico::grafico_svg;
use ara524::json;
use ara524::nucleo::{
    analisar_curriculo, analisar_funil, candidaturas_do_json, fmt1, vagas_do_json,
    HOJE_DEMO, VERSAO,
};
use ara524::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 524 · Carreira — sua pasta de portfólio: currículo, vagas e entrevistas em ordem
Análise de currículo, compatibilidade com vagas e funil de candidaturas, 100% local.

Uso:
  ara524 demo                    demonstração determinística offline (JSON)
  ara524 curriculo <arquivo>     analisa um currículo em texto puro
  ara524 vagas <arquivo.json>    cobertura das vagas do arquivo (habilidades + vagas)
  ara524 funil <arquivo.json> [--hoje AAAA-MM-DD]
                                 funil de candidaturas e follow-ups vencidos
  ara524 grafico [caminho]       gera o SVG do funil (padrão: assets/grafico.svg)
  ara524 serve [porta]           pasta de portfólio em http://127.0.0.1:5240/
  ara524 --version | --help

Exemplos:
  ara524 curriculo exemplo/curriculo.txt
  ara524 vagas exemplo/vagas.json
  ara524 funil exemplo/candidaturas.json --hoje 2026-12-15

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1, não há vagas
\"ao vivo\" nem IA fingida — os dados são os que você guarda nos arquivos.
Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn ler(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara524 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "curriculo" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara524 curriculo <arquivo>");
            };
            match ler(caminho) {
                Ok(texto) => {
                    let a = analisar_curriculo(&texto);
                    println!("Currículo: {} palavras · nota {}/100", a.palavras, fmt1(a.nota));
                    println!("seções: {}", a.secoes_presentes.join(", "));
                    if !a.secoes_faltantes.is_empty() {
                        println!("faltam: {}", a.secoes_faltantes.join(", "));
                    }
                    println!(
                        "itens quantificados: {}/{} ({}%) · verbos de ação: {}",
                        a.itens_quantificados,
                        a.itens,
                        fmt1(a.pct_quantificado),
                        a.verbos_acao
                    );
                    for s in &a.sugestoes {
                        println!("✎ {s}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "vagas" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara524 vagas <arquivo.json>");
            };
            let resultado = ler(caminho)
                .and_then(|t| json::analisar(&t))
                .and_then(|v| vagas_do_json(&v));
            match resultado {
                Ok((habilidades, vagas)) => {
                    println!("Suas habilidades: {}", habilidades.join(", "));
                    for v in &vagas {
                        println!(
                            "{} — {}: {}% de cobertura (falta: {})",
                            v.empresa,
                            v.cargo,
                            fmt1(v.cobertura_pct),
                            if v.faltam.is_empty() {
                                "nada".to_string()
                            } else {
                                v.faltam.join(", ")
                            }
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "funil" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara524 funil <arquivo.json> [--hoje AAAA-MM-DD]");
            };
            let hoje = args
                .windows(2)
                .find(|j| j[0] == "--hoje")
                .map(|j| j[1].as_str())
                .unwrap_or(HOJE_DEMO);
            let resultado = ler(caminho)
                .and_then(|t| json::analisar(&t))
                .and_then(|v| candidaturas_do_json(&v))
                .and_then(|c| analisar_funil(&c, hoje));
            match resultado {
                Ok(f) => {
                    println!("Funil ({hoje}): {} candidaturas", f.total);
                    for (etapa, n) in &f.alcancaram {
                        println!("  {etapa}: {n}");
                    }
                    println!(
                        "taxa de resposta {}% · ativas {} · rejeitadas {} · ofertas {}",
                        fmt1(f.taxa_resposta_pct),
                        f.ativas,
                        f.rejeitadas,
                        f.ofertas
                    );
                    for (empresa, dias) in &f.follow_ups {
                        println!("☎ follow-up vencido: {empresa} ({dias} dias sem contato)");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
