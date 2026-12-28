+++
title = "A sua primeira peça de 4 eixos"
description = "Corte quatro faces planas e uma ranhura transversal numa barra redonda com a Tormach 770MX e a microARC 4, uma face indexada de cada vez (3+1)."
weight = 6
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Este guia faz uma pequena peça do princípio ao fim numa **Tormach 770MX** com uma mesa rotativa **microARC 4**: uma barra redonda com um plano em cada uma de quatro faces e uma ranhura transversal numa delas. O trabalho é *indexado*, também chamado 3+1: o eixo A roda a barra até um ângulo e para, e depois é executado um corte normal de 3 eixos. O eixo A nunca roda durante um corte.

Precisa do ficheiro de máquina `tormach-770mx-microarc4.mch` e do pós-processador `tormach.cps`. Ambos são fornecidos com o CamCraft, como a máquina `Tormach 770MX + microARC 4` e o pós-processador `Tormach PathPilot`.

Ficheiros complementares no repositório:

- `examples/first-4axis-part.camproj`: o projeto concluído.
- `examples/models/first-4axis-part.obj`: o modelo da peça acabada.
- `examples/first-4axis-part.nc`: o programa que o projeto gera no pós-processamento. Cada excerto de código G desta página foi copiado deste ficheiro.

Abra o projeto na aplicação com **Open**, ou pós-processe-o a partir da [linha de comandos](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

O trabalho contínuo de 4 eixos, em que A roda durante o corte, é um trabalho diferente e não é explicado passo a passo aqui. `tormach.cps` faz o respetivo pós-processamento. Quatro testes de movimento escritos à mão no simulador PathPilot confirmam o comportamento do comando. O programa contínuo pós-processado ainda precisa de uma execução no simulador e de uma verificação no hardware. Consulte [O seu primeiro programa contínuo de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md), [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md) e [O que o pós-processador recusa](#what-the-post-refuses) abaixo.

Este passo a passo coloca a bucha de aperto no lado esquerdo da mesa da máquina. Para um eixo rotativo no lado direito, consulte [Um eixo rotativo no lado direito da mesa da máquina](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## A peça e como é fixada

A matéria-prima é uma barra redonda de 3/4 in de alumínio 6061, com um mínimo de 2.5 in de comprimento. Prenda-a na bucha de aperto da microARC 4 com 1.5 in fora das maxilas. Cada corte é pouco profundo, por isso uma primeira execução tem um risco reduzido.

| Operação | Indexação | Ferramenta | Corte |
|---|---|---|---|
| Face plana A-90 | `G0 A-90` | T1, fresa de topo reta de 1/4 in | Uma face plana 0.020 in abaixo da superfície exterior da barra |
| Face plana A0 | `G0 A0` | T1 | Uma face plana 0.015 in abaixo da superfície exterior, na face superior |
| Face plana A90 | `G0 A90` | T1 | Uma face plana 0.018 in abaixo da superfície exterior, oposta a A-90 |
| Face plana A180 | `G0 A180` | T1 | Uma face plana 0.021 in abaixo da superfície exterior, oposta a A0 |
| Ranhura transversal A0 | `G0 A0` | T2, fresa de topo reta de 1/8 in | Uma ranhura de 1/8 in de largura que atravessa a face plana superior, a 1/2 in da extremidade livre, 0.030 in abaixo da superfície exterior da barra |

A ranhura transversal marca a face que estava virada para cima em A0.

Cada face plana tem extremidades arredondadas porque a ferramenta de 1/4 in a faz num único passe ao longo da barra. Na linha central de uma face plana, cada extremidade prolonga-se 0.125 in para além do percurso do centro da ferramenta. O modelo `first-4axis-part.obj` inclui estas extremidades arredondadas.

O CamCraft não cria uma preparação para cada ângulo. Uma única preparação contém as cinco operações, e cada operação tem a sua própria indexação. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md) para conhecer as regras em que esta página se baseia.

## Máquina, pós-processador e unidade

1. **Monte a máquina.** No navegador, clique na linha **Machine**. Na lista **Library**, escolha `Tormach 770MX + microARC 4`. A máquina é montada de imediato. O ficheiro da máquina declara um eixo rotativo chamado A, em torno de X, sem limite de curso (o PathPilot trata A como contínuo, sem limite por software). Declara também `nose_to_axis` 10.6 (polegadas, do nariz do fuso à linha central de A, no topo de Z). A [verificação da rotação na indexação](@/guide/multi-axis/checks.md) utiliza esse número.
2. **Escolha o pós-processador.** No navegador, clique na linha **Post** e escolha `Tormach PathPilot` na lista.
3. **Defina a unidade.** Na mesma página, na linha **Program units**, escolha **Inches**. A unidade do documento é também a unidade do programa pós-processado, por isso este programa começa com `G20`.

## Modelo, matéria-prima e deslocação do zero peça

1. **Importe o modelo.** Escolha **File** > **Import model…** e selecione `examples/models/first-4axis-part.obj`. Um ficheiro OBJ não tem unidade, e o CamCraft lê os seus números como milímetros. A página Stock mostra o tamanho do modelo: 1.5 x 0.75 x 0.75 in. O eixo da barra é o eixo X. A extremidade livre está em X 0 e o eixo passa por Y 0, Z 0.
2. **Faça o ajuste da matéria-prima.** Abra o menu do grupo **Setup** (clique no nome dele por baixo dos botões) e escolha {{ <icon name="tree-stock" /> }} **Stock**. Escolha **Box** e **Around the model**, e defina **Add sides**, **Add top** e **Add bottom** como 0. Cada valor é aplicado quando sai do respetivo campo. A matéria-prima é agora a caixa em que a barra redonda cabe: **Length (X)** 1.5, **Width (Y)** 0.75 e **Height (Z)** 0.75, com (em **Position and rotation**) **X center** -0.75, **Y center** 0 e **Z bottom** -0.375. Uma matéria-prima Cylinder fica sempre ao longo de Z, por isso não pode ser uma barra ao longo de X. A caixa toca na barra nas quatro faces em que o trabalho faz o corte.
3. **Verifique a deslocação do zero peça.** Clique em {{ <icon name="tree-wcs" /> }} **Origin**. Mantenha **X origin**, **Y origin** e **Z origin** em 0. A deslocação do zero peça G54 fica então na extremidade livre da barra, na linha central de A.

A deslocação do zero peça tem de estar na linha central de A. `tormach.cps` escreve cada corte indexado no referencial da peça rodada, e isso só está correto quando G54 Y0 e Z0 estão na linha em torno da qual a peça roda. Na máquina:

- Defina G54 X0 na face da extremidade livre da barra.
- Defina G54 Y0 na linha central: meça os dois lados da barra com o comparador e tome o ponto médio.
- Defina G54 Z0 na linha central: toque no topo da barra e subtraia o raio, 0.375 in. Z0 é o centro da barra, não o seu topo.
- Marque uma linha no topo da barra em A0. A ranhura transversal tem de fazer um corte através dessa linha.

## Ferramentas

Clique em {{ <icon name="tools" /> }} **Tools**, depois em **New...** e em **New tool…**. O editor começa com uma fresa de topo. Crie duas ferramentas:

| Campo | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avanço (in/min) | 15 | 8 |

T1 é uma fresa de topo reta de 1/4 in. A sua ponta plana faz cada face plana pouco profunda num único passe. T2 é uma fresa de topo reta de 1/8 in. O seu diâmetro é igual à largura da ranhura transversal. Mantenha os nomes guardados `EM 1/4` e `EM 1/8` da tabela acima.

Escolha **Add tool** para cada uma. As ferramentas saem no pós-processamento como T1 e T2, pela ordem da lista. Se a tabela de ferramentas da sua máquina utiliza outros números, defina **Tool number** em cada ferramenta (0 assume o número livre seguinte). Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md).

## As cinco operações

Cada operação é um {{ <icon name="op-slot" /> }} **Slot** do grupo **2D** do friso: um passe reto entre dois pontos introduzidos. Para cada linha das tabelas abaixo:

1. Adicione um **Slot**. Defina o respetivo **Tool** e mantenha **Source** em Stock.
2. Clique em **Rename**, escreva o nome e escolha **Apply name**.
3. No separador **Geometry**, escreva as duas extremidades na secção **Manual** (**A X**, **A Y**, **B X**, **B Y**) e o valor de **Slot width**.
4. No separador **Heights**, defina as três alturas e o **Stepdown**. Para cada altura, defina **From** como **Top of stock** e escreva o **Offset**.
5. No separador **Heights**, assinale **Tilted plane (3+2)** para uma face indexada e escreva **Tool axis A** e **Tool axis B**. Mantenha **Plane origin X**, **Plane origin Y** e **Plane origin Z** em 0: a origem do plano fica então na linha central de A. A face plana em A0 e a ranhura transversal não precisam de inclinação.
6. No separador **Feeds**, escreva **Feed** e **Plunge feed**.
7. Clique em {{ <icon name="act-generate" /> }} **Generate**.

A indexação de cada operação:

| Operação | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Face plana A-90 | EM 1/4 | ativado | -90 | 0 |
| Face plana A0 | EM 1/4 | desativado | | |
| Face plana A90 | EM 1/4 | ativado | 90 | 0 |
| Face plana A180 | EM 1/4 | ativado | 0 | 180 |
| Ranhura transversal A0 | EM 1/8 | desativado | | |

O corte de cada operação (polegadas):

| Operação | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Face plana A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Face plana A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Face plana A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Face plana A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Ranhura transversal A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Mantenha as restantes definições nos valores predefinidos. Uma operação nova tem **Coolant** em Flood, por isso o programa escreve `M8`.

Três factos explicam estes números:

- **O topo da matéria-prima é o mesmo em todas as faces.** Uma operação inclinada mede as suas alturas ao longo do eixo da ferramenta a partir da origem do plano. A origem do plano está na linha central de A e a caixa da matéria-prima está centrada nela, pelo que o topo da matéria-prima fica a 0.375 in da linha central em todas as quatro faces. Cada face plana utiliza um desvio de fundo diferente.
- **As extremidades das ranhuras são introduzidas no plano inclinado.** Para A-90, A90 e A 0 B 180, o X do plano é o X da máquina, ao longo da barra. Utilize o intervalo em X dessa face, com Y igual a zero nas duas extremidades.
- **A face oposta ao topo é A 0, B 180.** A página só aceita **Tool axis A** de -90 a 90; um ângulo fora de `-90..90` é recusado com uma mensagem que o identifica pelo nome e indica A 0, B 180. Escreva A 0 e B 180 para essa face. A verificação da máquina e o pós-processador leem esta posição como A180.

Uma operação inclinada aceita geometria introduzida ou um modelo inteiro. Recusa uma face ou aresta selecionada: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (um plano inclinado ainda não pode indexar uma seleção; selecione antes um modelo inteiro). É por isso que esta peça utiliza ranhuras introduzidas.

<a id="check-it"></a>

## Verifique

Clique em {{ <icon name="act-show-paths" /> }} **Paths** e observe cada trajetória do utensílio: um passe ao longo de cada uma das quatro faces e um passe transversal no topo.

Quando faz o pós-processamento, o CamCraft executa estas verificações no programa indexado:

- **A verificação da máquina.** Cada ângulo A tem de estar dentro do curso declarado no ficheiro da máquina.
- **A rotação na indexação.** Antes de cada indexação, o programa sobe Z até ao topo do curso. A verificação assegura que a ponta da ferramenta fica livre do raio que a matéria-prima e a peça varrem quando A roda, com uma margem de 5 mm. Utiliza o valor `nose_to_axis` do ficheiro da máquina. Não conhece a sua bucha de aperto nem as respetivas maxilas. Também precisa de saber onde está G54 em relação à linha central de A. Clique na linha **Machine** da preparação e assinale **This setup states its WCS origin from the rotary pivot**. X, Y e Z começam em 0: neste trabalho, G54 Y0 Z0 está na linha central de A, por isso mantenha-os. Sem isso, o pós-processamento é recusado (`rotary pivot not stated`).
- **Encabadouro e porta-ferramenta.** O encabadouro e o porta-ferramenta da ferramenta são verificados em relação à matéria-prima e à peça ao longo dos movimentos inclinados.

A visualização da matéria-prima pode mostrar a remoção de material pela ferramenta inclinada. O veredito da matéria-prima não avalia um programa inclinado. Uma imagem de {{ <icon name="act-simulate" /> }} **Simulate** não é uma verificação de corte indevido na peça (gouge). **Deviate** e o resultado do pós-processamento indicam que a matéria-prima não foi avaliada. O resultado do pós-processamento diz:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Isto é uma declaração de que a matéria-prima não foi avaliada. Não é uma aprovação. O programa é pós-processado na mesma. A prova para esta peça é o simulador PathPilot e um corte em vazio, abaixo. Consulte [Verificações](@/guide/multi-axis/checks.md).

## Pós-processe o programa

Clique em {{ <icon name="act-post" /> }} **Post** e guarde `first-4axis-part.nc`. A linha de estado indica as cinco operações e repete o aviso "did not judge" (não avaliou). Para obter um comentário em cada bloco, assinale primeiro **Explain G-code (add a comment to each block)** na página Post.

O programa começa em polegadas, muda para T1 e faz a primeira indexação:

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Flat A-90 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T1 EM 1/4 - FLAT END MILL D0.25)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 6000 RPM NEEDS THE HIGH BELT RANGE)
S6000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A-90
G0 X-0.9 Y0
G0 X-0.9 Y0 Z0.875
G0 X-0.9 Y0 Z0.4537
G1 X-0.9 Y0 Z0.355 F4
G1 X-0.4 Y0 Z0.355 F15
G0 X-0.4 Y0 Z0.875
```

Leia-o por esta ordem:

- **A indexação.** `G53 G0 Z0` sobe Z até ao topo do curso. Depois, `G0 A-90` roda a mesa rotativa, sozinho na sua linha. Nenhuma palavra A está num movimento de corte.
- **As duas notas** antes da primeira indexação informam o operador de onde tem de estar G54 e de que o programa não escreve nenhum código de bloqueio do eixo rotativo. A microARC 4 não tem bloqueio do eixo.
- **O corte.** Após a indexação, Z é a distância à linha de centro. Em A-90, o centro da ferramenta desloca-se de X-0.9 até X-0.4 em Z0.355. A superfície exterior da barra em Z0.375 é o topo da matéria-prima.
- O fuso permanece ligado. Os quatro rebaixos usam T1 a 6000 rpm. Entre eles, o programa não escreve nenhum `M5`, nenhum novo `S6000 M3` e nenhum `M9`. Apenas a indexação sobe Z até ao topo do curso.

Cada indexação leva a respetiva face até à ferramenta. Compare os pontos finais em X e a altura em Z nas duas linhas `G1` de cada rebaixo. Y permanece em zero porque cada passe segue pelo meio da sua face. A pose A 0, B 180 sai no pós-processamento como A180.

```gcode
G0 A0
G0 Z0.875
G0 X-0.75 Y0
G0 X-0.75 Y0 Z0.875
G0 X-0.75 Y0 Z0.4537
G1 X-0.75 Y0 Z0.36 F4
G1 X-0.25 Y0 Z0.36 F15
G0 X-0.25 Y0 Z0.875
```

```gcode
G0 A90
G0 X-1 Y0
G0 X-1 Y0 Z0.875
G0 X-1 Y0 Z0.4537
G1 X-1 Y0 Z0.357 F4
G1 X-0.6 Y0 Z0.357 F15
G0 X-0.6 Y0 Z0.875
```

```gcode
G0 A180
G0 X-0.5 Y0
G0 X-0.5 Y0 Z0.875
G0 X-0.5 Y0 Z0.4537
G1 X-0.5 Y0 Z0.354 F4
G1 X-0.2 Y0 Z0.354 F15
G0 X-0.2 Y0 Z0.875
```

A ranhura transversal muda para T2. A mudança de ferramenta começa com `G30`, e um `G30` sem palavras de eixo move cada eixo até à posição G30 memorizada, incluindo A. Por isso, a operação declara novamente a sua indexação após a mudança de ferramenta:

```gcode
(OPERATION: Cross slot A0 - SLOT - G54)
G17 G90 G54 G40 G49 G80
(T2 EM 1/8 - FLAT END MILL D0.125)
G53 G0 Z0
G30
T2 M6
G43 H2
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
G53 G0 Z0
G0 A0
G0 Z0.875
G0 X-0.5 Y-0.16
```

A ranhura desce em passos de 0.010 in até Z0.345, e o programa termina com Z no topo do curso. Não escreve nenhum `G30` nem nenhum movimento de A no final. A última operação está em A0, pelo que a mesa rotativa permanece em A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Valide no simulador PathPilot

A simulação de matéria-prima do CamCraft não avalia este programa, por isso execute-o num simulador PathPilot antes de o levar para a máquina. O PathPilot HUB da Tormach tem um simulador da 770MX.

1. Inicie um simulador da 770MX. Nas definições do PathPilot, selecione o microARC 4 como 4.º eixo. Os documentos da Tormach sobre o microARC 4 indicam os passos.
2. Introduza T1 e T2 na tabela de ferramentas, com um comprimento para cada uma.
3. Defina G54 de modo que o programa tenha espaço: Z0 é o centro da barra, e os cortes ficam aproximadamente em Z0.36.
4. Carregue `first-4axis-part.nc` e execute-o.

Verifique estes pontos:

- O programa é carregado sem erros e é executado até `M30`.
- Há cinco linhas de indexação, por esta ordem: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` é a linha antes de cada indexação, e Z está no topo do curso quando A roda.
- A roda apenas na sua própria linha. A posição de A não muda durante um movimento `G1`.
- Em cada ângulo A, o rebaixo segue o intervalo em X e a altura em Z dessa face.

