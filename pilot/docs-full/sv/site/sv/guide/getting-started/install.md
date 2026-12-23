+++
title = "Installera"
description = "Ladda ned den enda filen för din dator och installera den, steg för steg."
weight = 1
aliases = ["guide/install/"]
+++

> **Arbete pågår.** Det här är en förhandsvisning av översättningen, inte den officiella dokumentationen. För den riktiga dokumentationen, gå till <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Den här sidan är en maskinöversättning. Ingen modersmålstalare har granskat den ännu. Om den skiljer sig från den engelska sidan är den engelska sidan rätt.

CamCraft är programvara före version 1.0, avsedd för testning. Innan du skär i metall ska du kontrollera varje program i maskinens egen simulering och torrköra det med spindeln avstängd och Z upphöjd.

Du behöver inget GitHub-konto för att ladda ner. Öppna den [senaste versionen](https://github.com/NeoTech/Camcraft/releases/latest), rulla ner till listan **Assets** och klicka på en fil. Bortse från de två filerna som heter **Source code**: de är till för programmerare.

## Vilken fil ska jag ladda ner?

| Din dator | Ladda ner den här filen | Sedan |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, till exempel `camcraft-0.30.0-win-x64-setup.exe` | Dubbelklicka på den och följ installationsprogrammet. |
| Mac med Apple Silicon (M1 eller senare) | `camcraft-<version>-macos-arm64.dmg`, till exempel `camcraft-0.30.0-macos-arm64.dmg` | Öppna den och dra CamCraft till Program. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, till exempel `camcraft-0.30.0-linux-x86_64.AppImage`, eller `.deb` på Ubuntu eller Debian | Se stegen för Linux nedan. |

`<version>` står för versionsnumret, till exempel `0.30.0`. Din fil har numret i namnet.

Intel-Mac: det finns ingen färdig nedladdning ännu; fråga på [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Ladda ner `camcraft-<version>-win-x64-setup.exe`.
2. Dubbelklicka på den. Den installeras bara för din användare och frågar inte efter något administratörslösenord.
3. Windows kan visa en blå ruta **Windows protected your PC** (SmartScreen), eftersom installationsprogrammet är nytt och inte har laddats ner av många. Klicka på **More info** och sedan på **Run anyway**. Kör det bara om du har laddat ner det från CamCrafts versionssida.
4. Starta **CamCraft** från Start-menyn.

Om appen stängs vid start, om skärmbilden fryser eller om du behöver rapportera ett problem, se [Felsökning i Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Ladda ner `camcraft-<version>-macos-arm64.dmg`. Den är för Mac-datorer med Apple Silicon (M1 eller senare).
2. Öppna den och dra `CamCraft.app` till Program.
3. Öppna CamCraft från Program. Om macOS säger att det inte kan kontrollera appen eller blockerar den, försök först att öppna appen en gång. Om du litar på nedladdningen, gå till **System Settings → Privacy & Security**, rulla ner och välj **Open Anyway**. Se [Apples instruktioner för första starten](https://support.apple.com/en-us/102445).

Versioner som byggs med Developer ID-autentiseringsuppgifter är signerade och notariserade. Andra byggen använder ad hoc-signering, och därför kan macOS 15 eller senare kräva steget ovan.

## Linux

AppImage (alla distributioner; ingenting installeras):

1. Ladda ner filen `.AppImage`.
2. Högerklicka på den i filhanteraren, välj **Properties** och sedan **Permissions**, och tillåt att filen körs som ett program (formuleringen varierar mellan skrivbordsmiljöer). I en terminal gör `chmod +x` på filen samma sak.
3. Dubbelklicka på filen, eller kör den från terminalen.

Ubuntu eller Debian: ladda ner `.deb`, öppna den med programvaruinstalleraren (eller installera den med pakethanteringsverktyget) och starta sedan **CamCraft** från programmenyn, eller kör `camcraft`.

## Andra format

- **Portabel zip för Windows:** packa upp den var som helst och kör `camcraft-ui.exe`.
- **Linux DEB eller RPM:** installera paketet och starta **CamCraft** från programmenyn, eller kör `camcraft`.
- **Linux TAR.GZ:** packa upp den och kör `./camcraft-ui` från den uppackade mappen.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap` och kör sedan `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak` och sedan `flatpak run io.github.NeoTech.Camcraft`. Freedesktop-körmiljön laddas ner separat första gången.
- **Arch Linux:** installera `pkg.tar.zst` från versionen, eller bygg receptet i källkodsförrådets mapp `aur/` med `makepkg -si`.
- **macOS ZIP:** packa upp den i stället för att använda DMG-filen. Appen körs från `CamCraft.app/Contents/MacOS/camcraft-ui`, och kommandoradsverktyget (`camcraft-cli`) och postprocessorn (`post`) ligger i samma mapp `MacOS`. Filen heter `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` innehåller en kontrollsumma för varje fil, om du vill verifiera en nedladdning.

## Vad arkiven innehåller

De portabla arkiven innehåller skrivbordsappen (`camcraft-ui`), kommandoradsverktyget (`camcraft-cli`), den fristående postprocessorn (`post`) och de resurser som appen behöver: postprocessorer, maskindefinitioner, ikoner, teckensnitt och teman. `TESTING.md` i varje arkiv listar kontroller för manuell testning.

## Bygg från källkod

Du behöver Rust 1.95 eller nyare.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Kommandoraden beskrivs, med körbara exempel, i [Kommandorad](@/guide/automate/cli.md).

Nästa steg: din första detalj, i [Första körningen](@/guide/getting-started/first-run.md).

---

**Föreslå en ändring:** [rätta översättningen](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28sv%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) eller [rätta den engelska texten](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28sv%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=sv&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
