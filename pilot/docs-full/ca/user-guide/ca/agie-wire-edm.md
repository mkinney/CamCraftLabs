> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/agie-wire-edm.md>.

# Passar una tasca d'Agie Classic Cut 2S pel postprocessador

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

CamCraft escriu directament el contorn nominal, el manifest de recursos i l'script de la peça. La tasca s'obre amb zero passos d'erosió. Demana acer per a matrius de treball en fred (material 0001), fil Berco Cut de 0.25 mm i un acabat objectiu de Ra 0.30 µm. Comproveu la tecnologia efectiva del treball al control numèric instal·lat abans d'assignar cap pas de tall. El control numèric calcula els desplaçaments i les passades de repàs. La vista prèvia del centre del fil de CamCraft fa servir un gap d'acabat representatiu de 0.005 mm.

## Passar pel postprocessador des de l'espai de treball d'electroerosió per fil

1. Munteu **AGIECUT Classic 2S (template)** com a màquina de l'estacada. A l'editor de màquines, obriu **EDM** i afegiu una condició amb l'identificador **AGIE_QN2**, la funció **rough**, un diàmetre de fil de **0.25 mm** i un gap de vista prèvia de **0.005 mm**. Apliqueu aquest canvi a la màquina muntada. Trieu **Agie Wire EDM (AgieVision)** al selector de postprocessador.
2. Definiu una peça en brut rectangular, alineada amb els eixos, de 350 × 250 mm com a màxim en planta. Trieu un gruix de la peça en brut de 15, 20, 40 o 80 mm. La peça en brut i l'origen del treball, conjuntament, han de cabre dins d'aquesta extensió. Verifiqueu el zero peça instal·lat i la cursa disponible dels eixos a Agie Control. CamCraft rebutja els perfils que indiquen un límit de cursa en X o Y, perquè la seva vista prèvia no pot comprovar tota la trajectòria resident respecte d'aquest límit. Poseu el primer origen de treball, sense rotació, a la part superior de la peça en brut. La seva posició XY determina les coordenades de la tasca.
3. Feu servir una sola peça modelada i creeu un sol **Wire Contour**. Per a entre dos i nou punxons sobre la mateixa peça en brut, seguiu **Agrupar punxons capturats** més avall. Per a una obertura de matriu, seguiu **Seleccionar una obertura de matriu** més avall. Per a dues obertures en una placa, seguiu **Agrupar dues obertures de matriu en una placa** més avall. Per a un punxó, seleccioneu el model complet del punxó. Feu servir un punxó amb costats rectes, parets verticals i extrems plans als plans de la peça en brut. S'admeten cares en angle. Deixeu com a mínim 0.4 mm de material en brut al voltant del polígon nominal. Les cantonades agudes poden necessitar més material en brut: el postprocessador també comprova la intersecció de les dues línies de cara desplaçades i l'escombrada del fil en aquella cantonada. CamCraft comprova cada cantonada amb el desplaçament de desbast mesurat per al gruix de la peça en brut seleccionat. El marge de la peça en brut inclou el radi del fil de 0.125 mm. S'admeten alguns contorns reentrants. Una cantonada interior tancada no s'accepta si el desplaçament de desbast per al gruix de la peça en brut seleccionat deixa més de 0.002 mm al vèrtex nominal. Els segments curts i les cares molt properes entre si no s'accepten si les trajectòries de desbast adjacents es poguessin trobar. El punxó ha de tenir una cara exterior recta que permeti que l'entrada quedi completament dins de la zona de material sobrant. Es rebutgen els cossos addicionals, els subperfils seleccionats, els forats i els esglaons. Seleccioneu un fil de 0.25 mm i la condició **AGIE_QN2**. Definiu els plans de treball a la part superior i a la inferior de la peça en brut, i especifiqueu com se subjecta el punxó. L'opció de captura confirma que el punxó queda sostingut quan s'allibera. Mantingueu el fil vertical. No s'admeten la conicitat, el treball a quatre eixos, el buidatge per erosió (burnout), les passades de repàs explícites, els ponts de subjecció ni els models d'utillatge.
4. Col·loqueu el centre d'un forat d'enfilat de 2 mm, trepat prèviament, al material sobrant. Tot el forat ha de quedar dins de la peça en brut. Permeteu una aproximació perpendicular a l'interior d'una cara recta amb com a mínim 3 mm d'entrada i com a mínim 3 mm de cara recta a cada costat del punt d'entrada. Genereu l'operació.
5. Obriu **Post**, trieu **One program** i mantingueu els ajustos generals del postprocessador amb els valors per defecte. A **Wire EDM technology**, establiu **Separation cut length (mm)** a **1.0**. En un contorn tancat, el valor zero deixa la separació sense especificar i bloqueja el postprocessador. Per a un tronçat obert, vegeu **Generar amb el postprocessador un tronçat obert recte**. Aquesta longitud s'aplica al segment de separació que genera Agie Control. Comproveu-ne la posició, les passades de repàs i la seqüència d'alliberament a la vista prèvia de la tasca del control numèric. Introduïu la carpeta superior i un **Job folder name** nou, com ara `PUNCH40`. Feu servir fins a vuit lletres majúscules o xifres, començant per una lletra. El postprocessador publica tot el directori després de la validació. Per conservar una tasca anterior, doneu un nom diferent a la nova.

