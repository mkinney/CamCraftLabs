+++
title = "Installasjon"
description = "Last ned den ene filen for din datamaskin og installer den, trinn for trinn."
weight = 1
aliases = ["guide/install/"]
+++

> **Under arbeid.** Dette er en forhåndsvisning av oversettelsen, ikke den offisielle dokumentasjonen. Du finner den egentlige dokumentasjonen på <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Denne siden er maskinoversatt. Ingen med språket som morsmål har kontrollert den ennå. Hvis den avviker fra den engelske siden, er det den engelske siden som gjelder.

CamCraft er programvare i en versjon før 1.0, for testing. Før du tar snitt i metall, må du kontrollere hvert program i maskinens egen simulering og prøvekjøre det med spindelen av og Z hevet.

Du trenger ingen GitHub-konto for å laste ned. Åpne den [nyeste utgivelsen](https://github.com/NeoTech/Camcraft/releases/latest), rull ned til listen **Assets** og klikk på én fil. Se bort fra de to filene som heter **Source code**: de er for programmerere.

## Hvilken fil skal jeg laste ned?

| Datamaskinen din | Last ned denne filen | Deretter |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, for eksempel `camcraft-0.30.0-win-x64-setup.exe` | Dobbeltklikk på den og følg installasjonsprogrammet. |
| Mac med Apple Silicon (M1 eller nyere) | `camcraft-<version>-macos-arm64.dmg`, for eksempel `camcraft-0.30.0-macos-arm64.dmg` | Åpne den og dra CamCraft til Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, for eksempel `camcraft-0.30.0-linux-x86_64.AppImage`, eller `.deb` på Ubuntu eller Debian | Se Linux-trinnene nedenfor. |

`<version>` står for utgivelsesnummeret, for eksempel `0.30.0`. Filen din har nummeret i navnet.

Intel-baserte Mac-er: det finnes ingen ferdig nedlasting ennå; spør på [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Last ned `camcraft-<version>-win-x64-setup.exe`.
2. Dobbeltklikk på den. Den installeres bare for din bruker og ber ikke om administratorpassord.
3. Windows kan vise en blå boks, **Windows protected your PC** (SmartScreen), fordi installasjonsprogrammet er nytt og ikke lastet ned av mange. Klikk på **More info** og deretter **Run anyway**. Kjør det bare hvis du har lastet det ned fra CamCrafts utgivelsesside.
4. Start **CamCraft** fra Start-menyen.

Hvis appen lukkes ved oppstart, skjermbildet fryser eller du må melde fra om et problem, se [feilsøking i Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Last ned `camcraft-<version>-macos-arm64.dmg`. Den er for Mac-er med Apple Silicon (M1 eller nyere).
2. Åpne den og dra `CamCraft.app` til Applications.
3. Åpne CamCraft fra Applications. Hvis macOS sier at det ikke kan kontrollere appen, eller blokkerer den, må du først prøve å åpne appen én gang. Hvis du stoler på nedlastingen, går du til **System Settings → Privacy & Security**, ruller ned og velger **Open Anyway**. Se [Apples veiledning for første oppstart](https://support.apple.com/en-us/102445).

Utgivelser som er bygget med Developer ID-legitimasjon, er signert og notarisert. Andre bygg bruker ad hoc-signering, og derfor kan macOS 15 eller nyere kreve trinnet ovenfor.

## Linux

AppImage (alle distribusjoner; ingenting installeres):

1. Last ned `.AppImage`-filen.
2. Høyreklikk på den i filbehandleren, velg **Properties** og deretter **Permissions**, og tillat at filen kjøres som et program (ordlyden varierer mellom skrivebordsmiljøer). I en terminal gjør `chmod +x` på filen det samme.
3. Dobbeltklikk på filen, eller kjør den fra terminalen.

Ubuntu eller Debian: last ned `.deb`, åpne den med programinstallasjonen (eller installer den med pakkeverktøyet), og start deretter **CamCraft** fra programmenyen, eller kjør `camcraft`.

## Andre formater

- **Portabel zip for Windows:** pakk den ut hvor som helst og kjør `camcraft-ui.exe`.
- **Linux DEB eller RPM:** installer pakken og start **CamCraft** fra programmenyen, eller kjør `camcraft`.
- **Linux TAR.GZ:** pakk den ut og kjør `./camcraft-ui` fra den utpakkede mappen.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, og kjør deretter `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, og deretter `flatpak run io.github.NeoTech.Camcraft`. Freedesktop-kjøretidsmiljøet lastes ned separat første gang.
- **Arch Linux:** installer `pkg.tar.zst` fra utgivelsen, eller bygg oppskriften i mappen `aur/` i kodelageret med `makepkg -si`.
- **macOS ZIP:** pakk den ut i stedet for å bruke DMG-filen. Appen kjøres fra `CamCraft.app/Contents/MacOS/camcraft-ui`, og kommandolinjeverktøyet (`camcraft-cli`) og postprosessoren (`post`) ligger i den samme `MacOS`-mappen. Filen er `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` inneholder en sjekksum for hver fil, hvis du vil kontrollere en nedlasting.

## Hva arkivene inneholder

De portable arkivene inneholder skrivebordsappen (`camcraft-ui`), kommandolinjeverktøyet (`camcraft-cli`), den frittstående postprosessoren (`post`) og ressursene appen trenger: postprosessorer, maskindefinisjoner, ikoner, skrifter og temaer. `TESTING.md` i hvert arkiv inneholder en liste over manuelle testpunkter.

## Bygg fra kildekode

Du trenger Rust 1.95 eller nyere.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Kommandolinjen er beskrevet, med eksempler som kan kjøres, i [Kommandolinje](@/guide/automate/cli.md).

Neste: din første del, i [Første gangs bruk](@/guide/getting-started/first-run.md).

---

**Foreslå en endring:** [rett oversettelsen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28no%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747) eller [rett den engelske teksten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28no%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=no&commit=43d50b41e467cb0c9847f048a2b3a0596c67e747).
