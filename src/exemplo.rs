//! Dados da demo = os arquivos de `exemplo/` (embutidos na compilação),
//! para a demonstração ser determinística e 100% offline.

use crate::json;
use crate::nucleo::{
    analisar_curriculo, analisar_funil, candidaturas_do_json, plano_entrevista,
    vagas_do_json, HOJE_DEMO,
};

pub const CURRICULO: &str = include_str!("../exemplo/curriculo.txt");
pub const VAGAS_JSON: &str = include_str!("../exemplo/vagas.json");
pub const CANDIDATURAS_JSON: &str = include_str!("../exemplo/candidaturas.json");

/// JSON completo da demo: currículo analisado, vagas ordenadas por
/// cobertura, funil de candidaturas e plano para a melhor vaga.
pub fn demo_json() -> String {
    let analise = analisar_curriculo(CURRICULO);
    let vagas_valor = json::analisar(VAGAS_JSON).expect("exemplo/vagas.json válido");
    let (habilidades, vagas) = vagas_do_json(&vagas_valor).expect("vagas da demo");
    let candidaturas = candidaturas_do_json(
        &json::analisar(CANDIDATURAS_JSON).expect("exemplo/candidaturas.json válido"),
    )
    .expect("candidaturas da demo");
    let funil = analisar_funil(&candidaturas, HOJE_DEMO).expect("funil da demo");
    let plano = plano_entrevista(&vagas[0]);
    let vagas_json: Vec<String> = vagas.iter().map(|v| v.json()).collect();
    let cand_json: Vec<String> = candidaturas
        .iter()
        .map(|c| {
            format!(
                "{{\"empresa\":{},\"cargo\":{},\"etapa\":{},\"status\":{},\"aplicada_em\":{},\"ultima_interacao\":{}}}",
                json::escapar(&c.empresa),
                json::escapar(&c.cargo),
                json::escapar(&c.etapa),
                json::escapar(&c.status),
                json::escapar(&c.aplicada_em),
                json::escapar(&c.ultima_interacao),
            )
        })
        .collect();
    format!(
        "{{\"hoje\":{},\"curriculo_texto\":{},\"curriculo\":{},\"habilidades\":{},\"vagas\":[{}],\"candidaturas\":[{}],\"funil\":{},\"plano_entrevista\":{}}}",
        json::escapar(HOJE_DEMO),
        json::escapar(CURRICULO),
        analise.json(),
        json::lista_textos(&habilidades),
        vagas_json.join(","),
        cand_json.join(","),
        funil.json(),
        json::lista_textos(&plano),
    )
}
