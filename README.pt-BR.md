<p align="center"><img src="assets/demo.gif" alt="ARA 1051 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1051 logo" width="120"></p>

# ARA 1051 — Guia de Resíduos

**Escolha o material, confira a condição, receba o destino correto — decisões de triagem só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1051/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1051 orienta decisões práticas sobre resíduos: para cada item (material, condição limpo/sujo/quebrado, kg) ele percorre uma árvore de decisão até o destino correto — reciclagem, compostagem, coleta de perigosos, doação, reciclagem têxtil, coleta de entulho ou, só quando nada mais funciona, lixo comum — com preparo, alertas e a parcela desviada do aterro.

- Árvore de decisão interativa por material × condição (destino, preparo, alertas)
- Itens perigosos (pilhas, eletrônicos, químicos) sempre para pontos de coleta, nunca lixo comum
- Parcela desviada do aterro por peso, cascata de itens decididos
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1051](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1051 demo
./bin/ara1051 guide exemplo/itens.json
./bin/ara1051 grafico assets/grafico.svg
./bin/ara1051 serve   # http://127.0.0.1:10510
make check
```

## Demo determinística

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

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | {"ok":true,"agente":"ara1051","porta":10510} |
| GET | `/api/demo` | decisões da demo determinística + catálogo completo |
| POST | `/api/guide` | decide {"items":[...]} (material, condition, kg) |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Orientação prática a partir do material e da condição que você descreve. As regras locais de coleta variam — **não** substitui a prefeitura, o calendário oficial de coleta nem empresa licenciada de resíduos perigosos. Nunca jogue pilhas, remédios ou químicos no lixo comum nem no ralo.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
