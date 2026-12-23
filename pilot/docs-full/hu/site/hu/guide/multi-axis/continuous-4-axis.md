+++
title = "Folyamatos 4 tengelyes megmunkálás: forgótengelyes műveletek"
description = "Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow és Rotary Guided: simítás és nagyolás forgótengelyen."
weight = 3
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/continuous-4-axis.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Folyamatos 4 tengelyes megmunkálásnál a forgótengely forog, miközben a szerszám forgácsol. A CamCraft programban ide öt **Rotary** művelet tartozik: Rotary Contour, Rotary Parallel, Rotary Offset, Rotary Flow és Rotary Guided. Az első három forgástest alakú formát munkál meg, például tengelyt vagy bütyök nyersdarabját. A Rotary Flow a kiválasztott vezetőláncok közötti sávot munkálja meg; a Rotary Guided az alkatrész hossza mentén futó fogásokat végez, amelyeket a kiválasztott vezetőláncok irányítanak. Beállításaik, alapértékeik és elutasításaik a [Többtengelyes műveletek](@/guide/multi-axis/operations-multiaxis.md) referenciában találhatók; ez az oldal azt tárgyalja, amit a referencia nem: hogyan kapcsolódik a tengely a géphez, az előtolást, a posztprocesszorokat és egy kidolgozott receptet.

## A tengely meghatározása

A Passes lapon a **Rotation axis** mező adja meg a művelet tengelyirányát. Ha a műveletnek nincs tengelye, a CamCraft a felszerelt gép forgótengelyének a nullaponteltoláson átmenő vonalát használja. Ha egyik sincs megadva, a tengelyt a rácshálóra való illesztéssel határozza meg. A modellnek egyeznie kell a meghatározott tengellyel. Az eltérést a program az ok megnevezésével utasítja el.

Helyezze a nullaponteltolást a forgótengely középvonalára. Az X körül forgó A asztalnál a tengely az X mentén fut. A posztolt betű a felszerelt géptől függ: A a Doosan DNM, a microARC 4 vagy a HRT210 esetén, és C a `millturn.mch` esetén. A posztoláskor végzett gépellenőrzés továbbra is megítéli az elérést és a mozgástartományt.

## Előtolás forgótengelyes mozgásnál

A `tormach.cps` fordított idejű előtolást (`G93`) használ az X körüli A tengely szimultán mozgásaihoz. A mozgás ideje két érték közül a hosszabb: az az idő, amely alatt a szerszám a művelet előtolásával bejárja a posztolt pályát, és az az idő, amely alatt az A tengely a gépfájlban megadott sebességgel elfordul. A csak az A tengelyt forgató mozgás `G94` módban marad, az F pedig fok/percben értendő. A `G94` minden olyan mozgás előtt, amely nem `G93` előtolású, valamint a szakasz végén visszaáll. A gépfájlnak meg kell adnia az A sebességet (`max_normal_speed`), különben a posztprocesszor elutasít. [Az első folyamatos 4 tengelyes programja](@/guide/getting-started/first-continuous-4axis-part.md) soronként végigveszi egy ilyen program olvasását.

A `haas.cps` ugyanazt az időszabályt használja az X körüli A tengelyre, három, a Haas kézikönyveiből eredő eltéréssel. A csak az A tengelyt forgató mozgás is `G93` mozgás: `G94` módban a vezérlő az F értéket a Setting 34 (az alkatrész átmérője) alapján számítja át A sebességgé, amit a posztprocesszor nem lát. Az A tengelyt forgató gyorsmenet `G93 G1` a gép megadott legnagyobb lineáris előtolásával, nem pedig `G0`: gyorsmenetben a Haas tengelyei eltérő időpontban érnek célba. Az F szó legfeljebb 45000, ez a legnagyobb `G93` F, amelyet a Haas NGC kézikönyv megenged. A **Use rotary brake codes** opcióval az M11 az első `G93` mozgás elé, az M10 pedig a `G94` után kerül.

