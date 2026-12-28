+++
title = "Operacions de fresatge 2D"
description = "Una secció per a cada tipus de fresatge 2D i de forat: per a què serveix, els seus paràmetres principals i valors per defecte, què selecciona i els rebuigs que és més probable que trobeu."
weight = 1
aliases = ["guide/operations-2d/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-2d.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència dels tipus dels grups **Milling 2D** i **Drilling** de la cinta d'[operacions](@/guide/operations/_index.md) (per a Probe, consulteu [Mesura amb palpador](@/guide/operations/operations-probing.md)). Per a les pestanyes en si i què selecciona un clic, consulteu aquella pàgina; per saber què significa un rebuig en general, consulteu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (polzades en un document en polzades), i els avanços en mm/min (in/min). Els valors per defecte següents són aquells amb què comença una operació acabada de crear: avanç 1200, avanç de penetració 300, fresatge en concordança activat, altura de seguretat 25 per sobre de la part superior de la peça en brut, part superior a la part superior del model, fons al fons del model, profunditat de passada 5, amplada de tall 3 i, quan un tipus en té, un pla de reculada 10 per sobre de la part superior de la peça en brut. Una operació a la qual s'ha canviat el tipus conserva els números que ja tenia. L'operació de caixera Pocket i les operacions 2D Adaptive i 2D Offset dimensionen la seva hèlix d'entrada a 0.4 x el radi de l'eina quan es creen amb una eina.

Cada tipus d'operació comprova la seva eina. Face, Contour, Pocket, Adaptive, Offset, Slot, Trochoidal slot, Circular i Bore tallen amb una fresa cilíndrica plana o una fresa tòrica; un Slot amb un **Floor radius** (una ranura de fons rodó) talla amb una fresa esfèrica; Trace i Engrave admeten qualsevol fresa o una eina cònica; V-Carve només admet una fresa per fer xamfrans (broca en V); Slot Undercut només admet una fresa per a ranures en T, per a xaveters, de cua d'oreneta o de tipus piruleta. Una eina equivocada es rebutja amb un missatge que l'anomena ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), i si un document no té cap eina adequada, el missatge demana que se n'afegeixi una a la biblioteca d'eines.

Feu Ctrl+clic per crear una selecció de geometria a partir de diverses arestes. CamCraft accepta la primera aresta fins i tot quan aquesta aresta sola no pot definir una regió; **Generate** comprova la selecció completa. Una fila Boundary activada accepta cares i arestes independentment del mode de selecció de la barra d'eines. El seu límit obert pot contenir cadenes separades que conserven l'àrea entre elles. Les cadenes que es creuen, es toquen o són ambigües es rebutgen; el Contornejat continua seguint una sola cadena de límit oberta. Els límits Include i Exclude han de continuar sent tancats. Un límit Include o Exclude també pot ser una cadena tancada o una capa sencera d'un croquis DXF col·locat. Allà, una cadena oberta es rebutja amb un missatge que l'anomena ("an include / exclude boundary must close - its picks spell an open chain; use it as the open boundary instead") (un límit d'inclusió o d'exclusió ha de ser tancat; la selecció forma una cadena oberta; feu-la servir com a límit obert).

Un límit restringeix la trajectòria o bé es rebutja. En una operació de buidatge com ara 2D Pocket, un límit Include que queda completament dins de l'àrea ja mecanitzada "adds no area, so it limits nothing" (no afegeix cap àrea, de manera que no limita res) i es rebutja amb un missatge que l'anomena quan genereu: per mantenir el tall dins d'aquest bucle, definiu-lo com a **Boundary**. Un límit que es veu de cantell segons l'eix de l'eina de l'operació no delimita cap àrea en aquesta direcció, i es rebutja quan el definiu. Una trajectòria de l'eina desada abans d'aquesta regla apareix com a **Stale** una vegada i es torna a generar.

A **Geometry > Boundary > Tool**, **Inside boundary offset** mou l'aresta o el bucle de cara seleccionat abans de la contenció de l'eina: un valor positiu fa créixer l'àrea cap enfora i un valor negatiu la redueix. **Outside boundary offset** només mou el límit del costat de la peça en brut d'un límit obert; l'aresta seleccionada no es mou. Per exemple, Outside boundary offset -2 mm desplaça les passades en buit 2 mm cap endins sense moure l'aresta del costat de la peça. Una àrea tancada no té cap costat exterior, de manera que aquest paràmetre no hi té cap efecte. Els límits que es creuen o són ambigus continuen rebutjant-se; corregiu la selecció en lloc d'afegir un desplaçament.

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

<a id="dxf-profiles"></a>

## Perfils DXF

Un perfil DXF pertany a la peça en brut d'una estacada; no és un model sòlid. Vegeu [Col·locar un perfil DXF](@/guide/set-up/setups.md#place-a-dxf-profile). Una operació 2D pot indicar el perfil com a origen. **2D Contour, 2D Chamfer, Trace, Engrave, Slot, Trochoidal slot, 2D Pocket, 2D Adaptive i 2D Offset generen a partir de cadenes o capes seleccionades.** Els altres tipus 2D, inclòs Face, es rebutgen amb un missatge que els anomena i no deixen cap trajectòria de l'eina. 2D Contour, 2D Chamfer, Trace i Engrave també generen a partir d'un perfil sencer. Chamfer requereix cadenes dibuixades tancades: un dibuix obert no indica cap costat del material. Per fer un xamfrà en una aresta oberta de la peça, seleccioneu aquesta aresta al model; una aresta oberta del model pren el seu costat de la paret que té a sota. Contour, Trace i Engrave també admeten cadenes obertes, amb les seves pròpies restriccions. Un perfil sencer es rebutja com a origen de 2D Pocket, Adaptive i Offset. Seleccioneu les cadenes tancades desitjades o una capa. Slot i Trochoidal slot requereixen un sol contorn de ranura o una sola línia de centre seleccionats, no el perfil sencer. Una operació talla una sola cadena: creeu una operació per a cada ranura d'una capa. Una línia de centre pot ser recta o corba (línies i arcs tangents, vegeu Slot més avall). Una cadena tancada sempre es llegeix com a contorn de ranura, mai com a línia de centre. Wire Contour, fora del grup de fresatge, admet una sola cadena tancada seleccionada, subjecta a les seves comprovacions de fil i de peça en brut. Un perfil no té part superior ni inferior del model: feu servir referències d'alçada de la peça en brut o fixes. Les operacions 3+2 inclinades sobre perfils es rebutgen.

Per a [2D Chamfer](#2d-chamfer), una cadena dibuixada no dona permís per aixamfranar una peça que s'ha de conservar. La comprovació de solapament de tota la selecció fa servir les regions mostrejades, amb el marge de corba i de graella descrit més avall. No és una prova d'intersecció exacta de les corbes originals. També es rebutgen les cadenes idèntiques i les cadenes imbricades que comparteixen un límit. Aquestes comprovacions s'apliquen abans de la generació amb qualsevol desplaçament de la punta i qualsevol costat del material, inclòs Auto. Les regions mostrejades separades, estrictament imbricades, que es toquen per una aresta o que es toquen en un punt continuen sent admissibles, subjectes a les comprovacions de costat, d'eina i de desplaçament i distància de seguretat que es descriuen més avall. Les corbes analíticament imbricades que estan més a prop que el seu error de mostreig poden tenir límits mostrejats que es creuen i ser rebutjades. Petits efectes d'aliàsing de la graella també poden convertir un contacte real en un rebuig per límits coincidents; això no garanteix que tots els contactes reals o les corbes imbricades es puguin generar.

## Excedent al fons

A **Heights** de **Face**, **2D Contour** o **2D Pocket (caixera)**, definiu **Excedent al fons** per ajustar l'últim nivell de tall. Un valor positiu deixa material per sobre de **Bottom Z** o **Cut Z**. Un valor negatiu talla per sota d'aquesta alçada allà on les comprovacions de la peça, de la peça en brut i de l'utillatge ho permeten. Zero manté els nivells de tall habituals. **Stock to leave** continua definint l'excedent radial a la paret. CamCraft rebutja un últim nivell igual o superior a la **Top Z** de l'operació. Per a un excedent de **Face** diferent de zero, activeu **Stage down to Cut Z** i definiu **Top Z** i **Stepdown**. **Top Z** dona a CamCraft un límit explícit per a l'últim tall. Per a un **Face** d'un sol pla sense **Top Z**, deixeu **Excedent al fons** a zero.

Els projectes i les receptes de tall més antics sense cap **Excedent al fons** desat es carreguen amb zero. Una biblioteca que contingui algun excedent diferent de zero fa servir la versió 2 de les receptes de tall. Un CamCraft més antic rebutja la biblioteca sencera mentre alguna de les seves receptes tingui un excedent diferent de zero. Una biblioteca amb només excedents zero fa servir la versió 1.

## Face (planejat)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [probing/probe-face](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/probing/probe-face)
<!-- catalog:examples:end -->

{{ <icon name="op-face" /> }} ![Vista superior de passades de refrontat paral·leles sobre la part superior de la peça en brut.](../../../operation-paths.svg#Face)

**Per a:** eliminar el material en brut que hi ha per sobre de la peça, normalment la primera operació. Una operació Face nova talla des de la part superior de la peça en brut fins a la part superior de la peça, per passos. L'inici i la sortida són **Automatic**. Al grup **Geometry** obert, **Pick start** o **Pick exit** i un clic a la peça o a la peça en brut escriuen el punt; el generador l'ajusta a una cantonada de la cara. **Type X Y** parteix de la cantonada automàtica. Trieu-la en lloc d'una caixera quan l'àrea que cal netejar és tota la part superior de la peça en brut, i no una regió de dins de la peça.

**Selecció:** no en cal cap. Per defecte fa el refrontat de tot el contorn de la peça en brut; la selecció el limita a una àrea més petita.

Quan seleccioneu una cara, la llegenda d'alçades de la finestra gràfica mostra una fila **Picked face** sota **Cut**: l'alçada de la cara i el material en brut que té a sobre. La fila no canvia cap alçada. Si la selecció no dona cap pla, la fila diu per què i què cal seleccionar en el seu lloc. Per exemple, un "open body" (cos obert) té un forat a la malla: repareu la malla o seleccioneu una cara d'un cos tancat. En una vista estreta, la fila ocupa dues línies o només mostra l'alçada o la causa.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Z de tall | part superior del model + 0 (part superior de la peça en brut + 0 quan no hi ha cap peça carregada) |
| Alçades | Baixar per nivells fins a la Z de tall (Z superior, profunditat de passada) | activat: Z superior buida (des de la part superior de la peça en brut), profunditat de passada 0.5 mm |
| Alçades | Excedent al fons | 0 |
| Passades | Amplada de tall (separació en Y) | 3 |
| Passades | Forats | Passar per sobre (o Tallar a través del buit, passar per sobre de les illes; Continuar el tall recte sense aixecar) |
| Passades | La passada comença a | Auto, no s'utilitza: les files van de vora a vora, de manera que no hi ha cap ordre de dins o de fora |

A **Passes**, activeu **Arc turns at row ends** per fer arrodonits els girs entre les files de refrontat. Amb **Arc radius = half the row spacing**, el gir és un semicercle allà on hi cap. Per definir un **Arc radius** més petit, desmarqueu aquesta casella. Allà on hi ha espai, CamCraft uneix dos quarts d'arc amb un moviment recte fora de l'àrea de refrontat.

**Do not touch** és a **Geometry > Boundary > Boundaries**. Trieu **Pick protected**, seleccioneu cares del model o cadenes d'arestes, i després trieu **Done** i **Apply**. **Clearance** afegeix espai al voltant del conjunt complet de l'eina (llavis, mànec i portaeines). Les files de planejat s'aturen abans d'arribar als elements protegits quan tots els nivells conserven prou espai segur; el material d'aquella zona queda sense planejar. Quan un element protegit bloqueja un o més nivells inferiors de planejat de manera que el planejat s'aturaria per sobre de **Cut Z**, CamCraft rebutja l'operació amb un missatge que l'anomena (`cannot face down to Cut Z <floor> clear of protected 'Do not touch' <names>: <n> lower facing level(s) have no safe room, so the face would stop at Z <reached> - set Cut Z to <reached>, use a smaller clearance, or remove the item`) en lloc de quedar-se curt només amb una nota. Quan cap nivell no té espai segur per al planejat, CamCraft el rebutja amb `cannot face clear of protected 'Do not touch' <names>: no safe facing room remains`. Els elements protegits romanen ressaltats mentre l'operació està seleccionada.

**L'amplada de tall màxima.** Una operació Face rebutja una amplada de tall més gran que la que la seva eina neteja en una filera: quedaria un nervi entre dues fileres. Una fresa cilíndrica neteja el seu diàmetre. Una fresa tòrica neteja la seva part plana, és a dir, el diàmetre menys dos radis de cantonada: una fresa tòrica de 10 mm amb un radi de cantonada de 1 mm admet com a màxim 8 mm. Una fresa de planejat de plaquetes neteja el seu diàmetre de tall a la punta (DC) menys dos radis de punta, no el diàmetre més gran de la part superior del seu tall: una fresa de 45 graus amb DC 50 i una punta de 0.8 mm admet com a màxim 48.4 mm. Una operació Face nova comença amb 3 mm per a qualsevol eina, per tant definiu una amplada de tall més petita per a una fresa cilíndrica de 2 mm. Un planejat que només necessita una filera no llegeix cap amplada de tall.

**El que la part plana no abasta.** Una fresa tòrica o una fresa amb angle d'atac deixa material per sobre de Cut Z allà on la seva part plana no arriba: al llarg d'una paret, al llarg de les vores d'una cara més ampla que la part plana que només necessita una filera, i al costat d'un forat salvat per la passada. Aleshores l'operació es mostra com a incompleta, i la seva nota en dona la mida: l'amplada d'una franja, l'altura i l'amplada d'una cresta de cantonada, o l'àrea del costat dels forats. Una fresa cilíndrica de punta plana no deixa cap cresta d'aquestes.

**Rebuigs habituals:** "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool)" (l'amplada de tall deixa franges que l'eina no pot assolir); "staged facing needs a positive stepdown" (el planejat per nivells necessita una profunditat de passada positiva); "Top Z (first cut level) is below Cut Z" (Top Z, el primer nivell de tall, és per sota de Cut Z); "clearance plane not above the first cut level" (el pla de seguretat no és per damunt del primer nivell de tall); "cannot face down to Cut Z ... clear of protected 'Do not touch' ..." (no es pot refrontar fins a Cut Z sense tocar els elements protegits).

<a id="2d-contour"></a>

## 2D Contour

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/contour-tabs](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/contour-tabs)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-contour" /> }} ![Vista superior d'un perfil desplaçat seguit al voltant d'una paret.](../../../operation-paths.svg#Contour)

**Per a:** una paret, interior o exterior, seguida en un conjunt de nivells: perfils, ressalts i forats. Trieu-lo en lloc d'una caixera quan només cal tallar la paret.

**Seleccions:** cares o cadenes d'arestes tancades per a la paret; una cadena oberta es pot afegir com a límit obert.

**La pàgina Contour.** 2D Contour té una pàgina d'una sola columna, sense pestanyes. Una banda d'estat a la part superior mostra una paraula d'estat: **Never generated**, **Up to date**, **Needs regenerate**, **Review**, **Post refused**, **Failed** o **Blocked**. A sota, sis grups plegables contenen els paràmetres: **Tool and cutting data**, **Geometry**, **Heights**, **Passes**, **Lead in / Lead out** i **Accuracy and output**. Un grup plegat mostra un resum d'una línia dels seus valors, i un grup amb un problema mostra una marca d'avís. Cada fila d'altura (**Clearance**, **Retract**, **Top**, **Bottom**) mostra a sota el seu resultat com la Z en el decalatge d'origen de l'estacada; quan no es pot donar cap Z del decalatge d'origen (un WCS girat, capgirat o de peça al capçal), mostra la Z global i explica per què. **Generate**, **Apply** i **Close** són al peu de la pàgina; **Rename**, **Clear toolpath**, **Discard edits** i **Delete operation** són al seu menú de més opcions.

**Finish in this operation** (grup Passes) talla una seqüència d'acabat després de la passada de desbast. Si està desactivat, l'operació no té cap registre d'acabat. Si està activat, comença amb **Finish allowance** (`A`) de 0.25 mm (el material radial que les passades d'acabat arrenquen per damunt de **Stock to leave** `S`), **Finishing passes** (`N`) 1 (d'1 a 64) i **Spring passes** 0 (de 0 a 4).

- **Franges radials:** la franja de desbast talla a `S + A`, cada passada d'acabat `i` (`1..=N`) talla a `S + A * ((N - i) / N)` de manera que l'última passada d'acabat arriba a `S`, i cada passada de repàs repeteix aquesta trajectòria final de paret a `S`. El **Stock to leave** final (`S`) queda a la paret i al fons. Per exemple, `S = 0` mm, `A = 0.30` mm, `N = 2` i `1` passada de repàs donen els excedents de franja `0.30, 0.15, 0, 0` mm: la franja de desbast deixa `0.30` mm, la passada d'acabat 1 deixa `0.15` mm, la passada d'acabat 2 talla fins a `0` mm (`S`), i la passada de repàs repeteix aquesta trajectòria de paret de `0` mm. Amb `S = 0.10` mm i els mateixos `A`, `N` i passada de repàs, cada franja és `0.10` mm més gran (`0.40, 0.25, 0.10, 0.10`) i queden `0.10` mm de sobregruix; l'excedent d'acabat `A` és el material entre la franja de desbast i `S`, no el sobregruix final.
- **Avanç d'acabat:** **Override finish feed** (grup Tool), quan s'activa, copia el **Feed** actual a **Finish feed**, i després el manté independent de les edicions posteriors de **Feed**; si el desactiveu, les passades d'acabat i de repàs tornen a heretar **Feed**. El valor imposat es conserva a l'operació mentre la seqüència està desactivada.
- **Entrades, reculades i rebuigs:** cada franja reutilitza la configuració d'entrada i sortida de l'operació i recula fins al pla de seguretat entre franges radials. S'apliquen les restriccions existents de compensació de la fresa (G41/G42), i si una franja posterior no es pot tallar netament, l'operació es rebutja amb un missatge que l'anomena.
- **Quan cal fer servir una operació separada:** feu servir operacions de desbast i d'acabat separades quan l'acabat necessita una eina o una estratègia d'entrada diferent, i feu servir una passada d'acabat **2D Pocket (caixera)** separada per al buidatge de caixeres en lloc de repetir una trajectòria de buidatge. Apply envia els valors mitjançant la mateixa edició, que es pot desfer, que MCP, i un valor incorrecte es rebutja amb un missatge que l'anomena.

Per a un perfil DXF col·locat, cada cadena de croquis oberta té l'elecció **Centerline**, **Left** o **Right** a **Per-chain overrides**. Left i Right posen el centre de l'eina a un radi de fresa més **Stock to leave** de la cadena. La primera primitiva, en l'ordre d'importació, que pertany a la cadena en defineix el sentit. Les entitats directes precedeixen els INSERT expandits; els elements propis d'un bloc precedeixen els INSERT imbricats. La simetria s'aplica abans d'aquesta elecció. Les primitives amb sentits barrejats no tenen un únic sentit dibuixat, per tant comproveu els extrems indicats i la previsualització. Left i Right fan servir aquest sentit després de **Reverse**; canviar el paràmetre climb de l'operació canvia el sentit de tall, no el costat físic triat. Centerline manté el recorregut existent sobre la cadena. Una elecció Left/Right explícita té prioritat sobre el paràmetre Side de l'operació per a aquella cadena. Les cadenes de croquis tancades conserven les opcions Auto, Inside i Outside.

Tornar a seleccionar la geometria o canviar la geometria de partida elimina les eleccions Left/Right heretades de les cadenes que ja no estan seleccionades; Undo restaura la geometria de partida i les seves eleccions alhora. Les files Inside/Outside o Reverse antigues i inactives no tenen cap efecte. Una fila Left/Right proporcionada explícitament ha d'anomenar una cadena oberta seleccionada; altrament es rebutja amb un missatge que l'anomena, també després d'obrir un projecte. Si el perfil seleccionat no es pot llegir, CamCraft conserva les seves eleccions i informa de l'error de lectura en lloc d'esborrar-les sense avisar.

MCP fa servir el mateix paràmetre a `set_operation_geometry`: una selecció `sketch_chain` pot portar `"side":"left"` o `"side":"right"`, amb `"reverse":true` opcional. Ometeu `side`, o doneu `null`, per a una línia de centre oberta. Per a una cadena de croquis oberta, `list_features` retorna `drawn_start` i `drawn_end` en coordenades globals. Trieu Left/Right mirant des de `drawn_start` cap a `drawn_end`, i després apliqueu Reverse. Tots dos camps són null per a una cadena tancada. Els camps més antics `start` i `end` mantenen el seu ordre canònic per als clients existents i per al recorregut sense canvis sobre la línia de centre no definida; no indiquen el sentit del dibuix. Inside/Outside en una cadena oberta i Left/Right en una cadena tancada es rebutgen amb un missatge que indica el nom de la cadena. Aquestes eleccions per cadena no canvien els controls del costat del material de **Boundaries** ni s'apliquen a 2D Chamfer.

Una cadena de croquis amb costat assignat que es toca a si mateixa, que torna sobre el seu propi traçat o que té un desplaçament plegat es rebutja amb un missatge que indica el nom de la cadena. El seu recorregut principal, la penetració, les entrades i sortides i les seves prolongacions han de quedar separats de les parets tancades seleccionades i de les parets obertes amb costat assignat, a la profunditat de tall, pel radi de la fresa més **Stock to leave**. El marge de frec admès és el més petit entre 0.01 mm i la meitat d'aquest desplaçament; un contacte real continua provocant el rebuig. Una entrada o sortida que creua un altre tram d'aquesta paret es rebutja fins i tot en tasques només amb peça en brut. Les trajectòries de cadenes tancades també es comproven contra les parets obertes amb costat assignat, inclosa l'altura superior de la seva geometria de partida quan es porta al tall. Un rebuig anomena la paret i la cadena que s'està tallant, o indica que és un grup quan es tallen diversos bucles tancats en una sola passada. Les línies de centre obertes no definides no són parets i mantenen el moviment sol·licitat, però els seus talls finals també han de quedar separats d'una paret amb costat assignat de la mateixa operació. Feu servir una operació de línia de centre separada per a un encreuament intencionat. Si no hi ha cap cadena oberta amb costat assignat, el comportament existent no canvia. Les línies de centre no definides també conserven els seus missatges de rebuig existents. Els ponts i les seleccions de punt d'inici o de sortida a la geometria de partida també es rebutgen per a aquest recorregut. Les comprovacions existents de compensació control/wear per a cadenes obertes continuen aplicant-se; les entrades i sortides, els nivells de profunditat, les entrades al material i els enllaços mantenen el comportament existent. Inspeccioneu la previsualització i la trajectòria generada abans de postprocessar.

Aquestes comprovacions de paret afegides fan servir aproximacions per cordes, no la distància exacta a la corba. Els arcs CL demanen una fletxa de corda de 0.001 mm; les mostres de cadenes DXF demanen 0.0001-0.0005 mm, segons la tolerància de l'operació. Cada mostrejador limita un arc a 1024 segments. Quan s'assoleixen els errors demanats, la separació real pot ser aproximadament 0.0015 mm més petita que el resultat mostrejat, a més del marge de frec admès. En un arc molt gran, els límits del mostrejador poden fer que les seves cordes siguin menys precises. Llavors la comprovació exigeix més separació, de manera que aquest límit continua sent vàlid. Un arc d'entrada vertical (XZ o YZ) es pot rebutjar just per damunt del material, a una distància de fins al doble del seu propi error de corda. Si les cordes d'una cadena oberta amb costat assignat s'allunyen massa per comprovar el seu propi recorregut, la cadena es rebutja amb un missatge que l'anomena. Dividiu aquesta corba en arcs més curts. Una cadena tancada no es rebutja només per això, sinó únicament quan un tall amb costat assignat s'hi acosta.

Canviar la geometria importada, les capes o l'ordre de dibuix en un dibuix d'origen fa que una operació amb una cadena Left/Right quedi desactualitzada. Això inclou les cadenes que no heu seleccionat i els canvis que conserven tots els identificadors de cadena. Torneu a generar l'operació.

Amb **Do not touch**, la previsualització continua mostrant el recorregut nominal. Llegeix els elements protegits per coincidir amb la decisió de la generació; Generate comprova la trajectòria de tall que queda després que les zones protegides la retallin. En una estacada amb un decalatge d'origen inclinat, la previsualització pot mostrar un recorregut que Generate rebutja.

| Grup | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Costat | Auto (Inside, Outside); Auto pot resoldre's com a Inside a partir dels anells seleccionats, i ho indica |
| Alçades | Reculada (entre passades) | part superior de la peça en brut + 10 |
| Alçades | Profunditat de passada | 5 |
| Alçades | Excedent al fons | 0 |
| Passades | Sobregruix | 0 |
| Passades | Nombre / amplada / alçada dels ponts de subjecció | 0 / 5 / 1 |
| Lead in / Lead out | Entrada/sortida | Linear, longitud 8 (None, Arc, Tangential, Perpendicular) |
| Lead in / Lead out | Entrada | Plunge, radi d'hèlix 1 |
| Precisió i sortida | Tolerància | 0.01 |

Un pont de subjecció no ha de ser més alt que el tall. Amb els ponts activats, una alçada de pont superior a la profunditat de tall (Top Z menys Bottom Z) es rebutja amb un missatge que la indica, per exemple "tab height 14.7 mm is more than the cut depth 5 mm (top minus bottom)" (l'alçada del pont és més gran que la profunditat de tall), de manera que el salt sobre un pont mai no pot pujar més enllà del pla de seguretat.

**Posicions dels ponts de subjecció.** Per defecte, els ponts es reparteixen uniformement al voltant de cada anell tancat. Per posar cada pont on la feina ho requereix, indiqueu-ne la posició com un punt X/Y del model: a MCP, `edit_operation` amb `"params": { "tab_count": 2, "picks": { "tabs": [[10, -20], [30, 5]] } }` (el recompte ha de ser el nombre de posicions); el fitxer del projecte les desa a `picks.tabs`, i aquest fitxer es desa com a versió 104 perquè un CamCraft més antic el rebutgi en lloc de repartir els ponts uniformement. De moment, la pàgina Contour només mostra el nombre de ponts. Cada posició pertany a l'anell tancat més proper: seleccioneu a la paret o al seu costat, a una distància de la trajectòria de l'eina de tall no superior a un diàmetre i mig de l'eina més el sobregruix, i s'hi centra un pont. Cada anell al qual el recompte de ponts posaria ponts (cada anell tallat per sota de la part superior del pont; en un contornejat de tot el model, els anells de totes les bandes de profunditat) necessita almenys una posició: un anell sense cap posició podria deixar solta la seva peça, de manera que el contornejat es rebutja i la ubicació del rebuig marca aquest anell. Només un anell on no hi cap cap pont queda sencer per sota de la part superior del pont, igual que amb el recompte de ponts. Un rebuig identifica un pont pel seu número a la llista. El pont compleix la mateixa regla que un pont comptat: per sota de la part superior del pont es deixa sense tallar la seva amplada més el diàmetre de l'eina, més ample allà on una cantonada o una entrada o sortida ho requereixen per mantenir l'amplada, i mai no es desplaça. Una posició que la regla no pot respectar es rebutja amb un missatge que la indica i no es talla res: fora de tots els anells, dos ponts que se superposen o que en créixer es fusionen en un, un pont més llarg que el seu anell, un anell no tallat per sota de la part superior del pont, un pont on un altre tall talla. Un punt d'inici juntament amb posicions indicades, un contornejat inclinat (3+2), un origen de croquis DXF, els trams oberts i els elements **Do not touch** rebutgen de moment les posicions indicades; la selecció de les posicions a la finestra gràfica i una llista a la pàgina Contour arribaran en la fase següent.

**Side Auto en un anell seleccionat** llegeix la peça al nivell propi de l'anell. Mira just per sota de la part superior i just per sobre de la part inferior de l'interval d'alçades de la selecció i comprova quin costat conté material. Per tant, la vora d'un forat cec es talla des de dins, encara que el fons del forat ompli el contorn de la peça vist des de dalt. Si els dos nivells no coincideixen, o hi ha material a tots dos costats, Auto es nega amb un missatge que ho indica: "Side Auto cannot tell which side of the picked ring holds the material at Z ...: ... - set Side to Inside or Outside" (Side Auto no pot determinar quin costat de l'anell seleccionat conté el material; poseu Side a Inside o Outside). En aquest cas, definiu Side vosaltres mateixos. Si cap nivell no mostra material a cap costat (una peça de xapa), decideix el contorn de la peça.

També es rebutja un anell seleccionat en què el costat triat queda dins de la peça a tots els nivells, en lloc de tallar només el pla superior en el buit. Per exemple, Outside en la paret d'un forat: el missatge indica l'anell, la part superior de la peça i la solució: "the picked ring at (x, y) meets its wall at no level below the part top Z ...: the cutter Outside this ring stands in the part material - if the ring bounds a hole, set Side to Inside; else check the tool containment" (l'anell seleccionat no troba la seva paret a cap nivell per sota de la part superior de la peça: l'eina de tall a l'exterior d'aquest anell queda dins del material de la peça; si l'anell delimita un forat, poseu Side a Inside; si no, comproveu el límit de contenció de l'eina). Un Contour de tot el model no canvia. Quan un Contour de tot el model deixa material en brut dret entre els escombrats de dos contorns, una nota indica el lloc i l'alçada ("whole-model contour: stock stays near (x, y) between the sweeps of two outlines, up to Top Z ... - the contour does not clear it, and a thin wall there can break off"; és a dir, hi queda material en brut que el contornejat no elimina, i una paret prima en aquell lloc es pot trencar). La trajectòria de l'eina és la mateixa; elimineu aquest material en brut amb una caixera, o comproveu que la paret pot aguantar-se.

Un tram obert seleccionat en una peça talla pel seu costat sense material, amb un desplaçament igual al radi de l'eina més el sobregruix. En canvi, per a un tram seleccionat en la peça en brut, **Side** tria el desplaçament: Inside va cap a la peça en brut i Outside se n'allunya. Auto s'allunya de la peça; necessita una peça en què quin és el costat sigui clar a tots els nivells. Un costat ambigu es rebutja. Inspeccioneu la trajectòria generada abans de postprocessar. CamCraft rebutja un tram obert en què el costat sense material canvia o en què el desplaçament talla la peça que es conserva. Un tram amb la peça com a origen que no té material de la peça al costat manté un recorregut per l'eix central, i les notes de la trajectòria ho indiquen.

A **Passes**, activeu **Arc turns at corners** per arrodonir les cantonades que giren cap al costat sense material. Les cantonades que giren cap a la peça es mantenen vives, i les notes de la trajectòria les identifiquen. **Arc radius = tool radius** és el valor automàtic. Desactiveu-lo per introduir un **Arc radius**.

Una entrada **Ramp** interior baixa al llarg de l'entrada i de l'anell amb l'angle d'entrada. Si l'angle d'entrada no està definit, és de 3 degrees, independentment de l'angle d'unió. Si hi ha massa poc espai per a aquesta rampa, la trajectòria informa de la substitució i fa servir l'avanç de penetració. Llegiu les notes d'entrada generades.

En un contornejat exterior, **Ramp** també baixa al llarg de l'entrada i de l'anell fins a cada nivell. **Helix** fa servir la mateixa rampa, no una òrbita helicoidal; una nota de la trajectòria explica la substitució una vegada. El valor per defecte **Plunge** no canvia. Quan hi ha ponts de subjecció al nivell, o l'entrada i l'anell són massa curts per a l'angle de rampa, la trajectòria fa servir en canvi una penetració rasant a l'entrada i n'indica el motiu. Inspeccioneu aquestes notes i la baixada generada. Això no garanteix una rampa entre cada anell a la mateixa profunditat.

Una entrada **Arc** en un contornejat exterior baixa al costat de la paret, en un arc que acaba en la direcció del primer tall. El moviment ràpid s'atura a la **Plunge height** per sobre de la part superior de la peça en brut (2 mm per defecte), com en les altres entrades. Després, l'eina baixa fins a l'inici de l'arc amb l'avanç de penetració. L'arc complet es recorre amb l'avanç de tall, inclosa la primera part, que és molt inclinada. Per fer l'arc més lent, definiu **Entry feeds > Ramp / helix / arc feed**.

Una rampa sobre una entrada corba o en arc es manté dins la zona sense material de l'entrada quan el descens hi cap, i només continua sobre l'anell quan l'entrada és buida o massa curta. Els trams en arc de la rampa s'escriuen com a arcs helicoidals amb la tolerància de l'operació, no com moltes cordes rectes curtes; l'angle de rampa es manté en tots dos. Això substitueix la rampa anterior, que continuava fins a la paret.

Amb la compensació al control o de desgast (**In control (G41/G42)** o **Wear (G41/G42)** a **Accuracy and output > Cutter compensation > Compensation**), les entrades Ramp i Helix (**Entry > Type**) o les transicions entre nivells (**Linking > Level to level**) es rebutgen amb un missatge que les indica (`<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition> - its descent runs on the lead-in and the ring before G41/G42 engages, so the register does not apply to it; pick the Plunge or Arc <entry|level transition>, or Computer compensation`). Com que la rampa baixa al llarg de l'entrada i de l'anell abans que s'activi G41/G42, el registre de radi de l'eina de tall o de desgast del control no s'aplica a aquesta baixada, que podria tallar la paret acabada. Feu servir una entrada i una transició **Plunge** o **Arc**, o canvieu a la compensació **In computer**; no elimineu la comprovació de la compensació per obtenir una trajectòria.

**Compensació al control i de desgast en un contornejat obert.** **In control** i **Wear** també funcionen en un contornejat obert del qual es coneix el costat del material: una cadena de croquis definida com a Left o Right, una corba límit oberta amb contenció Inside o Outside, i un tram d'arestes obert seleccionat en una peça amb material al costat. Una línia central oberta no té cap paret respecte de la qual desplaçar-se i continua rebutjada amb un missatge que la indica: una cadena de croquis sense definir, una corba límit oberta sobre la seva línia central (contenció On), o un tram sense material de la peça al costat. Per a aquests casos, trieu **In computer**. G41/G42 s'activa en el camí d'entrada i G40 el cancel·la en el camí de sortida, de manera que les entrades i sortides necessiten espai: una entrada o sortida Perpendicular o Linear almenys tan llarga com el radi de l'eina o, amb una entrada o sortida Arc o Tangential, una extensió **Before lead-in** i **After lead-out** (**Lead in / Lead out > Extensions**) almenys igual al radi de l'eina cadascuna. Una entrada o sortida Linear s'estén més enllà dels extrems oberts, per on no hi ha material, de manera que una ranura oberta estreta encara permet entrar i sortir per carrils paral·lels. Els ponts de subjecció, les unions arrodonides de cantonada, **Overlap past the start**, les unions sense aixecar l'eina, les entrades Ramp i Helix i les estacades inclinades (3+2) continuen rebutjats amb la compensació al control o de desgast, igual que retallar amb **Do not touch** i una cantonada interior o un arc massa tancat per a l'eina de tall en el mode de compensació al control.

<div class="guide-pair">

![Trajectòria de l'eina d'un contornejat 2D sense entrada que penetra directament sobre la cantonada de la peça](../../../images/guide/op-2d-lead-before.png) *Abans: amb Lead definit com a None, l'entrada penetra directament sobre el contorn.*

![Trajectòria de l'eina d'un contornejat 2D amb una entrada en arc de sis mil·límetres que es corba tangencialment cap a la paret](../../../images/guide/op-2d-lead-after.png) *Després: l'entrada en arc entra tangencialment des d'una zona sense material en brut.*

</div>

**Rebuigs habituals:** "the bore is narrower than the tool - switch Side to Outside or pick a smaller tool" (el forat és més estret que l'eina: canvieu Side a Outside o trieu una eina més petita); "cannot cut the gap at (x, y): it is narrower than the tool's ... diameter" (no es pot tallar l'espai estret situat a (x, y): és més estret que el diàmetre de l'eina); "a Contour's open boundary must be an open chain" (el límit obert d'un Contornejat ha de ser una cadena oberta); "<control|wear> compensation does not ride a <Ramp|Helix> <entry|level transition>".

2D Contour admet cares i arestes **Do not touch** (grup Geometry, **Boundaries**). L'eina sencera se'n manté apartada en els talls, les entrades i sortides, les unions i les penetracions. Un tall que no se'n pot mantenir apartat es rebutja indicant-ne el nom.

**Seqüència d'acabat.** Amb **Finish in this operation** activat (grup Passades), el Contornejat talla una seqüència d'acabat en els anells tancats seleccionats, en els trams oberts seleccionats i en els orígens de model sencer i de peça en brut. La banda de desbast talla al sobregruix més el **Finish allowance**. Després, les passades d'acabat s'acosten en parts iguals fins al sobregruix, i cada passada d'acabat repetida talla al sobregruix. El fons es manté al sobregruix en totes les bandes. La banda de desbast talla amb **Feed**; les bandes d'acabat i de passades repetides tallen amb **Finish feed**, o amb Feed quan no s'ha definit cap valor propi, i els avanços d'entrada i de sortida segueixen l'avanç de la seva banda. Cada banda es planifica de nou amb les seves pròpies entrades i sortides i nivells de profunditat, i l'eina puja al pla de seguretat entre bandes. Una banda radial es talla completament, amb tots els seus anells, trams i nivells de profunditat, abans que comenci la banda següent. Una banda que no es pot tallar fa que l'operació es rebutgi indicant-ne el nom, amb la banda i la seva distància a la paret, per exemple `rough band 1 of 2 at 6.0000 mm from the wall`.

Una mateixa llista de selecció pot contenir anells tancats juntament amb trams oberts. Llavors cada banda radial talla primer els anells i després els trams, i l'eina puja al pla de seguretat entre uns i altres. Els ponts de subjecció, els elements **Do not touch**, la compensació Control o Wear (al control o de desgast), una inclinació 3+2 i un croquis DXF com a origen es rebutgen amb la seqüència, indicant-ne el nom, i no es tallen com una sola passada.

**Punt d'inici en un tram obert.** Un punt d'inici que seleccioneu en un tram obert de la peça o de la peça en brut es pren a l'extrem del tram on comença el tall. El punt és un punt del tram, no de la trajectòria de l'eina. Una selecció a l'altre extrem, al llarg del tram o en un inici que podria correspondre a dos extrems es rebutja indicant-ne el nom, i el rebuig indica l'extrem que cal seleccionar.

**Les peces illegibles es rebutgen.** Un Contornejat ja no informa d'un tall, ni de "the part is solid below it" (la peça és sòlida a sota), quan no es pot llegir una secció en profunditat de la peça. Les trajectòries de model sencer, de peça, d'evitació i seleccionades es rebutgen indicant que no es pot llegir la secció (per exemple, una closca oberta o amb una topologia que no és una varietat (non-manifold)). Un contorn exterior que, en normalitzar-se, queda en no res ja no es considera lliure. Repareu o torneu a importar el model i genereu de nou.

**Eines sense tall al centre.** Una eina que no talla al centre penetra, en una entrada o de nivell a nivell, únicament on tot el seu disc queda fora de la peça en brut declarada de l'estacada. CamCraft ho comprova contra una envolupant conservadora de la peça en brut, ampliada amb l'error de la malla de la peça en brut (una barra rodona inclou el cercle real entre les cordes de la malla). Sense peça en brut declarada, o on el disc se superposa amb l'envolupant, la penetració es rebutja indicant-ne el nom, i també es rebutja una peça en brut de la qual es desconeix la fidelitat de la malla.

**Altura d'inici de l'avanç.** El grup **Feed start** de la pestanya Lead in / Lead out (entrada / sortida), on una penetració passa de moviment ràpid a avanç, només el llegeixen el Contornejat 2D i la Caixera 2D. Qualsevol altre tipus d'operació rebutja una altura indicada, i ho fa indicant-ne el nom (`only 2D Contour and 2D Pocket read the feed-start height - set it to Auto for this operation`). **Auto** continua admès en tots els tipus. Un projecte desat amb una versió anterior amb una altura indicada en un altre tipus s'obre amb l'altura llegida com a Auto i amb una nota de càrrega que anomena l'operació.

## 2D Pocket (caixera)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
- [multiaxis/indexed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/indexed)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket" /> }} ![Vista superior de les passades que buiden l'interior d'una caixera.](../../../operation-paths.svg#Pocket)

**Per a:** buidar l'interior d'una zona tancada fins a un fons, deixant les illes dretes. **Detect pockets / slots** a la pàgina Model troba les caixeres i en crea una per fila.

**Selecció:** una cara de fons o una cadena tancada d'arestes; una cadena oberta es rebutja com a límit d'inclusió o d'exclusió.

En un perfil DXF, seleccioneu cadenes tancades o una capa del perfil. Una cadena situada dins d'una altra cadena seleccionada del mateix perfil és una illa. Les cadenes de perfils diferents no creen mai illes les unes dins les altres. Un llaç seleccionat d'un perfil que envolta una illa d'un altre perfil també buida aquesta illa. Les cadenes obertes i les cadenes que se superposen parcialment es rebutgen indicant-ne el nom quan les seleccioneu. Una caixera sobre cadenes DXF no admet inclinació. Traieu la inclinació. Definiu les altures a partir de la peça en brut, perquè un perfil DXF no té altures de model. 2D Adaptive i 2D Offset admeten les mateixes seleccions.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Passades | Estratègia | Auto (Zigzag, Waterline, Offset rings); Auto agafa Waterline per a un contorn rodó, i Zigzag en els altres casos |
| Passades | Ample de tall | 3 |
| Passades | Sobregruix | 0 |
| Passades | Càrrega òptima (% de D) | aproximadament 14.6 (l'utilitza Offset rings) |
| Passades | La passada comença a | Auto (Inside, Outside); l'utilitzen Waterline i Offset rings |
| Alçades | Profunditat de passada | 5 |
| Alçades | Excedent al fons | 0 |
| Lead in / Lead out | Entrada | Hèlix, radi 1 (Penetració, Rampa, Arc) |

**Un pas massa petit per al postprocessador.** La separació entre passades (l'amplada de tall, o el pas que dona **Optimal load**) ha de ser com a mínim de 0.001 mm, el pas més petit que pot mostrar una coordenada escrita pel postprocessador. Un pas més petit generaria moviments que s'arrodonirien a la mateixa paraula, per això es rebutja indicant-ne el nom abans de construir cap geometria ("stepover ... mm is below the 0.001 mm posting lattice", o "optimal-load step ...").

**Rampa sense angle de rampa.** Una entrada **Ramp** sense angle de rampa definit baixa a 3 graus al llarg del primer tall, mai amb més pendent. On aquesta rampa no hi cap, la substitueix una hèlix i la nota de la trajectòria ho indica. On tampoc no hi cap cap hèlix, l'operació es rebutja indicant-ne el nom ("entry refused: no ramp at the default ramp angle and no helix fits"); proveu un radi d'hèlix més petit o una altra entrada. L'entrada no penetra mai en material en brut sòlid en lloc de fer la rampa.

![Operació de caixera 2D seleccionada amb el tauler de paràmetres Passades i la trajectòria de l'eina d'una caixera de diversos nivells a la finestra gràfica](../../../images/guide/op-2d-pocket-params.png)

<div class="guide-pair">

![Trajectòria de l'eina en zigzag d'una caixera 2D amb una amplada de tall gran de quatre coma cinc mil·límetres que deixa les passades molt separades](../../../images/guide/op-2d-stepover-before.png) *Abans: una amplada de tall més gran (4.5 mm) separa més les passades.*

![Trajectòria de l'eina en zigzag d'una caixera 2D amb una amplada de tall fina d'un coma vuit mil·límetres que omple el fons de passades denses](../../../images/guide/op-2d-stepover-after.png) *Després: una amplada de tall més petita (1.8 mm) ajunta més les passades a tot el fons.*

</div>

<div class="guide-pair">

![Trajectòria de l'eina Waterline d'una caixera 2D amb una entrada de penetració vertical directa fins al fons de la caixera](../../../images/guide/op-2d-entry-before.png) *Abans: l'entrada de penetració baixa recta al llarg de Z.*

![Trajectòria de l'eina Waterline d'una caixera 2D amb una entrada en espiral helicoidal que baixa gradualment a cada profunditat de la caixera](../../../images/guide/op-2d-entry-after.png) *Després: l'entrada en hèlix baixa en espiral seguint el radi programat.*

</div>

**Pass starts at** (pestanya Passes) defineix on comença cada nivell d'anells. És la mateixa opció que a 2D Offset:

- **Auto** talla els anells des del centre de la zona cap enfora. Quan la zona té una illa i la seva vora exterior queda fora de la peça en brut tot al voltant, Auto comença a la vora exterior, com fa **Outside**. Així, un tall passant no deixa solta la tira de material en brut que hi ha entre l'illa i la vora de la peça en brut.
- **Outside** comença a la vora exterior de la zona i treballa cap endins. Amb una contenció Outside, la vora exterior és la vora de la peça en brut.
- **Inside** comença a la paret de l'illa o de la peça i treballa cap enfora.

Només les estratègies d'anells (Waterline, Offset rings) tenen un ordre d'anells. En les passades en anell al voltant d'una peça, una unió entre anells que no es pot mantenir en profunditat puja fins al pla **Between passes** (**Lead in / Lead out > Linking > Between passes**): **Clearance plane** puja fins a l'altura de seguretat, i **Retract plane** o **Keep down** puja fins al pla de reculada, i el pla s'anomena a la nota agrupada de les elevacions. Si seleccioneu **Helix**, **Ramp** o **Plunge** amb **Inside** o **Outside** a Waterline o Offset rings, es manté aquesta entrada i es genera un únic avís consultiu (`entry_not_recommended`) que recomana **Arc**. Les files de Zigzag i el mecanitzat del material restant mantenen el seu propi ordre i les seves unions anteriors. Quan hi definiu Inside o Outside, les notes de la trajectòria indiquen que l'opció no s'utilitza.

**Do not touch** també s'aplica a 2D Pocket, incloent-hi el mecanitzat del material restant. A **Geometry > Boundary > Boundaries**, trieu **Pick protected** i seleccioneu cares del model o cadenes d'arestes. Trieu **Done**, definiu **Clearance** i trieu **Apply**. La zona prohibida protegeix els llavis, el mànec i el portaeines en els talls, les entrades, les unions sense aixecar l'eina, les unions en moviment ràpid i l'elevació final fins a l'altura de seguretat. Clearance afegeix separació a **Stock to leave**. Un tall sense espai segur es rebutja indicant-ne el nom; inspeccioneu el material en brut restant al voltant dels elements protegits. L'eina MCP `set_operation_do_not_touch` defineix la mateixa protecció.

Un alleujament de cantonada planificat al qual no pot arribar cap passada no és un tall completat. Les notes de l'operació identifiquen la cantonada del límit: `corner relief at (x, y) is not cut: no pass vertex reaches the relief spur`. Cada cantonada no assolida s'anomena una sola vegada, encara que afecti diversos nivells. El material es queda en aquella cantonada. Inspeccioneu la trajectòria i canvieu l'eina, el límit o l'opció d'alleujament segons calgui; torneu a generar i verifiqueu abans de passar-la pel postprocessador.

**Entry positions (pre-drilled)** (pestanya Lead in / Lead out): el text emergent de l'interruptor diu que l'eina penetra recta per un forat pretrepat d'una operació de trepat anterior d'aquesta estacada quan el forat deixa pas lliure a l'eina fins a aquell nivell; els altres nivells mantenen el mètode Entry que hi ha a sobre.

**Avís d'ajust de l'eina en temps d'edició:** quan l'eina d'una operació 2D Pocket no té cap posició dins la regió exacta que Generate tallarà (després de restar el radi de l'eina i **Stock to leave**), CamCraft avisa en temps d'edició en lloc d'esperar un rebuig en la generació. El mateix consell apareix a la pestanya **Geometry** de l'operació a l'aplicació i com a camp `warning` de primer nivell a les respostes MCP de `add_operation`, `edit_operation`, `set_tool` i `set_operation_area` (`<op>: the tool '<tool>' is <d> wide and has no position inside the pocket[ with <leave> left on each wall]; Generate will refuse it as narrower than the tool - choose a smaller tool or less stock to leave`). L'edició s'aplica igualment i es pot desfer. No es genera cap avís quan l'eina hi cap (per exemple, amb una contenció **Outside** que talla des del buit), quan el mecanitzat del material restant està activat o quan la regió del generador no es pot construir en temps d'edició (com ara un sistema 3+2 inclinat, un WCS girat o un contorn de croquis), de manera que una caixera vàlida no rep mai cap avís a partir d'una estimació aproximada.

**Rebuigs habituals:** "pocket is narrower than the tool" (la caixera és més estreta que l'eina) (per a una banda al voltant d'una peça amb la peça en brut com a origen, el rebuig indica la banda de la peça en brut, el diàmetre de l'eina, el sobregruix per paret i, en una banda rectangular, l'amplada mínima dels costats, i suggereix una eina més petita, un marge de la peça en brut més ample o una operació 2D Contour); "stepover leaves bands the tool cannot reach" (l'amplada de tall deixa bandes on l'eina no pot arribar); una selecció que "projects to a line from above and bounds no area" (vista des de dalt es projecta en una línia i no delimita cap àrea).

Les operacions de caixera Pocket, 2D Adaptive i 2D Offset també poden utilitzar dues arestes obertes de la peça com a parets d'una banda. El contorn de la peça en brut en tanca els extrems. Les dues parets han de ser horitzontals a la mateixa alçada i han de córrer l'una al costat de l'altra sense creuar-se. **Extend past** allarga els extrems oberts de la banda seguint les parets, sense eixamplar-la. Amb una extensió zero, el centre de l'eina s'atura a un radi cap a l'interior de la vora de la peça en brut; una extensió d'almenys un radi ultrapassa aquesta vora. Es rebutgen les seleccions que barregen arestes obertes i tancades, les bandes ambigües i la contenció de l'eina On o Outside.

Una ranura cega en forma d'U pot utilitzar la cara del fons o les tres arestes de la vora. Les dues parets laterals i l'extrem tancat defineixen la ranura; el contorn de la peça en brut en tanca la boca oberta. **Extend past** obre aquesta boca més enllà de la vora de la peça en brut. Es rebutja una paret que falta, unes parets d'alçades desiguals o una boca ambigua.

**Arc turns at corners and links** aplica un arrodoniment a les cantonades de la família d'operacions de caixera. El seu camp opcional **Arc radius** pren per defecte el radi de l'eina si no s'indica. Un radi indicat ha de ser com a mínim de 0.01 mm i no més gran que el radi de l'eina. Les notes de la trajectòria informen del material que l'arrodoniment deixa a les cantonades. El mètode Trochoidal d'Adaptive rebutja aquesta opció perquè els seus bucles ja proporcionen el moviment en arc.

**Rest machining**, a **Passes**, permet que una eina més petita talli allò que ha deixat un desbast anterior. Activeu-lo, trieu **Rest stock from > Previous operations** i després **Apply**. CamCraft llegeix a cada profunditat de tall el material en brut que han deixat les operacions anteriors d'aquesta estacada; amaga les cotes introduïdes de l'eina anterior. **Rest allowance** amplia la zona de material restant perquè se superposi al tall anterior. Per exemple, feu el desbast d'una caixera amb una fresa de 12 mm i després col·loqueu a continuació una operació Pocket de 6 mm per netejar les cantonades que queden. Genereu el programa en ordre. Si les operacions anteriors no han buidat res a aquestes profunditats, es talla la caixera sencera; si no queda res, la generació indica "no rest material" (no hi ha material restant).

El mecanitzat del material restant admet Waterline, Offset rings i Zigzag; Auto utilitza Waterline. L'antiga estratègia Pocket Adaptive es rebutja. Les trajectòries de l'eina anteriors que falten o que estan obsoletes es rebutgen amb un missatge que les anomena: "generate the program in order" (genereu el programa en ordre) o "regenerate the program in order" (torneu a generar el programa en ordre). Una operació anterior suprimida que té un tall registrat també provoca un rebuig; anul·leu-ne la supressió o trieu **Entered tool**, que es fia de les cotes que escriviu en lloc de llegir els talls anteriors. El mecanitzat del material restant a partir d'operacions anteriors es rebutja en una operació de caixera Pocket inclinada; elimineu la inclinació o utilitzeu Entered tool. L'entrada pretrepada i el mecanitzat del material restant no es poden combinar; desactiveu-ne un.

**Un forat que travessa el fons no és una illa.** Un forat que s'obre a través del fons seleccionat d'una caixera es talla per sobre, no es deixa dret com una illa: un eixamplament cilíndric de fons pla sobre un forat passant es buida com a caixera amb una eina que hi cap, i a una ranura amb forats al fons no li queda cap nervi que la travessi. **Detect pockets / slots** (i l'eina MCP `detect_pockets`) només compten com a illes els anells interiors que tenen material que sobresurt per damunt del fons, i llisten els altres com a `holes`.

**Una caixera oberta es talla més enllà de la seva vora oberta.** Una operació 2D Pocket sobre un fons seleccionat ultrapassa cada vora oberta, allà on no hi ha material de la peça més enllà: el centre de l'eina va més enllà de la vora una distància de mig radi de l'eina, de manera que la fresa la sobrepassa un radi i mig i no deixa cap capa fina al llarg de la vora ni material a les cantonades on una paret s'hi troba. **Stock to leave** només s'aplica a les parets, no a la vora oberta. Una caixera tancada no canvia, i tampoc una àrea que hàgiu dibuixat vosaltres mateixos amb **Boundaries**. Una osca oberta una mica més ampla que l'eina es talla; una osca més estreta que l'eina es rebutja amb un missatge que l'anomena (igual que un fons obert seleccionat amb una cantonada interior viva de menys d'uns 84 graus). 3D Pocket aplica la mateixa regla a les cares seleccionades.

<a id="pre-drilled-entry"></a>

### Entrada pretrepada

Amb **Entry positions (pre-drilled)** activat, les operacions de caixera 2D Pocket, 2D Adaptive i 3D Pocket i l'operació de ranura Slot penetren en línia recta per un forat que ha fet una operació de trepatge Drill situada abans d'elles a la mateixa estacada. Qualsevol altre tipus d'operació rebutja l'interruptor amb un missatge que l'anomena. El forat només s'utilitza quan està provat:

- el forat trepat fa com a mínim el diàmetre de l'eina més 0.1 mm per cada costat;
- el material en brut que deixa el programa precedent està obert sota el disc de l'eina, fins al nivell on s'entra;
- el con de la punta de la broca només compta allà on és més ample que el disc.

Un forat no provat no es considera mai buit. Quan no hi ha cap forat provat (no hi ha cap operació Drill abans, la broca és massa estreta, el forat s'acaba per damunt del nivell, l'eina no talla al centre o hi ha una orientació 3+2), es manté el mètode Entry que heu triat, i una nota a la trajectòria n'explica el motiu.

- **2D Pocket:** s'utilitza el forat provat des del qual el tall pot sortir; cada nivell hi penetra.
- **Slot:** el recorregut es divideix en el punt més proper al forat: la cua es talla cap endavant i després el cap es talla en sentit invers després d'una nova entrada pel forat. Una ranura de fons rodó (un **Floor radius** superior a 0) encara no llegeix els forats i ho indica amb un missatge que l'anomena.
- **2D Adaptive:** el pla Spiral (en espiral) creix des del forat, amb el disc de l'eina com a forat inicial, i cada nivell hi penetra sense hèlix ni rampa. Això requereix un forat provat com a obert fins a l'últim nivell de tall, un centre situat com a mínim 0.05 mm dins l'àrea del centre de la fresa, una eina que talli al centre i **Pass starts at** en Auto. El mecanitzat del material restant, el mètode Trochoidal i els elements **Do not touch** encara no llegeixen els forats, i cadascun ho indica en una nota.
- **3D Pocket:** en l'esglaonat simple, cada nivell penetra per un forat que està obert fins al pla del nivell, que té el centre dins l'àrea del centre de la fresa d'aquest nivell i des del qual una corda dins d'aquesta àrea arriba al recorregut planificat sense creuar cap passada planificada. **Pass starts at** en Inside o Outside, i els nivells que cobreix un pla HSM, conserven la seva pròpia entrada a la caixera.

**Un punt d'entrada introduït manualment (2D Pocket).** Un forat que no ha fet cap operació de trepatge Drill es pot declarar a mà, mitjançant l'MCP `edit_operation` amb `links.approach.predrilled_point` (`x`, `y`, `diameter`, `bottom_z` i `hole_exists`). El punt només s'accepta amb l'elecció explícita `hole_exists: true`, que declara que el forat hi és realment, i només en una operació de caixera 2D Pocket amb l'entrada pretrepada activada. Sense aquesta elecció, en un altre tipus d'operació o amb un nombre no utilitzable, es rebutja amb un missatge que l'anomena. En generar, el punt es rebutja indicant els valors quan el diàmetre és inferior al diàmetre de l'eina més 0.1 mm per cada costat, quan el centre queda fora de la regió que talla la caixera, quan `bottom_z` és per damunt del tall més profund, quan la caixera està orientada en 3+2 o quan la columna de penetració entra en una zona protegida **Do not touch**. Un punt que supera les comprovacions s'afegeix als forats de les operacions Drill precedents; la trajectòria té una nota que anomena el punt i diu que depèn de la vostra elecció, perquè cap operació no el prova. Si s'edita el punt, la trajectòria queda obsoleta.

## 2D Adaptive

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/adaptive-pocket](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/adaptive-pocket)
<!-- catalog:examples:end -->

{{ <icon name="op-adaptive2d" /> }} ![Vista superior de passades de caixera en bucle amb un contacte radial petit.](../../../operation-paths.svg#Adaptive2D)

**Per a:** el desbast d'una caixera amb una càrrega lateral constant sobre l'eina, de manera que pot treballar a més profunditat i més de pressa del que permet una amplada de tall fixa. Trieu-lo en lloc de Pocket per a materials durs o desbast profund; és el mateix mecanisme de Pocket, amb la separació determinada per la càrrega.

**Seleccions:** com a l'operació de caixera Pocket. En un perfil DXF, s'apliquen les seleccions i els rebuigs de 2D Pocket.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Passades | Càrrega òptima (% de D) | aproximadament 14.6 |
| Passades | Sobregruix | 0 |
| Alçades | Profunditat de passada | 5 |
| Lead in / Lead out | Entrada | Helix, radi 1 |

Adaptive i Offset rings separen les passades segons **Optimal load** x el diàmetre de l'eina, no segons una amplada de tall. Una crida MCP o d'script que indiqui un `stepover` per a 2D Adaptive, o per a una operació de caixera 2D Pocket o 3D Pocket amb Adaptive o Offset rings, es rebutja amb un missatge que l'anomena: definiu `optimal_load` (amplada de tall / diàmetre de l'eina, com a màxim 0.5) i ometeu `stepover`. Una amplada de tall desada per una crida anterior no es rebutja.

Una entrada en hèlix es manté prou suau perquè la primera volta que la segueix quedi dins del límit de càrrega del planificador. Un pas més pronunciat es limita a aquest valor, i la trajectòria de l'eina ho indica ("adaptive: helix pitch held at ... mm"). Quan el límit exigeix més voltes de les que el postprocessador pot generar per a una hèlix, la caixera es rebutja amb un missatge que l'anomena; feu servir una entrada en rampa o per penetració, o un nivell més profund.

Les passades de neteja Trochoidal de 2D i 3D Adaptive es comproven respecte al límit de contacte. Si una passada de neteja supera el límit, la passada es fa automàticament en diversos esglaons de profunditat i la trajectòria de l'eina mostra un avís informatiu amb nom.

Amb **Entry positions (pre-drilled)** activat, el pla en espiral (Spiral) pot començar en un forat trepat i comprovat d'una operació Drill (trepatge) anterior de l'estacada; vegeu [Entrada pretrepada](#pre-drilled-entry).

**Method** tria entre Spiral (espiral) i Trochoidal. Trochoidal segueix els carrils mitjans de la caixera, incloses les branques paral·leles al voltant de les illes, i després neteja els racons. Amb **Method = Trochoidal**, apareixen aquests controls addicionals:

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Passades | Contacte màxim | 90 graus; el pas d'avançament es redueix per respectar aquest límit |
| Passades | Amplada del bucle | Tot l'espai disponible; opcionalment, limiteu la franja que recorren els centres dels bucles |
| Passades | Retorn | Auto: un microlift de 0.3 mm si l'altura de seguretat ho permet; si no, Retract |
| Passades | Altura del microlift | 0.3 mm quan se selecciona Microlift |
| Avanços | Avanç de retorn | Avanç de tall; opcionalment, indiqueu un altre avanç |

El contacte màxim ha de ser superior a 0 i com a màxim de 180 graus. Una amplada de bucle indicada ha de ser positiva; el canal disponible en limita l'amplada real. Un microlift per sobre de l'altura de seguretat es rebutja. Trieu Retract quan el retorn hagi de pujar més. Aquests controls no s'apliquen a l'espiral (Spiral).

**Pass starts at** (pestanya Passes) defineix on comença cada nivell de passades. És la mateixa opció que a 2D Offset:

- **Auto** és el pla que 2D Adaptive sempre ha fet servir per al tall.
- **Outside** comença a la vora exterior de l'àrea i treballa cap endins. Quan l'àrea sobrepassa la vora de la peça en brut i hi ha lloc per a una entrada fora del material, el pla adaptatiu talla la franja des de fora del material cap endins i acaba a la paret de la peça. Quan no és així (per exemple, un límit de contenció Outside que s'atura on l'eina toca la peça en brut, o una caixera tancada), els anells Offset tallen l'àrea des de la vora exterior cap endins, i les notes de l'operació ho indiquen.
- **Inside** comença al mig d'una caixera sense illes i creix cap enfora fins a la seva paret (el pla adaptatiu). Una àrea amb illes o amb una peça a dins es talla amb anells Offset des de la paret de l'illa o de la peça cap enfora, i les notes ho indiquen.

El mètode Trochoidal no té ordre d'anells: rebutja Inside i Outside.

**Do not touch** (pestanya Geometry, **Boundaries**): com a 2D Offset, amb tots dos mètodes. 2D Adaptive planifica una sola àrea per a tots els nivells, de manera que la seva zona prohibida cobreix cada nivell des del fons fins a l'altura de seguretat. Al costat d'un element protegit que és més baix que la part superior del tall, deixa més material en brut que 2D Offset, que aplica la zona prohibida nivell per nivell.

**Common refusals:** com a Pocket (caixera). Amb **Method = Trochoidal**, un valor de **Pass starts at** (inici de la passada) diferent d'Auto.

## 2D Offset

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-offset2d" /> }} ![Vista superior de passades desplaçades concèntriques dins d'una caixera.](../../../operation-paths.svg#Offset2D)

**For:** desbast d'una caixera en anells concèntrics des de la corba límit cap endins amb una amplada de tall fixa. Trieu-lo en lloc d'Adaptive quan vulgueu un patró de desplaçament uniforme en lloc d'una càrrega constant.

**Picks:** com a Pocket (caixera). **Settings:** amplada de tall 3, profunditat de passada 5, sobregruix 0, entrada en hèlix de radi 1.

En un perfil DXF, 2D Offset admet les mateixes seleccions que 2D Pocket (caixera).

**Known issue in 0.26.0:** **Inside** i **Outside** a 2D Offset poden produir talls lineals en rampa i aixecaments en lloc dels anells anivellats previstos. Inspeccioneu aquestes trajectòries abans d'executar el postprocessador; feu servir **Auto** si això afecta la feina. Aquesta nota de versió és vàlida fins que es publiqui una compilació amb les correccions.

**Pass starts at** (pestanya Passes) defineix on comença cada nivell de passades:

- **Auto** talla els anells d'una caixera tancada des del mig de l'àrea cap enfora. Aquest és l'ordre de tall que 2D Offset sempre ha seguit. Al voltant d'una peça, **Auto** selecciona Inside o Outside (vegeu més avall).
- **Outside** comença a la vora exterior de l'àrea i treballa cap endins. Cada anell queda una amplada de tall més endins que l'anell anterior. La paret de la peça es fa al final. Amb un límit de contenció Outside, la vora exterior és la vora de la peça en brut: cada nivell comença fora de la peça en brut i acaba a la paret de la peça. Feu-lo servir per evitar ranures a tota l'amplada de l'eina en la peça en brut.
- **Inside** comença a la paret de la peça o de l'illa i treballa cap enfora. Cada anell segueix les parets, i la vora exterior es fa al final.
- On s'uneixen els anells desplaçats de dos lòbuls, els anells ja no fan una passada de tall a tota amplada en la unió.
- Alguns talls encara agafen tota l'amplada de l'eina. En aquest cas, la trajectòria de l'eina mostra un avís **Pass start** (inici de la passada) que anomena el cas:
  - **Outside** en una caixera tancada: el primer anell recorre la paret de la caixera.
  - **Inside** en un límit de contenció Outside: el primer anell recorre la paret de la peça.
  - **Inside** al voltant d'una illa: el primer anell recorre la paret de l'illa.
  - Un lloc més estret que l'eina més una amplada de tall, o material en brut que la vora inicial no abasta.
- El material de dins d'un forat (el forat interior d'un ressalt buit, el material en brut de dins d'una peça en forma d'anell) comença des de la seva pròpia vora. Amb **Inside** no hi ha cap forat des d'on començar, de manera que es talla des del mig cap enfora, tal com el talla **Auto**, i una nota ho indica.
- Si els anells des del costat d'inici deixessin material sense tallar, aquesta àrea es talla en l'ordre d'**Auto**, i un avís **Pass start** (inici de la passada) indica quanta àrea haurien deixat els anells.

Quan l'àrea envolta una peça (un límit de contenció Outside), Auto, Inside i Outside tallen els mateixos anells. Els anells són desplaçaments de la peça, retallats a l'àrea que el centre de l'eina pot abastar. On s'uneixen els anells de dos costats de la peça, uns anells de farciment amb un pas més petit tallen la franja que queda entre ells. L'elecció només canvia el costat d'inici i l'ordre dels anells:

- **Inside** talla primer la paret de la peça i treballa cap enfora.
- **Outside** talla els mateixos anells en l'ordre invers. La vora exterior és la primera i la paret de la peça és l'última. Cap anell s'atura a la paret de la peça.
- **Auto** selecciona Outside quan la peça en brut és coneguda i la vora exterior de l'àrea queda fora del material en tot el seu contorn. En qualsevol altre cas selecciona Inside.

Cada tall a tota l'amplada de l'eina s'anomena a la trajectòria. Llegiu aquestes notes abans d'executar el postprocessador.

**Start** i **Exit** (grup Entry and exit) defineixen per on entra i surt cada nivell. Feu clic a **Type X Y** i escriviu les coordenades X i Y del model, o feu clic a **Pick start** o **Pick exit** i després feu clic a la finestra gràfica.

- El primer anell de cada nivell comença en el seu punt més proper al punt d'inici. Una penetració, una hèlix o una rampa baixa en aquest punt. Una entrada Arc baixa fora del material, a l'exterior de la peça en brut, i el seu arc troba l'anell en aquest punt. **Pass starts at** (inici de la passada) selecciona quin anell és el primer.
- L'últim anell de cada nivell continua fins al seu punt més proper al punt de sortida, i l'eina s'aixeca allà.
- Un punt pot estar com a màxim a 1.5 diàmetres d'eina del seu anell. Un punt més llunyà, o una entrada que no hi cap, es rebutja amb un missatge que l'anomena. El punt no es mou.
- Un 2D Offset inclinat (3+2) no admet aquests punts.

**Approach distance** (pestanya **Lead in / Lead out**, grup **Approach**) s'aplica quan **Pass starts at** (inici de la passada) és **Inside** o **Outside**. És la distància per fora de la vora de la peça en brut a la qual l'eina baixa fins a la profunditat de tall, fora del material, abans d'avançar cap al primer tall. El valor per defecte és de 2 mm, i el zero està permès. La fila està amagada per a Auto. 2D Pocket (caixera) i 2D Adaptive tenen la mateixa fila. Cada edició és un sol pas de desfer, i el fitxer de projecte conserva el valor. Els agents el defineixen com a `links.approach.approach_distance` amb `edit_operation` o `add_operation`. Un valor negatiu es rebutja amb un missatge que l'anomena: "the approach distance outside the stock must be zero or a positive length in mm".

**Unions entre anells en el pla i elevacions identificades:** en les passades d'anells Waterline i Offset al voltant d'una peça (a 2D Offset, a 2D Pocket i al recurs als anells de 2D Adaptive) amb **Pass starts at** definit com a **Inside**, **Outside** o **Auto**, els anells es mantenen a la profunditat i s'uneixen en el pla de tall. Amb **Inside** i **Outside**, on la vora de la peça en brut queda prop d'una paret corba de la peça, CamCraft llegeix la paret de la peça com una sola paret (amb una tolerància de contorn de 10 um que cobreix les diferències d'aplanament dels arcs a tots dos costats) en lloc de separar-ne trams de paret minúsculs; així s'evita elevar l'eina i travessar la peça fins a trams minúsculs i penetrar-hi al material. CamCraft demostra o bé una corda recta en avanç pel buit o per material ja tallat, o bé un recorregut per la vora de l'àrea, dins de **Max stay-down distance**, que no talla amb tota l'amplada de l'eina. L'eina només s'eleva quan no es pot demostrar cap unió en el pla, seguint **Lead in / Lead out > Linking > Between passes**: s'eleva fins a l'altura de seguretat quan **Between passes** és **Clearance plane**, o fins al pla de reculada quan **Between passes** és **Retract plane** o **Keep down**. Les elevacions s'agrupen per motiu i pla. Cada grup afegeix una nota que indica el pla (`the tool lifted to the clearance height` o `the tool lifted to the retract plane`), el nombre d'elevacions, la posició de la primera elevació i el motiu (sortir de l'àrea lliure, topar amb un utillatge Do not touch, creuar un tall planificat, tallar material en brut sense mecanitzar amb tota l'amplada de l'eina, superar la distància màxima sense retirar l'eina o no tenir cap àrea certificada). Les caixeres tancades, les files Zigzag i les espirals Adaptive conserven les unions anteriors.

**Entrada en arc en buit:** en les passades d'anells al voltant d'una peça amb **Pass starts at** definit com a **Inside** o **Outside** (o **Auto** un cop resolt), si trieu **Entry > Type = Arc** obteniu una entrada **Arc** que penetra en buit, fora de la caixa de la peça en brut a una distància igual al radi de l'eina més **Approach distance**, baixa amb avanç fins a la profunditat de tall i es mou en el pla de tall fins al primer anell amb un arc G17 tangent. **Arc radius** té per defecte el diàmetre de l'eina (`Auto`) i **Arc sweep** té per defecte 90 graus (`Auto`, fins a 90 graus); si el radi nominal no hi cap, CamCraft prova fins a quatre reduccions successives a la meitat i afegeix una nota quan utilitza un radi més petit. El radi nominal i aquests quatre radis més petits donen com a màxim cinc intents. Quan no hi cap cap entrada en buit a **Outside** amb **Arc**, la generació es rebutja amb un missatge explícit (`entry refused: no air room for an Outside entry...`) en lloc de recórrer a una hèlix o a una rampa; en una reentrada després d'una elevació sobre material, primer prova una entrada des del buit i després una penetració sobre el fons ja tallat a aquesta profunditat, i la rebutja amb un missatge explícit si cap de les dues no hi cap. L'espai en buit es determina amb tota la silueta de la peça en brut vista al llarg de l'eina, de manera que una pestanya prima d'una peça en brut modelada també compta: 2D Offset, i un 2D Adaptive que recorre als seus anells, no baixen mai a través d'ella. Quan cap entrada des del buit no arriba a la peça més enllà de la pestanya, el nivell es rebutja amb un missatge explícit ("no air room for an Outside entry"). Una pestanya en un sol costat més ampla que el cos es rebutja per a **Outside**, i un 2D Offset en **Auto** a prop d'una pestanya així també la rebutja, sense recórrer a Inside. A **Inside** amb **Arc**, quan no hi cap cap entrada en buit, CamCraft utilitza una Helix o una Ramp de substitució, que s'identifica pel nom (avís informatiu `entry_stand_in`), o bé la rebutja amb un missatge explícit si cap de les dues no hi cap.

**Avís de penetració de substitució:** a 2D Pocket i a les altres seqüències de nivells plans, quan l'entrada seleccionada (hèlix, rampa o arc) no hi cap en un nivell, la substitueix una penetració axial amb l'avanç de penetració. Aleshores l'operació porta un avís informatiu (`stand_in_dive` per MCP) que compta els nivells i indica el primer moviment; les notes de la trajectòria de l'eina indiquen on baixa cada penetració. Abans només ho deien les notes. La sortida del postprocessador no es reté, perquè el tall continua verificat. Utilitzeu un radi d'hèlix, un angle de rampa o un radi d'arc més petit, o una àrea més ampla, perquè l'entrada seleccionada hi càpiga, i una eina que pugui tallar en penetració si manteniu la substitució.

**Canvi automàtic a Arc a 2D Offset:** si canvieu **Pass starts at** d'**Auto** a **Inside** o **Outside** mentre **Entry > Type** encara és el valor per defecte **Helix**, **Entry** canvia automàticament a **Arc** quan trieu **Apply** o **Generate** (un sol pas de Desfés restaura tant **Auto** com **Helix**). El mateix canvi s'aplica a les ordres MCP `add_operation` i `edit_operation` quan s'omet `"entry"`. CamCraft conserva l'entrada que heu triat quan `"entry"` es defineix explícitament a la mateixa crida MCP, quan s'aplica una recepta de tall, quan ja s'havia triat **Plunge** o **Ramp**, quan torneu a **Auto** o quan torneu a seleccionar **Helix** després d'haver passat a **Inside** o **Outside**.

**Entrada Helix, Ramp o Plunge explícita:** els quatre tipus d'entrada (**Plunge**, **Ramp**, **Helix** i **Arc**) es poden seleccionar sempre a **Lead in / Lead out > Entry > Type**. Quan **Pass starts at** és **Inside** o **Outside** i manteniu **Helix**, **Ramp** o **Plunge**, CamCraft executa l'entrada seleccionada tal com s'ha triat (no hi ha cap substitució automàtica per una rampa sense sortida), mostra la recomanació d'Arc directament sota **Type** a la pàgina **Lead in / Lead out** de **2D Offset** i genera un avís informatiu no bloquejant durant la generació (`entry_not_recommended`: `Pass starts at <Inside|Outside>: the <Plunge|Ramp|Helix> entry is used as selected, but Arc is recommended, because an Arc entry starts in the air outside the stock where it fits and never plunges into the material`). La sortida del postprocessador no es reté per aquest avís informatiu un cop el tall està verificat.

**Do not touch** (pestanya Geometry, **Boundaries**): seleccioneu cares o cadenes d'arestes per protegir-les de qualsevol tall, penetració, rampa, hèlix, moviment sense retirar l'eina i unió en avanç ràpid, amb tot el conjunt de l'eina (llavis, mànec i portaeines). **Clearance** defineix una separació 3D addicional, a més de **Stock to leave**. Les cares i arestes protegides es mantenen ressaltades a la finestra gràfica mentre l'operació està seleccionada.

**Canvi de fitxer incompatible:** les operacions protegides requereixen la versió 73 del format de projecte. Una compilació anterior que només admet la versió 72 o anteriors rebutja el fitxer més nou. No pot obrir-lo i ignorar la protecció. Els projectes antics es carreguen sense cap selecció protegida. Conserveu una còpia antiga si heu de tornar a una compilació anterior.

**Rebuigs habituals:** els mateixos que a Caixera; seleccionar un element que ja és a la selecció de mecanitzat de l'operació o a Include boundary; o no deixar espai de tall segur al voltant d'un element protegit.

## Slot (ranura)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-slot" /> }} ![Vista superior de passades rectes entre els extrems de la ranura.](../../../operation-paths.svg#Slot)

**Per a:** una ranura recta d'una amplada determinada entre dos punts. La ranura s'introdueix escrivint les dades o s'omple a partir d'una geometria de ranura adequada que s'hagi seleccionat; **Detect pockets / slots** en pot crear una al llarg de la línia de centre d'una ranura reconeguda.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | A X, A Y / B X, B Y | (-20, 0) / (20, 0) |
| Geometry | Amplada de la ranura | 4 |
| Geometry | Prolongació més enllà d'A / Prolongació més enllà de B | 0 / 0 |
| Geometry | Radi del fons | 0 (fons pla) |
| Passades | Amplada de tall / Sobregruix | 3 / 0 |
| Passades | La passada comença a | Auto (fix) |
| Alçades | Profunditat de passada | 5 |
| Lead in / Lead out | Entrada | Plunge, radi d'hèlix 1 |

Slot talla una passada contínua a cada profunditat. Segueix la línia de centre quan l'amplada de tall és igual al diàmetre de l'eina. Un tall més ample uneix les files i acaba amb una volta al llarg de les parets.

**Línia de centre corba a partir d'un perfil DXF.** Seleccioneu una cadena oberta de línies i arcs tangents. Els extrems de la ranura es prenen dels extrems de la cadena, i l'amplada introduïda es manté. Slot i Trochoidal slot segueixen la cadena, i l'àrea mecanitzada és el canal que l'amplada escombra al llarg d'aquesta. Els casos següents es rebutgen amb un missatge que els identifica: un cantó viu a la cadena ("the picked centerline has a sharp corner"), un arc més tancat que la meitat de l'amplada de la ranura ("the picked centerline bends at a radius of ...") i una ranura més estreta que l'eina. En una línia de centre corba, encara no estan disponibles les prolongacions dels extrems, el fons rodó, les seleccions de punt d'inici o de sortida, l'entrada pretrepanada ni els girs en arc als extrems de les files. En una corba, Trochoidal slot pot rebutjar els bucles que omplen tot el canal ("the centre line turns too tightly for loops this wide"): definiu una amplada de bucle una mica inferior a la del canal.

A **Passes**, activeu **Arc turns at row ends** per arrodonir els cantons on s'uneixen les files de la ranura. **Arc radius = tool radius** és l'ajust automàtic. Desactiveu-lo per introduir un **Arc radius**. Una ranura d'una sola fila no té cap gir per arrodonir. En les ranures més amples, llegiu les notes de la trajectòria per saber quin material queda a causa de l'arrodoniment.

A Face, 2D Contour i Slot, els girs en arc estan desactivats per defecte. Un radi explícit ha de ser com a mínim de 0.01 mm i com a màxim igual al radi de l'eina.

Els camps A i B són a la seva pròpia secció **Manual** de la pestanya Geometry; Amplada de la ranura i les files de prolongació queden fora d'aquesta secció. Mentre la pestanya Geometry està oberta a l'operació, sense res seleccionat i amb Properties visible, la finestra gràfica marca A i B amb creus i dibuixa la línia que els uneix. Les marques segueixen cada edició abans que trieu Apply. Només són de visualització; l'edició confirmada és el canvi de paràmetre que es pot desfer.

**Comprovació de l'amplada i de l'excedent en editar:** en canviar **Slot width**, **Stock to leave** o **Floor radius**, es comprova l'ajust de l'eina quan confirmeu l'edició (a l'aplicació amb **Apply** i mitjançant MCP amb `edit_operation`), i el document no es modifica si l'eina no hi cap. L'espai disponible és `width - 2 * stock_to_leave`; es permet un tall per la línia de centre a tota l'amplada quan el diàmetre de l'eina és igual a aquest espai, i qualsevol eina més ampla es rebutja amb un missatge que l'anomena (`the tool '<tool>' is <d> wide and the slot is <w> wide[ with <leave> left on each wall]: choose a tool of <room> or less`, o `no tool fits - make the stock to leave smaller` quan `width - 2 * stock_to_leave <= 0`). L'edició de camps no relacionats, com ara els avanços o les altures, en una ranura estreta existent continua funcionant, de manera que les operacions antigues es poden continuar editant.

**Rebuigs habituals:** "slot is narrower than the tool" (la ranura és més estreta que l'eina); "slot width must be positive" (l'amplada de la ranura ha de ser positiva); "the tool '...' is ... wide and the slot is ... wide: choose a tool of ... or less" (l'eina '...' fa ... d'amplada i la ranura fa ... d'amplada: trieu una eina de ... o menys).

**Floor radius** crea una ranura de fons rodó (una ranura de radi), tallada amb una fresa de punta esfèrica. Zero és un fons pla. Bottom Z és el punt més baix del fons rodó: la punta esfèrica hi arriba a la línia central, i el centre de l'esfera queda un radi de l'esfera per sobre. Un radi del fons igual al radi de l'esfera dona una sola passada al llarg de la línia central a cada profunditat. Un radi del fons més gran dona fileres separades entre si com a màxim el **Stepover**. Sempre hi ha una filera a la línia central, i les fileres dels dos costats en són el reflex. Cada filera es talla fins a la profunditat on l'esfera toca el fons, i l'eina s'eleva fins a l'alçada de seguretat entre fileres. Un pas lateral més petit deixa crestes més baixes al fons. **Stock to leave** es manté a les parets i al fons rodó, mesurat perpendicularment al fons.

Als dos extrems, cada filera avança a tota la seva profunditat fins a la paret d'extrem rodona. Per tant, la secció transversal rodona continua fins a la paret d'extrem: l'extrem del fons no és una forma de revolució (esfèrica). Utilitzeu una operació 3D si la peça necessita un extrem esfèric.

Es rebutgen amb un missatge que anomena el cas: una fresa de punta esfèrica en un fons pla (els racons del fons queden sense tallar), una fresa cilíndrica plana o una fresa tòrica en un fons rodó, un radi del fons més petit que el radi de l'esfera, un radi del fons més petit que la meitat de l'amplada de la ranura, i una ranura massa poc profunda per al seu fons rodó.

Amb **Entry positions (pre-drilled)** activat, una operació de ranura (Slot) penetra per un forat que una operació de trepatge (Drill) anterior de la mateixa estacada garanteix que és obert; altrament es manté el mètode d'entrada que heu demanat, i una nota n'explica el motiu. Vegeu [Entrada pretrepada](#pre-drilled-entry).

**Extend past A** i **Extend past B** allarguen la passada més enllà de cada extrem, en la direcció de la longitud de la ranura. Els valors han de ser finits i no negatius. Les extensions també passen per les comprovacions de la peça. Una extensió dins de material que s'ha de conservar bloqueja el postprocessament.

## Trochoidal slot (ranura trocoïdal)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/slots](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/slots)
<!-- catalog:examples:end -->

{{ <icon name="op-trochoidal-slot" /> }} ![Vista superior de bucles superposats que avancen al llarg d'una ranura.](../../../operation-paths.svg#TrochoidalSlot)

**Per a:** una ranura més ampla que l'eina, buidada amb petites passades en bucle que mantenen baix el contacte de l'eina. Trieu-la en lloc de Slot en material dur o quan un tall de ranurat a tota l'amplada sobrecarregaria l'eina.

**Geometria:** s'introdueix escrivint-la, com a l'operació de ranura (Slot).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Amplada de la ranura | 16 |
| Geometry | Amplada del bucle | Tot l'espai (l'amplada menys l'eina) |
| Alçades | Profunditat de passada | 5 |
| Passades | Pas cap endavant | 1 |
| Passades | Contacte màxim | 90 deg |
| Passades | Retorn | Microlift, alçada 0.3 (o Retract) |
| Passades | Radi de suavització | 1 |
| Passades | La passada comença a | Auto (fix) |
| Avanços | Avanç de retorn | 2 x l'avanç de tall |

A cada profunditat, l'eina obre un forat d'entrada i talla bucles superposats al llarg de la ranura. Un retorn Microlift torna a recórrer l'arc que acaba de tallar a una Z una mica més alta. El tall avança en aquest ordre perquè cada bucle comenci des d'on el tall anterior ja ha retirat el material.

**El pas cap endavant més llarg.** Entre dos bucles queda una petita cresta a la paret, i la separació entre el forat d'entrada i el primer bucle és encara més ampla: en un canal ample és més ampla que un radi de l'eina. L'operació rebutja un pas cap endavant amb crestes més altes que el 6.7 % del diàmetre de l'eina (0.67 mm per a una eina de 10 mm) i indica el pas més llarg que és admissible. Un pas d'un radi de l'eina serveix per a un canal estret; un canal ample necessita un pas més curt, i en un canal molt ample no serveix cap pas cap endavant: el missatge de rebuig indica una eina més gran, o una operació de caixera (Pocket) o una Adaptive. El límit de contacte per defecte de 90 graus escurça un pas més llarg. Una nota indica la cresta quan val la pena un contornejat d'acabat.

**Rebuigs habituals:** "the channel ... is too narrow for a ... tool to loop in - cut it as a plain Slot" (el canal és massa estret perquè l'eina hi faci bucles; feu el tall com a ranura simple); "a loop width of ... leaves the channel" (l'amplada de bucle surt del canal); "forward step ... mm leaves bands the tool cannot reach (the cusp law holds at steps of at most ... mm for this tool and channel; in a very wide channel: no forward step holds - a larger tool, or a Pocket or an Adaptive, cuts it)" (el pas cap endavant deixa franges on l'eina no arriba; en un canal molt ample no serveix cap pas, i cal una eina més gran, una operació de caixera o una Adaptive); "a ... mm microlift would feed the return above the clearance plane ... use the Retract return to hop higher" (el microlift faria el retorn amb avanç per sobre del pla de seguretat; utilitzeu el retorn Retract per saltar més amunt).

<a id="slot-undercut"></a>

## Slot Undercut (contrasortida de ranura)

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-slot-undercut" /> }} ![Vista de secció de la fresa que baixa per fora de la paret, avança lateralment per sota del sostre i torna a sortir.](../../../operation-paths.svg#SlotUndercut)

**Per a:** la part d'una ranura que és més ampla a baix que a la boca: una ranura en T, un xaveter, una cua d'oreneta, una ranura rodona en contrasortida. El cap de la fresa és més ample que el seu coll, de manera que no pot baixar dins la ranura des de dalt. Baixa per fora de la paret, entra lateralment amb avanç dins la ranura a la profunditat de treball, hi talla totes les passades, en surt amb avanç pel mateix camí i només llavors s'eleva.

**Eina:** una fresa per a ranures en T, per a xaveters, de cua d'oreneta o de tipus piruleta (lollipop). A la biblioteca d'eines, el diàmetre és el del cap, la longitud de tall és l'alçada del cap, i el diàmetre i la longitud del mànec són els del coll. L'angle de la punta d'una fresa de cua d'oreneta és l'angle entre la seva cara inferior i el seu flanc (60 per a una cua d'oreneta de 60 graus). La longitud de tall d'una fresa piruleta acaba on el coll surt de l'esfera.

**Geometria:** s'introdueix escrivint-la. A i B són els extrems de la línia central de la ranura. Un Bulge de 0 és una ranura recta; qualsevol altre valor converteix la línia central en un arc d'A a B (la tangent d'una quarta part del seu angle, positiva en sentit antihorari).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | A / B | (-20, 0) / (20, 0) |
| Geometry | Curvatura (Bulge) | 0 (recta) |
| Geometry | Amplada de la contrasortida | 20 |
| Geometry | Recorregut d'entrada | 15 |
| Geometry | Amplada de la ranura del coll | 0 (res per sobre del coll) |
| Alçades | Bottom Z | el fons de la contrasortida (la punta de la fresa) |
| Passades | Ample de tall | 3 |

L'amplada de la contrasortida es mesura al punt més ample de la fresa: la vora d'una fresa per a ranures en T o per a xaveters, el cantó de la punta d'una fresa de cua d'oreneta, l'equador d'una fresa piruleta. La primera passada segueix la línia central. Cada parell de passades posteriors eixampla la contrasortida en el valor del pas lateral.

**L'amplada de tall màxima.** Slot Undercut rebutja una amplada de tall que deixa una franja entre dues passades. Una fresa per a ranures en T o per a xaveters neteja la part plana del seu fons: el diàmetre del cap de la fresa menys dos radis de cantonada, de manera que una fresa de 10 mm amb un radi de cantonada de 1 mm admet com a màxim 8 mm. Una fresa de cua d'oreneta neteja l'extrem estret del seu cap: una fresa de cua d'oreneta de 20 mm i 60 graus amb un cap de 5 mm d'altura admet com a màxim 14.226 mm. Una fresa piruleta admet com a màxim el diàmetre de la seva bola; la bola deixa crestes al fons, i una nota les indica quan són altes. Una ranura massa estreta perquè hi quedi una franja admet qualsevol amplada de tall.

El recorregut d'entrada és la distància des d'A, cap enrere seguint la línia de la ranura, fins al punt on la fresa baixa i puja. Situeu aquest punt fora de la peça en brut, o en una caixera on una operació anterior hagi fet el tall.

Feu primer el tall de la ranura per al coll, amb una operació de ranura (Slot), i introduïu la seva amplada com a amplada de la ranura del coll. Una cua d'oreneta o un xaveter obert per dalt no necessita cap ranura per al coll.

**Comprovacions que retenen el postprocessament:** un moviment en Z mentre hi ha material dins o sobre el cap de la fresa ("moves the undercut cutter in Z with material in or over its head": mou en Z la fresa de contrasortida amb material dins o sobre el cap); el coll o el portaeines dins de material per sobre del cap ("shank/ holder ... collides with the uncut stock": el mànec o el portaeines col·lideix amb el material sense mecanitzar), que és el que passa quan la ranura per al coll falta o és massa estreta; el cap o el coll dins de la peça.

**Rebuigs habituals:** "entry slot ... mm is too narrow for the ... mm cutter neck" (la ranura d'entrada és massa estreta per al coll de la fresa); "undercut width ... mm is narrower than the ... mm cutter head" (l'amplada de la contrasortida és més estreta que el cap de la fresa); "stepover ... mm leaves bands the tool cannot reach (at most ... mm for this tool, ...)" (l'amplada de tall deixa bandes que l'eina no pot assolir; s'indica el màxim per a aquesta eina); "Slot Undercut cuts with a T-slot, keyseat, dovetail or lollipop cutter" (l'operació fa el tall amb una fresa per a ranures en T, per a xaveters, de cua d'oreneta o piruleta).

**Simulació:** la vista de la peça en brut elimina la forma real del cap i del coll, de manera que la contrasortida es veu per sota del seu sostre. La comprovació del programa que s'executa abans del postprocessament llegeix la peça en brut des de dalt i deixa el material en brut d'una contrasortida tal com estava; en el seu lloc, les comprovacions anteriors avaluen la contrasortida.

## Trace

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-trace" /> }} ![Vista superior d'una trajectòria per la línia central que segueix una cadena seleccionada.](../../../operation-paths.svg#Trace)

**Per a:** fer passar el centre de l'eina exactament per les arestes seleccionades a una profunditat: ranures, línies traçades, tall al llarg d'una cadena. No s'aplica cap desplaçament d'eina, de manera que es pot utilitzar qualsevol fresa o una eina cònica.

**Seleccions:** cadenes d'arestes, obertes o tancades. **Paràmetres:** Top Z, Bottom Z i profunditat de passada (Stepdown) 5 a Heights, avanços a Feeds. No té la pestanya de passades (Passes). **Rebuig habitual:** "empty trace region" (regió de seguiment buida) quan no s'ha seleccionat res d'utilitzable.

Per marcar la peça en brut sense una peça 3D, col·loqueu un croquis sobre la peça en brut i seleccioneu el perfil, cadenes individuals o una capa. Trace i Engrave segueixen cadenes obertes i tancades i conserven els arcs circulars. L'eina s'eleva entre traços separats. La verificació comprova la marca respecte de la peça en brut i pot bloquejar el postprocessament si el tall no és segur.

**Do not touch** a **Geometry > Boundary > Boundaries** protegeix cares del model o cadenes d'arestes. Trieu **Pick protected**, acabeu la selecció i premeu **Apply**. Trace divideix els recorreguts de tall al voltant dels elements protegits i comprova les entrades, les elevacions i els enllaços en moviment ràpid respecte del conjunt complet de l'eina. **Clearance** afegeix separació; un tall completament bloquejat es rebutja amb un missatge que l'anomena. El missatge de rebuig anomena tots els elements protegits que l'eina troba, no només el primer, de manera que els podeu corregir tots d'una sola passada. No poseu el mateix element a la selecció de mecanitzat i a la de protegits.

Trace admet un **Start point** i un **Exit point**, introduïts en X i Y del model (les mateixes files que a 2D Contour) o definits mitjançant `edit_operation` d'MCP. El llaç més proper al punt d'inici es ressegueix primer, des del punt on el punt d'inici el troba; el llaç més proper al punt de sortida es ressegueix l'últim, i s'atura on el punt de sortida el troba. Una selecció només mou els punts d'inici dels llaços tancats i l'ordre dels llaços, de manera que el tall és el mateix que sense seleccions. Una selecció es rebutja, i el missatge n'indica el nom, quan és fora d'abast (a més de 1.5 diàmetres d'eina d'un llaç), quan és a la mateixa distància de dos llocs, quan un sol llaç tancat no pot contenir alhora l'inici i la sortida, i en un Trace inclinat o en un seleccionat des d'un croquis.

## Engrave

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-engrave" /> }} ![Vista superior d'una trajectòria de gravat que segueix la línia central del marcatge.](../../../operation-paths.svg#Engrave)

**Per a:** el mateix recorregut per la línia central que Trace, amb un nom propi per gravar text i marques amb una fresa en V. Trieu Engrave quan la tasca és marcar, i Trace quan és una ranura funcional; la trajectòria és la mateixa.

**Seleccions i paràmetres:** com a Trace.

**Do not touch** a **Geometry > Boundary > Boundaries** també s'aplica a Engrave. Seleccioneu les cares del model o les cadenes d'arestes protegides i definiu **Clearance** com a Trace. La trajectòria deixa buits al seu voltant i manté allunyats els llavis, el mànec i el portaeines, també en les entrades, les elevacions i les unions en moviment ràpid. Es rebutja un tall que no tingui espai segur. Trieu **Apply** per confirmar les seleccions.

Engrave admet el **Start point** i el **Exit point** de Trace, amb el mateix abast de 1.5 diàmetres d'eina i els mateixos rebuigs: el llaç més proper al punt d'inici es talla primer, des d'on el punt d'inici el troba, i el llaç més proper al punt de sortida es talla l'últim. Una selecció juntament amb elements **Do not touch**, en un Engrave de traços de croquis o en un Engrave inclinat (3+2) es rebutja, i el missatge n'indica el nom; no es descarta. Sense cap selecció, la trajectòria no canvia.

<a id="typed-text"></a>

### Text escrit

Per gravar un número de peça o una etiqueta, escriviu-lo a la pàgina Engrave. A la llista **Source**, trieu **New text…**. Sota la fila Source s'obre un formulari: el text, l'alçada de les majúscules, l'espaiat entre lletres, les coordenades X i Y de la peça en brut i l'angle. **Pick on stock** omple X i Y a partir d'un punt de la part superior de la peça en brut. **Engrave this text** col·loca el text com un perfil a la part superior de la peça en brut i el converteix en el Source d'aquesta operació, en un sol pas de desfer.

El formulari rebutja les mateixes entrades que la pàgina Stock, i indica el nom de cadascuna: un text buit, un caràcter sense glif (també les lletres minúscules), una alçada o un espaiat fora de límits, o l'absència de peça en brut. Un text rebutjat es queda al formulari perquè el corregiu.

Amb un text escrit com a Source, **Update text** canvia aquest perfil en un sol pas de desfer. Un lloc nou és un desplaçament del perfil; un text, una alçada o un espaiat nous tornen a crear el perfil amb el mateix nom. El perfil és un perfil normal de la peça en brut: apareix a **Stock → Profiles**, i una altra operació també el pot fer servir. Una actualització el canvia per a totes les operacions que el fan servir, i cal tornar-les a generar. **Close text** tanca el formulari; **Edit text** el torna a obrir. El formulari coneix els valors d'un text creat en aquesta sessió; després de tornar a obrir un projecte, trieu **New text…** per crear-ne un de nou.

## V-Carve

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-v-carve" /> }} ![Vista superior de la punta de la fresa en V que segueix la línia central d'un contorn seleccionat.](../../../operation-paths.svg#VCarve)

**Per a:** tallar lletres, logotips i altres formes tancades amb el con d'una fresa en V. La punta segueix la línia central de cada contorn seleccionat i baixa tant com ampla és la forma en aquell lloc, de manera que el con toca les dues parets alhora. Trieu-lo en lloc d'Engrave quan la forma té amplada, no només un traç.

La línia central és l'**eix medial**: els centres dels cercles que caben dins del contorn i en toquen les parets. El seu radi local i l'angle inclòs de la fresa en V determinen la profunditat de la punta per sota de Top Z. Per exemple, una fresa en V de 90 graus en un traç recte de 2 mm d'amplada necessita aproximadament 1 mm de profunditat (la trajectòria deixa un petit excedent a la paret); un traç més estret puja cap a la superfície. **Bottom Z** a **Heights** limita aquesta profunditat. Si Bottom Z és només 0.5 mm per sota de Top Z, aquest traç conserva un fons sense buidar llevat que **Flat clearing** a **Passes** estigui activat. Seleccioneu contorns tancats i una fresa en V; els rebuigs de més avall sobre l'eina i l'alçada que falta indiquen què cal corregir.

**Eina:** una fresa per fer xamfrans (fresa en V). L'angle de la punta determina el con, i el seu llavi ha de cobrir el tall més profund.

**Seleccions:** contorns tancats. La fresa en V talla dins d'ells.

Amb un model sencer com a origen, la fresa en V talla a dins del contorn que el model té a Top Z. Per a això, feu servir un model que només contingui les lletres, amb cada forat d'una lletra (com el d'una O) obert fins a la part inferior del model. Una peça que té les lletres gravades, o que té una cara plana més baixa al costat del contorn, es rebutja: el gravat tallaria la seva cara superior acabada. Trieu en canvi les arestes del gravat.

Amb la peça en brut com a origen, la fresa en V talla a dins del contorn de la peça en brut. Una peça en brut que conté una peça d'aquestes també es rebutja quan el gravat és prou fondo per arribar a la peça. El mateix passa amb una peça que té una cara inclinada o arrodonida per sobre de Bottom. El missatge indica la peça. Per gravar només el material en brut de sobre de la peça, poseu Bottom per sobre de la peça.

Una selecció sobre la peça en brut, per exemple de la seva cara superior, segueix la mateixa regla quan l'àrea seleccionada cobreix la cara superior d'una peça d'aquestes, també d'una peça seleccionada al costat de la peça en brut. Es graven les arestes del gravat i el fons al voltant de les lletres en relleu. Poseu Bottom al fons del gravat o a aquest fons del voltant: un Bottom més fondo es rebutja. La fresa en V també ha de poder seguir les parets del gravat. Quan una paret és més plana que el flanc de la fresa en V, o quan hi ha una cara abrupta al rebaix seleccionat, el V-Carve es rebutja i el missatge dona la profunditat del tall. Una fresa en V amb un angle més obert pot seguir una paret més plana. On dues parets es troben en una cantonada de la peça que apunta cap a dins del gravat, han de ser més abruptes que el flanc. Poseu Top a l'altura de la peça al costat del contorn seleccionat: quan allà la peça és més alta que Top, el flanc de la fresa en V la talla, i el V-Carve es rebutja.

La malla del model, o d'una peça dins de la peça en brut, ha de mostrar quin costat és l'exterior. Un cos amb facetes orientades en tots dos sentits, o amb una closca oberta, es rebutja, perquè se'n podria passar per alt un gravat. Un buit a la malla més ample de 0.005 mm forma una closca oberta. També es rebutja un model amb un espai buit tancat per sobre de Bottom. Repareu la malla o torneu a exportar el model, o seleccioneu les arestes del gravat. El mateix passa amb una selecció sobre la peça en brut que cobreix la cara superior d'una peça d'aquestes.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Top Z | la part superior del model (la profunditat inicial) |
| Alçades | Bottom Z | 2 per sota de Top Z (la profunditat màxima de la punta) |
| Alçades | Profunditat de passada | 5 |
| Passades | Flat clearing | desactivat |
| Passades | Floor stepover | 0.25 (només es mostra amb Flat clearing activat) |

On la forma és més ampla que el con a la profunditat màxima, la punta s'atura a Bottom Z. Flat clearing talla llavors aquest fons pla amb l'amplada de tall del fons; si està desactivat, les zones amples conserven el material que el con no abasta.

**L'amplada de tall màxima al fons.** Flat clearing rebutja una amplada de tall al fons que pugui deixar un nervi de tota la profunditat. El límit és la meitat de l'amplada que talla el con a la profunditat màxima: una fresa en V de 90 graus a 2 mm de profunditat admet com a màxim 1.990 mm. La punta aguda deixa petites crestes a cada passada lateral; una nota les indica quan són altes.

**Rebuigs habituals:** "V-Carve cuts with the cone of a V-bit - it needs a chamfer mill (V-bit)" (V-Carve talla amb el con d'una fresa en V: necessita una fresa per fer xamfrans); "the cone of ... has ... mm of flute, short of the ... mm maximum depth of this V-Carve" (el llavi del con de l'eina no arriba a la profunditat màxima d'aquest V-Carve); "floor stepover ... mm leaves bands the tool cannot reach (at most ... mm for this carving: ...)" (l'amplada de tall al fons deixa bandes que l'eina no pot abastar); "V-Carve needs Top of Part Z: set the height" (V-Carve necessita la Z superior de la peça: definiu l'altura); "this model has a flat floor ... mm under Top beside that outline" (el model té un fons pla per sota de Top al costat del contorn); "this model closes a hole of that outline under Top" (el model tanca un forat del contorn per sota de Top); "the model has a body with facets that are wound both ways" (un cos amb facetes orientades en tots dos sentits), "with an open shell" (amb una closca oberta), "with an edge that more than two facets share" (amb una aresta compartida per més de dues facetes), "with no volume" (sense volum) o "that is wound inside-out" (amb les facetes orientades al revés, cap a dins) (també un espai buit tancat per sobre de Bottom of Part Z: poseu Bottom per sobre); "the picked recess has a steep finished face that the V-bit cannot follow" (el rebaix seleccionat té una cara acabada abrupta que la fresa en V no pot seguir); "this part stands over Top of Part Z beside the picked area" (aquesta peça sobresurt per sobre de Top of Part Z al costat de l'àrea seleccionada).

<a id="2d-chamfer"></a>

## 2D Chamfer

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfer2d" /> }} ![Vista de secció del con de l'eina de xamfrà recolzat al llarg de la cara del xamfrà.](../../../operation-paths.svg#Chamfer2D)

**Per a:** matar una aresta superior amb una fresa per fer xamfrans en una sola passada: el con de l'eina es recolza sobre la cara del xamfrà. Trieu-lo en lloc de Deburr per a un xamfrà d'amplada indicada en arestes 2D.

**Seleccions:** les arestes o les cares l'aresta superior de les quals rep el xamfrà. Cal una eina cònica (de xamfrà) el con de la qual correspongui a l'angle.

Un 2D Chamfer vertical sobre llaços tancats amb un desplaçament de la punta de zero admet un **Start point** i un **Exit point**, a la pàgina de l'operació i mitjançant MCP. Cada llaç es continua tallant en un circuit complet en el seu propi sentit, amb l'entrada i la sortida al punt d'unió seleccionat. Quan les dues seleccions cauen en llaços diferents, el llaç d'inici es talla primer i el llaç de sortida, l'últim. Dos punts d'unió separats en un mateix llaç, els recorreguts oberts o mixtos, l'entrada des d'un croquis, una eina inclinada i un desplaçament de la punta es rebutgen, i el missatge n'indica el nom.

En una estacada vertical amb peça en brut, un perfil DXF col·locat o les cadenes tancades seleccionades d'un croquis poden definir l'operació sense un model de la peça. **Auto** llegeix la imbricació dins de cada perfil: els llaços exteriors són vores de ressalt i els forats són vores interiors de forat. **Inside** i **Outside** fan servir el costat del material especificat. Cada cadena seleccionada ha de ser tancada i conservar una regió no buida a la quadrícula de 0.000001 mm. Una cadena oberta o col·lapsada a la quadrícula fa que es rebutgi tota la selecció, i el missatge n'indica el nom, en lloc de desaparèixer en silenci al costat d'una altra cadena.

Un croquis no dona permís per tallar una peça que s'ha de conservar. S'apliquen les comprovacions existents del con, de l'abast, del desplaçament de la punta, de la distància de seguretat i del postprocessador. Les cadenes circulars d'un croquis fan servir un ajust d'arcs en XY limitat per la tolerància i el postprocessador pot generar G2/G3; els costats rectes continuen sent lineals. Abans de generar cap trajectòria, cada parell seleccionat es comprova en tots els desplaçaments de la punta i costats del material. Les cadenes coincidents, els contorns mostrejats en conflicte i les cadenes contingudes que comparteixen una aresta es rebutgen, i el missatge indica els dos noms. Triar un altre costat no evita la comprovació.

La comprovació fa servir els contorns mostrejats i arrodonits a la quadrícula, no les relacions exactes entre les corbes originals. Un contorn connex que en algun lloc queda estrictament fora d'una altra regió i en un altre lloc hi entra més que el marge admès del parell es rebutja, encara que la neteja booleana perdi la seva prima àrea retallada. També s'apliquen les comprovacions existents de la profunditat d'intersecció i de la penetració cap a dins. Una aritmètica de quadrícula verificada que sigui no vàlida o que es desbordi es rebutja, i el missatge n'indica el nom.

El marge admès del parell suma els errors de corda reals de les dues cadenes, els marges de l'aritmètica de col·locació i 0.000016 mm per als efectes de la quadrícula. L'error de corda sol·licitat és de 0.0001 a 0.0005 mm, però el límit de 1,024 passos (mil vint-i-quatre) pot fer que l'error real d'un arc gran sigui més gran. Amb una tolerància de 0.01, dos cercles R4 iguals tenen un marge admès d'aproximadament 0.001012884 mm; dos cercles R200 iguals, d'aproximadament 0.001898476 mm. Alguns encreuaments inferiors al marge admès continuen sent acceptats; no es detecten tots els solapaments.

El contacte i la imbricació estricta no s'accepten en tots els casos. En particular:

- Els cercles R4 que se solapen 0.0001 mm poden tenir mostres separades i passar pel postprocessador.
- Una forma dibuixada dins d'una altra, que la toca o en queda separada per un espai minúscul, es pot rebutjar quan el mostreig de qualsevol tipus de corba admès en segments rectes fa que els contorns es creuin abans de l'arrodoniment a la quadrícula. Amb una tolerància de 0.01 mm, R4 a `(0,0)` i R2 a `(1.19994,1.59992)` tenen un espai dibuixat de 0.0001 mm, però els seus contorns mostrejats es creuen i es rebutgen. No es promet cap espai màxim ni es garanteix que qualsevol espai més gran funcioni; les corbes grans que arriben al límit de 1,024 passos (mil vint-i-quatre) poden tenir errors de mostreig més grans.
- Els contactes reals i minúsculs entre arestes rectes es poden convertir, amb l'arrodoniment, en corbes límit coincidents a la quadrícula i rebutjar-se.
- Una forma de costats rectes **tal com està dibuixada** en pot tocar una altra des de dins o tenir-hi un espai positiu més petit que la quadrícula, i després quedar parcialment a fora amb l'arrodoniment. Si aquest mateix contorn connectat penetra cap a dins més que el marge admès, es rebutja. Un petit espai dibuixat es pot perdre; no s'indica el valor exacte de l'espai més gran que es pot perdre ni es dona cap garantia per a tots els contactes o formes imbricades. Això afecta l'arrodoniment a la quadrícula, a part del mostreig de corbes. Aquest límit d'arrodoniment no provoca cap rebuig nou dels contactes només exteriors ni d'una forma mostrejada que continua a dins després de l'arrodoniment.

Els casos de control de la quadrícula amb paret recta, amb aresta inclinada que es manté a dins, amb formes separades i amb formes imbricades es poden generar i passar pel postprocessador. Els casos de control d'arc amb paret inclinada també passen pel postprocessador amb la tolerància d'unió per defecte i amb una de 0.00001 mm. Un cas de control de cercles amb contacte interior en la direcció d'un eix es genera, però la incidència existent "cross in XY at shared depth" en bloqueja el pas pel postprocessador. Una inclinació interior fora de la quadrícula i un contacte interior de cercles en una direcció no mostrejada es rebutgen. Són casos de control concrets, no una promesa per a tots els dibuixos que encaixin en la mateixa descripció general. Reviseu el rebuig amb el nom indicat i el moviment generat; el fet de generar no garanteix per si sol que es permeti passar pel postprocessador.

Amb un desplaçament de punta diferent de zero, un recorregut desplaçat que se superposa a un recorregut veí seleccionat també es rebutja, i el missatge anomena la cadena; el marge del mostreig no relaxa la comprovació existent de la distància de seguretat. La prova existent de la banda de desplaçament també té un límit de quadrícula: una superposició o un espai entre bandes més petit que la quadrícula pot desaparèixer amb l'arrodoniment. Per a parets a X=0 i X=2 i un radi mínim del con de 1.0000002 mm, una superposició ideal de bandes de 0.0000004 mm queda per sota d'aquesta quadrícula. La nova comprovació de la selecció no canvia aquest límit existent. Mantingueu els paràmetres de **Boundary** als valors per defecte: el con d'un xamfrà recolza sobre la paret seleccionada, de manera que el seu recorregut no es pot desplaçar ni retallar. Aquest rebuig existent s'aplica igualment als orígens de model i de croquis; en el seu lloc, seleccioneu altres cadenes.

Mitjançant MCP, indiqueu el perfil com a origen de `add_operation`, o feu servir `list_features` i `set_operation_geometry` per seleccionar-ne els ID de cadena o de capa. El costat i el sentit continuen sent paràmetres de l'operació. Genereu i verifiqueu abans de passar pel postprocessador. En desar i tornar a obrir es conserven les cadenes seleccionades i la trajectòria. El nou terme del segell, exclusiu del xamfrà sobre croquis, fa que les trajectòries desades amb versions PR anteriors quedin obsoletes, de manera que una trajectòria antiga superposada no pot passar pel postprocessador només perquè les seves entrades no han canviat. Regenereu-la amb les noves comprovacions de selecció. El xamfrà sobre croquis també registra una vegada l'empremta de la geometria primitiva exacta de cada dibuix utilitzat. Substituir un dibuix per un altre amb el mateix nom ja no pot deixar la trajectòria antiga com a actual només perquè els ID de les seves cadenes no han canviat. Editar qualsevol altra part d'aquest mateix dibuix també pot deixar obsoleta l'operació; regenereu-la. Els ID de cadena utilitzats per a la selecció es mantenen estables. Els segells del xamfrà sobre model, del desbarbat i de les altres operacions no canvien.

Per fer el xamfrà només en una part d'un bucle d'arestes d'un model sòlid, seleccioneu una o més cadenes obertes. Les seleccions connectades formen un sol recorregut. Les cadenes separades donen recorreguts separats. L'eina de tall entra a cada recorregut i en surt pel costat en buit. Cada recorregut necessita una paret del model a la profunditat del xamfrà. Quan **Top of Part Z** queda per sobre de l'aresta seleccionada i no es troba cap paret a la profunditat del xamfrà per sota seu, el recorregut llegeix en canvi la paret just per sota de l'aresta seleccionada, i el con treballa a partir de l'alçada de la mateixa aresta. Un recorregut sense paret en cap dels dos llocs es rebutja: "the selected open chamfer edge has no model wall at the programmed chamfer depth". Per a cadenes obertes, deixeu desactivats els paràmetres de **Boundary** que donen forma a l'àrea.

**Do not touch**, a la pestanya de geometria, protegeix cares del model o cadenes d'arestes davant d'un 2D Chamfer (xamfrà). Trieu **Pick protected**, seleccioneu els elements i premeu **Apply**. **Clearance** afegeix una separació. Els altres paràmetres de Boundary continuen sense aplicar-se. El con recorre l'aresta seleccionada, de manera que aquest recorregut no es desplaça ni es retalla al voltant d'un element. Cada tall, penetració i moviment d'unió es comprova amb l'eina sencera: el con, els llavis que té a sobre, el mànec i el portaeines. El con es considera un con, no el cilindre que l'envolta. En una estacada vertical, les unions en moviment ràpid passen per sobre d'un element protegit. Un recorregut que, tot i això, s'acosta més que la distància de seguretat es rebutja amb un missatge que anomena l'element (`2D Chamfer: violates 'Do not touch' <item> at move <n> ...`) i el postprocessador no genera res. Seleccioneu cadenes obertes per fer el xamfrà només a les arestes que mantenen la distància. Una cara de la mateixa aresta xamfranada no es pot protegir: el con la talla, i el rebuig l'anomena.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Amplada del xamfrà | 0.8 |
| Geometry | Angle del xamfrà | 45° |
| Geometry | Costat | Auto |
| Geometry | Tolerància | 0.01 |

El fons no es defineix: resulta de l'amplada i l'angle. No té pestanya de passades.

**Rebuigs habituals:** "2D Chamfer rides its face on a cone - it needs a chamfer mill" (l'operació de xamfrà recolza la cara en un con: necessita una fresa per fer xamfrans); "a 45-degree chamfer takes a 90-degree cone; 'T5' has ... degrees"; "the cone of ... is ... mm of flute, short of the ... mm depth this face stands at" (el llavi del con es queda curt per a la profunditat on es troba aquesta cara).

En una passada tancada d'un origen de model, 2D Chamfer (xamfrà) escriu els arcs amb interpolació circular (G2/G3) allà on l'ajust es manté dins de la tolerància.

## Circular

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-circular" /> }} ![Vista superior de passades concèntriques que buiden una caixera circular.](../../../operation-paths.svg#Circular)

**Per a:** una caixera rodona amb un centre i un radi donats, tallada en anells, amb el fons pla o en cúpula (**Vault - dome floor**). Trieu-la en lloc de Pocket quan el cercle és una cota, no una cara del model.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Centre X / Centre Y | 0 / 0 |
| Geometry | Radi | 25 |
| Geometry | Volta - fons en cúpula | desactivat |
| Passades | Amplada de tall / Sobregruix | 3 / 0 |
| Alçades | Profunditat de passada | 5 |
| Lead in / Lead out | Entrada | Plunge, radi d'hèlix 1 |

Un Circular pla talla tots els anells d'un nivell en un sol recorregut a la profunditat, amb una entrada per a cada nivell, al primer anell de l'ordre de **Pass starts at**. La unió d'un anell amb el següent és un avanç radial en el pla de tall, que la llei dels anells demostra que està lliure, de manera que l'eina no puja ni torna a entrar a cada anell. Una unió que no es pot demostrar lliure s'aixeca, i una nota a la trajectòria n'indica el motiu. Els radis dels anells i els arcs de cada anell no canvien.

Un Circular pla admet un punt d'inici i un punt de sortida (a la pestanya de geometria, o amb un clic a la finestra gràfica). Cada punt es llegeix com una semirecta des del centre del cercle; només en compten la X i la Y. El primer anell de l'ordre de **Pass starts at** comença a la semirecta d'inici, i cada anell següent comença a la semirecta oposada. A l'últim nivell, l'últim anell talla una volta completa i després continua, en el sentit de tall, fins a la semirecta de sortida. Un punt al centre, fora del cercle, o en un Circular amb volta, o en un Circular inclinat, es rebutja amb un missatge que l'anomena. Si no es defineix cap punt, la trajectòria no canvia.

Amb una sortida **Perpendicular**, l'últim anell de cada nivell deixa la paret a l'avanç de tall, en línia recta cap al centre del cercle, abans que l'eina s'aixequi. Un anell massa petit per a la sortida no té espai per sortir de costat: allà l'eina puja recta a velocitat d'avanç des del seu propi tall, i la trajectòria ho indica. Si no es defineix cap sortida, la trajectòria no canvia.

Una unió que s'ha aixecat torna a baixar amb la rampa o l'hèlix que heu triat. Quan això no és possible, l'eina fa una penetració en lloc d'això. Si aquesta penetració entra en una columna que cap tall anterior ha buidat, la trajectòria avisa amb `EntryStandIn` (comptant cada penetració d'aquest tipus), i la nota diu "plunged into material at the plunge feed" (penetració en material a l'avanç de penetració). L'avís és informatiu: el postprocessador no queda bloquejat. Una eina que no talla al centre no fa mai aquesta penetració; les seves unions aixecades tornen a baixar amb una hèlix. Un centre que queda fora de la quadrícula de micres per una fracció de micra uneix els seus anells en el pla com qualsevol altre.

Un fons **Vault** manté l'ordre anell per anell: cada anell té la seva pròpia escala de profunditats, i Circular puja verticalment fins al pla **Clearance** definit a **Heights**, es desplaça lateralment a aquesta alçada i entra a l'anell següent. Per exemple, amb Top Z 0 i Clearance Z 10 mm, el trasllat entre anells de la volta es fa a Z 10 fins i tot quan els anells tallen per sota de Z 0. Un "clearance plane below the first cut level" (pla de seguretat per sota del primer nivell de tall) es rebutja; apugeu Clearance abans de generar.

**Rebuigs habituals:** "circle radius must be positive" (el radi del cercle ha de ser positiu); "stepover must stay within the cutter radius - the last ring could leave an uncut core" (l'amplada de tall no ha de superar el radi de l'eina: l'últim anell podria deixar un nucli sense tallar).

## Thread (rosca)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-thread" /> }} ![Vista del recorregut helicoidal de l'eina al voltant d'una rosca interior.](../../../operation-paths.svg#Thread)

**Per a:** el fresatge d'una rosca interior amb una fresa de roscar helicoidal. Trieu-la en lloc d'un cicle de roscat amb mascle de roscar per a rosques grans, materials durs o una màquina sense capçal amb roscat rígid. El pas ve determinat per l'eina.

**Seleccions:** forats, trobats amb **Detect holes**. Eina: una fresa de roscar (una eina de tipus mascle de roscar que porta el pas).

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Bottom Z | el fons propi de cada forat (substitució opcional) |
| Passades | Penetració radial per passada | 0.1 |
| Avanços | Fresatge en concordança | activat (una rosca a dretes) |

**Una rosca sota un eixamplament cilíndric** es talla des del fons de l'eixamplament cap avall, en el forat més estret que hi ha a sota. Hi ha tres casos que es rebutgen amb un missatge que els identifica, amb les coordenades X Y del forat: un forat que no baixa sense interrupció fins al fons de la rosca ("thread milling cuts only a bore it can see" (el fresatge de rosques només talla un forat que pot veure)); una rosca que s'endinsa en l'esglaó, on el forat estret té menys d'un pas de fondària per sobre del fons de la rosca; i un esglaó que queda dins del diàmetre major de la rosca, on les dents de la fresa el tallarien.

**Un forat passant** es rosca fins a la seva sortida. La fresa passa més enllà de la sortida la distància de **Break-through** (pestanya Heights). Per defecte és un pas, o un quart de l'avanç axial de la rosca per a una rosca de més de 4 entrades, perquè l'arc d'entrada puja un quart de l'avanç axial abans que comenci la rosca. Si indiqueu un Break-through més curt que aquesta pujada, l'operació té una nota que diu quina part del forat a la sortida queda sense rosca. La fresa necessita aquest espai lliure sota la peça.

**Rebuigs habituals:** "thread milling needs at least one hole" (el fresatge de rosques necessita almenys un forat); "a thread mill needs a positive pitch to time its helix against" (una fresa de roscar necessita un pas positiu per sincronitzar-hi l'hèlix); "infeed must sit between 0 and the ... mm thread depth this pitch stands at" (la penetració ha de quedar entre zero i la profunditat de rosca que correspon a aquest pas); "the thread at (...) reaches into the step ..." (la rosca s'endinsa en l'esglaó); "the step above the thread at (...) stands inside the thread's ... mm major diameter ..." (l'esglaó de sobre la rosca queda dins del diàmetre major de la rosca).

## Drill (trepatge)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/drill-overfeed](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/drill-overfeed)
- [2d/first-part](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/first-part)
- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
- [2d/qa-q01-plate](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/qa-q01-plate)
<!-- catalog:examples:end -->

{{ <icon name="op-drill" /> }} ![Vista lateral d'una cursa de trepatge axial i de la reculada.](../../../operation-paths.svg#Drill)

**Per a què:** trepatge, punteig, roscat amb mascle i mandrinatge amb cicles fixos. **Detect holes** omple la llista de forats a partir del model; una operació Drill nova comença buida i es nega a generar fins que té forats.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Pla R (aquí comença l'avanç) (`top_z` a MCP) | part superior del model + 2 mm |
| Alçades | Bottom Z | el fons propi de cada forat; **Override the hole floors** per fixar-ne un |
| Passades | Cicle | Auto: l'eina decideix (un mascle rosca, una barra de mandrinar mandrina, una broca tria segons la profunditat dins del material respecte del seu diàmetre); o bé Spot (punteig), Drill (trepatge), Peck (trepatge per picades), Tap (rigid) (roscat rígid amb mascle), Bore (mandrinat), Back bore (mandrinat posterior), Tap (floating holder) (roscat amb mascle i portaeines flotant), Ream (escariat), Fine bore (mandrinat fi), Deep peck (full retract) (picades profundes amb reculada completa), Tap (rigid, chip break) (roscat rígid amb mascle i trencament de ferritja) |
| Passades | Profunditat de picada | Auto (segons el cicle) |
| Passades | Parada temporitzada al fons | 0 s |

Eines: broca, mascle de roscar o barra de mandrinar.

A MCP (`add_operation`, `edit_operation` i `list_operation_types`), `top_z` és el pla R dels cicles de trepatge: l'alçada on s'atura el moviment ràpid i comença el moviment d'avanç, no la boca del forat. Una operació Drill nova fixa per defecte `top_z` 2 mm per sobre de la part superior del model, de manera que l'eina s'acosta separada de la cara i un mascle de roscar té recorregut d'entrada. Si fixeu el pla R a la part superior d'un forat, CamCraft igualment genera l'operació i la passa pel postprocessador, i hi afegeix una nota (`R plane on hole top:`) per avisar que no hi ha cap separació d'aproximació ni recorregut d'entrada per al mascle de roscar.

Auto mesura la profunditat de cada forat des de la seva boca, no des del pla R. L'espai buit entre el pla R i el forat no compta. Una broca fa servir el cicle Drill (`G81`) fins a un diàmetre de material, el trepatge per picades amb trencament de ferritja (`G73`) fins a quatre diàmetres, i el trepatge per picades amb reculada completa (`G83`) més enllà d'això. Trieu **Deep peck (full retract)** per obtenir `G83` en qualsevol forat, per exemple en un material enganxós que compacta les ferritges.

Trieu **Tap (rigid, chip break)** (`chip_break_tap` a MCP) per a un mascle de roscar que ha de trencar la ferritja en un forat profund o en un material que fa ferritja filosa. El mascle fa un tall d'una **Peck depth**, surt enrere de la rosca i continua tallant. Això només és segur en un control numèric que mantingui sincronitzats el capçal i l'avanç mentre el mascle recula. Per tant, mai no és automàtic, i necessita que s'introdueixi una profunditat de picada: Auto es rebutja amb un missatge que l'anomena. Només el postprocessador Fanuc l'escriu, com a `Q` a `G84` després de `M29 S`, i només amb la seva opció **Rigid tap M29 before G84** activada. Tots els altres postprocessadors rebutgen l'operació, l'anomenen en el missatge i no escriuen cap fitxer. El control numèric decideix fins on arriba cada retrocés (una distància curta o el pla R; bit 5 del paràmetre 5200 de Fanuc). La trajectòria de l'eina i la simulació mostren cada retrocés fins al pla R, que és el més llarg dels dos.

El trepatge rebutja, amb un missatge que l'anomena, una alçada de salt, un fons, una picada o un fons resolt que no sigui un valor finit, abans de planificar les picades. Un trepatge transversal (Cross Drill) també comprova cada moviment ràpid que entra en l'avanç respecte del radi de la peça en brut, i rebutja un moviment ràpid que creui el capçal o que posi el tall de la broca dins del radi de la peça en brut.

Els forats transversals són feina d'eines motoritzades: necessiten un torn o una màquina de tornejat i fresat amb torreta. En una màquina fresadora, de plasma, de raig d'aigua, de làser, d'electroerosió per fil o d'electroerosió per penetració, **Generate** rebutja un trepatge transversal (Cross Drill) i l'anomena en el missatge ("cross holes are live-tooling work - the mounted machine is a ... with no turret"). En una fresadora, **Detect holes** omet un forat radial i diu on és i què cal fer: "the ... mm radial hole at (x, y, z) along (dx, dy, dz) was skipped: the machine is a mill with no turret - drill it in a setup that faces it" (s'ha omès el forat radial: la màquina és una fresadora sense torreta; feu-ne el trepatge en una estacada orientada cap al forat).

Un trepatge transversal pot fer servir un model de fidelitat reduïda quan l'error de la seva malla deixa una tolerància de verificació positiva. CamCraft augmenta la separació, l'entrada, l'abast i la distància de seguretat del portaeines requerits per tenir en compte aquest error. També fa més estrictes les comprovacions de la peça i dels moviments ràpids radials. Si l'error consumeix tota la tolerància, torneu a importar el model amb un pressupost de facetes STEP més alt.

El cicle **Bore** (un mandrinat expandit: entrada amb avanç i sortida amb avanç ràpid) necessita que el capçal s'aturi abans de la reculada. Heidenhain, TinyG i Carvera no ho poden fer, de manera que el rebutgen, amb parada temporitzada o sense: "bore (G86) requires a spindle stop before rapid retract - expanded boring is not supported by this post; refused, not posted". El trepatge normal continua disponible en aquests postprocessadors. Trieu un altre postprocessador o un altre cicle.

La detecció de forats manté separats els forats coaxials de plaques diferents. Dos forats alineats a banda i banda d'una cavitat tancada (una paret més ampla que les parets de cada costat seu, de manera que cap eina recta no hi arriba des de cap dels dos extrems) són dos forats, cadascun cec a la cavitat, i no un sol forat passant esglaonat a través del buit.

A Drill, Bore i Thread, cada grup Start point i Exit point té un botó **Pick**: un clic en un forat escriu el centre d'aquest forat. Un clic fora de qualsevol forat no escriu res, i la línia d'estat ho indica. Una operació Drill que rosca amb mascle de roscar (**Tap (rigid)**, **Tap (floating holder)**, o Auto amb un mascle) rebutja un forat que no s'ha trepat. CamCraft llegeix la peça en brut dins del cercle del diàmetre menor de la rosca, des de dalt fins al punt més baix del mascle, i, allà on la peça en brut fa nosa, el material que hi deixen les operacions anteriors de l'estacada. Un forat que encara és tancat es rebutja amb un missatge que l'identifica, amb la seva posició, l'alçada que fa nosa i el diàmetre menor que cal trepar: "add a drilling operation of at least the ... mm minor diameter, deeper than the tap, before the tap" (afegiu abans del mascle una operació de trepatge amb almenys el diàmetre menor i més fonda que el mascle). Si abans no s'ha fet cap tall, o si el programa anterior no es pot llegir, el forat no es considera obert. En una estacada sense peça en brut mai no es considera que hi hagi buit, de manera que només el programa anterior hi pot obrir el forat. Si moveu l'operació Drill després del mascle, el mascle queda marcat com a desactualitzat.

Drill, Bore i Thread ja no informen d'un tall no desitjat dins de la peça a cada moviment quan un forat cec té un fons prim situat sobre una obertura inferior i l'eina cap dins del forat. El fons prim ja no fa que l'obertura de sota es mostri com una paret del forat. Una paret que és dins del forat, com el pla d'un forat en D, o un forat del model més estret que el declarat, continua retenint el postprocessador.

**Rebuigs habituals:** "no holes to drill" (no hi ha forats per fer-hi el trepatge); "the tip meets steel ... past the mouth, short of the ... mm asked - ... match the depth and size to the model" (la punta troba acer passada la boca, abans d'arribar a la fondària demanada; feu coincidir la profunditat i la mida amb el model); "tap leaves no thread core" (el mascle de roscar no deixa nucli de rosca); un mascle de roscar en un forat que no s'ha trepat.

## Bore (mandrinat)

<!-- catalog:examples:start -->
**Casos d'exemple**

- [2d/hole-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/hole-work)
<!-- catalog:examples:end -->

{{ <icon name="op-bore" /> }} ![Vista d'una interpolació circular dins d'un forat.](../../../operation-paths.svg#Bore)

**Per a què:** el buidatge i l'acabat d'un forat amb una fresa cilíndrica més petita que el forat. L'estratègia **Rings** talla forats amples en anells concèntrics, nivell a nivell: a cada nivell l'eina penetra al centre, uns escombrats radials obren cada banda anular i l'últim anell fa l'acabat de la paret. L'estratègia **Helical** talla un eixamplament cilíndric o un forat de fins al doble del diàmetre de l'eina sense penetració recta (vegeu més avall). Trieu Bore en lloc d'un cicle de mandrinatge de Drill quan no hi ha cap barra de mandrinar de la mida adequada.

**Selecció:** forats, trobats amb **Detect holes**.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Alçades | Profunditat de passada (pas de l'hèlix per a Helical) | 5 |
| Alçades | Bottom Z | el fons propi de cada forat |
| Passades | Estratègia | Rings (nivell a nivell) |
| Passades | Passada d'acabat repetida (només Helical) | desactivat |
| Passades | La passada comença a (només Rings) | Auto |
| Passades | Sobregruix | 0 |
| Passades | Tolerància | 0.01 |

**Pass starts at** fixa l'ordre dels anells a cada nivell. **Auto** talla del centre cap enfora i acaba a la paret. Un forat no té paret interior, de manera que **Inside** dona el mateix ordre. **Outside** talla primer l'anell de la paret i després treballa cap al centre. Cada nivell continua començant amb la penetració al centre.

**Rebuigs habituals:** "boring needs at least one hole" (el mandrinatge necessita almenys un forat); "clearance plane below a hole entry" (el pla de seguretat queda per sota de l'entrada d'un forat).

En un forat cec, l'espaiat dels anells es calcula amb l'abast de l'eina al fons, de manera que una fresa tòrica no deixa cap cresta al fons, a l'interior. Els forats petits conserven un sol anell quan les seves bandes del fons es toquen. Un pla que necessiti més de 4,096 (quatre mil noranta-sis) anells es rebutja abans de la generació; reviseu les mides del forat i de l'eina.

La pàgina de mandrinat Bore té un grup **Entry**: penetració (per defecte), **Ramp** o **Helix**. Els angles d'aproximació en rampa i en hèlix limiten cada descens. Una entrada en rampa o en hèlix funciona fins i tot en un forat només 0.025 mm més ample que l'eina. Una entrada Arc es rebutja amb un missatge que l'anomena.

Una entrada **Ramp** del mandrinat Bore fa ziga-zaga al llarg del primer escombrat radial. Un angle d'entrada sense definir significa 3 graus. Un angle d'unió definit a part no la fa més inclinada. Si l'escombrat és massa curt, la trajectòria indica que substitueix la rampa per una penetració amb l'avanç de penetració; el descens de retorn a un anell també s'indica a les notes d'entrada.

### Estratègia Helical

Definiu **Strategy** com a **Helical** a la pestanya Passes. Per a cada forat, l'eina es desplaça sobre el forat a l'altura de seguretat i baixa fins a l'altura de penetració per sobre del material. Després fa un tall en una sola hèlix contínua amb el tall de la fresa sobre la paret acabada, des d'allà fins al fons del forat. Al fons fa un cercle pla complet per eliminar l'esglaó de la rampa. A continuació se separa de la paret cap al centre i fa la reculada. La passada **Spring pass** afegeix un segon cercle al fons sense profunditat addicional. En un forat passant, l'hèlix continua més enllà del fons en la distància de sobrepassament (break-through).

La pestanya Heights anomena la profunditat de passada **Helix pitch**: el descens a cada volta de l'hèlix. **Climb milling**, a la pestanya Feeds, defineix el sentit (en concordança és antihorari, G3). L'hèlix utilitza l'avanç de rampa de la pestanya Lead-in quan n'heu definit un, o bé l'avanç de tall. Quan el límit **Engagement** de la pestanya Lead-in està activat, l'avanç de l'hèlix i l'avanç del primer cercle al fons s'escalen segons el límit, i les notes de la trajectòria ho indiquen. La passada Spring pass manté l'avanç de tall. Les unions entre nivells de la pestanya Lead-in no s'apliquen, perquè l'hèlix no té nivells.

Una sola hèlix neteja el fons només quan el tall interior de la fresa arriba al centre. Amb una fresa cilíndrica plana, el forat més gran és el doble del diàmetre de l'eina (més el doble del sobregruix): una fresa cilíndrica de Ø6 talla forats de fins a Ø12. **Detect holes** omet un forat més ample i l'anomena. Per a aquest forat, utilitzeu l'estratègia Rings o una eina més gran.

Una fresa que no talla al centre té un nucli sense tallar al seu eix (una quarta part del seu diàmetre, la mateixa regla que per a una penetració). L'hèlix talla l'eix del forat només quan el cercle de la paret es manté almenys a aquesta distància d'ell, de manera que el forat més petit per a una fresa així és el seu diàmetre més la meitat del seu diàmetre (més el doble del sobregruix): Ø9 amb una fresa cilíndrica de Ø6. Una eina que talla al centre no té aquest límit.

**Pass starts at** (on comença la passada) no s'aplica a l'estratègia Helical, perquè amb una hèlix per forat no hi ha cap ordre d'anells. Manteniu-lo a **Auto**.

Exemple: un eixamplament cilíndric de fons pla per a M6, de Ø11 x 7 de profunditat, amb una fresa cilíndrica plana de Ø6 i un pas d'hèlix d'1 mm. L'eina comença l'hèlix 2 mm per sobre del material (l'altura de penetració per defecte) i fa nou voltes fins al fons. Després fa un tall circular al fons.

**Rebuigs de l'estratègia Helical:** "the ... mm hole at (...) is too wide for one helix with a ... mm cutter: the helix leaves a ... mm core at the floor" (el forat és massa ample per a una sola hèlix amb aquesta fresa: l'hèlix deixa un nucli al fons); "the helix in the ... mm hole at (...) descends at ... deg, steeper than 15 deg: set the stepdown (the helix pitch) to ... mm or less" (l'hèlix baixa amb massa pendent: reduïu la profunditat de passada, és a dir, el pas de l'hèlix) (el valor s'arrodoneix cap avall, de manera que el podeu escriure tal com es mostra). Una hèlix amb un pendent de més de 15 graus s'acosta a una penetració. Això passa en un forat només una mica més ample que l'eina. "the ... mm hole at (...) is too small for a helix with a ... mm cutter that is not centre-cutting" (el forat és massa petit per a una hèlix amb una fresa que no talla al centre); "Pass starts at ... is not available with the Helical strategy" (l'opció d'inici de la passada no està disponible amb l'estratègia Helical).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-2d.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-2d.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
