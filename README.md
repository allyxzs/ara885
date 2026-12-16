# ARA 885 · Projeção Mapeada

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo do ARA 885: prédio à noite com zonas mapeadas e projetor na calçada">

**Prédios virando tela.** O ARA 885 planeja uma projeção mapeada
(video mapping) na sua máquina: desenha a fachada com a grade de
janelas, mapeia o conteúdo por superfície/zona, monta o storyboard de
cenas e estima o brilho (lúmens e lux) e a distância/throw do
projetor — antes de você alugar o equipamento e descobrir na rua que
faltou luz. Rust, só biblioteca padrão, zero crates, tudo local e
privado em `127.0.0.1:8850`.

## O que ele faz

- **Fachada com grade de janelas** — largura, altura, andares e
  colunas viram a elevação do prédio: área total, área de vidro
  (janela padrão de 45% do vão × 50% do pé-direito), área de parede e
  o canvas de conteúdo recomendado em pixels (32 px/m).
- **Mapeamento por superfície/zona** — cada zona tem nome, superfície
  (`parede`, `vidro`, `cornija`, `base`, `torre`), posição e tamanho
  em metros (origem no canto inferior esquerdo, y a partir do chão),
  conteúdo e cor. O agente calcula área, resolução em px, cobertura
  da fachada e avisa sobre **sobreposição entre zonas** (brilho
  dobrado na interseção) e **zona sobre vidro** (a luz atravessa e o
  conteúdo vaza para dentro).
- **Storyboard de cenas** — nome, duração, transição (`corte`,
  `fade`, `desliza`, `pulso`), intensidade e zonas ativas, com a
  linha do tempo (início de cada cena) e a duração total do show.
- **Brilho estimado** — lux resultante sobre a área projetada e
  lúmens necessários para o alvo do ambiente (`noite` 120 lux,
  `rua` 220, `entardecer` 450), com refletância de parede clara
  (0,75) e fator de utilização (0,70). Veredito: `forte`,
  `adequado`, `fraco` ou `insuficiente`.
- **Distância e throw** — largura da imagem, throw necessário
  (distância ÷ largura), distância ideal para a lente, desvio em % e
  ângulo de subida da lente ao centro da fachada (alerta de keystone
  acima de 25°).
- **Elevação em SVG** — `projetar --svg` exporta a fachada desenhada
  com janelas, zonas, feixe e projetor, gerada pelo próprio código.

## Demo

`./bin/ara885 demo` roda um projeto fictício determinístico (Ed.
Aurora, referência 2026-12-16). Saída real:

```text
ARA 885 · Projeção Mapeada — demo determinística (referência 2026-12-16)
Ed. Aurora (fictício) — Noite das Janelas · ambiente noite
Fachada 20x24 m · 8 andares · 6 colunas · 48 janelas
Área total 480 m² · vidro 108 m² (22.5%) · parede 372 m² · canvas 640x768 px
Zonas mapeadas (3 · 148 m² · 30.8% da fachada):
  cornija   cornija  x=0.0 y=22.0 20.0x2.0 m · 40 m² · 640x64 px · coroa de luz âmbar desenhando a borda
  painel    parede   x=5.0 y=8.0 10.0x8.0 m · 80 m² · 320x256 px · maré tipográfica: palavras que sobem pelos andares
  letreiro  base     x=3.0 y=1.0 14.0x2.0 m · 28 m² · 448x64 px · assinatura NOITE DAS JANELAS sobre a portaria
Storyboard (4 cenas · 42 s):
    0.0s  Abertura             8.0s · fade     ·  70% · cornija
    8.0s  Maré de palavras    16.0s · desliza  · 100% · cornija + painel
   24.0s  Janelas acendem     12.0s · pulso    ·  85% · painel
   36.0s  Assinatura           6.0s · corte    · 100% · cornija + painel + letreiro
Projetor 32000 lm a 32.0 m (lente throw 1.60, lente a 1.2 m do chão):
  brilho 114 lux sobre a área (alvo 120) → adequado · lúmens necessários 33829
  imagem 20.0 m de largura · throw necessário 1.60 · distância ideal 32.0 m (desvio +0.0%) · subida 18.6°
```

## A fachada à noite