A többi mellékelt posztprocesszor egyszerű F szót ír, fordított idejű vagy fok/perces átszámítás nélkül a forgatást végző mozgásokhoz. Ha a gépfájl megadja egy forgótengely sebességét, a gépellenőrzés ehhez képest ítéli meg a mozgást, a `fanuc-lathe.cps` pedig elutasítja a C tengely gyorsmenetét, ha a gép nem ad meg C sebességet. Ezeknél a posztprocesszoroknál az a vezérlő, amely a szimultán mozgásokhoz fordított idejű előtolást követel meg, a posztolt programot a jelen formájában nem tudja használni.

## Posztprocesszorok folyamatos forgótengelyes mozgásokhoz

A TCP-kimenetű posztprocesszorok ki tudják írni a forgácsolás közben változó forgótengelyt: `fanuc.cps` és `doosan-dnm.cps`. A `tormach.cps` TCP nélkül írja ki a művelet közben változó, X körüli A tengelyt: minden pontot maga forgat át az asztal koordináta-rendszerébe, az A értéket 360 fölött is tovább számolja (a PathPilot nem fordítja át az A értéket), az A tengelyt forgató mozgásokat pedig fordított időben (`G93`) írja ki úgy, hogy azok sem az előtolást, sem a gép megadott A sebességét nem lépik túl. A `haas.cps` szintén TCP nélkül posztolja a folyamatos, X körüli A mozgásokat, a fenti előtolási szabályokkal. Azok a posztprocesszorok, amelyek ezt az üzemmódot nem támogatják, elutasítják azt. Lásd: [Gépek, kinematika és TCP](@/guide/multi-axis/machines-and-tcp.md).

## Checks

A forgótengelyes műveletek radiális mezőellenőrzést futtatnak: a maró sávját vizsgálják az illesztett felületburokkal, az előgyártmánnyal és az alkatrésszel szemben, a nem kívánt bemarások kiszűrésére. Ha a rácsháló az ígértnél durvábban lett importálva, a többlet az ellenőrzés megengedett eltéréséből vonódik le, ezen túl pedig a program a műveletet elutasítja. Az előgyártmány a felfogás előgyártmány-teste.

## Homlokfelületek és a tokmány

A Rotary Parallel a teljes modellt simítja, beleértve a két homlokfelületét is, egészen a tengelyig. A forgótengelyen lévő rudat az egyik végén fogják be. Ha a modell ott ér véget, ahol a rúd tovább folytatódik a tokmányba, akkor az azon a homlokfelületen végzett fogás a rúdon vág keresztül. A Rotary Parallel ezért kiolvassa az előgyártmányt. Ahol az előgyártmány egy szerszámátmérőnél nagyobb mértékben nyúlik túl a modell egyik végén, ott a gömb középpontja nem halad túl ezen a végen: a homlokfelület megmarad, és a műveleten egy megjegyzés megnevezi az érintett véget. Ahol az előgyártmány a modellel együtt ér véget, vagy egy szerszámátmérővel vagy kevesebbel nyúlik túl rajta, a homlokfelületet a tengelyig megmunkálja. Az előgyártmányt ugyanolyan hosszúra készítse, mint a valódi rudat, hogy a CamCraft lássa az ott lévő anyagot, és a programot üresjárati próbafutással ellenőrizze. Ezt a szabályt egyetlen beállítás sem változtatja meg.

A Rotary Offset minden forgácsoló szinthez a forgótengely két fordulatát használja. A mellékelt microARC 4 fájl nem ad meg A mozgástartomány-korlátot, és megengedi az A érték folyamatos számolását. A korábbi, -360..360 mozgástartomány miatti elutasítás már nem érvényes. Egyéni gépfájl megadhat A mozgástartományt; a posztprocesszor elutasítja az ezen a korláton túli értéket. Ez nem ellenőrzi egy valódi gép vezérlőbeállításait, kábeleit vagy befogókészülékeit.