## Na máquina

O simulador não mostra a sua bucha, os comprimentos das suas ferramentas nem o sentido em que a sua mesa rotativa roda. Execute estes passos por esta ordem:

1. **Verifique o sentido de A.** Em MDI, com a ferramenta bem afastada, execute `G0 A90` a partir de A0. O lado da barra que estava virado para si (a frente) tem de passar para cima. Se for a parte de trás a subir, pare: o sentido está invertido para este pós-processador. Não execute o programa.
2. **Verifique a porca da pinça em relação à bucha.** O rebaixo A90 é o que chega mais perto da bucha. O centro da respetiva ferramenta alcança X-1 em Z0.357. Verifique a distância de segurança da porca nessa posição com 1.5 in de barra fora das maxilas.
3. **Verifique a rotação com Z no topo.** Mova Z em modo jog até ao topo (`G53 G0 Z0`) e certifique-se de que a ponta da ferramenta e a porca não tocam na barra, na bucha nem nas maxilas durante uma volta completa de A. A verificação da rotação de indexação conhece apenas a matéria-prima e a peça.
4. **Conheça a sua posição G30.** Cada mudança de ferramenta vai para a posição G30 memorizada, e A pode rodar aí. Mantenha o Z da posição G30 memorizada no topo do curso e certifique-se de que a ferramenta não toca na peça no ângulo A memorizado.
5. **Primeiro, faça um corte em vazio.** Suba o G54 Z em 1 in e execute o programa com um override baixo de avanço e de avanço rápido, em modo bloco a bloco. Observe cada linha `G0 A`.
6. **Faça o corte.** Depois, reponha o G54 Z e faça o corte da peça. Mantenha uma mão no botão de pausa de avanço (feed hold). Em X-0.68 in, meça 0.712 in entre as faces planas A-90 e A90. Em X-0.35 in, meça 0.714 in entre as faces planas A0 e A180.

