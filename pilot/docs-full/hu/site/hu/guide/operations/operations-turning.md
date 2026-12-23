+++
title = "Esztergálási műveletek"
description = "Minden esztergálási típushoz egy szakasz: mire való, a fő beállításai és alapértékei, a használt szerszám, és a leggyakrabban előforduló elutasítások."
weight = 4
aliases = ["guide/operations-turning/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/operations/operations-turning.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Ez az oldal a [műveletek](@/guide/operations/_index.md) menüszalagjának **Turning** csoportjában található típusok referenciája: Oldalazás, Profilnagyolás, Profilsimítás, Horonynagyolás, Horonysimítás, Leszúrás, Menetvágás, Letörés, Kúp, Többfogásos, Alakos esztergálás és Furatesztergálás. A menüszalag esztergán vagy eszterga-maró (hajtott szerszámos) dokumentumban jeleníti meg őket. Magukról a lapfülekről lásd azt az oldalt; arról, hogy általában mit jelent az elutasítás, lásd: [Az elutasítások értelmezése](@/guide/reference/refusals.md).

> **A „mill-turn” két jelentése.**
>
> - **Mill-turn (hajtott szerszámos)**: eszterga vagy többfeladatos, esztergálásra szolgáló központ, amely a revolverfejében lévő hajtott szerszámokkal mar is, általában C tengellyel és néha Y tengellyel. Ezt a géptípust nevezi a CamCraft **Mill-turn** típusnak: ez a beépített `millturn.mch` (Multitasking 5-axis) és a menüszalag **Mill-turning** lapfüle.
> - **Esztergálás marógépen**: esztergaként használt marógép. Az alkatrész a marógép orsójában forog, az esztergakések az asztalon állnak, és minden szerszámnak saját nullponteltolása van. Ez a felfogási mód MCP-n keresztül érhető el, a #2580 alatti kutatás alapján. Engedi az esztergálást és a középen végzett fúróműveletet (Drill), de elutasítja a marást és a keresztfuratok fúrását. A teljes felhasználói felület és posztolási munkafolyamat még nem érhető el.
>
> Ebben az útmutatóban a „mill-turn” mindig a hajtott szerszámos típust jelenti.

A hosszak mm-ben (hüvelykes dokumentumban hüvelykben), az előtolások mm/min (in/min) egységben értendők. Az alábbi alapértékekkel indul egy frissen létrehozott művelet: előtolás 1200, bemerülési előtolás 300, biztonsági távolság 25 az előgyártmány teteje felett, az alkatrész felső Z szintje (Top of Part Z) a modell tetején, az alsó magasság (az alkatrész alsó Z szintje, Bottom of Part Z, vagy a leszúrási sík Z szintje, Parting Plane Z) a modell alján, és tűrés 0.05. Az oldalazás a kivétel: az előgyártmány tetején kezd, és oldalazva halad lefelé a modell tetejéig. Az a művelet, amelynek a típusát megváltoztatták, megtartja a már meglévő számértékeit.

A kék a művelet mozgását, a szaggatott narancssárga a ráállást és a visszahúzást, a szürke a munkadarabot mutatja. Ezek a vázlatok nem generált NC-pályák, és nincs méretarányuk.

## Ami minden esztergálási típusban közös

**Kezdő- és kilépési pontok.** Az esztergálási típus a tengelye körül körbeforgatott modellből dolgozik: a határa az esztergált profil saját körvonala, a két magasság között leolvasva, a határolás (Boundary) beállításai pedig nem érvényesek. A Menetvágás kivételével minden típusnál megadható egy **Start point** és egy **Exit point** a Geometry lapfülön, mindkettő egy-egy pont az eszterga (Z, X) síkjában (MCP: `picks`, ahol minden kijelölés megadja a saját `z` értékét, a sugár pedig az esztergálási tengelytől értendő). Az első fogás a kezdőpontban indul, az utolsó fogás pedig a kilépési pontban távozik. Ha nincs megadva pont, a pálya ugyanaz, mint korábban. A Menetvágás megtartja a saját indítási szabályát. A nem használható pontot a program elutasítja, és az üzenet megnevezi a műveletet és a pontot:

- Oldalazás, Profilnagyolás, Profilsimítás, Letörés, Kúp és Többfogásos (a csúcssugaras lapkás típusok): a pontnak anyagon kívül, szabad térben kell lennie, a hozzá vezető és tőle induló gyorsmenet nem keresztezheti a rudat, a pont és a fogás közötti előtolásos mozgásnak pedig távol kell tartania a lapkacsúcsot az alkatrésztől. A lehetetlen pontot a program elutasítja, és az üzenet megnevezi.
- Horonynagyolás és Horonysimítás: a pengére vonatkozó szabály a penge szélességét vizsgálja, nem egyetlen kört. A program mindezeket elutasítja: a rúd sugarán belül, vagy a rúd szabad vége előtt a penge szélességének felével lévő pontot; a rudat keresztező gyorsmenetet; az olyan előtolásos mozgást, amelynek sávja érinti az alkatrészt a ráhagyással együtt (így a penge egyik oldala áthaladna egy horony falán); az olyan előtolásos mozgást, amely nem a penge hossza mentén érkezik; valamint a pontot olyan pengepályán, amelyben ív van.
- A Leszúrás megtartja a vágási rés közepét, a penge mindkét oldalát és a kiválasztott darabot; a vágási rés végső ellenőrzése a teljes pályán lefut. Az Alakos esztergálás megtartja a koronaprofilt és a radiális fogást minden völgynél, a Z irányú váltás pedig a kiválasztott sugáron, szabad térben, üresjáratban történik. A Furatesztergálás a központosított lapkacsúcs és a fal közötti radiális megközelítésen vagy eltávolodáson sugárértéket fogad el, a központosított csúcs sugarán pedig Z értéket az axiális útvonal mentén. A Furatesztergálás a lapkacsúcsot, a fejet és a szárat az alkatrészhez, a nyers előgyártmányhoz és az elkészült fogásokhoz képest ellenőrzi, és elutasítja azt az átlós útvonalat, amelyet nem tud igazolni. A teljes lapka ellenőrzése kiterjed a rögzített befogókészülékekre és a forgó pofákra is, és a posztolás az aktuális befogókészülék-elhelyezéssel szemben megismétli azt. Egy helyi váll mellett a kijelölés elutasításra kerülhet, mert a külső típusok biztonsági távolság szerinti burkolója óvatosan (konzervatívan) van meghatározva.

**A szerszám.** Minden művelettípus ellenőrzi a saját szerszámfajtáját: az Oldalazás, a Profil nagyolás, a Profil simítás, a Letörés, a Kúpesztergálás és a Többfogásos esztergálás esztergalapkát vár; a Horony nagyolás, a Horony simítás és a Leszúrás beszúrókést; a Menetesztergálás menetlapkát; az Alakesztergálás idomkést; a Furatesztergálás kiesztergáló rudat. A nem megfelelő szerszámot a program elutasítja, és az üzenetben megnevezi ("'<tool>' is a <kind>; a <operation> operation cuts with a ..."). A lapka csúcssugarát, a penge szélességét, a menetlapka szélességét és profilszögét, valamint az idomkés sávszélességét és koronasugarát a szerszámon kell beállítani, nem a műveleten.

**Az orsótengely.** Az eszterga minden átmérőt a világ Z-tengelye körül programoz, a nullponteltoláson keresztül. Azt az alkatrészt, amelynek tengelye a posztprocesszor által leírható mértéknél jobban dől el a világ Z-tengelyétől, vagy esik távol az origótól, a program elutasítja, a generálás előtt és a posztprocesszornál is: "the part's axis of revolution is not the lathe spindle: it leans ... degrees off world Z ...; align the part's axis with world Z and move the work offset onto it".

**Forgácsolási sebesség és fordulatonkénti előtolás.** Az esztergalapka, a beszúrókés, az idomkés és a kiesztergáló rúd megadhat esztergálási adatokat a szerszámoldalon: **Surface speed** (m/min, collos dokumentumban ft/min), **Feed per rev** (mm/rev) és saját **Max rpm** értéket. Ha ez meg van adva, a Menetesztergálás kivételével minden esztergálási művelettípus állandó forgácsolási sebességet (G96) ad ki a programba; ha nincs, a szerszám fordulatszáma kerül a programba (G97). A Menetesztergálás mindig állandó fordulatszámmal fut: a szinkronizált fogáshoz erre van szükség. Az Előtolások fül javaslata az előgyártmány forgási átmérőjét olvassa be; alkalmazva beállítja azokat a mm/min előtolásokat, amelyek a táblázat fordulatonkénti előtolásaként kerülnek a programba.

**A fordulatszám felső korlátja.** A felfogás megadhatja a tokmány vagy a patron névleges legnagyobb fordulatszámát (a munkadarab-befogás sora a Felfogások oldalon). Az állandó forgácsolási sebességnél a fordulatszámot a gép, a szerszám és e korlát közül a legkisebb érték korlátozza. Az ezt meghaladó, állandó fordulatszámú szakaszt a posztprocesszor elutasítja, és soha nem korlátozza csendben: "<op>: turns the work at ... rpm (G97), over setup '...''s workholding maximum of ... rpm - lower tool ...'s rpm or state the chuck's real rating".

**A szerszámtartó.** Az esztergán befogott szerszám testét a program minden mozgásnál ellenőrzi az előgyártmány adott pillanatbeli állapotához képest; az anyagot csak a forgácsoló rész érintheti.

**Nem a munkadarab-orsón.** Az eszterga-posztprocesszor az esztergálási művelettípusoknál és az orsótengelyen végzett Fúró műveletnél forgatja a munkadarabot. Az eszterga-posztprocesszorra küldött marási művelettípust a program elutasítja ("a <kind> operation would be posted on the work spindle
- ..."), kivéve, ha a pályája C szöget ad meg: ez hajtott szerszámos megmunkálás, amelynél a szerszám forog, a munkadarabot pedig a C tengely tartja.

## Oldalazás

<!-- catalog:examples:start -->
**Példák**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-facing" /> }} ![Egy forgó rúd végét oldalazó, sugárirányú fogások oldalnézete.](../../../operation-paths.svg#Facing)

**Mire való:** a rúd végének oldalazása a tengelyre merőlegesen, az alkatrész tetejétől az oldalazási síkig lépésenként haladva. A vég megtisztításához válassza profilozás előtt; a profil-művelettípus a rúd mentén esztergál, nem a rúd végén keresztben.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Oldalazási sík Z | 25 az előgyártmány teteje felett / az előgyártmány teteje / a modell teteje |
| Magasságok | Fogásmélység (axiális fogásvétel lépcsőnként) | 0.5 |
| Fogások | Tűrés | 0.05 |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

A fogásmélységnek a lapka csúcssugarának kétszerese alatt kell maradnia, különben a lépcsők között borda maradna.

**Gyakori elutasítások:** "a stepdown of ... is past the nose's reach ... - tighten the stepdown"; "facing is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot face"; "nothing to face - the facing plane stands at or above the top of both the part and its stock"; "the facing ladder would run ... stations - the stepdown is far too fine ...".

## Profil nagyolás

<!-- catalog:examples:start -->
**Példák**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-rough" /> }} ![Egymást követő nagyoló fogások oldalnézete egy esztergált profil külső oldalán.](../../../operation-paths.svg#ProfileRough)

**Mire való:** a külső profil nagyolása sugárirányú lépcsősoron lefelé haladva, ráhagyást hagyva a simító fogásnak. Válassza a Profil simítás előtt; ha a nagyolást és a simítást egy műveletben szeretné elvégezni, válassza a Többfogásos esztergálást.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Magasságok | Fogásmélység (sugárirányú héj lépcsőnként) | 0.5 |
| Magasságok | Ráhagyás | 0.25 |
| Fogások | Tűrés | 0.05 |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

A szerszám az ablak egyik végén bemerüléssel lép be, a másik végén pedig kicsúszik.

A Profil nagyolás elfogadja az olyan forgásalkatrészt, amelyen kúp és derékszögű vállak vannak. Az a generálás, amely egy ilyen modellt azért utasított el, mert a normálisainak nem volt közös forgástengelye, most a szokásos távolságtűrésen belül újrailleszti a lapnormálisok közös pontját, és csak akkor használja az újraillesztést, ha minden eredeti érintkezés a tűrésen belül marad. Az irányellenőrzés és az elutasítási ellenőrzés megtartja a határértékeit, és a nagy, tengelyen kívüli kitüremkedést tartalmazó alkatrészt a program továbbra is elutasítja, az üzenetben megnevezve.

**Gyakori elutasítások:** "a stepdown of ... is past the nose's reach: a ball of radius ... clears a shell ... thick ... - tighten the stepdown"; "stock to leave of ... is stock to remove - the finish pass owns the profile itself ..."; "nothing to turn - the height window holds no length of the bar"; "the roughing ladder holds no rung"; "the roughing ladder would run ... radial rungs - the stepdown is far too ...".

## Profil simítás

<!-- catalog:examples:start -->
**Példák**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-profile-finish" /> }} ![Egy esztergált profil mentén haladó egyetlen simító fogás oldalnézete.](../../../operation-paths.svg#ProfileFinish)

**Mire való:** a lapka csúcsának egyetlen végigfutása a kész profil mentén. Válassza a Profil nagyolás után (vagy olyan előgyártmány esetén, amely már közel van a mérethez).

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

Nincs fogásmélység: a minta egyetlen végigfutás.

**Gyakori elutasítások:** "profiling is an arc, not a line - a nose radius of ... is a mathematical point, and a point cannot ride a profile"; "nothing to turn - the height window holds no length of the bar"; "the turned profile has nothing to ride".

## Horony nagyolás

<!-- catalog:examples:start -->
**Példák**

- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-rough" /> }} ![A beszúrókés egymást követő bemerüléseinek oldalnézete egy horony szélességében.](../../../operation-paths.svg#GrooveRough)

**Mire való:** horony kimunkálása beszúrókéssel, bemerülésről bemerülésre, ráhagyást hagyva a falakon és a fenéken. A Profil nagyolás helyett ezt válassza, ahol a profil alászúrt (olyan horony, amelyet a csúcssugaras lapka nem ér el); a befejezést Horony simítás művelettel végezze.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Magasságok | Fogásmélység | 0.5 |
| Magasságok | Ráhagyás | 0.25 |
| Fogások | Tűrés | 0.05 |
| Előtolások | Bemerülési előtolás | 300 |

A penge szélessége adja a vágásrést: a hornyot az ablakon keresztül, középpontonként vett fogások munkálják ki.

**Gyakori elutasítások:** "the window is ... long and the blade ... wide - narrower than the blade: a groove cannot fit where it was asked"; "a blade of width ... cuts no band ..."; "stock to leave of ... is stock to remove - the floor is the floor; negative leave is not a thing"; "grooving needs a positive stepdown"; "the center sweep would run more than ... passes - the blade is far too narrow for the window ...".

## Horony simítás

<!-- catalog:examples:start -->
**Példák**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-groove-finish" /> }} ![A beszúrókés kész horonyfenékig tartó bemerüléseinek oldalnézete.](../../../operation-paths.svg#GrooveFinish)

**Mire való:** középpontonként egy bemerülés a horony fenekéig, ráhagyás nélkül. Válassza a Horony nagyolás után.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Előtolások | Bemerülési előtolás | 300 |

**Gyakori elutasítások:** a Horony nagyolás ablakra és pengére vonatkozó elutasításai, valamint a "nothing to groove - the height window holds no length of the bar".

## Leszúrás

<!-- catalog:examples:start -->
**Példák**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
- [turning/groove-part-off](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/groove-part-off)
<!-- catalog:examples:end -->

{{ <icon name="op-part-off" /> }} ![Az orsótengely felé tartó egyetlen sugárirányú leszúrási pálya oldalnézete.](../../../operation-paths.svg#Part)

**Mire való:** a kész alkatrész leszúrása a rúdról beszúrókéssel, a leszúrási síkban. A lépcsősor a rúd teljes magasságán halad lefelé, és az utolsó lépcső a csúcsot a tengelyre viszi. Utolsóként válassza.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Leszúrási sík Z | 25 az előgyártmány teteje felett / a modell alja |
| Magasságok | Fogásmélység (sugárirányú fogásvétel lépcsőnként) | 0.5 |
| Fogások | Tűrés | 0.05 |
| Fogások | Az alkatrész | Levágott darab |
| Fogások | Hátoldali előgyártmány-ráhagyás | 0 |
| Előtolások | Bemerülési előtolás | 300 |
| Rúdadagoló | Rúd betöltése a fogás előtt / Rúd előretolása | ki / Adagoló ütközője |
| Rúdadagoló | Alkatrész kirakása a fogás után / Átadás a segédorsóra | ki / ki |
| Rúdadagoló | Tapintó mérési kerete | Ki |

A **The part is** azt választja ki, hogy melyik darab a kész alkatrész. A **Cut-off piece** a szabad végről levágott darabot tartja meg. A **Chuck piece** a tokmányban lévő darabot tartja meg, és egy csonkot vág le a szabad végről. A teljes vágásrés a leszúrási sík hulladék felőli oldalán marad.

A **Back stock** az egész vágásrést eltolja a leszúrási síktól. Az alkatrész a homlokfelületén ennyi anyagot tart meg egy későbbi oldalazó fogáshoz. Nulla érték esetén a penge oldala a síkra kerül.

A Rúdadagoló fül nem alakít szerszámpályát: azt adja meg, hogy a posztprocesszált program mit jelez a fogás körül. A **Transfer to sub-spindle** beállítást a programkapu elutasítja olyan gépen, amely nem ad meg második orsót. A **Probe budget** a kész alkatrész mérését adja ki a programba, és visszatartja a posztprocesszálást, ha az anyag ennél a keretértéknél jobban áll a modell fölé.

**Gyakori elutasítások:** "nothing to part - the parting plane stands off the end of the bar"; "nothing to part - the parting plane stands in the air past the bar's top"; "parting needs a positive stepdown".

## Menetesztergálás

<!-- catalog:examples:start -->
**Példák**

- [turning/cone-thread](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/cone-thread)
<!-- catalog:examples:end -->

{{ <icon name="op-threading" /> }} ![Szinkronizált, csavarvonalas menetesztergáló fogások nézete egy forgó rúdon.](../../../operation-paths.svg#Threading)

**Mire való:** modellezett menet (körbeforgatott V szelvény) egyélű esztergálása menetlapkával, növekvő mélységű fogásokban. Minden fogás a tokmány felé halad.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Fogások | Menetemelkedés | 2 |
| Fogások | Mélység | 1.08 |
| Fogások | Fogásvétel | 0.4 |
| Fogások | Menetirány | Jobbmenet |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

A V szöge a szerszámból (annak profilszögéből) származik, nem a műveletből. A jobbmenet M03 mellett kerül a programba; a balmenet M04 mellett, és ez utóbbinál a lapkát fordított forgásirányhoz kell felszerelni. A Menetesztergálás állandó fordulatszámot (G97) ad ki a programba.

A **Repeat each depth** (a Passes lapon alapértelmezés szerint ki van kapcsolva) minden nagyolási fogást megismétel ugyanazon a mélységen, menetoldalon és csavarvonal-fázisban. A simítási fogásokat és a menettőnél végzett kiszikráztató fogásokat nem ismétli meg. A G32/G33 kimenet tartalmazza ezeket az ismételt fogásokat; a Fanuc és a Tormach PathPilot G76 ciklusai elutasítják ezt az opciót, mert ezek a ciklusok minden nagyolási mélységen csak egyszer vesznek fogást.

A Fanuc **G76** posztprocesszor-opcióval a simítási ráhagyás és a kiszikráztató fogások száma az ellenőrzött fogásokat írja le. Az alapértelmezett metrikus menet most `R0.4` értéket ír ki `R0` helyett, hogy elkerüljön egy többlet teljes mélységű fogást. Az alapértelmezett kimenet továbbra is a G32. A G76 elutasítja a váltakozó fogásvételt, az egyfogásos menetet, valamint az olyan kétszeres menetoldalszöget, amely nem 0, 29, 30, 55, 60 vagy 80 fok. Elutasítja azt a kerekített szavakból álló fogásbeosztást is, amely nem egyezhet az ellenőrzött fogásszámmal. Ezek szoftveres ellenőrzések; a Fanuc menetoldal menti G76 viselkedését még próbafuttatással kell ellenőrizni a vezérlőn. Megmunkálás előtt olvassa át a programot, és győződjön meg a vezérlő ciklusának működéséről.

A menetszámító mag elutasítja azt a menetemelkedést, mélységet vagy fogásvételt, amely nem véges vagy nem pozitív, valamint azt az előtolást vagy bemerülési előtolást, amely nem véges, és az üzenetben megnevezi a hibás értéket. Ezekhez nem ír ki mozgásokat.

**Gyakori elutasítások:** "nothing to thread - no valley ... down from the bar's surface stands in the window: threading cuts a MODELED thread ..." (nincs mit menetelni: a rúd felületétől lefelé nincs völgy az ablakban; a menetvágás MODELLEZETT menetet munkál meg); "a ... wide insert does not fit a ... pitch - the V is wider than the groove it was asked to cut ..." (a váltólapka túl széles a menetemelkedéshez: a V szélesebb, mint a kimunkálandó horony); "a thread ... deep on a bar of ... crest radius runs past the axis ..." (az ilyen mély menet ezen a rúdon túlnyúlik a tengelyen); "a thread ... deep within its own tolerance ... has no valley that can be told from its crest - deepen the thread or tighten the tolerance" (a menet mélysége a saját tűrésén belül van, ezért a völgye nem különböztethető meg a csúcsától; mélyítse a menetet, vagy szűkítse a tűrést); "the bar's axis stands ... degrees off the spindle ..." (a rúd tengelye szöget zár be az orsó tengelyével); "the thread would run more than ... turns ..." (a menet a megengedettnél több fordulatból állna); "threading needs a positive pitch" (a menetvágáshoz pozitív menetemelkedés szükséges; illetve mélység vagy fogásvétel).

## Letörés

<!-- catalog:examples:start -->
**Példák**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-chamfering" /> }} ![Egy modellezett letörésen keresztülhaladó esztergálási fogás oldalnézete.](../../../operation-paths.svg#Chamfering)

**Mire való:** a modellen már meglévő letörés követése megadott szögben, esztergálási váltólapkával. Akkor válassza a Profile Finish helyett, ha egyetlen modellezett kúpon akar önállóan, szűk ablakon belül fogást venni.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Fogások | Szög a hengerhez képest | 45° |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

**Gyakori elutasítások:** "the model is not a ...-degree chamfer in this window - its skin stands ... off the authored cone at station ... ; model the face or narrow the window to it" (a modell ebben az ablakban nem a megadott szögű letörés: a felszíne az adott helyen eltér a megadott kúptól; modellezze le a lapot, vagy szűkítse rá az ablakot); "a chamfer of ... degrees is a face - facing is its own kind" (az ilyen szögű letörés homloksík; az oldalazás külön művelettípus); "a chamfer of ... degrees is a cylinder - the kind only speaks a cone ..." (az ilyen szögű letörés henger; ez a típus csak kúpot kezel).

## Kúp

<!-- catalog:examples:start -->
**Példák**

- [turning/taper-finish](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/taper-finish)
<!-- catalog:examples:end -->

{{ <icon name="op-taper-turning" /> }} ![Egy modellezett kúp mentén haladó esztergálási fogás oldalnézete.](../../../operation-paths.svg#TaperTurning)

**Mire való:** két megadott átmérő közötti modellezett kúp követése esztergálási váltólapkával.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Fogások | Alsó átmérő / Felső átmérő | 20 / 16 |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

Az átmérők olyan vállalások, amelyeket a modellnek a tűrésen belül teljesítenie kell.

**Gyakori elutasítások:** "the model is not the authored cone - its skin stands ... off the taper line at station ... ; rough the bar near it or profile the cone into the model" (a modell nem a megadott kúp: a felszíne az adott helyen eltér a kúp vonalától; nagyolja a rudat a közelébe, vagy modellezze bele a kúpot a profilba); "a diameter of ... is not a size - the taper's ends stand on the axis or ..." (az átmérő nem érvényes méret: a kúp végei a tengelyen vannak, vagy ...); "a taper that stands on the axis at both ends is a line, not a part ..." (az a kúp, amelynek mindkét vége a tengelyen van, vonal, nem alkatrész).

## Többfogásos esztergálás

<!-- catalog:examples:start -->
**Példák**

- [turning/contour-finishes](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/contour-finishes)
<!-- catalog:examples:end -->

{{ <icon name="op-multipass-turning" /> }} ![Egy esztergált profil mentén haladó nagyolási és simítási fogások oldalnézete.](../../../operation-paths.svg#MultiPassTurning)

**Mire való:** a külső profil nagyolása és simítása egyetlen műveletben: a Profile Rough lépcsőzetes fogássora, majd a simítási áthaladások, amelyek elosztják egymás között a meghagyott anyagot. Akkor válassza a Profile Rough és a Profile Finish párosa helyett, ha egy szerszám végzi mindkettőt.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Fogások | Fogásmélység | 0.5 |
| Fogások | Ráhagyás | 0.25 |
| Fogások | Simítási fogások | 3 |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

**Gyakori elutasítások:** "multi-pass turning with no finishing ride leaves the stock standing - the finish owns the profile" (a simítási áthaladás nélküli többfogásos esztergálás meghagyja az előgyártmány anyagát; a profil a simítás feladata); "... finishing rides is a polishing sequence, not a turning program - the kind caps the ladders at 64" (ennyi simítási áthaladás már polírozási sorozat, nem esztergálási program; ez a típus korlátozza a fogássorok számát); a Profile Rough fogásmélységre és meghagyandó ráhagyásra vonatkozó elutasításai.

## Alakesztergálás

<!-- catalog:examples:start -->
**Példák**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-form-turning" /> }} ![Egy íves horonyba bemerülő alakos szerszám oldalnézete.](../../../operation-paths.svg#FormTurning)

**Mire való:** egy modellezett alak (íves fenekű, körbefutó horony) beszúrása olyan alakos beszúrószerszámmal, amelynek köszörült koronája megegyezik vele. Akkor válassza a Groove Rough helyett, ha a fenék olyan ív, amelyet a szerszám hordoz.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

Nincs beállítandó mélység: azt a modell adja meg, a korona pedig a szerszámból adódik.

**Gyakori elutasítások:** "nothing to form - no surface stands ... down from the bar in this window ..." (nincs mit alakra munkálni: ebben az ablakban a rúdtól lefelé nincs felület); "a crown of radius ... is no arc at all - a flat floor is a wide blade ..." (az ilyen sugarú korona nem is ív; a sík fenék széles beszúrólapka feladata); "a ... wide band is ground past the reach of its own ... crown ... grind narrower or crown shallower" (a sáv szélesebbre van köszörülve, mint ameddig a saját koronája elér; köszörülje keskenyebbre, vagy laposabb koronával); "the window holds ... formed surfaces - more than this kernel will program in one operation; split the window" (az ablakban több alakos felület van, mint amennyit ez a számítómag egy műveletben programozni tud; ossza fel az ablakot); "the crown that fits the valley at station ... stands on the axis or through it - that is a hole, and holes are boring work" (az adott helyen a völgybe illő korona a tengelyen van, vagy átér rajta; ez furat, a furatokat pedig kiesztergálni kell).

## Furat

<!-- catalog:examples:start -->
**Példák**

- [turning/bushing](https://github.com/NeoTech/Camcraft/tree/main/examples/catalog/turning/bushing)
<!-- catalog:examples:end -->

{{ <icon name="op-boring-turning" /> }} ![Egy meglévő furat falát követő kiesztergáló rúd oldalnézete.](../../../operation-paths.svg#BoringTurning)

**Mire való:** az alkatrészen már meglévő furat belső falának esztergálása olyan kiesztergáló rúddal, amely a csúcsával halad a falon. A modellen meglévő belső átmérőhöz válassza; ahol a modell a tengelyen tömör, ott elutasítja a műveletet, mivel a kiesztergálás nem végzi el a fúró munkáját.

| Lap | Beállítás | Alapértelmezés |
|---|---|---|
| Magasságok | Biztonsági távolság Z / Alkatrész teteje Z / Alkatrész alja Z | 25 az előgyártmány teteje felett / a modell teteje / a modell alja |
| Fogások | Tűrés | 0.05 |
| Előtolások | Előtolás / Bemerülési előtolás | 1200 / 300 |

A furat által tartott méret a rúd csúcssugarából adódik, amelyet a szerszámnál kell beállítani.

**Gyakori elutasítások:** "nothing to bore - no hole's air stands open in the window: at station ... the axis is solid metal, and drilling is not this op's promise" (nincs mit kiesztergálni: az ablakban nincs nyitott furatüreg; az adott helyen a tengelyen tömör fém van, a fúrás pedig nem ennek a műveletnek a feladata); "the window's bottom stands within the nose's reach of the hole's floor ..." (az ablak alja a szerszámcsúcs hatósugarán belül van a furat fenekéhez); "the window's top stands within the nose's reach of a ceiling ... lower top Z to at most ..." (az ablak teteje a szerszámcsúcs hatósugarán belül van egy felső határfelülethez; csökkentse a felső Z értéket a megadott értékre vagy az alá); "nothing to bore - the window holds no wall off the axis" (nincs mit kiesztergálni: az ablakban nincs a tengelytől távolabb eső furatfal).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Foperations%2Foperations-turning.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Foperations%2Foperations-turning.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
