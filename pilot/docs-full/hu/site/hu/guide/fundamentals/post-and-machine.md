+++
title = "A posztprocesszor és a gép sajátosságai"
description = "A kezdőmondat, a mértékegységek, a szerszámközéppontra vonatkozó kimenet és az első program ellenőrzése új gépen."
weight = 8
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/post-and-machine.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az elvek

**A posztprocesszor egy nyelvjárás.** Ugyanazt a szerszámpályát a különböző vezérlőkre eltérően írják meg: hogyan hívják a szerszámcserét, hogyan írják a fix ciklust, mely szavakat fogad el a vezérlő egy sorban.

**Biztonságos kezdőmondat.** A program ne függjön attól, amit az előző maga után hagyott. Az első mondat kifejezetten megadja a módokat: abszolút pozicionálás (G90), szerszámsugár-korrekció kikapcsolva (G40), szerszámhossz-korrekció törölve (G49), fix ciklusok törölve (G80), a nullaponteltolás (G54 és társai) és a sík. Ezután következik a szerszámcsere és a szerszám hosszkorrekció.

**Hüvelyk vagy milliméter.** Az a vezérlő, amelyet az előző program hüvelykben hagyott, a milliméteres számokat hüvelyknek olvassa, ami 25-szörös hiba. A mértékegységet a G20 (hüvelyk) vagy a G21 (milliméter) adja meg, külön mondatban, minden mozgás előtt, az RS-274 szerint.

**Szerszámközéppont (TCP) vagy sem.** Billenő tengelyekkel rendelkező gépen vagy a vezérlő tudja a programozott ponton tartani a szerszámcsúcsot, miközben a tengelyek billennek (TCP, más néven RTCP vagy TCPM, például a G43.4 szóval), vagy a program a tengelypozíciókkal is megírható. A háromtengelyes gépnél egyik sem merül fel.

**Az első program egy új gépen.** Először futtassa üresjáratban. Ellenőrizze a mértékegységeket, vesse össze a nullaponteltolás és a szerszámhosszak értékeit a gépben tárolt értékekkel, ellenőrizze az orsó forgásirányát, és azt, hogy a gép hogyan kezeli a szerszámcserét. Ezután folytassa a [bejáratással](@/guide/fundamentals/proving-out.md).

## Mit tesz a CamCraft

- **A beépített posztprocesszorok** szkriptek. Ilyen például a Fanuc, a Haas, a Siemens 840D, a Heidenhain, a Mazak, a Tormach PathPilot, a Makera Carvera és a Fanuc Lathe. Sajátot is betölthet. A felfogás választja ki a posztprocesszort és a gépet; lásd: [Felfogások](@/guide/set-up/setups.md) és [Géptípusok](@/guide/check-and-post/machines.md).
- **Kezdőmondatok.** A Fanuc-családú posztprocesszor minden műveletnél kiírja az abszolút módot, a nullaponteltolást, a szerszámsugár-korrekció kikapcsolását, a hosszkorrekció (eltolás) törlését és a fix ciklusok törlését, majd a szerszámcserét és a szerszám hosszkorrekció értékét. A Fanuc és a Haas posztprocesszor egyaránt megadja az XY síkot.
- **Mértékegységek.** A dokumentum **Program units** beállítása választja ki, hogy a kijelzés és a posztolt program milliméterben vagy hüvelykben legyen. Ezt nem a gépfájl választja ki. A Fanuc és a Haas posztprocesszor G21 (milliméter) vagy G20 (hüvelyk) kódot ír külön mondatban, minden mozgás előtt. A Carvera posztprocesszor elutasítja a hüvelykes dokumentumot, mert a firmware-e csak millimétert fogad el. Ellenőrizze az első mondatot a vezérlő által várt mértékegységek alapján.
- **Billentett kimenet.** A Fanuc posztprocesszor bekapcsolja a szerszámközéppont-vezérlési módját (G43.4), amikor a pálya billenti a szerszámot. A köztes adatfolyam specifikációja szerint az a posztprocesszor, amely a gépet prizmatikusként kezeli, a billentett rekordot elutasítja, nem pedig átértelmezi ([az adatfolyam specifikációja](https://github.com/NeoTech/Camcraft/blob/main/docs/CNC-INTERMEDIATE.md)). Lásd: [Géptípusok](@/guide/check-and-post/machines.md) és [Többtengelyes műveletek](@/guide/multi-axis/operations-multiaxis.md).
- **A gépfájlok** adatokat adnak meg (tengelyek mozgástartománya, orsófordulatszám-tartomány, szerszámcserélő, merev menetfúrás, a hűtő-kenő folyadék kódjai), és a CamCraft a programot a megadott adatokhoz képest ellenőrzi. A gépfájl nem garancia arra, hogy egy valódi gép biztonságos: ellenőrizze a számértékeit a gépkönyv alapján. Az új gépek dokumentálását a [gépbevezetési útmutató](https://github.com/NeoTech/Camcraft/blob/main/docs/MACHINE-ONBOARDING.md) ismerteti.

A posztprocesszor kimenete mindig csak első vázlat. Futtatás előtt olvassa végig soronként az első programot a vezérlő kézikönyve alapján. Lásd: [Posztprocesszálás](@/guide/check-and-post/posting.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fpost-and-machine.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fpost-and-machine.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
