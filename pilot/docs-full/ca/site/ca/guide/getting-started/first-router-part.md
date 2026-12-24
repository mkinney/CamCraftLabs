+++
title = "La vostra primera peça al router"
description = "Programeu una peça de tauler a la Sienci AltMill 4x4 (grblHAL) i prepareu la sortida per a routers de taller RichAuto DSP A11."
weight = 5
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/first-router-part.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

Aquesta guia recorre una feina de router CNC sobre tauler, des de la definició del material en brut a l'estacada fins a un fitxer `.nc` comprovat, amb el perfil de màquina **Sienci AltMill 4x4** de CamCraft i el postprocessador **grblHAL** integrat (`assets/posts/grblhal.cps`), i hi afegeix notes de taller per als routers **RichAuto DSP A11** amb comandament de mà.

Projecte d'acompanyament al repositori: `examples/first-router-part.camproj` (placa de suport de `140 × 100 × 12 mm` centrada en un material en brut de tauler de `200 × 160 × 12 mm`). Podeu obrir-lo a l'aplicació amb **Open**, o executar-lo sense interfície gràfica tal com explica la [guia de la CLI](@/guide/automate/cli.md):

```text
camcraft-cli process examples/first-router-part.camproj -o first-router-part.nc
```

## Pas a pas: d'un dibuix 2D a un programa de router

Les seccions següents expliquen amb detall la peça del projecte d'acompanyament. Els mateixos passos serveixen per a qualsevol peça de tauler tallada a partir d'un dibuix 2D:

1. **Prepareu el tauler i la màquina.** Carregueu el vostre router (per exemple **Tormach 24R** o **Sienci AltMill 4x4**), definiu a la pàgina **Stock** un material en brut **Box** que coincideixi amb el gruix i les mides del tauler, i importeu el perfil DXF 2D sobre la part superior del material en brut.
2. **Talleu el contorn amb ponts de subjecció.** Afegiu una operació **2D Contour** a la cadena del perfil exterior, trieu una fresa plana (per exemple `EM-0400-2FL`) i, a la pestanya **Passes**, definiu **Tab count**, **Tab width** i **Tab height** perquè la peça quedi subjecta al tauler a la passada del fons. Els ponts estan actius quan `Tab count` és més gran que `0`; no hi ha cap interruptor a part. Feu clic a **Generate** i inspeccioneu la trajectòria de l'eina a la vista.
3. **Executeu el postprocessador i proveu en buit.** Feu clic a **Post** per escriure el fitxer de codi G per al control numèric del router. Feu sempre una prova en buit, per sobre del tauler de sacrifici, abans de tallar material.

## Màquina, material en brut de tauler i G54 a la cantonada

1. **Seleccioneu el perfil del router i el postprocessador.** Obriu el selector de màquines i trieu **Sienci AltMill 4x4** (`X ±1260 mm`, `Y ±1248 mm`, `Z ±170 mm`, capçal `1200–24000 RPM`). Definiu com a postprocessador **grblHAL** (`grblhal.cps`). Vegeu [Màquines](@/guide/check-and-post/machines.md) per saber com CamCraft modela els routers dins del tipus de màquina `mill`.
2. **Definiu el material en brut de tauler (`Setup > Stock`).** Feu servir un material en brut `Box` de `200 × 160 × 12 mm` al voltant del model de `140 × 100 × 12 mm`. Això deixa als quatre costats una vora de subjecció de `30 mm` per a brides perimetrals, cargols de llautó o cinta de doble cara sobre el tauler de sacrifici d'MDF.
3. **Modeleu les brides si són a prop d'un tall.** CamCraft encara no té cap generador específic de taulers de sacrifici, taules de buit ni brides per a routers: modeleu les brides físiques com a utillatges (vegeu [Subjecció de la peça](@/guide/set-up/workholding.md)) o mantingueu l'altura de reculada prou per sobre dels caps dels elements de fixació.
4. **Definiu un decalatge d'origen a la cantonada (`G54`).** A **Setup > Origin**, situeu `G54` a la **cantonada superior frontal esquerra** del material en brut de tauler (`X = -100`, `Y = -80`, `Z = 12` en coordenades del document). Al codi G generat (`G54`), totes les coordenades X/Y es mantenen positives dins de `0..200 mm × 0..160 mm`. Les profunditats de tall són negatives respecte a la part superior del tauler: el contornejat arriba a `-12 mm`, i la broca arriba a `-14.803 mm` per travessar (`1 mm` de sortida del diàmetre complet més `1.803 mm` de la punta de broca de `118°`, per sota del material en brut de `12 mm`). Això correspon a una placa de presa de zero Z de cantonada o a un disc de zero recolzat sobre el tauler. Vegeu [Unitats i coordenades](@/guide/reference/units-and-coordinates.md) per a més informació sobre l'orientació del WCS.

