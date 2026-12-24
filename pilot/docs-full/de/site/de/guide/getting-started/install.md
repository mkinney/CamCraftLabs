+++
title = "Installation"
description = "Laden Sie die eine Datei für Ihren Computer herunter und installieren Sie sie, Schritt für Schritt."
weight = 1
aliases = ["guide/install/"]
+++

> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://github.com/NeoTech/Camcraft/blob/main/site/content/guide/getting-started/install.md>.

> Diese Seite ist eine maschinelle Übersetzung. Ein Muttersprachler hat sie noch nicht geprüft. Weicht sie von der englischen Seite ab, gilt die englische Seite.

CamCraft ist Software vor Version 1.0 zum Testen. Bevor Sie Metall zerspanen, prüfen Sie jedes Programm in der eigenen Simulation Ihrer Maschine und machen Sie einen Trockenlauf mit ausgeschalteter Arbeitsspindel und angehobenem Z.

Zum Herunterladen brauchen Sie kein GitHub-Konto. Öffnen Sie das [neueste Release](https://github.com/NeoTech/Camcraft/releases/latest), scrollen Sie nach unten zur Liste **Assets** und klicken Sie auf eine Datei. Ignorieren Sie die zwei Dateien mit dem Namen **Source code**: Sie sind für Programmierer.

## Welche Datei lade ich herunter?

| Ihr Computer | Diese Datei herunterladen | Danach |
|---|---|---|
| Windows | `camcraft-<version>-win-x64-setup.exe`, zum Beispiel `camcraft-0.30.0-win-x64-setup.exe` | Doppelklicken Sie darauf und folgen Sie dem Installationsprogramm. |
| Mac mit Apple Silicon (M1 oder neuer) | `camcraft-<version>-macos-arm64.dmg`, zum Beispiel `camcraft-0.30.0-macos-arm64.dmg` | Öffnen Sie sie und ziehen Sie CamCraft nach Applications (Programme). |
| Linux | `camcraft-<version>-linux-x86_64.AppImage`, zum Beispiel `camcraft-0.30.0-linux-x86_64.AppImage`, oder unter Ubuntu oder Debian die `.deb`-Datei | Siehe die Linux-Schritte unten. |

`<version>` steht für die Release-Nummer, zum Beispiel `0.30.0`. Ihre Datei hat die Nummer im Namen.

Intel-Macs: Es gibt noch keinen fertigen Download; fragen Sie auf [Discord](https://discord.gg/bBWjkAgX5) nach.

## Windows

1. Laden Sie `camcraft-<version>-win-x64-setup.exe` herunter.
2. Doppelklicken Sie auf die Datei. Sie installiert nur für Ihren Benutzer und fragt nicht nach einem Administratorkennwort.
3. Windows zeigt möglicherweise ein blaues Fenster **Windows protected your PC** (SmartScreen) an, weil das Installationsprogramm neu ist und noch nicht oft heruntergeladen wurde. Klicken Sie auf **More info** und dann auf **Run anyway**. Führen Sie es nur aus, wenn Sie es von der Release-Seite von CamCraft heruntergeladen haben.
4. Starten Sie **CamCraft** über das Startmenü.

Wenn die App beim Start schließt, die Anzeige einfriert oder Sie ein Problem melden müssen, siehe [Fehlerbehebung unter Windows](@/guide/reference/windows-troubleshooting.md).

## macOS

1. Laden Sie `camcraft-<version>-macos-arm64.dmg` herunter. Die Datei ist für Macs mit Apple Silicon (M1 oder neuer).
2. Öffnen Sie sie und ziehen Sie `CamCraft.app` nach Applications (Programme).
3. Öffnen Sie CamCraft aus Applications (Programme). Wenn macOS meldet, dass es die App nicht überprüfen kann, oder sie blockiert, versuchen Sie zuerst einmal, die App zu öffnen. Wenn Sie dem Download vertrauen, gehen Sie zu **System Settings → Privacy & Security**, scrollen Sie nach unten und wählen Sie **Open Anyway**. Siehe [Apples Anleitung zum ersten Start](https://support.apple.com/en-us/102445).

Releases, die mit Developer-ID-Zugangsdaten gebaut wurden, sind signiert und notarisiert. Andere Builds verwenden eine Ad-hoc-Signatur; deshalb verlangt macOS 15 oder neuer möglicherweise den obigen Schritt.

## Linux

AppImage (jede Distribution; es wird nichts installiert):

1. Laden Sie die `.AppImage`-Datei herunter.
2. Klicken Sie in Ihrem Dateimanager mit der rechten Maustaste darauf, wählen Sie **Properties**, dann **Permissions**, und erlauben Sie das Ausführen der Datei als Programm (der Wortlaut hängt von der Desktop-Umgebung ab). Im Terminal bewirkt `chmod +x` für die Datei dasselbe.
3. Doppelklicken Sie auf die Datei oder führen Sie sie im Terminal aus.

Ubuntu oder Debian: Laden Sie die `.deb`-Datei herunter, öffnen Sie sie mit Ihrer Softwareinstallation (oder installieren Sie sie mit Ihrem Paketwerkzeug) und starten Sie dann **CamCraft** über das Anwendungsmenü oder führen Sie `camcraft` aus.

## Andere Formate

- **Portables ZIP für Windows:** Entpacken Sie es an einen beliebigen Ort und führen Sie `camcraft-ui.exe` aus.
- **Linux DEB oder RPM:** Installieren Sie das Paket und starten Sie **CamCraft** über das Anwendungsmenü oder führen Sie `camcraft` aus.
- **Linux TAR.GZ:** Entpacken Sie das Archiv und führen Sie `./camcraft-ui` aus dem entpackten Ordner aus.
- **Snap:** `sudo snap install --dangerous ./camcraft-*.snap`, dann `camcraft` ausführen.
- **Flatpak:** `flatpak install --user ./camcraft-*.flatpak`, dann `flatpak run io.github.NeoTech.Camcraft`. Die Freedesktop-Laufzeitumgebung wird beim ersten Mal separat heruntergeladen.
- **Arch Linux:** Installieren Sie `pkg.tar.zst` aus dem Release oder bauen Sie das Rezept im Ordner `aur/` des Repositorys mit `makepkg -si`.
- **macOS ZIP:** Entpacken Sie dieses Archiv, anstatt das DMG zu verwenden. Die App läuft aus `CamCraft.app/Contents/MacOS/camcraft-ui`, und das Befehlszeilenwerkzeug (`camcraft-cli`) und der Postprozessor (`post`) liegen im selben Ordner `MacOS`. Die Datei ist `camcraft-<version>-macos-arm64.zip`.
- `SHA256SUMS.txt` führt für jede Datei eine Prüfsumme auf, falls Sie einen Download überprüfen möchten.

## Was die Archive enthalten

Die portablen Archive enthalten die Desktop-App (`camcraft-ui`), das Befehlszeilenwerkzeug (`camcraft-cli`), den eigenständigen Postprozessor (`post`) und die Dateien, die die App braucht: Postprozessoren, Maschinendefinitionen, Symbole, Schriftarten und Themen. `TESTING.md` in jedem Archiv führt Prüfungen für Tests von Hand auf.

## Aus dem Quellcode bauen

Sie benötigen Rust 1.95 oder neuer.

```sh
cargo run   --release -p camcraft-ui                       # build and start the app
cargo build --release -p camcraft-app --bin camcraft-cli   # headless command line
cargo build --release -p camcraft-post --bin post          # standalone post processor
```

Die Befehlszeile ist mit ausführbaren Beispielen unter [Befehlszeile](@/guide/automate/cli.md) beschrieben.

Weiter: Ihr erstes Teil unter [Erster Start](@/guide/getting-started/first-run.md).

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28de%29&what=translation&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20camcraft%20guide%2Fgetting-started%2Finstall.md%20%28de%29&what=English%20text&page=camcraft%3A%20site%2Fcontent%2Fguide%2Fgetting-started%2Finstall.md&language=de&commit=322142d5cf2901be4c9e3dea06ccb520d668ee07).
