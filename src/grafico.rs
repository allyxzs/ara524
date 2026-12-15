//! Gráfico SVG do funil de candidaturas da demo, gerado pelo próprio
//! código do agente (determinístico byte a byte).

use crate::json;
use crate::nucleo::{analisar_funil, candidaturas_do_json, HOJE_DEMO};

pub fn grafico_svg() -> String {
    let candidaturas = candidaturas_do_json(
        &json::analisar(crate::exemplo::CANDIDATURAS_JSON).expect("exemplo válido"),
    )
    .expect("candidaturas da demo");
    let funil = analisar_funil(&candidaturas, HOJE_DEMO).expect("funil da demo");
    let maior = funil.alcancaram.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
    let cores = ["#7a4a2b", "#96603a", "#b3794a", "#2e6f5e", "#b3402e"];
    let rotulos = ["aplicada", "triagem", "entrevista", "final", "oferta"];
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"360\" \
         viewBox=\"0 0 820 360\">\n",
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#f5ecd7\"/>\n");
    svg.push_str(
        "<text x=\"410\" y=\"34\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"22\" fill=\"#3d2c18\">ARA 524 Carreira — funil de candidaturas</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"56\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"13\" fill=\"#7a5c33\">{} candidaturas da demo · taxa de resposta {}% · \
         gerado pelo próprio código</text>\n",
        funil.total,
        format!("{:.1}", funil.taxa_resposta_pct).replace('.', ",")
    ));
    for (i, ((_, n), cor)) in funil.alcancaram.iter().zip(cores).enumerate() {
        let y = 84 + i * 50;
        let largura = 520.0 * *n as f64 / maior as f64;
        svg.push_str(&format!(
            "<text x=\"170\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia,serif\" \
             font-size=\"16\" fill=\"#3d2c18\">{}</text>\n",
            y + 22,
            rotulos[i]
        ));
        svg.push_str(&format!(
            "<rect x=\"182\" y=\"{y}\" width=\"{largura:.1}\" height=\"32\" fill=\"{cor}\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"16\" \
             font-weight=\"bold\" fill=\"#3d2c18\">{n}</text>\n",
            190.0 + largura,
            y + 22
        ));
    }
    svg.push_str(
        "<text x=\"410\" y=\"348\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"12\" fill=\"#7a5c33\">quantas candidaturas alcançaram cada etapa</text>\n",
    );
    svg.push_str("</svg>\n");
    svg
}
