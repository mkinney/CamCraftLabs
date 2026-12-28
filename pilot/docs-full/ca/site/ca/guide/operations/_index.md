+++
title = "Operacions"
description = "Els tipus d'operació, les seves pestanyes de configuració i la generació de trajectòries de l'eina."
sort_by = "weight"
weight = 3
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/_index.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Una operació és un pas de mecanitzat: una eina, una zona que cal tallar i la manera de fer el tall. La cinta mostra els grups d'operacions que la màquina muntada pot executar, de manera que un document de fresadora no té operacions de tornejat i un document de torn no té fresatge 3D. Una màquina de tornejat i fresat (un torn amb eines motoritzades) mostra totes dues coses.

## Tipus d'operació

| Grup | Operacions |
|---|---|
| Fresatge 2D | Face (planejat), Contour (contornejat), Pocket (caixera), Slot (ranura), Trochoidal slot (ranura trocoïdal), Slot Undercut (contrasortida de ranura), Trace (resseguiment), Adaptive (adaptatiu), Offset (desplaçament), Engrave (gravat), V-Carve, Chamfer (xamfrà), Circular, Thread (rosca) |
| Fresatge 3D | 3D Pocket, 3D Finish, Deburr (desbarbat) |
| Trepatge | Drill (trepatge), Bore (mandrinat), Probe (palpador) |
| Multieix | 5-Axis Contour, 5-Axis Parallel, Swarf, Adv. Swarf (swarf avançat), Rotary Contour (contornejat rotatiu), Rotary Parallel (paral·lel rotatiu), Rotary Offset (desplaçament rotatiu), Rotary Flow (flux rotatiu), Rotary Guided (rotatiu guiat), Multi-Axis Rough (desbast multieix), 5-Axis Flow, Multi-Axis Contour (contornejat multieix), Multi-Axis Deburr (desbarbat multieix) |
| Tornejat | Facing (escairament), Profile Rough (desbast de perfil), Profile Finish (acabat de perfil), Groove Rough (desbast de ranura), Groove Finish (acabat de ranura), Part (tronçat), Threading (roscatge), Chamfer (xamfrà), Taper (conicitat), Multi-Pass (multipassada), Form (forma), Bore (mandrinat) |
| Plasma | Plasma Profile (perfil de plasma), Center Punch (marcatge de centres) |
| Electroerosió per fil | Wire Contour (contornejat amb fil) |
| Electroerosió per penetració | Sinker Burn (electroerosió per penetració), Side Burn (electroerosió lateral) |
| Raig d'aigua | Waterjet Profile (perfil per raig d'aigua) |
| Làser | Laser Profile (perfil làser) |

Cada tipus de fresatge 3D té la seva pròpia secció, amb la configuració, els valors per defecte i els rebuigs habituals, a [operacions de fresatge 3D](@/guide/operations/operations-3d.md).

Alguns tipus tenen diverses estratègies. Els tipus 3D inclouen el desbast adaptatiu per nivells, el contornejat a Z constant, les passades paral·leles, l'escaló constant entre passades, el radial, l'espiral, el morph, el flux, la passada de racons interiors (pencil) i l'acabat de zones empinades i poc inclinades. Drill (trepatge) inclou els cicles de puntejat, trepatge, trepatge amb retirades (peck), trepatge profund, roscatge amb mascle i mandrinat, i **Detect holes** us troba els forats del model. Les operacions de fresatge també es poden indexar (3+2) a un pla inclinat en una màquina que es pugui inclinar.

Cada tipus de fresatge 2D i de forats té la seva pròpia secció, amb la configuració, els valors per defecte i els rebuigs habituals, a [operacions de fresatge 2D](@/guide/operations/operations-2d.md).

<a id="the-settings-tabs"></a>

## Les pestanyes de configuració

