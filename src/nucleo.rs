//! Núcleo do ARA 524 Carreira: análise de currículo, compatibilidade com
//! vagas, funil de candidaturas e plano de entrevista. Tudo local e
//! determinístico — nenhuma vaga "ao vivo", nenhuma IA fingida: os dados
//! são os que você cola ou guarda nos arquivos de exemplo.

use crate::json::{escapar, lista_textos, Valor};

pub const VERSAO: &str = "1.0.0";
pub const HOJE_DEMO: &str = "2026-12-15";

/// Minúsculas sem acentos, para comparar textos em português.
pub fn normalizar(s: &str) -> String {
    s.chars()
        .map(|c| match c.to_lowercase().next().unwrap_or(c) {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            outro => outro,
        })
        .collect()
}

fn arred1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

pub fn fmt1(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}

// ---------------------------------------------------------------- currículo

const SECOES: [(&str, &[&str]); 7] = [
    ("resumo", &["resumo", "objetivo", "sobre"]),
    ("experiência", &["experiencia", "historico profissional"]),
    ("formação", &["formacao", "educacao", "escolaridade"]),
    ("habilidades", &["habilidades", "competencias", "tecnologias"]),
    ("projetos", &["projetos", "portfolio"]),
    ("idiomas", &["idiomas", "linguas"]),
    ("certificações", &["certificacoes", "certificados", "cursos"]),
];
const ESSENCIAIS: [&str; 5] = ["resumo", "experiência", "formação", "habilidades", "projetos"];

const VERBOS_ACAO: &[&str] = &[
    "desenvolvi", "implementei", "liderei", "reduzi", "aumentei", "automatizei",
    "criei", "entreguei", "otimizei", "coordenei", "analisei", "projetei",
    "migrei", "treinei", "negociei", "vendi", "atendi", "organizei",
    "melhorei", "lancei", "construi", "documentei", "implantei", "gerenciei",
];

#[derive(Debug, Clone, PartialEq)]
pub struct AnaliseCurriculo {
    pub palavras: usize,
    pub secoes_presentes: Vec<String>,
    pub secoes_faltantes: Vec<String>,
    pub itens: usize,
    pub itens_quantificados: usize,
    pub pct_quantificado: f64,
    pub verbos_acao: usize,
    pub tem_email: bool,
    pub tem_telefone: bool,
    pub nota: f64,
    pub sugestoes: Vec<String>,
}

