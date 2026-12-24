+++
title = "Primera execució"
description = "La finestra, la cinta d'opcions i una primera trajectòria de l'eina."
weight = 2
aliases = ["guide/first-run/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-run.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

## Proveu-lo primer al navegador

Quan la versió publicada d'aquest lloc té una versió per a navegador, [CamCraft al navegador](@/app.md) l'obre sense haver d'instal·lar res (cal un navegador amb WebGL2: un Chrome, Firefox, Edge o Safari actual), de manera que podeu explorar la finestra que es descriu més avall; si no en té, aquella pàgina ho indica, i la pàgina principal diu quin dels dos casos és. La versió per a navegador obre un model o un projecte amb el selector de fitxers del navegador. Save i Save As baixen el projecte. Post baixa el programa quan Output està configurat per generar un únic programa combinat; l'opció d'un fitxer per a cada operació es rebutja. El full de fase, la llista d'eines, l'STL del material en brut mecanitzat i l'exportació de la biblioteca d'eines també es baixen com a fitxers. Les ordres de fitxer que necessiten una carpeta o un selector que el navegador encara no té (fitxers recents, fitxers de tema, fitxers d'utillatges i la biblioteca d'utillatges, i unes quantes exportacions, com ara el fitxer d'inspecció Agie, el DXF de perfil i els fitxers de portaeines) apareixen en gris, o bé es rebutgen amb el motiu a la línia d'estat. Per a la feina real, instal·leu una [versió d'escriptori](@/guide/getting-started/install.md).

## La finestra

Les dreceres d'aquesta pàgina s'escriuen amb Ctrl. A macOS, premeu Cmd en el seu lloc (Cmd+N, Cmd+O, etc.): allà CamCraft les assigna a la tecla Command.

