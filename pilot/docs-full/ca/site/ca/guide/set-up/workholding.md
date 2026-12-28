+++
title = "Subjecció de la peça i utillatges"
description = "Mordasses, plaques, accessoris, plats i utillatges importats, i què en fan les comprovacions."
weight = 2
aliases = ["guide/workholding/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/set-up/workholding.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Un utillatge és acer contra el qual la màquina no ha de xocar. CamCraft el té en compte a les comprovacions de col·lisió: el filtre del postprocessador llegeix els utillatges en temps real, de manera que una eina o un portaeines que xocaria amb una grapa d'una mordassa o amb una brida es rebutja, indicant-ne el nom, abans que es postprocessi res. Modelar la subjecció de la peça és el que fa que una verificació sigui digna de confiança. Un utillatge no es mecanitza mai; una operació que té un utillatge com a origen es rebutja.

Tot el que hi ha a continuació s'afegeix al node {{ <icon name="tree-fixture" /> }} **Fixtures** de l'estacada al navegador (cada estacada té els seus), i cada col·locació o edició és un sol pas de desfer. Cada acció també té una eina MCP, indicada a cada apartat.

## Mordasses integrades

**Add built-in vise…** obre un quadre de diàleg amb una llista de mides (amplada de les grapes) i una llista **5-axis self-centering**. Una mordassa estàndard té una grapa fixa i una grapa mòbil; una mordassa autocentrant tanca les dues grapes cap al seu centre, de manera que la peça en brut queda centrada. **Place** la col·loca a la màquina, ajustada a la peça en brut de l'estacada: abans de col·locar-la, el quadre de diàleg mostra on queda la mordassa i fins on s'obren les grapes, o indica que l'estacada encara no té peça en brut (ofereix **Open the Stock page**). Amb **Fit to the stock** marcat, **Turn about Z (yaw)** accepta quarts de volta (`0`, `90`, `180` o `270` graus) perquè les grapes subjectin en la direcció Y o X; si la peça en brut és massa ampla amb el gir actual i amb un gir de 90 graus hi cabria, el missatge de rebuig indica aquest gir.

A la fila de la mordassa, **Jaw opening** amb **Set opening** edita l'obertura, i **Open to stock** tanca la grapa mòbil contra la peça en brut. MCP: `add_builtin_vise` (amb `turn_deg` opcional quan `fit_to_stock` és true), `set_vise`.

## Accessoris

**Add accessory…** afegeix barres paral·leles, un bloc 1-2-3, un bloc esglaonat, una brida plana o una grapa tova, cadascun generat a partir d'unes quantes cotes que podeu editar més tard. MCP: `add_accessory`, `set_accessory`.

Una grapa tova pot partir d'una de nou preconfiguracions de mides estàndard: grapes de 4 in de 4 x 2 x 1 i 4 x 1.5 x 1, una grapa de 5 in de 5.2 x 2 x 1, grapes de 6 in de 6 x 2 x 0.75, 6 x 2 x 1, 6 x 2 x 1.5 i 6 x 2.5 x 1, i grapes de 8 in de 8 x 3 x 1 i 8 x 3 x 1.5 (longitud x altura x gruix, en polzades). La llista és una comoditat, no un catàleg de cap fabricant. Una grapa també registra la distància entre centres dels cargols, el cargol (text sense format de 40 caràcters com a màxim) i el material, `aluminum` o `steel`. La distància entre centres dels cargols ha de ser positiva i més petita que l'amplada de la grapa. Encara no hi ha res que llegeixi el material. A MCP, `add_accessory` admet `preset`; `add_accessory` i `set_accessory` admeten `bolt_centres`, `screw` i `material`. Els projectes antics es carreguen sense canvis.

![Mordassa integrada de sis polzades que subjecta la peça en brut sobre barres paral·leles, amb trajectòries de l'eina de refrontat i de contornejat que no toquen les grapes](../../../images/guide/workholding-vise-toolpath.png)

El mateix quadre de diàleg afegeix un plat de torn: un plat de 3 grapes, un plat de 4 grapes o un plat de pinça. Amb **Fit to the stock** marcat, el plat es tanca sobre la peça en brut rodona de l'estacada, amb la cara a la part inferior de la peça en brut; la casella s'obre marcada quan la peça en brut és rodona. Un plat de grapes té dues opcions més:

- **Grip**: **Outside** (les grapes es tanquen sobre la peça) o **Inside (in a bore)** (les grapes s'obren dins del forat de la peça; el diàmetre de subjecció és aquest forat i les grapes s'estenen cap endins des d'ell). Una subjecció interior es col·loca per posició, perquè la peça en brut no indica el seu forat.
- **Step height** i **Step depth**: grapes esglaonades. La peça descansa sobre l'esglaó, de manera que la cara d'un plat ajustat queda per sota de la peça en brut a una distància igual a l'altura de l'esglaó. Deixeu tots dos a 0 per a grapes llises.

## Plaques de fixació i mordasses modulars

**Add fixture plate…** afegeix una placa amb quadrícula de forats (d'utillatge): mida, pas entre forats, desplaçament del primer forat i rosca. Les posicions de la quadrícula s'anomenen com les cel·les d'un full de càlcul. La fila d'una placa ofereix **Add mod vise pair…**: un bloc de grapa fixa i un d'ajustable cargolats als forats triats de la quadrícula, amb **Place pair**. **Edit jaw block…** té **Set figures** i **Re-fit to stock**. En una placa importada se'n pot detectar la quadrícula. Les plaques integrades es dibuixen sòlides (amb els forats omplerts), que és l'opció segura per a les comprovacions. MCP: `add_fixture_plate`, `set_fixture_plate`, `add_mod_vise_pair`, `place_on_plate`, `detect_plate_grid`, `get_plate_grid`.

## Utillatges importats i la biblioteca

**Import fixture…** llegeix un fitxer de malla o STEP com a utillatge. Els passos per a un model d'un fabricant (comprovació de les unitats, orientació, col·locació) són a la [pàgina d'utillatges de fabricants](https://github.com/NeoTech/Camcraft/blob/main/docs/user-guide/vendor-fixtures.md). **Save fixture to library…** desa un utillatge (demana confirmació abans de substituir una entrada amb el mateix nom) i **Insert from library…** en col·loca un de desat en una altra estacada o document. MCP: `add_fixture`.

Les finestres de la biblioteca mostren el fitxer de la biblioteca a la part superior i mantenen els botons en un peu fix. **Save fixture to library** té una casella per a cada utillatge de l'estacada, una opció **Placed by** (**Model origin** o **Bottom centre**) i una **Note** opcional. **Insert from library** llista els utillatges desats amb el seu nombre de facetes i la seva nota, i demana la referència (X, Y, Z i tres girs) on va l'utillatge dins l'estacada. Les preguntes **Replace in the library** i **Delete from the library** s'obren sobre la finestra: una supressió modifica el fitxer de la biblioteca i no es pot desfer. La tecla Enter no respon cap de les dues preguntes; feu clic a **Replace** o a **Delete**; Cancel o Escape mantenen la finestra oberta i només descarten la pregunta.

Col·loqueu un utillatge des de la seva fila amb **Place…** (X, Y, Z i guinyada) o amb **Locate part…**, que fa coincidir una cara o un vèrtex de la peça amb una cara o un vèrtex de l'utillatge (d'una a tres relacions de posició, com ara un fons, una grapa i un topall). Una col·locació que posa la peça, o la peça en brut, dins de l'utillatge dona un avís que anomena tots dos i un punt proper al solapament. És un avís, no un rebuig, perquè sovint una mordassa es dibuixa tancada sobre una peça nominal.

## Amarratge en tornejat

Un plat és un accessori integrat (vegeu més amunt) o un utillatge importat o de la biblioteca. Deixeu **Fixed (does not turn with the part)** desactivat per a un plat, que gira amb la peça. Activeu-lo per a un contrapunt o una taula, que es queda quieta mentre un eix rotatiu gira la peça i es comprova en el sistema de referència de la màquina.

Una estacada de torn o de màquina de tornejat i fresat (eines motoritzades) també té **Workholding max rpm** a la pàgina Setups (**Apply rpm** / **Clear rpm**), el màxim nominal del plat o de la pinça. Es respecta d'aquesta manera:

- La velocitat de tall constant (G96) es limita al més baix dels màxims de la màquina, de l'eina i de l'amarratge.
- Una operació a rpm constants (G97) que superi aquest màxim es rebutja al postprocessador, i mai no es retalla sense avisar: el tall es va planificar a aquestes rpm, de manera que la correcció és cosa vostra.
- El gir de la peça sobre l'eix C (eines motoritzades) s'avalua comparant la velocitat de l'eix C de la màquina amb el límit.

MCP: `set_workholding_max_rpm`.

El cos d'un portaeines de torn també s'avalua respecte de l'amarratge de l'estacada: les grapes del plat, que giren amb la peça, i l'acer que es queda quiet, com ara un contrapunt o una lluneta fixa. Quan un 4t eix que gira la peça al voltant de X la posiciona en un angle, el postprocessador comprova que la peça en gir passi lliure de la cara on està cargolat l'eix rotatiu i dels utillatges fixos situats al llarg d'aquesta. Un impacte fa que es rebutgi el postprocessador amb un missatge que anomena l'element, i l'acer fix que la comprovació de gir no pot llegir s'indica com a no avaluat.

## Fresadora router i plasma

CamCraft no té cap model de taula de buit ni de taula de làmines. Per a una xapa plana en una fresadora router, [Sheet job](@/guide/check-and-post/machines.md) indica la xapa, on és el zero de Z (la cara superior de la xapa o el tauler de sacrifici), fins on pot entrar el tall passant dins del tauler de sacrifici i la distància de seguretat sobre les brides. Els utillatges són acer que cal evitar, de manera que un cargol o una brida es poden modelar com a utillatge importat o d'accessori, i res no us subjecta la xapa.

## Quan canvia la peça en brut

Un utillatge s'ajusta a la peça en brut una sola vegada. No es mou quan més tard canvieu la mida o la posició de la peça en brut. Si aleshores una mordassa, unes barres paral·leles, una placa, un bloc o un plat queden separats de la peça en brut o a dins d'ella, la targeta Issues diu quin és i en quina mesura, i el postprocessador queda bloquejat. Premeu **Seat on the stock**, o **Part hangs here** si res no sosté la peça per sota i les grapes l'aguanten. Quan la peça en brut ha quedat del tot fora de l'única mordassa o de l'únic bloc, la fila dona la distància: torneu a ajustar l'utillatge a la peça en brut, o moveu-lo allà. Un plat que no es pot tancar sobre la peça en brut nova, com ara sobre un bloc rectangular, també bloqueja el postprocessador: feu servir un plat o una peça en brut que s'hi ajusti, o mostreu les grapes reals amb un utillatge importat. El seient d'un utillatge importat o dibuixat no es comprova aquí: comproveu-lo vosaltres.

## Utillatges que recolzen els uns sobre els altres

A la màquina, un bloc o una mordassa recolza sobre el que té a sota. Quan el model mostra una separació entre un utillatge de sota de la peça i l'utillatge que té a sota, el de baix queda més amunt a la màquina que al model, i un tall el podria atènyer. Aleshores el postprocessador queda bloquejat: "is modelled 2.000 mm over fixture ... and stands on nothing" (l'utillatge està modelat per sobre d'un altre i no recolza sobre res). **Issues** mostra la mateixa línia. Corregiu les altures amb **Place…**. Si la separació també hi és a la màquina, premeu **Gap is right**. Aquesta resposta només val per a aquesta distància: una altra separació torna a preguntar. Quan una malla té massa cares per llegir-les, el missatge indica cada utillatge que no s'ha avaluat: compareu aquestes altures amb la màquina abans de confirmar. L'utillatge més baix recolza sobre la taula i no necessita cap resposta. Un passador, un cargol o una femella que només penja de la placa no sosté res: aleshores el missatge diu que l'utillatge "rests only on" (només recolza sobre) aquest element, "which is not shown to stand" (del qual no es mostra que recolzi). Només compta un contacte pla i horitzontal. Una barra rodona, un bloc en V o una falca "touches ... on a line or a slope only" (només toca en una línia o en un pendent) o mostra una distància, també quan la seva altura és correcta: compareu-la amb la màquina i premeu **Gap is right**. Una brida amb aire a sota no s'avalua. MCP: `confirm_fixture_gap`.

## Segones estacades

**New setup** amb **Carry stock and WCS over** activat copia la peça en brut i el decalatge d'origen; torneu a col·locar la còpia per descriure la nova subjecció. Una estacada que té com a peça en brut el que ha deixat l'estacada anterior comprova els seus utillatges respecte d'aquest cos traslladat. Una grapa de mordassa o una brida situada dins del material que l'estacada anterior ha deixat dret es rebutja: l'utillatge de l'estacada "stands inside the stock carried from" (queda dins de la peça en brut traslladada de) l'estacada anterior, així que moveu l'utillatge o torneu a comprovar la subjecció.

**Fit to the stock**, **Open to stock** i els ajustos de les barres paral·leles de suport, del plat i de la mordassa modular també fan servir aquest cos traslladat. Quan la primera estacada ha fet el refrontat de la part superior i la segona volteja la peça, la mordassa queda sota el costat refrontat i les grapes es tanquen sobre el que hi ha entre elles. Si una operació de l'estacada anterior no està actualitzada, l'ajust es rebutja amb un missatge que anomena l'operació: genereu-la primer, o col·loqueu la mordassa per posició.

Una mordassa integrada en una estacada d'aquest tipus ha d'estar situada d'acord amb aquesta peça en brut. La peça ha de recolzar sobre el fons de la mordassa, o sobre barres paral·leles que s'aguantin sobre el fons, i les dues grapes l'han de tocar. Si no és així, la targeta Issues diu què és incorrecte i en quina mesura, la comprovació d'utillatges (Fixture check) no se supera i el postprocessador queda retingut. Hi ha dues respostes:

- **Seat on the stock** mou la mordassa amb les seves barres paral·leles i tanca les grapes, en un sol pas de desfer. Res no es mou abans que el premeu.
- **Part hangs here** indica que res no sosté la peça per sota i que les grapes l'aguanten a aquesta alçada, per exemple perquè heu tret les barres paral·leles. Només cobreix l'alçada. Quan canvien la peça en brut, les grapes, les barres paral·leles o la mordassa, CamCraft ho torna a preguntar.

Una peça que recolza sobre una placa, un bloc o barres paral·leles sense mordassa ha de tocar un d'aquests elements. Una brida o un topall sobre la placa no canvia això. El fons de l'allotjament d'una grapa mecanitzable també compta. CamCraft encara no comprova sobre què s'aguanten els utillatges: quan una mordassa o un bloc és sobre una placa amb una separació, el postprocessador us diu que comproveu aquestes alçades.

Quan l'estacada anterior ha separat la peça del seu marc amb un tall, només queda subjecte el tros que conté la peça. El marc encara forma part de la peça en brut de l'estacada: doneu a l'estacada la seva pròpia peça en brut per subjectar-la on era el marc. El recolzament d'una mordassa importada no es comprova, i el postprocessador ho diu. Compareu el model amb la màquina i premeu **I checked the seat**: la línia desapareix fins que canviï la peça en brut, una peça o un utillatge. Una barra rodona que està ajaguda i s'ha tallat en una estacada anterior té la mateixa resposta, perquè els seus costats rodons només es coneixen amb una precisió d'aproximadament mig mil·límetre. El que queda més separat es reté i se n'indica la distància. MCP: `seat_fixture`.

Les grapes mecanitzables per a l'operació 2 són un accessori de la segona estacada. Vegeu [Estacades](@/guide/set-up/setups.md).

## Rebuigs habituals

| Heu fet | Veieu | Solució |
|---|---|---|
| Una eina o un portaeines arriba a tocar un utillatge | la línia de problema del control previ `<operation>: <hit>`, que anomena el moviment i l'acer colpejat | moveu l'utillatge, o canvieu la trajectòria de l'eina o l'eina |
| No es pot avaluar un utillatge (una malla oberta) | l'utillatge s'avalua per la seva capsa envoltant, que en cas de dubte dona un impacte | repareu la malla, o accepteu la capsa |
| Heu col·locat un utillatge dins de la peça o de la peça en brut | avís: la peça "would sit inside the fixture" (quedaria dins de l'utillatge), o la peça en brut "would sink into the fixture" (s'enfonsaria dins de l'utillatge) | torneu a col·locar-lo o a definir les relacions de posició |
| Postprocessat amb un utillatge dibuixat dins de la peça o dins de la peça en brut sense tallar | l'utillatge "is drawn inside" (està dibuixat a dins de) la peça o la peça en brut, amb un punt | poseu l'utillatge on és a la màquina, o corregiu-ne la mida, el model o la peça en brut |
| Utillatge d'una estacada posterior dibuixat en una zona de la peça en brut que una estacada anterior pot haver tallat | "not checked for steel inside the work" (no s'ha comprovat si hi ha acer dins de la peça), amb l'utillatge i la peça en brut | assegureu-vos que l'utillatge és on la peça en brut s'ha eliminat tallant |
| Grapa del plat dins de la peça en brut d'una estacada amb material traslladat | l'utillatge "stands inside the stock carried from" (queda dins de la peça en brut traslladada de) l'estacada anterior | moveu l'utillatge |
| Un utillatge està modelat sobre una separació | l'utillatge "is modelled N mm over fixture ... and stands on nothing" (està modelat per sobre d'un altre utillatge i no recolza sobre res) | corregiu les altures, o premeu **Gap is right** a Issues |
| Mordassa ajustada abans que l'estacada anterior refrontés el costat on ella recolza | "the stock that 'NAME' leaves starts N mm over its floor" (el material en brut que deixa 'NAME' comença N mm per sobre del seu fons) | **Seat on the stock** a la seva fila a Issues |
| Heu canviat la peça en brut després d'ajustar la mordassa | "the stock starts N mm over the parallels" (la peça en brut comença per sobre de les barres paral·leles), o "a jaw stands N mm off the stock" (una grapa queda separada de la peça en brut) | **Seat on the stock** a la seva fila a Issues |
| Ajust en una estacada amb operacions anteriors no actualitzades | el material en brut que deixa l'estacada anterior "is not known" (no es coneix) | genereu aquesta operació i torneu a fer l'ajust |
| G97 per sobre del valor nominal del plat | "turns the work at N rpm (G97), over setup 'NAME''s workholding maximum of M rpm" (gira la peça a N rpm, per sobre del màxim d'amarratge de M rpm de l'estacada 'NAME') | reduïu les rpm de l'eina, o indiqueu el valor nominal real del plat |
| Gir de l'eix C per sobre del valor nominal, o cap velocitat de l'eix C indicada | "turns the work on the C axis ... over setup 'NAME''s workholding maximum" (gira la peça sobre l'eix C ... per sobre del màxim d'amarratge de l'estacada 'NAME'), o "the machine states no C rate" (la màquina no indica cap velocitat de l'eix C) | indiqueu el valor nominal real del plat o la velocitat de l'eix C de la màquina |
| Heu editat l'obertura d'un utillatge importat | "is not a built-in vise (an imported fixture has a fixed shape)" (no és una mordassa integrada: un utillatge importat té una forma fixa) | modeleu l'obertura que fareu servir, o utilitzeu una mordassa integrada |
| Un límit inferior a 1 rpm o superior al topall màxim | "a workholding maximum must be at least 1 rpm" (el màxim d'amarratge ha de ser com a mínim d'una rpm) | escriviu un valor nominal real |

## Omès

El tall de grapes mecanitzables i els punts de contrapunt no tenen un model propi a CamCraft. Un voladís més curt que la fondària d'una mordassa només es manifesta com un impacte del portaeines o de l'eina contra la grapa, no amb un missatge propi.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fset-up%2Fworkholding.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fset-up%2Fworkholding.md&language=ca&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
