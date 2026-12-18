<p align="center"><img src="assets/demo.gif" alt="ARA 1495 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1495 logo" width="120"></p>

# ARA 1495 — Planificador de la Gateway Lunar

**Planifica la Gateway lunar en su bucle halo: masa y potencia de los módulos, preparación de montaje, tripulación y línea de tiempo — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1495/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1495 es un planificador local de módulos de la estación Gateway lunar. A partir de una lista de módulos (masa, potencia generada/usada, capacidad de tripulación, año de montaje, acoplado o planificado) calcula masa total, acoplada y planificada; margen de potencia en kW y porcentaje, con estado robusto/ajustado/déficit; preparación de montaje como la fracción acoplada de la masa total; tripulación acoplada y total; el módulo más pesado y el siguiente planificado; avisos (déficit de potencia, margen bajo, sin tripulación, montaje inicial, un módulo por encima de la mitad de la masa); línea de tiempo de montaje con masa acumulada; y un resumen descriptivo de la órbita halo casi rectilínea (NRHO): periodo de unos 6,5 días, perilunio de unos 3.000 km, apolunio de unos 70.000 km.

- Héroe en bucle de órbita halo: cada módulo es un nodo tocable en el bucle NRHO alrededor de la Luna (plateado `#cbd5e1` = acoplado, pizarra = planificado), con un marcador de la estación recorriendo el bucle
- Panel de cristal con números grandes: preparación, masa total, margen de potencia, tripulación, periodo, perilunio/apolunio
- Línea de tiempo de montaje con porcentaje de masa acumulada, más la lista de módulos
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI (`--lang en|pt|es`) + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1495](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1495 demo
./bin/ara1495 demo --lang es
./bin/ara1495 plan exemplo/modulos.json
./bin/ara1495 grafico assets/grafico.svg
./bin/ara1495 serve   # http://127.0.0.1:14950
make check
```

## Demo determinista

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

## Ejemplo de entrada

Mira [`exemplo/modulos.json`](exemplo/modulos.json): datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Cada módulo: `name`, `mass_kg`, `power_gen_kw`, `power_use_kw`, `crew`, `year`, `docked`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1495","porta":14950}` |
| GET | `/api/demo` | plan de la demo determinista |
| POST | `/api/plan` | planifica `{"modules":[...]}` |

El servidor escucha solo en `127.0.0.1:14950`.

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren la matemática de masa/potencia/preparación, línea de tiempo y siguiente módulo, avisos, errores de validación, el archivo de ejemplo, el determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES, selector visible) y los tres README enlazados.

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de planificación sobre números que aportas, con valores descriptivos redondeados de la NRHO como contexto. **No** es dinámica de vuelo, no es una efeméride, no es diseño de trayectorias ni una herramienta oficial de NASA/ESA. Los nombres de la demo evocan elementos reales de la Gateway, pero todos los números son ejemplos ficticios redondeados, no datos oficiales de misión. Nunca lo uses para navegación ni decisiones reales de misión.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
