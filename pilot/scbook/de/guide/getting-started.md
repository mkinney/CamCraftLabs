> **In Arbeit.** Dies ist eine Vorschau der Übersetzung, nicht die offizielle Dokumentation. Die offizielle Dokumentation finden Sie unter <https://docs.solidcraft.io/guide/getting-started.html>.
>
> **Work in progress.** This is a translation preview, not the official documentation. For the real docs, go to <https://docs.solidcraft.io/guide/getting-started.html>.

> Inoffizielle, maschinell übersetzte PILOT-Fassung des SolidCraft-Handbuchs, nur zur Evaluierung. Nicht von einem Muttersprachler geprüft; nicht von SolidCraft befürwortet. Das englische Original ist maßgebend: <https://docs.solidcraft.io/guide/getting-started.html>.

# Erste Schritte

Die ausführbare Desktop-Datei ist `solidcraft`, die CLI ist `solidcraft-cli`, und Designs werden als `.sc` gespeichert (`.solidcraft`-Designs aus früheren Versionen lassen sich weiterhin öffnen, und Speichern behält ihren Namen bei). Designs, Einstellungen und eingerichtete Installationen aus Builds, die unter dem früheren Produktnamen veröffentlicht wurden, funktionieren weiterhin (siehe die [Kompatibilitätshinweise](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md)).

## Desktop