### Seleccionar una obertura de matriu

Feu servir una placa retinguda de 20 mm de gruix amb una sola obertura passant, tapes planes i parets verticals. Es rebutgen altres gruixos de placa: el control numèric només ha comprovat el cicle de la matriu a 20 mm. A la pestanya **Geometry** del Wire Contour, trieu **Edges** i feu doble clic en una aresta de la vora superior de l'obertura per agafar tota la vora, o feu Ctrl+clic o Shift+clic a les seves arestes connectades una per una. Establiu el costat del fil a **Die** i activeu **Freed piece captured** quan l'estacada reté el retall alliberat. CamCraft compara la vora seleccionada amb l'obertura de la placa en tota la seva alçada. Es rebutja una caixera cega, una aresta exterior o una vora incompleta.

Els cantonades rodones d'un sòlid (un model STEP) s'escriuen com a arcs. El CamCraft llegeix cada arc de nou de la malla del model, com fa el Wire Contour, i l'objecte ISO té els mateixos `G03` blocs que per a un plànol de l'obertura. Llavors s'apliquen les condicions de **Obertura de matriu a partir d'una cadena DXF de línies i arcs**. Si els arcs no es poden escriure, el CamCraft usa les facetes com a parets rectes, i un rebuig també diu per què els arcs no s'han escrit.

L'obertura de parets rectes ha de ser convexa. En una matriu, el control numèric aplica el desplaçament cap a l'interior de l'obertura, de manera que cada cantonada de l'obertura és una cantonada interior de la placa. Una cantonada no s'accepta si el desplaçament de desbast de la fila de 20 mm (0.245 mm) deixa més de 0.002 mm al vèrtex nominal. Una cantonada a escaire no s'accepta. Les facetes d'una malla, com les dels extrems facetats de l'exemple, sí que s'accepten quan són prou llargues per mantenir separades les seves cantonades de desbast. Deixeu com a mínim 0.4 mm de placa i de material en brut entre cada paret i la vora de la peça en brut.

Col·loqueu el forat d'enfilat complet de 2 mm dins de l'obertura. CamCraft entra a la paret recta més propera que té com a mínim 3 mm d'entrada des del forat i com a mínim 3 mm de paret recta a cada costat de l'entrada perpendicular. El punt d'entrada es manté com a mínim a 0.4 mm de cadascuna de les altres parets. L'objecte ISO llista l'obertura nominal en sentit antihorari des de l'entrada, i l'script de l'estacada indica el costat de la matriu (`c_die`).

### Agrupar dues obertures de matriu en una placa

Feu servir una placa retinguda amb exactament dues obertures passants, una sola estacada, una peça en brut de 20 mm i la mateixa condició de fil **AGIE_QN2** per a les dues operacions. La placa ha de ser l'únic model, sense cap dibuix col·locat. Creeu un **Wire Contour** per a cada obertura. Seleccioneu la vora superior de cada obertura, introduïu-ne el forat d'enfilat propi dins d'aquella obertura i confirmeu la captura del seu retall. Cada obertura ha de complir les regles de **Seleccionar una obertura de matriu** de més amunt. Deixeu una franja lliure de placa al llarg de X o Y entre les dues zones de tall. La zona de tall de cada treball inclou l'obertura, el seu forat d'enfilat, l'entrada de 3 mm, la cantonada de desbast més allunyada i el radi del fil de 0.125 mm. Genereu les dues operacions i passeu-les pel postprocessador a una carpeta de tasca nova amb un nom de fins a set caràcters. CamCraft rebutja un punxó i una matriu en un mateix grup, la mateixa obertura seleccionada dues vegades, una placa amb un altre nombre d'obertures i AGIE_BERCO_RA035.