<a id="a-rotary-on-the-right-side-of-the-table"></a>

## Forgótengely az asztal jobb oldalán

A bemutató példák ([indexelt](@/guide/getting-started/first-4axis-part.md) és [folyamatos](@/guide/getting-started/first-continuous-4axis-part.md)) a tokmányt a -X végre teszik: az X0 a rúd szabad homlokfelületén van, a rúd pedig a -X irányba nyúlik. A microARC 4 az asztal jobb oldalán is elhelyezhető. Ekkor a tokmány a +X végen van, a rúd pedig az X0-tól a +X irányba nyúlik. Ami változik:

1. **Gépfájl.** A forgótengely `axis` vektorának előjele adja meg az A forgásirányát (`assets/machines/AGENTS.md`). A jobb oldalon az egység a két végét felcserélve áll, ezért a pozitív A a gép +X tengelye körül az ellenkező irányba forgatja az alkatrészt. Szerelje fel a **Tormach 770MX + microARC 4 (right side)** gépet (`tormach-770mx-microarc4-right.mch`). Ez a bal oldali `tormach-770mx-microarc4.mch` fájl, `"axis": [-1.0, 0.0, 0.0]` beállítással a gép `arc4` nevű gépelemén. A Tormach posztprocesszor ennél a fájlnál ellentétes előjellel írja ki az A szavakat: a 90 fokos billentés `G0 A-90` formában kerül posztolásra (ezt a `crates/app/tests/tormach_fourth_axis.rs` fájlban lévő `a_reversed_a_vector_posts_the_angle_negated` teszt rögzíti). Ne pusztán az asztal oldala alapján döntsön: az alábbi MDI-ellenőrzés alapján döntsön.
2. **Az alkatrész tájolása.** A rúd szabad véglapja kerüljön a G54 X0 pontba, a tokmány felőli vége pedig +X irányba. Y0 és Z0 ugyanúgy az A tengely középvonalán marad, mint eddig. A modellt és az előgyártmányt úgy helyezze el, hogy a rúd X0-tól +X irányba nyúljon, ahogyan a gépen is áll. A Rotary Parallel megmunkálatlanul hagyja a modell tokmány felőli véglapját (ez most a +X vég), ha az előgyártmány egy szerszámátmérőnél többel túlnyúlik rajta; a műveletnél lévő megjegyzés megnevezi ezt a véget. Az előgyártmány legyen olyan hosszú, mint a valódi rúd.
3. **Ellenőrizze a gépen az A tengely forgásirányát.** MDI módban, a szerszámot jó messzire eltávolítva, futtassa a `G0 A90` utasítást A0 helyzetből. Ha a gép eleje (-Y) felé néző oldal kerül felülre, használja a `tormach-770mx-microarc4.mch` fájlt. Ha a hátsó oldal (+Y) kerül felülre, használja a jobb oldali fájlt. Módosítás után futtassa újra a posztprocesszort. Ne futtassa a programot, amíg ez az ellenőrzés nem sikerül.

**Mit ad a posztprocesszor.** Az [indexelt megmunkálás bemutatójának](@/guide/getting-started/first-4axis-part.md) alkatrésze, végeit felcserélve a jobb oldalra fordítva és a jobb oldali fájllal, a bal oldali programot adja úgy, hogy minden X, Y, I és J szó előjele megváltozik. A Z szavak nem változnak. A bal oldali A szavak: `G0 A-90`, `G0 A0`, `G0 A90`, `G0 A180`, `G0 A0`. A jobb oldalon ugyanezek, de a rúd alatti lapnál `G0 A-180` jön ki. Ez ugyanaz a helyzet, mint az A180, de A90-ből a forgótengely az ellenkező irányba 270 fokot fordul, nem 90 fokot. Minden indexelés előtt Z a `G53 G0 Z0` helyzetben van. Ezt a `the_first_4axis_part_on_the_right_side_posts_the_turned_program` teszt (`crates/app/tests/first_4axis_part_right_side.rs`) rögzíti.

