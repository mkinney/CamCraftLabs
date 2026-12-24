+++
title = "4 eixos continus: operacions rotatives"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided: acabat i desbast en un eix rotatiu."
weight = 3
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

En el mecanitzat continu de 4 eixos, l'eix rotatiu gira mentre l'eina talla. A CamCraft, això inclou cinc operacions **Rotary**: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow i Rotary Guided. Les tres primeres mecanitzen una forma de revolució, com ara un arbre o una peça en brut de lleva. Rotary Flow mecanitza la banda entre les cadenes guia seleccionades; Rotary Guided fa passades al llarg de la peça, dirigides per les cadenes guia seleccionades. Els seus paràmetres, valors per defecte i rebuigs són a la referència [Operacions de més de tres eixos](@/guide/multi-axis/operations-multiaxis.md); aquesta pàgina tracta el que la referència no cobreix: com es relaciona l'eix amb la màquina, l'avanç, els postprocessadors i un exemple resolt.

## Com es determina l'eix

A la pestanya Passes (passades), **Rotation axis** declara la direcció de l'eix de l'operació. Sense un eix d'operació, CamCraft fa servir la línia rotativa de la màquina muntada que passa pel decalatge d'origen. Si no se'n declara cap dels dos, ajusta l'eix a partir de la malla. El model ha de concordar amb l'eix resolt. Una discrepància es rebutja amb un missatge que l'anomena.

Situeu el decalatge d'origen sobre la línia de centre rotativa. En una taula A al voltant de X, l'eix va al llarg de X. La lletra que escriu el postprocessador prové de la màquina muntada: A a la Doosan DNM, el microARC 4 o l'HRT210, i C a `millturn.mch`. La comprovació de màquina en executar el postprocessador continua avaluant l'abast i el recorregut.

## Avanç en un moviment rotatiu

`tormach.cps` fa servir l'avanç de temps invers (`G93`) per als moviments simultanis d'A al voltant de X. El temps del moviment és el més llarg de dos: el temps que necessita l'eina per recórrer la trajectòria que escriu el postprocessador a l'avanç de l'operació, i el temps que necessita A per girar a la velocitat que declara el fitxer de màquina. Un moviment que només gira A es manté en `G94` amb F en graus per minut. `G94` torna abans de cada moviment que no sigui un avanç `G93` i al final de la secció. El fitxer de màquina ha de declarar la velocitat d'A (`max_normal_speed`); si no, el postprocessador ho rebutja. [El vostre primer programa continu de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md) llegeix un programa d'aquest tipus línia per línia.

`haas.cps` fa servir la mateixa regla de temps per a una A al voltant de X, amb tres diferències que provenen dels manuals de Haas. Un moviment que només gira A també és un moviment `G93`: en `G94`, el control converteix F en una velocitat d'A mitjançant Setting 34 (el diàmetre de la peça), que el postprocessador no pot veure. Un moviment ràpid que gira A és un `G93 G1` a l'avanç lineal més ràpid que declara la màquina, no un `G0`: en avanç ràpid, els eixos Haas arriben en moments diferents. La paraula F és com a màxim 45000, la F `G93` més gran que permet el manual del Haas NGC. Amb l'opció **Use rotary brake codes**, M11 va abans del primer moviment `G93` i M10 després del `G94`.

Els altres postprocessadors inclosos escriuen una paraula F simple, sense conversió a temps invers ni a graus per minut, en un moviment de gir. Quan el fitxer de descripció de la màquina indica la velocitat d'un eix rotatiu, la comprovació de la màquina avalua el moviment respecte d'aquesta velocitat, i `fanuc-lathe.cps` rebutja un moviment ràpid de l'eix C quan la màquina no indica cap velocitat per a C. Amb aquests postprocessadors, un control que exigeixi avanç en temps invers per als moviments simultanis no pot fer servir el programa postprocessat tal com està.

## Postprocessadors per a moviments rotatius continus

