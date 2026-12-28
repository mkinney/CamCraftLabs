+++
title = "El vostre primer programa de 4 eixos continus"
description = "Prepareu un programa Rotary Parallel, genereu-lo amb el postprocessador i feu-ne un tall en buit a la Tormach 770MX amb la microARC 4, amb l'eix A girant durant els moviments d'avanç."
weight = 7
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-continuous-4axis-part.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta guia porta un treball petit de principi a fi en una **Tormach 770MX** amb una taula giratòria **microARC 4**: una passada de Rotary Parallel al llarg d'una barra rodona. El treball és de 4 eixos *continu*: l'eix A gira dins de l'operació i, en alguns moviments d'avanç, gira juntament amb X, Y i Z. Per al treball *indexat*, en què A s'atura abans de cada tall, vegeu [La vostra primera peça de 4 eixos](@/guide/getting-started/first-4axis-part.md).

**Executeu aquest programa en buit abans de fer-hi cap tall en una barra.** La guia explica una execució al simulador PathPilot i un tall en buit sense cap barra al plat, i només després un tall. Aquestes dues execucions proven el que un programa continu ha de provar primer: que el control llegeix les paraules A, els avanços `G93` i el retorn a `G94` tal com els ha escrit el postprocessador.

La barra continua més enllà del model fins a dins de les grapes del plat. Per això Rotary Parallel deixa sense mecanitzar la cara extrema del model del costat del plat: una passada que baixés per aquesta cara seria un tall passant a la barra. Vegeu [La cara extrema del costat del plat](#the-chuck-side-end-face).

La sortida contínua de `tormach.cps` s'ha escrit a partir de quatre moviments de prova al simulador PathPilot. Encara no s'ha executat cap programa complet ni al simulador ni en una màquina.

Necessiteu el fitxer de màquina `tormach-770mx-microarc4.mch` i el postprocessador `tormach.cps`. Tots dos s'inclouen amb CamCraft, com a màquina `Tormach 770MX + microARC 4` i postprocessador `Tormach PathPilot`.

Fitxers complementaris al repositori:

- `examples/first-continuous-4axis-part.camproj`: el projecte acabat.
- `examples/models/first-continuous-4axis-part.obj`: el model.
- `examples/first-continuous-4axis-part.nc`: el programa que el projecte genera amb el postprocessador. Cada fragment de codi G d'aquesta pàgina està copiat d'aquest fitxer.

Obriu el projecte a l'aplicació amb **Open**, o passeu-lo pel postprocessador des de la [línia d'ordres](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-continuous-4axis-part.camproj -o first-continuous-4axis-part.nc
```

La guia pas a pas col·loca el plat al costat esquerre de la taula. Per a un eix rotatiu al costat dret, vegeu [Un eix rotatiu al costat dret de la taula](@/guide/multi-axis/continuous-4-axis.md#a-rotary-on-the-right-side-of-the-table).

## El treball i com se subjecta la barra

La peça en brut és una barra rodona de 3/4 in al plat del microARC 4, amb 2 in fora de les grapes. El model és un cilindre simple, de 0.680 in de diàmetre i 1.25 in de llarg, a l'extrem lliure de la barra. Una sola operació, una passada de Rotary Parallel amb una fresa de mitja bola de 1/8 in, fa l'acabat del model.

![Vistes lateral i de l'extrem de la barra al plat: G54 X0 a la cara de l'extrem lliure, Y0 i Z0 sobre la línia central d'A, i el model com a contorn discontinu.](../../../guide-pictures/first-continuous-4axis-setup.svg)

L'eix de la barra és l'eix X, perquè el microARC 4 gira al voltant de X. El decalatge d'origen G54 és a l'extrem lliure de la barra, sobre la línia central d'A.

## Màquina, postprocessador i unitat

1. **Munteu la màquina.** Al navegador, feu clic a la fila **Machine**. A la llista **Library**, trieu `Tormach 770MX + microARC 4`.
2. **Trieu el postprocessador.** Al navegador, feu clic a la fila **Post** i trieu `Tormach PathPilot` a la llista.
3. **Definiu la unitat.** A la mateixa pàgina, a la fila **Program units**, trieu **Inches**. Aquest programa comença amb `G20`.

El fitxer de la màquina declara quatre coses sobre l'eix A. Compareu cadascuna amb la vostra màquina abans de confiar en un programa:

| Al fitxer de la màquina | Valor | Què ho fa servir |
|---|---|---|
| A, eix rotatiu al voltant de X | `axis` 1, 0, 0 | L'eix obtingut per ajust a l'operació ha de coincidir amb aquesta línia. La lletra que escriu el postprocessador és A. |
| Cursa d'A | No indicada | El fitxer subministrat permet valors d'A continus. No proporciona cap límit de posició d'A per a la comprovació de màquina ni per al postprocessador. |
| `nose_to_axis` | 10.6 (polzades) | La [comprovació del gir en indexar](@/guide/multi-axis/checks.md). És la distància de catàleg des del nas del capçal fins a la línia central d'A a la posició superior de Z. |
| A `max_normal_speed` | 360 (graus per minut) | El postprocessador limita cada gir d'A a aquesta velocitat. Es rebutja un fitxer de màquina sense velocitat d'A. |

La velocitat d'A de 360 graus per minut és la velocitat a què el simulador PathPilot va executar els moviments de prova. No és una xifra de Tormach. La cursa d'A no està indicada ni al fitxer subministrat ni en aquest projecte d'exemple. Això no verifica la configuració de PathPilot ni els cables i utillatges de la màquina. Si la vostra màquina té altres valors, editeu una còpia del fitxer de la màquina: vegeu [Tipus de màquina](@/guide/check-and-post/machines.md).

## Model, peça en brut i zero peça

1. **Importeu el model.** Trieu **File** > **Import model…** i seleccioneu `examples/models/first-continuous-4axis-part.obj`. Un fitxer OBJ no té unitat i CamCraft en llegeix els números com a mil·límetres. L'eix del model és l'eix X. L'extrem lliure és a X 0 i l'eix passa per Y 0, Z 0.
2. **Definiu la peça en brut.** Obriu el menú del grup **Setup** (feu clic al seu nom, sota els botons) i trieu {{ <icon name="tree-stock" /> }} **Stock**. Trieu **Box** i **Fixed size**. Escriviu **Length (X)** 2, **Width (Y)** 0.75 i **Height (Z)** 0.75, i després, sota **Position and rotation**, **X center** -1, **Y center** 0 i **Z bottom** -0.375. Cada valor s'aplica quan sortiu del seu camp. La caixa representa les 2 in de barra que queden fora de les grapes. Una peça en brut Cylinder sempre va al llarg de Z, de manera que no pot ser una barra al llarg de X.
3. **Comproveu el decalatge d'origen.** Feu clic a {{ <icon name="tree-wcs" /> }} **Origin**. Deixeu **X origin**, **Y origin** i **Z origin** a 0.

No heu d'indicar a CamCraft on és l'eix rotatiu. Una operació rotativa determina per ajust l'eix de revolució a partir del model, i aquest eix ha de coincidir amb la línia de l'eix A de la màquina. Després el postprocessador gira cada punt al voltant del decalatge d'origen. Per tant, G54 Y0 i Z0 han de ser sobre la línia al voltant de la qual gira la taula. A la màquina:

- Fixeu G54 X0 a la cara de l'extrem lliure de la barra.
- Trobeu la línia central d'A en Y: palpeu amb un rellotge comparador els dos costats d'una barra rodona al plat i preneu el punt mitjà. Poseu-hi G54 Y0.
- Trobeu la línia central d'A en Z: toqueu la part superior de la barra i resteu-ne el radi, 0.375 in. Poseu-hi G54 Z0. Z0 és el centre de la barra, no la seva part superior.
- Comproveu-ho: gireu A 180 graus i torneu a palpar la barra amb el comparador. Si les dues lectures són diferents, la barra no gira centrada al plat, i la meitat de la diferència és l'error de la vostra línia central.
- Poseu A a 0 on vulgueu. Aquest treball no té cap element que necessiti un angle concret, però el primer moviment d'A del programa és absolut.

## L'eina

Feu servir una fresa de mitja bola de 1/8 in. La punta arrodonida segueix els punts de contacte radials de la passada. Rotary Parallel també calcula trajectòries amb una fresa cilíndrica plana o amb una eina tòrica, però un programa així encara no es pot passar pel postprocessador: el material en brut que deixa no es mesura. Per a una peça que vulgueu tallar, feu servir l'eina de mitja bola.

Feu clic a {{ <icon name="tools" /> }} **Tools**, després a **New...** i a **New tool…**. Poseu **Type** a **Ball nose** i escriviu aquests valors:

| Camp | T1 |
|---|---|
| **Name** | BN 1/8 |
| **Diameter** | 0.125 |
| **Flute length** | 0.625 |
| **Shank diameter** | 0.125 |
| **Spindle rpm** | 8000 |
| Avanç (in/min) | 8 |

Trieu **Add tool**. La velocitat de gir i els avanços d'aquest projecte són els números de l'exemple. No són una recomanació per a la vostra màquina, eina o material.

La part amb canals és més llarga que el radi de la barra, 0.375 in, perquè l'eina baixa per la cara de l'extrem lliure fins a la línia central d'A. Vegeu [Comproveu-ho](#check-it).

## L'operació

Afegiu una operació {{ <icon name="op-rotary-parallel" /> }} **Rotary Parallel** des del grup **Multi-axis** de la cinta. Poseu-ne **Tool** a `BN 1/8`, la fresa de mitja bola, i **Source** al model, `first-continuous-4axis-part`. Feu clic a **Rename**, escriviu `Journal` i trieu **Apply name**. Després definiu aquests valors:

| Pestanya | Paràmetre | Valor |
|---|---|---|
| **Heights** | **Clearance Z** | **From** Fixed value, **Offset** 0.875 |
| **Heights** | **Top Z** | **From** Fixed value, **Offset** 0.375 |
| **Heights** | **Bottom Z** | **From** Fixed value, **Offset** -0.375 |
| **Passes** | **Stepover** | 0.1 (desactiveu **Auto**) |
| **Passes** | **Tool lead angle** | 0 |
| **Passes** | **Side tilt angle** | 0 |
| **Passes** | **Max tilt** | 60 |
| **Passes** | **Cusp height** | 0.02 |
| **Feeds** | **Feed** | 8 |
| **Feeds** | **Plunge feed** | 2 |
| **Feeds** | **Climb milling** | activat |

Feu clic a {{ <icon name="act-generate" /> }} **Generate**.

Aquests punts expliquen els números:

- **L'altura de seguretat és un radi.** Rotary Parallel llegeix **Clearance Z** com una distància des de l'eix de la barra. 0.875 in queda 1/2 in enfora de la superfície exterior de la barra. L'eina surt fins a aquest radi abans que A giri entre dues passades.
- **Els valors superior i inferior abasten tota la barra.** **Bottom Z** és el punt més baix on l'eina toca la barra tal com està col·locada. A -0.375 les passades fan tota la volta a la barra. Un valor de Bottom Z per sobre de l'eix limita el tall a l'arc superior de la barra.
- **La tolerància i l'amplada de tall són grolleres.** Mantenen el programa curt (2871 línies) per a una primera execució. No donen una bona superfície.

Aquests punts distingeixen les altres operacions contínues:

- **Rotary Contour** fa talls en forma d'anell al voltant d'una barra dreta sobre el seu eix. Rebutja una barra col·locada al llarg de X i remet a Rotary Parallel.
- **Rotary Offset** fa el desbast en anells al voltant de la barra. Cada nivell amb tall requereix dos girs d'A. El fitxer de màquina subministrat ara permet valors d'A continus, de manera que l'antic rebuig per la cursa -360..360 ja no s'aplica. Aquesta guia fa servir Rotary Parallel per a la passada d'acabat. Aquí no queda establerta cap execució de Rotary Offset en màquina.
- Cap operació embolcalla un dibuix (text o un patró de ranures) al voltant d'un cilindre. Vegeu [4 eixos continus](@/guide/multi-axis/continuous-4-axis.md).

<a id="check-it"></a>

## Comproveu-ho

Feu clic a {{ <icon name="act-show-paths" /> }} **Paths** i mireu la trajectòria de l'eina. La imatge següent mostra cada moviment del programa generat pel postprocessador, amb X al llarg de la barra i l'angle A cap amunt a la pàgina.

![Cada moviment del programa, desenrotllat: passades d'avanç que van al llarg de la barra amb un angle A, giren A a través de la cara de l'extrem lliure i tornen amb un altre angle, amb moviments ràpids a l'extrem del costat del plat.](../../../guide-pictures/first-continuous-4axis-paths.svg)

Els moviments d'avanç fan passades al llarg de la barra. Una passada va al llarg de la barra amb un angle A. A l'extrem lliure sobrepassa el final del model, gira A a través de la cara extrema i torna amb un altre angle. A l'extrem del costat del plat l'eina s'atura a X-1.25, surt fins al radi de seguretat, hi gira A amb moviments ràpids en passos petits i torna a entrar.

**La cara de l'extrem lliure.** A l'extrem lliure les passades van 1/16 in (el radi de l'eina) més enllà del model, i allà l'eina baixa per la cara extrema fins a la línia central d'A: el programa té moviments d'avanç a X0.0625 amb Z per sota de 0. Això és en buit, perquè la peça en brut s'acaba a X0.

<a id="the-chuck-side-end-face"></a>

### La cara extrema del costat del plat

A l'extrem del plat, la peça en brut continua 3/4 in més enllà del model, fins a dins de les grapes. Una passada que baixés per aquella cara d'extrem faria una ranura de 1/8 in d'amplada des de la superfície exterior de la barra fins al seu centre, i la peça es desprendria de la barra. Rotary Parallel llegeix la peça en brut i deixa aquella cara d'extrem. El programa no té cap moviment d'avanç més enllà de X-1.25, i a X-1.25 l'eina es manté al radi del model. L'operació ho indica en una nota, en mil·límetres:

```text
Rotary Parallel: the stock goes on 19.050 mm past the end of the model at (-31.750, 0.000, 0.000) - that end face is left, and the tool stops at its plane
```

La regla és aquesta. Quan la peça en brut continua més enllà d'un extrem del model més d'un diàmetre d'eina, el centre de la bola no passa d'aquell extrem del model. La meitat de la bola sí que en passa, i allà no talla més endins que la superfície del model. Quan la peça en brut acaba on acaba el model, o continua un diàmetre d'eina o menys, la cara d'extrem es talla fins a la línia central, com a l'extrem lliure.

L'operació té una segona nota. Diu que les passades fan tota la volta a la barra, de manera que la màquina ha de fer girar la peça una volta completa d'A:

```text
Rotary Parallel: the passes go all the way round the bar - the machine must turn the part on a rotary axis through the whole turn; set Bottom above the axis to cut only the upper arc
```

CamCraft només coneix la peça en brut que definiu. Feu la peça en brut tan llarga com la barra que surt de les grapes. Si la peça en brut acaba on acaba el model, CamCraft hi llegeix buit i el programa fa un tall passant a la barra.

Quan executeu el postprocessador, CamCraft també fa aquestes comprovacions:

- **La comprovació de màquina.** Si un fitxer de descripció de la màquina indica un recorregut d'A, cada angle d'A ha de ser dins d'aquest recorregut. El fitxer subministrat i aquest exemple no indiquen cap recorregut d'A, de manera que aquesta comprovació no aporta cap límit de posició d'A.
- **La comprovació radial.** Quan es genera l'operació, la fresa es comprova contra el model per detectar talls no desitjats dins de la peça.

La visualització de la peça en brut pot mostrar l'eliminació de material mentre la peça gira. El veredicte sobre la peça en brut no avalua un programa rotatiu. Una imatge de {{ <icon name="act-simulate" /> }} **Simulate** no és una comprovació de talls no desitjats dins de la peça. **Deviate** i el resultat del postprocessador informen que la peça en brut no s'ha avaluat. El resultat del postprocessador comença així:

```text
stock sim did not judge this program: Journal: a rotary program turns the part under a posed tool
```

Això és una indicació que la peça en brut no s'ha avaluat. No és un aprovat. El postprocessador genera igualment el programa. Vegeu [Comprovacions](@/guide/multi-axis/checks.md).

## Passeu el programa pel postprocessador

Feu clic a {{ <icon name="act-post" /> }} **Post** i deseu `first-continuous-4axis-part.nc`. El programa comença com ho fa un programa indexat: Z va a la part superior del recorregut, i A va al seu primer angle en una línia pròpia.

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

Després del primer moviment d'A, Z és la distància des de la línia central d'A. La primera passada és a Z0.3399, el radi del model. Un moviment que no gira A és un moviment `G94` ordinari: la seva paraula F són polzades per minut.

### Un moviment que gira A amb X, Y i Z: G93

```gcode
G0 X-1.0892 Y0 Z0.875 A8.196
G1 X-1.0892 Y0 Z0.3399 F2
G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347
G1 X0.0067 Y0 Z0.3395 A7.751 F812.641
G1 X0.0128 Y0 Z0.3388 A7.038 F504.908
```

El postprocessador escriu `G93` al primer moviment d'avanç que gira A juntament amb X, Y o Z. `G93` és l'avanç en temps invers: la paraula F no és una velocitat. És 1 dividit pel temps del moviment en minuts, i cada línia `G93` té la seva pròpia paraula F.

- `F7.347` és 1/7.347 de minut, uns 8.2 segons, per a un moviment de 1.089 in. Això és l'avanç de 8 in/min de l'operació.
- Un moviment curt té una paraula F gran. `F812.641` és un moviment de 0.07 segons. Una paraula F gran en `G93` no és una velocitat alta.

El postprocessador fa servir `G93` a causa del que va fer el simulador PathPilot amb l'altre mode. En `G94`, `G1 X4 A180 F20` va trigar 12 segons: el control numèric va aplicar F només a la distància X, Y, Z, i A es va moure durant el mateix temps (lectura 2 del Hub). Aleshores, un moviment amb una distància X, Y, Z petita i un gir d'A gran faria anar A tan de pressa com ho permetés la distància curta. Amb `G93`, el postprocessador indica el temps de cada moviment. El simulador va acceptar `G93` i va executar `G93 G1 X4 A180 F5` en 12 segons, que és 1/5 de minut (lectura 3 del Hub).

### El límit de velocitat d'A, i un moviment que només gira A

El postprocessador dona a cada moviment el més llarg de dos temps: el temps que triga l'eina a recórrer la seva trajectòria amb l'avanç de l'operació, i el temps que triga A a girar a la velocitat d'A del fitxer de descripció de la màquina. La cota de la longitud de la trajectòria inclou el recorregut corbat respecte de la peça entre les paraules XYZ i A arrodonides. L'arrodoniment fa que un moviment sigui més lent, no més ràpid.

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

- Aquests moviments són a la cara de l'extrem lliure, on la trajectòria és curta i el gir d'A és gran. La velocitat d'A determina el temps: d'A186.086 a A183.75 hi ha 2.336 graus, i 2.336 x 154.109 són 360 graus per minut.
- `G94` és en una línia pròpia abans d'un moviment que no és un avanç `G93`.
- `G1 A182.334 F360` només gira A. Es manté en `G94`, i la seva paraula F són graus per minut: al simulador, `G1 A180 F360` va trigar 30 segons (lectura 4 del Hub).
- `G93` és al moviment següent que gira A amb X, Y o Z.

### A continua comptant

El mateix fragment passa pels 180 graus: A182.334, A180, A178.582. El postprocessador no escriu A-177.666 per a l'angle anterior a 180. Al simulador, des d'A350, el moviment `G1 A10 F360` va fer girar A enrere 340 graus i es va aturar a 10 (lectura 1 del Hub): PathPilot llegeix A com un simple nombre de graus. No torna a començar a 360 i no agafa el camí curt. Per tant, cada paraula A és l'angle més proper a l'anterior, i el compte continua més enllà de 180 i més enllà de 360.

![La paraula A de cada línia del programa: es manté entre -85.741 i 265.687 graus; l'escala del gràfic no és un límit de la màquina, i les línies en G93 estan marcades a sota.](../../../guide-pictures/first-continuous-4axis-a-count.svg)

En aquest programa, A es manté entre -85.741 i 265.687 graus. Un programa que gira més enllà d'un límit d'un fitxer de descripció de la màquina personalitzat es rebutja. El fitxer subministrat no té aquest límit d'A. El postprocessador no escriu cap desenrotllament d'A dins d'una operació.

### El final de l'operació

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

`G94` torna abans de l'últim moviment ràpid, de manera que cap operació no acaba en `G93`. El programa acaba amb Z a la part superior del recorregut i A en el seu últim angle, 265.686. L'operació següent d'un programa més llarg aixeca Z i indica el seu propi primer angle A entre -180 i 180.

<a id="what-the-post-refuses"></a>

## Què rebutja el postprocessador

`tormach.cps` rebutja aquests casos, anomenant cadascun al missatge, i no escriu cap fitxer:

| Cas | El rebuig conté |
|---|---|
| A canvia dins d'una operació, però el fitxer de màquina no indica cap velocitat per a A | `simultaneous 4-axis motion` ... `states no A feed rate` |
| A gira més enllà del recorregut d'A indicat en un fitxer de descripció de la màquina personalitzat | `A counts on through 360 (PathPilot does not roll A over)` |
| Un arc, un cicle fix o un moviment de palpador que faria girar A | `the post writes a turning A on straight G0 / G1 moves only` |
| Un moviment que gira A des d'un punt d'inici que el postprocessador no coneix | `its path and time cannot be judged` |
| Un moviment que gira A i que no es pot dividir prou finament perquè es mantingui sobre la seva trajectòria | `still bows` |
| Una inclinació que un eix A al voltant de X no pot fer (una inclinació en B o C) | `the A axis about X cannot reach it` |

La penúltima fila tracta de la trajectòria entre dos punts. La màquina mou X, Y i Z en línia recta mentre A gira, de manera que l'eina no travessa la peça en línia recta. El postprocessador divideix cada moviment d'aquest tipus en moviments més curts fins que l'error és inferior a 0.0002 in. Per això el programa té moltes línies `G93` curtes.

Un rebuig no és un error del vostre projecte. Indica que el postprocessador no pot escriure un programa segur per a aquest cas. Vegeu [Com llegir un rebuig](@/guide/reference/refusals.md).

## Proveu-ho al simulador PathPilot

Executeu el programa en un simulador PathPilot abans de fer-ho a la màquina. El PathPilot HUB de Tormach té un simulador 770MX.

1. Inicieu un simulador 770MX. A la configuració de PathPilot, activeu el 4t eix. Els quatre moviments de prova es van executar amb PathPilot v2.14.4 i el tipus de 4t eix `4" 4th Axis`. Els documents del microARC 4 de Tormach donen els passos per a la màquina.
2. Introduïu T1 a la taula d'eines, amb una longitud.
3. Definiu G54 de manera que el programa tingui espai: Z0 és la línia central d'A, i l'eina va des de Z0.875 fins a una mica per sota de Z0.
4. Carregueu `first-continuous-4axis-part.nc` i executeu-lo.

Comproveu aquests punts. Per comunicar un resultat, obriu una incidència nova amb les versions de CamCraft i de PathPilot, el programa utilitzat i el que heu observat:

- El programa es carrega sense cap error en una línia `G93` o `G94`, i s'executa fins a `M30`.
- A la línia 2686, la posició d'A és 180. A les línies anteriors, A és 183.75 i 182.334. A les línies següents baixa a 178.582 i 176.25. No passa per 0.
- La posició d'A es manté entre -85.741 i 265.687.
- La línia 255, `G93 G1 X-0.0005 Y0 Z0.3399 A8.194 F7.347`, triga uns 8 segons.
- Després del programa, el control numèric està en `G94`.

## A la màquina: bloc a bloc, i després un tall en buit

El simulador no mostra el vostre plat, la longitud de la vostra eina ni el sentit en què gira la vostra taula. Definiu el decalatge d'origen amb la barra al plat, com s'ha indicat més amunt. Després traieu la barra i feu aquests passos en ordre.

1. **Comproveu el sentit d'A.** Poseu una barra o un punter al plat només per a aquest pas. En MDI, amb l'eina ben apartada, executeu `G0 A90` des d'A0. El costat que teníeu al davant (el frontal) ha de quedar a dalt. Si el que puja és el costat del darrere, atureu-vos: el sentit està invertit per a aquest postprocessador. No executeu el programa.
2. **Buideu el plat.** El programa va fins a X-1.25, i les grapes són a X-2. Assegureu-vos que, en aquesta X i amb l'eina al radi de la barra, la femella de la pinça no toqui el cos del plat ni les grapes.
3. **Conegueu la vostra posició G30.** El canvi d'eina va a la posició G30 desada, i l'eix A pot girar allà. Mantingueu la Z de la G30 desada a la part superior de la cursa.
4. **Executeu l'inici bloc a bloc.** Poseu baixos els overrides de l'avanç i de l'avanç ràpid. Avanceu línia per línia fins a la primera línia `G93` (línia 255). Vigileu que `G53 G0 Z0` aixequi la Z abans de `G0 A44.604`, i que cada avanç ràpid entre dues passades sigui a Z0.875.
5. **Feu tot el programa en buit.** Mantingueu el plat buit i els overrides baixos, amb una mà a l'aturada d'avanç (feed hold). Vigileu que la posició A passi per 180 a prop de la línia 2686 sense cap salt.
6. **Feu el tall només després d'una bona prova en buit.** Si algun dels passos anteriors no ha anat tal com es descriu, atureu-vos: no poseu cap barra al plat per a aquest programa.

Si cada pas va tal com es descriu, la vostra màquina llegeix l'A contínua, `G93` i `G94` tal com els escriu el postprocessador. Anoteu la versió de PathPilot i el resultat en una incidència nova, amb la versió de CamCraft i el programa utilitzat.

## Abans de tallar la barra

El programa deixa la cara extrema del costat del plat, de manera que no fa cap tall passant a la barra. Encara no s'ha tallat a la màquina cap programa continu complet. Aquests punts queden a càrrec vostre:

- La peça en brut del projecte ha de ser la barra que hi ha al plat: 3/4 in de diàmetre, 2 in fora de les grapes, amb l'extrem lliure a G54 X0. Amb una barra més llarga o més gruixuda, canvieu la peça en brut i torneu a generar.
- La passada treu 0.035 in del radi de la barra en un sol tall. Una passada que comença a X-1.25 comença amb una penetració a la capa exterior de la barra.
- La velocitat de gir i els avanços són els números de l'exemple. No són una recomanació.
- Feu el primer tall amb els overrides baixos i una mà a l'aturada d'avanç (feed hold).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-continuous-4axis-part.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-continuous-4axis-part.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
