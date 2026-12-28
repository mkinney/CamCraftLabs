+++
title = "Fogalomtár"
description = "Mit jelentenek a CamCraft fogalmai az alkalmazás szóhasználatával, és melyik útmutatóoldal tárgyalja őket."
weight = 2
aliases = ["guide/glossary/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/glossary.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Minden szócikk leírja, hogyan használja a CamCraft az adott fogalmat, és hivatkozik arra az útmutatóoldalra, amely részletesen tárgyalja. A fogalmak ábécérendben szerepelnek.

**Adaptive.** A Milling 2D (marás) egyik művelettípusa, amely adaptív fogásokkal nagyol ki egy területet, és egyben a 3D Pocket (zseb) egyik stratégiája is. Lásd: [Műveletek](@/guide/operations/_index.md).

**Képességek.** Az a maszk, amelyet egy `.cps` posztprocesszor a jegyzékfájljában megad: 1 a marás, 2 az esztergálás. A maszkot meg nem adó posztot a CamCraft esztergálásra nem képesnek tekinti, így soha nem találgatja, mit ismer egy vezérlőnyelvjárás. Lásd: [Posztolás](@/guide/check-and-post/posting.md#post-processors).

**Átvitt előgyártmány.** Az az anyag, amelyet egy felfogás maga után hagy. Egy későbbi felfogás a nyers előgyártmány helyett ezt veheti előgyártmány-forrásnak, így az ellenőrzés és a maradékmegmunkálás látja a már eltávolított anyagot. Az új felfogások az előgyártmányt és a nullponteltolást is átvehetik az aktív felfogásból. Lásd: [Felfogások](@/guide/set-up/setups.md#carrying-stock-to-the-next-setup).

**Ütközés.** Olyan mozgás, amely nekimegy egy befogókészüléknek. A poszt az egész programot ellenőrzi ütközésekre, és nem írja ki, ha valamelyik mozgás ütközik. Lásd: [Posztolás](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**CL-adatok.** A szerszámhely-adatok (cutter location data): a szerszámpozíciók semleges listája, amelyet a CAM állít elő, mielőtt bármelyik poszt G-kóddá alakítaná. Lásd: [A modelltől a gépig](@/guide/model-to-machine.md#the-five-steps).

**Nyelvjárás.** A vezérlő saját G-kód-változata, amelyet egy posztszkript ír ki. A Post oldal név szerint kínálja fel a nyelvjárásokat. Lásd: [Posztolás](@/guide/check-and-post/posting.md#post-processors).

**Próbafutás.** A program futtatása forgácsolás nélkül (üresjárati fogás), a riasztások és a hibás mozgások biztonságos feltárására. Lásd: [A modelltől a gépig](@/guide/model-to-machine.md#at-the-machine).

**Dutchman.** Különálló átalakító, amely natív CAD-fájlokat SolidCraft-tervekké (`.sc`) alakít. Nem része a CamCraftnak. Lásd: [A modelltől a gépig](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Generate.** Kiszámítja egy művelet szerszámpályáját, és ellenőrzi azt. Ha a generálás nem tud biztonságos pályát készíteni, olyan üzenettel áll le, amely megnevezi a hibás beállítást vagy geometriát, és soha nem hagy hátra részleges pályát. Lásd: [Műveletek](@/guide/operations/_index.md#generating).

**Belemarás.** Az alkatrészből eltávolított anyag ott, ahol a program fogása behatol a modellbe. A poszt elutasítja a belemarást tartalmazó programot, a Deviate pedig megmutatja, hol van. Lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md#common-post-refusals).

**Szerszámtartó.** A marószerszámot befogó szerszámtartó. A szerszámtartó profilja a szerszámszerkesztőben rajzolható meg, vagy a szerszámtartó-könyvtárból vehető át, és ha a tartó nekimegy az alkatrésznek, a műveletnél figyelmeztetés jelenik meg. Az útmutató részletei: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md#holders-and-profiles).

**Szerszámtartó-test.** A szerszámtartó teste, vagyis az orra feletti szakasz, amelyet a szerszámszerkesztő Body füle rajzol meg. A program a szerszámtartó többi részéhez hasonlóan ezt is ellenőrzi az alkatrésszel szemben. Lásd: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md#imported-and-modular-tool-bodies).

**Hajtott szerszámozás.** Hajtott szerszám egy esztergagép vagy maró-eszterga gép revolverfejében. Ha egy pálya C orsószögeket ad meg, az hajtott szerszámos megmunkálás: az S szó a hajtott szerszámot forgatja, a munkadarab pedig csak a C tengelyen fordul. Lásd: [Felfogások](@/guide/set-up/setups.md#machines).

**MCP.** A Model Context Protocol. A `camcraft-cli mcp` MCP-kiszolgálóként teszi elérhetővé a CamCraftot, így egy MI-ügynök felület nélkül vezérelheti ugyanazokkal a visszavonható parancsokkal, amelyeket az ablak is használ. Lásd: [Posztolás](@/guide/check-and-post/posting.md#headless-posting).

**Mill-turn.** A CamCraftban olyan esztergagép (többfeladatos esztergaközpont), amely hajtott szerszámmal marni is tud, általában C tengelyen, így egy felfogásban végez marást és esztergálást. A Setup csoport Mill-turning eleme a marási és az esztergálási műveletcsoportokat is megjeleníti. A beépített gép a `millturn.mch` (Multitasking 5-axis). Ugyanezt a szót néha a marógépen végzett esztergálásra is használják, ami más felfogás: lásd azt a szócikket. Lásd: [Felfogások](@/guide/set-up/setups.md#machines).

**Modell.** Importált 3D rácsháló, STEP-fájl vagy SolidCraft-terv (STL, OBJ, STEP, `.sc` vagy `.solidcraft`), amely leírja az alkatrészt. A **File > Import model…** paranccsal importálható. Lásd: [Első futtatás](@/guide/getting-started/first-run.md#a-first-toolpath).

**Natív fájl.** Egy CAD-program saját fájlja (`.f3d`, `.sldprt`), szerkeszthető elemtörténettel. A CamCraft nem nyitja meg: exportáljon STEP-fájlt, vagy alakítsa át a Dutchman programmal. Lásd: [A modelltől a gépig](@/guide/model-to-machine.md#design-files-native-and-neutral).

**Művelet.** Egy megmunkálási lépés: egy szerszám, a megmunkálandó terület és a fogásvétel módja, amelyek a Geometry, Heights, Passes, Lead in / Lead out (ráállás / leállás), Feeds (előtolások) és (néhány típusnál) Machine füleken állíthatók be. Lásd: [Műveletek](@/guide/operations/_index.md).

**Alkatrész.** A megmunkálás alatt álló fizikai darab. A modellek ezt írják le, az előgyártmányból fogásokkal ezt alakítják ki, a Deviate pedig ehhez hasonlítja a megmunkált előgyártmányt. Lásd: [Első futtatás](@/guide/getting-started/first-run.md#a-first-toolpath).

**Poszt.** Posztprocesszor: egy `.cps` szkript, amely a műveleteket egy adott vezérlő NC-programjává alakítja. A felfogás a Post oldalon választja ki a posztját, vagy a **Load post (.cps)** paranccsal sajátot tölt be. Lásd: [Posztolás](@/guide/check-and-post/posting.md#post-processors).

**Csökkentett pontosság.** Olyan STEP-modell, amelyet az importáló által ígértnél durvább rácshálóval importáltak. A modell oldala ezt jelzi, és a programkapu nem hajlandó olyan ellenőrzési ítéletek alapján posztolni, amelyekért nem tud szavatolni, amíg a modellt nagyobb lépéskerettel újra nem importálják. Lásd: [Első futtatás](@/guide/getting-started/first-run.md#a-first-toolpath).

**Elutasítás.** A CamCraft nem hajt végre olyan műveletet, amelyet nem tud biztonságossá tenni. Az elutasított posztolás, módosítás vagy generálás semmit sem ír ki, és megnevezi az okot; ez nem összeomlás. Lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

**Maradékanyag.** A korábbi műveletek után még le nem munkált anyag, amelyből a későbbi műveletek és a maradékmegmunkálás dolgozik. A **Frame rest** a nézetet a legrosszabb megmunkálatlan helyre viszi. Lásd: [Műveletek](@/guide/operations/_index.md#checking).

**Felfogás.** Az alkatrész egyféle rögzítése egy adott gépen: az előgyártmánya, nullponteltolása, gépe, posztja, befogókészülékei, szerszámai és műveletei. Lásd: [Felfogások](@/guide/set-up/setups.md).

**Beállítólap.** Egy felfogáshoz tartozó szöveges oldal, amely a szerszámokat a cserék sorrendjében sorolja fel, a fogások és a gyorsmenetek hosszával és a becsült idővel. Az **Export setup sheets…** írja ki ezeket; a posztolás nem. Lásd: [Felfogások](@/guide/set-up/setups.md#setup-sheets).

**Mondatonkénti üzem.** A vezérlő olyan üzemmódja, amely végrehajt egy mondatot, majd várakozik. Ez a biztonságos módja egy új program lépésenkénti végigfuttatásának. Lásd: [Programbelövés](@/guide/fundamentals/proving-out.md).

**Elavult.** Olyan művelet, amelynek a szerszámpályája már nem felel meg a bemeneteinek: a modell, az előgyártmány, a szerszám, a nullponteltolás vagy a művelet saját beállításai a generálás után megváltoztak. Az elavult művelet megakadályozza a posztolást, amíg újra nem generálják. Lásd: [Műveletek](@/guide/operations/_index.md#generating).

**Fogásmélység.** A fogásonkénti forgácsolási mélység a szerszámtengely mentén; a Passes fülön állítható be. Lásd: [Műveletek](@/guide/operations/_index.md#the-settings-tabs).

**Marási szélesség (oldallépés).** A szomszédos fogások közötti oldalirányú távolság; a Passes fülön állítható be. Az Auto a barázdacsúcs-törvényt alkalmazza ott, ahol a művelettípus kínálja. Lásd: [Műveletek](@/guide/operations/_index.md#the-settings-tabs).

**Kinyúlás.** A szerszámcsúcs és a szerszámtartó orrának homloklapja közötti hossz: a horonyrész és a szár együtt, amely a szerszám szerszámtartó-profilján látható. Lásd: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md#holders-and-profiles).

**Előgyártmány.** A nyers tömb, amelyből az alkatrész készül: téglatest, henger vagy egy modell másolata, a Setup csoport **Stock** elemével beállítva. Az ellenőrzés és a szimuláció ebből vesz fogást. Lásd: [Felfogások](@/guide/set-up/setups.md).

**Ráhagyás.** Az alkatrészen hagyott anyag, amelyet egy későbbi művelet távolít el; a Passes fülön a **Stock to leave** értékkel állítható be. Lásd: [Műveletek](@/guide/operations/_index.md#the-settings-tabs).

**Szerszámszám.** A program által hívott `T` szám (zsebszámnak is nevezik). Egyeznie kell a gép azon helyére betöltött szerszámmal és a szerszám sorával a vezérlő szerszámtáblázatában. Lásd: [Szerszámok és szerszámkönyvtárak](@/guide/set-up/tools.md).

**Szerszámkorrekció (eltolás).** A szerszám mért hossza (`H`) és sugara (`D`), amelyet a vezérlő a szerszámszám alatt tárol. Lásd: [A modelltől a gépig](@/guide/model-to-machine.md#at-the-machine).

**Szerszámorsó.** A marószerszámot forgató orsó, szemben a tokmányt tartó munkaorsóval. A marási poszt S szava ezt hajtja. Lásd: [Felfogások](@/guide/set-up/setups.md#machines).

**Szerszámpálya.** A marószerszám azon mozgásai, amelyeket egy művelet generál és a műveletnél gyorsítótárban tárol. A **Paths** egyszerre mutatja az összes tárolt szerszámpályát. Lásd: [Műveletek](@/guide/operations/_index.md#generating).

**Esztergálás marógépen.** Esztergaként használt marógép: az alkatrész a marógép orsójában forog, az esztergaszerszámok a gépasztalon állnak, és minden szerszámnak saját nullponteltolása van. Egyes műhelyek ezt is „mill-turn” néven emlegetik, de ez nem a CamCraft Mill-turn típusa (hajtott szerszámozás esztergagépen). A CamCraftban ehhez marási felfogáson egy „alkatrész az orsóban” mód tartozik, amely csak MCP-n keresztül állítható be. A patron orrát és a szomszédos, gépasztalon lévő szerszámokat a program még nem ellenőrzi ütközésre: ezeket a biztonsági távolságokat ellenőrizze saját maga.

**Verify.** Az egész program ellenőrzése a kiírás előtt: a szimulált előgyártmányon nincs belemarás, egyetlen mozgás sem ütközik befogókészülékbe, és egyetlen mozgás sem lépi túl a felszerelt gép által megadott határértékeket. Lásd: [Posztolás](@/guide/check-and-post/posting.md#what-is-checked-before-anything-is-written).

**MKR (WCS).** A munkadarab-koordinátarendszer, amelyben a program íródik. Minden felfogásnak van egy sajátja, és a poszt G54–G59 jelöléssel látja el. Lásd: [Felfogások](@/guide/set-up/setups.md#work-offset).

**Nullponteltolás.** Az MKR elhelyezése az előgyártmányon, a Setup csoport **Origin** elemével beállítva. A nullponteltolástól mért magasságok a felfogás eltolását veszik alapul. Lásd: [Felfogások](@/guide/set-up/setups.md#work-offset).

**Munkaorsó.** Az az orsó, amely a tokmányt tartja egy esztergagépen vagy maró-eszterga gépen. Az esztergálási szakasz ezen indul, és a felfogás tokmányának megengedett értékét meghaladó, állandó fordulatszámú (G97) beállítást a program elutasítja, nem pedig lekorlátozza. Lásd: [Felfogások](@/guide/set-up/setups.md#machines).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Fglossary.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Fglossary.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
