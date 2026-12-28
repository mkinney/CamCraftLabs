+++
title = "Seu primeiro programa de 4 eixos contínuo"
description = "Prepare, pós-processe e faça um corte em vazio de um programa Rotary Parallel na Tormach 770MX e no microARC 4, com o eixo A girando durante os movimentos de avanço."
weight = 7
+++

> **Trabalho em andamento.** Esta é uma prévia da tradução, não a documentação oficial. Para acessar a documentação de verdade, vá para <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a revisou ainda. Se ela for diferente da página em inglês, vale a página em inglês.

Este guia leva um pequeno trabalho do início ao fim em uma **Tormach 770MX** com uma mesa rotativa **microARC 4**: um passe Rotary Parallel ao longo de uma barra redonda. O trabalho é de 4 eixos *contínuo*: o eixo A gira dentro da operação e, em alguns movimentos de avanço, gira junto com X, Y e Z. Para o trabalho *indexado*, em que A para antes de cada corte, consulte [Sua primeira peça de 4 eixos](@/guide/getting-started/first-4axis-part.md).

**Faça um corte em vazio deste programa antes de fazer um corte em uma barra com ele.** O guia passa por uma execução no simulador PathPilot e por um corte em vazio sem barra na placa, e só então por um corte. Essas duas execuções comprovam o que um programa contínuo precisa comprovar primeiro: que o comando lê as palavras A, os avanços em `G93` e o retorno a `G94` como o pós-processador os escreveu.

