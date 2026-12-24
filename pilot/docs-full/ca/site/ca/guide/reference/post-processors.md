+++
title = "API del postprocessador"
description = "El manifest .cps, els hooks, els registres, les funcions auxiliars i el flux de depuració."
weight = 8
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/post-processors.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Un postprocessador de CamCraft és un fitxer JavaScript senzill amb l'extensió `.cps`. El motor l'avalua una vegada i després crida els seus hooks per a cada registre d'entrada. No hi ha importacions, crides al sistema de fitxers ni connexions amb el control numèric. Feu servir aquesta referència per inspeccionar un postprocessador carregat amb **Load post (.cps)**.

Aquesta pàgina descriu el format propi de CamCraft. Les seves fonts són `assets/posts/AGENTS.md`, `docs/CNC-INTERMEDIATE.md` i `crates/post/src/post/`. El codi defineix el comportament actual.

## Manifest

Establiu els valors del manifest al nivell superior, abans dels hooks. Els indicadors booleans de capacitat han de ser `true`. Establiu-lo només després que el postprocessador implementi i provi aquest comportament. Una declaració no implementa la compatibilitat amb el control numèric.

| Propietat | Valor i finalitat |
|---|---|
| `description` | Nom del postprocessador llegible per a les persones, que també s'utilitza en els rebuigs. |
| `vendor` | Text de l'autor o del proveïdor. Els postprocessadors nous del projecte fan servir `"Camcraft"`. |
| `legal` | Text legal o de procedència. |
| `certificationLevel` | Metadades descriptives de compatibilitat; no certifiquen la seguretat de la màquina. |
| `minimumRevision` | Metadades descriptives de revisió; no seleccionen la semàntica del motor. |
| `extension` | Sufix de sortida, com ara `"nc"`, per als noms de fitxer que genera l'aplicació. La CLI independent fa servir el seu camí de sortida explícit. |
| `setCodePage` | Assignació de metadades de compatibilitat que fan servir els postprocessadors existents; no configura cap codificador de sortida. |
| `capabilities` | Màscara numèrica: 1 per a fresatge, 2 per a tornejat. L'aplicació la fa servir per determinar quin capçal acciona el postprocessador. |
| `serves` | Cadena de text o matriu amb el tipus de màquina: `mill`, `lathe`, `mill-turn`, `plasma`, `wire_edm`, `sinker_edm`, `waterjet`. Els integrats també tenen una identitat al registre. |
| `programUnits` | Unitats de programa admeses, normalment `"mm inch"` o `"mm"`. Una petició en polzades requereix `inch`. |
| `endUnits` | Paraules d'unitats, com ara `"G20 G21"` o `"G700 G710"`; `"note"` permet, en canvi, una nota. Obligatori per a l'opció EndUnits. |
| `coolantModes` | Llegeix `Coolant` i escriu el codi de refrigerant de la màquina seleccionat. Sense això, les peticions que no siguin de refrigerant per inundació es rebutgen. |
| `afterModes` | Implementa `AfterOperation`, incloses les aturades o els moviments a la posició de referència sol·licitats i les aturades per canvi d'estacada. |
| `liveTooling` | Implementa la feina radial amb eines motoritzades amb angles C del capçal. |
| `partInSpindle` | Escriu en una fresadora una secció de peça al capçal: el `G43 H` del material en brut, el decalatge d'origen de l'estació de la taula i `M3` o `M4`, sense canvi d'eina, i X com a radi. |
| `axisInversion` | Implementa el flux X/Y en mirall del motor, inclosos els canvis d'arcs i de compensació. També és obligatori per als capgiraments del WCS. |
| `probeAxisInversion` | Implementa el palpat verificat en eixos de màquina en mirall. |
| `threadHands` | Llegeix `SpindleDirection` i escriu el sentit de gir del capçal que cal per al sentit de la rosca. |
| `workOffsetIndex` | Rep `WorkOffset` com a número d'una numeració que comença en 1. Sense això, els decalatges d'origen 1–6 arriben com a `G54`–`G59`. |
| `workOffsetMax` | Número de decalatge d'origen més alt admès; per defecte, 6. Una declaració vàlida és un nombre enter de 1 a 1000. |
| `failOnWarning` | `true` rebutja el programa complet si el motor o l'script informen d'un avís. |
| `continuousThreading` | Implementa les penetracions amb trencament d'encenall com una sola cadena sincronitzada. El manual del control numèric ha d'admetre la sincronització entre blocs consecutius. |
| `taperThreading` | Llegeix `TaperThread` i el `Taper` de la rosca (canvi de diàmetre per unitat de longitud al llarg de la rosca) i escriu una rosca cònica amb les paraules de conicitat del control numèric (passades `G32 X Z F`, o la paraula `R` de `G76`, al postprocessador de torn Fanuc). Sense això, una rosca cònica es rebutja; mai no es postprocessa com a rosca recta. |
| `rotariesBeforeTraverse` | `true` indica que l'script gira els eixos rotatius a la posició de cada secció a la Z segura abans del primer desplaçament X/Y. La comprovació del primer desplaçament llegeix llavors la peça a la posició pròpia de l'operació. Sense això, la comprovació llegeix totes les posicions que pot deixar el programa anterior. Un script propi d'un usuari que ho declari rep una nota sobre la trajectòria. |
| `uprightReturn` | `true` indica que l'script fa la reculada fins a una alçada segura i gira els eixos rotatius a zero a l'inici de cada secció que segueix una secció inclinada, abans del seu primer desplaçament X/Y. Sense això, el motor rebutja, indicant-ne el nom, una secció que comença sense cap angle declarat després d'una secció que ha deixat un eix rotatiu fora de zero. |
| `uprightReturnModel` | El nom del model de màquina per al qual és vàlid `uprightReturn`, per a un script que escriu un eix rotatiu només en un model de màquina, per exemple `"FluidNC 4-axis"`. En qualsevol altra màquina, el motor llegeix l'script com un que no declara `uprightReturn`. Sense això, la declaració és vàlida a totes les màquines. |
| `traverseAtAxisTop` | `true` indica que l'script, a cada secció, fa la reculada de l'eix de l'eina fins a la part superior del seu recorregut, s'atura perquè l'operari comprovi l'alçada de la punta i la trajectòria X/Y, fa el primer desplaçament X/Y en aquesta posició superior i després baixa fins a l'inici programat a la columna del punt d'inici. En el moment de passar pel postprocessador, la comprovació del primer desplaçament llegeix llavors l'alçada de seguretat respecte de la part superior del material en brut i respecte dels utillatges només d'aquesta columna. Sense això, la comprovació llegeix l'alçada de seguretat respecte de cada utillatge de l'estacada. Aquesta declaració només s'accepta d'un postprocessador subministrat amb CamCraft: un script propi d'un usuari es llegeix sense ella. El postprocessador Heidenhain Klartext l'estableix. |
| `manualToolChange` | Una llista dels modes de canvi d'eina manual per als quals l'script escriu una aturada, perquè l'operari pugui comprovar cada canvi d'eina, per exemple `["manual-retract-top"]`. Els modes són els de `tooling.tool_change` de la màquina: `manual` i `manual-retract-top`. Si la màquina declara un mode manual que l'script no inclou a la llista, el motor el rebutja i n'indica el nom, juntament amb el postprocessador i la màquina, abans que s'executi cap hook. Un script que inclou un mode a la llista també pot rebutjar cada màquina en què no s'hagi comprovat la seva seqüència d'aturada, perquè la reculada i l'aturada depenen de paràmetres de la màquina. |
| `trunnionInverseKinematics` | `true` indica que l'script, com a postprocessador, genera una secció simultània de 5 eixos en una màquina AC de taula-taula sense RTCP (`controller.rtcp: false`). El motor resol cada bloc en `X Y Z A C` de màquina (B és 0) i dona a cada bloc d'avanç el seu avanç en temps invers com a `InverseTimeFeed` (min^-1, per a G93; nul en un moviment ràpid i en el primer bloc de posicionament). `FeedRate` es manté en mm/min. El motor rebutja, indicant-ne el nom, un arc, un cicle fix, la compensació de l'eina, un registre de palpat, roscatge, torxa o doll, una geometria incompleta de la taula basculant amb suport a banda i banda, i una posició resolta fora del recorregut lineal declarat. Sense això, l'script rep el flux sense canvis. |
| `trunnionDatum` | `true` indica que l'script llegeix el muntatge de la taula basculant amb suport a banda i banda de l'estacada (`PARAM TrunnionAPivot`, `TrunnionWcsOffset`, `TrunnionWorkDatum`, cadascun `X Y Z` en mm) i escriu cada bloc de la secció a partir d'aquest zero peça. Un PARAM absent conserva el valor per defecte: l'`A.pivot` del fitxer de descripció de la màquina, un decalatge de la peça igual a zero, el zero peça al centre del plat C. Sense això, el motor rebutja una secció que indiqui un dels tres i l'anomena al missatge. L'excepció és una secció simultània postprocessada pel pas de càlcul `trunnionInverseKinematics` del motor. |
| `lineEnding` | `"lf"` (per defecte) o `"crlf"`: el final de cada línia del programa. El motor el llegeix després d'`onClose`, de manera que `onOpen` el pot definir a partir d'una opció declarada. Els altres valors es rebutgen amb un missatge que els anomena. |
| `linearizeArcs` | `true` escriu cada registre d'arc com a cordes rectes mitjançant `onLinear`, per a un control sense G2/G3. La sagita de la corda és `chordTolerance` (mm, 0.01 si no s'indica). El motor llegeix tots dos després d'`onOpen`; un `chordTolerance` que no sigui un nombre positiu es rebutja amb un missatge que l'anomena. |
| `explains` | `"paren"` o `"semi"`. El postprocessador ha d'afegir `explain(...)` als seus blocs. |
| `commentMax` | Longitud màxima del comentari explicatiu, delimitadors inclosos; per defecte 60. Ha de ser un nombre enter de 8 a 255 quan Explain està activat. |
| `explainWords` | Significats opcionals del dialecte: un text, `""` per ometre un significat, o `{said: "...", takes: "S"}` per incloure una paraula de valor. |
| `explainTool` | `"station-offset"` per a les paraules d'eina de torn com ara T0101; en cas contrari, feu servir la interpretació d'eina compartida. |
| `declaredOptions` | Opcions tipades que mostra l'amfitrió i que s'accepten mitjançant la CLI, l'MCP i els scripts. Vegeu més avall. |
| `wireEdm` | Implementa les seccions de fil, inclosa la seva condició d'EDM (conjunt de paràmetres del generador). |
| `floatingTapping` | Implementa el roscatge amb mascle amb portamascles flotant quan es demana explícitament. No converteix el roscatge rígid en roscatge flotant. |
| `tapChipBreak` | Escriu les penetracions per passos d'un roscatge amb mascle amb trencament d'encenall (un cicle de mascle amb `Q` superior a zero) en un cicle que manté sincronitzats el capçal i l'avanç, o bé el rebutja i l'anomena al missatge. Sense això, un roscatge amb mascle amb trencament d'encenall es rebutja. Només el postprocessador Fanuc ho defineix: `Q` a `G84` després d'`M29 S`, amb la seva opció **Rigid tap M29 before G84** activada. |
| `fineBoring` | Implementa un cicle de mandrinat fi amb el desplaçament lateral mesurat. |
| `millSpindleReverse` | Implementa M04 per a una eina de fresatge de tall a esquerres. |
| `leftHandTapping` | Llegeix `TapHand left` i escriu un cicle de roscatge amb mascle a esquerres (G74 amb M04 al postprocessador Haas). Sense això, un mascle a esquerres es rebutja. |
| `wcsRotation` | Implementa la rotació del WCS al control. La màquina també ha d'indicar que admet la rotació de coordenades. |
| `toolChangeMacros` | Cadenes NC `{before: "...", after: "..."}` opcionals al voltant del primer canvi d'eina i de cada número d'eina diferent. Els números d'eina repetits també criden el hook. |

