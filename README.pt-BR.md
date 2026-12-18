<p align="center"><img src="assets/demo.gif" alt="ARA 1495 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1495 logo" width="120"></p>

# ARA 1495 — Planejador da Gateway Lunar

**Planeje a Gateway lunar no seu loop halo: massa e potência dos módulos, prontidão de montagem, tripulação e linha do tempo — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1495/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1495 é um planejador local de módulos da estação Gateway lunar. A partir de uma lista de módulos (massa, potência gerada/usada, capacidade de tripulação, ano de montagem, acoplado ou planejado), ele calcula massa total, acoplada e planejada; margem de potência em kW e percentual, com estado robusta/apertada/déficit; prontidão de montagem como a fração acoplada da massa total; tripulação acoplada e total; o módulo mais pesado e o próximo planejado; avisos (déficit de potência, margem baixa, sem tripulação, montagem inicial, um módulo acima de metade da massa); linha do tempo de montagem com massa acumulada; e um resumo descritivo da órbita halo quase retilínea (NRHO): período de cerca de 6,5 dias, perilúnio de cerca de 3.000 km, apolúnio de cerca de 70.000 km.

- Herói em loop de órbita halo: cada módulo é um nó tocável no loop NRHO ao redor da Lua (prateado `#cbd5e1` = acoplado, ardósia = planejado), com marcador da estação percorrendo o loop
- Dashboard de vidro com números grandes: prontidão, massa total, margem de potência, tripulação, período, perilúnio/apolúnio
- Linha do tempo de montagem com percentual de massa acumulada, mais a lista de módulos
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI (`--lang en|pt|es`) + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1495](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1495 demo
./bin/ara1495 demo --lang pt
./bin/ara1495 plan exemplo/modulos.json
./bin/ara1495 grafico assets/grafico.svg
./bin/ara1495 serve   # http://127.0.0.1:14950
make check
```

## Demo determinística

```text
ARA 1495 — Lunar Gateway Planner (demo, 2026-12-18)
- 2027 HALO          6800 kg  cumulative    6800 kg ( 16.5%) [docked]
- 2027 PPE           9000 kg  cumulative   15800 kg ( 38.3%) [docked]
- 2028 I-HAB        10000 kg  cumulative   25800 kg ( 62.5%) [planned]
- 2028 Logistics     6500 kg  cumulative   32300 kg ( 78.2%) [planned]
- 2029 ESPRIT        4000 kg  cumulative   36300 kg ( 87.9%) [planned]
- 2030 Airlock       5000 kg  cumulative   41300 kg (100.0%) [planned]
total mass 41300 kg · docked 15800 kg (2/6) · readiness 38.3% (assembling)
power 58.0 kW gen / 42.0 kW used · margin +16.0 kW (+38.1%, robust) · crew 2/8 · next I-HAB (2028)
orbit NRHO period 6.5 d · perilune 3000 km · apolune 70000 km · warnings: nominal
```

## Exemplo de entrada

Veja [`exemplo/modulos.json`](exemplo/modulos.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Cada módulo: `name`, `mass_kg`, `power_gen_kw`, `power_use_kw`, `crew`, `year`, `docked`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1495","porta":14950}` |
| GET | `/api/demo` | plano da demo determinística |
| POST | `/api/plan` | planeja `{"modules":[...]}` |

O servidor escuta só em `127.0.0.1:14950`.

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem a matemática de massa/potência/prontidão, linha do tempo e próximo módulo, avisos, erros de validação, o arquivo de exemplo, o determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES, seletor visível) e os três READMEs linkados.

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de planejamento sobre números que você fornece, com valores descritivos arredondados da NRHO como contexto. **Não** é dinâmica de voo, não é efeméride, não é projeto de trajetória e não é ferramenta oficial da NASA/ESA. Os nomes da demo evocam elementos reais da Gateway, mas todos os números são exemplos fictícios arredondados, não dados oficiais de missão. Nunca use para navegação ou decisões reais de missão.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
