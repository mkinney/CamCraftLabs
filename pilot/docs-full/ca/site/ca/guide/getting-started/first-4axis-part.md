+++
title = "La vostra primera peça de 4 eixos"
description = "Talleu quatre plans i una ranura transversal en una barra rodona amb la Tormach 770MX i la microARC 4, una cara indexada cada vegada (3+1)."
weight = 6
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-4axis-part.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta guia fa una peça petita de principi a fi en una **Tormach 770MX** amb una taula giratòria **microARC 4**: una barra rodona amb un pla a cadascuna de quatre cares i una ranura transversal en una d'elles. El treball és *indexat*, també anomenat 3+1: l'eix A gira la barra fins a un angle i s'atura, i després s'executa un tall normal de 3 eixos. L'eix A no gira mai durant un tall.

Necessiteu el fitxer de màquina `tormach-770mx-microarc4.mch` i el postprocessador `tormach.cps`. Tots dos s'inclouen amb CamCraft, com a màquina `Tormach 770MX + microARC 4` i postprocessador `Tormach PathPilot`.

Fitxers complementaris al repositori:

- `examples/first-4axis-part.camproj`: el projecte acabat.
- `examples/models/first-4axis-part.obj`: el model de la peça acabada.
- `examples/first-4axis-part.nc`: el programa que el projecte genera amb el postprocessador. Cada fragment de codi G d'aquesta pàgina està copiat d'aquest fitxer.

