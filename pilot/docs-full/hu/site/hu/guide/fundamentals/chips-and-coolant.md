+++
title = "Forgácselvezetés és hűtő-kenő folyadék"
description = "A forgács eltávolítása a mély fogásokból, valamint a CamCraft által kiírt, hűtő-kenő folyadékra vonatkozó beállítások."
weight = 5
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/chips-and-coolant.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az elvek

**A forgácsnak el kell hagynia a fogást.** A mély zsebben vagy horonyban maradó forgács újra fogásba kerül. Ez felmelegíti az élt, megkarcolja a felületet, és a szerszám beszorulását okozhatja. A kockázat nő a mélységgel, keskeny hornyoknál (ahol a forgácsnak nincs hova távoznia) és tapadós anyagoknál.

**Mély zsebek és hornyok.** A teljes élhossz helyett korlátozott mélységű lépésekben vegye a fogást. A horonyban a forgács csak a szerszám forgácshornyán át tud távozni, ezért használjon könnyebb fogást, kisebb fogásmélységet vagy kevesebb élű szerszámot.

**Szakaszos mélyfúrás.** Mély furatnál a fúró a fúrási lépések között részben vagy teljesen visszahúzást végez, így a forgács eltávozik, és a hűtő-kenő folyadék eljuthat a hegyhez. A néhány átmérőnél mélyebb furatnál erre általában szükség van.

**Levegő, köd vagy elárasztás.** Az elárasztó hűtő-kenő folyadék hűt és kiöblíti a forgácsot, acélhoz és mély fogásokhoz megfelelő. A köd enyhébb. A levegősugár eltávolítja a forgácsot, és elkerüli, hogy a szakaszosan érkező hűtő-kenő folyadék hősokkot okozzon a keményfémen; alumíniumnál és műanyagoknál gyakori választás. A szerszámon keresztüli hűtő-kenő folyadék a mély furat aljánál, a szerszámhegynél juttatja ki a folyadékot.

## Mit tesz a CamCraft

- **Szakaszos mélyfúrás.** A fúró művelet **Cycle** beállítása a fúrási, menetfúrási és kiesztergálási ciklusok mellett kínálja a **Peck** lehetőséget forgácstöréshez, valamint a **Deep peck (full retract)** lehetőséget a fúrási lépések közötti teljes visszahúzáshoz. A lépés nagyságát a **Peck depth** adja meg. A **Dwell at bottom** azokra a ciklusokra vonatkozik, amelyek támogatják.
- A **Stepdown** korlátozza a szintenkénti mélységet a zsebekben és a hornyokban.
- A **Coolant** műveletenként választható: **Off**, **Flood**, **Mist**, **Air** vagy **Through tool**. A posztprocesszor a művelethez bekapcsolja a gép saját kódját. Az **Air** levegősugár, amely folyadék nélkül távolítja el a forgácsot. Ha a kiválasztott módhoz a gép nem ad meg kódot, például levegő egy levegőbejegyzés nélküli gépen, vagy szerszámon keresztüli hűtő-kenő folyadék egy ezzel nem rendelkező gépen, akkor ez megakadályozza a posztolást, és az üzenet megnevezi a módot; a rendszer nem ír ki találgatás alapján kódot. A hűtő-kenő folyadék módjait a gépfájl határozza meg; lásd: [Géptípusok](@/guide/check-and-post/machines.md). Az a gép, amelynek egyetlen hűtő-kenő közege a levegő, az új műveleteket **Air** beállítással indítja.
- **Az alapértelmezés a géptől származik.** Az új művelet azzal a hűtő-kenő folyadékkal indul, amelyet a gépfájlja alapértelmezettként ad meg. A Grbl, grblHAL, TinyG és Sienci AltMill routerek az új műveleteket **Off** beállítással indítják: a legtöbb hobbirouternek nincs elárasztó hűtő-kenő folyadéka, és az M8 lábuk gyakran nincs bekötve, vagy valami mást működtet. A Flood és a Mist továbbra is választható az olyan routeren, amely rendelkezik velük. Az a gépfájl, amely nem ad meg alapértelmezést, az új műveleteket **Flood** beállítással indítja, vagy ha nem ad meg elárasztást, akkor az első hűtő-kenő folyadékával. A művelet megtartja a benne tárolt hűtő-kenő folyadékot, így egy meglévő dokumentum ugyanúgy posztolható, mint korábban.
- **A dokumentum saját másolatot őriz a gépről.** Az ezen alapértelmezés bevezetése előtt mentett dokumentum az új műveleteket továbbra is **Flood** beállítással indítja. Az alapértelmezés átvételéhez válassza ki újra a gépet a gépválasztóban.

A CamCraft nem modellezi a forgácsot, ezért nem tudja megmondani, hogy egy horony el fog-e tömődni. Figyelje meg az első fogást.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fchips-and-coolant.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fchips-and-coolant.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
