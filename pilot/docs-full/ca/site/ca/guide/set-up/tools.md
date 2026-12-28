+++
title = "Eines i biblioteques d'eines"
description = "Creeu eines, definiu portaeines i nombres d'eina, i intercanvieu biblioteques d'eines de CamCraft."
weight = 3
aliases = ["guide/tools/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/tools.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

<a id="create-and-edit-a-tool"></a>

## Crear i editar una eina

Obriu {{ <icon name="tools" /> }} **Tools** a l'esquerra de la cinta. Trieu **New...** i després **New tool…**, doneu a l'eina un nom únic i seleccioneu-ne el tipus. Introduïu els valors de la part tallant, els llavis, el mànec, el portaeines, la velocitat i l'avanç. Trieu **Add tool** per desar-la.

**Tools** obre la finestra independent **Tool library**, no una subfinestra acoblada. Podeu mantenir-la oberta al costat de la finestra gràfica mentre Properties mostra un altre element. L'antiga pestanya acoblada Tool library ja no existeix. **View > Tool library…** també obre la finestra. A **Cutting tools**, trieu **Document** per a les eines de la tasca o **Catalog** per a les eines integrades. Els filtres per tipus d'eina i per nom s'apliquen a tots dos orígens. **My library** mostra els vostres propis components d'eina (vegeu [Components i piles d'eines](#tool-components-and-stacks)).

La finestra té una capçalera i un peu a cada pàgina. La capçalera té l'opció per tornar enrere, el nom de la pàgina i les pestanyes **Cutting tools** i **Holders**. El peu mostra una indicació i els botons de la pàgina: **Close** en una llista, o **Duplicate**, **More**, **Revert** i **Apply** en una eina oberta. Una eina nova hi té **Cancel** i **Add tool**.

**Duplicate** està desactivat mentre l'editor conté un esborrany que no heu aplicat: els camps de l'eina, una tria de portaeines o un contorn de portaeines Custom, un cos importat o tornat a col·locar, o una pila de components diferent de la desada. El text que apareix en passar-hi el punter indica cada esborrany amb canvis sense aplicar. **Apply** els aplica tots. Un clic al botó desactivat no fa res i conserva l'esborrany. Després d'aplicar l'esborrany, Duplicate torna a funcionar. **Export…** i **Save to My tools**, sota **More**, esperen pel mateix motiu: escriuen l'eina desada, no els valors que heu escrit.

La llista d'eines té una fila de capçalera amb un quadre de cerca, **Search tools**. La cerca llegeix el nom, el tipus, el diàmetre, el portaeines, el nombre d'eina, la referència de catàleg de l'eina i el proveïdor. La capçalera mostra "N of M tools". La barra de l'esquerra mostra cada categoria d'eina. La llista té una columna **Recipes** i una columna **in document**.

Feu clic a l'encapçalament d'una columna per ordenar la llista: el primer clic ordena de la A a la Z, el següent de la Z a la A i el tercer torna a l'ordre en què estava llistada. Els encapçalaments des de **T** fins a **Recipes** permeten ordenar; les columnes del dibuix i de les marques, no. L'ordenació només canvia la vista: no canvia cap eina ni afegeix res a Undo.

A la llista Document, la columna **Holder** indica quin portaeines té una eina:

| Portaeines | L'eina té | Longitud de referència |
|---|---|---|
| Un nom, per exemple "BT40 ER32 x 115" | un portaeines de la biblioteca | la longitud de referència més el voladís |
| **Drawn** | un perfil de portaeines dibuixat | **Unknown** |
| **Body** i un nom de fitxer | un cos importat | **Unknown**, o un guió per a un cos de torn |
| **Assembly** | una pila de components | un guió: obriu l'eina per veure'n la pila |
| **No holder** | cap portaeines | un guió |

Un perfil dibuixat i un cos importat no declaren cap longitud de referència, i CamCraft no n'endevina cap a partir del contorn. Situeu el punter sobre la cel·la Holder per veure què utilitzen les comprovacions de col·lisió. Per a una eina de fresatge amb **No holder**, utilitzen el cilindre de portaeines obtingut de les cotes de l'eina, i el text en dona la mida.

Per canviar una eina del document en aquesta finestra, seleccioneu-la a la llista Document i trieu **Edit...**. L'eina ocupa tota la finestra, amb el seu dibuix al costat dels camps; **‹ List** torna a la llista. Els camps són a les seccions **Tool**, **Geometry**, **Holder**, **Cutting data** i **Details** (el grup de material i les dades de catàleg). Canvieu els camps i trieu **Apply**: els números, el portaeines i el nom són un sol pas de desfer. Si se'n rebutja un, no es desa res i cada valor escrit es manté. Quan sortiu de l'eina amb **‹ List**, amb una altra pàgina o amb **Close**, els vostres canvis també s'apliquen. **Revert** els descarta. La finestra manté el seu propi esborrany; escriure-hi no sobreescriu un esborrany separat de Properties. Seleccionar una eina a la finestra no canvia l'eina a la qual apunta Properties.

Una eina oberta mostra el nom, el número d'eina, els llavis, l'angle d'hèlix, el material de l'eina i el tall central. També mostra el voladís i la longitud de referència que se'n deriva. Una comprovació del rang de subjecció us avisa quan el mànec queda fora del rang de subjecció del portaeines. El voladís segueix la longitud de l'eina fora del portaeines (llavis i mànec junts) fins que escriviu la vostra pròpia mesura. Mai no pot ser més llarg que aquesta longitud: la pàgina ho diu quan una eina més curta el redueix. La vista per defecte és un dibuix lateral de l'eina a escala.

Quan afegiu una eina en una màquina amb posicions reservades, la finestra mostra el mateix nombre d'eina següent que dona **Add tool**. Una màquina que té totes les posicions de palpador ocupades rep un rebuig que diu què cal fer. Si la velocitat de l'eina és fora del rang del capçal de la màquina muntada, la finestra i l'eina MCP `add_tool` avisen immediatament. La comprovació de la màquina indica la solució: editeu la velocitat de l'eina o apliqueu els paràmetres de tall.

Encara podeu seleccionar una eina del document al navegador per editar-ne la configuració a Properties. **Edit tool shape** obre la finestra de forma existent; si Properties mostra una altra eina, primer passa a aquesta eina per editar-ne la forma. Les edicions i les importacions entren a l'historial de desfer. Un canvi de geometria pot deixar obsoletes les operacions que fan servir l'eina. Torneu a generar aquestes operacions abans de postprocessar.

La font **Catalog** de la finestra Tool library ofereix eines integrades. Trieu **Add** al costat d'una entrada disponible per copiar-la al document. Després es pot editar la còpia. La secció **Details** de l'editor desa el grup de material, el número de peça, el proveïdor, el recobriment i les notes; l'angle d'hèlix és a la secció **Geometry**. Acompanyen l'eina en un projecte i en una biblioteca. La importació relaciona les eines pel nom, no pel número de peça.

Un mascle de roscar desa el seu sentit. L'editor de mascles té una casella **Left-hand tap**. L'indicació de la fila diu que un postprocessador que no declara `leftHandTapping` rebutja aquest mascle en postprocessar. Les eines més antigues són a dretes. El postprocessador Haas escriu un roscat rígid amb mascle a esquerres com a G74 amb M04. Cap dels altres postprocessadors integrats escriu un cicle de roscat a esquerres, de manera que CamCraft hi rebutja un mascle a esquerres en postprocessar, abans que s'escrigui cap fitxer NC. El missatge indica el nom de l'operació: `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...`. La sortida a dretes no canvia. El sentit acompanya l'eina en els projectes, les biblioteques d'eines i l'acció de desfer.

Una eina de tall també desa el seu sentit. Cada tipus d'eina que fa girar un capçal té una fila **Left-hand cutter (M4)**. Una eina de tall a esquerres genera `M4` en postprocessar. Un postprocessador que no pot invertir el capçal rebutja una eina de tall a esquerres i n'indica el nom, tant en la creació com en postprocessar. Un canvi del sentit deixa obsoletes les operacions que fan servir l'eina. Un projecte amb una eina de tall a esquerres necessita la versió 83 o posterior del fitxer de projecte.

Trieu **Edit tool shape** per obrir `Tool shape: <name>`. Primer hi ha la biblioteca de portaeines, seguida de les pestanyes **Body** i **Profile**. Les importacions de cossos i els perfils dibuixats s'editen allà; Properties conserva la configuració de l'eina. **Close** tanca la finestra de forma i conserva l'eina.

La previsualització lateral dibuixa les bandes del portaeines que fa servir la comprovació de col·lisió. Per a un portaeines per defecte de la màquina que no hàgiu canviat, inclou el mínim conservador del cilindre de paràmetres que fan servir les comprovacions. La vista 3D del cos apareix mentre un botó Pick està activat per triar una punta o un eix.

La previsualització 3D de la finestra Tool library dibuixa llavis helicoïdals a cada eina amb una part tallant: les freses cilíndriques, de punta esfèrica i tòriques, la fresa cònica (de xamfrà), les eines de tall per a xaveteres, per a ranures en T, de cua d'oreneta i de tipus piruleta, la fresa de forma, les freses per a fer rosques, la broca helicoïdal i el mascle de roscar. El nombre de llavis i l'angle d'hèlix provenen de l'eina. Les eines de torn, el palpador, l'elèctrode i les eines de feix i de fil conserven un model de revolució simple. Els llavis només són una imatge: les comprovacions de col·lisió, de talls no desitjats dins de la peça i de verificació, la simulació i les trajectòries de l'eina conserven l'envolupant de revolució completa de l'eina. Un tema acoloreix el portaeines, el mànec i els llavis amb les claus `tool_model_holder`, `tool_model_shank` i `tool_model_flute`.

Un **Waterjet nozzle** és un tipus d'eina per a màquines de tall per raig d'aigua (vegeu [Tipus de màquines](@/guide/check-and-post/machines.md)).

**Les eines de tall per a ranures en T, per a xaveteres i de cua d'oreneta** tallen una contrasortida, amb una operació [Slot Undercut](@/guide/operations/operations-2d.md#slot-undercut). El diàmetre és el del capçal de l'eina, la longitud de la part tallant és l'alçada d'aquest capçal, i el diàmetre i la longitud del mànec són els del coll. Una eina de cua d'oreneta també té un **Flank angle**, l'angle entre la seva cara inferior i el seu flanc, i un **Corner radius**, el radi de la cantonada de la punta. El capçal de l'eina és més ample a l'equador d'aquesta cantonada, un radi de cantonada per sobre de la punta; un radi de cantonada de 0 és una cantonada viva. La geometria de la contrasortida, les comprovacions de talls no desitjats dins de la peça i la simulació de la peça en brut llegeixen el radi de cantonada, i l'editor d'eines el mostra.

Una **Lollipop cutter** té un cap esfèric sobre un coll més estret. El diàmetre és el de l'esfera. La longitud de la part tallant indica on el coll surt de l'esfera, no l'alçada de l'esfera: l'esfera continua fins a un diàmetre per sobre de la punta. Una esfera de 10 mm amb un coll de 4 mm admet una longitud de la part tallant des de 5 mm fins a uns 9.583 mm; una longitud de la part tallant de 10 mm es rebutja. El diàmetre i la longitud del mànec són els del coll, i l'eina de tall indicada ha de contenir tota l'esfera. Les comprovacions de talls no desitjats dins de la peça i la simulació de la peça en brut avaluen tota l'esfera.

**Centre cutting** indica si l'eina de tall pot penetrar en el material. Definiu-ho segons l'especificació de l'eina real. Les eines de tornejat també tenen ajustos d'orientació o de cantonada palpada. Descriuen el punt que s'ha palpat a la màquina; vegeu [Tornejat](@/guide/operations/operations-turning.md).

### Eines de torn del catàleg

Les cinc eines de torn del catàleg integrat (`TN-1600-0R8`, `GT-0200`, `GT-0300`, `TD-0866-60` i `TD-1732-60`) indiquen el metall dur com a material de l'eina, de manera que els suggeriments de paràmetres de tall responen per a elles. `TN-1600-0R8` comença a 2500 rpm, que és dins del límit del capçal de la Tormach 15L Slant-PRO, de manera que una primera operació Facing en aquesta màquina es postprocessa.

## Paràmetres de tall per a fusta i plàstics

A la pestanya **Feeds** d'una operació, obriu **Cutting data** i seleccioneu **Workpiece material**. Les opcions inclouen **Softwood**, **Hardwood**, **MDF**, **Plywood**, **Acrylic (PMMA)** i **HDPE**. La llista també té el metall **Copper (C11000)**, amb les seves pròpies files de paràmetres de tall. Indiqueu també els camps **Tool material** i **Flutes** de l'eina. El suggeriment mostra la velocitat de tall, l'avanç per dent, les rpm del capçal i l'avanç. **Apply suggestion** escriu els valors del capçal i de l'avanç com un únic canvi que es pot desfer; primer apliqueu o revertiu qualsevol altra edició de la pàgina de l'operació.

Per exemple, per a una caixera en contraplacat amb una fresa cilíndrica de metall dur, seleccioneu Plywood, Carbide i el nombre real de llavis de l'eina de tall. Llegiu les rpm i l'avanç suggerits i les notes sobre límits de la màquina abans d'aplicar-los. Les taules de materials per a fresadores router fan servir el diàmetre de l'eina de tall per triar l'avanç per dent. Un límit del capçal canvia les rpm suggerides i torna a calcular l'avanç a aquestes rpm per mantenir l'avanç per dent; la lectura indica quan ho fa. Són suggeriments inicials: comproveu-los amb les especificacions de l'eina de tall i de la màquina.

Si falta el material, el material de l'eina o el nombre de llavis, es mostra **No suggestion** amb el motiu. Proporcioneu la dada indicada; CamCraft no l'endevina. El grup **Cutting data** de l'editor d'eines també té **Add material row** per desar les vostres pròpies rpm i avanç per a cada material. **Apply** desa aquestes files. Un material repetit, o unes rpm o un avanç no positius, es rebutgen amb un missatge que indica el nom de l'eina. Les files i el material triat acompanyen el projecte.

## Receptes

A la finestra Tool library, la secció **Cutting data** d'una eina oberta conté una recepta per a cada material de treball. Una recepta és la velocitat de gir del capçal i l'avanç de l'eina per a aquell material. La secció ho explica a la part superior. La fila del material de la peça en brut té una estrella. Cada fila mostra també la velocitat de tall i l'avanç per dent que resulten de la seva velocitat de gir i del seu avanç.

- **Add material…** afegeix una fila per a un material per al qual l'eina no en té cap.
- **Suggest feeds and speeds** omple una fila a partir de les taules de paràmetres de tall.
- **Copy recipes from tool…** copia les files d'una altra eina.

Trieu **Apply** per conservar les files. Comproveu cada valor suggerit amb les especificacions de l'eina de tall i de la màquina.

<a id="holders-and-profiles"></a>

## Portaeines i perfils

Una eina de fresatge sense un cos personalitzat fa servir el cilindre del portaeines definit pel seu diàmetre i la seva longitud. La pestanya **Profile** de l'editor ofereix **Draw holder** i **Draw cutter**. Un perfil de portaeines personalitzat és una taula de posicions axials, radis i radis d'arc opcionals. Trieu **Apply profile** per desar-lo. **Draw cutter** edita el contorn de l'eina de tall, el coll i el mànec; trieu **Apply cutter** per desar aquest contorn.

La **Holder library**, a sota del perfil del portaeines, ofereix portaeines integrats BT30, BT40, CAT40, Tormach TTS i de mànec cilíndric. Seleccioneu **Library holder**, definiu la longitud de referència i el sortint, i trieu **Apply holder**. La longitud de referència va des de la línia de referència del capçal fins a la punta del portaeines. El sortint va des de la punta de l'eina fins a la punta del portaeines. El selector comprova que hi hagi ajust entre el mànec de l'eina i el sistema de subjecció seleccionat. L'eina desa el portaeines aplicat pel seu nom a la biblioteca, i Properties mostra el diàmetre i la longitud del portaeines d'aquella entrada. La taula del perfil en mostra el contorn. Si editeu un punt i trieu **Apply profile**, el portaeines passa a ser un perfil personalitzat.

El portaeines de la biblioteca és una referència: el nom de l'entrada, la longitud de referència i el sortint acompanyen l'eina. Per tant, una entrada corregida de la biblioteca arriba a les eines que l'anomenen. Una entrada desconeguda o un ajust no vàlid es rebutgen amb un missatge que els anomena; CamCraft no hi posa un altre portaeines en el seu lloc. Aplicar un contorn sense canvis conserva la referència. Editar un punt el converteix en personalitzat.

**Canvi de fitxer incompatible:** les referències a portaeines requereixen la versió 70 o posterior del format de projecte, i la versió 4 o posterior de `.camtools`. Les compilacions antigues que només admeten la versió 69 de projecte o la versió 3 de biblioteca d'eines rebutgen aquests fitxers més nous. Una còpia dibuixada antiga es carrega com a perfil personalitzat amb el mateix contorn. Un cilindre de portaeines antic conserva les seves pròpies cotes; cap dels dos no es converteix silenciosament en una referència a la biblioteca.

La biblioteca de portaeines ara té més cons i portaeines:

- Portaeines HSK-A63, HSK-F63, HSK-E40, HSK-E32, HSK-A100, HSK-A80, HSK-A125, HSK-A50, HSK-A40, HSK-E25, SK30, SK40 i ISO30 per a router, cadascun amb portaeines de pinça ER i portaeines Weldon de fixació lateral. Cada con HSK és també un muntatge de capçal que un fitxer de descripció de la màquina pot anomenar.
- Portaeines BT50 i CAT50 amb puntes ER i Weldon.
- Portaeines SK50 (ER16 a ER50, Weldon) i portabroques de pinça ER50 per als cons BT40, CAT40, SK40, BT50, CAT50 i SK50.
- Portabroques d'ajust per contracció DIN 69882-8 en tots els cons excepte TTS, HSK-A125 i HSK-E25. El selector els agrupa en una sola entrada "<taper> Shrink", per exemple "HSK-A100 Shrink".
- Portabroques hidràulics d'expansió en HSK-A63, amb forats de subjecció de 6 a 32 mm. El selector mostra una sola fila, "HSK-A63 Hydraulic". El cos es dibuixa com un únic cilindre recte més ample que el portabroques real, de manera que la comprovació erra pel costat segur.
- Pinces ER integrades d'ER11 a ER40. Un portabroques ER integrat, una pinça i una eina sòlida integrada formen una pila d'eina.

La pestanya **Holders** de la finestra Tool library obre la pàgina **Holders**. El seu quadre de cerca, **Search taper, clamp, size or name**, cerca en el con, el tipus de subjecció, una mida i el nom. Els portaeines de la biblioteca estan en una secció plegable per a cada con; els vostres portaeines són en una llista pròpia. Feu clic en un portaeines, o premeu Enter o Space a la fila que té el focus, per veure'n les dades i les eines que l'utilitzen. Un portaeines integrat no es pot editar. Trieu **Copy as user holder** per crear un portaeines que pugueu editar. Un portaeines d'usuari s'obre en un formulari: con, tipus de subjecció, rang de subjecció, longitud de referència i diàmetres. Un dibuix mostra la punta del capçal i el rang de mànecs. **Apply** actualitza totes les eines que utilitzen el portaeines en un sol pas de desfer. CamCraft rebutja una edició que trenqui l'ajust d'una eina, i indica el nom de l'eina.

Al formulari, **Body diameter** és l'acer més ample del cos per sota de la pestanya. Només un portaeines d'ajust per contracció l'edita: un cos ER o Weldon és tan ample com la seva punta, de manera que allà cal editar **Nose diameter**. **Largest diameter** és només de lectura i mostra el valor del dibuix: la pestanya o el cos, el que sigui més ample. Un portaeines d'ajust per contracció amb el cos cobert per la pestanya no es pot tornar a llegir amb un cos més petit que el seu acer: el formulari i l'eina MCP `edit_user_holder` el rebutgen indicant-ne el nom, o bé el portaeines s'obre a l'editor de components.

**Export…** escriu els portaeines d'usuari del document en un fitxer de portaeines (`.camcomponents`). **Import…** llegeix un fitxer d'aquest tipus i n'afegeix els portaeines com a portaeines d'usuari del document, en un sol pas de desfer. Les eines MCP `export_holders` i `import_holders` fan el mateix.

El formulari d'un portaeines d'usuari també permet editar el contorn punt per punt. **Edit outline…** obre la graella **Outline points**: una fila per a cada punt, amb el seu **Height** i **Radius** en mm, i una paperera per eliminar-lo. **Add point** afegeix una fila, i **Cancel outline** descarta l'edició. Cada cel·la admet una longitud de 0 a 1000 mm; un valor que no sigui una longitud, o que estigui fora d'aquest rang, es rebutja amb el nom de la cel·la (per exemple "Point 3 radius must be from 0 to 1000 mm") i no canvia res. Els dos punts sobre l'eix, i qualsevol punt que en eliminar-se en deixaria menys de tres, no tenen paperera. **Apply outline** també accepta un valor que encara estigueu escrivint; és un sol pas de desfer i actualitza totes les eines que utilitzen el portaeines. **Import model (STEP)…** pren el contorn d'un fitxer `.step` o `.stp`. Per a un portaeines que subjecta (una pinça ER, un forat Weldon o un forat d'ajust per contracció), el contorn ha de cobrir el portaeines des de la cara de la punta fins a la línia de referència, i en tot aquest tram el seu radi ha de ser més gran que el radi del mànec més gran que subjecta el portaeines. Un contorn o un cos STEP que quedi dins del forat de subjecció es rebutja indicant-ne el nom, amb l'altura i el radi, i no s'aplica res. Tots dos botons estan desactivats mentre els camps tenen canvis sense aplicar.

Comproveu les cotes amb el muntatge real. Una entrada de la biblioteca no mesura el portaeines instal·lat a la vostra màquina.

<a id="imported-and-modular-tool-bodies"></a>

## Cossos d'eina importats i modulars

Afegiu l'eina abans d'importar un cos. A **Body**, trieu **Import body…** i seleccioneu un model STEP, STL o OBJ d'un portaeines o d'un conjunt. Per a una eina de capçal, definiu **Tool axis (model direction, tip to spindle)** i **Tip offset (model origin above the tip)**. **Pick tip** i **Pick axis** poden situar-los des de la previsualització. Trieu **Apply body** per desar la col·locació. L'òrbita, el zoom i les seleccions canvien la previsualització fins que s'aplica.

Un portaeines de tornejat utilitza les direccions radial i del capçal i un punt de punta en el sistema de referència de tornejat. Una barra de mandrinar pot triar el sistema de referència del seu cos. Comproveu la previsualització i qualsevol ajust de la zona de la plaqueta abans d'aplicar el cos.

Un cos importat pot contenir diverses peces modulars. La secció **Assembly** llista cada peça i els seus sistemes de coordenades amb nom. Trieu **Attach piece…** per afegir un adaptador o una unitat de subjecció en STEP, STL o OBJ. Els camps **Target CSYS** i **Piece CSYS** en blanc demanen una relació de posició automàtica entre una parella única `MCS` i `CSW` d'ISO 13399. Per resoldre una relació de posició ambigua, trieu **Target piece** i introduïu els noms dels dos sistemes de coordenades. La llista de peces utilitza índexs que comencen en zero. **Remove** elimina una peça com un canvi que es pot desfer; no pot eliminar l'última peça.

STL i OBJ no contenen sistemes de coordenades STEP amb nom. Si el muntatge automàtic no té sistemes de referència adequats, utilitzeu models STEP adequats amb noms o les opcions de col·locació explícites disponibles a través de [MCP](@/guide/automate/mcp.md). CamCraft rebutja les relacions de posició que falten o que són ambigües en lloc d'endevinar-les. El cos combinat es desa amb el projecte i la biblioteca d'eines.

**Clear body** elimina un cos aplicat. Aleshores, una eina de fresatge torna al cilindre del seu portaeines. Una eina de tornejat sense cos no té cap portaeines que s'avaluï. Llegiu els avisos de l'operació i els [rebuigs](@/guide/reference/refusals.md).

<a id="tool-components-and-stacks"></a>

## Components i piles d'eina

Una eina es pot construir a partir de components: per exemple un portaeines, una pinça i un cos de tall, o un portaeines de torn i una plaqueta. La llista de components que construeix una eina és la seva pila de components. El document conté una taula de components compartits. Una edició d'un component actualitza totes les eines que l'utilitzen en un sol pas de desfer, i les operacions d'aquestes eines passen a Stale. CamCraft rebutja, indicant-ne el nom, la supressió d'un component que utilitza una eina, i una pila amb components que no s'ajusten.

CamCraft llegeix els codis de plaqueta ISO 1832 i els codis de portaeines ISO 5608. Comprova que una plaqueta s'ajusti a l'allotjament d'un portaeines i que un mànec s'ajusti a un acoblament. Cada incompatibilitat té un motiu amb nom.

A la finestra Tool library:

- La pestanya **Tool** mostra el **Component stack** de l'eina. **Apply stack** l'aplica com un sol pas de desfer. **Detach to standalone tool** conserva l'eina sense els seus enllaços als components.
- La pila mostra la longitud de referència, el diàmetre de tall i el radi de cantonada de tota la pila. **Swap** substitueix una peça per una altra que s'ajusta, en un sol pas de desfer.
- La font **My library** mostra la vostra biblioteca de components i la taula de components del document. **Show compatible parts** mostra només les peces que s'ajusten a la peça seleccionada.
- L'editor de components edita el nom, el codi de plaqueta i la longitud de referència del portaeines. El seu **Apply** actualitza totes les eines construïdes a partir del component, en un sol pas de desfer.

Les freses de refrontat i les freses cilíndriques indexables amb diversos allotjaments prenen tot el registre d'eina dels components del document: llavis, longitud de la part tallant, tall al centre, material de l'eina i files de dades de tall. Una edició de la plaqueta compartida actualitza totes aquestes eines.

Una barra de mandrinar en un casquet VDI amb un forat rodó o Weldon també construeix una eina de tornejat. La pila se situa a l'estació axial, l'orientació es dedueix de la mà de l'allotjament i de la plaqueta, i la barra recolza al topall del forat que indica el casquet, o bé queda a la volada indicada. La volada és el valor **Stick-out** de la fila de la barra: la distància des de la cara de la punta del forat fins al punt de tall. També funciona en un forat passant sense topall; en aquest cas, un topall indicat només limita fins on pot entrar la barra. Una volada indicada té prioritat sobre el topall del forat, i un adaptador en un forat també en pot indicar una. Els valors de la pila mostren la volada i la seva relació amb el diàmetre de la barra. Les bandes de separació es llegeixen en els cossos de tota la pila, casquet i barra junts, amb la barra a la volada indicada. Una volada que sigui 0 o menys, que no deixi mànec dins del forat o que empenyi el mànec més enllà del topall del forat es rebutja indicant-ne el nom. Un forat que no segueix l'eix del casquet, un bloc VDI i una pila en què un component té un cos de torn i un altre no en té cap es rebutgen indicant-ne el nom; consulteu [Llegir un rebuig](@/guide/reference/refusals.md).

CamCraft també avisa, sense bloquejar res, quan una barra o un adaptador en un forat rodó o Weldon sobresurt més de 4 x el diàmetre del seu mànec (D), o quan hi ha menys de 3 x D del seu mànec subjectats al forat. Aquests són els límits recomanats que CamCraft indica per a una barra de mandrinar d'acer. La pila mostra l'avís (per exemple "overhang 4.6 x D exceeds 4 x D"), i la resposta de l'MCP `get_tool_assembly` dona una llista `warnings` en aquell allotjament. Un mànec sense diàmetre conegut no rep cap avís. Comproveu els límits del fabricant real de la vostra barra.

Una eina de tornejat es pot construir a partir d'un portaeines de torn o una barra de mandrinar i una plaqueta. La **Component stack** ofereix els portaeines de torn i les plaquetes que s'hi ajusten. Mostra el radi de la punta, l'orientació i el cercle inscrit. La pila dona la punta referida al centre del radi, l'orientació (d'1 a 8), el radi de la punta i un sol cos de seguretat per a tota la pila. Una edició de la plaqueta actualitza cada eina que la fa servir.

El projecte desa la seva taula de components i la pila de components de cada eina (versió 84 del fitxer de projecte). Els vostres propis components són a la biblioteca de components de l'usuari, `components.camcomponents`, al costat dels portaeines integrats i les eines inicials. **Save to My library** hi afegeix un component. Un canvi a la biblioteca només passa a un projecte quan trieu **Sync from library**, que és un sol pas de desfer. Obrir un projecte no aplica mai per si sol un canvi de la biblioteca.

La biblioteca de components també conserva, com a entrades opcionals, les característiques de l'eina de fresatge d'un component i les dades de treball d'una plaqueta. **Sync from library** copia al document els valors que indica l'entrada de la biblioteca, mitjançant la mateixa edició de component i en un sol pas de desfer amb les eines que en depenen. Una entrada antiga de la biblioteca que omet un camp conserva el valor del document. La biblioteca continua rebutjant un cos de torn i un registre de malla.

**My library** diu "My library is empty" i indica el camí on el primer desament crearà el fitxer, fins que aquest fitxer existeix. **Change location…** en aquella línia obre un selector de carpetes i mou **My library** a la carpeta que trieu; **Default location** la torna a la ubicació predeterminada. L'elecció es conserva després de reiniciar. CamCraft comprova primer la carpeta nova: un camí relatiu, una carpeta que no existeix o un fitxer de biblioteca que hi hagi i que no es pugui llegir es rebutgen amb "My library location not changed: ..." i es manté la ubicació antiga. Una carpeta nova sense fitxer de biblioteca rep una còpia de les vostres entrades; el fitxer antic no es toca.

**Body from file…** a l'editor de components defineix el cos d'un component a partir d'un fitxer STEP, STL o OBJ, en un sol pas de desfer en què cada eina construïda a partir del component es torna a derivar. Trieu el criteri de validació del cos: capçal (Spindle) o torn (Lathe). Un fitxer STEP aporta els seus propis sistemes de referència ISO 13399; per a un fitxer STL o OBJ, el grup **Mesh body** demana un nom, un origen, un eix Z i un eix X per a cada sistema de referència (**Add frame**, **Remove frame**). El grup mostra el nom del fitxer desat i els sistemes de referència com a text només de lectura. Un rebuig es mostra a la línia d'error de l'editor amb el prefix "mesh body not set:" (cos de malla no definit). Una edició manual del cos elimina el registre del fitxer. A la versió per a navegador el botó està desactivat, igual que **Attach piece…**.

Els agents fan servir les mateixes ordres mitjançant `list_tool_components` i les altres eines de l'[MCP](@/guide/automate/mcp.md).

## Receptes de la torxa de plasma

Una torxa de plasma pot tenir receptes de paràmetres de tall per a un material i un gruix de placa exacte. Una recepta desa l'avanç de tall, l'amplada del solc de tall i, opcionalment, dades de perforació i d'alçada. Els projectes, les biblioteques d'eines i les definicions d'eines de l'MCP conserven aquestes files. La pàgina de l'eina les conserva, però encara no les mostra com a files de material simples ni ofereix un editor de receptes.

La recepta desada encara no modifica l'operació ni el programa postprocessat. Consulteu [Receptes de torxa desades](@/guide/operations/operations-plasma.md#stored-torch-recipes) per veure els camps, la validació i els límits actuals.

## Importació i exportació

**Export library…** escriu totes les eines del document en un fitxer `.camtools`, en una taula d'eines `.csv` de Tormach PathPilot o en una biblioteca `.TCM` de Hurco WinMax (segons el filtre de desament o l'extensió triats). Si el nom de fitxer triat no té extensió, CamCraft hi afegeix `.camtools`. El format natiu és JSON amb `format: "camcraft-tools"`, un `version`, `units: "mm"` i una matriu `tools` de registres `{name, definition}`. En escriure, se selecciona la versió que requereixen les dades d'eina desades; una biblioteca amb referències a portaeines requereix com a mínim la versió 4. Una biblioteca amb una eina de tall a esquerres requereix la versió 7. La versió 8 inclou components d'eina i piles d'eina. La importació afegeix els components d'eina en el mateix pas de desfer i reutilitza un component amb el mateix contingut. Rebutja un component diferent amb el mateix id. Les longituds en `.camtools` continuen en mil·límetres fins i tot quan la pantalla fa servir polzades. Els números d'eina del control numèric pertanyen al document i no es desen a les definicions `.camtools`.

**Import library…** accepta fitxers `.camtools` o `.json` en aquest format natiu, taules d'eines de fresadora `.csv` de Tormach PathPilot i biblioteques d'eines `.TCM` de Hurco WinMax. També accepta una matriu JSON simple de registres `{name, definition}`, com ara les eines que llista l'MCP `get_job`. Una extensió `.json` per si sola no fa compatible la biblioteca d'un fabricant. Els formats de biblioteca de Fusion i HSMWorks no són compatibles.

Trieu el mode d'importació abans d'obrir el fitxer:

| Mode | Efecte |
| --- | --- |
| **Add (rename duplicates)** | Conserva les eines existents. Omet una eina idèntica. Canvia el nom d'una eina diferent amb un nom ja utilitzat a `Name (2)`, i després al següent sufix lliure. |
| **Update same-named** | Actualitza les eines amb noms coincidents al mateix lloc. En conserva els números del control numèric i les referències de les operacions. Afegeix els noms nous. |
| **Replace library** | Actualitza els noms coincidents i afegeix els noms nous. Elimina les eines del document que no són al fitxer, tret que una operació en faci servir alguna. |

**Import tool holders** (a **Settings > Tools and import**; el menú **Import…** hi té un enllaç) determina si els cossos importats acompanyen les eines. Està marcada per defecte i es recorda com a preferència de l'usuari. En el mode Add, si la desmarqueu s'afegeixen registres d'eina sense cossos. En el mode Update o Replace, si la desmarqueu es conserva el portaeines existent del document; un fitxer sense cos també conserva aquest portaeines. El portaeines conservat s'ha d'ajustar a l'eina entrant. Un canvi de cos importat pot fer que les operacions quedin obsoletes.

La mateixa secció de l'aplicació d'escriptori té una fila **cadmpeg program**: el camí complet del convertidor cadmpeg per a fitxers CAD natius. Deixeu-la buida per cercar al PATH. El camí ha de ser absolut; un camí rebutjat s'indica a la línia d'estat i no canvia res. Encara no es converteix cap format natiu mitjançant aquest convertidor.

El fitxer sencer i la importació prevista es comproven abans de fer cap canvi. Una importació és un sol pas de desfer. El resultat indica quines eines s'han afegit, reanomenat, omès, actualitzat, substituït o eliminat, i quins portaeines han arribat. Consulteu [CLI](@/guide/automate/cli.md) i [MCP](@/guide/automate/mcp.md) per a l'intercanvi sense interfície gràfica.

<a id="machine-tool-tables-tormach-pathpilot-and-hurco-winmax"></a>

## Taules d'eines de màquina (Tormach PathPilot i Hurco WinMax)

CamCraft importa i exporta taules d'eines del control numèric perquè els números d'eina i els diàmetres de la vostra tasca coincideixin amb la màquina o el simulador sense haver de tornar a escriure cada fila.

### Tormach PathPilot (.csv)

**Portar eines de PathPilot a CamCraft:**

1. Al control numèric PathPilot (o a PathPilot Hub), obriu la pestanya **Offsets** i trieu **Export**.
2. Escriviu un nom de fitxer i deseu el fitxer `.csv`. En una màquina, copieu el fitxer a una unitat USB des de la pestanya **File**.
3. A CamCraft, feu coincidir les unitats del document (**mm** o **Inches**) amb les unitats de la vostra màquina PathPilot (o indiqueu `"units"` a les crides MCP o de script).
4. Obriu **Tool library**, trieu un mode d'importació (feu servir **Replace library** si substituïu un conjunt d'eines existent que comparteix números `T`) i trieu **Import library…** per seleccionar el fitxer `.csv`.

CamCraft llegeix de cada fila emplenada el número d'eina (1–1000), el diàmetre, la descripció i les marques opcionals (radi de cantonada `R:`, longitud de la part tallant `loc:`, nombre de llavis `<n>FL`, material i número `[part]` de Tormach). Conserva la `Description` de PathPilot com a nom de l'eina i omet les posicions d'eina buides. Els valors `Z offset` de PathPilot són valors de farciment de la màquina i no es tracten com a voladís de l'eina; els valors `Max RPM` negatius (com ara `-2.0` en un palpador) són marcadors, no velocitats de gir del capçal. Abans de generar les trajectòries de l'eina, completeu a CamCraft els camps que falten, com ara els llavis, la longitud de la part tallant, les velocitats de gir i d'avanç i la geometria del portaeines.

**Enviar eines de CamCraft a PathPilot Hub o a la màquina:**

1. Assigneu a cada eina el número del control numèric que voleu enviar al postprocessador (`1`–`1000`). En postprocessar, CamCraft escriu aquests números d'eina del control com a `T<n>` (i els correctors de longitud `H<n>`).
2. A **Tool library**, trieu **Export library…** i deseu amb l'extensió `.csv` (amb les unitats del document que coincideixin amb la vostra màquina PathPilot o el perfil de Hub). CamCraft escriu la fila de capçalera obligatòria `Mill Tool Table` i les columnes `Tool number,Description,Z offset,Diameter,...` amb els correctors a zero.
3. A PathPilot o PathPilot Hub, obriu la pestanya **Offsets**, trieu **Import** i seleccioneu el fitxer `.csv` exportat perquè el simulador o la màquina tinguin els mateixos números d'eina i diàmetres que el vostre programa `.nc` postprocessat. Abans de tallar, preneu les longituds tocant amb l'eina o introduïu els correctors Z de les eines al control numèric.

### Hurco WinMax (.TCM)

**Import library…** també llegeix biblioteques d'eines XML `.TCM` de Hurco WinMax, i conserva els nombres d'eina, els noms, els diàmetres, el nombre de llavis, les longituds de la part tallant i de l'eina, els angles, els radis de punta, els passos de rosca, els noms dels fabricants i `AbsoluteGaugeLength` (com a longitud de referència del portaeines). Els codis `ToolType` de Hurco es fan correspondre estrictament amb les classes d'eina de CamCraft; qualsevol tipus d'eina de WinMax per al qual CamCraft no té cap classe equivalent (com ara les freses de xaveter, de cua d'oreneta, d'arrodoniment de cantonades o de refrontat posterior) es rebutja indicant-ne el nom, en lloc d'endevinar-lo.

**Export library…** amb l'extensió `.TCM` escriu XML en UTF-8 amb BOM i finals de línia CRLF que només conté els camps de geometria d'eina que són propis de CamCraft. L'estat del control numèric (`UsedTime`, `Flags`, `GeometryFlags` i els índexs de corrector del palpador) s'omet, de manera que la importació a WinMax no reinicia la vida de les eines ni les dades del palpador. L'acceptació dels fitxers `.TCM` parcials exportats en un control numèric WinMax 9.01 encara s'ha de verificar a la màquina.

El que el fitxer indica com a `AbsoluteGaugeLength` depèn del portaeines de l'eina:

| Portaeines | `AbsoluteGaugeLength` |
| --- | --- |
| Sense cos de portaeines | La longitud del portaeines de l'eina, tal com s'ha introduït a l'eina |
| Portaeines de la biblioteca (triat, o el predeterminat de la màquina) | La longitud de referència de la biblioteca |
| Cos de portaeines de torn (una barra de mandrinar) | La longitud del portaeines de l'eina, tal com s'ha introduït a l'eina |
| Perfil de portaeines dibuixat, cos de portaeines importat, pila de components | Cap fitxer: l'exportació rebutja l'eina |

Un portaeines dibuixat o importat, o una pila de components, no indica cap longitud de referència, i no se sap què fa un control WinMax amb una eina a la qual falta aquest element. L'exportació rebutja una eina així, n'indica el nom i no escriu cap fitxer. Exporteu-la a `.camtools`, que conserva el portaeines sencer.

L'exportació també rebutja una eina amb un diàmetre de portaeines que el fitxer no pot representar: la importació dona a una eina amb longitud de referència un portaeines d'un diàmetre del doble del diàmetre del mànec, com a mínim de 20 mm. Un portaeines més ample, com ara un portaeines de la biblioteca, es rebutja indicant-ne el nom; feu servir `.camtools` per conservar-lo.

## Numeració de les eines

**Tool number** estableix el número que té l'eina al control numèric de la màquina. Zero significa la posició de l'eina a la llista d'eines del document, començant per u. Un número explícit ha de ser entre 1 i 99999. Una màquina pot indicar un límit més petit del control numèric (`tooling.max_tool_number`, vegeu [Màquines](@/guide/check-and-post/machines.md)); tots els postprocessadors rebutgen un nombre d'eina que el superi. El nombre d'eina proporciona la paraula `T` postprocessada i el número de corrector de longitud quan el postprocessador en fa servir un. Les eines importades d'una taula `.csv` de PathPilot o `.TCM` de Hurco conserven els números d'eina del control numèric que consten al fitxer (`T<n>`), i la importació és un sol pas que es pot desfer.

Dues eines diferents no poden fer servir el mateix número explícit. Una comprovació posterior del postprocessador també detecta un conflicte entre un número explícit i un número automàtic segons la posició a la llista. La comprovació s'aplica a les eines utilitzades a cada màquina, incloses les eines utilitzades per diferents estacades en aquella màquina. Abans de postprocessar, assigneu números diferents que coincideixin amb la taula d'eines de la màquina real.

## Rebuigs habituals

| Missatge o condició | Acció |
| --- | --- |
| `the document has no tools to export` | Afegiu una eina abans d'exportar. |
| `not a tool library`, `not a PathPilot mill tool table`, `not a Hurco WinMax .TCM file`, versió no admesa o unitats no admeses | Feu servir un fitxer `.camtools` vàlid, un `.csv` de PathPilot o un `.TCM` de Hurco. Manteniu intacta la fila 1 de PathPilot. |
| Una eina apareix dues vegades, no té nom o té mides no vàlides | Corregiu el registre indicat. Les mides han de ser finites i vàlides per al tipus d'eina. |
| El tipus d'eina de Hurco no té cap classe d'eina a CamCraft | Elimineu o convertiu el tipus d'eina de Hurco no admès que s'indica (per exemple, fresa de xaveter, de cua d'oreneta o de refrontat posterior). |
| `tool number T<n> is already '<other>'s` | Feu servir el mode **Replace library** o primer torneu a numerar l'eina del document que entra en conflicte. |
| `nothing to import` | Totes les eines importades ja coincideixen amb el document. No cal cap canvi. |
| `replace would remove tool` | Conserveu aquesta eina a la biblioteca o assigneu una altra eina a l'operació indicada. |
| Un cos conservat o importat no encaixa | Corregiu les cotes o la col·locació de l'eina i del cos. La importació no aplica res. |
| Falta una relació de posició o és ambigua | Proporcioneu els sistemes de referència necessaris i seleccioneu els sistemes de coordenades de destinació i de la peça que s'indiquen. |
| `operation <operation>: is a left-hand tap, but this post script does not declare leftHandTapping ...` | Feu servir el postprocessador Haas, que escriu un mascle de roscar a esquerres com a G74. En qualsevol altre postprocessador, feu servir un mascle a dretes o feu la rosca d'una altra manera. |
| `would both post as T` | Doneu números de control numèric diferents a les dues eines indicades. |

Aquestes comprovacions no substitueixen el mesurament, una taula d'eines de la màquina correcta ni [la prova del programa](@/guide/fundamentals/proving-out.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Ftools.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Ftools.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
