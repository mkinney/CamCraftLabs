+++
title = "Előtolás és fordulatszám"
description = "Forgácsolási sebesség, forgácsterhelés, szerszámkapcsolódás és forgácsvékonyodás, valamint az, hogy a CamCraft hol tárolja és korlátozza ezeket."
weight = 1
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/feeds-and-speeds.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Az előtolás és a fordulatszám az a két érték, amely eldönti, hogy egy fogás gyors, tiszta és túlélhető-e: milyen gyorsan forog a szerszám, és milyen gyorsan halad.

## Az elvek

A **Surface speed** azt adja meg, milyen gyorsan halad a vágóél az anyagban a szerszám külső átmérőjén. A munkadarab anyagától és a szerszám anyagától függ, nem a szerszám méretétől. A **forgácsterhelés** (fogankénti előtolás, `fz`) az az anyagmennyiség, amelyet egy-egy él fordulatonként leválaszt. A túl kicsi érték forgácsolás helyett dörzsöl, és az él kopását okozza; a túl nagy túlterheli az élt.

A két képlet, amely ezeket gépbeállításokká alakítja:

- orsófordulatszám: `n = Vc x 1000 / (pi x D)`, ahol `Vc` mértékegysége m/min, `D` mértékegysége mm, `n` mértékegysége pedig rpm (hüvelykes egységekben `n = Vc x 12 / (pi x D)`, ahol `Vc` láb/percben, `D` pedig hüvelykben értendő);
- előtolási sebesség: `vf = fz x z x n`, ahol `z` az élek száma.

**Szerszámkapcsolódás.** A radiális szerszámkapcsolódás (`ae`, a marási szélesség) azt adja meg, hogy az átmérő mekkora része van oldalirányban fogásban; az axiális szerszámkapcsolódás (`ap`, a fogásmélység) azt, hogy milyen mélyen. A teljes élhossz kihasználásának szokásos módja a nagy axiális mélység kis radiális szerszámkapcsolódással.

**Forgácsvékonyodás.** Ha a radiális szerszámkapcsolódás kisebb az átmérő felénél, minden él kilép a fogásból, mielőtt teljes vastagságú forgácsot választott volna le. A tényleges forgács vékonyabb, mint `fz`. Derékszögű vállat kialakító fogásnál az arány `2 x sqrt(r - r^2)`, ahol `r = ae / D`. Ha kis marási szélességnél is meg akarja tartani a tervezett forgácsvastagságot, növelje a programozott előtolást ennek az aránynak a reciprokával. A korrekciónak korlátja van: nagyon kis marási szélességnél a szorzó elszáll, ezért korlátozva van.

**Bemerülési és rámpás előtolás.** Bemerüléskor a szerszám tengelyirányban terhelődik, ahol a szármaró a leggyengébb, és a forgács nem tud távozni, ezért a bemerülési előtolás jóval kisebb a forgácsoló előtolásnál. A rámpás vagy csavarvonalas behatolás hosszabb pályán osztja el a süllyedést.

**A fogás megítélése.** Az egyenletes, állandó hang a helyes. A visítás vagy a rezgés azt jelenti, hogy a sebesség vagy a szerszámkapcsolódás nem megfelelő. A forgácsnak tiszta, egyenletes színű, felcsavarodó darabokban kell leválnia. Acélnál a kék vagy sötét forgács, alumíniumnál a megolvadt, összehegedt forgács azt jelenti, hogy az előtoláshoz képest túl sok a hő. Ezek az első fogásoknál figyelendő jelek, nem számértékek.

**A kevésbé merev gépen** előbb a szerszámkapcsolódást és az előtolást kell csökkenteni, és csak utána a sebességet. Általában a radiális szerszámkapcsolódás csökkentése az első változtatás.

## Mit tesz a CamCraft

A művelet **Feeds** lapján:

