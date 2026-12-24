+++
title = "GYIK"
description = "Gyors válaszok, és hogy hol talál segítséget."
weight = 7
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/faq.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## A CamCraft nem indul el Windowson, vagy lefagy a számítógépem. Mit próbáljak meg?

Kezdje a [Windows-hibaelhárítás](@/guide/reference/windows-troubleshooting.md) oldallal. Ez ismerteti a grafikus háttérrendszer beállítási lehetőségeit, a lefagyó számítógép ellenőrzési lépéseit, és azt, hogy mit tartalmazzon a hibabejelentés. Ha a CamCraft elutasítási üzenetet jelenít meg, keresse meg a [Hibaelhárítás](@/guide/reference/troubleshooting.md) oldalon.

## A posztprocesszált programom hibásnak látszik egy online G-kód-megjelenítőben

Először hasonlítsa össze a programot a CamCraft szerszámpálya-nézetével. Ha a szerszámpálya-nézet helyesnek látszik, ellenőrizze a megjelenítő beállításait, mielőtt poszthibát jelentene:

- **Eszterga- vagy átmérőmód**: marási programokhoz kapcsolja ki az eszterga-/átmérőmódot (például az NC Viewer **Diameter Mode (Lathe)** beállítása felezi az X értékeket, és eltorzítja az íveket).
- **Mértékegységek**: a megjelenítő mértékegységét (`mm` vagy `inch`) igazítsa a posztprocesszor kimenetéhez.
- **Ívközéppont-mód**: az `G90.1` (abszolút) vagy `G91.1` (inkrementális) beállítást igazítsa ahhoz, amit a poszt kiad.

Ha a program ezeknek a beállításoknak az ellenőrzése után is hibásnak látszik, mellékelje a hibajelentéshez a poszt nevét, a projektfájlt és a posztolt G-kódot.

<a id="support-camcraft"></a>

## A CamCraft támogatása

Támogassa a CamCraftot a [GitHub Sponsors](https://github.com/sponsors/NeoTech) oldalon, vagy küldjön [adományt a Ko-fi oldalon](https://ko-fi.com/camcraft).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ffaq.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ffaq.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
