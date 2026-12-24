+++
title = "Merevség, rezgés és lehajlás"
description = "Miért forgácsolnak rosszul a hosszú szerszámok, a vékony falak és a laza felfogások, és mit kell változtatni."
weight = 4
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/rigidity.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az elvek

**A szerszám hossza és átmérője.** A szerszám befogott konzolos tartóként hajlik: a lehajlás a kinyúlás köbével nő, és az átmérő negyedik hatványával csökken. Nagyjából az átmérő négyszeresét meghaladó kinyúlásnál a szerszám könnyebb fogásokat igényel, a körülbelül hatszorosán túl pedig jóval könnyebbeket. A lehajló szerszám kúpos falat forgácsol, így az alkatrész alul szélesebb marad, mint felül.

**Vékony falak és fenekek.** A vékony fal elhajlik a szerszám elől, visszarugózik, majd a szerszám újra belevág, ami rezgést, pontatlan méretet és durva felületet eredményez. A vékony fenék ugyanígy viselkedik axiális terhelés alatt.

**Hagyjon anyagot a merevséghez, és a simítást végezze utoljára.** Nagyoljon, amíg az alkatrész még vastag, merev tömb. Hagyjon simítási ráhagyást, és a vékony elemeket egy utolsó, könnyű fogással munkálja méretre, lehetőleg több sekély fogásban, hogy a falat a szerszám alatti, még meg nem munkált anyag támassza.

**Az alkatrész elmozdulása.** A forgácsolás feszültségeket szabadít fel az anyagban, a befogás pedig eltorzíthatja a vékony alkatrészt. Gyakori módszer az ülepedés elősegítésére, hogy mindkét oldalt kinagyolják, mielőtt bármelyiket simítanák, valamint hogy a simító fogás előtt meglazítják, majd enyhén újra meghúzzák a befogást.

**Ha rezeg.** A rezgés (chatter) öngerjesztett lengés: egyenletes hangmagasságú zaj és hullámos felület. Egyszerre csak egy dolgot változtasson: csökkentse a radiális szerszámkapcsolódást, rövidítse a kinyúlást, ellenőrizze a munkadarab-befogást, majd kissé növelje vagy csökkentse az orsófordulatszámot (a rezonanciát elkerülő fordulatszámot próbálgatással lehet megtalálni). Az előtolás csökkentése azonos fordulatszám mellett általában ront a helyzeten, mert a forgács túl vékony lesz.

## Mit tesz a CamCraft

- A Passes lapon található **Stock to leave** a simítási ráhagyás: a nagyolás ennyivel a modell előtt megáll, és egy későbbi művelet munkálja készre. A simítást sorolja utolsónak; lásd: [Műveletek sorrendje](@/guide/check-and-post/order-of-operations.md).
- A **kontúr-tartófülek** (a tartófülek száma, szélessége és magassága) a profilozott alkatrészt az előgyártmányhoz rögzítve tartják, amíg a körvonalát forgácsolják.
- **A marási szélesség, a fogásmélység és a szerszámkapcsolódás** műveletenként adható meg, ezért a vékony falon végzett könnyű simító fogás külön művelet, saját beállításokkal.
- **A szerszámtartók és a kinyúlás** a szerszámnál vannak tárolva, és a rendszer ellenőrzi az ezekkel való ütközéseket ([Szerszámválasztás](@/guide/fundamentals/tool-selection.md)).
- A **Workholding** és a befogókészülékek a felfogáshoz tartoznak, és a rendszer ellenőrzi a befogókészülékkel való ütközéseket; lásd: [Munkadarab-befogás](@/guide/set-up/workholding.md).

A CamCraft nem modellezi a szerszám lehajlását, az alkatrész rugalmas alakváltozását és a rezgést. Nem tudja figyelmeztetni arra, hogy egy fal túl vékony vagy egy szerszám túl hosszú egy fogáshoz. Ez a megítélés és az első fogás ellenőrzése az Ön feladata.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Frigidity.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Frigidity.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