Els postprocessadors amb sortida TCP escriuen un eix rotatiu que canvia mentre es talla: `fanuc.cps` i `doosan-dnm.cps`. `tormach.cps` escriu un A al voltant d'X que canvia dins d'una operació sense TCP: transforma ell mateix cada punt al sistema de coordenades de la taula, continua comptant A més enllà de 360 (PathPilot no torna A a zero) i escriu els moviments que fan girar A en temps invers (`G93`), limitats per l'avanç i per la velocitat d'A que indica la màquina. `haas.cps` també postprocessa moviments continus d'A al voltant d'X sense TCP, amb les regles d'avanç anteriors. Els postprocessadors que no admeten aquest mode el rebutgen. Vegeu [Màquines, cinemàtica i TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

Les operacions rotatives fan una comprovació de camp radial: la banda de la fresa respecte de la superfície ajustada, el material en brut i la peça, per detectar talls no desitjats dins de la peça. Si una malla importada és més grollera del que s'havia promès, l'excés es descompta del marge admès en la comprovació, i més enllà d'això l'operació es rebutja. El material en brut és el sòlid de material en brut de l'estacada.

## Les cares dels extrems i el plat

Rotary Parallel fa l'acabat de tot el model, i això inclou les seves dues cares dels extrems, fins a l'eix. Una barra en un eix rotatiu se subjecta per un extrem. Si el model acaba on la barra continua cap a dins del plat, una passada en aquesta cara de l'extrem és un tall passant a la barra. Per això Rotary Parallel llegeix el material en brut. Quan el material en brut continua més enllà d'un extrem del model en més d'un diàmetre de l'eina, el centre de la bola no passa més enllà d'aquest extrem: la cara de l'extrem es deixa sense mecanitzar, i una nota a l'operació indica quin extrem és. Quan el material en brut acaba amb el model, o continua en un diàmetre de l'eina o menys, la cara de l'extrem es talla fins a l'eix. Feu el material en brut tan llarg com la barra real, perquè CamCraft vegi el material que hi ha, i proveu el programa amb un tall en buit. Cap paràmetre no canvia aquesta regla.

Rotary Offset fa dues voltes de l'eix rotatiu per cada nivell que talla. El fitxer microARC 4 inclòs no indica cap límit de recorregut d'A i permet un comptatge continu d'A. L'antic rebuig pel recorregut -360..360 ja no s'aplica. Un fitxer de màquina personalitzat pot indicar el recorregut d'A; el postprocessador rebutja un comptatge que superi aquest límit. Això no verifica la configuració del control, els cables ni els utillatges d'una màquina real.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Un eix rotatiu al costat dret de la taula

Les guies pas a pas ([indexada](@/guide/getting-started/first-4axis-part.md) i [contínua](@/guide/getting-started/first-continuous-4axis-part.md)) posen el plat a l'extrem -X: X0 és a la cara de l'extrem lliure de la barra i la barra s'estén cap a -X. Un microARC 4 també pot anar al costat dret de la taula. Llavors el plat és a l'extrem +X i la barra s'estén cap a +X des d'X0. Què canvia:

