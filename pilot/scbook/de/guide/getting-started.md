> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://docs.solidcraft.io/guide/getting-started.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/getting-started.html>.

> Inoffizielle, maschinell übersetzte PILOT-Fassung des SolidCraft-Handbuchs, nur zur Evaluierung. Nicht von einem Muttersprachler geprüft; nicht von SolidCraft befürwortet. Das englische Original ist maßgebend: <https://docs.solidcraft.io/guide/getting-started.html>.

# Erste Schritte

SolidCraft läuft auf Ihrem Desktop (Windows, macOS und Linux) oder in einem Webbrowser. Designs werden als `.sc`-Dateien gespeichert.

## Desktop

Laden Sie den Installer für Ihr System im [Download-Abschnitt der README](https://github.com/tangency-labs/solidcraft#download) oder auf der [Releases-Seite](https://github.com/tangency-labs/solidcraft/releases) herunter, und folgen Sie dann den Schritten für Ihr System weiter unten.

### Die Startseite

SolidCraft öffnet sich mit der Startseite; das Haus oben links führt zu ihr zurück.

<img class="dark-ui" src="../media/getting-started/start.png" alt="The start page, numbered 1 to 6">
<img class="light-ui" src="../media/getting-started/start.light.png" alt="The start page, numbered 1 to 6">

**1** Ein neues Design in Millimetern (oder daneben in Zoll) · **2** Ein gespeichertes Design öffnen · **3** Eine STEP-, IGES- oder Netzdatei als neues Design importieren · **4** Zuletzt geöffnete Designs · **5** Beispiele zum Erkunden · **6** Das Menü „Datei“: Speichern, Exportieren, Einstellungen, Tastenkürzel

Ein Beispiel öffnet sich als gewöhnliches Design, das Sie ändern können; ein Klick auf seine Kachel genügt.

<video src="../media/getting-started/sample.mp4" autoplay loop muted playsinline controls width="100%" aria-label="Clicking the Sample Plate tile on the start page: the sample opens, and the view turns to look round it"></video>

Von dort aus zeigt [Eine Tour durch das Fenster](ui-tour.md), was wo ist, und [Skizzieren Schritt für Schritt](sketching.md#step-by-step) beginnt ein eigenes Bauteil.

### Installation unter Windows

Der Installer (`solidcraft-windows-x64.msi`, auch für ARM64- und 32-Bit-PCs) fragt, für wen SolidCraft installiert wird:

- **Install for all users (needs admin)**, die Vorgabe: nach `C:\Program Files\SolidCraft`, mit dem Startmenüeintrag, `.sc`-Dateien und `solidcraft://`-Links, die für alle auf dem Computer eingerichtet werden. Windows fragt nach der Erlaubnis eines Administrators.
- **Install just for me**: nach `%LocalAppData%\Programs\SolidCraft`, mit dem Startmenüeintrag, `.sc`-Dateien, `solidcraft://`-Links und `solidcraft-cli` im PATH, nur für Ihr Konto eingerichtet. Es ist kein Administrator nötig.

Stille Installationen, Updates und beide Installationsarten auf einem Computer sind in der [Installationsreferenz](install-reference.md#windows) beschrieben.

### macOS

Öffnen Sie die Release-Datei `.dmg` für Ihren Mac (`aarch64` für Apple Silicon, `x86_64` für Intel) und ziehen Sie `SolidCraft.app` auf „Programme“ (Applications).

Die Release-Datei `.dmg` ist mit einer Developer ID signiert und von Apple notarisiert, und die App und das Disk-Image tragen das Notarisierungsticket. Daher öffnet macOS SolidCraft normal, auch offline.

Eine Kopie, die Sie selbst bauen, oder eine aus einem Fork ohne Signaturschlüssel, ist ad hoc signiert und nicht notarisiert. Deshalb sperrt macOS den ersten Start mit "SolidCraft can't be opened, because Apple can't verify if the app is vulnerable". Öffnen Sie **System Settings › Privacy & Security**, scrollen Sie zur Meldung über SolidCraft, klicken Sie auf **Trotzdem öffnen** und bestätigen Sie: Danach öffnet sich die App normal.

<a id="linux-appimage"></a>

### Linux AppImage

Machen Sie die heruntergeladene `.AppImage`-Datei ausführbar und öffnen Sie sie. Beim ersten Mal fügt sie SolidCraft zum Menü Ihres Desktops hinzu. Wenn sie nicht startet, lesen Sie die [Installationsreferenz](install-reference.md#linux-appimage).

### Linux-apt-Repository

Fügen Sie unter Debian, Ubuntu, Mint, Pop!_OS und anderen Debian-basierten Distributionen (x86-64 und ARM64, glibc 2.35 oder neuer: Ubuntu 22.04, Debian 12 und später) einmal das apt-Repository von SolidCraft hinzu. Danach bringt `sudo apt update && sudo apt upgrade` jedes neue Release wie jedes andere Paket:

```sh
sudo apt install -y curl gpg
curl -fsSL https://apt.solidcraft.io/solidcraft.gpg | sudo gpg --dearmor --yes -o /usr/share/keyrings/solidcraft.gpg
echo "deb [signed-by=/usr/share/keyrings/solidcraft.gpg] https://apt.solidcraft.io stable main" | sudo tee /etc/apt/sources.list.d/solidcraft.list
sudo apt update
sudo apt install solidcraft
```

### Linux Flatpak

Installieren Sie Flatpak mit dem Paketmanager Ihrer Distribution. Für eine Installation, die Updates erhält, fügen Sie derselben Benutzerinstallation Flathub für die erforderliche Freedesktop-Runtime und den SolidCraft-Anwendungs-Feed hinzu:

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --user --if-not-exists solidcraft https://docs.solidcraft.io/flatpak/solidcraft.flatpakrepo
flatpak install --user solidcraft io.tangencylabs.solidcraft
flatpak run io.tangencylabs.solidcraft
```

<a id="linux-snap"></a>

### Linux Snap

Laden Sie unter Ubuntu und anderen Distributionen mit snapd das [Snap-Paket für x86-64](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-x86_64.snap) oder das [Snap-Paket für ARM64](https://github.com/tangency-labs/solidcraft/releases/latest/download/solidcraft-linux-aarch64.snap) des neuesten Releases herunter. Öffnen Sie ein Terminal im Download-Ordner und installieren Sie das Paket für Ihren Computer.

Für x86-64:

```sh
sudo snap install --dangerous ./solidcraft-linux-x86_64.snap
```

Für ARM64:

```sh
sudo snap install --dangerous ./solidcraft-linux-aarch64.snap
```

Snap-Installationen werden nicht automatisch aktualisiert; die Einzelheiten stehen in der [Installationsreferenz](install-reference.md#linux-snap).

### Selbst bauen

Um SolidCraft aus dem Quellcode zu bauen, installieren Sie [rustup](https://rustup.rs/), das beim ersten Aufruf von `cargo` im Repository die Rust-Version installiert, die das Repository festlegt (`rust-toolchain.toml`, 1.100.1):

```sh
git clone https://github.com/tangency-labs/solidcraft && cd solidcraft
cargo run --release -p solidcraft -- --sample   # opens with a sample part
```

`solidcraft part.step` öffnet eine STEP-, IGES-, 3MF-, STL- oder OBJ-Datei als neues Design, und `solidcraft design.sc` öffnet ein gespeichertes Design. Windows-Builds werden unter Linux mit `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft` cross-kompiliert.

## Web

Dieselbe App läuft im Browser: [SolidCraft im Web öffnen](../app/). Designs werden im privaten Dateispeicher des Browsers gespeichert, der HTTPS oder localhost braucht. Nach dem ersten Besuch funktioniert sie auch offline.

Browser, die Web-Apps installieren können, fügen **App installieren…** zum Menü „Datei“ hinzu: Es installiert SolidCraft als App mit eigenem Fenster und eigenem Starter-Symbol, die wie die Seite offline funktioniert. In Chrome, Edge und anderen Chromium-Browsern zeigt es die Installationsaufforderung des Browsers, und sobald SolidCraft installiert ist, verschwindet der Eintrag. Safari hat keine solche Aufforderung, deshalb zeigt der Eintrag stattdessen die Schritte: Share › Add to Home Screen auf dem iPhone und iPad, File › Add to Dock auf einem Mac (Safari 17 oder neuer).

Frühe Builds zum Ausprobieren, Links, die ein Design öffnen, das Einbetten in eine Seite, Selbst-Hosting mit Docker und Eigenheiten der Browser stehen in der [Installations- und Hosting-Referenz](install-reference.md#web-app).

<a id="cli"></a>

## CLI

`solidcraft-cli` führt dieselben Befehle ohne Fenster aus:

```sh
cargo run --release -p solidcraft-cli -- commands                       # every command, as JSON
cargo run --release -p solidcraft-cli -- run examples/bracket.json --out bracket.step
cargo run --release -p solidcraft-cli -- eval examples/bracket.json     # volume, area, faces…
cargo run --release -p solidcraft-cli -- snapshot examples/bracket.json --out bracket.png
cargo run --release -p solidcraft-cli -- exec solid.box '{"length": 20, "width": 10, "height": 5}'
cargo run --release -p solidcraft-cli -- run mechanism.json --in arm.sc  # with a motion.export_animation step: a GIF
```

Ein Skript ist eine Liste von Befehlen:

```json
{"commands": [
  {"command": "sketch.create", "params": {"plane": "XY"}},
  {"command": "sketch.rectangle.two_point", "params": {"p0": [0, 0], "p1": [40, 30]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "solid.extrude", "params": {"distance": 20}},
  {"command": "solid.fillet", "params": {"edges": [[0, 0, 10]], "radius": 3}}
]}
```

![Das Winkel-Beispiel, gerendert mit solidcraft-cli snapshot](../generated/bracket.png)

Einheiten sind Millimeter und Grad, sofern ein Ausdruck nichts anderes sagt (`"1 in"`, `"30 deg"`), und Z zeigt nach oben.

Die [Kommandozeilen-Referenz](cli-reference.md) behandelt Bilder mit `snapshot`, den Exit-Status, die Netzqualität, das Setzen von Parametern für einen Lauf, Zeitmessungen und das Umwandeln eines Designs in ein Skript.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fgetting-started.md%20%28de%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=de&commit=6bd4f8ebfa7ab119e8cd663a6d4a5ed74ae655f5) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fgetting-started.md%20%28de%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=de&commit=6bd4f8ebfa7ab119e8cd663a6d4a5ed74ae655f5).
