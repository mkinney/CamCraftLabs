+++
title = "Teclat i ratolí"
description = "Totes les dreceres de teclat i els gestos del punter, per a Windows, Linux i macOS."
weight = 3
aliases = ["guide/keyboard-and-mouse/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/keyboard-and-mouse.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta pàgina llista les tecles i els gestos del punter que CamCraft té assignats actualment. Cada fila s'ha comprovat amb el codi. Les tecles fan servir la tecla d'ordres de la plataforma: Ctrl a Windows i Linux, Cmd a macOS. Quan una fila diu **Control**, la tecla és la tecla física Control a totes les plataformes, no Cmd. Tot el que no és en una taula és a [Encara sense assignar](#not-bound-yet).

## Fitxer i edició

| Acció | Windows/Linux | macOS |
|---|---|---|
| Document nou | Ctrl+N | Cmd+N |
| Obrir un model | Ctrl+I | Cmd+I |
| Obrir un projecte | Ctrl+O | Cmd+O |
| Desar | Ctrl+S | Cmd+S |
| Desar com a | Ctrl+Shift+S | Cmd+Shift+S |
| Passeu el programa pel postprocessador | Ctrl+P | Cmd+P |
| Sortir | Ctrl+Q | Cmd+Q (l'opció Quit del menú de l'aplicació fa el mateix) |
| Desfer | Ctrl+Z | Cmd+Z |
| Refer | Ctrl+Y o Ctrl+Shift+Y | Cmd+Y o Cmd+Shift+Y |
| Copiar l'operació seleccionada | Ctrl+C | Cmd+C |
| Enganxar l'operació copiada | Ctrl+V | Cmd+V |
| Suprimir l'element seleccionat | Delete | Fn+Delete (la tecla de supressió cap endavant; no s'ha comprovat en maquinari) |
| Confirmar un valor escrit (camps de paràmetres i de límit de facetes STEP) | Enter | Enter (Return) |

Les ordres de crear, obrir, desar, postprocessar, sortir, copiar, enganxar i suprimir no fan res mentre un camp de text té el teclat, de manera que una lletra escrita no obre mai cap diàleg. Desfer i refer funcionen a tot arreu.

Les tecles que canvien el document de darrere d'una finestra (Delete, Copy, Paste, Ctrl+G, Ctrl+M, F, P i I) tampoc no fan res mentre hi ha oberta una finestra de biblioteca, d'editor, de paràmetres o de sol·licitud, com ara Tool library, i la línia d'estat diu quina finestra reté la tecla; les tecles de File (New, Open, Save, Post, Quit) continuen funcionant.

## Finestres i avisos

Escape tanca la finestra superior d'una pila: **Tips**, **Keyboard shortcuts**, **Panel setups**, el camp d'entrada **Set API key** i finestres similars. Cada pulsació tanca una sola finestra, mai la que hi ha a sota, i Escape espera mentre hi ha un avís obert. Tancar el camp d'entrada **Set API key** no desa res.

Enter no respon mai un avís que demana una decisió. A **Unsaved changes**, feu clic a **Save**, **Don't Save** o **Cancel**; a l'avís de sobreescriptura, feu clic a **Save As**, **Overwrite** o **Cancel**. Escape i el botó de tancar equivalen a **Cancel**.

## Operacions

