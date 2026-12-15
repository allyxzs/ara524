# ARA 524 — Carreira

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 524: pasta de portfólio com divisórias">

**Sua pasta de portfólio: currículo, vagas e entrevistas em ordem.**

Agente de domínio de carreira da família ARA: análise de currículo com
rubrica aberta, compatibilidade com as vagas que você guardou, funil de
candidaturas com follow-ups vencidos e plano de preparação para entrevista
— tudo na sua máquina, em Rust só com a biblioteca padrão. Nenhuma vaga
"ao vivo", nenhuma IA fingida, nenhuma conta: os dados são os arquivos que
você mantém.

![print da interface](assets/print.png)

## O que ele faz

- **Análise de currículo** (texto puro): detecta as seções (resumo,
  experiência, formação, habilidades, projetos, idiomas, certificações),
  conta itens quantificados (com números) e verbos de ação distintos,
  confere contato e tamanho — e dá uma nota de 0 a 100 por uma rubrica
  documentada no código: seções essenciais 40 · quantificação até 25 ·
  verbos de ação até 20 · contato 10 · tamanho saudável 5.
- **Compatibilidade com vagas**: compara os requisitos de cada vaga
  guardada com as suas habilidades (ignorando acento e caixa), ordena por
  cobertura e mostra exatamente o que falta.
- **Funil de candidaturas**: quantas alcançaram cada etapa (aplicada →
  triagem → entrevista → final → oferta), conversões entre etapas, taxa de
  resposta, e alerta de follow-up quando uma candidatura ativa passa de
  7 dias sem contato.
- **Plano de entrevista**: checklist gerado a partir da melhor vaga,
  incluindo estudar cada requisito que falta — com resposta honesta sobre
  o nível atual, nada de fingir experiência.

## Exemplo real (demo determinística, 2026-12-15)

O currículo de exemplo (`exemplo/curriculo.txt`, 158 palavras) tira
**81,0/100**: 8 de 10 itens quantificados (80%), 7 verbos de ação, contato
completo — e o carimbo **"FALTA: PROJETOS"**, única seção essencial
ausente. Contra as 4 vagas de `exemplo/vagas.json`:

| vaga | cobertura | falta |
|---|---|---|
| Banco Aurora — Desenvolvedora Backend Pleno | **83,3%** | Kafka |
| LogiTech — Engenheira de Plataforma | 66,7% | Kubernetes, Terraform |
| Saúde Digital Vida — Full-stack | 60,0% | React, TypeScript |
| Dados & Cia — Engenheira de Dados Júnior | 50,0% | Airflow, Spark, dbt |

O funil das 10 candidaturas de exemplo: **10 aplicadas → 7 triagem →
5 entrevista → 2 final → 1 oferta**, taxa de resposta de **70%**, 6 ativas,
3 rejeitadas — e 2 follow-ups vencidos: **LogiTech** (14 dias sem contato)
e **Seguradora Horizonte** (12 dias).

![funil de candidaturas](assets/grafico.svg)

O gráfico acima é gerado pelo próprio código do agente
(`./bin/ara524 grafico`) e conferido byte a byte no CI.

## Como rodar

Só Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara524 demo                                     # demonstração offline (JSON)
./bin/ara524 serve                                    # interface web local
./bin/ara524 curriculo exemplo/curriculo.txt
./bin/ara524 vagas exemplo/vagas.json
./bin/ara524 funil exemplo/candidaturas.json --hoje 2026-12-15
./bin/ara524 grafico assets/grafico.svg
make test                                             # 12 testes, 100% offline
```

## Interface web

`./bin/ara524 serve` abre uma **pasta de portfólio de papel kraft** em
<http://127.0.0.1:5240> (só localhost), com divisórias e clipe:

- **Currículo**: nota, seções, sugestões — e uma área para colar o seu
  currículo e analisar na hora, sem sair da máquina;
- **Vagas**: suas habilidades como fichas ligáveis; a cobertura de cada
  vaga recalcula pela API local;
- **Funil**: barras por etapa, conversões, follow-ups vencidos e a tabela
  de candidaturas;
- **Entrevista**: checklist de preparação para a vaga de maior cobertura.

## API JSON (local)

| rota | o que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ARA 524 Carreira", ...}` |
| `GET /api/demo` | demo completa: currículo, vagas, funil, plano |
| `POST /api/curriculo` | `{texto}` → análise com nota e sugestões |
| `POST /api/match` | `{empresa, cargo, requisitos, habilidades}` → cobertura |

## Formato dos seus dados

Veja `exemplo/curriculo.txt` (texto puro), `exemplo/vagas.json`
(`habilidades` + `vagas` com `requisitos`) e `exemplo/candidaturas.json`
(empresa, cargo, etapa, status, datas). Copie, edite com a sua busca real
e aponte a CLI para os seus arquivos.

## Privacidade

Tudo local e privado: o servidor escuta só em `127.0.0.1`, não há rede
externa, telemetria nem dependências além da biblioteca padrão do Rust.
Seu currículo e suas candidaturas não saem da sua máquina.

## Testes

```bash
make test    # cargo test: núcleo, JSON, demo, gráfico e servidor
make check   # testes + gráfico conferido byte a byte
```

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