## Selecció d'eines (fresa cilíndrica plana i broca)

Obriu **Setup > Tools** i afegiu dues eines del catàleg:

- **Fresa cilíndrica plana (`EM-0600-4FL`):** diàmetre `6 mm`, radi de cantonada `0 mm`, longitud dels llavis `15 mm`, diàmetre del mànec `8 mm`, `9500 RPM`, avanç `1800 mm/min`. L'extrem pla talla el fons de la caixera i el perfil exterior amb la mateixa eina. Compareu sempre la longitud útil dels llavis amb el gruix del tauler abans de tallar el perfil: aquí els llavis de `15 mm` superen amb marge el tauler de `12 mm`, mentre que un tauler de `18 mm` empenyeria el mànec, més ample, de `8 mm` contra la paret de material en brut sense tallar i provocaria un rebuig per llargada útil.
- **Broca (`DR-0600`):** broca helicoidal de `6 mm` (longitud dels llavis `18 mm`, `7500 RPM`, avanç `620 mm/min`) per als quatre forats de muntatge de `Ø6.2 mm` a les cantonades. La broca helicoidal fa els forats passants abans que els talls de fresatge deixin la peça solta.

En fusta seca, MDF o contraplacat, definiu **Coolant = Off** a cada operació perquè el postprocessador no activi el refrigerant per inundació (`M8`). Vegeu [Eines](@/guide/set-up/tools.md) i [Estacades](@/guide/set-up/setups.md).

## Ordre de tall i operacions

Ordeneu les operacions de dins cap a fora perquè el tauler del voltant continuï subjectant rígidament la peça fins a l'últim tall (vegeu [Ordre de les operacions](@/guide/check-and-post/order-of-operations.md) i [Operacions 2D](@/guide/operations/operations-2d.md)):

