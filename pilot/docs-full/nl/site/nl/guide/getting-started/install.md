+++
title = "Installeren"
description = "Download het ene bestand voor uw computer en installeer het, stap voor stap."
weight = 1
aliases = ["guide/install/"]
+++

> **Werk in uitvoering.** Dit is een vertaalvoorbeeld, niet de officiële documentatie. Ga voor de echte documentatie naar <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Deze pagina is een machinevertaling. Geen moedertaalspreker heeft deze nog gecontroleerd. Als deze afwijkt van de Engelse pagina, is de Engelse pagina juist.

CamCraft is software van vóór versie 1.0, bedoeld om te testen. Controleer, voordat u metaal gaat bewerken, elk programma in de eigen simulatie van uw machine en laat het proefdraaien met de spil uit en Z omhoog.

U hebt geen GitHub-account nodig om te downloaden. Open de [nieuwste release](https://github.com/NeoTech/Camcraft/releases/latest), scrol omlaag naar de lijst **Assets** en klik op één bestand. Negeer de twee bestanden met de naam **Source code**: die zijn voor programmeurs.

## Welk bestand moet ik downloaden?

| Uw computer | Download dit bestand | Daarna |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, bijvoorbeeld `camcraft-0.30.0-win-x64-setup.exe` | Dubbelklik erop en volg het installatieprogramma. |
| Mac met Apple Silicon (M1 of nieuwer) | `camcraft-<version>-macos-arm64.dmg`, bijvoorbeeld `camcraft-0.30.0-macos-arm64.dmg` | Open het en sleep CamCraft naar Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, bijvoorbeeld `camcraft-0.30.0-linux-x86_64.AppImage`, of het `.deb`-bestand op Ubuntu of Debian | Zie de stappen voor Linux hieronder. |

`<version>` staat voor het releasenummer, zoals `0.30.0`. Uw bestand heeft het nummer in de naam.

Intel-Macs: er is nog geen kant-en-klare download; vraag ernaar op [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Download `camcraft-<version>-win-x64-setup.exe`.
2. Dubbelklik erop. Het wordt alleen voor uw gebruiker geïnstalleerd en vraagt niet om een beheerderswachtwoord.
3. Windows toont mogelijk een blauw venster **Windows protected your PC** (SmartScreen), omdat het installatieprogramma nieuw is en nog niet vaak is gedownload. Klik op **More info** en daarna op **Run anyway**. Voer het alleen uit als u het van de releasepagina van CamCraft hebt gedownload.
4. Start **CamCraft** vanuit het menu Start.

Zie [Problemen oplossen in Windows](@/guide/reference/windows-troubleshooting.md) als de app bij het opstarten wordt gesloten, het beeld vastloopt of u een probleem moet melden.

## macOS

1. Download `camcraft-<version>-macos-arm64.dmg`. Dit is voor Macs met Apple Silicon (M1 of nieuwer).
2. Open het en sleep `CamCraft.app` naar Applications.
3. Open CamCraft vanuit Applications. Als macOS meldt dat de app niet kan worden gecontroleerd of de app blokkeert, probeer de app dan eerst één keer te openen. Als u de download vertrouwt, ga dan naar **System Settings → Privacy & Security**, scrol omlaag en kies **Open Anyway**. Zie [de instructies van Apple voor de eerste keer openen](https://support.apple.com/en-us/102445).

Releases die met Developer ID-referenties zijn gebouwd, zijn ondertekend en door Apple genotariseerd. Andere builds gebruiken ad-hocondertekening; daarom kan macOS 15 of nieuwer om de bovenstaande stap vragen.

## Linux

AppImage (elke distributie; er wordt niets geïnstalleerd):

1. Download het `.AppImage`-bestand.
2. Klik in uw bestandsbeheerder met de rechtermuisknop op het bestand, kies **Properties** en daarna **Permissions**, en sta toe dat het bestand als programma wordt uitgevoerd (de bewoording verschilt per desktopomgeving). In een terminal doet `chmod +x` op het bestand hetzelfde.
3. Dubbelklik op het bestand, of voer het uit vanuit de terminal.

Ubuntu of Debian: download het `.deb`-bestand, open het met uw software-installatieprogramma (of installeer het met uw pakketbeheergereedschap) en start dan **CamCraft** vanuit het toepassingenmenu, of voer `camcraft` uit.

## Andere indelingen

- **Portable zip voor Windows:** pak het op een willekeurige plaats uit en voer `camcraft-ui.exe` uit.
- **Linux DEB of RPM:** installeer het pakket en start **CamCraft** vanuit het toepassingenmenu, of voer `camcraft` uit.
- **Linux TAR.GZ:** pak het uit en voer `./camcraft-ui` uit vanuit de uitgepakte map.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, voer daarna `camcraft` uit.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, daarna `flatpak run io.github.NeoTech.Camcraft`. De Freedesktop-runtime wordt de eerste keer apart gedownload.
- **Arch Linux:** installeer de `pkg.tar.zst` uit de release, of bouw het recept in de map `aur/` van de repository met `makepkg -si`.
- **ZIP voor macOS:** pak dit uit in plaats van de DMG te gebruiken. De app wordt uitgevoerd vanuit `CamCraft.app/Contents/MacOS/camcraft-ui`, en het opdrachtregelgereedschap (`camcraft-cli`) en de postprocessor (`post`) staan in dezelfde map `MacOS`. Het bestand is `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` bevat een controlesom voor elk bestand, als u een download wilt verifiëren.

## Wat er in de archieven zit

De portable archieven bevatten de desktopapp (`camcraft-ui`), het opdrachtregelgereedschap (`camcraft-cli`), de zelfstandige postprocessor (`post`) en de bestanden die de app nodig heeft: postprocessors, machinedefinities, pictogrammen, lettertypen en thema's. `TESTING.md` in elk archief bevat een lijst met controles voor handmatig testen.

## Bouwen vanaf de broncode

U hebt Rust 1.95 of nieuwer nodig.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

De opdrachtregel wordt met uitvoerbare voorbeelden beschreven in [Opdrachtregel](@/guide/automate/cli.md).

Volgende stap: uw eerste stuk, in [Eerste gebruik](@/guide/getting-started/first-run.md).

---

**Stel een wijziging voor:** [verbeter de vertaling](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28nl%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) of [verbeter de Engelse tekst](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28nl%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=nl&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