/// Nota de 0 a 100 por rubrica aberta e documentada:
/// seções essenciais 40 (5 × 8) · itens quantificados até 25 ·
/// verbos de ação até 20 (2 por verbo distinto, teto 10) ·
/// contato 10 (e-mail 5 + telefone 5) · tamanho saudável 5 (150–900 palavras).
pub fn analisar_curriculo(texto: &str) -> AnaliseCurriculo {
    let palavras = texto.split_whitespace().count();
    let linhas: Vec<&str> = texto.lines().collect();
    let norm = normalizar(texto);

    let mut presentes = Vec::new();
    for (nome, apelidos) in SECOES {
        let achou = linhas.iter().any(|l| {
            let ln = normalizar(l.trim().trim_end_matches(':'));
            apelidos.iter().any(|a| ln == *a || ln.starts_with(&format!("{a} ")))
        });
        if achou {
            presentes.push(nome.to_string());
        }
    }
    let faltantes: Vec<String> = ESSENCIAIS
        .iter()
        .filter(|e| !presentes.iter().any(|p| p == *e))
        .map(|e| e.to_string())
        .collect();

    let itens_linhas: Vec<&&str> = linhas
        .iter()
        .filter(|l| {
            let t = l.trim_start();
            t.starts_with('-') || t.starts_with('•') || t.starts_with('*')
        })
        .collect();
    let itens = itens_linhas.len();
    let quantificados = itens_linhas
        .iter()
        .filter(|l| l.chars().any(|c| c.is_ascii_digit()))
        .count();
    let pct = if itens > 0 {
        arred1(100.0 * quantificados as f64 / itens as f64)
    } else {
        0.0
    };

    let verbos = VERBOS_ACAO
        .iter()
        .filter(|v| norm.split(|c: char| !c.is_alphabetic()).any(|p| p == **v))
        .count();

    let tem_email = texto.split_whitespace().any(|t| {
        t.contains('@') && t.rsplit('@').next().map_or(false, |d| d.contains('.'))
    });
    let tem_telefone = linhas.iter().any(|l| {
        l.chars().filter(|c| c.is_ascii_digit()).count() >= 10
            && !l.to_lowercase().contains("cep")
    });

    let nota_secoes = 8.0 * (ESSENCIAIS.len() - faltantes.len()) as f64;
    let nota_quant = 25.0 * pct / 100.0;
    let nota_verbos = (verbos.min(10) * 2) as f64;
    let nota_contato = (if tem_email { 5.0 } else { 0.0 })
        + (if tem_telefone { 5.0 } else { 0.0 });
    let nota_tamanho = if (150..=900).contains(&palavras) { 5.0 } else { 0.0 };
    let nota = arred1(nota_secoes + nota_quant + nota_verbos + nota_contato + nota_tamanho);

    let mut sugestoes = Vec::new();
    for f in &faltantes {
        sugestoes.push(format!("adicione uma seção de {f}"));
    }
    if itens > 0 && pct < 60.0 {
        sugestoes.push(format!(
            "quantifique mais resultados: só {}% dos itens têm números",
            fmt1(pct)
        ));
    }
    if verbos < 6 {
        sugestoes.push("comece os itens com verbos de ação (desenvolvi, reduzi, liderei…)".into());
    }
    if !tem_email {
        sugestoes.push("inclua um e-mail de contato".into());
    }
    if !tem_telefone {
        sugestoes.push("inclua um telefone de contato".into());
    }
    if palavras < 150 {
        sugestoes.push("currículo muito curto: detalhe a experiência".into());
    } else if palavras > 900 {
        sugestoes.push("currículo longo: mire em 1–2 páginas (até ~900 palavras)".into());
    }
    if sugestoes.is_empty() {
        sugestoes.push("estrutura sólida — revise ortografia e adapte às palavras da vaga".into());
    }

    AnaliseCurriculo {
        palavras,
        secoes_presentes: presentes,
        secoes_faltantes: faltantes,
        itens,
        itens_quantificados: quantificados,
        pct_quantificado: pct,
        verbos_acao: verbos,
        tem_email,
        tem_telefone,
        nota,
        sugestoes,
    }
}

impl AnaliseCurriculo {
    pub fn json(&self) -> String {
        format!(
            "{{\"palavras\":{},\"secoes_presentes\":{},\"secoes_faltantes\":{},\"itens\":{},\"itens_quantificados\":{},\"pct_quantificado\":{},\"verbos_acao\":{},\"tem_email\":{},\"tem_telefone\":{},\"nota\":{},\"sugestoes\":{}}}",
            self.palavras,
            lista_textos(&self.secoes_presentes),
            lista_textos(&self.secoes_faltantes),
            self.itens,
            self.itens_quantificados,
            self.pct_quantificado,
            self.verbos_acao,
            self.tem_email,
            self.tem_telefone,
            self.nota,
            lista_textos(&self.sugestoes),
        )
    }
}

// -------------------------------------------------------------------- vagas

#[derive(Debug, Clone, PartialEq)]
pub struct Compatibilidade {
    pub empresa: String,
    pub cargo: String,
    pub requisitos: usize,
    pub tem: Vec<String>,
    pub faltam: Vec<String>,
    pub cobertura_pct: f64,
}

/// Compara requisitos da vaga com as suas habilidades (sem acento/caixa).
pub fn compatibilidade(
    empresa: &str,
    cargo: &str,
    requisitos: &[String],
    habilidades: &[String],
) -> Compatibilidade {
    let minhas: Vec<String> = habilidades.iter().map(|h| normalizar(h.trim())).collect();
    let mut tem = Vec::new();
    let mut faltam = Vec::new();
    for r in requisitos {
        if minhas.contains(&normalizar(r.trim())) {
            tem.push(r.clone());
        } else {
            faltam.push(r.clone());
        }
    }
    let cobertura = if requisitos.is_empty() {
        100.0
    } else {
        arred1(100.0 * tem.len() as f64 / requisitos.len() as f64)
    };
    Compatibilidade {
        empresa: empresa.to_string(),
        cargo: cargo.to_string(),
        requisitos: requisitos.len(),
        tem,
        faltam,
        cobertura_pct: cobertura,
    }
}