Definiu `workOffsetName(n)` per mostrar a la interfície d'usuari el nom que el control dona al decalatge d'origen indexat `n`. És una funció auxiliar de visualització, no un hook de moviment. Una estacada amb la peça al capçal postprocessa cada secció al decalatge d'origen de l'estació de la taula de la seva eina, no a la posició de decalatge d'origen de l'estacada. El missatge de rebuig d'un decalatge d'origen girat anomena la paraula d'aquesta estació. La simulació NC fa el mateix per a una estacada activa amb la peça al capçal: un programa que indica una paraula d'estació es rebutja amb un missatge que n'anomena els elements (la paraula, l'eina de la taula i l'estacada, i un origen proporcionat per qui fa la crida no anul·la el rebuig), i una paraula que cap estació en ús no declara es rebutja com a discrepància, amb un missatge que anomena les paraules d'estació. El postprocessador situa una secció així al meridià XZ i reflecteix en mirall una estació `+X`, cosa que el sistema de coordenades de la simulació no pot invertir. El G-code postprocessat no canvia. Un decalatge d'origen girat en una estacada amb la peça al capçal es rebutja indicant-ne el motiu: la secció de l'estació de la taula és la posició de la peça vista des de l'eina sobre la taula, i no porta cap rotació del WCS. La simulació NC també rebutja un WCS girat, perquè només mapa un WCS en esquadra (un origen i un signe d'eix, sense rotació).