Executeu l'exemple original de dues obertures des de l'arrel del projecte.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-pair.camscript
```

La carpeta `DUODI20` conté dos fitxers ISO, un SBR i un SBL. El treball esquerre `CUT1` enfila el fil a X−35.5 Y0. El treball dret `CUT2` enfila el fil a X24.5 Y0. Tots dos treballs indiquen el costat de la matriu (`c_die`) i fan referència a una mateixa qualitat CCB030. Assigneu la fila TECCUT a cada treball.

A la comprovació al control numèric fora de línia, cada treball mostrava **Matrijs** i `CCB030[4]` després de TECCUT, amb desplaçaments de 0.245, 0.155, 0.140 i 0.134 mm cap a l'interior de la seva obertura. La comprovació formal no va informar de cap error. El traçat va tallar primer la passada principal de les dues obertures, després les dues separacions d'1 mm, després les tres passades de repàs de `CUT1` i les tres passades de repàs de `CUT2`. Cap moviment de tall va travessar la placa entre les obertures. Sosteniu els dos retalls abans que el control numèric alliberi cada tram de separació. Comproveu cada desplaçament cap a l'interior i l'alliberament dels dos retalls a la vista prèvia del control numèric abans d'executar la tasca.

<a id="qn2-offsets-by-stock-thickness"></a>

### Desplaçaments QN2 segons el gruix de la peça en brut

Agie Control ha calculat aquests desplaçaments del centre del fil a les cares exteriors rectes d'un punxó rectangular sintètic. Totes les cotes són en mil·límetres. La tasca AgieVision envia la geometria nominal. La tecnologia resident aplica cada desplaçament. La revisió del postprocessador indica els desplaçaments del gruix seleccionat. Comproveu-los al control numèric abans de GRAFICHECK i FORMALCHECK.

| Gruix de la peça en brut | Desbast | Repàs 1 | Repàs 2 | Repàs 3 |
| ---: | ---: | ---: | ---: | ---: |
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

La comprovació d'espai lliure arrodoneix el desplaçament de desbast més el radi del fil a la dècima de mil·límetre superior. Per a aquests quatre gruixos, això dona 0.4 mm en una cara recta. En una cantonada punxeguda, el postprocessador comprova a part la unió en biaix per a aquell gruix. Es rebutgen els altres gruixos. Necessiten les seves pròpies mesures del control numèric.

### Demanar Ra 0.35 µm per a un punxó de 20 mm

Per a un punxó poligonal tancat en acer per a matrius de treball en fred de 20 mm, podeu sol·licitar la qualitat **CCB035** en lloc de CCB030. Afegiu una condició de màquina muntada amb l'identificador **AGIE_BERCO_RA035**, funció **rough**, diàmetre de fil **0.25 mm** i gap de previsualització **0.005 mm**. Seleccioneu **AGIE_BERCO_RA035** al camp de condició de Wire Contour. El fitxer de projecte conserva la selecció. La tasca sol·licita **Ra 0.35**, **Te 1.50** i **Tkm 1.00**, amb l'opció de velocitat (**Snelheid** al control) activada i les altres dues opcions desactivades. La tasca no activa cap tecnologia: després de la importació, el treball mostra **CCB035[0]**. Tots els altres fitxers de la tasca són els mateixos que per a CCB030.

Al control fora de línia, la capçalera TECCUT d'aquesta sol·licitud mostra **TYPE:VS**, i TECCUT preselecciona la tecnologia Ra 0.35 **`estbca25nsn060b035020`**. Identifiqueu la tecnologia per aquest nom. El número de la primera columna de TECCUT és una distància de coincidència que canvia amb la sol·licitud; no és un número de fila. Amb aquesta tecnologia assignada, el treball té **5 passades** (el tall principal i quatre passades de repàs) amb aquests desplaçaments: **0.234, 0.189, 0.154, 0.139 i 0.129 mm**. L'última passada de repàs va en el sentit del tall principal i acaba sobre la cara del contorn. Si la capçalera, la tecnologia preseleccionada, el nombre de passades o els desplaçaments són diferents, atureu-vos i no feu el tall. Ra és el valor sol·licitat; només un tall físic permet mesurar la superfície.

CamCraft rebutja AGIE_BERCO_RA035 per a altres gruixos de peça en brut, una obertura de matriu, un tronçat obert, un grup de punxons i un cercle o un oblong DXF. No s'escriu cap fitxer. Utilitzeu AGIE_QN2 per a aquestes tasques.

Executeu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/fine-punch.camscript` amb un directori de sortida `FINE20` nou.

