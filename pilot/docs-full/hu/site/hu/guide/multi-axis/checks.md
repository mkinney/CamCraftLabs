+++
title = "A többtengelyes megmunkálás ellenőrzései"
description = "Elérés és mozgástartomány, a billentési tűrés, a szerszám és a szerszámtartó ütközése, az indexelési átfordulás, valamint hogy mi kerül elutasításra, és mi vált ki csak figyelmeztetést."
weight = 5
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/multi-axis/checks.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

Bármi, amit egy ellenőrzés nem biztonságosnak jelöl, megakadályozza a posztolást. Az alábbi ellenőrzések a többtengelyes megmunkálásnál futnak le. Mindegyik leírja, mire terjed ki, és mire nem.

## Gépellenőrzés: elérés és mozgástartomány tengelyenként

Mielőtt egy program posztolásra kerül, a gépellenőrzés minden művelet gyorsítótárazott mozgásait összeveti a felcsatolt gép fájljával, és problémánként egy mondatot ír ki. Billentett és forgótengelyes mozgásoknál ezeket jelzi:

- a mozgás billenti a szerszámot, de a gép nem ad meg billentő forgótengelyt;
- a mozgás olyan forgótengely-betűt vezérel, amelyhez a gép nem ad meg tengelyt;
- a parancsolt szög kívül esik az adott forgótengely mozgástartományán (a tartományt kiírja);
- egyetlen, X körüli forgótengely nem tudja elérni a beállási helyzetet, a szerszámtengely alapján megítélve;
- orsó C irányú elfordítása C tengely nélküli gépen, vagy a mozgástartományán kívül.

Ha a gép egy tengelyhez nem ad meg mozgástartományt, azt a tengelyt erre nem ellenőrzi ("the unstated-limit law" („a meg nem adott határ szabálya”)). Vesse össze a gépfájl számait a gép kézikönyvével. Ha a problémák száma meghaladja a jelentés felső korlátját, a többit csak megszámolja.

AC gépen a mozgástartomány miatti elutasítás a program eredeti mozgását nevezi meg, így megtalálhatja azt a szerszámpályában.

## Billentési tűrés

Az elérési szabályok a szerszámot akkor tekintik függőlegesnek, ha a +Z iránytól való dőlése 1e-9 radiánon belül van (`UPRIGHT_TILT_RAD`). Így a csak lebegőpontos zaj miatt billentett mozgás (körülbelül 1e-10 fok, amilyet egy elforgatott felfogás okozhat) függőlegesnek számít, és nem vált ki téves szerszámtartó-ütközést. Az ennél nagyobb, valódi dőlést az ellenőrzés a billentett szerszámokra vonatkozó eljárással kezeli.

## A szár, a szerszámtartó és a befogókészülék ütközése

A billentett mozgások mentén az ellenőrző modul minden mozgás beállási helyzetében megvizsgálja a szerszám szárát és szerszámtartóját a még le nem forgácsolt előgyártmányhoz és az alkatrészhez képest, valamint a befogókészülék sávjait a szerszámhoz képest. A találatot szárütközésként jelenti (mozgásonként egyszer). Az 5 tengelyes műveletek Shank avoid funkciója a jelentés előtt a Max tilt kúpon belül elmozdítja a beállási helyzetet az ilyen találatról.

A forgó A forgótengelyen futó Rotary Flow művelet többé nem kap téves "spindle housing strikes a fixture" (az orsóház befogókészüléknek ütközik) elutasítást, amikor a radiális beállási helyzet átlépi az A vonal egyenlítőjét.

## Lejátszás munkadarabot forgató forgótengelynél

Munkadarabot forgató forgótengellyel (például A asztallal) rendelkező gépen a szimuláció lejátszása a valódi kinematikát rajzolja ki. Az alkatrész, az előgyártmány és a munkadarab-befogás a megadott forgótengely vonala körül fordul. A szerszám függőleges marad. A korábbi verziók a saját csúcsa körül elfordítva rajzolták a szerszámot. Ez csak megjelenítési változás: egyetlen ellenőrzés sem olvassa. A lejátszás során az egyszerű előgyártmány-doboz helyén megjelenített, követett előgyártmány is együtt fordul a munkadarabbal, így a doboz, az alkatrész és a követett fogásokkal megmunkált előgyártmány egy vonatkoztatási rendszerben áll, ahelyett hogy az előgyártmány a helyén maradna, miközben az alkatrész fordul.

## Lejátszás billenőfejes gépen

Olyan billenőfejes gépen, ahol az egyik forgótengely hordozza a másikat, a poszt azokat a csuklószögeket írja ki, és a mozgástartomány-ellenőrzés is azokat vizsgálja, amelyeket a billentési lánc megoldásaként kap. A szimuláció visszajátszása ugyanezt a megoldást olvassa: a forgótengely-sáv és a szakaszidők a csuklószögeket használják, a lejátszásvezérlő kijelzése pedig ezeket a szögeket mutatja, nem az adatfolyam A és B betűit. A billentési lánc nélküli gép viselkedése változatlan. Ez csak a megjelenítést és az időbecslést érinti; a posztolt szavak nem változnak.

<a id="index-swing"></a>

## Indexelési átfordulás

Mielőtt egy munkadarabot forgató forgótengely (A vagy B asztal) indexelne, a poszt a szerszám visszahúzását végzi a gép biztonságos Z magasságára. A posztolási kapu ezután ellenőrzi, hogy a szerszám csúcsa ezen a magasságon 5 mm tartalékkal kívül esik-e azon a sugáron, amelyet a forgótengellyel együtt forgó előgyártmány, alkatrészek és munkadarab-befogás a forgótengely vonala körül súrol. Túl kicsi biztonsági távolság esetén a posztolást elutasítja, és az üzenet megnevezi az okot.

