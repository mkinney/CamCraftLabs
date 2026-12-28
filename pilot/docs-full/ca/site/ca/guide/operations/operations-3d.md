+++
title = "Operacions de fresatge 3D"
description = "Una secció per a cada tipus de fresatge 3D: per a què serveix, els paràmetres principals i els valors per defecte, què selecciona i els rebuigs que és més probable que trobeu."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència dels tipus del grup **Milling 3D** de la cinta d'[operacions](@/guide/operations/_index.md): la caixera 3D Pocket, l'acabat 3D Finish i Deburr. Per a les pestanyes i què selecciona un clic, consulteu aquella pàgina; per saber què significa un rebuig en general, consulteu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (polzades en un document en polzades) i els avanços en mm/min (in/min). Els valors per defecte següents són els que té inicialment una operació acabada de crear: avanç 1200, avanç de penetració 300, fresatge en concordança activat, altura de seguretat 25 per sobre de la part superior de la peça en brut, cota superior a la part superior del model, cota inferior a la part inferior del model, profunditat de passada 5 i amplada de tall 3. Una operació a la qual s'ha canviat el tipus conserva els números que ja tenia. Una caixera 3D Pocket nova creada amb una eina dimensiona la seva hèlix d'entrada a 0.4 x el radi de l'eina, arrodonit a 0.01 mm i limitat al radi de l'eina. Sense eina, el radi inicial de l'hèlix és 1.

Els tres tipus treballen a partir del model mateix: l'àrea on treballen és l'ombra del model vista des de dalt, i els nivells, les superfícies i les arestes provenen de les facetes del model. Deburr pot reduir el seu conjunt d'arestes amb cadenes seleccionades, tal com es descriu més avall. La caixera 3D Pocket i l'acabat 3D Finish admeten els paràmetres Boundary de la pestanya Geometry (límit de contenció, desplaçament, corbes límit addicionals) per treballar una àrea més petita; **3D Pocket** també admet cares i arestes protegides amb **Do not touch** (manté els llavis, el mànec i el portaeines allunyats en cada tall, entrada, elevació entre capes desplaçades, passada sobre material restant i unió amb moviment ràpid, a la distància **Clearance** configurada més **Stock to leave**; les cares i arestes es ressalten a la finestra gràfica mentre estan seleccionades). Deburr no té cap àrea per delimitar.

**Canvi de fitxer incompatible:** la protecció Do not touch utilitza la versió 73 del format de projecte. Les compilacions que només llegeixen la versió 72 o anteriors rebutgen el fitxer més nou en lloc de descartar la protecció. Els projectes antics es carreguen amb la protecció buida. Conserveu una còpia antiga per quan necessiteu una compilació antiga.

En una estacada de fresatge alineada amb la peça, **3D Pocket**, **3D Adaptive** i **3D Finish** llegeixen el model, les altures i els controls d'àrea en el sistema de referència d'aquesta estacada. S'hi admeten les cares d'origen seleccionades i els controls de Boundary. Això no habilita la inclinació del pla d'operació ni altres tipus no verificats; aquests continuen rebent rebuigs que els anomenen. Consulteu [Estacades](@/guide/set-up/setups.md).

Cada tipus comprova la seva eina: la caixera 3D Pocket talla amb una fresa cilíndrica plana, de mitja bola o tòrica; l'acabat 3D Finish, amb una fresa de mitja bola (o, només en el seu patró Waterline, una fresa cilíndrica plana o tòrica); Deburr, amb una fresa per fer xamfrans. Una eina incorrecta per a l'operació es rebutja amb un missatge que l'anomena ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), i a un document sense cap eina adequada se li indica que n'afegeixi una a la biblioteca d'eines.

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

<a id="3d-pocket"></a>

## 3D Pocket (caixera)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Vista de passades de desbast a nivells successius al voltant d'un model 3D.](../../../operation-paths.svg#Pocket3D)

**Per a:** el desbast d'una peça 3D nivell per nivell, des de Top Z fins a Bottom Z. A cada nivell, l'eina buida al voltant del material que sobresurt per damunt d'aquest nivell, de manera que els nivells segueixen la forma del model i no un únic fons pla. Trieu-lo en lloc de la caixera 2D Pocket quan la peça tingui una forma 3D, i deixeu material en brut perquè l'elimini un acabat 3D Finish.

**Seleccions:** no en cal cap; fa el desbast al voltant de tot el model. Les operacions anteriors a aquesta en el programa compten: només talla on el material que han deixat encara hi és.