La pàgina d'una operació agrupa la configuració en pestanyes. Cada tipus només mostra les pestanyes per a les quals té paràmetres. 2D Contour n'és l'excepció: la seva pàgina és una sola columna de grups plegables amb una banda d'estat a la part superior (vegeu [2D Contour](@/guide/operations/operations-2d.md#2d-contour)).

Les pestanyes són:

- **Geometry:** l'eina i què cal tallar. Seleccioneu cares, arestes o llaços a la finestra gràfica i, després, definiu la contenció, el desplaçament, l'extensió i els límits addicionals o oberts quan el tipus té una àrea. Amb **Source** definit com a Selection, el botó **Align WCS (3-2-1)** només es mostra per als tipus que admeten seleccions de referència (una cara plana, una cadena d'arestes rectes i un vèrtex o un forat cilíndric). Rotary Flow, Rotary Guided, Multi-Axis Contour, Wire Contour, Sinker Burn i Sinker Side Burn no admeten aquestes seleccions, de manera que no mostren cap botó.
- **Heights:** les alçades de seguretat, de reculada, superior i inferior, i des d'on es mesura cadascuna.
- **Passes:** l'amplada de tall entre passades, la profunditat de passada, el sobregruix i els paràmetres d'estratègia propis del tipus.
- **Lead in / Lead out:** com l'eina entra, es mou entre nivells i surt del tall, i els moviments d'unió entre talls.
- **Feeds:** la velocitat de gir del fusell i les velocitats d'avanç.
- **Machine:** només en els pocs tipus que accionen una funció de màquina pròpia.

Els canvis d'una pàgina queden pendents fins que feu clic a **Apply** o a {{ <icon name="act-generate" /> }} **Generate**. **Close** i el canvi a una altra pàgina també els apliquen; **Discard edits**, al menú de més opcions de la pàgina, els descarta. Els canvis aplicats es poden desfer amb Ctrl+Z (Cmd+Z a macOS).

Cada tipus de tornejat té la seva pròpia secció, amb la configuració, els valors per defecte i els rebuigs habituals, a [Operacions de tornejat](@/guide/operations/operations-turning.md).

## Què selecciona un clic

Els botons **Pick** tenen un to de selecció tènue quan estan inactius. Un botó activat fa servir el color de selecció ple i un contorn. Això marca la destinació de selecció activa. Passeu el cursor per sobre d'una cara, una aresta o una cantonada seleccionada a la finestra gràfica per ressaltar-ne la fila a la pestanya Geometry.

Totes les pàgines que prenen una selecció de la finestra gràfica (geometria de l'operació, límits, alineació de l'estacada, relacions de posició d'utillatges, l'origen de treball) segueixen la mateixa regla:

- **Una cara és la cara sencera.** Fer clic a qualsevol punt d'una cara plana, o d'una paret corba llisa, la selecciona tota, mai un dels triangles amb què es dibuixa el model.
- **Un clic pren una cara; un doble clic pren les cares tangents.** Un clic senzill selecciona la cara que hi ha sota el cursor. Un doble clic hi afegeix les cares que en continuen sense cap plec (un arrodoniment i les parets que uneix), en el mateix pas de desfer que el primer clic. L'ajuda del mode Face ho diu així: "Click: one face · Double-click: tangent faces" (clic: una cara; doble clic: cares tangents). Una selecció amb requadre pren un element per cada cara plana o corba. **Do not touch** segueix la mateixa regla: un clic protegeix una cara, i un doble clic protegeix la banda tangent.
- **Una aresta és una aresta real del model:** on dues cares es troben en un plec, o la vora oberta d'una superfície oberta (sense gruix). Les línies entre els triangles dins d'una cara, o al voltant d'una paret llisa, no es poden seleccionar mai.
- **Un punt és una cantonada** on es troben arestes del model, o l'extrem d'una aresta oberta. Un vèrtex dins d'una cara o al llarg d'una aresta rodona no és un punt.
- **Només allò que podeu veure.** Un clic agafa la superfície que hi ha al davant, i una aresta o una cantonada només quan és visible allà. No se selecciona res que hi hagi darrere de la peça a través d'ella; gireu la vista per arribar-hi.
- **Només allò que la pàgina demana.** A prop d'un element, una cantonada té prioritat sobre una aresta i una aresta sobre una cara, però només entre els tipus que la pàgina admet: un pla se selecciona mitjançant una cara, de manera que mai no s'ajusta a una aresta.

El mode d'arestes selecciona la cara que hi ha entre les arestes quan no hi ha cap aresta sota el cursor; Alt+click (Option+click a macOS) selecciona un sol segment d'aresta en lloc de tota la cadena. La mateixa regla val per a les seleccions que un agent d'IA fa a través d'MCP mitjançant l'identificador d'element: un identificador que un clic no hauria pogut seleccionar es rebutja amb un missatge que l'anomena.

## Ordre

Les operacions passen pel postprocessador en l'ordre en què el navegador les llista. Quin ordre cal triar, i per què, s'explica a [Ordre de les operacions](@/guide/check-and-post/order-of-operations.md).

## Receptes de tall

Una recepta de tall conserva els paràmetres d'una operació que ha tallat bé, perquè els pugueu tornar a fer servir en una altra geometria. Conté el tipus de l'operació, la seva eina, tots els paràmetres (profunditats, profunditat de passada, avanços, ponts de subjecció, entrades i sortides, rampes) i el material de la peça vigent. Les receptes es desen a la vostra pròpia biblioteca de receptes, no al document.

- **Desar:** feu clic amb el botó dret en una operació al navegador i trieu **Save as Cut Recipe**. Escriviu un **Recipe name** i feu clic a **Save**. Si el nom ja és a la biblioteca, es demana confirmació abans de substituir aquella recepta.
- **Aplicar:** feu clic amb el botó dret a la fila **Operations** i trieu **Apply Cut Recipe…**. Trieu una recepta i després feu clic a **Apply to Current Pick** per afegir l'operació sobre el model o la geometria que havíeu seleccionat abans d'obrir la llista, o a **Apply to Stock**. L'operació nova és un sol pas de desfer i no es genera fins que no la genereu.

Una recepta es rebutja, amb un missatge que l'anomena, quan la seva eina ja no és al document o quan el seu material no és el material vigent; també s'hi apliquen totes les comprovacions d'una operació nova. A través d'MCP, `save_cut_recipe`, `list_cut_recipes` i `apply_cut_recipe` fan el mateix. A la finestra oberta, les ordres `save_cut_recipe`, `rename_cut_recipe` o `delete_cut_recipe` d'un agent esperen que permeteu l'escriptura del fitxer.

Aquesta recepta no és el mateix que les dades de tall d'una eina de raig d'aigua o de làser (per material i gruix) de la pàgina [Machines](@/guide/check-and-post/machines.md).

<a id="generating"></a>

## Generació

{{ <icon name="act-generate" /> }} **Generate** calcula la trajectòria de l'eina i la comprova. Una operació pot estar en un de tres estats (indicat per la seva icona al navegador):

- {{ <icon name="badge-never" /> }} **Never generated:** no s'ha generat mai.
- {{ <icon name="badge-stale" /> }} **Needs regenerate:** alguna cosa de la qual depèn (el model, la peça en brut, l'eina, el decalatge d'origen o els seus propis paràmetres) ha canviat des que es va generar. Torneu-la a generar.
- {{ <icon name="badge-ok" /> }} **Up to date:** la trajectòria de l'eina desada a la memòria cau correspon a les seves dades d'entrada.

A l'aplicació d'escriptori, la trajectòria de l'eina es genera en segon pla. Mentre s'executa, una targeta a la part superior central de la finestra gràfica mostra **Generació** amb el nom de l'operació, "(2 of 5)" quan hi ha més operacions esperant el seu torn, els segons que fa que s'executa, una barra de progrés i un botó **Cancel generation**. La targeta desapareix quan la trajectòria de l'eina està llesta, quan es rebutja la generació (el motiu es manté a la targeta **Issues**) o quan la cancel·leu. La cancel·lació conserva la trajectòria de l'eina antiga i descarta les operacions que esperen.

Mentrestant, la finestra es pot continuar fent servir: podeu girar la vista, seleccionar i editar. Si editeu, desfeu o suprimiu l'operació mentre es genera, el seu resultat es descarta i un missatge us demana que la torneu a generar, de manera que un resultat antic mai no sobreescriu uns paràmetres més nous. **Regenerate all stale** fa servir el mateix procés en segon pla i la mateixa targeta de progrés. El lot s'incorpora com un sol pas que es pot desfer. **Cancel generation** atura el lot sense substituir les trajectòries de l'eina antigues. Una ordre Generate individual que inicieu mentrestant espera fins que acaba el lot.

Quan CamCraft no pot calcular una trajectòria segura per a alguna part d'una operació {{ <icon name="badge-warning" /> }}, no us n'entrega una de parcial ni d'endevinada: la generació s'atura amb un missatge que anomena el paràmetre o la geometria que en té la culpa. Els moviments que les comprovacions marquen com a no segurs es marquen a la finestra gràfica, i es pot fer clic en un missatge que anomena un lloc per enquadrar-lo.

### Estat Failed, progrés i cancel·lació

Una generació rebutjada dona un quart estat, **Failed**: l'operació desa el motiu i el punt, mostra el motiu allà on mostra l'estat de l'operació i mai no passa pel postprocessador. Consulteu [Com llegir un rebuig](@/guide/reference/refusals.md) per saber què fa desaparèixer aquest estat.

Mentre s'executa una tasca, la pàgina de l'operació i la targeta de progrés mostren fins on ha arribat. Una operació 3D mostra un percentatge, o "step 7" quan només es compten els passos. Una operació 2D no mostra cap percentatge: la targeta de la part superior de la vista mostra l'operació, els segons que fa que s'executa i una barra buida, i la línia d'estat de la pàgina de l'operació només diu "Generating". La barra s'omple, i es mostra un percentatge, només quan el generador en coneix el total. El percentatge mai no retrocedeix, i només indica 100 % quan la trajectòria de l'eina està llesta.

**Cancel generation** a la capa superposada atura el procés a la comprovació següent. Una tasca cancel·lada no escriu cap trajectòria de l'eina ni cap entrada a l'historial, de manera que una operació que no s'havia generat mai continua així, i una trajectòria de l'eina antiga conserva el seu propi estat, actual o obsolet. La cancel·lació també esborra les tasques que esperen a la cua i una ronda de Regenerate All. Un generador 2D només s'atura en les seves dues comprovacions: una cancel·lació després de la segona descarta el resultat, però el càlcul pot acabar en segon pla. Les incidències obertes d'una operació, incloses les d'una operació amb error, també es mostren a [La targeta Issues](@/guide/getting-started/first-run.md).

<a id="checking"></a>

## Comprovació

- {{ <icon name="act-show-paths" /> }} **Paths** ({{ <icon name="act-hide-paths" /> }} quan està amagat) mostra alhora totes les trajectòries de l'eina desades a la memòria cau.
- {{ <icon name="act-simulate" /> }} **Simulate** reprodueix el programa sobre la peça en brut. La targeta de reproducció de la part inferior de la vista té enrere, reproduir o pausar i endavant, una línia de temps amb un segment amb nom per a cada operació, el temps, la velocitat i **Stop**, que surt de la simulació. Feu clic o arrossegueu a la línia de temps per moure el cursor de reproducció; feu clic al nom d'una operació per anar al seu inici. Manteniu el ratolí sobre el tram d'una operació a la línia de temps per llegir-ne el nom, el temps, l'inici i el final. Els temps de totes les operacions sumen el temps total. La línia de temps no compta els canvis d'eina, les pauses ni els canvis d'estacada. Són temps de simulació: fan servir les velocitats de la màquina, i l'avanç ràpid fins a una operació es compta en aquella operació. Difereixen de les estimacions de la llista d'eines, de la pàgina de l'operació, del full de fase i d'MCP, que compten la trajectòria pròpia de cada operació amb un avanç ràpid de 100 mm/s i hi afegeixen 20 s per cada canvi d'eina. En una finestra massa baixa per a la targeta, Pause i Stop es mantenen en una petita franja a la part inferior dreta de la vista. **Next op** (Page Down) i **Previous op** (Page Up) posen en pausa la reproducció a l'inici d'una operació, amb el material en brut tal com el deixen les operacions anteriors. La lectura indica l'operació i l'eina que talla, amb el seu número T. Una marca fina a la línia de temps indica cada canvi d'eina, i l'indicador emergent de cada segment dona el número T de la seva operació. Quan la finestra és massa baixa per als controls de reproducció, una petita franja a la part inferior dreta de la vista conserva **Pause** (o **Play**) i **Stop**, de manera que sempre podeu aturar la reproducció.
- {{ <icon name="tree-stock" /> }} **Deviate** compara la peça en brut mecanitzada amb el model i acoloreix els llocs on queda material o on el programa ha tallat dins de la peça. **Frame rest** i **Frame gouge** porten la vista al pitjor punt de cada cas.

Els tipus de més de tres eixos, Probe, Plasma Profile, Waterjet Profile, Laser Profile i els tipus d'EDM (Wire Contour, Sinker Burn, Sinker Side Burn) tenen cadascun la seva pròpia referència, amb paràmetres, valors per defecte i rebuigs habituals: [Operacions de més de tres eixos](@/guide/multi-axis/operations-multiaxis.md), [Mesura amb palpador](@/guide/operations/operations-probing.md), [Tall per plasma](@/guide/operations/operations-plasma.md), [Tall per raig d'aigua](@/guide/operations/operations-waterjet.md), [Tall per làser](@/guide/operations/operations-laser.md) i [Electroerosió per fil i per penetració](@/guide/operations/operations-edm.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2F_index.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2F_index.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
