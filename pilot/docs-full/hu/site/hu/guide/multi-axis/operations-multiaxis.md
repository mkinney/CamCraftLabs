+++
title = "Többtengelyes műveletek"
description = "Minden többtengelyes típushoz egy szakasz: mire való, fő beállításai és alapértékei, mit választ ki, az elérési és ütközés-ellenőrzések, valamint a leggyakrabban előforduló elutasítások."
weight = 6
aliases = ["guide/operations-multiaxis/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/operations-multiaxis.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a [műveletek](@/guide/operations/_index.md) menüszalag **Multi-axis** (többtengelyes) csoportjába tartozó típusok referenciája: 5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour, Swarf, Advanced Swarf, Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow, Rotary Guided, Multi-Axis Rough és Multi-Axis Deburr. Magukról a lapokról és arról, hogy egy kattintás mit választ ki, lásd azt az oldalt; arról, hogy általában mit jelent egy elutasítás, lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben (hüvelykes dokumentumban hüvelykben), az előtolások mm/min-ben (in/min), a szögek fokban értendők. Az alábbi alapértékekkel indul egy újonnan létrehozott művelet: előtolás 1200, bemerülő előtolás 300, egyenirányú marás bekapcsolva, biztonsági távolság 25 az előgyártmány teteje felett, felső szint a modell tetején, alsó szint a modell alján, fogásmélység 5, marási szélesség 3 és tűrés 0.05. Az átállított típusú művelet megtartja a már meglévő számait; indexelt (3+2) műveletből történő típusváltás eldobja annak döntését.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

## Ami minden többtengelyes típusban közös

**A szerszám.** Az alábbi simítás és nagyolás típusok gömbvégű marót használnak. A Rotary Parallel, a Rotary Flow és a Rotary Guided sík végű szármarót vagy sarokrádiuszos marót is elfogad, de az ezek egyikét tartalmazó program még nem posztprocesszálható (lásd: [Rotary Parallel](#rotary-parallel), [Rotary Flow](#rotary-flow) és [Rotary Guided](#rotary-guided)). A Multi-Axis Deburr (többtengelyes sorjázás) ehelyett élletörő marót használ. A nem megfelelő szerszámot a rendszer elutasítja, és megnevezi.

**A tájolás: előredöntés, oldalirányú döntés és legnagyobb döntés.** Minden típusnak ugyanaz a három szöge van a Fogások lapján. Az alapértékek 0 / 0 / 90, kivéve a Multi-Axis Deburr típust, amelynél a legnagyobb döntés 30 fokról indul:

| Beállítás | Mit csinál |
|---|---|
| A szerszám előredöntési szöge | előjeles, az előtolás mentén: a pozitív előredöntés az előtolás irányába, előre dönti a szerszámot a felület normálisától (a forgótengelyes típusoknál a sugáriránytól). A negatív érték hátrafelé dönti, a fogás mögött elmaradva: ezt hívják a forgácsolók utándöntésnek (lag) |
| Oldalirányú döntési szög | az előtolásra keresztben: a pozitív érték az orsó felőli véget az előtolás irányától jobbra dönti, az orsó felől nézve; a negatív érték balra dönti |
| Legnagyobb döntés | az a kúp, ameddig az orsó a normálistól kitérhet; ahol a felület ennél többet igényelne, a döntés a kúp peremére simul |

A projektfájl és az MCP az oldalirányú döntéshez megtartja a `lag_deg` tárolt nevet, így a régebbi projektek és szkriptek megőrzik értékeiket. A Multi-Axis Deburr eltér: az előredöntése és a **Tool lag angle** egyaránt a haladási irány mentén dönt, és a szerszám a követés közben az előredöntés mínusz utándöntés értékével dől ([Multi-Axis Deburr](#multi-axis-deburr)).

A gömb középpontja nem mozdul el, amikor a szerszám dől: a tájolás azt dönti el, merre mutat az orsó, nem azt, hogy a fogás hová kerül. A gömbvégű szerszámot használó típusok a fogásaikat végigsöpört gömbként ellenőrzik a modellel szemben, a típus tűrésén belül. A Multi-Axis Deburr ehelyett a kúpját, a szárát és a szerszámtartóját ellenőrzi.

**Az alapterv megjegyzései.** Az 5-Axis Contour, az 5-Axis Parallel, az 5-Axis Flow, a Swarf és a Multi-Axis Rough először a fogáspontokat tervezi meg, majd ezeken tájolja a szerszámot. A tájolt pálya megtartja az alapterv megjegyzéseit, elöl és az eredeti sorrendben, így például egy elutasított mintapontról vagy egy megmunkálatlanul maradt meredek oldalfelületről szóló megjegyzés megjelenik az állapotsoron és a műveletnél, és nem vész el a szerszám tájolásakor.

**Avoid shank collisions** (5-Axis Contour, 5-Axis Parallel, 5-Axis Flow, Multi-Axis Contour és Multi-Axis Rough; alapértelmezés szerint kikapcsolva). Ahol a tájolt szerszám szára hozzáérne az alkatrészhez, az orsó a legnagyobb döntés kúpján belül a legközelebbi szabad szögbe dől; a pozíciók soha nem mozdulnak el. Ahol a kúpban egyik szög sem szabad, a generálás leáll: "the shank of the tool touches the part at move ... of the posed path, and no pose inside the max-tilt cone (... deg) clears it - widen the cone, shorten the tool, or turn shank avoidance off" (a szerszám szára a tájolt pálya megadott mozgásánál hozzáér az alkatrészhez, és a legnagyobb döntés kúpján belül egyik tájolás sem szabad: bővítse a kúpot, rövidítse a szerszámot, vagy kapcsolja ki a szár elkerülését). Kikapcsolt állapotban a hozzáérő szárat a posztprocesszálás előtti ellenőrzés továbbra is kiszűri.

**A tájolás átfordítása az anyagon kívül, a levegőben történik.** A biztonsági távolság síkja alatti mozgások közötti, 30 foknál nagyobb tájolásváltozást a rendszer elutasítja ("... pose swing ... deg at move ... - refused: a pose turn past 30 deg happens in air, never on a cut" (a határértéken túli átfordulás csak a levegőben történhet, fogás közben soha)); az összekötő mozgások ehelyett visszahúzást, átfordítást és bemerülést végeznek.

**A gépnek el kell érnie a tájolást.** A döntött mozgáshoz billentő forgótengelyekkel rendelkező gép kell. A gépellenőrzés minden olyan mozgást elutasít, amelyet a beállított gép nem tud megvalósítani, és az üzenet megnevezi: "move ... tilts the tool; <machine> states no tilting rotary" (a mozgás dönti a szerszámot, de a gép nem ad meg billentő forgótengelyt), "move ... commands B ... deg; <machine> states no B axis" (a gép nem ad meg B tengelyt), "move ... commands A ... deg, the travel is ..." (az A érték és a mozgástartomány). Az a gép, amelynek egyetlen forgótengelye X körül forog (4. tengelyes asztal), ezen az egy tengelyen keresztül van megítélve: "<machine>'s only rotary, A about X, cannot reach that pose" (a gép egyetlen forgótengelye nem éri el ezt a tájolást). A beépített **Tilt-head 5-axis** gép képes felvenni ezeket a tájolásokat; a sima VMC nem, ezért a többtengelyes megmunkálást olyan géppel posztprocesszálja, amely megadja a forgótengelyeit.

## 5-Axis Contour

<!-- catalog:examples:start -->
**Példák**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-contour5d" /> }} ![Szintvonalas fogások nézete döntött szerszámtengellyel.](../../../operation-paths.svg#Contour5D)

**Mire való:** meredek falak simítása szintvonalas gyűrűkkel, a faltól eldöntött szerszámmal. Akkor válassza a 3D Finish szintvonalas módja helyett, ha függőleges tájolásban a szerszámtartó vagy a szár súrolná a mély falat.

**Kiválasztás:** nincs; a teljes modellt körbejárja gyűrűkkel.

Csak a modell külsején halad. Ahol a Z sávja felülről nyitott belső falat (átmenő ablakot, furatot vagy zsebet) ér, ott ez a fal megmunkálatlan maradna, ezért a szintet elutasítja, és az üzenet megnevezi a nyílás Z értékét és X Y helyét: "5-Axis Contour rides the outside of the model only: at Z ... its band meets an inside wall ..." (csak a modell külsején halad, és a sávja belső falat ér). Helyezze a sávot (Felső Z és Alsó Z) a nyíláson kívülre, vagy munkálja meg a belső falat 2D Contour vagy 2D Pocket művelettel. Azt a nyílást, amelybe a szerszám felülről nem tud behatolni (csak alulról nyitott zseb), nem utasítja el.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Felső Z / Alsó Z | A felső az első gyűrű síkja, az alsó az utolsó szinté |
| Magasságok | Átugrás a biztonsági távolság alatt (visszahúzás Z) | ki |
| Fogások | Előredöntés / oldalirányú döntés / legnagyobb döntés | 0 / 0 / 90 |
| Fogások | A szár ütközéseinek elkerülése | ki |
| Fogások | Barázdamagasság | 0.05: a szintek közötti lépés 2 x sqrt(szerszámsugár x barázdamagasság) |
| Előtolások | Előtolás / Bemerülő előtolás / Egyenirányú marás | 1200 / 300 / be |

## 5-Axis Parallel

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-parallel5d" /> }} ![Párhuzamos felületi fogások nézete döntött szerszámtengellyel.](../../../operation-paths.svg#Parallel5D)

**Mire való:** nyílt, enyhe vagy közepes lejtésű területek raszteres simítása döntött szerszámmal. Akkor válassza a 3D Finish párhuzamos módja helyett, ha egy előredöntési szöggel elérhető, hogy a közel sík területen a gömb ne a nulla forgácsolósebességű középpontjával (a csúcsával) forgácsoljon.

**Kiválasztás:** nincs; a teljes modellt lefedi.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Fogások | Marási szélesség | Automatikus: a barázdamagasságból és a szerszámból a barázdacsúcs-törvény szerint, szorozva a lejtő koszinuszával |
| Fogások | Előredöntés / oldalirányú döntés / legnagyobb döntés | 0 / 0 / 90 |
| Fogások | A szár ütközéseinek elkerülése | ki |
| Fogások | Barázdamagasság | 0.05 |
| Előtolások | Előtolás / Bemerülő előtolás / Egyenirányú marás | 1200 / 300 / be |

A megadott marási szélesség a sík területen érvényes távolság; lejtőn a terep koszinuszát követi.

A 5 tengelyes párhuzamos művelet fogad egy kezdőpontot és egy kilépőpontot. A fogás a kezdőponthoz legközelebbi rasztersarokban kezdődik. Az utolsó fogás a kilépőponthoz legközelebbi sarokban ér véget. Ha egy kijelölt pont közelében nincs sarok, a program elutasítja, és megnevezi.

## 5 tengelyes áramlás

<!-- catalog:examples:start -->
**Példák**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-flow5d" /> }} ![A felület irányát követő, görbült felületi fogások nézete.](../../../operation-paths.svg#Flow5D)

**Mire való:** a 5 tengelyes párhuzamos vonalai, de egyenes raszter helyett a felület saját, legkevésbé görbülő irányát követik. Ezt válassza egymásba simuló, ívelt területeken, ahol az egyenes vonalak keresztezik az áramlást; a sík területet a művelet egyenes fogásokkal munkálja meg. A beállítások és az alapértékek azonosak a 5 tengelyes párhuzamos műveletével; az irányt a program a modellből olvassa ki, nem Ön állítja be.

## Többtengelyes kontúr

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-contour" /> }} ![Kijelölt térbeli láncot követő, döntött szerszám nézete.](../../../operation-paths.svg#MultiAxisContour)

**Mire való:** a gömbvég végigvezetése döntött szerszámmal a modell kijelölt élein, bárhol is helyezkednek el: letörés vagy vonalkövetés egy 3D él mentén. A 2D Trace helyett ezt válassza, ha az él nem egy síkban fekszik.

**Kijelölés:** egy vagy több éllánc a Geometry lapfülön. Az új művelet egyetlen fogást sem végez, amíg nincsenek láncok kijelölve: "multi-axis contour needs at least one picked edge chain of two distinct points" (a többtengelyes kontúrhoz legalább egy kijelölt, két különböző pontból álló éllánc szükséges).

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Felső Z / Alsó Z | a megmunkálási ablak; az ablakon kívüli láncot a program elutasítja, és sosem vágja le |
| Fogások | Előredöntés / oldalirányú döntés / legnagyobb döntés | 0 / 0 / 90 |
| Fogások | A szár ütközéseinek elkerülése | ki |
| Fogások | Tűrés | 0.05 (csak az ellenőrzés tűréskerete; semmit sem hoz létre) |
| Előtolások | Előtolás / Bemerülő előtolás / Egyenirányú marás | 1200 / 300 / be |

**Gyakori elutasítások:** "Multi-Axis Contour needs a ball-nose tool, '...' is a ..." (a többtengelyes kontúrhoz gömbvégű maró szerszám szükséges, a megadott szerszám más típusú); "picked chain ... stands at z ..., outside the window [..., ...]
- widen Top/Bottom of Part Z or re-pick" (a kijelölt lánc az ablakon kívül van: bővítse az alkatrész Z tartományának Top/Bottom értékét, vagy jelöljön ki újra); "multi-axis contour found no model to ride" (a többtengelyes kontúr nem talált követhető modellt).

## Swarf

<!-- catalog:examples:start -->
**Példák**

- [multiaxis/five-axis](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/five-axis)
<!-- catalog:examples:end -->

{{ <icon name="op-swarf" /> }} ![Vonalfelületű oldalfelület mentén döntött szerszámmal végzett fogások nézete.](../../../operation-paths.svg#Swarf)

**Mire való:** vonalfelületű oldalfelületek (egy irányban egyenes felületek, például oldalferdeséggel rendelkező fal) simítása az alkotók mentén haladó fogásokkal. Vonalfelületű falakon válassza; a két irányban görbült terület a 5 tengelyes párhuzamos feladata.

**Kijelölés:** nincs; az alkotókat a program a modellből olvassa ki.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Felső Z / Alsó Z | A Top az első vonal síkja, a Bottom az utolsóé |
| Fogások | Marási szélesség | Auto: a barázdacsúcs-törvény szerint, az alkotókra keresztben |
| Fogások | Előredöntés / oldalirányú döntés / legnagyobb döntés | 0 / 0 / 90 |
| Fogások | Barázdamagasság | 0.05 |
| Előtolások | Előtolás / Bemerülő előtolás / Egyenirányú marás | 1200 / 300 / be |

![Nem biztonságos CamCraft öttengelyes swarf példa, piros ütközési pályákkal egy hengeres lapát mentén](../../../images/guide/op-multiaxis-swarf.png)

**Nem biztonságos példa – ne posztprocesszálja és ne munkálja meg.** A `examples/guide-multiaxis.camproj` fájlban a `Swarf1` műveletnél **1197 szárütközési figyelmeztetés** (a szár vagy a szerszámtartó metszi az anyagot), **19 söprési ütközési figyelmeztetés** (a szerszámegység helyzetváltás közben metszi az anyagot), **9 előgyártmányba futó gyorsmeneti figyelmeztetés** (gyorsmeneti mozgások lépnek be a megmaradt anyagba) és **6 alkatrészbe futó gyorsmeneti figyelmeztetés** (a szerszám gyorsmeneti mozgás közben az alkatrészhez ér) szerepel. A piros pályák ezt a nem biztonságos állapotot mutatják; ez nem ellenőrzött swarf recept. A posztprocesszálás elutasítja a projektet, és megnevezi ezeket az ütközéseket. Ez az elutasítás helyes. Mielőtt ezt a felfogást használná, nagyolja le az útban lévő előgyártmány-anyagot, és válasszon olyan szerszámegységet, amelynek elérése elegendő ahhoz, hogy elkerülje az alkatrészt. Ahol a szerszámegység nem tudja elkerülni az oldalfelületet, javítsa az előredöntést vagy az oldalirányú döntést, vagy ossza fel és tájolja újra a fogásokat. Állítsa be a biztonsági távolság és a visszahúzás magasságát úgy, hogy a gyorsmeneti mozgások és a helyzetváltások a megmaradt előgyártmánytól, az alkatrésztől és a befogókészülékektől szabadon történjenek. Posztprocesszálás vagy megmunkálás előtt generálja újra a szerszámpályát, és ellenőrizze, hogy a javított műveletnél nincs szárütközési, előgyártmányba futó gyorsmeneti, söprési ütközési vagy túlvágási figyelmeztetés. Az a döntött szerszámos program, amelyet az előgyártmány-szimuláció "not judged" (nem értékelt) jelzéssel ad meg, nem tekinthető biztonsági szempontból megfelelőnek; lásd: [Ellenőrzések](@/guide/multi-axis/checks.md).

**Gyakori elutasítások:** "swarf found no ruling to follow - this surface curves about the same in every direction; doubly-curved ground is 5-Axis Parallel or Scallop work" (a swarf nem talált követhető alkotót: ez a felület minden irányban nagyjából egyformán görbül; a két irányban görbült terület az öttengelyes párhuzamos vagy a Scallop feladata); "this model's ruling runs along Z (vertical walls): its flanks belong to the waterline rings, which is 5-Axis Contour work" (a modell alkotói a Z mentén futnak, függőleges falak: az oldalfelületek a szintvonal-gyűrűkhöz tartoznak, ez az öttengelyes kontúr feladata); "the ruling turns across the region - no single straight pass direction follows it; split the ruled faces or finish with 5-Axis Parallel" (az alkotó iránya a területen belül elfordul, egyetlen egyenes fogásirány sem követi; ossza fel a vonalfelületeket, vagy simítson öttengelyes párhuzamossal); "the mesh is too coarse for the ruling to be seen anywhere: refine it or finish with 5-Axis Parallel" (a rácsháló túl durva ahhoz, hogy az alkotó bárhol látható legyen: finomítsa, vagy simítson öttengelyes párhuzamossal).

Fekvő szerszám esetén minden kilépési emelést a söpört szerszám pontos távolsága igazol. Az a visszahúzó gyorsmenet, amely nem tud egyenesen felemelkedni, először az érintkezési normális mentén távolodik el.

## Haladó Swarf

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-advanced-swarf" /> }} ![Vonalfelületű oldalfelület mentén egymást követő durva és finom fogások nézete.](../../../operation-paths.svg#AdvancedSwarf)

**Mire való:** Swarf a durvától a finom felé haladva. Minden nagyoló fogás a négyszeresére lazítja a Cusp height értékét, és megduplázza a távközt; az utolsó fogás a megadott Cusp height értékre vág. A Swarf helyett ezt válassza, ha egy fogás egyszerre túl sokat venne le.

A beállítások azonosak a Swarf beállításaival, ezen felül a Passes lapfülön ott a **Pass count**: új műveletnél 2, értéke 1 és 4 között lehet (a panel erre korlátozza). Az elutasítások azonosak a Swarf elutasításaival.

## Forgótengelyes kontúr

<!-- catalog:examples:start -->
**Példák**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-contour" /> }} ![Az illesztett forgástengely körüli gyűrű alakú fogások nézete.](../../../operation-paths.svg#RotaryContour)

**Mire való:** esztergált munkadarab simítása a tengelye körüli gyűrűkben, a sugáriránytól mért szerszámdöntéssel. A tengely a művelet **Rotation axis** beállítását követi, ennek hiányában a felszerelt gépet, ennek hiányában a modellre végzett illesztést. A tengelyén álló alkatrészhez válassza; a fekve elhelyezett rúd a Forgótengelyes párhuzamos feladata. A Forgótengelyes kontúr és a Forgótengelyes párhuzamos eszköztárikonja ezt a különbséget mutatja: álló Z alkatrésztengely, illetve vízszintes X alkatrésztengely.

**Kijelölés:** nincs.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Felső Z / Alsó Z | az illesztett tengely menti állomásokra leképezve: a Top ott van, ahol a futás kezdődik, a Bottom ott, ahol véget ér |
| Magasságok | Biztonsági távolság sugara | ki; amíg be van kapcsolva, a sugár határozza meg a gyorsmeneteket és az átkötéseket, a Clearance Z mezőnél pedig egy megjegyzés marad. A Clearance Z biztonsági távolságot tartsa a munkadarab felett: az alatta lévő érték megváltoztathatja a programot. A Top Z és a Bottom Z megmarad: ezek a tengely menti állomások |
| Fogások | Előredöntés / oldalirányú döntés / legnagyobb döntés | 0 / 0 / 90, a sugáriránytól mérve |
| Fogások | Barázdamagasság | 0.05: az állomások a barázdacsúcs-törvény szerint követik egymást lefelé |
| Ráállás / leállás | Lead in/out (ráállás / leállás) / Lead arc radius | Nincs: sugárirányú bemerülés befelé és sugárirányú kiemelés kifelé (a Tangential 2 mm-es sugarat ad kezdőértéknek) |
| Előtolások | Előtolás / Bemerülő előtolás / Egyenirányú marás | 1200 / 300 / be |

**Lead in / Lead out (ráállás / leállás).** Ha a **Lead in/out** beállítása **Tangential**, minden olyan fogás (Rotary Contour esetén minden gyűrű), amelybe sugárirányú bemerülés lép be, a **Lead arc radius** sugarú félkörön fut rá az alkatrészre, amely a kezdőpontjában érinti a fogást. Minden fogás, amelyet sugárirányú kiemelés hagy el, a tükrözött félkörön fut le. A kör a fogás és a sugárirány síkjában fekszik, ezért a bemerülés az alkatrésztől két sugárnyira áll meg. A szerszám a rávezetés alatt egyetlen helyzetet tart, ezért a forgótengely nem fordul el. A program minden rávezetést ugyanazzal a gömb-biztonságitávolság ellenőrzéssel vet össze az alkatrésszel, mint a fogásokat, és a rávezetésnek a visszahúzási sugár alatt kell maradnia. Rotary Parallel esetén **Stock to leave** megadásakor az ellenőrzés a vele megnövelt gömböt, szárat és szerszámtartót veszi figyelembe, így a rávezetés is megtartja a ráhagyást. Rotary Parallel esetén **Do not touch** elemek mellett minden rávezetésnek azok biztonsági távolságát is meg kell tartania. Középen nem forgácsoló szerszámmal az előgyártmányba bemerülő rávezetést a program nem írja ki. Az ellenőrzésen elbukó rávezetés kimarad: az adott fogás megtartja a bemerülését vagy kiemelését, és egy megjegyzés megnevezi a fogást és az okot. A megjegyzések a kiírt rávezetések számát is megadják. A nem sugárirányú átkötés nem kap rávezetést, például a függőlegesen álló, sugárirányú magasságok nélküli alkatrész axiális átkötései. A nem 0 feletti számként megadott sugarat a program elutasítja és megnevezi. Rotary Parallel esetén a Tangential rávezetést sík végű szármaróval vagy sarokrádiuszos szerszámmal szintén megnevezve utasítja el ("a pass lead ... is not proved for a flat or bull-nose tool yet - set the pass lead to none"), valamint **Stepdown** megadásával együtt is ("a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty"): a nagyolási szinteknél kapcsolja ki a rávezetést, vagy hagyja üresen a fogásmélységet. A **None** a rávezetés nélküli, változatlan program.

**Resolved rotation axis.** A **Passes** lapfülön a Forgótengelyes kontúr, a Forgótengelyes párhuzamos, a Forgótengelyes eltolás, a Forgótengelyes áramlás és a Forgótengelyes vezetett művelet megjeleníti a **Resolved rotation axis** mezőt a forrásával (**Stated by operation** – a művelet adja meg, **Stated by machine** – a gép adja meg, vagy **Fitted from model** – a modellre illesztve), az **Axis point (setup frame)** értéket (tengelypont a felfogás koordináta-rendszerében) és az **Axis direction** értéket. A sorok a művelet éppen szerkesztett beállításait olvassák, és ugyanazt a meghatározó eljárást használják, mint a generálás. **Unavailable** jelzést mutatnak, ha az eljárás nem tud egyenest adni.

**Gyakori elutasítások:** "the model's normals share no rotation axis - a turned workpiece is rotary work; finish a freeform with the 5-Axis kinds" (a modell normálisainak nincs közös forgástengelye; az esztergált munkadarab forgótengelyes feladat; szabad formájú felületet az öttengelyes típusokkal simítson); "every axis fits this model equally - it curves the same the world around; domed ground is 5-Axis Contour or Parallel work" (az illesztés minden tengelyre egyformán jó, mert a modell minden irányban egyformán görbül; a kupolás terület az öttengelyes kontúr vagy párhuzamos feladata); "the work's axis lies flat on the table - a laid bar is finished with passes along it: Rotary Parallel" (a munkadarab tengelye fekszik az asztalon; a fekvő rudat a hossza mentén haladó fogásokkal kell simítani: Forgótengelyes párhuzamos).

**Alkatrész, amely nem forgástest.** Megadott forgótengely-egyenes esetén (a művelet saját tengelye vagy a gépé) a Forgótengelyes kontúr az ovális, bütykös vagy lelapolt alkatrészt gyűrűkkel simítja. Minden tengely menti állomáson a gömbvég egyszer körbejárja az alkatrészt, sugárirányban ráejtve, és a söpört gömb ellenőrzése minden mozgást igazol. A gyűrű ott áll meg, ahol a sugárirányú gömbvég nem tud simítani: a gömb egyenlítőjénél lévő felületnél, a gömbnél keskenyebb területen, vagy ahol a megadott szár vagy szerszámtartó 0.5 mm-en belül van az alkatrészhez. Egy megjegyzés minden megállástípust megnevez a tengely menti állomásaival és az ott maradt anyaggal. Az ellenőrzés nem jelzi a hiányzó fogást, ezért ezt az anyagot egy másik művelettel simítsa le. Ilyen alkatrészen az előredöntést, az oldalirányú döntést, a sugárirányú sávot, a kijelölt felületeket és a Do not touch elemeket a program elutasítja, és megnevezi. Minden zárt gyűrű egy teljes fordulattal, azonos irányban forgatja az A tengelyt, így az A gyűrűről gyűrűre tovább csavarodik, és a következő művelet csavarja vissza. Ez ciklusidőbe kerül: 360 fok/perc A előtolás mellett minden gyűrű legalább egy percig tart. A program megjegyzése megadja a fordulatok számát.

<a id="height-cylinders-of-the-rotary-kinds"></a>

### A forgótengelyes típusok magassághengerei

Az a magasság, amely a forgástengely körüli sugár, a 3D nézetben a tengely körüli átlátszó hengerként jelenik meg. A henger a saját magasságának színét viseli (biztonsági távolság, visszahúzás, felső, alsó), mindkét végén egy kör, a hossza mentén vonalak, halvány kitöltés és névcímke tartozik hozzá. Kissé az előgyártmány előtt kezdődik, és kissé utána ér véget. Előgyártmány nélkül a modellt fogja át.

- A Forgótengelyes kontúr, a Forgótengelyes párhuzamos és a Forgótengelyes eltolás esetén a henger ott áll, ahová a **szerszámcsúcs** kerül. A sugár nélküli magasság egy Z érték, és sík lapként jelenik meg. Amíg a **Clearance radius** be van kapcsolva, a gyorsmeneti mozgások ezt a sugarat használják, nem pedig az oldalon felette lévő Clearance Z biztonsági távolságot.
- A Forgótengelyes párhuzamos műveletnél **Stock to leave** esetén a gyorsmeneti mozgások és az átkötések a ráhagyás mértékével kijjebb vannak, mint a henger. Például 0.5 mm ráhagyásnál a 16.2 mm-es biztonsági távolság henger gyorsmeneti mozgásai 16.7 mm-en vannak.
- A Forgótengelyes áramlás és a Forgótengelyes vezetett esetén a henger ott áll, ahová a **gömbközéppont** kerül. A névcímkén és a magasságok jelmagyarázatában a "(ball center)" (gömbközéppont) felirat olvasható.
- A Forgótengelyes kontúr és a Forgótengelyes párhuzamos esetén az átkötések a két sugár közül a kisebbiken ugranak át. Ha ott a Retract (visszahúzás) értéket a Clearance (biztonsági távolság) fölé állítja, a hengere a biztonsági távolság sugaránál jelenik meg.
- A henger követi az értéket, miközben szerkeszti. A magasságok jelmagyarázata az értéket "R" jelöléssel adja meg.
- A kattintás a hengeren át az alkatrészre jut. A henger egyetlen szerszámpályát sem változtat meg.
- Ha a nézet nem mutat hengert, a tengely vagy a sugár nem olvasható ki. Például a "Stock OD" (előgyártmány külső átmérője) előgyártmányt igényel.

<a id="rotary-parallel"></a>

## Forgótengelyes párhuzamos

<!-- catalog:examples:start -->
**Példák**

- [multiaxis/wrap-right-inch](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrap-right-inch)
- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-parallel" /> }} ![Rúd mentén, egymást követő forgótengely-helyzetekben végzett fogások nézete.](../../../operation-paths.svg#RotaryParallel)

**Mire való:** esztergált rúd simítása az illesztett tengelye mentén haladó, a körbefordulás mentén elosztott fogásokkal. Az asztalon fekvő rúdhoz válassza.

A beállítások megegyeznek a Rotary Contour beállításaival (a Heights lapon a **Clearance radius** megjegyzést is beleértve), ezekhez jön még: **Stepover** (Auto: a barázdacsúcs törvénye szerint, a körülfordulás mentén; a megadott érték a körülfordulás menti osztásköz). A magasságait a rúd tengelye körüli sugárként olvassa. A 3D nézet a beállított sugarat átlátszó hengerként mutatja (lásd: [Magassághengerek](#height-cylinders-of-the-rotary-kinds)).

**A szerszám.** Gömbvégű maró, sík végű szármaró vagy sarokrádiuszos szerszám. Az utóbbi kettő a gömb fogásait követi, és minden pont addig tolódik kifelé, amíg a valódi maró fel nem fekszik az alkatrészre.

> A sík végű szármaróval vagy sarokrádiuszos szerszámmal készült program **még nem posztolható**. Az ellenőrzés megtalálja a valódi maró túlvágását, de nem méri a maró által meghagyott anyagot, ezért a posztolást elutasítja. A ténylegesen leforgácsolni kívánt alkatrészhez használjon gömbvégű marót.

Ezzel a két szerszámmal a művelet a következőket utasítja el, és meg is nevezi őket:

- nem kerek alkatrész;
- ráhagyás;
- **Do not touch** elemek;
- előre- vagy hátradöntési szög;
- kijelölt felületek;
- sugárirányú felső vagy alsó magasság;
- a modell valamelyik végén túlnyúló előgyártmány;
- olyan szerszám, amely a közepén nem forgácsol, olyan esetben, amikor rámpázó belépésre lenne szüksége.

A Passes lapon a **Stock to leave** (mm, alapértéke 0) sugárirányú ráhagyást hagy az alkatrészen, mint a Rotary Flow műveletnél (lásd ott: [Ráhagyás](#stock-to-leave-on-the-rotary-ball-kinds)).

<a id="stepdown-on-rotary-parallel"></a>

### Fogásmélység a Rotary Parallel műveletnél

A Passes lapon a **Stepdown (radial)** (mm, alapértéke üres) szintenként nagyolja a rudat ugyanazokkal a fogásokkal, amelyek a simítását is végzik, mint a Rotary Flow műveletnél (a szintekről, a kihagyott üresjáratról, az átkötő hengerekről és a **Max passes** beállításról lásd: [Fogásmélység a Rotary Flow műveletnél](#stepdown-on-rotary-flow)). Az eltérések:

- A fogások tervezése egyszer történik, a művelet **Stock to leave** értékénél. Minden szint ezeket a fogásokat a forgástengely körüli saját hengerén kívül tartja, így minden szint a simítási raszter, amely megemelkedik ott, ahol az alkatrész a hengeren belül van.
- Az üresjárat kihagyása az előgyártmányt a felfogás előgyártmánya köré írt hengernek tekinti, nem pedig pozícióról pozícióra olvassa. Ezért egy lépcsős rúd felett több üresjárat fut előtolással, mint a Rotary Flow műveletnél, kevesebb soha. Előre- vagy hátradöntés esetén a felette lévő szint által már leforgácsolt mozgások újra előtolással futnak le.
- Minden szint a sugár mentén lép be minden általa forgácsolt szakaszba. Ezért a fogásmélység használatához középen forgácsoló gömbvégű maró kell: a csak rámpázva belépni képes szerszámot a program elutasítja és megnevezi.
- A szintek sora a tetejét a felfogás előgyártmányából, az alját az alkatrészből veszi. A Heights lapon megadott sugárirányú **Top** vagy **Bottom** értéket a program elutasítja és megnevezi; a Z sáv (a Part Z Top és Bottom értéke) továbbra is behatárolja a fogásokat a rúd mentén. A kijelölt felületek minden szint fogását a kijelölések fölött tartják.
- A **Do not touch** elemeket csak az egyetlen fogásos megmunkálás kerüli el. Ha bármilyen ilyen elem van, a program a fogásmélységet elutasítja és megnevezi: törölje az elemeket, vagy hagyja üresen a fogásmélységet. Az az alkatrész, amely nem forgástest (körbetekert fogások), szintén nem kaphat fogásmélységet.
- A program minden szintet a tervezett gömbbel ellenőriz az alkatrészhez képest. Az olyan fal mellett, amelynek felülete a sugárra keresztirányba néz (például egy reteszhorony oldalánál), azt a szintet, amelynek a falba kellene visszahúzódnia, a program elutasítja és megnevezi, és soha nem forgácsolja le.
- Üresen hagyva ugyanazt a programot adja, mint korábban, és a projektfájl nem írja ki a kulcsokat. MCP-n keresztül a `stepdown` és a `max_passes` értékét a `add_operation` vagy a `edit_operation` `params` mezőjében állítsa be. A 0-nál nem nagyobb fogásmélységet, az 1-nél kisebb Max passes értéket, illetve a fogásmélység nélkül megadott Max passes értéket a program elutasítja, amikor alkalmazza vagy megnyitja a fájlt.

**Gyakori elutasítások:** "the work stands on its axis - passes along a standing bar are its rings: Rotary Contour" (a munkadarab a tengelyén áll: az álló rúd menti fogások a gyűrűi, ehhez a Rotary Contour való); "Rotary Parallel reads its ... height as a radius about the bar's axis: ... mm does not clear the work's ... mm radius - raise it" (a magasságot a rúd tengelye körüli sugárként olvassa, és ez nem haladja meg a munkadarab sugarát: növelje); "Rotary Parallel: a stepdown needs the setup's stock ..." (a fogásmélységhez szükség van a felfogás előgyártmányára); "Rotary Parallel: a stepdown reads its top from the stock's radius and its bottom from the part ..." (a fogásmélység a tetejét az előgyártmány sugarából, az alját az alkatrészből veszi); "Rotary Parallel: a stepdown enters each span along the radius ... it needs a centre-cutting ball ..." (a fogásmélység a sugár mentén lép be minden szakaszba, ezért középen forgácsoló gömbvégű maró kell); "Rotary Parallel: ... needs N levels, but max passes is M - raise max passes or the stepdown" (N szint kell, de a fogások maximális száma M: növelje a max passes értékét vagy a fogásmélységet); "Rotary Parallel: a stepdown is not read against "Do not touch" items (...) - clear them on this operation, or leave the stepdown empty ..." (a fogásmélység nem veszi figyelembe a Do not touch elemeket: törölje őket ennél a műveletnél, vagy hagyja üresen a fogásmélységet); "Rotary Parallel: a stepdown cuts radial levels of a part that turns about its axis, and this part is no revolve ..." (a fogásmélység a tengelye körül forgó alkatrész sugárirányú szintjein vesz fogást, ez az alkatrész pedig nem forgástest); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (a max_passes a fogásmélység szintjeit korlátozza: adja meg a stepdown értékét, vagy törölje a max_passes értékét); "Rotary Parallel with a flat end mill: a pass lead (its moves are added after the seat and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none" (a fogás rávezetése sík végű szármarónál vagy sarokrádiuszos szerszámnál még nincs igazolva: állítsa a pass lead értékét none-ra) (ugyanez "a bull-nose tool" szöveggel); "Rotary Parallel: a tangential lead's arc is proven against the part, not against the stock the stepdown's levels leave - turn the tangential lead off, or leave the stepdown empty" (az érintőleges rávezetés íve az alkatrészhez, nem a fogásmélység szintjei által meghagyott előgyártmányhoz képest van igazolva: kapcsolja ki az érintőleges rávezetést, vagy hagyja üresen a fogásmélységet).

A **Geometry > Boundary** alatt a **Do not touch** modellfelületeket vagy élláncokat véd, mint a 3D Finish műveletnél (arról, hogyan állnak meg náluk a fogások, lásd: [Rotary Guided](#rotary-guided)).

## Rotary Offset

<!-- catalog:examples:start -->
**Példák**

- [multiaxis/wrapped](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/wrapped)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-offset" /> }} ![Egy esztergált munkadarab köré csavarodó nagyoló fogások nézete.](../../../operation-paths.svg#RotaryOffset)

**Rendeltetése:** esztergált rúd nagyolása körbetekeréssel: minden szint egy sugárirányú fogásvételt hánt le a felületről, a fogások a rúd körül elosztva. A Rotary Contour vagy a Rotary Parallel előtti nagyoláshoz válassza.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Felső Z / Alsó Z | pozíciók az illesztett tengely mentén; a szintek sora csak ezek között nagyol |
| Magasságok | Biztonsági távolság sugara | ki; amíg be van kapcsolva, a Clearance Z sor rejtve van: a Rotary Offset nem olvassa a Clearance Z értékét, és ez az érték visszatér, amikor a sugár ki van kapcsolva. A Top Z megmarad: ez egy pozíció a tengely mentén |
| Magasságok | Fogásmélység (radiális) | 5 |
| Fogások | Marási szélesség | 3, a rúd körüli kiterített ívhosszban mérve |
| Fogások | Ráhagyás | 0 |
| Fogások | Stratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Fogások | Előredöntés / oldalirányú döntés / legnagyobb döntés | 0 / 0 / 90 |
| Fogások | Tűrés | 0.05 (az ellenőrzés tűréskerete) |
| Ráállás / leállás | Belépés | Bemerülés, sugárirányban lefelé (lehet még Ramp, Helix, Arc) |
| Ráállás / leállás | Szint vége | Egyenes kiemelés (lehet még Arc) |

**Belépés és szintvég.** Ha a **Entry** értéke **Plunge**, minden szint a sugár mentén lefelé, az előgyártmányba való bemerüléssel kezdődik. A **Ramp** és a **Helix** a fogás mentén vagy egy furat körül ereszkedik le az egyes szintekre. A rámpaszög és a csavarvonal szöge valódi szög a szerszámcsúcsnál, az egyes szintek sugarán, nem a kiterített lapon, ezért a belépés egyetlen szakasza sem meredekebb a beállított szögnél (a gömb középpontja, amely kijjebb van, laposabb szögben halad). A menetemelkedésével megadott csavarvonal fordulatonként megtartja ezt a süllyedést. A saját szög nélküli Ramp a szintek közötti rámpaszöggel cikcakkozik. Ha a **Entry** értéke **Plunge**, semmit sem képez le a program: a gyűrű mentén rámpázó, Keep down típusú szintek közötti átkötés a kiterített lapon mért, szintek közötti rámpaszögét tartja meg. Ha a **Level end** értéke **Arc**, minden szint egyenes kiemelés helyett negyedkörívvel végződik, amely az utolsó fogása mentén emelkedik. A sugara az ívsugár, vagy ha nincs ívsugár megadva, a szerszámátmérő.

Minden belépésnek és minden leállásnak el kell férnie a szint által már kiürített területen, a biztonsági távolság sugara alatt, és a szerszámhelyzetekkel ellátott programban nem érheti az alkatrészt. Ahol valamelyik nem fér el, az a szint megtartja a bemerülést, illetve az egyenes kiemelést. Az állapotsor a sugarával nevezi meg a szintet, és megadja az okot, például "level R 12.000: lead-out: the arc's lead room is blocked - a straight lift instead". Ha egy belépés vagy leállás a szerszámhelyzetekkel ellátott programban túl közel kerül az alkatrészhez (a gömb, vagy felette a szerszám a tengelyhelyzete mentén, az esetleges előre- vagy oldaldöntéssel együtt dőlve: a vágóélei, a szára és a szerszámtartója a saját átmérőjükkel, illetve a szerszám megrajzolt nyaka és modellezett szerszámtartóteste, ahol van ilyen), minden szint a bemerülést és az egyenes kiemelést használja, és az állapotsor megadja, miért. A program ezt a programot is ugyanígy ellenőrzi; ha ez sem felel meg, a műveletet mindkét okkal elutasítja. A **Level end: Arc** csak a Rotary Offset műveletnél érhető el. MCP-n keresztül ez a `links.approach.level_exit_arc` műveleti paraméter (`true` az ívhez). A projektfájl csak akkor írja ki ezt a kulcsot, ha az ív be van kapcsolva.

Ha a **Strategy** értéke **Zigzag**, minden szint egy záró gyűrűvel fejezi be a falait. Ez eltávolítja a sorvégek közötti barázdacsúcsokat a lapolásokon és a sorokra merőleges egyéb falakon. A teljes körülfordulást átfogó gyűrű kihagyja a varrat megkettőzött éleit, így nem forgácsolja kétszer ugyanazt a varratvonalat. A varratot át nem fogó határolás a szokásos módon záródik. Vizsgálja meg a generált pályát; ez nem változtat az Adaptive stratégia alább leírt, varrattal kapcsolatos elutasításain.

A körbetekerés egy varrat mentén nyitja fel az alkatrészt. Ahol egyetlen varratszög sem kerüli el az alkatrész elemeit, például egy STEP fájlból származó lépcsős dobnál, amelynek palástjába körbetekert zseb van kialakítva, a körbetekerés a varratát egyenesen átvezeti a külső palást vagy egy véglap egyik sima sávján, a legszélesebb ilyen sáv közepén, minden elemtől távol. Az alkatrészt csak akkor utasítja el, ha egy elem teljesen körbefut, és így minden szög metszi.

**Gyakori elutasítások:** "the rotary wrap needs a closed solid, but the mesh is open: ... edges bound one facet only (a hole in the skin)" (a forgótengelyes feltekeréshez zárt test kell, de a rácsháló nyitott: egyes élek csak egy lapkát határolnak, azaz lyuk van a héjon); "at every angle the seam could take (a feature all the way round), ..." (minden szögnél, ahová a varrat kerülhetne, mert egy elem teljesen körbeér); "a feature that is not turned (a flat, a keyway, a cross hole) crosses the rotary wrap's seam ..." (egy nem esztergált elem, például lapolás, reteszhorony vagy keresztfurat metszi a feltekerés varratát); "the wrapped work has no radial extent to rough" (a feltekert munkadarabnak nincs nagyolható sugárirányú kiterjedése); "the height window leaves no station of the work to rough" (a magasságtartomány a munkadarab egyetlen helyét sem hagyja meg nagyolásra).

<a id="rotary-flow"></a>

## Rotary Flow

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-flow" /> }} ![Egy esztergált rotor két kijelölt csavarvonalas éle között átmenetet képező flow fogások nézete.](../../../operation-paths.svg#RotaryFlow)

**Mire való:** esztergált alkatrész csavarvonalas sávjának, például csavarrotor oldalfelületének vagy spirális horonynak a simítása folyamatos, 4 tengelyes forgótengelyen. A fogások az egyik kijelölt vezetőéltől fokozatosan mennek át a következőbe, így minden fogás követi a csavarvonalat. Akkor válassza, ha a kontúrgyűrűk (Rotary Contour) vagy az egyenes fogások (Rotary Parallel) rossz szögben keresztezik a sávot.

**Kijelölések:** egy vagy több élláncot a Geometry fülön: a sáv éleit. Nincs Top Z és Bottom Z: a kijelölt láncok határolják a sávot. A kijelölt láncok egyetlen rendezett halmazként értelmeződnek:

- Két lánc esetén egy sáv megmunkálása történik a kettő között.
- Három vagy több lánc esetén minden szomszédos párhoz egy sáv megmunkálása történik. A közös határolási láncra egy fogás készül, nem kettő.
- Egyetlen csavarvonalas lánc a teljes körülfordulást megmunkálja: a második éle ugyanannak a láncnak a következő menete.
- A párjával ellentétes irányú láncot a program visszafelé járja be, és ezt a megjegyzések jelzik. A kijelölést nem kell megfordítania.

A Rotary Flow forgótengelyes művelet elutasít minden olyan vezetőlánc-készletet, amelyben bármelyik két vezetőlánc találkozik vagy keresztezi egymást, nem csak a szomszédosak esetén. Az elutasítás megnevezi a két vezetőláncot és a kereszteződési pontot.

**Forgástengely.** A tengely megadott, nem csak illesztett: a művelet saját tengelye, ennek hiányában a gépnek a nullponteltoláson átmenő forgótengelye. Ha egyik sincs, a program a tengelyt a modellre illeszti, ugyanúgy, mint a Rotary Contour kontúrműveletnél.

A megadott tengelyhez nem kell forgástest alak. A ferdén levágott henger (az egyik vége merőleges, a másik szögben vágott), a csavarrotor, az ovális vagy lebenyes alkatrész és a D alakban lapolt darab elfogadja a megadott egyenest, akár a művelet saját tengelye, akár a gép forgótengelyének egyenese. Az ellenőrző magát a megadott egyenest olvassa, sohasem egy újraillesztést. Ha az alkatrész megbízható illesztése ugyanarra az egyenesre esik, a program elfogadja a megadott egyenest. Ha a megbízható illesztés más egyenesre esik, a program elutasítja a műveletet olyan szöveggel, amely megnevezi az alkatrész saját illesztett tengelyét, és kéri az alkatrész beigazítását; a megadott egyenest sohasem írja felül szó nélkül. A megbízható forgástest alak nélküli (szabad formájú) alkatrész az elsőként megadott egyenest fogadja el. Az olyan alkatrésznél, amely forgástest néhány végoldali elemmel, például ferde végsíkkal, a szűrő eltűri az eltérő lapok kisebbségét. A gömb eléri a lebenyes alkatrész völgyeit, és a söpört gömbös ellenőrzés továbbra is minden kiadott mozgást minden lapkával szemben igazol. A többi forgótengelyes művelettípus továbbra is elutasítja a nem forgástest alakú alkatrészt.

**A fogás ne essen a szerszám csúcsára.** A gömbvégű maró a csúcsánál szinte nulla forgácsolási sebességgel forog, ezért dörzsöl, ahelyett hogy forgácsolna. A Passes lap e sora a fogást eltolja a szerszám középvonalától, két, ugyanazt a feladatot ellátó módszer egyikével. Válasszon egyet a legördülő listában; alatta csak az adott módszer sorai jelennek meg, egy sorral, amely megmondja, mit csinál a gépen:

- **Off** (az alapértelmezés): a szerszám a tengely felett áll, és a középvonalán vesz fogást.
- **Tilt the tool** (a szerszám billentése): a **Tool lead angle**, **Side tilt angle** és **Max tilt** sor. A szerszám a megadott szögekkel dől el a sugáriránytól; a **Max tilt** az a kúp, amelyet a döntés kinyithat, és semmi mást nem korlátoz. Két forgótengelyes gépen mindkettő mozog a döntés megtartásához. Egy forgótengelyes gépen (4 tengelyes asztal) az előtartási szög a szerszámot e forgótengely körül fordítja el, arra az oldalra döntve, amerre az egyes fogások a tengely körül fordulnak; a tengely mentén futó fogást, illetve a mindkét irányba forduló fogást (S alakú vezetőgörbe) a generálás megnevezve elutasítja, ahogyan az oldalirányú döntést is, amely a szerszámot a forgótengely felé billenti. Az olyan maró-eszterga központon, amelynek egyetlen forgótengelye az orsó C tengelye, a C érték a hajtott szerszámot a radiális helyzetében tartja, ezért a generálás minden döntést megnevezve elutasít. A szerszám a levegőben, az alkatrész fölött veszi fel a fogás döntött helyzetét, és ebben a döntött helyzetben végzi a bemerülést lefelé, az alkatrészig.
- **Shift the tool** (a szerszám eltolása): a **Lateral shift** sor. A szerszám függőlegesen, a sugárirányban marad, a gömb pedig ennyivel a tengely mellett áll, így az oldala vesz fogást, nem a csúcsa: a pozitív érték az elülső oldal (gépi -Y, +X körüli A tengelyen), a negatív érték a hátsó. A magasságok továbbra is a sugárirányú részt jelentik. Az eltoláshoz megadott tengely kell (a művelet saját tengelye vagy a gép forgótengelye); illesztett tengellyel a program elutasítja, mert az illesztett tengelynek nincs elülső és hátsó oldala. Ha az eltolás olyan nagy, hogy a gömb nem éri el az alkatrészt, a program megnevezve utasítja el.

A módszer váltása a legördülő listában nem változtat értéket: a régi módszer a programban marad, amíg meg nem ad egy értéket az újban, ekkor pedig félreteszi. Az **Off** mindkét módszert 0 értékre állítja; amíg az oldal a műveleten marad, egy módszer ismételt kiválasztása visszahozza az értékeit. Az a projekt, amely döntést és eltolást is megad (mert még azelőtt mentették, hogy a kettő kizárta egymást, vagy MCP-n keresztül állították be), javítandóként mutatja a választást, mindkét módszer soraival nyitva, és a generálás elutasítja: "Rotary Flow: lead/side tilt and shift both set; pick one". Állítsa az egyiket 0 értékre, vagy válassza ki a megtartandó módszert.

**A szerszám.** Gömbvégű maró, sík végű szármaró vagy sarokrádiuszos szerszám. Az utóbbi kettő a gömb áramlási fogásait követi: minden pont a szerszámtengely mentén addig tolódik kifelé, amíg a valódi maró fel nem fekszik az alkatrészen. Sík lapon a szerszám merőlegesen áll a síkra, ahogyan a gömb helyzete is, és egyetlen mozgással halad át rajta.

> A sík végű szármaróval vagy sarokrádiuszos szerszámmal készült program **még nem posztolható**. Az ellenőrzés megtalálja a valódi maró túlvágását, de nem méri a maró által meghagyott anyagot, ezért a posztolást elutasítja. A ténylegesen leforgácsolni kívánt alkatrészhez használjon gömbvégű marót.

Ezzel a két szerszámmal a művelet a következőket utasítja el, és meg is nevezi őket:

- ráhagyás;
- fogásmélység;
- fogás rávezetése: "Rotary Flow with ...: a pass lead (its moves are planned and proved for a ball) is not proved for a flat or bull-nose tool yet - set the pass lead to none";
- előre- vagy hátradöntési szög;
- oldalirányú eltolás;
- a **Spiral** és a **Spiral lap** átkötési stílus (használja a **Lift** stílust).

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság sugara | 25 az előgyártmány teteje felett, a tengely körüli, gömbközéppontra vonatkozó sugárként értelmezve; [hengerként](#height-cylinders-of-the-rotary-kinds) jelenik meg |
| Magasságok | Visszahúzási sugár | ki: az átkötések a biztonsági távolság sugarán |
| Fogások | Forgástengely | a gépet követi |
| Fogások | A fogás ne essen a szerszám csúcsára | Off: a gömb a tengely felett áll |
| Fogások | Ráhagyás | 0: a gömb az alkatrészen halad |
| Fogások | Fogásmélység (radiális) | Egy fogás: a teljes mélység egy szinten (lásd: [Fogásmélység a forgótengelyes Rotary Flow műveletnél](#stepdown-on-rotary-flow)) |
| Fogások | Fogások max. száma | Nincs felső korlát; a fogásmélység megadása után jelenik meg |
| Fogások | Marási szélesség | Auto: a barázdacsúcs törvénye szerint; a megadott érték a sáv legkülső sugarán mért távolság |
| Fogások | Átkötés módja | Lift |
| Fogások | Előtartás / oldalirányú döntés / legnagyobb döntés (Tilt) | 0 / 0 / 90 |
| Fogások | Oldalirányú eltolás (Shift) | 0 |
| Fogások | Barázdamagasság | 0.05: a fogások közötti barázdacsúcs megengedett mértéke |
| Ráállás / leállás | Érintőleges rá- és elvezetés | ki: sugárirányú bemerülés minden fogásra és sugárirányú kiemelés róla; be: sugár mm-ben (bekapcsoláskor 2) |
| Előtolások | Előtolás / Bemerülő előtolás / Egyenirányú marás | 1200 / 300 / be |

<a id="stock-to-leave-on-the-rotary-ball-kinds"></a>

### Ráhagyás a forgótengelyes, gömbvégű művelettípusoknál

A **Stock to leave** a Passes fülön (mm, alapértelmezés szerint 0) anyagot hagy az alkatrészen egy későbbi fogás számára. Ugyanúgy működik a forgótengelyes Rotary Flow, Rotary Guided és Rotary Parallel műveletnél. A gömb középpontja ennyivel távolabb áll az alkatrésztől a felület normálisa mentén: a művelet `r + stock to leave` sugarú gömböt tervez az alkatrészre. A fogások megállási helyeit a meredek végeknél és a vékony végeknél, valamint a söpört gömb védelmeit a program erre a nagyobb gömbre számítja, így minden mozgás megtartja a ráhagyást. Az NC program továbbra is a valódi gömb csúcsát adja meg.

- Használja nagy gömbbel végzett nagyoláshoz vagy elősimításhoz, majd simítson ugyanazzal a művelettípussal és kisebb gömbbel, 0 értékkel.
- A Verify a programot a ráhagyással megnövelt alkatrészhez viszonyítva ítéli meg. A ráhagyást nem jelenti maradékanyagként. A ráhagyásba behatoló gömb belemarásnak számít. A fogások közötti barázdacsúcsot a valódi gömbre, a megnövelt felületen méri, így a barázdacsúcs az, amelyet a valódi gömb hagy.
- Az oldallépés korlátja a valódi gömbé. A valódi gömbhöz 0 értéknél túl nagy oldallépést a program ráhagyás mellett is elutasítja.
- A 0 ugyanazt a programot adja, mint korábban, és a projektfájlba nem kerül be a kulcs.
- A negatív értéket a program az alkalmazásakor vagy a fájl megnyitásakor elutasítja. Az olyan nagy értéket, amelynél a megnövelt gömbnek nincs véges mérete, generáláskor utasítja el.
- A megjegyzések (Notes) megadják a ráhagyást.
- A biztonsági távolság és a visszahúzás sugara gömbközéppontra vonatkozó sugár, ezért nem változik. A forgótengelyes Rotary Parallel műveletnél ezek a szerszámcsúcsra vonatkozó sugarak: a gyorsmeneti mozgások és az átkötések ilyenkor a ráhagyás mértékével kijjebb vannak.
- A forgótengelyes Rotary Parallel műveletnél a megadott sugárirányú sáv határolja a fogást: a fogások a ráhagyással együtt a megadott Top R és Bottom R között maradnak. Ha egy fogás nem tud a sávban maradni, a program elutasítja a műveletet, és megnevezi a mozgást. A Rotary Guided műveletnél a sáv gömbközéppontra vonatkozó sugarakban értendő, ezért a ráhagyás nem változtatja meg.
- A következő műveletet a program a deklarált előgyártmányhoz viszonyítva ítéli meg, nem ahhoz az előgyártmányhoz, amelyet a ráhagyással végzett fogás hagyott. Ez biztonságos, de a következő művelet olyan előgyártmányrészben lévő átkötést vagy szerszámtartót jelezhet, amelyet már eltávolítottak.

<a id="stepdown-on-rotary-flow"></a>

### Fogásmélység a forgótengelyes Rotary Flow műveletnél

A **Stepdown (radial)** a Passes fülön (mm, alapértelmezés szerint üres) szintekben nagyolja a sávot, ugyanazzal a folyásmintával, amellyel a simítás készül. Minden szint a simítás mintája, a forgástengely körüli hengeren kívül tartva:

- Az első szint hengere egy fogásmélységgel a felfogás előgyártmányának külső sugarán belül van. Minden további szint egy fogásmélységgel beljebb tart. Az utolsó szint maga a simítás mintája, a művelet saját **Stock to leave** értékénél (vagy ha ez 0, az alkatrészen).
- Ahol az alkatrész egy szint hengerén belül van, ott az a szint a hengeren halad. Ahol az alkatrész a hengeren kívülre nyúlik, ott a szint az alkatrészen halad. Így egyik állomáson sem vesz egy szint sem egy fogásmélységnél többet a fölötte lévő szint alatt, sugárirányban mérve. Ez a felsőbb szintek számára túl keskeny horonyban ugyanúgy érvényes, mint a szabad átmérőn.
- Minden szintet a ráhagyással megnövelt alkatrészhez képest ellenőriz a program, ugyanazon szabály szerint, mint a ráhagyásnál. A Verify mozgásonként távolítja el az előgyártmány anyagát, így minden szint szárát és szerszámtartóját ahhoz az előgyártmányhoz képest ellenőrzi, amelyet az előtte lévő szintek hagytak.
- **Az üresjárat kimarad.** Az olyan mozgás, amelynél a teljes szerszám az előgyártmányon kívül marad, nem történik meg előtolással. Az a mozgás sem történik meg újra előtolással, amelynek a fogását egy fölötte lévő szint már elvégezte. A **Lift** összekötési stílusnál a menet azokra a szakaszokra bomlik, amelyek valóban fogást vesznek. Két szakasz között a szerszám visszahúzással az összekötő hengerre áll, indexál és bemerül, ugyanúgy, mint két menet között. Az a szint, amely nem vesz fogást, elmarad.
  - A program az előgyártmányt a tengely körül, pozícióról pozícióra olvassa be: a lépcsős rudat, vagy az olyan rudat, amelyen egy korábbi nagyolás hornyot vagy lapolást hagyott, a saját alakjában olvassa be, nem a köré írt hengerként. Az előgyártmány rácshálójának minden lapja a legkülső sarkánál számít, mert a köridomrúd rácshálója húrsokszög, a valódi rúd pedig a sarkoknál van. Ezért a négyszög- vagy hatszögletű nyersdarab lapjai a saját szélességükben a sarkaiknál számítanak.
  - A vizsgálat a mozgás mentén a teljes szerszámot veszi figyelembe: a gömböt, a forgácshornyokat, a szárat és a szerszámtartót (ahogyan a szerszámkönyvtár megadja őket; a szerszámtartó fölött semmit). Előredöntés vagy oldalirányú döntés esetén a szerszám eldől a sugáriránytól, és egy alacsony lépcső fölötti mozgás is beviheti a forgácshornyokat vagy a szárat a mellette lévő magas lépcsőbe. Az ilyen mozgás fogásként végrehajtódik.
  - Előredöntés és oldalirányú döntés nélkül egy mozgás akkor számít a fölötte lévő szint saját mozgásának, ha mindkét gömbközéppontja a fölötte lévő szint hengerén kívül van. Előredöntés vagy oldalirányú döntés esetén a szerszámhelyzet a haladási iránytól függ, ezért egy mozgás csak akkor számít a fölötte lévő szint saját mozgásának, ha egy fölötte lévő szint pontosan ugyanezt a mozgást végezte el: ugyanazokkal a csúcspontokkal és ugyanazokkal a szerszámhelyzetekkel.
  - Az előgyártmány rácshálójának zártnak kell lennie. Ha nem az, a fogásmélység szerinti nagyolás a köré írt hengert olvassa be, és ezt a Notes jelzi.
  - Az is üresjáratnak számít, amit ugyanazon felfogás korábbi marási műveletei eltávolítottak: indexelt (3+2) nagyolás, forgótengelyes nagyolás vagy 3 tengelyes nagyolás, tömör szármaróval, tóruszmaróval vagy gömbvégű maróval. A Notes megadja, hány műveletet olvasott be a program. Csak az számít, amit ezek a szerszámok biztosan leválasztottak, a pályájukon néhány század milliméterrel belül. Kétség esetén a mozgás fogásként végrehajtódik.
  - A program a szerszámot a számadatai (átmérő, sarokrádiusz, forgácshorony-hossz) alapján olvassa be, nem a megrajzolt marókontúr alapján.
  - A program nem olvassa be a furatciklusokat, az esztergálást, a váltólapkás marókat, az elnyomott műveleteket, a mintamappa tagjait és a vezérlőben végzett korrekciót használó pályákat. A még nem generált műveletet sem olvassa be. A mintamappában lévő, fogásmélységet használó művelet egyetlen korábbi műveletet sem olvas be.
  - Semmit sem olvas be a program, ha a program engedi, hogy a vezérlő simítsa vagy lekerekítve összemossa a pályát: a **Smoothing** be van kapcsolva az aktív felfogás vagy a fogásmélységet használó művelet saját felfogásának posztprocesszor-beállításaiban (a korábbi művelet fajtájától függetlenül); Fanuc AI kontúrvezérléssel; LinuxCNC a G64 P pályavezérléssel (ez az alapértelmezése); Tormach PathPilot, Mach3, Mach4 és TinyG, amelyek fejléce mindig G64-et ír; posztprocesszor-szkriptfájl, itt meg nem nevezett posztprocesszor vagy egy mellékelt posztprocesszor szerkesztett másolata. Ahhoz, hogy a fogásmélységet használó művelet beolvassa a korábbi fogásokat, használjon LinuxCNC-t G61 pályavezérléssel, vagy olyan posztprocesszort, amely nem ír lekerekítési utasítást.
  - A csak posztoláskor kiválasztott posztprocesszort vagy posztprocesszor-beállításokat (egy szkript `cam.post` hívása, illetve a parancssorban `--cps` és `--post-option`) a program akkor ellenőrzi. Ha ezek lekerekítve összemossák a pályát, és a fogásmélységet használó művelet korábbi fogásokat olvasott be, a posztolást a program elutasítja, és megnevezi ezt a műveletet. Válassza ki ezt a posztprocesszort és ezeket a beállításokat a felfogáshoz, majd generálja újra a fogásmélységet használó műveletet: ekkor azt az üresjáratot is fogásként járja be.
  - A program nem olvas be semmilyen fogást, amely egy nullponteltolást beállító tapintó művelet előtt történt: a tapintó elmozdítja a koordináta-rendszert. Az elnyomott tapintó művelet nem kerül posztolásra, és semmit sem mozdít el.
  - A szerszám hosszkorrekció és a kopáskorrekció értékeit, valamint a vezérlő saját beállításai szerint alkalmazott simítást a program úgy veszi, ahogyan a gépkezelő beállította, ugyanúgy, mint minden más műveletnél. Olyan vezérlőn, amely alapértelmezés szerint simít (például egy Haas, amelyen a G187 alapértelmezés szerint be van kapcsolva, vagy egy Fanuc, amelynek AI kontúrvezérlését paraméter állítja be), kapcsolja ki ezt, vagy ne használjon fogásmélységet a korábbi műveletek után.
  - Az az üresjárat, amely mélyebben van, mint ameddig a gömbvégű maró forgácshornyai elérnek, nem marad ki.
  - Ha egy korábbi művelet megváltozik, a programban áthelyeződik vagy elnyomásra kerül, illetve ha a posztprocesszor, annak beállításai vagy a **Smoothing** megváltoznak, a fogásmélységet használó művelet elavulttá válik: generálja újra.
  - Ha a korábbi műveletek nem hagytak semmit, amiből fogást lehetne venni, a program a fogásmélységet használó műveletet úgy tervezi meg, mintha azok semmilyen fogást nem végeztek volna, és ezt a Notes jelzi.
- Az összekötő henger és a biztonsági távolság hengere szükség esetén megemelkedik, hogy a gömbvégű maró elkerülje az előgyártmányt. A Notes jelzi, ha ez megtörténik.
- A **Max passes** korlátozza a szintek számát. Azt az előgyártmányt, amelyhez több szint kellene, a program elutasítja, és sohasem munkálja meg kevesebb szinten fogást véve. Csak fogásmélységgel együtt adható meg: ha a fogásmélységet visszaállítja egy menetre, az törli.
- A Notes megadja a fogásmélységet, a szinteket és hengereiket, az egyes szinteken kihagyott mozgásokat és az esetleg elhagyott szinteket.
- Üresen hagyva ugyanazt a programot adja, mint korábban, és a projektfájlba nem íródnak be a kulcsok. MCP-n keresztül a `stepdown` és a `max_passes` értékét a `add_operation` vagy a `edit_operation` `params` részében adja meg.
- **Spirál összekötési stílusnál** minden szint a teljes spirál, a szint hengerén kívül tartva, és a szerszám egy szinten belül nem emelkedik ki. Az utolsó szint maga a simítási spirál. Két szint között a szerszám kiáll a biztonsági távolság hengerére, indexál, majd a bemerülési előtolással bemerül.
  - Az üresjárat csak egy szint első fogása előtt és utolsó fogása után marad ki. A kettő között a szerszám a forgácsoló előtolással lent marad, ott is, ahol a fölötte lévő szint már teljesen elkészült a területtel. A Notes megadja, hogy az egyes szintek hány mozgása és hány millimétere halad előtolással úgy, hogy ott már nem maradt előgyártmány-anyag.
  - A **Lift** kihagyja ezt az üresjáratot, de minden hézagnál visszahúzást és bemerülést végez. Kör keresztmetszetű nyersdarabban lévő kör keresztmetszetű rúdnál alig vagy egyáltalán nincs mit kihagyni, és a spirál adja a rövidebb programot. Kör keresztmetszetű nyersdarabban lévő ovális vagy lapolás esetén a mély szintek minden fordulatnak csak egy részén vesznek fogást, a spirál pedig a többi részen is előtolással halad.
  - Minden szint ugyanabba az irányba forgatja a forgótengelyt, ezért a tengely szöge szintről szintre tovább növekszik.
  - Ahol a spirál sugárirányban lemerül egy fal mentén, például egy gyűrű alakú horonyba, ott minden szint ugyanazon a helyen mélyebbre merül, mint a fölötte lévő, és a mélyebben lévő gömb nagyobb szöget söpör be. Ott a gömb oldala a fal mentén egy vékony sávban egy fogásmélységnél több előgyártmány-anyaggal találkozhat, a magja pedig egy fogásmélységnél csak kicsivel többel. Egy 3 mm-es hornyon, amelyben 2.5 mm-es gömbvégű maróval, 1 mm fogásmélységgel vettünk fogást, **Spiral** esetén a magnál legfeljebb 1.06 mm-t, az oldalon legfeljebb 2.56 mm-t mértünk, **Spiral lap** esetén pedig 1.13 mm-t és 2.68 mm-t. Minden merülő szint figyelmeztetést ad: a művelet **Review** jelzést mutat, a művelet oldala és az Issues lista megnevezi a szintet, a posztolást pedig a program nem tartja vissza. A figyelmeztetés csak a szerszámpályát olvassa, a merülés melletti előgyártmányt nem, ezért óvatos: megnevezhet olyan szintet is, amelynek oldala egy fogásmélységen belül marad. Ahol ez a terhelés számít, használja a **Lift** stílust: annak menetei nem merülnek.
- A fogásmélység használatához szükség van a felfogás előgyártmányára. A 0-nál nem nagyobb fogásmélységet, az 1-nél kisebb Max passes értéket, illetve a fogásmélység nélkül megadott Max passes értéket a program az alkalmazáskor vagy a fájl megnyitásakor elutasítja.

**A fogásmélység korlátai.**

- A szintek csak a sávban vesznek fogást. Az olyan sáv melletti előgyártmány-anyag, amely nem veszi körbe az egész alkatrészt, teljes magasságban megmarad. Egy mély szint szára vagy szerszámtartója nekiütközhet ennek a falnak. A Verify ekkor szár- vagy szerszámtartó-ütközést jelez, és letiltja a posztolást. Használjon az előgyártmányt lefedő sávot vagy hosszabb forgácshornyot, vagy először nagyolja le a többi részt.
- A fogásmélység az egyes szintek sugárirányú mélységét korlátozza. A meneten keresztirányban lejtő falon a gömbvégű maró oldalirányban is fogást vesz, mint minden simítási menetnél. A forgácsolási terhelést a program nem ellenőrzi.
- Azt az előredöntést vagy oldalirányú döntést, amelyet a simítási menet nem tud igazolni, a program minden szinten név szerint megnevezve elutasítja.

**Link style.** A **Lift**, az alapértelmezés, minden fogás után visszahúzást végez az átkötő hengerre, majd oldalra lép. A **Spiral** fogásban tartja a szerszámot. Teljes sávon, ahol mindkét szél olyan zárt hurok, amely az oldallépésen belül találkozik, a sáv egyetlen folytonos spirál: az első szélen lép be, csak egy irányba forog, fordulatonként egy oldallépést halad előre, és a második szélen lép ki. Nincs varrat, nincs átkötő mozgás és nincs a hosszabb úton történő körbefordulás, ezért a varratnál nem marad megmunkálatlan keskeny csík. Nyitott élpáron a **Spiral** körönként egy oldallépéssel rámpázik át a sáv felületén; ahol a felület alapján az átkelés biztonságossága nem bizonyítható, ott a **Lift** átugrása marad. A **Spiral lap** ezt a körbejárásból és rámpából álló mintát tartja meg, teljes sávon is. Ha a sáv olyan C tengelyen fordul, amelynek a mozgástartománya korlátozott, a program mindkét spirálstílust megnevezve elutasítja: nincs bennük visszahúzásos átkötés, ahol a C tengelyt vissza lehetne tekerni. Ilyenkor használja a **Lift** stílust, vagy olyan gépet, amelynek a C tengelye korlátlanul forog.

**Tangential lead.** A Lead in / Lead out fülön ugyanaz a rá- és leállás található, mint a Rotary Guided műveletnél. Bekapcsolt rá- és leállásnál a szerszám már nem egyenesen lefelé végez bemerülést az egyes fogások kezdőpontjára, és nem is egyenesen emelkedik el a végükről, ahol ezek a nyomok a simított sávon maradnának. A megadott sugarú félkör mentén lép be, amely a fogás mentén haladva csatlakozik hozzá, és a tükrözött félkör mentén lép ki. A kör a fogás és a tengelyből induló sugárirány síkjában fekszik, és a szerszám végig megtartja rajta a helyzetét: a forgótengely rá- vagy leállás közben nem fordul. Előretartási vagy hátratartási szög, illetve oldalirányú eltolás esetén a rá- és leállás ezt a helyzetet is megtartja. Rá- és leállás mindenhol van, ahol a szerszám elemelkedik: az első fogásra, a **Lift** átkötéssel összekötött fogások között, a sávok között és az utolsó fogásról. A fogásban maradó **Spiral** átkötés nem kap rá- és leállást: a spirál egy ráállást kap az elején és egy leállást a végén. Ahol a **Spiral** átkötés a **Lift** átugrására vált vissza, ott az átugrás kapja a rá- és leállást. A program minden rá- és leállást a kiírás előtt ellenőriz, ugyanúgy, mint a Rotary Guided esetében: a visszahúzási sugár (vagy a biztonsági távolság sugara) alatt kell maradnia, és a szerszám egyetlen része sem érhet az alkatrészhez - sem a gömb, sem a hornyos rész, sem a szár, sem a szerszámtartó, mindegyik a saját átmérőjével és a saját sík végével - a bemerülés vagy az elemelés, a félkör, illetve a döntött szerszám levegőben végzett elfordulása során sehol. A rá- és leállásokat a program a modellel veti össze, nem az előgyártmánnyal. A sikertelen rá- vagy leállás kimarad: az a fogás megtartja a bemerülését vagy az elemelését, és a megjegyzések megnevezik a fogást (pass 3 of band 1) és az okot. Az utolsó megjegyzés a kiírt rá- és leállások számát adja meg. A 0-nál nem nagyobb sugarat a program megnevezve elutasítja. A rá- és leállás még nem kombinálható **Stepdown** beállítással vagy 0-nál nagyobb **Stock to leave** értékkel: a program mindegyiket megnevezve elutasítja ("the tangential lead is not proved on a stepdown level", "... with a stock to leave"), mert egy fogásmélység-szint rá- és leállását a program még nem ellenőrzi a fölötte lévő szint által meghagyott előgyártmánnyal szemben, a ráhagyással kombinált rá- és leállás pedig még nincs a teljes műveleten át bizonyítva. Ezeknél a fogásoknál kapcsolja ki a rá- és leállást.

**Gyakori elutasítások:** "Rotary Flow needs at least one picked guide chain; got 0 - pick one helical edge for a full revolution, or the two edges that bound the band" (legalább egy kiválasztott vezetőlánc szükséges; válasszon egy csavarvonalú élt a teljes körülforduláshoz, vagy a sávot határoló két élt); "Rotary Flow: the bands between chains ... advance in opposite directions - pick the guide chains in band order along the surface" (a láncok közötti sávok ellentétes irányba haladnak; a vezetőláncokat a sávok sorrendjében válassza ki a felület mentén); "Rotary Flow reads its clearance height as a ball-center radius about the stated ... - raise it" (a biztonsági távolság magasságát a program gömbközéppont-sugárként értelmezi a megadott tengely körül; növelje meg); "Rotary Flow needs a ball-nose, flat end mill or bull-nose tool, ..." (gömbvégű maró, sík végű szármaró vagy sarokrádiuszos szerszám szükséges); "Rotary Flow with a flat end mill: ... is not proved for a flat or bull-nose tool yet - ..." (sík végű vagy sarokrádiuszos szerszámnál még nincs igazolva); "Rotary Flow: move N turns the tool from ... to ... on a path the controller's letters do not follow (B wraps through 180 degrees) - turn the part about X, or use a ball-nose tool" (a mozgás olyan pályán fordítja a szerszámot, amelyet a vezérlő tengelybetűi nem követnek: forgassa az alkatrészt X körül, vagy használjon gömbvégű marót) (sík végű vagy sarokrádiuszos szerszám Y körül forgatott alkatrészen, ahol a szerszám elfordulása a `B` értékét 180 fokon át átfordítaná); "Rotary Flow: a stepdown needs the setup's stock ..." (a fogásmélységhez szükség van a felfogás előgyártmányára); "Rotary Flow: ... needs N levels, but max passes is M - raise max passes or the stepdown" (N szint kell, de a fogások maximális száma M; növelje a fogások maximális számát vagy a fogásmélységet); "max_passes caps the stepdown's levels - set stepdown, or clear max_passes" (a max_passes a fogásmélység szintjeinek számát korlátozza; adja meg a fogásmélységet, vagy törölje a max_passes értékét); "Rotary Flow: a stepdown level cannot hold the spiral outside its floor here - the curve crosses the rotation axis; use the Lift link style, or leave the stepdown empty" (egy fogásmélység-szint itt nem tudja a spirált a fenekén kívül tartani, mert a görbe keresztezi a forgástengelyt; használja a Lift átkötési stílust, vagy hagyja üresen a fogásmélységet).

<a id="rotary-guided"></a>

## Rotary Guided

<!-- catalog:examples:start -->
**Példák**

- [multiaxis/guided](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/multiaxis/guided)
<!-- catalog:examples:end -->

{{ <icon name="op-rotary-guided" /> }} ![Egy esztergált rúd hosszában futó fogások nézete; mindegyik úgy hajlik, mint az őt vezető kiválasztott vezetőél.](../../../operation-paths.svg#RotaryGuided)

**Mire való:** csavart vagy hornyolt alkatrész simítása folyamatos, 4 tengelyes forgótengelyen, például csigafúró-nyersdarab, csavart rúd vagy változó emelkedésű csavar megmunkálása az alkatrész hosszában futó fogásokkal. Minden fogás követi a kiválasztott vezetőélek csavarodását, így a szerszám a hornyok mentén vezeti a fogást, nem azokon keresztben. Akkor válassza, ha a Rotary Parallel egyenes fogásai rossz szögben keresztezik a csavarodást, vagy ha a csavarodás iránya (jobbos vagy balos) az alkatrész mentén megváltozik.

**Kiválasztandó:** egy vagy több éllánc a Geometry fülön: a vezetőélek. A vezetőél olyan él, amely az alkatrész mentén, a tengely mentén egy irányban halad, abba az irányba, amerre a fogások mennek: horonyél, törésél vagy a rúd mentén futó varrat. Ne válasszon véghurkot vagy az alkatrészen körbefutó peremet. A Rotary Flow ezeket a sávja oldalaiként fogadja el, de vezetőél nem lehet belőlük: a tengely mentén visszafordulnak, és a Rotary Guided megnevezve elutasítja őket. Ezt mondja a Geometry fül Selection csoportjának első sora is, a teljes szabályt pedig az egérmutatóval előhívható súgószövege adja meg.

A közös végpontú láncok egyetlen vezetőéllé kapcsolódnak össze, és a Geometry fül így nevezi el őket: **Guide 1**, **Guide 2** és így tovább: a Ctrl+kattintás (macOS rendszeren Cmd+kattintás) a varrat következő darabját adja hozzá. Lapot vagy pontot a program nem fogad el. STEP modell érintőleges varrata (ahol egy lekerekítés falhoz csatlakozik) csak akkor választható ki, ha a modell tartalmazza a B-rep laptáblázatát. Ha a varrat nem világít fel, importálja újra a modellt.

**A vezetőélek irányítanak, de nem határolnak.** A Rotary Flow művelettől eltérően itt a vezetőélek nem jelölik ki a terület széleit. A fogások az egész alkatrészt lefedik, körben teljesen és a tengely mentén végtől végig. Két vezetőél között az egyes fogások csavarodása fokozatosan megy át az egyik vezetőélétől a másikéba. Ha a hossznak csak egy részét kívánja megmunkálni, adjon meg egy **Axial window** értéket.

- Minden fogás egy irányban halad a tengely mentén, és ugyanúgy, egyenirányú marással (vagy ellenirányú marással) forgácsol. A fogások között a szerszám a visszahúzási sugárra (vagy a biztonsági távolság sugarára) emelkedik, és visszatér a kezdő oldalra.
- Ahol a csavarodás iránya (jobbos vagy balos) megváltozik, a fogások követik azt, és az A tengely ott irányt vált; a megjegyzések megadják, melyik állomáson.
- A tengely mentén visszaforduló vezetőélt (például véghurkot) a program megnevezve elutasítja: a fogás nem tudja végtől végig követni. A tengely mentén egy gömbátmérőnél rövidebb vezetőélt (egy egyenesen levágott vég peremének nincs kiterjedése a tengely mentén) szintén elutasítja. Mindkét elutasítás megmondja, mit kell helyette kiválasztani.

**Rotation axis.** Ugyanúgy, mint a Rotary Flow esetében: a művelet saját megadott tengelye, ennek hiányában a gép forgótengelye a nullponteltoláson keresztül, ennek hiányában a modellre illesztett tengely. A **Lateral shift** beállításhoz megadott tengely szükséges.

**A fogás ne essen a szerszám csúcsára.** Ugyanaz a sor, mint a [Rotary Flow](#rotary-flow) esetében, a **Tilt the tool** letiltva: ennél a forgótengelyes fajtánál még nincs szerszámbillentés, és a projektben megadott előtartást vagy oldalirányú döntést a generálás elutasítja (a választás ekkor Tilt, a sorai nyitva vannak, hogy 0 értékre állíthatók legyenek). A **Shift the tool** megnyitja a **Lateral shift** sort.

**Do not touch.** A Geometry fülön, a **Boundary** alatt válassza a **Pick protected** lehetőséget, jelölje ki azokat a lapokat vagy élláncokat, amelyektől a szerszámnak távol kell maradnia (kész felület, bázislap, a befogott vég), válassza a **Done** gombot, állítsa be a **Clearance** értéket, és válassza az **Apply** gombot. Az a fogás, amely a gömböt, a hornyos részt vagy a szárat a biztonsági távolságnál közelebb vinné egy védett elemhez, az elem előtt megáll, visszahúzást végez a visszahúzási sugárra, majd utána újraindul. A megjegyzések megnevezik az egyes védett elemeket, és megadják, hány szakasz állt meg náluk. Az elem fölötti átkötést a program szintén ellenőrzi: ha a visszahúzási sugár olyan kicsi, hogy az elemelés, az átállás vagy a bemerülés a biztonsági távolságnál közelebb kerül, a program a műveletet a "raise the retract" üzenettel utasítja el; növelje a **Retract** (és a **Clearance**) értékét, vagy csökkentse a biztonsági távolságot. Ezután a program minden mozgást a teljes szerszámmal, a szerszámtartót is beleértve, ellenőriz a védett elemekkel szemben; a még mindig túl közeli mozgást megnevezve elutasítja, és az nem posztprocesszálható. A forgástengely és a vezetőélek továbbra is a teljes modellt veszik figyelembe. **Stock to leave** megadása esetén a szerszám a biztonsági távolság és a meghagyandó ráhagyás összegének megfelelő távolságra marad a védett elemtől, ugyanúgy, mint a többi fajtánál. A Rotary Parallel ugyanígy működik.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság sugara | 25 az előgyártmány teteje felett, a tengely körüli, gömbközéppontra vonatkozó sugárként értelmezve; [hengerként](#height-cylinders-of-the-rotary-kinds) jelenik meg |
| Magasságok | Visszahúzási sugár | ki: az átkötések a biztonsági távolság sugarán |
| Fogások | Forgástengely | a gépet követi |
| Fogások | A fogás ne essen a szerszám csúcsára | Off; a Shift the tool megnyitja a **Lateral shift** sort (0). A Tilt the tool nem választható: ennél a fajtánál még nincs szerszámbillentés |
| Fogások | Ráhagyás | 0: a gömb az alkatrészen fut (mint a [Rotary Flow](#stock-to-leave-on-the-rotary-ball-kinds) esetében) |
| Fogások | Fogásmélység (radiális) | One pass: a teljes mélység egy szinten (lásd: [Fogásmélység a Rotary Guided műveletnél](#stepdown-on-rotary-guided)) |
| Fogások | Fogások max. száma | Nincs felső korlát; a fogásmélység megadása után jelenik meg |
| Fogások | Marási szélesség | Auto: a barázdacsúcs-törvény szerint; a megadott érték a szomszédos fogások gömbközéppontjai közötti legnagyobb távolság minden állomáson (a fogások elosztása nem egyenletes) |
| Fogások | Barázdamagasság | 0.05: a fogások közötti barázdacsúcs megengedett mértéke |
| Fogások | Axial window | ki: a teljes alkatrész a tengely mentén; kezdő- és végérték mm-ben a tengely mentén, a nullponteltolás origójától mérve |
| Ráállás / leállás | Érintőleges rá- és elvezetés | ki: sugárirányú bemerülés minden fogásra és sugárirányú kiemelés róla; be: sugár mm-ben (bekapcsoláskor 2) |
| Előtolások | Előtolás / Bemerülő előtolás / Egyenirányú marás | 1200 / 300 / be |

**A szerszám.** Gömbvégű maró, sík végű szármaró vagy sarokrádiuszos szerszám. A sík végű szármaró és a sarokrádiuszos maró a gömbvégű maró fogásait követi: minden pontot a saját sugáriránya mentén addig tol kifelé, amíg a valódi maró (a sík homlokrésze, a pereme vagy a sarka) fel nem fekszik az alkatrészen. A program két ilyen pont között minden mozgást a valódi maróval ellenőriz, és ahol szükséges, rövidebb darabokra osztja a mozgást. Ahol egy fogás álló forgótengely mellett halad át egy sík lapon, az egy egyenesbe eső darabokat újra összefűzi, így a fogás egyetlen hosszú mozgás marad. Azt a sarokrádiuszos szerszámot, amelynek forgácshorony-hossza rövidebb a sarokrádiuszánál, a program megnevezve utasítja el: az ellenőrzés egy elforduló fogásnál nem tudja figyelembe venni az ilyen szerszám sarkát.

> A sík végű szármaróval vagy sarokrádiuszos szerszámmal készült program **még nem posztolható**. Az ellenőrzés megtalálja a valódi maró túlvágását, de nem méri a maró által meghagyott anyagot, ezért a posztolást elutasítja. A ténylegesen leforgácsolni kívánt alkatrészhez használjon gömbvégű marót.

Sík végű szármaró vagy sarokrádiuszos szerszám esetén a művelet a következőket utasítja el, és meg is nevezi őket:

- oldalirányú eltolás;
- ráhagyás;
- fogásmélység vagy Max passes;
- érintőleges rá- és elvezetés;
- **Do not touch** elemek;
- a modell valamelyik végén túlnyúló előgyártmány, kivéve, ha az axiális ablak legalább a szerszámátmérő és a tűrés összegével az adott vég előtt megáll;
- előre- vagy oldalirányú döntési szög (ennél a fajtánál minden szerszám esetén elutasítja).

A szerszám a tengelyből induló sugárirányban áll. Az előre- és az oldalirányú döntés ennél a fajtánál még nem használható; az ezeket megadó projektet a program megnevezve elutasítja, és ekkor a Passes lap megjeleníti a két szöget, hogy 0-ra állíthassa őket.

**Tangential lead.** Bekapcsolt rávezetésnél a szerszám már nem merül egyenesen lefelé minden fogás kezdőpontjára, és nem is emelkedik el egyenesen a végpontjáról, ahol ezek a nyomok a kész felületen maradnának. A megadott sugarú félkör mentén lép be, amely a fogáshoz annak haladási irányában csatlakozik, és a tükrözött félkör mentén lép ki. A kör a fogás és a tengelyből induló sugárirány síkjában fekszik, ezért a bemerüléshez hasonlóan felfelé távolodik az alkatrésztől, és a szerszám a köríven végig megtartja a helyzetét: a rávezetés közben a forgótengely nem fordul. A program mindenhol rávezetést vagy elvezetést használ, ahol a szerszám felemelkedik: az első fogásra, a fogások között, ott, ahol egy üresjárati rés kettéoszt egy fogást, és az utolsó fogásról lelépve. A program minden rávezetést és elvezetést ellenőriz, mielőtt kiírná: a visszahúzási sugár (vagy a biztonsági sugár) alatt kell maradnia, és a szerszám egyetlen része sem érhet az alkatrészhez sehol a bemerülés vagy a kiemelés, a félkör, illetve a megdöntött szerszám üresjárati (szabad térben végzett) elfordulása mentén. Ez a gömbre, a vágóélre, a szárra és a szerszámtartóra egyaránt vonatkozik, mindegyiket a saját átmérőjével és a saját sík végével, a ráhagyással (ha van) minden oldalon megnövelve (a sík végét is). A rávezetéseket és elvezetéseket a program a modellhez képest ellenőrzi, nem az előgyártmányhoz képest: az olyan résbe való rávezetés, amelyben még előgyártmány van, előtolással halad át rajta, ahogyan a bemerülés is tenné. A meg nem felelő rávezetés vagy elvezetés kimarad: az adott fogás megtartja a bemerülését vagy kiemelését, a megjegyzések pedig megnevezik a fogást és az okot. Az utolsó megjegyzés megadja a kiírt rávezetések és elvezetések számát. A 0-nál nem nagyobb sugarat a program megnevezve elutasítja.

<a id="stepdown-on-rotary-guided"></a>

### Fogásmélység a Rotary Guided műveletben

A Passes lapon a **Stepdown (radial)** (mm, alapértelmezés szerint üres) szintekben nagyolja ki az alkatrészt, ugyanazokkal a vezetett fogásokkal, amelyek a simítást is végzik. A szintek a [Fogásmélység a Rotary Flow műveletben](#stepdown-on-rotary-flow) szabályát követik:

- Az első szint a fogásokat egy olyan hengeren kívül tartja, amely egy fogásmélységgel beljebb van a felfogás előgyártmányának külső sugaránál; minden további szint egy fogásmélységgel még beljebb tartja őket. Az utolsó szint maga a simítási fogás, a művelet saját **Stock to leave** értékénél (vagy az alkatrészen, ha ez 0). Így sugárirányban mérve egyetlen szint sem vesz a fölötte lévő szint alatt egy fogásmélységnél mélyebb fogást.
- **Az üresjárat kimarad.** A fogásnak azt a szakaszát, amely az előgyártmányon kívül van, vagy amelyet a fölötte lévő szint már leforgácsolt, a szerszám nem járja be előtolással. Minden fogás azokon a szakaszokon fut, ahol előgyártmányt forgácsol. Két szakasz között a szerszám a sugárirány mentén visszahúzódik az összekötő hengerre, a forgótengely beosztásra fordul, majd a szerszám a következő sugárirány mentén bemerül, ugyanúgy, mint két fogás között. A semmit sem forgácsoló szint kimarad, és a megjegyzések ezt jelzik. Ez a verzió előgyártmánynak a felfogás előgyártmánya köré írt hengert tekinti, nem a korábbi műveletek által már leforgácsolt előgyártmányt.
- A program minden szintet a ráhagyással megnövelt alkatrészhez képest ellenőriz, a teljes programot pedig még egyszer a valódi gömbvéggel az alkatrészhez képest. A Verify mozgásonként távolítja el az előgyártmány anyagát, így minden szint szárát és szerszámtartóját ahhoz az előgyártmányhoz képest ellenőrzi, amelyet az előtte lévő szintek meghagytak.
- A **Do not touch** minden szinten ugyanúgy működik, mint a simítási fogásnál: minden szint a védett elem előtt megáll, majd utána folytatódik, és a program minden összekötő mozgást, valamint a szintek közötti minden átkötést ellenőriz az elemekhez képest. Az a szint, amelyen a védett elemek miatt nem marad forgácsolni való fogás, kimarad, és a megjegyzések ezt jelzik.
- Az összekötő henger és a biztonsági távolság hengere szükség esetén megemelkedik, hogy a gömbvégű maró elkerülje az előgyártmányt. A Notes jelzi, ha ez megtörténik.
- A **Max passes** korlátozza a szintek számát. Azt az előgyártmányt, amelyhez több szint kellene, a program elutasítja, és sohasem munkálja meg kevesebb szinten fogást véve. Csak fogásmélységgel együtt adható meg: ha a fogásmélységet visszaállítja egy menetre, az törli.
- A Notes megadja a fogásmélységet, a szinteket és azok hengereit, valamint a kimaradt szinteket.
- Üresen hagyva ugyanazt a programot adja, mint korábban, és a projektfájlba nem íródnak be a kulcsok. MCP-n keresztül a `stepdown` és a `max_passes` értékét a `add_operation` vagy a `edit_operation` `params` részében adja meg.
- A fogásmélység megadásához szükség van a felfogás előgyártmányára és középen is forgácsoló gömbvégű maróra: minden szakaszba sugárirányú bemerüléssel lép be a szerszám, abba az előgyártmányba, amelyet a fölötte lévő szint meghagyott. A **Lateral shift** használható fogásmélységgel; az előre- és oldalirányú döntést ez a fajta fogásmélységgel és anélkül is elutasítja.
- A bekapcsolt **Tangential lead** mellett megadott fogásmélységet a program megnevezve elutasítja. A rávezetést a program az alkatrészhez képest ellenőrzi, nem a fölötte lévő szintek által meghagyott előgyártmányhoz képest, az íve pedig túlnyúlik a szakasz kezdőpontján: az alkatrész végén túl ez olyan előgyártmány, amelyen még egyik szint sem vett fogást. A nagyolási szintekhez kapcsolja ki a rávezetést; a fogásmélység nélküli simítási fogásnál megmaradhat. A 0-nál nem nagyobb fogásmélységet, az 1-nél kisebb Max passes értéket, illetve a fogásmélység nélkül megadott Max passes értéket a program elutasítja, amikor Ön alkalmazza az értéket, vagy megnyitja a fájlt.

**Gyakori elutasítások:** "Rotary Guided machines picked edge chains - pick them in the Geometry section, ..." (a Rotary Guided kijelölt élláncokat munkál meg, jelölje ki őket a Geometry szakaszban); "Rotary Guided needs a ball-nose, flat end mill or bull-nose tool, ..." (gömbvégű maró, sík végű szármaró vagy sarokrádiuszos szerszám szükséges); "Rotary Guided with a bull-nose tool (...) whose flute length ... is shorter than its corner radius ... - use a bull nose whose flute reaches its whole corner, ..." (a forgácshorony rövidebb a sarokrádiusznál: olyan sarokrádiuszos marót használjon, amelynek a forgácshornya a teljes sarkot lefedi); "Rotary Guided with a flat end mill: a stock to leave ... is not proved for a flat or bull-nose tool yet - ..." (a ráhagyás sík végű vagy sarokrádiuszos szerszámnál még nincs igazolva); "Rotary Guided: guide chain N turns back along the axis at point ... - a pass cannot follow it end to end; pick an edge that runs along the part in the pass direction, not an end loop or rim" (a vezetőlánc a tengely mentén visszafordul, a fogás nem tudja végig követni; olyan élt jelöljön ki, amely a fogás irányában halad végig az alkatrészen, ne véghurkot vagy peremet); "Rotary Guided: guide chain N spans ... mm along the axis, less than one ball diameter ... - pick a longer guide: an edge that runs along the part in the pass direction, not an end loop or rim" (a vezetőlánc a tengely mentén egy gömbátmérőnél rövidebb; jelöljön ki hosszabb vezetőt); "Rotary Guided: guide chains N and M disagree at axial station ... - pick guides that follow one flute, or guides at different stations" (a két vezetőlánc ellentmond egymásnak egy axiális pozícióban; olyan vezetőket jelöljön ki, amelyek egy hornyot követnek, vagy eltérő pozíciókban vannak); "Rotary Guided: the ball would cross the rotation axis at axial station ... - use a smaller ball" (a gömb keresztezné a forgástengelyt; használjon kisebb gömböt); "Rotary Guided: a lateral shift needs a stated rotation axis ..." (az oldalirányú eltoláshoz meg kell adni a forgástengelyt); "Rotary Guided: a stepdown needs the setup's stock ..." (a fogásmélységhez szükséges a felfogás előgyártmánya); "Rotary Guided: a stepdown enters each span with a plunge along the radius ... this ball is not centre cutting ..." (a fogásmélység minden szakaszba sugárirányú bemerüléssel lép be, ez a gömbvégű maró pedig középen nem forgácsol); "Rotary Guided: a stepdown proves each level against the stock the levels above left only along the plunge's radial ... turn the tangential lead off, or leave the stepdown empty" (a fölötte lévő szintek által meghagyott előgyártmányhoz képest a program csak a bemerülés sugáriránya mentén ellenőriz; kapcsolja ki az érintőleges rávezetést, vagy hagyja üresen a fogásmélységet); "Rotary Guided: ... needs N levels, but max passes is M - raise max passes or the stepdown" (több szint szükséges a megengedettnél; növelje a max passes értékét vagy a fogásmélységet); "max_passes caps the stepdown's levels
- set stepdown, or clear max_passes" (a max_passes a fogásmélység szintjeit korlátozza: adjon meg fogásmélységet, vagy törölje a max_passes értékét). Korlátozott forgótengely-mozgástartományú gépen a program elutasítja azt a fogást, amely a mozgástartományon túlfordul, és a posztprocesszálást is letiltja, az okot megnevezve.

## Többtengelyes nagyolás

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-rough" /> }} ![Nagyolási szintek nézete a falak közelében megdőlő szerszámtengelyekkel.](../../../operation-paths.svg#MultiAxisRough)

**Mire való:** a 3D zsebmarás szintenkénti nagyolása, mozgásról mozgásra azonosan, az orsót megdöntve ott, ahol egy fal vagy sarok ezt megkívánja, és függőlegesen tartva ott, ahol a fenék nem igényli a döntést. Akkor válassza a 3D zsebmarás helyett, ha függőleges helyzetben a szár vagy a szerszámtartó nekiérne egy mély falnak.

**Kijelölés:** nincs; a teljes modell körül nagyol. A teljes modellen futó [3D zsebmarás](@/guide/operations/operations-3d.md#3d-pocket) művelethez hasonlóan az előgyártmány körvonaláig kimunkálja az anyagot, a modell sziluettjétől távoli előgyártmányt is, és a nyitott hornyok száján is túlnyúlik, így nem hagy szerszámsugárnyi bordát. A többi alkatrészt ugyanezek az ellenőrzések védik.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Fogásmélység | 5 |
| Fogások | Marási szélesség / Ráhagyás | 3 / 0 |
| Fogások | Stratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Fogások | Előredöntés / oldalirányú döntés / legnagyobb döntés | 0 / 0 / 90 |
| Fogások | A szár ütközéseinek elkerülése | ki |
| Fogások | Tűrés | 0.05 (az ellenőrzés tűréskerete) |
| Ráállás / leállás | Belépés | Bemerülés |

Elutasításai megegyeznek a 3D zsebmarás elutasításaival, kiegészülve a fenti helyzetellenőrzésekkel.

<a id="multi-axis-deburr"></a>

## Többtengelyes sorjázás

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-multiaxis-deburr" /> }} ![Metszet egy éltörésre döntött, letöréshez való szerszámról, amelynek egyik oldalfelülete a letörés síkjára fekszik.](../../../operation-paths.svg#MultiAxisDeburr)

**Mire való:** a [Sorjázás](@/guide/operations/operations-3d.md#deburr) művelet éltörése, a szerszámtengelyt minden éltörésre rádöntve. A kúp egyik oldalfelülete a letörés síkjára fekszik, így azok az élek is ugyanazt az éltörést kapják, amelyeket egy függőleges kúp nem ér el.

**Picks:** nincs; a Sorjázás művelethez hasonlóan megkeresi a modell szabadon álló éleit, ugyanazokkal az élszűrőkkel és letörésmérettel. Az előgyártmánynak magának a forrásmodellnek kell lennie. A felfogás tartalmazhat más alkatrészeket is. A program minden mozgást ellenőriz ezekkel szemben a mozgás saját billentésénél, és a billentés változása közben is. A szerszám nem kerüli ki a másik alkatrészt: az ilyenbe belemenő pálya is elkészül, de a verify megjelöli, a posztprocesszor pedig elutasítja. Ugyanez az ellenőrzés a posztprocesszáláskor újra lefut, így a később hozzáadott vagy áthelyezett alkatrészt is megtalálja.

A szerszám felé forduló zárt élhurkot, például egy ablak nyílását vagy egy zseb peremét, a szerszám megszakítás nélkül, egy darabban, teljesen körbe munkálja meg. Minden sarokban a szerszám ott fordul, ahol a két él csúcsvonalai találkoznak (a gérnél), nem a csúcspontban, így a sarok és minden egyenes él mindkét vége megkapja a letörést.

**Tool:** élletörő maró. Más szerszámtípust a program elutasít ("Multi-Axis Deburr lays a cone flank on the break - it needs a chamfer mill, ..." – a Többtengelyes sorjázás a kúp palástját fekteti a letörésre, ehhez élletörő maró kell).

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Letörés szélessége | 0.5 |
| Geometry | Minimális élszög | 40 |
| Geometry | Elérhetetlen élek | Skip with note (vagy Refuse) |
| Fogások | Tengelymód | 5 tengelyes billentés (vagy 4 tengelyes forgótengely, A az X körül) |
| Fogások | Előredöntés / hátradöntés / max. billentés | 0 / 0 / 30 |
| Fogások | Szár- és szerszámtartó-védelem | Mindig bekapcsolva |

A billentési korlát, az előredöntés és a hátradöntés mindegyike 0 és 85 fok közé korlátozott, és a 0 megengedett. A tartományon kívüli értéket a program a mező nevével, a tartománnyal és az értékkel együtt utasítja el, például: "max_tilt_deg must be from 0 to 85 degrees (got 86)". A billentési korlátot meghaladó dőlést, vagyis az előredöntés és a hátradöntés különbségét a program a három érték megadásával utasítja el. Az MCP `list_operation_types` megadja a három mező tartományát.

**Elérés.** Itt a max. billentés az él természetes szerszámhelyzetétől mérendő, és az előredöntés mínusz hátradöntés értékének ezen belül kell maradnia. Az az él, amelyhez a max. billentésen belül nincs ütközésmentes szerszámhelyzet, nem érhető el: a **Skip with note** kihagyja, és a többit letöri, a **Refuse** leállítja a műveletet. A program minden szerszámhelyzetben ellenőrzi a kúpot, a szárat és a szerszámtartót az alkatrésszel szemben. Ha vannak szabadon álló élek, de egyiket sem éri el semmilyen szerszámhelyzet, a program a műveletet a "no pose reaches the picked edges" üzenettel utasítja el (vagy a programozott ablakon belüli szabadon álló élekre hivatkozva). Az üzenet megadja a max. billentést, az azon kívül eső szakaszok számát és a szár, a szerszámtartó vagy a kúp által akadályozott szakaszok számát, mindegyiknél az első előfordulás helyével. Növelje a **Max tilt** értékét, használja az Axis5 lehetőséget, használjon a szerszámtartójából hosszabban kinyúló szerszámot, vagy törje le ezeket az éleket egy másik felfogásban.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Foperations-multiaxis.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Foperations-multiaxis.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
