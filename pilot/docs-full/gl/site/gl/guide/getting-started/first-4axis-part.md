+++
title = "A súa primeira peza de 4 eixes"
description = "Faga o corte de catro caras planas e dunha ranura transversal nunha barra redonda coa Tormach 770MX e a microARC 4, unha cara indexada cada vez (3+1)."
weight = 6
+++

> **Traballo en curso.** Esta é unha vista previa da tradución, non a documentación oficial. Para ver a documentación real, vaia a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Esta páxina é unha tradución automática. Ningún falante nativo a revisou aínda. Se difire da páxina en inglés, a páxina en inglés é a correcta. Os termos de taller desta lingua son menos seguros que os das outras linguas.

Esta guía fai unha peza pequena de principio a fin nunha **Tormach 770MX** cunha mesa xiratoria **microARC 4**: unha barra redonda cunha superficie plana en cada unha de catro caras e unha ranura transversal nunha delas. O traballo é *indexado*, tamén chamado 3+1: o eixe A xira a barra ata un ángulo e detense, e entón execútase un corte ordinario de 3 eixes. O eixe A nunca xira durante un corte.

Necesita o ficheiro de datos da máquina `tormach-770mx-microarc4.mch` e o posprocesador `tormach.cps`. Os dous veñen con CamCraft, como a máquina `Tormach 770MX + microARC 4` e o posprocesador `Tormach PathPilot`.

Ficheiros complementarios no repositorio:

- `examples/first-4axis-part.camproj`: o proxecto rematado.
- `examples/models/first-4axis-part.obj`: o modelo da peza rematada.
- `examples/first-4axis-part.nc`: o programa que o proxecto xera ao posprocesar. Cada fragmento de código G desta páxina está copiado deste ficheiro.