`./bin/ara885 serve` abre em `http://127.0.0.1:8850` a cena do
trabalho: céu com lua e estrelas, prédios vizinhos em silhueta, o
prédio-tela no centro com as janelas acesas e as zonas tracejadas, a
calçada e o **projetor no chão com o feixe aceso** sobre a fachada.
Embaixo, a tira de filme do storyboard. Os controles (largura,
altura, andares, colunas, lúmens, distância, ambiente) recalculam na
hora pela API local, e **▶ TOCAR STORYBOARD** acende e apaga as zonas
cena a cena, na intensidade de cada uma.

![print da fachada à noite](assets/print.png)

![gráfico da demo: elevação, feixe e storyboard](assets/grafico.svg)

## Como rodar

Requer Rust (`cargo`) — nenhuma crate externa é baixada.

```sh
./bin/ara885 demo                              # demonstração determinística
./bin/ara885 demo --json                       # a mesma demo em JSON
./bin/ara885 projetar exemplo/projeto.json     # seu projeto (veja o formato abaixo)
./bin/ara885 projetar exemplo/projeto.json --svg fachada.svg
./bin/ara885 grafico assets/grafico.svg        # elevação + storyboard da demo
./bin/ara885 serve                             # fachada à noite em 127.0.0.1:8850
make check                                     # testes + demo + exemplo + diff do gráfico
```

O exemplo em `exemplo/projeto.json` (Galpão das Artes fictício, rua
iluminada) mostra o formato completo — e já vem com um aviso honesto:
45.000 lm sobre 263 m² em rua iluminada rende só 90 lux (brilho
fraco; precisaria de 110.210 lm ou de reduzir a área). É exatamente o
tipo de conta que vale fazer antes da montagem.

## Formato do projeto (JSON)

```json
{
  "nome": "Meu prédio",
  "ambiente": "noite",
  "fachada": {"largura_m": 20, "altura_m": 24, "andares": 8, "colunas": 6},
  "zonas": [
    {"nome": "painel", "superficie": "parede", "x": 5, "y": 8,
     "largura": 10, "altura": 8, "conteudo": "animação principal", "cor": "#2e9e8f"}
  ],
  "cenas": [
    {"nome": "Abertura", "duracao_s": 8, "transicao": "fade",
     "intensidade_pct": 70, "zonas": ["painel"]}
  ],
  "projetor": {"lumens": 32000, "distancia_m": 32, "throw_ratio": 1.6, "altura_m": 1.2}
}
```

Coordenadas em metros, origem no canto inferior esquerdo da fachada
(`y` é a base da zona, a partir do chão). Zona fora da fachada, cena
citando zona inexistente, superfície ou transição desconhecida são
erros claros, não silêncio.

## API local

| Rota | O que devolve |
|---|---|
| `GET /` | a fachada à noite (HTML inline, sem CDN) |
| `GET /api/health` | `{"ok":true,"agente":"ara885","porta":8850}` |
| `GET /api/demo` | projeto da demo + análise em JSON (janelas, zonas, cenas, avisos) |
| `POST /api/projetar` | projeto completo em JSON **ou** parâmetros simples (`largura_m`, `altura_m`, `andares`, `colunas`, `lumens`, `distancia_m`, `throw_ratio`, `ambiente`) → mesmo JSON de análise |

## Testes

16 testes de integração (`cargo test`) cobrem a grade de janelas e as
áreas da demo, zonas (área, px, sobreposição), brilho (lúmens × lux
como inversos, vereditos, alvos por ambiente), throw/distância ideal,
os valores fixos da análise da demo, os avisos (vidro, sobreposição,
brilho, distância), a validação (zona fora, cena órfã), o projeto
proporcional da página, a leitura do JSON de exemplo, o parser JSON,
o determinismo de demo/gráfico e a API (health, demo, página, POST
simples, POST completo, erro 400 e 404).

## Privacidade

Local e privado: o servidor escuta só em `127.0.0.1:8850`, sem rede
externa, sem CDN, sem telemetria e sem dependências. Seus projetos de
fachada não saem da sua máquina. As estimativas de brilho e throw são
aproximações de planejamento (parede clara, perdas típicas) — confira
com o fornecedor do projetor antes de fechar o evento.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
