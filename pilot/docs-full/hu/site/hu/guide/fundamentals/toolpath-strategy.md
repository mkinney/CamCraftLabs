+++
title = "Szerszámpálya-stratégia"
description = "Adaptív és hagyományos nagyolás, egyenirányú és ellenirányú marás, simítási stratégiák és maradékmegmunkálás."
weight = 3
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/toolpath-strategy.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az elvek

**A hagyományos nagyolás** eltolással képzett gyűrűkben vagy raszterben üríti ki a zsebet. A sarkokban és egy gyűrű záródásakor a szerszám hirtelen több anyaggal kerül kapcsolatba, ezért a terhelés megugrik. Az előtolást és a mélységet a legkedvezőtlenebb ponthoz kell beállítani.

**Az adaptív (állandó szerszámkapcsolódású) nagyolás** úgy alakítja a pályát, hogy a szerszámkapcsolódás mindenhol egy beállított határérték közelében maradjon, éles irányváltások helyett ívekkel. Mivel a terhelés egyenletes, nagyobb axiális fogást és nagyobb előtolást enged meg, és a kopást a forgácshorony teljes hosszán elosztja.

**Egyenirányú marás és ellenirányú marás.** Egyenirányú marásnál a szerszám az érintkezési pontban az előtolással egy irányban forog: a forgács vastagon indul és vékonyan végződik. Általában jobb felületminőséget és kevesebb dörzsölést ad, és behúzza a szerszámot a fogásba, ezért holtjátékmentes gépet igényel. Az ellenirányú marás vékonyan indul és vastagon végződik, és eltolja magától a szerszámot. Kemény felületi reve nagyolásakor néha ez az előnyösebb. A szokásos alapértelmezés az egyenirányú marás.

**Simítási stratégia választása a felület szerint.** A meredek falakhoz az állandó Z-szinteket követő fogások (waterline) illenek. A lankás és sík területekhez a felületet raszterben követő fogások illenek, mert a waterline fogásoknál a térköz a felület ellaposodásával nő. A fenékfelületekhez egyetlen sík fogás illik. A legtöbb 3D alkatrészhez mindkettő kell: ossza fel meredekség szerint, hogy mindegyik stratégia azokat a felületeket munkálja meg, amelyekhez jól megfelel.

**Maradékmegmunkálás.** Nagy szerszám után anyag marad a sarkokban és a szűk területeken. Egy későbbi, kisebb szerszámmal végzett művelet csak ezekre a területekre korlátozható, ahelyett hogy mindent újra megmunkálna.

## Mit tesz a CamCraft

- Az **Adaptive** egy műveletfajta (2D). A **Method** beállításával a **Spiral** vagy a **Trochoidal** módszer választható, a Passes lapon pedig az **Optimal load** és a **Stock to leave** található. A Trochoidal módszer ezenkívül a **Max engagement**, a **Loop width** és a **Return** beállítást is kínálja (**Auto**, **Microlift** vagy **Retract**). A **Forward step** a különálló Trochoidal Slot művelethez tartozik. A 3D zsebnek szintenkénti adaptív stratégiája is van.
- A **Climb milling** egy jelölőnégyzet a marási műveletfajták Feeds lapján.
- A **3D Finish** a következőket kínálja: Waterline, Parallel, Parallel - multi, Scallop, Radial, Spiral, Contour, Project, **Steep and shallow**, Flat, Pencil, Corner, Ramp, Morphed spiral, Geodesic, Blend, Morph és Flow. A **Steep and shallow** meredekség szerint osztja fel a felületet, mindkét részhez külön beállítással.
- A **Rest roughing** egy jelölőnégyzet a 3D zsebnél: egy záró szintsorozat munkálja le azt, amit a szintek állva hagytak. Több felfogás esetén az előgyártmány átvihető az előző felfogásból, így a későbbi ellenőrzések látják, mit hagyott meg a korábbi.
- A Pencil simítás azokon a homorú sarkokon fut végig, amelyeket egy nagyobb referencia-gömbmaró megmunkálatlanul hagy.

A műveletfajták és beállításaik teljes listája a [Műveletek](@/guide/operations/_index.md) oldalon található; a sorrendbe állításukat a [Műveletek sorrendje](@/guide/check-and-post/order-of-operations.md) tárgyalja.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftoolpath-strategy.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftoolpath-strategy.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
