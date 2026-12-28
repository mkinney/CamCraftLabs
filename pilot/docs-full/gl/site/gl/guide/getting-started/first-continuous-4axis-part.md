+++
title = "O seu primeiro programa de 4 eixes en continuo"
description = "Prepare, posprocese e execute en baleiro un programa Rotary Parallel na Tormach 770MX e o microARC 4, co eixe A xirando durante os movementos de avance."
weight = 7
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta guía leva un pequeno traballo de principio a fin nunha **Tormach 770MX** cunha mesa xiratoria **microARC 4**: unha pasada de Rotary Parallel ao longo dunha barra redonda. O traballo é de 4 eixes *continuos*: o eixe A xira dentro da operación e, nalgúns movementos de avance, xira xunto con X, Y e Z. Para o traballo *indexado*, no que A se detén antes de cada corte, consulte [A súa primeira peza de 4 eixes](@/guide/getting-started/first-4axis-part.md).

**Faga unha proba en baleiro deste programa antes de facer con el un corte nunha barra.** A guía pasa por unha execución no simulador de PathPilot e un corte en baleiro sen barra no prato, e só despois por un corte. Esas dúas execucións proban o que un programa continuo debe probar primeiro: que o control le as palabras A, os avances `G93` e o retorno a `G94` tal como os escribiu o posprocesador.