1. **Fitxer de màquina.** El signe del vector rotatiu `axis` és el sentit de direcció d'A (`assets/machines/AGENTS.md`). Al costat dret la unitat està capgirada d'extrem a extrem, de manera que un A positiu gira la peça en sentit contrari al voltant del +X de la màquina. Munteu **Tormach 770MX + microARC 4 (right side)** (`tormach-770mx-microarc4-right.mch`). És el fitxer del costat esquerre `tormach-770mx-microarc4.mch` amb `"axis": [-1.0, 0.0, 0.0]` a la peça `arc4`. El postprocessador Tormach nega les seves paraules A per a aquest fitxer: una inclinació de 90 graus surt postprocessada com a `G0 A-90` (fixat per `a_reversed_a_vector_posts_the_angle_negated` a `crates/app/tests/tormach_fourth_axis.rs`). No decidiu només pel costat de la taula: decidiu amb la comprovació en MDI que hi ha més avall.
2. **Orientació de la peça.** Poseu la cara de l'extrem lliure de la barra a G54 X0 i l'extrem del costat del plat a +X. Y0 i Z0 es mantenen a la línia central d'A com abans. Col·loqueu el model i el material en brut de manera que la barra s'estengui cap a +X des d'X0, tal com està a la màquina. Rotary Parallel deixa sense mecanitzar la cara del model de l'extrem del costat del plat, ara l'extrem +X, quan el material en brut continua més enllà en més d'un diàmetre de l'eina; la nota a l'operació indica quin extrem és. Feu el material en brut tan llarg com la barra real.
3. **Comproveu el sentit d'A a la màquina.** En MDI, amb l'eina ben apartada, executeu `G0 A90` des d'A0. Si el costat que mira cap a la part davantera de la màquina (-Y) puja a dalt, feu servir `tormach-770mx-microarc4.mch`. Si puja la part del darrere (+Y), feu servir el fitxer del costat dret. Torneu a postprocessar després d'un canvi. No executeu el programa abans que aquesta comprovació sigui correcta.

**Què genera el postprocessador.** La peça de la [guia pas a pas indexada](@/guide/getting-started/first-4axis-part.md), capgirada d'extrem a extrem cap al costat dret amb el fitxer del costat dret, postprocessa el programa del costat esquerre amb el signe de cada paraula X, Y, I i J canviat. Les paraules Z no canvien. Les paraules A del costat esquerre són `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. Al costat dret són les mateixes, però la cara de sota la barra surt postprocessada com a `G0 A-180`. És la mateixa posició que A180, però des d'A90 l'eix rotatiu gira 270 graus en sentit contrari, no 90 graus. Z és a `G53 G0 Z0` abans de cada gir a un angle fix. La prova `the_first_4axis_part_on_the_right_side_posts_the_turned_program` (`crates/app/tests/first_4axis_part_right_side.rs`) ho fixa.

Aquesta pàgina encara no té cap lectura de simulador per a un programa del costat dret, ni cap per a un paràmetre de PathPilot que també inverteixi A. Si activeu un paràmetre així al control, A s'inverteix dues vegades (una al postprocessador i una al control); per tant, feu servir només una de les dues coses, i proveu-ho amb la comprovació en MDI anterior i un tall en buit.

## Recepta: acabat d'un arbre en una taula A

1. Munteu la màquina Doosan DNM o microARC 4, i el seu postprocessador.
2. Importeu l'arbre amb el seu eix al llarg d'X, i poseu el decalatge d'origen a la línia central de l'eix rotatiu.
3. Afegiu **Rotary Offset** per al desbast: definiu el **Stepdown** radial i les estacions superior i inferior.
4. Afegiu **Rotary Parallel** amb l'eina de bola, alçada de cresta 0.05, inclinació d'avanç i inclinació lateral a zero.
5. Executeu totes dues operacions i llegiu els rebuigs, si n'hi ha. Postprocesseu amb el postprocessador Doosan.