Laden Sie den Installer für Ihr System im [Download-Abschnitt der README](https://github.com/tangency-labs/solidcraft#download) oder auf der [Releases-Seite](https://github.com/tangency-labs/solidcraft/releases) herunter, oder bauen Sie ihn selbst mit [rustup](https://rustup.rs/), das beim ersten Aufruf von `cargo` im Repository die Rust-Version installiert, die das Repository festlegt (`rust-toolchain.toml`, 1.99.1):

```sh
git clone https://github.com/tangency-labs/solidcraft && cd solidcraft
cargo run --release -p solidcraft -- --sample   # opens with a sample part
```

`solidcraft part.step` öffnet eine STEP-, IGES-, 3MF-, STL- oder OBJ-Datei als neues Design, und `solidcraft design.sc` öffnet ein gespeichertes Design. Windows-Builds werden unter Linux mit `cargo xwin build --release --target x86_64-pc-windows-msvc -p solidcraft` cross-kompiliert.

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

Ein Update behält die Wahl bei: Der Installer und die **Installieren**-Schaltfläche von SolidCraft aktualisieren eine Installation für alle Benutzer wieder für alle Benutzer und eine Installation nur für Sie wieder nur für Sie. Beide können auf einem Computer vorhanden sein; jede wird für sich aktualisiert und deinstalliert, und solange beide vorhanden sind, öffnen Ihre eigenen `.sc`-Dateien und `solidcraft://`-Links die Kopie, die nur für Sie installiert ist.

Stille Installationen für Skripte und Bereitstellungswerkzeuge:

```bat
:: For all users (run as administrator), as before
msiexec /i solidcraft-windows-x64.msi /qn
:: Just for me, no administrator
msiexec /i solidcraft-windows-x64.msi ALLUSERS=2 MSIINSTALLPERUSER=1 /qn
:: Uninstall an install just for me
msiexec /x solidcraft-windows-x64.msi ALLUSERS=2 MSIINSTALLPERUSER=1 /qn
```

Ein stilles Update einer Installation nur für Sie braucht dieselben zwei Eigenschaften. Ohne sie gilt eine stille Installation für alle Benutzer, wie bisher immer. Eine Version kann für eine bestimmte Person nur auf eine Art installiert sein: Zum Wechseln deinstallieren Sie sie zuerst, oder installieren Sie eine neuere Version auf die andere Art. Windows Server erlaubt nur Administratoren, Installer auszuführen, solange die Richtlinie `DisableMsi` es nicht erlaubt; dort muss diese Richtlinie also für „nur für mich“ auf 0 gesetzt sein.

<a id="macos"></a>

### macOS

Öffnen Sie die Release-Datei `.dmg` für Ihren Mac (`aarch64` für Apple Silicon, `x86_64` für Intel) und ziehen Sie `SolidCraft.app` auf „Programme“ (Applications).

Die Release-Datei `.dmg` ist mit einer Developer ID signiert und von Apple notarisiert, und die App und das Disk-Image tragen das Notarisierungsticket. Daher öffnet macOS SolidCraft normal, auch offline.

Eine Kopie, die Sie selbst bauen, oder eine aus einem Fork ohne Signaturschlüssel, ist ad hoc signiert und nicht notarisiert. Deshalb sperrt macOS den ersten Start mit "SolidCraft can't be opened, because Apple can't verify if the app is vulnerable". Öffnen Sie **System Settings › Privacy & Security**, scrollen Sie zur Meldung über SolidCraft, klicken Sie auf **Trotzdem öffnen** und bestätigen Sie: Danach öffnet sich die App normal. Entfernen Sie stattdessen in einem Terminal das Quarantäne-Flag:

```sh
xattr -dr com.apple.quarantine /Applications/SolidCraft.app
```

Wenn Sie von einem Build aktualisieren, der unter dem früheren Produktnamen veröffentlicht wurde, befolgen Sie die [macOS-Upgrade-Hinweise](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md#macos), damit Sie ihn ersetzen und keine zweite Kopie installieren.

Tipp: Für die Bequemlichkeit auf der Kommandozeile legen Sie einen Symlink der ausführbaren Datei in `usr/local/bin` oder an einem anderen Ort in Ihrem `PATH` an.

```
sudo ln -s /Applications/SolidCraft.app/Contents/MacOS/SolidCraft /usr/local/bin/SolidCraft
sudo ln -s /Applications/SolidCraft.app/Contents/MacOS/solidcraft-cli /usr/local/bin/solidcraft-cli
```
`SolidCraft` und `solidcraft-cli` funktionieren nun nativ im Terminal.

### Linux AppImage

Beim ersten Öffnen des AppImage legt es einen Menüeintrag und Symbole unter `~/.local/share` an (`applications/io.tangencylabs.solidcraft.desktop`, `icons/hicolor`), damit der Desktop den richtigen Namen und das richtige Symbol zeigt. Es legt nichts an, wenn [appimaged](https://github.com/probonopd/go-appimage) bereits einen Eintrag für die Datei erstellt hat oder wenn ein Launcher wie Gear Lever oder AppImageLauncher es gestartet hat (und es entfernt den Eintrag, den SolidCraft zuvor angelegt hat). Um das dauerhaft abzuschalten, legen Sie eine leere Datei `~/.local/share/solidcraft/no-desktop-integration` an oder starten Sie das AppImage mit `SOLIDCRAFT_NO_DESKTOP_INTEGRATION=1`.

Wenn das AppImage nicht startet und eine FUSE-Meldung gefolgt von `execv error: No such file or directory` ausgibt, fängt AppImageLauncher 2.x es ab: Es kann AppImages nicht starten, die auf der statischen Runtime gebaut sind, wie das von SolidCraft. Aktualisieren Sie AppImageLauncher auf 3.0 (bisher nur als Betas veröffentlicht; 3.0.0-beta-3 oder neuer funktioniert) oder entfernen Sie es.

### Linux-apt-Repository

Fügen Sie unter Debian, Ubuntu, Mint, Pop!_OS und anderen Debian-basierten Distributionen (x86-64 und ARM64, glibc 2.35 oder neuer: Ubuntu 22.04, Debian 12 und später) einmal das apt-Repository von SolidCraft hinzu. Danach bringt `sudo apt update && sudo apt upgrade` jedes neue Release wie jedes andere Paket:

```sh
sudo apt install -y curl gpg
curl -fsSL https://apt.solidcraft.io/solidcraft.gpg | sudo gpg --dearmor --yes -o /usr/share/keyrings/solidcraft.gpg
echo "deb [signed-by=/usr/share/keyrings/solidcraft.gpg] https://apt.solidcraft.io stable main" | sudo tee /etc/apt/sources.list.d/solidcraft.list
sudo apt update
sudo apt install solidcraft
```

Eine `.deb`-Datei, die Sie von Hand installiert haben, ist dasselbe Paket: Nach diesen Schritten aktualisiert apt sie.

`stable` enthält die Releases. Für auch die Vorabversionen, bevor sie ein Release werden, verwenden Sie in `/etc/apt/sources.list.d/solidcraft.list` `beta` anstelle von `stable`; `beta` erhält außerdem jedes Release, sodass es nie zurückfällt. Frühere Versionen bleiben im Repository: `apt list -a solidcraft` listet sie auf, und `sudo apt install solidcraft=<version>` installiert eine davon.

Das Repository ist mit dem Schlüssel `351D F6E7 4FC0 7720 4207 6E3C FD26 3F95 FCB8 C01A` signiert (`gpg --show-keys /usr/share/keyrings/solidcraft.gpg` zeigt ihn an). So entfernen Sie das Repository: `sudo rm /etc/apt/sources.list.d/solidcraft.list /usr/share/keyrings/solidcraft.gpg`.

### Linux Flatpak

Installieren Sie Flatpak mit dem Paketmanager Ihrer Distribution. Für eine Installation, die Updates erhält, fügen Sie derselben Benutzerinstallation Flathub für die erforderliche Freedesktop-Runtime und den SolidCraft-Anwendungs-Feed hinzu:

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak remote-add --user --if-not-exists solidcraft https://docs.solidcraft.io/flatpak/solidcraft.flatpakrepo
flatpak install --user solidcraft io.tangencylabs.solidcraft
flatpak run io.tangencylabs.solidcraft
```

Ein SolidCraft-Remote, das hinzugefügt wurde, bevor das Projekt zu `docs.solidcraft.io` (von `bherbruck.github.io`) umgezogen ist, findet keine Updates mehr. Setzen Sie es auf die neue Adresse und aktualisieren Sie dann: `flatpak remote-modify --user --url=https://docs.solidcraft.io/flatpak/repo/ solidcraft` und `flatpak update --user`.

Frühere Releases verwendeten die Anwendungs-ID `ai.storyteller.solidcraft`. Wenn Sie diese aus dem SolidCraft-Remote installiert haben, meldet `flatpak update --user` sie als end-of-life und bietet an, sie durch `io.tangencylabs.solidcraft` zu ersetzen; stimmen Sie zu, dann wandern Ihre Einstellungen und Autosaves mit. Wenn Sie ein `.flatpak`-Bundle installiert haben, installieren Sie das neue Bundle, starten Sie es einmal (es kopiert Ihre Einstellungen) und führen Sie dann `flatpak uninstall --user ai.storyteller.solidcraft` aus (siehe die [Kompatibilitätshinweise](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md#linux-app-id)).

Alternativ laden Sie die `.flatpak`-Datei des Releases für Ihre Architektur herunter und führen `flatpak install --user ./solidcraft-VERSION-linux-ARCH.flatpak` aus. Das Bundle liefert die Adresse des Flathub-Runtime-Repositorys mit; die Installation braucht trotzdem Internetzugang, um eine fehlende Runtime zu holen. Starten Sie mit `flatpak run io.tangencylabs.solidcraft`, statt nach einer `solidcraft`-Binärdatei des Hosts zu suchen. Dateien, die über Öffnen/Speichern gewählt werden, nutzen das Dateiauswahl-Portal des Desktops; Kommandozeilenpfade außerhalb von Dokumente brauchen möglicherweise eine bestimmte zusätzliche Dateisystemberechtigung.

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

`--dangerous` ist für ein lokales Paket ohne Snap-Store-Signatur erforderlich. Diese Installationen werden nicht automatisch aktualisiert. Prüfen Sie die [Releases-Seite](https://github.com/tangency-labs/solidcraft/releases) auf neuere Pakete.

Nach der Installation:

```sh
solidcraft                # or open SolidCraft from the app menu
solidcraft.cli --version  # the CLI, for scripts and `solidcraft.cli mcp`
```

Das Snap kann Designs in Ihrem Home-Ordner (nicht in versteckten Ordnern) und über die Dateiauswahl überall sonst öffnen. Für USB-Laufwerke und andere eingehängte Datenträger führen Sie einmal `sudo snap connect solidcraft:removable-media` aus.

## Web

Dieselbe App läuft im Browser: [SolidCraft im Web öffnen](../app/) (`?sample` öffnet das Beispielbauteil, `?webgl` erzwingt WebGL2, wo WebGPU fehlt oder Fehler macht; der Browser merkt sich das, bis `?webgpu` gesetzt wird, und eine aus Chrome oder Edge installierte App startet ebenfalls damit). Designs werden im privaten Dateispeicher des Browsers gespeichert, der HTTPS oder localhost braucht.

Die Web-App unter `/app/` ist immer das neueste Release. Zwei weitere Builds sind zum frühen Ausprobieren da: der [Release Candidate](../app-rc/) (die neueste `-rc`-Vorabversion; bis die erste erscheint, zeigt eine Seite das an) und der [Edge-Build](../app-edge/) (der aktuelle `main`, bei jeder Änderung neu gebaut). **Beide können fehlerhaft sein, und ein darin gespeichertes Design lässt sich im Release möglicherweise nicht öffnen.** Jeder hält seine Designs, Einstellungen und Wiederherstellungskopien getrennt von denen des Releases, sodass das Ausprobieren eines Builds nie ändert, was das Release sieht, und zwischen ihnen wird nichts kopiert: Um ein Design zu verschieben, speichern Sie es in dem einen in einer Datei und öffnen die Datei im anderen. Suchmaschinen wird gesagt, beide zu überspringen.

Nach dem ersten Besuch funktioniert die Web-App offline: Der Browser behält eine Kopie von ihr. Online erhält jeder Start den neuesten veröffentlichten Build (der Browser lädt ihn einmal herunter, wenn er sich ändert); offline, wenn das Netzwerk nicht innerhalb weniger Sekunden antwortet oder wenn ein neuer Build nicht vollständig heruntergeladen werden kann, startet die behaltene Kopie (und der Download läuft für den nächsten Start weiter).

Browser, die Web-Apps installieren können, fügen **App installieren…** zum Menü „Datei“ hinzu: Es installiert SolidCraft als App mit eigenem Fenster und eigenem Starter-Symbol, die wie die Seite offline funktioniert. In Chrome, Edge und anderen Chromium-Browsern zeigt es die Installationsaufforderung des Browsers, und sobald SolidCraft installiert ist, verschwindet der Eintrag. Safari hat keine solche Aufforderung, deshalb zeigt der Eintrag stattdessen die Schritte: Share › Add to Home Screen auf dem iPhone und iPad, File › Add to Dock auf einem Mac (Safari 17 oder neuer).

Um sie selbst zu bauen:

```sh
rustup target add wasm32-unknown-unknown
cd apps/solidcraft-web && trunk serve --release --no-autoreload
```

Die Offline-Nutzung braucht `--no-autoreload`: Das Live-Reload von Trunk verändert die Seite beim Ausliefern, sodass sie nicht mehr zu dem Build passt, den der Browser behalten würde. Debug-Builds (`trunk serve`) behalten nie eine Kopie.

### Design-Links und Einbettungen

Verwenden Sie `?open=<encoded HTTPS URL>`, um ein gehostetes `.sc`-Design als ungespeicherte Kopie zu öffnen, einschließlich seines Verlaufs, seiner Abhängigkeiten und Gelenke. Codieren Sie die URL mit `encodeURIComponent`, wenn sie Abfrageparameter enthält. Der Host muss CORS-Anfragen vom Ursprung der App erlauben. Downloads, auch von umgeleiteten URLs, müssen HTTPS verwenden oder beim eigenen Ursprung der App bleiben und in die Größengrenze von Datei > Design öffnen passen. Fehlgeschlagene Downloads und ungültige Designs zeigen einen Fehler und lassen das leere Design stehen.

Beim Selbst-Hosting wird `?open=/dutchman/jobs/abc/part.sc` gegen den Ursprung der Seite aufgelöst, mit dessen Schema und Port, auch mit einfachem HTTP in einem LAN. Eine vollständige URL desselben Ursprungs wird ebenfalls akzeptiert; andere absolute URLs verlangen weiterhin HTTPS. Stellen Sie zum Beispiel in Compose einen Reverse-Proxy-Dienst bereit, der `/` an `solidcraft:8080` und `/dutchman/` an einen Konverter-Dienst leitet. Der Konverter kann auf `/?open=/dutchman/jobs/abc/part.sc` verlinken, ohne eigenen Ursprung oder CORS-Einrichtung. Pfade müssen mit genau einem `/` beginnen; protokollrelative Pfade (`//`), Backslashes, Steuerzeichen und dekodierte `..`-Segmente werden abgelehnt. Weiterleitungen müssen bei HTTPS oder dem eigenen Ursprung der Seite enden. Der Einbettungsmodus und **In SolidCraft öffnen** behalten den Pfad bei.

Fügen Sie `embed` hinzu, um Ansichtsfenster, Zeitleiste, Browserbaum und Gelenk-Bedienelemente ohne Multifunktionsleiste, Dateimenüs oder Startseite zu zeigen:

```html
<iframe src="https://docs.solidcraft.io/app/?embed&open=https://example.org/arm.sc"
        width="960" height="540" title="Arm design"></iframe>
```

Eingebettete Designs speichern keine Designs, Einstellungen oder Wiederherstellungskopien im Browserspeicher und fragen nicht vor dem Entladen. **In SolidCraft öffnen** öffnet denselben Link in der vollen App in einem neuen Tab. `?embed` ohne `open` behält das normale App-Layout.

Verwenden Sie stattdessen `embed=editor` für eine Seite, die die Designs selbst verwaltet und Personen im Frame modellieren lässt. Es braucht kein `open`:

```html
<iframe src="https://docs.solidcraft.io/app/?embed=editor"
        width="1280" height="800" title="Modelling"></iframe>
```

Die Multifunktionsleiste, der Browserbaum, die Zeitleiste und die Eigenschaften bleiben; die Anwendungsleiste und die Startseite nicht. Strg+N, Strg+O, Strg+S, Strg+W und Strg+, tun dort nichts, weil sie der Seite gehören; Strg+Z und Strg+Y machen weiterhin rückgängig und stellen wieder her. Wie bei `embed` wird nichts im Browserspeicher behalten: Die Seite bringt das Design über die Steuerungsmethoden `document.export` und `document.import` hinein und heraus.

### Selbst-Hosting mit Docker

Die Web-App gibt es auch als Container-Image, `ghcr.io/tangency-labs/solidcraft-web`, für Linux auf x86_64 und ARM64: `latest` ist das neueste Release, `0.14.0` oder `0.14` ein Release, `edge` das neueste `main`. Es liefert die App mit nginx auf Port 8080 aus und behält nichts auf dem Server: Designs bleiben im Browser des jeweiligen Besuchers.

```sh
docker run -d --name solidcraft -p 8080:8080 --restart unless-stopped ghcr.io/tangency-labs/solidcraft-web:latest
```

Oder mit Docker Compose, mit [`packaging/docker/compose.yaml`](https://github.com/tangency-labs/solidcraft/blob/main/packaging/docker/compose.yaml) (`SOLIDCRAFT_PORT` wählt einen anderen Port):

```sh
docker compose -f packaging/docker/compose.yaml up -d      # start
docker compose -f packaging/docker/compose.yaml pull && docker compose -f packaging/docker/compose.yaml up -d   # update
docker compose -f packaging/docker/compose.yaml up -d --build   # build the image from your checkout instead
```

Öffnen Sie dann `http://localhost:8080/`. Auf einem anderen Rechner speichert der Browser Designs nur über HTTPS, schalten Sie also einen Reverse-Proxy mit Zertifikat davor (Caddy, Traefik, nginx); die App funktioniert unter jedem URL-Pfad, zum Beispiel `https://example.com/cad/`. Um das Image ohne Compose zu bauen, vom Repository-Stammverzeichnis aus: `docker build -f packaging/docker/Dockerfile -t solidcraft-web .`

### 3D-Maus im Browser

Die Web-App liest eine 3Dconnexion SpaceMouse oder einen SpaceNavigator über die Gamepad-API des Browsers, mit demselben Schalter und derselben Geschwindigkeit unter Preferences › Navigation wie die Desktop-App. Edge und Chrome lesen das Gerät unverändert. Ein Browser zeigt einer Seite ein Gamepad erst, wenn es dort bewegt wurde. Wenn zunächst nichts geschieht, drücken Sie die Kappe also einmal kräftig. 3DxWare macht aus der Kappe in Browsern außerdem Mausrad-Zoom; solange sich die Kappe bewegt, ignoriert die Web-App das Rad und liest die Kappe selbst. Bevor der Browser die Kappe der Seite zeigt, kommt dieser Zoom noch durch, daher kann der erste Druck nach dem Öffnen der Seite ein wenig zoomen.

Firefox listet 3D-Mäuse nicht auf ([Mozilla-Fehler 1226575](https://bugzilla.mozilla.org/show_bug.cgi?id=1226575)). Unter Windows listet er den virtuellen Joystick von 3DxWare auf, der stattdessen die Kappe übertragen kann. Speichern Sie dies als `%APPDATA%\3Dconnexion\3DxWare\Cfg\Firefox.xml` und starten Sie dann Firefox neu (und 3DxWare, falls die Kappe weiterhin nur zoomt). Es ändert nur Firefox: Dort sendet 3DxWare die sechs Achsen der Kappe an den Joystick statt an das Mausrad. Löschen Sie die Datei, um es rückgängig zu machen.

```xml
<?xml version="1.0" encoding="UTF-8"?>
<AppCfg Default="false" xmlns="" CfgFormatVersion="1.3" ThisFileVersion="1.1">
  <AppInfo>
    <Signature>
      <Name>STR_FIREFOX</Name>
      <ExecutableName>FIREFOX.EXE</ExecutableName>
      <Transport>KMJ</Transport>
    </Signature>
    <Options/>
  </AppInfo>
  <CfgProperties>
    <ID>ID_STR_FIREFOX</ID>
    <Name>STR_FIREFOX</Name>
    <InheritsFromID>ID_STR_FIREFOX</InheritsFromID>
  </CfgProperties>
  <Devices>
    <Device>
      <ID>ID_Standard_3D_Mouse</ID>
      <AxisBank>
        <Name>STR_DEFAULT_BANK</Name>
        <ID>Default</ID>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_X</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_X</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Y</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Y</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Z</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Z</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Rx</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Rx</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Ry</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Ry</ActionID></Output></Axis>
        <Axis><Enabled>true</Enabled><Input><ActionID>HIDMultiAxis_Rz</ActionID><Min>-512</Min><Max>511</Max><Deadband>0</Deadband></Input><Output><ActionID>HIDJoystick_Rz</ActionID></Output></Axis>
      </AxisBank>
    </Device>
  </Devices>
</AppCfg>
```

### Umschalt+Rechtsklick in Firefox

In Firefox öffnet das Halten von Umschalt beim Rechtsklick das eigene Menü von Firefox (Save Image As…, Inspect und so weiter), und eine Webseite kann das nicht verhindern. SolidCraft öffnet unter dem Menü von Firefox kein eigenes Menü und meldet in der Statuszeile, dass der Browser den Klick übernommen hat. Unter Linux sieht SolidCraft den Klick gar nicht: Die Fläche wird auch nicht ausgewählt. Chrome, Edge und die Desktop-App sind nicht betroffen.

Die Gesten, die Firefox hier blockiert, und was Sie stattdessen verwenden können:

- **Umschalt+Rechts-Ziehen**, um zur nächsten Standard- oder Diagonalansicht einzurasten (jede Voreinstellung): Klicken Sie auf eine Achse in der Achsenansicht, oder ziehen Sie die Achsenansicht mit gehaltener Umschalttaste, was genauso einrastet.
- **Umschalt+Rechts-Ziehen**, um mit **Tinkercad (Rechts drehen, Shift verschieben)** zu schwenken: Mittel-Ziehen schwenkt ebenfalls.
- **Umschalt+Rechts-Ziehen**, um mit **OpenSCAD (Drehen mit linker Maustaste)** zu zoomen: Umschalt+Mittel-Ziehen oder das Rad zoomt ebenfalls.
- **Umschalt+Alt+Rechts-Ziehen**, um mit **Alias (Mausnavigation mit Shift+Alt)** zu zoomen: Das Rad zoomt ebenfalls.

Damit Firefox Umschalt+Rechtsklick an die Seite weitergibt, öffnen Sie `about:config`, suchen Sie nach `dom.event.contextmenu.shift_suppresses_event` und setzen Sie es auf `false`. Es wirkt sofort, ohne Neustart. Es gilt jedoch für jede Website: Umschalt+Rechtsklick kommt dann nicht mehr an Seiten vorbei, die den Rechtsklick blockieren. Firefox Sync kopiert es nicht, setzen Sie es also auf jedem Computer. Wenn Sie es wieder auf `true` setzen, wird es rückgängig gemacht.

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

`snapshot` betrachtet das Modell aus der Iso-Ansicht. `--view NAME` nimmt eine andere Standardansicht (`front`, `back`, `top`, `bottom`, `left`, `right`) oder den Namen einer mit `view.save` im Design gespeicherten Ansicht. Der Name einer Standardansicht hat Vorrang, in beliebiger Groß-/Kleinschreibung, daher wird eine als `Top` gespeicherte Ansicht mit `--view Top` nicht erreicht (`view.save` warnt vor einem solchen Namen). `--camera JSON` nimmt jede Kamera, wie es das MCP-Werkzeug `screenshot` tut (seine Konventionen stehen auf [der MCP-Seite](mcp.md#camera-and-close-up-recipe)). Ein Skript, das eine Ansicht selbst mit `view.apply` anwendet, setzt auch die Kamera. Das Bodenraster liegt auf Z 0 und schneidet daher ein Bauteil, das es überspannt: `--no-grid` lässt es im Bild weg und `--no-axes` die Achsen des Ursprungs. `--transparent` speichert das Bild mit transparentem Hintergrund statt mit dem Farbverlauf. Wo nichts gezeichnet ist, ist das Bild vollständig transparent; das Modell ist vollständig deckend, und seine geglätteten Kanten und durchsichtigen Körper sind teilweise transparent. Das Bild wird zweimal gezeichnet, um das Alpha zurückzugewinnen, und braucht daher etwa doppelt so lange. Das Raster und die Achsen bleiben, außer `--no-grid` und `--no-axes` lassen sie weg. Das Bild wird mit den eigenen Pipelines des Ansichtsfensters auf der GPU gezeichnet und zeigt daher, was das Fenster zeigen würde (eine Flächenanalyse wie `inspect.zebra` eingeschlossen); ein Rechner ohne GPU verwendet eine Software-GPU (Mesas lavapipe unter Linux, WARP unter Windows), und mit keiner von beiden (ein Mac ohne nutzbares Metal, ein Linux-Rechner ohne Vulkan von Mesa) zeichnet der CPU-Rasterizer es ohne Farben der Flächenanalyse, und das `renderer` der Antwort meldet `cpu` mit einer Warnung. `SOLIDCRAFT_GPU=auto|hardware|software|cpu` wählt (`hardware` und `software` schlagen fehl, statt auf die CPU zurückzufallen), und `solidcraft-cli gpu` listet die Adapter und die Stufe auf, die ein Snapshot verwenden würde.

```sh
solidcraft-cli snapshot part.sc --out photo.png --view Photo
solidcraft-cli snapshot part.sc --out close-up.png --no-grid --no-axes --camera '{"target": [30, -20, 0], "yaw": 0.6, "pitch": 0.25, "distance": 60}'
solidcraft-cli snapshot part.sc --out cut-out.png --transparent --no-grid --no-axes
solidcraft-cli snapshot assembly.sc --out parts.png --labels bodies --no-grid --no-axes
```

`--labels bodies` benennt sichtbare Körper im Bild oder nummeriert sie, wenn ihre Namen nicht passen. In einer Baugruppe verwendet es den Namen des platzierten Bauteils. Die JSON-Antwort gibt in `labelled` die Körper mit ihren Beschriftungen und dem Pixel `[x, y]` an, auf das jede Bezugslinie zeigt, in `unlabelled` die Körper, die sichtbare Pixel, aber keinen Platz für eine Beschriftung haben, und in `hidden` die Körper, die im Design gezeigt werden, aber in dieser Ansicht keine sichtbaren Pixel haben. Pixelkoordinaten beginnen oben links. Im Design ausgeschaltete Körper werden weggelassen.

### Sehen, was ein Schnitt oder eine Vereinigung gleich bewirkt

Ein Bild beantwortet auf einen Blick, was ein Volumenwert nicht kann: Reicht der Werkzeugkörper durch das Material, und liegt er dort, wo Sie ihn haben wollten? `--body NAME:opacity=0.3` zeichnet diesen Körper durchsichtig, sodass sichtbar wird, was in ihm liegt; `--body NAME:color=#cc3333` gibt ihm eine Farbe. Jeder Schlüssel für sich behält, was das Design über den anderen sagt, und die Option ist eine Abkürzung für `appearance.assign`, den Befehl, den der Dialog „Erscheinungsbild“ ausführt – das Bild ist das, das das Fenster mit demselben zugewiesenen Erscheinungsbild zeigen würde.

`--tool NAME` ist der häufige Fall in einer Option: Dieser Körper deckend in der Werkzeugfarbe, jeder andere Körper durchsichtig um ihn herum. NAME kann auch ein Bauteil sein, das mit `parts.insert` oder `file.insert_step` eingefügt wurde, oder eine seiner Platzierungen, benannt mit dem Namen, den dieses Einfügen erhielt: Die darin liegenden Körper werden gezeichnet, sodass ein Bild eines Bauschritts auf "motor screw 1" zeigen kann, ohne den Körpernamen darin zu kennen. `--section z=27` schneidet das Modell an einer Ebene, sodass das Innere sichtbar wird, wie es `inspect.section` tut: eine Achse und die Weltkoordinate, an der geschnitten wird, `,flip`, um die andere Seite zu behalten, `XY`, `XZ` oder `YZ` für eine Ebene durch den Ursprung, oder das eigene JSON des Befehls.

![Ein Stift in einer durchscheinenden Platte, geschnitten von einer Schnittebene](../generated/tool-preview.png)

```sh
# The pin the cut would remove, inside the plate it stops 6 mm short of.
solidcraft-cli snapshot plate.sc --out preview.png --tool Pin
solidcraft-cli snapshot plate.sc --out cut.png --tool Pin --section z=12
solidcraft-cli snapshot plate.sc --out glass.png --body "Plate:opacity=0.25" --body "Pin:color=#1a7f4b"
```

Ein durchsichtig gezeichneter Körper wird überall durchsichtig gezeichnet, wo ein Bild gezeichnet wird, nicht nur hier: Ein Erscheinungsbild mit einer Deckkraft unter 1 (`Glass - Clear` in der Bibliothek oder jedes `opacity`, das Sie zuweisen) wirkt nun in `snapshot`, in MCP-Screenshots und in der Vorschau eines Designs wie Glas, wie es im Fenster schon immer der Fall war. Eine Fläche mit eigener durchsichtiger Optik wird weiterhin mit der Deckkraft ihres Körpers gezeichnet.

Windows PowerShell 5.1 entfernt die doppelten Anführungszeichen in einem Argument, das es an ein Programm übergibt: Schreiben Sie sie dort als `\"`.

Ein Befehl, der fehlschlägt, stoppt das Skript. Ein Feature kann auch später fehlschlagen, wenn eine Parameteränderung es neu aufbaut; `run` beendet sich dann mit Status 1, listet die fehlgeschlagenen Features auf und schreibt keine seiner `--out`- und `--save`-Dateien, weil den Körpern fehlt, was diese Features hätten erzeugen sollen. `--allow-errors` schreibt sie trotzdem. `eval` gibt seinen Bericht vollständig aus, mit dem `error` jedes fehlgeschlagenen Features in `timeline`, beendet sich dann aus demselben Grund mit Status 1 und listet die fehlgeschlagenen Features auf stderr auf; `eval --allow-errors` beendet sich mit Status 0, für ein Design, das Sie untersuchen, weil es fehlschlägt.

Ein Körper, den der Kernel nicht messen kann, wird aus jeder Summe weggelassen, sodass die Summen nicht das ganze Bauteil sind: Ohne einen weiteren Körper lesen sie sich wie ein leeres Bauteil, und mit einem Körper, der sich messen lässt, enthalten sie allein dessen Anteil. `run` und `eval` nennen diese Körper auf stderr und beenden sich mit Status 1, wie sie es bei einem fehlgeschlagenen Feature tun; `eval` nennt ein fehlgeschlagenes Feature und einen nicht messbaren Körper zusammen, wenn ein Design beides hat. Das JSON bleibt unverändert: Der Messbericht von `run` listet sie weiterhin in `unmeasured_bodies` auf, jeden mit einem `reason`, und jeder trägt weiterhin sein eigenes `error` in `bodies`; der Bericht von `eval` gibt die Körper an, dort lesen Sie also dieses `error` am Körper selbst. `--allow-errors` beendet sich mit Status 0 für ein Design, das Sie trotzdem prüfen. Ein Körper, der einfach offen ist und kein Volumen einschließt, gehört nicht dazu: Er wird in `total.open_bodies_skipped` gezählt, und der Lauf ist erfolgreich.

Ein `--out` für ein Netz, das einen Körper nicht vernetzen kann, schreibt die anderen trotzdem. Jeder weggelassene Körper wird auf stderr in einer eigenen Zeile mit dem Grund genannt, auch mit `--quiet`.

`--quality standard|fine|finest` legt fest, wie genau eine mit `--out` geschriebene STL-, OBJ- oder 3MF-Datei gekrümmten Flächen folgt, wie es `quality` von `file.export` tut: eine Sehnentoleranz von 2e-4, 5e-5 oder 1e-5 der Größe des jeweiligen Körpers, jedoch nie unter 1 µm, sodass bei einem kleinen Körper `fine` und `finest` gleich ausfallen können. Die Vorgabe ist `standard`.

```sh
solidcraft-cli run --in part.sc --out part.stl --quality fine
```

`--flat-faces compact` und `--curved-faces chord` machen ein Netz `--out` kleiner, wie es `flat_faces` und `curved_faces` von `file.export` tun. Mit `--flat-faces compact` wird jede ebene Fläche allein aus ihrer Berandung vernetzt, sodass ein Quader aus 12 Dreiecken besteht. Mit `--curved-faces chord` wird jede gekrümmte Fläche allein auf die Sehnentoleranz verfeinert, ohne auf einen kleinsten Winkel geformt zu werden. Beide halten das Netz geschlossen und haben die Vorgabe `shaped`. Ein `--out` in einem anderen Format, etwa STEP, wird wie bisher geschrieben.

```sh
solidcraft-cli run --in part.sc --out part.3mf --flat-faces compact --curved-faces chord
```

`--param NAME=EXPR` setzt einen Parameter des Designs, wie es `parameters.change` täte, nur für diesen Lauf: Die Datei auf dem Datenträger wird nicht angefasst. Wiederholen Sie es, um mehrere zu setzen; sie gelten in der angegebenen Reihenfolge, bevor die eigenen Befehle des Skripts laufen, sodass ein späterer den Wert eines früheren verwenden kann. `--params-file FILE.json` tut dasselbe aus einem Objekt wie `{"width": "30 mm", "depth": 20}` und gilt vor jedem `--param`. Der Name muss bereits ein Parameter des Designs (oder eines seiner Features) sein oder einer, den das Skript selbst setzt, sodass ein Tippfehler den Lauf fehlschlagen lässt und den Parameter nennt, statt einen neuen hinzuzufügen. Ein Parameter, den das Skript mit `parameters.add` (oder `parameters.change`) setzt, nimmt im ersten Schritt, der ihn setzt, den angegebenen Wert statt den des Skripts, sodass ein einfaches JSON-Befehlsskript eine Vorlage sein kann, deren Größen von der Kommandozeile kommen; ein späteres `parameters.change` im Skript ändert ihn weiterhin: `solidcraft-cli run cabinet.json --param "W=900 mm"`. Ein als `--in` angegebenes Skript läuft beim Laden, vor jeder Überschreibung, daher werden Überschreibungen dort abgelehnt. Ein fehlendes `=`, ein leerer Name oder Ausdruck oder ein Ausdruck, der sich nicht auswerten lässt, lässt den Lauf mit der eigenen Meldung des Befehls fehlschlagen, und es wird nichts geschrieben. `eval` nimmt dieselben zwei Optionen.

```sh
solidcraft-cli run part.sc --param width=30mm --param depth=width/2 --out part.step
```

`--param-check warn|strict` prüft jeden Schritt gegen den Parametervertrag seines Befehls, für die Befehle, die einen haben (`describe_command` im MCP-Server zeigt sie); die Vorgabe, `off`, prüft nichts. Ein falsch geschriebener optionaler Schlüssel, etwa `operaton` für `operation` von `solid.box`, wird sonst ignoriert, und der Schritt wird ohne ihn gebaut. `warn` führt den Schritt aus und gibt ``script.json: step 1: unknown key `operaton`; did you mean `operation`?`` auf stderr aus; `strict` stoppt den Lauf bei diesem Schritt, und es wird nichts geschrieben.

`run` gibt das Ergebnis jedes Befehls mit `--results` aus (sonst die Messung), und `eval` gibt die Messung als JSON auf stdout aus. `--json-out FILE` schreibt dieses JSON stattdessen in eine Datei. Die Datei ist einfaches UTF-8, was nicht überall das ist, was eine Umleitung liefert: `>` in Windows PowerShell codiert die Ausgabe eines Programms neu, je nach Einstellungen als UTF-16 oder als UTF-8 mit Byte-Order-Mark, und strenge JSON-Leser wie `json.load` von Python lehnen sie dann ab.

```sh
cargo run --release -p solidcraft-cli -- run examples/bracket.json --results --json-out results.json
cargo run --release -p solidcraft-cli -- eval examples/bracket.json --json-out measures.json
```

Um die langsamen Schritte eines Skripts zu finden, gibt `--timings` statt der Messung aus, wie lange jeder Befehl gedauert hat: `{"timings": [{"index", "command", "ms"}], "total_ms"}`, mit bei 0 beginnendem `index`. `--profile` fügt `profile: {"boolean_ms", "tessellate_ms", "other_ms"}` jedes Befehls hinzu, seine Echtzeit in den Booleschen Operationen des Kernels, in der Tessellierung und in allem anderen, und gibt die Tabelle des Profilers auf stderr aus: wohin die Zeit ging, die Aufrufe des Kernels an die Befehle (`docs/perf.md`, „Where the time goes“); `--profile-out trace.json` schreibt die Spans außerdem als Chrome-Trace. `--profile` funktioniert auch mit einem Design oder einer STEP-Datei. Mit zusätzlich `--results` stehen die Ergebnisse im selben Objekt wie `results`; `--results` allein gibt weiterhin ein einfaches Array aus.

```sh
cargo run --release -p solidcraft-cli -- run examples/bracket.json --profile
```

Der Verlauf eines Designs wird zu einem Skript, das es neu aufbaut. Damit wird ein Fehler, der nur bei einem Design auftritt, zu einer Reproduktion in einer Datei:

```sh
cargo run --release -p solidcraft-cli -- script part.sc --out repro.json
cargo run --release -p solidcraft-cli -- eval repro.json               # the same part
```

Das Skript beginnt mit den Benutzerparametern (`parameters.add`) und den Einheiten, Blech- und Kunststoffregeln und Materialien des Designs und fügt dann jedes Feature der Zeitleiste mit `timeline.add` hinzu, genau so, wie die Designdatei es enthält: dieselben IDs, Namen und Parameternamen, sodass spätere Schritte die Skizzen und Körper, die sie verwenden, weiterhin finden und ein Feature, das im Design fehlgeschlagen ist, auf dieselbe Weise fehlschlägt. Ändern Sie die Werte eines Schritts, um eine Änderung auszuprobieren, oder löschen Sie die Schritte nach einem Feature, um das Design so zu sehen, wie es dort war. Erscheinungsbilder, Ordner, benannte Ansichten und Konfigurationen werden weggelassen (die CLI vermerkt, welche), und Designs mit Komponenten oder Gelenken werden noch nicht unterstützt. In der App und über MCP kommt dasselbe Skript von `timeline.export_script`.

Einheiten sind Millimeter und Grad, sofern ein Ausdruck nichts anderes sagt (`"1 in"`, `"30 deg"`), und Z zeigt nach oben.

## Name und Kompatibilität

SolidCraft wurde von einem früheren Arbeitsnamen umbenannt, und dieser Name ist entfallen: Die Programme `solidcraft` und `solidcraft-cli`, `.sc`-Designs, `SOLIDCRAFT_*`-Umgebungsvariablen, Einstellungsordner und der MCP-Server `solidcraft` verwenden alle den aktuellen Namen. Von früheren Builds gespeicherte Designs lassen sich weiterhin öffnen, unabhängig von ihrer Dateiendung. Jede Kompatibilitätsbrücke ist in den [Kompatibilitätshinweisen](https://github.com/tangency-labs/solidcraft/blob/main/docs/compatibility.md) aufgeführt.

Verwenden Sie die URLs der SolidCraft-Dokumentation und der Web-App. GitHub leitet Links auf das umbenannte Repository weiter; Pages- und Flatpak-URLs mit dem alten Namen werden nicht als dauerhafte Aliase gepflegt.

---

**Änderung vorschlagen:** [die Übersetzung korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20translation%3A%20solidcraft%20guide%2Fgetting-started.md%20%28de%29&what=translation&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=de&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f) oder [den englischen Text korrigieren](https://github.com/mkinney/CamCraftLabs/issues/new?template=docs-feedback.yml&title=docs%20English%20text%3A%20solidcraft%20guide%2Fgetting-started.md%20%28de%29&what=English%20text&page=solidcraft%3A%20docs%2Fbook%2Fsrc%2Fguide%2Fgetting-started.md&language=de&commit=f04d12018cb3fda02edeb7afb546b40ea0396e3f).