Una trajectòria de desbast de tot el model buida fins al contorn de la peça en brut, inclòs el material en brut molt allunyat de la silueta del model. En una osca oberta per un costat, sobrepassa la vora oberta perquè no quedi una cresta del radi de l'eina. Les altres peces continuen protegides; una trajectòria que en talli una genera un avís i no es pot passar pel postprocessador. Les àrees seleccionades i les controlades per Boundary mantenen els límits indicats. **3D Adaptive** utilitza aquesta mateixa trajectòria de desbast amb la seva estratègia adaptativa.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Profunditat de passada | 5 |
| Alçades | Salt per sota de la Z de seguretat (Z de retracció) | desactivat: cada moviment d'unió puja fins a Clearance Z |
| Passades | Ample de tall | 3 |
| Passades | Sobregruix | 0 |
| Passades | Estratègia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Passades | La passada comença a | Auto (Inside, Outside: els llegeixen Waterline, Offset rings i els nivells en què Adaptive recorre a Offset rings) |
| Passades | Càrrega òptima (% de D) | aproximadament 14.6 (l'utilitzen Adaptive i Offset rings) |
| Passades | Method (només Adaptive) | Espiral (Trochoidal) |
| Passades | Offset shells | desactivat |
| Passades | Rest roughing (desbast del material restant) | desactivat |
| Passades | Feed optimization (optimització de l'avanç) | desactivat |
| Lead in / Lead out | Entrada | Helix, radi segons la mida de l'eina (1 sense eina); també hi ha disponibles Plunge, Ramp (rampa) i Arc |
| Lead in / Lead out | Entre passades / Entre nivells | Mantenir avall / Pla de seguretat |

Adaptive planifica cada nivell amb una càrrega constant; un nivell que el seu planificador rebutja es talla amb Offset rings, i la trajectòria ho indica. Un nivell així comença els anells allà on indica **Pass starts at** (on comença la passada: Inside o Outside); amb Auto conserva l'ordre d'Offset rings, i una nota de la trajectòria indica el costat. Amb Adaptive, **Method** tria Spiral (espiral) o Trochoidal (trocoïdal). Trochoidal buida cada nivell amb bucles que es mantenen dins de l'àrea d'aquell nivell. Els bucles entren amb la seva pròpia hèlix del forat d'entrada i s'uneixen per sobre del pla de reculada, de manera que els paràmetres Entry i d'unió no es llegeixen en un nivell trocoïdal. Un nivell que els bucles no poden tallar es talla amb la planificació Spiral, i la trajectòria n'indica la Z. Offset shells i el desbast Rest roughing mantenen Offset rings. **Offset shells** permet que els anells segueixin la superfície del model entre nivells, de manera que una paret molt dreta es talla com en un contornejat a Z constant en lloc de quedar esglaonada. **Rest roughing** afegeix al final una sèrie de nivells a mig pas per al que els nivells deixen sense tallar. **Feed optimization** redueix l'avanç a les mossegades més fortes per sota de l'avanç programat (mai per sobre).

**L'amplada de tall màxima.** Una amplada de tall més gran que la que neteja la punta de l'eina deixa crestes entre les fileres de Zigzag i Auto, o un pilar al mig dels anells de Waterline. Per això el límit depèn de la punta, i els anells admeten la meitat de l'amplada de tall de les fileres:

| Eina | Zigzag i Auto | Waterline |
|---|---|---|
| Fresa cilíndrica de punta plana | el diàmetre | la meitat del diàmetre |
| Fresa tòrica | la part plana (el diàmetre menys dos radis de cantonada) o 0.6 del diàmetre, el valor més gran dels dos | la meitat d'això |
| Fresa de mitja bola | 0.6 del diàmetre | 0.3 del diàmetre |
| Fresa de plaquetes amb un angle de posició inferior a 90 graus | la part plana de la punta: 48.4 mm per a la fresa de planejat de 45 graus, encara que el seu diàmetre declarat és de 60 mm | la meitat de la part plana de la punta: 24.2 mm |

Una eina de punta esfèrica, o una fresa tòrica amb un radi de cantonada gran, deixa al seu límit crestes com a màxim d'una desena part del seu diàmetre.

Una amplada de tall més gran es rebutja amb un missatge que l'esmenta: "stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (l'amplada de tall deixa franges que l'eina no pot assolir; s'indica el màxim per a l'estratègia). Rotary Offset i Multi-Axis Rough tenen els mateixos límits.

Quan **3D Adaptive** recorre a Offset rings, genera un avís **Adaptive fell back to Offset rings** que en compta un per cada nivell (i àrea) on s'hi ha recorregut. L'estat de la pàgina de l'operació llista sota l'avís cada nota d'aquest recurs: les notes indiquen el nom de cada àrea i per què el planificador adaptatiu no l'ha pogut tallar. Per exemple, l'opció Offset shells manté Offset rings perquè els retorns elevats del pla adaptatiu es comproven sobre un pla. L'avís de recurs és només informatiu: **el postprocessador no queda retingut**, perquè els anells encara se sotmeten a la verificació. Un avís de col·lisió o de tall no desitjat dins de la peça continua impedint l'execució del postprocessador. Per canviar el pla, inspeccioneu l'àrea indicada i ajusteu-ne l'estratègia o els paràmetres, i després torneu a generar.

**Moviments d'unió al costat de material en brut sobrant.** Quan una operació anterior ha deixat material en brut en una paret (per exemple, un sobregruix, o una eina massa ampla per a una cantonada), un moviment d'unió que baixa al costat d'aquesta paret no el travessa en avanç ràpid. Baixa en avanç ràpid fins just per sobre del material en brut sobrant i continua amb l'avanç de penetració, sobre la mateixa línia. Amb una fresa de mitja bola o tòrica, la cantonada de l'eina també compta: un moviment ràpid en què la cantonada arrodonida escombraria a través del material en brut sobrant al costat de la paret es fa amb avanç de la mateixa manera. Les notes de la trajectòria ho indiquen, i Verify rebutja, amb un missatge que l'esmenta, un moviment ràpid a través d'aquest material que encara quedi en un programa.

**Rebuigs habituals:** "nothing to cut: the model fills the pocket at every level" (no hi ha res per tallar: el model omple la caixera a tots els nivells); "nothing left to cut - the operations ahead in the program already machined this area" (no queda res per tallar: les operacions anteriors del programa ja han mecanitzat aquesta àrea); "helix radius must be positive and at most the tool radius" (el radi de l'hèlix ha de ser positiu i com a màxim el radi de l'eina); "optimal load must be in (0, 50] % of the tool diameter" (la càrrega òptima ha de ser dins d'aquest interval del diàmetre de l'eina); "retract plane sits inside the material" (el pla de reculada és dins del material).

Quan queda espai però la fresa no hi cap, el missatge de rebuig indica el diàmetre de l'eina i el sobregruix. Feu servir una eina més petita o reduïu el sobregruix només si la tasca ho permet. Això és diferent d'un model que omple tots els nivells, on no hi ha cap objectiu per buidar.

Abans de generar un 3D Pocket vertical, CamCraft comprova si un mànec o un portaeines més amples arribarien a tocar material a **Bottom of Part Z**. El contacte també es rebutja. El missatge indica l'eina i la seva franja de mànec o de portaeines: apugeu Bottom of Part Z o feu servir una eina amb més llargada útil. Aquesta comprovació conservadora de la profunditat no té en compte l'espai lateral ni el material eliminat abans, de manera que un treball profund es pot rebutjar fins i tot quan sembla que hi ha espai lateral.

3D Pocket admet un punt d'inici i un punt de sortida. Cada nivell baixa en el seu primer anell, al punt més proper al punt d'inici. Les files de Zigzag comencen pel seu extrem més proper. L'operació acaba en el seu últim anell, al punt més proper al punt de sortida. Una selecció impossible es rebutja amb un missatge que l'esmenta. Adaptive i el desbast Rest roughing rebutgen les seleccions amb un missatge que les esmenta.

Un nivell rodó amb Adaptive fa l'espiral curta. El soroll d'arrodoniment del desplaçament en el contorn ja no produeix un pla tres vegades massa llarg.

Una operació de material restant (3D Pocket, Multi-Axis Rough, 2D Pocket o 2D Adaptive de material restant) simula les operacions anteriors en la seva tasca en segon pla. La interfície gràfica i les crides MCP continuen responent mentre l'operació es prepara.

Quan una passada es reprèn dins d'un nivell després d'un salt per sobre de Retract Z o Clearance Z (per exemple, a l'altra banda d'una zona interior que no es mecanitza), CamCraft comprova si un moviment de tall recte anterior, a aquesta profunditat o per sota, ja ha passat per sobre del punt de represa, per demostrar que tot el disc de l'eina queda lliure (els arcs no demostren que tot el disc quedi lliure). Si no es demostra que tot el disc queda lliure i **Entry** no és **Plunge**, CamCraft prova aquestes baixades en ordre, sense creuar cap moviment anterior ni penetrar en material sòlid: **Entry** pròpia de l'operació (**Helix**, **Ramp** o **Arc**) des del pla de tall superior; una rampa en zig-zag al llarg de la passada (nota `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); o una penetració recta (nota `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Quan **Entry** és **Plunge** amb una eina que talla al centre, o quan es demostra que tot el disc queda lliure, la represa penetra sense cap nota.

Si l'eina té **Centre cutting** desactivat, una represa de passada dins d'un nivell també comprova si els moviments de tall anteriors, a aquesta profunditat o per sota, han buidat el nucli de l'eina (a menys de la meitat del radi de l'eina, o una quarta part del diàmetre de l'eina, de l'eix de represa). Quan el nucli encara és en material sòlid, CamCraft prova una **Helix** o una rampa en zig-zag al llarg del primer tall i, si cap de les dues no hi cap, rebutja l'operació amb un missatge que l'esmenta (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Quan els talls anteriors han buidat el nucli, CamCraft encara prova primer una **Helix** o **Ramp** neta; si cap de les dues no hi cap, no rebutja l'operació i penetra sobre el nucli buidat amb la nota `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**Les cares seleccionades limiten el buidatge.** Un 3D Pocket amb una selecció de cares només buida l'empremta de les cares seleccionades, que es troba tal com les troba 3D Finish i es retalla a la regió de mecanitzat. Una selecció que no pot limitar el buidatge es rebutja amb un missatge que l'esmenta, i no s'interpreta com a tot el model: cap cara, una paret vista de cantell al llarg de l'eix de l'eina, seleccions en diversos models o una empremta fora de l'àrea de mecanitzat. Un 3D Pocket sense seleccions, o aplicat a tota l'entitat, buida tot el model. Una caixera oberta a la vora de la peça es talla més enllà de la seva vora oberta, com a 2D Pocket; una entalla més estreta que l'eina es rebutja amb un missatge que l'esmenta.

**Una eina que no talla al centre (una fresa de refrontat).** CamCraft entra a cada nivell en aquest ordre: des del buit, fora de la peça, i després un avanç lateral cap a dins; si no, una rampa; mai una penetració en el metall. Un 3D Pocket de tot el model entra a cada nivell amb una penetració en buit fora de la peça en brut per a totes les eines d'aquest tipus, en els plans Adaptive, i en Offset rings i Waterline començats a **Outside**. **Stock to leave** eixampla aquesta franja en buit, de manera que encara s'entra a un nivell des del buit quan es deixa sobregruix. Dins d'un nivell, una represa de passada després d'una elevació baixa primer a l'extrem més proper, a menys d'un diàmetre d'eina, d'un tall recte anterior, on el disc ja està buidat, i hi entra amb avanç des d'allà; quan no es demostra cap extrem així, es manté la regla d'entrada anterior. Un moviment d'unió, sigui d'enllaç o de represa, no creua mai un avanç ja fet a la profunditat del nivell. L'eina també pot penetrar on el programa anterior (o el tram de material restant de la mateixa operació, en la seva passada gruixuda) ha buidat tot el que hi ha sota el seu disc, de manera que una fresa de refrontat que fa l'acabat després d'un desbast baixa directament on el desbast ha eliminat el material en brut, en lloc de baixar en rampa des de dalt.

En els nivells d'Offset rings i Waterline començats a **Outside**, en un anell que és accessible des del buit del costat de la peça en brut s'entra de costat: l'eina baixa en buit al costat de la peça en brut i fa l'entrada en línia recta des de la vora més propera de la peça en brut, en lloc d'una rampa o una hèlix. Aquesta entrada només s'utilitza quan es demostra que és lliure respecte de tot el contorn de la peça en brut i no creua el tall propi del nivell; si no, l'anell manté l'entrada anterior. El postprocessador genera els anells d'aquests nivells com a arcs ajustats, no com a moltes línies curtes.

Amb **Entry positions (pre-drilled)** activat, cada nivell de l'escala simple penetra recte per un forat comprovat d'un trepatge (Drill) anterior de la mateixa estacada; vegeu [Entrada pretrepada](@/guide/operations/operations-2d.md#pre-drilled-entry).

![Nivells waterline de desbast d'una caixera 3D de CamCraft que eliminen material en brut per sobre d'una superfície corbada en forma de cúpula](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Casos d'exemple**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Vista de passades d'acabat paral·leles que segueixen una superfície corbada.](../../../operation-paths.svg#Finish3D)

**Per a:** l'acabat de superfícies 3D amb una fresa de mitja bola, amb una tolerància indicada. Un sol tipus d'operació inclou tots els patrons d'acabat; trieu el patró segons el terreny. Feu-la servir després que un 3D Pocket hagi desbastat la peça.

**Seleccions:** no en cal cap; la trajectòria cobreix tot el model. Amb la configuració de Boundary, la trajectòria de tot el model es retalla a l'àrea, i en surt i hi torna a entrar passant pel pla de seguretat.

**Do not touch** a **Geometry > Boundary > Boundaries** també protegeix cares del model o cadenes d'arestes a 3D Finish. Trieu **Pick protected**, seleccioneu els elements, trieu **Done**, definiu **Clearance** i després premeu **Apply**. CamCraft restringeix la zona d'acabat perquè el conjunt complet de l'eina (llavis, mànec i portaeines) quedi separat des de les profunditats de tall fins al pla de seguretat. La distància de seguretat se suma al valor positiu de **Stock to leave**. La comprovació final inclou els talls, les entrades, les elevacions i les unions en moviment ràpid; una trajectòria insegura es rebutja i no es pot passar pel postprocessador. Els elements protegits continuen ressaltats mentre l'operació està seleccionada.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z superior / Z inferior | part superior del model / part inferior del model: el pla del primer anell i el de l'últim nivell |
| Alçades | Salt per sota de la Z de seguretat (Z de retracció) | desactivat |
| Passades | Patró | Paral·lel |
| Passades | Alçada de cresta | 0.05 |
| Passades | Tolerància de corda | Auto: una quarta part de l'alçada de l'escaló entre passades |
| Passades | Ample de tall | Auto: a partir de l'alçada de l'escaló entre passades i de l'eina, segons la llei de l'escaló |
| Passades | Pas mínim | Auto |
| Passades | Rampa entre línies / Entrades en rampa als anells | desactivat / desactivat |
| Passades | Angle de rampa (quan es fa rampa) | 45° |
| Passades | Amplada de tall en zones de molt pendent (només Steep and shallow) | Auto |
| Passades | Bola de referència (només Pencil) | Cap: tots els racons còncaus |
| Avanços | Primer la passada del límit (només Parallel) | desactivat |
| Avanços | Avanç del límit (amb la passada del límit) | Auto: l'avanç de l'operació |

**Boundary pass first** talla una passada al llarg de la vora de les passades d'anada i tornada del patró Parallel abans de les seves línies, amb el **Boundary feed**. Així, cada línia comença en material que la passada ja ha tallat, de manera que només agafa la seva amplada de tall. La passada segueix el rectangle que envolta les línies d'anada i tornada. Té aquestes limitacions:

- Només funciona amb el patró Parallel. Tots els altres patrons es rebutgen mentre la casella està activada.
- Necessita una eina de punta esfèrica. Una fresa cilíndrica plana o una fresa tòrica es rebutgen mentre la casella està activada.
- El rectangle ha de ser la vora de la zona que tallen les línies. Una zona rodona o en forma de L, o una direcció girada respecte dels costats de la zona, es rebutja: la passada deixaria una part de la vora sense tallar. El missatge indica el punt on la passada no arriba.
- Els punts d'inici i de sortida es rebutgen mentre la casella està activada.
- Els ajustos de límit, les cares seleccionades i els elements **Do not touch** retallen la passada com qualsevol altre moviment. La passada no segueix la vora que formen. Si retallen les passades d'anada i tornada, l'operació es rebutja mentre la casella està activada: feu-los menys restrictius o desactiveu la casella.

Desactiveu la casella per generar l'operació sense la passada.

**Chord tolerance** limita l'error quan les línies i els arcs ajustats segueixen el model. És independent de **Cusp height**, que determina la separació entre passades. La fila s'amaga per a Pencil, Corner i Geodesic, que no fan servir aquest ajust.

Per als patrons que afegeixen anells a les parets després de les passades de les zones de poc pendent, **Passes > Steep flanks** té **Waterlines** com a valor per defecte. Seleccioneu **Leave uncut** (`waterlines: false`) per ometre els anells als flancs amb un pendent de més de 45°. L'operació avisa que els flancs de molt pendent queden sense tallar. Comproveu el material en brut restant abans de l'operació següent. La generació rebutja l'operació si no hi ha cap tall en zones de poc pendent. Waterline, Blend i Morph requereixen els anells.

**Fill openings** està en **Off** per defecte: la trajectòria segueix el model, forats inclosos. Si li doneu una amplada, els forats i les caixeres tancats on no pot entrar un disc d'aquesta amplada es cobreixen amb una tapa a la seva vora, de manera que les passades hi passen per sobre i les seves parets queden sense tallar. La tapa segueix la superfície del voltant a través de l'obertura, de manera que les passades es mantenen suaus per damunt. Quan la vora és massa alta, massa ampla o té massa pocs punts per a aquest ajust, l'obertura conserva una tapa plana, i la nota de la trajectòria indica quantes obertures han quedat així. La comprovació de talls no desitjats dins de la peça continua fent servir el model real. Geodesic, Pencil i Corner no poden omplir obertures i es rebutgen amb un missatge que els anomena; desactiveu **Fill openings** o trieu un altre patró.

Amb **Ramp ring entries** activat, una rampa d'anell que no es pot fer provoca el rebuig de l'operació; no se substitueix per una penetració recta, perquè res no demostra que la penetració no toqui el material en brut restant. El missatge de rebuig indica l'alçada de la rampa rebutjada ("ramp entry at z ... refused"). Feu servir una aproximació que s'hagi demostrat lliure d'obstacles o una altra estratègia d'acabat.

**Gap link** (`gap_link`) tria com l'acabat 3D Finish travessa un buit entre trams de superfície. **Jump**, el valor per defecte, manté el salt amb reculada. **Straight** prova una unió en avanç a les alçades de la punta dels trams i comprova la bola escombrada contra el model. Quan aquesta línia faria un tall al model, CamCraft manté la unió Jump. Per tant, Straight no garanteix un avanç continu a través de tots els buits. Aquesta opció s'aplica als trams de les passades d'anada i tornada; els anells geodèsics conserven els salts. Els projectes antics mantenen Jump.

Amb **Hop below clearance (Retract Z)** activat, una unió entre dos anells del mateix nivell es desplaça a l'alçada de reculada. CamCraft comprova aquesta unió contra el model amb la bola escombrada. Si la unió tocaria el model, es desplaça en canvi a l'alçada de seguretat. Només canvia l'alçada d'aquesta unió. Una unió que no toca el model conserva l'alçada de reculada. El descens a l'anell següent es comprova des de l'alçada que fa servir la unió.

Amb una fresa de mitja bola no hi ha profunditat de passada: els nivells baixen 2 x sqrt(radi de l'eina x Cusp height), de manera que l'escaló sota la bola és aproximadament el valor de Cusp height (una mica més amb un Cusp height gran).

**Fresa cilíndrica plana o fresa tòrica (només Waterline).** Trieu el patró Waterline i indiqueu un valor de **Stepdown**. Cada nivell des de Top fins a Bottom es talla com a llaços complets al voltant de la peça amb moviments rectes, planificats amb la forma pròpia de la fresa, de manera que les zones de poc pendent entre nivells conserven marques d'escaló. L'eina no fa moviments ràpids per sota de 1 mm per damunt de la part superior del model i de la peça en brut, i des d'allà baixa i puja en avanç. Els nivells es planifiquen sobre la malla importada i es comproven contra ella, igual que els de la fresa de mitja bola: una malla STEP per defecte pot quedar fins a 0.005 mm per dins de la superfície real, de manera que una trajectòria que no toca la malla pot entrar fins a aquesta distància dins del CAD. Verify comprova aquests talls amb la fresa real per detectar talls no desitjats dins de la peça i mesura el material en brut que deixen. Les marques d'escaló entre nivells es mostren com una nota d'escaló i no bloquegen el postprocessador, de manera que un Waterline net es pot passar pel postprocessador. El material en brut que queda en un racó més estret que la fresa s'indica ("... mm left near move <n> where the flat or bull-nose cannot form the model") (queda material prop d'un moviment on la fresa plana o tòrica no pot formar el model) i bloqueja el postprocessador: feu servir una eina amb un radi que s'ajusti al racó. Tots els altres patrons rebutgen aquestes eines amb un missatge que les anomena. Fill openings, les entrades en rampa, les unions rectes a través de buits, una tolerància de corda indicada, els controls de zona, les cares seleccionades, els elements 'Do not touch' i les seleccions d'inici o de sortida també es rebutgen per a aquestes eines amb un missatge que els anomena.

![Passades d'acabat paral·leles en 3D de CamCraft que flueixen suaument sobre una cúpula esfèrica amb una fresa de mitja bola](../../../images/guide/op-3d-finish-parallel.png)

Els patrons, en l'ordre de la llista Pattern:

- **Waterline:** anells a nivell només a les parets.
- **Parallel**, **Parallel - multi**, **Scallop:** primer línies sobre les zones planes (al llarg d'un eix, dels dos eixos o de les diagonals), i després els anells fan les parets. **Ramp** és Parallel amb les entrades inclinades sempre activades.
- **Radial**, **Spiral**, **Morphed spiral:** cordes passant pel centre, una sola corba en espiral cap endins, o aquesta corba espaiada segons el pendent que té a sota.
- **Contour**, **Project:** bucles concèntrics del contorn del model, o el contorn projectat cap amunt sobre la superfície.
- **Steep and shallow:** els anells no entren a les zones de poc pendent, i les parets tenen la seva pròpia separació (Steep stepover).
- **Blend:** les línies es queden les zones planes i els anells tots els trams en zones de més de 30 graus, de manera que la franja fins a 45 graus es talla amb tots dos i s'elimina l'esglaonat de la frontera.
- **Flat:** només els fons.
- **Pencil**, **Corner:** al llarg de cada racó còncau, per netejar el que hi deixa una bola de referència més grossa (Pencil) o la bola de la mateixa operació (Corner).
- **Geodesic:** anells que avancen des de la vora oberta del model al llarg de la superfície. Un sòlid tancat no té cap vora oberta i es rebutja.
- **Morph:** els anells a Z constant més una guia a mig camí entre cada parell de nivells.
- **Flow:** línies que segueixen la veta pròpia de la superfície; en zones sense veta es converteixen en les passades rectes d'anada i tornada.

**Rebuigs habituals:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (l'acabat necessita una eina de mitja bola i l'eina indicada és d'un altre tipus); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (l'eina és una fresa cilíndrica plana i el patró Parallel de l'acabat talla amb una fresa de mitja bola: trieu el patró Waterline i indiqueu-ne la profunditat de passada, o feu servir una fresa de mitja bola); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (l'acabat Waterline amb la fresa cilíndrica plana baixa una quantitat indicada: definiu la profunditat de passada); "3D finish tolerance ... mm reaches the scallop ceiling" (la tolerància d'acabat arriba al màxim de l'escaló entre passades); "no surface reaches within one ball radius of the requested depths" (cap superfície no arriba a menys d'un radi de bola de les profunditats demanades); "... needs ... levels (cap ...): refine the spacing or the tolerance" (calen més nivells que el màxim: ajusteu la separació o la tolerància); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (les passades d'anada i tornada necessiten més línies que el màxim: augmenteu l'amplada de tall o la tolerància); "geodesic needs an open boundary to march from - this model is a closed shell" (el patró geodèsic necessita una vora oberta des d'on avançar; aquest model és una closca tancada); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (l'acabat de zones planes no ha trobat cap fons prou pla, dins d'una tolerància, a les profunditats programades); "pencil reference diameter ... does not exceed the op's ball" (el diàmetre de referència de Pencil no és més gran que la bola de l'operació).

3D Finish admet un punt de partida i un punt de sortida. Trien la cantonada de les passades paral·leles d'anada i tornada del patró Parallel on comença el tall i on acaba l'última passada. Una selecció que aquestes passades no poden respectar es rebutja, i el missatge l'anomena. Una passada d'acabat que acaba en una paret pot recular: la comprovació ja no interpreta aquesta reculada com un moviment ràpid dins la peça.

<a id="deburr"></a>

## Deburr

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Vista d'una trajectòria de l'eina que segueix les arestes exposades d'un model 3D.](../../../operation-paths.svg#Deburr)

**Per a:** trencar les arestes exposades del model amb una fresa per a xamfrà: la vora d'un model obert, o un plec convex on es troben dues cares. El con reposa sobre el trencament de l'aresta. Trieu aquesta operació en lloc de 2D Chamfer per a un trencament lleuger a les arestes pròpies del model a qualsevol alçada; trieu 2D Chamfer per a un xamfrà d'amplada i angle indicats en arestes seleccionades.

**Seleccions:** les cadenes d'arestes seleccionen només les arestes exposades d'aquestes cadenes. Amb un model sencer, o amb seleccions que no contenen cap cadena d'arestes, Deburr troba les arestes automàticament. Les seleccions de cares indiquen el model; no limiten el recorregut a aquella cara. Els paràmetres de límit es rebutgen: no hi ha cap àrea per delimitar. El dimensionament i el nombre de passades són a Geometry; no hi ha cap pestanya Passes ni Lead in / Lead out separada.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Mode de trencament d'aresta | Constant width (o Constant depth) |
| Geometry | Amplada del trencament | 0.5; es mostra en el mode Constant width |
| Geometry | Profunditat del trencament | 0.25; es mostra en el mode Constant depth |
| Geometry | Perfil del trencament | Xamfrà (l'arrodoniment, Round, es rebutja amb la fresa per a xamfrà actual) |
| Geometry | Nombre de passades | 1 (d'1 a 100) |
| Geometry | Angle mínim d'aresta | 40 graus per a una operació nova |
| Geometry | Omet els forats rodons | desactivat; diàmetre de forat mínim i màxim opcionals |
| Geometry | Arestes inabastables | Skip with note (o Refuse) |
| Alçades | Z superior de la finestra / Z inferior de la finestra | part superior del model / part inferior del model |
| Avanços | Avanç / Avanç de penetració | 1200 / 300 |

A **Geometry**, **Constant width** manté l'**amplada de corda** del xamfrà a través de l'aresta. **Constant depth** manté la profunditat perpendicular des de l'aresta original fins a la cara del xamfrà. Cap dels dos no és un desplaçament Z directe de la punta de l'eina: CamCraft troba els contactes del con amb les dues cares adjacents. Una vora oberta fa servir una segona cara virtual ortogonal. Una cara sense un contacte vàlid amb el con es rebutja, en lloc d'assignar-li un tall aproximat.

Per exemple, una corda de 0.5 mm en una aresta de 90 graus té una profunditat perpendicular de trencament de 0.25 mm. Definiu **Number of passes** en 2 per arribar a aquest trencament en dos passos de la mateixa mida, de poc profund fins a la mida completa. Cada passada recula fins a l'altura de seguretat abans de tornar a entrar. **Constant width** omet les falques més agudes que 30 graus; **Constant depth** omet les falques més obertes que 150 graus. Les notes de la trajectòria informen d'aquestes arestes omeses.

Els plans **Window Top Z / Window Bottom Z** limiten la punta de l'eina, no l'aresta mateixa. Una aresta que surt de la finestra es retalla al llarg de la seva pròpia línia. Totes les passades hi han de cabre: "a pass leaves the tip window" (una passada surt de la finestra de la punta) vol dir que cal eixamplar la finestra o fer servir menys passades. El perfil d'arrodoniment **Round** continua sense estar disponible amb una fresa per a xamfrà de con en punta viva: "a Round break profile needs a ball-tipped cutter" (un perfil de trencament arrodonit necessita una fresa de punta esfèrica); trieu **Chamfer**.

**Canvi de fitxer incompatible:** la versió 76 del format de projecte desa el nou dimensionament del trencament d'aresta. En carregar una operació Deburr de la versió 75 o anterior, la seva amplada antiga es multiplica per sqrt(2), de manera que la distància antiga des de l'aresta es converteix en amplada de corda en una aresta de 90 graus, i se selecciona una passada de xamfrà (Chamfer) en mode Constant width. Per exemple, una amplada antiga de 0.5 mm passa a ser d'uns 0.7071 mm. Les versions anteriors del programa no poden llegir el format de projecte més nou; conserveu una còpia antiga si cal i torneu a generar l'operació Deburr per comprovar els contactes reals amb les cares abans de postprocessar.

A Geometry, **Exclude the picked edges** afegeix les cadenes d'arestes seleccionades a la llista d'exclusions. Les arestes excloses queden vives, fins i tot quan també s'han seleccionat per tallar-les. Una cadena exclosa que falta es rebutja, i el missatge l'anomena.

L'angle mínim d'aresta treu els plecs convexos poc marcats del conjunt automàtic d'arestes. El filtre de forats deixa sense tocar les vores reconegudes de forats rodons dins de l'interval de diàmetres indicat. Aquests dos filtres no treuen cap aresta seleccionada explícitament. Cada grup omès genera una nota de la trajectòria de l'eina. Els fitxers antics sense angle mínim conserven zero graus, de manera que el seu conjunt automàtic d'arestes no canvia. Una selecció desada de cadenes d'arestes ara només talla aquestes arestes i s'ha de tornar a generar una vegada.

**Unreachable edges** determina què es fa amb les arestes més inclinades del que el con pot assolir. **Skip with note** les deixa i informa del nombre d'arestes omeses. **Refuse** atura la generació, indica el nombre i no deixa cap trajectòria de l'eina. Les arestes fora de la finestra d'alçada no hi compten. Llegiu les notes abans de postprocessar.

**Rebuigs habituals:** "Deburr rides its cone over the edge - it needs a chamfer mill" (Deburr fa passar el con per l'aresta: necessita una fresa per a xamfrà); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (el trencament puja pel flanc del con més enllà del que permet la part tallant de l'eina); "deburr found no exposed edge inside the programmed window" (no s'ha trobat cap aresta exposada dins la finestra programada); "deburr clearance plane below the window top - the plunge would start inside the cut" (el pla de seguretat és per sota de la part superior de la finestra: la penetració començaria dins del tall).

Deburr admet un punt de partida i un punt de sortida. La cadena més propera al punt de partida es talla primer, començant pel seu extrem més proper. La cadena més propera al punt de sortida es talla l'última. Una selecció impossible es rebutja, i el missatge l'anomena. Això inclou el cas d'un punt de partida i un punt de sortida en una mateixa cadena mentre queden altres cadenes.

## En un model de fidelitat reduïda

Un model STEP importat amb menys finor de la que promet l'importador es marca com a model de fidelitat reduïda. 3D Pocket i 3D Finish encara es comproven contra aquest model, amb les toleràncies estretes tant com més groller és el model: més estrictes, mai més laxes. Quan l'excés consumeix tota una tolerància (per a 3D Finish, la seva pròpia Cusp height), el postprocessador rebutja l'operació: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (el model s'ha importat massa groller per verificar-lo; torneu-lo a importar amb un pressupost de facetes STEP més gran). Les comprovacions de Deburr encara no tenen en compte l'excés, per això aquesta operació es rebutja en qualsevol model de fidelitat reduïda: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (aquest tipus d'operació no es pot verificar contra el model; torneu-lo a importar amb un pressupost de facetes STEP més gran).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
