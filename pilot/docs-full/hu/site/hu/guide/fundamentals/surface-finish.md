+++
title = "Felületminőség és tűrés"
description = "Marási szélesség és barázdacsúcs-magasság, simítási ráhagyás, tűrésbeállítások és a méret tartása felfogások között."
weight = 6
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/fundamentals/surface-finish.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Az elvek

**Barázdacsúcs-magasság.** A görbült felületen oldalirányban lépkedő gömbvégű vagy lekerekített csúcsú szerszám gerincet hagy a fogások között. `R` sugarú gömb és `s` marási szélesség esetén a gerinc magassága `h = R - sqrt(R^2 - (s/2)^2)`, közelítőleg `s^2 / (8R)`. Egy célmagasság eléréséhez a marási szélesség körülbelül `sqrt(8 R h)`. A marási szélesség megfelezése a gerincet a negyedére csökkenti, kétszeres forgácsolási idő árán. Sík fenéken, lapos végű szármaróval a marási szélesség nem hagy gerincet, de a fogásoknak így is át kell fedniük egymást.

**Simítási ráhagyás.** A simító fogás számára hagyjon vékony, egyenletes réteget, és azt könnyű, állandó terheléssel forgácsolja le. Ha túl kevés, a simítószerszám az egyenetlen nagyolás után csak dörzsöl; ha túl sok, lehajlik.

**A modell tűrése és a szerszámpálya tűrése.** A modellnek mérettűrései vannak (amit a műszaki rajz megenged). A szerszámpályának saját tűrése van: a görbék rövid mozgásokkal való közelítéséből adódó legnagyobb hiba. A szerszámpálya tűrése legyen jóval az alkatrész tűrésén belül, például annak töredéke. A szűkebb érték nagyobb programokat és lassabb mozgást eredményez a gépen.

**Tűrés tartása felfogások között.** Minden újrabefogás helyzethibát ad hozzá. Az egymáshoz szoros viszonyban tartandó elemeket a legjobb ugyanabban a felfogásban megmunkálni, vagy közös bázisból, például egy kiesztergált furatból vagy megmunkált síkfelületből meghatározni a helyüket.

## Mit tesz a CamCraft

- A **Cusp height** a marási műveletek egyik beállítása. A 3D finish típusoknál ez a simítás kerete: a vonalak és szintek távolsága ebből adódik, így a barázdacsúcs nagyjából a Cusp height értékének felel meg (durva Cusp height értéknél valamivel nagyobb). Ahol a marási szélesség **Auto**, a CamCraft a Cusp height értékéből és a szerszámból számítja ki a barázdacsúcs-összefüggés szerint; a megadott marási szélesség ezt felülírja.
- A **Chord tolerance** (húrtűrés) azoknál a 3D finish mintáknál érhető el, amelyek illesztett egyeneseket és íveket kínálnak. Korlátozza a húrhibát, amikor ezek a mozgások a modellt követik. Az **Auto** a Cusp height értékének negyedét használja. Ez a görbeközelítést szabályozza, a fogások közötti gerincmagasságtól függetlenül.
- **A 3D simítás barázdacsúcs-ellenőrzése** jelzi a tűrésen kívül eső barázdacsúcsot. A jelzés a műveletnél, megnevezve jelenik meg, de ez csak minőségi megjegyzés, és soha nem akadályozza meg a posztolást (ez sem a modellbe való belemarás, sem ütközés).
- A **Stock to leave** a simítási ráhagyás.
- A **Setups** átviszi az előgyártmányt és a nullponteltolást a felfogások között (**Carry stock and WCS over**), és egy későbbi felfogás látja a korábbi által meghagyott anyagot. Lásd: [Felfogások](@/guide/set-up/setups.md).

A CamCraft nem olvassa ki a tűréseket a modellből, és a programozott méretet nem veti össze műszaki rajzzal. A program a modell geometriája felé vezető pálya; azt, hogy az alkatrész megfelel-e a műszaki rajznak, méréssel lehet eldönteni. A felfogás pontossága az átfogások során a munkadarab-befogáson és a nullpont bemérésén múlik, ezt a CamCraft nem tudja ellenőrizni.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Ffundamentals%2Fsurface-finish.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Ffundamentals%2Fsurface-finish.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