### Sol·licitar Cobra Cut D 0.25 mm per a un punxó de 40 mm

Per a un punxó poligonal tancat en acer per a matrius de treball en fred de 40 mm, podeu utilitzar fil Cobra Cut D 0.25 mm. Afegiu una condició de màquina muntada amb funció **rough**, diàmetre de fil **0.25 mm** i gap de previsualització **0.005 mm**, i seleccioneu-la al camp de condició de Wire Contour. Cada condició sol·licita el seu propi nom de qualitat:

| Condició | Qualitat | Sol·licitud | Passades | Desplaçaments en mm |
|---|---|---|---|---|
| **AGIE_COBRA_RA030** | **CCD030** | Ra 0.30, Te 1.50, Tkm 1.00, tres opcions desactivades | 4 | 0.250, 0.170, 0.145, 0.135 |
| **AGIE_COBRA_RA070** | **CCD070** | Ra 0.70, Te 1.50, Tkm 1.00, tres opcions desactivades | 3 | 0.245, 0.165, 0.140 |

Tant la peça com el treball fixen el fil **Cobra Cut D 0.25**. La tasca manté la separació d'1 mm. CamCraft utilitza el primer desplaçament de la qualitat per a les seves comprovacions de distància de seguretat de desbast. Els desplaçaments provenen de dues tasques sintètiques fora de línia. Són valors de moviment; només una peça física permet mesurar la superfície. Abans d'assignar TECCUT, comproveu que el control mostri Cobra Cut D 0.25, la qualitat sol·licitada i el nombre de passades. Si alguna d'aquestes dades és diferent, atureu-vos i no feu el tall.

CamCraft rebutja AGIE_COBRA_RA030 i AGIE_COBRA_RA070 per a altres gruixos de peça en brut, una obertura de matriu, un tronçat obert, un grup de punxons i un cercle o un oblong DXF. No s'escriu cap fitxer.

## Proveu el punxó sintètic

Des de l'arrel del projecte, executeu l'script subministrat amb una compilació local de la CLI d'escriptori de CamCraft.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch.camscript
```

L'script importa un punxó rectangular original de 40 × 20 × 20 mm, el col·loca en una peça en brut de 80 × 60 × 20 mm i fixa el punt d'enfilat a X−30 Y0. La seva crida al postprocessador selecciona el tall de separació amb `options: {separationLengthMm: 1.0}`. La cara superior de la peça en brut és Z0 a la tasca. El directori `PUNCH40` conté el contorn nominal a `PUNCH40.ISO`, la seva referència d'importació a `PUNCH40.SBR` i la peça, el punt d'inici i la qualitat sol·licitada a `PUNCH40.SBL`. Les destinacions existents es rebutgen. Editeu el nom de sortida de l'script per crear una altra tasca.

Per a una entrada obliqua, executeu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/oblique-punch.camscript` amb una destinació `POLY20` nova. Aquest punxó pentagonal té una cara d'entrada amb un pendent 3:4. El seu forat d'enfilat a X−20.5 Y6 s'aproxima a X−12.5 Y0 perpendicularment al mig d'aquesta cara.

Executeu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/slope-punch.camscript` per a una cara d'entrada 7:10. La tasca `SLOPE20` manté el forat trepat a X−20.5 Y6. La seva entrada perpendicular queda entre coordenades ISO de cinc decimals. CamCraft pot moure el punt d'entrada fins a 0.00001 mm cap al material sobrant tot preservant el tram d'entrada des del forat (lead), l'espai de separació i la distància de seguretat de la passada de desbast. Les dues tasques s'obren amb zero passos d'erosió, igual que la tasca rectangular.

Executeu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/notched-punch.camscript` per a una entalla reentrant de 20 mm d'amplada i 1 mm de fondària. La tasca `NOTCH20` entra a X−20 Y0 des del forat a X−30 Y0. La punta nominal de l'entalla és a X0 Y9. La tasca s'obre amb zero passos d'erosió, igual que les altres tasques.