<a id="what-the-post-refuses"></a>

## O que o pós-processador recusa

`tormach.cps` indexa A entre as operações. Também pós-processa uma operação que roda A durante o corte (4 eixos contínuo, por exemplo Rotary Parallel): A continua a contar para além de 360, e os movimentos que rodam A são executados em `G93`. Recusa os casos seguintes, identifica na mensagem de que caso se trata e não escreve nenhum ficheiro:

| Caso | A mensagem de recusa contém |
|---|---|
| A muda dentro de uma operação, mas o ficheiro da máquina não declara nenhuma velocidade de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A continua a rodar num só sentido para além do curso de A (a contagem de A prossegue, o PathPilot não a reinicia) | `A counts on through 360` |
| Uma inclinação que um eixo A em torno de X não consegue fazer (uma inclinação em B ou C) | `the A axis about X cannot reach it` |
| Um ângulo A fora do curso definido no ficheiro da máquina | `is beyond the A axis travel` |
| Um arco numa operação indexada | `arc on an indexed A` ... `the indexed frame posts lines only` |

A saída contínua de 4 eixos para o microARC 4 é suportada. Quatro testes de movimento escritos à mão no simulador PathPilot confirmam o comportamento do comando. O programa contínuo pós-processado ainda precisa de uma execução no simulador e de uma verificação no hardware. Faça lentamente um corte em vazio de um programa contínuo antes de fazer um corte com ele.

Outras limitações atuais do trabalho indexado:

- A operação de furação com broca (Drill) não aceita inclinação, pelo que um furo numa face lateral não é um ciclo de furação. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md).
- A simulação da matéria-prima não avalia um programa inclinado (acima).

## Imagens a adicionar

A captura da interface sem ecrã (headless) está disponível. Estas imagens do guia ainda precisam de ser capturadas e verificadas:

- A barra, a caixa da matéria-prima e a deslocação do zero peça na linha de centro de A.
- O separador Heights com **Tilted plane (3+2)** assinalado para Flat A90.
- As cinco trajetórias do utensílio com **Paths** ativado.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
