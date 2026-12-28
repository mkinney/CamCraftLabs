+++
title = "Crate-térkép"
description = "A munkaterület crate-jei és az egymástól való függőségeik."
weight = 1
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/crates.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A CamCraft egy Cargo munkaterület. Minden crate egyetlen feladatkört lát el.

| Crate | Csomag | Szerep |
|---|---|---|
| `crates/geometry` | `camcraft-geometry` | Rácshálók, szeletelés, 2D tartományok, rácsháló-javítás |
| `crates/cl` | `camcraft-cl` | A szerszámhelyzet (CL) mozgásfolyama |
| `crates/tools` | `camcraft-tools` | Szerszámkönyvtár és a szerszámokra vonatkozó törvények |
| `crates/motion` | `camcraft-motion` | Szerszámpálya-generátorok: 2D, 3D, fúrás, többtengelyes, esztergálás |
| `crates/sim` | `camcraft-sim` | Az előgyártmány szimulációja és az ellenőrző |
| `crates/simview` | `camcraft-simview` | Az önálló `camcraft-sim` bináris: a `cl` a CLFile fogásait végzi el egy hasáb alakú előgyártmányon; a `check` egy posztolt, 3 tengelyes G-kód-fájlt bírál el egy gépfájl, egy posztprocesszor és az előgyártmány alapján. A `window` funkció hozzáadja a `camcraft-sim-window` programot, amely ezt az ellenőrzést a program mellett jeleníti meg |
| `crates/post` | `camcraft-post` | A `.cps` posztprocesszor-motor és az önálló `post` bináris |
| `crates/kernel` | `camcraft-kernel` | A B-rep kernel illesztési rétege: egy vékony `Kernel` trait (primitívek, Boole-műveletek, eltolás, lekerekítő átmenetek, mérés) és a jelölt motorokat összehasonlító tesztpad |
| `crates/gcode` | `camcraft-gcode` | 3 tengelyes marási G-kód (RS-274/NGC, ISO 6983) elemzője, amely CL szerszámpályákat állít elő |
| `crates/nclint` | `camcraft-nclint` | A posztolt G-kódot a vezérlők nyelvjárásainak szabályai szerint ellenőrzi (a vezérlők kézikönyveire hivatkozó JSON-adatok); típusos lint parancsok és a `nclint` CLI bináris |
| `crates/pathkernel` | `camcraft-pathkernel` | Egyetlen 2D pályatervező fázistípusai (tartomány, vezetőgörbék, terhelésszabályozás, sorrend, összekötés, rávezetés és elvezetés) és törvényeik |
| `crates/gpu` | `camcraft-gpu` | A kijelző nélküli GPU-számítás illesztési rétege: eszközhasználati szabályzat, képességfelmérés, CPU-ra való visszaállás |
| `crates/i18n` | `camcraft-i18n` | Felületnyelvek: a katalógus, annak elemzője és a `tr!` keresési illesztési pont |
| `crates/ui-kit` | `camcraft-ui-kit` | A keretfelület dizájnrendszere: témaváltozók és témafájlok, kontrasztellenőrzések, a `ui-kit-gallery` bináris |
| `crates/app` | `camcraft-app` | Dokumentummodell egy Flecs ECS világon, parancsok visszavonással és újbóli végrehajtással, műveletek, posztolás, a `camcraft-cli` bináris és annak MCP-kiszolgálója |
| `crates/ui` | `camcraft-ui` | Az egui asztali felület |
| `xtask` | `xtask` | Projekteszközök: a tesztkapuk, a csomagolás és a kiadás lépései |

Az `assets/` tartalmazza a posztprocesszorokat (`assets/posts/*.cps`), a gépdefiníciókat (`assets/machines/*.mch`), valamint a felület ikonjait, betűtípusait és témáit. A `testdata/` tartalmazza a tesztmodelleket.

## Rétegezés

A rétegezés szigorú: **ui → app → flecs**. A felület panelei, vezérlőelemei és párbeszédablakai soha nem érik el közvetlenül az ECS világot; parancsokat tesznek sorba, és nyers Flecs-hívásokat csak az app réteg parancsai és rendszerei végeznek. Az ECS-komponensek egyetlen helyen, itt vannak deklarálva: `crates/app/src/schema.rs`, és indításkor minden binárisban regisztrálódnak.

## A kód felépítése

- A forrásfájlok nagyjából 400 sor alatt maradnak; a növekvő fájlt a szakterületi határa mentén bontjuk szét. A posztprocesszor-szkriptek kivételek: egy `.cps` fájl egyetlen szkript, amelyet a posztmotor egészben futtat.
- Minden modul egy egysoros, eredetet megadó megjegyzéssel kezdődik: mit valósít meg, és melyik nyilvános forrás alapján készült.
- A központi kódban nincsenek platformfüggő feltételezések: ugyanaz a forrás fordul le Windows, Linux és macOS rendszeren.

## Soha ne omoljon össze, soha ne vágjon bele az alkatrész kész felületébe

A projekt első szabálya: a kimenet helyes, vagy a program diagnosztikai üzenettel elutasítja. Az `unwrap()`, az `expect()` és a `panic!()` a teszteken kívül nem használatos; a hibákat kezeljük vagy továbbadjuk. Az elfajult bemenet (nulla területű háromszögek, sérült STEP fájlok, értelmetlen tűrések) tiszta hibaüzenetet ad, nem összeomlást vagy lefagyást. Minden, amit egy ütközésvizsgálat vagy a szimuláció nem biztonságosnak jelöl, megakadályozza a posztolást.

## Tiszta szoba elv

A CamCraft a felhasználó által látható viselkedést (művelettípusok, paraméterek, munkafolyamat) nyilvános dokumentáció, G-kód-szabványok (RS-274, ISO 6983) és forgácsolási kézikönyvek alapján valósítja meg újra. Gyártói kódot, szöveget, ikonokat, szerszámkönyvtárakat vagy posztprocesszorokat nem olvasunk és nem másolunk, az új szerszámpálya-algoritmusok pedig publikált szakirodalom alapján készülnek. A teljes eljárásrend itt található: `AGENTS.md`.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fcrates.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fcrates.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fcrates.md&language=hu&commit=bd18d80c222137b0524f2539fe69a41881d2aeb4).