Obriu el projecte a l'aplicació amb **Open**, o passeu-lo pel postprocessador des de la [línia d'ordres](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-4axis-part.camproj -o first-4axis-part.nc
```

El treball continu de 4 eixos, en què A gira durant el tall, és una feina diferent i aquí no s'explica pas a pas. El postprocessador `tormach.cps` el genera. Quatre proves de moviment escrites a mà al simulador de PathPilot confirmen el comportament del control numèric. El programa continu generat pel postprocessador encara necessita una execució al simulador i una comprovació a la màquina real. Vegeu [El vostre primer programa continu de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md), [4 eixos continu](@/guide/multi-axis/continuous-4-axis.md) i [Què rebutja el postprocessador](#what-the-post-refuses) més avall.

La guia pas a pas col·loca el plat al costat esquerre de la taula. Per a un eix rotatiu al costat dret, vegeu [Un eix rotatiu al costat dret de la taula](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## La peça i com se subjecta

La peça en brut és una barra rodona d'alumini 6061 de 3/4 in, amb una llargada mínima de 2.5 in. Subjecteu-la al plat de la microARC 4 amb 1.5 in fora de les grapes. Cada tall és poc profund, de manera que una primera execució té poc risc.

| Operació | Indexació | Eina | Tall |
|---|---|---|---|
| Pla A-90 | `G0 A-90` | T1, fresa cilíndrica plana de 1/4 in | Un pla 0.020 in per sota de la superfície exterior de la barra |
| Pla A0 | `G0 A0` | T1 | Un pla 0.015 in per sota de la superfície exterior a la cara superior |
| Pla A90 | `G0 A90` | T1 | Un pla 0.018 in per sota de la superfície exterior, oposat a A-90 |
| Pla A180 | `G0 A180` | T1 | Un pla 0.021 in per sota de la superfície exterior, oposat a A0 |
| Ranura transversal A0 | `G0 A0` | T2, fresa cilíndrica plana de 1/8 in | Una ranura de 1/8 in d'amplada a través del pla superior, a 1/2 in de l'extrem lliure, 0.030 in per sota de la superfície exterior de la barra |

La ranura transversal marca la cara que quedava a dalt a A0.

Cada pla té els extrems rodons perquè l'eina de 1/4 in el fa en una sola passada al llarg de la barra. A la línia central d'un pla, cada extrem s'estén 0.125 in més enllà del tram que recorre el centre de l'eina. El model `first-4axis-part.obj` inclou aquests extrems rodons.

CamCraft no fa una estacada per a cada angle. Una sola estacada conté les cinc operacions, i cada operació porta la seva pròpia indexació. Vegeu [Treball indexat](@/guide/multi-axis/indexed.md) per conèixer les regles en què es basa aquesta pàgina.

## Màquina, postprocessador i unitat

1. **Munteu la màquina.** Al navegador, feu clic a la fila **Machine**. A la llista **Library**, trieu `Tormach 770MX + microARC 4`. La màquina es munta immediatament. El fitxer de màquina declara un eix rotatiu anomenat A al voltant de X sense límit de recorregut (PathPilot tracta A com a continu, sense límit per programari). També declara `nose_to_axis` 10.6 (polzades, de la punta del capçal a la línia central d'A amb Z a la posició més alta). La [comprovació del gir en indexar](@/guide/multi-axis/checks.md) fa servir aquest número.
2. **Trieu el postprocessador.** Al navegador, feu clic a la fila **Post** i trieu `Tormach PathPilot` a la llista.
3. **Definiu la unitat.** A la mateixa pàgina, a la fila **Program units**, trieu **Inches**. La unitat del document és també la unitat del programa generat pel postprocessador, de manera que aquest programa comença amb `G20`.

## Model, peça en brut i zero peça

1. **Importeu el model.** Trieu **File** > **Import model…** i seleccioneu `examples/models/first-4axis-part.obj`. Un fitxer OBJ no té unitat i CamCraft llegeix els seus números com a mil·límetres. La pàgina de la peça en brut (Stock) mostra la mida del model: 1.5 x 0.75 x 0.75 in. L'eix de la barra és l'eix X. L'extrem lliure és a X 0 i l'eix passa per Y 0, Z 0.
2. **Ajusteu la peça en brut.** Obriu el menú del grup **Setup** (feu clic al seu nom, sota els botons) i trieu {{ <icon name="tree-stock" /> }} **Stock**. Trieu **Box** i **Around the model**, i poseu **Add sides**, **Add top** i **Add bottom** a 0. Cada valor s'aplica quan sortiu del seu camp. La peça en brut és ara la caixa on s'ajusta la barra rodona: **Length (X)** 1.5, **Width (Y)** 0.75 i **Height (Z)** 0.75, amb (sota **Position and rotation**) **X center** -0.75, **Y center** 0 i **Z bottom** -0.375. Una peça en brut Cylinder sempre està orientada al llarg de Z, per tant no pot ser una barra al llarg de X. La caixa toca la barra a les quatre cares que el treball talla.
3. **Comproveu el zero peça.** Feu clic a {{ <icon name="tree-wcs" /> }} **Origin**. Mantingueu **X origin**, **Y origin** i **Z origin** a 0. El zero peça G54 és aleshores a l'extrem lliure de la barra, a la línia central d'A.

El zero peça ha de ser a la línia central d'A. `tormach.cps` escriu cada tall indexat en el sistema de coordenades de la peça girada, i això només és correcte quan G54 Y0 i Z0 són a la línia al voltant de la qual gira la peça. A la màquina:

- Fixeu G54 X0 a la cara de l'extrem lliure de la barra.
- Fixeu G54 Y0 a la línia central: mesureu amb el rellotge comparador els dos costats de la barra i agafeu el punt mitjà.
- Fixeu G54 Z0 a la línia central: toqueu la part superior de la barra i resteu el radi, 0.375 in. Z0 és el centre de la barra, no la seva part superior.
- Marqueu una línia a la part superior de la barra a A0. La ranura transversal ha de tallar aquesta línia.

## Eines

Feu clic a {{ <icon name="tools" /> }} **Tools**, després a **New...** i a **New tool…**. L'editor comença amb una fresa cilíndrica. Creeu dues eines:

| Camp | T1 | T2 |
|---|---|---|
| **Name** | EM 1/4 | EM 1/8 |
| **Diameter** | 0.25 | 0.125 |
| **Flute length** | 0.75 | 0.375 |
| **Shank diameter** | 0.25 | 0.125 |
| **Spindle rpm** | 6000 | 8000 |
| Avanç (in/min) | 15 | 8 |

T1 és una fresa cilíndrica plana de 1/4 in. La seva punta plana fa cada pla poc profund en una sola passada. T2 és una fresa cilíndrica plana de 1/8 in. El seu diàmetre coincideix amb l'amplada de la ranura transversal. Conserveu els noms desats `EM 1/4` i `EM 1/8` de la taula anterior.

Trieu **Add tool** per a cadascuna. El postprocessador escriu les eines com a T1 i T2, en l'ordre de la llista. Si la taula d'eines de la vostra màquina fa servir altres números, definiu **Tool number** a cada eina (0 agafa el següent número no utilitzat). Vegeu [Eines i biblioteques d'eines](@/guide/set-up/tools.md).

## Les cinc operacions

Cada operació és una {{ <icon name="op-slot" /> }} **Slot** del grup **2D** de la cinta: una passada recta entre dos punts introduïts a mà. Per a cada fila de les taules següents:

1. Afegiu una **Slot**. Definiu-ne **Tool** i mantingueu **Source** en Stock (peça en brut).
2. Feu clic a **Rename**, escriviu el nom i trieu **Apply name**.
3. A la pestanya **Geometry**, escriviu els dos extrems a la secció **Manual** (**A X**, **A Y**, **B X**, **B Y**) i **Slot width**.
4. A la pestanya **Heights**, definiu les tres altures i **Stepdown**. Per a cada altura, poseu **From** a **Top of stock** (part superior del material en brut) i escriviu **Offset**.
5. A la pestanya **Heights**, marqueu **Tilted plane (3+2)** per a una cara indexada i escriviu **Tool axis A** i **Tool axis B**. Mantingueu **Plane origin X**, **Plane origin Y** i **Plane origin Z** a 0: l'origen del pla és aleshores a la línia central d'A. El pla a A0 i la ranura transversal no necessiten cap inclinació.
6. A la pestanya **Feeds**, escriviu **Feed** i **Plunge feed**.
7. Feu clic a {{ <icon name="act-generate" /> }} **Generate**.

La indexació de cada operació:

| Operació | **Tool** | **Tilted plane (3+2)** | **Tool axis A** | **Tool axis B** |
|---|---|---|---|---|
| Pla A-90 | EM 1/4 | activat | -90 | 0 |
| Pla A0 | EM 1/4 | desactivat | | |
| Pla A90 | EM 1/4 | activat | 90 | 0 |
| Pla A180 | EM 1/4 | activat | 0 | 180 |
| Ranura transversal A0 | EM 1/8 | desactivat | | |

El tall de cada operació (polzades):

| Operació | **A X**, **A Y** | **B X**, **B Y** | **Slot width** | **Clearance Z** | **Top Z** | **Bottom Z** | **Stepdown** | **Feed** | **Plunge feed** |
|---|---|---|---|---|---|---|---|---|---|
| Pla A-90 | -0.90, 0 | -0.40, 0 | 0.25 | 0.5 | 0 | -0.020 | 0.020 | 15 | 4 |
| Pla A0 | -0.75, 0 | -0.25, 0 | 0.25 | 0.5 | 0 | -0.015 | 0.015 | 15 | 4 |
| Pla A90 | -1.00, 0 | -0.60, 0 | 0.25 | 0.5 | 0 | -0.018 | 0.018 | 15 | 4 |
| Pla A180 | -0.50, 0 | -0.20, 0 | 0.25 | 0.5 | 0 | -0.021 | 0.021 | 15 | 4 |
| Ranura transversal A0 | -0.5, -0.16 | -0.5, 0.16 | 0.125 | 0.5 | 0 | -0.03 | 0.01 | 8 | 2 |

Deixeu els altres paràmetres amb els valors per defecte. Una operació nova té **Coolant** en Flood, de manera que el programa escriu `M8`.

Tres fets expliquen aquests números:

- **La part superior de la peça en brut és la mateixa a cada cara.** Una operació inclinada mesura les seves alçades al llarg de l'eix de l'eina des de l'origen del pla. L'origen del pla és a la línia central de l'eix A i la caixa de la peça en brut hi està centrada, de manera que la part superior de la peça en brut és a 0.375 in de la línia central en totes quatre cares. Cada cara plana fa servir un desplaçament inferior diferent.
- **Els extrems de la ranura s'introdueixen en el pla inclinat.** Per a A-90, A90 i A 0 B 180, la X del pla és la X de la màquina, al llarg de la barra. Feu servir l'interval en X d'aquella cara, amb Y a zero als dos extrems.
- **La cara oposada a la superior és A 0, B 180.** La pàgina només accepta **Tool axis A** de -90 a 90; un angle fora de `-90..90` es rebutja amb un missatge que l'anomena i que remet a A 0, B 180. Introduïu A 0 i B 180 per a aquella cara. La comprovació de màquina i el postprocessador llegeixen aquesta posició com a A180.

Una operació inclinada admet geometria introduïda amb valors o un model sencer. Rebutja una cara o una aresta seleccionada: "a tilted plane cannot yet index a picked selection - pick a whole model instead" (un pla inclinat encara no pot indexar una selecció; trieu un model sencer). Per això aquesta peça fa servir ranures introduïdes amb valors.

<a id="check-it"></a>

## Comproveu-ho

Feu clic a {{ <icon name="act-show-paths" /> }} **Paths** i mireu cada trajectòria de l'eina: una passada al llarg de cadascuna de les quatre cares, i una passada de través per la part superior.

Quan executeu el postprocessador, CamCraft fa aquestes comprovacions al programa indexat:

- **La comprovació de màquina.** Cada angle d'A ha de ser dins de la cursa que indica el fitxer de màquina.
- **El gir d'indexació.** Abans de cada indexació, el programa puja Z fins al capdamunt de la cursa. La comprovació s'assegura que la punta de l'eina quedi fora del radi que escombren la peça en brut i la peça quan A gira, amb un marge de 5 mm. Fa servir `nose_to_axis` del fitxer de màquina. No coneix el vostre plat ni les seves mordasses. També necessita saber on és G54 respecte de la línia central de l'eix A. Feu clic a la fila **Machine** de l'estacada i marqueu **This setup states its WCS origin from the rotary pivot**. X, Y i Z comencen a 0: en aquesta tasca, G54 Y0 Z0 és a la línia central de l'eix A, o sigui que manteniu-los. Sense això, el postprocessador rebutja generar el programa (`rotary pivot not stated`).
- **Mànec i portaeines.** El mànec i el portaeines de l'eina es comproven respecte de la peça en brut i la peça al llarg dels moviments inclinats.

La visualització de la peça en brut pot mostrar l'arrencada de material feta per l'eina inclinada. El veredicte sobre la peça en brut no avalua un programa inclinat. Una imatge de {{ <icon name="act-simulate" /> }} **Simulate** no és una comprovació de talls no desitjats dins de la peça. **Deviate** i el resultat del postprocessador indiquen que la peça en brut no s'ha avaluat. El resultat del postprocessador diu:

```text
stock sim did not judge this program: Flat A-90: move 2: posed moves are not modelled by the column engine (its atoms stand upright on +Z; a tilted tool cut upright is a wrong verdict)
```

Això és una constatació que la peça en brut no s'ha avaluat. No és un aprovat. El programa es genera igualment amb el postprocessador. La prova per a aquesta peça és el simulador PathPilot i un tall en buit, més avall. Vegeu [Comprovacions](@/guide/multi-axis/checks.md).

## Passeu el programa pel postprocessador

Feu clic a {{ <icon name="act-post" /> }} **Post** (el postprocessador) i deseu `first-4axis-part.nc`. La línia d'estat informa de les cinc operacions i repeteix l'avís "did not judge" (no avaluat). Per obtenir un comentari a cada bloc, marqueu primer **Explain G-code (add a comment to each block)** a la pàgina Post.

El programa comença en polzades, canvia a T1 i fa la primera indexació:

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

Llegiu-lo en aquest ordre:

- **La indexació.** `G53 G0 Z0` puja Z fins al capdamunt de la cursa. Després, `G0 A-90` fa girar la taula, sol a la seva línia. No hi ha cap paraula A en un moviment de tall.
- **Les dues notes** d'abans de la primera indexació diuen a l'operari on ha de ser G54, i que el programa no escriu cap codi de bloqueig de l'eix A. La microARC 4 no té bloqueig de l'eix.
- **El tall.** Després de la indexació, Z és la distància des de la línia central. A A-90, el centre de l'eina es desplaça de X-0.9 a X-0.4 a Z0.355. La superfície exterior de la barra, a Z0.375, és la part superior de la peça en brut.
- El capçal continua en marxa. Les quatre cares planes fan servir T1 a 6000 rpm. Entre elles, el programa no escriu cap `M5`, cap `S6000 M3` nou ni cap `M9`. Només la indexació puja Z fins al capdamunt de la cursa.

Cada indexació porta la seva cara cap a l'eina. Compareu els punts finals en X i l'alçada en Z de les dues línies `G1` de cada cara plana. Y es manté a zero perquè cada passada va pel mig de la seva cara. La posició A 0, B 180 surt del postprocessador com a A180.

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

La ranura transversal canvia a T2. El canvi d'eina comença amb `G30`, i un `G30` sense paraules d'eix mou cada eix a la posició G30 desada, A inclòs. Per això l'operació torna a indicar la seva indexació després del canvi d'eina:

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

La ranura baixa en passos de 0.010 in fins a Z0.345, i el programa acaba amb Z al capdamunt de la cursa. Al final no escriu cap `G30` ni cap moviment d'A. L'última operació és a A0, de manera que la taula es queda a A0:

```gcode
G1 X-0.5 Y-0.16 Z0.345 F2
G1 X-0.5 Y0.16 Z0.345 F8
G0 X-0.5 Y0.16 Z0.875
M9
M5
G53 G0 Z0
M30
```

## Proveu-ho al simulador PathPilot

La simulació de la peça en brut de CamCraft no avalua aquest programa, o sigui que executeu-lo en un simulador PathPilot abans de fer-ho a la màquina. El PathPilot HUB de Tormach té un simulador de la 770MX.

1. Engegueu un simulador de la 770MX. A la configuració de PathPilot, seleccioneu la microARC 4 com a 4t eix. Els documents de Tormach sobre la microARC 4 n'expliquen els passos.
2. Introduïu T1 i T2 a la taula d'eines, amb una longitud per a cadascuna.
3. Definiu G54 de manera que el programa tingui espai: Z0 és el centre de la barra, i els talls són aproximadament a Z0.36.
4. Carregueu `first-4axis-part.nc` i executeu-lo.

Comproveu aquests punts:

- El programa es carrega sense cap error i s'executa fins a `M30`.
- Hi ha cinc línies d'indexació, en aquest ordre: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`.
- `G53 G0 Z0` és la línia anterior a cada indexació, i Z és al capdamunt de la cursa quan A gira.
- A només gira a la seva pròpia línia. La posició d'A no canvia durant un moviment `G1`.
- A cada angle d'A, la cara plana segueix l'interval en X i l'alçada en Z d'aquella cara.

## A la màquina

El simulador no mostra el vostre plat, les longituds de les vostres eines ni el sentit en què gira la vostra taula. Seguiu aquests passos en ordre:

1. **Comproveu el sentit d'A.** En MDI, amb l'eina ben apartada, executeu `G0 A90` des d'A0. El costat de la barra que teníeu al davant (el frontal) ha de quedar a dalt. Si el que puja és el costat del darrere, atureu-vos: el sentit està invertit per a aquest postprocessador. No executeu el programa.
2. **Comproveu la femella de la pinça respecte del plat.** La cara plana A90 és la que arriba més a prop del plat. El seu centre de l'eina arriba a X-1 a Z0.357. Comproveu l'espai lliure de la femella en aquesta posició amb 1.5 in de barra fora de les mordasses.
3. **Comproveu el gir amb Z al capdamunt.** Moveu Z manualment fins a dalt (`G53 G0 Z0`) i assegureu-vos que la punta de l'eina i la femella no toquen la barra, el plat ni les mordasses durant una volta completa d'A. La comprovació del gir d'indexació només coneix la peça en brut i la peça.
4. **Conegueu la vostra posició G30.** Cada canvi d'eina va a la posició G30 desada, i A pot girar-hi. Manteniu la Z del G30 desat al capdamunt de la cursa, i assegureu-vos que l'eina no toca la peça a la posició d'A desada.
5. **Primer, feu un tall en buit.** Pugeu la Z de G54 1 in i executeu el programa amb l'avanç i l'avanç ràpid reduïts, bloc a bloc. Observeu cada línia `G0 A`.
6. **Talleu.** Després, torneu la Z de G54 al seu lloc i talleu la peça. Tingueu una mà a punt sobre la pausa d'avanç (feed hold). A X-0.68 in, mesureu 0.712 in entre les cares planes A-90 i A90. A X-0.35 in, mesureu 0.714 in entre les cares planes A0 i A180.

<a id="what-the-post-refuses"></a>

## Què rebutja el postprocessador

`tormach.cps` indexa A entre operacions. El postprocessador també genera una operació que fa girar A mentre talla (4 eixos continus, per exemple Rotary Parallel): A continua comptant més enllà de 360, i els moviments que fan girar A s'executen en `G93`. Rebutja els casos següents, amb un missatge que anomena el cas, i no escriu cap fitxer:

| Cas | El rebuig conté |
|---|---|
| A canvia dins d'una operació, però el fitxer de màquina no indica cap velocitat per a A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A continua girant en un mateix sentit més enllà de la cursa d'A (A continua comptant, PathPilot no el torna a començar) | `A counts on through 360` |
| Una inclinació que un eix A al voltant de X no pot fer (una inclinació en B o C) | `the A axis about X cannot reach it` |
| Un angle d'A fora de la cursa del fitxer de màquina | `is beyond the A axis travel` |
| Un arc en una operació indexada | `arc on an indexed A` ... `the indexed frame posts lines only` |

La sortida de 4 eixos continus per a la microARC 4 està admesa. Quatre proves de moviment escrites a mà al simulador PathPilot confirmen el comportament del control numèric. El programa continu generat pel postprocessador encara necessita una execució al simulador i una comprovació amb el maquinari. Feu lentament un tall en buit d'un programa continu abans de tallar amb ell.

Altres límits actuals del treball indexat:

- Drill no admet inclinació, de manera que un forat en una cara lateral no és un cicle de trepatge. Vegeu [Treball indexat](@/guide/multi-axis/indexed.md).
- La simulació de la peça en brut no avalua un programa inclinat (vegeu més amunt).

## Imatges per afegir

La captura de la interfície sense pantalla (headless) està disponible. Aquestes imatges de la guia encara s'han de capturar i comprovar:

- La barra, la caixa de la peça en brut i el decalatge d'origen a la línia central de l'eix A.
- La pestanya Heights amb **Tilted plane (3+2)** marcat per a Flat A90.
- Les cinc trajectòries de l'eina amb **Paths** activat.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-4axis-part.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-4axis-part.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