| Acció | Windows/Linux | macOS |
|---|---|---|
| Generar l'operació seleccionada | Ctrl+G | Cmd+G |
| Simular | Ctrl+M | Cmd+M |
| Cercar ordres (fora d'un camp de text) | S | S |

## Vista

| Acció | Windows/Linux | macOS |
|---|---|---|
| Enquadrar tota l'escena | F | F |
| Canviar entre perspectiva i ortogràfica | P | P |
| Girar la vista 15 graus | Tecles de fletxa: Left, Right, Up o Down | Igual |
| Girar la vista 90 graus | Shift amb una tecla de fletxa | Igual |
| Apropar o allunyar amb un factor de 1.25, respecte del centre de la vista | PageUp o PageDown | Igual |
| Mesurar elements: activar o tancar (fora d'un camp de text) | I | I |
| Augmentar l'escala de la interfície | Ctrl+Plus o Ctrl+Equals | Cmd+Plus o Cmd+Equals |
| Reduir l'escala de la interfície | Ctrl+Minus | Cmd+Minus |
| Restablir l'escala de la interfície | Ctrl+0 | Cmd+0 |

## Ratolí a la finestra gràfica

| Acció | Windows/Linux | macOS |
|---|---|---|
| Orbitar | Arrossegar amb el botó esquerre (després d'un recorregut de 4 px), o arrossegar amb el botó central | Igual. Per arrossegar amb el botó central cal tenir un botó central |
| Desplaçar | Arrossegar amb el botó dret | Igual |
| Zoom | Roda del ratolí per línies o per pàgines, cap al cursor (vegeu els paràmetres de la roda més avall) | Igual |
| Seleccionar (un model, o una cara, aresta o vèrtex en aquests modes) | Clic esquerre sense arrossegar | Clic esquerre sense arrossegar |
| Ajustar a una vista estàndard des de la brúixola de vista | Clic esquerre a la punta d'un eix (torneu a fer-hi clic per al costat oposat) | Igual |
| Enquadrar-ho tot des de la brúixola de vista | Clic esquerre a **Home** | Igual |
| Orbitar des de la brúixola de vista | Arrossegar sobre la brúixola | Igual |

Els paràmetres de la roda són a **Settings > Navigation**, a sota de l'assignació del ratolí:

- **Reverse zoom direction**: desactivat per defecte. Inverteix el zoom amb la roda, amb el pessic i amb l'arrossegament. **SolidWorks** l'activa quan trieu aquesta assignació.
- **Zoom to the cursor**: activat per defecte. Si està desactivat, el zoom es fa respecte del centre de la vista.
- **Mouse wheel zoom speed**: 1.00x per defecte, de 0.25x a 4.00x. Canvia l'escala de l'efecte de cada osca de la roda.
- **Smooth wheel zoom**: activat per defecte. Si està desactivat, cada osca s'aplica en un sol fotograma.

Les tecles de fletxa i les tecles PageUp i PageDown només actuen quan el punter és sobre la vista, cap camp ni control no té el focus del teclat i no hi ha cap menú ni finestra emergent oberts. Una simulació en reproducció es reserva les tecles de fletxa. Una simulació oberta es reserva PageUp i PageDown.

Les files Orbitar i Desplaçar corresponen a l'assignació del ratolí pròpia de CamCraft, que és la predeterminada. Per canviar el que fan els botons central i dret, obriu **Settings > Navigation** i trieu una opció de **Mouse mapping**: Fusion, Onshape, SolidWorks, Creo, CATIA, NX, Inventor, Alias, Maya, Blender, Tinkercad, OpenSCAD, FreeCAD o HFSS. La llista és la mateixa que la de SolidCraft, de manera que tots dos programes poden usar la mateixa assignació. La línia de sota de la llista indica què fa el ratolí, i la línia d'ajuda de la vista segueix l'assignació. Arrossegar amb el botó esquerre orbita en totes les assignacions, tret que l'assignació doni a aquest arrossegament una altra acció amb Shift o Alt premuts. L'elecció es desa per a vós, no al projecte.

Els botons Orbit, Pan i Zoom deixen fixada una eina per a un **physical mouse**. L'eina s'apropia de l'arrossegament del ratolí amb qualsevol botó. Els gestos tàctils directes i els del touchpad de precisió no usen aquesta eina de ratolí fixada.

Un clic simple en un espai buit en el mode de model esborra la selecció. Un clic dret a la finestra gràfica no obre cap menú; inicia l'arrossegament dret de l'assignació del ratolí (per defecte, un desplaçament), de manera que un clic dret sense moviment no fa res.

## Pantalla tàctil i touchpad

En una pantalla tàctil, un toc selecciona i l'arrossegament amb un dit orbita, com ho fa el botó esquerre. Dos dits desplacen la vista, i un pessic fa zoom respecte del centre del gest. Un gest tàctil conserva la vista fins que s'aixeca l'últim dit, de manera que aixecar un dit mai no inicia una òrbita ni una selecció per error.

En un touchpad de precisió de Windows, un moviment amb dos dits desplaça la vista, i un pessic fa zoom cap al punter. La roda del ratolí continua fent zoom, com abans.

Mentre un gest està en curs, la línia d'ajuda de la vista mostra els controls tàctils o del touchpad en lloc dels del ratolí ("Touch: tap pick · 1 finger orbit · 2 fingers pan · pinch zoom"). Aquests moviments només canvien la vista: no són passos de desfer.

Una eina de ratolí fixada no canvia aquestes accions tàctils i del touchpad. Una roda de ratolí que arriba com a desplaçament per línies o per pàgines conserva l'acció Zoom del ratolí. L'entrada tàctil directa controla l'entrada mentre hi ha dits a la pantalla, de manera que un desplaçament sintetitzat no pot afegir un segon desplaçament de vista ni un segon zoom.

## Moure i girar des de la barra de la finestra gràfica

Amb les nanses Move o Rotate actives, manteniu premut **Shift** mentre arrossegueu una nansa per ajustar-la al pas de **Snap** de la barra. El pas de moviment inicial és 1 mm; el pas de gir inicial és 90 graus. Canvieu Snap segons la feina. Les distàncies de moviment segueixen les unitats que mostra el document; els angles són en graus.

Per introduir un valor teclejat, trieu X, Y o Z a la barra de la finestra gràfica, introduïu una distància o un angle amb signe i premeu **Enter** o trieu **Set**. Si els dos jocs de nanses són visibles, trieu primer **Move value** o **Rotate value**. El valor és un moviment o un gir relatiu, no una coordenada absoluta. Una entrada vàlida usa la mateixa ordre, que es pot desfer, que l'arrossegament d'una nansa. Una entrada no vàlida o no finita es rebutja sense moure la peça.

## Tecles modificadores de selecció

Les seleccions a la finestra gràfica s'afegeixen a la geometria de l'operació oberta en els modes de cares (Face), arestes (Edge) i vèrtexs (Vertex). Un clic simple substitueix les seleccions.

| Acció | Windows/Linux | macOS |
|---|---|---|
| Substituir les seleccions per aquesta | Clic | Clic |
| Afegir una cara, un vèrtex o una aresta a les seleccions | Ctrl+clic o Shift+clic | Cmd+clic o Shift+clic |
| Afegir una aresta, o treure-la si ja està seleccionada (mode Edge) | Ctrl+clic o Shift+clic | Cmd+clic o Shift+clic |
| Seleccionar tot el llaç de la cara on es troba l'aresta (mode Edge) | Doble clic a l'aresta | Doble clic a l'aresta |
| Seleccionar un sol segment de la malla en lloc de tota la cadena (mode Edge, corbes límit) | Alt+clic | Option+clic |
| Treure una aresta de les seleccions | Ctrl+clic o Shift+clic a l'aresta seleccionada | Cmd+clic o Shift+clic a l'aresta seleccionada |

Aquests són els gestos de selecció de SolidCraft.

En una corba límit, Ctrl o Shift (Cmd o Shift a macOS) afegeix o treu una selecció, un doble clic en una aresta tanca les seleccions al voltant del llaç de la seva cara, i Alt agafa un sol segment, amb les mateixes tecles que més amunt. Un doble clic en una cara agafa les cares tangents. Fer Ctrl+clic, Cmd+clic o Shift+clic en una cara o un vèrtex ja seleccionat el torna a treure, igual que amb una aresta.

A macOS, la tecla modificadora de selecció és Cmd (la tecla d'ordres de la plataforma), de manera que Control queda lliure per a la seva funció de clic secundari.

## Seleccionar cares o arestes amb un requadre

Obriu una operació i trieu el mode de selecció de cares (Face) o d'arestes (Edge). Manteniu premut Ctrl o Shift (Cmd o Shift a macOS) i arrossegueu amb el botó esquerre per afegir elements a la seva geometria. En una assignació del ratolí compartida amb SolidCraft (totes menys la pròpia de CamCraft i OpenSCAD), un arrossegament esquerre simple en un espai buit també dibuixa el requadre, i el botó esquerre no mou cap càmera, com a SolidCraft. En l'assignació pròpia de CamCraft, un arrossegament esquerre simple orbita. Aquest gest no està disponible mentre hi ha un altre selector de geometria actiu: mentre una selecció de punt Start/Exit o qualsevol altre selector està recollint dades, un arrossegament no dibuixa cap requadre i mai no substitueix la geometria de mecanitzat de l'operació.

Arrossegueu cap a la dreta per seleccionar els elements que són completament dins del requadre. Arrossegueu cap a l'esquerra per seleccionar els elements que són a dins o que el toquen. Els elements ocults queden exclosos, tret que **Pick through** estigui activat. La selecció afegeix un sol pas de desfer.

## Menús del clic dret

| Acció | Windows/Linux | macOS |
|---|---|---|
| Operació al navegador: el seu menú (les accions i la llista per canviar-ne el tipus) | Clic dret a la fila | Control+clic o clic amb dos dits |
| Model al navegador: usar-lo o deixar d'usar-lo com a utillatge | Clic dret a la fila | Igual |
| La fila d'operacions (Operations) d'una estacada: Paste | Clic dret a la fila | Igual |
| Un botó d'operació de la cinta: fixar-lo o desfixar-lo | Clic dret al botó | Igual |
| Una línia de missatge d'error en una pàgina o un diàleg: Copy message | Clic dret a la línia | Igual |

## Lectors de pantalla i ordre dels camps

Cada camp d'entrada de les pàgines d'operació té un nom accessible per als lectors de pantalla: l'etiqueta de la seva fila. Els camps d'una pàgina d'operació segueixen l'ordre de camps de Tab i Enter. Això inclou el nombre de petits ponts de material del tall per fil i l'angle de conicitat, els vectors i les voltes d'orbitació de l'electroerosió per penetració, el conjunt de paràmetres del generador d'EDM, el nombre de passades de desbarbat i la càrrega òptima.

En un panell Properties estret, per exemple a 1280 x 720, el botó **Set** del límit de facetes STEP i el botó **Edit** de la llista d'eines de l'estacada continuen sent accessibles.

<a id="not-bound-yet"></a>

## Encara sense assignació

Actualment, aquestes accions no tenen cap assignació de teclat ni de ratolí a l'aplicació:

- Ctrl amb les tecles de fletxa per desplaçar la vista.
- Una drecera per a Paths i Deviate, o per a les ordres del grup Setup (Setup, Stock, Origin, Tools).
- Seleccionar-ho tot (Cmd+A o Ctrl+A) fora d'un camp de text.
- En l'assignació del ratolí predeterminada: desplaçar la vista arrossegant amb Ctrl, Shift o Alt, o només amb el botó central. Altres assignacions ho tenen.
- Escape o Enter a l'editor de màquines i a l'editor de la forma de l'eina. Tots dos contenen un esborrany que teclegeu, de manera que cap tecla no l'aplica ni el descarta: useu **Apply**, **Revert to mounted** o el botó de tancar.
- Un clic central sense arrossegar (no fa res).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fkeyboard-and-mouse.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fkeyboard-and-mouse.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
