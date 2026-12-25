+++
title = "Tesztkapuk"
description = "Három kapuszint, helyben futtatva a cargo xtask gate paranccsal."
weight = 3
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/developers/gates.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A tesztek helyben, bármely operációs rendszeren futnak, a munkaterület `xtask/` crate-jének egyetlen parancsával: `cargo xtask gate <tier>`. Három szint van, így egy változtatást soha nem tartanak fel órákig futó, nem kapcsolódó tesztek. A felülvizsgálatot egy külön könnyű tesztsáv szolgálja ki.

| Szint | Mikor | Mit futtat | Célérték |
|---|---|---|---|
| `quick` | minden változtatásnál | csak a diff által érintett teszt-binárisokat és tesztfüggvényeket, debug módban | legfeljebb 5 perc |
| `batch` | egy commitköteg előtt | minden debug tesztcsomagot a lassúak kivételével, a felület tesztcsomagjait és a clippy eszközt | legfeljebb 20 perc |
| `release` | kiadás készítésekor | mindent, a figyelmen kívül hagyott nehéz tesztsávokat is, release módban | ameddig csak tart |

A `cargo xtask gate light` a nehéz tesztek könnyű párjait (kisebb tesztadatokkal vagy szűkített készletekkel) futtatja release módban, felülvizsgálatkor és beolvasztáskor.

```sh
cargo xtask gate quick                 # what this branch touches, against main
cargo xtask gate quick --base main     # name the base explicitly
cargo xtask gate batch
cargo xtask gate light
cargo xtask gate release
cargo xtask gate test <name> [--crate c] [--exact]   # one test
cargo xtask gate quick --dry-run       # print the plan, run nothing
```

A naplók ide kerülnek: `gate-logs/<tier>-<timestamp>/`. A `scripts/gate.ps1` (PowerShell) és a `scripts/gate.sh` (bash) szkript vékony burkoló, amely a `cargo xtask gate` parancsnak adja tovább a hívást. Maga a `cargo xtask gate` parancs ugyanaz Windows, macOS és Linux rendszeren.

## A változtatást tesztelje, ne mindent

Egy javítást az azt rögzítő, egyenként futtatott tesztek igazolnak. Egy teljes tesztcsomag csak akkor fut, ha a változtatás érinti azt, amit a csomag lefed; minden csomag fejléce megnevezi a lefedett modulokat (a kaputérképét), és a `quick` ezek alapján a térképek alapján választja ki a csomagokat.

## Hol vannak a tesztek

- `crates/app/tests/`: az alkalmazás és a parancsok tesztjei, a közös tesztadatok itt vannak: `tests/common/`.
- `crates/ui/tests/`: a valódi alkalmazást elindító felülettesztek; a futtatásukhoz ez legyen a munkakönyvtár: `crates/ui`.
- Minden más crate a saját tesztjeit tartalmazza. A referenciaként szolgáló szerszámpálya- és G-kód-kimenetek itt találhatók: `tests/golden/`.
- A debug módban körülbelül egy percnél tovább futó tesztek `#[ignore]` jelölést kapnak a nehéz tesztsávjuk megnevezésével, és a release szinten futnak.
- A felület képpontszintű pillanatképtesztjei csak a release szinten futnak. Pull request soha nem módosít pillanatkép PNG-fájlt; a szerkezeti tesztek minden operációs rendszeren érvényes szövegként ellenőrzik, amit az egyes pillanatképek őriznek.

## GitHub Actions

Az Actions-percek kerete korlátozott, és egy pull request önmagától nem indít futtatást. A `main` ágra történő minden push lefuttatja a batch szintet egy saját üzemeltetésű futtatógépen (`post-merge.yml`). A `release.yml` egy `vX.Y.0` címkéből (tag) építi fel és teszi közzé a kiadást (és ezt a webhelyet). Egy ágon kézzel indított sima futtatás ellenőrzésként épít, és semmit sem tesz közzé; egy `vX.Y.0` címkén kézzel indított futtatás közzétesz, ahogyan a `cut.yml` címkézési szakasza is. Egy `site/*` ágról indított `site_only` futtatás kiadás nélkül telepíti a webhelyet. A kiadáskészítő munkafolyamatot (`cut.yml`) és a pull requestek tesztfuttatóját (`pr-test.yml`) kézzel indítják, és saját üzemeltetésű futtatógépeket használnak.

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20developers%2Fgates.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20developers%2Fgates.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fdevelopers%2Fgates.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