Ezen az oldalon még nincs szimulátoros eredmény jobb oldali programra, és olyan PathPilot-beállításra sem, amely szintén megfordítja az A tengelyt. Ha ilyen beállítást ad meg a vezérlőn, az A kétszer fordul meg (egyszer a posztprocesszorban, egyszer a vezérlőben), ezért a kettő közül csak az egyiket használja, és igazolja a helyességét a fenti MDI-ellenőrzéssel és egy üresjárati fogással.

## Recept: tengely simítása A asztalon

1. Töltse be a Doosan DNM vagy a microARC 4 gépet és annak posztprocesszorát.
2. Importálja a tengelyt úgy, hogy a tengelyvonala X irányú legyen, és a nullponteltolást a forgótengely középvonalára helyezze.
3. A nagyoláshoz adja hozzá a **Rotary Offset** műveletet: állítsa be a radiális **Stepdown** értéket, valamint a felső és az alsó pozíciót.
4. Adja hozzá a **Rotary Parallel** műveletet a gömbvégű szerszámmal, Cusp height 0.05 értékkel, nulla előre- és oldalirányú billentéssel.
5. Futtassa le mindkettőt, és ha vannak elutasítások, olvassa el őket. Futtassa a posztprocesszálást a Doosan posztprocesszorral.

Ha ugyanazokkal a fogásokkal szeretne nagyolni, amelyek az alkatrészt simítják, a Rotary Offset helyett egy Rotary Parallel műveletet használjon, annak Passes lapján állítson be **Stepdown (radial)** értéket, a simításhoz pedig **Stock to leave** értéket. A művelet ekkor szintekben veszi a fogásokat, az előgyártmány külső sugarától a ráhagyásig lefelé, és kihagyja azokat a mozgásokat, amelyek csak üresjáratban futnának. Fejezze be egy második, fogásmélység nélküli Rotary Parallel művelettel. Lásd: [Stepdown on Rotary Parallel](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-parallel).

<a id="rotary-flow"></a>

## Rotary Flow

