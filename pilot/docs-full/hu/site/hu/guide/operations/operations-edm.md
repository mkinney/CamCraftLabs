+++
title = "Huzalos és süllyesztő szikraforgácsolás"
description = "A Wire Contour kontúrművelet, valamint a Sinker Burn és a Sinker Side Burn műveletek: a szükséges EDM-gép és feltételek, a beállításaik és alapértékeik, és a leggyakrabban előforduló elutasítások."
weight = 6
aliases = ["guide/operations-edm/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-edm.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a [műveletek](@/guide/operations/_index.md) menüszalag EDM-fajtáinak referenciája: a **Wire Contour**, a **Wire EDM** csoport egyetlen fajtája, valamint a **Sinker Burn** és a **Sinker Side Burn** (felirata **Side Burn**), a **Sinker EDM** csoport két fajtája. Magukról a lapokról és arról, hogy egy kattintás mit választ ki, lásd azt az oldalt; arról, hogy egy elutasítás általában mit jelent, lásd: [Egy elutasítás értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben értendők (inch mértékegységű dokumentumban inchben); az előtolások mm/min-ban. A huzalos fajták következnek elöl; a tömbös fajták a [Tömbszikra (Sinker EDM)](#sinker-edm) résztől követik őket.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

<a id="wire-edm-the-machine-the-wire-and-the-post"></a>

## Huzalszikra (Wire EDM): a gép, a huzal és a posztprocesszor

**Huzalszikra-forgácsoló gép.** A Wire Contour kontúrművelethez olyan felfogás kell, amelynek gépfájlja a `wire_edm` fajtát deklarálja. A könyvtár tartalmazza a **Sodick ALC400G** gépet; a mozgástartománya és a kúpszöghatára meg van adva. Egy példa kezdőkészletet is tartalmaz: három feltételt, vezetőmagasságokat és automatikus befűzést (lásd alább: **Feltételek**). A példákkal egy első Wire Contour generálható és posztolható. Ezek nem Sodick-adatok: forgácsolás előtt cserélje le őket. Más géphez adjon meg egy fájlt a gép saját adataival (a kulcsok itt találhatók: [Géptípusok](@/guide/check-and-post/machines.md)). A **Wire EDM** menüszalagcsoport csak akkor jelenik meg, ha ilyen gép van felszerelve. Bármely más gépen a program elutasítja a műveletet ("a Wire Contour operation is wire EDM work; the setup's machine is a ... - mount a wire EDM first" – a Wire Contour kontúrművelet huzalszikra-munka; előbb szereljen fel huzalszikra-gépet), a huzalszikra-gép pedig más fajtát nem fogad ("... - a wire EDM cuts only wire EDM operations (a Wire Contour)" – a huzalszikra-gép csak huzalszikra-műveleteket forgácsol).

**Nincs könyvtári szerszám.** A huzal nem a szerszámkönyvtár szerszáma: az átmérője és a szikrarés a gép EDM-**feltételéből** származik, ez mindkettő egyetlen forrása. A szerszámot megnevező műveletet a program elutasítja ("a Wire Contour operation mounts no library tool - the wire is the machine's EDM condition; leave the tool empty (it names '...')" – a Wire Contour kontúrművelet nem szerel fel könyvtári szerszámot, a huzal a gép EDM-feltétele; hagyja üresen a szerszámot).

**Feltételek.** A gépfájl a feltételeit a `edm.conditions` alatt sorolja fel, mindegyiket egy `id` azonosítóval, huzalos fogáshoz pedig egy `gap` (oldalanként) és egy `wire_diameter` értékkel, a gép kézikönyvéből átvéve. A CamCraft csak ezt a két számot olvassa; a teljesítmény és az öblítés a vezérlőnél marad, amely a feltétel azonosítója alapján választja ki őket.

A **Sodick ALC400G** fájl három példafeltételt tartalmaz 0.25 mm-es huzalhoz: `C110` (nagyoló, rés 0.04 mm), `C120` (utánvágó, rés 0.02 mm) és `C130` (simító, rés 0.01 mm). Mindegyikhez az "EXAMPLE - not a Sodick figure" (PÉLDA – nem Sodick-adat) megjegyzés tartozik. A fájl példa vezetőmagasságokat (`edm.lower_guide_z` 0, `edm.upper_guide_z` 130 mm) és `edm.awt: true` beállítást is megad, ezért a Sodick posztprocesszor T91 / T90 kódot ír. A példák lecseréléséhez:

1. Másolja le a `sodick-alc400g.mch` fájlt, és adjon a másolatnak saját modellnevet.
2. Az `edm.conditions` alatt írjon egy sort a vezérlő táblázatának minden feltételéhez: a C-számát `id` értékként, az oldalankénti szikrarését `gap` értékként, a huzalát pedig `wire_diameter` értékként.
3. Törölje azokat a példasorokat, amelyek az Ön táblázatában nem szerepelnek.
4. Állítsa a `edm.lower_guide_z` és a `edm.upper_guide_z` értékét a saját vezetőmagasságaira. Ha a gépén nincs automatikus befűző, állítsa a `edm.awt` értékét `false` értékre.
5. Szerelje fel a másolatot a felfogásra. Az eltávolított példaazonosítót megnevező műveletet a program a nevet megadva utasítja el.

**Posztolás és ellenőrzések.** A beépített **Generic ISO Wire EDM** és **Sodick Wire EDM (Mark 21)** posztprocesszorok szolgálják ki a huzalos gépeket. Egy felhasználói `.cps` posztprocesszor deklarálhatja a `wireEdm = true` beállítást; a manifesztjét és a géptámogatását posztolás előtt ellenőrzi a program. Lásd: [Posztolás](@/guide/check-and-post/posting.md). A gép EDM-kódjainak és feltételeinek a valódi vezérlő kézikönyvéből kell származniuk. A program ellenőrzi a huzal vágórését, a profilt, a befűzési pontot, a leválasztási tervet és a gép megadott határértékeit. A Simulate huzalos munkánál nem távolít el anyagot az előgyártmányból: azt a huzalos ellenőrzések bírálják el.

A Sodick posztprocesszor csak függőleges, 2 tengelyes fogásokat támogat. A kúpot, a 4 tengelyes profilokat, a nem támogatott szögszavas mozgásokat és a vezérlőoldali G41/G42 H-regiszteres eltolásokat a művelet nevét megadva utasítja el. A CamCraft az általa generált huzalközép-pályát ellenőrzi, nem a vezérlőn külön kiválasztott eltolást. Az azonos pályán végzett utánvágási eltolások nem támogatottak. Ha a huzalos gép a gépszerkesztőben megadja a **Tank** (bemerített vagy nem bemerített) és a **Flushing** (nagy vagy kicsi) értékét, a Sodick posztprocesszor minden befűzés után, a feltételszó elé T94 / T89 és T84 / T85 kódot ír; ha nincsenek megadva, nem kerülnek a programba, és a vezérlőn kell beállítani őket. A tartály feltöltésének, leeresztésének, az öblítőszivattyúnak és a huzalhajtásnak a szavait soha nem írja ki. A Sodick-kimenet valódi vezérlőn továbbra sincs igazolva.

<a id="wire-contour"></a>

## Huzalkontúr

<!-- catalog:examples:start -->
**Példák**

Még nincs katalóguspélda.
<!-- catalog:examples:end -->

{{ <icon name="op-wire-contour" /> }} ![A huzal mozgásának felülnézete egy indítófurattól egy vágólapprofil körül.](../../../operation-paths.svg#WireContour)

**Mire való:** egy profil átvágására a munkadarabon, függőleges vagy kúposan döntött huzallal. A **vágólap** a nyílást tartja meg (a huzal a profilon belül fut, és a hulladékdarab kiesik); a **bélyeg** az alkatrészt tartja meg (a huzal a profilon kívül fut). A fogás egy indítófuratnál kezdődik, egyenesen rávezet a pályára, az óramutató járásával ellentétesen egyszer körbejárja a profilt, majd ugyanazon az úton vezet ki, amelyen jött.

**Picks:** az egyetlen kivágandó zárt profil, a Geometry fülön. Kijelölés nélkül a modell átmenő sziluettjét vágja ki, amelynek ekkor egyetlen körvonalnak kell lennie. A nyitott leválasztás egy olyan nyitott szakaszt használ, amely mindkét végén eléri az előgyártmány szélét, valamint a **Left** vagy a **Right** oldalt. A **Run-out clearance** adja meg, hogy a befűzési pont és a kifutás mennyire nyúlik túl az előgyártmányon.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Oldal | Matrica – a huzal a profilon belül fut; vagy bélyeg – a huzal a profilon kívül fut |
| Geometry | Kezdőfurat megadva | ki |
| Geometry | Kezdőfurat X / Kezdőfurat Y | 0 / 0 az első bejelöléskor |
| Geometry | Éles belső sarkok a huzalsugárral | alapértelmezés szerint kikapcsolva |
| Geometry | Kúpszög | 0 fok (függőleges) |
| Geometry | 4 tengelyes (felső és alsó profil) | ki |
| Magasságok | A munkadarab teteje | a modell teteje |
| Magasságok | A munkadarab alja | a modell alja |
| Fogások | Állapot | (nincs kiválasztva) |

Nincs Ráállás / Leállás fül, és Előtolás fül sincs: a ráállás a kezdőfurattól induló egyenes, a vágási sebességet pedig a vezérlő generátora állítja be a kondíció alapján.

**Kerf.** A pálya a huzal középvonala: a profiltól huzalsugár + szikraköz távolságra halad, az Ön által megadott oldalon. Az oldalt a program soha nem a geometriából találja ki. A generált pálya megjegyzései megadják az oldalt, az eltolást és annak két tagját, a vágási rés szélességét (az eltolás kétszeresét) és a kezdőfuratot.

**Compensation.** A Wire Contour művelet rendelkezik korrekciós móddal: számítógép, vezérlő vagy kopás. Számítógépes korrekciónál a posztprocesszor a huzalközéppont pályáját írja ki. Vezérlőoldali korrekciónál az ezt támogató posztprocesszor (a Sodick LN2W posztprocesszor) az alkatrész kontúrját írja ki, és a huzaleltolást a vezérlő alkalmazza G41 / G42 alatt. A huzalra vonatkozó szabályok minden módban továbbra is a huzalközéppont pályáját vizsgálják. Az a posztprocesszor, amely nem tudja kiírni a vezérlőoldali eltolást, elutasítja azt, és az üzenetben megnevezi.

**Guide reach.** Az az alkatrész, amelynek az origója az alkatrész alján van, akkor posztprocesszálható, ha az alsó huzalvezető Z0-n áll. A huzalvezető elérésének ellenőrzése a lebegőpontos kerekítési hibát nem tekinti hézagnak, és üzenetei soha nem írnak ki "-0.000" értéket.

**Start hole.** Írja be az X és Y értékét; a nézetablakban nem lehet kijelölni. Matricánál ez egy furat a kieső magban, a profilon belül; bélyegnél egy furat vagy az előgyártmány éle a profilon kívül. Mindkét esetben a vágási rés eltolásánál messzebb kell lennie a profiltól.

**Heights.** Egy menet a munkadarabon keresztül. A profilt a tetején olvassa be a program, a pályát pedig az alsó síkon programozza; az aljának a teteje alatt kell lennie.

**Condition.** A Condition lista a felszerelt gépnél megadott kondíciókat kínálja fel. Az a kondíció, amelyet a gép már nem ad meg, "... (not stated by the machine)" jelöléssel látható marad, amíg másikat nem választ.

**Passes and release.** A **Add skim** egy menetet ad hozzá a nagyoló fogás után. Válassza ki minden simítómenet kondícióját, fordított irány jelzőjét és listabeli sorrendjét. A sorrendet a mozgató és eltávolító gombokkal módosíthatja. A simítómenetek nem kombinálhatók kúppal, 4 tengelyes megmunkálással, tartófülekkel vagy kiégetéssel. A **Freed piece captured** azt adja meg, hogy a kiszabaduló darabot felfogó, mágnes vagy a gép saját rögzítése fogja meg. Ennek alternatívájaként a **Hold with tabs** használatához meg kell adni a darabszámot, a szélességet, a profilon lévő helyeket és a **Tab cut-off condition** értékét. A **Burn out the pocket (no core)** eltolt gyűrűkkel távolítja el a belső anyagot; a **Wall clearance** értékének legalább akkorának kell lennie, mint a vágási rés eltolása. A hiányos leválasztási tervet a program elutasítja.

**Closing overlap** (zárt profilok): a leállás előtt a fogást a megadott hosszal a varraton túl viszi, így a kezdőpontnál nem marad nyom. A simítómenet ugyanezt az átfedést kapja. A program elutasítja tartófülekkel, nyitott szakaszon és negatív hossz esetén. Nyitott szakasznál a **Centre** oldal a szakasz vonala mentén rést vág: a vágási rés mindkét oldalból kiéget, és egyik oldal sem marad meg megtartandó oldalként. A simítómenetek nyitott szakaszon is működnek. Minden simítómenet a szakasz kezdő végén, az anyagon kívülről lép be újra. A nyitott szakaszon megadott fordított simítómenetet a program elutasítja, és az üzenetben megnevezi.

**Taper.** A pozitív **Taper angle** a felső síktól lefelé szélesíti a profilt; a negatív szűkíti. A gépnél meg kell adni a legnagyobb kúpot. A nullától eltérő kúp beállítását az Apply elutasítja, ha a `edm.max_taper_deg` hiányzik, ha a szög meghaladja azt, vagy ha egy U/V gépnek nincsenek huzalvezető síkjai. Az U/V gépek a huzalvezető-geometriájukat használják. A szögcímet használó vezérlőknél ehelyett a `edm.taper_angle` beállításban kifejezetten meg kell adni a pozitív szög irányát és a sarokszabályt, továbbá a kúpkódokat. A CamCraft a `mitre` és a `cone` sarokszabályt modellezi. A sarokba ütköző kúpos ráállást a program elutasítja; helyezze át a kezdőfuratot. A szögcímet használó vezérlő nem tud eltérő felső és alsó profilt vágni.

**4-axis profiles.** Jelöljön ki egy felső profilt a felső síkon és egy alsó profilt az alsó síkon. Válasszon ívhossz szerinti vagy **By sync points** párosítást, és állítsa be a **Twist tolerance** értékét. A szinkronpárokat beírhatja, vagy összegyűjtheti a **Pick sync points in the viewport** paranccsal: kattintson a felső profil egy csúcspontjára, majd az alsó profil egy csúcspontjára. A **Apply** menti a párokat. Legyező alakú elrendezésben az egyik végpont állhat, míg a másik végighalad egy szakaszon. A program elutasítja a keresztezett sorrendű párokat, az azonos alkotókat és az egyik végpontnál a nem egyértelmű teljes fordulatot. A különálló nyitott szakaszokat a program nem fűzi össze profillá; jelöljön ki egy lapot vagy egy zárt élláncot.

Ahol a két profil egymáshoz képest elfordul, az egyenes huzal nem tud a közöttük lévő felületben feküdni: legfeljebb a csavarodási tűrés mértékéig eltér tőle. A **Stand off** adja meg, hol. A **Only where the surface twists** (az alapértelmezés) minden egyenes szakaszt méretre vág, és a huzalt csak a csavarodásnál tartja el. A **The same all round** minden szakaszt annyira tart el, amennyire a legrosszabb szakasznak szüksége van. A tűrésnél nagyobb eltérést igénylő csavarodást a program azon a helyen utasítja el, ahol előfordul.

**Verify tolerance.** A posztprocesszálás előtti ellenőrzés a modell háromszöglapjait olvassa. A loft eljárással készült modell háromszöglapjai legfeljebb annyival nyúlnak túl a valódi felületén, amekkora húrtűréssel a modellt felosztották, ezért egy helyes 4 tengelyes fogás néhány mikronos belemetszésnek látszhat. Ezt a tűrést a fogás **Verify tolerance** értékeként adja meg: az ellenőrzés ekkor pontosan ennyivel, és nem többel engedi be a vágási rést a háromszöglapokba, a jelentés pedig megadja a legmélyebb átengedett értéket. 0 (az alapértelmezés) esetén a háromszöglapokat változatlanul ellenőrzi. A belemetszést a program mindig elutasítja, és bármely magasságban megadja a legmélyebb értéket, így láthatja, hogy a modell tűrése magyarázza-e. Az értéknek kisebbnek kell lennie a vágási rés eltolásánál, és legfeljebb 0.25 mm lehet.

A **Taper angle** értékkel megadott fogást a program az importáló saját húrpontossági garanciája, 0.005 mm szerint bírálja el. A csökkentett pontossággal importált modell soha nem bővíti ezt a tűrést: a durva modell szigorúbbá teszi az ellenőrzést, nem lazábbá. Azt a modellt, amelynek pontosságát a CamCraft nem ismeri (olyan projekt, amelyet azelőtt mentettek, hogy a CamCraft rögzítette volna a rácsháló pontosságát), a program a modellt megnevező szöveggel utasítja el; importálja újra, hogy az ellenőrzés ismert pontossággal dolgozhasson.

**Inside corners.** A **Geometry** fülön a **Sharp inside corners at the wire radius** alapértelmezés szerint ki van kapcsolva: a program elutasítja azt a sarkot, hornyot vagy szűkületet, amelyet a vágási rés nem tud elérni. Csak akkor kapcsolja be, ha a huzal saját sarokrádiusza elfogadható. A pálya az éles belső sarokban is megtartja a huzalsugár + szikraköz távolságot, és a megjegyzései megadják a legrosszabb megmaradó anyagot és annak helyét. Például egy 0.25 mm-es huzal 0.02 mm-es szikraközzel 0.145 mm-es sarokrádiuszt hagy. Ez az engedmény a 60 fokos vagy nagyobb éles sarkokat engedi meg; tetszőlegesen keskeny hornyokat vagy hegyesszögű sarkokat nem enged meg. Az "even with sharp inside corners stated" szövegű elutasítás azt jelenti, hogy a maradék meghaladja a huzalsugár + szikraköz értékét. Nyissa a sarkot legalább 60 fokosra, kerekítse le a modellben, vagy válasszon vékonyabb huzalhoz tartozó kondíciót.

A megjegyzés a keskeny bevágásokat is megnevezi: a (huzalsugár + szikraköz) kétszeresénél keskenyebb sekély bevágás vagy horony megmunkálatlan marad, és a megjegyzés ezt a szélességet megadva jelzi. Simítómenetek esetén a megjegyzés azt adja meg, amit az utolsó menet hagy, mert egyetlen menet sem halad közelebb a profilhoz, mint az utolsó; a végén az "(after the last pass, skim N)" szöveg áll, és ez a megjegyzés a nagyoló menet megjegyzése helyébe lép.

<a id="agie-wire-edm-agievision"></a>

## Agie huzalszikra (AgieVision)

Szerelje fel az **AGIECUT Classic 2S (template)** gépet, és konfigurálja a telepített gépnek megfelelően. A gép **EDM** beállításaiban adja hozzá a `AGIE_QN2` nagyoló kondíciót hidegalakító szerszámacélhoz (anyag: 0001) és 0.25 mm-es Berco Cut huzalhoz. Állítsa az előnézeti szikraközt 0.005 mm-re. Használjon a 350 × 250 mm-es XY tartományon belüli téglatest alakú előgyártmányt úgy, hogy az első, elforgatás nélküli munkadarab-origó az előgyártmány tetején legyen. Az előnézeti szikraköz helyezi el a huzalt a CamCraftban. A vezérlő a saját technológiájával végzi a névleges kontúr eltolását.

Generáljon egy függőleges **Wire Contour** műveletet, és a **Post** ablakban válassza az **Agie huzalszikra (AgieVision)** posztprocesszort. Válassza a **One program** lehetőséget és egy új munkakönyvtárat. A **Separation cut length (mm)** értékét zárt fogásoknál állítsa 1.0-ra, nyitott leválasztásnál 0-ra. A munka nulla erodálási lépéssel nyílik meg. Az ISO, SBR és SBL fájlokat tartsa együtt. Ellenőrizze a ténylegesen érvényes minőséget, és rendelje hozzá a vezérlőn a megfelelő TECCUT technológiát. Vágás előtt ellenőrizze a tényleges bázispontot, a mozgástartományt és az eltolásokat a FORMALCHECK és a GRAFICHECK segítségével. Zárt fogásoknál ellenőrizze a leválasztást és minden kiszabaduló darab megtámasztását.

### QN2 előgyártmány-vastagság és eltolások

Modellezett bélyeghez a QN2 az alábbi mért előgyártmány-vastagságokat fogadja el. A matrica, az egyenes leválasztás, a két bélyegből álló csoport és a DXF íves bélyeg mindegyike 20 mm-es előgyártmányt igényel. A táblázatban szereplő méretek milliméterben értendők.

| Előgyártmány vastagsága | Nagyolás | Utánvágás 1 | Utánvágás 2 | Utánvágás 3 |
|---:|---:|---:|---:|---:|
| 15 | 0.245 | 0.155 | 0.140 | 0.134 |
| 20 | 0.245 | 0.155 | 0.140 | 0.134 |
| 40 | 0.260 | 0.170 | 0.140 | 0.130 |
| 80 | 0.266 | 0.176 | 0.143 | 0.133 |

A CamCraft a sarkok ellenőrzéséhez a kiválasztott vastagsághoz mért nagyoló eltolást használja. Az egyenes lapon szükséges hely magában foglalja a huzalsugarat, és ezeknél a vastagságoknál felfelé kerekítve 0.4 mm. Az éles külső sarkokhoz több helyre lehet szükség. A posztprocesszor elutasítja a táblázatban nem szereplő vastagságokat.

### Modellezett bélyeg belső sarkokkal

Használjon egyetlen zárt, függőleges testet, amelynek sík végei az előgyártmány síkjaiban vannak. Jelölje ki a teljes bélyeget, és a **Side** beállítást állítsa **Punch** értékre. Erősítse meg a **Freed piece captured** beállítást. A teljes, 2 mm-es befűzőfuratot az előgyártmányon belül, a hulladékrészben helyezze el. A merőleges bevezetéshez a furattól legalább 3 mm, a belépési pont mindkét oldalán pedig legalább 3 mm egyenes lap szükséges.

Egy befelé nyúló bemetszés megfelelhet, ha a nagyoló eltolás minden névleges sarkot 0.002 mm-en belül elér. A CamCraft azt is ellenőrzi, hogy minden szakaszon elférnek-e a sarokillesztések, és hogy a végigsöpört huzal nem ér-e a nem szomszédos lapokhoz. Elutasítja a túl szűk bemetszést, illetve azt a bélyeget, amelyhez nincs akadálytalan bevezetés egy külső lap felől.

### Domború átmenő nyílás

A **Geometry** lapon jelölje ki egy függőleges, 20 mm-es lemezben lévő domború átmenő nyílás teljes felső peremét, és a **Side** beállítást állítsa **Die** értékre. Erősítse meg a **Freed piece captured** beállítást, ha a felfogás megtartja a kieső magot. A CamCraft a kijelölt peremet összeveti a teljes magasságú nyílással, és elutasítja a nem átmenő nyílás fenekét, a hiányos peremet, illetve a lemez külső élét.

A teljes, 2 mm-es befűzőfuratot a nyíláson belül helyezze el. A bevezetésnek a nyílás belseje felől kell elérnie egy egyenes falat, és nem érhet a többi falhoz. A CamCraft a 0.245 mm-es nagyoló eltolással ellenőrzi a megmaradó lemezt és a sarkok elérését. A szögletes sarok nem felel meg az elérés ellenőrzésén. A munka megadja a matricaoldalt, így a vezérlő a nyílás belseje felé végzi az eltolást.

### Egyenes nyitott levágás

A **Geometry** lapon jelölje ki a teljes magasságú, megmaradó test egyik egyenes, X-szel vagy Y-nal párhuzamos élét, amely a 20 mm-es előgyártmány szemközti lapjaiig ér. Válassza a **Left** vagy a **Right** értéket úgy, hogy a vágási rés a hulladékoldalra kerüljön, és törölje a **Start hole stated** jelölését. A **Run-out clearance** értéke legfeljebb 3.6 mm legyen.

A **Passes** lapon erősítse meg a **Both pieces clamped through all passes** és a **Stock centered in installed XY travel** beállítást. A posztprocesszor a fogást mindkét végén 4 mm-rel az anyagon kívülre hosszabbítja meg, és a külön belépési és kilépési pontot 3 mm-rel a hulladékoldal felé helyezi. A nagyoló eltolással és a huzalsugárral ellenőrzi az előgyártmány sarkait és a mozgástartományt. A felfogás rögzíti a választott oldalt és a két, anyagon kívüli végpontot, nulla leválasztással.

### Két bélyeg egy munkában

Használjon két **Wire Contour** műveletet ugyanazon a 20 mm-es előgyártmányon és felfogásban. Mindkét művelethez más-más teljes bélyeget jelöljön ki. Ugyanazt a huzalt és QN2 feltételt használja. Mindkét bélyegnél adja meg a befűzőfuratot, és erősítse meg a darab megfogását. A vágási területek között egyértelmű hézagnak kell lennie X vagy Y mentén. Mindegyik terület magában foglalja a bélyeget, annak furatát és bevezetését, a legtávolabbi nagyolási sarkot és a huzalsugarat. A CamCraft a teljes munkát elutasítja, ha a területek egyik tengely mentén sem választhatók szét.

Legfeljebb hét nagybetűből vagy számjegyből álló, betűvel kezdődő munkanevet használjon. A munka két ISO-objektumot, egy SBR és egy SBL fájlt tartalmaz. Rendelje hozzá a technológiát, és a vezérlőn mindegyik „work” esetében ellenőrizze a leválasztási sorrendet.

### DXF kör vagy versenypálya alakú bélyeg

Importáljon egy DXF fájlt, helyezze az előgyártmány tetejére, és a **Geometry** lapon jelöljön ki egy zárt láncot egy megfogott, függőleges **Punch** számára. Használjon 20 mm-es előgyártmányt és QN2 feltételt. A körnél 6 és 15 mm közötti sugár, valamint vízszintes vagy függőleges, sugárirányú bevezetés szükséges. A versenypálya alakhoz két egyenlő, érintőleges félkör és két, X-szel vagy Y-nal párhuzamos egyenes oldal szükséges, mindegyik legalább 6 mm hosszú. A furatot a profiltól legalább 3 mm-re helyezze el, és a versenypálya alakba egy egyenes oldalon át lépjen be úgy, hogy a belépési pont mindkét oldalán legalább 3 mm egyenes fal legyen.

A posztprocesszor megköveteli, hogy a középpontok, a sugarak és a végpontok az öt tizedesjegyű ISO-rácson legyenek. Ellenőrzi, hogy a nagyoló fogás elkerüli-e a műszaki rajz többi részét, és az előgyártmányon belül marad-e. Az előnézet az ívek köré rajzolt sokszöget használ. Az AgieVision ISO-objektum névleges, az óramutató járásával ellentétes `G03` íveket ír, inkrementális `I` és `J` középpontokkal.

### CCB035 kérése egy bélyeghez

Egy 20 mm-es acélból, Berco Cut 0.25 mm-es huzallal készülő, egyetlen zárt sokszög alakú bélyeghez adja hozzá a `AGIE_BERCO_RA035` nagyoló feltételt ugyanazzal a 0.005 mm-es előnézeti szikraközzel, és válassza ki a **Passes** lapon. A munka a **CCB035** jelű minőséget kéri Ra 0.35 µm, Te 1.50 µm, Tkm 1.00 µm értékekkel és bekapcsolt sebesség opcióval. Nulla eróziós lépéssel nyílik meg. Ezzel a feltétellel a program elutasítja a többi vastagságot, a matricanyílásokat, a nyitott levágásokat, a bélyegcsoportokat és a DXF íves bélyegeket.

A technológia hozzárendelése előtt ellenőrizze, hogy a TECCUT a `TYPE:VS` értéket mutatja-e, és előre a `estbca25nsn060b035020` elemet választja-e ki. Ellenőrizze sorrendben az öt eltolást: 0.234, 0.189, 0.154, 0.139 és 0.129 mm. A CamCraft az első eltolást használja a nagyolás biztonsági távolságának ellenőrzéséhez. Álljon meg, ha a technológia vagy az eltolások eltérnek. A Ra 0.35 µm kért felületminőség.

### Cobra Cut D 0.25 mm kérése egyetlen 40 mm-es bélyeghez

Egy 40 mm-es acélból, Cobra Cut D 0.25 mm-es huzallal készülő, egyetlen zárt sokszög alakú bélyeghez adja hozzá a `AGIE_COBRA_RA030` (minőség: **CCD030**, Ra 0.30 µm, 4 fogás) vagy a `AGIE_COBRA_RA070` (minőség: **CCD070**, Ra 0.70 µm, 3 fogás) nagyoló feltételt ugyanazzal a 0.005 mm-es előnézeti szikraközzel. A darab és a „work” egyaránt a Cobra huzalt állítja be. Ellenőrizze sorrendben az eltolásokat: 0.250, 0.170, 0.145 és 0.135 mm a CCD030 esetén; 0.245, 0.165 és 0.140 mm a CCD070 esetén. Ezekkel a feltételekkel a program elutasítja a többi vastagságot, a matricanyílásokat, a nyitott levágásokat, a bélyegcsoportokat és a DXF íves bélyegeket.

### Classic Cut 2S névleges ellenőrzés

A **Setup → Post → Agie nominal inspection** paranccsal hozzon létre ellenőrző felfogást egyetlen zárt DXF nyílásból. Használjon 10 mm-es referencia-előgyártmányt, a tetején a munkadarab Z nullapontjával, valamint 0.25 mm-es huzalszerszámot. Adja meg egy 3 mm-es befűzőfurat középpontját; a furatnak teljesen el kell férnie a nyíláson belül. Jelölje ki a mentett műveletet, és használja az **Export Agie inspection setup** parancsot.

Az AgieVision export a névleges geometriát és nulla megmunkálási lépést tartalmaz. Használja a geometria ellenőrzésére a vezérlőn. A CLI- és MCP-parancsokat, valamint a vezérlő ellenőrző üzeneteit lásd: [ellenőrző export menete](@/guide/automate/mcp.md#agie-nominal-inspection).

## A Wire Contour (huzalkontúr) elutasításai

Az **Apply** gomb megnyomásakor vagy létrehozáskor, a feltétellel kapcsolatban:

- "a Wire Contour needs a wire EDM machine mounted on its setup - the machine's EDM conditions state the wire diameter and the spark gap" (a huzalkontúrhoz a felfogásán huzalos szikraforgácsoló gép szükséges; a huzalátmérőt és a szikraközt a gép EDM-feltételei adják meg);
- "a Wire Contour names no EDM condition - choose one of machine ...'s conditions (it states ...)" (a huzalkontúr nem nevez meg EDM-feltételt) - válasszon egyet a Passes lapon; az "it states none - add edm.conditions to the machine file" azt jelenti, hogy a gépfájl egyetlen feltételt sem sorol fel;
- "machine ... states no EDM condition \"...\" (it states ...)" - az azonosító nincs benne a gépfájlban;
- "machine ...: EDM condition \"...\" states no gap" (vagy "no wire_diameter") - adja hozzá a hiányzó számot az adott feltételhez.

A **Generate** gomb megnyomásakor, a geometriával és a kezdőfurattal kapcsolatban (mindegyik így kezdődik: "wire contour:", azaz huzalkontúr):

- "no profile to cut" (nincs profil, amelyen fogást lehetne venni);
- Nyitott profil Die vagy Punch oldallal: támogatott nyitott fogáshoz használja a Left vagy a Right értéket. Több zárt profilhoz külön műveletek és kezdőpontok szükségesek.
- "the profile crosses itself - a wire path cannot cross its own kerf" (a profil önmagát metszi; a huzalpálya nem keresztezheti a saját vágási rését);
- Terület nélküli profil, vagy a vágási rés által megengedettnél szűkebb beszűkülés, horony vagy belső sarok: javítsa a profilt, vagy használjon vékonyabb huzalhoz tartozó feltételt.
- "no start hole is stated - a closed profile is cut from a threading point (...); the wire cannot be threaded through solid material" (nincs megadva kezdőfurat; a zárt profil fogása befűzési pontból indul, a huzal nem fűzhető át tömör anyagon) - jelölje be a **Start hole stated** négyzetet, és adja meg az X és Y értéket;
- A kezdőfurat a pályán vagy annak vágásirés-eltolásán belül van: helyezze a furatot távolabb a profiltól. Matricánál a huzalt a kieső magon belül, bélyegnél a megtartott alkatrészen kívül kell befűzni.
- "the workpiece's bottom (...) does not stand below its top (...)" (a munkadarab alja nincs a teteje alatt).

Ha egy üzenet megnevez egy helyet, rákattintva a nézet ráközelít arra. A többi üzenetről lásd: [Hibaelhárítás](@/guide/reference/troubleshooting.md).

<a id="sinker-edm"></a>

## Tömbszikra-forgácsoló

A tömbös (süllyesztő) szikraforgácsoló gép úgy égeti ki a formaüreget, hogy egy formázott elektródát Z mentén lefelé tol a munkadarabba; az elektróda homlokfelülete a szikraközzel nagyobb méretben másolódik át az alkatrészbe. A CamCraft kétféle süllyesztő műveletet tartalmaz: a **Sinker Burn** egy mélységig tartó bemerülés (a fenéken választható keringéssel), a **Sinker Side Burn** pedig ugyanez a bemerülés, amelyet egyetlen oldalirányú mozgás követ, és ez az egyik falat kijjebb tolja.

**Tömbös szikraforgácsoló gép.** Mindkét művelettípushoz olyan felfogás szükséges, amelynek gépfájlja a `sinker_edm` típust deklarálja, és ennek a fájlnak Z tengelyt kell megadnia ("Z axis: required for a sinker EDM machine"). A program nem tartalmaz tömbös szikraforgácsoló gépfájlt. A **Sinker EDM** menüszalagcsoport csak akkor jelenik meg, ha ilyen gép van felszerelve. Bármely más gépen a program elutasítja a műveletet ("a Sinker Burn operation is sinker EDM work; the setup's machine is a ... - mount a sinker EDM first"), a tömbös szikraforgácsoló gép pedig nem fogad marás, esztergálás, plazmavágás vagy huzalos megmunkálás jellegű munkát.

**Az elektróda könyvtári szerszám.** A huzaltól eltérően az elektróda egy **Sinker electrode** fajtájú szerszám a szerszámkönyvtárban. Homlokfelülete lehet téglalap alakú, éles sarkú hasáb vagy Z mentén kihúzott zárt körvonal. A `electrode_from_faces` MCP-parancs az üreg felületeiből származtat elektródát, beleértve a lekerekített zsebeket, az L alakokat és az elforgatott téglalapokat. A `list_features` segítségével azonosítsa a vízszintes feneket és az összes sík, függőleges falat. Adja meg ezeket a kijelöléseket, egy `undersize` értéket vagy egy gépi `condition` azonosítót (a kettőt együtt nem), a szerszámtartó `stub` értékét és a `pickup` eltolást. Egy opcionális `orbit` sugár szintén csökkenti az elektróda körvonalát. A beégetés ellenőrzése a feltétel szikraközét alkalmazza a származtatott felületre. A szerszám oldalán:

| Szerszámmező | Jelentés |
|---|---|
| Elektróda X mérete | a beégető homlokfelület mérete X mentén |
| Elektróda Y mérete | a beégető homlokfelület mérete Y mentén |
| Élhossz | az elektróda hossza a szerszámtartó alatt: az a legnagyobb mélység, ameddig úgy égethet, hogy a szerszámtartó nem merül be |
| Szárhossz | a felvételi eltolás, az elektróda felső lapjától felfelé addig a felvételi pontig, amelytől a vezérlő méri |

Testelektróda esetén X és Y a körvonal befoglaló méretei. A projekt és a szerszámkönyvtár megőrzi ezt a körvonalat; ha a méretet hozzá illő körvonal nélkül módosítják, a program elutasítja. A szerszám előnézete téglalap alakú marad, ezért nem mutatja a test tényleges keresztmetszetét.

Az elektróda nem forgat orsót, ezért a fordulatszáma 0, és nincs sarokrádiusza. A program elutasítja a szerszámot, ha az mást állít:

- "a sinker electrode turns no spindle - its rpm must be 0 (it states ...)" (a süllyesztő elektróda nem forgat orsót);
- "a sinker electrode states its Y size in its width (it states ...); its diameter is the X size" (a süllyesztő elektróda az Y méretét a szélességében adja meg; az átmérője az X méret);
- "a sinker electrode's face is sharp-cornered - a corner radius of ... is not modelled" (a süllyesztő elektróda homlokfelülete éles sarkú; a sarokrádiuszt a program nem modellezi).

Süllyesztő művelet csak süllyesztő elektródát fog be, és más fajtájú művelet nem fog be ilyet: "No sinker electrode in ...'s tools - a Sinker Burn operation cuts with one; add it to the tool library" (a szerszámok között nincs süllyesztő elektróda, pedig a Sinker Burn művelet ilyennel dolgozik; vegye fel a szerszámkönyvtárba), vagy "'...' is a ...; a Sinker Burn operation cuts with a sinker electrode" (a Sinker Burn művelet süllyesztő elektródával dolgozik).

**Feltételek.** A gépfájl a `edm.conditions` alatt sorolja fel a feltételeit, ugyanúgy, mint huzalos EDM esetén. A süllyesztő feltétel megad egy `gap` értéket (az oldalankénti szikraköz, 0 felett és legfeljebb 0.5 mm), és megadhat egy `undersize` értéket (az általa igényelt oldalankénti elektróda-alulméret, legfeljebb 1 mm, és nem kisebb a szikraköznél); `wire_diameter` értéket soha nem ad meg ("wire_diameter is a wire field; this is a sinker EDM machine"). A beégetés csak a szikraközt olvassa ki: az elektróda csúcsa ennyivel a beégetési fenék felett áll meg.

**Keringések.** A Sinker Burn keringést végezhet a fenéken. A gépfájl megadja, mely mintákat kínálja a vezérlője, a `edm.orbits` alatt (mindegyik egy `kind` - `circular`, `vector` vagy `planetary` - és a vezérlő saját `word` értéke hozzá), valamint a megengedett legnagyobb keringési sugarat: `edm.max_orbit_radius`. Egyiket sem feltételezi a program: az a gép, amely nem sorol fel keringést, nem fogad el egyet sem, és az sem, amely nem ad meg maximumot.

**Posztprocesszálás.** A "Sinker EDM (ISO)" posztprocesszor a süllyesztő EDM-gépet szolgálja ki, és csak ez teszi ezt: minden más posztprocesszor a "... does not serve ..., a sinker EDM machine" üzenettel leáll. A mozgásszavakat maga írja, és minden EDM-kódot a gépfájl `edm.codes` részéből vesz - a mértékegységszót (`metric` / `inch`), a `pickup` (`{tool}`), a `reference` (`{offset}`), a `condition` (`{id}`), a `depth` (`{z}`, opcionálisan `{f}`) és a `end` kódot. Ha a gép nem ad meg egy kódot, a posztprocesszor leáll, és megnevezi azt. Sinker Burn esetén egyenes mozgást, Sinker Side Burn esetén tengellyel párhuzamos oldalirányú előtolásokat ír. Az oldalirányú előtolásnál a Z értékének állandónak, az előtolási sebességnek pedig pozitívnak kell lennie. A gépnek biztosítania kell a `edm.codes.side` kódot a következőkkel: `{x}`, `{y}`, `{z}` és `{f}`. A program felbontásánál kisebb oldalirányú mozgást a program elutasítja. A gép `edm.conditions` listájában nem szereplő feltételt és a keringést a program elutasítja, és megnevezi őket. Valódi EDM-vezérlőn nem próbálták ki.

**Ellenőrzés.** A program ellenőrző ítélete minden mozgásnál az elektródának a szikraközzel megnövelt homlokfelületével vágja ki az előgyártmányt. A testelektróda a tényleges körvonalát használja; a téglalap alakú elektróda a befoglaló hasábját. Az előgyártmány nézete még nem rajzol süllyesztő elektródát, és ezt jelzi is: "the stock view has no sinker electrode atom yet - the program verdict (the column engine's box atom) judges the burn" (a beégetést az ellenőrző ítélet bírálja el).

## Sinker Burn

<!-- catalog:examples:start -->
**Példák**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-burn" /> }} ![Egy üregbe bemerülő, majd visszahúzódó elektróda oldalnézete.](../../../operation-paths.svg#SinkerBurn)

**Mire való:** az elektróda homlokfelületének alakját követő üreg beégetése, egyenesen lefelé Z mentén. Az elektróda gyorsjárattal a beégetési pont feletti megközelítési síkra áll, előtolással lemegy a beégetési mélységig (a csúcsa egy szikraközzel a beégetési fenék felett van), ott opcionálisan keringést végez, hogy oldalirányban bővítse az üreget, majd gyorsjárattal visszamegy. Akkor válassza, ha nem átmenő üreget, bordát vagy részletet kell készíteni, amelyet marószerszám nem ér el a marás során; egy művelet egy bemerülés egy pontban.

**Megadott pontok:** a beégetési pontot X és Y értékkel kell beírni; ez az elektróda homlokfelületének középpontja. A keringéshez opcionális **Orbit start stated** és **Orbit exit stated** sorok is tartoznak, beírt X és Y koordinátákkal. A Sinker Side Burn műveletnek **Side move start stated** és **Side move exit stated** sorai vannak. Ezek beírt pontok, nem a nézetablakban kijelöltek. A keringés nélküli egyenes bemerülés nem fogad kezdő- vagy kilépési pontot.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Beégetés helye X / Beégetés helye Y | 0 / 0 |
| Geometry | EDM-feltétel | (üres) - írja be a gép feltételének azonosítóját |
| Magasságok | Megközelítési sík | a műveletpiszkozat biztonsági síkja |
| Magasságok | Munkadarab teteje | a modell teteje |
| Magasságok | Üregfenék-bázis | a modell alja |
| Fogások | Mélység innen | Munkadarab teteje (mélység lefelé); vagy Üregfenék (távtartás felfelé); vagy Elektróda csúcsa (lefelé a megközelítéstől) |
| Fogások | Mélység | 5 mm |
| Fogások | Keringés | None (egyszerű bemerülés); vagy Circular, Vector, Planetary |
| Fogások | Keringési sugár | 0.1 mm, amikor először választanak mintát |
| Fogások | Vektorok (csak Vector esetén) | 4, 1 és 72 között |
| Fogások | Fordulatok (csak Planetary esetén) | 1, 1 és 20 között |
| Előtolások | Szervo-előtolás | 50 mm/min |

Nincs ráállás / leállás (Lead in / Lead out) fül: az elektróda egyenesen lefelé lép be.

**Mélység.** A mélységet a választott bázistól kell érteni: lefelé a munkadarab tetejétől, felfelé az üregfenék-bázistól (felette távtartás marad; 0 esetén pontosan odáig éget), vagy lefelé a megközelítési síktól. Bármelyiket választja, a beégetési fenék nem mehet túl az üregfenék-bázison vagy a modell legalsó pontján, és a munkadarab teteje alatt kell lennie.

**Keringés.** A körkörös keringés egyszer körbejár egy keringési sugarú kört a beégetési fenéken; a vektoros keringés a megadott számú, egyenletesen elosztott irány mentén kimegy és visszajön; a bolygó jellegű keringés a megadott számú fordulaton át spirálisan kifelé halad, majd végigmegy a körön. Mindegyik visszatér a középpontba a visszahúzás előtt. A mintának szerepelnie kell a gép listájában, a sugárnak pedig a gép maximumán belül kell lennie.

A generált pálya megjegyzései megadják a mélységet és a bázist, a beégetési fenék és a csúcs Z értékét, a szikraközt és az üregfenék-bázist, valamint a keringés mintáját, sugarát és a mozgások számát.

**Nagyoló és simító méretezés.** Az **Electrode pass** a Single electrode (egyetlen elektróda), a Rough (nagyoló, alulméretes) vagy a Finish (simító, méretre) lehetőséget választja ki. A Rough és a Finish a **Finished cavity X/Y** értéket is megadja. A feltétel alulmérete határozza meg az elektróda méretét. A méretellenőrzés a szikraköz és az XY keringési sugár összegének kétszeresét veszi figyelembe. A nagyolásnak a kész üregen belül kell maradnia; a simításnak el kell érnie annak méretét. A csúcs távolsága a fenéktől egyenlő az alulméret mínusz a keringési sugár értékkel. A simító vektoros keringéshez néggyel osztható irányszám kell, hogy mind a négy falat elérje. A program elutasítja azt a keringést, amely túlégetést okoz, vagy a simítást rövidre hagyja.

**Rétegek és kopás.** A **Layer step** rétegekre oszthatja a bemerülést. A **Measured wear** és a **Measured over** azt adja meg, mekkora hossz vész el mekkora beégetett mélységen. A két értéket együtt kell megadni. A mért kopás elsőbbséget élvez a feltétel kopási arányával szemben; ha egyik sincs, a beégetés korrekció nélküli. A pálya megjegyzései megadják az arányt, a rétegléptéket, a legmélyebbre vezérelt csúcshelyzetet és a megmaradó elektródahosszt. A korrekcióra továbbra is érvényes a fenék és az elektródahossz ellenőrzése.

## Sinker Side Burn

<!-- catalog:examples:start -->
**Példák**

- [edm/sinker](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/edm/sinker)
<!-- catalog:examples:end -->

{{ <icon name="op-sinker-side-burn" /> }} ![Egy bemerülő, az egyik fal felé mozgó, majd visszatérő elektróda oldalnézete.](../../../operation-paths.svg#SinkerSideBurn)

**Mire való:** egy beégetett üreg egyik falának kismértékű kifelé mozdítása a bemerülés után. Az elektróda ugyanúgy végzi a bemerülést, mint a Sinker Burn esetén, majd az egyik tengely mentén a megadott mértékben oldalirányú előtolással halad, visszatér a középpontba, és gyorsjárattal felmegy. Akkor válassza, ha egy alulméretesre készített elektródával egy üreg egyik oldalát kell simítani vagy méretre hozni; ha minden oldalon egyenletes bővítés kell, inkább a Sinker Burn műveletet végezze keringéssel.

A Geometry, Heights és Feeds (előtolások) fülek, valamint a Passes fülön a **Depth from** és a **Depth** megegyeznek a Sinker Burn megfelelőivel, azonos alapértékekkel. A keringés helyett a Passes fülön ez található:

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Fogások | Beégetett fal | +X fal; vagy -X fal, +Y fal, -Y fal |
| Fogások | A fal elmozdulása | 0.1 mm |
| Fogások | Elektróda-alulméret | 0.2 mm (oldalanként) |

**Megengedett elmozdulás.** Az elektróda oldalanként az alulméretével kisebb a kész üregnél; a szikraköz ebből már felhasznál egy részt. Ezért a fal legfeljebb az alulméret és a feltétel szikraközének különbségével mozdulhat el. Ennél nagyobb mozgás beleégetne az alkatrészbe, ezért a program elutasítja, és megnevezi; soha nem rövidíti le Ön helyett. A kiinduló számok szerkesztendő vázlatértékek, nem az Ön gépére érvényes értékek.

A generált pálya megjegyzései megadják a mozgást és annak falát, a beégetés Z értékét és a csúcs Z értékét, az alulméretet, a szikraközt és a még megengedett elmozdulást.

A Side Burn a **Layer step**, a **Measured wear** és a **Measured over** beállítást is kínálja. Csak a mért tengelyirányú kopás érvényesül; a paraméterkészlet kopási aránya önmagában nem kompenzálja az oldalszikrázást. Az oldalirányú mozgás és a visszaállás az utolsó kompenzált csúcshelyzetben történik. Az oldalkopás nem hosszabbítja meg az oldalirányú mozgást.

## Tömbös szikraforgácsolás: elutasítások

Az **Apply** megnyomásakor vagy létrehozáskor, az oldalszikrázás számértékeiről (mindegyik így kezdődik: "sinker side burn:"):

- "a lateral amount of ... moves no wall - state a positive, finite amount";
- "an electrode undersize of ... per side is not a finite, non-negative number";
- "a lateral move of ... toward ... burns into the part - it exceeds the electrode undersize ... per side";
- ha már meg van nevezve egy paraméterkészlet, akkor az alább, a Generate alatt felsorolt, a paraméterkészletre és a megengedett elmozdulásra vonatkozó elutasítások is.

A **Generate** megnyomásakor, a gépről és a paraméterkészletről (az oldalszikrázás üzeneteiben "Sinker Side Burn" szerepel):

- "a Sinker Burn burns on a sinker EDM; the setup's machine is a ...";
- "the Sinker Burn names no EDM condition - name one of machine ...'s conditions (its spark gap places the electrode)" - írjon be egyet a Geometry lapon;
- "machine ... states no EDM section, so no condition \"...\"" - vegyen fel a gépfájlba egy `edm` szakaszt `conditions` bejegyzéssel;
- "machine ... states no EDM condition \"...\"" - az azonosító nem szerepel a gépfájlban;
- "machine ...: EDM condition \"...\" states no gap" - adja meg a szikrarést az adott paraméterkészletben.

A keringésről (csak Sinker Burn esetén):

- "machine ... lists no ... orbit under edm.orbits - burn without an orbit, or pick a pattern the machine offers";
- "machine ... states no maximum orbit radius (edm.max_orbit_radius) - a ... orbit cannot be checked against it";
- "the ... orbit radius ... exceeds machine ...'s maximum orbit radius ...";
- "sinker orbit: a ... orbit of radius ... moves nothing - state a positive radius".

A mélységről és az elektródáról (mindegyik így kezdődik: "sinker burn:"):

- "a depth of ... from the ... burns nothing - state a positive depth";
- "the servo feed ... must be positive";
- "the cavity floor datum (...) stands above the work top (...)";
- "a depth of ... from the ... reaches Z ..., past the cavity floor datum at Z ..." - szikrázzon kisebb mélységig, vagy helyezze lejjebb a bázist, ha az üreg valóban mélyebbre nyúlik;
- "a depth of ... from the ... reaches Z ..., past the model's floor at Z ...";
- "the burn floor Z ... does not enter the work (its top is Z ...)";
- "the approach plane Z ... must stand above the work top Z ..." - emelje meg a megközelítési síkot a Heights lapon;
- A szikrázási mélységgel megegyező nagyságú szikrarés: szikrázzon mélyebbre, vagy válasszon kisebb szikrarést, hogy az elektróda behatoljon a munkadarabba.
- Az elektróda hosszánál mélyebb szikrázás: használjon hosszabb elektródát, vagy szikrázzon kisebb mélységig, hogy a befogó a munkadarab fölött maradjon.

Az oldalszikrázás megengedett elmozdulásáról (mindegyik így kezdődik: "sinker side burn:"):

- Az elektróda alulméreténél nagyobb szikrarés: válasszon olyan paraméterkészletet, amelynek szikraréséhez elegendő az alulméret.
- Az alulméret és a szikrarés különbségénél nagyobb elmozdulás: mozgassa kevesebbel a falat, vagy használjon nagyobb alulméretű elektródát.
- "a Sinker Side Burn moves along one axis - it takes no orbit (orbit with a Sinker Burn)".

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-edm.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-edm.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