Un `serves` no declarat no admet feines de plasma ni d'EDM. En altres màquines, l'aplicació també comprova si el postprocessador fa servir un dialecte de fresatge o de tornejat.

Cada entrada de `declaredOptions` té un `type` i un `default` coherent amb aquest. Els tipus són `boolean`, `integer`, `number`, `string` i `enum`. Els camps opcionals són `title`, `description`, `group`, `min` i `max`. Un enum necessita `choices` no buit: cadenes o objectes `{id, title}`. Per exemple: `declaredOptions = { pauses: {type: "boolean", default: false} };`. El postprocessador llegeix el valor resolt com a `postOptions.pauses`. Els noms d'opcions de l'amfitrió, inclosos `Units`, `Threading`, `Smoothing`, `EndUnits`, `Explain` i `BetweenSetups`, estan reservats.

## Ordre i arguments dels hooks

La inicialització carrega l'script, valida les opcions i les transformacions de coordenades admeses, i després publica `machine`, `program`, `programTools` i `postOptions`. Crida `onOpen()` una vegada. A continuació, els registres s'executen en l'ordre del flux. La taula descriu esdeveniments; no obliga a cridar cada fila. `onClose()` s'executa una vegada després de l'últim registre.

| Esdeveniment | Hooks i arguments |
|---|---|
| Inici del programa | `onOpen()` |
| `PARAM` | `onParameter(name, value)`. Després, un paràmetre `SpindleSpeed` crida `onSpindleSpeed()` sense arguments. |
| `TOOL` | `onToolChange(number, name)`, dins de les macros de canvi d'eina que hi hagi. |
| Límits de secció | `onSection()` i `onSectionEnd()`. L'etiqueta no és un argument. |
| Moviment | Primer `onCommand(name)`: `Rapid`, `Linear` o `Circular`; després `onRapid()`, `onLinear()` o `onCircular()`. Una penetració fa servir `onPlunge()` si està definit; en cas contrari, `onLinear()`. |
| Cicle | `onCommand("Drilling")`, després `onCycle()`, `onCyclePoint()`, `onDwell(seconds)` per a una parada temporitzada positiva i `onCycleEnd()`. |
| Avís | `onComment(text)`. Continua sent un avís comptat encara que el hook no emeti res. |
| Compensació | `onRadiusCompensation(side)`, on el costat és `left`, `right` o `off`. |
| Límits del cicle de rosca | `onThreadCycle()` i `onThreadCycleEnd()`. Les passades de moviment explícites continuen arribant després; un postprocessador de cicle natiu ha de filtrar aquestes passades ell mateix. |
| Manipulació de peces | `onPartLoading()`, `onPartUnloading()`, `onPartTransfer()`. |
| Petició de mesura | `onProbe()`. És independent del moviment de palpatge. |
| Moviment i resultat de palpatge | `onProbeMove()`, `onProbeRetreat()`, `onProbeGuard()`, `onProbeResult()`. |
| Capçalera de plasma i torxa | `onPlasma()`, `onTorchOn()`, `onTorchOff()`. |
| Marca | `onMark()`: una marca al punt on ha acabat l'últim registre de moviment, sota una capçalera `PLASMA` que indica `MARK<ms>`. `properties.MarkDwell` és el temps en segons. `properties.MarkHead` és `torch` o `marker`; per a `marker`, `machine.markingHead` dona `dx`, `dy` (mm), `on` i `off`, o és `null` quan el fitxer de descripció de la màquina no indica cap capçal de marcatge. El motor rebutja un `MARK` quan l'script no té `onMark`, quan cap capçalera no indica la parada temporitzada o quan la torxa està encesa. |
| Bloqueig del THC de plasma | `onThcOff()` inicia el bloqueig del control d'alçada abans del seu primer moviment. `onThcOn()` acaba el bloqueig després del seu últim moviment. Cap dels dos hooks no rep arguments. |
| Parada temporitzada de la torxa de plasma | `onTorchDwell(seconds)`: la torxa encesa es queda quieta durant `seconds` (de 0.001 a 60) al punt on ha acabat l'últim registre de moviment - la parada temporitzada de la regla de cantonades en una cantonada viva. El motor rebutja un `DWELL` quan l'script no té `onTorchDwell` o quan no hi ha cap torxa encesa. |
| Senyal de plasma amb nom | `onSignalOn()` inicia el senyal abans del seu primer moviment. `onSignalOff()` l'acaba després del seu últim moviment. Cap dels dos hooks no rep arguments; el nom és a `properties.Signal`. |
| Doll de tall per aigua | `onJetOn()` i `onJetOff()`: el doll s'obre abans del registre de moviment següent i es tanca després de l'anterior, sota la capçalera `WATERJET` de la secció. |
| Final del programa | `onClose()` |