Abra o proxecto na aplicación con **Open**, ou posprocéseo desde a [liña de ordes](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

O traballo continuo de 4 eixes, no que A xira durante o corte, é un traballo distinto e non se explica aquí. `tormach.cps` posprocésao. Catro probas de movemento escritas a man no simulador PathPilot confirman o comportamento do control numérico. O programa continuo posprocesado aínda necesita unha execución no simulador e unha comprobación no hardware. Consulte [O seu primeiro programa continuo de 4 eixes](@/guide/getting-started/first-continuous-4axis-part.md), [4 eixes en continuo](@/guide/multi-axis/continuous-4-axis.md) e [O que rexeita o posprocesador](#what-the-post-refuses) máis abaixo.

Esta guía coloca o prato no lado esquerdo da mesa. Para unha mesa xiratoria no lado dereito, consulte [Unha mesa xiratoria no lado dereito da mesa](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## A peza e como se suxeita

A peza en bruto é unha barra redonda de 3/4 in de aluminio 6061, cunha lonxitude mínima de 2.5 in. Suxéitea no prato da microARC 4 con 1.5 in fóra das gadoupas. Cada corte é pouco profundo, así que unha primeira execución ten pouco risco.

| Operación | Indexado | Ferramenta | Corte |
|---|---|---|---|
| Cara plana A-90 | `G0 A-90` | T1, fresa cilíndrica plana de 1/4 in | Unha cara plana 0.020 in por debaixo da superficie exterior da barra |
| Cara plana A0 | `G0 A0` | T1 | Unha cara plana 0.015 in por debaixo da superficie exterior na cara superior |
| Cara plana A90 | `G0 A90` | T1 | Unha cara plana 0.018 in por debaixo da superficie exterior, oposta a A-90 |
| Cara plana A180 | `G0 A180` | T1 | Unha cara plana 0.021 in por debaixo da superficie exterior, oposta a A0 |
| Ranura transversal A0 | `G0 A0` | T2, fresa cilíndrica plana de 1/8 in | Unha ranura de 1/8 in de ancho a través da cara plana superior, a 1/2 in do extremo libre, 0.030 in por debaixo da superficie exterior da barra |

A ranura transversal marca a cara que estaba arriba en A0.

Cada cara plana ten os extremos redondeados porque a ferramenta de 1/4 in a fai nunha soa pasada ao longo da barra. Na liña central dunha cara plana, cada extremo esténdese 0.125 in máis alá do tramo que percorre o centro da ferramenta. O modelo `first-4axis-part.obj` inclúe estes extremos redondeados.

CamCraft non crea un amarre para cada ángulo. Un só amarre contén as cinco operacións, e cada operación leva o seu propio indexado. Consulte [Traballo indexado](@/guide/multi-axis/indexed.md) para coñecer as regras nas que se basea esta páxina.

## Máquina, posprocesador e unidade

1. **Monte a máquina.** No navegador, prema a fila **Machine**. Na lista **Library**, escolla `Tormach 770MX + microARC 4`. A máquina móntase de inmediato. O ficheiro de datos da máquina declara un eixe xiratorio chamado A arredor de X sen límite de percorrido (PathPilot trata A como continuo, sen límite por software). Tamén declara `nose_to_axis` 10.6 (polgadas, desde o extremo do fuso ata a liña central de A no punto máis alto de Z). A [comprobación do xiro ao indexar](@/guide/multi-axis/checks.md) usa ese número.
2. **Escolla o posprocesador.** No navegador, prema a fila **Post** e escolla `Tormach PathPilot` na lista.
3. **Estableza a unidade.** Na mesma páxina, na fila **Program units**, escolla **Inches**. A unidade do documento é tamén a unidade do programa posprocesado, así que este programa comeza con `G20`.

## Modelo, peza en bruto e cero peza

1. **Importe o modelo.** Escolla **File** > **Import model…** e seleccione `examples/models/first-4axis-part.obj`. Un ficheiro OBJ non ten unidade e CamCraft le os seus números como milímetros. A páxina Stock mostra o tamaño do modelo: 1.5 x 0.75 x 0.75 in. O eixe da barra é o eixe X. O extremo libre está en X 0 e o eixe pasa por Y 0, Z 0.
2. **Axuste a peza en bruto.** Abra o menú do grupo **Setup** (prema o seu nome debaixo dos botóns) e escolla {{ <icon name="tree-stock" /> }} **Stock**. Escolla **Box** e **Around the model**, e poña **Add sides**, **Add top** e **Add bottom** a 0. Cada valor aplícase ao saír do seu campo. A peza en bruto é agora a caixa na que cabe a barra redonda: **Length (X)** 1.5, **Width (Y)** 0.75 e **Height (Z)** 0.75, con (en **Position and rotation**) **X center** -0.75, **Y center** 0 e **Z bottom** -0.375. Unha peza en bruto Cylinder sempre está orientada ao longo de Z, así que non pode ser unha barra ao longo de X. A caixa toca a barra nas catro caras nas que o traballo fai o corte.
3. **Comprobe o cero peza.** Prema {{ <icon name="tree-wcs" /> }} **Origin**. Manteña **X origin**, **Y origin** e **Z origin** en 0. O cero peza G54 queda entón no extremo libre da barra, na liña central de A.

O cero peza debe estar na liña central de A. `tormach.cps` escribe cada corte indexado no sistema de referencia da peza xirada, e iso só é correcto cando G54 Y0 e Z0 están na liña arredor da cal xira a peza. Na máquina:

- Estableza G54 X0 na cara do extremo libre da barra.
- Estableza G54 Y0 na liña central: palpe cun reloxo comparador os dous lados da barra e tome o punto medio.
- Estableza G54 Z0 na liña central: toque a parte superior da barra e reste o raio, 0.375 in. Z0 é o centro da barra, non a súa parte superior.
- Marque unha liña na parte superior da barra en A0. A ranura transversal debe facer o corte nesa liña.

## Ferramentas

Prema {{ <icon name="tools" /> }} **Tools**, despois **New...** e **New tool…**. O editor comeza cunha fresa cilíndrica. Cree dúas ferramentas:

| Campo | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avance (in/min) | 15 | 8 |

T1 é unha fresa cilíndrica plana de 1/4 in. O seu extremo plano fai cada cara plana pouco profunda nunha soa pasada. T2 é unha fresa cilíndrica plana de 1/8 in. O seu diámetro coincide co ancho da ranura transversal. Conserve os nomes gardados `EM 1/4` e `EM 1/8` da táboa anterior.

Escolla **Add tool** para cada unha. As ferramentas posprocésanse como T1 e T2, na orde da lista. Se a táboa de ferramentas da súa máquina usa outros números, estableza **Tool number** en cada ferramenta (0 toma o seguinte número sen usar). Consulte [Ferramentas e bibliotecas de ferramentas](@/guide/set-up/tools.md).

## As cinco operacións

Cada operación é unha {{ <icon name="op-slot" /> }} **Slot** do grupo **2D** da cinta: unha pasada recta entre dous puntos escritos. Para cada fila das táboas seguintes:

1. Engada unha **Slot**. Estableza a súa **Tool** e manteña **Source** en Stock.
2. Prema **Rename**, escriba o nome e escolla **Apply name**.
3. Na lapela **Geometry**, escriba os dous extremos na sección **Manual** (**A X**, **A Y**, **B X**, **B Y**) e o **Slot width**.
4. Na lapela **Heights**, estableza as tres alturas e o **Stepdown**. Para cada altura, poña **From** en **Top of stock** e escriba o **Offset**.
5. Na lapela **Heights**, marque **Tilted plane (3+2)** para unha cara indexada e escriba **Tool axis A** e **Tool axis B**. Manteña **Plane origin X**, **Plane origin Y** e **Plane origin Z** en 0: a orixe do plano queda entón na liña central de A. A cara plana en A0 e a ranura transversal non necesitan inclinación.
6. Na lapela **Feeds**, escriba **Feed** e **Plunge feed**.
7. Prema {{ <icon name="act-generate" /> }} **Generate**.

O indexado de cada operación:

| Operación | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Cara plana A-90 | EM 1/4 | activado | -90 | 0 |
| Cara plana A0 | EM 1/4 | desactivado | | |
| Cara plana A90 | EM 1/4 | activado | 90 | 0 |
| Cara plana A180 | EM 1/4 | activado | 0 | 180 |
| Ranura transversal A0 | EM 1/8 | desactivado | | |

O corte de cada operación (polgadas):

| Operación | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Cara plana A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Cara plana A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Cara plana A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Cara plana A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Ranura transversal A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Manteña os demais axustes nos seus valores predeterminados. Unha operación nova ten **Coolant** en Flood, así que o programa escribe `M8`.

Tres feitos explican estes números:

- **A parte superior da peza en bruto é a mesma en cada cara.** Unha operación inclinada mide as súas alturas ao longo do eixe da ferramenta desde a orixe do plano. A orixe do plano está na liña central de A e a caixa da peza en bruto está centrada nela, así que a parte superior da peza en bruto está a 0.375 in da liña central nas catro caras. Cada superficie plana usa un desprazamento inferior distinto.
- **Os extremos da rañura introdúcense no plano inclinado.** Para A-90, A90 e A 0 B 180, o X do plano é o X da máquina, ao longo da barra. Use o intervalo de X desa cara con Y en cero nos dous extremos.
- **A cara oposta á superior é A 0, B 180.** A páxina só admite **Tool axis A** de -90 a 90; un ángulo fóra de `-90..90` rexéitase cunha mensaxe que o nomea e que remite a A 0, B 180. Introduza A 0 e B 180 para esa cara. A comprobación da máquina e o posprocesador interpretan esta posición como A180.

Unha operación inclinada admite xeometría introducida a man ou un modelo completo. Rexeita unha cara ou unha aresta seleccionada: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (un plano inclinado aínda non pode indexar unha selección; escolla no seu lugar un modelo completo). Por iso esta peza usa rañuras introducidas a man.

<a id="check-it"></a>

## Comprobalo

Faga clic en {{ <icon name="act-show-paths" /> }} **Paths** e mire cada traxectoria da ferramenta: unha pasada ao longo de cada unha das catro caras e unha pasada a través da parte superior.

Ao posprocesar, CamCraft fai estas comprobacións no programa indexado:

- **A comprobación da máquina.** Cada ángulo A debe estar dentro do percorrido que indica o ficheiro de datos da máquina.
- **O xiro de indexado.** Antes de cada indexado, o programa sobe Z ao máximo do percorrido. A comprobación asegura que a punta da ferramenta libra o raio que varren a peza en bruto e a peza cando A xira, cunha marxe de 5 mm. Usa o valor `nose_to_axis` do ficheiro de datos da máquina. Non coñece o seu prato nin as gadoupas deste. Tamén precisa saber onde está G54 respecto da liña central de A. Faga clic na fila **Machine** do amarre e marque **This setup states its WCS origin from the rotary pivot**. X, Y e Z comezan en 0: neste traballo, G54 Y0 Z0 está na liña central de A, así que consérveos. Sen iso, o posprocesado é rexeitado (`rotary pivot not stated`).
- **Mango e portaferramentas.** O mango e o portaferramentas da ferramenta compróbanse fronte á peza en bruto e á peza ao longo dos movementos inclinados.

A visualización da peza en bruto pode mostrar o material eliminado pola ferramenta inclinada. O veredicto da peza en bruto non avalía un programa inclinado. Unha imaxe de {{ <icon name="act-simulate" /> }} **Simulate** non é unha comprobación de cortes non desexados da ferramenta na peza. **Deviate** e o resultado do posprocesado informan de que a peza en bruto non se avaliou. O resultado do posprocesado di:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Isto é unha declaración de que a peza en bruto non se avaliou. Non é un aprobado. O programa posprocésase igualmente. A proba para esta peza é o simulador de PathPilot e un corte en baleiro, máis abaixo. Consulte [Comprobacións](@/guide/multi-axis/checks.md).

## Posprocesar o programa

Faga clic en {{ <icon name="act-post" /> }} **Post** e garde `first-4axis-part.nc`. A liña de estado informa das cinco operacións e repite o aviso "did not judge" (non avaliou). Para obter un comentario en cada bloque, marque antes **Explain G-code (add a comment to each block)** na páxina Post.

O programa comeza en polgadas, cambia a T1 e fai o primeiro indexado:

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

Léao nesta orde:

- **O indexado.** `G53 G0 Z0` sobe Z ao máximo do percorrido. Despois, `G0 A-90` xira a mesa, sen ningunha outra instrución na mesma liña. Ningún movemento de corte leva unha palabra A.
- **As dúas notas** antes do primeiro indexado indícanlle ao operario onde debe estar G54 e que o programa non escribe ningún código de bloqueo. O microARC 4 non ten bloqueo.
- **O corte.** Despois do indexado, Z é a distancia desde a liña central. En A-90, o centro da ferramenta desprázase de X-0.9 a X-0.4 en Z0.355. A superficie exterior da barra en Z0.375 é a parte superior da peza en bruto.
- O fuso segue en marcha. As catro superficies planas usan T1 a 6000 rpm. Entre elas, o programa non escribe ningún `M5`, ningún novo `S6000 M3` nin ningún `M9`. Só o indexado sobe Z ao máximo do percorrido.

Cada indexado leva a súa cara ata a ferramenta. Compare os puntos finais en X e a altura Z nas dúas liñas `G1` de cada superficie plana. Y permanece en cero porque cada pasada vai polo medio da súa cara. A posición A 0, B 180 sae do posprocesador como A180.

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

A rañura transversal cambia a T2. O cambio de ferramenta comeza con `G30`, e un `G30` sen palabras de eixe move cada eixe á posición G30 gardada, incluído A. Por iso a operación volve indicar o seu indexado despois do cambio de ferramenta:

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

A rañura baixa en pasos de 0.010 in ata Z0.345, e o programa remata con Z no máximo do percorrido. Non escribe ningún `G30` nin ningún movemento de A ao final. A última operación está en A0, así que a mesa queda en A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Probalo no simulador de PathPilot

A simulación da peza en bruto de CamCraft non avalía este programa, así que execúteo nun simulador de PathPilot antes de levalo á máquina. PathPilot HUB de Tormach ten un simulador 770MX.

1. Inicie un simulador 770MX. Nos axustes de PathPilot, seleccione o microARC 4 como 4.º eixe. Os documentos do microARC 4 de Tormach explican os pasos.
2. Introduza T1 e T2 na táboa de ferramentas, cunha lonxitude para cada unha.
3. Axuste G54 de xeito que o programa teña espazo: Z0 é o centro da barra, e os cortes están aproximadamente en Z0.36.
4. Cargue `first-4axis-part.nc` e execúteo.

Comprobe estes puntos:

- O programa cárgase sen erros e execútase ata `M30`.
- Hai cinco liñas de indexado, nesta orde: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` é a liña anterior a cada indexado, e Z está no máximo do percorrido cando A xira.
- A só xira na súa propia liña. A posición de A non cambia durante un movemento `G1`.
- En cada ángulo A, a superficie plana segue o intervalo de X e a altura Z desa cara.

## Na máquina

O simulador non mostra o seu prato, as lonxitudes das súas ferramentas nin o sentido no que xira a súa mesa. Siga estes pasos na orde indicada:

1. **Comprobe o sentido de A.** En MDI, coa ferramenta ben afastada, execute `G0 A90` desde A0. O lado da barra que miraba cara a vostede (o dianteiro) debe quedar arriba. Se o que sobe é o traseiro, pare: o sentido está invertido para este posprocesador. Non execute o programa.
2. **Comprobe a porca da pinza fronte ao prato.** A superficie plana A90 é a que chega máis cerca do prato. O centro da súa ferramenta chega a X-1 en Z0.357. Comprobe a folgura da porca nesa posición con 1.5 in de barra fóra das gadoupas.
3. **Comprobe o xiro no máximo de Z.** Leve Z en movemento manual ata arriba (`G53 G0 Z0`) e asegúrese de que a punta da ferramenta e a porca libran a barra, o prato e as gadoupas durante unha volta completa de A. A comprobación do xiro de indexado só coñece a peza en bruto e a peza.
4. **Coñeza a súa posición G30.** Cada cambio de ferramenta vai á posición G30 gardada, e A pode xirar alí. Manteña o Z de G30 gardado no máximo do percorrido e asegúrese de que a ferramenta libra a peza no ángulo A gardado.
5. **Primeiro, en baleiro.** Suba G54 Z 1 in e execute o programa cos axustes manuais (overrides) do avance e do avance rápido baixos, bloque a bloque. Vixíe cada liña `G0 A`.
6. **Corte.** Despois, devolva G54 Z ao seu sitio e corte a peza. Manteña unha man no botón de pausa do avance (feed hold). En X-0.68 in, mida 0.712 in entre as superficies planas A-90 e A90. En X-0.35 in, mida 0.714 in entre as superficies planas A0 e A180.

<a id="what-the-post-refuses"></a>

## O que rexeita o posprocesador

`tormach.cps` indexa A entre operacións. Tamén posprocesa unha operación que xira A mentres corta (4 eixes en continuo, por exemplo Rotary Parallel): A segue contando máis alá de 360, e os movementos que xiran A execútanse en `G93`. Rexeita os seguintes casos cunha mensaxe que os nomea e non escribe ningún ficheiro:

| Caso | A mensaxe de rexeitamento contén |
|---|---|
| A cambia dentro dunha operación, pero o ficheiro de datos da máquina non indica ningunha velocidade de A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A segue xirando nun mesmo sentido máis alá do percorrido de A (A segue contando, PathPilot non o reinicia) | `A counts on through 360` |
| Unha inclinación que un eixe A arredor de X non pode facer (unha inclinación en B ou C) | `the A axis about X cannot reach it` |
| Un ángulo A fóra do percorrido do ficheiro de datos da máquina | `is beyond the A axis travel` |
| Un arco nunha operación indexada | `arc on an indexed A` ... `the indexed frame posts lines only` |

Admítese a saída en 4 eixes en continuo para o microARC 4. Catro probas de movemento escritas a man no simulador de PathPilot confirman o comportamento do control numérico. O programa continuo posprocesado aínda precisa unha execución no simulador e unha comprobación no hardware. Execute amodo en baleiro un programa continuo antes de cortar con el.

Outras limitacións actuais do traballo indexado:

- O tradeado non admite inclinación, así que un burato nunha cara lateral non é un ciclo de tradeado. Consulte [Traballo indexado](@/guide/multi-axis/indexed.md).
- A simulación da peza en bruto non avalía un programa inclinado (véxase máis arriba).

## Imaxes por engadir

Está dispoñible a captura da interface sen pantalla (headless). Estas imaxes da guía aínda hai que capturalas e comprobalas:

- A barra, a caixa da peza en bruto e o cero peza na liña central de A.
- A lapela Heights con **Tilted plane (3+2)** marcado para Flat A90.
- As cinco traxectorias da ferramenta con **Paths** activado.

---

**Suxira un cambio:** [corrixa a tradución](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28gl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) ou [corrixa o texto en inglés](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28gl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=gl&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
