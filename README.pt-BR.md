<p align="center"><img src="assets/demo.gif" alt="ARA1351 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA1351 logo" width="120"></p>

# ARA 1351 — Guia de Dança

**Histórias e roteiros de dança — atos, climas, passos e o arco que amarra tudo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1351/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1351 recebe uma ideia de dança descrita em atos (nome, minutos, clima, passos) e monta o roteiro: duração total, contagem de passos, nota do arco a partir da variedade de climas, diversidade de passos, presença de clímax e equilíbrio dos atos, com avisos honestos quando um ato arrasta ou falta o pico da história.

- Barra de balé como herói, com os atos como passos ao longo da barra
- Nota do arco 0–100 com avisos (ato longo, sem clímax, clima único, espetáculo longo)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1351 — Guia de Dança](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. (Rust, só biblioteca padrão)

```bash
./bin/ara1351 demo
./bin/ara1351 script exemplo/roteiro.json
./bin/ara1351 grafico assets/grafico.svg
./bin/ara1351 serve   # http://127.0.0.1:13510
make check
```

## Demo determinística

```text
ARA 1351 — Dance Guide (demo, 2026-12-17)
Moonlit Rehearsal (ballet)
- Opening at the barre      8 min  calm     plié, tendu, port de bras
- The Letter               12 min  tension  arabesque, pirouette, fall
- Storm Duet               15 min  climax   lift, fouetté, leap, canon
- Dawn Finale              10 min  joy      bourrée, bow, ensemble
45 min · 4 acts · 13 steps · arc score 99.7
```

## Exemplo de entrada

Dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Veja [`exemplo/`](exemplo/)

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/` | interface web trilíngue |
| GET | `/api/health` | `{"ok":true,"agente":"ara1351","porta":13510}` |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/script` | analisa seu JSON de entrada |

## Testes

```bash
make check
```

Testes unitários/de integração, conferência trilíngue (mesmas chaves i18n em EN/PT/ES, READMEs linkados), diff do gráfico determinístico e demo em cópia limpa.

## Privacidade

Roda só em `127.0.0.1`, sem chamadas de rede, sem CDN, sem telemetria, sem contas. Sua entrada nunca sai desta máquina.

## Limites honestos

Ele estrutura a história que você descreve; não coreografa, não julga técnica e não substitui coreógrafo, professor ou ensaio. A nota do arco é uma heurística transparente, não um veredito artístico.

## Licença

MIT © 2026 allyxzs
