+++
title = "Sua primeira peça de 4 eixos"
description = "Corte quatro planos e uma ranhura transversal em uma barra redonda com a Tormach 770MX e a microARC 4, uma face indexada por vez (3+1)."
weight = 6
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Este guia faz uma pequena peça do início ao fim em uma **Tormach 770MX** com uma mesa rotativa **microARC 4**: uma barra redonda com um plano em cada uma de quatro faces e uma ranhura transversal em uma delas. O trabalho é *indexado*, também chamado de 3+1: o eixo A gira a barra até um ângulo e para, e então é executado um corte comum de 3 eixos. O eixo A nunca gira durante um corte.

Você precisa do arquivo de máquina `tormach-770mx-microarc4.mch` e do pós-processador `tormach.cps`. Ambos são fornecidos com o CamCraft, como a máquina `Tormach 770MX + microARC 4` e o pós-processador `Tormach PathPilot`.

Arquivos complementares no repositório:

- `examples/first-4axis-part.camproj`: o projeto concluído.
- `examples/models/first-4axis-part.obj`: o modelo da peça acabada.
- `examples/first-4axis-part.nc`: o programa que o projeto gera no pós-processamento. Cada trecho de código G desta página foi copiado deste arquivo.

Abra o projeto no aplicativo com **Open**, ou pós-processe-o pela [linha de comando](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

O trabalho contínuo de 4 eixos, em que A gira durante o corte, é um trabalho diferente e não é apresentado passo a passo aqui. `tormach.cps` faz o pós-processamento dele. Quatro testes de movimento escritos à mão no simulador PathPilot confirmam o comportamento do comando. O programa contínuo pós-processado ainda precisa de uma execução no simulador e de uma verificação no hardware. Consulte [Seu primeiro programa contínuo de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md), [4 eixos contínuo](@/guide/multi-axis/continuous-4-axis.md) e [O que o pós-processador recusa](#what-the-post-refuses) abaixo.

Este passo a passo coloca a placa no lado esquerdo da mesa da máquina. Para um eixo rotativo no lado direito, consulte [Um eixo rotativo no lado direito da mesa da máquina](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## A peça e como ela é fixada

A matéria-prima é uma barra redonda de 3/4 in de alumínio 6061, com no mínimo 2.5 in de comprimento. Prenda-a na placa da microARC 4 com 1.5 in para fora das castanhas. Cada corte é raso, por isso uma primeira execução tem um risco pequeno.

| Operação | Indexação | Ferramenta | Corte |
|---|---|---|---|
| Plano A-90 | `G0 A-90` | T1, fresa de topo reto de 1/4 in | Um plano 0.020 in abaixo da superfície externa da barra |
| Plano A0 | `G0 A0` | T1 | Um plano 0.015 in abaixo da superfície externa, na face superior |
| Plano A90 | `G0 A90` | T1 | Um plano 0.018 in abaixo da superfície externa, oposto a A-90 |
| Plano A180 | `G0 A180` | T1 | Um plano 0.021 in abaixo da superfície externa, oposto a A0 |
| Ranhura transversal A0 | `G0 A0` | T2, fresa de topo reto de 1/8 in | Uma ranhura de 1/8 in de largura atravessando o plano superior, a 1/2 in da extremidade livre, 0.030 in abaixo da superfície externa da barra |

A ranhura transversal marca a face que estava para cima em A0.

Cada plano tem extremidades arredondadas porque a ferramenta de 1/4 in o faz em um único passe ao longo da barra. Na linha de centro de um plano, cada extremidade se estende 0.125 in além do trecho percorrido pelo centro da ferramenta. O modelo `first-4axis-part.obj` inclui essas extremidades arredondadas.

O CamCraft não cria uma preparação para cada ângulo. Uma única preparação contém todas as cinco operações, e cada operação tem sua própria indexação. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md) para ver as regras em que esta página se baseia.

## Máquina, pós-processador e unidade

1. **Monte a máquina.** No Browser, clique na linha **Machine**. Na lista **Library**, escolha `Tormach 770MX + microARC 4`. A máquina é montada imediatamente. O arquivo de máquina declara um eixo rotativo chamado A, em torno de X, sem limite de curso (o PathPilot trata A como contínuo, sem limite de software). Ele também declara `nose_to_axis` 10.6 (polegadas, do nariz do fuso até a linha de centro de A, no topo de Z). A [verificação do giro na indexação](@/guide/multi-axis/checks.md) usa esse número.
2. **Escolha o pós-processador.** No navegador, clique na linha **Post** e escolha `Tormach PathPilot` na lista.
3. **Defina a unidade.** Na mesma página, na linha **Program units**, escolha **Inches**. A unidade do documento também é a unidade do programa pós-processado, por isso este programa começa com `G20`.

## Modelo, matéria-prima e deslocamento de ponto zero

1. **Importe o modelo.** Escolha **File** > **Import model…** e selecione `examples/models/first-4axis-part.obj`. Um arquivo OBJ não tem unidade, e o CamCraft lê os números dele como milímetros. A página Stock mostra o tamanho do modelo: 1.5 x 0.75 x 0.75 in. O eixo da barra é o eixo X. A extremidade livre está em X 0, e o eixo passa por Y 0, Z 0.
2. **Ajuste a matéria-prima.** Abra o menu do grupo **Setup** (clique no nome dele abaixo dos botões) e escolha {{ <icon name="tree-stock" /> }} **Stock**. Escolha **Box** e **Around the model**, e defina **Add sides**, **Add top** e **Add bottom** como 0. Cada valor é aplicado quando você sai do respectivo campo. A matéria-prima agora é a caixa em que a barra redonda se encaixa: **Length (X)** 1.5, **Width (Y)** 0.75 e **Height (Z)** 0.75, com (em **Position and rotation**) **X center** -0.75, **Y center** 0 e **Z bottom** -0.375. Uma matéria-prima Cylinder sempre fica ao longo de Z, por isso não pode ser uma barra ao longo de X. A caixa toca a barra nas quatro faces que recebem corte neste trabalho.
3. **Verifique o deslocamento de ponto zero.** Clique em {{ <icon name="tree-wcs" /> }} **Origin**. Mantenha **X origin**, **Y origin** e **Z origin** em 0. O deslocamento de ponto zero G54 fica então na extremidade livre da barra, na linha de centro de A.

O deslocamento de ponto zero deve estar na linha de centro de A. `tormach.cps` escreve cada corte indexado no referencial da peça girada, e isso só está correto quando G54 Y0 e Z0 estão na linha em torno da qual a peça gira. Na máquina:

- Defina G54 X0 na face da extremidade livre da barra.
- Defina G54 Y0 na linha de centro: apalpe os dois lados da barra com o relógio comparador e tome o meio.
- Defina G54 Z0 na linha de centro: toque o topo da barra e subtraia o raio, 0.375 in. Z0 é o centro da barra, não o topo dela.
- Marque uma linha no topo da barra em A0. A ranhura transversal deve cortar essa linha.

## Ferramentas

Clique em {{ <icon name="tools" /> }} **Tools**, depois em **New...** e **New tool…**. O editor começa com uma fresa de topo. Crie duas ferramentas:

| Campo | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avanço (in/min) | 15 | 8 |

T1 é uma fresa de topo reto de 1/4 in. A ponta plana dela faz cada rebaixo raso em um único passe. T2 é uma fresa de topo reto de 1/8 in. O diâmetro dela é igual à largura da ranhura transversal. Mantenha os nomes salvos `EM 1/4` e `EM 1/8` da tabela acima.

Escolha **Add tool** para cada uma. As ferramentas saem no pós-processamento como T1 e T2, na ordem da lista. Se a tabela de ferramentas da sua máquina usa outros números, defina **Tool number** em cada ferramenta (0 usa o próximo número livre). Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md).

## As cinco operações

Cada operação é um {{ <icon name="op-slot" /> }} **Slot** do grupo **2D** da faixa de opções: um passe reto entre dois pontos digitados. Para cada linha das tabelas abaixo:

1. Adicione um **Slot**. Defina o campo **Tool** dele e mantenha **Source** em Stock.
2. Clique em **Rename**, digite o nome e escolha **Apply name**.
3. Na aba **Geometry**, digite as duas extremidades na seção **Manual** (**A X**, **A Y**, **B X**, **B Y**) e o valor de **Slot width**.
4. Na aba **Heights**, defina as três alturas e o **Stepdown**. Para cada altura, defina **From** como **Top of stock** e digite o **Offset**.
5. Na aba **Heights**, marque **Tilted plane (3+2)** para uma face indexada e digite **Tool axis A** e **Tool axis B**. Mantenha **Plane origin X**, **Plane origin Y** e **Plane origin Z** em 0: a origem do plano fica então na linha de centro de A. O rebaixo em A0 e a ranhura transversal não precisam de inclinação.
6. Na aba **Feeds**, digite **Feed** e **Plunge feed**.
7. Clique em {{ <icon name="act-generate" /> }} **Generate**.

A indexação de cada operação:

| Operação | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Plano A-90 | EM 1/4 | ativado | -90 | 0 |
| Plano A0 | EM 1/4 | desativado | | |
| Plano A90 | EM 1/4 | ativado | 90 | 0 |
| Plano A180 | EM 1/4 | ativado | 0 | 180 |
| Ranhura transversal A0 | EM 1/8 | desativado | | |

O corte de cada operação (polegadas):

| Operação | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Plano A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Plano A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Plano A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Plano A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Ranhura transversal A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Mantenha os demais ajustes nos valores padrão. Uma nova operação vem com **Coolant** em Flood, então o programa escreve `M8`.

Três fatos explicam esses números:

- **O topo da matéria-prima é o mesmo em todas as faces.** Uma operação inclinada mede suas alturas ao longo do eixo da ferramenta a partir da origem do plano. A origem do plano está na linha de centro de A e a caixa da matéria-prima está centrada nela, portanto o topo da matéria-prima fica a 0.375 in da linha de centro em todas as quatro faces. Cada rebaixo usa um deslocamento de fundo diferente.
- **As extremidades das ranhuras são digitadas no plano inclinado.** Para A-90, A90 e A 0 B 180, o X do plano é o X da máquina, ao longo da barra. Use o intervalo em X daquela face, com Y definido como zero nas duas extremidades.
- **A face oposta ao topo é A 0, B 180.** A página aceita **Tool axis A** somente de -90 a 90; um ângulo fora de `-90..90` é recusado, e a mensagem o cita pelo nome e indica A 0, B 180. Digite A 0 e B 180 para essa face. A verificação da máquina e o pós-processador leem essa pose como A180.

Uma operação inclinada aceita geometria digitada ou um modelo inteiro. Ela recusa uma face ou aresta selecionada: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (um plano inclinado ainda não pode indexar uma seleção; selecione um modelo inteiro). É por isso que esta peça usa ranhuras digitadas.

<a id="check-it"></a>

## Verifique

Clique em {{ <icon name="act-show-paths" /> }} **Paths** e observe cada trajetória da ferramenta: um passe ao longo de cada uma das quatro faces e um passe transversal no topo.

Ao pós-processar, o CamCraft executa estas verificações no programa indexado:

- **A verificação da máquina.** Cada ângulo A deve estar dentro do curso declarado no arquivo da máquina.
- **O giro da indexação.** Antes de cada indexação, o programa eleva Z até o topo do curso. A verificação garante que a ponta da ferramenta fique livre do raio que a matéria-prima e a peça varrem quando A gira, com uma margem de 5 mm. Ela usa o valor `nose_to_axis` do arquivo da máquina. Ela não conhece a sua placa nem as castanhas dela. Ela também precisa saber onde G54 está em relação à linha de centro de A. Clique na linha **Machine** da preparação e marque **This setup states its WCS origin from the rotary pivot**. X, Y e Z começam em 0: G54 Y0 Z0 está na linha de centro de A neste trabalho, portanto mantenha-os. Sem isso, o pós-processamento é recusado (`rotary pivot not stated`).
- **Haste e porta-ferramenta.** A haste e o porta-ferramenta da ferramenta são conferidos em relação à matéria-prima e à peça ao longo dos movimentos inclinados.

A exibição da matéria-prima pode mostrar a remoção de material pela ferramenta inclinada. O veredito da matéria-prima não avalia um programa inclinado. Uma imagem de {{ <icon name="act-simulate" /> }} **Simulate** não é uma verificação de invasão indevida da ferramenta na peça (gouge). **Deviate** e o resultado do pós-processamento informam que a matéria-prima não foi avaliada. O resultado do pós-processamento diz:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Isso é uma declaração de que a matéria-prima não foi avaliada. Não é uma aprovação. O programa ainda é pós-processado. A prova para esta peça é o simulador PathPilot e um corte em vazio, abaixo. Consulte [Verificações](@/guide/multi-axis/checks.md).

## Pós-processe o programa

Clique em {{ <icon name="act-post" /> }} **Post** e salve `first-4axis-part.nc`. A linha de status informa as cinco operações e repete o aviso "did not judge" (não avaliou). Para obter um comentário em cada bloco, marque primeiro **Explain G-code (add a comment to each block)** na página Post.

O programa começa em polegadas, troca para T1 e faz a primeira indexação:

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

Leia-o nesta ordem:

- **A indexação.** `G53 G0 Z0` eleva Z até o topo do curso. Depois, `G0 A-90` gira a mesa rotativa, sozinho em sua linha. Nenhuma palavra A está em um movimento de corte.
- **As duas notas** antes da primeira indexação informam ao operador onde G54 deve estar e que o programa não escreve nenhum código de travamento do eixo rotativo. O microARC 4 não tem trava do eixo.
- **O corte.** Após a indexação, Z é a distância a partir da linha de centro. Em A-90, o centro da ferramenta se desloca de X-0.9 a X-0.4 em Z0.355. A superfície externa da barra em Z0.375 é o topo da matéria-prima.
- O fuso permanece ligado. Os quatro rebaixos usam T1 a 6000 rpm. Entre eles, o programa não escreve nenhum `M5`, nenhum novo `S6000 M3` e nenhum `M9`. Somente a indexação eleva Z até o topo do curso.

Cada indexação leva a sua face até a ferramenta. Compare os pontos finais em X e a altura em Z nas duas linhas `G1` de cada rebaixo. Y permanece em zero porque cada passe segue pelo meio da sua face. A pose A 0, B 180 sai no pós-processamento como A180.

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

A ranhura transversal troca para T2. A troca de ferramenta começa com `G30`, e um `G30` sem palavras de eixo move cada eixo até a posição G30 armazenada, inclusive A. Por isso, a operação declara sua indexação novamente após a troca de ferramenta:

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

A ranhura desce em passos de 0.010 in até Z0.345, e o programa termina com Z no topo do curso. Ele não escreve nenhum `G30` e nenhum movimento de A no final. A última operação está em A0, portanto a mesa rotativa permanece em A0:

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

A simulação de matéria-prima do CamCraft não avalia este programa, portanto execute-o em um simulador PathPilot antes da máquina. O PathPilot HUB da Tormach tem um simulador da 770MX.

1. Inicie um simulador da 770MX. Nos ajustes do PathPilot, selecione o microARC 4 como 4º eixo. Os documentos da Tormach sobre o microARC 4 apresentam os passos.
2. Insira T1 e T2 na tabela de ferramentas, com um comprimento para cada uma.
3. Defina G54 de modo que o programa tenha espaço: Z0 é o centro da barra, e os cortes ficam em aproximadamente Z0.36.
4. Carregue `first-4axis-part.nc` e execute-o.

Verifique estes pontos:

- O programa é carregado sem erros e é executado até `M30`.
- Há cinco linhas de indexação, nesta ordem: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` é a linha antes de cada indexação, e Z está no topo do curso quando A gira.
- A gira somente em sua própria linha. A posição de A não muda durante um movimento `G1`.
- Em cada ângulo A, o rebaixo segue o intervalo em X e a altura em Z daquela face.

## Na máquina

O simulador não mostra a sua placa, os comprimentos das suas ferramentas nem o sentido em que a sua mesa rotativa gira. Execute estes passos na ordem:

1. **Verifique o sentido de A.** Em MDI, com a ferramenta bem afastada, execute `G0 A90` a partir de A0. O lado da barra que estava voltado para você (a frente) deve vir para o topo. Se a parte de trás subir, pare: o sentido está invertido para este pós-processador. Não execute o programa.
2. **Verifique a porca da pinça em relação à placa.** O rebaixo A90 é o que chega mais perto da placa. O centro da ferramenta dele alcança X-1 em Z0.357. Verifique a distância de segurança da porca nessa posição com 1.5 in de barra para fora das castanhas.
3. **Verifique o giro com Z no topo.** Mova Z em jog até o topo (`G53 G0 Z0`) e certifique-se de que a ponta da ferramenta e a porca não toquem na barra, na placa nem nas castanhas durante uma volta completa de A. A verificação do giro de indexação conhece apenas a matéria-prima e a peça.
4. **Conheça a sua posição G30.** Cada troca de ferramenta vai para a posição G30 armazenada, e A pode girar ali. Mantenha o Z da posição G30 armazenada no topo do curso e certifique-se de que a ferramenta não toque na peça no ângulo A armazenado.
5. **Primeiro, faça um corte em vazio.** Suba o G54 Z em 1 in e execute o programa com override baixo de avanço e de avanço rápido, no modo bloco a bloco. Observe cada linha `G0 A`.
6. **Faça o corte.** Depois, volte o G54 Z ao lugar e faça o corte da peça. Mantenha uma mão no botão de pausa de avanço (feed hold). Em X-0.68 in, meça 0.712 in entre as faces planas A-90 e A90. Em X-0.35 in, meça 0.714 in entre as faces planas A0 e A180.

<a id="what-the-post-refuses"></a>

## O que o pós-processador recusa

`tormach.cps` indexa A entre as operações. Ele também pós-processa uma operação que gira A durante o corte (4 eixos contínuo, por exemplo Rotary Parallel): A continua contando além de 360, e os movimentos que giram A são executados em `G93`. Ele recusa os casos a seguir, identifica na mensagem qual é o caso e não grava nenhum arquivo:

| Caso | A mensagem de recusa contém |
|---|---|
| A muda dentro de uma operação, mas o arquivo de máquina não declara nenhuma velocidade de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A continua girando em um só sentido além do curso de A (a contagem de A continua, o PathPilot não a reinicia) | `A counts on through 360` |
| Uma inclinação que um eixo A em torno de X não consegue fazer (uma inclinação em B ou C) | `the A axis about X cannot reach it` |
| Um ângulo A fora do curso definido no arquivo de máquina | `is beyond the A axis travel` |
| Um arco em uma operação indexada | `arc on an indexed A` ... `the indexed frame posts lines only` |

A saída contínua de 4 eixos para o microARC 4 é suportada. Quatro testes de movimento escritos à mão no simulador PathPilot confirmam o comportamento do comando. O programa contínuo pós-processado ainda precisa de uma execução no simulador e de uma verificação no hardware. Faça lentamente um corte em vazio de um programa contínuo antes de fazer um corte com ele.

Outras limitações atuais do trabalho indexado:

- A operação de furação (Drill) não aceita inclinação, portanto um furo em uma face lateral não é um ciclo de furação. Consulte [Trabalho indexado](@/guide/multi-axis/indexed.md).
- A simulação da matéria-prima não avalia um programa inclinado (acima).

## Imagens a adicionar

A captura da interface sem tela (headless) está disponível. Estas imagens do guia ainda precisam ser capturadas e verificadas:

- A barra, a caixa da matéria-prima e o deslocamento de ponto zero na linha de centro de A.
- A aba Heights com **Tilted plane (3+2)** marcado para Flat A90.
- As cinco trajetórias da ferramenta com **Paths** ativado.

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
