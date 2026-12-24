+++
title = "Gépek, kinematika és TCP"
description = "Asztal–asztal, fej–fej és billenőfejes gépek, az érvényes tengelykorlátok, valamint hogy az egyes posztprocesszorok mit tesznek a döntött mozgásokkal."
weight = 1
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/machines-and-tcp.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Mit közöl a gépfájl a CamCrafttel

A gépfájl `parts` fája minden tengelyt a mozgási sorrendjében ad meg. A forgótengelyt leíró alkatrész tartalmaz egy `axis` irányt (azt az egyenest, amely körül forog), egy `travel` értéket fokban, valamint az alatta lévő alkatrészeket. Ebből három dolog következik:

- **Dönti-e a gép a szerszámot?** A CamCraft ezt geometriai alapon dönti el. A gép akkor tud dönteni, ha valamelyik forgótengely olyan irányt ad meg, amely nem a Z oszlop. A C asztal (Z irányú tengellyel) semmit sem dönt. A megadott irány nélküli forgótengely úgy számít, hogy semmit sem dönt: a képességet meg kell adni, a program sosem feltételezi.
- **A forgótengely a munkadarabot vagy a szerszámot forgatja?** Az a forgótengely, amely alatt a fában ott van a fej, a szerszámot forgatja; amelyik alatt nincs, az a munkadarabot. Az [indexelési átfordulás ellenőrzése](@/guide/multi-axis/checks.md) csak a munkadarabot forgató forgótengelyekre vonatkozik.
- **Mely korlátok érvényesek?** A program minden forgótengely mozgástartományát mozgásonként értékeli, a lineáris tengelyeket pedig a saját lökethosszukhoz képest.

## Asztalos, fejes és billenőfejes gépek

- **Asztal–asztal vagy csak asztal (bölcsőasztal vagy 4. tengelyes asztal).** A forgótengely a munkadarabot forgatja. A mellékelt `doosan-dnm.mch`, `tormach-770mx-microarc4.mch` és `haas-vf2-hrt210.mch` mindegyikében egy X körüli A asztal van. A `ac-trunnion-mach4.mch` példa-bölcsőasztalnak X körüli A tengelye van, amely egy C tárcsát hordoz; a számadatai kitaláltak. Az alkatrész a forgótengelyen ül, ezért a nullponteltolásnak a forgótengely középvonalán kell lennie (lásd: [Indexelt megmunkálás](@/guide/multi-axis/indexed.md)).
- **Fej–fej vagy billenőfej.** A forgótengelyek az orsót hordozzák, ezért az alkatrész mozdulatlan marad. A `tilthead.mch` ilyen: X körüli A, majd Y körüli B, majd a fej, mindkét tengely -120..120 fokra korlátozva.
- **Maró-esztergáló (hajtott szerszámozás).** A `millturn.mch` gépnek van egy Z körüli C tengelye. Ez az orsó forgótengelye a hajtott szerszámos és forgótengelyes megmunkáláshoz, nem döntés.

Miért fontos ez:

- **Elérés.** A gépellenőrzés a kiszámított forgótengely-szögeket a mozgástartományukhoz, a lineáris mozgásokat pedig a lökethosszukhoz képest értékeli.
- **Mely korlátok érvényesek.** Azt a gépet, amelynek egyetlen forgótengelye X körül forog, a program a szerszámtengelyen keresztül értékeli: a megadott helyzetet, például az A0 B180 értéket, a neki megfelelő A180-ként olvassa. Támogatott, X körüli A és Y körüli B láncnál a CamCraft a csuklószögeket (a forgótengelyek szögeit) a gépfájlban megadott sorrendben számítja ki. A posztprocesszor, a mozgástartomány-ellenőrzés és a lejátszás ugyanezt a megoldást használja.
- **Szingularitások és ágváltások.** A támogatott A/B megoldó megtartja az előző csuklóállapotot (a forgótengelyek előző helyzetét), és elutasítja az olyan forgácsoló mozgást, amely ágváltást igényelne. Ez nem modellezi minden vezérlő forgótengely-dinamikáját. Igazolja a program helyességét a vezérlő szimulációjában, és ellenőrizze a gép tényleges korlátait.

## TCP, RTCP és TCP nélkül