Válassza a **Rotary Flow** elemet az asztali alkalmazás **Multi-axis** csoportjában, vagy hozzon létre egy `rotary_flow` műveletet MCP-n keresztül. Használjon gömbvégű szerszámot, és jelöljön ki vezetőláncokat a modellen. Két lánc egy sávot határol; három vagy több lánc esetén egymást követő sávok megmunkálása történik. Egyetlen csavarvonalú lánc teljes körülfordulást is meghatározhat. A művelet a gömb által bejárt teret ellenőrzi az alkatrészhez képest. A tengelyre vonatkozó vezérlőelemeket, beállításokat és elutasításokat a [Rotary Flow referencia](@/guide/multi-axis/operations-multiaxis.md#rotary-flow) írja le.

Ha nem kör keresztmetszetű alkatrészt (oválist, karéjosat, lapátot) szeretne rúd előgyártmányból nagyolni, állítson be **Stepdown (radial)** értéket a Passes lapon. A művelet ekkor ugyanazt a mintát szintekben forgácsolja, mindegyik szintet egy fogásmélységgel a felette lévőn belül tartva, az előgyártmány külső sugarától a ráhagyásig lefelé, és kihagyja azokat a mozgásokat, amelyek csak üresjáratban futnának. Az a sáv, amely nem fedi le a teljes előgyártmányt, falat hagy maga mellett, amelybe egy mély szinten a szerszám szára beleütközhet: ilyenkor a verify ellenőrzés letiltja a posztprocesszálást. Ezután fejezze be egy második, fogásmélység nélküli Rotary Flow művelettel. Lásd: [Stepdown on Rotary Flow](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-flow).

<a id="rotary-guided"></a>

## Rotary Guided

Válassza a **Rotary Guided** elemet az asztali alkalmazás **Multi-axis** csoportjában, a Rotary Flow mellett, vagy hozzon létre egy `rotary_guided` műveletet MCP-n keresztül. Használjon gömbvégű szerszámot, és jelöljön ki a modellen egy vagy több vezetőláncot, például egy csavart rúd egyik hornyának élét. Minden fogás egy irányban halad végig az alkatrész hosszán, a vezetőkhöz hasonlóan hajolva: a vezetők irányítják a fogásokat, de nem határolják a területet. A fogások teljes körben lefedik az alkatrészt; a Passes lapon lévő **Axial window** a tengely mentén korlátozza őket.

Kidolgozott recept olyan rúdhoz, amelynek csavarodási iránya megváltozik:

1. Fogja fel a rudat az A tengelyre úgy, mint a Rotary Parallel esetében, kerek előgyártmánnyal körülötte.
2. Adja hozzá a **Rotary Guided** műveletet gömbvégű szerszámmal (például 6 mm-es gömbvéggel).
3. A Geometry lapon jelölje ki az egyik horony élláncait: azokat az éleket, amelyek a rúd mentén a fogások irányában futnak, ne a végeken lévő hurkokat (azokat a Rotary Flow használja). A Ctrl+kattintás hozzáadja a horonyél egyes darabjait, a címkéken pedig **Guide 1** olvasható. Ahol az első lánc nem ér el a tengely mentén, jelöljön ki egy második láncot a **Guide 2** számára; a tengely mentén egymást átfedő vezetőknek azonos módon kell csavarodniuk, különben a művelet elutasítja és megnevezi őket.
4. Állítsa be a **Cusp height** értéket (vagy egy megadott **Stepover** értéket), és ha a hossznak csak egy részét akarja megmunkálni, az **Axial window** értéket.
5. Kattintson a Generate gombra. A megjegyzések megadják, hol változik meg a csavarodás iránya; az A tengely ott irányt vált. A posztprocesszáláshoz használja a Tormach PathPilot posztprocesszort: ezt a posztprocesszort rögzíti ennek a művelettípusnak a referenciaprogramja (golden) és a katalóguseset.

Ha a simítás előtt ugyanazokkal a fogásokkal szeretné nagyolni a rudat, egy első Rotary Guided művelet Passes lapján állítson be **Stepdown (radial)** értéket, a simításhoz pedig **Stock to leave** értéket. A művelet szintekben veszi a fogásokat, mindegyik szintet egy fogásmélységgel a felette lévőn belül tartva, az előgyártmány külső sugarától lefelé, és kihagyja az üresjáratot. Ehhez szükséges a felfogás előgyártmánya és egy középen is forgácsoló gömbvégű maró. Ezután fejezze be egy második, fogásmélység nélküli Rotary Guided művelettel. Lásd: [Stepdown on Rotary Guided](@/guide/multi-axis/operations-multiaxis.md#stepdown-on-rotary-guided).

A program név szerint megjelölve elutasítja a következőket: a tengely mentén visszaforduló véghurkot vagy más vezetőt, az egy pozícióban egymásnak ellentmondó két vezetőt, a sík végű szerszámot, valamint a megadott előre- vagy oldalirányú billentést. A beállítások és a teljes lista a [Rotary Guided referenciában](@/guide/multi-axis/operations-multiaxis.md#rotary-guided) található.

## Nincs megvalósítva

- 2D műszaki rajz (gravírozott szöveg vagy minta) feltekerése egy hengerre. Az Engrave és a Trace sík felületeken vesz fogást; egyetlen művelet sem teríti rá a műszaki rajzot egy forgótengelyre.
- Inverz idejű előtolás tetszőleges forgótengely-konfigurációkhoz. A Tormach és a Haas folyamatos módjai az X körül forgó A asztalt fedik le.
- Beállítás a Rotary Parallel tengelyirányú korlátozásához. Egyedül az előgyártmány dönti el, hogy melyik véglap marad megmunkálatlanul.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fcontinuous-4-axis.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fcontinuous-4-axis.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
