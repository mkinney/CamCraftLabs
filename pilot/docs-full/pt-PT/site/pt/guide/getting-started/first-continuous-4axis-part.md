+++
title = "O seu primeiro programa de 4 eixos contínuo"
description = "Prepare, pós-processe e faça um corte em vazio de um programa Rotary Parallel na Tormach 770MX e no microARC 4, com o eixo A a rodar durante os movimentos de avanço."
weight = 7
+++

> **Trabalho em curso.** Esta é uma pré-visualização da tradução, não a documentação oficial. Para a documentação verdadeira, aceda a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Esta página é uma tradução automática. Nenhum falante nativo a reviu ainda. Se for diferente da página em inglês, prevalece a página em inglês.

Este guia leva um pequeno trabalho do início ao fim numa **Tormach 770MX** com uma mesa rotativa **microARC 4**: um passe Rotary Parallel ao longo de uma barra redonda. O trabalho é de 4 eixos *contínuo*: o eixo A roda dentro da operação e, em alguns movimentos de avanço, roda em conjunto com X, Y e Z. Para o trabalho *indexado*, em que A para antes de cada corte, consulte [A sua primeira peça de 4 eixos](@/guide/getting-started/first-4axis-part.md).

**Faça um corte em vazio deste programa antes de fazer um corte numa barra com ele.** O guia passa por uma execução no simulador PathPilot e por um corte em vazio sem barra na bucha, e só depois por um corte. Essas duas execuções comprovam o que um programa contínuo tem de comprovar primeiro: que o comando lê as palavras A, os avanços em `G93` e o regresso a `G94` tal como o pós-processador os escreveu.