impl Compatibilidade {
    pub fn json(&self) -> String {
        format!(
            "{{\"empresa\":{},\"cargo\":{},\"requisitos\":{},\"tem\":{},\"faltam\":{},\"cobertura_pct\":{}}}",
            escapar(&self.empresa),
            escapar(&self.cargo),
            self.requisitos,
            lista_textos(&self.tem),
            lista_textos(&self.faltam),
            self.cobertura_pct,
        )
    }
}

pub fn vagas_do_json(v: &Valor) -> Result<(Vec<String>, Vec<Compatibilidade>), String> {
    let habilidades = v
        .get("habilidades")
        .map(|h| h.textos())
        .ok_or("arquivo de vagas precisa de \"habilidades\": [...]")?;
    let vagas = v
        .get("vagas")
        .and_then(|x| x.lista())
        .ok_or("arquivo de vagas precisa de \"vagas\": [...]")?;
    let mut saida = Vec::new();
    for vaga in vagas {
        let empresa = vaga.get("empresa").and_then(|x| x.texto()).unwrap_or("?");
        let cargo = vaga.get("cargo").and_then(|x| x.texto()).unwrap_or("?");
        let requisitos = vaga.get("requisitos").map(|r| r.textos()).unwrap_or_default();
        saida.push(compatibilidade(empresa, cargo, &requisitos, &habilidades));
    }
    saida.sort_by(|a, b| b.cobertura_pct.partial_cmp(&a.cobertura_pct).unwrap());
    Ok((habilidades, saida))
}

// -------------------------------------------------------------------- funil

pub const ETAPAS: [&str; 5] = ["aplicada", "triagem", "entrevista", "final", "oferta"];