- **La barra de l'aplicació** és la franja fosca de la part superior de tot. A l'esquerra hi ha el nom CamCraft i els menús **File**, **Edit**, **View**, **Operations**, **Window** i **Help**; després, les accions ràpides **Save**, **Undo** i **Redo**, el botó **Home** (la pàgina d'inici, més avall) i una pestanya per al document obert amb un botó de tancar. A la dreta hi ha **Donate**, **Feedback**, **Help** i **Settings**. Cada menú es construeix a partir de la mateixa taula d'ordres que la cinta d'opcions, de manera que una ordre només és en un menú, i una fila que obre un quadre de diàleg acaba amb "…". **Operations** llista Setups, Stock i Origin, un submenú per a cada secció d'operacions, Generate, i Simulate, Paths i Deviate. **View** té el submenú **Panels** (mostrar o amagar els plafons del navegador, de propietats, de màquines i d'AI Chat, configuracions de plafons, restablir la disposició) i el submenú **Theme** (els temes, **Browse…** i els modes de visió del color). Quan la finestra és massa estreta, els menús que no hi caben passen darrere d'un menú **More**.
- **La cinta d'opcions** és una targeta situada sota la barra de l'aplicació. Les seves pestanyes segueixen l'ordre de la feina: **Setup**, una pestanya per a cada secció d'operacions que la màquina pot executar, **Simulate** i **Post**. Una màquina de fresatge té Setup, 2D, 3D, Drill, Multi-axis, Simulate i Post; un torn té Setup, Drill, Turn, Simulate i Post. En obrir una operació se selecciona la pestanya de la seva secció. Cada grup té el nom sota els seus botons (a la pestanya Setup: File, Setup, Edit i View; a una pestanya de secció: Create, Toolpath, Inspect i Output; a Simulate: Playback, Stock i View; a Post: Output i File). Feu clic al nom d'un grup per obrir un menú amb totes les ordres del grup. En una finestra d'almenys 800 punts d'alçada, els botons porten etiquetes; en una finestra més baixa, la fila només mostra icones, i l'indicador de funció de cada botó n'indica l'ordre. En una finestra estreta, els botons s'estrenyen, després un grup es plega en un sol botó i després passa al menú **»** del final de la fila; no es perd cap ordre. Les tecles Left i Right permeten moure's entre les pestanyes.
  - **Setup:** el grup File té {{ <icon name="file-plus" /> }} **New** (Ctrl+N), {{ <icon name="folder-open" /> }} **Model** (importar un model, Ctrl+I), {{ <icon name="file-import" /> }} **Open** (un projecte, Ctrl+O), {{ <icon name="device-floppy" /> }} **Save** (Ctrl+S) i **Save As** (Ctrl+Shift+S). El grup Setup té {{ <icon name="tree-setup" /> }} **Setups**, {{ <icon name="tree-stock" /> }} **Stock**, {{ <icon name="tree-wcs" /> }} **Origin** (el decalatge d'origen) i {{ <icon name="tools" /> }} **Tools**. El grup Edit té **Undo** (Ctrl+Z) i **Redo** (Ctrl+Y). El grup View té **Panels** i **Theme**. **Panels** mostra o amaga Browser, Properties, Machines i AI Chat. **Panel setups...** desa disposicions de plafons; **Reset layout** restaura la disposició per defecte.
  - **El mode de màquina** (fresatge, tornejat, fresatge-tornejat) és un botó a l'esquerra de la fila de pestanyes. Feu-hi clic i després en una fila per canviar l'espai de treball.
  - **Les pestanyes d'operacions** depenen del mode de màquina. El fresatge té **2D**, **3D**, **Drill** i **Multi-axis**; un torn té **Turn**. El grup Create llista les operacions. Feu clic amb el botó dret en una operació per fixar-la (fins a quatre de fixades). El grup Toolpath té {{ <icon name="act-generate" /> }} **Generate** (Ctrl+G) i **Delete**. Inspect té {{ <icon name="act-show-paths" /> }} **Paths**, {{ <icon name="act-simulate" /> }} **Simulate** (Ctrl+M) i {{ <icon name="act-frame-all" /> }} **Frame** (F). Output té **Post** (Ctrl+P).
  - La pestanya d'una secció mostra les seves operacions en una fila. Si la pestanya és massa estreta, les últimes es pleguen darrere d'una entrada **More** que les llista totes. Una operació en gris n'explica el motiu a l'indicador de funció.
  - **Simulate:** reproduïu la trajectòria de l'eina amb **Simulate**, compareu el material en brut mecanitzat amb **Deviate**, mostreu **Paths** o enquadreu l'escena amb **Frame**.
  - **Post:** {{ <icon name="act-post" /> }} **Post** escriu el programa; **Save** i **Save As** desen el projecte.
  - **Search commands** és el camp de l'extrem dret de la fila de pestanyes. Premeu **S** (quan cap camp de text no té el focus del teclat) o feu-hi clic, escriviu un fragment d'un nom, d'una pestanya, d'un grup o d'un camí de menú, i premeu Enter o feu clic en una fila per executar l'ordre, sigui quina sigui la pestanya on és. Una ordre que ara no es pot executar apareix a la llista en gris.
  - **Fold** plega la cinta d'opcions fins a la fila de pestanyes, de manera que la vista guanya l'espai de la fila d'ordres; **Open** la torna a mostrar. CamCraft conserva l'elecció per a la propera vegada que s'iniciï.
- **El navegador** llista el document: {{ <icon name="tree-part" /> }} models, {{ <icon name="tree-setup" /> }} estacades amb el seu {{ <icon name="tree-stock" /> }} material en brut, {{ <icon name="tree-machine" /> }} màquina, {{ <icon name="act-post" /> }} postprocessador, {{ <icon name="tree-fixture" /> }} utillatges i {{ <icon name="tools" /> }} eines, i les {{ <icon name="tree-op-group" /> }} operacions.
  - Cada fila d'operació té una paraula d'estat: **current**, **never** (encara no s'ha generat), **stale**, **review**, **refused** (el postprocessador la rebutja) o **blocked**. Una fila sense incidències o amb avisos mostra la seva paraula al final de la fila; una fila stale o review, o una amb avisos, porta també una marca d'avís. Una fila refused o blocked, o una en què la generació ha fallat, porta una marca d'error i un botó "Show ... in Issues" (amb el nom de l'operació) en lloc de la paraula. El botó obre la targeta Issues a la seva fila, on s'explica el motiu. El text que apareix en passar-hi el cursor comença amb la paraula d'estat i el tipus d'operació, i conté els avisos de la fila.
  - Les files es pleguen amb les seves fletxes, i l'ull d'una fila l'amaga o la mostra. El botó d'opció d'una fila d'estacada la converteix en l'estacada activa. Arrossegueu una operació per canviar l'ordre del programa: si la deixeu anar sobre el 30 per cent superior d'una fila, es col·loca abans d'aquella fila, i si la deixeu anar sobre la resta, es col·loca després.
  - El teclat funciona a l'arbre: les tecles de fletxa recorren les files, Left i Right pleguen i despleguen, Enter obre una fila com ho fa un clic, i F2 canvia el nom d'un grup de models.
  - Les eines del document corresponen a la finestra **Tool library** (la cel·la Tools de la cinta, o el menú View d'aquest navegador): mostra totes les eines i permet obrir-ne, editar-ne i suprimir-ne una. Sota una estacada, **Tools in this setup** mostra les eines que fan servir les operacions de l'estacada, amb els seus nombres d'eina.
  - La fila Machine mostra **not set** amb una marca d'avís quan l'estacada no té cap màquina; un clic obre la pàgina de la màquina.
  - Mentre el programa no té cap operació, una indicació al peu del navegador diu "Setup first: machine, stock and work zero, then the operations in program order." (Primer l'estacada: màquina, material en brut i zero peça; després, les operacions en l'ordre del programa.)
  - El mateix estat, el nombre d'avisos i el nombre de rebuigs del postprocessador es mostren a la banda Properties, a les píndoles, a la fila del navegador i a la línia d'estat. Una operació que el postprocessador rebutja no mostra mai "OK" ni "up to date" (al dia).
- **El panell de propietats** mostra la pàgina d'allò que hàgiu seleccionat. Per a una eina, mostra la configuració d'aquella eina; la biblioteca d'eines s'explora a la finestra separada **Tool library** (vegeu [Eines](@/guide/set-up/tools.md)).
- **La finestra gràfica** mostra el model, el material en brut, les trajectòries de l'eina i la simulació. És l'espai que deixen lliure les targetes del navegador i de propietats, i es dibuixa per sota d'elles. No té cap barra de pestanyes.
- **Els missatges** es mostren com a petits avisos a la part inferior dreta de la finestra gràfica. Un missatge ordinari desapareix al cap d'uns segons; un rebuig o un avís es manté fins que el tanqueu. Un rebuig del postprocessador i una importació fallida també es conserven a la targeta **Issues**.
- **La franja d'estat** de la part inferior mostra tres indicadors a la dreta: les **unitats**, el **decalatge d'origen** que fa servir el postprocessador de l'estacada (per exemple G54, o `preset 1` en un postprocessador Heidenhain) i el **postprocessador**. Passeu el punter per sobre d'un indicador per llegir què és. La franja no mostra cap recompte d'operacions. **Regenerate all stale** s'executa en segon pla amb una targeta de progrés i **Cancel**, i la finestra es pot continuar fent servir.

### Targetes, plecs i píndoles

El navegador, el panell de propietats i els altres panells són targetes amb les cantonades arrodonides, una petita separació entre elles i una ombra suau. L'espai de treball funciona sobre l'amfitrió de panells de SolidCraft: podeu obrir, tancar, plegar, redimensionar, apilar i deixar flotant una targeta, i desar la disposició com a configuració de panells (**View > Panels**). Les configuracions de panells desades amb una versió anterior es converteixen en carregar-se. Una configuració que no es pot convertir es rebutja, indicant-ne el nom, i es manté la disposició per defecte; la càrrega no reescriu mai el fitxer desat, de manera que una versió anterior encara el pot llegir.

Plegueu una targeta lateral i es queda al seu lloc com a franja de capçalera: la nansa, el títol amb el seu estat en forma de text i una fletxa per desplegar, a la part superior de la seva columna i amb l'amplada de la targeta oberta. La resta de la columna passa a la vista. Un clic a la fletxa torna a obrir la targeta al mateix lloc i amb la mateixa mida. Un clic o un arrossegament sobre una franja plegada no selecciona ni fa orbitar res a la vista. Un plec és un estat de la vista: no és una ordre i no afegeix res a Undo.

### A la finestra gràfica

- **La píndola Display**, a la part inferior central, és la barra d'eines de la finestra gràfica. Conté **Display** i, per defecte, els controls de vista: les vistes frontal, superior, dreta i isomètrica, orbitar, desplaçar, zoom i ajustar-ho tot. Les trajectòries de l'eina i l'interruptor de filferro no són a la barra per defecte. Mostreu les trajectòries de l'eina amb **Paths** al grup Inspect de la cinta, i trieu l'aspecte de filferro al menú Display, sota **Display mode**. Podeu tornar a posar tots dos botons a la barra. Feu clic amb el botó dret a la barra d'eines, o obriu **Settings > Viewport toolbar**, per afegir un botó (altres vistes, projecció, trajectòries de l'eina, filferro, Generate, Simulate, Post), treure'n un, moure'n un a l'esquerra o a la dreta, o restaurar els botons per defecte. La barra admet fins a 12 botons. L'elecció es desa per a vosaltres, no al projecte. Les altres eines (Move, Rotate, selecció a través, Orbit, Pan, Zoom, eixos globals, projecció) són al menú Display, al grup **Tools** de la part superior. En una vista estreta, la píndola es redueix només al botó Display, i el seu menú mostra els botons de la barra d'eines en forma de files. Es manté visible fins a una vista de 128 punts d'amplada i 260 punts d'alçada; per sota d'aquesta mida, la vista no mostra ni la píndola ni la brúixola de vista.
- **Measure features** (una fila del grup **Look at** del menú Display, la tecla **I**, o **Measure** a Search commands) obre el panell **Measure**. La fila està marcada mentre l'eina està activada; trieu-la o premeu **I** una altra vegada per tancar l'eina. Feu clic a una cara, una aresta o un punt d'una peça, d'un utillatge o del material en brut: una selecció llegeix el seu element (l'altura, l'àrea i la normal d'una cara, el diàmetre i la profunditat d'un forat, la longitud d'una aresta, les X Y Z d'un punt), i una segona selecció hi afegeix dX, dY, dZ, la distància en línia recta i, per a dues cares planes paral·leles, la separació entre elles. Les lectures són en el WCS de l'estacada activa (per defecte) o en World, i indiquen el grau d'exactitud de la malla del model. Mesurar no canvia res i no afegeix cap pas de desfer. A través de MCP, `measure` dona les mateixes lectures.
- **La línia d'ajuda** de sota la píndola indica l'entrada activa. En repòs, mostra les accions del ratolí. Un gest en pantalla tàctil mostra el toc, l'òrbita amb un dit, el desplaçament amb dos dits i el zoom de pessic. Un gest en un touchpad de precisió mostra el desplaçament i el zoom de pessic. La línia també indica el mode de càmera mentre dura un arrossegament.
- **La llegenda d'altures**, a la part superior esquerra, mostra les altures de l'operació oberta, cadascuna amb el seu color i valor. Una altura Z es mostra a la vista com un pla. En una operació rotativa, una altura que és un radi es mostra com un cilindre translúcid al voltant de l'eix de rotació, i el seu valor comença amb "R".
- **La llegenda Move types**, a la part superior esquerra, mostra els tipus de moviment de les trajectòries de l'eina que es veuen a la vista (Feed (avanç), Plunge (penetració), Rapid (avanç ràpid)), cadascun amb el color de la seva trajectòria. Apareix quan es mostren les trajectòries, i a la pestanya Simulate. Cedeix el lloc a la llegenda d'altures mentre el grup Heights d'una operació és obert, de manera que les dues targetes no apareixen mai juntes.
- **Les fletxes de direcció** d'una trajectòria són petites fletxes plenes en un segon color (verd blavós a la finestra gràfica fosca). La seva mida es manté aproximadament igual a tots els nivells de zoom, i una trajectòria llarga té una sola fletxa per a un tram llarg d'avanç.
- **La brúixola de vista**, a la part superior dreta de la vista, té sis puntes d'eix. Feu clic en una punta per mirar al llarg d'aquell eix; torneu-hi a fer clic per mirar des del costat oposat. **Home** enquadra tota l'escena, i un arrossegament sobre la brúixola fa orbitar la vista. La vista isomètrica és el botó **Iso** de la barra d'eines. Un rètol sota la brúixola indica el decalatge d'origen actiu i la vista.
- **La vista per defecte** mira des del costat de l'operari, des de davant i des de dalt (+X, -Y, +Z).
- La pàgina **WCS** explica, al text emergent d'un botó de quart de volta atenuat, per què està atenuat. Les files Flip X, Flip Y i Flip Z semblen botons.

### Aspecte i contrast

La interfície fa servir la paleta de SolidCraft, les tipografies IBM Plex i la seva regla de contrast: el text principal té un contrast d'almenys 4.5:1 i les etiquetes secundàries d'almenys 3:1 en els temes integrats. La pestanya de l'operació oberta i els botons principals habilitats fan servir un farciment d'accent més fosc perquè les seves etiquetes compleixin aquesta regla. La píndola **Donate** és un control normal de la barra d'aplicació, amb la tonalitat de la mateixa barra, de manera que **Generate** continua sent l'única acció principal. Els avisos, els errors i els missatges d'èxit conserven els seus propis colors. Les finestres, els diàlegs i els menús tenen una vora fina, cantonades més arrodonides i una ombra, i els controls de formulari (caselles de selecció, botons, llistes desplegables, camps numèrics) són els del kit; un camp numèric que abandoneu sense escriure-hi res conserva el seu valor exacte.

Passeu el punter per sobre de qualsevol botó de la cinta per llegir què fa. Una operació atenuada n'explica el motiu al seu text emergent, per exemple "No tool yet - add one (Setup > Tools)" (encara no hi ha cap eina: afegiu-ne una) o "No stock yet - set up stock first (Setup > Stock)" (encara no hi ha material en brut: definiu-lo primer).

Totes les dreceres de teclat i els gestos de ratolí, per a Windows, Linux i macOS, són a la pàgina [Teclat i ratolí](@/guide/getting-started/keyboard-and-mouse.md).

### La pàgina d'inici

Quan inicieu CamCraft sense indicar cap fitxer, torna a obrir el projecte que estava obert en l'última sortida correcta si **Reopen the last project at start** està activat (Settings > Appearance). En cas contrari, mostra la pàgina d'inici en lloc dels plafons. La pàgina llista els vostres projectes recents, primer els més nous. Feu clic en un projecte per obrir-lo. Un fitxer de projecte que ja no hi és apareix atenuat i marcat com a **(missing)**; passeu-hi el cursor per veure on era. La pàgina també té **Open project…**, **New project** i **Back to the project**.

El botó **Home** de la barra de l'aplicació torna a mostrar la pàgina en qualsevol moment. Premeu-lo de nou, o trieu **Back to the project**, per tornar al vostre document. La pàgina es tanca sola quan el document canvia, per exemple quan s'obre un projecte. Si teniu canvis sense desar, obrir un projecte des de la pàgina demana primer confirmació, com qualsevol obertura de projecte. La cinta mostra el número de versió quan hi ha espai.

### Obrir un projecte d'exemple

Un paquet de versió inclou projectes d'exemple en una carpeta `examples` al costat del programa. Trieu {{ <icon name="file-import" /> }} **Open** al grup File de la pestanya **Setup**, després **Open example**, i seleccioneu un projecte. La llista mostra els fitxers de projecte (`.cc` i `.camproj`) d'aquella carpeta ordenats per nom. Si la carpeta no en conté cap, l'entrada diu **No example projects**. L'entrada no hi és quan falta la carpeta ni a la compilació per al navegador. Si teniu canvis sense desar, obrir un exemple demana primer confirmació, com qualsevol obertura de projecte.

### Obrir un fitxer des de la línia d'ordres

L'executable d'escriptori accepta un fitxer a la línia d'ordres:

```sh
camcraft-ui part.step
camcraft-ui job.cc
```

Un fitxer de model s'importa; un fitxer de projecte s'obre. La ruta pot anar acompanyada d'opcions. Un fitxer il·legible, una extensió desconeguda o diverses rutes de fitxer produeixen un missatge d'estat `open refused` i deixen un projecte buit. Consulteu [Línia d'ordres](@/guide/automate/cli.md#open-a-file-in-the-window) per veure les extensions admeses i la diferència respecte de l'eina sense interfície gràfica. Una obertura sense interfície gràfica d'un projecte amb un fitxer de model enllaçat que ha canviat des de l'últim desament obre igualment el projecte: el fitxer modificat es torna a importar, i l'obertura no compta com a fallida.

### Què veieu després d'obrir un document

En obrir un document, la càmera enquadra la peça oberta i el material en brut, de manera que l'òrbita gira al voltant de la peça i no al voltant de l'objectiu de la vista anterior. Premeu F per tornar a enquadrar en qualsevol moment. En un torn, l'àrea de visualització col·loca l'eix del capçal d'esquerra a dreta amb el carro transversal cap amunt (una màquina de tornejat i fresat (mill-turn), que és un torn amb eines motoritzades, manté la vista de fresatge). Això només canvia la vista, no el decalatge d'origen ni el programa postprocessat.

### Avisos d'actualització

L'aplicació d'escriptori consulta GitHub Releases en iniciar-se, com a màxim una vegada cada 24 hores. Quan troba una versió més nova, apareix **Update available: vX.Y.Z** a la cinta. Seleccioneu-lo per obrir les notes de la versió al navegador. Per desactivar les comprovacions a l'inici, desmarqueu **Check for updates** a **Settings**.

### Quant a

**Settings** té una secció **Quant a**: què és CamCraft, els enllaços al responsable del manteniment i al repositori, la **Version**, el **Build time** i el **Source commit** de la compilació, enllaços als avisos de tercers i a la llicència de CamCraft, i una llista **Contributors** d'usuaris públics de GitHub. La llista es desa a la compilació i es mostra sense connexió; una compilació que no la té ho indica. No s'hi llisten els bots, el responsable del manteniment ni els usuaris de la llista d'exclusió. CamCraft és independent d'Autodesk, propietària de la marca HSMWorks.

### Temes i lectors de pantalla

La cinta, els títols dels seus grups, les pestanyes d'operació i l'arbre del navegador prenen les mides i els colors del tema, de manera que el text i els glifs es llegeixen clarament tant a Horizon Day com a Teal Night. Les files del navegador, els seus botons d'ull per mostrar o amagar i les files del menú contextual tenen etiquetes d'accessibilitat, de manera que un lector de pantalla o una prova automatitzada els pot identificar pel nom.

La llista de temes de la pàgina **Appearance** de **Settings** té primer **Dark** i **Light**, i després els temes integrats amb l'aspecte de SolidCraft, com ara Nord, Gruvbox, Tokyo Night i SolidCraft 95. Les llistes curtes de temes (**View > Theme** i el botó de tema de la cinta) acaben amb **More themes…**, que obre aquella pàgina. Un tema canvia les finestres, els menús i els plafons; la vista 3D manté el fons de Dark o de Light, de manera que les trajectòries de l'eina, els moviments i els avisos es llegeixen igual en tots els temes. **Browse…** carrega un fitxer de tema en el format propi de CamCraft o en el format de temes de SolidCraft. Un tema que el mode de visió del color actiu no pot llegir es rebutja en el moment de triar-lo, amb un missatge que l'anomena ("theme not selected: ..."), i no canvia res.

### Gruix de línia i antialiàsing

Obriu **Settings** a la barra de l'aplicació i després seleccioneu **Graphics** per definir com dibuixa l'àrea de visualització:

- **Line width** (1, 1.5, 2 o 3 pt; 1.5 és el valor per defecte) defineix el gruix de les trajectòries de l'eina, els plans d'altura, els contorns i els eixos. Aquestes línies sempre tenen les vores suavitzades.
- **Anti-aliasing** (Off, 2x o 4x; 4x és el valor per defecte) suavitza les vores dels models i del material en brut. 4x és el que fa servir més memòria gràfica; reduïu-lo en un xip gràfic integrat lent. Un valor que el dispositiu gràfic no ofereix es mostra, però no es pot triar.

Totes dues opcions es conserven per a la propera vegada que s'iniciï.

La finestra **Settings** té una llista de pàgines a l'esquerra i un camp de cerca que troba un paràmetre de qualsevol pàgina. Una opció es mostra de seguida, però només s'escriu quan feu clic a **Apply** o **OK**. **Cancel**, o Esc, desfà tots els canvis. **Restore page defaults** restableix els valors per defecte de la pàgina oberta. Els paràmetres no formen part de l'historial de desfer.

## La targeta Issues

La **Issues card** és la finestra d'informació i errors que hi ha sota la vista. És una targeta del contenidor de plafons com les altres, de manera que la podeu acoblar, plegar i deixar flotant. En una disposició nova comença tancada, i una targeta tancada es mostra com una píndola. La seva fila de pestanyes en té tres: **Issues**, amb el nombre d'incidències obertes; **Jobs**, amb el nombre de generacions en curs i en espera; i **Checks**. La targeta s'obre a Issues.

### Issues

La pestanya Issues té una fila per a cada incidència oberta. Cada fila és una targeta d'informe: el títol és la causa en una frase, el subtítol és la paraula del seu nivell (failed, stale, review o note), i té un botó de correcció. Desplegueu una fila per veure'n els detalls; **Copy details** copia la causa sencera, i la causa també és al text que apareix en passar el cursor per la fila. El botó **Report** de la targeta obre la finestra per informar d'un problema. El seu botó **Delete** no suprimeix res: una incidència desapareix quan se'n corregeix la causa, i la línia d'estat ho indica. Les files fallides van primer, i el número de la pestanya compta totes les files.

| La causa | El botó | Què fa |
|---|---|---|
| L'eina no és adequada per a l'operació | **Choose tool** | Obre la pàgina de l'operació a la fila Tool (eina) |
| El postprocessador rebutja l'operació | **Show warnings** | Obre la pàgina de l'operació |
| L'última generació de l'operació ha fallat (un estat Failed desat, vegeu [Com llegir un rebuig](@/guide/reference/refusals.md)) | **Regenerate** | Torna a generar l'operació, com ho fa el seu botó Generate |
| Hi ha una finestra **Post refused** oberta | **Show refusal** | Porta aquella finestra al davant |
| La trajectòria de l'eina està desactualitzada | **Regenerate** | Torna a generar l'operació, com ho fa el seu botó Generate |
| L'operació té avisos per llegir | **Show warnings** | Obre la pàgina de l'operació |
| L'operació només té notes d'entrada | **Show warnings** | Obre la pàgina de l'operació |
| Una estacada no té màquina | **Choose machine** | Obre la pàgina Machine d'aquella estacada |

Una operació que no s'ha generat mai no té fila; el navegador la mostra com a **never**. Les files llegeixen el mateix estat de l'operació que el navegador, la banda Properties i la línia d'estat, de manera que els quatre no es contradiuen mai. La targeta és l'únic lloc que diu el motiu d'una fallada: una generació fallida obre la targeta a la seva fila, i la banda i la fila del navegador hi remeten. Una fila de rebuig es manté després d'editar el document, i hi afegeix "The document has changed since." (el document ha canviat des d'aleshores). La fila desapareix quan el postprocessador acaba correctament, quan tanqueu la finestra **Post refused** o quan obriu o comenceu un altre document.

### Jobs

La pestanya Jobs té una fila per a la generació en curs: l'operació, el temps que fa que s'executa, fins on ha arribat (un percentatge, o un pas quan el generador no dona cap total), una barra i **Cancel**. Cada tasca en espera també té una fila amb **Cancel**. El Cancel d'una fila només atura aquella tasca, i la cua continua; **Cancel generation**, a la superposició de la vista, continua aturant la tasca en curs i descartant la cua. A sota, la pestanya llista les operacions fallides i rebutjades (cadascuna diu "see Issues"), les fallades que cap estat d'operació registra, amb la seva causa sencera, i les generacions recents acabades i cancel·lades. L'etiqueta de la pestanya compta per separat les fallides i les rebutjades, per exemple "Jobs 0 · 1 failed". Un postprocessador en execució ocupa la primera fila.

### Checks

La pestanya Checks té tres files: **Collision**, **Machine travel** i **Fixture**. Cadascuna indica superada, fallida o no executada. Una comprovació només se supera quan totes les operacions tenen una trajectòria de l'eina actualitzada i no s'ha trobat res; si no, no s'executa, i diu quantes en són. Sense màquina, les comprovacions de recorregut i d'utillatge no s'executen. La fila Fixture compta els seus cossos. Si no troba cap col·lisió i omet un cos, mostra **partly checked** i "Not checked: ghost (no geometry to read)." (no s'ha comprovat: no hi ha geometria per llegir). Una comprovació fallida es mostra a l'etiqueta de la pestanya ("Checks · 1 failed"). La barrera del postprocessador continua aplicant-se.

### La píndola Issues

Plegueu o tanqueu la targeta i es converteix en la **Issues pill** a la part inferior esquerra de la vista. La píndola mostra "Issues" i, a continuació, un glif i els recomptes en forma de text, per exemple "1 failed · 1 note". Una finestra **Post refused** que continuï oberta es compta a part com a "refused", de manera que el recompte "failed" és igual a les operacions fallides i rebutjades de la píndola del navegador. Un clic a la píndola torna a obrir la targeta. El botó de tancar de la píndola no l'esborra ("Issues cannot be cleared", les incidències no es poden esborrar): les incidències desapareixen quan se n'arreglen les causes.

<a id="a-first-toolpath"></a>

## Una primera trajectòria de l'eina

1. **Importeu un model.** Feu clic a {{ <icon name="folder-open" /> }} **Model** i trieu un fitxer STL, OBJ o STEP. Si una malla importada té forats, la pàgina del model té **Repair mesh**, que fa la soldadura dels vèrtexs, omple els forats i informa del que ha canviat. Les closques tancades STL i OBJ amb les normals orientades cap a dins es giren cap a fora en importar-les, de manera que les seves comprovacions de sòlid fan servir l'exterior de la peça. Una closca tancada STEP que, en convertir-se en malla, queda amb parets que falten es pot carregar com a **Incomplete** per visualitzar-la i preparar les estacades. La seva pàgina indica el forat; el postprocessador rebutja totes les operacions que s'hi facin. Torneu a exportar un model correcte o importeu un STL; augmentar el límit de facetes no repara les parets que falten.
2. **Definiu el material en brut.** Feu clic a {{ <icon name="tree-stock" /> }} **Stock**. El material en brut és una caixa, un cilindre o una còpia d'un model.
3. **Situeu el decalatge d'origen.** Feu clic a {{ <icon name="tree-wcs" /> }} **Origin** per definir el sistema de coordenades de treball (WCS) en què s'escriu el programa.
4. **Afegiu una eina.** Feu clic a {{ <icon name="tools" /> }} **Tools** i després a **New tool…**. Empleneu el tipus i la mida de l'eina de tall i després trieu **Add tool**. Vegeu [Eines i biblioteques d'eines](@/guide/set-up/tools.md) per als portaeines, els números d'eina i la importació i exportació de biblioteques `.camtools`.
5. **Afegiu una operació.** Trieu-ne una d'un grup d'operacions, per exemple {{ <icon name="op-face" /> }} **Face** a la pestanya **2D**. La seva pàgina s'obre amb pestanyes: Geometry, Heights, Passes (passades), Lead in / Lead out, Feeds (avanços) (i Machine per a alguns tipus). Cada tipus només mostra les pestanyes per a les quals té paràmetres.
6. **Genereu.** Feu clic a {{ <icon name="act-generate" /> }} **Generate** a la part inferior de la pàgina. **Apply** confirma els paràmetres editats sense generar; **Clear toolpath** elimina la trajectòria però conserva l'operació.
7. **Comproveu-ho.** Feu servir {{ <icon name="act-simulate" /> }} **Simulate** per reproduir el programa sobre el material en brut, i {{ <icon name="tree-stock" /> }} **Deviate** per comparar el material en brut mecanitzat amb el model.
8. Amb {{ <icon name="device-floppy" /> }} **Save** deseu el projecte (`.cc`) i amb {{ <icon name="act-post" /> }} [postprocesseu-lo](@/guide/check-and-post/posting.md).

Més tasques: [Fluxos de treball habituals](@/guide/getting-started/workflows.md).

Primeres peces completes, cadascuna en una màquina: [La vostra primera peça amb router](@/guide/getting-started/first-router-part.md) (una tasca de router amb material en taulers) i [La vostra primera peça de 4 eixos](@/guide/getting-started/first-4axis-part.md) (treball indexat 3+1 en una Tormach 770MX amb un microARC 4). A la mateixa màquina, [El vostre primer programa continu de 4 eixos](@/guide/getting-started/first-continuous-4axis-part.md) postprocessa i prova en buit un programa que gira A durant els moviments d'avanç.

## Desfer

Cada canvi al document és una ordre, de manera que Ctrl+Z i Ctrl+Y (Cmd+Z i Cmd+Y a macOS) permeten recórrer pas a pas les importacions, el material en brut, les eines, els paràmetres de les operacions i les estacades. Els canvis de tema, el moviment de la vista, el pas del punter per sobre i la posició de reproducció de la simulació no formen part de l'historial.

Abans d'importar un model, llegiu [Unitats i coordenades](@/guide/reference/units-and-coordinates.md): un fitxer STL o OBJ no té unitat, i és fàcil que passi per alt un error de 25.4 vegades.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-run.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-run.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
