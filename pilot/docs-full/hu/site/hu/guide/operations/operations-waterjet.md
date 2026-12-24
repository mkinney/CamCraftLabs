+++
title = "Vízsugaras vágás"
description = "A Waterjet Profile művelet: vágórés, vágásirány, be- és kivezetések, tartófülek, a szükséges vízsugaras vágógép és posztprocesszor, valamint a leggyakrabban előforduló elutasítások."
weight = 7
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-waterjet.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a **Vízsugaras profil** referenciája; ez az egyetlen típus a [műveletek](@/guide/operations/_index.md) menüszalag **Waterjet** csoportjában. Magukról a lapokról és arról, hogy egy kattintás mit választ ki, az említett oldalon olvashat; arról, hogy egy elutasítás általában mit jelent, lásd: [Az elutasítások értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben (colos dokumentumban colban), az előtolások mm/min (in/min) egységben, az idők másodpercben értendők.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

## A gép, a szerszám és a posztprocesszor

**Vízsugaras vágógép.** A Waterjet Profile olyan felfogást igényel, amelynek gépe vízsugaras vágógép (lásd: [Gépek](@/guide/check-and-post/machines.md)).

**Fúvóka.** A szerszám egy **Waterjet nozzle**, amelynek átmérője a vágórés szélessége. Más szerszámtípust elutasít ("a waterjet profile mounts a waterjet nozzle, not a ... - its diameter is the kerf width" (a vízsugaras profilvágás vízsugaras fúvókát használ, nem más szerszámot; annak átmérője a vágórés szélessége)).

**Vízsugaras posztprocesszor.** Az általános ISO abrazív vízsugaras posztprocesszor (`waterjet-iso.cps`) csak vízsugaras vágógépekhez használható. Minden kontúrnál nyitja és zárja a vízsugarat, és a G2/G3 nélküli vezérlő számára az íveket egyenes szakaszokként is ki tudja adni. Ha a vízsugár-kezelő függvények (hook) nélküli posztprocesszor vízsugaras szakasszal találkozik, a posztprocesszor figyelmeztetései megnevezik azt ("... does not define onJetOn / onJetOff - use a waterjet post" (nem definiálja ezeket a függvényeket; használjon vízsugaras posztprocesszort)).

## Vízsugaras profil

{{ <icon name="op-waterjet-profile" /> }} ![A vízsugár útjának felülnézete a hulladékban lévő lyukasztási ponttól egy íves bevezetés mentén, majd a külső lemezprofil körül.](../../../operation-paths.svg#WaterjetProfile)

**Mire való:** alkatrészek kivágása sík lemezből: kontúronként egy átmenő vágás, a vágórés eltolásával a hulladék oldalra, a hulladékban induló bevezetésekkel, és úgy, hogy a lyukakat az alkatrészt leválasztó külső körvonal előtt vágja ki.

**Kijelölések:** a vágandó zárt kontúrok és nyitott vonalláncok, a Geometry lapon. Kijelölés nélkül a modell átmenő sziluettjét vágja ki.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Vágásrés szélessége | Fúvóka: a fúvóka átmérője |
| Geometry | Korrekció | In computer (eltolt pálya); vagy In control (a vezérlőben, G41/G42) |
| Geometry | Irány | Külső CW, furatok CCW; vagy Reversed: külső CCW, furatok CW |
| Geometry | Nyitott szakasz oldala | A középvonalon |
| Geometry | Ívek küldése egyenes szakaszokként | ki (bekapcsolva a vonalközelítés tűrése 0.01) |
| Magasságok | Biztonsági távolság (vízsugár kikapcsolva) / Lemez teteje / Lemez alja | a felfogásból |
| Fogások | Tartás tartófülekkel | ki |
| Ráállás / leállás | Ráállás/leállás alakja | Ív |
| Ráállás / leállás | Ráállás hossza / Leállás hossza | 3 / 2 |
| Előtolások | Fogás előtolása | 100 |
| Előtolások | Lyukasztási idő / Abrazív késleltetése | 1 / 0 |

**Vágórés.** A pálya a vízsugár középvonala: minden vágómozgás a vágórés felével tér el az alkatrésztől a hulladék oldal felé. Egyetlen átmenő vágás készül a lemez tetejénél; mélységi lépések nincsenek.

**Tartófülek.** A **Hold with tabs** beállítás **Tab width** szélességű, át nem vágott hézagokat hagy, amelyek az alkatrészt a lemezben tartják. Az **Automatic tabs** adott számú tartófület, vagy osztásközönként egy tartófület helyez el egyenletesen minden külső kontúr körül, az éles sarkoktól távol. Osztásköz megadásakor két tartófül között egyetlen fogás sem hosszabb az osztásköznél: ha egy tartófület el kell mozdítani egy sarokról, a CamCraft még egy tartófület ad hozzá. Egy tartófül-pozíció az X, Y koordinátájához legközelebbi kontúrt tartja. Egy kontúr-felülbírálás a pontjához legközelebbi kontúrnak saját automatikus tartófüleket ad, vagy egyet sem. A **Suppress an automatic tab** (Passes lap) kihagyja a megadott ponthoz legközelebbi automatikus tartófület, a tartófül szélessége és a vágásrés sugara összegén belül; a többi tartófül a helyén marad. Az olyan pontot, amely egyetlen automatikus tartófület sem jelöl meg, illetve az olyan két pontot, amely ugyanazt jelöli meg, megnevezve utasítja el. Az MCP `edit_operation` parancsa a listát így állítja be: `{"tabs": {"suppress": [[x, y]]}}`. Az **Automatic tabs start offset** (Passes lap) minden kontúr első automatikus tartófülét ennyivel tolja el a fogás mentén a leghosszabb él közepétől; a többi követi, a darabszám nem változik, és az eltolás körbefordul a kontúron. 0 (az alapértelmezés) esetén a tartófülek ott vannak, ahol mindig is voltak. Az MCP `edit_operation` parancsa ezt így állítja be: `{"tabs": {"start_offset": 10}}`.

**Sarokhurkok és túlvágás.** A [Plasma Profile](@/guide/operations/operations-plasma.md) műveletnél leírtakhoz hasonlóan az a külső sarok, amelynél a fogás a megadott vagy annál nagyobb szöggel fordul, háromszög alakú vagy íves hurkot kaphat a hulladékban, a **túlvágás** pedig minden zárt kontúrt a kezdőpontján túl is tovább vág. Ezek MCP-n keresztül állíthatók be (`corner_loops` és `overcut`), **In control** korrekció mellett a program elutasítja őket, és a vágásrés figyelembevételével az alkatrészhez és a szomszédaihoz képest ellenőrzi őket. A hely hiányában el nem férő hurkot lerövidíti, vagy megnevezve elutasítja.

**Be- és kivezetések.** A lyukasztás a hulladékban történik. Az a be- vagy kivezetés, amelynek nincs elég helye az alkatrész mellett, lerövidül, a szűk lyukat pedig a közepén lyukasztja ki.

**Előtolások.** Az anyaghoz és a lemezvastagsághoz tartozó vágási adatokat a fúvóka technológiai receptje alapján adja meg. Az alapértelmezett előtolás és lyukasztási idő csak biztonságos kiindulási érték.

**Gyakori elutasítások:** "waterjet profile: no contour to cut" (nincs vágandó kontúr); "waterjet profile: the sheet's bottom (...) stands above its top (...)" (a lemez alja a teteje fölött van); "the kerf width must be a positive number (it is ...)" (a vágórés szélessége pozitív szám kell legyen); "the cut feed must be a positive number (it is ...)" (a vágási előtolás pozitív szám kell legyen).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-waterjet.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-waterjet.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
