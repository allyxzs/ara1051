<p align="center"><img src="assets/demo.gif" alt="ARA 1051 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1051 logo" width="120"></p>

# ARA 1051 — Guía de Residuos

**Elige el material, revisa la condición, obtén el destino correcto — decisiones de clasificación solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1051/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1051 orienta decisiones prácticas sobre residuos: para cada ítem (material, condición limpio/sucio/roto, kg) recorre un árbol de decisión hasta el destino correcto — reciclaje, compostaje, recolección de peligrosos, donación, reciclaje textil, recolección de escombros o, solo cuando nada más funciona, basura común — con preparación, alertas y la parte desviada del vertedero.

- Árbol de decisión interactivo por material × condición (destino, preparación, alertas)
- Ítems peligrosos (pilas, electrónicos, químicos) siempre a puntos de recolección, nunca basura común
- Parte desviada del vertedero por peso, cascada de ítems decididos
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1051](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1051 demo
./bin/ara1051 guide exemplo/itens.json
./bin/ara1051 grafico assets/grafico.svg
./bin/ara1051 serve   # http://127.0.0.1:10510
make check
```

## Demo determinista

```text
ARA 1051 — Waste Guide (demo, 2026-12-17)
- PET bottles      plastic      dirty     1.2 kg -> recycling    prep: rinse, flatten | alerts: none
- Cardboard boxes  paper        clean     3.5 kg -> recycling    prep: flatten, no_mix | alerts: none
- Pizza box        paper        dirty     0.4 kg -> landfill     prep: bag | alerts: food_contamination
- Broken jar       glass        broken    0.8 kg -> recycling    prep: wrap, separate | alerts: sharp
- Food scraps      organic      dirty     2.6 kg -> compost      prep: bag, no_mix | alerts: none
- AA batteries     battery      clean     0.3 kg -> hazardous    prep: tape_terminals, separate | alerts: never_trash, fire
- Old phone        electronics  broken    0.2 kg -> hazardous    prep: separate, no_mix | alerts: never_trash
- Worn jeans       textile      dirty     0.7 kg -> textile      prep: bag, no_mix | alerts: none
- Cooking oil      chemical     clean     0.9 kg -> hazardous    prep: keep_label, separate | alerts: never_trash, leak
9 items · 10.6 kg total · 10.2 kg diverted · 96.2% diverted from landfill
```

## Ejemplo de entrada

Consulta [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | {"ok":true,"agente":"ara1051","porta":10510} |
| GET | `/api/demo` | decisiones de la demo determinista + catálogo completo |
| POST | `/api/guide` | decide {"items":[...]} (material, condition, kg) |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Orientación práctica a partir del material y la condición que describes. Las reglas locales de recolección varían — **no** sustituye a tu municipio, el calendario oficial de recolección ni una empresa autorizada de residuos peligrosos. Nunca pongas pilas, medicamentos ni químicos en la basura común ni en desagües.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
