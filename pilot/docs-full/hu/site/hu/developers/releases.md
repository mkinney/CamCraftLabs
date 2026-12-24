+++
title = "Kiadások"
description = "Verziók, issue-k, pull requestek és a kiadás készítése."
weight = 4
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/releases.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

## Verziók

A verziók a szemantikus verziózást követik, a kiadási tartomány commitjaiból levezetve (Conventional Commits: `feat:`, `fix:`, `docs:` és így tovább). A tartomány az előző címkétől az elágazási pontig tart, kiegészítve a kiadásba átmásolt javításokkal:

| A kiadási tartomány commitjai | Kiadás |
|---|---|
| kompatibilitást törő változtatás (`feat!:`, `fix!:` vagy egy `BREAKING CHANGE:` lábléc) | major (minor, amíg a major értéke 0) |
| bármely `feat` | minor |
| csak `fix`, `perf` vagy `refactor` | nincs önálló kiadás; a következő minor kiadással jelenik meg |
| csak `docs`, `test`, `ci`, `build` vagy `chore` | nincs kiadás |

Csak minor és major kiadás készül, `vX.Y.0` címkékkel.

## Az issue-tól a main ágig

A munkát GitHub issue-kban követjük, amelyeket `P1` és `P9` közötti prioritás szerint választunk ki, az alacsonyabbat előbb (`P1` nem biztonságos vagy hibás kimenet, összeomlás vagy adatvesztés; `P2` elromlott `main` ág vagy kerülőmegoldás nélküli regresszió; `P3` hibás viselkedés kerülőmegoldással; `P4`–`P9` tervezett munka, fejlesztések, finomítások és későbbi ötletek), és ráfordítás szerint súlyozzuk (`effort:low`–`effort:max`).

1. **Foglalja le** az issue-t egy megjegyzéssel, mielőtt kódot ír.
2. **Ágaztasson el** a legfrissebb `main` ágból (`issue/<N>-<short-name>`).
3. **Javítsa ki** a hibát a változtatást rögzítő teszttel együtt, és jegyezzen fel minden meghozott döntést itt: `docs/decisions/<N>-<slug>.md`.
4. **Vigye át a kapun** ezzel: `cargo xtask gate quick`.
5. **Nyisson piszkozat pull requestet**, amely leírja, mi változott, hogyan tesztelték, mi nem lett kipróbálva, tartalmaz egy `Changelog:` sort, és ezzel végződik: `Fixes #N` (részleges munkánál: `Refs #N`).
6. A PR akkor kap „kész” jelölést, amikor a kapuin átment, majd **felülvizsgálja** egy olyan felülvizsgáló, aki nem ő írta. A `main` ág védett: minden változtatás pull requesten keresztül kerül bele, kizárólag merge commitokkal.

Egy `fix`, `perf`, `refactor` vagy `feat` PR akkor olvad be, amikor a felülvizsgálata hibátlan, a kompatibilitást törő is. Egyes változtatások a karbantartóra is várnak, például az, amelyik lazít az ügynökökre vonatkozó valamely szabályon, valamint egyes külső pull requestek is.

## A kiadás készítése

A kiadás készítésének lépései: elágaztatás, kapu, címkézés, visszaolvasztás. A `main` ágba közben is folynak a beolvasztások.

1. **Kiadási lista.** A karbantartó dönti el, mely nyitott issue-k és pull requestek kerülnek be a kiadásba. Minden listán szereplő pull request, amelyre a kiadás vár, a kompatibilitást törőket is beleértve, először a `main` ágba olvad be.
2. **Elágazási pont.** A `release/vX.Y.0` ág a `main` ág egyik commitjánál indul. Ide kerülnek a kiadási commitok és a kiadáshoz szükséges javítások másolatai. A kiadási commitok: a `cargo xtask decisions --version X.Y.0` a döntésfájlokat a `RECOMMENDED.md` fájlba gyűjti; elkészülnek a kiadási megjegyzések, a `CHANGELOG.md` sorai, a közreműködők jegyzéke és a referencia-pillanatképek; ezután a `cargo xtask release --version X.Y.0 --no-tag --skip-gate` commitolja a verzióemelést. A kiadáshoz szükséges javítás először a `main` ágba olvad be, majd ezzel másoljuk át: `git cherry-pick -x`.
3. **Kiadási kapu.** A `cut.yml` munkafolyamat `gate` szakasza a kiadási kapuszintet futtatja a kiadási ágon, saját üzemeltetésű futtatógépen.
4. **Kiadási PR** `chore(release): X.Y.0`, a kiadási ágból a `main` ágba. A címke létrehozása előtt átnézik (review), és a címke létrejöttéig visszatartják.
5. **Címkézés.** A `cut.yml`, `tag` szakasza a kiadási ág kapuellenőrzésen átment csúcsát `vX.Y.0` címkével, az elágazási pontot `split/vX.Y.0` címkével látja el, és elindítja a következőt: `release.yml`. Ez a munkafolyamat elkészíti a kiadási csomagokat, közzéteszi a GitHub-kiadást a mellékelt fájlokkal, valamint ugyanebből a felcímkézett forrásfából elkészíti és közzéteszi ezt a webhelyet.
6. **Visszaolvasztás.** A címkézés után a kiadási pull requestet egyesítő committal olvasztják be a `main` ágba.

Minden kiadás felülírja a webhelyet, így az mindig a legújabb kiadást dokumentálja; a régebbi verziók megmaradnak a [kiadások oldalán](https://github.com/NeoTech/Camcraft/releases).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Freleases.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Freleases.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Freleases.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
