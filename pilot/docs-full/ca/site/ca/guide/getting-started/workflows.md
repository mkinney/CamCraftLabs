+++
title = "Fluxos de treball habituals"
description = "Procediments per tasques, des del planejat d'un bloc fins a tornar a postprocessar per a una altra màquina."
weight = 4
aliases = ["guide/workflows/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/workflows.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Procediments breus, un per tasca. No són una referència: cadascun enllaça la pàgina que explica la pantalla a fons. Tots els procediments acaben igual: {{ <icon name="act-simulate" /> }} **Simulate**, {{ <icon name="tree-stock" /> }} **Deviate** i després {{ <icon name="act-post" /> }} **Post**, que, si alguna cosa no és segura, es nega a continuar i n'indica el nom (vegeu [Com llegir un rebuig](@/guide/reference/refusals.md)). Que el postprocessador doni el vistiplau no és cap garantia; llegiu el programa i feu-ne una prova en buit ([Postprocessament](@/guide/check-and-post/posting.md)).

Les receptes fan servir una peça de mostra: `testdata/models/Milling-test.step` al repositori, un model STEP petit. Qualsevol peça STEP vostra funciona igual.

Totes les receptes comencen igual: {{ <icon name="folder-open" /> }} **Model** per importar la peça, {{ <icon name="tree-stock" /> }} **Stock** per descriure el bloc, {{ <icon name="tree-wcs" /> }} **Origin** per col·locar el decalatge d'origen, {{ <icon name="tools" /> }} **Tools** > **New tool…** per crear les eines de tall ([Primera execució](@/guide/getting-started/first-run.md)).

## Refrontat de la cara superior del material en brut

1. A la pàgina **Stock** trieu Box i feu servir **Fit to Models** perquè el bloc cobreixi la peça. Fit to Models aplica primer l'eix, la forma, la posició i el gir del material en brut que heu preparat a la pàgina, de manera que no cal que feu clic a Apply abans. Cada cara de la caixa té el seu propi excedent: doneu a la cara superior el material addicional que vulgueu eliminar amb el refrontat.
2. Creeu una fresa plana o de refrontat a **Tools** > **New tool…**, més gran que l'amplada de passada que vulgueu.
3. Afegiu **Face** a la pestanya **2D**. Talla des de la part superior del material en brut fins a la part superior de la peça, en passos de 0.5 mm. Per canviar-ho, feu servir **Cut Z** i, sota **Levels**, **Stepdown** a **Heights**. A **Passes**, definiu **Stepover (Y spacing)**.
4. Feu clic a **Generate** i després a **Simulate**: l'eina ha de netejar tota la part superior del material en brut. **Deviate** mostra el material que quedi.

Més informació: [Operacions](@/guide/operations/_index.md).

## Esquadrar un bloc en dues estacades

1. Prepareu el primer costat com s'ha explicat més amunt: **Face** i després **Contour** al voltant de l'exterior, deixant el material en brut que vulgueu conservar per a la passada final.
2. Setup > **Setups** > **New setup**, amb **Carry stock and WCS over** marcat. La nova estacada comença a partir d'una còpia del material en brut i del decalatge d'origen de la primera.
3. Torneu a col·locar el material en brut i el decalatge d'origen per descriure el bloc girat (la pàgina Settings de l'estacada té l'alineació, inclosos els girs com ara **Flip over X**).
4. A la pàgina Settings de la nova estacada, definiu com a origen del material en brut allò que deixa la primera estacada, de manera que la verificació vegi el bloc refrontat i perfilat.
5. Afegiu **Face** fins al gruix final. **Generate**, **Simulate**.
6. **Post** escriu el programa de cada estacada. CamCraft rebutja un material en brut traspassat que no pot verificar, per exemple entre estacades en màquines diferents.

Més informació: [Estacades](@/guide/set-up/setups.md).

## Caixera i contornejat d'una peça 2D

1. Importeu el model STEP i definiu el material en brut com s'ha explicat més amunt.
2. Afegiu **Pocket** a la pestanya **2D**. A **Geometry**, trieu la cara del fons de la caixera o el seu llaç a la finestra gràfica (un clic selecciona tota la cara).
3. A **Heights** definiu **Bottom Z** al fons de la caixera i definiu **Stepdown** sota **Levels**. A **Passes** definiu **Stepover** i **Stock to leave** perquè el desbast deixi material per a una passada d'acabat.
4. Feu clic a **Generate**. Afegiu una segona **Pocket** o un **Contour** sobre la mateixa geometria amb **Stock to leave** a zero per a la passada d'acabat, i **Contour** al voltant de l'exterior de la mateixa manera. Per a l'acabat d'una paret amb una sola eina, també podeu activar **Finish in this operation** a **2D Contour** (**Passes** -> **Finish allowance**, **Finishing passes** i **Spring passes**) en lloc d'afegir una segona operació; mantingueu separades l'operació de desbast i la d'acabat sempre que necessiteu una eina diferent, una estratègia d'entrada diferent o una passada d'acabat de **Pocket** separada.
5. **Simulate** i **Deviate**; els botons **Frame gouge** i **Frame rest** porten la vista als pitjors punts.

## Trepatge i roscatge amb mascle d'un patró de forats

1. Afegiu **Drill** a la pestanya **Drill**. Feu clic a **Detect holes** per trobar els forats del model, o trieu els forats vosaltres mateixos: feu clic a **Pick holes** a la pestanya Geometry, després feu clic a la paret o a la vora rodona d'un forat a la vista per afegir-lo, i feu clic en un forat de la llista per treure'l. Cada selecció és un pas de desfer. Els clics funcionen en el mode de selecció Models per defecte, i el segon clic d'un doble clic no torna a treure el forat. Feu clic a **Stop picking holes** quan hàgiu acabat. Mandrinat i Rosca tenen el mateix botó; mitjançant MCP, `add_picked_hole` i `remove_picked_hole` fan el mateix.
2. Trieu el cicle (**Cycle**): punteig, trepatge, trepatge per passos, trepatge profund o roscatge amb mascle. Per al trepatge per passos, definiu **Peck depth**.
3. Afegiu una operació per eina: primer una broca de centrar, després la broca i després un mascle de roscar (o una operació **Thread** a la pestanya **2D** per fresar la rosca).
4. **Generate** cadascuna, **Simulate** i **Post**. El roscatge rígid amb mascle necessita una màquina que declari que l'admet; una màquina que no l'admet es rebutja, i el missatge en diu el nom.

## Xamfrà i desbarbat d'arestes

1. Afegiu **Chamfer** a la pestanya **2D** per a les arestes que trieu, o **Deburr** a la pestanya **3D** per matar totes les arestes.
2. Feu servir una eina de xamfrà o una fresa de punta esfèrica petita; definiu-ne la mida a **Tools**.
3. **Generate** i després **Deviate** per comprovar el matat d'arestes respecte del model.

## Desbast i acabat 3D d'una superfície

1. Afegiu **Adaptive** a la pestanya **2D** o una estratègia de desbast 3D sota **3D Pocket**, amb **Stock to leave** a **Passes** per a l'acabat.
2. Afegiu **3D Finish** i trieu una estratègia (paral·lel, escaló constant entre passades, contornejat a Z constant, passada pels racons interiors i altres). Feu servir una fresa de punta esfèrica.
3. Per al mecanitzat del material restant, feu servir l'opció **Rest roughing** a l'operació de desbast perquè treballi sobre el que ha deixat l'operació anterior.
4. **Generate** cadascuna, **Simulate**, **Deviate**: busqueu primer talls no desitjats dins de la peça i, en segon lloc, material restant.

## Tornejar una peça senzilla en un torn

1. Feu clic al botó de mode de màquina situat al costat de les pestanyes de la cinta i trieu **Turning**. Ara la cinta inclou la pestanya **Turn**.
2. Definiu el material en brut com un cilindre i el decalatge d'origen al plat o a la cara.
3. Afegiu **Facing**, **Profile Rough**, **Profile Finish**, **Groove Rough**, **Threading** i **Part**, en aquest ordre, cadascuna amb la seva pròpia eina.
4. **Generate** cadascuna per ordre, **Simulate** i després **Post** amb el postprocessador Fanuc Lathe.

## Tall d'una peça de xapa

En una fresadora router: seguiu la guia completa pas a pas a [La vostra primera peça amb router](@/guide/getting-started/first-router-part.md) (Sienci AltMill 4x4, grblHAL, cantonada `G54`, `Drill`, `2D Pocket` i `2D Contour` amb petits ponts de subjecció — **Tab count**, **Tab width** i **Tab height** sota **Passes** — més notes sobre el RichAuto DSP A11 per a routers de taller).

En una taula de plasma: feu clic al botó de mode de màquina i trieu **Plasma cutting**, afegiu un **Plasma Profile** i definiu **Compensation** i **Direction** a la seva pàgina. Creeu l'eina de torxa amb **Kerf width**; **Pierce height** és a la pàgina de l'operació.

**Simulate** i **Post** com de costum.

## Tornar a postprocessar una tasca per a una altra màquina

1. Obriu la pàgina **Machine** de l'estacada i **Load machine (.mch)**, o trieu una altra màquina, i després trieu-ne el postprocessador a la pàgina **Post**.
2. Torneu a generar les operacions desactualitzades (**Regenerate all stale**, o **Generate** a cadascuna).
3. **Post**. Llegiu què es rebutja: un rebuig per límit de màquina anomena l'eix o el paràmetre i el límit. Corregiu l'estacada, no el límit.

## Utilitzar la biblioteca d'eines

**Tools** pot exportar una biblioteca (**Export library…**) i **Import library…** en torna a llegir una, de manera que les eines es reutilitzen entre tasques.

## Desar una disposició de panells

Obriu **View > Panels > Panel setups...** després d'organitzar els panells. Introduïu un nom i trieu **Save current setup**. Trieu **Load** al costat d'una disposició desada per restaurar-la, o **Delete** per eliminar-la. **Reset layout** torna a la disposició per defecte.

La disposició desada conserva els panells oberts, les mides de les divisions, l'ordre de les pestanyes, les pestanyes actives, els panells replegats i les posicions de les finestres flotants.

No necessiteu una configuració desada per mantenir els panells on els heu posat. Quan CamCraft es tanca, conserva la disposició d'aquell moment, i la següent arrencada s'obre amb ella: un panell Properties que hàgiu mogut a l'esquerra, sota el Browser, continua allà. **Open with the panels as they were at the last close** està activat per defecte. Desactiveu-lo per començar amb la disposició per defecte. Un restabliment (**Reset layout**, o **Reset to default** en aquesta finestra) abans de tancar dona la disposició per defecte a la següent arrencada. Si no es pot llegir la disposició de l'últim tancament, s'utilitza l'última configuració que heu desat o carregat, o, si no, la disposició per defecte, i la línia d'estat en diu el motiu.

Les configuracions de panells són paràmetres de l'aplicació desats a `panel-setups.json`, separats del projecte. Carregar una disposició canvia l'estat de la vista i no entra a l'historial de desfer.

## Encara no

La importació d'una biblioteca d'eines des d'un altre sistema i un mode de màquina router (els petits ponts de subjecció ja funcionen avui en un Contour de fresadora) no es descriuen aquí perquè encara no són a `main`.

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Fworkflows.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Fworkflows.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
