+++
title = "Unitats i coordenades"
description = "En quina unitat està cada nombre i des de quin sistema de referència es mesura cada coordenada."
weight = 1
aliases = ["guide/units-and-coordinates/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/units-and-coordinates.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

La majoria dels errors d'unitats i de coordenades vénen de suposar que dos nombres comparteixen una unitat o un zero quan no és així. Aquesta pàgina indica, per a cada tipus de nombre de CamCraft, en què es mesura i des d'on.

## Unitat del document i unitat del programa

Dins de CamCraft totes les longituds són en mil·límetres, sempre. La **unitat del document** (mil·límetres o polzades, que es tria amb el paràmetre **Units** a la pàgina Setup > Stock) és només una lent: canvia com es mostren i s'escriuen les longituds i els avanços, i com els citen els missatges. Un valor escrit en polzades es converteix a mil·límetres quan s'introdueix, i la geometria i els paràmetres desats no canvien quan torneu a canviar la lent.

La **unitat del programa** és la que escriu el postprocessador, i és la unitat del document: a cada postprocessador se li comunica aquesta elecció, mai la del fitxer de descripció de la màquina.

- La majoria dels postprocessadors escriuen programes en mil·límetres o en polzades. Configureu el document en polzades i genereu el programa en polzades.
- Els postprocessadors Carvera, Heidenhain, Heidenhain Klartext, RichAuto, Siemens 810M, Agie Wire EDM i Sodick LN2W només escriuen mil·límetres, i rebutgen un document en polzades amb un missatge que l'anomena.
- L'opció d'unitats finals de la pàgina **Post** ("Program's unit", "Inch (G20)", "mm (G21)") només determina quina paraula d'unitat escriu abans del final del programa un postprocessador que ho admet, perquè el control numèric no quedi en l'altra unitat. El valor per defecte deixa en vigor la unitat pròpia del programa.

Comproveu la paraula d'unitat i unes quantes coordenades del vostre primer programa abans d'executar-lo.

<a id="imported-models"></a>

## Models importats

- **STEP** declara la seva unitat de longitud al fitxer. CamCraft la llegeix abans de construir cap geometria: els mil·límetres, els metres i altres prefixos del SI, i les unitats basades en conversió, com la polzada, s'escalen a mil·límetres en importar. El resum de la importació a la línia d'estat indica la unitat, per exemple `length unit: in (stated by the file)`. Un fitxer els contextos del qual no coincideixen, o la unitat del qual CamCraft no pot convertir, es rebutja amb un missatge que l'anomena, en lloc d'endevinar-la.
- **Un fitxer STEP que no declara cap unitat de longitud** no es llegeix mai en una unitat suposada. L'aplicació d'escriptori demana la unitat en què s'ha dibuixat el model: **Millimeters (mm)** o **Inches (in)**. Després importa el fitxer en aquesta unitat, i el resum diu `stated at import`. **Cancel** no importa res. La pregunta torna a aparèixer a la següent importació d'aquest fitxer. Un script o un client MCP declara la unitat amb `units` (`"mm"` o `"in"`); sense això, la importació es rebutja. Un portaeines o un utillatge provinent d'un fitxer així es rebutja: torneu a exportar el fitxer amb la seva unitat.
- **STL** i **OBJ** no porten cap unitat. Els lectors no apliquen cap escala, de manera que els seus nombres es prenen tal com són, és a dir, com a mil·límetres. Per tant, un model exportat en polzades arriba 25.4 vegades massa petit.
- **Els perfils DXF i SVG** són dibuixos 2D que es col·loquen sobre la cara superior del material en brut d'una estacada (`import_dxf` i `import_svg` per MCP, `cam.importDxf` i `cam.importSvg` en els scripts). Un DXF indica la seva unitat a `$INSUNITS`. Un SVG indica la seva mida a `width` i `height` de l'element `<svg>`: mm, cm, in, pt, pc o px (96 px per polzada), amb `viewBox` per a les unitats de dibuix. Un dibuix que no indica ni una cosa ni l'altra es rebutja, amb un missatge que l'anomena, fins que doneu la unitat d'una unitat de dibuix (mm o in); mai no s'endevina. L'eix Y de l'SVG apunta cap avall, i per això CamCraft el capgira: el dibuix es veu igual que a Inkscape o Illustrator. Els arcs circulars continuen sent arcs; les Béziers i les altres el·lipses es converteixen en línies curtes amb un marge de 0.005 mm. La importació aplica les transformacions de grup i fa servir les etiquetes o els ID dels grups de primer nivell com a capes d'esbós. El sufix d'unitat d'una mida com ara `10MM` es llegeix sense distingir majúscules de minúscules. Per a un SVG sense mida física, passeu `units: "mm"` o `units: "in"` a les opcions d'importació. Per a un SVG amb mida, ometeu `units`. La importació omet el text, les imatges, els camins de retall, les màscares i els marcadors, i els compta a la resposta. Convertiu el text en camins a l'editor abans d'exportar. El farciment i el traç no es llegeixen: una forma amb traç s'importa com la seva línia central, no com el contorn del traç. Per tallar el contorn, convertiu el traç en un camí a l'editor. Un full d'estil només pot contenir regles de pintura i de text. Un fitxer amb una regla que amaga, mou o redimensiona una forma, amb un element d'animació o amb una referència a una entitat DOCTYPE es rebutja amb un missatge que l'anomena: la importació no talla mai una forma que l'editor mostra amb una altra mida o que no mostra.
- **Comproveu la mida després de cada importació.** La pàgina Stock mostra la mida i les extensions dels models. Compareu una cota que conegueu, per exemple una placa de 2 in que hauria de marcar 50.8 mm (o 2.0000 in amb el document en polzades). Un resultat que difereix en un factor de 25.4 vol dir que la unitat del fitxer no era la que s'havia suposat.
- **El pressupost de facetes STEP** és el nombre màxim de triangles que una importació STEP pot produir en tessel·lar (camp a la pàgina del model; l'argument `facetBudget` de `cam.import` en els scripts). És un límit de qualitat, no una unitat, però un pressupost massa baix dona un model groller. Un valor fora de l'interval permès es rebutja amb un missatge que l'anomena, i el pressupost només es desa amb el model quan és diferent del valor per defecte.

## Eines, biblioteques d'eines, màquines i portaeines

- Un fitxer de **biblioteca d'eines** (`format: camcraft-tools`) té un camp opcional `units` al nivell superior. Els lectors només accepten `mm` (o cap `units`) i rebutgen qualsevol altra cosa ("lengths are mm": les longituds són en mm). Tots els números del fitxer són mil·límetres, sigui quina sigui la unitat del document.
- Un **fitxer de màquina** (`.mch`) indica la seva pròpia unitat de longitud a `kinematics.default.units.length`: `mm`, o bé `inch` / `inches`. Quan indica inch, el lector multiplica per 25.4 totes les distàncies i les distàncies per minut en carregar-lo, de manera que les curses, la reculada segura i els números semblants s'indiquen en la unitat del fitxer i es fan servir en mil·límetres. El full de propietats de la màquina mostra els números tal com el fitxer els indica. `units.angle` són graus. Una unitat de longitud diferent de mm o inch fa que el fitxer es rebutgi.
- **Els portaeines i els utillatges** són malles, i per tant segueixen la regla dels models: els números de la malla són mil·límetres, tret que un fitxer STEP declari una altra cosa. Aquí es rebutja un fitxer STEP que no declara cap unitat. Les longituds que es donen a les ordres d'eines de programari i d'MCP són en mil·límetres, no en la unitat del document.

## Sistemes de referència i coordenades

1. **Sistema del model.** Les coordenades de la geometria importada (en mil·límetres, un cop aplicada la unitat del STEP).
2. **Sistema de l'estacada.** Cada estacada pot subjectar la peça d'una manera diferent: l'alineació de la peça en l'estacada és la transformació rígida del sistema del model a l'estacada, que determina quina cara és sobre la taula o quina aresta va al llarg de X. El material en brut, el WCS i els utillatges de l'estacada es col·loquen en aquest sistema.
3. **WCS (sistema de coordenades de treball).** Cada estacada en té exactament un: un origen i uns eixos. Les seleccions que el defineixen (els papers d'origen, X, Y i Z a partir d'elements de la finestra gràfica, o la graella de punts d'ancoratge) posen totes a la cua la mateixa ordre, que es pot desfer. Les altures "from the work offset" (des del decalatge d'origen) llegeixen aquest mateix WCS.
4. **Paraula de decalatge d'origen.** De `G54` a `G59` només és l'etiqueta que el postprocessador escriu per al WCS de l'estacada. Canviar-la no mou res; no selecciona cap origen desat. Una estacada sense etiqueta escriu `G54`. Un programa d'un sol fitxer en què dues estacades emeten la mateixa paraula amb posicions diferents es rebutja, perquè el control té un sol registre per paraula.
5. **Sistema de la màquina.** Les coordenades pròpies del control. El programa està expressat en el WCS: el postprocessador resta l'origen del WCS de les coordenades globals, i el control hi torna a sumar el valor `G54` que té desat en el moment de l'execució. El zero de màquina és el que hàgiu fixat al control fent el zero per contacte.

El postprocessador transmet la translació, i també un decalatge d'origen girat al voltant de Z en els postprocessadors i les operacions que ho admeten (incorporat a XY, o bé amb la rotació pròpia del control). Un decalatge d'origen inclinat es rebutja amb un missatge que l'anomena. Una rotació al voltant de Z també es rebutja quan no està verificada, per exemple en palpatge, EDM, tornejat, treball amb eixos rotatius, mecanitzat de més de tres eixos i treball inclinat 3+2; en aquests casos, feu servir l'alineació de la peça de l'estacada.

**Per què és important el zero en Z.** Cada Z emesa és relativa a l'origen del WCS. Si l'origen és a la part superior del material en brut, una profunditat de 5 mm s'emet com a `Z-5`; si és a la taula, el mateix tall s'emet com una Z positiva. Feu el zero del control per contacte al lloc on heu posat l'origen del WCS; si no, el programa queda desplaçat en la diferència.

## Material en brut

El material en brut és un bloc, un cilindre o un sòlid obtingut d'un model, col·locat en el sistema de l'estacada, igual que el WCS. L'origen del WCS és el zero a partir del qual s'escriu el programa, i el material en brut només és el material; l'un no defineix l'altre. En el cas d'un bloc o un cilindre que està en esquadra amb l'estacada, girar la peça conserva l'excedent del material en brut a cada costat, de manera que la part superior continua sent la part superior. Una segona estacada pot, en canvi, partir del material que deixa l'estacada anterior.

## Eixos rotatius i torns

- Els angles són en graus a tot arreu: fitxers de màquina, curses rotatives i paraules del programa.
- El vector `axis` d'un eix rotatiu en dona la direcció, i el signe del vector n'és el sentit: `[1, 0, 0]` vol dir que un A positiu gira l'eina al voltant de +X, respecte de la peça, segons la regla de la mà dreta. Una màquina que gira en sentit contrari indica `[-1, 0, 0]`, i el postprocessador Tormach en canvia el signe de les paraules A.
- Els postprocessadors de torn (Fanuc Lathe, Tormach lathe) fan servir X en **diàmetre**: la paraula X és el doble del radi des de l'eix del capçal, en el pla G18 (ZX).

## Errors freqüents

- Un esquema o un script que hagués indicat a un agent una unitat equivocada per al desplaçament de la posició d'un portaeines hauria col·locat el portaeines amb un error d'un factor de 25.4: els números de les eines de programari i d'MCP són mil·límetres, mostri el que mostri el document.
- Un STL o un OBJ en polzades importat sense comprovar la mida (25.4 vegades massa petit).
- Mesurar el zero en Z des d'un lloc equivocat, o etiquetar una estacada amb `G55` quan al `G55` del control no s'hi ha fet mai el zero per contacte.
- Llegir els números d'un fitxer de màquina com a mil·límetres quan el fitxer indica `inch`.
- Llegir una paraula X de torn com un radi.
- Llegir un número d'un missatge de rebuig en la unitat equivocada: comproveu la unitat que indica el missatge.

Vegeu també [Estacades](@/guide/set-up/setups.md) i [Postprocessament](@/guide/check-and-post/posting.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Funits-and-coordinates.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Funits-and-coordinates.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