A barra continua além do modelo para dentro das castanhas da placa. Por isso, o Rotary Parallel deixa sem usinar a face da extremidade do modelo no lado da placa: um passe descendo por essa face seria um corte que atravessaria a barra. Consulte [A face da extremidade no lado da placa](#the-chuck-side-end-face).

A saída contínua de `tormach.cps` foi escrita a partir de quatro movimentos de teste no simulador PathPilot. Nenhum programa completo foi executado ainda no simulador nem em uma máquina.

Você precisa do arquivo de máquina `tormach-770mx-microarc4.mch` e do pós-processador `tormach.cps`. Ambos são fornecidos com o CamCraft, como a máquina `Tormach 770MX + microARC 4` e o pós-processador `Tormach PathPilot`.

Arquivos complementares no repositório:

- `examples/first-continuous-4axis-part.camproj`: o projeto concluído.
- `examples/models/first-continuous-4axis-part.obj`: o modelo.
- `examples/first-continuous-4axis-part.nc`: o programa que o projeto pós-processa. Cada trecho de código G nesta página foi copiado deste arquivo.

Abra o projeto no aplicativo com **Open**, ou pós-processe-o pela [linha de comando](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Este passo a passo coloca a placa no lado esquerdo da mesa da máquina. Para um eixo rotativo no lado direito, consulte [Um eixo rotativo no lado direito da mesa da máquina](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## O trabalho e como a barra é fixada

A matéria-prima é uma barra redonda de 3/4 in na placa do microARC 4, com 2 in para fora das castanhas. O modelo é um cilindro simples, com 0.680 in de diâmetro e 1.25 in de comprimento, na extremidade livre da barra. Uma única operação, um passe Rotary Parallel com uma fresa esférica de 1/8 in, faz o acabamento do modelo.

![Vista lateral e vista da extremidade da barra na placa: G54 X0 na face da extremidade livre, Y0 e Z0 na linha de centro de A, e o modelo como um contorno tracejado.](../../../guide-pictures/first-continuous-4axis-setup.svg)

O eixo da barra é o eixo X, porque o microARC 4 gira em torno de X. O deslocamento de ponto zero G54 está na extremidade livre da barra, na linha de centro de A.

## Máquina, pós-processador e unidade

1. **Monte a máquina.** No navegador, clique na linha **Machine**. Na lista **Library**, escolha `Tormach 770MX + microARC 4`.
2. **Escolha o pós-processador.** No navegador, clique na linha **Post** e escolha `Tormach PathPilot` na lista.
3. **Defina a unidade.** Na mesma página, na linha **Program units**, escolha **Inches**. Este programa começa com `G20`.

O arquivo de máquina declara quatro coisas sobre o eixo A. Compare cada uma delas com a sua máquina antes de confiar em um programa:

| No arquivo de máquina | Valor | O que o utiliza |
|---|---|---|
| Um eixo rotativo em torno de X | `axis` 1, 0, 0 | O eixo ajustado pela operação precisa estar nesta linha. A letra pós-processada é A. |
| Curso de A | Não declarado | O arquivo fornecido permite a contagem contínua de A. Ele não fornece nenhum limite de posição de A para a verificação da máquina nem para o pós-processador. |
| `nose_to_axis` | 10.6 (polegadas) | A [verificação do giro de indexação](@/guide/multi-axis/checks.md). É a distância de catálogo do nariz do fuso até a linha de centro de A, com Z no topo. |
| A `max_normal_speed` | 360 (graus por minuto) | O pós-processador limita cada giro de A a esta velocidade. Um arquivo de máquina sem velocidade de A é recusado. |

A velocidade de A de 360 graus por minuto é a velocidade que o simulador PathPilot executou nos movimentos de teste. Não é um dado da Tormach. O curso de A não é declarado nem no arquivo fornecido nem neste projeto de exemplo. Isso não verifica as configurações do PathPilot nem os cabos e os dispositivos de fixação da peça da máquina. Se a sua máquina tiver outros valores, edite uma cópia do arquivo de máquina: consulte [Tipos de máquina](@/guide/check-and-post/machines.md).

## Modelo, matéria-prima e deslocamento de ponto zero

1. **Importe o modelo.** Escolha **File** > **Import model…** e selecione `examples/models/first-continuous-4axis-part.obj`. Um arquivo OBJ não tem unidade, e o CamCraft lê os números dele como milímetros. O eixo do modelo é o eixo X. A extremidade livre dele está em X 0, e o eixo passa por Y 0, Z 0.
2. **Defina a matéria-prima.** Abra o menu do grupo **Setup** (clique no nome dele abaixo dos botões) e escolha {{ <icon name="tree-stock" /> }} **Stock**. Escolha **Box** e **Fixed size**. Digite **Length (X)** 2, **Width (Y)** 0.75 e **Height (Z)** 0.75, depois, em **Position and rotation**, **X center** -1, **Y center** 0 e **Z bottom** -0.375. Cada valor é aplicado quando você sai do respectivo campo. A caixa é o trecho de 2 in da barra que está para fora das castanhas. Uma matéria-prima Cylinder sempre fica ao longo de Z, portanto não pode ser uma barra ao longo de X.
3. **Verifique o deslocamento de ponto zero.** Clique em {{ <icon name="tree-wcs" /> }} **Origin**. Mantenha **X origin**, **Y origin** e **Z origin** em 0.

Você não informa ao CamCraft onde está o eixo rotativo. Uma operação rotativa ajusta o eixo de revolução a partir do modelo, e esse eixo precisa estar na linha do eixo A da máquina. O pós-processador então gira cada ponto em torno do deslocamento de ponto zero. Por isso, G54 Y0 e Z0 precisam estar na linha em torno da qual a mesa gira. Na máquina:

- Defina G54 X0 na face da extremidade livre da barra.
- Encontre a linha de centro de A em Y: meça com o relógio comparador os dois lados de uma barra redonda na placa e tome o ponto médio. Defina ali o G54 Y0.
- Encontre a linha de centro de A em Z: toque o topo da barra e subtraia o raio dela, 0.375 in. Defina ali o G54 Z0. Z0 é o centro da barra, não o topo dela.
- Verifique: gire A em 180 graus e meça a barra novamente com o relógio comparador. Se as duas leituras forem diferentes, a barra não está girando centrada na placa, e metade da diferença é o erro da sua linha de centro.
- Defina A como 0 onde você quiser. Este trabalho não tem nenhum elemento geométrico que exija um ângulo específico, mas o primeiro movimento de A do programa é absoluto.

## A ferramenta

Use uma fresa esférica de 1/8 in. A ponta arredondada dela segue os pontos de contato radiais do passe. O Rotary Parallel também planeja com uma fresa de topo reto ou uma fresa toroidal, mas um programa assim ainda não pode ser pós-processado: o material que ela deixa não é medido. Para uma peça em que você queira fazer um corte, use a ferramenta de ponta esférica (fresa esférica).

Clique em {{ <icon name="tools" /> }} **Tools**, depois em **New...** e **New tool…**. Defina **Type** como **Ball nose** e digite estes valores:

| Campo | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avanço (in/min) | 8 |

Escolha **Add tool**. A rotação e os avanços neste projeto são os números do exemplo. Eles não são uma recomendação para a sua máquina, ferramenta ou material.

O canal é mais longo que o raio da barra, 0.375 in, porque a ferramenta desce pela face da extremidade livre até a linha de centro de A. Consulte [Verificação](#check-it).

## A operação

Adicione uma operação {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** pelo grupo **Multi-axis** da faixa de opções. Defina o campo **Tool** dela como `BN 1/8`, a fresa esférica, e o campo **Source** como o modelo, `first-continuous-4axis-part`. Clique em **Rename**, digite `Journal` e escolha **Apply name**. Depois, defina estes valores:

| Aba | Configuração | Valor |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (desative **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | ativado |

Clique em {{ <icon name="act-generate" /> }} **Generate**.

Estes pontos explicam os números:

- **A distância de segurança é um raio.** O Rotary Parallel lê **Clearance Z** como uma distância a partir do eixo da barra. 0.875 in fica 1/2 in para fora da superfície externa da barra. A ferramenta sai até esse raio antes que o A gire entre dois passes.
- **O topo e o fundo abrangem a barra inteira.** **Bottom Z** é o ponto mais baixo em que a ferramenta toca a barra na posição em que ela está. Em -0.375, os passes dão a volta completa na barra. Um Bottom Z acima do eixo limita o corte ao arco superior da barra.
- **A tolerância e o passo lateral são grosseiros.** Eles mantêm o programa curto (2871 linhas) para uma primeira execução. Eles não produzem uma boa superfície.

Estes pontos diferenciam as outras operações contínuas:

- **Rotary Contour** faz cortes em anéis em torno de uma barra apoiada sobre o seu eixo, em pé. Ele recusa uma barra deitada ao longo de X e indica o Rotary Parallel.
- **Rotary Offset** faz o desbaste em anéis ao redor da barra. Cada nível que faz corte leva duas voltas do A. O arquivo de máquina fornecido agora permite contagens contínuas do A, portanto a antiga recusa por curso de -360..360 não se aplica mais. Este guia usa o Rotary Parallel no seu passe de acabamento. Nenhuma execução do Rotary Offset em máquina está comprovada aqui.
- Nenhuma operação enrola um desenho (texto ou um padrão de ranhuras) em torno de um cilindro. Consulte [4 eixos contínuos](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Verifique

Clique em {{ <icon name="act-show-paths" /> }} **Paths** e observe a trajetória da ferramenta. A figura abaixo mostra cada movimento do programa pós-processado, com o X ao longo da barra e o ângulo A na vertical da página.

![Cada movimento do programa, desenrolado: passes em avanço que percorrem a barra em um ângulo A, giram o A ao atravessar a face da extremidade livre e voltam em outro ângulo, com avanços rápidos na extremidade do lado da placa.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Os movimentos em avanço fazem passes ao longo da barra. Um passe percorre a barra em um ângulo A. Na extremidade livre, ele passa além do fim do modelo, gira o A ao atravessar a face da extremidade e volta em outro ângulo. Na extremidade do lado da placa, a ferramenta para em X-1.25, sai até o raio da distância de segurança, gira o A ali em avanço rápido, em pequenos incrementos, e volta para dentro.

**A face da extremidade livre.** Na extremidade livre, os passes vão 1/16 in (o raio da ferramenta) além do modelo, e ali a ferramenta desce pela face da extremidade até a linha de centro do A: o programa tem movimentos em avanço em X0.0625 com Z abaixo de 0. Ali há apenas ar, porque o material bruto termina em X0.

<a id="the-chuck-side-end-face"></a>

### A face da extremidade do lado da placa

Na extremidade da placa, o material bruto continua por 3/4 in além do modelo, para dentro das castanhas. Um passe descendo por essa face de extremidade abriria um canal de 1/8 in de largura, da superfície externa da barra até o centro dela, e a peça se soltaria da barra. O Rotary Parallel lê o material bruto e não usina essa face de extremidade. O programa não tem nenhum movimento em avanço além de X-1.25, e em X-1.25 a ferramenta permanece no raio do modelo. A operação informa isso em uma nota, em milímetros:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

A regra é esta. Quando o material bruto continua além de uma extremidade do modelo por mais de um diâmetro da ferramenta, o centro da ponta esférica não passa além dessa extremidade do modelo. Metade da esfera passa além dela, e ali o corte não vai mais fundo que a superfície do modelo. Quando o material bruto termina junto com o modelo, ou continua por um diâmetro da ferramenta ou menos, o corte na face da extremidade vai até a linha de centro, como na extremidade livre.

A operação tem uma segunda nota. Ela diz que os passes dão a volta completa na barra, portanto a máquina deve girar a peça por uma volta completa do A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

O CamCraft conhece somente o material bruto que você define. Defina o material bruto com o mesmo comprimento da parte da barra que está fora das castanhas. Se o material bruto terminar onde o modelo termina, o CamCraft entende que ali há apenas ar, e o corte do programa atravessa a barra.

Quando você pós-processa, o CamCraft também executa estas verificações:

- **A verificação da máquina.** Se um arquivo de máquina informar o curso do A, cada ângulo A deve estar dentro desse curso. O arquivo fornecido e este exemplo não informam nenhum curso do A, portanto esta verificação não fornece nenhum limite de posição para o A.
- **A verificação radial.** A fresa é verificada em relação ao modelo, à procura de invasões, quando a operação é gerada.

A exibição do material bruto pode mostrar a remoção de material enquanto a peça gira. O veredito sobre o material bruto não avalia um programa com eixo rotativo. Uma imagem de {{ <icon name="act-simulate" /> }} **Simulate** não é uma verificação de invasões. **Deviate** e o resultado do pós-processamento informam que o material bruto não foi avaliado. O resultado do pós-processamento começa assim:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Isso é uma declaração de que o material bruto não foi avaliado. Não é uma aprovação. O programa ainda é pós-processado. Consulte [Verificações](@/guide/multi-axis/checks.md).

## Pós-processe o programa

Clique em {{ <icon name="act-post" /> }} **Post** e salve `first-continuous-4axis-part.nc`. O programa começa como um programa indexado: o Z vai até o topo do curso, e o A vai até o seu primeiro ângulo em uma linha própria.

```gcode
(Tormach 770MX + microARC 4)
G20 G17 G90 G91.1 G94 G40 G49 G80
G64 P0.001
(SETUP: Setup1)
(OPERATION: Journal - ROTARY PARALLEL - G54)
G17 G90 G54 G40 G49 G80
(T1 BN 1/8 - BALL-NOSE D0.125 R0.0625)
G53 G0 Z0
G30
T1 M6
G43 H1
G53 G0 Z0
(SPINDLE 8000 RPM NEEDS THE HIGH BELT RANGE)
S8000 M3
M8
(4TH AXIS A ABOUT X - G54 Y0 Z0 ON THE A CENTERLINE)
(NO A CLAMP CODE - RELEASE ANY MANUAL ROTARY CLAMP)
G53 G0 Z0
G0 A44.604
G0 X-1.25 Y0
G0 X-1.25 Y0 Z0.875
G1 X-1.25 Y0 Z0.3399 F2
G1 X-1.1793 Y0 Z0.3399 F8
```

Depois do primeiro movimento do A, o Z é a distância a partir da linha de centro do A. O primeiro passe está em Z0.3399, o raio do modelo. Um movimento que não gira o A é um movimento `G94` comum: a sua palavra F é em polegadas por minuto.

### Um movimento que gira o A junto com X, Y e Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

O pós-processador grava `G93` no primeiro movimento em avanço que gira o A junto com X, Y ou Z. `G93` é o avanço em tempo inverso: a palavra F não é uma velocidade. Ela é 1 dividido pelo tempo do movimento em minutos, e cada linha `G93` tem a sua própria palavra F.

- `F7.347` é 1/7.347 de minuto, cerca de 8.2 segundos, para um movimento de 1.089 in. Esse é o avanço de 8 in/min da operação.
- Um movimento curto tem uma palavra F grande. `F812.641` é um movimento de 0.07 segundo. Uma palavra F grande em `G93` não é uma velocidade alta.

O pós-processador usa `G93` por causa do que o simulador do PathPilot fez com o outro modo. Em `G94`, `G1 X4 A180 F20` levou 12 segundos: o comando aplicou o F somente à distância em X, Y, Z, e o A acompanhou no mesmo tempo (leitura 2 do Hub). Um movimento com uma distância pequena em X, Y, Z e um giro grande do A faria então o A girar tão rápido quanto a distância curta permitisse. Com `G93`, o pós-processador informa o tempo de cada movimento. O simulador aceitou `G93` e executou `G93 G1 X4 A180 F5` em 12 segundos, o que é 1/5 de minuto (leitura 3 do Hub).

### O limite de velocidade do A, e um movimento que gira somente o A

O pós-processador atribui a cada movimento o maior de dois tempos: o tempo para a ferramenta percorrer a sua trajetória no avanço da operação, e o tempo para o A girar na velocidade do A definida no arquivo de máquina. O limite do comprimento da trajetória inclui o percurso curvo em relação à peça entre as palavras XYZ e A arredondadas. O arredondamento torna um movimento mais lento, não mais rápido.

```gcode
G1 X0.0625 Y0 Z-0.032 A187.5 F153.977
G1 X0.0625 Y0 Z-0.0321 A186.086 F254.596
G1 X0.0625 Y0 Z-0.0322 A183.75 F154.109
G94
G1 A182.334 F360
G1 A180 F360
G1 A178.582 F360
G1 A176.25 F360
G93 G1 X0.0625 Y0 Z-0.0321 A174.829 F253.342
G1 X0.0625 Y0 Z-0.032 A172.5 F154.572
```

- Estes movimentos são na face da extremidade livre, onde a trajetória é curta e o giro do A é grande. A velocidade do A determina o tempo: de A186.086 a A183.75 são 2.336 graus, e 2.336 x 154.109 são 360 graus por minuto.
- `G94` fica em uma linha própria antes de um movimento que não é um avanço `G93`.
- `G1 A182.334 F360` gira somente o A. Ele permanece em `G94`, e a sua palavra F é em graus por minuto: no simulador, `G1 A180 F360` levou 30 segundos (leitura 4 do Hub).
- `G93` está no próximo movimento que gira o A junto com X, Y ou Z.

### O A continua contando

O mesmo trecho passa por 180 graus: A182.334, A180, A178.582. O pós-processador não grava A-177.666 para o ângulo anterior a 180. No simulador, a partir de A350, o movimento `G1 A10 F360` girou o A para trás por 340 graus e parou em 10 (leitura 1 do Hub): o PathPilot lê o A como um simples número de graus. Ele não reinicia a contagem em 360 e não toma o caminho mais curto. Portanto, cada palavra A é o ângulo mais próximo do anterior, e a contagem continua além de 180 e além de 360.

![A palavra A de cada linha do programa: ela permanece entre -85.741 e 265.687 graus; a escala do gráfico não é um limite da máquina, e as linhas em G93 estão marcadas abaixo.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Neste programa, o A permanece entre -85.741 e 265.687 graus. Um programa que gira além de um limite definido em um arquivo de máquina personalizado é recusado. O arquivo fornecido não tem esse limite para o A. O pós-processador não grava um desenrolamento do A dentro de uma operação.

### O fim da operação

```gcode
G1 X0 Y0 Z0.3399 F8
G93 G1 X0.0031 Y0 Z0.3399 A265.686 F2444.083
G94
G0 X0.0031 Y0 Z0.875
M9
M5
G53 G0 Z0
M30
```

`G94` volta antes do último avanço rápido, portanto nenhuma operação termina em `G93`. O programa termina com o Z no topo do curso e o A no seu último ângulo, 265.686. A próxima operação de um programa mais longo levanta o Z e informa o seu próprio primeiro A entre -180 e 180.

<a id="what-the-post-refuses"></a>

## O que o pós-processador recusa

`tormach.cps` recusa estes casos, identificando pelo nome o caso recusado, e não grava nenhum arquivo:

| Caso | A mensagem de recusa contém |
|---|---|
| A muda dentro de uma operação, mas o arquivo de máquina não declara nenhuma velocidade de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| O A gira além do curso do A informado em um arquivo de máquina personalizado | `A counts on through 360 (PathPilot does not roll A over)` |
| Um arco, um ciclo fixo ou um movimento de apalpador que giraria o A | `the post writes a turning A on straight G0 / G1 moves only` |
| Um movimento que gira o A a partir de um ponto inicial que o pós-processador não conhece | `its path and time cannot be judged` |
| Um movimento que gira A e não pode ser dividido em trechos pequenos o suficiente para permanecer na sua trajetória | `still bows` |
| Uma inclinação que um eixo A em torno de X não consegue fazer (uma inclinação em B ou C) | `the A axis about X cannot reach it` |

A penúltima linha da tabela trata da trajetória entre dois pontos. A máquina move X, Y e Z em linha reta enquanto A gira, portanto a ferramenta não vai em linha reta através da peça. O pós-processador divide cada movimento desse tipo em movimentos mais curtos até que o erro seja menor que 0.0002 in. É por isso que o programa tem muitas linhas `G93` curtas.

Uma recusa não é um erro no seu projeto. Ela informa que o pós-processador não consegue escrever um programa seguro para esse caso. Consulte [Como ler uma recusa](@/guide/reference/refusals.md).

## Valide no simulador PathPilot

Execute o programa em um simulador PathPilot antes de executá-lo na máquina. O PathPilot HUB da Tormach tem um simulador 770MX.

1. Inicie um simulador 770MX. Nas configurações do PathPilot, ative o 4º eixo. Os quatro movimentos de teste foram executados com o PathPilot v2.14.4 e o tipo de 4º eixo `4" 4th Axis`. Os documentos do microARC 4 da Tormach apresentam os passos para a máquina.
2. Insira T1 na tabela de ferramentas, com um comprimento.
3. Defina G54 de modo que o programa tenha espaço: Z0 é a linha de centro do eixo A, e a ferramenta vai de Z0.875 até um pouco abaixo de Z0.
4. Carregue `first-continuous-4axis-part.nc` e execute-o.

Verifique estes pontos. Para relatar um resultado, abra uma nova issue com as versões do CamCraft e do PathPilot, o programa usado e o que você observou:

- O programa é carregado sem erro em uma linha `G93` ou `G94` e é executado até `M30`.
- Na linha 2686, a posição de A é 180. Nas linhas anteriores, A é 183.75 e 182.334. Nas linhas seguintes, desce para 178.582 e 176.25. Não passa por 0.
- A posição de A permanece entre -85.741 e 265.687.
- A linha 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, leva cerca de 8 segundos.
- Depois do programa, o comando está em `G94`.

## Na máquina: bloco a bloco, depois um corte em vazio

O simulador não mostra a sua placa, o comprimento da sua ferramenta nem o sentido em que a sua mesa rotativa gira. Defina o deslocamento de ponto zero com a barra na placa, como descrito acima. Depois retire a barra e siga estes passos na ordem.

1. **Verifique o sentido de A.** Coloque uma barra ou um apontador na placa somente para este passo. Em MDI, com a ferramenta bem afastada, execute `G0 A90` a partir de A0. O lado que estava voltado para você (a frente) deve ir para cima. Se a parte de trás subir, pare: o sentido está invertido para este pós-processador. Não execute o programa.
2. **Esvazie a placa.** O programa vai até X-1.25, e as castanhas estão em X-2. Certifique-se de que a porca da pinça passe livre do corpo da placa e das castanhas nesse X, com a ferramenta no raio da barra.
3. **Conheça a sua posição G30.** A troca de ferramenta vai para a posição G30 armazenada, e A pode girar ali. Mantenha o Z de G30 armazenado no topo do curso.
4. **Execute o início bloco a bloco.** Ajuste os overrides de avanço e de avanço rápido para um valor baixo. Avance linha por linha até a primeira linha `G93` (linha 255). Observe se `G53 G0 Z0` levanta Z antes de `G0 A44.604` e se cada avanço rápido entre dois passes está em Z0.875.
5. **Faça o corte em vazio do programa inteiro.** Mantenha a placa vazia e os overrides baixos, com uma das mãos no feed hold (pausa de avanço). Observe a posição de A passar por 180 perto da linha 2686 sem um salto.
6. **Corte somente depois de um bom corte em vazio.** Se algum dos passos acima não ocorreu como descrito, pare: não coloque uma barra na placa para este programa.

Se cada passo ocorrer como descrito, a sua máquina lê o A contínuo, `G93` e `G94` da forma como o pós-processador os escreve. Registre a versão do PathPilot e o resultado em uma nova issue, com a versão do CamCraft e o programa usado.

## Antes de fazer o corte na barra

O programa deixa sem usinar a face de topo do lado da placa, portanto o corte não atravessa a barra. Nenhum programa contínuo completo foi cortado em uma máquina até agora. Estes pontos ficam sob a sua responsabilidade:

- A matéria-prima no projeto deve ser a barra que está na placa: 3/4 in de diâmetro, 2 in para fora das castanhas, com a extremidade livre em G54 X0. Com uma barra mais longa ou mais grossa, altere a matéria-prima e gere novamente.
- O passe remove 0.035 in do raio da barra em um único corte. Um passe que começa em X-1.25 começa com um mergulho na casca da barra.
- A velocidade e os avanços são os números do exemplo. Eles não são uma recomendação.
- Execute o primeiro corte com overrides baixos e uma das mãos no feed hold (pausa de avanço).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
