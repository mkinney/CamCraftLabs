+++
title = "Hibaelhárítás"
description = "Keresse meg a látott üzenetet, és tudja meg, mit jelent és hogyan javítható."
weight = 4
aliases = ["guide/troubleshooting/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/reference/troubleshooting.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

<!-- Maintainers: every `### ` heading holds the message(s) as backticked
spans. Text between angle brackets and `...` are placeholders. Each
remaining fragment of 8+ characters must still appear in the sources under
crates/ - the test crates/app/tests/docs_troubleshooting.rs fails on a stale
one. Never write a message here that was not copied from the code. -->

Ez az oldal aszerint van rendezve, amit Ön lát. Keresse meg az üzenetet (vagy az elejét; a csúcsos zárójelben lévő részek helyére az Ön művelete, szerszáma vagy számai kerülnek), olvassa el, mit jelent, majd kövesse a javítás lépéseit. Az elutasítások mögötti szabályokat lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

## Az alkalmazás nem nyit ablakot

### `no GPU adapter could render to this window`

**Jelentése.** A CamCraft a videokártyával rajzol, és a kipróbált adapterek egyike sem tudott megjeleníteni az ablakban. Az üzenet ezután felsorolja, mit próbált ki a program, és mit hagyott ki.

**Okok.** Régi vagy hiányzó grafikus illesztőprogram; GPU nélküli távoli asztal vagy virtuális gép; olyan illesztőprogram, amely csak egyetlen grafikus háttérrendszerrel működik.

**Megoldás.**
1. Frissítse a grafikus illesztőprogramot, és indítsa el újra az alkalmazást.
2. Válasszon háttérrendszert: indítsa a CamCraftot a `--gpu-backend dx12`, `metal`, `vulkan` vagy `gl` kapcsolóval, vagy állítsa a `CAMCRAFT_GPU_BACKEND` környezeti változót ezek egyikére. A kapcsoló elsőbbséget élvez a változóval szemben.
3. Ha az egyik kártya nem megfelelő, nevezze meg a kívántat a `--gpu <part of its name>` kapcsolóval (vagy a `CAMCRAFT_GPU` változóval).

### `unknown GPU backend '<name>' (expected dx12, metal, vulkan or gl)`

**Jelentése.** A kért háttérrendszer nem tartozik a négy lehetőség közé. A CamCraft a nevét megnevezve elutasítja, ahelyett hogy szó nélkül másikat választana.

**Megoldás.** Javítsa az írásmódot a `--gpu-backend` kapcsolónál vagy a `CAMCRAFT_GPU_BACKEND` változónál. Az érték nélküli kapcsolót (`--gpu-backend needs a value ...`, `--gpu needs an adapter name ...`) a program ugyanígy elutasítja: adjon meg hozzá értéket.

## Az asztali környezet lefagy vagy újraindul a CamCraft megnyitásakor (Linux, két GPU)

**Jelentése.** Egynél több videokártyája van, és a CamCraft egy olyan dedikált kártyán rajzolta ki az ablakát, amelyhez nincs monitor csatlakoztatva, miközben a monitorai a másik kártyán vannak (ez gyakran a processzorba épített kártya). Egyes Wayland asztali környezetek nem tudják átvenni a képet olyan kártyától, amely egyetlen monitort sem hajt meg. A jelenséget KDE Plasma 6.8 és Intel Arc kártya mellett, asztali számítógépen észlelték: az asztali környezet a `Vulkan device lost` üzenetet naplózza, és összeomolhat, ami minden nyitott ablakot bezár. Ugyanezen a kártyán más programok is ezt teszik, például a `vkcube`, tehát az ok az asztali környezet és a grafikus illesztőprogram, nem a CamCraft.

A napló (`camcraft.log`) megadja, melyik kártyát használta a program. Ha elérhető volt egy második kártya, a naplóban egy `gpu: drawing on the discrete` kezdetű sor is szerepel.

**Megoldás.** Válassza azt a kártyát, amelyhez a monitorai csatlakoznak:
1. Indítsa a CamCraftot a `--gpu <part of its name>` kapcsolóval, például: `--gpu "UHD Graphics 630"`, vagy állítsa a `CAMCRAFT_GPU` változót ugyanerre a szövegre. A nevek a napló `gpu: seen` soraiban találhatók.
2. Vagy futtassa Wayland helyett X11-en keresztül, ekkor a dedikált kártya marad használatban: `env -u WAYLAND_DISPLAY WINIT_UNIX_BACKEND=x11 camcraft`.

## A GPU-számítás visszaáll a CPU-ra

A naplóban megjelenhet a `uncaptured GPU error` vagy a `GPU compute device lost` üzenet. Ekkor a megosztott számítási eszköz a folyamat hátralévő idejére letiltva marad. A CamCraft megőrzi a hiba első okát, egyszer naplózza, és a későbbi előgyártmány-forgácsolási számításokat CPU-n végzi. Nem próbálja újra és újra létrehozni a meghibásodott számítási eszközt.

Ha letiltott GPU-számítással szeretne indulni, a CamCraft indítása előtt állítsa be: `CAMCRAFT_GPU_COMPUTE=off`. Ez nem választja ki az ablakot kirajzoló adaptert. A számítás CPU-ra való visszaállása nem jelent helyreállást a grafikus illesztőprogram minden hibájából: ha az ablak nem tud kirajzolódni, kövesse a fenti, ablakra vonatkozó hibaelhárítási lépéseket. A CPU-ra való visszaállás nem kerüli meg az ellenőrzést, és nem igazolja a gép biztonságát.

## Posztolás

Ezek mind a **Post refused** ablakban jelennek meg; a fájlba semmi nem került.

### `no operations to post`

**Jelentése.** A dokumentumban nincs kiírandó művelet.

**Megoldás.** Adjon hozzá egy műveletet, majd generálja le, és posztoljon újra.

### `no operations to post: every operation is suppressed`

**Jelentése.** Vannak műveletek, de mindegyik ki van kapcsolva, így a program üres lenne.

**Megoldás.** Szüntesse meg az elnyomását azoknak a műveleteknek, amelyeknek a programban kell lenniük.

### `<operation>: no toolpath yet - generate it first`

**Jelentése.** A művelet soha nem lett legenerálva, így nincs mit posztolni.

**Megoldás.** Jelölje ki a műveletet, kattintson a **Generate** gombra, majd posztoljon újra.

### `<operation>: inputs moved since generation - regenerate before posting`

**Jelentése.** A művelet szerszámpályája elavult. A modell, az előgyártmány, a szerszám, a nullponteltolás vagy a művelet saját beállításai megváltoztak a generálás óta. A művelet oldala ugyanezt az állapotot `Stale` jelzéssel mutatja, az okával együtt.

**Megoldás.** Jelölje ki a műveletet, és kattintson a **Generate** gombra. Az összes elavult művelet megtalálásához keresse a `Stale` jelzést a műveletek oldalain. Egy szerszámkönyvtár-fájlból betöltött, azonos nevű szerszám is elavulttá teszi az azt használó műveleteket: generálja újra őket.

### `<operation>'s tool '<tool>' is gone; ...` / `... - fix the tool before posting`

**Jelentése.** Azt a szerszámot, amellyel a művelet készült, törölték, már nem szerszám, vagy nem tud ilyen fajta műveletet forgácsolni (az üzenet megnevezi, mire van szüksége a műveletnek). Az újragenerálás nem segítene, ezért a program letiltja a posztolást, és megnevezi az érintettet.

**Megoldás.** Nyissa meg a műveletet, válasszon megfelelő szerszámot a Geometry fülön (vagy adja hozzá újra a szerszámot), majd kattintson ismét a **Generate** gombra.

### `<operation>: tool <n> is not in the library`

**Jelentése.** A művelet szerszámszáma nem szerepel a dokumentum szerszámkönyvtárában.

**Megoldás.** Adja hozzá a szerszámot, vagy válasszon másikat a művelethez, majd generáljon újra.

### `post blocked - <operation>: <n> warning(s): ...`

**Jelentése.** A művelet saját ellenőrzései valami nem biztonságosat találtak a szerszámpályájában. A megjelölt mozgások ki vannak emelve a nézetablakban. Az alábbi sorok a gyakori figyelmeztetéseket magyarázzák el.

**Megoldás.** Olvassa el a figyelmeztetéseket, javítsa a mindegyikben megnevezett beállítást vagy geometriát, és generáljon újra.

### `gouge: program cuts below the model in <n> cell(s), worst ...`

**Jelentése.** A teljes program szimulációja azt találta, hogy anyag lett eltávolítva az alkatrészből, adott számú rácscellában; megadja a legnagyobb mélységet és annak helyét is.

**Okok.** Túl kicsi vagy negatív ráhagyás; egy sarokhoz túl nagy szerszám; az előgyártmány vagy a modell egymáshoz képest rosszul van elhelyezve; egy korábbi művelet szerszámpályája, amely belevág a kész felületbe.

**Megoldás.**
1. Futtassa a **Simulate** és a **Deviate** funkciót, hogy lássa, hol van a hiba.
2. Javítsa az ott forgácsoló műveletet (ellenőrizze a ráhagyását, a szerszámát és a mélységeit), és generálja újra.
3. Posztoljon újra.

### `stock sim did not judge this program: ...`

**Jelentése.** Az előgyártmány-szimuláció nem tudta ellenőrizni a programot, ezért a CamCraft nem állíthatja, hogy az biztonságos. Ha a műveleteket más ellenőrzés sem fedi le, a program elutasítja a posztolást, nem engedi át értékelés nélkül.

**Megoldás.** Olvassa el a kettőspont utáni indoklást. Jellemző ok a hiányzó előgyártmány (lásd alább a `no stock yet` bejegyzést) vagy egy friss eredmény nélküli művelet: adja meg az előgyártmányt, generálja újra a megnevezett műveleteket, és posztoljon újra.

### `<operation> carries no generator-time verify verdict`

**Jelentése.** A művelet szerszámpályája a generáláskor lefutó biztonsági ellenőrzés nélkül készült, így azt semmi sem értékelte.

**Megoldás.** Generálja újra a műveletet.

## Frissítés után a műveletek elavulttá válnak

Egy új programverzió kijavíthatja valamelyik szerszámpálya-generátor hibáját. Ha egy ilyen javítás megváltoztatja a szerszámpályát, akkor minden olyan gyorsítótárazott szerszámpálya, amelyet egy projekt a javítás előtt mentett, egyszer elavultnak jelenik meg. Posztolás előtt generálja újra ezeket a műveleteket. Így egy régi, hibás mozgás soha nem kerülhet észrevétlenül posztolásra.

## Ellenőrzési figyelmeztetések (ütközések)

Ezek a művelet oldalán és a nézetablakban jelennek meg, és letiltják a posztolást.

### `shank/holder at move <n> collides with the uncut stock` (vagy `... the part or an island`)

**Jelentés.** A szerszám szára vagy a szerszámtartó annál a mozgásnál belenyúlik az anyagba: a szerszám túl rövid a mélységhez, vagy a szerszámtartó túl széles a helyhez.

**Megoldás.** Használjon hosszabb szerszámot vagy nagyobb kinyúlást (**Tools**, a szerszám tartója és hossza), karcsúbb szerszámtartót vagy kisebb fogásmélységet, majd generálja újra.

### `holder body at move <n> rubs the <part or uncut stock> - <x> mm short of clearance`

**Jelentés.** A szerszámtartó a számára előírt biztonsági távolságnál közelebb kerül az alkatrészhez vagy a még nem forgácsolt előgyártmányhoz.

**Megoldás.** Ugyanaz, mint fent: nagyobb kinyúlás vagy kisebb szerszámtartó.

A külső program (olyan program, amelyet nem a CamCraft generált) NC-szimulációja is a beszerelt állapotában veszi figyelembe a szerszámot: a kinyúlását, a megrajzolt nyakát és a szerszámtartó testét, az alkatrészhez képest megítélve, nem pedig egyszerű hengerként. Ezért az ilyen programban az alkatrésznek ütköző szerszámtartó-perem a szimuláció testre vonatkozó észrevételeként jelenik meg, és nem számít szó nélkül megfeleltnek.

### `rapid move <n> travels through stock (below the clearance plane, or at it below the stock top)`

**Jelentés.** Egy gyorsmozgás az előgyártmány fölött haladás helyett áthaladna az előgyártmányon. A mozgás a biztonsági távolság síkja alatt van, vagy a biztonsági távolság síkjában van, és maga a sík az előgyártmányon belül helyezkedik el. A második esetben a műveletnél a `Clearance in stock: ...` megjegyzés is megjelenik a magasságokkal.

**Megoldás.** A művelet Heights fülén emelje a biztonsági távolság magasságát az előgyártmány tetejére vagy fölé, majd generálja újra. Az előgyártmány tetejének lemunkálása síkmarással egy korábbi műveletben nem javítja ki az előgyártmányon belüli biztonsági távolság síkját: a művelet első mozgásának továbbra is el kell kerülnie az előgyártmányt a kiinduláskori állapotában (lásd alább az első gyorsmenetről szóló bejegyzést).

A posztolt vagy külső program NC-szimulációja a program sorrendjében forgácsolja az előgyártmányt, és minden gyorsmenetet a korábbi mozgások után megmaradó előgyártmányhoz képest ítél meg, így a még fogással nem érintett előgyártmányba tartó gyorsmenetet ott is megtalálja. Az a gyorsmenet, amelyet a vizsgálat a kereten belül nem ért el, így jelenik meg: "rapid move <n> was not judged (station budget spent)". Ez nem jelent megfelelést.

### `tool meets the part on rapid move <n>`

**Jelentés.** A szerszám, a szára vagy a szerszámtartója egy gyorsmozgás során hozzáér a kész alkatrészhez. A mozgás lehet kiemelés vagy süllyesztés is, nem csak átállás. Ez nem azonos a fenti, előgyártmányra vonatkozó üzenettel: a biztonsági távolság síkja lehet helyes. A diagnosztika az alkatrészt érintő gyorsmeneteket saját csoportban, az előgyártmányt érintő gyorsmenetektől elkülönítve mutatja, mindegyiket a mozgás számával. Az MCP `verify` a `rapid_in_part` típust jelenti. Ez a találat megakadályozza a posztolást.

**Megoldás.** Jelölje ki a megnevezett mozgást a nézetablakban. Vigye távolabb a belépést vagy az összekötő mozgást az alkatrésztől, növelje a visszahúzás vagy a biztonsági távolság magasságát, vagy használjon rövidebb vagy karcsúbb szerszám-összeállítást. Ezután generálja újra.

### `the first rapid (move <n>) comes from an unknown X/Y at the clearance height Z<h>, under the <stock|fixture> top at Z<t> - raise the clearance height above Z<t>`

**Jelentés.** Szerszámcsere után a gép nem tudja, hogy a szerszám az asztal síkjában hol áll. Először felfelé vagy lefelé a biztonsági távolság magasságára mozog, majd ezen a magasságon áthalad a művelet kezdőpontjához. Ez a mozgás az előgyártmány bármely része vagy bármely befogókészülék fölött elhaladhat. (A Haas posztprocesszor ehelyett a gép biztonságos magasságára emel, ha a gépfájl megad ilyet, és a művelet kezdőpontjánál ereszkedik le. A vizsgálat ugyanaz.) Itt a biztonsági távolság `Z<h>` magassága alacsonyabb az előgyártmány vagy egy befogókészülék tetejénél (`Z<t>`), ezért a mozgás beleütközhet. A vizsgálat a teljes előgyártmányt a kiinduláskori állapotában és a felfogás minden befogókészülékét figyelembe veszi, bárhol is vannak, mert nem ismert, honnan érkezik a szerszám. Megbillentett (3+2) műveletnél a magasságokat a megbillentett szerszám mentén, a megbillentett sík origójától mérik.

**Megoldás.** A művelet Heights fülén emelje a biztonsági távolság magasságát `Z<t>` fölé, majd generálja újra. Ez olyan zsebben végzett műveletre is vonatkozik, amelyet egy korábbi művelet fogásai már kimunkáltak: a biztonsági távolság magasságának akkor is az előgyártmány kiinduláskori teteje és minden befogókészülék teteje fölött kell lennie.

A posztolás és a **Verify** újragenerálás nélkül is újra elvégzi ezt a vizsgálatot a befogókészülékek és az előgyártmány jelenlegi állapotával. A Generate után hozzáadott vagy megemelt befogókészüléket a posztolás észreveszi, az első mozgás útjából elmozdított befogókészülék pedig már nem tartja vissza a posztolást. Ha ez az új kiértékelés nem tud befejeződni, vagy nem tudja megítélni a gépasztalt, az utolsó Generate eredményei maradnak érvényben, és ezt a posztolás sora jelzi. A művelet oldala az utolsó Generate eredményét mutatja, amíg a műveletet újra nem generálják.

### `the first rapid (move <n>) comes from an unknown position at the clearance height <h> mm, under the <stock|fixture> top at <t> mm (both measured along the tilted tool axis) - raise the clearance height by at least <d> mm`

**Jelentés.** Ugyanaz a vizsgálat, mint a fenti bejegyzésben, megbillentett (3+2) műveletnél. A magasságokat a megbillentett szerszám mentén mérik. `<h>` a biztonsági távolság magassága, ahogyan a műveletben be van állítva, `<t>` pedig az előgyártmány vagy egy befogókészülék legmagasabb sarka, ugyanígy mérve. A legmagasabb sarok azon az oldalon van, amelyet a billentés felemel, ezért magasabban lehet, mint az előgyártmány teteje álló helyzetű előgyártmánynál.

**Megoldás.** A művelet Heights fülén emelje a biztonsági távolság magasságát legalább `<d>` mm-rel, majd generálja újra.

### `<shank|holder|spindle housing|rapid|flute> at move <n> strikes a fixture`

**Jelentés.** A szerszám, a szerszámtartó vagy egy gyorsmenet nekiütközik a felfogásban lévő satunak, leszorítónak vagy más befogókészüléknek. A vizsgálat a szerszámot a beszerelt állapotában veszi figyelembe: a kinyúlást, a megrajzolt nyakat és a szerszámtartó testét. A posztolt program NC-szimulációja ugyanezt a beszerelt alakot ítéli meg a befogókészülékekhez képest.

**Megoldás.** Helyezze át vagy méretezze át a befogókészüléket a felfogás Fixtures oldalán, vagy módosítsa a műveletet úgy, hogy elkerülje azt (hosszabb szerszám, más megközelítés), majd generálja újra.

### `spindle housing not checked against the workholding: <machine '<model>'> states no spindle body diameter and length (<operations>) - only the tool, shank and holder were checked`

**Jelentés.** A felfogásban van munkadarab-befogás, és a befogókészülék-vizsgálat az orsóház nélkül futott le, mert a gépfájl nem adja meg a méretét (vagy nincs gép felszerelve: a sor ekkor ezt írja: "no machine is mounted"). A szerszámot, a szárat és a szerszámtartót megvizsgálta. A CamCraft soha nem feltételez orsóházméretet. Ezt a sort az ellenőrzési jelentés és az NC-szimuláció is kiírja. Ez egy „nem megítélt” sor, nem jelent megfelelést.

**Megoldás.** Adja meg az orsótest átmérőjét és hosszát a gép fejénél (`body_diameter` és `body_length` a `.mch` fájlban), vagy szereljen fel olyan gépet, amely megadja ezeket, majd ellenőrizze újra. Addig a gépen ellenőrizze az orsóház és a munkadarab-befogás közötti biztonsági távolságot.

### `spindle head above the nose not checked against the workholding: <machine '<model>'> states the spindle nose only (<operations>) - the tool, shank, holder and spindle nose were checked`

**Jelentés.** A felfogásban van munkadarab-befogás, és a gépfájl csak az orsóorrot adja meg (`body_nose_only: true`). A befogókészülék-vizsgálat megítélte a szerszámot, a szárat, a szerszámtartót és az orsóorrot, de az orr fölötti szélesebb orsófejet nem. A Tormach PCNC 770 és PCNC 1100 fájlok adják ezt a sort: a Tormach közzéteszi az orr méretét, de a fej teljes alakját nem. Ez egy „nem megítélt” sor, nem jelent megfelelést.

**Megoldás.** A gépen ellenőrizze az orsófej és a magas munkadarab-befogás közötti biztonsági távolságot. Ha ismeri a fej alakját, adjon meg a gépfájl saját másolatában egy olyan testet, amely magában foglalja azt, és távolítsa el a `body_nose_only` bejegyzést.

### `flat or bull-nose rest unmeasured from move <n>`

**Jelentés.** Az Envelope ellenőrző a sík végű szármaró vagy a sarokrádiuszos maró egyenes, álló tengelyű forgácsoló mozgásait belemarás szempontjából a tömörtest-modellhez képest ellenőrizte (az íves vagy billentett mozgások a biztonság érdekében belemarásnak számítanak), de ezeknél a maróknál nem mérte a megmaradó anyagot. A 3D Finish Waterline esetében a megadott Stepdown fogásmélységnél méri; ott is megjelenik ez a figyelmeztetés, ha a modellnek több lapja van, mint amennyit a vizsgálat mintavételez, vagy ha a szinteken belül lefelé néző lap van. Az MCP `verify` ezt `rest_unjudged` típusként jelenti.

**Megoldás.** Mivel a nem mért megmaradó anyagot a rendszer soha nem tekinti nullának, ez a figyelmeztetés visszatartja a posztolást. Az Envelope simítási műveletekhez használjon gömbvégű marót, vagy posztolás előtt ellenőrizze a művelet módját és a szerszám típusát.

### `<mm> mm left near move <n> where the flat or bull-nose cannot form the model (a corner tighter than the cutter)`

**Jelentés.** A sík végű szármaróval vagy sarokrádiuszos maróval végzett 3D Finish Waterline olyan anyagot hagy meg, amelyet a maró nem ér el: ha úgy állna be, hogy ott érintse a modellt, belevágna egy szomszédos lapba. A szokásos ok egy belső sarok, amelynek sugara kisebb a szerszám sugaránál. A szám a legnagyobb megmaradt anyagvastagság, a művelet fogásai alapján mérve. Az MCP `verify` ezt `rest_unformed` típusként jelenti.

**Megoldás.** A figyelmeztetés akkor is visszatartja a posztolást, ha egy későbbi művelet kimunkálná a sarkot. Használjon olyan szerszámot, amelynek sugara nem nagyobb a sarok sugaránál.

## Gépi korlátok

### `machine <name>: <n> limit problem(s): ...`

**Jelentés.** A program többet kíván, mint amire a felszerelt gép a megadott adatai szerint képes. Minden problémát megnevez. Kettő, amellyel gyakran találkozhat:

- `<operation>: tool <n> runs <rpm> rpm, above the machine's <max>` (vagy `below`): az orsófordulatszám kívül esik a gép tartományán.
- `<operation>: move <i> reaches <v> in <axis>, the stroke is <lo>..<hi>`: egy mozgás túlmegy egy tengely végén.

**Okok.** A program valóban kívül esik a gép tartományán, vagy a gépfájlban szereplő szám hibás.

**Megoldás.**
1. Fordulatszám (rpm) esetén módosítsa a művelet (vagy a szerszám) orsófordulatszámát.
2. Löket esetén helyezze át a nullponteltolást vagy az alkatrészt úgy, hogy a mozgás a löketen belül maradjon, vagy válasszon másik gépet.
3. Ha a gépfájlban szereplő szám hibás, javítsa ki a gépszerkesztőben a gép kézikönyve alapján.

## Előgyártmány, felfogások és befogókészülékek

### `(unresolved: no stock yet - set it up in Setup > Stock)`

**Jelentés.** A műveletnek előgyártmányra van szüksége a számításhoz, a felfogásban pedig nincs.

**Megoldás.** Lépjen a Setup > Stock oldalra, és adja meg az előgyártmányt (lásd: [Felfogások](@/guide/set-up/setups.md)), majd generáljon újra. A satu párbeszédablaka ugyanezt más szavakkal mondja: a satu az előgyártmányt fogja be, nem az importált modellt.

### `the stock reaches <n> mm into the fixed jaw - place the vise against the stock first`

**Jelentés.** A satu és az előgyártmány átfedi egymást, ezért a satut nem lehet elhelyezni.

**Megoldás.** Vigye a satut az előgyártmánytól távolabb (vagy javítsa az előgyártmány méretét vagy helyzetét a Stock oldalon), majd helyezze el újra.

### `the stock band around the part ... is narrower than the tool (<d> diameter, <leave> stock to leave per wall): no cutter position fits.`

**Jelentése.** A megmaradó alkatrészanyag körüli, előgyártmány-forrású 2D Pocket zsebmarás, 2D Adaptive vagy 2D Offset eltolásos művelet a területbeállítások és a ráhagyás figyelembevétele után az előgyártmány-sávban sehol sem tudja elhelyezni a marót. Téglalap alakú, előgyártmány és alkatrész közötti sáv esetén az üzenet tartalmazza ezt: `(minimum side width <w>)`; íves, homorú vagy több szigetes sávoknál ez a szélesség elmarad. Minden hosszúság a dokumentum mértékegységében értendő.

**Megoldás.** Használjon kisebb szerszámot, növelje az előgyártmány túlméretét a Setup > Stock oldalon, csökkentse a ráhagyást, vagy inkább **2D Contour** kontúrművelettel vegyen fogást az alkatrész külsején.

## Eszközök

### `tool '<tool>' states no lathe orientation (1-9) - set it in the tool editor`

**Jelentése.** Egy esztergaszerszámnak nincs lapkatájolása, ezért a CamCraft nem tudja megállapítani, melyik sarkot mérték be.

**Megoldás.** Nyissa meg a szerszámot a szerszámszerkesztőben, és állítsa az esztergálási tájolását a lapkának megfelelő, 1 és 9 közötti számra.

### `holder not set: <reason>` / `holder profile not set: <reason>`

**Jelentése.** A program nem fogadta el a rajzolt, importált vagy a könyvtárból kiválasztott szerszámtartót. Ezt az ok követi. Könyvtári szerszámtartónál ez lehet `a Ø<d> mm shank does not fit - the holder takes <sizes>` vagy `there is no holder '<name>' in the holder library`; szerszámtestnél `the tool body reaches into the flutes`.

**Megoldás.** Válasszon olyan szerszámtartót, amely befogadja a szerszám szárát, vagy javítsa a profilt úgy, hogy a szár végén kezdődjön, majd alkalmazza újra. A szerszám megtartja a hengeres szerszámtartóját, amíg a program el nem fogad egy profilt.

## A program nem íródik ki

### `cannot write <path>: <reason>`

**Jelentése.** Az NC programot nem sikerült a választott helyre menteni. Semmi sem került posztprocesszálásra.

**Okok.** A mappa nem létezik vagy írásvédett, a fájl meg van nyitva egy másik programban, vagy a lemez megtelt.

**Megoldás.** Zárja be a fájlt a másik helyen, válasszon olyan mappát, amelybe írhat, majd futtassa újra a posztprocesszálást.

### `<operation>: no post resolved for its setup`

**Jelentése.** A művelet felfogásához nincs posztprocesszor rendelve.

**Megoldás.** Nyissa meg a felfogás Post oldalát, és válasszon beépített posztprocesszort, vagy töltsön be egy `.cps` posztszkriptet a **Load post (.cps)** gombbal.

## Modell importálása

### `file is empty`

**Jelentése.** A kiválasztott fájlnak nincs tartalma.

**Megoldás.** Exportálja újra a modellt a CAD programból, és importálja az új fájlt.

### `corrupt STL: <reason>` (továbbá `corrupt OBJ: ...`, `corrupt STEP: ...`)

**Jelentése.** A fájlt nem sikerült a kiterjesztése szerinti formátumként beolvasni. A kettőspont utáni ok megmondja, hol történt a hiba. Semmi sem került importálásra.

**Okok.** Sikertelen másolás vagy letöltés miatt csonka fájl; más kiterjesztésűre átnevezett fájl; olyan exportálás, amely nem modellt írt ki.

**Megoldás.** Exportálja újra a CAD programból, és ellenőrizze, hogy a fájl ott megnyílik-e.

### `STEP model not meshed: <reason>`

**Jelentése.** A STEP fájlt a CamCraft beolvasta, de az egyik testből nem tudott olyan rácshálót készíteni, amely az importálási tűrésen belül marad. Az ok megnevezi a testet és azt, ami a rácshálózást megakasztotta. Semmi sem került importálásra: a tűrésén kívül eső rácshálót a program soha nem használja szerszámpályához.

**Okok.** Leggyakrabban a rácshálózó korlátja, nem a fájl hibája. Például a `face 0 capped at 2.702e-1 mm sag, tolerance 5e-3 mm` azt jelenti, hogy a rácshálózó akkor hagyta abba a 0 jelű lap finomítását, amikor annak háromszögei még 0.27 mm-re voltak a felülettől, az importhoz pedig 0.005 mm szükséges. Más okok olyan testet neveznek meg, amely a tűréshez képest túl nagy, vagy olyan rácshálót, amely nem záródik.

**Megoldás.** `capped` jelzésű lap vagy él esetén exportálja újra az adott felületet vagy görbét egyszerűbb formában (például 3-ad fokú B-spline-ként), vagy importálja az alkatrész STL-fájlját. A többi ok esetén exportálja újra a modellt, vagy importáljon STL-t.

### STEP-görbe felosztása elutasítva

**Jelentése.** Egy él vagy söpört görbe szakadásos, nem véges pontokat ad, vagy túllépi a korlátozott kiértékelési keretet. Az üzenet megnevezi az élt és a héjat, vagy a söpört lapot. A CamCraft inkább leállítja az importot, mint hogy korlátlan ideig ossza fel a görbét.

**Megoldás.** Javítsa vagy exportálja újra a forrásgeometriát. Egy összekapcsolt B-spline csomópont lehet érvényes; egy tényleges ugrást nem lehet durva tűréssel biztonságossá tenni.

Az a héj, amely ugyanazt a lapot egynél többször sorolja fel, a héj beolvasásakor elutasításra kerül, még mielőtt bármelyik lap rácshálózása megtörténne. Az üzenet megnevezi a lapot, például "face #53 is used twice" (a lap kétszer szerepel). Javítsa a forrásmodellt; ne növelje a tűrést, hogy átjusson rajta.

### `open sides inside the sheet: the free edges of <the faces> run side by side within <d> mm, not stitched (a crack in the mesh)`

**Jelentése.** Megjegyzés, nem elutasítás. Egy felületmodellnek (lemeznek, nem zárt szilárdtestnek) van két olyan lapja, amelyek nyitott élei egymás mellett futnak, de nincsenek összekapcsolva: repedés a lemez belsejében. A megjegyzés minden lappárt egyszer nevez meg (az első nyolcat, utána "and N more" (és még N)), valamint a legszélesebb rést. A lemez ugyanúgy importálódik, mint eddig. Nagyon nagy lemeznél ehelyett ez jelenik meg: "the free edges of the sheet were not checked for gaps between its faces" (a lemez szabad éleit nem ellenőrizte a lapjai közötti rések szempontjából).

**Megoldás.** Ha a repedés számít a szerszámpálya szempontjából, fűzze vagy varrja össze ezeket a lapokat a CAD programban, és importálja újra a fájlt.

### `the partial mesh left out no face, though the strict mesh left one out: the missing faces cannot be named`

**Jelentése.** Egy szilárdtestet nem sikerült zárt rácshálóvá alakítani, és a CamCraft nem tudta megnevezni a nyitva maradó lapokat. Inkább elutasítja az importot, mint hogy olyan lyukas modellt adjon, amelynek lyukára egyetlen üzenet sem mutat rá.

**Megoldás.** Javítsa vagy exportálja újra a szilárdtestet a CAD programban.

### Az éleiről leváló csúcspont miatt elutasított STEP-import

**Jelentése.** A javítás (healing) után a szilárdtesten még mindig van az importálási határértéknél nagyobb végpontrés. A határérték 0.001 mm, ha a fájl nem ad meg tűrést; ha megad, akkor azt a tűrést kapja, 0.001 és 0.01 mm között. Az elutasítás közli az alkalmazott határértéket, valamint megadja a rést és a legnagyobb rést mutató csúcspont koordinátáit milliméterben, például `vertex (40.000000, 40.000000, 60.500000) mm`, hogy megtalálhassa a CAD programban.

**Megoldás.** Javítsa vagy exportálja újra a modellt annál a csúcspontnál.

Egyes fájlok a korábbinál kevesebb gonddal olvashatók be. A program már nem utasít el egy szilárdtestet, ha a geometriai mag egy lapon létrehozott görbét kerekítésnyi különbséggel a lap éle előtt zár le (egy Fusion ellipszisél egy sarokrádiuszon). Az a fájl, amelynek görbe élei nem fekszenek rá a felületeikre, és amely megad tűrést, még egyszer rácshálózható a kértnél durvább tűréssel, amennyire az élrések megengedik. Az ilyen modell csökkentett pontosságú, és az ellenőrzések is ekként kezelik; az a fájl, amely még így sem rácshálózható, elutasításra kerül, és az üzenet megnevezi a kért tűrést. A STEP-beolvasás megszakítása mostantól a sok élű lapok görbéinek létrehozása közben is leállítja a folyamatot.

### a(z) '<model>' modell: `imported incomplete - <hole> - so it has walls missing and no gouge check against it can be trusted; ...`

**Jelentése.** A modell megtekintésre betöltődött, de egy zárt STEP-héj falai a rácshálózás után hiányosak. A modelloldal és az importálási állapot megnevezi a lyukat. A modellen végzett minden művelet posztprocesszálása elutasításra kerül, mert a modellhez képest végzett egyetlen belemarás-ellenőrzésben sem lehet megbízni.

**Megoldás.** Exportálja újra a modellt, vagy importáljon egy hibátlan STL-t. A nagyobb lapkaszám-keret (facet budget) a durva felületeken segít, ezeken a hiányzó falakon nem. A szerszámtest és a befogókészülék importálása továbbra is elutasítja az ilyen héjakat, és nem tölti be őket hiányosan.

### `unsupported file type: <ext>`

**Jelentése.** A CamCraft STEP, STL és OBJ fájlokat olvas; ez a kiterjesztés egyik sem ezek közül.

**Megoldás.** Exportálja a modellt STEP (ez a legjobb, megtartja a pontos felületeket), STL vagy OBJ formátumban.

### `'<ext>' import is not supported yet; import a STEP, STL, or OBJ file instead`

**Jelentése.** Az IGES fájlokat (`.iges`, `.igs`) és a natív CAD fájlokat (például `.sldprt`, `.f3d`, `.ipt`, `.iam`, `.catpart`, `.prt`, `.3dm`, `.sat`) a program a formátumot megnevezve utasítja el: a CamCraft nem tudja beolvasni őket. Az asztali alkalmazásban a **Settings > Tools and import** alatt van egy **cadmpeg program** sor a natív fájlokat STEP formátumba alakító konverter számára, de egyelőre egyetlen natív formátumot sem konvertál rajta keresztül. A böngészős változatban ugyanezeket a fájlokat még az importálás megkezdése előtt elutasítja.

**Megoldás.** Exportálja újra a modellt a CAD programból STEP formátumban.

### `model exceeds the import limit`

**Jelentése.** A modellnek több lapkája (facet) van, mint amennyit egy import tartalmazhat.

**Megoldás.** Exportáljon durvább rácshálót, vagy STEP fájlt (azt a program importáláskor egy adott keretig háromszögeli).

### `imported mesh contains non-finite coordinates`

**Jelentése.** A fájl olyan koordinátát tartalmaz, amely nem szám, ezért a modellben nem lehet megbízni.

**Megoldás.** Javítsa vagy exportálja újra a modellt a CAD programban.

### `the STEP file states no length unit`

**Jelentése.** A STEP fájl egységkontextusaiban nincs hosszegység. A CamCraft nem olvassa be a modellt találgatott mértékegységgel, mert a rossz találgatás az alkatrészt 25.4-szer túl nagyra vagy túl kicsire méretezi.

**Megoldás.** Az asztali alkalmazásban válassza ki a mértékegységet az importáláskor megjelenő **Length unit** kérdésben. Szkript vagy MCP kliens úgy importálja újra a fájlt, hogy a `units` értékét `"mm"` vagy `"in"` értékre állítja. Szerszámtartó vagy befogókészülék esetén exportálja újra a fájlt megadott mértékegységgel. A CamCraft nem őrzi meg a választ: a fájl következő importálása, beleértve a csatolt fájl módosítását követő importálást is, újra rákérdez.

### `the file states two length units (<a> mm and <b> mm per unit)`

**Jelentése.** Egy STEP fájl egynél több hosszegységet deklarál, és ezek ellentmondanak egymásnak. A CamCraft inkább elutasítja a fájlt, mint hogy találgassa az alkatrész méretarányát.

**Megoldás.** Exportálja újra a STEP fájlt egyetlen hosszegységgel. Ha egy hüvelykben készült fájl 25.4-szer túl kicsiben vagy nagyban érkezik, akkor megadott mértékegység nélkül exportálták: ellenőrizze a méretet a modelloldalon, és exportálja újra milliméterben.

### Egy megmunkálási rácshálót a program elutasít vagy újrapróbál

A megmunkálási rácsháló az a felület, amelyet a belemetszés-ellenőrzések olvasnak. Ha a modelltől mért eltérése meghaladja a kért tűrést, a CamCraft egyszer újrapróbálja fele akkora húrtűréssel, minden elfogadási ellenőrzést megtartva, és a finomabb húrtűrést rögzíti a rácsháló jelentésében. A spline- és forgáslapokon az eltérést merőleges vetítéssel méri, és a korlát a mintapontok közötti felületre is kiterjed, nem csak a mintapontokra. Azt a rácshálót, amelynek korlátja még mindig meghaladja a tűrést, a CamCraft elutasítja, és a hibaüzenetben megnevezi. Exportáljon újra egy egyszerűbb lapokból álló modellt, vagy csak akkor fogadjon el lazább tűrést, ha az alkatrész megengedi.

### `Reduced fidelity: surfaces are approximated to within <tolerance>`

**Jelentése.** A STEP-modellt a szokásos felső határnál durvábban tesszellálta a program, hogy a háromszögkereten belül maradjon, és ezt a modell oldala jelzi.

**Megoldás.** Ha szigorúbb ellenőrzésekre van szüksége, növelje a modell oldalán a **STEP facet budget** értékét, és importáljon újra. Ahol egy lap elérte a finomítási kiértékelések felső határát, vagy egy görbült lapot nem lehetett megmérni, ott a nagyobb keret nem segít: exportálja újra a modellt, vagy importáljon STL-t.

### `<operation>: model '<model>' was imported at reduced fidelity (...) and this kind of operation cannot be verified against it; ...`

**Jelentése.** A művelet biztonsági ellenőrzéseihez az importáltnál finomabb modell szükséges, ezért a posztprocesszálás le van tiltva, ahelyett hogy elbírálás nélkül átmenne. Egy rokon változat vége: `imported too coarsely to verify; re-import with a larger STEP facet budget`. Két másik változat megnevezi az okot: `imported too coarsely to verify because a face hit the refinement evaluation cap` és `imported too coarsely to verify because a curved face could not be measured`. Az ok a modellel együtt megmarad a szerkesztések, a visszavonás és a projektfájl során is.

**Megoldás.** Tegye azt, amit az üzenet ír. Az általános változat esetén importálja újra a modellt nagyobb **STEP facet budget** értékkel, majd generáljon újra. A kiértékelési felső határ vagy egy meg nem mért görbült lap esetén a nagyobb keret nem segít: exportálja újra a modellt a CAD-programból, vagy importáljon STL-t, majd generáljon újra.

## Esztergálás

### `Facing needs a turning insert, '<tool>' is a <kind>`

**Jelentése.** Egy esztergálási művelet olyan szerszámot kapott, amely nem esztergálási váltólapka. Ugyanez a szöveg kezdődik a Profile Rough, a Profile Finish, a Chamfering, a Taper Turning és a Multi-Pass Turning esetében is.

**Megoldás.** Válasszon esztergálási váltólapkát a művelet Geometry lapján.

### `the part's axis of revolution is not the lathe spindle: ...`

**Jelentése.** Az alkatrész ferdén áll, vagy az orsó középvonalán kívül helyezkedik el, ezért a posztprocesszált program szerint esztergálva kúpot vagy excentert forgácsolna. Az üzenet megadja a dőlést és az eltolást.

**Megoldás.** Állítsa az alkatrész tengelyét a világ Z irányába, és helyezze át a nullponteltolást az orsóra, ahogyan az üzenet írja, majd generáljon újra.

### `a Plasma Profile operation cannot be posted through a lathe post` (a tapintó (Probe) műveletre is)

**Jelentése.** Az esztergaposztprocesszor a munkadarabot a szerszám fordulatszámával forgatja; a nem esztergálási művelet hibásan íródna ki. A `a <kind> operation would be posted on the work spindle` kezdetű üzenet ugyanez az elutasítás egy marási műveletre.

**Megoldás.** Posztprocesszálja a saját gépéhez tartozó posztprocesszorral, munkálja meg C-tengelyes hajtott szerszámmal, ahol a gép rendelkezik ilyennel, vagy tiltsa le a műveletet.

## Plazma

### `a plasma profile mounts a plasma torch, not a <kind> - its diameter is the kerf width`

**Jelentése.** A művelet szerszáma nem pisztoly.

**Megoldás.** Válasszon pisztoly típusú szerszámot; ennek átmérője a vágási rés szélessége.

### `<operation>: the plasma laws have no toolpath to judge - generate it first`

**Jelentése.** Egy plazmaműveletnek nincs szerszámpályája, ezért a vágási sorrend és a vágási rés ellenőrzéseinek nem volt mit elbírálniuk.

**Megoldás.** Jelölje ki a műveletet, kattintson a **Generate** gombra, majd posztprocesszáljon újra.

### `the 3D stock sim does not run for plasma`

**Jelentése.** Nem hiba: a jelentés azt közli, hogy a pisztolyt a plazmaszabályok (vágási sorrend, vágási rés keresztezése és hasonlók) bírálják el, nem pedig az előgyártmány 3D-s szimulációja.

**Megoldás.** Nincs teendő; ha a plazmaszabályok elutasítják a programot, a posztprocesszálás megnevezi a problémát.

## Probléma jelentése vagy funkció kérése

Nyissa meg a **Report an issue** elemet az állapotsávon, a **Debug info** mellett. Írjon be egy rövid címet, majd válassza a **Report a bug** vagy a **Request a feature** lehetőséget. A CamCraft egy előre kitöltött GitHub-hibajegyet nyit meg a böngészőben. A cím, a diagnosztikai adatok és a hiba vagy fejlesztés címke ki van töltve. Írja hozzá, mi történt, és milyen lépésekkel reprodukálható, majd küldje be a hibajegyet a GitHubon. A böngésző megnyitása nem küldi be Ön helyett.

Ugyanez a gomb képernyőképet kér a teljes alkalmazásablakról, és a vágólapra másolja. Illessze be a képet a GitHub-hibajegy leírásába. Az állapotsor megerősíti a másolást, vagy jelzi, hogy nem érkezett képernyőkép. A duplikálás elkerülésére először nézze át a nyitott hibajegyeket. Ha a CamCraft nem tudja visszaolvasni az ablak képét, az állapotsor ezt jelzi, és nem marad a másolás állapotában. A teljes szöveges jelentés megmarad.

## Az AI Chat kapcsolati beállításai

Nyissa meg az **AI Chat** panelt a **View > Panels** menüből. Válasszon egy **Provider** értéket és egy **Model** értéket. Az asztali változatok az Anthropic, az OpenAI (ChatGPT-modellek), a Gemini és az Ollama szolgáltatást támogatják. A panel minden helyi előbeállítása az Ollamát használja. A panelen nincs végpontmező. Más futtatókörnyezetekhez és külső ügynökökhöz lásd az [AI-útmutatót](../../automate/ai/). A felhős kulcsok először az `ANTHROPIC_API_KEY`, az `OPENAI_API_KEY` vagy a `GEMINI_API_KEY` változóból, majd az operációs rendszer kulcstárából származnak. A panel **Set API key...** elemével menthet kulcsot az operációs rendszer kulcstárába; a kulcsok nem kerülnek mentésre sem a projektben, sem a beállításokban.

Az **Offline only** beállítást (a **Settings > AI** alatt) a program a futtatások között is megjegyzi, és az csak az ezen a számítógépen lévő loopback végpontokat engedélyezi. Felhős szolgáltató használatához kapcsolja ki. A nem helyi, titkosítatlan HTTP-végpontot a program elutasítja. Ez csak rövid útmutatás a kapcsolathoz; a teljes beállítási lépéseket lásd az [AI-útmutatóban](../../automate/ai/).

## Még nem tárgyalt témák

A huzalos és a tömbös szikraforgácsolás elutasításai még nem szerepelnek ezen az oldalon. Ha olyan üzenettel találkozik, amely itt nincs, [jelentse](https://github.com/NeoTech/Camcraft/issues) a szöveggel és, ha teheti, a projektfájllal együtt.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Freference%2Ftroubleshooting.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Freference%2Ftroubleshooting.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
