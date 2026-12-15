use ara524::exemplo::{demo_json, CANDIDATURAS_JSON, CURRICULO, VAGAS_JSON};
use ara524::grafico::grafico_svg;
use ara524::json;
use ara524::nucleo::{
    analisar_curriculo, analisar_funil, candidaturas_do_json, compatibilidade,
    dias_desde_epoch, normalizar, plano_entrevista, vagas_do_json, HOJE_DEMO,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn normaliza_acentos_e_caixa() {
    assert_eq!(normalizar("Experiência ÇÃÕ"), "experiencia cao");
}

#[test]
fn curriculo_da_demo() {
    let a = analisar_curriculo(CURRICULO);
    assert_eq!(a.palavras, 158);
    assert_eq!(a.secoes_faltantes, vec!["projetos".to_string()]);
    assert_eq!((a.itens, a.itens_quantificados), (10, 8));
    assert_eq!(a.pct_quantificado, 80.0);
    assert_eq!(a.verbos_acao, 7);
    assert!(a.tem_email && a.tem_telefone);
    // 32 seções + 20 quantificação + 14 verbos + 10 contato + 5 tamanho
    assert_eq!(a.nota, 81.0);
}

#[test]
fn curriculo_vazio_e_fraco() {
    let a = analisar_curriculo("João\nprocuro emprego");
    assert!(a.nota < 20.0);
    assert_eq!(a.secoes_faltantes.len(), 5);
    assert!(!a.sugestoes.is_empty());
}

#[test]
fn compatibilidade_ignora_acento_e_caixa() {
    let c = compatibilidade(
        "X",
        "Dev",
        &["Python".into(), "testes automatizados".into(), "Kafka".into()],
        &["python".into(), "Testes Automatizados".into()],
    );
    assert_eq!(c.cobertura_pct, 66.7);
    assert_eq!(c.faltam, vec!["Kafka".to_string()]);
}

#[test]
fn vagas_da_demo_ordenadas() {
    let v = json::analisar(VAGAS_JSON).unwrap();
    let (habilidades, vagas) = vagas_do_json(&v).unwrap();
    assert_eq!(habilidades.len(), 8);
    assert_eq!(vagas[0].empresa, "Banco Aurora");
    assert_eq!(vagas[0].cobertura_pct, 83.3);
    assert_eq!(vagas[3].cobertura_pct, 50.0);
}

#[test]
fn datas_civis() {
    assert_eq!(dias_desde_epoch("1970-01-01").unwrap(), 0);
    assert_eq!(
        dias_desde_epoch("2026-12-15").unwrap() - dias_desde_epoch("2026-12-01").unwrap(),
        14
    );
    // ano bissexto
    assert_eq!(
        dias_desde_epoch("2024-03-01").unwrap() - dias_desde_epoch("2024-02-28").unwrap(),
        2
    );
    assert!(dias_desde_epoch("15/12/2026").is_err());
    assert!(dias_desde_epoch("2026-13-01").is_err());
}

#[test]
fn funil_da_demo() {
    let candidaturas =
        candidaturas_do_json(&json::analisar(CANDIDATURAS_JSON).unwrap()).unwrap();
    let f = analisar_funil(&candidaturas, HOJE_DEMO).unwrap();
    assert_eq!(f.total, 10);
    let alc: Vec<usize> = f.alcancaram.iter().map(|(_, n)| *n).collect();
    assert_eq!(alc, vec![10, 7, 5, 2, 1]);
    assert_eq!(f.taxa_resposta_pct, 70.0);
    assert_eq!((f.ativas, f.rejeitadas, f.ofertas), (6, 3, 1));
    assert_eq!(
        f.follow_ups,
        vec![("LogiTech".to_string(), 14), ("Seguradora Horizonte".to_string(), 12)]
    );
    assert_eq!(f.dias_medios_ativas, 20.7);
}

#[test]
fn etapa_desconhecida_e_erro() {
    let v = json::analisar(
        r#"[{"empresa":"X","cargo":"Y","etapa":"voando","status":"ativa",
             "aplicada_em":"2026-12-01","ultima_interacao":"2026-12-01"}]"#,
    )
    .unwrap();
    assert!(candidaturas_do_json(&v).is_err());
}

#[test]
fn plano_inclui_o_que_falta() {
    let (_, vagas) = vagas_do_json(&json::analisar(VAGAS_JSON).unwrap()).unwrap();
    let plano = plano_entrevista(&vagas[0]);
    assert!(plano.iter().any(|i| i.contains("Kafka")));
    assert!(plano.iter().any(|i| i.contains("STAR")));
}

#[test]
fn json_parser_e_escape() {
    let v = json::analisar(r#"{"a":[1,2.5,"xç\n",true,null],"b":{"c":"d"}}"#).unwrap();
    assert_eq!(v.get("b").unwrap().get("c").unwrap().texto(), Some("d"));
    assert_eq!(v.get("a").unwrap().lista().unwrap().len(), 5);
    assert_eq!(json::escapar("a\"b\nç"), "\"a\\\"b\\nç\"");
    assert!(json::analisar("{invalido").is_err());
    assert!(json::analisar("[1,2] lixo").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"nota\":81"));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    let asset = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/grafico.svg"),
    )
    .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_e_post() {
    let porta = 15240;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara524"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(health.contains("\"ok\":true"));

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("Pasta de Portfólio"));

    let corpo = r#"{"texto":"Ana\nana@exemplo.com (11) 91234-5678\n\nResumo\nDev.\n\nExperiência\n- Desenvolvi sistema com 200 usuários\n\nFormação\n- ADS\n\nHabilidades\nPython\n\nProjetos\n- App pessoal"}"#;
    let pedido = format!(
        "POST /api/curriculo HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("\"secoes_faltantes\":[]"), "resposta: {resposta}");

    let corpo = r#"{"empresa":"X","cargo":"Dev","requisitos":["Python","Go"],"habilidades":["Python"]}"#;
    let pedido = format!(
        "POST /api/match HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    assert!(requisicao(porta, &pedido).contains("\"cobertura_pct\":50"));
}
