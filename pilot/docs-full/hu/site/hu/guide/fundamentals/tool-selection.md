+++
title = "Szerszámválasztás és elérés"
description = "A legrövidebb, még elérő szerszám kiválasztása, valamint hogyan ellenőrzi a CamCraft az elérést és a szerszámtartókat."
weight = 2
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/tool-selection.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az elvek

**A legrövidebb szerszám, amely még elér.** A szerszám merevsége a meg nem támasztott hosszának harmadik hatványával csökken. Használja azt a legrövidebb szerszámot és legkisebb kinyúlást (a szerszámtartó homlokfelületétől a hegyig mért hosszt), amely még eléri a legmélyebb elemet úgy, hogy a szerszámtartónak megmarad a biztonsági távolsága. Lásd: [Merevség](@/guide/fundamentals/rigidity.md).

**Az átmérő az alkatrészhez képest.** A szerszám nem tud a saját sugaránál élesebb belső sarkot kialakítani, ezért a legkisebb belső sarokrádiusz korlátozza, hogy az adott sarok simításához legfeljebb mekkora szerszám használható. A nagyoláshoz nagyobb szerszám is használható; ezután egy kisebb eltávolítja a megmaradt anyagot (maradékmegmunkálás, lásd: [Szerszámpálya-stratégia](@/guide/fundamentals/toolpath-strategy.md)). Keskeny zsebben a szerszámnak a legkisebb szélességbe is be kell férnie úgy, hogy legyen helye mozogni.

**Forgácshornyok és anyag.** A kevesebb forgácshorony több helyet hagy a forgácsnak, ami lágy, kenődő anyaghoz és mély hornyokhoz előnyös. A több forgácshorony azonos forgácsterhelés mellett nagyobb előtolást tesz lehetővé, és keményebb anyagban finomabb felületet ad. A keményfém gyorsabban jár és merevebb, mint a HSS, de ütésszerű terhelésre könnyebben kicsorbul.

**A szerszámtartó biztonsági távolsága.** A szerszámtartó szélesebb, mint a forgácsolószerszám. Egy fal mentén lefelé vagy egy zsebbe benyúlva a szerszámtartó vagy a szár előbb ütközhet az alkatrészbe vagy egy leszorítóba, mint a szerszámhegy.

## Mit tesz a CamCraft

A szerszám adatai között szerepel az átmérő, a forgácshorony hossza, a szár átmérője és hossza, a szerszámtartó átmérője és hossza, a forgácshornyok száma, az él anyaga, valamint az, hogy középen is forgácsol-e. A szerszámtartó lehet modellezett test, rácsháló vagy rajzolt profil is, és ekkor az ellenőrzések egy sima henger helyett a testet veszik figyelembe.

- **Fúrásnál az elérést már a generáláskor ellenőrzi a CamCraft.** A fúró nem hatolhat mélyebbre az anyagba, mint a hasznos forgácshorony-hossza, és a szerszámtartójának minden mozgás során szabadon kell maradnia az előgyártmánytól. Mindkét ellenőrzés a hibás elemet megnevezve utasítja el a pályát, még mielőtt az eljuthatna a posztolásig.
- **A marási elérési megjegyzések** jelzik azt a zsebet, Adaptive, Offset vagy 2D kontúr műveletet, amely a szerszám forgácshorony-hosszánál mélyebbre forgácsol. A megjegyzés önmagában nem tartja vissza a posztolást; erről a szár és a szerszámtartó ütközés-ellenőrzései döntenek.
- **Az ütközéseket a szimulált programon ellenőrzi a CamCraft.** A szimuláció megjelöli azokat a mozgásokat, ahol a szár vagy a szerszámtartó anyagon halad át, ahol egy mozgás a szerszámot befogókészüléken viszi keresztül, és ahol egy gyorsmenet az előgyártmányon halad át. A megjelölt mozgások a nézetablakban is jelölve vannak, és a megjelölt program nem posztolható. A mozgást minden pontjának magasságában vizsgálja, az íveket és csavarvonalakat is beleértve: a csavarvonalas visszahúzást vagy a furat aljáról felfelé haladó menetmarót megnevezi ott, ahol a szára vagy a szerszámtartója a fal teteje alatt halad el egy fal mellett, az olyan ívet viszont nem nevezi meg, amely csak azután ereszkedik le egy fal mellett, hogy már elhagyta azt.
- **A szerszámgép korlátait** (a szerszámtár által elfogadott szerszámhosszt és -átmérőt) a CamCraft a beállított gép alapján ellenőrzi, ha a gép megadja ezeket.

A CamCraftnak nincs külön jelentése arról, hogy „mekkora az alkatrész legkisebb belső sugara a szerszámhoz képest”. A sarokhoz túl nagy szerszám egyszerűen anyagot hagy ott; a **Deviate** megmutatja a megmaradt anyagot, amelyet egy kisebb szerszámmal végzett maradékmegmunkálás eltávolíthat.

A szerszámtartóval és a kinyúlással kapcsolatos fogalmakat lásd a [Műveletek](@/guide/operations/_index.md) oldalon és a [szószedetben](@/guide/reference/glossary.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Ftool-selection.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Ftool-selection.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