Només un `false` literal retornat per `onCommand` filtra aquell moviment o cicle. El motor compta els registres filtrats i els mostra a la traça. Un moviment filtrat no mou la posició del motor: el registre següent comença a l'últim punt que ha escrit el programa. Un cicle filtrat igualment inicia la cadena següent al forat (X, Y, R). Un programa amb un registre filtrat és incomplet. L'aplicació el rebutja i no escriu cap fitxer; el missatge de rebuig dona el recompte i cada `message()` del postprocessador. L'eina `post` també el rebutja, tret que indiqueu `--allow-swallowed`. Els hooks de cicle de vida, inclosos els esdeveniments de palpatge i de torxa, no passen per `onCommand`. La majoria de hooks poden no existir, però el motor rebutja la falta dels hooks de compensació, de palpatge protegit o de control de la torxa quan apareixen aquests registres. Els bloquejos de THC i els senyals amb nom requereixen tots dos hooks de la parella i una torxa encesa. Qualsevol altre comportament no admès ha de cridar `message()` amb una causa clara.

## Registres d'entrada

El flux `.cnc` comença amb `; HSMW-CNC v1`. Sense aquesta capçalera, l'analitzador accepta el format antic `.cl`. La geometria fa servir micròmetres enters; els avanços fan servir mm/min multiplicats per 1000; les paraules dels eixos rotatius fan servir mil·ligraus. Els hooks reben mil·límetres, mm/min, graus i segons. L'analitzador normalitza els marcadors de cicle antics a l'ordre del programa abans d'assignar els índexs de registre per a la traça.

| Registre | Contingut |
|---|---|
| `PARAM name value` | Valor amb nom; les cadenes poden contenir espais. L'escriptor fa servir sis decimals per als valors reals. |
| `WARN text` | Avís de verificació, que es compta i es passa a `onComment`. |
| `TOOL number name` | Número d'eina de la biblioteca, numerat a partir d'1, i el seu nom. |
| `SECTION label` / `ENDSECTION` | Límits de l'operació. |
| `Rapid X i Y i Z i` | Punt final absolut d'un moviment ràpid. |
| `Feed X i Y i Z i F i` | Punt final absolut d'un moviment d'avanç i l'avanç. |
| `Plunge X i Y i Z i F i` | Punt final absolut d'una penetració i l'avanç. |
| `Arc CW` o `Arc CCW`, seguit de XYZ/F i dues paraules de centre | `I J` selecciona XY, `I K` selecciona XZ, `J K` selecciona YZ. Els centres són absoluts, malgrat el nom de la propietat `IJKIncrement`. |
| Sufix de moviment `A i B i C i` | Angles d'eina que el programa comanda. Serveixen per situar la punta; no impliquen compensació del pivot. |
| `CYCLE TYPE X… Y… Z… R… ENTRY… Q… P… F… AT…` | Cicle fix. R és l'alçada de reculada, ENTRY l'alçada d'entrada, Q la profunditat de cada penetració, P la parada temporitzada en mil·lisegons, AT l'ancoratge de la cadena. |
| `COMP LEFT radius [WEAR]`, `COMP RIGHT radius [WEAR]`, `COMP OFF` | Activa o cancel·la la compensació en el moviment següent. Sense WEAR, la trajectòria següent és el contorn de la peça; amb WEAR, és la trajectòria del centre de la fresa. |
| `THREAD …` / `THREAD END` | Descripció d'un cicle de roscatge natiu al voltant de passades explícites. Les paraules obligatòries s'indiquen més avall. |
| `PART LOAD [ADVANCE i]`, `PART UNLOAD`, `PART TRANSFER from to` | Manipulació de peces; les estacions de transferència es numeren a partir d'1. |
| `PROBE i` | Petició de tolerància de mesura. |
| `GUARD x y z F feed` | Posicionament protegit del palpador, amb parada en fer contacte. |
| `TOUCH x y z EXPECT x y z F feed M index` | Objectiu del palpador, punt de disparament esperat, avanç i índex de mesura. Feu servir `-` si no hi ha mesura. |
| `RETREAT dx dy dz EXPECT x y z F feed` | Retrocés incremental des d'un disparament del palpador, punt final esperat i avanç. |
| `FOUND SET n TOL tol AXIS letter expected index…` / `FOUND CONFIRM TOL tol AXIS letter expected index…` | Resultat del palpador: fixa el decalatge n (0–5) o només confirma. Repetiu els grups AXIS per als eixos mesurats. |
| `PLASMA KERF… [CONTROL] [PIERCE…] [CUTH…] [DELAY…] [AUTOFEED] [REVERSED]` | Kerf (amplada del solc de tall), alçades, retard, compensació i mode d'avanç de la secció. Les alçades i el retard no indicats corresponen a l'automatització del control numèric. |
| `TORCH ON Cid OUTER` / `INNER` / `OPEN`, opcionalment `PARENTid SMALLfactor` | Inicia un contorn; SMALL és un factor d'avanç multiplicat per 1000. |
| `TORCH OFF Cid` | Acaba el mateix contorn. No es permet cap moviment ràpid mentre la torxa està encesa. |
| `MARK` | Una marca (un cop de punt de centrar) al final del registre de moviment anterior. |
| `THC OFF` / `THC ON`, `SIGNAL ON` / `SIGNAL OFF name` | Bloqueig de l'alçada de la torxa de plasma i senyals amb nom. |
| `WATERJET [ABRASIVE] [DWELL…] [LAG…]` | La capçalera d'una secció de tall per raig d'aigua, abans del seu `SECTION`. |
| `JET ON Cid OUTER` / `INNER` / `OPEN`, `JET OFF Cid` | Obre o tanca el raig per a un contorn. |
| `START X i Y i Z i` / `END` | Marcadors de posició heretats, que es consumeixen sense cap hook. |

