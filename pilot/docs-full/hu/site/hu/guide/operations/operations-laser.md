+++
title = "Lézervágás"
description = "A Laser Profile művelet: vágásrés, fogásirány, ráállások és leállások, tartófülek, teljesítmény, a szükséges lézervágó és a leggyakrabban előforduló elutasítások."
weight = 8
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-laser.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a **Lézerprofil** referenciája; ez az egyetlen művelettípus a [műveletek](@/guide/operations/_index.md) menüszalagjának **Laser** csoportjában. Magukról a lapokról és arról, hogy egy kattintás mit jelöl ki, lásd azt az oldalt; arról, hogy egy elutasítás általában mit jelent, lásd: [Az elutasítások értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben (coll alapú dokumentumban coll-ban), az előtolások mm/min-ben (in/min), az idők másodpercben, a teljesítmény a lézerforrás maximumának százalékában értendő.

A kék a művelet mozgásait, a szürke a munkadarabot mutatja. A vázlatos ábra nem generált NC-pálya, és nincs méretaránya.

## A gép, a szerszám és a posztprocesszor

**Lézervágó.** A Laser Profile olyan felfogást igényel, amelynek gépe lézervágó (géptípus: `laser`, lásd: [Gépek](@/guide/check-and-post/machines.md)).

**Lézerfej.** A szerszám egy **Laser head**, amelynek átmérője a vágásrés szélessége. A kezdő katalógusban megtalálható a `LZ-KERF-020` (0.2 mm vágásrés). Más szerszámtípust a program elutasít ("a laser profile mounts a laser head, not a ... - its diameter is the kerf width").

**A Grbl 1.1 Laser posztprocesszor.** A mellékelt `Grbl laser cutter (template)` gépsablon (a **Laser cutting** gépmód) a `Grbl 1.1 Laser` posztprocesszort nevezi meg, és lézervágó csak ezt az egy posztprocesszort kapja. Minden fogáshoz a következőket írja ki: gyorsmenet a lyukasztási pontra, lyukasztás állandó teljesítménnyel (`M3`, a lyukasztási idővel megegyező `G4` várakozási idővel; ha a lyukasztási idő 0, nincs várakozási idő), majd a fogás dinamikus teljesítménnyel (`M4`), végül `M5` a következő gyorsmenet előtt. Az S szó a teljesítmény: a teljes teljesítmény S1000, hacsak nem módosítja a `maxPower` posztprocesszor-beállítást. A program fejléce arra utasítja, hogy a futtatás előtt állítsa be a vezérlőn a `$32=1` értéket (lézer üzemmód), a `$30` paramétert pedig az előbbi teljesítményértékre.

A posztprocesszor a következőket megnevezve utasítja el: lézerteljesítmény nélküli szakasz (marási, plazma- vagy vízsugaras pálya), nem lézervágó gép, orsófordulatszám, hűtő-kenő folyadék, **In control** korrekció (G41/G42), Z irányban változó fogás, fúróciklus vagy más fix ciklus, valamint a megadott mozgástartományon kívüli fogás. A lézervágón használt más posztprocesszort megnevezve utasítja el. Az előgyártmány szimulációja nem értékeli a lézeres anyagleválasztást.

## Lézerprofil

{{ <icon name="op-laser-profile" /> }} ![Felülnézet: a sugár először a furatot vágja ki a benne lévő lyukasztásból indulva, majd a lemez külső körvonalát a hulladékban lévő lyukasztásból indulva.](../../../operation-paths.svg#LaserProfile)

**Mire való:** alkatrészek kivágása sík lemezből lézersugárral: kontúronként egy átmenő fogás, a vágásrés a hulladékoldalra eltolva, a hulladékban induló ráállások, és a furatok kivágása az alkatrészt leválasztó külső körvonal előtt. A fogás ugyanazokat a szabályokat követi, mint a [Waterjet Profile](@/guide/operations/operations-waterjet.md).

**Kijelölés:** a vágandó zárt kontúrok és nyitott vonalszakaszok, a Geometry lapon. Kijelölés nélkül a modell átmenő sziluettjét vágja ki. Forrásként egy teljes, elhelyezett DXF-profil is használható: a vázlat minden láncát az elhelyezésén keresztül olvassa be, a vágásrés a hulladékoldalon van (a külső körvonalon kívül, a furaton belül), és először a furatokat vágja ki. Az érvénytelen zárt hurkot megnevezve utasítja el. A DXF-profil kijelölt láncait továbbra is megnevezve utasítja el.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Vágásrés szélessége | Laser head: a lézerfej átmérője |
| Geometry | Korrekció | In computer (eltolt pálya); vagy In control (a vezérlőben, G41/G42) |
| Geometry | Irány | Külső CW, furatok CCW; vagy Reversed: külső CCW, furatok CW |
| Geometry | Nyitott szakasz oldala | A középvonalon |
| Geometry | Ívek küldése egyenes szakaszokként | ki (bekapcsolva a vonalközelítés tűrése 0.01) |
| Magasságok | Biztonsági távolság (sugár ki) / Lemez teteje / Lemez alja | a felfogásból |
| Fogások | Tartás tartófülekkel | ki |
| Ráállás / leállás | Ráállás/leállás alakja | Ív |
| Ráállás / leállás | Ráállás hossza / Leállás hossza | 2 / 1 |
| Előtolások | Fogás előtolása | 600 |
| Előtolások | Teljesítmény | 50 % |
| Előtolások | Lyukasztási idő | 0.5 |

**Vágásrés.** A pálya a sugár középvonala: minden forgácsoló mozgás a vágásrés felével távolabb halad az alkatrésztől, a hulladékoldalon. Egyetlen átmenő fogás készül a lemez tetején; mélységi lépések nincsenek.

**Tartófülek.** A **Hold with tabs** beállítás **Tab width** szélességű, át nem vágott hézagokat hagy, amelyek az alkatrészt a lemezben tartják. Az **Automatic tabs** adott számú tartófület, vagy osztásközönként egy tartófület helyez el egyenletesen minden külső kontúr körül, az éles sarkoktól távol. Osztásköz megadásakor két tartófül között egyetlen fogás sem hosszabb az osztásköznél: ha egy tartófület el kell mozdítani egy sarokról, a CamCraft még egy tartófület ad hozzá. Egy tartófül-pozíció az X, Y koordinátájához legközelebbi kontúrt tartja. Egy kontúr-felülbírálás a pontjához legközelebbi kontúrnak saját automatikus tartófüleket ad, vagy egyet sem. A **Suppress an automatic tab** (Passes lap) kihagyja a megadott ponthoz legközelebbi automatikus tartófület, a tartófül szélessége és a vágásrés sugara összegén belül; a többi tartófül a helyén marad. Az olyan pontot, amely egyetlen automatikus tartófület sem jelöl meg, illetve az olyan két pontot, amely ugyanazt jelöli meg, megnevezve utasítja el. Az MCP `edit_operation` parancsa a listát így állítja be: `{"tabs": {"suppress": [[x, y]]}}`. Az **Automatic tabs start offset** (Passes lap) minden kontúr első automatikus tartófülét ennyivel tolja el a fogás mentén a leghosszabb él közepétől; a többi követi, a darabszám nem változik, és az eltolás körbefordul a kontúron. 0 (az alapértelmezés) esetén a tartófülek ott vannak, ahol mindig is voltak. Az MCP `edit_operation` parancsa ezt így állítja be: `{"tabs": {"start_offset": 10}}`.

**Sarokhurkok és túlvágás.** A [Plasma Profile](@/guide/operations/operations-plasma.md) műveletnél leírtakhoz hasonlóan az a külső sarok, amelynél a fogás a megadott vagy annál nagyobb szöggel fordul, háromszög alakú vagy íves hurkot kaphat a hulladékban, a **túlvágás** pedig minden zárt kontúrt a kezdőpontján túl is tovább vág. Ezek MCP-n keresztül állíthatók be (`corner_loops` és `overcut`), **In control** korrekció mellett a program elutasítja őket, és a vágásrés figyelembevételével az alkatrészhez és a szomszédaihoz képest ellenőrzi őket. A hely hiányában el nem férő hurkot lerövidíti, vagy megnevezve elutasítja.

**Teljesítmény.** A teljesítmény a forrás maximumának százaléka: nagyobb, mint 0, és legfeljebb 100. Az oldal megnevezi a tartományon kívüli teljesítményt, a parancs pedig elutasítja azt.

**Előtolások.** A teljesítményt és az előtolást az anyaghoz és a lemezvastagsághoz a forrás fogásadatai alapján adja meg. Az alapértékek csak kiindulásként szolgálnak.

**Gyakori elutasítások:** "laser profile: no contour to cut" (lézerprofil: nincs vágandó kontúr); "laser profile: the power must be more than 0 and at most 100 % of the source's maximum (it is ...)"; "laser profile: the kerf width must be a positive number (it is ...)"; "laser profile: the sheet's bottom (...) stands above its top (...)".

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-laser.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-laser.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