Executeu `cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/die-plate.camscript` per a una obertura de matriu. L'script selecciona la vora superior completa d'una placa de 60 × 60 × 20 mm en una peça en brut de 70 × 70 × 20 mm. L'obertura de 38 costats té parets rectes a X±12.5 i extrems semicirculars facetats. La tasca `DIE20` entra a la paret a X−12.5 Y0 des del forat a X−5.5 Y0. S'obre amb zero passos d'erosió. El seu script d'estacada és l'estacada del punxó amb el costat de matriu.

## Agrupar punxons capturats

Utilitzeu una estacada amb una peça en brut de 20 mm i de dos a nou punxons modelats complets. Creeu un **Wire Contour** per a cada punxó. Seleccioneu el model de punxó, el costat del fil **Punch** i la mateixa eina de fil i la condició **AGIE_QN2** per a tots. Doneu a cada operació el seu propi forat d'enfilat i confirmeu la captura per separat per a cada punxó. Cada model ha de ser el punxó d'una sola operació. Es rebutja qualsevol altre model, un dibuix col·locat, una obertura de matriu, un tronçat obert o una desena operació.

Deixeu una franja lliure al llarg de X o Y entre les àrees de tall completes de cada parell de punxons, també de dos punxons que no siguin consecutius al programa. L'àrea de cada punxó inclou el sòlid, el forat d'enfilat, l'entrada de 3 mm, la cantonada de desbast més allunyada de la fila de 20 mm i el radi del fil de 0.125 mm. CamCraft rebutja la tasca quan dues àrees no estan separades, i el missatge indica el nom dels dos treballs. Aquesta comprovació pot rebutjar algunes disposicions imbricades o en diagonal que són segures.

Trieu un nom de tasca nou de fins a set lletres i dígits. El postprocessador afegeix un dígit al nom per a cada objecte ISO, per exemple `PAIR201.ISO` i `PAIR202.ISO`. L'únic SBR llista tots els objectes ISO, i l'únic SBL té un grup amb els treballs `CUT1`, `CUT2` i així successivament en l'ordre del programa. Tots els treballs utilitzen l'origen de la peça en brut i l'única qualitat sol·licitada. Cada treball s'obre amb zero passos d'erosió. Assigneu TECCUT a cada treball. A la previsualització del control, comproveu la seqüència de perfil i separació i el forat d'enfilat de cada treball. El control pot completar les passades de perfil de tots els punxons abans de començar els seus talls de separació.

Executeu l'exemple original des de l'arrel del repositori:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-pair.camscript
```

El punxó rectangular esquerre comença a X-30 Y0. El punxó dret de cinc costats comença a X1 Y0. Copieu conjuntament els quatre fitxers del directori `PAIR20`.

L'exemple de tres punxons escriu una tasca `TRIO20` de cinc fitxers. L'exemple de la graella col·loca nou punxons rectangulars amb un pas de 32 mm en una peça en brut de 120 × 100 × 20 mm i escriu onze fitxers al directori `NINE20`. Cada punxó comença 13 mm a l'esquerra del seu centre.

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-trio.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/punch-grid.camscript
```

## Generar amb el postprocessador un tronçat obert recte

Utilitzeu acer per a matrius de treball en fred de 20 mm, Berco Cut 0.25 mm i AGIE_QN2. Modeleu el sòlid que es conserva com un sol prisma d'alçada completa. Seleccioneu l'aresta recta de paret, paral·lela a X o Y, que arriba a cares oposades de la peça en brut rectangular. A **Geometry**, trieu **Left** o **Right** de manera que l'amplada del solc de tall quedi al costat sobrant quan es recorre la cadena seleccionada. Desmarqueu **Start hole stated**. El postprocessador AgieVision prolonga cada extrem del tall nominal 4 mm fora del material, en buit. Utilitza una aproximació perpendicular separada a cada extrem.

Subjecteu amb brides les dues peces resultants, cadascuna de manera independent. Mantingueu les brides fora de tota la trajectòria del fil, de les cues de 4 mm i de les dues aproximacions de 3 mm. La passada de desbast separa el retall sobrant abans de tres passades de repàs més. Si només hi ha un recollidor, el retall sobrant es pot moure. Centreu la peça en brut als punts mitjans de les curses X i Y instal·lades. A **Passes**, confirmeu **Both pieces clamped through all passes** i **Stock centered in installed XY travel**. El postprocessador comprova les cues en buit, els punts d'aproximació, l'origen de treball i l'envolupant del fil respecte del recorregut centrat de 350 × 250 mm. Utilitza el desplaçament de desbast de la fila de 20 mm (0.245 mm) més el radi del fil de 0.125 mm. Utilitzeu una distància de seguretat de sortida de 3.6 mm o menys.