Els tipus de cicle són `SPOT`, `DRILL`, `PECK`, `DEEP`, `TAP`, `FLOATINGTAP`, `BORE`, `BACKBORE`, `REAM` i `FINEBORE`. L'analitzador també accepta paraules amb clau, juntes o separades, com ara `X1000`, `X 1000`, `X:1000` o `X=1000`. Els registres de rosca requereixen `X Y Z EX EY EZ MAJOR MINOR LEAD HEIGHT FIRST MIN FINISH ANGLE SPRING PULLOUT HAND`; els indicadors opcionals són `ALT 1`, `REP 1`, `DIP 1` i `AIR 1` (la penetració en avanç ràpid del cicle es fa a l'aire lliure, fora del material). LEAD és un valor decimal en mil·límetres; ANGLE és en graus. Les altres paraules de geometria són en micròmetres. HAND és `right` o `left`.

## Propietats disponibles per als hooks

`properties` (també `W`) conté els paràmetres acumulats i els valors del registre actual. Comproveu els valors opcionals abans d'utilitzar-los. Les paraules dels eixos rotatius que falten són absents, no pas zero. Resteu `OriginX/Y/Z` de les posicions absolutes per a la sortida amb decalatge d'origen. No resteu l'origen dels increments. El motor aplica les transformacions declarades de WCS i dels eixos de la màquina abans dels hooks.