A barra continúa máis alá do modelo ata dentro das gadoupas do prato. Por iso, Rotary Parallel deixa sen mecanizar a cara do extremo do modelo que está no lado do prato: unha pasada que baixase por esa cara sería un corte a través da barra. Consulte [A cara do extremo do lado do prato](#the-chuck-side-end-face).

A saída continua de `tormach.cps` escribiuse a partir de catro movementos de proba no simulador de PathPilot. Aínda non se executou ningún programa completo no simulador nin nunha máquina.

Necesita o ficheiro de datos da máquina `tormach-770mx-microarc4.mch` e o posprocesador `tormach.cps`. Os dous veñen con CamCraft, como a máquina `Tormach 770MX + microARC 4` e o posprocesador `Tormach PathPilot`.

Ficheiros complementarios no repositorio:

- `examples/first-continuous-4axis-part.camproj`: o proxecto rematado.
- `examples/models/first-continuous-4axis-part.obj`: o modelo.
- `examples/first-continuous-4axis-part.nc`: o programa que xera o proxecto co posprocesador. Cada fragmento de código G desta páxina está copiado deste ficheiro.

Abra o proxecto na aplicación con **Open**, ou posprocéseo desde a [liña de ordes](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

Esta guía coloca o prato no lado esquerdo da mesa. Para unha mesa xiratoria no lado dereito, consulte [Unha mesa xiratoria no lado dereito da mesa](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## O traballo e como se suxeita a barra

A peza en bruto é unha barra redonda de 3/4 in no prato da microARC 4, con 2 in fóra das gadoupas. O modelo é un cilindro simple, de 0.680 in de diámetro e 1.25 in de longo, no extremo libre da barra. Unha única operación, unha pasada de Rotary Parallel cunha fresa cilíndrica de punta esférica de 1/8 in, fai o acabado do modelo.

![Vistas lateral e frontal da barra no prato: G54 X0 na cara do extremo libre, Y0 e Z0 na liña central de A, e o modelo como un contorno de trazos.](../../../guide-pictures/first-continuous-4axis-setup.svg)

O eixe da barra é o eixe X, porque a microARC 4 xira arredor de X. O cero peza G54 está no extremo libre da barra, na liña central de A.

## Máquina, posprocesador e unidade

1. **Monte a máquina.** No navegador, prema na fila **Machine**. Na lista **Library**, escolla `Tormach 770MX + microARC 4`.
2. **Escolla o posprocesador.** No navegador, prema a fila **Post** e escolla `Tormach PathPilot` na lista.
3. **Estableza a unidade.** Na mesma páxina, na fila **Program units**, escolla **Inches**. Este programa comeza con `G20`.

O ficheiro de máquina declara catro cousas sobre o eixe A. Compare cada unha coa súa máquina antes de fiarse dun programa:

| No ficheiro de máquina | Valor | Que o usa |
|---|---|---|
| Eixe rotativo A arredor de X | `axis` 1, 0, 0 | O eixe axustado da operación debe estar nesta liña. A letra que escribe o posprocesador é A. |
| Percorrido de A | Non se declara | O ficheiro incluído permite valores continuos de A. Non fornece ningún límite de posición de A para a comprobación da máquina nin para o posprocesador. |
| `nose_to_axis` | 10.6 (polgadas) | A [comprobación do xiro ao indexar](@/guide/multi-axis/checks.md). É a distancia de catálogo desde a punta do fuso ata a liña central de A no punto máis alto de Z. |
| A `max_normal_speed` | 360 (graos por minuto) | O posprocesador limita cada xiro de A a esta velocidade. Un ficheiro de máquina sen velocidade de A rexéitase. |

A velocidade de A de 360 graos por minuto é a velocidade á que o simulador de PathPilot executou os movementos de proba. Non é un dato de Tormach. O percorrido de A non está declarado nin no ficheiro incluído nin neste proxecto de exemplo. Isto non serve para verificar a configuración de PathPilot nin os cables e os útiles de suxeición da máquina. Se a súa máquina ten outros valores, edite unha copia do ficheiro de máquina: consulte [Tipos de máquina](@/guide/check-and-post/machines.md).

## Modelo, peza en bruto e cero peza

1. **Importe o modelo.** Escolla **File** > **Import model…** e seleccione `examples/models/first-continuous-4axis-part.obj`. Un ficheiro OBJ non ten unidade e CamCraft le os seus números como milímetros. O eixe do modelo é o eixe X. O seu extremo libre está en X 0 e o eixe pasa por Y 0, Z 0.
2. **Defina a peza en bruto.** Abra o menú do grupo **Setup** (prema o seu nome debaixo dos botóns) e escolla {{ <icon name="tree-stock" /> }} **Stock**. Escolla **Box** e **Fixed size**. Escriba **Length (X)** 2, **Width (Y)** 0.75 e **Height (Z)** 0.75, despois, en **Position and rotation**, **X center** -1, **Y center** 0 e **Z bottom** -0.375. Cada valor aplícase ao saír do seu campo. A caixa son as 2 in de barra que están fóra das gadoupas. Unha peza en bruto Cylinder sempre está orientada ao longo de Z, polo que non pode ser unha barra ao longo de X.
3. **Comprobe o cero peza.** Prema {{ <icon name="tree-wcs" /> }} **Origin**. Manteña **X origin**, **Y origin** e **Z origin** en 0.

Non se lle indica a CamCraft onde está o eixe rotativo. Unha operación rotativa axusta o eixe de revolución a partir do modelo, e ese eixe debe estar na liña do eixe A da máquina. Despois o posprocesador xira cada punto arredor do cero peza. Por iso, G54 Y0 e Z0 deben estar na liña arredor da cal xira a mesa. Na máquina:

- Estableza G54 X0 na cara do extremo libre da barra.
- Atope a liña central de A en Y: palpe cun reloxo comparador os dous lados dunha barra redonda no prato e tome o punto medio. Fixe aí G54 Y0.
- Atope a liña central de A en Z: toque a parte superior da barra e reste o seu raio, 0.375 in. Fixe aí G54 Z0. Z0 é o centro da barra, non a súa parte superior.
- Compróbeo: xire A 180 graos e palpe a barra co comparador outra vez. Se as dúas lecturas son distintas, a barra non xira centrada no prato, e a metade da diferenza é o erro da súa liña central.
- Poña A a 0 onde queira. Este traballo non ten ningunha característica que precise un ángulo determinado, pero o primeiro movemento de A do programa é absoluto.

## A ferramenta

Use unha fresa cilíndrica de punta esférica de 1/8 in. A súa punta redondeada segue os puntos de contacto radiais da pasada. Rotary Parallel tamén calcula traxectorias cunha fresa cilíndrica plana ou cunha ferramenta tórica, pero un programa así aínda non se pode xerar co posprocesador: o material que deixa sen cortar non se mide. Para unha peza que queira cortar, use a ferramenta de punta esférica.

Prema {{ <icon name="tools" /> }} **Tools**, despois **New...** e **New tool…**. Poña **Type** en **Ball nose** e escriba estes valores:

| Campo | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avance (in/min) | 8 |

Escolla **Add tool**. A velocidade e os avances deste proxecto son os números do exemplo. Non son unha recomendación para a súa máquina, ferramenta ou material.

A parte con rañuras helicoidais da fresa é máis longa que o raio da barra, 0.375 in, porque a ferramenta baixa pola cara do extremo libre ata a liña central de A. Consulte [Compróbeo](#check-it).

## A operación

Engada unha operación {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** desde o grupo **Multi-axis** da cinta. Poña o seu campo **Tool** en `BN 1/8`, a fresa cilíndrica de punta esférica, e o seu campo **Source** no modelo, `first-continuous-4axis-part`. Prema **Rename**, escriba `Journal` e escolla **Apply name**. Despois estableza estes valores:

| Lapela | Axuste | Valor |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (desactive **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | activado |

Prema {{ <icon name="act-generate" /> }} **Generate**.

Estes puntos explican os números:

- **A distancia de seguridade é un raio.** Rotary Parallel le **Clearance Z** como unha distancia desde o eixe da barra. 0.875 in son 1/2 in por fóra da superficie exterior da barra. A ferramenta sae ata este raio antes de que A xire entre dúas pasadas.
- **Os límites superior e inferior conservan a barra enteira.** **Bottom Z** é o punto máis baixo no que a ferramenta toca a barra tal como está colocada. En -0.375 as pasadas dan a volta completa á barra. Un valor de Bottom Z por riba do eixe limita o corte ao arco superior da barra.
- **A tolerancia e o paso lateral son grosos.** Manteñen o programa curto (2871 liñas) para unha primeira execución. Non dan unha boa superficie.

Estes puntos distinguen as outras operacións continuas:

- **Rotary Contour** fai cortes en aneis arredor dunha barra que está de pé sobre o seu eixe. Rexeita unha barra deitada ao longo de X e remite a Rotary Parallel.
- **Rotary Offset** fai o desbaste en aneis arredor da barra. Cada nivel que fai un corte require dúas voltas de A. O ficheiro de máquina incluído permite agora valores continuos de A, polo que o anterior rexeitamento polo percorrido -360..360 xa non se aplica. Esta guía usa Rotary Parallel para a súa pasada de acabado. Aquí non queda demostrada ningunha execución de Rotary Offset nunha máquina.
- Ningunha operación envolve un debuxo (texto ou un patrón de ranuras) arredor dun cilindro. Consulte [4 eixes continuos](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Comprobalo

Prema {{ <icon name="act-show-paths" /> }} **Paths** e observe a traxectoria da ferramenta. A imaxe de abaixo mostra cada movemento do programa xerado polo posprocesador, con X ao longo da barra e o ángulo de A cara arriba na páxina.

![Cada movemento do programa, desenrolado: pasadas en avance que van ao longo da barra a un ángulo de A, xiran A a través da cara do extremo libre e volven a outro ángulo, con movementos rápidos no extremo do lado do prato.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Os movementos de avance fan pasadas ao longo da barra. Unha pasada percorre a barra a un ángulo de A. No extremo libre vai máis alá do final do modelo, xira A a través da cara do extremo e volve a outro ángulo. No extremo do lado do prato, a ferramenta detense en X-1.25, sae ata o raio de seguridade, xira A alí con movementos rápidos en pequenos pasos e volve entrar.

**A cara do extremo libre.** No extremo libre as pasadas van 1/16 in (o raio da ferramenta) máis alá do modelo, e alí a ferramenta baixa pola cara do extremo ata a liña central de A: o programa ten movementos de avance en X0.0625 con Z por debaixo de 0. Isto é en baleiro, porque a peza en bruto remata en X0.

<a id="the-chuck-side-end-face"></a>

### A cara do extremo do lado do prato

No extremo do prato, a peza en bruto continúa 3/4 in máis alá do modelo, dentro das gadoupas. Unha pasada que baixase por esa cara do extremo sería unha rañura de 1/8 in de ancho desde a pel da barra ata o seu centro, e a peza desprenderíase da barra. Rotary Parallel le a peza en bruto e deixa esa cara do extremo sen mecanizar. O programa non ten ningún movemento de avance máis alá de X-1.25, e en X-1.25 a ferramenta queda no raio do modelo. A operación indícao nunha nota, en milímetros:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

A regra é esta. Onde a peza en bruto continúa máis alá dun extremo do modelo en máis dun diámetro da ferramenta, o centro da bóla non pasa dese extremo do modelo. A metade da bóla si o pasa, e alí non fai un corte máis fondo que a superficie do modelo. Onde a peza en bruto remata co modelo, ou continúa un diámetro da ferramenta ou menos, o corte da cara do extremo chega ata a liña central, como no extremo libre.

A operación ten unha segunda nota. Di que as pasadas rodean por completo a barra, polo que a máquina debe xirar a peza unha volta completa de A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft só coñece a peza en bruto que vostede define. Faga a peza en bruto tan longa como a barra que sobresae das gadoupas. Se a peza en bruto remata onde remata o modelo, CamCraft interpreta que alí só hai baleiro e o corte do programa atravesa a barra.

Ao posprocesar, CamCraft executa tamén estas comprobacións:

- **A comprobación da máquina.** Se un ficheiro de datos da máquina indica un percorrido de A, cada ángulo de A debe estar dentro dese percorrido. O ficheiro incluído e este exemplo non indican ningún percorrido de A, polo que esta comprobación non achega ningún límite de posición de A.
- **A comprobación radial.** Ao xerar a operación, compróbase a fresa contra o modelo para detectar cortes non desexados da ferramenta na peza.

A visualización da peza en bruto pode mostrar a eliminación de material mentres a peza xira. O veredicto da peza en bruto non avalía un programa con eixe rotativo. Unha imaxe de {{ <icon name="act-simulate" /> }} **Simulate** non é unha comprobación de cortes non desexados na peza. **Deviate** e o resultado do posprocesamento informan de que a peza en bruto non se avaliou. O resultado do posprocesamento comeza así:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Isto é unha indicación de que a peza en bruto non se avaliou. Non é un aprobado. O programa posprocésase igualmente. Consulte [Comprobacións](@/guide/multi-axis/checks.md).

## Posprocesar o programa

Prema {{ <icon name="act-post" /> }} **Post** e garde `first-continuous-4axis-part.nc`. O programa comeza como un programa indexado: Z vai ao extremo superior do percorrido, e A vai ao seu primeiro ángulo nunha liña propia.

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

Despois do primeiro movemento de A, Z é a distancia desde a liña central de A. A primeira pasada está en Z0.3399, o raio do modelo. Un movemento que non xira A é un movemento `G94` normal: a súa palabra F son polgadas por minuto.

### Un movemento que xira A con X, Y e Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

O posprocesador escribe `G93` no primeiro movemento de avance que xira A xunto con X, Y ou Z. `G93` é o avance por tempo inverso: a palabra F non é unha velocidade. É 1 dividido polo tempo do movemento en minutos, e cada liña `G93` ten a súa propia palabra F.

- `F7.347` é 1/7.347 minuto, uns 8.2 segundos, para un movemento de 1.089 in. Ese é o avance de 8 in/min da operación.
- Un movemento curto ten unha palabra F grande. `F812.641` é un movemento de 0.07 segundo. Unha palabra F grande en `G93` non é unha velocidade alta.

O posprocesador usa `G93` polo que fixo o simulador PathPilot co outro modo. En `G94`, `G1 X4 A180 F20` tardou 12 segundos: o control aplicou F só á distancia en X, Y, Z, e A moveuse no mesmo tempo (lectura de Hub 2). Un movemento cunha distancia pequena en X, Y, Z e un xiro grande de A faría entón que A se movese tan rápido como o permitise a distancia curta. Con `G93`, o posprocesador indica o tempo de cada movemento. O simulador aceptou `G93` e executou `G93 G1 X4 A180 F5` en 12 segundos, que é 1/5 minuto (lectura de Hub 3).

### O límite de velocidade de A, e un movemento que só xira A

O posprocesador dá a cada movemento o maior de dous tempos: o tempo que tarda a ferramenta en percorrer a súa traxectoria co avance da operación, e o tempo que tarda A en xirar á velocidade de A do ficheiro de datos da máquina. A cota da lonxitude da traxectoria inclúe a traxectoria curva con respecto á peza entre as palabras XYZ e A arredondadas. O arredondamento fai que un movemento sexa máis lento, non máis rápido.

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

- Estes movementos están na cara do extremo libre, onde a traxectoria é curta e o xiro de A é grande. A velocidade de A determina o tempo: de A186.086 a A183.75 hai 2.336 graos, e 2.336 x 154.109 son 360 graos por minuto.
- `G94` está nunha liña propia antes dun movemento que non é un avance `G93`.
- `G1 A182.334 F360` só xira A. Permanece en `G94`, e a súa palabra F son graos por minuto: no simulador, `G1 A180 F360` tardou 30 segundos (lectura de Hub 4).
- `G93` está no seguinte movemento que xira A con X, Y ou Z.

### A segue contando

O mesmo fragmento pasa polos 180 graos: A182.334, A180, A178.582. O posprocesador non escribe A-177.666 para o ángulo anterior a 180. No simulador, desde A350, o movemento `G1 A10 F360` xirou A cara atrás 340 graos e detívose en 10 (lectura de Hub 1): PathPilot le A como un simple número de graos. Non volve comezar en 360 e non toma o camiño curto. Por iso cada palabra A é o ángulo máis próximo ao anterior, e a conta segue máis alá de 180 e máis alá de 360.

![A palabra A de cada liña do programa: permanece entre -85.741 e 265.687 graos; a escala da gráfica non é un límite da máquina, e as liñas en G93 están marcadas abaixo.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

Neste programa, A permanece entre -85.741 e 265.687 graos. Rexéitase un programa que xire máis alá dun límite dun ficheiro de datos da máquina personalizado. O ficheiro incluído non ten ese límite de A. O posprocesador non escribe un movemento para desenrolar A dentro dunha operación.

### O final da operación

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

`G94` volve antes do último avance rápido, de modo que ningunha operación remata en `G93`. O programa remata con Z no extremo superior do percorrido e A no seu último ángulo, 265.686. A seguinte operación dun programa máis longo sobe Z e indica o seu propio primeiro A entre -180 e 180.

<a id="what-the-post-refuses"></a>

## O que rexeita o posprocesador

`tormach.cps` rexeita estes casos, indicando de cal se trata, e non escribe ningún ficheiro:

| Caso | A mensaxe de rexeitamento contén |
|---|---|
| A cambia dentro dunha operación, pero o ficheiro de datos da máquina non indica ningunha velocidade de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A xira máis alá do percorrido de A indicado nun ficheiro de datos da máquina personalizado | `A counts on through 360 (PathPilot does not roll A over)` |
| Un arco, un ciclo fixo ou un movemento de palpador que xiraría A | `the post writes a turning A on straight G0 / G1 moves only` |
| Un movemento que xira A desde un punto de partida que o posprocesador non coñece | `its path and time cannot be judged` |
| Un movemento que xira A e que non se pode dividir en partes abondo pequenas para manterse na súa traxectoria | `still bows` |
| Unha inclinación que un eixe A arredor de X non pode facer (unha inclinación en B ou C) | `the A axis about X cannot reach it` |

A penúltima fila trata da traxectoria entre dous puntos. A máquina move X, Y e Z en liña recta mentres A xira, polo que a ferramenta non atravesa a peza en liña recta. O posprocesador vai dividir cada un deses movementos en movementos máis curtos ata que o erro sexa menor que 0.0002 in. Por iso o programa ten moitas liñas `G93` curtas.

Un rexeitamento non é un erro no seu proxecto. Indica que o posprocesador non pode escribir un programa seguro para ese caso. Consulte [Como ler un rexeitamento](@/guide/reference/refusals.md).

## Probalo no simulador de PathPilot

Execute o programa nun simulador PathPilot antes de facelo na máquina. O PathPilot HUB de Tormach ten un simulador 770MX.

1. Inicie un simulador 770MX. Na configuración de PathPilot, active o 4.º eixe. Os catro movementos de proba executáronse con PathPilot v2.14.4 e o tipo de 4.º eixe `4" 4th Axis`. Os documentos de Tormach sobre microARC 4 indican os pasos para a máquina.
2. Introduza T1 na táboa de ferramentas, cunha lonxitude.
3. Defina G54 de xeito que o programa teña espazo: Z0 é a liña central de A, e a ferramenta baixa desde Z0.875 ata un pouco por debaixo de Z0.
4. Cargue `first-continuous-4axis-part.nc` e execúteo.

Comprobe estes puntos. Para comunicar un resultado, abra unha nova incidencia coas versións de CamCraft e de PathPilot, o programa usado e o que observou:

- O programa cárgase sen ningún erro nunha liña `G93` ou `G94`, e execútase ata `M30`.
- Na liña 2686, a posición de A é 180. Nas liñas anteriores, A é 183.75 e 182.334. Nas liñas seguintes baixa a 178.582 e 176.25. Non pasa por 0.
- A posición de A permanece entre -85.741 e 265.687.
- A liña 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, tarda uns 8 segundos.
- Despois do programa, o control está en `G94`.

## Na máquina: bloque a bloque e despois un corte en baleiro

O simulador non mostra o seu prato, a lonxitude da súa ferramenta nin o sentido no que xira a súa mesa. Defina o cero peza coa barra no prato, como se indica arriba. Despois retire a barra e siga estes pasos en orde.

1. **Comprobe o sentido de A.** Coloque unha barra ou un punteiro no prato só para este paso. En MDI, coa ferramenta ben afastada, execute `G0 A90` desde A0. O lado que miraba cara a vostede (a parte dianteira) debe quedar arriba. Se o que sobe é a parte traseira, deteña: o sentido está invertido para este posprocesador. Non execute o programa.
2. **Baleire o prato.** O programa vai ata X-1.25, e as gadoupas están en X-2. Asegúrese de que a porca da pinza non toca o corpo do prato nin as gadoupas nese X coa ferramenta á altura do raio da barra.
3. **Coñeza a súa posición G30.** O cambio de ferramenta vai á posición G30 gardada, e A pode xirar alí. Manteña o Z de G30 gardado no alto do percorrido.
4. **Execute o inicio bloque a bloque.** Poña baixos os overrides de avance e de avance rápido. Avance liña a liña ata a primeira liña `G93` (liña 255). Comprobe que `G53 G0 Z0` sobe Z antes de `G0 A44.604`, e que cada avance rápido entre dúas pasadas se fai en Z0.875.
5. **Probe en baleiro o programa enteiro.** Manteña o prato baleiro e os overrides baixos, cunha man na parada do avance (feed hold). Observe que a posición de A pasa por 180 preto da liña 2686 sen ningún salto.
6. **Faga o corte só despois dunha boa proba en baleiro.** Se algún dos pasos anteriores non foi como se describe, pare: non poña unha barra no prato para este programa.

Se cada paso é como se describe, a súa máquina interpreta o A continuo, `G93` e `G94` tal como os escribe o posprocesador. Rexistre a versión de PathPilot e o resultado nunha incidencia nova, coa versión de CamCraft e o programa empregado.

## Antes do corte da barra

O programa deixa a cara do extremo do lado do prato, polo que o corte non atravesa a barra. Aínda non se cortou nunha máquina ningún programa continuo completo. Estes puntos quedan da súa conta:

- A peza en bruto do proxecto debe ser a barra que está no prato: 3/4 in de ancho, 2 in por fóra das gadoupas, co seu extremo libre en G54 X0. Cunha barra máis longa ou máis grosa, cambie a peza en bruto e xere de novo.
- A pasada quita 0.035 in do raio da barra nun só corte. Unha pasada que comeza en X-1.25 comeza cunha penetración na capa superficial da barra.
- A velocidade e os avances son os números do exemplo. Non son unha recomendación.
- Execute o primeiro corte cos overrides baixos e unha man na parada do avance (feed hold).

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