Trieu **Agie Wire EDM (AgieVision)**, poseu **Separation cut length (mm)** a zero i trieu un directori de sortida nou. El control numèric alterna el sentit del recorregut a través de la peça en passades successives. Després de TECCUT, les quatre passades de la fila de 20 mm estan desplaçades 0.245, 0.155, 0.140 i 0.134 mm cap al material sobrant. Inspeccioneu la comprovació formal i les quatre passades de tall representades abans de mecanitzar.

Executeu qualsevol dels dos exemples originals des de l'arrel del repositori:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-lower.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/cutoff-upper.camscript
```

Els exemples seleccionen costats oposats d'una peça en brut sintètica de 80 × 60 × 20 mm. Cadascun escriu una tasca AgieVision, anomenada `LOWER20` o `UPPER20`. Cada tasca s'obre amb zero passos d'erosió i sense cap tall de separació. La tasca esquerra té el costat `c_left` i la tasca dreta té `c_right`. El punt d'entrada `stp1` i el punt de sortida `stp2` són 4 mm més enllà de cares oposades de la peça en brut i 3 mm cap al costat sobrant de la línia. Al control, assigneu a cada tasca la fila TECCUT que li correspon abans de la comprovació formal.

## Punxó a partir d'un cercle o d'un oblong DXF

Creeu una peça en brut prismàtica rectangular de 20 mm de gruix, importeu un perfil DXF i col·loqueu-lo a la cara superior de la peça en brut. Creeu un punxó **Wire Contour** vertical amb la peça retinguda. A **Geometry**, seleccioneu la cadena tancada del contorn del punxó. La cadena ha de ser un `CIRCLE` DXF, o bé un oblong format per dues línies rectes i dues entitats `ARC` semicirculars tangents amb el mateix radi. Els costats rectes han de tenir com a mínim 6 mm de llargada. La resta de geometria del dibuix ha de quedar apartada del tall.

El generador i les lleis del fil fan servir un polígon que envolta cada arc real amb una desviació màxima de 0.000025 mm. L'objecte ISO d'AgieVision conté els arcs nominals: blocs `G03` amb els centres exactes dels arcs com a valors incrementals `I` i `J`. El control numèric aplica el seu propi desplaçament del fil. L'script de l'estacada és el del punxó modelat.

La tasca AgieVision té aquests límits:

- L'oblong té costats rectes paral·lels a X o a Y. Situeu el forat d'enfilat almenys 3 mm per fora d'un costat recte, amb almenys 3 mm d'aquest costat a cada banda de l'entrada perpendicular.
- El cercle té un radi de 6 a 15 mm. Situeu el forat d'enfilat sobre un radi horitzontal o vertical, almenys 3 mm més enllà del cercle. L'objecte ISO comença en aquest punt del cercle i té dos semicercles. El control numèric aplica la separació d'1 mm al llarg del cercle.
- Els centres, el radi i els extrems dels arcs han de ser a la quadrícula ISO de cinc decimals.
- La peça en brut ha de tenir almenys 0.4 mm més enllà de cada punt extrem dels arcs, i el forat complet ha de quedar dins de la peça en brut. La resta del dibuix ha de quedar fora d'aquesta mateixa zona.

Les obertures de matriu amb arcs, les altres altures de peça en brut i els grups es rebutgen. Executeu els exemples originals des de l'arrel del repositori, cadascun amb una destinació nova:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/racetrack.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/circle-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/north-circle.camscript
```

La tasca `RACE20` té un oblong R10, desplaçat i girat 90 graus, amb els centres dels extrems semicirculars a X−6 Y1 i X10 Y1. La tasca `CIRCLE20` té un cercle R10 amb el forat a X−17 Y0. La tasca `NORTH15` té un cercle R15 amb el forat a X0 Y22.

## Punxó a partir d'un bucle DXF convex de línies i arcs tangents

Una cadena DXF tancada d'entitats `LINE` i `ARC` que no sigui un cercle ni un oblong també pot ser un punxó. Seleccioneu la cadena com en el cas d'un oblong. S'apliquen aquestes condicions:

- Cada unió ha de ser tangent, i el bucle ha de ser convex: cada arc gira en sentit antihorari al voltant del punxó, com a màxim 180 graus. Els arcs poden tenir radis diferents entre si, dins del rang de 0.5 a 20 mm.
- El bucle té com a mínim un costat recte i com a màxim 128 segments.
- Almenys un costat recte és paral·lel a X o a Y. Situeu el forat d'enfilat almenys 3 mm per fora d'aquest costat, amb almenys 3 mm d'aquest costat a cada banda de l'entrada perpendicular. Els altres costats poden ser oblics.
- Totes les unions i els centres dels arcs han de ser a la quadrícula ISO de cinc decimals. El postprocessador comprova, en unitats de la quadrícula, el radi exacte al quadrat als dos extrems de cada arc i la direcció tangent a cada unió.
- La peça en brut ha de tenir almenys 0.4 mm més enllà de cada punt extrem del bucle, i el forat complet ha de quedar dins de la peça en brut. La resta del dibuix ha de quedar fora d'aquesta mateixa zona.

El generador i les lleis del fil fan servir un polígon de fins a 2,048 (dos mil quaranta-vuit) vèrtexs que envolta cada arc real amb una desviació màxima de 0.000025 mm. L'objecte ISO d'AgieVision conserva cada punt final i cada centre d'arc nominals. El control numèric aplica el seu propi desplaçament del fil a cada arc i a cada recta.

