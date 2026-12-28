+++
title = "3D marási műveletek"
description = "Minden 3D marási típushoz egy-egy fejezet: mire való, melyek a fő beállításai és alapértékei, mit jelöl ki, és melyek a leggyakrabban előforduló elutasítások."
weight = 2
aliases = ["guide/operations-3d/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-3d.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a [műveletek](@/guide/operations/_index.md) menüszalagján a **Milling 3D** csoport típusainak referenciája: 3D Pocket (zsebmarás), 3D Finish és Deburr (sorjázás). Magukról a lapokról és arról, hogy egy kattintás mit jelöl ki, lásd azt az oldalt; arról, hogy egy elutasítás általában mit jelent, lásd: [Az elutasítás értelmezése](@/guide/reference/refusals.md).

A hosszak mm-ben (inches dokumentumban hüvelykben), az előtolások mm/min-ben (in/min) értendők. Az alábbi alapértékekkel indul egy frissen létrehozott művelet: előtolás 1200, bemerülési előtolás 300, egyenirányú marás bekapcsolva, biztonsági távolság 25 az előgyártmány teteje felett, felső szint a modell tetején, alsó szint a modell alján, fogásmélység 5 és marási szélesség 3. Az a művelet, amelynek a típusát módosították, megtartja a már meglévő számértékeit. Egy szerszámmal létrehozott új 3D Pocket (zsebmarás) a bemeneti csavarvonalát a szerszámsugár 0.4 x értékére méretezi, 0.01 mm-re kerekítve és a szerszámsugárra korlátozva. Szerszám nélkül a csavarvonal kezdeti sugara 1.

A három típus magából a modellből dolgozik: a megmunkált területük a modell felülről látott árnyéka, a szintek, felületek és élek pedig a modell lapelemeiből származnak. A Deburr (sorjázás) élkészlete kijelölt láncokkal szűkíthető, az alább leírtak szerint. A 3D Pocket (zsebmarás) és a 3D Finish a Geometry lap Boundary határolási beállításaival (tartalmazás, eltolás, további határolások) kisebb területen is dolgozhat; a **3D Pocket** a **Do not touch** védett felületeket és éleket is támogatja (a forgácshornyokat, a szárat és a szerszámtartót a beállított **Clearance** biztonsági távolság plusz **Stock to leave** értékkel távol tartja tőlük minden fogásnál, belépésnél, héjemelésnél, maradékfogásnál és gyorsmeneti összekötésnél; kiválasztott állapotban a nézetablakban kiemelve jelennek meg). A Deburr műveletnek nincs határolandó területe.

**Kompatibilitást megszakító fájlváltozás:** a Do not touch védelem a 73-as projektformátum-verziót használja. Azok a buildek, amelyek csak a 72-es vagy korábbi verziót olvassák, az újabb fájlt elutasítják ahelyett, hogy a védelmet elhagynák. A régebbi projektek üres védelemmel töltődnek be. Tartson meg egy régebbi másolatot, ha régebbi buildre van szüksége.

Alkatrészhez igazított marási felfogásban a **3D Pocket**, a **3D Adaptive** és a **3D Finish** a modellt, a magassági és a területi vezérlőelemeket az adott felfogás koordináta-rendszerében értelmezi. A kijelölt forrásfelületek és a Boundary határolási vezérlőelemek itt támogatottak. Ez nem engedélyezi a műveleti sík billentését vagy más, nem ellenőrzött típusokat; ezek továbbra is őket megnevező elutasítást kapnak. Lásd: [Felfogások](@/guide/set-up/setups.md).

Minden művelettípus ellenőrzi a szerszámát: a 3D Pocket (zsebmarás) síkvégű szármaróval, gömbvégű maróval vagy tóruszmaróval vesz fogást, a 3D Finish gömbvégű maróval (vagy, kizárólag a Waterline mintájában, síkvégű szármaróval vagy tóruszmaróval), a Deburr (sorjázás) pedig élletörő maróval. A nem megfelelő szerszámot a program elutasítja, és megnevezi ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."), a megfelelő szerszám nélküli dokumentumnál pedig azt írja ki, hogy vegyen fel egyet a szerszámtárba.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

<a id="3d-pocket"></a>

## 3D Pocket (zsebmarás)

<!-- catalog:examples:start -->
**Példák**

- [3d/rest](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rest)
- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-pocket3d" /> }} ![Nagyolási fogások nézete egymást követő szinteken egy 3D modell körül.](../../../operation-paths.svg#Pocket3D)

**Rendeltetés:** 3D alkatrész szintenkénti nagyolása a Top Z szinttől a Bottom Z szintig. A szerszám minden szinten a szint fölé emelkedő anyag körül tisztít, így a szintek a modell alakját követik, nem egyetlen sík feneket. Akkor válassza a 2D Pocket (zsebmarás) helyett, ha az alkatrész 3D alakzat, és hagyjon ráhagyást, amelyet egy 3D Finish vesz le.

**Kijelölés:** nem szükséges; az egész modell körül nagyol. A programban előtte álló műveletek számítanak: csak ott vesz fogást, ahol az azokból megmaradt anyag még áll.

A teljes modellre vonatkozó nagyoló pálya az előgyártmány körvonaláig tisztít, beleértve a modell körvonalától messze kívül eső előgyártmányt is. Nyitott oldalú bevágásnál túlfut a nyitott élen, hogy ne hagyjon szerszámsugárnyi gerincet. A többi alkatrész védett marad; az a pálya, amely valamelyikből fogást vesz, figyelmeztetést ad, és nem posztprocesszálható. A kijelölt és a Boundary határolással vezérelt területek megtartják a megadott korlátaikat. A **3D Adaptive** ugyanezt a nagyoló pályát használja a saját adaptív stratégiájával.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Fogásmélység | 5 |
| Magasságok | Átugrás a biztonsági távolság alatt (visszahúzás Z) | ki: minden összekötő mozgás a Clearance Z biztonsági távolságig emelkedik |
| Fogások | Marási szélesség | 3 |
| Fogások | Ráhagyás | 0 |
| Fogások | Stratégia | Auto (Zigzag, Waterline, Adaptive, Offset rings) |
| Fogások | A fogás kezdete | Auto (Inside, Outside: a Waterline, az Offset rings (eltolásos gyűrűk) és az Adaptive tartalék szintjei olvassák) |
| Fogások | Optimal load (a D %-a) | kb. 14.6 (az Adaptive és az Offset rings (eltolásos gyűrűk) használja) |
| Fogások | Módszer (csak Adaptive esetén) | Spiral (Trochoidal, azaz örvénymarás) |
| Fogások | Eltolásos héjak | ki |
| Fogások | Maradékanyag-nagyolás | ki |
| Fogások | Előtolás-optimalizálás | ki |
| Ráállás / leállás | Belépés | Helix (csavarvonal), a szerszámhoz méretezett sugárral (szerszám nélkül 1); a Plunge (bemerülés), a Ramp és az Arc is választható |
| Ráállás / leállás | Fogások között / Szintek között | Lent maradás / Biztonsági távolság síkja |

Az Adaptive minden szintet állandó terheléssel tervez meg; azt a szintet, amelyet a tervezője elutasít, Offset rings (eltolásos gyűrűk) módszerrel veszi le, és ezt a pálya jelzi. Az ilyen szint ott kezdi a gyűrűit, ahol a **Pass starts at** megadja (Inside vagy Outside); Auto esetén megtartja az Offset rings sorrendjét, és a pálya egyik megjegyzése megnevezi az oldalt. Adaptive esetén a **Method** beállítással a Spiral vagy a Trochoidal (örvénymarás) választható. A Trochoidal minden szintet olyan hurkokkal tisztít ki, amelyek az adott szint területén belül maradnak. A hurkok saját, furatszerű csavarvonalon lépnek be, és a visszahúzási sík felett kapcsolódnak egymáshoz, ezért örvénymarással készülő szinten a belépés és az összekötés beállításait a program nem olvassa. Azt a szintet, amelyen a hurkok nem tudnak fogást venni, a Spiral terv veszi le, és a pálya megnevezi a Z értékét. Az Offset shells és a Rest roughing megtartja az Offset rings módszert. A **Offset shells** lehetővé teszi, hogy a gyűrűk a szintek között kövessék a modell felületét, így a meredek fal Waterline módon készül el, nem lépcsősen. A **Rest roughing** fél lépésközű záró szintsorozatot ad hozzá arra, amit a szintek állva hagynak. A **Feed optimization** a nehezebb fogásoknál a programozott előtolás alá lassít (fölé soha).

**A legnagyobb marási szélesség.** A szerszám csúcsa által lemunkált sávnál nagyobb marási szélesség bordákat hagy a Zigzag és Auto sorai között, vagy egy oszlopot a Waterline gyűrűinek közepén. A határ tehát a csúcstól függ, és a gyűrűk a sorok marási szélességének felét veszik:

| Eszköz | Zigzag és Auto | Waterline |
|---|---|---|
| Sarkos szármaró | az átmérő | az átmérő fele |
| Tóruszmaró | a sík homlokrész (az átmérő mínusz két sarokrádiusz) vagy az átmérő 0.6-szorosa, a kettő közül a nagyobb | ennek a fele |
| Gömbvégű maró | az átmérő 0.6-szorosa | az átmérő 0.3-szorosa |
| Váltólapkás maró 90 fok alatti elhelyezési szöggel | a csúcson lévő sík rész: 48.4 mm a 45 fokos síkmarónál, bár a megadott átmérője 60 mm | a csúcson lévő sík rész fele: 24.2 mm |

A gömbvégű maró vagy a nagy sarokrádiuszú sarokrádiuszos maró a határértékénél legfeljebb az átmérője tizedét kitevő bordákat hagy.

A nagyobb marási szélességet a program megnevezve utasítja el ("stepover ... mm leaves bands the tool cannot reach (at most ... mm for the ... strategy: ...)" (a marási szélesség olyan sávokat hagy, amelyeket a szerszám nem ér el; az üzenet a stratégia legnagyobb megengedett értékét is közli)). A Rotary Offset (forgótengelyes eltolás) és a Multi-Axis Rough (többtengelyes nagyolás) műveletre ugyanezek a korlátok érvényesek.

Ha a **3D Adaptive** visszaáll az Offset rings stratégiára, egy **Adaptive fell back to Offset rings** figyelmeztetést ad, amely minden visszaállásos szintet (és területet) egynek számol. A műveleti oldal állapotjelzése a figyelmeztetés alatt felsorolja az egyes visszaállási megjegyzéseket: ezek megnevezik az egyes területeket, és azt, hogy az adaptív tervező miért nem tudta megmunkálni őket. Például egy eltolási héj megtartja az Offset rings stratégiát, mert az adaptív terv megemelt visszatérései síkon vannak igazolva. A visszaállási figyelmeztetés tájékoztató jellegű: **a posztolás nincs visszatartva**, mert a gyűrűk továbbra is átesnek az ellenőrzésen. Az ütközésre vagy belemarásra figyelmeztető jelzés viszont továbbra is megakadályozza a posztolást. A terv módosításához vizsgálja meg a megnevezett területet, állítsa át a stratégiáját vagy a paramétereit, majd generálja újra.

**Átvezetések a megmaradt előgyártmány-anyag mellett.** Ha egy korábbi művelet előgyártmány-anyagot hagyott egy falon (például ráhagyást, vagy mert a szerszám túl nagy volt egy sarokhoz), a fal mellett lefelé haladó átvezetés nem megy át rajta gyorsmenetben. Gyorsmenetben a megmaradt anyag fölé közvetlenül leereszkedik, majd ugyanazon az egyenesen bemerülési előtolással halad tovább. Gömbvégű vagy sarokrádiuszos szerszámnál a szerszám sarka is számít: az a gyorsmenet, amelynek lekerekített sarka áthaladna a fal melletti megmaradt anyagon, ugyanígy előtolással történik. A pálya megjegyzései ezt jelzik, a Verify pedig megnevezve elutasítja az ilyen anyagon átmenő, a programban még benne maradt gyorsmenetet.

**Gyakori elutasítások:** "nothing to cut: the model fills the pocket at every level" (nincs mit forgácsolni, nincs fogás: a modell minden szinten kitölti a zsebet); "nothing left to cut - the operations ahead in the program already machined this area" (nem maradt fogás: a programban előrébb álló műveletek ezt a területet már megmunkálták); "helix radius must be positive and at most the tool radius" (a csavarvonal sugara pozitív kell legyen, és legfeljebb a szerszám sugara lehet); "optimal load must be in (0, 50] % of the tool diameter" (az optimális terhelésnek a szerszámátmérő megengedett százalékos tartományába kell esnie); "retract plane sits inside the material" (a visszahúzási sík az anyagon belül van).

Ha marad kimunkálandó tér, de a maró nem fér el benne, az elutasító üzenet megnevezi a szerszámátmérőt és a ráhagyást. Használjon kisebb szerszámot, vagy csökkentse a ráhagyást, de csak akkor, ha a munka ezt megengedi. Ez más eset, mint amikor a modell minden szintet kitölt, és nincs mit kimunkálni.

Függőleges szerszámtengelyű 3D Pocket generálása előtt a CamCraft ellenőrzi, hogy egy szélesebb szár vagy szerszámtartó elérné-e az anyagot a **Bottom of Part Z** magasságában. Az érintkezést is elutasítja. Az üzenet megnevezi a szerszámot és annak szár- vagy szerszámtartó-sávját: emelje meg a Bottom of Part Z értékét, vagy használjon nagyobb elérésű szerszámot. Ez az óvatos mélységellenőrzés nem veszi számításba sem az oldalirányú helyet, sem a korábban eltávolított anyagot, ezért egy mély megmunkálást akkor is elutasíthat, ha látszólag van oldalirányú hely.

A 3D Pocket művelethez megadható egy kezdőpont és egy kilépési pont. Minden szint az első gyűrűjén, a kezdőponthoz legközelebbi pontban ereszkedik le. A Zigzag sorok a közelebbi végükről indulnak. A művelet az utolsó gyűrűjén, a kilépési ponthoz legközelebbi pontban ér véget. A lehetetlen kijelölést megnevezve elutasítja. Az Adaptive és a maradék nagyolás (Rest roughing) megnevezve utasítja el ezeket a kijelöléseket.

Adaptive alatt a kör alakú szint a rövid spirált kapja. A körvonal eltolásából eredő kerekítési zaj már nem eredményez háromszor túl hosszú tervet.

A maradékmegmunkáló művelet (3D Pocket, Multi-Axis Rough, maradékmegmunkáló 2D Pocket vagy 2D Adaptive) a háttérfeladatában szimulálja az előtte álló műveleteket. A GUI és az MCP-hívások a művelet előkészítése közben is válaszképesek maradnak.

Ha egy fogás a Retract Z vagy a Clearance Z magasságán való átemelés után egy szinten belül indul újra (például egy sziget túloldalán), a CamCraft ellenőrzi, hogy egy korábbi, ezen a mélységen vagy ez alatt végzett egyenes forgácsoló mozgás áthaladt-e már az újraindítási ponton, igazolva, hogy a szerszám teljes körlapja alatt szabad a hely (az ívek nem igazolják, hogy a teljes körlap alatt szabad a hely). Ha a teljes körlap szabad volta nem igazolt, és a **Entry** beállítás értéke nem **Plunge**, a CamCraft sorrendben a következő leereszkedéseket próbálja ki úgy, hogy nem keresztez korábbi mozgást, és nem merül tömör anyagba: a művelet saját **Entry** módja (**Helix**, **Ramp** vagy **Arc**) a fogás fenti síkjából; cikcakk rámpa a fogás mentén (megjegyzés: `entry: a pass start inside the level has no room for the entry - ramp along the pass instead`); vagy egyenes bemerülés (megjegyzés: `entry: a pass start inside the level has no room for the entry or a ramp - plunged there`). Ha a **Entry** értéke **Plunge** középen is forgácsoló szerszám mellett, vagy ha a teljes körlap szabad volta igazolt, az újraindítás megjegyzés nélkül, bemerüléssel történik.

Ha a szerszámnál a **Centre cutting** ki van kapcsolva, a szinten belüli fogás-újraindítás azt is ellenőrzi, hogy az ezen a mélységen vagy ez alatt végzett korábbi forgácsoló mozgások eltávolították-e az anyagot a szerszám magja alól (az újraindítás tengelyétől a szerszám sugarának felén, vagyis a szerszámátmérő negyedén belül). Ha a mag még tömör anyagban van, a CamCraft **Helix** belépést vagy cikcakk rámpát próbál az első fogás mentén, és ha egyik sem fér el, a műveletet megnevezve elutasítja (`entry refused: the tool is not centre-cutting - a pass start inside the level, and no helix or ramp fits onto Z <z>`). Ha a korábbi fogások a magot már szabaddá tették, a CamCraft először akkor is tiszta **Helix** vagy **Ramp** belépést próbál; ha egyik sem fér el, nem utasítja el a műveletet, hanem a szabaddá tett mag fölött bemerül, a következő megjegyzéssel: `entry: a pass start inside the level has no room for a helix or ramp - the tool is not centre-cutting, plunged over its cleared core`.

**A kijelölt felületek korlátozzák a kimunkálást.** A felületkijelöléssel megadott 3D Pocket csak a kijelölt felületek vetületét munkálja ki; ezeket ugyanúgy keresi meg, ahogy a 3D Finish, és a megmunkálási tartományra vágja. Azt a kijelölést, amely nem tudja korlátozni a kimunkálást, megnevezve elutasítja, és nem tekinti a teljes modellnek: ha nincs felület, ha a fal a szerszámtengely mentén éléből látszik, ha a kijelölés több modellre esik, vagy ha a vetület a megmunkálási területen kívül van. A kijelölés nélküli vagy a teljes entitásra megadott 3D Pocket a teljes modellt kimunkálja. Az alkatrész széléig nyitott zseb a nyitott élén túl is kap fogást, mint a 2D Pocket esetén; a szerszámnál keskenyebb bevágást megnevezve elutasítja.

**Nem középen forgácsoló szerszám (síkmaró).** A CamCraft minden szintre a következő sorrendben lép be: a szabad térből, az alkatrésztől távol, majd oldalirányú előtolással befelé; ha ez nem megy, rámpával; fémbe bemerüléssel soha. A teljes modellre megadott 3D Pocket minden ilyen szerszámnál az előgyártmányon kívüli szabad térben végzett bemerüléssel lép be minden szintre, az Adaptive terveknél, valamint a **Outside** beállítással indított Offset rings és Waterline esetén. A **Stock to leave** kiszélesíti ezt a szabad sávot, így ráhagyás esetén is a szabad térből lép be a szintre. Egy szinten belül az átemelés utáni fogás-újraindítás először egy korábbi egyenes fogásnak a legközelebbi, egy szerszámátmérőn belüli végénél ereszkedik le, ahol a körlap alatti terület már ki van munkálva, és onnan halad be előtolással; ha nincs ilyen igazolt vég, a fenti belépési szabály érvényes. Az összekötő vagy újraindító átvezetés soha nem keresztez a szint mélységén már megtett előtolásos mozgást. A szerszám ott is bemerülhet, ahol a programban előtte álló rész (vagy a művelet saját maradékmegmunkáló szakasza, a durva fogásában) a körlapja alatt már mindent kimunkált, így a nagyolás után simítást végző síkmaró egyenesen merül be oda, ahol a nagyolás eltávolította az előgyártmány anyagát, és nem felülről rámpázik le.

A **Outside** beállítással indított Offset rings és Waterline szinteken az a gyűrű, amelyet az előgyártmány melletti szabad tér elér, oldalról kapja a belépést: a szerszám az előgyártmány melletti szabad térben ereszkedik le, és az előgyártmány legközelebbi szélétől egyenes rávezetéssel halad be, rámpa vagy csavarvonal helyett. Ez a rávezetés csak akkor használatos, ha az előgyártmány teljes körvonalához képest igazoltan szabad, és nem keresztezi a szint saját fogását; ellenkező esetben a gyűrű a fenti belépést tartja meg. E szintek gyűrűi illesztett ívekként kerülnek posztolásra, nem sok rövid egyenesként.

Bekapcsolt **Entry positions (pre-drilled)** mellett az egyszerű szintsor minden szintjén egyenes, lefelé irányuló bemerülés történik egy ugyanabban a felfogásban előtte álló Drill (fúró) művelet igazolt furatában; lásd: [Előfúrt belépés](@/guide/operations/operations-2d.md#pre-drilled-entry).

![CamCraft 3D zsebnagyolás: a waterline szintek az előgyártmány anyagát munkálják le egy ívelt kupolafelület fölött](../../../images/guide/op-3d-pocket-roughing.png)

## 3D Finish

<!-- catalog:examples:start -->
**Példák**

- [3d/rough-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/3d/rough-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-finish3d" /> }} ![Ívelt felületet követő párhuzamos simítási fogások nézete.](../../../operation-paths.svg#Finish3D)

**Mire való:** 3D felületek simítása gömbvégű maróval, megadott tűrésre. Egyetlen művelettípus tartalmaz minden simítási mintát; a mintát a terep alapján válassza ki. Akkor használja, miután egy 3D Pocket kinagyolta az alkatrészt.

**Kijelölések:** nem szükségesek; a pálya a teljes modellt lefedi. Határolás (Boundary) beállításokkal a teljes modellre számított pályát a területre vágja, és a pálya a biztonsági távolság síkján keresztül hagyja el a területet, illetve lép be újra.

A **Geometry > Boundary > Boundaries** alatt a **Do not touch** a 3D Finish műveletnél is védi a modell felületeit vagy élláncait. Válassza a **Pick protected** lehetőséget, jelölje ki az elemeket, válassza a **Done** lehetőséget, állítsa be a **Clearance** értékét, majd nyomja meg az **Apply** gombot. A CamCraft úgy korlátozza a simítási területet, hogy a teljes szerszámösszeállítás (forgácsolóélek, szár és szerszámtartó) a fogásmélységektől a biztonsági távolság síkjáig szabadon maradjon a védett elemektől. A Clearance értéke hozzáadódik a pozitív **Stock to leave** értékhez. A végső ellenőrzés kiterjed a fogásokra, a belépésekre, az átemelésekre és a gyorsmenetű átvezetésekre; a nem biztonságos pályát elutasítja, és az nem posztolható. A védett elemek kiemelve maradnak, amíg a művelet ki van jelölve.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Top Z / Bottom Z | a modell teteje / a modell alja: az első gyűrű és az utolsó szint síkja |
| Magasságok | Átugrás a biztonsági távolság alatt (visszahúzás Z) | ki |
| Fogások | Minta | Parallel |
| Fogások | Barázdamagasság | 0.05 |
| Fogások | Húrtűrés | Auto: a barázdamagasság negyede |
| Fogások | Marási szélesség | Auto: a barázdamagasságból és a szerszámból, a barázdacsúcs-törvény szerint |
| Fogások | Legkisebb lépés | Auto |
| Fogások | Rámpa a sorok között / Rámpás gyűrűbelépések | ki / ki |
| Fogások | Rámpaszög (rámpázáskor) | 45° |
| Fogások | Meredek részek oldallépése (csak Steep and shallow) | Auto |
| Fogások | Referenciagömb (csak Pencil) | Nincs: minden homorú sarok |
| Előtolások | Először a határolás fogása (csak Parallel) | ki |
| Előtolások | A határolás előtolása (a határolás fogásánál) | Auto: a művelet előtolása |

A **Boundary pass first** a Parallel raszter vonalai előtt egy fogást vesz a raszter széle mentén, a **Boundary feed** előtolással. Így minden vonal olyan anyagban indul, amelyet ez a fogás már megmunkált, ezért csak az oldallépését veszi le. A fogás a rasztervonalak köré írt téglalapot követi. Korlátai a következők:

- Csak a Parallel mintával működik. Bekapcsolt jelölőnégyzet mellett a program minden más mintát elutasít.
- Gömbvégű szerszám kell hozzá. Bekapcsolt jelölőnégyzet mellett a program elutasítja a sík homlokú szármarót és a sarokrádiuszos marót.
- A téglalapnak annak a területnek a szélével kell egybeesnie, amelyen a vonalak fogást vesznek. A program elutasítja a kerek vagy L alakú területet, illetve a terület oldalaihoz képest elforgatott irányt: a fogás a perem egy részét megmunkálatlanul hagyná. Az üzenet megnevezi azt a pontot, amelyet a fogás nem ér el.
- Bekapcsolt jelölőnégyzet mellett a program elutasítja a kezdő- és kilépési pontokat.
- A határolási beállítások, a kijelölt lapok és a **Do not touch** elemek ugyanúgy levágják ezt a fogást, mint bármely más mozgást. A fogás nem követi az általuk létrehozott peremet. Ha belemetszenek a raszterbe, a program bekapcsolt jelölőnégyzet mellett elutasítja a műveletet: lazítson rajtuk, vagy kapcsolja ki a jelölőnégyzetet.

A művelet e fogás nélküli létrehozásához kapcsolja ki a jelölőnégyzetet.

A **Chord tolerance** tűrés azt a hibát korlátozza, amely akkor keletkezik, amikor az illesztett egyenesek és ívek követik a modellt. Ez független a **Cusp height** értéktől, amely a fogások távolságát szabályozza. Ez a sor a Pencil, a Corner és a Geodesic mintánál rejtve van, mert ezek nem használják ezt a beállítást.

Azoknál a mintáknál, amelyek a lankás fogások után gyűrűket adnak a falakra, a **Passes > Steep flanks** alapértéke **Waterlines**. A **Leave uncut** (`waterlines: false`) választásával a 45°-nál meredekebb oldalfalakon kimaradnak a gyűrűk. A művelet figyelmeztet, hogy a meredek oldalfalak megmunkálatlanok maradnak. A következő művelet előtt ellenőrizze a megmaradt előgyártmány-anyagot. Ha nincs lankás fogás, a generálás elutasítja a műveletet. A Waterline, a Blend és a Morph minta megköveteli a gyűrűket.

A **Fill openings** alapértéke **Off**: a pálya a modellt követi, a nyílásaival együtt. Ha megad egy szélességet, akkor azok a zárt furatok és zsebek, amelyekbe egy ilyen szélességű korong nem fér be, a peremüknél fedelet kapnak, így a fogások átrepülnek felettük, a faluk pedig megmunkálatlan marad. A fedél a nyíláson át a környező felületet követi, így a fogások simán haladnak át rajta. Ahol a perem túl magas, túl széles, vagy túl kevés pontja van ehhez az illesztéshez, a nyílás sík fedelet kap, és a pályához fűzött megjegyzés közli, hány nyílásnál történt ez. A belemarás-ellenőrzés továbbra is a valódi modellt használja. A Geodesic, a Pencil és a Corner minta nem tud nyílásokat kitölteni, ezért a program elutasítja őket, és az üzenet megnevezi a mintát; kapcsolja ki a **Fill openings** beállítást, vagy válasszon másik mintát.

Ha a **Ramp ring entries** be van kapcsolva, az el nem készíthető gyűrűrámpa miatt a program elutasítja a műveletet; nem helyettesíti egyenes bemerüléssel, mert semmi sem bizonyítja, hogy a bemerülés elkerüli a megmaradt előgyártmány-anyagot. Az elutasító üzenet megnevezi az elutasított rámpa magasságát ("ramp entry at z ... refused"). Használjon bizonyítottan szabad megközelítést vagy másik simítási stratégiát.

A **Gap link** (`gap_link`) határozza meg, hogyan hidalja át a 3D Finish a felületi futások közötti hézagot. Az alapértelmezett **Jump** megtartja a visszahúzásos átugrást. A **Straight** előtolással végzett összekötést próbál a futások csúcsmagasságain, és a végigsöpört gömböt ellenőrzi a modellhez képest. Ahol ez az egyenes fogást venne a modellből, a CamCraft megtartja a Jump összekötést. A Straight ezért nem garantálja, hogy az előtolás minden hézagon át folyamatos. Ez a választás a raszterfutásokra vonatkozik; a geodéziai gyűrűk megtartják az átugrásaikat. A régebbi projektek megtartják a Jump beállítást.

Ha a **Hop below clearance (Retract Z)** be van kapcsolva, az azonos szinten lévő két gyűrű közötti összekötés a visszahúzási magasságon halad. A CamCraft a végigsöpört gömbbel ellenőrzi ezt az összekötést a modellhez képest. Ha az összekötés hozzáérne a modellhez, ehelyett a biztonsági távolság magasságán halad. Csak ennek az összekötésnek a magassága változik. A modellt elkerülő összekötés megtartja a visszahúzási magasságot. A következő gyűrűhöz való leereszkedést a program attól a magasságtól ellenőrzi, amelyet az összekötés használ.

Gömbvégű maró esetén nincs megadott fogásmélység: a szintek 2 x sqrt(szerszámsugár x Cusp height) értékkel lépnek lejjebb, így a gömb alatti barázdacsúcs magassága körülbelül a Cusp height (durva Cusp height esetén valamivel több).

**Sík homlokú vagy sarokrádiuszos szármaró (csak Waterline).** Válassza a Waterline mintát, és adja meg a **Stepdown** értékét. A program a Top és a Bottom között minden szintet az alkatrész körüli teljes hurkokként, egyenes mozgásokkal vesz le fogásonként, a maró saját alakjával tervezve, ezért a szintek közötti lankás területen lépcsőnyomok maradnak. A szerszám gyorsmenetben nem megy lejjebb, mint 1 mm a modell és az előgyártmány teteje felett, onnan előtolással halad le és fel. A szinteket a program az importált rácshálón tervezi meg, és ahhoz képest ellenőrzi, ugyanúgy, mint a gömbvégű marónál: az alapértelmezett STEP rácsháló akár 0.005 mm-rel a valódi felületen belül is lehet, ezért a rácshálót elkerülő pálya ennyivel belenyúlhat a CAD-modellbe. A Verify a valódi maróval ellenőrzi ezeket a fogásokat belemarásra, és megméri az általuk meghagyott anyagot. A szintek közötti lépcsőnyomok barázdacsúcs-megjegyzésként jelennek meg, és nem tartják vissza a posztolást, így a hibátlan Waterline posztolható. A marónál szűkebb sarokban maradó anyagot a program megnevezi ("... mm left near move <n> where the flat or bull-nose cannot form the model"), és ez visszatartja a posztolást: használjon olyan szerszámot, amelynek a sugara belefér a sarokba. Ezeket a szerszámokat minden más minta elutasítja, és az üzenet megnevezi őket. A program ezeknél szintén elutasítja a nyíláskitöltést, a rámpás belépéseket, az egyenes hézag-összekötéseket, a megadott húrtűrést, a területbeállításokat, a kijelölt lapokat, a 'Do not touch' elemeket és a kezdő- vagy kilépési kijelöléseket, és az üzenet megnevezi őket.

![A CamCraft 3D párhuzamos simítási fogásai egyenletesen haladnak egy gömbkupola felett gömbvégű maróval](../../../images/guide/op-3d-finish-parallel.png)

A minták a Pattern lista sorrendjében:

- **Waterline:** szintbeli gyűrűk, csak a falakon.
- **Parallel**, **Parallel - multi**, **Scallop:** először vonalak a sík területen (egy tengely mentén, mindkét tengely mentén vagy az átlók mentén), majd a gyűrűk munkálják meg a falakat. A **Ramp** olyan Parallel, amelynél a lejtős belépések mindig be vannak kapcsolva.
- **Radial**, **Spiral**, **Morphed spiral:** a középponton átmenő húrok, egyetlen befelé tekeredő görbe, vagy ugyanez a görbe az alatta lévő lejtés szerinti osztással.
- **Contour**, **Project:** a modell körvonalának koncentrikus hurkai, vagy a felületre felemelt körvonal.
- **Steep and shallow:** a gyűrűk elkerülik a lankás területet, a falak pedig saját osztást kapnak (Steep stepover).
- **Blend:** a vonalak megtartják a sík területet, a gyűrűk pedig a 30 foknál meredekebb területen lévő összes futást, így a 45 fokig terjedő sávban mindkettő fogást vesz, és a határ lépcsőzetessége lesimul.
- **Flat:** csak a fenékfelületek.
- **Pencil**, **Corner:** minden homorú sarok mentén haladva eltávolítja azt, amit ott egy vastagabb referencia-gömbmaró (Pencil) vagy a művelet saját gömbmarója (Corner) meghagy.
- **Geodesic:** gyűrűk, amelyek a modell nyitott peremétől indulva, a felület mentén haladnak tovább. A zárt testnek nincs nyitott pereme, ezért a program elutasítja.
- **Morph:** a Waterline gyűrűi, valamint minden szintpár között félúton egy vezetőgörbe.
- **Flow:** a felület saját szálirányát követő vonalak; ahol a területnek nincs száliránya, egyenes raszterré válnak.

**Gyakori elutasítások:** "3D Finish needs a ball-nose tool, '<tool>' is a ..." (gömbvégű maró szükséges); "'<tool>' is a flat end mill: the Parallel pattern of 3D Finish cuts with a ball-nose - pick the Waterline pattern and state its stepdown, or use a ball-nose" (a szerszám sík homlokú szármaró, a Parallel minta viszont gömbvégű maróval vesz fogást: válassza a Waterline mintát, és adja meg a fogásmélységét, vagy használjon gömbvégű marót); "3D Finish Waterline with the flat end mill '<tool>' steps down by a stated amount - set the stepdown" (állítsa be a fogásmélységet); "3D finish tolerance ... mm reaches the scallop ceiling" (a simítási tűrés eléri a barázdacsúcs felső határát); "no surface reaches within one ball radius of the requested depths" (a kért mélységeket egyetlen felület sem közelíti meg egy gömbsugáron belül); "... needs ... levels (cap ...): refine the spacing or the tolerance" (túl sok szint kellene: módosítsa az osztást vagy a tűrést); "raster needs ... lines at stepover ... (cap ...): widen the stepover or the tolerance" (túl sok rasztervonal kellene: növelje az oldallépést vagy a tűrést); "geodesic needs an open boundary to march from - this model is a closed shell" (nyitott határolás szükséges, de a modell zárt héj); "flat-area finishing found no floor flatter than one tolerance inside the programmed depths" (a sík területek simítása nem talált megfelelő feneket a programozott mélységeken belül); "pencil reference diameter ... does not exceed the op's ball" (a Pencil referenciaátmérője nem nagyobb a művelet gömbjénél).

A 3D Finish kezdőpontot és kilépési pontot is fogad. Ezek azt a sarkot választják ki a Parallel raszteren, ahol a fogás kezdődik, és ahol az utolsó fogás véget ér. Ha a raszter nem tud megtartani egy kijelölést, a program elutasítja, és az üzenet megnevezi. A falon végződő simító fogás végén lehet visszahúzás: az ellenőrzés ezt a visszahúzást már nem tekinti az alkatrészben végzett gyorsmenetnek.

<a id="deburr"></a>

## Sorjázás

<!-- catalog:examples:start -->
**Példák**

- [2d/edge-work](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/2d/edge-work)
<!-- catalog:examples:end -->

{{ <icon name="op-deburr" /> }} ![Egy 3D modell szabadon álló éleit követő szerszámpálya nézete.](../../../operation-paths.svg#Deburr)

**Mire való:** a modell szabadon álló éleinek megtörése élletörő maróval: nyitott modell pereme, vagy domború törésél, ahol két lap találkozik. A kúp a megtörendő élre fekszik fel. Válassza a 2D Chamfer helyett, ha a modell saját élein, bármilyen magasságban, enyhe éltörés kell; a 2D Chamfer műveletet akkor válassza, ha kijelölt éleken megadott szélességű és szögű letörés kell.

**Kijelölések:** az élláncok csak a rajtuk lévő szabadon álló éleket választják ki. Teljes modell vagy élláncot nem tartalmazó kijelölés esetén a sorjázás automatikusan megkeresi az éleket. A lapok kijelölése a modellt jelöli meg; nem korlátozza a bejárást az adott lapra. A program a határolási beállításokat elutasítja: nincs behatárolható terület. A méretezés és a fogások száma a Geometry lapon található; nincs külön Passes vagy Lead in / Lead out (ráállás / leállás) fül.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Geometry | Éltörési mód | Constant width (vagy Constant depth) |
| Geometry | Letörés szélessége | 0.5; Constant width módban látható |
| Geometry | Éltörés mélysége | 0.25; Constant depth módban látható |
| Geometry | Éltörés profilja | Chamfer (letörés; a Round a jelenlegi élletörő maróval elutasításra kerül) |
| Geometry | Fogások száma | 1 (1 és 100 között) |
| Geometry | Minimális élszög | 40 fok új művelet esetén |
| Geometry | Kerek furatok kihagyása | ki; megadható a legkisebb és a legnagyobb furatátmérő |
| Geometry | Elérhetetlen élek | Skip with note (vagy Refuse) |
| Magasságok | Ablak teteje Z / Ablak alja Z | modell teteje / modell alja |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

A **Geometry** lapon a **Constant width** a letörés **húrszélességét** tartja az élen keresztben. A **Constant depth** az eredeti éltől a letörés felületéig mért merőleges mélységet tartja. Egyik sem a szerszámcsúcs közvetlen Z irányú eltolása: a CamCraft megkeresi a kúp érintkezéseit mindkét csatlakozó felülettel. Nyitott peremnél egy merőleges, virtuális második felületet használ. Ha egy felületen nincs érvényes kúpérintkezés, a program elutasítja, és nem rendel hozzá közelítő fogást.

Például egy 90 fokos élen a 0.5 mm-es húrhoz 0.25 mm merőleges éltörési mélység tartozik. Állítsa a **Number of passes** értékét 2-re, ha ezt az éltörést két egyenlő méretű lépésben, a sekélytől a teljes méretig haladva szeretné elérni. Minden fogás visszahúzást végez a biztonsági távolságra, mielőtt újra belép. A **Constant width** kihagyja a 30 foknál élesebb ékeket; a **Constant depth** kihagyja a 150 foknál laposabb ékeket. A pálya megjegyzései jelzik ezeket a kihagyott éleket.

A **Window Top Z / Window Bottom Z** síkok a szerszám csúcsát korlátozzák, nem magát az élt. Az ablakon kívülre futó élt a program a saját vonala mentén vágja le. Minden fogásnak el kell férnie: az "a pass leaves the tip window" (egy fogás kilép a csúcsablakból) üzenet azt jelenti, hogy szélesítse az ablakot, vagy használjon kevesebb fogást. A **Round** továbbra sem érhető el éles kúpú élletörő maróval: "a Round break profile needs a ball-tipped cutter" (a Round éltörési profilhoz gömbvégű maró kell); válassza a **Chamfer** lehetőséget.

**Kompatibilitást megszakító fájlváltozás:** a projektformátum 76-os verziója tárolja az éltörés új méretezését. Egy 75-ös vagy korábbi verziójú sorjázás betöltésekor a program a régi szélességet sqrt(2)-vel szorozza, vagyis a régi, az éltől a felület mentén mért letörési távolságot 90 fokos élen húrszélességre számítja át, és egyetlen Constant width módú Chamfer (letörés) fogást választ ki. Például egy régi 0.5 mm-es szélességből körülbelül 0.7071 mm lesz. A régebbi programverziók nem tudják olvasni az újabb projektformátumot; ha szükséges, őrizzen meg egy régebbi másolatot, és posztolás előtt generálja újra a sorjázást, hogy ellenőrizze a tényleges felületi érintkezéseit.

A Geometry lapon a **Exclude the picked edges** a kiválasztott élláncokat hozzáadja a kizártak listájához. A kizárt élek élesek maradnak, akkor is, ha megmunkálásra is ki vannak választva. Ha egy kizárt lánc hiányzik, a program a nevét megadva utasítja el.

A legkisebb élszög az automatikus élkészletből kiveszi a lapos domború töréseket. A furatszűrő kihagyja a megmunkálásból a felismert kerek furatok peremét a megadott átmérőtartományon belül. Ez a két szűrő nem veszi ki a kifejezetten kiválasztott élt. Minden kihagyott csoport pályamegjegyzést ad. A legkisebb szöget nem tartalmazó régebbi fájlok megtartják a nulla fokot, így az automatikus élkészletük nem változik. A tárolt éllánc-kiválasztás mostantól csak azokat az éleket munkálja meg, és egyszer újra kell generálni.

Az **Unreachable edges** beállítás szabályozza a kúp által elérhetőnél meredekebb élek kezelését. A **Skip with note** kihagyja ezeket, és jelzi a kihagyottak számát. A **Refuse** leállítja a generálást, megnevezi a darabszámot, és nem hagy szerszámpályát. A magassági ablakon kívüli élek nem számítanak. Posztolás előtt olvassa el a megjegyzéseket.

**Gyakori elutasítások:** "Deburr rides its cone over the edge - it needs a chamfer mill" (a sorjázás a kúpjával fut végig az élen, ezért élletörő maró kell hozzá); "the break reaches ... mm up the cone's flank; '<tool>' has ... mm of flute" (az éltörés a megadott magasságig ér fel a kúp oldalán, a szerszámnak pedig megadott hosszúságú vágóéle van); "deburr found no exposed edge inside the programmed window" (a sorjázás nem talált szabad élt a programozott ablakon belül); "deburr clearance plane below the window top - the plunge would start inside the cut" (a sorjázás biztonsági távolság síkja az ablak teteje alatt van, a bemerülés a fogáson belül kezdődne).

A sorjázás kezdőpontot és kilépőpontot fogad. A kezdőponthoz legközelebbi láncot munkálja meg először, annak legközelebbi végétől. A kilépőponthoz legközelebbi láncot munkálja meg utoljára. A lehetetlen kiválasztást a program a nevét megadva utasítja el. Ide tartozik az az eset is, amikor a kezdőpont és a kilépőpont ugyanazon a láncon van, miközben még más láncok is hátravannak.

## Csökkentett pontosságú modellen

Az importáló által ígértnél durvábban importált STEP-modell csökkentett pontosságúként van megjelölve. A 3D Pocket zsebművelet és a 3D Finish ellenőrzése továbbra is ezen a modellen történik, a tűrésüket a program annyival szigorítja, amennyivel a modell durvább: szigorúbb lesz, lazább soha. Ha a többlet egy teljes tűrést felemészt (a 3D Finish esetében a saját Cusp height értékét), a posztprocesszor elutasítja a műveletet: "model '...' was imported too coarsely to verify; re-import with a larger STEP facet budget" (a modell az ellenőrzéshez túl durván lett importálva; importálja újra nagyobb STEP-lapszámkerettel). A sorjázás ellenőrzései még nem olvassák a többletet, ezért a sorjázást a program minden csökkentett pontosságú modellen elutasítja: "... this kind of operation cannot be verified against it; re-import with a larger STEP facet budget" (ez a fajta művelet nem ellenőrizhető rajta; importálja újra nagyobb STEP-lapszámkerettel).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-3d.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-3d.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