| Propietats | Significat |
|---|---|
| `StartX`, `StartY`, `StartZ`; `X`, `Y`, `Z` | Punt anterior al registre i el seu punt final, en mm. En un cicle, XYZ és el centre en XY i la Z del fons. |
| `A`, `B`, `C` | Angles ordenats opcionals, en graus. |
| `IJKIncrement`; `CircularPlane`; `CircularDirection` | Objecte de centre absolut `{I,J}`, `{I,K}` o `{J,K}`; pla `XY`, `XZ`, `YZ`; sentit `CW` o `CCW`. |
| `FeedRate` | Avanç en mm/min. |
| `ToolNumber`, `ToolName`, `ToolDiameter`, `ToolKind`, `ToolCornerRadius` | Identitat i geometria de l'eina. El radi de cantonada només s'inclou quan és positiu. |
| `SpindleSpeed`, `SpindleDirection`, `MillSpindle`, `LiveTool` | RPM; peticions opcionals de capçal `reverse`; treball opcional amb eina motoritzada `radial`. |
| `WorkOffset`; `OriginX`, `OriginY`, `OriginZ` | Índex del decalatge o paraula G heretada, i origen de l'estacada en mm. |
| `StockXYLeft`, `StockXYRight`, `StockXYFront`, `StockXYBack`, `StockZTop`, `StockTurnRadius` | Límits del material en brut i radi d'escombrat del tornejat, en mm. |
| `WcsFlip`; `WcsYaw`; `WcsRotationMode` | Lletres X/Y invertides; guinyada del WCS en graus; mode de rotació `bake` o `control`. |
| `Coolant`; `AfterOperation`; `SetupChange` | Petició de refrigerant, acció de final de secció i nom de l'estacada següent per a un canvi d'estacada. Si no s'indica el refrigerant, vol dir inundació; si no s'indica l'acció, vol dir continuar. |
| `ClearancePlane`, `RetractPlane`, `TopOfStock` | Alçades de la secció en mm. |
| `OperationName`, `OperationKind`, `SetupName`, `ToolOrientation` | Identitat i comentaris; l'orientació de torn 1–9 també defineix el punt de control de la punta per a les seccions de tornejat on correspongui. |
| `command` | Nom de l'esdeveniment de moviment o de cicle de vida. |
| `Advance`; `From`, `To`; `Tolerance` | Avanç de càrrega en mm, estacions de transferència, tolerància de mesura en mm. |
| `Compensation`, `CompensationRadius`, `CompensationType` | Costat, radi en mm, i `control` o `wear`. |
| `CycleType`, `TappingMode` | Intenció del cicle; FLOATINGTAP esdevé `TAP` amb `floating`, mentre que el cicle de mascle de roscar TAP utilitza `rigid`. |
| `R`, `EntryZ`, `Q`, `P`, `FeedRate` | Alçades de reculada i d'entrada del cicle, picada en mm, parada temporitzada en segons, avanç; l'avanç de cicle heretat pot ser null. |
| `ChainFeedRate`, `ChainBottomZ`, `ShiftX`, `ShiftY` | Avanç i Z més baixa de la cadena expandida; desplaçament lateral del mandrinatge fi. Poden ser null quan no estan disponibles. |
| `LinearMovementIncludeOpts` | `{L:[1]}` per a les penetracions. |
| `EndX`, `EndY`, `EndZ`, `MajorDiameter`, `MinorDiameter`, `Lead`, `ThreadHeight`, `FirstDepth`, `MinimumDepth`, `FinishAllowance`, `InfeedAngle`, `SpringPasses`, `PullOut` | Punt final i cotes del cicle de rosca. Els angles són en graus i les longituds en mm. |
| `Alternating`, `RepeatEachDepth`, `ChipBreakDips` | Valors booleans del cicle de rosca. Un PARAM anterior també pot anomenar ChipBreakDips. |
| `SetWorkOffset` | Destinació del resultat del palpador: **base 0**, 0–5 per a G54–G59; -1 no n'estableix cap. És diferent de WorkOffset. |
| `ExpectX`, `ExpectY`, `ExpectZ`, `Feed`, `Measure` | Punt nominal de dispar del toc del palpador en mm, avanç de palpatge en mm/min i índex de mesura (-1 si no n'hi ha cap). La protecció del palpador també utilitza Feed. |
| `DeltaX`, `DeltaY`, `DeltaZ` | Reculada incremental de la retirada del palpador en mm. El seu punt EXPECT actualitza la posició que registra el motor de postprocessament. |
| `Axes` | Matriu de resultats del palpador de `{Axis, Expected, Measures}`: lletra de l'eix, coordenada esperada en mm i índexs de mesura. |
| `PlasmaKerf`, `PlasmaCompensation`, `PierceHeight`, `CutHeight`, `PierceDelay`, `PlasmaFeed`, `PlasmaReversed` | Amplada del solc de tall en mm; `control`/`computer`; alçades opcionals en mm i retard en segons; `auto`/`stated`; sentit invertit. Tots aquests valors s'esborren a ENDSECTION. |
| `Contour`, `ContourRole`, `ParentContour`, `SmallHole` | Identificador del contorn de torxa, `outer`/`inner`/`open`, contorn pare i factor d'avanç, tots dos opcionals. |
| `EdmCondition`, `WireSide` | Identificador de la condició de fil i comentari `die`/`punch`. Els moviments de fil descriuen la trajectòria del centre del fil. |
| `SinkerCondition`, `ElectrodePickup`, `EdmOrbit`, `EdmOrbitRadius` | Condició de penetració per electroerosió, localització de l'elèctrode (pickup) en mm, tipus i radi d'òrbita. El postprocessador actual d'electroerosió per penetració rebutja les òrbites. |
| `WireTaper`, `WireU`, `WireV`, `WireFourAxis` | Conicitat en graus, desplaçaments de la guia superior en mm, o descripció de l'aparellament de 4 eixos. |
| `WireTaperDialect`, `WireCorner`, `WirePlane`, `WireAngle` | Conicitat amb paraula d'angle: `angle`, `mitre`/`cone`, Z del pla programat, angle amb signe. Substitueixen U/V quan correspon. |

## Variables globals i funcions auxiliars del preludi

`currentPosition` és la posició `{X,Y,Z}` anterior al registre de moviment actual. `program` conté `{number, numbered, comment}`; `programNumber` és el mateix número. El número per defecte és 1; el comentari per defecte és buit. `programTools` és una matriu de `{number, name, diameter, kind}` per a les capçaleres. `postOptions` conté les tries de l'amfitrió i les opcions declarades ja resoltes. Utilitzeu `postOptions.Units` (`mm` per defecte) per a la unitat del programa. Per a la sortida en polzades, dividiu les longituds i els avanços per 25.4 i escriviu el mode d'unitats abans del moviment. `machine.units` descriu les unitats pròpies del fitxer de màquina.

`machine` proporciona el nom i el model, `rapidRate`, `feedRateMax`, `spindleMax`, `coolants`, `rotaries`, `rtcp`, `units`, `spindleRanges`, `rigidTapping`, `rigidTappingStated` i `safeRetractZ`. El tipus de màquina i les dades d'electroerosió s'inclouen quan correspon. Una alçada de reculada desconeguda és null. No suposeu mai que la Z0 de la màquina és segura. La sortida RTCP requereix que la màquina hi doni suport geomètric.

| Funció auxiliar | Comportament |
|---|---|
| `write(s)`, `writeOutput(s)`, `writeWord(w)` | Afegeix a una línia pendent. writeWord ignora null, undefined i les cadenes buides. |
| `writeln(s)` | Afegeix el text i escriu a la sortida la línia pendent si no és buida. |
| `writeBlock(...parts)` | Escriu a la sortida la línia pendent, si n'hi ha, uneix amb espais les parts no buides i emet un bloc. |
| `writeAddress(letter, value, dp)` | Afegeix una lletra i un número formatat; ignora els valors null/undefined. No afegeix cap espai. |
| `writeComment(s)` | Emet parèntesis; substitueix per espais els parèntesis interiors i els caràcters de control. |
| `writeBlankLine()`; `linesWritten()` | Emet una línia buida; escriu a la sortida el que hi ha pendent i retorna el nombre de línies de sortida. |
| `getProperty(k)`; `setProperty(k,v)` | Llegeix o canvia l'objecte de propietats actual. |
| `message(s)` | Afegeix un avís. No emet cap text de CN i impedeix que l'aplicació escrigui. |
| `formatUnit(v,dp)`; `formatMotion(v)` | Decimals fixos sense els zeros finals; 3 decimals per defecte. Els números no vàlids esdevenen `"0"`; valideu-los primer. Aquestes funcions no converteixen unitats. |
| `formatFeed(v)` | Arrodoneix a un enter un avanç finit positiu; els valors no vàlids o no positius esdevenen `"0"`. |
| `setLanguageVersion(v)` | S'accepta i s'ignora. |
| `explain(...words)` | Comentari explicatiu, o text buit quan Explain està desactivat. També accepta una sola matriu. El postprocessador l'ha d'afegir. |
| `rotaryRate(letter)` | Límit d'avanç dels eixos rotatius de la màquina, amb el límit d'avanç ràpid com a alternativa, en graus/min; 0 quan no s'indica. |
| `rotaryFeedCap(f,lin,turns,mode,eps)` | Limita l'avanç a partir de la longitud lineal en mm i de parelles `[degrees, degrees/min]`. El mode és `composite` o `path`. |
| `rotaryFeed(p,prev,letters,mode,arc,step,org,inch)` | Retorna `{feed,capped}` o `{refuse:text}` per a la geometria postprocessada. prev conté els angles anteriors; step i origin (l'origen) descriuen l'arrodoniment de la sortida. |
| `rotaryFeedPosted(v,inch)`; `rotaryFeedWord(v,inch)` | Torna a llegir l'avanç arrodonit en mm/min; produeix una paraula F limitada i arrodonida de manera conservadora, o un text buit per sota del mínim utilitzable. |

El motor és el propietari de la memòria intermèdia de sortida `OUT`, de la línia pendent `LINE` i de la matriu d'avisos `MESSAGES`. Utilitzeu les funcions auxiliars en lloc de canviar directament aquestes memòries intermèdies. El `onComment` per defecte reprodueix el text. Els hooks de peça per defecte escriuen comentaris; el `onProbe` per defecte escriu la tolerància com a comentari. Aquests comportaments per defecte no implementen cap alimentador, cap transferència entre estacions ni cap protocol de mesura.

No depengueu de l'hora ni de l'atzar. Una entrada igual ha de produir una sortida igual. Els hooks tenen pressupostos limitats de bucles, recursió, pila i sortida. Superar un límit és un error, no un permís per publicar un programa parcial.

## Rebutjos: causa i correcció

L'aplicació comprova el document abans d'executar un postprocessador. També rebutja qualsevol avís del motor. En cas de rebuig, deixa sense canvis el fitxer de sortida existent. L'eina independent es comporta de manera diferent amb els avisos, tal com es descriu més avall. Els missatges poden incloure el nom de l'operació, de l'estacada, de la màquina o del postprocessador abans del text d'aquesta taula. Llegiu aquests noms per localitzar l'ajust afectat.

| Text del missatge o paraules distintives | Causa i correcció |
|---|---|
| `no operations to post` / `every operation is suppressed` | Creeu una operació o incloeu-ne una al programa. |
| `fix the tool before posting` | Eina absent o inadequada. Seleccioneu una eina vàlida abans de la generació. |
| `no toolpath yet - generate it first` | Genereu l'operació esmentada. |
| `inputs moved since generation - regenerate before posting` | Una entrada ha canviat. Torneu a generar l'operació i verifiqueu-la. |
| `post blocked -` seguit de problemes de verificació | Corregiu el problema esmentat: tall no desitjat dins de la peça, col·lisió, límit, subjecció de la peça, revisió o estacada. Vegeu [Com llegir un rebuig](@/guide/reference/refusals.md). |
| El tipus de màquina i el postprocessador no coincideixen; `serves` | Seleccioneu un postprocessador per al tipus de màquina real. Un postprocessador personalitzat ha de declarar els tipus que implementa. |
| Unitat del programa / `programUnits` | Seleccioneu una unitat de programa admesa o un postprocessador provat per a aquesta unitat. |
| `EndUnits` / `endUnits` | Elimineu el canvi d'unitats final sol·licitat o utilitzeu un postprocessador que l'implementi. |
| `Explain G-code is on` | Desactiveu Explain o implementeu una forma de comentari admesa. Corregiu un commentMax o una taula d'explicacions no vàlids. |
| `does not declare coolantModes` | Utilitzeu Flood o un postprocessador que llegeixi el refrigerant sol·licitat. Si falta un codi de refrigerant de la màquina, també cal corregir-ho. |
| `does not declare afterModes` | Utilitzeu Continue, seleccioneu un mode Between setups (entre estacades) adequat o utilitzeu un postprocessador que escrigui l'aturada o el retorn a la posició de referència requerits. |
| `does not declare liveTooling`, `threadHands`, `continuousThreading`, `taperThreading` o `millSpindleReverse` | El postprocessador no pot expressar el comportament de capçal o de rosca sol·licitat. Seleccioneu un postprocessador provat que l'admeti; no us limiteu a afegir un indicador. |
| `floatingTapping is not declared` / desplaçament o capacitat de mandrinatge fi | Utilitzeu un postprocessador que implementi aquest cicle. Per al mandrinatge fi, verifiqueu el desplaçament lateral generat. El postprocessador Fanuc escriu `G76` amb `Q` només quan el fitxer de màquina declara `spindle.orientation: true` i `spindle.fine_bore_shift` (`+X`, `-X`, `+Y` o `-Y`, tal com l'estableix el paràmetre No. 5101 del control) i el desplaçament de l'operació segueix aquesta direcció. |
| `does not declare tapChipBreak` | Utilitzeu el postprocessador Fanuc amb l'opció **Rigid tap M29 before G84** activada, o trieu el cicle de mascle de roscar simple. No us limiteu a afegir l'indicador: el control ha de mantenir sincronitzats el capçal i l'avanç mentre el mascle surt. |
| `work offset … is not a work offset number` | Establiu un decalatge enter de l'1 al 1000, subjecte al límit del postprocessador. |
| `does not declare workOffsetIndex` / `expresses work offsets 1-… only` | Seleccioneu un decalatge que el control i el postprocessador admetin, o utilitzeu un postprocessador que l'admeti. |
| `axisInversion` / `probeAxisInversion` / rebuig per eix invertit | Utilitzeu un postprocessador provat per a la configuració d'eixos real. Corregiu una definició d'eix de màquina no admesa. |
| `WcsRotation Control` / `wcsRotation` | Utilitzeu Bake into XY, o bé un control i un postprocessador que admetin la rotació pel control. La rotació pel control no es pot combinar amb eixos invertits. |
| `on a rotated work offset is not supported` | Utilitzeu una estacada sense rotació per al comportament esmentat: palpatge, electroerosió, roscatge, eina motoritzada, eix rotatiu o arcs fora del pla XY. |
| `does not define onRadiusCompensation` | Utilitzeu la compensació per ordinador o implementeu els hooks de compensació del control i les entrades i sortides segures. |
| `does not define onProbeMove`, `onProbeRetreat`, `onProbeGuard` o `onProbeResult` | Utilitzeu un postprocessador amb el protocol de palpatge protegit requerit. Un avanç simple no és un substitut segur. |
| `wireEdm` / `does not serve a sinker EDM` | Seleccioneu el postprocessador d'electroerosió correcte i proporcioneu les dades de condicions i codis de la màquina. |
| Avís de torxa, capçalera o contorn | Corregiu el flux: una sola capçalera, identificadors ON/OFF coincidents, cap moviment ràpid amb la torxa encesa i cap torxa encesa al final d'una secció o del programa. Implementeu els dos hooks de torxa. |
| `post blocked - … warning(s)` | Inspeccioneu tots els avisos, inclosos els WARN del flux i les crides a message de l'script. Corregiu la causa i torneu a executar el postprocessador. |
| `post engine:` / error d'script / error d'anàlisi | Corregiu la línia de codi font, el registre d'entrada, l'opció o la dada de màquina esmentats. |
| `post output line limit exceeded` / límit de bucles o de recursió | Elimineu l'expansió o la recursió descontrolada. No utilitzeu una sortida parcial. |

Els postprocessadors també poden rebutjar límits específics del control: velocitat de gir del capçal, reculada segura, distància de seguretat, avanç de cicle fix, compatibilitat amb el roscat amb mascle o condició d'electroerosió. Utilitzeu la dada esmentada per corregir la màquina o l'operació. Mantingueu el rebuig mentre el comportament del control continuï sense confirmar.

## Executar un postprocessador per separat

A partir d'una còpia del codi font, compileu només l'eina independent:

```sh
cargo build -p camcraft-post --bin post
target/debug/post --trace trace.txt --log warnings.txt --units mm example.cps example.cnc example.nc
```

Les versions instal·lades poden invocar `post` directament (`post.exe` a Windows). Afegiu `--machine path/to/machine.mch` per proporcionar les dades de la màquina. Afegiu `--option key=value`, que es pot repetir, per a les opcions declarades; l'eina valida la clau, el tipus i l'interval. `--units` només accepta `mm` o `inch`. `--program <n>` defineix el número de programa de la paraula O (d'1 a 99999), i `--comment <text>` el comentari del programa a la línia de la paraula O. Per exemple, `--option airTest=true` dona un programa de prova en buit per a Haas. Les tres rutes posicionals són sempre l'script, el flux d'entrada i el programa de sortida.

Llegiu `example.nc`, la llista d'avisos i `trace.txt`. Un bloc de la traça indica el registre d'entrada i les línies que ha produït. Un registre filtrat mostra `(no output)`; els blocs de capçalera i de final no tenen índex de registre. Els diagnòstics de JavaScript identifiquen `user.cps` amb posicions al codi font numerades a partir d'1.

**Aquesta eina no executa el filtre de verificació del document.** Escriu la sortida i retorna èxit fins i tot quan el motor notifica avisos. Hi ha una excepció: quan `onCommand` ha filtrat un registre, l'eina no escriu cap programa i retorna error. `--allow-swallowed` escriu el programa incomplet; un moviment engolit es continua quedant a l'últim punt escrit, i un cicle engolit continua començant al forat. Els avisos van a stderr, o a `--log` si s'ha indicat, també en cas d'aquest error, i la traça també s'escriu. El fitxer de registre només s'escriu quan hi ha avisos, de manera que un fitxer antic pot estar desfasat; feu servir rutes noves a cada execució. Els errors d'anàlisi, d'script, d'opcions i de fitxers retornen error. L'eina escriu el programa, el fitxer de registre i la traça en un fitxer temporal al costat de la destinació i després li canvia el nom per substituir la destinació. Si una escriptura falla, l'error indica el fitxer, i un programa que ja era en aquella ruta es queda com estava: no queda cap programa escrit a mitges amb el seu nom. No envieu aquesta sortida de depuració a una màquina com si fos un programa verificat.

## Petit exemple complet

Aquest postprocessador produeix una traça de text, no un codi G executable. Rebutja deliberadament els altres tipus de moviment perquè un registre no admès quedi visible. Deseu-lo com a `example.cps`:

```javascript
// Provenance: original example of the CamCraft hook contract.
description = "Example trace";
extension = "txt";
serves = ["mill"];
programUnits = "mm";
function onOpen() { writeComment("EXAMPLE ONLY"); }
function onCommand(name) {
  if (name !== "Rapid" && name !== "Linear") {
    message("Example trace does not support " + name);
    return false;
  }
}
function point(kind) {
  writeBlock(kind, "X" + formatUnit(properties.X),
    "Y" + formatUnit(properties.Y), "Z" + formatUnit(properties.Z));
}
function onRapid() { point("RAPID"); }
function onLinear() { point("FEED"); }
function onClose() { writeComment("END EXAMPLE"); }
```

Deseu això com a `example.cnc` i executeu l'ordre anterior:

```text
; HSMW-CNC v1
SECTION Example
Rapid X 1000 Y 2000 Z 5000
Feed X 3000 Y 2000 Z 5000 F 100000
ENDSECTION
```

La sortida són exactament aquestes quatre línies, cadascuna acabada amb un salt de línia:

```text
(EXAMPLE ONLY)
RAPID X1 Y2 Z5
FEED X3 Y2 Z5
(END EXAMPLE)
```

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fpost-processors.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fpost-processors.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
