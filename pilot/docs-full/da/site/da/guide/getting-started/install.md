+++
title = "Installation"
description = "Hent den ene fil til din computer, og installér den trin for trin."
weight = 1
aliases = ["guide/install/"]
+++

> **Under udarbejdelse.** Dette er en forhåndsvisning af oversættelsen, ikke den officielle dokumentation. Den rigtige dokumentation findes på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Denne side er maskinoversat. Ingen med dansk som modersmål har kontrolleret den endnu. Hvis den afviger fra den engelske side, er det den engelske side, der gælder.

CamCraft er software til test i en version før 1.0. Før du tager snit i metal, skal du kontrollere hvert program i din maskines egen simulering og tørkøre det med spindlen slukket og Z hævet.

Du behøver ikke en GitHub-konto for at downloade. Åbn den [nyeste udgivelse](https://github.com/NeoTech/Camcraft/releases/latest), rul ned til listen **Assets**, og klik på én fil. Ignorer de to filer med navnet **Source code**: de er til programmører.

## Hvilken fil skal jeg downloade?

| Din computer | Download denne fil | Derefter |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, for eksempel `camcraft-0.30.0-win-x64-setup.exe` | Dobbeltklik på den, og følg installationsprogrammet. |
| Mac med Apple Silicon (M1 eller nyere) | `camcraft-<version>-macos-arm64.dmg`, for eksempel `camcraft-0.30.0-macos-arm64.dmg` | Åbn den, og træk CamCraft til Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, for eksempel `camcraft-0.30.0-linux-x86_64.AppImage`, eller `.deb` på Ubuntu eller Debian | Se trinene til Linux nedenfor. |

`<version>` står for udgivelsesnummeret, for eksempel `0.30.0`. Din fil har nummeret i sit navn.

Intel-Macs: der er endnu ingen færdig download; spørg på [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Download `camcraft-<version>-win-x64-setup.exe`.
2. Dobbeltklik på den. Den installerer kun for din bruger og beder ikke om en administratoradgangskode.
3. Windows kan vise en blå boks **Windows protected your PC** (SmartScreen), fordi installationsprogrammet er nyt og ikke downloadet af ret mange. Klik på **More info** og derefter på **Run anyway**. Kør det kun, hvis du har downloadet det fra CamCrafts udgivelsesside.
4. Start **CamCraft** fra menuen Start.

Hvis appen lukker under opstart, skærmbilledet fryser, eller du har brug for at rapportere et problem, se [fejlfinding på Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Download `camcraft-<version>-macos-arm64.dmg`. Den er til Macs med Apple Silicon (M1 eller nyere).
2. Åbn den, og træk `CamCraft.app` til Applications.
3. Åbn CamCraft fra Applications. Hvis macOS siger, at den ikke kan kontrollere appen, eller blokerer den, så prøv først at åbne appen én gang. Hvis du har tillid til downloaden, gå til **System Settings → Privacy & Security**, rul ned, og vælg **Open Anyway**. Se [Apples vejledning til første start](https://support.apple.com/en-us/102445).

Udgivelser, der er bygget med Developer ID-legitimationsoplysninger, er signeret og notariseret. Andre builds bruger ad hoc-signering, og derfor kan macOS 15 eller nyere kræve trinnet ovenfor.

## Linux

AppImage (enhver distribution; der installeres intet):

1. Download filen `.AppImage`.
2. Højreklik på den i din filhåndtering, vælg **Properties** og derefter **Permissions**, og tillad, at filen køres som program (ordlyden varierer mellem skrivebordsmiljøer). I en terminal gør `chmod +x` på filen det samme.
3. Dobbeltklik på filen, eller kør den fra terminalen.

Ubuntu eller Debian: download `.deb`, åbn den med dit program til softwareinstallation (eller installer den med dit pakkeværktøj), og start derefter **CamCraft** fra programmenuen, eller kør `camcraft`.

## Andre formater

- **Portabel zip til Windows:** pak den ud et vilkårligt sted, og kør `camcraft-ui.exe`.
- **Linux DEB eller RPM:** installer pakken, og start **CamCraft** fra programmenuen, eller kør `camcraft`.
- **Linux TAR.GZ:** pak den ud, og kør `./camcraft-ui` fra den udpakkede mappe.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, kør derefter `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, derefter `flatpak run io.github.NeoTech.Camcraft`. Freedesktop-runtimen downloades separat første gang.
- **Arch Linux:** installer `pkg.tar.zst` fra udgivelsen, eller byg opskriften i repositoriets mappe `aur/` med `makepkg -si`.
- **macOS ZIP:** pak den ud i stedet for at bruge DMG-filen. Appen kører fra `CamCraft.app/Contents/MacOS/camcraft-ui`, og kommandolinjeværktøjet (`camcraft-cli`) og postprocessoren (`post`) ligger i den samme mappe `MacOS`. Filen er `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` indeholder en kontrolsum for hver fil, hvis du vil verificere en download.

## Hvad arkiverne indeholder

De portable arkiver indeholder desktopappen (`camcraft-ui`), kommandolinjeværktøjet (`camcraft-cli`), den selvstændige postprocessor (`post`) og de ressourcer, appen har brug for: postprocessorer, maskindefinitioner, ikoner, skrifttyper og temaer. `TESTING.md` i hvert arkiv indeholder en liste over manuelle testpunkter.

## Byg fra kildekoden

Du skal bruge Rust 1.95 eller nyere.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Kommandolinjen er beskrevet med eksempler, der kan køres, i [Kommandolinje](@/guide/automate/cli.md).

Næste skridt: din første maskindel, i [Første kørsel](@/guide/getting-started/first-run.md).

---

**Foreslå en ændring:** [ret oversættelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28da%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [ret den engelske tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28da%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=da&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
