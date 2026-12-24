+++
title = "Electroerosió per fil i per penetració"
description = "Les operacions Wire Contour, Sinker Burn i Sinker Side Burn: la màquina d'electroerosió i les condicions que necessiten, els seus paràmetres i valors per defecte, i els rebutjos que és més probable que trobeu."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina és la referència dels tipus d'electroerosió de la cinta d'[operacions](@/guide/operations/_index.md): **Wire Contour**, l'únic tipus del grup **Wire EDM**, i **Sinker Burn** i **Sinker Side Burn** (amb el rètol **Side Burn**), els dos tipus del grup **Sinker EDM**. Per a les pestanyes mateixes i què selecciona un clic, vegeu aquella pàgina; per saber què significa un rebuig en general, vegeu [Com llegir un rebuig](@/guide/reference/refusals.md).

Les longituds són en mm (en polzades en un document en polzades); els avanços són en mm/min. Primer hi ha els tipus de fil; els tipus de penetració vénen a partir d'[Electroerosió per penetració](#sinker-edm).

El blau mostra el recorregut de l'operació; el taronja discontinu mostra l'aproximació i la reculada; el gris mostra la peça. Aquests esquemes no són trajectòries NC generades i no tenen escala.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Electroerosió per fil: la màquina, el fil i el postprocessador

**Una màquina d'electroerosió per fil.** Wire Contour necessita una estacada amb un fitxer de màquina que declari el tipus `wire_edm`. La biblioteca inclou la **Sodick ALC400G**; se n'indiquen la cursa i el límit de conicitat. També porta un conjunt inicial d'exemple: tres condicions, alçades de les guies i enfilat automàtic del fil (vegeu **Condicions** més avall). Els exemples permeten generar i postprocessar un primer Wire Contour. No són dades de Sodick: substituïu-les abans de tallar. Per a una altra màquina, subministreu un fitxer amb les seves pròpies dades (les claus són a [Tipus de màquina](@/guide/check-and-post/machines.md)). El grup **Wire EDM** de la cinta només es mostra quan hi ha muntada una màquina d'aquest tipus. En qualsevol altra màquina l'operació es rebutja ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first"), i una màquina d'electroerosió per fil, al seu torn, no admet cap altre tipus ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)").

**Cap eina de la biblioteca.** El fil no és una eina de la biblioteca d'eines: el seu diàmetre i el gap d'espurna provenen de la **condició** d'electroerosió de la màquina, l'única font per a tots dos. Una operació que indica una eina es rebutja ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')").

**Condicions.** El fitxer de màquina enumera les seves condicions a `edm.conditions`, cadascuna amb un `id` i, per a un tall amb fil, un `gap` (per costat) i un `wire_diameter`, extrets del manual de la vostra màquina. CamCraft només llegeix aquests dos números; la potència i el rentat queden a càrrec del control numèric, que els tria segons l'id de la condició.

El fitxer **Sodick ALC400G** porta tres condicions d'exemple per a un fil de 0.25 mm: `C110` (desbast, gap 0.04 mm), `C120` (repàs, gap 0.02 mm) i `C130` (acabat, gap 0.01 mm). Cadascuna té la nota "EXAMPLE - not a Sodick figure" (exemple, no és una dada de Sodick). El fitxer també indica alçades de guies d'exemple (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) i `edm.awt: true`, de manera que el postprocessador Sodick escriu T91 / T90. Per substituir els exemples:

1. Copieu `sodick-alc400g.mch` i doneu a la còpia el vostre propi nom de model.
2. A `edm.conditions`, escriviu una fila per a cada condició de la taula del vostre control numèric: el seu número C com a `id`, el seu gap d'espurna per costat com a `gap` i el seu fil com a `wire_diameter`.
3. Suprimiu les files d'exemple que la vostra taula no tingui.
4. Definiu `edm.lower_guide_z` i `edm.upper_guide_z` amb les alçades de les vostres guies. Definiu `edm.awt` com a `false` si la màquina no té enfilador automàtic.
5. Munteu la còpia a l'estacada. Una operació que indica un id d'exemple suprimit es rebutja, i el missatge l'anomena.

**Postprocessament i comprovacions.** Els postprocessadors integrats **Generic ISO Wire EDM** i **Sodick Wire EDM (Mark 21)** serveixen per a màquines de fil. Un postprocessador `.cps` d'usuari pot declarar `wireEdm = true`; el seu manifest i la compatibilitat amb la màquina es comproven abans de postprocessar. Vegeu [Postprocessament](@/guide/check-and-post/posting.md). Els codis d'electroerosió de la màquina i les condicions han de sortir del manual del control real. El programa comprova el solc de tall del fil, el perfil, el punt d'enfilat, el pla d'alliberament i els límits declarats de la màquina. Simulate no elimina material en brut en el treball amb fil: les comprovacions del fil són les que el jutgen.

El postprocessador Sodick només admet talls verticals de 2 eixos. Rebutja la conicitat, els perfils de 4 eixos, els moviments amb paraules d'angle no admesos i els correctors de registre H amb G41/G42 al control, i indica el nom de l'operació. CamCraft verifica la trajectòria del centre del fil que genera, no un desplaçament triat per separat al control. No s'admeten desplaçaments de passades de repàs sobre la mateixa trajectòria. Quan la màquina de fil declara el seu **Tank** (submergit o no submergit) i el **Flushing** (alt o baix) a l'editor de màquines, el postprocessador Sodick escriu T94 / T89 i T84 / T85 després de cada enfilat, abans de la paraula de la condició; si no es declaren, no es programen i s'ajusten al control. No s'escriuen mai les paraules d'ompliment del dipòsit, de buidatge, de la bomba de neteja ni d'arrossegament del fil. La sortida per a Sodick continua sense estar verificada en un control real.

