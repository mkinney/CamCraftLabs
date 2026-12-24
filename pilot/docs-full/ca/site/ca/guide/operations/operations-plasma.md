+++
title = "Tall per plasma"
description = "L'operació Plasma Profile: solc de tall, sentit de tall, entrades i sortides, forats petits, la taula de plasma i el postprocessador que necessita, i els rebuigs que és més probable que trobeu."
weight = 5
aliases = ["guide/operations-plasma/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-plasma.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència de **Plasma Profile** i **Center Punch** al grup **Plasma** de la cinta d'[operacions](@/guide/operations/_index.md). Per a les pestanyes i el que selecciona un clic, consulteu aquella pàgina; per saber què significa un rebuig en general, consulteu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (polzades en un document en polzades) i els avanços en mm/min (in/min).

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

## La màquina, l'eina i el postprocessador

**Una taula de plasma.** El Perfil de plasma necessita una estacada amb una màquina que sigui una taula de plasma, com ara la **Tormach 1300PL** integrada; es rebutja una fresadora, un torn o una màquina de tornejat i fresat (amb eines motoritzades) ("a Plasma Profile operation is plasma cutting work; the setup's machine is a ... - mount a plasma table first", és a dir, l'operació Perfil de plasma és un treball de tall per plasma i cal muntar primer una taula de plasma). Al seu torn, una taula de plasma no admet cap altre tipus de treball ("... the setup's machine is a plasma table, which cuts only plasma operations (a Plasma Profile)", és a dir, la taula de plasma només talla operacions de plasma).

**Una torxa.** L'eina és una torxa de plasma, i el seu diàmetre és l'amplada del solc de tall. Qualsevol altra cosa es rebutja ("a plasma profile mounts a plasma torch, not a ... - its diameter is the kerf width", és a dir, un perfil de plasma munta una torxa de plasma); una torxa no indica cap valor de rpm ("a plasma torch turns no spindle - its rpm must be 0 ...", és a dir, una torxa de plasma no fa girar cap capçal).

**Un postprocessador de plasma.** El postprocessador **Tormach PathPilot Plasma** serveix per a les taules de plasma, i només per a elles. La comprovació de màquina verifica el recorregut i l'avanç en X/Y respecte de la taula, i rebutja una paraula de capçal, un moviment inclinat o girat, o més eines de les que admet la taula. Z és l'elevador de la torxa: el control numèric defineix l'alçada de perforació i de tall, de manera que la profunditat de tall i el recorregut en Z no es comproven, i la simulació 3D del material en brut no s'executa per a una torxa. En canvi, el tall passant es comprova amb les regles del plasma en el filtre del postprocessador (vegeu més avall).

## Plasma Profile (perfil de plasma)

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-plasma-profile" /> }} ![Vista superior del recorregut de la torxa des d'un punt de perforació al llarg de l'entrada i del perfil exterior de la placa.](../../../operation-paths.svg#PlasmaProfile)

Plasma Profile admet un punt d'inici i un punt de sortida. La perforació es fa a l'entrada que arriba al punt d'inici. La sortida i l'apagada de la torxa són al punt de sortida. Una selecció que no pot complir una regla del plasma es rebutja indicant-ne el nom.

<a id="stored-torch-recipes"></a>

### Receptes de torxa desades

Una torxa de plasma pot desar receptes de dades de tall segons el material i el gruix exacte de la placa. Cada recepta indica el seu avanç de tall i el seu solc de tall. També pot contenir les alçades de tall, de perforació i de transferència, el retard de perforació, el percentatge i la parada temporitzada del salt del bassal fos, l'amperatge, la tensió de l'arc, la capacitat de perforació i un indicador d'inici per la vora. Els valors opcionals en blanc signifiquen que s'usa la taula pròpia del control numèric; no se subministra ni es dedueix cap valor de taules de tall.

Les receptes s'introdueixen mitjançant un projecte, una biblioteca d'eines o una definició d'eina per MCP. L'editor d'eines les conserva, però encara no té cap editor de receptes. **Les receptes desades encara no defineixen paràmetres d'operació, trajectòries de l'eina ni la sortida del postprocessador.** Continueu definint explícitament l'operació o la taula del control numèric.

Una recepta incorrecta es rebutja indicant el nom de l'eina. El gruix, el solc de tall i l'avanç han de ser positius. Les entrades duplicades de material i gruix es rebutgen. Una placa més gruixuda que la capacitat de perforació indicada requereix un inici per la vora. El material tot sol no selecciona mai una recepta de gruix, i no s'usa el gruix més proper.

### Paràmetres de l'operació

**Per a:** tallar peces de placa plana: un tall passant per contorn, amb el solc de tall desplaçat cap al costat del retall, entrades i sortides en arc, els forats abans del contorn exterior que allibera la peça i un tall més lent amb perforació al centre per als forats petits.

**Seleccions:** els contorns tancats i els recorreguts oberts que s'han de tallar, a la pestanya Geometry. Sense seleccions, talla la silueta passant del model. Un contorn tancat es talla amb el solc de tall al costat del retall; un recorregut obert es talla sobre la seva línia central, sense costat de solc de tall i sense entrades ni sortides.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Amplada del solc de tall | Torxa: el diàmetre de la torxa |
| Geometry | Compensació | A l'ordinador (trajectòria desplaçada); o al control numèric (G41/G42) |
| Geometry | Sentit | Exterior CW, forats CCW; o invertit: exterior CCW, forats CW |
| Alçades | Altura de seguretat (torxa apagada) | 25 per sobre de la part superior del material en brut |
| Alçades | Cara superior de la placa / Cara inferior de la placa | part superior del model / part inferior del model |
| Alçades | Alçada de perforació / Alçada de tall | Control numèric (en blanc) |
| Passades | Forat petit per sota de | 32 |
| Passades | Avanç dels forats petits | 65 % |
| Passades | Sobrecremada | 0 |
| Passades | Subjecta amb ponts | desactivat |
| Lead in / Lead out | Longitud d'entrada / Longitud de sortida | 5 / 3 |
| Avanços | Avanç de tall / Retard de perforació | AutoFS (en blanc: la taula de materials del control numèric) |

**Solc de tall.** La trajectòria és la del centre de la torxa: cada moviment amb la torxa encesa es manté separat de la peça mitja amplada del solc de tall, al costat del retall. Amb **In control**, el postprocessador escriu el contorn de la peça amb G41/G42 i deixa que el control numèric el desplaci; necessita entrades i sortides rectes de longitud com a mínim igual al radi del solc de tall.

**Sentit.** Per defecte, els contorns exteriors es recorren en sentit horari i els forats en sentit antihorari, de manera que el cantell en esquadra de l'arc queda a la peça i el cantell bisellat al retall. **Reversed** inverteix tots dos, i la trajectòria ho indica.

**Entrades i sortides.** Arcs al costat del retall. Una entrada o sortida sense espai al costat de la peça s'escurça, i la trajectòria ho indica ("lead-in shortened to ... mm - the stated ... mm found no room beside the part", és a dir, l'entrada s'ha escurçat perquè no hi havia espai al costat de la peça). L'espai es comprova al llarg de tota l'entrada o sortida, corda a corda, de manera que no es travessa mai una peça veïna estreta situada entre dos punts d'aquesta: l'entrada o sortida s'escurça, o es rebutja indicant-ne el nom quan no hi cap cap longitud. La mateixa comprovació s'aplica a les entrades i sortides de raig d'aigua i de làser, a l'entrada dels forats petits i a la línia de perforació.

**Forats petits.** Un forat de menys de **Small hole below** d'amplada, o de menys d'1.5x el gruix de la placa, té l'entrada des de prop del seu centre, no té sortida (en lloc d'això, la **Overburn** continua més enllà de l'inici) i es talla a **Small hole feed** de l'avanç de tall.

**Ponts de subjecció.** **Hold with tabs** deixa interrupcions sense tallar de **Tab width** que subjecten una peça a la placa, de manera que no es pugui inclinar cap amunt contra la torxa. **Automatic tabs** distribueix un nombre de ponts, o un pont a cada separació, de manera uniforme al voltant de cada contorn exterior, lluny de les cantonades vives. Amb una separació, cap tall entre dos ponts no és més llarg que la separació: si un pont s'ha d'apartar d'una cantonada, CamCraft n'afegeix un més. Una posició de pont s'aplica al contorn més proper al seu X, Y. Un ajust específic de contorn dona al contorn més proper al seu punt els seus propis ponts automàtics, o cap. Un contorn amb ponts es talla per trams: la torxa s'apaga a cada pont i es torna a encendre després d'aquest, amb entrades i sortides rectes. Un pont en un forat petit, o en un contorn amb un punt d'inici o de sortida, es rebutja indicant-ne el nom. Cada tram pren les longituds d'entrada i de sortida del seu contorn, inclòs l'ajust específic d'entrada i sortida; un estil d'entrada o sortida que passaria per sobre del pont es col·loca perpendicular al tall. Amb un inici per la vora, cada tram comença pel seu compte fora de la vora de la placa, i un tram al qual no arriba cap trajectòria recta des de la vora de la placa es rebutja indicant-ne el nom.

**Suprimir un pont de subjecció automàtic.** Les files de ponts de subjecció de la pestanya Passes mostren **Suppress an automatic tab** mentre un contorn té ponts de subjecció automàtics. Doneu-li un punt: el pont automàtic el centre de l'obertura del qual és més a prop d'aquest punt, dins de l'amplada del pont més el radi del solc de tall, se suprimeix, i els altres ponts mantenen la seva posició. **Remove suppressed tab** torna a treure el punt. Un punt que no indica cap pont automàtic, dos punts que indiquen el mateix pont, un punt que no és finit i una supressió en una operació sense ponts automàtics es rebutgen amb un missatge que els anomena. L'MCP `edit_operation` defineix la llista amb `{"tabs": {"suppress": [[x, y]]}}` i la buida amb una llista buida.

**Moure els ponts de subjecció automàtics.** **Automatic tabs start offset** (pestanya Passes, es mostra mentre un contorn té ponts de subjecció automàtics) mou el primer pont automàtic de cada contorn aquesta distància al llarg del seu tall, en sentit antihorari, des del punt mitjà de l'aresta més llarga del contorn. Els altres ponts segueixen amb el mateix pas, i el nombre de ponts no canvia. El desplaçament dona la volta al contorn, i cada pont continua apartant-se d'una cantonada viva o d'un pont manual com abans. 0 (el valor per defecte) col·loca els ponts on eren sempre. Un valor que no és un nombre, un valor negatiu, un valor superior a 100000 mm i un desplaçament sense ponts automàtics es rebutgen amb un missatge que els anomena. L'MCP `edit_operation` el defineix amb `{"tabs": {"start_offset": 10}}`.

**Bucles de cantonada i sobretall.** Cada cantonada exterior que fa girar el tall un angle indicat o més pot rebre un bucle al material de rebuig, en forma de triangle o d'arc: el tall continua recte més enllà de la cantonada, gira al material de rebuig i torna sobre l'aresta següent, de manera que la torxa no s'alenteix ni s'entreté sobre la peça a la cantonada. **El sobretall** continua el tall de cada contorn tancat més enllà del seu inici; la sortida parteix del final del sobretall. Tots dos es defineixen a través de l'MCP (`corner_loops` amb `min_angle`, `size` i `shape`, i `overcut` en mm); la pestanya Passes no els mostra. Cada bucle es comprova contra la peça i les peces veïnes, engrandides amb el radi del solc de tall. Un bucle sense espai s'escurça (quatre intents en total, primer la mida indicada), i les notes de la trajectòria ho diuen; si cap intent hi cap, l'operació es rebutja amb un missatge que l'anomena. La nota de la trajectòria dona l'abast màxim dels bucles col·locats: comproveu-lo respecte a la vora de la placa i les brides. Tots dos es rebutgen amb la compensació **In control**. Un contorn amb ponts de subjecció no admet cap bucle ni cap sobretall, i un forat petit no admet cap bucle (un forat petit conserva **Overburn**). Un punt de sortida de plasma ha de ser al final del sobretall o més enllà.

**Regles de trajectòria i punts d'acció.** Unes files de la pestanya Passes i de la pestanya Lead in / Lead out mostren i editen regles que canvien l'avanç al llarg del tall. Cada regla és una fila amb interruptor; les seves files només es mostren mentre està activada, i un factor d'avanç es mostra com a percentatge de l'avanç de tall.

- **Lock THC on small holes** bloqueja el control d'altura de la torxa als forats petits.
- **Corner rule:** una cantonada per sota de **Corner under angle** es talla a **Corner feed**, des de **Corner before** abans de la cantonada fins a **Corner after** després d'ella, amb un **Corner THC lock** opcional. **Corner dwell** (desactivat per defecte) atura la torxa encesa a cada cantonada d'aquest tipus durant **Corner dwell time**, de 0.001 a 60 s. El postprocessador de plasma Tormach PathPilot hi escriu `G4 P<seconds>`; un postprocessador que no pot escriure una parada temporitzada la rebutja amb un missatge que l'anomena. Una parada temporitzada a les cantonades no es combina amb els bucles de cantonada.
- **Cut end rule:** l'última **Cut end distance** d'un tall s'executa a **Cut end feed**, amb un bloqueig opcional.
- **Lead-in rule** (pestanya Lead in / Lead out): l'entrada s'executa a **Lead-in feed**, amb un bloqueig opcional.
- **Action points:** **Add action point** dona un punt (X, Y), una longitud, un factor d'avanç, un bloqueig THC i un nom de senyal opcional (A-Z, 0-9, `_`). El punt actua sobre el tram del tall més proper a la seva posició, al llarg de la seva longitud. Es conserven com a màxim 256 punts; **Remove action point** n'esborra un.

Les regles necessiten el desplaçament del solc de tall calculat per l'ordinador, no G41/G42. Apply les desa com una sola edició que es pot desfer.

**Altures i avanços.** Un sol tall passant a la cara superior de la placa; no hi ha passos de profunditat. Les altures, l'avanç i el retard de perforació deixats en blanc queden a càrrec del control numèric (AutoFS); un valor indicat ha de ser positiu ("a stated feed must be positive - leave it blank for the controller's" (un avanç indicat ha de ser positiu; deixeu-lo en blanc per usar el del control numèric)).

**Les lleis del plasma.** La generació rebutja qualsevol moviment amb la torxa encesa el solc de tall del qual arribaria a la peça, i qualsevol vora a la qual el solc de tall no pot arribar mai. Al filtre del postprocessador, l'ordre de tall i l'encreuament de talls provoquen un rebuig; un encreuament amb el solc de tall i una bolcada de la peça donen un avís, i s'anomenen a la línia:

- "contour C...: move ... would carry the kerf into the part near X... Y...
  - refused" (el moviment portaria el solc de tall dins de la peça: rebutjat);
- "contour C...: the torch never comes within a kerf of the part edge near X... Y... - a slot, notch or keyway narrower than the kerf (... mm) is bridged by the offset, not cut; widen it past the kerf or use a narrower kerf" (la torxa no arriba mai a menys d'un solc de tall de la vora de la peça; una ranura, una osca o un xaveter més estret que el solc de tall queda saltat pel desplaçament i no es talla; eixampleu-lo més que el solc de tall o useu un solc de tall més estret);
- "cut order: contour C... is cut after contour C..., which encloses it - a hole after its outline (or an island after its hole) cuts into a part already freed" (ordre de tall: un contorn es talla després del contorn que l'envolta; un forat després del seu contorn exterior, o una illa després del seu forat, talla en una peça ja alliberada);
- "cut crossing: contour C...'s cut crosses contour C...'s - the kerf runs through a part already cut" (encreuament de talls: el tall d'un contorn encreua el d'un altre; el solc de tall travessa una peça ja tallada);
- "kerf crossing: contour C... comes within a kerf of contour C...'s cut - the torch height control can dive into the open kerf" (encreuament amb el solc de tall: un contorn passa a menys d'un solc de tall del tall d'un altre; el control d'altura de la torxa pot enfonsar-se dins del solc de tall obert).

Els dos avisos no aturen el postprocessador. Verify llista cadascun com una incidència del tipus `plasma_kerf_crossing` o `plasma_tip_up`, amb `blocks_post: false`. El mateix text és als avisos de l'operació. Llegiu-los abans d'executar el postprocessador: un resultat net de la verificació no vol dir que no hi hagi avisos de plasma.

**Rebuigs habituals:** "plasma profile: no contour to cut" (perfil de plasma: cap contorn per tallar); "picked contour ... crosses itself - a cut path cannot cross its own kerf" (el contorn triat s'encreua amb ell mateix; una trajectòria de tall no pot encreuar el seu propi solc de tall); "picked contour ... has no area (a zero-length or collinear ring) - there is nothing to cut around" (el contorn triat no té àrea; no hi ha res al voltant del qual tallar); "control compensation (G41/G42) needs a straight lead-in of at least the kerf radius (... mm) - the control builds the offset over it; the lead-in is ... mm" (la compensació al control numèric necessita una entrada recta d'almenys el radi del solc de tall; el control numèric hi construeix el desplaçament); "the clearance plane (...) must stand above the cut plane (...)" (el pla de seguretat ha de quedar per sobre del pla de tall); "plasma profile: the plate's bottom (...) stands above its top (...)" (perfil de plasma: la cara inferior de la placa queda per sobre de la superior).

## Center Punch

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-center-punch" /> }} ![Vista superior del capçal al centre de cada cercle petit, amb una marca a cada centre i cap marca al cercle gran.](../../../operation-paths.svg#CenterPunch)

Center Punch marca el centre de cada forat que és massa petit per a una perforació neta. Una broca segueix després la marca. L'operació no fa cap tall.

- **Geometry.** Trieu els cercles o utilitzeu el model: cada cercle tancat del contorn del model és un candidat. **Minimum diameter** i **Maximum diameter** formen una banda. Un cercle amb un diàmetre dins de la banda rep una marca al seu centre. Els altres cercles i els altres contorns no reben cap marca. Si no hi ha cap cercle dins de la banda, l'operació es rebutja amb un missatge que l'anomena.
- **Dwell.** El temps de cada marca, de 0.001 s a 60 s.
- **Mark with.** **Torch** encén la torxa durant la parada temporitzada: el postprocessador escriu `M200`, `M209 P<dwell>`, `G15`, `G16` i `M205`, sense cap moviment de tall. **Marking head** utilitza el segon capçal de la màquina. El fitxer de descripció de la màquina declara aquest capçal (vegeu [Màquines](../../check-and-post/machines/)). El postprocessador envia la torxa a la marca menys el desplaçament del capçal, i escriu el codi d'activació del capçal, `G4 P<dwell>` i el seu codi de desactivació. La torxa no s'encén.

Poseu Center Punch abans dels talls de la seva estacada. El postprocessador escriu el programa en l'ordre de l'arbre. Un Center Punch situat després d'un Plasma Profile (perfil de plasma) es rebutja al filtre del postprocessador amb un missatge que l'anomena: el tall ha alliberat la peça, i per tant una marca posterior no és segura.

La comprovació de la màquina avalua on va la torxa per a cada marca, amb el desplaçament del capçal aplicat. Una marca que posa la torxa fora de la cursa X o Y es rebutja amb un missatge que l'anomena. Un capçal de marcatge que el fitxer de descripció de la màquina no declara també es rebutja amb un missatge que l'anomena.

Les estacades de raig d'aigua i de làser encara no tenen aquesta operació.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-plasma.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-plasma.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