A TCP (más néven RTCP vagy TCPM) a vezérlő olyan üzemmódja, amelyben a programozott pont a szerszám csúcsa, és a vezérlő a lineáris tengelyeket úgy mozgatja, hogy a csúcs a pályán maradjon, miközben a forgótengelyek forognak. Enélkül a programnak kell tartalmaznia a kiegyenlítő lineáris mozgásokat. A `tormach.cps` és a `haas.cps` ezeket egy X körüli A asztalhoz számítja ki. A `mach4.cps` támogatja az indexelt AC bölcsőasztalos megmunkálást; a forgótengelyek szimultán mozgását elutasítja.

A posztprocesszor kiolvassa a gépfájlból a `machine.rtcp` értékét (igaz, ha egy forgótengely Z-től eltérő irányt ad meg), és a következőket teszi:

| Poszt | Döntött mozgások |
|---|---|
| `fanuc.cps` | Ha a `machine.rtcp` igaz, szerszámonként egyszer bekapcsolja a `G43.4 H<tool>` utasítást, és modálisan kiírja a forgótengelyek szavait. Elutasítja (számlált figyelmeztetés, a posztprocesszálás letiltva) a döntést olyan gépen, amelynek nincs billentő forgótengelye, az olyan betűjelet, amelyhez a gép nem ad meg forgótengelyt, a rögzített cikluscsoporton belüli döntést, valamint az egyedüli, -X irányban megadott forgótengelyt. |
| `doosan-dnm.cps` | Ugyanaz a `G43.4` ág, ha a `machine.rtcp` igaz. Ha hamis, a TCP nélküli ág csak A asztalt indexel: ehhez a gép vagy a posztprocesszor beállításai által megadott forgótengely-rögzítő és -oldó kódok kellenek, és a B vagy C szavakat elutasítja. |
| `tormach.cps` | Nincs TCP. Az X körül forgó asztalt a műveletek között indexeli; a műveleten belül forgó A tengelyt `G93` módban írja ki, a posztprocesszor által kiszámított X Y Z mozgásokkal együtt. Lásd: [Indexelt megmunkálás](@/guide/multi-axis/indexed.md) és [Folyamatos 4 tengelyes megmunkálás](@/guide/multi-axis/continuous-4-axis.md). |
| `haas.cps` | Nincs TCP. Az X körül forgó A asztalt a műveletek között indexeli; a műveleten belül forgó A tengelyt `G93` módban írja ki, a posztprocesszor által kiszámított X Y Z mozgásokkal együtt; minden más döntést elutasít. Lásd: [Indexelt megmunkálás](@/guide/multi-axis/indexed.md) és [Folyamatos 4 tengelyes megmunkálás](@/guide/multi-axis/continuous-4-axis.md). |
| `mach4.cps` | Nincs TCP. Mért forgásponti adatokkal indexel egy AC asztal–asztal billenőasztalt. Elutasítja a szimultán forgótengely-mozgást. |
| `heidenhain.cps`, `mazak.cps`, `sinumerik.cps` | Minden döntött mozgást elutasítanak: ezeknek a posztprocesszoroknak nincs RTCP kimenetük. |
| `carvera.cps` | Minden döntött mozgást elutasít: a posztprocesszor 3 tengelyes. |
| `fanuc-lathe.cps`, `tormach-lathe.cps` | Esztergaposztprocesszorok; a `fanuc-lathe.cps` kezeli a C tengelyes, hajtott szerszámos szakaszokat, az A/B szavakat pedig elutasítja. |

Az elutasított döntés számlált figyelmeztetés, amely letiltja a posztprocesszálást, így nem kerülhet be észrevétlenül egy fájlba.

### Ha a vezérlőben nincs TCP

Olyan posztprocesszort használjon, amely támogatja a gép tényleges konfigurációját. TCP nélkül a `tormach.cps` és a `haas.cps` a folyamatos, X körüli A tengelyes megmunkálást támogatja, a `mach4.cps` pedig csak az indexelt AC megmunkálást. Ne terjessze ki ezeket a módokat más forgótengely-elrendezésre.

A `doosan-dnm.cps` TCP nélküli ágában az első indexelés akkor is kifejezetten kiíródik, ha A0, szerszámcsere után is. A posztprocesszornak megadott forgótengely-rögzítő és -oldó kódokra van szüksége. A kimenet használata előtt ellenőrizze a kiválasztott posztprocesszor követelményeit.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fmachines-and-tcp.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fmachines-and-tcp.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
