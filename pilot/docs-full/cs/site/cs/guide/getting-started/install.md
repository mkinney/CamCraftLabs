+++
title = "Instalace"
description = "Stáhněte si jeden soubor pro svůj počítač a krok za krokem jej nainstalujte."
weight = 1
aliases = ["guide/install/"]
+++

> **Na překladu se pracuje.** Toto je náhled překladu, nikoli oficiální dokumentace. Skutečnou dokumentaci najdete na <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Tato stránka je strojový překlad. Zatím ji nezkontroloval žádný rodilý mluvčí. Pokud se liší od anglické stránky, platí anglická stránka.

CamCraft je software ve verzi před 1.0 určený k testování. Než začnete obrábět kov, zkontrolujte každý program v simulaci, kterou má přímo váš stroj, a proveďte jeho běh naprázdno s vypnutým vřetenem a zvednutou osou Z.

Ke stažení nepotřebujete účet na GitHubu. Otevřete [nejnovější vydání](https://github.com/NeoTech/Camcraft/releases/latest), přejděte dolů k seznamu **Assets** a klikněte na jeden soubor. Dva soubory s názvem **Source code** ignorujte: jsou pro programátory.

## Který soubor mám stáhnout?

| Váš počítač | Stáhněte tento soubor | Potom |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, například `camcraft-0.30.0-win-x64-setup.exe` | Poklepejte na něj a postupujte podle instalačního programu. |
| Mac s Apple Silicon (M1 nebo novější) | `camcraft-<version>-macos-arm64.dmg`, například `camcraft-0.30.0-macos-arm64.dmg` | Otevřete ho a přetáhněte CamCraft do složky Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, například `camcraft-0.30.0-linux-x86_64.AppImage`, nebo `.deb` v Ubuntu či Debianu | Viz postup pro Linux níže. |

`<version>` zastupuje číslo vydání, například `0.30.0`. Váš soubor má toto číslo v názvu.

Počítače Mac s procesorem Intel: hotový soubor ke stažení zatím není; zeptejte se na [Discordu](https://discord.gg/bBWjkAgX5).

## Windows

1. Stáhněte `camcraft-<version>-win-x64-setup.exe`.
2. Poklepejte na něj. Instaluje se pouze pro vašeho uživatele a nevyžaduje heslo správce.
3. Windows může zobrazit modré okno **Windows protected your PC** (SmartScreen), protože instalační program je nový a není příliš často stahovaný. Klikněte na **More info** a potom na **Run anyway**. Spusťte ho pouze tehdy, pokud jste ho stáhli ze stránky vydání CamCraft.
4. Spusťte **CamCraft** z nabídky Start.

Pokud se aplikace při spuštění zavře, obraz zamrzne nebo potřebujete nahlásit problém, viz [řešení potíží ve Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Stáhněte `camcraft-<version>-macos-arm64.dmg`. Je určen pro počítače Mac s Apple Silicon (M1 nebo novější).
2. Otevřete ho a přetáhněte `CamCraft.app` do složky Applications.
3. Otevřete CamCraft ze složky Applications. Pokud macOS hlásí, že aplikaci nemůže ověřit, nebo ji zablokuje, nejprve se ji jednou pokuste otevřít. Pokud staženému souboru důvěřujete, přejděte do **System Settings → Privacy & Security**, sjeďte dolů a zvolte **Open Anyway**. Viz [pokyny společnosti Apple k prvnímu spuštění](https://support.apple.com/en-us/102445).

Vydání sestavená s přihlašovacími údaji Developer ID jsou podepsaná a notarizovaná. Ostatní sestavení používají podpis ad hoc, a proto může macOS 15 nebo novější vyžadovat výše uvedený krok.

## Linux

AppImage (libovolná distribuce; nic se neinstaluje):

1. Stáhněte soubor `.AppImage`.
2. Ve správci souborů na něj klikněte pravým tlačítkem, zvolte **Properties**, potom **Permissions** a povolte spouštění souboru jako programu (znění se liší podle prostředí plochy). V terminálu udělá totéž příkaz `chmod +x` použitý na tento soubor.
3. Poklepejte na soubor, nebo ho spusťte z terminálu.

Ubuntu nebo Debian: stáhněte `.deb`, otevřete ho instalátorem softwaru (nebo ho nainstalujte nástrojem pro správu balíčků) a potom spusťte **CamCraft** z nabídky aplikací, nebo spusťte `camcraft`.

## Další formáty

- **Přenosný ZIP pro Windows:** rozbalte ho kamkoli a spusťte `camcraft-ui.exe`.
- **Linux DEB nebo RPM:** nainstalujte balíček a spusťte **CamCraft** z nabídky aplikací, nebo spusťte `camcraft`.
- **Linux TAR.GZ:** rozbalte ho a z rozbalené složky spusťte `./camcraft-ui`.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, potom spusťte `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, potom `flatpak run io.github.NeoTech.Camcraft`. Běhové prostředí Freedesktop se poprvé stahuje samostatně.
- **Arch Linux:** nainstalujte `pkg.tar.zst` z vydání, nebo sestavte recept ve složce `aur/` repozitáře pomocí `makepkg -si`.
- **ZIP pro macOS:** rozbalte ho místo použití DMG. Aplikace se spouští z `CamCraft.app/Contents/MacOS/camcraft-ui` a nástroj příkazového řádku (`camcraft-cli`) i postprocesor (`post`) jsou ve stejné složce `MacOS`. Soubor se jmenuje `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` uvádí kontrolní součet každého souboru, pokud chcete stažený soubor ověřit.

## Co obsahují archivy

Přenosné archivy obsahují desktopovou aplikaci (`camcraft-ui`), nástroj příkazového řádku (`camcraft-cli`), samostatný postprocesor (`post`) a soubory, které aplikace potřebuje: postprocesory, definice strojů, ikony, písma a motivy. `TESTING.md` v každém archivu uvádí seznam kontrol pro ruční testování.

## Sestavení ze zdrojového kódu

Potřebujete Rust 1.95 nebo novější.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Příkazový řádek je popsán i se spustitelnými příklady v kapitole [Příkazový řádek](@/guide/automate/cli.md).

Dále: vaše první součást v kapitole [První spuštění](@/guide/getting-started/first-run.md).

---

**Navrhněte změnu:** [opravit překlad](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28cs%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122) nebo [opravit anglický text](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28cs%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=cs&commit=8384d13d6b021992e901fd94d44e89c5d7c2e122).