- A **Spindle speed** fordulat/percben (rpm) vagy a szerszám átmérőjére számított felületi sebességként jelenik meg és szerkeszthető: milliméteres dokumentumban m/min, hüvelykesben felületi láb per perc (SFM) egységben. A fordulatszámot a szerszám tárolja.
- Az **Feed** és a **Plunge feed** a művelet két külön értéke.
- A **Climb milling** egy jelölőnégyzet (lásd: [Szerszámpálya-stratégia](@/guide/fundamentals/toolpath-strategy.md)).
- A **Cutting data** csoport tartalmazza a dokumentum munkadarab-anyagát, a szerszám élanyagát (HSS vagy keményfém) és az élszámot. Ha mindhárom meg van adva, a **Suggested** a fenti képletek alapján kiinduló fordulatszámot (rpm) és előtolást mutat. Semmi sem változik, amíg rá nem kattint az **Apply suggestion** gombra, az alkalmazás pedig egyetlen, visszavonható lépés.
- A `camcraft-tools speeds` elutasítja a nulla, negatív, nem véges vagy 1000 mm-nél nagyobb szerszámátmérőt, valamint az olyan kis átmérőt, amelynél az orsófordulatszám vagy az előtolás túlcsordul. Ilyenkor nem ír ki számértéket. Az elutasítás megnevezi a szerszám anyagát és az átmérőt. A parancs 0-nál nagyobb, legfeljebb 1000 mm átmérőt fogad el. A szerszámtár **Suggest feeds and speeds** funkciója szintén elutasítja a nullánál nem nagyobb átmérőt.
- A javaslat számértékei a munkadarab-anyagcsoportok egy kis beépített táblázatából származnak, amely tartalmaz fémeket, műanyagokat és felsőmarón megmunkált faalapú anyagokat, óvatos kiinduló értékekkel. Ezek kiindulópontot jelentenek, nem határértéket. A javaslat a felfogás gépének orsóhatárán belül marad. Ha nincs gép csatolva, az alapértelmezett gépfájl határát tartja be; a posztprocesszor ehhez képest ellenőrzi a felfogást, így a javasolt fordulatszámmal (rpm) a program posztolható. Ezt a megjegyzések is jelzik ("no machine is mounted on this setup: the post checks it against the default machine file" (ezen a felfogáson nincs gép csatolva: a posztprocesszor az alapértelmezett gépfájlhoz képest ellenőrzi)). A táblázat nem minden szerszámfajtára ad adatot: ha nem tud javaslatot adni, ezt a szerszámfajta megnevezésével közli.
- A forgácsvékonyodási korrekció csak ott érvényesül, ahol a művelet optimális szerszámkapcsolódási terhelést ad meg. Az adaptív nagyolás megad ilyet.
- Az esztergaszerszámoknál megadható állandó felületi sebesség és fordulatonkénti előtolás; a posztprocesszor ekkor állandó felületi sebességet ír ki, maximális fordulatszám-korlátozással.

**A CamCraft által betartatott határok.** A javaslatot a CamCraft a csatolt gép megadott orsófordulatszám-tartományára és előtolási maximumára korlátozza, és minden ilyen korlátozást megnevez a javaslatban. Ettől függetlenül a program ellenőrző kapuja nem engedi posztolni azt a műveletet, amelynek szerszáma a gép megadott fordulatszáma (rpm) fölött vagy alatt forog, sem azt, amelynek becsült orsóteljesítmény-igénye meghaladja a gép megadott teljesítményét (csak akkor, ha a gép, az anyag, az élszám és a szerszámkapcsolódás mind meg van adva; a CamCraft meg nem adott számértékből nem állít semmit).

A munkadarabot forgató felfogásnál megadható a **munkadarab-befogás fordulatszámhatára** is (a tokmány vagy a patron megengedett fordulatszáma). Állandó felületi sebességnél a fordulatszám felső határa a gép, a szerszám és a munkadarab-befogás határai közül a legalacsonyabb. Állandó fordulatszámnál az e határt túllépő műveletet a CamCraft a nevét megadva elutasítja, nem pedig a fordulatszámot korlátozza, mert a fogást erre a fordulatszámra tervezték. Ide tartozik a marógépen végzett esztergálás is, amikor az alkatrész az orsóban van; ehhez meg kell adni a patron megengedett fordulatszámát. A szokásos marás nem forgatja a munkadarabot. Lásd: [Felfogások](@/guide/set-up/setups.md) és [Munkadarab-befogás](@/guide/set-up/workholding.md).

A CamCraft nem méri a hangot és a forgács színét, és nem modellezi a gép merevségét. Az első fogásnál derül ki, hogy a számértékek megfelelnek-e.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ffeeds-and-speeds.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ffeeds-and-speeds.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