/// Dias desde 1970-01-01 (algoritmo civil de Howard Hinnant).
pub fn dias_desde_epoch(iso: &str) -> Result<i64, String> {
    let partes: Vec<&str> = iso.split('-').collect();
    if partes.len() != 3 {
        return Err(format!("data inválida (esperado AAAA-MM-DD): {iso}"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| format!("ano inválido: {iso}"))?;
    let mes: i64 = partes[1].parse().map_err(|_| format!("mês inválido: {iso}"))?;
    let dia: i64 = partes[2].parse().map_err(|_| format!("dia inválido: {iso}"))?;
    if !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
        return Err(format!("data fora do calendário: {iso}"));
    }
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Candidatura {
    pub empresa: String,
    pub cargo: String,
    pub etapa: String,
    pub status: String,
    pub aplicada_em: String,
    pub ultima_interacao: String,
}

pub fn candidaturas_do_json(v: &Valor) -> Result<Vec<Candidatura>, String> {
    let lista = v.lista().ok_or("candidaturas: esperado uma lista JSON")?;
    let mut saida = Vec::new();
    for c in lista {
        let campo = |nome: &str| {
            c.get(nome)
                .and_then(|x| x.texto())
                .map(str::to_string)
                .ok_or_else(|| format!("candidatura sem campo \"{nome}\""))
        };
        let etapa = campo("etapa")?;
        if !ETAPAS.contains(&etapa.as_str()) {
            return Err(format!("etapa desconhecida: {etapa} (use {})", ETAPAS.join("/")));
        }
        saida.push(Candidatura {
            empresa: campo("empresa")?,
            cargo: campo("cargo")?,
            etapa,
            status: campo("status")?,
            aplicada_em: campo("aplicada_em")?,
            ultima_interacao: campo("ultima_interacao")?,
        });
    }
    Ok(saida)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Funil {
    pub total: usize,
    pub alcancaram: Vec<(String, usize)>,
    pub conversao_pct: Vec<(String, f64)>,
    pub taxa_resposta_pct: f64,
    pub ofertas: usize,
    pub rejeitadas: usize,
    pub ativas: usize,
    pub follow_ups: Vec<(String, i64)>,
    pub dias_medios_ativas: f64,
}

pub fn analisar_funil(candidaturas: &[Candidatura], hoje: &str) -> Result<Funil, String> {
    let hoje_dias = dias_desde_epoch(hoje)?;
    let indice = |etapa: &str| ETAPAS.iter().position(|e| *e == etapa).unwrap_or(0);
    let mut alcancaram = Vec::new();
    for (i, etapa) in ETAPAS.iter().enumerate() {
        let n = candidaturas.iter().filter(|c| indice(&c.etapa) >= i).count();
        alcancaram.push((etapa.to_string(), n));
    }
    let mut conversao = Vec::new();
    for i in 1..ETAPAS.len() {
        let anterior = alcancaram[i - 1].1;
        let pct = if anterior > 0 {
            arred1(100.0 * alcancaram[i].1 as f64 / anterior as f64)
        } else {
            0.0
        };
        conversao.push((format!("{} → {}", ETAPAS[i - 1], ETAPAS[i]), pct));
    }
    let total = candidaturas.len();
    let taxa_resposta = if total > 0 {
        arred1(100.0 * alcancaram[1].1 as f64 / total as f64)
    } else {
        0.0
    };
    let mut follow_ups = Vec::new();
    let mut soma_dias_ativas = 0i64;
    let mut ativas = 0usize;
    for c in candidaturas {
        if c.status == "ativa" {
            ativas += 1;
            soma_dias_ativas += hoje_dias - dias_desde_epoch(&c.aplicada_em)?;
            let silencio = hoje_dias - dias_desde_epoch(&c.ultima_interacao)?;
            if silencio > 7 {
                follow_ups.push((c.empresa.clone(), silencio));
            }
        }
    }
    follow_ups.sort_by(|a, b| b.1.cmp(&a.1));
    Ok(Funil {
        total,
        alcancaram,
        conversao_pct: conversao,
        taxa_resposta_pct: taxa_resposta,
        ofertas: candidaturas.iter().filter(|c| c.status == "oferta").count(),
        rejeitadas: candidaturas.iter().filter(|c| c.status == "rejeitada").count(),
        ativas,
        follow_ups,
        dias_medios_ativas: if ativas > 0 {
            arred1(soma_dias_ativas as f64 / ativas as f64)
        } else {
            0.0
        },
    })
}

impl Funil {
    pub fn json(&self) -> String {
        let alc: Vec<String> = self
            .alcancaram
            .iter()
            .map(|(e, n)| format!("{{\"etapa\":{},\"candidaturas\":{}}}", escapar(e), n))
            .collect();
        let conv: Vec<String> = self
            .conversao_pct
            .iter()
            .map(|(e, p)| format!("{{\"passo\":{},\"pct\":{}}}", escapar(e), p))
            .collect();
        let follow: Vec<String> = self
            .follow_ups
            .iter()
            .map(|(e, d)| format!("{{\"empresa\":{},\"dias_sem_contato\":{}}}", escapar(e), d))
            .collect();
        format!(
            "{{\"total\":{},\"alcancaram\":[{}],\"conversao_pct\":[{}],\"taxa_resposta_pct\":{},\"ofertas\":{},\"rejeitadas\":{},\"ativas\":{},\"follow_ups\":[{}],\"dias_medios_ativas\":{}}}",
            self.total,
            alc.join(","),
            conv.join(","),
            self.taxa_resposta_pct,
            self.ofertas,
            self.rejeitadas,
            self.ativas,
            follow.join(","),
            self.dias_medios_ativas,
        )
    }
}

/// Checklist de preparação a partir do que falta para a vaga-alvo.
pub fn plano_entrevista(vaga: &Compatibilidade) -> Vec<String> {
    let mut itens = vec![
        format!("reler a descrição de {} ({}) e sublinhar os requisitos", vaga.cargo, vaga.empresa),
        "preparar 3 histórias no formato STAR (situação, tarefa, ação, resultado)".into(),
        "ensaiar a resposta de \"fale de você\" em até 2 minutos".into(),
    ];
    for falta in &vaga.faltam {
        itens.push(format!(
            "estudar o básico de {falta} e preparar uma resposta honesta sobre o nível atual"
        ));
    }
    itens.push("preparar 3 perguntas sobre o time, o produto e os próximos 90 dias".into());
    itens.push("confirmar horário, link/endereço e deixar o currículo impresso ou aberto".into());
    itens
}
