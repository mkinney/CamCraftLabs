+++
title = "Instal·lació"
description = "Descarregueu l'únic fitxer per al vostre ordinador i instal·leu-lo, pas a pas."
weight = 1
aliases = ["guide/install/"]
+++

> **Treball en curs.** Aquesta és una vista prèvia de la traducció, no la documentació oficial. Per a la documentació real, aneu a <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Aquesta pàgina és una traducció automàtica. Cap parlant nadiu no l'ha revisada encara. Si difereix de la pàgina en anglès, la pàgina en anglès és la correcta. La terminologia de taller d'aquest idioma és menys segura que la dels altres idiomes.

CamCraft és programari anterior a la versió 1.0, per fer proves. Abans de tallar metall, comproveu cada programa a la simulació pròpia de la vostra màquina i feu-ne una prova en buit amb el capçal aturat i Z aixecat.

No necessiteu un compte de GitHub per fer la descàrrega. Obriu la [versió més recent](https://github.com/NeoTech/Camcraft/releases/latest), desplaceu-vos avall fins a la llista **Assets** i feu clic en un fitxer. Ignoreu els dos fitxers anomenats **Source code**: són per a programadors.

## Quin fitxer he de descarregar?

| El vostre ordinador | Descarregueu aquest fitxer | Després |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, per exemple `camcraft-0.30.0-win-x64-setup.exe` | Feu-hi doble clic i seguiu l'instal·lador. |
| Mac amb Apple Silicon (M1 o posterior) | `camcraft-<version>-macos-arm64.dmg`, per exemple `camcraft-0.30.0-macos-arm64.dmg` | Obriu-lo i arrossegueu CamCraft a Applications. |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, per exemple `camcraft-0.30.0-linux-x86_64.AppImage`, o el `.deb` a Ubuntu o Debian | Vegeu els passos per a Linux més avall. |

`<version>` representa el número de versió, com ara `0.30.0`. El vostre fitxer porta el número al nom.

Mac amb Intel: encara no hi ha cap descàrrega preparada; pregunteu-ho a [Discord](https://discord.gg/bBWjkAgX5).

## Windows

1. Descarregueu `camcraft-<version>-win-x64-setup.exe`.
2. Feu-hi doble clic. S'instal·la només per al vostre usuari i no demana cap contrasenya d'administrador.
3. Pot ser que Windows mostri un quadre blau **Windows protected your PC** (SmartScreen), perquè l'instal·lador és nou i no s'ha descarregat gaire. Feu clic a **More info** i després a **Run anyway**. Executeu-lo només si l'heu descarregat de la pàgina de versions de CamCraft.
4. Inicieu **CamCraft** des del menú Inici.

Si l'aplicació es tanca en arrencar, la pantalla es congela o heu d'informar d'un problema, vegeu [Resolució de problemes a Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Descarregueu `camcraft-<version>-macos-arm64.dmg`. És per a Mac amb Apple Silicon (M1 o posterior).
2. Obriu-lo i arrossegueu `CamCraft.app` a Applications.
3. Obriu CamCraft des d'Applications. Si macOS diu que no pot comprovar l'aplicació o la bloqueja, proveu primer d'obrir-la una vegada. Si confieu en la descàrrega, aneu a **System Settings → Privacy & Security**, desplaceu-vos avall i trieu **Open Anyway**. Vegeu [les instruccions d'Apple per al primer inici](https://support.apple.com/en-us/102445).

Les versions compilades amb credencials Developer ID estan signades i notariades. Les altres compilacions fan servir una signatura ad hoc, i per això macOS 15 o posterior pot demanar el pas anterior.

## Linux

AppImage (qualsevol distribució; no s'instal·la res):

1. Descarregueu el fitxer `.AppImage`.
2. Al gestor de fitxers, feu-hi clic amb el botó dret, trieu **Properties**, després **Permissions**, i permeteu executar el fitxer com a programa (el text varia segons l'escriptori). En un terminal, aplicar `chmod +x` al fitxer fa el mateix.
3. Feu doble clic al fitxer o executeu-lo des del terminal.

Ubuntu o Debian: descarregueu el `.deb`, obriu-lo amb el vostre instal·lador de programari (o instal·leu-lo amb la vostra eina de paquets), i després inicieu **CamCraft** des del menú d'aplicacions o executeu `camcraft`.

## Altres formats

- **ZIP portàtil per a Windows:** descomprimiu-lo a qualsevol lloc i executeu `camcraft-ui.exe`.
- **DEB o RPM per a Linux:** instal·leu el paquet i inicieu **CamCraft** des del menú d'aplicacions, o executeu `camcraft`.
- **TAR.GZ per a Linux:** extraieu-lo i executeu `./camcraft-ui` des de la carpeta extreta.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap` i després executeu `camcraft`.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak` i després `flatpak run io.github.NeoTech.Camcraft`. L'entorn d'execució Freedesktop es descarrega a part la primera vegada.
- **Arch Linux:** instal·leu el `pkg.tar.zst` de la versió publicada, o compileu la recepta de la carpeta `aur/` del repositori amb `makepkg -si`.
- **ZIP per a macOS:** extraieu-lo en lloc de fer servir el DMG. L'aplicació s'executa des de `CamCraft.app/Contents/MacOS/camcraft-ui`, i l'eina de línia d'ordres (`camcraft-cli`) i el postprocessador (`post`) són a la mateixa carpeta `MacOS`. El fitxer és `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` llista una suma de verificació per a cada fitxer, si voleu verificar una descàrrega.

## Què hi ha als arxius comprimits

Els arxius portàtils inclouen l'aplicació d'escriptori (`camcraft-ui`), l'eina de línia d'ordres (`camcraft-cli`), el postprocessador autònom (`post`) i els recursos que necessita l'aplicació: postprocessadors, definicions de màquines, icones, tipus de lletra i temes. `TESTING.md` a cada arxiu llista les comprovacions per a proves manuals.

## Compilació a partir del codi font

Necessiteu Rust 1.95 o posterior.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

La línia d'ordres es descriu, amb exemples executables, a [Línia d'ordres](@/guide/automate/cli.md).

Següent: la vostra primera peça, a [Primera execució](@/guide/getting-started/first-run.md).

---

**Suggeriu un canvi:** [corregiu la traducció](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ca%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f) o [corregiu el text en anglès](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28ca%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=ca&commit=7610d3063e03536d7ea8f03aa14d12302a5dab9f).