1. **`Drill1` (Drill tab > Drill).** Feu clic a **Detect holes** sobre `router-part` per afegir els quatre forats passants mentre el tauler encara està completament sencer. Deixeu **Cycle** en `Auto` (el postprocessador `grblhal.cps` escriu un trepatge `G73` amb trencament d'encenall quan es defineix un increment de trepatge de `4 mm`), **Clearance** a `Top of stock + 15 mm`, **Retract** a `Top of stock + 5 mm` i **Coolant = Off**. Els forats passants detectats inclouen `1 mm` de sortida del diàmetre complet (més `1.803 mm` de la punta de broca de `118°`) per sota del material en brut de `12 mm`: el fons del trepatge al codi generat és `-14.803 mm` en `G54` (`G73 X53 Y50 Z-14.803 R0 Q4 F115` per al primer forat). Comproveu aquesta profunditat abans d'executar el trepatge.
2. **`2D Pocket1` (2D tab > Pocket).** Trieu la cara del fons del rebaix central de `50 × 30 × 4 mm` amb `EM-0600-4FL`. Feu servir l'estratègia `Waterline`, **Entry = Helix** (radi d'hèlix `1.2 mm`), amplada de tall `3 mm`, profunditat de passada `2 mm`, avanç de penetració `400 mm/min` i **Coolant = Off**.
3. **`2D Contour1` (2D tab > Contour — l'última, amb ponts de subjecció).** Trieu les cadenes d'arestes inferiors exteriors de `router-part` amb la mateixa fresa cilíndrica plana `EM-0600-4FL`, de manera que `Drill` -> `Pocket` -> `Contour` només requereixi un canvi manual d'eina (`T1 M6` -> `T2 M6`):
   - Mantingueu **Side = Outside** i la compensació de radi de l'eina **In computer** (`G40`).
   - Definiu **Top** com a `Top of stock (0 mm)`, **Bottom** com a `Bottom of stock (0 mm)` i **Stepdown** com a `4 mm` (tres passades en profunditat: `-4`, `-8`, `-12 mm`).
   - A la pestanya **Passes**, definiu els ponts de subjecció: **`Tab count = 4`**, **`Tab width = 8.0`**, **`Tab height = 3.0`**. A l'última passada a tota la profunditat, la fresa salta per sobre de quatre ponts de `8 mm` al perímetre, de manera que el suport acabat continua subjecte al tauler en lloc de desprendre's i anar contra la fresa.

## Simuleu, comproveu les distàncies de seguretat i executeu el postprocessador per obtenir `.nc`

Feu clic a **Simulate**, recorreu `Drill1` -> `2D Pocket1` -> `2D Contour1` i comproveu **Deviate**:

- Verifiqueu que hi ha `0` talls no desitjats dins de la peça i confirmeu que els quatre ponts de subjecció del perímetre continuen units al material sobrant exterior del tauler.
- Els petits arrodoniments interiors de cantonada de `3 mm` queden sense tallar dins de les cantonades vives de `90°` de la caixera (material sobrant que deixa una fresa cilíndrica rodona de `6 mm`, no un tall no desitjat dins de la peça).
- Comproveu la distància de seguretat tant del contornejat (`-12 mm` en Z a `G54`) com de la sortida de la broca (`-14.803 mm` en Z: `1 mm` de sortida del diàmetre complet més `1.803 mm` de la punta de broca, per sota del material en brut de `12 mm`). Confirmeu que el tauler de sacrifici permet aquesta penetració i que tots els cargols i altres elements de fixació queden lliures de les trajectòries del trepatge i del contornejat en tota la seva profunditat de tall.

Feu clic a **Post** (amb **grblHAL** seleccionat) per escriure `first-router-part.nc`. Un programa vàlid comença amb la capçalera mètrica de `grblhal.cps`, puja amb `G53 G0 Z0` abans de cada `T<n> M6`, executa `G54`, el trepatge per increments `G73` per a `Drill1`, l'entrada helicoidal per a `2D Pocket1` i les passades perimetrals amb ponts per a `2D Contour1`, i acaba netament amb `G53 G0 Z0` / `M30` (i no genera cap línia `G43`, `G49` ni `%`):

```gcode
(Sienci AltMill 4x4)
G21 G17 G90 G91.1 G94 G40 G80
(OPERATION: Drill1 - DRILL - G54)
G17 G90 G54 G40 G80
(T1 DR-0600 - DRILL D6)
G53 G0 Z0
T1 M6
S7500 M3
...
```

## Rebuigs habituals amb routers

Diverses barreres de seguretat protegeixen les feines de router abans que s'escrigui un fitxer `.nc` (vegeu [Postprocessament i verificació](@/guide/check-and-post/posting.md) i [Referència de rebuigs](@/guide/reference/refusals.md)):

- **Compensació de radi de l'eina `G41` / `G42`:** `grblhal.cps` rebutja la compensació Control o Wear amb un missatge que l'anomena (`control cutter compensation (G41/G42) is not supported by grblHAL - choose In computer`). Mantingueu seleccionat **In computer**.
- **Roscatge rígid (`G84`):** `grblhal.cps` rebutja els cicles de roscatge `G84` (`rigid tapping (G84) is not in grblHAL's G-code set`).
- **Falten les altures de seguretat o de reculada / `AfterOperation::Home`:** `grblhal.cps` rebutja una operació que no indiqui el pla de seguretat o el pla de reculada, i rebutja una acció `Home` després d'una operació.
- **Límits de velocitat de gir del capçal:** els valors de RPM superiors a `24000` (o els valors negatius o no finits) es rebutgen segons el rang del capçal de `Sienci AltMill 4x4`.
- **Palpació amb grblHAL:** `grblhal.cps` rebutja les operacions de palpació.
- **Abast del mànec i col·lisions amb la taula o els utillatges:** els retalls profunds que superen la `flute_len` útil amb un mànec més gros, o les trajectòries de l'eina que col·lideixen amb els utillatges o amb els límits de Z, no superen la verificació i bloquegen el postprocessament.

## Routers de taller amb RichAuto DSP A11

CamCraft inclou el postprocessador específic `richauto.cps` per a **RichAuto DSP A11**. Escriu fitxers `.mmg` mètrics. Els perfils de màquina de Laguna i Grizzly encara no s'inclouen; configureu i comproveu un fitxer de màquina per al vostre router. El programa de grblHAL anterior no és un programa de RichAuto.

El postprocessador de RichAuto fa servir per defecte una sola eina per programa. Un canvi manual dins d'un programa requereix l'opció `ReadT` del postprocessador, un comandament manual configurat en Read T i un fitxer de màquina que indiqui que els canvis d'eina són manuals. Seguiu aquestes pràctiques de preparació del control numèric, extretes dels manuals d'operador OEM públics de RichAuto DSP A11:

- **Formatació de la memòria USB (`FAT16` / `FAT32`) i noms de fitxer `8.3`:** formateu la unitat flaix USB com a **`FAT32`** (o `FAT16`; les unitats de `2–8 GB` solen ser les més fiables; eviteu exFAT o NTFS) i anomeneu tots els fitxers amb noms **`8.3`** estrictes, en majúscules ASCII i sense espais (per exemple, `DRILL1.MMG`, `MILL1.MMG`, `PART01.MMG`). Copieu els programes de més d'uns quants centenars de kilobytes des de `U-Disk` a la memòria interna del DSP (`512 MB`) abans de prémer l'inici, perquè les desconnexions USB no puguin aturar el moviment a mig tall.
- **Comproveu `G Code Setup` (`MENU -> Auto Pro Setup -> G Code Setup`):**
  - Establiu **`AbsCntr = Off`** perquè s'utilitzin centres d'arc incrementals (`I`/`J`, d'acord amb `G91.1`) en lloc d'interpretar `I`/`J` com a coordenades absolutes del centre, cosa que deforma els arcs petits i els converteix en cercles amplis.
  - Contrasteu `Read F`, `Read S`, `CodeHead`, `Read/Ign T`, `Read/Ign G54`, `Ign G49` i `Ign G40` amb el cablejat del vostre router abans de tallar el material en brut.
- **Calibreu la pastilla de palpatge de Z (`C.A.D Thickness`):** mesureu amb un peu de rei l'alçada en mil·límetres de la pastilla de palpatge d'alumini o llautó i deseu exactament aquesta xifra a **`MENU -> Machine Setup -> C.A.D Thickness`**. Desplaceu manualment X i Y fins a la cantonada frontal esquerra de la xapa (`G54` `(0, 0)`) i premeu **`XY→0`** per establir l'origen de treball X/Y. **`ORIGIN/OK`** torna a l'origen de treball existent; no estableix l'origen. Consulteu el [manual OEM de RichAuto A11, seccions 2.3 i 5.4.1](https://www.richautocontroller.com/wp-content/uploads/2023/08/DSP-A11-Manual.pdf). Col·loqueu la pastilla plana sobre la superfície de la xapa, sota l'eina (connecteu la pinça de massa si cal), i premeu **`ON/OFF + MENU`** per posar Z a zero automàticament (o bé palpeu amb un full de paper i poseu Z a zero manualment).
- **Feu servir un fitxer `.mmg` per a cada eina amb la configuració per defecte del postprocessador.** Desactiveu a CamCraft les operacions de l'altra eina, seleccioneu el postprocessador de RichAuto DSP A11 i genereu un fitxer d'**una sola eina** per a cada eina de tall: `DRILL1.MMG` per a `DR-0600` i després `MILL1.MMG` per a `EM-0600-4FL`. Comproveu la configuració del programa i del comandament manual pel que fa a l'origen de treball previst i la distància de seguretat abans de fer un **tall en buit** per sobre de la peça. Les condicions per a un canvi manual dins d'un mateix programa s'indiquen més amunt.

## Llista de captures de pantalla

La captura de la interfície sense pantalla (headless) està disponible. Encara cal capturar i comprovar les imatges de la guia següents:

- Caixa del material en brut (`200 × 160 × 12 mm`), model del suport i origen `G54` a la part frontal esquerra
- Rampa helicoïdal i passades concèntriques de contornejat a Z constant de `2D Pocket1` dins del rebaix central
- Trajectòria del perímetre de `2D Contour1` que mostra els quatre ponts de subjecció de `8 mm` a l'última passada
- Vista de l'eliminació de material amb `Simulate` + `Deviate` del suport acabat amb ponts de subjecció

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Ffirst-router-part.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Ffirst-router-part.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