Executeu els exemples originals des de l'arrel del repositori, cadascun amb una destinació nova:

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/rounded-punch.camscript
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/three-corner-punch.camscript
```

La tasca `ROUND20` té quatre arcs de cantonada amb radis alterns de 6 i 4 mm, i el forat a X0 Y−21. La tasca `THREEARC` té tres arcs R5 que abasten uns 143.13, 126.87 i 90 graus, un costat recte oblic i el forat a X12 Y−12.

## Obertura de matriu a partir d'una cadena DXF de línies i arcs

Una cadena DXF tancada d'entitats `LINE` i `ARC` pot ser una obertura de matriu en una placa de 20 mm. L'obertura pot ser reentrant: hi poden sobresortir cap endins zones de la placa. Definiu el costat del fil com a **Die**, seleccioneu la cadena com en el cas d'un punxó, poseu el forat d'enfilat dins de l'obertura i activeu **Freed piece captured**. S'apliquen aquestes condicions:

- Cada arc s'uneix tangencialment amb els elements veïns. Només dues parets rectes es poden trobar en una cantonada viva.
- S'accepta una cantonada viva allà on la placa sobresurt cap a dins de l'obertura: el control numèric fa girar el fil al seu voltant. Una cantonada interior viva de la placa falla si el desplaçament de desbast (0.245 mm) deixa més de 0.002 mm al vèrtex. Feu-hi un arrodoniment.
- Un arc que gira en sentit antihorari en l'obertura recorreguda en sentit antihorari (un arrodoniment interior de la placa) ha de tenir un radi més gran que el desplaçament de desbast, 0.245 mm. El control numèric no rebutja un arc més petit: omet aquest arc a cada passada amb un desplaçament més gran i fa un tall en cantonada viva. CamCraft sí que el rebutja. Tots els arcs tenen radis de 0.5 a 20 mm.
- Les parets que no són veïnes es mantenen separades per més de dos desplaçaments de desbast més la cantonada de desbast més llarga, aproximadament d'1 a 1.2 mm.
- Almenys una paret recta és paral·lela a X o a Y. Situeu el forat cap a l'interior de l'obertura, almenys a 3 mm d'aquesta paret, amb almenys 3 mm de la paret a cada banda de l'entrada perpendicular. Tot el forat de 2 mm queda a més d'1 mm de totes les parets, i l'entrada recta es manté a més de 0.4 mm de qualsevol altra paret. CamCraft entra a la més propera de les parets d'aquest tipus.
- Totes les unions i els centres dels arcs han de ser a la quadrícula ISO de cinc decimals, amb radis al quadrat iguals als dos extrems de cada arc. El control numèric mou el centre d'un arc els radis del qual difereixen lleugerament, i no dibuixa cap trajectòria quan difereixen més.
- Deixeu almenys 0.4 mm de placa entre la vora de la peça en brut i cada paret i punt extrem d'arc de l'obertura. La resta de geometria del dibuix no ha de tocar l'obertura ni entrar-hi.

L'objecte ISO enumera l'obertura nominal en sentit antihorari des de l'entrada amb blocs `G01`, `G02` i `G03` i centres incrementals `I`/`J`. L'script de l'estacada és el de l'estacada de la matriu (`c_die`).

```sh
cargo run -p camcraft-app --bin camcraft-cli -- script examples/agie/reentrant-die.camscript
```

La tasca `REENT20` té cantonades R2, una dent amb dues puntes vives a la paret dreta, una llengüeta amb una punta rodona R4 a la paret superior i el forat a X0 Y−7. En una còpia fora de línia del programari del control numèric, la tasca es va importar amb zero passos, va prendre la fila TECCUT per a 20 mm i va superar FORMALCHECK. La representació gràfica mostrava la passada de desbast dins de l'obertura, un arc concèntric per a cada arrodoniment, un gir rodó a cada punta de dent i la separació d'1 mm abans de l'entrada.

## Obriu la tasca a Agie Control

Manteniu junts tots els fitxers del directori de la tasca. Un grup de punxons té un objecte ISO per a cada treball: importeu-los tots. Al gestor de fitxers del control numèric, obriu **Imp/exp** i importeu l'objecte ISO a **ISO Sys**. A continuació, importeu l'SBL a **SBL Sys**, mantenint l'SBR corresponent al costat de l'SBL. A la llista de peces, trieu **New workpiece → Script Files**, seleccioneu l'SBL importat i confirmeu amb **OK**.

Seleccioneu la peça acabada de crear. Després d'una importació repetida, una peça anterior pot conservar els seus passos de mecanitzat. Comproveu que la geometria ISO i el forat d'enfilat del treball nou corresponguin a l'estacada. Comproveu que el treball nou mostri **[0]**. En aquest punt, **FORMALCHECK** hauria d'indicar que la tecnologia no està definida.

1. Obriu **Work Details** al treball nou. Comproveu l'acer **0001**, el fil **Berco Cut 0.25**, l'altura de la peça en brut que heu seleccionat (**15**, **20**, **40** o **80 mm** per a un punxó, **20 mm** per a una matriu) i la qualitat de treball efectiva. Els valors sol·licitats per a **CCB030** són **Ra 0.30**, **Te 1.50** i **Tkm 1.00**, amb tres opcions desactivades. Per a **CCB035**, la Ra sol·licitada és **0.35** i l'opció de velocitat està activada. Comproveu les dues opcions que mostra el control numèric. Una qualitat resident amb el mateix nom pot contenir valors diferents.
2. Si algun valor visible és diferent, feu servir **Quality → Define** en aquest treball per seleccionar els valors sol·licitats. Confirmeu els paràmetres efectius abans de continuar.
3. Obriu **Technology**, seleccioneu **TECCUT** i trieu **Assign** a la fila corresponent. Inspeccioneu els passos generats. Els desplaçaments de la passada de desbast i de les passades de repàs han de coincidir, en aquest ordre, amb la fila del gruix de peça en brut seleccionat a [Desplaçaments QN2 segons el gruix de la peça en brut](#qn2-offsets-by-stock-thickness). La revisió del postprocessador indica els mateixos quatre desplaçaments. Per a **CCB035**, comproveu en canvi el nom de la tecnologia i els cinc desplaçaments a **Demanar Ra 0.35 µm per a un punxó de 20 mm**. Una placa de matriu i un tronçat obert sempre tenen 20 mm de gruix, de manera que fan servir la fila de 20 mm. Per a una peça en brut de 20 mm, els desplaçaments són **0.245, 0.155, 0.140 i 0.134 mm**.
4. Executeu **FORMALCHECK**. Reviseu els errors i els avisos. Deseu la peça i executeu **GRAFICHECK**. Comproveu la referència XY i el recorregut tal com estan a la instal·lació, l'aproximació des del forat i la compensació: per fora en un punxó, per dins en l'obertura d'una matriu. Verifiqueu la secció de separació d'1 mm, la seqüència de les passades de repàs i el suport per a quan el punxó o el retall quedin lliures. CamCraft no ordena cap pausa manual abans del tall de la secció que allibera la peça.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20agie-wire-edm.md%20%28ca%29&what=translation&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ca&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20agie-wire-edm.md%20%28ca%29&what=English%20text&page=camcraft%3A%20docs%2Fuser-guide%2Fagie-wire-edm.md&language=ca&commit=618466ff3a99ef245ea3d3b58c23ee6dff91f3e2).