<a id="wire-contour"></a>

## Contornejat amb fil

<!-- catalog:examples:start -->
**Casos d'exemple**

Encara no hi ha cap cas al catàleg.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![Vista superior del recorregut del fil des d'un forat previ al voltant del perfil d'una matriu.](../../../operation-paths.svg#WireContour)

**Per a:** tallar un perfil passant a la peça amb un fil vertical o inclinat. Una **matriu** conserva l'obertura (el fil va per dins del perfil i el retall cau); un **punxó** conserva la peça (el fil va per fora del perfil). El tall comença en un forat previ, fa una entrada recta fins a la trajectòria, fa una volta al perfil en sentit antihorari i fa la sortida tornant per on ha vingut.

**Seleccions:** l'únic perfil tancat que s'ha de tallar, a la pestanya Geometry. Sense cap selecció, talla la silueta passant del model, que llavors ha de ser un sol contorn. Un trossejament obert fa servir un tram obert que arriba a la vora del material en brut per tots dos extrems i el costat **Left** o **Right**. **Run-out clearance** indica fins on queden el punt d'enfilat i el final del recorregut més enllà del material en brut.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Costat | Matriu - el fil va per dins del perfil; o Punxó - el fil va per fora del perfil |
| Geometry | Forat previ indicat | desactivat |
| Geometry | X del forat previ / Y del forat previ | 0 / 0 quan es marca per primer cop |
| Geometry | Cantonades interiors vives amb el radi del fil | desactivat per defecte |
| Geometry | Angle de conicitat | 0 graus (vertical) |
| Geometry | 4 eixos (perfils superior i inferior) | desactivat |
| Alçades | Part superior de la peça | part superior del model |
| Alçades | Part inferior de la peça | part inferior del model |
| Passades | Condició | (cap de triada) |

No hi ha cap pestanya d'entrada i sortida (Lead in / Lead out) ni cap pestanya d'avanços (Feeds): l'entrada és la línia recta des del forat previ, i el generador del control fixa la velocitat de tall a partir de la condició.

**Solc de tall.** La trajectòria és la del centre del fil: queda separada del perfil el radi del fil + el gap d'espurna, al costat que indiqueu. El costat no es dedueix mai de la geometria. Les notes de la trajectòria generada donen el costat, el desplaçament i els seus dos termes, l'amplada del solc de tall (el doble del desplaçament) i el forat previ.

**Compensació.** Wire Contour té un mode de compensació: per ordinador, al control o de desgast. Amb la compensació per ordinador, el postprocessador escriu la trajectòria del centre del fil. Amb la compensació al control, un postprocessador que l'admet (el postprocessador Sodick LN2W) escriu el contorn de la peça i deixa que el control apliqui el desplaçament del fil amb G41 / G42. Les regles del fil continuen jutjant la trajectòria del centre del fil en tots els modes. Un postprocessador que no pot escriure el corrector del control el rebutja i n'indica el nom.

**Abast de les guies.** Una peça que té l'origen a la part inferior de la peça passa pel postprocessador quan la guia inferior és a Z0. La comprovació de l'abast de les guies no interpreta l'error d'arrodoniment de coma flotant com una separació, i els seus missatges no escriuen mai "-0.000".

**Forat previ.** Escriviu-ne la X i la Y; no se selecciona a la finestra gràfica. En una matriu és un forat al retall, dins del perfil; en un punxó és un forat o la vora del material en brut, fora del perfil. En qualsevol cas, ha de quedar separat del perfil més que el desplaçament del solc de tall.

**Alçades.** Una passada passant per la peça. El perfil es llegeix a la part superior i la trajectòria es programa al pla inferior; la part inferior ha de quedar per sota de la superior.

**Condició.** La llista Condition ofereix les condicions que declara la màquina muntada. Una condició que la màquina ja no declara es continua mostrant com a "... (not stated by the machine)" (no declarada per la màquina) fins que en trieu una altra.

**Passades i alliberament.** **Add skim** afegeix una passada després del tall de desbast. Trieu la condició, l'indicador d'inversió i l'ordre a la llista de cada passada de repàs. Feu servir els botons de moure i d'eliminar per canviar aquest ordre. Les passades de repàs no es poden combinar amb la conicitat, els 4 eixos, els ponts de subjecció ni el buidatge per cremada. **Freed piece captured** declara que un recollidor, un imant o una retenció de la màquina recull la peça alliberada. Com a alternativa, **Hold with tabs** requereix indicar explícitament el nombre, l'amplada, les posicions al perfil i la **Tab cut-off condition**. **Burn out the pocket (no core)** elimina l'interior amb anells desplaçats; **Wall clearance** ha de ser com a mínim igual al desplaçament del solc de tall. Un pla d'alliberament incomplet es rebutja.

**Closing overlap** (perfils tancats) fa continuar el tall més enllà del punt de tancament la longitud indicada, abans de la sortida, perquè no quedi cap marca al punt d'inici. Una passada de repàs fa el mateix solapament. Es rebutja amb ponts de subjecció, en un tram obert i amb una longitud negativa. En un tram obert, el costat **Centre** talla una ranura al llarg de la línia del tram: el solc de tall crema els dos costats i no se'n conserva cap. Les passades de repàs també funcionen en trams oberts. Cada passada de repàs torna a entrar des de fora del material, per l'extrem inicial del tram. Una passada de repàs invertida en un tram obert es rebutja i se n'indica el nom.

**Conicitat.** Un **Taper angle** positiu eixampla el perfil cap avall des del pla superior; un de negatiu l'estreny. La màquina ha de declarar una conicitat màxima. Una conicitat diferent de zero es rebutja en prémer Apply si falta `edm.max_taper_deg`, si l'angle la supera o si una màquina U/V no té plans de guia. Les màquines U/V fan servir la geometria de les seves guies. Els controls amb paraula d'angle, en canvi, necessiten que `edm.taper_angle` indiqui explícitament el sentit de l'angle positiu i la regla de cantonada, a més dels codis de conicitat. CamCraft modela les regles de cantonada `mitre` i `cone`. Una entrada amb la regla de con que troba una cantonada es rebutja; moveu el forat previ. Un control amb paraula d'angle no pot tallar perfils superior i inferior diferents.

**Perfils de 4 eixos.** Seleccioneu un perfil superior al pla superior i un perfil inferior al pla inferior. Trieu l'aparellament per longitud d'arc o **By sync points**, i definiu **Twist tolerance**. Els parells de sincronització es poden escriure o recollir amb **Pick sync points in the viewport**: feu clic en un vèrtex del perfil superior i després en un vèrtex del perfil inferior. **Apply** desa els parells. En un ventall, un extrem pot quedar quiet mentre l'altre recorre un tram. Es rebutgen els parells en ordre creuat, les generatrius idèntiques i una volta sencera ambigua en un extrem. Els trams oberts separats no s'uneixen per formar un perfil; seleccioneu una cara o una sola cadena tancada d'arestes.

Allà on els dos perfils giren l'un respecte de l'altre, un fil recte no pot quedar sobre la superfície que hi ha entre ells: se'n separa fins a la tolerància de torsió. **Stand off** indica on. **Only where the surface twists** (per defecte) talla a mida tots els trams rectes i només separa el fil on hi ha torsió. **The same all round** separa tots els trams tant com necessita el pitjor. Una torsió que necessita més que la tolerància es rebutja al lloc on es produeix.

**Tolerància de verificació.** La comprovació abans de postprocessar llegeix les facetes del model. Les facetes d'un model generat per transició (loft) sobresurten de la seva superfície real fins a la tolerància de corda amb què s'ha facetat el model, de manera que un tall correcte de 4 eixos pot aparèixer com una penetració no desitjada a la peça d'unes poques micres. Indiqueu aquesta tolerància com a **Verify tolerance** del tall: llavors la comprovació deixa que el solc de tall entri a les facetes aquesta quantitat i no més, i l'informe indica la lectura més profunda que ha admès. 0 (per defecte) comprova les facetes tal com són. Una penetració no desitjada es rebutja sempre amb la lectura més profunda a qualsevol alçada, perquè pugueu veure si la tolerància del model l'explica. El valor ha de ser inferior al desplaçament del solc de tall i com a màxim 0.25 mm.

Un tall amb un **Taper angle** es jutja amb la tolerància de corda que garanteix el mateix importador, 0.005 mm. Un model importat amb fidelitat reduïda no amplia mai aquesta tolerància: una malla grollera fa la comprovació més estricta, no més laxa. Un model amb una precisió que CamCraft no coneix (un projecte desat abans que CamCraft registrés la fidelitat de la malla) es rebutja amb un missatge que anomena el model; torneu-lo a importar perquè la comprovació tingui una precisió coneguda.

**Cantonades interiors.** A **Geometry**, **Sharp inside corners at the wire radius** està desactivat per defecte: es rebutja una cantonada, una ranura o un estrangulament on el solc de tall no pot arribar. Activeu-lo només quan el radi de cantonada propi del fil sigui acceptable. La trajectòria manté el radi del fil + el gap d'espurna en una cantonada interior viva, i les seves notes indiquen el pitjor material sense tallar que hi queda i on és. Per exemple, un fil de 0.25 mm amb un gap d'espurna de 0.02 mm deixa un radi de cantonada de 0.145 mm. El marge permès admet cantonades vives de 60 graus o més; no admet ranures estretes qualssevol ni cantonades agudes. Un rebuig que diu "even with sharp inside corners stated" (fins i tot amb les cantonades interiors vives declarades) significa que el material sobrant supera aquest radi del fil + gap. Obriu la cantonada com a mínim fins a 60 graus, apliqueu-hi un arrodoniment al model o trieu una condició amb un fil més prim.

La nota també indica les osques estretes: una osca poc profunda o una ranura més estreta que el doble del radi del fil + gap queda sense tallar, i la nota ho diu amb aquesta amplada. Amb passades de repàs, la nota indica el que deixa l'última passada, perquè cap passada no queda més a prop del perfil que l'última; acaba amb "(after the last pass, skim N)" i substitueix la nota de la passada de desbast.

<a id="agie-wire-edm-agievision"></a>

## Agie Wire EDM (AgieVision)

Munteu la **AGIECUT Classic 2S (template)** i configureu-la per a la màquina instal·lada. A la configuració **EDM** de la màquina, afegiu la condició de desbast `AGIE_QN2` per a acer per a treball en fred (material 0001) i fil Berco Cut de 0.25 mm. Establiu el gap de previsualització a 0.005 mm. Utilitzeu material en brut rectangular dins de l'abast XY de 350 × 250 mm, amb el primer origen de peça, sense rotació, a la cara superior del material en brut. El gap de previsualització situa el fil a CamCraft. El control numèric utilitza la seva pròpia tecnologia per desplaçar el contorn nominal.

Genereu un **Wire Contour** vertical i seleccioneu **Agie Wire EDM (AgieVision)** a **Post**. Trieu **One program** i un directori de tasca nou. Establiu **Separation cut length (mm)** a 1.0 per als talls tancats i a 0 per a un tall de separació obert. La tasca s'obre amb zero passos d'erosió. Mantingueu junts els seus fitxers ISO, SBR i SBL. Reviseu la qualitat efectiva i assigneu la tecnologia TECCUT corresponent al control numèric. Comproveu el zero peça real, la cursa i els correctors a FORMALCHECK i GRAFICHECK abans de tallar. Als talls tancats, comproveu la separació i el suport de cada peça alliberada.

### Gruix del material en brut i desplaçaments per a QN2

Per a un punxó modelat, QN2 accepta els gruixos mesurats de material en brut que s'indiquen a continuació. La matriu, el tall de separació recte, el grup de dos punxons i el punxó d'arcs DXF requereixen cadascun material en brut de 20 mm. Les cotes de la taula són en mil·límetres.

| Gruix del material en brut | Desbast | Repàs 1 | Repàs 2 | Repàs 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

CamCraft utilitza el desplaçament de desbast mesurat per al gruix seleccionat per comprovar les cantonades. El marge de cara recta inclou el radi del fil i s'arrodoneix cap amunt a 0.4 mm en aquests gruixos. Les cantonades exteriors vives poden requerir més espai. El postprocessador rebutja els gruixos que són fora de la taula.

### Punxó modelat amb cantonades interiors

Utilitzeu un sòlid tancat i vertical amb extrems plans als plans del material en brut. Seleccioneu el punxó complet i establiu **Side** a **Punch**. Confirmeu **Freed piece captured**. Situeu el forat d'enfilat complet de 2 mm a la part sobrant, dins del material en brut. L'entrada perpendicular necessita almenys 3 mm des del forat i almenys 3 mm de cara recta a cada costat del punt d'entrada.

Una osca cap endins es pot acceptar si el desplaçament de desbast arriba a cada cantonada nominal amb una desviació màxima de 0.002 mm. CamCraft també comprova que cada segment admeti l'ajust de les seves unions de cantonada i que el fil, en el seu recorregut, no toqui les cares no adjacents. Rebutja una osca massa tancada o un punxó sense una entrada lliure des d'una cara exterior.

### Obertura passant convexa

A **Geometry**, seleccioneu tota la vora superior d'una obertura passant convexa en una placa vertical de 20 mm i establiu **Side** a **Die**. Confirmeu **Freed piece captured** quan l'estacada subjecti el retall interior. CamCraft comprova la vora seleccionada amb l'obertura en tota l'alçària i rebutja un fons cec, una vora incompleta o la vora exterior de la placa.

Situeu tot el forat d'enfilat de 2 mm dins de l'obertura. L'entrada ha d'arribar a una paret recta des de l'interior de l'obertura sense tocar les altres parets. CamCraft comprova la placa que es conserva i l'abast de les cantonades amb el desplaçament de desbast de 0.245 mm. Una cantonada en angle recte no supera la comprovació d'abast. La tasca indica el costat de la matriu, de manera que el control numèric desplaça cap a l'interior de l'obertura.

### Tall de separació recte i obert

A **Geometry**, seleccioneu una aresta recta, paral·lela a X o a Y, del sòlid conservat d'alçària completa que arribi a cares oposades del material en brut de 20 mm. Trieu **Left** o **Right** per situar el solc de tall al costat sobrant i desmarqueu **Start hole stated**. Establiu **Run-out clearance** a 3.6 mm com a màxim.

A **Passes**, confirmeu **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. El postprocessador prolonga el tall 4 mm fora del material, al buit, a cada extrem i situa un punt d'entrada i un punt de sortida diferents, tots dos desplaçats 3 mm cap al costat sobrant. Comprova les cantonades del material en brut i la cursa amb el desplaçament de desbast i el radi del fil. L'estacada registra el costat triat i dos punts finals fora del material, amb separació zero.

### Dos punxons en una tasca

Utilitzeu dues operacions **Wire Contour** sobre el mateix material en brut de 20 mm i la mateixa estacada. Seleccioneu un punxó complet diferent per a cada operació. Utilitzeu el mateix fil i la mateixa condició QN2. Indiqueu el forat d'enfilat i confirmeu la retenció de cada punxó. Les zones de tall han de tenir una separació lliure al llarg de X o de Y. Cada zona inclou el punxó, el seu forat i la seva entrada, la cantonada de desbast més allunyada i el radi del fil. CamCraft rebutja tota la tasca si les zones no es poden separar al llarg de cap dels dos eixos.

Utilitzeu un nom de tasca de fins a set lletres majúscules o dígits, que comenci per una lletra. La tasca té dos objectes ISO, un SBR i un SBL. Assigneu la tecnologia i comproveu la seqüència d'alliberament de cada treball al control numèric.

### Punxó DXF circular o en forma de pista

Importeu un DXF, situeu-lo a la cara superior del material en brut i seleccioneu una cadena tancada a **Geometry** per a un **Punch** vertical retingut. Utilitzeu material en brut de 20 mm i QN2. Un cercle necessita un radi de 6 a 15 mm i una entrada radial horitzontal o vertical. Una forma de pista necessita dos semicercles tangents iguals i dos costats rectes paral·lels a X o a Y, cadascun d'almenys 6 mm de llargada. Situeu el forat almenys a 3 mm del perfil i entreu a la forma de pista per un costat recte, amb almenys 3 mm de paret recta a cada costat del punt d'entrada.

El postprocessador requereix que els centres, els radis i els punts finals siguin a la quadrícula ISO de cinc decimals. Comprova que el tall de desbast no toqui la resta del dibuix i es mantingui dins del material en brut. La previsualització utilitza un polígon al voltant dels arcs. L'objecte ISO d'AgieVision escriu arcs `G03` nominals en sentit antihorari amb centres incrementals `I` i `J`.

### Sol·licitar CCB035 per a un punxó

Per a un punxó poligonal tancat en acer de 20 mm amb fil Berco Cut de 0.25 mm, afegiu la condició de desbast `AGIE_BERCO_RA035` amb el mateix gap de previsualització de 0.005 mm i seleccioneu-la a **Passes**. La tasca sol·licita **CCB035** amb Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm i l'opció de velocitat activada. S'obre amb zero passos d'erosió. Amb aquesta condició es rebutgen els altres gruixos, les obertures de matriu, els talls de separació oberts, els grups de punxons i els punxons d'arcs DXF.

Abans d'assignar la tecnologia, comproveu que TECCUT mostri `TYPE:VS` i preseleccioni `estbca25nsn060b035020`. Comproveu els cinc desplaçaments en aquest ordre: 0.234, 0.189, 0.154, 0.139 i 0.129 mm. CamCraft utilitza el primer desplaçament per a les seves comprovacions d'espai lliure en el desbast. Atureu-vos si la tecnologia o els desplaçaments són diferents. Ra 0.35 µm és un acabat de superfície sol·licitat.

### Sol·licitar Cobra Cut D 0.25 mm per a un punxó de 40 mm

Per a un punxó poligonal tancat en acer de 40 mm amb fil Cobra Cut D de 0.25 mm, afegiu la condició de desbast `AGIE_COBRA_RA030` (qualitat **CCD030**, Ra 0.30 µm, 4 passades) o `AGIE_COBRA_RA070` (qualitat **CCD070**, Ra 0.70 µm, 3 passades) amb el mateix gap de previsualització de 0.005 mm. La peça i el treball estableixen tots dos el fil Cobra. Comproveu els desplaçaments en aquest ordre: 0.250, 0.170, 0.145 i 0.135 mm per a CCD030; 0.245, 0.165 i 0.140 mm per a CCD070. Amb aquestes condicions es rebutgen els altres gruixos, les obertures de matriu, els talls de separació oberts, els grups de punxons i els punxons d'arcs DXF.

### Inspecció nominal per a Classic Cut 2S

Utilitzeu **Setup → Post → Agie nominal inspection** per crear una estacada d'inspecció a partir d'una obertura DXF tancada. Utilitzeu un material en brut de referència de 10 mm amb el zero Z de peça a la cara superior i una eina de fil de 0.25 mm. Especifiqueu el centre d'un forat d'enfilat de 3 mm que càpiga sencer dins de l'obertura. Seleccioneu l'operació desada i utilitzeu **Export Agie inspection setup**.

L'exportació AgieVision conté la geometria nominal i zero passos de treball. Utilitzeu-la per inspeccionar la geometria al control numèric. Consulteu el [procediment d'exportació per a inspecció](@/guide/automate/mcp.md#agie-nominal-inspection) per veure les ordres de CLI i MCP i els missatges de comprovació del control numèric.

## Rebuigs de Wire Contour

En fer **Apply** o en la creació, sobre la condició:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (un Wire Contour necessita una màquina d'electroerosió per fil muntada a la seva estacada; les condicions EDM de la màquina indiquen el diàmetre del fil i el gap);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)": trieu-ne una a la pestanya Passes (passades); "it states none - add edm.conditions to the machine file" vol dir que el fitxer de màquina no n'enumera cap;
- "machine ... states no EDM condition \"...\" (it states ...)": l'identificador no és al fitxer de màquina;
- "machine ...: EDM condition \"...\" states no gap" (o "no wire_diameter"): afegiu a aquesta condició el valor que hi falta.

En fer **Generate**, sobre la geometria i el forat inicial (cada missatge comença per "wire contour:"):

- "no profile to cut" (no hi ha cap perfil per fer el tall);
- Un perfil obert amb el costat Die o Punch: utilitzeu Left o Right per a un tall obert admès. Diversos perfils tancats necessiten operacions i punts d'inici separats.
- "the profile crosses itself - a wire path cannot cross its own kerf" (el perfil es creua amb si mateix; la trajectòria del fil no pot creuar el seu propi solc de tall);
- Un perfil sense àrea, o un estrangulament, una ranura o una cantonada interior més tancats del que permet el solc de tall: corregiu el perfil o utilitzeu una condició amb un fil més prim.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (no s'ha indicat cap forat previ per passar-hi el fil: un perfil tancat es talla des d'un punt d'enfilat; el fil no es pot enfilar a través de material sòlid) - marqueu **Start hole stated** i indiqueu X i Y;
- Un forat previ sobre la trajectòria o dins del seu desplaçament d'amplada del solc de tall: allunyeu el forat del perfil. En una matriu, el fil s'enfila dins del retall; en un punxó, s'enfila fora de la peça que es conserva.
- "the workpiece's bottom (...) does not stand below its top (...)" (la part inferior de la peça de treball no queda per sota de la seva part superior).

Es pot fer clic en un missatge que anomena un lloc per enquadrar-lo. Per a altres missatges, consulteu [Resolució de problemes](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Electroerosió per penetració

Una electroerosió per penetració (sinker o die-sink) erosiona una cavitat fent avançar un elèctrode conformat cap avall en Z dins de la peça de treball; la cara de l'elèctrode es copia a la peça, més gran en la mesura del gap. CamCraft inclou dos tipus de penetració: **Sinker Burn**, una penetració fins a la profunditat (amb una òrbita opcional al fons), i **Sinker Side Burn**, la mateixa penetració seguida d'un moviment lateral que desplaça una paret cap enfora.

**Una màquina d'electroerosió per penetració.** Tots dos tipus necessiten una estacada amb un fitxer de descripció de la màquina que declari el tipus `sinker_edm`, i aquest fitxer ha d'indicar un eix Z ("Z axis: required for a sinker EDM machine"). No s'inclou cap fitxer de màquina de penetració. El grup **Sinker EDM** de la cinta només es mostra quan hi ha muntada una màquina d'aquest tipus. En qualsevol altra màquina, l'operació es rebutja ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), i una màquina d'electroerosió per penetració no admet feines de fresatge, tornejat, plasma ni fil.

**L'elèctrode és una eina de la biblioteca.** A diferència del fil, l'elèctrode és una eina del tipus **Sinker electrode** de la biblioteca d'eines. La seva cara pot ser un bloc rectangular d'arestes vives o un contorn tancat extrudit al llarg de Z. L'ordre MCP `electrode_from_faces` deriva un elèctrode a partir de cares de cavitat, incloses caixeres arrodonides, formes en L i rectangles girats. Feu servir `list_features` per identificar el fons horitzontal i totes les parets verticals planes. Proporcioneu aquestes seleccions, un `undersize` o un id de `condition` de la màquina (no tots dos), el `stub` del portaeines i el desplaçament `pickup`. Un radi `orbit` opcional també redueix el contorn de l'elèctrode. La comprovació de l'erosió aplica el gap de la condició a la cara derivada. A la pàgina de l'eina:

| Camp de l'eina | Significat |
|---|---|
| Mida X de l'elèctrode | la mida de la cara d'erosió al llarg de X |
| Mida Y de l'elèctrode | la mida de la cara d'erosió al llarg de Y |
| Longitud de la part tallant | la longitud de l'elèctrode per sota del portaeines: la profunditat màxima que pot erosionar sense enfonsar el portaeines |
| Longitud del mànec | el desplaçament de captació (pickup), des de la cara superior de l'elèctrode fins al punt de captació des del qual el control el mesura |

En un elèctrode de cos, X i Y són les dimensions màximes del contorn. El projecte i la biblioteca d'eines conserven aquest contorn; es rebutja canviar una mida sense un contorn que hi correspongui. La previsualització de l'eina continua sent rectangular, de manera que no mostra la secció real del cos.

Un elèctrode no fa girar cap capçal, de manera que les seves rpm són 0 i no té radi de cantonada. L'eina es rebutja quan indica el contrari:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (un elèctrode de penetració no fa girar cap capçal: les seves rpm han de ser zero);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (un elèctrode de penetració indica la mida Y a l'amplada; el diàmetre és la mida X);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (la cara d'un elèctrode de penetració té les cantonades vives: no es modela cap radi de cantonada).

Una operació de penetració només munta un elèctrode de penetració, i cap altre tipus d'operació no en munta cap: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (no hi ha cap elèctrode de penetració entre les eines: una operació Sinker Burn talla amb un; afegiu-lo a la biblioteca d'eines), o "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (una operació Sinker Burn fa el tall amb un elèctrode de penetració).

**Condicions.** El fitxer de la màquina enumera les seves condicions (conjunts de paràmetres del generador) a `edm.conditions`, com en una màquina d'electroerosió per fil. Una condició de penetració indica un `gap` (el gap per costat, superior a 0 i de 0.5 mm com a màxim) i pot indicar un `undersize` (la submesura per costat de l'elèctrode que demana, d'1 mm com a màxim, no inferior al gap); no indica mai un `wire_diameter` ("wire_diameter is a wire field; this is a sinker EDM machine"). L'erosió només llegeix el gap: la punta de l'elèctrode s'atura a aquesta distància per sobre del fons d'erosió.

**Òrbites.** Una operació Sinker Burn pot orbitar al fons. El fitxer de la màquina indica quins patrons ofereix el seu control, a `edm.orbits` (cadascun amb un `kind` - `circular`, `vector` o `planetary` - i la paraula `word` pròpia del control per a aquest patró), i el radi d'òrbita més gran que permet, `edm.max_orbit_radius`. No se suposa cap de les dues coses: una màquina que no enumera cap òrbita no n'admet cap, i una que no indica cap màxim tampoc no n'admet cap.

**Postprocessament.** El postprocessador "Sinker EDM (ISO)" serveix per a una màquina d'electroerosió per penetració, i és l'únic que ho fa: qualsevol altre postprocessador s'atura amb "... does not serve ..., a sinker EDM machine". Escriu ell mateix les paraules de moviment i pren tots els codis d'electroerosió de `edm.codes` del fitxer de la màquina: la paraula d'unitats (`metric` / `inch`), `pickup` (`{tool}`), `reference` (`{offset}`), `condition` (`{id}`), `depth` (`{z}`, opcionalment `{f}`) i `end`. Un codi que la màquina no indica atura el postprocessador amb un missatge que anomena el codi. Escriu un programa Sinker Burn recte i avanços laterals alineats amb un eix per a una operació Sinker Side Burn. Un avanç lateral ha de mantenir una Z constant i una velocitat d'avanç positiva. La màquina ha de proporcionar `edm.codes.side` amb `{x}`, `{y}`, `{z}` i `{f}`. Es rebutja un moviment lateral inferior a la resolució del programa. Una condició que `edm.conditions` de la màquina no enumera i una òrbita es rebutgen amb un missatge que les anomena. No s'ha provat en un control d'electroerosió real.

**Verificació.** El veredicte del programa fa el tall del material en brut amb la cara de l'elèctrode, engrandida amb el gap, a cada moviment. Un elèctrode de cos fa servir el seu contorn real; un elèctrode rectangular fa servir la seva caixa. La vista del material en brut encara no dibuixa un elèctrode de penetració i ho indica: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (la vista del material en brut encara no té l'àtom d'elèctrode de penetració: el veredicte del programa, amb l'àtom de caixa del motor de columnes, avalua l'erosió).

## Sinker Burn

<!-- catalog:examples:start -->
**Casos d'exemple**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Vista lateral d'un elèctrode que penetra en una cavitat i recula.](../../../operation-paths.svg#SinkerBurn)

**Per a què:** erosionar una cavitat amb la forma de la cara de l'elèctrode, recte cap avall en Z. L'elèctrode va en ràpid fins al pla d'aproximació per sobre del punt d'erosió, baixa amb avanç fins a la profunditat d'erosió (amb la punta a la distància del gap per sobre del fons d'erosió), opcionalment hi orbita per obrir la cavitat lateralment i torna a pujar en ràpid. Trieu-la per a una cavitat cega, un nervi o un detall que una eina de fresatge no pot abastar; una operació és una penetració en un punt.

**Seleccions:** el punt d'erosió s'escriu com a X i Y; és el centre de la cara de l'elèctrode. Una òrbita també té les files opcionals **Orbit start stated** i **Orbit exit stated** amb coordenades X i Y escrites. Una operació Sinker Side Burn té les files **Side move start stated** i **Side move exit stated**. Són punts escrits, no seleccions a la finestra gràfica. Una penetració recta sense òrbita no admet punts d'inici ni de sortida.

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Geometry | Erosió a X / Erosió a Y | 0 / 0 |
| Geometry | Condició EDM | (buit) - escriviu l'id de la condició de la màquina |
| Alçades | Pla d'aproximació | el pla de seguretat de l'esborrany |
| Alçades | Part superior de la peça | part superior del model |
| Alçades | Referència del fons de la cavitat | part inferior del model |
| Passades | Profunditat des de | Part superior de la peça (profunditat cap avall); o Fons de la cavitat (separació cap amunt); o Punta de l'elèctrode (cap avall des de l'aproximació) |
| Passades | Profunditat | 5 mm |
| Passades | Orbitar | Cap (penetració simple); o Circular, Vector, Planetary |
| Passades | Radi d'òrbita | 0.1 mm quan es tria un patró per primera vegada |
| Passades | Vectors (només Vector) | 4, d'1 a 72 |
| Passades | Voltes (només Planetary) | 1, d'1 a 20 |
| Avanços | Avanç servo | 50 mm/min |

No hi ha cap pestanya Lead in / Lead out (entrada i sortida): l'elèctrode entra recte cap avall.

**Profunditat.** La profunditat es llegeix des de la referència que trieu: cap avall des de la part superior de la peça, cap amunt des de la referència del fons de la cavitat (una separació que es deixa per sobre; amb 0 s'erosiona exactament fins a ella) o cap avall des del pla d'aproximació. Sigui quina sigui la que trieu, el fons d'erosió no pot sobrepassar la referència del fons de la cavitat ni el punt més baix del model, i ha de quedar per sota de la part superior de la peça.

**Òrbita.** Una òrbita circular fa una volta a un cercle del radi d'òrbita al fons d'erosió; una òrbita vectorial surt i torna al llarg del nombre indicat de direccions repartides uniformement; una òrbita planetària s'obre en espiral durant el nombre de voltes indicat i després recorre el cercle. Cadascuna torna al centre abans de la reculada. El patró ha de ser un dels que la màquina enumera i el radi no pot superar el seu màxim.

Les notes de la trajectòria generada indiquen la profunditat i la referència, el fons d'erosió i la Z de la punta, el gap i la referència del fons de la cavitat, i el patró, el radi i el nombre de moviments de l'òrbita.

**Dimensionament per al desbast i l'acabat.** **Electrode pass** selecciona Single electrode (un sol elèctrode), Rough (desbast, amb submesura) o Finish (acabat, a mida). Rough i Finish també indiquen **Finished cavity X/Y**. La submesura de la condició dimensiona l'elèctrode. La comprovació de mida inclou el doble de la suma del gap i del radi d'òrbita XY. Un desbast ha de quedar dins de la cavitat acabada; un acabat ha d'arribar a la seva mida. La separació de la punta respecte al fons és la submesura menys el radi d'òrbita. Una òrbita vectorial d'acabat necessita un nombre de direccions divisible per quatre per arribar a les quatre parets. Es rebutja una òrbita que erosiona en excés o que deixa un acabat curt de mida.

**Capes i desgast.** **Layer step** pot dividir la penetració en capes. **Measured wear** i **Measured over** indiquen la longitud perduda respecte de la profunditat erosionada. Cal indicar tots dos valors alhora. El desgast mesurat té prioritat sobre la taxa de la condició; si no hi ha cap dels dos, l'operació d'electroerosió no es compensa. Les notes de la trajectòria indiquen la taxa, el pas de capa, la punta programada més profunda i la longitud d'elèctrode restant. La compensació continua respectant les comprovacions del fons i de la longitud de l'elèctrode.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Casos d'exemple**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Vista lateral d'un elèctrode que penetra, es mou cap a una paret i torna.](../../../operation-paths.svg#SinkerSideBurn)

**Per a:** moure una petita distància cap enfora una paret d'una cavitat erosionada, després de la penetració. L'elèctrode penetra com en una Sinker Burn, després avança lateralment al llarg d'un eix la distància que indiqueu, torna al centre i puja amb un moviment ràpid. Trieu-la per fer l'acabat o portar a mida un costat d'una cavitat amb un elèctrode fet subdimensionat; per a un engrandiment uniforme per tots els costats, feu orbitar una Sinker Burn.

Les pestanyes Geometry, Heights i Feeds (avanços), i **Depth from** i **Depth** a Passes (passades), són les de la Sinker Burn, amb els mateixos valors per defecte. En lloc de l'òrbita, Passes té:

| Pestanya | Paràmetre | Per defecte |
|---|---|---|
| Passades | Paret a erosionar | Paret +X; o paret -X, paret +Y, paret -Y |
| Passades | La paret es mou | 0.1 mm |
| Passades | Subdimensionament de l'elèctrode | 0.2 mm (per costat) |

**Marge.** L'elèctrode és més petit que la cavitat acabada en el valor del seu subdimensionament a cada costat; el gap d'espurna ja n'ocupa una part. Per tant, la paret es pot moure com a màxim el subdimensionament menys el gap de la condició. Un moviment més gran erosionaria la peça i es rebutja amb un missatge que l'anomena; mai no s'escurça automàticament. Els valors inicials són un esborrany que cal editar, no valors per a la vostra màquina.

Les notes de la trajectòria generada indiquen el moviment i la seva paret, la Z d'erosió i la Z de la punta, el subdimensionament, el gap d'espurna i el marge restant.

Side Burn també ofereix **Layer step**, **Measured wear** i **Measured over**. Només s'aplica el desgast axial mesurat; la taxa de desgast de la condició, per si sola, no compensa una erosió lateral. El moviment lateral i el retorn s'executen a l'última posició compensada de la punta. El desgast lateral no allarga el moviment lateral.

## Rebuigs de Sinker

En prémer **Apply** o en crear l'operació, els valors d'una erosió lateral (cada missatge comença per "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount" (una distància lateral de ... no mou cap paret: indiqueu una distància positiva i finita);
- "an electrode undersize of ... per side is not a finite, non-negative number" (un subdimensionament de l'elèctrode de ... per costat no és un nombre finit i no negatiu);
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side" (un moviment lateral de ... cap a ... erosiona la peça: supera el subdimensionament de l'elèctrode de ... per costat);
- un cop s'ha indicat una condició, també els rebuigs de la condició i del marge que s'enumeren més avall, a Generate.

En prémer **Generate**, sobre la màquina i la condició (els de l'erosió lateral diuen "Sinker Side Burn"):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ..." (una Sinker Burn s'executa en una màquina d'electroerosió per penetració; la màquina de l'estacada és ...);
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" (la Sinker Burn no indica cap condició EDM: indiqueu una de les condicions de la màquina; el seu gap d'espurna situa l'elèctrode): escriviu-ne una a la pestanya Geometry;
- "machine ... states no EDM section, so no condition \"...\"" (la màquina no declara cap secció EDM i, per tant, cap condició): afegiu una secció `edm` amb `conditions` al fitxer de descripció de la màquina;
- "machine ... states no EDM condition \"...\"" (la màquina no declara aquesta condició EDM): l'identificador no és al fitxer de descripció de la màquina;
- "machine ...: EDM condition \"...\" states no gap" (la condició EDM no declara cap gap): afegiu el gap a aquesta condició.

Sobre l'òrbita (només Sinker Burn):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers" (la màquina no inclou aquesta òrbita a edm.orbits: erosioneu sense òrbita o trieu un patró que la màquina ofereixi);
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it" (la màquina no declara cap radi d'òrbita màxim: l'òrbita no es pot comprovar);
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ..." (el radi de l'òrbita supera el radi d'òrbita màxim de la màquina);
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius" (una òrbita amb aquest radi no mou res: indiqueu un radi positiu).

Sobre la profunditat i l'elèctrode (cada missatge comença per "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth" (aquesta profunditat no erosiona res: indiqueu una profunditat positiva);
- "the servo feed ... must be positive" (la velocitat d'avanç servo ha de ser positiva);
- "the cavity floor datum (...) stands above the work top (...)" (la referència del fons de la cavitat queda per sobre de la part superior de la peça);
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." (la profunditat arriba més enllà de la referència del fons de la cavitat): erosioneu menys profund, o baixeu la referència si la cavitat realment és més fonda;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ..." (la profunditat arriba més enllà del fons del model);
- "the burn floor Z ... does not enter the work (its top is Z ...)" (el fons de l'erosió no entra a la peça);
- "the approach plane Z ... must stand above the work top Z ..." (el pla d'aproximació ha de quedar per sobre de la part superior de la peça): apugeu el pla d'aproximació a la pestanya Heights;
- Un gap d'espurna tan gran com la profunditat d'erosió: erosioneu més profund o seleccioneu un gap més petit perquè l'elèctrode entri a la peça.
- Una erosió més profunda que la longitud de l'elèctrode: feu servir un elèctrode més llarg o erosioneu menys profund perquè el portaeines quedi per sobre de la peça.

Sobre el marge de l'erosió lateral (cada missatge comença per "sinker side burn:"):

- Un gap més gran que el subdimensionament de l'elèctrode: trieu una condició amb un gap que s'ajusti al subdimensionament.
- Un moviment més gran que el subdimensionament menys el gap: moveu menys la paret o feu servir un elèctrode amb més subdimensionament.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)" (una Sinker Side Burn es mou al llarg d'un sol eix i no admet òrbita; per orbitar, feu servir una Sinker Burn).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