A barra prolonga-se para além do modelo até dentro das maxilas da bucha. Por isso, o Rotary Parallel deixa por maquinar a face da extremidade do modelo do lado da bucha: um passe a descer por essa face seria um corte que atravessaria a barra. Consulte [A face da extremidade do lado da bucha](#the-chuck-side-end-face).

A saída contínua de `tormach.cps` foi escrita a partir de quatro movimentos de teste no simulador PathPilot. Ainda não foi executado nenhum programa completo no simulador nem numa máquina.

Precisa do ficheiro de máquina `tormach-770mx-microarc4.mch` e do pós-processador `tormach.cps`. Ambos são fornecidos com o CamCraft, como a máquina `Tormach 770MX + microARC 4` e o pós-processador `Tormach PathPilot`.

Ficheiros complementares no repositório:

- `examples/first-continuous-4axis-part.camproj`: o projeto concluído.
- `examples/models/first-continuous-4axis-part.obj`: o modelo.
- `examples/first-continuous-4axis-part.nc`: o programa que o projeto pós-processa. Cada excerto de código G nesta página foi copiado deste ficheiro.

Abra o projeto na aplicação com **Open**, ou pós-processe-o a partir da [linha de comandos](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Este passo a passo coloca a bucha de aperto no lado esquerdo da mesa da máquina. Para um eixo rotativo no lado direito, consulte [Um eixo rotativo no lado direito da mesa da máquina](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## O trabalho e como a barra é fixada

A matéria-prima é uma barra redonda de 3/4 in na bucha do microARC 4, com 2 in fora das maxilas. O modelo é um cilindro simples, com 0.680 in de diâmetro e 1.25 in de comprimento, na extremidade livre da barra. Uma única operação, um passe Rotary Parallel com uma fresa esférica de 1/8 in, faz o acabamento do modelo.

![Vista lateral e vista de extremidade da barra na bucha: G54 X0 na face da extremidade livre, Y0 e Z0 na linha de centro de A, e o modelo como um contorno tracejado.](../../../guide-pictures/first-continuous-4axis-setup.svg)

O eixo da barra é o eixo X, porque o microARC 4 roda em torno de X. A deslocação do zero peça G54 está na extremidade livre da barra, na linha de centro de A.

## Máquina, pós-processador e unidade

1. **Monte a máquina.** No navegador, clique na linha **Machine**. Na lista **Library**, escolha `Tormach 770MX + microARC 4`.
2. **Escolha o pós-processador.** No navegador, clique na linha **Post** e escolha `Tormach PathPilot` na lista.
3. **Defina a unidade.** Na mesma página, na linha **Program units**, escolha **Inches**. Este programa começa com `G20`.

O ficheiro da máquina declara quatro coisas sobre o eixo A. Compare cada uma delas com a sua máquina antes de confiar num programa:

| No ficheiro da máquina | Valor | O que o utiliza |
|---|---|---|
| Um eixo rotativo em torno de X | `axis` 1, 0, 0 | O eixo ajustado pela operação tem de estar nesta linha. A letra pós-processada é A. |
| Curso de A | Não declarado | O ficheiro fornecido permite a contagem contínua de A. Não fornece nenhum limite de posição de A para a verificação da máquina nem para o pós-processador. |
| `nose_to_axis` | 10.6 (polegadas) | A [verificação da rotação de indexação](@/guide/multi-axis/checks.md). É a distância de catálogo do nariz do fuso até à linha de centro de A, com Z no topo. |
| A `max_normal_speed` | 360 (graus por minuto) | O pós-processador limita cada rotação de A a esta velocidade. Um ficheiro de máquina sem velocidade de A é recusado. |

A velocidade de A de 360 graus por minuto é a velocidade que o simulador PathPilot executou nos movimentos de teste. Não é um valor indicado pela Tormach. O curso de A não está declarado nem no ficheiro fornecido nem neste projeto de exemplo. Isto não verifica as definições do PathPilot nem os cabos e os dispositivos de fixação da peça da máquina. Se a sua máquina tiver outros valores, edite uma cópia do ficheiro da máquina: consulte [Tipos de máquina](@/guide/check-and-post/machines.md).

## Modelo, matéria-prima e deslocação do zero peça

1. **Importe o modelo.** Escolha **File** > **Import model…** e selecione `examples/models/first-continuous-4axis-part.obj`. Um ficheiro OBJ não tem unidade e o CamCraft lê os números dele como milímetros. O eixo do modelo é o eixo X. A extremidade livre está em X 0 e o eixo passa por Y 0, Z 0.
2. **Defina a matéria-prima.** Abra o menu do grupo **Setup** (clique no nome dele por baixo dos botões) e escolha {{ <icon name="tree-stock" /> }} **Stock**. Escolha **Box** e **Fixed size**. Introduza **Length (X)** 2, **Width (Y)** 0.75 e **Height (Z)** 0.75 e depois, em **Position and rotation**, **X center** -1, **Y center** 0 e **Z bottom** -0.375. Cada valor é aplicado quando sai do respetivo campo. A caixa é o troço de 2 in da barra que está fora dos mordentes. Uma matéria-prima Cylinder fica sempre ao longo de Z, por isso não pode ser uma barra ao longo de X.
3. **Verifique a deslocação do zero peça.** Clique em {{ <icon name="tree-wcs" /> }} **Origin**. Mantenha **X origin**, **Y origin** e **Z origin** (os valores da origem) em 0.

Não indica ao CamCraft onde está o eixo rotativo. Uma operação rotativa ajusta o eixo de revolução a partir do modelo, e esse eixo tem de estar na linha do eixo A da máquina. O pós-processador roda depois cada ponto em torno da deslocação do zero peça. Por isso, G54 Y0 e Z0 têm de estar na linha em torno da qual a mesa rotativa roda. Na máquina:

- Defina G54 X0 na face da extremidade livre da barra.
- Encontre a linha de centro de A em Y: meça com o comparador os dois lados de uma barra redonda na bucha e tome o ponto médio. Defina aí o G54 Y0.
- Encontre a linha de centro de A em Z: toque no topo da barra e subtraia o raio dela, 0.375 in. Defina aí o G54 Z0. Z0 é o centro da barra, não o topo dela.
- Verifique: rode A 180 graus e meça novamente a barra com o comparador. Se as duas leituras forem diferentes, a barra não está a rodar centrada na bucha, e metade da diferença é o erro da sua linha de centro.
- Defina A como 0 onde quiser. Este trabalho não tem nenhum elemento geométrico que exija um ângulo específico, mas o primeiro movimento de A do programa é absoluto.

## A ferramenta

Use uma fresa esférica de 1/8 in. A ponta arredondada dela segue os pontos de contacto radiais da passagem. O Rotary Parallel também planeia com uma fresa de topo plana ou uma fresa tórica, mas um programa assim ainda não pode ser pós-processado: a matéria-prima que ela deixa não é medida. Para uma peça em que queira fazer um corte, use a ferramenta de ponta esférica.

Clique em {{ <icon name="tools" /> }} **Tools**, depois em **New...** e em **New tool…**. Defina **Type** como **Ball nose** e introduza estes valores:

| Campo | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avanço (in/min) | 8 |

Escolha **Add tool**. A rotação e os avanços neste projeto são os números do exemplo. Não são uma recomendação para a sua máquina, ferramenta ou material.

O canelado é mais comprido do que o raio da barra, 0.375 in, porque a ferramenta desce pela face da extremidade livre até à linha de centro de A. Consulte [Verificação](#check-it).

## A operação

Adicione uma operação {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** a partir do grupo **Multi-axis** do friso. Defina o campo **Tool** dela como `BN 1/8`, a fresa esférica, e o campo **Source** como o modelo, `first-continuous-4axis-part`. Clique em **Rename**, introduza `Journal` e escolha **Apply name**. Depois, defina estes valores:

| Separador | Definição | Valor |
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

- **A distância de segurança é um raio.** O Rotary Parallel lê **Clearance Z** como uma distância a partir do eixo da barra. 0.875 in fica 1/2 in para fora da superfície exterior da barra. A ferramenta sai até este raio antes de A rodar entre duas passagens.
- **O topo e o fundo abrangem a barra inteira.** **Bottom Z** é o ponto mais baixo em que a ferramenta toca na barra na posição em que ela está. Em -0.375, as passagens dão a volta completa à barra. Um Bottom Z acima do eixo limita o corte ao arco superior da barra.
- **A tolerância e o passo lateral são grosseiros.** Mantêm o programa curto (2871 linhas) para uma primeira execução. Não produzem uma boa superfície.

Estes pontos distinguem as outras operações contínuas:

- **Rotary Contour** faz cortes em anéis em torno de uma barra que está de pé sobre o seu eixo. Recusa uma barra deitada ao longo de X e indica o Rotary Parallel.
- **Rotary Offset** faz o desbaste em anéis à volta da barra. Cada nível que faz corte requer duas voltas de A. O ficheiro de máquina fornecido permite agora contagens contínuas de A, por isso a antiga recusa por curso de -360..360 já não se aplica. Este guia usa o Rotary Parallel na sua passagem de acabamento. Nenhuma execução do Rotary Offset em máquina está comprovada aqui.
- Nenhuma operação enrola um desenho (texto ou um padrão de ranhuras) em torno de um cilindro. Consulte [4 eixos contínuos](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Verifique

Clique em {{ <icon name="act-show-paths" /> }} **Paths** e observe a trajetória do utensílio. A figura abaixo mostra cada movimento do programa pós-processado, com X ao longo da barra e o ângulo A na vertical da página.

![Cada movimento do programa, desenrolado: passagens em avanço que percorrem a barra num ângulo A, rodam A ao atravessar a face da extremidade livre e regressam noutro ângulo, com avanços rápidos na extremidade do lado da bucha.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Os movimentos em avanço fazem passagens ao longo da barra. Uma passagem percorre a barra num ângulo A. Na extremidade livre, vai além do fim do modelo, roda A ao atravessar a face da extremidade e regressa noutro ângulo. Na extremidade do lado da bucha, a ferramenta para em X-1.25, sai até ao raio da distância de segurança, roda A aí em avanço rápido, em pequenos incrementos, e volta para dentro.

**A face da extremidade livre.** Na extremidade livre, as passagens vão 1/16 in (o raio da ferramenta) além do modelo, e aí a ferramenta desce pela face da extremidade até à linha de centro de A: o programa tem movimentos em avanço em X0.0625 com Z abaixo de 0. Isto é corte em vazio, porque a matéria-prima termina em X0.

<a id="the-chuck-side-end-face"></a>

### A face da extremidade do lado da bucha

Na extremidade da bucha, a matéria-prima continua 3/4 in além do modelo, para dentro das maxilas. Uma passagem a descer por essa face da extremidade abriria uma ranhura de 1/8 in de largura, desde a superfície exterior da barra até ao centro dela, e a peça soltar-se-ia da barra. O Rotary Parallel lê a matéria-prima e não maquina essa face da extremidade. O programa não tem nenhum movimento em avanço para além de X-1.25, e em X-1.25 a ferramenta mantém-se no raio do modelo. A operação indica isto numa nota, em milímetros:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

A regra é esta. Quando a matéria-prima continua além de uma extremidade do modelo em mais de um diâmetro da ferramenta, o centro da ponta esférica não passa além dessa extremidade do modelo. Metade da esfera passa além dela, e aí o corte não vai mais fundo do que a superfície do modelo. Quando a matéria-prima termina juntamente com o modelo, ou continua um diâmetro da ferramenta ou menos, o corte na face da extremidade vai até à linha de centro, como na extremidade livre.

A operação tem uma segunda nota. Diz que as passagens dão a volta completa à barra, por isso a máquina tem de rodar a peça uma volta completa de A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

O CamCraft conhece apenas a matéria-prima que definir. Faça a matéria-prima com o mesmo comprimento da parte da barra que está fora das maxilas. Se a matéria-prima terminar onde o modelo termina, o CamCraft considera que aí não há material, só ar, e o programa faz um corte que atravessa a barra.

Quando faz o pós-processamento, o CamCraft também executa estas verificações:

- **A verificação da máquina.** Se um ficheiro de máquina indicar o curso de A, cada ângulo A tem de estar dentro desse curso. O ficheiro fornecido e este exemplo não indicam nenhum curso de A, por isso esta verificação não fornece nenhum limite de posição para A.
- **A verificação radial.** A fresa é verificada em relação ao modelo, à procura de penetrações indevidas, quando a operação é gerada.

A visualização da matéria-prima pode mostrar a remoção de material enquanto a peça roda. O veredicto sobre a matéria-prima não avalia um programa com eixo rotativo. Uma imagem de {{ <icon name="act-simulate" /> }} **Simulate** não é uma verificação de penetrações indevidas. **Deviate** e o resultado do pós-processamento informam que a matéria-prima não foi avaliada. O resultado do pós-processamento começa assim:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Isto é uma declaração de que a matéria-prima não foi avaliada. Não é uma aprovação. O programa é pós-processado na mesma. Consulte [Verificações](@/guide/multi-axis/checks.md).

## Pós-processe o programa

Clique em {{ <icon name="act-post" /> }} **Post** e guarde `first-continuous-4axis-part.nc`. O programa começa como um programa indexado: Z vai até ao topo do curso e A vai até ao seu primeiro ângulo numa linha própria.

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

Depois do primeiro movimento de A, Z é a distância a partir da linha de centro de A. A primeira passagem está em Z0.3399, o raio do modelo. Um movimento que não roda A é um movimento `G94` comum: a sua palavra F é em polegadas por minuto.

### Um movimento que roda A juntamente com X, Y e Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

O pós-processador escreve `G93` no primeiro movimento em avanço que roda A juntamente com X, Y ou Z. `G93` é o avanço em tempo inverso: a palavra F não é uma velocidade. É 1 dividido pelo tempo do movimento em minutos, e cada linha `G93` tem a sua própria palavra F.

- `F7.347` é 1/7.347 de minuto, cerca de 8.2 segundos, para um movimento de 1.089 in. Esse é o avanço de 8 in/min da operação.
- Um movimento curto tem uma palavra F grande. `F812.641` é um movimento de 0.07 segundo. Uma palavra F grande em `G93` não é uma velocidade elevada.

O pós-processador usa `G93` por causa do que o simulador do PathPilot fez com o outro modo. Em `G94`, `G1 X4 A180 F20` demorou 12 segundos: o comando aplicou o F apenas à distância em X, Y, Z, e o A acompanhou no mesmo tempo (leitura 2 do Hub). Um movimento com uma pequena distância em X, Y, Z e uma grande rotação de A faria então o A rodar tão depressa quanto a curta distância permitisse. Com `G93`, o pós-processador indica o tempo de cada movimento. O simulador aceitou `G93` e executou `G93 G1 X4 A180 F5` em 12 segundos, o que é 1/5 de minuto (leitura 3 do Hub).

### O limite de velocidade de A, e um movimento que roda apenas o A

O pós-processador atribui a cada movimento o maior de dois tempos: o tempo para a ferramenta percorrer a sua trajetória ao avanço da operação, e o tempo para o A rodar à velocidade de A definida no ficheiro de máquina. O limite do comprimento da trajetória inclui o percurso curvo em relação à peça entre as palavras XYZ e A arredondadas. O arredondamento torna um movimento mais lento, não mais rápido.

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

- Estes movimentos são na face da extremidade livre, onde a trajetória é curta e a rotação de A é grande. A velocidade de A determina o tempo: de A186.086 a A183.75 são 2.336 graus, e 2.336 x 154.109 são 360 graus por minuto.
- `G94` fica numa linha própria antes de um movimento que não é um avanço `G93`.
- `G1 A182.334 F360` roda apenas o A. Permanece em `G94`, e a sua palavra F é em graus por minuto: no simulador, `G1 A180 F360` demorou 30 segundos (leitura 4 do Hub).
- `G93` está no próximo movimento que roda o A juntamente com X, Y ou Z.

### O A continua a contar

O mesmo excerto passa pelos 180 graus: A182.334, A180, A178.582. O pós-processador não escreve A-177.666 para o ângulo anterior a 180. No simulador, a partir de A350, o movimento `G1 A10 F360` rodou o A para trás 340 graus e parou em 10 (leitura 1 do Hub): o PathPilot lê o A como um simples número de graus. Não reinicia a contagem em 360 e não toma o caminho mais curto. Por isso, cada palavra A é o ângulo mais próximo do anterior, e a contagem continua para além de 180 e para além de 360.

![A palavra A de cada linha do programa: permanece entre -85.741 e 265.687 graus; a escala do gráfico não é um limite da máquina, e as linhas em G93 estão assinaladas abaixo.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Neste programa, o A permanece entre -85.741 e 265.687 graus. Um programa que rode para além de um limite definido num ficheiro de máquina personalizado é recusado. O ficheiro fornecido não tem esse limite para o A. O pós-processador não escreve um desenrolamento de A dentro de uma operação.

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

`G94` volta antes do último avanço rápido, pelo que nenhuma operação termina em `G93`. O programa termina com o Z no topo do curso e o A no seu último ângulo, 265.686. A operação seguinte de um programa mais longo levanta o Z e indica o seu próprio primeiro A entre -180 e 180.

<a id="what-the-post-refuses"></a>

## O que o pós-processador recusa

`tormach.cps` recusa estes casos, indicando pelo nome o caso recusado, e não escreve nenhum ficheiro:

| Caso | A mensagem de recusa contém |
|---|---|
| A muda dentro de uma operação, mas o ficheiro da máquina não declara nenhuma velocidade de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| O A roda para além do curso de A indicado num ficheiro de máquina personalizado | `A counts on through 360 (PathPilot does not roll A over)` |
| Um arco, um ciclo fixo ou um movimento de apalpador que rodaria o A | `the post writes a turning A on straight G0 / G1 moves only` |
| Um movimento que roda o A a partir de um ponto inicial que o pós-processador não conhece | `its path and time cannot be judged` |
| Um movimento que roda o A e não pode ser dividido em partes suficientemente pequenas para se manter na sua trajetória | `still bows` |
| Uma inclinação que um eixo A em torno de X não consegue fazer (uma inclinação em B ou C) | `the A axis about X cannot reach it` |

A penúltima linha da tabela trata da trajetória entre dois pontos. A máquina move X, Y e Z em linha reta enquanto o A roda, pelo que a ferramenta não atravessa a peça em linha reta. O pós-processador divide cada movimento deste tipo em movimentos mais curtos até o erro ser inferior a 0.0002 in. É por isso que o programa tem muitas linhas `G93` curtas.

Uma recusa não é um erro no seu projeto. Indica que o pós-processador não consegue escrever um programa seguro para esse caso. Consulte [Como ler uma recusa](@/guide/reference/refusals.md).

## Valide no simulador PathPilot

Execute o programa num simulador PathPilot antes de o executar na máquina. O PathPilot HUB da Tormach tem um simulador 770MX.

1. Inicie um simulador 770MX. Nas definições do PathPilot, ative o 4.º eixo. Os quatro movimentos de teste foram executados com o PathPilot v2.14.4 e o tipo de 4.º eixo `4" 4th Axis`. Os documentos do microARC 4 da Tormach indicam os passos para a máquina.
2. Introduza T1 na tabela de ferramentas, com um comprimento.
3. Defina G54 de modo que o programa tenha espaço: Z0 é a linha de centro do eixo A, e a ferramenta vai de Z0.875 até um pouco abaixo de Z0.
4. Carregue `first-continuous-4axis-part.nc` e execute-o.

Verifique estes pontos. Para comunicar um resultado, abra uma nova issue com as versões do CamCraft e do PathPilot, o programa usado e o que observou:

- O programa é carregado sem erro numa linha `G93` ou `G94` e é executado até `M30`.
- Na linha 2686, a posição de A é 180. Nas linhas anteriores, o A é 183.75 e 182.334. Nas linhas seguintes, desce para 178.582 e 176.25. Não passa por 0.
- A posição de A permanece entre -85.741 e 265.687.
- A linha 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, demora cerca de 8 segundos.
- Depois do programa, o comando está em `G94`.

## Na máquina: bloco a bloco, depois um corte em vazio

O simulador não mostra a sua bucha, o comprimento da sua ferramenta nem o sentido em que a sua mesa rotativa roda. Defina a deslocação do zero peça com a barra na bucha, como descrito acima. Depois retire a barra e siga estes passos por ordem.

1. **Verifique o sentido de A.** Coloque uma barra ou um apontador na bucha apenas para este passo. Em MDI, com a ferramenta bem afastada, execute `G0 A90` a partir de A0. O lado que estava virado para si (a frente) tem de ir para cima. Se a parte de trás subir, pare: o sentido está invertido para este pós-processador. Não execute o programa.
2. **Esvazie a bucha.** O programa vai até X-1.25, e os grampos estão em X-2. Certifique-se de que a porca da pinça não toca no corpo da bucha nem nos grampos nesse X, com a ferramenta no raio da barra.
3. **Conheça a sua posição G30.** A troca de ferramenta vai para a posição G30 memorizada, e o A pode rodar aí. Mantenha o Z de G30 memorizado no topo do curso.
4. **Execute o início bloco a bloco.** Ajuste os overrides de avanço e de avanço rápido para um valor baixo. Avance linha a linha até à primeira linha `G93` (linha 255). Observe se `G53 G0 Z0` levanta o Z antes de `G0 A44.604` e se cada avanço rápido entre dois passes está em Z0.875.
5. **Faça um corte em vazio do programa completo.** Mantenha a bucha vazia e os overrides baixos, com uma mão no feed hold (pausa de avanço). Observe a posição de A passar por 180 perto da linha 2686 sem um salto.
6. **Faça o corte apenas depois de um bom corte em vazio.** Se algum dos passos acima não decorreu como descrito, pare: não coloque uma barra na bucha para este programa.

Se cada passo decorrer como descrito, a sua máquina lê o A contínuo, `G93` e `G94` tal como o pós-processador os escreve. Registe a versão do PathPilot e o resultado numa nova issue, com a versão do CamCraft e o programa usado.

## Antes de fazer o corte na barra

O programa deixa por maquinar a face de topo do lado da bucha, pelo que o corte não atravessa a barra. Ainda não foi cortado numa máquina nenhum programa contínuo completo. Estes pontos ficam sob a sua responsabilidade:

- A matéria-prima no projeto tem de ser a barra que está na bucha: 3/4 in de diâmetro, 2 in para fora dos grampos, com a extremidade livre em G54 X0. Com uma barra mais comprida ou mais grossa, altere a matéria-prima e gere novamente.
- O passe retira 0.035 in ao raio da barra num único corte. Um passe que começa em X-1.25 começa com um afundamento na casca da barra.
- A velocidade e os avanços são os números do exemplo. Não são uma recomendação.
- Execute o primeiro corte com overrides baixos e uma mão no feed hold (pausa de avanço).

---

**Sugira uma alteração:** [corrija a tradução](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28pt%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrija o texto em inglês](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28pt%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=pt&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