- Szüksége van a forgótengely `nose_to_axis` értékére (az orsóorr és a középvonal távolsága a biztonságos Z magasságon) a gépfájlban. A meg nem adott vagy érvénytelen érték elutasítást eredményez, mert a kapu nem tudja igazolni, hogy az elfordulás ütközés nélkül lehetséges.
- A súrolt teret a felfogás forgáspontjától méri: ez a forgótengely vonalának egy pontja (a munkadarabot forgató két forgótengely esetén az a pont, ahol a vonalaik metszik egymást). A felfogás megadja, hogy az MKR origója hol van ehhez a forgásponthoz képest: az MKR origója mínusz a forgáspont, mm-ben, a dokumentum tengelyei mentén. A `[0, 0, 0]` azt adja meg, hogy az origó a forgásponton van.
  - **A felfogás oldalán.** Kattintson a felfogás **Machine** sorára. A forgótengely középvonalának sorai alatt a **WCS origin from the rotary pivot** mező `not stated` állapotot mutat, amíg a felfogás meg nem adja az értéket. Jelölje be a **This setup states its WCS origin from the rotary pivot** jelölőnégyzetet: az érték X 0, Y 0, Z 0 értékről indul (az origó a forgásponton van), és az oldal ezt ki is írja. Írjon be a mezőkbe más X, Y vagy Z értéket a dokumentum mértékegységében. Minden módosítás egy visszavonási lépés, a jelölőnégyzet törlése pedig törli az értéket. A mező elutasítja a nem véges számnak minősülő szöveget és a 100000 mm-nél nagyobb értéket, és megadja az okát; az érték változatlan marad.
  - **MCP-n keresztül.** A `set_setup_wcs_from_pivot` egy `[x, y, z]` értéket vár, a `null` pedig törli az értéket. A nem véges vagy 100000 mm-nél nagyobb koordinátát, valamint a semmit sem módosító hívást elutasítja. A `get_rotary_stack` az értéket `stated_wcs_from_pivot` néven olvassa vissza.

  A körbeforgatott munkadarabnak a felfogó felülettel és a rögzített befogókészülékekkel szembeni ellenőrzése (lásd alább) ugyanezt a forgáspontot használja. A posztprocesszor elutasítja azt a felfogást, amely nem ad meg semmit (`rotary pivot not stated`): az MKR origója körül vett érték túl nagy vagy túl kicsi lehet, ha a munkadarab nullapontja az előgyártmány tetején vagy egy lemezen van.
- A vízszintes forgótengely-vonalat ítéli meg (A az X körül, B az Y körül). A függőleges (C) minden magasságot megtart. Ferde vonal esetén az elutasítás megnevezi azt.
- Nem vonatkozik a fejet hordozó forgótengelyre (billenőfej).

Az ellenőrzés a körbeforgatott munkadarabot a forgótengely felfogó felületével és a rögzített befogókészülékekkel szemben is vizsgálja. A gép `axis_to_table` értéke megadja a forgótengely középvonala és a felfogó felülete közötti távolságot. Ütközés esetén a posztolást elutasítja. Ha a felfogó felület magassága nincs megadva, vagy olyan rögzített acélelem van jelen, amelyet a sugárellenőrzés nem tud megítélni, az eredmény megnevezett „nem megítélt” eredmény lesz. Ezeket a biztonsági távolságokat ellenőrizze saját maga; a „nem megítélt” nem jelent biztonsági megfelelést.

## Elutasítás vagy csak figyelmeztetés

| Állapot | Eredmény |
|---|---|
| Billentés olyan gépen, amelynek nincs billenő forgótengelye | A gépellenőrzés és a posztprocesszor elutasítja |
| A forgótengely szöge a gép mozgástartományán kívül esik | Elutasítva |
| Billentés a kiválasztott posztprocesszor által támogatott indexelt vagy szimultán üzemmódokon kívül | A posztprocesszor elutasítja; a beszámított figyelmeztetés letiltja a posztolást |
| Az indexelési átfordulás biztonsági távolsága túl kicsi, vagy a `nose_to_axis` nincs megadva | Elutasítva, az ok megnevezésével |
| A szár vagy a szerszámtartó belemetsz az alkatrészbe vagy az előgyártmányba | A posztolást letiltó figyelmeztetés |
| Döntött szerszámhelyzeteket tartalmazó program előgyártmány-szimulációja | „Not judged” (nem megítélt), az ok megnevezésével: az oszlopalapú számítómotor nem tudja megítélni a döntött szerszámot, ezért nem állítja, hogy az ellenőrzés sikeres |
| A körbeforgatott munkadarab egy megadott felfogó felülettel vagy az ellenőrzés által megítélhető rögzített befogókészülékkel szemben | Ütközés esetén a posztolást elutasítja; ismeretlen geometria esetén az eredmény „not judged” (nem megítélt) |
| A megadott orsótest a befogókészülék geometriájával szemben | Az észlelt ütközés letiltja a posztolást |
| Az orsó vagy a teljes gép teste az alkatrésszel és az előgyártmánnyal szemben | Az orsó és a befogókészülék közötti ellenőrzés ezt nem vizsgálja |

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fmulti-axis%2Fchecks.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fmulti-axis%2Fchecks.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