Per fer el desbast amb les mateixes passades que fan l'acabat de la peça, definiu un **Stepdown (radial)** a la pestanya Passes d'un Rotary Parallel en lloc de Rotary Offset, amb un **Stock to leave** per a l'acabat. Llavors talla les passades per nivells, des del radi exterior del material en brut fins al sobregruix, i omet els moviments que només tallarien aire. Feu l'acabat amb un segon Rotary Parallel sense profunditat de passada. Vegeu [Profunditat de passada a Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Trieu **Rotary Flow** al grup **Multi-axis** de l'aplicació d'escriptori, o creeu una operació `rotary_flow` a través de MCP. Feu servir una eina de punta esfèrica i seleccioneu cadenes guia al model. Dues cadenes delimiten una banda; tres o més mecanitzen bandes successives. Una sola cadena helicoïdal pot definir una volta completa. L'operació comprova la bola escombrada respecte de la peça. Els seus controls d'eix, paràmetres i rebuigs són a la [referència de Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#rotary-flow).

Per fer el desbast d'una peça que no és rodona (un oval, una peça lobulada, un àlep) a partir d'una barra com a material en brut, definiu un **Stepdown (radial)** a la pestanya Passes. L'operació talla llavors el mateix patró per nivells, cadascun mantingut una profunditat de passada per dins del nivell superior, des del radi exterior del material en brut fins al sobregruix, i omet els moviments que només tallarien aire. Una banda que no cobreix tot el material en brut deixa una paret al costat, amb la qual pot xocar el mànec en un nivell profund: la verificació bloqueja llavors el postprocessador. Després, feu l'acabat amb un segon Rotary Flow sense profunditat de passada. Vegeu [Profunditat de passada a Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Trieu **Rotary Guided** al grup **Multi-axis** de l'aplicació d'escriptori, al costat de Rotary Flow, o creeu una operació `rotary_guided` a través de MCP. Feu servir una eina de punta esfèrica i seleccioneu una o més cadenes guia al model, com ara una aresta d'un canal d'una barra torçada. Cada passada recorre la longitud de la peça en un sol sentit, corbada com les guies: les guies dirigeixen les passades i no delimiten l'àrea. Les passades cobreixen la peça tot al voltant; una **Axial window** a la pestanya Passes les limita al llarg de l'eix.

Una recepta completa per a una barra la torsió de la qual canvia de sentit:

1. Munteu la barra a l'eix A com per a Rotary Parallel, amb un material en brut rodó que la cobreixi.
2. Afegiu **Rotary Guided** amb una eina de bola (per exemple, una bola de 6 mm).
3. A la pestanya Geometry, seleccioneu les cadenes d'arestes d'un canal: arestes que recorren la barra en la direcció de les passades, no els bucles dels extrems (d'aquests se n'ocupa Rotary Flow). Ctrl+clic afegeix cada tros de l'aresta del canal, i les etiquetes mostren **Guide 1**. Seleccioneu una segona cadena per a **Guide 2** allà on la primera no arribi al llarg de l'eix; les guies que se superposen al llarg de l'eix s'han de torçar de la mateixa manera, o l'operació les rebutja indicant-ne el nom.
4. Definiu **Cusp height** (o un **Stepover** indicat) i, per mecanitzar una part de la longitud, la **Axial window**.
5. Genereu. Les notes diuen on canvia el sentit de la torsió; allà l'eix A inverteix el gir. Feu servir el postprocessador Tormach PathPilot: és el postprocessador que fixen el programa de referència d'aquest tipus i el cas del catàleg.

Per fer el desbast de la barra amb les mateixes passades abans de l'acabat, definiu una **Stepdown (radial)** a la pestanya Passes d'un primer Rotary Guided, amb un **Stock to leave** per a l'acabat. Talla les passades per nivells, cadascun mantingut una profunditat de passada per dins del nivell superior, des del radi exterior del material en brut cap avall, i omet les zones en buit. Necessita el material en brut de l'estacada i una eina de punta esfèrica que talli pel centre. Després feu l'acabat amb un segon Rotary Guided sense profunditat de passada. Vegeu [Profunditat de passada a Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

Un bucle d'extrem o una altra guia que recula al llarg de l'eix, dues guies que no concorden en una mateixa posició, una eina plana i un angle d'avanç o una inclinació lateral indicats es rebutgen, i el missatge els anomena. Els paràmetres i la llista completa són a la [referència de Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#rotary-guided).

## No implementat

- Embolicar un dibuix 2D (text gravat o un patró) al voltant d'un cilindre. Engrave i Trace tallen en plans; cap operació no desenrotlla un dibuix sobre un eix rotatiu.
- Avanç en temps invers per a configuracions rotatives arbitràries. Els modes continus de Tormach i Haas cobreixen una taula A al voltant de X.
- Un paràmetre per a un límit axial de Rotary Parallel. Només el material en brut decideix quina cara extrema queda.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
