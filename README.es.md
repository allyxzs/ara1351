<p align="center"><img src="assets/demo.gif" alt="ARA1351 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA1351 logo" width="120"></p>

# ARA 1351 — Guía de Danza

**Historias y guiones de danza — actos, ambientes, pasos y el arco que lo une todo.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1351/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1351 recibe una idea de danza descrita en actos (nombre, minutos, ambiente, pasos) y arma el guion: duración total, conteo de pasos, nota del arco según la variedad de ambientes, diversidad de pasos, presencia de clímax y equilibrio de actos, con avisos honestos cuando un acto se alarga o falta el pico de la historia.

- Barra de ballet como héroe, con los actos como pasos a lo largo de la barra
- Nota del arco 0–100 con avisos (acto largo, sin clímax, ambiente único, espectáculo largo)
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1351 — Guía de Danza](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. (Rust, solo biblioteca estándar)

```bash
./bin/ara1351 demo
./bin/ara1351 script exemplo/roteiro.json
./bin/ara1351 grafico assets/grafico.svg
./bin/ara1351 serve   # http://127.0.0.1:13510
make check
```

## Demo determinista

```text
ARA 1351 — Dance Guide (demo, 2026-12-17)
Moonlit Rehearsal (ballet)
- Opening at the barre      8 min  calm     plié, tendu, port de bras
- The Letter               12 min  tension  arabesque, pirouette, fall
- Storm Duet               15 min  climax   lift, fouetté, leap, canon
- Dawn Finale              10 min  joy      bourrée, bow, ensemble
45 min · 4 acts · 13 steps · arc score 99.7
```

## Ejemplo de entrada

Datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Mira [`exemplo/`](exemplo/)

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/` | interfaz web trilingüe |
| GET | `/api/health` | `{"ok":true,"agente":"ara1351","porta":13510}` |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/script` | analiza tu JSON de entrada |

## Pruebas

```bash
make check
```

Pruebas unitarias/de integración, verificación trilingüe (mismas claves i18n en EN/PT/ES, README enlazados), diff del gráfico determinista y demo en copia limpia.

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin llamadas de red, sin CDN, sin telemetría, sin cuentas. Tu entrada nunca sale de esta máquina.

## Límites honestos

Estructura la historia que describes; no coreografía, no juzga la técnica ni sustituye a un coreógrafo, profesor o ensayo. La nota del arco es una heurística transparente, no un veredicto artístico.

## Licencia

MIT © 2026 allyxzs
