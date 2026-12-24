+++
title = "5 tengelyes szimultán"
description = "Swarf, áramlás, kontúr és nagyolás mozgó szerszámtengellyel: előredöntés, oldalirányú billentés és billentési korlát."
weight = 4
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/simultaneous-5-axis.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A szimultán 5 tengelyes megmunkálásban **a szerszámtengely az alkatrészhez képest mozog**, miközben a lineáris tengelyek követik. A gép a fejet, a munkadarabot vagy mindkettőt forgathatja. A CamCraft nyolc műveletet kínál erre: 5 tengelyes kontúr, 5 tengelyes párhuzamos, 5 tengelyes áramlás, Swarf, Advanced Swarf, Többtengelyes nagyolás, Többtengelyes kontúr és Többtengelyes sorjázás, mindegyik a **Multi-axis** csoportban található. Az egyes műveletek beállításai, alapértékei, előredöntése, oldalirányú billentése, max. billentése, szárelkerülése és elutasításai a [Többtengelyes műveletek](@/guide/multi-axis/operations-multiaxis.md) referenciában találhatók. Ez az oldal azt tárgyalja, ami abból a referenciából kimarad: mit kell nyújtania a gépnek és a posztprocesszornak, az ellenőrzéseket és egy receptet.

## Mi szükséges hozzá

- Két irányban billenteni képes gép: a mellékelt fájlok közül csak a `tilthead.mch` tartalmaz két billenő forgótengelyt. A `ac-trunnion-mach4.mch` példabölcső az A tengellyel billent, a C tengellyel pedig forgatja az alkatrészt, de a posztprocesszora, a `mach4.cps` elutasítja a szimultán mozgást. A Doosan és a microARC 4 fájlokban egyetlen A asztal van, amely csak az A tengelyre merőleges síkban tud szerszámhelyzetet felvenni; a gépellenőrzés elutasítja azt a helyzetet, amelyet a gép nem tud elérni.
- TCP-t író posztprocesszor: `fanuc.cps` vagy `doosan-dnm.cps`. Az összes többi mellékelt posztprocesszorból hiányzik ez a szimultán 5 tengelyes mód. A Tormach és a Haas posztprocesszor támogatja a folyamatos, X körüli A tengelyes megmunkálást, ami egy másik mód. A Mach4 posztprocesszor csak az indexelt AC megmunkálást támogatja. A Haas posztprocesszor A B bölcsőn TCP nélkül is ír szimultán szakaszt: maga számítja ki a csuklóhelyzeteket, és G93 inverz idejű előtolással írja ki őket (lásd: [Posztprocesszálás](@/guide/check-and-post/posting.md)).

## Checks

Lásd: [Ellenőrzések](@/guide/multi-axis/checks.md). Röviden: a gépellenőrzés a döntött szerszámhelyzetű mozgásokat a forgótengelyek mozgástartománya alapján vizsgálja, a döntött szerszámra vonatkozó elérési szabályok a szárat és a szerszámtartót vizsgálják az alkatrésszel és a befogókészülékekkel szemben, az előgyártmány-szimuláció pedig nem vizsgálja a döntött szerszámhelyzetű programokat.

## Recept: vonalfelületű fal simítása Swarf művelettel

1. Szerelje fel a `tilthead.mch` gépet a `fanuc.cps` vagy a `doosan-dnm.cps` posztprocesszorral.
2. Importáljon egy vonalfelületű fallal rendelkező alkatrészt (lapátszerű vagy kúpos oldalfal).
3. Adjon hozzá egy **Swarf** műveletet gömbvégű maró szerszámmal. Az előredöntést és az oldalirányú billentést hagyja nullán, a Max tilt értékét állítsa 90-re, a **Stepover** mezőt pedig hagyja üresen, hogy a Cusp height határozza meg.
4. Futtassa. Ha a modell kétszeresen görbült, az elutasító üzenet ezt megnevezi; ilyenkor használja helyette az **5-Axis Parallel** műveletet.
5. Posztprocesszáljon, majd forgácsolás előtt olvassa el a gépellenőrzés eredményét és az esetleges figyelmeztetéseket.

## Nincs megvalósítva

- Általános szingularitás-elkerülés tetszőleges gépkonfigurációkhoz. A támogatott A/B csuklómegoldó megtartja az előző állapotát, és elutasítja a forgácsolás közbeni ágváltásokat, de nem modellezi minden vezérlő forgótengely-dinamikáját.
- A gép testeinek teljes ütközésszimulációja. A megadott orsótest részt vesz a befogókészülék-ellenőrzésekben; ez nem bizonyítja, hogy minden gépfej, asztal, kábel vagy más alkatrész esetében megvan a biztonsági távolság.
- Döntött szerszámhelyzetű program vizsgálata az előgyártmány-szimulációban.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fsimultaneous-5-axis.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fsimultaneous-5-axis.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
