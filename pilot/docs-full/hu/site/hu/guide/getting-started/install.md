+++
title = "Telepítés"
description = "Töltse le a számítógépéhez való egyetlen fájlt, és telepítse lépésről lépésre."
weight = 1
aliases = ["guide/install/"]
+++

> **Folyamatban lévő munka.** Ez a fordítás előzetese, nem a hivatalos dokumentáció. A valódi dokumentációt itt találja: <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Ez az oldal gépi fordítás. Anyanyelvi beszélő még nem ellenőrizte. Ha eltér az angol oldaltól, az angol oldal a helyes.

A CamCraft 1.0 előtti, tesztelésre szánt szoftver. Mielőtt fémet forgácsol, ellenőrizzen minden programot a gépe saját szimulációjában, és végezzen vele próbafuttatást kikapcsolt orsóval és megemelt Z-vel.

A letöltéshez nincs szükség GitHub-fiókra. Nyissa meg a [legújabb kiadást](https://github.com/NeoTech/Camcraft/releases/latest), görgessen le az **Assets** listához, és kattintson egy fájlra. A két **Source code** nevű fájlt hagyja figyelmen kívül: ezek programozóknak valók.

## Melyik fájlt töltsem le?

| Az Ön számítógépe | Ezt a fájlt töltse le | Ezután |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, például `camcraft-0.30.0-win-x64-setup.exe` | Kattintson rá duplán, és kövesse a telepítő utasításait. |
| Apple Silicon processzoros Mac (M1 vagy újabb) | `camcraft-<version>-macos-arm64.dmg`, például `camcraft-0.30.0-macos-arm64.dmg` | Nyissa meg, és húzza a CamCraft alkalmazást az Applications mappába. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, például `camcraft-0.30.0-linux-x86_64.AppImage`, vagy Ubuntu, illetve Debian esetén a `.deb` | Lásd alább a Linuxra vonatkozó lépéseket. |

A `<version>` a kiadás számát jelöli, például `0.30.0`. Az Ön fájljának nevében ez a szám szerepel.

Intel processzoros Mac: egyelőre nincs kész letölthető változat; érdeklődjön a [Discord](https://discord.gg/bBWjkAgX5) szerveren.

## Windows

1. Töltse le a `camcraft-<version>-win-x64-setup.exe` fájlt.
2. Kattintson rá duplán. Csak az Ön felhasználói fiókjába települ, és nem kér rendszergazdai jelszót.
3. A Windows megjeleníthet egy kék **Windows protected your PC** (SmartScreen) ablakot, mert a telepítő új, és még kevesen töltötték le. Kattintson a **More info**, majd a **Run anyway** elemre. Csak akkor futtassa, ha a CamCraft kiadási oldaláról töltötte le.
4. Indítsa el a **CamCraft** alkalmazást a Start menüből.

Ha az alkalmazás indításkor bezárul, a kijelző lefagy, vagy hibát kell jelentenie, lásd: [Windows-hibaelhárítás](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Töltse le a `camcraft-<version>-macos-arm64.dmg` fájlt. Ez Apple Silicon processzoros Macekhez (M1 vagy újabb) készült.
2. Nyissa meg, és húzza a `CamCraft.app` alkalmazást az Applications mappába.
3. Nyissa meg a CamCraft alkalmazást az Applications mappából. Ha a macOS azt jelzi, hogy nem tudja ellenőrizni az alkalmazást, vagy letiltja azt, először próbálja meg egyszer megnyitni az alkalmazást. Ha megbízik a letöltött fájlban, lépjen a **System Settings → Privacy & Security** helyre, görgessen le, és válassza az **Open Anyway** lehetőséget. Lásd: [az Apple útmutatója az első indításhoz](https://support.apple.com/en-us/102445).

A Developer ID hitelesítő adatokkal készült kiadások alá vannak írva és notarizálva vannak. A többi build ad hoc aláírást használ, ezért kérheti a macOS 15 vagy újabb a fenti lépést.

## Linux

AppImage (bármely disztribúció; semmi sem települ):

1. Töltse le az `.AppImage` fájlt.
2. A fájlkezelőben kattintson rá jobb gombbal, válassza a **Properties**, majd a **Permissions** elemet, és engedélyezze a fájl programként való futtatását (a megfogalmazás asztali környezetenként eltér). Terminálban a fájlra kiadott `chmod +x` ugyanezt teszi.
3. Kattintson duplán a fájlra, vagy futtassa a terminálból.

Ubuntu vagy Debian: töltse le a `.deb` fájlt, nyissa meg a szoftvertelepítővel (vagy telepítse a csomagkezelő eszközzel), majd indítsa el a **CamCraft** alkalmazást az alkalmazásmenüből, vagy futtassa a `camcraft` parancsot.

## Egyéb formátumok

- **Windows hordozható zip:** csomagolja ki bárhová, és futtassa a `camcraft-ui.exe` fájlt.
- **Linux DEB vagy RPM:** telepítse a csomagot, és indítsa el a **CamCraft** alkalmazást az alkalmazásmenüből, vagy futtassa a `camcraft` parancsot.
- **Linux TAR.GZ:** csomagolja ki, és futtassa a `./camcraft-ui` parancsot a kicsomagolt mappából.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, majd futtassa a `camcraft` parancsot.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, majd `flatpak run io.github.NeoTech.Camcraft`. A Freedesktop futtatókörnyezet első alkalommal külön töltődik le.
- **Arch Linux:** telepítse a kiadásból a `pkg.tar.zst` csomagot, vagy építse meg a tároló `aur/` mappájában lévő receptet a `makepkg -si` paranccsal.
- **macOS ZIP:** a DMG használata helyett csomagolja ki ezt. Az alkalmazás innen fut: `CamCraft.app/Contents/MacOS/camcraft-ui`, a parancssori eszköz (`camcraft-cli`) és a posztprocesszor (`post`) pedig ugyanabban a `MacOS` mappában található. A fájl neve: `camcraft-<version>-macos-arm64.zip`.
- A `SHA256SUMS.txt` minden fájlhoz megad egy ellenőrző összeget, ha ellenőrizni szeretné a letöltést.

## Mi van az archívumokban

A hordozható archívumok tartalmazzák az asztali alkalmazást (`camcraft-ui`), a parancssori eszközt (`camcraft-cli`), az önálló posztprocesszort (`post`) és az alkalmazáshoz szükséges erőforrásokat: posztprocesszorokat, gépdefiníciókat, ikonokat, betűtípusokat és témákat. Az egyes archívumokban található `TESTING.md` a kézi tesztelés ellenőrzési pontjait sorolja fel.

## Fordítás forráskódból

Rust 1.95 vagy újabb szükséges.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

A parancssor leírása futtatható példákkal itt található: [Parancssor](@/guide/automate/cli.md).

Következik: az első alkatrész, lásd: [Első indítás](@/guide/getting-started/first-run.md).

---

**Javasoljon módosítást:** [javítsa a fordítást](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28hu%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) vagy [javítsa az angol szöveget](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28hu%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=hu&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
